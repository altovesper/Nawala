//! Accuracy gate on the evaluation sets in `testdata/eval/`. The floors are
//! the accuracy measured on 22 Dec 2026 minus two points, so a rule change
//! that makes the default output worse fails here even when the gold set
//! still passes. Raise the floors when the measured value goes up.

mod support;

use nawala_core::Script;
use support::eval::{Tally, entries, run};

/// Script, lowest accepted accuracy in percent, most accepted pasti-but-wrong
/// results. Sundanese is high because a plain e is pepet by rule and never
/// asked about, so names such as Asep or Dede come out wrong but pasti; see
/// docs/QUALITY.md.
const FLOORS: [(Script, f64, u32); 3] = [
    (Script::Jawa, 89.5, 3),
    (Script::Sunda, 86.0, 21),
    (Script::Bali, 91.0, 3),
];

#[test]
fn accuracy_stays_above_the_measured_floor() {
    for (script, floor, _) in FLOORS {
        let t = Tally::of(&run(script));
        assert!(
            t.accuracy() >= floor,
            "{script:?}: {:.1}% exact ({} of {}), floor {floor}%. Run `cargo run -p nawala-core --example accuracy -- --wrong`.",
            t.accuracy(),
            t.exact,
            t.total
        );
    }
}

#[test]
fn confident_mistakes_do_not_grow() {
    for (script, _, most) in FLOORS {
        let t = Tally::of(&run(script));
        assert!(
            t.pasti_wrong <= most,
            "{script:?}: {} results are wrong but marked pasti, at most {most} allowed",
            t.pasti_wrong
        );
    }
}

#[test]
fn every_set_has_about_one_hundred_fifty_entries_in_six_categories() {
    for script in Script::ALL {
        let all = entries(script);
        assert!(all.len() >= 150, "{script:?}: {} entries", all.len());
        let mut categories: Vec<_> = all.iter().map(|e| e.category).collect();
        categories.sort();
        categories.dedup();
        assert_eq!(categories.len(), 6, "{script:?}");
    }
}

#[test]
fn the_evaluation_sets_do_not_repeat_the_gold_sets() {
    for (script, gold) in [
        (Script::Jawa, include_str!("../../../testdata/jawa.tsv")),
        (Script::Sunda, include_str!("../../../testdata/sunda.tsv")),
        (Script::Bali, include_str!("../../../testdata/bali.tsv")),
    ] {
        let gold: Vec<&str> = gold
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split('\t').next())
            .collect();
        for e in entries(script) {
            assert!(
                !gold.contains(&e.latin.as_str()),
                "{script:?}: {} is in the gold set",
                e.latin
            );
        }
    }
}
