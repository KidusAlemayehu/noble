//! Julian Day Number (JDN) conversions for proleptic Gregorian and Ethiopian calendars.

const ETHIOPIAN_EPOCH_JDN: i64 = 1_724_221;
const UNIX_EPOCH_JDN: i64 = 2_440_588;

pub(crate) fn is_ethiopian_leap(year: i32) -> bool {
    year >= 1 && year.rem_euclid(4) == 3
}

pub(crate) fn is_gregorian_leap(year: i32) -> bool {
    let y = i64::from(year);
    (y.rem_euclid(4) == 0 && y.rem_euclid(100) != 0) || y.rem_euclid(400) == 0
}

pub(crate) fn ethiopian_to_jdn(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year);
    ETHIOPIAN_EPOCH_JDN
        + 365 * (y - 1)
        + y.div_euclid(4)
        + 30 * i64::from(month - 1)
        + i64::from(day - 1)
}

pub(crate) fn jdn_to_ethiopian(jdn: i64) -> Option<(i32, u8, u8)> {
    if jdn < ETHIOPIAN_EPOCH_JDN {
        return None;
    }
    let days = jdn - ETHIOPIAN_EPOCH_JDN + 365;
    let cycle = days.div_euclid(1461);
    let r = days.rem_euclid(1461);
    let n = r / 365 - r / 1460;
    let year_i64 = 4 * cycle + n;
    let year = i32::try_from(year_i64).ok()?;
    let year_start = ETHIOPIAN_EPOCH_JDN + 365 * (year_i64 - 1) + year_i64.div_euclid(4);
    let doy = jdn - year_start;
    let month = (doy / 30 + 1) as u8;
    let day = (doy % 30 + 1) as u8;
    Some((year, month, day))
}

/// Howard Hinnant's `days_from_civil` shifted to Julian Day Number.
pub(crate) fn gregorian_to_jdn(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let m = i64::from(month);
    let d = i64::from(day);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468 + UNIX_EPOCH_JDN
}

/// Howard Hinnant's `civil_from_days` shifted from Julian Day Number.
pub(crate) fn jdn_to_gregorian(jdn: i64) -> Option<(i32, u8, u8)> {
    let z = (jdn - UNIX_EPOCH_JDN) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = i32::try_from(y + i64::from(m <= 2)).ok()?;
    Some((year, m as u8, d as u8))
}
