//! Signboard layout: aksara above Latin, as a standalone SVG.
//!
//! The output follows the layout the Bali signboard regulation (Pergub Bali
//! 80/2018) asks for: the aksara line sits above the Latin line and is
//! clearly larger. Here the aksara is always 1.6 times the Latin size.
//!
//! Text is written as SVG `<text>` with a `font-family`; glyph shaping
//! (stacked pasangan, vowel signs) happens in the viewer or printer that
//! opens the file, and no font is embedded. Widths are therefore estimated
//! per character, on the generous side, so the text stays inside the safe
//! area with the Noto aksara fonts and Hanken Grotesk.
//!
//! The same input always gives byte-identical output.

use std::fmt::Write as _;
use std::str::FromStr;

use nawala_core::Script;

/// Aksara size relative to the Latin size.
pub const AKSARA_SCALE: f64 = 1.6;

const SURFACE: &str = "#FFFDF8";
const INK: &str = "#1E2433";
const LINE: &str = "#D9D1C0";
const LATIN_FONT: &str = "'Hanken Grotesk', sans-serif";

/// Most lines either text may be wrapped into.
const MAX_LINES: usize = 3;
/// Line pitch as a multiple of the font size. Aksara needs room for
/// stacked signs above the line and pasangan hanging well below it.
const AKSARA_PITCH: f64 = 1.8;
/// Aksara baseline below the top of its line, in ems.
const AKSARA_ASCENT: f64 = 1.0;
const LATIN_PITCH: f64 = 1.25;
/// Gap between the aksara block and the Latin block, in Latin font sizes.
const BLOCK_GAP: f64 = 0.6;

/// What the sign is for. Sets the default board size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignKind {
    Kantor,
    Sekolah,
    Toko,
    Jalan,
}

impl SignKind {
    /// Every kind, in the order shown in messages.
    pub const ALL: [Self; 4] = [Self::Kantor, Self::Sekolah, Self::Toko, Self::Jalan];

    /// The Indonesian word used in CSV files and messages.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Kantor => "kantor",
            Self::Sekolah => "sekolah",
            Self::Toko => "toko",
            Self::Jalan => "jalan",
        }
    }
}

/// Error for an unknown [`SignKind`] word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownKind(pub String);

impl std::fmt::Display for UnknownKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "jenis papan \"{}\" tidak dikenal; pakai kantor, sekolah, toko, atau jalan",
            self.0
        )
    }
}

impl std::error::Error for UnknownKind {}

impl FromStr for SignKind {
    type Err = UnknownKind;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let word = s.trim().to_lowercase();
        Self::ALL
            .into_iter()
            .find(|kind| kind.label() == word)
            .ok_or_else(|| UnknownKind(s.trim().to_owned()))
    }
}

/// Board size in millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub width_mm: f64,
    pub height_mm: f64,
}

impl Layout {
    /// A common board size for each kind of sign.
    #[must_use]
    pub fn for_kind(kind: SignKind) -> Self {
        let (width_mm, height_mm) = match kind {
            SignKind::Kantor | SignKind::Sekolah => (1500.0, 500.0),
            SignKind::Toko => (1200.0, 400.0),
            SignKind::Jalan => (900.0, 250.0),
        };
        Self { width_mm, height_mm }
    }
}

/// One signboard: the Latin name and its aksara.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign {
    pub latin: String,
    pub aksara: String,
    pub kind: SignKind,
    pub script: Script,
}

/// Font stack and BCP 47 tag for an aksara.
fn aksara_face(script: Script) -> (&'static str, &'static str) {
    match script {
        Script::Jawa => ("'Noto Sans Javanese', sans-serif", "jv-Java"),
        Script::Sunda => ("'Noto Sans Sundanese', sans-serif", "su-Sund"),
        Script::Bali => ("'Noto Sans Balinese', sans-serif", "ban-Bali"),
    }
}

