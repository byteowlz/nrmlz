// SPDX-License-Identifier: Apache-2.0
//! Dizione contextual identifiers and numeric readings, from tiny-voca `normalize.js`.
use super::*;

const PHONE_WORDS: &str =
    "call dial ring phone telephone tel mobile cell fax hotline text sms whatsapp";
const PHONE_LINKS: &str = "to on at or us me him her them back";
const PIN_WORDS: &str = "code pin extension ext passcode password zip postcode cvv cvc otp";
const STRONG_WORDS: &str = "number id reference ref serial account tracking booking confirmation";
const WEAK_WORDS: &str = "order ticket invoice case claim policy receipt transaction parcel shipment container payment reservation membership customer batch lot item job issue bug request";
const LINK_WORDS: &str = "is was are were ends ending in with starts starting begins beginning";
const NOT_COUNTED: &str = "is was has does goes ships arrives departs leaves shows needs blocks remains includes contains says reads starts ends closes opens runs takes comes this his its us as yes plus minus less";
const CAPITAL_WORDS: &str = "IN ON AT TO OF BY OR IS AS IF NO SO WE HE MY ME DO GO UP AN AM PM BE IT US THE AND FOR BUT NOT ALL";
const YEAR_CONTEXT: &str = "in since by from until till before after during around circa of year early late mid summer winter spring fall autumn class";
const VERSIONED: &str = concat!("version|ver|release|firmware|patch|kernel|build|python|node|nodejs|ios|ipados|macos|watchos|tvos|android|",
    "chrome|firefox|safari|java|php|ruby|rust|swift|kotlin|golang|django|rails|react|angular|vue|docker|",
    "kubernetes|ubuntu|debian|fedora|windows|linux|postgres|postgresql|mysql|redis|numpy|pytorch|tensorflow|cuda|",
    "xcode|gcc|clang|unity|minecraft|typescript|bluetooth|usb|hdmi|opengl|vulkan|directx|upgrade[ds]?|update[ds]?|downgrade[ds]?");
const CORE: &str = r"[A-Z0-9]*\d[A-Z0-9]*(?: [A-Z0-9]*\d[A-Z0-9]*)+";
static GROUPED: LazyRe = re!(&format!(r"(?<![\w.,:/#+-])(?:(\+)?([A-Z]{{2}}) ({CORE})(?: ([A-Z]{{2}})(?![\w]))?|(\+)?({CORE}))(?![\w]|[.,:/-]\d|\s?[%°])"); needs &[" "]);
static CODE: LazyRe =
    re!(r"(?<![\w.,/-])(#)?([A-Za-z0-9]+(?:-[A-Za-z0-9]+)+)(?![\w-]|[.,]\d)"; needs &["-"]);
static SLASHED: LazyRe = re!(r"(?<![\w.,/-])(\d+(?:/\d+){2,})(?![\w/]|[.,]\d)"; needs &["/"]);
static GLUED: LazyRe =
    re!(r"(?<![\w'.])(?=[A-Za-z0-9]*[A-Za-z])(?=[A-Za-z0-9]*\d)[A-Za-z0-9]+(?![\w']|\.\d)");
static ALNUM: LazyRe = re!(r"[A-Za-z]+|\d+");
static LETTER_SUFFIX: LazyRe = re!(r"\A\d+[A-Za-z]+\Z");
static ORDINAL_LIKE: LazyRe = re!(r"\A\d+(?:s|st|nd|rd|th)\Z");
static PHONE: LazyRe =
    re!(r"(?<![\d-])(?:\+?(1)[-.\s])?\(?(\d{3})\)?[-.\s](\d{3})[-.\s](\d{4})(?![\d-])");
static LOCAL_PHONE: LazyRe = re!(r"(?<![\w.,-])(\d{3})-(\d{4})(?![\w-])"; needs &["-"]);
static LONG_VERSION: LazyRe =
    re!(r"(?<![\w.])([vV])?(\d+(?:\.\d+){2,})(?:-(\d+)(?![\w-]|\.\d))?(?![\w])"; needs &["."]);
static V_VERSION: LazyRe = re!(r"(?<![\w.])([vV])(\d+)\.(\d{2,3})(?!\d|\.\d|\w)"; needs &["."]);
static NAMED_VERSION: LazyRe = re!(&format!(r"\b({VERSIONED})(\.?\s(?:(?:from|to)\s)?)(\d+)\.(\d{{2,3}})(?:(\s(?:to|or|and)\s)(\d+)\.(\d{{2,3}}))?(?!\d|\.\d|\s?%|\s(?:percent|million|billion)\b)"), "i"; needs &["."]);
static DEFAULT_NUMBER: LazyRe =
    re!(r"(?<![\w.])\d{1,3}(?:,\d{3})+(?:\.\d+)?|\d+(?:\.\d+)?|(?<![\w.])\.\d+");
