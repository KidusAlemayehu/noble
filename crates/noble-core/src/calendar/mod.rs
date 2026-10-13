//! Ethiopian and Gregorian calendar domain types and conversions.

mod jdn;

use std::{error::Error, fmt};

/// Day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weekday {
    /// Monday (ሰኞ).
    Monday = 0,
    /// Tuesday (ማክሰኞ).
    Tuesday = 1,
    /// Wednesday (ረቡዕ).
    Wednesday = 2,
    /// Thursday (ሐሙስ).
    Thursday = 3,
    /// Friday (ዓርብ).
    Friday = 4,
    /// Saturday (ቅዳሜ).
    Saturday = 5,
    /// Sunday (እሑድ).
    Sunday = 6,
}

impl Weekday {
    /// Returns the weekday corresponding to a Julian Day Number (JDN 0 = Monday).
    pub const fn from_jdn(jdn: i64) -> Self {
        match jdn.rem_euclid(7) {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            _ => Self::Sunday,
        }
    }

    /// Returns the 0-based index where Monday = 0 and Sunday = 6.
    pub const fn monday_index(self) -> u8 {
        self as u8
    }

    /// Returns the 0-based index where Sunday = 0 and Saturday = 6.
    pub const fn sunday_index(self) -> u8 {
        (self as u8 + 1) % 7
    }
}

/// The 13 months of the Ethiopian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum EthiopianMonth {
    /// Month 1 (መስከረም).
    Meskerem = 1,
    /// Month 2 (ጥቅምት).
    Tikimt = 2,
    /// Month 3 (ኅዳር).
    Hidar = 3,
    /// Month 4 (ታኅሣሥ).
    Tahsas = 4,
    /// Month 5 (ጥር).
    Tir = 5,
    /// Month 6 (የካቲት).
    Yekatit = 6,
    /// Month 7 (መጋቢት).
    Megabit = 7,
    /// Month 8 (ሚያዝያ).
    Miazia = 8,
    /// Month 9 (ግንቦት).
    Ginbot = 9,
    /// Month 10 (ሰኔ).
    Sene = 10,
    /// Month 11 (ሐምሌ).
    Hamle = 11,
    /// Month 12 (ነሐሴ).
    Nehase = 12,
    /// Month 13 (ጳጉሜ).
    Pagume = 13,
}

impl EthiopianMonth {
    /// All 13 Ethiopian months in calendar order.
    pub const ALL: [Self; 13] = [
        Self::Meskerem,
        Self::Tikimt,
        Self::Hidar,
        Self::Tahsas,
        Self::Tir,
        Self::Yekatit,
        Self::Megabit,
        Self::Miazia,
        Self::Ginbot,
        Self::Sene,
        Self::Hamle,
        Self::Nehase,
        Self::Pagume,
    ];

    /// Constructs an [`EthiopianMonth`] from its 1-based month number (`1..=13`).
    pub const fn from_number(month: u8) -> Option<Self> {
        match month {
            1 => Some(Self::Meskerem),
            2 => Some(Self::Tikimt),
            3 => Some(Self::Hidar),
            4 => Some(Self::Tahsas),
            5 => Some(Self::Tir),
            6 => Some(Self::Yekatit),
            7 => Some(Self::Megabit),
            8 => Some(Self::Miazia),
            9 => Some(Self::Ginbot),
            10 => Some(Self::Sene),
            11 => Some(Self::Hamle),
            12 => Some(Self::Nehase),
            13 => Some(Self::Pagume),
            _ => None,
        }
    }

    /// Returns the 1-based month number (`1..=13`).
    pub const fn number(self) -> u8 {
        self as u8
    }
}

/// Errors produced when constructing or converting calendar dates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarError {
    /// The provided Ethiopian date components do not form a valid date.
    InvalidEthiopianDate {
        year: i32,
        month: u8,
        day: u8,
        reason: &'static str,
    },
    /// The provided Gregorian date components do not form a valid date.
    InvalidGregorianDate {
        year: i32,
        month: u8,
        day: u8,
        reason: &'static str,
    },
    /// A date fell outside the supported Ethiopian calendar range (year >= 1 Amete Mihret).
    OutOfRange,
}

impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEthiopianDate {
                year,
                month,
                day,
                reason,
            } => write!(
                f,
                "invalid Ethiopian date {year:04}-{month:02}-{day:02}: {reason}"
            ),
            Self::InvalidGregorianDate {
                year,
                month,
                day,
                reason,
            } => write!(
                f,
                "invalid Gregorian date {year:04}-{month:02}-{day:02}: {reason}"
            ),
            Self::OutOfRange => write!(f, "date is outside supported Ethiopian calendar range"),
        }
    }
}

impl Error for CalendarError {}

/// A validated date in the Ethiopian (Amete Mihret) calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EthiopianDate {
    year: i32,
    month: u8,
    day: u8,
}

