//! Fixed holidays, Bahire Hasab movable feasts, fasting periods, and Islamic holiday estimates.

pub mod bahire_hasab;
pub mod fasting;
pub mod fixed;
pub mod islamic;

use crate::{calendar::EthiopianDate, localization::Locale};

pub use bahire_hasab::{BahireHasab, Evangelist};
pub use fasting::{FastingKind, FastingPeriod, fasting_on_date};
pub use fixed::{fixed_holidays_in_year, genna_date};
pub use islamic::estimated_islamic_holidays_in_year;

/// Tradition or category of a holiday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolidayCategory {
    National,
    Orthodox,
    Islamic,
}

/// How a holiday's date was determined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalculationBasis {
    /// Fixed date on the Ethiopian calendar.
    Fixed,
    /// Exact astronomical/arithmetical computation (Bahire Hasab).
    Calculated,
    /// Tabular estimate subject to lunar crescent observation.
    EstimatedMoonSighting,
}

impl CalculationBasis {
    /// Returns a localized description of how the date is determined.
    pub const fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Fixed, Locale::Am) => "ቋሚ",
            (Self::Calculated, Locale::Am) => "ባሕረ ሐሳብ",
            (Self::EstimatedMoonSighting, Locale::Am) => "ግምታዊ (በጨረቃ እይታ ሊለያይ ይችላል)",
            (Self::Fixed, Locale::En) => "fixed",
            (Self::Calculated, Locale::En) => "calculated (Bahire Hasab)",
            (Self::EstimatedMoonSighting, Locale::En) => "estimated (subject to moon sighting)",
        }
    }
}

/// Stable identifier for a holiday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HolidayId {
    Enkutatash,
    Meskel,
    Genna,
    Timkat,
    AdwaVictory,
    WorkersDay,
    PatriotsVictory,
    DergDownfall,
    Filseta,
    Nineveh,
    AbiyTsom,
    DebreZeit,
    Hosaena,
    Siklet,
    Fasika,
    RkbeKahinat,
    Erget,
    Peraklitos,
    Mawlid,
    EidAlFitr,
    EidAlAdha,
}

/// A holiday or major religious observance on an Ethiopian date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holiday {
    pub id: HolidayId,
    pub date: EthiopianDate,
    pub category: HolidayCategory,
    pub basis: CalculationBasis,
    pub is_public_holiday: bool,
    pub name_am: &'static str,
    pub name_en: &'static str,
}

impl Holiday {
    /// Returns the localized holiday name.
    pub const fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::Am => self.name_am,
            Locale::En => self.name_en,
        }
    }

    /// Returns `true` if the date is an approximation pending crescent sighting.
    pub const fn is_estimated(&self) -> bool {
        matches!(self.basis, CalculationBasis::EstimatedMoonSighting)
    }
}

/// Returns all holidays in `eth_year` sorted chronologically.
pub fn holidays_in_year(eth_year: i32, include_islamic: bool) -> Vec<Holiday> {
    let mut holidays = fixed_holidays_in_year(eth_year);
    if let Some(bh) = BahireHasab::calculate(eth_year) {
        holidays.extend(bh.movable_holidays());
    }
    if include_islamic {
        holidays.extend(estimated_islamic_holidays_in_year(eth_year));
    }
    holidays.sort_by_key(|h| h.date);
    holidays
}

/// Returns all holidays falling exactly on `date`.
pub fn holidays_on_date(date: EthiopianDate, include_islamic: bool) -> Vec<Holiday> {
    holidays_in_year(date.year(), include_islamic)
        .into_iter()
        .filter(|h| h.date == date)
        .collect()
}

/// Returns up to `limit` upcoming holidays on or after `from_date` (spanning into the next year if needed).
pub fn upcoming_holidays(
    from_date: EthiopianDate,
    limit: usize,
    include_islamic: bool,
) -> Vec<Holiday> {
    if limit == 0 {
        return Vec::new();
    }
    let mut candidates = holidays_in_year(from_date.year(), include_islamic);
    candidates.extend(holidays_in_year(from_date.year() + 1, include_islamic));
    candidates.sort_by_key(|h| h.date);
    candidates
        .into_iter()
        .filter(|h| h.date >= from_date)
        .take(limit)
        .collect()
}
