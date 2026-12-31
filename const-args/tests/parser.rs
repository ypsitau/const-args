#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use const_args::{Arg, ArgError, ArgSpec, Command, CommandSpec, ParseConfig, SubcommandSpec};

#[test]
fn test_parse() {
    fn eval_parser<'a>(
        command: &Command,
        args: impl IntoIterator<Item = &'a str>,
    ) -> alloc::string::String {
        let mut result = alloc::string::String::new();
        command
            .parse(args, |arg| {
                if !result.is_empty() {
                    result.push(' ');
                }
                match arg {
                    Arg::Command(name) => {
                        result.push_str(&alloc::format!("cmd=[{}]", name));
                    }
                    Arg::SubCommand(name) => {
                        result.push_str(&alloc::format!("subcommand=[{}]", name));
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
            })
            .unwrap_or_else(|err| {
                result.clear();
                result.push_str(&alloc::format!("Error: {:?}", err));
            });
        result
    }
    //-----------------------------------------------------------------------------------------
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_flag("arg1").help("Argument 1").short('a'),
            ArgSpec::opt_flag("arg2").help("Argument 2").short('b'),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS)
            .name("cmd")
            .author("Author")
            .version("1.0.0")
            .about("Short description")
            .long_about("long_about");
        Command::new(&COMMAND_SPEC, Default::default())
    };
    assert_eq!(eval_parser(&command, ["cmd"]), "cmd=[cmd]");
    assert_eq!(eval_parser(&command, ["cmd", "-a"]), "cmd=[cmd] arg1=true");
    assert_eq!(eval_parser(&command, ["cmd", "-b"]), "cmd=[cmd] arg2=true");
    assert_eq!(eval_parser(&command, ["cmd", "-x"]), "Error: UnknownOption");
    assert_eq!(
        eval_parser(&command, ["cmd", "--xxx"]),
        "Error: UnknownOption"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "-a", "-b"]),
        "cmd=[cmd] arg1=true arg2=true"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "--arg1", "--arg2"]),
        "cmd=[cmd] arg1=true arg2=true"
    );
    //-----------------------------------------------------------------------------------------
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_value("arg1").help("Argument 1").short('a'),
            ArgSpec::opt_value("arg2").help("Argument 2").short('b'),
            ArgSpec::opt_value("arg3").help("Argument 3").short('c'),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
        Command::new(&COMMAND_SPEC, Default::default())
    };
    assert_eq!(eval_parser(&command, ["cmd"]), "cmd=[cmd]");
    assert_eq!(
        eval_parser(&command, ["cmd", "-a", "value"]),
        "cmd=[cmd] arg1=[value]"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "-b", "value"]),
        "cmd=[cmd] arg2=[value]"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "-a", "value_a", "-b", "value_b"]),
        "cmd=[cmd] arg1=[value_a] arg2=[value_b]"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "--arg1", "value_a", "--arg2", "value_b"]),
        "cmd=[cmd] arg1=[value_a] arg2=[value_b]"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "--arg1=value_a", "--arg2=value_b"]),
        "cmd=[cmd] arg1=[value_a] arg2=[value_b]"
    );
    assert_eq!(
        eval_parser(
            &command,
            ["cmd", r#"--arg1="value_a""#, r#"--arg2="value_b""#]
        ),
        "cmd=[cmd] arg1=[value_a] arg2=[value_b]"
    );
    assert_eq!(
        eval_parser(
            &command,
            ["cmd", r#"--arg1="value    a""#, r#"--arg2="value  b""#]
        ),
        "cmd=[cmd] arg1=[value    a] arg2=[value  b]"
    );
    assert_eq!(
        eval_parser(
            &command,
            ["cmd", "--arg1", "'single quoted'", "--arg2", "\"mismatch'"]
        ),
        "cmd=[cmd] arg1=[single quoted] arg2=[\"mismatch']"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "--arg3", "value_c"]),
        "cmd=[cmd] arg3=[value_c]"
    );
    //-----------------------------------------------------------------------------------------
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::positional("arg1").help("Argument 1"),
            ArgSpec::positional("arg2").help("Argument 2"),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
        Command::new(&COMMAND_SPEC, Default::default())
    };
    assert_eq!(eval_parser(&command, ["cmd"]), "Error: MissingArgument");
    assert_eq!(
        eval_parser(&command, ["cmd", "value-1"]),
        "Error: MissingArgument"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "value-1", "value-2"]),
        "cmd=[cmd] arg1=[value-1] arg2=[value-2]"
    );
    //-----------------------------------------------------------------------------------------
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::positional("arg1").help("Argument 1"),
            ArgSpec::positional("arg2").zero_or_one().help("Argument 2"),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
        Command::new(&COMMAND_SPEC, Default::default())
    };
    assert_eq!(eval_parser(&command, ["cmd"]), "Error: MissingArgument");
    assert_eq!(
        eval_parser(&command, ["cmd", "value-1"]),
        "cmd=[cmd] arg1=[value-1]"
    );
    assert_eq!(
        eval_parser(&command, ["cmd", "value-1", "value-2"]),
        "cmd=[cmd] arg1=[value-1] arg2=[value-2]"
    );
    //-----------------------------------------------------------------------------------------
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_flag("flag").help("Optional flag"),
            ArgSpec::opt_value("opt").help("Optional value"),
            ArgSpec::subcommand().help("Sub-command"),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
        Command::new(&COMMAND_SPEC, Default::default())
    };
    let mut args = [
        "cmd",
        "--flag",
        "--opt=value",
        "add",
        "--sub-flag",
        "--sub-opt=value",
        "value1",
        "value2",
    ]
    .into_iter();
    assert_eq!(
        eval_parser(&command, &mut args),
        "cmd=[cmd] flag=true opt=[value] subcommand=[add]"
    );
    let command = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpec::opt_flag("sub-flag").help("Optional sub-flag"),
            ArgSpec::opt_value("sub-opt").help("Optional sub-value"),
            ArgSpec::positional("sub-arg1").help("Argument 1"),
            ArgSpec::positional("sub-arg2").help("Argument 2"),
        ];
        const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
        Command::new(&COMMAND_SPEC, ParseConfig::new().skip_command())
    };
    assert_eq!(
        eval_parser(&command, &mut args),
        "sub-flag=true sub-opt=[value] sub-arg1=[value1] sub-arg2=[value2]"
    );
}

