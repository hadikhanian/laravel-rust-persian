//! Persian translations for the framework's own messages.

/// The Persian wording of the framework's validation, authentication and mail
/// messages.
///
/// The framework looks a translation up by the English text it would show, so
/// registering this file is enough to turn every built-in validation error,
/// password-reset mail and login message into Persian:
///
/// ```no_run
/// let app = laravel::Application::configure()
///     .with_services(|services| {
///         services.translations(laravel_rust_persian::translations());
///     })
///     .create();
/// ```
///
/// The application's own `lang/fa.json` replaces any entry it shares with this
/// file, so a project can reword a message without forking the package.
///
/// The translations cover the templates the framework ships with. A framework
/// release that rewords one of them leaves that message in English until this
/// package follows; `tests/translations.rs` compares the two lists, so the gap
/// fails the build instead of reaching users.
#[must_use]
pub fn translations() -> laravel::embed::Embedded {
    laravel::embed!("lang")
}
