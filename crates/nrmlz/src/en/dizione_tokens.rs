// SPDX-License-Identifier: Apache-2.0
//! Tokenization after Dizione rewrites; parts of `tiny-voca/js/dizione/normalize.js`.
//! This module does not run those rewrites or change default English normalization.

use crate::pyre::{re, LazyRe, Re};
use crate::pystr::{is_alnum, is_space};
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

pub(super) const SPELL: char = '\u{e000}';
pub(super) const END: char = '\u{e001}';
pub(super) const INLINE: char = '\u{e003}';
pub(super) const INLINE_BASE: u32 = 0xe100;
const MARKS: &str = ",.?!;:\"'()—…/";
type Words = LazyLock<HashSet<&'static str>>;
static INITIALISMS: Words = LazyLock::new(|| {
    "US IT AI ID UN EU UK LA AD BC AM PM OS PE PA MA LED SAT RIP ER"
        .split_ascii_whitespace()
        .collect()
});
static CARDINAL_AFTER: Words = LazyLock::new(|| {
    "war chapter part book volume act scene section phase type class level stage title article appendix world".split_ascii_whitespace().collect()
});
static LABELLED: Words = LazyLock::new(|| {
    "plan vitamin grade type option class section part team group exhibit appendix point model series hepatitis level".split_ascii_whitespace().collect()
});
static SOUNDS: Words = LazyLock::new(|| {
    "sh shh ss zz hm hmm mm tsk psst pfft hmph psh pssh"
        .split_ascii_whitespace()
        .collect()
});
const LEADING_APOSTROPHE: &[&str] = &[
    "'em", "'tis", "'twas", "'til", "'cause", "'bout", "'round", "'n",
];
const ROMAN: &[(&str, u16)] = &[
    ("II", 2),
    ("III", 3),
    ("IV", 4),
    ("VI", 6),
    ("VII", 7),
    ("VIII", 8),
    ("IX", 9),
    ("XI", 11),
    ("XII", 12),
    ("XIII", 13),
    ("XIV", 14),
    ("XV", 15),
    ("XVI", 16),
    ("XVIII", 18),
    ("XX", 20),
];

static STREAM: LazyRe = LazyLock::new(|| {
    Re::new(&format!(
        r"{SPELL}([A-Za-z ]+){END}|{INLINE}(.){INLINE}|('?[A-Za-z]+(?:'[A-Za-z]+)*)|(\d+)|(-)|(\S)"
    ))
});
static RUNS: LazyRe = re!(r"[A-Za-z]{2,}");
static CAPS: LazyRe = re!(r"\A[a-z]+(?:[A-Z][a-z]+)*[A-Z]{2,}(?:'s)?\Z");
static CAMEL: LazyRe = re!(r"[A-Z]?[a-z']+|[A-Z]+(?![a-z])");
static FOLLOWING: LazyRe = re!(r"\A\s*[A-Za-z]");
static SHORT: LazyRe = re!(r#"\A[.!?…,;:—"')]*(?:\s|$)"#);
static REPLY: LazyRe = re!(r#"\A(?:[.?…,;—]*["']?(?:\s|$)|!+["']?\s*$)"#);

pub type Phones = Vec<(String, u8)>;

/// Handoff from the text rules to the phonemic reader. Raw case and attachment are significant.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "lexicon-json",
    derive(serde::Serialize, serde::Deserialize),
    serde(untagged)
)]
pub enum Token {
    Mark { mark: String },
    Word(Word),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "lexicon-json", derive(serde::Serialize, serde::Deserialize))]
pub struct Word {
    pub text: String,
    pub attach: bool,
    pub raw: String,
    pub spell: bool,
    pub phones: Option<Phones>,
    #[cfg_attr(feature = "lexicon-json", serde(default))]
    pub hyphen: bool,
}

impl Word {
    fn new(text: &str, raw: &str) -> Self {
        Self {
            text: text.to_owned(),
            raw: raw.to_owned(),
            ..Self::default()
        }
    }
}

