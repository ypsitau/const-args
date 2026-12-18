use crate::blocking_writer::BlockingWriter;
#[cfg(feature = "std")]
use embedded_io_adapters::std::FromStd;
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
// ArgSpec
//-----------------------------------------------------------------------------
#[derive(Debug)]
pub struct ArgSpec {
    pub name: &'static str,
    pub arg_type: ArgType,
    pub arg_occurrence: ArgOccurrence,
    pub long: &'static str,
    pub short: &'static str,
    pub help: &'static str,
    pub value_name: &'static str,
    pub break_parsing: bool,
    pub as_sub_command: bool,
}

impl ArgSpec {
    pub const fn opt_flag(name: &'static str) -> Self {
        Self {
            name,
            arg_type: ArgType::OptFlag,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            long: name,
            short: "",
            help: "",
            value_name: "",
            break_parsing: false,
            as_sub_command: false,
        }
    }

    pub const fn opt_value(name: &'static str) -> Self {
        Self {
            name,
            arg_type: ArgType::OptValue,
            arg_occurrence: ArgOccurrence::ZeroOrOne,
            long: name,
            short: "",
            help: "",
            value_name: "VAL",
            break_parsing: false,
            as_sub_command: false,
        }
    }

    pub const fn positional(name: &'static str) -> Self {
        Self {
            name,
            arg_type: ArgType::Positional,
            arg_occurrence: ArgOccurrence::One,
            long: "",
            short: "",
            help: "",
            value_name: "",
            break_parsing: false,
            as_sub_command: false,
        }
    }

