//! Machine-readable JSON output with an explicit versioned schema.

use noble_core::{
    occurrences_in_range,
    DateFormat, EthiopianDate, EthiopianMonth, EthiopianTime, FastingPeriod, GregorianDate,
    Holiday, Locale, WeekStart, Weekday,
    holidays::{fasting_on_date, holidays_in_year},
    localization::{
        format_ethiopian_date, format_gregorian_date, gregorian_month_name, month_name,
        weekday_name, weekday_short_name,
    },
    numerals::format_number,
};
use serde::Serialize;

use crate::{cli::ConvertDirection, commands::events::open_store, config::AppConfig};

pub const JSON_SCHEMA_VERSION: u32 = 1;

#[derive(Serialize)]
struct ConfigDto {
    locale: String,
    numerals: String,
    show_time: bool,
    show_holidays: bool,
    date_format: String,
    week_start: String,
    holiday_limit: usize,
}

#[derive(Serialize)]
struct HolidayDto {
    name: &'static str,
    name_am: &'static str,
    name_en: &'static str,
    ethiopian: String,
    ethiopian_formatted: String,
    gregorian: String,
    category: &'static str,
    basis: &'static str,
    estimated: bool,
    public_holiday: bool,
}

#[derive(Serialize)]
struct FastingDto {
    name: &'static str,
    name_am: &'static str,
    name_en: &'static str,
    start: String,
    end: String,
}

#[derive(Serialize)]
struct TimeDto {
    hour: u8,
    minute: u8,
    second: u8,
    period_am: &'static str,
    period_en: &'static str,
    formatted: String,
    timezone: String,
}

#[derive(Serialize)]
struct DateReportDto {
    schema_version: u32,
    panel_label: String,
    config: ConfigDto,
    ethiopian: String,
    ethiopian_formatted: String,
    ethiopian_year: i32,
    ethiopian_month: u8,
    ethiopian_day: u8,
    gregorian: String,
    gregorian_formatted: String,
    weekday: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<TimeDto>,
    holidays_today: Vec<HolidayDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    upcoming_holidays: Vec<HolidayDto>,
    fasting: Vec<FastingDto>,
}

#[derive(Serialize)]
struct MonthDayDto {
    day: u8,
    day_formatted: String,
    ethiopian: String,
    ethiopian_formatted: String,
    gregorian: String,
    gregorian_formatted: String,
    gregorian_short: String,
    is_today: bool,
    holidays: Vec<HolidayDto>,
    fasting: Vec<FastingDto>,
    #[serde(default)]
    events: Vec<MonthEventDto>,
}

#[derive(Clone, Serialize)]
struct MonthEventDto {
    event_id: String,
    title: String,
    description: String,
    start_time: Option<String>,
    duration_minutes: Option<u32>,
    recurring: bool,
    reminders_enabled: bool,
}

#[derive(Serialize)]
struct MonthCalendarDto {
    schema_version: u32,
    year: i32,
    year_formatted: String,
    month: u8,
    month_name: &'static str,
    month_name_am: &'static str,
    month_name_en: &'static str,
    title: String,
    days_in_month: u8,
    is_leap_year: bool,
    week_start: String,
    weekdays: Vec<&'static str>,
    leading_empty_days: u8,
    prev_year: Option<i32>,
    prev_month: Option<u8>,
    next_year: i32,
    next_month: u8,
    today: String,
    days: Vec<MonthDayDto>,
    holidays_in_month: Vec<HolidayDto>,
}

#[derive(Serialize)]
struct HolidaysListDto {
    schema_version: u32,
    year: i32,
    holidays: Vec<HolidayDto>,
}

#[derive(Serialize)]
struct ConvertDto {
    schema_version: u32,
    direction: &'static str,
    ethiopian: String,
    ethiopian_formatted: String,
    gregorian: String,
}

