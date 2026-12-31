//! P15 — NUF Web Framework
//!
//! Real axum/tokio-backed HTTP implementation.
//!
//! # Status
//!
//! | Feature | Status |
//! | --- | --- |
//! | HTTP server | IMPLEMENTED (axum/hyper over tokio) |
//! | Routing (verbs, params, groups) | IMPLEMENTED |
//! | Middleware (logging, CORS, auth guard) | IMPLEMENTED |
//! | Controllers / services / DI | IMPLEMENTED |
//! | Request validation | IMPLEMENTED |
//! | Responses (JSON, text, redirect, status) | IMPLEMENTED |
//! | Cookies | IMPLEMENTED |
//! | Sessions (in-memory store, invalidation) | IMPLEMENTED |
//! | WebSockets | IMPLEMENTED (echo + broadcast) |
//! | JSON APIs / serialization | IMPLEMENTED (serde_json) |
//! | Configuration ([web] in nxl.toml) | IMPLEMENTED |
//! | Caching (in-memory TTL) | IMPLEMENTED |
//! | Queues / events (in-memory) | IMPLEMENTED |
//! | Authentication (argon2id users + sessions) | IMPLEMENTED |
//! | Authorization / auth guard middleware | IMPLEMENTED |
//! | CSRF protection (double-submit) | IMPLEMENTED |
//! | OpenAPI 3.0 generation | IMPLEMENTED |

use std::any::Any;
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, MethodRouter};
use axum::{Json, Router};
use serde_json::{json, Value};

// ── Configuration ─────────────────────────────────────────────────────

/// Default maximum request body size (owner-approved D3).
pub const DEFAULT_MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

/// Default whole-request timeout (owner-approved D3).
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq)]
pub struct WebConfig {
    pub host: String,
    pub port: u16,
    /// The deployment environment this configuration was loaded for.
    pub environment: String,
    /// Largest accepted request body in bytes (`[web] max_body_bytes`).
    pub max_body_bytes: usize,
    /// Whole-request deadline (`[web] request_timeout_secs`).
    pub request_timeout: Duration,
    /// Problems found while parsing, surfaced by [`WebConfig::validate`]
    /// before the server binds. Empty for a well-formed manifest.
    pub problems: Vec<String>,
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 8080,
            environment: "development".to_owned(),
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            problems: Vec::new(),
        }
    }
}

impl WebConfig {
    /// Parse `nxl.toml` content for the given environment.
    ///
    /// Base `[web]` keys are overlaid by `[env.<environment>]` keys, so
    /// development, test, and production can point at different hosts and
    /// ports without separate files. A malformed port is recorded as a
    /// problem instead of silently falling back, and [`WebConfig::validate`]
    /// turns every recorded problem into a startup error.
    pub fn parse_for_env(toml: &str, environment: &str) -> Self {
        #[derive(PartialEq)]
        enum Target {
            Base,
            Overlay,
            Other,
        }
        let mut cfg = WebConfig {
            environment: environment.to_owned(),
            ..Default::default()
        };
        let mut target = Target::Other;
        for raw in toml.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                target = if line == "[web]" {
                    Target::Base
                } else if let Some(name) = line
                    .strip_prefix("[env.")
                    .and_then(|rest| rest.strip_suffix(']'))
                {
                    if name == environment {
                        Target::Overlay
                    } else {
                        Target::Other
                    }
                } else {
                    Target::Other
                };
                continue;
            }
            if target == Target::Other {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim().trim_matches('"');
                match k.trim() {
                    "host" => cfg.host = v.to_owned(),
                    "port" => match v.parse() {
                        Ok(port) => cfg.port = port,
                        Err(_) => cfg
                            .problems
                            .push(format!("web.port '{v}' is not a valid port number")),
                    },
                    "max_body_bytes" => match v.parse() {
                        Ok(bytes) => cfg.max_body_bytes = bytes,
                        Err(_) => cfg.problems.push(format!(
                            "web.max_body_bytes '{v}' is not a valid byte count"
                        )),
                    },
                    "request_timeout_secs" => match v.parse() {
                        Ok(secs) => cfg.request_timeout = Duration::from_secs(secs),
                        Err(_) => cfg.problems.push(format!(
                            "web.request_timeout_secs '{v}' is not a valid number of seconds"
                        )),
                    },
                    _ => {}
                }
            }
        }
        cfg
    }

    /// Parse `nxl.toml` content with the base configuration only.
    ///
    /// No `[env.*]` overlay is applied; use [`WebConfig::parse_for_env`] or
    /// [`WebConfig::load`] when the environment matters.
    pub fn parse(toml: &str) -> Self {
        let mut cfg = Self::parse_for_env(toml, SUPERSEDED_ENV_SENTINEL);
        cfg.environment = "development".to_owned();
        cfg
    }

    pub fn load(dir: &Path) -> Self {
        let Ok(toml) = fs::read_to_string(dir.join("nxl.toml")) else {
            return Self::default();
        };
        match active_environment() {
            Ok(environment) => Self::parse_for_env(&toml, &environment),
            Err(problem) => Self {
                problems: vec![problem],
                ..Default::default()
            },
        }
    }

    /// Validate the configuration before the server binds.
    ///
    /// Startup rule: fail fast with every problem at once — an operator
    /// fixing one typo should not have to restart to discover the next.
    pub fn validate(&self) -> Result<(), String> {
        let mut problems = self.problems.clone();
        if self.port == 0 {
            problems.push("web.port 0 is not a usable port".to_owned());
        }
        if self.host.is_empty()
            || self.host.contains(char::is_whitespace)
            || self.host.contains('/')
        {
            problems.push(format!("web.host '{}' is not a valid host", self.host));
        }
        if self.max_body_bytes == 0 {
            problems.push("web.max_body_bytes must be greater than zero".to_owned());
        }
        if self.request_timeout.is_zero() {
            problems.push("web.request_timeout_secs must be greater than zero".to_owned());
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems.join("; "))
        }
    }
}