    pub const fn sub_command() -> Self {
        Self {
            name: "",
            arg_type: ArgType::Positional,
            arg_occurrence: ArgOccurrence::One,
            long: "",
            short: "",
            help: "",
            value_name: "",
            break_parsing: false,
            as_sub_command: true,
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

    pub const fn help(mut self, help: &'static str) -> Self {
        self.help = help;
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

    pub const fn short(mut self, short: &'static str) -> Self {
        self.short = short;
        self
    }

    pub const fn value_name(mut self, value_name: &'static str) -> Self {
        self.value_name = value_name;
        self
    }

    pub const fn is_opt_flag(&self) -> bool { matches!(self.arg_type, ArgType::OptFlag) }

    pub const fn is_opt_value(&self) -> bool { matches!(self.arg_type, ArgType::OptValue) }

    pub const fn is_positional(&self) -> bool { matches!(self.arg_type, ArgType::Positional) }

    pub const fn is_sub_command(&self) -> bool { self.as_sub_command }

    pub const fn is_required(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::One | ArgOccurrence::OneOrMore)
    }

    pub const fn is_optional(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::ZeroOrOne | ArgOccurrence::ZeroOrMore)
    }

    pub const fn is_multiple(&self) -> bool {
        matches!(self.arg_occurrence, ArgOccurrence::OneOrMore | ArgOccurrence::ZeroOrMore)
    }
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
// ArgParser
//-----------------------------------------------------------------------------
pub struct ArgParser {
    arg_specs: &'static [ArgSpec],
    config: ArgConfig,
}

impl ArgParser {
    pub fn new(arg_specs: &'static [ArgSpec], config: ArgConfig) -> Self {
        Self { arg_specs, config }
    }

    pub fn parse<'a>(&self, args: impl IntoIterator<Item = &'a str>, mut handler: impl FnMut(Arg<'a>))
    -> Result<(), ArgError> {
        enum State {
            Initial,
            OptValue,
        }
        let mut value;
        let mut state = State::Initial;
        let mut arg_spec = None;
        let mut i_arg_spec = usize::MAX;
        let mut args = args.into_iter();
        if !self.config.skip_command {
            if let Some(name) = args.next() {
                handler(Arg::Command(name));
            }
        }
        for arg in args {
            match state {
                State::Initial => {
                    if arg.starts_with("--") {
                        let arg = &arg[2..];
                        let mut long_name = arg;
                        if let Some((first, second)) = arg.split_once('=') {
                            long_name = first;
                            value = Some(second);
                        } else {
                            value = None;
                        }
                        arg_spec = self.arg_specs.iter().find(|arg_spec| if arg_spec.long == "_"
                            { arg_spec.name == long_name } else { arg_spec.long == long_name });
                        if let Some(arg_spec) = arg_spec {
                            if arg_spec.is_opt_value() {
                                if let Some(value) = value {
                                    let value = crate::unquote(value);
                                    handler(Arg::OptValue(arg_spec.name, value));
                                    if arg_spec.break_parsing { return Ok(()); }
                                } else {
                                    state = State::OptValue;
                                }
                            } else if value.is_none() {
                                handler(Arg::OptFlag(arg_spec.name));
                                if arg_spec.break_parsing { return Ok(()); }
                            } else {
                                return Err(ArgError::UnexpectedOptValue);
                            }
                        } else {
                            return Err(ArgError::UnknownOption);
                        }
                    } else if arg.starts_with("-") {
                        let arg = &arg[1..];
                        let short_name = arg;
                        arg_spec = self.arg_specs.iter().find(|arg_spec| arg_spec.short == short_name);
                        if let Some(arg_spec) = arg_spec {
                            if arg_spec.is_opt_value() {
                                state = State::OptValue;
                            } else {
                                handler(Arg::OptFlag(arg_spec.name));
                                if arg_spec.break_parsing { return Ok(()); }
                            }
                        } else {
                            return Err(ArgError::UnknownOption);
                        }
                    } else if let Some(arg_spec) = self.next_positional_arg_spec(&mut i_arg_spec) {
                        let value = crate::unquote(arg);
                        if arg_spec.as_sub_command {
                            handler(Arg::SubCommand(value));
                            break;
                        } else {
                            handler(Arg::Positional(arg_spec.name, value));
                        }
                        if arg_spec.break_parsing { return Ok(()); }
                    } else {
                        return Err(ArgError::UnexpectedOptValue);
                    }
                }
                State::OptValue => {
                    if arg.starts_with("-") {
                        return Err(ArgError::MissingOptValue);
                    } else if let Some(arg_spec) = arg_spec {
                        let value = crate::unquote(arg);
                        handler(Arg::OptValue(arg_spec.name, value));
                        if arg_spec.break_parsing { return Ok(()); }
                    }
                    state = State::Initial;
                }
            }
        }
        if matches!(state, State::OptValue) { return Err(ArgError::MissingOptValue); }
        if let Some(arg_spec) = self.next_positional_arg_spec(&mut i_arg_spec) {
            if arg_spec.is_required() { return Err(ArgError::MissingArgument); }
        }
        Ok(())
    }

    fn next_positional_arg_spec(&self, i_arg_spec: &mut usize) -> Option<&ArgSpec> {
        if *i_arg_spec == usize::MAX {
            *i_arg_spec = 0;
        } else if *i_arg_spec < self.arg_specs.len() {
            let arg_spec = &self.arg_specs[*i_arg_spec];
            if arg_spec.is_positional() && arg_spec.is_multiple() { return Some(arg_spec); }
            *i_arg_spec += 1;
        };
        while *i_arg_spec < self.arg_specs.len() {
            let arg_spec = &self.arg_specs[*i_arg_spec];
            if arg_spec.is_positional() { return Some(arg_spec); }
            *i_arg_spec += 1;
        }
        None
    }

    pub async fn print_help<W: embedded_io_async::Write>(&self, writer: &mut W) -> Result<(), W::Error> {
        let max_long_len = self.arg_specs.iter().map(|arg_spec| { arg_spec.long.len() }).max().unwrap_or(0);
        for arg_spec in self.arg_specs.iter() {
            if arg_spec.is_positional() { continue; }
            if arg_spec.short.is_empty() {
                writer.write(b"   ").await?;
            } else {
                writer.write(b"-").await?;
                writer.write(arg_spec.short.as_bytes()).await?;
            }
            let padding_len = if arg_spec.long.is_empty() {
                4 + max_long_len
            } else {
                if arg_spec.short.is_empty() {
                    writer.write(b"  --").await?;
                } else {
                    writer.write(b", --").await?;
                }
                writer.write(arg_spec.long.as_bytes()).await?;
                max_long_len - arg_spec.long.len()
            };
            if !arg_spec.help.is_empty() {
                for _ in 0..padding_len + 2 {
                    writer.write(b" ").await?;
                }
                writer.write(arg_spec.help.as_bytes()).await?;
            }
            writer.write(b"\n").await?;
        }
        Ok(())
    }

    pub fn print_help_blocking<W: embedded_io::Write>(&self, writer: &mut W) -> Result<(), W::Error> {
        embassy_futures::block_on(self.print_help(&mut BlockingWriter::new(writer)))
    }

    #[cfg(feature = "std")]
    pub fn print_help_std<W: std::io::Write>(&self, writer: &mut W) -> Result<(), std::io::Error> {
        self.print_help_blocking(&mut FromStd::new(writer))
    }
}

//-----------------------------------------------------------------------------
// test for ArgParser
//-----------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Args;
    extern crate alloc;

    #[test]
    fn test_parse() {
        fn eval_parser(arg_parser: &ArgParser, args: &mut Args) -> alloc::string::String {
            let mut result = alloc::string::String::new();
            arg_parser.parse(args, |arg| {
                if !result.is_empty() { result.push(' '); }
                match arg {
                    Arg::Command(name) => {
                        result.push_str(&alloc::format!("cmd=[{}]", name));
                    }
                    Arg::SubCommand(name) => {
                        result.push_str(&alloc::format!("sub_command=[{}]", name));
                    }
                    Arg::OptFlag(name) => {
                        result.push_str(&alloc::format!("{}=true", name));
                    }
                    Arg::OptValue(name, value) => {
                        result.push_str(&alloc::format!("{}=[{}]", name, value));
                    }
                    Arg::Positional(name, value) => {
                        result.push_str(&alloc::format!("{}=[{}]", name, value));
                    }
                }
            }).unwrap_or_else(|err| {
                result.clear();
                result.push_str(&alloc::format!("Error: {:?}", err));
            });
            result
        }
        fn eval_parser_input(arg_parser: &ArgParser, input: &str) -> alloc::string::String {
            eval_parser(arg_parser, &mut Args::new(input))
        }
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_flag("arg1").help("Argument 1").short("a"),
                ArgSpec::opt_flag("arg2").help("Argument 2").short("b"),
            ];
            ArgParser::new(ARG_SPECS, Default::default())
        };
        assert_eq!(eval_parser_input(&arg_parser, "cmd"), "cmd=[cmd]");
        assert_eq!(eval_parser_input(&arg_parser, "cmd -a"), "cmd=[cmd] arg1=true");
        assert_eq!(eval_parser_input(&arg_parser, "cmd -b"), "cmd=[cmd] arg2=true");
        assert_eq!(eval_parser_input(&arg_parser, "cmd -x"), "Error: UnknownOption");
        assert_eq!(eval_parser_input(&arg_parser, "cmd --xxx"), "Error: UnknownOption");
        assert_eq!(eval_parser_input(&arg_parser, "cmd -a -b"), "cmd=[cmd] arg1=true arg2=true");
        assert_eq!(eval_parser_input(&arg_parser, "cmd --arg1 --arg2"), "cmd=[cmd] arg1=true arg2=true");
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_value("arg1").help("Argument 1").short("a"),
                ArgSpec::opt_value("arg2").help("Argument 2").short("b"),
                ArgSpec::opt_value("arg3").help("Argument 3").short("c"),
            ];
            ArgParser::new(ARG_SPECS, Default::default())
        };
        assert_eq!(eval_parser_input(&arg_parser, "cmd"), "cmd=[cmd]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd -a value"#), "cmd=[cmd] arg1=[value]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd -b value"#), "cmd=[cmd] arg2=[value]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd -a value_a -b value_b"#), "cmd=[cmd] arg1=[value_a] arg2=[value_b]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd --arg1 value_a --arg2 value_b"#), "cmd=[cmd] arg1=[value_a] arg2=[value_b]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd --arg1=value_a --arg2=value_b"#), "cmd=[cmd] arg1=[value_a] arg2=[value_b]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd --arg1="value_a" --arg2="value_b""#), "cmd=[cmd] arg1=[value_a] arg2=[value_b]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd --arg1="value    a" --arg2="value  b""#), "cmd=[cmd] arg1=[value    a] arg2=[value  b]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd --arg3 value_c"#), "cmd=[cmd] arg3=[value_c]");
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::positional("arg1").help("Argument 1"),
                ArgSpec::positional("arg2").help("Argument 2"),
            ];
            ArgParser::new(ARG_SPECS, Default::default())
        };
        assert_eq!(eval_parser_input(&arg_parser, "cmd"), "Error: MissingArgument");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd value-1"#), "Error: MissingArgument");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd value-1 value-2"#), "cmd=[cmd] arg1=[value-1] arg2=[value-2]");
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::positional("arg1").help("Argument 1"),
                ArgSpec::positional("arg2").zero_or_one().help("Argument 2"),
            ];
            ArgParser::new(ARG_SPECS, Default::default())
        };
        assert_eq!(eval_parser_input(&arg_parser, "cmd"), "Error: MissingArgument");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd value-1"#), "cmd=[cmd] arg1=[value-1]");
        assert_eq!(eval_parser_input(&arg_parser, r#"cmd value-1 value-2"#), "cmd=[cmd] arg1=[value-1] arg2=[value-2]");
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_flag("flag").help("Optional flag"),
                ArgSpec::opt_value("opt").help("Optional value"),
                ArgSpec::sub_command().help("Sub-command"),
            ];
            ArgParser::new(ARG_SPECS, Default::default())
        };
        let mut args = Args::new("cmd --flag --opt=value add --sub-flag --sub-opt=value value1 value2");
        assert_eq!(eval_parser(&arg_parser, &mut args), "cmd=[cmd] flag=true opt=[value] sub_command=[add]");
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_flag("sub-flag").help("Optional sub-flag"),
                ArgSpec::opt_value("sub-opt").help("Optional sub-value"),
                ArgSpec::positional("sub-arg1").help("Argument 1"),
                ArgSpec::positional("sub-arg2").help("Argument 2"),
            ];
            ArgParser::new(ARG_SPECS, ArgConfig::new().skip_command())
        };
        assert_eq!(eval_parser(&arg_parser, &mut args), "sub-flag=true sub-opt=[value] sub-arg1=[value1] sub-arg2=[value2]");
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_print_help_std() {
        const ARG_SPECS: &[ArgSpec] = &[ArgSpec::opt_flag("flag")];
        let arg_parser = ArgParser::new(ARG_SPECS, Default::default());
        let mut output = std::vec::Vec::new();

        arg_parser.print_help_std(&mut output).unwrap();

        assert_eq!(output, b"- flag\n");
    }
}
