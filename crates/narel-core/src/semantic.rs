/// The normalized, serialization-independent document and Cycle 1 canonical IR.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticDocument {
    nodes: Vec<SemanticNode>,
}

impl SemanticDocument {
    pub(crate) const fn new(nodes: Vec<SemanticNode>) -> Self {
        Self { nodes }
    }

    /// Returns document nodes in their semantic order.
    #[must_use]
    pub fn nodes(&self) -> &[SemanticNode] {
        &self.nodes
    }
}

/// A semantic node admitted by an observed Cycle 1 fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticNode {
    Heading(Heading),
    Text(String),
}

/// A ranked document heading.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Heading {
    level: u8,
    text: String,
}

impl Heading {
    pub(crate) const fn new(level: u8, text: String) -> Self {
        Self { level, text }
    }

    /// Returns the semantic heading rank, from 1 through 6.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Returns the heading's textual content.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}
