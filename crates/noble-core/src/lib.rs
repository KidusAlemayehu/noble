//! `noble-core` — Pure Ethiopian calendar engine, Ge'ez numerals, localization, and time.

#![forbid(unsafe_code)]

pub mod calendar;
pub mod localization;
pub mod numerals;
pub mod time;

pub use calendar::{CalendarError, EthiopianDate, EthiopianMonth, GregorianDate, Weekday};
pub use localization::{DateFormat, Locale, WeekStart};
pub use numerals::{NumeralError, NumeralSystem, to_geez};
pub use time::{EthiopianTime, TimeError, TimePeriod};
