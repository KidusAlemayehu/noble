//! Safe request dispatch and formatting over `noble-core`.

use noble_core::{
    CalculationBasis, DateFormat, EthiopianDate, EthiopianMonth, EthiopianTime, FastingPeriod,
    GregorianDate, Holiday, HolidayCategory, Locale, NumeralSystem, WeekStart, Weekday,
    holidays::{fasting_on_date, holidays_in_year, holidays_on_date, upcoming_holidays},
    localization::{
        format_ethiopian_date, format_gregorian_date, gregorian_month_name, month_name,
        weekday_name, weekday_short_name,
    },
    numerals::format_number, occurrences_in_range,
};
use noble_events::{
    CreateEventInput, EventFilter, EventStore, TimeZoneSpec, UpdateEventInput,
    compute_upcoming_reminders,
};
use serde::Serialize;

use crate::{
    schema::{
        CapabilitiesDto, ConfigDto, ConvertDto, DateReportDto, DeleteEventDto, EventListResponseDto,
        EventMutationDto, EventOccurrenceDto, FastingDto, FfiErrorEnvelope,
        FfiRequest, FfiSuccessEnvelope, HolidayDto, HolidaysListDto, JSON_SCHEMA_VERSION,
        MonthCalendarDto, MonthDayDto, ReminderSettingsDto, TimeDto, UpcomingRemindersDto,
    },
    timezone::{TimeZoneMode, resolve_now},
};

#[derive(Debug, Clone)]
struct ResolvedOptions {
    locale: Locale,
    numerals: NumeralSystem,
    date_format: DateFormat,
    week_start: WeekStart,
    timezone: TimeZoneMode,
    show_time: bool,
    include_seconds: bool,
    show_holidays: bool,
    include_islamic: bool,
    public_only: bool,
    holiday_limit: usize,
}

pub struct EngineError {
    pub code: &'static str,
    pub message: String,
}

impl EngineError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

pub fn dispatch_json_str(raw: &str) -> String {
    match handle_request(raw) {
        Ok(json) => json,
        Err(err) => FfiErrorEnvelope::new(err.code, err.message).to_json_string(),
    }
}

