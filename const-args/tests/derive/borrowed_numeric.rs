use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct BorrowedNumeric<'a> {
    name: &'a str,
    number: i16,
}

#[test]
fn borrowed_and_numeric_arguments() {
    assert_eq!(
        BorrowedNumeric::try_parse_from(["app", "item", "-12"]).unwrap(),
        BorrowedNumeric { name: "item", number: -12 }
    );
}
