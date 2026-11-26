// SPDX-License-Identifier: Apache-2.0
//! Ordered Dizione clock, ratio and date readings from tiny-voca `normalize.js`.
use super::*;

const HALF_DAY: &str = r"(?:\s?([AaPp])\.[Mm]\.?|\s?([AaPp])[Mm]\b)";
const CLOCK: &str = r"\d{1,2}:[0-5]\d(?:\s?[AaPp]\.?[Mm]\.?)?|\b\d{1,2}\s?[AaPp]\.?[Mm]\.?";
const ZONES: &str =
    "ET|CT|MT|PT|EST|EDT|CST|CDT|MST|MDT|PST|PDT|GMT|UTC|BST|CET|CEST|IST|AEST|AEDT|JST";
const DURATION_WORDS: &str =
    "lasted took duration runtime recording video clip track lap pace length long";
const CLOCK_WORDS: &str = "window slot open opens opening hours shift session served service available booked appointment delivery arrive arrives arriving";
const RATIO_WORDS: &str = "ratio ratios scale odds aspect mix split proportion";
const DATE_BEFORE: &str = "on dated due until till by since from before after for shipped delivered arriving arrives arrive arrived expires expired ends ending starts starting begins beginning monday tuesday wednesday thursday friday saturday sunday mon tue tues wed thu thur thurs fri sat sun";
const CLASSIC_FRACTIONS: &[u16] = &[2, 3, 4, 5, 6, 8, 10, 16, 32, 64, 100];
const MONTHS: &[&str] = &[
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

static CLOCK_ZONE: LazyRe = re!(&format!(r"({CLOCK})\s({ZONES})\b"));
static DOT_CLOCK: LazyRe =
    re!(r"(?<![\d.,:])(\d{1,2})\.([0-5]\d)(?=\s?[AaPp]\.?[Mm]\b)"; needs &["."]);
static DOT_CLOCK_RANGE: LazyRe = re!(r"(?<![\d.,:])(\d{1,2})\.(00|15|30|45)(\s?(?:to|until|till|and|[-—])\s?)(\d{1,2})\.(00|15|30|45)(?!\d|\.\d)"; needs &["."]);
static CLOCK_RANGE: LazyRe = re!(&format!(r"({CLOCK})\s?[-—]\s?(?=\d{{1,2}}(?::[0-5]\d|\s?[AaPp]\.?[Mm]\b))"); needs &["-","—"]);
static RATIO: LazyRe =
    re!(r"(?<![\d:.,])(\d{1,3}):(\d{1,3}(?:,\d{3})+|\d+)(?![\d:]|[.,]\d)"; needs &[":"]);
static TIME: LazyRe = re!(&format!(r"(?<![\d:])(\d{{1,2}}):([0-5]\d)(?::([0-5]\d))?{HALF_DAY}?(?![\d:])"); needs &[":"]);
static HOUR: LazyRe = re!(&format!(r"(?<![\d.:,])(\d{{1,2}}){HALF_DAY}(?![A-Za-z])"));

static SLASH_CANDIDATES: LazyRe =
    re!(r"(?<![\d/.])(\d{1,2})/(\d{1,2})(?:/(?:\d{4}|\d{2}))?(?![\d/])"; needs &["/"]);
static SLASH_DATE: LazyRe =
    re!(r"(?<![\d/])(\d{1,2})/(\d{1,2})/(\d{4}|\d{2})(?![\d/])"; needs &["/"]);
static ISO_HYPHEN: LazyRe = re!(r"(?<![\d-])(\d{4})-(\d{1,2})-(\d{1,2})(?![\d-])"; needs &["-"]);
static ISO_SLASH: LazyRe = re!(r"(?<![\d/])(\d{4})/(\d{1,2})/(\d{1,2})(?![\d/])"; needs &["/"]);
static DOT_DATE: LazyRe = re!(r"(?<![\d.])(\d{1,2})\.(\d{1,2})\.(\d{4})(?!\d|\.\d)"; needs &["."]);
static AFTER_MONTH_RANGE: LazyRe = re!(&format!(r"\b({MONTH_PATTERN})\.?\s+(\d{{1,2}})(?:st|nd|rd|th)?\s?[-—]\s?(\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(\d{{4}}))?(?![\d:])"); needs &["-","—"]);
static BEFORE_MONTH_RANGE: LazyRe = re!(&format!(r"(?<![\d.,/:-])(\d{{1,2}})(?:st|nd|rd|th)?\s?[-—]\s?(\d{{1,2}})(?:st|nd|rd|th)?\s+({MONTH_PATTERN})\b(?:,?\s+(\d{{4}}))?"); needs &["-","—"]);
static AFTER_MONTH: LazyRe = re!(&format!(
    r"\b({MONTH_PATTERN})\.?\s+(\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(\d{{4}}))?(?![\d:])"
));
static BEFORE_MONTH: LazyRe = re!(&format!(
    r"(?<![\d.,/:-])(\d{{1,2}})(?:st|nd|rd|th)?\s+({MONTH_PATTERN})\b(\.(?=\s+[a-z\d]))?(?:,?\s+(\d{{4}}))?"
));

fn month_number(s: &str) -> u16 {
    MONTHS
        .iter()
        .position(|m| s.get(..3).is_some_and(|s| m[..3].eq_ignore_ascii_case(s)))
        .map_or(0, |i| i as u16 + 1)
}
fn month_name(month: u16) -> Option<&'static str> {
    MONTHS.get(usize::from(month.checked_sub(1)?)).copied()
}
fn day_name(s: &str) -> Option<&'static str> {
    Some(match s {
        "mon" => "Monday",
        "tue" => "Tuesday",
        "wed" => "Wednesday",
        "thu" => "Thursday",
        "fri" => "Friday",
        "sat" => "Saturday",
        "sun" => "Sunday",
        _ => return None,
    })
}

