// SPDX-License-Identifier: Apache-2.0
//! Dizione figures, money, units, fractions and ranges, from tiny-voca `normalize.js`.
use super::*;

const CURRENCIES: &str = "USD|EUR|GBP|JPY|INR|CHF|CAD|AUD|CNY";
const AMOUNT: &str = r"(\d{1,3}(?:,\d{3})+|\d+)(?:\.(\d+))?";
const LENGTHS: &str = "mm|cm|km|m|ft|in|inch|inches|feet|foot|metres?|meters?|yards?|yd|px|pixels?";
const FORMULA_SIGN: char = '\u{e004}';
static SIGN_AFTER: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!(r"[$£€¥₹](?![\w$£€¥₹])|(?:{CURRENCIES})(?![A-Za-z])"));
static MONEY: LazyRe = re!(&format!(
    r"(?:(?<![\w.])(-)\s?)?([$£€¥₹]|(?<![A-Za-z])(?:{CURRENCIES})(?![A-Za-z]))\s?(-)?{AMOUNT}(?:\s?(thousand|million|billion|trillion|bn|[kKmMbB])(?![A-Za-z]))?"
));
static MONEY_AFTER: LazyRe = re!(&format!(
    r"(?:(?<![\w.])(-)\s?)?(?<![\w.,^])(\d{{1,3}}(?:,\d{{3}})+|[1-9]\d{{0,2}}(?: \d{{3}})+|\d+)(?:\.(\d+))?\s?({})",
    *SIGN_AFTER
));
static RANGE_BEFORE_SIGN: LazyRe = re!(&format!(
    r"(?<![\w.,-])(\d[\d,]*(?:\.\d+)?)-(?=\d[\d,]*(?:\.\d+)?\s?(?:{}))",
    *SIGN_AFTER
));
static CONTINENTAL: LazyRe =
    re!(r"(?<![\w.,])([1-9]\d{0,2}(?:\.\d{3})+),(\d{1,2})(?!\d|[.,]\d)"; needs &[","]);
static COMMA_AFTER_SIGN: LazyRe = re!(&format!(r"((?:[$£€¥₹]|(?<![A-Za-z])(?:{CURRENCIES}))\s?-?\d+),(\d{{1,2}})(?!\d|[.,]\d)"); needs &[","]);
static COMMA_BEFORE_SIGN: LazyRe =
    re!(&format!(r"(?<![\w.,])(\d+),(\d{{1,2}})(?=\s?(?:%|{}))", *SIGN_AFTER); needs &[","]);
static FORMULA_END: LazyRe = re!(concat!(r"(?<![\w$])(?<!\d\s)\$(?:(?=[^\s\d$.,;:!?)])[^$\n]{0,80}",
    r"|(?=\d)[^$\n]{0,80}[=^_\\{}+*/<>][^$\n]{0,80}|(?=\s)[^$\n]{0,80}[=^_\\{}+*<>][^$\n]{0,80})\d\s?\$(?![\w$])"); needs &["$"]);
static CENTS: LazyRe = re!(r"(?<![\w.])(\d[\d,]*(?:\.\d+)?)\s?¢"; needs &["¢"]);
static VULGAR: LazyRe = re!(r"(?<![\d.,/])(?:(\d+)\s?)?([½⅓⅔¼¾⅕⅖⅗⅘⅙⅚⅐⅛⅜⅝⅞⅑⅒])");
pub(super) static AREA: LazyRe =
    re!(r"(?<![\w.])(\d[\d,]*(?:\.\d+)?)\s?(km|cm|mm|m|ft|mi|yd|in)([²³])"; needs &["²","³"]);
static AREA_PLAIN: LazyRe = re!(r"(?<![\w.])(\d[\d,]*(?:\.\d+)?)\s?(km|cm|mm|m|ft)([23])(?![\w])");
static DECIMAL_COMMA: LazyRe = re!(r"\A\d+,\d{1,2}\Z"; needs &[","]);
static MINUS: LazyRe = re!(r"(?<![\w.])-(?=\d)"; needs &["-"]);
static DIMENSIONS: LazyRe =
    re!(&format!(r"(?:(?<=\d)\s?[xX×]|×)\s?(?=\d[\d.,]*\s?(?:{LENGTHS})\b)"); needs &["x","X","×"]);