impl EthiopianDate {
    /// Constructs a validated Ethiopian date. Rejects out-of-range components.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, CalendarError> {
        if year < 1 {
            return Err(CalendarError::InvalidEthiopianDate {
                year,
                month,
                day,
                reason: "Ethiopian Amete Mihret year must be >= 1",
            });
        }
        let max_day = Self::days_in_month(year, month).ok_or(CalendarError::InvalidEthiopianDate {
            year,
            month,
            day,
            reason: "month must be between 1 and 13",
        })?;
        if day < 1 || day > max_day {
            return Err(CalendarError::InvalidEthiopianDate {
                year,
                month,
                day,
                reason: if month == 13 {
                    "Pagume has 6 days in leap years and 5 days otherwise"
                } else {
                    "day must be between 1 and 30"
                },
            });
        }
        Ok(Self { year, month, day })
    }

    /// Returns `true` if the given Ethiopian year is a leap year (`year % 4 == 3`).
    pub fn is_leap_year(year: i32) -> bool {
        jdn::is_ethiopian_leap(year)
    }

    /// Returns the number of days in `month` (`1..=13`) for `year`, or `None` if invalid.
    pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
        if year < 1 {
            return None;
        }
        match month {
            1..=12 => Some(30),
            13 => Some(if Self::is_leap_year(year) { 6 } else { 5 }),
            _ => None,
        }
    }

    /// Returns the number of days in the Ethiopian year (365 or 366).
    pub fn days_in_year(year: i32) -> Option<u16> {
        if year < 1 {
            None
        } else if Self::is_leap_year(year) {
            Some(366)
        } else {
            Some(365)
        }
    }

    /// Returns the Ethiopian year (Amete Mihret).
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the Ethiopian month enum variant.
    pub fn month(self) -> EthiopianMonth {
        EthiopianMonth::from_number(self.month).expect("validated month")
    }

    /// Returns the 1-based Ethiopian month number (`1..=13`).
    pub const fn month_number(self) -> u8 {
        self.month
    }

    /// Returns the 1-based day of the month (`1..=30`, or `1..=5/6` for Pagume).
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns the 1-based day of the Ethiopian year (`1..=366`).
    pub const fn day_of_year(self) -> u16 {
        (self.month as u16 - 1) * 30 + self.day as u16
    }

    /// Returns the Julian Day Number corresponding to this date.
    pub fn to_jdn(self) -> i64 {
        jdn::ethiopian_to_jdn(self.year, self.month, self.day)
    }

    /// Reconstructs an [`EthiopianDate`] from a Julian Day Number.
    pub fn from_jdn(jdn: i64) -> Result<Self, CalendarError> {
        let (year, month, day) = jdn::jdn_to_ethiopian(jdn).ok_or(CalendarError::OutOfRange)?;
        Self::new(year, month, day)
    }

    /// Returns the day of the week for this date.
    pub fn weekday(self) -> Weekday {
        Weekday::from_jdn(self.to_jdn())
    }

    /// Converts this Ethiopian date to the proleptic Gregorian calendar.
    pub fn to_gregorian(self) -> GregorianDate {
        let (year, month, day) =
            jdn::jdn_to_gregorian(self.to_jdn()).expect("Ethiopian date within Gregorian range");
        GregorianDate { year, month, day }
    }

    /// Converts a Gregorian date to the Ethiopian calendar.
    pub fn from_gregorian(date: GregorianDate) -> Result<Self, CalendarError> {
        Self::from_jdn(date.to_jdn())
    }

    /// Adds `days` (positive or negative) to this date.
    pub fn add_days(self, days: i64) -> Result<Self, CalendarError> {
        let next_jdn = self
            .to_jdn()
            .checked_add(days)
            .ok_or(CalendarError::OutOfRange)?;
        Self::from_jdn(next_jdn)
    }

    /// Returns the signed day difference `self - other`.
    pub fn days_since(self, other: Self) -> i64 {
        self.to_jdn() - other.to_jdn()
    }
}

impl fmt::Display for EthiopianDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A validated date in the proleptic Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GregorianDate {
    year: i32,
    month: u8,
    day: u8,
}

impl GregorianDate {
    /// Constructs a validated Gregorian date. Rejects out-of-range components.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, CalendarError> {
        let max_day = Self::days_in_month(year, month).ok_or(CalendarError::InvalidGregorianDate {
            year,
            month,
            day,
            reason: "month must be between 1 and 12",
        })?;
        if day < 1 || day > max_day {
            return Err(CalendarError::InvalidGregorianDate {
                year,
                month,
                day,
                reason: "day exceeds the number of days in this month",
            });
        }
        Ok(Self { year, month, day })
    }

    /// Returns `true` if `year` is a proleptic Gregorian leap year.
    pub fn is_leap_year(year: i32) -> bool {
        jdn::is_gregorian_leap(year)
    }

    /// Returns the number of days in `month` (`1..=12`) for `year`, or `None` if invalid.
    pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
            4 | 6 | 9 | 11 => Some(30),
            2 => Some(if Self::is_leap_year(year) { 29 } else { 28 }),
            _ => None,
        }
    }

    /// Returns the Gregorian year.
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the 1-based Gregorian month (`1..=12`).
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the 1-based Gregorian day of the month.
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Returns the Julian Day Number corresponding to this date.
    pub fn to_jdn(self) -> i64 {
        jdn::gregorian_to_jdn(self.year, self.month, self.day)
    }

    /// Reconstructs a [`GregorianDate`] from a Julian Day Number.
    pub fn from_jdn(jdn: i64) -> Result<Self, CalendarError> {
        let (year, month, day) = jdn::jdn_to_gregorian(jdn).ok_or(CalendarError::OutOfRange)?;
        Self::new(year, month, day)
    }

    /// Returns the day of the week for this date.
    pub fn weekday(self) -> Weekday {
        Weekday::from_jdn(self.to_jdn())
    }

    /// Converts this Gregorian date to the Ethiopian calendar.
    pub fn to_ethiopian(self) -> Result<EthiopianDate, CalendarError> {
        EthiopianDate::from_gregorian(self)
    }
}

impl fmt::Display for GregorianDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}
