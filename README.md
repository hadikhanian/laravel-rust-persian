# laravel-rust-persian

[![CI](https://github.com/hadikhanian/laravel-rust-persian/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-persian/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-persian.svg)](https://crates.io/crates/laravel-rust-persian)
[![docs.rs](https://docs.rs/laravel-rust-persian/badge.svg)](https://docs.rs/laravel-rust-persian)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-persian/blob/main/Cargo.toml)

Jalali calendar, Persian digits and text normalization, and localized money formatting for Laravel for Rust.

## What it does

Adds Jalali dates to `laravel::time` rather than beside it. Import the trait and the framework's own date types gain the methods:

```rust
use laravel_rust_persian::JalaliDates;

let now = laravel::now().in_tz("Asia/Tehran").unwrap();
let jalali = now.jalali();

now.format_jalali("%Y/%m/%d %H:%M"); // 1403/01/01 09:30
now.format_jalali("%A %d %B %Y");   // چهارشنبه 01 فروردین 1403
```

`JalaliDates` is implemented for `ZonedDateTime`, `Timestamp` and `civil::Date` — the same three types the framework's own `Dates` trait covers. A `ZonedDateTime` converts in its own timezone; a `Timestamp` converts in UTC, matching how the framework counts calendar units for a timestamp. `format_jalali` mirrors `Dates::format` and panics on an invalid directive; `try_format_jalali` returns a `FormatError` instead, for format strings that come from user input.

## Application language

The defaults follow the application's language instead of assuming one. `locale::current()` returns what `laravel::lang::set_locale` chose, else `APP_LOCALE`, else `APP_FALLBACK_LOCALE`, and `None` outside the application (as in a plain unit test, where you get the English default).

```rust
use laravel_rust_persian::JalaliDates;

// With APP_LOCALE=fa the first line, with APP_LOCALE=en the second.
date.format_localized("%Y/%m/%d %A"); // 1403/01/01 چهارشنبه
date.format_localized("%Y/%m/%d %A"); // 2024/03/20 Wednesday
```

`format_localized` picks Jalali fields when the language is Persian and the framework's Gregorian fields otherwise, so a page needs one call rather than a branch. `Money` renders Persian digits when the language is Persian; `.persian_digits()` and `.latin_digits()` override that for one amount.

## Digits and input normalization

```rust
use laravel_rust_persian::{normalize_input, to_latin_digits, to_persian_digits};

normalize_input("كتاب ۱۴۰۳/۰۱/۰۱"); // "کتاب 1403/01/01"
to_persian_digits("1403");            // "۱۴۰۳"
```

`normalize_input` maps Arabic letters to their Persian forms (`ي→ی`, `ك→ک`, `ة→ه`, `أ/إ→ا`, `ؤ→و`), drops tashkeel and tatweel, keeps the half-space, and converts both Persian (`۰–۹`) and Arabic-Indic (`٠–٩`) digits to ASCII. Run every user-supplied string through it before parsing: keyboards, including the Persian layout on macOS, produce non-ASCII digits that would otherwise break arithmetic.

## Money

Toman is the default. Formatting follows PHP's `number_format`: grouped thousands, `.` decimal point, rounding half away from zero.

```rust
use laravel_rust_persian::{number_format, Money};

number_format(&amount, 2, '.', ',');      // "1,234,567.89"
Money::toman(amount).format();            // "1,234,567 تومان"
Money::toman(amount).persian_digits().format(); // "۱,۲۳۴,۵۶۷ تومان"
Money::toman(amount).latin_digits().format();   // "1,234,567 تومان" under APP_LOCALE=fa
Money::rial(amount).format();             // "500,000 ریال"
```

## Correctness

The conversion is checked against a committed corpus of 3,749 reference dates — every tenth Gregorian day from 1950 to 2050, plus both ends of every Jalali month from 1402 to 1405 — with zero mismatches in both directions. The corpus lives in `tests/data/reference-dates.csv` and is read directly by `tests/reference_corpus.rs`.

Money output is checked against PHP `number_format` for grouping, sign, padding and rounding. A test builds a real application, switches the language between `fa` and `en`, and asserts that the calendar, digits and money output follow it.

## Compatibility

- Laravel for Rust `0.5`.
- Rust 2024 edition, MSRV `1.99`.
- Timezones come from Jiff, through `laravel::time`. Store UTC, display `Asia/Tehran`; Jalali conversion runs on the local civil date.
- Calendar conversion and Persian month and weekday names come from [`jalali-calendar`](https://crates.io/crates/jalali-calendar) (Apache-2.0), with its `timezone` feature off so `chrono` and `chrono-tz` never enter the dependency graph.

## Family

`laravel-rust-persian`, `laravel-rust-outbox`, `laravel-rust-sms`, `laravel-rust-payment`.

## License

MIT OR Apache-2.0.
