//! Bounded Spanish agreement for directly quantified nouns and explicit marked ordinals.
use super::{numbers, quantities};
use crate::pyre::{re, LazyRe, Match, R};
use crate::romance::Number;
use std::borrow::Cow;

// Other ordinal-shaped tokens are left to the shared numeric scanner, which preserves
// the number before an attached marker rather than treating it as a decimal.
static ORDINAL: LazyRe = re!(
    r"(?<![\w.,/:+−%€$£¥\\-])([0-9]+)\.(º|ª|er)(?=[ \t  ]+[^\W\d_])";
    needs &[".º", ".ª", ".er"]
);

enum Gender {
    Masculine,
    Feminine,
}

fn next_noun(after: &str, singular_only: bool) -> Option<Gender> {
    let word: String = after
        .trim_start_matches([' ', '\t', '\u{a0}', '\u{202f}'])
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        .flat_map(char::to_lowercase)
        .collect();
    use Gender::*;
    Some(match word.as_str() {
        "día" | "mes" | "año" | "voto" | "caso" | "puesto" | "capítulo" => Masculine,
        "días" | "meses" | "años" | "votos" | "casos" | "puestos" | "capítulos"
            if !singular_only =>
        {
            Masculine
        }
        "persona" | "mujer" | "plaza" | "entrada" | "semana" | "casa" | "caja" | "vez"
        | "edición" | "ronda" => Feminine,
        "personas" | "mujeres" | "plazas" | "entradas" | "semanas" | "casas" | "cajas"
        | "veces" | "ediciones" | "rondas"
            if !singular_only =>
        {
            Feminine
        }
        _ => return None,
    })
}

pub(super) fn contextual_cardinal(number: &Number<'_>, after: &str) -> Option<String> {
    if number.leading_zeros || number.fraction.is_some() {
        return None;
    }
    let words = match next_noun(after, false)? {
        Gender::Masculine => numbers::apocope(&number.words),
        Gender::Feminine => quantities::feminine_head(&number.words),
    };
    if number.integer != 0 && number.integer.is_multiple_of(1_000_000) {
        Some(format!("{words} de"))
    } else {
        Some(words)
    }
}

const MASCULINE: [&str; 10] = [
    "primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo", "octavo", "noveno",
    "décimo",
];
const FEMININE: [&str; 10] = [
    "primera", "segunda", "tercera", "cuarta", "quinta", "sexta", "séptima", "octava", "novena",
    "décima",
];

fn ordinal(m: &Match<'_>) -> Option<&'static str> {
    let value = m.g(1);
    if value.starts_with('0') || preceded_by_amount(m.before()) {
        return None;
    }
    let n: usize = value.parse().ok()?;
    let index = n.checked_sub(1)?;
    match (m.g(2), next_noun(m.after(), true)?) {
        ("º" | "er", Gender::Masculine) if n == 1 => Some("primer"),
        ("º" | "er", Gender::Masculine) if n == 3 => Some("tercer"),
        ("º", Gender::Masculine) => MASCULINE.get(index).copied(),
        ("ª", Gender::Feminine) => FEMININE.get(index).copied(),
        _ => None,
    }
}

fn preceded_by_amount(before: &str) -> bool {
    let Some(token) = before.split_whitespace().next_back() else {
        return false;
    };
    token.ends_with(|c: char| {
        c.is_ascii_digit() || matches!(c, '€' | '$' | '£' | '¥' | '+' | '−' | '-')
    }) || matches!(
        token,
        "EUR" | "MXN" | "ARS" | "USD" | "GBP" | "JPY" | "CAD" | "AUD" | "BRL"
    )
}

pub(super) fn ordinals(text: &str) -> R<Cow<'_, str>> {
    if !ORDINAL.is_match(text)? {
        return Ok(Cow::Borrowed(text));
    }
    ORDINAL
        .sub_fn(text, |m| Ok(ordinal(m).unwrap_or(m.all()).into()))
        .map(Cow::Owned)
}
