//! Plain-text terminal output formatting.

use noble_core::{
    DateFormat, EthiopianDate, EthiopianTime, FastingPeriod, GregorianDate, Holiday, Locale,
    localization::{format_ethiopian_date, format_gregorian_date},
};

use crate::{cli::ConvertDirection, commands::NowSnapshot, config::AppConfig};

pub fn render_today(
    snap: &NowSnapshot,
    today_holidays: &[Holiday],
    upcoming: &[Holiday],
    fasting: &[FastingPeriod],
    cfg: &AppConfig,
) -> String {
    let mut lines = Vec::new();
    lines.push(format_ethiopian_date(
        snap.ethiopian,
        cfg.locale,
        cfg.numerals,
        cfg.date_format,
    ));
    lines.push(format!(
        "Gregorian: {}",
        format_gregorian_date(snap.gregorian, Locale::En)
    ));
    if cfg.show_time {
        lines.push(format!(
            "Time: {} ({})",
            snap.time.format(cfg.locale, cfg.numerals, false),
            snap.timezone_label
        ));
    }

    append_observances(&mut lines, today_holidays, fasting, cfg);

    if cfg.show_holidays && !upcoming.is_empty() {
        lines.push(String::new());
        lines.push(match cfg.locale {
            Locale::Am => "ቀጣይ በዓላት:".to_string(),
            Locale::En => "Upcoming holidays:".to_string(),
        });
        for h in upcoming {
            lines.push(format_holiday_line(h, cfg));
        }
    }

    lines.join("\n")
}

pub fn render_date(
    eth: EthiopianDate,
    greg: GregorianDate,
    time: Option<EthiopianTime>,
    day_holidays: &[Holiday],
    fasting: &[FastingPeriod],
    cfg: &AppConfig,
) -> String {
    let mut lines = Vec::new();
    lines.push(format_ethiopian_date(
        eth,
        cfg.locale,
        cfg.numerals,
        cfg.date_format,
    ));
    lines.push(format!(
        "Gregorian: {}",
        format_gregorian_date(greg, Locale::En)
    ));
    if cfg.show_time
        && let Some(t) = time
    {
        lines.push(format!(
            "Time: {}",
            t.format(cfg.locale, cfg.numerals, false)
        ));
    }
    append_observances(&mut lines, day_holidays, fasting, cfg);
    lines.join("\n")
}

pub fn render_holidays(
    year: i32,
    upcoming: bool,
    holidays: &[Holiday],
    cfg: &AppConfig,
) -> String {
    let mut lines = Vec::new();
    if upcoming {
        lines.push(match cfg.locale {
            Locale::Am => "ቀጣይ በዓላት:".to_string(),
            Locale::En => "Upcoming holidays:".to_string(),
        });
    } else {
        lines.push(match cfg.locale {
            Locale::Am => format!("የ{year} ዓ.ም. በዓላት:"),
            Locale::En => format!("Ethiopian Holidays ({year} EC):"),
        });
    }
    if holidays.is_empty() {
        lines.push(match cfg.locale {
            Locale::Am => "  ምንም በዓል አልተገኘም".to_string(),
            Locale::En => "  No holidays matched".to_string(),
        });
    } else {
        for h in holidays {
            lines.push(format_holiday_line(h, cfg));
        }
    }
    lines.join("\n")
}

pub fn render_convert(
    eth: EthiopianDate,
    greg: GregorianDate,
    direction: ConvertDirection,
    cfg: &AppConfig,
) -> String {
    let eth_str = format_ethiopian_date(eth, cfg.locale, cfg.numerals, cfg.date_format);
    let greg_str = format_gregorian_date(greg, Locale::En);
    match direction {
        ConvertDirection::GregorianToEthiopian => {
            format!("{greg} ({greg_str}) -> {eth} ({eth_str})")
        }
        ConvertDirection::EthiopianToGregorian => {
            format!("{eth} ({eth_str}) -> {greg} ({greg_str})")
        }
    }
}

fn append_observances(
    lines: &mut Vec<String>,
    today_holidays: &[Holiday],
    fasting: &[FastingPeriod],
    cfg: &AppConfig,
) {
    if !today_holidays.is_empty() {
        for h in today_holidays {
            let note = if h.is_estimated() {
                " [estimated]"
            } else {
                ""
            };
            lines.push(format!(
                "{}: {}{}",
                match cfg.locale {
                    Locale::Am => "በዓል",
                    Locale::En => "Holiday",
                },
                h.name(cfg.locale),
                note
            ));
        }
    }
    if !fasting.is_empty() {
        let names: Vec<&str> = fasting.iter().map(|f| f.name(cfg.locale)).collect();
        lines.push(format!(
            "{}: {}",
            match cfg.locale {
                Locale::Am => "ጾም",
                Locale::En => "Fasting",
            },
            names.join(", ")
        ));
    }
}

fn format_holiday_line(h: &Holiday, cfg: &AppConfig) -> String {
    let eth = format_ethiopian_date(h.date, cfg.locale, cfg.numerals, DateFormat::Medium);
    let greg = h.date.to_gregorian();
    let tag = if h.is_estimated() {
        " [estimated]"
    } else {
        ""
    };
    format!("  - {} | {eth} ({greg}){tag}", h.name(cfg.locale))
}
