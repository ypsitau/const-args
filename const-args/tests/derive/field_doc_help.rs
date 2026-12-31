use alloc::string::String;
use const_args::Parser;

#[cfg(feature = "std")]
#[derive(Debug, PartialEq, Parser)]
struct DocHelp<'a> {
    /// Enables detailed output.
    /// This additional detail is not included in help.
    /// Further details follow.
    verbose: bool,
    /// Select the output file.
    ///
    /// Uses an existing path.
    #[arg(long, help = "Explicit help takes precedence.")]
    output_file: Option<&'a str>,
    input_path: &'a str,
    #[arg(long, long_help = "Explicit long help.")]
    explicit: bool,
}

#[cfg(feature = "std")]
#[test]
fn field_doc_comments_supply_help_text() {
    let mut output = alloc::vec::Vec::new();
    DocHelp::command().print_help_std(&mut output).unwrap();
    let output = core::str::from_utf8(&output).unwrap();

    assert!(output.contains("Enables detailed output."));
    assert!(output.contains("This additional detail is not included in help."));
    assert!(output.contains("Further details follow."));
    assert!(output.contains("Explicit help takes precedence."));
    assert!(!output.contains("Explicit long help."));
    assert!(!output.contains("Uses an existing path."));
    assert!(output.contains("--output-file <OUTPUT-FILE>"), "{output}");
    assert!(output.contains("INPUT-PATH"), "{output}");

    struct LongHelpPrinter(String);

    impl const_args::ArgPrinter for LongHelpPrinter {
        type Error = core::convert::Infallible;

        async fn text(&mut self, text: &str) -> Result<(), Self::Error> {
            self.0.push_str(text);
            Ok(())
        }

        async fn arg_spec_option(
            &mut self,
            spec: &const_args::ArgSpec,
            _has_opt_short: bool,
            _max_long_len: usize,
            _max_value_name_len: usize,
        ) -> Result<(), Self::Error> {
            self.0.push_str(spec.long_help);
            Ok(())
        }
    }

    let mut printer = LongHelpPrinter(String::new());
    DocHelp::command()
        .command_spec
        .print_help_blocking(&mut printer)
        .unwrap();
    assert!(printer.0.contains("Explicit long help."));
    assert!(printer.0.contains("Uses an existing path."));
}
