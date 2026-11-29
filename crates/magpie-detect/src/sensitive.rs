//! Secrets: what should not sit in a clipboard history for long.
//!
//! Known key formats are found anywhere in a text, since a `.env` line or a
//! config file with a key in it is itself a secret. Card numbers, CPFs and
//! passwords are only recognised when they are the whole copy: inside a
//! longer text they are too easy to mistake.

use std::str::FromStr;
use std::sync::LazyLock;

use regex::{Regex, RegexSet};
use serde::{Deserialize, Serialize};

use crate::checks::{cpf, digits_of, entropy, luhn};

/// The kind of secret a copy holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sensitive {
    /// A private key in PEM form.
    PrivateKey,
    /// An API key or access token of a known service.
    ApiKey,
    /// A JSON Web Token, which usually grants access to an account.
    Token,
    CardNumber,
    /// A Brazilian CPF, a personal document number.
    Cpf,
    /// Something that looks like a password.
    Password,
    /// A long random string, such as an unknown service's key.
    Secret,
}

impl Sensitive {
    /// The name stored in the database and sent to the interface.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PrivateKey => "privateKey",
            Self::ApiKey => "apiKey",
            Self::Token => "token",
            Self::CardNumber => "cardNumber",
            Self::Cpf => "cpf",
            Self::Password => "password",
            Self::Secret => "secret",
        }
    }

    pub const ALL: [Self; 7] = [
        Self::PrivateKey,
        Self::ApiKey,
        Self::Token,
        Self::CardNumber,
        Self::Cpf,
        Self::Password,
        Self::Secret,
    ];
}

impl FromStr for Sensitive {
    type Err = UnknownSensitive;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| UnknownSensitive(value.to_owned()))
    }
}

/// A stored name that is not a kind of secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownSensitive(pub String);

impl std::fmt::Display for UnknownSensitive {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "unknown kind of secret `{}`", self.0)
    }
}

impl std::error::Error for UnknownSensitive {}

/// Only this much of a text is searched for keys.
const MAX_SCANNED_BYTES: usize = 256 * 1024;
const CARD_DIGITS: std::ops::RangeInclusive<usize> = 13..=19;
const PASSWORD_CHARS: std::ops::RangeInclusive<usize> = 8..=64;
/// Character classes a password mixes: lower, upper, digit, symbol.
const MIN_PASSWORD_CLASSES: usize = 3;
const MIN_PASSWORD_ENTROPY: f64 = 3.0;
const MIN_SECRET_CHARS: usize = 32;
/// Random keys spread over many characters; words and hashes do not.
const MIN_SECRET_ENTROPY: f64 = 4.0;

/// Access keys of well-known services, by the prefix each one documents.
static API_KEYS: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"\bgh[pousr]_[A-Za-z0-9]{36,}\b",             // GitHub
        r"\bgithub_pat_[A-Za-z0-9_]{60,}\b",           // GitHub fine-grained
        r"\bsk-(?:proj-|ant-)?[A-Za-z0-9_-]{20,}",     // OpenAI, Anthropic
        r"\b[rs]k_live_[A-Za-z0-9]{20,}\b",            // Stripe
        r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b",              // AWS
        r"\bAIza[0-9A-Za-z_-]{35}\b",                  // Google
        r"\bxox[abprs]-[A-Za-z0-9-]{10,}",             // Slack
        r"\bglpat-[A-Za-z0-9_-]{20,}",                 // GitLab
        r"\bnpm_[A-Za-z0-9]{36}\b",                    // npm
        r"\bhf_[A-Za-z0-9]{30,}\b",                    // Hugging Face
        r"\bSG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}", // SendGrid
    ])
    .expect("the patterns are valid")
});
static PRIVATE_KEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----").expect("the pattern is valid")
});
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}")
        .expect("the pattern is valid")
});
static CARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[3-6]\d{3}(?:[ -]?\d{2,6}){2,4}$").expect("the pattern is valid")
});
static CPF_SHAPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{3}\.?\d{3}\.?\d{3}-?\d{2}$").expect("the pattern is valid"));
static SECRET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9+/=_-]+$").expect("the pattern is valid"));

/// The kind of secret the text holds, if any.
#[must_use]
pub fn sensitive(text: &str) -> Option<Sensitive> {
    let scanned = prefix(text, MAX_SCANNED_BYTES);
    if PRIVATE_KEY.is_match(scanned) {
        return Some(Sensitive::PrivateKey);
    }
    if API_KEYS.is_match(scanned) {
        return Some(Sensitive::ApiKey);
    }
    if TOKEN.is_match(scanned) {
        return Some(Sensitive::Token);
    }
    let whole = text.trim();
    if is_card_number(whole) {
        return Some(Sensitive::CardNumber);
    }
    if CPF_SHAPE.is_match(whole) && cpf(&digits_of(whole)) {
        return Some(Sensitive::Cpf);
    }
    if is_password(whole) {
        return Some(Sensitive::Password);
    }
    if is_random_secret(whole) {
        return Some(Sensitive::Secret);
    }
    None
}

