use const_args::Parser;
use super::value_enum_arguments::Mode;

#[derive(Debug, PartialEq, Parser)]
struct BorrowedEnum<'a> {
    name: &'a str,
    #[arg(long)]
    mode: Mode,
}

#[test]
fn borrowed_and_enum_arguments() {
    assert_eq!(
        BorrowedEnum::try_parse_from(["app", "item", "--mode", "fast"]).unwrap(),
        BorrowedEnum { name: "item", mode: Mode::Fast }
    );
}
