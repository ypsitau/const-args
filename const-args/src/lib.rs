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
