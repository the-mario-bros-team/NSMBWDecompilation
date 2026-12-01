//! `daEnFireSnake_c`: 20 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Resets the fire-snake state: velocities, class effect, gravity and the
/// three steering divisors.
///
/// The body id at `+0x428` and the class byte `+0x431` choose between the
/// `0x800E20A0` offset pair and the `0x800E23C0` `24.0` variant. The facing
/// byte `+0x391` selects gravity `-384.0` or `4500.0`. Finally
/// `+0x788`/`+0x78C` are `(3.0 - +0x716E0)/12.0` and
/// `(3.0 - +0x716E4)/12.0`, and `+0x790` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a58a30` at `0x80A58A30` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58a30_FUN_80a58a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs virtual slot `+0x98`, clears eight words, may spawn one effect and
/// writes the three steering divisors.
///
/// # Safety
/// The class vtable and the effect constants must be valid.
///
/// # Confidence
/// medium - the `0x800E20A0`/`0x800E23C0` calls take two promoted `f32`
/// values while the export types the siblings as overlapping `f64` words; the
/// `f32` reading follows the wave-96 sibling at `0x80A72500`.
pub unsafe fn fn_80a58a30(actor: usize) {
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(
        platform::read_u32(vtable + 0x98) as usize,
        actor as u32,
    );

    let zero = read_f32(crate::platform::rel(W127_DAT_80B2CF08));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_88((0) as u32);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2CFFC))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2D000))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(zero);

    if (crate::game::layouts::DEn::at(actor as usize).death_unk_428() as i32) >= 0 {
        let kind = crate::game::layouts::DEn::at(actor as usize).death_killer_slot();
        if kind < 4 {
            call4_f64x2(
                FN_800E20A0,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
            );
        } else if kind == 0x32 {
            call4_f64x2(
                FN_800E23C0,
                zero as f64,
                read_f32(crate::platform::rel(W127_DAT_80B2D004)) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
            );
        }
    }

    if platform::read_u8(actor + 0x391) == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(W127_DAT_80B2D008)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(W127_DAT_80B2D00C)));
    }

    let divisor = read_f32(crate::platform::rel(W127_DAT_80B2D010));
    write_f32(
        actor + 0x788,
        (read_f32(crate::platform::rel(W127_DAT_80B2CFA0)) - read_f32(crate::platform::rel(W127_DAT_80B716E0))) / divisor,
    );
    write_f32(actor + 0x790, read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    write_f32(
        actor + 0x78C,
        (read_f32(crate::platform::rel(W127_DAT_80B2CFA4)) - read_f32(crate::platform::rel(W127_DAT_80B716E4))) / divisor,
    );
}

/// `daEnFireSnake_c` wait step: refresh contacts and return to the wait state.
///
/// # Original
/// - Ghidra: `FUN_80a58c80` at `0x80A58C80` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58c80_FUN_80a58c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// May clear `+0xEC`, writes the facing byte `+0x348` and switches state
/// through virtual slot `+0xD4` to `0x80B71748`.
///
/// # Safety
/// The contact helper, the class vtable and `+0x500` must be valid.
///
/// # Confidence
/// high - the contact query, the facing store and the state switch are literal.
pub unsafe fn fn_80a58c80(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        let facing = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71748),
        );
    }
}

