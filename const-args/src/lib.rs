#![no_std]

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
extern crate alloc;

mod args;
pub use args::*;

mod command;
pub use command::*;

mod command_spec;
pub use command_spec::*;

mod arg_printer;
pub use arg_printer::*;

mod arg_spec;
pub use arg_spec::*;

/// A fixed set of case-sensitive argument values.
///
/// With the `derive` feature, other named field types must implement this trait:
///
/// ```compile_fail
/// use const_args::Parser;
///
/// struct Unsupported;
///
/// #[derive(Parser)]
/// struct Args {
///     value: Unsupported,
/// }
/// ```
pub trait ValueEnum: Sized {
    /// Accepted names, in display order.
    const POSSIBLE_VALUES: &'static [&'static str];

    /// Converts an accepted name, or returns `ArgError::InvalidValue("", reason)`.
    fn from_value(value: &str) -> Result<Self, ArgError>;
}

#[cfg(feature = "derive")]
pub use const_args_derive::{Parser, Subcommand, ValueEnum};