static MULTIPLY: LazyRe = re!(r"(?<=\d)\s[xX×]\s(?=\d)"; needs &["x","X","×"]);
static CHAT_NUMBER: LazyRe = re!(r"(?<![\w/'])[A-Za-z0-9/]*[0-9/][A-Za-z0-9/]*(?![\w/'])");
static DECADE: LazyRe = re!(r"(?<![\w.])'?(\d{2}|\d{4})'?s\b"; needs &["s"]);
static ORDINAL: LazyRe = re!(r"(?<![\w.])(\d+)(?:st|nd|rd|th)\b"; needs &["st","nd","rd","th"]);
static RESOLUTION: LazyRe = re!(r"(?<![\w.])(144|240|360|480|540|576|720|900|1080|1440|2160|4320)([pi])\b"; needs &["p","i"]);
static PERCENT: LazyRe = re!(r"(\d[\d,]*(?:\.\d+)?)\s?%"; needs &["%"]);
static MIXED_FRACTION: LazyRe =
    re!(r"(?<![\d/.,-])(\d+) (\d)/(2|3|4|5|6|8|10|16)(?![\d/]|\.\d)"; needs &["/"]);
static FRACTION: LazyRe = re!(r"(?<![\d/.])(\d+)/(\d+)(?![\d/]|\.\d)"; needs &["/"]);
static YEAR_RANGE: LazyRe = re!(r"(?<![\w.,-])(\d{4})[-–](\d{4})(?![\w.,-])"; needs &["-","–"]);
static NUMBER_RANGE: LazyRe = re!(r"(?<![\w.,-])(\d+)[-–](\d+)(?![\w-]|[.,]\d)"; needs &["-","–"]);
static TIMES: LazyRe = re!(r"(?<![\w.])(\d+)x\b"; needs &["x"]);
static POWER: LazyRe = re!(r"(?<=\d)\^(?=\d)"; needs &["^"]);

