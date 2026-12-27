use super::*;

fn font() -> Vec<u8> {
    let mut b = vec![0; 0x120];
    b[..6].copy_from_slice(b"RFNT\xfe\xff");
    b[13] = 16;
    b[16..20].copy_from_slice(b"FINF");
    b[24..32].copy_from_slice(&[1, 18, 0, 1, 0, 4, 5, 1]);
    b[35] = 0x38;
    b[43] = 0x50;
    b[44..47].copy_from_slice(&[8, 6, 7]);
    b[0x38..0x3c].copy_from_slice(&[6, 7, 5, 6]);
    b[0x3f] = 64;
    for (i, v) in [2u16, 0, 2, 1, 16, 8].into_iter().enumerate() {
        b[64 + 2 * i..66 + 2 * i].copy_from_slice(&v.to_be_bytes());
    }
    b[79] = 0xa0;
    b[80..84].copy_from_slice(&[0, 65, 0, 66]);
    b[93] = 2;
    b[0xe0..].fill(42);
    b
}

fn bti() -> Vec<u8> {
    let mut b = vec![0; 64];
    b[3] = 8;
    b[5] = 8;
    b[31] = 32;
    b
}

fn bundle(paths: &[&str], data: Vec<u8>) -> GameBundle {
    let list = std::iter::once("opening.bnr")
        .chain(paths.iter().copied())
        .map(str::to_owned)
        .collect();
    GameBundle::from_source((list, move |_: &str| Ok(data.clone()))).unwrap()
}

#[test]
fn glyph_rectangles_address_the_correct_sheet() {
    let atlas = FontAtlas::parse(&font()).unwrap();
    let g = atlas.glyph(66);
    assert_eq!((g.sheet, g.x, g.y), (1, 8, 1));
    assert_eq!(atlas.sheets[g.sheet][0], 42);
    assert_eq!((atlas.height, atlas.ascent, atlas.line_feed), (8, 7, 18));
}

#[test]
fn unmapped_code_uses_fallback_widths() {
    let atlas = FontAtlas::parse(&font()).unwrap();
    let g = atlas.glyph(0xffff);
    assert_eq!((g.index, g.sheet, g.widths.advance), (1, 0, 5));
}

#[test]
fn invalid_grid_and_sheet_format_are_rejected() {
    for (at, value) in [(56, 0), (57, 8), (67, 12), (69, 3), (71, 0), (63, 32)] {
        let mut b = font();
        b[at] = value;
        assert!(FontAtlas::parse(&b).is_err(), "offset {at}");
    }
}

#[test]
fn rejects_missing_mapped_or_alternate_cells() {
    for at in [27, 93] {
        let mut b = font();
        b[at] = 4;
        assert!(FontAtlas::parse(&b).is_err());
    }
}

#[test]
fn fonts_keep_their_locales_and_cache_identity() {
    let b = bundle(&["US/EngUS/Font/a.brfnt", "US/FraUS/Font/a.brfnt"], font());
    assert_eq!(b.fonts().unwrap().len(), 2);
    assert!(std::ptr::eq(
        b.font(Language::English, "a.brfnt").unwrap(),
        b.font(Language::English, "a.brfnt").unwrap()
    ));
    assert!(b.font(Language::Spanish, "a.brfnt").is_err());
}

#[test]
fn corrupt_font_names_the_offending_file() {
    let b = bundle(&["US/EngUS/Font/x.brfnt"], vec![]);
    assert!(b.fonts().err().unwrap().to_string().contains("x.brfnt"));
}

#[test]
fn save_art_is_resolved_by_name_in_either_order() {
    let mut icon = bti();
    icon[32] = 9;
    let a = SaveBanner::from_members(vec![
        ("./save_icon.bti".into(), icon),
        ("save_banner_US.bti".into(), bti()),
    ])
    .unwrap();
    assert_eq!((a.banner.data[0], a.icon.data[0]), (0, 9));
}

#[test]
fn save_art_rejects_incomplete_ambiguous_and_damaged_members() {
    let icon = ("save_icon.bti".to_string(), bti());
    for files in [
        vec![icon.clone()],
        vec![icon.clone(), icon.clone()],
        vec![icon.clone(), ("save_banner_US.bti".into(), vec![])],
        vec![icon, ("other.bti".into(), bti())],
    ] {
        assert!(SaveBanner::from_members(files).is_err());
    }
}

#[test]
fn home_bank_requires_paired_samples_and_valid_sequences() {
    assert!(sounds(vec![]).is_err());
    for name in ["invalid.mid", "bank.wt", "samples.pcm", "unknown"] {
        assert!(sounds(vec![(name.into(), vec![0; 4])]).is_err());
    }
}

#[test]
fn short_home_dialog_table_is_rejected() {
    let mut data = vec![0xfe, 0xff];
    for c in "\"only one\"".encode_utf16() {
        data.extend(c.to_be_bytes());
    }
    assert!(dialogs(&data).is_err());
}

#[test]
fn missing_home_and_damaged_opening_are_independent() {
    let b = bundle(&[], vec![0; 12]);
    assert!(b.home_menu().is_err());
    assert!(b.opening_banner().is_err());
    assert!(b.save_banner().is_err());
    assert!(b.fonts().unwrap().is_empty());
}

#[test]
fn retail_front_end_catalogs() {
    let Some(files) = crate::retail_files() else {
        return;
    };
    let b = GameBundle::open(&files).unwrap();
    let menu = b.home_menu().unwrap();
    assert_eq!((menu.sequences, menu.speaker_samples.len()), (22, 5));
    assert_eq!(menu.dialogs.len(), 4);
    assert_eq!(menu.no_save_dialogs.len(), 4);
    for s in menu.screens.values() {
        assert_eq!(
            (s.layouts.len(), s.animations.len(), s.textures.len()),
            (5, 40, 59)
        );
    }
    let art = b.save_banner().unwrap();
    assert_eq!(
        (
            art.banner.width,
            art.banner.height,
            art.icon.width,
            art.icon.height
        ),
        (192, 64, 48, 48)
    );
    let opening = b.opening_banner().unwrap();
    assert_eq!(opening.banner.len() + opening.icon.len(), 51);
    let fonts = b.fonts().unwrap();
    assert_eq!(fonts.len(), 15);
    assert_eq!(fonts.values().map(|f| f.sheets.len()).sum::<usize>(), 157);
    assert_eq!(fonts.values().map(|f| f.glyphs.len()).sum::<usize>(), 2393);
}

#[test]
fn retail_full_integrity_and_timeline_counts() {
    let Some(files) = crate::retail_files() else {
        return;
    };
    if !files.join("../sys/main.dol").is_file() {
        return;
    }
    let report = GameBundle::open(&files)
        .unwrap()
        .verify_integrity()
        .unwrap();
    assert_eq!(
        (
            report.base.files,
            report.base.replay_files,
            report.base.recordings
        ),
        (1184, 212, 153)
    );
    assert_eq!(
        (
            report.replay_frames,
            report.input_samples,
            report.input_transitions
        ),
        (1037971, 1223173, 52158)
    );
    assert_eq!(
        (report.home_screens, report.fonts, report.opening_members),
        (3, 15, 51)
    );
}