impl Token {
    fn mark(c: char) -> Self {
        Self::Mark {
            mark: c.to_string(),
        }
    }
    fn is_mark(&self) -> bool {
        matches!(self, Self::Mark { .. })
    }
    fn opaque_separator(&self) -> bool {
        matches!(self, Self::Mark { mark } if mark == "/")
    }
    fn hard_boundary(&self) -> bool {
        matches!(self, Self::Mark {mark} if !matches!(mark.as_str(), "\"" | "'" | "(" | ")" | "/"))
    }
}

#[derive(Debug, Clone)]
struct Chat {
    said: String,
    alone: bool,
}

/// Table-dependent portion of the tokenizer. The lexicon is injected instead of imported into nrmlz.
#[derive(Debug, Clone, Default)]
pub struct Tokenizer {
    chat: HashMap<String, Chat>,
}

fn upper(s: &str) -> bool {
    s.bytes().any(|c| c.is_ascii_uppercase()) && !s.bytes().any(|c| c.is_ascii_lowercase())
}
fn lower(s: &str) -> bool {
    // Callers only test this for one-letter expansions.
    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
}
fn repeated(s: &str) -> bool {
    s.chars()
        .next()
        .is_some_and(|first| s.chars().all(|c| c == first))
}

fn unstretched(word: &str) -> Vec<String> {
    let mut runs: Vec<(char, usize)> = vec![];
    for c in word.chars() {
        if let Some((_, n)) = runs.last_mut().filter(|(old, _)| *old == c) {
            *n += 1;
        } else {
            runs.push((c, 1));
        }
    }
    if !runs.iter().any(|&(_, n)| n >= 3) {
        return vec![];
    }
    let liked = runs
        .last()
        .is_some_and(|&(c, n)| n >= 3 && "lfsz".contains(c))
        || runs.as_slice() == [('m', word.len())]
        || (runs.len() == 2 && runs[0] == ('t', 1) && runs[1].0 == 'o' && runs[1].1 >= 3);
    let mut out = vec![];
    for (inside, end) in [
        (true, liked),
        (true, !liked),
        (false, liked),
        (false, !liked),
    ] {
        let shaped: String = runs
            .iter()
            .enumerate()
            .flat_map(|(i, &(c, n))| {
                let double = if i + 1 == runs.len() { end } else { inside };
                std::iter::repeat_n(c, if n >= 3 { 1 + usize::from(double) } else { n })
            })
            .collect();
        if !out.contains(&shaped) {
            out.push(shaped);
        }
    }
    out
}

fn chat_words(said: &str, raw: &str) -> Vec<Word> {
    if said == "-" {
        return vec![];
    }
    said.split(is_space)
        .filter(|part| !part.is_empty())
        .map(|part| {
            if let Some(name) = part.strip_prefix('*') {
                Word {
                    spell: true,
                    ..Word::new(&name.to_lowercase(), raw)
                }
            } else {
                Word::new(&part.to_lowercase(), part)
            }
        })
        .collect()
}

fn reply_boundary(out: &[Token], place: usize) -> bool {
    let mut marks = [""; 2];
    for (slot, step) in [-1isize, 1].into_iter().enumerate() {
        let mut at = place;
        while let Some(next) = at.checked_add_signed(step).filter(|&i| i < out.len()) {
            at = next;
            match &out[at] {
                Token::Word(_) => return false,
                Token::Mark { .. } if !out[at].hard_boundary() => continue,
                Token::Mark { mark } => {
                    marks[slot] = mark;
                    if mark == "," && at.checked_add_signed(step).and_then(|i| out.get(i)).is_some_and(|t| {
                        matches!(t, Token::Word(w) if w.text.chars().count() == 1 && w.text != "i")
                    }) { return false; }
                    break;
                }
            }
        }
    }
    marks != [",", ","]
}

