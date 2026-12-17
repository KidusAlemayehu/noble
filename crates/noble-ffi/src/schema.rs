//! Versioned JSON request/response structures for the Noble FFI boundary.

use noble_events::{RecurrenceInput, ReminderInput, ScheduledReminder, StoredEvent};
use serde::{Deserialize, Serialize};

pub const JSON_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FfiRequest {
    pub schema_version: u32,
    pub operation: String,
    pub locale: Option<String>,
    pub numerals: Option<String>,
    pub date_format: Option<String>,
    pub week_start: Option<String>,
    pub timezone: Option<String>,
    pub show_time: Option<bool>,
    pub include_seconds: Option<bool>,
    pub show_holidays: Option<bool>,
    pub include_islamic: Option<bool>,
    pub public_only: Option<bool>,
    pub holiday_limit: Option<usize>,
    pub year: Option<i32>,
    pub month: Option<u8>,
    pub date: Option<String>,
    pub calendar: Option<String>,
    pub from: Option<String>,
    pub upcoming_only: Option<bool>,
    pub store_path: Option<String>,
    pub event_id: Option<String>,
    pub filter: Option<String>,
    pub search: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub start_time: Option<Option<String>>,
    pub duration_minutes: Option<Option<u32>>,
    pub recurrence: Option<Option<RecurrenceInput>>,
    pub reminders: Option<Vec<ReminderInput>>,
    pub reminders_enabled: Option<bool>,
    pub default_reminder_minutes: Option<u32>,
    pub horizon_days: Option<i64>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct FfiSuccessEnvelope<T: Serialize> {
    pub ok: bool,
    pub schema_version: u32,
    pub data: T,
}

#[derive(Debug, Serialize)]
pub struct FfiErrorEnvelope {
    pub ok: bool,
    pub schema_version: u32,
    pub error: FfiErrorDetail,
}

#[derive(Debug, Serialize)]
pub struct FfiErrorDetail {
    pub code: &'static str,
    pub message: String,
}

impl FfiErrorEnvelope {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            ok: false,
            schema_version: JSON_SCHEMA_VERSION,
            error: FfiErrorDetail {
                code,
                message: message.into(),
            },
        }
    }

    pub fn to_json_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| {
            "{\"ok\":false,\"schema_version\":1,\"error\":{\"code\":\"serialization_failed\",\"message\":\"failed to serialize error\"}}".to_string()
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ConfigDto {
    pub locale: String,
    pub numerals: String,
    pub timezone: String,
    pub show_time: bool,
    pub include_seconds: bool,
    pub show_holidays: bool,
    pub include_islamic: bool,
    pub date_format: String,
    pub week_start: String,
    pub holiday_limit: usize,
}

#[derive(Debug, Serialize)]
pub struct HolidayDto {
    pub name: &'static str,
    pub name_am: &'static str,
    pub name_en: &'static str,
    pub ethiopian: String,
    pub ethiopian_formatted: String,
    pub gregorian: String,
    pub category: &'static str,
    pub basis: &'static str,
    pub estimated: bool,
    pub public_holiday: bool,
}

#[derive(Debug, Serialize)]
pub struct FastingDto {
    pub name: &'static str,
    pub name_am: &'static str,
    pub name_en: &'static str,
    pub start: String,
    pub end: String,
}

#[derive(Debug, Serialize)]
pub struct TimeDto {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub period_am: &'static str,
    pub period_en: &'static str,
    pub formatted: String,
    pub timezone: String,
}

#[derive(Debug, Serialize)]
pub struct DateReportDto {
    pub schema_version: u32,
    pub panel_label: String,
    pub config: ConfigDto,
    pub ethiopian: String,
    pub ethiopian_formatted: String,
    pub ethiopian_year: i32,
    pub ethiopian_month: u8,
    pub ethiopian_day: u8,
    pub month_name: &'static str,
    pub day_formatted: String,
    pub gregorian: String,
    pub gregorian_formatted: String,
    pub gregorian_short: String,
    pub weekday: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<TimeDto>,
    pub holidays_today: Vec<HolidayDto>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub upcoming_holidays: Vec<HolidayDto>,
    pub fasting: Vec<FastingDto>,
}

#[derive(Debug, Serialize)]
pub struct MonthDayDto {
    pub day: u8,
    pub day_formatted: String,
    pub ethiopian: String,
    pub ethiopian_formatted: String,
    pub gregorian: String,
    pub gregorian_formatted: String,
    pub gregorian_short: String,
    pub is_today: bool,
    pub holidays: Vec<HolidayDto>,
    pub fasting: Vec<FastingDto>,
    #[serde(default)]
    pub events: Vec<EventOccurrenceDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EventOccurrenceDto {
    pub event_id: String,
    pub title: String,
    pub description: String,
    pub start_time: Option<String>,
    pub duration_minutes: Option<u32>,
    pub recurring: bool,
    pub reminders_enabled: bool,
}

#[derive(Debug, Serialize)]
pub struct EventListResponseDto {
    pub schema_version: u32,
    pub reminders_enabled: bool,
    pub default_reminder_minutes: u32,
    pub events: Vec<StoredEvent>,
}

#[derive(Debug, Serialize)]
pub struct EventMutationDto {
    pub schema_version: u32,
    pub event: StoredEvent,
}

#[derive(Debug, Serialize)]
pub struct DeleteEventDto {
    pub schema_version: u32,
    pub deleted: bool,
    pub event_id: String,
}

#[derive(Debug, Serialize)]
pub struct ReminderSettingsDto {
    pub schema_version: u32,
    pub reminders_enabled: bool,
    pub default_reminder_minutes: u32,
}

#[derive(Debug, Serialize)]
pub struct UpcomingRemindersDto {
    pub schema_version: u32,
    pub reminders: Vec<ScheduledReminder>,
}

#[derive(Debug, Serialize)]
pub struct MonthCalendarDto {
    pub schema_version: u32,
    pub year: i32,
    pub year_formatted: String,
    pub month: u8,
    pub month_name: &'static str,
    pub month_name_am: &'static str,
    pub month_name_en: &'static str,
    pub title: String,
    pub gregorian_span: String,
    pub days_in_month: u8,
    pub is_leap_year: bool,
    pub week_start: String,
    pub weekdays: Vec<&'static str>,
    pub leading_empty_days: u8,
    pub prev_year: Option<i32>,
    pub prev_month: Option<u8>,
    pub next_year: i32,
    pub next_month: u8,
    pub today: String,
    pub days: Vec<MonthDayDto>,
    pub holidays_in_month: Vec<HolidayDto>,
}

#[derive(Debug, Serialize)]
pub struct HolidaysListDto {
    pub schema_version: u32,
    pub year: i32,
    pub holidays: Vec<HolidayDto>,
}

#[derive(Debug, Serialize)]
pub struct ConvertDto {
    pub schema_version: u32,
    pub direction: &'static str,
    pub ethiopian: String,
    pub ethiopian_formatted: String,
    pub gregorian: String,
    pub gregorian_formatted: String,
}

#[derive(Debug, Serialize)]
pub struct CapabilitiesDto {
    pub schema_version: u32,
    pub locales: &'static [&'static str],
    pub numerals: &'static [&'static str],
    pub date_formats: &'static [&'static str],
    pub week_starts: &'static [&'static str],
    pub operations: &'static [&'static str],
    pub min_holiday_limit: usize,
    pub max_holiday_limit: usize,
}
