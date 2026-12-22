#![cfg(feature = "derive")]
#![no_std]

extern crate alloc;

use alloc::{string::String, vec};
use const_args::{ArgError, Parser, Subcommand, ValueEnum};

#[derive(Debug, PartialEq, Parser)]
#[command(name = "cli", version = "1.0", author = "Author")]
#[command(about = "Short description", long_about = "Long description")]
struct Cli<'a> {
    #[arg(short, long)]
    verbose: bool,
    #[arg(short = 'o', long)]
    output: Option<&'a str>,
    #[command(subcommand)]
    command: Option<Command<'a>>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command<'a> {
    Add {
        name: &'a str,
        #[arg(long, default_value = "normal")]
        mode: &'a str,
    },
    Remove {
        #[arg(short)]
        force: bool,
        name: &'a str,
    },
    List,
}

#[derive(Debug, PartialEq, Parser)]
#[command()]
#[command(name = "owned")]
struct Owned {
    #[arg(long)]
    output: String,
    #[command(subcommand)]
    command: OwnedCommand,
}

#[derive(Debug, PartialEq, Subcommand)]
enum OwnedCommand {
    Add { name: String },
}

#[derive(Debug, PartialEq, Parser)]
struct Nested<'a> {
    #[command(subcommand)]
    command: Outer<'a>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Outer<'a> {
    Parent {
        #[command(subcommand)]
        command: Inner<'a>,
    },
}

#[derive(Debug, PartialEq, Subcommand)]
enum Inner<'a> {
    Child { value: &'a str },
}

#[derive(Debug, PartialEq, Parser)]
struct Mixed<'a> {
    borrowed: &'a str,
    owned: String,
}

#[derive(Debug, PartialEq, Parser)]
struct OwnedNested {
    #[command(subcommand)]
    command: OwnedOuter,
}

#[cfg(feature = "std")]
#[derive(Debug, PartialEq, Parser)]
struct DocHelp<'a> {
    /// Enables detailed output.
    /// This additional detail is not included in help.
    /// Further details follow.
    verbose: bool,
    /// Select the output file.
    ///
    /// Uses an existing path.
    #[arg(long, help = "Explicit help takes precedence.")]
    output: Option<&'a str>,
    #[arg(long, long_help = "Explicit long help.")]
    explicit: bool,
}

#[derive(Debug, PartialEq, Subcommand)]
enum OwnedOuter {
    Parent {
        #[command(subcommand)]
        command: OwnedCommand,
    },
}

#[derive(Debug, PartialEq, Parser)]
struct UnicodeShort {
    #[arg(short = '\u{1f980}')]
    flag: bool,
}

#[derive(Debug, PartialEq, Parser)]
struct Numeric {
    count: i32,
    #[arg(short, long)]
    ratio: Option<f64>,
    #[arg(long, default_value = "255")]
    limit: u8,
    #[arg(long, default_value = "-2")]
    offset: Option<i16>,
    #[command(subcommand)]
    command: Option<NumericCommand>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum NumericCommand {
    Set { value: i64 },
}

#[derive(Debug, PartialEq, Parser)]
struct AllNumericTypes {
    #[arg(long)] u8_value: u8,
    #[arg(long)] u16_value: u16,
    #[arg(long)] u32_value: u32,
    #[arg(long)] u64_value: u64,
    #[arg(long)] u128_value: u128,
    #[arg(long)] usize_value: usize,
    #[arg(long)] i8_value: i8,
    #[arg(long)] i16_value: i16,
    #[arg(long)] i32_value: i32,
    #[arg(long)] i64_value: i64,
    #[arg(long)] i128_value: i128,
    #[arg(long)] isize_value: isize,
    #[arg(long)] f32_value: f32,
    #[arg(long)] f64_value: f64,
}

#[derive(Debug, PartialEq, Parser)]
struct InvalidNumericDefault {
    #[arg(long, default_value = "256")]
    value: u8,
    #[arg(long, default_value = "invalid")]
    optional: Option<f32>,
}

#[derive(Debug, PartialEq, Parser)]
struct BorrowedNumeric<'a> {
    name: &'a str,
    number: i16,
}