static COUNTED_SUFFIX: LazyRe = re!(r"(?:[^s]s|people|men|women|children|feet|miles)$");
static MODEL: LazyRe = re!(r"(?<![A-Za-z])([A-Z]{2,5}) $");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Id {
    Phone,
    Pin,
    Strong,
    Weak,
    Enter,
}
fn identifier(text: &str, at: usize) -> R<Option<Id>> {
    let words = before(text, at, 4)?;
    let Some(last) = words.last() else {
        return Ok(None);
    };
    if has(PHONE_WORDS, last)
        || (has(PHONE_LINKS, last)
            && words[..words.len() - 1]
                .iter()
                .rev()
                .take(2)
                .any(|s| has(PHONE_WORDS, s)))
    {
        return Ok(Some(Id::Phone));
    }
    let mut index = words.len() - 1;
    while index > 0 && has(LINK_WORDS, &words[index]) {
        index -= 1;
    }
    for (kind, set) in [
        (Id::Phone, PHONE_WORDS),
        (Id::Pin, PIN_WORDS),
        (Id::Strong, STRONG_WORDS),
        (Id::Weak, WEAK_WORDS),
    ] {
        if has(set, &words[index]) {
            return Ok(Some(kind));
        }
    }
    Ok((last == "enter").then_some(Id::Enter))
}
fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_digit)
}
fn alnum(s: &str, zero: &str) -> R<String> {
    ALNUM
        .find_iter(s)?
        .iter()
        .map(|m| {
            if is_digits(m.all()) {
                digit_words(m.all(), zero)
            } else {
                Ok(spelled(m.all()))
            }
        })
        .collect::<R<Vec<_>>>()
        .map(|v| v.join(" "))
}
fn digit_groups(groups: &[&str], zero: &str) -> R<String> {
    let cardinal_groups = groups.iter().all(|g| short_number(g) && len(g) <= 2);
    groups
        .iter()
        .map(|g| {
            if cardinal_groups {
                cardinal(g)
            } else {
                digit_words(g, zero)
            }
        })
        .collect::<R<Vec<_>>>()
        .map(|v| v.join(" , "))
}
fn phone(m: &Match<'_>, count: usize) -> R<String> {
    (1..=count)
        .filter_map(|i| m.get(i))
        .map(|s| {
            if s == "800" {
                Ok("eight hundred".to_owned())
            } else {
                digit_words(s, "oh")
            }
        })
        .collect::<R<Vec<_>>>()
        .map(|v| spaced(v.join(", ")))
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Group {
    Digits,
    Mixed,
    Upper,
    Lower,
}
fn group(s: &str) -> Group {
    if is_digits(s) {
        Group::Digits
    } else if s.chars().any(is_digit) {
        Group::Mixed
    } else if upper(s) {
        Group::Upper
    } else {
        Group::Lower
    }
}

impl State<'_> {
    fn reads_as_word(&self, letters: &str) -> bool {
        let s = letters.to_ascii_lowercase();
        s.len() >= 3
            && (self.is_word)(&s)
            && (s.len() > 3
                || ["s", "es", "ed", "ing"]
                    .iter()
                    .any(|e| (self.is_word)(&format!("{s}{e}"))))
    }
    fn counted(&self, after: &str) -> R<bool> {
        let word = following(after)?;
        if has("people men women children feet miles", &word) {
            return Ok(true);
        }
        Ok(word.len() > 3
            && !word.ends_with("ss")
            && !has(NOT_COUNTED, &word)
            && word
                .strip_suffix('s')
                .is_some_and(|stem| (self.is_word)(stem)))
    }
    fn code_words(&self, groups: &[&str], m: &Match<'_>) -> R<Option<String>> {
        use Group::*;
        if !groups.iter().any(|s| s.chars().any(is_digit)) {
            return Ok(None);
        }
        let kinds: Vec<_> = groups.iter().map(|s| group(s)).collect();
        if kinds.iter().all(|&g| g == Digits) {
            if groups.len() == 2 {
                let years = groups
                    .iter()
                    .all(|s| len(s) == 4 && (1000..=2100).contains(&n(s)));
                let explicit =
                    m.get(1).is_some() || groups.iter().any(|s| len(s) > 1 && s.starts_with('0'));
                let long = groups.iter().all(|s| len(s) >= 4) && !years;
                if !(explicit
                    || long
                    || matches!(identifier(m.text, m.start())?, Some(Id::Strong | Id::Pin)))
                {
                    return Ok(None);
                }
            }
            return digit_groups(groups, "zero").map(Some);
        }
        if matches!(kinds.as_slice(), [Lower | Upper, Digits]) {
            let (letters, number) = (groups[0], groups[1]);
            if (kinds[0] == Lower && len(letters) > 1) || self.reads_as_word(letters) {
                return Ok(None);
            }
            let letters = spelled(letters);
            return Ok(Some(if short_number(number) {
                format!("{letters} {}", cardinal(number)?)
            } else {
                format!("{letters} , {}", digit_words(number, "zero")?)
            }));
        }
        if kinds.len() == 2
            && kinds[0] == Digits
            && (kinds[1] == Lower || len(groups[1]) == 1 || LETTER_SUFFIX.is_match(groups[1])?)
        {
            return Ok(None);
        }
        for (&g, &kind) in groups.iter().zip(&kinds) {
            if (kind == Lower && len(g) > 2) || (kind == Mixed && ORDINAL_LIKE.is_match(g)?) {
                return Ok(None);
            }
        }
        if !groups.iter().any(|g| caps_any(g)) && kinds.iter().any(|k| matches!(k, Lower | Mixed)) {
            return Ok(None);
        }
        groups
            .iter()
            .zip(kinds)
            .map(|(g, k)| match k {
                Digits => digit_words(g, "zero"),
                Mixed => alnum(g, "zero"),
                _ if len(g) > 5 || (len(g) > 3 && (self.is_word)(&g.to_ascii_lowercase())) => {
                    Ok((*g).to_owned())
                }
                _ => Ok(spelled(g)),
            })
            .collect::<R<Vec<_>>>()
            .map(|v| Some(v.join(" , ")))
    }
    fn grouped(&self, m: &Match<'_>) -> R<String> {
        let plus = m.get(1).or_else(|| m.get(5)).is_some();
        let mut lead = m.g(2);
        let mut trail = m.g(4);
        let core: Vec<_> = m.get(3).unwrap_or_else(|| m.g(6)).split(' ').collect();
        let (mut head, mut tail) = (String::new(), String::new());
        if has(CAPITAL_WORDS, lead) {
            head = format!("{lead} ");
            if yes(trail) {
                tail = format!(" {trail}");
            }
            lead = "";
            trail = "";
        }
        let kind = identifier(m.text, m.start())?;
        let pure = core.iter().all(|s| is_digits(s));
        if pure && !plus && !yes(lead) {
            let amount = self.counted(m.after())? || self.rules.unit_after.is_match(m.after())?;
            if kind.is_none()
                && !core[0].starts_with('0')
                && len(core[0]) <= 3
                && core[1..].iter().all(|s| len(s) == 3)
                && (core.last() == Some(&"000") || (amount && core.len() > 2))
            {
                return Ok(format!("{head}{}{tail}", core.join(",")));
            }
            if !(kind.is_some()
                || (len(core[0]) > 1 && core[0].starts_with('0'))
                || (core.len() > 2 && core.iter().any(|s| len(s) > 2)))
            {
                return Ok(m.all().to_owned());
            }
        } else if !pure && !yes(lead) && !plus && kind.is_none() {
            return Ok(m.all().to_owned());
        }
        let zero = if plus
            || kind == Some(Id::Phone)
            || (pure
                && core[0].starts_with('0')
                && core.iter().map(|s| len(s)).sum::<usize>() >= 10)
        {
            "oh"
        } else {
            "zero"
        };
        let mut spoken = if pure {
            digit_groups(&core, zero)?
        } else {
            core.iter()
                .map(|g| {
                    if is_digits(g) {
                        digit_words(g, zero)
                    } else {
                        alnum(g, zero)
                    }
                })
                .collect::<R<Vec<_>>>()?
                .join(" , ")
        };
        if yes(lead) {
            spoken = format!("{} , {spoken}", spelled(lead));
        }
        if yes(trail) {
            spoken = format!("{spoken} , {}", spelled(trail));
        }
        Ok(format!(
            "{head}{}{spoken} {tail}",
            if plus { " plus " } else { " " }
        ))
    }
    pub(super) fn code_passes(&self, text: String) -> R<String> {
        let text = PHONE.sub_fn(&text, |m| phone(m, 4))?;
        let text = LOCAL_PHONE.sub_fn(&text, |m| phone(m, 2))?;
        let text = LONG_VERSION.sub_fn(&text, |m| {
            let mut parts = String::from(" ");
            if yes(m.g(1)) {
                parts.push_str(&format!("{} ", spelled(m.g(1))));
            }
            parts.push_str(
                &m.g(2)
                    .split('.')
                    .map(version_part)
                    .collect::<R<Vec<_>>>()?
                    .join(" point "),
            );
            if yes(m.g(3)) {
                parts.push_str(&format!(" dash {}", number(m.g(3))?));
            }
            parts.push(' ');
            Ok(parts)
        })?;
        let text = V_VERSION.sub_fn(&text, |m| {
            Ok(spaced(format!(
                "{} {} point {}",
                spelled(m.g(1)),
                cardinal(m.g(2))?,
                minor(m.g(3))?
            )))
        })?;
        let text = NAMED_VERSION.sub_fn(&text, |m| {
            let mut out = format!(
                "{}{}{} point {}",
                m.g(1),
                m.g(2),
                cardinal(m.g(3))?,
                minor(m.g(4))?
            );
            if yes(m.g(5)) {
                out.push_str(&format!(
                    "{}{} point {}",
                    m.g(5),
                    cardinal(m.g(6))?,
                    minor(m.g(7))?
                ));
            }
            out.push(' ');
            Ok(out)
        })?;
        let text = CODE.sub_fn(&text, |m| {
            let groups = m.g(2).split('-').collect::<Vec<_>>();
            match self.code_words(&groups, m)? {
                Some(s) => Ok(format!(
                    "{}{s} ",
                    if yes(m.g(1)) { " number " } else { " " }
                )),
                None => Ok(m.all().to_owned()),
            }
        })?;
        let text = SLASHED.sub_fn(&text, |m| {
            digit_groups(&m.g(1).split('/').collect::<Vec<_>>(), "zero").map(spaced)
        })?;
        GROUPED.sub_fn(&text, |m| self.grouped(m))
    }
    pub(super) fn remaining_figures(&self, text: String) -> R<String> {
        let text = GLUED.sub_fn(&text, |m| {
            let mut out = vec![];
            for m in ALNUM.find_iter(m.all())? {
                let s = m.all();
                if is_digits(s) {
                    out.push(if short_number(s) {
                        cardinal(s)?
                    } else {
                        digit_words(s, "zero")?
                    });
                } else if len(s) == 1 || ((upper(s) || len(s) <= 3) && !self.reads_as_word(s)) {
                    out.push(spelled(s));
                } else {
                    out.push(s.to_owned());
                }
            }
            Ok(spaced(out.join(" ")))
        })?;
        DEFAULT_NUMBER.sub_fn(&text, |m| self.read_number(m))
    }
    fn read_number(&self, m: &Match<'_>) -> R<String> {
        let value = m.all();
        let plain = !value.contains(['.', ',']) && !value.starts_with('0');
        let count = len(value);
        if plain && count > 2 {
            let kind = identifier(m.text, m.start())?;
            let limit = match kind {
                Some(Id::Phone | Id::Pin) => 3,
                Some(Id::Strong | Id::Enter) => 4,
                Some(Id::Weak) => 5,
                None => 7,
            };
            let round = kind.is_none() && value.ends_with("000");
            let entered_year =
                kind == Some(Id::Enter) && count == 4 && (1900..=2099).contains(&n(value));
            if count >= limit
                && !round
                && !entered_year
                && !(matches!(kind, None | Some(Id::Phone | Id::Weak))
                    && self.counted(m.after())?)
            {
                return digit_words(
                    value,
                    if kind == Some(Id::Phone) {
                        "oh"
                    } else {
                        "zero"
                    },
                )
                .map(spaced);
            }
        }
        if plain && count == 4 {
            let number = n(value);
            let context = &m.text[back_chars(m.text, m.start(), 24)..m.start()];
            let before = ASCII_WORDS.find_iter(context)?;
            let after = following(m.after())?;
            let counted = COUNTED_SUFFIX.is_match(&after)?;
            let dated = before.last().is_some_and(|m| {
                has(YEAR_CONTEXT, &m.all().to_ascii_lowercase())
                    || dates_times::is_month_context(m.all())
            });
            if !counted
                && MODEL
                    .search(m.before())?
                    .is_some_and(|m| !has(CAPITAL_WORDS, m.g(1)))
            {
                return Ok(spaced(numbers::pairs(number)));
            }
            if (1100..=1999).contains(&number)
                || ((2000..=2099).contains(&number) && (dated || !counted))
            {
                return Ok(spaced(numbers::year(number)));
            }
        }
        number(value).map(spaced)
    }
}
fn caps_any(s: &str) -> bool {
    s.chars().any(char::is_uppercase)
}
