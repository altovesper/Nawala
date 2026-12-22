//! Gold set checks: `testdata/*.tsv` are written by hand, independent of the engine.

use nawala_core::{Options, Script, check, read, transliterate};

fn digit(name: &str, zero: u32) -> Option<u32> {
    let n = name.strip_prefix('d')?.parse::<u32>().ok()?;
    (n < 10).then_some(zero + n)
}

fn jawa(name: &str) -> u32 {
    match name {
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
        other => digit(other, 0xA9D0).unwrap_or_else(|| panic!("unknown jawa sign {other}")),
    }
}

fn sunda(name: &str) -> u32 {
    match name {
        "ka" => 0x1B8A,
        "ga" => 0x1B8C,
        "nga" => 0x1B8D,
        "ca" => 0x1B8E,
        "ja" => 0x1B8F,
        "za" => 0x1B90,
        "nya" => 0x1B91,
        "ta" => 0x1B92,
        "da" => 0x1B93,
        "na" => 0x1B94,
        "pa" => 0x1B95,
        "fa" => 0x1B96,
        "va" => 0x1B97,
        "ba" => 0x1B98,
        "ma" => 0x1B99,
        "ya" => 0x1B9A,
        "ra" => 0x1B9B,
        "la" => 0x1B9C,
        "wa" => 0x1B9D,
        "sa" => 0x1B9E,
        "ha" => 0x1BA0,
        "swara-a" => 0x1B83,
        "swara-i" => 0x1B84,
        "swara-u" => 0x1B85,
        "swara-é" => 0x1B86,
        "swara-o" => 0x1B87,
        "swara-e" => 0x1B88,
        "swara-eu" => 0x1B89,
        "panyecek" => 0x1B80,
        "panglayar" => 0x1B81,
        "pangwisad" => 0x1B82,
        "pamingkal" => 0x1BA1,
        "panyakra" => 0x1BA2,
        "panyiku" => 0x1BA3,
        "panghulu" => 0x1BA4,
        "panyuku" => 0x1BA5,
        "panaelaeng" => 0x1BA6,
        "panolong" => 0x1BA7,
        "pamepet" => 0x1BA8,
        "paneuleung" => 0x1BA9,
        "pamaeh" => 0x1BAA,
        "|" => u32::from('|'),
        "," => u32::from(','),
        "." => u32::from('.'),
        other => digit(other, 0x1BB0).unwrap_or_else(|| panic!("unknown sunda sign {other}")),
    }
}

fn bali(name: &str) -> u32 {
    match name {
        "ha" => 0x1B33,
        "na" => 0x1B26,
        "ca" => 0x1B18,
        "ra" => 0x1B2D,
        "ka" => 0x1B13,
        "da" => 0x1B24,
        "ta" => 0x1B22,
        "sa" => 0x1B32,
        "wa" => 0x1B2F,
        "la" => 0x1B2E,
        "ma" => 0x1B2B,
        "ga" => 0x1B15,
        "ba" => 0x1B29,
        "nga" => 0x1B17,
        "pa" => 0x1B27,
        "ja" => 0x1B1A,
        "ya" => 0x1B2C,
        "nya" => 0x1B1C,
        "ulu" => 0x1B36,
        "suku" => 0x1B38,
        "taling" => 0x1B3E,
        "tedung-o" => 0x1B40,
        "pepet" => 0x1B42,
        "adeg" => 0x1B44,
        "rerekan" => 0x1B34,
        "cecek" => 0x1B02,
        "surang" => 0x1B03,
        "bisah" => 0x1B04,
        "siki" => 0x1B5E,
        "pareren" => 0x1B5F,
        other => digit(other, 0x1B50).unwrap_or_else(|| panic!("unknown bali sign {other}")),
    }
}

fn cases(script: Script) -> Vec<(String, String, bool)> {
    let (data, sign): (&str, fn(&str) -> u32) = match script {
        Script::Jawa => (include_str!("../../../testdata/jawa.tsv"), jawa),
        Script::Sunda => (include_str!("../../../testdata/sunda.tsv"), sunda),
        Script::Bali => (include_str!("../../../testdata/bali.tsv"), bali),
    };
    data.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            let expected = cols[1]
                .split_whitespace()
                .map(|n| char::from_u32(sign(n)).unwrap())
                .collect();
            (cols[0].to_owned(), expected, cols[2] == "y")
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
    for script in [Script::Jawa] {
        for (latin, aksara, round_trip) in cases(script) {
            if round_trip {
                let normal = latin.to_lowercase().replace('è', "é").replace('ê', "e");
                assert_eq!(read(&aksara, script).text, normal, "{script:?} {latin}");
            }
        }
    }
}
