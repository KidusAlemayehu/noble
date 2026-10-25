//! Ethiopian Orthodox Bahire Hasab (computus) and movable feasts.

use crate::{
    calendar::{EthiopianDate, Weekday},
    holidays::{CalculationBasis, Holiday, HolidayCategory, HolidayId},
};

/// The four Evangelists assigned sequentially to Ethiopian years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Evangelist {
    /// Matewos (Matthew), `year % 4 == 1`.
    Matewos,
    /// Marqos (Mark), `year % 4 == 2`.
    Marqos,
    /// Luqas (Luke), `year % 4 == 3` (Ethiopian leap year).
    Luqas,
    /// Yohannes (John), `year % 4 == 0`.
    Yohannes,
}

impl Evangelist {
    /// Returns the Evangelist for the given Ethiopian year (`>= 1`).
    pub fn for_year(year: i32) -> Self {
        match year.rem_euclid(4) {
            1 => Self::Matewos,
            2 => Self::Marqos,
            3 => Self::Luqas,
            _ => Self::Yohannes,
        }
    }
}

/// Complete Bahire Hasab computus values for a single Ethiopian year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BahireHasab {
    pub year: i32,
    pub amete_alem: i32,
    pub metene_rabiet: i32,
    pub evangelist: Evangelist,
    pub tinte_yon: Weekday,
    pub wenber: u8,
    pub abektie: u8,
    pub metqi: u8,
    pub beale_metqi: EthiopianDate,
    pub mebaja_hamer: u8,
    pub nineveh: EthiopianDate,
    pub abiy_tsom: EthiopianDate,
    pub debre_zeit: EthiopianDate,
    pub hosaena: EthiopianDate,
    pub siklet: EthiopianDate,
    pub fasika: EthiopianDate,
    pub rkbe_kahinat: EthiopianDate,
    pub erget: EthiopianDate,
    pub peraklitos: EthiopianDate,
    pub tsome_hawaryat: EthiopianDate,
    pub tsome_dihnet_start: EthiopianDate,
}

impl BahireHasab {
    /// Computes Bahire Hasab for the given Ethiopian year (`>= 1`).
    pub fn calculate(year: i32) -> Option<Self> {
        if year < 1 {
            return None;
        }

        let amete_alem = year + 5500;
        let metene_rabiet = amete_alem / 4;
        let evangelist = Evangelist::for_year(year);
        let tinte_yon_idx = (amete_alem + metene_rabiet).rem_euclid(7);
        let tinte_yon = weekday_from_bahire_hasab(tinte_yon_idx);

        let wenber = ((amete_alem - 1).rem_euclid(19)) as u8;
        let abektie = (u16::from(wenber) * 11 % 30) as u8;
        let metqi = if abektie == 0 { 30 } else { 30 - abektie };

        let (beale_month, base_nineveh_month) = if metqi > 14 { (1u8, 5u8) } else { (2u8, 6u8) };
        let beale_metqi = EthiopianDate::new(year, beale_month, metqi).ok()?;
        let tewsak = tewsak_for_weekday(beale_metqi.weekday());
        let mebaja_hamer = metqi + tewsak;

        let nineveh_base = EthiopianDate::new(year, base_nineveh_month, 1).ok()?;
        let nineveh = nineveh_base.add_days(i64::from(mebaja_hamer) - 1).ok()?;

        let abiy_tsom = nineveh.add_days(14).ok()?;
        let debre_zeit = nineveh.add_days(41).ok()?;
        let hosaena = nineveh.add_days(62).ok()?;
        let siklet = nineveh.add_days(67).ok()?;
        let fasika = nineveh.add_days(69).ok()?;
        let rkbe_kahinat = nineveh.add_days(93).ok()?;
        let erget = nineveh.add_days(108).ok()?;
        let peraklitos = nineveh.add_days(118).ok()?;
        let tsome_hawaryat = nineveh.add_days(119).ok()?;
        let tsome_dihnet_start = nineveh.add_days(121).ok()?;

        Some(Self {
            year,
            amete_alem,
            metene_rabiet,
            evangelist,
            tinte_yon,
            wenber,
            abektie,
            metqi,
            beale_metqi,
            mebaja_hamer,
            nineveh,
            abiy_tsom,
            debre_zeit,
            hosaena,
            siklet,
            fasika,
            rkbe_kahinat,
            erget,
            peraklitos,
            tsome_hawaryat,
            tsome_dihnet_start,
        })
    }

    /// Returns all movable Orthodox feasts calculated for this Ethiopian year.
    pub fn movable_holidays(&self) -> Vec<Holiday> {
        let entries = [
            (
                HolidayId::Nineveh,
                self.nineveh,
                false,
                "ጾመ ነነዌ",
                "Tsome Nineveh (Fast of Nineveh)",
            ),
            (
                HolidayId::AbiyTsom,
                self.abiy_tsom,
                false,
                "ዐቢይ ጾም",
                "Abiy Tsom (Great Lent Begins)",
            ),
            (
                HolidayId::DebreZeit,
                self.debre_zeit,
                false,
                "ደብረ ዘይት",
                "Debre Zeit (Mid-Lent Sunday)",
            ),
            (
                HolidayId::Hosaena,
                self.hosaena,
                false,
                "ሆሣዕና",
                "Hosaena (Palm Sunday)",
            ),
            (
                HolidayId::Siklet,
                self.siklet,
                true,
                "ስቅለት",
                "Siklet (Good Friday)",
            ),
            (
                HolidayId::Fasika,
                self.fasika,
                true,
                "ፋሲካ (ትንሣኤ)",
                "Fasika (Ethiopian Easter)",
            ),
            (
                HolidayId::RkbeKahinat,
                self.rkbe_kahinat,
                false,
                "ርክበ ካህናት",
                "Rkbe Kahinat",
            ),
            (
                HolidayId::Erget,
                self.erget,
                false,
                "ዕርገት",
                "Erget (Ascension)",
            ),
            (
                HolidayId::Peraklitos,
                self.peraklitos,
                false,
                "ጰራቅሊጦስ",
                "Peraklitos (Pentecost)",
            ),
        ];

        entries
            .into_iter()
            .map(|(id, date, is_public, name_am, name_en)| Holiday {
                id,
                date,
                category: HolidayCategory::Orthodox,
                basis: CalculationBasis::Calculated,
                is_public_holiday: is_public,
                name_am,
                name_en,
            })
            .collect()
    }
}

const fn weekday_from_bahire_hasab(rem: i32) -> Weekday {
    match rem {
        0 => Weekday::Monday,
        1 => Weekday::Tuesday,
        2 => Weekday::Wednesday,
        3 => Weekday::Thursday,
        4 => Weekday::Friday,
        5 => Weekday::Saturday,
        _ => Weekday::Sunday,
    }
}

const fn tewsak_for_weekday(weekday: Weekday) -> u8 {
    match weekday {
        Weekday::Saturday => 8,
        Weekday::Sunday => 7,
        Weekday::Monday => 6,
        Weekday::Tuesday => 5,
        Weekday::Wednesday => 4,
        Weekday::Thursday => 3,
        Weekday::Friday => 2,
    }
}
