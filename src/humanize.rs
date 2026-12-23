//! Persian relative time, phrased the way a Persian interface says it.

use laravel::time::{Timestamp, ZonedDateTime};

use crate::to_persian_digits;

/// The largest unit first: its divisor in seconds, and the word for one of it.
const UNITS: [(u64, &str); 6] = [
    (60, "دقیقه"),
    (3_600, "ساعت"),
    (86_400, "روز"),
    (604_800, "هفته"),
    (2_592_000, "ماه"),
    (31_536_000, "سال"),
];

/// Formats a signed distance to now in Persian: `۳ دقیقه پیش`, `۲ ماه بعد`,
/// or `چند لحظه پیش` under a minute.
///
/// A positive value is in the past and a negative one in the future. The
/// count is rounded to the unit a reader would say out loud, and promoted when
/// rounding reaches the next unit: 59 minutes and 50 seconds reads `۱ ساعت
/// پیش`, never `۶۰ دقیقه پیش`. Digits are Persian.
///
/// ```
/// use laravel_rust_persian::humanize_fa;
///
/// assert_eq!(humanize_fa(0), "چند لحظه پیش");
/// assert_eq!(humanize_fa(59), "چند لحظه پیش");
/// assert_eq!(humanize_fa(90), "۲ دقیقه پیش");
/// assert_eq!(humanize_fa(86_400), "۱ روز پیش");
/// assert_eq!(humanize_fa(2_592_000), "۱ ماه پیش");
/// assert_eq!(humanize_fa(31_536_000), "۱ سال پیش");
/// assert_eq!(humanize_fa(-3_600), "۱ ساعت بعد");
/// ```
#[must_use]
pub fn humanize_fa(seconds: i64) -> String {
    let direction = if seconds < 0 { "بعد" } else { "پیش" };
    let distance = seconds.unsigned_abs();

    if distance < UNITS[0].0 {
        return format!("چند لحظه {direction}");
    }

    // The largest unit that fits, then its count rounded and never left at the
    // edge of the next unit.
    let index = UNITS
        .iter()
        .rposition(|(divisor, _)| *divisor <= distance)
        .expect("a distance of a minute or more fits the first unit");
    let (divisor, word) = UNITS[index];
    let count = (distance as f64 / divisor as f64).round() as u64;

    if let Some((next, next_word)) = UNITS.get(index + 1)
        && count * divisor >= *next
    {
        return format!("۱ {next_word} {direction}");
    }

    format!(
        "{} {word} {direction}",
        to_persian_digits(&count.to_string())
    )
}

/// Persian relative time for the framework's instants.
///
/// # Panics
///
/// Panics outside the application, as `laravel::now()` does.
pub trait HumanizeFa {
    /// How long ago this moment was, or how far in the future, in Persian.
    #[must_use]
    fn for_humans_fa(&self) -> String;
}

impl HumanizeFa for Timestamp {
    #[track_caller]
    fn for_humans_fa(&self) -> String {
        humanize_fa(
            laravel::now()
                .timestamp()
                .as_second()
                .saturating_sub(self.as_second()),
        )
    }
}

impl HumanizeFa for ZonedDateTime {
    #[track_caller]
    fn for_humans_fa(&self) -> String {
        humanize_fa(
            laravel::now()
                .timestamp()
                .as_second()
                .saturating_sub(self.timestamp().as_second()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_a_minute_is_a_moment() {
        assert_eq!(humanize_fa(0), "چند لحظه پیش");
        assert_eq!(humanize_fa(1), "چند لحظه پیش");
        assert_eq!(humanize_fa(59), "چند لحظه پیش");
        assert_eq!(humanize_fa(-59), "چند لحظه بعد");
        assert_eq!(humanize_fa(-1), "چند لحظه بعد");
    }

    #[test]
    fn each_unit_takes_over_at_its_threshold() {
        assert_eq!(humanize_fa(60), "۱ دقیقه پیش");
        assert_eq!(humanize_fa(90), "۲ دقیقه پیش");
        assert_eq!(humanize_fa(3_600), "۱ ساعت پیش");
        assert_eq!(humanize_fa(86_400), "۱ روز پیش");
        assert_eq!(humanize_fa(604_800), "۱ هفته پیش");
        assert_eq!(humanize_fa(2_592_000), "۱ ماه پیش");
        assert_eq!(humanize_fa(31_536_000), "۱ سال پیش");
    }

    #[test]
    fn rounding_never_shows_the_edge_of_a_unit() {
        // 59 minutes 50 seconds is an hour, not sixty minutes.
        assert_eq!(humanize_fa(3_590), "۱ ساعت پیش");
        // 23 hours 50 minutes is a day, not twenty-four hours.
        assert_eq!(humanize_fa(85_800), "۱ روز پیش");
        // Six days and twenty-three hours is a week.
        assert_eq!(humanize_fa(601_200), "۱ هفته پیش");
        assert_eq!(humanize_fa(-3_590), "۱ ساعت بعد");
    }

    #[test]
    fn counts_stay_inside_their_unit() {
        assert_eq!(humanize_fa(3_599), "۱ ساعت پیش");
        assert_eq!(humanize_fa(86_399), "۱ روز پیش");
        assert_eq!(humanize_fa(604_799), "۱ هفته پیش");
        // 29 days and 23 hours is four weeks, not a month.
        assert_eq!(humanize_fa(2_591_999), "۴ هفته پیش");
        // 364 days is twelve months, not a year.
        assert_eq!(humanize_fa(31_535_999), "۱۲ ماه پیش");
    }

    #[test]
    fn longer_distances_stay_in_years() {
        assert_eq!(humanize_fa(63_072_000), "۲ سال پیش");
        assert_eq!(humanize_fa(315_360_000), "۱۰ سال پیش");
        assert_eq!(humanize_fa(3_153_600_000), "۱۰۰ سال پیش");
        // The extreme of the range does not overflow.
        assert!(humanize_fa(i64::MIN + 1).ends_with("سال بعد"));
    }

    #[test]
    fn the_past_and_the_future_read_differently() {
        assert_eq!(humanize_fa(7_200), "۲ ساعت پیش");
        assert_eq!(humanize_fa(-7_200), "۲ ساعت بعد");
    }
}
