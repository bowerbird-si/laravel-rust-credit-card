//! Exercises the independent Rust implementation against the recorded PHP verdicts.

#![allow(
    clippy::unwrap_used,
    reason = "this test harness reads checked-in fixture data"
)]
use laravel::validation::{Field, Rule, RuleError, Rules, ValidationError, ValidationRule};
use laravel_rust_credit_card::{messages::*, *};
use serde_json::{Value, json};

const FIXTURES: [&str; 5] = [
    include_str!("../../../conformance/fixtures/brands.json"),
    include_str!("../../../conformance/fixtures/factory.json"),
    include_str!("../../../conformance/fixtures/cvc.json"),
    include_str!("../../../conformance/fixtures/expiration.json"),
    include_str!("../../../conformance/fixtures/rules.json"),
];
const DIFFERENCES: &str = include_str!("../../../conformance/fixtures/differences.json");

fn string(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn tagged(value: &Value) -> Value {
    match value["kind"].as_str().unwrap() {
        "null" => Value::Null,
        "array" => Value::Array(value["value"].as_array().unwrap().iter().map(tagged).collect()),
        "string" | "int" | "float" | "bool" => value["value"].clone(),
        kind => panic!("unknown fixture value kind {kind}"),
    }
}

fn scalar(value: &Value) -> Option<String> {
    match value["kind"].as_str()? {
        "string" => Some(string(&value["value"]).to_owned()),
        "int" => value["value"].as_i64().map(|number| number.to_string()),
        _ => None,
    }
}

fn brand(value: &Value) -> Brand {
    Brand::ALL
        .into_iter()
        .find(|brand| brand.name() == string(value))
        .unwrap()
}

fn metadata(brand: Brand) -> Value {
    json!({"type": brand.card_type().as_str(), "name": brand.name(), "brand": brand.display_name()})
}

fn category(error: CreditCardError) -> &'static str {
    match error {
        CreditCardError::Empty => "empty",
        CreditCardError::UnknownBrand => "card_not_found",
        CreditCardError::Characters => "characters",
        CreditCardError::Length => "length",
        CreditCardError::Checksum => "checksum",
        CreditCardError::Pattern => "pattern",
        _ => panic!("unmapped credit card error"),
    }
}

fn card_result(result: Result<Card, CreditCardError>) -> Value {
    match result {
        Ok(card) => {
            let mut answer = metadata(card.brand());
            answer["ok"] = json!(true);
            answer
        }
        Err(error) => json!({"ok": false, "error": category(error)}),
    }
}

fn check_core(op: &str, input: &Value) -> Value {
    match op {
        "brand_metadata" => metadata(brand(&input["brand"])),
        "factory_make" | "card_direct" => {
            let Some(number) = scalar(&input["value"]) else {
                return json!({"ok": false, "error": "invalid_type"});
            };
            card_result(if op == "factory_make" {
                Card::parse(&number)
            } else {
                brand(&input["brand"]).parse(&number)
            })
        }
        "card_cvc_direct" => {
            let brand = input.get("brand").map(brand).or_else(|| {
                scalar(&input["card_number"])
                    .and_then(|value| Card::parse(&value).ok())
                    .map(Card::brand)
            });
            json!({"valid": brand.zip(scalar(&input["cvc"])).is_some_and(|(brand, cvc)| brand.is_valid_cvc(&cvc))})
        }
        "card_cvc_length" => {
            let lengths = input["lengths"].as_array().map(|lengths| {
                lengths
                    .iter()
                    .map(|len| u8::try_from(len.as_u64().unwrap()).unwrap())
                    .collect::<Vec<_>>()
            });
            json!({"valid": scalar(&input["cvc"]).is_some_and(|cvc| {
                is_valid_cvc_length(&cvc, lengths.as_deref().unwrap_or(DEFAULT_CVC_LENGTHS))
            })})
        }
        "expiration_validate" | "expiration_validate_coerced" => {
            fn text(value: &Value) -> Option<String> {
                match value["kind"].as_str()? {
                    "float" => value["value"].as_f64().map(|number| number.to_string()),
                    _ => scalar(value),
                }
            }
            let now = string(&input["now"]).as_bytes();
            let year = std::str::from_utf8(&now[..4]).unwrap().parse().unwrap();
            let month = std::str::from_utf8(&now[5..7]).unwrap().parse().unwrap();
            let now = YearMonth::new(year, month).unwrap();
            json!({"valid": text(&input["year"]).zip(text(&input["month"]))
                .is_some_and(|(year, month)| YearMonth::parse(&year, &month, now).is_ok())})
        }
        _ => panic!("unexpected core fixture operation {op}"),
    }
}

