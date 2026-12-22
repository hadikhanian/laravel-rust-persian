//! Corpus test: every row of the committed reference data must agree with our
//! conversion, in both directions.
//!
//! `tests/data/reference-dates.csv` holds Gregorian and Jalali dates produced
//! by an independent implementation of the calendar, sampled every tenth day
//! from 1950 to 2050 plus both ends of every Jalali month from 1402 to 1405:
//! 3,749 rows. The file is a fixture, not generated during the build, so a
//! mismatch is a real disagreement rather than a difference in tooling.
//!
//! A single mismatch fails the suite. See `tests/data/README.md` for how the
//! corpus is refreshed.

use laravel::time::civil;
use laravel_rust_persian::{JalaliDates, to_civil};

const CORPUS: &str = include_str!("data/reference-dates.csv");

struct Row {
    gy: i16,
    gm: i8,
    gd: i8,
    jy: i32,
    jm: u32,
    jd: u32,
}

fn rows() -> Vec<Row> {
    CORPUS
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut parts = line
                .split(',')
                .map(|part| part.trim().parse::<i32>().unwrap());
            let mut next = || parts.next().unwrap();
            Row {
                gy: next() as i16,
                gm: next() as i8,
                gd: next() as i8,
                jy: next(),
                jm: next() as u32,
                jd: next() as u32,
            }
        })
        .collect()
}

#[test]
fn every_reference_date_matches() {
    let rows = rows();
    let mut mismatches = Vec::new();
    for row in &rows {
        let gregorian = civil::Date::new(row.gy, row.gm, row.gd).unwrap();
        let jalali = gregorian.jalali();
        let got = (jalali.year(), jalali.month(), jalali.day());
        let want = (row.jy, row.jm, row.jd);
        if got != want {
            mismatches.push(format!(
                "{}-{:02}-{:02}: expected {want:?}, got {got:?}",
                row.gy, row.gm, row.gd
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} of {} dates disagree:\n{}",
        mismatches.len(),
        rows.len(),
        mismatches.join("\n")
    );
}

#[test]
fn the_reverse_conversion_returns_the_original_day() {
    for row in rows() {
        let jalali = jalali_calendar::JalaliDate::new(row.jy, row.jm, row.jd).unwrap();
        let gregorian = to_civil(jalali);
        assert_eq!(
            (gregorian.year(), gregorian.month(), gregorian.day()),
            (row.gy, row.gm, row.gd),
            "round trip for {}-{:02}-{:02}",
            row.gy,
            row.gm,
            row.gd
        );
    }
}

#[test]
fn formatting_matches_the_reference_numbers() {
    // The formatter must print the same digits the corpus records.
    let first = civil::Date::new(2024, 3, 20).unwrap();
    assert_eq!(first.format_jalali("%Y/%m/%d"), "1403/01/01");
    let last = civil::Date::new(2025, 3, 20).unwrap();
    assert_eq!(last.format_jalali("%Y/%m/%d"), "1403/12/30");
}
