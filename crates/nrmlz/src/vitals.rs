//! Lexical recognition of pressure-pair candidates, not a medical validity check.
use crate::pyre::Re;

// Include extra fields and non-integer components in the candidate so they cannot partially match.
const FIELD: &str = r"[+−-]?[0-9](?:[0-9.,]*[0-9])?";
// Take a whole unit token if it starts with a known pressure unit followed by a boundary.
const UNIT: &str = r"(?:mmHg|kPa|psi|torr|bar)(?!\w)(?:/[\w/]+)?";

pub(crate) fn cued(labels: &str, bridge: &str) -> Re {
    let value = candidate();
    Re::with_flags(
        &format!(r"(?<![\w./])({labels})([ \t]*(?:(?:{bridge})[ \t]+){{0,4}}[:=]?[ \t]*)({value})(?:[ \t]*({UNIT}))?(?![\w/+-]|[.,][0-9])"),
        "i",
    ).needs(&["/"])
}

/// The legacy English uncued shape requires the explicit pressure unit. Math contexts are rejected by the caller.
pub(crate) fn with_mmhg() -> Re {
    let value = candidate();
    Re::with_flags(&format!(r"(?<![\w./+-])({value})[ \t]*mmHg(?![\w/])"), "i").needs(&["/"])
}

fn candidate() -> String {
    format!(r"{FIELD}(?:[ \t]*/+[ \t]*{FIELD})+(?:[ \t]*/+)?")
}

#[derive(Clone, Copy)]
pub(crate) struct Pair<'a>(pub &'a str, pub &'a str);

impl<'a> Pair<'a> {
    pub(crate) fn parse(text: &'a str) -> Option<Self> {
        let (a, b) = text.split_once('/')?;
        let (a, b) = (a.trim(), b.trim());
        let field = |s: &str| (1..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
        (field(a) && field(b)).then_some(Self(a, b))
    }

    pub(crate) fn render(
        self,
        connector: &str,
        words: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        Some(format!("{} {connector} {}", words(self.0)?, words(self.1)?))
    }
}

pub(crate) fn unit(mark: &str) -> Option<&'static str> {
    if mark.eq_ignore_ascii_case("mmHg") {
        Some("mmHg")
    } else if mark.eq_ignore_ascii_case("kPa") {
        Some("kPa")
    } else {
        None
    }
}