#[test]
fn short_options_support_groups_and_attached_values() {
    const ARG_SPECS: &[ArgSpec] = &[
        ArgSpec::opt_flag("ascii").short('a'),
        ArgSpec::opt_flag("other").short('b'),
        ArgSpec::opt_value("unicode").short('\u{1f980}'),
    ];
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
    let parser = Command::new(&COMMAND_SPEC, ParseConfig::new());
    for input in [
        &["cmd", "-ab\u{1f980}", "value"][..],
        &["cmd", "-ab\u{1f980}value"][..],
        &["cmd", "-ab\u{1f980}=value"][..],
    ] {
        let mut events = alloc::vec::Vec::new();
        parser
            .parse(input.iter().copied(), |arg| events.push(arg))
            .unwrap();
        assert_eq!(
            events,
            [
                Arg::Command("cmd"),
                Arg::OptFlag("ascii"),
                Arg::OptFlag("other"),
                Arg::OptValue("unicode", "value"),
            ]
        );
    }
    let mut value = None;
    parser
        .parse(["cmd", "-\u{1f980}="], |arg| {
            if let Arg::OptValue(_, found) = arg {
                value = Some(found);
            }
        })
        .unwrap();
    assert_eq!(value, Some(""));
    let mut matched = 0;
    parser
        .parse_each(["cmd", "-ab\u{1f980}-42"], |arg| {
            if matches!(
                arg,
                Arg::OptFlag("ascii") | Arg::OptFlag("other") | Arg::OptValue("unicode", "-42")
            ) {
                matched += 1;
            }
        })
        .unwrap();
    assert_eq!(matched, 3);
    for arg in ["-", "-az"] {
        assert_eq!(
            parser.parse(["cmd", arg], |_| {}),
            Err(ArgError::UnknownOption)
        );
    }
    assert_eq!(
        parser.parse(["cmd", "-ab\u{1f980}"], |_| {}),
        Err(ArgError::MissingOptValue("unicode"))
    );
}

