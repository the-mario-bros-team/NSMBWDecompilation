//! `daEnStarCoin_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the collectible to the first matching class object and enters the
/// collect state.
///
/// # Original
/// - Ghidra: `FUN_80b07ce0` at `0x80B07CE0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07ce0_FUN_80b07ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Stores the discovered object, re-places the actor and switches the class
/// `+0xD4` slot to `0x80B786C8`.
///
/// # Safety
/// `this` and the class object must be live.
///
/// # Confidence
/// high - the three calls and the state switch are literal.
pub unsafe fn fn_80b07ce0(this: usize) {
    let target = fn_80b071e0(this);
    if target != 0 {
        fn_80b07240(this, target);
        fn_80b07250(this);
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN82_NAME_80B786C8),
        );
    }
}

/// Three-way frame step of the collectible.
///
/// The state word `+0x6C0` selects the branch. State `0` runs the base steps
/// and retires once the vertical speed falls below both `0x80B31B7C` and
/// `0x80B31BAC`. State `1` counts `+0x6BA` down and retires at zero. Every
/// other value either runs the base step or ramps `+0xEC` towards `+0xF8`, then
/// probes the floor with [`fn_80b07c20`] and retires on contact.
///
/// The heading `+0x102` is advanced by `7000` on every path.
///
/// # Original
/// - Ghidra: `FUN_80b07ed0` at `0x80B07ED0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07ed0_FUN_80b07ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Advances `+0x102`, may write `+0xEC`, clears `+0x6BE` and retires the actor.
///
/// # Safety
/// The `+0x1EC` controller and the stage object must be valid.
///
/// # Confidence
/// high - the three branches, every constant and both retire sites are
/// literal.
pub unsafe fn fn_80b07ed0(this: usize) {
    let heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(7000);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((heading) as i16);

    let state = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c0();
    if state == 0 {
        call1(EN82_FN_8006CDE0, this as u32);
        call1(EN82_FN_800955F0, this as u32);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(EN82_DAT_80B31B7C))
            && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(EN82_DAT_80B31BAC))
        {
            call1(EN82_FN_80162510, this as u32);
        }
    } else if state == 1 {
        let timer = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6ba();
        if timer != 0 {
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6ba(timer.wrapping_sub(1));
        }
        if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6ba() == 0 {
            call1(EN82_FN_80162510, this as u32);
        }
    } else {
        if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c3() == 0 {
            call1(EN82_FN_8006CDE0, this as u32);
        } else {
            let limit = crate::game::layouts::DBaseActor::at(this as usize).speed_target().y();
            let mut speed =
                (read_f32(crate::platform::rel(EN82_DAT_80B31BB0)) as f64 + crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64) as f32;
            if limit < speed {
                speed = limit;
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(speed);
        }
        call1(EN82_FN_800955F0, this as u32);

        let mut block = crate::platform::GuestLocal::new( [0u32; 4]);
        block[0] = crate::game::layouts::DActor::at(this as usize).visible_offset().x().to_bits();
        block[1] = crate::game::layouts::DActor::at(this as usize).visible_offset().y().to_bits();
        block[2] = (read_f32(crate::platform::rel(EN82_DAT_80B31BB8)) * crate::game::layouts::DActor::at(this as usize).visible_size().x()).to_bits();
        block[3] = platform::read_u32(crate::platform::rel(EN82_DAT_80B31BBC));

        if fn_80b07c20(this as u32, this + 0xAC, block.as_ptr() as usize) {
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6be(0);
            call1(EN82_FN_80162510, this as u32);
        }
    }
}

/// Installs the `+0x1EC` controller and seeds the seven motion words.
///
/// # Original
/// - Ghidra: `FUN_80b08020` at `0x80B08020` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08020_FUN_80b08020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Installs `+0x1EC` from `0x80B31AD8` and writes `+0xE8`, `+0xEC`, `+0xF0`,
/// `+0xF4`, `+0xF8`, `+0xFC` and `+0x114`.
///
/// # Safety
/// The controller block and the actor must be writable.
///
/// # Confidence
/// high - the install call and all seven stores are literal.
pub unsafe fn fn_80b08020(this: usize) {
    call5(
        EN82_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        crate::platform::rel(EN82_DAT_80B31AD8) as u32,
        0,
        0,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC0))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BA4))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B98))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC4))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
}