fn handle_request(raw: &str) -> Result<String, EngineError> {
    let req: FfiRequest = serde_json::from_str(raw)
        .map_err(|e| EngineError::new("invalid_request_json", e.to_string()))?;

    if req.schema_version != JSON_SCHEMA_VERSION {
        return Err(EngineError::new(
            "unsupported_schema_version",
            format!(
                "unsupported schema_version `{}` (expected `{}`)",
                req.schema_version, JSON_SCHEMA_VERSION
            ),
        ));
    }

    let opts = parse_options(&req)?;

    match req.operation.as_str() {
        "get_capabilities" => ok_json(CapabilitiesDto {
            schema_version: JSON_SCHEMA_VERSION,
            locales: &["am", "en"],
            numerals: &["geez", "arabic"],
            date_formats: &["short", "medium", "long"],
            week_starts: &["sunday", "monday"],
            operations: &[
                "get_capabilities",
                "get_today",
                "get_date",
                "get_month",
                "get_holidays",
                "convert_date",
                "list_events",
                "create_event",
                "update_event",
                "delete_event",
                "set_reminder_settings",
                "get_upcoming_reminders",
            ],
            min_holiday_limit: 1,
            max_holiday_limit: 100,
        }),
        "get_today" => {
            let snap = resolve_now(opts.timezone)
                .map_err(|e| EngineError::new("clock_resolution_failed", e))?;
            let today_holidays = if opts.show_holidays {
                filter_holidays(holidays_on_date(snap.ethiopian, opts.include_islamic), opts.public_only)
            } else {
                Vec::new()
            };
            let upcoming = if opts.show_holidays {
                let raw_upcoming = upcoming_holidays(
                    snap.ethiopian,
                    if opts.public_only { 100 } else { opts.holiday_limit },
                    opts.include_islamic,
                );
                filter_holidays(raw_upcoming, opts.public_only)
                    .into_iter()
                    .take(opts.holiday_limit)
                    .collect()
            } else {
                Vec::new()
            };
            let fasting = fasting_on_date(snap.ethiopian);

            ok_json(build_date_report(
                snap.ethiopian,
                snap.gregorian,
                Some(snap.time),
                &snap.timezone_label,
                &today_holidays,
                &upcoming,
                &fasting,
                &opts,
            )?)
        }
        "get_date" => {
            let raw_date = req
                .date
                .as_deref()
                .ok_or_else(|| EngineError::new("missing_field", "`date` is required for `get_date`"))?;
            let calendar = parse_calendar_kind(req.calendar.as_deref().unwrap_or("gregorian"))?;
            let (y, m, d) = parse_ymd(raw_date)?;

            let (eth, greg) = match calendar {
                CalendarKind::Gregorian => {
                    let g = GregorianDate::new(y, m, d)
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    let e = g
                        .to_ethiopian()
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    (e, g)
                }
                CalendarKind::Ethiopian => {
                    let e = EthiopianDate::new(y, m, d)
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    (e, e.to_gregorian())
                }
            };

            let day_holidays = if opts.show_holidays {
                filter_holidays(holidays_on_date(eth, opts.include_islamic), opts.public_only)
            } else {
                Vec::new()
            };
            let fasting = fasting_on_date(eth);
            let tz_label = opts.timezone.to_string();

            ok_json(build_date_report(
                eth,
                greg,
                None,
                &tz_label,
                &day_holidays,
                &[],
                &fasting,
                &opts,
            )?)
        }
        "get_month" => {
            let snap = resolve_now(opts.timezone)
                .map_err(|e| EngineError::new("clock_resolution_failed", e))?;
            let (year, month) = match (req.year, req.month) {
                (Some(y), Some(m)) => (y, m),
                (None, None) => (snap.ethiopian.year(), snap.ethiopian.month_number()),
                _ => {
                    return Err(EngineError::new(
                        "invalid_parameters",
                        "both `year` and `month` must be supplied together for `get_month`",
                    ));
                }
            };
            ok_json(build_month_calendar(year, month, snap.ethiopian, &opts, req.store_path.as_deref())?)
        }
        "get_holidays" => {
            let snap = resolve_now(opts.timezone)
                .map_err(|e| EngineError::new("clock_resolution_failed", e))?;
            let target_year = req.year.unwrap_or_else(|| snap.ethiopian.year());
            if target_year < 1 {
                return Err(EngineError::new(
                    "invalid_date",
                    format!("Ethiopian year `{target_year}` must be >= 1"),
                ));
            }
            let list = if req.upcoming_only.unwrap_or(false) {
                let raw_list = upcoming_holidays(
                    snap.ethiopian,
                    if opts.public_only { 100 } else { opts.holiday_limit },
                    opts.include_islamic,
                );
                filter_holidays(raw_list, opts.public_only)
                    .into_iter()
                    .take(opts.holiday_limit)
                    .collect()
            } else {
                filter_holidays(
                    holidays_in_year(target_year, opts.include_islamic),
                    opts.public_only,
                )
            };

            ok_json(HolidaysListDto {
                schema_version: JSON_SCHEMA_VERSION,
                year: target_year,
                holidays: list
                    .iter()
                    .map(|h| to_holiday_dto(h, opts.locale, opts.numerals))
                    .collect::<Result<Vec<_>, _>>()?,
            })
        }
        "convert_date" => {
            let raw_date = req.date.as_deref().ok_or_else(|| {
                EngineError::new("missing_field", "`date` is required for `convert_date`")
            })?;
            let from = parse_calendar_kind(req.from.as_deref().unwrap_or("gregorian"))?;
            let (y, m, d) = parse_ymd(raw_date)?;

            let (eth, greg, direction) = match from {
                CalendarKind::Gregorian => {
                    let g = GregorianDate::new(y, m, d)
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    let e = g
                        .to_ethiopian()
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    (e, g, "gregorian_to_ethiopian")
                }
                CalendarKind::Ethiopian => {
                    let e = EthiopianDate::new(y, m, d)
                        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
                    (e, e.to_gregorian(), "ethiopian_to_gregorian")
                }
            };

            ok_json(ConvertDto {
                schema_version: JSON_SCHEMA_VERSION,
                direction,
                ethiopian: eth.to_string(),
                ethiopian_formatted: format_ethiopian_date(
                    eth,
                    opts.locale,
                    opts.numerals,
                    opts.date_format,
                ),
                gregorian: greg.to_string(),
                gregorian_formatted: format_gregorian_date(greg, opts.locale),
            })
        }
        "list_events" => {
            let store = open_event_store(req.store_path.as_deref())?;
            let snap = resolve_now(opts.timezone)
                .map_err(|e| EngineError::new("clock_resolution_failed", e))?;
            let filter = EventFilter::parse(req.filter.as_deref().unwrap_or("all"))
                .map_err(|e| EngineError::new("invalid_parameters", e.to_string()))?;
            let events = store
                .list_events(filter, snap.ethiopian, req.search.as_deref())
                .map_err(|e| EngineError::new("event_store_error", e.to_string()))?;
            ok_json(EventListResponseDto {
                schema_version: JSON_SCHEMA_VERSION,
                reminders_enabled: store.data().reminders_enabled,
                default_reminder_minutes: store.data().default_reminder_minutes,
                events,
            })
        }
        "create_event" => {
            let mut store = open_event_store(req.store_path.as_deref())?;
            let title = req.title.clone().ok_or_else(|| {
                EngineError::new("missing_field", "`title` is required for `create_event`")
            })?;
            let start_date = req.start_date.clone().ok_or_else(|| {
                EngineError::new("missing_field", "`start_date` is required for `create_event`")
            })?;
            let event = store
                .create_event(CreateEventInput {
                    title,
                    description: req.description.clone().unwrap_or_default(),
                    start_date,
                    start_time: req.start_time.clone().flatten(),
                    duration_minutes: req.duration_minutes.flatten(),
                    recurrence: req.recurrence.clone().flatten(),
                    reminders: req.reminders.clone().unwrap_or_default(),
                    reminders_enabled: req.reminders_enabled.unwrap_or(true),
                })
                .map_err(|e| EngineError::new("event_validation_error", e.to_string()))?;
            ok_json(EventMutationDto {
                schema_version: JSON_SCHEMA_VERSION,
                event,
            })
        }
        "update_event" => {
            let mut store = open_event_store(req.store_path.as_deref())?;
            let id = req.event_id.clone().ok_or_else(|| {
                EngineError::new("missing_field", "`event_id` is required for `update_event`")
            })?;
            let event = store
                .update_event(UpdateEventInput {
                    id,
                    title: req.title.clone(),
                    description: req.description.clone(),
                    start_date: req.start_date.clone(),
                    start_time: req.start_time.clone(),
                    duration_minutes: req.duration_minutes,
                    recurrence: req.recurrence.clone(),
                    reminders: req.reminders.clone(),
                    reminders_enabled: req.reminders_enabled,
                })
                .map_err(|e| EngineError::new("event_validation_error", e.to_string()))?;
            ok_json(EventMutationDto {
                schema_version: JSON_SCHEMA_VERSION,
                event,
            })
        }
        "delete_event" => {
            let mut store = open_event_store(req.store_path.as_deref())?;
            let id = req.event_id.clone().ok_or_else(|| {
                EngineError::new("missing_field", "`event_id` is required for `delete_event`")
            })?;
            let deleted = store
                .delete_event(&id)
                .map_err(|e| EngineError::new("event_store_error", e.to_string()))?;
            ok_json(DeleteEventDto {
                schema_version: JSON_SCHEMA_VERSION,
                deleted,
                event_id: id,
            })
        }
        "set_reminder_settings" => {
            let mut store = open_event_store(req.store_path.as_deref())?;
            store
                .set_global_reminder_settings(req.reminders_enabled, req.default_reminder_minutes)
                .map_err(|e| EngineError::new("event_validation_error", e.to_string()))?;
            ok_json(ReminderSettingsDto {
                schema_version: JSON_SCHEMA_VERSION,
                reminders_enabled: store.data().reminders_enabled,
                default_reminder_minutes: store.data().default_reminder_minutes,
            })
        }
        "get_upcoming_reminders" => {
            let store = open_event_store(req.store_path.as_deref())?;
            let tz = TimeZoneSpec::parse(&opts.timezone.to_string())
                .map_err(|e| EngineError::new("invalid_config", e.to_string()))?;
            let now_epoch = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
                .unwrap_or(0);
            let horizon_days = req.horizon_days.unwrap_or(30).clamp(1, 366);
            let limit = req.limit.unwrap_or(60).clamp(1, 200);
            let reminders = compute_upcoming_reminders(&store, tz, now_epoch, horizon_days, limit)
                .map_err(|e| EngineError::new("reminder_schedule_error", e.to_string()))?;
            ok_json(UpcomingRemindersDto {
                schema_version: JSON_SCHEMA_VERSION,
                reminders,
            })
        }
        other => Err(EngineError::new(
            "unknown_operation",
            format!("unsupported operation `{other}`"),
        )),
    }
}