impl Tokenizer {
    /// Read Dizione's `chat.txt`, an asset table, not a Rust-embedded dictionary.
    pub fn new(chat: &str) -> Result<Self, String> {
        static COLUMNS: LazyRe = re!(r"\t+| {2,}");
        let mut out = Self::default();
        for (i, line) in chat.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut columns = vec![];
            let mut at = 0;
            for m in COLUMNS.find_iter(line).map_err(|e| e.to_string())? {
                columns.push(line[at..m.start()].trim());
                at = m.end();
            }
            columns.push(line[at..].trim());
            if columns.len() > 3 || (columns.len() == 3 && columns[2] != "alone") {
                return Err(format!(
                    "chat.txt line {}: only 'alone' can follow the reading",
                    i + 1
                ));
            }
            out.chat.insert(
                columns[0].to_owned(),
                Chat {
                    said: columns.get(1).copied().unwrap_or("-").to_owned(),
                    alone: columns.len() == 3,
                },
            );
        }
        Ok(out)
    }

    fn word_tokens(
        &self,
        raw: &str,
        all_caps: bool,
        previous: &str,
        following: bool,
        fresh: bool,
        is_word: &impl Fn(&str) -> bool,
    ) -> crate::pyre::R<Vec<Word>> {
        // The reader already applies the phonological plural to spelled
        // possessives. Use that same suffix key for plurals, keeping raw exact.
        if let Some(stem) = raw
            .strip_suffix("'s")
            .or_else(|| raw.strip_suffix('s'))
            .filter(|stem| super::abbreviations::inflected_initialism(stem))
        {
            return Ok(vec![Word {
                spell: true,
                ..Word::new(&format!("{}'s", stem.to_ascii_lowercase()), raw)
            }]);
        }
        let text = raw.to_lowercase();
        if let Some(chat) = self
            .chat
            .get(&text)
            .filter(|c| !c.alone && (raw.len() > 1 || lower(raw)))
        {
            return Ok(chat_words(&chat.said, raw));
        }
        if let Some(&(_, n)) = ROMAN
            .iter()
            .find(|&&(s, _)| raw == s && previous.starts_with(char::is_uppercase))
        {
            let n = n.to_string();
            let spoken = if CARDINAL_AFTER.contains(previous.to_lowercase().as_str()) {
                super::dizione_numbers::cardinal(&n).unwrap()
            } else {
                format!("the {}", super::dizione_numbers::ordinal(&n).unwrap())
            };
            return Ok(spoken
                .split_ascii_whitespace()
                .map(|part| Word::new(part, raw))
                .collect());
        }
        let possessive = text.ends_with("'s");
        let stem = if possessive {
            &raw[..raw.len() - 2]
        } else {
            raw
        };
        if stem.len() == 1 && stem != "'" {
            let label = stem == "A"
                && !previous.is_empty()
                && (!following || (!fresh && LABELLED.contains(previous.to_lowercase().as_str())));
            return Ok(vec![Word {
                spell: !matches!(stem, "a" | "A" | "I" | "i") || possessive || label,
                ..Word::new(&text, raw)
            }]);
        }
        if stem.len() > 2
            && stem.starts_with(['S', 's', 'Z', 'z'])
            && repeated(&text)
            && (all_caps || !upper(stem))
        {
            return Ok(vec![Word {
                phones: Some(vec![(text[..1].to_owned(), 0)]),
                ..Word::new(&text, raw)
            }]);
        }
        if upper(stem)
            && !stem.contains('\'')
            && (2..=5).contains(&stem.len())
            && (!all_caps || !is_word(&stem.to_lowercase()))
            && (INITIALISMS.contains(stem) || !is_word(&stem.to_lowercase()))
        {
            return Ok(vec![Word {
                spell: true,
                ..Word::new(&text, raw)
            }]);
        }
        let capitals = CAPS.is_match(raw)?;
        if capitals || !is_word(&text) {
            if let Some(candidate) = (!capitals)
                .then(|| unstretched(&text))
                .into_iter()
                .flatten()
                .find(|s| is_word(s))
            {
                return Ok(vec![Word::new(&candidate, raw)]);
            }
            let parts = CAMEL.find_iter(raw)?;
            if parts.len() > 1 && parts.iter().map(|m| m.all().len()).sum::<usize>() == raw.len() {
                let mut out: Vec<Word> = vec![];
                for m in parts {
                    let part = m.all();
                    let lower = part.to_lowercase();
                    let spelled = part.len() == 1
                        || (upper(part)
                            && ((capitals && INITIALISMS.contains(part)) || !is_word(&lower)));
                    if let Some(last) = out
                        .last_mut()
                        .filter(|w| w.spell && capitals && (spelled || part == "'s"))
                    {
                        last.text.push_str(&lower);
                        last.raw.push_str(part);
                    } else {
                        out.push(Word {
                            spell: spelled,
                            attach: !out.is_empty(),
                            ..Word::new(&lower, part)
                        });
                    }
                }
                return Ok(out);
            }
        }
        Ok(vec![Word::new(&text, raw)])
    }

    pub(super) fn chat_expansion(&self, word: &str) -> Option<&str> {
        self.chat.get(word).map(|row| row.said.as_str())
    }

    /// Tokenize text **after** the Dizione rewrite passes. The inline side table supplies explicit
    /// pronunciations (already decoded/validated by the reading layer) for private-use markers.
    pub fn tokenize_rewritten(
        &self,
        text: &str,
        inline: &[(String, Phones)],
        is_word: impl Fn(&str) -> bool,
    ) -> crate::pyre::R<Vec<Token>> {
        self.tokenize_with_slashes(text, inline, &[], is_word)
    }

    pub(super) fn tokenize_with_slashes(
        &self,
        text: &str,
        inline: &[(String, Phones)],
        slash_offsets: &[usize],
        is_word: impl Fn(&str) -> bool,
    ) -> crate::pyre::R<Vec<Token>> {
        let runs = RUNS.find_iter(text)?;
        let all_caps = runs.len() >= 3
            && runs.iter().filter(|m| upper(m.all())).count() as f64 >= 0.6 * runs.len() as f64;
        let mut out: Vec<Token> = vec![];
        let mut attach = false;
        let mut previous = "";
        let mut fresh = true;
        let mut short = vec![];
        let mut replies = vec![];
        let mut slashes = slash_offsets.iter().copied().peekable();
        for m in STREAM.find_iter(text)? {
            while slashes.next_if(|&offset| offset < m.start()).is_some() {
                out.push(Token::mark('/'));
            }
            let before = m.before().chars().next_back().unwrap_or(' ');
            let after = m.after();
            let mut added = if let Some(spelled) = m.get(1) {
                vec![Word {
                    spell: true,
                    ..Word::new(&spelled.replace(' ', "").to_lowercase(), spelled)
                }]
            } else if let Some(marker) = m.get(2) {
                let code = marker.chars().next().unwrap() as u32;
                let Some((written, phones)) = code
                    .checked_sub(INLINE_BASE)
                    .and_then(|i| inline.get(i as usize))
                else {
                    return Err(crate::Error::Regex(
                        "Dizione inline marker is outside the side table".into(),
                    ));
                };
                vec![Word {
                    phones: Some(phones.clone()),
                    ..Word::new(&written.to_lowercase(), written)
                }]
            } else if let Some(mut word) = m.get(3) {
                if word.starts_with('\'') {
                    let lower = word.to_lowercase();
                    if !LEADING_APOSTROPHE.contains(&lower.as_str()) {
                        out.push(Token::mark('\''));
                        word = &word[1..];
                    } else if !is_word(&lower) {
                        word = &word[1..];
                    }
                }
                let added = self.word_tokens(
                    word,
                    all_caps,
                    previous,
                    FOLLOWING.is_match(after)?,
                    fresh,
                    &is_word,
                )?;
                previous = word;
                if added.len() == 1
                    && matches!(word, "Ss" | "ss" | "Zz" | "zz")
                    && (is_space(before) || "\"'(".contains(before))
                    && SHORT.is_match(after)?
                {
                    short.push(out.len());
                }
                if added.len() == 1
                    && (word.len() > 1 || lower(word))
                    && (is_space(before) || "\"'".contains(before))
                    && self.chat.get(&word.to_lowercase()).is_some_and(|c| c.alone)
                    && REPLY.is_match(after)?
                {
                    replies.push(out.len());
                }
                added
            } else if let Some(number) = m.get(4) {
                let reading = super::dizione_numbers::number_words(number)
                    .ok_or_else(|| crate::Error::Regex("Dizione invalid decimal integer".into()))?;
                reading
                    .split_ascii_whitespace()
                    .map(|word| Word::new(word, number))
                    .collect()
            } else if m.get(5).is_some() {
                // A surviving slash records a written gap for downstream phrase lookup.
                // Ignore it for the pre-existing phoneme attachment rules.
                attach = out
                    .iter()
                    .rfind(|token| !token.opaque_separator())
                    .is_some_and(|token| !token.is_mark())
                    && !is_space(before)
                    && after.starts_with(is_alnum);
                continue;
            } else {
                let mark = m.all().chars().next().unwrap();
                if MARKS.contains(mark) {
                    if !(mark == '\'' && is_alnum(before) && after.starts_with(is_alnum)) {
                        out.push(Token::mark(mark));
                    }
                    if ".!?;…".contains(mark) {
                        fresh = true;
                    }
                }
                vec![]
            };
            if let Some(first) = added.first_mut().filter(|_| attach) {
                first.attach = true;
                first.hyphen = true;
            }
            fresh &= added.is_empty();
            out.extend(added.into_iter().map(Token::Word));
            attach = false;
        }
        for at in short {
            let start = out[..at]
                .iter()
                .rposition(Token::hard_boundary)
                .map_or(0, |i| i + 1);
            let end = out[at + 1..]
                .iter()
                .position(Token::hard_boundary)
                .map_or(out.len(), |i| at + 1 + i);
            let sounds_only = out[start..end].iter().all(|t| match t {
                Token::Word(w) => {
                    SOUNDS.contains(w.text.as_str()) || (w.phones.is_some() && repeated(&w.text))
                }
                _ => true,
            });
            if let (true, Token::Word(w)) = (sounds_only, &mut out[at]) {
                w.phones = Some(vec![(w.text[..1].to_owned(), 0)]);
            }
        }
        for at in replies.into_iter().rev() {
            if let (true, Token::Word(w)) = (reply_boundary(&out, at), &out[at]) {
                let raw = &w.raw;
                let words = chat_words(&self.chat[&raw.to_lowercase()].said, raw);
                out.splice(at..=at, words.into_iter().map(Token::Word));
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_context_and_distinguishes_hyphens_from_camel_case() {
        let t = Tokenizer::default();
        let result = t
            .tokenize_rewritten("Henry VIII's \"twenty-nine\" RTX iPhone", &[], |w| {
                w == "phone"
            })
            .unwrap();
        let words: Vec<_> = result
            .iter()
            .filter_map(|t| {
                if let Token::Word(w) = t {
                    Some(w)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(),
            ["henry", "viii's", "twenty", "nine", "rtx", "i", "phone"]
        );
        assert!(words[1].spell && words[4].spell);
        assert_eq!(words[4].raw, "RTX");
        assert!(words[3].attach && words[3].hyphen);
        assert!(words[6].attach && !words[6].hyphen);
        assert_eq!(result.iter().filter(|t| t.is_mark()).count(), 2);
    }

    #[test]
    fn emits_inline_names_and_contextual_forms() {
        let t = Tokenizer::new("lol  *LOL  alone\nzz  -\n").unwrap();
        let prepared = format!("Henry VIII. lol. {INLINE}\u{e100}{INLINE} {SPELL}P M{END} 042");
        let tokens = t
            .tokenize_rewritten(
                &prepared,
                &[("e.g.".into(), vec![("iː".into(), 1)])],
                |_| false,
            )
            .unwrap();
        let words: Vec<_> = tokens
            .iter()
            .filter_map(|t| {
                if let Token::Word(w) = t {
                    Some(w)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(),
            ["henry", "the", "eighth", "lol", "e.g.", "pm", "zero", "four", "two"]
        );
        assert!(words[3].spell && words[5].spell);
        assert_eq!(words[2].raw, "VIII");
        assert_eq!(words[4].phones, Some(vec![("iː".into(), 1)]));
    }
}
