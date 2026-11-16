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
    assert_eq!(v["ethiopian"], "2019-03-29");
    assert_eq!(v["ethiopian_formatted"], "ማክሰኞ፣ ኅዳር ፳፱ ቀን ፳፻፲፱ ዓ.ም.");
    assert!(v["time"].is_null());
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
