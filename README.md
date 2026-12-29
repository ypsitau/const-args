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

## Splitting a command line with `ArgTokenizer`

`ArgTokenizer::new` turns a command-line string into an iterator of borrowed `&str`
tokens without allocating. This is useful when input comes from a serial
console rather than the operating system.

```rust
use const_args::ArgTokenizer;

let mut args = ArgTokenizer::new(r#"app --name "hello world""#);
assert_eq!(args.next(), Some("app"));
assert_eq!(args.next(), Some("--name"));
assert_eq!(args.next(), Some(r#""hello world""#));
assert_eq!(args.next(), None);
```

Whitespace separates tokens except inside single or double quotes. Quotes are
preserved in the returned slices; an unclosed quote extends to the end of the
input. Escape sequences and shell expansions are not interpreted. The public
`unquote` function removes matching quotes surrounding an entire token, and
`Command` applies it to argument values.

`ArgTokenizer` can be passed directly to `Command::parse` or a derive-generated
`try_parse_from`. By default, the first token is treated as the command name.

## Expanding numeric ranges with `NumRange`

`NumRange` validates and lazily expands comma-separated integers and inclusive
ranges without allocation:

```rust
use const_args::NumRange;

let values: Vec<_> = NumRange::<u8>::with_bounds("1-3,5,9:7, -2", 0, 9)?
    .collect();
assert_eq!(values, [1, 2, 3, 5, 9, 8, 7, 0, 1, 2]);
# Ok::<(), const_args::NumRangeError>(())
```

Ranges can ascend or descend. Missing endpoints use the integer type's limits
with `new`, or the supplied defaults with `with_bounds`; explicit endpoints
are not restricted by those defaults. `-5` means a missing start through `5`;
use a colon for negative endpoints, such as `-5:-1` or `-5:-5` for a single
negative value. Invalid expressions return `NumRangeError` before iteration.

## Derive

Enable the optional `derive` feature to generate parsers with clap-style names:

```toml
const-args = { version = "0.1.0", features = ["derive"] }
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

- `command() -> Command`: returns a parser with the generated static
  specification, for example to print help.
- `handle_help_async(writer)` and `handle_help_blocking(writer)`: print help
  or version information when requested, returning `Result<bool, _>`. Help
  takes precedence when both are requested. `handle_help_std(writer)` does
  the same for `std::io::Write` when the `std` feature is enabled. These
  methods return `false` without writing if neither action is requested.
- `try_parse_from(args) -> Result<Self, ArgError>`: parses an iterator of
  `&str`, including the command name as its first item. Borrowed fields refer
  directly to the input, which must outlive the result.
- `try_parse_owned_from(args) -> Result<Self, ArgError>`: parses an iterator of
  items implementing `AsRef<str>`, including `String`. This method is generated
  for structs without a lifetime parameter or borrowed string fields; any
  subcommands must also support owned parsing.

Neither parsing method collects the iterator. Borrowed parsing works in
`no_std` without `alloc`; `alloc::string::String` output fields allocate when
copied. For an owned output type, `try_parse_from` also accepts borrowed input.

### Field types

`#[derive(Parser)]` recognizes the following field types. The same types are
supported in named `Subcommand` variant fields.

| Field type | Behavior |
| --- | --- |
| `bool` | Boolean flag. |
| `&'a str` | Borrowed string; `'a` must be the struct or enum's lifetime parameter. |
| `String` | Owned string; requires `alloc` in the consuming crate. |
| `heapless::String<N>` | Owned UTF-8 string with capacity `N` bytes; requires `heapless` in the consuming crate. |
| `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Unsigned integers. |
| `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | Signed integers. |
| `f32`, `f64` | Floating-point numbers. |
| A type implementing `ValueEnum` | Enumerated value, matched by name. |
| A type with `#[arg(value_parser = ...)]` | Value converted by the specified callable. |
| `Option<T>` | Optional value. `Option<bool>` requires a custom `value_parser`; `Option<Vec<...>>` is not supported. |
| `Vec<T>` | Multiple values; requires `alloc` in the consuming crate. |
| `heapless::Vec<T, N>` | Multiple values with a fixed capacity; requires `heapless` in the consuming crate. |
| `Command` or `Option<Command>` | Subcommand field marked with `#[command(subcommand)]`, where `Command` derives `Subcommand`. |

