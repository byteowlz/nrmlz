//! Explicit German record and bank fields before generic number rules.
use std::sync::LazyLock;

use super::extra::spell_code;
use crate::id_tokens::{self, BANK_GROUP, COMPACT, END};
use crate::protected::ProtectedText;
use crate::pyre::{LazyRe, Match, Re, R};

// Keep the spoken label and its statement intact, including a colon or introductory verb.
const INTRO: &str = r"([ \t]*[:#]?[ \t]*(?:(?:lautet|ist|war)[ \t]*:?[ \t]+)?)";
const NEW_FIELDS: &str = r"Patienten-ID|Patientennummer|Versichertennummer|Versicherungsnummer|Mitglieds-ID|Mitgliedsnummer|Fall-ID|Fallnummer|Ausweisnummer|Passnummer";
const EXISTING_FIELDS: &str =
    r"Rechnungsnummer|Auftragsnummer|Kundennummer|Vertragsnummer|Kontonummer|Steuer-ID";
static FIELD: LazyRe = LazyLock::new(|| {
    Re::with_flags(
        &format!(
            r"\b({NEW_FIELDS}|{EXISTING_FIELDS})(?=[ \t:#0-9]){INTRO}(?=[\w./:_-]*[0-9])({COMPACT}){END}"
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
        &format!(r"\b(SWIFT[ -]BIC|BIC)(?=[ \t:#]){INTRO}({COMPACT}){END}"),
        "i",
    )
});

fn label(m: &Match<'_>, spoken: &str) -> String {
    let input = m.g(1);
    let ending = m.g(2).trim_end();
    if let Some((prefix, suffix)) = input.rsplit_once('-') {
        if suffix.eq_ignore_ascii_case("ID") {
            return format!("{prefix} I D{ending} {spoken}");
        }
    }
    format!("{input}{ending} {spoken}")
}

fn record(m: &Match<'_>) -> Option<String> {
    let name = m.g(1).to_lowercase();
    let value = m.g(3);
    // Leave existing simple readings with the legacy recognizer, unless it would lose a slash,
    // colon, underscore, internal dot, or a full alphanumeric field.
    let existing = [
        "rechnungsnummer",
        "auftragsnummer",
        "kundennummer",
        "vertragsnummer",
        "kontonummer",
        "steuer-id",
    ];
    if existing.contains(&name.as_str()) && value.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return None;
    }
    let document = matches!(name.as_str(), "ausweisnummer" | "passnummer" | "steuer-id");
    let spoken = if document && !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
        None
    } else {
        id_tokens::separated_words(value, spell_code, |ch| match ch {
            '/' => "Schrägstrich",
            ':' => "Doppelpunkt",
            '_' => "Unterstrich",
            '-' => "Bindestrich",
            '.' => "Punkt",
            _ => "",
        })
    };
    Some(spoken.map_or_else(|| m.all().into(), |s| label(m, &s)))
}

fn bank(m: &Match<'_>) -> Option<String> {
    let value = m.g(3);
    if !id_tokens::iban(value) {
        return None;
    }
    let compact: Vec<u8> = value.bytes().filter(u8::is_ascii_alphanumeric).collect();
    let words = compact
        .chunks(4)
        .map(|p| spell_code(std::str::from_utf8(p).unwrap()))
        .collect::<Vec<_>>()
        .join(", ");
    Some(label(m, &words))
}

pub(super) fn protect(text: &str, final_: &mut ProtectedText) -> R<String> {
    let t = BANK.sub_fn(text, |m| {
        Ok(final_.insert(bank(m).unwrap_or_else(|| m.all().into())))
    })?;
    let t = BIC.sub_fn(&t, |m| {
        let value = m.g(3);
        if m.g(2).trim().is_empty()
            && value.bytes().any(|b| b.is_ascii_lowercase())
            && !value.bytes().any(|b| b.is_ascii_digit())
        {
            return Ok(m.all().into());
        }
        let spoken = if id_tokens::bic(value) {
            label(m, &spell_code(m.g(3)))
        } else {
            m.all().into()
        };
        Ok(final_.insert(spoken))
    })?;
    FIELD.sub_fn(&t, |m| {
        Ok(match record(m) {
            None => m.all().into(),
            Some(spoken) => final_.insert(spoken),
        })
    })
}

pub(super) fn relevant(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["iban", "bic", "nummer", "-id"]
        .iter()
        .any(|cue| lower.contains(cue))
        && [&*BANK, &*BIC, &*FIELD]
            .iter()
            .any(|r| r.is_match(text).unwrap_or(false))
}