#[test]
fn option_errors_report_static_argument_names() {
    const SPECS: &[ArgSpec] = &[
        ArgSpec::opt_flag("flag_field").long("flag"),
        ArgSpec::opt_value("value_field").long("value"),
    ];
    const SPEC: CommandSpec = CommandSpec::new(SPECS);
    let parser = Command::new(&SPEC, ParseConfig::new());
    assert_eq!(
        parser.parse(["app", "--flag=bad"], |_| {}),
        Err(ArgError::UnexpectedOptValue("flag_field"))
    );
    assert_eq!(
        parser.parse_each(["app", "--value"], |_| {}),
        Err(ArgError::MissingOptValue("value_field"))
    );
    assert_eq!(
        parser.parse(["app", "--unknown"], |_| {}),
        Err(ArgError::UnknownOption)
    );
    assert_eq!(
        parser.parse(["app", "extra"], |_| {}),
        Err(ArgError::UnexpectedOptValue("<unknown>"))
    );
    assert_eq!(
        alloc::format!("{}", ArgError::InvalidValue("value_field", "bad format")),
        "Invalid argument value for value_field: bad format"
    );
}

#[test]
fn grouped_short_options_preserve_multiple_values_and_break_parsing() {
    const SPECS: &[ArgSpec] = &[
        ArgSpec::opt_flag("flag").short('f'),
        ArgSpec::opt_value("items")
            .short('i')
            .num_args(2, 3)
            .value_delimiter(','),
        ArgSpec::opt_flag("stop").short('s').break_parsing(),
    ];
    const SPEC: CommandSpec = CommandSpec::new(SPECS);
    let parser = Command::new(&SPEC, ParseConfig::new());
    let mut values = alloc::vec::Vec::new();
    parser
        .parse(["app", "-fia,b", "c"], |arg| {
            if let Arg::OptValue(_, value) = arg {
                values.push(value);
            }
        })
        .unwrap();
    assert_eq!(values, ["a", "b", "c"]);
    assert_eq!(
        parser.parse(["app", "-fi=a"], |_| {}),
        Err(ArgError::InvalidValueCount("items"))
    );
    assert_eq!(
        parser.parse(["app", "-fi=a,b,c,d"], |_| {}),
        Err(ArgError::InvalidValueCount("items"))
    );
    let mut args = ["app", "-fsx", "remaining"].into_iter();
    let mut events = alloc::vec::Vec::new();
    parser.parse(&mut args, |arg| events.push(arg)).unwrap();
    assert_eq!(
        events,
        [
            Arg::Command("app"),
            Arg::OptFlag("flag"),
            Arg::OptFlag("stop")
        ]
    );
    assert_eq!(args.next(), Some("remaining"));
}

#[test]
fn multiple_values_respect_counts_and_break_parsing() {
    const SPECS: &[ArgSpec] = &[ArgSpec::opt_value("items")
        .num_args(2, 3)
        .value_delimiter(',')
        .break_parsing()];
    const SPEC: CommandSpec = CommandSpec::new(SPECS);
    let parser = Command::new(&SPEC, ParseConfig::new());
    let mut args = ["app", "--items", "a,b", "remaining"].into_iter();
    let mut found = alloc::vec::Vec::new();
    parser
        .parse(&mut args, |arg| {
            if let Arg::OptValue(_, value) = arg {
                found.push(value);
            }
        })
        .unwrap();
    assert_eq!(found, ["a", "b"]);
    assert_eq!(args.next(), Some("remaining"));

    const POSITIONALS: &[ArgSpec] = &[ArgSpec::positional("items").num_args(2, 2)];
    const POSITIONAL_SPEC: CommandSpec = CommandSpec::new(POSITIONALS);
    let parser = Command::new(&POSITIONAL_SPEC, ParseConfig::new());
    assert_eq!(
        parser.parse(["app", "a"], |_| {}),
        Err(ArgError::InvalidValueCount("items"))
    );
    assert!(parser.parse(["app", "a", "b"], |_| {}).is_ok());
}

