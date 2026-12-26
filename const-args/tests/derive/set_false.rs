use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct Switch {
    #[arg(long, action = set_false)]
    enabled: bool,
    #[arg(long, action = set_true)]
    verbose: bool,
    #[arg(long, action = set)]
    explicit: Option<bool>,
    #[arg(long, action = count)]
    count: u8,
}

#[test]
fn set_false_defaults_to_true_and_turns_false_when_present() {
    let defaults = Switch::try_parse_from(["app"]).unwrap();
    assert!(defaults.enabled);
    assert!(!defaults.verbose);
    assert_eq!(defaults.explicit, None);
    assert_eq!(defaults.count, 0);

    let parsed = Switch::try_parse_from([
        "app",
        "--enabled",
        "--verbose",
        "--explicit",
        "false",
        "--count",
        "--count",
    ])
    .unwrap();
    assert!(!parsed.enabled);
    assert!(parsed.verbose);
    assert_eq!(parsed.explicit, Some(false));
    assert_eq!(parsed.count, 2);
}
