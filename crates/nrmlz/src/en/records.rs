//! Financial, government and medical record values are identities, not quantities.
use std::sync::LazyLock;

use super::{
    identifiers::{code_words, separated_code},
    Text,
};
use crate::id_tokens::{self, BANK_GROUP, COMPACT, END};
use crate::pyre::{LazyRe, Match, Re, R};

const INTRO: &str = r"([ \t]*(?::|#)?[ \t]*(?:(?:is|was)[ \t]+)?)";
const CARD_SSN: &str =
    r"(?:credit[ \t]+|debit[ \t]+)?card[ \t]+number|SSN|social[ \t]+security[ \t]+number";
const FIELDS: &str = concat!(
    r"account[ \t]+(?:number|no\.?)|routing[ \t]+number|CVV|CVC|tax[ \t]+(?:ID|number)|TIN|EIN|",
    r"passport[ \t]+(?:number|no\.?)|medical[ \t]+record[ \t]+number|MRN|member[ \t]+(?:ID|number)|",
    r"policy[ \t]+(?:number|ID)|insurance[ \t]+(?:ID|number)|patient[ \t]+ID|claim[ \t]+(?:number|ID)"
);
static FIELD: LazyRe = LazyLock::new(|| {
    Re::with_flags(
        &format!(r"\b({FIELDS})(?=[ \t:#0-9]){INTRO}(?=[\w./:_-]*[0-9])({COMPACT}){END}"),
        "i",
    )
});
static GROUPED: LazyRe = LazyLock::new(|| {
    Re::with_flags(
        &format!(
            r"\b({CARD_SSN})(?=[ \t:#0-9]){INTRO}((?=[0-9])(?:{COMPACT})(?:[ \t]+(?=[0-9])(?:{COMPACT}))*){END}"
        ),
        "i",
    )
});
static BANK: LazyRe = LazyLock::new(|| {
    Re::with_flags(
        &format!(
            r"\b(IBAN)(?=[ \t:#]){INTRO}((?=[A-Z]{{2}}[0-9]{{2}})(?:{COMPACT})(?:[ \t]+{BANK_GROUP}{END})*){END}"
        ),
        "i",
    )
});
static BIC: LazyRe = LazyLock::new(|| {
    Re::with_flags(
        &format!(r"\b(SWIFT(?:[ \t]+BIC)?|BIC)(?=[ \t:#]){INTRO}({COMPACT}){END}"),
        "i",
    )
});

fn label(s: &str) -> String {
    s.split_whitespace()
        .map(|w| match w.to_ascii_uppercase().as_str() {
            "ID" | "IBAN" | "BIC" | "CVV" | "CVC" | "SSN" | "MRN" | "TIN" | "EIN" => {
                code_words(w, true)
            }
            _ => w.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn field(m: &Match<'_>, spoken: String) -> String {
    format!("{}{} {spoken}", label(m.g(1)), m.g(2).trim_end())
}

fn compact(m: &Match<'_>) -> Option<String> {
    let label = m.g(1).to_ascii_lowercase();
    let value = m.g(3);
    // These documents have a narrower alphabet than an application-defined record ID.
    if label.starts_with("passport") && !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    if matches!(label.as_str(), "cvv" | "cvc") && !digit_count(value, 3..=4) {
        return None;
    }
    separated_code(value, true).map(|spoken| field(m, spoken))
}

fn digit_count(value: &str, count: std::ops::RangeInclusive<usize>) -> bool {
    count.contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit())
}

fn groups(value: &str) -> Option<Vec<usize>> {
    let lengths: Vec<_> = value
        .split(|c: char| c.is_ascii_whitespace() || c == '-')
        .filter(|s| !s.is_empty())
        .map(|s| digit_count(s, 1..=19).then_some(s.len()))
        .collect::<Option<_>>()?;
    (!value.ends_with('-') && !value.contains("--")).then_some(lengths)
}

fn card(widths: &[usize]) -> bool {
    match widths {
        [n] => (13..=19).contains(n),
        [4, 6, 5] | [4, 4, 4, 1..=4] | [4, 4, 4, 4, 1..=3] => true,
        _ => false,
    }
}

fn grouped(m: &Match<'_>) -> Option<String> {
    let lengths = groups(m.g(3))?;
    let label = m.g(1).to_ascii_lowercase();
    let valid = if label == "ssn" || label.starts_with("social") {
        matches!(lengths.as_slice(), [9] | [3, 2, 4])
    } else {
        card(&lengths)
    };
    valid.then(|| field(m, code_words(m.g(3), true)))
}

fn bic(m: &Match<'_>) -> Option<String> {
    let value = m.g(3);
    if m.g(1).eq_ignore_ascii_case("SWIFT") && value.bytes().any(|b| b.is_ascii_lowercase()) {
        return None;
    }
    id_tokens::bic(value).then(|| field(m, code_words(value, true)))
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&BANK, |m| {
        if id_tokens::iban(m.g(3)) {
            field(m, code_words(m.g(3), true))
        } else {
            m.all().into()
        }
    })?;
    t.apply(&GROUPED, |m| grouped(m).unwrap_or_else(|| m.all().into()))?;
    t.apply(&BIC, |m| bic(m).unwrap_or_else(|| m.all().into()))?;
    t.apply(&FIELD, |m| compact(m).unwrap_or_else(|| m.all().into()))
}
