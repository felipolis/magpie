//! What a copied text is: a colour, some JSON, a phone number…
//!
//! Every rule is strict on purpose: a wrong guess offers useless actions,
//! while a missed one only leaves the text as plain text.

use std::str::FromStr;
use std::sync::LazyLock;

use base64::Engine as _;
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::checks::{cnpj, cpf, digits_of};

/// What a text clip holds, beyond being text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContentType {
    /// A CSS colour: `#1fa39a`, `rgb(31 163 154)`, `hsl(…)`.
    Color,
    /// A JSON object or array.
    Json,
    /// Source code.
    Code,
    /// Rows copied from a spreadsheet, or comma-separated values.
    Table,
    /// HTML markup, as source.
    Html,
    /// Markdown with headings, lists, links or emphasis.
    Markdown,
    Email,
    Phone,
    /// A date, a time or a Unix timestamp.
    DateTime,
    /// An arithmetic expression, such as `12*3,5 + 10`.
    Math,
    /// A path to a file or folder.
    Path,
    /// A Brazilian CPF or CNPJ.
    TaxId,
    /// A Pix "copia e cola" payment code.
    Pix,
    /// A Correios tracking code.
    Tracking,
    /// A latitude and longitude.
    Coordinates,
    /// A JSON Web Token.
    Jwt,
    /// Base64 that decodes to readable text.
    Base64,
}

impl ContentType {
    /// The name stored in the database and sent to the interface.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Color => "color",
            Self::Json => "json",
            Self::Code => "code",
            Self::Table => "table",
            Self::Html => "html",
            Self::Markdown => "markdown",
            Self::Email => "email",
            Self::Phone => "phone",
            Self::DateTime => "dateTime",
            Self::Math => "math",
            Self::Path => "path",
            Self::TaxId => "taxId",
            Self::Pix => "pix",
            Self::Tracking => "tracking",
            Self::Coordinates => "coordinates",
            Self::Jwt => "jwt",
            Self::Base64 => "base64",
        }
    }

    /// Whether the text says something, as prose, code or structured data
    /// does, rather than being a single value such as a phone number, a
    /// color or a date, which has no meaning to compare.
    #[must_use]
    pub const fn says_something(self) -> bool {
        matches!(
            self,
            Self::Json | Self::Code | Self::Table | Self::Html | Self::Markdown
        )
    }

    /// Every type, for tests and exhaustive lists.
    pub const ALL: [Self; 17] = [
        Self::Color,
        Self::Json,
        Self::Code,
        Self::Table,
        Self::Html,
        Self::Markdown,
        Self::Email,
        Self::Phone,
        Self::DateTime,
        Self::Math,
        Self::Path,
        Self::TaxId,
        Self::Pix,
        Self::Tracking,
        Self::Coordinates,
        Self::Jwt,
        Self::Base64,
    ];
}

impl FromStr for ContentType {
    type Err = UnknownContentType;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == value)
            .ok_or_else(|| UnknownContentType(value.to_owned()))
    }
}

/// A stored name that is not a content type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownContentType(pub String);

impl std::fmt::Display for UnknownContentType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "unknown content type `{}`", self.0)
    }
}

impl std::error::Error for UnknownContentType {}

/// Longer texts are not examined: past this size no rule here applies,
/// and parsing them would slow every copy down.
const MAX_EXAMINED_BYTES: usize = 512 * 1024;
/// Base64 shorter than this is too likely to be an ordinary word.
const MIN_BASE64_CHARS: usize = 16;
/// Share of printable characters decoded Base64 must reach to be text.
const MIN_PRINTABLE_SHARE: f64 = 0.95;
/// Unix timestamps are only recognised between 2000 and 2100.
const UNIX_SECONDS: std::ops::RangeInclusive<i64> = 946_684_800..=4_102_444_800;
const MILLIS_PER_SECOND: i64 = 1000;
/// Phone numbers have this many digits, country code included (E.164).
const PHONE_DIGITS: std::ops::RangeInclusive<usize> = 8..=15;
/// A table needs at least this many rows; prose rarely lines up for long.
const MIN_TABLE_ROWS: usize = 2;
const MIN_CSV_ROWS: usize = 3;
/// Distinct Markdown features a text needs, so a plain list is not Markdown.
const MIN_MARKDOWN_SIGNALS: usize = 2;
/// Distinct code features a text needs before it counts as code.
const MIN_CODE_SIGNALS: usize = 3;

macro_rules! pattern {
    ($name:ident, $regex:expr) => {
        static $name: LazyLock<Regex> =
            LazyLock::new(|| Regex::new($regex).expect("the pattern is valid"));
    };
}

