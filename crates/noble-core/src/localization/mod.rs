//! Amharic and English localization and date formatting.

use std::{fmt, str::FromStr};

use crate::{
    calendar::{EthiopianDate, EthiopianMonth, GregorianDate, Weekday},
    numerals::{NumeralSystem, format_number},
};

/// Display language for calendar names and labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    /// Amharic (`am`).
    Am,
    /// English (`en`).
    En,
}

impl FromStr for Locale {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "am" | "amh" | "amharic" | "am_et" | "am-et" => Ok(Self::Am),
            "en" | "eng" | "english" | "en_us" | "en-us" => Ok(Self::En),
            other => Err(format!(
                "unsupported locale `{other}` (expected `am` or `en`)"
            )),
        }
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Am => f.write_str("am"),
            Self::En => f.write_str("en"),
        }
    }
}

/// Output verbosity for formatted Ethiopian dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DateFormat {
    /// Numeric date (`2019-03-29` or `፳፻፲፱-፫-፳፱`).
    Short,
    /// Month, day, and year without weekday (`ኅዳር ፳፱ ፳፻፲፱` or `Hidar 29, 2019`).
    Medium,
    /// Full human-readable date with weekday and era.
    Long,
}

impl FromStr for DateFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "short" => Ok(Self::Short),
            "medium" => Ok(Self::Medium),
            "long" => Ok(Self::Long),
            other => Err(format!(
                "unsupported date format `{other}` (expected `short`, `medium`, or `long`)"
            )),
        }
    }
}

impl fmt::Display for DateFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Short => f.write_str("short"),
            Self::Medium => f.write_str("medium"),
            Self::Long => f.write_str("long"),
        }
    }
}

/// First day of the week for calendar grid rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeekStart {
    Sunday,
    Monday,
}

impl FromStr for WeekStart {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "sunday" | "sun" => Ok(Self::Sunday),
            "monday" | "mon" => Ok(Self::Monday),
            other => Err(format!(
                "unsupported week start `{other}` (expected `sunday` or `monday`)"
            )),
        }
    }
}

impl fmt::Display for WeekStart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sunday => f.write_str("sunday"),
            Self::Monday => f.write_str("monday"),
        }
    }
}

const AMHARIC_MONTHS: [&str; 13] = [
    "መስከረም",
    "ጥቅምት",
    "ኅዳር",
    "ታኅሣሥ",
    "ጥር",
    "የካቲት",
    "መጋቢት",
    "ሚያዝያ",
    "ግንቦት",
    "ሰኔ",
    "ሐምሌ",
    "ነሐሴ",
    "ጳጉሜ",
];

const ENGLISH_MONTHS: [&str; 13] = [
    "Meskerem",
    "Tikimt",
    "Hidar",
    "Tahsas",
    "Tir",
    "Yekatit",
    "Megabit",
    "Miazia",
    "Ginbot",
    "Sene",
    "Hamle",
    "Nehase",
    "Pagume",
];

const GREGORIAN_MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const GREGORIAN_MONTHS_AM: [&str; 12] = [
    "ጃንዋሪ",
    "ፌብሩዋሪ",
    "ማርች",
    "ኤፕሪል",
    "ሜይ",
    "ጁን",
    "ጁላይ",
    "ኦገስት",
    "ሴፕቴምበር",
    "ኦክቶበር",
    "ኖቬምበር",
    "ዲሴምበር",
];

const AMHARIC_WEEKDAYS: [&str; 7] = [
    "ሰኞ",
    "ማክሰኞ",
    "ረቡዕ",
    "ሐሙስ",
    "ዓርብ",
    "ቅዳሜ",
    "እሑድ",
];

const ENGLISH_WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const AMHARIC_WEEKDAYS_SHORT: [&str; 7] = ["ሰኞ", "ማክሰ", "ረቡዕ", "ሐሙስ", "ዓርብ", "ቅዳሜ", "እሑድ"];
const ENGLISH_WEEKDAYS_SHORT: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Returns the localized name of an Ethiopian month.
pub fn month_name(month: EthiopianMonth, locale: Locale) -> &'static str {
    let idx = (month.number() - 1) as usize;
    match locale {
        Locale::Am => AMHARIC_MONTHS[idx],
        Locale::En => ENGLISH_MONTHS[idx],
    }
}

/// Returns the localized name of a Gregorian month (`1..=12`).
pub fn gregorian_month_name(month: u8, locale: Locale) -> Option<&'static str> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let idx = (month - 1) as usize;
    Some(match locale {
        Locale::Am => GREGORIAN_MONTHS_AM[idx],
        Locale::En => GREGORIAN_MONTHS_EN[idx],
    })
}

/// Returns the localized full name of a weekday.
pub fn weekday_name(weekday: Weekday, locale: Locale) -> &'static str {
    let idx = weekday.monday_index() as usize;
    match locale {
        Locale::Am => AMHARIC_WEEKDAYS[idx],
        Locale::En => ENGLISH_WEEKDAYS[idx],
    }
}

/// Returns the localized abbreviated name of a weekday.
pub fn weekday_short_name(weekday: Weekday, locale: Locale) -> &'static str {
    let idx = weekday.monday_index() as usize;
    match locale {
        Locale::Am => AMHARIC_WEEKDAYS_SHORT[idx],
        Locale::En => ENGLISH_WEEKDAYS_SHORT[idx],
    }
}

/// Formats an Ethiopian date according to locale, numeral system, and date format.
pub fn format_ethiopian_date(
    date: EthiopianDate,
    locale: Locale,
    numerals: NumeralSystem,
    format: DateFormat,
) -> String {
    let year_s = format_number(date.year() as u64, numerals).expect("year >= 1");
    let day_s = format_number(u64::from(date.day()), numerals).expect("day >= 1");

    match format {
        DateFormat::Short => match numerals {
            NumeralSystem::Arabic => {
                format!("{:04}-{:02}-{:02}", date.year(), date.month_number(), date.day())
            }
            NumeralSystem::Geez => {
                let month_s = format_number(u64::from(date.month_number()), numerals)
                    .expect("month >= 1");
                format!("{year_s}-{month_s}-{day_s}")
            }
        },
        DateFormat::Medium => {
            let month = month_name(date.month(), locale);
            match locale {
                Locale::Am => format!("{month} {day_s} {year_s}"),
                Locale::En => format!("{month} {day_s}, {year_s}"),
            }
        }
        DateFormat::Long => {
            let weekday = weekday_name(date.weekday(), locale);
            let month = month_name(date.month(), locale);
            match locale {
                Locale::Am => format!("{weekday}፣ {month} {day_s} ቀን {year_s} ዓ.ም."),
                Locale::En => format!("{weekday}, {month} {day_s}, {year_s} EC"),
            }
        }
    }
}

/// Formats a Gregorian date in a readable localized form.
pub fn format_gregorian_date(date: GregorianDate, locale: Locale) -> String {
    let month = gregorian_month_name(date.month(), locale).unwrap_or("");
    let weekday = weekday_name(date.weekday(), locale);
    match locale {
        Locale::Am => format!("{weekday}፣ {month} {} {}", date.day(), date.year()),
        Locale::En => format!("{weekday}, {month} {}, {}", date.day(), date.year()),
    }
}
