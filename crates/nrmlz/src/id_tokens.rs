//! Maximal, explicitly labeled identifier values; unrecognized spellings stay intact.

// Terminal punctuation does not belong to the value; internal dots and unsupported slash chains
// do. Capture Unicode word-like characters so a non-ASCII value cannot be read in pieces.
pub(crate) const COMPACT: &str = r"[\w][\w./:_-]*[\w/:_-]|[\w]";
pub(crate) const END: &str = r"(?![\w/:_-]|\.[\w./:_-])";

// A grouped bank candidate continues through a token containing a digit, or a short all-uppercase
// group. This avoids treating lower-case prose immediately after the field as bank digits.
pub(crate) const BANK_GROUP: &str =
    r"(?:(?=[\w./:_-]*[0-9])(?:[\w][\w./:_-]*[\w/:_-]|[\w])|(?-i:[A-Z]{1,4}))";

// Public ISO 13616 country lengths used for syntax, not country inference or checksum validation.
const IBAN_LENGTHS: &[(&str, usize)] = &[
    ("DE", 22),
    ("GB", 22),
    ("IE", 22),
    ("FR", 27),
    ("ES", 24),
    ("IT", 27),
    ("NL", 18),
    ("BE", 16),
    ("CH", 21),
    ("AT", 20),
    ("LU", 20),
    ("PT", 25),
    ("PL", 28),
];

pub(crate) fn iban(value: &str) -> bool {
    let groups: Vec<_> = value.split_whitespace().collect();
    let Some(head) = groups.first() else {
        return false;
    };
    let Some(country) = head.get(..2) else {
        return false;
    };
    let Some((_, width)) = IBAN_LENGTHS
        .iter()
        .find(|(code, _)| code.eq_ignore_ascii_case(country))
    else {
        return false;
    };
    if head
        .get(2..4)
        .is_none_or(|digits| !digits.bytes().all(|b| b.is_ascii_digit()))
        || groups
            .iter()
            .any(|g| !g.bytes().all(|b| b.is_ascii_alphanumeric()))
        || groups.iter().map(|g| g.len()).sum::<usize>() != *width
    {
        return false;
    }
    if groups.len() == 1 {
        return true;
    }
    groups[..groups.len() - 1].iter().all(|g| g.len() == 4)
        && groups
            .last()
            .is_some_and(|last| last.len() == (width - 1) % 4 + 1)
}

pub(crate) fn bic(value: &str) -> bool {
    let value = value.as_bytes();
    matches!(value.len(), 8 | 11)
        && value[..6].iter().all(u8::is_ascii_alphabetic)
        && value[6..].iter().all(u8::is_ascii_alphanumeric)
}

pub(crate) fn separated_words(
    value: &str,
    segment: impl Fn(&str) -> String,
    delimiter: impl Fn(char) -> &'static str,
) -> Option<String> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, c) in value.char_indices() {
        if c.is_ascii_alphanumeric() {
            continue;
        }
        if start == i || !matches!(c, '-' | '.' | '/' | ':' | '_') {
            return None;
        }
        parts.push(segment(&value[start..i]));
        let marker = delimiter(c);
        if !marker.is_empty() {
            parts.push(marker.into());
        }
        start = i + 1; // delimiters are ASCII
    }
    if start == value.len() {
        return None;
    }
    parts.push(segment(&value[start..]));
    Some(parts.join(" "))
}
