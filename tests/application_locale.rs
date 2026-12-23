//! The application language reaches the defaults inside a real application.

use laravel::numeric::Decimal;
use laravel::time::civil;
use laravel_rust_persian::{JalaliDates, Money, locale};

#[test]
fn the_application_language_chooses_calendar_and_digits() {
    laravel::testing::__run(async {
        let app = laravel::Application::configure()
            .replace_env(laravel::config::Env::default())
            .create();

        app.scope(async || {
            let date = civil::Date::new(2024, 3, 20).unwrap();
            let price: Decimal = "1234567".parse().unwrap();

            laravel::lang::set_locale("fa");
            assert!(locale::is_persian());
            assert_eq!(date.format_localized("%Y/%m/%d"), "۱۴۰۳/۰۱/۰۱");
            assert_eq!(Money::toman(price.clone()).format(), "۱,۲۳۴,۵۶۷ تومان");

            laravel::lang::set_locale("en");
            assert!(!locale::is_persian());
            assert_eq!(date.format_localized("%Y/%m/%d"), "2024/03/20");
            assert_eq!(Money::toman(price).format(), "1,234,567 تومان");
        })
        .await;
    });
}