pattern!(
    HEX_COLOR,
    r"^#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8}|[0-9a-fA-F]{3,4})$"
);
pattern!(
    FUNCTION_COLOR,
    r"(?i)^(?:rgba?|hsla?)\(\s*-?\d{1,3}(?:\.\d+)?(?:deg)?%?\s*[,\s]\s*\d{1,3}(?:\.\d+)?%?\s*[,\s]\s*\d{1,3}(?:\.\d+)?%?\s*(?:[,/]\s*(?:\d{1,3}%|[01]|0?\.\d+)\s*)?\)$"
);
pattern!(
    EMAIL,
    r"^(?:mailto:)?[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}$"
);
pattern!(COORDINATES, r"^(-?\d{1,2}\.\d+)\s*[,;]\s*(-?\d{1,3}\.\d+)$");
pattern!(PIX_CRC, r"6304[0-9A-Fa-f]{4}$");
pattern!(TRACKING, r"^[A-Za-z]{2}\d{9}[A-Za-z]{2}$");
pattern!(CPF_SHAPE, r"^\d{3}\.?\d{3}\.?\d{3}-?\d{2}$");
pattern!(CNPJ_SHAPE, r"^\d{2}\.?\d{3}\.?\d{3}/?\d{4}-?\d{2}$");
pattern!(
    JWT,
    r"^eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]*$"
);
pattern!(
    ISO_DATE,
    r"^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?)?$"
);
pattern!(
    DAY_FIRST_DATE,
    r"^(\d{2})/(\d{2})/(\d{4})(?: (\d{2}):(\d{2})(?::(\d{2}))?)?$"
);
pattern!(UNIX_TIME, r"^\d{10}(?:\d{3})?$");
pattern!(
    WINDOWS_PATH,
    r#"^(?:[A-Za-z]:[\\/]|\\\\[^\\/\s]+[\\/])[^<>"|?*\r\n]*$"#
);
pattern!(UNIX_PATH, r"^(?:~|\.{1,2})?/[^\r\n\x00]*[^\s/]/?$");
pattern!(BASE64, r"^[A-Za-z0-9+/]+={0,2}$");
pattern!(
    HTML,
    r"(?is)^\s*<(?:!doctype\s+html|[a-z][a-z0-9-]*)[\s>/].*</[a-z][a-z0-9-]*>\s*$"
);

/// What the text is, if one of the rules recognises it.
#[must_use]
pub fn content_type(text: &str) -> Option<ContentType> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_EXAMINED_BYTES {
        return None;
    }
    if !text.contains('\n')
        && let Some(kind) = single_line(text)
    {
        return Some(kind);
    }
    if is_json(text) {
        return Some(ContentType::Json);
    }
    if is_html(text) {
        return Some(ContentType::Html);
    }
    if text.contains('\n') {
        if is_table(text) {
            return Some(ContentType::Table);
        }
        if is_markdown(text) {
            return Some(ContentType::Markdown);
        }
        if is_code(text) {
            return Some(ContentType::Code);
        }
    }
    None
}

/// A rule for one-line texts and the type it recognises.
type Rule = (fn(&str) -> bool, ContentType);

/// The rules for one-line texts, from the most specific to the loosest.
const SINGLE_LINE_RULES: [Rule; 12] = [
    (is_color, ContentType::Color),
    (is_email, ContentType::Email),
    (is_coordinates, ContentType::Coordinates),
    (is_pix, ContentType::Pix),
    (is_tracking, ContentType::Tracking),
    (is_tax_id, ContentType::TaxId),
    (is_jwt, ContentType::Jwt),
    (is_date_time, ContentType::DateTime),
    (is_phone, ContentType::Phone),
    (is_math, ContentType::Math),
    (is_path, ContentType::Path),
    (is_base64, ContentType::Base64),
];

fn single_line(text: &str) -> Option<ContentType> {
    SINGLE_LINE_RULES
        .into_iter()
        .find(|(matches, _)| matches(text))
        .map(|(_, kind)| kind)
}

fn is_color(text: &str) -> bool {
    if HEX_COLOR.is_match(text) {
        // "#123" is far more often an issue number than a colour.
        let digits = text.len() - 1;
        return digits >= 6 || text.chars().any(|c| c.is_ascii_alphabetic());
    }
    FUNCTION_COLOR.is_match(text)
}

fn is_email(text: &str) -> bool {
    EMAIL.is_match(text)
}

