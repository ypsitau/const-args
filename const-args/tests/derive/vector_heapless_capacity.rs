use alloc::{string::String, vec::Vec};
use const_args::{ArgError, Parser, Subcommand};
//use heapless::{String as HString, Vec as HVec};
use heapless as hl;

#[derive(Debug, PartialEq, Parser)]
struct Fixed {
    #[arg(long, value_delimiter = ',')]
    values: heapless::Vec<u8, 3>,
}

#[test]
fn heapless_capacity_and_owned_iterator() {
    assert!(Fixed::try_parse_from(["app", "--values"]).unwrap().values.is_empty());
    assert_eq!(Fixed::try_parse_from(["app", "--values", "1,2"]).unwrap().values.as_slice(), &[1, 2]);
    assert_eq!(
        Fixed::try_parse_owned_from(["app", "--values", "1", "--values", "2,3"].into_iter().map(String::from))
            .unwrap().values.as_slice(),
        &[1, 2, 3]
    );
    assert_eq!(Fixed::try_parse_from(["app", "--values", "1,2,3,4"]), Err(ArgError::InvalidValueCount("values")));
    assert_eq!(
        Fixed::try_parse_from(["app", "--values", "1,2", "--values", "3,4"]),
        Err(ArgError::CapacityExceeded("values"))
    );
}

const CAPACITY: usize = 2;

#[derive(Debug, PartialEq, Parser)]
struct FixedBounds {
    #[arg(long, num_args = CAPACITY)]
    exact: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0..=CAPACITY)]
    inclusive: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0..(CAPACITY + 1))]
    exclusive: heapless::Vec<u8, CAPACITY>,
    #[arg(long, num_args = 0)]
    zero: heapless::Vec<u8, 0>,
}

#[test]
fn explicit_counts_accept_capacity_boundary() {
    let args = FixedBounds::try_parse_from([
        "app", "--exact", "1", "2", "--inclusive", "3", "4", "--exclusive", "5", "6", "--zero",
    ]).unwrap();
    assert_eq!(args.exact.as_slice(), &[1, 2]);
    assert_eq!(args.inclusive.as_slice(), &[3, 4]);
    assert_eq!(args.exclusive.as_slice(), &[5, 6]);
    assert!(args.zero.is_empty());
}

#[derive(Debug, PartialEq, Parser)]
struct FixedStrings {
    #[arg(long)]
    //value: heapless::String<4>,
    value: hl::String<4>,
    #[arg(long, default_value = "ok")]
    defaulted: Option<heapless::String<2>>,
    #[arg(long, value_delimiter = ',')]
    values: heapless::Vec<heapless::String<4>, 2>,
    #[command(subcommand)]
    command: Option<FixedStringCommand>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum FixedStringCommand {
    Run { name: heapless::String<4> },
}

#[test]
fn fixed_strings_parse_with_owned_and_borrowed_inputs() {
    for owned in [false, true] {
        let input = ["app", "--value", "éé", "--values", "ab,cd", "run", "name"];
        let result = if owned {
            FixedStrings::try_parse_owned_from(input.into_iter().map(String::from))
        } else {
            FixedStrings::try_parse_from(input)
        }.unwrap();
        assert_eq!(result.value.as_str(), "éé");
        assert_eq!(result.defaulted.as_ref().unwrap().as_str(), "ok");
        assert_eq!(result.values[0].as_str(), "ab");
        assert_eq!(result.values[1].as_str(), "cd");
        assert!(matches!(result.command, Some(FixedStringCommand::Run { name }) if name.as_str() == "name"));
    }
}

#[test]
fn fixed_strings_report_capacity_overflow() {
    for (input, name) in [
        (&["app", "--value", "ééx"][..], "value"),
        (&["app", "--value", "ok", "--defaulted", "bad"][..], "defaulted"),
        (&["app", "--value", "ok", "--values", "large"][..], "values"),
        (&["app", "--value", "ok", "run", "large"][..], "name"),
    ] {
        assert_eq!(FixedStrings::try_parse_from(input.iter().copied()), Err(ArgError::CapacityExceeded(name)));
    }
}

#[derive(Debug, PartialEq, Parser)]
struct FixedStringDefault {
    #[arg(long, default_value = "too long")]
    value: heapless::String<3>,
}

#[test]
fn fixed_string_default_reports_capacity_overflow_only_when_used() {
    assert_eq!(FixedStringDefault::try_parse_from(["app"]), Err(ArgError::CapacityExceeded("value")));
    assert_eq!(FixedStringDefault::try_parse_from(["app", "--value", "ok"]).unwrap().value.as_str(), "ok");
}

#[derive(Debug, PartialEq, Parser)]
struct StringVector {
    #[arg(long, value_delimiter = ',')]
    values: Vec<heapless::String<2>>,
    #[arg(long)]
    empty: Option<heapless::String<0>>,
}

#[test]
fn fixed_strings_work_in_alloc_vectors_and_at_zero_capacity() {
    let result = StringVector::try_parse_owned_from(["app", "--values=a,é", "--empty="]).unwrap();
    assert_eq!(result.values.iter().map(|value| value.as_str()).collect::<Vec<_>>(), ["a", "é"]);
    assert_eq!(result.empty.unwrap().as_str(), "");
    assert_eq!(
        StringVector::try_parse_owned_from(["app", "--values=a,éx"]),
        Err(ArgError::CapacityExceeded("values"))
    );
    assert_eq!(
        StringVector::try_parse_from(["app", "--empty=x"]),
        Err(ArgError::CapacityExceeded("empty"))
    );
}
