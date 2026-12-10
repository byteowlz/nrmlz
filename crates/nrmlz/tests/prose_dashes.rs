use nrmlz::{de, normalize, normalize_de, normalize_with, Fix, Lang, Profile};

#[test]
fn prose_break_is_a_comma_without_a_sentence_boundary() {
    let input =
        "Hier ist ein kurzer Testsatz – mit Gedankenstrich – und mit Komma – um Pausen zu prüfen.";
    let expected =
        "Hier ist ein kurzer Testsatz, mit Gedankenstrich, und mit Komma, um Pausen zu prüfen.";
    for (written, spoken) in [
        (input, expected),
        ("Bitte warten—ich komme.", "Bitte warten, ich komme."),
    ] {
        assert_eq!(normalize_de(written), spoken);
        assert_eq!(normalize(Lang::De, written), spoken);
        assert_eq!(de::normalize(written), spoken);
    }
    assert_ne!(
        normalize_with(
            Lang::De,
            input,
            Profile::NRMLZ.without(Fix::ProseDashes),
            None
        ),
        expected
    );
}

// This is an observation baseline, including intentional negative controls. Update a row only
// with evidence that the pinned reader and its model vocabulary handle the new cue.
#[test]
fn shared_pause_audit_normalization() {
    for line in include_str!("../../../tests/prosody/de-pause-audit.jsonl").lines() {
        let row: serde_json::Value = serde_json::from_str(line).unwrap();
        let text = row["text"].as_str().unwrap();
        assert_eq!(
            normalize(Lang::De, text),
            row["normalized"].as_str().unwrap(),
            "{}",
            row["id"]
        );
    }
}

#[test]
fn only_prose_dashes_change() {
    for s in [
        "Mo – Fr",
        "Mo — Fr",
        "Montag – Freitag",
        "Januar – März",
        "10 – 12 Uhr",
        "10 — 12 Uhr",
        "Berlin–Hamburg",
        "Mikrofon-Zugriff",
        "Schleswig-Holstein",
        "10 – 4 = 6",
        "Hallo. Weiter!",
        "Das gilt für §§ 3–5.",
        "3. – 5. Mai",
    ] {
        assert_eq!(
            normalize_de(s),
            normalize_with(Lang::De, s, Profile::NRMLZ.without(Fix::ProseDashes), None),
            "{s}"
        );
    }
}
