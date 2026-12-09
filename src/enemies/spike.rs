//! `daEnGabon_c`: 31 functions.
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
    platform::in_frame(crate::platform::rel(0x80A5_E230u32), || fn_80a5e230(actor, crate::platform::rel(STR_WAIT_80B47890), 0));
    let zero = platform::read_f32(crate::platform::rel(DAT_80B2D19C));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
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
    let animation_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_5c0() as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_544() as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if (platform::read_u32(actor + 4) >> 8) & 1 == 0 {
        let direction = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        crate::game::layouts::DActor::at(actor as usize).set_facing(direction);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
    }

    fn_80a5d950(actor);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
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
                platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x648,
                ));
            }
        } else {
            platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(
                platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                actor,
                actor + 0x654,
            ));
        }
    }

    let reference = platform::read_u32(DAT_80429E00) as usize;
    let origin = read_f32(reference + 0x38);
    let field = platform::read_u32(DAT_80429DD0) as usize;
    if origin - read_f32(field + 0x8FEA8) < platform::read_f32(crate::platform::rel(DAT_80B2D19C)) {
        if origin <= platform::read_f32(crate::platform::rel(DAT_80B2D1F0)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
            let vtable = platform::read_u32(actor + crate::game::layouts::DaEnGabon::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
            );
        }
    } else if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - platform::read_f32(crate::platform::rel(DAT_80B2D1F0))
        <= origin + read_f32(reference + 0x40)
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnGabon::OFFSET_VPTR) as usize;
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
    let animation_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_5c0() as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_544() as usize;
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
        crate::game::layouts::DActor::at(actor as usize).set_facing(direction);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
    }

    if platform::in_frame(crate::platform::rel(0x80A5_D950u32), || fn_80a5d950(actor)) != 0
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
        crate::game::layouts::DaEnGabon::at(actor as usize).set_unk_660(0xCB2);
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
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
                platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || {
                    fn_80a5e2c0(
                        platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                        actor,
                        actor + 0x648,
                    )
                });
            }
        } else {
            platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || {
                fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x654,
                )
            });
        }
    }

    if (crate::game::layouts::DaEnGabon::at(actor as usize).unk_5fc() as i32) < 1 {
        if (platform::read_u32(actor + 4) >> 4) & 1 == 0 {
            let reference = platform::read_u32(DAT_80429E00) as usize;
            if read_f32(reference + 0x3C)
                < platform::read_f32(crate::platform::rel(DAT_80B2D1FC)) + crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
            {
                return;
            }
        }
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnGabon::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(DESC_GABON_ATTACK_80B71BE0) as u32,
        );
    } else {
        let timer = (crate::game::layouts::DaEnGabon::at(actor as usize).unk_5fc() as i32) - 1;
        crate::game::layouts::DaEnGabon::at(actor as usize).set_unk_5fc((timer) as u32);
        if timer > 0x17 && (crate::game::layouts::DaEnGabon::at(actor as usize).unk_638() as i32) > 0 {
            let count = (crate::game::layouts::DaEnGabon::at(actor as usize).unk_638() as i32) - 1;
            crate::game::layouts::DaEnGabon::at(actor as usize).set_unk_638((count) as u32);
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
    let animation_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_5c0() as usize;
    call1(
        platform::read_u32(animation_vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    let holder_vtable = crate::game::layouts::DaEnGabon::at(actor as usize).unk_544() as usize;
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
        crate::game::layouts::DActor::at(actor as usize).set_facing(direction);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
    }

    if fn_80a5d950(actor) != 0 {
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            if call2_f64(
                FN_801690E0,
                platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
                (actor + 0x584) as u32,
            ) != 0
            {
                crate::game::layouts::DaEnGabon::at(actor as usize).set_unk_660(0xCB2);
            }
        } else if call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D1F8)) as f64,
            (actor + 0x584) as u32,
        ) != 0
        {
            crate::game::layouts::DaEnGabon::at(actor as usize).set_unk_660(0xCB2);
        }
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(DAT_80B2D19C)));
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
                platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(
                    platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                    actor,
                    actor + 0x648,
                ));
            }
        } else {
            platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(
                platform::read_f32(crate::platform::rel(DAT_80B2D1E8)) as f64,
                actor,
                actor + 0x654,
            ));
        }
    }

    if call1(FN_80169020, (actor + 0x584) as u32) != 0
        || call2_f64(
            FN_801690E0,
            platform::read_f32(crate::platform::rel(DAT_80B2D1F8)) as f64,
            (actor + 0x584) as u32,
        ) != 0
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DaEnGabon::OFFSET_VPTR) as usize;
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
    platform::in_frame(crate::platform::rel(0x80A5_E230u32), || fn_80a5e230(actor, crate::platform::rel(STR_THROW_80B478C0), 1));
    platform::in_frame(crate::platform::rel(0x80A5_DCA0u32), || fn_80a5dca0(actor));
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
            platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(read_f32(crate::platform::rel(0x80B2_D198)) as f64, this, base));
        } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D208)) as f64, (this + 0x584) as u32) != 0
        {
            platform::in_frame(crate::platform::rel(0x80A5_E2C0u32), || fn_80a5e2c0(read_f32(crate::platform::rel(0x80B2_D1E8)) as f64, this, this + 0x648));
        }
    }

    if call1(0x8016_9020, (this + 0x584) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(platform::read_u32(vtable + 0xD4) as usize, this as u32, crate::platform::rel(0x80B7_1B60));
    } else if call2_f64(0x8016_90E0, read_f32(crate::platform::rel(0x80B2_D20C)) as f64, (this + 0x584) as u32) != 0 {
        platform::in_frame(crate::platform::rel(0x80A5_DD20u32), || fn_80a5dd20(this));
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

    platform::in_frame(crate::platform::rel(0x80A5_E1A0u32), || fn_80a5e1a0(this, crate::platform::rel(STR_WAIT_80B47890), 0, speed));
    platform::in_frame(crate::platform::rel(0x80A5_E230u32), || fn_80a5e230(this, crate::platform::rel(STR_WAIT_80B47890), 1));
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


/// Registers the six `daEnGabon_c` states.
///
/// States, in link order: `Appear`, `Move`, `MoveEd`, `Attack`, `DieFumi`,
/// `DieFall`. The first four share vtable `0x80B47D24` and callback
/// `0x80A5F450`. The two death states use vtable `0x80B47CF0`, callback
/// `0x80A5F4B0` and carry a tenth word produced by `0x80A5F520` /
/// `0x80A5F510`.
///
/// # Original
/// - Ghidra: `FUN_80a5ef70` at `0x80A5EF70` (1,244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ef70_FUN_80a5ef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and six link nodes; pushes each onto the global
/// state list.
///
/// # Safety
/// Writable BSS and data; the state parameter blocks must be readable.
///
/// # Confidence
/// high - all six `daEnGabon_c::StateID_*` strings appear verbatim.
pub unsafe fn register_gabon_states() {
    register_state(
        crate::platform::rel(0x80B7_1B10),
        crate::platform::rel(0x80B7_1B20),
        crate::platform::rel(0x80B4_7C40),
        crate::platform::rel(0x80B4_7D24),
        crate::platform::rel(0x80B4_7B68),
        crate::platform::rel(0x80A5_F450),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1B50),
        crate::platform::rel(0x80B7_1B60),
        crate::platform::rel(0x80B4_7C5C),
        crate::platform::rel(0x80B4_7D24),
        crate::platform::rel(0x80B4_7B8C),
        crate::platform::rel(0x80A5_F450),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1B90),
        crate::platform::rel(0x80B7_1BA0),
        crate::platform::rel(0x80B4_7C78),
        crate::platform::rel(0x80B4_7D24),
        crate::platform::rel(0x80B4_7BB0),
        crate::platform::rel(0x80A5_F450),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1BD0),
        crate::platform::rel(0x80B7_1BE0),
        crate::platform::rel(0x80B4_7C94),
        crate::platform::rel(0x80B4_7D24),
        crate::platform::rel(0x80B4_7BD4),
        crate::platform::rel(0x80A5_F450),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1C10),
        crate::platform::rel(0x80B7_1C1C),
        crate::platform::rel(0x80B4_7CB0),
        crate::platform::rel(0x80B4_7CF0),
        crate::platform::rel(0x80B4_7BF8),
        crate::platform::rel(0x80A5_F4B0),
        Some(call0_ret_u32(crate::platform::rel(0x80A5_F520))),
    );
    register_state(
        crate::platform::rel(0x80B7_1C50),
        crate::platform::rel(0x80B7_1C5C),
        crate::platform::rel(0x80B4_7CD0),
        crate::platform::rel(0x80B4_7CF0),
        crate::platform::rel(0x80B4_7C1C),
        crate::platform::rel(0x80A5_F4B0),
        Some(call0_ret_u32(crate::platform::rel(0x80A5_F510))),
    );
}

