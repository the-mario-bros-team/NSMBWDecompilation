//! `daEnFireSnake_c`: 54 functions.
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
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // both callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        let killer = crate::game::layouts::DEn::at(actor as usize).death_unk_428();
        if kind < 4 {
            call6_f64x2(
                FN_800E20A0,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                killer,
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call6_f64x2(
                FN_800E23C0,
                zero as f64,
                read_f32(crate::platform::rel(W127_DAT_80B2D004)) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                killer,
                kind as i8 as i32 as u32,
            );
        }
    }

    if platform::read_u8(actor + 0x391) == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(W127_DAT_80B2D008)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(W127_DAT_80B2D00C)));
    }

    let divisor = read_f32(crate::platform::rel(W127_DAT_80B2D010));
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_788((read_f32(crate::platform::rel(W127_DAT_80B2CFA0)) - read_f32(crate::platform::rel(W127_DAT_80B716E0))) / divisor);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_790(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_78c((read_f32(crate::platform::rel(W127_DAT_80B2CFA4)) - read_f32(crate::platform::rel(W127_DAT_80B716E4))) / divisor);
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
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_1150(1);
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

    let x = crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_788();
    let y = crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_78c();
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(y);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_790());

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
    platform::in_frame(crate::platform::rel(0x80A5_8800u32), || fn_80a58800(actor));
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
    let vtable = crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_1280() as usize;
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
    let vtable = crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_1280() as usize;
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
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_1154(crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_1154() - 1);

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
        if crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_1154() < 1 {
            platform::in_frame(crate::platform::rel(0x80A5_8960u32), || fn_80a58960(actor));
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

    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_794(0);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_798(crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    call1(FN_80072BC0, (actor + 0x1EC) as u32);
    if (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x20_0000) != 0 {
        crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_794(platform::in_frame(crate::platform::rel(0x80A5_85D0u32), || fn_80a585d0(actor)) as u32);
    }

    let speed = platform::read_u32(crate::platform::rel(W127_DAT_80B2D030) + facing * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2D000))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08))));

    if crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_794() == 0 {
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
    platform::in_frame(crate::platform::rel(0x80A5_9680u32), || fn_80a59680(actor));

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

    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_790(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x19);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_788(x / divisor);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_78c(y / divisor);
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
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() + crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_788());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_78c());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() + crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_790());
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
    platform::in_frame(crate::platform::rel(0x80A5_9680u32), || fn_80a59680(actor));
    crate::game::layouts::DEn::at(actor as usize).set_timer_0(0x2D);

    let divisor = (4503601774854189.0f64 - read_f64(crate::platform::rel(W127_DAT_80B2CFC0))) as f32;
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_788((read_f32(crate::platform::rel(W127_DAT_80B2CFA0)) - read_f32(crate::platform::rel(W127_DAT_80B716E0))) / divisor);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_790(read_f32(crate::platform::rel(W127_DAT_80B2CF08)));
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_78c((read_f32(crate::platform::rel(W127_DAT_80B2CFA4)) - read_f32(crate::platform::rel(W127_DAT_80B716E4))) / divisor);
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
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_788());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_78c());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_790());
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
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(crate::game::layouts::DBaseActor::at(actor as usize).scale().x() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_788());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_78c());
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(crate::game::layouts::DBaseActor::at(actor as usize).scale().z() - crate::game::layouts::DaEnFireSnake::at(actor as usize).unk_790());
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
    if grounded != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B2_CF08)));
    }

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


/// Registers the fourteen `daEnFireSnake_c` states.
///
/// States in link order: `Wait`, `Move_St` (move start), `Move`, `Move_Ed`
/// (move end), `Shake`, `LargeWa` (large wait), `LargeMo` (large move),
/// `SmallMo` (small move), `SmallMo` (second variant), `Hide`, `Appear`,
/// `Vanish`, `Vanish_` (truncated second vanish), `DieFall`.
///
/// Before the first registration the function seeds six words at
/// `+0x80B716E0..+0x80B716F4` from `0x80B2CFBC`; those are class defaults, not
/// a state object.
///
/// # Original
/// - Ghidra: `FUN_80a5a350` at `0x80A5A350` (2,772 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5a350_FUN_80a5a350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes six class-default words, then creates fourteen `fState` records and
/// link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - fourteen distinct `daEnFireSnake_c::StateID_*` strings.
pub unsafe fn register_fire_snake_states() {
    // Class defaults at 0x80B716E0..0x80B716F4.
    platform::write_u32(crate::platform::rel(0x80B7_16E0), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));
    platform::write_u32(crate::platform::rel(0x80B7_16E4), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));
    platform::write_u32(crate::platform::rel(0x80B7_16E8), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));
    platform::write_u32(crate::platform::rel(0x80B7_16EC), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));
    platform::write_u32(crate::platform::rel(0x80B7_16F0), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));
    platform::write_u32(crate::platform::rel(0x80B7_16F4), platform::read_u32(crate::platform::rel(0x80B2_CFBC)));

    register_state(
        crate::platform::rel(0x80B7_16F8),
        crate::platform::rel(0x80B7_1708),
        crate::platform::rel(0x80B4_6E18), // s__daEnFireSnake_c__StateID_Wait_ + 1
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6C20),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1738),
        crate::platform::rel(0x80B7_1748),
        crate::platform::rel(0x80B4_6E38), // StateID_Move_St
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6C44),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1778),
        crate::platform::rel(0x80B7_1788),
        crate::platform::rel(0x80B4_6E5C), // StateID_Move
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6C68),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_17B8),
        crate::platform::rel(0x80B7_17C8),
        crate::platform::rel(0x80B4_6E7C), // StateID_Move_Ed
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6C8C),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_17F8),
        crate::platform::rel(0x80B7_1808),
        crate::platform::rel(0x80B4_6EA0), // StateID_Shake
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6CB0),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1838),
        crate::platform::rel(0x80B7_1848),
        crate::platform::rel(0x80B4_6EC0), // StateID_LargeWa
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6CD4),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1878),
        crate::platform::rel(0x80B7_1888),
        crate::platform::rel(0x80B4_6EE4), // StateID_LargeMo
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6CF8),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_18B8),
        crate::platform::rel(0x80B7_18C8),
        crate::platform::rel(0x80B4_6F08), // StateID_SmallMo
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6D1C),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_18F8),
        crate::platform::rel(0x80B7_1908),
        crate::platform::rel(0x80B4_6F2C), // StateID_SmallMo (second variant)
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6D40),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1938),
        crate::platform::rel(0x80B7_1948),
        crate::platform::rel(0x80B4_6F54), // StateID_Hide
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6D64),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1978),
        crate::platform::rel(0x80B7_1988),
        crate::platform::rel(0x80B4_6F78), // StateID_Appear
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6D88),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_19B8),
        crate::platform::rel(0x80B7_19C8),
        crate::platform::rel(0x80B4_6F98), // StateID_Vanish
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6DAC),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_19F8),
        crate::platform::rel(0x80B7_1A08),
        crate::platform::rel(0x80B4_6FB8), // StateID_Vanish_ (truncated)
        crate::platform::rel(0x80B4_7034),
        crate::platform::rel(0x80B4_6DD0),
        crate::platform::rel(0x80A5_AE30),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_1A38),
        crate::platform::rel(0x80B7_1A44),
        crate::platform::rel(0x80B4_6FDC), // StateID_DieFall
        crate::platform::rel(0x80B4_7000),
        crate::platform::rel(0x80B4_6DF4),
        crate::platform::rel(0x80A5_AE90),
        Some(call0_ret_u32(crate::platform::rel(0x80A5_AEF0))),
    );
}

