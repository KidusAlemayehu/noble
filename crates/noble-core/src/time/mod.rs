//! Ethiopian 12-hour clock formatting with a 6-hour civil offset.
//!
//! Period boundaries are defined on the 24-hour civil clock:
//! - `06:00:00..12:00:00` -> [`TimePeriod::Tewat`] (ጠዋት / Morning)
//! - `12:00:00..18:00:00` -> [`TimePeriod::Qen`] (ቀን / Day)
//! - `18:00:00..24:00:00` -> [`TimePeriod::Mata`] (ማታ / Evening)
//! - `00:00:00..06:00:00` -> [`TimePeriod::Lelit`] (ሌሊት / Night)

use std::{error::Error, fmt};

use crate::{
    localization::Locale,
    numerals::{NumeralSystem, format_number},
};

/// Quadrant of the Ethiopian day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimePeriod {
    /// Morning (`06:00..12:00` civil; `12:00..05:59` Ethiopian).
    Tewat,
    /// Day / Afternoon (`12:00..18:00` civil; `06:00..11:59` Ethiopian).
    Qen,
    /// Evening (`18:00..24:00` civil; `12:00..05:59` Ethiopian).
    Mata,
    /// Night (`00:00..06:00` civil; `06:00..11:59` Ethiopian).
    Lelit,
}

impl TimePeriod {
    /// Returns the localized label for the time period.
    pub const fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Tewat, Locale::Am) => "ጠዋት",
            (Self::Qen, Locale::Am) => "ቀን",
            (Self::Mata, Locale::Am) => "ማታ",
            (Self::Lelit, Locale::Am) => "ሌሊት",
            (Self::Tewat, Locale::En) => "Tewat (Morning)",
            (Self::Qen, Locale::En) => "Qen (Day)",
            (Self::Mata, Locale::En) => "Mata (Evening)",
            (Self::Lelit, Locale::En) => "Lelit (Night)",
        }
    }

    /// Returns the Amharic label directly.
    pub const fn amharic_label(self) -> &'static str {
        self.label(Locale::Am)
    }
}

/// Errors produced when validating wall-clock time components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeError {
    /// Hour outside `0..=23`.
    InvalidHour(u8),
    /// Minute outside `0..=59`.
    InvalidMinute(u8),
    /// Second outside `0..=59`.
    InvalidSecond(u8),
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHour(h) => write!(f, "invalid hour `{h}` (expected 0..=23)"),
            Self::InvalidMinute(m) => write!(f, "invalid minute `{m}` (expected 0..=59)"),
            Self::InvalidSecond(s) => write!(f, "invalid second `{s}` (expected 0..=59)"),
        }
    }
}

impl Error for TimeError {}

/// A civil time expressed in the Ethiopian 12-hour clock (`1..=12`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EthiopianTime {
    hour: u8,
    minute: u8,
    second: u8,
    period: TimePeriod,
}

impl EthiopianTime {
    /// Converts a civil 24-hour time `(hour, minute, second)` into Ethiopian time.
    pub fn from_civil(hour: u8, minute: u8, second: u8) -> Result<Self, TimeError> {
        if hour >= 24 {
            return Err(TimeError::InvalidHour(hour));
        }
        if minute >= 60 {
            return Err(TimeError::InvalidMinute(minute));
        }
        if second >= 60 {
            return Err(TimeError::InvalidSecond(second));
        }

        let shifted = (hour + 18) % 12;
        let eth_hour = if shifted == 0 { 12 } else { shifted };
        let period = match hour {
            6..=11 => TimePeriod::Tewat,
            12..=17 => TimePeriod::Qen,
            18..=23 => TimePeriod::Mata,
            0..=5 => TimePeriod::Lelit,
            _ => unreachable!(),
        };

        Ok(Self {
            hour: eth_hour,
            minute,
            second,
            period,
        })
    }

    /// Ethiopian 12-hour display hour (`1..=12`).
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// Minute (`0..=59`).
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// Second (`0..=59`).
    pub const fn second(self) -> u8 {
        self.second
    }

    /// Period of the Ethiopian day.
    pub const fn period(self) -> TimePeriod {
        self.period
    }

    /// Formats the Ethiopian time.
    ///
    /// When `numerals` is [`NumeralSystem::Geez`], the hour (`1..=12`) is formatted
    /// in Ge'ez numerals while zero-padded minutes/seconds remain Arabic digits
    /// because Ge'ez numerals have no zero glyph.
    pub fn format(self, locale: Locale, numerals: NumeralSystem, include_seconds: bool) -> String {
        let hour_str = match numerals {
            NumeralSystem::Geez => {
                format_number(u64::from(self.hour), NumeralSystem::Geez).expect("hour >= 1")
            }
            NumeralSystem::Arabic => format!("{:02}", self.hour),
        };
        let period = self.period.label(locale);
        if include_seconds {
            format!(
                "{hour_str}:{:02}:{:02} {period}",
                self.minute, self.second
            )
        } else {
            format!("{hour_str}:{:02} {period}", self.minute)
        }
    }
}