#[allow(clippy::too_many_arguments)]
pub fn render_date_report(
    eth: EthiopianDate,
    greg: GregorianDate,
    time: Option<EthiopianTime>,
    tz_label: &str,
    today_holidays: &[Holiday],
    upcoming: &[Holiday],
    fasting: &[FastingPeriod],
    cfg: &AppConfig,
) -> Result<String, String> {
    let time_dto = if cfg.show_time {
        time.map(|t| TimeDto {
            hour: t.hour(),
            minute: t.minute(),
            second: t.second(),
            period_am: t.period().label(Locale::Am),
            period_en: t.period().label(Locale::En),
            formatted: t.format(cfg.locale, cfg.numerals, false),
            timezone: tz_label.to_string(),
        })
    } else {
        None
    };

    let compact_date = format_ethiopian_date(eth, cfg.locale, cfg.numerals, DateFormat::Medium);
    let panel_label = match &time_dto {
        Some(t) => format!("{compact_date} • {}", t.formatted),
        None => compact_date,
    };

    let dto = DateReportDto {
        schema_version: JSON_SCHEMA_VERSION,
        panel_label,
        config: ConfigDto {
            locale: cfg.locale.to_string(),
            numerals: cfg.numerals.to_string(),
            show_time: cfg.show_time,
            show_holidays: cfg.show_holidays,
            date_format: cfg.date_format.to_string(),
            week_start: cfg.week_start.to_string(),
            holiday_limit: cfg.holiday_limit.0,
        },
        ethiopian: eth.to_string(),
        ethiopian_formatted: format_ethiopian_date(eth, cfg.locale, cfg.numerals, cfg.date_format),
        ethiopian_year: eth.year(),
        ethiopian_month: eth.month_number(),
        ethiopian_day: eth.day(),
        gregorian: greg.to_string(),
        gregorian_formatted: format_gregorian_date(greg, Locale::En),
        weekday: weekday_name(eth.weekday(), cfg.locale).to_string(),
        time: time_dto,
        holidays_today: today_holidays.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
        upcoming_holidays: upcoming.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
        fasting: fasting.iter().map(|f| to_fasting_dto(f, cfg)).collect(),
    };

    serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
}

pub fn render_month(
    year: i32,
    month: u8,
    today: EthiopianDate,
    cfg: &AppConfig,
) -> Result<String, String> {
    let month_enum = EthiopianMonth::from_number(month)
        .ok_or_else(|| format!("invalid Ethiopian month `{month}` (expected 1..=13)"))?;
    let first_day = EthiopianDate::new(year, month, 1).map_err(|e| e.to_string())?;
    let days_in_month = EthiopianDate::days_in_month(year, month)
        .ok_or_else(|| format!("invalid Ethiopian year `{year}`"))?;

    let ordered_weekdays: [Weekday; 7] = match cfg.week_start {
        WeekStart::Sunday => [
            Weekday::Sunday,
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
        ],
        WeekStart::Monday => [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ],
    };
    let weekdays: Vec<&'static str> = ordered_weekdays
        .iter()
        .map(|w| weekday_short_name(*w, cfg.locale))
        .collect();
    let leading_empty_days = match cfg.week_start {
        WeekStart::Sunday => first_day.weekday().sunday_index(),
        WeekStart::Monday => first_day.weekday().monday_index(),
    };

    let (prev_year, prev_month) = if month == 1 {
        if year > 1 {
            (Some(year - 1), Some(13))
        } else {
            (None, None)
        }
    } else {
        (Some(year), Some(month - 1))
    };
    let (next_year, next_month) = if month == 13 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };

    let year_holidays = if cfg.show_holidays {
        holidays_in_year(year, true)
    } else {
        Vec::new()
    };
    let month_holidays: Vec<Holiday> = year_holidays
        .into_iter()
        .filter(|h| h.date.month_number() == month)
        .collect();

    let last_day = EthiopianDate::new(year, month, days_in_month).map_err(|e| e.to_string())?;
    let mut month_events: Vec<(EthiopianDate, MonthEventDto)> = Vec::new();
    if let Ok(store) = open_store(None) {
        for ev in &store.data().events {
            if let Ok(domain) = ev.to_domain() {
                for occ in occurrences_in_range(&domain, first_day, last_day) {
                    month_events.push((
                        occ.occurrence_date,
                        MonthEventDto {
                            event_id: domain.id.clone(),
                            title: domain.title.clone(),
                            description: domain.description.clone(),
                            start_time: ev.start_time.clone(),
                            duration_minutes: domain.duration_minutes,
                            recurring: domain.recurrence.is_some(),
                            reminders_enabled: domain.reminders_enabled,
                        },
                    ));
                }
            }
        }
    }

    let mut days = Vec::with_capacity(usize::from(days_in_month));
    for d in 1..=days_in_month {
        let date = EthiopianDate::new(year, month, d).expect("validated day");
        let greg = date.to_gregorian();
        let greg_m = gregorian_month_name(greg.month(), Locale::En).unwrap_or("");
        let greg_short = format!("{} {}", &greg_m[..3], greg.day());
        let day_holidays: Vec<HolidayDto> = month_holidays
            .iter()
            .filter(|h| h.date == date)
            .map(|h| to_holiday_dto(h, cfg))
            .collect();
        let day_fasting: Vec<FastingDto> = fasting_on_date(date)
            .iter()
            .map(|f| to_fasting_dto(f, cfg))
            .collect();

        days.push(MonthDayDto {
            day: d,
            day_formatted: format_number(u64::from(d), cfg.numerals).expect("day >= 1"),
            ethiopian: date.to_string(),
            ethiopian_formatted: format_ethiopian_date(
                date,
                cfg.locale,
                cfg.numerals,
                cfg.date_format,
            ),
            gregorian: greg.to_string(),
            gregorian_formatted: format_gregorian_date(greg, Locale::En),
            gregorian_short: greg_short,
            is_today: date == today,
            holidays: day_holidays,
            fasting: day_fasting,
            events: month_events
                .iter()
                .filter(|(d_occ, _)| *d_occ == date)
                .map(|(_, dto)| dto.clone())
                .collect(),
        });
    }

    let year_formatted = format_number(year as u64, cfg.numerals).expect("year >= 1");
    let m_name = month_name(month_enum, cfg.locale);
    let title = format!("{m_name} {year_formatted}");

    let dto = MonthCalendarDto {
        schema_version: JSON_SCHEMA_VERSION,
        year,
        year_formatted,
        month,
        month_name: m_name,
        month_name_am: month_name(month_enum, Locale::Am),
        month_name_en: month_name(month_enum, Locale::En),
        title,
        days_in_month,
        is_leap_year: EthiopianDate::is_leap_year(year),
        week_start: cfg.week_start.to_string(),
        weekdays,
        leading_empty_days,
        prev_year,
        prev_month,
        next_year,
        next_month,
        today: today.to_string(),
        days,
        holidays_in_month: month_holidays.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
    };

    serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
}