/// Compares the state-name suffix after the last `:` with a supplied name.
///
/// The body calls `strrchr` (`0x802E1C40`) on the input name and on the
/// object's own name obtained through vtable `+0x20`, then compares the two
/// suffixes with `strcmp` (`0x802E1AB4`).
///
/// # Original
/// - Ghidra: `FUN_80a5b0c0` at `0x80A5B0C0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b0c0_FUN_80a5b0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - state/actor object whose first word is a vtable.
/// * `state_name` - NUL-terminated state name, with or without a `:` prefix.
///
/// # Returns
/// `true` when the suffixes match.
///
/// # Side effects
/// None; both helpers only read the strings.
///
/// # Safety
/// Both names must be valid NUL-terminated strings and the vtable slot must
/// return a valid string pointer.
///
/// # Confidence
/// medium - the flow and both string helpers are explicit; the state-name
/// role is inferred from the FireSnake state table.
pub unsafe fn fn_80a5b0c0(object: usize, state_name: usize) -> bool {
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

/// FireSnake registration callback for the twelve normal states.
///
/// Clears the registered state through `0x8015F800`, then - only for a
/// positive `mode` - runs the extra dispose call `0x802B9280`. The state
/// pointer is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a5ae30` at `0x80A5AE30` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ae30_FUN_80a5ae30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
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
/// high - the guard, comma-evaluated call and `> 0` test are explicit.
pub unsafe fn fn_80a5ae30(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// FireSnake `DieFall` registration callback.
///
/// Byte-for-byte the same flow as [`fn_80a5ae30`]; the state table uses it on
/// the final `DieFall` entry.
///
/// # Original
/// - Ghidra: `FUN_80a5ae90` at `0x80A5AE90` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5ae90_FUN_80a5ae90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` record; zero is returned unchanged.
/// * `mode` - positive values run the second call.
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
/// high - the body is identical to [`fn_80a5ae30`].
pub unsafe fn fn_80a5ae90(state: usize, mode: i32) -> usize {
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
/// Each step reads the child at `+0x30`, calls vtable slot `+0x0C` on it, and
/// stops when that predicate is non-zero. If five consecutive children fail,
/// the search recurses on the next child.
///
/// # Original
/// - Ghidra: `FUN_80a5afe0` at `0x80A5AFE0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5afe0_FUN_80a5afe0.c`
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
pub unsafe fn fn_80a5afe0(node: usize) -> usize {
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
    platform::in_frame(crate::platform::rel(0x80A5_AFE0u32), || fn_80a5afe0(platform::read_u32(current + 0x30) as usize))
}

/// Allocates and constructs the `0x14E0`-byte `daEnFireSnake_c` actor.
///
/// `0x801628C0(0x14E0)`, the base constructor `0x80094E80`, then the class
/// vtable `0x80B46940` at `+0x60` and a chain of embedded sub-objects:
/// the model holders at `+0x524`/`+0x540`, the owner pair at `+0x560`, the
/// animation holder at `+0x5A0` (vtable `0x80B330E0`), the two interface
/// holders at `+0x5E8`/`+0x618` (`0x803295D8`/`0x80329548`/`0x80329578`),
/// the `8 x 0x29` node container at `+0x638`, the `+0x79C` interface
/// (`0x80317860`), the four `0x260`-byte chain elements at `+0x7B8`
/// (constructor [`fn_80a57400`], destructor [`fn_80a574c0`]), the three
/// `0x80329958` holders at `+0x1158`/`+0x1280`/`+0x13A8`, and the
/// `0x80B46BC0` interface at `+0x14D0` whose `+0x14D4` word points back at
/// the actor.
///
/// # Original
/// - Ghidra: `FUN_80a57220` at `0x80A57220` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57220_FUN_80a57220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair and never allocate or
///   register anything.
///
/// # Returns
/// The new actor, or `0` when the allocation failed. `mr r3,r29` before
/// `_restgpr_27` publishes the allocation; the export prints it as the exit
/// call's argument.
///
/// # Side effects
/// Allocates `0x14E0` bytes, initialises eleven holders, two containers and
/// three interface blocks, and writes a back-pointer at `+0x14D4`.
///
/// # Safety
/// The allocator, both container constructors and every holder initialiser
/// must be callable on fresh memory.
///
/// # Confidence
/// high - every size, vtable, offset and store value is literal.
pub unsafe fn fn_80a57220() -> usize {
    let actor = call1(FN_801628C0, 0x14E0) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W106_VT_80B46940));

        call1(FN_80069020, (actor + 0x524) as u32);
        call1(FN_80069020, (actor + 0x540) as u32);
        platform::write_u32(actor + 0x55C, 0);
        call1(FN_80169CD0, (actor + 0x560) as u32);

        call1(FN_80168D10, (actor + 0x5A0) as u32);
        platform::write_u32(actor + 0x5A0, crate::platform::rel(W77_VT_80B330E0));
        platform::write_u32(actor + 0x5D8, 0);
        platform::write_u32(actor + 0x5DC, W106_VT_803295D8);
        platform::write_u32(actor + 0x5E0, 0);
        platform::write_u32(actor + 0x5E4, 0);
        call1(FN_8016A5E0, (actor + 0x5E8) as u32);
        platform::write_u32(actor + 0x5DC, W106_VT_80329548);

        platform::write_u32(actor + 0x604, 0);
        platform::write_u32(actor + 0x608, 0);
        platform::write_u32(actor + 0x60C, W106_VT_803295D8);
        platform::write_u32(actor + 0x610, 0);
        platform::write_u32(actor + 0x614, 0);
        call1(FN_8016A5E0, (actor + 0x618) as u32);
        platform::write_u32(actor + 0x60C, W106_VT_80329578);
        platform::write_u32(actor + 0x634, 0);

        // 8-element node array, element size 0x29 words.
        call5(
            FN_802DC9A0,
            (actor + 0x638) as u32,
            crate::platform::rel(W106_FN_80A2FC30) as u32,
            crate::platform::rel(W106_FN_80A00240) as u32,
            8,
            0x29,
        );

        platform::write_u32(actor + 0x794, 0);
        platform::write_u32(actor + 0x79C, W106_VT_80317860);
        platform::write_u32(
            actor + 0x7AC,
            platform::read_u32(crate::platform::rel(W106_DAT_80B2CF08)),
        );
        platform::write_u32(actor + 0x7B0, 0);
        platform::write_u32(actor + 0x7B4, 0);

        // Four chain elements of 0x260 bytes.
        call5(
            FN_802DC9A0,
            (actor + 0x7B8) as u32,
            crate::platform::rel(W106_FN_80A57400) as u32,
            crate::platform::rel(W106_FN_80A574C0) as u32,
            0x260,
            4,
        );

        platform::write_u32(actor + 0x1150, 1);
        call1(FN_802D7AA0, (actor + 0x1158) as u32);
        platform::write_u32(actor + 0x1158, W106_VT_80329958);
        platform::write_u32(actor + 0x126C, 0);
        platform::write_u32(actor + 0x1270, 0);
        platform::write_u8(actor + 0x1274, 0);
        platform::write_u8(actor + 0x1275, 0);
        platform::write_u32(actor + 0x1278, 0);
        platform::write_u32(actor + 0x127C, 0);

        call1(FN_802D7AA0, (actor + 0x1280) as u32);
        platform::write_u32(actor + 0x1280, W106_VT_80329958);
        platform::write_u32(actor + 0x1394, 0);
        platform::write_u32(actor + 0x1398, 0);
        platform::write_u8(actor + 0x139C, 0);
        platform::write_u8(actor + 0x139D, 0);
        platform::write_u32(actor + 0x13A0, 0);
        platform::write_u32(actor + 0x13A4, 0);

        call1(FN_802D7AA0, (actor + 0x13A8) as u32);
        platform::write_u32(actor + 0x13A8, W106_VT_80329958);
        platform::write_u32(actor + 0x14BC, 0);
        platform::write_u32(actor + 0x14C0, 0);
        platform::write_u8(actor + 0x14C4, 0);
        platform::write_u8(actor + 0x14C5, 0);
        platform::write_u32(actor + 0x14C8, 0);
        platform::write_u32(actor + 0x14CC, 0);

        platform::write_u32(actor + 0x14D0, crate::platform::rel(W106_VT_80B46BC0));
        platform::write_u32(actor + 0x14D4, actor as u32);
    }
    actor
}

