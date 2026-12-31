//! Phase 2 runtime enhancements (owner-authorized).
//!
//! This module exposes the NUF authentication, CSRF and session
//! functionality to NXL programs, adds persistent session storage, adds
//! application-accessible audit logging, and provides the first safe
//! Markdown renderer, a secure file upload API and configurable
//! email/SMTP integration.

use crate::nuf::{self, AuthStore, SessionStore, User};
use crate::security;
use crate::stdlib::{NxlValue, StdResult, StdlibError};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// ── NxlValue helpers ────────────────────────────────────────────────────────

fn v_int(value: i64) -> NxlValue {
    NxlValue::Int(value)
}

fn v_str(value: String) -> NxlValue {
    NxlValue::Str(value)
}

fn v_bool(value: bool) -> NxlValue {
    NxlValue::Bool(value)
}

fn v_null() -> NxlValue {
    NxlValue::Null
}

fn value_of(value: &NxlValue) -> NxlValue {
    value.clone()
}

fn map_of(pairs: Vec<(String, NxlValue)>) -> NxlValue {
    NxlValue::Map(pairs)
}

fn list_of(values: Vec<NxlValue>) -> NxlValue {
    NxlValue::List(values)
}

fn std_error(message: String) -> StdlibError {
    StdlibError::public_new(message)
}

// ── Audit records ───────────────────────────────────────────────────────────

/// One audit record. `entity_id` and `metadata` are arbitrary NXL values.
#[derive(Debug, Clone)]
pub struct AuditRecord {
    pub id: i64,
    pub action: String,
    pub entity_type: String,
    pub entity_id: NxlValue,
    pub metadata: NxlValue,
    pub created_at: i64,
}

impl AuditRecord {
    fn to_map(&self) -> NxlValue {
        map_of(vec![
            ("id".to_owned(), v_int(self.id)),
            ("action".to_owned(), v_str(self.action.clone())),
            ("entity_type".to_owned(), v_str(self.entity_type.clone())),
            ("entity_id".to_owned(), value_of(&self.entity_id)),
            ("metadata".to_owned(), value_of(&self.metadata)),
            ("created_at".to_owned(), v_int(self.created_at)),
        ])
    }
}

// ── Mail configuration ──────────────────────────────────────────────────────

/// Configurable email/SMTP integration.
#[derive(Debug, Clone)]
pub struct MailConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub from: String,
    pub to: String,
    pub transport: String,
}

impl Default for MailConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 25,
            username: None,
            password: None,
            from: "nxl@localhost".to_owned(),
            to: String::new(),
            transport: "log".to_owned(),
        }
    }
}

fn config_to_value(config: &MailConfig) -> NxlValue {
    let username = config
        .username
        .as_ref()
        .map(|value| ("username".to_owned(), v_str(value.clone())))
        .unwrap_or_else(|| ("username".to_owned(), v_null()));
    let password = config
        .password
        .as_ref()
        .map(|value| ("password".to_owned(), v_str(value.clone())))
        .unwrap_or_else(|| ("password".to_owned(), v_null()));
    map_of(vec![
        ("host".to_owned(), v_str(config.host.clone())),
        ("port".to_owned(), v_int(config.port as i64)),
        ("username".to_owned(), username.1),
        ("password".to_owned(), password.1),
        ("from".to_owned(), v_str(config.from.clone())),
        ("to".to_owned(), v_str(config.to.clone())),
        ("transport".to_owned(), v_str(config.transport.clone())),
    ])
}

// ── Global services (auth store, session store, audit log, mail config) ───

pub struct Phase2Services {
    auth: AuthStore,
    sessions: SessionStore,
    audit: Mutex<Vec<AuditRecord>>,
    mail: Mutex<MailConfig>,
}

fn phase2_data_dir() -> Option<PathBuf> {
    std::env::var("NXL_PHASE2_DATA_DIR").ok().map(PathBuf::from)
}

