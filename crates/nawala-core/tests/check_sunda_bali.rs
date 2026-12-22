//! Checker tests for aksara Sunda and Bali, built from \u escapes.

use nawala_core::{Finding, Script, apply_safe_fixes, check, fix_all};

fn codes(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.code.as_str()).collect()
}

fn only(input: &str, script: Script) -> Finding {
    let findings = check(input, script);
    assert_eq!(findings.len(), 1, "{findings:#?}");
    findings.into_iter().next().unwrap()
}

mod sunda {
    use super::*;

    const KA: &str = "\u{1B8A}";
    const TA: &str = "\u{1B92}";
    const PANYAKRA: &str = "\u{1BA2}";
    const PANGHULU: &str = "\u{1BA4}";
    const PANYUKU: &str = "\u{1BA5}";
    const PANAELAENG: &str = "\u{1BA6}";
    const PAMAEH: &str = "\u{1BAA}";
    const STACKING_VIRAMA: &str = "\u{1BAB}";
    const PANGLAYAR: &str = "\u{1B81}";
    const SWARA_I: &str = "\u{1B84}";
    const D1: &str = "\u{1BB1}";
    const D9: &str = "\u{1BB9}";

    #[test]
    fn final_before_vowel_is_reordered() {
        let input = [KA, PANGLAYAR, PANYUKU].concat();
        let f = only(&input, Script::Sunda);
        assert_eq!(f.code, "SD-ORD-01");
        assert_eq!(apply_safe_fixes(&input, &[f]), [KA, PANYUKU, PANGLAYAR].concat());
        assert_eq!(
            fix_all(&[KA, PANGHULU, PANYAKRA].concat(), Script::Sunda),
            [KA, PANYAKRA, PANGHULU].concat()
        );
    }

    #[test]
    fn panaelaeng_typed_before_its_letter() {
        let input = [PANAELAENG, KA].concat();
        assert_eq!(only(&input, Script::Sunda).code, "SD-ORD-02");
        assert_eq!(fix_all(&input, Script::Sunda), [KA, PANAELAENG].concat());
    }

    #[test]
    fn pamaeh_with_a_vowel() {
        assert_eq!(
            only(&[KA, PAMAEH, PANYUKU].concat(), Script::Sunda).code,
            "SD-SND-03"
        );
    }

    #[test]
    fn a_visible_pamaeh_before_a_space_is_fine() {
        assert_eq!(
            codes(&check(&[KA, PAMAEH, " ", TA].concat(), Script::Sunda)),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn stacking_virama_is_not_baku() {
        let input = [KA, STACKING_VIRAMA, TA].concat();
        let f = only(&input, Script::Sunda);
        assert_eq!(f.code, "SD-PAS-02");
        assert!(f.safe);
        assert_eq!(apply_safe_fixes(&input, &[f]), [KA, PAMAEH, TA].concat());
    }

    #[test]
    fn lone_vowel_sign_suggests_the_aksara_swara() {
        let f = only(PANGHULU, Script::Sunda);
        assert_eq!(f.code, "SD-SND-01");
        assert!(!f.safe);
        assert_eq!(f.fix.unwrap().replacement, SWARA_I);
    }

    #[test]
    fn numbers_need_bars() {
        let input = [D1, D9].concat();
        let f = only(&input, Script::Sunda);
        assert_eq!(f.code, "SD-NUM-01");
        assert_eq!(apply_safe_fixes(&input, &[f]), ["|", D1, D9, "|"].concat());
    }
}

mod bali {
    use super::*;

    const KA: &str = "\u{1B13}";
    const TA: &str = "\u{1B22}";
    const ULU: &str = "\u{1B36}";
    const SUKU: &str = "\u{1B38}";
    const TALING: &str = "\u{1B3E}";
    const TEDUNG: &str = "\u{1B35}";
    const TALING_TEDUNG: &str = "\u{1B40}";
    const ADEG: &str = "\u{1B44}";
    const CECEK: &str = "\u{1B02}";
    const D2: &str = "\u{1B52}";

    #[test]
    fn decomposed_taling_tedung_is_normalized() {
        let input = [TA, TALING, TEDUNG, KA, TALING, TEDUNG].concat();
        let findings = check(&input, Script::Bali);
        assert_eq!(codes(&findings), ["BL-NFC-01", "BL-NFC-01"]);
        assert!(findings.iter().all(|f| f.safe && f.message.contains("U+1B40")));
        assert_eq!(
            apply_safe_fixes(&input, &findings),
            [TA, TALING_TEDUNG, KA, TALING_TEDUNG].concat()
        );
    }

    #[test]
    fn taling_typed_before_its_letter() {
        let input = [TALING, KA].concat();
        assert_eq!(only(&input, Script::Bali).code, "BL-ORD-02");
        assert_eq!(fix_all(&input, Script::Bali), [KA, TALING].concat());
        assert_eq!(
            fix_all(&[TALING_TEDUNG, KA].concat(), Script::Bali),
            [KA, TALING_TEDUNG].concat()
        );
    }

    #[test]
    fn final_before_vowel_is_reordered() {
        let input = [KA, CECEK, ULU].concat();
        assert_eq!(only(&input, Script::Bali).code, "BL-ORD-01");
        assert_eq!(fix_all(&input, Script::Bali), [KA, ULU, CECEK].concat());
    }

    #[test]
    fn gantungan_split_by_a_zero_width_space() {
        let input = [KA, ADEG, "\u{200B}", TA].concat();
        let f = only(&input, Script::Bali);
        assert_eq!(f.code, "BL-PAS-01");
        assert!(f.message.contains("gantungan"));
        assert_eq!(apply_safe_fixes(&input, &[f]), [KA, ADEG, TA].concat());
    }

    #[test]
    fn two_vowels_on_one_letter() {
        let f = only(&[KA, ULU, SUKU].concat(), Script::Bali);
        assert_eq!(f.code, "BL-SND-02");
        assert!(f.fix.is_none());
    }

    #[test]
    fn digits_alone_are_fine() {
        assert_eq!(codes(&check(D2, Script::Bali)), Vec::<&str>::new());
    }
}
