//! `daEnGabon_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `wait` animation and clears the three speed words.
///
/// [`FN_80A5E1A0`] binds `wait` at blend time 0.0, [`fn_80a5e230`] re-binds the
/// same clip with flag 0, and the three speeds at `+0xE8..+0xF0` are set to
/// 0.0.
///
/// # Original
/// - Ghidra: `FUN_80a5e360` at `0x80A5E360` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e360_FUN_80a5e360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and writes three floats.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name and every store are explicit.
pub unsafe fn fn_80a5e360(actor: usize) {
    call4_f64(
        crate::platform::rel(FN_80A5E1A0),
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        actor as u32,
        crate::platform::rel(STR_WAIT_80B47890) as u32,
        0,
    );
    fn_80a5e230(actor, crate::platform::rel(STR_WAIT_80B47890), 0);
    let zero = platform::read_f32(crate::platform::rel(DAT_80B2D19C));
    write_f32(actor + 0xE8, zero);
    write_f32(actor + 0xEC, zero);
    write_f32(actor + 0xF0, zero);
}

/// Attack-window per-frame handler.
///
/// Runs the two holder updates, the base step and the ground test, then the
/// turn clamp. An impact frame (`+0x1EC`) clears the vertical speed and plays
/// one of the two landing smokes through [`fn_80a5e2c0`] depending on the
/// current animation frame. Finally it compares the actor x against the stage
/// reference `0x80429E00` (`+0x38`/`+0x40`) and enters
/// `daEnGabon_c::StateID_Attack` when the actor is outside the window.
///
/// # Original
/// - Ghidra: `FUN_80a5e3e0` at `0x80A5E3E0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e3e0_FUN_80a5e3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Runs holder updates, may spawn a landing smoke and may switch state.
///
/// # Safety
/// All holders, the `+0x1EC` record and the stage reference must be valid.
///
/// # Confidence
/// high - every call, comparison and state switch is explicit.
pub unsafe fn fn_80a5e3e0(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if (platform::read_u32(actor + 4) >> 8) & 1 == 0 {
        let direction = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        platform::write_u8(actor + 0x348, direction);
    } else {
        platform::write_u8(actor + 0x348, 0);
    }

    fn_80a5d950(actor);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
        // inferred: the first `0x801690E0` call prints without its f64
        // operand; the same helper is called with 0.0 at every other site.
        if call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x584) as u32,
        ) == 0
        {
            if call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D1EC)) as f64,
                (actor + 0x584) as u32,
            ) != 0
            {
                fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x648,
                );
            }
        } else {
            fn_80a5e2c0(
                platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                actor,
                actor + 0x654,
            );
        }
    }

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let origin = read_f32(reference + 0x38);
    let field = platform::read_u32(DAT_80429DD0) as usize;
    if origin - read_f32(field + 0x8FEA8) < platform::read_f32(crate::platform::rel(DAT_80B2D19C)) {
        if origin <= platform::read_f32(crate::platform::rel(DAT_80B2D1F0)) + read_f32(actor + 0xAC) {
            let vtable = platform::read_u32(actor + 0x60) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
            );
        }
    } else if read_f32(actor + 0xAC) - platform::read_f32(crate::platform::rel(DAT_80B2D1F0))
        <= origin + read_f32(reference + 0x40)
    {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    }
}