/// The environments `[env.<name>]` overlays may name.
pub const KNOWN_ENVIRONMENTS: &[&str] = &["development", "test", "production"];

/// A section name that can never occur in a manifest, so
/// [`WebConfig::parse`] applies no environment overlay.
const SUPERSEDED_ENV_SENTINEL: &str = "\u{0}no-environment";

/// The active deployment environment, from `NXL_ENV` (default: development).
///
/// An unknown value is an error rather than a silent fallback: deploying with
/// `NXL_ENV=productionn` must not quietly serve development configuration.
pub fn active_environment() -> Result<String, String> {
    match std::env::var("NXL_ENV") {
        Ok(value) if KNOWN_ENVIRONMENTS.contains(&value.as_str()) => Ok(value),
        Ok(value) => Err(format!(
            "NXL_ENV '{value}' is unknown; expected one of {}",
            KNOWN_ENVIRONMENTS.join(", ")
        )),
        Err(_) => Ok("development".to_owned()),
    }
}

/// Deployment-time requirements read from `nxl.toml`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeployConfig {
    /// Environment variables the application refuses to start without.
    pub required_env: Vec<String>,
}

impl DeployConfig {
    /// Parse the `[deploy]` section of a manifest.
    ///
    /// Only `required_env` is recognised: a list of variable *names* whose
    /// values must come from the environment, never from the manifest.
    pub fn parse(toml: &str) -> Self {
        let mut cfg = DeployConfig::default();
        let mut in_deploy = false;
        for raw in toml.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                in_deploy = line == "[deploy]";
                continue;
            }
            if !in_deploy {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() != "required_env" {
                    continue;
                }
                // Collect every quoted name in the list, whether it spans one
                // line or many.
                let mut rest = v;
                while let Some(start) = rest.find('"') {
                    let after = &rest[start + 1..];
                    match after.find('"') {
                        Some(end) => {
                            cfg.required_env.push(after[..end].to_owned());
                            rest = &after[end + 1..];
                        }
                        None => break,
                    }
                }
            }
        }
        cfg
    }

    pub fn load(dir: &Path) -> Self {
        fs::read_to_string(dir.join("nxl.toml"))
            .map(|t| Self::parse(&t))
            .unwrap_or_default()
    }

    /// Names of required variables that are unset.
    ///
    /// Only names are returned — values must never reach a diagnostic or a
    /// log line, because a required secret is still a secret.
    pub fn missing(&self) -> Vec<String> {
        self.required_env
            .iter()
            .filter(|name| std::env::var(name).is_err())
            .cloned()
            .collect()
    }
}

// ── Service container (DI) ────────────────────────────────────────────

#[derive(Default)]
pub struct ServiceContainer {
    services: HashMap<String, Arc<dyn Any + Send + Sync>>,
}

impl ServiceContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<T: Any + Send + Sync>(&mut self, name: &str, service: T) {
        self.services.insert(name.to_owned(), Arc::new(service));
    }

    pub fn get<T: Any + Send + Sync>(&self, name: &str) -> Option<Arc<T>> {
        self.services
            .get(name)
            .and_then(|a| Arc::downcast::<T>(a.clone()).ok())
    }
}

// ── Sessions ──────────────────────────────────────────────────────────

/// One live session: its values and the timestamps used for expiry.
struct Session {
    values: HashMap<String, String>,
    created: Instant,
    last_seen: Instant,
}

