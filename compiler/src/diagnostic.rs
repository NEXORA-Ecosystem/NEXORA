use crate::source::{SourceFile, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
    Hint,
}

impl Severity {
    /// The lower-case name used in rendered and machine-readable output.
    pub fn as_str(&self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
            Severity::Hint => "hint",
        }
    }
}

/// A related location: a secondary place the diagnostic points at, such as
/// the declaration of a name the compiler suggests.
///
/// A note without a span names a file only; a note with a span is rendered as
/// a location inside that file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticNote {
    pub message: String,
    /// The file the note belongs to. `None` means the note belongs to the
    /// file of the diagnostic itself.
    pub file: Option<String>,
    pub span: Option<Span>,
}

impl DiagnosticNote {
    /// A note that points at a place in the diagnostic's own file.
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            file: None,
            span: Some(span),
        }
    }

    /// A note that points at a place in another file.
    pub fn in_file(message: impl Into<String>, file: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            file: Some(file.into()),
            span: Some(span),
        }
    }

    /// A note that names a file without pointing at a place in it.
    pub fn about_file(message: impl Into<String>, file: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            file: Some(file.into()),
            span: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
    /// The file the diagnostic was raised in. The compiler raises a
    /// diagnostic while it works on one file, so the file is known where the
    /// diagnostic leaves that file; a diagnostic that has no file (a missing
    /// file, a package error) leaves it unset.
    pub file: Option<String>,
    /// Related locations: the places the diagnostic points at in addition to
    /// its own.
    pub notes: Vec<DiagnosticNote>,
}

/// A `Result` whose error is a boxed diagnostic.
///
/// `Diagnostic` is a rich, public value type; boxing the error preserves its
/// fields and rendering API while avoiding large `Err` variants in compiler
/// signatures. The allocation occurs only on failure paths.
pub type DiagnosticResult<T> = Result<T, Box<Diagnostic>>;

impl Diagnostic {
    /// An unboxed diagnostic for conversions and callers that need the value.
    pub(crate) fn plain_error(
        code: impl Into<String>,
        message: impl Into<String>,
        span: Span,
    ) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Error,
            message: message.into(),
            span,
            help: None,
            file: None,
            notes: Vec::new(),
        }
    }

    /// The boxed error used throughout compiler `Result` signatures.
    pub fn error(code: impl Into<String>, message: impl Into<String>, span: Span) -> Box<Self> {
        Box::new(Self::plain_error(code, message, span))
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Box<Self> {
        self.help = Some(help.into());
        Box::new(self)
    }

    /// Record the file the diagnostic was raised in.
    pub fn with_file(mut self, file: impl Into<String>) -> Box<Self> {
        self.file = Some(file.into());
        Box::new(self)
    }

    /// Attach a related location.
    pub fn with_note(mut self, note: DiagnosticNote) -> Box<Self> {
        self.notes.push(note);
        Box::new(self)
    }

    /// The diagnostic rendered for a human reader.
    ///
    /// `source` is the file the diagnostic was raised in: the excerpt and the
    /// position come from it, so the two always agree.
    pub fn render(&self, source: &SourceFile) -> String {
        let (line, column) = source.line_column(self.span.start);
        let source_line = source
            .text
            .lines()
            .nth(line.saturating_sub(1))
            .unwrap_or("");
        let caret_width = source
            .text
            .get(self.span.start..self.span.end)
            .map_or(1, |text| text.chars().count().max(1));
        let label = self.severity.as_str();
        let mut rendered = format!(
            "{label}[{}]: {}\n  --> {}:{line}:{column}\n   |\n{line:>3} | {source_line}\n   | {}{}",
            self.code,
            self.message,
            source.name,
            " ".repeat(column.saturating_sub(1)),
            "^".repeat(caret_width)
        );
        if let Some(help) = &self.help {
            rendered.push_str(&format!("\n   = help: {help}"));
        }
        for note in &self.notes {
            // A note in the diagnostic's own file is located in it; a note in
            // another file names that file.
            let place = match (&note.file, note.span) {
                (None, Some(span)) => {
                    let (line, column) = source.line_column(span.start);
                    format!("{line}:{column}")
                }
                (Some(file), _) => file.clone(),
                (None, None) => String::new(),
            };
            if place.is_empty() {
                rendered.push_str(&format!("\n   = note: {}", note.message));
            } else {
                rendered.push_str(&format!("\n   = note: {} ({place})", note.message));
            }
        }
        rendered
    }
}

/// The candidate closest to `name` within a small edit distance, for
/// "did you mean" help on unknown names. Candidates are compared by their
/// final `::`/`.`-separated segment, so a qualified declaration still matches
/// a bare name written at the use site.
pub(crate) fn closest_name<'a>(
    name: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    fn distance(left: &str, right: &str) -> usize {
        let left: Vec<char> = left.chars().collect();
        let right: Vec<char> = right.chars().collect();
        let mut previous: Vec<usize> = (0..=right.len()).collect();
        for (i, l) in left.iter().enumerate() {
            let mut current = vec![i + 1];
            for (j, r) in right.iter().enumerate() {
                let substitution = previous[j] + usize::from(l != r);
                current.push((previous[j + 1] + 1).min(current[j] + 1).min(substitution));
            }
            previous = current;
        }
        previous[right.len()]
    }
    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        let short = candidate
            .rsplit("::")
            .next()
            .and_then(|segment| segment.rsplit('.').next())
            .unwrap_or(candidate);
        if short == name {
            continue;
        }
        let score = distance(name, short);
        if score <= 2 && best.is_none_or(|(best_score, _)| score < best_score) {
            best = Some((score, candidate));
        }
    }
    best.map(|(_, candidate)| candidate.to_owned())
}
