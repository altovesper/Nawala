//! Exact-match accuracy on the hand-written evaluation sets in
//! `testdata/eval/`, per script and per category, plus the share of results
//! marked perlu cek.
//!
//! ```text
//! cargo run -p nawala-core --example accuracy
//! cargo run -p nawala-core --example accuracy -- --wrong   # list the misses
//! ```

#[path = "../tests/support/mod.rs"]
mod support;

use nawala_core::Script;
use support::eval::{Category, Outcome, Tally, run};
use support::signs::describe;

fn name(script: Script) -> &'static str {
    match script {
        Script::Jawa => "Jawa",
        Script::Sunda => "Sunda",
        Script::Bali => "Bali",
    }
}

fn row(label: &str, t: Tally) {
    println!(
        "| {label:<22} | {:>5} | {:>5} | {:>7.1}% | {:>8.1}% | {:>17} |",
        t.total,
        t.exact,
        t.accuracy(),
        t.perlu_cek_share(),
        t.pasti_wrong
    );
}

fn header(title: &str) {
    println!("\n{title}\n");
    println!(
        "| {:<22} | {:>5} | {:>5} | {:>8} | {:>9} | {:>17} |",
        "", "entri", "tepat", "akurasi", "perlu cek", "pasti tapi salah"
    );
    println!(
        "|{:-<24}|{:->7}|{:->7}|{:->10}|{:->11}|{:->19}|",
        "", ":", ":", ":", ":", ":"
    );
}

fn main() {
    let wrong = std::env::args().any(|a| a == "--wrong");
    let results: Vec<(Script, Vec<Outcome>)> = Script::ALL.into_iter().map(|s| (s, run(s))).collect();

    header("Per aksara");
    for (script, outcomes) in &results {
        row(name(*script), Tally::of(outcomes));
    }
    row("Semua", Tally::of(results.iter().flat_map(|(_, o)| o)));

    for (script, outcomes) in &results {
        header(&format!("{} per kategori", name(*script)));
        for category in Category::ALL {
            row(
                category.label(),
                Tally::of(outcomes.iter().filter(|o| o.entry.category == category)),
            );
        }
        row(
            "memakai leksikon",
            Tally::of(outcomes.iter().filter(|o| o.lexicon)),
        );
        row(
            "tanpa leksikon",
            Tally::of(outcomes.iter().filter(|o| !o.lexicon)),
        );
    }

    if wrong {
        for (script, outcomes) in &results {
            println!("\nSalah, {}:", name(*script));
            for o in outcomes.iter().filter(|o| !o.exact()) {
                println!(
                    "  {} [{}, {}]\n    dapat: {}\n    harus: {}",
                    o.entry.latin,
                    o.entry.category.label(),
                    if o.perlu_cek { "perlu cek" } else { "pasti" },
                    describe(*script, &o.got),
                    describe(*script, &o.entry.expected)
                );
            }
        }
    }
}
