//! Formatting with Jalali fields.
//!
//! The directive set is exactly what `jalali-calendar` renders, so nothing is
//! promised that the formatter cannot produce. Month and weekday names come
//! out in Persian.

use core::fmt;

use jalali_calendar::{JalaliDate, JalaliDateTime};
use laravel::time::civil;

const DATE_DIRECTIVES: &[u8] = b"YymdejaABb%";
const TIME_DIRECTIVES: &[u8] = b"HMSPTpK";

/// Why a format string was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatError {
    directive: u8,
    needs_time: bool,
}

impl FormatError {
    /// The offending directive character.
    #[must_use]
    pub fn directive(&self) -> char {
        char::from(self.directive)
    }

    /// Whether the directive is valid but needs a time of day.
    #[must_use]
    pub fn needs_time(&self) -> bool {
        self.needs_time
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.needs_time {
            write!(
                f,
                "directive %{} needs a time of day, but the value is a date",
                char::from(self.directive)
            )
        } else {
            write!(
                f,
                "unknown Jalali format directive %{}",
                char::from(self.directive)
            )
        }
    }
}

impl core::error::Error for FormatError {}

fn check(format: &str, has_time: bool) -> Result<(), FormatError> {
    let bytes = format.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            i += 1;
            let directive = bytes.get(i).copied().ok_or(FormatError {
                directive: b'%',
                needs_time: false,
            })?;
            if DATE_DIRECTIVES.contains(&directive) {
                // fine
            } else if TIME_DIRECTIVES.contains(&directive) {
                if !has_time {
                    return Err(FormatError {
                        directive,
                        needs_time: true,
                    });
                }
            } else {
                return Err(FormatError {
                    directive,
                    needs_time: false,
                });
            }
        }
        i += 1;
    }
    Ok(())
}

pub(crate) fn try_format_date(date: JalaliDate, format: &str) -> Result<String, FormatError> {
    check(format, false)?;
    Ok(date.format(format))
}

pub(crate) fn try_format_datetime(
    date: JalaliDate,
    time: civil::Time,
    format: &str,
) -> Result<String, FormatError> {
    check(format, true)?;
    let value = JalaliDateTime::new(
        date.year(),
        date.month(),
        date.day(),
        u32::try_from(time.hour()).expect("hour is 0..=23"),
        u32::try_from(time.minute()).expect("minute is 0..=59"),
        u32::try_from(time.second()).expect("second is 0..=59"),
    )
    .expect("a civil time is always a valid Jalali time of day");
    Ok(value.format(format))
}

#[track_caller]
pub(crate) fn date_or_panic(date: JalaliDate, format: &str) -> String {
    try_format_date(date, format).unwrap_or_else(|error| panic!("{error}"))
}

#[track_caller]
pub(crate) fn datetime_or_panic(date: JalaliDate, time: civil::Time, format: &str) -> String {
    try_format_datetime(date, time, format).unwrap_or_else(|error| panic!("{error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nowruz() -> JalaliDate {
        JalaliDate::new(1403, 1, 1).unwrap()
    }

    #[test]
    fn formats_jalali_fields() {
        let out = try_format_date(nowruz(), "%Y/%m/%d").unwrap();
        assert_eq!(out, "1403/01/01");
    }

    #[test]
    fn month_and_weekday_are_persian() {
        let out = try_format_date(nowruz(), "%B %A").unwrap();
        assert!(out.contains("فروردین"), "{out}");
    }

    #[test]
    fn time_directive_on_a_date_is_an_error() {
        let error = try_format_date(nowruz(), "%H").unwrap_err();
        assert_eq!(error.directive(), 'H');
        assert!(error.needs_time());
    }

    #[test]
    fn unknown_directive_is_an_error() {
        let error = try_format_date(nowruz(), "%Q").unwrap_err();
        assert_eq!(error.directive(), 'Q');
        assert!(!error.needs_time());
    }

    #[test]
    fn datetime_formats_time() {
        let time = civil::Time::new(13, 45, 6, 0).unwrap();
        let out = try_format_datetime(nowruz(), time, "%Y-%m-%d %H:%M:%S").unwrap();
        assert_eq!(out, "1403-01-01 13:45:06");
    }
}
