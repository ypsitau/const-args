use core::future::Future;

use crate::{ArgSpec, CommandSpec};

//-----------------------------------------------------------------------------
// ArgPrinter
//-----------------------------------------------------------------------------
pub trait ArgPrinter {
    type Error;

    fn about(
        &mut self,
        command_spec: &CommandSpec,
        proceeded: &mut bool,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if !command_spec.long_about.is_empty() {
                if *proceeded {
                    self.newline().await?;
                }
                self.text(command_spec.long_about).await?;
                if !command_spec.long_about.ends_with('\n') {
                    self.newline().await?;
                }
                *proceeded = true;
            } else if !command_spec.about.is_empty() {
                if *proceeded {
                    self.newline().await?;
                }
                self.text(command_spec.about).await?;
                if !command_spec.about.ends_with('\n') {
                    self.newline().await?;
                }
                *proceeded = true;
            }
            Ok(())
        }
    }

    fn usage(
        &mut self,
        command_spec: &CommandSpec,
        proceeded: &mut bool,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if command_spec.name.is_empty() {
                return Ok(());
            }
            if *proceeded {
                self.newline().await?;
            }
            self.text("Usage: ").await?;
            self.command_name(command_spec.name).await?;
            let has_options = command_spec
                .arg_specs
                .iter()
                .any(|arg_spec| arg_spec.is_option());
            if has_options {
                self.text(" [OPTIONS]").await?;
            }
            for arg_spec in command_spec
                .arg_specs
                .iter()
                .filter(|arg_spec| arg_spec.is_positional())
            {
                self.text(" ").await?;
                if arg_spec.value_names.is_empty() {
                    self.text(if arg_spec.value_name.is_empty() {
                        arg_spec.name
                    } else {
                        arg_spec.value_name
                    })
                    .await?;
                } else {
                    self.arg_spec_value_names(arg_spec).await?;
                }
            }
            self.newline().await?;
            *proceeded = true;
            Ok(())
        }
    }

    fn arguments(
        &mut self,
        command_spec: &CommandSpec,
        proceeded: &mut bool,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            let has_positionals = command_spec
                .arg_specs
                .iter()
                .any(|arg_spec| arg_spec.is_positional());
            if !has_positionals {
                return Ok(());
            }
            if *proceeded {
                self.newline().await?;
            }
            self.heading("Arguments").await?;
            let max_name_len = command_spec
                .arg_specs
                .iter()
                .filter(|arg_spec| arg_spec.is_positional())
                .map(|arg_spec| arg_spec.positional_name_width())
                .max()
                .unwrap_or(0);
            for arg_spec in command_spec
                .arg_specs
                .iter()
                .filter(|arg_spec| arg_spec.is_positional())
            {
                self.begin_entry().await?;
                self.arg_spec_positional(arg_spec, max_name_len).await?;
                self.end_entry().await?;
            }
            *proceeded = true;
            Ok(())
        }
    }

    fn subcommands(
        &mut self,
        command_spec: &CommandSpec,
        proceeded: &mut bool,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            let subcommand_specs = command_spec.get_subcommand_specs();
            if subcommand_specs.is_empty() {
                return Ok(());
            }
            if *proceeded {
                self.newline().await?;
            }
            self.heading("Commands").await?;
            let max_name_len = subcommand_specs
                .iter()
                .map(|subcommand_spec| subcommand_spec.get_name().len())
                .max()
                .unwrap_or(0);
            for subcommand_spec in subcommand_specs {
                self.begin_entry().await?;
                let name = subcommand_spec.get_name();
                self.text(name).await?;
                let about = if subcommand_spec.get_about().is_empty() {
                    subcommand_spec.get_long_about()
                } else {
                    subcommand_spec.get_about()
                };
                if !about.is_empty() {
                    self.padding(max_name_len - name.len() + 2).await?;
                    self.text(about).await?;
                }
                self.end_entry().await?;
            }
            *proceeded = true;
            Ok(())
        }
    }

    fn options(
        &mut self,
        command_spec: &CommandSpec,
        proceeded: &mut bool,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            let has_opt_short = command_spec
                .arg_specs
                .iter()
                .any(|arg_spec| arg_spec.has_opt_short());
            let has_opt_long = command_spec
                .arg_specs
                .iter()
                .any(|arg_spec| arg_spec.has_opt_long());
            if !(has_opt_short || has_opt_long) {
                return Ok(());
            }
            if *proceeded {
                self.newline().await?;
            }
            self.heading("Options").await?;
            let max_long_len = command_spec
                .arg_specs
                .iter()
                .map(|arg_spec| arg_spec.long.len())
                .max()
                .unwrap_or(0);
            let max_value_name_len = command_spec
                .arg_specs
                .iter()
                .filter(|arg_spec| arg_spec.is_opt_value())
                .map(|arg_spec| arg_spec.option_value_name_width())
                .max()
                .unwrap_or(0);
            for arg_spec in command_spec
                .arg_specs
                .iter()
                .filter(|arg_spec| arg_spec.is_option())
            {
                self.begin_entry().await?;
                self.arg_spec_option(arg_spec, has_opt_short, max_long_len, max_value_name_len)
                    .await?;
                self.end_entry().await?;
            }
            *proceeded = true;
            Ok(())
        }
    }

    fn text(&mut self, text: &str) -> impl Future<Output = Result<(), Self::Error>>;

    fn newline(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text("\n").await }
    }

    fn heading(&mut self, title: &str) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            self.text(title).await?;
            self.text(":").await?;
            self.newline().await
        }
    }

    fn command_name(&mut self, name: &str) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text(name).await }
    }

    fn begin_entry(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.text("  ").await }
    }

    fn arg_spec_positional(
        &mut self,
        arg_spec: &ArgSpec,
        max_name_len: usize,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if arg_spec.value_names.is_empty() {
                self.text(if arg_spec.value_name.is_empty() {
                    arg_spec.name
                } else {
                    arg_spec.value_name
                })
                .await?;
            } else {
                self.arg_spec_value_names(arg_spec).await?;
            }
            self.padding(max_name_len - arg_spec.positional_name_width() + 2)
                .await?;
            if !arg_spec.help.is_empty() {
                self.text(arg_spec.help).await?;
            }
            if !arg_spec.possible_values.is_empty() {
                if !arg_spec.help.is_empty() {
                    self.text("  ").await?;
                }
                self.arg_spec_possible_values(arg_spec).await?;
            }
            Ok(())
        }
    }

    fn arg_spec_option(
        &mut self,
        arg_spec: &ArgSpec,
        has_opt_short: bool,
        max_long_len: usize,
        max_value_name_len: usize,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            if !has_opt_short {
                // No short option to display, so we skip this part.
            } else if let Some(short) = arg_spec.short {
                self.text("-").await?;
                let mut buf = [0; 4];
                self.text(short.encode_utf8(&mut buf)).await?;
            } else {
                self.text("   ").await?;
            }
            let padding_len = if arg_spec.long.is_empty() {
                3 + max_long_len
            } else {
                if arg_spec.short.is_none() {
                    self.text("  --").await?;
                } else {
                    self.text(", --").await?;
                }
                self.text(arg_spec.long).await?;
                max_long_len - arg_spec.long.len()
            };
            let padding_len = padding_len + if arg_spec.is_opt_value() {
                self.text(" ").await?;
                if arg_spec.value_names.is_empty() {
                    self.text("<").await?;
                    self.text(arg_spec.value_name).await?;
                    self.text(">").await?;
                } else {
                    self.arg_spec_value_names(arg_spec).await?;
                }
                max_value_name_len - arg_spec.option_value_name_width()
            } else {
                2 + max_value_name_len + 1
            };
            if !arg_spec.help.is_empty() || !arg_spec.possible_values.is_empty() {
                self.padding(padding_len + 2).await?;
                self.text(arg_spec.help).await?;
            }
            if !arg_spec.possible_values.is_empty() {
                if !arg_spec.help.is_empty() {
                    self.text("  ").await?;
                }
                self.arg_spec_possible_values(arg_spec).await?;
            }
            Ok(())
        }
    }

    fn arg_spec_value_names(
        &mut self,
        arg_spec: &ArgSpec,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            for (index, name) in arg_spec.value_names.iter().enumerate() {
                if index > 0 {
                    self.text(" ").await?;
                }
                self.text("<").await?;
                self.text(name).await?;
                self.text(">").await?;
            }
            Ok(())
        }
    }

    fn arg_spec_possible_values(
        &mut self,
        arg_spec: &ArgSpec,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            self.text("[possible values: ").await?;
            for (index, value) in arg_spec.possible_values.iter().enumerate() {
                if index > 0 {
                    self.text(", ").await?;
                }
                self.text(value).await?;
            }
            self.text("]").await
        }
    }

    fn end_entry(&mut self) -> impl Future<Output = Result<(), Self::Error>> {
        async move { self.newline().await }
    }

    fn padding(&mut self, len: usize) -> impl Future<Output = Result<(), Self::Error>> {
        async move {
            for _ in 0..len {
                self.text(" ").await?;
            }
            Ok(())
        }
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterAsync
//-----------------------------------------------------------------------------
/// Wraps an asynchronous writer for use as an [`ArgPrinter`].
pub struct ArgPrinterAsync<W> {
    writer: W,
}

impl<W> ArgPrinterAsync<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W> ArgPrinter for ArgPrinterAsync<W>
where
    W: embedded_io_async::Write,
{
    type Error = W::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes()).await
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterBlocking
//-----------------------------------------------------------------------------
pub struct ArgPrinterBlocking<W> {
    writer: W,
}

impl<W> ArgPrinterBlocking<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W> ArgPrinter for ArgPrinterBlocking<W>
where
    W: embedded_io::Write,
{
    type Error = W::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes())
    }
}