fn date(month: u16, day: u16, year: &str, the: bool) -> Option<String> {
    let month = month_name(month)?;
    if !(1..=31).contains(&day) {
        return None;
    }
    let ordinal = ordinal(day);
    let mut out = if the {
        format!("the {ordinal} of {month}")
    } else {
        format!("{month} {ordinal}")
    };
    if !year.is_empty() {
        out.push(' ');
        let value = n(year);
        if len(year) == 4 {
            out.push_str(&numbers::year(value));
        } else {
            if value < 10 {
                out.push_str("oh ");
            }
            out.push_str(&small(value));
        }
    }
    Some(spaced(out))
}
fn date_or_match(m: &Match<'_>, month: u16, day: u16, year: usize, the: bool) -> String {
    date(month, day, m.g(year), the).unwrap_or_else(|| m.all().to_owned())
}

fn half_day(m: &Match<'_>, dotted: usize, plain: usize) -> R<String> {
    let letters = m.get(dotted).or_else(|| m.get(plain));
    let Some(letter) = letters else {
        return Ok(String::new());
    };
    let closes = m.get(dotted).is_some() && m.all().ends_with('.') && closes_sentence(m.after())?;
    Ok(format!(
        "{}{} ",
        spelled(&format!("{}M", letter.to_ascii_uppercase())),
        if closes { " ." } else { "" }
    ))
}
fn clock_time(m: &Match<'_>) -> R<String> {
    let hour = n(m.g(1));
    let minute = n(m.g(2));
    let second = m.get(3).map(n);
    let half = m.get(4).or_else(|| m.get(5)).is_some();
    let before = before(m.text, m.start(), 3)?;
    if let Some(seconds) = second.filter(|_| !half && before.last().is_none_or(|s| s != "at")) {
        return Ok(spaced(numbers::duration(hour, minute, seconds)));
    }
    if hour > 24 {
        if second.is_some() || half {
            return Ok(m.all().to_owned());
        }
        if before.iter().any(|s| has(DURATION_WORDS, s))
            || has(DURATION_WORDS, &following(m.after())?)
        {
            return Ok(spaced(numbers::duration(0, hour, minute)));
        }
        return Ok(spaced(format!(
            "{} {}{}",
            small(hour),
            if minute < 10 { "oh " } else { "" },
            small(minute)
        )));
    }
    let mut text = small(hour);
    if minute == 0 && !half {
        if hour == 0 {
            text = "midnight".into();
        } else if hour > 12 {
            text.push_str(" hundred");
        } else {
            text.push_str(" o'clock");
        }
    } else if minute != 0 {
        text.push_str(if minute < 10 { " oh " } else { " " });
        text.push_str(&small(minute));
    }
    if let Some(second) = second {
        text.push_str(&format!(
            " and {} second{}",
            small(second),
            if second == 1 { "" } else { "s" }
        ));
    }
    Ok(format!(" {text} {}", half_day(m, 4, 5)?))
}
fn ratio(m: &Match<'_>) -> R<String> {
    let first = m.g(1);
    let second = m.g(2);
    if len(first) <= 2
        && len(second) == 2
        && second.starts_with(['0', '1', '2', '3', '4', '5'])
        && !before(m.text, m.start(), 3)?
            .iter()
            .any(|s| has(RATIO_WORDS, s))
        && !has(RATIO_WORDS, &following(m.after())?)
    {
        return Ok(m.all().to_owned());
    }
    Ok(spaced(format!("{} to {}", number(first)?, number(second)?)))
}

