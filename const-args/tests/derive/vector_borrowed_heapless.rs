use alloc::string::String;
use const_args::{ArgError, Parser};

const CAPACITY: usize = 2;

#[derive(Debug, PartialEq, Parser)]
struct BorrowedFixed<'a> {
    #[arg(value_delimiter = ',')]
    values: heapless::Vec<&'a str, CAPACITY>,
}

#[test]
fn borrowed_heapless_positionals_respect_capacity() {
    let input = String::from("first,second");
    let parsed = BorrowedFixed::try_parse_from(["app", input.as_str()]).unwrap();
    assert_eq!(parsed.values.as_slice(), &["first", "second"]);
    assert_eq!(parsed.values[0].as_ptr(), input.as_ptr());
    assert_eq!(
        BorrowedFixed::try_parse_from(["app", "first,second,third"]),
        Err(ArgError::InvalidValueCount("values"))
    );
}
