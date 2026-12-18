//! Measurement units use case-sensitive symbols and singular rate denominators.
use std::sync::LazyLock;

use super::{escape, plain_number, tables, Text, UNSIGNED};
use crate::pyre::{Re, R};

pub(super) fn alternatives(require_space: bool) -> String {
    let mut entries = tables::UNITS.to_vec();
    entries.sort_by_key(|u| std::cmp::Reverse(u.0.len()));
    entries
        .into_iter()
        .map(|(key, _, _, space)| {
            // A bare “in” is a preposition; require the written inch abbreviation.
            let key = match (require_space, key) {
                (true, "in") => r"in\.".to_owned(),
                (true, "sq ft" | "sq m") => {
                    let symbol = &key[3..];
                    format!(r"sq(?:\.(?:[ \t]*|-)|[ \t]+|-){symbol}\.?")
                }
                (true, "ft" | "oz") => format!(r"{key}\.?"),
                _ => escape(key),
            };
            if require_space && space {
                format!(r"(?<=[ \t]){key}")
            } else {
                key
            }
        })
        .collect::<Vec<_>>()
        .join("|")
}

static BATTERY_VOLTAGE: crate::pyre::LazyRe =
    crate::pyre::re!(r"(?<![\w.])([0-9]+(?:\.[0-9]+)?)V(?=[ \t]+batter(?:y|ies)\b)");
// A slash extension must belong to the rate or remain literal with it.
// In particular, do not compose a second denominator onto an existing rate.
static DATA_RATE: LazyLock<Re> = LazyLock::new(|| {
    Re::new(&format!(
        r"(?<![\w.,/])[+-]?(?:(?:{UNSIGNED})(?:[ \t]*[-–—/][ \t]*(?:{UNSIGNED}))?|[0-9]*[{glyphs}])(?:[ \t]*|-)[kMGT](bit|[bB])(ps)?((?:[ \t]*/[ \t]*(?:[\w+-]|[.:](?=\w))*)+)",
        glyphs = super::fractions::GLYPHS,
    )).needs(&["/"])
});

static UNIT: LazyLock<Re> = LazyLock::new(|| {
    let alt = alternatives(true);
    let denom = alternatives(false);
    Re::new(&format!(
        r"(?<![\w.,])([+-]?(?:{UNSIGNED}))([ \t]*|-(?=sq(?:[. \t-]|ft)|ft[²2]|m[²2]|[kMGT][bB]))({alt})(?:/({denom}))?(?![\w/])"
    ))
});
static UNIT_RANGE: LazyLock<Re> = LazyLock::new(|| {
    let alt = alternatives(true);
    let denom = alternatives(false);
    Re::new(&format!(
        r"(?<![\w.,-])([+-]?(?:{UNSIGNED}))[ \t]*[-–—][ \t]*([+-]?(?:{UNSIGNED}))([ \t]*)({alt})(?:/({denom}))?(?![\w/])"
    ))
});

pub(super) fn lookup(key: &str) -> Option<(&'static str, &'static str, bool)> {
    // Callers supply a matched numerator, including the dotted area aliases.
    let key = match key
        .strip_prefix("sq")
        .map(|s| s.trim_matches(['.', ' ', '\t', '-']))
    {
        Some("ft") => "sq ft",
        Some("m") => "sq m",
        _ => key,
    };
    table_entry(key)
}

fn table_entry(key: &str) -> Option<(&'static str, &'static str, bool)> {
    tables::UNITS
        .iter()
        .find(|u| u.0 == key)
        .map(|u| (u.1, u.2, u.3))
}

pub(super) fn is_one(number: &str) -> bool {
    let n = number.trim_start_matches(['-', '+']).replace(',', "");
    let (whole, frac) = n.split_once('.').unwrap_or((&n, ""));
    whole.parse::<u64>().ok() == Some(1) && frac.chars().all(|c| c == '0')
}

// A following noun can make an area attributive even without a hyphen.
// Don't infer this from any following word ("900 sq ft of storage").
static AREA_NOUN: crate::pyre::LazyRe = crate::pyre::re!(
    r"\A[ \t]+(?:apartment|studio|loft|condo|house|home|flat|office|room|suite|warehouse|garage|lot|building|unit|space|plot|garden|shop|store|cabin|kitchen|bedroom|bathroom|tent|table|panel|rug)s?\b"
);

