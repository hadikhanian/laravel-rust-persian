//! Persian digits and text normalization.
//!
//! Input arrives from keyboards that produce Persian (۰–۹) or Arabic-Indic
//! (٠–٩) digits, and from layouts that type Arabic letters for Persian ones.
//! Normalize every user-facing string before parsing it; convert to Persian
//! digits only when rendering.

/// Converts Persian `۰–۹` and Arabic-Indic `٠–٩` digits to ASCII `0–9`.
///
/// ```
/// use laravel_rust_persian::to_latin_digits;
/// assert_eq!(to_latin_digits("۱۴۰۳/۰۱/۰۱"), "1403/01/01");
/// assert_eq!(to_latin_digits("١٢٣"), "123");
/// ```
#[must_use]
pub fn to_latin_digits(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            other => other,
        })
        .collect()
}

/// Converts ASCII `0–9` to Persian digits `۰–۹`.
///
/// ```
/// use laravel_rust_persian::to_persian_digits;
/// assert_eq!(to_persian_digits("1403"), "۱۴۰۳");
/// ```
#[must_use]
pub fn to_persian_digits(input: &str) -> String {
    jalali_calendar::digits::to_persian(input)
}

/// Normalizes Persian input taken from any keyboard, before parsing it.
///
/// Arabic letters map to their Persian forms, both digit sets become ASCII,
/// and tashkeel and tatweel are dropped. The half-space (ZWNJ) is preserved:
/// it changes meaning.
///
/// ```
/// use laravel_rust_persian::normalize_input;
/// assert_eq!(normalize_input("كتاب ي ۱۲۳"), "کتاب ی 123");
/// ```
#[must_use]
pub fn normalize_input(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        let mapped = match c {
            // Arabic letters that Persian spells differently.
            '\u{064A}' => '\u{06CC}',              // ي -> ی
            '\u{0643}' => '\u{06A9}',              // ك -> ک
            '\u{0629}' => '\u{0647}',              // ة -> ه
            '\u{0623}' | '\u{0625}' => '\u{0627}', // أ, إ -> ا
            '\u{0624}' => '\u{0648}',              // ؤ -> و
            // Tashkeel, superscript alef and tatweel carry no meaning in input.
            '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}' => continue,
            other => other,
        };
        out.push(mapped);
    }
    to_latin_digits(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin_digits_from_both_sets() {
        assert_eq!(to_latin_digits("۰۱۲۳۴۵۶۷۸۹"), "0123456789");
        assert_eq!(to_latin_digits("٠١٢٣٤٥٦٧٨٩"), "0123456789");
    }

    #[test]
    fn persian_digits_round_trip() {
        assert_eq!(
            to_latin_digits(&to_persian_digits("2024-03-20")),
            "2024-03-20"
        );
    }

    #[test]
    fn macos_keyboard_numbers_become_latin() {
        assert_eq!(normalize_input("۱۴۰۳/۰۱/۰۱"), "1403/01/01");
        assert_eq!(normalize_input("١٢٣٤"), "1234");
    }

    #[test]
    fn arabic_letters_become_persian() {
        assert_eq!(normalize_input("كتاب"), "کتاب");
        assert_eq!(normalize_input("ي"), "ی");
        assert_eq!(normalize_input("مسئله"), "مسئله"); // hamza on yeh is kept
    }

    #[test]
    fn tashkeel_and_tatweel_are_dropped() {
        assert_eq!(normalize_input("مَدرَسه"), "مدرسه");
        assert_eq!(normalize_input("ســـلام"), "سلام");
    }

    #[test]
    fn half_space_survives() {
        assert_eq!(normalize_input("می\u{200C}رود"), "می\u{200C}رود");
    }
}