fn is_coordinates(text: &str) -> bool {
    COORDINATES.captures(text).is_some_and(|captures| {
        let latitude: f64 = captures[1].parse().unwrap_or(f64::NAN);
        let longitude: f64 = captures[2].parse().unwrap_or(f64::NAN);
        (-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)
    })
}

/// Pix codes follow the EMV QR format: they open with the payload format
/// indicator, name the Pix domain and close with a CRC field.
fn is_pix(text: &str) -> bool {
    text.starts_with("000201")
        && text.to_ascii_lowercase().contains("br.gov.bcb.pix")
        && PIX_CRC.is_match(text)
}

fn is_tracking(text: &str) -> bool {
    TRACKING.is_match(text)
}

fn is_tax_id(text: &str) -> bool {
    let digits = digits_of(text);
    (CPF_SHAPE.is_match(text) && cpf(&digits)) || (CNPJ_SHAPE.is_match(text) && cnpj(&digits))
}

fn is_jwt(text: &str) -> bool {
    JWT.is_match(text)
        && text
            .split('.')
            .next()
            .and_then(|header| {
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(header)
                    .ok()
            })
            .and_then(|header| serde_json::from_slice::<serde_json::Value>(&header).ok())
            .is_some_and(|header| header.get("alg").is_some())
}

fn is_date_time(text: &str) -> bool {
    if let Some(captures) = ISO_DATE.captures(text) {
        return valid_date(&captures[1], &captures[2], &captures[3]);
    }
    if let Some(captures) = DAY_FIRST_DATE.captures(text) {
        return valid_date(&captures[3], &captures[2], &captures[1]);
    }
    UNIX_TIME.is_match(text)
        && text.parse::<i64>().is_ok_and(|value| {
            let seconds = if text.len() == 13 {
                value / MILLIS_PER_SECOND
            } else {
                value
            };
            UNIX_SECONDS.contains(&seconds)
        })
}

fn valid_date(year: &str, month: &str, day: &str) -> bool {
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

/// Phone numbers are written in groups: `+55 11 98765-4321`,
/// `(415) 555-2671`. Unformatted runs of digits are too ambiguous.
fn is_phone(text: &str) -> bool {
    if !text
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '(' | ')' | '-' | '.'))
    {
        return false;
    }
    if text.contains(" - ") || text[1..].contains('+') {
        return false;
    }
    let digit_count = text.chars().filter(char::is_ascii_digit).count();
    if !PHONE_DIGITS.contains(&digit_count) {
        return false;
    }
    let groups: Vec<&str> = text
        .split([' ', '(', ')', '-', '.', '+'])
        .filter(|group| !group.is_empty())
        .collect();
    let grouped = groups.len() >= 2 && groups.iter().all(|group| group.len() <= 5);
    grouped || text.starts_with('+')
}

/// Numbers joined by operators, with at least one operator between two
/// numbers. Commas count as decimal separators, as people write in Brazil.
fn is_math(text: &str) -> bool {
    let mut numbers = 0;
    let mut operators = 0;
    let mut in_number = false;
    for character in text.chars() {
        match character {
            '0'..='9' | '.' | ',' => {
                if !in_number {
                    numbers += 1;
                    in_number = true;
                }
            }
            '+' | '-' | '*' | '/' | '×' | '÷' | '^' | '%' => {
                operators += 1;
                in_number = false;
            }
            '(' | ')' | ' ' => in_number = false,
            _ => return false,
        }
    }
    numbers >= 2 && operators >= 1
}

fn is_path(text: &str) -> bool {
    WINDOWS_PATH.is_match(text) || (UNIX_PATH.is_match(text) && text.matches('/').count() >= 2)
}

fn is_base64(text: &str) -> bool {
    if text.len() < MIN_BASE64_CHARS || !text.len().is_multiple_of(4) || !BASE64.is_match(text) {
        return false;
    }
    let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(text) else {
        return false;
    };
    let Ok(decoded) = String::from_utf8(decoded) else {
        return false;
    };
    let total = decoded.chars().count();
    let printable = decoded
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .count();
    total > 0 && printable_share(printable, total) >= MIN_PRINTABLE_SHARE
}

#[expect(
    clippy::cast_precision_loss,
    reason = "character counts are far below 2^52"
)]
fn printable_share(printable: usize, total: usize) -> f64 {
    printable as f64 / total as f64
}

fn is_json(text: &str) -> bool {
    let wrapped = (text.starts_with('{') && text.ends_with('}'))
        || (text.starts_with('[') && text.ends_with(']'));
    wrapped
        && serde_json::from_str::<serde_json::Value>(text)
            .is_ok_and(|value| value.is_object() || value.is_array())
}