#[derive(Debug, PartialEq, Parser)]
struct NumericAndDigitOption {
    #[arg(short = '1')]
    flag: bool,
    value: i32,
}

#[derive(Debug, PartialEq, ValueEnum)]
enum Mode {
    Fast,
    SafeMode,
    #[value(name = "custom")]
    CustomMode,
}

type ModeAlias = Mode;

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

#[derive(Debug, PartialEq, Parser)]
struct EnumArgs {
    /// Select a mode.
    mode: Mode,
    #[arg(long)]
    other: Option<self::Mode>,
    #[arg(long, value_enum, default_value = "safe-mode")]
    fallback: Mode,
    #[command(subcommand)]
    command: Option<EnumCommand>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum EnumCommand {
    Set {
        mode: ModeAlias,
    },
}

#[derive(Debug, PartialEq, Parser)]
struct InvalidEnumDefault {
    #[arg(long, default_value = "invalid")]
    mode: Option<Mode>,
}

#[derive(Debug, PartialEq, Parser)]
struct BorrowedEnum<'a> {
    name: &'a str,
    #[arg(long)]
    mode: Mode,
}

#[test]
fn value_enums_parse_including_owned_and_subcommand_values() {
    let input = ["app", "fast", "--other=custom", "set", "safe-mode"];
    let expected = EnumArgs {
        mode: Mode::Fast,
        other: Some(Mode::CustomMode),
        fallback: Mode::SafeMode,
        command: Some(EnumCommand::Set { mode: Mode::SafeMode }),
    };
    assert_eq!(EnumArgs::try_parse_from(input).unwrap(), expected);
    assert_eq!(
        EnumArgs::try_parse_owned_from(input.into_iter().map(String::from)).unwrap(),
        expected
    );
    assert_eq!(<Mode as ValueEnum>::POSSIBLE_VALUES, ["fast", "safe-mode", "custom"]);
    assert_eq!(Mode::from_value("custom"), Ok(Mode::CustomMode));
    assert_eq!(Mode::from_value("custom-mode"), Err(ArgError::InvalidValue));
    assert_eq!(EnumArgs::try_parse_from(["app", "fast"]).unwrap().other, None);
    assert_eq!(EnumArgs::try_parse_from(["app", "fast", "--fallback", "custom"]).unwrap().fallback, Mode::CustomMode);
    assert_eq!(
        BorrowedEnum::try_parse_from(["app", "item", "--mode", "fast"]).unwrap(),
        BorrowedEnum { name: "item", mode: Mode::Fast }
    );
    assert_eq!(
        ExplicitEnum::try_parse_from(["app", "choice"]).unwrap(),
        ExplicitEnum { value: named_string::String::Choice }
    );
}

#[test]
fn value_enums_reject_unknown_values_and_invalid_defaults() {
    for args in [
        &["app", "FAST"][..],
        &["app", "custom-mode"][..],
        &["app", "fast", "--other", "unknown"][..],
        &["app", "fast", "set", "unknown"][..],
    ] {
        assert_eq!(EnumArgs::try_parse_from(args.iter().copied()), Err(ArgError::InvalidValue));
    }
    assert_eq!(EnumArgs::try_parse_from(["app"]), Err(ArgError::MissingArgument));
    assert_eq!(
        EnumArgs::try_parse_from(["app", "fast", "--other", "fast", "--other", "custom"]),
        Err(ArgError::DuplicateArgument)
    );
    assert_eq!(InvalidEnumDefault::try_parse_from(["app"]), Err(ArgError::InvalidValue));
    assert_eq!(
        InvalidEnumDefault::try_parse_from(["app", "--mode", "fast"]).unwrap().mode,
        Some(Mode::Fast)
    );
}