//-----------------------------------------------------------------------------
// ArgPrinterStd
//-----------------------------------------------------------------------------
#[cfg(feature = "std")]
pub struct ArgPrinterStd<W> {
    writer: W,
}

#[cfg(feature = "std")]
impl<W> ArgPrinterStd<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

#[cfg(feature = "std")]
impl<W> ArgPrinter for ArgPrinterStd<W>
where
    W: std::io::Write,
{
    type Error = std::io::Error;

    async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_all(text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::{rc::Rc, string::String};
    use core::{cell::RefCell, convert::Infallible};

    struct Printer(Rc<RefCell<String>>);

    impl ArgPrinter for Printer {
        type Error = Infallible;

        fn text(&mut self, text: &str) -> impl Future<Output = Result<(), Self::Error>> {
            self.0.borrow_mut().push_str(text);
            core::future::ready(Ok(()))
        }
    }

    #[test]
    fn default_emitter_methods_are_lazy_and_support_non_send_implementations() {
        let output = Rc::new(RefCell::new(String::new()));
        let mut printer = Printer(output.clone());
        let future = printer.heading("Usage");
        assert!(output.borrow().is_empty());
        embassy_futures::block_on(future).unwrap();
        assert_eq!(&*output.borrow(), "Usage:\n");
    }
}
