use alloc::{string::String, vec, vec::Vec};
use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct Delimited {
    #[arg(long, value_delimiter = ',')]
    values: Vec<String>,
}

#[test]
fn delimiter_works_with_default_count() {
    assert_eq!(
        Delimited::try_parse_owned_from(["app", "--values=a,b", "c"].into_iter().map(String::from)).unwrap(),
        Delimited { values: vec![String::from("a"), String::from("b"), String::from("c")] }
    );
}
