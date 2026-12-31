use crate::{ArgPrinter, ArgSpec};

//-----------------------------------------------------------------------------
// SubcommandSpec
//-----------------------------------------------------------------------------
pub struct SubcommandSpec {
    pub(crate) arg_specs: &'static [ArgSpec],
    pub(crate) name: &'static str,
    pub(crate) about: &'static str,
    pub(crate) long_about: &'static str,
}

impl SubcommandSpec {
    pub const fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self {
            arg_specs,
            name: "",
            about: "",
            long_about: "",
        }
    }

    pub const fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub const fn about(mut self, about: &'static str) -> Self {
        self.about = about;
        self
    }

    pub const fn long_about(mut self, long_about: &'static str) -> Self {
        self.long_about = long_about;
        self
    }

    pub const fn arg_specs(&self) -> &'static [ArgSpec] {
        self.arg_specs
    }

    pub const fn get_name(&self) -> &'static str {
        self.name
    }

    pub const fn get_about(&self) -> &'static str {
        self.about
    }

    pub const fn get_long_about(&self) -> &'static str {
        self.long_about
    }
}

//-----------------------------------------------------------------------------
// CommandSpec
//-----------------------------------------------------------------------------
pub struct CommandSpec {
    pub(crate) arg_specs: &'static [ArgSpec],
    pub(crate) subcommand_specs: &'static [SubcommandSpec],
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    pub(crate) author: &'static str,
    pub(crate) about: &'static str,
    pub(crate) long_about: &'static str,
}

impl CommandSpec {
    pub const fn new(arg_specs: &'static [ArgSpec]) -> Self {
        Self {
            arg_specs,
            subcommand_specs: &[],
            name: "",
            version: "",
            author: "",
            about: "",
            long_about: "",
        }
    }

    pub const fn subcommand_specs(
        mut self,
        subcommand_specs: &'static [SubcommandSpec],
    ) -> Self {
        self.subcommand_specs = subcommand_specs;
        self
    }

    pub const fn get_subcommand_specs(&self) -> &'static [SubcommandSpec] {
        self.subcommand_specs
    }

    pub const fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub const fn version(mut self, version: &'static str) -> Self {
        self.version = version;
        self
    }

    pub const fn author(mut self, author: &'static str) -> Self {
        self.author = author;
        self
    }

    pub const fn about(mut self, about: &'static str) -> Self {
        self.about = about;
        self
    }

    pub const fn long_about(mut self, long_about: &'static str) -> Self {
        self.long_about = long_about;
        self
    }
}

impl CommandSpec {
    pub async fn print_help_async<Printer>(&self, printer: &mut Printer) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        let mut proceeded = false;
        printer.about(&self, &mut proceeded).await?;
        printer.usage(&self, &mut proceeded).await?;
        printer.arguments(&self, &mut proceeded).await?;
        printer.subcommands(&self, &mut proceeded).await?;
        printer.options(&self, &mut proceeded).await?;
        Ok(())
    }

    pub fn print_help_blocking<Printer>(&self, printer: &mut Printer) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        embassy_futures::block_on(self.print_help_async(printer))
    }

    /// Prints the command name and version separated by a space.
    ///
    /// Empty fields are omitted. A trailing newline is printed unless both fields are empty.
    pub async fn print_version_async<Printer>(
        &self,
        printer: &mut Printer,
    ) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        if self.name.is_empty() && self.version.is_empty() {
            return Ok(());
        }
        if !self.name.is_empty() {
            printer.command_name(self.name).await?;
        }
        if !self.version.is_empty() {
            if !self.name.is_empty() {
                printer.text(" ").await?;
            }
            printer.text(self.version).await?;
        }
        printer.newline().await
    }

    /// Prints version information synchronously.
    pub fn print_version_blocking<Printer>(
        &self,
        printer: &mut Printer,
    ) -> Result<(), Printer::Error>
    where
        Printer: ArgPrinter,
    {
        embassy_futures::block_on(self.print_version_async(printer))
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::{string::String, vec::Vec};

    #[derive(Default)]
    struct Printer {
        chunks: Vec<String>,
        fail_at: Option<usize>,
    }

    impl ArgPrinter for Printer {
        type Error = ();

        async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
            if self.fail_at == Some(self.chunks.len()) {
                return Err(());
            }
            self.chunks.push(String::from(text));
            Ok(())
        }
    }

    #[test]
    fn prints_all_errors_in_separate_chunks() {
        let cases: &[(ArgError, &[&str])] = &[
            (ArgError::UnknownOption, &["Unknown option", "\n"]),
            (
                ArgError::UnexpectedOptValue("option"),
                &["Unexpected option value: ", "option", "\n"],
            ),
            (
                ArgError::MissingOptValue("option"),
                &["Missing option value: ", "option", "\n"],
            ),
            (ArgError::MissingArgument, &["Missing argument", "\n"]),
            (ArgError::UnknownSubcommand, &["Unknown subcommand", "\n"]),
            (
                ArgError::DuplicateArgument("arg"),
                &["Duplicate argument: ", "arg", "\n"],
            ),
            (
                ArgError::ConflictingArguments("first", "second"),
                &["Conflicting arguments: ", "first", " and ", "second", "\n"],
            ),
            (
                ArgError::InvalidValue("arg", "reason"),
                &["Invalid argument value for ", "arg", ": ", "reason", "\n"],
            ),
            (
                ArgError::InvalidValueCount("arg"),
                &["Invalid number of argument values: ", "arg", "\n"],
            ),
            (
                ArgError::CapacityExceeded("arg"),
                &["Argument capacity exceeded: ", "arg", "\n"],
            ),
        ];
        let spec = CommandSpec::new(&[]);
        for (error, expected) in cases {
            let mut printer = Printer::default();
            spec.print_error_blocking(&mut printer, error).unwrap();
            assert_eq!(printer.chunks, *expected);
        }
    }

    #[test]
    fn propagates_printer_errors_without_writing_more() {
        let spec = CommandSpec::new(&[]);
        for fail_at in 0..5 {
            let mut printer = Printer {
                fail_at: Some(fail_at),
                ..Printer::default()
            };
            assert_eq!(
                spec.print_error_blocking(&mut printer, &ArgError::InvalidValue("arg", "reason")),
                Err(())
            );
            assert_eq!(printer.chunks.len(), fail_at);
        }
    }
}
