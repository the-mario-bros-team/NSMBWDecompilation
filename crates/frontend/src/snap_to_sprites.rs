//! Test-only E1 guest RAM reads and writes between VI fields.

use std::collections::BTreeSet;

use guest_mem::Mem;
use hle_ios::wiimote::{button, Input};
use hle_os::System;

use super::{switch_course, Course, INFO, SCENE_REQUEST, START_RECORD};
use crate::practice::Practice;

// E1: dBaseActor_c's intrusive list (src/actors/base/base_actor.rs),
// daPyMng_c's primary slot IDs, and dBg_c::m_bg_p (hle-os camera.rs).
const ACTOR_LIST: u32 = 0x8042_9da0;
const PLAYER_IDS: u32 = 0x8035_4e10;
const IDS_BY_BUCKET: u32 = 0x8037_7a70; // fManager_c::searchBaseByID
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
const PLAYER_FLAGS: u32 = 0x10d4; // daPlBase_c, bit 0 is ground contact
const MAX_ACTORS: usize = 2048;
const INTERVAL: u64 = 45;
const DPAD: u16 = button::LEFT | button::RIGHT | button::UP | button::DOWN;
const FORMS: [u8; 6] = [2, 6, 7, 5, 4, 3]; // Fire, Ice, Star, Penguin, Propeller, Mini

#[derive(Default)]
struct Combat {
    next: u64,
    form: usize,
}

#[derive(Clone, Copy, PartialEq)]
struct Zone([f32; 4]); // left, right, top, bottom

impl Zone {
    fn contains(self, [x, y]: [f32; 2]) -> bool {
        let [left, right, top, bottom] = self.0;
        (left + 4.0..=right - 4.0).contains(&x) && (bottom + 12.0..=top - 4.0).contains(&y)
    }
}

struct Anchor {
    zone: Zone,
    layer: u8,
    player_id: u32,
    pos: [f32; 2],
}

#[derive(Default)]
pub(super) struct Exercise {
    visited: BTreeSet<u32>,
    next_scan: u64,
    last_snap: Option<u64>,
    ground_after: u64,
    anchor: Option<Anchor>,
    combat: Option<Combat>,
    sweeps: usize,
    rescues: usize,
    retries: usize,
    forms_applied: usize,
    deaths: u32,
    course: Option<Course>,
    retrying: bool,
    retry_map_start: Option<u64>,
}

impl Exercise {
    pub(super) fn enabled(on: bool, combat: bool) -> Option<Self> {
        on.then(|| Self {
            combat: combat.then(Combat::default),
            ..Self::default()
        })
    }

    pub(super) fn summary(&self) -> String {
        let visits = self.visited.len();
        format!(
            "snap-to-sprites: visited {visits} distinct actors across {} teleports ({} sweeps, {} pit rescues, {} course retries, {} form grants)",
            visits + self.sweeps + self.rescues, self.sweeps, self.rescues, self.retries, self.forms_applied
        )
    }

    fn check_deaths(&mut self, deaths: u32) {
        if deaths > self.deaths {
            self.retrying = self.course.is_some();
            self.retry_map_start = None;
            self.anchor = None;
            self.last_snap = None;
        }
        self.deaths = deaths;
    }

    pub(super) fn check_course(
        &mut self,
        sys: &mut System,
        practice: &Practice,
        running: bool,
        field: u64,
        input: &mut Input,
    ) -> Result<(), String> {
        self.check_deaths(practice.stats.deaths);
        if self.retrying {
            if sys.mem.read_u16(SCENE_REQUEST.va()) == Ok(7) {
                // The real map has accepted entry. Keep its selected file,
                // players and transition, using the course we just left.
                self.retrying = false;
                let info = read_word(&sys.mem, INFO.va()).ok_or("missing course retry info")?;
                guest_ram(&sys.mem, info, 0x58).ok_or("invalid course retry info")?;
                if let Some(course) = self.course {
                    switch_course(sys, course)?;
                    self.retries += 1;
                }
            } else if practice.can_retry_actor_course(sys) {
                let start = *self.retry_map_start.get_or_insert(field);
                let elapsed = field.saturating_sub(start);
                if elapsed >= 300 {
                    self.retrying = false;
                } else {
                    input.buttons &= !(DPAD | button::ONE | button::TWO);
                    if elapsed >= 15 && elapsed % 30 < 5 {
                        input.buttons |= button::TWO;
                    }
                }
            }
        } else if running {
            let record = sys.mem.ram(START_RECORD.va(), 16);
            self.course = record.filter(|r| r[12] < 9 && r[13] < 99).map(|r| Course {
                world: r[12],
                level: r[13],
                area: Some(r[6]),
                entrance: Some(r[5]),
                guide: false,
            });
        }
        Ok(())
    }