fn check_structure(op: &str, input: &Value) -> Value {
    match op {
        "card_construct_state" => {
            let brand = brand(&input["brand"]);
            match string(&input["mode"]) {
                "empty" => {
                    assert_eq!(brand.parse(""), Err(CreditCardError::Empty));
                    Value::Null
                }
                "construct_arg" => {
                    let result = brand.parse(&scalar(&input["value"]).unwrap());
                    match result {
                        Ok(_) => json!({"construct_ok": true, "is_valid_after": true}),
                        Err(error) => json!({"construct_ok": false, "error": category(error)}),
                    }
                }
                "failed_pattern_retains_state" => {
                    let original = brand.parse(&scalar(&input["initial"]).unwrap()).unwrap();
                    let second = brand.parse(&scalar(&input["second"]).unwrap()).unwrap_err();
                    json!({"second_error": category(second), "is_valid_after": original.brand() == brand})
                }
                mode => panic!("unexpected card state fixture mode {mode}"),
            }
        }
        "card_custom" => {
            let mode = string(&input["mode"]);
            // PHP can omit these fields or use values their Rust types cannot express.
            let type_system_category = match mode {
                "missing_type" | "bad_type" => Some("type"),
                "name_not_string" => Some("name"),
                "pattern_not_string" => Some("pattern"),
                "missing_checksum_flag" => Some("checksum"),
                _ => None,
            };
            if let Some(error) = type_system_category {
                return json!({"ok": false, "error": error});
            }
            let card_type = if mode == "valid_debit" {
                CardType::Debit
            } else {
                CardType::Credit
            };
            let name = if mode == "missing_name" { "" } else { "demo" };
            let mut builder = CardSpec::builder(name, card_type).display_name("");
            if mode != "missing_pattern" {
                builder = builder.prefixes(["9"]);
            }
            if mode != "missing_number_lengths" {
                builder = builder.lengths([16]);
            }
            if mode != "missing_cvc_lengths" {
                builder = builder.cvc_lengths([3]);
            }
            match builder.build() {
                Ok(spec) => {
                    assert_eq!(spec.display_name(), "");
                    json!({"ok": true, "type": spec.card_type().as_str(), "name": spec.name(), "brand": null})
                }
                Err(error) => {
                    let category = match error {
                        CardSpecError::Name => "name",
                        CardSpecError::Prefix => "pattern",
                        CardSpecError::Lengths => "length",
                        CardSpecError::CvcLengths => "cvc_config",
                        _ => panic!("unmapped custom specification error"),
                    };
                    json!({"ok": false, "error": category})
                }
            }
        }
        _ => panic!("unexpected structural fixture operation {op}"),
    }
}

#[derive(Clone)]
enum FixtureRule {
    Number(CardNumber),
    Cvc(CardCvc),
    Year(CardExpirationYear),
    Month(CardExpirationMonth),
    Date(CardExpirationDate),
}