/// Constructs one `0x260`-byte chain element of `daEnFireSnake_c`.
///
/// Clears the head word, initialises the owner at `+0x04`, the interface and
/// animation holders at `+0x44..+0x74`, then the `0x8008C200` block at
/// `+0x1AC`. Fields already zeroed by the allocation are still written
/// explicitly, matching the export.
///
/// # Original
/// - Ghidra: `FUN_80a57400` at `0x80A57400` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57400_FUN_80a57400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: fresh `0x260`-byte element block.
///
/// # Returns
/// `element`, unchanged, so the container can chain it.
///
/// # Side effects
/// Writes the head word, four holder blocks and one vtable.
///
/// # Safety
/// `element` must point at `0x260` writable bytes.
///
/// # Confidence
/// high - every store and offset is literal; the `undefined4*` word indices
/// are converted to byte offsets.
pub unsafe fn fn_80a57400(element: usize) -> usize {
    platform::write_u32(element, 0);
    call1(FN_80169CD0, (element + 4) as u32);
    platform::write_u32(element + 0x44, 0);
    platform::write_u32(element + 0x48, W106_VT_803295D8);
    platform::write_u32(element + 0x4C, 0);
    platform::write_u32(element + 0x50, 0);
    call1(FN_8016A5E0, (element + 0x54) as u32);
    platform::write_u32(element + 0x48, W106_VT_80329578);
    platform::write_u32(element + 0x70, 0);

    call1(FN_802D7AA0, (element + 0x74) as u32);
    platform::write_u32(element + 0x188, 0);
    platform::write_u32(element + 0x74, W106_VT_80329958);
    platform::write_u32(element + 0x18C, 0);
    platform::write_u8(element + 0x190, 0);
    platform::write_u8(element + 0x191, 0);
    platform::write_u32(element + 0x194, 0);
    platform::write_u32(element + 0x198, 0);

    call1(FN_8008C200, (element + 0x1AC) as u32);
    element
}

/// Destroys one `0x260`-byte chain element of `daEnFireSnake_c`.
///
/// Releases the `+0x1AC` block, then the interface holder at `+0x74` (vtable
/// `0x80329958` plus `0x8016D4B0`/`0x802D7B20`), the animation holder at
/// `+0x48` and the owner at `+0x04`. The mode test frees the storage last.
///
/// # Original
/// - Ghidra: `FUN_80a574c0` at `0x80A574C0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a574c0_FUN_80a574c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: element being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Safety
/// `element` must be null or a live element of this container.
///
/// # Confidence
/// high - the teardown order and both mode tests are literal. The two
/// redundant non-null tests in the export are kept as comments.
pub unsafe fn fn_80a574c0(element: usize, mode: i32) -> usize {
    if element != 0 {
        call1(FN_8008C380, (element + 0x1AC) as u32);
        call2(FN_8008C260, (element + 0x1AC) as u32, 0xFFFF_FFFF);

        // observed: the export re-tests the address of `+0x74` twice; the
        // value is a fixed sub-object, so both guards always pass.
        platform::write_u32(element + 0x74, W106_VT_80329958);
        call1(FN_8016D4B0, (element + 0x74) as u32);
        call2(FN_802D7B20, (element + 0x74) as u32, 0);

        call2(FN_801676A0, (element + 0x48) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (element + 4) as u32, 0xFFFF_FFFF);

        if mode > 0 {
            call1(FN_802B9280, element as u32);
        }
    }
    element
}

/// Binds the `fire_snake` model, body node and body animation to one element.
///
/// Loads `g3d/fire_snake.brres`, looks up the node `fire_snake_body`, binds it
/// into the element holder at `+0x04` with size `0x224`, then looks up the
/// second animation record and binds it into the `+0x48` holder.
///
/// # Original
/// - Ghidra: `FUN_80a575c0` at `0x80A575C0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a575c0_FUN_80a575c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element receiving the model.
/// - `holder`: parent model holder (`+0x524` of the actor).
///
/// # Side effects
/// Opens the archive once per element, writes `+0x00`, `+0x04..`, `+0x44`
/// and the `+0x48` animation holder.
///
/// # Safety
/// The resource manager, the archive and both holders must be valid.
///
/// # Confidence
/// high - the two names, the archive path, the sizes and the bind order are
/// literal.
pub unsafe fn fn_80a575c0(element: usize, holder: usize) {
    let resource = call3(
        FN_800DF180,
        (platform::read_u32(W106_DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE) as u32,
        (crate::platform::rel(W106_STR_FIRE_SNAKE_BRRES) + 2) as u32,
    );
    platform::write_u32(element, resource);

    let model = call2(
        FN_80239E30,
        element as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE_BODY) as u32,
    );
    call6(
        FN_80169D90,
        (element + 4) as u32,
        model,
        holder as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BD0, (element + 4) as u32);

    let animation = call2(
        FN_8023A270,
        element as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE_BODY) as u32,
    );
    platform::write_u32(element + 0x44, animation);
    call6(
        FN_80167420,
        (element + 0x48) as u32,
        model,
        animation,
        holder as u32,
        0,
        1,
    );
}

