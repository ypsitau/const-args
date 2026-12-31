use const_args::{ArgAction, ArgError, ArgSpec, Parser, Subcommand};

#[derive(Debug, PartialEq, Parser)]
struct Cli {
    #[arg(short = 'h', long, action = ArgAction::Help)]
    help: bool,
    #[arg(long, action = ArgAction::Help)]
    more_help: bool,
    #[arg(short = 'V', long, action = ArgAction::Version)]
    version: bool,
    #[arg(long, action = ArgAction::Version)]
    full_version: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, PartialEq, Subcommand)]
enum Command {
    Run {
        #[arg(long, action = ArgAction::Help)]
        help: bool,
        #[arg(long, action = ArgAction::Help)]
        extra_help: bool,
        #[arg(long, action = ArgAction::Version)]
        version: bool,
    },
    List,
}

#[derive(Parser)]
struct NoActions {
    flag: bool,
}

#[derive(Parser)]
struct DefaultAction {
    #[arg(action = ArgAction::Help, default_value_t = true)]
    help: bool,
}

#[derive(Parser)]
#[allow(dead_code)]
struct ActionHelpText {
    #[arg(long, action = help)]
    help_default: bool,
    #[arg(long, action = version)]
    version_default: bool,
    #[arg(long, action = ArgAction::Help)]
    help_explicit_action: bool,
    #[arg(long, action = ArgAction::Version)]
    version_explicit_action: bool,
    #[arg(long, action = help, help = "Custom help")]
    help_custom: bool,
    #[arg(long, action = version, long_help = "Custom details")]
    version_custom: bool,
    #[arg(long, action = help, help = "", long_help = "")]
    empty_help: bool,
    /// Documented summary.
    ///
    /// Documented detail.
    #[arg(long, action = version)]
    documented: bool,
    #[arg(long)]
    ordinary: bool,
}

#[derive(Subcommand)]
#[allow(dead_code)]
enum ActionHelpSubcommand {
    Run {
        #[arg(long, action = help)]
        help: bool,
        #[arg(long, action = version)]
        version: bool,
    },
}

