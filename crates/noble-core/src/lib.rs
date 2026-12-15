//! `noble-core` — Pure Ethiopian calendar engine, Ge'ez numerals, localization, and time.

#![forbid(unsafe_code)]

pub mod calendar;
pub mod events;
pub mod holidays;
pub mod localization;
pub mod numerals;
pub mod time;

pub use calendar::{CalendarError, EthiopianDate, EthiopianMonth, GregorianDate, Weekday};
pub use holidays::{
    BahireHasab, CalculationBasis, Evangelist, FastingKind, FastingPeriod, Holiday,
    HolidayCategory, HolidayId,
};
pub use localization::{DateFormat, Locale, WeekStart};
pub use numerals::{NumeralError, NumeralSystem, to_geez};
pub use time::{EthiopianTime, TimeError, TimePeriod};

pub use events::{
    EventError, EventOccurrence, EventRecord, EventTime, PagumePolicy, RecurrenceEnd,
    RecurrenceFrequency, RecurrenceRule, ReminderOffset, occurrences_in_range,
};
