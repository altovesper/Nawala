//! Property tests: no input panics, and unambiguous words survive a round trip.

use nawala_core::{
    ChoiceSource, Confidence, EVowel, Options, Script, Spacing, check, fix_all, read, transliterate,
};
use proptest::prelude::*;

const JAWA_ONSETS: &[&str] = &[
    "k", "t", "p", "s", "m", "n", "b", "d", "g", "j", "l", "w", "c", "r", "y", "ng", "ny", "dh", "th", "kr",
    "pr", "tr", "gy", "by",
];
const JAWA_VOWELS: &[&str] = &["a", "i", "u", "o", "\u{e9}", "\u{ea}"];
/// Sundanese has no dha or tha, but has l as a medial (panyiku).
const SUNDA_ONSETS: &[&str] = &[
    "k", "t", "p", "s", "m", "n", "b", "d", "g", "j", "l", "w", "c", "r", "y", "ng", "ny", "kr", "pr", "tr",
    "gy", "by", "pl", "kl",
];
const SUNDA_VOWELS: &[&str] = &["a", "i", "u", "o", "\u{e9}", "\u{ea}", "eu"];
/// Balinese has no dha or tha; r and y after a consonant are gantungan.
const BALI_ONSETS: &[&str] = &[
    "k", "t", "p", "s", "m", "n", "b", "d", "g", "j", "l", "w", "c", "r", "y", "ng", "ny", "kr", "pr", "tr",
    "gy", "by",
];
const CODAS: &[&str] = &["", "k", "t", "p", "s", "m", "n", "r", "h", "ng"];

/// A word built from onset-vowel-coda syllables. Every syllable after the
/// first has an onset, and the first never starts with h, so the word has
/// one spelling and one reading.
fn word(onsets: &'static [&'static str], vowels: &'static [&'static str]) -> impl Strategy<Value = String> {
    let syllable = (
        prop::sample::select(onsets),
        prop::sample::select(vowels),
        prop::sample::select(CODAS),
    );
    (
        prop::option::of(prop::sample::select(vowels)),
        prop::collection::vec(syllable, 1..5),
    )
        .prop_map(|(lead, syllables)| {
            let mut w = lead.unwrap_or_default().to_owned();
            for (onset, vowel, coda) in syllables {
                w.push_str(onset);
                w.push_str(vowel);
                w.push_str(coda);
            }
            w
        })
}

fn round_trip(latin: &str, script: Script) -> Result<(), TestCaseError> {
    let options = Options {
        script,
        spacing: Spacing::Keep,
        ..Options::default()
    };
    let aksara = transliterate(latin, &options);
    prop_assert_eq!(aksara.confidence, Confidence::Pasti);
    // A plain e that the lexicon reads as taling (Sundanese "teh") comes
    // back as é; every other e comes back plain.
    let mut expected = latin.to_owned();
    for c in aksara.choices.iter().rev() {
        if c.source == ChoiceSource::Lexicon && c.chosen == EVowel::Taling {
            expected.replace_range(c.latin.clone(), "\u{e9}");
        }
    }
    let back = read(&aksara.text, script).text;
    prop_assert_eq!(back, expected.replace('\u{ea}', "e"));
    Ok(())
}

proptest! {
    #[test]
    fn never_panics_and_segments_stay_in_bounds(input in "\\PC{0,40}") {
        let t = transliterate(&input, &Options::default());
        for s in &t.segments {
            prop_assert!(s.latin.end <= input.len());
            prop_assert!(s.aksara.end <= t.text.len());
            prop_assert!(input.is_char_boundary(s.latin.start) && input.is_char_boundary(s.latin.end));
            prop_assert!(t.text.is_char_boundary(s.aksara.start) && t.text.is_char_boundary(s.aksara.end));
        }
        for script in Script::ALL {
            let options = Options { script, ..Options::default() };
            let t = transliterate(&input, &options);
            prop_assert!(t.segments.iter().all(|s| s.aksara.end <= t.text.len()));
            let r = read(&input, script);
            prop_assert!(r.segments.iter().all(|s| s.aksara.end <= input.len()));
        }
    }

    #[test]
    fn checker_never_panics_and_safe_fixes_settle(
        jawa in "[\u{A980}-\u{A9DF} \u{200B}]{0,24}",
        sunda in "[\u{1B80}-\u{1BBF}\u{1CC0}-\u{1CC7}| ]{0,24}",
        bali in "[\u{1B00}-\u{1B7F} \u{200B}]{0,24}",
    ) {
        for (script, input) in [(Script::Jawa, jawa), (Script::Sunda, sunda), (Script::Bali, bali)] {
            for f in check(&input, script) {
                prop_assert!(input.is_char_boundary(f.range.start) && input.is_char_boundary(f.range.end));
            }
            let fixed = fix_all(&input, script);
            let left: Vec<String> = check(&fixed, script).into_iter().filter(|f| f.safe).map(|f| f.code).collect();
            prop_assert!(left.is_empty(), "{:?} left after fixing {:?}", left, input);
        }
    }

    #[test]
    fn unambiguous_words_round_trip(
        jawa in prop::collection::vec(word(JAWA_ONSETS, JAWA_VOWELS), 1..4),
        sunda in prop::collection::vec(word(SUNDA_ONSETS, SUNDA_VOWELS), 1..4),
        bali in prop::collection::vec(word(BALI_ONSETS, JAWA_VOWELS), 1..4),
    ) {
        round_trip(&jawa.join(" "), Script::Jawa)?;
        round_trip(&sunda.join(" "), Script::Sunda)?;
        round_trip(&bali.join(" "), Script::Bali)?;
    }
}