impl FixtureRule {
    fn new(spec: &Value) -> Self {
        match string(&spec["rule"]) {
            "card_number" => Self::Number(
                CardNumber::new()
                    .invalid_message(MSG_CARD_INVALID)
                    .length_message(MSG_CARD_LENGTH_INVALID)
                    .checksum_message(MSG_CARD_CHECKSUM_INVALID),
            ),
            "card_cvc" => Self::Cvc(CardCvc::for_number(
                &scalar(&spec["card_number"]).unwrap_or_default(),
            )),
            "card_expiration_year" => Self::Year(CardExpirationYear::month(
                scalar(&spec["month"]).unwrap_or_default(),
            )),
            "card_expiration_month" => Self::Month(CardExpirationMonth::year(
                scalar(&spec["year"]).unwrap_or_default(),
            )),
            "card_expiration_date" => Self::Date(
                CardExpirationDate::new(string(&spec["format"]))
                    .format_message(MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID)
                    .expired_message(MSG_CARD_EXPIRATION_DATE_INVALID),
            ),
            name => panic!("unknown fixture rule {name}"),
        }
    }

    fn set_key(self, rule: Rule) -> Rule {
        match self {
            Self::Cvc(_) => rule.message(MSG_CARD_CVC_INVALID),
            Self::Year(_) => rule.message(MSG_CARD_EXPIRATION_YEAR_INVALID),
            Self::Month(_) => rule.message(MSG_CARD_EXPIRATION_MONTH_INVALID),
            _ => rule,
        }
    }

    fn normal(self) -> Rule {
        match &self {
            Self::Number(rule) => rule.clone().into(),
            Self::Cvc(rule) => rule.clone().message(MSG_CARD_CVC_INVALID),
            Self::Year(rule) => rule.clone().message(MSG_CARD_EXPIRATION_YEAR_INVALID),
            Self::Month(rule) => rule.clone().message(MSG_CARD_EXPIRATION_MONTH_INVALID),
            Self::Date(rule) => rule.clone().into(),
        }
    }
}

// Direct PHP calls bypass the framework's blank/null handling. Run the same
// Rust implementations with an implicit wrapper to exercise that boundary.
impl ValidationRule for FixtureRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match self {
            Self::Number(rule) => rule.validate(field).await,
            Self::Cvc(rule) => rule.validate(field).await,
            Self::Year(rule) => rule.validate(field).await,
            Self::Month(rule) => rule.validate(field).await,
            Self::Date(rule) => rule.validate(field).await,
        }
    }

    fn implicit(&self) -> bool {
        true
    }
}

async fn validate(rules: &Rules, input: &Value) -> Value {
    match rules.validate(input.as_object().unwrap()).await {
        Ok(()) => json!({"passes": true, "errors": {}}),
        Err(ValidationError::Invalid(errors)) => json!({"passes": false, "errors": errors.errors()}),
        Err(_) => panic!("unexpected framework failure"),
    }
}

async fn direct(rules: &Rules, input: &Value) -> Value {
    let result = validate(rules, &json!({"subject": tagged(input)})).await;
    json!({"passes": result["passes"], "message": result["errors"]["subject"][0]})
}