/// `jump_st` entry: binds the `wait` clip and seeds the ten-frame hold.
///
/// # Original
/// - Ghidra: `FUN_80a58eb0` at `0x80A58EB0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58eb0_FUN_80a58eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds the `wait` clip, installs blend weights, writes `+0xE8..+0xF0`,
/// `+0x500`, `+0x1150` and `+0x360`.
///
/// # Safety
/// The `+0x55C`/`+0x560`/`+0x5A0` holders must be live.
///
/// # Confidence
/// high - the clip name, the three weights and every store are literal.
pub unsafe fn fn_80a58eb0(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        FN_8023A0B0,
        (actor + 0x55C) as u32,
        crate::platform::rel(W127_STR_WAIT_80B46920) as u32,
    );
    call4(
        FN_801651F0,
        (actor + 0x5A0) as u32,
        (actor + 0x560) as u32,
        clip.as_ptr() as u32,
        0,
    );
    w91_call_f64_2(
        FN_80169F80,
        read_f32(crate::platform::rel(W127_DAT_80B2CFFC)) as f64,
        (actor + 0x560) as u32,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_1(
        FN_801680E0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFD8)) as f64,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_2(
        W127_FN_80167B40,
        read_f32(crate::platform::rel(W127_DAT_80B2CFD8)) as f64,
        (actor + 0x60C) as u32,
        0,
    );

    let zero = platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(10);
    platform::write_u32(actor + 0x1150, 1);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// `daEnFireSnake_c` wait frame step.
///
/// # Original
/// - Ghidra: `FUN_80a58f80` at `0x80A58F80` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58f80_FUN_80a58f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, two contact steps, the `0x1B6` sound and
/// the wait-state switch.
///
/// # Safety
/// The `+0x560` state object and the class vtable must be valid.
///
/// # Confidence
/// high - the slot, the sound id and the guarded switch are literal.
pub unsafe fn fn_80a58f80(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call5(
        FN_80198660,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71748),
        );
    }
}

/// `daEnFireSnake_c` jump step: integrate the three velocity words and land
/// when the floor is reached.
///
/// # Original
/// - Ghidra: `FUN_80a590c0` at `0x80A590C0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a590c0_FUN_80a590c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs virtual slot `+0x98`, subtracts `+0x788..+0x790` from
/// `+0xDC..+0xE4`, and enters `0x80B71A08` on the floor.
///
/// # Safety
/// The class vtable and the three divisors must be readable.
///
/// # Confidence
/// high - the two comparisons, the three subtractions and the switch are
/// literal.
pub unsafe fn fn_80a590c0(actor: usize) {
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(
        platform::read_u32(vtable + 0x98) as usize,
        actor as u32,
    );

    let x = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - read_f32(actor + 0x788);
    let y = crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - read_f32(actor + 0x78C);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(y);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - read_f32(actor + 0x790));

    if x <= read_f32(crate::platform::rel(W127_DAT_80B716E0)) || y <= read_f32(crate::platform::rel(W127_DAT_80B716E4)) {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(read_f32(crate::platform::rel(W127_DAT_80B716E0)));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(read_f32(crate::platform::rel(W127_DAT_80B716E4)));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(read_f32(crate::platform::rel(W127_DAT_80B716E8)));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71A08),
        );
    }
}

/// `jump_ed` entry: enters the ice state and sets the thirty-frame hold.
///
/// # Original
/// - Ghidra: `FUN_80a59190` at `0x80A59190` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59190_FUN_80a59190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Calls [`fn_80a58800`] and writes `+0x500 = 0x1E`.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the call and the constant store are literal.
pub unsafe fn fn_80a59190(actor: usize) {
    fn_80a58800(actor);
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x1E);
}

/// `jump_ed` step: emit `Wm_en_pakkunfire` and leave when the target is near.
///
/// # Original
/// - Ghidra: `FUN_80a59230` at `0x80A59230` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59230_FUN_80a59230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Emits one fireball effect at `+0xB0 + 4.0` and may switch to
/// `0x80B71988`.
///
/// # Safety
/// The `+0x1280` holder and the class vtable must be valid.
///
/// # Confidence
/// medium - the `Wm_en_pakkunfire` emitter and the state switch are literal,
/// but the distance predicate is the GQR-damaged `0x80A589A0`, whose exact
/// arithmetic is not recoverable.
pub unsafe fn fn_80a59230(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        (crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(W127_DAT_80B2CFDC))).to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits(),
    ]);
    let vtable = platform::read_u32(actor + 0x1280) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0x1280) as u32,
        crate::platform::rel(W127_STR_WM_EN_PAKKUNFIRE) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if call1(crate::platform::rel(W127_FN_80A589A0), actor as u32) as i32 != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71988),
        );
    }
}