#[test]
fn action_help_text_defaults_preserve_explicit_and_documented_values() {
    struct HelpTextPrinter(alloc::vec::Vec<(&'static str, &'static str, &'static str)>);

    impl const_args::ArgPrinter for HelpTextPrinter {
        type Error = core::convert::Infallible;

        async fn text(&mut self, _: &str) -> Result<(), Self::Error> {
            Ok(())
        }

        async fn arg_spec_option(
            &mut self,
            spec: &ArgSpec,
            _: bool,
            _: usize,
            _: usize,
        ) -> Result<(), Self::Error> {
            self.0.push((spec.name, spec.help, spec.long_help));
            Ok(())
        }
    }

    let mut printer = HelpTextPrinter(alloc::vec::Vec::new());
    ActionHelpText::command()
        .command_spec
        .print_help_blocking(&mut printer)
        .unwrap();
    assert_eq!(
        printer.0,
        [
            ("help_default", "Show help", "Show help"),
            ("version_default", "Show version", "Show version"),
            ("help_explicit_action", "Show help", "Show help"),
            ("version_explicit_action", "Show version", "Show version"),
            ("help_custom", "Custom help", "Show help"),
            ("version_custom", "Show version", "Custom details"),
            ("empty_help", "", ""),
            ("documented", "Documented summary.", "Documented summary.\n\nDocumented detail."),
            ("ordinary", "", ""),
        ]
    );

    let mut printer = HelpTextPrinter(alloc::vec::Vec::new());
    ActionHelpSubcommand::command_for("run")
        .unwrap()
        .command_spec
        .print_help_blocking(&mut printer)
        .unwrap();
    assert_eq!(
        printer.0,
        [
            ("help", "Show help", "Show help"),
            ("version", "Show version", "Show version"),
        ]
    );
}

#[derive(Parser)]
#[command(name = "actions", version = "1.2")]
struct ActionOutput {
    #[arg(long, action = help)]
    help: bool,
    #[arg(long, action = version)]
    version: bool,
}

#[derive(Parser)]
#[allow(dead_code)]
struct CommandSpecRoot {
    #[command(subcommand)]
    command: Option<CommandSpecCommand>,
}

#[derive(Subcommand)]
#[allow(dead_code)]
enum CommandSpecCommand {
    /// Run it.
    ///
    /// Run details.
    #[command(name = "execute")]
    Run {
        #[arg(long)]
        dry_run: bool,
    },
    /// List files.
    List,
}

#[test]
fn parser_command_spec_stores_subcommand_specs() {
    let specs = CommandSpecRoot::command()
        .command_spec
        .get_subcommand_specs();
    assert_eq!(specs.len(), 2);
    assert_eq!(specs[0].get_name(), "execute");
    assert_eq!(specs[0].get_about(), "Run it.");
    assert_eq!(specs[0].get_long_about(), "Run it.\n\nRun details.");
    assert_eq!(specs[0].arg_specs().len(), 1);
    assert_eq!(specs[0].arg_specs()[0].name, "dry_run");
    assert_eq!(specs[1].get_name(), "list");
    assert_eq!(specs[1].get_about(), "List files.");
    assert!(specs[1].arg_specs().is_empty());
}

#[derive(Subcommand)]
#[allow(dead_code)]
enum SharedSpecs<'a> {
    First {
        #[arg(long)]
        first: bool,
    },
    Second {
        #[arg(long)]
        second: &'a str,
    },
    Empty,
}

#[test]
fn subcommand_commands_share_their_argument_specs() {
    struct SpecPrinter(alloc::vec::Vec<*const ArgSpec>);

    impl const_args::ArgPrinter for SpecPrinter {
        type Error = core::convert::Infallible;

        async fn text(&mut self, _: &str) -> Result<(), Self::Error> {
            Ok(())
        }

        async fn arg_spec_option(
            &mut self,
            spec: &ArgSpec,
            _: bool,
            _: usize,
            _: usize,
        ) -> Result<(), Self::Error> {
            self.0.push(spec);
            Ok(())
        }
    }

    let specs = SharedSpecs::__const_args_subcommand_specs();
    for (index, name, variant) in [
        (0, "first", SharedSpecs::First { first: false }),
        (1, "second", SharedSpecs::Second { second: "value" }),
        (2, "empty", SharedSpecs::Empty),
    ] {
        for command in [
            variant.__const_args_command(),
            SharedSpecs::command_for(name).unwrap(),
        ] {
            let mut printer = SpecPrinter(alloc::vec::Vec::new());
            command
                .command_spec
                .print_help_blocking(&mut printer)
                .unwrap();
            let expected: alloc::vec::Vec<*const ArgSpec> = specs[index]
                .arg_specs()
                .iter()
                .map(core::ptr::from_ref)
                .collect();
            assert_eq!(printer.0, expected);
        }
    }
}

#[test]
fn generated_embedded_handlers_print_requested_action() {
    for (args, expected) in [
        (&["app"][..], None),
        (&["app", "--help"][..], Some("help")),
        (&["app", "--version"][..], Some("version")),
        (&["app", "--help", "--version"][..], Some("help")),
    ] {
        let cli = ActionOutput::try_parse_from(args.iter().copied()).unwrap();

        let mut async_buffer = [0; 256];
        let mut async_writer = &mut async_buffer[..];
        let handled = embassy_futures::block_on(cli.handle_help_async(&mut async_writer)).unwrap();
        let async_written = 256 - async_writer.len();
        assert_eq!(handled, expected.is_some());

        let mut blocking_buffer = [0; 256];
        let mut blocking_writer = &mut blocking_buffer[..];
        let handled = cli.handle_help_blocking(&mut blocking_writer).unwrap();
        let blocking_written = 256 - blocking_writer.len();
        assert_eq!(handled, expected.is_some());
        assert_eq!(
            &async_buffer[..async_written],
            &blocking_buffer[..blocking_written]
        );

        let output = core::str::from_utf8(&async_buffer[..async_written]).unwrap();
        match expected {
            None => assert_eq!(output, ""),
            Some("help") => {
                assert!(output.starts_with("Usage: actions [OPTIONS]\n"));
                assert!(output.contains("--help"));
                assert!(output.contains("--version"));
            }
            Some("version") => assert_eq!(output, "actions 1.2\n"),
            _ => unreachable!(),
        }
    }

    let cli = NoActions::try_parse_from(["app"]).unwrap();
    let mut buffer = [0; 1];
    let mut writer = &mut buffer[..];
    assert!(!cli.handle_help_blocking(&mut writer).unwrap());
    assert_eq!(writer.len(), 1);
}

#[test]
fn generated_embedded_handlers_propagate_writer_errors() {
    let cli = ActionOutput::try_parse_from(["app", "--help"]).unwrap();
    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        embassy_futures::block_on(cli.handle_help_async(&mut writer)),
        Err(embedded_io::SliceWriteError::Full)
    ));

    let cli = ActionOutput::try_parse_from(["app", "--version"]).unwrap();
    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        cli.handle_help_blocking(&mut writer),
        Err(embedded_io::SliceWriteError::Full)
    ));

    let cli = Cli::try_parse_from(["app", "run", "--help"]).unwrap();
    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        embassy_futures::block_on(cli.handle_help_async(&mut writer)),
        Err(embedded_io::SliceWriteError::Full)
    ));

    let mut buffer = [0; 2];
    let mut writer = &mut buffer[..];
    assert!(matches!(
        cli.handle_help_blocking(&mut writer),
        Err(embedded_io::SliceWriteError::Full)
    ));
}

