use crate::{ArgSpec, ArgPrinter, CommandSpec};
#[cfg(feature = "std")]
extern crate alloc;

//-----------------------------------------------------------------------------
// ArgError
//-----------------------------------------------------------------------------
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgError {
    #[error("Unknown option")]
    UnknownOption,

    /// The name is `"<unknown>"` for an unexpected positional value.
    #[error("Unexpected option value: {0}")]
    UnexpectedOptValue(&'static str),

    #[error("Missing option value: {0}")]
    MissingOptValue(&'static str),

    #[error("Missing argument")]
    MissingArgument,

    #[error("Unknown subcommand")]
    UnknownSubcommand,

    #[error("Duplicate argument: {0}")]
    DuplicateArgument(&'static str),

    /// Two explicitly supplied arguments cannot be used together.
    #[error("Conflicting arguments: {0} and {1}")]
    ConflictingArguments(&'static str, &'static str),

    /// The argument name and the reason the value was rejected.
    #[error("Invalid argument value for {0}: {1}")]
    InvalidValue(&'static str, &'static str),

    #[error("Invalid number of argument values: {0}")]
    InvalidValueCount(&'static str),

    #[error("Argument capacity exceeded: {0}")]
    CapacityExceeded(&'static str),
}

impl ArgError {
    pub async fn handle_error_async<Writer: embedded_io_async::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterAsync::new(writer);
        self.print_error_async(&mut printer).await
    }

    pub fn handle_error_blocking<Writer: embedded_io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterBlocking::new(writer);
        self.print_error_blocking(&mut printer)
    }

    #[cfg(feature = "std")]
    pub fn handle_error_std<Writer: std::io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), std::io::Error> {
        let mut printer = crate::ArgPrinterStd::new(writer);
        self.print_error_blocking(&mut printer)
    }

    pub async fn print_error_async<Printer>(
        &self,
        printer: &mut Printer,
    ) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        match self {
            ArgError::UnknownOption => printer.text("Unknown option").await?,
            ArgError::UnexpectedOptValue(name) => {
                printer.text("Unexpected option value: ").await?;
                printer.text(name).await?;
            }
            ArgError::MissingOptValue(name) => {
                printer.text("Missing option value: ").await?;
                printer.text(name).await?;
            }
            ArgError::MissingArgument => printer.text("Missing argument").await?,
            ArgError::UnknownSubcommand => printer.text("Unknown subcommand").await?,
            ArgError::DuplicateArgument(name) => {
                printer.text("Duplicate argument: ").await?;
                printer.text(name).await?;
            }
            ArgError::ConflictingArguments(first, second) => {
                printer.text("Conflicting arguments: ").await?;
                printer.text(first).await?;
                printer.text(" and ").await?;
                printer.text(second).await?;
            }
            ArgError::InvalidValue(name, reason) => {
                printer.text("Invalid argument value for ").await?;
                printer.text(name).await?;
                printer.text(": ").await?;
                printer.text(reason).await?;
            }
            ArgError::InvalidValueCount(name) => {
                printer.text("Invalid number of argument values: ").await?;
                printer.text(name).await?;
            }
            ArgError::CapacityExceeded(name) => {
                printer.text("Argument capacity exceeded: ").await?;
                printer.text(name).await?;
            }
        }
        printer.newline().await
    }

    pub fn print_error_blocking<Printer>(
        &self,
        printer: &mut Printer,
    ) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        embassy_futures::block_on(self.print_error_async(printer))
    }
}

