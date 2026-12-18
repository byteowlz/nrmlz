//! Canonical uppercase Roman numerals. Each language supplies its own context.
use crate::pyre::{re, LazyRe};

static ROMAN_VALID: LazyRe =
    re!(r"\AM{0,3}(?:CM|CD|D?C{0,3})(?:XC|XL|L?X{0,3})(?:IX|IV|V?I{0,3})\Z");

pub(crate) fn roman_value(s: &str) -> Option<u64> {
    if s.is_empty() || !ROMAN_VALID.is_match(s).ok()? {
        return None;
    }
    let val = |c| match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        _ => 1000,
    };
    let chars: Vec<u64> = s.chars().map(val).collect();
    // subtractive notation: a smaller value before a larger one counts negative (IV, XC)
    let mut exact = 0i64;
    for (i, &v) in chars.iter().enumerate() {
        if chars.get(i + 1).is_some_and(|&n| n > v) {
            exact -= v as i64;
        } else {
            exact += v as i64;
        }
    }
    (exact > 0).then_some(exact as u64)
}
