//! The evaluation sets in `testdata/eval/`, kept apart from the gold sets so
//! rule changes are not tuned against the data that measures them.

use nawala_core::{ChoiceSource, Confidence, Options, Script, transliterate};

use super::signs;

/// What kind of text an entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Word,
    Place,
    Person,
    Loanword,
    Number,
    Sentence,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Word,
        Category::Place,
        Category::Person,
        Category::Loanword,
        Category::Number,
        Category::Sentence,
    ];

    fn parse(code: &str) -> Self {
        match code {
            "word" => Category::Word,
            "place" => Category::Place,
            "person" => Category::Person,
            "loan" => Category::Loanword,
            "number" => Category::Number,
            "sentence" => Category::Sentence,
            other => panic!("unknown category {other}"),
        }
    }

    /// Label for reports, in Indonesian like the rest of the docs.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Category::Word => "kata umum",
            Category::Place => "nama tempat",
            Category::Person => "nama orang",
            Category::Loanword => "kata serapan",
            Category::Number => "angka",
            Category::Sentence => "kalimat",
        }
    }
}

/// One line of an evaluation set.
#[derive(Debug, Clone)]
pub struct Entry {
    pub latin: String,
    pub expected: String,
    pub category: Category,
}

/// An entry with what the engine wrote for it.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub entry: Entry,
    pub got: String,
    pub perlu_cek: bool,
    /// At least one `e` was decided by the lexicon.
    pub lexicon: bool,
}

impl Outcome {
    #[must_use]
    pub fn exact(&self) -> bool {
        self.got == self.entry.expected
    }
}

fn data(script: Script) -> &'static str {
    match script {
        Script::Jawa => include_str!("../../../../testdata/eval/jawa.tsv"),
        Script::Sunda => include_str!("../../../../testdata/eval/sunda.tsv"),
        Script::Bali => include_str!("../../../../testdata/eval/bali.tsv"),
    }
}

/// Entries of one script's evaluation set.
///
/// # Panics
/// On a malformed line.
#[must_use]
pub fn entries(script: Script) -> Vec<Entry> {
    data(script)
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            assert_eq!(cols.len(), 3, "{script:?}: expected three columns in {l:?}");
            Entry {
                latin: cols[0].to_owned(),
                expected: signs::parse(script, cols[1]),
                category: Category::parse(cols[2]),
            }
        })
        .collect()
}

/// Runs the engine with default options over one script's set.
#[must_use]
pub fn run(script: Script) -> Vec<Outcome> {
    let options = Options {
        script,
        ..Options::default()
    };
    entries(script)
        .into_iter()
        .map(|entry| {
            let t = transliterate(&entry.latin, &options);
            Outcome {
                got: t.text,
                perlu_cek: t.confidence == Confidence::PerluCek,
                lexicon: t.choices.iter().any(|c| c.source == ChoiceSource::Lexicon),
                entry,
            }
        })
        .collect()
}

/// Counts over a group of outcomes.
#[derive(Debug, Clone, Copy, Default)]
pub struct Tally {
    pub total: u32,
    pub exact: u32,
    pub perlu_cek: u32,
    /// Wrong but marked pasti: the errors a reader is not warned about.
    pub pasti_wrong: u32,
}

impl Tally {
    #[must_use]
    pub fn of<'a>(outcomes: impl IntoIterator<Item = &'a Outcome>) -> Self {
        let mut t = Tally::default();
        for o in outcomes {
            t.total += 1;
            t.exact += u32::from(o.exact());
            t.perlu_cek += u32::from(o.perlu_cek);
            t.pasti_wrong += u32::from(!o.perlu_cek && !o.exact());
        }
        t
    }

    /// Exact-match accuracy in percent.
    #[must_use]
    pub fn accuracy(&self) -> f64 {
        percent(self.exact, self.total)
    }

    /// Share of results marked perlu cek, in percent.
    #[must_use]
    pub fn perlu_cek_share(&self) -> f64 {
        percent(self.perlu_cek, self.total)
    }
}

fn percent(part: u32, whole: u32) -> f64 {
    if whole == 0 {
        0.0
    } else {
        f64::from(part) * 100.0 / f64::from(whole)
    }
}
