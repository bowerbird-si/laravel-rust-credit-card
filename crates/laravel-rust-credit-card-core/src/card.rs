use std::fmt;

/// Card funding type exposed by the corresponding PHP card.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum CardType {
    /// Debit card.
    Debit,
    /// Credit card.
    Credit,
}

impl CardType {
    /// Returns the PHP metadata key.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Debit => "debit",
            Self::Credit => "credit",
        }
    }
}

macro_rules! brands {
    ($($(#[$doc:meta])* $variant:ident => ($name:literal, $label:literal, $type:ident, [$($length:literal),+], $cvc:literal, $luhn:literal)),+ $(,)?) => {
        /// Built-in brands recognized by PHP's `Factory::makeFromNumber`.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[non_exhaustive]
        pub enum Brand { $($(#[$doc])* $variant),+ }

        impl Brand {
            /// All built-in brands, in automatic detection order.
            pub const ALL: [Self; 15] = [$(Self::$variant),+];

            /// The brand's lowercase PHP name, such as `"amex"`.
            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $name),+ }
            }

            /// The brand's display label, such as `"American Express"`.
            pub const fn display_name(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }

            /// The brand's debit or credit type.
            pub const fn card_type(self) -> CardType {
                match self { $(Self::$variant => CardType::$type),+ }
            }

            /// The allowed number lengths in digits.
            pub const fn lengths(self) -> &'static [u8] {
                match self { $(Self::$variant => &[$($length),+]),+ }
            }

            /// The allowed security code lengths in digits.
            pub const fn cvc_lengths(self) -> &'static [u8] {
                match self { $(Self::$variant => &[$cvc]),+ }
            }

            /// Whether this brand requires the Luhn checksum.
            pub const fn requires_luhn(self) -> bool {
                match self { $(Self::$variant => $luhn),+ }
            }
        }
    };
}

brands! {
    /// Dankort.
    Dankort => ("dankort", "Dankort", Debit, [16], 3, true),
    /// Forbrugsforeningen.
    Forbrugsforeningen => ("forbrugsforeningen", "Forbrugsforeningen", Debit, [16], 3, true),
    /// Maestro.
    Maestro => ("maestro", "Maestro", Debit, [12, 13, 14, 15, 16, 17, 18, 19], 3, true),
    /// Visa Electron.
    VisaElectron => ("visaelectron", "Visa Electron", Debit, [16, 17], 3, true),
    /// Elo.
    Elo => ("elo", "Elo", Credit, [16], 3, true),
    /// American Express.
    AmericanExpress => ("amex", "American Express", Credit, [15, 16], 4, true),
    /// Diners Club International.
    DinersClub => ("dinersclub", "Diners Club International", Credit, [14], 3, true),
    /// Discover (PHP's `Discovery`).
    Discover => ("discover", "Discover", Credit, [16], 3, true),
    /// JCB.
    Jcb => ("jcb", "JCB", Credit, [16, 17, 18, 19], 3, true),
    /// Hipercard.
    Hipercard => ("hipercard", "Hipercard", Credit, [13, 16, 19], 3, true),
    /// Mastercard.
    Mastercard => ("mastercard", "Mastercard", Credit, [16], 3, true),
    /// Union Pay.
    UnionPay => ("unionpay", "Union Pay", Credit, [16, 17, 18, 19], 3, false),
    /// Visa.
    Visa => ("visa", "Visa", Credit, [13, 16], 3, true),
    /// Mir.
    Mir => ("mir", "Mir", Credit, [16], 3, true),
    /// Troy.
    Troy => ("troy", "Troy", Credit, [16], 3, true),
}

impl Brand {
    /// Validates a number against this brand, like PHP's `setCardNumber`.
    pub fn parse(self, input: &str) -> Result<Card, CreditCardError> {
        let candidate = Candidate::new(input);
        candidate.validate_brand(self)?;
        if !self.matches(&candidate) {
            return Err(CreditCardError::Pattern);
        }
        Ok(Card(self))
    }

    /// Checks the security code against this brand's lengths, like PHP's `isValidCvc`.
    pub fn is_valid_cvc(self, cvc: &str) -> bool {
        is_valid_cvc_length(cvc, self.cvc_lengths())
    }

