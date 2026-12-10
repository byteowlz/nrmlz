// SPDX-License-Identifier: Apache-2.0
//! Dizione comparison, symbol and abbreviation passes from tiny-voca `normalize.js`.
use super::*;

const CLAUSE_OPENERS: &str = "if elif while when whenever where whether that because since as and or but so then think thinks thought know knows say says said suppose assume means implies hence thus therefore although though unless until once else also clearly obviously indeed here now again first next finally similarly otherwise however moreover";
const NUMBERED: &str = "ref reference serial account order invoice tracking part model phone tel fax id room flight case ticket policy licence license booking customer vat tax reg registration";
const SIZES: &str = "XXXL|XXL|XXS|XL|XS|S|M|L";
const SIGN: &str = r"[<>+*/^≤≥≠≈×÷±]";
const SPACED_SIGN: &str = r" [<>+*≤≥≠≈×÷±] ";
const NO_PHRASE: &str =
    r"(?![\w'’-]|\s+(?!(?:and|or|then|if|when|where|while|for|is|are|was|but|so|in|to)\b)[A-Za-z])";
const SYMBOLS: &str = "&@+=%×÷±©§°≥≤≠≈∞√π";
static COMPARED: LazyRe = re!(r"([ \t]?)(>=|<=|!=|[<>≥≤≠])\1");
static VALUE_BEFORE: LazyRe = re!(r"(?:(?<![\w.,])\d[\d.,]*%?|(?<![\w'’.-])[A-Za-z]|[)\]])$");
static VALUE_AFTER: LazyRe =
    re!(r"\A(?:[-+]?[$£€¥₹]?\d[\d.,]*%?(?!\w)|\.\d|[A-Za-z](?![\w'’])|[(\[])");
static ANGLES: LazyRe = re!(&format!(
    concat!(
        r"(?<![\w){}{}])<[A-Za-z0-9/!?][^<>(){{}}+*;|\n]*>",
        r"|(?<=[\w{}{}])<[^<>(){{}}+*;|\n]{{1,80}}>(?![\w$])|</?[A-Za-z][\w-]+/?>"
    ),
    END, IS, END, IS
));
static CLAUSE_WORD: LazyRe = re!(r"[A-Za-z']+$");
static JOINED_COMPARISON: LazyRe = re!(&format!(
    r"(?<=[\w){END}{IS}])[<>](?=[\w({SPELL}]|\.\d| minus \d)"
));
static FIGURE_BEFORE: LazyRe = re!(r"(?<![\w.,])\d[\d.,]*%?$");
static FIGURE_AFTER: LazyRe = re!(r"\A(?:\d[\d.,]*%?(?!\w)|\.\d| minus \d)");
static LETTER_BEFORE: LazyRe = re!(&format!(r"(?:(?<![\w'’.])[A-Za-z]|[){END}])$"));
static LETTER_AFTER: LazyRe = re!(&format!(r"\A(?:[A-Za-z](?![\w'’])|[({SPELL}])"));
static LETTER_PLACES: std::sync::LazyLock<Vec<Re>> = std::sync::LazyLock::new(|| {
    [
        format!(r"(?<![\w'’.-])([Aakur])(?={IS}?\s?[<>!=]?=)"),
        format!(r"[<>!=]?=\s?([Aakur]){NO_PHRASE}"),
        format!(r"(?<![\w'’.-])([Aakur])(?={IS}?{SIGN}(?:[\w($]|\.\d))"),
        format!(r"(?<=[\w){IS}]{SIGN})(?<![Ww]/)([Aakur])(?![\w'’-])"),
        format!(r"(?<![\w'’.-])([Aakur])(?={IS}?{SPACED_SIGN}(?:[A-Za-z]|\d[\d.,]*)(?![\w'’]))"),
        format!(r"(?<![\w'’.])(?:[A-Za-z]|\d[\d.,]*){IS}?{SPACED_SIGN}([Aakur]){NO_PHRASE}"),
        String::from(r"(?<=\()([Aakur])(?=\)|, )"),
        String::from(r"(?<=, )([Aakur])(?=\))"),
        String::from(r"(?:(?<=\s)|^)([akur])(?=\)\s)"),
    ]
    .iter()
    .map(|s| Re::new(s))
    .collect()
});
static SIZE_RANGE: LazyRe = re!(&format!(r"(?<![\w-])({SIZES})-({SIZES})(?![\w-])"); needs &["-"]);
static NUMBER_HASH: LazyRe = re!(r"#(?=\d)"; needs &["#"]);
static CODE_HASH: LazyRe = re!(r"#(?=[A-Z]{1,4}-?\d)"; needs &["#"]);
static WORD_HASH: LazyRe = re!(r"#(?=[A-Za-z])"; needs &["#"]);
static ABOUT: LazyRe = re!(r"~(?=\s?\d)"; needs &["~"]);
static SIGNS_COMPARISON: LazyRe =
    re!(&format!(r"(?<=[\w\s{END}{IS}])(>=|<=|!=)(?=[\w\s{SPELL}])"); needs &[">=","<=","!="]);
