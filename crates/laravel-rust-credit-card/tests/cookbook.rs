//! Verified recipes from `docs/cookbook.md`.

use laravel::{Application, http::Request, testing::MakesHttpRequests};
use laravel_rust_credit_card::{
    Brand, Card, CardCvc, CardExpirationDate, CardNumber, CardSpec, CardType, CreditCardError,
    ExpirationFormat, YearMonth,
};
use serde_json::json;

#[test]
fn recipe_grouped_pan_brand_spec_and_expiration() {
    let card = Card::parse("4111 0000 0000 0008").unwrap();
    assert_eq!(card.brand(), Brand::Visa);
    assert_eq!(card.brand().card_type(), CardType::Credit);
    assert!(card.is_valid_cvc("012"));
    assert!(!card.is_valid_cvc("0123"));

    let visa = Brand::Visa.parse("4111 0000 0000 0008").unwrap();
    assert_eq!(visa.brand(), Brand::Visa);
    let wrong = Brand::Visa.parse("3782 8224 6310 005");
    assert!(matches!(
        wrong,
        Err(CreditCardError::Length | CreditCardError::Pattern)
    ));

    let fleet = CardSpec::builder("acme_fleet", CardType::Credit)
        .display_name("Acme Fleet")
        .prefixes(["9012"])
        .lengths([16])
        .cvc_lengths([3])
        .luhn(false)
        .build()
        .unwrap();
    fleet.validate("9012 0000 0000 1234").unwrap();
    assert!(fleet.is_valid_cvc("999"));

    let now = YearMonth::new(2026, 12).unwrap();
    assert_eq!(
        YearMonth::parse("2026", "12", now).unwrap(),
        YearMonth::new(2026, 12).unwrap()
    );
    assert!(YearMonth::parse("2026", "11", now).is_err());

    let fmt = ExpirationFormat::new("m/y").unwrap();
    assert_eq!(
        fmt.parse("12/26", now).unwrap(),
        YearMonth::new(2026, 12).unwrap()
    );
    assert!(fmt.parse("01/70", now).is_err());
}

#[laravel::input]
#[validate(anyone)]
struct CheckoutForm {
    #[validate(
        required,
        CardNumber::new()
            .checksum_message("Check the card number digits.")
            .length_message("Card number length is invalid.")
    )]
    card_number: String,

    #[validate(required, CardCvc::for_field("card_number"))]
    cvc: String,

    #[validate(
        required,
        CardExpirationDate::new("m/y")
            .format_message("Use MM/YY.")
            .expired_message("This card has expired.")
    )]
    expiration: String,

    cardholder: String,
}

async fn submit(request: Request) -> laravel::Result<()> {
    request.validate::<CheckoutForm>().await?;
    Ok(())
}

#[tokio::test]
async fn recipe_laravel_checkout_with_dont_flash() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("SESSION_DRIVER", "cookie")])
        .with_errors(|errors, _| {
            errors.dont_flash(["card_number", "cvc"]);
        })
        .with_routing(|routes, _| {
            routes.web(|route| {
                route.get("/checkout", || async {});
                route.post("/checkout", submit);
            });
        })
        .create();

    let page = app.get("/checkout").await;
    let failed = app
        .post("/checkout")
        .with_cookies_from(&page)
        .form(json!({
            "card_number": "4111 0000 0000 0001",
            "cvc": "123",
            "expiration": "bad",
            "cardholder": "Ada"
        }))
        .await;

    failed
        .assert_redirect_to("/checkout")
        .assert_invalid(&["card_number", "expiration"])
        .assert_session_has_input("cardholder", "Ada")
        .assert_session_missing_input("card_number")
        .assert_session_missing_input("cvc");
}
