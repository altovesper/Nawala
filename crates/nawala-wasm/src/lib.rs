//! Browser bindings for the Nawala core.
//!
//! Rust works in UTF-8 byte offsets, JavaScript strings in UTF-16 code
//! units. Every range that crosses this boundary is converted here, so the
//! playground can call `input.slice(start, end)` without knowing about bytes.

use nawala_core::{ChoiceKind, Confidence, EVowel, Script, Spacing};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::{JsError, JsValue, wasm_bindgen};

mod offsets;

pub use offsets::Offsets;

/// Core version, so the playground can show which engine it runs.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    nawala_core::VERSION.to_owned()
}

/// Ids the bindings accept. Add `("sunda", Script::Sunda)` and
/// `("bali", Script::Bali)` here once the core has them; the playground
/// enables a script as soon as it shows up in [`scripts`].
const SCRIPTS: &[(&str, Script)] = &[("jawa", Script::Jawa)];

/// Scripts the core can write today.
#[wasm_bindgen]
#[must_use]
pub fn scripts() -> Vec<String> {
    SCRIPTS.iter().map(|(id, _)| (*id).to_owned()).collect()
}

/// Parses a script id coming from JavaScript.
///
/// # Errors
/// Returns a message in Indonesian when the script is unknown or not yet
/// supported by the core.
pub fn parse_script(id: &str) -> Result<Script, String> {
    SCRIPTS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|&(_, script)| script)
        .ok_or_else(|| format!("Aksara \"{id}\" belum tersedia di mesin ini."))
}

/// A UTF-16 range, `end` exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SegmentOut {
    pub latin: Span,
    pub aksara: Span,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChoiceOut {
    pub latin: Span,
    pub kind: &'static str,
    pub chosen: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TransliterationOut {
    pub text: String,
    pub segments: Vec<SegmentOut>,
    pub choices: Vec<ChoiceOut>,
    pub confidence: &'static str,
    pub guideline: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadingOut {
    pub text: String,
    pub segments: Vec<SegmentOut>,
}

/// A decision for one plain `e`, addressed by its UTF-16 offset in the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct EChoiceIn {
    pub at: usize,
    pub vowel: EVowelIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EVowelIn {
    Pepet,
    Taling,
}

/// Options as the playground sends them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct OptionsIn {
    pub script: Option<String>,
    /// `"continuous"` (default) or `"keep"`.
    pub spacing: Option<String>,
    pub e_choices: Vec<EChoiceIn>,
}

fn e_name(e: EVowel) -> &'static str {
    match e {
        EVowel::Pepet => "pepet",
        EVowel::Taling => "taling",
    }
}

/// Latin to aksara with UTF-16 ranges. Plain Rust, so it is tested natively.
///
/// # Errors
/// Returns a message when the script or spacing is not recognised.
pub fn transliterate_utf16(input: &str, options: &OptionsIn) -> Result<TransliterationOut, String> {
    let script = parse_script(options.script.as_deref().unwrap_or("jawa"))?;
    let spacing = match options.spacing.as_deref() {
        None | Some("continuous") => Spacing::Continuous,
        Some("keep") => Spacing::Keep,
        Some(other) => return Err(format!("Pengaturan spasi \"{other}\" tidak dikenal.")),
    };
    let latin = Offsets::new(input);
    let e_choices = options
        .e_choices
        .iter()
        .filter_map(|c| {
            let vowel = match c.vowel {
                EVowelIn::Pepet => EVowel::Pepet,
                EVowelIn::Taling => EVowel::Taling,
            };
            latin.to_byte(c.at).map(|at| (at, vowel))
        })
        .collect();
    let core = nawala_core::Options {
        script,
        spacing,
        e_choices,
    };
    let out = nawala_core::transliterate(input, &core);
    let aksara = Offsets::new(&out.text);
    Ok(TransliterationOut {
        segments: out
            .segments
            .iter()
            .map(|s| SegmentOut {
                latin: latin.span(&s.latin),
                aksara: aksara.span(&s.aksara),
            })
            .collect(),
        choices: out
            .choices
            .iter()
            .map(|c| ChoiceOut {
                latin: latin.span(&c.latin),
                kind: match c.kind {
                    ChoiceKind::EVowel => "e_vowel",
                },
                chosen: e_name(c.chosen),
            })
            .collect(),
        confidence: match out.confidence {
            Confidence::Pasti => "pasti",
            Confidence::PerluCek => "perlu_cek",
        },
        guideline: out.guideline,
        text: out.text,
    })
}

