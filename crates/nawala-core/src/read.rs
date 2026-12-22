//! Aksara to Latin.

use std::collections::{BTreeMap, HashMap};

use crate::rules::{Rules, for_script};
use crate::{Reading, Script, Segment};

fn single(s: &str) -> Option<char> {
    let mut it = s.chars();
    let c = it.next()?;
    it.next().is_none().then_some(c)
}

fn reverse(map: &BTreeMap<String, String>) -> HashMap<char, String> {
    map.iter()
        .filter_map(|(latin, sign)| Some((single(sign)?, latin.clone())))
        .collect()
}

struct Table {
    letters: HashMap<char, String>,
    rekan: HashMap<char, String>,
    independent_vowels: HashMap<char, String>,
    finals: HashMap<char, String>,
    digits: HashMap<char, char>,
    punctuation: HashMap<char, String>,
}

impl Table {
    fn new(rules: &Rules) -> Self {
        let mut rekan = HashMap::new();
        for r in &rules.rekan {
            if let Some(letter) = rules.consonants.get(&r.base).and_then(|l| single(l)) {
                rekan.entry(letter).or_insert_with(|| r.latin.clone());
            }
        }
        let digits = rules
            .numerals
            .digits
            .iter()
            .zip('0'..='9')
            .filter_map(|(d, ascii)| Some((single(d)?, ascii)))
            .collect();
        Self {
            letters: reverse(&rules.consonants),
            rekan,
            independent_vowels: reverse(&rules.independent_vowels),
            finals: reverse(&rules.finals),
            digits,
            punctuation: reverse(&rules.punctuation),
        }
    }
}

/// The signs the reader looks for.
struct Signs {
    virama: Option<char>,
    nukta: Option<char>,
    /// Vowel signs with their Latin, longest sequence first.
    vowels: Vec<(Vec<char>, &'static str)>,
    /// Single-character medials: sign, Latin, and whether it carries a pepet.
    medials: Vec<(char, &'static str, bool)>,
    pa_cerek: Option<char>,
    nga_lelet: Option<char>,
    wrap: Option<char>,
    carrier: String,
}

impl Signs {
    fn new(rules: &Rules) -> Self {
        let v = &rules.vowels;
        let mut vowels: Vec<(Vec<char>, &'static str)> = [
            (&v.i, "i"),
            (&v.u, "u"),
            (&v.e_pepet, "e"),
            (&v.e_taling, "é"),
            (&v.o, "o"),
            (&v.o_decomposed, "o"),
            (&v.eu, "eu"),
        ]
        .into_iter()
        .filter(|(sign, _)| !sign.is_empty())
        .map(|(sign, latin)| (sign.chars().collect(), latin))
        .collect();
        vowels.sort_by_key(|(sign, _)| std::cmp::Reverse(sign.len()));
        let virama = single(&rules.script.virama);
        let m = &rules.medials;
        let medials = [
            (&m.y, "y", false),
            (&m.r, "r", false),
            (&m.r_pepet, "r", true),
            (&m.l, "l", false),
        ]
        .into_iter()
        .filter_map(|(sign, latin, pepet)| Some((single(sign)?, latin, pepet)))
        .filter(|&(c, _, _)| Some(c) != virama)
        .collect();
        Self {
            virama,
            nukta: single(&rules.script.nukta),
            vowels,
            medials,
            pa_cerek: single(&rules.independent.r_pepet),
            nga_lelet: single(&rules.independent.l_pepet),
            wrap: single(&rules.numerals.wrap),
            carrier: rules.script.vowel_carrier.clone(),
        }
    }
}

struct Reader<'a> {
    signs: Signs,
    table: Table,
    chars: &'a [(usize, char)],
    k: usize,
    text: String,
}

impl Reader<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.k).map(|&(_, c)| c)
    }

    /// Consumes the next char when it equals `sign`.
    fn take(&mut self, sign: Option<char>) -> bool {
        let hit = sign.is_some() && self.peek() == sign;
        if hit {
            self.k += 1;
        }
        hit
    }

    fn final_sign(&mut self) {
        if let Some(f) = self.peek().and_then(|f| self.table.finals.get(&f)).cloned() {
            self.text.push_str(&f);
            self.k += 1;
        }
    }

    fn vowel(&mut self) -> Option<&'static str> {
        let found = self.signs.vowels.iter().find(|(sign, _)| {
            sign.iter()
                .enumerate()
                .all(|(i, &c)| self.chars.get(self.k + i).is_some_and(|&(_, x)| x == c))
        });
        if let Some((sign, latin)) = found {
            self.k += sign.len();
            return Some(latin);
        }
        if self.take(self.signs.virama) {
            None
        } else {
            Some("a")
        }
    }

    /// One consonant with its rekan mark, medial, vowel and final sign.
    fn syllable(&mut self, c: char, latin: &str, word_start: bool) {
        let mut unit = latin.to_owned();
        if self.take(self.signs.nukta)
            && let Some(r) = self.table.rekan.get(&c)
        {
            unit.clone_from(r);
        }
        let medial = self
            .peek()
            .and_then(|p| self.signs.medials.iter().find(|&&(m, _, _)| m == p).copied());
        let (medial, forced_pepet) = match medial {
            Some((_, latin, pepet)) => {
                self.k += 1;
                (latin, pepet)
            }
            None => ("", false),
        };
        let vowel = if forced_pepet { Some("e") } else { self.vowel() };
        // A carrier letter only carries the vowel at the start of a word.
        let carrier = !self.signs.carrier.is_empty()
            && unit == self.signs.carrier
            && word_start
            && vowel.is_some()
            && medial.is_empty();
        if !carrier {
            self.text.push_str(&unit);
        }
        self.text.push_str(medial);
        if let Some(v) = vowel {
            self.text.push_str(v);
            self.final_sign();
        }
    }
}

