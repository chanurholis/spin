//! How titles are compared, for `sources.rs`: the desktop's `transfer/` without the
//! playlist import around it.

use unicode_normalization::UnicodeNormalization;

/// Letters and digits only, lower case, accents off.
pub fn norm(s: &str) -> String {
    s.replace('&', "and").nfkd().filter(|c| !('\u{300}'..='\u{36f}').contains(c) && c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Words that make a title another recording of the song.
pub const VARIANTS: &[&str] = &[
    "remix",
    "edit",
    "mix",
    "live",
    "karaoke",
    "instrumental",
    "cover",
    "sped up",
    "slowed",
    "acoustic",
    "version",
    "made famous",
    "originally performed",
    "in the style of",
    "tribute",
    "tv size",
];
