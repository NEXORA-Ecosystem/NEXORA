//! Integration tests for the Phase 2 runtime enhancements exposed to NXL:
//! auth (register/authenticate/login), sessions, CSRF, audit logging,
//! safe Markdown rendering, the file upload API and the email/SMTP
//! configuration (log transport).

use nxl_compiler::nuf::SessionStore;
use nxl_compiler::stdlib::{call_builtin, is_vm_only_builtin, NxlValue};

fn call(name: &str, args: &[NxlValue]) -> NxlValue {
    call_builtin(name, args).expect("builtin call")
}

fn call_fallible(
    name: &str,
    args: &[NxlValue],
) -> Result<NxlValue, nxl_compiler::stdlib::StdlibError> {
    call_builtin(name, args)
}

fn map_get<'a>(value: &'a NxlValue, key: &str) -> Option<&'a NxlValue> {
    match value {
        NxlValue::Map(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
        _ => None,
    }
}

fn is_null(value: &NxlValue) -> bool {
    matches!(value, NxlValue::Null)
}

fn as_str(value: &NxlValue) -> String {
    match value {
        NxlValue::Str(text) => text.clone(),
        other => panic!("expected String, got {other:?}"),
    }
}

fn as_bool(value: &NxlValue) -> bool {
    match value {
        NxlValue::Bool(b) => *b,
        other => panic!("expected Bool, got {other:?}"),
    }
}

fn str_arg(text: &str) -> NxlValue {
    NxlValue::Str(text.to_owned())
}

fn int_arg(value: i64) -> NxlValue {
    NxlValue::Int(value)
}

// ── VM-only gating ─────────────────────────────────────────────────────────

#[test]
fn new_phase2_builtins_are_vm_only() {
    for name in [
        "std::nuf::auth_register",
        "std::nuf::auth_authenticate",
        "std::nuf::auth_login",
        "std::nuf::auth_logout",
        "std::nuf::auth_current",
        "std::nuf::session_create",
        "std::nuf::session_set",
        "std::nuf::session_get",
        "std::nuf::session_destroy",
        "std::nuf::csrf_token",
        "std::nuf::csrf_valid",
        "std::nuf::audit_log",
        "std::nuf::audit_list",
        "std::nuf::markdown",
        "std::nuf::upload_save",
        "std::nuf::mail_config",
        "std::nuf::send_email",
    ] {
        assert!(is_vm_only_builtin(name), "{name} must be VM-only");
    }
    for name in [
        "std::nuf::request",
        "std::nuf::json_response",
        "std::nuf::cookie",
    ] {
        assert!(!is_vm_only_builtin(name), "{name} must stay backend-callable");
    }
}

// ── Auth / session / CSRF through the stdlib builtins ─────────────────────

#[test]
fn auth_register_authenticate_login_session_csrf() {
    let email = "phase2-auth@example.com";
    let password = "password123";

    // register
    let result = call(
        "std::nuf::auth_register",
        &[str_arg(email), str_arg(password)],
    );
    assert!(as_bool(&map_get(&result, "ok").expect("ok")));
    // duplicate registration fails
    let duplicate = call(
        "std::nuf::auth_register",
        &[str_arg(email), str_arg(password)],
    );
    assert!(!as_bool(&map_get(&duplicate, "ok").expect("ok")));

    // authenticate
    let auth_result = call(
        "std::nuf::auth_authenticate",
        &[str_arg(email), str_arg(password)],
    );
    assert!(as_bool(&map_get(&auth_result, "ok").expect("ok")));
    let user = map_get(&auth_result, "user").expect("user");
    assert_eq!(
        as_str(&map_get(user, "email").expect("user email")),
        email
    );
    let bad_auth = call(
        "std::nuf::auth_authenticate",
        &[str_arg(email), str_arg("wrong-password")],
    );
    assert!(!as_bool(&map_get(&bad_auth, "ok").expect("ok")));

    // login
    let login = call(
        "std::nuf::auth_login",
        &[str_arg(email), str_arg(password)],
    );
    assert!(as_bool(&map_get(&login, "ok").expect("ok")));
    let token = as_str(&map_get(&login, "token").expect("token"));

    // the session is authenticated
    let current = call("std::nuf::auth_current", &[str_arg(&token)]);
    assert_eq!(as_str(&current), email);

    // logout
    let logout = call("std::nuf::auth_logout", &[str_arg(&token)]);
    assert!(as_bool(&logout));
    let current_after_logout = call("std::nuf::auth_current", &[str_arg(&token)]);
    assert!(is_null(&current_after_logout));

    // a fresh session with explicit session/csrf builtins
    let session_token = as_str(&call("std::nuf::session_create", &[]));
    call(
        "std::nuf::session_set",
        &[str_arg(&session_token), str_arg("k"), str_arg("v")],
    );
    let stored = call(
        "std::nuf::session_get",
        &[str_arg(&session_token), str_arg("k")],
    );
    assert_eq!(as_str(&stored), "v");
    let missing = call(
        "std::nuf::session_get",
        &[str_arg(&session_token), str_arg("missing")],
    );
    assert!(is_null(&missing));

    let csrf = as_str(&call("std::nuf::csrf_token", &[str_arg(&session_token)]));
    assert!(!csrf.is_empty());
    let valid = call(
        "std::nuf::csrf_valid",
        &[str_arg(&session_token), str_arg(&csrf)],
    );
    assert!(as_bool(&valid));
    let invalid = call(
        "std::nuf::csrf_valid",
        &[str_arg(&session_token), str_arg("not-the-token")],
    );
    assert!(!as_bool(&invalid));

    // destroy the session
    let destroyed = call("std::nuf::session_destroy", &[str_arg(&session_token)]);
    assert!(as_bool(&destroyed));
}