#[test]
fn a_plain_e_is_a_choice_and_can_be_overridden() {
    // "sore" is not in the lexicon, so its e is the writer's call.
    let t = transliterate("sore", &Options::default());
    assert_eq!(t.confidence, Confidence::PerluCek);
    assert_eq!(t.choices.len(), 1);
    assert_eq!(t.choices[0].latin, 3..4);
    assert_eq!(t.choices[0].chosen, EVowel::Pepet);
    assert_eq!(t.choices[0].source, ChoiceSource::Default);

    let decided = Options {
        e_choices: vec![(3, EVowel::Taling)],
        ..Options::default()
    };
    let t = transliterate("sore", &decided);
    assert_eq!(t.text, transliterate("soré", &Options::default()).text);
    assert_eq!(t.choices[0].chosen, EVowel::Taling);
    assert_eq!(t.choices[0].source, ChoiceSource::Caller);
}

#[test]
fn a_lexicon_word_is_pasti_and_names_the_lexicon() {
    let t = transliterate("Sate Ayam", &Options::default());
    assert_eq!(t.confidence, Confidence::Pasti);
    assert_eq!(t.choices.len(), 1);
    assert_eq!(t.choices[0].chosen, EVowel::Taling);
    assert_eq!(t.choices[0].source, ChoiceSource::Lexicon);
    assert_eq!(t.text, transliterate("Saté Ayam", &Options::default()).text);
}

#[test]
fn one_unlisted_e_keeps_the_whole_result_perlu_cek() {
    // "sate" is listed, "lembut" is not.
    let t = transliterate("sate lembut", &Options::default());
    assert_eq!(t.confidence, Confidence::PerluCek);
    let sources: Vec<ChoiceSource> = t.choices.iter().map(|c| c.source).collect();
    assert_eq!(sources, [ChoiceSource::Lexicon, ChoiceSource::Default]);
}

#[test]
fn the_caller_wins_over_the_lexicon() {
    let options = Options {
        e_choices: vec![(3, EVowel::Pepet)],
        ..Options::default()
    };
    let t = transliterate("sate", &options);
    assert_eq!(t.choices[0].chosen, EVowel::Pepet);
    assert_eq!(t.choices[0].source, ChoiceSource::Caller);
}

#[test]
fn lexicons_are_per_script() {
    let bali = Options {
        script: Script::Bali,
        ..Options::default()
    };
    // Dénpasar is in the Balinese list only.
    assert_eq!(transliterate("Denpasar", &bali).confidence, Confidence::Pasti);
    assert_eq!(
        transliterate("Denpasar", &Options::default()).confidence,
        Confidence::PerluCek
    );
}

#[test]
fn sundanese_taling_words_come_from_the_lexicon() {
    let sunda = Options {
        script: Script::Sunda,
        ..Options::default()
    };
    let t = transliterate("Majalengka", &sunda);
    assert_eq!(t.confidence, Confidence::Pasti);
    assert_eq!(t.text, transliterate("Majaléngka", &sunda).text);
    assert_eq!(t.choices[0].source, ChoiceSource::Lexicon);
    // A pepet entry is pasti too, with the lexicon named as the source.
    let sekolah = transliterate("sekolah", &sunda);
    assert_eq!(sekolah.confidence, Confidence::Pasti);
    assert_eq!(sekolah.choices[0].source, ChoiceSource::Lexicon);
}