/// Places one chain element behind the actor and seeds its timers.
///
/// Copies the actor position into `+0x1A0..+0x1A8` with a `0x80B2CFB8`-scaled
/// vertical step per element index (the export converts `index + 1` with the
/// `2^52` magic constant), copies three class defaults into `+0x250`, runs the
/// `+0x1AC` block and applies the `0x80B2CFBC` animation blend.
///
/// # Original
/// - Ghidra: `FUN_80a576a0` at `0x80A576A0` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a576a0_FUN_80a576a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element being placed.
/// - `owner`: the `daEnFireSnake_c` actor supplying the position.
/// - `index`: element index, `0..3`.
///
/// # Side effects
/// Writes `+0x19C`, `+0x25C`, `+0x1A0..+0x1A8`, `+0x250..+0x258` and the two
/// sub-objects at `+0x1AC`/`+0x48`.
///
/// # Safety
/// Both objects must be live and the `+0x1AC` block must be constructed.
///
/// # Confidence
/// medium - the stores are literal; the floating-point index conversion is
/// modelled as the equivalent `index + 1` value.
pub unsafe fn fn_80a576a0(element: usize, owner: usize, index: i32) {
    platform::write_i32(element + 0x19C, index);
    platform::write_u32(element + 0x25C, owner as u32);

    platform::write_u32(element + 0x1A0, platform::read_u32(owner + 0xAC));
    platform::write_u32(element + 0x1A4, platform::read_u32(owner + 0xB0));
    write_f32(
        element + 0x1A8,
        read_f32(owner + 0xB4) - read_f32(crate::platform::rel(W106_DAT_80B2CFB8)) * ((index + 1) as f32),
    );

    platform::write_u32(element + 0x250, platform::read_u32(crate::platform::rel(W106_DAT_80B716EC)));
    platform::write_u32(element + 0x254, platform::read_u32(crate::platform::rel(W106_DAT_80B716F0)));
    platform::write_u32(element + 0x258, platform::read_u32(crate::platform::rel(W106_DAT_80B716F4)));

    call3(
        FN_8008C3E0,
        (element + 0x1AC) as u32,
        owner as u32,
        crate::platform::rel(W106_DAT_80B2CF30) as u32,
    );
    call1(FN_8008C330, (element + 0x1AC) as u32);

    call3(FN_80167B60, (element + 0x48) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W106_DAT_80B2CFBC)) as f64,
        (element + 4) as u32,
        (element + 0x48) as u32,
    );
}

/// Rebuilds the element matrix from its `+0x1A0` position.
///
/// Rotates the copied position with `0x80064AF0`, builds a matrix with
/// `0x801C0BD0`, commits it into the holder at `+0x04`, then applies the
/// `+0x250` scale vector and the pending transform.
///
/// # Original
/// - Ghidra: `FUN_80a57780` at `0x80A57780` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57780_FUN_80a57780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose matrix is rebuilt.
///
/// # Side effects
/// Writes the element matrix and the holder's committed transform.
///
/// # Safety
/// The holder at `+0x04` must be initialised; the matrix scratch is local.
///
/// # Confidence
/// high - the helper sequence and the three offsets are literal.
pub unsafe fn fn_80a57780(element: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = platform::read_u32(element + 0x1A0);
    position[1] = platform::read_u32(element + 0x1A4);
    position[2] = platform::read_u32(element + 0x1A8);

    call3(FN_80064AF0, position.as_mut_ptr() as u32, 0, 1);

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    call4_f64x3(
        FN_801C0BD0,
        read_f32(position.as_ptr() as usize) as f64,
        read_f32(position.as_ptr() as usize + 4) as f64,
        read_f32(position.as_ptr() as usize + 8) as f64,
        matrix.as_mut_ptr() as u32,
    );

    call2(
        FN_8016A170,
        (element + 4) as u32,
        matrix.as_ptr() as u32,
    );
    call2(FN_8016A150, (element + 4) as u32, (element + 0x250) as u32);
    call2(FN_8016A1A0, (element + 4) as u32, 0);
}

/// Emits the `Wm_en_firesnkspark02` effect at one element.
///
/// Reads the element's `+0x04` render matrix, looks up the node
/// `fire_snake_body_model`, converts its matrix into a 16-byte point and
/// forwards that point to the `+0x74` effect interface, slot `+0xA0`.
///
/// # Original
/// - Ghidra: `FUN_80a57810` at `0x80A57810` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57810_FUN_80a57810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose spark is emitted.
///
/// # Side effects
/// One model query, one matrix read and one six-argument virtual call.
///
/// # Safety
/// The holder, the effect interface and the model resource must be live.
///
/// # Confidence
/// medium - the call shape is literal; `0x8023B200`'s record type is not
/// printed by the export.
pub unsafe fn fn_80a57810(element: usize) {
    let resource = crate::platform::GuestLocal::new( call1(FN_80168400, (element + 4) as u32));
    let node = call2(
        W106_FN_8023B200,
        (resource.as_ptr() as *const u32) as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE_BODY_MODEL) as u32,
    );
    let model = if node == 0 {
        0
    } else {
        platform::read_u32(node as usize + 0xC)
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut point = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        FN_80168180,
        (element + 4) as u32,
        model,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );

    let vtable = platform::read_u32(element + 0x74) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (element + 0x74) as u32,
        crate::platform::rel(W106_STR_SPARK02) as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    );
}

/// Forwards the element's `+0x04` owner to its `+0x14` virtual slot.
///
/// The export prints the indirect jump with no arguments, so the receiver is
/// inferred: `+0x04` holds the object whose first word is the vtable, exactly
/// as in [`fn_80a574c0`] and [`fn_80a57810`].
///
/// # Original
/// - Ghidra: `FUN_80a578b0` at `0x80A578B0` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a578b0_FUN_80a578b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: chain element whose owner is notified.
///
/// # Side effects
/// Whatever the `+0x14` slot does.
///
/// # Safety
/// The owner and its vtable must be live.
///
/// # Confidence
/// low - the jump is literal; the slot's arguments are not printed.
pub unsafe fn fn_80a578b0(element: usize) {
    let vtable = platform::read_u32(element + 4) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (element + 4) as u32,
    );
}

