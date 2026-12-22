//! The only place that talks to `nawala_core`.
//!
//! Handlers work with database types; this module turns them into core
//! options and back, so a change in the core touches only this file.

use std::ops::Range;

use nawala_core::{ChoiceKind, Confidence, EVowel, Options, Spacing};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{AmbiguityKind, FindingSeverity, Script, SignConfidence, SignKind};

/// Rule file per script, hashed into `rule_sets.checksum`.
const JAWA_RULES: &str = include_str!("../../nawala-core/rules/jawa.toml");
const SUNDA_RULES: &str = include_str!("../../nawala-core/rules/sunda.toml");
const BALI_RULES: &str = include_str!("../../nawala-core/rules/bali.toml");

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

fn core_script(script: Script) -> nawala_core::Script {
    match script {
        Script::Jawa => nawala_core::Script::Jawa,
        Script::Sunda => nawala_core::Script::Sunda,
        Script::Bali => nawala_core::Script::Bali,
    }
}

fn rules_source(script: Script) -> &'static str {
    match script {
        Script::Jawa => JAWA_RULES,
        Script::Sunda => SUNDA_RULES,
        Script::Bali => BALI_RULES,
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
#[must_use]
pub fn rule_info(script: Script) -> RuleInfo {
    let digest = Sha256::digest(rules_source(script).as_bytes());
    let checksum = digest.iter().fold(String::with_capacity(64), |mut s, b| {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
        s
    });
    // The guideline comes from the same table the core reads.
    let guideline = nawala_core::transliterate(
        "",
        &Options {
            script: core_script(script),
            ..Options::default()
        },
    )
    .guideline;
    RuleInfo {
        script,
        version: nawala_core::VERSION.to_owned(),
        guideline,
        checksum,
    }
}

/// Latin to aksara for a sign, applying earlier decisions, then the checker
/// on the result.
#[must_use]
pub fn transliterate(script: Script, latin: &str, decisions: &[Decision]) -> EngineOutput {
    let e_choices = decisions
        .iter()
        .filter(|d| d.kind == AmbiguityKind::VokalE)
        .filter_map(|d| e_vowel_from(&d.chosen).map(|e| (d.at, e)))
        .collect();
    let options = Options {
        script: core_script(script),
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
    let findings = check(script, &out.text);
    let confidence = match out.confidence {
        Confidence::Pasti => SignConfidence::Pasti,
        Confidence::PerluCek => SignConfidence::PerluCek,
    };
    EngineOutput {
        aksara: out.text,
        origin_map,
        choices,
        findings,
        confidence,
    }
}

/// Replaces the engine's aksara with an approved glossary spelling. The
/// origin map no longer applies, and the checker runs on the new text.
pub fn apply_glossary(script: Script, out: &mut EngineOutput, aksara: &str) {
    if out.aksara != aksara {
        aksara.clone_into(&mut out.aksara);
        out.origin_map.clear();
        out.findings = check(script, aksara);
    }
}

/// Checker findings for aksara text. Every finding from the core breaks a
/// guideline rule, so it is stored as `salah` and keeps the sign out of
/// "siap"; `saran` stays free for advisory rules the core may add.
#[must_use]
pub fn check(script: Script, aksara: &str) -> Vec<EngineFinding> {
    nawala_core::check(aksara, core_script(script))
        .into_iter()
        .map(|f| EngineFinding {
            severity: FindingSeverity::Salah,
            rule_code: f.code,
            aksara: f.range,
            message: f.message,
            fix: f.fix.map(|fix| fix.replacement),
        })
        .collect()
}

/// Signboard preview: aksara above Latin, as SVG, at the board size of the
/// sign's kind.
#[must_use]
pub fn render_svg(script: Script, kind: SignKind, latin: &str, aksara: &str) -> String {
    let kind = match kind {
        SignKind::Kantor | SignKind::Fasilitas => nawala_render::SignKind::Kantor,
        SignKind::Usaha => nawala_render::SignKind::Toko,
        SignKind::Jalan => nawala_render::SignKind::Jalan,
    };
    nawala_render::render(
        &nawala_render::Sign {
            latin: latin.to_owned(),
            aksara: aksara.to_owned(),
            kind,
            script: core_script(script),
        },
        &nawala_render::Layout::for_kind(kind),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_e_is_an_open_choice() {
        let out = transliterate(Script::Jawa, "Pasar Kembang", &[]);
        assert_ne!(out.aksara, "");
        assert_eq!(out.confidence, SignConfidence::PerluCek);
        assert_eq!(out.choices.len(), 1);
        assert_eq!(out.choices[0].kind, AmbiguityKind::VokalE);
        assert_eq!(out.choices[0].chosen, "pepet");
    }

    #[test]
    fn decision_changes_the_aksara() {
        let open = transliterate(Script::Jawa, "Kembang", &[]);
        let at = open.choices[0].latin.start;
        let decision = Decision {
            kind: AmbiguityKind::VokalE,
            at,
            chosen: "taling".into(),
        };
        let decided = transliterate(Script::Jawa, "Kembang", &[decision]);
        assert_ne!(open.aksara, decided.aksara);
        assert_eq!(decided.choices[0].chosen, "taling");
    }

    #[test]
    fn no_e_means_certain() {
        let out = transliterate(Script::Jawa, "Pasar Baru", &[]);
        assert_eq!(out.confidence, SignConfidence::Pasti);
        assert_eq!(out.choices, []);
        assert_ne!(out.origin_map, []);
        assert_eq!(out.findings, []);
    }

    #[test]
    fn every_script_writes() {
        for script in [Script::Jawa, Script::Sunda, Script::Bali] {
            let out = transliterate(script, "Pura Desa", &[]);
            assert_ne!(out.aksara, "", "{script:?}");
            assert_eq!(rule_info(script).checksum.len(), 64);
        }
        assert_ne!(
            rule_info(Script::Sunda).checksum,
            rule_info(Script::Bali).checksum
        );
    }

    #[test]
    fn checker_findings_are_mapped() {
        // Taling typed before its consonant: wrong storage order.
        let findings = check(Script::Jawa, "\u{A9BA}\u{A98F}");
        assert_ne!(findings, []);
        assert!(findings.iter().all(|f| f.rule_code.starts_with("JW-")));
        assert!(findings.iter().all(|f| f.severity == FindingSeverity::Salah));
    }

    #[test]
    fn svg_preview_holds_the_latin_line() {
        let out = transliterate(Script::Jawa, "Pasar Baru", &[]);
        let svg = render_svg(Script::Jawa, SignKind::Usaha, "Pasar Baru", &out.aksara);
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Pasar Baru"));
    }

    #[test]
    fn rule_info_is_stable() {
        let a = rule_info(Script::Jawa);
        assert_eq!(a, rule_info(Script::Jawa));
        assert!(a.guideline.contains("1996"));
    }
}
