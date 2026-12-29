#![no_std]

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
extern crate alloc;

mod arg_tokenizer;
pub use arg_tokenizer::*;

mod command;
pub use command::*;

mod command_spec;
pub use command_spec::*;

mod arg_printer;
pub use arg_printer::*;

mod arg_spec;
pub use arg_spec::*;

mod num_range;
pub use num_range::*;

#[doc(hidden)]
pub mod __private {
    pub use embedded_io;
    pub use embedded_io_async;

    #[cfg(feature = "std")]
    pub extern crate std;
}

#[cfg(feature = "std")]
#[doc(hidden)]
#[macro_export]
macro_rules! __const_args_parser_std_methods {
    () => {
        /// Prints requested help or version information, returning whether it was handled.
        pub fn handle_help_std<__ConstArgsWriter: $crate::__private::std::io::Write>(
            &self,
            writer: &mut __ConstArgsWriter,
        ) -> $crate::__private::std::io::Result<bool> {
            if self.is_action_help() {
                Self::command().print_help_std(writer)?;
                Ok(true)
            } else if self.is_action_version() {
                Self::command().print_version_std(writer)?;
                Ok(true)
            } else if let Some((command, is_help)) = self.__const_args_subcommand_action() {
                if is_help {
                    command.print_help_std(writer)?;
                } else {
                    command.print_version_std(writer)?;
                }
                Ok(true)
            } else {
                Ok(false)
            }
        }
    };
}

#[cfg(not(feature = "std"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __const_args_parser_std_methods {
    () => {};
}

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
