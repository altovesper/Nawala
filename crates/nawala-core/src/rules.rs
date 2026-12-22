//! Script rules loaded from the bundled TOML tables.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::Script;

#[derive(Debug, Deserialize)]
pub(crate) struct Rules {
    pub script: Meta,
    pub consonants: BTreeMap<String, String>,
    pub rekan: Vec<Rekan>,
    pub vowels: Vowels,
    pub medials: Medials,
    pub finals: BTreeMap<String, String>,
    pub independent: Independent,
    pub numerals: Numerals,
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
}

#[derive(Debug, Deserialize)]
pub(crate) struct Meta {
    #[allow(dead_code)]
    pub id: String,
    #[allow(dead_code)]
    pub name: String,
    pub guideline: String,
    pub virama: String,
    pub nukta: String,
    pub vowel_carrier: String,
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
}

#[derive(Debug, Deserialize)]
pub(crate) struct Medials {
    pub r: String,
    pub y: String,
    pub r_pepet: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Independent {
    pub r_pepet: String,
    pub l_pepet: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Numerals {
    pub digits: Vec<String>,
    pub wrap: String,
}

impl Rules {
    /// The letter for a consonant unit, with cecak telu for aksara rekan.
    pub fn letter(&self, unit: &str) -> Option<String> {
        if let Some(letter) = self.consonants.get(unit) {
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
        match unit {
            "r" => Some(&self.medials.r),
            "y" => Some(&self.medials.y),
            _ => None,
        }
    }
}

static JAWA: OnceLock<Rules> = OnceLock::new();

/// Rules for a script. The tables are compiled in and checked by the tests,
/// so a parse failure here is a build defect, not a runtime condition.
pub(crate) fn for_script(script: Script) -> &'static Rules {
    match script {
        Script::Jawa => JAWA.get_or_init(|| {
            toml::from_str(include_str!("../rules/jawa.toml")).expect("bundled jawa.toml must parse")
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
}