/// Allocates and constructs the `0x668`-byte `gabon_rock` object.
///
/// Installs class vtable `0x80B478D0`, the model holder at `+0x524`, the
/// animation holder at `+0x544`, the `0x80B330E0` holder at `+0x584`, and the
/// `+0x5C0` sub-object whose first word is `0x803295D8` and whose final
/// vtable word is `0x80329548`. The `+0x5E8` word is cleared last.
///
/// # Original
/// - Ghidra: `FUN_80a5d330` at `0x80A5D330` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d330_FUN_80a5d330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object address, or `0` on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base/holder constructors.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - the size, every vtable word and every initialiser are explicit; the
/// class label is inferred from the adjacent `gabon_rock` binder.
pub unsafe fn alloc_gabon_rock_actor() -> usize {
    let actor = call1(FN_801628C0, 0x668) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(DAT_80B478D0) as u32);
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(DAT_80B330E0) as u32);
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, DAT_803295D8 as u32);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, DAT_80329548 as u32);
        platform::write_u32(actor + 0x5E8, 0);
    }
    actor
}

/// Loads the `gabon_rock` model and binds its body animation and its
/// `+0x5C0` animation holder.
///
/// The variant at `+0x634` selects the model name, the `g3d/gabon_rock.brres`
/// path and the body clip. The body clip is bound into `+0x544` with kind
/// `0x23`, the `wait` clip is looked up twice, and the pair is bound into
/// `+0x584` and `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80a5d590` at `0x80A5D590` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d590_FUN_80a5d590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the variant at `+0x634`.
///
/// # Side effects
/// Loads one model and rebinds three animation holders.
///
/// # Safety
/// The holders must be unbound or valid and the variant must index the three
/// pointer tables.
///
/// # Confidence
/// high - the model name, path, variant indexing and bind calls are explicit.
pub unsafe fn fn_80a5d590(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let variant = platform::read_u32(actor + 0x634) as usize;
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        platform::read_u32(crate::platform::rel(PTR_GABON_ROCK_80B47850) + variant * 4),
        platform::read_u32(crate::platform::rel(PTR_GABON_ROCK_PATH_80B47880) + variant * 4),
    );
    platform::write_u32(actor + 0x540, model);

    let body_clip = call2(
        FN_80239E30,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(PTR_GABON_ROCK_MODEL_80B47888) + variant * 4),
    ) as usize;
    let mut body_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    let wait_clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_WAIT_80B47890) as u32);
    let mut first_slot = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_slot = crate::platform::GuestLocal::new( [wait_clip]);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        first_slot.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    let wait_animation = call2(FN_8023A200, (actor + 0x540) as u32, crate::platform::rel(STR_WAIT_80B47890) as u32);
    platform::write_u32(actor + 0x5BC, wait_animation);
    let mut first_damage = crate::platform::GuestLocal::new( [body_clip as u32]);
    let mut second_damage = crate::platform::GuestLocal::new( [wait_animation]);
    call6(
        FN_80166830,
        (actor + 0x5C0) as u32,
        first_damage.as_mut_ptr() as u32,
        second_damage.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Rebuilds the `0x668` object's matrix from its position and angle triple,
/// then applies the two 12-unit pitch offsets.
///
/// The position at `+0xAC..+0xB4` and the angle triple at `+0x100..+0x104`
/// are rotated through `0x80064AF0`. When [`fn_80a5daf0`] reports that the
/// turn limit was reached, the middle angle is adjusted by the `i16` result of
/// `0x80A5DBC0`. The matrix at `+0x7C` is built with `0x801C0BD0`, the middle,
/// first and third angles are applied, and the holder at `+0x544` receives the
/// matrix plus the vector at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_80a5d770` at `0x80A5D770` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d770_FUN_80a5d770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with matrix storage at `+0x7C`.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the middle angle at `+0x102`, and commits the
/// transform to the holder at `+0x544`.
///
/// # Safety
/// The actor, its holders and the angle table index must be valid.
///
/// # Confidence
/// high - the rotation, both matrix offsets and the holder commits are
/// explicit; [`FN_80A5DBC0`] is only called by address.
pub unsafe fn fn_80a5d770(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);

    // inferred: Ghidra prints no operand, but the actor is still live in r3.
    if platform::in_frame(crate::platform::rel(0x80A5_DAF0u32), || fn_80a5daf0(actor)) != 0 {
        let delta = call1(crate::platform::rel(FN_80A5DBC0), actor as u32) as u16 as i16;
        angles[1] = (angles[1] as i16).wrapping_add(delta) as u16;
    }

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + 0x7C) as u32,
    );

    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );

    let mut pitch_up = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B2D1A0)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        pitch_up.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (actor + 0x7C) as u32,
        pitch_up.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );

    let mut pitch_down = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B2D1A8)) as f64,
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        pitch_down.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (actor + 0x7C) as u32,
        pitch_down.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);
}

