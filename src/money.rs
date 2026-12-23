//! Money formatting with the semantics of PHP's `number_format`.

use core::fmt;

use laravel::numeric::Decimal;

use crate::{locale, to_persian_digits};

/// PHP `number_format`: groups thousands, fixes the decimals, and rounds half
/// away from zero.
///
/// ```
/// use laravel::numeric::Decimal;
/// use laravel_rust_persian::number_format;
///
/// let amount: Decimal = "1234567.891".parse().unwrap();
/// assert_eq!(number_format(&amount, 2, '.', ','), "1,234,567.89");
/// assert_eq!(number_format(&amount, 0, '.', ','), "1,234,568");
/// ```
#[must_use]
pub fn number_format(
    value: &Decimal,
    decimals: u32,
    decimal_point: char,
    thousands_separator: char,
) -> String {
    let rounded = value.round(i64::from(decimals));
    let text = rounded.to_string();
    let (sign, body) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text.as_str()),
    };
    let (integer, fraction) = match body.split_once('.') {
        Some((integer, fraction)) => (integer, fraction),
        None => (body, ""),
    };

    let mut out = String::with_capacity(text.len() + text.len() / 3 + 1);
    out.push_str(sign);
    push_grouped(&mut out, integer, thousands_separator);

    if decimals > 0 {
        out.push(decimal_point);
        let mut written = 0;
        for digit in fraction.chars().take(decimals as usize) {
            out.push(digit);
            written += 1;
        }
        // A rounded Decimal may carry fewer fractional digits than asked for.
        for _ in written..decimals {
            out.push('0');
        }
    }

    out
}

fn push_grouped(out: &mut String, digits: &str, separator: char) {
    let len = digits.len();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(digit);
    }
}

/// The currency an amount is expressed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    /// Iranian Toman, the default unit in these applications.
    Toman,
    /// Iranian Rial, ten times a Toman.
    Rial,
}

impl Currency {
    /// The Persian label shown after the amount.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Toman => "تومان",
            Self::Rial => "ریال",
        }
    }
}

/// A formatted amount: value, currency and display options.
///
/// ```
/// use laravel::numeric::Decimal;
/// use laravel_rust_persian::Money;
///
/// let price: Decimal = "1234567".parse().unwrap();
/// assert_eq!(Money::toman(price.clone()).format(), "1,234,567 تومان");
/// assert_eq!(Money::toman(price).persian_digits().format(), "۱,۲۳۴,۵۶۷ تومان");
/// ```
#[derive(Debug, Clone)]
pub struct Money {
    amount: Decimal,
    currency: Currency,
    decimals: u32,
    persian_digits: Option<bool>,
}

impl Money {
    /// An amount in Toman. This is the default unit.
    #[must_use]
    pub fn toman(amount: Decimal) -> Self {
        Self::new(amount, Currency::Toman)
    }

    /// An amount in Rial.
    #[must_use]
    pub fn rial(amount: Decimal) -> Self {
        Self::new(amount, Currency::Rial)
    }

    fn new(amount: Decimal, currency: Currency) -> Self {
        Self {
            amount,
            currency,
            decimals: 0,
            persian_digits: None,
        }
    }

    /// How many decimal places to show. Zero by default, as prices are whole.
    #[must_use]
    pub fn decimals(mut self, decimals: u32) -> Self {
        self.decimals = decimals;
        self
    }

    /// Render the digits as Persian `۰–۹`, whatever the application language.
    #[must_use]
    pub fn persian_digits(mut self) -> Self {
        self.persian_digits = Some(true);
        self
    }

    /// Render the digits as ASCII `0–9`, whatever the application language.
    #[must_use]
    pub fn latin_digits(mut self) -> Self {
        self.persian_digits = Some(false);
        self
    }

    /// The amount before formatting.
    #[must_use]
    pub fn amount(&self) -> &Decimal {
        &self.amount
    }

    /// The currency.
    #[must_use]
    pub fn currency(&self) -> Currency {
        self.currency
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let formatted = number_format(&self.amount, self.decimals, '.', ',');
        let persian = self.persian_digits.unwrap_or_else(locale::is_persian);
        let digits = if persian {
            to_persian_digits(&formatted)
        } else {
            formatted
        };
        write!(f, "{digits} {}", self.currency.label())
    }
}

impl Money {
    /// Formats the amount with its currency label.
    #[must_use]
    pub fn format(&self) -> String {
        self.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(text: &str) -> Decimal {
        text.parse().unwrap()
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(number_format(&amount("999"), 0, '.', ','), "999");
        assert_eq!(number_format(&amount("1000"), 0, '.', ','), "1,000");
        assert_eq!(number_format(&amount("1234567"), 0, '.', ','), "1,234,567");
    }

    #[test]
    fn keeps_sign_outside_the_grouping() {
        assert_eq!(number_format(&amount("-1234.5"), 2, '.', ','), "-1,234.50");
        assert_eq!(
            number_format(&amount("-1234567"), 0, '.', ','),
            "-1,234,567"
        );
    }

    #[test]
    fn rounds_half_away_from_zero_like_php() {
        assert_eq!(number_format(&amount("0.5"), 0, '.', ','), "1");
        assert_eq!(number_format(&amount("-0.5"), 0, '.', ','), "-1");
        assert_eq!(number_format(&amount("1.005"), 2, '.', ','), "1.01");
    }

    #[test]
    fn pads_missing_fraction_digits() {
        assert_eq!(number_format(&amount("12"), 2, '.', ','), "12.00");
        assert_eq!(number_format(&amount("12.3"), 3, '.', ','), "12.300");
    }

    #[test]
    fn money_defaults_to_toman_and_ascii_digits() {
        let money = Money::toman(amount("1234567"));
        assert_eq!(money.format(), "1,234,567 تومان");
        assert_eq!(money.persian_digits().format(), "۱,۲۳۴,۵۶۷ تومان");
    }

    #[test]
    fn rial_label_differs() {
        assert_eq!(Money::rial(amount("500000")).format(), "500,000 ریال");
    }

    #[test]
    fn an_explicit_digit_choice_beats_the_default() {
        let money = Money::toman(amount("1234")).latin_digits();
        assert_eq!(money.format(), "1,234 تومان");
        assert_eq!(money.persian_digits().format(), "۱,۲۳۴ تومان");
    }
}
