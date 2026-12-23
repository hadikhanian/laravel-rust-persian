//! Behaviour checked against an independent implementation of the calendar:
//! parsing, Jalali month and year arithmetic, week and period boundaries, and
//! weekday and month names.
//!
//! The fixtures are output captured from that implementation and committed as
//! CSV, so the comparison needs nothing but this crate at test time.

use laravel::time::Dates;
use laravel_rust_persian::{JalaliCalendar, JalaliDates, parse_jalali};

fn rows(name: &str) -> Vec<Vec<String>> {
    let path = format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    text.lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(split_fields)
        .collect()
}

fn split_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => fields.push(std::mem::take(&mut current)),
            other => current.push(other),
        }
    }
    fields.push(current);
    fields
}

#[test]
fn parsing_matches_the_reference() {
    let rows = rows("jalali-parse.csv");
    assert!(rows.len() >= 20, "the fixture should not be empty");

    for row in rows {
        let (input, expected) = (&row[0], &row[1]);
        match expected.as_str() {
            "ERR" => assert!(
                parse_jalali(input).is_err(),
                "{input} should be rejected, the reference rejects it"
            ),
            gregorian => {
                let date = parse_jalali(input).unwrap_or_else(|error| panic!("{input}: {error}"));
                assert_eq!(
                    date.format("%Y-%m-%d"),
                    gregorian,
                    "{input} parsed to the wrong Gregorian day"
                );
            }
        }
    }
}

#[test]
fn month_and_year_arithmetic_matches() {
    let rows = rows("jalali-arithmetic.csv");
    assert!(rows.len() >= 200, "the fixture should not be empty");

    for row in rows {
        let (base, op, amount, expected) =
            (&row[0], &row[1], row[2].parse::<i32>().unwrap(), &row[3]);
        let date = parse_jalali(base).unwrap_or_else(|error| panic!("{base}: {error}"));
        let result = match op.as_str() {
            "months" => date.add_jalali_months(amount),
            "years" => date.add_jalali_years(amount),
            other => panic!("unknown operation {other}"),
        };
        let actual = result.format_jalali("%Y-%m-%d");

        if actual == *expected {
            continue;
        }

        // The one deliberate difference: when the target year has no Esfand 30,
        // the reference lets the day overflow into Farvardin of the next year.
        // A month never gains days, so this package keeps Esfand 29 instead:
        // 1403/12/30 plus a year is 1404/12/29, not 1405/01/01.
        let ours = parse_jalali(&actual)
            .unwrap_or_else(|error| panic!("{actual}: {error}"))
            .jalali();
        let theirs = parse_jalali(expected)
            .unwrap_or_else(|error| panic!("{expected}: {error}"))
            .jalali();
        assert_eq!(
            (ours.month(), ours.day()),
            (12, 29),
            "{base} {op} {amount} should clamp to Esfand 29, got {actual}"
        );
        assert_eq!(
            (theirs.year(), theirs.month(), theirs.day()),
            (ours.year() + 1, 1, 1),
            "{base} {op} {amount}: the reference was expected to overflow by exactly one day"
        );
    }
}

#[test]
fn boundaries_match() {
    let rows = rows("jalali-boundaries.csv");
    assert!(rows.len() >= 8, "the fixture should not be empty");

    for row in rows {
        let base = &row[0];
        let date = parse_jalali(base).unwrap_or_else(|error| panic!("{base}: {error}"));
        let actual = [
            date.start_of_jalali_month(),
            date.end_of_jalali_month(),
            date.start_of_jalali_week(),
            date.end_of_jalali_week(),
            date.start_of_jalali_year(),
            date.end_of_jalali_year(),
        ];
        let names = [
            "start_of_month",
            "end_of_month",
            "start_of_week",
            "end_of_week",
            "start_of_year",
            "end_of_year",
        ];
        for (index, name) in names.iter().enumerate() {
            assert_eq!(
                actual[index].format_jalali("%Y-%m-%d"),
                row[index + 1],
                "{base} {name}"
            );
        }
    }
}

#[test]
fn the_reference_days_round_trip_through_the_parser() {
    let rows = rows("jalali-parse.csv");
    for row in rows {
        if row[1] == "ERR" {
            continue;
        }
        let date = parse_jalali(&row[0]).unwrap();
        let jalali = date.format_jalali("%Y/%m/%d");
        let reparsed = parse_jalali(&jalali).unwrap();
        assert_eq!(reparsed, date, "{} -> {jalali}", row[0]);
    }
}

#[test]
fn weekday_and_month_names_match() {
    let rows = rows("jalali-names.csv");
    assert!(rows.len() >= 360, "a whole year should be covered");

    for row in rows {
        let date = parse_jalali(&row[0]).unwrap_or_else(|error| panic!("{}: {error}", row[0]));
        assert_eq!(
            joined(date.format_jalali("%A")),
            joined(row[1].clone()),
            "{} weekday",
            row[0]
        );
        assert_eq!(date.format_jalali("%B"), row[2], "{} month", row[0]);
        assert_eq!(
            joined(date.format_jalali("%d %B %Y")),
            joined(row[3].clone()),
            "{} written",
            row[0]
        );
    }
}

/// The two writers join compound weekday names differently: the reference
/// writes `پنج شنبه` and `یکشنبه`, modern Persian writes `پنج‌شنبه` and
/// `یک‌شنبه`. Compare the words, not the joining.
fn joined(text: String) -> String {
    text.chars()
        .filter(|c| *c != ' ' && *c != '\u{200c}')
        .collect()
}
