use alloc::string::String;
use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct Mixed<'a> {
    borrowed: &'a str,
    owned: String,
}

#[test]
fn mixed_borrowed_and_owned() {
    assert_eq!(
        Mixed::try_parse_from(["app", "borrowed", "owned"]).unwrap(),
        Mixed {
            borrowed: "borrowed",
            owned: String::from("owned")
        }
    );
}
