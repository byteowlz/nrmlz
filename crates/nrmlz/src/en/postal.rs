//! Conservative US street/unit components, not general address or locale inference.
use super::{
    identifiers::{code_words, separated_code},
    terminal_dot, words, Text,
};
use crate::id_tokens::{COMPACT, END};
use crate::pyre::Re;
use crate::pyre::{re, LazyRe, R};
use std::sync::LazyLock;

static STREET: LazyRe = re!(
    r"(?<!\w)([0-9]{1,6}[A-Z]?)[ \t]+(?:(NE|NW|SE|SW|N|S|E|W)\.?[ \t]+)?((?:[A-Z][A-Za-z'’-]*[ \t]+){1,5})(Street|St\.?|Road|Rd\.?|Avenue|Ave\.?|Boulevard|Blvd\.?|Lane|Ln\.?|Drive|Dr\.?|Court|Ct\.?|Way)(?!\w)"
);
static UNIT: LazyRe = LazyLock::new(|| {
    Re::new(&format!(
        r"\b(?i:(apartment|apt\.?|suite|ste\.?|room|floor|building|bldg\.?|unit))([ \t]+#?[ \t]*|[ \t]*#[ \t]*)(?=[\w./:_-]*[0-9])({COMPACT}){END}"
    ))
});
static BOX: LazyRe = LazyLock::new(|| {
    Re::new(&format!(
        r"\b(?i:(P\.?[ \t]*O\.?[ \t]+Box|Post[ \t]+Office[ \t]+Box))([ \t]+#?[ \t]*|[ \t]*#[ \t]*)(?=[0-9])({COMPACT}){END}"
    ))
});

// An explicit US ZIP label or a state followed by a five-digit prefix.
// Keep extensions in the candidate even if they are malformed. A sentence
// stop is not part of the value; a dot inside a code is.
static ZIP: LazyRe = re!(concat!(
    r"(?<![\w./-])(?:(?i:(ZIP(?:[ \t]+code)?)(?=[ \t:#0-9])([ \t]*(?:[:#][ \t]*)?(?:(?:is|was)[ \t]+)?)(?=[\w./:_-]*[0-9]))|",
    r"([A-Z]{2})[ \t]+(?=[0-9]{5}))",
    r"(\w(?:[ \t]*[-–—+/][ \t]*(?=[0-9])|[\w/+#–—-]|:(?=\w)|\.+(?=[\w/:-])|[ \t]+(?=[0-9]))*)"
));
static CITY_COMMA: LazyRe = re!(r"\b[A-Z][A-Za-z'’-]+,[ \t]*$");
static CITY: LazyRe = re!(r"\b[A-Z][a-z][A-Za-z'’-]*[ \t]+$");

fn state(code: &str) -> Option<&'static str> {
    Some(match code {
        "AL" => "Alabama",
        "AK" => "Alaska",
        "AZ" => "Arizona",
        "AR" => "Arkansas",
        "CA" => "California",
        "CO" => "Colorado",
        "CT" => "Connecticut",
        "DE" => "Delaware",
        "DC" => "District of Columbia",
        "FL" => "Florida",
        "GA" => "Georgia",
        "HI" => "Hawaii",
        "ID" => "Idaho",
        "IL" => "Illinois",
        "IN" => "Indiana",
        "IA" => "Iowa",
        "KS" => "Kansas",
        "KY" => "Kentucky",
        "LA" => "Louisiana",
        "ME" => "Maine",
        "MD" => "Maryland",
        "MA" => "Massachusetts",
        "MI" => "Michigan",
        "MN" => "Minnesota",
        "MS" => "Mississippi",
        "MO" => "Missouri",
        "MT" => "Montana",
        "NE" => "Nebraska",
        "NV" => "Nevada",
        "NH" => "New Hampshire",
        "NJ" => "New Jersey",
        "NM" => "New Mexico",
        "NY" => "New York",
        "NC" => "North Carolina",
        "ND" => "North Dakota",
        "OH" => "Ohio",
        "OK" => "Oklahoma",
        "OR" => "Oregon",
        "PA" => "Pennsylvania",
        "RI" => "Rhode Island",
        "SC" => "South Carolina",
        "SD" => "South Dakota",
        "TN" => "Tennessee",
        "TX" => "Texas",
        "UT" => "Utah",
        "VT" => "Vermont",
        "VA" => "Virginia",
        "WA" => "Washington",
        "WV" => "West Virginia",
        "WI" => "Wisconsin",
        "WY" => "Wyoming",
        _ => return None,
    })
}

