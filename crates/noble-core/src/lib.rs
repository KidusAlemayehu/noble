//! `noble-core` — Pure Ethiopian calendar engine.

#![forbid(unsafe_code)]

pub mod calendar;
pub mod numerals;
pub use calendar::{CalendarError, EthiopianDate, EthiopianMonth, GregorianDate, Weekday};
pub use numerals::{NumeralError, NumeralSystem, to_geez};