static TI: LazyRe = re!(r"(?<=\d) Ti\b"; needs &[" Ti"]);
static GRADE_A: LazyRe = re!(r"(?<!\w)A(?= plus(?:[.!?,;:]|$))"; needs &["A plus"]);
static LABEL_A: LazyRe = re!(r"(?i)\b((?:seat|room|locker|gate|exit|code|section)(?:\s+is)?\s+(?:(?:zero|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|hundred|thousand)(?:[-\s]+))+)(?-i:A)\b"; needs &[" A"]);
static REF_NO: LazyRe = re!(r"\b([Rr])ef\.\s?[Nn]o\.(?=\s)"; needs &["ef."]);
static SPACED_DOTS: LazyRe =
    re!(r"(?<![\w.])(?:[A-Z]\.(?: [A-Z]\.)+|[Ee]\. g\.|[Ii]\. e\.)"; needs &[". "]);
static ABBREVIATION: LazyRe = re!(r"\b([A-Za-z]{1,6})\b(\.?)(?![A-Za-z'’])");
static WORD_SLASH: LazyRe = re!(r"(?<=[A-Za-z])/(?=[A-Za-z])"; needs &["/"]);

/// Retain the old rewrite's spaces while exposing their origin to the typed handoff.
pub(super) fn separate_word_slashes(text: String) -> R<(String, Vec<usize>)> {
    let offsets: Vec<_> = WORD_SLASH
        .find_iter(&text)?
        .iter()
        .map(Match::start)
        .collect();
    let mut rewritten = text.into_bytes();
    for &offset in &offsets {
        rewritten[offset] = b' ';
    }
    Ok((
        String::from_utf8(rewritten).expect("only ASCII slash bytes were replaced"),
        offsets,
    ))
}
static INEQUALITY: LazyRe =
    re!(&format!(r"(?<=\d){IS}?\s?[<>]\s?(?=\d)|(?<=\s)[<>](?=\s)"); needs &["<",">"]);
static SYMBOL_WORD: LazyRe = re!(&format!(r"[{SYMBOLS}]"));
static NEXT_NUMBER_OR_WORD: LazyRe = re!(r"\A\s*([A-Za-z]+|\d)");
static CAPITAL_BEFORE: LazyRe = re!(r"[A-Z][a-z]+\s+$");
static PREV_ABBREVIATION: LazyRe = re!(r"([A-Za-z]+)\.?\s+$");

