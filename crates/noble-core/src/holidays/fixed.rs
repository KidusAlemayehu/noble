//! Fixed Ethiopian national and Orthodox Christian holidays.

use crate::{
    calendar::EthiopianDate,
    holidays::{CalculationBasis, Holiday, HolidayCategory, HolidayId},
};

/// Returns the fixed Ethiopian Genna (Christmas) date for the given Ethiopian year.
///
/// Genna falls on Tahsas 28 in the year immediately following an Ethiopian leap year
/// (`year % 4 == 0`), and on Tahsas 29 in all other years.
pub fn genna_date(year: i32) -> EthiopianDate {
    let day = if year.rem_euclid(4) == 0 { 28 } else { 29 };
    EthiopianDate::new(year, 4, day).expect("valid Genna date")
}

/// Returns all fixed Ethiopian holidays in `year`.
pub fn fixed_holidays_in_year(year: i32) -> Vec<Holiday> {
    if year < 1 {
        return Vec::new();
    }

    let entries: [(HolidayId, EthiopianDate, HolidayCategory, bool, &str, &str); 9] = [
        (
            HolidayId::Enkutatash,
            EthiopianDate::new(year, 1, 1).expect("valid"),
            HolidayCategory::National,
            true,
            "እንቁጣጣሽ (አዲስ ዓመት)",
            "Enkutatash (Ethiopian New Year)",
        ),
        (
            HolidayId::Meskel,
            EthiopianDate::new(year, 1, 17).expect("valid"),
            HolidayCategory::Orthodox,
            true,
            "መስቀል",
            "Meskel (Finding of the True Cross)",
        ),
        (
            HolidayId::Genna,
            genna_date(year),
            HolidayCategory::Orthodox,
            true,
            "ገና (ልደት)",
            "Genna (Ethiopian Christmas)",
        ),
        (
            HolidayId::Timkat,
            EthiopianDate::new(year, 5, 11).expect("valid"),
            HolidayCategory::Orthodox,
            true,
            "ጥምቀት",
            "Timkat (Ethiopian Epiphany)",
        ),
        (
            HolidayId::AdwaVictory,
            EthiopianDate::new(year, 6, 23).expect("valid"),
            HolidayCategory::National,
            true,
            "የአድዋ ድል ቀን",
            "Adwa Victory Day",
        ),
        (
            HolidayId::WorkersDay,
            EthiopianDate::new(year, 8, 23).expect("valid"),
            HolidayCategory::National,
            true,
            "የዓለም የላብአደሮች ቀን",
            "International Workers' Day",
        ),
        (
            HolidayId::PatriotsVictory,
            EthiopianDate::new(year, 8, 27).expect("valid"),
            HolidayCategory::National,
            true,
            "የአርበኞች ድል ቀን",
            "Ethiopian Patriots' Victory Day",
        ),
        (
            HolidayId::DergDownfall,
            EthiopianDate::new(year, 9, 20).expect("valid"),
            HolidayCategory::National,
            true,
            "ደርግ የወደቀበት ቀን",
            "Downfall of the Derg",
        ),
        (
            HolidayId::Filseta,
            EthiopianDate::new(year, 12, 16).expect("valid"),
            HolidayCategory::Orthodox,
            false,
            "ፍልሰታ",
            "Filseta (Assumption of Mary)",
        ),
    ];

    entries
        .into_iter()
        .map(
            |(id, date, category, is_public, name_am, name_en)| Holiday {
                id,
                date,
                category,
                basis: CalculationBasis::Fixed,
                is_public_holiday: is_public,
                name_am,
                name_en,
            },
        )
        .collect()
}
