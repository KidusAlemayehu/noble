//! Versioned JSON event persistence with atomic writes, safe schema migration, and bounded dedup log.

use std::{
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use noble_core::{
    EthiopianDate, EventRecord, EventTime, PagumePolicy, RecurrenceEnd, RecurrenceFrequency,
    RecurrenceRule, ReminderOffset, occurrences_in_range,
};
use serde::{Deserialize, Serialize};

pub const STORE_SCHEMA_VERSION: u32 = 1;
const DISPATCHED_RETENTION_SECS: i64 = 7 * 86_400;

#[derive(Debug)]
pub enum EventStoreError {
    Io(std::io::Error),
    Json(serde_json::Error),
    UnsupportedSchemaVersion(u32),
    InvalidDate(String),
    Validation(String),
    NotFound(String),
}

impl fmt::Display for EventStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "event store I/O error: {e}"),
            Self::Json(e) => write!(f, "event store JSON error: {e}"),
            Self::UnsupportedSchemaVersion(v) => {
                write!(f, "unsupported event store schema version `{v}`")
            }
            Self::InvalidDate(msg) => write!(f, "invalid date: {msg}"),
            Self::Validation(msg) => write!(f, "validation error: {msg}"),
            Self::NotFound(id) => write!(f, "event `{id}` not found"),
        }
    }
}

impl Error for EventStoreError {}

