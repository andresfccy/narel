use json_spanned_value::spanned::Value as SpannedValue;

use crate::{
    Diagnostic, DiagnosticCode, Heading, SPECIFICATION_VERSION, SemanticDocument, SemanticNode,
    SourceSpan,
};

struct RawDocument {
    version: RawField<String>,
    nodes: Vec<RawNode>,
}

struct RawNode {
    kind: RawField<String>,
    level: Option<RawField<u64>>,
    text: RawField<String>,
    span: SourceSpan,
}

struct RawField<T> {
    value: T,
    span: SourceSpan,
}

/// Parses JSON syntax, validates the temporary schema, and returns normalized semantics.
///
/// # Errors
///
/// Returns structured diagnostics when JSON syntax, the temporary schema, or a
/// semantic constraint is invalid.
pub fn analyze(source: &str) -> Result<SemanticDocument, Vec<Diagnostic>> {
    let value: SpannedValue = json_spanned_value::from_str(source).map_err(|error| {
        let offset = offset_for_line_column(source, error.line(), error.column());
        vec![Diagnostic::error(
            DiagnosticCode::SYNTAX,
            format!("invalid JSON: {error}"),
            Some(SourceSpan::from_offsets(
                source,
                offset,
                (offset + 1).min(source.len()),
            )),
            None,
        )]
    })?;

    let raw = decode_raw(source, &value)?;
    analyze_raw(raw)
}

fn decode_raw(source: &str, value: &SpannedValue) -> Result<RawDocument, Vec<Diagnostic>> {
    require_object(source, value, "specification root")?;
    reject_unknown_fields(source, value, &["narel", "document"])?;
    let version_value = required(source, value, "/narel", "string specification version")?;
    let version = string_field(source, version_value, "specification version")?;
    let document = required(source, value, "/document", "document object")?;
    require_object(source, document, "document")?;
    reject_unknown_fields(source, document, &["nodes"])?;
    let nodes_value = required(source, value, "/document/nodes", "nodes array")?;
    let nodes = nodes_value.get_ref().as_array().ok_or_else(|| {
        vec![shape_diagnostic(
            source,
            nodes_value,
            "`document.nodes` must be an array",
        )]
    })?;

    let mut raw_nodes = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        require_object(source, node, "semantic node")?;
        reject_unknown_fields(source, node, &["type", "level", "text"])?;
        let base = format!("/document/nodes/{index}");
        let kind_value = required(source, value, &format!("{base}/type"), "node type")?;
        let text_value = required(source, value, &format!("{base}/text"), "node text")?;
        let level = value
            .pointer(&format!("{base}/level"))
            .map(|level| number_field(source, level, "heading level"))
            .transpose()?;
        raw_nodes.push(RawNode {
            kind: string_field(source, kind_value, "node type")?,
            level,
            text: string_field(source, text_value, "node text")?,
            span: span(source, node),
        });
    }

    Ok(RawDocument {
        version,
        nodes: raw_nodes,
    })
}

fn analyze_raw(raw: RawDocument) -> Result<SemanticDocument, Vec<Diagnostic>> {
    if raw.version.value != SPECIFICATION_VERSION {
        return Err(vec![Diagnostic::error(
            DiagnosticCode::VERSION,
            format!("unsupported specification version `{}`", raw.version.value),
            Some(raw.version.span),
            Some(format!("use version `{SPECIFICATION_VERSION}`")),
        )]);
    }

    let mut nodes = Vec::with_capacity(raw.nodes.len());
    for node in raw.nodes {
        match node.kind.value.as_str() {
            "heading" => {
                let Some(level) = node.level.as_ref() else {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::SHAPE,
                        "heading node requires numeric field `level`",
                        Some(node.span),
                        None,
                    )]);
                };
                let Ok(normalized_level) = u8::try_from(level.value) else {
                    return Err(vec![invalid_heading(level.span, level.value)]);
                };
                if !(1..=6).contains(&normalized_level) {
                    return Err(vec![invalid_heading(
                        level.span,
                        u64::from(normalized_level),
                    )]);
                }
                nodes.push(SemanticNode::Heading(Heading::new(
                    normalized_level,
                    node.text.value,
                )));
            }
            "text" => {
                if let Some(level) = &node.level {
                    return Err(vec![Diagnostic::error(
                        DiagnosticCode::SHAPE,
                        "text node does not support field `level`",
                        Some(level.span),
                        Some("remove `level` from the text node".into()),
                    )]);
                }
                nodes.push(SemanticNode::Text(node.text.value));
            }
            unknown => {
                return Err(vec![Diagnostic::error(
                    DiagnosticCode::UNKNOWN_NODE,
                    format!("unknown semantic node type `{unknown}`"),
                    Some(node.kind.span),
                    Some("supported node types are `heading` and `text`".into()),
                )]);
            }
        }
    }
    Ok(SemanticDocument::new(nodes))
}

