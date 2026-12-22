//! Sign names used by the hand-written test data, so the TSV files stay
//! readable without a font for the scripts.

use nawala_core::Script;

const JAWA: &[(&str, u32)] = &[
    ("ha", 0xA9B2),
    ("na", 0xA9A4),
    ("ca", 0xA995),
    ("ra", 0xA9AB),
    ("ka", 0xA98F),
    ("da", 0xA9A2),
    ("ta", 0xA9A0),
    ("sa", 0xA9B1),
    ("wa", 0xA9AE),
    ("la", 0xA9AD),
    ("pa", 0xA9A5),
    ("dha", 0xA99D),
    ("ja", 0xA997),
    ("ya", 0xA9AA),
    ("nya", 0xA99A),
    ("ma", 0xA9A9),
    ("ga", 0xA992),
    ("ba", 0xA9A7),
    ("tha", 0xA99B),
    ("nga", 0xA994),
    ("wulu", 0xA9B6),
    ("suku", 0xA9B8),
    ("taling", 0xA9BA),
    ("tarung", 0xA9B4),
    ("pepet", 0xA9BC),
    ("cakra", 0xA9BF),
    ("pengkal", 0xA9BE),
    ("keret", 0xA9BD),
    ("pangkon", 0xA9C0),
    ("cecak", 0xA981),
    ("layar", 0xA982),
    ("wignyan", 0xA983),
    ("pacerek", 0xA989),
    ("ngalelet", 0xA98A),
    ("cecaktelu", 0xA9B3),
    ("lingsa", 0xA9C8),
    ("lungsi", 0xA9C9),
    ("pangkat", 0xA9C7),
];

const SUNDA: &[(&str, u32)] = &[
    ("ka", 0x1B8A),
    ("ga", 0x1B8C),
    ("nga", 0x1B8D),
    ("ca", 0x1B8E),
    ("ja", 0x1B8F),
    ("za", 0x1B90),
    ("nya", 0x1B91),
    ("ta", 0x1B92),
    ("da", 0x1B93),
    ("na", 0x1B94),
    ("pa", 0x1B95),
    ("fa", 0x1B96),
    ("va", 0x1B97),
    ("ba", 0x1B98),
    ("ma", 0x1B99),
    ("ya", 0x1B9A),
    ("ra", 0x1B9B),
    ("la", 0x1B9C),
    ("wa", 0x1B9D),
    ("sa", 0x1B9E),
    ("ha", 0x1BA0),
    ("kha", 0x1BAE),
    ("sya", 0x1BAF),
    ("swara-a", 0x1B83),
    ("swara-i", 0x1B84),
    ("swara-u", 0x1B85),
    ("swara-é", 0x1B86),
    ("swara-o", 0x1B87),
    ("swara-e", 0x1B88),
    ("swara-eu", 0x1B89),
    ("panyecek", 0x1B80),
    ("panglayar", 0x1B81),
    ("pangwisad", 0x1B82),
    ("pamingkal", 0x1BA1),
    ("panyakra", 0x1BA2),
    ("panyiku", 0x1BA3),
    ("panghulu", 0x1BA4),
    ("panyuku", 0x1BA5),
    ("panaelaeng", 0x1BA6),
    ("panolong", 0x1BA7),
    ("pamepet", 0x1BA8),
    ("paneuleung", 0x1BA9),
    ("pamaeh", 0x1BAA),
    ("|", 0x7C),
    (",", 0x2C),
    (".", 0x2E),
];

const BALI: &[(&str, u32)] = &[
    ("ha", 0x1B33),
    ("na", 0x1B26),
    ("ca", 0x1B18),
    ("ra", 0x1B2D),
    ("ka", 0x1B13),
    ("da", 0x1B24),
    ("ta", 0x1B22),
    ("sa", 0x1B32),
    ("wa", 0x1B2F),
    ("la", 0x1B2E),
    ("ma", 0x1B2B),
    ("ga", 0x1B15),
    ("ba", 0x1B29),
    ("nga", 0x1B17),
    ("pa", 0x1B27),
    ("ja", 0x1B1A),
    ("ya", 0x1B2C),
    ("nya", 0x1B1C),
    ("ulu", 0x1B36),
    ("suku", 0x1B38),
    ("taling", 0x1B3E),
    ("tedung-o", 0x1B40),
    ("pepet", 0x1B42),
    ("adeg", 0x1B44),
    ("rerekan", 0x1B34),
    ("cecek", 0x1B02),
    ("surang", 0x1B03),
    ("bisah", 0x1B04),
    ("siki", 0x1B5E),
    ("pareren", 0x1B5F),
];

fn table(script: Script) -> (&'static [(&'static str, u32)], u32) {
    match script {
        Script::Jawa => (JAWA, 0xA9D0),
        Script::Sunda => (SUNDA, 0x1BB0),
        Script::Bali => (BALI, 0x1B50),
    }
}

/// The character for a sign name; `d0`..`d9` are the script's digits.
///
/// # Panics
/// On a name the table does not know, so a typo in the data fails loudly.
#[must_use]
pub fn char_of(script: Script, name: &str) -> char {
    let (names, zero) = table(script);
    let code = names
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, c)| c)
        .or_else(|| {
            let n = name.strip_prefix('d')?.parse::<u32>().ok()?;
            (n < 10).then_some(zero + n)
        })
        .unwrap_or_else(|| panic!("unknown {script:?} sign {name}"));
    char::from_u32(code).unwrap_or_else(|| panic!("bad code point for {name}"))
}

/// The name of a character, or its code point when the table has no name.
#[must_use]
pub fn name_of(script: Script, c: char) -> String {
    let (names, zero) = table(script);
    let code = u32::from(c);
    if let Some((n, _)) = names.iter().find(|&&(_, x)| x == code) {
        return (*n).to_owned();
    }
    if (zero..zero + 10).contains(&code) {
        return format!("d{}", code - zero);
    }
    format!("U+{code:04X}")
}

/// Space-separated sign names to text.
#[must_use]
pub fn parse(script: Script, names: &str) -> String {
    names.split_whitespace().map(|n| char_of(script, n)).collect()
}

/// Text to space-separated sign names, for failure messages.
#[must_use]
pub fn describe(script: Script, text: &str) -> String {
    text.chars()
        .map(|c| name_of(script, c))
        .collect::<Vec<_>>()
        .join(" ")
}
