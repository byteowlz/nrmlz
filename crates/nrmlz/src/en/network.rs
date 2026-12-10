//! Technical literals retain hex digits, delimiters, compression and numeric prefix/port values.
use std::net::{Ipv4Addr, Ipv6Addr};

use super::{sequence_component, words, Text};
use crate::pyre::{re, LazyRe, R};

static LABELED: LazyRe = re!(
    concat!(
        r"\b(IPv4|IPv6|IP(?:[ \t]+address)?|MAC(?:[ \t]+address)?|UUID)",
        r"([ \t]*[:=]?[ \t]+|[:=]|(?<=(?i:MAC))(?=[A-Fa-f0-9]{2}[:.-]))",
        r"(\[[\w:.%/_-]+\](?:[:/][\w:.%/_-]*)?|[\w:.%/_-]+)"
    ),
    "i"
);
static BRACKET: LazyRe =
    re!(r"(?<![\w.])\[(?:[\w.%/_-]*:){2,}[\w:.%/_-]*\](?:[:/][\w:.%/_-]*)?"; needs &["["]);
static MAC: LazyRe = re!(concat!(
    r"(?<![\w.:/%-])(?:[A-Fa-f0-9]{2}(?::[A-Fa-f0-9]{2}){5}|[A-Fa-f0-9]{2}(?:-[A-Fa-f0-9]{2}){5})",
    r"(?:[:/-][\w:.%/_-]*)?(?![\w:%/_-]|\.[\w])"
));
static UUID: LazyRe = re!(concat!(
    r"(?<![\w./%-])[A-Fa-f0-9]{8}(?:-[A-Fa-f0-9]{4}){3}-[A-Fa-f0-9]{12}",
    r"(?:[:/][\w:.%/_-]*)?(?![\w:%/_-]|\.[\w])"
));
static IPV6: LazyRe = re!(r"(?<![\w.:/%-])(?:[A-Fa-f0-9]{0,4}:){2,8}[\w:.%/_-]*"; needs &[":"]);
static IPV4: LazyRe =
    re!(r"(?<![\w.:/%-])(?:[0-9]+\.){3}[0-9]+(?:[./:][\w:.%/_-]+)?(?![\w:/_-])"; needs &["."]);

fn terminal(matched: &str) -> (&str, &str) {
    let value = matched.trim_end_matches('.');
    (value, &matched[value.len()..])
}

fn endpoint(matched: &str, render: impl FnOnce(&str) -> Option<String>) -> String {
    let (value, punctuation) = terminal(matched);
    render(value).map_or_else(|| matched.into(), |spoken| format!("{spoken}{punctuation}"))
}

fn literal(s: &str) -> String {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        let word = match c {
            ':' if chars.peek() == Some(&':') => {
                chars.next();
                "double colon".to_owned()
            }
            ':' => "colon".to_owned(),
            '-' => "dash".to_owned(),
            '.' => "dot".to_owned(),
            '%' => "percent".to_owned(),
            '_' => "underscore".to_owned(),
            c if c.is_ascii_digit() => words::digits(&c.to_string()),
            c => c.to_ascii_uppercase().to_string(),
        };
        out.push(word);
    }
    out.join(" ")
}

fn prefix(s: &str, maximum: u8) -> Option<(&str, Option<&str>)> {
    match s.split_once('/') {
        Some((value, width))
            if width.bytes().all(|b| b.is_ascii_digit())
                && width.parse::<u8>().is_ok_and(|n| n <= maximum) =>
        {
            Some((value, Some(width)))
        }
        Some(_) => None,
        None => Some((s, None)),
    }
}

fn ipv6(s: &str) -> Option<String> {
    let (host, width) = prefix(s, 128)?;
    let address = match host.split_once('%') {
        Some((ip, zone))
            if !zone.is_empty()
                && zone
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-')) =>
        {
            ip
        }
        Some(_) => return None,
        None => host,
    };
    address.parse::<Ipv6Addr>().ok()?;
    let mut out = literal(host);
    if let Some(width) = width {
        out += &format!(" slash {}", sequence_component(width));
    }
    Some(out)
}

fn port(s: &str) -> Option<String> {
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u16>().ok()?;
    Some(format!(" port {}", sequence_component(s)))
}

