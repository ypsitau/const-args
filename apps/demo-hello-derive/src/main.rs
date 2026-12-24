use const_args::Parser;
use std::env;

/// Test program for const-args derive functionality
#[derive(Debug, Parser)]
#[command()]
#[allow(dead_code)]
struct Args<'a> {
    /// Show help for the main command
    ///
    /// second line of help text
    /// third line of help text
    #[arg(short = 'h', long, action-help)]
    help: bool,
    #[arg(short = 'v', long, action-version)]
    version: bool,
    /// Flag 1
    #[arg(short = 'f', long)]
    flag1: bool,
    /// Flag 2
    #[arg(short = 'g', long)]
    flag2: bool,
    /// Value 1
    #[arg(short = 'V', long)]
    value1: Option<&'a str>,
    /// Value 2
    #[arg(short = 'w', long)]
    value2: Option<&'a str>,
    /// Argument 1
    #[arg()]
    arg1: Option<&'a str>,
    /// Argument 2
    #[arg()]
    arg2: Option<&'a str>,
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let parsed = Args::try_parse_from(args.iter().map(String::as_str))
        .unwrap_or_else(|err| panic!("Error parsing arguments: {}", err));

    if parsed.is_action_help() {
        Args::command().print_help_std(&mut std::io::stderr()).unwrap();
        return;
    }
    //if parsed.is_action_version() {
    //    Args::command().print_version_std(&mut std::io::stderr()).unwrap();
    //    return;
    //}

    let cmd_name = args.first().map_or("", String::as_str);
    println!("cmd_name: {:?}", cmd_name);
    println!("{:?}", parsed);
}
