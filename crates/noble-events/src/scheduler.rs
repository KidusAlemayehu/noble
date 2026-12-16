//! Timezone-aware reminder trigger scheduling with DST gap/ambiguity handling and deduplication.

use std::str::FromStr;

use chrono::{Datelike, Local, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use noble_core::{EthiopianDate, ReminderOffset, occurrences_in_range};
use serde::Serialize;

use crate::store::{EventStore, EventStoreError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeZoneSpec {
    System,
    Iana(Tz),
}

impl TimeZoneSpec {
    pub fn parse(raw: &str) -> Result<Self, EventStoreError> {
        let trimmed = raw.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("system")
            || trimmed.eq_ignore_ascii_case("local")
        {
            return Ok(Self::System);
        }
        let tz = Tz::from_str(trimmed).map_err(|_| {
            EventStoreError::Validation(format!(
                "unknown IANA timezone `{trimmed}` (expected `system` or e.g. `Africa/Addis_Ababa`)"
            ))
        })?;
        Ok(Self::Iana(tz))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScheduledReminder {
    pub dedup_key: String,
    pub event_id: String,
    pub title: String,
    pub description: String,
    pub occurrence_ethiopian: String,
    pub occurrence_gregorian: String,
    pub trigger_epoch: i64,
    pub trigger_iso_local: String,
    pub minutes_before: Option<u32>,
}

/// Resolves today's Ethiopian date in `tz`.
pub fn resolve_today_in_tz(tz: TimeZoneSpec) -> Result<EthiopianDate, EventStoreError> {
    let (y, m, d) = match tz {
        TimeZoneSpec::System => {
            let now = Local::now();
            (now.year(), now.month() as u8, now.day() as u8)
        }
        TimeZoneSpec::Iana(zone) => {
            let now = Utc::now().with_timezone(&zone);
            (now.year(), now.month() as u8, now.day() as u8)
        }
    };
    let greg = noble_core::GregorianDate::new(y, m, d)
        .map_err(|e| EventStoreError::InvalidDate(e.to_string()))?;
    greg.to_ethiopian()
        .map_err(|e| EventStoreError::InvalidDate(e.to_string()))
}

/// Computes up to `limit` upcoming reminder triggers strictly within `[now_epoch, horizon_epoch]`
/// that have not already been dispatched.
pub fn compute_upcoming_reminders(
    store: &EventStore,
    tz: TimeZoneSpec,
    now_epoch: i64,
    horizon_days: i64,
    limit: usize,
) -> Result<Vec<ScheduledReminder>, EventStoreError> {
    let data = store.data();
    if !data.reminders_enabled || limit == 0 {
        return Ok(Vec::new());
    }

    let horizon_epoch = now_epoch.saturating_add(horizon_days.max(1) * 86_400);
    // Expand Ethiopian date window +/- 2 days to cover timezone/reminder offsets safely.
    let from_eth = epoch_to_ethiopian(now_epoch - 2 * 86_400, tz)?;
    let to_eth = epoch_to_ethiopian(horizon_epoch + 32 * 86_400, tz)?;

    let mut triggers = Vec::new();
    for stored in &data.events {
        let domain = stored.to_domain()?;
        if !domain.reminders_enabled || domain.reminders.is_empty() {
            continue;
        }

        let occurrences = occurrences_in_range(&domain, from_eth, to_eth);
        for occ in occurrences {
            let (base_h, base_m) = match domain.start_time {
                Some(t) => (t.hour(), t.minute()),
                None => (9, 0),
            };
            let greg = occ.gregorian_date;
            let event_epoch = resolve_local_epoch(greg.year(), greg.month(), greg.day(), base_h, base_m, tz)?;

            for rem in &domain.reminders {
                let (trigger_epoch, offset_tag, minutes_before) = match rem {
                    ReminderOffset::MinutesBefore(mins) => (
                        event_epoch - i64::from(*mins) * 60,
                        format!("m{mins}"),
                        Some(*mins),
                    ),
                    ReminderOffset::Custom { date, time } => {
                        if occ.occurrence_index > 0 {
                            continue;
                        }
                        let cg = date.to_gregorian();
                        let ep = resolve_local_epoch(
                            cg.year(),
                            cg.month(),
                            cg.day(),
                            time.hour(),
                            time.minute(),
                            tz,
                        )?;
                        (ep, format!("c{}T{}", date, time), None)
                    }
                };

                if trigger_epoch < now_epoch || trigger_epoch > horizon_epoch {
                    continue;
                }

                let dedup_key = format!("{}:{}:{}", domain.id, occ.occurrence_date, offset_tag);
                if store.is_dispatched(&dedup_key) {
                    continue;
                }

                triggers.push(ScheduledReminder {
                    dedup_key,
                    event_id: domain.id.clone(),
                    title: domain.title.clone(),
                    description: domain.description.clone(),
                    occurrence_ethiopian: occ.occurrence_date.to_string(),
                    occurrence_gregorian: occ.gregorian_date.to_string(),
                    trigger_epoch,
                    trigger_iso_local: format_epoch_rfc3339(trigger_epoch, tz),
                    minutes_before,
                });
            }
        }
    }

    triggers.sort_by(|a, b| a.trigger_epoch.cmp(&b.trigger_epoch).then(a.dedup_key.cmp(&b.dedup_key)));
    triggers.truncate(limit);
    Ok(triggers)
}

/// Computes reminders due in `[now_epoch - grace_past_secs, now_epoch]` that have not been dispatched.
pub fn compute_due_reminders(
    store: &EventStore,
    tz: TimeZoneSpec,
    now_epoch: i64,
    grace_past_secs: i64,
) -> Result<Vec<ScheduledReminder>, EventStoreError> {
    let window_start = now_epoch.saturating_sub(grace_past_secs.max(0));
    let upcoming = compute_upcoming_reminders(store, tz, window_start, 2, 200)?;
    Ok(upcoming
        .into_iter()
        .filter(|r| r.trigger_epoch <= now_epoch)
        .collect())
}

fn epoch_to_ethiopian(epoch: i64, tz: TimeZoneSpec) -> Result<EthiopianDate, EventStoreError> {
    let dt_utc = chrono::DateTime::<Utc>::from_timestamp(epoch, 0)
        .ok_or_else(|| EventStoreError::InvalidDate(format!("timestamp `{epoch}` out of range")))?;
    let (y, m, d) = match tz {
        TimeZoneSpec::System => {
            let l = dt_utc.with_timezone(&Local);
            (l.year(), l.month() as u8, l.day() as u8)
        }
        TimeZoneSpec::Iana(zone) => {
            let z = dt_utc.with_timezone(&zone);
            (z.year(), z.month() as u8, z.day() as u8)
        }
    };
    let greg = noble_core::GregorianDate::new(y, m, d)
        .map_err(|e| EventStoreError::InvalidDate(e.to_string()))?;
    greg.to_ethiopian()
        .map_err(|e| EventStoreError::InvalidDate(e.to_string()))
}

/// Resolves wall-clock `(y, m, d, hour, minute)` in `tz`, handling DST gaps and ambiguities cleanly.
fn resolve_local_epoch(
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    tz: TimeZoneSpec,
) -> Result<i64, EventStoreError> {
    let date = NaiveDate::from_ymd_opt(year, u32::from(month), u32::from(day))
        .ok_or_else(|| EventStoreError::InvalidDate(format!("{year:04}-{month:02}-{day:02}")))?;
    let time = NaiveTime::from_hms_opt(u32::from(hour), u32::from(minute), 0)
        .ok_or_else(|| EventStoreError::Validation(format!("invalid time {hour:02}:{minute:02}")))?;
    let naive = NaiveDateTime::new(date, time);

    let epoch = match tz {
        TimeZoneSpec::System => match Local.from_local_datetime(&naive) {
            LocalResult::Single(dt) => dt.timestamp(),
            LocalResult::Ambiguous(earliest, _) => earliest.timestamp(),
            LocalResult::None => resolve_dst_gap(|cand| Local.from_local_datetime(&cand).earliest().map(|d| d.timestamp()), naive)?,
        },
        TimeZoneSpec::Iana(zone) => match zone.from_local_datetime(&naive) {
            LocalResult::Single(dt) => dt.timestamp(),
            LocalResult::Ambiguous(earliest, _) => earliest.timestamp(),
            LocalResult::None => resolve_dst_gap(|cand| zone.from_local_datetime(&cand).earliest().map(|d| d.timestamp()), naive)?,
        },
    };
    Ok(epoch)
}

fn resolve_dst_gap<F>(mut resolver: F, naive: NaiveDateTime) -> Result<i64, EventStoreError>
where
    F: FnMut(NaiveDateTime) -> Option<i64>,
{
    for step_min in 1..=180 {
        let candidate = naive + chrono::Duration::minutes(step_min);
        if let Some(ts) = resolver(candidate) {
            return Ok(ts);
        }
    }
    Err(EventStoreError::Validation(format!(
        "unable to resolve nonexistent local time `{naive}` across DST transition"
    )))
}

fn format_epoch_rfc3339(epoch: i64, tz: TimeZoneSpec) -> String {
    let Some(dt_utc) = chrono::DateTime::<Utc>::from_timestamp(epoch, 0) else {
        return epoch.to_string();
    };
    match tz {
        TimeZoneSpec::System => dt_utc.with_timezone(&Local).to_rfc3339(),
        TimeZoneSpec::Iana(zone) => dt_utc.with_timezone(&zone).to_rfc3339(),
    }
}