For `Vec<T>` and `heapless::Vec<T, N>`, `T` can be `bool`, `&'a str`,
`String`, `heapless::String<N>`, any numeric type listed above, a `ValueEnum`
type, or a type with a custom `value_parser`. Type
classification is based on the written type name, not the resolved type, so
without a custom parser aliases for built-in types are treated as `ValueEnum` types. The
`#[arg(value_enum)]` attribute explicitly selects `ValueEnum` conversion.
For paths ending in `String`, the derive macro distinguishes `String` from
`String<N>` by the presence of a single angle-bracketed argument, regardless
of the preceding path: `String<N>` is treated as a fixed-capacity string.
Likewise, paths ending in `Vec` are distinguished by the number of
angle-bracketed arguments, regardless of the preceding path: `Vec<T>` is
treated as an allocating vector, and `Vec<T, N>` as a fixed-capacity vector.
Fixed-capacity strings return `ArgError::CapacityExceeded(name)` if an input or
string default exceeds their capacity in bytes.

Value fields without `short` or `long` are positional; otherwise they are
options. A boolean without a custom parser is a flag, with a long name inferred
from the field name unless a short or long name is specified. Scalar value fields are required
unless wrapped in `Option` or given a default.
Numbers use Rust's `FromStr` conversion; invalid or out-of-range values and
invalid defaults return `ArgError::InvalidValue(name, reason)`. Negative numbers can be used
as positional arguments or option values. An explicitly defined short option
takes precedence over a positional number with the same spelling.

### Derive attributes

The following `#[command(...)]` attributes apply to a `Parser` struct. Values
must be string literals.

| Attribute | Description |
| --- | --- |
| `name = "..."` | Command name; defaults to the consuming Cargo package name. |
| `version = "..."` | Command version; defaults to the consuming Cargo package version. |
| `author = "..."` | Command author. |
| `about = "..."` | Short command description. |
| `long_about = "..."` | Long command description. |

These are stored in the generated specification. The default help printer uses
`long_about` when present, otherwise `about`, and includes the command name in
usage. It displays direct subcommands in a `Commands` section, using their
`about` text or `long_about` when `about` is empty. It does not display the
author or version.
`CommandSpec::print_version_async` and `print_version_blocking` print the
command name and version separated by a space, followed by a newline. Empty
fields are omitted; if both are empty, nothing is printed.
`Command::print_version_async`, `print_version_blocking`, and `print_version_std`
provide the same output directly to their respective writer types; the last
method requires the `std` feature.
For derived parsers, `CommandSpec::get_subcommand_specs()` returns metadata for
each direct subcommand, including its name, documentation, and argument specs.

On a field of a `Parser` struct or a named `Subcommand` variant, `#[arg(...)]`
supports:

| Attribute | Description |
| --- | --- |
| `short` | Use the first character of the field name as the short option. |
| `short = 'x'` | Set the short option explicitly. |
| `long` | Use the kebab-case field name as the long option. |
| `long = "name"` | Set the long option explicitly. |
| `action = set` | Parse the option as a value-taking argument. |
| `action = set_true` | Set a `bool` field to `true` when present; defaults to `false`. |
| `action = set_false` | Set a `bool` field to `false` when present; defaults to `true`. |
| `action = count` | Count occurrences in an integer field. |
| `action = help` | Mark a `bool` flag as a help request. |
| `action = version` | Mark a `bool` flag as a version request. |
| `help = "..."` | Set the short help text. |
| `long_help = "..."` | Set the long help text in the specification. |
| `value_name = "..."` | Set the value placeholder shown for an option or positional argument. |
| `value_names = ["...", "..."]` | Set value placeholders and infer the number of values. |
| `default_value = "..."` | Set the string default for an absent value; not supported for boolean flags. |
| `default_value_t = expression` | Set a typed default for an absent argument. |
| `default_value_t` | Use the field type's `Default::default()` for an absent argument. |
| `value_enum` | Explicitly parse the field as a `ValueEnum`. |
| `value_parser = expression` | Parse each value using a function or closure returning `Result<T, &'static str>`. |
| `num_args = count_or_range` | Set the allowed number of values per `Vec` occurrence. |
| `value_delimiter = ','` | Split each `Vec` input value on the specified character. |
| `conflicts_with = "field"` | Reject use with another option in the same parser or subcommand variant. |

