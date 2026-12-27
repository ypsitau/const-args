#![no_std]

extern crate alloc;

use const_args::{unquote, ArgTokenizer};

fn render_args(line: &str) -> alloc::string::String {
    let mut result = alloc::string::String::new();
    for arg in ArgTokenizer::new(line) {
        if !result.is_empty() { result.push(' '); }
        result.push('[');
        result.push_str(arg);
        result.push(']');
    }
    result
}

#[test]
fn args_test() {
    assert_eq!(render_args(r#"arg1 arg2 "arg 3""#), r#"[arg1] [arg2] ["arg 3"]"#);
    assert_eq!(render_args(r#"  echo "hello world" "" tail  "#), r#"[echo] ["hello world"] [""] [tail]"#);
    assert_eq!(render_args(r#"first "second third"#), r#"[first] ["second third]"#);
    assert_eq!(render_args(r#"unclosed "quote test"#), r#"[unclosed] ["quote test]"#);
    assert_eq!(render_args(r#"mixed "quotes" test"#), r#"[mixed] ["quotes"] [test]"#);
    assert_eq!(render_args(r#"no quotes here"#), r#"[no] [quotes] [here]"#);
    assert_eq!(render_args(r#""  quote  ""#), r#"["  quote  "]"#);
    assert_eq!(render_args(r#"trailing space "#), r#"[trailing] [space]"#);
    assert_eq!(render_args(r#"leading space"#), r#"[leading] [space]"#);
    assert_eq!(render_args(r#""abcdefg"hijkl"#), r#"["abcdefg"hijkl]"#);
    assert_eq!(render_args(r#""abcdefg"hijkl hoge"#), r#"["abcdefg"hijkl] [hoge]"#);
    assert_eq!(render_args(r#""abcdefg"hijkl " hoge  ""#), r#"["abcdefg"hijkl] [" hoge  "]"#);
    assert_eq!(render_args(r#""abcdefg"hijkl " hoge  "AAA"#), r#"["abcdefg"hijkl] [" hoge  "AAA]"#);
}

#[test]
fn unquote_test() {
    assert_eq!(unquote(r#""hello""#), "hello");
    assert_eq!(unquote(r#"'world'"#), "world");
    assert_eq!(unquote(r#"noquotes"#), "noquotes");
    assert_eq!(unquote(r#""mixed'"#), r#""mixed'"#);
}
