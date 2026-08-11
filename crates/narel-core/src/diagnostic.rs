use std::fmt;

/// A stable diagnostic identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DiagnosticCode(&'static str);

impl DiagnosticCode {
    pub(crate) const SYNTAX: Self = Self("NAR001");
    pub(crate) const SHAPE: Self = Self("NAR100");
    pub(crate) const VERSION: Self = Self("NAR101");
    pub(crate) const UNKNOWN_NODE: Self = Self("NAR102");
    pub(crate) const HEADING_LEVEL: Self = Self("NAR103");

    /// Returns the stable textual code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

/// Diagnostic severity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
}

/// One-based human source coordinates plus zero-based byte offsets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

/// A half-open source range.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceSpan {
    pub start: SourceLocation,
    pub end: SourceLocation,
}

impl SourceSpan {
    pub(crate) fn from_offsets(source: &str, start: usize, end: usize) -> Self {
        Self {
            start: location(source, start),
            end: location(source, end),
        }
    }
}

fn location(source: &str, offset: usize) -> SourceLocation {
    let safe_offset = offset.min(source.len());
    let prefix = &source[..safe_offset];
    let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
    SourceLocation {
        line: prefix.bytes().filter(|byte| *byte == b'\n').count() + 1,
        column: source[line_start..safe_offset].chars().count() + 1,
        offset: safe_offset,
    }
}

/// A structured semantic or serialization diagnostic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub severity: Severity,
    pub message: String,
    pub span: Option<SourceSpan>,
    pub help: Option<String>,
}

impl Diagnostic {
    pub(crate) fn error(
        code: DiagnosticCode,
        message: impl Into<String>,
        span: Option<SourceSpan>,
        help: Option<String>,
    ) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span,
            help,
        }
    }
}
