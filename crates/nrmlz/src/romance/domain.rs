//! Explicit legal and clinical spellings for the regional Romance normalizers.
use super::Rules;
use crate::dose_rate::Denominator;
use crate::pyre::{re, LazyRe, Match, R};
use crate::vitals::{self, Pair};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Locale {
    EsEs,
    EsMx,
    EsAr,
    It,
    PtPt,
    PtBr,
}

static LABEL: LazyRe = re!(concat!(
    r"(?<![\w/])(?i:(art\.|apdo\.|comma|inc\.|núm\.|n\.[º°]|n[º°]|n\.|§{1,2}))",
    r"[ \t]*([0-9]+)(\.?[º°])?(?:-(bis|ter|quater|quinquies|[A-ZÑ]))?(?![\w/-]|[.:][\w]|,[0-9])"
));
static BEFORE_COMMA: LazyRe =
    re!(r"(?i)\bart\.[ \t]*[0-9]+(?:-(?:bis|ter|quater|quinquies))?,[ \t]*$");
static INSTITUTION: LazyRe = re!(r"(?<![\w./])(?:BOE|TC|CPEUM|SCJN|DOF|CCyC|CSJN|CRP|STJ|STF|CF|Cost\.|Cass\.|c\.c\.)(?![\w/]|\.[\w])"; needs &["BOE", "TC", "CPEUM", "SCJN", "DOF", "CCyC", "CSJN", "CRP", "STJ", "STF", "CF", "Cost.", "Cass.", "c.c."]);
static LEGAL_CUE: LazyRe = re!(
    r"(?i)\b(?:cit(?:a|an|a-se|ado|azione)|rif(?:erimento)?|refer[eê]ncia|decisi[oó]n|decis[aã]o|sentencia|sentenza|senten[çc]a|art[ií]cul[oo]|articolo|artigo|tribunal|corte)\b"
);
static ROUTE: LazyRe =
    re!(r"(?<![\w./])(?i:(?:[vpiems]\.[ \t]*[ovmc]\.))(?![\w/]|\.[\w])"; needs &["."]);
static MEDICAL_CUE: LazyRe = re!(
    r"(?i)\b(?:cl[ií]nic[ao]|prontu[aá]rio|laborat[oó]rio|laboratorio|dos[ei]s?|dosaggio|dose|pauta|medicaci[oó]n|medica[çc][aã]o|administraci[oó]n|administra[çc][aã]o|via|vía|ruta|rotta)\b"
);
static ES_PRESSURE: LazyRe = std::sync::LazyLock::new(|| {
    vitals::cued(
        "presión arterial|tensión arterial",
        "de|es|fue|está|era|registrada|en",
    )
});
static IT_PRESSURE: LazyRe =
    std::sync::LazyLock::new(|| vitals::cued("pressione arteriosa", "di|è|era|misurata|a"));
static PT_PRESSURE: LazyRe = std::sync::LazyLock::new(|| {
    vitals::cued(
        "pressão arterial|tensão arterial",
        "de|é|foi|estava|ficou|em|medida",
    )
});
static FREQUENCY: LazyRe = re!(r"(?<![\w./])([0-9]{1,3})[ \t]*[x×][ \t]*/[ \t]*(día|dia|die)(?![\w/-]|\.[0-9])"; needs &["/"]);

impl Locale {
    pub(super) fn comparison_language(self) -> crate::comparison::Language {
        use crate::comparison::Language::*;
        match self {
            Self::EsEs | Self::EsMx | Self::EsAr => Spanish,
            Self::It => Italian,
            Self::PtPt | Self::PtBr => Portuguese,
        }
    }