pub fn render_holidays(year: i32, holidays: &[Holiday], cfg: &AppConfig) -> Result<String, String> {
    let dto = HolidaysListDto {
        schema_version: JSON_SCHEMA_VERSION,
        year,
        holidays: holidays.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
    };
    serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
}

pub fn render_convert(
    eth: EthiopianDate,
    greg: GregorianDate,
    direction: ConvertDirection,
    cfg: &AppConfig,
) -> Result<String, String> {
    let dto = ConvertDto {
        schema_version: JSON_SCHEMA_VERSION,
        direction: match direction {
            ConvertDirection::GregorianToEthiopian => "gregorian_to_ethiopian",
            ConvertDirection::EthiopianToGregorian => "ethiopian_to_gregorian",
        },
        ethiopian: eth.to_string(),
        ethiopian_formatted: format_ethiopian_date(eth, cfg.locale, cfg.numerals, cfg.date_format),
        gregorian: greg.to_string(),
    };
    serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
}

fn to_holiday_dto(h: &Holiday, cfg: &AppConfig) -> HolidayDto {
    HolidayDto {
        name: h.name(cfg.locale),
        name_am: h.name_am,
        name_en: h.name_en,
        ethiopian: h.date.to_string(),
        ethiopian_formatted: format_ethiopian_date(
            h.date,
            cfg.locale,
            cfg.numerals,
            DateFormat::Medium,
        ),
        gregorian: h.date.to_gregorian().to_string(),
        category: match h.category {
            noble_core::HolidayCategory::National => "national",
            noble_core::HolidayCategory::Orthodox => "orthodox",
            noble_core::HolidayCategory::Islamic => "islamic",
        },
        basis: match h.basis {
            noble_core::CalculationBasis::Fixed => "fixed",
            noble_core::CalculationBasis::Calculated => "calculated",
            noble_core::CalculationBasis::EstimatedMoonSighting => "estimated_moon_sighting",
        },
        estimated: h.is_estimated(),
        public_holiday: h.is_public_holiday,
    }
}

fn to_fasting_dto(f: &FastingPeriod, cfg: &AppConfig) -> FastingDto {
    FastingDto {
        name: f.name(cfg.locale),
        name_am: f.name_am,
        name_en: f.name_en,
        start: f.start.to_string(),
        end: f.end.to_string(),
    }
}
