//! Arithmetic and boundaries in the Jalali calendar.
//!
//! Gregorian arithmetic cannot stand in for these: a month is 29 to 31 days
//! depending on where it falls in the Jalali year, and a Jalali year starts on
//! the day of the March equinox, so adding a month to 31 Shahrivar is not the
//! same as adding 30 days.

use jalali_calendar::JalaliDate;
use laravel::time::{Timestamp, ZonedDateTime, civil};

use crate::{TimestampUtc, calendar};

/// Jalali months, years, weeks and boundaries, as methods on the framework's
/// date and time types.
///
/// A month is added the way a calendar adds one: 31 Shahrivar plus a month is
/// 30 Mehr, and 30 Esfand plus a year is 29 Esfand when the target year is not
/// leap. The day never rolls into the next month.
///
/// On [`ZonedDateTime`] the time of day and the time zone are kept for month
/// and year arithmetic; a boundary is midnight at the start and the last
/// nanosecond of the day at the end. On [`Timestamp`] everything happens in
/// UTC, as the framework's calendar units do.
///
/// # Panics
///
/// Moving a value past what [`laravel::time::civil::Date`] can hold panics, as
/// it does for the framework's own date arithmetic. Add a hundred years to
/// today, not ten thousand.
pub trait JalaliCalendar {
    /// The value this many Jalali months later, or earlier when negative.
    #[must_use]
    fn add_jalali_months(&self, months: i32) -> Self;

    /// The value this many Jalali years later, or earlier when negative.
    #[must_use]
    fn add_jalali_years(&self, years: i32) -> Self;

    /// The first day of the Jalali month, at the start of the day.
    #[must_use]
    fn start_of_jalali_month(&self) -> Self;

    /// The last day of the Jalali month, at the end of the day.
    #[must_use]
    fn end_of_jalali_month(&self) -> Self;

    /// The Saturday that starts the Jalali week.
    #[must_use]
    fn start_of_jalali_week(&self) -> Self;

    /// The Friday that ends the Jalali week.
    #[must_use]
    fn end_of_jalali_week(&self) -> Self;

    /// The first day of the Jalali year, at the start of the day.
    #[must_use]
    fn start_of_jalali_year(&self) -> Self;

    /// The last day of the Jalali year, at the end of the day.
    #[must_use]
    fn end_of_jalali_year(&self) -> Self;

    /// How many days the Jalali month has: 31, 30, or 29 for Esfand.
    #[must_use]
    fn jalali_month_days(&self) -> u32;

    /// Whether the Jalali year is a leap year, giving Esfand 30 days.
    #[must_use]
    fn is_jalali_leap_year(&self) -> bool;
}

impl JalaliCalendar for civil::Date {
    fn add_jalali_months(&self, months: i32) -> Self {
        civil_date(jalali(*self).add_months(months))
    }

    fn add_jalali_years(&self, years: i32) -> Self {
        civil_date(jalali(*self).add_years(years))
    }

    fn start_of_jalali_month(&self) -> Self {
        civil_date(jalali(*self).first_day_of_month())
    }

    fn end_of_jalali_month(&self) -> Self {
        civil_date(jalali(*self).last_day_of_month())
    }

    fn start_of_jalali_week(&self) -> Self {
        civil_date(start_of_week(jalali(*self)))
    }

    fn end_of_jalali_week(&self) -> Self {
        civil_date(end_of_week(jalali(*self)))
    }

    fn start_of_jalali_year(&self) -> Self {
        civil_date(start_of_year(jalali(*self)))
    }

    fn end_of_jalali_year(&self) -> Self {
        civil_date(jalali(*self).last_day_of_year())
    }

    fn jalali_month_days(&self) -> u32 {
        jalali(*self).days_in_this_month()
    }

    fn is_jalali_leap_year(&self) -> bool {
        jalali(*self).is_leap_year()
    }
}

impl JalaliCalendar for ZonedDateTime {
    fn add_jalali_months(&self, months: i32) -> Self {
        with_jalali_date(self, civil_date(jalali(self.date()).add_months(months)))
    }

    fn add_jalali_years(&self, years: i32) -> Self {
        with_jalali_date(self, civil_date(jalali(self.date()).add_years(years)))
    }

    fn start_of_jalali_month(&self) -> Self {
        at_jalali_boundary(
            self,
            jalali(self.date()).first_day_of_month(),
            civil::Time::midnight(),
        )
    }

    fn end_of_jalali_month(&self) -> Self {
        at_jalali_boundary(self, jalali(self.date()).last_day_of_month(), end_of_day())
    }

    fn start_of_jalali_week(&self) -> Self {
        at_jalali_boundary(
            self,
            start_of_week(jalali(self.date())),
            civil::Time::midnight(),
        )
    }