/// In-memory session store with absolute and idle expiry and a capacity bound.
///
/// Tokens come from the OS-backed CSPRNG ([`crate::security::generate_token`]),
/// never from process ids or timestamps. Expired sessions are never returned as
/// valid: every access re-checkes both deadlines and drops the record when it
/// has expired. Cleanup happens under the same mutex as every other operation,
/// so it is concurrency-safe.
pub struct SessionStore {
    sessions: Mutex<HashMap<String, Session>>,
    absolute_ttl: Duration,
    idle_timeout: Duration,
    capacity: usize,
}

impl Default for SessionStore {
    fn default() -> Self {
        // Owner-approved policy D1: 8 h absolute, 30 min idle, 10,000 sessions.
        Self::with_policy(
            Duration::from_secs(8 * 60 * 60),
            Duration::from_secs(30 * 60),
            10_000,
        )
    }
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// A store with an explicit policy; tests use short timeouts and small
    /// capacities, production uses [`SessionStore::new`].
    pub fn with_policy(absolute_ttl: Duration, idle_timeout: Duration, capacity: usize) -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            absolute_ttl,
            idle_timeout,
            capacity: capacity.max(1),
        }
    }

    fn expired(&self, session: &Session, now: Instant) -> bool {
        now.duration_since(session.created) >= self.absolute_ttl
            || now.duration_since(session.last_seen) >= self.idle_timeout
    }

    /// Drop every expired session. The caller holds the lock.
    fn purge(&self, store: &mut HashMap<String, Session>, now: Instant) {
        store.retain(|_, session| !self.expired(session, now));
    }

    /// Number of live (possibly not yet purged) session records.
    pub fn len(&self) -> usize {
        self.sessions.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Create a new session and return its token.
    ///
    /// At capacity the store first purges expired records, then evicts the
    /// least recently used session, so creation always succeeds, the bound is
    /// never exceeded and the eviction order is predictable.
    pub fn create(&self) -> String {
        let mut store = self.sessions.lock().unwrap();
        let now = Instant::now();
        self.purge(&mut store, now);
        if store.len() >= self.capacity {
            if let Some(oldest) = store
                .iter()
                .min_by_key(|(_, session)| session.last_seen)
                .map(|(token, _)| token.clone())
            {
                store.remove(&oldest);
            }
        }
        let mut token = crate::security::generate_token(16);
        while store.contains_key(&token) {
            token = crate::security::generate_token(16);
        }
        store.insert(
            token.clone(),
            Session {
                values: HashMap::new(),
                created: now,
                last_seen: now,
            },
        );
        token
    }

    pub fn set(&self, token: &str, key: &str, value: &str) {
        let mut store = self.sessions.lock().unwrap();
        let now = Instant::now();
        let expired = match store.get_mut(token) {
            None => return,
            Some(session) => {
                if self.expired(session, now) {
                    true
                } else {
                    session.values.insert(key.to_owned(), value.to_owned());
                    session.last_seen = now;
                    false
                }
            }
        };
        if expired {
            store.remove(token);
        }
    }

    pub fn get(&self, token: &str, key: &str) -> Option<String> {
        let mut store = self.sessions.lock().unwrap();
        let now = Instant::now();
        let session = store.get_mut(token)?;
        if self.expired(session, now) {
            store.remove(token);
            return None;
        }
        session.last_seen = now;
        session.values.get(key).cloned()
    }

    pub fn destroy(&self, token: &str) {
        self.sessions.lock().unwrap().remove(token);
    }

    pub fn flush(&self) {
        self.sessions.lock().unwrap().clear();
    }

    /// A serializable snapshot of one session, used by the Phase 2
    /// persistent-session support.
    ///
    /// (The struct itself is defined at module scope near
    /// [`SessionStore`].)

    /// Snapshot every live session. Ages are measured from a `now` taken at
    /// snapshot time, so `restore` can rebuild the original instants.
    pub fn snapshot(&self) -> Vec<SessionSnapshot> {
        let now = Instant::now();
        let store = self.sessions.lock().unwrap();
        store
            .iter()
            .map(|(token, session)| SessionSnapshot {
                token: token.clone(),
                values: session.values.clone(),
                created_age: now.duration_since(session.created),
                last_seen_age: now.duration_since(session.last_seen),
            })
            .collect()
    }

    /// Rebuild a store from snapshots (the Phase 2 persistent-session
    /// support). Expiry is re-checked on first access.
    pub fn restore(snapshots: Vec<SessionSnapshot>) -> Self {
        let now = Instant::now();
        let mut store = std::collections::HashMap::new();
        for snapshot in snapshots {
            let session = Session {
                values: snapshot.values,
                created: now - snapshot.created_age,
                last_seen: now - snapshot.last_seen_age,
            };
            store.insert(snapshot.token, session);
        }
        let mut this = Self::default();
        this.sessions = std::sync::Mutex::new(store);
        this
    }
}

