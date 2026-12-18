use nrmlz::{normalize, normalize_styled, normalize_with, Lang, Lexicon, Profile, SpeechStyle};

const LOCALES: &[&str] = &["es-ES", "es-MX", "es-AR"];
const REGIONAL: &[&str] = &["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"];

#[test]
fn spanish_gold_and_idempotence() {
    gold(include_str!("../../../tests/gold/es.tsv"), LOCALES);
}

#[test]
fn spanish_morphology_gold_and_idempotence() {
    gold(
        include_str!("../../../tests/gold/es-morphology.tsv"),
        LOCALES,
    );
}

#[test]
fn italian_and_portuguese_gold_and_idempotence() {
    gold(
        include_str!("../../../tests/gold/it-pt.tsv"),
        &["it-IT", "pt-PT", "pt-BR"],
    );
}

#[test]
fn regional_legal_medical_gold_and_idempotence() {
    for rows in [
        include_str!("../../../tests/gold/romance-legal-medical.tsv"),
        include_str!("../../../tests/gold/romance-clinical-values.tsv"),
        include_str!("../../../tests/gold/romance-dose-rates.tsv"),
        include_str!("../../../tests/gold/romance-article-suffixes.tsv"),
        include_str!("../../../tests/gold/romance-instrument-ids.tsv"),
        include_str!("../../../tests/gold/romance-concentrations.tsv"),
        include_str!("../../../tests/gold/romance-concentration-limits.tsv"),
        include_str!("../../../tests/gold/romance-measured-volumes.tsv"),
        include_str!("../../../tests/gold/romance-mass-ranges.tsv"),
        include_str!("../../../tests/gold/romance-route-fields.tsv"),
    ] {
        gold(rows, REGIONAL);
    }
}

fn gold(rows: &str, locales: &[&str]) {
    for line in rows.lines().filter(|l| !l.starts_with('#')) {
        let [selector, input, expected, gate, reason]: [&str; 5] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert!(!reason.is_empty());
        assert!(matches!(gate, "text" | "phony"));
        let tags: Vec<_> = locales
            .iter()
            .copied()
            .filter(|&tag| {
                selector == "*" || selector == tag || (selector == "pt" && tag.starts_with("pt-"))
            })
            .collect();
        assert!(!tags.is_empty(), "{selector}");
        for tag in tags {
            let lang = tag.parse().unwrap();
            assert_eq!(normalize(lang, input), expected, "{tag}: {input}");
            assert_eq!(
                normalize(lang, expected),
                expected,
                "second pass: {tag}: {input}"
            );
        }
    }
}

#[test]
fn locale_requires_an_explicit_supported_region() {
    for (alias, tag) in [
        ("ES_es", "es-ES"),
        ("eS_mX", "es-MX"),
        ("ES_ar", "es-AR"),
        ("IT_it", "it-IT"),
        ("PT_pt", "pt-PT"),
        ("Pt_bR", "pt-BR"),
    ] {
        assert_eq!(alias.parse::<Lang>().unwrap().tag(), tag);
    }
    for unsupported in [
        "es",
        "es-419",
        "es-UY",
        "es-ES-extra",
        "es_MX_extra",
        "es-CL",
        "es-VE",
        "it",
        "it-CH",
        "it-IT-extra",
        "pt",
        "pt-AO",
        "pt-PT-extra",
    ] {
        assert!(unsupported.parse::<Lang>().is_err(), "{unsupported}");
    }
}

#[test]
fn spanish_input_composition_does_not_rewrite_final_lexicon_bytes() {
    for locale in LOCALES {
        let lang = locale.parse().unwrap();
        let nfd = "¡Lleva\u{301} 2 pingu\u{308}inos man\u{303}ana!";
        let expected = "¡Llevá dos pingüinos mañana!";
        assert_eq!(normalize(lang, nfd), expected);
        let style = SpeechStyle {
            letter_names: true,
            code_digits: true,
            phone_chunks: true,
        };
        assert_eq!(
            normalize_styled(lang, nfd, Profile::REFERENCE, None, style),
            expected
        );
        let lex = Lexicon::from_tsv("pingüinos\t12 pingu\u{308}inos").unwrap();
        assert_eq!(
            normalize_with(lang, nfd, Profile::NRMLZ, Some(&lex)),
            "¡Llevá dos 12 pingu\u{308}inos mañana!"
        );
    }
}

#[test]
fn italian_and_portuguese_compose_lexical_forms_without_folding_apostrophes() {
    for (tag, input, expected) in [
        (
            "it-IT",
            "L’acqua e\u{300} qui, perche\u{301} serve a 2 persone.",
            "L’acqua è qui, perché serve a due persone.",
        ),
        (
            "pt-PT",
            "A avo\u{301} bebe d’água e conta 16 pa\u{303}es.",
            "A avó bebe d’água e conta dezasseis pães.",
        ),
        (
            "pt-BR",
            "A avo\u{301} bebe d'água e conta 16 pa\u{303}es.",
            "A avó bebe d'água e conta dezesseis pães.",
        ),
    ] {
        let lang = tag.parse().unwrap();
        assert_eq!(normalize(lang, input), expected);
        let lex = Lexicon::from_tsv("TERMO\t12 d’a\u{301}gua").unwrap();
        let input = format!("{input} TERMO");
        assert_eq!(
            normalize_with(lang, &input, Profile::NRMLZ, Some(&lex)),
            format!("{expected} 12 d’a\u{301}gua")
        );
    }
}

#[test]
fn spanish_keeps_sign_and_rejects_conflicting_markers() {
    let lang = "es-ES".parse().unwrap();
    assert_eq!(
        normalize(lang, "Saldo −€1,01. Variación +1,05 %."),
        "Saldo menos un euro con un céntimo. Variación más uno coma cero cinco por ciento."
    );
    assert_eq!(
        normalize(lang, "−€-1,05; EUR 1,001; $20 €"),
        "−€-1,05; EUR 1,001; $20 €"
    );
}
