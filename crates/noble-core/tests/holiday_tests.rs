use noble_core::{
    BahireHasab, CalculationBasis, EthiopianDate, Evangelist, FastingKind, GregorianDate,
    HolidayCategory, HolidayId, Weekday,
    holidays::{
        estimated_islamic_holidays_in_year, fasting_on_date, fixed_holidays_in_year,
        holidays_in_year, holidays_on_date, upcoming_holidays,
    },
};

#[test]
fn fixed_holidays_handle_leap_year_genna_shift() {
    // 2015 EC (leap year, 2015 % 4 == 3): Genna is Tahsas 29 -> 2023-01-07
    let h2015 = fixed_holidays_in_year(2015);
    let genna_2015 = h2015.iter().find(|h| h.id == HolidayId::Genna).unwrap();
    assert_eq!(genna_2015.date, EthiopianDate::new(2015, 4, 29).unwrap());
    assert_eq!(
        genna_2015.date.to_gregorian(),
        GregorianDate::new(2023, 1, 7).unwrap()
    );

    // 2016 EC (year after leap year, 2016 % 4 == 0): Genna is Tahsas 28 -> 2024-01-07
    let h2016 = fixed_holidays_in_year(2016);
    let genna_2016 = h2016.iter().find(|h| h.id == HolidayId::Genna).unwrap();
    assert_eq!(genna_2016.date, EthiopianDate::new(2016, 4, 28).unwrap());
    assert_eq!(
        genna_2016.date.to_gregorian(),
        GregorianDate::new(2024, 1, 7).unwrap()
    );

    // 2019 EC (leap year, 2019 % 4 == 3): Genna is Tahsas 29 -> 2027-01-07
    let h2019 = fixed_holidays_in_year(2019);
    let genna_2019 = h2019.iter().find(|h| h.id == HolidayId::Genna).unwrap();
    assert_eq!(genna_2019.date, EthiopianDate::new(2019, 4, 29).unwrap());
    assert_eq!(
        genna_2019.date.to_gregorian(),
        GregorianDate::new(2027, 1, 7).unwrap()
    );
}

#[test]
fn bahire_hasab_matches_independent_easter_fixtures() {
    let fixture = include_str!("../../../tests/fixtures/bahire_hasab_easter.csv");
    for line in fixture.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split(',').collect();
        let ey: i32 = cols[0].parse().unwrap();
        let gy: i32 = cols[1].parse().unwrap();
        let gm: u8 = cols[2].parse().unwrap();
        let gd: u8 = cols[3].parse().unwrap();

        let bh = BahireHasab::calculate(ey).unwrap();
        assert_eq!(
            bh.fasika.to_gregorian(),
            GregorianDate::new(gy, gm, gd).unwrap(),
            "Fasika mismatch for EC {ey}"
        );
        // Weekday invariants of Bahire Hasab
        assert_eq!(bh.nineveh.weekday(), Weekday::Monday);
        assert_eq!(bh.abiy_tsom.weekday(), Weekday::Monday);
        assert_eq!(bh.debre_zeit.weekday(), Weekday::Sunday);
        assert_eq!(bh.hosaena.weekday(), Weekday::Sunday);
        assert_eq!(bh.siklet.weekday(), Weekday::Friday);
        assert_eq!(bh.fasika.weekday(), Weekday::Sunday);
        assert_eq!(bh.rkbe_kahinat.weekday(), Weekday::Wednesday);
        assert_eq!(bh.erget.weekday(), Weekday::Thursday);
        assert_eq!(bh.peraklitos.weekday(), Weekday::Sunday);
    }

    assert_eq!(
        BahireHasab::calculate(2019).unwrap().evangelist,
        Evangelist::Luqas
    );
    assert_eq!(
        BahireHasab::calculate(2020).unwrap().evangelist,
        Evangelist::Yohannes
    );
}

#[test]
fn fasting_periods_cover_major_fasts_and_paschal_exemption() {
    let bh = BahireHasab::calculate(2019).unwrap();

    // Tsome Nebiyat includes 2019-03-29 (Hidar 29 = 2026-12-08)
    let hidar_29 = EthiopianDate::new(2019, 3, 29).unwrap();
    let fasts = fasting_on_date(hidar_29);
    assert!(fasts.iter().any(|f| f.kind == FastingKind::TsomeNebiyat));

    // Nineveh fast spans 3 days (Mon-Wed)
    assert!(
        fasting_on_date(bh.nineveh)
            .iter()
            .any(|f| f.kind == FastingKind::TsomeNineveh)
    );
    assert!(
        fasting_on_date(bh.nineveh.add_days(2).unwrap())
            .iter()
            .any(|f| f.kind == FastingKind::TsomeNineveh)
    );
    assert!(
        !fasting_on_date(bh.nineveh.add_days(3).unwrap())
            .iter()
            .any(|f| f.kind == FastingKind::TsomeNineveh)
    );

    // Great Lent ends on Holy Saturday (day before Fasika)
    assert!(
        fasting_on_date(bh.fasika.add_days(-1).unwrap())
            .iter()
            .any(|f| f.kind == FastingKind::AbiyTsom)
    );
    // No fasting during the 50-day Paschal season (including Wednesday/Friday!)
    let paschal_wed = bh.fasika.add_days(3).unwrap();
    assert_eq!(paschal_wed.weekday(), Weekday::Wednesday);
    assert!(fasting_on_date(paschal_wed).is_empty());

    // Filseta spans Nehase 1..=15
    assert!(
        fasting_on_date(EthiopianDate::new(2019, 12, 10).unwrap())
            .iter()
            .any(|f| f.kind == FastingKind::TsomeFilseta)
    );
}

#[test]
fn islamic_holidays_are_flagged_as_observation_dependent_estimates() {
    let islamic = estimated_islamic_holidays_in_year(2019);
    assert!(!islamic.is_empty());
    for h in &islamic {
        assert_eq!(h.category, HolidayCategory::Islamic);
        assert_eq!(h.basis, CalculationBasis::EstimatedMoonSighting);
        assert!(h.is_estimated());
    }

    let all = holidays_in_year(2019, true);
    assert!(all.windows(2).all(|w| w[0].date <= w[1].date));

    let enkutatash = holidays_on_date(EthiopianDate::new(2019, 1, 1).unwrap(), true);
    assert_eq!(enkutatash.len(), 1);
    assert_eq!(enkutatash[0].id, HolidayId::Enkutatash);
    assert_eq!(enkutatash[0].basis, CalculationBasis::Fixed);

    let upcoming = upcoming_holidays(EthiopianDate::new(2019, 13, 1).unwrap(), 3, true);
    assert_eq!(upcoming.len(), 3);
}
