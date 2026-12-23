//! NXL-authored HTTP handlers.
//!
//! A route whose `handler` key names an `.nxl` program executes that program
//! once per request. The program is compiled once per process (including a
//! failed compilation, so a broken handler reports the same error on every
//! request instead of recompiling), and invoked with the request as an
//! ordinary VM map — the `std::nuf::request` shape plus the route parameters
//! the manifest bound:
//!
//! `{ method, path, params, query, headers, cookies, body }`
//!
//! The program returns an ordinary map, and this module converts it to a
//! real HTTP response. No new value kind, no new opcode, no shared state
//! between requests: the VM is created fresh per invocation.
//!
//! The handler contract:
//!
//! ```nxl
//! import std.nuf;
//!
//! fn handler(request) {
//!     return std.nuf.json_response(201, { "ok": true });
//! }
//! ```
//!
//! `request` is the map described above. The returned map may carry three
//! keys: `status` (an `Int` in `100..=599`, default `200`), `body` (a
//! `String`, default `""`) and `headers` (a map of `String` to `String`,
//! default none). Anything else — a non-map return, a non-`Int` status, a
//! body that is not a string, an unknown key, an invalid header — is a
//! failed handler and produces a bare `500 Internal Server Error`. An
//! exception raised by the handler is never leaked to the client; the
//! detail is printed to stderr and the client gets the bare 500.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

use crate::vm::{self, Value};
use crate::web::{extract_params, percent_decode, SiteContext};

const HANDLER_TIMEOUT: Duration = Duration::from_secs(30);

/// The text an internal failure answers with. Deliberately generic: the
/// cause (a compile error, a fault inside the handler, a panicked VM, or a
/// database fault) is redacted and logged to stderr instead of being handed to
/// the client.
fn internal_error(cause: &str) -> Response {
    let redacted = crate::security::redact_diagnostic(cause);
    eprintln!("nxl handler internal error: {redacted}");
    (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response()
}

/// Return a client-safe timeout response without echoing handler or task state.
fn handler_timeout() -> Response {
    (StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout").into_response()
}

/// Convert a map of form fields or a query string into a VM map, sorted by
/// key for a repeatable value.
fn hash_map_to_vm(map: HashMap<String, String>) -> Value {
    let mut pairs: Vec<(String, Value)> = map
        .into_iter()
        .map(|(key, value)| (key, Value::String(value)))
        .collect();
    pairs.sort_by(|left, right| left.0.cmp(&right.0));
    Value::Map(pairs)
}

/// Cookie pairs from the `Cookie` header, percent-decoded, in order; a
/// repeated name keeps the last value.
fn cookie_map(headers: &HeaderMap) -> Value {
    let Some(value) = headers.get(header::COOKIE) else {
        return Value::Map(Vec::new());
    };
    let text = String::from_utf8_lossy(value.as_bytes());
    let mut pairs = Vec::with_capacity(text.split(';').count());
    for part in text.split(';') {
        let Some((name, value)) = part.split_once('=') else {
            continue;
        };
        let name = percent_decode(name.trim());
        let value = percent_decode(value.trim());
        match pairs.iter_mut().find(|(key, _)| *key == name) {
            Some(slot) => slot.1 = Value::String(value),
            None => pairs.push((name, Value::String(value))),
        }
    }
    Value::Map(pairs)
}

/// Header names are lower-cased and values are lossily decoded; this is
/// deliberate and documented — a handler that wants the header as the HTTP
/// layer saw it may be surprised, but HTTP/2 already lower-cases, and one
/// predictable shape is better than two.
fn header_map(headers: &HeaderMap) -> Value {
    let mut pairs: Vec<(String, Value)> = headers
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_ascii_lowercase(),
                Value::String(String::from_utf8_lossy(value.as_bytes()).into_owned()),
            )
        })
        .collect();
    pairs.sort_by(|left, right| left.0.cmp(&right.0));
    Value::Map(pairs)
}

/// The request as a VM map — the `std::nuf::request` shape plus the route
/// parameters the manifest bound (`/posts/:id` → `params.id`), because a
/// handler needs the value the manifest captured, not just the raw path.
fn nxl_request(route: &crate::web::Route, uri: &Uri, headers: &HeaderMap, body: &Bytes) -> Value {
    let params = extract_params(&route.path, uri.path());
    let query = uri.query().map(crate::web::parse_form).unwrap_or_default();

    Value::Map(vec![
        ("method".to_owned(), Value::String(route.method.clone())),
        ("path".to_owned(), Value::String(uri.path().to_owned())),
        ("params".to_owned(), hash_map_to_vm(params)),
        ("query".to_owned(), hash_map_to_vm(query)),
        ("headers".to_owned(), header_map(headers)),
        ("cookies".to_owned(), cookie_map(headers)),
        (
            "body".to_owned(),
            Value::String(String::from_utf8_lossy(body).into_owned()),
        ),
    ])
}

