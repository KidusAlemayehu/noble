//! CLI handlers for `noble events` and `noble reminders` subcommands.

use std::{process::Command as ProcessCommand, time::{SystemTime, UNIX_EPOCH}};

use noble_core::{EthiopianDate, GregorianDate};
use noble_events::{
    CreateEventInput, EventFilter, EventStore, RecurrenceInput, ReminderInput, ScheduledReminder,
    TimeZoneSpec, compute_due_reminders, compute_upcoming_reminders,
};
use serde::Serialize;

use crate::{
    cli::{EventsCommand, RemindersCommand},
    commands::parse_ymd,
    config::{AppConfig, TimeZoneMode},
};

#[derive(Serialize)]
struct CliEventListJson {
    schema_version: u32,
    reminders_enabled: bool,
    default_reminder_minutes: u32,
    events: Vec<noble_events::StoredEvent>,
}

#[derive(Serialize)]
struct CliEventSingleJson {
    schema_version: u32,
    event: noble_events::StoredEvent,
}

#[derive(Serialize)]
struct CliDeleteJson {
    schema_version: u32,
    deleted: bool,
    event_id: String,
}

#[derive(Serialize)]
struct CliRemindersJson {
    schema_version: u32,
    reminders: Vec<ScheduledReminder>,
}

#[derive(Serialize)]
struct CliDispatchJson {
    schema_version: u32,
    dispatched_count: usize,
    dry_run: bool,
    reminders: Vec<ScheduledReminder>,
}

pub fn open_store(store_override: Option<&str>) -> Result<EventStore, String> {
    match store_override {
        Some(path) if !path.trim().is_empty() => EventStore::open(path),
        _ => EventStore::open_default(),
    }
    .map_err(|e| e.to_string())
}

pub fn execute_events(
    cmd: &EventsCommand,
    json: bool,
    cfg: &AppConfig,
    today_eth: EthiopianDate,
) -> Result<String, String> {
    match cmd {
        EventsCommand::List {
            filter,
            search,
            store_path,
        } => {
            let store = open_store(store_path.as_deref())?;
            let parsed_filter = EventFilter::parse(filter).map_err(|e| e.to_string())?;
            let events = store
                .list_events(parsed_filter, today_eth, search.as_deref())
                .map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&CliEventListJson {
                    schema_version: 1,
                    reminders_enabled: store.data().reminders_enabled,
                    default_reminder_minutes: store.data().default_reminder_minutes,
                    events,
                })
                .map_err(|e| e.to_string());
            }
            if events.is_empty() {
                return Ok("No matching events.".to_string());
            }
            let mut lines = Vec::with_capacity(events.len() + 1);
            lines.push(format!(
                "Events ({} total, global reminders: {}):",
                events.len(),
                if store.data().reminders_enabled { "on" } else { "off" }
            ));
            for ev in events {
                let time_part = ev.start_time.as_deref().unwrap_or("all-day");
                let rec_part = ev
                    .recurrence
                    .as_ref()
                    .map(|r| format!(" [repeats {} x{}]", r.frequency, r.interval))
                    .unwrap_or_default();
                lines.push(format!(
                    "  {} | {} {} | {}{}",
                    ev.id, ev.start_date, time_part, ev.title, rec_part
                ));
            }
            Ok(lines.join("\n"))
        }
        EventsCommand::Add {
            title,
            description,
            date,
            ethiopian_input,
            time,
            duration,
            repeat,
            interval,
            count,
            until,
            remind_minutes,
            no_reminders,
            store_path,
        } => {
            let mut store = open_store(store_path.as_deref())?;
            let (y, m, d) = parse_ymd(date)?;
            let eth_date = if *ethiopian_input {
                EthiopianDate::new(y, m, d).map_err(|e| e.to_string())?
            } else {
                let g = GregorianDate::new(y, m, d).map_err(|e| e.to_string())?;
                g.to_ethiopian().map_err(|e| e.to_string())?
            };

            let recurrence = repeat.as_ref().map(|freq| {
                let (end_type, cnt, until_eth) = if let Some(c) = count {
                    ("count".to_string(), Some(*c), None)
                } else if let Some(u) = until {
                    ("until".to_string(), None, Some(u.clone()))
                } else {
                    ("never".to_string(), None, None)
                };
                RecurrenceInput {
                    frequency: freq.clone(),
                    interval: *interval,
                    end_type,
                    count: cnt,
                    until_ethiopian: until_eth,
                    pagume_policy: None,
                }
            });

            let reminders = if *no_reminders {
                Vec::new()
            } else if remind_minutes.is_empty() {
                vec![ReminderInput::MinutesBefore {
                    minutes: store.data().default_reminder_minutes,
                }]
            } else {
                remind_minutes
                    .iter()
                    .map(|m| ReminderInput::MinutesBefore { minutes: *m })
                    .collect()
            };

            let created = store
                .create_event(CreateEventInput {
                    title: title.clone(),
                    description: description.clone().unwrap_or_default(),
                    start_date: eth_date.to_string(),
                    start_time: time.clone(),
                    duration_minutes: *duration,
                    recurrence,
                    reminders,
                    reminders_enabled: !*no_reminders,
                })
                .map_err(|e| e.to_string())?;

            if json {
                return serde_json::to_string_pretty(&CliEventSingleJson {
                    schema_version: 1,
                    event: created,
                })
                .map_err(|e| e.to_string());
            }
            let _ = cfg;
            Ok(format!(
                "Created event {} ({} — {})",
                created.id, created.title, created.start_date
            ))
        }
        EventsCommand::Delete { id, store_path } => {
            let mut store = open_store(store_path.as_deref())?;
            let deleted = store.delete_event(id).map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&CliDeleteJson {
                    schema_version: 1,
                    deleted,
                    event_id: id.clone(),
                })
                .map_err(|e| e.to_string());
            }
            if deleted {
                Ok(format!("Deleted event `{id}`."))
            } else {
                Err(format!("event `{id}` not found"))
            }
        }
        EventsCommand::Settings {
            reminders_enabled,
            default_remind_minutes,
            store_path,
        } => {
            let mut store = open_store(store_path.as_deref())?;
            store
                .set_global_reminder_settings(*reminders_enabled, *default_remind_minutes)
                .map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&serde_json::json!({
                    "schema_version": 1,
                    "reminders_enabled": store.data().reminders_enabled,
                    "default_reminder_minutes": store.data().default_reminder_minutes
                }))
                .map_err(|e| e.to_string());
            }
            Ok(format!(
                "Reminder settings: enabled={}, default={}m",
                store.data().reminders_enabled,
                store.data().default_reminder_minutes
            ))
        }
    }
}

