use std::process::Command;

#[test]
fn parses_hello_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-hello-derive"))
        .args(["-f", "--value1", "example", "first", "second"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert!(stdout.contains("cmd_name:"));
    assert!(stdout.contains("flag1: true"));
    assert!(stdout.contains("value1: Some(\"example\")"));
    assert!(stdout.contains("arg1: Some(\"first\")"));
    assert!(stdout.contains("arg2: Some(\"second\")"));
}

#[test]
fn parses_combined_short_options() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-hello-derive"))
        .args(["-fgVexample", "first"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert!(stdout.contains("flag1: true"));
    assert!(stdout.contains("flag2: true"));
    assert!(stdout.contains("value1: Some(\"example\")"));
    assert!(stdout.contains("arg1: Some(\"first\")"));
}

#[test]
fn displays_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-hello-derive"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = std::str::from_utf8(&output.stderr).unwrap();
    assert!(stderr.contains("--help"));
    assert!(stderr.contains("Show help"));
    assert!(stderr.contains("--version"));
    assert!(stderr.contains("Show version"));
    assert!(stderr.contains("--value1"));
}

#[test]
fn rejects_invalid_arguments_after_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-hello-derive"))
        .args(["--help", "--unknown"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"Unknown option\n");
}
