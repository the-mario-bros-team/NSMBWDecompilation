//! Layout animations (`*.brlan`, `RLAN`), versions 8 and 10: key frame curves
//! for the panes and materials of a [`crate::brlyt`] layout, and in version 10
//! the part of the timeline and the pane groups the file is for (`pat1`).
//!
//! The layout and the curve rules follow this repository's own code:
//! `AnimTransformBasic` (`0x8017D7D0`, `0x8017D920` and `0x8017DAE0` in
//! `src/subsystems/r80140_80180.rs`, `0x8017DCC0` in `src/ui/menu.rs`) and the
//! curve functions `0x8017D430` and `0x8017D520` there. Those are the HOME
//! menu's copy of the library, which does not read `pat1`; that block follows
//! zeldaret/ss, `include/nw4r/lyt/lyt_resources.h` (CC0-1.0, no code copied).

use crate::brlyt::{blocks, fixed_name, floats};
use crate::brsar::Bytes;
use crate::Error;

/// A frame this close to a key takes the key's value.
const KEY_TOLERANCE: f32 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HermiteKey {
    pub frame: f32,
    pub value: f32,
    pub slope: f32,
}

/// Keys in frame order, at least one. Two keys may share a frame: a jump.
#[derive(Clone, Debug, PartialEq)]
pub enum Curve {
    Hermite(Vec<HermiteKey>),
    /// Holds each value until the next key.
    Step(Vec<(f32, u16)>),
}

/// The keys either side of `frame`, which is inside the curve. `on_key`: does
/// a key at exactly `frame` count as the one before it?
fn around(len: usize, frame: f32, on_key: bool, key: impl Fn(usize) -> f32) -> (usize, usize) {
    let (mut low, mut high) = (0, len - 1);
    while low + 1 < high {
        let mid = (low + high) / 2;
        if key(mid) < frame || (on_key && key(mid) == frame) {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low, high)
}

impl Curve {
    /// The value at `frame`; outside the keys, that of the nearest one.
    pub fn sample(&self, frame: f32) -> f32 {
        match self {
            Curve::Hermite(keys) => hermite(keys, frame),
            Curve::Step(keys) => f32::from(step(keys, frame)),
        }
    }
}

fn step(keys: &[(f32, u16)], frame: f32) -> u16 {
    let (first, last) = (keys[0], keys[keys.len() - 1]);
    if keys.len() == 1 || frame <= first.0 {
        return first.1;
    }
    if last.0 <= frame {
        return last.1;
    }
    let (low, high) = around(keys.len(), frame, true, |i| keys[i].0);
    keys[if (frame - keys[high].0).abs() < KEY_TOLERANCE {
        high
    } else {
        low
    }]
    .1
}

fn hermite(keys: &[HermiteKey], frame: f32) -> f32 {
    let (first, last) = (keys[0], keys[keys.len() - 1]);
    if keys.len() == 1 || frame <= first.frame {
        return first.value;
    }
    if last.frame <= frame {
        return last.value;
    }
    let (low, high) = around(keys.len(), frame, false, |i| keys[i].frame);
    let (a, b) = (keys[low], keys[high]);
    if (frame - b.frame).abs() < KEY_TOLERANCE {
        return match keys.get(high + 1) {
            Some(next) if next.frame == b.frame => next.value,
            _ => b.value,
        };
    }
    let t = frame - a.frame;
    let inverse = 1.0 / (b.frame - a.frame);
    let t2 = inverse * (t * t);
    let t3 = t * (t2 * inverse);
    let blend = 3.0 * (t2 * inverse);
    a.value * (1.0 + (2.0 * (t3 * inverse) - blend))
        + b.value * (-2.0 * (t3 * inverse) + blend)
        + a.slope * (t + (t3 - 2.0 * t2))
        + b.slope * (t3 - t2)
}

/// What a curve changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// `RLPA`: 0 to 2 translate, 3 to 5 rotate, 6 and 7 scale, 8 and 9 size.
    Pane(u8),
    /// `RLVI`: shown unless the value is 0.
    Visibility,
    /// `RLVC`: 0 to 15 the corner colours, `4 * corner + channel` in the order
    /// of [`crate::brlyt::Surface`]; 16 the pane's alpha.
    PaneColor(u8),
    /// `RLMC`: 0 to 3 the material colour, 4 to 15 the registers C0 to C2,
    /// 16 to 31 the four constant colours.
    MaterialColor(u8),
    /// `RLTS`: element 0 and 1 translate, 2 rotate, 3 and 4 scale. The game
    /// skips an `index` the material has no transform for; some files hold them.
    TextureSrt { index: u8, element: u8 },
    /// `RLTP`: the value is an index into [`Animation::textures`], the new
    /// image of this texture map.
    TexturePattern { map: u8 },
    /// `RLIM`: as [`Target::TextureSrt`], of an indirect texture.
    IndirectSrt { index: u8, element: u8 },
}

