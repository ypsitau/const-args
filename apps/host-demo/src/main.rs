use const_args::{ArgParser, ArgSpec, ArgSpecBuilder};
use std::env;

fn main() {
    let arg_parser = {
        const ARG_SPECS: &[ArgSpec] = &[
            ArgSpecBuilder::opt_flag("flag1").short("f").build(),
            ArgSpecBuilder::opt_flag("flag2").short("g").build(),
            ArgSpecBuilder::opt_value("value1").short("v").build(),
            ArgSpecBuilder::opt_value("value2").short("w").build(),
            ArgSpecBuilder::arg("arg1").build(),
            ArgSpecBuilder::arg("arg2").build(),
        ];
        ArgParser::new(ARG_SPECS)
    };
    let args: Vec<_> = env::args().collect();
    if let Err(err) = arg_parser.parse(args.iter().map(String::as_str), |arg_spec, value| {
        match arg_spec.name() {
            "flag1" => println!("flag1: {}", value),
            "flag2" => println!("flag2: {}", value),
            "value1" => println!("value1: {}", value),
            "value2" => println!("value2: {}", value),
            "arg1" => println!("arg1: {}", value),
            "arg2" => println!("arg2: {}", value),
            _ => (),
        }
    }) {
        println!("Error parsing arguments: {:?}", err);
    }
}