/// Copies three clip-node translations into the `+0x63C`, `+0x648` and
/// `+0x654` slots.
///
/// Matrix indices 0, 6 and 3 are read from the holder at `+0x544` through
/// `0x80168180`; `0x8016F130` extracts the translation from each 48-byte
/// matrix into the matching slot.
///
/// # Original
/// - Ghidra: `FUN_80a5d8d0` at `0x80A5D8D0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d8d0_FUN_80a5d8d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the holder at `+0x544`.
///
/// # Side effects
/// Writes three 12-byte translation triples.
///
/// # Safety
/// The holder must contain matrix nodes 0, 3 and 6.
///
/// # Confidence
/// high - the three indices, scratch buffer and destinations are explicit.
pub unsafe fn fn_80a5d8d0(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        (actor + 0x63C) as u32,
    );

    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        6,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        (actor + 0x648) as u32,
    );

    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        3,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        (actor + 0x654) as u32,
    );
}

/// Applies the per-side turn step to the middle angle and clamps it.
///
/// The index is `side * 2 + variant * 4` into the two `i16` tables at
/// `0x80B2D190`/`0x80B2D1B0`. The step is added to the middle angle and, when
/// the limit is crossed, the angle is replaced by the limit and `1` is
/// returned.
///
/// # Original
/// - Ghidra: `FUN_80a5d950` at `0x80A5D950` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d950_FUN_80a5d950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object; side byte at `+0x348`, variant at
///   `+0x634`, middle angle at `+0x102`.
///
/// # Returns
/// `1` when the limit was reached, `0` otherwise.
///
/// # Side effects
/// Writes the middle angle at `+0x102`.
///
/// # Safety
/// The index must stay inside the two four-entry tables.
///
/// # Confidence
/// high - the index arithmetic, both comparisons and the store are explicit.
pub unsafe fn fn_80a5d950(actor: usize) -> u32 {
    let side = platform::read_u8(actor + 0x348) as usize;
    let index = side * 2 + platform::read_u32(actor + 0x634) as usize * 4;
    let current = read_i16(actor + 0x102);
    let mut angle = current.wrapping_add(read_i16(crate::platform::rel(DAT_80B2D1B0) + index));
    let limit = read_i16(crate::platform::rel(DAT_80B2D190) + index);
    let mut clamped = 0;

    if side == 0 {
        if limit <= angle {
            clamped = 1;
            angle = limit;
        }
    } else if current <= limit {
        clamped = 1;
        angle = limit;
    }

    platform::write_u16(actor + 0x102, angle as u16);
    clamped
}