fn is_html(text: &str) -> bool {
    HTML.is_match(text)
}

/// Every row has the same number of separators: tabs, as spreadsheets copy
/// them, or commas across at least three rows.
fn is_table(text: &str) -> bool {
    let rows: Vec<&str> = text.lines().filter(|row| !row.trim().is_empty()).collect();
    let consistent = |separator: char, min_rows: usize| {
        rows.len() >= min_rows
            && rows
                .first()
                .map(|row| row.matches(separator).count())
                .is_some_and(|count| {
                    count >= 1
                        && rows
                            .iter()
                            .all(|row| row.matches(separator).count() == count)
                })
    };
    consistent('\t', MIN_TABLE_ROWS) || consistent(',', MIN_CSV_ROWS)
}

fn is_markdown(text: &str) -> bool {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[[^\]\n]+\]\([^)\s]+\)").expect("the pattern is valid"));
    static EMPHASIS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(\*\*|__)[^*_\n]+(\*\*|__)|`[^`\n]+`").expect("the pattern is valid")
    });
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    let signals = [
        lines
            .iter()
            .any(|line| line.starts_with('#') && line.trim_start_matches('#').starts_with(' ')),
        lines
            .iter()
            .any(|line| line.starts_with("- ") || line.starts_with("* ") || ordered_item(line)),
        lines.iter().any(|line| line.starts_with("> ")),
        lines.iter().any(|line| line.starts_with("```")),
        lines
            .iter()
            .any(|line| line.starts_with('|') && line.contains("---")),
        LINK.is_match(text),
        EMPHASIS.is_match(text),
    ];
    signals.into_iter().filter(|&signal| signal).count() >= MIN_MARKDOWN_SIGNALS
}

fn ordered_item(line: &str) -> bool {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && line[digits..].starts_with(". ")
}

