/// P11 — NXL Standard Library
///
/// # Implementation status
///
/// | Module        | Status        |
/// |---------------|---------------|
/// | collections   | IMPLEMENTED   |
/// | strings       | IMPLEMENTED   |
/// | math          | IMPLEMENTED   |
/// | errors        | IMPLEMENTED   |
/// | env           | IMPLEMENTED   |
/// | process       | IMPLEMENTED   |
/// | logging       | IMPLEMENTED   |
/// | json          | IMPLEMENTED   |
/// | random        | IMPLEMENTED   |
/// | time          | IMPLEMENTED   |
/// | testing       | IMPLEMENTED   |
/// | fs            | IMPLEMENTED   |
/// | http          | IMPLEMENTED   |
/// | crypto        | IMPLEMENTED   |
/// | networking    | IMPLEMENTED   |
/// | nuf           | IMPLEMENTED   |
/// | db            | IMPLEMENTED   |
/// | concurrency   | IMPLEMENTED   |
use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::diagnostic::Diagnostic;
use crate::source::Span;

// ── StdlibError ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct StdlibError {
    pub code: &'static str,
    pub message: String,
}

impl StdlibError {
    fn new(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            code,
            message: msg.into(),
        }
    }

    /// A public constructor for other compiler modules.
    pub fn public_new(message: impl Into<String>) -> Self {
        Self::new("NXL11011", message)
    }
}

impl fmt::Display for StdlibError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}]: {}", self.code, self.message)
    }
}

impl From<StdlibError> for Box<Diagnostic> {
    fn from(e: StdlibError) -> Self {
        Box::new(Diagnostic::from(e))
    }
}

impl From<StdlibError> for Diagnostic {
    fn from(e: StdlibError) -> Self {
        Diagnostic::plain_error(e.code, e.message, Span::default())
    }
}

pub type StdResult<T> = Result<T, StdlibError>;

// ── NxlValue — universal value type for stdlib APIs ──────────────────────────

/// A dynamically-typed value that stdlib functions accept and return.
#[derive(Clone, Debug, PartialEq)]
pub enum NxlValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    List(Vec<NxlValue>),
    Map(Vec<(String, NxlValue)>),
}

impl fmt::Display for NxlValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NxlValue::Null => write!(f, "null"),
            NxlValue::Bool(b) => write!(f, "{b}"),
            NxlValue::Int(n) => write!(f, "{n}"),
            NxlValue::Float(n) => write!(f, "{n}"),
            NxlValue::Str(s) => write!(f, "{s}"),
            NxlValue::List(items) => {
                write!(f, "[")?;
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{v}")?;
                }
                write!(f, "]")
            }
            NxlValue::Map(pairs) => {
                write!(f, "{{")?;
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{k}: {v}")?;
                }
                write!(f, "}}")
            }
        }
    }
}

// ── collections ───────────────────────────────────────────────────────────────

/// NXL collections — the operations over list values.
///
/// The operations are *functional*: an operation that changes a list returns a
/// new list, because NXL copies on assignment. `append` therefore reads
/// `let scores = append(scores, 90);`.
///
/// `map` and `filter` take a function value, so they are implemented by the
/// runtimes (the VM and the JavaScript backend), not here: a plain Rust
/// function cannot call back into an NXL closure.
pub mod collections {
    use super::{NxlValue, StdResult, StdlibError};

    /// A wrong-argument error, matching the code the scalar helpers use.
    fn argument_error(message: &str) -> StdlibError {
        StdlibError::new("NXL11011", message.to_owned())
    }

    /// The number of elements in a list, or entries in a map.
    pub fn length(value: &NxlValue) -> StdResult<i64> {
        match value {
            NxlValue::List(items) => Ok(items.len() as i64),
            NxlValue::Map(pairs) => Ok(pairs.len() as i64),
            _ => Err(argument_error("expected a list or map argument")),
        }
    }

    /// Whether a list has no elements, or a map has no entries.
    pub fn is_empty(value: &NxlValue) -> StdResult<bool> {
        Ok(length(value)? == 0)
    }

    /// Whether a list contains a value. The comparison is structural, so an
    /// array of arrays compares element by element.
    pub fn contains(list: &NxlValue, value: &NxlValue) -> StdResult<bool> {
        match list {
            NxlValue::List(items) => Ok(items.iter().any(|item| item == value)),
            _ => Err(argument_error("expected a list argument")),
        }
    }

    /// A new list with the value appended.
    pub fn append(list: &NxlValue, value: &NxlValue) -> StdResult<NxlValue> {
        match list {
            NxlValue::List(items) => {
                let mut items = items.clone();
                items.push(value.clone());
                Ok(NxlValue::List(items))
            }
            _ => Err(argument_error("expected a list argument")),
        }
    }

    /// A new list holding the elements of both lists.
    pub fn concat(left: &NxlValue, right: &NxlValue) -> StdResult<NxlValue> {
        match (left, right) {
            (NxlValue::List(left), NxlValue::List(right)) => {
                let mut items = left.clone();
                items.extend(right.iter().cloned());
                Ok(NxlValue::List(items))
            }
            _ => Err(argument_error("expected two list arguments")),
        }
    }

    /// The elements of a list joined by a separator.
    pub fn join(list: &NxlValue, separator: &NxlValue) -> StdResult<NxlValue> {
        let NxlValue::List(items) = list else {
            return Err(argument_error("expected a list argument"));
        };
        let NxlValue::Str(separator) = separator else {
            return Err(argument_error("expected a String separator"));
        };
        let parts = items
            .iter()
            .map(|item| match item {
                NxlValue::Str(text) => text.clone(),
                other => other.to_string(),
            })
            .collect::<Vec<_>>();
        Ok(NxlValue::Str(parts.join(separator)))
    }

    /// A new list with the elements in the opposite order.
    pub fn reverse(list: &NxlValue) -> StdResult<NxlValue> {
        match list {
            NxlValue::List(items) => {
                let mut items = items.clone();
                items.reverse();
                Ok(NxlValue::List(items))
            }
            _ => Err(argument_error("expected a list argument")),
        }
    }

    // ── maps ─────────────────────────────────────────────────────────────
    //
    // Maps are String-keyed. Like the list operations above they are
    // functional: `insert` and `remove` return a new map, because NXL copies
    // on assignment.

    fn map_pairs(map: &NxlValue) -> StdResult<&[(String, NxlValue)]> {
        match map {
            NxlValue::Map(pairs) => Ok(pairs),
            _ => Err(argument_error("expected a map argument")),
        }
    }

    fn string_key(key: &NxlValue) -> StdResult<&str> {
        match key {
            NxlValue::Str(text) => Ok(text),
            _ => Err(argument_error("expected a String key")),
        }
    }

    /// An empty map. Values are added with [`insert`].
    pub fn empty_map() -> NxlValue {
        NxlValue::Map(Vec::new())
    }

    /// A new map with `key` bound to `value`, replacing an existing entry.
    pub fn insert(map: &NxlValue, key: &NxlValue, value: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        let key = string_key(key)?;
        let mut pairs = pairs.to_vec();
        match pairs.iter_mut().find(|(existing, _)| existing == key) {
            Some(pair) => pair.1 = value.clone(),
            None => pairs.push((key.to_owned(), value.clone())),
        }
        Ok(NxlValue::Map(pairs))
    }

    /// The value bound to `key`. A missing key is a catchable error
    /// (`NXL11018`); use [`get_or`] for a default.
    pub fn get(map: &NxlValue, key: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        let key = string_key(key)?;
        pairs
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.clone())
            .ok_or_else(|| StdlibError::new("NXL11018", format!("key '{key}' not found in map")))
    }

    /// The value bound to `key`, or `fallback` when the key is absent.
    pub fn get_or(map: &NxlValue, key: &NxlValue, fallback: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        let key = string_key(key)?;
        Ok(pairs
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.clone())
            .unwrap_or_else(|| fallback.clone()))
    }

    /// Whether the map has an entry for `key`.
    pub fn contains_key(map: &NxlValue, key: &NxlValue) -> StdResult<bool> {
        let pairs = map_pairs(map)?;
        let key = string_key(key)?;
        Ok(pairs.iter().any(|(existing, _)| existing == key))
    }

    /// A new map without `key`. Removing a missing key is a no-op.
    pub fn remove(map: &NxlValue, key: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        let key = string_key(key)?;
        let mut pairs = pairs.to_vec();
        pairs.retain(|(existing, _)| existing != key);
        Ok(NxlValue::Map(pairs))
    }

    /// The keys of a map, in insertion order.
    pub fn keys(map: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        Ok(NxlValue::List(
            pairs
                .iter()
                .map(|(key, _)| NxlValue::Str(key.clone()))
                .collect(),
        ))
    }

    /// The values of a map, in insertion order.
    pub fn values(map: &NxlValue) -> StdResult<NxlValue> {
        let pairs = map_pairs(map)?;
        Ok(NxlValue::List(
            pairs.iter().map(|(_, value)| value.clone()).collect(),
        ))
    }
}

// ── collections ───────────────────────────────────────────────────────────────

/// NXL List — ordered, growable sequence.
#[derive(Clone, Debug, Default)]
pub struct NxlList {
    items: Vec<NxlValue>,
}

impl NxlList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, v: NxlValue) {
        self.items.push(v);
    }

    pub fn pop(&mut self) -> Option<NxlValue> {
        self.items.pop()
    }

    pub fn get(&self, index: usize) -> StdResult<&NxlValue> {
        self.items.get(index).ok_or_else(|| {
            StdlibError::new(
                "NXL11001",
                format!("index {index} out of bounds (len={})", self.items.len()),
            )
        })
    }

    pub fn set(&mut self, index: usize, v: NxlValue) -> StdResult<()> {
        let len = self.items.len();
        self.items
            .get_mut(index)
            .map(|slot| *slot = v)
            .ok_or_else(|| {
                StdlibError::new(
                    "NXL11001",
                    format!("index {index} out of bounds (len={len})"),
                )
            })
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn contains(&self, v: &NxlValue) -> bool {
        self.items.contains(v)
    }

    pub fn remove(&mut self, index: usize) -> StdResult<NxlValue> {
        let len = self.items.len();
        if index >= len {
            return Err(StdlibError::new(
                "NXL11001",
                format!("index {index} out of bounds (len={len})"),
            ));
        }
        Ok(self.items.remove(index))
    }

    pub fn iter(&self) -> std::slice::Iter<'_, NxlValue> {
        self.items.iter()
    }

    pub fn to_value(&self) -> NxlValue {
        NxlValue::List(self.items.clone())
    }
}

/// NXL Map — ordered key-value store (insertion order preserved).
#[derive(Clone, Debug, Default)]
pub struct NxlMap {
    pairs: Vec<(String, NxlValue)>,
}

impl NxlMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: NxlValue) {
        let key = key.into();
        if let Some(pair) = self.pairs.iter_mut().find(|(k, _)| k == &key) {
            pair.1 = value;
        } else {
            self.pairs.push((key, value));
        }
    }

    pub fn get(&self, key: &str) -> Option<&NxlValue> {
        self.pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn remove(&mut self, key: &str) -> Option<NxlValue> {
        if let Some(pos) = self.pairs.iter().position(|(k, _)| k == key) {
            Some(self.pairs.remove(pos).1)
        } else {
            None
        }
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.pairs.iter().any(|(k, _)| k == key)
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.pairs.iter().map(|(k, _)| k.as_str())
    }

    pub fn len(&self) -> usize {
        self.pairs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    pub fn to_value(&self) -> NxlValue {
        NxlValue::Map(self.pairs.clone())
    }
}

// ── strings ───────────────────────────────────────────────────────────────────

pub mod strings {
    use super::{StdResult, StdlibError};

    pub fn to_upper(s: &str) -> String {
        s.to_uppercase()
    }
    pub fn to_lower(s: &str) -> String {
        s.to_lowercase()
    }
    pub fn trim(s: &str) -> &str {
        s.trim()
    }
    pub fn trim_start(s: &str) -> &str {
        s.trim_start()
    }
    pub fn trim_end(s: &str) -> &str {
        s.trim_end()
    }
    pub fn len(s: &str) -> usize {
        s.chars().count()
    }
    pub fn is_empty(s: &str) -> bool {
        s.is_empty()
    }
    pub fn contains(s: &str, pat: &str) -> bool {
        s.contains(pat)
    }
    pub fn starts_with(s: &str, pat: &str) -> bool {
        s.starts_with(pat)
    }
    pub fn ends_with(s: &str, pat: &str) -> bool {
        s.ends_with(pat)
    }
    pub fn replace(s: &str, from: &str, to: &str) -> String {
        s.replace(from, to)
    }
    pub fn split(s: &str, pat: &str) -> Vec<String> {
        s.split(pat).map(|p| p.to_owned()).collect()
    }
    pub fn join(parts: &[String], sep: &str) -> String {
        parts.join(sep)
    }
    pub fn repeat(s: &str, n: usize) -> String {
        s.repeat(n)
    }
    pub fn reverse(s: &str) -> String {
        s.chars().rev().collect()
    }

    pub fn char_at(s: &str, index: usize) -> StdResult<char> {
        s.chars().nth(index).ok_or_else(|| {
            StdlibError::new("NXL11002", format!("char index {index} out of bounds"))
        })
    }

    pub fn substring(s: &str, start: usize, end: usize) -> StdResult<String> {
        let chars: Vec<char> = s.chars().collect();
        if start > end || end > chars.len() {
            return Err(StdlibError::new(
                "NXL11002",
                format!(
                    "substring [{start}..{end}] out of bounds (len={})",
                    chars.len()
                ),
            ));
        }
        Ok(chars[start..end].iter().collect())
    }

    pub fn parse_int(s: &str) -> StdResult<i64> {
        s.trim()
            .parse::<i64>()
            .map_err(|_| StdlibError::new("NXL11003", format!("cannot parse '{s}' as Int")))
    }

    pub fn parse_float(s: &str) -> StdResult<f64> {
        s.trim()
            .parse::<f64>()
            .map_err(|_| StdlibError::new("NXL11003", format!("cannot parse '{s}' as Float")))
    }

    pub fn pad_left(s: &str, width: usize, ch: char) -> String {
        let n = s.chars().count();
        if n >= width {
            return s.to_owned();
        }
        let pad: String = std::iter::repeat_n(ch, width - n).collect();
        format!("{pad}{s}")
    }

    pub fn pad_right(s: &str, width: usize, ch: char) -> String {
        let n = s.chars().count();
        if n >= width {
            return s.to_owned();
        }
        let pad: String = std::iter::repeat_n(ch, width - n).collect();
        format!("{s}{pad}")
    }
}

// ── math ──────────────────────────────────────────────────────────────────────

pub mod math {
    pub const PI: f64 = std::f64::consts::PI;
    pub const E: f64 = std::f64::consts::E;
    pub const TAU: f64 = std::f64::consts::TAU;
    pub const INFINITY: f64 = f64::INFINITY;
    pub const NAN: f64 = f64::NAN;

    pub fn abs_int(n: i64) -> i64 {
        n.abs()
    }
    pub fn abs_float(n: f64) -> f64 {
        n.abs()
    }
    pub fn sqrt(n: f64) -> f64 {
        n.sqrt()
    }
    pub fn cbrt(n: f64) -> f64 {
        n.cbrt()
    }
    pub fn pow_int(base: i64, exp: u32) -> i64 {
        base.pow(exp)
    }
    pub fn pow_float(base: f64, exp: f64) -> f64 {
        base.powf(exp)
    }
    pub fn exp(n: f64) -> f64 {
        n.exp()
    }
    pub fn ln(n: f64) -> f64 {
        n.ln()
    }
    pub fn log2(n: f64) -> f64 {
        n.log2()
    }
    pub fn log10(n: f64) -> f64 {
        n.log10()
    }
    pub fn floor(n: f64) -> f64 {
        n.floor()
    }
    pub fn ceil(n: f64) -> f64 {
        n.ceil()
    }
    pub fn round(n: f64) -> f64 {
        n.round()
    }
    pub fn trunc(n: f64) -> f64 {
        n.trunc()
    }
    pub fn sin(n: f64) -> f64 {
        n.sin()
    }
    pub fn cos(n: f64) -> f64 {
        n.cos()
    }
    pub fn tan(n: f64) -> f64 {
        n.tan()
    }
    pub fn asin(n: f64) -> f64 {
        n.asin()
    }
    pub fn acos(n: f64) -> f64 {
        n.acos()
    }
    pub fn atan(n: f64) -> f64 {
        n.atan()
    }
    pub fn atan2(y: f64, x: f64) -> f64 {
        y.atan2(x)
    }
    pub fn min_int(a: i64, b: i64) -> i64 {
        a.min(b)
    }
    pub fn max_int(a: i64, b: i64) -> i64 {
        a.max(b)
    }
    pub fn min_float(a: f64, b: f64) -> f64 {
        a.min(b)
    }
    pub fn max_float(a: f64, b: f64) -> f64 {
        a.max(b)
    }
    pub fn clamp_int(v: i64, lo: i64, hi: i64) -> i64 {
        v.clamp(lo, hi)
    }
    pub fn clamp_float(v: f64, lo: f64, hi: f64) -> f64 {
        v.clamp(lo, hi)
    }
    pub fn is_nan(n: f64) -> bool {
        n.is_nan()
    }
    pub fn is_infinite(n: f64) -> bool {
        n.is_infinite()
    }
    pub fn is_finite(n: f64) -> bool {
        n.is_finite()
    }
    pub fn to_radians(deg: f64) -> f64 {
        deg.to_radians()
    }
    pub fn to_degrees(rad: f64) -> f64 {
        rad.to_degrees()
    }
    pub fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }
    pub fn lcm(a: u64, b: u64) -> u64 {
        if a == 0 || b == 0 {
            0
        } else {
            a / gcd(a, b) * b
        }
    }
}

