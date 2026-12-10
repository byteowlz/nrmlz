//! Whole, explicitly written mass/IU dose rates and volume concentrations.
use crate::pyre::{LazyRe, Match, Re};
use std::sync::LazyLock;

// Capture possible grouped/decimal input; each locale validates its own numeric notation.
// An unsupported or empty denominator stays in the same candidate as the amount.
const AMOUNT: &str =
    r"[+−-]?(?:[0-9](?:[0-9.,]*[0-9])?|[.,][0-9]+)(?:[ \t  ]+[0-9](?:[0-9.,]*[0-9])?)*";
const BOUNDARY: &str = r"(?<![\w.,/+−-])";

pub(crate) static RATE: LazyRe = LazyLock::new(|| {
    Re::new(&format!(
        r"{BOUNDARY}({AMOUNT})[ \t  ]*((?:mg|µg|μg|mcg|IE|IU|UI)/kg)((?:/[\w-]*)+)(?![\w/-]|\.[\w])"
    ))
    .needs(&["/kg/"])
});

// A measured denominator may separate the slash from the unit (10 mg/5 mL).
pub(crate) const VOLUME_MARKS: &[&str] = &["mL", "ml", "dL", "dl"];
pub(crate) static CONCENTRATION: LazyRe = LazyLock::new(|| {
    Re::new(&format!(
        r"{BOUNDARY}((?:[<>=≤≥](?:[ \t]*[<>=≤≥])*[ \t]*)?{AMOUNT}(?:[ \t]*[/−–-][ \t]*[0-9][0-9.,]*)*)[ \t  ]*(mg|µg|μg|mcg|IE|IU|UI)[ \t]*/[ \t]*(?:({AMOUNT}(?:[ \t]*[/−–-][ \t]*[0-9][0-9.,]*)*)[ \t  ]*)?(m[Ll]|d[Ll])((?:[ \t]*/[\w-]*|[-.][\w-]+)*)(?![\w/-]|\.[\w])"
    )).needs(VOLUME_MARKS)
});

#[derive(Clone, Copy)]
pub(crate) enum Denominator {
    KilogramMinute,
    KilogramHour,
    Milliliter,
    Deciliter,
}

impl Denominator {
    pub(crate) fn is_volume(self) -> bool {
        matches!(self, Self::Milliliter | Self::Deciliter)
    }
}

pub(crate) struct WrittenUnit<'a> {
    pub mass: &'a str,
    pub per: Denominator,
    pub volume: Option<&'a str>,
}

// A denominator here is an explicit positive ungrouped decimal, not an instruction to divide.
// Validate digit strings directly; floating point must not round away printed precision.
fn positive_volume(s: &str, decimal: char) -> bool {
    let (whole, fraction) = s
        .split_once(decimal)
        .map_or((s, None), |(a, b)| (a, Some(b)));
    let digits = |part: &str| {
        !part.is_empty() && part.len() <= 12 && part.bytes().all(|b| b.is_ascii_digit())
    };
    digits(whole)
        && (whole.len() == 1 || !whole.starts_with('0'))
        && fraction.is_none_or(digits)
        && s.bytes().any(|b| (b'1'..=b'9').contains(&b))
}

pub(crate) fn rate<'a>(m: &Match<'a>) -> Option<WrittenUnit<'a>> {
    let denominator = match m.g(3) {
        "/min" => Denominator::KilogramMinute,
        "/h" => Denominator::KilogramHour,
        _ => return None,
    };
    Some(WrittenUnit {
        mass: m.g(2).strip_suffix("/kg")?,
        per: denominator,
        volume: None,
    })
}

pub(crate) fn concentration<'a>(m: &Match<'a>, decimal: char) -> Option<WrittenUnit<'a>> {
    if !m.g(5).is_empty() {
        return None;
    }
    let volume = m.get(3);
    if volume.is_some_and(|s| !positive_volume(s, decimal) || !matches!(m.g(4), "ml" | "mL")) {
        return None;
    }
    let denominator = match m.g(4) {
        "mL" | "ml" => Denominator::Milliliter,
        "dL" | "dl" => Denominator::Deciliter,
        _ => return None,
    };
    Some(WrittenUnit {
        mass: m.g(2),
        per: denominator,
        volume,
    })
}

/// Separate literal sign notation without interpreting or evaluating the value.
pub(crate) fn sign(s: &str) -> (&str, &str) {
    if let Some(rest) = s.strip_prefix(['+', '-', '−']) {
        (&s[..s.len() - rest.len()], rest)
    } else {
        ("", s)
    }
}