    fn end_of_jalali_week(&self) -> Self {
        at_jalali_boundary(self, end_of_week(jalali(self.date())), end_of_day())
    }

    fn start_of_jalali_year(&self) -> Self {
        at_jalali_boundary(
            self,
            start_of_year(jalali(self.date())),
            civil::Time::midnight(),
        )
    }

    fn end_of_jalali_year(&self) -> Self {
        at_jalali_boundary(self, jalali(self.date()).last_day_of_year(), end_of_day())
    }

    fn jalali_month_days(&self) -> u32 {
        jalali(self.date()).days_in_this_month()
    }

    fn is_jalali_leap_year(&self) -> bool {
        jalali(self.date()).is_leap_year()
    }
}

impl JalaliCalendar for Timestamp {
    fn add_jalali_months(&self, months: i32) -> Self {
        self.utc().add_jalali_months(months).timestamp()
    }

    fn add_jalali_years(&self, years: i32) -> Self {
        self.utc().add_jalali_years(years).timestamp()
    }

    fn start_of_jalali_month(&self) -> Self {
        self.utc().start_of_jalali_month().timestamp()
    }

    fn end_of_jalali_month(&self) -> Self {
        self.utc().end_of_jalali_month().timestamp()
    }

    fn start_of_jalali_week(&self) -> Self {
        self.utc().start_of_jalali_week().timestamp()
    }

    fn end_of_jalali_week(&self) -> Self {
        self.utc().end_of_jalali_week().timestamp()
    }

    fn start_of_jalali_year(&self) -> Self {
        self.utc().start_of_jalali_year().timestamp()
    }

    fn end_of_jalali_year(&self) -> Self {
        self.utc().end_of_jalali_year().timestamp()
    }

    fn jalali_month_days(&self) -> u32 {
        self.utc().jalali_month_days()
    }

    fn is_jalali_leap_year(&self) -> bool {
        self.utc().is_jalali_leap_year()
    }
}

/// A local time moved to another date in the same zone. A time that falls in a
/// daylight saving gap moves forward by the length of the gap.
fn resolve(
    date: civil::Date,
    time: civil::Time,
    zone: &laravel::time::tz::TimeZone,
) -> ZonedDateTime {
    zone.to_zoned_datetime(date.at(
        time.hour(),
        time.minute(),
        time.second(),
        time.subsec_nanosecond(),
    ))
    .expect("a local time resolves in its own time zone")
}

fn jalali(date: civil::Date) -> JalaliDate {
    calendar::from_civil(date)
}

fn civil_date(date: JalaliDate) -> civil::Date {
    calendar::to_civil(date)
}

fn with_jalali_date(zoned: &ZonedDateTime, date: civil::Date) -> ZonedDateTime {
    resolve(date, zoned.time(), zoned.time_zone())
}

fn at_jalali_boundary(zoned: &ZonedDateTime, date: JalaliDate, time: civil::Time) -> ZonedDateTime {
    resolve(civil_date(date), time, zoned.time_zone())
}

fn start_of_week(date: JalaliDate) -> JalaliDate {
    date.add_days(-(date.weekday().num_days_from_saturday() as i32))
}

fn end_of_week(date: JalaliDate) -> JalaliDate {
    date.add_days(6 - date.weekday().num_days_from_saturday() as i32)
}

fn start_of_year(date: JalaliDate) -> JalaliDate {
    JalaliDate::new(date.year(), 1, 1).expect("Farvardin 1 exists")
}