    fn matches(self, candidate: &Candidate) -> bool {
        let input = candidate.prefix();
        let starts = |prefix: &str| input.starts_with(prefix.as_bytes());
        let any = |prefixes: &[&str]| prefixes.iter().any(|prefix| starts(prefix));
        let in_range = |first: &str, last: &str| {
            input.get(..first.len()).is_some_and(|prefix| {
                first.as_bytes() <= prefix
                    && prefix <= last.as_bytes()
                    && prefix.iter().all(u8::is_ascii_digit)
            })
        };
        let has_digits = |count| {
            input
                .get(..count)
                .is_some_and(|s| s.iter().all(u8::is_ascii_digit))
        };

        match self {
            Self::Dankort => starts("5019"),
            Self::Forbrugsforeningen => starts("600"),
            Self::Maestro => any(&[
                "5018", "502", "503", "505", "56", "57", "58", "61", "639", "67", "68", "69",
            ]),
            Self::VisaElectron => any(&["4026", "417500", "4405", "4508", "4844", "4913", "4917"]),
            Self::Elo => {
                any(&[
                    "431274", "438935", "451416", "457393", "504175", "627780", "636297", "636368",
                ]) || [
                    ("401178", "401179"),
                    ("457631", "457632"),
                    ("506699", "506778"),
                    ("509000", "509999"),
                    ("650031", "650033"),
                    ("650035", "650051"),
                    ("650405", "650439"),
                    ("650480", "650538"),
                    ("650541", "650598"),
                    ("650700", "650718"),
                    ("650720", "650727"),
                    ("650901", "650920"),
                    ("651652", "651679"),
                    ("655000", "655019"),
                    ("655021", "655058"),
                ]
                .iter()
                .any(|&(first, last)| in_range(first, last))
            }
            Self::AmericanExpress => any(&["34", "37"]) && has_digits(3),
            Self::DinersClub => (in_range("300", "305") || any(&["36", "38"])) && has_digits(4),
            Self::Discover => any(&["6011", "622126", "622925", "65"]) || in_range("644", "649"),
            Self::Jcb => any(&["1800", "2131"]) || (starts("35") && has_digits(5)),
            Self::Hipercard => {
                candidate.ascii_digits
                    && ((matches!(candidate.len, 16 | 19) && starts("606282"))
                        || (candidate.len == 19 && starts("3841")))
            }
            Self::Mastercard => {
                in_range("50", "55")
                    || in_range("2221", "2720")
                    || any(&["23", "24", "25", "26", "270", "271"])
                    || in_range("223", "229")
            }
            Self::UnionPay => starts("62") && !any(&["622126", "622925"]),
            Self::Visa => starts("4"),
            Self::Mir => starts("220"),
            Self::Troy => starts("9") && !any(&["979200", "979289"]),
        }
    }
}

/// A verified built-in card's metadata. The submitted number is discarded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Card(Brand);

impl Card {
    /// Detects the first matching brand and validates the number, like PHP's `Factory::makeFromNumber`.
    ///
    /// ```
    /// use laravel_rust_credit_card_core::{Brand, Card};
    ///
    /// let card = Card::parse("4111 0000 0000 0008")?;
    /// assert_eq!(card.brand(), Brand::Visa);
    /// assert!(card.is_valid_cvc("012"));
    /// # Ok::<(), laravel_rust_credit_card_core::CreditCardError>(())
    /// ```
    pub fn parse(input: &str) -> Result<Self, CreditCardError> {
        let candidate = Candidate::new(input);
        let brand = Brand::ALL
            .into_iter()
            .find(|brand| brand.matches(&candidate))
            .ok_or(CreditCardError::UnknownBrand)?;
        candidate.validate_brand(brand)?;
        Ok(Self(brand))
    }

    /// The detected brand and its metadata.
    pub const fn brand(self) -> Brand {
        self.0
    }

    /// Checks a security code, like PHP's `isValidCvc`.
    pub fn is_valid_cvc(self, cvc: &str) -> bool {
        self.0.is_valid_cvc(cvc)
    }
}

/// A validation failure. The error carries no submitted data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CreditCardError {
    /// The candidate had no digits or other non-whitespace bytes.
    Empty,
    /// No built-in brand matched the prefix.
    UnknownBrand,
    /// The candidate contained a byte other than an ASCII digit or supported whitespace.
    Characters,
    /// The digit count was outside the allowed lengths.
    Length,
    /// The Luhn check failed.
    Checksum,
    /// The number did not match the requested brand's prefix.
    Pattern,
}

