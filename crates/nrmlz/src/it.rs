//! Standard Italian written conventions; pronunciation remains downstream.
use crate::romance::amount::{self, Noun};
use crate::romance::{Date, Number, Rules};

#[derive(Clone, Copy)]
pub(crate) struct Italian;

const SMALL: [&str; 20] = [
    "zero",
    "uno",
    "due",
    "tre",
    "quattro",
    "cinque",
    "sei",
    "sette",
    "otto",
    "nove",
    "dieci",
    "undici",
    "dodici",
    "tredici",
    "quattordici",
    "quindici",
    "sedici",
    "diciassette",
    "diciotto",
    "diciannove",
];
const TENS: [&str; 10] = [
    "",
    "",
    "venti",
    "trenta",
    "quaranta",
    "cinquanta",
    "sessanta",
    "settanta",
    "ottanta",
    "novanta",
];

// Closed compounds keep the final accent on -tré, but not when embedded before -mila.
fn under_million(n: u64, terminal: bool) -> String {
    match n {
        0..=19 => SMALL[n as usize].into(),
        20..=99 => {
            let tens = TENS[(n / 10) as usize];
            match n % 10 {
                0 => tens.into(),
                1 | 8 => format!("{}{}", &tens[..tens.len() - 1], SMALL[(n % 10) as usize]),
                3 if terminal => format!("{tens}tré"),
                unit => format!("{tens}{}", SMALL[unit as usize]),
            }
        }
        100..=999 => {
            let head = if n < 200 {
                ""
            } else {
                SMALL[(n / 100) as usize]
            };
            let rest = n % 100;
            let hundred = if rest == 8 || (80..=89).contains(&rest) {
                "cent"
            } else {
                "cento"
            };
            format!("{head}{hundred}{}", compound_tail(rest, terminal))
        }
        _ => {
            let head = if n < 2000 {
                "mille".into()
            } else {
                format!("{}mila", under_million(n / 1000, false))
            };
            format!("{head}{}", compound_tail(n % 1000, terminal))
        }
    }
}

fn compound_tail(n: u64, terminal: bool) -> String {
    match n {
        0 => String::new(),
        3 if terminal => "tré".into(),
        _ => under_million(n, terminal),
    }
}

fn scale(n: u64, count: u64, singular: &str, plural: &str) -> String {
    let head = if n / count == 1 {
        format!("un {singular}")
    } else {
        format!("{} {plural}", under_million(n / count, true))
    };
    let rest = n % count;
    if rest == 0 {
        head
    } else {
        format!("{head} {}", cardinal(rest).unwrap())
    }
}

fn cardinal(n: u64) -> Option<String> {
    Some(match n {
        0..1_000_000 => under_million(n, true),
        1_000_000..1_000_000_000 => scale(n, 1_000_000, "milione", "milioni"),
        1_000_000_000..1_000_000_000_000 => scale(n, 1_000_000_000, "miliardo", "miliardi"),
        _ => return None,
    })
}

fn nominal(n: u64, noun: Noun) -> Option<String> {
    if n == 1 && (noun.0 == "ora" || noun.0.starts_with("unità ")) {
        return Some(format!("un'{}", noun.0));
    }
    let head = if n == 1 { "un".into() } else { cardinal(n)? };
    Some(amount::with_noun(n, &head, noun, " di "))
}

fn unit(mark: &str) -> Option<Noun> {
    Some(match mark {
        "km/h" => ("chilometro orario", "chilometri orari"),
        "km" => ("chilometro", "chilometri"),
        "m" => ("metro", "metri"),
        "cm" => ("centimetro", "centimetri"),
        "mm" => ("millimetro", "millimetri"),
        "kg" => ("chilogrammo", "chilogrammi"),
        "g" => ("grammo", "grammi"),
        "mg" => ("milligrammo", "milligrammi"),
        "µg" | "μg" | "mcg" => ("microgrammo", "microgrammi"),
        "mg/kg" => ("milligrammo per chilogrammo", "milligrammi per chilogrammo"),
        "µg/kg" | "μg/kg" | "mcg/kg" => {
            ("microgrammo per chilogrammo", "microgrammi per chilogrammo")
        }
        "UI/kg" => (
            "unità internazionale per chilogrammo",
            "unità internazionali per chilogrammo",
        ),
        "mg/dL" | "mg/dl" => ("milligrammo per decilitro", "milligrammi per decilitro"),
        "mmHg" => ("millimetro di mercurio", "millimetri di mercurio"),
        "UI" => ("unità internazionale", "unità internazionali"),
        "l" | "L" => ("litro", "litri"),
        "ml" | "mL" => ("millilitro", "millilitri"),
        "h" => ("ora", "ore"),
        "min" => ("minuto", "minuti"),
        "s" => ("secondo", "secondi"),
        "°C" => ("grado Celsius", "gradi Celsius"),
        "°F" => ("grado Fahrenheit", "gradi Fahrenheit"),
        _ => return None,
    })
}

impl Rules for Italian {
    fn domain_locale(&self) -> crate::romance::domain::Locale {
        crate::romance::domain::Locale::It
    }
    fn cardinal(&self, n: u64) -> Option<String> {
        cardinal(n)
    }
    fn decimal(&self) -> (char, char, &'static str) {
        (',', '.', "virgola")
    }
    fn positive(&self) -> &'static str {
        "più"
    }
    fn negative(&self) -> &'static str {
        "meno"
    }

    fn money(&self, mark: &str, number: Number<'_>) -> Option<String> {
        if !matches!(mark, "EUR" | "€") {
            return None;
        }
        amount::money(
            number,
            ("euro", "euro"),
            ("centesimo", "centesimi"),
            "e",
            nominal,
        )
    }

    fn quantity(&self, mark: &str, number: Number<'_>) -> Option<String> {
        if mark == "%" {
            return Some(format!("{} per cento", number.words));
        }
        match unit(mark) {
            Some(noun) => amount::measure(number, noun, nominal),
            None => self.money(mark, number),
        }
    }

    fn date(&self, date: Date) -> Option<String> {
        let month = [
            "gennaio",
            "febbraio",
            "marzo",
            "aprile",
            "maggio",
            "giugno",
            "luglio",
            "agosto",
            "settembre",
            "ottobre",
            "novembre",
            "dicembre",
        ][date.month];
        let day = if date.day == 1 {
            "primo".into()
        } else {
            cardinal(date.day)?
        };
        Some(format!("{day} {month} {}", cardinal(date.year)?))
    }

    fn clock(&self, hour: u64, minute: u64) -> Option<String> {
        let hour = match hour {
            0 => "mezzanotte".into(),
            1 => "una".into(),
            _ => cardinal(hour)?,
        };
        if minute == 0 {
            Some(format!("{hour} in punto"))
        } else {
            Some(format!("{hour} e {}", cardinal(minute)?))
        }
    }
}
