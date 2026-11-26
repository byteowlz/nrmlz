//! Independently authored Spanish long-scale cardinals.

const SMALL: [&str; 30] = [
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];

/// Standalone masculine cardinal, bounded below one billón (10^12).
pub(super) fn cardinal(n: u64) -> Option<String> {
    if n >= 1_000_000_000_000 {
        return None;
    }
    Some(match n {
        0..=29 => SMALL[n as usize].into(),
        30..=99 => {
            let tens = [
                "",
                "",
                "",
                "treinta",
                "cuarenta",
                "cincuenta",
                "sesenta",
                "setenta",
                "ochenta",
                "noventa",
            ][n as usize / 10];
            if n.is_multiple_of(10) {
                tens.into()
            } else {
                format!("{tens} y {}", SMALL[n as usize % 10])
            }
        }
        100 => "cien".into(),
        101..=999 => {
            let h = [
                "",
                "ciento",
                "doscientos",
                "trescientos",
                "cuatrocientos",
                "quinientos",
                "seiscientos",
                "setecientos",
                "ochocientos",
                "novecientos",
            ][n as usize / 100];
            join(h.into(), n % 100)
        }
        1000..=999_999 => {
            let h = if n / 1000 == 1 {
                "mil".into()
            } else {
                format!("{} mil", apocope(&cardinal(n / 1000)?))
            };
            join(h, n % 1000)
        }
        _ => {
            let h = if n / 1_000_000 == 1 {
                "un millón".into()
            } else {
                format!("{} millones", apocope(&cardinal(n / 1_000_000)?))
            };
            join(h, n % 1_000_000)
        }
    })
}

fn join(head: String, rest: u64) -> String {
    if rest == 0 {
        head
    } else {
        format!("{head} {}", cardinal(rest).unwrap())
    }
}

pub(super) fn apocope(s: &str) -> String {
    if let Some(head) = s.strip_suffix("veintiuno") {
        format!("{head}veintiún")
    } else if let Some(head) = s.strip_suffix("uno") {
        format!("{head}un")
    } else {
        s.into()
    }
}