impl fmt::Display for CreditCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "card number is empty",
            Self::UnknownBrand => "card brand is unknown",
            Self::Characters => "card number contains invalid characters",
            Self::Length => "card number has an invalid length",
            Self::Checksum => "card number has an invalid checksum",
            Self::Pattern => "card number does not match the brand",
        })
    }
}

impl std::error::Error for CreditCardError {}

struct Candidate {
    prefix: [u8; 6],
    len: usize,
    ascii_digits: bool,
    checksum: bool,
}

fn normalized(input: &str) -> impl Iterator<Item = u8> + '_ {
    input
        .bytes()
        .filter(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c))
}

impl Candidate {
    fn new(input: &str) -> Self {
        let mut candidate = Self {
            prefix: [0; 6],
            len: 0,
            ascii_digits: true,
            checksum: false,
        };
        // The last digit is undoubled. Track both index parities until the length is known.
        let mut sums = [0, 0];
        for byte in normalized(input) {
            if let Some(slot) = candidate.prefix.get_mut(candidate.len) {
                *slot = byte;
            }
            if byte.is_ascii_digit() {
                let digit = byte - b'0';
                let index = candidate.len % 2;
                sums[index] = (sums[index] + digit) % 10;
                sums[1 - index] = (sums[1 - index] + doubled(digit)) % 10;
            } else {
                candidate.ascii_digits = false;
            }
            candidate.len += 1;
        }
        candidate.checksum = candidate.len != 0 && sums[1 - candidate.len % 2] == 0;
        candidate
    }

    fn prefix(&self) -> &[u8] {
        &self.prefix[..self.len.min(self.prefix.len())]
    }

    fn validate(&self, length_allowed: bool, luhn: bool) -> Result<(), CreditCardError> {
        if self.len == 0 {
            return Err(CreditCardError::Empty);
        }
        if !self.ascii_digits {
            return Err(CreditCardError::Characters);
        }
        if !length_allowed {
            return Err(CreditCardError::Length);
        }
        if luhn && !self.checksum {
            return Err(CreditCardError::Checksum);
        }
        Ok(())
    }

    fn validate_brand(&self, brand: Brand) -> Result<(), CreditCardError> {
        let allowed = u8::try_from(self.len).is_ok_and(|len| brand.lengths().contains(&len));
        self.validate(allowed, brand.requires_luhn())
    }
}

fn doubled(digit: u8) -> u8 {
    let value = digit * 2;
    if value > 9 { value - 9 } else { value }
}

/// Tests a nonempty ASCII digit string using the Luhn checksum.
pub fn passes_luhn(digits: &str) -> bool {
    luhn_bytes(digits.as_bytes())
}

fn luhn_bytes(digits: &[u8]) -> bool {
    if digits.is_empty() {
        return false;
    }
    let mut sum = 0;
    for (index, &byte) in digits.iter().rev().enumerate() {
        if !byte.is_ascii_digit() {
            return false;
        }
        let mut digit = byte - b'0';
        if index % 2 == 1 {
            digit = doubled(digit);
        }
        sum = (sum + digit) % 10;
    }
    sum == 0
}

/// Default standalone lengths used by PHP's `isValidCvcLength`.
pub const DEFAULT_CVC_LENGTHS: &[u8] = &[3, 4];

/// Checks an ASCII security code against explicit lengths, like PHP's `isValidCvcLength`.
pub fn is_valid_cvc_length(cvc: &str, lengths: &[u8]) -> bool {
    !cvc.is_empty()
        && lengths.iter().any(|&len| cvc.len() == usize::from(len))
        && cvc.bytes().all(|byte| byte.is_ascii_digit())
}

/// A validated definition for a custom card brand, equivalent to a PHP card subclass.
///
/// A spec validates against explicitly configured digit prefixes and never retains submitted data.
#[derive(Clone)]
pub struct CardSpec {
    card_type: CardType,
    name: String,
    display_name: String,
    prefixes: Vec<String>,
    lengths: Vec<usize>,
    cvc_lengths: Vec<usize>,
    requires_luhn: bool,
}

impl fmt::Debug for CardSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CardSpec").finish_non_exhaustive()
    }
}