/// Spawn initialiser of `daEnFireSnake_c`.
///
/// Runs the model binders via [`fn_80a57b50`], attaches the `+0x14D0`
/// interface, copies the spawn facing into `+0x348`, seeds six class defaults,
/// builds the `+0x148`/`+0x1EC`/`+0x60C` sub-objects, fills the 41-sample
/// position ring at `+0x638` with the spawn position, places the four chain
/// elements and finally switches to the state record selected by bit 0 of the
/// spawn word (`+0x04`).
///
/// # Original
/// - Ghidra: `FUN_80a578c0` at `0x80A578C0` (648 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a578c0_FUN_80a578c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `daEnFireSnake_c` object (`r3`, `mr r27,r3`).
///
/// # Returns
/// `1`, the value `li r3,1` leaves before `_restgpr_27`; the export prints it
/// as the exit call's argument.
///
/// # Side effects
/// Writes the facing byte, twelve sub-object words, the 0x148-byte ring, all
/// four chain elements, and switches state through the `+0xD4` slot.
///
/// # Safety
/// The actor and every sub-object created by [`fn_80a57220`] must be live.
///
/// # Confidence
/// medium - every store is literal; the receiver of `0x80A57B50` is the
/// incoming `r3`.
pub unsafe fn fn_80a578c0(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A5_7B50u32), || fn_80a57b50(actor));
    call2(
        FN_8016A000,
        (actor + 0x560) as u32,
        (actor + 0x14D0) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).set_facing(call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8);

    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W106_DAT_80B716E0))));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W106_DAT_80B716E4))));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(W106_DAT_80B716E8))));

    call3(
        FN_8008C3E0,
        (actor + 0x148) as u32,
        actor as u32,
        crate::platform::rel(W106_DAT_80B2CF0C) as u32,
    );
    call1(FN_8008C330, (actor + 0x148) as u32);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W106_DAT_80B2CF54) as u32,
        crate::platform::rel(W106_DAT_80B2CF60) as u32,
        crate::platform::rel(W106_DAT_80B2CF6C) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W106_DAT_80B2CFC8))));

    call3(FN_80167B60, (actor + 0x60C) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W106_DAT_80B2CFBC)) as f64,
        (actor + 0x560) as u32,
        (actor + 0x60C) as u32,
    );

    let seed = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFD4));
    let x = read_f32(crate::platform::rel(W106_DAT_80B2CFCC)) + read_f32(W106_DAT_8042BB0C);
    let y = read_f32(crate::platform::rel(W106_DAT_80B2CFD0)) + read_f32(W106_DAT_8042BB08);
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(seed));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(seed));
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(seed));
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(seed));
    crate::game::layouts::DActor::at(actor as usize).set_unk_338(x);
    crate::game::layouts::DActor::at(actor as usize).set_unk_33c(x);
    crate::game::layouts::DActor::at(actor as usize).set_unk_340(y);
    crate::game::layouts::DActor::at(actor as usize).set_unk_344(y);

    // observed: five unrolled blocks of eight position pairs fill
    // +0x638..+0x777, then one final pair at +0x778.
    let px = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    let py = crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits();
    let mut block = 0;
    while block < 5 {
        let mut pair = 0;
        while pair < 8 {
            let offset = block * 0x40 + pair * 8;
            platform::write_u32(actor + 0x638 + offset, px);
            platform::write_u32(actor + 0x63C + offset, py);
            pair += 1;
        }
        block += 1;
    }
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_778(px);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_77c(py);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_76A0u32), || fn_80a576a0(actor + 0x7B8 + index * 0x260, actor, index as i32));
        index += 1;
    }

    let zero = platform::read_u32(crate::platform::rel(W106_DAT_80B2CF08));
    let tail = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFD8));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(tail));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(f32::from_bits(tail));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).set_unk_36d(4);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_1138(0xFFFF_FFFF);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_113c(0xFFFF_FFFF);
    crate::game::layouts::DaEnFireSnake::at(actor as usize).set_unk_1140(0xFFFF_FFFF);

    platform::in_frame(crate::platform::rel(0x80A5_8960u32), || fn_80a58960(actor));

    let vtable = platform::read_u32(actor + crate::game::layouts::DaEnFireSnake::OFFSET_VPTR) as usize;
    let state = if (platform::read_u32(actor + 4) & 1) == 1 {
        crate::platform::rel(W106_DATA_80B71948)
    } else {
        crate::platform::rel(W106_DATA_80B71748)
    };
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        actor as u32,
        state as u32,
    );
    1
}

/// Binds the `fire_snake` model, its head node, three animations and the four
/// chain elements of `daEnFireSnake_c`.
///
/// Resets the `+0x524` render block, loads `g3d/fire_snake.brres`, binds the
/// `fire_snake_head` node (size `0x237`), the `R_jump_st` animation pair, the
/// second head node and the `0x80B468C4` animation, links them through
/// `0x80166BD0`, applies the `0x80B2CF08` blend twice, binds all four elements
/// and finally refreshes the `+0x540` interface.
///
/// # Original
/// - Ghidra: `FUN_80a57b50` at `0x80A57B50` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57b50_FUN_80a57b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance being bound.
///
/// # Side effects
/// Opens the archive, writes `+0x55C`, `+0x560`, `+0x5A0`, `+0x5D8`,
/// `+0x5DC`, `+0x608` and `+0x60C`, and binds four elements.
///
/// # Safety
/// The render block and every holder must be initialised; the archive and the
/// named nodes must exist in the resource manager.
///
/// # Confidence
/// high - the names, the sizes and the bind order are literal.
pub unsafe fn fn_80a57b50(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W106_DAT_80377C48 as usize),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        (platform::read_u32(W106_DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE) as u32,
        (crate::platform::rel(W106_STR_FIRE_SNAKE_BRRES) + 2) as u32,
    );
    platform::write_u32(actor + 0x55C, resource);

    let head = call2(
        FN_80239E30,
        (actor + 0x55C) as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE_HEAD) as u32,
    );
    call6(
        FN_80169D90,
        (actor + 0x560) as u32,
        head,
        (actor + 0x524) as u32,
        0x237,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x560) as u32);

    let jump = call2(
        FN_8023A0B0,
        (actor + 0x55C) as u32,
        crate::platform::rel(W106_STR_R_JUMP_ST) as u32,
    );
    call5(
        FN_801650D0,
        (actor + 0x5A0) as u32,
        head,
        jump,
        (actor + 0x524) as u32,
        0,
    );

    let head_node = call2(
        FN_8023A270,
        (actor + 0x55C) as u32,
        crate::platform::rel(W106_STR_FIRE_SNAKE_HEAD) as u32,
    );
    platform::write_u32(actor + 0x608, head_node);
    call6(
        FN_80167420,
        (actor + 0x60C) as u32,
        head,
        head_node,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let idle = call2(
        FN_8023A200,
        (actor + 0x55C) as u32,
        crate::platform::rel(W106_STR_80B468C4) as u32,
    );
    platform::write_u32(actor + 0x5D8, idle);
    call6(
        FN_80166830,
        (actor + 0x5DC) as u32,
        head,
        idle,
        (actor + 0x524) as u32,
        0,
        1,
    );

    call5(
        FN_80166BD0,
        (actor + 0x5DC) as u32,
        (actor + 0x560) as u32,
        (actor + 0x5D8) as u32,
        0,
        1,
    );

    let vtable = platform::read_u32(actor + 0x560) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x560) as u32,
        (actor + 0x5DC) as u32,
    );
    let blend = read_f32(crate::platform::rel(W106_DAT_80B2CF08)) as f64;
    call3_f64(FN_80166EF0, blend, (actor + 0x5DC) as u32, 0);
    call3_f64(FN_80166F10, blend, (actor + 0x5DC) as u32, 0);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_75C0u32), || fn_80a575c0(actor + 0x7B8 + index * 0x260, actor + 0x524));
        index += 1;
    }

    call1(FN_800690E0, (actor + 0x524) as u32);
    fn_80a57d30(actor, actor + 0x540);
}

