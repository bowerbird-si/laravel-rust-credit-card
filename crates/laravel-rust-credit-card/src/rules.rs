use std::fmt;

use laravel::validation::{Field, InputValue, Rule, RuleError, ValidationRule};

use crate::{Brand, Card, CreditCardError, ExpirationError, ExpirationFormat, YearMonth};

fn text(value: Option<&InputValue>) -> Option<&str> {
    let value = value?;
    if let Some(text) = value.as_str() {
        Some(text)
    } else if let Some(number) = value.as_number()
        && number.as_i64().is_some()
    {
        Some(number.as_str())
    } else {
        None
    }
}

fn today() -> Result<YearMonth, ExpirationError> {
    let date = laravel::time::today();
    let year = u16::try_from(date.year()).map_err(|_| ExpirationError::Year)?;
    let month = u8::try_from(date.month()).map_err(|_| ExpirationError::Month)?;
    YearMonth::new(year, month)
}

macro_rules! as_rule {
    ($rule:ident) => {
        impl $rule {
            /// Overrides the message for every failure of this rule.
            pub fn message(self, message: impl Into<String>) -> Rule {
                Rule::from(self).message(message)
            }
        }

        impl From<$rule> for Rule {
            fn from(rule: $rule) -> Self {
                Self::custom(rule)
            }
        }

        impl fmt::Debug for $rule {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($rule)).finish_non_exhaustive()
            }
        }
    };
}

macro_rules! message_builder {
    ($(#[$doc:meta])* $name:ident, $field:ident) => {
        $(#[$doc])*
        #[must_use]
        pub fn $name(mut self, message: impl Into<String>) -> Self {
            self.$field = Some(message.into());
            self
        }
    };
}

/// Validates a PAN like PHP's `CardNumber`.
#[derive(Clone, Default)]
pub struct CardNumber {
    invalid: Option<String>,
    length: Option<String>,
    checksum: Option<String>,
}

impl CardNumber {
    /// Creates a card number rule with the default messages.
    pub fn new() -> Self {
        Self::default()
    }

    message_builder!(
        /// Overrides the message for an invalid card number.
        invalid_message,
        invalid
    );
    message_builder!(
        /// Overrides the message for an invalid digit count.
        length_message,
        length
    );
    message_builder!(
        /// Overrides the message for a failed checksum.
        checksum_message,
        checksum
    );
}

as_rule!(CardNumber);

impl ValidationRule for CardNumber {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let card = text(field.value)
            .ok_or(CreditCardError::Characters)
            .and_then(Card::parse);
        let message = match card {
            Ok(_) => return Ok(()),
            Err(CreditCardError::Length) => self
                .length
                .as_deref()
                .unwrap_or("The :attribute is not a valid card number length."),
            Err(CreditCardError::Checksum) => self
                .checksum
                .as_deref()
                .unwrap_or("The :attribute is not a valid card number (checksum)."),
            Err(_) => self
                .invalid
                .as_deref()
                .unwrap_or("The :attribute is not a valid card number."),
        };
        Err(field.reject(message))
    }
}

/// Validates a card's security code like PHP's `CardCvc`.
#[derive(Clone)]
pub struct CardCvc(CvcSource);

#[derive(Clone)]
enum CvcSource {
    Sibling(String),
    Fixed(Option<Brand>),
}

impl CardCvc {
    /// Resolves the card number from a sibling field at validation time.
    pub fn for_field(field: impl Into<String>) -> Self {
        Self(CvcSource::Sibling(field.into()))
    }

    /// Checks the number immediately and retains only its brand on success.
    pub fn for_number(number: &str) -> Self {
        Self(CvcSource::Fixed(Card::parse(number).ok().map(Card::brand)))
    }

    /// Uses an already known card brand.
    pub fn for_brand(brand: Brand) -> Self {
        Self(CvcSource::Fixed(Some(brand)))
    }

    /// Uses the brand of an already validated card.
    pub fn for_card(card: Card) -> Self {
        Self::for_brand(card.brand())
    }
}

as_rule!(CardCvc);

impl ValidationRule for CardCvc {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let brand = match &self.0 {
            CvcSource::Fixed(brand) => *brand,
            CvcSource::Sibling(name) => text(field.get(name))
                .and_then(|number| Card::parse(number).ok())
                .map(Card::brand),
        };
        if brand
            .zip(text(field.value))
            .is_some_and(|(brand, cvc)| brand.is_valid_cvc(cvc))
        {
            return Ok(());
        }
        Err(field.reject("The :attribute is not a valid security code."))
    }
}