pub(crate) fn read(input: &str, script: Script) -> Reading {
    let rules = for_script(script);
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut r = Reader {
        signs: Signs::new(rules),
        table: Table::new(rules),
        chars: &chars,
        k: 0,
        text: String::new(),
    };
    let end_of = |k: usize| chars.get(k).map_or(input.len(), |&(i, _)| i);
    let mut segments = Vec::new();
    let mut word_start = true;
    while r.k < chars.len() {
        let (start, c) = chars[r.k];
        let from = r.text.len();
        r.k += 1;
        if let Some(latin) = r.table.letters.get(&c).cloned() {
            r.syllable(c, &latin, word_start);
            word_start = false;
        } else if let Some(vowel) = r.table.independent_vowels.get(&c).cloned() {
            r.text.push_str(&vowel);
            r.final_sign();
            word_start = false;
        } else if Some(c) == r.signs.pa_cerek || Some(c) == r.signs.nga_lelet {
            r.text
                .push_str(if Some(c) == r.signs.pa_cerek { "re" } else { "le" });
            r.final_sign();
            word_start = false;
        } else {
            word_start = true;
            let is_digit = |k: usize| chars.get(k).is_some_and(|(_, d)| r.table.digits.contains_key(d));
            // The number wrap is dropped only next to a digit, since some
            // scripts use an ordinary character (the Sundanese bar) for it.
            let wraps_number = Some(c) == r.signs.wrap && ((r.k >= 2 && is_digit(r.k - 2)) || is_digit(r.k));
            if wraps_number {
                continue;
            } else if let Some(&d) = r.table.digits.get(&c) {
                r.text.push(d);
            } else if let Some(p) = r.table.punctuation.get(&c) {
                r.text.push_str(p);
            } else {
                r.text.push(c);
            }
        }
        if r.text.len() > from {
            segments.push(Segment {
                latin: from..r.text.len(),
                aksara: start..end_of(r.k),
            });
        }
    }
    Reading {
        text: r.text,
        segments,
    }
}
