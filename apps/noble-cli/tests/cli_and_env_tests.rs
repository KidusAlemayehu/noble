use std::process::Command;

fn noble() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_noble"));
    cmd.env_clear();
    cmd
}

#[test]
fn missing_env_vars_use_defaults() {
    let out = noble()
        .args(["date", "2026-12-08", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let body = String::from_utf8(out.stdout).unwrap();
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["schema_version"], 1);
    assert_eq!(v["panel_label"], "ኅዳር ፳፱ ፳፻፲፱");
    assert_eq!(v["config"]["locale"], "am");
    assert_eq!(v["ethiopian"], "2019-03-29");
    assert_eq!(v["ethiopian_formatted"], "ማክሰኞ፣ ኅዳር ፳፱ ቀን ፳፻፲፱ ዓ.ም.");
    assert!(v["time"].is_null());
}

#[test]
fn month_command_renders_regular_and_pagume_months_with_week_start() {
    let pagume_leap = noble()
        .env("NOBLE_LOCALE", "en")
        .env("NOBLE_NUMERALS", "arabic")
        .env("NOBLE_WEEK_START", "monday")
        .args(["month", "2019", "13", "--json"])
        .output()
        .unwrap();
    assert!(pagume_leap.status.success());
    let pv: serde_json::Value = serde_json::from_slice(&pagume_leap.stdout).unwrap();
    assert_eq!(pv["schema_version"], 1);
    assert_eq!(pv["month_name"], "Pagume");
    assert_eq!(pv["days_in_month"], 6);
    assert_eq!(pv["is_leap_year"], true);
    assert_eq!(pv["week_start"], "monday");
    assert_eq!(pv["weekdays"][0], "Mon");
    assert_eq!(pv["days"].as_array().unwrap().len(), 6);
    assert_eq!(pv["days"][5]["gregorian"], "2027-09-11");
    assert_eq!(pv["next_year"], 2020);
    assert_eq!(pv["next_month"], 1);

    let pagume_std = noble()
        .args(["month", "2018", "13", "--json"])
        .output()
        .unwrap();
    assert!(pagume_std.status.success());
    let sv: serde_json::Value = serde_json::from_slice(&pagume_std.stdout).unwrap();
    assert_eq!(sv["days_in_month"], 5);
    assert_eq!(sv["is_leap_year"], false);
    assert_eq!(sv["week_start"], "sunday");

    let bad = noble().args(["month", "2019", "14", "--json"]).output().unwrap();
    assert!(!bad.status.success());

    let am_arabic = noble()
        .env("NOBLE_LOCALE", "am")
        .env("NOBLE_NUMERALS", "arabic")
        .args(["month", "2019", "3", "--json"])
        .output()
        .unwrap();
    assert!(am_arabic.status.success());
    let av: serde_json::Value = serde_json::from_slice(&am_arabic.stdout).unwrap();
    assert_eq!(av["month_name"], "ኅዳር");
    assert_eq!(av["year_formatted"], "2019");
    assert_eq!(av["title"], "ኅዳር 2019");
    assert_eq!(av["days"][0]["day_formatted"], "1");
    assert_eq!(av["days"][28]["day_formatted"], "29");
}

#[test]
fn valid_env_vars_apply_across_domain_types() {
    let out = noble()
        .env("NOBLE_LOCALE", "en")
        .env("NOBLE_NUMERALS", "arabic")
        .env("NOBLE_TIMEZONE", "Africa/Addis_Ababa")
        .env("NOBLE_SHOW_TIME", "yes")
        .env("NOBLE_SHOW_HOLIDAYS", "0")
        .env("NOBLE_DATE_FORMAT", "medium")
        .env("NOBLE_WEEK_START", "monday")
        .env("NOBLE_HOLIDAY_LIMIT", "3")
        .env("NOBLE_LOG_LEVEL", "info")
        .args(["today", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let body = String::from_utf8(out.stdout).unwrap();
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["time"]["timezone"], "Africa/Addis_Ababa");
    assert_eq!(v["holidays_today"].as_array().unwrap().len(), 0);
    assert!(v.get("upcoming_holidays").is_none());
}

#[test]
fn invalid_env_vars_are_reported_and_never_fallback_to_defaults() {
    let out = noble()
        .env("NOBLE_LOCALE", "fr")
        .env("NOBLE_SHOW_TIME", "maybe")
        .env("NOBLE_HOLIDAY_LIMIT", "0")
        .env("NOBLE_TIMEZONE", "Invalid/Zone")
        .env("NOBLE_LOG_LEVEL", "verbose")
        .args(["today"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("5 configuration errors:"));
    assert!(stderr.contains("NOBLE_LOCALE"));
    assert!(stderr.contains("NOBLE_SHOW_TIME"));
    assert!(stderr.contains("NOBLE_HOLIDAY_LIMIT"));
    assert!(stderr.contains("NOBLE_TIMEZONE"));
    assert!(stderr.contains("NOBLE_LOG_LEVEL"));

    let out_high = noble()
        .env("NOBLE_HOLIDAY_LIMIT", "101")
        .args(["today"])
        .output()
        .unwrap();
    assert!(!out_high.status.success());
    assert!(String::from_utf8_lossy(&out_high.stderr).contains("NOBLE_HOLIDAY_LIMIT"));
}

#[test]
fn cli_arguments_override_environment_variables() {
    let out = noble()
        .env("NOBLE_LOCALE", "am")
        .env("NOBLE_NUMERALS", "geez")
        .env("NOBLE_DATE_FORMAT", "long")
        .args([
            "date",
            "2026-12-08",
            "--locale",
            "en",
            "--numerals",
            "arabic",
            "--format",
            "short",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["ethiopian_formatted"], "2019-03-29");
    assert_eq!(v["weekday"], "Tuesday");
}

#[test]
fn convert_holidays_argos_and_version_commands() {
    let conv = noble()
        .args(["convert", "2026-12-08", "--to", "eth", "--json"])
        .output()
        .unwrap();
    assert!(conv.status.success());
    let v: serde_json::Value = serde_json::from_slice(&conv.stdout).unwrap();
    assert_eq!(v["ethiopian"], "2019-03-29");
    assert_eq!(v["gregorian"], "2026-12-08");

    let rev = noble()
        .args(["convert", "--from", "eth", "2019-13-06", "--json"])
        .output()
        .unwrap();
    assert!(rev.status.success());
    let rv: serde_json::Value = serde_json::from_slice(&rev.stdout).unwrap();
    assert_eq!(rv["gregorian"], "2027-09-11");

    let invalid = noble()
        .args(["convert", "--from", "eth", "2018-13-06"])
        .output()
        .unwrap();
    assert!(!invalid.status.success());

    let hol = noble()
        .args(["holidays", "2019", "--json"])
        .output()
        .unwrap();
    assert!(hol.status.success());
    let hv: serde_json::Value = serde_json::from_slice(&hol.stdout).unwrap();
    assert_eq!(hv["year"], 2019);
    assert!(hv["holidays"].as_array().unwrap().len() >= 18);

    let argos = noble()
        .env("NOBLE_LOCALE", "en")
        .env("NOBLE_NUMERALS", "arabic")
        .env("NOBLE_SHOW_TIME", "true")
        .args(["--argos"])
        .output()
        .unwrap();
    assert!(argos.status.success());
    let argos_text = String::from_utf8(argos.stdout).unwrap();
    assert!(argos_text.contains("\n---\n"));
    assert!(argos_text.contains("bash=noble-ui terminal=false"));
    assert!(argos_text.contains("refresh=true"));

    let ver = noble().arg("--version").output().unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).starts_with("noble "));
}

#[test]
fn cli_events_and_reminders_dry_run_lifecycle() {
    let mut store = std::env::temp_dir();
    store.push(format!("noble_cli_ev_{}.json", std::process::id()));
    let _ = std::fs::remove_file(&store);
    let store_str = store.to_string_lossy().to_string();

    let add = std::process::Command::new(env!("CARGO_BIN_EXE_noble"))
        .args([
            "--json",
            "events",
            "add",
            "--store",
            &store_str,
            "--title",
            "CLI Reminder Test",
            "--date",
            "2019-04-15",
            "--ethiopian",
            "--time",
            "10:00",
            "--repeat",
            "weekly",
            "--remind",
            "15",
        ])
        .output()
        .unwrap();
    assert!(add.status.success());
    let add_stdout = String::from_utf8_lossy(&add.stdout);
    assert!(add_stdout.contains("CLI Reminder Test"));

    let list = std::process::Command::new(env!("CARGO_BIN_EXE_noble"))
        .args(["--json", "events", "list", "--store", &store_str, "--filter", "recurring"])
        .output()
        .unwrap();
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains("CLI Reminder Test"));

    let dispatch = std::process::Command::new(env!("CARGO_BIN_EXE_noble"))
        .args(["--json", "reminders", "dispatch", "--store", &store_str, "--dry-run"])
        .output()
        .unwrap();
    assert!(dispatch.status.success());
    assert!(String::from_utf8_lossy(&dispatch.stdout).contains("\"dry_run\": true"));

    let _ = std::fs::remove_file(&store);
}
