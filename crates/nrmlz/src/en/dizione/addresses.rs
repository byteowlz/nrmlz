// SPDX-License-Identifier: Apache-2.0
//! Dizione address/file spelling, modified from tiny-voca `normalize.js`.
use super::*;

static ADDRESS: LazyRe = re!(concat!(
    r#"((?:https?://|www\.)[^\s<>"']+)"#,
    r"|([\w.+-]+@[\w-]+(?:\.[\w-]+)+)",
    r"|((?<![\w@./-])(/?(?:[\w~-]+/)+)?([\w-]+(?:\.[\w-]+)*)\.([A-Za-z][A-Za-z0-9]{0,9})",
    r#"(?![\w-])(/[^\s<>"']*)?)"#,
); needs &[".", "http://", "https://"]);
static SCHEME: LazyRe = re!(r"\A(?:https?://)?(?:www\.)?");
static PIECES: LazyRe = re!(r"[A-Za-z]+|\d+|.");
static PARTS: LazyRe = re!(r"[A-Z]?[a-z]+|[A-Z]+(?![a-z])");
const SHORT_WORDS: &str =
    "my to in on of go up no do me we us it is at by be so or an as if he hi ok";

fn address_number(s: &str) -> R<String> {
    if len(s) <= 2 && !(len(s) == 2 && s.starts_with('0')) {
        return cardinal(s);
    }
    if len(s) == 4 && (1900..=2099).contains(&n(s)) {
        return Ok(numbers::year(n(s)));
    }
    digit_words(s, "zero")
}
fn separator(s: &str) -> Option<&'static str> {
    Some(match s {
        "." => "dot",
        "/" => "slash",
        "@" => "at",
        "-" => "dash",
        "_" => "underscore",
        ":" => "colon",
        "=" => "equals",
        "&" => "and",
        "+" => "plus",
        _ => return None,
    })
}
impl State<'_> {
    fn address_part(&self, part: &str, out: &mut Vec<String>, letters: &mut String) {
        let text = part.to_ascii_lowercase();
        let short =
            part.len() > 1 && (self.is_word)(&text) && (part.len() > 2 || has(SHORT_WORDS, &text));
        if part.len() <= 3 && !short {
            letters.push_str(part);
        } else {
            if !letters.is_empty() {
                out.push(spelled(letters));
                letters.clear();
            }
            out.push(part.to_owned());
        }
    }

    fn spoken_address(&self, core: &str) -> R<String> {
        let pieces = PIECES.find_iter(core)?;
        let mail = core.contains('@');
        let mut host = false;
        let mut out = vec![];
        for (i, m) in pieces.iter().enumerate() {
            let s = m.all();
            let next = pieces.get(i + 1).map_or("", Match::all);
            host |= s == "@";
            if s.chars().all(is_digit) {
                out.push(address_number(s)?);
            } else if !s.chars().all(char::is_alphabetic) {
                if let Some(s) = separator(s) {
                    out.push(s.to_owned());
                }
            } else {
                let lower = s.to_lowercase();
                if i > 0
                    && pieces[i - 1].all() == "."
                    && (host || !mail)
                    && (matches!(next, "" | "/" | ":" | "?" | "#")
                        || (len(s) <= 3
                            && (self.rules.endings.contains_key(&lower)
                                || !(self.is_word)(&lower))))
                {
                    out.push(
                        if self.rules.endings.get(&lower).is_some_and(|s| s == "word") {
                            lower
                        } else {
                            spelled(s)
                        },
                    );
                } else {
                    let mut letters = String::new();
                    for part in PARTS.find_iter(s)? {
                        self.address_part(part.all(), &mut out, &mut letters);
                    }
                    if !letters.is_empty() {
                        out.push(spelled(&letters));
                    }
                }
            }
        }
        Ok(out.join(" "))
    }

    pub(super) fn addresses(&self, text: &str) -> R<String> {
        ADDRESS.sub_fn(text, |m| {
            let whole = m.all();
            let text = whole.trim_end_matches(['.', ',', ';', ':', '!', '?', ')']);
            let tail = &whole[text.len()..];
            if m.get(3).is_some() {
                let ending = m.g(6);
                let lower_end = ending.to_ascii_lowercase();
                let known = self.rules.endings.contains_key(&lower_end);
                let marked = m.get(4).is_some() || m.get(7).is_some() || m.g(5).contains('_');
                if !(known
                    || (marked
                        && len(ending) <= 5
                        && (lower(ending) || upper(ending))
                        && !(self.is_word)(&lower_end)))
                {
                    return Ok(whole.to_owned());
                }
            }
            let core = SCHEME.sub_lit(text, "")?;
            let spoken = self.spoken_address(core.trim_end_matches('/'))?;
            Ok(format!(" {spoken} {tail}"))
        })
    }
}
