use crate::{ ArgParserSpec, ArgSpec, ArgPrinter, };
#[cfg(feature = "std")]
extern crate alloc;

//-----------------------------------------------------------------------------
// ArgError
//-----------------------------------------------------------------------------
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgError {
    #[error("Unknown option")]
    UnknownOption,

    #[error("Unexpected option value")]
    UnexpectedOptValue,

    #[error("Missing option value")]
    MissingOptValue,

    #[error("Missing argument")]
    MissingArgument,

    #[error("Unknown subcommand")]
    UnknownSubcommand,

    #[error("Duplicate argument")]
    DuplicateArgument,

    #[error("Invalid argument value")]
    InvalidValue,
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
// ArgConfig
//-----------------------------------------------------------------------------

pub struct ArgConfig {
    pub skip_command: bool,
}

impl ArgConfig {
    pub const fn new() -> Self {
        Self { skip_command: false  }
    }

    pub const fn skip_command(mut self) -> Self {
        self.skip_command = true;
        self
    }

}

impl Default for ArgConfig {
    fn default() -> Self {
        Self::new()
    }
}

//-----------------------------------------------------------------------------
// ArgHelpEvent
//-----------------------------------------------------------------------------
pub enum ArgHelpEvent {
    ShortHelp,
    LongHelp,
}

//-----------------------------------------------------------------------------
// ArgParser
//-----------------------------------------------------------------------------
pub struct ArgParser {
    arg_parser_spec: &'static ArgParserSpec,
    config: ArgConfig,
}

impl ArgParser {
    pub fn new(arg_parser_spec: &'static ArgParserSpec, config: ArgConfig) -> Self {
        Self { arg_parser_spec, config }
    }

    pub fn parse<'a>(&self, args: impl IntoIterator<Item = &'a str>, mut handler: impl FnMut(Arg<'a>))
    -> Result<(), ArgError> {
        let mut state = ParseState::new(self);
        let mut args = args.into_iter();
        if !self.config.skip_command {
            if let Some(name) = args.next() {
                handler(Arg::Command(name));
            }
        }
        for arg in args {
            if state.consume(arg, &mut handler)? { break; }
        }
        state.finish()
    }

    /// Parses owned or borrowed iterator items, borrowing each only during the callback.
    pub fn parse_each<I, T>(&self, args: I, mut handler: impl for<'a> FnMut(Arg<'a>)) -> Result<(), ArgError>
    where
        I: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        let mut state = ParseState::new(self);
        let mut args = args.into_iter();
        if !self.config.skip_command {
            if let Some(name) = args.next() {
                handler(Arg::Command(name.as_ref()));
            }
        }
        for arg in args {
            if state.consume(arg.as_ref(), &mut handler)? { break; }
        }
        state.finish()
    }

    fn next_positional_arg_spec(&self, i_arg_spec: &mut usize) -> Option<&'static ArgSpec> {
        let arg_specs = &self.arg_parser_spec.arg_specs; 
        if *i_arg_spec == usize::MAX {
            *i_arg_spec = 0;
        } else if *i_arg_spec < arg_specs.len() {
            let arg_spec = &arg_specs[*i_arg_spec];
            if arg_spec.is_positional() && arg_spec.is_multiple() { return Some(arg_spec); }
            *i_arg_spec += 1;
        };
        while *i_arg_spec < arg_specs.len() {
            let arg_spec = &arg_specs[*i_arg_spec];
            if arg_spec.is_positional() { return Some(arg_spec); }
            *i_arg_spec += 1;
        }
        None
    }

    pub async fn emit_help_async<Printer: ArgPrinter>(&self, printer: &mut Printer) -> Result<(), Printer::Error> {
        self.arg_parser_spec.print_help(printer).await
    }

    pub fn emit_help_blocking<Printer: ArgPrinter>(&self, printer: &mut Printer) -> Result<(), Printer::Error> {
        embassy_futures::block_on(self.emit_help_async(printer))
    }

    pub async fn print_help_async<Writer: embedded_io_async::Write>(&self, writer: &mut Writer) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterAsync::new(writer);
        self.emit_help_async(&mut printer).await
    }

    pub fn print_help_blocking<Writer: embedded_io::Write>(&self, writer: &mut Writer) -> Result<(), Writer::Error> {
        let mut printer = crate::ArgPrinterBlocking::new(writer);
        embassy_futures::block_on(self.emit_help_async(&mut printer))
    }

    #[cfg(feature = "std")]
    pub fn print_help_std<Writer: std::io::Write>(&self, writer: &mut Writer) -> Result<(), std::io::Error> {
        let mut printer = crate::ArgPrinterStd::new(writer);
        embassy_futures::block_on(self.emit_help_async(&mut printer))
    }
}

