//! Aksara to Latin.

use std::collections::HashMap;

use crate::rules::{Rules, for_script};
use crate::{Reading, Script, Segment};

fn single(s: &str) -> char {
    s.chars().next().unwrap_or('\0')
}

struct Table {
    letters: HashMap<char, String>,
    rekan: HashMap<char, String>,
    finals: HashMap<char, String>,
    digits: HashMap<char, char>,
    punctuation: HashMap<char, String>,
}

impl Table {
    fn new(rules: &Rules) -> Self {
        let letters: HashMap<char, String> = rules
            .consonants
            .iter()
            .map(|(latin, letter)| (single(letter), latin.clone()))
            .collect();
        let mut rekan = HashMap::new();
        for r in &rules.rekan {
            if let Some(letter) = rules.consonants.get(&r.base) {
                rekan.entry(single(letter)).or_insert_with(|| r.latin.clone());
            }
        }
        let finals = rules
            .finals
            .iter()
            .map(|(latin, sign)| (single(sign), latin.clone()))
            .collect();
        let digits = rules
            .numerals
            .digits
            .iter()
            .zip('0'..='9')
            .map(|(d, ascii)| (single(d), ascii))
            .collect();
        let punctuation = rules
            .punctuation
            .iter()
            .map(|(latin, mark)| (single(mark), latin.clone()))
            .collect();
        Self {
            letters,
            rekan,
            finals,
            digits,
            punctuation,
        }
    }
}

/// The single-character signs the reader looks for.
struct Signs {
    virama: char,
    nukta: char,
    wulu: char,
    suku: char,
    pepet: char,
    taling: char,
    tarung: char,
    cakra: char,
    pengkal: char,
    keret: char,
    pa_cerek: char,
    nga_lelet: char,
    wrap: char,
    carrier: String,
}

impl Signs {
    fn new(rules: &Rules) -> Self {
        Self {
            virama: single(&rules.script.virama),
            nukta: single(&rules.script.nukta),
            wulu: single(&rules.vowels.i),
            suku: single(&rules.vowels.u),
            pepet: single(&rules.vowels.e_pepet),
            taling: single(&rules.vowels.e_taling),
            tarung: rules.vowels.o.chars().nth(1).unwrap_or('\0'),
            cakra: single(&rules.medials.r),
            pengkal: single(&rules.medials.y),
            keret: single(&rules.medials.r_pepet),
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
    fn take(&mut self, sign: char) -> bool {
        let hit = self.peek() == Some(sign);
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
        let s = &self.signs;
        let (wulu, suku, pepet, taling, tarung, virama) =
            (s.wulu, s.suku, s.pepet, s.taling, s.tarung, s.virama);
        if self.take(wulu) {
            Some("i")
        } else if self.take(suku) {
            Some("u")
        } else if self.take(pepet) {
            Some("e")
        } else if self.take(taling) {
            Some(if self.take(tarung) { "o" } else { "é" })
        } else if self.take(virama) {
            None
        } else {
            Some("a")
        }
    }

    /// One consonant with its rekan mark, medial, vowel and final sign.
    fn syllable(&mut self, c: char, latin: &str, word_start: bool) {
        let mut unit = latin.to_owned();
        let (nukta, pengkal, cakra, keret) = (
            self.signs.nukta,
            self.signs.pengkal,
            self.signs.cakra,
            self.signs.keret,
        );
        if self.take(nukta)
            && let Some(r) = self.table.rekan.get(&c)
        {
            unit.clone_from(r);
        }
        let (medial, forced_pepet) = if self.take(pengkal) {
            ("y", false)
        } else if self.take(cakra) {
            ("r", false)
        } else if self.take(keret) {
            ("r", true)
        } else {
            ("", false)
        };
        let vowel = if forced_pepet { Some("e") } else { self.vowel() };
        // Ha only carries the vowel at the start of a word.
        let carrier = unit == self.signs.carrier && word_start && vowel.is_some() && medial.is_empty();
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
        } else if c == r.signs.pa_cerek || c == r.signs.nga_lelet {
            r.text.push_str(if c == r.signs.pa_cerek { "re" } else { "le" });
            r.final_sign();
            word_start = false;
        } else {
            word_start = true;
            if c == r.signs.wrap {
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
