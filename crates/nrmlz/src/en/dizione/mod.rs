// SPDX-License-Identifier: Apache-2.0
//! Dizione compatibility text layer (modified port of tiny-voca's `normalize.js`).
//! The default English entry point is independent. Phony owns the lexical
//! predicate and decoding of explicit pronunciations; no model is loaded here.
mod addresses;
mod dates_times;
mod figures;
mod identifiers;
mod signs;
#[cfg(test)]
mod tests;

use super::dizione_numbers as numbers;
use super::dizione_tokens::{Phones, Token, Tokenizer, END, INLINE, INLINE_BASE, SPELL};
use crate::pyre::{re, LazyRe, Match, Re, R};
use crate::pystr::{back_chars, decimal_value, is_digit, is_space, lstrip, small_int, strip};
use std::collections::{HashMap, HashSet};
use unicode_normalization::{char::canonical_combining_class, UnicodeNormalization};

const IS: char = '\u{e006}';
const MONTH_PATTERN: &str = "January|February|March|April|May|June|July|August|September|October|November|December|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sept|Sep|Oct|Nov|Dec";
const DAY_PATTERN: &str = "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday|Thurs|Thur|Tues|Mon|Tue|Wed|Thu|Fri|Sat|Sun";
const SENTENCE_STARTERS: &str = "the he she it i we they this that there but and in on at a an if when what why how who my our you then so now after before however";

static COLUMNS: LazyRe = re!(r"\t+| {2,}");
static ASCII_WORDS: LazyRe = re!(r"[A-Za-z]+");
static PREFIX_WORD: LazyRe = re!(r"\A\s*([A-Za-z]+)");
static STARTER: LazyRe = re!(r"\A[A-Za-z']+");
static CONTEXT_BOUNDARY: LazyRe = re!(r#"[.!?;…]\s|[()"]"#);
static HAS_DIGIT: LazyRe = re!(r"\d");

fn has(set: &str, item: &str) -> bool {
    set.split_ascii_whitespace().any(|w| w == item)
}
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(is_space).filter(|s| !s.is_empty())
}
fn upper(text: &str) -> bool {
    text.chars().any(char::is_uppercase) && !text.chars().any(char::is_lowercase)
}
fn lower(text: &str) -> bool {
    text.chars().any(char::is_lowercase) && !text.chars().any(char::is_uppercase)
}
fn len(text: &str) -> usize {
    text.chars().count()
}
fn spelled(s: &str) -> String {
    format!("{SPELL}{s}{END}")
}
fn spaced(s: impl std::fmt::Display) -> String {
    format!(" {s} ")
}
fn regex_error(s: impl Into<String>) -> crate::Error {
    crate::Error::Regex(s.into())
}
fn n(text: &str) -> u16 {
    u16::try_from(small_int(text)).unwrap_or(u16::MAX)
}
fn cardinal(text: &str) -> R<String> {
    numbers::cardinal(text).ok_or_else(|| regex_error("Dizione: invalid cardinal"))
}
fn small(n: u16) -> String {
    numbers::cardinal(&n.to_string()).expect("valid decimal")
}
fn ordinal(n: u16) -> String {
    crate::num::en::ordinalize(&small(n))
}
fn number(text: &str) -> R<String> {
    numbers::number_words(text).ok_or_else(|| regex_error("Dizione: invalid number"))
}
fn yes(text: &str) -> bool {
    !text.is_empty()
}
fn caps_start(s: &str) -> bool {
    s.starts_with(char::is_uppercase)
}
fn digit_words(text: &str, zero: &str) -> R<String> {
    const FIGURES: &[&str] = &[
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    text.chars()
        .filter(|&c| is_digit(c))
        .map(|c| {
            if c == '0' {
                return Ok(zero);
            }
            decimal_value(c)
                .map(|n| FIGURES[n as usize])
                .ok_or_else(|| regex_error("Dizione: non-decimal digit"))
        })
        .collect::<R<Vec<_>>>()
        .map(|xs| xs.join(" "))
}
fn before(text: &str, offset: usize, count: usize) -> R<Vec<String>> {
    let context = &text[back_chars(text, offset, 80)..offset];
    let start = CONTEXT_BOUNDARY
        .find_iter(context)?
        .last()
        .map_or(0, Match::end);
    let matches = ASCII_WORDS.find_iter(&context[start..])?;
    Ok(matches[matches.len().saturating_sub(count)..]
        .iter()
        .map(|m| m.all().to_ascii_lowercase())
        .collect())
}
fn following(text: &str) -> R<String> {
    Ok(PREFIX_WORD
        .search(text)?
        .map_or_else(String::new, |m| m.g(1).to_ascii_lowercase()))
}
fn closes_sentence(text: &str) -> R<bool> {
    let after = lstrip(text);
    Ok(after.is_empty()
        || (caps_start(after)
            && STARTER
                .search(after)?
                .is_some_and(|m| has(SENTENCE_STARTERS, &m.all().to_ascii_lowercase()))))
}
fn version_part(text: &str) -> R<String> {
    if len(text) > 2 {
        digit_words(text, "zero")
    } else {
        number(text)
    }
}
fn minor(text: &str) -> R<String> {
    if text.starts_with('0') {
        digit_words(text, "oh")
    } else {
        cardinal(text)
    }
}
fn short_number(s: &str) -> bool {
    !s.starts_with('0') && (len(s) <= 2 || s.chars().skip(1).all(|c| c == '0'))
}
fn plural_of(s: &str) -> String {
    if let Some(s) = s.strip_suffix('y') {
        format!("{s}ies")
    } else {
        format!("{s}s")
    }
}
fn fields(table: &str) -> R<Vec<Vec<&str>>> {
    table
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let mut out = vec![];
            let mut start = 0;
            for m in COLUMNS.find_iter(line)? {
                out.push(line[start..m.start()].trim());
                start = m.end();
            }
            out.push(line[start..].trim());
            Ok(out)
        })
        .collect()
}

