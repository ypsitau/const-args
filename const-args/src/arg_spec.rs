use core::future::Future;

//-----------------------------------------------------------------------------
// ArgType
//-----------------------------------------------------------------------------
#[derive(PartialEq, Eq, Debug)]
pub enum ArgType {
    OptFlag,
    OptValue,
    Positional,
}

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
    Default,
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
    pub arg_type: ArgType,
    pub arg_occurrence: ArgOccurrence,
    pub arg_action: ArgAction,
    pub long: &'static str,
    pub short: Option<char>,
    pub help: &'static str,
    pub long_help: &'static str,
    pub value_name: &'static str,
    pub value_names: &'static [&'static str],
    pub break_parsing: bool,
    pub as_sub_command: bool,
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
            arg_type: ArgType::OptFlag,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            arg_action: ArgAction::Default,
            long: name,
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            as_sub_command: false,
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
            arg_type: ArgType::OptValue,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            arg_action: ArgAction::Default,
            long: name,
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            as_sub_command: false,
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
            arg_type: ArgType::Positional,
            arg_occurrence: ArgOccurrence::One,
            arg_action: ArgAction::Default,
            long: "",
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            as_sub_command: false,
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
            arg_type: ArgType::Positional,
            arg_occurrence: ArgOccurrence::One,
            arg_action: ArgAction::Default,
            long: "",
            short: None,
            help: "",
            long_help: "",
            value_name: "",
            value_names: &[],
            break_parsing: false,
            as_sub_command: true,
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
        assert!(!self.is_opt_flag() && !self.is_sub_command(), "value_names requires a value argument");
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
        self.value_names.iter().map(|name| name.len()).sum::<usize>()
            + self.value_names.len().saturating_sub(1) * 3
    }

    fn positional_name_width(&self) -> usize {
        if !self.value_names.is_empty() {
            self.value_names_width() + 2
        } else if self.value_name.is_empty() {
            self.name.len()
        } else {
            self.value_name.len()
        }
    }

    fn option_value_name_width(&self) -> usize {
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
    #[cfg_attr(feature = "derive", doc = r#"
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
"#)]
    pub const fn num_args(mut self, min: usize, max: usize) -> Self {
        assert!(min <= max, "num_args minimum exceeds maximum");
        if matches!(self.arg_type, ArgType::Positional) {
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

    pub const fn is_opt_flag(&self) -> bool { matches!(self.arg_type, ArgType::OptFlag) }

    pub const fn is_opt_value(&self) -> bool { matches!(self.arg_type, ArgType::OptValue) }

    pub const fn is_positional(&self) -> bool { matches!(self.arg_type, ArgType::Positional) }

    pub const fn is_sub_command(&self) -> bool { self.as_sub_command }

    pub const fn is_required(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::One | ArgOccurrence::OneOrMore)
    }

    pub const fn is_option(&self) -> bool {
        matches!(self.arg_type, ArgType::OptFlag | ArgType::OptValue)
    }

    pub const fn is_optional(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::ZeroOrOne | ArgOccurrence::ZeroOrMore)
    }

    pub const fn is_multiple(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::OneOrMore | ArgOccurrence::ZeroOrMore)
    }
}

//-----------------------------------------------------------------------------
// ArgParserSpec
//-----------------------------------------------------------------------------

pub struct ArgParserSpec {
    pub(crate) arg_specs: &'static [ArgSpec],
    name: &'static str,
    version: &'static str,
    author: &'static str,
    about: &'static str,
    long_about: &'static str,
}

impl ArgParserSpec {
    pub const fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self { arg_specs, name: "", version: "", author: "", about: "", long_about: "" }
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

impl ArgParserSpec {
    pub async fn print_help<Printer>(&self, printer: &mut Printer) -> Result<(), Printer::Error>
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
        embassy_futures::block_on(self.print_help(printer))
    }
}

//-----------------------------------------------------------------------------
// ArgPrinter
//-----------------------------------------------------------------------------
pub trait ArgPrinter {
    type Error;