/// Code shows several of these traits at once; prose almost never does.
fn is_code(text: &str) -> bool {
    const KEYWORDS: [&str; 22] = [
        "fn ",
        "let ",
        "const ",
        "function ",
        "return ",
        "import ",
        "export ",
        "def ",
        "class ",
        "public ",
        "private ",
        "var ",
        "if (",
        "for (",
        "while (",
        "#include",
        "package ",
        "func ",
        "select ",
        "from ",
        "where ",
        "=>",
    ];
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let lower = text.to_lowercase();
    let signals = [
        lines.iter().any(|line| line.trim_end().ends_with(';')),
        lines
            .iter()
            .any(|line| line.trim_end().ends_with('{') || line.trim() == "}"),
        KEYWORDS
            .iter()
            .filter(|keyword| lower.contains(*keyword))
            .count()
            >= 2,
        lines
            .iter()
            .skip(1)
            .any(|line| line.starts_with("    ") || line.starts_with('\t')),
        text.contains("::") || text.contains("->") || text.contains("!=") || text.contains("=="),
        lines.iter().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("//") || trimmed.starts_with("# ") || trimmed.starts_with("/*")
        }),
    ];
    signals.into_iter().filter(|&signal| signal).count() >= MIN_CODE_SIGNALS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(text: &str) -> Option<ContentType> {
        content_type(text)
    }

    #[test]
    fn every_type_round_trips_through_its_name() {
        for kind in ContentType::ALL {
            assert_eq!(kind.as_str().parse::<ContentType>(), Ok(kind));
        }
    }

    #[test]
    fn colours() {
        for color in [
            "#1FA39A",
            "#fff",
            "#1fa39a80",
            "rgb(31, 163, 154)",
            "rgba(0 0 0 / 50%)",
            "hsl(174deg 68% 38%)",
        ] {
            assert_eq!(kind(color), Some(ContentType::Color), "{color}");
        }
        assert_ne!(kind("#123"), Some(ContentType::Color));
    }

    #[test]
    fn json_objects_and_arrays() {
        assert_eq!(
            kind(r#"{"name": "Magpie", "pinned": true}"#),
            Some(ContentType::Json)
        );
        assert_eq!(kind("[1, 2, 3]"), Some(ContentType::Json));
        assert_eq!(kind("{not json}"), None);
    }

    #[test]
    fn spreadsheet_rows_and_csv() {
        assert_eq!(
            kind("Name\tAge\nAna\t31\nRui\t28"),
            Some(ContentType::Table)
        );
        assert_eq!(kind("a,b,c\n1,2,3\n4,5,6"), Some(ContentType::Table));
        assert_ne!(
            kind("Hi, Ana.\nSee you soon, ok?"),
            Some(ContentType::Table)
        );
    }

    #[test]
    fn html_markup() {
        assert_eq!(
            kind("<div class=\"card\">\n  <p>Hi</p>\n</div>"),
            Some(ContentType::Html)
        );
        assert_ne!(kind("a < b and c > d"), Some(ContentType::Html));
    }

    #[test]
    fn markdown_needs_more_than_a_list() {
        assert_eq!(
            kind("# Launch\n\n- Record the demo\n- Ship it"),
            Some(ContentType::Markdown)
        );
        assert_eq!(kind("- milk\n- eggs"), None);
    }

    #[test]
    fn source_code() {
        let rust = "fn main() {\n    let name = \"Magpie\";\n    println!(\"{name}\");\n}";
        assert_eq!(kind(rust), Some(ContentType::Code));
        let prose = "Dear Ana,\nthanks for the notes.\nSee you on Monday.";
        assert_eq!(kind(prose), None);
    }

    #[test]
    fn emails() {
        assert_eq!(kind("ana@example.com"), Some(ContentType::Email));
        assert_eq!(kind("mailto:ana@example.com.br"), Some(ContentType::Email));
        assert_eq!(kind("ana at example dot com"), None);
    }

    #[test]
    fn phone_numbers_need_their_grouping() {
        for phone in [
            "+55 11 98765-4321",
            "(11) 98765-4321",
            "+1 (415) 555-2671",
            "+447946095800",
        ] {
            assert_eq!(kind(phone), Some(ContentType::Phone), "{phone}");
        }
        assert_ne!(kind("1234 - 5678"), Some(ContentType::Phone));
    }

    #[test]
    fn dates_times_and_timestamps() {
        for date in [
            "2026-11-28",
            "2026-11-28T14:30:00Z",
            "28/11/2026",
            "28/11/2026 14:30",
            "1795876500",
            "1795876500000",
        ] {
            assert_eq!(kind(date), Some(ContentType::DateTime), "{date}");
        }
        assert_ne!(kind("2026-02-30"), Some(ContentType::DateTime));
        assert_ne!(kind("1234567890123456"), Some(ContentType::DateTime));
    }

    #[test]
    fn arithmetic() {
        for expression in ["12*3,5 + 10", "(2 + 3) / 4", "100 - 15%", "2^10"] {
            assert_eq!(kind(expression), Some(ContentType::Math), "{expression}");
        }
        assert_eq!(kind("42"), None);
    }

    #[test]
    fn paths() {
        for path in [
            r"C:\Users\Public\Documents\notes.txt",
            r"\\server\share\file.pdf",
            "/home/ana/notes.md",
            "~/Projects/magpie",
        ] {
            assert_eq!(kind(path), Some(ContentType::Path), "{path}");
        }
        assert_ne!(kind("1/2"), Some(ContentType::Path));
    }

    #[test]
    fn brazilian_documents() {
        assert_eq!(kind("529.982.247-25"), Some(ContentType::TaxId));
        assert_eq!(kind("11.222.333/0001-81"), Some(ContentType::TaxId));
        assert_ne!(kind("529.982.247-26"), Some(ContentType::TaxId));
    }

    #[test]
    fn pix_codes() {
        let pix = "00020126580014br.gov.bcb.pix0136123e4567-e12b-12d1-a456-4266554400005204000053039865802BR5913Fulano de Tal6008BRASILIA62070503***63041D3D";
        assert_eq!(kind(pix), Some(ContentType::Pix));
    }

    #[test]
    fn tracking_codes() {
        assert_eq!(kind("AA123456789BR"), Some(ContentType::Tracking));
        assert_eq!(kind("AA12345678BR"), None);
    }

    #[test]
    fn coordinates() {
        assert_eq!(kind("-23.5505, -46.6333"), Some(ContentType::Coordinates));
        assert_ne!(kind("123.5, 46.6"), Some(ContentType::Coordinates));
    }

    #[test]
    fn json_web_tokens() {
        let jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkFuYSJ9.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert_eq!(kind(jwt), Some(ContentType::Jwt));
    }

    #[test]
    fn base64_that_decodes_to_text() {
        assert_eq!(
            kind("TWFncGllIGtlZXBzIGV2ZXJ5dGhpbmc="),
            Some(ContentType::Base64)
        );
        assert_eq!(kind("Supercalifragilistic"), None);
    }

    #[test]
    fn plain_text_stays_plain() {
        for text in [
            "Hello there",
            "Design review moved to Thursday, 3 pm.",
            "Magpie",
        ] {
            assert_eq!(kind(text), None, "{text}");
        }
    }
}