//-----------------------------------------------------------------------------
// Arg
//-----------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg<'a> {
    Command(&'a str),
    SubCommand(&'a str),
    OptFlag(&'a str),
    OptValue(&'a str, &'a str),
    Positional(&'a str, &'a str),
}

//-----------------------------------------------------------------------------
// ParseConfig
//-----------------------------------------------------------------------------
pub struct ParseConfig {
    pub skip_command: bool,
}

impl ParseConfig {
    pub const fn new() -> Self {
        Self {
            skip_command: false,
        }
    }

    pub const fn skip_command(mut self) -> Self {
        self.skip_command = true;
        self
    }
}

impl Default for ParseConfig {
    fn default() -> Self {
        Self::new()
    }
}

//-----------------------------------------------------------------------------
// Command
//-----------------------------------------------------------------------------
pub struct Command {
    pub command_spec: &'static CommandSpec,
    parse_config: ParseConfig,
}

impl Command {
    pub fn new(command_spec: &'static CommandSpec, parse_config: ParseConfig) -> Self {
        Self {
            command_spec,
            parse_config,
        }
    }

    pub fn parse<'a>(
        &self,
        args: impl IntoIterator<Item = &'a str>,
        handler: impl FnMut(Arg<'a>),
    ) -> Result<(), ArgError> {
        self.__const_args_parse_with_option_observer(args, handler, |_| {})
    }

    #[doc(hidden)]
    pub fn __const_args_parse_with_option_observer<'a>(
        &self,
        args: impl IntoIterator<Item = &'a str>,
        mut handler: impl FnMut(Arg<'a>),
        mut on_option: impl FnMut(&'static str),
    ) -> Result<(), ArgError> {
        let mut state = ParseState::new(self);
        let mut args = args.into_iter();
        if !self.parse_config.skip_command {
            if let Some(name) = args.next() {
                handler(Arg::Command(name));
            }
        }
        for arg in args {
            if state.consume(arg, &mut handler, &mut on_option)? {
                break;
            }
        }
        state.finish()
    }

    /// Parses owned or borrowed iterator items, borrowing each only during the callback.
    pub fn parse_each<I, T>(
        &self,
        args: I,
        handler: impl for<'a> FnMut(Arg<'a>),
    ) -> Result<(), ArgError>
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        self.__const_args_parse_each_with_option_observer(args, handler, |_| {})
    }

    #[doc(hidden)]
    pub fn __const_args_parse_each_with_option_observer<I, T>(
        &self,
        args: I,
        mut handler: impl for<'a> FnMut(Arg<'a>),
        mut on_option: impl FnMut(&'static str),
    ) -> Result<(), ArgError>
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        let mut state = ParseState::new(self);
        let mut args = args.into_iter();
        if !self.parse_config.skip_command {
            if let Some(name) = args.next() {
                handler(Arg::Command(name.as_ref()));
            }
        }
        for arg in args {
            if state.consume(arg.as_ref(), &mut handler, &mut on_option)? {
                break;
            }
        }
        state.finish()
    }

    fn next_positional_arg_spec(
        &self,
        i_arg_spec: &mut usize,
        repeat: bool,
    ) -> Option<&'static ArgSpec> {
        let arg_specs = &self.command_spec.arg_specs;
        if *i_arg_spec == usize::MAX {
            *i_arg_spec = 0;
        } else if *i_arg_spec < arg_specs.len() {
            let arg_spec = &arg_specs[*i_arg_spec];
            if repeat && arg_spec.is_positional() && arg_spec.is_multiple() {
                return Some(arg_spec);
            }
            *i_arg_spec += 1;
        };
        while *i_arg_spec < arg_specs.len() {
            let arg_spec = &arg_specs[*i_arg_spec];
            if arg_spec.is_positional() {
                return Some(arg_spec);
            }
            *i_arg_spec += 1;
        }
        None
    }

    pub async fn print_help_async<Writer: embedded_io_async::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterAsync::new(writer);
        self.command_spec.print_help_async(&mut printer).await
    }

    pub fn print_help_blocking<Writer: embedded_io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterBlocking::new(writer);
        self.command_spec.print_help_blocking(&mut printer)
    }

    #[cfg(feature = "std")]
    pub fn print_help_std<Writer: std::io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), std::io::Error> {
        let mut printer = crate::ArgPrinterStd::new(writer);
        self.command_spec.print_help_blocking(&mut printer)
    }

    pub async fn print_version_async<Writer: embedded_io_async::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterAsync::new(writer);
        self.command_spec.print_version_async(&mut printer).await
    }

    pub fn print_version_blocking<Writer: embedded_io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterBlocking::new(writer);
        self.command_spec.print_version_blocking(&mut printer)
    }

    #[cfg(feature = "std")]
    pub fn print_version_std<Writer: std::io::Write>(
        &self,
        writer: &mut Writer,
    ) -> Result<(), std::io::Error> {
        let mut printer = crate::ArgPrinterStd::new(writer);
        self.command_spec.print_version_blocking(&mut printer)
    }
}

//-----------------------------------------------------------------------------
// ParseState
//-----------------------------------------------------------------------------
struct ParseState<'p> {
    parser: &'p Command,
    arg_spec_expected: Option<&'static ArgSpec>,
    i_arg_spec: usize,
    skip_finish: bool,
    multiple_option: Option<(&'static ArgSpec, usize)>,
    positional_count: usize,
}

impl<'p> ParseState<'p> {
    fn new(parser: &'p Command) -> Self {
        Self {
            parser,
            arg_spec_expected: None,
            i_arg_spec: usize::MAX,
            skip_finish: false,
            multiple_option: None,
            positional_count: 0,
        }
    }