pub fn execute_reminders(
    cmd: &RemindersCommand,
    json: bool,
    cfg: &AppConfig,
) -> Result<String, String> {
    let tz = match cfg.timezone {
        TimeZoneMode::System => TimeZoneSpec::System,
        TimeZoneMode::Iana(z) => TimeZoneSpec::Iana(z),
    };
    let now_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0);

    match cmd {
        RemindersCommand::Upcoming {
            days,
            limit,
            store_path,
        } => {
            let store = open_store(store_path.as_deref())?;
            let reminders = compute_upcoming_reminders(&store, tz, now_epoch, *days, *limit)
                .map_err(|e| e.to_string())?;
            if json {
                return serde_json::to_string_pretty(&CliRemindersJson {
                    schema_version: 1,
                    reminders,
                })
                .map_err(|e| e.to_string());
            }
            if reminders.is_empty() {
                return Ok("No upcoming reminders.".to_string());
            }
            let lines: Vec<String> = reminders
                .into_iter()
                .map(|r| {
                    format!(
                        "{} | {} ({}) -> {}",
                        r.trigger_iso_local, r.title, r.occurrence_ethiopian, r.dedup_key
                    )
                })
                .collect();
            Ok(lines.join("\n"))
        }
        RemindersCommand::Dispatch {
            dry_run,
            grace_secs,
            store_path,
        } => {
            let mut store = open_store(store_path.as_deref())?;
            let due = compute_due_reminders(&store, tz, now_epoch, *grace_secs)
                .map_err(|e| e.to_string())?;

            let mut delivered_keys = Vec::new();
            for item in &due {
                if *dry_run || send_linux_notification(item)? {
                    delivered_keys.push(item.dedup_key.clone());
                }
            }
            if !*dry_run && !delivered_keys.is_empty() {
                store
                    .mark_dispatched(&delivered_keys, now_epoch)
                    .map_err(|e| e.to_string())?;
            }

            if json {
                return serde_json::to_string_pretty(&CliDispatchJson {
                    schema_version: 1,
                    dispatched_count: delivered_keys.len(),
                    dry_run: *dry_run,
                    reminders: due,
                })
                .map_err(|e| e.to_string());
            }
            Ok(format!(
                "Dispatched {} reminder(s){}.",
                delivered_keys.len(),
                if *dry_run { " (dry-run)" } else { "" }
            ))
        }
    }
}

fn send_linux_notification(item: &ScheduledReminder) -> Result<bool, String> {
    let summary = format!("Noble: {}", item.title);
    let body = if item.description.is_empty() {
        format!("{} ({})", item.occurrence_ethiopian, item.occurrence_gregorian)
    } else {
        format!(
            "{} ({})\n{}",
            item.occurrence_ethiopian, item.occurrence_gregorian, item.description
        )
    };

    // Prefer native session D-Bus org.freedesktop.Notifications via gdbus; fall back to notify-send.
    let gdbus_status = ProcessCommand::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.Notifications",
            "--object-path",
            "/org/freedesktop/Notifications",
            "--method",
            "org.freedesktop.Notifications.Notify",
            "Noble",
            "0",
            "x-office-calendar",
            &summary,
            &body,
            "[]",
            "{}",
            "8000",
        ])
        .output();

    if let Ok(out) = gdbus_status
        && out.status.success()
    {
        return Ok(true);
    }

    let notify_status = ProcessCommand::new("notify-send")
        .args(["--app-name=Noble", "--icon=x-office-calendar", &summary, &body])
        .output();
    match notify_status {
        Ok(out) if out.status.success() => Ok(true),
        Ok(out) => Err(format!(
            "notification delivery failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
        Err(e) => Err(format!("desktop notification tool unavailable: {e}")),
    }
}
