//! Typed views of course records. Preserve unknown bytes in the source objects.

use super::{Block10, Object};
use crate::{course_package::Actor, scene};

mod view;
pub use view::*;

/// Arguments read from block 7 by the stage spawner at 0x80068ED0..0x80068F54.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnParameters {
    /// One-based event numbers in byte order (+6, +7). Zero means unset.
    pub events: [u8; 2],
    /// Profile-specific settings passed in r4, including all high bits.
    pub settings: u32,
    /// Actor layer passed in r7. The zone ID is a separate byte at +12.
    pub layer: u8,
}

impl SpawnParameters {
    /// Initial mask copied to the actor. The spawner computes byte +7 first,
    /// then replaces its mask if +6 is nonzero. Out-of-range shifts yield zero.
    pub fn event_mask(self) -> u64 {
        let [first, second] = self.events;
        let event = if first == 0 { second } else { first };
        1u64.checked_shl(u32::from(event.wrapping_sub(1)))
            .unwrap_or(0)
    }
}

impl Object {
    pub fn parameters(self) -> SpawnParameters {
        let [first, second, a, b, c, d] = self.unk_6;
        SpawnParameters {
            events: [first, second],
            settings: u32::from_be_bytes([a, b, c, d]),
            layer: self.unk_d[0],
        }
    }
}

impl Actor {
    /// World-space X/Y passed to actor creation. The descriptor offsets are
    /// signed and world Y increases upwards (0x80068E78..0x80068ECC).
    pub fn spawn_position(&self) -> [i32; 2] {
        let [dx, dy] = self.sprite.offset;
        [
            dx.wrapping_add(i32::from(self.object.x)),
            dy.wrapping_sub(i32::from(self.object.y)),
        ]
    }
}

/// Block 10 rectangle in course pixels, Y increasing downwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    pub id: u8,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl From<Block10> for Location {
    fn from(row: Block10) -> Self {
        Self {
            id: row.unk_8,
            x: row.unk_0,
            y: row.unk_2,
            width: row.unk_4,
            height: row.unk_6,
        }
    }
}

impl Location {
    /// Half-open bounds in course coordinates, including off-grid queries.
    pub fn contains(self, x: i32, y: i32) -> bool {
        let left = i32::from(self.x);
        let top = i32::from(self.y);
        (left..left + i32::from(self.width)).contains(&x)
            && (top..top + i32::from(self.height)).contains(&y)
    }
}

impl scene::Area {
    /// IDs can repeat within one course file. Keep every hit in authored order.
    pub fn locations_by_id(&self, id: u8) -> impl Iterator<Item = Location> + '_ {
        self.locations
            .iter()
            .copied()
            .filter(move |row| row.unk_8 == id)
            .map(Location::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_big_endian_and_layer_is_distinct_from_zone() {
        let row = Object::read(&[0, 1, 0, 0, 0, 0, 2, 6, 0xab, 0xcd, 0xef, 1, 7, 1, 2, 3]);
        let args = row.parameters();
        assert_eq!(args.events, [2, 6]);
        assert_eq!(args.settings, 0xabcd_ef01);
        assert_eq!((row.area, args.layer), (7, 1));
        assert_eq!(args.event_mask(), 2);
    }

    #[test]
    fn event_mask_has_one_based_checked_shifts() {
        let mask = |events| {
            SpawnParameters {
                events,
                settings: 0,
                layer: 0,
            }
            .event_mask()
        };
        assert_eq!(mask([0, 0]), 0);
        assert_eq!(mask([0, 1]), 1);
        assert_eq!(mask([0, 64]), 1 << 63);
        assert_eq!(mask([33, 1]), 1 << 32);
        assert_eq!(mask([65, 1]), 0);
        assert_eq!(mask([0, 255]), 0);
    }

    #[test]
    fn rectangles_do_not_wrap_at_u16_edges() {
        let r = Location::from(Block10::read(&[255, 255, 0, 4, 0, 2, 0, 6, 3, 0, 0, 0]));
        assert_eq!(r.id, 3);
        assert!(r.contains(65535, 4) && r.contains(65536, 9));
        assert!(!r.contains(65537, 4) && !r.contains(65535, 10));
        assert!(!r.contains(-1, 4));
    }

    #[test]
    fn retail_spawn_arguments_and_locations() {
        let Some(root) = crate::retail_files() else {
            return;
        };
        if !root.join("../sys/main.dol").is_file() {
            return;
        }
        let bundle = crate::GameBundle::open(root).unwrap();
        let ids = bundle.sprite_profiles().unwrap();
        let sounds = bundle.sounds().unwrap();
        let mut courses = bundle.courses(&sounds).unwrap();
        let mut totals = [0i64; 7];
        let mut locations = (0, 0);
        for asset in bundle.assets().iter() {
            let crate::assets::Id::Course(id) = asset.id else {
                continue;
            };
            let package = courses.load(*id).unwrap();
            for area in &package.scene().areas {
                for id in area
                    .locations
                    .iter()
                    .map(|row| row.unk_8)
                    .collect::<std::collections::BTreeSet<_>>()
                {
                    locations.0 += 1;
                    locations.1 += area.locations_by_id(id).count();
                }
                for zone in &area.zones {
                    for actor in &package.zone(area.number, zone.bounds.id).unwrap().actors {
                        assert_eq!(ids.get(actor.object.kind), Some(actor.sprite.profile));
                        let args = actor.object.parameters();
                        let [x, y] = actor.spawn_position();
                        totals[0] += 1;
                        totals[1] += i64::from(x);
                        totals[2] += i64::from(y);
                        totals[3] += i64::from(args.settings);
                        totals[4] += i64::from(args.layer);
                        totals[5] += i64::from(args.event_mask() != 0);
                        totals[6] += i64::from(args.events.iter().all(|&n| n != 0));
                    }
                }
            }
        }
        // Independent walk of raw U8 block 7 and the DOL descriptor offsets.
        assert_eq!(
            totals,
            [14592, 39807638, -12060445, 1154522395182, 21, 654, 20]
        );
        assert_eq!(locations, (287, 294));
    }
}
