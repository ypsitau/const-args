use alloc::{string::String, vec::Vec};
use const_args::{ArgError, Parser, Subcommand};

#[derive(Debug, PartialEq, Parser)]
struct Cli {
    #[arg(short = 'a', long, default_value_t = true, conflicts_with = "beta")]
    alpha: bool,
    #[arg(short = 'b', long = "other", action = set_false)]
    beta: bool,
    #[arg(long, num_args = 0, conflicts_with = "count")]
    empty: Vec<String>,
    #[arg(short = 'c', long, action = count)]
    count: u8,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Run {
        #[arg(long, conflicts_with = "destination")]
        source: Option<String>,
        #[arg(long)]
        destination: Option<String>,
    },
}

#[derive(Debug, PartialEq, Parser)]
struct Borrowed<'a> {
    #[arg(long, conflicts_with = "type")]
    output: Option<&'a str>,
    #[arg(long)]
    r#type: bool,
}

#[test]
fn conflicts_depend_on_explicit_presence_in_either_order() {
    for args in [
        &["app", "--alpha", "--other"][..],
        &["app", "--other", "--alpha"][..],
        &["app", "-ab"][..],
        &["app", "-ba"][..],
    ] {
        let expected = Err(ArgError::ConflictingArguments("alpha", "beta"));
        assert_eq!(Cli::try_parse_from(args.iter().copied()), expected);
        assert_eq!(Cli::try_parse_owned_from(args.iter().copied()), expected);
    }

    let result = Cli::try_parse_from(["app", "--other"]).unwrap();
    assert!(result.alpha);
    assert!(!result.beta);
    assert!(Cli::try_parse_owned_from(["app", "--alpha"]).is_ok());
}

#[test]
fn zero_value_options_and_counts_conflict() {
    for args in [&["app", "--empty", "-c"][..], &["app", "-c", "--empty"][..]] {
        let expected = Err(ArgError::ConflictingArguments("empty", "count"));
        assert_eq!(Cli::try_parse_from(args.iter().copied()), expected);
        assert_eq!(Cli::try_parse_owned_from(args.iter().copied()), expected);
    }
    assert!(Cli::try_parse_from(["app", "--empty"]).is_ok());
}

#[test]
fn subcommand_options_use_their_own_conflicts() {
    for args in [
        &["app", "run", "--source", "a", "--destination", "b"][..],
        &["app", "run", "--destination", "b", "--source", "a"][..],
    ] {
        let expected = Err(ArgError::ConflictingArguments("source", "destination"));
        assert_eq!(Cli::try_parse_from(args.iter().copied()), expected);
        assert_eq!(Cli::try_parse_owned_from(args.iter().copied()), expected);
    }
    assert!(Cli::try_parse_from(["app", "--alpha", "run", "--destination", "b"]).is_ok());
}

#[test]
fn borrowed_values_and_raw_field_names_are_supported() {
    let input = String::from("output.txt");
    let result = Borrowed::try_parse_from(["app", "--output", input.as_str()]).unwrap();
    assert_eq!(result.output, Some(input.as_str()));
    assert_eq!(
        Borrowed::try_parse_from(["app", "--type", "--output", input.as_str()]),
        Err(ArgError::ConflictingArguments("output", "r#type"))
    );
}