/// The curves of one pane or material.
#[derive(Clone, Debug, PartialEq)]
pub struct Content {
    pub name: String,
    /// `name` is a material's, not a pane's.
    pub is_material: bool,
    pub tracks: Vec<(Target, Curve)>,
}

/// `pat1`: what the file is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    /// Place among the animations of the same layout.
    pub order: u16,
    /// Pane groups the animation is meant for.
    pub groups: Vec<String>,
    /// The part of the layout's timeline this file was cut from.
    pub start_frame: u16,
    pub end_frame: u16,
    /// The groups' child panes are meant too.
    pub descending: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    pub tag: Option<Tag>,
    pub frame_count: u16,
    pub looped: bool,
    /// Files in the archive's `timg` folder that texture patterns switch between.
    pub textures: Vec<String>,
    pub contents: Vec<Content>,
}

fn tag(b: Bytes) -> Result<Tag, Error> {
    let groups = b.at(0x10)?;
    Ok(Tag {
        name: b.string(b.at(0x0c)?)?,
        order: b.u16(8)?,
        groups: (0..usize::from(b.u16(10)?))
            .map(|i| fixed_name(b, groups + 20 * i, 17))
            .collect::<Result<_, _>>()?,
        start_frame: b.u16(0x14)?,
        end_frame: b.u16(0x16)?,
        descending: b.u8(0x18)? & 1 != 0,
    })
}

/// The part of `b` that starts at the offset stored at `at`.
fn part(b: Bytes, at: usize) -> Result<Bytes, Error> {
    let start = b.at(at)?;
    Ok(Bytes(b.0.get(start..).ok_or_else(|| {
        Error(format!("offset {start:#x} passes the end"))
    })?))
}