fn ok_json<T: Serialize>(data: T) -> Result<String, EngineError> {
    let envelope = FfiSuccessEnvelope {
        ok: true,
        schema_version: JSON_SCHEMA_VERSION,
        data,
    };
    serde_json::to_string(&envelope)
        .map_err(|e| EngineError::new("serialization_failed", e.to_string()))
}

fn parse_options(req: &FfiRequest) -> Result<ResolvedOptions, EngineError> {
    let locale = match req.locale.as_deref() {
        Some(raw) => raw
            .parse::<Locale>()
            .map_err(|e| EngineError::new("invalid_config", e))?,
        None => Locale::Am,
    };
    let numerals = match req.numerals.as_deref() {
        Some(raw) => raw
            .parse::<NumeralSystem>()
            .map_err(|e| EngineError::new("invalid_config", e))?,
        None => NumeralSystem::Geez,
    };
    let date_format = match req.date_format.as_deref() {
        Some(raw) => raw
            .parse::<DateFormat>()
            .map_err(|e| EngineError::new("invalid_config", e))?,
        None => DateFormat::Long,
    };
    let week_start = match req.week_start.as_deref() {
        Some(raw) => raw
            .parse::<WeekStart>()
            .map_err(|e| EngineError::new("invalid_config", e))?,
        None => WeekStart::Sunday,
    };
    let timezone = match req.timezone.as_deref() {
        Some(raw) => raw
            .parse::<TimeZoneMode>()
            .map_err(|e| EngineError::new("invalid_config", e))?,
        None => TimeZoneMode::System,
    };
    let holiday_limit = req.holiday_limit.unwrap_or(5);
    if !(1..=100).contains(&holiday_limit) {
        return Err(EngineError::new(
            "invalid_config",
            format!("holiday_limit `{holiday_limit}` out of range (expected 1..=100)"),
        ));
    }

    Ok(ResolvedOptions {
        locale,
        numerals,
        date_format,
        week_start,
        timezone,
        show_time: req.show_time.unwrap_or(false),
        include_seconds: req.include_seconds.unwrap_or(false),
        show_holidays: req.show_holidays.unwrap_or(true),
        include_islamic: req.include_islamic.unwrap_or(true),
        public_only: req.public_only.unwrap_or(false),
        holiday_limit,
    })
}

