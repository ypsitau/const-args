use core::{fmt, str::FromStr};

mod private {
    pub trait Sealed {}
}

/// An integer type supported by [`NumRange`].
pub trait NumRangeNumber: private::Sealed + Copy + Ord + FromStr {
    /// The smallest value of this type.
    const MIN: Self;
    /// The largest value of this type.
    const MAX: Self;

    #[doc(hidden)]
    fn next_number(self) -> Self;
    #[doc(hidden)]
    fn previous_number(self) -> Self;
}

macro_rules! impl_num_range_number {
    ($($ty:ty),* $(,)?) => {
        $(
            impl private::Sealed for $ty {}
            impl NumRangeNumber for $ty {
                const MIN: Self = Self::MIN;
                const MAX: Self = Self::MAX;

                fn next_number(self) -> Self { self + 1 }
                fn previous_number(self) -> Self { self - 1 }
            }
        )*
    };
}

impl_num_range_number!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

/// An error in a numeric range expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumRangeError {
    /// The expression contains an empty entry or multiple separators.
    InvalidSyntax,
    /// A number is invalid or does not fit in the requested integer type.
    InvalidNumber,
    /// The minimum is greater than the maximum.
    InvalidBounds,
}

impl fmt::Display for NumRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidSyntax => "invalid numeric range syntax",
            Self::InvalidNumber => "invalid number in numeric range",
            Self::InvalidBounds => "numeric range minimum exceeds maximum",
        })
    }
}

impl core::error::Error for NumRangeError {}

/// Lazily expands comma-separated integers and inclusive ranges.
///
/// Ranges use `-` or `:` as a separator. Missing endpoints use the configured
/// minimum or maximum. Since `-5` means a range with a missing start, use a
/// colon for negative endpoints; `-5:-5` represents the single value `-5`.
/// Whitespace around entries and endpoints is ignored.
///
/// ```
/// use const_args::NumRange;
///
/// let values: Vec<_> = NumRange::<u8>::new("1-3,5,9:7")?.collect();
/// assert_eq!(values, [1, 2, 3, 5, 9, 8, 7]);
/// # Ok::<(), const_args::NumRangeError>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct NumRange<'a, T> {
    src: &'a str,
    ibyte: usize,
    max_num: T,
    min_num: T,
    active: Option<(T, T)>,
}

impl<'a, T: NumRangeNumber> NumRange<'a, T> {
    /// Creates an iterator using the integer type's limits for missing endpoints.
    pub fn new(src: &'a str) -> Result<Self, NumRangeError> {
        Self::with_bounds(src, T::MIN, T::MAX)
    }

    /// Creates an iterator with defaults for omitted range endpoints.
    ///
    /// These defaults do not restrict explicitly specified values.
    pub fn with_bounds(src: &'a str, min_num: T, max_num: T) -> Result<Self, NumRangeError> {
        if min_num > max_num {
            return Err(NumRangeError::InvalidBounds);
        }

        for entry in src.split(',') {
            Self::parse_entry(entry, min_num, max_num)?;
        }

        Ok(Self {
            src,
            ibyte: 0,
            max_num,
            min_num,
            active: None,
        })
    }

    fn parse_entry(entry: &str, min_num: T, max_num: T) -> Result<(T, T), NumRangeError> {
        let entry = entry.trim();
        if entry.is_empty() {
            return Err(NumRangeError::InvalidSyntax);
        }

        let range = if let Some((start, end)) = entry.split_once(':') {
            if end.contains(':') {
                return Err(NumRangeError::InvalidSyntax);
            }
            Some((start, end))
        } else if let Some((start, end)) = entry.split_once('-') {
            if end.contains('-') {
                return Err(NumRangeError::InvalidSyntax);
            }
            Some((start, end))
        } else {
            None
        };

        let parse = |value: &str| {
            value
                .trim()
                .parse::<T>()
                .map_err(|_| NumRangeError::InvalidNumber)
        };
        match range {
            Some((start, end)) => {
                let start = if start.trim().is_empty() {
                    min_num
                } else {
                    parse(start)?
                };
                let end = if end.trim().is_empty() {
                    max_num
                } else {
                    parse(end)?
                };
                Ok((start, end))
            }
            None => {
                let value = parse(entry)?;
                Ok((value, value))
            }
        }
    }
}

impl<T> fmt::Display for NumRange<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.src)
    }
}

impl<T: NumRangeNumber> Iterator for NumRange<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.active.is_none() {
            if self.ibyte > self.src.len() {
                return None;
            }
            let remaining = &self.src[self.ibyte..];
            let (entry, next_index) = match remaining.find(',') {
                Some(index) => (&remaining[..index], self.ibyte + index + 1),
                None => (remaining, self.src.len() + 1),
            };
            self.ibyte = next_index;
            self.active = Some(
                Self::parse_entry(entry, self.min_num, self.max_num)
                    .expect("numeric range was validated at construction"),
            );
        }

        let (current, end) = self.active?;
        self.active = if current < end {
            Some((current.next_number(), end))
        } else if current > end {
            Some((current.previous_number(), end))
        } else {
            None
        };
        Some(current)
    }
}
