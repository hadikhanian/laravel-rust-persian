//! The application language, so defaults follow it instead of being assumed.

use laravel::context::Context;

/// The language of the current request, command, or job: the one
/// `laravel::lang::set_locale` chose, else `APP_LOCALE`, else
/// `APP_FALLBACK_LOCALE`.
///
/// `None` outside the application, as in a plain unit test. Callers then keep
/// their own default rather than guessing.
#[must_use]
pub fn current() -> Option<String> {
    // The framework's locale helpers panic outside the application; this check
    // is what keeps the function total.
    Context::current()?;
    let fallback = laravel::config().app.fallback_locale.clone();
    let locale = laravel::lang::locale();
    Some(match locale.trim().is_empty() {
        true => fallback,
        false => locale,
    })
}

/// Whether the application speaks Persian.
#[must_use]
pub fn is_persian() -> bool {
    current().is_some_and(|locale| is_persian_tag(&locale))
}

/// Whether a language tag names Persian: `fa`, `fa_IR`, or `fa-IR`.
#[must_use]
pub fn is_persian_tag(tag: &str) -> bool {
    tag.split(['_', '-'])
        .next()
        .is_some_and(|primary| primary.eq_ignore_ascii_case("fa"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_persian_tags() {
        for tag in ["fa", "Fa", "fa_IR", "fa-IR", "fa_ir"] {
            assert!(is_persian_tag(tag), "{tag}");
        }
    }

    #[test]
    fn rejects_other_languages() {
        for tag in ["en", "en_US", "ar", "ar_SA", "ps", "farsi", ""] {
            assert!(!is_persian_tag(tag), "{tag}");
        }
    }

    #[test]
    fn outside_an_application_the_locale_is_unknown() {
        assert_eq!(current(), None);
        assert!(!is_persian());
    }
}
