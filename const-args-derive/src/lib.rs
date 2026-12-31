use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use syn::{
    Attribute, Data, DeriveInput, Fields, GenericArgument, GenericParam, Ident, LitChar, LitStr,
    PathArguments, Type, parse_macro_input,
};

#[proc_macro_derive(Parser, attributes(arg, command))]
pub fn derive_parser(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_parser(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(Subcommand, attributes(arg, command))]
pub fn derive_subcommand(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_subcommand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(ValueEnum, attributes(value))]
pub fn derive_value_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_value_enum(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[derive(Default)]
struct Options {
    short: Option<char>,
    long: Option<String>,
    action: Option<ArgAction>,
    action_path: Option<syn::Path>,
    help: Option<String>,
    long_help: Option<String>,
    value_name: Option<String>,
    value_names: Option<Vec<String>>,
    value_parser: Option<syn::Expr>,
    default_value: Option<DefaultValue>,
    subcommand: bool,
    name: Option<String>,
    value_enum: bool,
    num_args: Option<syn::Expr>,
    value_delimiter: Option<char>,
    conflicts_with: Option<LitStr>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArgAction {
    Set,
    SetTrue,
    SetFalse,
    Count,
    Help,
    Version,
}

enum DefaultValue {
    String(String),
    Typed(Option<syn::Expr>),
}

#[derive(Default)]
struct CommandOptions {
    name: Option<Tokens>,
    version: Option<Tokens>,
    author: Option<Tokens>,
    about: Option<Tokens>,
    long_about: Option<Tokens>,
}

fn command_options(attrs: &[Attribute]) -> syn::Result<CommandOptions> {
    let mut opts = CommandOptions::default();
    for attr in attrs {
        if attr.path().is_ident("arg") {
            return Err(syn::Error::new_spanned(
                attr,
                "arg attributes on the parser type are not supported",
            ));
        }
        if attr.path().is_ident("command") {
            attr.parse_nested_meta(|meta| {
                let (value, name) = if meta.path.is_ident("name") {
                    (&mut opts.name, "name")
                } else if meta.path.is_ident("version") {
                    (&mut opts.version, "version")
                } else if meta.path.is_ident("author") {
                    (&mut opts.author, "author")
                } else if meta.path.is_ident("about") {
                    (&mut opts.about, "about")
                } else if meta.path.is_ident("long_about") {
                    (&mut opts.long_about, "long_about")
                } else {
                    return Err(meta.error("unsupported command attribute on parser type"));
                };
                if value.is_some() {
                    return Err(meta.error(format!("duplicate {name}")));
                }
                let literal: LitStr = meta.value()?.parse()?;
                *value = Some(quote!(#literal));
                Ok(())
            })?;
        }
    }
    if let Some((about, long_about)) = doc_comment(attrs) {
        opts.about.get_or_insert_with(|| quote!(#about));
        if let Some(long_about) = long_about {
            opts.long_about.get_or_insert_with(|| quote!(#long_about));
        }
    }
    Ok(opts)
}

fn parser_spec(specs: Tokens, opts: &CommandOptions) -> Tokens {
    let mut spec = quote!(::const_args::CommandSpec::new(#specs));
    for (name, value) in [
        ("name", &opts.name),
        ("version", &opts.version),
        ("author", &opts.author),
        ("about", &opts.about),
        ("long_about", &opts.long_about),
    ] {
        if let Some(value) = value {
            let method = format_ident!("{name}");
            spec = quote!(#spec.#method(#value));
        }
    }
    spec
}

fn kebab(name: &str) -> String {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            out.push('-');
        } else if c.is_uppercase() {
            if i != 0
                && chars[i - 1] != '_'
                && (chars[i - 1].is_lowercase()
                    || chars[i - 1].is_numeric()
                    || chars.get(i + 1).is_some_and(|next| next.is_lowercase()))
            {
                out.push('-');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn doc_comment(attrs: &[Attribute]) -> Option<(String, Option<String>)> {
    let lines: Vec<_> = attrs
        .iter()
        .filter_map(|attr| {
            if !attr.path().is_ident("doc") {
                return None;
            }
            let syn::Meta::NameValue(meta) = &attr.meta else {
                return None;
            };
            let syn::Expr::Lit(expr) = &meta.value else {
                return None;
            };
            let syn::Lit::Str(line) = &expr.lit else {
                return None;
            };
            Some(line.value())
        })
        .flat_map(|line| {
            if line.is_empty() {
                vec![String::new()]
            } else {
                line.lines()
                    .map(|line| line.trim().to_owned())
                    .collect::<Vec<_>>()
            }
        })
        .collect();
    let first = lines.iter().position(|line| !line.is_empty())?;
    let last = lines.iter().rposition(|line| !line.is_empty())?;
    let lines = &lines[first..=last];
    let long_help = lines.join("\n");
    let help = if lines.get(1).is_some_and(|line| line.is_empty()) {
        lines[0].clone()
    } else {
        long_help.clone()
    };
    Some((help, Some(long_help)))
}

fn options(attrs: &[Attribute], name: &str) -> syn::Result<Options> {
    let mut opts = Options::default();
    for attr in attrs {
        if attr.path().is_ident("arg") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("short") {
                    if opts.short.is_some() {
                        return Err(meta.error("duplicate short"));
                    }
                    let short = if meta.input.peek(syn::Token![=]) {
                        meta.value()?.parse::<LitChar>()?.value()
                    } else {
                        name.chars()
                            .next()
                            .ok_or_else(|| meta.error("empty field name"))?
                    };
                    opts.short = Some(short);
                } else if meta.path.is_ident("long") {
                    if opts.long.is_some() {
                        return Err(meta.error("duplicate long"));
                    }
                    opts.long = Some(if meta.input.peek(syn::Token![=]) {
                        meta.value()?.parse::<LitStr>()?.value()
                    } else {
                        kebab(name)
                    });
                } else if meta.path.is_ident("action") {
                    if opts.action.is_some() {
                        return Err(meta.error("duplicate action"));
                    }
                    let path = meta.value()?.parse::<syn::Path>()?;
                    let Some(ident) = path
                        .get_ident()
                        .or_else(|| path.segments.last().map(|segment| &segment.ident))
                    else {
                        return Err(meta.error("action must be an action name or ArgAction variant"));
                    };
                    let (action, action_path) = match ident.to_string().as_str() {
                        "Set" => (ArgAction::Set, path),
                        "set" => (
                            ArgAction::Set,
                            syn::parse_quote!(::const_args::ArgAction::Set),
                        ),
                        "SetTrue" => (ArgAction::SetTrue, path),
                        "set_true" => (
                            ArgAction::SetTrue,
                            syn::parse_quote!(::const_args::ArgAction::SetTrue),
                        ),
                        "SetFalse" => (ArgAction::SetFalse, path),
                        "set_false" => (
                            ArgAction::SetFalse,
                            syn::parse_quote!(::const_args::ArgAction::SetFalse),
                        ),
                        "Count" => (ArgAction::Count, path),
                        "count" => (
                            ArgAction::Count,
                            syn::parse_quote!(::const_args::ArgAction::Count),
                        ),
                        "Help" => (ArgAction::Help, path),
                        "help" => (
                            ArgAction::Help,
                            syn::parse_quote!(::const_args::ArgAction::Help),
                        ),
                        "Version" => (ArgAction::Version, path),
                        "version" => (
                            ArgAction::Version,
                            syn::parse_quote!(::const_args::ArgAction::Version),
                        ),
                        _ => {
                            return Err(syn::Error::new_spanned(
                                path,
                                "unsupported action; expected set, set_true, set_false, count, help, or version",
                            ));
                        }
                    };
                    opts.action = Some(action);
                    opts.action_path = Some(action_path);
                } else if meta.path.is_ident("help") {
                    if opts.help.is_some() {
                        return Err(meta.error("duplicate help"));
                    }
                    opts.help = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("long_help") {
                    if opts.long_help.is_some() {
                        return Err(meta.error("duplicate long_help"));
                    }
                    opts.long_help = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("value_name") {
                    if opts.value_name.is_some() {
                        return Err(meta.error("duplicate value_name"));
                    }
                    opts.value_name = Some(meta.value()?.parse::<LitStr>()?.value());
                } else if meta.path.is_ident("value_names") {
                    if opts.value_names.is_some() {
                        return Err(meta.error("duplicate value_names"));
                    }
                    let array: syn::ExprArray = meta.value()?.parse()?;
                    if array.elems.is_empty() {
                        return Err(syn::Error::new_spanned(
                            array,
                            "value_names must not be empty",
                        ));
                    }
                    let mut names = Vec::new();
                    for expr in array.elems {
                        let syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(name),
                            ..
                        }) = &expr
                        else {
                            return Err(syn::Error::new_spanned(
                                expr,
                                "value_names must contain string literals",
                            ));
                        };
                        if name.value().is_empty() {
                            return Err(syn::Error::new_spanned(
                                name,
                                "value names must not be empty",
                            ));
                        }
                        names.push(name.value());
                    }
                    opts.value_names = Some(names);
                } else if meta.path.is_ident("default_value") {
                    if opts.default_value.is_some() {
                        return Err(meta.error("duplicate default value"));
                    }
                    opts.default_value = Some(DefaultValue::String(
                        meta.value()?.parse::<LitStr>()?.value(),
                    ));
                } else if meta.path.is_ident("default_value_t") {
                    if opts.default_value.is_some() {
                        return Err(meta.error("duplicate default value"));
                    }
                    let value = if meta.input.peek(syn::Token![=]) {
                        Some(meta.value()?.parse::<syn::Expr>()?)
                    } else {
                        None
                    };
                    opts.default_value = Some(DefaultValue::Typed(value));
                } else if meta.path.is_ident("value_enum") {
                    if opts.value_enum {
                        return Err(meta.error("duplicate value_enum"));
                    }
                    opts.value_enum = true;
                } else if meta.path.is_ident("value_parser") {
                    if opts.value_parser.is_some() {
                        return Err(meta.error("duplicate value_parser"));
                    }
                    opts.value_parser = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("num_args") {
                    if opts.num_args.is_some() {
                        return Err(meta.error("duplicate num_args"));
                    }
                    opts.num_args = Some(meta.value()?.parse()?);
                } else if meta.path.is_ident("value_delimiter") {
                    if opts.value_delimiter.is_some() {
                        return Err(meta.error("duplicate value_delimiter"));
                    }
                    opts.value_delimiter = Some(meta.value()?.parse::<LitChar>()?.value());
                } else if meta.path.is_ident("conflicts_with") {
                    if opts.conflicts_with.is_some() {
                        return Err(meta.error("duplicate conflicts_with"));
                    }
                    opts.conflicts_with = Some(meta.value()?.parse()?);
                } else {
                    return Err(meta.error("unsupported arg attribute"));
                }
                Ok(())
            })?;
        } else if attr.path().is_ident("command") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("subcommand") {
                    if opts.subcommand {
                        return Err(meta.error("duplicate subcommand"));
                    }
                    opts.subcommand = true;
                } else if meta.path.is_ident("name") {
                    if opts.name.is_some() {
                        return Err(meta.error("duplicate name"));
                    }
                    opts.name = Some(meta.value()?.parse::<LitStr>()?.value());
                } else {
                    return Err(meta.error("unsupported command attribute"));
                }
                Ok(())
            })?;
        }
    }
    Ok(opts)
}

fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let seg = path.path.segments.last()?;
    if seg.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return None;
    };
    if args.args.len() != 1 {
        return None;
    }
    match args.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}

fn is_type(ty: &Type, name: &str) -> bool {
    matches!(ty, Type::Path(p) if p.qself.is_none() && p.path.segments.last().is_some_and(|s| s.ident == name))
}

fn is_str_ref(ty: &Type) -> bool {
    matches!(ty, Type::Reference(r) if r.mutability.is_none() && is_type(&r.elem, "str"))
}

fn is_fixed_string(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if path.qself.is_none()
        && path.path.segments.last().is_some_and(|segment|
            segment.ident == "String" && matches!(&segment.arguments, PathArguments::AngleBracketed(args) if args.args.len() == 1)))
}

fn is_numeric(ty: &Type) -> bool {
    [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
        "f32", "f64",
    ]
    .iter()
    .any(|name| is_type(ty, name))
}

fn is_integer(ty: &Type) -> bool {
    [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
    ]
    .iter()
    .any(|name| is_type(ty, name))
}

struct Collection<'a> {
    ty: &'a Type,
    capacity: Option<Tokens>,
}

fn collection(ty: &Type) -> syn::Result<Option<(&Type, Collection<'_>)>> {
    if !is_type(ty, "Vec") {
        return Ok(None);
    }
    let Type::Path(path) = ty else { unreachable!() };
    let Some(segment) = path.path.segments.last() else {
        unreachable!()
    };
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return Err(syn::Error::new_spanned(ty, "Vec requires an element type"));
    };
    let Some(GenericArgument::Type(inner)) = args.args.first() else {
        return Err(syn::Error::new_spanned(ty, "Vec requires an element type"));
    };
    let capacity = match args.args.len() {
        1 => None,
        2 => {
            let capacity = args.args.iter().nth(1).unwrap();
            match capacity {
                GenericArgument::Const(_) | GenericArgument::Type(_) => Some(quote!(#capacity)),
                _ => return Err(syn::Error::new_spanned(capacity, "invalid Vec capacity")),
            }
        }
        _ => {
            return Err(syn::Error::new_spanned(
                ty,
                "Vec requires one type and an optional capacity",
            ));
        }
    };
    Ok(Some((inner, Collection { ty, capacity })))
}

fn num_args_bounds(expr: &syn::Expr) -> (Tokens, Tokens) {
    if let syn::Expr::Range(range) = expr {
        let min = range
            .start
            .as_ref()
            .map_or_else(|| quote!(0usize), |value| quote!(#value));
        let max = match (&range.end, &range.limits) {
            (None, _) => quote!(usize::MAX),
            (Some(end), syn::RangeLimits::Closed(_)) => quote!(#end),
            (Some(end), syn::RangeLimits::HalfOpen(_)) => quote!({
                assert!(#end > 0, "num_args range is empty");
                #end - 1
            }),
        };
        (min, max)
    } else {
        (quote!(#expr), quote!(#expr))
    }
}

fn lifetime(input: &DeriveInput) -> syn::Result<(syn::Lifetime, bool)> {
    let mut found = None;
    for param in &input.generics.params {
        match param {
            GenericParam::Lifetime(lt) if found.is_none() => found = Some(lt.lifetime.clone()),
            _ => {
                return Err(syn::Error::new_spanned(
                    param,
                    "only one lifetime parameter is supported",
                ));
            }
        }
    }
    let has_lifetime = found.is_some();
    Ok((
        found.unwrap_or_else(|| syn::Lifetime::new("'__const_args", Span::call_site())),
        has_lifetime,
    ))
}

fn validate_lifetimes(
    fields: &Fields,
    lifetime: &syn::Lifetime,
    has_lifetime: bool,
) -> syn::Result<()> {
    for field in fields_info(fields)? {
        if let Type::Reference(reference) = field.inner {
            if is_str_ref(field.inner)
                && (!has_lifetime || reference.lifetime.as_ref() != Some(lifetime))
            {
                return Err(syn::Error::new_spanned(
                    reference,
                    "borrowed string fields must use the type's lifetime parameter",
                ));
            }
        }
    }
    Ok(())
}

struct FieldInfo<'a> {
    ident: &'a Ident,
    local: Ident,
    inner: &'a Type,
    optional: bool,
    flag: bool,
    value_enum: bool,
    collection: Option<Collection<'a>>,
    subcommand_help: Option<String>,
    options: Options,
}

fn fields_info(fields: &Fields) -> syn::Result<Vec<FieldInfo<'_>>> {
    let fields = match fields {
        Fields::Named(fields) => &fields.named,
        Fields::Unit => return Ok(Vec::new()),
        Fields::Unnamed(fields) => {
            return Err(syn::Error::new_spanned(
                fields,
                "tuple fields are not supported",
            ));
        }
    };
    let mut result = Vec::new();
    let mut has_subcommand = false;
    for (i, field) in fields.iter().enumerate() {
        let ident = field.ident.as_ref().unwrap();
        let name = ident.to_string();
        let mut options = options(&field.attrs, name.strip_prefix("r#").unwrap_or(&name))?;
        let doc = doc_comment(&field.attrs);
        let subcommand_help = if options.subcommand {
            doc.map(|(help, _)| help)
        } else {
            if let Some((help, long_help)) = doc {
                if options.help.is_none() {
                    options.help = Some(help);
                }
                if options.long_help.is_none() {
                    options.long_help = long_help;
                }
            }
            let default_help = match options.action {
                Some(ArgAction::Help) => Some("Show help"),
                Some(ArgAction::Version) => Some("Show version"),
                _ => None,
            };
            if let Some(default_help) = default_help {
                options.help.get_or_insert_with(|| default_help.to_owned());
                options.long_help.get_or_insert_with(|| default_help.to_owned());
            }
            None
        };
        if options.name.is_some() {
            return Err(syn::Error::new_spanned(
                field,
                "command name is only supported on enum variants",
            ));
        }
        let value_type = option_inner(&field.ty).unwrap_or(&field.ty);
        let optional = option_inner(&field.ty).is_some();
        let collection = if options.subcommand {
            None
        } else {
            collection(value_type)?
        };
        if optional && collection.is_some() {
            return Err(syn::Error::new_spanned(
                field,
                "Option<Vec<...>> is not supported",
            ));
        }
        let (inner, collection) = match collection {
            Some((inner, collection)) => (inner, Some(collection)),
            None => (value_type, None),
        };
        let boolean_flag = is_type(inner, "bool")
            && !optional
            && collection.is_none()
            && !options.value_enum
            && options.value_parser.is_none();
        let flag = match options.action {
            Some(
                ArgAction::SetTrue | ArgAction::SetFalse | ArgAction::Help | ArgAction::Version,
            ) => {
                if !boolean_flag {
                    return Err(syn::Error::new_spanned(
                        field,
                        "SetTrue, SetFalse, Help and Version actions require a non-optional bool field",
                    ));
                }
                true
            }
            Some(ArgAction::Count) => {
                if optional || collection.is_some() || !is_integer(inner) {
                    return Err(syn::Error::new_spanned(
                        field,
                        "Count action requires a non-optional integer field",
                    ));
                }
                true
            }
            Some(ArgAction::Set) => false,
            None => boolean_flag,
        };
        let value_enum = options.value_enum
            || (options.value_parser.is_none()
                && matches!(inner, Type::Path(_))
                && !is_type(inner, "bool")
                && !is_type(inner, "String")
                && !is_numeric(inner));
        if options.subcommand {
            if has_subcommand {
                return Err(syn::Error::new_spanned(
                    field,
                    "only one subcommand field is supported",
                ));
            }
            if options.short.is_some()
                || options.long.is_some()
                || options.default_value.is_some()
                || options.action.is_some()
                || options.help.is_some()
                || options.long_help.is_some()
                || options.value_name.is_some()
                || options.value_names.is_some()
                || options.value_parser.is_some()
                || options.value_enum
                || options.num_args.is_some()
                || options.value_delimiter.is_some()
                || options.conflicts_with.is_some()
            {
                return Err(syn::Error::new_spanned(
                    field,
                    "arg attributes are not supported on subcommands",
                ));
            }
            has_subcommand = true;
        } else {
            if has_subcommand {
                return Err(syn::Error::new_spanned(
                    field,
                    "subcommand field must be last",
                ));
            }
            if options.value_enum && options.value_parser.is_some() {
                return Err(syn::Error::new_spanned(
                    field,
                    "value_enum and value_parser cannot be used together",
                ));
            }
            if !flag
                && options.value_parser.is_none()
                && !is_str_ref(inner)
                && !is_type(inner, "String")
                && !is_numeric(inner)
                && !value_enum
                && !(is_type(inner, "bool") && matches!(options.action, Some(ArgAction::Set)))
                && !(collection.is_some() && is_type(inner, "bool"))
            {
                return Err(syn::Error::new_spanned(
                    field,
                    "supported field types are bool, &str, String, numeric primitives, and ValueEnum types, optionally wrapped in Option",
                ));
            }
            if flag && matches!(&options.default_value, Some(DefaultValue::String(_))) {
                return Err(syn::Error::new_spanned(
                    field,
                    "default_value is not supported on flags",
                ));
            }
            if options.value_name.is_some() && options.value_names.is_some() {
                return Err(syn::Error::new_spanned(
                    field,
                    "value_name and value_names cannot be used together",
                ));
            }
            if let Some(names) = &options.value_names {
                if flag || (collection.is_none() && names.len() > 1) {
                    return Err(syn::Error::new_spanned(
                        field,
                        "multiple value names require a Vec field, and flags cannot have value names",
                    ));
                }
            }
            if collection.is_none()
                && (options.num_args.is_some() || options.value_delimiter.is_some())
            {
                return Err(syn::Error::new_spanned(
                    field,
                    "num_args and value_delimiter require a Vec field",
                ));
            }
            if collection.is_some() && options.default_value.is_some() {
                return Err(syn::Error::new_spanned(
                    field,
                    "defaults on Vec fields are not supported",
                ));
            }
        }
        result.push(FieldInfo {
            ident,
            local: format_ident!("__const_args_field_{i}"),
            inner,
            optional,
            flag,
            value_enum,
            collection,
            subcommand_help,
            options,
        });
    }
    Ok(result)
}

fn body(
    fields: &Fields,
    constructor: Tokens,
    borrowed: bool,
    subcommand_index: Option<usize>,
    command_options: &CommandOptions,
) -> syn::Result<(Tokens, Vec<Tokens>)> {
    let fields = fields_info(fields)?;
    let mut conflicts = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        if let Some(target) = &field.options.conflicts_with {
            if !field.flag && field.options.short.is_none() && field.options.long.is_none() {
                return Err(syn::Error::new_spanned(
                    target,
                    "conflicts_with requires an option",
                ));
            }
            let target_name = target.value();
            let target_index = fields
                .iter()
                .position(|candidate| {
                    let name = candidate.ident.to_string();
                    name == target_name || name.strip_prefix("r#") == Some(target_name.as_str())
                })
                .ok_or_else(|| syn::Error::new_spanned(target, "unknown conflicts_with field"))?;
            let target_field = &fields[target_index];
            if index == target_index {
                return Err(syn::Error::new_spanned(
                    target,
                    "an option cannot conflict with itself",
                ));
            }
            if target_field.options.subcommand
                || (!target_field.flag
                    && target_field.options.short.is_none()
                    && target_field.options.long.is_none())
            {
                return Err(syn::Error::new_spanned(
                    target,
                    "conflicts_with target must be an option",
                ));
            }
            conflicts.push((index, target_index));
        }
    }
    let mut declarations = Vec::new();
    let mut specs = Vec::new();
    let mut arms = Vec::new();
    let mut assignments = Vec::new();
    let mut sub_parse = None;
    let mut seen_names = std::collections::HashSet::new();
    let mut seen_shorts = std::collections::HashSet::new();
    let mut seen_longs = std::collections::HashSet::new();
    let mut optional_positional = false;
    let mut multiple_positional = false;

    for f in &fields {
        let FieldInfo {
            ident,
            local,
            inner,
            optional,
            flag,
            value_enum,
            collection,
            subcommand_help,
            options: opts,
            ..
        } = f;
        if opts.subcommand {
            if multiple_positional {
                return Err(syn::Error::new_spanned(
                    ident,
                    "a Vec positional argument must be last",
                ));
            }
            if optional_positional {
                return Err(syn::Error::new_spanned(
                    ident,
                    "an optional positional argument cannot precede a subcommand",
                ));
            }
            let value_name = kebab(&ident.to_string()).to_uppercase();
            let mut spec = quote!(::const_args::ArgSpec::subcommand().value_name(#value_name));
            if *optional {
                spec = quote!(#spec.optional());
            }
            if let Some(help) = subcommand_help {
                spec = quote!(#spec.help(#help));
            }
            specs.push(spec);
            declarations.push(quote!(let mut #local: ::core::option::Option<usize> = None;));
            arms.push(quote!(::const_args::Arg::SubCommand(value) => {
                match <#inner>::__const_args_identify(value) {
                    Ok(index) => #local = Some(index),
                    Err(err) => __const_args_error = Some(err),
                }
            }));
            let method = if borrowed {
                format_ident!("__const_args_parse_borrowed")
            } else {
                format_ident!("__const_args_parse_owned")
            };
            sub_parse = Some(quote!(let #local = match #local {
                Some(index) => Some(<#inner>::#method(index, &mut __const_args_iter)?),
                None => None,
            };));
            if *optional {
                assignments.push(quote!(#ident: #local));
            } else {
                assignments
                    .push(quote!(#ident: #local.ok_or(::const_args::ArgError::MissingArgument)?));
            }
            continue;
        }
        let name = ident.to_string();
        if !seen_names.insert(name.clone()) {
            return Err(syn::Error::new_spanned(ident, "duplicate field"));
        }
        if let Some(short) = opts.short {
            if short == '-' || short.is_whitespace() || !seen_shorts.insert(short) {
                return Err(syn::Error::new_spanned(
                    ident,
                    "invalid or duplicate short option",
                ));
            }
        }
        let is_option = *flag || opts.short.is_some() || opts.long.is_some();
        let long = opts.long.clone().unwrap_or_else(|| {
            if *flag && opts.short.is_none() {
                kebab(&name)
            } else {
                String::new()
            }
        });
        if opts.long.is_some() && (long.is_empty() || long == "_") {
            return Err(syn::Error::new_spanned(ident, "invalid long option"));
        }
        if !long.is_empty()
            && (long.starts_with('-')
                || long.contains('=')
                || long.chars().any(char::is_whitespace)
                || !seen_longs.insert(long.clone()))
        {
            return Err(syn::Error::new_spanned(
                ident,
                "invalid or duplicate long option",
            ));
        }
        if !is_option {
            if multiple_positional {
                return Err(syn::Error::new_spanned(
                    ident,
                    "a Vec positional argument must be last",
                ));
            }
            if optional_positional && !*optional && opts.default_value.is_none() {
                return Err(syn::Error::new_spanned(
                    ident,
                    "required positional argument cannot follow an optional positional argument",
                ));
            }
            optional_positional |= *optional || opts.default_value.is_some();
            multiple_positional = collection.is_some();
        }
        let mut spec = if *flag {
            quote!(::const_args::ArgSpec::opt_flag(#name))
        } else if is_option {
            quote!(::const_args::ArgSpec::opt_value(#name))
        } else {
            quote!(::const_args::ArgSpec::positional(#name))
        };
        if is_option {
            spec = quote!(#spec.long(#long));
            if let Some(short) = &opts.short {
                spec = quote!(#spec.short(#short));
            }
        }
        if let Some(action) = opts.action_path.as_ref() {
            spec = quote!(#spec.arg_action(#action));
        }
        if !is_option && (*optional || opts.default_value.is_some()) {
            spec = quote!(#spec.optional());
        }
        if let Some(collection) = collection {
            let (min, mut max) = if let Some(expr) = &opts.num_args {
                num_args_bounds(expr)
            } else if let Some(names) = &opts.value_names {
                let count = names.len();
                (quote!(#count), quote!(#count))
            } else if let Some(capacity) = &collection.capacity {
                (quote!(0usize), quote!(#capacity))
            } else if is_option {
                (quote!(1usize), quote!(usize::MAX))
            } else {
                (quote!(0usize), quote!(usize::MAX))
            };
            if opts.num_args.is_some() || opts.value_names.is_some() {
                if let Some(capacity) = &collection.capacity {
                    max = quote!({
                        let max: usize = #max;
                        assert!(max <= #capacity, "num_args maximum exceeds Vec capacity");
                        max
                    });
                }
            }
            spec = quote!(#spec.num_args(#min, #max));
            if !is_option {
                spec = quote!(#spec.zero_or_more());
            }
            if let Some(delimiter) = opts.value_delimiter {
                spec = quote!(#spec.value_delimiter(#delimiter));
            }
        }
        if let Some(help) = &opts.help {
            spec = quote!(#spec.help(#help));
        }
        if let Some(long_help) = &opts.long_help {
            spec = quote!(#spec.long_help(#long_help));
        }
        let value_name = opts
            .value_name
            .clone()
            .unwrap_or_else(|| kebab(&name).to_uppercase());
        spec = quote!(#spec.value_name(#value_name));
        if let Some(value_names) = &opts.value_names {
            spec = quote!(#spec.value_names(&[#(#value_names),*]));
        }
        if *value_enum {
            spec =
                quote!(#spec.possible_values(<#inner as ::const_args::ValueEnum>::POSSIBLE_VALUES));
        } else if is_numeric(inner) {
            spec = quote!(#spec.allow_negative_values());
        }
        specs.push(spec);
        let enum_value = |value: Tokens| {
            quote!(
                <#inner as ::const_args::ValueEnum>::from_value(#value).map_err(|error| {
                    match error {
                        ::const_args::ArgError::InvalidValue(_, reason) =>
                            ::const_args::ArgError::InvalidValue(#name, reason),
                        error => error,
                    }
                })
            )
        };
        if let Some(collection) = collection {
            let ty = collection.ty;
            declarations.push(quote!(let mut #local: #ty = ::core::default::Default::default();));
            let pattern = if is_option {
                quote!(::const_args::Arg::OptValue(#name, value))
            } else {
                quote!(::const_args::Arg::Positional(#name, value))
            };
            let value = if let Some(parser) = &opts.value_parser {
                quote!((#parser)(value).map_err(|reason| ::const_args::ArgError::InvalidValue(#name, reason)))
            } else if *value_enum {
                enum_value(quote!(value))
            } else if is_fixed_string(inner) {
                quote!(<#inner as ::core::convert::TryFrom<&str>>::try_from(value)
                    .map_err(|_| ::const_args::ArgError::CapacityExceeded(#name)))
            } else if is_numeric(inner) || is_type(inner, "bool") {
                let reason = if is_numeric(inner) {
                    "invalid number"
                } else {
                    "invalid boolean"
                };
                quote!(<#inner as ::core::str::FromStr>::from_str(value)
                    .map_err(|_| ::const_args::ArgError::InvalidValue(#name, #reason)))
            } else {
                quote!(Ok(::core::convert::From::from(value)))
            };
            let push = if collection.capacity.is_some() {
                quote!(if #local.push(value).is_err() {
                    __const_args_error.get_or_insert(::const_args::ArgError::CapacityExceeded(#name));
                })
            } else {
                quote!(#local.push(value);)
            };
            arms.push(quote!(#pattern => {
                match #value {
                    Ok(value) => { #push }
                    Err(error) => { __const_args_error.get_or_insert(error); }
                }
            }));
            assignments.push(quote!(#ident: #local));
        } else if *flag && !matches!(opts.action, Some(ArgAction::Count)) {
            declarations.push(quote!(let mut #local: ::core::option::Option<bool> = None;));
            let flag_value = if matches!(opts.action, Some(ArgAction::SetFalse)) {
                quote!(false)
            } else {
                quote!(true)
            };
            arms.push(quote!(::const_args::Arg::OptFlag(#name) => {
                if #local.is_some() { __const_args_error = Some(::const_args::ArgError::DuplicateArgument(#name)); }
                #local = Some(#flag_value);
            }));
            let default = match &opts.default_value {
                Some(DefaultValue::Typed(Some(expr))) => quote!(#expr),
                Some(DefaultValue::Typed(None)) => {
                    quote!(<bool as ::core::default::Default>::default())
                }
                _ if matches!(opts.action, Some(ArgAction::SetFalse)) => quote!(true),
                _ => quote!(false),
            };
            assignments.push(quote!(#ident: match #local {
                Some(value) => value,
                None => { let value: bool = #default; value },
            }));
        } else if matches!(opts.action, Some(ArgAction::Count)) {
            let default = match &opts.default_value {
                Some(DefaultValue::Typed(Some(expr))) => quote!(#expr),
                _ => quote!(<#inner as ::core::default::Default>::default()),
            };
            declarations.push(quote!(let mut #local: #inner = #default;));
            arms.push(quote!(::const_args::Arg::OptFlag(#name) => {
                #local = #local.saturating_add(1);
            }));
            assignments.push(quote!(#ident: #local));
        } else {
            declarations.push(quote!(let mut #local: ::core::option::Option<#inner> = None;));
            let pattern = if is_option {
                quote!(::const_args::Arg::OptValue(#name, value))
            } else {
                quote!(::const_args::Arg::Positional(#name, value))
            };
            let parse_value = if let Some(parser) = &opts.value_parser {
                Some(
                    quote!((#parser)(value).map_err(|reason| ::const_args::ArgError::InvalidValue(#name, reason))),
                )
            } else if *value_enum {
                Some(enum_value(quote!(value)))
            } else if is_fixed_string(inner) {
                Some(
                    quote!(<#inner as ::core::convert::TryFrom<&str>>::try_from(value)
                    .map_err(|_| ::const_args::ArgError::CapacityExceeded(#name))),
                )
            } else if is_numeric(inner) {
                Some(quote!(<#inner as ::core::str::FromStr>::from_str(value)
                    .map_err(|_| ::const_args::ArgError::InvalidValue(#name, "invalid number"))))
            } else if is_type(inner, "bool") {
                Some(quote!(<#inner as ::core::str::FromStr>::from_str(value)
                    .map_err(|_| ::const_args::ArgError::InvalidValue(#name, "invalid boolean"))))
            } else {
                None
            };
            let convert = if let Some(parse_value) = parse_value {
                quote!(match #parse_value {
                    Ok(value) => Some(value),
                    Err(error) => {
                        __const_args_error.get_or_insert(error);
                        None
                    }
                })
            } else {
                quote!(Some(::core::convert::From::from(value)))
            };
            arms.push(quote!(#pattern => {
                if #local.is_some() { __const_args_error = Some(::const_args::ArgError::DuplicateArgument(#name)); }
                #local = #convert;
            }));
            let default = match &opts.default_value {
                Some(DefaultValue::String(value)) => {
                    Some(if let Some(parser) = &opts.value_parser {
                        quote!((#parser)(#value).map_err(|reason| ::const_args::ArgError::InvalidValue(#name, reason))?)
                    } else if *value_enum {
                        let parsed = enum_value(quote!(#value));
                        quote!(#parsed?)
                    } else if is_fixed_string(inner) {
                        quote!(<#inner as ::core::convert::TryFrom<&str>>::try_from(#value)
                        .map_err(|_| ::const_args::ArgError::CapacityExceeded(#name))?)
                    } else if is_numeric(inner) {
                        quote!(<#inner as ::core::str::FromStr>::from_str(#value)
                        .map_err(|_| ::const_args::ArgError::InvalidValue(#name, "invalid number"))?)
                    } else {
                        quote!(::core::convert::From::from(#value))
                    })
                }
                _ => None,
            };
            if let Some(DefaultValue::Typed(expr)) = &opts.default_value {
                let ty = if *optional {
                    quote!(::core::option::Option<#inner>)
                } else {
                    quote!(#inner)
                };
                let default = match expr {
                    Some(expr) => quote!(#expr),
                    None => quote!(<#ty as ::core::default::Default>::default()),
                };
                let present = if *optional {
                    quote!(Some(value))
                } else {
                    quote!(value)
                };
                assignments.push(quote!(#ident: match #local {
                    Some(value) => #present,
                    None => { let value: #ty = #default; value },
                }));
                continue;
            }
            if *optional {
                if let Some(default) = default {
                    assignments.push(quote!(#ident: Some(match #local {
                        Some(value) => value,
                        None => #default,
                    })));
                } else {
                    assignments.push(quote!(#ident: #local));
                }
            } else if let Some(default) = default {
                assignments.push(quote!(#ident: match #local {
                    Some(value) => value,
                    None => #default,
                }));
            } else {
                assignments
                    .push(quote!(#ident: #local.ok_or(::const_args::ArgError::MissingArgument)?));
            }
        }
    }
    let parser = if let Some(index) = subcommand_index {
        quote! {
            let __const_args_parser = ::const_args::Command::new(
                &const { ::const_args::CommandSpec::new(Self::__const_args_subcommand_specs()[#index].arg_specs()) },
                ::const_args::ParseConfig::new().skip_command(),
            );
        }
    } else {
        let parser_spec = parser_spec(quote!(__CONST_ARGS_SPECS), command_options);
        quote! {
            const __CONST_ARGS_SPECS: &[::const_args::ArgSpec] = &[#(#specs),*];
            const __CONST_ARGS_PARSER_SPEC: ::const_args::CommandSpec = #parser_spec;
            let __const_args_parser = ::const_args::Command::new(
                &__CONST_ARGS_PARSER_SPEC,
                ::const_args::ParseConfig::new(),
            );
        }
    };
    let (parse, observer, conflict_checks) = if conflicts.is_empty() {
        (
            if borrowed {
                format_ident!("parse")
            } else {
                format_ident!("parse_each")
            },
            quote!(),
            quote!(),
        )
    } else {
        let names = fields
            .iter()
            .enumerate()
            .filter(|(_, field)| {
                !field.options.subcommand
                    && (field.flag || field.options.short.is_some() || field.options.long.is_some())
            })
            .map(|(index, field)| {
                let name = field.ident.to_string();
                quote!(#name => __const_args_seen[#index] = true)
            });
        let checks = conflicts.iter().map(|(index, target)| {
            let name = fields[*index].ident.to_string();
            let target_name = fields[*target].ident.to_string();
            quote! {
                if __const_args_seen[#index] && __const_args_seen[#target] {
                    return Err(::const_args::ArgError::ConflictingArguments(#name, #target_name));
                }
            }
        });
        let field_count = fields.len();
        declarations.push(quote!(let mut __const_args_seen = [false; #field_count];));
        (
            if borrowed {
                format_ident!("__const_args_parse_with_option_observer")
            } else {
                format_ident!("__const_args_parse_each_with_option_observer")
            },
            quote!(, |name| match name { #(#names,)* _ => {} }),
            quote!(#(#checks)*),
        )
    };
    let build = quote!(#constructor { #(#assignments),* });
    let tokens = quote! {
        #(#declarations)*
        let mut __const_args_error = None;
        #parser
        __const_args_parser.#parse(&mut __const_args_iter, |arg| {
            match arg {
                #(#arms,)*
                _ => {}
            }
        } #observer)?;
        if let Some(err) = __const_args_error { return Err(err); }
        #conflict_checks
        #sub_parse
        Ok(#build)
    };
    Ok((tokens, specs))
}

fn expand_parser(input: &DeriveInput) -> syn::Result<Tokens> {
    let mut command_options = command_options(&input.attrs)?;
    command_options
        .name
        .get_or_insert_with(|| quote!(::core::env!("CARGO_PKG_NAME")));
    command_options
        .version
        .get_or_insert_with(|| quote!(::core::env!("CARGO_PKG_VERSION")));
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "Parser can only be derived for a struct",
        ));
    };
    if !matches!(data.fields, Fields::Named(_)) {
        return Err(syn::Error::new_spanned(
            &data.fields,
            "Parser requires named fields",
        ));
    }
    let (lt, has_lifetime) = lifetime(input)?;
    validate_lifetimes(&data.fields, &lt, has_lifetime)?;
    let method_lt = if has_lifetime { quote!() } else { quote!(#lt,) };
    let fields = fields_info(&data.fields)?;
    let subcommand_action = fields
        .iter()
        .find(|field| field.options.subcommand)
        .map(|field| {
            let ident = field.ident;
            if field.optional {
                quote! {
                    self.#ident.as_ref().and_then(|__const_args_subcommand| {
                        __const_args_subcommand.__const_args_subcommand_action()
                    })
                }
            } else {
                quote!(self.#ident.__const_args_subcommand_action())
            }
        })
        .unwrap_or_else(|| quote!(None));
    let help_fields: Vec<_> = fields
        .iter()
        .filter(|field| field.options.action == Some(ArgAction::Help))
        .map(|field| field.ident)
        .collect();
    let version_fields: Vec<_> = fields
        .iter()
        .filter(|field| field.options.action == Some(ArgAction::Version))
        .map(|field| field.ident)
        .collect();
    let (borrowed_body, specs) = body(&data.fields, quote!(Self), true, None, &command_options)?;
    let owned_method = if !has_lifetime
        && fields_info(&data.fields)?
            .iter()
            .all(|f| f.options.subcommand || !is_str_ref(f.inner))
    {
        let (owned_body, _) = body(&data.fields, quote!(Self), false, None, &command_options)?;
        quote! {
            pub fn try_parse_owned_from<__ConstArgsIter, __ConstArgsItem>(args: __ConstArgsIter) -> Result<Self, ::const_args::ArgError>
            where
                __ConstArgsIter: ::core::iter::IntoIterator<Item = __ConstArgsItem>,
                __ConstArgsItem: ::core::convert::AsRef<str>,
            {
                let mut __const_args_iter = args.into_iter();
                #owned_body
            }
        }
    } else {
        quote!()
    };
    let ident = &input.ident;
    let mut parser_spec = parser_spec(quote!(Self::__CONST_ARGS_SPECS), &command_options);
    if let Some(field) = fields.iter().find(|field| field.options.subcommand) {
        let subcommand_type = field.inner;
        parser_spec = quote!(
            #parser_spec.subcommand_specs(
                <#subcommand_type>::__const_args_subcommand_specs()
            )
        );
    }
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            const __CONST_ARGS_SPECS: &'static [::const_args::ArgSpec] = &[#(#specs),*];
            const __CONST_ARGS_PARSER_SPEC: ::const_args::CommandSpec = #parser_spec;

            pub fn is_action_help(&self) -> bool {
                false #(|| self.#help_fields)*
            }

            pub fn is_action_version(&self) -> bool {
                false #(|| self.#version_fields)*
            }

            #[doc(hidden)]
            pub fn __const_args_subcommand_action(
                &self,
            ) -> ::core::option::Option<(::const_args::Command, bool)> {
                #subcommand_action
            }

            /// Prints requested help or version information, returning whether it was handled.
            pub async fn handle_help_async<__ConstArgsWriter: ::const_args::__private::embedded_io_async::Write>(
                &self,
                writer: &mut __ConstArgsWriter,
            ) -> ::core::result::Result<bool, __ConstArgsWriter::Error> {
                if self.is_action_help() {
                    Self::command().print_help_async(writer).await?;
                    Ok(true)
                } else if self.is_action_version() {
                    Self::command().print_version_async(writer).await?;
                    Ok(true)
                } else if let Some((command, is_help)) = self.__const_args_subcommand_action() {
                    if is_help {
                        command.print_help_async(writer).await?;
                    } else {
                        command.print_version_async(writer).await?;
                    }
                    Ok(true)
                } else {
                    Ok(false)
                }
            }

            /// Prints requested help or version information, returning whether it was handled.
            pub fn handle_help_blocking<__ConstArgsWriter: ::const_args::__private::embedded_io::Write>(
                &self,
                writer: &mut __ConstArgsWriter,
            ) -> ::core::result::Result<bool, __ConstArgsWriter::Error> {
                if self.is_action_help() {
                    Self::command().print_help_blocking(writer)?;
                    Ok(true)
                } else if self.is_action_version() {
                    Self::command().print_version_blocking(writer)?;
                    Ok(true)
                } else if let Some((command, is_help)) = self.__const_args_subcommand_action() {
                    if is_help {
                        command.print_help_blocking(writer)?;
                    } else {
                        command.print_version_blocking(writer)?;
                    }
                    Ok(true)
                } else {
                    Ok(false)
                }
            }

            /// Parses arguments and prints requested help, version, or a parse error.
            ///
            /// Returns `Some` for normal parsing, `None` after printing, or a writer error.
            pub async fn parse_or_print_async<#method_lt __ConstArgsIter, __ConstArgsWriter>(
                args: __ConstArgsIter,
                writer: &mut __ConstArgsWriter,
            ) -> ::core::result::Result<::core::option::Option<Self>, __ConstArgsWriter::Error>
            where
                __ConstArgsIter: ::core::iter::IntoIterator<Item = &#lt str>,
                __ConstArgsWriter: ::const_args::__private::embedded_io_async::Write,
            {
                match Self::try_parse_from(args) {
                    Ok(parsed) => {
                        if parsed.handle_help_async(writer).await? {
                            Ok(None)
                        } else {
                            Ok(Some(parsed))
                        }
                    }
                    Err(error) => {
                        error.handle_error_async(writer).await?;
                        Ok(None)
                    }
                }
            }

            /// Parses arguments and prints requested help, version, or a parse error.
            ///
            /// Returns `Some` for normal parsing, `None` after printing, or a writer error.
            pub fn parse_or_print_blocking<#method_lt __ConstArgsIter, __ConstArgsWriter>(
                args: __ConstArgsIter,
                writer: &mut __ConstArgsWriter,
            ) -> ::core::result::Result<::core::option::Option<Self>, __ConstArgsWriter::Error>
            where
                __ConstArgsIter: ::core::iter::IntoIterator<Item = &#lt str>,
                __ConstArgsWriter: ::const_args::__private::embedded_io::Write,
            {
                match Self::try_parse_from(args) {
                    Ok(parsed) => {
                        if parsed.handle_help_blocking(writer)? {
                            Ok(None)
                        } else {
                            Ok(Some(parsed))
                        }
                    }
                    Err(error) => {
                        error.handle_error_blocking(writer)?;
                        Ok(None)
                    }
                }
            }

            ::const_args::__const_args_parser_std_methods!([#method_lt] #lt);

            pub fn command() -> ::const_args::Command {
                ::const_args::Command::new(
                    &Self::__CONST_ARGS_PARSER_SPEC,
                    ::const_args::ParseConfig::new(),
                )
            }

            pub fn try_parse_from<#method_lt __ConstArgsIter>(args: __ConstArgsIter) -> Result<Self, ::const_args::ArgError>
            where
                __ConstArgsIter: ::core::iter::IntoIterator<Item = &#lt str>,
            {
                let mut __const_args_iter = args.into_iter();
                #borrowed_body
            }

            #owned_method
        }
    })
}

fn expand_value_enum(input: &DeriveInput) -> syn::Result<Tokens> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "ValueEnum can only be derived for an enum",
        ));
    };
    if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "generic ValueEnum types are not supported",
        ));
    }
    if let Some(attr) = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("value"))
    {
        return Err(syn::Error::new_spanned(
            attr,
            "value attributes are only supported on variants",
        ));
    }
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(
            input,
            "ValueEnum requires at least one variant",
        ));
    }

    let mut seen_names = std::collections::HashSet::new();
    let mut names = Vec::new();
    let mut matches = Vec::new();
    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                variant,
                "ValueEnum variants must be unit variants",
            ));
        }
        let mut name = None;
        for attr in variant
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("value"))
        {
            attr.parse_nested_meta(|meta| {
                if !meta.path.is_ident("name") {
                    return Err(meta.error("unsupported value attribute"));
                }
                if name.is_some() {
                    return Err(meta.error("duplicate name"));
                }
                name = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            })?;
        }
        let name = name.unwrap_or_else(|| kebab(&variant.ident.to_string()));
        if name.is_empty() || !seen_names.insert(name.clone()) {
            return Err(syn::Error::new_spanned(
                variant,
                "empty or duplicate value name",
            ));
        }
        let ident = &variant.ident;
        matches.push(quote!(#name => Ok(Self::#ident)));
        names.push(name);
    }
    let ident = &input.ident;
    Ok(quote! {
        impl ::const_args::ValueEnum for #ident {
            const POSSIBLE_VALUES: &'static [&'static str] = &[#(#names),*];

            fn from_value(value: &str) -> Result<Self, ::const_args::ArgError> {
                match value {
                    #(#matches,)*
                    _ => Err(::const_args::ArgError::InvalidValue("", "unknown value")),
                }
            }
        }
    })
}

fn expand_subcommand(input: &DeriveInput) -> syn::Result<Tokens> {
    for attr in &input.attrs {
        if attr.path().is_ident("arg") || attr.path().is_ident("command") {
            return Err(syn::Error::new_spanned(
                attr,
                "attributes on the subcommand enum are not supported",
            ));
        }
    }
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "Subcommand can only be derived for an enum",
        ));
    };
    let (lt, has_lifetime) = lifetime(input)?;
    let method_lt = if has_lifetime { quote!() } else { quote!(#lt,) };
    let mut names = std::collections::HashSet::new();
    let mut identify = Vec::new();
    let mut borrowed = Vec::new();
    let mut owned = Vec::new();
    let mut commands = Vec::new();
    let mut commands_for_self = Vec::new();
    let mut subcommand_specs = Vec::new();
    let mut subcommand_action_arms = Vec::new();
    let mut help_arms = Vec::new();
    let mut version_arms = Vec::new();
    let mut can_own = !has_lifetime;
    for (index, variant) in data.variants.iter().enumerate() {
        validate_lifetimes(&variant.fields, &lt, has_lifetime)?;
        let opts = options(&variant.attrs, &variant.ident.to_string())?;
        if opts.short.is_some()
            || opts.long.is_some()
            || opts.help.is_some()
            || opts.long_help.is_some()
            || opts.value_name.is_some()
            || opts.value_names.is_some()
            || opts.value_parser.is_some()
            || opts.action.is_some()
            || opts.default_value.is_some()
            || opts.subcommand
            || opts.value_enum
            || opts.num_args.is_some()
            || opts.value_delimiter.is_some()
            || opts.conflicts_with.is_some()
        {
            return Err(syn::Error::new_spanned(
                variant,
                "unsupported attributes on subcommand variant",
            ));
        }
        let name = opts
            .name
            .unwrap_or_else(|| kebab(&variant.ident.to_string()));
        if name.is_empty() || !names.insert(name.clone()) {
            return Err(syn::Error::new_spanned(
                variant,
                "empty or duplicate subcommand name",
            ));
        }
        let variant_ident = &variant.ident;
        identify.push(quote!(#name => Ok(#index)));
        let constructor = quote!(Self::#variant_ident);
        let (parse, specs) = body(
            &variant.fields,
            constructor.clone(),
            true,
            Some(index),
            &CommandOptions::default(),
        )?;
        let fields = fields_info(&variant.fields)?;
        let mut subcommand_spec =
            quote!(::const_args::SubcommandSpec::new(SPECS).name(#name));
        if let Some((about, long_about)) = doc_comment(&variant.attrs) {
            subcommand_spec = quote!(#subcommand_spec.about(#about));
            if let Some(long_about) = long_about {
                subcommand_spec = quote!(#subcommand_spec.long_about(#long_about));
            }
        }
        subcommand_specs.push(quote!({
            const SPECS: &[::const_args::ArgSpec] = &[#(#specs),*];
            #subcommand_spec
        }));
        commands.push(quote!(#name => {
            Ok(::const_args::Command::new(
                &const { ::const_args::CommandSpec::new(Self::__const_args_subcommand_specs()[#index].arg_specs()) },
                ::const_args::ParseConfig::new().skip_command(),
            ))
        }));
        let command_pattern = match &variant.fields {
            Fields::Unit => quote!(Self::#variant_ident),
            Fields::Named(_) => quote!(Self::#variant_ident { .. }),
            Fields::Unnamed(_) => unreachable!(),
        };
        commands_for_self.push(quote!(#command_pattern => {
            ::const_args::Command::new(
                &const { ::const_args::CommandSpec::new(Self::__const_args_subcommand_specs()[#index].arg_specs()) },
                ::const_args::ParseConfig::new().skip_command(),
            )
        }));
        borrowed.push(quote!(#index => { #parse }));
        if let Some(field) = fields.iter().find(|field| field.options.subcommand) {
            let field_ident = field.ident;
            let nested_action = if field.optional {
                quote!(#field_ident.as_ref().and_then(|__const_args_subcommand| {
                    __const_args_subcommand.__const_args_subcommand_action()
                }))
            } else {
                quote!(#field_ident.__const_args_subcommand_action())
            };
            subcommand_action_arms.push(quote!(
                Self::#variant_ident { #field_ident, .. } => #nested_action
            ));
        } else {
            let pattern = match &variant.fields {
                Fields::Unit => quote!(Self::#variant_ident),
                Fields::Named(_) => quote!(Self::#variant_ident { .. }),
                Fields::Unnamed(_) => unreachable!(),
            };
            subcommand_action_arms.push(quote!(#pattern => None));
        }
        for (action, arms) in [
            (ArgAction::Help, &mut help_arms),
            (ArgAction::Version, &mut version_arms),
        ] {
            let names: Vec<_> = fields
                .iter()
                .filter(|field| field.options.action == Some(action))
                .map(|field| field.ident)
                .collect();
            let pattern = match &variant.fields {
                Fields::Unit => quote!(Self::#variant_ident),
                Fields::Named(_) => quote!(Self::#variant_ident { #(#names,)* .. }),
                Fields::Unnamed(_) => unreachable!(),
            };
            arms.push(quote!(#pattern => false #(|| *#names)*));
        }
        if fields
            .iter()
            .any(|f| !f.options.subcommand && is_str_ref(f.inner))
        {
            can_own = false;
        }
        let (parse, _) = body(
            &variant.fields,
            constructor,
            false,
            Some(index),
            &CommandOptions::default(),
        )?;
        owned.push(quote!(#index => { #parse }));
    }
    let owned_method = if can_own {
        quote! {
            #[doc(hidden)]
            pub fn __const_args_parse_owned<__ConstArgsIter, __ConstArgsItem>(index: usize, iter: &mut __ConstArgsIter) -> Result<Self, ::const_args::ArgError>
            where
                __ConstArgsIter: ::core::iter::Iterator<Item = __ConstArgsItem>,
                __ConstArgsItem: ::core::convert::AsRef<str>,
            {
                let mut __const_args_iter = iter;
                match index {
                    #(#owned,)*
                    _ => Err(::const_args::ArgError::UnknownSubcommand),
                }
            }
        }
    } else {
        quote!()
    };
    let ident = &input.ident;
    let help_body = if help_arms.is_empty() {
        quote!(false)
    } else {
        quote!(match self { #(#help_arms,)* })
    };
    let version_body = if version_arms.is_empty() {
        quote!(false)
    } else {
        quote!(match self { #(#version_arms,)* })
    };
    let subcommand_action_body = quote! {
        if self.is_action_help() {
            Some((self.__const_args_command(), true))
        } else if self.is_action_version() {
            Some((self.__const_args_command(), false))
        } else {
            match self {
                #(#subcommand_action_arms,)*
            }
        }
    };
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            pub fn is_action_help(&self) -> bool {
                #help_body
            }

            pub fn is_action_version(&self) -> bool {
                #version_body
            }

            pub fn command_for(name: &str) -> Result<::const_args::Command, ::const_args::ArgError> {
                match name {
                    #(#commands,)*
                    _ => Err(::const_args::ArgError::UnknownSubcommand),
                }
            }

            #[doc(hidden)]
            pub const fn __const_args_subcommand_specs(
            ) -> &'static [::const_args::SubcommandSpec] {
                static SUBCOMMAND_SPECS: &[::const_args::SubcommandSpec] = &[
                    #(#subcommand_specs,)*
                ];
                SUBCOMMAND_SPECS
            }

            #[doc(hidden)]
            pub fn __const_args_command(&self) -> ::const_args::Command {
                match self {
                    #(#commands_for_self,)*
                }
            }

            #[doc(hidden)]
            pub fn __const_args_subcommand_action(
                &self,
            ) -> ::core::option::Option<(::const_args::Command, bool)> {
                #subcommand_action_body
            }

            #[doc(hidden)]
            pub fn __const_args_identify(name: &str) -> Result<usize, ::const_args::ArgError> {
                match name {
                    #(#identify,)*
                    _ => Err(::const_args::ArgError::UnknownSubcommand),
                }
            }

            #[doc(hidden)]
            pub fn __const_args_parse_borrowed<#method_lt __ConstArgsIter>(index: usize, iter: &mut __ConstArgsIter) -> Result<Self, ::const_args::ArgError>
            where
                __ConstArgsIter: ::core::iter::Iterator<Item = &#lt str>,
            {
                let mut __const_args_iter = iter;
                match index {
                    #(#borrowed,)*
                    _ => Err(::const_args::ArgError::UnknownSubcommand),
                }
            }

            #owned_method
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_command_metadata_is_applied_to_all_generated_parsers() {
        let input: DeriveInput = syn::parse_quote! {
            #[command(name = "my-app", version = "1.2", author = "Author")]
            #[command(about = "Summary", long_about = "Details")]
            struct Args { value: String }
        };
        let expanded = expand_parser(&input).unwrap().to_string();
        for expected in [
            quote!(.name("my-app")),
            quote!(.version("1.2")),
            quote!(.author("Author")),
            quote!(.about("Summary")),
            quote!(.long_about("Details")),
        ] {
            assert_eq!(expanded.matches(&expected.to_string()).count(), 3);
        }
    }

    #[test]
    fn parser_command_doc_comments_follow_field_help_rules() {
        for (attributes, about, long_about) in [
            (
                "/// Summary.\n/// More detail.\n#[command()]",
                "Summary.\nMore detail.",
                "Summary.\nMore detail.",
            ),
            (
                "/// Summary.\n///\n/// More detail.\n#[command()]",
                "Summary.",
                "Summary.\n\nMore detail.",
            ),
            (
                "/// Summary.\n///\n/// More detail.\n#[command(about = \"Custom summary\")]",
                "Custom summary",
                "Summary.\n\nMore detail.",
            ),
            (
                "#[command(long_about = \"Custom details\")]\n/// Summary.\n///\n/// More detail.",
                "Summary.",
                "Custom details",
            ),
            (
                "/// Summary.\n#[command(about = \"\", long_about = \"Custom details\")]",
                "",
                "Custom details",
            ),
        ] {
            let input: DeriveInput =
                syn::parse_str(&format!("{attributes}\nstruct Args {{ value: String }}")).unwrap();
            let expanded = expand_parser(&input).unwrap().to_string();
            assert_eq!(
                expanded
                    .matches(&quote!(.about(#about)).to_string())
                    .count(),
                3
            );
            assert_eq!(
                expanded
                    .matches(&quote!(.long_about(#long_about)).to_string())
                    .count(),
                3
            );
        }

        let input: DeriveInput = syn::parse_quote! {
            #[doc = ""]
            #[command()]
            struct Args { value: String }
        };
        let expanded = expand_parser(&input).unwrap().to_string();
        assert!(!expanded.contains(". about"));
        assert!(!expanded.contains(". long_about"));
    }

    #[test]
    fn parser_command_defaults_missing_name_and_version_to_cargo_metadata() {
        let cargo_name = quote!(.name(::core::env!("CARGO_PKG_NAME"))).to_string();
        let cargo_version = quote!(.version(::core::env!("CARGO_PKG_VERSION"))).to_string();
        for (attr, expected_name, expected_version) in [
            ("", cargo_name.clone(), cargo_version.clone()),
            ("#[command()]", cargo_name.clone(), cargo_version.clone()),
            (
                "#[command(name = \"custom\")]",
                quote!(.name("custom")).to_string(),
                cargo_version.clone(),
            ),
            (
                "#[command(version = \"2\")]",
                cargo_name.clone(),
                quote!(.version("2")).to_string(),
            ),
            (
                "#[command(name = \"\", version = \"\")]",
                quote!(.name("")).to_string(),
                quote!(.version("")).to_string(),
            ),
        ] {
            let input: DeriveInput =
                syn::parse_str(&format!("{attr} struct Args {{ value: String }}")).unwrap();
            let expanded = expand_parser(&input).unwrap().to_string();
            assert_eq!(expanded.matches(&expected_name).count(), 3, "{attr}");
            assert_eq!(expanded.matches(&expected_version).count(), 3, "{attr}");
            if expected_name != cargo_name {
                assert!(!expanded.contains(&cargo_name), "{attr}");
            }
            if expected_version != cargo_version {
                assert!(!expanded.contains(&cargo_version), "{attr}");
            }
        }
    }

    #[test]
    fn subcommand_specs_do_not_inherit_cargo_metadata() {
        let input: DeriveInput = syn::parse_quote!(
            enum Commands {
                Add { flag: bool },
            }
        );
        let expanded = expand_subcommand(&input).unwrap().to_string();
        assert!(!expanded.contains("CARGO_PKG_NAME"));
        assert!(!expanded.contains("CARGO_PKG_VERSION"));
    }

    #[test]
    fn subcommand_parsers_reuse_argument_specs() {
        let input: DeriveInput = syn::parse_quote! {
            enum Commands {
                First { flag: bool },
                Second { value: u32 },
                Empty,
            }
        };
        let expanded = expand_subcommand(&input).unwrap().to_string();
        for spec in [
            quote!(::const_args::ArgSpec::opt_flag("flag")),
            quote!(::const_args::ArgSpec::positional("value")),
        ] {
            assert_eq!(expanded.matches(&spec.to_string()).count(), 1);
        }
        for index in 0usize..3 {
            let reference = quote!(Self::__const_args_subcommand_specs()[#index].arg_specs());
            assert_eq!(expanded.matches(&reference.to_string()).count(), 4);
        }

        let input: DeriveInput = syn::parse_quote! {
            enum Borrowed<'a> {
                Run { value: &'a str },
            }
        };
        let expanded = expand_subcommand(&input).unwrap().to_string();
        let spec = quote!(::const_args::ArgSpec::positional("value"));
        let index = 0usize;
        let reference = quote!(Self::__const_args_subcommand_specs()[#index].arg_specs());
        assert_eq!(expanded.matches(&spec.to_string()).count(), 1);
        assert_eq!(expanded.matches(&reference.to_string()).count(), 3);
    }

    #[test]
    fn parser_command_rejects_invalid_attributes() {
        for source in [
            "#[command(name = \"one\", name = \"two\")] struct Args {}",
            "#[command(about = \"one\")] #[command(about = \"two\")] struct Args {}",
            "#[command(version)] struct Args {}",
            "#[command(author = 42)] struct Args {}",
            "#[command(subcommand)] struct Args {}",
            "#[command(unknown = \"value\")] struct Args {}",
            "#[arg(help = \"value\")] struct Args {}",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
    }

    #[test]
    fn conflicts_with_rejects_invalid_fields() {
        for source in [
            r#"struct Args { #[arg(conflicts_with = "missing")] flag: bool }"#,
            r#"struct Args { #[arg(conflicts_with = "flag")] flag: bool }"#,
            r#"struct Args { #[arg(conflicts_with = "value")] flag: bool, value: String }"#,
            r#"struct Args { #[arg(conflicts_with = "flag")] value: String, flag: bool }"#,
            r#"struct Args { #[arg(conflicts_with = "command")] flag: bool, #[command(subcommand)] command: Command }"#,
            r#"struct Args { #[arg(conflicts_with = "other", conflicts_with = "other")] flag: bool, other: bool }"#,
            r#"struct Args { #[arg(conflicts_with = 1)] flag: bool }"#,
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }

        let input: DeriveInput = syn::parse_quote! {
            enum Commands {
                #[arg(conflicts_with = "other")]
                Run,
            }
        };
        assert!(expand_subcommand(&input).is_err());
    }

    #[test]
    fn rejects_ambiguous_and_unsupported_fields() {
        for source in [
            "struct Args<'a> { optional: Option<&'a str>, required: &'a str }",
            "struct Args<'a> { optional: Option<&'a str>, #[command(subcommand)] command: Command }",
            "struct Args { value: Option<bool> }",
            "struct Args { value: &'static str }",
            "struct Args { #[arg(action = \"append\")] value: String }",
            "struct Args { #[arg(action = unknown)] value: bool }",
            "struct Args { #[arg(action = ArgAction::SetFalse)] value: String }",
            "struct Args { #[arg(action = ArgAction::Help)] help: u8 }",
            "struct Args { #[arg(action = ArgAction::Version)] version: Option<bool> }",
            "struct Args { #[arg(action_help)] help: bool }",
            "struct Args { #[arg(action_version)] version: bool }",
            "struct Args { #[arg(action_help, action_version)] value: bool }",
            "struct Args { #[arg(action = ArgAction::Help, action_help)] value: bool }",
            "struct Args { #[arg(action_help, action = ArgAction::Help)] value: bool }",
            "struct Args { #[arg(action_help)] #[arg(action_help)] value: bool }",
            "struct Args { #[arg(action-help)] value: bool }",
            "struct Args { #[arg(action-version)] value: bool }",
            "struct Args { #[arg(action-other)] value: bool }",
            "struct Args { #[arg(short = '-')] value: bool }",
            "struct Args { #[arg(short = ' ')] value: bool }",
            "struct Args { #[arg(short = 'a')] one: bool, #[arg(short = 'a')] two: bool }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
    }

    #[test]
    fn action_values_set_the_corresponding_spec_actions() {
        let input: DeriveInput = syn::parse_quote! {
            struct Args {
                #[arg(action = set)]
                set: String,
                #[arg(action = set_true)]
                set_true: bool,
                #[arg(action = set_false)]
                set_false: bool,
                #[arg(action = count)]
                count: u8,
                #[arg(action = help)]
                help: bool,
                #[arg(action = version)]
                version: bool,
            }
        };
        let expanded = expand_parser(&input).unwrap().to_string();
        assert!(expanded.contains(&quote!(.arg_action(::const_args::ArgAction::Set)).to_string()));
        assert!(
            expanded.contains(&quote!(.arg_action(::const_args::ArgAction::SetTrue)).to_string())
        );
        assert!(
            expanded.contains(&quote!(.arg_action(::const_args::ArgAction::SetFalse)).to_string())
        );
        assert!(
            expanded.contains(&quote!(.arg_action(::const_args::ArgAction::Count)).to_string())
        );
        assert!(expanded.contains(&quote!(.arg_action(::const_args::ArgAction::Help)).to_string()));
        assert!(
            expanded.contains(&quote!(.arg_action(::const_args::ArgAction::Version)).to_string())
        );
    }

    #[test]
    fn value_parser_rejects_conflicting_or_unsupported_attributes() {
        for source in [
            "struct Args { #[arg(value_parser = parse, value_parser = parse)] value: u8 }",
            "struct Args { #[arg(value_enum, value_parser = parse)] value: Mode }",
            "struct Args { #[arg(value_parser = parse)] #[command(subcommand)] command: Command }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
        let input: DeriveInput =
            syn::parse_str("enum Commands { #[arg(value_parser = parse)] Run }").unwrap();
        assert!(expand_subcommand(&input).is_err());
    }

    #[test]
    fn subcommand_field_allows_doc_comments() {
        let input: DeriveInput = syn::parse_quote! {
            struct Args {
                /// Select a subcommand.
                #[command(subcommand)]
                command: Commands,
            }
        };
        let expanded = expand_parser(&input).unwrap().to_string();
        assert!(expanded.contains("Select a subcommand."));
    }

    #[test]
    fn typed_defaults_reject_duplicates_conflicts_and_invalid_placements() {
        for source in [
            "struct Args { #[arg(default_value_t, default_value_t = 1)] value: u8 }",
            "struct Args { #[arg(default_value = \"1\", default_value_t = 1)] value: u8 }",
            "struct Args { #[arg(default_value_t = 1, default_value = \"1\")] value: u8 }",
            "struct Args { #[arg(default_value_t =)] value: u8 }",
            "struct Args { #[arg(default_value_t)] #[command(subcommand)] command: Command }",
            "struct Args { #[arg(default_value_t)] optional: u8, required: u8 }",
            "struct Args { #[arg(default_value_t)] optional: u8, #[command(subcommand)] command: Command }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
        let input: DeriveInput = syn::parse_quote! {
            enum Commands { #[arg(default_value_t)] List }
        };
        assert!(expand_subcommand(&input).is_err());
    }

    #[test]
    fn vector_attributes_reject_invalid_uses() {
        for source in [
            "struct Args { #[arg(num_args = 2)] value: u8 }",
            "struct Args { #[arg(value_delimiter = ',')] value: String }",
            "struct Args { #[arg(num_args = 1, num_args = 2)] values: Vec<u8> }",
            "struct Args { #[arg(value_delimiter = ',', value_delimiter = ';')] values: Vec<u8> }",
            "struct Args { #[arg(default_value = \"1\")] values: Vec<u8> }",
            "struct Args { values: Option<Vec<u8>> }",
            "struct Args { values: Vec<u8>, required: String }",
            "struct Args { values: Vec<u8>, #[command(subcommand)] command: Command }",
            "struct Args { #[arg(num_args = 2)] #[command(subcommand)] command: Command }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
    }

    #[test]
    fn value_names_reject_invalid_uses() {
        for source in [
            "struct Args { #[arg(value_names = [])] values: Vec<u8> }",
            "struct Args { #[arg(value_names = [\"\"])] values: Vec<u8> }",
            "struct Args { #[arg(value_names = [1])] values: Vec<u8> }",
            "struct Args { #[arg(value_names = [\"A\"], value_names = [\"B\"])] values: Vec<u8> }",
            "struct Args { #[arg(value_name = \"A\", value_names = [\"B\"])] value: u8 }",
            "struct Args { #[arg(value_names = [\"A\", \"B\"])] value: u8 }",
            "struct Args { #[arg(value_names = [\"A\"])] flag: bool }",
            "struct Args { #[arg(value_names = [\"A\"])] #[command(subcommand)] command: Command }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_parser(&input).is_err(), "{source}");
        }
        let input: DeriveInput = syn::parse_quote! {
            enum Commands { #[arg(value_names = ["A"])] List }
        };
        assert!(expand_subcommand(&input).is_err());
    }

    #[test]
    fn value_enum_rejects_unsupported_and_ambiguous_definitions() {
        for source in [
            "struct Mode {}",
            "enum Mode {}",
            "enum Mode { Value(u8) }",
            "enum Mode { Value { inner: u8 } }",
            "enum Mode { SafeMode, Safe_Mode }",
            "enum Mode { #[value(name = \"\")] Value }",
            "enum Mode { #[value(name = \"same\")] One, #[value(name = \"same\")] Two }",
            "enum Mode { #[value(name = \"one\", name = \"two\")] Value }",
            "enum Mode { #[value(skip)] Value }",
            "#[value(name = \"mode\")] enum Mode { Value }",
        ] {
            let input: DeriveInput = syn::parse_str(source).unwrap();
            assert!(expand_value_enum(&input).is_err(), "{source}");
        }
        let input: DeriveInput =
            syn::parse_str("struct Args { #[arg(value_enum, value_enum)] value: Mode }").unwrap();
        assert!(expand_parser(&input).is_err());
    }

    #[test]
    fn converts_variant_names_to_kebab_case() {
        assert_eq!(kebab("HTTPServer"), "http-server");
        assert_eq!(kebab("RemoveItem"), "remove-item");
        assert_eq!(kebab("r#type"), "type");
    }

    #[test]
    fn doc_comment_uses_blank_second_line_as_separator() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote!(#[doc = "First line."]),
            syn::parse_quote!(#[doc = ""]),
            syn::parse_quote!(#[doc = "Long help."]),
            syn::parse_quote!(#[doc = "More detail."]),
        ];

        assert_eq!(
            doc_comment(&attrs),
            Some((
                String::from("First line."),
                Some(String::from("First line.\n\nLong help.\nMore detail."))
            ))
        );
    }

    #[test]
    fn doc_comment_without_blank_second_line_uses_all_lines_for_both() {
        let attrs: Vec<Attribute> = vec![
            syn::parse_quote!(#[doc = "First line."]),
            syn::parse_quote!(#[doc = "Second line."]),
        ];
        let help = String::from("First line.\nSecond line.");

        assert_eq!(doc_comment(&attrs), Some((help.clone(), Some(help))));
    }
}