#[test]
fn generated_embedded_handlers_print_selected_subcommand_help() {
    let cli = Cli::try_parse_from(["app", "run", "--extra-help"]).unwrap();
    assert!(!cli.is_action_help());

    let mut async_buffer = [0; 256];
    let mut async_writer = &mut async_buffer[..];
    assert!(embassy_futures::block_on(cli.handle_help_async(&mut async_writer)).unwrap());
    let async_written = 256 - async_writer.len();

    let mut blocking_buffer = [0; 256];
    let mut blocking_writer = &mut blocking_buffer[..];
    assert!(cli.handle_help_blocking(&mut blocking_writer).unwrap());
    let blocking_written = 256 - blocking_writer.len();

    assert_eq!(
        &async_buffer[..async_written],
        &blocking_buffer[..blocking_written]
    );
    let output = core::str::from_utf8(&async_buffer[..async_written]).unwrap();
    assert!(output.contains("--extra-help"));
    assert!(output.contains("--version"));

    let cli = Cli::try_parse_from(["app", "list"]).unwrap();
    let mut writer = &mut [0; 1][..];
    assert!(!cli.handle_help_blocking(&mut writer).unwrap());
}

#[cfg(feature = "std")]
#[test]
fn generated_std_handler_prints_actions_and_propagates_errors() {
    extern crate std;

    for (args, expected) in [
        (&["app"][..], None),
        (&["app", "--help"][..], Some("help")),
        (&["app", "--version"][..], Some("version")),
        (&["app", "--help", "--version"][..], Some("help")),
    ] {
        let cli = ActionOutput::try_parse_from(args.iter().copied()).unwrap();
        let mut output = alloc::vec::Vec::new();
        assert_eq!(cli.handle_help_std(&mut output).unwrap(), expected.is_some());
        let output = core::str::from_utf8(&output).unwrap();
        match expected {
            None => assert_eq!(output, ""),
            Some("help") => assert!(output.starts_with("Usage: actions [OPTIONS]\n")),
            Some("version") => assert_eq!(output, "actions 1.2\n"),
            _ => unreachable!(),
        }
    }

    let cli = ActionOutput::try_parse_from(["app", "--version"]).unwrap();
    let mut buffer = [0; 2];
    let mut writer = std::io::Cursor::new(&mut buffer[..]);
    assert_eq!(
        cli.handle_help_std(&mut writer).unwrap_err().kind(),
        std::io::ErrorKind::WriteZero
    );
}