`conflicts_with` names the other Rust field, not its short or long spelling.
The conflict is symmetric and applies only when both options are explicitly
supplied; default values do not count as occurrences. It applies to derived
parsers, not the manual `ArgSpec` API. A conflict returns
`ArgError::ConflictingArguments` with the two field names.

```rust
use const_args::{ArgError, Parser};

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long, conflicts_with = "quiet")]
    verbose: bool,
    #[arg(long)]
    quiet: bool,
}

assert!(matches!(
    Cli::try_parse_from(["app", "--verbose", "--quiet"]),
    Err(ArgError::ConflictingArguments("verbose", "quiet"))
));
```

Help and version actions default to `Show help` and `Show version` for both
help fields. Explicit attributes and documentation comments take precedence;
each help field is defaulted independently when unspecified.

Short option names use one character; the manual API sets them with `.short('x')`.
Short options can be combined, for example `-abc`. A value-taking option ends
the group and accepts the remainder as its value (`-abovalue` or `-abo=value`),
or takes the next argument if no remainder is present (`-abo value`).
When an option uses `break_parsing`, any remaining characters in that same
group are discarded along with the consumed argument.
The default help printer displays `help`, not field `long_help`.

The `Parser` and `Subcommand` derives generate `is_action_help()` and
`is_action_version()` methods. Each returns the OR of the corresponding
action fields on the current struct or enum variant, or `false` if none
exist. Subcommand fields are queried on the subcommand itself. The generated
`handle_help_async`, `handle_help_blocking`, and `handle_help_std` methods
print the requested help or version for the parser or its selected subcommand;
they return whether an action was handled.

Typed defaults make positional arguments optional and also work with flags,
`ValueEnum` fields, and argument fields in subcommand variants. For an
`Option<T>` field, the expression has type `Option<T>`; bare `default_value_t`
defaults to `None`.
`default_value` and `default_value_t` cannot be used together.

`value_parser` accepts a callable with signature `fn(&str) -> Result<T, &'static str>`,
where `T` is the field type (or the element type of `Option<T>` or `Vec<T>`).
It also parses `default_value` strings; `default_value_t` is used directly.
Parser errors become `ArgError::InvalidValue(name, reason)`. It cannot be combined with
`value_enum`. For example:

```rust
use const_args::Parser;

fn parse_port(value: &str) -> Result<u16, &'static str> {
    value.parse().map_err(|_| "invalid port")
}

#[derive(Parser)]
struct Cli {
    #[arg(long, value_parser = parse_port)]
    port: u16,
}

assert_eq!(Cli::try_parse_from(["app", "--port", "8080"])?.port, 8080);
# Ok::<(), const_args::ArgError>(())
```

Error argument names are the field names (or `ArgSpec.name` for manually
defined arguments), not necessarily the spelling used on the command line.
`UnknownOption` does not include the input option name, which is not
necessarily static. `UnexpectedOptValue("<unknown>")` uses a placeholder
when an unexpected positional value has no associated argument.

```rust
use const_args::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(long, default_value_t = 3)]
    retries: u32,
    #[arg(long, default_value_t)]
    delay: u64,
}

let args = Cli::try_parse_from(["app"])?;
assert_eq!((args.retries, args.delay), (3, 0));
# Ok::<(), const_args::ArgError>(())
```

Unlike clap, typed defaults are applied directly rather than converted to text
and parsed again. They do not require `Display`, are evaluated each time an
argument is absent, and are not displayed in help. This preserves `no_std` and
allocation-free parsing.

### Multiple values

```rust
extern crate alloc;
use alloc::vec::Vec;
use const_args::Parser;

#[derive(Parser)]
struct Cli {
    #[arg(long, num_args = 1..=3, value_delimiter = ',')]
    values: Vec<u32>,
}

let args = Cli::try_parse_from(["app", "--values", "1,2", "--values", "3"]).unwrap();
assert_eq!(args.values, [1, 2, 3]);
```

