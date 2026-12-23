# laravel-rust-persian

**English** · [فارسی](https://github.com/hadikhanian/laravel-rust-persian/blob/main/README.fa.md)

[![CI](https://github.com/hadikhanian/laravel-rust-persian/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-persian/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-persian.svg)](https://crates.io/crates/laravel-rust-persian)
[![docs.rs](https://docs.rs/laravel-rust-persian/badge.svg)](https://docs.rs/laravel-rust-persian)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-persian/blob/main/Cargo.toml)

Jalali (Shamsi, Solar Hijri) calendar support for [Laravel for Rust](https://laravel.com/rust): parse and format Persian dates, do calendar arithmetic, phrase relative time in Persian, convert digits, and format Toman amounts — on the framework's own date types, not beside them.

Everything a Persian application needs from dates lives here:

- **Jalali methods on the framework's types.** Import `JalaliDates` and `civil::Date`, `ZonedDateTime` and `Timestamp` gain `jalali()`, `format_jalali()` and `format_localized()`.
- **Parsing.** `1403/01/01`, `1403-1-1`, `۱۴۰۳/۰۱/۰۱`, `1 فروردین 1403`, with or without a time of day.
- **Calendar arithmetic.** Add months and years in the Jalali calendar, with the day clamped to the length of the target month.
- **Boundaries.** Start and end of the Jalali month, week (Saturday to Friday), and year, plus leap-year and month-length checks.
- **Persian relative time.** `۳ دقیقه پیش`, `۱ ماه پیش`, `چند لحظه پیش`.
- **Locale-aware defaults.** With `APP_LOCALE=fa`, `format_localized()` renders Jalali and `Money` renders Persian digits.
- **Digits and text normalization.** Both digit sets in and out, Arabic letter forms folded to Persian.
- **Money.** Toman and Rial with grouped thousands, fixed decimals and half-away-from-zero rounding.
- **Persian framework messages.** Every built-in validation, authentication and mail message, ready to register.

## Install

```bash
cargo add laravel-rust-persian
```

or by hand in `Cargo.toml`:

```toml
[dependencies]
laravel-rust-persian = "0.2"
```

Requires Laravel for Rust `0.5` and Rust `1.99` (edition 2024). The dependency on `laravel-rust` has no default features; this crate adds no runtime, no async executor and no timezone database of its own.

## Jalali dates on the framework's types

```rust
use laravel_rust_persian::JalaliDates;

let now = laravel::now().in_tz("Asia/Tehran").unwrap();

now.jalali();                        // a Jalali date: year, month, day
now.format_jalali("%Y/%m/%d %H:%M"); // 1403/01/01 09:30
now.format_jalali("%A %d %B %Y");    // چهارشنبه 01 فروردین 1403
```

`JalaliDates` is implemented for the same three types the framework's own `Dates` trait covers. A `ZonedDateTime` converts in its own timezone; a `Timestamp` converts in UTC, which is how the framework counts calendar units for a timestamp. `format_jalali` mirrors `Dates::format` and panics on an invalid directive; `try_format_jalali` returns a `FormatError` instead, for format strings that come from user input.

## Formatting

```rust
date.format_jalali("%A %-d %B %Y"); // چهارشنبه 1 فروردین 1403
date.format_jalali("%d %B %Y");     // 01 فروردین 1403
zoned.format_jalali("%H:%M %p");    // 14:05 ب.ظ
```

| Directive | Output | Directive | Output |
|---|---|---|---|
| `%Y` | 1403 | `%B` | فروردین |
| `%y` | 03 | `%b` | فرو |
| `%m` | 01 | `%A` | چهارشنبه |
| `%-m` | 1 | `%a` | چ |
| `%d` | 01 | `%K` | بهار |
| `%-d` | 1 | `%j` | 001 (day of year) |
| `%e` | space-padded day | `%%` | a literal `%` |
| `%H` `%M` `%S` | time of day | `%T` | `%H:%M:%S` |
| `%p` `%P` | ق.ظ or ب.ظ | | |

Month, weekday and season names come out in Persian; AM and PM come out as `ق.ظ` and `ب.ظ`. Time directives need a value that has a time of day.

## Application language

The defaults follow the application's language instead of assuming one. `locale::current()` returns what `laravel::lang::set_locale` chose, else `APP_LOCALE`, else `APP_FALLBACK_LOCALE`, and `None` outside the application (a plain unit test gets the English default).

```rust
use laravel_rust_persian::JalaliDates;

// With APP_LOCALE=fa the first line, with APP_LOCALE=en the second.
date.format_localized("%Y/%m/%d %A"); // ۱۴۰۳/۰۱/۰۱ چهارشنبه
date.format_localized("%Y/%m/%d %A"); // 2024/03/20 Wednesday
```

`format_localized` picks Jalali fields and Persian digits when the language is Persian and the framework's Gregorian fields otherwise, so a page needs one call rather than a branch. `Money` renders Persian digits when the language is Persian; `.persian_digits()` and `.latin_digits()` override that for a single amount.

## Parsing

```rust
use laravel_rust_persian::{parse_jalali, parse_jalali_datetime};

parse_jalali("۱۴۰۳/۰۱/۰۱").unwrap();        // 2024-03-20, a civil::Date
parse_jalali("1403-1-1").unwrap();           // the same day
parse_jalali("1 فروردین 1403").unwrap();     // month by name
parse_jalali("01/01/1403").unwrap();         // day first when the year has four digits
parse_jalali("1403/13/01").is_err();         // there is no month 13

parse_jalali_datetime("1403/01/01 14:30").unwrap();
parse_jalali_datetime("1403-01-01T14:30:00").unwrap();
parse_jalali_datetime("1 فروردین 1403 08:05").unwrap();
```

Persian and Arabic-Indic digits, stray spaces, Persian commas, and Arabic letter forms are normalized before parsing. Impossible days are rejected, including 31 Mehr and 30 Esfand in a common year. The error carries the text it rejected.

This parses Jalali text and does not guess the calendar. A four-digit year above 31 is a Jalali year, so `2024/03/20` is the Jalali year 2024 (2645 Gregorian), not March 2024. A Gregorian date is already a `civil::Date`; it does not need parsing.

## Arithmetic and boundaries

```rust
use laravel_rust_persian::JalaliCalendar;

date.add_jalali_months(1);        // 31 Shahrivar becomes 30 Mehr
date.add_jalali_years(-4);
date.start_of_jalali_month();
date.end_of_jalali_month();       // last day, 23:59:59.999999999 on an instant
date.start_of_jalali_week();      // the Saturday before
date.end_of_jalali_week();        // the Friday after
date.start_of_jalali_year();
date.end_of_jalali_year();
date.jalali_month_days();         // 31, 30, or 29
date.is_jalali_leap_year();
```

Adding a month or a year never rolls the day into the next month: a shorter month takes its last day, so 31 Shahrivar plus a month is 30 Mehr and 30 Esfand 1403 plus a year is 29 Esfand 1404. `JalaliCalendar` is implemented for `civil::Date`, `ZonedDateTime` and `Timestamp`; a zoned value keeps its time of day and zone for month and year arithmetic, a timestamp counts in UTC.

## Relative time

```rust
use laravel_rust_persian::{HumanizeFa, humanize_fa};

post.published_at.for_humans_fa();   // ۳ روز پیش
humanize_fa(-3_600);                 // ۱ ساعت بعد
humanize_fa(0);                      // چند لحظه پیش
humanize_fa(2_592_000);              // ۱ ماه پیش
```

The framework's own `for_humans` writes English literals in its source, so `APP_LOCALE` does not reach it; this is the Persian replacement. It speaks the way a Persian interface does: under a minute is `چند لحظه پیش`, the count is rounded to the unit a reader would say, and rounding never leaves a unit at its edge — 59 minutes 50 seconds is `۱ ساعت پیش`, not `۶۰ دقیقه پیش`. Digits are Persian.

| Distance | Past | Future |
|---|---|---|
| under a minute | چند لحظه پیش | چند لحظه بعد |
| 90 seconds | ۲ دقیقه پیش | ۲ دقیقه بعد |
| 6 hours | ۶ ساعت پیش | ۶ ساعت بعد |
| 29 days | ۴ هفته پیش | ۴ هفته بعد |
| 30 days | ۱ ماه پیش | ۱ ماه بعد |
| 365 days | ۱ سال پیش | ۱ سال بعد |
| 20 years | ۲۰ سال پیش | ۲۰ سال بعد |

`for_humans_fa` asks the framework for now, as `Dates::for_humans` does; `humanize_fa` takes the signed distance in seconds and is pure, so it is easy to test and to use with a stored clock.

## Digits and input normalization

```rust
use laravel_rust_persian::{normalize_input, to_latin_digits, to_persian_digits};

normalize_input("كتاب ۱۴۰۳/۰۱/۰۱"); // "کتاب 1403/01/01"
to_persian_digits("1403");            // "۱۴۰۳"
to_latin_digits("١٤٠٣");              // "1403"
```

`normalize_input` maps Arabic letters to their Persian forms (`ي→ی`, `ك→ک`, `ة→ه`, `أ/إ→ا`, `ؤ→و`), drops tashkeel and tatweel, keeps the half-space, and converts both Persian (`۰–۹`) and Arabic-Indic (`٠–٩`) digits to ASCII. Run every user-supplied string through it before parsing: keyboards, including the Persian layout on macOS, produce non-ASCII digits that would otherwise break arithmetic.

## Money

Toman is the default. Amounts group thousands, use `.` as the decimal point, and round half away from zero.

```rust
use laravel_rust_persian::{number_format, Money};

number_format(&amount, 2, '.', ',');                     // "1,234,567.89"
Money::toman(amount.clone()).format();                   // "1,234,567 تومان"
Money::toman(amount.clone()).persian_digits().format();  // "۱,۲۳۴,۵۶۷ تومان"
Money::toman(amount.clone()).latin_digits().format();    // "1,234,567 تومان" under APP_LOCALE=fa
Money::rial(amount).format();                            // "500,000 ریال"
```

## Correctness

The calendar conversion is checked against 3,749 reference dates — every tenth Gregorian day from 1950 to 2050, plus both ends of every Jalali month from 1402 to 1405 — with no mismatch in either direction.

Everything built on top of the conversion is checked against the same independent implementation, captured as fixtures under `tests/data/`:

| What | Coverage | Rows |
|---|---|---|
| Parsing | every day of 1399–1408, plus inputs that must be rejected | 3,670 |
| Month and year arithmetic | every day of 1403–1404 × 8 month offsets and 3 year offsets | 8,041 |
| Week, month and year boundaries | every day of 1403 | 366 |
| Weekday and month names | every day of 1403 | 366 |
| Gregorian and Jalali conversion | 1950–2050 | 3,749 |

16,192 rows in all. Two differences from the reference are deliberate and asserted as such: adding a year clamps to Esfand 29 instead of overflowing into the next year, and compound weekday names use the modern half-space (`پنج‌شنبه`). Relative time is not compared to the reference; its phrasing is a product decision, covered by a boundary table in the test suite.

Money output is checked for grouping, sign, padding and rounding against a table of known results. A test builds a real application, switches the language between `fa` and `en`, and asserts that the calendar, digits and money output follow it.

## Framework messages

The framework looks a translation up by the English text it would show, so one registration turns its own messages into Persian:

```rust
let app = laravel::Application::configure()
    .with_services(|services| {
        services.translations(laravel_rust_persian::translations());
    })
    .create();
```

That covers every built-in validation rule — required, email, min, max, date, file, password rules, the conditional rules — plus the authentication, password-reset and login-throttle messages, and the common field names so `:attribute` reads `ایمیل` instead of `email`.

```text
فیلد ایمیل الزامی است.
فیلد موبایل باید یک شماره معتبر باشد.
تلاش‌های ورود بیش از حد بود. لطفاً 30 ثانیه دیگر دوباره تلاش کنید.
```

An application's own `lang/fa.json` loads after the package's and replaces any entry it shares with it, so a project can reword a message without forking the package. An empty string does not remove a translation — it counts as missing and the catalog's wording stays — so to put a message back in English, set its value to the English text. Not registering `translations()` at all leaves the framework entirely English. A test compares the catalog with the framework's own list of templates, so a framework release that adds or rewords a message fails the build here instead of reaching users in English.

## Notes and limits

- **Storage stays UTC.** Store timestamps in UTC and render in `Asia/Tehran`; the Jalali conversion runs on the local civil date a value carries.
- **A week starts on Saturday**, as it does in Iran, and ends on Friday.
- **Months clamp, they never overflow.** A day that does not exist in the target month becomes the last day of that month.
- **Parsing does not guess the calendar.** Pass Jalali text to `parse_jalali`; a Gregorian date is a `civil::Date` already.
- **Arithmetic panics past the range of the framework's dates**, as the framework's own date arithmetic does. Move a hundred years, not ten thousand.
- **`for_humans_fa` needs an application** because it asks the framework for now. `humanize_fa` does not.

## Compatibility

| | |
|---|---|
| Laravel for Rust | see `Cargo.toml`: cargo resolves and enforces it |
| Rust | edition 2024, MSRV 1.99 |
| Timezones | Jiff, through `laravel::time`; this crate adds no timezone logic |
| Calendar | [`jalali-calendar`](https://crates.io/crates/jalali-calendar) 0.1 (Apache-2.0), with its `timezone` feature off so `chrono` and `chrono-tz` never enter the dependency graph |

The framework version this crate needs lives in `Cargo.toml`, where cargo resolves and enforces it; this page does not repeat a number that would go stale in a week. A new framework minor arrives with a new crate release. The public surface is additive since `0.1`: the crate moves through `0.x` while the framework it tracks does.

## خلاصه فارسی

پکیج `laravel-rust-persian` تقویم جلالی (شمسی) را به لاراول برای راست اضافه می‌کند: خواندن تاریخ از متن و قالب‌بندی تاریخ شمسی، جمع و تفریق ماه و سال جلالی با نگه‌داشتن آخرین روز ماه، تشخیص کبیسه و طول ماه، شروع و پایان ماه و هفته (شنبه تا جمعه) و سال، عبارت زمان نسبی فارسی مثل «۳ دقیقه پیش» و «چند لحظه پیش»، تبدیل ارقام فارسی و عربی و لاتین، نرمال‌سازی حروف عربی، و قالب‌بندی مبلغ به تومان و ریال با جداکننده هزارگان، رقم اعشار ثابت و گرد کردن نیم به دور از صفر.

با `APP_LOCALE=fa` هم تقویم و هم ارقام خودکار فارسی می‌شوند. تاریخ‌ها همچنان در UTC ذخیره می‌شوند و تبدیل جلالی روی تاریخ محلی انجام می‌شود. صحت تقویم با بیش از شانزده هزار ردیف داده مرجع مستقل و بیش از شصت تست سنجیده شده است.

## License

MIT OR Apache-2.0.
