#![cfg(feature = "derive")]
#![no_std]

extern crate alloc;

use alloc::{string::String, vec};
use const_args::{ArgError, Parser, Subcommand};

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

#[derive(Parser)]
#[command(name = "", version = "")]
struct EmptyCommandName {
    flag: bool,
}

#[test]
fn parser_help_uses_cargo_name_unless_explicitly_set() {
    let mut output = alloc::vec::Vec::new();
    UnicodeShort::command().print_help_std(&mut output).unwrap();
    let help = core::str::from_utf8(&output).unwrap();
    assert!(help.contains(alloc::format!("  {} [OPTIONS]", env!("CARGO_PKG_NAME")).as_str()));

    output.clear();
    Cli::command().print_help_std(&mut output).unwrap();
    assert!(core::str::from_utf8(&output).unwrap().contains("  cli [OPTIONS]"));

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

#[test]
fn field_doc_comments_supply_help_text() {
    let mut output = alloc::vec::Vec::new();
    DocHelp::command().print_help_std(&mut output).unwrap();
    let output = core::str::from_utf8(&output).unwrap();

    assert!(output.contains("Enables detailed output."));
    assert!(output.contains("This additional detail is not included in help."));
    assert!(output.contains("Further details follow."));
    assert!(output.contains("Explicit long help."));
    assert!(output.contains("Uses an existing path."));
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
