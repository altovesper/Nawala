//! Checker for aksara text: storage order, sign combinations, numbers and
//! normalization. Character classes come from the script tables, so one pass
//! serves every script; only the codes and names differ.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use icu_normalizer::ComposingNormalizerBorrowed;

use crate::rules::{Rules, for_script};
use crate::{Finding, Fix, Script};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Base,
    Nukta,
    Medial,
    Vowel,
    Final,
    Virama,
    Digit,
    Space,
    Other,
}

impl Class {
    fn is_mark(self) -> bool {
        matches!(
            self,
            Self::Nukta | Self::Medial | Self::Vowel | Self::Final | Self::Virama
        )
    }
}

fn single(s: &str) -> Option<char> {
    let mut it = s.chars();
    let c = it.next()?;
    it.next().is_none().then_some(c)
}

/// What the checker needs to know about one script, built once from its rules.
#[derive(Debug)]
struct Table {
    classes: HashMap<char, Class>,
    letters: Vec<(u32, u32)>,
    /// Vowel signs shown left of the base but stored after it.
    prebase: Vec<char>,
    /// First and second part of a two-part vowel (taling + tarung).
    taling: Option<char>,
    tarung: Option<char>,
    pepet: char,
    /// A medial that carries its own pepet (keret).
    keret: Option<char>,
    /// The medial r, when it is one sign (cakra) rather than virama + ra.
    cakra: Option<char>,
    ra: Option<char>,
    la: Option<char>,
    r_pepet_letter: Option<char>,
    l_pepet_letter: Option<char>,
    wrap: Option<char>,
    /// A virama the guideline does not use (Sundanese stacking virama).
    foreign_virama: Option<char>,
    /// Replacement for a lone vowel sign, keyed by the sign.
    carried: HashMap<char, String>,
}

impl Table {
    fn new(rules: &Rules) -> Self {
        let mut classes = HashMap::new();
        let mut put = |s: &str, class: Class| {
            for c in s.chars() {
                classes.entry(c).or_insert(class);
            }
        };
        let virama = single(&rules.script.virama).unwrap_or('\0');
        put(&rules.script.virama, Class::Virama);
        put(&rules.script.nukta, Class::Nukta);
        for letter in rules.consonants.values() {
            put(letter, Class::Base);
        }
        put(&rules.independent.r_pepet, Class::Base);
        put(&rules.independent.l_pepet, Class::Base);
        let medial = |s: &str| single(s).filter(|&c| c != virama);
        let cakra = medial(&rules.medials.r);
        let keret = medial(&rules.medials.r_pepet);
        for m in [cakra, medial(&rules.medials.y), keret].into_iter().flatten() {
            put(m.encode_utf8(&mut [0; 4]), Class::Medial);
        }
        let v = &rules.vowels;
        for sign in [
            &v.i,
            &v.u,
            &v.e_pepet,
            &v.e_taling,
            &v.o,
            &v.eu,
            &rules.check.other_vowels,
        ] {
            put(sign, Class::Vowel);
        }
        for sign in rules.finals.values() {
            put(sign, Class::Final);
        }
        put(&rules.check.other_finals, Class::Final);
        for d in &rules.numerals.digits {
            put(d, Class::Digit);
        }
        put(&rules.numerals.wrap, Class::Other);
        for p in rules.punctuation.values() {
            put(p, Class::Other);
        }
        let mut o = v.o.chars();
        let (taling, tarung) = match (o.next(), o.next()) {
            (Some(a), Some(b)) => (Some(a), Some(b)),
            _ => (None, None),
        };
        let letter = |u: &str| rules.consonants.get(u).and_then(|l| single(l));
        let carrier = letter(&rules.script.vowel_carrier);
        let mut lone_vowels = HashMap::new();
        let signs = [
            (&v.i, "i"),
            (&v.u, "u"),
            (&v.e_pepet, "e"),
            (&v.e_taling, "é"),
            (&v.o, "o"),
            (&v.eu, "eu"),
        ];
        for (sign, latin) in signs {
            let Some(c) = single(sign) else { continue };
            if let Some(h) = carrier {
                lone_vowels.insert(c, format!("{h}{c}"));
            } else if let Some(letter) = rules.independent_vowels.get(latin) {
                lone_vowels.insert(c, letter.clone());
            }
        }
        put(&rules.check.foreign_virama, Class::Virama);
        for letter in rules.independent_vowels.values() {
            put(letter, Class::Base);
        }
        Self {
            classes,
            letters: rules.letter_ranges(),
            prebase: rules.check.prebase.chars().collect(),
            taling,
            tarung,
            pepet: single(&v.e_pepet).unwrap_or('\0'),
            keret,
            cakra,
            ra: letter("r"),
            la: letter("l"),
            r_pepet_letter: single(&rules.independent.r_pepet),
            l_pepet_letter: single(&rules.independent.l_pepet),
            wrap: single(&rules.numerals.wrap),
            foreign_virama: single(&rules.check.foreign_virama),
            carried: lone_vowels,
        }
    }

