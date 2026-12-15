//! Pure Ethiopian calendar event, recurrence, and reminder domain model.

use std::{error::Error, fmt};

use crate::calendar::{EthiopianDate, GregorianDate};

/// Validated wall-clock time (`00:00..=23:59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventTime {
    hour: u8,
    minute: u8,
}

impl EventTime {
    /// Constructs a validated `EventTime`.
    pub fn new(hour: u8, minute: u8) -> Result<Self, EventError> {
        if hour >= 24 || minute >= 60 {
            return Err(EventError::InvalidTime { hour, minute });
        }
        Ok(Self { hour, minute })
    }

    pub const fn hour(self) -> u8 {
        self.hour
    }

    pub const fn minute(self) -> u8 {
        self.minute
    }
}

impl fmt::Display for EventTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// How monthly/yearly recurrences behave when the target Ethiopian day exceeds Pagume's 5 or 6 days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PagumePolicy {
    /// Clamp to the last valid day of the month (e.g., Pagume 6 -> Pagume 5 in non-leap years).
    #[default]
    ClampToMonthEnd,
    /// Skip occurrences whose anchor day does not exist in that month/year.
    Skip,
}

/// Recurrence cadence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecurrenceFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// Recurrence termination condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecurrenceEnd {
    Never,
    Count(u32),
    Until(EthiopianDate),
}

/// Recurrence rule anchored to an event's Ethiopian start date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecurrenceRule {
    pub frequency: RecurrenceFrequency,
    pub interval: u16,
    pub end: RecurrenceEnd,
    pub pagume_policy: PagumePolicy,
}

impl RecurrenceRule {
    pub fn validate(&self, start_date: EthiopianDate) -> Result<(), EventError> {
        if self.interval == 0 {
            return Err(EventError::InvalidRecurrenceInterval);
        }
        if let RecurrenceEnd::Count(c) = self.end
            && c == 0
        {
            return Err(EventError::InvalidRecurrenceCount);
        }
        if let RecurrenceEnd::Until(until) = self.end
            && until < start_date
        {
            return Err(EventError::InvalidRecurrenceUntil);
        }
        Ok(())
    }
}

/// Reminder trigger specification relative to an occurrence or at a fixed date/time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReminderOffset {
    /// Trigger `minutes` prior to the event's start (0 = at event start; max 30 days = 43200 min).
    MinutesBefore(u32),
    /// Trigger at an explicit Ethiopian date and wall-clock time.
    Custom { date: EthiopianDate, time: EventTime },
}

impl ReminderOffset {
    pub const MAX_MINUTES_BEFORE: u32 = 43_200;

    pub fn validate(&self) -> Result<(), EventError> {
        if let Self::MinutesBefore(mins) = self
            && *mins > Self::MAX_MINUTES_BEFORE
        {
            return Err(EventError::InvalidReminderOffset(*mins));
        }
        Ok(())
    }
}

/// Validation errors for personal events and rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventError {
    EmptyId,
    EmptyTitle,
    InvalidTime { hour: u8, minute: u8 },
    InvalidDuration(u32),
    InvalidRecurrenceInterval,
    InvalidRecurrenceCount,
    InvalidRecurrenceUntil,
    InvalidReminderOffset(u32),
    TooManyReminders,
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => f.write_str("event id must not be empty"),
            Self::EmptyTitle => f.write_str("event title must not be empty"),
            Self::InvalidTime { hour, minute } => {
                write!(f, "invalid event time {hour:02}:{minute:02}")
            }
            Self::InvalidDuration(mins) => {
                write!(f, "invalid duration `{mins}` minutes (must be 1..=10080)")
            }
            Self::InvalidRecurrenceInterval => {
                f.write_str("recurrence interval must be at least 1")
            }
            Self::InvalidRecurrenceCount => f.write_str("recurrence count must be at least 1"),
            Self::InvalidRecurrenceUntil => {
                f.write_str("recurrence end date must not precede start date")
            }
            Self::InvalidReminderOffset(m) => {
                write!(f, "reminder offset `{m}` exceeds 30 days (43200 minutes)")
            }
            Self::TooManyReminders => f.write_str("at most 10 reminders are allowed per event"),
        }
    }
}

impl Error for EventError {}

