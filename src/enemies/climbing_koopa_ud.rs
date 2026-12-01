//! `daEnNetNokoUD_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Advances the `+0x548` holder and switches to the `0x80B762F0` state once the
/// animation at `+0x588` ended.
///
/// # Original
/// - Ghidra: `FUN_80acecb0` at `0x80ACECB0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acecb0_FUN_80acecb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Advances the model holder and may call the state switch `vtable[0xD4]`.
///
/// # Safety
/// `this` must be live with `+0x548` and `+0x588` bound.
///
/// # Confidence
/// high - both calls and the state pointer are literal.
pub unsafe fn fn_80acecb0(this: usize) {
    let holder = this + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    if call1(EN114_FN_80169020, (this + 0x588) as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN114_STATE_80B762F0) as u32,
        );
    }
}

/// Side-flip step of the `net_walk1` actor.
///
/// # Original
/// - Ghidra: `FUN_80acea40` at `0x80ACEA40` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acea40_FUN_80acea40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348`/`+0x5F8` are the two side bytes, `+0x5BC` a
///   mode byte, `+0xEC` the lateral speed, `+0x1EC` the ground probe.
///
/// # Side effects
/// Always refreshes the `+0x548` sub-object and runs `0x8006CD40`. On a ground
/// hit it flips the side and negates `+0xEC`; otherwise it tests the built-in
/// name record and may dispatch the `+0xD4` state slot.
///
/// # Safety
/// The `+0x548` sub-object, the ground probe and the state dispatcher must be
/// live.
///
/// # Confidence
/// medium - every branch, store and call is literal; the two `0x80B76250`
/// records live in BSS and are filled elsewhere, and the `0x80035BB0` name test
/// is only known from its `-1` sentinel.
pub unsafe fn fn_80acea40(this: usize) {
    w131_vt(this + 0x548, 0x1C);
    let _ = call1(W134_FN_8006CD40, this as u32);

    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if call2(W134_FN_8006EF40, (this + 0x1EC) as u32, 0) != 0 {
            // observed: `d008000`-style flip - the speed, the height and both
            // side bytes change together.
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
            crate::game::layouts::DActor::at(this as usize).set_facing(1);
            platform::write_u8(this + 0x5F8, 1);
            platform::write_u8(this + 0x5BC, platform::read_u32(crate::platform::rel(W134_DAT_80B30784)) as u8);
        } else if call2(W134_FN_80035BB0, this as u32, crate::platform::rel(W134_BSS_80B76250)) == 0xFFFF_FFFF {
            let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(W134_TOKEN_80B762B0));
        }
    } else if call2(W134_FN_80035BB0, this as u32, crate::platform::rel(W134_BSS_80B76258)) == 0xFFFF_FFFF {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
        crate::game::layouts::DActor::at(this as usize).set_facing(0);
        platform::write_u8(this + 0x5F8, 0);
        platform::write_u8(this + 0x5BC, platform::read_u32(crate::platform::rel(W134_DAT_80B30780)) as u8);
    }
}

/// Starts the `net_turn_st` phase of the learner actor.
///
/// # Original
/// - Ghidra: `FUN_80aceb70` at `0x80ACEB70` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aceb70_FUN_80aceb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` is the state sub-object (slot `+0x2C` returns
///   the record whose slot `+0x14` is the name test).
///
/// # Side effects
/// Only when the three record probes all fail: binds `net_turn_st`, zeroes
/// `+0xE8`, flips both side bytes, copies `y` into `+0x5F4` and writes the
/// per-side byte into `+0x1E7`/`+0x2D1`.
///
/// # Safety
/// The state sub-object and the record vtables must be live.
///
/// # Confidence
/// high - the three `+0x14` name probes, the `net_turn_st` bind, the two `xori`
/// flips and the byte-table copy are literal.
pub unsafe fn fn_80aceb70(this: usize) {
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W134_TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(W134_TOKEN_80B7632C)) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(W134_TOKEN_80B76270)) == 0 {
        return;
    }

    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(W134_DAT_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(W134_STR_NET_TURN_ST),
        1,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let other = platform::read_u8(this + 0x391);
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let flag = platform::read_u8(W134_TABLE_8042BB18 + (other ^ 1) as usize);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W134_DAT_80B307A8)));
    crate::game::layouts::DActor::at(this as usize).set_facing(side ^ 1);
    platform::write_u8(this + 0x391, other ^ 1);
    write_f32(this + 0x5F4, y);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(flag);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(flag);
}

/// Ends the turn with the `net_turn_ed` phase and restores the walk rate.
///
/// # Original
/// - Ghidra: `FUN_80aced20` at `0x80ACED20` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aced20_FUN_80aced20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` is the state sub-object, `+0x588` the clip
///   holder, `+0xEC` the lateral speed.
///
/// # Side effects
/// Only when the three record probes all fail: binds `net_turn_ed`, writes
/// `2.2` to `+0xEC` and sets the clip rate to `0.0`.
///
/// # Safety
/// The state sub-object and the clip holder must be live.
///
/// # Confidence
/// high - the three probes, the bind, the `2.2` store and the `0.0` rate are
/// literal.
pub unsafe fn fn_80aced20(this: usize) {
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W134_TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(W134_TOKEN_80B7632C)) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(W134_TOKEN_80B762B0)) == 0 {
        return;
    }

    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(W134_DAT_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(W134_STR_NET_TURN_ED),
        1,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W134_DAT_80B30790)));
    let _ = call2_f64(
        W134_FN_801680E0,
        read_f32(crate::platform::rel(W134_DAT_80B307A8)) as f64,
        (this + 0x588) as u32,
    );
}

