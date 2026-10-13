//! `noble-core` — Pure Ethiopian calendar engine.

#![forbid(unsafe_code)]

pub mod calendar;
pub use calendar::{CalendarError, EthiopianDate, EthiopianMonth, GregorianDate, Weekday};
