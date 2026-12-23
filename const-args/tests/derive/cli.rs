use alloc::string::String;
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
        Err(ArgError::DuplicateArgument("verbose"))
    );
    assert_eq!(Cli::try_parse_from(["app"]).unwrap().command, None);
    assert_eq!(
        Cli::try_parse_from(["app", "list"]).unwrap().command,
        Some(Command::List)
    );
    assert_eq!(
        Cli::try_parse_from(["app", "--output"]),
        Err(ArgError::MissingOptValue("output"))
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
fn help_uses_explicit_name() {
    let mut output = alloc::vec::Vec::new();
    Cli::command().print_help_std(&mut output).unwrap();
    assert!(core::str::from_utf8(&output).unwrap().contains("Usage: cli [OPTIONS]"));
}
