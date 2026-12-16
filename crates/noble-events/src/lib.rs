//! `noble-events` — Persistent event store, filtering, and timezone-aware reminder scheduling.

#![forbid(unsafe_code)]

pub mod scheduler;
pub mod store;

pub use scheduler::{
    ScheduledReminder, TimeZoneSpec, compute_due_reminders, compute_upcoming_reminders,
    resolve_today_in_tz,
};
pub use store::{
    CreateEventInput, DispatchedReminderRecord, EventFilter, EventStore, EventStoreError,
    EventStoreFile, RecurrenceInput, ReminderInput, STORE_SCHEMA_VERSION, StoredEvent,
    UpdateEventInput, default_store_path,
};
