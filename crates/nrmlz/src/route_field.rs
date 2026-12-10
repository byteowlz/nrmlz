//! A route is explicit only when a complete field, not a prose substring, names it.
use crate::protected::ProtectedText;
use crate::pyre::{re, LazyRe, Match, R};

// Keep a slash list in one match, but never turn the slash into an inferred conjunction.
pub(crate) static FIELD: LazyRe = re!(concat!(
    r"(?<![^;\n])([ \t]*)((?i:Route|Applikationsweg|Vía|Via))([ \t]*:[ \t]*)",
    r"([A-Za-z](?:\.[ \t]*)?[A-Za-z]\.?(?:[ \t]*/[ \t]*[A-Za-z](?:\.[ \t]*)?[A-Za-z]\.?)*)(?=[ \t]*(?:[;!?\n]|$))"
); needs &[":"]);

pub(crate) fn render(
    m: &Match<'_>,
    label: &str,
    reading: impl FnOnce(&str) -> Option<&'static str>,
) -> Option<String> {
    if m.g(2).to_lowercase() != label {
        return None;
    }
    let value = m.g(4);
    if value.contains('/') {
        return Some(m.all().into());
    }
    // Compact codes must be uppercase. In particular English "im" in ordinary input is not IM.
    let bare = value.trim_end_matches('.');
    if !bare.contains('.') && bare.bytes().any(|b| !b.is_ascii_uppercase()) {
        return Some(m.all().into());
    }
    let code: String = bare
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let Some(spoken) = reading(&code) else {
        return Some(m.all().into());
    };
    let period = if value.ends_with('.')
        && !(bare.contains('.') && m.after().trim_start_matches([' ', '\t']).starts_with(';'))
    {
        "."
    } else {
        ""
    };
    Some(format!("{}{}{}{spoken}{period}", m.g(1), m.g(2), m.g(3)))
}

pub(crate) fn protect(
    text: &str,
    protected: &mut ProtectedText,
    label: &str,
    reading: impl Fn(&str) -> Option<&'static str>,
) -> R<String> {
    FIELD.sub_fn(text, |m| {
        Ok(match render(m, label, &reading) {
            Some(value) if value.ends_with('.') => {
                let body = value.strip_suffix('.').unwrap();
                format!("{}.", protected.insert(body.to_owned()))
            }
            Some(value) => protected.insert(value),
            None => m.all().into(),
        })
    })
}
