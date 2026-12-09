//! Timezone-aware current date and Ethiopian clock snapshot resolution.

use std::{fmt, str::FromStr};

use chrono::{Datelike, Local, Timelike, Utc};
use chrono_tz::Tz;
use noble_core::{EthiopianDate, EthiopianTime, GregorianDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeZoneMode {
    System,
    Iana(Tz),
}

impl FromStr for TimeZoneMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("system") || trimmed.eq_ignore_ascii_case("local") {
            return Ok(Self::System);
        }
        let tz: Tz = trimmed.parse().map_err(|_| {
            format!("unknown IANA timezone `{trimmed}` (expected `system` or e.g. `Africa/Addis_Ababa`)")
        })?;
        Ok(Self::Iana(tz))
    }
}

impl fmt::Display for TimeZoneMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System => f.write_str("system"),
            Self::Iana(tz) => write!(f, "{tz}"),
        }
    }
}

pub struct NowSnapshot {
    pub gregorian: GregorianDate,
    pub ethiopian: EthiopianDate,
    pub time: EthiopianTime,
    pub timezone_label: String,
}

pub fn resolve_now(tz: TimeZoneMode) -> Result<NowSnapshot, String> {
    let (y, m, d, hour, min, sec, tz_label) = match tz {
        TimeZoneMode::System => {
            let now = Local::now();
            (
                now.year(),
                now.month() as u8,
                now.day() as u8,
                now.hour() as u8,
                now.minute() as u8,
                now.second() as u8,
                format!("local ({})", now.offset()),
            )
        }
        TimeZoneMode::Iana(zone) => {
            let now = Utc::now().with_timezone(&zone);
            (
                now.year(),
                now.month() as u8,
                now.day() as u8,
                now.hour() as u8,
                now.minute() as u8,
                now.second() as u8,
                zone.to_string(),
            )
        }
    };

    let gregorian = GregorianDate::new(y, m, d).map_err(|e| e.to_string())?;
    let ethiopian = gregorian.to_ethiopian().map_err(|e| e.to_string())?;
    let time = EthiopianTime::from_civil(hour, min, sec).map_err(|e| e.to_string())?;

    Ok(NowSnapshot {
        gregorian,
        ethiopian,
        time,
        timezone_label: tz_label,
    })
}