/// A validated user event anchored in the Ethiopian calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start_date: EthiopianDate,
    pub start_time: Option<EventTime>,
    pub duration_minutes: Option<u32>,
    pub recurrence: Option<RecurrenceRule>,
    pub reminders: Vec<ReminderOffset>,
    pub reminders_enabled: bool,
    pub created_at_epoch: i64,
    pub updated_at_epoch: i64,
}

impl EventRecord {
    pub const MAX_REMINDERS: usize = 10;

    /// Validates all fields and rules on this event record.
    pub fn validate(&self) -> Result<(), EventError> {
        if self.id.trim().is_empty() {
            return Err(EventError::EmptyId);
        }
        if self.title.trim().is_empty() {
            return Err(EventError::EmptyTitle);
        }
        if let Some(dur) = self.duration_minutes
            && !(1..=10_080).contains(&dur)
        {
            return Err(EventError::InvalidDuration(dur));
        }
        if let Some(rule) = self.recurrence {
            rule.validate(self.start_date)?;
        }
        if self.reminders.len() > Self::MAX_REMINDERS {
            return Err(EventError::TooManyReminders);
        }
        for r in &self.reminders {
            r.validate()?;
        }
        Ok(())
    }
}

/// A concrete occurrence of an event on an Ethiopian date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventOccurrence {
    pub event_id: String,
    pub occurrence_date: EthiopianDate,
    pub gregorian_date: GregorianDate,
    pub occurrence_index: u32,
}

/// Expands all occurrences of `event` falling inclusively within `[from, to]`.
///
/// Uses direct arithmetic step-jumping for daily and weekly recurrences so long
/// historical rules never iterate day-by-day from the anchor date.
pub fn occurrences_in_range(
    event: &EventRecord,
    from: EthiopianDate,
    to: EthiopianDate,
) -> Vec<EventOccurrence> {
    if from > to {
        return Vec::new();
    }

    let Some(rule) = event.recurrence else {
        if event.start_date >= from && event.start_date <= to {
            return vec![EventOccurrence {
                event_id: event.id.clone(),
                occurrence_date: event.start_date,
                gregorian_date: event.start_date.to_gregorian(),
                occurrence_index: 0,
            }];
        }
        return Vec::new();
    };

    if rule.interval == 0 {
        return Vec::new();
    }

    let effective_to = match rule.end {
        RecurrenceEnd::Until(until) if until < to => until,
        _ => to,
    };
    if effective_to < event.start_date || effective_to < from {
        return Vec::new();
    }

    match rule.frequency {
        RecurrenceFrequency::Daily | RecurrenceFrequency::Weekly => {
            expand_jdn_recurrence(event, rule, from, effective_to)
        }
        RecurrenceFrequency::Monthly => expand_monthly_recurrence(event, rule, from, effective_to),
        RecurrenceFrequency::Yearly => expand_yearly_recurrence(event, rule, from, effective_to),
    }
}

fn expand_jdn_recurrence(
    event: &EventRecord,
    rule: RecurrenceRule,
    from: EthiopianDate,
    effective_to: EthiopianDate,
) -> Vec<EventOccurrence> {
    let step_days: i64 = match rule.frequency {
        RecurrenceFrequency::Daily => i64::from(rule.interval),
        RecurrenceFrequency::Weekly => i64::from(rule.interval) * 7,
        _ => unreachable!(),
    };

    let start_jdn = event.start_date.to_jdn();
    let from_jdn = from.to_jdn();
    let to_jdn = effective_to.to_jdn();

    let first_index: i64 = if from_jdn <= start_jdn {
        0
    } else {
        (from_jdn - start_jdn + step_days - 1) / step_days
    };

    let max_count = match rule.end {
        RecurrenceEnd::Count(c) => Some(i64::from(c)),
        _ => None,
    };

    let mut out = Vec::new();
    let mut idx = first_index;
    loop {
        if let Some(limit) = max_count
            && idx >= limit
        {
            break;
        }
        let Some(jdn) = idx.checked_mul(step_days).and_then(|d| start_jdn.checked_add(d)) else {
            break;
        };
        if jdn > to_jdn {
            break;
        }
        if let Ok(eth) = EthiopianDate::from_jdn(jdn) {
            out.push(EventOccurrence {
                event_id: event.id.clone(),
                occurrence_date: eth,
                gregorian_date: eth.to_gregorian(),
                occurrence_index: u32::try_from(idx).unwrap_or(u32::MAX),
            });
        }
        idx += 1;
    }
    out
}

