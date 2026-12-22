use alloc::string::String;
use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct Fixed {
    #[arg(long, value_delimiter = ',')]
    values: heapless::Vec<u8, 3>,
}

#[test]
fn heapless_capacity_and_owned_iterator() {
    assert!(Fixed::try_parse_from(["app", "--values"]).unwrap().values.is_empty());
    assert_eq!(Fixed::try_parse_from(["app", "--values", "1,2"]).unwrap().values.as_slice(), &[1, 2]);
    assert_eq!(
        Fixed::try_parse_owned_from(["app", "--values", "1", "--values", "2,3"].into_iter().map(String::from))
            .unwrap().values.as_slice(),
        &[1, 2, 3]
    );
    assert_eq!(Fixed::try_parse_from(["app", "--values", "1,2,3,4"]), Err(ArgError::InvalidValueCount));
    assert_eq!(
        Fixed::try_parse_from(["app", "--values", "1,2", "--values", "3,4"]),
        Err(ArgError::CapacityExceeded)
    );
}

const CAPACITY: usize = 2;

#[derive(Debug, PartialEq, Parser)]
struct FixedBounds {
    #[arg(long, num_args = CAPACITY)]
    exact: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0..=CAPACITY)]
    inclusive: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0..(CAPACITY + 1))]
    exclusive: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0)]
    zero: heapless::Vec<u8, 0>,
}

#[test]
fn explicit_counts_accept_capacity_boundary() {
    let args = FixedBounds::try_parse_from([
        "app", "--exact", "1", "2", "--inclusive", "3", "4", "--exclusive", "5", "6", "--zero",
    ]).unwrap();
    assert_eq!(args.exact.as_slice(), &[1, 2]);
    assert_eq!(args.inclusive.as_slice(), &[3, 4]);
    assert_eq!(args.exclusive.as_slice(), &[5, 6]);
    assert!(args.zero.is_empty());
}
