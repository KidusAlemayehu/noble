//! Machine-readable JSON output.

use noble_core::{
    EthiopianDate, EthiopianTime, FastingPeriod, GregorianDate, Holiday,
    localization::format_ethiopian_date,
};
use serde::Serialize;

use crate::{cli::ConvertDirection, config::AppConfig};

#[derive(Serialize)]
struct HolidayDto<'a> {
    name: &'a str,
    name_am: &'a str,
    name_en: &'a str,
    ethiopian: String,
    gregorian: String,
    category: &'static str,
    basis: &'static str,
    estimated: bool,
    public_holiday: bool,
}

#[derive(Serialize)]
struct FastingDto<'a> {
    name: &'a str,
    name_am: &'a str,
    name_en: &'a str,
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
struct DateReportDto<'a> {
    ethiopian: String,
    ethiopian_formatted: String,
    ethiopian_year: i32,
    ethiopian_month: u8,
    ethiopian_day: u8,
    gregorian: String,
    weekday: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<TimeDto>,
    holidays_today: Vec<HolidayDto<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    upcoming_holidays: Vec<HolidayDto<'a>>,
    fasting: Vec<FastingDto<'a>>,
}

#[derive(Serialize)]
struct HolidaysListDto<'a> {
    year: i32,
    holidays: Vec<HolidayDto<'a>>,
}

#[derive(Serialize)]
struct ConvertDto {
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
            period_am: t.period().label(noble_core::Locale::Am),
            period_en: t.period().label(noble_core::Locale::En),
            formatted: t.format(cfg.locale, cfg.numerals, false),
            timezone: tz_label.to_string(),
        })
    } else {
        None
    };

    let dto = DateReportDto {
        ethiopian: eth.to_string(),
        ethiopian_formatted: format_ethiopian_date(eth, cfg.locale, cfg.numerals, cfg.date_format),
        ethiopian_year: eth.year(),
        ethiopian_month: eth.month_number(),
        ethiopian_day: eth.day(),
        gregorian: greg.to_string(),
        weekday: noble_core::localization::weekday_name(eth.weekday(), cfg.locale).to_string(),
        time: time_dto,
        holidays_today: today_holidays.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
        upcoming_holidays: upcoming.iter().map(|h| to_holiday_dto(h, cfg)).collect(),
        fasting: fasting
            .iter()
            .map(|f| FastingDto {
                name: f.name(cfg.locale),
                name_am: f.name_am,
                name_en: f.name_en,
                start: f.start.to_string(),
                end: f.end.to_string(),
            })
            .collect(),
    };

    serde_json::to_string_pretty(&dto).map_err(|e| e.to_string())
}

pub fn render_holidays(year: i32, holidays: &[Holiday], cfg: &AppConfig) -> Result<String, String> {
    let dto = HolidaysListDto {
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

fn to_holiday_dto<'a>(h: &'a Holiday, cfg: &AppConfig) -> HolidayDto<'a> {
    HolidayDto {
        name: h.name(cfg.locale),
        name_am: h.name_am,
        name_en: h.name_en,
        ethiopian: h.date.to_string(),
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