// ── env ───────────────────────────────────────────────────────────────────────

pub mod env {
    use super::{StdResult, StdlibError};

    pub fn get_var(key: &str) -> StdResult<String> {
        std::env::var(key).map_err(|_| {
            StdlibError::new("NXL11004", format!("environment variable '{key}' not set"))
        })
    }

    pub fn get_var_or(key: &str, default: &str) -> String {
        std::env::var(key).unwrap_or_else(|_| default.to_owned())
    }

    pub fn set_var(key: &str, value: &str) {
        // Safety: single-threaded stdlib context; documented limitation.
        unsafe {
            std::env::set_var(key, value);
        }
    }

    pub fn remove_var(key: &str) {
        unsafe {
            std::env::remove_var(key);
        }
    }

    pub fn vars() -> Vec<(String, String)> {
        std::env::vars().collect()
    }

    pub fn current_dir() -> StdResult<String> {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(|e| StdlibError::new("NXL11004", e.to_string()))
    }

    pub fn args() -> Vec<String> {
        std::env::args().collect()
    }
}

// ── process ───────────────────────────────────────────────────────────────────

pub mod process {
    use super::{StdResult, StdlibError};

    #[derive(Debug, Clone)]
    pub struct ProcessOutput {
        pub stdout: String,
        pub stderr: String,
        pub exit_code: i32,
    }

    impl ProcessOutput {
        pub fn success(&self) -> bool {
            self.exit_code == 0
        }
    }

    pub fn run(program: &str, args: &[&str]) -> StdResult<ProcessOutput> {
        let output = std::process::Command::new(program)
            .args(args)
            .output()
            .map_err(|e| StdlibError::new("NXL11005", format!("failed to run '{program}': {e}")))?;
        Ok(ProcessOutput {
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            exit_code: output.status.code().unwrap_or(-1),
        })
    }

    pub fn exit(code: i32) -> ! {
        std::process::exit(code)
    }
}

// ── logging ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

pub struct Logger {
    pub name: String,
    pub min_level: LogLevel,
}

impl Logger {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            min_level: LogLevel::Info,
        }
    }

    pub fn with_level(mut self, level: LogLevel) -> Self {
        self.min_level = level;
        self
    }

    fn log(&self, level: LogLevel, msg: &str) {
        if level >= self.min_level {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::ZERO)
                .as_secs();
            eprintln!("[{ts}] {level} [{}] {msg}", self.name);
        }
    }

    pub fn debug(&self, msg: &str) {
        self.log(LogLevel::Debug, msg);
    }
    pub fn info(&self, msg: &str) {
        self.log(LogLevel::Info, msg);
    }
    pub fn warn(&self, msg: &str) {
        self.log(LogLevel::Warn, msg);
    }
    pub fn error(&self, msg: &str) {
        self.log(LogLevel::Error, msg);
    }
}

// ── json ──────────────────────────────────────────────────────────────────────

pub mod json {
    use super::{NxlValue, StdResult, StdlibError};

    /// Serialize an `NxlValue` to a JSON string.
    pub fn stringify(value: &NxlValue) -> String {
        match value {
            NxlValue::Null => "null".to_owned(),
            NxlValue::Bool(b) => b.to_string(),
            NxlValue::Int(n) => n.to_string(),
            NxlValue::Float(n) => {
                if n.is_nan() || n.is_infinite() {
                    "null".to_owned()
                } else {
                    format!("{n}")
                }
            }
            NxlValue::Str(s) => format!("\"{}\"", escape_str(s)),
            NxlValue::List(items) => {
                let inner: Vec<String> = items.iter().map(stringify).collect();
                format!("[{}]", inner.join(","))
            }
            NxlValue::Map(pairs) => {
                let inner: Vec<String> = pairs
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", escape_str(k), stringify(v)))
                    .collect();
                format!("{{{}}}", inner.join(","))
            }
        }
    }

    fn escape_str(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\u{08}' => out.push_str("\\b"),
                '\u{0c}' => out.push_str("\\f"),
                c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out
    }

    /// Parse a JSON string into an `NxlValue`.
    pub fn parse(input: &str) -> StdResult<NxlValue> {
        let input = input.trim();
        let mut pos = 0;
        let value = parse_value(input, &mut pos)
            .ok_or_else(|| StdlibError::new("NXL11006", format!("invalid JSON: {input}")))?;
        skip_ws(input, &mut pos);
        if pos != input.len() {
            return Err(StdlibError::new(
                "NXL11006",
                format!("invalid JSON: trailing data after value in {input}"),
            ));
        }
        Ok(value)
    }

    fn parse_value(s: &str, pos: &mut usize) -> Option<NxlValue> {
        skip_ws(s, pos);
        let ch = s.as_bytes().get(*pos)?;
        match ch {
            b'n' if s.as_bytes()[*pos..].starts_with(b"null") => {
                *pos += 4;
                Some(NxlValue::Null)
            }
            b't' if s.as_bytes()[*pos..].starts_with(b"true") => {
                *pos += 4;
                Some(NxlValue::Bool(true))
            }
            b'f' if s.as_bytes()[*pos..].starts_with(b"false") => {
                *pos += 5;
                Some(NxlValue::Bool(false))
            }
            b'"' => parse_string(s, pos).map(NxlValue::Str),
            b'[' => parse_array(s, pos),
            b'{' => parse_object(s, pos),
            b'-' | b'0'..=b'9' => parse_number(s, pos),
            _ => None,
        }
    }

    fn skip_ws(s: &str, pos: &mut usize) {
        while *pos < s.len() && matches!(s.as_bytes()[*pos], b' ' | b'\t' | b'\n' | b'\r') {
            *pos += 1;
        }
    }

    fn parse_hex4(s: &[u8], pos: &mut usize) -> Option<u32> {
        if *pos + 4 > s.len() {
            return None;
        }
        let mut value: u32 = 0;
        for _ in 0..4 {
            let byte = s[*pos];
            *pos += 1;
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a' + 10),
                b'A'..=b'F' => u32::from(byte - b'A' + 10),
                _ => return None,
            };
            value = value * 16 + digit;
        }
        Some(value)
    }

    fn parse_string(s: &str, pos: &mut usize) -> Option<String> {
        if s.as_bytes().get(*pos)? != &b'"' {
            return None;
        }
        *pos += 1;
        let mut out = String::new();
        while *pos < s.len() {
            let ch = s.as_bytes()[*pos];
            if ch == b'"' {
                *pos += 1;
                return Some(out);
            }
            if ch == b'\\' {
                *pos += 1;
                match s.as_bytes().get(*pos)? {
                    b'"' => {
                        out.push('"');
                        *pos += 1;
                    }
                    b'\\' => {
                        out.push('\\');
                        *pos += 1;
                    }
                    b'/' => {
                        out.push('/');
                        *pos += 1;
                    }
                    b'b' => {
                        out.push('\u{08}');
                        *pos += 1;
                    }
                    b'f' => {
                        out.push('\u{0c}');
                        *pos += 1;
                    }
                    b'n' => {
                        out.push('\n');
                        *pos += 1;
                    }
                    b'r' => {
                        out.push('\r');
                        *pos += 1;
                    }
                    b't' => {
                        out.push('\t');
                        *pos += 1;
                    }
                    b'u' => {
                        *pos += 1;
                        let value = parse_hex4(s.as_bytes(), pos)?;
                        if (0xD800..=0xDBFF).contains(&value) {
                            if !s.as_bytes()[*pos..].starts_with(b"\\u") {
                                return None;
                            }
                            *pos += 2;
                            let low = parse_hex4(s.as_bytes(), pos)?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return None;
                            }
                            let code = 0x10000 + (((value - 0xD800) << 10) | (low - 0xDC00));
                            out.push(char::from_u32(code)?);
                        } else if (0xDC00..=0xDFFF).contains(&value) {
                            return None;
                        } else {
                            out.push(char::from_u32(value)?);
                        }
                    }
                    _ => return None,
                }
            } else {
                let next = s[*pos..].chars().next()?;
                out.push(next);
                *pos += next.len_utf8();
            }
        }
        None
    }

    fn parse_number(s: &str, pos: &mut usize) -> Option<NxlValue> {
        let start = *pos;
        if s.as_bytes().get(*pos) == Some(&b'-') {
            *pos += 1;
        }
        while *pos < s.len() && s.as_bytes()[*pos].is_ascii_digit() {
            *pos += 1;
        }
        let is_float = *pos < s.len()
            && (s.as_bytes()[*pos] == b'.'
                || s.as_bytes()[*pos] == b'e'
                || s.as_bytes()[*pos] == b'E');
        if is_float {
            if *pos < s.len() && s.as_bytes()[*pos] == b'.' {
                *pos += 1;
                while *pos < s.len() && s.as_bytes()[*pos].is_ascii_digit() {
                    *pos += 1;
                }
            }
            if *pos < s.len() && (s.as_bytes()[*pos] == b'e' || s.as_bytes()[*pos] == b'E') {
                *pos += 1;
                if *pos < s.len() && (s.as_bytes()[*pos] == b'+' || s.as_bytes()[*pos] == b'-') {
                    *pos += 1;
                }
                while *pos < s.len() && s.as_bytes()[*pos].is_ascii_digit() {
                    *pos += 1;
                }
            }
            s[start..*pos].parse::<f64>().ok().map(NxlValue::Float)
        } else {
            s[start..*pos].parse::<i64>().ok().map(NxlValue::Int)
        }
    }

    fn parse_array(s: &str, pos: &mut usize) -> Option<NxlValue> {
        *pos += 1; // '['
        let mut items = Vec::new();
        skip_ws(s, pos);
        if s.as_bytes().get(*pos) == Some(&b']') {
            *pos += 1;
            return Some(NxlValue::List(items));
        }
        loop {
            items.push(parse_value(s, pos)?);
            skip_ws(s, pos);
            match s.as_bytes().get(*pos)? {
                b',' => {
                    *pos += 1;
                }
                b']' => {
                    *pos += 1;
                    return Some(NxlValue::List(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_object(s: &str, pos: &mut usize) -> Option<NxlValue> {
        *pos += 1; // '{'
        let mut pairs = Vec::new();
        skip_ws(s, pos);
        if s.as_bytes().get(*pos) == Some(&b'}') {
            *pos += 1;
            return Some(NxlValue::Map(pairs));
        }
        loop {
            skip_ws(s, pos);
            let key = parse_string(s, pos)?;
            skip_ws(s, pos);
            if s.as_bytes().get(*pos)? != &b':' {
                return None;
            }
            *pos += 1;
            let val = parse_value(s, pos)?;
            pairs.push((key, val));
            skip_ws(s, pos);
            match s.as_bytes().get(*pos)? {
                b',' => {
                    *pos += 1;
                }
                b'}' => {
                    *pos += 1;
                    return Some(NxlValue::Map(pairs));
                }
                _ => return None,
            }
        }
    }
}

// ── random ────────────────────────────────────────────────────────────────────

/// A simple LCG pseudo-random number generator.
///
/// Not cryptographically secure. For crypto-quality randomness use P16 crypto module.
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9e3779b97f4a7c15,
        }
    }

    pub fn from_entropy() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .subsec_nanos() as u64;
        Self::new(seed)
    }

    fn next_u64(&mut self) -> u64 {
        // xorshift64
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    pub fn next_bool(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    pub fn next_int(&mut self, lo: i64, hi: i64) -> i64 {
        assert!(lo <= hi);
        if lo == hi {
            return lo;
        }
        let range = (hi - lo + 1) as u64;
        lo + (self.next_u64() % range) as i64
    }

    pub fn next_float(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let n = slice.len();
        for i in (1..n).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }

    pub fn choose<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            return None;
        }
        Some(&slice[(self.next_u64() as usize) % slice.len()])
    }
}

// ── time ──────────────────────────────────────────────────────────────────────

pub mod time {
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    /// Unix timestamp in seconds.
    pub fn now_secs() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_secs()
    }

    /// Unix timestamp in milliseconds.
    pub fn now_millis() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_millis()
    }

    /// Unix timestamp in microseconds.
    pub fn now_micros() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO)
            .as_micros()
    }

    /// Sleep for the given number of milliseconds.
    pub fn sleep_ms(ms: u64) {
        std::thread::sleep(Duration::from_millis(ms));
    }

    /// A monotonic stopwatch.
    pub struct Stopwatch {
        start: Instant,
    }

    impl Stopwatch {
        pub fn start() -> Self {
            Self {
                start: Instant::now(),
            }
        }
        pub fn elapsed_ms(&self) -> u128 {
            self.start.elapsed().as_millis()
        }
        pub fn elapsed_us(&self) -> u128 {
            self.start.elapsed().as_micros()
        }
    }
}

