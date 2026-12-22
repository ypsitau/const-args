use alloc::string::String;
use const_args::{Parser, Subcommand};
use super::owned::OwnedCommand;

#[derive(Debug, PartialEq, Parser)]
struct OwnedNested {
    #[command(subcommand)]
    command: OwnedOuter,
}

#[derive(Debug, PartialEq, Subcommand)]
enum OwnedOuter {
    Parent {
        #[command(subcommand)]
        command: OwnedCommand,
    },
}

#[test]
fn owned_nested_subcommands() {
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