    pub(super) fn finish_form(&mut self, field: u64, applied: bool) {
        if let Some(combat) = &mut self.combat {
            combat.next = field.saturating_add(90);
            if applied {
                combat.form = (combat.form + 1) % FORMS.len();
                self.forms_applied += 1;
                self.last_snap = None;
                self.next_scan = self.next_scan.max(field.saturating_add(18));
            }
        }
    }

    pub(super) fn before_field(
        &mut self,
        mem: &mut Mem,
        field: u64,
        running: bool,
        input: &mut Input,
    ) -> Option<(u32, u8)> {
        let Some(scene) = running.then(|| Scene::read(mem)).flatten() else {
            self.last_snap = None;
            return None;
        };
        let player = &scene.player;
        if scene.grounded && scene.zone.contains(player.pos) && field >= self.ground_after {
            self.anchor = Some(Anchor {
                zone: scene.zone,
                layer: player.layer,
                player_id: player.id,
                pos: player.pos,
            });
        }
        if self.anchor.as_ref().is_some_and(|anchor| {
            anchor.zone == scene.zone
                && anchor.layer == player.layer
                && anchor.player_id == player.id
                && scene.falling
                && player.pos[1] < (anchor.pos[1] - 88.0).max(scene.zone.0[3] + 32.0)
                && write_position(mem, player.addr, anchor.pos).is_some()
        }) {
            self.rescues += 1;
            self.last_snap = None;
            self.next_scan = field.saturating_add(INTERVAL);
            self.ground_after = field.saturating_add(6);
            return None;
        }
        if let Some(combat) = self.combat.as_ref().filter(|combat| {
            field >= combat.next
                && field >= self.ground_after
                && scene.grounded
                && scene.zone.contains(player.pos)
                && self
                    .last_snap
                    .is_none_or(|start| field.saturating_sub(start) >= 37)
        }) {
            return Some((player.addr, FORMS[combat.form]));
        }

        if field >= self.next_scan {
            self.next_scan = field.saturating_add(INTERVAL);
            let destination = scene
                .destination(mem, &self.visited)
                .and_then(|(target, pos)| {
                    write_position(mem, player.addr, pos)?;
                    Some(target)
                });
            if let Some(target) = destination {
                self.ground_after = field.saturating_add(6);
                if let Some(id) = target {
                    self.visited.insert(id);
                    self.last_snap = Some(field);
                } else {
                    self.sweeps += 1;
                    self.last_snap = None;
                }
            }
        }
        if let Some(phase @ 0..=36) = self.last_snap.and_then(|start| field.checked_sub(start)) {
            pulse(input, phase, self.combat.is_some());
        }
        None
    }
}