// --- 127b.9 `0x80ACE900` learner walk-start selector ------------------------

/// Binds the `net_walk1` pointer table and seeds the walk height and facing.
///
/// The two probes must first reject `0x8035418C` and `0x80B7632C`; then the
/// body calls `0x80ACE690` with rate `0.0`, the `0x80B6AB9C` pointer table and
/// the word from `0x80B30780 + side*4`. `+0x5F0 == 1` selects the `0x8042B538`
/// entry into `+0xEC`, otherwise `0x8042B530`. The slot byte `+0x391` indexes
/// the direction table into `+0x1E7` and the height table into `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80ace900` at `0x80ACE900` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace900_FUN_80ace900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x391` the slot,
///   `+0x5F0` the variant word.
///
/// # Side effects
/// Binds the clip through `0x80ACE690`, writes `+0xEC`, `+0x1E7` and `+0xB4`.
///
/// # Safety
/// The state sub-object, record vtables and clip holder must be live.
///
/// # Confidence
/// high - the two probes, the pointer-table call, both facing arms and the two
/// tables are literal; the export's `s_net_walk1_80b5ab9c` name is stale, the
/// staged pointer is `0x80B6AB9C`.
pub unsafe fn fn_80ace900(this: usize) {
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, W134_TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + 0x394, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(W134_TOKEN_80B7632C)) != 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let table_word = platform::read_u32(crate::platform::rel(W134_DAT_80B30780) + side * 4);
    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(W134_DAT_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(W145_PTR_80B6AB9C),
        table_word,
    );

    if platform::read_u32(this + 0x5F0) == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(W145_TABLE_8042B538 + side * 4));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(W145_TABLE_8042B530 + side * 4));
    }

    let other = platform::read_u8(this + 0x391) as usize;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(platform::read_u8(W134_TABLE_8042BB18 + other));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(W134_TABLE_8042BB20 + other * 4));
}

// --- 127b.11 `0x80ACEE40` learner turn/landing step -------------------------

/// Steps the learner's turn angle and snaps it to the landing height.
///
/// The `+0x548` holder's `+0x1C` slot advances first. The per-facing step
/// `s16[0x8042C1A8 + facing*2] * byte[0x8042C1A0 + slot]` is added to `+0x102`
/// only while it differs from `s16[0x8042B540 + slot*2]`; for variant `+0x5F0
/// == 1` the step doubles, and reaching `0x4000`/`-0x4000` writes the slot
/// height from `0x8042BB20`. After the two base steps, a y below `+0x5F4`
/// restores the height, the angle and the clip rate (`2.0` or `1.5`) and
/// switches to the `0x80B76270` token when the animation reports a change.
///
/// # Original
/// - Ghidra: `FUN_80acee40` at `0x80ACEE40` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acee40_FUN_80acee40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x102` the `s16` turn angle, `+0x348` the
///   facing, `+0x391` the slot, `+0x5F0` the variant word.
///
/// # Side effects
/// Writes `+0x102`, `+0xB4`, `+0xB0`, the `+0x588` clip rate and the state
/// through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, the `+0x588` clip holder and the vtable must be live.
///
/// # Confidence
/// high - both `lhax` tables, the doubled-step arm, the `0x4000` boundary pair
/// and the landing block are literal in the raw stream.
pub unsafe fn fn_80acee40(this: usize) {
    let holder = this + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let slot = platform::read_u8(this + 0x391) as usize;
    let mut step = read_i16(W145_TABLE_8042C1A8 + facing * 2) as i32
        * platform::read_u8(W145_TABLE_8042C1A0 + slot) as i8 as i32;

    let limit = read_i16(W145_TABLE_8042B540 + slot * 2) as i32;
    if crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32 != limit {
        if platform::read_u32(this + 0x5F0) == 1 {
            step = ((step as u32).wrapping_shl(1) as u16 as i16) as i32;
        }
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32).wrapping_add(step);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
        let angle = angle as i16 as i32;
        if angle == 0x4000 || angle == -0x4000 {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(W134_TABLE_8042BB20 + slot * 4));
        }
    }

    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);

    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() < read_f32(this + 0x5F4) {
        if platform::read_u32(this + 0x5F0) == 1 {
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(W145_F32_80B3078C)) as f64,
                (this + 0x588) as u32,
            );
        } else {
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(W145_F32_80B30788)) as f64,
                (this + 0x588) as u32,
            );
        }
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(this + 0x5F4));
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((read_i16(W145_TABLE_8042B540 + slot * 2) as u16) as i16);
        if call1(FN_80169020, (this + 0x588) as u32) != 0 {
            w141_vcall(this as u32, 0xD4, crate::platform::rel(W134_TOKEN_80B76270));
        }
    }
}