fn currency(symbol: &str) -> Option<[&'static str; 4]> {
    Some(match symbol {
        "$" | "USD" => ["dollar", "dollars", "cent", "cents"],
        "£" | "GBP" => ["pound", "pounds", "penny", "pence"],
        "€" | "EUR" => ["euro", "euros", "cent", "cents"],
        "¥" | "JPY" => ["yen", "yen", "", ""],
        "₹" | "INR" => ["rupee", "rupees", "paisa", "paise"],
        "CHF" => ["Swiss franc", "Swiss francs", "centime", "centimes"],
        "CAD" => ["Canadian dollar", "Canadian dollars", "cent", "cents"],
        "AUD" => ["Australian dollar", "Australian dollars", "cent", "cents"],
        "CNY" => ["yuan", "yuan", "", ""],
        _ => return None,
    })
}
fn money_amount(symbol: &str, whole: &str, fraction: &str, scale: &str) -> R<String> {
    let [one, many, cent, cents] =
        currency(symbol).ok_or_else(|| regex_error("Dizione: unknown currency"))?;
    let formatted = || {
        number(&if yes(fraction) {
            format!("{whole}.{fraction}")
        } else {
            whole.to_owned()
        })
    };
    if !scale.is_empty() {
        let scale = scale.to_ascii_lowercase();
        let scale = match scale.as_str() {
            "k" => "thousand",
            "m" => "million",
            "b" | "bn" => "billion",
            "t" => "trillion",
            _ => &scale,
        };
        return Ok(format!("{} {scale} {many}", formatted()?));
    }
    if yes(fraction) && (len(fraction) > 2 || cent.is_empty()) {
        return Ok(format!("{} {many}", formatted()?));
    }
    let change = match len(fraction) {
        0 => 0,
        1 => n(fraction) * 10,
        _ => n(fraction),
    };
    let small_amount = n(whole);
    let mut parts = vec![];
    if small_amount != 0 || change == 0 {
        parts.push(format!(
            "{} {}",
            cardinal(whole)?,
            if small_amount == 1 { one } else { many }
        ));
    }
    if change != 0 && yes(cent) {
        parts.push(format!(
            "{} {}",
            small(change),
            if change == 1 { cent } else { cents }
        ));
    }
    Ok(parts.join(" and "))
}
fn money_pass(text: &str) -> R<String> {
    let text = FORMULA_END.sub_fn(text, |m| {
        Ok(format!("{}{FORMULA_SIGN}", &m.all()[..m.all().len() - 1]))
    })?;
    let text = CONTINENTAL.sub_fn(&text, |m| {
        let groups: Vec<_> = m.g(1).split('.').collect();
        if groups.len() == 4 && groups.iter().all(|s| n(s) <= 255) {
            return Ok(m.all().to_owned());
        }
        Ok(format!("{}.{}", groups.join(","), m.g(2)))
    })?;
    let text = COMMA_AFTER_SIGN.sub(&text, r"\1.\2")?;
    let text = COMMA_BEFORE_SIGN.sub(&text, r"\1.\2")?;
    let text = MONEY.sub_fn(&text, |m| {
        let words = money_amount(m.g(2), &m.g(4).replace(',', ""), m.g(5), m.g(6))?;
        Ok(format!(
            "{}{words} ",
            if yes(m.g(1)) || yes(m.g(3)) {
                " minus "
            } else {
                " "
            }
        ))
    })?;
    let text = RANGE_BEFORE_SIGN.sub(&text, r"\1 to ")?;
    let text = MONEY_AFTER.sub_fn(&text, |m| {
        let words = money_amount(m.g(4), &m.g(2).replace([',', ' '], ""), m.g(3), "")?;
        Ok(format!(
            "{}{words} ",
            if yes(m.g(1)) { " minus " } else { " " }
        ))
    })?;
    CENTS.sub_fn(&text, |m| {
        Ok(spaced(format!(
            "{} {}",
            number(m.g(1))?,
            if m.g(1) == "1" { "cent" } else { "cents" }
        )))
    })
}
fn decimal_comma(s: &str) -> R<String> {
    Ok(if DECIMAL_COMMA.is_match(s)? {
        s.replace(',', ".")
    } else {
        s.to_owned()
    })
}
fn fraction_words(top: u16, bottom: u16, article: bool) -> String {
    let (one, many) = match bottom {
        2 => ("half".to_owned(), "halves".to_owned()),
        4 => ("quarter".to_owned(), "quarters".to_owned()),
        _ => {
            let one = ordinal(bottom);
            let many = format!("{one}s");
            (one, many)
        }
    };
    if top != 1 {
        format!("{} {many}", small(top))
    } else {
        format!(
            "{} {one}",
            if article {
                if one.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                }
            } else {
                "one"
            }
        )
    }
}
pub(super) fn vulgar(text: &str) -> R<String> {
    VULGAR.sub_fn(text, |m| {
        let pair = m.g(2).nfkc().collect::<String>();
        let (top, bottom) = pair
            .split_once('⁄')
            .ok_or_else(|| regex_error("Dizione: invalid vulgar fraction"))?;
        if !yes(m.g(1)) {
            return Ok(spaced(format!("{top}/{bottom}")));
        }
        Ok(spaced(format!(
            "{} and {}",
            cardinal(m.g(1))?,
            fraction_words(n(top), n(bottom), true)
        )))
    })
}
fn mixed_fraction(m: &Match<'_>) -> R<String> {
    let (top, bottom) = (n(m.g(2)), n(m.g(3)));
    if !(0 < top && top < bottom) {
        return Ok(m.all().to_owned());
    }
    Ok(spaced(format!(
        "{} and {}",
        number(m.g(1))?,
        fraction_words(top, bottom, true)
    )))
}
static AFTER_P_DOT: LazyRe = re!(r"\A\.\s?\d"; needs &["."]);
impl State<'_> {
    pub(super) fn square(&self, m: &Match<'_>) -> R<String> {
        let unit = m.g(2);
        let value = decimal_comma(m.g(1))?;
        let singular = matches!(value.as_str(), "1" | "1.0");
        let name = if unit == "in" {
            if singular {
                "inch"
            } else {
                "inches"
            }
        } else {
            let names = self
                .rules
                .exact_units
                .get(unit)
                .or_else(|| self.rules.units.get(unit))
                .ok_or_else(|| regex_error("Dizione: missing square unit"))?;
            if singular {
                &names.one
            } else {
                &names.many
            }
        };
        let kind = if matches!(m.g(3), "²" | "2") {
            "square"
        } else {
            "cubic"
        };
        Ok(spaced(format!("{} {kind} {name}", number(&value)?)))
    }
    fn measure(&self, m: &Match<'_>) -> R<String> {
        let unit = m.g(3);
        // Unit regex capture 4 is either empty or the abbreviation's trailing period.
        let unit_end = m.end() - m.g(4).len();
        let after = &m.text[unit_end..];
        let Some(names) = self
            .rules
            .exact_units
            .get(unit)
            .or_else(|| self.rules.units.get(&unit.to_lowercase()))
        else {
            return Ok(m.all().to_owned());
        };
        if (len(unit) == 1 && after.starts_with(['-', '\'', '/']))
            || (unit == "p"
                && m.text[..unit_end - 1].ends_with(is_space)
                && AFTER_P_DOT.is_match(after)?)
        {
            return Ok(m.all().to_owned());
        }
        let value = decimal_comma(m.g(1))?;
        if yes(m.g(2)) {
            return Ok(spaced(format!(
                "{} to {} {}",
                number(&value)?,
                number(&decimal_comma(m.g(2))?)?,
                names.many
            )));
        }
        let name = if matches!(value.as_str(), "1" | "1.0") {
            &names.one
        } else {
            &names.many
        };
        Ok(spaced(format!("{} {name}", number(&value)?)))
    }
    fn fraction(&self, m: &Match<'_>) -> R<String> {
        if let Some(date) = self.short_date(m)? {
            return Ok(date);
        }
        let (top, bottom) = (n(m.g(1)), n(m.g(2)));
        let exact_equal = || crate::pystr::digits_of(m.g(1)) == crate::pystr::digits_of(m.g(2));
        if (top, bottom) == (24, 7) || (top == bottom && exact_equal()) {
            return Ok(spaced(format!(
                "{} {}",
                cardinal(m.g(1))?,
                cardinal(m.g(2))?
            )));
        }
        if !(0 < top && top < 100 && 1 < bottom && bottom <= 100) {
            return Ok(spaced(format!(
                "{} over {}",
                cardinal(m.g(1))?,
                cardinal(m.g(2))?
            )));
        }
        Ok(spaced(fraction_words(top, bottom, false)))
    }
    fn chat_form(&self, m: &Match<'_>) -> R<String> {
        Ok(
            match self
                .rules
                .tokenizer
                .chat_expansion(&m.all().to_ascii_lowercase())
            {
                None => m.all().to_owned(),
                Some("-") => " ".into(),
                Some(said) => spaced(
                    words(said)
                        .map(|p| p.strip_prefix('*').map_or_else(|| p.to_owned(), spelled))
                        .collect::<Vec<_>>()
                        .join(" "),
                ),
            },
        )
    }
    pub(super) fn figures(&mut self, text: String) -> R<String> {
        let text = money_pass(&text)?;
        let text = self.clock_passes(text)?;
        let text = self.date_passes(text)?;
        let text = self.code_passes(text)?;
        let text = MINUS.sub_lit(&text, " minus ")?;
        let text = DIMENSIONS.sub_lit(&text, " by ")?;
        let text = MULTIPLY.sub_lit(&text, " times ")?;
        let text = CHAT_NUMBER.sub_fn(&text, |m| self.chat_form(m))?;
        let text = DECADE.sub_fn(&text, |m| {
            let spoken = if len(m.g(1)) == 4 {
                numbers::year(n(m.g(1)))
            } else {
                cardinal(m.g(1))?
            };
            Ok(spaced(plural_of(&spoken)))
        })?;
        let text = ORDINAL.sub_fn(&text, |m| {
            Ok(spaced(crate::num::en::ordinalize(&cardinal(m.g(1))?)))
        })?;
        let text = RESOLUTION.sub_fn(&text, |m| {
            Ok(spaced(format!(
                "{} {}",
                numbers::pairs(n(m.g(1))),
                spelled(m.g(2))
            )))
        })?;
        let text = PERCENT.sub_fn(&text, |m| {
            Ok(spaced(format!("{} percent", number(m.g(1))?)))
        })?;
        let text = AREA_PLAIN.sub_fn(&text, |m| self.square(m))?;
        let text = self.rules.unit.sub_fn(&text, |m| self.measure(m))?;
        let text = MIXED_FRACTION.sub_fn(&text, mixed_fraction)?;
        let text = FRACTION.sub_fn(&text, |m| self.fraction(m))?;
        let text = YEAR_RANGE.sub_fn(&text, |m| {
            Ok(spaced(format!(
                "{} to {}",
                numbers::year(n(m.g(1))),
                numbers::year(n(m.g(2)))
            )))
        })?;
        let text = NUMBER_RANGE.sub_fn(&text, |m| {
            Ok(spaced(format!(
                "{} to {}",
                number(m.g(1))?,
                number(m.g(2))?
            )))
        })?;
        let text = TIMES.sub_fn(&text, |m| Ok(spaced(format!("{} times", number(m.g(1))?))))?;
        POWER.sub_lit(&text, " to the power of ")
    }
}
