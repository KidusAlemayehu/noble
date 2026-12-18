//! Command execution and timezone-aware date/time resolution.

pub mod events;

use chrono::{Datelike, Local, Timelike, Utc};
use noble_core::{
    EthiopianDate, EthiopianTime, GregorianDate,
    holidays::{fasting_on_date, holidays_in_year, holidays_on_date, upcoming_holidays},
};

use crate::{
    cli::{CliArgs, Command, ConvertDirection},
    config::{AppConfig, TimeZoneMode},
    output,
};

/// Current calendar snapshot resolved in the configured timezone.
pub struct NowSnapshot {
    pub gregorian: GregorianDate,
    pub ethiopian: EthiopianDate,
    pub time: EthiopianTime,
    pub timezone_label: String,
}

/// Resolves the current Gregorian date, Ethiopian date, and Ethiopian time.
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

/// Parses `YYYY-MM-DD` strictly into `(year, month, day)`.
pub fn parse_ymd(input: &str) -> Result<(i32, u8, u8), String> {
    let parts: Vec<&str> = input.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(format!("invalid date `{input}` (expected YYYY-MM-DD)"));
    }
    let year: i32 = parts[0]
        .parse()
        .map_err(|_| format!("invalid year `{}` in `{input}`", parts[0]))?;
    let month: u8 = parts[1]
        .parse()
        .map_err(|_| format!("invalid month `{}` in `{input}`", parts[1]))?;
    let day: u8 = parts[2]
        .parse()
        .map_err(|_| format!("invalid day `{}` in `{input}`", parts[2]))?;
    Ok((year, month, day))
}

/// Executes a parsed CLI command using the validated configuration.
pub fn execute(args: &CliArgs, cfg: &AppConfig) -> Result<String, String> {
    match &args.command {
        Command::Today => {
            let snap = resolve_now(cfg.timezone)?;
            let today_holidays = if cfg.show_holidays {
                holidays_on_date(snap.ethiopian, true)
            } else {
                Vec::new()
            };
            let upcoming = if cfg.show_holidays {
                upcoming_holidays(snap.ethiopian, cfg.holiday_limit.0, true)
            } else {
                Vec::new()
            };
            let fasting = fasting_on_date(snap.ethiopian);

            if args.json {
                output::json::render_date_report(
                    snap.ethiopian,
                    snap.gregorian,
                    Some(snap.time),
                    &snap.timezone_label,
                    &today_holidays,
                    &upcoming,
                    &fasting,
                    cfg,
                )
            } else {
                Ok(output::text::render_today(
                    &snap,
                    &today_holidays,
                    &upcoming,
                    &fasting,
                    cfg,
                ))
            }
        }
        Command::Date {
            input,
            ethiopian_input,
        } => {
            let (ethiopian, gregorian, maybe_time, tz_label) = match input {
                Some(raw) => {
                    let (y, m, d) = parse_ymd(raw)?;
                    if *ethiopian_input {
                        let eth = EthiopianDate::new(y, m, d).map_err(|e| e.to_string())?;
                        let greg = eth.to_gregorian();
                        (eth, greg, None, cfg.timezone.to_string())
                    } else {
                        let greg = GregorianDate::new(y, m, d).map_err(|e| e.to_string())?;
                        let eth = greg.to_ethiopian().map_err(|e| e.to_string())?;
                        (eth, greg, None, cfg.timezone.to_string())
                    }
                }
                None => {
                    let snap = resolve_now(cfg.timezone)?;
                    (
                        snap.ethiopian,
                        snap.gregorian,
                        Some(snap.time),
                        snap.timezone_label,
                    )
                }
            };

            let day_holidays = if cfg.show_holidays {
                holidays_on_date(ethiopian, true)
            } else {
                Vec::new()
            };
            let fasting = fasting_on_date(ethiopian);

            if args.json {
                output::json::render_date_report(
                    ethiopian,
                    gregorian,
                    maybe_time,
                    &tz_label,
                    &day_holidays,
                    &[],
                    &fasting,
                    cfg,
                )
            } else {
                Ok(output::text::render_date(
                    ethiopian,
                    gregorian,
                    maybe_time,
                    &day_holidays,
                    &fasting,
                    cfg,
                ))
            }
        }
        Command::Month { year, month } => {
            let snap = resolve_now(cfg.timezone)?;
            let target_year = year.unwrap_or_else(|| snap.ethiopian.year());
            let target_month = month.unwrap_or_else(|| snap.ethiopian.month_number());
            if args.json {
                output::json::render_month(target_year, target_month, snap.ethiopian, cfg)
            } else {
                output::text::render_month(target_year, target_month, snap.ethiopian, cfg)
            }
        }
        Command::Holidays {
            year,
            upcoming,
            include_islamic,
            public_only,
        } => {
            let snap = resolve_now(cfg.timezone)?;
            let target_year = year.unwrap_or_else(|| snap.ethiopian.year());
            if target_year < 1 {
                return Err(format!(
                    "invalid Ethiopian year `{target_year}` (must be >= 1)"
                ));
            }
            let mut list = if *upcoming {
                upcoming_holidays(snap.ethiopian, cfg.holiday_limit.0, *include_islamic)
            } else {
                holidays_in_year(target_year, *include_islamic)
            };
            if *public_only {
                list.retain(|h| h.is_public_holiday);
            }

            if args.json {
                output::json::render_holidays(target_year, &list, cfg)
            } else {
                Ok(output::text::render_holidays(target_year, *upcoming, &list, cfg))
            }
        }
        Command::Convert { date, direction } => {
            let (y, m, d) = parse_ymd(date)?;
            let (eth, greg) = match direction {
                ConvertDirection::GregorianToEthiopian => {
                    let g = GregorianDate::new(y, m, d).map_err(|e| e.to_string())?;
                    let e = g.to_ethiopian().map_err(|e| e.to_string())?;
                    (e, g)
                }
                ConvertDirection::EthiopianToGregorian => {
                    let e = EthiopianDate::new(y, m, d).map_err(|e| e.to_string())?;
                    let g = e.to_gregorian();
                    (e, g)
                }
            };
            if args.json {
                output::json::render_convert(eth, greg, *direction, cfg)
            } else {
                Ok(output::text::render_convert(eth, greg, *direction, cfg))
            }
        }
        Command::Events(ev_cmd) => {
            let snap = resolve_now(cfg.timezone)?;
            events::execute_events(ev_cmd, args.json, cfg, snap.ethiopian)
        }
        Command::Reminders(rem_cmd) => events::execute_reminders(rem_cmd, args.json, cfg),
        Command::Argos => {
            let snap = resolve_now(cfg.timezone)?;
            let today_holidays = if cfg.show_holidays {
                holidays_on_date(snap.ethiopian, true)
            } else {
                Vec::new()
            };
            let upcoming = if cfg.show_holidays {
                upcoming_holidays(snap.ethiopian, cfg.holiday_limit.0, true)
            } else {
                Vec::new()
            };
            let fasting = fasting_on_date(snap.ethiopian);
            Ok(output::argos::render(
                &snap,
                &today_holidays,
                &upcoming,
                &fasting,
                cfg,
            ))
        }
        Command::Version | Command::Help => unreachable!("handled before config load"),
    }
}
