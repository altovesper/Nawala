//! Latin to aksara.

use std::borrow::Cow;
use std::ops::Range;

use crate::latin::{EMark, Kind, Tok, Vowel, tokenize};
use crate::lexicon;
use crate::rules::{Rules, for_script};
use crate::{
    Choice, ChoiceKind, ChoiceSource, Confidence, EVowel, Options, Segment, Spacing, Transliteration,
};

/// One syllable as indices into the word's tokens.
#[derive(Debug, Default)]
struct Syllable {
    onset: Vec<usize>,
    vowel: Option<usize>,
    coda: Vec<usize>,
}

fn unit(tok: &Tok) -> &'static str {
    match tok.kind {
        Kind::Cons(u) => u,
        _ => "",
    }
}

fn is_medial(rules: &Rules, u: &str) -> bool {
    rules.medial(u).is_some()
}

fn takes_medial(rules: &Rules, u: &str) -> bool {
    !is_medial(rules, u) && !matches!(u, "w" | "h")
}

/// Splits one word into syllables by maximal onset, keeping a trailing
/// medial consonant (r, y, and l in Sundanese) in the onset when the
/// consonant before can carry it.
fn syllables(rules: &Rules, word: &[Tok]) -> Vec<Syllable> {
    let vowels: Vec<usize> = (0..word.len())
        .filter(|&i| matches!(word[i].kind, Kind::Vowel(_)))
        .collect();
    if vowels.is_empty() {
        return vec![Syllable {
            coda: (0..word.len()).collect(),
            ..Syllable::default()
        }];
    }
    let mut out = Vec::with_capacity(vowels.len());
    let mut onset: Vec<usize> = (0..vowels[0]).collect();
    for (n, &v) in vowels.iter().enumerate() {
        let next = vowels.get(n + 1).copied().unwrap_or(word.len());
        let between: Vec<usize> = (v + 1..next).collect();
        let mut syl = Syllable {
            onset: std::mem::take(&mut onset),
            vowel: Some(v),
            coda: Vec::new(),
        };
        if n + 1 == vowels.len() {
            syl.coda = between;
        } else {
            let len = between.len();
            // A nasal before r, y or l closes the syllable instead of
            // carrying a medial: "Pelabuhanratu" is han-ra-tu, not ha-nra-tu.
            // At the start of a word the cluster is still one onset (ngr-).
            let keep = if len >= 2
                && is_medial(rules, unit(&word[between[len - 1]]))
                && takes_medial(rules, unit(&word[between[len - 2]]))
                && !matches!(unit(&word[between[len - 2]]), "m" | "n" | "ng" | "ny")
            {
                2
            } else {
                len.min(1)
            };
            syl.coda = between[..len - keep].to_vec();
            onset = between[len - keep..].to_vec();
        }
        out.push(syl);
    }
    out
}

/// A word-final `y` after a consonant is the vowel i, as in loanwords and
/// names spelled the English way ("laundry", "Rudy", "Hendry"). Javanese,
/// Sundanese, Balinese and Indonesian words never end in consonant + y, so
/// this reads such words the way they are said instead of writing a dead
/// ya. The digraphs `ny` and `sy` at the end of a word ("Fany") split into
/// their first letter and i for the same reason.
fn final_y_as_i(word: &[Tok]) -> Cow<'_, [Tok]> {
    let [.., before, last] = word else {
        return Cow::Borrowed(word);
    };
    let before_is_consonant = matches!(before.kind, Kind::Cons(_));
    let applies = match last.kind {
        Kind::Cons("y") => before_is_consonant,
        Kind::Cons("ny" | "sy") => !before_is_consonant,
        _ => false,
    };
    if !applies {
        return Cow::Borrowed(word);
    }
    let last = *last;
    let mut out = word.to_vec();
    let n = out.len();
    match last.kind {
        Kind::Cons("y") => out[n - 1].kind = Kind::Vowel(Vowel::I),
        Kind::Cons(digraph) => {
            // Both letters are ASCII, so the split is one byte in.
            out[n - 1] = Tok {
                kind: Kind::Cons(if digraph == "ny" { "n" } else { "s" }),
                start: last.start,
                end: last.start + 1,
            };
            out.push(Tok {
                kind: Kind::Vowel(Vowel::I),
                start: last.start + 1,
                end: last.end,
            });
        }
        _ => {}
    }
    Cow::Owned(out)
}

struct Writer<'a> {
    rules: &'a Rules,
    options: &'a Options,
    input: &'a str,
    lexicon: &'a lexicon::Lexicon,
    /// Lexicon decisions for the word being written.
    known_e: Vec<(usize, EVowel)>,
    /// Reused buffer for lexicon keys.
    key: String,
    text: String,
    segments: Vec<Segment>,
    choices: Vec<Choice>,
}