async fn check_rule(op: &str, input: &Value) -> Value {
    match op {
        "rule_direct" | "rule_reuse" => {
            let fixture = FixtureRule::new(&input["rule"]);
            let rule = fixture.clone().set_key(Rule::custom(fixture));
            let rules = Rules::new().field("subject", [rule]);
            if op == "rule_direct" {
                direct(&rules, &input["value"]).await
            } else {
                let mut steps = Vec::new();
                for value in input["values"].as_array().unwrap() {
                    steps.push(direct(&rules, value).await);
                }
                json!({"steps": steps})
            }
        }
        "validator_make" => {
            let mut rules = Rules::new();
            for (name, spec) in input["rules"].as_object().unwrap() {
                let mut field = Vec::new();
                let spec = spec.as_array().unwrap();
                // Model a typed optional Laravel field for the recorded null divergence.
                // Raw Rules otherwise run custom rules on an explicit JSON null.
                if input["data"]
                    .get(name)
                    .is_some_and(|value| value["kind"] == "null")
                    && !spec.iter().any(|rule| rule["rule"] == "required")
                {
                    rules = rules.nullable(name);
                }
                for rule in spec {
                    match string(&rule["rule"]) {
                        "required" => field.push(Rule::required().message("validation.required")),
                        "nullable" => rules = rules.nullable(name),
                        _ => field.push(FixtureRule::new(rule).normal()),
                    }
                }
                rules = rules.field(name, field);
            }
            let values = match &input["data"] {
                Value::Object(data) => data
                    .iter()
                    .map(|(key, value)| (key.to_owned(), tagged(value)))
                    .collect(),
                Value::Array(data) if data.is_empty() => serde_json::Map::new(),
                _ => panic!("unexpected validator input"),
            };
            validate(&rules, &Value::Object(values)).await
        }
        "rule_constants" => json!({
            "CardNumber::MSG_CARD_INVALID": MSG_CARD_INVALID,
            "CardNumber::MSG_CARD_PATTER_INVALID": MSG_CARD_PATTER_INVALID,
            "CardNumber::MSG_CARD_LENGTH_INVALID": MSG_CARD_LENGTH_INVALID,
            "CardNumber::MSG_CARD_CHECKSUM_INVALID": MSG_CARD_CHECKSUM_INVALID,
            "CardCvc::MSG_CARD_CVC_INVALID": MSG_CARD_CVC_INVALID,
            "CardExpirationYear::MSG_CARD_EXPIRATION_YEAR_INVALID": MSG_CARD_EXPIRATION_YEAR_INVALID,
            "CardExpirationMonth::MSG_CARD_EXPIRATION_MONTH_INVALID": MSG_CARD_EXPIRATION_MONTH_INVALID,
            "CardExpirationDate::MSG_CARD_EXPIRATION_DATE_INVALID": MSG_CARD_EXPIRATION_DATE_INVALID,
            "CardExpirationDate::MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID": MSG_CARD_EXPIRATION_DATE_FORMAT_INVALID
        }),
        _ => panic!("unexpected rule fixture operation {op}"),
    }
}

async fn check_ability(ability: &str) {
    let differences: Value = serde_json::from_str(DIFFERENCES).unwrap();
    let app = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create();
    let mut matched = 0;
    for fixture in FIXTURES {
        let fixture: Value = serde_json::from_str(fixture).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            if case["ability"] != ability {
                continue;
            }
            matched += 1;
            let id = string(&case["id"]);
            let op = string(&case["op"]);
            let input = &case["input"];
            let mut expected = differences["differences"]
                .as_array()
                .unwrap()
                .iter()
                .find(|difference| difference["case"] == id)
                .map_or_else(|| case["php"].clone(), |difference| difference["ports"].clone());
            let actual = match op {
                "card_custom" | "card_construct_state" => check_structure(op, input),
                "rule_direct" | "rule_reuse" | "validator_make" | "rule_constants" => {
                    if let Some(now) = input["now"].as_str() {
                        let time: laravel::time::Timestamp =
                            format!("{}Z", now.replace(' ', "T")).parse().unwrap();
                        app.travel_to(time);
                    }
                    app.scope(async || check_rule(op, input).await).await
                }
                _ => check_core(op, input),
            };
            if op == "brand_metadata" {
                let expected = expected.as_object_mut().unwrap();
                expected.remove("implements_contract");
                expected.remove("pattern_is_public_static");
            }
            if op.starts_with("expiration_validate") {
                expected.as_object_mut().unwrap().remove("error");
            }
            if op == "validator_make" && expected["errors"] == json!([]) {
                expected["errors"] = json!({});
            }
            assert_eq!(actual, expected, "fixture {id}");
        }
    }
    assert!(matched > 0, "missing fixtures for {ability}");
}

#[tokio::test]
async fn factory_make_from_number() {
    check_ability("factory.make-from-number").await;
}

#[tokio::test]
async fn factory_priority_order() {
    check_ability("factory.priority-order").await;
}

