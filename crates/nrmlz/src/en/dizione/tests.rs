// SPDX-License-Identifier: Apache-2.0
use super::*;

fn compatibility() -> Compatibility {
    Compatibility::new(&HashMap::from([
        (
            "abbreviations.txt".into(),
            "lt  title  lieutenant\napprox  always  approximately\nno  number  number\n".into(),
        ),
        (
            "units.txt".into(),
            "in  inch  inches\ncm  centimeter  centimeters\n".into(),
        ),
        ("chat.txt".into(), String::new()),
        ("endings.txt".into(), "com  word\n".into()),
    ]))
    .unwrap()
}

fn rewrite(text: &str) -> (String, Vec<(String, Phones)>) {
    let rules = compatibility();
    let is_word = |_: &str| true;
    let inline =
        |s: &str| (s == "R EH1 Z AH0 M EY2").then(|| vec![("ɹ".into(), 0), ("ɛ".into(), 1)]);
    let mut state = State {
        rules: &rules,
        inline: vec![],
        is_word: &is_word,
        decode_inline: &inline,
        day_first: false,
        dated: false,
    };
    (state.rewrite(text).unwrap(), state.inline)
}

#[test]
fn ordered_rewrites_keep_currency_clock_date_and_code_distinct() {
    let (text, _) = rewrite("USD 12.05 at 6:02 p.m. on 03/04/2025, ID ZX-0042.");
    assert_eq!(text.split_whitespace().collect::<Vec<_>>().join(" "),
        format!("twelve dollars and five cents at six oh two {} on March fourth twenty twenty five , ID {} , zero zero four two .", spelled("PM"), spelled("ZX")));
}

#[test]
fn preserves_written_context_and_routes_explicit_pronunciation() {
    let (text, inline) = rewrite("An exposé is not a résumé.");
    assert_eq!(
        inline,
        [(String::new(), vec![("ɹ".into(), 0), ("ɛ".into(), 1)])]
    );
    assert!(
        text.contains('(') && text.contains(')'),
        "rejected inline form: {text}"
    );
    assert!(text.contains(&format!("{INLINE}\u{e100}{INLINE}")));
}

#[test]
fn sign_order_does_not_consume_angles_and_names() {
    let (text, _) = rewrite("If A<4 then write x <= 12 and <text>.");
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>().join(" "),
        format!(
            "If {} is less than four then write x less than or equal to twelve and <text>.",
            spelled("A")
        )
    );
}

#[test]
fn written_a_codes_and_grades_spell_the_letter() {
    let rules = compatibility();
    for (text, expected) in [
        ("Check seat 23A and exit 12B.", true),
        ("The room is 12A and the door is locked.", true),
        ("She got an A+.", true),
        ("A plus sign indicates addition.", false),
        ("A seat is ready.", false),
    ] {
        let result = rules.prepare(text, |_| true, |_| None).unwrap();
        let a = result
            .tokens
            .iter()
            .find_map(|t| match t {
                Token::Word(w) if w.raw == "A" => Some(w),
                _ => None,
            })
            .unwrap();
        assert_eq!(a.spell, expected, "{text}");
    }
}

#[test]
fn prepare_keeps_opaque_slashes_in_tokens_but_not_in_joined_word_rewrite() {
    let rules = compatibility();
    let read = |text| rules.prepare(text, |_| true, |_| None).unwrap();
    let literal = read("per os");
    for (input, rewritten) in [("per/os", "per os"), ("per / os", "per / os")] {
        let prepared = read(input);
        assert_eq!(prepared.normalized, input);
        assert_eq!(prepared.rewritten, rewritten);
        assert_eq!(
            prepared.tokens,
            [
                literal.tokens[0].clone(),
                Token::Mark { mark: "/".into() },
                literal.tokens[1].clone()
            ]
        );
    }
    let hyphenated = read("one/-two");
    assert!(
        matches!(&hyphenated.tokens[..], [Token::Word(_), Token::Mark { mark }, Token::Word(w)]
        if mark == "/" && w.attach && w.hyphen)
    );
    let expanded = read("A ticket w/o a date.");
    assert!(expanded.rewritten.contains("without"));
    assert!(expanded
        .tokens
        .into_iter()
        .all(|token| !matches!(token, Token::Mark { mark } if mark == "/")));
}

#[test]
fn can_prepare_from_the_default_nrmlz_stage_without_a_model() {
    let rules = compatibility();
    let actual = rules
        .prepare("Lt. Rivera arrived at 6:30", |_| true, |_| None)
        .unwrap();
    assert_eq!(
        actual.normalized,
        crate::normalize(crate::Lang::En, "Lt. Rivera arrived at 6:30")
    );
    assert!(actual
        .tokens
        .iter()
        .any(|t| matches!(t, Token::Word(w) if w.text == "lieutenant")));
    assert!(rules
        .prepare(&"he ".repeat(1000), |_| true, |_| None)
        .is_err());
}

#[test]
fn spelled_plurals_keep_the_suffix_on_the_last_letter() {
    let rules = compatibility();
    for raw in [
        "PDFs", "IDs", "APIs", "GPUs", "EMTs", "RVs", "SSDs", "ICUs", "PDF's", "RV's",
    ] {
        let result = rules.prepare(raw, |_| true, |_| None).unwrap();
        assert_eq!(result.normalized, raw);
        let [Token::Word(w)] = &result.tokens[..] else {
            panic!("{raw}")
        };
        assert!(w.spell, "{raw}");
        assert_eq!(w.raw, raw);
        assert_eq!(
            w.text,
            format!(
                "{}'s",
                raw.trim_end_matches('s')
                    .trim_end_matches('\'')
                    .to_ascii_lowercase()
            )
        );
    }
    for raw in ["NASA", "URLsafe", "Apis", "ids", "RVshell", "PDFS", "JPEGs"] {
        let result = rules.prepare(raw, |_| true, |_| None).unwrap();
        assert!(
            !result
                .tokens
                .iter()
                .any(|t| matches!(t, Token::Word(w) if w.spell && w.text.ends_with("'s"))),
            "{raw}"
        );
    }
}