enum CalendarKind {
    Gregorian,
    Ethiopian,
}

fn parse_calendar_kind(raw: &str) -> Result<CalendarKind, EngineError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "gregorian" | "greg" => Ok(CalendarKind::Gregorian),
        "ethiopian" | "eth" => Ok(CalendarKind::Ethiopian),
        other => Err(EngineError::new(
            "invalid_parameters",
            format!("unsupported calendar `{other}` (expected `gregorian` or `ethiopian`)"),
        )),
    }
}

fn parse_ymd(input: &str) -> Result<(i32, u8, u8), EngineError> {
    let parts: Vec<&str> = input.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(EngineError::new(
            "invalid_date",
            format!("invalid date `{input}` (expected YYYY-MM-DD)"),
        ));
    }
    let year: i32 = parts[0].parse().map_err(|_| {
        EngineError::new("invalid_date", format!("invalid year `{}` in `{input}`", parts[0]))
    })?;
    let month: u8 = parts[1].parse().map_err(|_| {
        EngineError::new(
            "invalid_date",
            format!("invalid month `{}` in `{input}`", parts[1]),
        )
    })?;
    let day: u8 = parts[2].parse().map_err(|_| {
        EngineError::new("invalid_date", format!("invalid day `{}` in `{input}`", parts[2]))
    })?;
    Ok((year, month, day))
}

fn filter_holidays(holidays: Vec<Holiday>, public_only: bool) -> Vec<Holiday> {
    if public_only {
        holidays.into_iter().filter(|h| h.is_public_holiday).collect()
    } else {
        holidays
    }
}

