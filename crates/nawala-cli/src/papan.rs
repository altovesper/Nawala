//! `nawala papan`: one SVG signboard per CSV row, plus an `index.csv`.
//!
//! Rows are read one at a time and rendered on all cores. File names are
//! assigned while reading, in row order, so the output is the same no
//! matter which thread finishes first.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use nawala_core::{Confidence, Options, Script, Spacing};
use nawala_render::{Layout, Sign, SignKind, render};
use rayon::iter::{ParallelBridge, ParallelIterator};

use crate::{Failure, print};

/// Longest file name stem, so paths stay short on Windows.
const SLUG_MAX: usize = 60;

/// Names Windows refuses as file names.
const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9",
    "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// A valid row waiting to be rendered.
#[derive(Debug)]
struct Job {
    line: u64,
    name: String,
    kind: SignKind,
    file: String,
}

/// A rendered sign, as listed in `index.csv`.
#[derive(Debug)]
struct Done {
    line: u64,
    name: String,
    aksara: String,
    confidence: Confidence,
    file: String,
}

/// A row that could not be turned into a sign.
#[derive(Debug)]
struct Bad {
    line: u64,
    message: String,
}

pub(crate) fn run(list: &Path, out_dir: &Path, script: Script) -> Result<(), Failure> {
    let source: Box<dyn Read + Send> = if list.as_os_str() == "-" {
        Box::new(io::stdin())
    } else {
        let file = fs::File::open(list)
            .map_err(|e| Failure::input(format!("tidak bisa membuka {}: {e}", list.display())))?;
        Box::new(io::BufReader::new(file))
    };
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(source);
    let headers = reader
        .headers()
        .map_err(|e| Failure::input(format!("baris 1: judul kolom tidak terbaca: {e}")))?
        .clone();
    let column =
        |wanted: &str| {
            headers
            .iter()
            .position(|h| h.trim_start_matches('\u{feff}').trim().eq_ignore_ascii_case(wanted))
            .ok_or_else(|| {
                Failure::input(format!(
                    "baris 1: kolom \"{wanted}\" tidak ada; baris pertama harus berisi judul kolom nama,jenis"
                ))
            })
        };
    let name_col = column("nama")?;
    let kind_col = column("jenis")?;

    fs::create_dir_all(out_dir)
        .map_err(|e| Failure::input(format!("tidak bisa membuat folder {}: {e}", out_dir.display())))?;

    let rows = rows(reader, name_col, kind_col);
    let results: Vec<Result<Done, Bad>> = rows
        .par_bridge()
        .map(|row| row.and_then(|job| draw(job, out_dir, script)))
        .collect();

    let mut done: Vec<Done> = Vec::new();
    let mut bad: Vec<Bad> = Vec::new();
    for result in results {
        match result {
            Ok(d) => done.push(d),
            Err(b) => bad.push(b),
        }
    }
    done.sort_by_key(|d| d.line);
    bad.sort_by_key(|b| b.line);

    if done.is_empty() && bad.is_empty() {
        return Err(Failure::input(format!(
            "{} tidak berisi baris data setelah judul kolom",
            list.display()
        )));
    }
    write_index(out_dir, &done)?;

    for b in &bad {
        eprintln!("baris {}: {}", b.line, b.message);
    }
    print(&format!("{} papan ditulis ke {}", done.len(), out_dir.display()))?;
    if bad.is_empty() {
        Ok(())
    } else {
        Err(Failure {
            message: format!(
                "{} baris dilewati; perbaiki baris di atas lalu jalankan lagi",
                bad.len()
            ),
            code: 1,
        })
    }
}

/// Reads rows one by one, checking each and giving it a unique file name.
fn rows<R: Read>(
    mut reader: csv::Reader<R>,
    name_col: usize,
    kind_col: usize,
) -> impl Iterator<Item = Result<Job, Bad>> {
    let mut taken: HashMap<String, u32> = HashMap::new();
    let mut record = csv::StringRecord::new();
    let mut finished = false;
    std::iter::from_fn(move || {
        if finished {
            return None;
        }
        match reader.read_record(&mut record) {
            Ok(false) => {
                finished = true;
                None
            }
            Ok(true) => {
                let line = record.position().map_or(0, csv::Position::line);
                Some(check(&record, line, name_col, kind_col).map(|(name, kind)| {
                    let file = unique(&mut taken, &slug(&name));
                    Job {
                        line,
                        name,
                        kind,
                        file,
                    }
                }))
            }
            Err(e) => {
                let line = e.position().map_or(0, csv::Position::line);
                let message = match e.kind() {
                    csv::ErrorKind::Utf8 { .. } => {
                        "isi baris bukan teks UTF-8; simpan ulang berkas sebagai CSV UTF-8".to_owned()
                    }
                    csv::ErrorKind::Io(io) => {
                        // The source is gone; nothing more can be read.
                        finished = true;
                        format!("gagal membaca berkas: {io}")
                    }
                    _ => format!("baris tidak terbaca: {e}"),
                };
                Some(Err(Bad { line, message }))
            }
        }
    })
}

