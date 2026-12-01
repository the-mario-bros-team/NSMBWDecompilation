//! `daEnChochinAnkoh_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Places the walk clip and stores the per-side offset pair.
///
/// # Original
/// - Ghidra: `FUN_80a33b20` at `0x80A33B20` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33b20_FUN_80a33b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the `swim` clip at rate `0.0`, writes `+0xE8..+0xF0`. The
/// `+0x678` selector chooses the `0.5` or the `0.25` side table.
///
/// # Safety
/// The model resource and the `+0x348` side byte must be valid.
///
/// # Confidence
/// high - the two table bases, the selector and the three stores are literal.
pub unsafe fn fn_80a33b20(this: usize) {
    fn_80a33ab0(read_f32(crate::platform::rel(W99_F32_80B2BF50)) as f64, this, crate::platform::rel(W99_STR_80B3D538));

    let zero = read_f32(crate::platform::rel(W99_F32_80B2BF50));
    let table = if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_678() == 0 {
        crate::platform::rel(W99_TABLE_80B3D510)
    } else {
        crate::platform::rel(W99_TABLE_80B3D518)
    };
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(table + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Steps the holders and points the actor at the recorded direction.
///
/// # Original
/// - Ghidra: `FUN_80a33bd0` at `0x80A33BD0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33bd0_FUN_80a33bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, the base call `0x8006CD40`, one normalisation and the
/// `+0x100` angle write.
///
/// # Safety
/// The `+0x544`/`+0x604`/`+0x630` holders and the `0x80170A00` normaliser must
/// be valid.
///
/// # Confidence
/// medium - the slots and stores are literal; the normaliser is identified by
/// its single-vector call shape.
pub unsafe fn fn_80a33bd0(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    invoke_slot(this + 0x604, 0x14);
    invoke_slot(this + 0x630, 0x14);
    call1(FN_8006CD40, this as u32);

    let mut direction = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits(),
        platform::read_u32(crate::platform::rel(W99_F32_80B2BF50)),
    ]);
    call1(
        W99_FN_80170A00,
        direction.as_mut_ptr() as usize as u32,
    );
    fn_80a33970(this, direction.as_ptr() as usize, 0x100);
}

/// Steps the holders, rechecks the target and refreshes the offset pair.
///
/// The `+0x394` holder is asked for its embedded object (slot `+0x2C`), and
/// that object's slot `+0x18` is called with the `0x80B70218` state
/// descriptor. A non-zero answer re-runs [`fn_80a33ab0`] with the `swim` clip.
/// The `+0xE8..+0xF0` pair, the `+0xF4` copy, `+0x11C = 0.03125` and the two
/// angle speeds follow from the `0x678` selector and the `(word >> 8) & 0xF`
/// nibble (plus one) of the spawn word.
///
/// # Original
/// - Ghidra: `FUN_80a33c70` at `0x80A33C70` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33c70_FUN_80a33c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the clip, writes `+0xE8..+0xF4`, `+0x11C`, `+0x668` and `+0x66C`.
///
/// # Safety
/// The `+0x394` holder and its embedded object's vtable must be readable.
///
/// # Confidence
/// medium - all offsets and the nibble are literal; the name test is a
/// virtual call whose receiver is inferred, and the two speed products use the
/// compiler's `2^52` conversion.
pub unsafe fn fn_80a33c70(this: usize) {
    let holder = invoke_slot(this + 0x394, 0x2C) as usize;
    let holder_vtable = platform::read_u32(holder) as usize;
    let matched = call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        holder as u32,
        crate::platform::rel(W99_STATE_80B70218) as u32,
    );
    if matched != 0 {
        fn_80a33ab0(read_f32(crate::platform::rel(W99_F32_80B2BF50)) as f64, this, crate::platform::rel(W99_STR_80B3D538));
    }

    let zero = read_f32(crate::platform::rel(W99_F32_80B2BF50));
    let table = if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_678() == 0 {
        crate::platform::rel(W99_TABLE_80B3D510)
    } else {
        crate::platform::rel(W99_TABLE_80B3D518)
    };
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(table + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(W99_F32_80B2C018))));

    let steps = (((platform::read_u32(this + 4) >> 8) & 0xF) as i32 + 1) as f32;
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_unk_668(read_f32(crate::platform::rel(W99_F32_80B2BFCC)) * steps);
    crate::game::layouts::DaEnChochinAnkoh::at(this as usize).set_unk_66c(read_f32(crate::platform::rel(W99_F32_80B2BFCC)) * -steps);
}

