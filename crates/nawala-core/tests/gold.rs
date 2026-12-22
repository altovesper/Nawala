//! Gold set checks: `testdata/*.tsv` are written by hand, independent of the engine.

mod support;

use nawala_core::{Options, Script, check, read, transliterate};
use support::signs;

fn cases(script: Script) -> Vec<(String, String, bool)> {
    let data = match script {
        Script::Jawa => include_str!("../../../testdata/jawa.tsv"),
        Script::Sunda => include_str!("../../../testdata/sunda.tsv"),
        Script::Bali => include_str!("../../../testdata/bali.tsv"),
    };
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            (cols[0].to_owned(), signs::parse(script, cols[1]), cols[2] == "y")
        })
        .collect()
}

fn options(script: Script) -> Options {
    Options {
        script,
        ..Options::default()
    }
}

#[test]
fn latin_to_aksara_matches_the_gold_sets() {
    let mut failures = Vec::new();
    let mut total = 0;
    for script in Script::ALL {
        for (latin, expected, _) in cases(script) {
            total += 1;
            let got = transliterate(&latin, &options(script)).text;
            if got != expected {
                failures.push(format!("{script:?} {latin}: got {got:?}, want {expected:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {total} wrong:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_gold_set_has_about_thirty_entries() {
    for script in Script::ALL {
        assert!(cases(script).len() >= 30, "{script:?}");
    }
}

#[test]
fn gold_aksara_passes_the_checker() {
    for script in Script::ALL {
        for (latin, aksara, _) in cases(script) {
            let findings = check(&aksara, script);
            assert!(findings.is_empty(), "{script:?} {latin}: {findings:#?}");
        }
    }
}

#[test]
fn reading_back_gives_the_latin() {
    for script in Script::ALL {
        for (latin, aksara, round_trip) in cases(script) {
            if round_trip {
                let normal = latin.to_lowercase().replace('è', "é").replace('ê', "e");
                assert_eq!(read(&aksara, script).text, normal, "{script:?} {latin}");
            }
        }
    }
}
