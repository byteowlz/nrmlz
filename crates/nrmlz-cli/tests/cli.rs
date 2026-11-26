//! Smoke tests of the `nrmlz` binary (with a throw-away config directory).

use std::io::Write;
use std::process::{Command, Stdio};

fn nrmlz(args: &[&str], stdin: &str) -> (String, bool) {
    let dir = std::env::temp_dir().join(format!("nrmlz-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nrmlz"))
        .args(args)
        .env("XDG_CONFIG_HOME", &dir)
        .env_remove("NRMLZ_LEXICON")
        .env_remove("NRMLZ_LEXICON_STAGE")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), out.status.success())
}

#[test]
fn argument_and_lines() {
    assert_eq!(
        nrmlz(&["de", "Am 3. Mai um 15:30 Uhr"], "").0,
        "Am dritten Mai um fünfzehn Uhr dreißig.\n"
    );
    assert_eq!(
        nrmlz(&["de"], "3 kg\n1 h\n").0,
        "drei Kilogramm.\neine Stunde.\n"
    );
}

#[test]
fn whole_jsonl_and_stream() {
    assert_eq!(
        nrmlz(&["de", "--whole"], "# Titel\n\n- 2 Punkte\n").0,
        "Titel. zwei Punkte.\n"
    );
    let (out, ok) = nrmlz(&["de", "--jsonl"], "{\"text\": \"5 km/h\", \"id\": 7}\n");
    assert!(ok);
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["normalized"], "fünf Kilometer pro Stunde.");
    assert_eq!(v["id"], 7);
    let (out, _) = nrmlz(
        &["de", "--stream"],
        "Er kommt am 3. Mai an. Dann z. B. weiter und noch etwas mehr",
    );
    assert_eq!(
        out,
        "Er kommt am dritten Mai an. \nDann zum Beispiel weiter und noch etwas mehr.\n"
    );
}

#[test]
fn english_and_reference_profiles() {
    assert_eq!(
        nrmlz(&["en", "It costs $5.50."], "").0,
        "It costs five dollars and fifty cents.\n"
    );
    assert_eq!(
        nrmlz(&["de", "--profile", "reference", "3,5 kg."], "").0,
        "drei Komma, fünf Kilogramm.\n"
    );
    assert_eq!(
        nrmlz(&["de", "3,5 kg."], "").0,
        "drei Komma fünf Kilogramm.\n"
    );
    assert_eq!(
        nrmlz(&["de", "--decimal-pause", "3,5 kg."], "").0,
        "drei Komma, fünf Kilogramm.\n"
    );
    assert!(!nrmlz(&["en", "--stream"], "hello").1);
}

#[test]
fn romance_cli_routes_explicit_locales() {
    let (langs, ok) = nrmlz(&["langs"], "");
    assert!(ok);
    for tag in ["es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR"] {
        assert!(langs
            .lines()
            .any(|line| line.starts_with(&format!("{tag}\t"))));
        assert!(!nrmlz(&[tag, "--stream"], "5").1);
    }
    for tag in ["es", "it", "pt"] {
        assert!(!nrmlz(&[tag], "5").1);
    }

    for (args, input, expected) in [
        (
            &["es-ES", "Hay 1.234 m."][..],
            "",
            "Hay mil doscientos treinta y cuatro metros.\n",
        ),
        (
            &["es-mx"][..],
            "Hay 1.234 m.\n",
            "Hay uno punto dos tres cuatro metros.\n",
        ),
        (
            &["es-ES", "--whole"][..],
            "¡Pagá 2 €!\n\n¿Sí?",
            "¡Pagá dos euros!\n\n¿Sí?\n",
        ),
        (
            &["it-IT", "L’acqua costa 1,50 €."][..],
            "",
            "L’acqua costa un euro e cinquanta centesimi.\n",
        ),
        (
            &["pt-pt", "--whole"][..],
            "São 16.\n\nHá 2 km.",
            "São dezasseis.\n\nHá dois quilómetros.\n",
        ),
    ] {
        assert_eq!(nrmlz(args, input), (expected.into(), true), "{args:?}");
    }
    for (tag, input, expected) in [
        (
            "es-AR",
            "¡Pagá 5,50 ARS!",
            "¡Pagá cinco pesos argentinos con cincuenta centavos!",
        ),
        (
            "pt-BR",
            "São 16 e 2 km.",
            "São dezesseis e dois quilômetros.",
        ),
    ] {
        let row = serde_json::json!({"text":input,"id":7}).to_string();
        let (out, ok) = nrmlz(&[tag, "--jsonl"], &row);
        assert!(ok);
        let row: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(row["normalized"], expected);
        assert_eq!(row["id"], 7);
    }
}

#[test]
fn lexicon_file_and_stage() {
    let dir = std::env::temp_dir().join(format!("nrmlz-lex-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lex = dir.join("terms.toml");
    std::fs::write(&lex, "[terms]\nKubernetes = \"Kubernetis\"\n").unwrap();
    let lex = lex.to_str().unwrap();
    assert_eq!(
        nrmlz(&["de", "--lexicon", lex, "Kubernetes auf 3 Knoten"], "").0,
        "Kubernetis auf drei Knoten.\n"
    );
    assert_eq!(
        nrmlz(
            &[
                "de",
                "--lexicon",
                lex,
                "--lexicon-stage",
                "after",
                "Kubernetes 2"
            ],
            ""
        )
        .0,
        "Kubernetis zwei.\n"
    );
    let (_, ok) = nrmlz(&["de", "--lexicon", "/nonexistent/terms.toml", "x"], "");
    assert!(!ok);
}

fn nrmlz_in(dir: &std::path::Path, args: &[&str], stdin: &str) -> (String, String, bool) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nrmlz"))
        .args(args)
        .env("XDG_CONFIG_HOME", dir)
        .env_remove("NRMLZ_LEXICON")
        .env_remove("NRMLZ_LEXICON_STAGE")
        .env_remove("NRMLZ_ENGINE")
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
        out.status.success(),
    )
}