#[allow(clippy::too_many_arguments)]
fn build_date_report(
    eth: EthiopianDate,
    greg: GregorianDate,
    time: Option<EthiopianTime>,
    tz_label: &str,
    today_holidays: &[Holiday],
    upcoming: &[Holiday],
    fasting: &[FastingPeriod],
    opts: &ResolvedOptions,
) -> Result<DateReportDto, EngineError> {
    let time_dto = if opts.show_time {
        time.map(|t| TimeDto {
            hour: t.hour(),
            minute: t.minute(),
            second: t.second(),
            period_am: t.period().label(Locale::Am),
            period_en: t.period().label(Locale::En),
            formatted: t.format(opts.locale, opts.numerals, opts.include_seconds),
            timezone: tz_label.to_string(),
        })
    } else {
        None
    };

    let compact_date =
        format_ethiopian_date(eth, opts.locale, opts.numerals, DateFormat::Medium);
    let panel_label = match &time_dto {
        Some(t) => format!("{compact_date} • {}", t.formatted),
        None => compact_date,
    };
    let day_formatted = format_number(u64::from(eth.day()), opts.numerals)
        .map_err(|e| EngineError::new("numeral_error", e.to_string()))?;
    let greg_m = gregorian_month_name(greg.month(), Locale::En).unwrap_or("");
    let greg_short_m = &greg_m[..greg_m.len().min(3)];
    let gregorian_short = format!("{greg_short_m} {}", greg.day());

    Ok(DateReportDto {
        schema_version: JSON_SCHEMA_VERSION,
        panel_label,
        config: ConfigDto {
            locale: opts.locale.to_string(),
            numerals: opts.numerals.to_string(),
            timezone: opts.timezone.to_string(),
            show_time: opts.show_time,
            include_seconds: opts.include_seconds,
            show_holidays: opts.show_holidays,
            include_islamic: opts.include_islamic,
            date_format: opts.date_format.to_string(),
            week_start: opts.week_start.to_string(),
            holiday_limit: opts.holiday_limit,
        },
        ethiopian: eth.to_string(),
        ethiopian_formatted: format_ethiopian_date(
            eth,
            opts.locale,
            opts.numerals,
            opts.date_format,
        ),
        ethiopian_year: eth.year(),
        ethiopian_month: eth.month_number(),
        ethiopian_day: eth.day(),
        month_name: month_name(eth.month(), opts.locale),
        day_formatted,
        gregorian: greg.to_string(),
        gregorian_formatted: format_gregorian_date(greg, opts.locale),
        gregorian_short,
        weekday: weekday_name(eth.weekday(), opts.locale).to_string(),
        time: time_dto,
        holidays_today: today_holidays
            .iter()
            .map(|h| to_holiday_dto(h, opts.locale, opts.numerals))
            .collect::<Result<Vec<_>, _>>()?,
        upcoming_holidays: upcoming
            .iter()
            .map(|h| to_holiday_dto(h, opts.locale, opts.numerals))
            .collect::<Result<Vec<_>, _>>()?,
        fasting: fasting
            .iter()
            .map(|f| to_fasting_dto(f, opts.locale))
            .collect(),
    })
}

fn open_event_store(path: Option<&str>) -> Result<EventStore, EngineError> {
    match path {
        Some(p) if !p.trim().is_empty() => EventStore::open(p),
        _ => EventStore::open_default(),
    }
    .map_err(|e| EngineError::new("event_store_error", e.to_string()))
}