    fn class(&self, c: char) -> Class {
        if let Some(&class) = self.classes.get(&c) {
            return class;
        }
        let code = u32::from(c);
        if self.letters.iter().any(|&(a, b)| (a..=b).contains(&code)) {
            Class::Base
        } else if c == ' ' || c == '\u{200B}' {
            Class::Space
        } else {
            Class::Other
        }
    }
}

fn table(script: Script) -> &'static Table {
    static JAWA: OnceLock<Table> = OnceLock::new();
    static SUNDA: OnceLock<Table> = OnceLock::new();
    static BALI: OnceLock<Table> = OnceLock::new();
    let cell = match script {
        Script::Jawa => &JAWA,
        Script::Sunda => &SUNDA,
        Script::Bali => &BALI,
    };
    cell.get_or_init(|| Table::new(for_script(script)))
}

fn prefix(script: Script) -> &'static str {
    match script {
        Script::Jawa => "JW",
        Script::Sunda => "SD",
        Script::Bali => "BL",
    }
}

fn capitalized(s: &str) -> String {
    let mut it = s.chars();
    it.next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(it).collect())
}

struct Checker<'a> {
    input: &'a str,
    rules: &'static Rules,
    t: &'static Table,
    prefix: &'static str,
    chars: Vec<(usize, char, Class)>,
    out: Vec<Finding>,
}