/// Turn/window per-frame handler with a start-up timer.
///
/// Resets the `+0x5C0` holder when `0x80166F20` reports it active, runs the
/// base step and ground test, then the turn clamp. A successful clamp at frame
/// 0.0 or 20.0 arms the `0xCB2` impact marker. The impact branch at `+0x1EC`
/// plays the landing smoke; the `+0x5FC` counter either holds the actor in
/// place or counts down while `+0x638` counts through the last 24 frames.
///
/// # Original
/// - Ghidra: `FUN_80a5e6a0` at `0x80A5E6A0` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e6a0_FUN_80a5e6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Holder updates, one state switch, one landing smoke and three counters.
///
/// # Safety
/// All holders and the stage reference must be valid.
///
/// # Confidence
/// high - the timer interlock and every call are explicit.
pub unsafe fn fn_80a5e6a0(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if call2(FN_80166F20, (actor + 0x5C0) as u32, 0) != 0 {
        call3_f64(
            FN_80166EF0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
        call3_f64(
            FN_80166F10,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if (platform::read_u32(actor + 4) >> 8) & 1 == 0 {
        let direction = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        platform::write_u8(actor + 0x348, direction);
    } else {
        platform::write_u8(actor + 0x348, 0);
    }

    if fn_80a5d950(actor) != 0
        && (call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x584) as u32,
        ) != 0
            || call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D1F8)) as f64,
                (actor + 0x584) as u32,
            ) != 0)
    {
        platform::write_u16(actor + 0x660, 0xCB2);
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
        // inferred: as in [`fn_80a5e3e0`], the dropped f64 operand is 0.0.
        if call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x584) as u32,
        ) == 0
        {
            if call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D1EC)) as f64,
                (actor + 0x584) as u32,
            ) != 0
            {
                fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x648,
                );
            }
        } else {
            fn_80a5e2c0(
                platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                actor,
                actor + 0x654,
            );
        }
    }

    if platform::read_i32(actor + 0x5FC) < 1 {
        if (platform::read_u32(actor + 4) >> 4) & 1 == 0 {
            let reference = platform::read_u32(DAT_80429E00) as usize;
            if read_f32(reference + 0x3C)
                < platform::read_f32(crate::platform::rel(DAT_80B2D1FC)) + read_f32(actor + 0xB0)
            {
                return;
            }
        }
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    } else {
        let timer = platform::read_i32(actor + 0x5FC) - 1;
        platform::write_i32(actor + 0x5FC, timer);
        if timer > 0x17 && platform::read_i32(actor + 0x638) > 0 {
            let count = platform::read_i32(actor + 0x638) - 1;
            platform::write_i32(actor + 0x638, count);
            if count == 0 {
                call3_f64(
                    FN_80166F10,
                    platform::read_f32(crate::platform::rel(DAT_80B2D198)) as f64,
                    (actor + 0x5C0) as u32,
                    0,
                );
            }
        }
    }
}

/// Landing/walk-out per-frame handler.
///
/// Runs the base step and ground test, the turn clamp and the impact branch,
/// then leaves through `daEnGabon_c::StateID_Attack` when the `+0x584` holder
/// is at its start or at frame 20.0.
///
/// # Original
/// - Ghidra: `FUN_80a5e8c0` at `0x80A5E8C0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e8c0_FUN_80a5e8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Holder updates, one landing smoke and one state switch.
///
/// # Safety
/// All holders and the `+0x1EC` record must be valid.
///
/// # Confidence
/// high - the two clamp branches and the state switch are explicit.
pub unsafe fn fn_80a5e8c0(actor: usize) {
    let animation_vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );

    if call2(FN_80166F20, (actor + 0x5C0) as u32, 0) != 0 {
        call3_f64(
            FN_80166EF0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
        call3_f64(
            FN_80166F10,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x5C0) as u32,
            0,
        );
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if (platform::read_u32(actor + 4) >> 8) & 1 == 0 {
        let direction = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        platform::write_u8(actor + 0x348, direction);
    } else {
        platform::write_u8(actor + 0x348, 0);
    }

    if fn_80a5d950(actor) != 0 {
        if platform::read_u8(actor + 0x348) == 0 {
            if call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
                (actor + 0x584) as u32,
            ) != 0
            {
                platform::write_u16(actor + 0x660, 0xCB2);
            }
        } else if call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D1F8)) as f64,
            (actor + 0x584) as u32,
        ) != 0
        {
            platform::write_u16(actor + 0x660, 0xCB2);
        }
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
        // inferred: as in [`fn_80a5e3e0`], the dropped f64 operand is 0.0.
        if call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
            (actor + 0x584) as u32,
        ) == 0
        {
            if call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D1EC)) as f64,
                (actor + 0x584) as u32,
            ) != 0
            {
                fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x648,
                );
            }
        } else {
            fn_80a5e2c0(
                platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                actor,
                actor + 0x654,
            );
        }
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0
        || call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D1F8)) as f64,
            (actor + 0x584) as u32,
        ) != 0
    {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    }
}