impl CardSpec {
    /// Starts defining a custom brand using a name and a funding type.
    ///
    /// ```
    /// use laravel_rust_credit_card_core::{CardSpec, CardType};
    ///
    /// let spec = CardSpec::builder("example", CardType::Debit)
    ///     .prefixes(["98"])
    ///     .lengths([12])
    ///     .cvc_lengths([3])
    ///     .luhn(false)
    ///     .build()?;
    /// assert!(spec.validate("980000000000").is_ok());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// The funding type must be a `CardType`.
    ///
    /// ```compile_fail
    /// use laravel_rust_credit_card_core::CardSpec;
    ///
    /// CardSpec::builder("example", "debit");
    /// ```
    pub fn builder(name: impl Into<String>, card_type: CardType) -> CardSpecBuilder {
        let name = name.into();
        CardSpecBuilder(Self {
            display_name: name.clone(),
            name,
            card_type,
            prefixes: Vec::new(),
            lengths: Vec::new(),
            cvc_lengths: Vec::new(),
            requires_luhn: true,
        })
    }

    /// The configured name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The configured display label.
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// The configured funding type.
    pub const fn card_type(&self) -> CardType {
        self.card_type
    }

    /// Checks a number against this spec's digit, length, checksum, and prefix rules.
    pub fn validate(&self, input: &str) -> Result<(), CreditCardError> {
        let candidate = Candidate::new(input);
        candidate.validate(self.lengths.contains(&candidate.len), self.requires_luhn)?;
        if self
            .prefixes
            .iter()
            .any(|prefix| normalized(input).take(prefix.len()).eq(prefix.bytes()))
        {
            return Ok(());
        }
        Err(CreditCardError::Pattern)
    }

    /// Checks a security code against the configured lengths.
    pub fn is_valid_cvc(&self, cvc: &str) -> bool {
        self.cvc_lengths.contains(&cvc.len()) && cvc.bytes().all(|byte| byte.is_ascii_digit())
    }
}

/// Builder for a custom card specification.
#[derive(Clone)]
pub struct CardSpecBuilder(CardSpec);

impl CardSpecBuilder {
    /// Sets the brand label. The name is used by default.
    #[must_use]
    pub fn display_name(mut self, name: impl Into<String>) -> Self {
        self.0.display_name = name.into();
        self
    }

    /// Sets the permitted prefixes as nonempty ASCII digit strings from trusted configuration.
    #[must_use]
    pub fn prefixes(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.0.prefixes = values.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the permitted PAN lengths.
    #[must_use]
    pub fn lengths(mut self, values: impl IntoIterator<Item = usize>) -> Self {
        self.0.lengths = values.into_iter().collect();
        self
    }

    /// Sets the permitted CVC lengths.
    #[must_use]
    pub fn cvc_lengths(mut self, values: impl IntoIterator<Item = usize>) -> Self {
        self.0.cvc_lengths = values.into_iter().collect();
        self
    }

    /// Configures the Luhn check. It is required by default.
    #[must_use]
    pub fn luhn(mut self, required: bool) -> Self {
        self.0.requires_luhn = required;
        self
    }

    /// Validates and returns the custom specification.
    pub fn build(self) -> Result<CardSpec, CardSpecError> {
        let spec = self.0;
        if spec.name.is_empty() {
            return Err(CardSpecError::Name);
        }
        if spec.prefixes.is_empty()
            || spec
                .prefixes
                .iter()
                .any(|prefix| prefix.is_empty() || !prefix.bytes().all(|byte| byte.is_ascii_digit()))
        {
            return Err(CardSpecError::Prefix);
        }
        if spec.lengths.is_empty() || spec.lengths.contains(&0) {
            return Err(CardSpecError::Lengths);
        }
        if spec.cvc_lengths.is_empty() || spec.cvc_lengths.contains(&0) {
            return Err(CardSpecError::CvcLengths);
        }
        Ok(spec)
    }
}

/// A configuration failure for a custom card specification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CardSpecError {
    /// The name is empty.
    Name,
    /// The list has no prefixes or contains an invalid prefix.
    Prefix,
    /// PAN lengths must be present and positive.
    Lengths,
    /// Security code lengths must be present and positive.
    CvcLengths,
}

impl fmt::Display for CardSpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Name => "custom card name is empty",
            Self::Prefix => "custom card prefixes must contain only ASCII digits",
            Self::Lengths => "custom card number lengths must be present and positive",
            Self::CvcLengths => "custom card security code lengths must be present and positive",
        })
    }
}

impl std::error::Error for CardSpecError {}