/// Steps the holders and turns around when the position crosses either bound.
///
/// With side `1` the actor turns when `+0xAC` is left of
/// `+0x670 + +0x66C`; otherwise it turns when `+0xAC` is right of
/// `+0x670 + +0x668`. The target state is `0x80B70258`.
///
/// # Original
/// - Ghidra: `FUN_80a33dc0` at `0x80A33DC0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33dc0_FUN_80a33dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, two base calls and a possible state change.
///
/// # Safety
/// The three holders and the class vtable must be valid.
///
/// # Confidence
/// high - both comparisons, the two offsets and the state descriptor are
/// literal.
pub unsafe fn fn_80a33dc0(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    invoke_slot(this + 0x604, 0x14);
    invoke_slot(this + 0x630, 0x14);
    call1(FN_8006CD90, this as u32);
    call1(FN_800955F0, this as u32);

    let position = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        if position < crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_670() + crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_66c() {
            switch_state(this, crate::platform::rel(W99_STATE_80B70258));
        }
    } else if crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_670() + crate::game::layouts::DaEnChochinAnkoh::at(this as usize).unk_668() < position {
        switch_state(this, crate::platform::rel(W99_STATE_80B70258));
    }
}

/// Steps the holders and hands the range test its chance to advance.
///
/// # Original
/// - Ghidra: `FUN_80a33ef0` at `0x80A33EF0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33ef0_FUN_80a33ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Three virtual steps, two base calls and a possible switch to the
/// `0x80B70218` state.
///
/// # Safety
/// The three holders and the class vtable must be valid.
///
/// # Confidence
/// high - the call order, the test and the state descriptor are literal.
pub unsafe fn fn_80a33ef0(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    invoke_slot(this + 0x604, 0x14);
    invoke_slot(this + 0x630, 0x14);
    call1(FN_8006CD90, this as u32);
    call1(FN_800955F0, this as u32);
    if fn_80a33920(this) != 0 {
        switch_state(this, crate::platform::rel(W99_STATE_80B70218));
    }
}

/// Places the `wait` clip and clears the offset triple.
///
/// # Original
/// - Ghidra: `FUN_80a33f90` at `0x80A33F90` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a33f90_FUN_80a33f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Rebinds the `wait` clip at rate `0.0` and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The model resource and the `+0x584` holder must be valid.
///
/// # Confidence
/// high - the clip address, the rate and the three stores are literal.
pub unsafe fn fn_80a33f90(this: usize) {
    fn_80a33ab0(read_f32(crate::platform::rel(W99_F32_80B2BF50)) as f64, this, crate::platform::rel(W99_STR_80B3D540));
    let zero = read_f32(crate::platform::rel(W99_F32_80B2BF50));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
}

/// Runs the three holder steps without touching the actor.
///
/// # Original
/// - Ghidra: `FUN_80a34000` at `0x80A34000` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34000_FUN_80a34000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `ankou` actor.
///
/// # Side effects
/// Slots `+0x1C` of `+0x544` and `+0x14` of `+0x604`/`+0x630`.
///
/// # Safety
/// All three holders must be constructed.
///
/// # Confidence
/// high - three virtual calls and nothing else.
pub unsafe fn fn_80a34000(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    invoke_slot(this + 0x604, 0x14);
    invoke_slot(this + 0x630, 0x14);
}
