//! The only place that talks to `nawala_core`.
//!
//! Handlers work with database types; this module turns them into core
//! options and back. When the core gains Sunda, Bali and `check()`, only this
//! file changes.

use std::ops::Range;

use nawala_core::{ChoiceKind, Confidence, EVowel, Options, Spacing};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{AmbiguityKind, FindingSeverity, Script, SignConfidence};

/// Rule file per script, hashed into `rule_sets.checksum`.
const JAWA_RULES: &str = include_str!("../../nawala-core/rules/jawa.toml");

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EngineError {
    #[error("script {0:?} is not supported by this core yet")]
    Unsupported(Script),
}

impl EngineError {
    /// Message for the API error body.
    #[must_use]
    pub fn pesan(&self) -> String {
        match self {
            Self::Unsupported(script) => format!(
                "Aksara {} belum didukung oleh mesin Nawala versi {}.",
                script.label(),
                nawala_core::VERSION
            ),
        }
    }
}

/// The rule set a result was written with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleInfo {
    pub script: Script,
    pub version: String,
    pub guideline: String,
    pub checksum: String,
}

/// One open or decided ambiguity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineChoice {
    pub kind: AmbiguityKind,
    pub latin: Range<usize>,
    pub chosen: String,
    pub alternatives: Vec<String>,
}

/// One finding from the checker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineFinding {
    pub rule_code: String,
    pub severity: FindingSeverity,
    pub aksara: Range<usize>,
    pub message: String,
    pub fix: Option<String>,
}

/// A segment of the origin map, stored as JSON in `signs.origin_map`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OriginSpan {
    pub latin: [usize; 2],
    pub aksara: [usize; 2],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineOutput {
    pub aksara: String,
    pub origin_map: Vec<OriginSpan>,
    pub choices: Vec<EngineChoice>,
    pub findings: Vec<EngineFinding>,
    pub confidence: SignConfidence,
}

/// A decision for the choice that starts at `at` (byte offset in the Latin).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub kind: AmbiguityKind,
    pub at: usize,
    pub chosen: String,
}

fn core_script(script: Script) -> Result<nawala_core::Script, EngineError> {
    match script {
        Script::Jawa => Ok(nawala_core::Script::Jawa),
        Script::Sunda | Script::Bali => Err(EngineError::Unsupported(script)),
    }
}

fn rules_source(script: Script) -> Result<&'static str, EngineError> {
    match script {
        Script::Jawa => Ok(JAWA_RULES),
        Script::Sunda | Script::Bali => Err(EngineError::Unsupported(script)),
    }
}

fn e_vowel_name(e: EVowel) -> &'static str {
    match e {
        EVowel::Pepet => "pepet",
        EVowel::Taling => "taling",
    }
}

fn e_vowel_from(name: &str) -> Option<EVowel> {
    match name {
        "pepet" => Some(EVowel::Pepet),
        "taling" => Some(EVowel::Taling),
        _ => None,
    }
}

/// Alternatives a client may pick for a kind of ambiguity.
#[must_use]
pub fn alternatives(kind: AmbiguityKind) -> &'static [&'static str] {
    match kind {
        AmbiguityKind::VokalE => &["pepet", "taling"],
        AmbiguityKind::Murda | AmbiguityKind::Rekan | AmbiguityKind::Gugus | AmbiguityKind::Serapan => &[],
    }
}

/// Rule set used for `script` by this build.
///
/// # Errors
/// When the core does not support the script yet.
pub fn rule_info(script: Script) -> Result<RuleInfo, EngineError> {
    let source = rules_source(script)?;
    let digest = Sha256::digest(source.as_bytes());
    let checksum = digest.iter().fold(String::with_capacity(64), |mut s, b| {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
        s
    });
    // The guideline comes from the same table the core reads.
    let guideline = nawala_core::transliterate(
        "",
        &Options {
            script: core_script(script)?,
            ..Options::default()
        },
    )
    .guideline;
    Ok(RuleInfo {
        script,
        version: nawala_core::VERSION.to_owned(),
        guideline,
        checksum,
    })
}

