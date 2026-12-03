//! Plain-text terminal output formatting.

use noble_core::{
    DateFormat, EthiopianDate, EthiopianMonth, EthiopianTime, FastingPeriod, GregorianDate,
    Holiday, Locale, WeekStart, Weekday,
    localization::{format_ethiopian_date, format_gregorian_date, month_name, weekday_short_name},
    numerals::format_number,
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

pub fn render_month(
    year: i32,
    month: u8,
    today: EthiopianDate,
    cfg: &AppConfig,
) -> Result<String, String> {
    let month_enum = EthiopianMonth::from_number(month)
        .ok_or_else(|| format!("invalid Ethiopian month `{month}` (expected 1..=13)"))?;
    let first_day = EthiopianDate::new(year, month, 1).map_err(|e| e.to_string())?;
    let days_in_month = EthiopianDate::days_in_month(year, month)
        .ok_or_else(|| format!("invalid Ethiopian year `{year}`"))?;

    let title_year = format_number(year as u64, cfg.numerals).expect("year >= 1");
    let mut lines = vec![format!("{} {title_year}", month_name(month_enum, cfg.locale))];

    let ordered_weekdays: [Weekday; 7] = match cfg.week_start {
        WeekStart::Sunday => [
            Weekday::Sunday,
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
        ],
        WeekStart::Monday => [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
            Weekday::Saturday,
            Weekday::Sunday,
        ],
    };
    let header: Vec<String> = ordered_weekdays
        .iter()
        .map(|w| format!("{:>4}", weekday_short_name(*w, cfg.locale)))
        .collect();
    lines.push(header.join(" "));

    let lead = match cfg.week_start {
        WeekStart::Sunday => first_day.weekday().sunday_index(),
        WeekStart::Monday => first_day.weekday().monday_index(),
    };
    let mut row: Vec<String> = vec!["    ".to_string(); usize::from(lead)];
    for d in 1..=days_in_month {
        let date = EthiopianDate::new(year, month, d).expect("valid");
        let label = format_number(u64::from(d), cfg.numerals).expect("day >= 1");
        let cell = if date == today {
            format!("[{label}]")
        } else {
            format!("{label:>4}")
        };
        row.push(cell);
        if row.len() == 7 {
            lines.push(row.join(" "));
            row.clear();
        }
    }
    if !row.is_empty() {
        lines.push(row.join(" "));
    }

    Ok(lines.join("\n"))
}