// ── Audit logging ───────────────────────────────────────────────────────────

#[test]
fn audit_log_and_list() {
    let action = "test.action";
    let entity_type = "test.entity";
    let entity_id = str_arg("42");
    let empty_map = NxlValue::Map(Vec::new());
    let entry = call(
        "std::nuf::audit_log",
        &[str_arg(action), str_arg(entity_type), entity_id, empty_map],
    );
    assert!(map_get(&entry, "action").is_some());
    assert_eq!(as_str(&map_get(&entry, "action").unwrap()), action);
    let list = call("std::nuf::audit_list", &[]);
    match list {
        NxlValue::List(items) => {
            assert!(!items.is_empty());
            let first = map_get(&items[0], "action").expect("action");
            assert_eq!(as_str(first), action);
        }
        other => panic!("expected list, got {other:?}"),
    }
}

// ── Markdown ────────────────────────────────────────────────────────────────

#[test]
fn markdown_rendering_escapes_and_renders_subset() {
    let source = "# Hello\n\nSome **bold** and *italic* text.\n\n- one\n- two\n";
    let result = call("std::nuf::markdown", &[str_arg(source)]);
    let html = as_str(&map_get(&result, "html").expect("html"));
    assert!(html.contains("<h1"), "heading missing: {html}");
    assert!(html.contains("<strong>bold</strong>"), "bold missing: {html}");
    assert!(html.contains("<em>italic</em>"), "italic missing: {html}");
    assert!(html.contains("<li>one</li>"), "list item missing: {html}");

    // raw HTML must be escaped, never passed through
    let evil = "# <script>alert(1)</script>";
    let result2 = call("std::nuf::markdown", &[str_arg(evil)]);
    let html2 = as_str(&map_get(&result2, "html").expect("html"));
    assert!(!html2.contains("<script>"), "raw HTML leaked: {html2}");
    assert!(html2.contains("&lt;script&gt;"), "escape missing: {html2}");
}

#[test]
fn markdown_blocks_break_at_blank_lines_and_headings() {
    // A list followed immediately by a heading (no blank line) must not
    // swallow the heading into the list block.
    let source = "- one\n# Heading\n";
    let result = call("std::nuf::markdown", &[str_arg(source)]);
    let html = as_str(&map_get(&result, "html").expect("html"));
    assert!(html.contains("<li>one</li>"), "list item missing: {html}");
    assert!(html.contains("<h1"), "heading missing: {html}");
}

// ── File upload API ──────────────────────────────────────────────────────────

#[test]
fn upload_save_validates_and_saves() {
    let dir = std::env::temp_dir().join("nxl_phase2_upload_test");
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_var("NXL_UPLOAD_DIR", &dir);
    let content = "hello world";
    let encoded = nxl_compiler::stdlib::crypto::base64_encode(content);
    let result = call(
        "std::nuf::upload_save",
        &[
            str_arg("picture.png"),
            str_arg(&encoded),
            str_arg("image/png"),
        ],
    );
    let path = as_str(&result);
    assert!(
        std::path::Path::new(&path).exists(),
        "file not saved: {path}"
    );
    // unsupported extension is rejected
    let bad = call_fallible(
        "std::nuf::upload_save",
        &[
            str_arg("notes.txt"),
            str_arg(&encoded),
            str_arg("text/plain"),
        ],
    );
    assert!(bad.is_err(), "unsupported extension must be rejected");
    // unsupported content type is rejected
    let bad2 = call_fallible(
        "std::nuf::upload_save",
        &[
            str_arg("picture.png"),
            str_arg(&encoded),
            str_arg("text/plain"),
        ],
    );
    assert!(bad2.is_err(), "unsupported content type must be rejected");
}

// ── Email/SMTP configuration (log transport) ───────────────────────────────

#[test]
fn mail_config_log_transport_sends() {
    let mail_log = std::env::temp_dir().join("nxl_phase2_mail_test.log");
    std::env::set_var("NXL_MAIL_LOG", &mail_log);
    let config = call(
        "std::nuf::mail_config",
        &[
            str_arg("127.0.0.1"),
            int_arg(25),
            str_arg(""),
            str_arg(""),
            str_arg("nxl@example.com"),
            str_arg("dest@example.com"),
            str_arg("log"),
        ],
    );
    assert!(map_get(&config, "transport").is_some());
    let sent = call(
        "std::nuf::send_email",
        &[str_arg("dest@example.com"), str_arg("Hello"), str_arg("Body")],
    );
    assert!(as_bool(&sent));
    let text = std::fs::read_to_string(&mail_log).unwrap();
    assert!(text.contains("Subject: Hello"), "mail log missing subject: {text}");
}

// ── Session store snapshot/restore (persistence support) ───────────────────

#[test]
fn session_snapshot_restore_roundtrip() {
    let store = SessionStore::new();
    let token = store.create();
    store.set(&token, "auth.user_id", "7");
    let snapshots = store.snapshot();
    assert_eq!(snapshots.len(), 1);
    let restored = SessionStore::restore(snapshots);
    assert_eq!(restored.get(&token, "auth.user_id"), Some("7".to_owned()));
}
