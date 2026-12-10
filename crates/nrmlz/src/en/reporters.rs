//! Volume/reporter/page citations, distinct from statutory title/section citations.
use super::{citations::integer_component, Text};
use crate::pyre::{re, LazyRe, Match, R};

// Capture series and page candidates before validating them: an unknown numbered series or
// pinpoint extension must not fall through to generic decimal, year or range normalization.
static REPORTER: LazyRe = re!(concat!(
    r"(?<![\w./:-])([0-9]+)[ \t]+(U\.S\.|F\.(?:[ \t]+Supp\.)?(?:[ \t]*[0-9]+[A-Za-z]+)?)[ \t]+",
    r"([0-9][\w./:–—-]*(?:[ \t]*[,–—-][ \t]*[0-9][\w./:–—-]*)*)(?![\w/:-])"
); needs &["F.", "U.S."]);
static CUE: LazyRe =
    re!(r"(?i)\b(?:cit(?:e|es|ed|ation)|reporter|opinion|court|case)\b|\bv\.[ \t]");

fn reporter(s: &str) -> Option<&'static str> {
    Some(match s.split_whitespace().collect::<String>().as_str() {
        "U.S." => "United States Reports",
        "F." => "Federal Reporter",
        "F.2d" => "Federal Reporter second series",
        "F.3d" => "Federal Reporter third series",
        "F.4th" => "Federal Reporter fourth series",
        "F.Supp." => "Federal Supplement",
        "F.Supp.2d" => "Federal Supplement second series",
        "F.Supp.3d" => "Federal Supplement third series",
        _ => return None,
    })
}

fn render(m: &Match<'_>) -> Option<String> {
    let volume = integer_component(m.g(1))?;
    let series = reporter(m.g(2))?;
    let (pages, period) = m.g(3).strip_suffix('.').map_or((m.g(3), ""), |s| (s, "."));
    let mut pages = pages.split(',');
    let page = integer_component(pages.next()?.trim())?;
    let mut result = format!("volume {volume} {series} page {page}");
    for pin in pages {
        let mut endpoints = pin.split(['-', '–', '—']);
        let start = integer_component(endpoints.next()?.trim())?;
        let spoken = match endpoints.next() {
            None => format!(", pinpoint page {start}"),
            Some(end) if endpoints.next().is_none() => {
                format!(
                    ", pinpoint pages {start} to {}",
                    integer_component(end.trim())?
                )
            }
            _ => return None,
        };
        result.push_str(&spoken);
    }
    result.push_str(period);
    Some(result)
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.recognize(&REPORTER, |m| {
        // A country abbreviation or an F grade alone is not evidence of a published decision.
        if !CUE
            .is_match(crate::domain_context::before(m.before()))
            .ok()?
        {
            return None;
        }
        Some(render(m).unwrap_or_else(|| m.all().into()))
    })
}