fn ipv4(s: &str) -> Option<String> {
    let (value, width) = prefix(s, 32)?;
    let (host, service) = value
        .split_once(':')
        .map_or((value, None), |(a, b)| (a, Some(b)));
    host.parse::<Ipv4Addr>().ok()?;
    if service.is_some() && width.is_some() {
        return None;
    }
    let mut out = host
        .split('.')
        .map(sequence_component)
        .collect::<Vec<_>>()
        .join(" dot ");
    if let Some(service) = service {
        out += &port(service)?;
    }
    if let Some(width) = width {
        out += &format!(" slash {}", sequence_component(width));
    }
    Some(out)
}

fn bracket(s: &str) -> Option<String> {
    let (host, rest) = s.strip_prefix('[')?.split_once(']')?;
    let mut out = format!("open bracket {} close bracket", ipv6(host)?);
    if !rest.is_empty() {
        out += &port(rest.strip_prefix(':')?)?;
    }
    Some(out)
}

fn mac(s: &str, dotted: bool) -> Option<String> {
    let (delimiter, count, width) = if s.contains(':') {
        (':', 6, 2)
    } else if dotted && s.contains('.') {
        ('.', 3, 4)
    } else {
        ('-', 6, 2)
    };
    let groups: Vec<_> = s.split(delimiter).collect();
    (groups.len() == count
        && groups
            .iter()
            .all(|g| g.len() == width && g.bytes().all(|b| b.is_ascii_hexdigit())))
    .then(|| literal(s))
}

fn uuid(s: &str) -> Option<String> {
    let groups: Vec<_> = s.split('-').collect();
    let lengths: Vec<_> = groups.iter().map(|s| s.len()).collect();
    ((lengths == [8, 4, 4, 4, 12] || lengths == [32])
        && groups
            .iter()
            .all(|g| g.bytes().all(|b| b.is_ascii_hexdigit())))
    .then(|| literal(s))
}

fn labeled(m: &crate::pyre::Match<'_>) -> Option<String> {
    let (value, punctuation) = terminal(m.g(3));
    let name = m.g(1).to_ascii_uppercase();
    let (label, reading) = match name.as_str() {
        "IPV4" => ("I P version four", ipv4(value)),
        "IPV6" => ("I P version six", bracket(value).or_else(|| ipv6(value))),
        "IP" | "IP ADDRESS" => {
            let label = if name == "IP" { "I P" } else { "I P address" };
            (
                label,
                bracket(value)
                    .or_else(|| ipv4(value))
                    .or_else(|| ipv6(value)),
            )
        }
        "MAC" => ("M A C", mac(value, true)),
        "MAC ADDRESS" => ("M A C address", mac(value, true)),
        _ => ("U U I D", uuid(value)),
    };
    if reading.is_none() && !value.bytes().any(|b| b.is_ascii_digit() || b == b':') {
        return None;
    }
    Some(format!(
        "{label}{} {}{punctuation}",
        m.g(2).trim_end(),
        reading.unwrap_or_else(|| value.into())
    ))
}

static VERSION_CUE: LazyRe = re!(r"(?i)\b(?:version|v)\.?[ \t]*$");

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.recognize(&LABELED, labeled)?;
    t.apply(&BRACKET, |m| endpoint(m.all(), bracket))?;
    t.apply(&MAC, |m| endpoint(m.all(), |s| mac(s, false)))?;
    t.apply(&UUID, |m| endpoint(m.all(), uuid))?;
    t.recognize(&IPV6, |m| {
        let (value, dot) = terminal(m.all());
        if let Some(spoken) = ipv6(value) {
            return Some(format!("{spoken}{dot}"));
        }
        // Without IPv6 structure, leave an ordinary clock or colon label to other rules.
        value.contains("::").then(|| m.all().into())
    })?;
    t.recognize(&IPV4, |m| {
        if VERSION_CUE.is_match(m.before()).ok()? {
            return None;
        }
        let (value, dot) = terminal(m.all());
        if let Some(spoken) = ipv4(value) {
            return Some(format!("{spoken}{dot}"));
        }
        // A syntactically obvious host with an invalid endpoint keeps its written token.
        value.contains([':', '/']).then(|| m.all().into())
    })
}