    pub(super) fn quantity_denominator(self, denominator: Denominator) -> &'static str {
        use Denominator::*;
        match (self, denominator) {
            (Self::It, KilogramMinute) => "per chilogrammo per minuto",
            (Self::It, KilogramHour) => "per chilogrammo per ora",
            (Self::It, Milliliter) => "per millilitro",
            (Self::It, Deciliter) => "per decilitro",
            (Self::PtPt | Self::PtBr, KilogramMinute) => "por quilograma por minuto",
            (Self::PtPt | Self::PtBr, KilogramHour) => "por quilograma por hora",
            (_, KilogramMinute) => "por kilogramo por minuto",
            (_, KilogramHour) => "por kilogramo por hora",
            (_, Milliliter) => "por mililitro",
            (_, Deciliter) => "por decilitro",
        }
    }

    fn label(self, token: &str) -> Option<&'static str> {
        use Locale::*;
        Some(match (self, token) {
            (EsEs | EsMx | EsAr, "art.") => "artículo",
            (EsEs, "apdo.") => "apartado",
            (EsMx | EsAr, "inc.") => "inciso",
            (EsEs | EsMx | EsAr, "núm." | "n.º" | "nº") => "número",
            (It, "art.") => "articolo",
            (It, "comma") => "comma",
            (It, "n.") => "numero",
            (PtPt | PtBr, "art.") => "artigo",
            (PtPt | PtBr, "n.º" | "nº") => "número",
            (PtBr, "§") => "parágrafo",
            (PtBr, "§§") => "parágrafos",
            _ => return None,
        })
    }

    fn institution(self, token: &str) -> Option<&'static str> {
        use Locale::*;
        Some(match (self, token) {
            (EsEs, "TC") => "Tribunal Constitucional",
            (EsEs, "BOE") => "Boletín Oficial del Estado",
            (EsMx, "CPEUM") => "Constitución Política de los Estados Unidos Mexicanos",
            (EsMx, "SCJN") => "Suprema Corte de Justicia de la Nación",
            (EsMx, "DOF") => "Diario Oficial de la Federación",
            (EsAr, "CSJN") => "Corte Suprema de Justicia de la Nación",
            (EsAr, "CCyC") => "Código Civil y Comercial",
            (It, "Cost.") => "Costituzione",
            (It, "Cass.") => "Corte di cassazione",
            (It, "c.c.") => "codice civile",
            (PtPt, "CRP") => "Constituição da República Portuguesa",
            (PtPt, "STJ") => "Supremo Tribunal de Justiça",
            (PtBr, "STJ") => "Superior Tribunal de Justiça",
            (PtBr, "STF") => "Supremo Tribunal Federal",
            (PtBr, "CF") => "Constituição Federal",
            _ => return None,
        })
    }

    fn route(self, token: &str) -> Option<&'static str> {
        use Locale::*;
        Some(match (self, token) {
            (EsEs | EsMx | EsAr, "v.o." | "p.o.") => "oral",
            (It | PtPt | PtBr, "v.o." | "p.o.") => "orale",
            (It, "e.v.") => "endovenosa",
            (EsEs | EsMx | EsAr | PtPt | PtBr, "i.v.") => "intravenosa",
            (_, "i.m.") => "intramuscular",
            (It, "s.c.") => "sottocutanea",
            (PtPt | PtBr, "s.c.") => "subcutânea",
            (EsEs | EsMx | EsAr, "s.c.") => "subcutánea",
            _ => return None,
        })
    }

    pub(super) fn protect_route_fields(
        self,
        text: &str,
        protected: &mut crate::protected::ProtectedText,
    ) -> R<String> {
        let label = match self {
            Self::EsEs | Self::EsMx | Self::EsAr => "vía",
            _ => "via",
        };
        crate::route_field::protect(text, protected, label, |code| {
            let dotted = match code {
                "IV" => "i.v.",
                "IM" => "i.m.",
                "SC" => "s.c.",
                "EV" => "e.v.",
                "VO" => "v.o.",
                "PO" => "p.o.",
                _ => return None,
            };
            self.route(dotted).map(|words| self.route_words(words))
        })
    }

    fn route_words(self, phrase: &'static str) -> &'static str {
        match (self, phrase) {
            (Self::It, "intramuscular") => "intramuscolare",
            (Self::PtPt | Self::PtBr, "orale") => "oral",
            _ => phrase,
        }
    }

    fn frequency(self, token: &str) -> Option<(&'static str, Option<&'static str>)> {
        use Locale::*;
        match (self, token) {
            (EsEs | EsMx | EsAr, "día") => Some(("veces al día", Some("vez al día"))),
            (It, "die") => Some(("volte al giorno", Some("volta al giorno"))),
            (PtPt, "dia") => Some(("vezes por dia", Some("vez por dia"))),
            (PtBr, "dia") => Some(("vezes ao dia", Some("vez ao dia"))),
            _ => None,
        }
    }

    fn via(self) -> &'static str {
        match self {
            Self::EsEs | Self::EsMx | Self::EsAr => "vía",
            _ => "via",
        }
    }
}