/// Latin to aksara for a sign, applying earlier decisions.
///
/// # Errors
/// When the core does not support the script yet.
pub fn transliterate(
    script: Script,
    latin: &str,
    decisions: &[Decision],
) -> Result<EngineOutput, EngineError> {
    let e_choices = decisions
        .iter()
        .filter(|d| d.kind == AmbiguityKind::VokalE)
        .filter_map(|d| e_vowel_from(&d.chosen).map(|e| (d.at, e)))
        .collect();
    let options = Options {
        script: core_script(script)?,
        // Signs keep word spaces so the Latin line and the aksara line align.
        spacing: Spacing::Keep,
        e_choices,
    };
    let out = nawala_core::transliterate(latin, &options);
    let choices = out
        .choices
        .iter()
        .map(|c| match c.kind {
            ChoiceKind::EVowel => EngineChoice {
                kind: AmbiguityKind::VokalE,
                latin: c.latin.clone(),
                chosen: e_vowel_name(c.chosen).to_owned(),
                alternatives: alternatives(AmbiguityKind::VokalE)
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
            },
        })
        .collect();
    let origin_map = out
        .segments
        .iter()
        .map(|s| OriginSpan {
            latin: [s.latin.start, s.latin.end],
            aksara: [s.aksara.start, s.aksara.end],
        })
        .collect();
    let findings = check(script, &out.text)?;
    let confidence = match out.confidence {
        Confidence::Pasti => SignConfidence::Pasti,
        Confidence::PerluCek => SignConfidence::PerluCek,
    };
    Ok(EngineOutput {
        aksara: out.text,
        origin_map,
        choices,
        findings,
        confidence,
    })
}

/// Checker findings for aksara text.
///
/// The core's checker is not merged yet, so this reports nothing; the
/// storage, the "siap" rule and the API shape are already in place.
///
/// # Errors
/// When the core does not support the script yet.
pub fn check(script: Script, _aksara: &str) -> Result<Vec<EngineFinding>, EngineError> {
    core_script(script)?;
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_e_is_an_open_choice() {
        let out = transliterate(Script::Jawa, "Kantor Desa", &[]).unwrap();
        assert_ne!(out.aksara, "");
        assert_eq!(out.confidence, SignConfidence::PerluCek);
        assert_eq!(out.choices.len(), 1);
        assert_eq!(out.choices[0].kind, AmbiguityKind::VokalE);
        assert_eq!(out.choices[0].chosen, "pepet");
    }

    #[test]
    fn decision_changes_the_aksara() {
        let open = transliterate(Script::Jawa, "Desa", &[]).unwrap();
        let at = open.choices[0].latin.start;
        let decided = transliterate(
            Script::Jawa,
            "Desa",
            &[Decision {
                kind: AmbiguityKind::VokalE,
                at,
                chosen: "taling".into(),
            }],
        )
        .unwrap();
        assert_ne!(open.aksara, decided.aksara);
        assert_eq!(decided.choices[0].chosen, "taling");
    }

    #[test]
    fn no_e_means_certain() {
        let out = transliterate(Script::Jawa, "Pasar Baru", &[]).unwrap();
        assert_eq!(out.confidence, SignConfidence::Pasti);
        assert_eq!(out.choices, []);
        assert_ne!(out.origin_map, []);
    }

    #[test]
    fn unsupported_script_is_an_error() {
        assert_eq!(
            transliterate(Script::Bali, "Pura", &[]),
            Err(EngineError::Unsupported(Script::Bali))
        );
    }

    #[test]
    fn rule_info_is_stable() {
        let a = rule_info(Script::Jawa).unwrap();
        assert_eq!(a, rule_info(Script::Jawa).unwrap());
        assert_eq!(a.checksum.len(), 64);
        assert!(a.guideline.contains("1996"));
    }
}