#[cfg(feature = "std")]
#[test]
fn value_enum_help_lists_possible_values() {
    let mut output = alloc::vec::Vec::new();
    EnumArgs::command().print_help_std(&mut output).unwrap();
    let help = core::str::from_utf8(&output).unwrap();
    assert!(help.contains("Select a mode.  [possible values: fast, safe-mode, custom]"));
    assert_eq!(help.matches("[possible values: fast, safe-mode, custom]").count(), 3);

    output.clear();
    EnumCommand::command_for("set").unwrap().print_help_std(&mut output).unwrap();
    assert!(core::str::from_utf8(&output).unwrap().contains("[possible values: fast, safe-mode, custom]"));
}

#[test]
fn numeric_values_defaults_and_subcommands() {
    let expected = Numeric {
        count: -42,
        ratio: Some(-1.5),
        limit: 255,
        offset: Some(-2),
        command: Some(NumericCommand::Set { value: -7 }),
    };
    let input = ["app", "-42", "--ratio", "-1.5", "set", "-7"];
    assert_eq!(Numeric::try_parse_from(input).unwrap(), expected);
    assert_eq!(
        Numeric::try_parse_owned_from(input.into_iter().map(String::from)).unwrap(),
        expected
    );
    assert_eq!(
        Numeric::try_parse_from(["app", "1", "--ratio=-2.5", "--limit", "3", "--offset", "4"]).unwrap(),
        Numeric { count: 1, ratio: Some(-2.5), limit: 3, offset: Some(4), command: None }
    );
    assert_eq!(
        NumericAndDigitOption::try_parse_from(["app", "-1", "-2"]).unwrap(),
        NumericAndDigitOption { flag: true, value: -2 }
    );
    assert_eq!(
        BorrowedNumeric::try_parse_from(["app", "item", "-12"]).unwrap(),
        BorrowedNumeric { name: "item", number: -12 }
    );
    assert_eq!(Numeric::try_parse_from(["app", "1", "--ratio", "-inf"]).unwrap().ratio, Some(f64::NEG_INFINITY));
    assert_eq!(Numeric::try_parse_from(["app", "1", "-r", "-.5"]).unwrap().ratio, Some(-0.5));
    assert_eq!(Numeric::try_parse_from(["app", "1"]).unwrap().ratio, None);
}

#[test]
fn numeric_conversion_reports_errors() {
    for args in [
        &["app", "not-a-number"][..],
        &["app", "2147483648"][..],
        &["app", "1", "--limit", "256"][..],
        &["app", "1", "--limit", "-1"][..],
        &["app", "1", "--ratio", "-1bad"][..],
        &["app", "1", "set", "invalid"][..],
    ] {
        assert_eq!(Numeric::try_parse_from(args.iter().copied()), Err(ArgError::InvalidValue));
    }
    assert_eq!(InvalidNumericDefault::try_parse_from(["app"]), Err(ArgError::InvalidValue));
    assert_eq!(InvalidNumericDefault::try_parse_from(["app", "--value", "5"]), Err(ArgError::InvalidValue));
    assert_eq!(
        InvalidNumericDefault::try_parse_from(["app", "--value", "5", "--optional", "1.5"]).unwrap(),
        InvalidNumericDefault { value: 5, optional: Some(1.5) }
    );
    assert_eq!(Numeric::try_parse_from(["app", "1", "--ratio", "--limit"]), Err(ArgError::MissingOptValue));
    assert_eq!(
        Numeric::try_parse_from(["app", "1", "--limit", "3", "--limit", "4"]),
        Err(ArgError::DuplicateArgument)
    );
}

