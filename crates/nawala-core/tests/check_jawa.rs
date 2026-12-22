//! Checker tests for aksara Jawa. Wrong inputs are built from \u escapes so a
//! reviewer can see every code point.

use nawala_core::{Finding, Options, Script, apply_safe_fixes, check, fix_all, transliterate};

const KA: &str = "\u{A98F}";
const TA: &str = "\u{A9A0}";
const RA: &str = "\u{A9AB}";
const LA: &str = "\u{A9AD}";
const GA: &str = "\u{A992}";
const WULU: &str = "\u{A9B6}";
const SUKU: &str = "\u{A9B8}";
const TALING: &str = "\u{A9BA}";
const TARUNG: &str = "\u{A9B4}";
const PEPET: &str = "\u{A9BC}";
const CAKRA: &str = "\u{A9BF}";
const PENGKAL: &str = "\u{A9BE}";
const KERET: &str = "\u{A9BD}";
const PANGKON: &str = "\u{A9C0}";
const CECAK: &str = "\u{A981}";
const LAYAR: &str = "\u{A982}";
const CECAK_TELU: &str = "\u{A9B3}";
const PANGKAT: &str = "\u{A9C7}";
const PA_CEREK: &str = "\u{A989}";
const NGA_LELET: &str = "\u{A98A}";
const D2: &str = "\u{A9D2}";
const D0: &str = "\u{A9D0}";

fn cat(parts: &[&str]) -> String {
    parts.concat()
}

fn codes(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.code.as_str()).collect()
}

fn assert_clean(input: &str) {
    assert_eq!(codes(&check(input, Script::Jawa)), Vec::<&str>::new());
}

fn only(input: &str) -> Finding {
    let findings = check(input, Script::Jawa);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    findings.into_iter().next().unwrap()
}

#[test]
fn engine_output_is_clean() {
    let words = [
        "aksara",
        "omah",
        "kembang",
        "srengéngé",
        "rembulan",
        "lemah",
        "tresna",
        "klambi",
        "Yogyakarta",
        "kopi",
        "2026",
        "fajar",
        "apik, résik.",
        "kraton",
        "struktur",
        "pak guru",
        "Indonésia",
    ];
    for word in words {
        let t = transliterate(word, &Options::default());
        assert!(
            check(&t.text, Script::Jawa).is_empty(),
            "{word}: {:#?}",
            check(&t.text, Script::Jawa)
        );
    }
}

#[test]
fn final_before_vowel_is_reordered() {
    // kung typed as ka cecak suku
    let input = cat(&[KA, CECAK, SUKU]);
    let f = only(&input);
    assert_eq!(f.code, "JW-ORD-01");
    assert!(f.safe);
    assert_eq!(apply_safe_fixes(&input, &[f]), cat(&[KA, SUKU, CECAK]));
}

#[test]
fn vowel_before_medial_is_reordered() {
    // kri typed as ka wulu cakra; kyu as ka suku pengkal
    assert_eq!(
        fix_all(&cat(&[KA, WULU, CAKRA]), Script::Jawa),
        cat(&[KA, CAKRA, WULU])
    );
    assert_eq!(
        fix_all(&cat(&[KA, SUKU, PENGKAL]), Script::Jawa),
        cat(&[KA, PENGKAL, SUKU])
    );
}

#[test]
fn tarung_before_taling_is_reordered() {
    let input = cat(&[KA, TARUNG, TALING]);
    assert_eq!(only(&input).code, "JW-ORD-01");
    assert_eq!(fix_all(&input, Script::Jawa), cat(&[KA, TALING, TARUNG]));
}

#[test]
fn taling_typed_before_its_consonant() {
    // "ké" typed in visual order: taling ka
    let input = cat(&[TALING, KA]);
    let f = only(&input);
    assert_eq!(f.code, "JW-ORD-02");
    assert_eq!(f.range, 0..input.len());
    assert_eq!(apply_safe_fixes(&input, &[f]), cat(&[KA, TALING]));

    // "ko" typed as taling ka tarung
    assert_eq!(
        fix_all(&cat(&[TALING, KA, TARUNG]), Script::Jawa),
        cat(&[KA, TALING, TARUNG])
    );

    // "kité" typed as ka wulu taling ta: the taling belongs to ta
    let input = cat(&[KA, WULU, TALING, TA]);
    assert_eq!(codes(&check(&input, Script::Jawa)), ["JW-ORD-02"]);
    assert_eq!(fix_all(&input, Script::Jawa), cat(&[KA, WULU, TA, TALING]));
}

#[test]
fn sign_without_a_base() {
    let f = only(&cat(&[" ", WULU, KA]));
    assert_eq!(f.code, "JW-SND-01");
    assert_eq!(f.range, 1..4);
    assert!(!f.safe, "a carrier changes the text, so it is only a suggestion");
    assert_eq!(f.fix.unwrap().replacement, "\u{A9B2}\u{A9B6}");

    let f = only(CECAK);
    assert_eq!(f.code, "JW-SND-01");
    assert!(f.fix.is_none());
}