impl Writer<'_> {
    fn letter(&mut self, u: &str) {
        if let Some(letter) = self.rules.letter(u) {
            self.text.push_str(&letter);
        }
    }

    fn dead(&mut self, u: &str) {
        self.letter(u);
        self.text.push_str(&self.rules.script.virama);
    }

    fn segment(&mut self, latin: Range<usize>, from: usize) {
        if self.text.len() > from {
            self.segments.push(Segment {
                latin,
                aksara: from..self.text.len(),
            });
        }
    }

    fn resolve_e(&mut self, tok: &Tok, mark: EMark) -> EVowel {
        let known = self
            .known_e
            .iter()
            .find(|(at, _)| *at == tok.start)
            .map(|&(_, e)| e);
        let (chosen, source) = match mark {
            EMark::Pepet => return EVowel::Pepet,
            EMark::Taling => return EVowel::Taling,
            // Sundanese spelling makes a plain e pepet; the lexicon only
            // matters there for the taling words written without an accent.
            EMark::Plain if self.rules.script.plain_e == "pepet" => match known {
                Some(EVowel::Taling) => (EVowel::Taling, ChoiceSource::Lexicon),
                _ => return EVowel::Pepet,
            },
            EMark::Plain => {
                let caller = self
                    .options
                    .e_choices
                    .iter()
                    .find(|(at, _)| *at == tok.start)
                    .map(|&(_, e)| e);
                match (caller, known) {
                    (Some(e), _) => (e, ChoiceSource::Caller),
                    (None, Some(e)) => (e, ChoiceSource::Lexicon),
                    (None, None) => (EVowel::Pepet, ChoiceSource::Default),
                }
            }
        };
        self.choices.push(Choice {
            latin: tok.start..tok.end,
            kind: ChoiceKind::EVowel,
            chosen,
            source,
        });
        chosen
    }

    fn word(&mut self, word: &[Tok]) {
        self.known_e = self.lexicon.decide(self.input, word, &mut self.key);
        let word = &*final_y_as_i(word);
        let mut previous: Option<Vowel> = None;
        for syl in syllables(self.rules, word) {
            let first = syl.onset.first().or(syl.vowel.as_ref()).or(syl.coda.first());
            let last = syl.coda.last().or(syl.vowel.as_ref()).or(syl.onset.last());
            let latin = match (first, last) {
                (Some(&a), Some(&b)) => word[a].start..word[b].end,
                _ => continue,
            };
            let from = self.text.len();
            let vowel = syl.vowel.map(|v| match word[v].kind {
                Kind::Vowel(Vowel::E(mark)) => {
                    let e = self.resolve_e(&word[v], mark);
                    (Vowel::E(EMark::Plain), Some(e))
                }
                Kind::Vowel(other) => (other, None),
                _ => (Vowel::A, None),
            });
            if let Some((v, e)) = vowel {
                self.onset(word, &syl.onset, v, e, previous);
                previous = Some(match (v, e) {
                    (Vowel::E(_), Some(EVowel::Taling)) => Vowel::E(EMark::Taling),
                    _ => v,
                });
            }
            for &c in &syl.coda {
                let u = unit(&word[c]);
                if let Some(sign) = self.rules.finals.get(u) {
                    self.text.push_str(sign);
                } else {
                    self.dead(u);
                }
            }
            self.segment(latin, from);
        }
    }

    /// Writes the onset and the vowel sign of one syllable.
    fn onset(&mut self, word: &[Tok], onset: &[usize], v: Vowel, e: Option<EVowel>, previous: Option<Vowel>) {
        let pepet = e == Some(EVowel::Pepet);
        let units: Vec<&'static str> = onset.iter().map(|&i| unit(&word[i])).collect();
        let (main, medial) = match units.as_slice() {
            [rest @ .., before, last] if is_medial(self.rules, last) && takes_medial(self.rules, before) => {
                let mut main = rest.to_vec();
                main.push(before);
                (main, Some(*last))
            }
            all => (all.to_vec(), None),
        };
        let Some((&head, dead)) = main.split_last() else {
            if let Some(letter) = self.independent_vowel(v, e) {
                self.text.push_str(&letter);
                return;
            }
            // No consonant: glide after i/é and u/o inside a word, ha elsewhere.
            let carrier = match previous {
                Some(Vowel::I | Vowel::E(EMark::Taling)) => "y",
                Some(Vowel::U | Vowel::O) => "w",
                _ => self.rules.script.vowel_carrier.as_str(),
            };
            let carrier = carrier.to_owned();
            self.letter(&carrier);
            self.vowel_sign(v, e);
            return;
        };
        for u in dead {
            self.dead(u);
        }
        if medial.is_none() && main.len() == 1 && pepet && matches!(head, "r" | "l") {
            let letter = if head == "r" {
                &self.rules.independent.r_pepet
            } else {
                &self.rules.independent.l_pepet
            };
            if !letter.is_empty() {
                self.text.push_str(letter);
                return;
            }
        }
        self.letter(head);
        match medial {
            Some("r") if pepet && !self.rules.medials.r_pepet.is_empty() => {
                self.text.push_str(&self.rules.medials.r_pepet);
                return;
            }
            Some(m) => {
                if let Some(sign) = self.rules.medial(m) {
                    self.text.push_str(sign);
                }
            }
            None => {}
        }
        self.vowel_sign(v, e);
    }

    /// The aksara swara for a vowel with no consonant, in scripts that have them.
    fn independent_vowel(&self, v: Vowel, e: Option<EVowel>) -> Option<String> {
        let key = match (v, e) {
            (Vowel::A, _) => "a",
            (Vowel::I, _) => "i",
            (Vowel::U, _) => "u",
            (Vowel::O, _) => "o",
            (Vowel::Eu, _) => "eu",
            (Vowel::E(_), Some(EVowel::Taling)) => "é",
            (Vowel::E(_), _) => "e",
        };
        self.rules.independent_vowels.get(key).cloned()
    }

    fn vowel_sign(&mut self, v: Vowel, e: Option<EVowel>) {
        let vowels = &self.rules.vowels;
        let sign = match (v, e) {
            (Vowel::I, _) => &vowels.i,
            (Vowel::U, _) => &vowels.u,
            (Vowel::O, _) => &vowels.o,
            (Vowel::Eu, _) => &vowels.eu,
            (Vowel::E(_), Some(EVowel::Taling)) => &vowels.e_taling,
            (Vowel::E(_), _) => &vowels.e_pepet,
            (Vowel::A, _) => return,
        };
        self.text.push_str(sign);
    }
}