fn session_file_path() -> Option<PathBuf> {
    phase2_data_dir().map(|dir| dir.join("nxl_phase2_sessions.json"))
}

fn global_services() -> &'static Mutex<Phase2Services> {
    static SERVICES: OnceLock<Mutex<Phase2Services>> = OnceLock::new();
    SERVICES.get_or_init(|| {
        let mut services = Phase2Services {
            auth: AuthStore::new(),
            sessions: SessionStore::new(),
            audit: Mutex::new(Vec::new()),
            mail: Mutex::new(MailConfig::default()),
        };
        if let Some(path) = session_file_path() {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(snapshots) =
                    serde_json::from_str::<Vec<crate::nuf::SessionSnapshot>>(&text)
                {
                    services.sessions = SessionStore::restore(snapshots);
                }
            }
        }
        Mutex::new(services)
    })
}

fn with_services<T>(action: impl FnOnce(&mut Phase2Services) -> StdResult<T>) -> StdResult<T> {
    let lock = global_services();
    let mut guard = lock.lock().unwrap();
    action(&mut guard)
}

fn persist_sessions(services: &Phase2Services) -> StdResult<()> {
    if let Some(path) = session_file_path() {
        let snapshots = services.sessions.snapshot();
        let json = serde_json::to_string(&snapshots).map_err(|error| {
            std_error(format!("session persistence failed: {error}"))
        })?;
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(&path, json).map_err(|error| {
            std_error(format!("session persistence failed: {error}"))
        })?;
    }
    Ok(())
}

// ── User / value conversion helpers ─────────────────────────────────────────

fn user_to_value(user: &User) -> NxlValue {
    map_of(vec![
        ("id".to_owned(), v_int(user.id as i64)),
        ("email".to_owned(), v_str(user.email.clone())),
    ])
}

// ── Authentication exposure ─────────────────────────────────────────────────

fn user_map_result(user: &User) -> NxlValue {
    map_of(vec![
        ("ok".to_owned(), v_bool(true)),
        ("user".to_owned(), user_to_value(user)),
    ])
}

fn auth_failure_result() -> NxlValue {
    map_of(vec![
        ("ok".to_owned(), v_bool(false)),
        (
            "error".to_owned(),
            v_str("invalid email or password".to_owned()),
        ),
    ])
}

/// Register a user in the global auth store.
pub fn auth_register(email: &str, password: &str) -> StdResult<NxlValue> {
    with_services(|services| match services.auth.register(email, password) {
        Ok(user) => {
            let result = user_map_result(&user);
            persist_sessions(services)?;
            Ok(result)
        }
        Err(message) => Ok(map_of(vec![
            ("ok".to_owned(), v_bool(false)),
            ("error".to_owned(), v_str(message)),
        ])),
    })
}

/// Authenticate with email + password.
pub fn auth_authenticate(email: &str, password: &str) -> StdResult<NxlValue> {
    with_services(|services| match services.auth.authenticate(email, password) {
        Some(user) => Ok(user_map_result(&user)),
        None => Ok(auth_failure_result()),
    })
}

/// Log in: creates a session for the user.
pub fn auth_login(email: &str, password: &str) -> StdResult<NxlValue> {
    with_services(|services| match nuf::login(&services.auth, &services.sessions, None, email, password) {
        Some(token) => {
            persist_sessions(services)?;
            Ok(map_of(vec![
                ("ok".to_owned(), v_bool(true)),
                ("token".to_owned(), v_str(token)),
            ]))
        }
        None => Ok(auth_failure_result()),
    })
}

/// End the session for `token`.
pub fn auth_logout(token: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        nuf::logout(&services.sessions, token);
        persist_sessions(services)?;
        Ok(v_bool(true))
    })
}

/// The email of the user of `token`, or null.
pub fn auth_current(token: &str) -> StdResult<NxlValue> {
    with_services(|services| match nuf::current_user(&services.sessions, token) {
        Some(email) => Ok(v_str(email)),
        None => Ok(v_null()),
    })
}