#[test]
fn value_names_infer_counts_and_explicit_num_args_takes_precedence() {
    const SPECS: &[ArgSpec] = &[
        ArgSpec::opt_value("pair").value_names(&["FIRST", "SECOND"]),
        ArgSpec::opt_value("before")
            .value_names(&["FIRST", "SECOND"])
            .num_args(1, 3),
        ArgSpec::opt_value("after")
            .num_args(1, 3)
            .value_names(&["FIRST", "SECOND"]),
    ];
    const SPEC: CommandSpec = CommandSpec::new(SPECS);
    let parser = Command::new(&SPEC, ParseConfig::new());
    assert_eq!(
        parser.parse(["app", "--pair", "one"], |_| {}),
        Err(ArgError::InvalidValueCount("pair"))
    );
    let mut found = alloc::vec::Vec::new();
    parser
        .parse(
            [
                "app", "--pair", "one", "two", "--before", "a", "--after", "b", "c", "d",
            ],
            |arg| {
                if let Arg::OptValue(name, value) = arg {
                    found.push((name, value));
                }
            },
        )
        .unwrap();
    assert_eq!(
        found,
        [
            ("pair", "one"),
            ("pair", "two"),
            ("before", "a"),
            ("after", "b"),
            ("after", "c"),
            ("after", "d")
        ]
    );
}

#[test]
fn async_help_writes_to_embedded_writer() {
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(&[]).name("app");
    let command = Command::new(&COMMAND_SPEC, ParseConfig::new());
    let mut buffer = [0; 32];
    let mut writer = &mut buffer[..];
    let mut printer = const_args::ArgPrinterAsync::new(&mut writer);
    embassy_futures::block_on(command.command_spec.print_help_async(&mut printer)).unwrap();
    let written = 32 - writer.len();
    assert_eq!(&buffer[..written], b"Usage: app\n");

    let mut buffer = [0; 32];
    let mut writer = &mut buffer[..];
    embassy_futures::block_on(command.print_help_async(&mut writer)).unwrap();
    let written = 32 - writer.len();
    assert_eq!(&buffer[..written], b"Usage: app\n");

    let mut short_buffer = [0; 2];
    let mut writer = &mut short_buffer[..];
    assert!(matches!(
        embassy_futures::block_on(command.print_help_async(&mut writer)),
        Err(embedded_io::SliceWriteError::Full)
    ));
}

#[test]
fn print_version_omits_empty_fields_and_propagates_errors() {
    for (name, version, expected) in [
        ("app", "1.0", "app 1.0\n"),
        ("app", "", "app\n"),
        ("", "1.0", "1.0\n"),
        ("", "", ""),
    ] {
        let spec = CommandSpec::new(&[]).name(name).version(version);

        let mut buffer = [0; 32];
        let mut writer = &mut buffer[..];
        let mut printer = const_args::ArgPrinterAsync::new(&mut writer);
        embassy_futures::block_on(spec.print_version_async(&mut printer)).unwrap();
        let written = 32 - writer.len();
        assert_eq!(&buffer[..written], expected.as_bytes());

        let mut buffer = [0; 32];
        let mut writer = &mut buffer[..];
        let mut printer = const_args::ArgPrinterBlocking::new(&mut writer);
        spec.print_version_blocking(&mut printer).unwrap();
        let written = 32 - writer.len();
        assert_eq!(&buffer[..written], expected.as_bytes());
    }

    let spec = CommandSpec::new(&[]).name("app").version("1.0");
    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    let mut printer = const_args::ArgPrinterAsync::new(&mut writer);
    assert!(matches!(
        embassy_futures::block_on(spec.print_version_async(&mut printer)),
        Err(embedded_io::SliceWriteError::Full)
    ));

    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    let mut printer = const_args::ArgPrinterBlocking::new(&mut writer);
    assert!(matches!(
        spec.print_version_blocking(&mut printer),
        Err(embedded_io::SliceWriteError::Full)
    ));
}