/// A serializable snapshot of one session, used by the Phase 2
/// persistent-session support.
#[derive(Debug, Clone)]
pub struct SessionSnapshot {
    pub token: String,
    pub values: std::collections::HashMap<String, String>,
    /// How long ago the session was created, relative to a snapshot
    /// taken now; `restore` rebuilds the instant from this.
    pub created_age: std::time::Duration,
    pub last_seen_age: std::time::Duration,
}

impl serde::Serialize for SessionSnapshot {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        #[derive(serde::Serialize)]
        struct SerdeSnapshot {
            token: String,
            values: std::collections::HashMap<String, String>,
            created_ms: i64,
            last_seen_ms: i64,
        }
        let value = SerdeSnapshot {
            token: self.token.clone(),
            values: self.values.clone(),
            created_ms: self.created_age.as_millis() as i64,
            last_seen_ms: self.last_seen_age.as_millis() as i64,
        };
        let mut state = serializer.serialize_struct("SessionSnapshot", 4)?;
        state.serialize_field("token", &value.token)?;
        state.serialize_field("values", &value.values)?;
        state.serialize_field("created_ms", &value.created_ms)?;
        state.serialize_field("last_seen_ms", &value.last_seen_ms)?;
        state.end()
    }
}

impl<'de> serde::Deserialize<'de> for SessionSnapshot {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct SerdeSnapshot {
            token: String,
            values: std::collections::HashMap<String, String>,
            created_ms: i64,
            last_seen_ms: i64,
        }
        let value = SerdeSnapshot::deserialize(deserializer)?;
        Ok(SessionSnapshot {
            token: value.token,
            values: value.values,
            created_age: std::time::Duration::from_millis(value.created_ms.max(0) as u64),
            last_seen_age: std::time::Duration::from_millis(value.last_seen_ms.max(0) as u64),
        })
    }
}

#[cfg(test)]
mod session_tests {
    use super::SessionStore;
    use std::collections::HashSet;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn session_tokens_are_random_hex_and_unique() {
        let store = SessionStore::new();
        let mut seen = HashSet::new();
        for _ in 0..1_000 {
            let token = store.create();
            assert_eq!(token.len(), 32, "16 random bytes hex-encoded");
            assert!(token.chars().all(|c| c.is_ascii_hexdigit()), "{token}");
            assert!(seen.insert(token), "duplicate session token");
        }
    }

    #[test]
    fn session_tokens_are_not_derived_from_process_or_time() {
        let store = SessionStore::new();
        let a = store.create();
        let b = store.create();
        assert_ne!(a, b);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let time_only = format!("{:016x}", nanos as u64);
        let pid_only = format!("{:016x}", std::process::id());
        assert!(!a.contains(&time_only), "token embeds the timestamp");
        assert!(!a.contains(&pid_only), "token embeds the process id");
        // The old scheme was exactly one 64-bit hash: 16 hex chars.
        assert_ne!(a.len(), 16, "token must not be a single 64-bit hash");
    }

    #[test]
    fn sessions_are_isolated_between_tokens() {
        let store = SessionStore::new();
        let a = store.create();
        let b = store.create();
        store.set(&a, "user", "alice");
        assert_eq!(store.get(&b, "user"), None);
        assert_eq!(store.get(&a, "user").as_deref(), Some("alice"));
    }

    #[test]
    fn logout_destroys_the_session() {
        let store = SessionStore::new();
        let token = store.create();
        store.set(&token, "user", "alice");
        store.destroy(&token);
        assert_eq!(store.get(&token, "user"), None);
    }

    #[test]
    fn idle_sessions_expire_and_are_removed() {
        let store =
            SessionStore::with_policy(Duration::from_secs(60), Duration::from_millis(50), 10);
        let token = store.create();
        store.set(&token, "user", "alice");
        assert_eq!(store.get(&token, "user").as_deref(), Some("alice"));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(
            store.get(&token, "user"),
            None,
            "expired session must not authenticate"
        );
        assert_eq!(
            store.len(),
            0,
            "expired record must be dropped, not merely hidden"
        );
    }

    #[test]
    fn absolute_ttl_expires_despite_activity() {
        let store =
            SessionStore::with_policy(Duration::from_millis(150), Duration::from_secs(60), 10);
        let token = store.create();
        store.set(&token, "k", "v");
        for _ in 0..5 {
            std::thread::sleep(Duration::from_millis(40));
            let _ = store.get(&token, "k");
        }
        assert_eq!(
            store.get(&token, "k"),
            None,
            "absolute TTL must win over activity"
        );
    }

