//! Throughput of the core on three input sizes: a short sign name, a
//! sentence of about 200 characters and a paragraph of about 10 KB.
//!
//! ```text
//! cargo bench -p nawala-core
//! ```

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use nawala_core::{Options, Script, check, fix_all, read, transliterate};

const NAME: &str = "Kantor Desa Sukamaju";
const SENTENCE: &str = "Pasar Beringharjo di Jalan Malioboro buka setiap hari sejak pagi, menjual \
batik, jamu, dan jajanan pasar untuk warga Yogyakarta serta wisatawan dari Semarang, Solo, Klaten, Wonosobo, \
dan Magelang.";

/// The sentence repeated to at least 10 KB.
fn paragraph() -> String {
    let mut p = String::new();
    while p.len() < 10 * 1024 {
        if !p.is_empty() {
            p.push(' ');
        }
        p.push_str(SENTENCE);
    }
    p
}

fn inputs() -> [(&'static str, String); 3] {
    [
        ("nama", NAME.to_owned()),
        ("kalimat", SENTENCE.to_owned()),
        ("paragraf", paragraph()),
    ]
}

fn options(script: Script) -> Options {
    Options {
        script,
        ..Options::default()
    }
}

fn label(script: Script) -> &'static str {
    match script {
        Script::Jawa => "jawa",
        Script::Sunda => "sunda",
        Script::Bali => "bali",
    }
}

/// Aksara with a safe fix in every word or so: a final sign stored before
/// its vowel (Jawa, Sunda) or a decomposed taling tedung (Bali).
fn misordered(script: Script, aksara: &str) -> String {
    match script {
        Script::Jawa => aksara.replace("\u{A9B6}\u{A981}", "\u{A981}\u{A9B6}"),
        Script::Sunda => aksara.replace("\u{1BA4}\u{1B80}", "\u{1B80}\u{1BA4}"),
        Script::Bali => aksara.replace('\u{1B40}', "\u{1B3E}\u{1B35}"),
    }
}

fn bench_transliterate(c: &mut Criterion) {
    for script in Script::ALL {
        let mut group = c.benchmark_group(format!("transliterate/{}", label(script)));
        let opts = options(script);
        for (size, latin) in inputs() {
            group.throughput(Throughput::Bytes(latin.len() as u64));
            group.bench_with_input(BenchmarkId::from_parameter(size), &latin, |b, latin| {
                b.iter(|| transliterate(black_box(latin), &opts));
            });
        }
        group.finish();
    }
}

fn bench_read(c: &mut Criterion) {
    for script in Script::ALL {
        let mut group = c.benchmark_group(format!("read/{}", label(script)));
        for (size, latin) in inputs() {
            let aksara = transliterate(&latin, &options(script)).text;
            group.throughput(Throughput::Bytes(aksara.len() as u64));
            group.bench_with_input(BenchmarkId::from_parameter(size), &aksara, |b, aksara| {
                b.iter(|| read(black_box(aksara), script));
            });
        }
        group.finish();
    }
}

fn bench_check(c: &mut Criterion) {
    for script in Script::ALL {
        let mut group = c.benchmark_group(format!("check/{}", label(script)));
        for (size, latin) in inputs() {
            let aksara = misordered(script, &transliterate(&latin, &options(script)).text);
            group.throughput(Throughput::Bytes(aksara.len() as u64));
            group.bench_with_input(BenchmarkId::from_parameter(size), &aksara, |b, aksara| {
                b.iter(|| check(black_box(aksara), script));
            });
        }
        group.finish();
    }
}

fn bench_fix_all(c: &mut Criterion) {
    for script in Script::ALL {
        let mut group = c.benchmark_group(format!("fix_all/{}", label(script)));
        for (size, latin) in inputs() {
            let aksara = misordered(script, &transliterate(&latin, &options(script)).text);
            assert!(
                size == "nama" || !check(&aksara, script).is_empty(),
                "{script:?} {size}: the input should have something to fix"
            );
            group.throughput(Throughput::Bytes(aksara.len() as u64));
            group.bench_with_input(BenchmarkId::from_parameter(size), &aksara, |b, aksara| {
                b.iter(|| fix_all(black_box(aksara), script));
            });
        }
        group.finish();
    }
}

criterion_group!(
    benches,
    bench_transliterate,
    bench_read,
    bench_check,
    bench_fix_all
);
criterion_main!(benches);
