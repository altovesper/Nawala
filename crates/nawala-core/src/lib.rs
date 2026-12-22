//! Transliteration core shared by the CLI, the web playground and the WASM build.
//!
//! Rules for each script live in `rules/*.toml`; the engine only knows
//! syllable structure, so a new script is mostly a new table.

use std::ops::Range;

use serde::Serialize;

mod check;
mod latin;
mod lexicon;
mod read;
mod rules;
mod transliterate;

/// Version of the core, reported by every front end.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Target script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Script {
    #[default]
    Jawa,
    Sunda,
    Bali,
}

impl Script {
    /// Every supported script, in the order front ends list them.
    pub const ALL: [Script; 3] = [Script::Jawa, Script::Sunda, Script::Bali];
}

/// How spaces between Latin words are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Spacing {
    /// Words run together, as the guidelines ask (scriptio continua).
    #[default]
    Continuous,
    /// Spaces are kept, for signs and readers new to the script.
    Keep,
}

/// The two ways to write an `e`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EVowel {
    /// ê as in "emas".
    Pepet,
    /// é as in "sate".
    Taling,
}

/// Options for [`transliterate`].
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub script: Script,
    pub spacing: Spacing,
    /// Decisions for plain `e`, keyed by the byte offset of the `e` in the input.
    pub e_choices: Vec<(usize, EVowel)>,
}

/// A span of Latin text and the aksara written for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub latin: Range<usize>,
    pub aksara: Range<usize>,
}

/// What kind of decision a [`Choice`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceKind {
    EVowel,
}

/// Who made a [`Choice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChoiceSource {
    /// Nothing decided it; the engine fell back to pepet.
    Default,
    /// The caller decided it through [`Options::e_choices`].
    Caller,
    /// The word is in the e lexicon (`rules/lexicon.toml`), which records
    /// how its `e` is pronounced.
    Lexicon,
}

/// A spot where the input does not decide the spelling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub latin: Range<usize>,
    pub kind: ChoiceKind,
    pub chosen: EVowel,
    pub source: ChoiceSource,
}

/// Whether the result needs a human look. A result is pasti when every
/// choice in it came from the lexicon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Pasti,
    PerluCek,
}

/// Result of [`transliterate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Transliteration {
    pub text: String,
    pub segments: Vec<Segment>,
    pub choices: Vec<Choice>,
    pub confidence: Confidence,
    /// The guideline the rules follow, shown with every result.
    pub guideline: String,
}

/// Result of [`read`]. Segments map Latin output back to the aksara input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reading {
    pub text: String,
    pub segments: Vec<Segment>,
}

/// A replacement for part of the checked text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fix {
    /// Byte range in the checked text.
    pub range: Range<usize>,
    pub replacement: String,
}

/// One problem found by [`check`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// Rule code such as `JW-ORD-01`: script, kind, number.
    pub code: String,
    /// Byte range in the checked text.
    pub range: Range<usize>,
    /// What is wrong and why, in Indonesian.
    pub message: String,
    pub fix: Option<Fix>,
    /// True when applying the fix cannot change what the text says.
    pub safe: bool,
}

/// Latin to aksara.
#[must_use]
pub fn transliterate(input: &str, options: &Options) -> Transliteration {
    transliterate::transliterate(input, options)
}

/// Aksara to Latin.
#[must_use]
pub fn read(input: &str, script: Script) -> Reading {
    read::read(input, script)
}

/// Checks aksara text against the storage order and spelling rules of a script.
#[must_use]
pub fn check(input: &str, script: Script) -> Vec<Finding> {
    check::check(input, script)
}

/// Applies the safe fixes in `findings` to `input`. Overlapping fixes are
/// skipped; run [`check`] again on the result to catch what they hid.
#[must_use]
pub fn apply_safe_fixes(input: &str, findings: &[Finding]) -> String {
    check::apply_safe_fixes(input, findings)
}

/// Checks and applies safe fixes until nothing safe is left to fix.
#[must_use]
pub fn fix_all(input: &str, script: Script) -> String {
    check::fix_all(input, script)
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_semver() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