fn invalid_heading(span: SourceSpan, level: u64) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::HEADING_LEVEL,
        format!("heading level `{level}` is outside the supported range 1..=6"),
        Some(span),
        Some("choose a heading level from 1 through 6".into()),
    )
}

fn required<'a>(
    source: &str,
    root: &'a SpannedValue,
    pointer: &str,
    description: &str,
) -> Result<&'a SpannedValue, Vec<Diagnostic>> {
    root.pointer(pointer).ok_or_else(|| {
        vec![Diagnostic::error(
            DiagnosticCode::SHAPE,
            format!("missing required {description} at `{pointer}`"),
            Some(span(source, root)),
            None,
        )]
    })
}

fn require_object(source: &str, value: &SpannedValue, name: &str) -> Result<(), Vec<Diagnostic>> {
    if value.get_ref().is_object() {
        Ok(())
    } else {
        Err(vec![shape_diagnostic(
            source,
            value,
            format!("{name} must be an object"),
        )])
    }
}

fn reject_unknown_fields(
    source: &str,
    value: &SpannedValue,
    allowed: &[&str],
) -> Result<(), Vec<Diagnostic>> {
    let Some(object) = value.get_ref().as_object() else {
        return Ok(());
    };
    for (key, _) in object.iter() {
        if !allowed.contains(&key.get_ref().as_str()) {
            return Err(vec![Diagnostic::error(
                DiagnosticCode::SHAPE,
                format!("unknown specification field `{}`", key.get_ref()),
                Some(SourceSpan::from_offsets(source, key.start(), key.end())),
                Some("remove the unsupported field".into()),
            )]);
        }
    }
    Ok(())
}

fn string_field(
    source: &str,
    value: &SpannedValue,
    name: &str,
) -> Result<RawField<String>, Vec<Diagnostic>> {
    value
        .get_ref()
        .as_string()
        .map(|text| RawField {
            value: text.to_owned(),
            span: span(source, value),
        })
        .ok_or_else(|| {
            vec![shape_diagnostic(
                source,
                value,
                format!("{name} must be a string"),
            )]
        })
}

fn number_field(
    source: &str,
    value: &SpannedValue,
    name: &str,
) -> Result<RawField<u64>, Vec<Diagnostic>> {
    value
        .get_ref()
        .as_number()
        .and_then(serde_json::Number::as_u64)
        .map(|number| RawField {
            value: number,
            span: span(source, value),
        })
        .ok_or_else(|| {
            vec![shape_diagnostic(
                source,
                value,
                format!("{name} must be a non-negative integer"),
            )]
        })
}

fn shape_diagnostic(source: &str, value: &SpannedValue, message: impl Into<String>) -> Diagnostic {
    Diagnostic::error(
        DiagnosticCode::SHAPE,
        message,
        Some(span(source, value)),
        None,
    )
}

fn span(source: &str, value: &SpannedValue) -> SourceSpan {
    SourceSpan::from_offsets(source, value.start(), value.end())
}

fn offset_for_line_column(source: &str, line: usize, column: usize) -> usize {
    let line_start = source
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum::<usize>();
    source[line_start..]
        .char_indices()
        .nth(column.saturating_sub(1))
        .map_or(source.len(), |(offset, _)| line_start + offset)
}
