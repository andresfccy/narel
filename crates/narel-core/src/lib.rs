//! Serialization-independent semantics, source-aware analysis, and diagnostics.

mod diagnostic;
mod inspect;
mod parse;
mod semantic;

pub use diagnostic::{Diagnostic, DiagnosticCode, Severity, SourceLocation, SourceSpan};
pub use inspect::inspect;
pub use parse::analyze;
pub use semantic::{Heading, SemanticDocument, SemanticNode};

/// The only specification version understood by Cycle 1.
pub const SPECIFICATION_VERSION: &str = "0.1";