#[derive(Parser)]
struct BorrowedOutput<'a> {
    #[arg(long)]
    value: Option<&'a str>,
}

#[test]
fn parse_or_print_handles_all_outcomes_with_embedded_writers() {
    for (args, expected) in [
        (&["app"][..], None),
        (&["app", "--help"][..], Some("help")),
        (&["app", "--version"][..], Some("version")),
        (&["app", "--help", "--version"][..], Some("help")),
        (&["app", "run", "--help"][..], Some("subcommand")),
        (&["app", "--unknown"][..], Some("Unknown option\n")),
    ] {
        let mut async_buffer = [0; 1024];
        let mut async_writer = &mut async_buffer[..];
        let async_result = embassy_futures::block_on(Cli::parse_or_print_async(
            args.iter().copied(),
            &mut async_writer,
        ))
        .unwrap();
        let async_len = 1024 - async_writer.len();

        let mut blocking_buffer = [0; 1024];
        let mut blocking_writer = &mut blocking_buffer[..];
        let blocking_result =
            Cli::parse_or_print_blocking(args.iter().copied(), &mut blocking_writer).unwrap();
        let blocking_len = 1024 - blocking_writer.len();
        assert_eq!(async_result.is_some(), expected.is_none());
        assert_eq!(blocking_result.is_some(), expected.is_none());
        assert_eq!(&async_buffer[..async_len], &blocking_buffer[..blocking_len]);

        let output = core::str::from_utf8(&async_buffer[..async_len]).unwrap();
        match expected {
            None => assert_eq!(output, ""),
            Some("help") => assert!(output.contains("--more-help")),
            Some("subcommand") => assert!(output.contains("--extra-help")),
            Some("version") => assert_eq!(
                output,
                concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"), "\n")
            ),
            Some(text) => assert_eq!(output, text),
        }
    }

    let input = alloc::string::String::from("borrowed");
    let mut buffer = [0; 1];
    let mut writer = &mut buffer[..];
    let parsed =
        BorrowedOutput::parse_or_print_blocking(["app", "--value", input.as_str()], &mut writer)
            .unwrap()
            .unwrap();
    assert_eq!(parsed.value, Some(input.as_str()));
    assert_eq!(writer.len(), 1);
    let parsed = embassy_futures::block_on(BorrowedOutput::parse_or_print_async(
        ["app", "--value", input.as_str()],
        &mut writer,
    ))
    .unwrap()
    .unwrap();
    assert_eq!(parsed.value, Some(input.as_str()));
}

#[test]
fn parse_or_print_propagates_embedded_writer_errors() {
    for args in [&["app", "--help"][..], &["app", "--unknown"][..]] {
        let mut buffer = [0; 2];
        let mut writer = &mut buffer[..];
        assert!(matches!(
            embassy_futures::block_on(Cli::parse_or_print_async(args.iter().copied(), &mut writer)),
            Err(embedded_io::SliceWriteError::Full)
        ));
        let mut buffer = [0; 2];
        let mut writer = &mut buffer[..];
        assert!(matches!(
            Cli::parse_or_print_blocking(args.iter().copied(), &mut writer),
            Err(embedded_io::SliceWriteError::Full)
        ));
    }
}