#[test]
fn all_numeric_primitives_are_supported() {
    let args = [
        "app", "--u8-value", "1", "--u16-value", "2", "--u32-value", "3",
        "--u64-value", "4", "--u128-value", "5", "--usize-value", "6",
        "--i8-value", "-1", "--i16-value", "-2", "--i32-value", "-3",
        "--i64-value", "-4", "--i128-value", "-5", "--isize-value", "-6",
        "--f32-value", "-0.5", "--f64-value", "1.25",
    ];
    let parsed = AllNumericTypes::try_parse_from(args).unwrap();
    assert_eq!(parsed, AllNumericTypes {
        u8_value: 1, u16_value: 2, u32_value: 3, u64_value: 4, u128_value: 5,
        usize_value: 6, i8_value: -1, i16_value: -2, i32_value: -3,
        i64_value: -4, i128_value: -5, isize_value: -6, f32_value: -0.5, f64_value: 1.25,
    });
}

#[cfg(feature = "std")]
#[derive(Parser)]
#[command(name = "", version = "")]
struct EmptyCommandName {
    flag: bool,
}

#[cfg(feature = "std")]
#[test]
fn parser_help_uses_cargo_name_unless_explicitly_set() {
    let mut output = alloc::vec::Vec::new();
    UnicodeShort::command().print_help_std(&mut output).unwrap();
    let help = core::str::from_utf8(&output).unwrap();
    assert!(help.contains(alloc::format!("Usage: {} [OPTIONS]", env!("CARGO_PKG_NAME")).as_str()));

    output.clear();
    Cli::command().print_help_std(&mut output).unwrap();
    assert!(core::str::from_utf8(&output).unwrap().contains("Usage: cli [OPTIONS]"));

    output.clear();
    EmptyCommandName::command().print_help_std(&mut output).unwrap();
    assert!(!core::str::from_utf8(&output).unwrap().contains("Usage:"));
    assert!(!EmptyCommandName::try_parse_from(["app"]).unwrap().flag);
}

#[test]
fn derive_parses_unicode_short_option() {
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-\u{1f980}"]).unwrap(),
        UnicodeShort { flag: true }
    );
    assert_eq!(
        UnicodeShort::try_parse_from(["app", "-\u{1f980}x"]),
        Err(ArgError::UnknownOption)
    );
}

#[test]
fn borrowed_subcommand_reuses_input() {
    let input = String::from("target");
    let cli =
        Cli::try_parse_from(["app", "-v", "--output", input.as_str(), "add", "item"]).unwrap();
    assert_eq!(cli.output, Some("target"));
    assert_eq!(cli.output.unwrap().as_ptr(), input.as_ptr());
    assert_eq!(
        cli.command,
        Some(Command::Add {
            name: "item",
            mode: "normal"
        })
    );
}

#[test]
fn owned_iterator_and_subcommand() {
    let args = vec!["app", "--output=abc", "add", "item"]
        .into_iter()
        .map(String::from);
    assert_eq!(
        Owned::try_parse_owned_from(args).unwrap(),
        Owned {
            output: String::from("abc"),
            command: OwnedCommand::Add {
                name: String::from("item")
            }
        }
    );
}

#[test]
fn errors_and_optional_subcommand() {
    assert_eq!(
        Cli::try_parse_from(["app", "unknown"]),
        Err(ArgError::UnknownSubcommand)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "remove"]),
        Err(ArgError::MissingArgument)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "-v", "-v"]),
        Err(ArgError::DuplicateArgument)
    );
    assert_eq!(
        Owned::try_parse_owned_from(["app", "--output", "x"]),
        Err(ArgError::MissingArgument)
    );
    assert_eq!(Cli::try_parse_from(["app"]).unwrap().command, None);
    assert_eq!(
        Cli::try_parse_from(["app", "list"]).unwrap().command,
        Some(Command::List)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "--output"]),
        Err(ArgError::MissingOptValue)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "add", "x", "--unknown"]),
        Err(ArgError::UnknownOption)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "--"]),
        Err(ArgError::UnknownOption)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "-"]),
        Err(ArgError::UnknownOption)
    );
}

