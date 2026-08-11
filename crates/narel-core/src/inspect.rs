use serde::Serialize;

use crate::{SPECIFICATION_VERSION, SemanticDocument, SemanticNode};

#[derive(Serialize)]
struct Inspection<'a> {
    narel: &'static str,
    document: InspectionDocument<'a>,
}

#[derive(Serialize)]
struct InspectionDocument<'a> {
    nodes: Vec<InspectionNode<'a>>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum InspectionNode<'a> {
    Heading { level: u8, text: &'a str },
    Text { text: &'a str },
}

/// Produces deterministic, normalized, machine-readable inspection JSON.
///
/// # Panics
///
/// Panics only if Serde fails to serialize the fixed inspection representation,
/// which contains no fallible custom serializers.
#[must_use]
pub fn inspect(document: &SemanticDocument) -> String {
    let nodes = document
        .nodes()
        .iter()
        .map(|node| match node {
            SemanticNode::Heading(heading) => InspectionNode::Heading {
                level: heading.level(),
                text: heading.text(),
            },
            SemanticNode::Text(text) => InspectionNode::Text { text },
        })
        .collect();
    let inspection = Inspection {
        narel: SPECIFICATION_VERSION,
        document: InspectionDocument { nodes },
    };
    let mut output = serde_json::to_string_pretty(&inspection)
        .expect("inspection consists only of JSON-serializable semantic values");
    output.push('\n');
    output
}
