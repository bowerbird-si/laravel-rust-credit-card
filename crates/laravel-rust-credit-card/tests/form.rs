//! Exercises the browser and JSON validation response paths.

use laravel::{Application, http::Request, testing::MakesHttpRequests};
use laravel_rust_credit_card::{CardCvc, CardNumber};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct CardForm {
    #[validate(required, CardNumber::new())]
    card_number: String,
    #[validate(required, CardCvc::for_field("card_number"))]
    cvc: String,
    title: String,
}

async fn validate(request: Request) -> laravel::Result<()> {
    request.validate::<CardForm>().await?;
    Ok(())
}

#[tokio::test]
async fn failed_form_redirect_keeps_card_fields_out_of_old_input() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("SESSION_DRIVER", "cookie")])
        .with_errors(|errors, _| {
            errors.dont_flash(["card_number", "cvc"]);
        })
        .with_routing(|routes, _| {
            routes.web(|route| {
                route.get("/checkout", || async {});
                route.post("/checkout", validate);
            });
        })
        .create();

    let data = json!({"card_number": "4100000000000000", "cvc": "12x", "title": "keep me"});
    let page = app.get("/checkout").await;
    let failed = app
        .post("/checkout")
        .with_cookies_from(&page)
        .form(data.clone())
        .await;
    failed
        .assert_redirect_to("/checkout")
        .assert_invalid(&["card_number", "cvc"])
        .assert_session_has_input("title", "keep me")
        .assert_session_missing_input("card_number")
        .assert_session_missing_input("cvc");

    let response = app.post("/checkout").json(data).await;
    response
        .assert_status(422)
        .assert_invalid(&["card_number", "cvc"]);
    let messages = response.json().to_string();
    assert!(!messages.contains("4100000000000000"));
    assert!(!messages.contains("12x"));
}

#[laravel::input]
#[validate(anyone)]
struct OptionalCard {
    #[validate(CardNumber::new())]
    card_number: Option<String>,

    #[validate(CardCvc::for_number("4111000000000008"))]
    cvc: Option<String>,

    #[validate(laravel_rust_credit_card::CardExpirationDate::new("m/y"))]
    expiration_date: Option<String>,
}

async fn validate_optional(request: Request) -> laravel::Result<()> {
    request.validate::<OptionalCard>().await?;
    Ok(())
}

#[tokio::test]
async fn optional_card_fields_skip_explicit_null() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routes, _| {
            routes.routes(|route| {
                route.post("/checkout", validate_optional);
            });
        })
        .create();
    app.post("/checkout")
        .json(json!({"card_number": null, "cvc": null, "expiration_date": null}))
        .await
        .assert_ok();
}

#[laravel::input]
#[validate(anyone)]
struct Checkout {
    cards: Vec<PaymentDetails>,
}

#[laravel::input]
#[validate(anyone)]
struct PaymentDetails {
    #[validate(required, CardNumber::new())]
    number: String,
    #[validate(required, CardCvc::for_field("number"))]
    cvc: String,
    #[validate(required, laravel_rust_credit_card::CardExpirationYear::month_field("month"))]
    year: String,
    #[validate(required, laravel_rust_credit_card::CardExpirationMonth::year_field("year"))]
    month: String,
}

async fn validate_checkout(request: Request) -> laravel::Result<()> {
    request.validate::<Checkout>().await?;
    Ok(())
}

#[tokio::test]
async fn sibling_rules_resolve_within_each_card_in_a_list() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routes, _| {
            routes.routes(|route| {
                route.post("/checkout", validate_checkout);
            });
        })
        .create();
    let now: laravel::time::Timestamp = "2026-10-28T12:00:00Z".parse().unwrap();
    app.travel_to(now);
    let response = app
        .post("/checkout")
        .json(json!({
            "cards": [
                {"number": "4111000000000008", "cvc": "012", "year": "26", "month": "10"},
                {"number": "370000000000002", "cvc": "012", "year": "26", "month": "09"}
            ]
        }))
        .await;
    response.assert_status(422);
    let errors = response.json();
    let fields = errors["errors"].as_object().unwrap();
    assert_eq!(fields.len(), 3);
    for field in ["cards.1.cvc", "cards.1.year", "cards.1.month"] {
        assert!(fields.contains_key(field), "missing validation error for {field}");
    }
}

#[test]
fn rule_debug_omits_sensitive_constructor_arguments() {
    let candidate = "4111000000000008";
    let cvc = CardCvc::for_number(candidate);
    let number = CardNumber::new().invalid_message(candidate);
    assert!(!format!("{cvc:?} {number:?}").contains(candidate));
}

#[tokio::test]
async fn failed_browser_card_list_keeps_the_entire_collection_out_of_old_input() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("SESSION_DRIVER", "cookie")])
        .with_errors(|errors, _| {
            errors.dont_flash(["cards"]);
        })
        .with_routing(|routes, _| {
            routes.web(|route| {
                route.get("/checkout", || async {});
                route.post("/checkout", validate_checkout);
            });
        })
        .create();
    let now: laravel::time::Timestamp = "2026-10-28T12:00:00Z".parse().unwrap();
    app.travel_to(now);
    let page = app.get("/checkout").await;
    let response = app
        .post("/checkout")
        .with_cookies_from(&page)
        .form([
            ("cards[0][number]", "4111000000000008"),
            ("cards[0][cvc]", "012"),
            ("cards[0][year]", "26"),
            ("cards[0][month]", "10"),
            ("cards[1][number]", "370000000000002"),
            ("cards[1][cvc]", "012"),
            ("cards[1][year]", "26"),
            ("cards[1][month]", "10"),
            ("title", "keep me"),
        ])
        .await;
    response
        .assert_redirect_to("/checkout")
        .assert_invalid(&["cards.1.cvc"])
        .assert_session_has_input("title", "keep me")
        .assert_session_missing_input("cards");
}
