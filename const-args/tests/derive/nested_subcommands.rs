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
    Child { value: &'a str },
}

#[test]
fn nested_subcommands() {
    assert_eq!(
        Nested::try_parse_from(["app", "parent", "child", "value"]).unwrap(),
        Nested {
            command: Outer::Parent {
                command: Inner::Child { value: "value" }
            }
        },
    );
}
