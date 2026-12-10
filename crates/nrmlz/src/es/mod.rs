//! Bounded regional Spanish text normalization. Pronunciation belongs to the downstream frontend.
mod morphology;
mod numbers;
mod quantities;

use crate::romance::{self, Date, Number, Rules};

/// Explicit Spanish writing conventions. The canonical tags match Phony's pronunciation tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    Es,
    Mx,
    Ar,
}

impl Locale {
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Es => "es-ES",
            Self::Mx => "es-MX",
            Self::Ar => "es-AR",
        }
    }
}

impl Rules for Locale {
    fn domain_locale(&self) -> romance::domain::Locale {
        use romance::domain::Locale as Domain;
        match self {
            Self::Es => Domain::EsEs,
            Self::Mx => Domain::EsMx,
            Self::Ar => Domain::EsAr,
        }
    }

    fn feminine_cardinal(&self, n: u64) -> Option<String> {
        Some(quantities::feminine_head(&numbers::cardinal(n)?))
    }
    fn cardinal(&self, n: u64) -> Option<String> {
        numbers::cardinal(n)
    }

    fn marked_ordinals<'a>(&self, text: &'a str) -> crate::pyre::R<std::borrow::Cow<'a, str>> {
        morphology::ordinals(text)
    }

    fn contextual_cardinal(&self, number: Number<'_>, after: &str) -> String {
        morphology::contextual_cardinal(&number, after).unwrap_or(number.words)
    }

    fn decimal(&self) -> (char, char, &'static str) {
        match self {
            Self::Mx => ('.', ',', "punto"),
            Self::Es | Self::Ar => (',', '.', "coma"),
        }
    }

    fn positive(&self) -> &'static str {
        "más"
    }

    fn money(&self, mark: &str, number: Number<'_>) -> Option<String> {
        quantities::money(mark, number)
    }

    fn quantity(&self, unit: &str, number: Number<'_>) -> Option<String> {
        quantities::quantity(unit, number)
    }

    fn clock(&self, hour: u64, minute: u64) -> Option<String> {
        let hours = match hour {
            1 => "una".into(),
            21 => "veintiuna".into(),
            _ => numbers::cardinal(hour)?,
        };
        if minute == 0 {
            Some(format!("{hours} en punto"))
        } else {
            Some(format!("{hours} y {}", numbers::cardinal(minute)?))
        }
    }

    fn date(&self, date: Date) -> Option<String> {
        let month = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ][date.month];
        Some(format!(
            "{} de {month} de {}",
            numbers::cardinal(date.day)?,
            numbers::cardinal(date.year)?
        ))
    }
}

/// Compile the shared Romance recognizer before the first Spanish normalization call.
pub fn warm_up() {
    romance::warm_up();
}
