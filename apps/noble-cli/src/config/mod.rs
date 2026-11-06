//! Application configuration loaded via `typedenv` and overridden by CLI flags.

use std::{fmt, str::FromStr};

use chrono_tz::Tz;
use noble_core::{DateFormat, Locale, NumeralSystem, WeekStart};
use typedenv::Loader;

/// Selected timezone source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeZoneMode {
    /// Use the operating system's local timezone.
    System,
    /// Use an explicit IANA timezone (e.g. `Africa/Addis_Ababa`).
    Iana(Tz),
}

impl FromStr for TimeZoneMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("system") || trimmed.eq_ignore_ascii_case("local") {
            return Ok(Self::System);
        }
        let tz: Tz = trimmed
            .parse()
            .map_err(|_| format!("unknown IANA timezone `{trimmed}` (expected `system` or e.g. `Africa/Addis_Ababa`)"))?;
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

/// Bounded count of upcoming holidays (`1..=100`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HolidayLimit(pub usize);

impl Default for HolidayLimit {
    fn default() -> Self {
        Self(5)
    }
}

impl FromStr for HolidayLimit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value: usize = s
            .trim()
            .parse()
            .map_err(|_| format!("invalid integer `{s}`"))?;
        if !(1..=100).contains(&value) {
            return Err(format!("value `{value}` out of range (expected 1..=100)"));
        }
        Ok(Self(value))
    }
}

/// Configured logging verbosity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl FromStr for LogLevel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" | "warning" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            other => Err(format!(
                "unsupported log level `{other}` (expected error, warn, info, debug, or trace)"
            )),
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
            Self::Trace => "trace",
        };
        f.write_str(s)
    }
}

/// Fully validated Noble application settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub locale: Locale,
    pub numerals: NumeralSystem,
    pub timezone: TimeZoneMode,
    pub show_time: bool,
    pub show_holidays: bool,
    pub date_format: DateFormat,
    pub week_start: WeekStart,
    pub holiday_limit: HolidayLimit,
    pub log_level: LogLevel,
}

/// Optional overrides supplied via CLI arguments.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ConfigOverrides {
    pub locale: Option<Locale>,
    pub numerals: Option<NumeralSystem>,
    pub timezone: Option<TimeZoneMode>,
    pub show_time: Option<bool>,
    pub show_holidays: Option<bool>,
    pub date_format: Option<DateFormat>,
    pub holiday_limit: Option<HolidayLimit>,
}

impl AppConfig {
    /// Loads environment configuration once via `typedenv` and applies CLI overrides.
    pub fn load(overrides: &ConfigOverrides) -> Result<Self, typedenv::Errors> {
        let mut loader = Loader::new();

        let env_locale: Locale = loader.var_or("NOBLE_LOCALE", Locale::Am);
        let env_numerals: NumeralSystem = loader.var_or("NOBLE_NUMERALS", NumeralSystem::Geez);
        let env_timezone: TimeZoneMode = loader.var_or("NOBLE_TIMEZONE", TimeZoneMode::System);
        let env_show_time = loader.var_bool_or("NOBLE_SHOW_TIME", false);
        let env_show_holidays = loader.var_bool_or("NOBLE_SHOW_HOLIDAYS", true);
        let env_date_format: DateFormat = loader.var_or("NOBLE_DATE_FORMAT", DateFormat::Long);
        let env_week_start: WeekStart = loader.var_or("NOBLE_WEEK_START", WeekStart::Sunday);
        let env_holiday_limit: HolidayLimit =
            loader.var_or("NOBLE_HOLIDAY_LIMIT", HolidayLimit::default());
        let env_log_level: LogLevel = loader.var_or("NOBLE_LOG_LEVEL", LogLevel::Warn);

        loader.finish()?;

        Ok(Self {
            locale: overrides.locale.unwrap_or(env_locale),
            numerals: overrides.numerals.unwrap_or(env_numerals),
            timezone: overrides.timezone.unwrap_or(env_timezone),
            show_time: overrides.show_time.unwrap_or(env_show_time),
            show_holidays: overrides.show_holidays.unwrap_or(env_show_holidays),
            date_format: overrides.date_format.unwrap_or(env_date_format),
            week_start: env_week_start,
            holiday_limit: overrides.holiday_limit.unwrap_or(env_holiday_limit),
            log_level: env_log_level,
        })
    }
}