fn dot(m: &Match<'_>) -> &'static str {
    if m.all().ends_with('.') && crate::lexicon::text_ends(m.after()) {
        "."
    } else {
        ""
    }
}

// Article identifiers retain a single written suffix letter. PT articles explicitly marked
// ordinal use the bounded table; Brazilian legal articles above nine normally use cardinals.
fn portuguese_ordinal(n: u64, teens: bool) -> Option<String> {
    const UNITS: [&str; 9] = [
        "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono",
    ];
    match n {
        1..=9 => Some(UNITS[(n - 1) as usize].into()),
        10 if teens => Some("décimo".into()),
        11..=19 if teens => Some(format!("décimo {}", UNITS[(n - 11) as usize])),
        _ => None,
    }
}

fn letter_name(letter: &str) -> Option<&'static str> {
    const NAMES: [&str; 26] = [
        "a",
        "be",
        "ce",
        "de",
        "e",
        "efe",
        "ge",
        "hache",
        "i",
        "jota",
        "ka",
        "ele",
        "eme",
        "ene",
        "o",
        "pe",
        "cu",
        "erre",
        "ese",
        "te",
        "u",
        "uve",
        "uve doble",
        "equis",
        "ye",
        "zeta",
    ];
    if letter == "Ñ" {
        return Some("eñe");
    }
    let [ch] = letter.as_bytes() else { return None };
    NAMES.get(usize::from(ch.checked_sub(b'A')?)).copied()
}

fn article_suffix<'a>(locale: Locale, token: &str, suffix: &'a str) -> Option<&'a str> {
    match (locale, token) {
        (Locale::EsMx, "art.") => letter_name(suffix),
        (Locale::It, "art." | "comma")
            if matches!(suffix, "bis" | "ter" | "quater" | "quinquies") =>
        {
            Some(suffix)
        }
        (Locale::PtPt | Locale::PtBr, "art.")
            if suffix.len() == 1 && suffix.as_bytes()[0].is_ascii_uppercase() =>
        {
            Some(suffix)
        }
        _ => None,
    }
}

fn citation(locale: Locale, rules: &dyn Rules, m: &Match<'_>) -> Option<String> {
    let token = m.g(1).to_lowercase();
    let label = locale.label(&token)?;
    if token == "n."
        && !LEGAL_CUE
            .is_match(crate::domain_context::before(m.before()))
            .ok()?
    {
        return None;
    }
    let portuguese_article = matches!(locale, Locale::PtPt | Locale::PtBr) && token == "art.";
    let suffix = match m.get(4) {
        Some(suffix) => Some(article_suffix(locale, &token, suffix)?),
        None => None,
    };
    if token == "comma"
        && (suffix.is_none()
            || !BEFORE_COMMA
                .is_match(crate::domain_context::before(m.before()))
                .ok()?)
    {
        return None;
    }
    let typed = m.g(2);
    let n: u64 = typed.parse().ok()?;
    let spoken = if let Some(marker) = m.get(3) {
        // º is an ordinal marker, not a decimal point or a temperature degree.
        if !(locale == Locale::PtBr || portuguese_article)
            || !marker.ends_with('º')
            || typed.starts_with('0')
        {
            return None;
        }
        portuguese_ordinal(n, locale == Locale::PtPt)?
    } else if typed.len() > 1 && typed.starts_with('0') {
        super::digits(typed, rules)?
    } else {
        rules.cardinal(n)?
    };
    Some(match suffix {
        Some(letter) => format!("{label} {spoken} {letter}"),
        None => format!("{label} {spoken}"),
    })
}

