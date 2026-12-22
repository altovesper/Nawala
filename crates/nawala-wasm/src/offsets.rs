//! Byte offset to UTF-16 offset conversion.

use std::ops::Range;

use crate::Span;

/// UTF-16 offset of every char boundary in a string, plus the end.
#[derive(Debug, Clone)]
pub struct Offsets {
    /// `(byte, utf16)` pairs in increasing order.
    marks: Vec<(usize, usize)>,
}

impl Offsets {
    #[must_use]
    pub fn new(s: &str) -> Self {
        let mut marks = Vec::with_capacity(s.len() + 1);
        let mut unit = 0;
        for (byte, c) in s.char_indices() {
            marks.push((byte, unit));
            unit += c.len_utf16();
        }
        marks.push((s.len(), unit));
        Self { marks }
    }

    /// UTF-16 offset of a byte offset. A byte inside a char maps to the
    /// start of that char.
    #[must_use]
    pub fn to_utf16(&self, byte: usize) -> usize {
        match self.marks.binary_search_by_key(&byte, |&(b, _)| b) {
            Ok(i) => self.marks[i].1,
            Err(i) => self.marks[i.saturating_sub(1)].1,
        }
    }

    /// Byte offset of a UTF-16 offset, if it falls on a char boundary.
    #[must_use]
    pub fn to_byte(&self, unit: usize) -> Option<usize> {
        self.marks
            .binary_search_by_key(&unit, |&(_, u)| u)
            .ok()
            .map(|i| self.marks[i].0)
    }

    #[must_use]
    pub fn span(&self, bytes: &Range<usize>) -> Span {
        Span {
            start: self.to_utf16(bytes.start),
            end: self.to_utf16(bytes.end),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Offsets;

    #[test]
    fn ascii_is_identity() {
        let o = Offsets::new("abc");
        assert_eq!(o.to_utf16(2), 2);
        assert_eq!(o.to_byte(3), Some(3));
    }

    #[test]
    fn multibyte_and_astral_chars() {
        // é is 2 bytes / 1 unit, ꦤ is 3 bytes / 1 unit, 𝄞 is 4 bytes / 2 units.
        let s = "é\u{A9A4}\u{1D11E}x";
        let o = Offsets::new(s);
        assert_eq!(o.to_utf16(0), 0);
        assert_eq!(o.to_utf16(2), 1);
        assert_eq!(o.to_utf16(5), 2);
        assert_eq!(o.to_utf16(9), 4);
        assert_eq!(o.to_utf16(s.len()), 5);
        assert_eq!(o.to_byte(4), Some(9));
        // The middle of a surrogate pair is not a boundary.
        assert_eq!(o.to_byte(3), None);
        // A byte inside a char rounds down.
        assert_eq!(o.to_utf16(3), 1);
    }

    #[test]
    fn matches_js_length_for_any_text() {
        for s in ["", "Toko Roti", "ꦱꦫꦶ", "émas 12"] {
            assert_eq!(Offsets::new(s).to_utf16(s.len()), s.encode_utf16().count());
        }
    }
}