#[test]
fn nested_subcommands_and_owned_from_borrowed() {
    assert_eq!(
        Nested::try_parse_from(["app", "parent", "child", "value"]).unwrap(),
        Nested {
            command: Outer::Parent {
                command: Inner::Child { value: "value" }
            }
        },
    );
    assert_eq!(
        Owned::try_parse_from(["app", "--output", "abc", "add", "item"]).unwrap(),
        Owned {
            output: String::from("abc"),
            command: OwnedCommand::Add {
                name: String::from("item")
            }
        }
    );
    assert_eq!(
        Mixed::try_parse_from(["app", "borrowed", "owned"]).unwrap(),
        Mixed {
            borrowed: "borrowed",
            owned: String::from("owned")
        }
    );
    assert_eq!(
        OwnedNested::try_parse_owned_from(
            ["app", "parent", "add", "value"]
                .into_iter()
                .map(String::from)
        )
        .unwrap(),
        OwnedNested {
            command: OwnedOuter::Parent {
                command: OwnedCommand::Add {
                    name: String::from("value")
                }
            }
        }
    );
}

#[test]
fn generated_command_exposes_specs() {
    let mut found = false;
    Cli::command()
        .parse(["app", "--verbose"], |arg| {
            if matches!(arg, const_args::Arg::OptFlag("verbose")) {
                found = true;
            }
        })
        .unwrap();
    assert!(found);
    assert!(Command::command_for("missing").is_err());
    let mut found = false;
    Command::command_for("remove")
        .unwrap()
        .parse(["-f", "name"], |arg| {
            if matches!(arg, const_args::Arg::OptFlag("force")) {
                found = true;
            }
        })
        .unwrap();
    assert!(found);
}

#[cfg(feature = "std")]
#[test]
fn field_doc_comments_supply_help_text() {
    let mut output = alloc::vec::Vec::new();
    DocHelp::command().print_help_std(&mut output).unwrap();
    let output = core::str::from_utf8(&output).unwrap();

    assert!(output.contains("Enables detailed output."));
    assert!(output.contains("This additional detail is not included in help."));
    assert!(output.contains("Further details follow."));
    assert!(output.contains("Explicit help takes precedence."));
    assert!(!output.contains("Explicit long help."));
    assert!(!output.contains("Uses an existing path."));

    struct LongHelpPrinter(String);

    impl const_args::ArgPrinter for LongHelpPrinter {
        type Error = core::convert::Infallible;

        async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
            self.0.push_str(text);
            Ok(())
        }

        async fn arg_spec_option(
            &mut self,
            spec: &const_args::ArgSpec,
            _value_name_default: &str,
            _max_long_len: usize,
            _max_value_name_len: usize,
        ) -> Result<(), Self::Error> {
            self.0.push_str(spec.long_help);
            Ok(())
        }
    }

    let mut printer = LongHelpPrinter(String::new());
    DocHelp::command().emit_help_blocking(&mut printer).unwrap();
    assert!(printer.0.contains("Explicit long help."));
    assert!(printer.0.contains("Uses an existing path."));
}

#[test]
fn parse_each_preserves_iterator_and_early_break() {
    const SPECS: &[const_args::ArgSpec] = &[
        const_args::ArgSpec::opt_flag("help").break_parsing(),
        const_args::ArgSpec::positional("required"),
    ];
    const PARSER_SPEC: const_args::ArgParserSpec = const_args::ArgParserSpec::new(SPECS);
    let parser = const_args::ArgParser::new(&PARSER_SPEC, const_args::ArgConfig::new());
    let mut args = vec![
        String::from("app"),
        String::from("--help"),
        String::from("remaining"),
    ]
    .into_iter();
    parser.parse_each(&mut args, |_| {}).unwrap();
    assert_eq!(args.next().as_deref(), Some("remaining"));
}