/// Reports whether the turn limit has been reached for the current variant.
///
/// The body asks the `+0x394` sub-object for a state node, then queries that
/// node against the `daEnGabon_c::StateID_Move` descriptor. When the query is
/// non-zero and the variant is not zero, the two angles are compared through
/// `0x802DE514` (absolute value).
///
/// # Original
/// - Ghidra: `FUN_80a5daf0` at `0x80A5DAF0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5daf0_FUN_80a5daf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the state node at `+0x394`.
///
/// # Returns
/// `1` when the absolute limit is at or below the absolute current angle,
/// `0` otherwise.
///
/// # Side effects
/// Two virtual calls via the `+0x394` vtable.
///
/// # Safety
/// The `+0x394` object and both vtables must be valid.
///
/// # Confidence
/// medium - the flow and comparison are explicit; the queried state is known
/// from the descriptor, but the node type is outside this lane.
pub unsafe fn fn_80a5daf0(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + 0x394) as usize;
    let node = call1(
        platform::read_u32(vtable + 0x28) as usize,
        (actor + 0x394) as u32,
    ) as usize;
    let node_vtable = platform::read_u32(node) as usize;
    if call2(
        platform::read_u32(node_vtable + 0x14) as usize,
        node as u32,
        crate::platform::rel(DESC_GABON_MOVE_80B71B60) as u32,
    ) == 0
    {
        return 0;
    }

    if platform::read_u32(actor + 0x634) == 0 {
        return 0;
    }

    let side = platform::read_u8(actor + 0x348) as usize;
    let index = side * 2 + platform::read_u32(actor + 0x634) as usize * 4;
    let limit = call1(FN_802DE514, read_i16(crate::platform::rel(DAT_80B2D190) + index) as u32);
    let current = call1(FN_802DE514, read_i16(actor + 0x102) as u32);
    // The original keeps the sign-adjust idiom; both inputs are absolute
    // values, so this collapses to `limit <= current`.
    (((current as i32) >> 31)
        + ((limit <= current) as i32 - ((limit as i32) >> 31))) as u32
}