/// Enters the `throw` animation and spawns the item.
///
/// [`FN_80A5E1A0`] binds `throw` at blend time 4.0 with flag 1,
/// [`fn_80a5e230`] re-binds the same clip, and [`fn_80a5dca0`] spawns the item
/// at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a5ea90` at `0x80A5EA90` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ea90_FUN_80a5ea90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and spawns one item object.
///
/// # Safety
/// The holders must be valid and the item spawner callable.
///
/// # Confidence
/// high - the clip name, blend time and spawn call are explicit.
pub unsafe fn fn_80a5ea90(actor: usize) {
    call4_f64(
        crate::platform::rel(FN_80A5E1A0),
        platform::read_f32(crate::platform::rel(DAT_80B2D200)) as f64,
        actor as u32,
        crate::platform::rel(STR_THROW_80B478C0) as u32,
        1,
    );
    fn_80a5e230(actor, crate::platform::rel(STR_THROW_80B478C0), 1);
    fn_80a5dca0(actor);
}

/// Enters the `dead` animation and retires the object.
///
/// [`FN_80A5E1A0`] binds `dead` at blend time 2.0 with flag 0, then
/// `0x800A1470` runs the retire/destroy step.
///
/// # Original
/// - Ghidra: `FUN_80a5ecc0` at `0x80A5ECC0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ecc0_FUN_80a5ecc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Rebinds the animation holders and retires the object.
///
/// # Safety
/// The holders must be valid; after `0x800A1470` the actor must not be used.
///
/// # Confidence
/// high - the clip name, blend time and retire call are explicit.
pub unsafe fn fn_80a5ecc0(actor: usize) {
    call4_f64(
        crate::platform::rel(FN_80A5E1A0),
        platform::read_f32(crate::platform::rel(DAT_80B2D1E0)) as f64,
        actor as u32,
        crate::platform::rel(STR_DEAD_80B478C8) as u32,
        0,
    );
    call1(FN_800A1470, actor as u32);
}

// --- 131b.3 `0x80A5EB00` clip-gated step with land smoke and sound cues -----