#[test]
fn doubled_signs() {
    let input = cat(&[KA, WULU, WULU]);
    let f = only(&input);
    assert_eq!(f.code, "JW-SND-02");
    assert!(f.safe);
    assert_eq!(apply_safe_fixes(&input, &[f]), cat(&[KA, WULU]));

    let f = only(&cat(&[KA, WULU, SUKU]));
    assert_eq!(f.code, "JW-SND-02");
    assert!(!f.safe && f.fix.is_none());

    assert_eq!(only(&cat(&[KA, CECAK, CECAK])).code, "JW-SND-04");
    assert_eq!(only(&cat(&[KA, CECAK, LAYAR])).code, "JW-SND-04");
    // keret already carries a pepet
    assert_eq!(only(&cat(&[KA, KERET, WULU])).code, "JW-SND-02");
}

#[test]
fn pangkon_with_a_vowel_or_final() {
    let f = only(&cat(&[KA, PANGKON, CECAK]));
    assert_eq!(f.code, "JW-SND-03");
    assert!(f.fix.is_none());
    assert_eq!(only(&cat(&[KA, WULU, PANGKON])).code, "JW-SND-03");
}

#[test]
fn tarung_without_taling() {
    let input = cat(&[KA, TARUNG]);
    let f = only(&input);
    assert_eq!(f.code, "JW-SND-05");
    assert!(!f.safe);
    assert_eq!(
        fix_all(&input, Script::Jawa),
        input,
        "unsafe fixes are never applied"
    );
}

#[test]
fn preferred_spellings_for_re_and_le() {
    assert_eq!(
        fix_all(&cat(&[RA, PEPET, KA]), Script::Jawa),
        cat(&[PA_CEREK, KA])
    );
    assert_eq!(
        fix_all(&cat(&[LA, PEPET, KA]), Script::Jawa),
        cat(&[NGA_LELET, KA])
    );
    let input = cat(&[TA, CAKRA, PEPET]);
    assert_eq!(only(&input).code, "JW-SND-06");
    assert_eq!(fix_all(&input, Script::Jawa), cat(&[TA, KERET]));
    // a pasangan la with pepet stays: nga lelet has no pasangan
    assert_clean(&cat(&[KA, PANGKON, LA, PEPET]));
}

#[test]
fn pasangan_split_by_a_zero_width_space() {
    let input = cat(&[KA, PANGKON, "\u{200B}", GA, SUKU]);
    let f = only(&input);
    assert_eq!(f.code, "JW-PAS-01");
    assert_eq!(&input[f.range.clone()], "\u{200B}");
    assert_eq!(apply_safe_fixes(&input, &[f]), cat(&[KA, PANGKON, GA, SUKU]));
    // an ordinary space is a chosen word break, as on spaced signs
    assert_clean(&cat(&[KA, PANGKON, " ", GA, SUKU]));

    let input = cat(&[KA, PANGKON, "\u{200B}", GA]);
    assert_eq!(fix_all(&input, Script::Jawa), cat(&[KA, PANGKON, GA]));
    // a zero-width non-joiner keeps the pangkon visible on purpose
    assert_clean(&cat(&[KA, PANGKON, "\u{200C}", GA]));
}

#[test]
fn numbers_need_pada_pangkat() {
    let input = cat(&[D2, D0, D2]);
    let f = only(&input);
    assert_eq!(f.code, "JW-NUM-01");
    assert_eq!(
        apply_safe_fixes(&input, &[f]),
        cat(&[PANGKAT, D2, D0, D2, PANGKAT])
    );
    assert_eq!(
        fix_all(&cat(&[PANGKAT, D2]), Script::Jawa),
        cat(&[PANGKAT, D2, PANGKAT])
    );
    assert_clean(&cat(&[PANGKAT, D2, PANGKAT]));
}

#[test]
fn unnormalized_sequence() {
    // pangkon (ccc 9) before cecak telu (ccc 7) is not NFC
    let input = cat(&[KA, PANGKON, CECAK_TELU]);
    let f = only(&input);
    assert_eq!(f.code, "JW-NFC-01");
    assert_eq!(apply_safe_fixes(&input, &[f]), cat(&[KA, CECAK_TELU, PANGKON]));
}

#[test]
fn fixes_report_byte_ranges_and_indonesian_messages() {
    let input = cat(&["ok ", KA, CECAK, SUKU]);
    let f = only(&input);
    assert_eq!(f.range, 6..12);
    assert!(f.message.contains("urutan simpan"));
    let json = serde_json_like(&f);
    assert!(json.contains("JW-ORD-01"));
}

/// Serialize derive check without a JSON dependency: the toml serializer
/// handles a plain struct.
fn serde_json_like(f: &Finding) -> String {
    toml::to_string(&Wrapper { finding: f.clone() }).unwrap()
}

#[derive(serde::Serialize)]
struct Wrapper {
    finding: Finding,
}