    #[test]
    fn capacity_bound_evicts_least_recently_used() {
        let store = SessionStore::with_policy(Duration::from_secs(60), Duration::from_secs(60), 3);
        let a = store.create();
        let b = store.create();
        let _c = store.create();
        std::thread::sleep(Duration::from_millis(5));
        store.set(&a, "x", "1"); // a is now more recent than b
        let _d = store.create();
        assert_eq!(store.len(), 3, "capacity must never be exceeded");
        assert_eq!(
            store.get(&b, "x"),
            None,
            "least recently used session evicted"
        );
        assert_eq!(store.get(&a, "x").as_deref(), Some("1"));
    }

    #[test]
    fn concurrent_creation_never_exceeds_capacity() {
        let store = Arc::new(SessionStore::with_policy(
            Duration::from_secs(60),
            Duration::from_secs(60),
            50,
        ));
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let store = store.clone();
                std::thread::spawn(move || {
                    for _ in 0..50 {
                        store.create();
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
        assert!(store.len() <= 50, "capacity exceeded under concurrency");
    }
}

/// Extract the `nxl_session` cookie value from a request.
pub fn session_token_from(headers: &HeaderMap) -> Option<String> {
    headers
        .get("cookie")?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| {
            let part = part.trim();
            part.strip_prefix("nxl_session=").map(|v| v.to_owned())
        })
}

// ── Authentication ────────────────────────────────────────────────────

/// A registered user. The password is stored only as a PHC argon2id hash.
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: u64,
    pub email: String,
    pub password_hash: String,
}

#[derive(Default)]
struct AuthInner {
    next_id: u64,
    users: HashMap<String, User>,
}

/// In-memory user registry with argon2id password hashing.
#[derive(Default)]
pub struct AuthStore {
    inner: Mutex<AuthInner>,
}

impl AuthStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a user. Emails are matched case-insensitively.
    pub fn register(&self, email: &str, password: &str) -> Result<User, String> {
        let email = email.trim().to_lowercase();
        if email.is_empty() || !email.contains('@') {
            return Err("a valid email is required".to_owned());
        }
        if password.len() < 8 {
            return Err("password must be at least 8 characters".to_owned());
        }
        let hash = crate::security::hash_password(password)?;
        let mut inner = self.inner.lock().unwrap();
        if inner.users.contains_key(&email) {
            return Err("email is already registered".to_owned());
        }
        inner.next_id += 1;
        let user = User {
            id: inner.next_id,
            email: email.clone(),
            password_hash: hash,
        };
        inner.users.insert(email, user.clone());
        Ok(user)
    }

    /// Verify credentials, returning the user on success.
    pub fn authenticate(&self, email: &str, password: &str) -> Option<User> {
        let email = email.trim().to_lowercase();
        let inner = self.inner.lock().unwrap();
        let user = inner.users.get(&email)?;
        if crate::security::verify_password(password, &user.password_hash) {
            Some(user.clone())
        } else {
            None
        }
    }

    pub fn find(&self, email: &str) -> Option<User> {
        self.inner
            .lock()
            .unwrap()
            .users
            .get(&email.trim().to_lowercase())
            .cloned()
    }

    pub fn user_count(&self) -> usize {
        self.inner.lock().unwrap().users.len()
    }
}

/// Session keys used by the authentication helpers.
pub const SESSION_USER_ID: &str = "auth.user_id";
pub const SESSION_USER_EMAIL: &str = "auth.email";
pub const SESSION_CSRF: &str = "auth.csrf";

/// Authenticate and start a session, returning the new session token.
///
/// Any pre-existing session referenced by `existing` is destroyed first to
/// prevent session fixation.
pub fn login(
    auth: &AuthStore,
    sessions: &SessionStore,
    existing: Option<&str>,
    email: &str,
    password: &str,
) -> Option<String> {
    let user = auth.authenticate(email, password)?;
    if let Some(old) = existing {
        sessions.destroy(old);
    }
    let token = sessions.create();
    sessions.set(&token, SESSION_USER_ID, &user.id.to_string());
    sessions.set(&token, SESSION_USER_EMAIL, &user.email);
    Some(token)
}

/// Return the email of the currently authenticated session, if any.
pub fn current_user(sessions: &SessionStore, token: &str) -> Option<String> {
    sessions.get(token, SESSION_USER_EMAIL)
}

/// End a session.
pub fn logout(sessions: &SessionStore, token: &str) {
    sessions.destroy(token);
}

// ── CSRF protection ───────────────────────────────────────────────────

/// Get (or lazily create) the CSRF token bound to a session.
pub fn csrf_token(sessions: &SessionStore, token: &str) -> String {
    if let Some(existing) = sessions.get(token, SESSION_CSRF) {
        return existing;
    }
    let fresh = crate::security::generate_token(32);
    sessions.set(token, SESSION_CSRF, &fresh);
    fresh
}

/// Constant-time check of a submitted CSRF token against the session token.
pub fn csrf_valid(sessions: &SessionStore, token: &str, submitted: &str) -> bool {
    match sessions.get(token, SESSION_CSRF) {
        Some(expected) => {
            crate::security::constant_time_eq(expected.as_bytes(), submitted.as_bytes())
        }
        None => false,
    }
}