// Without a comma, a capitalized word alone is not enough ("Order ID",
// "Call ME"). Use a closed list of locality/state pairs, not ZIP inference.
fn known_locality(before: &str, code: &str) -> bool {
    let city = before.split_whitespace().next_back().unwrap_or("");
    match code {
        "OR" => matches!(city, "Portland" | "Salem" | "Eugene" | "Bend" | "Corvallis"),
        "ME" => matches!(city, "Portland" | "Bangor" | "Augusta" | "Lewiston"),
        "ID" => matches!(city, "Boise" | "Meridian" | "Nampa" | "Pocatello"),
        "IN" => matches!(
            city,
            "Indianapolis" | "Bloomington" | "Evansville" | "Lafayette"
        ),
        "HI" => matches!(city, "Honolulu" | "Hilo" | "Kailua" | "Kahului"),
        "OK" => {
            matches!(city, "Tulsa" | "Norman" | "Stillwater")
                || before.trim_end().ends_with("Oklahoma City")
        }
        _ => false,
    }
}

fn postal_context(code: &str, before: &str, after: &str) -> bool {
    let after = after.trim_start_matches([' ', '\t']);
    let at_end = after.is_empty() || after.starts_with(['.', ',', ';', ':', '\n', ')']);
    if CITY_COMMA.is_match(before).unwrap_or(false) {
        return code != "ID" || at_end;
    }
    let before = before.rsplit('\n').next().unwrap_or("");
    if matches!(code, "ID" | "IN" | "OR" | "ME" | "HI" | "OK") {
        return at_end && known_locality(before, code);
    }
    at_end && (before.trim().is_empty() || CITY.is_match(before).unwrap_or(false))
}

fn zip_digits(raw: &str) -> Option<String> {
    let (main, extension) = raw
        .split_once('-')
        .map_or((raw, None), |(a, b)| (a, Some(b)));
    let digits = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(main, 5) || extension.is_some_and(|s| !digits(s, 4)) {
        return None;
    }
    Some(words::digits(&raw.replace('-', "")))
}

// Run before generic IDs: "Boise, ID 83702" is not a document identifier.
pub(super) fn zip_codes(t: &mut Text) -> R<()> {
    t.recognize(&ZIP, |m| {
        let label = if let Some(code) = m.get(3) {
            let name = state(code)?;
            if !postal_context(code, m.before(), m.after()) {
                return None;
            }
            name.to_owned()
        } else {
            format!("{}{}", m.g(1), m.g(2).trim_end())
        };
        Some(
            zip_digits(m.g(4)).map_or_else(|| m.all().into(), |digits| format!("{label} {digits}")),
        )
    })
}

fn direction(s: &str) -> &'static str {
    const WORDS: &[(&str, &str)] = &[
        ("N", "North"),
        ("S", "South"),
        ("E", "East"),
        ("W", "West"),
        ("NE", "Northeast"),
        ("NW", "Northwest"),
        ("SE", "Southeast"),
        ("SW", "Southwest"),
    ];
    WORDS
        .iter()
        .find_map(|(code, word)| (*code == s).then_some(*word))
        .unwrap_or("")
}

fn street(s: &str) -> &'static str {
    match s.trim_end_matches('.') {
        "Street" | "St" => "Street",
        "Road" | "Rd" => "Road",
        "Avenue" | "Ave" => "Avenue",
        "Boulevard" | "Blvd" => "Boulevard",
        "Lane" | "Ln" => "Lane",
        "Drive" | "Dr" => "Drive",
        "Court" | "Ct" => "Court",
        _ => "Way",
    }
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&STREET, |m| {
        let mut out = code_words(m.g(1), false);
        if let Some(d) = m.get(2) {
            out += &format!(" {}", direction(d));
        }
        format!(
            "{out} {} {}{}",
            m.g(3).trim_end(),
            street(m.g(4)),
            terminal_dot(m)
        )
    })?;
    t.apply(&BOX, |m| {
        let value = m.g(3);
        if !value.bytes().all(|b| b.is_ascii_digit()) {
            return m.all().into();
        }
        let name = if m.g(1).to_ascii_lowercase().starts_with("post") {
            "Post Office Box"
        } else {
            "P O Box"
        };
        format!("{name} {}", code_words(value, true))
    })?;
    t.apply(&UNIT, |m| {
        let name = match m.g(1).trim_end_matches('.').to_ascii_lowercase().as_str() {
            "apt" => "Apartment",
            "ste" => "Suite",
            "bldg" => "Building",
            _ => m.g(1),
        };
        separated_code(m.g(3), false)
            .map_or_else(|| m.all().into(), |code| format!("{name} {code}"))
    })
}