/// Estimated advance of one character, in ems. Marks that sit on another
/// letter take no room; spacing marks take half a letter. Covers the
/// Javanese, Sundanese and Balinese blocks so new scripts need no change here.
fn advance(c: char, after_virama: bool) -> f64 {
    let u = u32::from(c);
    let nonspacing = matches!(
        u,
        0xA980..=0xA982
            | 0xA9B3
            | 0xA9B6..=0xA9B9
            | 0xA9BC..=0xA9BD
            | 0x1B00..=0x1B03
            | 0x1B34
            | 0x1B36..=0x1B3A
            | 0x1B3C
            | 0x1B42
            | 0x1B6B..=0x1B73
            | 0x1B80..=0x1B81
            | 0x1BA2..=0x1BA5
            | 0x1BA8..=0x1BA9
            | 0x1BAB..=0x1BAD
    );
    let spacing_mark = matches!(
        u,
        0xA983 | 0xA9B4..=0xA9B5 | 0xA9BA..=0xA9BB | 0xA9BE..=0xA9BF
            | 0x1B04 | 0x1B35 | 0x1B3B | 0x1B3D..=0x1B41 | 0x1B43
            | 0x1B82 | 0x1BA1 | 0x1BA6..=0x1BA7 | 0x1BAA
    );
    let aksara = matches!(u, 0xA980..=0xA9DF | 0x1B00..=0x1B7F | 0x1B80..=0x1BBF);
    if is_virama(c) || nonspacing {
        0.0
    } else if spacing_mark {
        0.5
    } else if c.is_whitespace() {
        0.3
    } else if aksara {
        // A letter after a virama is written below as a pasangan.
        if after_virama { 0.5 } else { 1.05 }
    } else if c.is_ascii_uppercase() || matches!(c, 'm' | 'w' | 'M' | 'W') {
        0.75
    } else {
        0.6
    }
}

fn is_virama(c: char) -> bool {
    matches!(u32::from(c), 0xA9C0 | 0x1B44 | 0x1BAB)
}

/// Estimated width of a run of text, in ems.
fn width(text: &str) -> f64 {
    let mut total = 0.0;
    let mut after_virama = false;
    for c in text.chars() {
        total += advance(c, after_virama);
        after_virama = is_virama(c);
    }
    total
}

/// Splits `words` into at most `lines` lines with the smallest widest line.
fn wrap(words: &[&str], lines: usize) -> Vec<String> {
    let n = words.len();
    if n == 0 {
        return Vec::new();
    }
    let widths: Vec<f64> = words.iter().map(|w| width(w)).collect();
    let space = width(" ");
    let span = |i: usize, j: usize| -> f64 {
        widths[i..j].iter().sum::<f64>() + space * f64::from(u32::try_from(j - i - 1).unwrap_or(u32::MAX))
    };
    // best[k][j]: smallest widest line for the first j words in k lines.
    let lines = lines.min(n);
    let mut best = vec![vec![f64::INFINITY; n + 1]; lines + 1];
    let mut cut = vec![vec![0usize; n + 1]; lines + 1];
    best[0][0] = 0.0;
    for k in 1..=lines {
        for j in 1..=n {
            for i in (k - 1)..j {
                let cost = best[k - 1][i].max(span(i, j));
                if cost < best[k][j] - 1e-9 {
                    best[k][j] = cost;
                    cut[k][j] = i;
                }
            }
        }
    }
    let mut k = (1..=lines)
        .min_by(|&a, &b| best[a][n].total_cmp(&best[b][n]).then(a.cmp(&b)))
        .unwrap_or(1);
    let mut out = Vec::with_capacity(k);
    let mut j = n;
    while k > 0 {
        let i = cut[k][j];
        out.push(words[i..j].join(" "));
        j = i;
        k -= 1;
    }
    out.reverse();
    out
}

fn widest(lines: &[String]) -> f64 {
    lines.iter().map(|l| width(l)).fold(0.0, f64::max)
}

fn count(lines: &[String]) -> f64 {
    f64::from(u32::try_from(lines.len()).unwrap_or(u32::MAX))
}

/// Text lines and the Latin font size that fits them.
struct Fit {
    aksara: Vec<String>,
    latin: Vec<String>,
    latin_size: f64,
}

fn fit(sign: &Sign, area_w: f64, area_h: f64) -> Fit {
    let aksara_words: Vec<&str> = sign.aksara.split_whitespace().collect();
    let latin_words: Vec<&str> = sign.latin.split_whitespace().collect();
    let mut best: Option<Fit> = None;
    for na in 1..=MAX_LINES {
        let aksara = wrap(&aksara_words, na);
        if aksara.len() < na && na > 1 {
            continue;
        }
        for nl in 1..=MAX_LINES {
            let latin = wrap(&latin_words, nl);
            if latin.len() < nl && nl > 1 {
                continue;
            }
            let height = count(&aksara) * AKSARA_SCALE * AKSARA_PITCH
                + count(&latin) * LATIN_PITCH
                + if aksara.is_empty() || latin.is_empty() {
                    0.0
                } else {
                    BLOCK_GAP
                };
            let mut size = area_h / height.max(f64::EPSILON);
            let wa = widest(&aksara) * AKSARA_SCALE;
            if wa > 0.0 {
                size = size.min(area_w / wa);
            }
            let wl = widest(&latin);
            if wl > 0.0 {
                size = size.min(area_w / wl);
            }
            // Prefer fewer lines unless more lines give clearly larger text.
            if best.as_ref().is_none_or(|b| size > b.latin_size * 1.05) {
                best = Some(Fit {
                    aksara: aksara.clone(),
                    latin,
                    latin_size: size,
                });
            }
        }
    }
    best.unwrap_or(Fit {
        aksara: Vec::new(),
        latin: Vec::new(),
        latin_size: 0.0,
    })
}

