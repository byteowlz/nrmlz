//! Typed German citations and clinical shorthand, before generic number/initialism rules.
use super::numbers::cardinal_str;
use super::Profile;
use crate::dose_rate::{self, Denominator, WrittenUnit};
use crate::protected::ProtectedText;
use crate::pyre::{re, LazyRe, Match, R};
use crate::vitals::{self, Pair};

static CITED_SECTION: LazyRe = re!(concat!(
    r"(?<![\w/§])(?:(§§)[ \t]*([0-9]+)([a-z]?)(?![\w/-]|\.[0-9])(?:[ \t]+(ff?\.)(?!\w))?",
    r"|§[ \t]*([0-9]+)([a-z]?)[ \t]+(ff?\.)(?!\w))"
); needs &["§"]);
static SUBDIVISION: LazyRe = re!(r"(?<![\w/])(?:(?:§{1,2}|Art\.|Abs\.)[ \t]*[0-9]+[a-z]?[ \t]+(?:Abs\.[ \t]+[0-9]+[a-z]?[ \t]+)?)(S\.)(?=[ \t]+[0-9])"; needs &["S."]);
static CONNECTIVE: LazyRe =
    re!(r"(?<![\w./])i\.[ \t]*V\.[ \t]*m\.(?=[ \t]*(?:§|Art\.))"; needs &["i."]);
static VERSION: LazyRe = re!(r"(?<![\w/])((?:§{1,2}|Art\.)[ \t]*[0-9]+[a-z]?[ \t]+)([an])\.[ \t]*F\.(?!\w)"; needs &["F."]);
static LETTER: LazyRe = re!(r"(?<![\w./])lit\.[ \t]+([a-z])(?![\w-])"; needs &["lit."]);
static HALF: LazyRe = re!(r"(?<![\w./])Hs\.(?=[ \t]+[0-9])"; needs &["Hs."]);
static COURT: LazyRe = re!(r"(?<![\w./])(?:(Vgl\.)[ \t]+)?(BVerfG|BGH|BAG|EuGH|OLG|LG|AG)(?=[ \t]*,[ \t]*(?:Urt\.|Beschl\.))"; needs &["Urt.", "Beschl."]);
static COURT_LIST: LazyRe = re!(r"(?<!\w)(Gerichte:[ \t]*)((?:BVerfG|BGH|BAG|EuGH|OLG|LG|AG)(?:(?:,[ \t]*|[ \t]+und[ \t]+)(?:BVerfG|BGH|BAG|EuGH|OLG|LG|AG))*)(?![\w-])"; needs &["Gerichte:"]);
static COURT_ITEM: LazyRe = re!(r"\b(?:BVerfG|BGH|BAG|EuGH|OLG|LG|AG)\b");
static DECISION: LazyRe = re!(r"(?<![\w./])(Urt\.|Beschl\.)[ \t]+v\.(?=[ \t]+[0-9]{1,2}\.[0-9]{1,2}\.[0-9]{4}(?![\w./-]))"; needs &["Urt.", "Beschl."]);
// Protect explicitly labeled docket candidates even when they use an unsupported code or
// contain an extra component. Final sentence punctuation stays outside a successful docket.
static DOCKET: LazyRe = re!(r"(?<![\w./])(?:Az\.|Aktenzeichen)[ \t]+([0-9]+|[IVXLCDM]+)[ \t]+([A-Z][A-Za-z]{0,11})[ \t]+([0-9][\w./:-]*/(?:[\w./:-]*[\w/:-])?)(?![\w/:-]|\.[\w/:-])"; needs &["Az.", "Aktenzeichen"]);
// Capture the whole labelled identity, including unknown locators and procedure
// suffixes. Keep a sentence stop outside and don't consume the next prose word.
pub(super) static EU_CASE: LazyRe = re!(concat!(
    r"(?<![\w./-])Rs\.[ \t]+([A-Z]+)[-‐‑]([0-9](?:[\w:+@#=‐‑–—-]|[.?][\w/]|[ \t]*/[ \t]*)*)",
    r"(?:[ \t]+([A-Z][A-Z0-9()/+-]*)(?!\w))?"
); needs &["Rs."]);
static SECTION_RANGE: LazyRe = re!(r"(?<![\w/§])(§{1,2})[ \t]*([0-9][\w./:]*)(?:[ \t]*[-–—][ \t]*([0-9](?:[\w./:]*[\w/:])?))(?![\w/:-]|\.[\w/:]|[ \t]*[-–—])"; needs &["§"]);
static TYPED_SECTION: LazyRe = re!(r"^([0-9]+)([a-z]?)$");
static STATUTE: LazyRe = re!(r"(?<![\w./])(?:BGB|GG|StGB|ZPO|DSGVO|HGB)(?![\w/])"; needs &["BGB", "GG", "StGB", "ZPO", "DSGVO", "HGB"]);
static STATUTE_LIST: LazyRe = re!(
    r"(?i)\b(?:Gesetze|Vorschriften|Rechtsgrundlagen)[ \t]*:|\bGericht[ \t]+(?:nennt|zitiert|prüft)\b"
);
static FREQUENCY: LazyRe =
    re!(r"(?<![\w./])([0-9]{1,3})[ \t]*[x×][ \t]+tgl\.(?!\w)"; needs &["tgl."]);