    fn consume<'a>(
        &mut self,
        arg: &'a str,
        handler: &mut impl FnMut(Arg<'a>),
        on_option: &mut impl FnMut(&'static str),
    ) -> Result<bool, ArgError> {
        let arg_specs = &self.parser.command_spec.arg_specs;
        if let Some((spec, count)) = self.multiple_option.take() {
            if count < spec.max_values
                && (!arg.starts_with('-') || (spec.allow_negative_values && is_negative_value(arg)))
            {
                let count = Self::emit_multiple(spec, count, arg, false, handler)?;
                return Ok(self.continue_multiple_option(spec, count));
            }
            Self::check_multiple_count(spec, count, true)?;
        }
        if let Some(arg_spec) = self.arg_spec_expected.take() {
            if arg.starts_with('-') && !(arg_spec.allow_negative_values && is_negative_value(arg)) {
                return Err(ArgError::MissingOptValue(arg_spec.name));
            }
            handler(Arg::OptValue(arg_spec.name, unquote(arg)));
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        }

        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (long, None),
            };
            let arg_spec = arg_specs
                .iter()
                .find(|spec| {
                    !spec.long.is_empty()
                        && if spec.long == "_" {
                            spec.name == name
                        } else {
                            spec.long == name
                        }
                })
                .ok_or(ArgError::UnknownOption)?;
            on_option(arg_spec.name);
            if arg_spec.is_opt_value() {
                if arg_spec.multiple_values {
                    let count = if let Some(value) = value {
                        Self::emit_multiple(arg_spec, 0, value, false, handler)?
                    } else {
                        0
                    };
                    return Ok(self.continue_multiple_option(arg_spec, count));
                }
                if let Some(value) = value {
                    handler(Arg::OptValue(arg_spec.name, unquote(value)));
                    self.skip_finish = arg_spec.break_parsing;
                    return Ok(arg_spec.break_parsing);
                }
                self.arg_spec_expected = Some(arg_spec);
            } else if value.is_none() {
                handler(Arg::OptFlag(arg_spec.name));
                self.skip_finish = arg_spec.break_parsing;
                return Ok(arg_spec.break_parsing);
            } else {
                return Err(ArgError::UnexpectedOptValue(arg_spec.name));
            }
        } else if let Some(arg_spec) = self.negative_positional(arg) {
            if arg_spec.multiple_values {
                self.positional_count =
                    Self::emit_multiple(arg_spec, self.positional_count, arg, true, handler)?;
                if self.positional_count < arg_spec.min_values {
                    return Ok(false);
                }
            } else {
                handler(Arg::Positional(arg_spec.name, unquote(arg)));
            }
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        } else if let Some(short) = arg.strip_prefix('-') {
            let mut chars = short.chars();
            if short.is_empty() {
                return Err(ArgError::UnknownOption);
            }
            while let Some(short) = chars.next() {
                let arg_spec = arg_specs
                    .iter()
                    .find(|spec| spec.short == Some(short))
                    .ok_or(ArgError::UnknownOption)?;
                on_option(arg_spec.name);
                if arg_spec.is_opt_value() {
                    let remaining = chars.as_str();
                    let value = if remaining.is_empty() {
                        None
                    } else {
                        Some(remaining.strip_prefix('=').unwrap_or(remaining))
                    };
                    if arg_spec.multiple_values {
                        let count = if let Some(value) = value {
                            Self::emit_multiple(arg_spec, 0, value, false, handler)?
                        } else {
                            0
                        };
                        return Ok(self.continue_multiple_option(arg_spec, count));
                    }
                    if let Some(value) = value {
                        handler(Arg::OptValue(arg_spec.name, unquote(value)));
                        self.skip_finish = arg_spec.break_parsing;
                        return Ok(arg_spec.break_parsing);
                    }
                    self.arg_spec_expected = Some(arg_spec);
                    return Ok(false);
                }
                handler(Arg::OptFlag(arg_spec.name));
                if arg_spec.break_parsing {
                    self.skip_finish = true;
                    return Ok(true);
                }
            }
        } else if let Some(arg_spec) = self.next_positional() {
            let value = unquote(arg);
            if arg_spec.is_action_subcommand() {
                handler(Arg::SubCommand(value));
                return Ok(true);
            }
            if arg_spec.multiple_values {
                self.positional_count =
                    Self::emit_multiple(arg_spec, self.positional_count, value, true, handler)?;
                if self.positional_count < arg_spec.min_values {
                    return Ok(false);
                }
            } else {
                handler(Arg::Positional(arg_spec.name, value));
            }
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        } else {
            return Err(ArgError::UnexpectedOptValue("<unknown>"));
        }
        Ok(false)
    }

    fn continue_multiple_option(&mut self, spec: &'static ArgSpec, count: usize) -> bool {
        if spec.break_parsing && count >= spec.min_values {
            self.skip_finish = true;
            true
        } else {
            self.multiple_option = Some((spec, count));
            false
        }
    }

    fn next_positional(&mut self) -> Option<&'static ArgSpec> {
        let current = self.parser.command_spec.arg_specs.get(self.i_arg_spec);
        let repeat = !current
            .is_some_and(|spec| spec.multiple_values && self.positional_count >= spec.max_values);
        let previous = self.i_arg_spec;
        let spec = self
            .parser
            .next_positional_arg_spec(&mut self.i_arg_spec, repeat)?;
        if self.i_arg_spec != previous {
            self.positional_count = 0;
        }
        Some(spec)
    }

    fn emit_multiple<'a>(
        spec: &ArgSpec,
        count: usize,
        value: &'a str,
        positional: bool,
        handler: &mut impl FnMut(Arg<'a>),
    ) -> Result<usize, ArgError> {
        let value = unquote(value);
        let added = spec
            .value_delimiter
            .map_or(1, |delimiter| value.split(delimiter).count());
        if added > spec.max_values - count {
            return Err(ArgError::InvalidValueCount(spec.name));
        }
        if let Some(delimiter) = spec.value_delimiter {
            for value in value.split(delimiter) {
                handler(if positional {
                    Arg::Positional(spec.name, value)
                } else {
                    Arg::OptValue(spec.name, value)
                });
            }
        } else {
            handler(if positional {
                Arg::Positional(spec.name, value)
            } else {
                Arg::OptValue(spec.name, value)
            });
        }
        Ok(count + added)
    }

    fn check_multiple_count(spec: &ArgSpec, count: usize, option: bool) -> Result<(), ArgError> {
        if count < spec.min_values {
            return Err(if option && count == 0 {
                ArgError::MissingOptValue(spec.name)
            } else {
                ArgError::InvalidValueCount(spec.name)
            });
        }
        Ok(())
    }

    fn negative_positional(&mut self, arg: &str) -> Option<&'static ArgSpec> {
        if !is_negative_value(arg) {
            return None;
        }
        let mut chars = arg[1..].chars();
        if let (Some(short), None) = (chars.next(), chars.next()) {
            if self
                .parser
                .command_spec
                .arg_specs
                .iter()
                .any(|spec| spec.short == Some(short))
            {
                return None;
            }
        }
        let mut next = self.i_arg_spec;
        let current = self.parser.command_spec.arg_specs.get(next);
        let repeat = !current
            .is_some_and(|spec| spec.multiple_values && self.positional_count >= spec.max_values);
        let spec = self.parser.next_positional_arg_spec(&mut next, repeat)?;
        if !spec.allow_negative_values {
            return None;
        }
        if self.i_arg_spec != next {
            self.positional_count = 0;
        }
        self.i_arg_spec = next;
        Some(spec)
    }

    fn finish(&mut self) -> Result<(), ArgError> {
        if self.skip_finish {
            return Ok(());
        }
        if let Some((spec, count)) = self.multiple_option.take() {
            Self::check_multiple_count(spec, count, true)?;
        }
        if let Some(spec) = self.arg_spec_expected {
            return Err(ArgError::MissingOptValue(spec.name));
        }
        let mut repeat = true;
        if let Some(spec) = self.parser.command_spec.arg_specs.get(self.i_arg_spec) {
            if spec.multiple_values && spec.is_positional() {
                Self::check_multiple_count(spec, self.positional_count, false)?;
                repeat = false;
            }
        }
        if let Some(arg_spec) = self
            .parser
            .next_positional_arg_spec(&mut self.i_arg_spec, repeat)
        {
            if arg_spec.multiple_values {
                Self::check_multiple_count(arg_spec, 0, false)?;
            } else if arg_spec.is_required() {
                return Err(ArgError::MissingArgument);
            }
        }
        Ok(())
    }
}

fn is_negative_value(arg: &str) -> bool {
    arg.strip_prefix('-').is_some_and(|value| {
        value.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            || value.eq_ignore_ascii_case("inf")
            || value.eq_ignore_ascii_case("infinity")
            || value.eq_ignore_ascii_case("nan")
    })
}

fn unquote(s: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = s.strip_prefix(quote).and_then(|s| s.strip_suffix(quote)) {
            return inner;
        }
    }
    s
}
