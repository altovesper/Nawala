//! Snapshot tests: the SVG for a few fixed signs must not change by accident.

use nawala_core::Script;
use nawala_render::{AKSARA_SCALE, Layout, Sign, SignKind, render};

fn sign(latin: &str, aksara: &str, kind: SignKind) -> Sign {
    Sign {
        latin: latin.to_owned(),
        aksara: aksara.to_owned(),
        kind,
        script: Script::Jawa,
    }
}

fn short() -> Sign {
    // "Toko Roti" with spaces kept.
    sign(
        "Toko Roti",
        "\u{A9A0}\u{A9BA}\u{A9B4}\u{A98F}\u{A9BA}\u{A9B4} \u{A9AB}\u{A9BA}\u{A9B4}\u{A9A0}\u{A9B6}",
        SignKind::Toko,
    )
}

fn long() -> Sign {
    // 60 Latin characters; the aksara is a fixed run of letters per word.
    let latin = "Balai Pertemuan Warga Kampung Sindurejo Wetan Kidul Lor Kali";
    assert_eq!(latin.chars().count(), 60);
    let aksara = latin
        .split(' ')
        .map(|w| "\u{A98F}\u{A9B6}".repeat(w.len().div_ceil(2)))
        .collect::<Vec<_>>()
        .join(" ");
    sign(latin, &aksara, SignKind::Kantor)
}

fn sizes(svg: &str) -> Vec<f64> {
    svg.split("font-size=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next()?.parse().ok())
        .collect()
}

#[test]
fn short_shop_sign() {
    let s = short();
    insta::assert_snapshot!(render(&s, &Layout::for_kind(s.kind)));
}

#[test]
fn sixty_character_name_wraps() {
    let s = long();
    let svg = render(&s, &Layout::for_kind(s.kind));
    assert!(
        svg.matches("xml:lang=\"id\"").count() >= 2,
        "Latin should wrap onto two lines"
    );
    insta::assert_snapshot!(svg);
}

#[test]
fn street_sign_escapes_markup() {
    let s = sign(
        "Gang <Mawar> & \"Melati\"",
        "\u{A997} & \u{A9A9}",
        SignKind::Jalan,
    );
    let svg = render(&s, &Layout::for_kind(s.kind));
    assert!(!svg.contains("<Mawar>"));
    insta::assert_snapshot!(svg);
}

#[test]
fn aksara_is_above_and_larger() {
    for s in [short(), long()] {
        let svg = render(&s, &Layout::for_kind(s.kind));
        let aksara_at = svg.find("Noto Sans Javanese").expect("aksara line");
        let latin_at = svg.find("Hanken Grotesk").expect("Latin line");
        assert!(aksara_at < latin_at);
        let found = sizes(&svg);
        let aksara = found[0];
        let latin = *found.last().expect("Latin size");
        assert!(aksara >= latin * AKSARA_SCALE - 1e-9, "{aksara} vs {latin}");
    }
}

#[test]
fn output_is_deterministic() {
    let s = long();
    let layout = Layout {
        width_mm: 1000.0,
        height_mm: 300.0,
    };
    assert_eq!(render(&s, &layout), render(&s, &layout));
}

#[test]
fn text_fits_inside_the_board() {
    let s = long();
    let layout = Layout::for_kind(s.kind);
    let svg = render(&s, &layout);
    for y in svg
        .split("<text x=\"750\" y=\"")
        .skip(1)
        .filter_map(|r| r.split('"').next()?.parse::<f64>().ok())
    {
        assert!(y > 0.0 && y < layout.height_mm, "baseline {y} outside the board");
    }
}
