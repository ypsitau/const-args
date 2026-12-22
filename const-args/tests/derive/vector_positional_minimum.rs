use alloc::{string::String, vec, vec::Vec};
use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct RequiredPositionals {
    name: String,
    #[arg(num_args = 2)]
    values: Vec<u8>,
}

#[derive(Debug, PartialEq, Parser)]
struct OnlyPositionals {
    #[arg(num_args = 1..)]
    values: Vec<u8>,
}

#[test]
fn positional_minimum_is_enforced_when_no_values_are_given() {
    assert_eq!(
        OnlyPositionals::try_parse_from(["app"]),
        Err(ArgError::InvalidValueCount)
    );
    assert_eq!(
        RequiredPositionals::try_parse_from(["app", "name"]),
        Err(ArgError::InvalidValueCount)
    );
    assert_eq!(
        RequiredPositionals::try_parse_from(["app", "name", "1"]),
        Err(ArgError::InvalidValueCount)
    );
    assert_eq!(
        RequiredPositionals::try_parse_from(["app", "name", "1", "2"]).unwrap().values,
        vec![1, 2]
    );
}
