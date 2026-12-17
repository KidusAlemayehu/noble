use std::{
    ffi::{CStr, CString, c_char},
    ptr,
};

use noble_ffi::{
    execute_with_panic_barrier, noble_execute_json, noble_ffi_schema_version, noble_ffi_version,
    noble_free_string,
};
use serde_json::Value;

fn call_ffi(request_json: &str) -> Value {
    let req = CString::new(request_json).expect("valid CString request");
    // SAFETY: `req.as_ptr()` is valid and NUL-terminated; `raw_ptr` is owned and freed below.
    let (raw_ptr, text) = unsafe {
        let raw_ptr = noble_execute_json(req.as_ptr());
        assert!(!raw_ptr.is_null(), "noble_execute_json must return non-null JSON");
        let text = CStr::from_ptr(raw_ptr)
            .to_str()
            .expect("FFI response must be valid UTF-8")
            .to_owned();
        noble_free_string(raw_ptr);
        (raw_ptr, text)
    };
    let _ = raw_ptr;

    serde_json::from_str(&text).expect("FFI response must be valid JSON")
}

#[test]
fn version_and_schema_accessors() {
    assert_eq!(noble_ffi_schema_version(), 1);
    let ptr = noble_ffi_version();
    assert!(!ptr.is_null());
    // SAFETY: `noble_ffi_version` returns a static NUL-terminated ASCII string.
    let version = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap();
    assert!(version.starts_with("noble-ffi "));
}

#[test]
fn handles_null_and_free_null_safely() {
    // SAFETY: NULL is documented as a safe no-op for `noble_free_string` and returns a JSON error
    // for `noble_execute_json`.
    let text = unsafe {
        noble_free_string(ptr::null_mut());
        let raw_ptr = noble_execute_json(ptr::null());
        assert!(!raw_ptr.is_null());
        let text = CStr::from_ptr(raw_ptr).to_str().unwrap().to_owned();
        noble_free_string(raw_ptr);
        text
    };

    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["ok"], false);
    assert_eq!(parsed["schema_version"], 1);
    assert_eq!(parsed["error"]["code"], "null_pointer");
}

#[test]
fn handles_invalid_utf8_bytes_cleanly() {
    let invalid = [0xff_u8, 0xfe_u8, 0x00_u8];
    // SAFETY: `invalid` is a NUL-terminated byte array.
    let text = unsafe {
        let raw_ptr = noble_execute_json(invalid.as_ptr().cast::<c_char>());
        assert!(!raw_ptr.is_null());
        let text = CStr::from_ptr(raw_ptr).to_str().unwrap().to_owned();
        noble_free_string(raw_ptr);
        text
    };

    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["ok"], false);
    assert_eq!(parsed["error"]["code"], "invalid_utf8");
}