/// The start of a text, never splitting a character.
fn prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn is_card_number(text: &str) -> bool {
    if !CARD.is_match(text) {
        return false;
    }
    let digits = digits_of(text);
    CARD_DIGITS.contains(&digits.len()) && luhn(&digits)
}

/// A single word mixing letters, digits and symbols, with no pattern to it.
/// The symbol is required: without one, code identifiers would pass too.
fn is_password(text: &str) -> bool {
    if !PASSWORD_CHARS.contains(&text.chars().count())
        || text.chars().any(char::is_whitespace)
        || looks_like_an_address(text)
    {
        return false;
    }
    let symbol = text
        .chars()
        .any(|c| c.is_ascii_punctuation() && !matches!(c, '_' | '-' | '.' | '/' | ':' | '@'));
    let classes = [
        text.chars().any(|c| c.is_ascii_lowercase()),
        text.chars().any(|c| c.is_ascii_uppercase()),
        text.chars().any(|c| c.is_ascii_digit()),
        symbol,
    ]
    .into_iter()
    .filter(|&present| present)
    .count();
    symbol
        && classes >= MIN_PASSWORD_CLASSES
        && entropy(text) >= MIN_PASSWORD_ENTROPY
        && !decodes_to_text(text)
}

/// A long string of random letters and digits in both cases. Hexadecimal
/// hashes, which use one case, are left alone.
fn is_random_secret(text: &str) -> bool {
    text.len() >= MIN_SECRET_CHARS
        && SECRET.is_match(text)
        && text.chars().any(|c| c.is_ascii_lowercase())
        && text.chars().any(|c| c.is_ascii_uppercase())
        && text.chars().any(|c| c.is_ascii_digit())
        && entropy(text) >= MIN_SECRET_ENTROPY
        && !decodes_to_text(text)
}

/// Base64 of readable text is an encoding, not a secret.
fn decodes_to_text(text: &str) -> bool {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .is_some_and(|decoded| {
            decoded
                .chars()
                .all(|c| !c.is_control() || c.is_whitespace())
        })
}

fn looks_like_an_address(text: &str) -> bool {
    text.contains("://") || text.starts_with("www.") || text.contains('@') && text.contains('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_round_trips_through_its_name() {
        for kind in Sensitive::ALL {
            assert_eq!(kind.as_str().parse::<Sensitive>(), Ok(kind));
        }
    }

    #[test]
    fn private_keys_anywhere() {
        let key = "config:\n-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXk\n-----END OPENSSH PRIVATE KEY-----";
        assert_eq!(sensitive(key), Some(Sensitive::PrivateKey));
    }

    #[test]
    fn known_api_keys_even_inside_a_line() {
        for text in [
            "ghp_1234567890abcdefghijABCDEFGHIJ123456",
            "OPENAI_API_KEY=sk-proj-abcdefghijklmnopqrstuvwxyz012345",
            "AKIAIOSFODNN7EXAMPLE",
            "AIzaSyD-1234567890abcdefghijklmnopqrstu",
            "token: xoxb-123456789012-abcdefghij",
        ] {
            assert_eq!(sensitive(text), Some(Sensitive::ApiKey), "{text}");
        }
    }

    #[test]
    fn json_web_tokens() {
        let jwt = "Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9P";
        assert_eq!(sensitive(jwt), Some(Sensitive::Token));
    }

    #[test]
    fn card_numbers_must_pass_luhn() {
        assert_eq!(
            sensitive("4111 1111 1111 1111"),
            Some(Sensitive::CardNumber)
        );
        assert_eq!(
            sensitive("5555-5555-5555-4444"),
            Some(Sensitive::CardNumber)
        );
        assert_eq!(sensitive("4111 1111 1111 1112"), None);
    }

    #[test]
    fn cpfs_must_pass_their_check_digits() {
        assert_eq!(sensitive("529.982.247-25"), Some(Sensitive::Cpf));
        assert_eq!(sensitive("52998224725"), Some(Sensitive::Cpf));
        assert_eq!(sensitive("529.982.247-26"), None);
    }

    #[test]
    fn passwords_need_a_symbol() {
        assert_eq!(sensitive("Tr0ub4dor&3x!"), Some(Sensitive::Password));
        assert_eq!(sensitive("getUserById2"), None);
        assert_eq!(sensitive("hello world!"), None);
    }

    #[test]
    fn long_random_strings_are_secrets_but_hashes_are_not() {
        assert_eq!(
            sensitive("q8Vx2LmN7pRt4KsZ9wYb3HcJ6dFg1AeU"),
            Some(Sensitive::Secret)
        );
        assert_eq!(
            sensitive("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"),
            None
        );
        assert_eq!(sensitive("TWFncGllIGtlZXBzIGV2ZXJ5dGhpbmc="), None);
    }

    #[test]
    fn ordinary_text_is_not_secret() {
        for text in [
            "Design review moved to Thursday, 3 pm.",
            "https://github.com/felipolis/magpie",
            "ana@example.com",
            "#1FA39A",
        ] {
            assert_eq!(sensitive(text), None, "{text}");
        }
    }
}