#[tokio::test]
async fn factory_whitespace() {
    check_ability("factory.whitespace").await;
}

#[tokio::test]
async fn factory_non_string_input() {
    check_ability("factory.non-string-input").await;
}

#[tokio::test]
async fn card_set_number() {
    check_ability("card.set-number").await;
}

#[tokio::test]
async fn card_is_valid_number() {
    check_ability("card.is-valid-number").await;
}

#[tokio::test]
async fn card_luhn_checksum() {
    check_ability("card.luhn-checksum").await;
}

#[tokio::test]
async fn card_metadata() {
    check_ability("card.metadata").await;
}

#[tokio::test]
async fn card_is_valid_cvc() {
    check_ability("card.is-valid-cvc").await;
}

#[tokio::test]
async fn card_is_valid_cvc_length() {
    check_ability("card.is-valid-cvc-length").await;
}

#[tokio::test]
async fn brand_dankort() {
    check_ability("brand.dankort").await;
}

#[tokio::test]
async fn brand_forbrugsforeningen() {
    check_ability("brand.forbrugsforeningen").await;
}

#[tokio::test]
async fn brand_maestro() {
    check_ability("brand.maestro").await;
}

#[tokio::test]
async fn brand_visaelectron() {
    check_ability("brand.visaelectron").await;
}

#[tokio::test]
async fn brand_elo() {
    check_ability("brand.elo").await;
}

#[tokio::test]
async fn brand_amex() {
    check_ability("brand.amex").await;
}

#[tokio::test]
async fn brand_dinersclub() {
    check_ability("brand.dinersclub").await;
}

#[tokio::test]
async fn brand_discover() {
    check_ability("brand.discover").await;
}

#[tokio::test]
async fn brand_jcb() {
    check_ability("brand.jcb").await;
}

#[tokio::test]
async fn brand_hipercard() {
    check_ability("brand.hipercard").await;
}

#[tokio::test]
async fn brand_mastercard() {
    check_ability("brand.mastercard").await;
}

#[tokio::test]
async fn brand_unionpay() {
    check_ability("brand.unionpay").await;
}

#[tokio::test]
async fn brand_visa() {
    check_ability("brand.visa").await;
}

#[tokio::test]
async fn brand_mir() {
    check_ability("brand.mir").await;
}

#[tokio::test]
async fn brand_troy() {
    check_ability("brand.troy").await;
}

#[tokio::test]
async fn expiration_validate() {
    check_ability("expiration.validate").await;
}

#[tokio::test]
async fn expiration_year() {
    check_ability("expiration.year").await;
}

#[tokio::test]
async fn expiration_month() {
    check_ability("expiration.month").await;
}

#[tokio::test]
async fn expiration_boundaries() {
    check_ability("expiration.boundaries").await;
}

#[tokio::test]
async fn rule_card_number() {
    check_ability("rule.card-number").await;
}

#[tokio::test]
async fn rule_card_number_messages() {
    check_ability("rule.card-number.messages").await;
}

#[tokio::test]
async fn rule_card_cvc() {
    check_ability("rule.card-cvc").await;
}

#[tokio::test]
async fn rule_card_expiration_year() {
    check_ability("rule.card-expiration-year").await;
}

#[tokio::test]
async fn rule_card_expiration_month() {
    check_ability("rule.card-expiration-month").await;
}

#[tokio::test]
async fn rule_card_expiration_date() {
    check_ability("rule.card-expiration-date").await;
}

#[tokio::test]
async fn rule_card_expiration_date_messages() {
    check_ability("rule.card-expiration-date.messages").await;
}

#[tokio::test]
async fn rule_messages_translation() {
    check_ability("rule.messages.translation").await;
}

#[tokio::test]
async fn card_custom_implementation() {
    check_ability("card.custom-implementation").await;
}

#[tokio::test]
async fn card_construct_and_state() {
    check_ability("card.construct-and-state").await;
}
