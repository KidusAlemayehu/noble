//! Lightweight CLI argument parser.

use std::{ffi::OsString, fmt};

use noble_core::{DateFormat, Locale, NumeralSystem};

use crate::config::{ConfigOverrides, HolidayLimit, TimeZoneMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertDirection {
    GregorianToEthiopian,
    EthiopianToGregorian,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Today,
    Date {
        input: Option<String>,
        ethiopian_input: bool,
    },
    Month {
        year: Option<i32>,
        month: Option<u8>,
    },
    Holidays {
        year: Option<i32>,
        upcoming: bool,
        include_islamic: bool,
        public_only: bool,
    },
    Convert {
        date: String,
        direction: ConvertDirection,
    },
    Argos,
    Version,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliArgs {
    pub command: Command,
    pub overrides: ConfigOverrides,
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError(pub String);

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

pub fn help_text() -> &'static str {
    "\
noble — Ethiopian calendar CLI and GNOME desktop integration

USAGE:
    noble [OPTIONS] [COMMAND]

COMMANDS:
    today                    Show today's Ethiopian date, time, and holidays (default)
    date [YYYY-MM-DD]        Inspect a Gregorian date (or Ethiopian with --ethiopian)
    month [YEAR MONTH]       Show an Ethiopian monthly calendar grid
    holidays [YEAR]          List Ethiopian holidays for YEAR (default: current year)
    convert <YYYY-MM-DD>     Convert between Gregorian and Ethiopian dates
    help                     Show this help message

OPTIONS:
    -l, --locale <am|en>             Display language (overrides NOBLE_LOCALE)
    -n, --numerals <geez|arabic>     Numeral system (overrides NOBLE_NUMERALS)
    -z, --timezone <system|IANA>     Timezone (overrides NOBLE_TIMEZONE)
    -f, --format <short|medium|long> Date format (overrides NOBLE_DATE_FORMAT)
        --time / --no-time           Show or hide Ethiopian clock (overrides NOBLE_SHOW_TIME)
        --holidays / --no-holidays   Show or hide holidays (overrides NOBLE_SHOW_HOLIDAYS)
        --limit <1..100>             Upcoming holiday count (overrides NOBLE_HOLIDAY_LIMIT)
        --json                       Emit machine-readable JSON output
        --argos                      Emit GNOME Argos panel output
    -V, --version                    Print version information
    -h, --help                       Print help information

COMMAND FLAGS:
    date --ethiopian                 Interpret date argument as Ethiopian YYYY-MM-DD
    holidays --upcoming              Show upcoming holidays starting today
    holidays --no-islamic            Omit estimated Islamic holidays
    holidays --public-only           Show only official public holidays
    convert --from <greg|eth>        Source calendar (default: greg)
    convert --to <eth|greg>          Target calendar (default: eth)"
}

pub fn parse_args<I>(args: I) -> Result<CliArgs, CliError>
where
    I: IntoIterator<Item = OsString>,
{
    let mut raw: Vec<String> = Vec::new();
    for (idx, arg) in args.into_iter().enumerate() {
        if idx == 0 {
            continue;
        }
        let s = arg
            .into_string()
            .map_err(|_| CliError("command-line arguments must be valid UTF-8".to_string()))?;
        raw.push(s);
    }

    let mut overrides = ConfigOverrides::default();
    let mut json = false;
    let mut argos = false;
    let mut version = false;
    let mut help = false;
    let mut ethiopian_input = false;
    let mut upcoming = false;
    let mut include_islamic = true;
    let mut public_only = false;
    let mut convert_dir: Option<ConvertDirection> = None;
    let mut positionals: Vec<String> = Vec::new();

    let mut i = 0;
    while i < raw.len() {
        let token = &raw[i];
        if let Some((flag, inline_val)) = split_eq_flag(token) {
            match flag {
                "--locale" => overrides.locale = Some(parse_flag_val(flag, inline_val)?),
                "--numerals" => overrides.numerals = Some(parse_flag_val(flag, inline_val)?),
                "--timezone" => overrides.timezone = Some(parse_flag_val(flag, inline_val)?),
                "--format" => overrides.date_format = Some(parse_flag_val(flag, inline_val)?),
                "--limit" => overrides.holiday_limit = Some(parse_flag_val(flag, inline_val)?),
                "--from" => {
                    convert_dir = Some(parse_from_dir(inline_val)?);
                }
                "--to" => {
                    convert_dir = Some(parse_to_dir(inline_val)?);
                }
                _ => return Err(CliError(format!("unknown option `{flag}`"))),
            }
            i += 1;
            continue;
        }

        match token.as_str() {
            "-h" | "--help" => help = true,
            "-V" | "--version" => version = true,
            "--argos" => argos = true,
            "--json" => json = true,
            "--time" => overrides.show_time = Some(true),
            "--no-time" => overrides.show_time = Some(false),
            "--holidays" => overrides.show_holidays = Some(true),
            "--no-holidays" => overrides.show_holidays = Some(false),
            "--ethiopian" => ethiopian_input = true,
            "--upcoming" => upcoming = true,
            "--no-islamic" => include_islamic = false,
            "--public-only" => public_only = true,
            "-l" | "--locale" => {
                let val = next_val(&raw, &mut i, token)?;
                overrides.locale = Some(parse_flag_val::<Locale>(token, val)?);
            }
            "-n" | "--numerals" => {
                let val = next_val(&raw, &mut i, token)?;
                overrides.numerals = Some(parse_flag_val::<NumeralSystem>(token, val)?);
            }
            "-z" | "--timezone" => {
                let val = next_val(&raw, &mut i, token)?;
                overrides.timezone = Some(parse_flag_val::<TimeZoneMode>(token, val)?);
            }
            "-f" | "--format" => {
                let val = next_val(&raw, &mut i, token)?;
                overrides.date_format = Some(parse_flag_val::<DateFormat>(token, val)?);
            }
            "--limit" => {
                let val = next_val(&raw, &mut i, token)?;
                overrides.holiday_limit = Some(parse_flag_val::<HolidayLimit>(token, val)?);
            }
            "--from" => {
                let val = next_val(&raw, &mut i, token)?;
                convert_dir = Some(parse_from_dir(val)?);
            }
            "--to" => {
                let val = next_val(&raw, &mut i, token)?;
                convert_dir = Some(parse_to_dir(val)?);
            }
            other if other.starts_with('-') => {
                return Err(CliError(format!("unknown option `{other}`")));
            }
            positional => positionals.push(positional.to_string()),
        }
        i += 1;
    }

    if help {
        return Ok(CliArgs {
            command: Command::Help,
            overrides,
            json,
        });
    }
    if version {
        return Ok(CliArgs {
            command: Command::Version,
            overrides,
            json,
        });
    }
    if argos {
        return Ok(CliArgs {
            command: Command::Argos,
            overrides,
            json,
        });
    }

    let command = match positionals.first().map(String::as_str) {
        None => Command::Today,
        Some("help") => Command::Help,
        Some("today") => {
            if positionals.len() > 1 {
                return Err(CliError("`today` does not accept positional arguments".to_string()));
            }
            Command::Today
        }
        Some("date") => {
            if positionals.len() > 2 {
                return Err(CliError("`date` accepts at most one YYYY-MM-DD argument".to_string()));
            }
            Command::Date {
                input: positionals.get(1).cloned(),
                ethiopian_input,
            }
        }
        Some("month") => {
            if positionals.len() != 1 && positionals.len() != 3 {
                return Err(CliError(
                    "`month` accepts either no arguments or `<YEAR> <MONTH>`".to_string(),
                ));
            }
            if positionals.len() == 3 {
                let year = positionals[1]
                    .parse::<i32>()
                    .map_err(|_| CliError(format!("invalid Ethiopian year `{}`", positionals[1])))?;
                let month = positionals[2]
                    .parse::<u8>()
                    .map_err(|_| CliError(format!("invalid Ethiopian month `{}`", positionals[2])))?;
                Command::Month {
                    year: Some(year),
                    month: Some(month),
                }
            } else {
                Command::Month {
                    year: None,
                    month: None,
                }
            }
        }
        Some("holidays") => {
            if positionals.len() > 2 {
                return Err(CliError("`holidays` accepts at most one YEAR argument".to_string()));
            }
            let year = positionals
                .get(1)
                .map(|y| {
                    y.parse::<i32>()
                        .map_err(|_| CliError(format!("invalid Ethiopian year `{y}`")))
                })
                .transpose()?;
            Command::Holidays {
                year,
                upcoming,
                include_islamic,
                public_only,
            }
        }
        Some("convert") => {
            if positionals.len() != 2 {
                return Err(CliError(
                    "`convert` requires exactly one date argument (YYYY-MM-DD)".to_string(),
                ));
            }
            Command::Convert {
                date: positionals[1].clone(),
                direction: convert_dir.unwrap_or(ConvertDirection::GregorianToEthiopian),
            }
        }
        Some(unknown) => {
            return Err(CliError(format!(
                "unknown command `{unknown}` (run `noble --help` for usage)"
            )));
        }
    };

    Ok(CliArgs {
        command,
        overrides,
        json,
    })
}

fn split_eq_flag(token: &str) -> Option<(&str, &str)> {
    if token.starts_with("--") {
        token.split_once('=')
    } else {
        None
    }
}

fn next_val<'a>(raw: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, CliError> {
    *idx += 1;
    raw.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| CliError(format!("option `{flag}` requires a value")))
}

fn parse_flag_val<T>(flag: &str, val: &str) -> Result<T, CliError>
where
    T: std::str::FromStr,
    T::Err: fmt::Display,
{
    val.parse::<T>()
        .map_err(|e| CliError(format!("invalid value for `{flag}`: {e}")))
}

fn parse_from_dir(val: &str) -> Result<ConvertDirection, CliError> {
    match val.trim().to_ascii_lowercase().as_str() {
        "greg" | "gregorian" => Ok(ConvertDirection::GregorianToEthiopian),
        "eth" | "ethiopian" => Ok(ConvertDirection::EthiopianToGregorian),
        other => Err(CliError(format!(
            "invalid `--from` calendar `{other}` (expected `greg` or `eth`)"
        ))),
    }
}

fn parse_to_dir(val: &str) -> Result<ConvertDirection, CliError> {
    match val.trim().to_ascii_lowercase().as_str() {
        "eth" | "ethiopian" => Ok(ConvertDirection::GregorianToEthiopian),
        "greg" | "gregorian" => Ok(ConvertDirection::EthiopianToGregorian),
        other => Err(CliError(format!(
            "invalid `--to` calendar `{other}` (expected `eth` or `greg`)"
        ))),
    }
}