/// `jump_ed` timer step: advance `+0x102` by `0x400` and leave on the wrap test.
///
/// # Original
/// - Ghidra: `FUN_80a59330` at `0x80A59330` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59330_FUN_80a59330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Emits `Wm_en_pakkunfire`, advances the `+0x102` angle, and switches to
/// `0x80B71748` when the `0x802DE514` distance is below `0x400`.
///
/// # Safety
/// The `+0x1280` holder, the class vtable and the angle helper must be valid.
///
/// # Confidence
/// high - the angle add, the distance test and the two stores are literal.
pub unsafe fn fn_80a59330(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        (crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(W127_DAT_80B2CFDC))).to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits(),
    ]);
    let vtable = platform::read_u32(actor + 0x1280) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0x1280) as u32,
        crate::platform::rel(W127_STR_WM_EN_PAKKUNFIRE) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16;
    let angle = angle.wrapping_add(0x400);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
    if (call1(W127_FN_802DE514, angle as i32 as u32) as i32) < 0x400 {
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);
        let facing = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71748),
        );
    }
}

/// `jump` entry: binds the `R_jump`/`L_jump` clip and decrements the jump
/// budget.
///
/// # Original
/// - Ghidra: `FUN_80a59420` at `0x80A59420` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59420_FUN_80a59420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump_st` clips, writes the facing byte, decrements
/// `+0x1154` and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The clip table and the three holders must be live.
///
/// # Confidence
/// high - the facing-indexed clip, the three weights and the decrement are
/// literal.
pub unsafe fn fn_80a59420(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        FN_8023A0B0,
        (actor + 0x55C) as u32,
        platform::read_u32(crate::platform::rel(W127_PTR_R_JUMP_ST) + facing * 4),
    );
    call4(
        FN_801651F0,
        (actor + 0x5A0) as u32,
        (actor + 0x560) as u32,
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        FN_80169F80,
        read_f32(crate::platform::rel(W127_DAT_80B2CFFC)) as f64,
        (actor + 0x560) as u32,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_1(
        FN_801680E0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFBC)) as f64,
        (actor + 0x5A0) as u32,
    );

    let facing = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    platform::write_i32(actor + 0x1154, platform::read_i32(actor + 0x1154) - 1);

    let zero = platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
}

/// `jump` step: choose `wait`, `turn` or a fresh jump from the target probe.
///
/// # Original
/// - Ghidra: `FUN_80a594f0` at `0x80A594F0` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a594f0_FUN_80a594f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, the `0x1B6` sound, and selects one of
/// `0x80B71788`, `0x80B71888`, `0x80B718C8` or the target state.
///
/// # Safety
/// The `+0x560` and `+0x394` objects and the class vtable must be valid.
///
/// # Confidence
/// medium - the slot ids and state descriptors are literal, but the target
/// object returned by slot `+0x2C` has no printed layout.
pub unsafe fn fn_80a594f0(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    let target = call1(
        platform::read_u32(platform::read_u32(actor + 0x394) as usize + 0x2C) as usize,
        (actor + 0x394) as u32,
    ) as usize;
    let has_target = call2(
        platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize,
        target as u32,
        crate::platform::rel(W127_STATE_80B71848),
    ) as i32;

    if has_target != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call5(
            FN_80198660,
            platform::read_u32(DAT_80429D5C),
            0x1B6,
            platform::read_u32(actor),
            position.as_ptr() as u32,
            0,
        );
    }

    if call1(FN_80169020, (actor + 0x5A0) as u32) != 0 {
        if platform::read_i32(actor + 0x1154) < 1 {
            fn_80a58960(actor);
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(W127_STATE_80B71888),
            );
        } else {
            let target = call1(
                platform::read_u32(platform::read_u32(actor + 0x394) as usize + 0x2C) as usize,
                (actor + 0x394) as u32,
            ) as usize;
            let has_target = call2(
                platform::read_u32(platform::read_u32(target) as usize + 0x14) as usize,
                target as u32,
                crate::platform::rel(W127_STATE_80B71848),
            ) as i32;
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let state = if has_target == 0 {
                crate::platform::rel(W127_STATE_80B71788)
            } else {
                crate::platform::rel(W127_STATE_80B718C8)
            };
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                state,
            );
        }
    }
}

