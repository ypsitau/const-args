use alloc::{string::String, vec, vec::Vec};
use const_args::{ArgError, Parser, Subcommand};

#[derive(Debug, PartialEq)]
struct Port(u16);

fn parse_port(value: &str) -> Result<Port, &'static str> {
    let port = value.parse::<u16>().map_err(|_| "invalid port")?;
    if port == 0 { Err("port must be nonzero") } else { Ok(Port(port)) }
}

#[derive(Debug, PartialEq, Parser)]
struct CustomValues {
    #[arg(long, value_parser = parse_port, default_value = "80")]
    port: Port,
    #[arg(long, value_parser = parse_port)]
    optional: Option<Port>,
    #[arg(long, value_parser = parse_port, value_delimiter = ',')]
    ports: Vec<Port>,
    #[arg(long, value_parser = |value: &str| value.parse::<u8>().map_err(|_| "invalid number"))]
    number: Option<u8>,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Run {
        #[arg(value_parser = parse_port)]
        port: Port,
    },
}

#[test]
fn custom_parser_supports_defaults_vectors_and_subcommands() {
    let input = ["app", "--optional", "81", "--ports", "82,83", "--number", "7", "run", "84"];
    let expected = CustomValues {
        port: Port(80),
        optional: Some(Port(81)),
        ports: vec![Port(82), Port(83)],
        number: Some(7),
        command: Some(Command::Run { port: Port(84) }),
    };
    assert_eq!(CustomValues::try_parse_from(input).unwrap(), expected);
    assert_eq!(
        CustomValues::try_parse_owned_from(input.into_iter().map(String::from)).unwrap(),
        expected
    );
    assert_eq!(CustomValues::try_parse_from(["app", "--port", "90"]).unwrap().port, Port(90));
}

#[test]
fn custom_parser_failures_are_reported() {
    for (input, name, reason) in [
        (&["app", "--port", "0"][..], "port", "port must be nonzero"),
        (&["app", "--optional", "bad"][..], "optional", "invalid port"),
        (&["app", "--ports", "82,0"][..], "ports", "port must be nonzero"),
        (&["app", "--number", "256"][..], "number", "invalid number"),
        (&["app", "run", "0"][..], "port", "port must be nonzero"),
    ] {
        assert_eq!(CustomValues::try_parse_from(input.iter().copied()), Err(ArgError::InvalidValue(name, reason)));
    }
}

#[derive(Debug, PartialEq, Parser)]
struct InvalidDefault {
    #[arg(long, value_parser = parse_port, default_value = "0")]
    port: Port,
}

#[test]
fn custom_parser_validates_string_defaults_only_when_used() {
    assert_eq!(InvalidDefault::try_parse_from(["app"]), Err(ArgError::InvalidValue("port", "port must be nonzero")));
    assert_eq!(InvalidDefault::try_parse_from(["app", "--port", "80"]).unwrap().port, Port(80));
}

#[derive(Debug, PartialEq, Parser)]
struct CustomOptions {
    #[arg(long, value_parser = parse_port, default_value_t = Port(42))]
    port: Port,
    #[arg(long, value_parser = |value: &str| value.parse::<bool>().map_err(|_| "invalid boolean"))]
    enabled: Option<bool>,
    #[arg(long, value_parser = parse_port)]
    ports: heapless::Vec<Port, 2>,
}

#[test]
fn custom_parser_supports_typed_defaults_and_heapless_vectors() {
    let result = CustomOptions::try_parse_from([
        "app", "--enabled", "false", "--ports", "80", "--ports", "81",
    ]).unwrap();
    assert_eq!(result.port, Port(42));
    assert_eq!(result.enabled, Some(false));
    assert_eq!(result.ports.as_slice(), &[Port(80), Port(81)]);
    assert_eq!(
        CustomOptions::try_parse_from(["app", "--ports", "80", "--ports", "81", "--ports", "82"]),
        Err(ArgError::CapacityExceeded("ports"))
    );
}

fn first_part(value: &str) -> Result<&str, &'static str> {
    value.split_once(':').map(|(first, _)| first).ok_or("missing separator")
}

#[derive(Debug, PartialEq, Parser)]
struct Borrowed<'a> {
    #[arg(value_parser = first_part)]
    name: &'a str,
}

#[test]
fn custom_parser_can_return_borrowed_values() {
    let input = String::from("name:rest");
    let result = Borrowed::try_parse_from(["app", input.as_str()]).unwrap();
    assert_eq!(result.name, "name");
    assert_eq!(result.name.as_ptr(), input.as_ptr());
}
