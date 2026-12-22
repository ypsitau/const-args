# const-args

A no_std, allocation-free argument parser with constant argument specifications.

## Features

const-args is a Rust crate for parsing command-line arguments mainly designed for `no_std` environments of embedded systems like microcontrollers, RP2040, ESP32, and similar platforms. It has following key features:

- Works in `no_std` environments
- Clap-like derive macros to generate argument parsers
- Constant argument specifications
- No dynamic memory allocation - works without `alloc`
- Flexible help output to various destinations like `embedded_io_async` in embedded environments and stderr in standard environments

## Quick Try

There are a few demo programs that run on a host machine to demonstrate the usage of const-args.

`demo-hello-derive` is a demo program that showcases the derive-based argument parsing.

```sh
cargo run -p demo-hello-derive -- -f --value1 example first second
cargo run -p demo-hello-derive -- --help
```

`demo-subcmd-derive` is a demo program that showcases the derive-based subcommand parsing.

```sh
cargo run -p demo-subcmd-derive -- -f add --avalue1 example
cargo run -p demo-subcmd-derive -- remove --help
```

## Derive

Enable the optional `derive` feature to generate parsers with clap-style names:

```toml
const-args = { version = "0.0.2", features = ["derive"] }
```

```rust
use const_args::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "example", version = "1.0", about = "Example CLI")]
struct Cli<'a> {
    #[arg(short, long)]
    verbose: bool,
    #[arg(short, long)]
    output: Option<&'a str>,
    #[command(subcommand)]
    command: Option<Command<'a>>,
}

#[derive(Debug, Subcommand)]
enum Command<'a> {
    Add { name: &'a str },
    Remove { name: &'a str },
}

let args = Cli::try_parse_from(["app", "--output", "result", "add", "item"])?;
# Ok::<(), const_args::ArgError>(())
```

### Parser methods

`#[derive(Parser)]` generates these associated methods on the struct:

- `command() -> ArgParser`: returns a parser with the generated static
  specification, for example to print help.
- `try_parse_from(args) -> Result<Self, ArgError>`: parses an iterator of
  `&str`, including the command name as its first item. Borrowed fields refer
  directly to the input, which must outlive the result.
- `try_parse_owned_from(args) -> Result<Self, ArgError>`: parses an iterator of
  items implementing `AsRef<str>`, including `String`. This method is generated
  for structs without a lifetime parameter or borrowed string fields; any
  subcommands must also support owned parsing.

Neither parsing method collects the iterator. Borrowed parsing works in
`no_std` without `alloc`; `String` output fields allocate when copied. For an
owned output type, `try_parse_from` also accepts borrowed input.

Supported fields are `bool`, `&str`, `String`, numeric primitives (`u8` through
`u128`, `usize`, `i8` through `i128`, `isize`, `f32`, and `f64`), and
`Option` of a string or numeric type. Other named types are treated as
`ValueEnum` types and must implement that trait; they may also be wrapped in
`Option`. `#[arg(value_enum)]` remains available for explicitly selecting that
conversion. Value fields without `short` or `long`
are positional; otherwise they are options. A boolean is a flag, with a long
name inferred from the field name unless a short or long name is specified.
Value fields are required unless wrapped in `Option` or given a default.
Numbers use Rust's `FromStr` conversion; invalid or out-of-range values and
invalid defaults return `ArgError::InvalidValue`. Negative numbers can be used
as positional arguments or option values. An explicitly defined short option
takes precedence over a positional number with the same spelling.
Field attributes support
`short`, `short = 'x'`, `long`, `long = "name"`, `help = "..."`,
`long_help = "..."`, `value_name = "..."`, and `default_value = "..."`.
Short options use one character; the manual API sets them with `.short('x')`.
Unsupported attributes and field types are rejected. Field documentation
comments supply `help` and `long_help` when the corresponding attributes are
absent. For multiple lines, `help` uses the first non-empty line if the next
line is blank; otherwise it uses the full comment. `long_help` uses the full
comment, preserving line breaks and excluding leading and trailing blank lines.

Derive `ValueEnum` for an enum of unit variants:

```rust
use const_args::{Parser, ValueEnum};

#[derive(Debug, ValueEnum)]
enum Mode {
    Fast,
    SafeMode,
    #[value(name = "custom")]
    CustomMode,
}

#[derive(Parser)]
struct Cli {
    #[arg(long, default_value = "safe-mode")]
    mode: Mode,
}

let args = Cli::try_parse_from(["app", "--mode", "fast"])?;
# Ok::<(), const_args::ArgError>(())
```

Variant names default to kebab-case; `#[value(name = "...")]` overrides a name.
Type classification uses field type names, not resolved types: a type alias for
a string or numeric primitive is treated as a `ValueEnum`.
Names must be nonempty and unique. Matching is case-sensitive, and invalid
values or defaults return `ArgError::InvalidValue`. The generated help lists
possible values. `ValueEnum::POSSIBLE_VALUES` and `ValueEnum::from_value` are
also available directly. Generic enums and variants with fields are unsupported.
Names starting with `-` cannot be positional arguments; pass them as option
values using `--option=value`.

Mark one final field with `#[command(subcommand)]`; it must have a type deriving
`Subcommand` or `Option` of that type. Enum variants can be unit variants or
have named fields, including another subcommand. Their default names use
kebab-case; override a name with `#[command(name = "name")]`.

`Cli::command()` and `Command::command_for("add")` expose the generated static
argument specifications as `ArgParser`s for help printing. Help flags and
process exit are not automatic. The generated parsers return `ArgError` rather
than printing or exiting.

On a `Parser` struct, `#[command(...)]` accepts string literals for `name`,
`version`, `author`, `about`, and `long_about`. If `name` or `version` is omitted,
it defaults to the consuming Cargo package's name or version, respectively.
Explicit values take precedence. These values are stored in the generated
`ArgParserSpec`; the name is used in help output.
The struct's documentation comment supplies `about` and `long_about` when the
corresponding attributes are absent, using the same rules as field `help` and
`long_help`. The descriptions are not currently printed by the parser.

This is a subset of clap, not a compatibility implementation. Repeated
arguments, type conversion beyond strings, numeric primitives, and `ValueEnum`
types, tuple variants, multiple lifetimes
and generic types are not yet supported. `try_parse_owned_from` is not
available when the output contains borrowed fields. The macro currently expects
the dependency to be named `const_args` in the consuming crate. The special
`--` end-of-options marker is not currently supported.