fn pulse(input: &mut Input, phase: u64, combat: bool) {
    // Release before firing even if a replay was holding run or jump.
    input.buttons &= !(button::ONE | button::TWO);
    input.shake = false;
    if combat {
        input.buttons &= !DPAD;
        match phase {
            2..=9 => input.buttons |= button::ONE | button::DOWN,
            13..=18 => input.buttons |= button::TWO,
            20..=26 => input.buttons |= button::LEFT, // World-down on the sideways Wii Remote.
            30..=33 => {
                input.buttons |= button::ONE;
                input.shake = true;
            }
            34..=36 => input.buttons |= button::DOWN,
            _ => {}
        }
    } else {
        match phase {
            2..=5 => input.buttons |= button::ONE,
            10..=13 => input.buttons |= button::TWO,
            18..=22 => input.shake = true,
            _ => {}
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

fn active_actor(mem: &Mem, addr: u32) -> Option<Actor> {
    let base = guest_ram(mem, addr, 0x10)?;
    // FBase group 2 is the actor group. Creating/deleting or suspended
    // objects are not safe targets, even while their nodes are linked.
    let id = word(base, 0);
    if id == 0 || base[0xa] != 1 || base[0xb] != 0 || base[0xe] != 2 || base[0xf] & 2 != 0 {
        return None;
    }
    let actor = guest_ram(mem, addr, LAYER + 1)?;
    Some(Actor {
        addr,
        id,
        kind: actor[KIND],
        layer: actor[LAYER],
        pos: [finite(actor, POS)?, finite(actor, POS + 4)?],
    })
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
        actors.extend(active_actor(mem, addr));
        prev = node;
        node = word(link, 4);
    }
    None
}

fn player_by_id(mem: &Mem, id: u32) -> Option<Actor> {
    if id == 0 {
        return None;
    }
    let mut node = read_word(mem, IDS_BY_BUCKET + 8 * (id & 7))?;
    for _ in 0..MAX_ACTORS {
        let link = guest_ram(mem, node, 12)?;
        let addr = word(link, 8);
        if read_word(mem, addr) == Some(id) {
            let player = active_actor(mem, addr)?;
            // Scroll mode changes when the player is in a bubble or a demo.
            return (player.kind == 1 && mem.ram(addr.checked_add(PLAYER_MODE)?, 1)?[0] == 0)
                .then_some(player);
        }
        node = word(link, 4);
    }
    None
}

struct Scene {
    player: Actor,
    ids: [u32; 4],
    zone: Zone,
    grounded: bool,
    falling: bool,
}

impl Scene {
    fn read(mem: &Mem) -> Option<Self> {
        let slots = guest_ram(mem, PLAYER_IDS, 16)?;
        let ids = std::array::from_fn(|i| word(slots, i * 4));
        let player = player_by_id(mem, ids[0])?;
        let bg = read_word(mem, BACKGROUND)?;
        guest_ram(mem, bg, 4)?;
        let bounds = guest_ram(mem, bg.checked_add(ZONE_OFFSET)?, 16)?;
        let zone = Zone([
            finite(bounds, 0)?,
            finite(bounds, 4)?,
            finite(bounds, 8)?,
            finite(bounds, 12)?,
        ]);
        let grounded = read_word(mem, player.addr.checked_add(PLAYER_FLAGS)?)? & 1 != 0;
        let speed_y = f32::from_bits(read_word(mem, player.addr.checked_add(SPEED as u32 + 4)?)?);
        let falling = speed_y.is_finite() && speed_y < -1.0;
        Some(Self {
            player,
            ids,
            zone,
            grounded,
            falling,
        })
    }

    /// Inner None means a forward sweep rather than an actor visit.
    fn destination(&self, mem: &Mem, visited: &BTreeSet<u32>) -> Option<(Option<u32>, [f32; 2])> {
        let player = &self.player;
        if !self.zone.contains(player.pos) {
            return None;
        }
        let actors = live_actors(mem)?;
        // The ID registry may still have an object while its stage list is
        // being replaced. Require both lists to agree before a scheduled move.
        if !actors
            .iter()
            .any(|actor| actor.id == player.id && actor.addr == player.addr)
        {
            return None;
        }
        let target = actors
            .iter()
            .filter(|actor| {
                actor.layer == player.layer
                    && !matches!(actor.kind, 1 | 2)
                    && !self.ids.contains(&actor.id)
                    && !visited.contains(&actor.id)
            })
            .filter_map(|actor| {
                let [x, y] = actor.pos;
                let [dx, dy] = [x - player.pos[0], y - player.pos[1]];
                let position = [x - 12.0, y + 28.0];
                (self.zone.contains(actor.pos)
                    && self.zone.contains(position)
                    && (-128.0..=560.0).contains(&dx)
                    && dy.abs() <= 160.0)
                    .then_some((actor.id, position, dx * dx + dy * dy))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((id, pos, _)) = target {
            return Some((Some(id), pos));
        }
        let [x, y] = player.pos;
        let next = (x + 240.0).min(self.zone.0[1] - 16.0);
        let pos = [next, y + 8.0];
        (self.grounded && next - x >= 8.0 && self.zone.contains(pos)).then_some((None, pos))
    }
}

fn write_position(mem: &mut Mem, player: u32, destination: [f32; 2]) -> Option<()> {
    // Change x/y only. Keep the previous position in sync so collision
    // never sweeps all the way from the old location. Leave z and its
    // motion untouched. Acquire the whole write range before changing it.
    let ram = mem.ram_mut(player.checked_add(POS as u32)?, SPEED + 8 - POS)?;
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
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::NullMmio;

    const PLAYER: u32 = 0x8120_0000;
    const OTHER: u32 = PLAYER + 0x2000;
    const TARGET: u32 = OTHER + 0x2000;
    const BG: u32 = 0x8100_0000;
    const PLAYER_LINK: u32 = 0x8130_0000;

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
        put(&mut mem, IDS_BY_BUCKET + 8 * (10 & 7), PLAYER_LINK);
        put(&mut mem, PLAYER_LINK + 8, PLAYER);
        put(&mut mem, BACKGROUND, BG);
        for (i, v) in [0.0_f32, 1000.0, 300.0, 0.0].into_iter().enumerate() {
            put(&mut mem, BG + ZONE_OFFSET + i as u32 * 4, v.to_bits());
        }
        actor(&mut mem, PLAYER, 10, 1, 100.0, 0, OTHER + NODE);
        actor(&mut mem, OTHER, 11, 1, 130.0, PLAYER + NODE, TARGET + NODE);
        actor(&mut mem, TARGET, 12, 3, 160.0, OTHER + NODE, 0);
        put(&mut mem, PLAYER + PLAYER_FLAGS, 1);
        mem
    }

    #[test]
    fn disabled_creates_no_exerciser() {
        assert!(Exercise::enabled(false, false).is_none());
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
        assert!(exercise.visited.is_empty());
        assert_eq!(read_word(&mem, x), Some(100.0_f32.to_bits()));

        exercise.before_field(&mut mem, 1, true, &mut input);
        assert_eq!(exercise.visited.len(), 1);
        assert_eq!(input.buttons, button::DOWN);
        exercise.before_field(&mut mem, 3, true, &mut input);
        assert_eq!(input.buttons, button::DOWN | button::ONE);
        for offset in [POS, PREV_POS] {
            let pos = PLAYER + offset as u32;
            assert_eq!(read_word(&mem, pos), Some(148.0_f32.to_bits()));
            assert_eq!(read_word(&mem, pos + 4), Some(128.0_f32.to_bits()));
        }
        assert_eq!(read_word(&mem, x + 8), Some(77.0_f32.to_bits()));
        input = Input::default();
        exercise.before_field(&mut mem, 11, true, &mut input);
        assert_eq!(input.buttons, button::TWO);
        exercise.before_field(&mut mem, 19, true, &mut input);
        assert!(input.shake);
        exercise.before_field(&mut mem, 46, true, &mut Input::default());
        assert_eq!(exercise.visited.len(), 1);
        assert_eq!(exercise.sweeps, 1);
        assert_eq!(read_word(&mem, x), Some(388.0_f32.to_bits()));
    }

    #[test]
    fn rejects_null_unmapped_straddling_and_cyclic_actor_links() {
        let mut mem = course();
        let visits = BTreeSet::new();
        let destination = |mem: &Mem| Scene::read(mem)?.destination(mem, &visits);
        for pointer in [0, u32::MAX, 0xcc00_0000, 0x817f_fffc] {
            put(&mut mem, ACTOR_LIST, pointer);
            assert_eq!(destination(&mem), None);
            put(&mut mem, ACTOR_LIST, PLAYER + NODE);
            put(&mut mem, BACKGROUND, pointer);
            assert_eq!(destination(&mem), None);
            put(&mut mem, BACKGROUND, BG);
        }
        put(&mut mem, ACTOR_LIST, PLAYER + NODE);
        put(&mut mem, TARGET + NODE + 4, PLAYER + NODE);
        assert_eq!(destination(&mem), None);
        put(&mut mem, TARGET + NODE + 4, 0);
        put(&mut mem, TARGET + POS as u32, f32::NAN.to_bits());
        assert_eq!(destination(&mem), Some((None, [340.0, 108.0])));
        assert_eq!(
            read_word(&mem, PLAYER + POS as u32),
            Some(100.0_f32.to_bits())
        );
    }

    #[test]
    fn sweep_stops_at_the_right_margin() {
        let mut mem = course();
        let visits = BTreeSet::from([12]);
        let x = PLAYER + POS as u32;
        put(&mut mem, x, 900.0_f32.to_bits());
        let scene = Scene::read(&mem).unwrap();
        assert_eq!(
            scene.destination(&mem, &visits),
            Some((None, [984.0, 108.0]))
        );
        put(&mut mem, x, 984.0_f32.to_bits());
        let scene = Scene::read(&mem).unwrap();
        assert_eq!(scene.destination(&mem, &visits), None);
    }

    #[test]
    fn rescues_a_falling_player_but_never_writes_to_a_stale_slot() {
        let mut mem = course();
        let mut exercise = Exercise::default();
        let mut input = Input::default();
        exercise.before_field(&mut mem, 1, true, &mut input);
        let y = PLAYER + POS as u32 + 4;
        put(&mut mem, PLAYER + PLAYER_FLAGS, 0);
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-8.0_f32).to_bits());
        put(&mut mem, y, 25.0_f32.to_bits());
        exercise.before_field(&mut mem, 7, true, &mut input);
        assert_eq!(exercise.rescues, 1);
        assert_eq!(read_word(&mem, y), Some(100.0_f32.to_bits()));

        put(&mut mem, y, 15.0_f32.to_bits());
        put(&mut mem, PLAYER + SPEED as u32 + 4, (-8.0_f32).to_bits());
        put(&mut mem, PLAYER_LINK + 8, u32::MAX);
        exercise.before_field(&mut mem, 8, true, &mut input);
        assert_eq!(exercise.rescues, 1);
        assert_eq!(read_word(&mem, y), Some(15.0_f32.to_bits()));

        exercise.course = Some(Course {
            world: 0,
            level: 0,
            area: None,
            entrance: None,
            guide: false,
        });
        exercise.check_deaths(1);
        assert!(exercise.retrying);
        assert!(exercise.anchor.is_none());
        assert_eq!(exercise.visited.len(), 1);
        exercise.retrying = false;
        exercise.check_deaths(1);
        assert!(!exercise.retrying);
    }

    #[test]
    fn combat_cycles_all_forms_and_creates_a_world_down_edge() {
        let mut mem = course();
        let mut exercise = Exercise::enabled(true, true).unwrap();
        let mut input = Input::default();
        for (i, form) in [2, 6, 7, 5, 4, 3, 2].into_iter().enumerate() {
            let field = i as u64 * 90;
            assert_eq!(
                exercise.before_field(&mut mem, field, true, &mut input),
                Some((PLAYER, form))
            );
            exercise.finish_form(field, true);
        }
        assert_eq!(exercise.forms_applied, 7);
        input = Input {
            buttons: button::DOWN | button::TWO,
            ..Input::default()
        };
        pulse(&mut input, 20, true);
        assert_eq!(input.buttons, button::LEFT);
        pulse(&mut input, 31, true);
        assert_eq!(input.buttons, button::ONE);
        assert!(input.shake);
    }
}