// ── execution policy and filesystem confinement (Programme C1) ───────────────

/// Where an NXL program is running, for the approved C1 security policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionPolicy {
    /// CLI programs: trusted developer code. Loopback and private ranges stay
    /// reachable for local development; link-local, metadata, unspecified,
    /// broadcast and multicast destinations are blocked.
    Cli,
    /// NUF request handlers: untrusted input. Loopback, private, link-local,
    /// metadata, unspecified and multicast destinations are additionally
    /// blocked, and filesystem access is confined to the project root.
    Strict,
}

thread_local! {
    static CURRENT_POLICY: std::cell::Cell<ExecutionPolicy> =
        const { std::cell::Cell::new(ExecutionPolicy::Cli) };
    static FS_ROOT: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// The policy installed for the current thread.
pub fn current_policy() -> ExecutionPolicy {
    CURRENT_POLICY.with(|policy| policy.get())
}

fn current_fs_root() -> Option<std::path::PathBuf> {
    FS_ROOT.with(|root| root.borrow().clone())
}

/// A snapshot of the execution security context: the policy plus the
/// filesystem root it is confined to.
///
/// Thread-local state is per-thread, so every thread the runtime creates must
/// receive a copy of its parent's context explicitly ([`ExecContext::current`]
/// in the parent, [`ExecutionContextGuard::install`] in the child). Otherwise a
/// strict NUF handler silently downgrades to CLI permissions inside spawned
/// tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecContext {
    policy: ExecutionPolicy,
    fs_root: Option<std::path::PathBuf>,
}

impl ExecContext {
    /// The context installed on the current thread.
    pub fn current() -> Self {
        Self {
            policy: CURRENT_POLICY.with(|policy| policy.get()),
            fs_root: FS_ROOT.with(|slot| slot.borrow().clone()),
        }
    }

    pub fn policy(&self) -> ExecutionPolicy {
        self.policy
    }

    pub fn fs_root(&self) -> Option<&std::path::Path> {
        self.fs_root.as_deref()
    }
}

/// Installs a security context for the current thread and restores the
/// previous one on drop (including on panic). The NUF handler path and every
/// spawned thread use this; CLI execution keeps the defaults.
pub struct ExecutionContextGuard {
    previous_policy: ExecutionPolicy,
    previous_root: Option<std::path::PathBuf>,
}

impl ExecutionContextGuard {
    /// Install an explicit context, e.g. the parent's snapshot in a new thread.
    pub fn install(context: ExecContext) -> Self {
        let previous_policy = CURRENT_POLICY.with(|policy| policy.replace(context.policy));
        let previous_root = FS_ROOT.with(|slot| slot.replace(context.fs_root));
        Self {
            previous_policy,
            previous_root,
        }
    }

    /// Strict policy with filesystem confined to `root` (FS-1 rule 1).
    pub fn for_handler(root: &std::path::Path) -> Self {
        Self::install(ExecContext {
            policy: ExecutionPolicy::Strict,
            fs_root: Some(root.to_path_buf()),
        })
    }

    /// Strict policy without changing the filesystem root (tests).
    pub fn strict() -> Self {
        let mut context = ExecContext::current();
        context.policy = ExecutionPolicy::Strict;
        Self::install(context)
    }
}

impl Drop for ExecutionContextGuard {
    fn drop(&mut self) {
        CURRENT_POLICY.with(|policy| policy.set(self.previous_policy));
        let previous = self.previous_root.take();
        FS_ROOT.with(|slot| *slot.borrow_mut() = previous);
    }
}

/// True when `ip` must not be contacted under `policy`.
///
/// IPv4-mapped IPv6 addresses are judged as the IPv4 address they carry, so
/// `::ffff:127.0.0.1` cannot bypass a loopback block.
pub fn blocked_destination(ip: std::net::IpAddr, policy: ExecutionPolicy) -> bool {
    use std::net::IpAddr;
    match ip {
        IpAddr::V4(v4) => {
            v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_unspecified()
                || v4.octets()[0] == 0
                || (policy == ExecutionPolicy::Strict
                    && (v4.is_loopback()
                        || v4.is_private()
                        || (v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1]))))
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return blocked_destination(IpAddr::V4(mapped), policy);
            }
            v6.is_unspecified()
                || v6.is_multicast()
                || v6.is_unicast_link_local()
                || (policy == ExecutionPolicy::Strict && (v6.is_loopback() || v6.is_unique_local()))
        }
    }
}

/// Resolve a path requested by an NXL program under the approved FS-1 policy.
///
/// NUF handlers: absolute paths refused, relative paths confined to the
/// project root. CLI: absolute paths unchanged, relative paths confined to
/// the working directory. `NXL_FS_STRICT=1` opts the CLI into refusing
/// absolute paths as well.
pub fn resolve_fs_path(user: &str) -> Result<std::path::PathBuf, String> {
    let path = std::path::Path::new(user);
    match current_fs_root() {
        Some(root) => {
            if path.is_absolute() {
                return Err("absolute paths are not allowed in web handlers".to_owned());
            }
            confined_join(&root, user)
        }
        None => {
            if path.is_absolute() {
                if strict_cli_mode() {
                    return Err("absolute paths are disabled by NXL_FS_STRICT".to_owned());
                }
                return Ok(path.to_path_buf());
            }
            let cwd = std::env::current_dir()
                .map_err(|e| format!("cannot determine the working directory: {e}"))?;
            confined_join(&cwd, user)
        }
    }
}

/// Whether the opt-in strict CLI filesystem mode is on (FS-1 rule 4).
pub fn strict_cli_mode() -> bool {
    std::env::var("NXL_FS_STRICT")
        .map(|value| value == "1")
        .unwrap_or(false)
}

/// Join `user` under `root`, rejecting lexical and symlink escapes.
fn confined_join(root: &std::path::Path, user: &str) -> Result<std::path::PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("cannot resolve the allowed root: {e}"))?;
    let joined = crate::security::safe_join(&root, user)
        .ok_or_else(|| "path escapes the allowed root".to_owned())?;
    // The deepest existing ancestor must canonicalize inside the root: this
    // defeats symlinked directories and files, not just `..`. A symlink
    // swapped in after this check is a documented TOCTOU residual risk.
    let mut probe = joined.as_path();
    while !probe.exists() {
        match probe.parent() {
            Some(parent) => probe = parent,
            None => break,
        }
    }
    let resolved = probe
        .canonicalize()
        .map_err(|e| format!("cannot resolve path: {e}"))?;
    if !resolved.starts_with(&root) {
        return Err("path escapes the allowed root".to_owned());
    }
    Ok(joined)
}

// ── fs ────────────────────────────────────────────────────────────────────────

pub mod fs {
    use super::{resolve_fs_path, StdResult, StdlibError};

    fn policy_error(message: String) -> StdlibError {
        StdlibError::new("NXL11013", message)
    }

    fn resolved(path: &str) -> StdResult<std::path::PathBuf> {
        resolve_fs_path(path).map_err(policy_error)
    }

    pub fn read_to_string(path: &str) -> StdResult<String> {
        let path_buf = resolved(path)?;
        std::fs::read_to_string(&path_buf)
            .map_err(|e| StdlibError::new("NXL11007", format!("read '{path}': {e}")))
    }

    pub fn write_string(path: &str, content: &str) -> StdResult<()> {
        let path_buf = resolved(path)?;
        std::fs::write(&path_buf, content)
            .map_err(|e| StdlibError::new("NXL11007", format!("write '{path}': {e}")))
    }

    pub fn append_string(path: &str, content: &str) -> StdResult<()> {
        use std::io::Write;
        let path_buf = resolved(path)?;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path_buf)
            .map_err(|e| StdlibError::new("NXL11007", format!("open '{path}': {e}")))?;
        file.write_all(content.as_bytes())
            .map_err(|e| StdlibError::new("NXL11007", format!("append '{path}': {e}")))
    }

    pub fn exists(path: &str) -> bool {
        resolved(path).map(|p| p.exists()).unwrap_or(false)
    }
    pub fn is_file(path: &str) -> bool {
        resolved(path).map(|p| p.is_file()).unwrap_or(false)
    }
    pub fn is_dir(path: &str) -> bool {
        resolved(path).map(|p| p.is_dir()).unwrap_or(false)
    }

    pub fn create_dir(path: &str) -> StdResult<()> {
        let path_buf = resolved(path)?;
        std::fs::create_dir_all(&path_buf)
            .map_err(|e| StdlibError::new("NXL11007", format!("mkdir '{path}': {e}")))
    }

    pub fn remove_file(path: &str) -> StdResult<()> {
        let path_buf = resolved(path)?;
        std::fs::remove_file(&path_buf)
            .map_err(|e| StdlibError::new("NXL11007", format!("remove '{path}': {e}")))
    }

    pub fn list_dir(path: &str) -> StdResult<Vec<String>> {
        let path_buf = resolved(path)?;
        std::fs::read_dir(&path_buf)
            .map_err(|e| StdlibError::new("NXL11007", format!("readdir '{path}': {e}")))?
            .map(|entry| {
                entry
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .map_err(|e| StdlibError::new("NXL11007", e.to_string()))
            })
            .collect()
    }

    pub fn file_size(path: &str) -> StdResult<u64> {
        let path_buf = resolved(path)?;
        std::fs::metadata(&path_buf)
            .map(|m| m.len())
            .map_err(|e| StdlibError::new("NXL11007", format!("metadata '{path}': {e}")))
    }
}

// ── testing ───────────────────────────────────────────────────────────────────

/// Lightweight test assertion helpers for NXL test code.
pub mod testing {
    use super::{NxlValue, StdResult, StdlibError};

    pub fn assert_eq(left: &NxlValue, right: &NxlValue) -> StdResult<()> {
        if left == right {
            Ok(())
        } else {
            Err(StdlibError::new(
                "NXL11008",
                format!("assertion failed: {left} != {right}"),
            ))
        }
    }

    pub fn assert_ne(left: &NxlValue, right: &NxlValue) -> StdResult<()> {
        if left != right {
            Ok(())
        } else {
            Err(StdlibError::new(
                "NXL11008",
                format!("assertion failed: expected values to differ, both are {left}"),
            ))
        }
    }

    pub fn assert_true(value: bool, msg: &str) -> StdResult<()> {
        if value {
            Ok(())
        } else {
            Err(StdlibError::new(
                "NXL11008",
                format!("assertion failed: {msg}"),
            ))
        }
    }

    pub fn assert_false(value: bool, msg: &str) -> StdResult<()> {
        assert_true(!value, msg)
    }

    pub fn assert_ok<T>(result: &StdResult<T>) -> StdResult<()> {
        if result.is_ok() {
            Ok(())
        } else {
            Err(StdlibError::new(
                "NXL11008",
                "expected Ok, got Err".to_owned(),
            ))
        }
    }

    pub fn assert_err<T>(result: &StdResult<T>) -> StdResult<()> {
        if result.is_err() {
            Ok(())
        } else {
            Err(StdlibError::new(
                "NXL11008",
                "expected Err, got Ok".to_owned(),
            ))
        }
    }

    /// Run a named test closure, returning a pass/fail report.
    pub fn run_test(name: &str, f: impl FnOnce() -> StdResult<()>) -> TestResult {
        match f() {
            Ok(()) => TestResult {
                name: name.to_owned(),
                passed: true,
                message: None,
            },
            Err(e) => TestResult {
                name: name.to_owned(),
                passed: false,
                message: Some(e.message),
            },
        }
    }

    #[derive(Debug)]
    pub struct TestResult {
        pub name: String,
        pub passed: bool,
        pub message: Option<String>,
    }

    impl TestResult {
        pub fn is_pass(&self) -> bool {
            self.passed
        }
    }
}

// ── crypto ────────────────────────────────────────────────────────────────────

/// Cryptographic hashing and byte-level encodings.
///
/// SHA-256 uses the vetted `sha2` crate rather than a hand-written
/// implementation. Hex and base64 are plain encodings, not cryptographic
/// primitives, so they are implemented directly. Every function operates on
/// the UTF-8 bytes of its input and is mirrored byte-for-byte by the
/// JavaScript backend so the VM and Node agree.
pub mod crypto {
    use super::{StdResult, StdlibError};
    use sha2::{Digest, Sha256};

    const B64_ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    /// Lowercase hex encoding of the UTF-8 bytes of `s`.
    pub fn hex_encode(s: &str) -> String {
        let mut out = String::with_capacity(s.len() * 2);
        for byte in s.as_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }

    /// Decode a hex string back into the UTF-8 text it encodes. Errors on an
    /// odd length, a non-hex character, or bytes that are not valid UTF-8.
    pub fn hex_decode(s: &str) -> StdResult<String> {
        if !s.len().is_multiple_of(2) {
            return Err(StdlibError::new(
                "NXL11009",
                "hex string has an odd length".to_owned(),
            ));
        }
        let bytes = s.as_bytes();
        let mut out = Vec::with_capacity(s.len() / 2);
        for pair in bytes.chunks(2) {
            let hi = hex_val(pair[0]).ok_or_else(|| {
                StdlibError::new(
                    "NXL11009",
                    format!("invalid hex character '{}'", pair[0] as char),
                )
            })?;
            let lo = hex_val(pair[1]).ok_or_else(|| {
                StdlibError::new(
                    "NXL11009",
                    format!("invalid hex character '{}'", pair[1] as char),
                )
            })?;
            out.push((hi << 4) | lo);
        }
        String::from_utf8(out).map_err(|_| {
            StdlibError::new(
                "NXL11009",
                "hex string does not decode to valid UTF-8".to_owned(),
            )
        })
    }

