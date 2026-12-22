use const_args::Parser;

#[cfg(feature = "std")]
#[derive(Parser)]
#[command(name = "", version = "")]
struct EmptyCommandName {
    flag: bool,
}

#[cfg(feature = "std")]
#[test]
fn empty_name_omits_usage() {
    let mut output = alloc::vec::Vec::new();
    EmptyCommandName::command().print_help_std(&mut output).unwrap();
    assert!(!core::str::from_utf8(&output).unwrap().contains("Usage:"));
    assert!(!EmptyCommandName::try_parse_from(["app"]).unwrap().flag);
}
