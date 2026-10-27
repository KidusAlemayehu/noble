//! Ethiopian Orthodox fasting periods.

use crate::{
    calendar::{EthiopianDate, Weekday},
    holidays::{bahire_hasab::BahireHasab, fixed::genna_date},
    localization::Locale,
};

/// Identifiers for Ethiopian Orthodox fasting periods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FastingKind {
    /// Tsome Nebiyat (Advent Fast: Hidar 15 through the eve of Genna).
    TsomeNebiyat,
    /// Tsome Gahad (Vigil fast on Tir 10, eve of Timkat).
    TsomeGahad,
    /// Tsome Nineveh (3-day Fast of Nineveh).
    TsomeNineveh,
    /// Abiy Tsom (55-day Great Lent).
    AbiyTsom,
    /// Tsome Hawaryat (Apostles' Fast: Monday after Pentecost through Hamle 4).
    TsomeHawaryat,
    /// Tsome Filseta (Assumption Fast: Nehase 1 through Nehase 15).
    TsomeFilseta,
    /// Tsome Dihnet (Wednesday and Friday weekly fast outside Paschal tide).
    TsomeDihnet,
}

/// An active fasting period on a given date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FastingPeriod {
    pub kind: FastingKind,
    pub start: EthiopianDate,
    pub end: EthiopianDate,
    pub name_am: &'static str,
    pub name_en: &'static str,
}

impl FastingPeriod {
    /// Returns the localized fasting name.
    pub const fn name(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::Am => self.name_am,
            Locale::En => self.name_en,
        }
    }
}

/// Returns all Ethiopian Orthodox fasting periods active on `date`.
pub fn fasting_on_date(date: EthiopianDate) -> Vec<FastingPeriod> {
    let year = date.year();
    let Some(bh) = BahireHasab::calculate(year) else {
        return Vec::new();
    };
    let mut active = Vec::new();

    // Tsome Nebiyat: Hidar 15 to day before Genna
    if let (Ok(start), Ok(end)) = (
        EthiopianDate::new(year, 3, 15),
        genna_date(year).add_days(-1),
    ) && date >= start
        && date <= end
    {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeNebiyat,
            start,
            end,
            name_am: "ጾመ ነቢያት",
            name_en: "Tsome Nebiyat (Advent Fast)",
        });
    }

    // Tsome Gahad: Tir 10 (eve of Timkat)
    if let Ok(gahad) = EthiopianDate::new(year, 5, 10)
        && date == gahad
    {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeGahad,
            start: gahad,
            end: gahad,
            name_am: "ጾመ ገሀድ",
            name_en: "Tsome Gahad (Eve of Timkat)",
        });
    }

    // Tsome Nineveh: 3 days starting on Nineveh Monday
    if let Ok(nineveh_end) = bh.nineveh.add_days(2)
        && date >= bh.nineveh
        && date <= nineveh_end
    {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeNineveh,
            start: bh.nineveh,
            end: nineveh_end,
            name_am: "ጾመ ነነዌ",
            name_en: "Tsome Nineveh",
        });
    }

    // Abiy Tsom: 55 days before Fasika
    if let Ok(lent_end) = bh.fasika.add_days(-1)
        && date >= bh.abiy_tsom
        && date <= lent_end
    {
        active.push(FastingPeriod {
            kind: FastingKind::AbiyTsom,
            start: bh.abiy_tsom,
            end: lent_end,
            name_am: "ዐቢይ ጾም",
            name_en: "Abiy Tsom (Great Lent)",
        });
    }

    // Tsome Hawaryat: Monday after Pentecost through Hamle 4
    if let Ok(hawaryat_end) = EthiopianDate::new(year, 11, 4)
        && date >= bh.tsome_hawaryat
        && date <= hawaryat_end
    {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeHawaryat,
            start: bh.tsome_hawaryat,
            end: hawaryat_end,
            name_am: "ጾመ ሐዋርያት",
            name_en: "Tsome Hawaryat (Apostles' Fast)",
        });
    }

    // Tsome Filseta: Nehase 1 through Nehase 15
    if let (Ok(filseta_start), Ok(filseta_end)) = (
        EthiopianDate::new(year, 12, 1),
        EthiopianDate::new(year, 12, 15),
    ) && date >= filseta_start
        && date <= filseta_end
    {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeFilseta,
            start: filseta_start,
            end: filseta_end,
            name_am: "ጾመ ፍልሰታ",
            name_en: "Tsome Filseta (Assumption Fast)",
        });
    }

    // Tsome Dihnet: Wednesdays and Fridays outside the 50-day Paschal season and Genna/Timkat feasts
    let weekday = date.weekday();
    let is_wed_or_fri = matches!(weekday, Weekday::Wednesday | Weekday::Friday);
    let in_paschal_season = date >= bh.fasika && date <= bh.peraklitos;
    let is_genna_or_timkat = date == genna_date(year)
        || EthiopianDate::new(year, 5, 11).is_ok_and(|timkat| date == timkat);

    if is_wed_or_fri && !in_paschal_season && !is_genna_or_timkat && active.is_empty() {
        active.push(FastingPeriod {
            kind: FastingKind::TsomeDihnet,
            start: date,
            end: date,
            name_am: "ጾመ ድኅነት (ረቡዕና ዓርብ)",
            name_en: "Tsome Dihnet (Wednesday/Friday Fast)",
        });
    }

    active
}
