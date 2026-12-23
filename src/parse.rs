//! Parsing Jalali dates and datetimes from text.
//!
//! Input arrives from forms, query strings and pasted text, often typed on a
//! Persian keyboard: Persian and Arabic-Indic digits, and the month written as
//! a name. Everything is normalized before it is parsed.

use core::fmt;

use jalali_calendar::JalaliDate;
use laravel::time::civil;

use crate::{calendar, normalize_input};

const MONTHS: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

/// Why a Jalali date could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    input: String,
}

impl ParseError {
    /// The text that was rejected, as given.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }

    fn new(input: &str) -> Self {
        Self {
            input: input.to_owned(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} is not a Jalali date", self.input)
    }
}

impl std::error::Error for ParseError {}

/// Parses a Jalali date: `1403/01/01`, `1403-1-1`, `1 فروردین 1403`, or
/// `1403 فروردین 01`.
///
/// Persian and Arabic-Indic digits are accepted. The year is the number above
/// 31, or the four-digit one, so `14040301` is not supported but `۱/۱/۱۴۰۳` is.
///
/// This function parses Jalali text and does not guess the calendar: a
/// four-digit year above 31 is a Jalali year, so `2024/03/20` means the Jalali
/// year 2024, which is 2645 in the Gregorian calendar. Convert a Gregorian
/// date with [`civil::Date`](laravel::time::civil::Date) instead of parsing
/// it here.
///
/// ```
/// use laravel_rust_persian::parse_jalali;
///
/// let date = parse_jalali("۱۴۰۳/۰۱/۰۱").unwrap();
/// assert_eq!((date.year(), date.month(), date.day()), (2024, 3, 20));
/// assert!(parse_jalali("1403/13/01").is_err());
/// ```
pub fn parse_jalali(input: &str) -> Result<civil::Date, ParseError> {
    let (year, month, day) = fields(input)?;
    let date = JalaliDate::new(year, month, day).map_err(|_| ParseError::new(input))?;
    Ok(calendar::to_civil(date))
}

/// Parses a Jalali date and time: `1403/01/01 14:30`,
/// `1403-01-01T14:30:00`, or `1 فروردین 1403 14:30`. A missing time is
/// midnight.
///
/// ```
/// use laravel_rust_persian::parse_jalali_datetime;
///
/// let moment = parse_jalali_datetime("1403/01/01 14:30").unwrap();
/// assert_eq!(moment.hour(), 14);
/// assert_eq!(moment.minute(), 30);
/// ```
pub fn parse_jalali_datetime(input: &str) -> Result<civil::DateTime, ParseError> {
    let text = input.replace('T', " ");
    let mut date_tokens = Vec::new();
    let mut time_token = None;

    for token in text.split_whitespace() {
        if token.contains(':') {
            if time_token.is_some() {
                return Err(ParseError::new(input));
            }
            time_token = Some(token);
        } else {
            date_tokens.push(token);
        }
    }

    let date = parse_jalali(&date_tokens.join(" ")).map_err(|_| ParseError::new(input))?;
    let time = match time_token {
        Some(token) => parse_time(token, input)?,
        None => civil::Time::midnight(),
    };

    Ok(date.at(
        time.hour(),
        time.minute(),
        time.second(),
        time.subsec_nanosecond(),
    ))
}

fn parse_time(token: &str, input: &str) -> Result<civil::Time, ParseError> {
    let parts: Vec<&str> = token.split(':').collect();
    let number = |text: &str| -> Result<i8, ParseError> {
        text.trim().parse().map_err(|_| ParseError::new(input))
    };
    let (hour, minute, second) = match parts[..] {
        [hour, minute] => (number(hour)?, number(minute)?, 0),
        [hour, minute, second] => (number(hour)?, number(minute)?, number(second)?),
        _ => return Err(ParseError::new(input)),
    };

    civil::Time::new(hour, minute, second, 0).map_err(|_| ParseError::new(input))
}

fn fields(input: &str) -> Result<(i32, u32, u32), ParseError> {
    let normalized = normalize_input(input);
    let tokens: Vec<&str> = normalized
        .split(['/', '-', '.', ',', '،', ' '])
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.len() != 3 {
        return Err(ParseError::new(input));
    }

    let mut numbers = Vec::with_capacity(2);
    let mut month = None;
    for token in tokens {
        match MONTHS.iter().position(|name| *name == token) {
            Some(index) => {
                if month
                    .replace(u32::try_from(index + 1).expect("month index is 1..=12"))
                    .is_some()
                {
                    return Err(ParseError::new(input));
                }
            }
            None => numbers.push(token.parse::<i32>().map_err(|_| ParseError::new(input))?),
        }
    }

    match month {
        Some(month) => match numbers[..] {
            [first, second] => {
                let (year, day) = if first > 31 {
                    (first, second)
                } else {
                    (second, first)
                };
                Ok((year, month, u32_of(day, input)?))
            }
            _ => Err(ParseError::new(input)),
        },
        None => match numbers[..] {
            // `1403/01/01`, and `01/01/1403` when the year comes last.
            [a, b, c] if a > 31 => Ok((a, u32_of(b, input)?, u32_of(c, input)?)),
            [a, b, c] if c > 31 => Ok((c, u32_of(b, input)?, u32_of(a, input)?)),
            _ => Err(ParseError::new(input)),
        },
    }
}

fn u32_of(value: i32, input: &str) -> Result<u32, ParseError> {
    u32::try_from(value).map_err(|_| ParseError::new(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_common_shapes() {
        for text in [
            "1403/01/01",
            "1403-01-01",
            "1403-1-1",
            "۱۴۰۳/۰۱/۰۱",
            "١٤٠٣/٠١/٠١",
            "1 فروردین 1403",
            "1403 فروردین 01",
            " 1403 / 01 / 01 ",
            "1403،01،01",
        ] {
            let date = parse_jalali(text).unwrap_or_else(|_| panic!("{text}"));
            assert_eq!(
                (date.year(), date.month(), date.day()),
                (2024, 3, 20),
                "{text}"
            );
        }
    }

    #[test]
    fn accepts_the_day_first_when_the_year_is_four_digits() {
        let date = parse_jalali("01/01/1403").unwrap();
        assert_eq!((date.year(), date.month(), date.day()), (2024, 3, 20));
    }

    #[test]
    fn rejects_impossible_dates() {
        for text in [
            "1403/13/01",
            "1403/00/10",
            "1403/01/32",
            "1403/07/31",
            "1403/01",
            "1403//01",
            "not a date",
            "",
        ] {
            assert!(parse_jalali(text).is_err(), "{text}");
        }
    }

    #[test]
    fn esfand_thirty_exists_only_in_leap_years() {
        assert!(parse_jalali("1403/12/30").is_ok());
        assert!(parse_jalali("1404/12/30").is_err());
        assert!(parse_jalali("1404/12/29").is_ok());
    }

    #[test]
    fn parses_a_time_of_day() {
        let moment = parse_jalali_datetime("1403/01/01 14:30").unwrap();
        assert_eq!(
            (moment.hour(), moment.minute(), moment.second()),
            (14, 30, 0)
        );

        let moment = parse_jalali_datetime("1403-01-01T23:59:59").unwrap();
        assert_eq!(
            (moment.hour(), moment.minute(), moment.second()),
            (23, 59, 59)
        );

        let moment = parse_jalali_datetime("1 فروردین 1403 08:05").unwrap();
        assert_eq!((moment.hour(), moment.minute()), (8, 5));
    }

    #[test]
    fn a_missing_time_is_midnight() {
        let moment = parse_jalali_datetime("1403/01/01").unwrap();
        assert_eq!(moment.time(), civil::Time::midnight());
    }

    #[test]
    fn rejects_bad_times() {
        for text in [
            "1403/01/01 24:00",
            "1403/01/01 10:60",
            "1403/01/01 10:20:70",
        ] {
            assert!(parse_jalali_datetime(text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_error_keeps_the_text() {
        let error = parse_jalali("1403/13/01").unwrap_err();
        assert_eq!(error.input(), "1403/13/01");
        assert!(error.to_string().contains("1403/13/01"));
    }
}
