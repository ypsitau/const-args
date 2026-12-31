use const_args::Parser;
use std::env;

/// Test program for const-args derive functionality
#[derive(Debug, Parser)]
#[command()]
#[allow(dead_code)]
struct Args<'a> {
    #[arg(short = 'h', long, action = help)]
    help: bool,
    #[arg(short = 'v', long, action = version)]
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
    let Some(parsed) = Args::parse_or_print_std(args.iter().map(String::as_str),
        &mut std::io::stderr()).unwrap() else { return; };
    let cmd_name = args.first().map_or("", String::as_str);
    println!("cmd_name: {:?}", cmd_name);
    println!("{:?}", parsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_std_handler_is_available_to_consumers() {
        let args = Args::try_parse_from(["app", "--version"]).unwrap();
        let mut output = Vec::new();
        assert!(args.handle_help_std(&mut output).unwrap());
        assert_eq!(
            output,
            concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
        );
    }
}
