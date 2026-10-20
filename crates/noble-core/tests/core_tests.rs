use noble_core::{
    CalendarError, DateFormat, EthiopianDate, EthiopianMonth, EthiopianTime, GregorianDate,
    Locale, NumeralError, NumeralSystem, TimeError, TimePeriod, Weekday,
    localization::{format_ethiopian_date, month_name, weekday_name},
    numerals::to_geez,
};

#[test]
fn reference_fixtures_convert_both_ways() {
    let fixture = include_str!("../../../tests/fixtures/reference_dates.csv");
    for line in fixture.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split(',').collect();
        assert_eq!(cols.len(), 7, "bad fixture row: {line}");
        let ey: i32 = cols[0].parse().unwrap();
        let em: u8 = cols[1].parse().unwrap();
        let ed: u8 = cols[2].parse().unwrap();
        let gy: i32 = cols[3].parse().unwrap();
        let gm: u8 = cols[4].parse().unwrap();
        let gd: u8 = cols[5].parse().unwrap();

        let eth = EthiopianDate::new(ey, em, ed).unwrap();
        let greg = GregorianDate::new(gy, gm, gd).unwrap();

        assert_eq!(eth.to_gregorian(), greg, "eth->greg failed for {}", cols[6]);
        assert_eq!(
            EthiopianDate::from_gregorian(greg).unwrap(),
            eth,
            "greg->eth failed for {}",
            cols[6]
        );
    }
}

#[test]
fn round_trip_across_leap_and_century_boundaries() {
    let start = GregorianDate::new(1880, 1, 1).unwrap();
    let end = GregorianDate::new(2120, 12, 31).unwrap();
    for jdn in start.to_jdn()..=end.to_jdn() {
        let g = GregorianDate::from_jdn(jdn).unwrap();
        let e = g.to_ethiopian().unwrap();
        let g2 = e.to_gregorian();
        assert_eq!(g, g2);
        assert_eq!(e.to_jdn(), jdn);
        assert_eq!(EthiopianDate::from_jdn(jdn).unwrap(), e);
        assert_eq!(e.weekday(), g.weekday());
    }
}