/// Spawns item/effect `0x176` at the actor position and links it back.
///
/// The spawner receives the actor's `+0x04` flag bit 28, the variant at
/// `+0x634` and the position at `+0xAC`. On success the returned object's
/// first word is stored at `+0x630`, the actor pointer is written to the
/// object's `+0x468`, and `0x8068B860` activates it.
///
/// # Original
/// - Ghidra: `FUN_80a5dca0` at `0x80A5DCA0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dca0_FUN_80a5dca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object; position at `+0xAC`, variant at `+0x634`.
///
/// # Side effects
/// Allocates/spawns one object, writes two words and calls `0x8068B860`.
///
/// # Safety
/// The spawner must accept id `0x176` and the position must be valid.
///
/// # Confidence
/// medium - every operand is explicit; the meaning of effect id `0x176` is
/// not established in this lane.
pub unsafe fn fn_80a5dca0(actor: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let object = call5(
        FN_80064610,
        0x176,
        (platform::read_u32(actor + 4) & 0x1000_0000) | platform::read_u32(actor + 0x634),
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if object != 0 {
        platform::write_u32(actor + 0x630, platform::read_u32(object));
        platform::write_u32(object + 0x468, platform::read_u32(actor));
        call1(crate::platform::rel(FN_8068B860), object as u32);
    }
}

/// Sets the state of the object stored at `+0x630`.
///
/// The actor is looked up with `0x80162D00`; when it is alive, the variant at
/// `+0x634` selects which `0x8082ACB0`/`0x8082AC70` state is written through
/// vtable slot `+0x18` on the target's `+0x394` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80a5dd20` at `0x80A5DD20` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dd20_FUN_80a5dd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object with the target handle at `+0x630`.
///
/// # Side effects
/// One lookup and one virtual state write on the target.
///
/// # Safety
/// The handle must be null or a live actor and its `+0x394` vtable valid.
///
/// # Confidence
/// medium - the lookup, variant branch and virtual slot are explicit; the two
/// target state constants are outside this lane.
pub unsafe fn fn_80a5dd20(actor: usize) {
    let target = call1(FN_80162D00, crate::game::layouts::DaEnGabon::at(actor as usize).unk_630()) as usize;
    if target != 0 {
        let vtable = platform::read_u32(target + 0x394) as usize;
        let state = if crate::game::layouts::DaEnGabon::at(actor as usize).unk_634() == 0 {
            crate::platform::rel(0x8082_ACB0)
        } else {
            crate::platform::rel(0x8082_AC70)
        };
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (target + 0x394) as u32,
            state,
        );
    }
}