//-----------------------------------------------------------------------------
// ParseState
//-----------------------------------------------------------------------------
struct ParseState<'p> {
    parser: &'p ArgParser,
    arg_spec_expected: Option<&'static ArgSpec>,
    i_arg_spec: usize,
    skip_finish: bool,
}

impl<'p> ParseState<'p> {
    fn new(parser: &'p ArgParser) -> Self {
        Self { parser, arg_spec_expected: None, i_arg_spec: usize::MAX, skip_finish: false }
    }

    fn consume<'a>(&mut self, arg: &'a str, handler: &mut impl FnMut(Arg<'a>)) -> Result<bool, ArgError> {
        let arg_specs = &self.parser.arg_parser_spec.arg_specs;
        if let Some(arg_spec) = self.arg_spec_expected.take() {
            if arg.starts_with('-') && !(arg_spec.allow_negative_values && is_negative_value(arg)) {
                return Err(ArgError::MissingOptValue);
            }
            handler(Arg::OptValue(arg_spec.name, crate::unquote(arg)));
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        }

        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (long, None),
            };
            let arg_spec = arg_specs.iter().find(|spec| {
                !spec.long.is_empty() &&
                    if spec.long == "_" { spec.name == name } else { spec.long == name }
            }).ok_or(ArgError::UnknownOption)?;
            if arg_spec.is_opt_value() {
                if let Some(value) = value {
                    handler(Arg::OptValue(arg_spec.name, crate::unquote(value)));
                    self.skip_finish = arg_spec.break_parsing;
                    return Ok(arg_spec.break_parsing);
                }
                self.arg_spec_expected = Some(arg_spec);
            } else if value.is_none() {
                handler(Arg::OptFlag(arg_spec.name));
                self.skip_finish = arg_spec.break_parsing;
                return Ok(arg_spec.break_parsing);
            } else {
                return Err(ArgError::UnexpectedOptValue);
            }
        } else if let Some(arg_spec) = self.negative_positional(arg) {
            handler(Arg::Positional(arg_spec.name, crate::unquote(arg)));
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        } else if let Some(short) = arg.strip_prefix('-') {
            let mut chars = short.chars();
            let short = match (chars.next(), chars.next()) {
                (Some(short), None) => short,
                _ => return Err(ArgError::UnknownOption),
            };
            let arg_spec = arg_specs.iter().find(|spec| spec.short == Some(short))
                .ok_or(ArgError::UnknownOption)?;
            if arg_spec.is_opt_value() {
                self.arg_spec_expected = Some(arg_spec);
            } else {
                handler(Arg::OptFlag(arg_spec.name));
                self.skip_finish = arg_spec.break_parsing;
                return Ok(arg_spec.break_parsing);
            }
        } else if let Some(arg_spec) = self.parser.next_positional_arg_spec(&mut self.i_arg_spec) {
            let value = crate::unquote(arg);
            if arg_spec.as_sub_command {
                handler(Arg::SubCommand(value));
                return Ok(true);
            }
            handler(Arg::Positional(arg_spec.name, value));
            self.skip_finish = arg_spec.break_parsing;
            return Ok(arg_spec.break_parsing);
        } else {
            return Err(ArgError::UnexpectedOptValue);
        }
        Ok(false)
    }

    fn negative_positional(&mut self, arg: &str) -> Option<&'static ArgSpec> {
        if !is_negative_value(arg) {
            return None;
        }
        let mut chars = arg[1..].chars();
        if let (Some(short), None) = (chars.next(), chars.next()) {
            if self.parser.arg_parser_spec.arg_specs.iter().any(|spec| spec.short == Some(short)) {
                return None;
            }
        }
        let mut next = self.i_arg_spec;
        let spec = self.parser.next_positional_arg_spec(&mut next)?;
        if !spec.allow_negative_values {
            return None;
        }
        self.i_arg_spec = next;
        Some(spec)
    }

    fn finish(&mut self) -> Result<(), ArgError> {
        if self.skip_finish { return Ok(()); }
        if self.arg_spec_expected.is_some() {
            return Err(ArgError::MissingOptValue);
        }
        if let Some(arg_spec) = self.parser.next_positional_arg_spec(&mut self.i_arg_spec) {
            if arg_spec.is_required() { return Err(ArgError::MissingArgument); }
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