#[test]
fn command_print_version_to_embedded_writers() {
    const SPEC: CommandSpec = CommandSpec::new(&[]).name("app").version("1.0");
    let command = Command::new(&SPEC, ParseConfig::new());

    let mut buffer = [0; 32];
    let mut writer = &mut buffer[..];
    embassy_futures::block_on(command.print_version_async(&mut writer)).unwrap();
    let written = 32 - writer.len();
    assert_eq!(&buffer[..written], b"app 1.0\n");

    let mut buffer = [0; 32];
    let mut writer = &mut buffer[..];
    command.print_version_blocking(&mut writer).unwrap();
    let written = 32 - writer.len();
    assert_eq!(&buffer[..written], b"app 1.0\n");

    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        embassy_futures::block_on(command.print_version_async(&mut writer)),
        Err(embedded_io::SliceWriteError::Full)
    ));

    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        command.print_version_blocking(&mut writer),
        Err(embedded_io::SliceWriteError::Full)
    ));
}

#[cfg(feature = "std")]
#[test]
fn command_print_version_to_std_writer() {
    const SPEC: CommandSpec = CommandSpec::new(&[]).name("app").version("1.0");
    let command = Command::new(&SPEC, ParseConfig::new());
    let mut output = std::vec::Vec::new();
    command.print_version_std(&mut output).unwrap();
    assert_eq!(output, b"app 1.0\n");

    let mut buffer = [0; 2];
    let mut writer = std::io::Cursor::new(&mut buffer[..]);
    assert_eq!(
        command.print_version_std(&mut writer).unwrap_err().kind(),
        std::io::ErrorKind::WriteZero
    );
}

#[test]
fn print_help_blocking_writes_to_embedded_writer() {
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(&[]).name("app");
    let command = Command::new(&COMMAND_SPEC, ParseConfig::new());
    let mut buffer = [0; 32];
    let mut writer = &mut buffer[..];
    command.print_help_blocking(&mut writer).unwrap();
    let written = 32 - writer.len();
    assert_eq!(&buffer[..written], b"Usage: app\n");

    let mut short_buffer = [0; 2];
    let mut writer = &mut short_buffer[..];
    assert!(matches!(
        command.print_help_blocking(&mut writer),
        Err(embedded_io::SliceWriteError::Full)
    ));
}

#[test]
fn print_help_lists_subcommands_with_aligned_descriptions() {
    const SUBCOMMAND_SPECS: &[SubcommandSpec] = &[
        SubcommandSpec::new(&[]).name("run").about("Run the command"),
        SubcommandSpec::new(&[])
            .name("inspect")
            .long_about("Inspect details"),
    ];
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(&[]).subcommand_specs(SUBCOMMAND_SPECS);
    let mut buffer = [0; 128];
    let mut writer = &mut buffer[..];
    let mut printer = const_args::ArgPrinterAsync::new(&mut writer);

    embassy_futures::block_on(COMMAND_SPEC.print_help_async(&mut printer)).unwrap();

    let written = 128 - writer.len();
    assert_eq!(
        &buffer[..written],
        b"Commands:\n  run      Run the command\n  inspect  Inspect details\n"
    );
}

#[cfg(feature = "std")]
#[test]
fn test_print_help_std() {
    const ARG_SPECS: &[ArgSpec] = &[ArgSpec::opt_flag("flag")];
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
    let command = Command::new(&COMMAND_SPEC, Default::default());
    let mut output = std::vec::Vec::new();

    command.print_help_std(&mut output).unwrap();

    assert_eq!(output, b"Options:\n       --flag\n");
}

#[cfg(feature = "std")]
#[test]
fn print_help_displays_unicode_short_option() {
    const ARG_SPECS: &[ArgSpec] = &[
        ArgSpec::opt_flag("flag").short('\u{1f980}').help("Flag"),
        ArgSpec::opt_flag("plain"),
    ];
    const COMMAND_SPEC: CommandSpec = CommandSpec::new(ARG_SPECS);
    let parser = Command::new(&COMMAND_SPEC, ParseConfig::new());
    let mut output = std::vec::Vec::new();
    parser.print_help_std(&mut output).unwrap();
    assert_eq!(
        output,
        "Options:\n  -\u{1f980}, --flag      Flag\n       --plain\n".as_bytes()
    );
}
