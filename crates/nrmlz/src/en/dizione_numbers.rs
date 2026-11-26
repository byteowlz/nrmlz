// SPDX-License-Identifier: Apache-2.0
//! Numeric rendering primitives for the Dizione compatibility port, not a text normalizer.
//! Based on Dizione via tiny-voca's `normalize.js`; see `docs/dizione.md`.

use crate::{num::en, pystr::decimal_value};

const MAX_CARDINAL_DIGITS: usize = 21;
const NUMBER_WORDS_DIGIT_LIMIT: usize = 18;
const FIGURES: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

fn digits_buf(s: &str) -> Option<Vec<u8>> {
    s.chars().map(decimal_value).collect()
}

fn digit_words(digits: &[u8], zero: &str) -> String {
    digits
        .iter()
        .map(|&digit| {
            if digit == 0 {
                zero
            } else {
                FIGURES[usize::from(digit)]
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn cardinal_digits(digits: &[u8]) -> String {
    let digits = digits
        .iter()
        .position(|&d| d != 0)
        .map_or(&[][..], |i| &digits[i..]);
    if digits.len() > MAX_CARDINAL_DIGITS {
        digit_words(digits, "zero")
    } else {
        en::cardinal_digits(digits).replace('-', " ")
    }
}

/// Read a signed decimal integer, without thousands separators. Returns `None` for invalid input.
/// Unlike nrmlz's default reading, tens do not get hyphens and the scale stops at quintillion.
/// Works with arbitrarily large values within the reference's 4,300-digit integer guard.
pub fn cardinal(s: &str) -> Option<String> {
    let (minus, s) = if let Some(s) = s.strip_prefix('-') {
        (true, s)
    } else {
        (false, s.strip_prefix('+').unwrap_or(s))
    };
    let d = digits_buf(s)?;
    if d.is_empty() || d.len() > 4300 {
        return None;
    }
    let out = cardinal_digits(&d);
    Some(if minus && d.iter().any(|&n| n != 0) {
        format!("minus {out}")
    } else {
        out
    })
}

/// Ordinal of the last word of a decimal integer.
pub fn ordinal(s: &str) -> Option<String> {
    cardinal(s).map(|s| en::ordinalize(&s))
}

/// Read a number matched by the Dizione figures rules (unsigned group, optional decimal part).
/// Keeps every fractional digit and uses individual digits for ASCII-leading-zero groups and
/// groups longer than eighteen digits. A leading decimal dot does not insert a "zero".
pub fn number_words(s: &str) -> Option<String> {
    let s = s.replace(',', "");
    let (whole, fraction) = s.split_once('.').unwrap_or((&s, ""));
    if !fraction.is_empty() {
        let head = if whole.is_empty() {
            String::new()
        } else {
            cardinal(whole)?
        };
        return Some(format!(
            "{head} point {}",
            digit_words(&digits_buf(fraction)?, "zero")
        ));
    }
    let digits = digits_buf(whole)?;
    if (digits.len() > 1 && whole.starts_with('0')) || digits.len() > NUMBER_WORDS_DIGIT_LIMIT {
        Some(digit_words(&digits, "zero"))
    } else {
        cardinal(whole)
    }
}

fn small_cardinal(n: u16) -> String {
    en::cardinal(u64::from(n)).replace('-', " ")
}

fn grouped_hundreds(high: u16, low: u16) -> String {
    let high = small_cardinal(high);
    match low {
        0 => format!("{high} hundred"),
        1..=9 => format!("{high} oh {}", FIGURES[usize::from(low)]),
        _ => format!("{high} {}", small_cardinal(low)),
    }
}

/// On the range 1000 to 2999 use Dizione's year reading, otherwise a cardinal.
pub fn year(n: u16) -> String {
    let (high, low) = (n / 100, n % 100);
    if !(1000..=2999).contains(&n) || (low == 0 && high.is_multiple_of(10)) {
        small_cardinal(n)
    } else if high == 20 && low < 10 {
        format!("two thousand {}", FIGURES[usize::from(low)])
    } else {
        grouped_hundreds(high, low)
    }
}

/// Read a model number as pairs (such as 4090 → “forty ninety”).
pub fn pairs(n: u16) -> String {
    let (high, low) = (n / 100, n % 100);
    if !(100..=9999).contains(&n) || (low == 0 && (high < 10 || high.is_multiple_of(10))) {
        small_cardinal(n)
    } else {
        grouped_hundreds(high, low)
    }
}

/// Speak a duration, omitting zero components and retaining the reference comma and "and".
pub fn duration(hours: u16, minutes: u16, seconds: u16) -> String {
    let mut parts = [(hours, "hour"), (minutes, "minute"), (seconds, "second")]
        .into_iter()
        .filter(|&(n, _)| n != 0)
        .map(|(n, name)| {
            format!(
                "{} {name}{}",
                small_cardinal(n),
                if n == 1 { "" } else { "s" }
            )
        })
        .collect::<Vec<_>>();
    let Some(last) = parts.pop() else {
        return "zero seconds".into();
    };
    if parts.is_empty() {
        last
    } else {
        format!("{} and {last}", parts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_and_long_integer_paths_are_distinct() {
        assert_eq!(
            number_words(".002").as_deref(),
            Some(" point zero zero two")
        );
        assert_eq!(
            number_words("001.025").as_deref(),
            Some("one point zero two five")
        );
        assert_eq!(
            number_words("００１.٠๒٥").as_deref(),
            Some("one point zero two five")
        );
        assert_eq!(number_words("042").as_deref(), Some("zero four two"));
        assert_eq!(
            number_words("1,234").as_deref(),
            Some("one thousand two hundred thirty four")
        );
        assert_eq!(
            number_words("1000000000000000000")
                .unwrap()
                .split(' ')
                .count(),
            19
        );
        assert_eq!(
            cardinal("1000000000000000000").as_deref(),
            Some("one quintillion")
        );
        assert_eq!(
            cardinal("1000000000000000000000")
                .unwrap()
                .split(' ')
                .count(),
            22
        );
        assert_eq!(cardinal("-00").as_deref(), Some("zero"));
        assert_eq!(
            cardinal("-123").as_deref(),
            Some("minus one hundred twenty three")
        );
        assert_eq!(ordinal("221").as_deref(), Some("two hundred twenty first"));
    }

    #[test]
    fn paired_readings_differ_by_context() {
        assert_eq!(year(1908), "nineteen oh eight");
        assert_eq!(year(2000), "two thousand");
        assert_eq!(year(2004), "two thousand four");
        assert_eq!(year(2016), "twenty sixteen");
        assert_eq!(year(1009), "ten oh nine");
        assert_eq!(pairs(300), "three hundred");
        assert_eq!(pairs(2004), "twenty oh four");
        assert_eq!(pairs(4090), "forty ninety");
        assert_eq!(duration(3, 1, 0), "three hours and one minute");
        assert_eq!(
            duration(1, 9, 3),
            "one hour, nine minutes and three seconds"
        );
        assert_eq!(duration(0, 0, 0), "zero seconds");
    }
}
