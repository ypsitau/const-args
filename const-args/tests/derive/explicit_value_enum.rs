use const_args::Parser;

mod named_string {
    #[derive(Debug, PartialEq, const_args::ValueEnum)]
    pub enum String {
        Choice,
    }
}

#[derive(Debug, PartialEq, Parser)]
struct ExplicitEnum {
    #[arg(value_enum)]
    value: named_string::String,
}

#[test]
fn explicit_value_enum_overrides_known_type_name() {
    assert_eq!(
        ExplicitEnum::try_parse_from(["app", "choice"]).unwrap(),
        ExplicitEnum { value: named_string::String::Choice }
    );
}
