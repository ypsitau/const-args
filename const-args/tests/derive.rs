#![cfg(feature = "derive")]
#![no_std]

extern crate alloc;

mod derive {
    mod action_help_version;
    mod borrowed_numeric;
    mod borrowed_value_enum;
    mod cli;
    mod conflicts_with;
    #[cfg(feature = "std")]
    mod empty_command_name;
    mod explicit_value_enum;
    #[cfg(feature = "std")]
    mod field_doc_help;
    mod mixed_strings;
    mod nested_subcommands;
    mod numeric_arguments;
    mod numeric_defaults;
    mod numeric_primitives;
    mod numeric_short_option;
    mod owned;
    mod owned_nested_subcommands;
    mod parse_each;
    mod set_false;
    mod unicode_short_option;
    mod typed_defaults;
    mod value_enum_arguments;
    mod value_enum_defaults;
    mod value_names;
    mod value_parser;
    mod vector_borrowed_heapless;
    mod vector_delimiter;
    mod vector_heapless_capacity;
    mod vector_multiple_values;
    mod vector_num_args_range;
    mod vector_positional_minimum;
    mod vector_subcommand;
}
