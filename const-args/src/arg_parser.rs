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

    #[error("Unknown subcommand")]
    UnknownSubcommand,

    #[error("Duplicate argument")]
    DuplicateArgument,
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
    pub short: Option<char>,
    pub help: &'static str,
    pub long_help: &'static str,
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
            short: None,
            help: "",
            long_help: "",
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
            short: None,
            help: "",
            long_help: "",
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
            short: None,
            help: "",
            long_help: "",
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
            short: None,
            help: "",
            long_help: "",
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
// ArgParserSpec
//-----------------------------------------------------------------------------
pub struct ArgParserSpec {
    arg_specs: &'static [ArgSpec],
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

    fn next_positional_arg_spec(&self, i_arg_spec: &mut usize) -> Option<&ArgSpec> {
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

    pub async fn print_help<W: embedded_io_async::Write>(&self, writer: &mut W) -> Result<(), W::Error> {
        let arg_specs = &self.arg_parser_spec.arg_specs;
        let max_long_len = arg_specs.iter().map(|arg_spec| { arg_spec.long.len() }).max().unwrap_or(0);
        for arg_spec in arg_specs.iter() {
            if arg_spec.is_positional() { continue; }
            if let Some(short) = arg_spec.short {
                writer.write(b"-").await?;
                let mut buf = [0; 4];
                writer.write(short.encode_utf8(&mut buf).as_bytes()).await?;
            } else {
                writer.write(b"   ").await?;
            }
            let padding_len = if arg_spec.long.is_empty() {
                4 + max_long_len
            } else {
                if arg_spec.short.is_none() {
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
// ParseState
//-----------------------------------------------------------------------------
struct ParseState<'p> {
    parser: &'p ArgParser,
    expecting_value: Option<&'static ArgSpec>,
    positional: usize,
    skip_finish: bool,
}

impl<'p> ParseState<'p> {
    fn new(parser: &'p ArgParser) -> Self {
        Self { parser, expecting_value: None, positional: usize::MAX, skip_finish: false }
    }

    fn consume<'a>(&mut self, arg: &'a str, handler: &mut impl FnMut(Arg<'a>)) -> Result<bool, ArgError> {
        let arg_specs = &self.parser.arg_parser_spec.arg_specs;
        if let Some(spec) = self.expecting_value.take() {
            if arg.starts_with('-') {
                return Err(ArgError::MissingOptValue);
            }
            handler(Arg::OptValue(spec.name, crate::unquote(arg)));
            self.skip_finish = spec.break_parsing;
            return Ok(spec.break_parsing);
        }

        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (long, None),
            };
            let spec = arg_specs.iter().find(|spec| {
                !spec.long.is_empty() &&
                    if spec.long == "_" { spec.name == name } else { spec.long == name }
            }).ok_or(ArgError::UnknownOption)?;
            if spec.is_opt_value() {
                if let Some(value) = value {
                    handler(Arg::OptValue(spec.name, crate::unquote(value)));
                    self.skip_finish = spec.break_parsing;
                    return Ok(spec.break_parsing);
                }
                self.expecting_value = Some(spec);
            } else if value.is_none() {
                handler(Arg::OptFlag(spec.name));
                self.skip_finish = spec.break_parsing;
                return Ok(spec.break_parsing);
            } else {
                return Err(ArgError::UnexpectedOptValue);
            }
        } else if let Some(short) = arg.strip_prefix('-') {
            let mut chars = short.chars();
            let short = match (chars.next(), chars.next()) {
                (Some(short), None) => short,
                _ => return Err(ArgError::UnknownOption),
            };
            let spec = arg_specs.iter().find(|spec| spec.short == Some(short))
                .ok_or(ArgError::UnknownOption)?;
            if spec.is_opt_value() {
                self.expecting_value = Some(spec);
            } else {
                handler(Arg::OptFlag(spec.name));
                self.skip_finish = spec.break_parsing;
                return Ok(spec.break_parsing);
            }
        } else if let Some(spec) = self.parser.next_positional_arg_spec(&mut self.positional) {
            let value = crate::unquote(arg);
            if spec.as_sub_command {
                handler(Arg::SubCommand(value));
                return Ok(true);
            }
            handler(Arg::Positional(spec.name, value));
            self.skip_finish = spec.break_parsing;
            return Ok(spec.break_parsing);
        } else {
            return Err(ArgError::UnexpectedOptValue);
        }
        Ok(false)
    }

    fn finish(&mut self) -> Result<(), ArgError> {
        if self.skip_finish { return Ok(()); }
        if self.expecting_value.is_some() {
            return Err(ArgError::MissingOptValue);
        }
        if let Some(spec) = self.parser.next_positional_arg_spec(&mut self.positional) {
            if spec.is_required() { return Err(ArgError::MissingArgument); }
        }
        Ok(())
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
                ArgSpec::opt_flag("arg1").help("Argument 1").short('a'),
                ArgSpec::opt_flag("arg2").help("Argument 2").short('b'),
            ];
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS)
                .name("cmd").author("Author").version("1.0.0")
                .about("Short description").long_about("long_about");
            ArgParser::new(&ARG_PARSER_SPEC, Default::default())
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
                ArgSpec::opt_value("arg1").help("Argument 1").short('a'),
                ArgSpec::opt_value("arg2").help("Argument 2").short('b'),
                ArgSpec::opt_value("arg3").help("Argument 3").short('c'),
            ];
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
            ArgParser::new(&ARG_PARSER_SPEC, Default::default())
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
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
            ArgParser::new(&ARG_PARSER_SPEC, Default::default())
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
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
            ArgParser::new(&ARG_PARSER_SPEC, Default::default())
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
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
            ArgParser::new(&ARG_PARSER_SPEC, Default::default())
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
            const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
            ArgParser::new(&ARG_PARSER_SPEC, ArgConfig::new().skip_command())
        };
        assert_eq!(eval_parser(&arg_parser, &mut args), "sub-flag=true sub-opt=[value] sub-arg1=[value1] sub-arg2=[value2]");
    }

    #[test]
    fn short_options_match_exactly_one_character() {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_flag("ascii").short('a'),
            ArgSpec::opt_value("unicode").short('\u{1f980}'),
            ArgSpec::opt_flag("no-short"),
        ];
        const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
        let parser = ArgParser::new(&ARG_PARSER_SPEC, ArgConfig::new());
        let mut found = false;
        parser.parse(["cmd", "-a", "-\u{1f980}", "value"], |arg| {
            if matches!(arg, Arg::OptValue("unicode", "value")) { found = true; }
        }).unwrap();
        assert!(found);
        for arg in ["-", "-ab", "-\u{1f980}a"] {
            assert_eq!(parser.parse(["cmd", arg], |_| {}), Err(ArgError::UnknownOption));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_print_help_std() {
        const ARG_SPECS: &[ArgSpec] = &[ArgSpec::opt_flag("flag")];
        const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
        let arg_parser = ArgParser::new(&ARG_PARSER_SPEC, Default::default());
        let mut output = std::vec::Vec::new();

        arg_parser.print_help_std(&mut output).unwrap();

        assert_eq!(output, b"     --flag\n");
    }

    #[cfg(feature = "std")]
    #[test]
    fn print_help_displays_unicode_short_option() {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_flag("flag").short('\u{1f980}').help("Flag"),
            ArgSpec::opt_flag("plain"),
        ];
        const ARG_PARSER_SPEC: ArgParserSpec = ArgParserSpec::new(ARG_SPECS);
        let parser = ArgParser::new(&ARG_PARSER_SPEC, ArgConfig::new());
        let mut output = std::vec::Vec::new();
        parser.print_help_std(&mut output).unwrap();
        assert_eq!(output, "-\u{1f980}, --flag   Flag\n     --plain\n".as_bytes());
    }
}