fn end_of_day() -> civil::Time {
    civil::Time::new(23, 59, 59, 999_999_999).expect("the last instant of a day is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JalaliDates;

    fn date(text: &str) -> civil::Date {
        crate::parse_jalali(text).unwrap()
    }

    fn jalali_text(date: civil::Date) -> String {
        date.format_jalali("%Y/%m/%d")
    }

    fn utc(text: &str) -> Timestamp {
        date(text)
            .at(0, 0, 0, 0)
            .to_zoned_datetime(laravel::time::tz::TimeZone::UTC)
            .unwrap()
            .timestamp()
    }

    #[test]
    fn months_add_within_the_calendar() {
        // 31 Shahrivar plus a month is 30 Mehr, not a day in Aban.
        assert_eq!(
            jalali_text(date("1403/06/31").add_jalali_months(1)),
            "1403/07/30"
        );
        // The first six months have 31 days.
        assert_eq!(
            jalali_text(date("1403/01/31").add_jalali_months(1)),
            "1403/02/31"
        );
        // And the day is kept when the target month can hold it.
        assert_eq!(
            jalali_text(date("1403/01/15").add_jalali_months(5)),
            "1403/06/15"
        );
    }

    #[test]
    fn months_wrap_across_years() {
        assert_eq!(
            jalali_text(date("1403/01/01").add_jalali_months(12)),
            "1404/01/01"
        );
        assert_eq!(
            jalali_text(date("1403/01/01").add_jalali_months(-1)),
            "1402/12/01"
        );
        assert_eq!(
            jalali_text(date("1403/01/01").add_jalali_months(-13)),
            "1401/12/01"
        );
        assert_eq!(
            jalali_text(date("1403/11/01").add_jalali_months(3)),
            "1404/02/01"
        );
    }

    #[test]
    fn esfand_thirty_clamps_in_a_common_year() {
        assert!(date("1403/12/10").is_jalali_leap_year());
        assert!(!date("1404/12/10").is_jalali_leap_year());
        assert_eq!(
            jalali_text(date("1403/12/30").add_jalali_years(1)),
            "1404/12/29"
        );
        assert_eq!(
            jalali_text(date("1403/12/30").add_jalali_years(-4)),
            "1399/12/30"
        );
    }

    #[test]
    fn a_month_has_the_days_the_calendar_says() {
        assert_eq!(date("1403/01/10").jalali_month_days(), 31);
        assert_eq!(date("1403/07/10").jalali_month_days(), 30);
        assert_eq!(date("1403/12/10").jalali_month_days(), 30);
        assert_eq!(date("1404/12/10").jalali_month_days(), 29);
    }

    #[test]
    fn the_week_runs_from_saturday_to_friday() {
        // 1403/01/01 is a Wednesday.
        assert_eq!(
            jalali_text(date("1403/01/01").start_of_jalali_week()),
            "1402/12/26"
        );
        assert_eq!(
            jalali_text(date("1403/01/01").end_of_jalali_week()),
            "1403/01/03"
        );
        // A Saturday is its own week start.
        assert_eq!(
            jalali_text(date("1403/01/04").start_of_jalali_week()),
            "1403/01/04"
        );
        assert_eq!(
            jalali_text(date("1403/01/04").end_of_jalali_week()),
            "1403/01/10"
        );
    }

    #[test]
    fn boundaries_land_on_the_calendar_edges() {
        assert_eq!(
            jalali_text(date("1403/07/15").start_of_jalali_month()),
            "1403/07/01"
        );
        assert_eq!(
            jalali_text(date("1403/07/15").end_of_jalali_month()),
            "1403/07/30"
        );
        assert_eq!(
            jalali_text(date("1403/12/15").start_of_jalali_year()),
            "1403/01/01"
        );
        assert_eq!(
            jalali_text(date("1403/12/15").end_of_jalali_year()),
            "1403/12/30"
        );
        assert_eq!(
            jalali_text(date("1404/05/05").end_of_jalali_year()),
            "1404/12/29"
        );
    }

    #[test]
    fn a_zoned_value_keeps_its_time_of_day() {
        use laravel::time::ToSpan;

        let zone = laravel::time::tz::TimeZone::get("Asia/Tehran").unwrap();
        let zoned = zone
            .to_zoned_datetime(date("1403/01/01").at(9, 30, 0, 0))
            .unwrap();

        let later = zoned.add_jalali_months(1);
        assert_eq!(later.time(), civil::Time::new(9, 30, 0, 0).unwrap());
        assert_eq!(later.date(), date("1403/02/01"));

        let end = zoned.end_of_jalali_month();
        assert_eq!(end.date(), date("1403/01/31"));
        assert_eq!(end.time(), end_of_day());
        assert_eq!(
            end.checked_add(1.nanosecond()).unwrap().date(),
            date("1403/02/01")
        );
    }

    #[test]
    fn every_week_is_seven_days_and_starts_on_saturday() {
        let mut day = date("1403/01/01");
        let end = date("1404/01/01");
        while day < end {
            let start = day.start_of_jalali_week();
            let finish = day.end_of_jalali_week();
            assert_eq!(start.weekday(), laravel::time::Weekday::Saturday, "{day:?}");
            assert_eq!(finish.weekday(), laravel::time::Weekday::Friday, "{day:?}");
            assert!(start <= day && day <= finish);
            assert_eq!(start.until(finish).unwrap().get_days(), 6, "{day:?}");
            day = day.tomorrow().unwrap();
        }
    }

    #[test]
    fn a_timestamp_counts_in_utc() {
        let noon = date("1403/01/01")
            .at(12, 0, 0, 0)
            .to_zoned_datetime(laravel::time::tz::TimeZone::UTC)
            .unwrap()
            .timestamp();

        assert_eq!(
            noon.add_jalali_months(1),
            date("1403/02/01")
                .at(12, 0, 0, 0)
                .to_zoned_datetime(laravel::time::tz::TimeZone::UTC)
                .unwrap()
                .timestamp()
        );
        assert_eq!(noon.start_of_jalali_month(), utc("1403/01/01"));
        assert_eq!(noon.jalali_month_days(), 31);
    }
}
