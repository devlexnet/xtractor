//! The user's own languages that this Mac's engine does not read, so Settings can say so: on macOS
//! 14 and 15 a Norwegian would otherwise only see å and ø come out wrong (SPEC: Languages).

use std::sync::OnceLock;

use serde::Serialize;

use crate::extraction;

/// What the engine learned to read in macOS 26 (ADR 0002).
const SINCE_26: &[&str] = &["no", "da", "sv", "nl", "pl", "cs", "ro", "tr", "id", "ms"];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Unread {
    /// The languages' names in English.
    names: Vec<String>,
    /// A newer macOS reads all of them.
    newer_macos_reads: bool,
}

impl Unread {
    /// How much taller a window must be to hold the line that names them.
    pub fn room(&self) -> f64 {
        if self.names.is_empty() {
            0.0
        } else {
            42.0
        }
    }
}

/// Found once: neither the engine nor the order of languages changes while Xtractor runs.
pub fn unread() -> Unread {
    static UNREAD: OnceLock<Unread> = OnceLock::new();
    UNREAD
        .get_or_init(|| {
            let codes = unread_of(&preferred(), &extraction::languages());
            Unread {
                newer_macos_reads: !codes.is_empty() && codes.iter().all(|code| SINCE_26.contains(&code.as_str())),
                names: codes.iter().map(|code| name(code)).collect(),
            }
        })
        .clone()
}

/// The languages in `preferred` that are not in `reads`, without region or script. None when the
/// engine would not say what it reads.
fn unread_of(preferred: &[String], reads: &[String]) -> Vec<String> {
    if reads.is_empty() {
        return Vec::new();
    }
    let reads: Vec<String> = reads.iter().map(|language| base(language)).collect();
    let mut unread = Vec::new();
    for language in preferred.iter().map(|language| base(language)) {
        if !reads.contains(&language) && !unread.contains(&language) {
            unread.push(language);
        }
    }
    unread
}

/// `nb-NO` and `nn` are both `no`; `en-GB` is `en`.
fn base(language: &str) -> String {
    match language.split(['-', '_']).next().unwrap_or_default() {
        "nb" | "nn" => "no".into(),
        language => language.into(),
    }
}

/// The user's languages, in the order System Settings has them.
fn preferred() -> Vec<String> {
    objc2_foundation::NSLocale::preferredLanguages()
        .iter()
        .map(|language| language.to_string())
        .collect()
}

fn name(code: &str) -> String {
    use objc2_foundation::{NSLocale, NSString};
    NSLocale::localeWithLocaleIdentifier(&NSString::from_str("en"))
        .localizedStringForLanguageCode(&NSString::from_str(code))
        .map_or_else(|| code.to_string(), |name| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unread_of(preferred: &[&str], reads: &[&str]) -> Vec<String> {
        let owned = |all: &[&str]| all.iter().map(ToString::to_string).collect::<Vec<_>>();
        super::unread_of(&owned(preferred), &owned(reads))
    }

    #[test]
    fn names_what_the_engine_lacks() {
        assert_eq!(unread_of(&["nb-NO", "en-NO", "nn-NO"], &["en-US", "fr-FR"]), ["no"]);
        assert_eq!(name("no"), "Norwegian");
    }

    #[test]
    fn region_and_script_do_not_matter() {
        assert!(unread_of(&["en-GB", "zh-Hant-TW", "nb"], &["en-US", "zh-Hans", "no-NO"]).is_empty());
    }

    #[test]
    fn says_nothing_when_the_engine_does_not_say_what_it_reads() {
        assert!(unread_of(&["nb-NO"], &[]).is_empty());
    }
}
