//! Country-scoped numbered laws, decrees and Mexican NOM identifiers. No validity lookup.
use super::{domain::Locale, Rules};
use crate::protected::ProtectedText;
use crate::pyre::{re, LazyRe, Match, R};

// Scan broadly, then validate the entire candidate in the jurisdiction-specific reader.
macro_rules! locator_tail {
    () => {
        r"(?:[ \t]+/[ \t]*(?=[0-9])|/(?:[ \t]+(?=[0-9]))?|[\w#@+%=&−–—-]|[.:?](?=\w)|,(?=[0-9])|\([\w/-]*\)?)*"
    };
}

static INSTRUMENT: LazyRe = re!(concat!(
    r"(?<![\w/.-])(?i:(Real[ \t]+Decreto|Decreto[ \t]+legislativo|Decreto-Lei|Decreto|legge|Ley|Lei))",
    r"[ \t]+(?:(n\.[º°]|n[º°]|n\.)[ \t]+)?([0-9][0-9.]*[ \t]*/[ \t]*",
    locator_tail!(), ")"
); needs &["/"]);
static NOM: LazyRe = re!(concat!(r"(?<![\w/.-])NOM-([0-9]", locator_tail!(), ")"); needs &["NOM-"]);

pub(super) fn relevant(text: &str) -> R<bool> {
    Ok(INSTRUMENT.is_match(text)? || NOM.is_match(text)?)
}

fn year(rules: &dyn Rules, s: &str) -> Option<String> {
    if s.len() != 4 || s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rules.cardinal(s.parse().ok()?)
}

fn number(rules: &dyn Rules, s: &str) -> Option<String> {
    // Only the Brazilian numbered law grammar accepts explicitly grouped thousands here.
    let digits = if rules.domain_locale() == Locale::PtBr {
        super::ungroup(s, '.')?
    } else {
        s.to_owned()
    };
    if digits.len() > 9 || !super::ascii_digits(&digits) {
        return None;
    }
    if digits.len() > 1 && digits.starts_with('0') {
        super::digits(&digits, rules)
    } else {
        rules.cardinal(digits.parse().ok()?)
    }
}

fn instrument(rules: &dyn Rules, m: &Match<'_>) -> Option<String> {
    use Locale::*;
    let heading = m.g(1);
    let key = heading
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ");
    let (label, join) = match (rules.domain_locale(), key.as_str(), m.g(2)) {
        (EsEs, "ley" | "real decreto", "") | (EsAr, "decreto", "") => ("", " barra "),
        (It, "legge" | "decreto legislativo", "n.") => (" numero", " del "),
        (PtPt, "lei" | "decreto-lei", "n.º") | (PtBr, "lei" | "decreto", "nº" | "n.º") => {
            (" número", " barra ")
        }
        _ => return None,
    };
    let (n, y) = m.g(3).split_once('/')?;
    Some(format!(
        "{heading}{label} {}{join}{}",
        number(rules, n)?,
        year(rules, y)?
    ))
}

fn nom(rules: &dyn Rules, m: &Match<'_>) -> Option<String> {
    if rules.domain_locale() != Locale::EsMx {
        return None;
    }
    let mut parts = m.g(1).split('-');
    let n = parts.next()?;
    if n.len() != 3 || !super::ascii_digits(n) || parts.next()? != "STPS" {
        return None;
    }
    let y = year(rules, parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some(format!(
        "norma oficial mexicana {} ese te pe ese {y}",
        super::digits(n, rules)?
    ))
}

pub(super) fn protect(rules: &dyn Rules, text: &str, protected: &mut ProtectedText) -> R<String> {
    let t = INSTRUMENT.sub_fn(text, |m| {
        Ok(protected.insert(instrument(rules, m).unwrap_or_else(|| m.all().into())))
    })?;
    NOM.sub_fn(&t, |m| {
        Ok(protected.insert(nom(rules, m).unwrap_or_else(|| m.all().into())))
    })
}