// ── Session store exposure (also persistent) ───────────────────────────────

/// Create a session and return its token.
pub fn session_create() -> StdResult<NxlValue> {
    with_services(|services| {
        let token = services.sessions.create();
        persist_sessions(services)?;
        Ok(v_str(token))
    })
}

/// Set a session value.
pub fn session_set(token: &str, key: &str, value: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        services.sessions.set(token, key, value);
        persist_sessions(services)?;
        Ok(v_null())
    })
}

/// Get a session value; null when missing or the session is unknown.
pub fn session_get(token: &str, key: &str) -> StdResult<NxlValue> {
    with_services(|services| match services.sessions.get(token, key) {
        Some(value) => Ok(v_str(value)),
        None => Ok(v_null()),
    })
}

/// Destroy a session.
pub fn session_destroy(token: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        services.sessions.destroy(token);
        persist_sessions(services)?;
        Ok(v_bool(true))
    })
}

/// Get (or lazily create) the CSRF token bound to a session token.
pub fn csrf_token(session_token: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        let token = nuf::csrf_token(&services.sessions, session_token);
        persist_sessions(services)?;
        Ok(v_str(token))
    })
}

/// Check a submitted CSRF token against the session token.
pub fn csrf_valid(session_token: &str, submitted: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        let valid = nuf::csrf_valid(&services.sessions, session_token, submitted);
        Ok(v_bool(valid))
    })
}

// ── Audit logging exposure ──────────────────────────────────────────────────

/// Append an audit record and return it.
pub fn audit_log(
    action: &str,
    entity_type: &str,
    entity_id: &NxlValue,
    metadata: &NxlValue,
) -> StdResult<NxlValue> {
    let record = with_services(|services| {
        let mut audit = services.audit.lock().unwrap();
        let id = audit.len() as i64 + 1;
        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0);
        let record = AuditRecord {
            id,
            action: action.to_owned(),
            entity_type: entity_type.to_owned(),
            entity_id: value_of(entity_id),
            metadata: value_of(metadata),
            created_at,
        };
        audit.push(record.clone());
        Ok(record)
    })?;
    Ok(record.to_map())
}

/// All audit records.
pub fn audit_list() -> StdResult<NxlValue> {
    with_services(|services| {
        let audit = services.audit.lock().unwrap();
        Ok(list_of(audit.iter().map(|record| record.to_map()).collect()))
    })
}

// ── Secure file upload API ──────────────────────────────────────────────────

fn upload_dir() -> PathBuf {
    std::env::var("NXL_UPLOAD_DIR")
        .unwrap_or_else(|_| "storage/uploads".to_owned())
        .into()
}

