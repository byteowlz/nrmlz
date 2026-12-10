//! Only quantities with a known spelling and unambiguous dimensional/currency meaning.
use super::numbers::{apocope, cardinal};
use crate::romance::Number;

fn inflect(words: &str, value: u64, singular: &str, plural: &str, feminine: bool) -> String {
    let head = if feminine {
        feminine_head(words)
    } else {
        apocope(words)
    };
    let join = if value != 0 && value.is_multiple_of(1_000_000) {
        " de "
    } else {
        " "
    };
    format!("{head}{join}{}", if value == 1 { singular } else { plural })
}

pub(super) fn feminine_head(words: &str) -> String {
    // Millón is masculine. Change agreement only after the last scale noun.
    let end_of_scale = words
        .rfind("millón")
        .map(|i| i + "millón".len())
        .max(words.rfind("millones").map(|i| i + "millones".len()))
        .unwrap_or(0);
    let (scale, rest) = words.split_at(end_of_scale);
    let tail = rest
        .split(' ')
        .map(|word| match word {
            "uno" => "una".into(),
            "veintiuno" => "veintiuna".into(),
            w if w.ends_with("ientos") => format!("{}ientas", w.strip_suffix("ientos").unwrap()),
            w => w.into(),
        })
        .collect::<Vec<String>>()
        .join(" ");
    format!("{scale}{tail}")
}

pub(super) fn money(mark: &str, number: Number<'_>) -> Option<String> {
    let (one, many, cent, cents) = match mark {
        "€" | "EUR" => ("euro", "euros", "céntimo", "céntimos"),
        "MXN" => ("peso mexicano", "pesos mexicanos", "centavo", "centavos"),
        "ARS" => ("peso argentino", "pesos argentinos", "centavo", "centavos"),
        "USD" => (
            "dólar estadounidense",
            "dólares estadounidenses",
            "centavo",
            "centavos",
        ),
        _ => return None,
    };
    let minor = number.minor()?;
    let major = inflect(&cardinal(number.integer)?, number.integer, one, many, false);
    if minor == 0 {
        Some(major)
    } else {
        Some(format!(
            "{major} con {}",
            inflect(&cardinal(minor)?, minor, cent, cents, false)
        ))
    }
}

pub(super) fn quantity(unit: &str, number: Number<'_>) -> Option<String> {
    if unit == "%" {
        return Some(format!("{} por ciento", number.words));
    }
    let (one, many) = match unit {
        "km/h" => ("kilómetro por hora", "kilómetros por hora"),
        "km" => ("kilómetro", "kilómetros"),
        "m" => ("metro", "metros"),
        "cm" => ("centímetro", "centímetros"),
        "mm" => ("milímetro", "milímetros"),
        "kg" => ("kilogramo", "kilogramos"),
        "g" => ("gramo", "gramos"),
        "mg" => ("miligramo", "miligramos"),
        "µg" | "μg" | "mcg" => ("microgramo", "microgramos"),
        "mg/kg" => ("miligramo por kilogramo", "miligramos por kilogramo"),
        "µg/kg" | "μg/kg" | "mcg/kg" => ("microgramo por kilogramo", "microgramos por kilogramo"),
        "UI/kg" => (
            "unidad internacional por kilogramo",
            "unidades internacionales por kilogramo",
        ),
        "mg/dL" | "mg/dl" => ("miligramo por decilitro", "miligramos por decilitro"),
        "mmHg" => ("milímetro de mercurio", "milímetros de mercurio"),
        "UI" => ("unidad internacional", "unidades internacionales"),
        "l" | "L" => ("litro", "litros"),
        "ml" | "mL" => ("mililitro", "mililitros"),
        "h" => ("hora", "horas"),
        "min" => ("minuto", "minutos"),
        "s" => ("segundo", "segundos"),
        "°C" => ("grado Celsius", "grados Celsius"),
        "°F" => ("grado Fahrenheit", "grados Fahrenheit"),
        _ => return money(unit, number),
    };
    if number.leading_zeros {
        return None;
    }
    if number.fraction.is_some() {
        Some(format!("{} {many}", number.words))
    } else {
        Some(inflect(
            &number.words,
            number.integer,
            one,
            many,
            matches!(unit, "h" | "UI" | "UI/kg"),
        ))
    }
}