    fn about(&mut self, arg_parser_spec: &ArgParserSpec, proceeded: &mut bool) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if !arg_parser_spec.long_about.is_empty() {
                if *proceeded { self.newline().await?; }
                self.text(arg_parser_spec.long_about).await?;
                if !arg_parser_spec.long_about.ends_with('\n') {
                    self.newline().await?;
                }
                *proceeded = true;
            } else if !arg_parser_spec.about.is_empty() {
                if *proceeded { self.newline().await?; }
                self.text(arg_parser_spec.about).await?;
                if !arg_parser_spec.about.ends_with('\n') {
                    self.newline().await?;
                }
                *proceeded = true;
            }
            Ok(())
        }
    }

    fn usage(&mut self, arg_parser_spec: &ArgParserSpec, proceeded: &mut bool) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if arg_parser_spec.name.is_empty() { return Ok(()); }
            if *proceeded { self.newline().await?; }
            self.text("Usage: ").await?;
            self.command_name(arg_parser_spec.name).await?;
            let has_options = arg_parser_spec.arg_specs.iter().any(|arg_spec| arg_spec.is_option());
            if has_options {
                self.text(" [OPTIONS]").await?;
            }
            for arg_spec in arg_parser_spec.arg_specs.iter().filter(|arg_spec| arg_spec.is_positional()) {
                self.text(" ").await?;
                if arg_spec.value_names.is_empty() {
                    self.text(if arg_spec.value_name.is_empty() { arg_spec.name } else { arg_spec.value_name }).await?;
                } else {
                    self.arg_spec_value_names(arg_spec).await?;
                }
            }
            self.newline().await?;
            *proceeded = true;
            Ok(())
        }
    }

    fn arguments(&mut self, arg_parser_spec: &ArgParserSpec, proceeded: &mut bool) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            let has_positionals = arg_parser_spec.arg_specs.iter().any(|arg_spec| arg_spec.is_positional());
            if !has_positionals { return Ok(()); }
            if *proceeded { self.newline().await?; }
            self.heading("Arguments").await?;
            let max_name_len = arg_parser_spec.arg_specs.iter().filter(|arg_spec| arg_spec.is_positional()).map(|arg_spec| arg_spec.positional_name_width()).max().unwrap_or(0);
            for arg_spec in arg_parser_spec.arg_specs.iter().filter(|arg_spec| arg_spec.is_positional()) {
                self.begin_entry().await?;
                self.arg_spec_positional(arg_spec, max_name_len).await?;
                self.end_entry().await?;
            }
            *proceeded = true;
            Ok(())
        }
    }

    fn options(&mut self, arg_parser_spec: &ArgParserSpec, proceeded: &mut bool) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            let has_options = arg_parser_spec.arg_specs.iter().any(|arg_spec| arg_spec.is_option());
            if !has_options { return Ok(()); }
            if *proceeded { self.newline().await?; }
            self.heading("Options").await?;
            let max_long_len = arg_parser_spec.arg_specs.iter().map(|arg_spec| { arg_spec.long.len() }).max().unwrap_or(0);
            let max_value_name_len = arg_parser_spec.arg_specs.iter().filter(|arg_spec| arg_spec.is_opt_value()).map(|arg_spec|
                arg_spec.option_value_name_width()).max().unwrap_or(0);
            for arg_spec in arg_parser_spec.arg_specs.iter().filter(|arg_spec| arg_spec.is_option()) {
                self.begin_entry().await?;
                self.arg_spec_option(arg_spec, max_long_len, max_value_name_len).await?;
                self.end_entry().await?;
            }
            *proceeded = true;
            Ok(())
        }
    }

    fn text(&mut self, text: &str) -> impl Future<Output = Result<(), Self::Error>>;

    fn newline(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text("\n").await }
    }

    fn heading(&mut self, title: &str) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            self.text(title).await?;
            self.text(":").await?;
            self.newline().await
        }
    }

    fn command_name(&mut self, name: &str) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text(name).await }
    }

    fn begin_entry(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text("  ").await }
    }

    fn arg_spec_positional(&mut self, arg_spec: &ArgSpec, max_name_len: usize) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if arg_spec.value_names.is_empty() {
                self.text(if arg_spec.value_name.is_empty() { arg_spec.name } else { arg_spec.value_name }).await?;
            } else {
                self.arg_spec_value_names(arg_spec).await?;
            }
            self.padding(max_name_len - arg_spec.positional_name_width() + 2).await?;
            if !arg_spec.help.is_empty() {
                self.text(arg_spec.help).await?;
            }
            if !arg_spec.possible_values.is_empty() {
                if !arg_spec.help.is_empty() { self.text("  ").await?; }
                self.arg_spec_possible_values(arg_spec).await?;
            }
            Ok(())
        }
    }

    fn arg_spec_option(&mut self, arg_spec: &ArgSpec, max_long_len: usize, max_value_name_len: usize) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if let Some(short) = arg_spec.short {
                self.text("-").await?;
                let mut buf = [0; 4];
                self.text(short.encode_utf8(&mut buf)).await?;
            } else {
                self.text("   ").await?;
            }
            let padding_len = if arg_spec.long.is_empty() {
                3 + max_long_len
            } else {
                if arg_spec.short.is_none() {
                    self.text("  --").await?;
                } else {
                    self.text(", --").await?;
                }
                self.text(arg_spec.long).await?;
                max_long_len - arg_spec.long.len()
            };
            let padding_len = padding_len + if arg_spec.is_opt_value() {
                self.text(" ").await?;
                if arg_spec.value_names.is_empty() {
                    self.text("<").await?;
                    self.text(arg_spec.value_name).await?;
                    self.text(">").await?;
                } else {
                    self.arg_spec_value_names(arg_spec).await?;
                }
                max_value_name_len - arg_spec.option_value_name_width()
            } else {
                2 + max_value_name_len + 1
            };
            if !arg_spec.help.is_empty() || !arg_spec.possible_values.is_empty() {
                self.padding(padding_len + 2).await?;
                self.text(arg_spec.help).await?;
            }
            if !arg_spec.possible_values.is_empty() {
                if !arg_spec.help.is_empty() { self.text("  ").await?; }
                self.arg_spec_possible_values(arg_spec).await?;
            }
            Ok(())
        }
    }

    fn arg_spec_value_names(&mut self, arg_spec: &ArgSpec) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            for (index, name) in arg_spec.value_names.iter().enumerate() {
                if index > 0 { self.text(" ").await?; }
                self.text("<").await?;
                self.text(name).await?;
                self.text(">").await?;
            }
            Ok(())
        }
    }

    fn arg_spec_possible_values(&mut self, arg_spec: &ArgSpec) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            self.text("[possible values: ").await?;
            for (index, value) in arg_spec.possible_values.iter().enumerate() {
                if index > 0 { self.text(", ").await?; }
                self.text(value).await?;
            }
            self.text("]").await
        }
    }

    fn end_entry(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.newline().await }
    }

    fn padding(&mut self, len: usize) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            for _ in 0..len { self.text(" ").await?; }
            Ok(())
        }
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterAsync
//-----------------------------------------------------------------------------
pub struct ArgPrinterAsync<W> {
    writer: W,
}