fn max_upload_bytes() -> usize {
    std::env::var("NXL_MAX_UPLOAD_BYTES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(2 * 1024 * 1024)
}

fn extension_of(filename: &str) -> Option<&str> {
    let trimmed = filename.trim();
    let position = trimmed.rfind('.')?;
    if position + 1 >= trimmed.len() {
        return None;
    }
    Some(&trimmed[position + 1..])
}

/// Save an uploaded file. `content` is base64-encoded binary data,
/// `content_type` must match one of the allowed image types and the file
/// size must not exceed the configured maximum. The file is stored in the
/// upload directory under a random hex name; the path is returned.
pub fn upload_save(filename: &str, content: &str, content_type: &str) -> StdResult<NxlValue> {
    let extension = extension_of(filename)
        .ok_or_else(|| std_error(format!("upload '{filename}' has no extension")))?
        .to_ascii_lowercase();
    let allowed_extensions = ["png", "jpg", "jpeg", "gif", "webp"];
    if !allowed_extensions.contains(&extension.as_str()) {
        return Err(std_error(format!(
            "upload '{filename}' has unsupported extension '.{extension}'"
        )));
    }
    let content_type = content_type.trim().to_ascii_lowercase();
    let allowed_types = ["image/png", "image/jpeg", "image/gif", "image/webp"];
    if !allowed_types.contains(&content_type.as_str()) {
        return Err(std_error(format!(
            "upload '{filename}' has unsupported content type '{content_type}'"
        )));
    }
    let data = crate::stdlib::crypto::base64_decode(content)?;
    if data.len() > max_upload_bytes() {
        return Err(std_error(format!(
            "upload '{filename}' exceeds the maximum size of {} bytes",
            max_upload_bytes()
        )));
    }
    let dir = upload_dir();
    fs::create_dir_all(&dir).map_err(|error| {
        std_error(format!(
            "cannot create upload directory {}: {error}",
            dir.display()
        ))
    })?;
    let name = security::generate_token(16);
    let path = dir.join(format!("{name}.{extension}"));
    fs::write(&path, &data).map_err(|error| {
        std_error(format!(
            "cannot write upload {}: {error}",
            path.display()
        ))
    })?;
    Ok(v_str(path.to_string_lossy().to_string()))
}

// ── Configurable email/SMTP integration ────────────────────────────────────

/// Configure the mail transport: host, port, optional username/password,
/// from address, recipient and transport ("log" or "smtp").
pub fn mail_config(
    host: &str,
    port: i64,
    username: &str,
    password: &str,
    from: &str,
    to: &str,
    transport: &str,
) -> StdResult<NxlValue> {
    if !(1..=65535).contains(&port) {
        return Err(std_error(format!(
            "mail port {port} is not a valid port number"
        )));
    }
    with_services(|services| {
        let config = MailConfig {
            host: host.to_owned(),
            port: port as u16,
            username: if username.is_empty() {
                None
            } else {
                Some(username.to_owned())
            },
            password: if password.is_empty() {
                None
            } else {
                Some(password.to_owned())
            },
            from: from.to_owned(),
            to: to.to_owned(),
            transport: transport.to_owned(),
        };
        let result = config_to_value(&config);
        *services.mail.lock().unwrap() = config;
        Ok(result)
    })
}

fn read_reply_line(stream: &mut std::net::TcpStream) -> std::io::Result<String> {
    use std::io::Read;
    let mut line = String::new();
    let mut byte = [0u8; 1];
    loop {
        let count = stream.read(&mut byte)?;
        if count == 0 || byte[0] == b'\n' {
            break;
        }
        line.push(byte[0] as char);
    }
    Ok(line.trim().to_string())
}

fn expect_reply(stream: &mut std::net::TcpStream, code: &str) -> StdResult<()> {
    let line = read_reply_line(stream).map_err(|error| std_error(format!("SMTP read failed: {error}")))?;
    if !line.starts_with(code) {
        return Err(std_error(format!("SMTP unexpected reply: '{line}'")));
    }
    Ok(())
}

fn smtp_command(stream: &mut std::net::TcpStream, command: &str, code: &str) -> StdResult<()> {
    use std::io::Write;
    stream
        .write_all(command.as_bytes())
        .and_then(|_| stream.flush())
        .map_err(|error| std_error(format!("SMTP write failed: {error}")))?;
    expect_reply(stream, code)
}

/// Send via SMTP (minimal dialogue: EHLO, MAIL FROM, RCPT TO, DATA, QUIT).
/// No TLS; configure a TLS-terminating front proxy for production.
fn send_via_smtp(config: &MailConfig, to: &str, subject: &str, body: &str) -> StdResult<()> {
    use std::io::Write;
    use std::net::TcpStream;
    let mut stream = TcpStream::connect((config.host.as_str(), config.port))
        .map_err(|error| std_error(format!("SMTP connect failed: {error}")))?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|error| {
        std_error(format!("SMTP set_read_timeout failed: {error}"))
    })?;
    expect_reply(&mut stream, "220")?;
    smtp_command(&mut stream, "EHLO NXL", "250")?;
    smtp_command(&mut stream, &format!("MAIL FROM:<{}>", config.from), "250")?;
    smtp_command(&mut stream, &format!("RCPT TO:<{to}>"), "250")?;
    smtp_command(&mut stream, "DATA", "354")?;
    let message = format!("Subject: {subject}\r\nTo: {to}\r\n\r\n{body}\r\n.\r\n");
    stream
        .write_all(message.as_bytes())
        .and_then(|_| stream.flush())
        .map_err(|error| std_error(format!("SMTP write failed: {error}")))?;
    expect_reply(&mut stream, "250")?;
    smtp_command(&mut stream, "QUIT", "221")?;
    Ok(())
}