/// Dispatches the `+0x79C` interface slot `+0x08` with `(this, arg, 2)`.
///
/// # Original
/// - Ghidra: `FUN_80a57d30` at `0x80A57D30` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57d30_FUN_80a57d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
/// - `arg`: opaque word forwarded unchanged.
///
/// # Side effects
/// Whatever the interface slot does.
///
/// # Safety
/// The interface at `+0x79C` and its vtable must be live.
///
/// # Confidence
/// medium - the three arguments are printed; the callee is only an address.
pub unsafe fn fn_80a57d30(actor: usize, arg: usize) {
    let vtable = platform::read_u32(actor + 0x79C) as usize;
    call3(
        platform::read_u32(vtable + 8) as usize,
        (actor + 0x79C) as u32,
        arg as u32,
        2,
    );
}

/// Rebuilds the actor matrix and every element matrix in one step.
///
/// # Original
/// - Ghidra: `FUN_80a57f60` at `0x80A57F60` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57f60_FUN_80a57f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Everything [`fn_80a57fa0`] and [`fn_80a580b0`] do.
///
/// # Safety
/// The actor and its holders must be live.
///
/// # Confidence
/// medium - both calls are literal; the export drops the argument on the
/// first one, which is restored from `r3`.
pub unsafe fn fn_80a57f60(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A5_7FA0u32), || fn_80a57fa0(actor));
    platform::in_frame(crate::platform::rel(0x80A5_80B0u32), || fn_80a580b0(actor));
}

/// Builds the actor matrix and rebuilds the four element matrices.
///
/// Copies the `+0xAC` position, rotates it with the three `+0x100` angles,
/// builds the matrix at `+0x7C`, writes the three angles back with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, commits the matrix into the
/// `+0x560` holder and walks the four elements.
///
/// # Original
/// - Ghidra: `FUN_80a57fa0` at `0x80A57FA0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a57fa0_FUN_80a57fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the `+0x560` holder transform.
///
/// # Safety
/// The holder and each element must be initialised.
///
/// # Confidence
/// medium - the call order is literal; the export passes the angle triple by
/// address, so the values are kept in a local buffer.
pub unsafe fn fn_80a57fa0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16;
    angles[1] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;
    angles[2] = crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16;

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        FN_801C0BD0,
        read_f32(position.as_ptr() as usize) as f64,
        read_f32(position.as_ptr() as usize + 4) as f64,
        read_f32(position.as_ptr() as usize + 8) as f64,
        (actor + 0x7C) as u32,
    );

    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        (angles.as_ptr().add(1) as *const u16) as u32,
    );
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        (angles.as_ptr().add(0) as *const u16) as u32,
    );
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        (angles.as_ptr().add(2) as *const u16) as u32,
    );

    call2(FN_8016A170, (actor + 0x560) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x560) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x560) as u32, 0);

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_7780u32), || fn_80a57780(actor + 0x7B8 + index * 0x260));
        index += 1;
    }
}

/// Emits the `Wm_en_firesnkspark01` effect and the per-element sparks.
///
/// Reads the `skl_root` node matrix of the `+0x560` holder, converts it into a
/// 16-byte point, queries the `+0x394` interface for the `0x80B71848` flag and
/// forwards the point plus a three-word colour block to the `+0x13A8` effect
/// interface. Then emits one spark per chain element.
///
/// # Original
/// - Ghidra: `FUN_80a580b0` at `0x80A580B0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a580b0_FUN_80a580b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Two virtual queries and five effect spawns.
///
/// # Safety
/// The interface at `+0x394`, the effect interface at `+0x13A8` and every
/// chain element must be live.
///
/// # Confidence
/// medium - the call shapes and strings are literal; the meaning of the
/// `0x80B71848` flag is not printed. Both branches write the same colour
/// words, so the test is kept only to preserve the query.
pub unsafe fn fn_80a580b0(actor: usize) {
    let resource = crate::platform::GuestLocal::new( call1(FN_80168400, (actor + 0x560) as u32));
    let node = call2(
        W106_FN_8023B200,
        (resource.as_ptr() as *const u32) as u32,
        crate::platform::rel(W106_STR_SKL_ROOT) as u32,
    );
    let root = if node == 0 {
        0
    } else {
        platform::read_u32(node as usize + 0xC)
    };

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut point = crate::platform::GuestLocal::new( [0u8; 16]);
    call3(
        FN_80168180,
        (actor + 0x560) as u32,
        root,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_ptr() as u32,
        point.as_mut_ptr() as u32,
    );

    let mut colour = crate::platform::GuestLocal::new( [0u32; 3]);
    colour[0] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));
    colour[1] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));
    colour[2] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));

    let queried = call1(
        platform::read_u32(platform::read_u32(actor + 0x394) as usize + 0x28) as usize,
        (actor + 0x394) as u32,
    ) as usize;
    let flag = call2(
        platform::read_u32(platform::read_u32(queried) as usize + 0x14) as usize,
        queried as u32,
        crate::platform::rel(W106_DAT_80B71848) as u32,
    );
    if flag != 0 {
        // observed: the export rewrites the same three colour words here.
        colour[0] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));
        colour[1] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));
        colour[2] = platform::read_u32(crate::platform::rel(W106_DAT_80B2CFBC));
    }

    let vtable = platform::read_u32(actor + 0x13A8) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        (actor + 0x13A8) as u32,
        crate::platform::rel(W106_STR_SPARK01) as u32,
        0,
        point.as_ptr() as u32,
        0,
        colour.as_ptr() as u32,
    );

    let mut index = 0;
    while index < 4 {
        platform::in_frame(crate::platform::rel(0x80A5_7810u32), || fn_80a57810(actor + 0x7B8 + index * 0x260));
        index += 1;
    }
}

/// Steps the head bob and pushes the `+0x79C` interface.
///
/// Derives the rise from the `+0xE0` rate, clamps the scaled value against
/// `0x80B2CFE4 * 0x80B716E4`, writes the `+0x7A0..+0x7AC` sample and updates
/// the interface.
///
/// # Original
/// - Ghidra: `FUN_80a581e0` at `0x80A581E0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a581e0_FUN_80a581e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes `+0x7A0`, `+0x7A4`, `+0x7A8`, `+0x7AC` and calls the `+0x0C` slot
/// of the `+0x79C` interface.
///
/// # Safety
/// The interface at `+0x79C` must be live.
///
/// # Confidence
/// medium - the arithmetic is literal; the slot's arguments are not printed.
pub unsafe fn fn_80a581e0(actor: usize) {
    let rate = read_f32(actor + 0xE0);
    let rise = read_f32(crate::platform::rel(W106_DAT_80B2CFDC)) * rate;
    let base = read_f32(crate::platform::rel(W106_DAT_80B716E4));
    let mut scale = base + read_f32(crate::platform::rel(W106_DAT_80B2CFE0)) * (rate - base);
    let floor = read_f32(crate::platform::rel(W106_DAT_80B2CFE4)) * base;
    if scale < floor {
        scale = floor;
    }
    scale *= read_f32(crate::platform::rel(W106_DAT_80B2CF9C));

    platform::write_u32(actor + 0x7A0, platform::read_u32(actor + 0xAC));
    write_f32(actor + 0x7A4, read_f32(actor + 0xB0) + rise);
    platform::write_u32(actor + 0x7A8, platform::read_u32(actor + 0xB4));
    write_f32(actor + 0x7AC, scale);

    let vtable = platform::read_u32(actor + 0x79C) as usize;
    call1(
        platform::read_u32(vtable + 0xC) as usize,
        (actor + 0x79C) as u32,
    );
}

