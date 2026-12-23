use const_args::{ArgError, Parser};
use super::value_enum_arguments::Mode;

#[derive(Debug, PartialEq, Parser)]
struct InvalidEnumDefault {
    #[arg(long, default_value = "invalid")]
    mode: Option<Mode>,
}

#[test]
fn invalid_enum_default() {
    assert_eq!(InvalidEnumDefault::try_parse_from(["app"]), Err(ArgError::InvalidValue("mode", "unknown value")));
    assert_eq!(
        InvalidEnumDefault::try_parse_from(["app", "--mode", "fast"]).unwrap().mode,
        Some(Mode::Fast)
    );
}