#[derive(Clone)]
enum DateSource {
    Field(String),
    Text(String),
}

impl DateSource {
    fn get<'a>(&'a self, field: &'a Field<'_>) -> Option<&'a str> {
        match self {
            Self::Field(name) => text(field.get(name)),
            Self::Text(value) => Some(value),
        }
    }
}

fn check_split(year: Option<&str>, month: Option<&str>) -> bool {
    year.zip(month)
        .is_some_and(|(year, month)| today().and_then(|now| YearMonth::parse(year, month, now)).is_ok())
}

/// Validates a year with its paired month, like PHP's `CardExpirationYear`.
#[derive(Clone)]
pub struct CardExpirationYear(DateSource);

impl CardExpirationYear {
    /// Pairs the year with a month stored in a sibling input field.
    pub fn month_field(name: impl Into<String>) -> Self {
        Self(DateSource::Field(name.into()))
    }

    /// Pairs the year with an explicit month string, such as `"12"`.
    pub fn month(value: impl Into<String>) -> Self {
        Self(DateSource::Text(value.into()))
    }

    /// Pairs the year with an explicit integer month, such as `12`.
    pub fn month_number(value: i64) -> Self {
        Self::month(value.to_string())
    }
}

as_rule!(CardExpirationYear);

impl ValidationRule for CardExpirationYear {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if check_split(text(field.value), self.0.get(field)) {
            return Ok(());
        }
        Err(field.reject("The :attribute is not a valid expiration year."))
    }
}

/// Validates a month with its paired year, like PHP's `CardExpirationMonth`.
#[derive(Clone)]
pub struct CardExpirationMonth(DateSource);

impl CardExpirationMonth {
    /// Pairs the month with a year stored in a sibling input field.
    pub fn year_field(name: impl Into<String>) -> Self {
        Self(DateSource::Field(name.into()))
    }

    /// Pairs the month with an explicit year string, such as `"2030"`.
    pub fn year(value: impl Into<String>) -> Self {
        Self(DateSource::Text(value.into()))
    }

    /// Pairs the month with an explicit integer year, such as `2030`.
    pub fn year_number(value: i64) -> Self {
        Self::year(value.to_string())
    }
}

as_rule!(CardExpirationMonth);

impl ValidationRule for CardExpirationMonth {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        if check_split(self.0.get(field), text(field.value)) {
            return Ok(());
        }
        Err(field.reject("The :attribute is not a valid expiration month."))
    }
}

/// Validates a date in a PHP-style format, like PHP's `CardExpirationDate`.
#[derive(Clone)]
pub struct CardExpirationDate {
    format: Result<ExpirationFormat, ExpirationError>,
    malformed: Option<String>,
    expired: Option<String>,
}

impl CardExpirationDate {
    /// Configures the date format. Unsupported formats cause validation to fail.
    pub fn new(format: &str) -> Self {
        Self {
            format: ExpirationFormat::new(format),
            malformed: None,
            expired: None,
        }
    }

    message_builder!(
        /// Overrides the message for a malformed date or format.
        format_message,
        malformed
    );
    message_builder!(
        /// Overrides the message for an expired or out-of-range date.
        expired_message,
        expired
    );

    fn check(&self, value: Option<&InputValue>) -> Result<YearMonth, ExpirationError> {
        let Some(value) = value.and_then(InputValue::as_str) else {
            return Err(ExpirationError::Format);
        };
        self.format
            .as_ref()
            .map_err(|error| *error)?
            .parse(value, today()?)
    }
}

as_rule!(CardExpirationDate);

impl ValidationRule for CardExpirationDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let message = match self.check(field.value) {
            Ok(_) => return Ok(()),
            Err(ExpirationError::Format) => self
                .malformed
                .as_deref()
                .unwrap_or("The :attribute is not a valid date."),
            Err(_) => self
                .expired
                .as_deref()
                .unwrap_or("The :attribute is not a valid expiration date."),
        };
        Err(field.reject(message))
    }
}
