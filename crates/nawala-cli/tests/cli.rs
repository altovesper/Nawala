//! Runs the `nawala` binary the way a user would.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use nawala_core::{Options, Script, Spacing};

fn nawala(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nawala"))
        .args(args)
        .output()
        .expect("run nawala")
}

fn nawala_stdin(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nawala"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run nawala");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("wait")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).expect("stderr is UTF-8")
}

fn data(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
        .display()
        .to_string()
}

fn fresh_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn expected(text: &str, spacing: Spacing) -> String {
    nawala_core::transliterate(
        text,
        &Options {
            script: Script::Jawa,
            spacing,
            e_choices: Vec::new(),
        },
    )
    .text
}

#[test]
fn tulis_prints_aksara() {
    let out = nawala(&["tulis", "Toko", "Roti"]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&out),
        format!("{}\n", expected("Toko Roti", Spacing::Continuous))
    );
}

#[test]
fn tulis_keeps_spaces_on_request() {
    let out = nawala(&["tulis", "--spasi", "--aksara", "jawa", "Toko Roti"]);
    assert_eq!(stdout(&out).trim_end(), expected("Toko Roti", Spacing::Keep));
    assert!(stdout(&out).contains(' '));
}

#[test]
fn tulis_notes_ambiguous_e_on_stderr() {
    let out = nawala(&["tulis", "Toko Mentari"]);
    assert!(out.status.success());
    let err = stderr(&out);
    assert!(err.contains("perlu cek"), "{err}");
    assert!(err.contains("kolom 7, \"Mentari\""), "{err}");
}

#[test]
fn tulis_is_quiet_when_certain() {
    let out = nawala(&["tulis", "Warung Kopi"]);
    assert_eq!(stderr(&out), "");
}

#[test]
fn tulis_json_has_the_full_result() {
    let out = nawala(&["tulis", "--json", "Pasar Kembang"]);
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).expect("valid JSON");
    assert_eq!(value["text"], expected("Pasar Kembang", Spacing::Continuous));
    assert_eq!(value["confidence"], "perlu_cek");
    assert!(value["segments"].as_array().is_some_and(|s| !s.is_empty()));
    assert!(value["guideline"].as_str().is_some_and(|g| !g.is_empty()));
}

#[test]
fn tulis_reads_stdin_line_by_line() {
    let out = nawala_stdin(&["tulis", "-"], "Toko Roti\r\nWarung Kopi\n");
    let lines: Vec<String> = stdout(&out).lines().map(str::to_owned).collect();
    assert_eq!(
        lines,
        [
            expected("Toko Roti", Spacing::Continuous),
            expected("Warung Kopi", Spacing::Continuous)
        ]
    );
}

#[test]
fn baca_round_trips_through_stdin() {
    let aksara = expected("toko roti", Spacing::Keep);
    let out = nawala_stdin(&["baca", "-"], &aksara);
    assert!(out.status.success());
    assert_eq!(stdout(&out).trim_end(), "toko roti");
}

#[test]
fn unknown_aksara_is_refused() {
    let out = nawala(&["tulis", "--aksara", "latin", "Toko"]);
    assert!(!out.status.success());
}

#[test]
fn versi_prints_the_version() {
    let out = nawala(&["versi"]);
    assert_eq!(stdout(&out), format!("nawala {}\n", nawala_core::VERSION));
}

#[test]
fn papan_writes_one_svg_per_row_and_an_index() {
    let dir = fresh_dir("papan-ok");
    let out = nawala(&[
        "papan",
        &data("daftar.csv"),
        "--keluaran",
        &dir.display().to_string(),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).starts_with("7 papan ditulis"));

    let mut index = csv::Reader::from_path(dir.join("index.csv")).expect("index.csv");
    assert_eq!(
        index.headers().expect("headers"),
        vec!["nama", "aksara", "keyakinan", "berkas"]
    );
    let rows: Vec<csv::StringRecord> = index.records().map(|r| r.expect("row")).collect();
    assert_eq!(rows.len(), 7);
    assert_eq!(&rows[0][0], "Kantor Kelurahan Sukamaju");
    assert_eq!(&rows[0][3], "kantor-kelurahan-sukamaju.svg");
    // The repeated name gets its own file.
    assert_eq!(&rows[4][3], "toko-roti-mentari-2.svg");
    for row in &rows {
        assert!(matches!(&row[2], "pasti" | "perlu cek"));
        let svg = fs::read_to_string(dir.join(&row[3])).expect("svg written");
        for word in row[1].split(' ') {
            assert!(
                svg.contains(&nawala_render::escape(word)),
                "aksara missing from {}",
                &row[3]
            );
        }
    }
    let long = rows
        .iter()
        .find(|r| r[0].chars().count() == 60)
        .expect("60-character row");
    let svg = fs::read_to_string(dir.join(&long[3])).expect("svg");
    assert!(svg.matches("xml:lang=\"id\"").count() >= 2);
}

