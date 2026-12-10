//! Explicit systolic/diastolic notation precedes rational fractions and generic units.
use super::{plain_number, sequence_component, units, Text, UNSIGNED};
use crate::dose_rate::{self, Denominator, WrittenUnit};
use crate::pyre::{re, LazyRe, Match, R};
use crate::vitals::{self, Pair};

static CUED: LazyRe = std::sync::LazyLock::new(|| {
    vitals::cued(
        r"blood[ -]pressure|B\.?P\.?",
        "is|was|at|of|reads?|reading|measured|recorded",
    )
});
static MMHG: LazyRe = std::sync::LazyLock::new(vitals::with_mmhg);
static DOSE_NUMBER: LazyRe =
    std::sync::LazyLock::new(|| crate::pyre::Re::new(&format!(r"^(?:{UNSIGNED})$")));
static MATH_CUE: LazyRe = re!(r"\b(fraction|ratio|divide|divided)\b", "i");

fn pressure(pair: Pair<'_>, unit: Option<&str>) -> Option<String> {
    let mut out = pair.render("over", |field| Some(sequence_component(field)))?;
    if let Some(unit) = unit {
        let (_, plural, _) = units::lookup(vitals::unit(unit)?)?;
        out.push(' ');
        out.push_str(plural);
    }
    Some(out)
}

fn labeled(m: &Match<'_>) -> Option<String> {
    let label = if m.g(1).replace('.', "").eq_ignore_ascii_case("BP") {
        "B P"
    } else {
        m.g(1)
    };
    let bridge = m.g(2).trim_end();
    Some(format!(
        "{label}{bridge} {}",
        pressure(Pair::parse(m.g(3))?, m.get(4))?
    ))
}

fn compound_amount(m: &Match<'_>, unit: WrittenUnit<'_>) -> Option<String> {
    let WrittenUnit {
        mass: unit,
        per: denominator,
        volume,
    } = unit;
    let (bound, number) = crate::comparison::split(m.g(1), crate::comparison::Language::English)?;
    let (sign, number) = dose_rate::sign(number);
    if !DOSE_NUMBER.is_match(number).ok()? {
        return None;
    }
    if denominator.is_volume()
        && number.starts_with('0')
        && number.as_bytes().get(1).is_some_and(|b| *b != b'.')
    {
        return None;
    }
    let (singular, plural, _) = units::lookup(unit)?;
    let mass = if units::is_one(number) {
        singular
    } else {
        plural
    };
    let denominator = match denominator {
        Denominator::KilogramMinute => "kilogram per minute",
        Denominator::KilogramHour => "kilogram per hour",
        Denominator::Milliliter if volume.is_some_and(|n| !units::is_one(n)) => "milliliters",
        Denominator::Milliliter => "milliliter",
        Denominator::Deciliter => "deciliter",
    };
    let sign = if sign == "−" { "-" } else { sign };
    let value = plain_number(&format!("{sign}{number}"));
    let count = volume.map_or_else(String::new, |n| format!("{} ", plain_number(n)));
    Some(crate::comparison::qualify(
        bound,
        format!("{value} {mass} per {count}{denominator}"),
    ))
}

pub(super) fn apply(t: &mut Text) -> R<()> {
    t.apply(&dose_rate::RATE, |m| {
        dose_rate::rate(m)
            .and_then(|unit| compound_amount(m, unit))
            .unwrap_or_else(|| m.all().into())
    })?;
    t.apply(&dose_rate::CONCENTRATION, |m| {
        dose_rate::concentration(m, '.')
            .and_then(|unit| compound_amount(m, unit))
            .unwrap_or_else(|| m.all().into())
    })?;
    t.apply(&CUED, |m| labeled(m).unwrap_or_else(|| m.all().into()))?;
    t.recognize(&MMHG, |m| {
        if MATH_CUE
            .is_match(crate::domain_context::before(m.before()))
            .ok()?
        {
            return None;
        }
        if let Some(pair) = Pair::parse(m.g(1)) {
            // Preserve the existing uncued 2–3 digit pair convention without relabeling
            // short fractions like 1/2 mmHg as a blood pressure measurement.
            if pair.0.len() > 1 && pair.1.len() > 1 {
                pressure(pair, Some("mmHg"))
            } else {
                None
            }
        } else {
            Some(m.all().into())
        }
    })
}
