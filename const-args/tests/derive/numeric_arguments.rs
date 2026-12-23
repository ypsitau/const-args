use alloc::string::String;
use const_args::{ArgError, Parser, Subcommand};

#[derive(Debug, PartialEq, Parser)]
struct Numeric {
    count: i32,
    #[arg(short, long)]
    ratio: Option<f64>,
    #[arg(long, default_value = "255")]
    limit: u8,
    #[arg(long, default_value = "-2")]
    offset: Option<i16>,
    #[command(subcommand)]
    command: Option<NumericCommand>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum NumericCommand {
    Set { value: i64 },
}

#[test]
fn numeric_values_defaults_and_subcommands() {
    let expected = Numeric {
        count: -42,
        ratio: Some(-1.5),
        limit: 255,
        offset: Some(-2),
        command: Some(NumericCommand::Set { value: -7 }),
    };
    let input = ["app", "-42", "--ratio", "-1.5", "set", "-7"];
    assert_eq!(Numeric::try_parse_from(input).unwrap(), expected);
    assert_eq!(
        Numeric::try_parse_owned_from(input.into_iter().map(String::from)).unwrap(),
        expected
    );
    assert_eq!(
        Numeric::try_parse_from(["app", "1", "--ratio=-2.5", "--limit", "3", "--offset", "4"]).unwrap(),
        Numeric { count: 1, ratio: Some(-2.5), limit: 3, offset: Some(4), command: None }
    );
    assert_eq!(Numeric::try_parse_from(["app", "1", "--ratio", "-inf"]).unwrap().ratio, Some(f64::NEG_INFINITY));
    assert_eq!(Numeric::try_parse_from(["app", "1", "-r", "-.5"]).unwrap().ratio, Some(-0.5));
    assert_eq!(Numeric::try_parse_from(["app", "1"]).unwrap().ratio, None);
}

#[test]
fn numeric_conversion_reports_errors() {
    for (args, name) in [
        (&["app", "not-a-number"][..], "count"),
        (&["app", "2147483648"][..], "count"),
        (&["app", "1", "--limit", "256"][..], "limit"),
        (&["app", "1", "--limit", "-1"][..], "limit"),
        (&["app", "1", "--ratio", "-1bad"][..], "ratio"),
        (&["app", "1", "set", "invalid"][..], "value"),
    ] {
        assert_eq!(Numeric::try_parse_from(args.iter().copied()), Err(ArgError::InvalidValue(name, "invalid number")));
    }
    assert_eq!(Numeric::try_parse_from(["app", "1", "--ratio", "--limit"]), Err(ArgError::MissingOptValue("ratio")));
    assert_eq!(
        Numeric::try_parse_from(["app", "1", "--limit", "3", "--limit", "4"]),
        Err(ArgError::DuplicateArgument("limit"))
    );
}