fn expand_monthly_recurrence(
    event: &EventRecord,
    rule: RecurrenceRule,
    from: EthiopianDate,
    effective_to: EthiopianDate,
) -> Vec<EventOccurrence> {
    let step = i64::from(rule.interval);
    let anchor_months = i64::from(event.start_date.year()) * 13
        + i64::from(event.start_date.month_number() - 1);
    let from_months = i64::from(from.year()) * 13 + i64::from(from.month_number() - 1);
    let to_months =
        i64::from(effective_to.year()) * 13 + i64::from(effective_to.month_number() - 1);

    let max_count = match rule.end {
        RecurrenceEnd::Count(c) => Some(c),
        _ => None,
    };

    // If bounded by Count with Skip policy, we must track emitted count accurately from index 0.
    let start_k = if (matches!(rule.end, RecurrenceEnd::Count(_)) && rule.pagume_policy == PagumePolicy::Skip)
        || from_months <= anchor_months
    {
        0
    } else {
        (from_months - anchor_months) / step
    };

    let mut out = Vec::new();
    let mut k = start_k;
    let mut emitted: u32 = u32::try_from(start_k).unwrap_or(0);

    loop {
        let total_m = anchor_months + k * step;
        if total_m > to_months {
            break;
        }
        let year = i32::try_from(total_m.div_euclid(13)).unwrap_or(i32::MAX);
        let month = (total_m.rem_euclid(13) + 1) as u8;
        if let Some(date) = resolve_month_day(year, month, event.start_date.day(), rule.pagume_policy) {
            if let Some(limit) = max_count
                && emitted >= limit
            {
                break;
            }
            if date > effective_to {
                break;
            }
            if date >= from {
                out.push(EventOccurrence {
                    event_id: event.id.clone(),
                    occurrence_date: date,
                    gregorian_date: date.to_gregorian(),
                    occurrence_index: emitted,
                });
            }
            emitted = emitted.saturating_add(1);
            if let Some(limit) = max_count
                && emitted >= limit
            {
                break;
            }
        }
        k += 1;
    }
    out
}

fn expand_yearly_recurrence(
    event: &EventRecord,
    rule: RecurrenceRule,
    from: EthiopianDate,
    effective_to: EthiopianDate,
) -> Vec<EventOccurrence> {
    let step = i32::from(rule.interval);
    let anchor_year = event.start_date.year();
    let max_count = match rule.end {
        RecurrenceEnd::Count(c) => Some(c),
        _ => None,
    };

    let start_k: i32 = if (matches!(rule.end, RecurrenceEnd::Count(_)) && rule.pagume_policy == PagumePolicy::Skip)
        || from.year() <= anchor_year
    {
        0
    } else {
        (from.year() - anchor_year) / step
    };

    let mut out = Vec::new();
    let mut k = start_k;
    let mut emitted: u32 = u32::try_from(start_k).unwrap_or(0);

    loop {
        let Some(year) = k.checked_mul(step).and_then(|dy| anchor_year.checked_add(dy)) else {
            break;
        };
        if year > effective_to.year() {
            break;
        }
        if let Some(date) = resolve_month_day(
            year,
            event.start_date.month_number(),
            event.start_date.day(),
            rule.pagume_policy,
        ) {
            if let Some(limit) = max_count
                && emitted >= limit
            {
                break;
            }
            if date > effective_to {
                break;
            }
            if date >= from {
                out.push(EventOccurrence {
                    event_id: event.id.clone(),
                    occurrence_date: date,
                    gregorian_date: date.to_gregorian(),
                    occurrence_index: emitted,
                });
            }
            emitted = emitted.saturating_add(1);
            if let Some(limit) = max_count
                && emitted >= limit
            {
                break;
            }
        }
        k += 1;
    }
    out
}

fn resolve_month_day(
    year: i32,
    month: u8,
    desired_day: u8,
    policy: PagumePolicy,
) -> Option<EthiopianDate> {
    let max_day = EthiopianDate::days_in_month(year, month)?;
    if desired_day <= max_day {
        EthiopianDate::new(year, month, desired_day).ok()
    } else {
        match policy {
            PagumePolicy::ClampToMonthEnd => EthiopianDate::new(year, month, max_day).ok(),
            PagumePolicy::Skip => None,
        }
    }
}
