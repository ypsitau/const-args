#![no_std]

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
extern crate alloc;

mod args;
pub use args::*;

mod arg_parser;
pub use arg_parser::*;

mod arg_spec;
pub use arg_spec::*;

/// A fixed set of case-sensitive argument values.
pub trait ValueEnum: Sized {
    /// Accepted names, in display order.
    const POSSIBLE_VALUES: &'static [&'static str];

    /// Converts an accepted name, or returns `ArgError::InvalidValue`.
    fn from_value(value: &str) -> Result<Self, ArgError>;
}

#[cfg(feature = "derive")]
pub use const_args_derive::{Parser, Subcommand, ValueEnum};
