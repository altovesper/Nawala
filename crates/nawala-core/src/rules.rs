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
