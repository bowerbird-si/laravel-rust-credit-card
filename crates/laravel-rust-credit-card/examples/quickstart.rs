//! Card rules on a Laravel form request.

use laravel_rust_credit_card::{CardCvc, CardExpirationDate, CardNumber};

#[laravel::input]
#[validate(anyone)]
struct Checkout {
    #[validate(required, CardNumber::new())]
    card_number: String,

    #[validate(required, CardCvc::for_field("card_number"))]
    cvc: String,

    #[validate(required, CardExpirationDate::new("m/y"))]
    expiration: String,
}

fn main() {}
