//! `nawala`: write and read Nusantara scripts from the command line.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use nawala_core::{ChoiceKind, Confidence, EVowel, Options, Script, Spacing, Transliteration};

mod papan;

#[derive(Debug, Parser)]
#[command(
    name = "nawala",
    version = nawala_core::VERSION,
    about = "Tulis dan baca aksara Nusantara dari baris perintah.",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Latin ke aksara.
    Tulis {
        /// Aksara tujuan.
        #[arg(long, value_enum, default_value_t = Aksara::Jawa)]
        aksara: Aksara,
        /// Pertahankan spasi antarkata (untuk papan nama dan pembaca pemula).
        #[arg(long)]
        spasi: bool,
        /// Cetak hasil lengkap sebagai JSON: segmen, pilihan, keyakinan, pedoman.
        #[arg(long)]
        json: bool,
        /// Teks Latin, atau `-` untuk membaca dari stdin.
        #[arg(required = true, num_args = 1..)]
        teks: Vec<String>,
    },
    /// Aksara ke Latin.
    Baca {
        /// Aksara masukan.
        #[arg(long, value_enum, default_value_t = Aksara::Jawa)]
        aksara: Aksara,
        /// Teks aksara, atau `-` untuk membaca dari stdin.
        #[arg(required = true, num_args = 1..)]
        teks: Vec<String>,
    },
    /// Buat pratinjau papan nama SVG dari daftar CSV (kolom: nama,jenis).
    Papan {
        /// Berkas CSV, atau `-` untuk membaca dari stdin.
        daftar: PathBuf,
        /// Folder tujuan untuk berkas SVG dan index.csv.
        #[arg(long)]
        keluaran: PathBuf,
        /// Aksara pada papan.
        #[arg(long, value_enum, default_value_t = Aksara::Jawa)]
        aksara: Aksara,
    },
    /// Tampilkan versi.
    Versi,
}

/// Script names accepted on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Aksara {
    Jawa,
}

impl Aksara {
    fn script(self) -> Script {
        match self {
            Self::Jawa => Script::Jawa,
        }
    }
}

/// A failure reported to the user, with the exit code to return.
#[derive(Debug)]
pub(crate) struct Failure {
    pub(crate) message: String,
    pub(crate) code: u8,
}

impl Failure {
    pub(crate) fn input(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 2,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            if !failure.message.is_empty() {
                let _ = writeln!(io::stderr().lock(), "nawala: {}", failure.message);
            }
            ExitCode::from(failure.code)
        }
    }
}

fn run(command: Command) -> Result<(), Failure> {
    match command {
        Command::Tulis {
            aksara,
            spasi,
            json,
            teks,
        } => tulis(aksara.script(), spasi, json, &teks),
        Command::Baca { aksara, teks } => {
            let input = gather(&teks)?;
            let text: Vec<String> = input
                .lines()
                .map(|line| nawala_core::read(line, aksara.script()).text)
                .collect();
            print(&text.join("\n"))
        }
        Command::Papan {
            daftar,
            keluaran,
            aksara,
        } => papan::run(&daftar, &keluaran, aksara.script()),
        Command::Versi => print(&format!("nawala {}", nawala_core::VERSION)),
    }
}

fn tulis(script: Script, spasi: bool, json: bool, teks: &[String]) -> Result<(), Failure> {
    let input = gather(teks)?;
    let options = Options {
        script,
        spacing: if spasi { Spacing::Keep } else { Spacing::Continuous },
        e_choices: Vec::new(),
    };
    let results: Vec<(&str, Transliteration)> = input
        .lines()
        .map(|line| (line, nawala_core::transliterate(line, &options)))
        .collect();
    if json {
        let body = match results.as_slice() {
            [(_, single)] => serde_json::to_string_pretty(single),
            many => serde_json::to_string_pretty(&many.iter().map(|(_, t)| t).collect::<Vec<_>>()),
        }
        .map_err(|e| Failure::input(format!("gagal menyusun JSON: {e}")))?;
        print(&body)?;
    } else {
        let text: Vec<&str> = results.iter().map(|(_, t)| t.text.as_str()).collect();
        print(&text.join("\n"))?;
    }
    let many = results.len() > 1;
    let notes: Vec<String> = results
        .iter()
        .enumerate()
        .flat_map(|(i, (line, t))| {
            e_notes(line, t).into_iter().map(move |note| {
                if many {
                    format!("baris {}, {note}", i + 1)
                } else {
                    note
                }
            })
        })
        .collect();
    if !notes.is_empty() {
        let mut err = io::stderr().lock();
        let _ = writeln!(
            err,
            "perlu cek: huruf e berikut bisa dibaca pepet (ê) atau taling (é)."
        );
        for note in &notes {
            let _ = writeln!(err, "  {note}");
        }
        let _ = writeln!(err, "Tulis ê atau é di teks untuk memastikan pilihannya.");
    }
    Ok(())
}

/// One line per ambiguous `e`: column, word and the spelling chosen.
fn e_notes(line: &str, result: &Transliteration) -> Vec<String> {
    if result.confidence == Confidence::Pasti {
        return Vec::new();
    }
    result
        .choices
        .iter()
        .filter(|c| c.kind == ChoiceKind::EVowel)
        .filter_map(|c| {
            let start = c.latin.start;
            let before = line.get(..start)?;
            let column = before.chars().count() + 1;
            let word_start = before.rfind(char::is_whitespace).map_or(0, |i| i + 1);
            let rest = line.get(word_start..)?;
            let word = rest.split(char::is_whitespace).next().unwrap_or(rest);
            let chosen = match c.chosen {
                EVowel::Pepet => "pepet",
                EVowel::Taling => "taling",
            };
            Some(format!("kolom {column}, \"{word}\": ditulis {chosen}"))
        })
        .collect()
}

/// Joins the arguments, or reads stdin when the only argument is `-`.
fn gather(parts: &[String]) -> Result<String, Failure> {
    if let [only] = parts
        && only == "-"
    {
        let mut buffer = String::new();
        io::stdin()
            .lock()
            .read_to_string(&mut buffer)
            .map_err(|e| Failure::input(format!("gagal membaca stdin (harus teks UTF-8): {e}")))?;
        let trimmed = buffer.trim_end_matches(['\r', '\n']);
        return Ok(trimmed.replace("\r\n", "\n"));
    }
    Ok(parts.join(" "))
}

/// Writes text and a newline to stdout as UTF-8. On a Windows console the
/// standard library hands it to the console as UTF-16, so aksara show up
/// intact; redirected output stays plain UTF-8 bytes.
pub(crate) fn print(text: &str) -> Result<(), Failure> {
    let mut out = io::stdout().lock();
    let written = out
        .write_all(text.as_bytes())
        .and_then(|()| out.write_all(b"\n"))
        .and_then(|()| out.flush());
    match written {
        // A closed pipe (`nawala ... | head`) is not an error for the user.
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
            Err(Failure::input(format!("gagal menulis keluaran: {e}")))
        }
        _ => Ok(()),
    }
}
