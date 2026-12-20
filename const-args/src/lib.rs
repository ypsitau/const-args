#![no_std]

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
extern crate alloc;

mod args;
pub use args::*;

mod blocking_writer;

mod arg_parser;
pub use arg_parser::*;

mod arg_parser_spec;
pub use arg_parser_spec::*;

#[cfg(feature = "derive")]
pub use const_args_derive::{Parser, Subcommand};
