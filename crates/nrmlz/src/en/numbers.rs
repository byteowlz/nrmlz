//! Numeric tokens, clock readings and telephone digit groups.
use std::sync::LazyLock;

use super::{ascii_decimals, plain_number, sequence_component, words, Text, UNSIGNED};
use crate::pyre::{re, LazyRe, Match, Re, R};
use crate::pystr::small_int;
use crate::reading::{self, NumberReading};
use crate::Lang;

static CLOCK: LazyRe = re!(
    r"(?<![\w:])([0-9]{1,2}):([0-9]{2})(?::([0-9]{2}))?(?:[ \t]*([aApP]\.?[mM]\.?)\b\.?)?(?![\w:]|\.[0-9])"
);
static DOT_CLOCK: LazyRe =
    re!(r"(?<![\w.])([0-9]{1,2})\.([0-5][0-9])[ \t]*([aApP]\.?[mM]\.?)\b\.?(?!\w|\.[0-9])");
static DECADE: LazyRe = re!(r"(?<![\w.])'?([0-9]0|[12][0-9][0-9]0)'?s\b");
static MANY: LazyRe = re!(r"(?<![\w.])(100|1000|1000000|1000000000)s(?=[ \t]+of\b)");
static HOUR: LazyRe = re!(r"(?<![\w:])([0-9]{1,2})[ \t]*([aApP]\.?[mM]\.?)\b\.?(?!\w)");
static US_PHONE: LazyRe = re!(
    r"(?<![\w+])(?:([+]1|1)[ .-])?(?:\(([2-9][0-9]{2})\)[ .-]?|([2-9][0-9]{2})[ .-])([0-9]{3})[ .-]([0-9]{4})(?!\w|[.-][0-9])"
);
static INTL_PHONE: LazyRe =
    re!(r"(?<!\w)\+([1-9][0-9]{0,2}(?:[ -][0-9]{1,4}){1,5}|[1-9][0-9]{5,14})(?!\w|[ -][0-9])");
static LOCAL_PHONE: LazyRe = re!(r"(?<![\w-])([2-9][0-9]{2})-([0-9]{4})(?!\w|[.-][0-9])");
static UK_PHONE: LazyRe = re!(
    r"(?<![\w+])(?:\(?(0[12][0-9])\)?|\(?(0[1-7][0-9]{3})\)?)[ \t]+([0-9]{3,4})[ \t]+([0-9]{3,4})(?!\w|[ \t-]+[0-9])"
);
static PHONE_CUE: LazyRe = re!(
    r"(?i)\b(?:call|dial|reach|text|phone|telephone|fax|(?:phone[ \t]+)?number)(?:[ \t]+(?:me|us|at|is|was))*(?:[ \t]*:)?[ \t]+$"
);
static EMERGENCY_AFTER: LazyRe =
    re!(r"(?i)\A[ \t]+(?:call|dispatcher|dispatch|operator|line|service|center)\b");
static ZERO_ID_CUE: LazyRe = re!(
    r"(?i)\b(?:locker|flight|room|gate|code|passcode|password|(?:order|reference|account|tracking)[ \t]+number)(?:[ \t]+(?:is|was|from|to))?(?:[ \t]*:)?[ \t]+$"
);
static TWENTY_FOUR_SEVEN: LazyRe = re!(r"(?<![\w/])24/7(?![\w/])");
static ALL_DAY_CUE: LazyRe = re!(
    r"(?i)\b(?:open|available|running|operates?|operating|working|support|service|coverage)[ \t]+$"
);
static SCORE: LazyRe = re!(r"(?<![\w/])([0-9]{1,3})/([0-9]{1,3})(?![\w/])");
static SCORE_CUE: LazyRe = re!(r"(?i)\b(?:score(?:d)?|rated|got|earned)[ \t]+$");
static SCORE_AFTER: LazyRe =
    re!(r"(?i)\A[ \t]+on[ \t]+(?:the[ \t]+)?(?:quiz|exam|test|assignment)\b");
