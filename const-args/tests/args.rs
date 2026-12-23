#![no_std]

extern crate alloc;

use const_args::{unquote, Args};

#[test]
fn args_test() {
    let cases = [
        (r#"arg1 arg2 "arg 3""#, r#"[arg1] [arg2] ["arg 3"]"#),
        (r#"  echo "hello world" "" tail  "#, r#"[echo] ["hello world"] [""] [tail]"#),
        (r#"first "second third"#, r#"[first] ["second third]"#),
        (r#"unclosed "quote test"#, r#"[unclosed] ["quote test]"#),
        (r#"mixed "quotes" test"#, r#"[mixed] ["quotes"] [test]"#),
        (r#"no quotes here"#, r#"[no] [quotes] [here]"#),
        (r#""  quote  ""#, r#"["  quote  "]"#),
        (r#"trailing space "#, r#"[trailing] [space]"#),
        (r#"leading space"#, r#"[leading] [space]"#),
        (r#""abcdefg"hijkl"#, r#"["abcdefg"hijkl]"#),
        (r#""abcdefg"hijkl hoge"#, r#"["abcdefg"hijkl] [hoge]"#),
        (r#""abcdefg"hijkl " hoge  ""#, r#"["abcdefg"hijkl] [" hoge  "]"#),
        (r#""abcdefg"hijkl " hoge  "AAA"#, r#"["abcdefg"hijkl] [" hoge  "AAA]"#),
    ];
    let mut result = alloc::string::String::new();
    for (line, expected) in cases {
        let mut args = Args::new(line);
        result.clear();
        while let Some(arg) = args.next() {
            if !result.is_empty() { result.push(' '); }
            result.push('[');
            result.push_str(arg);
            result.push(']');
        }
        assert_eq!(result, expected);
    }
}

#[test]
fn unquote_test() {
    assert_eq!(unquote(r#""hello""#), "hello");
    assert_eq!(unquote(r#"'world'"#), "world");
    assert_eq!(unquote(r#"noquotes"#), "noquotes");
    assert_eq!(unquote(r#""mixed'"#), r#""mixed'"#);
}
