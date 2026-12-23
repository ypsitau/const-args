use alloc::{string::String, vec, vec::Vec};
use const_args::{ArgError, Parser, Subcommand};

#[derive(Debug, PartialEq, Parser)]
#[command(name = "named")]
struct Named {
    #[arg(long, value_names = ["X", "Y"], value_delimiter = ',', help = "Coordinates")]
    coordinates: heapless::Vec<u8, 2>,
    #[arg(long, value_names = ["ITEM"], num_args = 1..=3, help = "Items")]
    items: Vec<u8>,
    #[arg(long, value_names = ["NAME"], help = "Label")]
    label: Option<String>,
    #[arg(value_names = ["SOURCE", "TARGET"], help = "Paths")]
    paths: Vec<String>,
}

#[test]
fn names_infer_counts_unless_num_args_is_explicit() {
    let args = Named::try_parse_from([
        "app", "--coordinates", "1,2", "--items", "3", "4", "5",
        "--label", "test", "source", "target",
    ]).unwrap();
    assert_eq!(args.coordinates.as_slice(), &[1, 2]);
    assert_eq!(args.items, vec![3, 4, 5]);
    assert_eq!(args.label.as_deref(), Some("test"));
    assert_eq!(args.paths, vec!["source", "target"]);
    assert!(Named::try_parse_from(["app", "source", "target"]).unwrap().coordinates.is_empty());
    assert_eq!(
        Named::try_parse_from(["app", "--coordinates", "1", "--label", "test", "source", "target"]),
        Err(ArgError::InvalidValueCount("coordinates"))
    );
    assert_eq!(
        Named::try_parse_from(["app", "source"]),
        Err(ArgError::InvalidValueCount("paths"))
    );
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Run {
        #[arg(long, value_names = ["FIRST", "SECOND"])]
        values: Vec<u8>,
    },
}

#[derive(Debug, PartialEq, Parser)]
struct Parent {
    #[command(subcommand)]
    command: Command,
}

#[test]
fn subcommand_value_names_infer_count() {
    assert_eq!(
        Parent::try_parse_from(["app", "run", "--values", "1", "2"]).unwrap(),
        Parent { command: Command::Run { values: vec![1, 2] } }
    );
    assert_eq!(
        Parent::try_parse_from(["app", "run", "--values", "1"]),
        Err(ArgError::InvalidValueCount("values"))
    );
}

#[cfg(feature = "std")]
#[test]
fn help_displays_value_names_and_preserves_alignment() {
    let mut output = Vec::new();
    Named::command().print_help_std(&mut output).unwrap();
    let help = core::str::from_utf8(&output).unwrap();
    assert!(help.contains("Usage: named [OPTIONS] <SOURCE> <TARGET>\n"), "{help}");
    assert!(help.contains("  <SOURCE> <TARGET>  Paths\n"), "{help}");
    assert!(help.contains("--coordinates <X> <Y>  Coordinates\n"), "{help}");
    assert!(help.contains("--items <ITEM>         Items\n"), "{help}");
    assert!(help.contains("--label <NAME>         Label\n"), "{help}");
}
