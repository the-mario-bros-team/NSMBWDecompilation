//! Read-only player actor and position lookups in guest RAM.

use game_version::E1;
use guest_mem::Mem;

fn read32(mem: &Mem, a: u32) -> Option<u32> {
    mem.ram(a, 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

fn readf(mem: &Mem, a: u32) -> Option<f32> {
    read32(mem, a).map(f32::from_bits).filter(|v| v.is_finite())
}

/// Player `i`'s position (0-based): `daPyMng_c`'s player IDs (0x80354E10,
/// one word per player), looked up as `fManager_c::searchBaseByID` does
/// (lists at 0x80377A70 by ID & 7, nodes linked at +4 with their `fBase_c`
/// at +8, its ID at +0), then the actor's position (`dBaseActor_c`, +0xAC).
pub fn player_position(mem: &Mem, i: usize) -> Option<[f32; 2]> {
    let base = player_actor(mem, i)?;
    Some([readf(mem, base + 0xAC)?, readf(mem, base + 0xB0)?])
}

/// Player `i`'s actor (see [`player_position`]).
pub fn player_actor(mem: &Mem, i: usize) -> Option<u32> {
    let id = read32(mem, E1(0x8035_4E10).va() + 4 * i as u32)?;
    if id == 0 {
        return None;
    }
    let mut node = read32(mem, E1(0x8037_7A70).va() + 8 * (id & 7))?;
    for _ in 0..10_000 {
        if node == 0 {
            return None;
        }
        let base = read32(mem, node + 8)?;
        if read32(mem, base)? == id {
            return Some(base);
        }
        node = read32(mem, node + 4)?;
    }
    None
}