#[test]
fn engine_lexicons_layer_shipped_and_user_entries() {
    let dir = std::env::temp_dir().join(format!("nrmlz-engine-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // shipped Pocket list applies with --engine
    assert_eq!(
        nrmlz_in(
            &dir,
            &["de", "--engine", "pocket-bilingual", "Das Update ist da."],
            ""
        )
        .0,
        "Das Abdäht ist da.\n"
    );
    // a new engine starts empty; add, use, list, override, remove
    assert_eq!(
        nrmlz_in(&dir, &["de", "--engine", "qwen", "Ginee lacht."], "").0,
        "Ginee lacht.\n"
    );
    assert!(
        nrmlz_in(
            &dir,
            &["lexicon", "add", "--engine", "qwen", "--lang", "de", "Ginee", "Dschinie"],
            ""
        )
        .2
    );
    assert!(
        nrmlz_in(
            &dir,
            &[
                "lexicon",
                "add",
                "--engine",
                "qwen",
                "--lang",
                "de",
                "Kaffee-Bar",
                "Kaffee Bahr"
            ],
            ""
        )
        .2
    );
    assert_eq!(
        nrmlz_in(
            &dir,
            &["de", "--engine", "qwen", "Ginee lacht in der Kaffee-Bar."],
            ""
        )
        .0,
        "Dschinie lacht in der Kaffee Bahr.\n"
    );
    assert!(
        nrmlz_in(
            &dir,
            &[
                "lexicon",
                "add",
                "--engine",
                "qwen",
                "--lang",
                "de",
                "ginee",
                "Dschienie"
            ],
            ""
        )
        .2
    );
    assert_eq!(
        nrmlz_in(&dir, &["de", "--engine", "qwen", "Ginee lacht."], "").0,
        "Dschienie lacht.\n"
    );
    let listed = nrmlz_in(
        &dir,
        &[
            "lexicon", "list", "--engine", "qwen", "--lang", "de", "--json",
        ],
        "",
    )
    .0;
    assert_eq!(listed.lines().count(), 2, "{listed}");
    assert!(listed.contains("\"spoken\":\"Dschienie\"") && listed.contains("\"source\":\"user\""));
    assert!(
        nrmlz_in(
            &dir,
            &["lexicon", "remove", "--engine", "qwen", "--lang", "de", "Ginee"],
            ""
        )
        .2
    );
    assert_eq!(
        nrmlz_in(&dir, &["de", "--engine", "qwen", "Ginee lacht."], "").0,
        "Ginee lacht.\n"
    );
    // user layer overrides a shipped entry, also with different case; mapping to itself switches it off
    assert!(
        nrmlz_in(
            &dir,
            &[
                "lexicon",
                "add",
                "--engine",
                "pocket-bilingual",
                "--lang",
                "de",
                "update",
                "Apdäit"
            ],
            ""
        )
        .2
    );
    assert_eq!(
        nrmlz_in(
            &dir,
            &["de", "--engine", "pocket-bilingual", "Das Update ist da."],
            ""
        )
        .0,
        "Das Apdäit ist da.\n"
    );
    assert!(
        nrmlz_in(
            &dir,
            &[
                "lexicon",
                "add",
                "--engine",
                "pocket-bilingual",
                "--lang",
                "de",
                "Update",
                "Update"
            ],
            ""
        )
        .2
    );
    assert_eq!(
        nrmlz_in(
            &dir,
            &["de", "--engine", "pocket-bilingual", "Das Update ist da."],
            ""
        )
        .0,
        "Das Update ist da.\n"
    );
    // shipped entries cannot be removed, the error says how to switch them off
    let (_, err, ok) = nrmlz_in(
        &dir,
        &[
            "lexicon",
            "remove",
            "--engine",
            "pocket-bilingual",
            "--lang",
            "de",
            "Design",
        ],
        "",
    );
    assert!(!ok && err.contains("shipped entry"), "{err}");
    // bad names are refused; the user file stays valid TOML
    assert!(
        !nrmlz_in(
            &dir,
            &["lexicon", "add", "--engine", "../x", "--lang", "de", "a", "b"],
            ""
        )
        .2
    );
    assert!(
        !nrmlz_in(
            &dir,
            &["lexicon", "add", "--engine", "qwen", "--lang", "fr", "a", "b"],
            ""
        )
        .2
    );
    let path = nrmlz_in(
        &dir,
        &["lexicon", "path", "--engine", "qwen", "--lang", "de"],
        "",
    )
    .0;
    let text = std::fs::read_to_string(path.trim()).unwrap();
    assert!(
        text.contains("[terms]") && text.contains("Kaffee"),
        "{text}"
    );
    // engine + explicit lexicon file: the file is applied on top
    std::fs::write(
        dir.join("extra.toml"),
        "[terms]\n\"Kaffee-Bar\" = \"Café\"\n",
    )
    .unwrap();
    assert_eq!(
        nrmlz_in(
            &dir,
            &[
                "de",
                "--engine",
                "qwen",
                "--lexicon",
                dir.join("extra.toml").to_str().unwrap(),
                "In der Kaffee-Bar."
            ],
            ""
        )
        .0,
        "In der Café.\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
