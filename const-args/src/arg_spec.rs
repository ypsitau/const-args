use crate::ArgPrinter;

//-----------------------------------------------------------------------------
// ArgOccurrence
//-----------------------------------------------------------------------------
#[derive(Debug)]
pub enum ArgOccurrence {
    One,
    OneOrMore,
    ZeroOrOne,
    ZeroOrMore,
}

//-----------------------------------------------------------------------------
// ArgAction
//-----------------------------------------------------------------------------
#[derive(PartialEq, Eq, Debug)]
pub enum ArgAction {
    SubCommand,
    Set,
    SetTrue,
    SetFalse,
    Count,
    Help,
    Version,
}

//-----------------------------------------------------------------------------
// ArgSpec
//-----------------------------------------------------------------------------
#[derive(Debug)]
pub struct ArgSpec {
    pub name: &'static str,
    pub arg_occurrence: ArgOccurrence,
    pub arg_action: ArgAction,
    pub long: &'static str,
    pub short: Option<char>,
    pub help: &'static str,
    pub long_help: &'static str,
    pub value_name: &'static str,
    pub value_names: &'static [&'static str],
    pub break_parsing: bool,
    pub allow_negative_values: bool,
    pub possible_values: &'static [&'static str],
    pub multiple_values: bool,
    pub min_values: usize,
    pub max_values: usize,
    pub value_delimiter: Option<char>,
}

impl ArgSpec {
    pub const fn opt_flag(name: &'static str) -> Self {
        Self {
            name,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            arg_action: ArgAction::SetTrue,
            long: name,
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            allow_negative_values: false,
            possible_values: &[],
            multiple_values: false,
            min_values: 1,
            max_values: 1,
            value_delimiter: None,
        }
    }

    pub const fn opt_value(name: &'static str) -> Self {
        Self {
            name,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            arg_action: ArgAction::Set,
            long: name,
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            allow_negative_values: false,
            possible_values: &[],
            multiple_values: false,
            min_values: 1,
            max_values: 1,
            value_delimiter: None,
        }
    }

    pub const fn positional(name: &'static str) -> Self {
        Self {
            name,
            arg_occurrence: ArgOccurrence::One,
            arg_action: ArgAction::Set,
            long: "",
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            allow_negative_values: false,
            possible_values: &[],
            multiple_values: false,
            min_values: 1,
            max_values: 1,
            value_delimiter: None,
        }
    }

    pub const fn sub_command() -> Self {
        Self {
            name: "",
            arg_occurrence: ArgOccurrence::One,
            arg_action: ArgAction::SubCommand,
            long: "",
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            allow_negative_values: false,
            possible_values: &[],
            multiple_values: false,
            min_values: 1,
            max_values: 1,
            value_delimiter: None,
        }
    }

    pub const fn one(mut self) -> Self {
        self.arg_occurrence = ArgOccurrence::One;
        self
    }

    pub const fn zero_or_one(mut self) -> Self {
        self.arg_occurrence = ArgOccurrence::ZeroOrOne;
        self
    }

    pub const fn optional(mut self) -> Self {
        self.arg_occurrence = ArgOccurrence::ZeroOrOne;
        self
    }

    pub const fn zero_or_more(mut self) -> Self {
        self.arg_occurrence = ArgOccurrence::ZeroOrMore;
        self
    }

    pub const fn one_or_more(mut self) -> Self {
        self.arg_occurrence = ArgOccurrence::OneOrMore;
        self
    }

    pub const fn arg_action(mut self, arg_action: ArgAction) -> Self {
        self.arg_action = arg_action;
        self
    }

    pub const fn help(mut self, help: &'static str) -> Self {
        self.help = help;
        self
    }

    pub const fn long_help(mut self, long_help: &'static str) -> Self {
        self.long_help = long_help;
        self
    }

    pub const fn break_parsing(mut self) -> Self {
        self.break_parsing = true;
        self
    }

    pub const fn long(mut self, long: &'static str) -> Self {
        self.long = long;
        self
    }

    pub const fn short(mut self, short: char) -> Self {
        self.short = Some(short);
        self
    }

    pub const fn value_name(mut self, value_name: &'static str) -> Self {
        self.value_name = value_name;
        self
    }

    /// Sets value placeholders and, unless `num_args` is set, the number of values.
    /// If `value_name` is also set, these placeholders take precedence in help.
    ///
    /// Panics if called more than once, on a flag or subcommand, or with an
    /// empty list or an empty name.
    pub const fn value_names(mut self, value_names: &'static [&'static str]) -> Self {
        assert!(!value_names.is_empty(), "value_names must not be empty");
        assert!(self.value_names.is_empty(), "value_names already set");
        assert!(
            !self.is_opt_flag() && !self.is_action_sub_command(),
            "value_names requires a value argument"
        );
        let mut i = 0;
        while i < value_names.len() {
            assert!(!value_names[i].is_empty(), "value names must not be empty");
            i += 1;
        }
        self.value_names = value_names;
        if !self.multiple_values && value_names.len() > 1 {
            self = self.num_args(value_names.len(), value_names.len());
        }
        self
    }

    fn value_names_width(&self) -> usize {
        self.value_names
            .iter()
            .map(|name| name.len())
            .sum::<usize>()
            + self.value_names.len().saturating_sub(1) * 3
    }

    pub(crate) fn positional_name_width(&self) -> usize {
        if !self.value_names.is_empty() {
            self.value_names_width() + 2
        } else if self.value_name.is_empty() {
            self.name.len()
        } else {
            self.value_name.len()
        }
    }

    pub(crate) fn option_value_name_width(&self) -> usize {
        if !self.value_names.is_empty() {
            self.value_names_width()
        } else {
            self.value_name.len()
        }
    }

    /// Accept negative-looking values for this positional argument or option.
    pub const fn allow_negative_values(mut self) -> Self {
        self.allow_negative_values = true;
        self
    }

    /// Sets the values displayed in help for this argument.
    pub const fn possible_values(mut self, values: &'static [&'static str]) -> Self {
        self.possible_values = values;
        self
    }

    /// Sets the minimum and maximum number of values accepted per occurrence.
    ///
    /// With `Parser` derive, an explicit `num_args` on a fixed-capacity `Vec`
    /// must not permit more values per occurrence than its capacity.
    #[cfg_attr(
        feature = "derive",
        doc = r#"
