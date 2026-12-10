//! Shallow clause cues for scoped domain abbreviations, not a document classifier.
use crate::pyre::{re, LazyRe};

// A full word plus dot can end a sentence. Do not cut through decimals or short dotted
// abbreviations (p.o., v., Art., etc.). Hard breaks always end context.
static BREAK: LazyRe = re!(r"[!?;\n]|[A-Za-zÀ-ÿ]{4,}\.[ \t]+(?=[A-ZÀ-Þ]|$)");

pub(crate) fn before(text: &str) -> &str {
    // Bound a context cue to a nearby clause, not an earlier page or record.
    let start = crate::pystr::back_chars(text, text.len(), 180);
    let nearby = &text[start..];
    BREAK
        .find_iter(nearby)
        .ok()
        .and_then(|hits| hits.last().map(|m| &nearby[m.end()..]))
        .unwrap_or(nearby)
}
