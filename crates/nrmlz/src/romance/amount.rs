//! Shared exact amount rendering; the locale supplies noun forms and agreement.
use super::Number;

pub(crate) type Noun = (&'static str, &'static str);

pub(crate) fn measure(
    number: Number<'_>,
    noun: Noun,
    integer: impl FnOnce(u64, Noun) -> Option<String>,
) -> Option<String> {
    if number.leading_zeros {
        return None;
    }
    if number.fraction.is_some() {
        Some(format!("{} {}", number.words, noun.1))
    } else {
        integer(number.integer, noun)
    }
}

pub(crate) fn money(
    number: Number<'_>,
    main: Noun,
    sub: Noun,
    join: &str,
    integer: impl Fn(u64, Noun) -> Option<String>,
) -> Option<String> {
    let minor = number.minor()?;
    let major = integer(number.integer, main)?;
    if minor == 0 {
        Some(major)
    } else {
        Some(format!("{major} {join} {}", integer(minor, sub)?))
    }
}

pub(crate) fn with_noun(n: u64, cardinal: &str, noun: Noun, scale_join: &str) -> String {
    let join = if n != 0 && n.is_multiple_of(1_000_000) {
        scale_join
    } else {
        " "
    };
    format!("{cardinal}{join}{}", if n == 1 { noun.0 } else { noun.1 })
}