/// `jump` entry variant: bind the `R_jump` clip, select the start speed and
/// seed the countdown.
///
/// # Original
/// - Ghidra: `FUN_80a59680` at `0x80A59680` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59680_FUN_80a59680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump` clips, writes `+0x794`/`+0x798`, selects
/// `+0xE8` from `0x80B2D030` and `+0xEC` from `0x80B2D038` or `2.0`.
///
/// # Safety
/// The clip tables and the class vtable must be valid.
///
/// # Confidence
/// high - the bit test, the two speed tables and the branch are literal.
pub unsafe fn fn_80a59680(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        FN_8023A0B0,
        (actor + 0x55C) as u32,
        platform::read_u32(crate::platform::rel(W127_PTR_R_JUMP) + facing * 4),
    );
    call4(
        FN_801651F0,
        (actor + 0x5A0) as u32,
        (actor + 0x560) as u32,
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        FN_80169F80,
        read_f32(crate::platform::rel(W127_DAT_80B2CFFC)) as f64,
        (actor + 0x560) as u32,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_1(
        FN_801680E0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFBC)) as f64,
        (actor + 0x5A0) as u32,
    );

    platform::write_u32(actor + 0x794, 0);
    platform::write_u32(actor + 0x798, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x20_0000) != 0 {
        platform::write_u32(actor + 0x794, fn_80a585d0(actor) as u32);
    }

    let speed = platform::read_u32(crate::platform::rel(W127_DAT_80B2D030) + facing * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2D000))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08))));

    if platform::read_u32(actor + 0x794) == 0 {
        let timer = call1(FN_800B2EE0, 2) as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2D038) + timer * 4)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2CFD8))));
    }
}

/// `jump` frame step: damp the air speed and detect the landing/leave events.
///
/// # Original
/// - Ghidra: `FUN_80a597a0` at `0x80A597A0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a597a0_FUN_80a597a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, scales `+0xEC` by `-0.2`, and may switch
/// to `0x80B717C8`.
///
/// # Safety
/// The `+0x560` state object and the class vtable must be valid.
///
/// # Confidence
/// high - the three guard calls, the multiply and the switch are literal.
pub unsafe fn fn_80a597a0(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if call2(FN_8006EF40, (actor + 0x1EC) as u32, 0) != 0
        && read_f32(crate::platform::rel(W127_DAT_80B2CF08)) < crate::game::layouts::DBaseActor::at(actor as usize).speed().y()
    {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(W127_DAT_80B2D040)));
    }
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call2(FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call1(FN_80070CB0, (actor + 0x1EC) as u32) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B717C8),
        );
    }
}

/// `jump_ed` entry: bind the `R_jump_ed` clip and clear the velocities.
///
/// # Original
/// - Ghidra: `FUN_80a59890` at `0x80A59890` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59890_FUN_80a59890.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds one of the two `R_jump_ed` clips and clears `+0xE8..+0xF0`.
///
/// # Safety
/// The clip table and the three holders must be live.
///
/// # Confidence
/// high - the facing-indexed clip and the three stores are literal.
pub unsafe fn fn_80a59890(actor: usize) {
    let facing = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    clip[0] = call2(
        FN_8023A0B0,
        (actor + 0x55C) as u32,
        platform::read_u32(crate::platform::rel(W127_PTR_R_JUMP_ED) + facing * 4),
    );
    call4(
        FN_801651F0,
        (actor + 0x5A0) as u32,
        (actor + 0x560) as u32,
        clip.as_ptr() as u32,
        1,
    );
    w91_call_f64_2(
        FN_80169F80,
        read_f32(crate::platform::rel(W127_DAT_80B2CFFC)) as f64,
        (actor + 0x560) as u32,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_1(
        FN_801680E0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFBC)) as f64,
        (actor + 0x5A0) as u32,
    );

    let zero = platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
}

