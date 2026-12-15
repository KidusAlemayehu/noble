use noble_core::{
    EthiopianDate, EventError, EventRecord, EventTime, PagumePolicy, RecurrenceEnd,
    RecurrenceFrequency, RecurrenceRule, ReminderOffset, occurrences_in_range,
};

fn base_event(start: EthiopianDate) -> EventRecord {
    EventRecord {
        id: "evt-1".to_string(),
        title: "Test Event".to_string(),
        description: String::new(),
        start_date: start,
        start_time: Some(EventTime::new(9, 30).unwrap()),
        duration_minutes: Some(60),
        recurrence: None,
        reminders: vec![ReminderOffset::MinutesBefore(15)],
        reminders_enabled: true,
        created_at_epoch: 1_700_000_000,
        updated_at_epoch: 1_700_000_000,
    }
}

#[test]
fn validates_event_fields_and_rules() {
    let start = EthiopianDate::new(2019, 4, 1).unwrap();
    let mut evt = base_event(start);
    assert!(evt.validate().is_ok());

    evt.title = "   ".to_string();
    assert_eq!(evt.validate(), Err(EventError::EmptyTitle));

    assert_eq!(EventTime::new(24, 0), Err(EventError::InvalidTime { hour: 24, minute: 0 }));

    let mut evt2 = base_event(start);
    evt2.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Weekly,
        interval: 0,
        end: RecurrenceEnd::Never,
        pagume_policy: PagumePolicy::ClampToMonthEnd,
    });
    assert_eq!(evt2.validate(), Err(EventError::InvalidRecurrenceInterval));

    evt2.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Daily,
        interval: 1,
        end: RecurrenceEnd::Until(EthiopianDate::new(2019, 3, 30).unwrap()),
        pagume_policy: PagumePolicy::ClampToMonthEnd,
    });
    assert_eq!(evt2.validate(), Err(EventError::InvalidRecurrenceUntil));
}

#[test]
fn weekly_recurrence_jumps_efficiently_over_years() {
    let start = EthiopianDate::new(2010, 1, 1).unwrap();
    let mut evt = base_event(start);
    evt.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Weekly,
        interval: 2,
        end: RecurrenceEnd::Never,
        pagume_policy: PagumePolicy::ClampToMonthEnd,
    });

    let from = EthiopianDate::new(2019, 4, 1).unwrap();
    let to = EthiopianDate::new(2019, 4, 30).unwrap();
    let occ = occurrences_in_range(&evt, from, to);
    assert!(!occ.is_empty());
    for item in &occ {
        let diff = item.occurrence_date.days_since(start);
        assert_eq!(diff % 14, 0);
        assert!(item.occurrence_date >= from && item.occurrence_date <= to);
    }
}

#[test]
fn yearly_pagume_6_handles_leap_and_non_leap_policies() {
    // 2019 EC is a leap year (2019 % 4 == 3), so Pagume has 6 days.
    let start = EthiopianDate::new(2019, 13, 6).unwrap();
    let mut evt = base_event(start);

    // ClampToMonthEnd policy: 2019-13-06, 2020-13-05, 2021-13-05, 2022-13-05, 2023-13-06
    evt.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Yearly,
        interval: 1,
        end: RecurrenceEnd::Count(5),
        pagume_policy: PagumePolicy::ClampToMonthEnd,
    });
    let all = occurrences_in_range(
        &evt,
        EthiopianDate::new(2019, 1, 1).unwrap(),
        EthiopianDate::new(2025, 13, 5).unwrap(),
    );
    assert_eq!(all.len(), 5);
    assert_eq!(all[0].occurrence_date, EthiopianDate::new(2019, 13, 6).unwrap());
    assert_eq!(all[1].occurrence_date, EthiopianDate::new(2020, 13, 5).unwrap());
    assert_eq!(all[4].occurrence_date, EthiopianDate::new(2023, 13, 6).unwrap());

    // Skip policy: only leap years 2019 and 2023 match Pagume 6
    evt.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Yearly,
        interval: 1,
        end: RecurrenceEnd::Count(2),
        pagume_policy: PagumePolicy::Skip,
    });
    let leap_only = occurrences_in_range(
        &evt,
        EthiopianDate::new(2019, 1, 1).unwrap(),
        EthiopianDate::new(2025, 13, 5).unwrap(),
    );
    assert_eq!(leap_only.len(), 2);
    assert_eq!(leap_only[0].occurrence_date, EthiopianDate::new(2019, 13, 6).unwrap());
    assert_eq!(leap_only[1].occurrence_date, EthiopianDate::new(2023, 13, 6).unwrap());
}

#[test]
fn monthly_day_30_respects_pagume_policy_and_count_jump() {
    let start = EthiopianDate::new(2019, 11, 30).unwrap();
    let mut evt = base_event(start);
    evt.recurrence = Some(RecurrenceRule {
        frequency: RecurrenceFrequency::Monthly,
        interval: 1,
        end: RecurrenceEnd::Count(4),
        pagume_policy: PagumePolicy::Skip,
    });

    // Months: 11 (30), 12 (30), 13 (skipped), next 2020-01 (30), 2020-02 (30) -> 4 total
    let occ = occurrences_in_range(
        &evt,
        EthiopianDate::new(2019, 11, 1).unwrap(),
        EthiopianDate::new(2020, 5, 30).unwrap(),
    );
    assert_eq!(occ.len(), 4);
    assert_eq!(occ[2].occurrence_date, EthiopianDate::new(2020, 1, 30).unwrap());
    assert_eq!(occ[3].occurrence_date, EthiopianDate::new(2020, 2, 30).unwrap());
}
