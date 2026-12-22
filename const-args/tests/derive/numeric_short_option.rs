use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct NumericAndDigitOption {
    #[arg(short = '1')]
    flag: bool,
    value: i32,
}

#[test]
fn short_option_takes_precedence() {
    assert_eq!(
        NumericAndDigitOption::try_parse_from(["app", "-1", "-2"]).unwrap(),
        NumericAndDigitOption { flag: true, value: -2 }
    );
}
