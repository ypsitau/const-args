use const_args::{Parser, Subcommand};
use std::env;

#[derive(Debug, Parser)]
#[allow(dead_code)]
struct Args<'a> {
    /// Show help for the main command
    #[arg(short, long, action_help)]
    help: bool,
    /// Flag 1
    #[arg(short, long)]
    flag1: bool,
    /// Flag 2
    #[arg(short = 'g', long)]
    flag2: bool,
    /// Value 1
    #[arg(short = 'v', long)]
    value1: Option<&'a str>,
    /// Value 2
    #[arg(short = 'w', long)]
    value2: Option<&'a str>,
    /// Subcommand to execute
    #[command(subcommand)]
    subcmd: Option<Subcmd<'a>>,
}

#[derive(Debug, Subcommand)]
#[allow(dead_code)]
enum Subcmd<'a> {
    Add {
        /// Show help for the add subcommand
        #[arg(short = 'h', long, action_help)]
        help: bool,
        /// Flag 1 for the add subcommand
        #[arg(short = 'f', long)]
        aflag1: bool,
        /// Flag 2 for the add subcommand
        #[arg(short = 'g', long)]
        aflag2: bool,
        /// Value 1 for the add subcommand
        #[arg(short = 'v', long)]
        avalue1: Option<&'a str>,
        /// Value 2 for the add subcommand
        #[arg(short = 'w', long)]
        avalue2: Option<&'a str>,
    },
    Remove {
        /// Show help for the remove subcommand
        #[arg(short = 'h', long, action_help)]
        help: bool,
        /// Flag 1 for the remove subcommand
        #[arg(short = 'f', long)]
        rflag1: bool,
        /// Flag 2 for the remove subcommand
        #[arg(short = 'g', long)]
        rflag2: bool,
        /// Value 1 for the remove subcommand
        #[arg(short = 'v', long)]
        rvalue1: Option<&'a str>,
        /// Value 2 for the remove subcommand
        #[arg(short = 'w', long)]
        rvalue2: Option<&'a str>,
    },
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let parsed = Args::try_parse_from(args.iter().map(String::as_str))
        .unwrap_or_else(|err| panic!("Error parsing arguments: {}", err));

    if parsed.handle_help_std(&mut std::io::stderr()).unwrap() {
        return;
    }

    match &parsed.subcmd {
        Some(Subcmd::Add { help, aflag1: _, aflag2: _, avalue1: _, avalue2: _ }) => {
            if *help {
                Subcmd::command_for("add")
                    .expect("known subcommand")
                    .print_help_std(&mut std::io::stderr())
                    .unwrap();
                return;
            }
        }
        Some(Subcmd::Remove { help, rflag1: _, rflag2: _, rvalue1: _, rvalue2: _  }) => {
            if *help {
                Subcmd::command_for("remove")
                    .expect("known subcommand")
                    .print_help_std(&mut std::io::stderr())
                    .unwrap();
                return;
            }
        }
        _ => {}
    }

    //let subcommand_help = match &parsed.subcmd {
    //    Some(Subcmd::Add { help: true, .. }) => Some("add"),
    //    Some(Subcmd::Remove { help: true, .. }) => Some("remove"),
    //    _ => None,
    //};
    //if let Some(name) = subcommand_help {
    //    Subcmd::command_for(name)
    //        .expect("known subcommand")
    //        .print_help_std(&mut std::io::stderr())
    //        .unwrap();
    //    return;
    //}

    let cmd_name = args.first().map_or("", String::as_str);
    println!("cmd_name: {:?}", cmd_name);
    println!("{:?}", parsed);
}