/// `jump_ed` frame step: hold the animation while the clip plays.
///
/// # Original
/// - Ghidra: `FUN_80a59940` at `0x80A59940` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59940_FUN_80a59940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C` and switches to `0x80B71748` when the clip
/// at `+0x5A0` finished.
///
/// # Safety
/// The state object and the class vtable must be valid.
///
/// # Confidence
/// high - the clip test and the guarded switch are literal.
pub unsafe fn fn_80a59940(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call1(FN_80169020, (actor + 0x5A0) as u32) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71748),
        );
    }
}

/// State entry that re-runs the `jump` binder and seeds the `0x19` hold.
///
/// # Original
/// - Ghidra: `FUN_80a599e0` at `0x80A599E0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a599e0_FUN_80a599e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds `R_jump`, computes the two descent divisors from the `2^52` idiom,
/// writes `+0x500 = 0x19` and starts the jump animation.
///
/// # Safety
/// The holders and the `0x8006D090` state object must be live.
///
/// # Confidence
/// high - the three clip-time calls, the double constants and the stores are
/// literal.
pub unsafe fn fn_80a599e0(actor: usize) {
    fn_80a59680(actor);

    w91_call_f64_1(
        FN_801680E0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFBC)) as f64,
        (actor + 0x5A0) as u32,
    );
    w91_call_f64_2(
        W127_FN_80167B40,
        read_f32(crate::platform::rel(W127_DAT_80B2CFD8)) as f64,
        (actor + 0x60C) as u32,
        0,
    );
    w91_call_f64_2(
        FN_80166EF0,
        read_f32(crate::platform::rel(W127_DAT_80B2CFBC)) as f64,
        (actor + 0x5DC) as u32,
        0,
    );

    let x = read_f32(crate::platform::rel(W127_DAT_80B2CFA0)) - crate::game::layouts::DBaseActor::at(actor as usize).scale().x();
    let y = read_f32(crate::platform::rel(W127_DAT_80B2CFA4)) - crate::game::layouts::DBaseActor::at(actor as usize).scale().y();
    let divisor = (4503601774854169.0f64 - read_f64(crate::platform::rel(W127_DAT_80B2CFC0))) as f32;

    write_f32(actor + 0x790, read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x19);
    write_f32(actor + 0x788, x / divisor);
    write_f32(actor + 0x78C, y / divisor);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W127_DAT_80B2CF78) as u32,
        crate::platform::rel(W127_DAT_80B2CF84) as u32,
        crate::platform::rel(W127_DAT_80B2CF90) as u32,
    );
}

/// Per-frame step that integrates the three velocity words and follows the
/// floor defaults.
///
/// # Original
/// - Ghidra: `FUN_80a59ae0` at `0x80A59AE0` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59ae0_FUN_80a59ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, plays the
/// `0x1B6` sound and may switch to `0x80B71848`.
///
/// # Safety
/// The state object, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the two branches, the three adds and the guarded switch are literal.
pub unsafe fn fn_80a59ae0(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(read_f32(crate::platform::rel(W127_DAT_80B2CFA0)));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CFA4)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + read_f32(actor + 0x788));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + read_f32(actor + 0x78C));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() + read_f32(actor + 0x790));
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call2(FN_8006EF40, (actor + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call2(FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call5(
        FN_80198660,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if call1(FN_80070CB0, (actor + 0x1EC) as u32) != 0
        && crate::game::layouts::DEn::at(actor as usize).timer_0() == 0
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71848),
        );
    }
}

