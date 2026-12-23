use alloc::{vec, vec::Vec};
use const_args::{ArgError, Parser, Subcommand};

#[derive(Debug, PartialEq, Parser)]
struct Exact {
    #[arg(long, num_args = 2, value_delimiter = ',')]
    values: heapless::Vec<u8, 4>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Run {
        #[arg(long, num_args = 1..=2)]
        flags: Vec<bool>,
    },
}

#[test]
fn exact_counts_and_subcommands() {
    assert_eq!(
        Exact::try_parse_from(["app", "--values", "1,2", "run", "--flags", "true", "false"]).unwrap(),
        Exact {
            values: heapless::Vec::from_slice(&[1, 2]).unwrap(),
            command: Some(Command::Run { flags: vec![true, false] }),
        }
    );
    assert_eq!(Exact::try_parse_from(["app", "--values", "1"]), Err(ArgError::InvalidValueCount("values")));
    assert_eq!(Exact::try_parse_from(["app", "--values"]), Err(ArgError::MissingOptValue("values")));
}
