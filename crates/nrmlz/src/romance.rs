//! Shared token boundaries, decimal syntax and calendar validation for regional Romance rules.
pub(crate) mod amount;
pub(crate) mod domain;
mod instrument;
mod mass_range;

use crate::dose_rate;
use crate::pyre::{re, LazyRe, Match};
use std::borrow::Cow;
use unicode_normalization::{is_nfc, UnicodeNormalization};

pub(crate) trait Rules {
    fn cardinal(&self, n: u64) -> Option<String>;
    fn domain_locale(&self) -> domain::Locale;
    fn feminine_cardinal(&self, n: u64) -> Option<String> {
        self.cardinal(n)
    }
    fn marked_ordinals<'a>(&self, text: &'a str) -> crate::pyre::R<Cow<'a, str>> {
        Ok(Cow::Borrowed(text))
    }
    fn contextual_cardinal(&self, number: Number<'_>, _after: &str) -> String {
        number.words
    }
    fn decimal(&self) -> (char, char, &'static str);
    fn positive(&self) -> &'static str;
    fn negative(&self) -> &'static str {
        "menos"
    }
    fn money(&self, mark: &str, number: Number<'_>) -> Option<String>;
    fn quantity(&self, unit: &str, number: Number<'_>) -> Option<String>;
    fn date(&self, date: Date) -> Option<String>;
    fn clock(&self, hour: u64, minute: u64) -> Option<String>;
}

pub(crate) fn canonical_input(text: &str) -> Cow<'_, str> {
    if is_nfc(text) {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(text.nfc().collect())
    }
}

