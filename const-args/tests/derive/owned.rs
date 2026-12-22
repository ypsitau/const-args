use alloc::{string::String, vec};
use const_args::{ArgError, Parser, Subcommand};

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
pub(super) enum OwnedCommand {
    Add { name: String },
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
fn owned_missing_subcommand() {
    assert_eq!(
        Owned::try_parse_owned_from(["app", "--output", "x"]),
        Err(ArgError::MissingArgument)
    );
}

#[test]
fn owned_from_borrowed() {
    assert_eq!(
        Owned::try_parse_from(["app", "--output", "abc", "add", "item"]).unwrap(),
        Owned {
            output: String::from("abc"),
            command: OwnedCommand::Add {
                name: String::from("item")
            }
        }
    );
}