/// Compile and cache the handler for `file`. The cache holds the outcome —
/// including failure — so a handler that does not compile reports one
/// error, not one per request.
fn cached_handler(context: &SiteContext, file: &str) -> Result<Arc<vm::CompiledProgram>, String> {
    if context.resolve_handler_path(file).is_none() {
        return Err("handler path escapes project root".to_owned());
    }

    if let Some(program) = context.handler_programs.get(file) {
        return program.clone();
    }

    let compiled = crate::cli::compile_in_project(&context.root, &context.root.join(file))
        .map_err(|diagnostic| diagnostic.message)
        .and_then(|module| {
            vm::compile(&module)
                .map(Arc::new)
                .map_err(|diagnostic| diagnostic.message)
        });

    context
        .handler_programs
        .insert(file.to_owned(), compiled.clone());
    compiled
}

/// Convert the handler's returned value into a real HTTP response.
fn response_from_value(value: Value) -> Result<Response, String> {
    let Value::Map(fields) = value else {
        return Err("the handler returned a non-map value".to_owned());
    };
    let mut status = StatusCode::OK;
    let mut body = String::new();
    let mut headers: Vec<(HeaderName, HeaderValue)> = Vec::new();
    for (name, value) in &fields {
        match (name.as_str(), value) {
            ("status", Value::Integer(code)) => {
                let Ok(code) = u16::try_from(*code) else {
                    return Err(format!("status {code} is outside 100..=599"));
                };
                if !(100..=599).contains(&code) {
                    return Err(format!("status {code} is outside 100..=599"));
                }
                status = StatusCode::from_u16(code)
                    .map_err(|_| format!("status {code} is not supported"))?;
            }
            ("status", _) => return Err("'status' must be an Int".to_owned()),
            ("body", Value::String(text)) => body = text.clone(),
            ("body", _) => return Err("'body' must be a String".to_owned()),
            ("headers", Value::Map(pairs)) => {
                for (name, value) in pairs {
                    let Value::String(text) = value else {
                        return Err(format!("header '{name}' must have a String value"));
                    };
                    let header_name = HeaderName::from_bytes(name.as_bytes())
                        .map_err(|_| format!("invalid header name '{name}'"))?;
                    let header_value = HeaderValue::from_str(text)
                        .map_err(|_| format!("header '{name}' has an invalid value"))?;
                    headers.push((header_name, header_value));
                }
            }
            ("headers", _) => return Err("'headers' must be a Map".to_owned()),
            (unknown, _) => {
                return Err(format!(
                    "unknown key '{unknown}' (expected 'status', 'body' or 'headers')"
                ))
            }
        }
    }
    if !headers.iter().any(|(name, _)| name == header::CONTENT_TYPE) {
        headers.push((
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/plain; charset=utf-8"),
        ));
    }
    let mut response = Response::builder()
        .status(status)
        .body(axum::body::Body::from(body))
        .map_err(|error| format!("could not build the response: {error}"))?;
    for (name, value) in headers {
        response.headers_mut().insert(name, value);
    }
    Ok(response)
}

/// Serve one handler request. `route.handler` already validated to be a
/// relative `.nxl` path inside the project by the manifest parser.
pub(crate) async fn respond(
    context: Arc<SiteContext>,
    route: crate::web::Route,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let file = route.handler.clone();
    let request = nxl_request(&route, &uri, &headers, &body);
    let program = match cached_handler(&context, &file) {
        Ok(program) => program,
        Err(message) => {
            eprintln!("nxl handler '{file}' could not be compiled: {message}");
            return internal_error(&message);
        }
    };
    // Bound concurrent handler VMs (owner-approved D4). The permit moves into
    // the blocking task, so it is released when the VM really finishes: a
    // timed-out response does not free capacity while work is still running,
    // and a saturated server answers 503 instead of queueing without bound.
    let permit = match context.handler_slots.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            return (StatusCode::SERVICE_UNAVAILABLE, "Service Unavailable").into_response();
        }
    };
    let handler_root = context.root.clone();
    // The handler is blocking code (blocking I/O is legal inside it), so it
    // must not park a tokio worker; and every request is handed a fresh
    // VM, so no request can observe another request's stack.
    let outcome = tokio::time::timeout(
        HANDLER_TIMEOUT,
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let _policy = crate::stdlib::ExecutionContextGuard::for_handler(&handler_root);
            vm::execute_handler(&program, "handler", vec![request])
        }),
    )
    .await;
    let outcome = match outcome {
        Ok(result) => result,
        Err(_) => return handler_timeout(),
    };

    match outcome {
        Ok(Ok(result)) => match response_from_value(result.return_value) {
            Ok(response) => response,
            Err(message) => {
                eprintln!("nxl handler '{file}' returned an invalid response: {message}");
                internal_error(&message)
            }
        },
        Ok(Err(diagnostic)) => {
            eprintln!("nxl handler '{file}' failed: {}", diagnostic.message);
            internal_error(&diagnostic.message)
        }
        Err(error) => {
            eprintln!("nxl handler '{file}' died: {error}");
            internal_error("handler task join failed")
        }
    }
}