/// Resets the head holder and the four element holders.
///
/// # Original
/// - Ghidra: `FUN_80a58290` at `0x80A58290` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58290_FUN_80a58290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Five virtual `+0x14` calls.
///
/// # Safety
/// Every holder and its vtable must be live.
///
/// # Confidence
/// medium - the loop bound and both offsets are literal; the slot's receiver
/// is inferred.
pub unsafe fn fn_80a58290(actor: usize) {
    let vtable = platform::read_u32(actor + 0x60C) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x60C) as u32,
    );

    let mut index = 0;
    while index < 4 {
        let element = actor + 0x7B8 + index * 0x260;
        let element_vtable = platform::read_u32(element + 0x48) as usize;
        call1(
            platform::read_u32(element_vtable + 0x14) as usize,
            (element + 0x48) as u32,
        );
        index += 1;
    }
}

/// Releases the `+0x148` block and the four element blocks.
///
/// # Original
/// - Ghidra: `FUN_80a58300` at `0x80A58300` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58300_FUN_80a58300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Five `0x8008C380` releases.
///
/// # Safety
/// Each block must be a constructed `0x8008C2C0`-family object.
///
/// # Confidence
/// high - the offsets and the loop bound are literal.
pub unsafe fn fn_80a58300(actor: usize) {
    call1(FN_8008C380, (actor + 0x148) as u32);
    let mut index = 0;
    while index < 4 {
        call1(
            FN_8008C380,
            (actor + 0x7B8 + index * 0x260 + 0x1AC) as u32,
        );
        index += 1;
    }
}

/// Shifts the 41-sample position ring at `+0x638..+0x77C` by one sample.
///
/// The export copies five `0x40`-byte blocks in descending word order; that is
/// exactly a 0x140-byte downward copy, after which the newest x/y pair is
/// written at `+0x638`/`+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_80a58360` at `0x80A58360` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58360_FUN_80a58360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Rewrites `+0x638..+0x77F`.
///
/// # Safety
/// The ring must be writable and the position readable.
///
/// # Confidence
/// high - the five-block shape reduces exactly to the descending 0x140-byte
/// copy implemented here.
pub unsafe fn fn_80a58360(actor: usize) {
    let mut offset = 0x140usize;
    while offset > 0 {
        offset -= 4;
        let src = actor + 0x638 + offset;
        let dst = actor + 0x640 + offset;
        platform::write_u32(dst, platform::read_u32(src));
    }
    platform::write_u32(actor + 0x638, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x63C, platform::read_u32(actor + 0xB0));
}

/// Copies the ring samples into the four chain elements.
///
/// For each of the two element pairs, the sample at ring slot `2i+1` seeds the
/// element's `+0x1A0` position and the sample at `2i+2` seeds the second node
/// at `+0x400`; when `+0x390` is clear the deltas against the owners at
/// `+0x25C`/`+0x4BC` are recomputed.
///
/// # Original
/// - Ghidra: `FUN_80a58410` at `0x80A58410` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58410_FUN_80a58410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Side effects
/// Writes `+0x1A0`/`+0x1A4`, `+0x400`/`+0x404` and, conditionally,
/// `+0x1C8`/`+0x1CC` and `+0x428`/`+0x42C` of both elements.
///
/// # Safety
/// The ring, the four elements and the owner pointers must be live.
///
/// # Confidence
/// high - the two unrolled pairs and every offset are literal.
pub unsafe fn fn_80a58410(actor: usize) {
    let mut pair = 0;
    while pair < 2 {
        let element = actor + 0x7B8 + pair * 0x4C0;

        let first = actor + (pair * 2 + 1) * 0x40;
        platform::write_u32(element + 0x1A0, platform::read_u32(first + 0x638));
        platform::write_u32(element + 0x1A4, platform::read_u32(first + 0x63C));
        if platform::read_u8(actor + 0x390) == 0 {
            let owner = platform::read_u32(element + 0x25C) as usize;
            write_f32(
                element + 0x1C8,
                read_f32(element + 0x1A0) - read_f32(owner + 0xAC),
            );
            write_f32(
                element + 0x1CC,
                read_f32(element + 0x1A4) - read_f32(owner + 0xB0),
            );
        }

        let second = actor + (pair * 2 + 2) * 0x40;
        platform::write_u32(element + 0x400, platform::read_u32(second + 0x638));
        platform::write_u32(element + 0x404, platform::read_u32(second + 0x63C));
        if platform::read_u8(actor + 0x390) == 0 {
            let owner = platform::read_u32(element + 0x4BC) as usize;
            write_f32(
                element + 0x428,
                read_f32(element + 0x400) - read_f32(owner + 0xAC),
            );
            write_f32(
                element + 0x42C,
                read_f32(element + 0x404) - read_f32(owner + 0xB0),
            );
        }

        pair += 1;
    }
}

/// Seeds the `+0x1154` countdown from the `0x800B2EE0(2)` timer plus three.
///
/// # Original
/// - Ghidra: `FUN_80a58960` at `0x80A58960` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58960_FUN_80a58960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` instance.
///
/// # Returns
/// Nothing; the value is stored.
///
/// # Side effects
/// Writes `+0x1154`.
///
/// # Safety
/// The actor must be live and the timer helper callable.
///
/// # Confidence
/// high - the single call, the constant and the store are literal.
pub unsafe fn fn_80a58960(actor: usize) {
    let timer = call1(FN_800B2EE0, 2) as i32;
    platform::write_i32(actor + 0x1154, timer + 3);
}

/// Reports whether the `0x800B2EE0(3)` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_80a585d0` at `0x80A585D0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a585d0_FUN_80a585d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_actor`: unused in the export; the timer id is the literal `3`.
///
/// # Returns
/// `true` when the timer value is zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// The timer helper must be callable.
///
/// # Confidence
/// high - the single call and the `== 0` test are literal.
pub unsafe fn fn_80a585d0(_actor: usize) -> bool {
    call1(FN_800B2EE0, 3) == 0
}

/// Writes the four-word scale/velocity quad at `+0x164..+0x170`.
///
/// `+0x168` and `+0x170` become `6.0 * +0xE0`, `+0x16C` becomes
/// `4.0 * +0xDC`, and `+0x164` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a58610` at `0x80A58610` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58610_FUN_80a58610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Writes `+0x164`, `+0x168`, `+0x16C` and `+0x170`.
///
/// # Safety
/// The four words must be writable.
///
/// # Confidence
/// high - the two products and the four stores are literal.
pub unsafe fn fn_80a58610(actor: usize) {
    let y = read_f32(crate::platform::rel(W127_DAT_80B2CFF4)) * read_f32(actor + 0xE0);
    let z = read_f32(crate::platform::rel(W127_DAT_80B2CFDC)) * read_f32(actor + 0xDC);

    platform::write_u32(actor + 0x164, platform::read_u32(crate::platform::rel(W127_DAT_80B2CF08)));
    write_f32(actor + 0x168, y);
    write_f32(actor + 0x16C, z);
    write_f32(actor + 0x170, y);
}