fn build_month_calendar(
    year: i32,
    month: u8,
    today: EthiopianDate,
    opts: &ResolvedOptions,
    store_path: Option<&str>,
) -> Result<MonthCalendarDto, EngineError> {
    let month_enum = EthiopianMonth::from_number(month).ok_or_else(|| {
        EngineError::new(
            "invalid_date",
            format!("invalid Ethiopian month `{month}` (expected 1..=13)"),
        )
    })?;
    let first_day = EthiopianDate::new(year, month, 1)
        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
    let days_in_month = EthiopianDate::days_in_month(year, month).ok_or_else(|| {
        EngineError::new("invalid_date", format!("invalid Ethiopian year `{year}`"))
    })?;
    let last_day = EthiopianDate::new(year, month, days_in_month)
        .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;

    let ordered_weekdays: [Weekday; 7] = match opts.week_start {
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
        .map(|w| weekday_short_name(*w, opts.locale))
        .collect();
    let leading_empty_days = match opts.week_start {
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

    let month_holidays: Vec<Holiday> = if opts.show_holidays {
        filter_holidays(
            holidays_in_year(year, opts.include_islamic),
            opts.public_only,
        )
        .into_iter()
        .filter(|h| h.date.month_number() == month)
        .collect()
    } else {
        Vec::new()
    };

    let store = open_event_store(store_path).ok();
    let mut month_occurrences: Vec<(EthiopianDate, EventOccurrenceDto)> = Vec::new();
    if let Some(st) = &store {
        for ev in &st.data().events {
            if let Ok(domain) = ev.to_domain() {
                for occ in occurrences_in_range(&domain, first_day, last_day) {
                    month_occurrences.push((
                        occ.occurrence_date,
                        EventOccurrenceDto {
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
        let date = EthiopianDate::new(year, month, d)
            .map_err(|e| EngineError::new("invalid_date", e.to_string()))?;
        let greg = date.to_gregorian();
        let greg_m = gregorian_month_name(greg.month(), Locale::En).unwrap_or("");
        let greg_short_m = &greg_m[..greg_m.len().min(3)];
        let greg_short = format!("{greg_short_m} {}", greg.day());
        let day_holidays = month_holidays
            .iter()
            .filter(|h| h.date == date)
            .map(|h| to_holiday_dto(h, opts.locale, opts.numerals))
            .collect::<Result<Vec<_>, _>>()?;
        let day_fasting = fasting_on_date(date)
            .iter()
            .map(|f| to_fasting_dto(f, opts.locale))
            .collect();
        let day_formatted = format_number(u64::from(d), opts.numerals)
            .map_err(|e| EngineError::new("numeral_error", e.to_string()))?;

        days.push(MonthDayDto {
            day: d,
            day_formatted,
            ethiopian: date.to_string(),
            ethiopian_formatted: format_ethiopian_date(
                date,
                opts.locale,
                opts.numerals,
                opts.date_format,
            ),
            gregorian: greg.to_string(),
            gregorian_formatted: format_gregorian_date(greg, opts.locale),
            gregorian_short: greg_short,
            is_today: date == today,
            holidays: day_holidays,
            fasting: day_fasting,
            events: month_occurrences
                .iter()
                .filter(|(d_occ, _)| *d_occ == date)
                .map(|(_, dto)| dto.clone())
                .collect(),
        });
    }

    let first_greg = first_day.to_gregorian();
    let last_greg = last_day.to_gregorian();
    let gregorian_span = format_gregorian_span(first_greg, last_greg);

    let year_formatted = format_number(year as u64, opts.numerals)
        .map_err(|e| EngineError::new("numeral_error", e.to_string()))?;
    let m_name = month_name(month_enum, opts.locale);
    let title = format!("{m_name} {year_formatted}");

    let holidays_in_month = month_holidays
        .iter()
        .map(|h| to_holiday_dto(h, opts.locale, opts.numerals))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(MonthCalendarDto {
        schema_version: JSON_SCHEMA_VERSION,
        year,
        year_formatted,
        month,
        month_name: m_name,
        month_name_am: month_name(month_enum, Locale::Am),
        month_name_en: month_name(month_enum, Locale::En),
        title,
        gregorian_span,
        days_in_month,
        is_leap_year: EthiopianDate::is_leap_year(year),
        week_start: opts.week_start.to_string(),
        weekdays,
        leading_empty_days,
        prev_year,
        prev_month,
        next_year,
        next_month,
        today: today.to_string(),
        days,
        holidays_in_month,
    })
}

fn format_gregorian_span(first: GregorianDate, last: GregorianDate) -> String {
    let m1 = gregorian_month_name(first.month(), Locale::En).unwrap_or("");
    let m2 = gregorian_month_name(last.month(), Locale::En).unwrap_or("");
    if first.year() == last.year() {
        if first.month() == last.month() {
            format!("{m1} {}", first.year())
        } else {
            format!("{m1} – {m2} {}", first.year())
        }
    } else {
        format!("{m1} {} – {m2} {}", first.year(), last.year())
    }
}

fn to_holiday_dto(
    h: &Holiday,
    locale: Locale,
    numerals: NumeralSystem,
) -> Result<HolidayDto, EngineError> {
    Ok(HolidayDto {
        name: h.name(locale),
        name_am: h.name_am,
        name_en: h.name_en,
        ethiopian: h.date.to_string(),
        ethiopian_formatted: format_ethiopian_date(
            h.date,
            locale,
            numerals,
            DateFormat::Medium,
        ),
        gregorian: h.date.to_gregorian().to_string(),
        category: match h.category {
            HolidayCategory::National => "national",
            HolidayCategory::Orthodox => "orthodox",
            HolidayCategory::Islamic => "islamic",
        },
        basis: match h.basis {
            CalculationBasis::Fixed => "fixed",
            CalculationBasis::Calculated => "calculated",
            CalculationBasis::EstimatedMoonSighting => "estimated_moon_sighting",
        },
        estimated: h.is_estimated(),
        public_holiday: h.is_public_holiday,
    })
}

fn to_fasting_dto(f: &FastingPeriod, locale: Locale) -> FastingDto {
    FastingDto {
        name: f.name(locale),
        name_am: f.name_am,
        name_en: f.name_en,
        start: f.start.to_string(),
        end: f.end.to_string(),
    }
}
