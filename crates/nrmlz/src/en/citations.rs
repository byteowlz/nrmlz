//! Structured U.S. statutory/regulatory identifiers. Match the complete candidate before accepting its shape.
use super::{sequence_component, terminal_dot_with_tail, Text};
use crate::pyre::{re, LazyRe, Match, R};

// A dash joining two tokens is part of the citation, even when either endpoint is unsupported.
// A final period is captured so the parser can distinguish it from a dotted identifier component.
static SECTION: LazyRe = re!(concat!(
    r"(?<![\w./-])(?:(?:([0-9]+)[ \t]+)?(U\.S\.C\.|CFR|C\.F\.R\.)[ \t]+)?",
    r"(§{1,2})[ \t]*([0-9][\w()./:]*(?:[ \t]*[-–—][ \t]*[\w()./:]+)*)",
    r"(?:([ \t]+et[ \t]+seq\.)(?!\w))?"
); needs &["§"]);

pub(super) fn integer_component(s: &str) -> Option<String> {
    (s.len() <= 12 && !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| sequence_component(s))
}

fn identifier(s: &str) -> Option<String> {
    let (main, mut trailing) = s.split_once('(').map_or((s, None), |(a, b)| (a, Some(b)));
    let mut parts = main.split('.');
    let mut out = integer_component(parts.next()?)?;
    for component in parts {
        if component.is_empty()
            || component.len() > 12
            || !component.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        out.push_str(" point ");
        out.push_str(&crate::num::en::digits(component));
    }
    while let Some(rest) = trailing {
        let (part, remainder) = rest.split_once(')')?;
        let label = if part.len() == 1 && part.as_bytes()[0].is_ascii_alphabetic() {
            part.to_ascii_uppercase()
        } else {
            integer_component(part)?
        };
        out.push_str(" subdivision ");
        out.push_str(&label);
        trailing = if remainder.is_empty() {
            None
        } else {
            Some(remainder.strip_prefix('(')?)
        };
    }
    Some(out)
}

fn render(m: &Match<'_>, tail: &str) -> Option<String> {
    let token = m.g(4);
    let (token, dot) = token.strip_suffix('.').map_or((token, ""), |s| (s, "."));
    let mut parts = token.split(['-', '–', '—']).map(str::trim);
    let mut spoken = identifier(parts.next()?)?;
    if let Some(end) = parts.next() {
        if parts.next().is_some() {
            return None;
        }
        spoken = format!("{spoken} to {}", identifier(end)?);
    }
    let section = if m.g(3) == "§§" {
        "sections"
    } else {
        "section"
    };
    let mut out = String::new();
    if let Some(title) = m.get(1) {
        out.push_str(&integer_component(title)?);
        out.push(' ');
    }
    match m.g(2) {
        "U.S.C." => out.push_str("U S C "),
        "CFR" | "C.F.R." => out.push_str("C F R "),
        _ => {}
    }
    out.push_str(section);
    out.push(' ');
    out.push_str(&spoken);
    if m.get(5).is_some() {
        if !dot.is_empty() {
            return None;
        }
        out.push_str(" and following");
        out.push_str(terminal_dot_with_tail(m, tail));
    } else {
        out.push_str(dot);
    }
    Some(out)
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply_with_tail(&SECTION, |m, tail| {
        render(m, tail).unwrap_or_else(|| m.all().into())
    })
}
