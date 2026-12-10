//! Written comparison operators on explicit quantities. No threshold or diagnosis is inferred.
#[derive(Clone, Copy)]
pub(crate) enum Language {
    German,
    English,
    Spanish,
    Italian,
    Portuguese,
}

impl Language {
    fn bounds(self) -> [&'static str; 4] {
        match self {
            Self::German => [
                "kleiner als",
                "kleiner gleich",
                "größer als",
                "größer gleich",
            ],
            Self::English => [
                "is less than",
                "is less than or equal to",
                "is greater than",
                "is greater than or equal to",
            ],
            Self::Spanish => [
                "menor que",
                "menor o igual que",
                "mayor que",
                "mayor o igual que",
            ],
            Self::Italian => [
                "minore di",
                "minore o uguale a",
                "maggiore di",
                "maggiore o uguale a",
            ],
            Self::Portuguese => [
                "menor que",
                "menor ou igual a",
                "maior que",
                "maior ou igual a",
            ],
        }
    }
}

/// The return value deliberately distinguishes an absent comparison from an invalid one.
pub(crate) fn split(written: &str, language: Language) -> Option<(&'static str, &str)> {
    let value = written.trim_start_matches(['<', '>', '=', '≤', '≥', ' ', '\t']);
    let sign = written[..written.len() - value.len()].trim_end();
    let [lt, le, gt, ge] = language.bounds();
    Some((
        match sign {
            "" => "",
            "<" => lt,
            "<=" | "≤" => le,
            ">" => gt,
            ">=" | "≥" => ge,
            _ => return None,
        },
        value,
    ))
}

pub(crate) fn qualify(comparison: &str, spoken: String) -> String {
    if comparison.is_empty() {
        spoken
    } else {
        format!("{comparison} {spoken}")
    }
}