#[test]
fn rejects_malformed_json_and_wrong_schema_version() {
    let malformed = call_ffi("{not-valid");
    assert_eq!(malformed["ok"], false);
    assert_eq!(malformed["error"]["code"], "invalid_request_json");

    let wrong_schema = call_ffi(r#"{"schema_version": 99, "operation": "get_today"}"#);
    assert_eq!(wrong_schema["ok"], false);
    assert_eq!(wrong_schema["error"]["code"], "unsupported_schema_version");

    let unknown_op = call_ffi(r#"{"schema_version": 1, "operation": "nonexistent"}"#);
    assert_eq!(unknown_op["ok"], false);
    assert_eq!(unknown_op["error"]["code"], "unknown_operation");
}

#[test]
fn rejects_invalid_config_options() {
    let bad_locale = call_ffi(r#"{"schema_version":1,"operation":"get_today","locale":"fr"}"#);
    assert_eq!(bad_locale["ok"], false);
    assert_eq!(bad_locale["error"]["code"], "invalid_config");

    let bad_limit = call_ffi(r#"{"schema_version":1,"operation":"get_today","holiday_limit":0}"#);
    assert_eq!(bad_limit["ok"], false);
    assert_eq!(bad_limit["error"]["code"], "invalid_config");

    let bad_tz = call_ffi(
        r#"{"schema_version":1,"operation":"get_today","timezone":"Invalid/Zone_Name"}"#,
    );
    assert_eq!(bad_tz["ok"], false);
    assert_eq!(bad_tz["error"]["code"], "invalid_config");
}

#[test]
fn get_capabilities_reports_supported_options() {
    let res = call_ffi(r#"{"schema_version":1,"operation":"get_capabilities"}"#);
    assert_eq!(res["ok"], true);
    assert_eq!(res["data"]["locales"], serde_json::json!(["am", "en"]));
    assert_eq!(
        res["data"]["numerals"],
        serde_json::json!(["geez", "arabic"])
    );
}

#[test]
fn get_today_with_time_and_iana_timezone() {
    let res = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_today",
            "locale": "en",
            "numerals": "arabic",
            "timezone": "Africa/Addis_Ababa",
            "show_time": true,
            "include_seconds": true,
            "holiday_limit": 3
        }"#,
    );
    assert_eq!(res["ok"], true);
    let data = &res["data"];
    assert_eq!(data["schema_version"], 1);
    assert_eq!(data["config"]["locale"], "en");
    assert_eq!(data["config"]["timezone"], "Africa/Addis_Ababa");
    assert!(!data["month_name"].as_str().unwrap().is_empty());
    assert!(!data["day_formatted"].as_str().unwrap().is_empty());
    assert!(!data["gregorian_short"].as_str().unwrap().is_empty());
    assert!(data["time"]["formatted"].as_str().is_some());
    assert_eq!(data["time"]["timezone"], "Africa/Addis_Ababa");
}

#[test]
fn get_month_pagume_leap_and_weekday_alignment() {
    let regular = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_month",
            "locale": "am",
            "numerals": "geez",
            "year": 2019,
            "month": 3,
            "week_start": "sunday"
        }"#,
    );
    assert_eq!(regular["ok"], true);
    assert_eq!(regular["data"]["days_in_month"], 30);
    assert_eq!(regular["data"]["weekdays"].as_array().unwrap().len(), 7);
    assert_eq!(regular["data"]["days"].as_array().unwrap().len(), 30);
    assert_eq!(regular["data"]["month_name_am"], "ኅዳር");
    assert_eq!(regular["data"]["month_name_en"], "Hidar");

    let leap_pagume = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_month",
            "locale": "en",
            "numerals": "arabic",
            "year": 2019,
            "month": 13,
            "week_start": "monday"
        }"#,
    );
    assert_eq!(leap_pagume["ok"], true);
    assert_eq!(leap_pagume["data"]["days_in_month"], 6);
    assert_eq!(leap_pagume["data"]["is_leap_year"], true);
    assert_eq!(leap_pagume["data"]["weekdays"][0], "Mon");

    let non_leap_pagume = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_month",
            "year": 2018,
            "month": 13
        }"#,
    );
    assert_eq!(non_leap_pagume["ok"], true);
    assert_eq!(non_leap_pagume["data"]["days_in_month"], 5);
    assert_eq!(non_leap_pagume["data"]["is_leap_year"], false);
}

#[test]
fn get_date_and_convert_date_validate_strictly() {
    let conv = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "convert_date",
            "date": "2026-12-10",
            "from": "gregorian",
            "locale": "en",
            "numerals": "arabic"
        }"#,
    );
    assert_eq!(conv["ok"], true);
    assert_eq!(conv["data"]["ethiopian"], "2019-04-01");
    assert_eq!(conv["data"]["gregorian"], "2026-12-10");

    let reverse = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_date",
            "date": "2019-13-06",
            "calendar": "ethiopian",
            "locale": "en",
            "numerals": "arabic"
        }"#,
    );
    assert_eq!(reverse["ok"], true);
    assert_eq!(reverse["data"]["gregorian"], "2027-09-11");

    let invalid_pagume = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "convert_date",
            "date": "2018-13-06",
            "from": "ethiopian"
        }"#,
    );
    assert_eq!(invalid_pagume["ok"], false);
    assert_eq!(invalid_pagume["error"]["code"], "invalid_date");
}