fn comparison_word(sign: &str) -> &'static str {
    match sign {
        ">" => "greater than",
        "<" => "less than",
        ">=" | "≥" => "greater than or equal to",
        "<=" | "≤" => "less than or equal to",
        "!=" | "≠" => "not equal to",
        _ => unreachable!("comparison regex"),
    }
}
fn symbol(s: &str) -> &'static str {
    match s {
        "&" => "and",
        "@" => "at",
        "+" => "plus",
        "=" => "equals",
        "%" => "percent",
        "×" => "times",
        "÷" => "divided by",
        "±" => "plus or minus",
        "©" => "copyright",
        "§" => "section",
        "°" => "degrees",
        "≈" => "approximately",
        "∞" => "infinity",
        "√" => "square root of",
        "π" => "pi",
        _ => comparison_word(s),
    }
}
fn shadow(text: &str) -> R<String> {
    // Replace only the ASCII brackets in the shadow text with a one-byte non-word separator so
    // match byte offsets remain valid in the source. JavaScript used a private-use code unit.
    let mut s = text.to_owned();
    while s.contains('<') && s.contains('>') {
        let marked = ANGLES.sub_fn(&s, |m| {
            Ok(format!("\x01{}\x01", &m.all()[1..m.all().len() - 1]))
        })?;
        if marked == s {
            break;
        }
        s = marked;
    }
    Ok(s)
}
fn bracket_start(before: &str, end: usize) -> usize {
    let mut depth = 0i32;
    for (i, c) in before[..=end].char_indices().rev() {
        if matches!(c, ')' | ']') {
            depth += 1;
        }
        if matches!(c, '(' | '[') {
            depth -= 1;
        }
        if depth != 0 {
            continue;
        }
        return before[..i]
            .char_indices()
            .rev()
            .take_while(|&(_, c)| crate::pystr::is_alnum(c) || matches!(c, '_' | '.'))
            .last()
            .map_or(i, |(i, _)| i);
    }
    0
}
pub(super) fn mark_comparisons(text: &str) -> R<String> {
    let plain = shadow(text)?;
    COMPARED.sub_fn(text, |m| {
        let sign = m.g(2);
        let sign_at = m.start() + m.g(1).len();
        let before = &plain[..m.start()];
        let after = &plain[m.end()..];
        let value = VALUE_BEFORE.search(before)?;
        if !plain[sign_at..].starts_with(sign) || value.is_none() || !VALUE_AFTER.is_match(after)? {
            return Ok(m.all().to_owned());
        }
        let value = value.expect("checked value");
        let start = if matches!(value.all(), ")" | "]") {
            bracket_start(before, value.start())
        } else {
            value.start()
        };
        if CLAUSE_WORD
            .search(before[..start].trim_end_matches(is_space))?
            .is_some_and(|w| !has(CLAUSE_OPENERS, &w.all().to_ascii_lowercase()))
        {
            return Ok(m.all().to_owned());
        }
        Ok(format!("{IS}{}", m.all()))
    })
}
fn compared(m: &Match<'_>, spoken: &str) -> String {
    let marked = m.all().starts_with(IS) || m.before().trim_end_matches(' ').ends_with(IS);
    format!(" {}{spoken} ", if marked { "is " } else { "" })
}
fn joined_comparisons(text: &str) -> R<String> {
    let plain = shadow(text)?;
    JOINED_COMPARISON.sub_fn(text, |m| {
        let before = m.before().trim_end_matches(IS);
        let after = m.after();
        if !plain[m.start()..].starts_with(m.all())
            || !(FIGURE_BEFORE.is_match(before)?
                || FIGURE_AFTER.is_match(after)?
                || (LETTER_BEFORE.is_match(before)? && LETTER_AFTER.is_match(after)?))
        {
            return Ok(m.all().to_owned());
        }
        Ok(compared(m, comparison_word(m.all())))
    })
}
fn named_letters(text: String) -> R<String> {
    if !text.contains([
        '=', '<', '>', '+', '*', '/', '^', '(', ')', '≤', '≥', '≠', '≈', '×', '÷', '±',
    ]) {
        return Ok(text);
    }
    let plain = shadow(&text)?;
    let mut places = HashSet::new();
    for pattern in LETTER_PLACES.iter() {
        for m in pattern.find_iter(&plain)? {
            places.insert(m.end() - 1);
        }
    }
    if places.is_empty() {
        return Ok(text);
    }
    let mut out = String::new();
    for (i, c) in text.char_indices() {
        if places.contains(&i) {
            out.push(SPELL);
            out.extend(c.to_uppercase());
            out.push(END);
        } else {
            out.push(c);
        }
    }
    Ok(out)
}
fn dotted(m: &Match<'_>) -> R<String> {
    let letters = m.all().replace('.', "");
    let text = match letters.to_ascii_lowercase().as_str() {
        "eg" => "for example".into(),
        "ie" => "that is".into(),
        _ => spelled(&letters.to_ascii_uppercase()),
    };
    let end = m.all().ends_with('.') && closes_sentence(m.after())?;
    Ok(format!(" {text}{} ", if end { " ." } else { "" }))
}
impl State<'_> {
    fn abbreviation(&self, m: &Match<'_>) -> R<String> {
        let token = m.g(1);
        let stop = yes(m.g(2));
        let key = token.to_ascii_lowercase();
        let after = m.after();
        let next = NEXT_NUMBER_OR_WORD.search(after)?.map_or("", |m| m.g(1));
        let capital_next = caps_start(next);
        if matches!(key.as_str(), "st" | "dr") && caps_start(token) {
            if capital_next && (stop || key == "dr") {
                return Ok(if key == "st" {
                    " saint ".into()
                } else {
                    " doctor ".into()
                });
            }
            if stop && CAPITAL_BEFORE.is_match(m.before())? {
                return Ok(format!(
                    "{}{}",
                    if key == "st" { "street" } else { "drive" },
                    if strip(after).is_empty() { " ." } else { " " }
                ));
            }
            return Ok(m.all().to_owned());
        }
        let Some(row) = self.rules.abbreviations.get(&key) else {
            return Ok(m.all().to_owned());
        };
        let number_next = next.starts_with(is_digit);
        let apply = match row.when.as_str() {
            "title" => caps_start(token) && (capital_next || stop),
            "number" => {
                stop && (number_next
                    || (key == "no"
                        && PREV_ABBREVIATION
                            .search(m.before())?
                            .is_some_and(|m| has(NUMBERED, &m.g(1).to_ascii_lowercase()))))
            }
            _ => {
                stop && !(row.when == "small" && upper(token))
                    && (!matches!(
                        key.as_str(),
                        "mar" | "sun" | "sat" | "jan" | "dec" | "max" | "min" | "est" | "no"
                    ) || caps_start(token)
                        || number_next
                        || (matches!(key.as_str(), "max" | "min" | "est")
                            && next.starts_with(char::is_lowercase)))
            }
        };
        if !apply {
            return Ok(m.all().to_owned());
        }
        let spoken = if key == "est" && !number_next {
            "estimated"
        } else {
            &row.words
        };
        let closes = row.when != "title"
            && (strip(after).is_empty()
                || (capital_next && has(SENTENCE_STARTERS, &next.to_ascii_lowercase())));
        Ok(format!(" {spoken}{} ", if closes { " ." } else { "" }))
    }
    pub(super) fn signs(&self, text: String) -> R<String> {
        let text = GRADE_A.sub_lit(&text, &spelled("A"))?;
        let text = LABEL_A.sub_fn(&text, |m| Ok(format!("{}{}", m.g(1), spelled("A"))))?;
        let text = named_letters(text)?;
        let text = if text.contains(['<', '>']) {
            joined_comparisons(&text)?
        } else {
            text
        };
        let text = SIZE_RANGE.sub_fn(&text, |m| {
            Ok(spaced(format!(
                "{} to {}",
                spelled(m.g(1)),
                spelled(m.g(2))
            )))
        })?;
        let text = NUMBER_HASH.sub_lit(&text, " number ")?;
        let text = CODE_HASH.sub_lit(&text, " number ")?;
        let text = WORD_HASH.sub_lit(&text, " hashtag ")?;
        let text = ABOUT.sub_lit(&text, " about ")?;
        let text = SIGNS_COMPARISON.sub_fn(&text, |m| Ok(compared(m, comparison_word(m.g(1)))))?;
        let text = TI.sub_lit(&text, &format!(" {}", spelled("TI")))?;
        let text = REF_NO.sub(&text, r"\1eference number")?;
        let text = if text.contains('.') {
            let text = SPACED_DOTS.sub_fn(&text, |m| {
                Ok(if matches!(m.all(), "E. G." | "I. E.") {
                    spaced(spelled(&format!("{}{}", &m.all()[..1], &m.all()[3..4])))
                } else {
                    m.all().replace(' ', "")
                })
            })?;
            self.rules.dotted.sub_fn(&text, dotted)?
        } else {
            text
        };
        let text = ABBREVIATION.sub_fn(&text, |m| self.abbreviation(m))?;
        let text = if HAS_DIGIT.is_match(&text)? {
            self.remaining_figures(text)?
        } else {
            text
        };
        let text = INEQUALITY.sub_fn(&text, |m| {
            Ok(compared(
                m,
                if m.all().contains('<') {
                    "less than"
                } else {
                    "greater than"
                },
            ))
        })?;
        let text = SYMBOL_WORD.sub_fn(&text, |m| {
            let spoken = symbol(m.all());
            Ok(if matches!(m.all(), "≥" | "≤" | "≠") {
                compared(m, spoken)
            } else {
                spaced(spoken)
            })
        })?;
        Ok(text.replace(IS, ""))
    }
}
