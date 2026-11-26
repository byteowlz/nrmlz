//! Independently authored canonical-equivalence regressions; no model or private text needed.
use nrmlz::{de, normalize, normalize_styled, normalize_with, Lang, Lexicon, Profile, SpeechStyle};

fn decomposed(text: &str) -> String {
    text.replace('ä', "a\u{308}")
        .replace('ö', "o\u{308}")
        .replace('ü', "u\u{308}")
        .replace('Ä', "A\u{308}")
        .replace('Ö', "O\u{308}")
        .replace('Ü', "U\u{308}")
}

#[test]
fn canonical_german_before_rules() {
    for input in [
        "fünf",
        "schön",
        "Grüße",
        "Gerät",
        "Wörter",
        "Schüler",
        "Wertschöpfung",
        "Äpfel, Öl und Übung.",
        "Die Tür ist grün. Schöne Grüße für fünf Schüler.",
        "Wörter [en]five books[/en] für Schüler.",
    ] {
        let nfd = decomposed(input);
        let expected = normalize(Lang::De, input);
        assert_eq!(normalize(Lang::De, &nfd), expected, "{input}");
        assert_eq!(nrmlz::normalize_de(&nfd), expected);
        assert_eq!(de::try_normalize(&nfd).unwrap(), expected);
        assert_eq!(
            normalize_styled(Lang::De, &nfd, Profile::NRMLZ, None, SpeechStyle::default()),
            expected
        );
        let mut stream = de::StreamNormalizer::new();
        let mut out = String::new();
        for ch in nfd.chars() {
            out.push_str(&stream.push(&ch.to_string()));
        }
        out.push_str(&stream.flush(""));
        assert_eq!(out, expected);
    }
}

#[test]
fn canonical_input_before_lexicon_but_replacement_bytes_are_final() {
    let replacement = "Gru\u{308}ße 7";
    let mut lex =
        Lexicon::from_json(&format!(r#"{{"terms":{{"Wörter":"{replacement}"}}}}"#)).unwrap();
    for stage in ["before", "after"] {
        lex.set_stage(stage.parse().unwrap());
        for input in ["Wörter!", "Wo\u{308}rter!"] {
            assert_eq!(
                normalize_with(Lang::De, input, Profile::NRMLZ, Some(&lex)),
                format!("{replacement}!")
            );
        }
    }
}

#[test]
fn reference_retains_decomposed_behavior() {
    let input = "fu\u{308}nf";
    let expected = "fu\u{308}enn eff.";
    assert_eq!(
        de::try_normalize_with(input, Profile::REFERENCE).unwrap(),
        expected
    );
    assert_eq!(
        normalize_with(Lang::De, input, Profile::REFERENCE, None),
        expected
    );
    assert_eq!(
        de::normalize_with(input, Profile::NRMLZ.without(nrmlz::Fix::CanonicalUnicode)),
        expected
    );
}
