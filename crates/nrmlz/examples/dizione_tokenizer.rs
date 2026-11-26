//! Compare already rewritten input against the shipped Dizione tokenizer.
//! Input comes from Phony's `english_identity.mjs --rewritten-input`; no copied dictionary.
#[cfg(feature = "lexicon-json")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use nrmlz::en::dizione_tokens::{Token, Tokenizer};
    use serde::Deserialize;
    use std::{
        cell::RefCell,
        collections::HashMap,
        fs,
        io::{self, BufRead},
    };

    #[derive(Deserialize)]
    struct Row {
        corpus: String,
        id: serde_json::Value,
        text: String,
        inline: Vec<(String, Vec<(String, u8)>)>,
        known: HashMap<String, bool>,
        tokens: Vec<Token>,
    }

    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected frontend.json path")?;
    let frontend: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let tokenizer = Tokenizer::new(
        frontend["english"]["tables"]["chat.txt"]
            .as_str()
            .ok_or("missing chat table")?,
    )?;
    let mut rows = 0;
    let mut differences = 0;
    for line in io::stdin().lock().lines() {
        let row: Row = serde_json::from_str(&line?)?;
        rows += 1;
        let missing = RefCell::new(Vec::new());
        let actual = tokenizer.tokenize_rewritten(&row.text, &row.inline, |word| {
            row.known.get(word).copied().unwrap_or_else(|| {
                missing.borrow_mut().push(word.to_owned());
                false
            })
        });
        if actual.as_ref().ok() != Some(&row.tokens) || !missing.borrow().is_empty() {
            differences += 1;
            println!(
                "{}",
                serde_json::json!({
                    "corpus": row.corpus, "id": row.id, "text": row.text, "expected": row.tokens,
                    "actual": actual.map_err(|e|e.to_string()), "unknown_queries": missing.into_inner(),
                })
            );
        }
    }
    eprintln!("rows={rows} differences={differences}");
    if rows == 0 || differences != 0 {
        return Err("Dizione tokenizer comparison did not pass".into());
    }
    Ok(())
}

#[cfg(not(feature = "lexicon-json"))]
fn main() {
    eprintln!("enable lexicon-json to run the Dizione comparison");
    std::process::exit(1);
}
