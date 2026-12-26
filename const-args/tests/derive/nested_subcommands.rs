use const_args::{Parser, Subcommand};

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
    Child {
        #[arg(long, action = help)]
        help: bool,
        value: &'a str,
    },
}

#[test]
fn nested_subcommands() {
    assert_eq!(
        Nested::try_parse_from(["app", "parent", "child", "value"]).unwrap(),
        Nested {
            command: Outer::Parent {
                command: Inner::Child {
                    help: false,
                    value: "value"
                }
            }
        },
    );
}

#[test]
fn nested_subcommand_help_is_handled_by_parser() {
    let nested = Nested::try_parse_from(["app", "parent", "child", "--help", "value"]).unwrap();
    let mut buffer = [0; 256];
    let mut writer = &mut buffer[..];
    assert!(nested.handle_help_blocking(&mut writer).unwrap());

    let written = 256 - writer.len();
    let output = core::str::from_utf8(&buffer[..written]).unwrap();
    assert!(output.contains("--help"));
    assert!(output.contains("VALUE"));
}
