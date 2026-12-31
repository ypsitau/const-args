use const_args::{Arg, ArgSpec, Command};
use std::env;

fn main() {
    #[derive(Debug)]
    struct Args<'a> {
        cmd_name: &'a str,
        help: bool,
        flag1: bool,
        flag2: bool,
        value1: Option<&'a str>,
        value2: Option<&'a str>,
        arg1: Option<&'a str>,
        arg2: Option<&'a str>,
    }
    impl<'a> Args<'a> {
        fn parse(iter: impl IntoIterator<Item = &'a str>) -> Self {
            let mut args = Self {
                cmd_name: "",
                help: false,
                flag1: false,
                flag2: false,
                value1: None,
                value2: None,
                arg1: None,
                arg2: None,
            };
            let command = {
                const ARG_SPECS: &[ArgSpec] = &[
                    ArgSpec::opt_flag("help")
                        .short('h')
                        .help("Show help")
                        .break_parsing(),
                    ArgSpec::opt_flag("flag1").short('f').help("Flag 1"),
                    ArgSpec::opt_flag("flag2").short('g').help("Flag 2"),
                    ArgSpec::opt_value("value1").short('v').help("Value 1"),
                    ArgSpec::opt_value("value2").short('w').help("Value 2"),
                    ArgSpec::positional("arg1").optional().help("Argument 1"),
                    ArgSpec::positional("arg2").optional().help("Argument 2"),
                ];
                const COMMAND_SPEC: const_args::CommandSpec =
                    const_args::CommandSpec::new(ARG_SPECS)
                        .name("demo-hello")
                        .version("0.1.0");
                Command::new(&COMMAND_SPEC, Default::default())
            };
            if let Err(err) = command.parse(iter, |arg| match arg {
                Arg::Command(name) => args.cmd_name = name,
                Arg::OptFlag("help") => args.help = true,
                Arg::OptFlag("flag1") => args.flag1 = true,
                Arg::OptFlag("flag2") => args.flag2 = true,
                Arg::OptValue("value1", value) => args.value1 = Some(value),
                Arg::OptValue("value2", value) => args.value2 = Some(value),
                Arg::Positional("arg1", value) => args.arg1 = Some(value),
                Arg::Positional("arg2", value) => args.arg2 = Some(value),
                _ => (),
            }) {
                err.handle_error_std(&mut std::io::stderr()).unwrap();
                std::process::exit(1);
            }
            if args.help {
                command.print_help_std(&mut std::io::stderr()).unwrap();
                std::process::exit(0);
            }
            args
        }
    }
    let args: Vec<_> = env::args().collect();
    let args_parsed = Args::parse(args.iter().map(String::as_str));
    println!("{:?}", args_parsed);
}
