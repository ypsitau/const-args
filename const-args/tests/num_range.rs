use const_args::{NumRange, NumRangeError};

#[test]
fn expands_values_and_ranges_in_order() {
    let values: Vec<_> = NumRange::<u8>::new("0,1,3,5,1-3,5:7,5-1,3-3")
        .unwrap()
        .collect();
    assert_eq!(values, [0, 1, 3, 5, 1, 2, 3, 5, 6, 7, 5, 4, 3, 2, 1, 3]);
}

#[test]
fn omitted_endpoints_use_configured_defaults() {
    let values: Vec<_> = NumRange::<u8>::with_bounds("-5, 3-, :2, 8:", 1, 9)
        .unwrap()
        .collect();
    assert_eq!(values, [1, 2, 3, 4, 5, 3, 4, 5, 6, 7, 8, 9, 1, 2, 8, 9]);
    assert_eq!(
        NumRange::<u8>::with_bounds("-", 2, 4)
            .unwrap()
            .collect::<Vec<_>>(),
        [2, 3, 4]
    );
    assert_eq!(
        NumRange::<u8>::new("-2,254-").unwrap().collect::<Vec<_>>(),
        [0, 1, 2, 254, 255]
    );
}

#[test]
fn signed_colon_ranges_and_integer_limits() {
    let values: Vec<_> = NumRange::<i8>::new("-2:1,1:-2,-5:-5,-128:-127,127:126")
        .unwrap()
        .collect();
    assert_eq!(
        values,
        [-2, -1, 0, 1, 1, 0, -1, -2, -5, -128, -127, 127, 126]
    );
    assert_eq!(
        NumRange::<i8>::with_bounds("-5", -7, 7)
            .unwrap()
            .collect::<Vec<_>>(),
        [-7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5]
    );
}

#[test]
fn validates_the_entire_expression_before_iteration() {
    for input in ["", " ", ",1", "1,", "1,,2", "1-2-3", "1:2:3", "1--2"] {
        assert_eq!(
            NumRange::<i8>::new(input).unwrap_err(),
            NumRangeError::InvalidSyntax,
            "{input}"
        );
    }
    for input in ["x", "1,no", "256", "1:256", "1-2:3"] {
        assert_eq!(
            NumRange::<u8>::new(input).unwrap_err(),
            NumRangeError::InvalidNumber,
            "{input}"
        );
    }
    assert_eq!(
        NumRange::<u8>::with_bounds("1", 5, 4).unwrap_err(),
        NumRangeError::InvalidBounds
    );
}

#[test]
fn iterates_lazily_and_retains_source() {
    let source = String::from(" 0 : 255 , 7 ");
    let mut range = NumRange::<u8>::new(&source).unwrap();
    assert_eq!(range.to_string(), source);
    assert_eq!(range.next(), Some(0));
    let mut copy = range;
    assert_eq!(range.next(), Some(1));
    assert_eq!(copy.next(), Some(1));
    assert_eq!(copy.last(), Some(7));

    let mut single = NumRange::<u8>::new("255").unwrap();
    assert_eq!(single.next(), Some(255));
    assert_eq!(single.next(), None);
    assert_eq!(single.next(), None);
}
