use std::process::Command;

const VALID: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../specs/static-page/hello.json"
);
const GOLDEN: &str = include_str!("../../../specs/static-page/hello.inspect.json");
const INVALID: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../narel-core/tests/fixtures/invalid/invalid-heading-level.json"
);

#[test]
fn valid_inspect_writes_normalized_golden() {
    let output = Command::new(env!("CARGO_BIN_EXE_narel"))
        .args(["inspect", VALID])
        .output()
        .expect("run narel");
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), GOLDEN);
    assert!(output.stderr.is_empty());
}

#[test]
fn invalid_inspect_renders_structured_diagnostic() {
    let output = Command::new(env!("CARGO_BIN_EXE_narel"))
        .args(["inspect", INVALID])
        .output()
        .expect("run narel");
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("error[NAR103]"));
    assert!(error.contains(":5:37"));
    assert!(output.stdout.is_empty());
}
