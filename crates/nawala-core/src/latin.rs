//! Tokenizer for Latin input.

/// Consonant units, longest first so digraphs win over single letters.
const UNITS: &[&str] = &[
    "ng", "ny", "dh", "th", "kh", "gh", "sy", "b", "c", "d", "f", "g", "h", "j", "k", "l", "m", "n", "p",
    "r", "s", "t", "v", "w", "y", "z",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EMark {
    /// Plain `e`: pepet or taling, the writer has to decide.
    Plain,
    /// `ê`, `ě`: pepet.
    Pepet,
    /// `é`, `è`: taling.
    Taling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vowel {
    A,
    I,
    U,
    E(EMark),
    O,
    /// Sundanese `eu`, only when the script has a sign for it.
    Eu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Cons(&'static str),
    Vowel(Vowel),
    Space,
    Digit(u8),
    Punct(char),
    Other(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tok {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

impl Tok {
    pub fn is_letter(&self) -> bool {
        matches!(self.kind, Kind::Cons(_) | Kind::Vowel(_))
    }
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn vowel_of(c: char) -> Option<Vowel> {
    Some(match c {
        'a' => Vowel::A,
        'i' => Vowel::I,
        'u' => Vowel::U,
        'o' => Vowel::O,
        'e' => Vowel::E(EMark::Plain),
        'é' | 'è' => Vowel::E(EMark::Taling),
        'ê' | 'ě' => Vowel::E(EMark::Pepet),
        _ => return None,
    })
}

fn tok(kind: Kind, start: usize, end: usize) -> Tok {
    Tok { kind, start, end }
}

/// A combining accent after a plain e decides pepet or taling.
fn accent(chars: &[(usize, char)], k: usize, vowel: Vowel) -> (Vowel, usize) {
    if vowel != Vowel::E(EMark::Plain) {
        return (vowel, k + 1);
    }
    match chars.get(k + 1).map(|&(_, m)| m) {
        Some('\u{0301}' | '\u{0300}') => (Vowel::E(EMark::Taling), k + 2),
        Some('\u{0302}' | '\u{030C}') => (Vowel::E(EMark::Pepet), k + 2),
        _ => (vowel, k + 1),
    }
}

/// Splits Latin text into letters, digits and the rest. With `eu`, the pair
/// `eu` is one vowel (Sundanese) instead of `e` followed by `u`.
pub(crate) fn tokenize(input: &str, eu: bool) -> Vec<Tok> {
    let chars: Vec<(usize, char)> = input.char_indices().map(|(i, c)| (i, lower(c))).collect();
    let end_of = |k: usize| chars.get(k).map_or(input.len(), |&(i, _)| i);
    let mut toks = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        let (start, c) = chars[k];
        if eu && c == 'e' && chars.get(k + 1).is_some_and(|&(_, n)| n == 'u') {
            toks.push(tok(Kind::Vowel(Vowel::Eu), start, end_of(k + 2)));
            k += 2;
            continue;
        }
        if let Some(vowel) = vowel_of(c) {
            let (vowel, next) = accent(&chars, k, vowel);
            toks.push(tok(Kind::Vowel(vowel), start, end_of(next)));
            k = next;
            continue;
        }
        match c {
            'q' => {
                toks.push(tok(Kind::Cons("k"), start, end_of(k + 1)));
                k += 1;
            }
            'x' => {
                let end = end_of(k + 1);
                toks.push(tok(Kind::Cons("k"), start, end));
                toks.push(tok(Kind::Cons("s"), start, end));
                k += 1;
            }
            c if c.is_ascii_alphabetic() => {
                let second = chars.get(k + 1).map(|&(_, n)| n);
                let unit = UNITS
                    .iter()
                    .find(|u| {
                        let mut it = u.chars();
                        it.next() == Some(c) && it.next().is_none_or(|b| Some(b) == second)
                    })
                    .copied()
                    .unwrap_or("h");
                let len = unit.len();
                toks.push(tok(Kind::Cons(unit), start, end_of(k + len)));
                k += len;
            }
            c if c.is_ascii_digit() => {
                let digit = u8::try_from(u32::from(c) - u32::from('0')).unwrap_or(0);
                toks.push(tok(Kind::Digit(digit), start, end_of(k + 1)));
                k += 1;
            }
            c if c.is_whitespace() => {
                toks.push(tok(Kind::Space, start, end_of(k + 1)));
                k += 1;
            }
            ',' | '.' => {
                toks.push(tok(Kind::Punct(c), start, end_of(k + 1)));
                k += 1;
            }
            _ => {
                // Keep the original character, not its lowercase form.
                let original = input[start..].chars().next().unwrap_or(c);
                toks.push(tok(Kind::Other(original), start, end_of(k + 1)));
                k += 1;
            }
        }
    }
    toks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(s: &str) -> Vec<Kind> {
        tokenize(s, false).into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn digraphs_win_over_single_letters() {
        assert_eq!(
            units("nganyi"),
            vec![
                Kind::Cons("ng"),
                Kind::Vowel(Vowel::A),
                Kind::Cons("ny"),
                Kind::Vowel(Vowel::I)
            ]
        );
    }

    #[test]
    fn accents_decide_the_e() {
        assert_eq!(units("é")[0], Kind::Vowel(Vowel::E(EMark::Taling)));
        assert_eq!(units("e\u{0301}"), vec![Kind::Vowel(Vowel::E(EMark::Taling))]);
        assert_eq!(units("ê")[0], Kind::Vowel(Vowel::E(EMark::Pepet)));
        assert_eq!(units("e")[0], Kind::Vowel(Vowel::E(EMark::Plain)));
    }

    #[test]
    fn eu_is_one_vowel_only_when_asked() {
        assert_eq!(tokenize("geulis", true)[1].kind, Kind::Vowel(Vowel::Eu));
        assert_eq!(
            tokenize("geulis", false)[1].kind,
            Kind::Vowel(Vowel::E(EMark::Plain))
        );
    }

    #[test]
    fn x_becomes_k_and_s() {
        assert_eq!(units("x"), vec![Kind::Cons("k"), Kind::Cons("s")]);
    }
}
