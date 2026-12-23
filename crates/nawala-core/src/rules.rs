//! Script rules loaded from the bundled TOML tables.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::Script;

#[derive(Debug, Deserialize)]
pub(crate) struct Rules {
    pub script: Meta,
    pub consonants: BTreeMap<String, String>,
    /// Latin units written with another unit's letter (Balinese has no dha).
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
    #[serde(default)]
    pub rekan: Vec<Rekan>,
    pub vowels: Vowels,
    pub medials: Medials,
    pub finals: BTreeMap<String, String>,
    #[serde(default)]
    pub independent: Independent,
    /// Letters for a vowel with no consonant (Sundanese aksara swara), keyed
    /// by the Latin vowel. When empty, the vowel carrier is used instead.
    #[serde(default)]
    pub independent_vowels: BTreeMap<String, String>,
    pub numerals: Numerals,
    #[serde(default)]
    pub punctuation: BTreeMap<String, String>,
    pub names: Names,
    #[serde(default)]
    pub sign_names: BTreeMap<String, String>,
    pub check: Check,
}

/// Sign names used in checker messages.
#[derive(Debug, Deserialize)]
pub(crate) struct Names {
    pub virama: String,
    pub nukta: Option<String>,
    pub medial: String,
    pub vowel: String,
    pub final_sign: String,
    pub wrap: Option<String>,
    pub cluster: String,
}

/// Character classes for the checker beyond the transliteration tables.
#[derive(Debug, Deserialize)]
pub(crate) struct Check {
    /// Whether virama + consonant stacks into a subjoined form.
    pub stacking: bool,
    /// Code point ranges of letters, as `"A984-A9B2"`.
    pub letters: Vec<String>,
    /// Vowel signs drawn left of the base but stored after it.
    #[serde(default)]
    pub prebase: String,
    #[serde(default)]
    pub other_vowels: String,
    #[serde(default)]
    pub other_finals: String,
    /// A virama outside the guideline, reported with a fix to the real one.
    #[serde(default)]
    pub foreign_virama: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Meta {
    #[allow(dead_code)]
    pub id: String,
    #[allow(dead_code)]
    pub name: String,
    pub guideline: String,
    pub virama: String,
    /// Empty when the script has no nukta.
    #[serde(default)]
    pub nukta: String,
    /// Empty when lone vowels use independent letters.
    #[serde(default)]
    pub vowel_carrier: String,
    /// `"pepet"` when a plain Latin `e` is always pepet without asking. No
    /// script uses it now; Sundanese asks like the others.
    #[serde(default)]
    pub plain_e: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Rekan {
    pub latin: String,
    pub base: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Vowels {
    pub i: String,
    pub u: String,
    pub e_pepet: String,
    pub e_taling: String,
    pub o: String,
    #[serde(default)]
    pub eu: String,
    /// A decomposed spelling of `o` that is read but never written.
    #[serde(default)]
    pub o_decomposed: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Medials {
    pub r: String,
    pub y: String,
    #[serde(default)]
    pub l: String,
    #[serde(default)]
    pub r_pepet: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Independent {
    pub r_pepet: String,
    pub l_pepet: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Numerals {
    pub digits: Vec<String>,
    #[serde(default)]
    pub wrap: String,
}

impl Rules {
    /// The letter for a consonant unit, with the nukta for aksara rekan.
    pub fn letter(&self, unit: &str) -> Option<String> {
        if let Some(letter) = self.consonants.get(unit) {
            return Some(letter.clone());
        }
        if let Some(letter) = self.aliases.get(unit).and_then(|a| self.consonants.get(a)) {
            return Some(letter.clone());
        }
        let rekan = self.rekan.iter().find(|r| r.latin == unit)?;
        let base = self.consonants.get(&rekan.base)?;
        Some(format!("{base}{}", self.script.nukta))
    }

    /// Name of a sign for messages, falling back to its code point.
    pub fn sign_name(&self, c: char) -> String {
        self.sign_names
            .get(c.encode_utf8(&mut [0; 4]) as &str)
            .cloned()
            .unwrap_or_else(|| format!("U+{:04X}", u32::from(c)))
    }

    /// Letter ranges from `[check] letters`.
    pub fn letter_ranges(&self) -> Vec<(u32, u32)> {
        self.check
            .letters
            .iter()
            .filter_map(|r| {
                let (a, b) = r.split_once('-')?;
                Some((u32::from_str_radix(a, 16).ok()?, u32::from_str_radix(b, 16).ok()?))
            })
            .collect()
    }

    pub fn medial(&self, unit: &str) -> Option<&str> {
        let sign = match unit {
            "r" => &self.medials.r,
            "y" => &self.medials.y,
            "l" => &self.medials.l,
            _ => return None,
        };
        (!sign.is_empty()).then_some(sign.as_str())
    }
}

static JAWA: OnceLock<Rules> = OnceLock::new();
static SUNDA: OnceLock<Rules> = OnceLock::new();
static BALI: OnceLock<Rules> = OnceLock::new();

/// Rules for a script. The tables are compiled in and checked by the tests,
/// so a parse failure here is a build defect, not a runtime condition.
pub(crate) fn for_script(script: Script) -> &'static Rules {
    match script {
        Script::Jawa => JAWA.get_or_init(|| {
            toml::from_str(include_str!("../rules/jawa.toml")).expect("bundled jawa.toml must parse")
        }),
        Script::Sunda => SUNDA.get_or_init(|| {
            toml::from_str(include_str!("../rules/sunda.toml")).expect("bundled sunda.toml must parse")
        }),
        Script::Bali => BALI.get_or_init(|| {
            toml::from_str(include_str!("../rules/bali.toml")).expect("bundled bali.toml must parse")
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jawa_table_parses_and_has_twenty_letters() {
        let rules = for_script(Script::Jawa);
        assert_eq!(rules.consonants.len(), 20);
        assert_eq!(rules.numerals.digits.len(), 10);
        assert!(rules.letter("f").unwrap().ends_with('\u{A9B3}'));
    }

    #[test]
    fn sunda_table_parses_with_its_own_letters() {
        let rules = for_script(Script::Sunda);
        assert_eq!(rules.consonants.len(), 23);
        assert_eq!(rules.letter("f").as_deref(), Some("\u{1B96}"));
        assert_eq!(rules.letter("dh").as_deref(), Some("\u{1B93}"));
        assert_eq!(rules.independent_vowels.len(), 7);
        assert_eq!(rules.numerals.digits.len(), 10);
    }

    #[test]
    fn bali_table_parses_with_eighteen_letters() {
        let rules = for_script(Script::Bali);
        assert_eq!(rules.consonants.len(), 18);
        assert_eq!(rules.vowels.o, "\u{1B40}");
        assert!(rules.letter("f").unwrap().ends_with('\u{1B34}'));
        assert_eq!(rules.numerals.digits.len(), 10);
    }
}
