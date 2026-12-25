use const_args::{Arg, ArgConfig, ArgParser, ArgSpec, CommandSpec};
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
        subcmd_name: &'a str,
        args_sub: Option<ArgsSub<'a>>,
    }
    #[derive(Debug)]
    #[allow(dead_code)]
    enum ArgsSub<'a> {
        Add {
            aflag1: bool,
            aflag2: bool,
            avalue1: Option<&'a str>,
            avalue2: Option<&'a str>,
        },
        Remove {
            rflag1: bool,
            rflag2: bool,
            rvalue1: Option<&'a str>,
            rvalue2: Option<&'a str>,
        },
    }
    impl<'a> Args<'a> {
        fn parse(iter: impl IntoIterator<Item = &'a str>) -> Self {
            let mut iter = iter.into_iter();
            let mut args = Self {
                cmd_name: "",
                help: false,
                flag1: false,
                flag2: false,
                value1: None,
                value2: None,
                subcmd_name: "",
                args_sub: None,
            };
            let arg_parser = {
                const ARG_SPECS: &[ArgSpec] = &[
                    ArgSpec::opt_flag("help")
                        .short('h')
                        .help("Show help")
                        .break_parsing(),
                    ArgSpec::opt_flag("flag1").short('f').help("Flag 1"),
                    ArgSpec::opt_flag("flag2").short('g').help("Flag 2"),
                    ArgSpec::opt_value("value1").short('v').help("Value 1"),
                    ArgSpec::opt_value("value2").short('w').help("Value 2"),
                    ArgSpec::sub_command().optional().help("Subcommand name"),
                ];
                const ARG_PARSER_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
                ArgParser::new(&ARG_PARSER_SPEC, Default::default())
            };
            if let Err(err) = arg_parser.parse(&mut iter, |arg| match arg {
                Arg::Command(name) => args.cmd_name = name,
                Arg::SubCommand(name) => args.subcmd_name = name,
                Arg::OptFlag("help") => args.help = true,
                Arg::OptFlag("flag1") => args.flag1 = true,
                Arg::OptFlag("flag2") => args.flag2 = true,
                Arg::OptValue("value1", value) => args.value1 = Some(value),
                Arg::OptValue("value2", value) => args.value2 = Some(value),
                _ => (),
            }) {
                panic!("Error parsing arguments: {}", err);
            }
            if args.help {
                arg_parser.print_help_std(&mut std::io::stderr()).unwrap();
                std::process::exit(0);
            }
            match args.subcmd_name {
                "add" => {
                    let arg_parser = {
                        const ARG_SPECS: &[ArgSpec] = &[
                            ArgSpec::opt_flag("help")
                                .short('h')
                                .help("Show help")
                                .break_parsing(),
                            ArgSpec::opt_flag("aflag1").short('f').help("Flag 1"),
                            ArgSpec::opt_flag("aflag2").short('g').help("Flag 2"),
                            ArgSpec::opt_value("avalue1").short('v').help("Value 1"),
                            ArgSpec::opt_value("avalue2").short('w').help("Value 2"),
                        ];
                        const ARG_PARSER_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
                        ArgParser::new(&ARG_PARSER_SPEC, ArgConfig::new().skip_command())
                    };
                    struct Work<'a> {
                        help: bool,
                        aflag1: bool,
                        aflag2: bool,
                        avalue1: Option<&'a str>,
                        avalue2: Option<&'a str>,
                    }
                    let mut work = Work {
                        help: false,
                        aflag1: false,
                        aflag2: false,
                        avalue1: None,
                        avalue2: None,
                    };
                    if let Err(err) = arg_parser.parse(&mut iter, |arg| match arg {
                        Arg::OptFlag("help") => work.help = true,
                        Arg::OptFlag("aflag1") => work.aflag1 = true,
                        Arg::OptFlag("aflag2") => work.aflag2 = true,
                        Arg::OptValue("avalue1", value) => work.avalue1 = Some(value),
                        Arg::OptValue("avalue2", value) => work.avalue2 = Some(value),
                        _ => (),
                    }) {
                        panic!("Error parsing subcommand arguments: {}", err);
                    }
                    if work.help {
                        arg_parser.print_help_std(&mut std::io::stderr()).unwrap();
                        std::process::exit(0);
                    }
                    args.args_sub = Some(ArgsSub::Add {
                        aflag1: work.aflag1,
                        aflag2: work.aflag2,
                        avalue1: work.avalue1,
                        avalue2: work.avalue2,
                    });
                }
                "remove" => {
                    let arg_parser = {
                        const ARG_SPECS: &[ArgSpec] = &[
                            ArgSpec::opt_flag("help")
                                .short('h')
                                .help("Show help")
                                .break_parsing(),
                            ArgSpec::opt_flag("rflag1").short('f').help("Flag 1"),
                            ArgSpec::opt_flag("rflag2").short('g').help("Flag 2"),
                            ArgSpec::opt_value("rvalue1").short('v').help("Value 1"),
                            ArgSpec::opt_value("rvalue2").short('w').help("Value 2"),
                        ];
                        const ARG_PARSER_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
                        ArgParser::new(&ARG_PARSER_SPEC, ArgConfig::new().skip_command())
                    };
                    struct Work<'a> {
                        help: bool,
                        rflag1: bool,
                        rflag2: bool,
                        rvalue1: Option<&'a str>,
                        rvalue2: Option<&'a str>,
                    }
                    let mut work = Work {
                        help: false,
                        rflag1: false,
                        rflag2: false,
                        rvalue1: None,
                        rvalue2: None,
                    };
                    if let Err(err) = arg_parser.parse(&mut iter, |arg| match arg {
                        Arg::OptFlag("help") => work.help = true,
                        Arg::OptFlag("rflag1") => work.rflag1 = true,
                        Arg::OptFlag("rflag2") => work.rflag2 = true,
                        Arg::OptValue("rvalue1", value) => work.rvalue1 = Some(value),
                        Arg::OptValue("rvalue2", value) => work.rvalue2 = Some(value),
                        _ => (),
                    }) {
                        panic!("Error parsing subcommand arguments: {}", err);
                    }
                    if work.help {
                        arg_parser.print_help_std(&mut std::io::stderr()).unwrap();
                        std::process::exit(0);
                    }
                    args.args_sub = Some(ArgsSub::Remove {
                        rflag1: work.rflag1,
                        rflag2: work.rflag2,
                        rvalue1: work.rvalue1,
                        rvalue2: work.rvalue2,
                    });
                }
                "" => {}
                subcmd_name => panic!("Unknown subcommand: {}", subcmd_name),
            }
            args
        }
    }
    let args: Vec<_> = env::args().collect();
    let args_parsed = Args::parse(args.iter().map(String::as_str));
    println!("{:?}", args_parsed);
}