#[test]
fn a_final_consonant_y_is_written_as_i() {
    for script in Script::ALL {
        let options = Options {
            script,
            ..Options::default()
        };
        for (english, said) in [
            ("Rudy", "Rudi"),
            ("laundry", "laundri"),
            ("Tommy", "Tommi"),
            ("Fany", "Fani"),
        ] {
            assert_eq!(
                transliterate(english, &options).text,
                transliterate(said, &options).text,
                "{script:?} {english}"
            );
        }
        // After a vowel the y stays a consonant.
        assert_ne!(
            transliterate("Sunday", &options).text,
            transliterate("Sundai", &options).text
        );
    }
}

#[test]
fn a_nasal_inside_a_word_closes_its_syllable() {
    let sunda = Options {
        script: Script::Sunda,
        ..Options::default()
    };
    // han-ra-tu: na with pamaeh, then ra, never na with panyakra.
    let t = transliterate("Pelabuhanratu", &sunda).text;
    assert!(t.contains("\u{1B94}\u{1BAA}\u{1B9B}"), "{t:?}");
    assert!(!t.contains("\u{1B94}\u{1BA2}"), "{t:?}");
    // Javanese pangrawit: cecak for ng, then ra.
    let t = transliterate("pangrawit", &Options::default()).text;
    assert!(t.contains("\u{A981}\u{A9AB}"), "{t:?}");
    // Other consonants still take the medial: Indramayu keeps d + cakra.
    assert!(
        transliterate("Indramayu", &Options::default())
            .text
            .contains("\u{A9A2}\u{A9BF}")
    );
}

#[test]
fn a_hyphen_inside_a_word_is_not_written() {
    let t = transliterate("kupu-kupu", &Options::default());
    assert_eq!(t.text, transliterate("kupu kupu", &Options::default()).text);
    assert!(!t.text.contains('-'));
    let kept = Options {
        spacing: Spacing::Keep,
        ..Options::default()
    };
    assert!(transliterate("kupu-kupu", &kept).text.contains('-'));
    // A hyphen that does not join two words stays.
    assert!(transliterate("- kupu", &Options::default()).text.contains('-'));
}

#[test]
fn segments_map_each_syllable_to_its_latin() {
    let input = "kembang";
    let t = transliterate(input, &Options::default());
    let latin: Vec<&str> = t.segments.iter().map(|s| &input[s.latin.clone()]).collect();
    assert_eq!(latin, ["kem", "bang"]);
    assert_eq!(&t.text[t.segments[1].aksara.clone()], "\u{A9A7}\u{A981}");
}

#[test]
fn the_guideline_is_named_in_every_result() {
    let t = transliterate("jawa", &Options::default());
    assert!(t.guideline.contains("1996"));
}

#[test]
fn sundanese_plain_e_defaults_to_pepet_and_asks() {
    let sunda = Options {
        script: Script::Sunda,
        ..Options::default()
    };
    // "Asep" is not in the lexicon: pepet by default, but never pasti.
    let t = transliterate("Asep", &sunda);
    assert_eq!(t.confidence, Confidence::PerluCek);
    assert_eq!(t.choices.len(), 1);
    assert!(t.text.contains('\u{1BA8}'));
}

#[test]
fn each_script_names_its_guideline() {
    let guidelines: Vec<String> = Script::ALL
        .into_iter()
        .map(|script| {
            transliterate(
                "aksara",
                &Options {
                    script,
                    ..Options::default()
                },
            )
            .guideline
        })
        .collect();
    assert!(guidelines[0].contains("Aksara Jawa"));
    assert!(guidelines[1].contains("Aksara Sunda Baku (1997)"));
    assert!(guidelines[2].contains("Aksara Bali (1996)"));
}

#[test]
fn reading_accepts_the_decomposed_balinese_o() {
    // ta + taling + tedung, the pre-NFC spelling of "to"
    assert_eq!(read("\u{1B22}\u{1B3E}\u{1B35}", Script::Bali).text, "to");
    assert_eq!(read("\u{1B22}\u{1B40}", Script::Bali).text, "to");
}

#[test]
fn a_sundanese_bar_is_only_dropped_around_digits() {
    assert_eq!(read("|\u{1BB1}\u{1BB9}|", Script::Sunda).text, "19");
    assert_eq!(read("\u{1B8A} | \u{1B92}", Script::Sunda).text, "ka | ta");
}

#[test]
fn sundanese_aksara_swara_read_as_vowels() {
    // ieu: swara i + swara eu; éta: swara é + ta
    assert_eq!(read("\u{1B84}\u{1B89}", Script::Sunda).text, "ieu");
    assert_eq!(read("\u{1B86}\u{1B92}", Script::Sunda).text, "éta");
}