#[test]
fn papan_output_does_not_depend_on_thread_timing() {
    let a = fresh_dir("papan-a");
    let b = fresh_dir("papan-b");
    for dir in [&a, &b] {
        let out = nawala(&[
            "papan",
            &data("daftar.csv"),
            "--keluaran",
            &dir.display().to_string(),
        ]);
        assert!(out.status.success());
    }
    assert_eq!(
        fs::read(a.join("index.csv")).expect("a"),
        fs::read(b.join("index.csv")).expect("b")
    );
}

#[test]
fn papan_reports_bad_rows_with_line_numbers() {
    let dir = fresh_dir("papan-bad");
    let out = nawala(&[
        "papan",
        &data("salah.csv"),
        "--keluaran",
        &dir.display().to_string(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("baris 3: kolom nama kosong"), "{err}");
    assert!(
        err.contains("baris 4: jenis papan \"gudang\" tidak dikenal"),
        "{err}"
    );
    assert!(err.contains("baris 5: kolom jenis kosong"), "{err}");
    assert!(!err.contains("panicked"));
    let index = fs::read_to_string(dir.join("index.csv")).expect("index.csv");
    assert_eq!(index.lines().count(), 3, "header and the two good rows");
}

#[test]
fn papan_needs_the_header_columns() {
    let dir = fresh_dir("papan-header");
    let out = nawala_stdin(
        &["papan", "-", "--keluaran", &dir.display().to_string()],
        "nama,ukuran\nToko Roti,besar\n",
    );
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("kolom \"jenis\" tidak ada"));
}

#[test]
fn papan_reports_a_missing_file() {
    let dir = fresh_dir("papan-missing");
    let out = nawala(&[
        "papan",
        &data("tidak-ada.csv"),
        "--keluaran",
        &dir.display().to_string(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("tidak bisa membuka"));
}

#[test]
fn periksa_explains_and_fixes_a_wrong_order() {
    // taling typed before its consonant (visual order) instead of after it
    let wrong = "\u{A9BA}\u{A98F}";
    let out = nawala(&["periksa", wrong]);
    assert_eq!(out.status.code(), Some(1));
    let text = stdout(&out);
    assert!(text.contains("JW-ORD"), "{text}");
    assert!(text.contains("baris 1, kolom 1"), "{text}");

    let fixed = nawala(&["periksa", "--perbaiki", wrong]);
    assert!(fixed.status.success());
    assert_eq!(stdout(&fixed).trim_end(), "\u{A98F}\u{A9BA}");
}

#[test]
fn periksa_is_quiet_on_correct_text() {
    let good = nawala_core::transliterate(
        "Bali",
        &Options {
            script: Script::Bali,
            ..Options::default()
        },
    )
    .text;
    let out = nawala(&["periksa", "--aksara", "bali", &good]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(stdout(&out).contains("Tidak ada kesalahan"));
}

#[test]
fn tulis_supports_sunda_and_bali() {
    for (aksara, script) in [("sunda", Script::Sunda), ("bali", Script::Bali)] {
        let out = nawala(&["tulis", "--aksara", aksara, "kopi"]);
        assert!(out.status.success());
        let want = nawala_core::transliterate(
            "kopi",
            &Options {
                script,
                spacing: Spacing::Continuous,
                ..Options::default()
            },
        )
        .text;
        assert_eq!(stdout(&out).trim_end(), want);
    }
}