/// Per-frame step of a small ground actor driven by five clip-frame gates.
///
/// Two sub-object finalisers and three shared helpers run first. On ground
/// contact the vertical speed is zeroed and the clip holder `+0x584` decides
/// between the two land-smoke emits: frame `55.0` emits at the
/// `{+0x63C, +0xB0, +0x644}` point with scale `1.0`, frame `104.0` emits at
/// `+0x648` with scale `0.7`. The five-way exit chain that follows tests
/// "clip finished" first (state `0x80B71B60`), then frames `102.0`
/// ([`fn_80a5dd20`]), `99.0` (sound `534`) and `18.0` (sound `533`).
///
/// # Original
/// - Ghidra: `FUN_80a5eb00` at `0x80A5EB00` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5eb00_FUN_80a5eb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xEC` vertical speed, `+0x1EC` physics block,
///   `+0x584` clip holder, `+0x5C0`/`+0x544` holders, `+0x63C`/`+0x644`/`+0x648`
///   the two smoke points.
///
/// # Side effects
/// Two finalisers, three shared steps, up to two smoke emits and up to two
/// sound requests; may dispatch a new state.
///
/// # Safety
/// The holders, the clip holder and the sound manager `0x80429D5C` must be
/// live.
///
/// # Confidence
/// high - every frame constant, both scales, both sound ids and all five gates
/// are literal; `fn_80a5e2c0` reads only the first two words of its point, as
/// the original does.
pub unsafe fn fn_80a5eb00(this: usize) {
    let vtable = crate::game::layouts::DaEnGabon::at(this as usize).unk_5c0() as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x5C0) as u32);
    let vtable = crate::game::layouts::DaEnGabon::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);

    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    fn_80a5d9d0(this);

    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_D19C))));
        if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D204)) as f64, (this + 0x584) as u32) != 0 {
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            let base = point.as_mut_ptr() as usize;
            platform::write_u32(base, crate::game::layouts::DaEnGabon::at(this as usize).unk_63c());
            platform::write_u32(base + 4, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
            platform::write_u32(base + 8, crate::game::layouts::DaEnGabon::at(this as usize).unk_644());
            fn_80a5e2c0(read_f32(crate::platform::rel(0x80B2_D198)) as f64, this, base);
        } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D208)) as f64, (this + 0x584) as u32) != 0
        {
            fn_80a5e2c0(read_f32(crate::platform::rel(0x80B2_D1E8)) as f64, this, this + 0x648);
        }
    }

    if call1(0x8016_9020, (this + 0x584) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + 0xD4) as usize, this as u32, crate::platform::rel(0x80B7_1B60));
    } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D20C)) as f64, (this + 0x584) as u32) != 0 {
        fn_80a5dd20(this);
    } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D210)) as f64, (this + 0x584) as u32) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            0x8019_7F00,
            platform::read_u32(0x8042_9D5C),
            534,
            position.as_ptr() as u32,
            0,
        );
    } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D214)) as f64, (this + 0x584) as u32) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            0x8019_7F00,
            platform::read_u32(0x8042_9D5C),
            533,
            position.as_ptr() as u32,
            0,
        );
    }
}

// --- 135b.9 `0x80A5E590` `daEnGabon_c` state entry ---------------------------

/// Initialises the `daEnGabon_c` "wait" state.
///
/// The walk speed starts at `3.0` and becomes `6.0` when the two-level
/// component query hits: slot `+0x2C` of the `+0x394` controller returns a
/// component whose own slot `+0x14` matches `0x80358004`. The body then binds
/// `wait` through both clip helpers, clears the tex-pat holder `+0x5C0`,
/// zeroes the `+0xE8..+0xF0` velocity triple and seeds the two independent
/// timers from `0x800B2EE0(60)` (`+12` and `+90`). `+0x360` is a plain word
/// store of `1`.
///
/// # Original
/// - Ghidra: `FUN_80a5e590` at `0x80A5E590` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e590_FUN_80a5e590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the controller, `+0x5C0` the tex-pat holder,
///   `+0x638`/`+0x5FC` the timers.
///
/// # Side effects
/// Rebinds both clip holders, writes the velocity triple, both timers and
/// `+0x360`.
///
/// # Safety
/// The controller and its component must be live, and the clip holders must be
/// constructed.
///
/// # Confidence
/// medium - the four call shapes, the three timers and the two speed constants
/// are literal; the component returned by slot `+0x2C` and the BSS id
/// `0x80358004` are not named by this module.
pub unsafe fn fn_80a5e590(this: usize) {
    let mut speed = read_f32(crate::platform::rel(W153_F32_80B2D1C8));
    let component = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(component, 0x14, W153_U32_80358004) != 0 {
        speed = read_f32(crate::platform::rel(W153_F32_80B2D1F4));
    }

    fn_80a5e1a0(this, crate::platform::rel(STR_WAIT_80B47890), 0, speed);
    fn_80a5e230(this, crate::platform::rel(STR_WAIT_80B47890), 1);
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        (this + 0x5C0) as u32,
        0,
    );

    let zero = read_f32(crate::platform::rel(DAT_80B2D19C));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);

    let first = (call1(FN_800B2EE0, 60) as i32).wrapping_add(12);
    crate::game::layouts::DaEnGabon::at(this as usize).set_unk_638(first as u32);
    let second = (call1(FN_800B2EE0, 60) as i32).wrapping_add(90);
    crate::game::layouts::DaEnGabon::at(this as usize).set_unk_5fc(second as u32);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}
