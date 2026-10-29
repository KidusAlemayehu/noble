//! Tabular Islamic (Hijri) holiday estimates.
//!
//! Dates computed here use the arithmetic 30-year tabular Hijri cycle anchored at
//! the civil Hijri epoch (JDN 1948440 = 16 July 622 CE Julian). Actual observed
//! dates in Ethiopia depend on lunar crescent sighting and may differ by 1-2 days.

use crate::{
    calendar::EthiopianDate,
    holidays::{CalculationBasis, Holiday, HolidayCategory, HolidayId},
};

const HIJRI_CIVIL_EPOCH_JDN: i64 = 1_948_440;

fn hijri_to_jdn(year: i64, month: i64, day: i64) -> i64 {
    day + (29 * (month - 1) + month / 2)
        + (year - 1) * 354
        + (3 + 11 * year).div_euclid(30)
        + HIJRI_CIVIL_EPOCH_JDN
        - 1
}

fn jdn_to_hijri_year_approx(jdn: i64) -> i64 {
    ((jdn - HIJRI_CIVIL_EPOCH_JDN) * 30).div_euclid(10_631) + 1
}

/// Estimates major Islamic public holidays falling within the Ethiopian year `eth_year`.
pub fn estimated_islamic_holidays_in_year(eth_year: i32) -> Vec<Holiday> {
    let Ok(year_start) = EthiopianDate::new(eth_year, 1, 1) else {
        return Vec::new();
    };
    let Some(days_in_year) = EthiopianDate::days_in_year(eth_year) else {
        return Vec::new();
    };
    let Ok(year_end) = year_start.add_days(i64::from(days_in_year) - 1) else {
        return Vec::new();
    };

    let start_jdn = year_start.to_jdn();
    let end_jdn = year_end.to_jdn();
    let approx_hy = jdn_to_hijri_year_approx(start_jdn);

    let mut out = Vec::new();
    let specs: [(HolidayId, i64, i64, &str, &str); 3] = [
        (
            HolidayId::Mawlid,
            3,
            12,
            "መውሊድ (ግምታዊ)",
            "Mawlid an-Nabi (Estimated)",
        ),
        (
            HolidayId::EidAlFitr,
            10,
            1,
            "ዒድ አል ፈጥር (ግምታዊ)",
            "Eid al-Fitr (Estimated)",
        ),
        (
            HolidayId::EidAlAdha,
            12,
            10,
            "ዒድ አል አድሐ / አረፋ (ግምታዊ)",
            "Eid al-Adha / Arafa (Estimated)",
        ),
    ];

    for hy in (approx_hy - 1)..=(approx_hy + 2) {
        if hy < 1 {
            continue;
        }
        for (id, hm, hd, name_am, name_en) in specs {
            let jdn = hijri_to_jdn(hy, hm, hd);
            if jdn >= start_jdn
                && jdn <= end_jdn
                && let Ok(date) = EthiopianDate::from_jdn(jdn)
            {
                out.push(Holiday {
                    id,
                    date,
                    category: HolidayCategory::Islamic,
                    basis: CalculationBasis::EstimatedMoonSighting,
                    is_public_holiday: true,
                    name_am,
                    name_en,
                });
            }
        }
    }

    out
}