fn send_via_log(config: &MailConfig, to: &str, subject: &str, body: &str) -> StdResult<()> {
    let path =
        std::env::var("NXL_MAIL_LOG").unwrap_or_else(|_| "storage/logs/mail.log".to_owned());
    if let Some(parent) = std::path::Path::new(&path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let message = format!(
        "From: {}\r\nTo: {}\r\nSubject: {}\r\n\r\n{}\r\n",
        config.from, to, subject, body
    );
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|error| std_error(format!("cannot open mail log {path}: {error}")))?;
    file.write_all(message.as_bytes())
        .map_err(|error| std_error(format!("cannot write mail log {path}: {error}")))?;
    Ok(())
}

/// Send an email through the configured transport.
pub fn send_email(to: &str, subject: &str, body: &str) -> StdResult<NxlValue> {
    with_services(|services| {
        let config = services.mail.lock().unwrap().clone();
        match config.transport.as_str() {
            "log" => {
                send_via_log(&config, to, subject, body)?;
                Ok(v_bool(true))
            }
            "smtp" => {
                send_via_smtp(&config, to, subject, body)?;
                Ok(v_bool(true))
            }
            other => Err(std_error(format!("unknown mail transport '{other}'"))),
        }
    })
}

// ── Safe Markdown rendering (escaping-first subset) ────────────────────────

fn inline_text(raw: &str) -> String {
    // Escape first: user content can never inject markup.
    let mut result = security::encode_html(raw);
    // [text](url) -> <a href="url">text</a>
    loop {
        let Some(open) = result.find("](") else { break; };
        let Some(offset) = result[open + 1..].find(')') else { break; };
        let close = open + 1 + offset;
        let Some(label_start) = result[..open].rfind('[') else { break; };
        let label = result[label_start + 1..open].to_owned();
        let url = result[open + 2..close].to_owned();
        result = format!(
            "{}<a href=\"{url}\">{}</a>{}",
            &result[..label_start],
            label,
            &result[close + 1..]
        );
    }
    // **bold** -> <strong>
    loop {
        let Some(start) = result.find("**") else { break; };
        let Some(offset) = result[start + 2..].find("**") else { break; };
        let end = start + 2 + offset + 2;
        let inner = result[start + 2..end - 2].to_owned();
        result = format!(
            "{}<strong>{inner}</strong>{}",
            &result[..start],
            &result[end..]
        );
    }
    // *italic* -> <em>
    loop {
        let Some(start) = result.find('*') else { break; };
        let Some(offset) = result[start + 1..].find('*') else { break; };
        let end = start + 1 + offset + 1;
        let inner = result[start + 1..end - 1].to_owned();
        result = format!(
            "{}<em>{inner}</em>{}",
            &result[..start],
            &result[end..]
        );
    }
    result
}

fn slugify_heading(text: &str) -> String {
    let mut slug = String::new();
    for character in text.chars() {
        if character.is_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "section".to_owned()
    } else {
        trimmed
    }
}

fn heading_level(line: &str) -> Option<usize> {
    let trimmed = line.trim_start();
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some(hashes)
}

fn is_hr(line: &str) -> bool {
    let trimmed = line.trim();
    !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|c| c == '-' || c == '*' || c == '_')
}

fn is_fence_start(line: &str) -> bool {
    line.trim_start().starts_with("```")
}

fn is_quote_start(line: &str) -> bool {
    line.trim_start().starts_with('>')
}

