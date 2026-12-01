//! `daEnTobiPuku_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Seeds the `met_toge` run speed, flips it by side and arms `+0x5F4`.
///
/// `0x800B2EE0(3)` yields an index into the three-entry table at
/// `0x80B31F98`; the chosen speed is negated when the `+0x348` side byte is
/// `1`. The body then writes the vertical speed, the turn rate and the three
/// speed words from `0x80B31FA4`/`0x80B31FA8`/`0x80B31F80`/`0x80B31FAC`.
///
/// # Original
/// - Ghidra: `FUN_80b0f760` at `0x80B0F760` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f760_FUN_80b0f760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF4`, `+0xF8`, `+0xFC`, `+0x114` and `+0x5F4`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table index, the side test and the six stores are literal.
pub unsafe fn fn_80b0f760(this: usize) {
    let index = call1(FN_800B2EE0, 3) as usize;
    let speed = read_f32(crate::platform::rel(EN115_DAT_80B31F98) + index * 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31FA4)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(EN115_DAT_80B31FA8)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(EN115_DAT_80B31F80)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31FAC)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(crate::platform::rel(EN115_DAT_80B31F80)));
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(1);
}

/// Water-wave timered state machine.
///
/// # Original
/// - Ghidra: `FUN_80b0f800` at `0x80B0F800` (560 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b0f800_FUN_80b0f800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water-wave actor; `+0x5EC` is the two-state selector,
///   `+0x5F0` the re-arm countdown, `+0x5F8..+0x600` the effect record and
///   `+0x604` the effect-slot vtable owner.
///
/// # Side effects
/// Decrements `+0x5F0`, refreshes `+0x5FC` from the stage surface height, runs
/// the two shared base steps, advances the state machine, and on a transition
/// writes the whole effect record, requests `0x1DB`/`0x1DC` on the sound
/// manager and `6`/`7` on the water helper.
///
/// # Safety
/// The actor, its `+0x604` vtable owner, the stage pointer at `0x80429DD0`
/// and the sound manager at `0x80429D5C` must be live.
///
/// # Confidence
/// high - the two states, the surface field and every call argument are
/// literal; the float at the `+0xB0` call is the raw stage field, not the
/// `+0x5FC` sum (the `fadds` writes `f0`, and only `f0` is stored).
pub unsafe fn fn_80b0f800(this: usize) {
    let stage = platform::read_u32(W130_PTR_80429DD0) as usize;

    if crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() != 0 {
        // 0x80B0F828: tick the countdown and keep the slot glued to the surface.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() - 1);
        let surface = read_f32(stage + 0x8FEC4);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(W130_DAT_80B31FB0)) + surface);
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        let _ = call4_f64(
            platform::read_u32(vtable + 0xB0) as usize,
            surface as f64,
            (this + 0x5F8) as u32,
            0,
            0,
        );
    }

    call1(W130_FN_8006CDE0, this as u32);
    call1(W130_FN_800955F0, this as u32);

    // 0x80B0F884: the two-state selector at `+0x5EC`.
    let mut event = 0u32;
    let state = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5ec() as i32;
    if state == 0 {
        if read_f32(crate::platform::rel(W130_DAT_80B31FB4)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= read_f32(stage + 0x8FEC4) {
            crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(1);
            event = 1;
        }
    } else if state == 1
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(W130_DAT_80B31F80))
        && read_f32(crate::platform::rel(W130_DAT_80B31FB8)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() < read_f32(stage + 0x8FEC4)
    {
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(2);
        event = 2;
    }

    if event != 0 {
        // 0x80B0F914: arm the effect record and pick the sound/water arm.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(0x50);
        let surface = read_f32(stage + 0x8FEC4);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f8(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(W130_DAT_80B31FB0)) + surface);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_600(platform::read_u32(crate::platform::rel(W130_DAT_80B31FBC)));
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        let _ = call6(
            platform::read_u32(vtable + 0xA0) as usize,
            (this + 0x604) as u32,
            crate::platform::rel(W130_STR_WM_EN_WATERWAVE_IN),
            0,
            (this + 0x5F8) as u32,
            0,
            0,
        );

        let sound = platform::read_u32(W130_PTR_80429D5C);
        let (slot, id, mode) = if event == 1 { (0, 0x1DB, 7) } else { (1, 0x1DC, 6) };
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(slot);
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(W130_FN_8006A4B0, record.as_mut_ptr() as u32, (this + 0x5F8) as u32);
        call4(W130_FN_80197F00, sound, id, record.as_ptr() as u32, 0);
        let _ = call2_f64_2u32(
            W130_FN_80078410,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f8() as f64,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5fc() as f64,
            stage as u32,
            mode,
        );
    }
}
