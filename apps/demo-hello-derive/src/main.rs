use const_args::Parser;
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
    #[arg(help = "Argument 1")]
    arg1: Option<&'a str>,
    #[arg(help = "Argument 2")]
    arg2: Option<&'a str>,
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let parsed = Args::try_parse_from(args.iter().map(String::as_str))
        .unwrap_or_else(|err| panic!("Error parsing arguments: {}", err));

    if parsed.help {
        Args::command().print_help_std(&mut std::io::stderr()).unwrap();
        return;
    }

    let cmd_name = args.first().map_or("", String::as_str);
    println!("cmd_name: {:?}", cmd_name);
    println!("{:?}", parsed);
}
