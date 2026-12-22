use const_args::Parser;

#[derive(Debug, PartialEq, Parser)]
struct AllNumericTypes {
    #[arg(long)] u8_value: u8,
    #[arg(long)] u16_value: u16,
    #[arg(long)] u32_value: u32,
    #[arg(long)] u64_value: u64,
    #[arg(long)] u128_value: u128,
    #[arg(long)] usize_value: usize,
    #[arg(long)] i8_value: i8,
    #[arg(long)] i16_value: i16,
    #[arg(long)] i32_value: i32,
    #[arg(long)] i64_value: i64,
    #[arg(long)] i128_value: i128,
    #[arg(long)] isize_value: isize,
    #[arg(long)] f32_value: f32,
    #[arg(long)] f64_value: f64,
}

#[test]
fn all_numeric_primitives_are_supported() {
    let args = [
        "app", "--u8-value", "1", "--u16-value", "2", "--u32-value", "3",
        "--u64-value", "4", "--u128-value", "5", "--usize-value", "6",
        "--i8-value", "-1", "--i16-value", "-2", "--i32-value", "-3",
        "--i64-value", "-4", "--i128-value", "-5", "--isize-value", "-6",
        "--f32-value", "-0.5", "--f64-value", "1.25",
    ];
    let parsed = AllNumericTypes::try_parse_from(args).unwrap();
    assert_eq!(parsed, AllNumericTypes {
        u8_value: 1, u16_value: 2, u32_value: 3, u64_value: 4, u128_value: 5,
        usize_value: 6, i8_value: -1, i16_value: -2, i32_value: -3,
        i64_value: -4, i128_value: -5, isize_value: -6, f32_value: -0.5, f64_value: 1.25,
    });
}
