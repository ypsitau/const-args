use alloc::{vec, vec::Vec};
use const_args::{ArgError, Parser, ValueEnum};

#[derive(Debug, PartialEq, ValueEnum)]
enum Mode {
    Fast,
    Slow,
}

#[derive(Debug, PartialEq, Parser)]
struct Values<'a> {
    #[arg(long, num_args = 2..=3, value_delimiter = ',')]
    numbers: Vec<i32>,
    #[arg(long)]
    names: Vec<&'a str>,
    #[arg(long, num_args = 1.., value_delimiter = ',')]
    modes: Vec<Mode>,
    rest: Vec<&'a str>,
}

#[test]
fn vectors_parse_multiple_occurrences_and_delimiters() {
    let args = ["app", "--numbers", "1,-2", "--numbers", "3", "4", "5",
        "--names", "one", "--names=two", "--modes", "fast,slow"];
    assert_eq!(
        Values::try_parse_from(args).unwrap(),
        Values {
            numbers: vec![1, -2, 3, 4, 5],
            names: vec!["one", "two"],
            modes: vec![Mode::Fast, Mode::Slow],
            rest: vec![],
        }
    );
    assert_eq!(
        Values::try_parse_from(["app", "first", "second"]).unwrap().rest,
        vec!["first", "second"]
    );
    assert_eq!(
        Values::try_parse_from(["app", "--numbers", "1"]),
        Err(ArgError::InvalidValueCount("numbers"))
    );
    assert_eq!(
        Values::try_parse_from(["app", "--numbers=1,2,3,4"]),
        Err(ArgError::InvalidValueCount("numbers"))
    );
    assert_eq!(
        Values::try_parse_from(["app", "--numbers", "bad,2"]),
        Err(ArgError::InvalidValue("numbers", "invalid number"))
    );
}