fn is_ul_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    if !(trimmed.starts_with('-') || trimmed.starts_with('*') || trimmed.starts_with('+')) {
        return false;
    }
    trimmed[1..].starts_with(char::is_whitespace)
}

fn is_ol_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }
    let rest = &trimmed[digits..];
    if !rest.starts_with(|c: char| c == '.' || c == ')') {
        return false;
    }
    rest[1..].starts_with(char::is_whitespace)
}

fn is_block_start(line: &str) -> bool {
    heading_level(line).is_some()
        || is_hr(line)
        || is_fence_start(line)
        || is_quote_start(line)
        || is_ul_start(line)
        || is_ol_start(line)
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || !trimmed.contains('-') {
        return false;
    }
    let body = trimmed.trim_start_matches('|').trim_end_matches('|');
    body.split('|').all(|cell| {
        let cell = cell.trim();
        cell.is_empty()
            || cell.starts_with(':')
            || cell.ends_with(':')
            || cell
                .trim_start_matches(':')
                .trim_end_matches(':')
                .trim()
                .is_empty()
            || cell.chars().all(|c| c == '-')
    })
}

fn is_table_row(line: &str) -> bool {
    line.contains('|')
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let trimmed = trimmed.trim_start_matches('|');
    let trimmed = trimmed.trim_end_matches('|');
    trimmed.split('|').map(|cell| cell.trim().to_owned()).collect()
}

fn item_text(line: &str) -> &str {
    let trimmed = line.trim();
    let rest = if is_ul_start(line) {
        trimmed[1..].trim_start()
    } else {
        // ordered list: skip the number and the . or )
        let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
        &trimmed[digits..][1..]
    };
    rest
}

fn render_block(
    lines: &[&str],
    html: &mut String,
    toc: &mut Vec<(i64, String, String)>,
    used_ids: &mut HashMap<String, usize>,
) {
    let first = lines[0];
    // ATX heading
    if let Some(level) = heading_level(first) {
        let text = first.trim()[level..].trim();
        let plain = text.replace('<', " ").replace('>', " ").replace('"', " ");
        let base_id = slugify_heading(&plain);
        let mut id = base_id.clone();
        let mut counter = 2;
        while used_ids.contains_key(&id) {
            id = format!("{base_id}-{counter}");
            counter += 1;
        }
        used_ids.insert(id.clone(), counter);
        html.push_str(&format!("<h{level} id=\"{id}\">{}</h{level}>\n", inline_text(text)));
        if (2..=3).contains(&level) {
            toc.push((level as i64, id.clone(), plain.trim().to_owned()));
        }
        return;
    }
    // fenced code block
    if is_fence_start(first) {
        let mut code: Vec<&str> = Vec::new();
        for line in lines.iter().skip(1) {
            if is_fence_start(line) {
                break;
            }
            code.push(line);
        }
        let escaped = security::encode_html(&code.join("\n"));
        html.push_str(&format!("<pre><code>{escaped}\n</code></pre>\n"));
        return;
    }
    // blockquote
    if is_quote_start(first) {
        let mut quote: Vec<&str> = Vec::new();
        for line in lines {
            if is_quote_start(line) {
                quote.push(line);
            }
        }
        let joined: Vec<String> = quote
            .iter()
            .map(|line| inline_text(line.trim().trim_start_matches('>').trim()))
            .collect();
        html.push_str(&format!("<blockquote><p>{}</p></blockquote>\n", joined.join(" ")));
        return;
    }
    // unordered list
    if is_ul_start(first) {
        html.push_str("<ul>\n");
        for line in lines {
            if is_ul_start(line) {
                html.push_str(&format!("<li>{}</li>\n", inline_text(item_text(line))));
            }
        }
        html.push_str("</ul>\n");
        return;
    }
    // ordered list
    if is_ol_start(first) {
        html.push_str("<ol>\n");
        for line in lines {
            if is_ol_start(line) {
                html.push_str(&format!("<li>{}</li>\n", inline_text(item_text(line))));
            }
        }
        html.push_str("</ol>\n");
        return;
    }
    // table (header row + separator row)
    if is_table_row(first) && lines.len() > 1 && is_table_separator(lines[1]) {
        let header = split_table_row(first);
        let rows: Vec<Vec<String>> = lines[2..]
            .iter()
            .filter(|line| is_table_row(line))
            .map(|line| split_table_row(line))
            .collect();
        html.push_str("<div class=\"table-wrap\"><table><thead><tr>");
        for cell in &header {
            html.push_str(&format!("<th>{}</th>", inline_text(cell)));
        }
        html.push_str("</tr></thead><tbody>");
        for row in &rows {
            html.push_str("<tr>");
            for cell in row {
                html.push_str(&format!("<td>{}</td>", inline_text(cell)));
            }
            html.push_str("</tr>");
        }
        html.push_str("</tbody></table></div>\n");
        return;
    }
    // paragraph
    let joined: Vec<String> = lines.iter().map(|line| inline_text(line.trim())).collect();
    html.push_str(&format!("<p>{}</p>\n", joined.join(" ")));
}

