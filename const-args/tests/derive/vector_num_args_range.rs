use alloc::{vec, vec::Vec};
use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct Ranges {
    #[arg(long, num_args = 1..3)]
    values: Vec<u8>,
}

#[test]
fn exclusive_ranges_and_occurrence_boundaries() {
    assert_eq!(Ranges::try_parse_from(["app", "--values", "1", "2"]).unwrap().values, vec![1, 2]);
    assert_eq!(Ranges::try_parse_from(["app", "--values", "--values", "1"]), Err(ArgError::MissingOptValue("values")));
    assert_eq!(
        Ranges::try_parse_from(["app", "--values", "1", "--values", "2", "3"]).unwrap().values,
        vec![1, 2, 3]
    );
}
