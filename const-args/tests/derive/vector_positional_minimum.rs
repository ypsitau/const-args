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
        RequiredPositionals::try_parse_from(["app", "name"]),
        Err(ArgError::InvalidValueCount("values"))
    );
    assert_eq!(
        RequiredPositionals::try_parse_from(["app", "name", "1"]),
        Err(ArgError::InvalidValueCount("values"))
    );
    assert_eq!(
        RequiredPositionals::try_parse_from(["app", "name", "1", "2"]).unwrap().values,
        vec![1, 2]
    );
}

#[test]
fn only_positionals_accepts_one_or_more_values() {
    assert_eq!(
        OnlyPositionals::try_parse_from(["app"]),
        Err(ArgError::InvalidValueCount("values"))
    );
    assert_eq!(
        OnlyPositionals::try_parse_from(["app", "1"]).unwrap(),
        OnlyPositionals { values: vec![1] }
    );
    assert_eq!(
        OnlyPositionals::try_parse_from(["app", "1", "2", "3"]).unwrap(),
        OnlyPositionals { values: vec![1, 2, 3] }
    );
}