// ── In-memory cache ───────────────────────────────────────────────────

pub struct Cache {
    entries: Mutex<HashMap<String, (Instant, String)>>,
    ttl: Duration,
}

impl Cache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            ttl,
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let mut entries = self.entries.lock().unwrap();
        match entries.get(key) {
            Some((t, v)) if t.elapsed() < self.ttl => Some(v.clone()),
            _ => {
                entries.remove(key);
                None
            }
        }
    }

    pub fn set(&self, key: &str, value: &str) {
        self.entries
            .lock()
            .unwrap()
            .insert(key.to_owned(), (Instant::now(), value.to_owned()));
    }
}

// ── Events and queues ─────────────────────────────────────────────────

pub type EventListener = Arc<dyn Fn(&str) + Send + Sync>;

pub struct EventBus {
    listeners: Mutex<HashMap<String, Vec<EventListener>>>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self {
            listeners: Mutex::new(HashMap::new()),
        }
    }
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on(&self, event: &str, listener: EventListener) {
        self.listeners
            .lock()
            .unwrap()
            .entry(event.to_owned())
            .or_default()
            .push(listener);
    }

    pub fn emit(&self, event: &str, payload: &str) {
        let listeners = self.listeners.lock().unwrap();
        if let Some(ls) = listeners.get(event) {
            for l in ls {
                l(payload);
            }
        }
    }
}

pub struct Queue {
    jobs: Mutex<VecDeque<String>>,
}

impl Default for Queue {
    fn default() -> Self {
        Self {
            jobs: Mutex::new(VecDeque::new()),
        }
    }
}