/// State entry that seeds the `0x2D` hold and the two descent divisors.
///
/// # Original
/// - Ghidra: `FUN_80a59c60` at `0x80A59C60` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59c60_FUN_80a59c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Binds `R_jump`, writes `+0x500 = 0x2D`, and computes `+0x788`/`+0x78C`
/// over the `29.0` idiom divisor.
///
/// # Safety
/// The holders and the `0x8006D090` state object must be live.
///
/// # Confidence
/// high - the double constant, the two divisions and the stores are literal.
pub unsafe fn fn_80a59c60(actor: usize) {
    fn_80a59680(actor);
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x2D);

    let divisor = (4503601774854189.0f64 - read_f64(crate::platform::rel(W127_DAT_80B2CFC0))) as f32;
    write_f32(
        actor + 0x788,
        (read_f32(crate::platform::rel(W127_DAT_80B2CFA0)) - read_f32(crate::platform::rel(W127_DAT_80B716E0))) / divisor,
    );
    write_f32(actor + 0x790, read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    write_f32(
        actor + 0x78C,
        (read_f32(crate::platform::rel(W127_DAT_80B2CFA4)) - read_f32(crate::platform::rel(W127_DAT_80B716E4))) / divisor,
    );
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W127_DAT_80B2CF54) as u32,
        crate::platform::rel(W127_DAT_80B2CF60) as u32,
        crate::platform::rel(W127_DAT_80B2CF6C) as u32,
    );
}

/// Fall step: subtract the three descent divisors and enter the floor state.
///
/// # Original
/// - Ghidra: `FUN_80a59d40` at `0x80A59D40` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59d40_FUN_80a59d40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, damps `+0xEC`
/// by `-0.2`, plays the `0x1B6` sound and may switch to `0x80B717C8`.
///
/// # Safety
/// The state object, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the two branches, the three subtractions and the guards are literal.
pub unsafe fn fn_80a59d40(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        w91_call_f64_2(
            FN_80166EF0,
            read_f32(crate::platform::rel(W127_DAT_80B2CF08)) as f64,
            (actor + 0x5DC) as u32,
            0,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(read_f32(crate::platform::rel(W127_DAT_80B716E0)));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(read_f32(crate::platform::rel(W127_DAT_80B716E4)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - read_f32(actor + 0x788));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - read_f32(actor + 0x78C));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - read_f32(actor + 0x790));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call5(
        FN_80198660,
        platform::read_u32(DAT_80429D5C),
        0x1B6,
        platform::read_u32(actor),
        position.as_ptr() as u32,
        0,
    );

    if call2(FN_8006EF40, (actor + 0x1EC) as u32, 0) != 0
        && read_f32(crate::platform::rel(W127_DAT_80B2CF08)) < crate::game::layouts::DBaseActor::at(actor as usize).speed().y()
    {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(W127_DAT_80B2D040)));
    }
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call2(FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call1(FN_80070CB0, (actor + 0x1EC) as u32) != 0 {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B717C8),
        );
    }
}

/// Fall step variant: reset the two floor words and return to the wait state.
///
/// # Original
/// - Ghidra: `FUN_80a59f00` at `0x80A59F00` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a59f00_FUN_80a59f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Runs the `+0x560` slot `+0x1C`, integrates `+0xDC..+0xE4`, and switches to
/// `0x80B71748` when the clip at `+0x5A0` finished and `+0x500` is zero.
///
/// # Safety
/// The state object, the class vtable and the clip holder must be valid.
///
/// # Confidence
/// high - the branch, the three subtractions and the guarded switch are
/// literal.
pub unsafe fn fn_80a59f00(actor: usize) {
    let sub = actor + 0x560;
    let vtable = platform::read_u32(sub) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, sub as u32);

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DEn::at(actor as usize).timer_0() == 0 {
        w91_call_f64_2(
            FN_80166EF0,
            read_f32(crate::platform::rel(W127_DAT_80B2CF08)) as f64,
            (actor + 0x5DC) as u32,
            0,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(read_f32(crate::platform::rel(W127_DAT_80B716E0)));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(read_f32(crate::platform::rel(W127_DAT_80B716E4)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - read_f32(actor + 0x788));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - read_f32(actor + 0x78C));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - read_f32(actor + 0x790));
    }

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    }
    if call1(FN_80169020, (actor + 0x5A0) as u32) != 0
        && crate::game::layouts::DEn::at(actor as usize).timer_0() == 0
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W127_STATE_80B71748),
        );
    }
}

