//! Portuguese writing conventions, with explicit European and Brazilian number vocabulary.
use crate::romance::amount::{self, Noun};
use crate::romance::{Date, Number, Rules};

/// Explicit European and Brazilian writing conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    Pt,
    Br,
}

const SMALL: [&str; 16] = [
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze",
    "doze", "treze", "catorze", "quinze",
];
const TENS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const HUNDREDS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

impl Locale {
    fn under_hundred(self, n: u64, feminine: bool) -> String {
        match n {
            1 if feminine => "uma".into(),
            2 if feminine => "duas".into(),
            0..=15 => SMALL[n as usize].into(),
            16..=19 => {
                let teens = match self {
                    Self::Pt => ["dezasseis", "dezassete", "dezoito", "dezanove"],
                    Self::Br => ["dezesseis", "dezessete", "dezoito", "dezenove"],
                };
                teens[(n - 16) as usize].into()
            }
            _ if n.is_multiple_of(10) => TENS[(n / 10) as usize].into(),
            _ => format!(
                "{} e {}",
                TENS[(n / 10) as usize],
                self.under_hundred(n % 10, feminine)
            ),
        }
    }

    fn under_thousand(self, n: u64, feminine: bool) -> String {
        match n {
            0..=99 => self.under_hundred(n, feminine),
            100 => "cem".into(),
            _ => {
                let head = HUNDREDS[(n / 100) as usize];
                let head = if feminine && n >= 200 {
                    format!("{}as", head.strip_suffix("os").unwrap())
                } else {
                    head.into()
                };
                if n.is_multiple_of(100) {
                    head
                } else {
                    format!("{head} e {}", self.under_hundred(n % 100, feminine))
                }
            }
        }
    }

    fn bridge(self, head: String, rest: u64, feminine: bool) -> String {
        if rest == 0 {
            return head;
        }
        let join = if rest < 100 || (rest < 1000 && rest.is_multiple_of(100)) {
            " e "
        } else {
            " "
        };
        format!("{head}{join}{}", self.agree(rest, feminine).unwrap())
    }

    fn scale(
        self,
        n: u64,
        count: u64,
        singular: &str,
        plural: &str,
        feminine: bool,
    ) -> Option<String> {
        let head = if n / count == 1 {
            format!("um {singular}")
        } else {
            format!("{} {plural}", self.agree(n / count, false)?)
        };
        Some(self.bridge(head, n % count, feminine))
    }

    fn agree(self, n: u64, feminine: bool) -> Option<String> {
        match n {
            0..=999 => Some(self.under_thousand(n, feminine)),
            1000..=999_999 => {
                let head = if n < 2000 {
                    "mil".into()
                } else {
                    format!("{} mil", self.under_thousand(n / 1000, feminine))
                };
                Some(self.bridge(head, n % 1000, feminine))
            }
            1_000_000_000..1_000_000_000_000 if self == Self::Br => {
                self.scale(n, 1_000_000_000, "bilhão", "bilhões", feminine)
            }
            1_000_000..1_000_000_000_000 => self.scale(n, 1_000_000, "milhão", "milhões", feminine),
            _ => None,
        }
    }

    fn nominal(self, n: u64, noun: Noun, feminine: bool) -> Option<String> {
        Some(amount::with_noun(
            n,
            &self.agree(n, feminine)?,
            noun,
            " de ",
        ))
    }
}

fn unit(mark: &str) -> Option<Noun> {
    Some(match mark {
        "km/h" => ("quilómetro por hora", "quilómetros por hora"),
        "km" => ("quilómetro", "quilómetros"),
        "m" => ("metro", "metros"),
        "cm" => ("centímetro", "centímetros"),
        "mm" => ("milímetro", "milímetros"),
        "kg" => ("quilograma", "quilogramas"),
        "g" => ("grama", "gramas"),
        "mg" => ("miligrama", "miligramas"),
        "µg" | "μg" | "mcg" => ("micrograma", "microgramas"),
        "mg/kg" => ("miligrama por quilograma", "miligramas por quilograma"),
        "µg/kg" | "μg/kg" | "mcg/kg" => {
            ("micrograma por quilograma", "microgramas por quilograma")
        }
        "UI/kg" => (
            "unidade internacional por quilograma",
            "unidades internacionais por quilograma",
        ),
        "mg/dL" | "mg/dl" => ("miligrama por decilitro", "miligramas por decilitro"),
        "mmHg" => ("milímetro de mercúrio", "milímetros de mercúrio"),
        "UI" => ("unidade internacional", "unidades internacionais"),
        "l" | "L" => ("litro", "litros"),
        "ml" | "mL" => ("mililitro", "mililitros"),
        "h" => ("hora", "horas"),
        "min" => ("minuto", "minutos"),
        "s" => ("segundo", "segundos"),
        "°C" => ("grau Celsius", "graus Celsius"),
        "°F" => ("grau Fahrenheit", "graus Fahrenheit"),
        _ => return None,
    })
}

impl Rules for Locale {
    fn domain_locale(&self) -> crate::romance::domain::Locale {
        use crate::romance::domain::Locale as Domain;
        match self {
            Self::Pt => Domain::PtPt,
            Self::Br => Domain::PtBr,
        }
    }

    fn feminine_cardinal(&self, n: u64) -> Option<String> {
        self.agree(n, true)
    }
    fn cardinal(&self, n: u64) -> Option<String> {
        self.agree(n, false)
    }
    fn decimal(&self) -> (char, char, &'static str) {
        (',', '.', "vírgula")
    }
    fn positive(&self) -> &'static str {
        "mais"
    }

    fn money(&self, mark: &str, number: Number<'_>) -> Option<String> {
        let (main, sub) = match mark {
            "EUR" | "€" => (("euro", "euros"), ("cêntimo", "cêntimos")),
            "BRL" | "R$" => (("real", "reais"), ("centavo", "centavos")),
            _ => return None,
        };
        amount::money(number, main, sub, "e", |n, noun| {
            self.nominal(n, noun, false)
        })
    }

    fn quantity(&self, mark: &str, number: Number<'_>) -> Option<String> {
        if mark == "%" {
            return Some(format!("{} por cento", number.words));
        }
        let noun = match (self, mark) {
            (Self::Br, "km") => Some(("quilômetro", "quilômetros")),
            (Self::Br, "km/h") => Some(("quilômetro por hora", "quilômetros por hora")),
            _ => unit(mark),
        };
        match noun {
            Some(noun) => amount::measure(number, noun, |n, noun| {
                self.nominal(n, noun, matches!(mark, "h" | "UI" | "UI/kg"))
            }),
            None => self.money(mark, number),
        }
    }

    fn date(&self, date: Date) -> Option<String> {
        let month = [
            "janeiro",
            "fevereiro",
            "março",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ][date.month];
        let day = if date.day == 1 {
            "primeiro".into()
        } else {
            self.cardinal(date.day)?
        };
        Some(format!("{day} de {month} de {}", self.cardinal(date.year)?))
    }

    fn clock(&self, hour: u64, minute: u64) -> Option<String> {
        let hours = self.nominal(hour, ("hora", "horas"), true)?;
        if minute == 0 {
            Some(format!("{hours} em ponto"))
        } else {
            Some(format!("{hours} e {}", self.cardinal(minute)?))
        }
    }
}