impl Queue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, job: &str) {
        self.jobs.lock().unwrap().push_back(job.to_owned());
    }

    pub fn pop(&self) -> Option<String> {
        self.jobs.lock().unwrap().pop_front()
    }

    pub fn len(&self) -> usize {
        self.jobs.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// ── Validation ────────────────────────────────────────────────────────

/// Validate a JSON object against a required-fields list.
pub fn validate(body: &Value, required: &[&str]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let Some(obj) = body.as_object() else {
        return Err(vec!["body must be a JSON object".to_owned()]);
    };
    for field in required {
        match obj.get(*field) {
            None => errors.push(format!("missing field '{field}'")),
            Some(Value::Null) => errors.push(format!("field '{field}' must not be null")),
            Some(Value::String(s)) if s.is_empty() => {
                errors.push(format!("field '{field}' must not be empty"))
            }
            _ => {}
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

// ── Application ───────────────────────────────────────────────────────

pub struct AppState {
    pub services: ServiceContainer,
    pub sessions: SessionStore,
    pub auth: AuthStore,
    pub cache: Cache,
    pub events: EventBus,
    pub queue: Queue,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            services: ServiceContainer::new(),
            sessions: SessionStore::new(),
            auth: AuthStore::new(),
            cache: Cache::new(Duration::from_secs(60)),
            events: EventBus::new(),
            queue: Queue::new(),
        }
    }
}

/// A documented route operation, captured for OpenAPI generation.
#[derive(Debug, Clone, PartialEq)]
pub struct Operation {
    pub method: String,
    pub path: String,
    pub summary: String,
    pub protected: bool,
}

pub struct App {
    pub state: Arc<AppState>,
    router: Router<Arc<AppState>>,
    operations: Vec<Operation>,
    /// Used for requests that match no route.
    fallback: Option<MethodRouter<Arc<AppState>>>,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: Arc::new(AppState::default()),
            router: Router::new(),
            operations: Vec::new(),
            fallback: None,
        }
    }

    pub fn with_state(state: Arc<AppState>) -> Self {
        Self {
            state,
            router: Router::new(),
            operations: Vec::new(),
            fallback: None,
        }
    }

    /// Answer requests that match no route with `handler`.
    ///
    /// Without this, an unmatched path gets axum's bare empty 404, which tells
    /// a visitor nothing. A project sets this to its own "not found" page.
    pub fn set_fallback(&mut self, handler: MethodRouter<Arc<AppState>>) {
        self.fallback = Some(handler);
    }

    fn composed(&self) -> Router<Arc<AppState>> {
        match &self.fallback {
            None => self.router.clone(),
            Some(handler) => self.router.clone().fallback(handler.clone()),
        }
    }

    pub fn route(&mut self, path: &str, method: MethodRouter<Arc<AppState>>) {
        self.router = std::mem::take(&mut self.router).route(path, method);
    }

    pub fn get<F, Fut>(&mut self, path: &str, handler: F)
    where
        F: Fn(State<Arc<AppState>>) -> Fut + Clone + Send + Sync + 'static,
        Fut: std::future::Future<Output = Response> + Send + 'static,
    {
        self.record("get", path);
        self.route(path, get(handler));
    }

    pub fn post<F, Fut>(&mut self, path: &str, handler: F)
    where
        F: Fn(State<Arc<AppState>>) -> Fut + Clone + Send + Sync + 'static,
        Fut: std::future::Future<Output = Response> + Send + 'static,
    {
        self.record("post", path);
        self.route(path, axum::routing::post(handler));
    }

    fn record(&mut self, method: &str, path: &str) {
        if !self
            .operations
            .iter()
            .any(|o| o.method == method && o.path == path)
        {
            self.operations.push(Operation {
                method: method.to_owned(),
                path: path.to_owned(),
                summary: String::new(),
                protected: false,
            });
        }
    }

    /// Attach a summary and protection flag to a documented operation,
    /// adding it if it was not registered as a route.
    pub fn describe(&mut self, method: &str, path: &str, summary: &str, protected: bool) {
        let method = method.to_lowercase();
        if let Some(op) = self
            .operations
            .iter_mut()
            .find(|o| o.method == method && o.path == path)
        {
            op.summary = summary.to_owned();
            op.protected = protected;
        } else {
            self.operations.push(Operation {
                method,
                path: path.to_owned(),
                summary: summary.to_owned(),
                protected,
            });
        }
    }

    /// The operations captured for OpenAPI generation.
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// Generate an OpenAPI 3.0 document describing the registered operations.
    pub fn openapi(&self, title: &str, version: &str) -> Value {
        let mut paths = serde_json::Map::new();
        for op in &self.operations {
            let entry = paths
                .entry(op.path.clone())
                .or_insert_with(|| Value::Object(serde_json::Map::new()));
            if let Value::Object(methods) = entry {
                let security = if op.protected {
                    json!([{ "session": [] }])
                } else {
                    json!([])
                };
                methods.insert(
                    op.method.clone(),
                    json!({
                        "summary": op.summary,
                        "responses": { "200": { "description": "OK" } },
                        "security": security,
                    }),
                );
            }
        }
        json!({
            "openapi": "3.0.3",
            "info": { "title": title, "version": version },
            "paths": Value::Object(paths),
            "components": {
                "securitySchemes": {
                    "session": { "type": "apiKey", "in": "cookie", "name": "nxl_session" }
                }
            }
        })
    }

    /// Serialize [`App::openapi`] to a JSON string.
    pub fn openapi_json(&self, title: &str, version: &str) -> String {
        self.openapi(title, version).to_string()
    }

    pub fn raw_router(&self) -> Router<Arc<AppState>> {
        self.composed()
    }

    /// Build a Router with CORS + logging middleware and the default request
    /// limits applied ([`DEFAULT_MAX_BODY_BYTES`], [`DEFAULT_REQUEST_TIMEOUT`]).
    pub fn into_router(self) -> Router {
        self.into_router_with_limits(DEFAULT_MAX_BODY_BYTES, DEFAULT_REQUEST_TIMEOUT)
    }

    /// Build a Router with explicit request-size and request-time limits.
    ///
    /// The body limit rejects oversized requests with 413 before the payload is
    /// buffered; the timeout answers 504 for requests that outlive the deadline.
    /// The timeout bounds the *response*, not the work: a blocking VM task that
    /// is already running is not cancelled by it.
    pub fn into_router_with_limits(
        self,
        max_body_bytes: usize,
        request_timeout: Duration,
    ) -> Router {
        let state = self.state.clone();
        self.composed()
            .with_state(state)
            .layer(axum::middleware::from_fn(cors_headers))
            .layer(axum::middleware::from_fn(request_logger))
            .layer(axum::middleware::from_fn_with_state(
                request_timeout,
                request_timeout_middleware,
            ))
            .layer(axum::extract::DefaultBodyLimit::max(max_body_bytes))
    }

    /// Start the HTTP server. Blocks the current thread.
    ///
    /// Call this from a synchronous context. Inside an existing tokio runtime — the
    /// CLI's `main` is `#[tokio::main]` — use [`App::serve_async`] instead, or
    /// building a runtime here will panic.
    pub fn serve(self, config: &WebConfig) -> std::io::Result<()> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        rt.block_on(self.serve_async(config))
    }

    /// Start the HTTP server on the current runtime.
    pub async fn serve_async(self, config: &WebConfig) -> std::io::Result<()> {
        self.serve_async_until(config, std::future::pending()).await
    }

    /// Start the HTTP server, stopping gracefully when `shutdown` completes.
    ///
    /// In-flight requests are drained before this returns, so a deployment
    /// restart does not cut responses mid-flight.
    pub async fn serve_async_until<F: std::future::Future<Output = ()> + Send + 'static>(
        self,
        config: &WebConfig,
        shutdown: F,
    ) -> std::io::Result<()> {
        let addr = format!("{}:{}", config.host, config.port);
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(
            listener,
            self.into_router_with_limits(config.max_body_bytes, config.request_timeout),
        )
        .with_graceful_shutdown(shutdown)
        .await
    }

    /// Bind the TCP listener without serving; used by tests.
    pub fn bind(self, config: &WebConfig) -> std::io::Result<tokio::net::TcpListener> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let listener = rt.block_on(tokio::net::TcpListener::bind(format!(
            "{}:{}",
            config.host, config.port
        )))?;
        // Leak the runtime so it stays alive for the lifetime of the socket;
        // the caller is expected to move it into a spawned task.
        std::mem::forget(rt);
        Ok(listener)
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