fn check(
    record: &csv::StringRecord,
    line: u64,
    name_col: usize,
    kind_col: usize,
) -> Result<(String, SignKind), Bad> {
    let bad = |message: String| Bad { line, message };
    let name = record.get(name_col).unwrap_or("").trim();
    if name.is_empty() {
        return Err(bad("kolom nama kosong".to_owned()));
    }
    let kind_text = record.get(kind_col).unwrap_or("").trim();
    if kind_text.is_empty() {
        return Err(bad(
            "kolom jenis kosong; isi dengan kantor, sekolah, toko, atau jalan".to_owned(),
        ));
    }
    let kind = kind_text.parse::<SignKind>().map_err(|e| bad(e.to_string()))?;
    Ok((name.to_owned(), kind))
}

fn draw(job: Job, out_dir: &Path, script: Script) -> Result<Done, Bad> {
    let options = Options {
        script,
        spacing: Spacing::Keep,
        e_choices: Vec::new(),
    };
    let result = nawala_core::transliterate(&job.name, &options);
    let sign = Sign {
        latin: job.name.clone(),
        aksara: result.text.clone(),
        kind: job.kind,
        script,
    };
    let svg = render(&sign, &Layout::for_kind(job.kind));
    let path = out_dir.join(&job.file);
    fs::write(&path, svg).map_err(|e| Bad {
        line: job.line,
        message: format!("tidak bisa menulis {}: {e}", path.display()),
    })?;
    Ok(Done {
        line: job.line,
        name: job.name,
        aksara: result.text,
        confidence: result.confidence,
        file: job.file,
    })
}

fn write_index(out_dir: &Path, done: &[Done]) -> Result<(), Failure> {
    let path = out_dir.join("index.csv");
    let fail =
        |e: &dyn std::fmt::Display| Failure::input(format!("tidak bisa menulis {}: {e}", path.display()));
    let mut writer = csv::Writer::from_path(&path).map_err(|e| fail(&e))?;
    writer
        .write_record(["nama", "aksara", "keyakinan", "berkas"])
        .map_err(|e| fail(&e))?;
    for d in done {
        let confidence = match d.confidence {
            Confidence::Pasti => "pasti",
            Confidence::PerluCek => "perlu cek",
        };
        writer
            .write_record([d.name.as_str(), d.aksara.as_str(), confidence, d.file.as_str()])
            .map_err(|e| fail(&e))?;
    }
    writer.flush().map_err(|e| fail(&e))
}

/// Lowercase ASCII file stem: letters and digits joined by `-`.
fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à'..='å' => 'a',
            'è'..='ë' | 'ě' => 'e',
            'ì'..='ï' => 'i',
            'ò'..='ö' => 'o',
            'ù'..='ü' => 'u',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c);
            if out.len() >= SLUG_MAX {
                break;
            }
        } else {
            dash = true;
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        "papan".to_owned()
    } else if RESERVED.contains(&out.as_str()) {
        format!("{out}-papan")
    } else {
        out
    }
}

/// Adds `-2`, `-3`, ... when a stem is already used.
fn unique(taken: &mut HashMap<String, u32>, stem: &str) -> String {
    let mut n = taken.get(stem).copied().unwrap_or(0);
    loop {
        n += 1;
        let candidate = if n == 1 {
            stem.to_owned()
        } else {
            format!("{stem}-{n}")
        };
        if !taken.contains_key(&candidate) {
            taken.insert(stem.to_owned(), n);
            taken.insert(candidate.clone(), 1);
            return format!("{candidate}.svg");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_is_plain_ascii() {
        assert_eq!(slug("Kantor Kelurahan Sukamaju"), "kantor-kelurahan-sukamaju");
        assert_eq!(slug("Toko \"Rasa\" & Saé"), "toko-rasa-sae");
        assert_eq!(slug("ꦲꦏ꧀ꦱꦫ"), "papan");
        assert_eq!(slug("Con"), "con-papan");
        assert!(slug(&"panjang ".repeat(20)).len() <= SLUG_MAX);
    }

    #[test]
    fn unique_numbers_repeats() {
        let mut taken = HashMap::new();
        assert_eq!(unique(&mut taken, "toko"), "toko.svg");
        assert_eq!(unique(&mut taken, "toko"), "toko-2.svg");
        assert_eq!(unique(&mut taken, "toko-2"), "toko-2-2.svg");
        assert_eq!(unique(&mut taken, "toko"), "toko-3.svg");
    }
}
