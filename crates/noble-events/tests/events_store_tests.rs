use std::fs;

use noble_core::EthiopianDate;
use noble_events::{
    CreateEventInput, EventFilter, EventStore, RecurrenceInput, ReminderInput, TimeZoneSpec,
    UpdateEventInput, compute_due_reminders, compute_upcoming_reminders,
};

fn temp_store_path(name: &str) -> std::path::PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("noble_events_test_{name}_{}.json", std::process::id()));
    let _ = fs::remove_file(&p);
    p
}

#[test]
fn crud_persistence_and_filters_survive_reopen() {
    let path = temp_store_path("crud");
    {
        let mut store = EventStore::open(&path).unwrap();
        let created = store
            .create_event(CreateEventInput {
                title: "Morning Standup".to_string(),
                description: "Engineering sync".to_string(),
                start_date: "2019-04-04".to_string(),
                start_time: Some("09:30".to_string()),
                duration_minutes: Some(30),
                recurrence: Some(RecurrenceInput {
                    frequency: "weekly".to_string(),
                    interval: 1,
                    end_type: "never".to_string(),
                    count: None,
                    until_ethiopian: None,
                    pagume_policy: None,
                }),
                reminders: vec![ReminderInput::MinutesBefore { minutes: 15 }],
                reminders_enabled: true,
            })
            .unwrap();

        let _past = store
            .create_event(CreateEventInput {
                title: "Past Review".to_string(),
                description: String::new(),
                start_date: "2019-01-05".to_string(),
                start_time: None,
                duration_minutes: None,
                recurrence: None,
                reminders: vec![],
                reminders_enabled: false,
            })
            .unwrap();

        store
            .update_event(UpdateEventInput {
                id: created.id.clone(),
                title: Some("Daily Standup".to_string()),
                description: None,
                start_date: None,
                start_time: None,
                duration_minutes: None,
                recurrence: None,
                reminders: None,
                reminders_enabled: None,
            })
            .unwrap();
    }

    let reopened = EventStore::open(&path).unwrap();
    assert_eq!(reopened.data().events.len(), 2);

    let ref_date = EthiopianDate::new(2019, 4, 1).unwrap();
    let upcoming = reopened.list_events(EventFilter::Upcoming, ref_date, None).unwrap();
    assert_eq!(upcoming.len(), 1);
    assert_eq!(upcoming[0].title, "Daily Standup");

    let past = reopened.list_events(EventFilter::Past, ref_date, None).unwrap();
    assert_eq!(past.len(), 1);
    assert_eq!(past[0].title, "Past Review");

    let recurring = reopened.list_events(EventFilter::Recurring, ref_date, Some("standup")).unwrap();
    assert_eq!(recurring.len(), 1);

    let _ = fs::remove_file(&path);
}

#[test]
fn migrates_legacy_unversioned_array_safely() {
    let path = temp_store_path("migrate");
    let legacy = r#"[
      {
        "id": "legacy-1",
        "title": "Legacy Holiday Prep",
        "description": "",
        "start_date": "2019-04-29",
        "start_time": "08:00",
        "duration_minutes": 60,
        "recurrence": null,
        "reminders": [{"kind":"minutes_before","minutes":30}],
        "reminders_enabled": true,
        "created_at_epoch": 1700000000,
        "updated_at_epoch": 1700000000
      }
    ]"#;
    fs::write(&path, legacy).unwrap();

    let store = EventStore::open(&path).unwrap();
    assert_eq!(store.data().schema_version, 1);
    assert_eq!(store.data().events.len(), 1);
    assert!(path.with_extension("json.v0.bak").exists());

    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_extension("json.v0.bak"));
}

#[test]
fn dst_transition_and_deduplication_work_reliably() {
    let path = temp_store_path("dst");
    let mut store = EventStore::open(&path).unwrap();
    // 2019-07-05 EC = 2027-03-14 Gregorian (America/New_York spring forward at 02:00 -> 03:00!)
    store
        .create_event(CreateEventInput {
            title: "DST Gap Event".to_string(),
            description: String::new(),
            start_date: "2019-07-05".to_string(),
            start_time: Some("02:30".to_string()),
            duration_minutes: Some(30),
            recurrence: None,
            reminders: vec![ReminderInput::MinutesBefore { minutes: 10 }],
            reminders_enabled: true,
        })
        .unwrap();

    let tz = TimeZoneSpec::parse("America/New_York").unwrap();
    let start_epoch = chrono::NaiveDate::from_ymd_opt(2027, 3, 14).unwrap().and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp();
    let upcoming = compute_upcoming_reminders(&store, tz, start_epoch, 2, 10).unwrap();
    assert_eq!(upcoming.len(), 1);

    let fire_at = upcoming[0].trigger_epoch;
    let due = compute_due_reminders(&store, tz, fire_at + 5, 120).unwrap();
    assert_eq!(due.len(), 1);

    let keys: Vec<String> = due.iter().map(|d| d.dedup_key.clone()).collect();
    store.mark_dispatched(&keys, fire_at + 5).unwrap();

    // Must not duplicate once dispatched.
    let due_again = compute_due_reminders(&store, tz, fire_at + 10, 120).unwrap();
    assert!(due_again.is_empty());

    let _ = fs::remove_file(&path);
}