/// Re-binds one named animation into the `+0x5C0` holder.
///
/// The animation is looked up with `0x8023A200(holder, name)`, stored at
/// `+0x5BC`, attached with `0x80166BD0` together with the model at `+0x544`,
/// blended at 0.0 with `0x80169F80`, and finally set to rate 1.0 with
/// `0x80166F10`.
///
/// # Original
/// - Ghidra: `FUN_80a5e230` at `0x80A5E230` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e230_FUN_80a5e230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
/// * `name` - animation name passed to the lookup. `// inferred:` the export
///   drops the second argument of `0x8023A200`, but the incoming `r4` still
///   holds this parameter at the call site.
/// * `flag` - forwarded as the last argument of `0x80166BD0`.
///
/// # Side effects
/// Rebinds the `+0x5C0` holder and writes `+0x5BC`.
///
/// # Safety
/// The model and animation holders must be valid.
///
/// # Confidence
/// medium - the body is explicit; only the dropped `r4` needs the call-site
/// inference.
pub unsafe fn fn_80a5e230(actor: usize, name: usize, flag: u32) {
    let animation = call2(FN_8023A200, (actor + 0x540) as u32, name as u32);
    platform::write_u32(actor + 0x5BC, animation);
    let mut clip_slot = crate::platform::GuestLocal::new( [animation]);
    call5(
        FN_80166BD0,
        (actor + 0x5C0) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
        flag,
    );
    call3_f64(
        FN_80169F80,
        platform::read_f32(crate::platform::rel(DAT_80B2D19C)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x5C0) as u32,
    );
    call3_f64(
        FN_80166F10,
        platform::read_f32(crate::platform::rel(DAT_80B2D198)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );
}

/// Spawns the landing-smoke effect at a two-word point.
///
/// The point is `(param_3[0], param_3[1], 5500.0)` and the scale triple is
/// `(scale, scale, scale)`. The effect name depends on the result of
/// `0x80070720(actor+0x1EC)`: `0xC` selects `Wm_en_sndlandsmk_s`, anything
/// else `Wm_en_landsmoke_s`.
///
/// # Original
/// - Ghidra: `FUN_80a5e2c0` at `0x80A5E2C0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e2c0_FUN_80a5e2c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `scale` - uniform effect scale (the export shows it as a promoted `f32`).
/// * `actor` - owner actor; `+0x1EC` is the collision/terrain record.
/// * `point` - two-word x/z source; the y word is the constant `5500.0`.
///
/// # Side effects
/// Spawns one named effect.
///
/// # Safety
/// `point` must be readable and the actor record valid.
///
/// # Confidence
/// high - both names, the fixed z and the scale triple are explicit.
pub unsafe fn fn_80a5e2c0(scale: f64, actor: usize, point: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(point),
        platform::read_u32(point + 4),
        platform::read_u32(crate::platform::rel(DAT_80B2D1E4)),
    ]);
    let mut size = crate::platform::GuestLocal::new( [scale as f32; 3]);
    let name = if call1(FN_80070720, (actor + 0x1EC) as u32) as u16 == 0xC {
        crate::platform::rel(STR_SNDLANDSMK_80B47898)
    } else {
        crate::platform::rel(STR_LANDSMOKE_80B478AC)
    };
    call5(
        FN_8016C890,
        name as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        size.as_mut_ptr() as u32,
    );
}

/// Matrix/clip frame helper.
///
/// Calls [`fn_80a5d770`] to rebuild the transform, then [`fn_80a5d8d0`] to
/// refresh the three clip-node translations.
///
/// # Original
/// - Ghidra: `FUN_80a5ee80` at `0x80A5EE80` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ee80_FUN_80a5ee80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x668`-byte object.
///
/// # Side effects
/// Writes the matrix and three translation triples.
///
/// # Safety
/// The actor and its holder must be valid.
///
/// # Confidence
/// high - both calls are explicit; the export drops the receiver operand of
/// [`fn_80a5d770`], which is still in `r3`.
pub unsafe fn fn_80a5ee80(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A5_D770u32), || fn_80a5d770(actor));
    platform::in_frame(crate::platform::rel(0x80A5_D8D0u32), || fn_80a5d8d0(actor));
}

/// Returns the constant word `0x80357BF4`.
///
/// The `daEnGabon_c` state table at `0x80A5EF70` calls this to produce the
/// tenth word of the `DieFumi`/`DieFall` descriptors. The body is a single
/// `li`/`blr` sequence.
///
/// # Original
/// - Ghidra: `FUN_80a5f510` at `0x80A5F510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f510_FUN_80a5f510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn fn_80a5f510() -> u32 {
    0x8035_7BF4
}

/// Returns the constant word `0x80357BB4`.
///
/// Used by the same `daEnGabon_c` death descriptors as [`fn_80a5f510`].
///
/// # Original
/// - Ghidra: `FUN_80a5f520` at `0x80A5F520` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f520_FUN_80a5f520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The data-section word `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// This function touches no memory.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn fn_80a5f520() -> u32 {
    0x8035_7BB4
}