/// Frame step of the ladder state: the base pair, a four-frame speed ladder
/// and the heading restore.
///
/// Whenever `0x80096F60` reports a carrier, `+0xEC` is reset to the idle word
/// and the index at `+0x694` is advanced through the four-word table
/// `0x80B31BC8..0x80B31BD4`. The original only tests `+0x694 < 3`.
///
/// # Original
/// - Ghidra: `FUN_80b080b0` at `0x80B080B0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b080b0_FUN_80b080b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x694` and `+0x102`, and runs the shared frame handler.
///
/// # Safety
/// The `+0x1EC` controller must be valid.
///
/// # Confidence
/// high - the table, the counter and every store are literal.
pub unsafe fn fn_80b080b0(this: usize) {
    call1(EN82_FN_8006CDE0, this as u32);
    call1(EN82_FN_800955F0, this as u32);
    if call1(EN82_FN_80096F60, this as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
        let index = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_694();
        if (0..3).contains(&index) {
            let next = index + 1;
            let table = [
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC8)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BCC)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BD0)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BD4)),
            ];
            let chosen = table[next as usize];
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_694(next);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(chosen));
        }
    }
    fn_80b07880(this);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN82_DAT_80429E82)) as i16);
}

/// Glides the actor onto the ground surface and levels its pitch.
///
/// The frame prelude `0x80B07880` runs first (plus the state-2 step when
/// `+0x690 == 2`). With the glide flag `+0x6B4` set and the actor at or below
/// the surface minus `8.0`, the body drifts x by the camera word at
/// `*0x8042A100 + 0x8C0`, advances the phase `+0x6B8` by `0x400` and sets y to
/// `(surface - 4.0) + 4.0 * sin(phase)`, where the surface is the reference
/// height minus `8.0`. The pitch `+0x102` is then forced to the global
/// `0x80429E82`.
///
/// # Original
/// - Ghidra: `FUN_80b07d70` at `0x80B07D70` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07d70_FUN_80b07d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x690` the state, `+0x6B4` the glide flag,
///   `+0x6B8` the `s16` phase, `+0x0AC/0x0B0/0x0B4` the position and `+0x102`
///   the `s16` pitch.
///
/// # Side effects
/// Writes x, y, `+0x6B8` and `+0x102`; calls `0x80B07880`, `0x80B07250` and
/// `0x80237BD0`.
///
/// # Safety
/// The `0x80429DD0`/`0x8042A100` globals must be mapped.
///
/// # Confidence
/// medium - the gate, the `0x400` step, the `4.0` amplitude and the `1/256`
/// pre-scale are literal; the two untranslated preludes are called by analysis
/// address and their internal behaviour is unknown.
pub unsafe fn fn_80b07d70(this: usize) {
    let _ = call1(crate::platform::rel(W142_FN_80B07880), this as u32);
    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_690() == 2 {
        let _ = call1(crate::platform::rel(W142_FN_80B07250), this as u32);
    }

    let surface = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_C4)
        - read_f32(crate::platform::rel(W142_F32_80B31B68));
    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6b4() != 0 && crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= surface {
        let target = surface - read_f32(crate::platform::rel(W142_F32_80B31B98));
        let phase = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6b8() as i16;
        let drift = read_f32(platform::read_u32(W142_PTR_8042A100) as usize + 0x8C0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + drift);
        crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6b8(phase.wrapping_add(0x400) as u16);
        // observed: the sine consumes the *old* phase, then `+0x6B8` advances.
        let lift = read_f32(crate::platform::rel(W142_F32_80B31B98))
            * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W142_F32_80B31B9C)));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(target + lift);
    }

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(W142_DAT_80429E82)) as i16);
}