impl<W> ArgPrinterAsync<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W> ArgPrinter for ArgPrinterAsync<W>
where
    W: embedded_io_async::Write,
{
    type Error = W::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes()).await
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterBlocking
//-----------------------------------------------------------------------------
pub struct ArgPrinterBlocking<W> {
    writer: W,
}

impl<W> ArgPrinterBlocking<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W> ArgPrinter for ArgPrinterBlocking<W>
where
    W: embedded_io::Write,
{
    type Error = W::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes())
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterStd
//-----------------------------------------------------------------------------
#[cfg(feature = "std")]
pub struct ArgPrinterStd<W> {
    writer: W,
}

#[cfg(feature = "std")]
impl<W> ArgPrinterStd<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

#[cfg(feature = "std")]
impl<W> ArgPrinter for ArgPrinterStd<W>
where
    W: std::io::Write,
{
    type Error = std::io::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes())
    }
}   

//-----------------------------------------------------------------------------
// tests
//-----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::{rc::Rc, string::String};
    use core::{cell::RefCell, convert::Infallible};

    struct Printer(Rc<RefCell<String>>);

    impl ArgPrinter for Printer {
        type Error = Infallible;

        fn text(&mut self, text: &str) -> impl Future<Output = Result<(), Self::Error>> {
            self.0.borrow_mut().push_str(text);
            core::future::ready(Ok(()))
        }
    }

    #[test]
    fn default_emitter_methods_are_lazy_and_support_non_send_implementations() {
        let output = Rc::new(RefCell::new(String::new()));
        let mut printer = Printer(output.clone());
        let future = printer.heading("Usage");
        assert!(output.borrow().is_empty());
        embassy_futures::block_on(future).unwrap();
        assert_eq!(&*output.borrow(), "Usage:\n");
    }
}