pub(crate) fn transliterate(input: &str, options: &Options) -> Transliteration {
    let rules = for_script(options.script);
    let toks = tokenize(input, !rules.vowels.eu.is_empty());
    let mut w = Writer {
        rules,
        options,
        input,
        lexicon: lexicon::for_script(options.script),
        known_e: Vec::new(),
        key: String::new(),
        text: String::new(),
        segments: Vec::new(),
        choices: Vec::new(),
    };
    let mut i = 0;
    while i < toks.len() {
        let tok = toks[i];
        match tok.kind {
            Kind::Cons(_) | Kind::Vowel(_) => {
                let end = toks[i..]
                    .iter()
                    .position(|t| !t.is_letter())
                    .map_or(toks.len(), |n| i + n);
                w.word(&toks[i..end]);
                i = end;
            }
            Kind::Digit(_) => {
                let end = toks[i..]
                    .iter()
                    .position(|t| !matches!(t.kind, Kind::Digit(_)))
                    .map_or(toks.len(), |n| i + n);
                let from = w.text.len();
                w.text.push_str(&rules.numerals.wrap);
                for t in &toks[i..end] {
                    if let Kind::Digit(d) = t.kind {
                        w.text.push_str(&rules.numerals.digits[usize::from(d)]);
                    }
                }
                w.text.push_str(&rules.numerals.wrap);
                w.segment(tok.start..toks[end - 1].end, from);
                i = end;
            }
            Kind::Space => {
                if options.spacing == Spacing::Keep {
                    w.text.push(' ');
                }
                i += 1;
            }
            Kind::Punct(c) => {
                let from = w.text.len();
                match rules.punctuation.get(c.encode_utf8(&mut [0; 4])) {
                    Some(mark) => w.text.push_str(mark),
                    None => w.text.push(c),
                }
                w.segment(tok.start..tok.end, from);
                i += 1;
            }
            // A hyphen inside a word (kupu-kupu, oleh-oleh) is not
            // written: the guidelines spell reduplication out in full. With
            // spaces kept, it stays as it is.
            Kind::Other('-')
                if options.spacing == Spacing::Continuous
                    && i > 0
                    && toks[i - 1].is_letter()
                    && toks.get(i + 1).is_some_and(Tok::is_letter) =>
            {
                i += 1;
            }
            Kind::Other(c) => {
                w.text.push(c);
                i += 1;
            }
        }
    }
    let confidence = if w.choices.iter().all(|c| c.source == ChoiceSource::Lexicon) {
        Confidence::Pasti
    } else {
        Confidence::PerluCek
    };
    Transliteration {
        text: w.text,
        segments: w.segments,
        choices: w.choices,
        confidence,
        guideline: rules.script.guideline.clone(),
    }
}
