use std::process::Command;

#[test]
fn parses_add_and_remove() {
    for (subcommand, variant, flag, value) in [
        ("add", "Add", "aflag1", "avalue1"),
        ("remove", "Remove", "rflag1", "rvalue1"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_demo-subcmd-derive"))
            .args(["--flag2", "--value1", "parent", subcommand, "-f", "-v", "child"])
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = std::str::from_utf8(&output.stdout).unwrap();
        assert!(stdout.contains("cmd_name:"));
        assert!(stdout.contains("flag2: true"));
        assert!(stdout.contains("value1: Some(\"parent\")"));
        assert!(stdout.contains(&format!("subcmd: Some({variant}")));
        assert!(stdout.contains(&format!("{flag}: true")));
        assert!(stdout.contains(&format!("{value}: Some(\"child\")")));
    }
}

#[test]
fn subcommand_is_optional() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-subcmd-derive"))
        .arg("--flag1")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert!(stdout.contains("flag1: true"));
    assert!(stdout.contains("subcmd: None"));
}

#[test]
fn displays_top_level_and_subcommand_help() {
    for (args, expected, absent) in [
        (&["--help"][..], "--flag1", "--aflag1"),
        (&["add", "--help"][..], "--aflag1", "--rflag1"),
        (&["remove", "--help"][..], "--rflag1", "--aflag1"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_demo-subcmd-derive"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        let stderr = std::str::from_utf8(&output.stderr).unwrap();
        assert!(stderr.contains("Show help"));
        assert!(stderr.contains(expected));
        assert!(!stderr.contains(absent));
    }
}

#[test]
fn displays_subcommand_argument_in_top_level_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_demo-subcmd-derive"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stderr = std::str::from_utf8(&output.stderr).unwrap();
    assert!(
        stderr.contains("Arguments:\n  SUBCMD  Subcommand to execute"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Commands:\n  add     Add subcommand\n  remove  Remove subcommand\n"),
        "{stderr}"
    );
}

#[test]
fn rejects_unknown_subcommand_and_invalid_arguments_after_help() {
    for (args, error) in [
        (&["unknown"][..], "Unknown subcommand\n"),
        (&["add", "--help", "--unknown"][..], "Unknown option\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_demo-subcmd-derive"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, error.as_bytes());
    }
}