fn reading(
    number: &str,
    space: &str,
    unit: &str,
    denominator: Option<&str>,
    tail: &str,
) -> Option<String> {
    let (singular, plural, needs_space) =
        lookup(unit).or_else(|| lookup(unit.trim_end_matches('.')))?;
    if needs_space && space.is_empty() {
        return None;
    }
    let area_modifier = matches!(singular, "square foot" | "square meter")
        && denominator.is_none()
        && AREA_NOUN.is_match(tail).unwrap_or(false);
    let mut out = (if area_modifier || space == "-" || is_one(number) {
        singular
    } else {
        plural
    })
    .to_owned();
    if let Some(d) = denominator {
        out += " per ";
        out += lookup(d)?.0;
    }
    Some(out)
}

// Match the complete compact-unit chain before a slash rate can consume
// the separator as a malformed extension. Validate each end with UNIT.
static REPEATED: LazyLock<Re> = LazyLock::new(|| {
    let symbol = r"(?:sq\.?[ \t]+(?:ft|m)|[A-Za-zµμ°²³]+)(?:/[A-Za-z0-9]*)*";
    let end = format!(r"(?:{UNSIGNED})[ \t]*{symbol}");
    Re::new(&format!(
        r"(?<![\w.,/+$£€–—-]){end}(?:[ \t]*[-–—][ \t]*{end})+(?:[ \t]*[-–—][ \t]*(?:{UNSIGNED}))?(?![\w/]|[-–—][0-9])"
    ))
    .needs(&["-", "–", "—"])
});

struct Endpoint<'a> {
    value: (u64, &'a str),
    symbol: &'a str,
    spoken: String,
}

fn endpoint(raw: &str) -> Option<Endpoint<'_>> {
    let m = UNIT.match_at(raw.trim(), 0).ok()??;
    if !m.after().is_empty() {
        return None;
    }
    let number = m.g(1);
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let whole = whole.replace(',', "");
    if whole.len() > 1 && whole.starts_with('0') {
        return None;
    }
    let integer = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let unit = reading(number, m.g(2), m.g(3), m.get(4), "")?;
    let symbol = m.all()[number.len()..].trim_start();
    Some(Endpoint {
        value: (integer, fraction.trim_end_matches('0')),
        symbol,
        spoken: format!("{} {unit}", plain_number(number)),
    })
}

fn repeated(m: &crate::pyre::Match<'_>) -> Option<String> {
    let mut ends = m.all().split(['-', '–', '—']);
    let low = endpoint(ends.next()?)?;
    let right = ends.next()?;
    let Some(high) = endpoint(right) else {
        return right.contains('/').then(|| m.all().into());
    };
    if ends.next().is_some() {
        return Some(m.all().into());
    }
    // Compare the exact decimal values, not rounded floating-point numbers.
    if low.symbol != high.symbol
        || low.value >= high.value
        || m.after().trim_start().starts_with(['=', '/', '+', '-'])
        || m.before().trim_end().ends_with(['=', '/', '+', '-'])
    {
        return None;
    }
    Some(format!("{} to {}", low.spoken, high.spoken))
}

pub(super) fn structured(t: &mut Text) -> R<()> {
    t.recognize(&REPEATED, repeated)?;
    t.recognize(&DATA_RATE, |m| {
        let supported = m.get(2).is_none()
            && if m.g(1) == "bit" {
                m.g(3) == "/s"
            } else {
                m.g(3)
                    .strip_prefix('/')
                    .and_then(table_entry)
                    .is_some_and(|(unit, _, _)| !unit.contains(" per "))
            };
        (!supported).then(|| m.all().to_owned())
    })
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&BATTERY_VOLTAGE, |m| {
        format!("{} volt", plain_number(m.g(1)))
    })?;
    t.apply_with_tail(&UNIT_RANGE, |m, tail| {
        reading(m.g(2), m.g(3), m.g(4), m.get(5), "")
            .map(|u| {
                format!(
                    "{} to {} {u}{}",
                    plain_number(m.g(1)),
                    plain_number(m.g(2)),
                    super::terminal_dot_with_tail(m, tail)
                )
            })
            .unwrap_or_else(|| m.all().to_owned())
    })?;
    t.apply_with_tail(&UNIT, |m, tail| {
        reading(m.g(1), m.g(2), m.g(3), m.get(4), tail)
            .map(|u| {
                format!(
                    "{} {u}{}",
                    plain_number(m.g(1)),
                    super::terminal_dot_with_tail(m, tail)
                )
            })
            .unwrap_or_else(|| m.all().to_owned())
    })
}

pub fn units(text: &str) -> R<String> {
    Text::standalone(text, &[structured, apply])
}
