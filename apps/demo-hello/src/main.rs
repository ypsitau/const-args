use const_args::{Arg, ArgParser, ArgSpec};
use std::env;

fn main() {
    #[derive(Debug)]
    struct Args<'a> {
        help: bool,
        flag1: bool,
        flag2: bool,
        value1: Option<&'a str>,
        value2: Option<&'a str>,
        arg1: Option<&'a str>,
        arg2: Option<&'a str>,
    }
    impl<'a> Args<'a> {
        fn parse(iter: &mut impl Iterator<Item = &'a str>) -> Self {
            let mut args = Self {
                help: false,
                flag1: false,
                flag2: false,
                value1: None,
                value2: None,
                arg1: None,
                arg2: None,
            };
            let arg_parser = {
                const ARG_SPECS: &[ArgSpec] = &[
                    ArgSpec::opt_flag("help").short("h").help("Show help").break_parsing(),
                    ArgSpec::opt_flag("flag1").short("f").help("Flag 1"),
                    ArgSpec::opt_flag("flag2").short("g").help("Flag 2"),
                    ArgSpec::opt_value("value1").short("v").help("Value 1"),
                    ArgSpec::opt_value("value2").short("w").help("Value 2"),
                    ArgSpec::positional("arg1").zero_or_one().help("Argument 1"),
                    ArgSpec::positional("arg2").zero_or_one().help("Argument 2"),
                ];
                ArgParser::new(ARG_SPECS, Default::default())
            };
            if let Err(err) = arg_parser.parse(iter, |arg| {
                match arg {
                    Arg::OptFlag("help") => args.help = true,
                    Arg::OptFlag("flag1") => args.flag1 = true,
                    Arg::OptFlag("flag2") => args.flag2 = true,
                    Arg::OptValue("value1", value) => args.value1 = Some(value),
                    Arg::OptValue("value2", value) => args.value2 = Some(value),
                    Arg::Positional("arg1", value) => args.arg1 = Some(value),
                    Arg::Positional("arg2", value) => args.arg2 = Some(value),
                    _ => (),
                }
            }) {
                panic!("Error parsing arguments: {}", err);
            }
            if args.help {
                arg_parser.print_help_std(&mut std::io::stderr()).unwrap();
                std::process::exit(0);
            }
            args
        }
    }
    let args: Vec<_> = env::args().collect();
    let args_parsed = Args::parse(&mut args.iter().map(String::as_str));
    println!("{:?}", args_parsed);
}
