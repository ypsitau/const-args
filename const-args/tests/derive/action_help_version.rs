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

mod shorthand {
    use const_args::{Parser, Subcommand};

    #[derive(Parser)]
    struct Cli {
        #[arg(short = 'h', action_help)]
        help: bool,
        #[arg(long, action_version)]
        version: bool,
        #[command(subcommand)]
        command: Option<Command>,
    }

    #[derive(Subcommand)]
    enum Command {
        Run {
            #[arg(long, action_help)]
            help: bool,
            #[arg(long, action_version)]
            version: bool,
        },
    }

    #[test]
    fn shorthand_actions_work_without_importing_arg_action() {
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