#[test]
fn get_holidays_respects_filters() {
    let all = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_holidays",
            "year": 2019,
            "locale": "en",
            "numerals": "arabic",
            "include_islamic": true
        }"#,
    );
    assert_eq!(all["ok"], true);
    let holidays = all["data"]["holidays"].as_array().unwrap();
    assert!(holidays.iter().any(|h| h["estimated"] == true));
    assert!(holidays.iter().any(|h| h["basis"] == "calculated"));

    let public_only = call_ffi(
        r#"{
            "schema_version": 1,
            "operation": "get_holidays",
            "year": 2019,
            "public_only": true
        }"#,
    );
    assert_eq!(public_only["ok"], true);
    assert!(
        public_only["data"]["holidays"]
            .as_array()
            .unwrap()
            .iter()
            .all(|h| h["public_holiday"] == true)
    );
}

#[test]
fn panic_barrier_returns_structured_error() {
    let text = execute_with_panic_barrier(|| -> String {
        panic!("simulated failure");
    });
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["ok"], false);
    assert_eq!(parsed["schema_version"], 1);
    assert_eq!(parsed["error"]["code"], "internal_panic");
}

#[test]
fn repeated_ffi_allocation_and_free_stress() {
    for _ in 0..250 {
        let res = call_ffi(
            r#"{"schema_version":1,"operation":"get_month","year":2019,"month":4,"locale":"am","numerals":"geez"}"#,
        );
        assert_eq!(res["ok"], true);
    }
}

#[test]
fn event_crud_month_integration_and_upcoming_reminders_over_ffi() {
    let mut path = std::env::temp_dir();
    path.push(format!("noble_ffi_evt_test_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let path_str = path.to_string_lossy().to_string();

    let created = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "create_event",
        "store_path": path_str,
        "title": "Coffee Ceremony",
        "description": "Family gathering",
        "start_date": "2019-04-10",
        "start_time": "14:00",
        "duration_minutes": 90,
        "recurrence": {
            "frequency": "monthly",
            "interval": 1,
            "end_type": "never"
        },
        "reminders": [{"kind": "minutes_before", "minutes": 30}],
        "reminders_enabled": true
    }).to_string());
    assert_eq!(created["ok"], true);
    let event_id = created["data"]["event"]["id"].as_str().unwrap().to_string();

    let listed = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "list_events",
        "store_path": path_str,
        "filter": "recurring"
    }).to_string());
    assert_eq!(listed["ok"], true);
    assert_eq!(listed["data"]["events"].as_array().unwrap().len(), 1);

    let month = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "get_month",
        "store_path": path_str,
        "year": 2019,
        "month": 5
    }).to_string());
    assert_eq!(month["ok"], true);
    let day10 = &month["data"]["days"][9];
    assert_eq!(day10["events"][0]["title"], "Coffee Ceremony");

    let settings = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "set_reminder_settings",
        "store_path": path_str,
        "reminders_enabled": false,
        "default_reminder_minutes": 20
    }).to_string());
    assert_eq!(settings["ok"], true);
    assert_eq!(settings["data"]["reminders_enabled"], false);

    let upcoming = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "get_upcoming_reminders",
        "store_path": path_str,
        "horizon_days": 30
    }).to_string());
    assert_eq!(upcoming["ok"], true);
    assert!(upcoming["data"]["reminders"].as_array().unwrap().is_empty());

    let deleted = call_ffi(&serde_json::json!({
        "schema_version": 1,
        "operation": "delete_event",
        "store_path": path_str,
        "event_id": event_id
    }).to_string());
    assert_eq!(deleted["ok"], true);
    assert_eq!(deleted["data"]["deleted"], true);

    let _ = std::fs::remove_file(&path);
}
