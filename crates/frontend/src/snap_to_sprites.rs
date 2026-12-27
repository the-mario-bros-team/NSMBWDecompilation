//! Test-only E1 guest RAM reads and writes between VI fields.

use std::collections::BTreeSet;

use guest_mem::Mem;
use hle_ios::wiimote::{button, Input};

// E1: dBaseActor_c's intrusive list (src/actors/base/base_actor.rs),
// daPyMng_c's primary slot IDs, and dBg_c::m_bg_p (hle-os camera.rs).
const ACTOR_LIST: u32 = 0x8042_9da0;
const PLAYER_IDS: u32 = 0x8035_4e10;
const BACKGROUND: u32 = 0x8042_9dd0;
const ZONE_OFFSET: u32 = 0x90030;

const NODE: u32 = 0x70;
const POS: usize = 0xac;
const PREV_POS: usize = 0xb8;
const POS_CHANGE: usize = 0xc4;
const SPEED: usize = 0xe8;
const KIND: usize = 0x38c;
const LAYER: usize = 0x38f;
const PLAYER_MODE: u32 = 0x153c;
const MAX_ACTORS: usize = 2048;
const INTERVAL: u64 = 45;

#[derive(Default)]
pub(super) struct Exercise {
    visited: BTreeSet<u32>,
    next_scan: u64,
    last_snap: Option<u64>,
}

impl Exercise {
    pub(super) fn enabled(on: bool) -> Option<Self> {
        on.then(Self::default)
    }

    pub(super) fn visits(&self) -> usize {
        self.visited.len()
    }

    pub(super) fn before_field(
        &mut self,
        mem: &mut Mem,
        field: u64,
        running: bool,
        input: &mut Input,
    ) {
        if !running {
            self.last_snap = None;
            return;
        }
        if field >= self.next_scan {
            self.next_scan = field.saturating_add(INTERVAL);
            if let Some(id) = snap(mem, &self.visited) {
                self.visited.insert(id);
                self.last_snap = Some(field);
            }
        }
        if let Some(phase @ 0..=23) = self.last_snap.and_then(|start| field.checked_sub(start)) {
            // Release first, even if a replay was holding run or jump. Wii
            // Remote 1 then fires with the suit the player already has.
            input.buttons &= !(button::ONE | button::TWO);
            input.shake = false;
            match phase {
                2..=5 => input.buttons |= button::ONE,
                10..=13 => input.buttons |= button::TWO,
                18..=22 => input.shake = true,
                _ => {}
            }
        }
    }
}

struct Actor {
    addr: u32,
    id: u32,
    kind: u8,
    layer: u8,
    pos: [f32; 2],
}