/// Render Markdown to a map with `html` and `toc` fields.
pub fn markdown(text: &str) -> StdResult<NxlValue> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut html = String::new();
    let mut toc: Vec<(i64, String, String)> = Vec::new();
    let mut used_ids: HashMap<String, usize> = HashMap::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if line.trim().is_empty() {
            index += 1;
            continue;
        }
        if heading_level(line).is_some() {
            // heading is its own block
            let block: Vec<&str> = vec![line];
            render_block(&block, &mut html, &mut toc, &mut used_ids);
            index += 1;
            continue;
        }
        if is_fence_start(line) || is_quote_start(line) || is_ul_start(line) || is_ol_start(line) {
            // gather the block: the starting line plus following lines
            // that belong to the same block (fences collect until the
            // closing fence; lists/quotes collect lazy continuations
            // until a blank line or the next block start)
            let mut block: Vec<&str> = vec![line];
            let mut next = index + 1;
            if is_fence_start(line) {
                while next < lines.len()
                    && !is_fence_start(lines[next])
                    && !lines[next].trim().is_empty()
                {
                    block.push(lines[next]);
                    next += 1;
                }
            } else {
                while next < lines.len()
                    && !lines[next].trim().is_empty()
                    && !is_block_start(lines[next])
                {
                    block.push(lines[next]);
                    next += 1;
                }
            }
            if next < lines.len() && is_fence_start(lines[next]) {
                block.push(lines[next]);
                next += 1;
            }
            render_block(&block, &mut html, &mut toc, &mut used_ids);
            index = next;
            continue;
        }
        // table?
        if is_table_row(line) && index + 1 < lines.len() && is_table_separator(lines[index + 1]) {
            let mut block: Vec<&str> = vec![line, lines[index + 1]];
            let mut next = index + 2;
            while next < lines.len() && is_table_row(lines[next]) {
                block.push(lines[next]);
                next += 1;
            }
            render_block(&block, &mut html, &mut toc, &mut used_ids);
            index = next;
            continue;
        }
        // paragraph: gather until blank or block start
        let mut block: Vec<&str> = vec![line];
        let mut next = index + 1;
        while next < lines.len()
            && !lines[next].trim().is_empty()
            && !is_block_start(lines[next])
        {
            block.push(lines[next]);
            next += 1;
        }
        render_block(&block, &mut html, &mut toc, &mut used_ids);
        index = next;
    }
    let toc_values: Vec<NxlValue> = toc
        .into_iter()
        .map(|(level, id, title)| {
            map_of(vec![
                ("level".to_owned(), v_int(level)),
                ("id".to_owned(), v_str(id)),
                ("title".to_owned(), v_str(title)),
            ])
        })
        .collect();
    Ok(map_of(vec![
        ("html".to_owned(), v_str(html)),
        ("toc".to_owned(), list_of(toc_values)),
    ]))
}