//! Citation and clinical shorthand. A domain cue, not the mere presence of a number, selects ambiguous forms.
use super::{terminal_dot_with_tail, Text};
use crate::pyre::{re, LazyRe, Match, R};

static CITATION: LazyRe = re!(concat!(
    r"(?<![\w/])(?:(ss?\.|para\.|Art\.)(?=[ \t]+[0-9])",
    r"|(U\.S\.C\.|CFR)(?=[ \t]+(?:§|[0-9]))",
    r"|(et[ \t]+seq\.)(?!\w))"
); needs &["s.", "para.", "Art.", "U.S.C.", "CFR", "seq."]);
static LEGAL_CUE: LazyRe = re!(
    r"(?i)\b(?:Act|Code|treaty|statute|sections?|articles?|paragraphs?|regulation|citation|cites?|case|court)\b|§"
);
static CASE: LazyRe = re!(r"\b([A-Z][a-z]+)[ \t]+v\.[ \t]+([A-Z][a-z]+)\b"; needs &[" v."]);
static CLINICAL: LazyRe = re!(concat!(
    r"(?<![\w./])(?:b\.i\.d\.|t\.i\.d\.|q\.i\.d\.|q\.d\.|p\.o\.|i\.v\.|s\.c\.|i\.m\.|",
    r"PRN|s/p|r/o|Hx|Dx|CRP)(?![\w/]|\.[\w])"
); needs &["b.i.d.", "t.i.d.", "q.i.d.", "q.d.", "p.o.", "i.v.", "s.c.", "i.m.", "PRN", "s/p", "r/o", "Hx", "Dx", "CRP"]);
static CLINICAL_CUE: LazyRe = re!(
    r"\b(?:chart|record|prescription|dose|dosage|route|transcription|report|header|fields?|medication|treatment|medical|clinical)\b",
    "i"
);
// The reader treats RN as chat shorthand and dotted APR as April. Require
// local syntax for competing readings; don't put either in a global word list.
static CREDENTIAL: LazyRe = re!(r"(?<![\w./-])RN(?=$|[ \t\n,;:!?)]|\.(?!\w))"; needs &["RN"]);
static ROLE_BEFORE: LazyRe = re!(concat!(
    r"\b(?:(?i:an|the|our|your)[ \t]+|",
    r"[A-Z][a-z]+[ \t]+[A-Z][a-z]+,[ \t]+)$"
));
static APR: LazyRe = re!(r"(?<![\w./-])APR\.(?!\w)"; needs &["APR."]);
static RATE_BEFORE: LazyRe = re!(
    r"(?i)(?:[0-9][ \t]*%[ \t]*|\b(?:percent|fixed|variable|introductory|promotional|penalty|loan|mortgage|card|purchase|the|your|an)[ \t]+)$"
);
static DOSAGE_BEFORE: LazyRe = re!(r"[0-9][ \t]*(?:mg|mcg|mL|ml|g|IU)[ \t]+$");

fn citation(m: &Match<'_>, tail: &str) -> Option<String> {
    let before = crate::domain_context::before(m.before());
    let after = tail.split(['!', '?', ';', '\n']).next().unwrap_or("");
    let legal = || {
        LEGAL_CUE.is_match(before).unwrap_or(false) || LEGAL_CUE.is_match(after).unwrap_or(false)
    };
    if m.get(1).is_some() && !legal() {
        return None;
    }
    let words = match m.all() {
        "s." => "section",
        "ss." => "sections",
        "para." => "paragraph",
        "Art." => "Article",
        "U.S.C." => "U S C",
        "CFR" => "C F R",
        _ => {
            let before = m.before().trim_end();
            // Require a numbered reference in the same clause, not "stories et seq.".
            if !legal() || !before.ends_with(|c: char| c.is_ascii_digit()) {
                return None;
            }
            "and following"
        }
    };
    Some(format!("{words}{}", terminal_dot_with_tail(m, tail)))
}

fn clinical(m: &Match<'_>, tail: &str) -> Option<String> {
    let before = m.before();
    let nearby = crate::domain_context::before(before);
    let scoped = CLINICAL_CUE.is_match(nearby).unwrap_or(false);
    let dosage = DOSAGE_BEFORE.is_match(before).unwrap_or(false);
    let words = match m.all() {
        "CRP" if scoped => "C R P",
        "b.i.d." if scoped || dosage => "twice daily",
        "t.i.d." if scoped || dosage => "three times daily",
        "q.i.d." if scoped || dosage => "four times daily",
        "q.d." if scoped || dosage => "daily",
        "PRN" if scoped || dosage => "as needed",
        "p.o." if scoped || dosage => "by mouth",
        "i.v." if scoped || dosage => "intravenously",
        "s.c." if scoped || dosage => "subcutaneously",
        "i.m." if scoped || dosage => "intramuscularly",
        "s/p" if scoped => "status post",
        "r/o" if scoped => "rule out",
        "Hx" if scoped => "history",
        "Dx" if scoped => "diagnosis",
        _ => return None,
    };
    Some(format!("{words}{}", terminal_dot_with_tail(m, tail)))
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.recognize_with_tail(&CITATION, true, citation)?;
    t.apply(&CASE, |m| format!("{} versus {}", m.g(1), m.g(2)))?;
    t.recognize_with_tail(&CLINICAL, true, clinical)?;
    t.recognize(&CREDENTIAL, |m| {
        ROLE_BEFORE.is_match(m.before()).ok()?.then(|| "R N".into())
    })?;
    t.recognize_with_tail(&APR, true, |m, tail| {
        // Leave "the APR. 9 deadline" available to the date recognizer.
        let next = tail.trim_start().chars().next();
        let terminal = next.is_none_or(|c| c.is_uppercase() || matches!(c, '"' | ')' | ']'));
        (terminal && RATE_BEFORE.is_match(m.before()).ok()?)
            .then(|| "annual percentage rate.".into())
    })
}