```compile_fail
use const_args::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, num_args = 3)]
    values: heapless::Vec<u8, 2>,
}
```

```compile_fail
use const_args::Parser;

const CAPACITY: usize = 2;

#[derive(Parser)]
struct Args {
    #[arg(long, num_args = 0..(CAPACITY + 2))]
    values: heapless::Vec<u8, CAPACITY>,
}
```

```compile_fail
use const_args::Subcommand;

#[derive(Subcommand)]
enum Command {
    Run {
        #[arg(long, num_args = 1..=3)]
        values: heapless::Vec<u8, 2>,
    },
}
```

```compile_fail
use const_args::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, num_args = 1..)]
    values: heapless::Vec<u8, 2>,
}
```

```compile_fail
use const_args::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, value_names = ["X", "Y", "Z"])]
    values: heapless::Vec<u8, 2>,
}
```
"#
    )]
    pub const fn num_args(mut self, min: usize, max: usize) -> Self {
        assert!(min <= max, "num_args minimum exceeds maximum");
        if self.is_positional() && !self.is_action_sub_command() {
            self.arg_occurrence = if self.is_optional() {
                ArgOccurrence::ZeroOrMore
            } else {
                ArgOccurrence::OneOrMore
            };
        }
        self.multiple_values = true;
        self.min_values = min;
        self.max_values = max;
        self
    }

    /// Sets the delimiter used to split each input value.
    pub const fn value_delimiter(mut self, delimiter: char) -> Self {
        self.value_delimiter = Some(delimiter);
        self
    }

    pub const fn is_opt_flag(&self) -> bool {
        self.is_option()
            && matches!(
                self.arg_action,
                ArgAction::SetTrue
                    | ArgAction::SetFalse
                    | ArgAction::Count
                    | ArgAction::Help
                    | ArgAction::Version
            )
    }

    pub const fn is_opt_value(&self) -> bool {
        self.is_option() && matches!(self.arg_action, ArgAction::Set)
    }

    pub const fn is_positional(&self) -> bool {
        !self.is_option()
    }

    pub const fn is_action_sub_command(&self) -> bool {
        matches!(self.arg_action, ArgAction::SubCommand)
    }

    pub const fn is_action_set_false(&self) -> bool {
        matches!(self.arg_action, ArgAction::SetFalse)
    }

    pub const fn is_action_count(&self) -> bool {
        matches!(self.arg_action, ArgAction::Count)
    }

    pub const fn is_action_help(&self) -> bool {
        matches!(self.arg_action, ArgAction::Help)
    }

    pub const fn is_action_version(&self) -> bool {
        matches!(self.arg_action, ArgAction::Version)
    }

    pub const fn is_option(&self) -> bool {
        !self.long.is_empty() || !self.short.is_none()
    }

    pub const fn is_required(&self) -> bool {
        matches!(
            self.arg_occurrence,
            ArgOccurrence::One | ArgOccurrence::OneOrMore
        )
    }

    pub const fn is_optional(&self) -> bool {
        matches!(
            self.arg_occurrence,
            ArgOccurrence::ZeroOrOne | ArgOccurrence::ZeroOrMore
        )
    }

    pub const fn is_multiple(&self) -> bool {
        matches!(
            self.arg_occurrence,
            ArgOccurrence::OneOrMore | ArgOccurrence::ZeroOrMore
        )
    }
}

//-----------------------------------------------------------------------------
// CommandSpec
//-----------------------------------------------------------------------------

pub struct CommandSpec {
    pub(crate) arg_specs: &'static [ArgSpec],
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    pub(crate) author: &'static str,
    pub(crate) about: &'static str,
    pub(crate) long_about: &'static str,
}

impl CommandSpec {
    pub const fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self {
            arg_specs,
            name: "",
            version: "",
            author: "",
            about: "",
            long_about: "",
        }
    }

    pub const fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub const fn version(mut self, version: &'static str) -> Self {
        self.version = version;
        self
    }

    pub const fn author(mut self, author: &'static str) -> Self {
        self.author = author;
        self
    }

    pub const fn about(mut self, about: &'static str) -> Self {
        self.about = about;
        self
    }

    pub const fn long_about(mut self, long_about: &'static str) -> Self {
        self.long_about = long_about;
        self
    }
}

impl CommandSpec {
    pub async fn print_help_async<Printer>(&self, printer: &mut Printer) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        let mut proceeded = false;
        printer.about(&self, &mut proceeded).await?;
        printer.usage(&self, &mut proceeded).await?;
        printer.arguments(&self, &mut proceeded).await?;
        printer.options(&self, &mut proceeded).await?;
        Ok(())
    }

    pub fn print_help_blocking<Printer>(&self, printer: &mut Printer) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        embassy_futures::block_on(self.print_help_async(printer))
    }
}
