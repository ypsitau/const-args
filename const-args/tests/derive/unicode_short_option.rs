use const_args::{ArgError, Parser};

#[derive(Debug, PartialEq, Parser)]
struct UnicodeShort {
    #[arg(short = '\u{1f980}')]
    flag: bool,
    #[arg(short = 'a')]
    other: bool,
}

#[test]
fn derive_parses_unicode_short_option() {
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-\u{1f980}"]).unwrap(),
        UnicodeShort { flag: true, other: false }
    );
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-\u{1f980}a"]).unwrap(),
        UnicodeShort { flag: true, other: true }
    );
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-aa"]),
        Err(ArgError::DuplicateArgument("other"))
    );
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-\u{1f980}x"]),
        Err(ArgError::UnknownOption)
    );
}

#[cfg(feature = "std")]
#[test]
fn help_uses_cargo_name() {
    let mut output = alloc::vec::Vec::new();
    UnicodeShort::command().print_help_std(&mut output).unwrap();
    let help = core::str::from_utf8(&output).unwrap();
    assert!(help.contains(alloc::format!("Usage: {} [OPTIONS]", env!("CARGO_PKG_NAME")).as_str()));
}