fn track(kind: [u8; 4], b: Bytes) -> Result<(Target, Curve), Error> {
    let (index, element) = (b.u8(0)?, b.u8(1)?);
    let (target, elements, stepped) = match &kind {
        b"RLPA" => (Target::Pane(element), 10, false),
        b"RLVI" => (Target::Visibility, 1, true),
        b"RLVC" => (Target::PaneColor(element), 17, false),
        b"RLMC" => (Target::MaterialColor(element), 32, false),
        b"RLTS" => (Target::TextureSrt { index, element }, 5, false),
        b"RLTP" => (Target::TexturePattern { map: index }, 1, true),
        b"RLIM" => (Target::IndirectSrt { index, element }, 5, false),
        _ => {
            return Err(Error(format!(
                "unknown animation {}",
                String::from_utf8_lossy(&kind)
            )))
        }
    };
    let bad = |what: &str| Error(format!("{}: {what}", String::from_utf8_lossy(&kind)));
    if element >= elements {
        return Err(bad("unknown element"));
    }
    // The game goes by the kind alone and never looks at the curve type.
    if b.u8(2)? != if stepped { 1 } else { 2 } {
        return Err(bad("unexpected curve type"));
    }
    let (count, keys) = (usize::from(b.u16(4)?), part(b, 8)?);
    let frames: Vec<f32>;
    let curve = if stepped {
        let keys = (0..count)
            .map(|i| Ok((keys.f32(8 * i)?, keys.u16(8 * i + 4)?)))
            .collect::<Result<Vec<_>, Error>>()?;
        frames = keys.iter().map(|k| k.0).collect();
        Curve::Step(keys)
    } else {
        let keys = (0..count)
            .map(|i| {
                floats(keys, 12 * i).map(|[frame, value, slope]| HermiteKey {
                    frame,
                    value,
                    slope,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        frames = keys.iter().map(|k| k.frame).collect();
        Curve::Hermite(keys)
    };
    if frames.is_empty() || !frames.iter().all(|f| f.is_finite()) || !frames.is_sorted() {
        return Err(bad("keys missing or out of order"));
    }
    Ok((target, curve))
}

fn content(b: Bytes) -> Result<Content, Error> {
    let mut tracks = Vec::new();
    for i in 0..usize::from(b.u8(0x14)?) {
        let info = part(b, 0x18 + 4 * i)?;
        let kind = crate::array(info.slice(0, 4)?, 0);
        for j in 0..usize::from(info.u8(4)?) {
            tracks.push(track(kind, part(info, 8 + 4 * j)?)?);
        }
    }
    Ok(Content {
        name: fixed_name(b, 0, 0x14)?,
        is_material: b.u8(0x15)? != 0,
        tracks,
    })
}

pub fn parse(data: &[u8]) -> Result<Animation, Error> {
    let (mut found_tag, mut animation) = (None, None);
    for (kind, b) in blocks(data, b"RLAN")? {
        match &kind {
            b"pat1" => found_tag = Some(tag(b)?),
            b"pai1" => {
                let table = b.at(0x10)?;
                animation = Some(Animation {
                    tag: None,
                    frame_count: b.u16(8)?,
                    looped: b.u8(10)? != 0,
                    // These offsets count from the first of them.
                    textures: (0..usize::from(b.u16(0x0c)?))
                        .map(|i| b.string(b.at(0x14 + 4 * i)? + 0x14))
                        .collect::<Result<_, _>>()?,
                    contents: (0..usize::from(b.u16(0x0e)?))
                        .map(|i| content(part(b, table + 4 * i)?))
                        .collect::<Result<_, _>>()?,
                });
            }
            _ => {
                return Err(Error(format!(
                    "unknown block {}",
                    String::from_utf8_lossy(&kind)
                )))
            }
        }
    }
    let mut animation = animation.ok_or_else(|| Error("no pai1 block".into()))?;
    animation.tag = found_tag;
    for (target, curve) in animation.contents.iter().flat_map(|c| &c.tracks) {
        if let (Target::TexturePattern { .. }, Curve::Step(keys)) = (target, curve) {
            if keys
                .iter()
                .any(|k| usize::from(k.1) >= animation.textures.len())
            {
                return Err(Error("texture pattern past the texture list".into()));
            }
        }
    }
    Ok(animation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brlyt::tests::{file, padded};
    use gx::host_rlyt::PictureAnimation;

    fn info(kind: &[u8; 4], target: [u8; 3], keys: &[u8], count: u8) -> Vec<u8> {
        let [index, element, curve] = target;
        [
            &kind[..],
            &[
                1, 0, 0, 0, 0, 0, 0, 12, index, element, curve, 0, 0, count, 0, 0, 0, 0, 0, 12,
            ],
            keys,
        ]
        .concat()
    }

    fn sample() -> Vec<u8> {
        let be = |v: &[f32]| v.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();
        let content = |name: &str, kind: u8, info: Vec<u8>| {
            [padded(name, 20), vec![1, kind, 0, 0, 0, 0, 0, 28], info].concat()
        };
        let pane = content(
            "pane",
            0,
            info(b"RLPA", [0, 6, 2], &be(&[0.0, 1.0, 0.0, 10.0, 3.0, 0.0]), 2),
        );
        let pattern = [&be(&[0.0])[..], &[0, 0, 0, 0], &be(&[5.0]), &[0, 1, 0, 0]].concat();
        let material = content("material", 1, info(b"RLTP", [2, 0, 1], &pattern, 2));
        let first = 0x14 + 8 + 12 + 8;
        let pai1 = [
            vec![0, 20, 1, 0, 0, 2, 0, 2, 0, 0, 0, 0x14 + 8 + 12],
            vec![0, 0, 0, 8, 0, 0, 0, 14],
            b"a.tpl\0b.tpl\0".to_vec(),
            [first as u32, (first + pane.len()) as u32]
                .iter()
                .flat_map(|v| v.to_be_bytes())
                .collect(),
            pane,
            material,
        ]
        .concat();
        let pat1 = [
            &[
                0, 3, 0, 1, 0, 0, 0, 28, 0, 0, 0, 32, 0, 30, 0, 50, 1, 0, 0, 0,
            ][..],
            b"in\0\0",
            &padded("group", 20),
        ]
        .concat();
        file(b"RLAN", 10, &[(b"pat1", pat1), (b"pai1", pai1)])
    }

    #[test]
    fn tag_tracks_and_textures() {
        let a = parse(&sample()).unwrap();
        let tag = a.tag.as_ref().unwrap();
        assert_eq!(
            (
                &tag.name[..],
                tag.order,
                tag.start_frame,
                tag.end_frame,
                tag.descending
            ),
            ("in", 3, 30, 50, true)
        );
        assert_eq!(tag.groups, ["group"]);
        assert_eq!((a.frame_count, a.looped), (20, true));
        assert_eq!(a.textures, ["a.tpl", "b.tpl"]);
        assert_eq!(
            (&a.contents[0].name[..], a.contents[0].is_material),
            ("pane", false)
        );
        let (target, curve) = &a.contents[0].tracks[0];
        assert_eq!((*target, curve.sample(5.0)), (Target::Pane(6), 2.0));
        assert_eq!(
            (&a.contents[1].name[..], a.contents[1].is_material),
            ("material", true)
        );
        let (target, curve) = &a.contents[1].tracks[0];
        assert_eq!(
            (*target, curve.sample(4.0), curve.sample(5.0)),
            (Target::TexturePattern { map: 2 }, 0.0, 1.0)
        );
    }

    #[test]
    fn curves() {
        let key = |frame, value, slope| HermiteKey {
            frame,
            value,
            slope,
        };
        let line = Curve::Hermite(vec![
            key(0.0, 0.0, 2.0),
            key(10.0, 20.0, 2.0),
            key(10.0, 5.0, 0.0),
            key(20.0, 5.0, 0.0),
        ]);
        assert_eq!(
            [-1.0, 0.0, 2.5, 20.0, 99.0].map(|f| line.sample(f)),
            [0.0, 0.0, 5.0, 5.0, 5.0]
        );
        // On a doubled key the later value holds, also just before it.
        assert_eq!([10.0, 9.9995].map(|f| line.sample(f)), [5.0, 5.0]);
        assert!((line.sample(9.9) - 19.8).abs() < 1e-4);
        let steps = Curve::Step(vec![(0.0, 7), (4.0, 8), (9.0, 9)]);
        assert_eq!(
            [-1.0, 3.9, 3.9995, 4.0, 8.0, 9.0].map(|f| steps.sample(f)),
            [7.0, 7.0, 8.0, 8.0, 8.0, 9.0]
        );
    }

    #[test]
    fn damaged_files_are_errors() {
        let data = sample();
        for end in 0..data.len() {
            assert!(parse(&data[..end]).is_err(), "cut at {end}");
        }
        for at in 0..data.len() {
            for value in [0, 0x7f, 0xff] {
                let mut data = data.clone();
                data[at] = value;
                let _ = parse(&data);
            }
        }
    }

    /// One archive's `.brlyt`, `.brlan` and `timg/` names.
    #[derive(Default)]
    struct Screen {
        layouts: Vec<(String, crate::brlyt::Layout)>,
        animations: Vec<(String, Animation)>,
        images: Vec<String>,
    }

    #[derive(Default)]
    struct Seen {
        layouts: usize,
        panes: usize,
        animations: usize,
        tracks: usize,
        /// Tracks for a texture their material lacks; the game skips them too.
        skipped: usize,
        /// How many of the layouts and animations `gx::host_rlyt` reads.
        host: [usize; 2],
        /// Text panes compared with `gx::host_rlyt::parse_text_panes`.
        texts: usize,
        /// Names that lead nowhere.
        odd: Vec<String>,
    }

    fn read(archive: &str, data: Vec<u8>, seen: &mut Seen) {
        use crate::brlyt::Kind;
        let mut screen = Screen::default();
        for (path, data) in crate::archive_files(data).unwrap_or_else(|e| panic!("{archive}: {e}"))
        {
            let file = path.rsplit('/').next().unwrap().to_string();
            let name = format!("{archive}:{path}");
            if path.ends_with(".brlyt") {
                let layout = crate::brlyt::parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
                seen.host[0] += usize::from(gx::host_rlyt::PictureLayout::parse(&data).is_ok());
                // Where the older text reader takes the file, both must agree.
                if let Ok(texts) = gx::host_rlyt::parse_text_panes(&data) {
                    let ours = layout.panes.iter().filter_map(|p| match &p.kind {
                        Kind::Text(text) => Some((
                            &text.text[..],
                            text.colors,
                            text.font_size,
                            text.char_space,
                            text.line_space,
                        )),
                        _ => None,
                    });
                    let theirs = texts.iter().map(|t| {
                        (
                            &t.text[..],
                            t.colors,
                            t.font_size,
                            t.character_spacing,
                            t.line_spacing,
                        )
                    });
                    assert!(ours.eq(theirs), "{name}: text panes");
                    seen.texts += texts.len();
                }
                screen.layouts.push((file, layout));
            } else if path.ends_with(".brlan") {
                let animation = parse(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
                seen.host[1] += usize::from(PictureAnimation::parse(&data).is_ok());
                screen.animations.push((file, animation));
            } else if path.contains("timg/") {
                screen.images.push(file);
            }
        }
        for (name, layout) in &screen.layouts {
            seen.layouts += 1;
            seen.panes += layout.panes.len();
            let mut odd = |what: String| seen.odd.push(format!("{archive}:{name}: {what}"));
            for image in layout
                .textures
                .iter()
                .filter(|t| !screen.images.contains(t))
            {
                odd(format!("no image {image}"));
            }
            for pane in layout
                .groups
                .iter()
                .flat_map(|g| &g.panes)
                .filter(|p| layout.pane(p).is_none())
            {
                odd(format!("no pane {pane}"));
            }
        }
        for (name, animation) in &screen.animations {
            seen.animations += 1;
            let mut odd = |what: String| seen.odd.push(format!("{archive}:{name}: {what}"));
            // `<layout>.brlan` or `<layout>_<tag>.brlan`.
            let stem = |file: &str| file.rsplit_once('.').unwrap().0.to_string();
            let owner = screen
                .layouts
                .iter()
                .filter(|(l, _)| name.starts_with(&stem(l)))
                .max_by_key(|(l, _)| l.len());
            let Some((_, layout)) = owner else {
                odd("no layout".into());
                continue;
            };
            for image in animation
                .textures
                .iter()
                .filter(|t| !screen.images.contains(t))
            {
                odd(format!("no image {image}"));
            }
            if let Some(tag) = &animation.tag {
                if !stem(name).ends_with(&format!("_{}", tag.name)) {
                    odd(format!("tag {}", tag.name));
                }
                for group in tag.groups.iter().filter(|g| layout.group(g).is_none()) {
                    odd(format!("no group {group}"));
                }
            }
            for content in &animation.contents {
                let material = layout.materials.iter().find(|m| m.name == content.name);
                if !if content.is_material {
                    material.is_some()
                } else {
                    layout.pane(&content.name).is_some()
                } {
                    odd(format!("no target {}", content.name));
                }
                for (target, curve) in &content.tracks {
                    seen.tracks += 1;
                    let fits = match (*target, material) {
                        (Target::TextureSrt { index, .. }, Some(m)) => {
                            usize::from(index) < m.texture_srts.len()
                        }
                        (Target::IndirectSrt { index, .. }, Some(m)) => {
                            usize::from(index) < m.indirect_srts.len()
                        }
                        (Target::TexturePattern { map }, Some(m)) => {
                            usize::from(map) < m.texture_maps.len()
                        }
                        _ => true,
                    };
                    seen.skipped += usize::from(!fits);
                    for frame in 0..=2 * animation.frame_count {
                        assert!(
                            curve.sample(f32::from(frame) / 2.0).is_finite(),
                            "{archive}:{name}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "needs an extracted game in NSMBW_EXTRACT"]
    fn every_layout_and_animation_of_the_game_reads() {
        fn walk(folder: &std::path::Path, seen: &mut Seen) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, seen);
                } else if path.extension().is_some_and(|e| e == "arc") {
                    let name = path.file_name().unwrap().to_string_lossy().into_owned();
                    read(&name, std::fs::read(&path).unwrap(), seen);
                }
            }
        }
        let root = std::env::var_os("NSMBW_EXTRACT").expect("NSMBW_EXTRACT");
        let mut seen = Seen::default();
        walk(&std::path::Path::new(&root).join("DATA/files"), &mut seen);
        println!(
            "{} layouts with {} panes, {} animations with {} tracks",
            seen.layouts, seen.panes, seen.animations, seen.tracks
        );
        println!(
            "{} tracks name a texture their material lacks",
            seen.skipped
        );
        println!(
            "of these gx::host_rlyt reads {} and {}",
            seen.host[0], seen.host[1]
        );
        println!("{} text panes compared, {} odd", seen.texts, seen.odd.len());
        seen.odd.iter().take(40).for_each(|odd| println!("  {odd}"));
        assert!(seen.layouts > 0 && seen.animations > 0 && seen.odd.is_empty());
    }
}
