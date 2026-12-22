use alloc::{string::String, vec};

#[test]
fn parse_each_preserves_iterator_and_early_break() {
    const SPECS: &[const_args::ArgSpec] = &[
        const_args::ArgSpec::opt_flag("help").break_parsing(),
        const_args::ArgSpec::positional("required"),
    ];
    const PARSER_SPEC: const_args::ArgParserSpec = const_args::ArgParserSpec::new(SPECS);
    let parser = const_args::ArgParser::new(&PARSER_SPEC, const_args::ArgConfig::new());
    let mut args = vec![
        String::from("app"),
        String::from("--help"),
        String::from("remaining"),
    ]
    .into_iter();
    parser.parse_each(&mut args, |_| {}).unwrap();
    assert_eq!(args.next().as_deref(), Some("remaining"));
}