impl From<std::io::Error> for EventStoreError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for EventStoreError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecurrenceInput {
    pub frequency: String,
    pub interval: u16,
    pub end_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_ethiopian: Option<String>,
    #[serde(default)]
    pub pagume_policy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReminderInput {
    MinutesBefore { minutes: u32 },
    Custom { date: String, time: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoredEvent {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub start_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<RecurrenceInput>,
    #[serde(default)]
    pub reminders: Vec<ReminderInput>,
    #[serde(default = "default_true")]
    pub reminders_enabled: bool,
    pub created_at_epoch: i64,
    pub updated_at_epoch: i64,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DispatchedReminderRecord {
    pub dedup_key: String,
    pub fired_at_epoch: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventStoreFile {
    pub schema_version: u32,
    #[serde(default = "default_true")]
    pub reminders_enabled: bool,
    #[serde(default = "default_reminder_minutes")]
    pub default_reminder_minutes: u32,
    #[serde(default)]
    pub events: Vec<StoredEvent>,
    #[serde(default)]
    pub dispatched_reminders: Vec<DispatchedReminderRecord>,
}

fn default_reminder_minutes() -> u32 {
    15
}

impl Default for EventStoreFile {
    fn default() -> Self {
        Self {
            schema_version: STORE_SCHEMA_VERSION,
            reminders_enabled: true,
            default_reminder_minutes: 15,
            events: Vec::new(),
            dispatched_reminders: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateEventInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub start_date: String,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub duration_minutes: Option<u32>,
    #[serde(default)]
    pub recurrence: Option<RecurrenceInput>,
    #[serde(default)]
    pub reminders: Vec<ReminderInput>,
    #[serde(default = "default_true")]
    pub reminders_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateEventInput {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub start_date: Option<String>,
    pub start_time: Option<Option<String>>,
    pub duration_minutes: Option<Option<u32>>,
    pub recurrence: Option<Option<RecurrenceInput>>,
    pub reminders: Option<Vec<ReminderInput>>,
    pub reminders_enabled: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventFilter {
    All,
    Upcoming,
    Past,
    Recurring,
}

impl EventFilter {
    pub fn parse(raw: &str) -> Result<Self, EventStoreError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "" => Ok(Self::All),
            "upcoming" => Ok(Self::Upcoming),
            "past" => Ok(Self::Past),
            "recurring" => Ok(Self::Recurring),
            other => Err(EventStoreError::Validation(format!(
                "unsupported event filter `{other}` (expected all, upcoming, past, or recurring)"
            ))),
        }
    }
}

/// Returns the platform-appropriate persistent event store path.
pub fn default_store_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Noble")
                .join("events.json");
        }
    }
    if let Some(xdg_data) = std::env::var_os("XDG_DATA_HOME") {
        let p = PathBuf::from(xdg_data);
        if p.is_absolute() {
            return p.join("noble").join("events.json");
        }
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".local").join("share").join("noble").join("events.json")
}

/// Persistent event store manager.
#[derive(Debug, Clone)]
pub struct EventStore {
    path: PathBuf,
    data: EventStoreFile,
}

impl EventStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, EventStoreError> {
        let path = path.as_ref().to_path_buf();
        if !path.exists() {
            return Ok(Self {
                path,
                data: EventStoreFile::default(),
            });
        }

        let raw = fs::read_to_string(&path)?;
        if raw.trim().is_empty() {
            return Ok(Self {
                path,
                data: EventStoreFile::default(),
            });
        }

        let (data, migrated) = parse_and_migrate(&raw)?;
        if migrated {
            let backup = path.with_extension("json.v0.bak");
            let _ = fs::write(&backup, &raw);
        }

        let mut store = Self { path, data };
        if migrated {
            store.save()?;
        }
        Ok(store)
    }

    pub fn open_default() -> Result<Self, EventStoreError> {
        Self::open(default_store_path())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn data(&self) -> &EventStoreFile {
        &self.data
    }

    pub fn set_global_reminder_settings(
        &mut self,
        reminders_enabled: Option<bool>,
        default_reminder_minutes: Option<u32>,
    ) -> Result<(), EventStoreError> {
        if let Some(enabled) = reminders_enabled {
            self.data.reminders_enabled = enabled;
        }
        if let Some(mins) = default_reminder_minutes {
            if mins > ReminderOffset::MAX_MINUTES_BEFORE {
                return Err(EventStoreError::Validation(format!(
                    "default reminder minutes `{mins}` exceeds {}",
                    ReminderOffset::MAX_MINUTES_BEFORE
                )));
            }
            self.data.default_reminder_minutes = mins;
        }
        self.save()
    }

    pub fn create_event(&mut self, input: CreateEventInput) -> Result<StoredEvent, EventStoreError> {
        let now = now_epoch_secs();
        let id = generate_event_id(now, self.data.events.len());
        let stored = StoredEvent {
            id,
            title: input.title.trim().to_string(),
            description: input.description.trim().to_string(),
            start_date: input.start_date.trim().to_string(),
            start_time: input.start_time.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
            duration_minutes: input.duration_minutes,
            recurrence: input.recurrence,
            reminders: input.reminders,
            reminders_enabled: input.reminders_enabled,
            created_at_epoch: now,
            updated_at_epoch: now,
        };
        let _ = stored.to_domain()?;
        self.data.events.push(stored.clone());
        self.save()?;
        Ok(stored)
    }

    pub fn update_event(&mut self, input: UpdateEventInput) -> Result<StoredEvent, EventStoreError> {
        let idx = self
            .data
            .events
            .iter()
            .position(|e| e.id == input.id)
            .ok_or_else(|| EventStoreError::NotFound(input.id.clone()))?;

        let mut candidate = self.data.events[idx].clone();
        if let Some(t) = input.title {
            candidate.title = t.trim().to_string();
        }
        if let Some(d) = input.description {
            candidate.description = d.trim().to_string();
        }
        if let Some(sd) = input.start_date {
            candidate.start_date = sd.trim().to_string();
        }
        if let Some(st) = input.start_time {
            candidate.start_time = st.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        }
        if let Some(dur) = input.duration_minutes {
            candidate.duration_minutes = dur;
        }
        if let Some(rec) = input.recurrence {
            candidate.recurrence = rec;
        }
        if let Some(rem) = input.reminders {
            candidate.reminders = rem;
        }
        if let Some(en) = input.reminders_enabled {
            candidate.reminders_enabled = en;
        }
        candidate.updated_at_epoch = now_epoch_secs();

        let _ = candidate.to_domain()?;
        self.data.events[idx] = candidate.clone();
        // Clear pending dedup entries for this edited event so rescheduled reminders fire cleanly.
        let prefix = format!("{}:", candidate.id);
        self.data
            .dispatched_reminders
            .retain(|r| !r.dedup_key.starts_with(&prefix));
        self.save()?;
        Ok(candidate)
    }

    pub fn delete_event(&mut self, id: &str) -> Result<bool, EventStoreError> {
        let before = self.data.events.len();
        self.data.events.retain(|e| e.id != id);
        if self.data.events.len() == before {
            return Ok(false);
        }
        let prefix = format!("{id}:");
        self.data
            .dispatched_reminders
            .retain(|r| !r.dedup_key.starts_with(&prefix));
        self.save()?;
        Ok(true)
    }

    pub fn list_events(
        &self,
        filter: EventFilter,
        reference_date: EthiopianDate,
        search: Option<&str>,
    ) -> Result<Vec<StoredEvent>, EventStoreError> {
        let far_future = EthiopianDate::new(reference_date.year() + 10, 13, 5)
            .unwrap_or(reference_date);
        let query_norm = search.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());

        let mut items = Vec::new();
        for ev in &self.data.events {
            if let Some(q) = &query_norm
                && !ev.title.to_ascii_lowercase().contains(q)
                && !ev.description.to_ascii_lowercase().contains(q)
            {
                continue;
            }
            let domain = ev.to_domain()?;
            let matches = match filter {
                EventFilter::All => true,
                EventFilter::Recurring => domain.recurrence.is_some(),
                EventFilter::Upcoming => {
                    !occurrences_in_range(&domain, reference_date, far_future).is_empty()
                }
                EventFilter::Past => {
                    domain.start_date < reference_date
                        && occurrences_in_range(&domain, reference_date, far_future).is_empty()
                }
            };
            if matches {
                items.push(ev.clone());
            }
        }

        items.sort_by(|a, b| a.start_date.cmp(&b.start_date).then(a.start_time.cmp(&b.start_time)));
        Ok(items)
    }

    pub fn mark_dispatched(&mut self, keys: &[String], now_epoch: i64) -> Result<(), EventStoreError> {
        for key in keys {
            if !self
                .data
                .dispatched_reminders
                .iter()
                .any(|r| r.dedup_key == *key)
            {
                self.data.dispatched_reminders.push(DispatchedReminderRecord {
                    dedup_key: key.clone(),
                    fired_at_epoch: now_epoch,
                });
            }
        }
        self.prune_dispatched(now_epoch);
        self.save()
    }

    pub fn is_dispatched(&self, dedup_key: &str) -> bool {
        self.data
            .dispatched_reminders
            .iter()
            .any(|r| r.dedup_key == dedup_key)
    }

    fn prune_dispatched(&mut self, now_epoch: i64) {
        let cutoff = now_epoch - DISPATCHED_RETENTION_SECS;
        self.data
            .dispatched_reminders
            .retain(|r| r.fired_at_epoch >= cutoff);
    }

    pub fn save(&mut self) -> Result<(), EventStoreError> {
        let now = now_epoch_secs();
        self.prune_dispatched(now);

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp_path = self.path.with_extension(format!("json.tmp.{}", std::process::id()));
        let serialized = serde_json::to_string_pretty(&self.data)?;
        fs::write(&tmp_path, serialized)?;
        fs::rename(&tmp_path, &self.path)?;
        Ok(())
    }
}

impl StoredEvent {
    pub fn to_domain(&self) -> Result<EventRecord, EventStoreError> {
        let start_date = parse_ethiopian_ymd(&self.start_date)?;
        let start_time = match &self.start_time {
            Some(raw) => Some(parse_hhmm(raw)?),
            None => None,
        };
        let recurrence = match &self.recurrence {
            Some(r) => Some(r.to_domain()?),
            None => None,
        };
        let mut reminders = Vec::with_capacity(self.reminders.len());
        for rem in &self.reminders {
            reminders.push(rem.to_domain()?);
        }

        let record = EventRecord {
            id: self.id.clone(),
            title: self.title.clone(),
            description: self.description.clone(),
            start_date,
            start_time,
            duration_minutes: self.duration_minutes,
            recurrence,
            reminders,
            reminders_enabled: self.reminders_enabled,
            created_at_epoch: self.created_at_epoch,
            updated_at_epoch: self.updated_at_epoch,
        };
        record
            .validate()
            .map_err(|e| EventStoreError::Validation(e.to_string()))?;
        Ok(record)
    }
}

impl RecurrenceInput {
    pub fn to_domain(&self) -> Result<RecurrenceRule, EventStoreError> {
        let frequency = match self.frequency.trim().to_ascii_lowercase().as_str() {
            "daily" => RecurrenceFrequency::Daily,
            "weekly" => RecurrenceFrequency::Weekly,
            "monthly" => RecurrenceFrequency::Monthly,
            "yearly" => RecurrenceFrequency::Yearly,
            other => {
                return Err(EventStoreError::Validation(format!(
                    "unsupported recurrence frequency `{other}`"
                )));
            }
        };
        let end = match self.end_type.trim().to_ascii_lowercase().as_str() {
            "never" => RecurrenceEnd::Never,
            "count" => {
                let c = self.count.ok_or_else(|| {
                    EventStoreError::Validation("`count` is required when end_type is `count`".into())
                })?;
                RecurrenceEnd::Count(c)
            }
            "until" => {
                let u = self.until_ethiopian.as_deref().ok_or_else(|| {
                    EventStoreError::Validation(
                        "`until_ethiopian` is required when end_type is `until`".into(),
                    )
                })?;
                RecurrenceEnd::Until(parse_ethiopian_ymd(u)?)
            }
            other => {
                return Err(EventStoreError::Validation(format!(
                    "unsupported recurrence end_type `{other}`"
                )));
            }
        };
        let pagume_policy = match self.pagume_policy.as_deref().unwrap_or("clamp").trim().to_ascii_lowercase().as_str() {
            "clamp" | "clamp_to_month_end" => PagumePolicy::ClampToMonthEnd,
            "skip" => PagumePolicy::Skip,
            other => {
                return Err(EventStoreError::Validation(format!(
                    "unsupported pagume_policy `{other}`"
                )));
            }
        };

        Ok(RecurrenceRule {
            frequency,
            interval: self.interval,
            end,
            pagume_policy,
        })
    }
}

impl ReminderInput {
    pub fn to_domain(&self) -> Result<ReminderOffset, EventStoreError> {
        match self {
            Self::MinutesBefore { minutes } => Ok(ReminderOffset::MinutesBefore(*minutes)),
            Self::Custom { date, time } => Ok(ReminderOffset::Custom {
                date: parse_ethiopian_ymd(date)?,
                time: parse_hhmm(time)?,
            }),
        }
    }
}

pub fn parse_ethiopian_ymd(raw: &str) -> Result<EthiopianDate, EventStoreError> {
    let parts: Vec<&str> = raw.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(EventStoreError::InvalidDate(format!(
            "expected Ethiopian YYYY-MM-DD, got `{raw}`"
        )));
    }
    let y: i32 = parts[0]
        .parse()
        .map_err(|_| EventStoreError::InvalidDate(format!("invalid year in `{raw}`")))?;
    let m: u8 = parts[1]
        .parse()
        .map_err(|_| EventStoreError::InvalidDate(format!("invalid month in `{raw}`")))?;
    let d: u8 = parts[2]
        .parse()
        .map_err(|_| EventStoreError::InvalidDate(format!("invalid day in `{raw}`")))?;
    EthiopianDate::new(y, m, d).map_err(|e| EventStoreError::InvalidDate(e.to_string()))
}

pub fn parse_hhmm(raw: &str) -> Result<EventTime, EventStoreError> {
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if parts.len() != 2 {
        return Err(EventStoreError::Validation(format!(
            "expected HH:MM, got `{raw}`"
        )));
    }
    let h: u8 = parts[0]
        .parse()
        .map_err(|_| EventStoreError::Validation(format!("invalid hour in `{raw}`")))?;
    let m: u8 = parts[1]
        .parse()
        .map_err(|_| EventStoreError::Validation(format!("invalid minute in `{raw}`")))?;
    EventTime::new(h, m).map_err(|e| EventStoreError::Validation(e.to_string()))
}

fn parse_and_migrate(raw: &str) -> Result<(EventStoreFile, bool), EventStoreError> {
    let val: serde_json::Value = serde_json::from_str(raw)?;
    if let Some(arr) = val.as_array() {
        // Legacy unversioned array of StoredEvent -> migrate to schema_version 1.
        let events: Vec<StoredEvent> = serde_json::from_value(serde_json::Value::Array(arr.clone()))?;
        return Ok((
            EventStoreFile {
                schema_version: STORE_SCHEMA_VERSION,
                events,
                ..EventStoreFile::default()
            },
            true,
        ));
    }
    let file: EventStoreFile = serde_json::from_value(val)?;
    if file.schema_version != STORE_SCHEMA_VERSION {
        return Err(EventStoreError::UnsupportedSchemaVersion(file.schema_version));
    }
    Ok((file, false))
}

fn now_epoch_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0)
}

fn generate_event_id(now_secs: i64, existing_len: usize) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!("evt-{now_secs}-{nanos}-{existing_len}")
}
