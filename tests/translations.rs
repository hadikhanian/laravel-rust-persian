//! The Persian catalog against the framework's own message list, and a real
//! application using it.

use std::collections::BTreeMap;

use serde_json::Value;

fn catalog() -> BTreeMap<String, Value> {
    let path = format!("{}/lang/fa.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn every_framework_message_has_a_persian_translation() {
    let catalog = catalog();

    for template in framework_http::validation::messages::TEMPLATES {
        let entry = catalog
            .get(*template)
            .unwrap_or_else(|| panic!("no Persian translation for: {template}"));
        let text = match entry {
            Value::String(text) => text.as_str(),
            _ => panic!("{template} should be a single Persian sentence"),
        };
        assert!(
            !text.trim().is_empty(),
            "{template} is translated to nothing"
        );
    }
}

#[test]
fn translations_keep_the_placeholders() {
    let catalog = catalog();

    for (english, persian) in &catalog {
        let Value::String(persian) = persian else {
            continue;
        };
        for placeholder in placeholders(english) {
            assert!(
                persian.contains(&placeholder),
                "{english} translates without {placeholder}"
            );
        }
    }
}

#[test]
fn the_framework_messages_read_in_persian() {
    laravel::testing::__run(async {
        let app = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .with_services(|services| {
                services.translations(laravel_rust_persian::translations());
            })
            .create();

        app.scope(async || {
            laravel::lang::set_locale("fa");

            assert_eq!(
                laravel::lang::get!("The :attribute field is required."),
                "فیلد :attribute الزامی است."
            );
            assert_eq!(
                laravel::lang::get!("The :attribute field must be a valid email address."),
                "فیلد :attribute باید یک ایمیل معتبر باشد."
            );
            assert_eq!(laravel::lang::get!("email"), "ایمیل");
            assert_eq!(
                laravel::lang::get!("The provided password is incorrect."),
                "رمز عبور واردشده نادرست است."
            );
            assert_eq!(
                laravel::lang::get!("Your login has expired. Please log in again."),
                "نشست ورود شما منقضی شده است. لطفاً دوباره وارد شوید."
            );
            assert_eq!(
                laravel::lang::get!("The provided two-factor authentication code was invalid."),
                "کد احراز هویت دو مرحله‌ای واردشده نامعتبر است."
            );
            assert_eq!(
                laravel::lang::get!(
                    "Too many login attempts. Please try again in :seconds seconds.",
                    seconds = 30
                ),
                "تلاش‌های ورود بیش از حد بود. لطفاً 30 ثانیه دیگر دوباره تلاش کنید."
            );
            assert_eq!(
                laravel::lang::choice!(
                    30,
                    "Too many attempts. Please try again in :seconds second.",
                    "Too many attempts. Please try again in :seconds seconds.",
                    seconds = 30
                ),
                "تلاش‌ها بیش از حد بود. لطفاً 30 ثانیه دیگر دوباره تلاش کنید."
            );
        })
        .await;
    });
}

#[test]
fn the_application_rewords_a_message_with_its_own_file() {
    let root = std::env::temp_dir().join(format!("laravel-rust-persian-{}", std::process::id()));
    let lang = root.join("lang");
    std::fs::create_dir_all(&lang).unwrap();
    std::fs::write(
        lang.join("fa.json"),
        r#"{"The :attribute field is required.": "این فیلد را پر کنید."}"#,
    )
    .unwrap();

    laravel::testing::__run(async {
        let app = laravel::Application::configure()
            .for_testing(&root)
            .with_services(|services| {
                services.translations(laravel_rust_persian::translations());
            })
            .create();

        app.scope(async || {
            laravel::lang::set_locale("fa");

            assert_eq!(
                laravel::lang::get!("The :attribute field is required."),
                "این فیلد را پر کنید.",
                "the application's file replaces the package's wording"
            );
            assert_eq!(
                laravel::lang::get!("The :attribute field must be a valid email address."),
                "فیلد :attribute باید یک ایمیل معتبر باشد.",
                "the package still translates what the application left alone"
            );
        })
        .await;
    });

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn another_language_still_gets_the_english_text() {
    laravel::testing::__run(async {
        let app = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .with_services(|services| {
                services.translations(laravel_rust_persian::translations());
            })
            .create();

        app.scope(async || {
            laravel::lang::set_locale("en");

            assert_eq!(
                laravel::lang::get!("The :attribute field is required."),
                "The :attribute field is required."
            );
        })
        .await;
    });
}

/// The `:name` placeholders a template fills in, such as `:attribute`.
fn placeholders(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(':') {
        rest = &rest[start + 1..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() {
            found.push(format!(":{name}"));
            rest = &rest[name.len()..];
        }
    }
    found
}
