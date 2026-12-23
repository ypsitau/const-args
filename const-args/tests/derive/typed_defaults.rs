use alloc::string::String;
use const_args::{ArgError, Parser, Subcommand, ValueEnum};
use core::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Default, PartialEq, ValueEnum)]
enum Mode {
    #[default]
    Fast,
    Safe,
}

#[derive(Debug, PartialEq, ValueEnum)]
enum OtherMode {
    Fast,
    Safe,
}

fn default_count() -> u32 {
    21 * 2
}

#[derive(Debug, PartialEq, Parser)]
struct TypedDefaults {
    #[arg(long, default_value_t = default_count())]
    count: u32,
    #[arg(long, default_value_t)]
    zero: i32,
    #[arg(long, default_value_t = Some(3))]
    optional: Option<u8>,
    #[arg(long, default_value_t)]
    absent: Option<u8>,
    #[arg(long, default_value_t = String::from("guest"))]
    name: String,
    #[arg(long, default_value_t = Mode::Safe)]
    mode: Mode,
    #[arg(long, default_value_t)]
    default_mode: Mode,
    #[arg(long, default_value_t = OtherMode::Safe)]
    other_mode: OtherMode,
    #[arg(long, default_value_t = true)]
    enabled: bool,
    #[arg(long, default_value_t)]
    verbose: bool,
}

#[test]
fn typed_defaults_and_explicit_values() {
    assert_eq!(
        TypedDefaults::try_parse_from(["app"]).unwrap(),
        TypedDefaults {
            count: 42, zero: 0, optional: Some(3), absent: None,
            name: String::from("guest"), mode: Mode::Safe, default_mode: Mode::Fast,
            other_mode: OtherMode::Safe, enabled: true, verbose: false,
        }
    );
    let args = ["app", "--count", "7", "--optional", "9", "--absent", "2",
        "--name", "alice", "--mode", "fast", "--default-mode", "safe",
        "--other-mode", "fast", "--enabled", "--verbose"];
    let expected = TypedDefaults {
        count: 7, zero: 0, optional: Some(9), absent: Some(2),
        name: String::from("alice"), mode: Mode::Fast, default_mode: Mode::Safe,
        other_mode: OtherMode::Fast, enabled: true, verbose: true,
    };
    assert_eq!(TypedDefaults::try_parse_from(args).unwrap(), expected);
    assert_eq!(TypedDefaults::try_parse_owned_from(args.into_iter().map(String::from)).unwrap(), expected);
    assert_eq!(
        TypedDefaults::try_parse_from(["app", "--enabled", "--enabled"]),
        Err(ArgError::DuplicateArgument("enabled"))
    );
    assert_eq!(
        TypedDefaults::try_parse_from(["app", "--count", "bad"]),
        Err(ArgError::InvalidValue("count", "invalid number"))
    );
}

#[derive(Debug, PartialEq, Parser)]
struct PositionalDefault {
    #[arg(default_value_t = 42)]
    value: u16,
}

#[test]
fn typed_default_makes_positional_optional() {
    assert_eq!(PositionalDefault::try_parse_from(["app"]).unwrap().value, 42);
    assert_eq!(PositionalDefault::try_parse_from(["app", "5"]).unwrap().value, 5);
    assert!(PositionalDefault::command().parse(["app"], |_| {}).is_ok());
}

#[derive(Debug, PartialEq, Parser)]
struct BorrowedDefault<'a> {
    #[arg(long, default_value_t = "fallback")]
    value: &'a str,
}

#[test]
fn typed_default_supports_borrowed_fields() {
    assert_eq!(BorrowedDefault::try_parse_from(["app"]).unwrap().value, "fallback");
    assert_eq!(BorrowedDefault::try_parse_from(["app", "--value", "input"]).unwrap().value, "input");
}

#[derive(Debug, PartialEq, Parser)]
struct Parent {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Set {
        #[arg(long, default_value_t = 12)]
        value: i32,
    },
}

#[test]
fn typed_default_works_in_subcommands() {
    assert_eq!(Parent::try_parse_from(["app", "set"]).unwrap().command, Command::Set { value: 12 });
    assert_eq!(
        Parent::try_parse_owned_from(["app", "set", "--value", "5"]).unwrap().command,
        Command::Set { value: 5 }
    );
}

static EVALUATIONS: AtomicUsize = AtomicUsize::new(0);

fn evaluated_default() -> u32 {
    EVALUATIONS.fetch_add(1, Ordering::SeqCst);
    9
}

#[derive(Debug, PartialEq, Parser)]
struct LazyDefault {
    #[arg(long, default_value_t = evaluated_default())]
    value: u32,
}

#[test]
fn typed_default_is_evaluated_only_when_needed() {
    EVALUATIONS.store(0, Ordering::SeqCst);
    let _ = LazyDefault::command();
    assert_eq!(LazyDefault::try_parse_from(["app", "--value", "5"]).unwrap().value, 5);
    assert_eq!(EVALUATIONS.load(Ordering::SeqCst), 0);
    assert_eq!(LazyDefault::try_parse_from(["app"]).unwrap().value, 9);
    assert_eq!(EVALUATIONS.load(Ordering::SeqCst), 1);
}
