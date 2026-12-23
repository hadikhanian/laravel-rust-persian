//! The only module that touches `jalali-calendar`'s date type.
//!
//! Keeping the dependency behind these two functions means swapping the
//! calendar crate later touches one file, not every call site.

use jalali_calendar::JalaliDate;
use laravel::time::civil;

/// Converts a Gregorian civil date to the Jalali calendar.
///
/// # Panics
///
/// Panics for a Gregorian date the calendar crate rejects.
#[track_caller]
pub fn from_civil(date: civil::Date) -> JalaliDate {
    let (year, month, day) = (date.year(), date.month(), date.day());
    JalaliDate::from_gregorian(
        i32::from(year),
        u32::try_from(month).expect("month is 1..=12"),
        u32::try_from(day).expect("day is 1..=31"),
    )
    .unwrap_or_else(|_| panic!("{year:04}-{month:02}-{day:02} is outside the Jalali range"))
}

/// Converts a Jalali date back to a Gregorian civil date.
///
/// # Panics
///
/// Panics when the Gregorian date falls outside what `civil::Date` accepts.
#[track_caller]
pub fn to_civil(date: JalaliDate) -> civil::Date {
    let (year, month, day) = date.to_gregorian();
    let (Ok(year), Ok(month), Ok(day)) =
        (i16::try_from(year), i8::try_from(month), i8::try_from(day))
    else {
        panic!(
            "Jalali {year}/{month:02}/{day:02} falls outside the Gregorian range the framework's dates cover"
        );
    };
    civil::Date::new(year, month, day).unwrap_or_else(|_| {
        panic!(
            "Jalali {year}/{month:02}/{day:02} falls outside the Gregorian range the framework's dates cover"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_nowruz_dates() {
        for (gregorian, jalali) in [
            ((2024, 3, 20), (1403, 1, 1)),
            ((2025, 3, 21), (1404, 1, 1)),
            ((2026, 3, 21), (1405, 1, 1)),
        ] {
            let (gy, gm, gd) = gregorian;
            let date = civil::Date::new(gy, gm, gd).unwrap();
            let j = from_civil(date);
            assert_eq!((j.year(), j.month(), j.day()), jalali);
            assert_eq!(to_civil(j), date);
        }
    }

    #[test]
    fn leap_esfand_has_thirty_days() {
        // 1403 is a leap year in the 33-year cycle.
        let last = JalaliDate::new(1403, 12, 30).expect("1403-12-30 exists");
        assert_eq!(to_civil(last), civil::Date::new(2025, 3, 20).unwrap());
    }

    #[test]
    fn round_trips_across_a_century() {
        let mut date = civil::Date::new(1950, 1, 1).unwrap();
        let end = civil::Date::new(2050, 1, 1).unwrap();
        while date <= end {
            assert_eq!(to_civil(from_civil(date)), date);
            date = date.tomorrow().unwrap();
        }
    }
}