`num_args` accepts an exact count or a Rust range such as `2`, `1..=3`,
`1..3`, `1..`, or `..=3`. It counts values **after** delimiter splitting and
applies separately to each option occurrence. Repeated options append their
values. An absent `Vec` field is empty. By default, a `Vec<T>` option accepts
one or more values per occurrence, and a positional `Vec<T>` accepts any
number. A `heapless::Vec<T, N>` accepts zero to `N` values per occurrence by
default. An explicit `num_args` must have a maximum of at most `N`; an
unbounded range or a larger maximum is a compile-time error. Its total capacity
remains `N` across repeated occurrences. Too few or too many values return an
error, as does exceeding heapless capacity.

`value_names = ["FIRST", "SECOND"]` displays separate value placeholders and
defaults to exactly one value per name. An explicit `num_args` overrides that
count. Names must be nonempty string literals; multiple names require a `Vec`
field, and `value_names` cannot be combined with `value_name`. For a
`heapless::Vec`, the inferred count must also fit its capacity.

Value-taking options consume values until another option or their maximum is
reached. A positional `Vec` must be the final positional field and cannot
precede a subcommand. `Option<Vec<...>>` and defaults on `Vec` fields are not
supported. `Vec<T>` requires `alloc` in the consuming crate; `heapless::Vec`
can be used without allocation by adding `heapless` as a dependency.

The remaining `#[command(...)]` attributes are:

| Attribute | Applies to | Description |
| --- | --- | --- |
| `subcommand` | A `Parser` struct field or named `Subcommand` variant field | Selects a nested `Subcommand` or `Option` of one. Only one is allowed; it must be the final field and cannot have `#[arg(...)]` attributes. |
| `name = "..."` | A `Subcommand` enum variant | Overrides its default kebab-case name; names must be nonempty and unique. |

A subcommand field cannot follow an optional positional argument. Its
documentation comment supplies the short help for the subcommand argument.
`#[arg(...)]` is not supported on parser types, subcommand variants, or
subcommand fields; `#[command(...)]` on a `Subcommand` enum itself is not
supported. Unsupported and duplicate attributes are rejected.

When explicit descriptions are absent, documentation comments supply
`about` and `long_about` for parser structs, and `help` and `long_help` for
argument fields. For multiple lines, the short description uses the first non-empty
line if the next line is blank; otherwise it uses the full comment. The long
description uses the full comment, preserving line breaks and excluding
leading and trailing blank lines.

### Value enums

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
Type classification uses field type names, not resolved types: without a custom
parser, a type alias for a string or numeric primitive is treated as a `ValueEnum`.
Names must be nonempty and unique. Matching is case-sensitive, and invalid
values or defaults return `ArgError::InvalidValue(name, "unknown value")`. The generated help lists
possible values. `ValueEnum::POSSIBLE_VALUES` and `ValueEnum::from_value` are
also available directly. Generic enums and variants with fields are unsupported.
`ValueEnum::from_value` uses an empty argument name because it is called
independently of any argument; generated parsers replace it with the field name.
Names starting with `-` cannot be positional arguments; pass them as option
values using `--option=value`.

Mark one final field with `#[command(subcommand)]`; it must have a type deriving
`Subcommand` or `Option` of that type. Enum variants can be unit variants or
have named fields, including another subcommand. Their default names use
kebab-case; override a name with `#[command(name = "name")]`.

`Cli::command()` and `Command::command_for("add")` expose the generated static
argument specifications as `Command`s for help printing. Help flags and
process exit are not automatic. The generated parsers return `ArgError` rather
than printing or exiting.

This is a subset of clap, not a compatibility implementation. Conversion to
the field types listed above is supported; other types can use `value_parser`.
Repeated scalar arguments, tuple variants, multiple
lifetimes and generic parser types are not yet supported. `try_parse_owned_from` is not
available when the output contains borrowed fields. The macro currently expects
the dependency to be named `const_args` in the consuming crate. The special
`--` end-of-options marker is not currently supported.