fn guest_ram(mem: &Mem, addr: u32, size: usize) -> Option<&[u8]> {
    let cached =
        (0x8000_0000..0x8180_0000).contains(&addr) || (0x9000_0000..0x9400_0000).contains(&addr);
    if cached && addr.is_multiple_of(4) {
        mem.ram(addr, size)
    } else {
        None
    }
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn read_word(mem: &Mem, addr: u32) -> Option<u32> {
    Some(word(guest_ram(mem, addr, 4)?, 0))
}

fn finite(bytes: &[u8], offset: usize) -> Option<f32> {
    let value = f32::from_bits(word(bytes, offset));
    (value.abs() < 100_000.0).then_some(value)
}

fn live_actors(mem: &Mem) -> Option<Vec<Actor>> {
    let mut node = read_word(mem, ACTOR_LIST)?;
    let mut prev = 0;
    let mut actors = Vec::new();
    for _ in 0..MAX_ACTORS {
        if node == 0 {
            return Some(actors);
        }
        let link = guest_ram(mem, node, 12)?;
        let addr = word(link, 8);
        if word(link, 0) != prev || addr.checked_add(NODE) != Some(node) {
            return None;
        }
        // FBase group 2 is the actor group. Creating/deleting or suspended
        // objects are not safe targets, even while their nodes are linked.
        let base = guest_ram(mem, addr, 0x10)?;
        let id = word(base, 0);
        if id != 0 && base[0xa] == 1 && base[0xb] == 0 && base[0xe] == 2 && base[0xf] & 2 == 0 {
            let actor = guest_ram(mem, addr, LAYER + 1)?;
            if let (Some(x), Some(y)) = (finite(actor, POS), finite(actor, POS + 4)) {
                actors.push(Actor {
                    addr,
                    id,
                    kind: actor[KIND],
                    layer: actor[LAYER],
                    pos: [x, y],
                });
            }
        }
        prev = node;
        node = word(link, 4);
    }
    None
}

fn snap(mem: &mut Mem, visited: &BTreeSet<u32>) -> Option<u32> {
    let slots = guest_ram(mem, PLAYER_IDS, 16)?;
    let ids: [u32; 4] = std::array::from_fn(|i| word(slots, i * 4));
    let bg = read_word(mem, BACKGROUND)?;
    guest_ram(mem, bg, 4)?;
    let zone = guest_ram(mem, bg.checked_add(ZONE_OFFSET)?, 16)?;
    let (left, right, top, bottom) = (
        finite(zone, 0)?,
        finite(zone, 4)?,
        finite(zone, 8)?,
        finite(zone, 12)?,
    );
    let inside = |[x, y]: [f32; 2]| {
        (left + 4.0..=right - 4.0).contains(&x) && (bottom + 12.0..=top - 4.0).contains(&y)
    };
    let actors = live_actors(mem)?;
    let player = actors
        .iter()
        .find(|actor| actor.id == ids[0] && actor.kind == 1)?;
    // dAcPy_c's mode changes when the player is in a bubble or a demo.
    if mem.ram(player.addr.checked_add(PLAYER_MODE)?, 1)?[0] != 0 || !inside(player.pos) {
        return None;
    }
    let (target, destination, _) = actors
        .iter()
        .filter(|actor| {
            actor.layer == player.layer
                && !matches!(actor.kind, 1 | 2)
                && !ids.contains(&actor.id)
                && !visited.contains(&actor.id)
        })
        .filter_map(|actor| {
            let [x, y] = actor.pos;
            let [dx, dy] = [x - player.pos[0], y - player.pos[1]];
            let destination = [x, y + 20.0];
            (inside(actor.pos) && inside(destination) && dx.abs() <= 560.0 && dy.abs() <= 192.0)
                .then_some((actor, destination, dx * dx + dy * dy))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))?;

    // Change x/y only. Keep the previous position in sync so collision
    // never sweeps all the way from the old location. Leave z and its
    // motion untouched. Acquire the whole write range before changing it.
    let ram = mem.ram_mut(player.addr.checked_add(POS as u32)?, SPEED + 8 - POS)?;
    for (i, value) in destination.into_iter().enumerate() {
        let axis = i * 4;
        for offset in [POS, PREV_POS] {
            let at = offset - POS + axis;
            ram[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        for offset in [POS_CHANGE, SPEED] {
            let at = offset - POS + axis;
            ram[at..at + 4].fill(0);
        }
    }
    Some(target.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;

    const PLAYER: u32 = 0x8120_0000;
    const OTHER: u32 = PLAYER + 0x2000;
    const TARGET: u32 = OTHER + 0x2000;
    const BG: u32 = 0x8100_0000;

    fn put(mem: &mut Mem, addr: u32, value: u32) {
        mem.ram_mut(addr, 4)
            .unwrap()
            .copy_from_slice(&value.to_be_bytes());
    }

    fn actor(mem: &mut Mem, addr: u32, id: u32, kind: u8, x: f32, prev: u32, next: u32) {
        put(mem, addr, id);
        mem.ram_mut(addr + 0xa, 6)
            .unwrap()
            .copy_from_slice(&[1, 0, 0, 0, 2, 0]);
        mem.ram_mut(addr + KIND as u32, 1).unwrap()[0] = kind;
        put(mem, addr + POS as u32, x.to_bits());
        put(mem, addr + POS as u32 + 4, 100.0_f32.to_bits());
        put(mem, addr + NODE, prev);
        put(mem, addr + NODE + 4, next);
        put(mem, addr + NODE + 8, addr);
    }

    fn course() -> Mem {
        let mut mem = Mem::new(Box::new(NullMmio));
        put(&mut mem, ACTOR_LIST, PLAYER + NODE);
        put(&mut mem, PLAYER_IDS, 10);
        put(&mut mem, PLAYER_IDS + 4, 11);
        put(&mut mem, BACKGROUND, BG);
        for (i, v) in [0.0_f32, 1000.0, 300.0, 0.0].into_iter().enumerate() {
            put(&mut mem, BG + ZONE_OFFSET + i as u32 * 4, v.to_bits());
        }
        actor(&mut mem, PLAYER, 10, 1, 100.0, 0, OTHER + NODE);
        actor(&mut mem, OTHER, 11, 1, 130.0, PLAYER + NODE, TARGET + NODE);
        actor(&mut mem, TARGET, 12, 3, 160.0, OTHER + NODE, 0);
        mem
    }

    #[test]
    fn disabled_creates_no_exerciser() {
        assert!(Exercise::enabled(false).is_none());
    }

    #[test]
    fn snaps_once_to_a_live_non_player_and_preserves_z() {
        let mut mem = course();
        let mut exercise = Exercise::default();
        let mut input = Input {
            buttons: button::ONE | button::DOWN,
            ..Input::default()
        };
        let x = PLAYER + POS as u32;
        put(&mut mem, x + 8, 77.0_f32.to_bits());
        exercise.before_field(&mut mem, 0, false, &mut input);
        assert_eq!(exercise.visits(), 0);
        assert_eq!(read_word(&mem, x), Some(100.0_f32.to_bits()));

        exercise.before_field(&mut mem, 1, true, &mut input);
        assert_eq!(exercise.visits(), 1);
        assert_eq!(input.buttons, button::DOWN);
        exercise.before_field(&mut mem, 3, true, &mut input);
        assert_eq!(input.buttons, button::DOWN | button::ONE);
        for offset in [POS, PREV_POS] {
            let pos = PLAYER + offset as u32;
            assert_eq!(read_word(&mem, pos), Some(160.0_f32.to_bits()));
            assert_eq!(read_word(&mem, pos + 4), Some(120.0_f32.to_bits()));
        }
        assert_eq!(read_word(&mem, x + 8), Some(77.0_f32.to_bits()));
        input = Input::default();
        exercise.before_field(&mut mem, 11, true, &mut input);
        assert_eq!(input.buttons, button::TWO);
        exercise.before_field(&mut mem, 19, true, &mut input);
        assert!(input.shake);
        exercise.before_field(&mut mem, 46, true, &mut Input::default());
        assert_eq!(exercise.visits(), 1);
    }

    #[test]
    fn rejects_null_unmapped_straddling_and_cyclic_actor_links() {
        let mut mem = course();
        let visits = BTreeSet::new();
        for pointer in [0, u32::MAX, 0xcc00_0000, 0x817f_fffc] {
            put(&mut mem, ACTOR_LIST, pointer);
            assert_eq!(snap(&mut mem, &visits), None);
            put(&mut mem, ACTOR_LIST, PLAYER + NODE);
            put(&mut mem, BACKGROUND, pointer);
            assert_eq!(snap(&mut mem, &visits), None);
            put(&mut mem, BACKGROUND, BG);
        }
        put(&mut mem, ACTOR_LIST, PLAYER + NODE);
        put(&mut mem, TARGET + NODE + 4, PLAYER + NODE);
        assert_eq!(snap(&mut mem, &visits), None);
        put(&mut mem, TARGET + NODE + 4, 0);
        put(&mut mem, TARGET + POS as u32, f32::NAN.to_bits());
        assert_eq!(snap(&mut mem, &visits), None);
        assert_eq!(
            read_word(&mem, PLAYER + POS as u32),
            Some(100.0_f32.to_bits())
        );
    }
}