    fn hex_val(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    /// Standard base64 (with padding) of the UTF-8 bytes of `s`.
    pub fn base64_encode(s: &str) -> String {
        let bytes = s.as_bytes();
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = *chunk.get(1).unwrap_or(&0) as u32;
            let b2 = *chunk.get(2).unwrap_or(&0) as u32;
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(B64_ALPHABET[(triple >> 18 & 0x3F) as usize] as char);
            out.push(B64_ALPHABET[(triple >> 12 & 0x3F) as usize] as char);
            out.push(if chunk.len() > 1 {
                B64_ALPHABET[(triple >> 6 & 0x3F) as usize] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                B64_ALPHABET[(triple & 0x3F) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    /// Decode standard base64 back into the UTF-8 text it encodes. Errors on
    /// invalid base64 or bytes that are not valid UTF-8.
    pub fn base64_decode(s: &str) -> StdResult<String> {
        if !s.len().is_multiple_of(4) {
            return Err(StdlibError::new(
                "NXL11009",
                "base64 string length must be a multiple of 4".to_owned(),
            ));
        }
        let mut out = Vec::with_capacity(s.len() / 4 * 3);
        for chunk in s.as_bytes().chunks(4) {
            // '=' may only appear as one or two trailing characters, never in
            // the first two positions of a block.
            let first_pad = chunk.iter().position(|&b| b == b'=');
            let pad = first_pad.map_or(0, |i| 4 - i);
            if pad > 2 {
                return Err(StdlibError::new(
                    "NXL11009",
                    "invalid base64 padding".to_owned(),
                ));
            }
            if let Some(i) = first_pad {
                if chunk[i..].iter().any(|&b| b != b'=') {
                    return Err(StdlibError::new(
                        "NXL11009",
                        "invalid base64 padding".to_owned(),
                    ));
                }
            }
            let mut acc: u32 = 0;
            for &b in chunk.iter() {
                let val = if b == b'=' {
                    0
                } else {
                    B64_ALPHABET.iter().position(|&c| c == b).ok_or_else(|| {
                        StdlibError::new(
                            "NXL11009",
                            format!("invalid base64 character '{}'", b as char),
                        )
                    })? as u32
                };
                acc = (acc << 6) | val;
            }
            out.push((acc >> 16) as u8);
            if pad < 2 {
                out.push((acc >> 8) as u8);
            }
            if pad < 1 {
                out.push(acc as u8);
            }
        }
        String::from_utf8(out).map_err(|_| {
            StdlibError::new(
                "NXL11009",
                "base64 string does not decode to valid UTF-8".to_owned(),
            )
        })
    }

    /// Lowercase hex SHA-256 digest of the UTF-8 bytes of `s`.
    pub fn sha256_hex(s: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(s.as_bytes());
        let digest = hasher.finalize();
        let mut out = String::with_capacity(64);
        for byte in digest {
            out.push_str(&format!("{byte:02x}"));
        }
        out
    }
}

/// Blocking HTTP/1.1 client.
///
/// A deliberately small hand-rolled client over `std::net::TcpStream`: no
/// extra dependencies and no TLS. Only `http://` URLs are accepted;
/// `https://` fails with a catchable error that names the limitation, so the
/// missing TLS support is never silent. Requests send `Connection: close`
/// and reading stops as soon as the message is complete (Content-Length,
/// chunked, or read-to-EOF bodies). Responses are held in memory and capped
/// at [`MAX_RESPONSE_BYTES`]. Redirects are returned as-is, never followed,
/// and bodies are decoded to text with UTF-8 replacement characters.
///
/// The JavaScript backend has no synchronous fetch, so these functions are
/// rejected at compile time there (NXL2007) and run only on the VM.
pub mod http {
    use std::io::{ErrorKind, Read, Write};
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;

    use super::{NxlValue, StdResult, StdlibError};

    /// Upper bound on a buffered response (headers included); larger
    /// responses fail with a catchable error instead of exhausting memory.
    pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
    /// Connect and per-read deadline for [`request`]; `get`/`post` use it.
    pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

    fn net_err(message: String) -> StdlibError {
        StdlibError::new("NXL11012", message)
    }

    /// A parsed `http://` URL: authority plus request target.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Url {
        pub host: String,
        pub port: u16,
        pub path: String,
    }

    /// Parse `http://host[:port][/path][?query]`. IPv6 hosts need brackets
    /// (`http://[::1]:8080/`); fragments are stripped (they never reach the
    /// server). `https://` is recognised specifically so the error can name
    /// TLS rather than report a generic scheme failure.
    pub fn parse_url(url: &str) -> StdResult<Url> {
        let rest = url.strip_prefix("http://").ok_or_else(|| {
            if url.starts_with("https://") {
                net_err(
                    "https (TLS) is not supported by std::http yet; use http:// or a local server"
                        .to_owned(),
                )
            } else {
                net_err(format!(
                    "invalid URL '{url}': expected http://host[:port][/path]"
                ))
            }
        })?;
        let rest = rest.split('#').next().unwrap_or("");
        let (authority, target) = match rest.find(['/', '?']) {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, ""),
        };
        if authority.is_empty() {
            return Err(net_err(format!("invalid URL '{url}': missing host")));
        }
        let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
            let close = inner.find(']').ok_or_else(|| {
                net_err(format!("invalid URL '{url}': unterminated IPv6 literal"))
            })?;
            let host = &inner[..close];
            if host.is_empty() {
                return Err(net_err(format!("invalid URL '{url}': missing host")));
            }
            let tail = &inner[close + 1..];
            let port = match tail {
                "" => 80,
                _ if tail.starts_with(':') && tail.len() > 1 => parse_port(&tail[1..], url)?,
                _ => {
                    return Err(net_err(format!(
                        "invalid URL '{url}': expected ':port' after the IPv6 literal"
                    )))
                }
            };
            (host, port)
        } else if authority.matches(':').count() > 1 {
            return Err(net_err(format!(
                "invalid URL '{url}': IPv6 hosts must be written as [{authority}]"
            )));
        } else if let Some((host, port_text)) = authority.split_once(':') {
            if host.is_empty() {
                return Err(net_err(format!("invalid URL '{url}': missing host")));
            }
            if port_text.is_empty() {
                return Err(net_err(format!("invalid URL '{url}': empty port")));
            }
            (host, parse_port(port_text, url)?)
        } else {
            (authority, 80)
        };
        let path = if target.is_empty() {
            "/".to_owned()
        } else if target.starts_with('?') {
            // A query with no path still needs the "/" separator.
            format!("/{target}")
        } else {
            target.to_owned()
        };
        Ok(Url {
            host: host.to_owned(),
            port,
            path,
        })
    }

    fn parse_port(text: &str, url: &str) -> StdResult<u16> {
        text.parse::<u16>().map_err(|_| {
            net_err(format!(
                "invalid URL '{url}': port '{text}' is not a number"
            ))
        })
    }

    /// A parsed response: status code, headers as received, decoded body.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Response {
        pub status: i64,
        pub headers: Vec<(String, String)>,
        pub body: String,
    }

    impl Response {
        /// Case-insensitive lookup of one header value.
        pub fn header(&self, name: &str) -> Option<&str> {
            find_header(&self.headers, name)
        }
    }

    fn find_header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
        let want = name.to_ascii_lowercase();
        headers
            .iter()
            .find(|(key, _)| key.to_ascii_lowercase() == want)
            .map(|(_, value)| value.as_str())
    }

    /// Issue one request and parse the response. `timeout` bounds the
    /// connection attempt and each read; `get`/`post` use
    /// [`REQUEST_TIMEOUT`]. This is the low-level entry point tests use to
    /// exercise the timeout path without waiting ten seconds.
    pub fn request(
        url: &str,
        method: &str,
        body: Option<&str>,
        timeout: Duration,
    ) -> StdResult<Response> {
        let url = parse_url(url)?;
        let policy = super::current_policy();
        // Strict contexts (NUF handlers) reuse the shared host-level check;
        // every context additionally validates the resolved addresses below.
        if policy == super::ExecutionPolicy::Strict {
            crate::security::ssrf_check(&url.host)
                .map_err(|reason| net_err(format!("outbound request blocked: {reason}")))?;
        }
        let addresses = (url.host.as_str(), url.port)
            .to_socket_addrs()
            .map_err(|e| net_err(format!("cannot resolve '{}': {e}", url.host)))?
            .collect::<Vec<_>>();
        if addresses.is_empty() {
            return Err(net_err(format!("cannot resolve '{}'", url.host)));
        }
        // Validate at connection time and connect only to addresses that
        // passed: the validated destination is exactly the one used, so a
        // second resolution cannot redirect the connection (DNS rebinding).
        let addresses = addresses
            .into_iter()
            .filter(|address| !super::blocked_destination(address.ip(), policy))
            .collect::<Vec<_>>();
        if addresses.is_empty() {
            return Err(net_err(format!(
                "destination '{}' is blocked by the outbound network policy",
                url.host
            )));
        }
        let mut last_err = None;
        let mut stream = None;
        for address in &addresses {
            match TcpStream::connect_timeout(address, timeout) {
                Ok(connected) => {
                    stream = Some(connected);
                    break;
                }
                Err(e) => last_err = Some(e),
            }
        }
        let stream = stream.ok_or_else(|| {
            net_err(format!(
                "cannot connect to {}:{}: {}",
                url.host,
                url.port,
                last_err
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "no route to host".to_owned())
            ))
        })?;
        stream
            .set_read_timeout(Some(timeout))
            .and_then(|_| stream.set_write_timeout(Some(timeout)))
            .map_err(|e| net_err(format!("cannot set socket timeouts: {e}")))?;

        let host_header = if url.port == 80 {
            url.host.clone()
        } else {
            format!("{}:{}", url.host, url.port)
        };
        let mut request = format!(
            "{method} {} HTTP/1.1\r\nHost: {host_header}\r\nUser-Agent: nxl/0.1\r\nAccept: */*\r\nConnection: close\r\n",
            url.path
        );
        if let Some(body) = body {
            request.push_str("Content-Type: application/json; charset=utf-8\r\n");
            request.push_str(&format!("Content-Length: {}\r\n", body.len()));
            request.push_str("\r\n");
            request.push_str(body);
        } else {
            request.push_str("\r\n");
        }

        stream
            .try_clone()
            .and_then(|mut writer| writer.write_all(request.as_bytes()).map(|_| writer))
            .map_err(|e| net_err(format!("cannot send the request: {e}")))?;

