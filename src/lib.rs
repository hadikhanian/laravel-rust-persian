//! Persian locale support for Laravel for Rust.
//!
//! Add Jalali dates to `laravel::time` rather than beside it: import
//! [`JalaliDates`] and the framework's own date types gain the methods.
//!
//! ```
//! use laravel::time::civil;
//! use laravel_rust_persian::JalaliDates;
//!
//! let date = civil::Date::new(2024, 3, 20).unwrap();
//! let jalali = date.jalali();
//! assert_eq!((jalali.year(), jalali.month(), jalali.day()), (1403, 1, 1));
//! assert_eq!(date.format_jalali("%Y/%m/%d"), "1403/01/01");
//! ```
//!
//! The rest of the crate builds on that one conversion:
//!
//! - [`parse_jalali`] and [`parse_jalali_datetime`] read Jalali text, with
//!   either digit set and month names.
//! - [`JalaliCalendar`] adds Jalali months and years and finds week, month and
//!   year boundaries.
//! - [`humanize_fa`] phrases the distance to now in Persian.
//! - [`to_persian_digits`], [`to_latin_digits`] and [`normalize_input`] handle
//!   keyboard input.
//! - [`Money`] formats Toman and Rial with grouped thousands and fixed decimals.
//! - [`locale`] follows the application's language, so a Persian application
//!   gets Jalali dates and Persian digits without configuring either.
//! - [`translations`] gives the Persian wording of the framework's own
//!   validation, authentication and mail messages.
//!
//! Storage stays UTC and timezone handling stays with Jiff; this crate only
//! converts the civil date to the Jalali calendar and formats it.
//!
//! The calendar comes from [`jalali_calendar`] (Apache-2.0). Its `timezone`
//! feature is not enabled on purpose.

use jalali_calendar::JalaliDate;
use laravel::time::{Dates, Timestamp, ZonedDateTime, civil};

mod arithmetic;
mod calendar;
mod digits;
mod format;
mod humanize;
pub mod locale;
mod money;
mod parse;
mod translations;

pub use arithmetic::JalaliCalendar;
pub use calendar::{from_civil, to_civil};
pub use digits::{normalize_input, to_latin_digits, to_persian_digits};
pub use format::FormatError;
pub use humanize::{HumanizeFa, humanize_fa};
pub use money::{Currency, Money, number_format};
pub use parse::{ParseError, parse_jalali, parse_jalali_datetime};
pub use translations::translations;

/// Jalali additions to the framework's date types.
///
/// Mirrors [`laravel::time::Dates`]: implemented for [`ZonedDateTime`],
/// [`Timestamp`] and [`civil::Date`]. A `ZonedDateTime` converts in its own
/// timezone, a `Timestamp` converts in UTC, which is how the framework counts
/// calendar units for a timestamp.
pub trait JalaliDates {
    /// The value's civil date in the Jalali calendar.
    fn jalali(&self) -> JalaliDate;

    /// Formats the value with Jalali fields, using the framework's directive
    /// syntax (`%Y %m %d %H %M %S %A %a %B %b %j`, and so on). Month and
    /// weekday names come out in Persian.
    ///
    /// # Panics
    ///
    /// Panics when the directive is unknown, or when a time of day is asked
    /// from a date. Use [`try_format_jalali`](Self::try_format_jalali) for
    /// format strings that come from user input.
    #[must_use]
    fn format_jalali(&self, format: &str) -> String;

    /// Like [`format_jalali`](Self::format_jalali), but returns an error
    /// instead of panicking.
    fn try_format_jalali(&self, format: &str) -> Result<String, FormatError>;

    /// Formats the value the way the application speaks: Jalali fields and
    /// Persian digits when the application language is Persian
    /// ([`locale::is_persian`]), the framework's Gregorian fields and ASCII
    /// digits otherwise. The directive syntax is the framework's.
    ///
    /// ```no_run
    /// use laravel::time::{Dates, civil};
    /// use laravel_rust_persian::JalaliDates;
    ///
    /// # laravel::testing::__run(async {
    /// # let app = laravel::Application::configure().replace_env(laravel::config::Env::default()).create();
    /// # app.scope(async || {
    /// let date = civil::Date::new(2024, 3, 20).unwrap();
    /// // "%Y/%m/%d" is ۱۴۰۳/۰۱/۰۱ in a Persian application, 2024/03/20 elsewhere.
    /// let shown = date.format_localized("%Y/%m/%d");
    /// # let _ = shown;
    /// # }).await;
    /// # });
    /// ```
    ///
    /// # Panics
    ///
    /// Panics on an unknown directive, as [`format_jalali`](Self::format_jalali)
    /// and [`Dates::format`] do.
    #[must_use]
    fn format_localized(&self, format: &str) -> String;
}

impl JalaliDates for civil::Date {
    fn jalali(&self) -> JalaliDate {
        calendar::from_civil(*self)
    }

    #[track_caller]
    fn format_jalali(&self, format: &str) -> String {
        format::date_or_panic(self.jalali(), format)
    }

    fn try_format_jalali(&self, format: &str) -> Result<String, FormatError> {
        format::try_format_date(self.jalali(), format)
    }

    #[track_caller]
    fn format_localized(&self, format: &str) -> String {
        if locale::is_persian() {
            to_persian_digits(&format::date_or_panic(self.jalali(), format))
        } else {
            Dates::format(self, format)
        }
    }
}

impl JalaliDates for ZonedDateTime {
    fn jalali(&self) -> JalaliDate {
        calendar::from_civil(self.date())
    }

    #[track_caller]
    fn format_jalali(&self, format: &str) -> String {
        format::datetime_or_panic(self.jalali(), self.time(), format)
    }

    fn try_format_jalali(&self, format: &str) -> Result<String, FormatError> {
        format::try_format_datetime(self.jalali(), self.time(), format)
    }

    #[track_caller]
    fn format_localized(&self, format: &str) -> String {
        if locale::is_persian() {
            to_persian_digits(&format::datetime_or_panic(
                self.jalali(),
                self.time(),
                format,
            ))
        } else {
            Dates::format(self, format)
        }
    }
}

impl JalaliDates for Timestamp {
    fn jalali(&self) -> JalaliDate {
        calendar::from_civil(self.utc_date())
    }

    #[track_caller]
    fn format_jalali(&self, format: &str) -> String {
        let utc = self.utc();
        format::datetime_or_panic(self.jalali(), utc.time(), format)
    }

    fn try_format_jalali(&self, format: &str) -> Result<String, FormatError> {
        format::try_format_datetime(self.jalali(), self.utc().time(), format)
    }

    #[track_caller]
    fn format_localized(&self, format: &str) -> String {
        if locale::is_persian() {
            to_persian_digits(&format::datetime_or_panic(
                self.jalali(),
                self.utc().time(),
                format,
            ))
        } else {
            Dates::format(self, format)
        }
    }
}

pub(crate) trait TimestampUtc {
    fn utc_date(&self) -> civil::Date;
    fn utc(&self) -> ZonedDateTime;
}

impl TimestampUtc for Timestamp {
    #[track_caller]
    fn utc(&self) -> ZonedDateTime {
        self.in_tz("UTC").expect("UTC is always a valid timezone")
    }

    fn utc_date(&self) -> civil::Date {
        self.utc().date()
    }
}