/// Escapes text for XML content and attribute values.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Control characters are not allowed in XML 1.0.
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

/// A number with at most one decimal and no trailing `.0`.
fn num(v: f64) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map_or(s.clone(), str::to_owned)
}

/// Renders the sign as a standalone SVG document sized in millimetres.
#[must_use]
pub fn render(sign: &Sign, layout: &Layout) -> String {
    let w = layout.width_mm.max(1.0);
    let h = layout.height_mm.max(1.0);
    let short = w.min(h);
    let margin = (short * 0.12).max(8.0);
    let border = (short * 0.004).max(0.5);
    let inset = margin * 0.4;
    let fit = fit(sign, w - 2.0 * margin, h - 2.0 * margin);
    // Half-millimetre steps keep both sizes exact at one decimal, so the
    // aksara is never rounded below 1.6 times the Latin.
    let latin_size = (fit.latin_size * 2.0).floor() / 2.0;
    let aksara_size = latin_size * AKSARA_SCALE;
    let (aksara_font, lang) = aksara_face(sign.script);

    let gap = if fit.aksara.is_empty() || fit.latin.is_empty() {
        0.0
    } else {
        BLOCK_GAP * latin_size
    };
    let aksara_block = count(&fit.aksara) * aksara_size * AKSARA_PITCH;
    let latin_block = count(&fit.latin) * latin_size * LATIN_PITCH;
    let top = (h - (aksara_block + gap + latin_block)) / 2.0;
    let cx = w / 2.0;

    let latin_title = escape(&sign.latin);
    let mut svg = String::new();
    let _ = writeln!(svg, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="0 0 {} {}" role="img" aria-label="Papan {}: {latin_title}" data-jenis="{}">"#,
        num(w),
        num(h),
        num(w),
        num(h),
        sign.kind.label(),
        sign.kind.label(),
    );
    let _ = writeln!(svg, "<title>{latin_title}</title>");
    let _ = writeln!(
        svg,
        r#"<rect width="{}" height="{}" fill="{SURFACE}"/>"#,
        num(w),
        num(h)
    );
    let _ = writeln!(
        svg,
        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="{LINE}" stroke-width="{}"/>"#,
        num(inset),
        num(inset),
        num(w - 2.0 * inset),
        num(h - 2.0 * inset),
        num(border),
    );
    let _ = writeln!(svg, r#"<g fill="{INK}" text-anchor="middle">"#);
    let mut y = top;
    for line in &fit.aksara {
        let baseline = y + aksara_size * AKSARA_ASCENT;
        let _ = writeln!(
            svg,
            r#"<text x="{}" y="{}" font-family="{aksara_font}" font-size="{}" xml:lang="{lang}">{}</text>"#,
            num(cx),
            num(baseline),
            num(aksara_size),
            escape(line),
        );
        y += aksara_size * AKSARA_PITCH;
    }
    y += gap;
    for line in &fit.latin {
        let baseline = y + latin_size * (LATIN_PITCH * 0.5 + 0.35);
        let _ = writeln!(
            svg,
            r#"<text x="{}" y="{}" font-family="{LATIN_FONT}" font-size="{}" font-weight="600" xml:lang="id">{}</text>"#,
            num(cx),
            num(baseline),
            num(latin_size),
            escape(line),
        );
        y += latin_size * LATIN_PITCH;
    }
    let _ = writeln!(svg, "</g>");
    let _ = writeln!(svg, "</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_parse_case_insensitively() {
        assert_eq!(" Kantor ".parse(), Ok(SignKind::Kantor));
        assert_eq!("JALAN".parse(), Ok(SignKind::Jalan));
        assert!("gudang".parse::<SignKind>().is_err());
    }

    #[test]
    fn escape_covers_markup() {
        assert_eq!(
            escape(r#"A&B <"c"> 'd'"#),
            "A&amp;B &lt;&quot;c&quot;&gt; &apos;d&apos;"
        );
        assert_eq!(escape("a\u{0}b"), "ab");
    }

    #[test]
    fn marks_take_no_width() {
        // ka + wulu is one letter wide.
        assert!((width("\u{A98F}\u{A9B6}") - width("\u{A98F}")).abs() < 1e-9);
    }

    #[test]
    fn wrap_balances_lines() {
        let words = ["Toko", "Kelontong", "Sumber", "Rejeki"];
        let lines = wrap(&words, 2);
        assert_eq!(lines, ["Toko Kelontong", "Sumber Rejeki"]);
    }

    #[test]
    fn num_trims_zero_decimal() {
        assert_eq!(num(12.0), "12");
        assert_eq!(num(12.34), "12.3");
    }
}
