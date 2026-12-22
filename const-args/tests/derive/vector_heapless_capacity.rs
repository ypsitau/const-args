use alloc::string::String;
use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct Fixed {
    #[arg(long, value_delimiter = ',')]
    values: heapless::Vec<u8, 3>,
}

#[derive(Debug, PartialEq, Parser)]
struct FixedExpanded {
    #[arg(long, num_args = 1..=4)]
    values: heapless::Vec<u8, 2>,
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
    assert_eq!(
        FixedExpanded::try_parse_from(["app", "--values", "1", "2", "3"]),
        Err(ArgError::CapacityExceeded)
    );
}
