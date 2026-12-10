//! Read only complete, explicitly labelled hourly intervals. No calendar or dose arithmetic.
use super::{plain_number, Text};
use crate::pyre::{re, LazyRe, Match, R};

// Keep unrecognized extensions together, but leave a sentence-ending period and later
// sentences for the normal pipeline. A period inside a decimal is not a delimiter.
static FIELD: LazyRe = re!(concat!(
    r"(?<![^;\n])([ \t]*(?i:frequency)[ \t]*:[ \t]*)",
    r"([qQ][0-9](?:[^.;!?\r\n]|\.(?=[^\s;!?]))*)"
); needs &[":"]);

fn count(s: &str) -> Option<u8> {
    if s.starts_with('0') || s.len() > 2 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn interval(s: &str) -> Option<String> {
    let hours = s.strip_prefix(['q', 'Q'])?.strip_suffix(['h', 'H'])?;
    if let Some((a, b)) = hours.split_once(['-', '–']) {
        if count(a)? >= count(b)? {
            return None;
        }
        Some(format!(
            "every {} to {} hours",
            plain_number(a),
            plain_number(b)
        ))
    } else {
        let unit = if count(hours)? == 1 { "hour" } else { "hours" };
        Some(format!("every {} {unit}", plain_number(hours)))
    }
}

fn reading(m: &Match<'_>) -> Option<String> {
    let mut parts = m.g(2).split_ascii_whitespace();
    let interval = interval(parts.next()?)?;
    let qualifier = match (parts.next(), parts.next()) {
        (None, None) => "",
        (Some("PRN"), None) => " as needed",
        _ => return None,
    };
    Some(format!("{}{interval}{qualifier}", m.g(1)))
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&FIELD, |m| reading(m).unwrap_or_else(|| m.all().into()))
}
