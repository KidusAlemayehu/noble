//! Ge'ez (Ethiopic) and Arabic numeral formatting.

use std::{error::Error, fmt, str::FromStr};

const ONES: [char; 9] = ['፩', '፪', '፫', '፬', '፭', '፮', '፯', '፰', '፱'];
const TENS: [char; 9] = ['፲', '፳', '፴', '፵', '፶', '፷', '፸', '፹', '፺'];
const HUNDRED: char = '፻';
const TEN_THOUSAND: char = '፼';

/// Numeral system used to format calendar numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumeralSystem {
    /// Traditional Ge'ez (Ethiopic) numerals (`፩`, `፪`, ...).
    Geez,
    /// Western Arabic digits (`1`, `2`, ...).
    Arabic,
}

impl FromStr for NumeralSystem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "geez" | "ge'ez" | "ethiopic" | "amharic" => Ok(Self::Geez),
            "arabic" | "western" | "latin" => Ok(Self::Arabic),
            other => Err(format!(
                "unsupported numeral system `{other}` (expected `geez` or `arabic`)"
            )),
        }
    }
}

impl fmt::Display for NumeralSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geez => f.write_str("geez"),
            Self::Arabic => f.write_str("arabic"),
        }
    }
}

/// Errors produced when converting numbers to Ge'ez numerals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumeralError {
    /// Traditional Ge'ez numerals do not have a representation for zero.
    ZeroNotRepresentable,
}

impl fmt::Display for NumeralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroNotRepresentable => {
                f.write_str("Ge'ez numerals cannot represent zero")
            }
        }
    }
}

impl Error for NumeralError {}

/// Formats a strictly positive integer as a Ge'ez (Ethiopic) numeral string.
pub fn to_geez(value: u64) -> Result<String, NumeralError> {
    if value == 0 {
        return Err(NumeralError::ZeroNotRepresentable);
    }
    let mut out = String::new();
    write_geez(value, &mut out);
    Ok(out)
}

/// Formats an integer according to the selected [`NumeralSystem`].
pub fn format_number(value: u64, system: NumeralSystem) -> Result<String, NumeralError> {
    match system {
        NumeralSystem::Arabic => Ok(value.to_string()),
        NumeralSystem::Geez => to_geez(value),
    }
}

fn write_geez(value: u64, out: &mut String) {
    if value >= 10_000 {
        let upper = value / 10_000;
        let lower = value % 10_000;
        if upper > 1 {
            write_geez(upper, out);
        }
        out.push(TEN_THOUSAND);
        if lower > 0 {
            write_below_ten_thousand(lower as u16, out);
        }
    } else {
        write_below_ten_thousand(value as u16, out);
    }
}

fn write_below_ten_thousand(value: u16, out: &mut String) {
    debug_assert!((1..10_000).contains(&value));
    let hundreds = value / 100;
    let remainder = value % 100;

    if hundreds > 0 {
        if hundreds > 1 {
            write_two_digits(hundreds as u8, out);
        }
        out.push(HUNDRED);
    }
    if remainder > 0 {
        write_two_digits(remainder as u8, out);
    }
}

fn write_two_digits(value: u8, out: &mut String) {
    debug_assert!((1..100).contains(&value));
    let tens = value / 10;
    let ones = value % 10;
    if tens > 0 {
        out.push(TENS[(tens - 1) as usize]);
    }
    if ones > 0 {
        out.push(ONES[(ones - 1) as usize]);
    }
}
