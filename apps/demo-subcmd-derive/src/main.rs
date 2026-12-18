use const_args::{Parser, Subcommand};
use std::env;

#[derive(Debug, Parser)]
#[allow(dead_code)]
struct Args<'a> {
    #[arg(short = 'h', long, help = "Show help")]
    help: bool,
    #[arg(short = 'f', long, help = "Flag 1")]
    flag1: bool,
    #[arg(short = 'g', long, help = "Flag 2")]
    flag2: bool,
    #[arg(short = 'v', long, help = "Value 1")]
    value1: Option<&'a str>,
    #[arg(short = 'w', long, help = "Value 2")]
    value2: Option<&'a str>,
    #[command(subcommand)]
    args_sub: Option<ArgsSub<'a>>,
}

#[derive(Debug, Subcommand)]
#[allow(dead_code)]
enum ArgsSub<'a> {
    Add {
        #[arg(short = 'h', long, help = "Show help")]
        help: bool,
        #[arg(short = 'f', long, help = "Flag 1")]
        aflag1: bool,
        #[arg(short = 'g', long, help = "Flag 2")]
        aflag2: bool,
        #[arg(short = 'v', long, help = "Value 1")]
        avalue1: Option<&'a str>,
        #[arg(short = 'w', long, help = "Value 2")]
        avalue2: Option<&'a str>,
    },
    Remove {
        #[arg(short = 'h', long, help = "Show help")]
        help: bool,
        #[arg(short = 'f', long, help = "Flag 1")]
        rflag1: bool,
        #[arg(short = 'g', long, help = "Flag 2")]
        rflag2: bool,
        #[arg(short = 'v', long, help = "Value 1")]
        rvalue1: Option<&'a str>,
        #[arg(short = 'w', long, help = "Value 2")]
        rvalue2: Option<&'a str>,
    },
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let parsed = Args::try_parse_from(args.iter().map(String::as_str))
        .unwrap_or_else(|err| panic!("Error parsing arguments: {}", err));

    if parsed.help {
        Args::command().print_help_std(&mut std::io::stderr()).unwrap();
        return;
    }

    let subcommand_help = match &parsed.args_sub {
        Some(ArgsSub::Add { help: true, .. }) => Some("add"),
        Some(ArgsSub::Remove { help: true, .. }) => Some("remove"),
        _ => None,
    };
    if let Some(name) = subcommand_help {
        ArgsSub::command_for(name)
            .expect("known subcommand")
            .print_help_std(&mut std::io::stderr())
            .unwrap();
        return;
    }

    let cmd_name = args.first().map_or("", String::as_str);
    println!("cmd_name: {:?}", cmd_name);
    println!("{:?}", parsed);
}