impl Checker<'_> {
    fn at(&self, k: usize) -> usize {
        self.chars.get(k).map_or(self.input.len(), |&(i, _, _)| i)
    }

    fn ch(&self, k: usize) -> Option<char> {
        self.chars.get(k).map(|&(_, c, _)| c)
    }

    fn class(&self, k: usize) -> Option<Class> {
        self.chars.get(k).map(|&(_, _, class)| class)
    }

    fn span(&self, from: usize, to: usize) -> Range<usize> {
        self.at(from)..self.at(to)
    }

    fn name(&self, k: usize) -> String {
        self.ch(k).map_or_else(String::new, |c| self.rules.sign_name(c))
    }

    fn push(&mut self, kind: &str, number: u8, range: Range<usize>, message: String, fix: Option<Fix>) {
        let safe = fix.is_some();
        self.push_with(kind, number, range, message, fix, safe);
    }

    fn push_with(
        &mut self,
        kind: &str,
        number: u8,
        range: Range<usize>,
        message: String,
        fix: Option<Fix>,
        safe: bool,
    ) {
        self.out.push(Finding {
            code: format!("{}-{kind}-{number:02}", self.prefix),
            range,
            message,
            safe: safe && fix.is_some(),
            fix,
        });
    }

    fn marks_end(&self, mut k: usize) -> usize {
        while self.class(k).is_some_and(Class::is_mark) {
            k += 1;
        }
        k
    }

    fn is_prebase(&self, k: usize) -> bool {
        self.ch(k).is_some_and(|c| self.t.prebase.contains(&c))
    }

    fn run(&mut self) {
        let n = self.chars.len();
        let mut k = 0;
        let mut pending: Option<usize> = None;
        while k < n {
            match self.chars[k].2 {
                Class::Base => {
                    let mut end = self.marks_end(k + 1);
                    let detach = self.trailing_prebase(k + 1, end);
                    if detach {
                        end -= 1;
                    }
                    let typed_first = pending.take();
                    if let Some(p) = typed_first {
                        self.prebase_typed_first(p, k, end);
                    }
                    self.cluster(k, end, typed_first.is_some());
                    if end > k + 1 && self.class(end - 1) == Some(Class::Virama) {
                        self.after_virama(end);
                    }
                    if detach {
                        pending = Some(end);
                        k = end + 1;
                    } else {
                        k = end;
                    }
                }
                class if class.is_mark() => {
                    let end = self.marks_end(k);
                    if end == k + 1 && self.is_prebase(k) && self.class(end) == Some(Class::Base) {
                        pending = Some(k);
                    } else {
                        self.orphan(k, end);
                    }
                    k = end;
                }
                Class::Digit => {
                    let mut end = k + 1;
                    while self.class(end) == Some(Class::Digit) {
                        end += 1;
                    }
                    self.number(k, end);
                    k = end;
                }
                _ => k += 1,
            }
        }
    }

    /// A prebase vowel at the end of a cluster that already has a vowel,
    /// a final or a virama belongs to the next base, typed in visual order.
    fn trailing_prebase(&self, first: usize, end: usize) -> bool {
        end >= first + 2
            && self.is_prebase(end - 1)
            && self.class(end) == Some(Class::Base)
            && (first..end - 1).any(|m| {
                matches!(self.class(m), Some(Class::Vowel | Class::Final | Class::Virama))
                    || self.ch(m) == self.t.keret
            })
    }

    fn prebase_typed_first(&mut self, p: usize, base: usize, end: usize) {
        let mut j = base + 1;
        while j < end && matches!(self.class(j), Some(Class::Nukta | Class::Medial)) {
            j += 1;
        }
        let other_vowel =
            (j..end).any(|m| self.class(m) == Some(Class::Vowel) && self.ch(m) != self.t.tarung);
        let sign = self.ch(p).unwrap_or_default();
        let replacement = format!("{}{sign}", &self.input[self.span(base, j)]);
        let name = self.name(p);
        let message = format!(
            "{} diketik sebelum aksaranya. Di layar {name} memang tampil di kiri, tetapi urutan simpan \
             Unicode menaruhnya sesudah aksara dasar; urutan yang terbalik membuat teks tidak cocok \
             saat dicari dan bisa tampil rusak.",
            capitalized(&name)
        );
        let range = self.span(p, j);
        self.push_with(
            "ORD",
            2,
            range.clone(),
            message,
            Some(Fix { range, replacement }),
            !other_vowel,
        );
    }

    fn cluster(&mut self, k: usize, end: usize, typed_first: bool) {
        let range = self.span(k, end);
        let text = &self.input[range.clone()];
        let nfc = ComposingNormalizerBorrowed::new_nfc();
        if !nfc.is_normalized(text) {
            let replacement = nfc.normalize(text).into_owned();
            let decomposed_o = &self.rules.vowels.o_decomposed;
            let message = if !decomposed_o.is_empty() && text.contains(decomposed_o.as_str()) {
                format!(
                    "{} ditulis sebagai dua karakter, taling + tedung. Bentuk bakunya (NFC) adalah satu \
                     karakter U+1B40; bentuk terpisah tampil sama, tetapi gagal dicocokkan saat dicari \
                     dan bisa tampil berbeda di fon lain.",
                    capitalized(&self.rules.sign_name('\u{1B40}'))
                )
            } else {
                "Urutan atau bentuk tanda pada aksara ini belum dinormalkan (NFC). Teks yang tidak \
                 dinormalkan tampil sama, tetapi gagal dicocokkan saat dicari atau dibandingkan."
                    .to_owned()
            };
            self.push("NFC", 1, range.clone(), message, Some(Fix { range, replacement }));
            return;
        }
        let marks: Vec<usize> = (k + 1..end).collect();
        if marks.is_empty() {
            return;
        }
        if let Some(v) = marks.iter().position(|&m| self.class(m) == Some(Class::Virama)) {
            if self.ch(marks[v]) == self.t.foreign_virama {
                self.foreign_virama(marks[v]);
            }
            self.virama_with_signs(&marks, v);
            return;
        }
        if self.duplicate(&marks) || self.too_many(&marks) || self.lone_tarung(&marks, typed_first) {
            return;
        }
        if self.order(&marks) {
            return;
        }
        let after_virama = k > 0 && self.class(k - 1) == Some(Class::Virama);
        self.preferred_forms(k, &marks, after_virama);
    }

    fn foreign_virama(&mut self, m: usize) {
        let virama = self.rules.names.virama.clone();
        let message = format!(
            "{} tidak memakai tanda bertumpuk ini. Gugus konsonan ditulis dengan {virama} yang tampak.",
            self.rules.script.guideline
        );
        let range = self.span(m, m + 1);
        let fix = Fix {
            range: range.clone(),
            replacement: self.rules.script.virama.clone(),
        };
        self.push("PAS", 2, range, message, Some(fix));
    }

    fn virama_with_signs(&mut self, marks: &[usize], v: usize) {
        let virama = self.rules.names.virama.clone();
        let names = &self.rules.names;
        let (vowel, final_sign) = (names.vowel.clone(), names.final_sign.clone());
        let bad: Vec<usize> = marks
            .iter()
            .enumerate()
            .filter(|&(i, &m)| {
                i != v && (i > v || matches!(self.class(m), Some(Class::Vowel | Class::Final)))
            })
            .map(|(_, &m)| m)
            .collect();
        let Some(&first) = bad.first() else { return };
        let name = self.name(first);
        let message = format!(
            "{name} dan {virama} ada pada aksara yang sama. {} mematikan vokal aksara, jadi tidak bisa \
             digabung dengan {vowel} atau {final_sign}. Hapus salah satunya sesuai bacaan yang dimaksud.",
            capitalized(&virama)
        );
        let range = self.span(marks[0], marks[marks.len() - 1] + 1);
        self.push("SND", 3, range, message, None);
    }

    fn duplicate(&mut self, marks: &[usize]) -> bool {
        let Some(w) = marks.windows(2).find(|w| self.ch(w[0]) == self.ch(w[1])) else {
            return false;
        };
        let name = self.name(w[1]);
        let (kind, number) = if self.class(w[1]) == Some(Class::Final) {
            ("SND", 4)
        } else {
            ("SND", 2)
        };
        let message = format!(
            "{} ditulis dua kali pada aksara yang sama. Satu tanda sudah cukup; yang kedua tidak \
             mengubah bacaan dan bisa tampil bertumpuk.",
            capitalized(&name)
        );
        let range = self.span(w[1], w[1] + 1);
        let fix = Fix {
            range: range.clone(),
            replacement: String::new(),
        };
        self.push(kind, number, range, message, Some(fix));
        true
    }

    fn too_many(&mut self, marks: &[usize]) -> bool {
        let mut vowels = Vec::new();
        let mut finals = Vec::new();
        let has_taling = self.t.taling.is_some() && marks.iter().any(|&m| self.ch(m) == self.t.taling);
        for &m in marks {
            let c = self.ch(m);
            // Taling and tarung are one vowel; their order is ORD-01's job.
            let joins_taling = c == self.t.tarung && has_taling;
            if (self.class(m) == Some(Class::Vowel) && !joins_taling) || c == self.t.keret {
                vowels.push(m);
            }
            if self.class(m) == Some(Class::Final) {
                finals.push(m);
            }
        }
        let range = self.span(marks[0], marks[marks.len() - 1] + 1);
        let names = &self.rules.names;
        if vowels.len() > 1 {
            let message = format!(
                "Satu aksara memuat dua {} ({} dan {}). Satu suku kata hanya punya satu vokal; pilih \
                 salah satu sesuai bacaan yang dimaksud.",
                names.vowel,
                self.name(vowels[0]),
                self.name(vowels[1])
            );
            self.push("SND", 2, range, message, None);
            return true;
        }
        if finals.len() > 1 {
            let message = format!(
                "Satu aksara memuat dua {} ({} dan {}). Satu suku kata hanya bisa ditutup satu \
                 konsonan; pilih salah satu.",
                names.final_sign,
                self.name(finals[0]),
                self.name(finals[1])
            );
            self.push("SND", 4, range, message, None);
            return true;
        }
        false
    }

    fn lone_tarung(&mut self, marks: &[usize], typed_first: bool) -> bool {
        let (Some(taling), Some(tarung)) = (self.t.taling, self.t.tarung) else {
            return false;
        };
        if typed_first || marks.iter().any(|&m| self.ch(m) == Some(taling)) {
            return false;
        }
        let Some(&m) = marks.iter().find(|&&m| self.ch(m) == Some(tarung)) else {
            return false;
        };
        let message = format!(
            "{} hanya dipakai bersama {} untuk vokal o. Kemungkinan {} terlewat; tambahkan bila yang \
             dimaksud memang o.",
            capitalized(&self.rules.sign_name(tarung)),
            self.rules.sign_name(taling),
            self.rules.sign_name(taling)
        );
        let range = self.span(m, m + 1);
        let fix = Fix {
            range: range.clone(),
            replacement: format!("{taling}{tarung}"),
        };
        self.push_with("SND", 5, range, message, Some(fix), false);
        true
    }

    fn rank(&self, m: usize) -> u8 {
        match self.class(m) {
            Some(Class::Nukta) => 1,
            Some(Class::Medial) => 2,
            Some(Class::Vowel) if self.ch(m) == self.t.tarung => 4,
            Some(Class::Vowel) => 3,
            _ => 5,
        }
    }

    fn order(&mut self, marks: &[usize]) -> bool {
        let ranks: Vec<u8> = marks.iter().map(|&m| self.rank(m)).collect();
        if ranks.windows(2).all(|w| w[0] <= w[1]) {
            return false;
        }
        let mut sorted = marks.to_vec();
        sorted.sort_by_key(|&m| self.rank(m));
        let replacement: String = sorted.iter().filter_map(|&m| self.ch(m)).collect();
        let names = &self.rules.names;
        let mut steps = vec!["aksara dasar".to_owned()];
        steps.extend(names.nukta.clone());
        steps.push(names.medial.clone());
        steps.push(names.vowel.clone());
        let message = format!(
            "Urutan tanda pada aksara ini tidak sesuai urutan simpan Unicode: {}, lalu {}. Di layar \
             mungkin terlihat benar, tetapi urutan yang salah membuat teks gagal dicari dan tampil \
             rusak di sebagian fon.",
            steps.join(", "),
            names.final_sign
        );
        let range = self.span(marks[0], marks[marks.len() - 1] + 1);
        self.push("ORD", 1, range.clone(), message, Some(Fix { range, replacement }));
        true
    }

    /// Spellings the guideline prefers over an equivalent sign sequence.
    fn preferred_forms(&mut self, k: usize, marks: &[usize], after_virama: bool) {
        let t = self.t;
        let base = self.ch(k);
        let first = self.ch(marks[0]);
        if !after_virama && first == Some(t.pepet) {
            let swap = if base == t.ra {
                t.r_pepet_letter
            } else if base == t.la {
                t.l_pepet_letter
            } else {
                None
            };
            if let (Some(letter), Some(b)) = (swap, base) {
                let message = format!(
                    "Suku kata {} ditulis dengan {}, bukan {} + {} ({}).",
                    if Some(b) == t.ra { "rê" } else { "lê" },
                    self.rules.sign_name(letter),
                    self.rules.sign_name(b),
                    self.rules.sign_name(t.pepet),
                    self.rules.script.guideline
                );
                let range = self.span(k, marks[0] + 1);
                let fix = Fix {
                    range: range.clone(),
                    replacement: letter.to_string(),
                };
                self.push("SND", 6, range, message, Some(fix));
                return;
            }
        }
        let (Some(cakra), Some(keret)) = (t.cakra, t.keret) else {
            return;
        };
        if let Some(w) = marks
            .windows(2)
            .find(|w| self.ch(w[0]) == Some(cakra) && self.ch(w[1]) == Some(t.pepet))
        {
            let message = format!(
                "{} + {} ditulis sebagai satu tanda, {} ({}).",
                capitalized(&self.rules.sign_name(cakra)),
                self.rules.sign_name(t.pepet),
                self.rules.sign_name(keret),
                self.rules.script.guideline
            );
            let range = self.span(w[0], w[1] + 1);
            let fix = Fix {
                range: range.clone(),
                replacement: keret.to_string(),
            };
            self.push("SND", 6, range, message, Some(fix));
        }
    }

    /// A space after a virama breaks the stacked form in scripts that stack.
    fn after_virama(&mut self, end: usize) {
        let names = &self.rules.names;
        let (virama, cluster) = (names.virama.clone(), names.cluster.clone());
        if self.rules.check.stacking {
            let mut j = end;
            while self.class(j) == Some(Class::Space) {
                j += 1;
            }
            // An ordinary space is a word break the writer chose (spaced writing on
            // signs); only an invisible zero-width space is a mistake.
            let zero_width = (end..j).any(|s| self.ch(s) == Some('\u{200B}'));
            if j > end && zero_width && self.class(j) == Some(Class::Base) {
                let message = format!(
                    "Spasi lebar-nol di antara {virama} dan aksara berikutnya memutus {cluster} \
                     tanpa terlihat. Hapus spasinya supaya konsonan mati langsung diikuti {cluster}."
                );
                let range = self.span(end, j);
                let fix = Fix {
                    range: range.clone(),
                    replacement: String::new(),
                };
                self.push("PAS", 1, range, message, Some(fix));
            }
        }
    }

    fn orphan(&mut self, k: usize, end: usize) {
        let name = self.name(k);
        let names = &self.rules.names;
        let what = match self.class(k) {
            Some(Class::Vowel) => names.vowel.clone(),
            Some(Class::Final) => names.final_sign.clone(),
            Some(Class::Medial) => names.medial.clone(),
            Some(Class::Virama) => names.virama.clone(),
            _ => names.nukta.clone().unwrap_or_default(),
        };
        let carried = (end == k + 1)
            .then(|| self.ch(k).and_then(|c| self.t.carried.get(&c).cloned()))
            .flatten();
        let hint = if carried.is_some() {
            " Untuk vokal di awal kata, tulis aksara pembawa lebih dulu."
        } else {
            ""
        };
        let message = format!(
            "{} tidak menempel pada aksara dasar. Tanda {what} selalu ditulis sesudah aksara yang \
             diberinya, jadi di sini tidak bisa dibaca.{hint}",
            capitalized(&name)
        );
        let range = self.span(k, end);
        let fix = carried.map(|replacement| Fix {
            range: range.clone(),
            replacement,
        });
        self.push_with("SND", 1, range, message, fix, false);
    }

    fn number(&mut self, k: usize, end: usize) {
        let Some(wrap) = self.t.wrap else { return };
        let before = k > 0 && self.ch(k - 1) == Some(wrap);
        let after = self.ch(end) == Some(wrap);
        if before && after {
            return;
        }
        let digits = &self.input[self.span(k, end)];
        let mut replacement = String::new();
        if !before {
            replacement.push(wrap);
        }
        replacement.push_str(digits);
        if !after {
            replacement.push(wrap);
        }
        let name = self.rules.names.wrap.clone().unwrap_or_default();
        let message = format!("Angka harus diapit {name} di kedua sisi supaya tidak terbaca sebagai huruf.");
        let range = self.span(k, end);
        self.push("NUM", 1, range.clone(), message, Some(Fix { range, replacement }));
    }
}