/// Registration callback of the `daEnGabon_c` table.
///
/// Identical to [`fn_80a5ae30`]. The table at `0x80A5EF70` installs this
/// callback on `Appear`, `Move`, `MoveEd` and `Attack`.
///
/// # Original
/// - Ghidra: `FUN_80a5f450` at `0x80A5F450` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f450_FUN_80a5f450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the dispose call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the table names this callback and the body is explicit.
pub unsafe fn fn_80a5f450(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Registration callback for the two `daEnGabon_c` death states.
///
/// Identical to [`fn_80a5f450`]; the table installs it on `DieFumi` and
/// `DieFall`.
///
/// # Original
/// - Ghidra: `FUN_80a5f4b0` at `0x80A5F4B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f4b0_FUN_80a5f4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the dispose call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Up to two engine callbacks.
///
/// # Safety
/// `state` must be null or a live state record.
///
/// # Confidence
/// high - the table names this callback and the body is explicit.
pub unsafe fn fn_80a5f4b0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Walks up to five `+0x30` child links while a vtable predicate returns zero.
///
/// Same unrolled walk as [`fn_80a5afe0`]: each step reads the child at
/// `+0x30`, calls vtable slot `+0x0C`, and recurses on the sixth child when all
/// five predicates fail.
///
/// # Original
/// - Ghidra: `FUN_80a5f610` at `0x80A5F610` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f610_FUN_80a5f610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first node of the chain.
///
/// # Returns
/// The last node whose child failed the predicate, or the recursive result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every reachable child and its vtable must be valid.
///
/// # Confidence
/// medium - the five-step unrolling is explicit; the predicate's owner is
/// outside this lane.
pub unsafe fn fn_80a5f610(node: usize) -> usize {
    let mut current = node;
    for _ in 0..4 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
            return current;
        }
        current = child;
    }

    let child = platform::read_u32(current + 0x30) as usize;
    let vtable = platform::read_u32(child) as usize;
    if call1(platform::read_u32(vtable + 0xC) as usize, child as u32) != 0 {
        return current;
    }
    platform::in_frame(crate::platform::rel(0x80A5_F610u32), || fn_80a5f610(platform::read_u32(current + 0x30) as usize))
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body calls `strrchr` (`0x802E1C40`) on the input name and on the
/// object's own name obtained through vtable `+0x20`, then compares the two
/// suffixes with `strcmp` (`0x802E1AB4`). It is the same predicate as
/// [`fn_80a5b0c0`] and [`fn_80a7d210`].
///
/// # Original
/// - Ghidra: `FUN_80a5f6f0` at `0x80A5F6F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f6f0_FUN_80a5f6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose first word is a vtable.
/// * `state_name` - NUL-terminated state name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the suffixes match.
///
/// # Side effects
/// None; both helpers only read strings.
///
/// # Safety
/// Both names must be valid NUL-terminated strings and the vtable slot must
/// return a valid string pointer.
///
/// # Confidence
/// medium - the flow and both string helpers are explicit; the state-name role
/// is inferred from the `daEnGabon_c` callback cluster.
pub unsafe fn fn_80a5f6f0(object: usize, state_name: usize) -> bool {
    let mut suffix = state_name as u32;
    let colon = call2(FN_802E1C40, state_name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = (colon + 1) as u32;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix) == 0
}

// --- 122c. `0x80A50000` planner-bucket rows --------------------------------

