//! `daEnJimenFPakkun_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame step of the first attack (`Atta...`) state.
///
/// Releases the `+0x544` holder through its vtable slot `+0x1C`, runs the base
/// actor updates when the direction word is `0`, refreshes facing and angle,
/// decrements the countdown at `+0x770`, and switches to the first `Atta...`
/// descriptor when the countdown reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a90250` at `0x80A90250` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90250_FUN_80a90250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Side effects
/// Runs one virtual release, base updates, and writes `+0x348`, `+0xEC` and
/// `+0x770`; may switch state.
///
/// # Safety
/// The actor, its `+0x544` holder and class vtable must be live.
///
/// # Confidence
/// high - all calls and stores are explicit.
pub unsafe fn fn_80a90250(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if platform::read_u32(actor + 0x764) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        // observed: 0x80072BC0 is the ground/airborne query on +0x1EC.
        if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E974))));
        }
    }

    let facing = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    fn_80a90110(actor);

    let timer = platform::read_u32(actor + 0x770).wrapping_sub(1);
    platform::write_u32(actor + 0x770, timer);
    if (timer as i32) < 1 {
        switch_state(actor, crate::platform::rel(STATE_80B73E38));
    }
}

/// Per-frame step of the second attack (`Atta...`) state.
///
/// Same base updates as [`fn_80a90250`], but the countdown is only decremented
/// while positive. The target query ([`fn_80a90030`]) then decides the attack
/// side: no target becomes `0`, the direction word inverts the stored side,
/// the chosen clip is `fire_attack_down` or `fire_attack_up`, and a non-zero
/// `+0x584` query finally switches to the second `Atta...` descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a90330` at `0x80A90330` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90330_FUN_80a90330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Side effects
/// Runs a virtual release and base updates, writes `+0x348`, `+0xEC`,
/// `+0x770` and `+0x774`, binds one clip and may switch state.
///
/// # Safety
/// The actor, its holders and class vtable must be live.
///
/// # Confidence
/// high - every branch, clip name and store is explicit; the dropped scratch
/// argument of the target query is supplied locally.
pub unsafe fn fn_80a90330(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if platform::read_u32(actor + 0x764) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E974)));
        }
    }

    let timer = platform::read_u32(actor + 0x770);
    if (timer as i32) > 0 {
        platform::write_u32(actor + 0x770, timer - 1);
    }

    // observed: the export passes an unused stack block as the query's second
    // argument; the definition itself takes the actor only.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let mut target = fn_80a90030(actor, scratch.as_mut_ptr() as usize);
    fn_80a90110(actor);

    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        if target == 0xFFFF_FFFF {
            target = 0;
        }
        let mut side = target;
        if platform::read_u32(actor + 0x764) == 1 {
            side = target ^ 1;
        }
        platform::write_u32(actor + 0x774, side);

        if target == 0 {
            call4_f64(
                FN_80030140,
                read_f32(crate::platform::rel(DAT_80B2E974)) as f64,
                actor as u32,
                crate::platform::rel(STR_80B500CC) as u32,
                1,
            );
        } else {
            call4_f64(
                FN_80030140,
                read_f32(crate::platform::rel(DAT_80B2E974)) as f64,
                actor as u32,
                crate::platform::rel(STR_80B500E0) as u32,
                1,
            );
        }
        switch_state(actor, crate::platform::rel(STATE_80B73E78));
    }
}
