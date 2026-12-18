use nrmlz::{normalize, normalize_with, Fix, Lang, Profile};

#[test]
fn german_domain_rule_is_default_only_and_keeps_citation_components() {
    let input = "Siehe §§ 002a ff.";
    assert_eq!(
        normalize(Lang::De, input),
        "Siehe Paragrafen null null zwei a folgende."
    );
    let reference = normalize_with(Lang::De, input, Profile::REFERENCE, None);
    assert!(!reference.contains("folgende"));
    let without = normalize_with(
        Lang::De,
        input,
        Profile::NRMLZ.without(Fix::DomainReadings),
        None,
    );
    assert!(!without.contains("folgende"));
    assert_eq!(
        normalize(Lang::De, "Az. 2 BvR 009/04."),
        "Aktenzeichen zwei B v R null null neun Strich null vier."
    );
    assert_eq!(
        normalize(Lang::De, "Die Probe enthält 1 IE und 0,01 mg."),
        "Die Probe enthält eine Internationale Einheit und null Komma null eins Milligramm."
    );
}

#[test]
fn german_scoped_readings_survive_stream_cuts_and_respect_the_domain_switch() {
    let source = "Siehe Rs. C-037/08. Befund: RR 118/76. Der Bericht folgt später.";
    let expected = "Siehe Rechtssache C null drei sieben Strich null acht. Befund: err err einhundertachtzehn zu sechsundsiebzig. Der Bericht folgt später.";
    assert_eq!(normalize(Lang::De, source), expected);
    for width in [1, 7, 16] {
        let mut stream = nrmlz::de::StreamNormalizer::new();
        let mut out = String::new();
        for part in source.chars().collect::<Vec<_>>().chunks(width) {
            out.push_str(&stream.push(&part.iter().collect::<String>()));
        }
        out.push_str(&stream.flush(""));
        assert_eq!(out, expected, "chunk width {width}");
    }
    for profile in [
        Profile::REFERENCE,
        Profile::NRMLZ.without(Fix::DomainReadings),
    ] {
        let out = normalize_with(Lang::De, source, profile, None);
        assert!(!out.contains("Rechtssache") && !out.contains(" zu "));
    }
}

#[test]
fn german_code_extensions_follow_existing_profile_switches() {
    for (fix, input, expected) in [
        (
            Fix::Initialisms,
            "Eine Folie aus PTFE liegt bereit.",
            "Eine Folie aus peh teh eff eh liegt bereit.",
        ),
        (
            Fix::Initialisms,
            "Hier gilt die AwSV.",
            "Hier gilt die ah weh ess fau.",
        ),
        (
            Fix::LetterCodes,
            "Prüfe K.M27 bitte.",
            "Prüfe kah Punkt emm siebenundzwanzig bitte.",
        ),
        (
            Fix::MoreAbbreviations,
            "In KW46 beginnt es.",
            "In Kalenderwoche sechsundvierzig beginnt es.",
        ),
    ] {
        assert_eq!(normalize(Lang::De, input), expected);
        for profile in [Profile::REFERENCE, Profile::NRMLZ.without(fix)] {
            assert_ne!(
                normalize_with(Lang::De, input, profile, None),
                expected,
                "{input}"
            );
        }
    }
}

#[test]
fn english_domain_context_does_not_leak_or_supply_a_unit() {
    assert_eq!(
        normalize(Lang::En, "The chart was closed. PRN is a project code."),
        "The chart was closed. PRN is a project code."
    );
    assert_eq!(
        normalize(Lang::En, "The example contains 1 IU, not 10 IU."),
        "The example contains one international unit, not ten international units."
    );
    assert_eq!(
        normalize(Lang::En, "The value is 0.05, and the route is unknown."),
        "The value is zero point zero five, and the route is unknown."
    );
}

#[test]
fn regional_instrument_extensions_never_speak_only_the_prefix() {
    for (tag, id) in [
        ("es-ES", "Ley 003/2024"),
        ("es-MX", "NOM-035-STPS-2018"),
        ("es-AR", "Decreto 007/2024"),
        ("it-IT", "legge n. 007/2024"),
        ("pt-PT", "Lei n.º 007/2024"),
        ("pt-BR", "Lei nº 8.080/1990"),
    ] {
        let lang = tag.parse().unwrap();
        let spoken = normalize(lang, id);
        assert_ne!(spoken, id, "{tag} positive control");
        for suffix in [
            "+02",
            "@v02",
            "?rev=02",
            "#v2+01",
            ":02",
            "/ 02",
            " /02",
            " / 003/04",
        ] {
            let input = format!("{id}{suffix}; {id}.");
            assert_eq!(
                normalize(lang, &input),
                format!("{id}{suffix}; {spoken}."),
                "{tag}: {input}"
            );
        }
    }
}

#[test]
fn regional_domain_rules_do_not_cross_locale_or_rewrite_an_address() {
    let ar = "es-AR".parse().unwrap();
    let mx = "es-MX".parse().unwrap();
    assert_eq!(normalize(ar, "Se cita a la SCJN."), "Se cita a la SCJN.");
    assert_eq!(normalize(mx, "Se cita a la CSJN."), "Se cita a la CSJN.");
    assert_eq!(
        normalize(mx, "La nota clínica indica 0,05 mg."),
        "La nota clínica indica 0,05 mg."
    );
    let it = Lang::It;
    const URL: &str = "La scheda clinica contiene https://example.test/?via=e.v.&art=3.";
    assert_eq!(normalize(it, URL), URL);
    assert_eq!(
        normalize(it, "L’art. 05 è citato."),
        "L’articolo zero cinque è citato."
    );
    let br = "pt-BR".parse().unwrap();
    assert_eq!(
        normalize(br, "O registro lista art. 10º; § 2º."),
        "O registro lista art. 10º; parágrafo segundo."
    );
}