static ADDRESS: LazyRe = re!(r#"(?i:https?://|www\.)[^\s<>\"'`()¿¡]+|[\w.+%-]+@(?:[\w-]+\.)+[\w-]+"#; needs &["@", "://", "."]);

// Capture a whole numeric candidate even if invalid for this locale. Never feed a rejected
// date, money amount, range, identifier or foreign number format back into a generic pass.
static TOKEN: LazyRe = re!(concat!(
    r"([+−-])?((?:R\$|[€$£¥]|EUR\b|MXN\b|ARS\b|USD\b|GBP\b|JPY\b|CAD\b|AUD\b|BRL\b)[ \t  ]*)?([+−-])?",
    r"([.,]?[0-9]+(?:(?:[.,:/+−-]+|[ \t  ]+(?:[/+−-][ \t  ]*)?|[/+−-][ \t  ]+)[0-9]+)*)",
    r"(?:[ \t  ]*(R\$|[€$£¥%]|(?:EUR|MXN|ARS|USD|GBP|JPY|CAD|AUD|BRL|mg/d[Ll]|mg/kg|µg/kg|μg/kg|mcg/kg|UI/kg|mmHg|µg|μg|mcg|UI|km/h|km|kg|mg|g|m|cm|mm|ml|mL|l|L|h|min|s|°C|°F)\b))?"
));

pub(crate) fn normalize(locale: &dyn Rules, text: &str) -> String {
    try_normalize(locale, text).unwrap_or_else(|_| text.into())
}

fn try_normalize(locale: &dyn Rules, text: &str) -> crate::pyre::R<String> {
    let preserve_addresses = ADDRESS.is_match(text)?;
    let has_concentration = dose_rate::CONCENTRATION.is_match(text)?;
    let has_field = crate::route_field::FIELD.is_match(text)?;
    let has_instrument = instrument::relevant(text)?;
    let has_range = mass_range::relevant(text);
    if !preserve_addresses && !has_concentration && !has_field && !has_instrument && !has_range {
        return normalize_spans(locale, text);
    }
    let mut protected = crate::protected::ProtectedText::new(text);
    let mut t = Cow::Borrowed(text);
    if has_field {
        t = locale
            .domain_locale()
            .protect_route_fields(&t, &mut protected)?
            .into();
    }
    if preserve_addresses {
        t = ADDRESS
            .sub_fn(&t, |m| Ok(protected.insert(m.all().into())))?
            .into();
    }
    if has_instrument {
        t = instrument::protect(locale, &t, &mut protected)?.into();
    }
    if has_range {
        t = mass_range::protect(locale, &t, &mut protected)?.into();
    }
    if has_concentration {
        t = dose_rate::CONCENTRATION
            .sub_fn(&t, |m| {
                let final_text = expand_compound_amount(
                    locale,
                    m,
                    dose_rate::concentration(m, locale.decimal().0),
                )
                .unwrap_or_else(|| m.all().into());
                Ok(protected.insert(final_text))
            })?
            .into();
    }
    normalize_spans(locale, &t).map(|t| protected.restore(&t))
}

fn normalize_spans(locale: &dyn Rules, text: &str) -> crate::pyre::R<String> {
    let t = dose_rate::RATE.sub_fn(text, |m| {
        Ok(expand_compound_amount(locale, m, dose_rate::rate(m)).unwrap_or_else(|| m.all().into()))
    })?;
    let t = domain::expand(locale, &t)?;
    TOKEN.sub_fn(&locale.marked_ordinals(&t)?, |m| {
        Ok(expand(locale, m).unwrap_or_else(|| m.all().into()))
    })
}

fn expand_compound_amount(
    locale: &dyn Rules,
    m: &Match<'_>,
    unit: Option<dose_rate::WrittenUnit<'_>>,
) -> Option<String> {
    let dose_rate::WrittenUnit {
        mass: unit,
        per: denominator,
        volume,
    } = unit?;
    let (bound, value) =
        crate::comparison::split(m.g(1), locale.domain_locale().comparison_language())?;
    let (sign, value) = dose_rate::sign(value);
    let reading = locale.quantity(unit, parse(value, locale)?)?;
    let denominator = if let Some(value) = volume {
        let volume = locale.quantity("mL", parse(value, locale)?)?;
        let per = if locale.domain_locale() == domain::Locale::It {
            "per"
        } else {
            "por"
        };
        Cow::Owned(format!("{per} {volume}"))
    } else {
        Cow::Borrowed(locale.domain_locale().quantity_denominator(denominator))
    };
    let sign = match sign {
        "+" => locale.positive(),
        "-" | "−" => locale.negative(),
        _ => "",
    };
    let spoken = if sign.is_empty() {
        format!("{reading} {denominator}")
    } else {
        format!("{sign} {reading} {denominator}")
    };
    Some(crate::comparison::qualify(bound, spoken))
}

fn expand(locale: &dyn Rules, m: &Match<'_>) -> Option<String> {
    if attached(m.before(), m.after()) || (m.get(1).is_some() && m.get(3).is_some()) {
        return None;
    }
    let value = m.get(4)?;
    let prefix = m.g(2).trim();
    let suffix = m.g(5);
    let sign = match (m.g(1), m.g(3)) {
        ("-" | "−", _) | (_, "-" | "−") => locale.negative(),
        ("+", _) | (_, "+") => locale.positive(),
        _ => "",
    };
    let number = || parse(value, locale);
    let spoken = match (prefix, suffix) {
        ("", "") if value.contains([':', '/', '-']) => {
            if !sign.is_empty() {
                return None;
            }
            structural(locale, value, m.after())?
        }
        ("", "") => locale.contextual_cardinal(number()?, m.after()),
        ("", suffix) => locale.quantity(suffix, number()?)?,
        (prefix, "") => locale.money(prefix, number()?)?,
        _ => return None,
    };
    if sign.is_empty() {
        Some(spoken)
    } else {
        Some(format!("{sign} {spoken}"))
    }
}

fn structural(locale: &dyn Rules, value: &str, after: &str) -> Option<String> {
    if value.contains(':') {
        if has_time_suffix(after) {
            None
        } else {
            let (hour, minute) = parse_clock(value)?;
            locale.clock(hour, minute)
        }
    } else {
        locale.date(parse_date(value)?)
    }
}

// A punctuation mark between alphanumerics can be internal to a code, URL or broken numeric token.
// Periods/commas at sentence boundaries are not part of the token.
fn blocked(mut near: impl Iterator<Item = char>) -> bool {
    let Some(c) = near.next() else {
        return false;
    };
    if c.is_alphanumeric()
        || matches!(
            c,
            '_' | '@' | '/' | '\\' | '-' | '+' | '−' | '€' | '$' | '£' | '¥' | '%'
        )
    {
        return true;
    }
    matches!(c, '.' | ',' | ':')
        && near
            .find(|&p| !matches!(p, '.' | ',' | ':'))
            .is_some_and(char::is_alphanumeric)
}

fn attached(before: &str, after: &str) -> bool {
    blocked(before.chars().rev()) || blocked(after.chars())
}

fn has_time_suffix(after: &str) -> bool {
    let after = after.trim_start_matches([' ', '\t', '\u{a0}', '\u{202f}']);
    let token = after
        .chars()
        .take_while(|c| c.is_alphabetic() || *c == '.')
        .collect::<String>();
    matches!(
        token.to_ascii_lowercase().as_str(),
        "am" | "pm"
            | "a.m"
            | "p.m"
            | "am."
            | "pm."
            | "a.m."
            | "p.m."
            | "utc"
            | "gmt"
            | "z"
            | "utc."
            | "gmt."
            | "z."
    ) || ["a. m.", "p. m."].iter().any(|p| {
        after
            .get(..p.len())
            .is_some_and(|s| s.eq_ignore_ascii_case(p))
    })
}

fn parse_clock(value: &str) -> Option<(u64, u64)> {
    let (h, m) = value.split_once(':')?;
    let (hour, minute) = (component(h, 1, 2)?, component(m, 2, 2)?);
    (hour < 24 && minute < 60).then_some((hour, minute))
}

pub(crate) struct Date {
    pub year: u64,
    pub month: usize,
    pub day: u64,
}

fn component(s: &str, min: usize, max: usize) -> Option<u64> {
    ((min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

fn parse_date(value: &str) -> Option<Date> {
    let (y, m, d) = if value.contains('/') {
        let (d, rest) = value.split_once('/')?;
        let (m, y) = rest.split_once('/')?;
        (
            component(y, 4, 4)?,
            component(m, 1, 2)?,
            component(d, 1, 2)?,
        )
    } else {
        let (y, rest) = value.split_once('-')?;
        let (m, d) = rest.split_once('-')?;
        (
            component(y, 4, 4)?,
            component(m, 2, 2)?,
            component(d, 2, 2)?,
        )
    };
    if !(1..=12).contains(&m) {
        return None;
    }
    let days = match m {
        2 if y % 400 == 0 || (y % 4 == 0 && y % 100 != 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if y == 0 || !(1..=days).contains(&d) {
        return None;
    }
    Some(Date {
        year: y,
        month: (m - 1) as usize,
        day: d,
    })
}

fn digits(s: &str, rules: &dyn Rules) -> Option<String> {
    s.bytes()
        .map(|b| rules.cardinal(u64::from(b - b'0')))
        .collect::<Option<Vec<_>>>()
        .map(|w| w.join(" "))
}

pub(crate) struct Number<'a> {
    pub integer: u64,
    pub fraction: Option<&'a str>,
    pub words: String,
    pub leading_zeros: bool,
}

fn parse<'s>(s: &'s str, locale: &dyn Rules) -> Option<Number<'s>> {
    let (decimal, group, word) = locale.decimal();
    let (whole, fraction) = match s.split_once(decimal) {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    if fraction.is_some_and(|f| !ascii_digits(f)) {
        return None;
    }
    let plain = ungroup(whole, group)?;
    let integer = plain.parse().ok()?;
    let leading_zeros = plain.len() > 1 && plain.starts_with('0');
    let head = if leading_zeros {
        digits(&plain, locale)?
    } else {
        locale.cardinal(integer)?
    };
    let words = if let Some(f) = fraction {
        format!("{head} {word} {}", digits(f, locale)?)
    } else {
        head
    };
    Some(Number {
        integer,
        fraction,
        words,
        leading_zeros,
    })
}

fn ungroup(whole: &str, separator: char) -> Option<String> {
    let space_group = whole.contains(['\u{a0}', '\u{202f}']);
    let mut groups = whole
        .split(|c| {
            if space_group {
                matches!(c, '\u{a0}' | '\u{202f}')
            } else {
                c == separator
            }
        })
        .peekable();
    let head = groups.next()?;
    if !ascii_digits(head) || (groups.peek().is_some() && (head.len() > 3 || head.starts_with('0')))
    {
        return None;
    }
    let mut plain = head.to_owned();
    for group in groups {
        if group.len() != 3 || !ascii_digits(group) {
            return None;
        }
        plain.push_str(group);
    }
    Some(plain)
}

fn ascii_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

impl Number<'_> {
    /// Currency subunits: preserve exact value; never round or drop extra precision.
    pub fn minor(&self) -> Option<u64> {
        if self.leading_zeros {
            return None;
        }
        match self.fraction {
            Some(f) if f.len() == 1 => Some(f.parse::<u64>().ok()? * 10),
            Some(f) if f.len() == 2 => f.parse().ok(),
            None => Some(0),
            _ => None,
        }
    }
}

pub(crate) fn warm_up() {
    let _ = TOKEN.is_match("¿Cuesta 1,50 €?");
}
