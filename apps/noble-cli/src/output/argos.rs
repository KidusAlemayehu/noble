//! Argos GNOME top-panel output formatter.

use noble_core::{
    DateFormat, FastingPeriod, Holiday, Locale,
    localization::{format_ethiopian_date, format_gregorian_date},
};

use crate::{commands::NowSnapshot, config::AppConfig};

pub fn render(
    snap: &NowSnapshot,
    today_holidays: &[Holiday],
    upcoming: &[Holiday],
    fasting: &[FastingPeriod],
    cfg: &AppConfig,
) -> String {
    let mut out = Vec::new();

    // Top-panel title (compact date + optional Ethiopian time)
    let panel_date = format_ethiopian_date(snap.ethiopian, cfg.locale, cfg.numerals, DateFormat::Medium);
    if cfg.show_time {
        let clock = snap.time.format(cfg.locale, cfg.numerals, false);
        out.push(format!("{panel_date} • {clock}"));
    } else {
        out.push(panel_date);
    }

    out.push("---".to_string());

    // Full Ethiopian date and Gregorian equivalent
    let full_eth = format_ethiopian_date(snap.ethiopian, cfg.locale, cfg.numerals, DateFormat::Long);
    out.push(format!("{full_eth} | iconName=x-office-calendar-symbolic"));
    out.push(format_gregorian_date(snap.gregorian, Locale::En));
    out.push(format!(
        "{}: {} ({})",
        match cfg.locale {
            Locale::Am => "ሰዓት",
            Locale::En => "Ethiopian Time",
        },
        snap.time.format(cfg.locale, cfg.numerals, false),
        snap.timezone_label
    ));

    if !today_holidays.is_empty() || !fasting.is_empty() {
        out.push("---".to_string());
        for h in today_holidays {
            let note = if h.is_estimated() { " *" } else { "" };
            out.push(format!(
                "{}: {}{}",
                match cfg.locale {
                    Locale::Am => "የዛሬ በዓል",
                    Locale::En => "Today",
                },
                h.name(cfg.locale),
                note
            ));
        }
        for f in fasting {
            out.push(format!(
                "{}: {}",
                match cfg.locale {
                    Locale::Am => "ጾም",
                    Locale::En => "Fasting",
                },
                f.name(cfg.locale)
            ));
        }
    }

    if cfg.show_holidays && !upcoming.is_empty() {
        out.push("---".to_string());
        out.push(match cfg.locale {
            Locale::Am => "ቀጣይ በዓላት".to_string(),
            Locale::En => "Upcoming Holidays".to_string(),
        });
        for h in upcoming {
            let eth = format_ethiopian_date(h.date, cfg.locale, cfg.numerals, DateFormat::Medium);
            let greg = h.date.to_gregorian();
            let note = if h.is_estimated() { " [est.]" } else { "" };
            out.push(format!("{} — {eth} ({greg}){note}", h.name(cfg.locale)));
        }
    }

    out.push("---".to_string());
    // Static executable commands only: never interpolate dynamic text into shell commands.
    out.push(format!(
        "{} | bash=noble-ui terminal=false iconName=x-office-calendar-symbolic",
        match cfg.locale {
            Locale::Am => "የኖብል ቀን መቁጠሪያ ክፈት",
            Locale::En => "Open Noble Calendar",
        }
    ));
    out.push(format!(
        "{} | refresh=true iconName=view-refresh-symbolic",
        match cfg.locale {
            Locale::Am => "አድስ",
            Locale::En => "Refresh",
        }
    ));

    out.join("\n")
}
