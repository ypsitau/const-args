use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct InvalidNumericDefault {
    #[arg(long, default_value = "256")]
    value: u8,
    #[arg(long, default_value = "invalid")]
    optional: Option<f32>,
}

#[test]
fn invalid_numeric_defaults() {
    assert_eq!(InvalidNumericDefault::try_parse_from(["app"]), Err(ArgError::InvalidValue("value", "invalid number")));
    assert_eq!(InvalidNumericDefault::try_parse_from(["app", "--value", "5"]), Err(ArgError::InvalidValue("optional", "invalid number")));
    assert_eq!(
        InvalidNumericDefault::try_parse_from(["app", "--value", "5", "--optional", "1.5"]).unwrap(),
        InvalidNumericDefault { value: 5, optional: Some(1.5) }
    );
}
