//! The language a browser asks for in its `Accept-Language` header.
use super::{
    lang::Lang,
    loaded_languages::{normalize, registry},
};

/// How many languages of an `Accept-Language` header are looked at: a browser
/// sends a handful, and the header is a visitor's input.
const MAX_ACCEPTED: usize = 16;

/// The weight of an entry without `q`, in thousandths.
const FULL_QUALITY: u16 = 1000;

/// The weight `q=0.8` gives an `Accept-Language` entry, in thousandths: from
/// `0` to `1`, three decimals at most. `None` for anything else: the entry
/// is dropped, not guessed.
fn quality(params: &str) -> Option<u16> {
    let value = params.trim().strip_prefix("q=")?.trim();
    let (whole, decimals) = value.split_once('.').unwrap_or((value, ""));
    if decimals.len() > 3 || !decimals.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let thousandths: u16 = format!("{decimals:0<3}").parse().ok()?;
    match whole {
        "0" => Some(thousandths),
        "1" if thousandths == 0 => Some(FULL_QUALITY),
        _ => None,
    }
}

impl Lang {
    /// The language a browser asks for in its `Accept-Language` header
    /// (`nl-BE, fr;q=0.8, en;q=0.5`): the preferred one among those loaded.
    /// A regional variant nobody declares counts as its language (`fr-LU` is
    /// `fr`). `None` when none is loaded: the caller keeps its own language.
    ///
    /// The header is a visitor's input: it only ever picks a loaded language,
    /// and only its first few entries are read.
    #[must_use]
    pub fn from_accept_language(header: &str) -> Option<Lang> {
        Self::accepted(header, |_| true)
    }

    /// [`Lang::from_accept_language`], among `allowed` only: `de, fr;q=0.8`
    /// is French for a site in French and English.
    #[must_use]
    pub fn from_accept_language_among(header: &str, allowed: &[Lang]) -> Option<Lang> {
        Self::accepted(header, |lang| allowed.contains(&lang))
    }

    fn accepted(header: &str, allowed: impl Fn(Lang) -> bool) -> Option<Lang> {
        let registry = registry();
        let mut wanted: Vec<(u16, usize)> = header
            .split(',')
            .take(MAX_ACCEPTED)
            .filter_map(|entry| {
                let (tag, quality) = match entry.split_once(';') {
                    Some((tag, params)) => (tag, quality(params)?),
                    None => (entry, FULL_QUALITY),
                };
                if quality == 0 {
                    return None;
                }
                registry
                    .position(&normalize(tag))
                    .filter(|at| allowed(Lang::from_index(*at)))
                    .map(|at| (quality, at))
            })
            .collect();
        // Stable: at the same weight, the order of the header decides.
        wanted.sort_by_key(|(quality, _)| std::cmp::Reverse(*quality));
        wanted.first().map(|(_, at)| Lang::from_index(*at))
    }
}
