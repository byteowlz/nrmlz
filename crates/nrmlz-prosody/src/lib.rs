//! German speech punctuation shared with consumers that otherwise pin an older text reader.
const MONTHS: &str =
    "Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember";

/// Keep the dash distinguishable through input folding only in a prose context. Two letters
/// on either side exclude arithmetic, initials and numbered ranges; a tight en dash is often
/// a route/name range. Do not cross line breaks (list markers are not clause boundaries).
pub fn prose_dash(text: &str, i: usize, dash: char) -> bool {
    let left = &text[..i];
    let right = &text[i + dash.len_utf8()..];
    let blank = [' ', '\t', '\u{a0}', '\u{202f}'];
    let a = left.trim_end_matches(blank);
    let b = right.trim_start_matches(blank);
    let left_word = a.rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let right_word = b.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let weekday = |w: &str| {
        matches!(
            w,
            "Mo" | "Di"
                | "Mi"
                | "Do"
                | "Fr"
                | "Sa"
                | "So"
                | "Montag"
                | "Dienstag"
                | "Mittwoch"
                | "Donnerstag"
                | "Freitag"
                | "Samstag"
                | "Sonntag"
        )
    };
    !(weekday(left_word) && weekday(right_word)
        || MONTHS.split('|').any(|m| m == left_word) && MONTHS.split('|').any(|m| m == right_word))
        && (dash == '—' || (left.len() != a.len() && right.len() != b.len()))
        && a.chars()
            .rev()
            .take_while(|c| c.is_alphabetic())
            .take(2)
            .count()
            == 2
        && b.chars().take_while(|c| c.is_alphabetic()).take(2).count() == 2
}

/// Only rewrite the approved prose marks; leave ranges and all other normalisation to the pinned reader.
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(js_name = germanProseDashes))]
pub fn german_prose_dashes(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for (i, ch) in text.char_indices() {
        if matches!(ch, '–' | '—') && prose_dash(text, i, ch) {
            result.push_str(", ");
        } else {
            result.push(ch);
        }
    }
    result
}