struct UnitNames {
    one: String,
    many: String,
}
struct Abbrev {
    when: String,
    words: String,
}

/// Normalized text at each observable stage and the phonemic reader's typed input.
#[derive(Debug, Clone)]
#[cfg_attr(feature = "lexicon-json", derive(serde::Serialize))]
pub struct Prepared {
    pub normalized: String,
    pub rewritten: String,
    pub tokens: Vec<Token>,
}

/// Explicit nrmlz -> Dizione compatibility frontend (no changes to default English).
pub struct Compatibility {
    tokenizer: Tokenizer,
    abbreviations: HashMap<String, Abbrev>,
    units: HashMap<String, UnitNames>,
    exact_units: HashMap<String, UnitNames>,
    endings: HashMap<String, String>,
    unit: Re,
    unit_after: Re,
    unit_or_quantity: Re,
    dotted: Re,
}

impl Compatibility {
    /// Tables as stored in the release's `frontend.json` under `english.tables`.
    pub fn new(tables: &HashMap<String, String>) -> R<Self> {
        let table = |name: &str| {
            tables
                .get(name)
                .map(String::as_str)
                .ok_or_else(|| regex_error(format!("missing Dizione table {name}")))
        };
        let tokenizer = Tokenizer::new(table("chat.txt")?).map_err(regex_error)?;
        let mut abbreviations = HashMap::new();
        for row in fields(table("abbreviations.txt")?)? {
            let [word, when, spoken] = row.as_slice() else {
                return Err(regex_error("invalid Dizione abbreviation row"));
            };
            abbreviations.insert(
                (*word).to_owned(),
                Abbrev {
                    when: (*when).to_owned(),
                    words: (*spoken).to_owned(),
                },
            );
        }
        let mut titles = abbreviations
            .keys()
            .map(String::as_str)
            .chain(["st", "dr"])
            .filter(|w| w.len() == 2)
            .flat_map(|w| {
                [
                    w.to_ascii_uppercase(),
                    format!(
                        "{}{}",
                        w[..1].to_ascii_uppercase(),
                        w[1..].to_ascii_lowercase()
                    ),
                ]
            })
            .collect::<Vec<_>>();
        titles.sort_unstable();
        titles.dedup();
        let titles = titles.join("|");
        let part = format!(r"(?:[A-Za-z]|(?!(?:{titles})\.)[A-Z][A-Za-z])\.");
        let last = r"(?:(?:(?<=[a-z]\.)[a-z]|(?<=[A-Z]\.)[A-Z])(?![A-Za-z\d]))";
        let dotted = Re::new(&format!(
            r"\b(?:(?:{part}){{2,}}{last}?|(?:[A-Z]|(?!(?:{titles})\.)[B-DF-HJ-NP-TV-Z][b-df-hj-np-tv-z])\.[A-Z](?![A-Za-z\d])|(?:[Ee]\.[Gg]|[Ii]\.[Ee])(?![A-Za-z\d]))"
        ));
        let mut units = HashMap::new();
        let mut exact_units = HashMap::new();
        for row in fields(table("units.txt")?)? {
            let [unit, one, many, rest @ ..] = row.as_slice() else {
                return Err(regex_error("invalid Dizione unit row"));
            };
            let names = UnitNames {
                one: (*one).to_owned(),
                many: (*many).to_owned(),
            };
            if rest.first() == Some(&"exact") {
                exact_units.insert((*unit).to_owned(), names);
            } else {
                units.insert(unit.to_lowercase(), names);
            }
        }
        let mut names: Vec<_> = units
            .keys()
            .chain(exact_units.keys())
            .map(|s| super::escape(s))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        names.sort_by(|a, b| len(b).cmp(&len(a)).then(a.cmp(b)));
        let names = names.join("|");
        let unit = Re::with_flags(
            &format!(
                r"(?<![\w.])(\d(?:[\d,]*\d)?(?:\.\d+)?)(?:[-–](\d(?:[\d,]*\d)?(?:\.\d+)?))?\s?({names})(?![A-Za-z])(\.(?=\s+(?-i:[a-z])))?"
            ),
            "i",
        );
        let unit_after = Re::with_flags(&format!(r"\A\s?(?:{names})(?![A-Za-z])"), "i");
        let unit_or_quantity = Re::with_flags(
            &format!(r"\A\s?(?:%|percent|million|billion|{names})(?![A-Za-z])"),
            "i",
        );
        let endings = fields(table("endings.txt")?)?
            .into_iter()
            .map(|row| {
                (
                    row[0].to_owned(),
                    row.get(1).copied().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        Ok(Self {
            tokenizer,
            abbreviations,
            units,
            exact_units,
            endings,
            unit,
            unit_after,
            unit_or_quantity,
            dotted,
        })
    }

    /// Normalize ASCII/Unicode English with the existing nrmlz profile, then run the pinned Dizione
    /// compatibility rewrites and tokenization. A rejected explicit phone example stays ordinary text.
    pub fn prepare(
        &self,
        text: &str,
        is_word: impl Fn(&str) -> bool,
        decode_inline: impl Fn(&str) -> Option<Phones>,
    ) -> R<Prepared> {
        let normalized = crate::normalize(crate::Lang::En, text);
        if normalized.trim().is_empty() {
            return Err(regex_error("text must not be empty"));
        }
        if normalized.encode_utf16().count() > 2000 {
            return Err(regex_error("ENGLISH_TEXT_BOUND: maximum 2000 characters"));
        }
        let mut state = State {
            rules: self,
            inline: vec![],
            is_word: &is_word,
            decode_inline: &decode_inline,
            day_first: false,
            dated: false,
        };
        let (rewritten, slash_offsets) = signs::separate_word_slashes(state.rewrite(&normalized)?)?;
        let tokens = self.tokenizer.tokenize_with_slashes(
            &rewritten,
            &state.inline,
            &slash_offsets,
            &is_word,
        )?;
        Ok(Prepared {
            normalized,
            rewritten,
            tokens,
        })
    }
}

struct State<'a> {
    rules: &'a Compatibility,
    inline: Vec<(String, Phones)>,
    is_word: &'a dyn Fn(&str) -> bool,
    decode_inline: &'a dyn Fn(&str) -> Option<Phones>,
    day_first: bool,
    dated: bool,
}

static EN_DASH_RANGE: LazyRe = re!(r"(?<=\d)–(?=\d)"; needs &["–"]);
static DAY_RANGE: LazyRe = LazyRe::new(|| {
    Re::new(&format!(
        r"\b({DAY_PATTERN}|{MONTH_PATTERN})\b(\.?)\s?[-–]\s?({DAY_PATTERN}|{MONTH_PATTERN})\b(\.?)"
    ))
    .needs(&["-", "–"])
});
static INLINE_PATTERN: LazyRe = re!(r"([A-Za-z']+)?\{([^{}]*)\}"; needs &["{"]);
static EMOJI: LazyRe = re!(
    r"[\U0001F000-\U0001FAFF\u2600-\u27BF\U0001F1E6-\U0001F1FF\u2190-\u21FF\u2B00-\u2BFF\uFE0F\u200D\u20E3]+"
);
static EMOTICON: LazyRe = re!(concat!(
    r"(?<![A-Za-z0-9])(?:[:;=]['^-]?[DPpOo3|/\\*\]\[}{><]+|[)(\]\[][-^']?[:;=]|<3+|</3|\^_?\^|-_-|[oO]_[oO]|>_<|T_T|\\o/|:'[()])(?![A-Za-z0-9])",
    r"|[:;]['^-]?[)(]+|(?<![A-Za-z0-9)])=['^-]?[)(]+|=['^-]?[)(]+(?![A-Za-z0-9(.$-])|(?<=[A-Za-z]{2})<3+(?![.,]?\d)"
));
static ELLIPSIS: LazyRe = re!(r"\.{3,}"; needs &["..."]);
static SUBTRACT_SPACED: LazyRe = re!(r"(?<=\d)\s-\s(?=\d[\d.,]*\s?=)"; needs &["="]);
static SUBTRACT_JOINED: LazyRe = re!(r"(?<![\d.,/-])(\d[\d.,]*)-(?=\d[\d.,]*=)"; needs &["="]);
static LONG_DASH: LazyRe = re!(r"-{2,}|\s-\s"; needs &["-"]);
static WITHOUT: LazyRe = re!(r"\bw/o\b", "i"; needs &["/"]);
static WITH: LazyRe = re!(r"\bw/(?=\s|$)", "i"; needs &["/"]);
static NOT_APPLICABLE: LazyRe = re!(r"\bn/a\b", "i"; needs &["/"]);
static ACCENTED: LazyRe = re!(
    r"\b(résumé|resumé|exposé|rosé|pâté|maté|saké|lamé)(s?)\b",
    "i"
);

fn plain_letter(c: char, out: &mut String) {
    match c {
        'ß' => out.push_str("ss"),
        'æ' => out.push_str("ae"),
        'Æ' => out.push_str("Ae"),
        'œ' => out.push_str("oe"),
        'Œ' => out.push_str("Oe"),
        'ø' => out.push('o'),
        'Ø' => out.push('O'),
        'đ' => out.push('d'),
        'ł' => out.push('l'),
        'Ł' => out.push('L'),
        c if !c.is_ascii() && c.is_alphabetic() => {
            let decomposition: String = std::iter::once(c)
                .nfkd()
                .filter(|&c| canonical_combining_class(c) == 0)
                .collect();
            if !decomposition.is_empty() && decomposition.bytes().all(|c| c.is_ascii_alphabetic()) {
                out.push_str(&decomposition);
            } else {
                out.push(c);
            }
        }
        _ => out.push(c),
    }
}

impl State<'_> {
    fn rewrite(&mut self, text: &str) -> R<String> {
        let text = figures::vulgar(text)?;
        let text = figures::AREA.sub_fn(&text, |m| self.square(m))?;
        let text = text
            .replace('²', " squared ")
            .replace('³', " cubed ")
            .nfkc()
            .collect::<String>()
            .replace('⁄', "/")
            .replace('−', " minus ");
        let text = if text.is_ascii() {
            text
        } else {
            let text = ACCENTED.sub_fn(&text, |m| {
                let phones = match m.g(1).to_lowercase().as_str() {
                    "résumé" | "resumé" => "R EH1 Z AH0 M EY2",
                    "exposé" => "EH2 K S P OW0 Z EY1",
                    "rosé" => "R OW0 Z EY1",
                    "pâté" => "P AA0 T EY1",
                    "maté" => "M AA1 T EY2",
                    "saké" => "S AA1 K EY2",
                    "lamé" => "L AA0 M EY1",
                    _ => return Ok(m.all().to_owned()),
                };
                Ok(format!(
                    "{{{phones}{}}}",
                    if yes(m.g(2)) { " Z" } else { "" }
                ))
            })?;
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                plain_letter(c, &mut out);
            }
            out
        };
        let text = EN_DASH_RANGE.sub_lit(&text, "-")?;
        let text = DAY_RANGE.sub_fn(&text, |m| self.day_range(m))?;
        let text = text
            .replace(['‘', '’', '‚', '‛', '`', '´'], "'")
            .replace(['“', '”', '„', '‟', '«', '»'], "\"")
            .replace(['–', '―'], "—")
            .replace('[', "(")
            .replace(']', ")");
        let text = INLINE_PATTERN
            .sub_fn(&text, |m| self.inline_example(m))?
            .replace('{', "(")
            .replace('}', ")");
        let text = self.addresses(&text)?.replace('→', " to ");
        let text = EMOJI.sub_lit(&text, " ")?;
        let text = EMOTICON.sub_lit(&text, " ")?;
        let text = ELLIPSIS.sub_lit(&text, "…")?;
        let text = SUBTRACT_SPACED.sub_lit(&text, " minus ")?;
        let text = SUBTRACT_JOINED.sub(&text, r"\1 minus ")?;
        let text = LONG_DASH.sub_lit(&text, "—")?;
        let text = WITHOUT.sub_lit(&text, " without ")?;
        let text = WITH.sub_lit(&text, " with ")?;
        let text = NOT_APPLICABLE
            .sub_lit(&text, " not applicable ")?
            .replace("'n'", " 'n ");
        let text = if text.contains(['<', '>', '≥', '≤', '≠']) || text.contains("!=") {
            signs::mark_comparisons(&text)?
        } else {
            text
        };
        let text = if HAS_DIGIT.is_match(&text)? {
            self.figures(text)?
        } else {
            text
        };
        self.signs(text)
    }

    fn inline_example(&mut self, m: &Match<'_>) -> R<String> {
        let sample = words(m.g(2)).collect::<Vec<_>>();
        if sample.is_empty() || sample.iter().all(|s| s.len() == 1 && s.is_ascii()) {
            return Ok(m.all().to_owned());
        }
        let Some(phones) = (self.decode_inline)(&sample.join(" ")) else {
            return Ok(m.all().to_owned());
        };
        let marker = char::from_u32(INLINE_BASE + self.inline.len() as u32)
            .ok_or_else(|| regex_error("Dizione: too many inline pronunciations"))?;
        self.inline.push((m.g(1).to_owned(), phones));
        Ok(spaced(format!("{INLINE}{marker}{INLINE}")))
    }
}