pub(crate) fn check(input: &str, script: Script) -> Vec<Finding> {
    let t = table(script);
    let mut checker = Checker {
        input,
        rules: for_script(script),
        t,
        prefix: prefix(script),
        chars: input.char_indices().map(|(i, c)| (i, c, t.class(c))).collect(),
        out: Vec::new(),
    };
    checker.run();
    checker.out.sort_by_key(|f| (f.range.start, f.range.end));
    checker.out
}

pub(crate) fn apply_safe_fixes(input: &str, findings: &[Finding]) -> String {
    let mut fixes: Vec<&Fix> = findings
        .iter()
        .filter(|f| f.safe)
        .filter_map(|f| f.fix.as_ref())
        .filter(|f| {
            f.range.end <= input.len()
                && input.is_char_boundary(f.range.start)
                && input.is_char_boundary(f.range.end)
        })
        .collect();
    fixes.sort_by_key(|f| (f.range.start, f.range.end));
    let mut out = String::with_capacity(input.len());
    let mut at = 0;
    for fix in fixes {
        if fix.range.start < at {
            continue;
        }
        out.push_str(&input[at..fix.range.start]);
        out.push_str(&fix.replacement);
        at = fix.range.end;
    }
    out.push_str(&input[at..]);
    out
}

pub(crate) fn fix_all(input: &str, script: Script) -> String {
    let mut text = input.to_owned();
    // Each pass fixes at least one thing or stops; the bound guards against
    // two fixes undoing each other.
    for _ in 0..8 {
        let findings = check(&text, script);
        let next = apply_safe_fixes(&text, &findings);
        if next == text {
            break;
        }
        text = next;
    }
    text
}
