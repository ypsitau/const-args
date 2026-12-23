use alloc::string::String;
use const_args::{ArgError, Parser, Subcommand, ValueEnum};

#[derive(Debug, PartialEq, ValueEnum)]
pub(super) enum Mode {
    Fast,
    SafeMode,
    #[value(name = "custom")]
    CustomMode,
}

type ModeAlias = Mode;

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
    assert_eq!(Mode::from_value("custom-mode"), Err(ArgError::InvalidValue("", "unknown value")));
    assert_eq!(EnumArgs::try_parse_from(["app", "fast"]).unwrap().other, None);
    assert_eq!(EnumArgs::try_parse_from(["app", "fast", "--fallback", "custom"]).unwrap().fallback, Mode::CustomMode);
}

#[test]
fn value_enums_reject_unknown_values() {
    for (args, name) in [
        (&["app", "FAST"][..], "mode"),
        (&["app", "custom-mode"][..], "mode"),
        (&["app", "fast", "--other", "unknown"][..], "other"),
        (&["app", "fast", "set", "unknown"][..], "mode"),
    ] {
        assert_eq!(EnumArgs::try_parse_from(args.iter().copied()), Err(ArgError::InvalidValue(name, "unknown value")));
    }
    assert_eq!(EnumArgs::try_parse_from(["app"]), Err(ArgError::MissingArgument));
    assert_eq!(
        EnumArgs::try_parse_from(["app", "fast", "--other", "fast", "--other", "custom"]),
        Err(ArgError::DuplicateArgument("other"))
    );
}

#[derive(Debug, PartialEq)]
struct CheckedMode;

impl ValueEnum for CheckedMode {
    const POSSIBLE_VALUES: &'static [&'static str] = &["allowed"];

    fn from_value(_: &str) -> Result<Self, ArgError> {
        Err(ArgError::InvalidValue("", "specific reason"))
    }
}

#[derive(Debug, PartialEq, Parser)]
struct CheckedModes {
    #[arg(long, default_value = "bad")]
    mode: CheckedMode,
    #[arg(long)]
    modes: alloc::vec::Vec<CheckedMode>,
}

#[test]
fn value_enum_reasons_include_field_names() {
    assert_eq!(
        CheckedModes::try_parse_from(["app"]),
        Err(ArgError::InvalidValue("mode", "specific reason"))
    );
    assert_eq!(
        CheckedModes::try_parse_from(["app", "--modes", "bad"]),
        Err(ArgError::InvalidValue("modes", "specific reason"))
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