impl State<'_> {
    pub(super) fn clock_passes(&self, text: String) -> R<String> {
        let text = CLOCK_ZONE.sub_fn(&text, |m| Ok(format!("{} {}", m.g(1), spelled(m.g(2)))))?;
        let text = DOT_CLOCK.sub(&text, r"\1:\2")?;
        let text = DOT_CLOCK_RANGE.sub_fn(&text, |m| {
            if n(m.g(1)) > 23
                || n(m.g(4)) > 23
                || !before(m.text, m.start(), 4)?
                    .iter()
                    .any(|s| has(CLOCK_WORDS, s))
                || self.rules.unit_or_quantity.is_match(m.after())?
            {
                return Ok(m.all().to_owned());
            }
            Ok(format!(
                "{}:{}{}{}:{}",
                m.g(1),
                m.g(2),
                m.g(3),
                m.g(4),
                m.g(5)
            ))
        })?;
        let text = CLOCK_RANGE.sub(&text, r"\1 to ")?;
        let text = RATIO.sub_fn(&text, ratio)?;
        let text = TIME.sub_fn(&text, clock_time)?;
        HOUR.sub_fn(&text, |m| {
            Ok(format!(" {} {}", cardinal(m.g(1))?, half_day(m, 2, 3)?))
        })
    }
    pub(super) fn day_range(&self, m: &Match<'_>) -> R<String> {
        let mut names = Vec::new();
        for name in [m.g(1), m.g(3)] {
            let key = name.to_ascii_lowercase();
            names.push(
                self.rules
                    .abbreviations
                    .get(&key)
                    .map(|a| a.words.as_str())
                    .or_else(|| day_name(&key))
                    .unwrap_or(name),
            );
        }
        let closes = yes(m.g(4)) && closes_sentence(m.after())?;
        Ok(format!(
            "{} to {}{}",
            names[0],
            names[1],
            if closes { " ." } else { "" }
        ))
    }
    pub(super) fn date_passes(&mut self, text: String) -> R<String> {
        let seen: Vec<_> = SLASH_CANDIDATES
            .find_iter(&text)?
            .iter()
            .map(|m| (n(m.g(1)), n(m.g(2))))
            .filter(|&v| v != (24, 7))
            .collect();
        self.day_first = seen.iter().any(|&(a, b)| a > 12 && b <= 12)
            && !seen.iter().any(|&(a, b)| b > 12 && a <= 12);
        self.dated = SLASH_DATE.is_match(&text)?;
        let iso = |m: &Match<'_>| Ok(date_or_match(m, n(m.g(2)), n(m.g(3)), 1, false));
        let text = ISO_HYPHEN.sub_fn(&text, iso)?;
        let text = ISO_SLASH.sub_fn(&text, iso)?;
        let text = DOT_DATE.sub_fn(&text, |m| {
            let (mut day, mut month) = (n(m.g(1)), n(m.g(2)));
            if month > 12 && day <= 12 {
                std::mem::swap(&mut day, &mut month);
            }
            Ok(date_or_match(m, month, day, 3, false))
        })?;
        let text = SLASH_DATE.sub_fn(&text, |m| {
            let (mut first, mut second) = (n(m.g(1)), n(m.g(2)));
            if (first > 12 || self.day_first) && second <= 12 {
                std::mem::swap(&mut first, &mut second);
            }
            Ok(date_or_match(m, first, second, 3, false))
        })?;
        let text = AFTER_MONTH_RANGE.sub_fn(&text, |m| Ok(month_range(m, true)))?;
        let text = BEFORE_MONTH_RANGE.sub_fn(&text, |m| Ok(month_range(m, false)))?;
        let text = AFTER_MONTH.sub_fn(&text, |m| {
            Ok(date_or_match(m, month_number(m.g(1)), n(m.g(2)), 3, false))
        })?;
        BEFORE_MONTH.sub_fn(&text, |m| {
            let month = m.g(2);
            let mut spoken = date_or_match(m, month_number(month), n(m.g(1)), 4, true);
            if spoken != m.all() && yes(m.g(3)) && MONTHS.contains(&month) {
                spoken.push_str(". ");
            }
            Ok(spoken)
        })
    }
    pub(super) fn short_date(&self, m: &Match<'_>) -> R<Option<String>> {
        let (first_text, second_text) = (m.g(1), m.g(2));
        if len(first_text) > 2 || len(second_text) > 2 {
            return Ok(None);
        }
        let (mut first, mut second) = (n(first_text), n(second_text));
        let before = before(m.text, m.start(), 4)?;
        if (1..=12).contains(&first)
            && (20..=49).contains(&second)
            && before.iter().any(|s| s == "card")
        {
            return Ok(Some(spaced(format!(
                "{} {}",
                month_name(first).unwrap(),
                numbers::year(2000 + second)
            ))));
        }
        let last = before.last().map_or("", String::as_str);
        let classic = first < second && CLASSIC_FRACTIONS.contains(&second);
        let zero = [first_text, second_text]
            .into_iter()
            .any(|s| len(s) == 2 && s.starts_with('0'));
        if !(zero
            || ((13..=31).contains(&first) && second <= 12 && (first, second) != (24, 7))
            || (has(DATE_BEFORE, last) && (!classic || last == "on"))
            || (self.dated && !classic && first != second))
        {
            return Ok(None);
        }
        if first > 12 || (self.day_first && second <= 12) {
            std::mem::swap(&mut first, &mut second);
        }
        Ok(date(first, second, "", false))
    }
}

fn month_range(m: &Match<'_>, month_first: bool) -> String {
    let (name, first, second) = if month_first {
        (m.g(1), n(m.g(2)), n(m.g(3)))
    } else {
        (m.g(3), n(m.g(1)), n(m.g(2)))
    };
    if !(1..=31).contains(&first) || !(1..=31).contains(&second) {
        return m.all().to_owned();
    }
    let name = month_name(month_number(name)).unwrap_or_default();
    let (first, second) = (ordinal(first), ordinal(second));
    let spoken = if month_first {
        format!("{name} {first} to {second}")
    } else {
        format!("the {first} to the {second} of {name}")
    };
    match m.get(4) {
        Some(year) => spaced(format!("{spoken} {}", numbers::year(n(year)))),
        None => spaced(spoken),
    }
}

pub(super) fn is_month_context(s: &str) -> bool {
    month_number(s) != 0
}