// --- 129c.4 `0x80A58D70` `+0x1146` wobble step ------------------------------

/// Advances the actor's wobble angle, amplitude and three damped words.
///
/// The body always clears `+0xEC` and then either runs the wobble (when the
/// `+0x1EC` ground probe fails or `+0x500` is non-zero) or pins `+0xAC` to
/// the `+0x114C` base. The wobble adds `0x200` to `+0x1146` up to `0x1800`,
/// integrates the amplitude `+0x1148` by `0.125` up to `2.0`, and writes
/// `+0xAC = +0x114C + amplitude*sin(angle)`. The `+0xE0` and `+0xDC` ramps
/// step by `0.035` and `0.0125` and clamp at `0.65`/`1.25`.
///
/// # Original
/// - Ghidra: `FUN_80a58d70` at `0x80A58D70` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58d70_FUN_80a58d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x1144` angle sum, `+0x1146` step, `+0x1148`
///   amplitude, `+0x114C` base x, `+0x500` state word.
///
/// # Side effects
/// Writes `+0xEC`, `+0xAC`, `+0xE0`, `+0xDC` and the two angle words.
///
/// # Safety
/// `0x80072BC0`, `0x8006CDE0` and `0x800955F0` must be live.
///
/// # Confidence
/// medium - every constant and store is literal; the raw stream writes
/// `+0xEC = 0.0` on both branches of the ground test (the export's comma
/// expression hides the second store).
pub unsafe fn fn_80a58d70(this: usize) {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let grounded = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B2_CF08)));

    if grounded == 0 || crate::game::layouts::DEn::at(this as usize).timer_0() != 0 {
        let mut step = (crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1146() as i16).wrapping_add(0x200);
        if step > 0x1800 {
            step = 0x1800;
        }
        crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_1146(step as u16);

        let mut amplitude = crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1148() + read_f32(crate::platform::rel(0x80B2_D018));
        if amplitude > read_f32(crate::platform::rel(0x80B2_CFD8)) {
            amplitude = read_f32(crate::platform::rel(0x80B2_CFD8));
        }
        crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_1148(amplitude);
        crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_1144((crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1144() as i16).wrapping_add(crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1146() as i16) as u16);

        let phase = ((crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1144() as i16) as u16) as f32 * read_f32(crate::platform::rel(0x80B2_CFE8));
        let sine = w147_sin16(phase);
        let mut tilt = crate::game::layouts::DBaseActor::at(this as usize).scale().y() - read_f32(crate::platform::rel(0x80B2_D01C));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(tilt);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnFireSnake::at(this as usize).unk_114c() + crate::game::layouts::DaEnFireSnake::at(this as usize).unk_1148() * sine);
        if tilt < read_f32(crate::platform::rel(0x80B2_D020)) {
            tilt = read_f32(crate::platform::rel(0x80B2_D020));
            crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(tilt);
        }

        let mut scale = crate::game::layouts::DBaseActor::at(this as usize).scale().x() + read_f32(crate::platform::rel(0x80B2_D024));
        if scale > read_f32(crate::platform::rel(0x80B2_D028)) {
            scale = read_f32(crate::platform::rel(0x80B2_D028));
        }
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(scale);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnFireSnake::at(this as usize).unk_114c());
    }
}