static RATIO: LazyRe = re!(r"(?<![\w:])([0-9]{1,3}):([0-9]{1,3})(?![\w:])");
static RATIO_CUE: LazyRe = re!(r"(?i)\bratio(?:[ \t]+of)?[ \t]+$");
static CUE_RATIO: LazyRe = re!(r"(?i)\A[ \t]+ratio\b");
static MULTIPLE: LazyRe = re!(r"(?<![\w.])([0-9]+)[x×](?![\w.][0-9]|\w)");
static DIMENSION: LazyRe = re!(r"(?<![\w.])([0-9]+)[x×]([0-9]+)(?![\w.][0-9]|\w)");
static HEIGHT: LazyRe = re!(r#"(?<![\w.])([1-8])\s*'\s*([0-9]|1[01])\s*"(?!\w)"#);
static ORDINAL: LazyRe = re!(r"(?<![\w.,])([0-9]+)(st|nd|rd|th)\b", "i");
static DOTTED: LazyRe = re!(r"(?<![\w.])[0-9]+(?:\.[0-9]+){2,}(?!\w|\.[0-9])");
static RANGE: LazyLock<Re> = LazyLock::new(|| {
    Re::new(&format!(
        r"(?<![\w.,-])([+-]?(?:{UNSIGNED}))[ \t]*[-–—][ \t]*([+-]?(?:{UNSIGNED}))(?!\w|,[0-9]|\.[0-9]|[-–—][0-9])"
    ))
});
static NUMBER: LazyLock<Re> = LazyLock::new(|| {
    Re::new(&format!(
        r"(?<![\w.,])([+-]?(?:{UNSIGNED}))(?!\w|,[0-9]|\.[0-9])"
    ))
});
static YEAR_CUE: LazyRe = re!(
    r"(?i)\b(?:in|since|from|until|by|before|after|during|year|circa|born|died|founded|published|released|dated|back[ \t]+to|(?:strike|war|events?|winter|spring|summer|fall|autumn|class|census|election|flood|fire|earthquake)[ \t]+of)[ \t]+$"
);
static YEAR_POSSESSIVE: LazyRe = re!(r"(?i)\b(?:my|your|his|her|its|our|their|the)[ \t]+$");
static YEAR_EVENT: LazyRe = re!(
    r"(?i)\A[ \t]+(?:speech|election|inauguration|address|census|season|championship|edition|release|campaign|convention|tour|strike|album|debut|recording|version)\b"
);

fn clock(m: &Match<'_>, tail: &str) -> String {
    read_clock(m, tail, m.get(3).map(small_int), m.get(4))
}

fn read_clock(m: &Match<'_>, tail: &str, sec: Option<u64>, marker: Option<&str>) -> String {
    let (h, min) = (small_int(m.g(1)), small_int(m.g(2)));
    if min > 59
        || sec.is_some_and(|s| s > 59)
        || (marker.is_some() && !(1..=12).contains(&h))
        || (marker.is_none() && h > 23)
    {
        return m.all().to_owned();
    }
    let hour = words::cardinal(h);
    let mut out = match min {
        0 => format!("{hour} o'clock"),
        1..=9 => format!("{hour} oh {}", words::cardinal(min)),
        _ => format!("{hour} {}", words::cardinal(min)),
    };
    if let Some(s) = sec {
        out += &format!(
            " and {} {}",
            words::cardinal(s),
            if s == 1 { "second" } else { "seconds" }
        );
    }
    if let Some(marker) = marker {
        out += if marker.starts_with(['a', 'A']) {
            " A M"
        } else {
            " P M"
        };
        out += marker_dot(m, tail);
    }
    out
}

/// After "a.m."/"p.m." a capitalised word nearly always starts a new sentence ("6 a.m. Please hurry"); only
/// weekday and month names commonly follow without one ("9 a.m. Monday").
fn marker_dot(m: &Match<'_>, tail: &str) -> &'static str {
    let first = tail.split_whitespace().next().unwrap_or("");
    // A fronted clock phrase (“At 8:02 a.m. I found …”) is not a complete sentence.
    let lead = m
        .before()
        .trim()
        .trim_start_matches(['\"', '\'', '('])
        .trim();
    if lead.eq_ignore_ascii_case("at")
        && !tail.trim_start().starts_with(['\"', '\'', ')'])
        && !first.is_empty()
    {
        return "";
    }
    let word = first.trim_end_matches(|c: char| !c.is_alphanumeric());
    let calendar = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    if m.all().ends_with('.')
        && word.chars().next().is_some_and(char::is_uppercase)
        && !calendar.contains(&word)
    {
        "."
    } else {
        super::terminal_dot_with_tail(m, tail)
    }
}

pub(super) fn clocks(t: &mut Text) -> R<()> {
    t.apply_with_tail(&CLOCK, clock)?;
    t.apply_with_tail(&DOT_CLOCK, |m, tail| read_clock(m, tail, None, m.get(3)))?;
    t.apply_with_tail(&HOUR, |m, tail| {
        let h = small_int(m.g(1));
        if !(1..=12).contains(&h) {
            return m.all().to_owned();
        }
        format!(
            "{} {}{}",
            words::cardinal(h),
            if m.g(2).starts_with(['a', 'A']) {
                "A M"
            } else {
                "P M"
            },
            marker_dot(m, tail)
        )
    })
}

pub(super) fn phones(t: &mut Text) -> R<()> {
    t.apply(&US_PHONE, |m| {
        let mut groups = Vec::new();
        if let Some(country) = m.get(1) {
            groups.push(words::digits(country));
        }
        groups.push(words::digits(m.get(2).unwrap_or_else(|| m.g(3))));
        groups.push(words::digits(m.g(4)));
        groups.push(words::digits(m.g(5)));
        groups.join(", ")
    })?;
    t.recognize(&LOCAL_PHONE, |m| {
        PHONE_CUE
            .is_match(m.before())
            .unwrap_or(false)
            .then(|| format!("{}, {}", words::digits(m.g(1)), words::digits(m.g(2))))
    })?;
    t.recognize(&UK_PHONE, |m| {
        let trunk = m.get(1).or_else(|| m.get(2))?;
        let lengths = (trunk.len(), m.g(3).len(), m.g(4).len());
        (matches!(lengths, (3, 4, 4) | (5, 3, 3))
            && ((trunk == "020" && m.before().trim().is_empty() && m.after().trim().is_empty())
                || PHONE_CUE.is_match(m.before()).unwrap_or(false)))
        .then(|| [trunk, m.g(3), m.g(4)].map(words::digits).join(", "))
    })?;
    t.apply(&INTL_PHONE, |m| {
        let n = m.g(1).bytes().filter(u8::is_ascii_digit).count();
        if !(6..=15).contains(&n) {
            return m.all().to_owned();
        }
        format!(
            "plus {}",
            m.g(1)
                .split([' ', '-'])
                .map(words::digits)
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

pub(super) fn scores_and_ratios(t: &mut Text) -> R<()> {
    t.recognize(&TWENTY_FOUR_SEVEN, |m| {
        ((m.before().trim().is_empty() && matches!(m.after().trim(), "" | "." | "!" | "?"))
            || ALL_DAY_CUE.is_match(m.before()).unwrap_or(false))
        .then(|| "twenty-four seven".into())
    })?;
    t.recognize(&SCORE, |m| {
        let a = small_int(m.g(1));
        let b = small_int(m.g(2));
        (a <= b
            && b > 1
            && (SCORE_CUE.is_match(m.before()).unwrap_or(false)
                || SCORE_AFTER.is_match(m.after()).unwrap_or(false)))
        .then(|| format!("{} out of {}", words::cardinal(a), words::cardinal(b)))
    })?;
    t.recognize(&RATIO, |m| {
        (RATIO_CUE.is_match(m.before()).unwrap_or(false)
            || CUE_RATIO.is_match(m.after()).unwrap_or(false))
        .then(|| format!("{} to {}", super::integer(m.g(1)), super::integer(m.g(2))))
    })
}

pub(super) fn compound_figures(t: &mut Text) -> R<()> {
    t.apply(&HEIGHT, |m| {
        let feet = small_int(m.g(1));
        let inches = small_int(m.g(2));
        format!(
            "{} {} {} {}",
            words::cardinal(feet),
            if feet == 1 { "foot" } else { "feet" },
            words::cardinal(inches),
            if inches == 1 { "inch" } else { "inches" }
        )
    })?;
    t.apply(&DIMENSION, |m| {
        format!("{} by {}", super::integer(m.g(1)), super::integer(m.g(2)))
    })?;
    t.apply(&MULTIPLE, |m| format!("{} times", super::integer(m.g(1))))
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&DECADE, |m| {
        let n = small_int(m.g(1));
        let word = if n >= 1000 {
            words::year(n)
        } else {
            words::cardinal(n)
        };
        if let Some(stem) = word.strip_suffix('y') {
            format!("{stem}ies")
        } else {
            format!("{word}s")
        }
    })?;
    t.apply(&MANY, |m| {
        let word = match m.g(1) {
            "100" => "hundreds",
            "1000" => "thousands",
            "1000000" => "millions",
            _ => "billions",
        };
        if m.before().trim().is_empty() {
            format!("{}{}", word[..1].to_ascii_uppercase(), &word[1..])
        } else {
            word.to_owned()
        }
    })?;
    t.apply(&ORDINAL, |m| {
        // The recognizer is ASCII-only after Unicode decimal canonicalization.
        let digits = m.g(1);
        let n = small_int(&digits[digits.len().saturating_sub(2)..]);
        let suffix = if (11..=13).contains(&(n % 100)) {
            "th"
        } else {
            match n % 10 {
                1 => "st",
                2 => "nd",
                3 => "rd",
                _ => "th",
            }
        };
        // Reject an invalid suffix rather than confidently saying an incorrectly written ordinal.
        if !m.g(2).eq_ignore_ascii_case(suffix) {
            return m.all().to_owned();
        }
        words::ordinal_digits(&crate::pystr::digits_of(m.g(1)))
    })?;
    t.apply(&DOTTED, |m| {
        m.all()
            .split('.')
            .map(sequence_component)
            .collect::<Vec<_>>()
            .join(" dot ")
    })?;
    t.apply(&RANGE, |m| {
        format!("{} to {}", plain_number(m.g(1)), plain_number(m.g(2)))
    })?;
    t.apply(&NUMBER, number)
}

/// A plain integer is a year, an identifier read digit by digit, or a cardinal; formatting/context decides.
fn number(m: &Match<'_>) -> String {
    let raw = m.g(1);
    let unsigned = raw.trim_start_matches(['+', '-']);
    if !unsigned.contains('.') {
        let n = small_int(raw);
        let context = reading::decide(Lang::En, m.before(), m.after(), unsigned.contains(','));
        if raw.len() == 4
            && (1000..2100).contains(&n)
            && context != NumberReading::Amount
            && (YEAR_CUE.is_match(m.before()).unwrap_or(false)
                || (YEAR_POSSESSIVE.is_match(m.before()).unwrap_or(false)
                    && YEAR_EVENT.is_match(m.after()).unwrap_or(false)))
        {
            return words::year(n);
        }
        let digits: String = unsigned.chars().filter(char::is_ascii_digit).collect();
        let emergency = unsigned == "911"
            && (PHONE_CUE.is_match(m.before()).unwrap_or(false)
                || EMERGENCY_AFTER.is_match(m.after()).unwrap_or(false));
        let leading_zeros = unsigned.len() > 1
            && unsigned.starts_with('0')
            && !unsigned.contains(',')
            && context != NumberReading::Amount
            && ZERO_ID_CUE.is_match(m.before()).unwrap_or(false);
        if context == NumberReading::Digits || emergency || leading_zeros {
            let sign = if raw.starts_with('-') {
                "minus "
            } else if raw.starts_with('+') {
                "plus "
            } else {
                ""
            };
            return format!("{sign}{}", words::digits(&digits));
        }
    }
    plain_number(raw)
}

/// Expand structured numbers without interpreting markup or addresses.
pub fn numbers(text: &str) -> R<String> {
    let mut t = Text::new(ascii_decimals(text));
    super::records::apply(&mut t)?;
    super::postal::zip_codes(&mut t)?;
    super::identifiers::explicit(&mut t)?;
    super::network::apply(&mut t)?;
    super::identifiers::versions(&mut t)?;
    super::clinical::apply(&mut t)?;
    super::units::structured(&mut t)?;
    super::fractions::apply(&mut t)?;
    super::dates::apply(&mut t)?;
    phones(&mut t)?;
    super::money::apply(&mut t)?;
    clocks(&mut t)?;
    apply(&mut t)?;
    Ok(t.finish())
}