/// Aksara to Latin with UTF-16 ranges. `latin` is the output, `aksara` the input.
///
/// # Errors
/// Returns a message when the script is not recognised.
pub fn read_utf16(input: &str, script: &str) -> Result<ReadingOut, String> {
    let script = parse_script(script)?;
    let out = nawala_core::read(input, script);
    let aksara = Offsets::new(input);
    let latin = Offsets::new(&out.text);
    Ok(ReadingOut {
        segments: out
            .segments
            .iter()
            .map(|s| SegmentOut {
                latin: latin.span(&s.latin),
                aksara: aksara.span(&s.aksara),
            })
            .collect(),
        text: out.text,
    })
}

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}

/// Latin to aksara. `options` is `{ script?, spacing?, eChoices? }`.
///
/// # Errors
/// Throws when the options cannot be read or name an unsupported script.
#[wasm_bindgen]
pub fn transliterate(input: &str, options: JsValue) -> Result<JsValue, JsError> {
    let options: OptionsIn = if options.is_undefined() || options.is_null() {
        OptionsIn::default()
    } else {
        serde_wasm_bindgen::from_value(options).map_err(|e| JsError::new(&e.to_string()))?
    };
    let out = transliterate_utf16(input, &options).map_err(|e| JsError::new(&e))?;
    to_js(&out)
}

/// Aksara to Latin.
///
/// # Errors
/// Throws when the script is not supported.
#[wasm_bindgen]
pub fn read(input: &str, script: &str) -> Result<JsValue, JsError> {
    let out = read_utf16(input, script).map_err(|e| JsError::new(&e))?;
    to_js(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slice16(s: &str, span: Span) -> String {
        let units: Vec<u16> = s.encode_utf16().collect();
        String::from_utf16(&units[span.start..span.end]).unwrap()
    }

    #[test]
    fn only_jawa_is_listed_for_now() {
        assert_eq!(scripts(), vec!["jawa".to_owned()]);
        assert!(parse_script("sunda").is_err());
    }

    #[test]
    fn segments_slice_back_to_their_text() {
        let input = "Toko Roti Sari";
        let out = transliterate_utf16(input, &OptionsIn::default()).unwrap();
        assert_eq!(slice16(input, out.segments[0].latin), "To");
        let last = out.segments.last().unwrap();
        assert_eq!(last.aksara.end, out.text.encode_utf16().count());
        assert_eq!(slice16(input, last.latin), "ri");
    }

    #[test]
    fn e_choice_round_trips_through_utf16_offsets() {
        let plain = transliterate_utf16("sate kecap", &OptionsIn::default()).unwrap();
        assert_eq!(plain.confidence, "perlu_cek");
        let at = plain.choices[0].latin.start;
        let chosen = transliterate_utf16(
            "sate kecap",
            &OptionsIn {
                e_choices: vec![EChoiceIn {
                    at,
                    vowel: EVowelIn::Taling,
                }],
                ..OptionsIn::default()
            },
        )
        .unwrap();
        assert_eq!(chosen.choices[0].chosen, "taling");
        assert_ne!(plain.text, chosen.text);
    }

    #[test]
    fn ranges_after_accents_are_in_utf16_units() {
        // Each é is two bytes but one unit, so the plain e of "kecap" sits at 7.
        let input = "bébék kecap";
        let out = transliterate_utf16(input, &OptionsIn::default()).unwrap();
        assert_eq!(out.choices.len(), 1);
        let k = out.choices[0].latin;
        assert_eq!(k.start, 7);
        assert_eq!(slice16(input, k), "e");
        // Sending that unit offset back selects the same e.
        let taling = transliterate_utf16(
            input,
            &OptionsIn {
                e_choices: vec![EChoiceIn {
                    at: 7,
                    vowel: EVowelIn::Taling,
                }],
                ..OptionsIn::default()
            },
        )
        .unwrap();
        assert_eq!(taling.choices[0].chosen, "taling");
    }

    #[test]
    fn reading_maps_latin_back_to_aksara() {
        let written = transliterate_utf16("Sari", &OptionsIn::default()).unwrap();
        let read = read_utf16(&written.text, "jawa").unwrap();
        assert_eq!(read.text, "sari");
        for s in &read.segments {
            assert!(s.aksara.end <= written.text.encode_utf16().count());
            assert!(s.latin.end <= read.text.len());
        }
    }

    #[test]
    fn unknown_spacing_is_an_error() {
        let options = OptionsIn {
            spacing: Some("wide".into()),
            ..OptionsIn::default()
        };
        assert!(transliterate_utf16("a", &options).is_err());
    }
}
