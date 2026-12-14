use const_args::{ArgParser, ArgSpec};
use std::env;

fn main() {
    #[derive(Debug)]
    struct Args<'a> {
        flag1: bool,
        flag2: bool,
        value1: Option<&'a str>,
        value2: Option<&'a str>,
        arg1: Option<&'a str>,
        arg2: Option<&'a str>,
    }
    impl<'a> Args<'a> {
        fn parse(iter: impl Iterator<Item = &'a str>) -> Self {
            let mut args = Self {
                flag1: false,
                flag2: false,
                value1: None,
                value2: None,
                arg1: None,
                arg2: None,
            };
            let arg_parser = {
                const ARG_SPECS: &[ArgSpec] = &[
                    ArgSpec::opt_flag("flag1").short("f"),
                    ArgSpec::opt_flag("flag2").short("g"),
                    ArgSpec::opt_value("value1").short("v"),
                    ArgSpec::opt_value("value2").short("w"),
                    ArgSpec::arg("arg1"),
                    ArgSpec::arg("arg2"),
                ];
                ArgParser::new(ARG_SPECS)
            };
            if let Err(err) = arg_parser.parse(iter, |arg_spec, value| {
                match arg_spec.name {
                    "flag1" => args.flag1 = true,
                    "flag2" => args.flag2 = true,
                    "value1" => args.value1 = Some(value),
                    "value2" => args.value2 = Some(value),
                    "arg1" => args.arg1 = Some(value),
                    "arg2" => args.arg2 = Some(value),
                    _ => (),
                }
            }) {
                panic!("Error parsing arguments: {:?}", err);
            }
            args
        }
    }
    let args: Vec<_> = env::args().collect();
    let args_parsed = Args::parse(args.iter().map(String::as_str));
    println!("{:?}", args_parsed);
}
