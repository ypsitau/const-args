use crate::blocking_writer::BlockingWriter;
#[cfg(feature = "std")]
use embedded_io_adapters::std::FromStd;

#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgParserError {
    #[error("Unknown option")]
    UnknownOption,

    #[error("Unexpected option value")]
    UnexpectedOptValue,

    #[error("Missing option value")]
    MissingOptValue,

    #[error("Missing argument")]
    MissingArgument,
}

#[derive(PartialEq, Eq, Debug)]
pub enum ArgType {
    OptFlag,
    OptValue,
    Positional,
}

#[derive(Debug)]
pub enum ArgOccurrence {
    One,
    OneOrMore,
    ZeroOrOne,
    ZeroOrMore,
}

#[derive(Debug)]
pub struct ArgSpec {
    pub name: &'static str,
    pub arg_type: ArgType,
    pub arg_occurrence: ArgOccurrence,
    pub long: &'static str,
    pub short: &'static str,
    pub help: &'static str,
    pub value_name: &'static str,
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
        }
    }

    pub const fn arg(name: &'static str) -> Self {
        Self {
            name,
            arg_type: ArgType::Positional,
            arg_occurrence: ArgOccurrence::One,
            long: "",
            short: "",
            help: "",
            value_name: "",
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

pub struct ArgParser {
    arg_specs: &'static [ArgSpec],
}

impl ArgParser {
    pub fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self { arg_specs }
    }

    pub fn parse<'a>(&self, args: impl Iterator<Item = &'a str>, mut func: impl FnMut(&ArgSpec, &'a str) -> bool)
    -> Result<(), ArgParserError> {
        enum State {
            Initial,
            OptValue,
        }
        let mut value;
        let mut state = State::Initial;
        let mut arg_spec = None;
        let mut i_arg_spec = usize::MAX;
        for arg in args.skip(1) {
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
                                    if !func(arg_spec, crate::unquote(value)) { return Ok(()); }
                                } else {
                                    state = State::OptValue;
                                }
                            } else if value.is_none() {
                                if !func(arg_spec, "true") { return Ok(()); }
                            } else {
                                return Err(ArgParserError::UnexpectedOptValue);
                            }
                        } else {
                            return Err(ArgParserError::UnknownOption);
                        }
                    } else if arg.starts_with("-") {
                        let arg = &arg[1..];
                        let short_name = arg;
                        arg_spec = self.arg_specs.iter().find(|arg_spec| arg_spec.short == short_name);
                        if let Some(arg_spec) = arg_spec {
                            if arg_spec.is_opt_value() {
                                state = State::OptValue;
                            } else {
                                if !func(arg_spec, "true") { return Ok(()); }
                            }
                        } else {
                            return Err(ArgParserError::UnknownOption);
                        }
                    } else if let Some(arg_spec) = self.next_positional_arg_spec(&mut i_arg_spec) {
                        if !func(arg_spec, crate::unquote(arg)) { return Ok(()); }
                    } else {
                        return Err(ArgParserError::UnexpectedOptValue);
                    }
                }
                State::OptValue => {
                    if arg.starts_with("-") {
                        return Err(ArgParserError::MissingOptValue);
                    } else if let Some(arg_spec) = arg_spec {
                        if !func(arg_spec, crate::unquote(arg)) { return Ok(()); }
                    }
                    state = State::Initial;
                }
            }
        }
        if matches!(state, State::OptValue) { return Err(ArgParserError::MissingOptValue); }
        if let Some(arg_spec) = self.next_positional_arg_spec(&mut i_arg_spec) {
            if arg_spec.is_required() { return Err(ArgParserError::MissingArgument); }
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
        writer.write(b"Usage: ...").await?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Args;
    extern crate alloc;

    #[test]
    fn test_parse() {
        fn do_test(cases: &[(&str, &str)], arg_parser: &ArgParser) {
            let mut result = alloc::string::String::new();
            for (input, expected) in cases.iter() {
                result.clear();
                let args = Args::new(input);
                arg_parser.parse(args, |arg_spec, value| {
                    if !result.is_empty() { result.push(' '); }
                    if arg_spec.is_opt_flag() {
                        result.push_str(&alloc::format!("{}=true", arg_spec.name));
                    } else {
                        result.push_str(&alloc::format!("{}=[{}]", arg_spec.name, value));
                    }
                }).unwrap_or_else(|err| {
                    result.clear();
                    result.push_str(&alloc::format!("Error: {:?}", err));
                });
                assert_eq!(result, *expected);
            }
        }
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_flag("arg1").help("Argument 1").short("a"),
                ArgSpec::opt_flag("arg2").help("Argument 2").short("b"),
            ];
            ArgParser::new(ARG_SPECS)
        };
        let cases = [
            ("cmd", ""),
            ("cmd -a", "arg1=true"),
            ("cmd -b", "arg2=true"),
            ("cmd -x", "Error: UnknownOption"),
            ("cmd --xxx", "Error: UnknownOption"),
            ("cmd -a -b", "arg1=true arg2=true"),
            ("cmd --arg1 --arg2", "arg1=true arg2=true"),
        ];
        do_test(&cases, &arg_parser);
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::opt_value("arg1").help("Argument 1").short("a"),
                ArgSpec::opt_value("arg2").help("Argument 2").short("b"),
                ArgSpec::opt_value("arg3").help("Argument 3").short("c"),
            ];
            ArgParser::new(ARG_SPECS)
        };
        let cases = [
            ("cmd", ""),
            (r#"cmd -a value"#, "arg1=[value]"),
            (r#"cmd -b value"#, "arg2=[value]"),
            (r#"cmd -a value_a -b value_b"#, "arg1=[value_a] arg2=[value_b]"),
            (r#"cmd --arg1 value_a --arg2 value_b"#, "arg1=[value_a] arg2=[value_b]"),
            (r#"cmd --arg1=value_a --arg2=value_b"#, "arg1=[value_a] arg2=[value_b]"),
            (r#"cmd --arg1="value_a" --arg2="value_b""#, "arg1=[value_a] arg2=[value_b]"),
            (r#"cmd --arg1="value    a" --arg2="value  b""#, "arg1=[value    a] arg2=[value  b]"),
            (r#"cmd --arg3 value_c"#, "arg3=[value_c]"),
        ];
        do_test(&cases, &arg_parser);
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::arg("arg1").help("Argument 1"),
                ArgSpec::arg("arg2").help("Argument 2"),
            ];
            ArgParser::new(ARG_SPECS)
        };
        let cases = [
            ("cmd", "Error: MissingArgument"),
            (r#"cmd value-1"#, "Error: MissingArgument"),
            (r#"cmd value-1 value-2"#, "arg1=[value-1] arg2=[value-2]"),
        ];
        do_test(&cases, &arg_parser);
        //-----------------------------------------------------------------------------------------
        let arg_parser = {
            const ARG_SPECS: &[ArgSpec] = &[
                ArgSpec::arg("arg1").help("Argument 1"),
                ArgSpec::arg("arg2").zero_or_one().help("Argument 2"),
            ];
            ArgParser::new(ARG_SPECS)
        };
        let cases = [
            ("cmd", "Error: MissingArgument"),
            (r#"cmd value-1"#, "arg1=[value-1]"),
            (r#"cmd value-1 value-2"#, "arg1=[value-1] arg2=[value-2]"),
        ];
        do_test(&cases, &arg_parser);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_print_help_std() {
        let arg_parser = ArgParser::new(&[]);
        let mut output = std::vec::Vec::new();

        arg_parser.print_help_std(&mut output).unwrap();

        assert_eq!(output, b"Usage: ...");
    }
}
