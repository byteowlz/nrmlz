//! One shared mass unit, never an inferred dose or a conversion between units.
use super::{attached, parse, Number, Rules};
use crate::protected::ProtectedText;
use crate::pyre::{LazyRe, Match, Re, R};
use std::sync::LazyLock;

// Capture more than we can speak: otherwise the scalar and rate passes could
// consume an endpoint of a malformed chain. A unit on the left is a veto too.
const DASHES: [char; 4] = ['-', '–', '−', '—'];
static CANDIDATE: LazyRe = LazyLock::new(|| {
    let space = r"[ \t  ]";
    let value = format!(r"(?:[0-9]+{space}+)*[.,]?[0-9][0-9.,]*");
    let unit = r"(?:mcg|[mkµμ]?g|[md]?[Ll]|UI|IU|lb|oz|[cmk]?m)";
    let separator = format!(r"(?:[-–−—/]{space}*)+");
    // Keep an extra separator in the numeric field (1–2– mg), and an
    // attached locator in the unit field. Neither can pass endpoint/unit validation.
    let chain = format!(r"(?:{value}(?:{space}*{unit})?{space}*{separator})*{value}");
    Re::new(&format!(
        r"({chain}(?:{space}*{separator})?)(?:{space}*({unit}(?:#[A-Za-z0-9_-]+)?))?"
    ))
});

pub(super) fn relevant(text: &str) -> bool {
    text.contains('g') && text.contains(DASHES)
}

pub(super) fn protect(locale: &dyn Rules, text: &str, protected: &mut ProtectedText) -> R<String> {
    CANDIDATE.sub_fn(text, |m| {
        // A word like "gramos" isn't the symbol g.
        if !relevant(m.all()) || (m.g(2) == "g" && m.after().starts_with(char::is_lowercase)) {
            return Ok(m.all().into());
        }
        Ok(protected.insert(reading(locale, m).unwrap_or_else(|| m.all().into())))
    })
}

fn endpoint<'a>(locale: &dyn Rules, raw: &'a str) -> Option<Number<'a>> {
    let raw = raw.trim();
    let decimal = locale.decimal().0;
    if !raw.chars().all(|c| c.is_ascii_digit() || c == decimal) {
        return None;
    }
    let number = parse(raw, locale)?;
    (!number.leading_zeros).then_some(number)
}

fn reading(locale: &dyn Rules, m: &Match<'_>) -> Option<String> {
    if attached(m.before(), m.after())
        || m.before()
            .trim_end()
            .ends_with(['<', '>', '=', '≤', '≥', '/', '+', '−', '#'])
        || m.after().trim_start().starts_with('/')
    {
        return None;
    }
    let unit = m.get(2)?;
    let (low, high) = m.g(1).split_once(['–', '-'])?;
    let low = endpoint(locale, low)?;
    let high = endpoint(locale, high)?;
    // Compare fractional digits exactly; e.g. .10 == .1 but retain the
    // written trailing zero in speech. Never round via a float.
    fn key<'a>(n: &Number<'a>) -> (u64, &'a str) {
        (n.integer, n.fraction.unwrap_or("").trim_end_matches('0'))
    }
    if key(&low) >= key(&high) {
        return None;
    }
    Some(format!("{} a {}", low.words, locale.quantity(unit, high)?))
}
