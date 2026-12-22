//! Words whose `e` is known, loaded from `rules/lexicon.toml`.
//!
//! A plain Latin `e` can be pepet or taling and the spelling alone does not
//! say which. For common words and place names the answer is not in doubt,
//! so the lexicon records it and the result can be pasti, with the lexicon
//! named as the source of the decision. Words outside it stay perlu cek.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::latin::{EMark, Kind, Tok, Vowel, tokenize};
use crate::{EVowel, Script};

#[derive(Debug, Default, Deserialize)]
struct List {
    #[serde(default)]
    words: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct File {
    common: List,
    #[serde(default)]
    jawa: List,
    #[serde(default)]
    sunda: List,
    #[serde(default)]
    bali: List,
}

/// Known words of one script, keyed by the unaccented lowercase spelling.
#[derive(Debug, Default)]
pub(crate) struct Lexicon {
    words: HashMap<String, Vec<Option<EVowel>>>,
}

/// Lowercase with every accented `e` made plain, so `Dénpasar`, `denpasar`
/// and `DENPASAR` meet on one key.
pub(crate) fn key(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    key_into(word, &mut out);
    out
}

/// [`key`] into a buffer the caller reuses, so a lookup does not allocate.
fn key_into(word: &str, out: &mut String) {
    out.clear();
    out.extend(
        word.chars()
            .flat_map(char::to_lowercase)
            .filter(|c| !matches!(c, '\u{0300}' | '\u{0301}' | '\u{0302}' | '\u{030C}'))
            .map(|c| {
                if matches!(c, 'é' | 'è' | 'ê' | 'ě') {
                    'e'
                } else {
                    c
                }
            }),
    );
}

/// The `e` vowels of a tokenized word in order; `None` for a plain `e`.
fn marks(toks: &[Tok]) -> Vec<Option<EVowel>> {
    toks.iter()
        .filter_map(|t| match t.kind {
            Kind::Vowel(Vowel::E(mark)) => Some(match mark {
                EMark::Pepet => Some(EVowel::Pepet),
                EMark::Taling => Some(EVowel::Taling),
                EMark::Plain => None,
            }),
            _ => None,
        })
        .collect()
}

impl Lexicon {
    fn build(lists: &[&List], eu: bool) -> Self {
        let mut words = HashMap::new();
        for list in lists {
            for word in &list.words {
                words.insert(key(word), marks(&tokenize(word, eu)));
            }
        }
        Self { words }
    }

    /// Decisions for the plain `e` vowels of one word, as `(byte offset,
    /// vowel)`. Empty when the word is not listed or the entries disagree
    /// with the word's shape.
    pub(crate) fn decide(&self, input: &str, word: &[Tok], buf: &mut String) -> Vec<(usize, EVowel)> {
        let is_e = |t: &Tok| matches!(t.kind, Kind::Vowel(Vowel::E(_)));
        // Most words have no plain e; skip the lookup for them.
        let has_plain = word.iter().any(|t| t.kind == Kind::Vowel(Vowel::E(EMark::Plain)));
        let (Some(first), Some(last), true) = (word.first(), word.last(), has_plain) else {
            return Vec::new();
        };
        let Some(text) = input.get(first.start..last.end) else {
            return Vec::new();
        };
        key_into(text, buf);
        let Some(known) = self.words.get(buf.as_str()) else {
            return Vec::new();
        };
        if word.iter().filter(|t| is_e(t)).count() != known.len() {
            return Vec::new();
        }
        word.iter()
            .filter(|t| is_e(t))
            .zip(known)
            .filter(|(t, _)| t.kind == Kind::Vowel(Vowel::E(EMark::Plain)))
            .filter_map(|(t, e)| Some((t.start, (*e)?)))
            .collect()
    }

    #[cfg(test)]
    fn entries(&self) -> impl Iterator<Item = (&String, &Vec<Option<EVowel>>)> {
        self.words.iter()
    }
}

fn file() -> &'static File {
    static FILE: OnceLock<File> = OnceLock::new();
    // Compiled in and checked by the tests, like the script tables.
    FILE.get_or_init(|| {
        toml::from_str(include_str!("../rules/lexicon.toml")).expect("bundled lexicon.toml must parse")
    })
}

/// The lexicon for a script: the shared list plus the script's own words,
/// which win when both list the same word.
pub(crate) fn for_script(script: Script) -> &'static Lexicon {
    static JAWA: OnceLock<Lexicon> = OnceLock::new();
    static SUNDA: OnceLock<Lexicon> = OnceLock::new();
    static BALI: OnceLock<Lexicon> = OnceLock::new();
    let f = file();
    match script {
        Script::Jawa => JAWA.get_or_init(|| Lexicon::build(&[&f.common, &f.jawa], false)),
        Script::Sunda => SUNDA.get_or_init(|| Lexicon::build(&[&f.common, &f.sunda], true)),
        Script::Bali => BALI.get_or_init(|| Lexicon::build(&[&f.common, &f.bali], false)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_marks_every_e() {
        for script in Script::ALL {
            for (word, marks) in for_script(script).entries() {
                assert!(!marks.is_empty(), "{script:?} {word}: no e to decide");
                assert!(marks.iter().all(Option::is_some), "{script:?} {word}: plain e");
            }
        }
    }

    #[test]
    fn no_word_is_listed_twice_within_a_list() {
        let f = file();
        for list in [&f.common, &f.jawa, &f.sunda, &f.bali] {
            let mut seen = std::collections::HashSet::new();
            for w in &list.words {
                assert!(seen.insert(key(w)), "{w} listed twice");
            }
        }
    }

    #[test]
    fn keys_ignore_case_and_accents() {
        assert_eq!(key("Dénpasar"), "denpasar");
        assert_eq!(key("DE\u{0301}NPASAR"), "denpasar");
        assert_eq!(key("sêkolah"), "sekolah");
    }

    #[test]
    fn a_listed_word_decides_only_its_plain_e() {
        let lex = for_script(Script::Bali);
        let input = "Dénpasar";
        let toks = tokenize(input, false);
        let mut buf = String::new();
        assert!(lex.decide(input, &toks, &mut buf).is_empty(), "already marked");
        let input = "denpasar";
        assert_eq!(
            lex.decide(input, &tokenize(input, false), &mut buf),
            vec![(1, EVowel::Taling)]
        );
    }
}
