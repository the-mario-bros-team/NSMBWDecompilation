use game_version::{Region, Version};

fn header(version: Version) -> [u8; 32] {
    let mut bytes = [0; 32];
    bytes[..6].copy_from_slice(version.game_id().as_bytes());
    bytes[7] = version.revision().unwrap_or(0);
    bytes[24..28].copy_from_slice(&0x5d1c9ea3u32.to_be_bytes());
    bytes
}

#[test]
fn all_eight_disc_identities_round_trip() {
    use Version::*;
    for (v, id, revision) in [
        (E1, "SMNE01", 1),
        (E2, "SMNE01", 2),
        (J1, "SMNJ01", 1),
        (J2, "SMNJ01", 2),
        (P1, "SMNP01", 1),
        (P2, "SMNP01", 2),
        (K, "SMNK01", 0),
        (W, "SMNW01", 0),
    ] {
        assert_eq!(Version::from_disc(id.as_bytes(), revision), Some(v));
        assert_eq!(Version::from_boot_bin(&header(v)), Some(v));
        assert_eq!(Version::from_name(&v.name().to_ascii_lowercase()), Some(v));
    }
}

#[test]
fn compact_sdk_identity_remains_supported() {
    for v in Version::ALL {
        assert_eq!(Version::from_boot_bin(&header(v)[..8]), Some(v));
    }
}

#[test]
fn partial_headers_do_not_pass_as_full_boot_records() {
    let b = header(Version::E2);
    for n in (0..32).filter(|&n| n != 8) {
        assert_eq!(Version::from_boot_bin(&b[..n]), None, "length {n}");
    }
}

#[test]
fn wrong_platform_magic_is_rejected() {
    for magic in [0, 0xc2339f3d, 0xa39e1c5d, u32::MAX] {
        let mut b = header(Version::J2);
        b[24..28].copy_from_slice(&magic.to_be_bytes());
        assert_eq!(Version::from_boot_bin(&b), None);
    }
}

#[test]
fn unknown_game_publisher_and_disc_number_fail() {
    for off in 0..7 {
        let mut b = header(Version::P1);
        b[off] = 0xff;
        assert_eq!(Version::from_boot_bin(&b), None);
    }
    assert_eq!(Version::from_disc(b"SMNE01extra", 1), None);
}

#[test]
fn no_fallback_between_numbered_revisions() {
    for id in [b"SMNE01", b"SMNJ01", b"SMNP01"] {
        for rev in 0..=255 {
            assert_eq!(Version::from_disc(id, rev).is_some(), matches!(rev, 1 | 2));
        }
    }
}

#[test]
fn title_identity_is_regional_and_shared_across_revisions() {
    let ids = Version::ALL.map(Version::title_id);
    assert_eq!(
        ids.into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        5
    );
    for v in Version::ALL {
        assert_eq!(v.title_id() >> 32, 0x10000);
        assert_eq!(
            (v.title_id() as u32).to_be_bytes(),
            v.game_id().as_bytes()[..4]
        );
    }
}

#[test]
fn language_defaults_match_each_region() {
    for (v, region, lang) in [
        (Version::E2, Region::Usa, 1),
        (Version::P1, Region::Europe, 1),
        (Version::J1, Region::Japan, 0),
        (Version::K, Region::Korea, 9),
        (Version::W, Region::Taiwan, 8),
    ] {
        assert_eq!(v.region(), region);
        assert_eq!(region.languages()[0], lang);
    }
}