static MEDICAL: LazyRe = re!(concat!(
    r"(?<![\w./])(?:p\.[ \t]*o\.|i\.[ \t]*[vm]\.|s\.[ \t]*c\.|Z\.[ \t]*n\.|V\.[ \t]*a\.|",
    r"St\.[ \t]*p\.|o\.[ \t]*B\.|DD|IE|HbA1c|BMI)(?![\w/]|\.[\w])"
); needs &["o.", "v.", "m.", "c.", "n.", "a.", "p.", "B.", "DD", "IE", "HbA1c", "BMI"]);
static DOSE_NUMBER: LazyRe = re!(r"^(?:0|[1-9][0-9]{0,11})(?:,[0-9]+)?$");
static PRESSURE: LazyRe = std::sync::LazyLock::new(|| {
    vitals::cued("Blutdruck", "lag|bei|war|ist|beträgt|von|mit|gemessen")
});
// RR alone is ambiguous. Separate field boundaries from the stricter
// two-integer grammar so an invalid observation cannot be partly read.
static RR: LazyRe = re!(concat!(
    r"(?<![\w./-])RR([ \t]*[:=][ \t]*|[ \t]+)",
    r"([+−-]?[0-9](?:[0-9+−-]|[.,][0-9])*(?:[ \t]*/[ \t]*(?:[0-9+−-]|[.,][0-9])*)+)",
    r"((?:[ \t]+(?i:mmHg|kPa|psi|bar|torr)|[a-zA-Z_])[\w-]*(?:[ \t]*/[ \t]*[\w-]*)*)?"
); needs &["RR"]);
static RR_CUE: LazyRe =
    re!(r"(?i)\b(?:Befund|Vitalwerte|Vitalzeichen|Blutdruck|Aufnahmebefund)[ \t]*:?[ \t]*$");
static MEDICAL_CUE: LazyRe = re!(
    r"\b(?:Route|Wege|Befund\w*|Notiz|Kurznotiz|Diagnose|Eintrag|Schema|Dosierung|Medikation)\b",
    "i"
);
static DOSAGE_BEFORE: LazyRe =
    re!(r"(?:[0-9][ \t]*(?:mg|µg|μg|ml|mL|g|IE)|eine Internationale Einheit)[ \t]+$");
static ONE_IE: LazyRe = re!(r"(?<![\w.,/+-])1[ \t]+IE(?![\w/]|\.[\w])"; needs &["IE"]);
static AMOUNT_BEFORE: LazyRe = re!(r"[0-9][ \t]+$");

