//! Gold set checks: `testdata/jawa.tsv` is written by hand, independent of the engine.

use nawala_core::{Options, Script, read, transliterate};

fn sign(name: &str) -> char {
    let code = match name {
        "ha" => 0xA9B2,
        "na" => 0xA9A4,
        "ca" => 0xA995,
        "ra" => 0xA9AB,
        "ka" => 0xA98F,
        "da" => 0xA9A2,
        "ta" => 0xA9A0,
        "sa" => 0xA9B1,
        "wa" => 0xA9AE,
        "la" => 0xA9AD,
        "pa" => 0xA9A5,
        "dha" => 0xA99D,
        "ja" => 0xA997,
        "ya" => 0xA9AA,
        "nya" => 0xA99A,
        "ma" => 0xA9A9,
        "ga" => 0xA992,
        "ba" => 0xA9A7,
        "tha" => 0xA99B,
        "nga" => 0xA994,
        "wulu" => 0xA9B6,
        "suku" => 0xA9B8,
        "taling" => 0xA9BA,
        "tarung" => 0xA9B4,
        "pepet" => 0xA9BC,
        "cakra" => 0xA9BF,
        "pengkal" => 0xA9BE,
        "keret" => 0xA9BD,
        "pangkon" => 0xA9C0,
        "cecak" => 0xA981,
        "layar" => 0xA982,
        "wignyan" => 0xA983,
        "pacerek" => 0xA989,
        "ngalelet" => 0xA98A,
        "cecaktelu" => 0xA9B3,
        "lingsa" => 0xA9C8,
        "lungsi" => 0xA9C9,
        "pangkat" => 0xA9C7,
        d if d.len() == 2 && d.starts_with('d') => 0xA9D0 + d[1..].parse::<u32>().unwrap(),
        other => panic!("unknown sign name {other}"),
    };
    char::from_u32(code).unwrap()
}

fn cases() -> Vec<(String, String, bool)> {
    include_str!("../../../testdata/jawa.tsv")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            let expected = cols[1].split_whitespace().map(sign).collect();
            (cols[0].to_owned(), expected, cols[2] == "y")
        })
        .collect()
}

#[test]
fn latin_to_jawa_matches_the_gold_set() {
    let all = cases();
    let failures: Vec<String> = all
        .iter()
        .filter_map(|(latin, expected, _)| {
            let got = transliterate(latin, &Options::default()).text;
            (&got != expected).then(|| format!("{latin}: got {got:?}, want {expected:?}"))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} wrong:\n{}",
        failures.len(),
        all.len(),
        failures.join("\n")
    );
}

#[test]
fn reading_back_gives_the_latin() {
    for (latin, aksara, round_trip) in cases() {
        if round_trip {
            let normal = latin.to_lowercase().replace('è', "é");
            assert_eq!(read(&aksara, Script::Jawa).text, normal, "{latin}");
        }
    }
}
