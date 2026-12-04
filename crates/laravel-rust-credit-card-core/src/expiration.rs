use std::fmt;

/// A Gregorian year and month, used both for expiration values and as the clock input.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    /// Creates a year and month with a year in 1–9999 and a month in 1–12.
    pub fn new(year: u16, month: u8) -> Result<Self, ExpirationError> {
        if !(1..=9999).contains(&year) {
            return Err(ExpirationError::Year);
        }
        if !(1..=12).contains(&month) {
            return Err(ExpirationError::Month);
        }
        Ok(Self { year, month })
    }

    /// The four-digit calendar year.
    pub const fn year(self) -> u16 {
        self.year
    }

    /// The calendar month, from 1 through 12.
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Validates split fields like PHP's `ExpirationDateValidator`.
    ///
    /// Two-digit years use the century of `now`. The current month remains valid.
    pub fn parse(year: &str, month: &str, now: Self) -> Result<Self, ExpirationError> {
        fn trim(field: &str) -> &str {
            field.trim_matches([' ', '\t', '\n', '\r', '\x0b'])
        }

        let year = trim(year).as_bytes();
        let year = match year.len() {
            2 => digits(year).map(|value| now.year / 100 * 100 + value),
            4 => digits(year),
            _ => None,
        }
        .ok_or(ExpirationError::Year)?;
        let month = trim(month).as_bytes();
        let month = match month.len() {
            1 | 2 => digits(month).and_then(|value| u8::try_from(value).ok()),
            _ => None,
        }
        .ok_or(ExpirationError::Month)?;
        Self::new(year, month)?.check(now)
    }

    fn check(self, now: Self) -> Result<Self, ExpirationError> {
        if self.year / 100 != now.year / 100 {
            return Err(ExpirationError::Year);
        }
        if self < now {
            return Err(ExpirationError::Expired);
        }
        Ok(self)
    }
}

/// A failure from split or formatted expiration validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ExpirationError {
    /// The year is malformed or outside the current century.
    Year,
    /// The month is malformed or outside 1–12.
    Month,
    /// The card's expiration month has passed.
    Expired,
    /// The format is unsupported or the submitted text does not match it.
    Format,
}

impl fmt::Display for ExpirationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Year => "invalid expiration year",
            Self::Month => "invalid expiration month",
            Self::Expired => "expired card",
            Self::Format => "invalid expiration date format",
        })
    }
}

impl std::error::Error for ExpirationError {}

fn digits(input: &[u8]) -> Option<u16> {
    input.iter().try_fold(0_u16, |value, &byte| {
        byte.is_ascii_digit().then(|| value * 10 + u16::from(byte - b'0'))
    })
}

/// A parsed PHP-style format for the `CardExpirationDate` rule.
#[derive(Clone)]
pub struct ExpirationFormat(Vec<Token>);

impl fmt::Debug for ExpirationFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExpirationFormat").finish_non_exhaustive()
    }
}

#[derive(Clone, Copy)]
enum Token {
    Literal(u8),
    Number(u8),
    MonthName { full: bool },
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl ExpirationFormat {
    /// Compiles a trusted application format such as `"m/y"`, rejecting unsupported tokens.
    /// Compilation and parser working memory grow with the configured format.
    pub fn new(format: &str) -> Result<Self, ExpirationError> {
        let mut bytes = format.bytes();
        let mut tokens = Vec::new();
        let mut has_field = false;
        while let Some(byte) = bytes.next() {
            let token = match byte {
                b'Y' | b'y' | b'm' | b'n' | b'd' | b'j' | b'H' | b'i' | b's' => Token::Number(byte),
                b'M' | b'F' => Token::MonthName { full: byte == b'F' },
                b'\\' => Token::Literal(bytes.next().ok_or(ExpirationError::Format)?),
                b'!' | b'|' | b'+' | b'#' | b'?' | b';' => return Err(ExpirationError::Format),
                byte if byte.is_ascii_alphanumeric() => return Err(ExpirationError::Format),
                byte => Token::Literal(byte),
            };
            has_field |= !matches!(token, Token::Literal(_));
            tokens.push(token);
        }
        if !has_field {
            return Err(ExpirationError::Format);
        }
        Ok(Self(tokens))
    }

    /// Checks the exact format and calendar date, then validates expiration at month granularity.
    pub fn parse(&self, value: &str, now: YearMonth) -> Result<YearMonth, ExpirationError> {
        use ExpirationError::Format;

        if value.bytes().any(|byte| matches!(byte, 0 | b'\n' | 0x0b | 0x0c)) {
            return Err(Format);
        }
        let mut rest = value.as_bytes();
        let (mut year, mut month, mut day) = (1970, 1, 1);
        let mut time = [0; 3];
        let mut fields = Vec::new();
        for token in &self.0 {
            match *token {
                Token::Literal(byte) => rest = rest.strip_prefix(&[byte]).ok_or(Format)?,
                Token::MonthName { full } => {
                    let (index, name) = MONTH_NAMES
                        .iter()
                        .enumerate()
                        .find_map(|(index, name)| {
                            let name = if full {
                                name.as_bytes()
                            } else {
                                &name.as_bytes()[..3]
                            };
                            rest.starts_with(name).then_some((index, name))
                        })
                        .ok_or(Format)?;
                    month = (index + 1) as u8;
                    rest = &rest[name.len()..];
                    fields.push((b'm', u16::from(month)));
                }
                Token::Number(kind) => {
                    let len = rest
                        .iter()
                        .take(if kind == b'Y' { 4 } else { 2 })
                        .take_while(|byte| byte.is_ascii_digit())
                        .count();
                    let (part, remaining) = rest.split_at(len);
                    rest = remaining;
                    match kind {
                        b'n' | b'j' if len == 0 || part[0] == b'0' => return Err(Format),
                        b'n' | b'j' => (),
                        b'Y' if len == 4 => (),
                        b'Y' => return Err(Format),
                        _ if len == 2 => (),
                        _ => return Err(Format),
                    }
                    let number = digits(part).ok_or(Format)?;
                    match kind {
                        b'Y' => year = number,
                        b'y' => {
                            year = if number <= 69 {
                                2000 + number
                            } else {
                                1900 + number
                            }
                        }
                        b'm' | b'n' if (1..=12).contains(&number) => month = number as u8,
                        b'd' | b'j' if (1..=31).contains(&number) => day = number as u8,
                        b'H' if number < 24 => time[0] = number,
                        b'i' if number < 60 => time[1] = number,
                        b's' if number < 60 => time[2] = number,
                        _ => return Err(Format),
                    }
                    fields.push((kind, number));
                }
            }
        }
        if !rest.is_empty() || day > days_in_month(year, month) {
            return Err(Format);
        }
        for (kind, parsed) in fields {
            let actual = match kind {
                b'Y' => year,
                b'y' => year % 100,
                b'm' | b'n' => u16::from(month),
                b'd' | b'j' => u16::from(day),
                b'H' => time[0],
                b'i' => time[1],
                b's' => time[2],
                _ => return Err(Format),
            };
            if parsed != actual {
                return Err(Format);
            }
        }
        if year < 100 {
            return Err(ExpirationError::Year);
        }
        YearMonth::new(year, month)?.check(now)
    }
}

fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