fn terminal(m: &Match<'_>) -> &'static str {
    if m.all().ends_with('.') && crate::lexicon::text_ends(m.after()) {
        "."
    } else {
        ""
    }
}

fn section(m: &Match<'_>, plain: &mut ProtectedText) -> R<String> {
    let (heading, number, suffix, following) = if m.get(1).is_some() {
        ("Paragrafen", m.g(2), m.g(3), m.g(4))
    } else {
        ("Paragraf", m.g(5), m.g(6), m.g(7))
    };
    let number = docket_number(number)?;
    let typed = if suffix.is_empty() {
        format!("{heading} {number}")
    } else {
        format!("{heading} {number} {suffix}")
    };
    let tail = match following {
        "f." => " und der folgende Paragraf",
        "ff." => " folgende",
        _ => "",
    };
    let separator = if tail.is_empty() { "" } else { terminal(m) };
    Ok(format!("{}{tail}{separator}", plain.insert(typed)))
}

fn court_name(name: &str) -> &str {
    match name {
        "BVerfG" => "Bundesverfassungsgericht",
        "BGH" => "Bundesgerichtshof",
        "BAG" => "Bundesarbeitsgericht",
        "EuGH" => "Europäischer Gerichtshof",
        "OLG" => "Oberlandesgericht",
        "LG" => "Landgericht",
        "AG" => "Amtsgericht",
        _ => name,
    }
}

fn docket(m: &Match<'_>) -> R<String> {
    let Some((serial, year)) = m.g(3).split_once('/') else {
        return Ok(m.all().into());
    };
    let code = m.g(2);
    if !matches!(
        code,
        "BvR" | "BvL" | "BvF" | "ZB" | "ZR" | "StR" | "StB" | "C" | "O" | "U"
    ) || !numeric_field(serial, 1, 8)
        || !(matches!(year.len(), 2 | 4) && numeric_field(year, 2, 4))
    {
        return Ok(m.all().into());
    }
    let raw = m.g(1);
    let division = if numeric_field(raw, 1, 4) {
        docket_number(raw)?
    } else if let Some(value) = super::extra::roman_value(raw) {
        super::cardinal(value)
    } else {
        return Ok(m.all().into());
    };
    Ok(format!(
        "Aktenzeichen {division} {} {} Strich {}",
        spaced_letters(code),
        docket_number(serial)?,
        docket_number(year)?
    ))
}

fn eu_case(m: &Match<'_>) -> R<String> {
    let Some((serial, year)) = m.g(2).split_once('/') else {
        return Ok(m.all().into());
    };
    if !matches!(m.g(1), "C" | "T")
        || !numeric_field(serial, 1, 8)
        || !numeric_field(year, 2, 2)
        || !matches!(m.g(3), "" | "P" | "R" | "PPU")
    {
        return Ok(m.all().into());
    }
    let mut reading = format!(
        "Rechtssache {} {} Strich {}",
        m.g(1),
        docket_number(serial)?,
        docket_number(year)?
    );
    if let Some(suffix) = m.get(3) {
        reading.push(' ');
        reading.push_str(&spaced_letters(suffix));
    }
    Ok(reading)
}

fn numeric_field(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
}

fn section_endpoint(input: &str) -> R<Option<String>> {
    let Some(m) = TYPED_SECTION.search(input)? else {
        return Ok(None);
    };
    let number = docket_number(m.g(1))?;
    let suffix = m.g(2);
    Ok(Some(if suffix.is_empty() {
        number
    } else {
        format!("{number} {suffix}")
    }))
}

fn section_range(m: &Match<'_>, final_: &mut ProtectedText) -> R<String> {
    let spoken = match (section_endpoint(m.g(2))?, section_endpoint(m.g(3))?) {
        (Some(a), Some(b)) => {
            let kind = if m.g(1) == "§§" {
                "Paragrafen"
            } else {
                "Paragraf"
            };
            format!("{kind} {a} bis {b}")
        }
        _ => m.all().to_owned(),
    };
    Ok(final_.insert(spoken))
}

pub(super) fn docket_number(s: &str) -> R<String> {
    if s.len() > 1 && s.starts_with('0') {
        let words = s
            .as_bytes()
            .iter()
            .map(|b| super::cardinal(u64::from(*b - b'0')))
            .collect::<Vec<_>>();
        Ok(words.join(" "))
    } else {
        cardinal_str(s)
    }
}

fn spaced_letters(s: &str) -> String {
    s.chars()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

fn legal(text: &str, final_: &mut ProtectedText) -> R<String> {
    let t = super::gazette::protect(text, final_)?;
    let t = EU_CASE.sub_fn(&t, |m| Ok(final_.insert(eu_case(m)?)))?;
    let t = SUBDIVISION.sub_fn(&t, |m| Ok(format!("{}Satz", &m.all()[..m.all().len() - 2])))?;
    let t = VERSION.sub_fn(&t, |m| {
        Ok(format!(
            "{}{} Fassung{}",
            m.g(1),
            if m.g(2) == "a" { "alte" } else { "neue" },
            terminal(m)
        ))
    })?;
    let t = LETTER.sub_fn(&t, |m| Ok(final_.insert(format!("Buchstabe {}", m.g(1)))))?;
    let t = HALF.sub_lit(&t, "Halbsatz")?;
    let t = CONNECTIVE.sub_lit(&t, "in Verbindung mit")?;
    let t = SECTION_RANGE.sub_fn(&t, |m| section_range(m, final_))?;
    let t = CITED_SECTION.sub_fn(&t, |m| section(m, final_))?;
    let t = COURT.sub_fn(&t, |m| {
        Ok(format!(
            "{}{}",
            if m.get(1).is_some() {
                "Vergleiche "
            } else {
                ""
            },
            court_name(m.g(2))
        ))
    })?;
    let t = COURT_LIST.sub_fn(&t, |m| {
        Ok(format!(
            "{}{}",
            m.g(1),
            COURT_ITEM.sub_fn(m.g(2), |c| Ok(court_name(c.all()).into()))?
        ))
    })?;
    let t = DECISION.sub_fn(&t, |m| {
        Ok(if m.g(1) == "Urt." {
            "Urteil vom"
        } else {
            "Beschluss vom"
        }
        .into())
    })?;
    let t = DOCKET.sub_fn(&t, |m| Ok(final_.insert(docket(m)?)))?;
    STATUTE.sub_fn(&t, |m| {
        let clause = crate::domain_context::before(m.before());
        if [" folgende", " in Verbindung mit ", " Satz "]
            .iter()
            .any(|cue| clause.contains(cue))
            || STATUTE_LIST.is_match(clause)?
        {
            Ok(final_.insert(spaced_letters(&m.all().to_ascii_uppercase())))
        } else {
            Ok(m.all().into())
        }
    })
}

fn medical(m: &Match<'_>, protected: &mut ProtectedText) -> String {
    let token: String = m.all().chars().filter(|c| !c.is_whitespace()).collect();
    let scope = crate::domain_context::before(m.before());
    let clinical = MEDICAL_CUE.is_match(scope).unwrap_or(false);
    let amount = DOSAGE_BEFORE.is_match(m.before()).unwrap_or(false);
    let reading = match token.as_str() {
        "p.o." if clinical || amount => "per os",
        "i.v." if clinical || amount => "intravenös",
        "s.c." if clinical || amount => "subkutan",
        "i.m." if clinical || amount => "intramuskulär",
        "Z.n." => "Zustand nach",
        "V.a." if clinical => "Verdacht auf",
        "St.p." if clinical => "Status post",
        "DD" if clinical => "Differenzialdiagnose",
        "o.B." if clinical => "ohne Befund",
        "IE" if AMOUNT_BEFORE.is_match(m.before()).unwrap_or(false) => "Internationale Einheiten",
        "HbA1c" => "H b A eins c",
        "BMI" if clinical => "B M I",
        _ => return m.all().into(),
    };
    format!("{}{}", protected.insert(reading.into()), terminal(m))
}

fn pressure_value(value: &str, unit: Option<&str>) -> Option<String> {
    let pair = Pair::parse(value)?.render("zu", |field| docket_number(field).ok())?;
    let unit = match unit {
        None => "",
        Some(mark) => match vitals::unit(mark)? {
            "mmHg" => " Millimeter Quecksilbersäule",
            "kPa" => " Kilopascal",
            _ => return None,
        },
    };
    Some(format!("{pair}{unit}"))
}

fn pressure(m: &Match<'_>) -> Option<String> {
    let value = pressure_value(m.g(3), m.get(4))?;
    Some(format!("{}{} {value}", m.g(1), m.g(2).trim_end()))
}

fn rr_field(m: &Match<'_>, protected: &mut ProtectedText) -> R<String> {
    let before = m.before().rsplit(['\n', ';']).next().unwrap_or("");
    let after = m.after().trim_start_matches([' ', '\t']);
    let field_end = after.is_empty() || after.starts_with(['.', ',', ';', '!', '?', '\n', ')']);
    let field_start = before.trim().is_empty() || before.trim_end().ends_with(['.', '?', '!']);
    let unit = m.get(3).map(str::trim_start);
    if !RR_CUE.is_match(before)?
        && !(field_start && field_end)
        && unit.and_then(vitals::unit).is_none()
    {
        return Ok(m.all().into());
    }
    if field_end || unit.is_some() {
        if let Some(value) = pressure_value(m.g(2), unit) {
            // Leave the label to the existing initialism stage.
            return Ok(format!(
                "RR{} {}",
                m.g(1).trim_end(),
                protected.insert(value)
            ));
        }
    }
    Ok(protected.insert(m.all().into()))
}

fn signed_amount(written: &str, unit: &str, profile: Profile) -> R<Option<String>> {
    let (sign, number) = dose_rate::sign(written);
    if !DOSE_NUMBER.is_match(number)? {
        return Ok(None);
    }
    let mass = match unit {
        "mg" => "Milligramm",
        "µg" | "μg" | "mcg" => "Mikrogramm",
        "IE" if number == "1" => "Internationale Einheit",
        "IE" => "Internationale Einheiten",
        _ => return Ok(None),
    };
    let value = match number {
        "1" if unit == "IE" => "eine".into(),
        "1" => "ein".into(),
        _ => super::numbers::numbers(number, profile)?,
    };
    let sign = match sign {
        "+" => "plus ",
        "-" | "−" => "minus ",
        _ => "",
    };
    Ok(Some(format!("{sign}{value} {mass}")))
}

fn compound_amount(m: &Match<'_>, unit: Option<WrittenUnit<'_>>, profile: Profile) -> R<String> {
    let Some(WrittenUnit {
        mass: unit,
        per: denominator,
        volume,
    }) = unit
    else {
        return Ok(m.all().into());
    };
    let Some((bound, number)) =
        crate::comparison::split(m.g(1), crate::comparison::Language::German)
    else {
        return Ok(m.all().into());
    };
    let Some(amount) = signed_amount(number, unit, profile)? else {
        return Ok(m.all().into());
    };
    let count = match volume {
        Some("1") => "einen ".to_owned(),
        Some(n) if n.contains(',') => format!("{} ", super::numbers::numbers(n, profile)?),
        Some(n) => format!("{} ", cardinal_str(n)?),
        None => String::new(),
    };
    let denominator = match denominator {
        Denominator::KilogramMinute => "Kilogramm pro Minute",
        Denominator::KilogramHour => "Kilogramm pro Stunde",
        Denominator::Milliliter => "Milliliter",
        Denominator::Deciliter => "Deziliter",
    };
    Ok(crate::comparison::qualify(
        bound,
        format!("{amount} pro {count}{denominator}"),
    ))
}

pub(super) fn prepare(text: &str, profile: Profile, protected: &mut ProtectedText) -> R<String> {
    let fields = crate::route_field::protect(text, protected, "applikationsweg", |code| {
        Some(match code {
            "PO" => "per os",
            "IV" => "intravenös",
            "IM" => "intramuskulär",
            "SC" => "subkutan",
            _ => return None,
        })
    })?;
    let t = legal(&fields, protected)?;
    let t = dose_rate::RATE.sub_fn(&t, |m| {
        Ok(protected.insert(compound_amount(m, dose_rate::rate(m), profile)?))
    })?;
    let t = dose_rate::CONCENTRATION.sub_fn(&t, |m| {
        Ok(protected.insert(compound_amount(
            m,
            dose_rate::concentration(m, ','),
            profile,
        )?))
    })?;
    let t = RR.sub_fn(&t, |m| rr_field(m, protected))?;
    let t = PRESSURE.sub_fn(&t, |m| {
        Ok(protected.insert(pressure(m).unwrap_or_else(|| m.all().into())))
    })?;
    let t = FREQUENCY.sub_fn(&t, |m| {
        Ok(format!(
            "{}mal täglich{}",
            cardinal_str(m.g(1))?,
            terminal(m)
        ))
    })?;
    let t = ONE_IE.sub_fn(&t, |m| {
        if m.before().trim_end().ends_with(['-', '–', '—', '−', '/']) {
            return Ok(m.all().into());
        }
        Ok("eine Internationale Einheit".into())
    })?;
    let t = MEDICAL.sub_fn(&t, |m| Ok(medical(m, protected)))?;
    Ok(t)
}

pub(super) fn relevant(text: &str) -> bool {
    [
        "§",
        "Art.",
        "Abs.",
        "lit.",
        "Hs.",
        "i.",
        "Urt.",
        "Beschl.",
        "Az.",
        "Aktenzeichen",
        "Rs.",
        "Gerichte:",
        "Gericht",
        "BGB",
        "BGBl.",
        "StGB",
        "DSGVO",
        "HGB",
        "ZPO",
        "GG",
        "tgl.",
        "p.",
        "s.",
        "Z.",
        "V.",
        "DD",
        "o.",
        "IE",
        "HbA1c",
        "BMI",
        "/kg/",
    ]
    .iter()
    .any(|needle| text.contains(needle))
        || (text.contains(':') && crate::route_field::FIELD.is_match(text).unwrap_or(false))
        || (text.contains('/')
            && (text.contains("RR")
                || dose_rate::VOLUME_MARKS
                    .iter()
                    .any(|needle| text.contains(needle))
                || PRESSURE.is_match(text).unwrap_or(false)))
}
