#![no_main]

use laravel_rust_credit_card_core::{Brand, Card, CardSpec, CardType, passes_luhn};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    if let Ok(card) = Card::parse(input) {
        assert_eq!(card.brand().parse(input), Ok(card));
    }
    for brand in Brand::ALL {
        let _ = brand.parse(input);
    }
    let _ = passes_luhn(input);
    let custom = CardSpec::builder("example", CardType::Credit)
        .prefixes(["99"])
        .lengths([16])
        .cvc_lengths([3])
        .build()
        .unwrap();
    let _ = custom.validate(input);
});