#[cfg(feature = "std")]
#[test]
fn parse_or_print_std_handles_outcomes_and_writer_errors() {
    extern crate std;

    for (args, expected) in [
        (&["app"][..], None),
        (&["app", "--version"][..], Some("actions 1.2\n")),
        (&["app", "--unknown"][..], Some("Unknown option\n")),
    ] {
        let mut output = alloc::vec::Vec::new();
        let parsed = ActionOutput::parse_or_print_std(args.iter().copied(), &mut output).unwrap();
        assert_eq!(parsed.is_some(), expected.is_none());
        assert_eq!(
            core::str::from_utf8(&output).unwrap(),
            expected.unwrap_or("")
        );
    }

    let mut output = alloc::vec::Vec::new();
    let parsed = Cli::parse_or_print_std(["app", "run", "--help"], &mut output).unwrap();
    assert!(parsed.is_none());
    assert!(
        core::str::from_utf8(&output)
            .unwrap()
            .contains("--extra-help")
    );

    let input = alloc::string::String::from("borrowed");
    let parsed = BorrowedOutput::parse_or_print_std(["app", "--value", input.as_str()], &mut output)
        .unwrap()
        .unwrap();
    assert_eq!(parsed.value, Some(input.as_str()));

    for args in [&["app", "--help"][..], &["app", "--unknown"][..]] {
        let mut buffer = [0; 2];
        let mut writer = std::io::Cursor::new(&mut buffer[..]);
        assert!(matches!(
            ActionOutput::parse_or_print_std(args.iter().copied(), &mut writer),
            Err(error) if error.kind() == std::io::ErrorKind::WriteZero
        ));
    }
}

#[test]
fn parser_reports_action_field_values() {
    let mut cli = Cli::try_parse_from(["app"]).unwrap();
    assert!(!cli.is_action_help());
    assert!(!cli.is_action_version());

    cli.more_help = true;
    cli.full_version = true;
    assert!(cli.is_action_help());
    assert!(cli.is_action_version());
    cli.more_help = false;
    assert!(!cli.is_action_help());

    let cli = Cli::try_parse_from(["app", "-hV"]).unwrap();
    assert!(cli.is_action_help());
    assert!(cli.is_action_version());
    assert_eq!(
        Cli::try_parse_from(["app", "--help=value"]),
        Err(ArgError::UnexpectedOptValue("help"))
    );
    let cli = Cli::try_parse_owned_from(["app", "--more-help", "--full-version"]).unwrap();
    assert!(cli.is_action_help());
    assert!(cli.is_action_version());

    let plain = NoActions::try_parse_from(["app", "--flag"]).unwrap();
    assert!(plain.flag);
    assert!(!plain.is_action_help());
    assert!(!plain.is_action_version());
    assert!(DefaultAction::try_parse_from(["app"]).unwrap().is_action_help());
}

#[test]
fn subcommand_reports_current_variant_action_fields() {
    let cli = Cli::try_parse_from(["app", "run", "--extra-help", "--version"]).unwrap();
    assert!(!cli.is_action_help());
    assert!(!cli.is_action_version());
    let command = cli.command.unwrap();
    assert!(command.is_action_help());
    assert!(command.is_action_version());
    assert!(!Command::List.is_action_help());
    assert!(!Command::List.is_action_version());
    let command = Command::Run { help: true, extra_help: false, version: false };
    assert!(command.is_action_help());
    assert!(!command.is_action_version());
}

#[test]
fn help_and_version_are_flag_specs() {
    assert!(ArgSpec::opt_flag("help").arg_action(ArgAction::Help).is_opt_flag());
    assert!(ArgSpec::opt_flag("version").arg_action(ArgAction::Version).is_opt_flag());
}

mod action_values {
    use const_args::{Parser, Subcommand};

    #[derive(Parser)]
    struct Cli {
        #[arg(short = 'h', action = help)]
        help: bool,
        #[arg(long, action = version)]
        version: bool,
        #[command(subcommand)]
        command: Option<Command>,
    }

    #[derive(Subcommand)]
    enum Command {
        Run {
            #[arg(long, action = help)]
            help: bool,
            #[arg(long, action = version)]
            version: bool,
        },
    }

    #[test]
    fn action_values_work_without_importing_arg_action() {
        let empty = Cli::try_parse_from(["app"]).unwrap();
        assert!(!empty.is_action_help());
        assert!(!empty.is_action_version());

        let cli = Cli::try_parse_from(["app", "-h", "--version"]).unwrap();
        assert!(cli.is_action_help());
        assert!(cli.is_action_version());

        let cli = Cli::try_parse_owned_from(["app", "run", "--help", "--version"]).unwrap();
        let command = cli.command.unwrap();
        assert!(command.is_action_help());
        assert!(command.is_action_version());
    }
}