fn route(locale: Locale, m: &Match<'_>) -> Option<String> {
    let before = crate::domain_context::before(m.before());
    if !MEDICAL_CUE.is_match(before).ok()? {
        return None;
    }
    let token: String = m
        .all()
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    let route = locale.route_words(locale.route(&token)?);
    let lead = before.split_whitespace().next_back();
    let spoken = if matches!(lead, Some("via" | "vía")) {
        route.into()
    } else {
        format!("{} {route}", locale.via())
    };
    Some(format!("{spoken}{}", dot(m)))
}

fn frequency(locale: Locale, rules: &dyn Rules, m: &Match<'_>) -> Option<String> {
    let digits = m.g(1);
    if digits.starts_with('0') {
        return None;
    }
    let n = digits.parse().ok()?;
    let (plural, singular) = locale.frequency(m.g(2))?;
    let words = rules.feminine_cardinal(n)?;
    Some(format!(
        "{words} {}",
        if n == 1 { singular? } else { plural }
    ))
}

fn pressure(locale: Locale, rules: &dyn Rules, m: &Match<'_>) -> Option<String> {
    use Locale::*;
    let (link, unit) = match locale {
        EsEs | EsMx | EsAr => ("sobre", "milímetros de mercurio"),
        It => ("su", "millimetri di mercurio"),
        PtPt | PtBr => ("por", "milímetros de mercúrio"),
    };
    let pair = Pair::parse(m.g(3))?.render(link, |field| {
        if field.len() > 1 && field.starts_with('0') {
            super::digits(field, rules)
        } else {
            rules.cardinal(field.parse().ok()?)
        }
    })?;
    let tail = match m.get(4) {
        None => String::new(),
        Some(mark) if vitals::unit(mark) == Some("mmHg") => format!(" {unit}"),
        _ => return None,
    };
    Some(format!("{}{} {pair}{tail}", m.g(1), m.g(2).trim_end()))
}

fn pressure_rule(locale: Locale) -> &'static LazyRe {
    use Locale::*;
    match locale {
        EsEs | EsMx | EsAr => &ES_PRESSURE,
        It => &IT_PRESSURE,
        PtPt | PtBr => &PT_PRESSURE,
    }
}

pub(super) fn expand(rules: &dyn Rules, text: &str) -> R<String> {
    let locale = rules.domain_locale();
    let t = pressure_rule(locale).sub_fn(text, |m| {
        Ok(pressure(locale, rules, m).unwrap_or_else(|| m.all().into()))
    })?;
    let t = LABEL.sub_fn(&t, |m| {
        Ok(citation(locale, rules, m).unwrap_or_else(|| m.all().into()))
    })?;
    let t = INSTITUTION.sub_fn(&t, |m| {
        if LEGAL_CUE.is_match(crate::domain_context::before(m.before()))? {
            if let Some(reading) = locale.institution(m.all()) {
                return Ok(format!("{reading}{}", dot(m)));
            }
        }
        Ok(m.all().into())
    })?;
    let t = ROUTE.sub_fn(&t, |m| {
        Ok(route(locale, m).unwrap_or_else(|| m.all().into()))
    })?;
    FREQUENCY.sub_fn(&t, |m| {
        Ok(frequency(locale, rules, m).unwrap_or_else(|| m.all().into()))
    })
}
