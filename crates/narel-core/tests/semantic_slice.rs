use narel_core::{SemanticNode, analyze, inspect};

const VALID: &str = include_str!("../../../specs/static-page/hello.json");
const GOLDEN: &str = include_str!("../../../specs/static-page/hello.inspect.json");

#[test]
fn parses_fixture_into_typed_semantics() {
    let document = analyze(VALID).expect("valid fixture");
    assert_eq!(document.nodes().len(), 2);
    let SemanticNode::Heading(heading) = &document.nodes()[0] else {
        panic!("first node should be a heading");
    };
    assert_eq!(heading.level(), 1);
    assert_eq!(heading.text(), "Hello Narel");
    assert_eq!(
        document.nodes()[1],
        SemanticNode::Text("A semantic frontend.".into())
    );
}

#[test]
fn normalized_inspection_matches_reviewed_golden() {
    let document = analyze(VALID).expect("valid fixture");
    assert_eq!(inspect(&document), GOLDEN);
    assert_eq!(inspect(&document), inspect(&document));
}

#[test]
fn invalid_fixtures_have_stable_codes_and_locations() {
    let cases = [
        (
            include_str!("fixtures/invalid/unsupported-version.json"),
            "NAR101",
            2,
            12,
        ),
        (
            include_str!("fixtures/invalid/malformed-version.json"),
            "NAR100",
            2,
            12,
        ),
        (
            include_str!("fixtures/invalid/unknown-node.json"),
            "NAR102",
            5,
            17,
        ),
        (
            include_str!("fixtures/invalid/invalid-heading-level.json"),
            "NAR103",
            5,
            37,
        ),
    ];

    for (source, code, line, column) in cases {
        let diagnostics = analyze(source).expect_err("fixture should be invalid");
        let diagnostic = &diagnostics[0];
        assert_eq!(diagnostic.code.as_str(), code);
        let start = diagnostic
            .span
            .expect("semantic diagnostics have spans")
            .start;
        assert_eq!((start.line, start.column), (line, column));
    }
}

#[test]
fn malformed_json_is_structured() {
    let diagnostic = &analyze("{\n  \"narel\":").expect_err("JSON is incomplete")[0];
    assert_eq!(diagnostic.code.as_str(), "NAR001");
    assert!(diagnostic.span.is_some());
}

#[test]
fn heading_level_constraint_holds_across_boundary_values() {
    for level in 1..=6 {
        let source = format!(
            r#"{{"narel":"0.1","document":{{"nodes":[{{"type":"heading","level":{level},"text":"Rank"}}]}}}}"#
        );
        assert!(analyze(&source).is_ok(), "level {level} should be valid");
    }
    for level in [0, 7, u64::MAX] {
        let source = format!(
            r#"{{"narel":"0.1","document":{{"nodes":[{{"type":"heading","level":{level},"text":"Rank"}}]}}}}"#
        );
        let diagnostic = &analyze(&source).expect_err("boundary level should fail")[0];
        assert_eq!(diagnostic.code.as_str(), "NAR103");
    }
}
