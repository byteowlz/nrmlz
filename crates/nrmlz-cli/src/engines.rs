//! Respelling lexicons per TTS engine: the list shipped with nrmlz plus the user's own layer.
//!
//! Layers, later wins: shipped list of the engine (if any) -> `$XDG_CONFIG_HOME/nrmlz/lexicons/<engine>/<lang>.toml`.
//! The user file is plain TOML (`case_sensitive = false`, one `Term = "Spoken"` per line under `[terms]`); it is
//! written by `nrmlz lexicon add/remove` and may also be edited by hand. Mapping a word to itself switches a
//! shipped entry off.

use std::collections::BTreeMap;
use std::path::PathBuf;

use nrmlz::Lexicon;

pub const LANGS: &[&str] = &[
    "de", "en", "es-ES", "es-MX", "es-AR", "it-IT", "pt-PT", "pt-BR",
];

pub fn check_engine(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "engine name {name:?}: use lowercase letters, digits and dashes"
        ))
    }
}

pub fn check_lang(lang: &str) -> Result<(), String> {
    if LANGS.contains(&lang) {
        Ok(())
    } else {
        Err(format!("language {lang:?}: one of {}", LANGS.join(", ")))
    }
}

fn base() -> Result<PathBuf, String> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
        .map(|b| b.join("nrmlz").join("lexicons"))
        .ok_or_else(|| "no home directory".to_string())
}

pub fn user_path(engine: &str, lang: &str) -> Result<PathBuf, String> {
    check_engine(engine)?;
    check_lang(lang)?;
    Ok(base()?.join(engine).join(format!("{lang}.toml")))
}

/// One merged entry with the layer it comes from.
pub struct Listed {
    pub term: String,
    pub spoken: String,
    pub source: &'static str,
}

fn parse(text: &str, what: &str) -> Result<Lexicon, String> {
    Lexicon::from_toml(text).map_err(|e| format!("{what}: {e}"))
}

/// The engine's layers merged (shipped, then user), with the source of every surviving entry.
pub fn load(engine: &str, lang: &str) -> Result<(Lexicon, Vec<Listed>), String> {
    let mut lex = Lexicon::new();
    let mut listed: Vec<Listed> = Vec::new();
    let mut layers: Vec<(&'static str, Lexicon)> = Vec::new();
    if let Some(text) = nrmlz::lexicon::shipped(engine, lang) {
        layers.push(("shipped", parse(text, &format!("shipped {engine}/{lang}"))?));
    }
    let user = user_path(engine, lang)?;
    if user.exists() {
        let text =
            std::fs::read_to_string(&user).map_err(|e| format!("{}: {e}", user.display()))?;
        layers.push(("user", parse(&text, &user.display().to_string())?));
    }
    for (source, layer) in layers {
        for e in layer.entries() {
            listed.retain(|l| l.term.to_lowercase() != e.term.to_lowercase());
            listed.push(Listed {
                term: e.term.clone(),
                spoken: e.replacement.clone(),
                source,
            });
        }
        lex.merge(layer).map_err(|e| e.to_string())?;
    }
    Ok((lex, listed))
}

fn header(engine: &str, lang: &str) -> String {
    format!(
        "# nrmlz respellings for TTS engine \"{engine}\", language \"{lang}\" (user layer, applied after the shipped list).\n\
         # Written by `nrmlz lexicon add/remove`; hand edits are fine: one `Term = \"Spoken\"` per line under [terms].\n\
         # A word mapped to itself switches a shipped entry off.\n\
         case_sensitive = false\n\n[terms]\n"
    )
}

/// The key of a single `key = value` line, if the line is one.
fn line_key(line: &str) -> Option<String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let table: toml::Table = toml::from_str(t).ok()?;
    if table.len() == 1 {
        table.keys().next().cloned()
    } else {
        None
    }
}

fn entry_line(term: &str, spoken: &str) -> Result<String, String> {
    let mut m = BTreeMap::new();
    m.insert(term.to_string(), spoken.to_string());
    toml::to_string(&m)
        .map(|s| s.trim_end().to_string())
        .map_err(|e| e.to_string())
}

/// Add or replace an entry in the user file. Returns the file path.
pub fn add(engine: &str, lang: &str, term: &str, spoken: &str) -> Result<PathBuf, String> {
    let term = term.trim();
    let spoken = spoken.trim();
    if term.is_empty() || spoken.is_empty() {
        return Err("term and spoken form must not be empty".into());
    }
    if term.contains('\n') || spoken.contains('\n') {
        return Err("one line per entry".into());
    }
    let path = user_path(engine, lang)?;
    let old = if path.exists() {
        std::fs::read_to_string(&path).map_err(|e| e.to_string())?
    } else {
        header(engine, lang)
    };
    if !old.lines().any(|l| l.trim() == "[terms]") {
        return Err(format!("{}: no [terms] table", path.display()));
    }
    let line = entry_line(term, spoken)?;
    let mut replaced = false;
    let mut out: Vec<String> = Vec::new();
    for l in old.lines() {
        if line_key(l).is_some_and(|k| k.to_lowercase() == term.to_lowercase()) {
            if !replaced {
                out.push(line.clone());
                replaced = true;
            }
        } else {
            out.push(l.to_string());
        }
    }
    if !replaced {
        out.push(line);
    }
    write_checked(&path, &(out.join("\n") + "\n"))?;
    Ok(path)
}

/// Remove an entry from the user file. Shipped entries cannot be removed, only overridden.
pub fn remove(engine: &str, lang: &str, term: &str) -> Result<PathBuf, String> {
    let path = user_path(engine, lang)?;
    let old = if path.exists() {
        std::fs::read_to_string(&path).map_err(|e| e.to_string())?
    } else {
        String::new()
    };
    let lower = term.trim().to_lowercase();
    let kept: Vec<&str> = old
        .lines()
        .filter(|l| line_key(l).is_none_or(|k| k.to_lowercase() != lower))
        .collect();
    if kept.len() == old.lines().count() {
        let shipped = nrmlz::lexicon::shipped(engine, lang)
            .and_then(|t| Lexicon::from_toml(t).ok())
            .is_some_and(|l| l.entries().iter().any(|e| e.term.to_lowercase() == lower));
        return Err(if shipped {
            format!("{term:?} is a shipped entry; switch it off with `nrmlz lexicon add --engine {engine} --lang {lang} {term} {term}`")
        } else {
            format!("{term:?} is not in {}", path.display())
        });
    }
    write_checked(&path, &(kept.join("\n") + "\n"))?;
    Ok(path)
}

/// Write atomically and only if the result still parses as a lexicon.
fn write_checked(path: &PathBuf, text: &str) -> Result<(), String> {
    parse(text, &path.display().to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("toml.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}
