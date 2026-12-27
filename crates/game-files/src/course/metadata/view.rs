//! Camera and scenery records resolved by the scene loader.
use crate::assets::Id;
use crate::course::{Background, Entrance, ScrollLimit};
use crate::{be16, scene};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    A,
    B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenery {
    pub layer: Layer,
    pub id: u16,
    pub scroll_indices: [u16; 2],
    /// Signed offsets in record order (+6, +8).
    pub offsets: [i16; 2],
    /// Keep all three authored selections, even when IDs repeat.
    pub models: [u16; 3],
    pub zoom: u16,
}

impl Background {
    pub fn scenery(self, layer: Layer) -> Scenery {
        let field = |at: usize| be16(&self.unk_2, at - 2);
        Scenery {
            layer,
            id: self.id,
            scroll_indices: [field(2), field(4)],
            offsets: [field(6) as i16, field(8) as i16],
            models: [field(10), field(12), field(14)],
            zoom: field(18),
        }
    }
}

impl Scenery {
    /// SMNE01 0x80116A70 and 0x80116AC0 read rates at 0x802F4BB8.
    /// All retail rows use the first nine entries. Preserve unfamiliar indices.
    pub fn scroll_rates(self) -> Option<[f32; 2]> {
        let rate = |i| match i {
            0xffff => Some(0.0),
            0..=8 => Some(f32::from(i) / 8.0),
            _ => None,
        };
        Some([rate(self.scroll_indices[0])?, rate(self.scroll_indices[1])?])
    }

    /// Keys for GameBundle::read. These are Object archives, not stage tilesets.
    pub fn assets(self) -> [Id; 3] {
        let prefix = match self.layer {
            Layer::A => "bgA",
            Layer::B => "bgB",
        };
        self.models
            .map(|id| Id::Object(format!("{prefix}_{id:04X}")))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraLimits {
    pub id: u8,
    /// The two signed upper/lower pairs read at 0x80079850..0x800798F4.
    pub vertical: [[i32; 2]; 2],
    pub screen_height: u16,
    pub extra: [u16; 2],
}

impl From<ScrollLimit> for CameraLimits {
    fn from(row: ScrollLimit) -> Self {
        Self {
            id: row.id as u8,
            vertical: [[row.unk_0, row.unk_4], [row.unk_8, row.unk_c]],
            screen_height: row.unk_12,
            extra: [row.unk_14, row.unk_16],
        }
    }
}

impl scene::Zone {
    pub fn scenery(&self) -> [Scenery; 2] {
        [
            self.backgrounds[0].scenery(Layer::A),
            self.backgrounds[1].scenery(Layer::B),
        ]
    }

    pub fn camera_limits(&self) -> CameraLimits {
        self.camera.into()
    }

    /// Left, top, right, bottom in the Y-up actor coordinate system.
    pub fn world_bounds(&self) -> [i32; 4] {
        let b = self.bounds;
        let x = i32::from(b.x);
        let y = -i32::from(b.y);
        [x, y, x + i32::from(b.width), y - i32::from(b.height)]
    }
}

impl Entrance {
    /// Bit 7 marks an exit-only placement. Other flags remain available in flags.
    pub fn exit_only(self) -> bool {
        self.flags & 0x80 != 0
    }

    /// Authored anchor, before the player action's spawn offsets.
    pub fn world_position(self) -> [i32; 2] {
        [i32::from(self.x), -i32::from(self.y)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Stage, GameBundle};
    use std::collections::BTreeSet;

    #[test]
    fn signed_offsets_and_unrecognized_scroll_are_preserved() {
        let mut row = Background {
            id: 7,
            unk_2: [0; 22],
        };
        row.unk_2[..10].copy_from_slice(&[255, 255, 0, 8, 255, 254, 0, 3, 0, 10]);
        let a = row.scenery(Layer::B);
        assert_eq!(a.scroll_rates(), Some([0., 1.]));
        assert_eq!(a.offsets, [-2, 3]);
        assert_eq!(a.assets()[0], Id::Object("bgB_000A".into()));
        row.unk_2[3] = 99;
        assert_eq!(row.scenery(Layer::B).scroll_rates(), None);
    }

    #[test]
    fn retail_course_scenery() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        let bundle = GameBundle::open(&root).unwrap();
        let mut loader = scene::Loader::default();
        let mut assets = BTreeSet::new();
        let mut n = [0; 8];
        for asset in bundle.assets().iter() {
            let Id::Course(id) = asset.id else { continue };
            let stage = Stage::parse(bundle.read(asset.id).unwrap()).unwrap();
            let scene = loader
                .load(id.world() + 1, id.stage() + 1, |path| {
                    std::fs::read(root.join(path)).map_err(|e| crate::Error(e.to_string()))
                })
                .unwrap();
            n[0] += 1;
            for file in stage.files {
                n[1] += 1;
                n[2] += file.course.scroll_limits.len();
                n[3] += file.course.backgrounds_a.len() + file.course.backgrounds_b.len();
                let area = scene.area(file.number).unwrap();
                for zone in &area.zones {
                    n[4] += 1;
                    let [l, t, r, b] = zone.world_bounds();
                    assert!(l < r && b < t);
                    assert_eq!(zone.camera_limits().id, zone.bounds.unk_d);
                    let layers = zone.scenery();
                    assert_eq!(
                        [layers[0].id, layers[1].id],
                        [
                            u16::from(zone.bounds.background_a),
                            u16::from(zone.bounds.background_b)
                        ]
                    );
                    for layer in layers {
                        assert!(layer.scroll_rates().is_some());
                        assets.extend(layer.assets());
                    }
                    for e in &zone.entrances {
                        n[5] += 1;
                        n[6] += usize::from(e.exit_only());
                        n[7] += usize::from(e.flags & 2 != 0);
                        assert_eq!(e.world_position()[1], -i32::from(e.y));
                        assert_eq!(e.flags & !0x82, 0);
                    }
                }
            }
        }
        assert_eq!(n, [147, 261, 267, 627, 375, 825, 304, 11]);
        assert_eq!(assets.len(), 105);
        for id in assets {
            assert!(bundle.assets().get(&id).is_some());
        }
    }
}