#[test]
fn rejects_invalid_dates_and_pagume_limits() {
    assert!(matches!(
        EthiopianDate::new(0, 1, 1),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    assert!(matches!(
        EthiopianDate::new(2019, 0, 1),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    assert!(matches!(
        EthiopianDate::new(2019, 14, 1),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    assert!(matches!(
        EthiopianDate::new(2019, 1, 31),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    // 2018 is not a leap year (2018 % 4 == 2): Pagume has 5 days
    assert!(EthiopianDate::new(2018, 13, 5).is_ok());
    assert!(matches!(
        EthiopianDate::new(2018, 13, 6),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    // 2019 is a leap year (2019 % 4 == 3): Pagume has 6 days
    assert!(EthiopianDate::new(2019, 13, 6).is_ok());
    assert!(matches!(
        EthiopianDate::new(2019, 13, 7),
        Err(CalendarError::InvalidEthiopianDate { .. })
    ));
    // Invalid Gregorian dates
    assert!(matches!(
        GregorianDate::new(2023, 2, 29),
        Err(CalendarError::InvalidGregorianDate { .. })
    ));
    assert!(GregorianDate::new(2024, 2, 29).is_ok());
    assert!(matches!(
        GregorianDate::new(1900, 2, 29),
        Err(CalendarError::InvalidGregorianDate { .. })
    ));
    assert!(GregorianDate::new(2000, 2, 29).is_ok());
    // Pre-epoch Gregorian cannot convert to Amete Mihret >= 1
    assert!(matches!(
        GregorianDate::new(8, 8, 26).unwrap().to_ethiopian(),
        Err(CalendarError::OutOfRange)
    ));
}

#[test]
fn geez_numerals_cover_digits_tens_hundreds_thousands_and_large_years() {
    assert_eq!(to_geez(0), Err(NumeralError::ZeroNotRepresentable));
    assert_eq!(to_geez(1).unwrap(), "፩");
    assert_eq!(to_geez(9).unwrap(), "፱");
    assert_eq!(to_geez(10).unwrap(), "፲");
    assert_eq!(to_geez(19).unwrap(), "፲፱");
    assert_eq!(to_geez(29).unwrap(), "፳፱");
    assert_eq!(to_geez(99).unwrap(), "፺፱");
    assert_eq!(to_geez(100).unwrap(), "፻");
    assert_eq!(to_geez(101).unwrap(), "፻፩");
    assert_eq!(to_geez(200).unwrap(), "፪፻");
    assert_eq!(to_geez(1000).unwrap(), "፲፻");
    assert_eq!(to_geez(1999).unwrap(), "፲፱፻፺፱");
    assert_eq!(to_geez(2000).unwrap(), "፳፻");
    assert_eq!(to_geez(2016).unwrap(), "፳፻፲፮");
    assert_eq!(to_geez(2019).unwrap(), "፳፻፲፱");
    assert_eq!(to_geez(7519).unwrap(), "፸፭፻፲፱");
    assert_eq!(to_geez(10_000).unwrap(), "፼");
    assert_eq!(to_geez(10_001).unwrap(), "፼፩");
    assert_eq!(to_geez(10_100).unwrap(), "፼፻");
    assert_eq!(to_geez(20_000).unwrap(), "፪፼");
    assert_eq!(to_geez(1_000_000).unwrap(), "፻፼");
}

#[test]
fn localization_months_weekdays_and_formatting() {
    assert_eq!(month_name(EthiopianMonth::Meskerem, Locale::Am), "መስከረም");
    assert_eq!(month_name(EthiopianMonth::Pagume, Locale::Am), "ጳጉሜ");
    assert_eq!(month_name(EthiopianMonth::Hidar, Locale::En), "Hidar");
    assert_eq!(weekday_name(Weekday::Tuesday, Locale::Am), "ማክሰኞ");
    assert_eq!(weekday_name(Weekday::Sunday, Locale::En), "Sunday");

    let d = EthiopianDate::new(2019, 3, 29).unwrap(); // 2026-12-08 Tuesday
    assert_eq!(
        format_ethiopian_date(d, Locale::Am, NumeralSystem::Geez, DateFormat::Long),
        "ማክሰኞ፣ ኅዳር ፳፱ ቀን ፳፻፲፱ ዓ.ም."
    );
    assert_eq!(
        format_ethiopian_date(d, Locale::En, NumeralSystem::Arabic, DateFormat::Medium),
        "Hidar 29, 2019"
    );
    assert_eq!(
        format_ethiopian_date(d, Locale::En, NumeralSystem::Arabic, DateFormat::Short),
        "2019-03-29"
    );
}

#[test]
fn ethiopian_clock_six_hour_offset_and_period_boundaries() {
    // 00:00 -> 6:00 ሌሊት
    let midnight = EthiopianTime::from_civil(0, 0, 0).unwrap();
    assert_eq!(midnight.hour(), 6);
    assert_eq!(midnight.period(), TimePeriod::Lelit);
    assert_eq!(midnight.format(Locale::Am, NumeralSystem::Arabic, false), "06:00 ሌሊት");

    // 05:59 -> 11:59 ሌሊት
    let pre_dawn = EthiopianTime::from_civil(5, 59, 59).unwrap();
    assert_eq!(pre_dawn.hour(), 11);
    assert_eq!(pre_dawn.period(), TimePeriod::Lelit);

    // 06:00 -> 12:00 ጠዋት
    let morning = EthiopianTime::from_civil(6, 0, 0).unwrap();
    assert_eq!(morning.hour(), 12);
    assert_eq!(morning.period(), TimePeriod::Tewat);
    assert_eq!(morning.format(Locale::Am, NumeralSystem::Geez, false), "፲፪:00 ጠዋት");

    // 07:30 -> 1:30 ጠዋት
    let one_thirty = EthiopianTime::from_civil(7, 30, 0).unwrap();
    assert_eq!(one_thirty.hour(), 1);
    assert_eq!(one_thirty.period(), TimePeriod::Tewat);

    // 11:59 -> 5:59 ጠዋት
    let before_noon = EthiopianTime::from_civil(11, 59, 0).unwrap();
    assert_eq!(before_noon.hour(), 5);
    assert_eq!(before_noon.period(), TimePeriod::Tewat);

    // 12:00 -> 6:00 ቀን
    let noon = EthiopianTime::from_civil(12, 0, 0).unwrap();
    assert_eq!(noon.hour(), 6);
    assert_eq!(noon.period(), TimePeriod::Qen);

    // 17:59 -> 11:59 ቀን
    let late_afternoon = EthiopianTime::from_civil(17, 59, 0).unwrap();
    assert_eq!(late_afternoon.hour(), 11);
    assert_eq!(late_afternoon.period(), TimePeriod::Qen);

    // 18:00 -> 12:00 ማታ
    let evening = EthiopianTime::from_civil(18, 0, 0).unwrap();
    assert_eq!(evening.hour(), 12);
    assert_eq!(evening.period(), TimePeriod::Mata);

    // 23:59 -> 5:59 ማታ
    let late_evening = EthiopianTime::from_civil(23, 59, 0).unwrap();
    assert_eq!(late_evening.hour(), 5);
    assert_eq!(late_evening.period(), TimePeriod::Mata);

    assert_eq!(EthiopianTime::from_civil(24, 0, 0), Err(TimeError::InvalidHour(24)));
    assert_eq!(EthiopianTime::from_civil(10, 60, 0), Err(TimeError::InvalidMinute(60)));
    assert_eq!(EthiopianTime::from_civil(10, 0, 60), Err(TimeError::InvalidSecond(60)));
}

#[test]
fn cross_validate_against_icu4x_across_centuries() {
    use icu_calendar::{Date, cal::Ethiopian};

    let start = GregorianDate::new(1880, 1, 1).unwrap();
    let end = GregorianDate::new(2120, 12, 31).unwrap();
    for jdn in start.to_jdn()..=end.to_jdn() {
        let g = GregorianDate::from_jdn(jdn).unwrap();
        let e = EthiopianDate::from_gregorian(g).unwrap();

        let icu_iso = Date::try_new_iso(g.year(), g.month(), g.day()).unwrap();
        let icu_eth = Date::from_rata_die(icu_iso.to_rata_die(), Ethiopian::new());

        assert_eq!(icu_eth.year().extended_year(), e.year(), "year mismatch on {g}");
        assert_eq!(icu_eth.month().ordinal, e.month_number(), "month mismatch on {g}");
        assert_eq!(icu_eth.day_of_month().0, e.day(), "day mismatch on {g}");
    }
}
