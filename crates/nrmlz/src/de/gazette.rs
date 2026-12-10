//! Bounded Bundesgesetzblatt identities: keep page and issue references distinct.
use crate::protected::ProtectedText;
use crate::pyre::{re, LazyRe, Match, R};

static GAZETTE: LazyRe = re!(concat!(
    r"(?<![\w./])(?:(Vgl\.)[ \t]+)?BGBl\.[ \t]+(?:([0-9]+)[ \t]+)?([IVXLCDM]+)[ \t]+",
    r"(Nr\.|S\.)[ \t]+([0-9](?:[\w/:–—-]|\.[\w/:–—-])*)(?![\w/:-])"
); needs &["BGBl."]);

fn render(m: &Match<'_>) -> R<Option<String>> {
    let part = match m.g(3) {
        "I" => "eins",
        "II" => "zwei",
        _ => return Ok(None),
    };
    let number = m.g(5);
    if number.len() > 12 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    let mut out = if m.get(1).is_some() {
        "Vergleiche Bundesgesetzblatt"
    } else {
        "Bundesgesetzblatt"
    }
    .to_owned();
    if let Some(year) = m.get(2) {
        if year.len() != 4 || year.starts_with('0') {
            return Ok(None);
        }
        let Ok(value) = year.parse() else {
            return Ok(None);
        };
        out.push(' ');
        out.push_str(&crate::num::de::year(value));
    }
    let kind = if m.g(4) == "Nr." { "Nummer" } else { "Seite" };
    let field = super::domain::docket_number(number)?;
    Ok(Some(format!("{out} Teil {part} {kind} {field}")))
}

pub(super) fn protect(text: &str, protected: &mut ProtectedText) -> R<String> {
    GAZETTE.sub_fn(text, |m| {
        Ok(protected.insert(render(m)?.unwrap_or_else(|| m.all().into())))
    })
}