/// Steps the `+0x102` facing toward a row of the `0x80B2D190` angle table.
///
/// The `+0x634` word selects a four-byte table row; a zero word is the "no
/// target" case and steps the facing to `0`. Inside a row the per-side `s16`
/// sits at `+2 * side`, so the read is
/// `*(s16*)(0x80B2D190 + 4 * index + 2 * side)`.
///
/// # Original
/// - Ghidra: `FUN_80a5d9d0` at `0x80A5D9D0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5d9d0_FUN_80a5d9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x634` is the table-row index and `+0x348` the side
///   byte; `+0x102` is the `i16` facing.
///
/// # Returns
/// The callee's arrival flag: `1` when `+0x102` reached the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x102, target, 0x400)` on both paths.
///
/// # Safety
/// The actor must be live. The index is not bounds-checked; rows `>= 2` land
/// in the following float block, exactly as the original reads them.
///
/// # Confidence
/// medium - all seventeen words and both literals are decoded from the ELF and
/// the tail target is the import addend `0x8015F4F0`; the meaning of `+0x634`
/// (row index versus a count) is inferred from the `rlwinm r6,r4,2,0,29`
/// scaling and the two populated rows.
pub unsafe fn fn_80a5d9d0(this: usize) -> u32 {
    let index = crate::game::layouts::DaEnGabon::at(this as usize).unk_634();
    if index == 0 {
        // observed: `li r4,0` / `li r5,0x400` / `addi r3,r3,0x102`.
        return call3(W140_FN_8015F4F0, (this + 0x102) as u32, 0, 0x400);
    }
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target =
        read_i16(crate::platform::rel(W140_TABLE_80B2D190) + index as usize * 4 + side * 2) as i32;
    call3(
        W140_FN_8015F4F0,
        (this + 0x102) as u32,
        target as u32,
        0x400,
    )
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5f7b0` at `0x80A5F7B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f7b0_FUN_80a5f7b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a5f7b0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5f7e0` at `0x80A5F7E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5f7e0_FUN_80a5f7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a5f7e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 135b.8 `0x80A5E1A0` single-holder clip binder ---------------------------

/// Binds one clip name into the `+0x584` holder over the `+0x544` holder.
///
/// This is the untaken sibling that [`fn_80a5e590`] calls. `0x8023A0B0`
/// resolves `name` in the `+0x540` bank, `0x801651F0` binds it into `+0x584`
/// over the shared `+0x544` holder with the incoming loop flag, `0x80169F80`
/// applies `rate` and `0x801680E0` sets the frame to the `0.0f` constant at
/// `0x80B2D198`.
///
/// # Original
/// - Ghidra: `FUN_80a5e1a0` at `0x80A5E1A0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5e1a0_FUN_80a5e1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnGabon_c` actor; `+0x540` the animation bank, `+0x544`
///   the shared holder, `+0x584` the clip element.
/// - `name`: clip-name pointer.
/// - `loop_flag`: fourth argument of the binder.
/// - `rate`: blend rate applied to the pair.
///
/// # Side effects
/// Rebinds `+0x584`, sets its blend rate and its frame.
///
/// # Safety
/// The actors' three holders and the bank must be constructed.
///
/// # Confidence
/// high - the export drops the clip-name argument of `0x8023A0B0`, but the raw
/// stream keeps it in `r4` and uses `+0x540` (bank) / `+0x544` (shared holder);
/// `docs/SPEC_WAVE152_ENEMIES.md` prints `+0x548` for the shared holder.
pub unsafe fn fn_80a5e1a0(this: usize, name: usize, loop_flag: u32, rate: f32) {
    let mut animation = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (this + 0x540) as u32, name as u32)]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        animation.as_mut_ptr() as u32,
        loop_flag,
    );
    call3_f64(
        FN_80169F80,
        rate as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    w142_set_anim_rate((this + 0x584) as u32, read_f32(crate::platform::rel(DAT_80B2D198)));
}

// --- 136b.6 `0x80A5DBC0` `daEnGabon_c` angle step ----------------------------

/// Converts the actor speed into a sine-scaled angle delta.
///
/// `q = (i32)+0x5AC` is the speed, `0x10000 / q` is truncated to `s16`, and the
/// frame value returned by the `+0x20` slot on the element at `+0x584` scales
/// it. The product truncates to `i32`, its low halfword is widened as an
/// unsigned turn (`(f32)(u16)`, `GQR3`), scaled by `1/256` and passed to the
/// sine. `(f32)(s16)+0x660 * sin` truncates back to `i32` and is returned; the
/// caller consumes the low 16 bits as an angle delta.
///
/// # Original
/// - Ghidra: `FUN_80a5dbc0` at `0x80A5DBC0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5dbc0_FUN_80a5dbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnGabon_c` actor; `+0x5AC` the speed divisor, `+0x584` the
///   element whose `+4` object answers slot `+0x20`, `+0x660` the amplitude.
///
/// # Returns
/// The truncated angle delta.
///
/// # Side effects
/// None beyond the two `main.dol` calls.
///
/// # Safety
/// `+0x5AC` must be non-zero and positive, exactly as the original assumes (a
/// zero divisor traps). The `+0x584` element and its slot must be live.
///
/// # Confidence
/// medium - the division, the `qr3` widen, the sine and the amplitude multiply
/// are literal; the `+0x20` slot's meaning is not established. The raw stream
/// sign-extends with `extsh` at `0x80A5DBF8`, not `extsb` as the specification
/// states.
pub unsafe fn fn_80a5dbc0(this: usize) -> i32 {
    let speed = crate::game::layouts::DaEnGabon::at(this as usize).unk_5ac() as i32;
    // observed: `divw r0,r4,r0` with `r4 = 0x10000`, then `extsh r30,r0`.
    // `divw` by zero gives 0 for this positive dividend (no trap).
    let scaled = 0x1_0000i32.checked_div(speed).unwrap_or(0) as i16 as i32;
    let gain = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    let product = (scaled as f32 * gain) as i32;

    // observed: `sth r0,8(r1)` + `psq_l f1,0(r3),3,1` -> `(f32)(u16)product`.
    let turns = product as u16 as f32 * read_f32(crate::platform::rel(W154_F32_80B2D1BC));
    let sine = w141_sin16(turns);
    let amplitude = (crate::game::layouts::DaEnGabon::at(this as usize).unk_660() as i16) as i32;
    (amplitude as f32 * sine) as i32
}