        read_response(stream)
    }

    /// `std::http::get` — GET `url`, returning `{status, body, headers}`.
    pub fn get(url: &str) -> StdResult<NxlValue> {
        request(url, "GET", None, REQUEST_TIMEOUT).map(response_value)
    }

    /// `std::http::post` — POST `body` to `url`, sent as
    /// `application/json; charset=utf-8`, returning `{status, body, headers}`.
    pub fn post(url: &str, body: &str) -> StdResult<NxlValue> {
        request(url, "POST", Some(body), REQUEST_TIMEOUT).map(response_value)
    }

    /// The Map handed to NXL programs for a response.
    fn response_value(response: Response) -> NxlValue {
        NxlValue::Map(vec![
            ("status".to_owned(), NxlValue::Int(response.status)),
            ("body".to_owned(), NxlValue::Str(response.body)),
            (
                "headers".to_owned(),
                NxlValue::Map(
                    response
                        .headers
                        .into_iter()
                        .map(|(key, value)| (key, NxlValue::Str(value)))
                        .collect(),
                ),
            ),
        ])
    }

    /// `std::http::header` — case-insensitive header lookup on a response
    /// from `std::http::get` or `std::http::post`. Header names are not
    /// valid field identifiers (`content-type`), which is why lookup goes
    /// through this function rather than field or index access.
    pub fn header(response: &NxlValue, name: &str) -> StdResult<String> {
        let headers = match response {
            NxlValue::Map(pairs) => pairs.iter().find(|(key, _)| key == "headers"),
            _ => None,
        }
        .and_then(|(_, value)| match value {
            NxlValue::Map(headers) => Some(headers),
            _ => None,
        })
        .ok_or_else(|| {
            net_err("expected an HTTP response from std::http::get or std::http::post".to_owned())
        })?;
        let want = name.to_ascii_lowercase();
        headers
            .iter()
            .find(|(key, _)| key.to_ascii_lowercase() == want)
            .and_then(|(_, value)| match value {
                NxlValue::Str(value) => Some(value.clone()),
                _ => None,
            })
            .ok_or_else(|| net_err(format!("response has no header '{name}'")))
    }

    /// Buffered reader over the socket that enforces the response cap.
    struct MessageReader {
        stream: TcpStream,
        buf: Vec<u8>,
        eof: bool,
    }

    impl MessageReader {
        fn new(stream: TcpStream) -> Self {
            Self {
                stream,
                buf: Vec::new(),
                eof: false,
            }
        }

        /// Read one chunk, or record EOF. Errors (including the read
        /// timeout, which Windows reports as WouldBlock or TimedOut) become
        /// catchable `NXL11012` failures.
        fn fill(&mut self) -> StdResult<()> {
            if self.eof {
                return Ok(());
            }
            let mut chunk = [0u8; 8192];
            match self.stream.read(&mut chunk) {
                Ok(0) => {
                    self.eof = true;
                    Ok(())
                }
                Ok(n) => {
                    if self.buf.len() + n > MAX_RESPONSE_BYTES {
                        return Err(net_err(format!(
                            "response exceeds {MAX_RESPONSE_BYTES} bytes"
                        )));
                    }
                    self.buf.extend_from_slice(&chunk[..n]);
                    Ok(())
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => Ok(()),
                Err(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
                    Err(net_err("timed out waiting for the response".to_owned()))
                }
                Err(e) => Err(net_err(format!("connection error: {e}"))),
            }
        }

        /// Buffer until at least `len` bytes are available, EOF permitting.
        fn ensure(&mut self, len: usize) -> StdResult<()> {
            while self.buf.len() < len && !self.eof {
                self.fill()?;
            }
            Ok(())
        }

        /// Offset just past the blank line that ends the header block.
        fn find_headers_end(&mut self) -> StdResult<usize> {
            loop {
                if let Some(pos) = find_from(&self.buf, b"\r\n\r\n", 0) {
                    return Ok(pos + 4);
                }
                if self.eof {
                    return Err(net_err(
                        "connection closed before the response headers completed".to_owned(),
                    ));
                }
                self.fill()?;
            }
        }

        fn read_to_eof(&mut self) -> StdResult<()> {
            while !self.eof {
                self.fill()?;
            }
            Ok(())
        }
    }

    /// First index of `needle` at or after `from`, if any.
    fn find_from(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
        if from >= haystack.len() {
            return None;
        }
        haystack[from..]
            .windows(needle.len())
            .position(|window| window == needle)
            .map(|i| i + from)
    }

    fn read_response(stream: TcpStream) -> StdResult<Response> {
        let mut reader = MessageReader::new(stream);
        let head_end = reader.find_headers_end()?;
        let head = String::from_utf8_lossy(&reader.buf[..head_end]).into_owned();
        let mut lines = head.split("\r\n");
        let status_line = lines.next().unwrap_or("").to_owned();
        let mut parts = status_line.split(' ');
        let version = parts.next().unwrap_or("");
        if !version.starts_with("HTTP/1.") {
            return Err(net_err(format!(
                "unrecognised response line '{status_line}'"
            )));
        }
        let status = parts
            .next()
            .unwrap_or("")
            .parse::<i64>()
            .map_err(|_| net_err(format!("unparsable status line '{status_line}'")))?;
        let headers = lines
            .filter(|line| !line.is_empty())
            .map(|line| match line.split_once(':') {
                Some((key, value)) => (key.to_owned(), value.trim().to_owned()),
                None => (line.to_owned(), String::new()),
            })
            .collect::<Vec<_>>();

        // Chunked wins over Content-Length when both appear (RFC 9112 §6.1).
        let chunked = headers.iter().any(|(key, value)| {
            key.eq_ignore_ascii_case("transfer-encoding")
                && value.to_ascii_lowercase().contains("chunked")
        });
        let body = if chunked {
            decode_body(&read_chunked(&mut reader, head_end)?)
        } else if let Some((_, value)) = headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
        {
            let len = value.parse::<usize>().map_err(|_| {
                net_err(format!("invalid Content-Length '{value}' in the response"))
            })?;
            reader.ensure(head_end + len)?;
            if reader.buf.len() < head_end + len {
                return Err(net_err(
                    "connection closed before the body completed".to_owned(),
                ));
            }
            decode_body(&reader.buf[head_end..head_end + len])
        } else {
            reader.read_to_eof()?;
            decode_body(&reader.buf[head_end..])
        };
        Ok(Response {
            status,
            headers,
            body,
        })
    }

    /// Decode a chunked body starting at `cursor` (past the header block).
    /// The terminating zero chunk ends it; trailers are ignored.
    fn read_chunked(reader: &mut MessageReader, mut cursor: usize) -> StdResult<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            let line_end = loop {
                if let Some(pos) = find_from(&reader.buf, b"\r\n", cursor) {
                    break pos;
                }
                if reader.eof {
                    return Err(net_err(
                        "connection closed inside a chunked body".to_owned(),
                    ));
                }
                reader.fill()?;
            };
            let line = std::str::from_utf8(&reader.buf[cursor..line_end])
                .map_err(|_| net_err("chunked body has an unparsable size line".to_owned()))?;
            let size_text = line.split(';').next().unwrap_or("").trim();
            let size = usize::from_str_radix(size_text, 16)
                .map_err(|_| net_err(format!("invalid chunk size '{size_text}'")))?;
            cursor = line_end + 2;
            if size == 0 {
                return Ok(out);
            }
            reader.ensure(cursor + size + 2)?;
            if reader.buf.len() < cursor + size + 2 {
                return Err(net_err(
                    "connection closed inside a chunked body".to_owned(),
                ));
            }
            out.extend_from_slice(&reader.buf[cursor..cursor + size]);
            if &reader.buf[cursor + size..cursor + size + 2] != b"\r\n" {
                return Err(net_err("chunked body is missing a terminator".to_owned()));
            }
            cursor += size + 2;
            if out.len() > MAX_RESPONSE_BYTES {
                return Err(net_err(format!(
                    "response exceeds {MAX_RESPONSE_BYTES} bytes"
                )));
            }
        }
    }

    /// Bodies are text in NXL (there is no binary type), so bytes are
    /// decoded leniently: invalid sequences become replacement characters
    /// rather than failing the whole response.
    fn decode_body(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// Request and response values for the NUF web framework.
///
/// Both are plain maps, so they compose with the `std.collections`
/// operations and with a dynamic member read. A request map is
/// `{ method, path, query, headers, cookies, body }`; a response map is
/// `{ status, body, headers }`, the same shape `std::http` produces, so a
/// response an NXL program builds can flow back through the HTTP layer or
/// through `std::http::header`. Nothing in this module performs network
/// I/O, so it runs on both backends.
pub mod nuf {
    use super::{json, NxlValue, StdResult, StdlibError};

    fn argument_error(message: &str) -> StdlibError {
        StdlibError::new("NXL11011", message.to_owned())
    }

    fn not_found(message: String) -> StdlibError {
        StdlibError::new("NXL11012", message)
    }

    fn clone_map(value: &NxlValue, what: &str) -> StdResult<Vec<(String, NxlValue)>> {
        match value {
            NxlValue::Map(pairs) => Ok(pairs.clone()),
            _ => Err(argument_error(&format!("expected a {what} map"))),
        }
    }

    fn map_field(value: &NxlValue, name: &str) -> StdResult<Vec<(String, NxlValue)>> {
        let pairs = clone_map(value, "request or response")?;
        let Some((_, NxlValue::Map(submap))) = pairs.iter().find(|(k, _)| k == name) else {
            return Err(argument_error(&format!("expected a '{name}' map field")));
        };
        Ok(submap.clone())
    }

    fn replace_field(
        pairs: Vec<(String, NxlValue)>,
        name: &str,
        replacement: NxlValue,
    ) -> Vec<(String, NxlValue)> {
        let mut out = pairs;
        match out.iter_mut().find(|(k, _)| k == name) {
            Some(slot) => slot.1 = replacement,
            None => out.push((name.to_owned(), replacement)),
        }
        out
    }

    fn string_lookup(pairs: &[(String, NxlValue)], name: &str) -> Option<String> {
        pairs
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .and_then(|(_, value)| match value {
                NxlValue::Str(text) => Some(text.clone()),
                _ => None,
            })
    }

    fn replace_key(
        pairs: &[(String, NxlValue)],
        key: &str,
        value: NxlValue,
    ) -> Vec<(String, NxlValue)> {
        let mut out = pairs.to_vec();
        match out.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
            Some(slot) => slot.1 = value,
            None => out.push((key.to_owned(), value)),
        }
        out
    }

    /// A fresh request map. Values are added with the `with_*` functions.
    pub fn request(method: &str, path: &str) -> NxlValue {
        NxlValue::Map(vec![
            ("method".to_owned(), NxlValue::Str(method.to_owned())),
            ("path".to_owned(), NxlValue::Str(path.to_owned())),
            ("query".to_owned(), NxlValue::Map(Vec::new())),
            ("headers".to_owned(), NxlValue::Map(Vec::new())),
            ("cookies".to_owned(), NxlValue::Map(Vec::new())),
            ("body".to_owned(), NxlValue::Str(String::new())),
        ])
    }

    fn with_submap_value(
        value: &NxlValue,
        submap: &str,
        key: &str,
        entry: NxlValue,
    ) -> StdResult<NxlValue> {
        let pairs = clone_map(value, "request or response")?;
        let submap_pairs = map_field(value, submap)?;
        let replaced = replace_key(&submap_pairs, key, entry);
        Ok(NxlValue::Map(replace_field(
            pairs,
            submap,
            NxlValue::Map(replaced),
        )))
    }

    /// A request with a query parameter set.
    pub fn with_query(request: &NxlValue, name: &str, value: &str) -> StdResult<NxlValue> {
        with_submap_value(request, "query", name, NxlValue::Str(value.to_owned()))
    }

    /// A request or response with a header set. Headers replace
    /// case-insensitively, matching HTTP.
    pub fn with_header(value: &NxlValue, name: &str, header_value: &str) -> StdResult<NxlValue> {
        with_submap_value(
            value,
            "headers",
            name,
            NxlValue::Str(header_value.to_owned()),
        )
    }

    /// A request with a cookie set.
    pub fn with_cookie(request: &NxlValue, name: &str, value: &str) -> StdResult<NxlValue> {
        with_submap_value(request, "cookies", name, NxlValue::Str(value.to_owned()))
    }

    /// A request with a body set.
    pub fn with_body(request: &NxlValue, body: &str) -> StdResult<NxlValue> {
        let pairs = clone_map(request, "request")?;
        Ok(NxlValue::Map(replace_field(
            pairs,
            "body",
            NxlValue::Str(body.to_owned()),
        )))
    }

    fn base_response(status: i64, body: String, headers: Vec<(String, NxlValue)>) -> NxlValue {
        NxlValue::Map(vec![
            ("status".to_owned(), NxlValue::Int(status)),
            ("body".to_owned(), NxlValue::Str(body)),
            ("headers".to_owned(), NxlValue::Map(headers)),
        ])
    }

    /// A text/plain response with the given status.
    pub fn response(status: i64, body: &str) -> NxlValue {
        base_response(
            status,
            body.to_owned(),
            vec![(
                "Content-Type".to_owned(),
                NxlValue::Str("text/plain; charset=utf-8".to_owned()),
            )],
        )
    }

    /// A JSON response with the given status; the value is serialized
    /// compactly with `Content-Type: application/json; charset=utf-8`.
    pub fn json_response(status: i64, value: &NxlValue) -> NxlValue {
        base_response(
            status,
            json::stringify(value),
            vec![(
                "Content-Type".to_owned(),
                NxlValue::Str("application/json; charset=utf-8".to_owned()),
            )],
        )
    }

    /// A JSON error response with the given status.
    pub fn error_response(status: i64, message: &str) -> NxlValue {
        let body = NxlValue::Map(vec![(
            "error".to_owned(),
            NxlValue::Str(message.to_owned()),
        )]);
        json_response(status, &body)
    }

    /// A 302 redirect with a Location header.
    pub fn redirect(path: &str) -> NxlValue {
        base_response(
            302,
            String::new(),
            vec![
                (
                    "Content-Type".to_owned(),
                    NxlValue::Str("text/plain; charset=utf-8".to_owned()),
                ),
                ("Location".to_owned(), NxlValue::Str(path.to_owned())),
            ],
        )
    }

    /// The header `name`, case-insensitively, from a request or a response.
    pub fn header(value: &NxlValue, name: &str) -> StdResult<String> {
        let headers = map_field(value, "headers")?;
        string_lookup(&headers, name)
            .ok_or_else(|| not_found(format!("header '{name}' not present")))
    }

    /// The query parameter `name`, case-insensitively.
    pub fn query(request: &NxlValue, name: &str) -> StdResult<String> {
        let query = map_field(request, "query")?;
        string_lookup(&query, name)
            .ok_or_else(|| not_found(format!("query parameter '{name}' not present")))
    }

    /// The cookie `name`, case-insensitively.
    pub fn cookie(request: &NxlValue, name: &str) -> StdResult<String> {
        let cookies = map_field(request, "cookies")?;
        string_lookup(&cookies, name)
            .ok_or_else(|| not_found(format!("cookie '{name}' not present")))
    }

    /// The request body parsed as JSON.
    pub fn json_body(request: &NxlValue) -> StdResult<NxlValue> {
        let pairs = clone_map(request, "request")?;
        let Some((_, NxlValue::Str(body))) = pairs.iter().find(|(k, _)| k == "body") else {
            return Err(argument_error("expected a 'body' String field"));
        };
        json::parse(body)
    }
}

/// Database access through the NUF framework's NDB layer.
///
/// An NXL program opens the database its project is configured for in
/// `nxl.toml` (`[database] driver = "sqlite" | "postgres" | "mysql" |
/// "mariadb"`) with [`open`], which returns an integer handle; the handle
/// is passed to every other function. Rows come back as ordinary maps
/// keyed by column name, so they compose with the `std.collections`
/// operations. Cell values are text: SQL `NULL` is the string `"NULL"`
/// (matching NDB's own row representation) and integers arrive as decimal
/// strings — `std::strings::parse_int` and `std::strings::parse_float`
/// convert them. SQL parameters are ordinary NXL values passed inline,
/// like `print`'s arguments: `query(handle, sql, 1, "two", 3.5)`. `Int`
/// and `Float` bind as numbers, `Str` binds as text, `Bool` binds as
/// `1`/`0`, and `null`/unit binds as SQL `NULL`. An inline parameter list
/// cannot be a homogeneous array literal, so parameters are variadic
/// rather than a list.
///
/// Nothing is implicit: [`open`] must be called before any other function
/// in this module, and [`close`] releases the handle. Everything in this
/// module is blocking database I/O, so it is **VM-only**; the JavaScript
/// backend rejects these calls at compile time (NXL2007).
pub mod db {
    use super::{NxlValue, StdResult, StdlibError};
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::sync::{Mutex, OnceLock};

    /// Process-wide registry of open database handles.
    ///
    /// NXL values cannot carry a driver connection, so the registry owns
    /// the connections instead and NXL programs hold integer handles.
    static DB_HANDLES: OnceLock<Mutex<BTreeMap<i64, crate::ndb::Database>>> = OnceLock::new();
    /// Monotonic handle source. IDs are never reused, so a close in one
    /// in-process test/run cannot invalidate a handle allocated by another.
    static NEXT_DB_HANDLE: AtomicI64 = AtomicI64::new(1);

    fn handles() -> &'static Mutex<BTreeMap<i64, crate::ndb::Database>> {
        DB_HANDLES.get_or_init(|| Mutex::new(BTreeMap::new()))
    }

    fn lock_handles(
    ) -> StdResult<std::sync::MutexGuard<'static, BTreeMap<i64, crate::ndb::Database>>> {
        handles()
            .lock()
            .map_err(|_| StdlibError::new("NXL11019", "database registry lock poisoned".to_owned()))
    }

    fn db_error(message: impl std::fmt::Display) -> StdlibError {
        StdlibError::new("NXL11019", format!("database error: {message}"))
    }

    fn handle_error(handle: i64) -> StdlibError {
        StdlibError::new("NXL11019", format!("unknown database handle {handle}"))
    }

    fn next_handle(_map: &BTreeMap<i64, crate::ndb::Database>) -> i64 {
        NEXT_DB_HANDLE.fetch_add(1, Ordering::Relaxed)
    }

    fn param_values(params: &[NxlValue]) -> StdResult<Vec<crate::ndb::Value>> {
        params
            .iter()
            .map(|item| match item {
                NxlValue::Null => Ok(crate::ndb::Value::Null),
                NxlValue::Int(n) => Ok(crate::ndb::Value::Int(*n)),
                NxlValue::Float(n) => Ok(crate::ndb::Value::Float(*n)),
                NxlValue::Str(text) => Ok(crate::ndb::Value::Text(text.clone())),
                NxlValue::Bool(b) => Ok(crate::ndb::Value::Int(i64::from(*b))),
                other => Err(StdlibError::new(
                    "NXL11011",
                    format!("unsupported SQL parameter value: {other}"),
                )),
            })
            .collect()
    }

    fn rows_into_list(rows: Vec<BTreeMap<String, String>>) -> NxlValue {
        NxlValue::List(
            rows.into_iter()
                .map(|row| {
                    NxlValue::Map(
                        row.into_iter()
                            .map(|(key, value)| (key, NxlValue::Str(value)))
                            .collect(),
                    )
                })
                .collect(),
        )
    }

    /// Open the database configured by the `[database]` section of
    /// `dir/nxl.toml` (the NUF project directory). Returns the handle.
    pub fn open(dir: &str) -> StdResult<i64> {
        let database = crate::ndb::Database::open(std::path::Path::new(dir)).map_err(db_error)?;
        let mut map = lock_handles()?;
        let id = next_handle(&map);
        map.insert(id, database);
        Ok(id)
    }

    /// Run a parameterized query and return the rows as a list of maps.
    /// The parameters are passed inline, like `print`'s arguments:
    /// `query(handle, sql, 1, "two", 3.5)`.
    pub fn query(handle: i64, sql: &str, params: &[NxlValue]) -> StdResult<NxlValue> {
        let values = param_values(params)?;
        let mut map = lock_handles()?;
        let database = map.get_mut(&handle).ok_or_else(|| handle_error(handle))?;
        let rows = database.query_rows(sql, &values).map_err(db_error)?;
        Ok(rows_into_list(rows))
    }

    /// Run a parameterized statement and return the number of affected rows.
    /// Parameters are inline, like `query`'s.
    pub fn execute(handle: i64, sql: &str, params: &[NxlValue]) -> StdResult<i64> {
        let values = param_values(params)?;
        let mut map = lock_handles()?;
        let database = map.get_mut(&handle).ok_or_else(|| handle_error(handle))?;
        Ok(database.exec(sql, &values).map_err(db_error)? as i64)
    }

    /// Run a multi-statement script (DDL). Statements execute in order; the
    /// run reports one on success and ignores partial counts because drivers
    /// do not agree on them.
    pub fn script(handle: i64, sql: &str) -> StdResult<()> {
        let mut map = lock_handles()?;
        let database = map.get_mut(&handle).ok_or_else(|| handle_error(handle))?;
        database.exec_multi(sql).map_err(db_error)
    }

    /// Close and forget the handle. Returns whether the handle was open.
    pub fn close(handle: i64) -> StdResult<bool> {
        let mut map = lock_handles()?;
        Ok(map.remove(&handle).is_some())
    }
}