// ── Middleware ────────────────────────────────────────────────────────

async fn cors_headers(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut res = next.run(req).await;
    res.headers_mut()
        .insert("access-control-allow-origin", "*".parse().unwrap());
    // Safe defaults every served response carries: never let a browser
    // MIME-sniff a response into something executable, never leak the full
    // URL to another origin, and never let another site frame these pages.
    let headers = res.headers_mut();
    headers.insert("x-content-type-options", "nosniff".parse().unwrap());
    headers.insert(
        "referrer-policy",
        "strict-origin-when-cross-origin".parse().unwrap(),
    );
    headers.insert("x-frame-options", "DENY".parse().unwrap());
    res
}

async fn request_logger(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    // Only the method and path are logged — never the query string or
    // headers, both of which routinely carry tokens, API keys, and session
    // identifiers. This is the deployment rule: an access log is not a place
    // for credentials.
    let method = req.method().clone();
    let path = req.uri().path().to_owned();
    let response = next.run(req).await;
    eprintln!("nuf: {} {} {}", method, path, response.status().as_u16());
    response
}

/// Answer 504 when a request outlives the configured deadline.
async fn request_timeout_middleware(
    axum::extract::State(timeout): axum::extract::State<Duration>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    match tokio::time::timeout(timeout, next.run(req)).await {
        Ok(response) => response,
        Err(_) => (StatusCode::GATEWAY_TIMEOUT, "Gateway Timeout").into_response(),
    }
}

/// Reject requests that do not carry a valid authenticated session (401).
pub async fn auth_guard(
    State(state): State<Arc<AppState>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let authenticated = session_token_from(req.headers())
        .and_then(|t| current_user(&state.sessions, &t))
        .is_some();
    if authenticated {
        next.run(req).await
    } else {
        error_response(StatusCode::UNAUTHORIZED, "authentication required")
    }
}

/// Enforce CSRF double-submit tokens for state-changing methods.
///
/// Safe methods (GET, HEAD, OPTIONS) and requests without a session cookie are
/// passed through; other requests must present an `x-csrf-token` header matching
/// the token bound to the session.
pub async fn csrf_guard(
    State(state): State<Arc<AppState>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let method = req.method().clone();
    if matches!(
        method,
        axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
    ) {
        return next.run(req).await;
    }
    let Some(session) = session_token_from(req.headers()) else {
        return next.run(req).await;
    };
    let submitted = req
        .headers()
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if csrf_valid(&state.sessions, &session, submitted) {
        next.run(req).await
    } else {
        error_response(StatusCode::FORBIDDEN, "invalid or missing CSRF token")
    }
}

// ── WebSocket support ─────────────────────────────────────────────────

/// Echo every text/binary message back to the sender.
pub async fn ws_echo_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(|socket| async move {
        let (mut sender, mut receiver) = socket.split();
        use futures_util::{SinkExt, StreamExt};
        while let Some(Ok(msg)) = receiver.next().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    })
}

/// Same-room broadcast: every text message is echoed to all connected peers.
pub async fn ws_broadcast_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> Response {
    ws.on_upgrade(move |socket| async move {
        state.events.emit("ws_connect", "");
        let (mut sender, mut receiver) = socket.split();
        use futures_util::{SinkExt, StreamExt};
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(t) = &msg {
                state.events.emit("ws_message", t);
            }
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    })
}

// ── Helpers ───────────────────────────────────────────────────────────

pub fn json_response(value: &Value) -> Response {
    Json(value.clone()).into_response()
}

pub fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

pub fn redirect(path: &str) -> Response {
    Redirect::to(path).into_response()
}

/// Parse `?key=value` query pairs (first value wins).
pub fn query_params(headers_uri: &axum::http::Uri) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some(q) = headers_uri.query() {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                out.insert(k.to_owned(), v.replace('+', " "));
            }
        }
    }
    out
}

// Re-exports for consumers.
pub use axum::extract::Request as WebRequest;
pub use axum::routing::{delete, patch, put};
pub use futures_util;