/// Enters the fire-snake ice state: emits the ice effects, plays sound
/// `0x1B7`, sets `+0x390` and tells the actor to release.
///
/// # Original
/// - Ghidra: `FUN_80a58800` at `0x80A58800` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58800_FUN_80a58800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Spawns the ice-hit effects, plays a sound, writes `+0x390` and calls
/// `0x80064D10(actor, 1)`.
///
/// # Safety
/// The actor, its effect holders and the sound manager must be valid.
///
/// # Confidence
/// high - the effect binder call, the sound id and both stores are literal.
pub unsafe fn fn_80a58800(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A5_8870u32), || fn_80a58870(actor));

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x1B7,
        position.as_ptr() as u32,
        0,
    );
    crate::game::layouts::DActor::at(actor as usize).set_unk_390(true);
    call2(FN_80064D10, actor as u32, 1);
}

/// Emits the head and body ice-hit effects of `daEnFireSnake_c`.
///
/// Two head effects are raised at `+0xAC` through the holder at `+0x1158`,
/// then the four `0x260`-byte body elements at `+0x7B8` each raise the
/// `icehit_b`/`icehitsmk_b` pair at element `+0x1A0`.
///
/// # Original
/// - Ghidra: `FUN_80a58870` at `0x80A58870` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a58870_FUN_80a58870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnFireSnake_c` actor.
///
/// # Side effects
/// Spawns ten effects in total (two head, eight body).
///
/// # Safety
/// The `+0x1158` holder and the four body elements must be live.
///
/// # Confidence
/// high - the holder slot, the four-iteration loop and every name are literal.
pub unsafe fn fn_80a58870(actor: usize) {
    let holder = actor + 0x1158;
    let vtable = platform::read_u32(holder) as usize;
    let emit = platform::read_u32(vtable + 0xA0) as usize;
    call6(
        emit,
        holder as u32,
        crate::platform::rel(W127_STR_WM_EN_FIRESNK_ICEHIT_H) as u32,
        0,
        (actor + 0xAC) as u32,
        0,
        0,
    );
    call6(
        emit,
        holder as u32,
        crate::platform::rel(W127_STR_WM_EN_FIRESNK_ICEHITSMK_H) as u32,
        0,
        (actor + 0xAC) as u32,
        0,
        0,
    );

    let mut element = actor + 0x7B8;
    let mut index = 0;
    while index < 4 {
        call5(
            FN_8016C890,
            crate::platform::rel(W127_STR_WM_EN_FIRESNK_ICEHIT_B) as u32,
            0,
            (element + 0x1A0) as u32,
            0,
            0,
        );
        call5(
            FN_8016C890,
            crate::platform::rel(W127_STR_WM_EN_FIRESNK_ICEHITSMK_B) as u32,
            0,
            (element + 0x1A0) as u32,
            0,
            0,
        );
        element += 0x260;
        index += 1;
    }
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5b180` at `0x80A5B180` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b180_FUN_80a5b180.c`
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
pub unsafe fn fn_80a5b180(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a5b1b0` at `0x80A5B1B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5b1b0_FUN_80a5b1b0.c`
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
pub unsafe fn fn_80a5b1b0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 129c.2 `0x80A5AEF0` constant producer ----------------------------------

/// Returns the `0x80357BF4` class descriptor word.
///
/// # Original
/// - Ghidra: `FUN_80a5aef0` at `0x80A5AEF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a5aef0_FUN_80a5aef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The literal pointer `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only materialises an immediate.
///
/// # Confidence
/// high - `lis 0x8035` + `addi 0x7BF4` are the only two instructions.
pub unsafe fn fn_80a5aef0() -> u32 {
    0x8035_7BF4
}

// --- 129c.3 `0x80A589A0` four-player distance test --------------------------

/// Reports whether any player is closer than `96.0` on the x axis.
///
/// The four-player loop skips null slots and stops on the first
/// `|player.x - this.x| < 96.0`; it returns `0` when every slot is null or
/// farther away.
///
/// # Original
/// - Ghidra: `FUN_80a589a0` at `0x80A589A0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a589a0_FUN_80a589a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0xAC` x is the reference.
///
/// # Returns
/// `1` when a player is within the `96.0` band, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8005F900` and the player actors must be live.
///
/// # Confidence
/// high - the loop bound, the `96.0` word and the strict comparison are
/// literal; this resolves the "GQR-damaged" note in `fn_80a59230`.
pub unsafe fn fn_80a589a0(this: usize) -> u32 {
    let limit = read_f32(crate::platform::rel(0x80B2_CFCC));
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    for i in 0..4 {
        let player = call1(0x8005_F900, i as u32) as usize;
        if player != 0 && (read_f32(player + 0xAC) - x).abs() < limit {
            return 1;
        }
    }
    0
}

// --- 129c.5 `0x80A584E0` `+0x780` facing step -------------------------------

/// Turns the actor's `+0x780` facing pair toward the target from
/// `0x80064740`.
///
/// The target vector is either the returned point or `(0,0)` when the query
/// fails. Its `atan2(y, x)` becomes the angle, and the halo writes
/// `+0x782 = (s16)(4544.0*cos)` and `+0x780 = (s16)(-4544.0*sin)`; `+0x784`
/// is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a584e0` at `0x80A584E0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a584e0_FUN_80a584e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose three facing words at `+0x780..0x784` are set.
///
/// # Side effects
/// Writes the three facing words.
///
/// # Safety
/// `0x80064740` and `0x801611C0` must be live.
///
/// # Confidence
/// medium - the call order and both scaled stores are literal; the
/// `4544.0` radius is a read value whose role is inferred from the
/// `+0x780` pair.
pub unsafe fn fn_80a584e0(this: usize) {
    let mut target = crate::platform::GuestLocal::new( [0u32; 2]);
    let found = call2(0x8006_4740, this as u32, target.as_mut_ptr() as u32);
    if found == 0 {
        let zero = read_f32(crate::platform::rel(0x80B2_CF08));
        write_f32(target.as_mut_ptr() as usize, zero);
        write_f32(target.as_mut_ptr() as usize + 4, zero);
    }

    let yaw = call2_f64_f64(
        FN_801611C0,
        f32::from_bits(target[1]) as f64,
        f32::from_bits(target[0]) as f64,
    ) as i16;
    let phase = (yaw as u16) as f32 * read_f32(crate::platform::rel(0x80B2_CFE8));
    let sine = w147_sin16(phase);
    let cosine = w147_cos16(phase);

    crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_784(0);
    crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_782((read_f32(crate::platform::rel(0x80B2_CFEC)) * cosine) as i32 as i16 as u16);
    crate::game::layouts::DaEnFireSnake::at(this as usize).set_unk_780((read_f32(crate::platform::rel(0x80B2_CFF0)) * sine) as i32 as i16 as u16);
}
