use std::path::PathBuf;

use cosmic_text::{fontdb, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping};

fn font_system() -> FontSystem {
    let fonts_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let mut db = fontdb::Database::new();
    for font in ["Inter-Regular.ttf", "NotoSansArabic.ttf"] {
        db.load_font_data(std::fs::read(fonts_path.join(font)).unwrap());
    }
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

/// The glyph ids and x positions of `spans` laid out on one line.
fn glyphs(font_system: &mut FontSystem, spans: &[(&str, Attrs)]) -> Vec<(u16, f32)> {
    let mut buffer = Buffer::new(font_system, Metrics::new(16.0, 20.0));
    let mut buffer = buffer.borrow_with(font_system);
    buffer.set_rich_text(
        spans.iter().map(|(text, attrs)| (*text, attrs.clone())),
        &Attrs::new(),
        Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(false);
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| (glyph.glyph_id, glyph.x)))
        .collect()
}

/// Lam followed by alef forms the lam-alef ligature, a required ligature in Arabic.
#[test]
fn shaping_groups_break_ligatures() {
    let mut font_system = font_system();
    let arabic = Attrs::new().family(Family::Name("Noto Sans Arabic"));
    let lam_alef = "\u{0644}\u{0627}";
    let (lam, alef) = lam_alef.split_at(2);

    let whole = glyphs(&mut font_system, &[(lam_alef, arabic.clone())]);
    assert_eq!(whole.len(), 1, "lam-alef in one span: {whole:?}");

    let by_color = glyphs(
        &mut font_system,
        &[
            (lam, arabic.clone().color(Color::rgb(255, 0, 0))),
            (alef, arabic.clone().color(Color::rgb(0, 0, 255))),
        ],
    );
    assert_eq!(by_color, whole, "spans in one shaping group");

    let by_group = glyphs(
        &mut font_system,
        &[
            (lam, arabic.clone().shaping_group(1)),
            (alef, arabic.clone().shaping_group(2)),
        ],
    );
    assert_eq!(
        by_group.len(),
        2,
        "spans in two shaping groups: {by_group:?}"
    );
}

/// Inter kerns "AV". ASCII words take a faster shaping path than other text.
#[test]
fn shaping_groups_break_kerning_in_ascii_words() {
    let mut font_system = font_system();
    let inter = Attrs::new().family(Family::Name("Inter"));

    let whole = glyphs(&mut font_system, &[("AV", inter.clone())]);
    let by_color = glyphs(
        &mut font_system,
        &[
            ("A", inter.clone().color(Color::rgb(255, 0, 0))),
            ("V", inter.clone().color(Color::rgb(0, 0, 255))),
        ],
    );
    assert_eq!(by_color, whole, "spans in one shaping group");

    let by_group = glyphs(
        &mut font_system,
        &[
            ("A", inter.clone().shaping_group(1)),
            ("V", inter.clone().shaping_group(2)),
        ],
    );
    let a_alone = glyphs(&mut font_system, &[("A", inter.clone())]);
    let [(_, v_kerned), (_, v_unkerned)] = [whole[1], by_group[1]];
    assert!(
        v_kerned < v_unkerned,
        "V at {v_kerned} kerned, {v_unkerned} in its own shaping group"
    );
    assert_eq!(by_group[0], a_alone[0]);
}