/// DNS resolution and TCP reachability checks.
///
/// Both functions are blocking and VM-only: the JavaScript backend has no
/// synchronous DNS or socket API, so it rejects them at compile time
/// (NXL2007) instead of emitting calls that could never succeed.
pub mod networking {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::{Duration, Instant};

    use super::{NxlValue, StdResult, StdlibError};

    fn net_err(message: String) -> StdlibError {
        StdlibError::new("NXL11012", message)
    }

    /// Addresses for `host` exactly as the platform resolver reports them
    /// (an empty list if the name resolves to nothing at all).
    pub fn resolve(host: &str) -> StdResult<NxlValue> {
        let addresses = (host, 0u16)
            .to_socket_addrs()
            .map_err(|e| net_err(format!("cannot resolve '{host}': {e}")))?
            .map(|address| NxlValue::Str(address.ip().to_string()))
            .collect::<Vec<_>>();
        Ok(NxlValue::List(addresses))
    }

    /// True when a TCP connection to `host:port` succeeds within
    /// `timeout_ms` (shared across all resolved addresses). An unusable
    /// port or timeout is an error, not `false`.
    pub fn tcp_probe(host: &str, port: i64, timeout_ms: i64) -> StdResult<bool> {
        if !(1..=65535).contains(&port) {
            return Err(net_err(format!(
                "port {port} is outside the valid range 1-65535"
            )));
        }
        if timeout_ms < 1 {
            return Err(net_err("timeout_ms must be at least 1".to_owned()));
        }
        let deadline = Instant::now() + Duration::from_millis(timeout_ms as u64);
        let policy = super::current_policy();
        let addresses = (host, port as u16)
            .to_socket_addrs()
            .map_err(|e| net_err(format!("cannot resolve '{host}': {e}")))?
            .filter(|address| !super::blocked_destination(address.ip(), policy))
            .collect::<Vec<_>>();
        if addresses.is_empty() {
            return Err(net_err(format!(
                "destination '{host}' is blocked by the outbound network policy"
            )));
        }
        for address in addresses {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            if TcpStream::connect_timeout(&address, remaining).is_ok() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

// ── concurrency ───────────────────────────────────────────────────────────────

/// Cooperative concurrency helpers.
///
/// `sleep` is the one *sanctioned* blocking operation in this module: it
/// parks the calling worker thread for the given milliseconds. Everything
/// else in the concurrency surface (task inspection, await timeouts, channel
/// receive timeouts, cancellation via channel close) lives on the task and
/// channel values themselves as methods, because those builtins take
/// task/channel values that the typed stdlib bridge does not accept.
pub mod concurrency {
    use super::{NxlValue, StdResult, StdlibError};

    /// The longest accepted sleep: one hour. A stray value must not park a
    /// worker for effectively forever.
    pub const MAX_SLEEP_MS: i64 = 60 * 60 * 1000;

    /// Block the calling worker thread for `ms` milliseconds.
    ///
    /// Negative values and values over [`MAX_SLEEP_MS`] are errors rather
    /// than silent no-ops.
    pub fn sleep(ms: i64) -> StdResult<NxlValue> {
        if ms < 0 {
            return Err(StdlibError::new(
                "NXL11011",
                "std.concurrency::sleep: milliseconds must not be negative".to_owned(),
            ));
        }
        if ms > MAX_SLEEP_MS {
            return Err(StdlibError::new(
                "NXL11011",
                format!(
                    "std.concurrency::sleep: {ms}ms exceeds the one-hour limit ({MAX_SLEEP_MS}ms)"
                ),
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
        Ok(NxlValue::Null)
    }
}

// ── StdlibModule registry ─────────────────────────────────────────────────────

/// Registry of all available stdlib modules.
///
/// Used by the VM and runtime to resolve `import std::*` calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StdlibModule {
    Collections,
    Strings,
    Math,
    Errors,
    Env,
    Process,
    Logging,
    Json,
    Random,
    Time,
    Fs,
    Testing,
    /// Blocking HTTP/1.1 client (`get`, `post`, `header`); VM-only because
    /// the JavaScript backend has no synchronous fetch.
    Http,
    /// Cryptographic hashing and byte encodings (`sha256_hex`, `hex_*`,
    /// `base64_*`).
    Crypto,
    /// DNS resolution and TCP reachability (`resolve`, `tcp_probe`);
    /// VM-only for the same reason as `Http`.
    Networking,
    /// Cooperative concurrency helpers (`sleep`); VM-only because a blocking
    /// sleep has no synchronous JavaScript equivalent.
    Concurrency,
    /// Request and response values for the NUF web framework; pure map
    /// transforms with no I/O, so they run on both backends.
    Nuf,
    /// Database access against the project's configured driver; VM-only
    /// because it is blocking I/O against a real database engine.
    Db,
}

impl StdlibModule {
    /// Resolve a module name string to a `StdlibModule`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "std::collections" | "collections" => Some(Self::Collections),
            "std::strings" | "strings" => Some(Self::Strings),
            "std::math" | "math" => Some(Self::Math),
            "std::errors" | "errors" => Some(Self::Errors),
            "std::env" | "env" => Some(Self::Env),
            "std::process" | "process" => Some(Self::Process),
            "std::logging" | "logging" => Some(Self::Logging),
            "std::json" | "json" => Some(Self::Json),
            "std::random" | "random" => Some(Self::Random),
            "std::time" | "time" => Some(Self::Time),
            "std::fs" | "fs" => Some(Self::Fs),
            "std::testing" | "testing" => Some(Self::Testing),
            "std::http" | "http" => Some(Self::Http),
            "std::crypto" | "crypto" => Some(Self::Crypto),
            "std::networking" | "networking" => Some(Self::Networking),
            "std::concurrency" | "concurrency" => Some(Self::Concurrency),
            "std::nuf" | "nuf" => Some(Self::Nuf),
            "std::db" | "db" => Some(Self::Db),
            _ => None,
        }
    }

    /// Returns true if this module is fully implemented in this phase.
    ///
    /// Every module in the registry is implemented as of this release; the
    /// check stays so a future planned module cannot resolve silently.
    pub fn is_implemented(&self) -> bool {
        true
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Collections => "std::collections",
            Self::Strings => "std::strings",
            Self::Math => "std::math",
            Self::Errors => "std::errors",
            Self::Env => "std::env",
            Self::Process => "std::process",
            Self::Logging => "std::logging",
            Self::Json => "std::json",
            Self::Random => "std::random",
            Self::Time => "std::time",
            Self::Fs => "std::fs",
            Self::Testing => "std::testing",
            Self::Http => "std::http",
            Self::Crypto => "std::crypto",
            Self::Networking => "std::networking",
            Self::Concurrency => "std::concurrency",
            Self::Nuf => "std::nuf",
            Self::Db => "std::db",
        }
    }
}

/// All stdlib modules available in this release.
pub fn all_modules() -> Vec<StdlibModule> {
    vec![
        StdlibModule::Collections,
        StdlibModule::Strings,
        StdlibModule::Math,
        StdlibModule::Errors,
        StdlibModule::Env,
        StdlibModule::Process,
        StdlibModule::Logging,
        StdlibModule::Json,
        StdlibModule::Random,
        StdlibModule::Time,
        StdlibModule::Fs,
        StdlibModule::Testing,
        StdlibModule::Http,
        StdlibModule::Crypto,
        StdlibModule::Networking,
        StdlibModule::Concurrency,
        StdlibModule::Nuf,
        StdlibModule::Db,
    ]
}

// ── Builtins exposed to NXL programs ──────────────────────────────────────────

/// The static type of a stdlib builtin parameter or result.
///
/// The NXL type system has no dedicated `Char` or list-of-string type yet,
/// so most signatures are built from the four scalar types below. `Value`
/// covers the rest — null, lists, and maps (including whole HTTP responses)
/// — for the few functions that accept or return structured data; it lowers
/// to the NXL `Unknown` type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinType {
    Int,
    Float,
    Str,
    Bool,
    /// Any NXL value (only where a signature explicitly declares one).
    Value,
}

impl BuiltinType {
    /// Whether an argument of type `arg` is acceptable where `self` is
    /// declared. Integers promote to Float; a `Value` parameter accepts
    /// everything; nothing else is implicit.
    pub fn accepts(self, arg: BuiltinType) -> bool {
        self == BuiltinType::Value
            || self == arg
            || (self == BuiltinType::Float && arg == BuiltinType::Int)
    }
}

impl NxlValue {
    /// The `BuiltinType` of a value: scalars carry their own type and
    /// null/list/map are `Value`, which only `Value` parameters accept.
    pub fn builtin_type(&self) -> Option<BuiltinType> {
        match self {
            NxlValue::Bool(_) => Some(BuiltinType::Bool),
            NxlValue::Int(_) => Some(BuiltinType::Int),
            NxlValue::Float(_) => Some(BuiltinType::Float),
            NxlValue::Str(_) => Some(BuiltinType::Str),
            NxlValue::Null | NxlValue::List(_) | NxlValue::Map(_) => Some(BuiltinType::Value),
        }
    }
}

/// A stdlib function reachable from NXL, keyed by its fully qualified name
/// (`std::math::sqrt`). Kept in step with the VM dispatch and the JavaScript
/// backend so all three runtimes agree.
pub struct BuiltinSpec {
    pub name: &'static str,
    pub params: &'static [BuiltinType],
    pub ret: BuiltinType,
}

impl BuiltinSpec {
    pub fn arity(&self) -> usize {
        self.params.len()
    }
}

use BuiltinType::{Bool as B, Float as F, Int as I, Str as S, Value as V};

static STDLIB_BUILTINS: &[BuiltinSpec] = &[
    // std::collections — operations over list values.
    BuiltinSpec {
        name: "std::collections::length",
        params: &[V],
        ret: I,
    },
    BuiltinSpec {
        name: "std::collections::is_empty",
        params: &[V],
        ret: B,
    },
    BuiltinSpec {
        name: "std::collections::contains",
        params: &[V, V],
        ret: B,
    },
    BuiltinSpec {
        name: "std::collections::append",
        params: &[V, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::concat",
        params: &[V, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::join",
        params: &[V, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::collections::reverse",
        params: &[V],
        ret: V,
    },
    // The two operations that call an NXL function value. They are declared
    // here so the compiler knows their shape, and implemented by the runtimes
    // that can call a closure.
    BuiltinSpec {
        name: "std::collections::map",
        params: &[V, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::filter",
        params: &[V, V],
        ret: V,
    },
    // std::collections — maps. String-keyed and functional like lists.
    BuiltinSpec {
        name: "std::collections::empty_map",
        params: &[],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::insert",
        params: &[V, S, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::get",
        params: &[V, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::get_or",
        params: &[V, S, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::contains_key",
        params: &[V, S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::collections::remove",
        params: &[V, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::keys",
        params: &[V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::collections::values",
        params: &[V],
        ret: V,
    },
    // std::strings — single-signature functions over String/Int/Bool.
    BuiltinSpec {
        name: "std::strings::to_upper",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::to_lower",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::trim",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::trim_start",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::trim_end",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::len",
        params: &[S],
        ret: I,
    },
    BuiltinSpec {
        name: "std::strings::is_empty",
        params: &[S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::strings::contains",
        params: &[S, S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::strings::starts_with",
        params: &[S, S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::strings::ends_with",
        params: &[S, S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::strings::replace",
        params: &[S, S, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::repeat",
        params: &[S, I],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::reverse",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::substring",
        params: &[S, I, I],
        ret: S,
    },
    BuiltinSpec {
        name: "std::strings::parse_int",
        params: &[S],
        ret: I,
    },
    BuiltinSpec {
        name: "std::strings::parse_float",
        params: &[S],
        ret: F,
    },
    // std::math — the Float-parameter subset (Int promotes to Float).
    BuiltinSpec {
        name: "std::math::sqrt",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::cbrt",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::exp",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::ln",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::log2",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::log10",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::floor",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::ceil",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::round",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::trunc",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::sin",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::cos",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::tan",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::asin",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::acos",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::atan",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::atan2",
        params: &[F, F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::pow_float",
        params: &[F, F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::to_radians",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::to_degrees",
        params: &[F],
        ret: F,
    },
    BuiltinSpec {
        name: "std::math::is_nan",
        params: &[F],
        ret: B,
    },
    BuiltinSpec {
        name: "std::math::is_infinite",
        params: &[F],
        ret: B,
    },
    BuiltinSpec {
        name: "std::math::is_finite",
        params: &[F],
        ret: B,
    },
    // std::crypto — UTF-8 byte hashing and encodings, all Str -> Str.
    BuiltinSpec {
        name: "std::crypto::sha256_hex",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::crypto::hex_encode",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::crypto::hex_decode",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::crypto::base64_encode",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::crypto::base64_decode",
        params: &[S],
        ret: S,
    },
    // std::json — parse and stringify JSON values.
    BuiltinSpec {
        name: "std::json::parse",
        params: &[S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::json::stringify",
        params: &[V],
        ret: S,
    },
    // std::nuf — request and response values for the NUF web framework.
    // Pure map transforms: constructors build the maps, readers read them.
    BuiltinSpec {
        name: "std::nuf::request",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::with_query",
        params: &[V, S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::with_header",
        params: &[V, S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::with_cookie",
        params: &[V, S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::with_body",
        params: &[V, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::response",
        params: &[I, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::json_response",
        params: &[I, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::error_response",
        params: &[I, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::redirect",
        params: &[S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::header",
        params: &[V, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::query",
        params: &[V, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::cookie",
        params: &[V, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::json_body",
        params: &[V],
        ret: V,
    },
    // Phase 2 runtime enhancements, exposed under the std::nuf namespace.
    // These touch global NUF state or do blocking I/O, so they are
    // VM-only (see `is_vm_only_builtin`).
    BuiltinSpec {
        name: "std::nuf::auth_register",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::auth_authenticate",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::auth_login",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::auth_logout",
        params: &[S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::nuf::auth_current",
        params: &[S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::session_create",
        params: &[],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::session_set",
        params: &[S, S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::session_get",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::session_destroy",
        params: &[S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::nuf::csrf_token",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::csrf_valid",
        params: &[S, S],
        ret: B,
    },
    BuiltinSpec {
        name: "std::nuf::audit_log",
        params: &[S, S, V, V],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::audit_list",
        params: &[],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::markdown",
        params: &[S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::upload_save",
        params: &[S, S, S],
        ret: S,
    },
    BuiltinSpec {
        name: "std::nuf::mail_config",
        params: &[S, I, S, S, S, S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::nuf::send_email",
        params: &[S, S, S],
        ret: B,
    },
    // std::db — blocking database access against the project's configured
    // driver. VM-only: the JavaScript backend rejects these at compile time.
    BuiltinSpec {
        name: "std::db::open",
        params: &[S],
        ret: I,
    },
    BuiltinSpec {
        name: "std::db::query",
        params: &[I, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::db::execute",
        params: &[I, S],
        ret: I,
    },
    BuiltinSpec {
        name: "std::db::script",
        params: &[I, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::db::close",
        params: &[I],
        ret: B,
    },
    BuiltinSpec {
        name: "std::db::sql_null",
        params: &[],
        ret: V,
    },
    // std::http — blocking HTTP/1.1; responses are Maps (VM-only).
    BuiltinSpec {
        name: "std::http::get",
        params: &[S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::http::post",
        params: &[S, S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::http::header",
        params: &[V, S],
        ret: S,
    },
    // std::networking — resolver and TCP reachability (VM-only).
    BuiltinSpec {
        name: "std::networking::resolve",
        params: &[S],
        ret: V,
    },
    BuiltinSpec {
        name: "std::networking::tcp_probe",
        params: &[S, I, I],
        ret: B,
    },
    // std::concurrency — cooperative helpers (VM-only: a blocking sleep has
    // no synchronous JavaScript equivalent).
    BuiltinSpec {
        name: "std::concurrency::sleep",
        params: &[I],
        ret: V,
    },
];

/// Look up a stdlib builtin by its fully qualified name.
pub fn builtin(name: &str) -> Option<&'static BuiltinSpec> {
    STDLIB_BUILTINS.iter().find(|spec| spec.name == name)
}

/// Builtins only the VM can run: blocking network I/O has no synchronous
/// JavaScript equivalent. The JavaScript backend rejects these at compile
/// time (NXL2007) rather than emitting a call that could never succeed.
pub fn is_vm_only_builtin(name: &str) -> bool {
    if name.starts_with("std::http::")
        || name.starts_with("std::networking::")
        || name.starts_with("std::concurrency::")
        || name.starts_with("std::db::")
    {
        return true;
    }
    // The Phase 2 additions under std::nuf touch global NUF state or do
    // blocking I/O; only the pure request/response map helpers stay
    // available to the JavaScript backend.
    const PURE_NUF_BUILTINS: &[&str] = &[
        "std::nuf::request",
        "std::nuf::with_query",
        "std::nuf::with_header",
        "std::nuf::with_cookie",
        "std::nuf::with_body",
        "std::nuf::response",
        "std::nuf::json_response",
        "std::nuf::error_response",
        "std::nuf::redirect",
        "std::nuf::header",
        "std::nuf::query",
        "std::nuf::cookie",
        "std::nuf::json_body",
    ];
    if name.starts_with("std::nuf::") {
        return !PURE_NUF_BUILTINS.contains(&name);
    }
    false
}

/// The canonical `std::<module>` prefix for a module name, accepting both the
/// qualified (`std::math`) and short (`math`) spellings. `None` for unknown
/// module names.
pub fn canonical_module(name: &str) -> Option<&'static str> {
    StdlibModule::from_name(name)
        .filter(|module| module.is_implemented())
        .map(|module| module.name())
}

fn as_float(v: &NxlValue) -> StdResult<f64> {
    match v {
        NxlValue::Float(n) => Ok(*n),
        NxlValue::Int(n) => Ok(*n as f64),
        _ => Err(StdlibError::new(
            "NXL11011",
            "expected a Float argument".to_owned(),
        )),
    }
}

fn as_int(v: &NxlValue) -> StdResult<i64> {
    match v {
        NxlValue::Int(n) => Ok(*n),
        _ => Err(StdlibError::new(
            "NXL11011",
            "expected an Int argument".to_owned(),
        )),
    }
}

fn as_str(v: &NxlValue) -> StdResult<&str> {
    match v {
        NxlValue::Str(s) => Ok(s),
        _ => Err(StdlibError::new(
            "NXL11011",
            "expected a String argument".to_owned(),
        )),
    }
}

/// Invoke a stdlib builtin. Validates arity and argument types (Int promotes
/// to Float) and returns the result as an `NxlValue`. Failures are ordinary
/// `StdlibError`s, which the runtimes surface as catchable runtime errors.
pub fn call_builtin(name: &str, args: &[NxlValue]) -> StdResult<NxlValue> {
    let spec = builtin(name).ok_or_else(|| {
        StdlibError::new(
            "NXL11010",
            format!("unknown standard-library function '{name}'"),
        )
    })?;
    if matches!(name, "std::db::query" | "std::db::execute") {
        if args.len() < spec.params.len() {
            return Err(StdlibError::new(
                "NXL11010",
                format!(
                    "'{name}' expects at least {} argument(s), got {}",
                    spec.params.len(),
                    args.len()
                ),
            ));
        }
    } else if args.len() != spec.params.len() {
        return Err(StdlibError::new(
            "NXL11010",
            format!(
                "'{name}' expects {} argument(s), got {}",
                spec.params.len(),
                args.len()
            ),
        ));
    }
    for (index, (param, arg)) in spec.params.iter().zip(args).enumerate() {
        match arg.builtin_type() {
            Some(actual) if param.accepts(actual) => {}
            _ => {
                return Err(StdlibError::new(
                    "NXL11011",
                    format!("'{name}' argument {} has the wrong type", index + 1),
                ))
            }
        }
    }

    match name {
        "std::collections::length" => Ok(NxlValue::Int(collections::length(&args[0])?)),
        "std::collections::is_empty" => Ok(NxlValue::Bool(collections::is_empty(&args[0])?)),
        "std::collections::contains" => {
            Ok(NxlValue::Bool(collections::contains(&args[0], &args[1])?))
        }
        "std::collections::append" => collections::append(&args[0], &args[1]),
        "std::collections::concat" => collections::concat(&args[0], &args[1]),
        "std::collections::join" => collections::join(&args[0], &args[1]),
        "std::collections::reverse" => collections::reverse(&args[0]),
        "std::collections::empty_map" => Ok(collections::empty_map()),
        "std::collections::insert" => collections::insert(&args[0], &args[1], &args[2]),
        "std::collections::get" => collections::get(&args[0], &args[1]),
        "std::collections::get_or" => collections::get_or(&args[0], &args[1], &args[2]),
        "std::collections::contains_key" => Ok(NxlValue::Bool(collections::contains_key(
            &args[0], &args[1],
        )?)),
        "std::collections::remove" => collections::remove(&args[0], &args[1]),
        "std::collections::keys" => collections::keys(&args[0]),
        "std::collections::values" => collections::values(&args[0]),
        // `map` and `filter` call an NXL function value, so they belong to the
        // runtimes. Reaching this arm means a runtime without them.
        "std::collections::map" | "std::collections::filter" => Err(StdlibError::new(
            "NXL11013",
            format!("'{name}' is not available in this runtime"),
        )),
        "std::strings::to_upper" => Ok(NxlValue::Str(strings::to_upper(as_str(&args[0])?))),
        "std::strings::to_lower" => Ok(NxlValue::Str(strings::to_lower(as_str(&args[0])?))),
        "std::strings::trim" => Ok(NxlValue::Str(strings::trim(as_str(&args[0])?).to_owned())),
        "std::strings::trim_start" => Ok(NxlValue::Str(
            strings::trim_start(as_str(&args[0])?).to_owned(),
        )),
        "std::strings::trim_end" => Ok(NxlValue::Str(
            strings::trim_end(as_str(&args[0])?).to_owned(),
        )),
        "std::strings::len" => Ok(NxlValue::Int(strings::len(as_str(&args[0])?) as i64)),
        "std::strings::is_empty" => Ok(NxlValue::Bool(strings::is_empty(as_str(&args[0])?))),
        "std::strings::contains" => Ok(NxlValue::Bool(strings::contains(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ))),
        "std::strings::starts_with" => Ok(NxlValue::Bool(strings::starts_with(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ))),
        "std::strings::ends_with" => Ok(NxlValue::Bool(strings::ends_with(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ))),
        "std::strings::replace" => Ok(NxlValue::Str(strings::replace(
            as_str(&args[0])?,
            as_str(&args[1])?,
            as_str(&args[2])?,
        ))),
        "std::strings::repeat" => {
            let text = as_str(&args[0])?;
            let count = as_int(&args[1])?;
            let count = usize::try_from(count).map_err(|_| {
                StdlibError::new("NXL11011", "repeat count must not be negative".to_owned())
            })?;
            // Guard the capacity computation so an absurd count errors instead
            // of aborting the process with an allocation panic.
            if (text.len() as u64).checked_mul(count as u64).is_none() {
                return Err(StdlibError::new(
                    "NXL11011",
                    "repeat result is too large".to_owned(),
                ));
            }
            Ok(NxlValue::Str(strings::repeat(text, count)))
        }
        "std::strings::reverse" => Ok(NxlValue::Str(strings::reverse(as_str(&args[0])?))),
        "std::strings::substring" => {
            let start = usize::try_from(as_int(&args[1])?).map_err(|_| {
                StdlibError::new(
                    "NXL11002",
                    "substring start must not be negative".to_owned(),
                )
            })?;
            let end = usize::try_from(as_int(&args[2])?).map_err(|_| {
                StdlibError::new("NXL11002", "substring end must not be negative".to_owned())
            })?;
            strings::substring(as_str(&args[0])?, start, end).map(NxlValue::Str)
        }
        "std::strings::parse_int" => strings::parse_int(as_str(&args[0])?).map(NxlValue::Int),
        "std::strings::parse_float" => strings::parse_float(as_str(&args[0])?).map(NxlValue::Float),

        "std::math::sqrt" => Ok(NxlValue::Float(math::sqrt(as_float(&args[0])?))),
        "std::math::cbrt" => Ok(NxlValue::Float(math::cbrt(as_float(&args[0])?))),
        "std::math::exp" => Ok(NxlValue::Float(math::exp(as_float(&args[0])?))),
        "std::math::ln" => Ok(NxlValue::Float(math::ln(as_float(&args[0])?))),
        "std::math::log2" => Ok(NxlValue::Float(math::log2(as_float(&args[0])?))),
        "std::math::log10" => Ok(NxlValue::Float(math::log10(as_float(&args[0])?))),
        "std::math::floor" => Ok(NxlValue::Float(math::floor(as_float(&args[0])?))),
        "std::math::ceil" => Ok(NxlValue::Float(math::ceil(as_float(&args[0])?))),
        "std::math::round" => Ok(NxlValue::Float(math::round(as_float(&args[0])?))),
        "std::math::trunc" => Ok(NxlValue::Float(math::trunc(as_float(&args[0])?))),
        "std::math::sin" => Ok(NxlValue::Float(math::sin(as_float(&args[0])?))),
        "std::math::cos" => Ok(NxlValue::Float(math::cos(as_float(&args[0])?))),
        "std::math::tan" => Ok(NxlValue::Float(math::tan(as_float(&args[0])?))),
        "std::math::asin" => Ok(NxlValue::Float(math::asin(as_float(&args[0])?))),
        "std::math::acos" => Ok(NxlValue::Float(math::acos(as_float(&args[0])?))),
        "std::math::atan" => Ok(NxlValue::Float(math::atan(as_float(&args[0])?))),
        "std::math::atan2" => Ok(NxlValue::Float(math::atan2(
            as_float(&args[0])?,
            as_float(&args[1])?,
        ))),
        "std::math::pow_float" => Ok(NxlValue::Float(math::pow_float(
            as_float(&args[0])?,
            as_float(&args[1])?,
        ))),
        "std::math::to_radians" => Ok(NxlValue::Float(math::to_radians(as_float(&args[0])?))),
        "std::math::to_degrees" => Ok(NxlValue::Float(math::to_degrees(as_float(&args[0])?))),
        "std::math::is_nan" => Ok(NxlValue::Bool(math::is_nan(as_float(&args[0])?))),
        "std::math::is_infinite" => Ok(NxlValue::Bool(math::is_infinite(as_float(&args[0])?))),
        "std::math::is_finite" => Ok(NxlValue::Bool(math::is_finite(as_float(&args[0])?))),

        "std::crypto::sha256_hex" => Ok(NxlValue::Str(crypto::sha256_hex(as_str(&args[0])?))),
        "std::crypto::hex_encode" => Ok(NxlValue::Str(crypto::hex_encode(as_str(&args[0])?))),
        "std::crypto::hex_decode" => crypto::hex_decode(as_str(&args[0])?).map(NxlValue::Str),
        "std::crypto::base64_encode" => Ok(NxlValue::Str(crypto::base64_encode(as_str(&args[0])?))),
        "std::crypto::base64_decode" => crypto::base64_decode(as_str(&args[0])?).map(NxlValue::Str),

        "std::json::parse" => json::parse(as_str(&args[0])?),
        "std::json::stringify" => Ok(NxlValue::Str(json::stringify(&args[0]))),
        "std::nuf::request" => Ok(nuf::request(as_str(&args[0])?, as_str(&args[1])?)),
        "std::nuf::with_query" => nuf::with_query(&args[0], as_str(&args[1])?, as_str(&args[2])?),
        "std::nuf::with_header" => nuf::with_header(&args[0], as_str(&args[1])?, as_str(&args[2])?),
        "std::nuf::with_cookie" => nuf::with_cookie(&args[0], as_str(&args[1])?, as_str(&args[2])?),
        "std::nuf::with_body" => nuf::with_body(&args[0], as_str(&args[1])?),
        "std::nuf::response" => {
            let status = as_int(&args[0])?;
            Ok(nuf::response(status, as_str(&args[1])?))
        }
        "std::nuf::json_response" => {
            let status = as_int(&args[0])?;
            Ok(nuf::json_response(status, &args[1]))
        }
        "std::nuf::error_response" => {
            let status = as_int(&args[0])?;
            Ok(nuf::error_response(status, as_str(&args[1])?))
        }
        "std::nuf::redirect" => Ok(nuf::redirect(as_str(&args[0])?)),
        "std::nuf::header" => nuf::header(&args[0], as_str(&args[1])?).map(NxlValue::Str),
        "std::nuf::query" => nuf::query(&args[0], as_str(&args[1])?).map(NxlValue::Str),
        "std::nuf::cookie" => nuf::cookie(&args[0], as_str(&args[1])?).map(NxlValue::Str),
        "std::nuf::json_body" => nuf::json_body(&args[0]),
        // Phase 2 runtime enhancements (see src/phase2.rs).
        "std::nuf::auth_register" => crate::phase2::auth_register(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ),
        "std::nuf::auth_authenticate" => crate::phase2::auth_authenticate(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ),
        "std::nuf::auth_login" => crate::phase2::auth_login(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ),
        "std::nuf::auth_logout" => crate::phase2::auth_logout(as_str(&args[0])?),
        "std::nuf::auth_current" => crate::phase2::auth_current(as_str(&args[0])?),
        "std::nuf::session_create" => crate::phase2::session_create(),
        "std::nuf::session_set" => crate::phase2::session_set(
            as_str(&args[0])?,
            as_str(&args[1])?,
            as_str(&args[2])?,
        ),
        "std::nuf::session_get" => crate::phase2::session_get(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ),
        "std::nuf::session_destroy" => crate::phase2::session_destroy(as_str(&args[0])?),
        "std::nuf::csrf_token" => crate::phase2::csrf_token(as_str(&args[0])?),
        "std::nuf::csrf_valid" => crate::phase2::csrf_valid(
            as_str(&args[0])?,
            as_str(&args[1])?,
        ),
        "std::nuf::audit_log" => crate::phase2::audit_log(
            as_str(&args[0])?,
            as_str(&args[1])?,
            &args[2],
            &args[3],
        ),
        "std::nuf::audit_list" => crate::phase2::audit_list(),
        "std::nuf::markdown" => crate::phase2::markdown(as_str(&args[0])?),
        "std::nuf::upload_save" => crate::phase2::upload_save(
            as_str(&args[0])?,
            as_str(&args[1])?,
            as_str(&args[2])?,
        ),
        "std::nuf::mail_config" => crate::phase2::mail_config(
            as_str(&args[0])?,
            as_int(&args[1])?,
            as_str(&args[2])?,
            as_str(&args[3])?,
            as_str(&args[4])?,
            as_str(&args[5])?,
            as_str(&args[6])?,
        ),
        "std::nuf::send_email" => crate::phase2::send_email(
            as_str(&args[0])?,
            as_str(&args[1])?,
            as_str(&args[2])?,
        ),
        "std::db::open" => Ok(NxlValue::Int(db::open(as_str(&args[0])?)?)),
        "std::db::query" => db::query(as_int(&args[0])?, as_str(&args[1])?, &args[2..]),
        "std::db::execute" => Ok(NxlValue::Int(db::execute(
            as_int(&args[0])?,
            as_str(&args[1])?,
            &args[2..],
        )?)),
        "std::db::script" => {
            db::script(as_int(&args[0])?, as_str(&args[1])?)?;
            Ok(NxlValue::Null)
        }
        "std::db::close" => Ok(NxlValue::Bool(db::close(as_int(&args[0])?)?)),
        "std::db::sql_null" => Ok(NxlValue::Null),
        "std::http::get" => http::get(as_str(&args[0])?),
        "std::http::post" => http::post(as_str(&args[0])?, as_str(&args[1])?),
        "std::http::header" => http::header(&args[0], as_str(&args[1])?).map(NxlValue::Str),
        "std::networking::resolve" => networking::resolve(as_str(&args[0])?),
        "std::networking::tcp_probe" => {
            networking::tcp_probe(as_str(&args[0])?, as_int(&args[1])?, as_int(&args[2])?)
                .map(NxlValue::Bool)
        }
        "std::concurrency::sleep" => concurrency::sleep(as_int(&args[0])?),

        _ => Err(StdlibError::new(
            "NXL11010",
            format!("unknown standard-library function '{name}'"),
        )),
    }
}

#[cfg(test)]
mod c1_security_tests {
    use super::{
        blocked_destination, current_policy, resolve_fs_path, ExecutionContextGuard,
        ExecutionPolicy,
    };
    use std::net::IpAddr;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn strict_policy_blocks_loopback_private_link_local_and_metadata() {
        for address in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "::1",
            "fc00::1",
            "fe80::1",
            "0.0.0.0",
            "::",
        ] {
            assert!(
                blocked_destination(ip(address), ExecutionPolicy::Strict),
                "{address} must be blocked in strict mode"
            );
        }
        assert!(!blocked_destination(
            ip("93.184.216.34"),
            ExecutionPolicy::Strict
        ));
        assert!(!blocked_destination(
            ip("2606:2800:220:1:248:1893:25c8:1946"),
            ExecutionPolicy::Strict
        ));
    }

    #[test]
    fn cli_policy_allows_loopback_and_private_but_blocks_link_local_metadata() {
        assert!(!blocked_destination(ip("127.0.0.1"), ExecutionPolicy::Cli));
        assert!(!blocked_destination(
            ip("192.168.1.10"),
            ExecutionPolicy::Cli
        ));
        assert!(
            blocked_destination(ip("169.254.169.254"), ExecutionPolicy::Cli),
            "cloud metadata endpoint"
        );
        assert!(blocked_destination(ip("fe80::1"), ExecutionPolicy::Cli));
        assert!(blocked_destination(ip("0.0.0.0"), ExecutionPolicy::Cli));
    }

    #[test]
    fn ipv4_mapped_ipv6_is_judged_as_its_ipv4_address() {
        assert!(blocked_destination(
            ip("::ffff:127.0.0.1"),
            ExecutionPolicy::Strict
        ));
        assert!(!blocked_destination(
            ip("::ffff:127.0.0.1"),
            ExecutionPolicy::Cli
        ));
        assert!(blocked_destination(
            ip("::ffff:169.254.169.254"),
            ExecutionPolicy::Cli
        ));
    }

    #[test]
    fn cli_relative_paths_are_confined_to_the_working_directory() {
        // The resolved path is built from the canonical root, which on Windows
        // carries the verbatim `\\?\` prefix, so compare against a canonical cwd.
        let cwd = std::env::current_dir().unwrap().canonicalize().unwrap();
        let inside = resolve_fs_path("target/c1_probe.txt").unwrap();
        assert!(inside.starts_with(&cwd));
        assert!(resolve_fs_path("../escape.txt").is_err());
        let absolute = std::env::temp_dir().join("c1_absolute.txt");
        assert_eq!(
            resolve_fs_path(&absolute.display().to_string()).unwrap(),
            absolute,
            "CLI absolute paths are unchanged"
        );
    }

    #[test]
    fn handler_policy_confines_filesystem_to_the_project_root() {
        let root = std::env::temp_dir().join(format!("nxl_c1_root_{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("nxl_c1_out_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(root.join("data").join("inside.txt"), "ok").unwrap();
        std::fs::write(outside.join("secret.txt"), "secret").unwrap();

        {
            let _guard = ExecutionContextGuard::for_handler(&root);
            assert_eq!(current_policy(), ExecutionPolicy::Strict);
            assert!(resolve_fs_path("data/inside.txt").is_ok());
            assert!(resolve_fs_path("../escape.txt").is_err());
            assert!(
                resolve_fs_path(&outside.join("secret.txt").display().to_string()).is_err(),
                "absolute paths are refused in handlers"
            );
            assert_eq!(super::fs::read_to_string("data/inside.txt").unwrap(), "ok");
            assert!(super::fs::write_string("../escape.txt", "x").is_err());
            assert!(super::fs::remove_file("../escape.txt").is_err());
            assert!(super::fs::create_dir("../new_dir").is_err());

            let link = root.join("data").join("link.txt");
            #[cfg(windows)]
            let link_result = std::os::windows::fs::symlink_file(outside.join("secret.txt"), &link);
            #[cfg(not(windows))]
            let link_result = std::os::unix::fs::symlink(outside.join("secret.txt"), &link);
            if link_result.is_ok() {
                assert!(
                    super::fs::read_to_string("data/link.txt").is_err(),
                    "symlink escape must be rejected"
                );
            }
        }
        assert_eq!(
            current_policy(),
            ExecutionPolicy::Cli,
            "policy restored on drop"
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&outside);
    }
}

/// V1-P1: the execution context must cross every OS-thread boundary.
#[cfg(test)]
mod v1_context_tests {
    use super::{
        current_policy, resolve_fs_path, ExecContext, ExecutionContextGuard, ExecutionPolicy,
    };
    use crate::source::SourceFile;

    fn temp_root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("nxl_v1_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// A loopback port that nothing listens on: connecting is refused
    /// immediately, so the test is fast and contacts no external system.
    fn closed_port() -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        port
    }

    #[test]
    fn spawned_threads_inherit_the_strict_context() {
        let root = temp_root("inherit");
        let outside =
            std::env::temp_dir().join(format!("nxl_v1_outside_{}.txt", std::process::id()));
        std::fs::write(&outside, "secret").unwrap();

        let context = {
            let _guard = ExecutionContextGuard::for_handler(&root);
            ExecContext::current()
        };
        let expected_root = root.clone();
        let outside_path = outside.display().to_string();
        let handle = std::thread::spawn(move || {
            let _guard = ExecutionContextGuard::install(context);
            assert_eq!(current_policy(), ExecutionPolicy::Strict);
            assert!(resolve_fs_path("../escape.txt").is_err());
            assert!(
                resolve_fs_path(&outside_path).is_err(),
                "absolute path outside the root must be refused in the child"
            );
            assert_eq!(
                ExecContext::current().fs_root(),
                Some(expected_root.as_path())
            );
        });
        handle.join().unwrap();
        // The child's guard must not leak into this thread.
        assert_eq!(current_policy(), ExecutionPolicy::Cli);
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn nested_spawned_threads_keep_the_context() {
        let root = temp_root("nested");
        let context = {
            let _guard = ExecutionContextGuard::for_handler(&root);
            ExecContext::current()
        };
        let expected_root = root.clone();
        std::thread::spawn(move || {
            let _guard = ExecutionContextGuard::install(context);
            let inner_context = ExecContext::current();
            std::thread::spawn(move || {
                let _guard = ExecutionContextGuard::install(inner_context);
                assert_eq!(current_policy(), ExecutionPolicy::Strict);
                assert_eq!(
                    ExecContext::current().fs_root(),
                    Some(expected_root.as_path())
                );
            })
            .join()
            .unwrap();
        })
        .join()
        .unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn context_is_restored_after_panic() {
        let root = temp_root("panic");
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = ExecutionContextGuard::for_handler(&root);
            panic!("boom");
        }));
        assert!(result.is_err());
        assert_eq!(
            current_policy(),
            ExecutionPolicy::Cli,
            "guard must restore the previous context while unwinding"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn concurrent_contexts_stay_isolated() {
        let root_a = temp_root("concurrent_a");
        let root_b = temp_root("concurrent_b");
        let handles: Vec<_> = [root_a.clone(), root_b.clone()]
            .into_iter()
            .map(|root| {
                std::thread::spawn(move || {
                    let _guard = ExecutionContextGuard::for_handler(&root);
                    let context = ExecContext::current();
                    std::thread::spawn(move || {
                        let _guard = ExecutionContextGuard::install(context);
                        let seen = ExecContext::current().fs_root().unwrap().to_path_buf();
                        assert_eq!(seen, root, "a thread must only see its own root");
                    })
                    .join()
                    .unwrap();
                })
            })
            .collect();
        for handle in handles {
            handle.join().unwrap();
        }
        let _ = std::fs::remove_dir_all(&root_a);
        let _ = std::fs::remove_dir_all(&root_b);
    }

    #[test]
    fn nxl_spawned_tasks_inherit_the_handler_policy() {
        let port = closed_port();
        let source = SourceFile::new(
            "spawn_policy.nxl",
            format!(
                "import std.http;\nfn work() {{ std.http.get(\"http://127.0.0.1:{port}/\"); }}\nlet t = spawn work();"
            ),
        );

        // CLI context: loopback is allowed, so the task fails at connect time.
        let cli_error = crate::vm::run(&source)
            .expect_err("a closed port must fail")
            .message;
        assert!(
            !cli_error.contains("blocked"),
            "CLI context must not apply the strict policy: {cli_error}"
        );
        assert!(cli_error.contains("cannot connect"), "{cli_error}");

        // Strict handler context: the spawned task must inherit it and refuse
        // the loopback destination before connecting.
        let root = temp_root("nxl_spawn");
        let strict_error = {
            let _guard = ExecutionContextGuard::for_handler(&root);
            crate::vm::run(&source)
                .expect_err("loopback must be blocked in a strict context")
                .message
        };
        assert!(
            strict_error.contains("blocked"),
            "spawned task must inherit the strict policy: {strict_error}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nested_nxl_spawned_tasks_inherit_the_handler_policy() {
        let port = closed_port();
        let source = SourceFile::new(
            "nested_spawn_policy.nxl",
            format!(
                "import std.http;\nfn inner() {{ std.http.get(\"http://127.0.0.1:{port}/\"); }}\nfn outer() {{ let i = spawn inner(); let r = await i; }}\nlet o = spawn outer();"
            ),
        );
        let root = temp_root("nxl_nested_spawn");
        let strict_error = {
            let _guard = ExecutionContextGuard::for_handler(&root);
            crate::vm::run(&source)
                .expect_err("the nested task must inherit the strict policy")
                .message
        };
        assert!(
            strict_error.contains("blocked"),
            "nested spawned task must inherit the strict policy: {strict_error}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn blocking_pool_threads_do_not_leak_context() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let root = temp_root("blocking");
        let root_for_task = root.clone();
        rt.block_on(async {
            // A guarded blocking task installs the strict context.
            tokio::task::spawn_blocking(move || {
                let _guard = ExecutionContextGuard::for_handler(&root_for_task);
                assert_eq!(current_policy(), ExecutionPolicy::Strict);
            })
            .await
            .unwrap();
            // The pool reuses the thread; the guard must have restored it.
            tokio::task::spawn_blocking(|| {
                assert_eq!(
                    current_policy(),
                    ExecutionPolicy::Cli,
                    "context leaked into a reused blocking thread"
                );
                assert!(ExecContext::current().fs_root().is_none());
            })
            .await
            .unwrap();
            // A panicking guarded task must not poison later tasks either.
            let panicked = tokio::task::spawn_blocking(|| {
                let _guard = ExecutionContextGuard::strict();
                panic!("boom");
            })
            .await;
            assert!(panicked.is_err());
            tokio::task::spawn_blocking(|| {
                assert_eq!(current_policy(), ExecutionPolicy::Cli);
            })
            .await
            .unwrap();
        });
        let _ = std::fs::remove_dir_all(&root);
    }
}
