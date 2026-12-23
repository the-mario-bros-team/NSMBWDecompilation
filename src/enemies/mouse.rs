//! `daEnMouse_c`: 35 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the first clip with the per-side speed seed.
///
/// # Original
/// - Ghidra: `FUN_80acc4b0` at `0x80ACC4B0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc4b0_FUN_80acc4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `0` through [`fn_80acadd0`] and writes `+0xE8`.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - the clip index, both blend constants and the per-side table are
/// literal.
pub unsafe fn da_en_mouse_initialize_state_walk(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_ADD0u32), || fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        0,
        0,
    ));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN114_DAT_80B30720) + side * 4)));
}

/// Enters the second clip and seeds `+0xE8` with the per-side walk speed.
///
/// # Original
/// - Ghidra: `FUN_80accb80` at `0x80ACCB80` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accb80_FUN_80accb80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `1` through [`fn_80acadd0`] and writes `+0xE8` with the sign of
/// the side byte.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - the clip index and the sign flip are literal.
pub unsafe fn da_en_mouse_initialize_state_panic_run(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_ADD0u32), || fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        1,
        0,
    ));
    let speed = read_f32(crate::platform::rel(EN114_DAT_80B30698));
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
    }
}

/// Enters the second clip, re-seeds the speed and flips the side byte.
///
/// # Original
/// - Ghidra: `FUN_80accdb0` at `0x80ACCDB0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accdb0_FUN_80accdb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse-family actor.
///
/// # Side effects
/// Binds clip `1`, writes `+0xE8` and toggles `+0x348`.
///
/// # Safety
/// `this` must be live with the three holders bound.
///
/// # Confidence
/// high - every store is literal.
pub unsafe fn da_en_mouse_initialize_state_panic_turn(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AC_ADD0u32), || fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        1,
        0,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN114_DAT_80B306B0))));
    crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
}

/// Huhu per-frame step with the direction sound.
///
/// # Original
/// - Ghidra: `FUN_80acc520` at `0x80ACC520` (492 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acc520_FUN_80acc520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Huhu actor; `+0xAC` is the position x, `+0x102` the swing
///   angle, `+0x348` the direction byte, `+0x5D0` the swing table, `+0x5D4` an
///   animation counter and `+0x548` the model holder.
///
/// # Side effects
/// Requests sound `0x1E7` at the actor position, writes the swing entry,
/// clamps the x floor to 264 while the frame runs and restores the original
/// value afterwards, and raises one of the three state tokens based on the
/// sibling predicates.
///
/// # Safety
/// The sound manager at `0x80429D5C`, the `+0x548` vtable and the `+0x1EC`
/// object must be live.
///
/// # Confidence
/// high - the clamp/restore pair, the counter arm and all three token branches
/// are literal.
pub unsafe fn da_en_mouse_execute_state_walk(this: usize) {
    let id = platform::read_u32(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(W130_FN_8006A4B0, record.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call6(
        W130_FN_80198870,
        platform::read_u32(W130_PTR_80429D5C),
        0x1E7,
        id,
        record.as_ptr() as u32,
        1,
        0,
    );

    let vtable = crate::game::layouts::DaEnMouse::at(this as usize).unk_548() as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x548) as u32);
    call1(W130_FN_8006CDE0, this as u32);
    call1(W130_FN_800955F0, this as u32);

    // 0x80ACC5B4: the swing entry selected by the direction byte.
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(this + 0x5D0 + 2 * index)) as i16);
    let mut clamped = false;
    if x <= read_f32(crate::platform::rel(W130_DAT_80B30728)) {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(crate::platform::rel(W130_DAT_80B30728)));
        clamped = true;
    }

    call1(W130_FN_80096F60, this as u32);
    let flag = call1(W130_FN_80070CB0, (this + 0x1EC) as u32);
    call2(crate::platform::rel(W130_FN_80ACAE70), this as u32, flag);
    if flag != 0 {
        let counter = crate::game::layouts::DaEnMouse::at(this as usize).unk_5d4();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W130_DAT_80B306B0)));
        if counter != 0xFFFF {
            crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d4(counter + 1);
        }
    }
    call2(
        W130_FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(W130_FN_80097050, this as u32);
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    }

    call1(crate::platform::rel(W130_FN_80ACB200), this as u32);
    call1(crate::platform::rel(W130_FN_80ACB330), this as u32);
    let mut side = crate::platform::GuestLocal::new( [0u32; 1]);
    if call2(crate::platform::rel(W130_FN_80ACB280), this as u32, side.as_mut_ptr() as u32) != 0 {
        if crate::game::layouts::DActor::at(this as usize).facing() as u32 == side[0] {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B76178));
        } else {
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B76138));
        }
    } else if call2(
        crate::platform::rel(W130_FN_80ACB430),
        this as u32,
        crate::game::layouts::DActor::at(this as usize).facing() as u32,
    ) != 0
    {
        w130_state_call(this, crate::platform::rel(W130_TOKEN_80B760B8));
    }
}

/// Per-frame step with a same-frame temporary `+0xAC` floor and a side flip.
///
/// # Original
/// - Ghidra: `FUN_80acc740` at `0x80ACC740` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc740_FUN_80acc740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x548` is a sub-object, `+0x1EC` the body object,
///   `+0xAC` the height, `+0x348` the side byte, `+0x5D0` the two-entry `s16`
///   target table and `+0x274` a node handle.
///
/// # Side effects
/// Runs the base steps with `+0xAC` raised to `264.0`, advances the state, then
/// restores the height and dispatches the "flip side" or "turn" token.
///
/// # Safety
/// The actor, its `+0x548` sub-object and the body object must be live.
///
/// # Confidence
/// medium - every call and store is literal; the role of `+0x5D0` and the
/// `+0x1EC` body object is inferred from the call shapes.
pub unsafe fn da_en_mouse_execute_state_turn(this: usize) {
    w131_vt(this + 0x548, 0x1C);
    call1(W131_FN_8006CDE0, this as u32);
    call1(W131_FN_800955F0, this as u32);

    // 0x80ACC78C: lift the actor for the nested calls, then restore it.
    let saved = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let mut clamped = false;
    if saved <= read_f32(crate::platform::rel(W131_DAT_80B30728)) {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(crate::platform::rel(W131_DAT_80B30728)));
        clamped = true;
    }

    call1(W131_FN_80096F60, this as u32);
    let body = call1(W131_FN_80070CB0, (this + 0x1EC) as u32) as usize;
    call2(crate::platform::rel(W131_FN_80ACAE70), this as u32, body as u32);
    if body != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W131_DAT_80B306B0)));
    }
    call2(
        W131_FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(W131_FN_80097050, this as u32);
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(saved);
    }

    call1(crate::platform::rel(W131_FN_80ACB200), this as u32);
    call1(crate::platform::rel(W131_FN_80ACB330), this as u32);

    let mut side_out = crate::platform::GuestLocal::new( [0u32; 1]);
    if call2(
        crate::platform::rel(W131_FN_80ACB280),
        this as u32,
        side_out.as_mut_ptr() as u32,
    ) != 0
    {
        // 0x80ACC828: `xoris r0,r3,1` flips the low bit of the side byte.
        let side = crate::game::layouts::DActor::at(this as usize).facing();
        if side as u32 != side_out[0] {
            crate::game::layouts::DActor::at(this as usize).set_facing(side ^ 1);
        }
        w130_state_call(this, crate::platform::rel(W131_TOKEN_80B76178));
    } else {
        // 0x80ACC860: `lha` from the two-entry table indexed by the side byte.
        let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let target = read_i16(this + 0x5D0 + index * 2);
        if call3(
            W131_FN_8015F4F0,
            (this + 0x102) as u32,
            target as i32 as u32,
            0x400,
        ) != 0
        {
            w130_state_call(this, crate::platform::rel(W131_TOKEN_80B76078));
        }
    }
}

// --- 127b.10 `0x80ACCE20` learner walk step ---------------------------------

/// Runs the learner's walk step with a left-edge x clamp and two state probes.
///
/// The `+0x548` holder's `+0x1C` slot advances first, then the generic base
/// steps run. If x is at or below `264.0` it is clamped for the duration of the
/// body and restored at the end. The ground count from `0x80070CB0` feeds
/// `0x80ACAE70` and, when non-zero, zeroes the vertical speed. `0x80ACB280`
/// fills a three-word record; a facing match switches to the `0x80B76178`
/// token. A `0x8015F4F0` step over `s16[+0x5D0 + facing*2]` with a `0x400`
/// limit switches to `0x80B76138`.
///
/// # Original
/// - Ghidra: `FUN_80acce20` at `0x80ACCE20` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acce20_FUN_80acce20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x5D0` the per-facing
///   turn limit, `+0xEC` the vertical speed.
///
/// # Side effects
/// May write `+0xAC`, `+0xEC`, and switch the state through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, the `+0x1EC` ground slot and the vtable must be live.
///
/// # Confidence
/// high - the `fcmpo` clamp pair, the ground branch and both token switches are
/// literal; the callee roles come from the ledger.
pub unsafe fn da_en_mouse_execute_state_panic_turn(this: usize) {
    let holder = this + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let clamped = x <= read_f32(crate::platform::rel(W145_F32_80B30728));
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(crate::platform::rel(W145_F32_80B30728)));
    }

    call1(0x8009_6F60, this as u32);
    let ground = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    call2(crate::platform::rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W145_F32_80B306B0)));
    }
    call2(
        0x8006_EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(0x8009_7050, this as u32);
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    }

    call1(crate::platform::rel(0x80AC_B330), this as u32);
    let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
    if call2(crate::platform::rel(0x80AC_B280), this as u32, record.as_mut_ptr() as u32) != 0
        && crate::game::layouts::DActor::at(this as usize).facing() as u32 == record[0]
    {
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
    }

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let limit = read_i16(this + (facing << 1) + 0x5D0) as u32;
    if call3(0x8015_F4F0, (this + 0x102) as u32, limit, 0x400) != 0 {
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76138));
    }
}

// --- 127b.13 `0x80ACCC00` learner breathe step ------------------------------

/// Runs the learner's breathe step with a narrated SE and the walk probes.
///
/// `0x80198870` gets the sound manager, `0x1E8`, the class vtable word and the
/// actor position, then the `+0x548` holder advances. The turn angle `+0x102`
/// is re-seeded from `s16[+0x5D0 + facing*2]` before the x floor of `264.0` is
/// applied for the duration of the body. After the three base steps the walk
/// latch is tested twice: when `0x80ACB280` returns zero the per-facing
/// predicate `0x80ACB430` decides, otherwise the facing must equal the record
/// word; either match switches to the `0x80B76178` token.
///
/// # Original
/// - Ghidra: `FUN_80accc00` at `0x80ACCC00` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accc00_FUN_80accc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x5D0` the per-facing
///   turn limit, `+0x5F0` the variant word.
///
/// # Side effects
/// Emits one SE, advances the `+0x548` holder, writes `+0x102`, `+0xAC`,
/// `+0xEC`, and may switch the state through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, `+0x1EC` slot and the vtable must be live.
///
/// # Confidence
/// high - the SE argument order, the clamp pair, the ground block and both
/// latch arms are literal in the stream.
pub unsafe fn da_en_mouse_execute_state_panic_run(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call6(
        W145_FN_80198870,
        platform::read_u32(DAT_80429D5C),
        0x1E8,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        1,
        0,
    );

    let holder = this + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((read_i16(this + (facing << 1) + 0x5D0) as u16) as i16);

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let clamped = x <= read_f32(crate::platform::rel(W145_F32_80B30728));
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(crate::platform::rel(W145_F32_80B30728)));
    }

    call1(0x8009_6F60, this as u32);
    let ground = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    call2(crate::platform::rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W145_F32_80B306B0)));
    }
    call2(
        0x8006_EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(0x8009_7050, this as u32);
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    }

    call1(crate::platform::rel(0x80AC_B330), this as u32);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    if call2(crate::platform::rel(0x80AC_B280), this as u32, record.as_mut_ptr() as u32) == 0 {
        if call2(crate::platform::rel(W145_FN_80ACB430), this as u32, facing as u32) != 0 {
            let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
        }
    } else if facing as u32 == record[0] {
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
    }
}

// --- 127b.15 `0x80AC C8F0` learner co-op follower step ----------------------

/// Follows the partner learner: SE selection, clip switch and the walk probes.
///
/// A successful `0x80ACB280` record fetch flips `+0x348` when it differs from
/// the record word and switches to `0x80B76178`. Otherwise `0x80ACB000` looks
/// up the partner actor in `+0x5C0`; its `+0x394` record is probed twice to
/// choose SE `0x1E7` (`0x80B76078`) or `0x1E8` (`0x80B76138`). A `+0x5D7`
/// mismatch runs the `0x80ACADD0` clip switch with the `0.0`/`1.0` blend pair.
/// The rest is the shared follower body: copy the partner facing into
/// `+0x348`, advance the `+0x548` holder, clamp x at `264.0`, run the three
/// ground steps, set `+0x5D6` from `u32[+0x274] & (0x15 << facing)`, restore x
/// and step `+0x102` by the per-facing turn limit.
///
/// # Original
/// - Ghidra: `FUN_80acc8f0` at `0x80ACC8F0` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc8f0_FUN_80acc8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower actor; `+0x5C0` the partner id, `+0x348` the facing,
///   `+0x5D7` the clip byte, `+0x274` the flag word.
///
/// # Side effects
/// May emit one SE, switch the clip through `0x80ACADD0`, flip `+0x348`, and
/// write `+0xAC`, `+0xEC`, `+0x5D6` and `+0x102`.
///
/// # Safety
/// `this`, the partner actor and both `+0x394` sub-objects must be live.
///
/// # Confidence
/// medium - every offset, SE id and table address is literal, but the
/// `0x80B76078` token and the partner `+0x5D7` clip semantics are external.
pub unsafe fn da_en_mouse_execute_state_slave(this: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    if platform::in_frame(crate::platform::rel(0x80AC_B280u32), || fn_80acb280(this, record.as_mut_ptr() as usize)) != 0 {
        if crate::game::layouts::DActor::at(this as usize).facing() as u32 != record[0] {
            crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
        }
        let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
        return;
    }

    let other = platform::in_frame(crate::platform::rel(0x80AC_B000u32), || fn_80acb000(crate::game::layouts::DaEnMouse::at(this as usize).unk_5c0() as usize)) as usize;
    if other == 0 {
        return;
    }

    let sub = w141_vcall0((other + 0x394) as u32, 0x28) as usize;
    if w141_vcall1(sub as u32, 0x14, crate::platform::rel(W145_TOKEN_80B76078)) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call6(
            W145_FN_80198870,
            platform::read_u32(DAT_80429D5C),
            0x1E7,
            platform::read_u32(this),
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    } else {
        let sub = w141_vcall0((other + 0x394) as u32, 0x28) as usize;
        if w141_vcall1(sub as u32, 0x14, crate::platform::rel(W145_TOKEN_80B76138)) != 0 {
            let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            call6(
                W145_FN_80198870,
                platform::read_u32(DAT_80429D5C),
                0x1E8,
                platform::read_u32(this),
                position.as_mut_ptr() as u32,
                0,
                0,
            );
        }
    }

    if crate::game::layouts::DaEnMouse::at(this as usize).unk_5d7() != platform::read_u8(other + 0x5D7) {
        call5_f64x2(
            crate::platform::rel(0x80AC_ADD0),
            read_f32(crate::platform::rel(W145_F32_80B30648)) as f64,
            read_f32(crate::platform::rel(W145_F32_80B30644)) as f64,
            this as u32,
            platform::read_u8(other + 0x5D7) as u32,
            0,
        );
    }

    let holder = this + 0x548;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    crate::game::layouts::DActor::at(this as usize).set_facing(platform::read_u8(other + 0x348));

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let clamped = x <= read_f32(crate::platform::rel(W145_F32_80B30728));
    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(crate::platform::rel(W145_F32_80B30728)));
    }

    call1(0x8009_6F60, this as u32);
    let ground = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    call2(crate::platform::rel(0x80AC_AE70), this as u32, ground);
    if ground != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W145_F32_80B306B0)));
    }
    call2(
        0x8006_EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(0x8009_7050, this as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing();
    let mask = 0x15u32 << facing;
    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d6(if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & mask == 0 {
            0
        } else {
            1
        });

    if clamped {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    }

    let limit = read_i16(this + (facing as usize) * 2 + 0x5D0) as u32;
    call3(0x8015_F4F0, (this + 0x102) as u32, limit, 0x400);
}


/// First normaliser of the `0x80ACD5E0` state-descriptor skeleton.
///
/// Same body as [`s_f_state_id_da_en_mecha_koopa_destruct`]: reset through `0x8015F800`, then release
/// through `0x802B9280` when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80acd5e0` at `0x80ACD5E0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd5e0_FUN_80acd5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn s_f_state_virtual_id_da_en_mouse_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`s_f_state_virtual_id_da_en_mouse_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80acd640` at `0x80ACD640` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd640_FUN_80acd640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_en_mouse_destruct`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_virtual_id_da_en_mouse_destruct`].
pub unsafe fn fn_80acd640(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor pointer `0x80357BF4`.
///
/// The same word as [`fn_80ac44d0`] and [`fn_80ac0370`].
///
/// # Original
/// - Ghidra: `FUN_80acd6a0` at `0x80ACD6A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd6a0_FUN_80acd6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80acd6a0() -> u32 {
    0x8035_7BF4
}

/// Returns the fixed state-descriptor pointer `0x80357BB4`.
///
/// The same word as [`fn_80ac0360`].
///
/// # Original
/// - Ghidra: `FUN_80acd6b0` at `0x80ACD6B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd6b0_FUN_80acd6b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BB4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80acd6b0() -> u32 {
    0x8035_7BB4
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// Byte-identical to [`fn_80ac45d0`].
///
/// # Original
/// - Ghidra: `FUN_80acd7a0` at `0x80ACD7A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd7a0_FUN_80acd7a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80acd7a0(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// Byte-identical to [`s_f_state_id_da_en_mecha_koopa_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80acd880` at `0x80ACD880` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd880_FUN_80acd880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated.
///
/// # Confidence
/// medium - the two library calls are the module's established `strrchr`/
/// `strcmp`; the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_mouse_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; the first of this skeleton's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80acd940` at `0x80ACD940` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd940_FUN_80acd940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_mouse_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_mouse_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80acd970` at `0x80ACD970` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd970_FUN_80acd970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_mouse_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and constructs the `0x5D8`-byte mouse chain actor.
///
/// The class vtable is `0x80B5A320`; the constructor then initialises the
/// animation holder at `+0x528`, clears the model handle at `+0x544`,
/// constructs the two holders at `+0x548` and `+0x588`, and installs the
/// `0x80B330E0` animation vtable.
///
/// # Original
/// - Ghidra: `FUN_80acab20` at `0x80ACAB20` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acab20_FUN_80acab20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x5D8` bytes and writes `+0x60`, `+0x544` and `+0x588`.
///
/// # Safety
/// The allocator and the three holder constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable and every call are literal.
pub unsafe fn da_en_mouse_c_class_init() -> usize {
    let object = call1(EN114_FN_801628C0, 0x5D8) as usize;
    if object != 0 {
        call1(EN114_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN114_VT_80B5A320));
        call1(EN114_FN_80069020, (object + 0x528) as u32);
        platform::write_u32(object + 0x544, 0);
        call1(EN114_FN_80169CD0, (object + 0x548) as u32);
        call1(EN114_FN_80168D10, (object + 0x588) as u32);
        platform::write_u32(object + 0x588, crate::platform::rel(W102_VT_80B330E0));
    }
    object
}

/// Binds `g3d/mouse.brres`, resolves the `mouse` node and starts the default
/// clip.
///
/// The loader `0x800DF180` opens the archive at `0x8042A038 + 4`; the model
/// handle goes to `+0x544`, the resolved node list to `+0x548` and the
/// two-word clip pair to the animator at `+0x588`.
///
/// # Original
/// - Ghidra: `FUN_80acace0` at `0x80ACACE0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acace0_FUN_80acace0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the mouse actor.
///
/// # Side effects
/// Loads the archive, writes `+0x544`, `+0x548`, `+0x588` and clears `+0x5D7`.
///
/// # Safety
/// `this` must be the freshly constructed object.
///
/// # Confidence
/// high - both names, the loader, the node lookup and the clip pair are
/// literal.
pub unsafe fn fn_80acace0(this: usize) {
    call5(
        EN114_FN_800690C0,
        (this + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN114_DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        EN114_FN_800DF180,
        (platform::read_u32(EN114_DAT_8042A038) + 4) as u32,
        crate::platform::rel(EN114_STR_80B5A318) as u32,
        crate::platform::rel(EN114_STR_80B5A308) as u32,
    );
    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_544(model);

    let node = call2(EN114_FN_80239E30, (this + 0x544) as u32, crate::platform::rel(EN114_STR_80B5A318) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        EN114_FN_80169D90,
        (this + 0x548) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(EN114_FN_80064BD0, (this + 0x548) as u32);
    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d7(0);

    let clip = call2(
        W102_FN_8023A0B0,
        (this + 0x544) as u32,
        platform::read_u32(crate::platform::rel(EN114_PTR_80B30628)),
    );
    // observed: clip at r1+8, node at r1+0xC; r4 = &node, r5 = &clip,
    // r6 = this+0x528, r7 = 0.
    let pair = crate::platform::GuestLocal::at_frame(8, [clip, node]);
    let at = pair.as_ptr() as u32;
    call5(
        EN114_FN_801650D0,
        (this + 0x588) as u32,
        at + 4,
        at,
        (this + 0x528) as u32,
        0,
    );
    call1(EN114_FN_800690E0, (this + 0x528) as u32);
}

/// Binds one clip of the mouse actor and starts it at the caller's rate and
/// blend.
///
/// `+0x5D7` caches the clip index, the name word comes from the
/// `0x80B30628` table, and the pair is bound with `0x801651F0` and played
/// with `0x80169F80`; `0x801680E0` then sets the blend weight.
///
/// # Original
/// - Ghidra: `FUN_80acadd0` at `0x80ACADD0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acadd0_FUN_80acadd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: playback rate for `0x80169F80`.
/// - `blend`: weight for `0x801680E0`.
/// - `this`: the mouse actor.
/// - `clip_index`: index into the `0x80B30628` name table; cached at `+0x5D7`.
/// - `flags`: fourth argument of `0x801651F0`.
///
/// # Side effects
/// Writes `+0x5D7`, binds and starts one clip, sets the blend.
///
/// # Safety
/// `this` must have `+0x544`, `+0x548` and `+0x588` bound.
///
/// # Confidence
/// high - the table index, the cache byte and both rate calls are literal.
pub unsafe fn fn_80acadd0(rate: f64, blend: f64, this: usize, clip_index: usize, flags: u32) {
    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d7(clip_index as u8);
    let name = platform::read_u32(crate::platform::rel(EN114_PTR_80B30628) + clip_index * 4);
    let mut clip_word = crate::platform::GuestLocal::new( [call2(W102_FN_8023A0B0, (this + 0x544) as u32, name)]);
    call4(
        W102_FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        clip_word.as_mut_ptr() as u32,
        flags,
    );
    call3_f64(
        W102_FN_80169F80,
        rate,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(W102_FN_801680E0, blend, (this + 0x588) as u32);
}

/// Shared ground-tilt step: swings `+0x100` towards half the controller's
/// tilt, or back to zero when the tilt is disabled.
///
/// # Original
/// - Ghidra: `FUN_80acae70` at `0x80ACAE70` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acae70_FUN_80acae70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x1EC` is the controller, `+0x348` the side byte.
/// - `enabled`: when zero the target angle is zero.
///
/// # Side effects
/// Writes `+0x100` through `0x8015F4F0` with a `0x100` step.
///
/// # Safety
/// `this` must be live with the controller at `+0x1EC` attached.
///
/// # Confidence
/// high - the halving, the sign and the angle call are literal.
pub unsafe fn fn_80acae70(this: usize, enabled: i32) {
    let target = if enabled == 0 {
        0
    } else {
        let tilt = call2(
            EN114_FN_800708C0,
            (this + 0x1EC) as u32,
            crate::game::layouts::DActor::at(this as usize).facing() as u32,
        ) as i16 as i32;
        ((-tilt) >> 1) as i16 as i32
    };
    call3(W102_FN_8015F4F0, (this + 0x100) as u32, target as u32, 0x100);
}

/// Name predicate over the four `0x80B76078..0x80B76178` words.
///
/// Each test re-resolves the child object through the `+0x394` manager, exactly
/// as the export does.
///
/// # Original
/// - Ghidra: `FUN_80acaed0` at `0x80ACAED0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acaed0_FUN_80acaed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `1` when any of the four names matches, `0` otherwise.
///
/// # Side effects
/// Four virtual name queries on the `+0x394` child.
///
/// # Safety
/// The `+0x394` manager must be constructed.
///
/// # Confidence
/// high - all four names and the short-circuit order are literal.
pub unsafe fn fn_80acaed0(this: usize) -> u32 {
    if en114_has_name(this, crate::platform::rel(EN114_STR_80B76078))
        || en114_has_name(this, crate::platform::rel(EN114_STR_80B760B8))
        || en114_has_name(this, crate::platform::rel(EN114_STR_80B76138))
        || en114_has_name(this, crate::platform::rel(EN114_STR_80B76178))
    {
        1
    } else {
        0
    }
}

/// Reports whether any link of one chain slot carries the `+0x5D6` byte.
///
/// Actors whose `+0x274` word already holds either bit of the `0x15` pair
/// return `1` without walking.
///
/// # Original
/// - Ghidra: `FUN_80acb430` at `0x80ACB430` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb430_FUN_80acb430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `slot`: chain slot, `0` or `1`.
///
/// # Returns
/// `1` when the actor's mask is set or a link has `+0x5D6` non-zero.
///
/// # Side effects
/// Walks the `+0x5C4` chain through the untranslated predicate `0x80ACB000`.
///
/// # Safety
/// `this` must be live and every link well formed.
///
/// # Confidence
/// high - the mask, the walk and the byte test are literal.
pub unsafe fn fn_80acb430(this: usize, slot: usize) -> u32 {
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & ((0x15u64 << ((slot as u32 & 0xFF) & 63)) as u32)) != 0 {
        return 1;
    }
    let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
    loop {
        let link = call1(crate::platform::rel(EN114_FN_80ACB000), node);
        if link == 0 {
            return 0;
        }
        if platform::read_u8(link as usize + 0x5D6) != 0 {
            return 1;
        }
        node = platform::read_u32(link as usize + 0x5C4 + slot * 4);
    }
}

/// Deletes every link of both chain slots.
///
/// # Original
/// - Ghidra: `FUN_80acb540` at `0x80ACB540` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb540_FUN_80acb540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the two links at `+0x5C4` and `+0x5C8`.
///
/// # Side effects
/// Calls `0x80064D10(link, 0)` for every link found.
///
/// # Safety
/// Both chains must be well formed; the links are freed here.
///
/// # Confidence
/// high - the two-slot walk and the delete call are literal.
pub unsafe fn fn_80acb540(this: usize) {
    let mut base = this;
    let mut slot = 0usize;
    while slot < 2 {
        let mut node = platform::read_u32(base + 0x5C4);
        loop {
            let link = call1(crate::platform::rel(EN114_FN_80ACB000), node);
            if link == 0 {
                break;
            }
            node = platform::read_u32(link as usize + 0x5C4 + slot * 4);
            call2(EN114_FN_80064D10, link, 0);
        }
        slot += 1;
        base += 4;
    }
}

/// Installs the seven-word contact template and plays sound `0x17B`.
///
/// The point pushed to `+0xAC` is the actor's position offset by `+0xD0`/
/// `+0xD4` with the `0x80B306E8` z word. The template then fills
/// `+0x414..+0x42C` from the per-side word at `0x8042C1B0` plus
/// `0x8042C2D0..0x8042C2D8` and `0x80B306D8..0x80B306E0`, records the side at
/// `+0x430`, the `0x80B306E4 >> 16` byte at `+0x431` and `1` at `+0x432`.
///
/// # Original
/// - Ghidra: `FUN_80acb690` at `0x80ACB690` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb690_FUN_80acb690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Moves the actor, emits sound `0x17B` and writes the ten contact words.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D5C` valid.
///
/// # Confidence
/// high - every source word and destination offset is literal.
pub unsafe fn fn_80acb690(this: usize) {
    let point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        read_f32(crate::platform::rel(EN114_DAT_80B306E8)),
    ]);
    call2(EN114_FN_800954D0, this as u32, point.as_ptr() as u32);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        W102_FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    call4(
        W102_FN_80197F00,
        platform::read_u32(W102_DAT_80429D5C),
        0x17B,
        position.as_mut_ptr() as u32,
        0,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(platform::read_u32(EN114_DAT_8042C1B0 + side * 4)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D4)));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D8)));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(EN114_DAT_8042C2D0)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(crate::platform::rel(EN114_DAT_80B306D8)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(platform::read_u32(crate::platform::rel(EN114_DAT_80B306DC)));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(crate::platform::rel(EN114_DAT_80B306E0)));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(crate::platform::rel(EN114_DAT_80B306E4)) >> 16) as u8);
}

/// Main step of the mouse chain actor: name test, release, then re-seed.
///
/// When the actor does not answer to `0x80B760F8` it first tries the
/// `0x80ACAED0` predicate and the `0x80064F50(this, 0)` state query (or the
/// untranslated `0x80ACB5D0`). If either reports the actor is still alive the
/// step returns `1`. Otherwise it snaps `+0x5D0` to `0x4000`, seeds the three
/// speed words from `0x80B3069C`/`0x80B306A0`, sets `+0x5D2` to `-0x4000`,
/// runs the `+0x394` hook `vtable[0x10]`, and either clears `+0x5CC` or calls
/// [`fn_80acb690`].
///
/// # Original
/// - Ghidra: `FUN_80acb990` at `0x80ACB990` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb990_FUN_80acb990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x5D0`, `+0x5D2` and `+0x5CC`; may install the
/// contact template.
///
/// # Safety
/// `this` must be live and the `+0x394` manager constructed.
///
/// # Confidence
/// medium - every store is literal; `0x80ACB000`/`0x80ACB5D0` stay untranslated,
/// so their argument handling is only as good as the export's print.
pub unsafe fn fn_80acb990(this: usize) -> u32 {
    if !en114_has_name(this, crate::platform::rel(EN114_STR_80B760F8)) {
        let alive = if platform::in_frame(crate::platform::rel(0x80AC_AED0u32), || fn_80acaed0(this)) == 0 {
            call2(EN114_FN_80064F50, this as u32, 0)
        } else {
            call1(crate::platform::rel(EN114_FN_80ACB5D0), this as u32)
        };
        if alive != 0 {
            return 1;
        }
    }

    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d0(0x4000);
    let speed = platform::read_u32(crate::platform::rel(EN114_DAT_80B3069C));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN114_DAT_80B306A0))));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(speed));
    crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5d2(0xC000);

    let owner = this + 0x394;
    let vtable = platform::read_u32(owner) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, owner as u32);

    if call1(EN114_FN_80065110, this as u32) == 0 {
        crate::game::layouts::DaEnMouse::at(this as usize).set_unk_5cc(0);
    } else {
        platform::in_frame(crate::platform::rel(0x80AC_B690u32), || fn_80acb690(this));
    }
    1
}

/// Contact dispatcher of the mouse family: forwards the record to the base
/// responder or, for contact classes `1` and `3`, to the hit responder with the
/// actor's `+0xE8`/`+0xEC` velocity pair.
///
/// # Original
/// - Ghidra: `FUN_80acc150` at `0x80ACC150` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acc150_FUN_80acc150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `arg`: forwarded second argument of both responders.
/// - `record`: contact record; its second word is the hit id.
///
/// # Returns
/// Nothing; the result of the responder is dropped, as in the export.
///
/// # Side effects
/// Calls `0x80095C20` or `0x800A0EA0` with the `0x80357BB4` callback.
///
/// # Safety
/// `record` must be a readable contact record.
///
/// # Confidence
/// medium - the dispatch and both calls are literal; the meaning of the
/// contact classes is inferred from the `0x800964A0` return values.
pub unsafe fn fn_80acc150(this: usize, arg: u32, record: usize) {
    let hit = platform::read_u32(record + 4);
    let kind = crate::platform::call4(EN114_FN_800964A0, this as u32, arg, record as u32, 0);
    if kind == 0 {
        call3(EN114_FN_80095C20, this as u32, arg, record as u32);
    } else if kind == 1 || kind == 3 {
        let velocity = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).speed().x().to_bits(),
            crate::game::layouts::DBaseActor::at(this as usize).speed().y().to_bits(),
        ]);
        call5(
            EN114_FN_800A0EA0,
            this as u32,
            hit,
            velocity.as_ptr() as u32,
            EN114_DAT_80357BB4 as u32,
            1,
        );
    }
}

/// Releases the three holders of one mouse-family actor and returns it.
///
/// # Original
/// - Ghidra: `FUN_80accf90` at `0x80ACCF90` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80accf90_FUN_80accf90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; may be null.
/// - `count`: a positive value returns the actor to the free pool.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Stops the animator at `+0x588`, the holders at `+0x548`/`+0x528`, frees the
/// block through `0x80095130` and conditionally releases it to the pool.
///
/// # Safety
/// `this` must be a live actor when non-null; the objects are destroyed here.
///
/// # Confidence
/// high - the null guard, the order of the four calls and the count test are
/// literal.
pub unsafe fn fn_80accf90(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x588 != 0 {
            call2(EN114_FN_80168D80, (this + 0x588) as u32, 0);
        }
        call2(EN114_FN_80169D20, (this + 0x548) as u32, 0xFFFF_FFFF);
        call2(EN114_FN_80069060, (this + 0x528) as u32, 0xFFFF_FFFF);
        call2(EN114_FN_80095130, this as u32, 0);
        if count > 0 {
            call1(EN114_FN_80162920, this as u32);
        }
    }
    this
}

/// Walks the `+0x5C4` occupancy chain of one side and returns the node before
/// the first free slot.
///
/// # Original
/// - Ghidra: `FUN_80acb0c0` at `0x80ACB0C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb0c0_FUN_80acb0c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the head node of the chain.
/// - `side`: the side index; the link used is `+0x5C4 + 4 * side` of the node
///   returned by the probe.
///
/// # Returns
/// The last node whose probe was non-zero, or `0` when the head already fails.
///
/// # Side effects
/// Calls the kind probe `0x80ACB000` once per node.
///
/// # Safety
/// Every node on the chain must be a live object of the chained class.
///
/// # Confidence
/// high - the `* 4` scale, the `+0x5C4` link and the two-register carry are
/// literal; the callee's kind test is not reproduced here.
pub unsafe fn fn_80acb0c0(this: usize, side: u32) -> u32 {
    let offset = (side as usize) * 4;
    let mut node = this;
    let mut result: u32 = 0;

    loop {
        let child = call1(crate::platform::rel(W134_FN_80ACB000), node as u32) as usize;
        if child == 0 {
            return result;
        }
        result = node as u32;
        node = platform::read_u32(child + 0x5C4 + offset) as usize;
    }
}

/// Re-splices the chain of `+0x5CC` onto the opposite side and retires it.
///
/// # Original
/// - Ghidra: `FUN_80acb200` at `0x80ACB200` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb200_FUN_80acb200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x5CC` is the chain head, `+0x348` the side byte.
///
/// # Returns
/// `1` when the chain was re-linked, `0` when there was nothing to do.
///
/// # Side effects
/// Calls [`fn_80acb0c0`] on the head with the current side, then `0x80ACB130`
/// with `side ^ 1`.
///
/// # Safety
/// The head and every node it reaches must be live.
///
/// # Confidence
/// high - the null test, the side byte, the walk and the flipped side argument
/// are literal; the callee that does the splice is untranslated.
pub unsafe fn fn_80acb200(this: usize) -> u32 {
    let head = crate::game::layouts::DaEnMouse::at(this as usize).unk_5cc();
    if head == 0 {
        return 0;
    }
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let found = call2(crate::platform::rel(W134_FN_80ACB0C0), head, side as u32);
    if found == 0 {
        return 0;
    }
    let _ = call3(crate::platform::rel(W134_FN_80ACB130), this as u32, found, (side ^ 1) as u32);
    1
}

/// Claims the first free slot of the two-entry `+0x5C4` table for a new node.
///
/// # Original
/// - Ghidra: `FUN_80acb280` at `0x80ACB280` (172 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acb280_FUN_80acb280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; `+0x5C0` and `+0x5C4 + 4 * i` are the two entry words.
/// - `out`: receives the index of the claimed slot.
///
/// # Returns
/// `1` when a slot was claimed, `0` when both slots are live.
///
/// # Side effects
/// Writes `*out = i`, copies `*(this)` into `+0x5C0 + 4 * i`, clears the slot
/// and calls `0x80ACB130(this, 0, i ^ 1)`.
///
/// # Safety
/// The two probe words must be either zero or live objects.
///
/// # Confidence
/// high - the two-iteration bound, the four stores and the `i ^ 1` argument are
/// literal.
pub unsafe fn fn_80acb280(this: usize, out: usize) -> u32 {
    let mut i: u32 = 0;
    while i < 2 {
        let base = this + 4 * i as usize;
        let candidate = platform::read_u32(base + 0x5C4);
        if candidate != 0 && call1(crate::platform::rel(W134_FN_80ACB000), candidate) == 0 {
            platform::write_u32(out, i);
            platform::write_u32(this + 0x5C0, platform::read_u32(this));
            platform::write_u32(base + 0x5C4, 0);
            let _ = call3(crate::platform::rel(W134_FN_80ACB130), this as u32, 0, i ^ 1);
            return 1;
        }
        i += 1;
    }
    0
}

// --- 123b. `0x80AC0000` planner-bucket rows ---------------------------------

/// Resolves an id to a live `class 0x88` actor.
///
/// The id is resolved through `0x80162D00`; the actor's `+8` halfword must be
/// `0x88`. The per-class predicate `0x80ACAED0` may accept it directly; otherwise
/// the actor's `+0x394` slot `+0x28` yields a handle whose own slot `+0x14`,
/// called with payload `0x80B760F8`, must return non-zero.
///
/// # Original
/// - Ghidra: `FUN_80acb000` at `0x80ACB000` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb000_FUN_80acb000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: the `80162D00` key (`0` is rejected without a lookup).
///
/// # Returns
/// The actor pointer when every gate passes, else `0`.
///
/// # Side effects
/// Two virtual calls and one `0x80ACAED0` call; no direct writes.
///
/// # Safety
/// The resolved actor's `+0x394` sub-object and both vtables must be valid.
///
/// # Confidence
/// medium - the `0x88` tag, both vtable slots and the `neg`/`or`/`rlwinm`
/// boolean are literal; `0x80ACAED0` has no export, so its exact predicate is
/// not established.
pub unsafe fn fn_80acb000(id: usize) -> u32 {
    if id == 0 {
        return 0;
    }
    let obj = w141_lookup_by_id(id as u32);
    if obj == 0 {
        return 0;
    }
    // observed: `lhz r0,8(r3)` compared with `0x88`.
    if platform::read_u16(obj + 8) != 0x88 {
        return 0;
    }
    if call1(crate::platform::rel(W141_FN_80ACAED0), obj as u32) != 0 {
        return obj as u32;
    }
    let handle = w141_vcall0((obj + 0x394) as u32, 0x28);
    let hit = w141_vcall1(handle, 0x14, crate::platform::rel(W141_MSG_80B760F8));
    if hit != 0 {
        obj as u32
    } else {
        0
    }
}

/// Relinks one slot of the two-slot follower chain and notifies each node.
///
/// Walks `this + 0x5C4 + 4*slot` to the end of the chain. Every node found gets
/// its `+0x5C0` set to the chain head word and its *other* slot
/// (`+0x5C4 + 4*(slot^1)`) set to the previously visited node, then receives the
/// vtable `+0xD4` notification with payload `0x80B760F8`. When the end is
/// reached the incoming object is appended to the last visited node's slot.
///
/// # Original
/// - Ghidra: `FUN_80acb130` at `0x80ACB130` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb130_FUN_80acb130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x5C0` is the head word and `+0x5C4` the first
///   slot.
/// - `object`: the node to append.
/// - `slot`: `0` or `1`; the other slot is `slot ^ 1`.
///
/// # Side effects
/// Rewrites `+0x5C0`/`+0x5C4` of every visited node and calls their `+0x60`/
/// `+0xD4` vtable slot. The insert-only pass runs at most once.
///
/// # Safety
/// Every node reached from the chain must be a live actor with a valid `+0x60`
/// vtable; `object` must be live when the append happens.
///
/// # Confidence
/// medium - the two `rlwinm` slot strides, the `xori` other-slot index, the
/// one-shot insert guard and the vtable chain are literal; the payload's meaning
/// is inferred from the `0x80B760F8` BSS slot.
pub unsafe fn fn_80acb130(this: usize, object: u32, slot: u32) {
    let head = crate::game::layouts::DaEnMouse::at(this as usize).unk_5c0();
    let mut node = platform::read_u32(this + 0x5C4 + slot as usize * 4);
    let other = (slot ^ 1) as usize;
    let mut other_prev = head;
    let mut prev = this;
    let mut inserted = 0u32;
    loop {
        let hit = platform::in_frame(crate::platform::rel(0x80AC_B000u32), || fn_80acb000(node as usize));
        if hit != 0 {
            let hit = hit as usize;
            platform::write_u32(hit + 0x5C0, head);
            platform::write_u32(hit + 0x5C4 + other * 4, other_prev);
            switch_state(hit, crate::platform::rel(W141_MSG_80B760F8) as usize);
            other_prev = node;
            node = platform::read_u32(hit + 0x5C4 + slot as usize * 4);
            prev = hit;
        } else {
            if inserted != 0 {
                break;
            }
            inserted = 1;
            platform::write_u32(prev + 0x5C4 + slot as usize * 4, object);
            node = object;
        }
    }
}

/// Clamps the speed of every node of both follower chains.
///
/// For each of the two slots the chain is walked with an anchor that starts at
/// the owner's x and advances by `{+24.0, -24.0}` per node. Each node's `+0xE8`
/// receives `anchor - node.x` clamped to `[-3.0, +3.0]`. The anchor then becomes
/// the node's x plus the stored speed.
///
/// # Original
/// - Ghidra: `FUN_80acb330` at `0x80ACB330` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb330_FUN_80acb330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0xAC` is the anchor and `+0x5C4` the first slot.
///
/// # Side effects
/// Writes `+0xE8` of every node reached through [`fn_80acb000`].
///
/// # Safety
/// The two chains must only contain live actors.
///
/// # Confidence
/// medium - the two table steps (`0x80B306B8`/`0x80B306BC`) and the
/// `-3.0`/`+3.0` bounds (`0x80B306A8`/`0x80B306C0`) are literal and the two
/// clamp arms are plain `fmr` copies of those constants; `fn_80acb000` is the
/// only inferred step.
pub unsafe fn fn_80acb330(this: usize) {
    let steps = [24.0f32, -24.0f32];
    for slot in 0..2usize {
        let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
        let step = steps[slot];
        let mut anchor = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
        loop {
            let hit = platform::in_frame(crate::platform::rel(0x80AC_B000u32), || fn_80acb000(node as usize));
            if hit == 0 {
                break;
            }
            let hit = hit as usize;
            anchor += step;
            let x = read_f32(hit + 0xAC);
            let mut speed = anchor - x;
            // observed: `fcmpo` then `fmr f1,f30` (`f30` = `0x80B306A8` = -3.0)
            // and `fmr f1,f31` (`f31` = `0x80B306C0` = +3.0).
            if speed < -3.0 {
                speed = -3.0;
            } else if speed > 3.0 {
                speed = 3.0;
            }
            write_f32(hit + 0xE8, speed);
            node = platform::read_u32(hit + 0x5C4 + slot * 4);
            anchor = x + speed;
        }
    }
}

/// Spawns `count` `class 0x88` followers and appends them to the chain.
///
/// Each object comes from `0x80064610(0x88, side & 1, this + 0xAC, 0, 0)` and is
/// handed to [`fn_80acb130`] with the current head word and the `side ^ 1` slot.
/// The head word then advances to the new object's `+0x5C0`.
///
/// # Original
/// - Ghidra: `FUN_80acb4b0` at `0x80ACB4B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb4b0_FUN_80acb4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x348` is the side byte, `+0x5C0` the head word
///   and `+0xAC` the spawn position.
/// - `count`: the number of objects to create.
///
/// # Side effects
/// Creates up to `count` objects and rewrites the chain; each successful spawn
/// also relinks and notifies via [`fn_80acb130`].
///
/// # Safety
/// The factory must accept the caller's words and every created object must be a
/// live `class 0x88` actor.
///
/// # Confidence
/// medium - the `0x88` kind, the `& 1`/`^ 1` side split, the position argument
/// and the head advance are literal; the `+0x5C0` role is inferred from
/// [`fn_80acb130`].
pub unsafe fn fn_80acb4b0(this: usize, count: u32) {
    let mut head = crate::game::layouts::DaEnMouse::at(this as usize).unk_5c0();
    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let spawn_side = (side & 1) as u32;
    let other = (side ^ 1) as u32;
    let mut i = 0u32;
    while i < count {
        let obj = call5(
            W141_FN_80064610,
            0x88,
            spawn_side,
            (this + 0xAC) as u32,
            0,
            0,
        );
        if obj != 0 {
            platform::in_frame(crate::platform::rel(0x80AC_B130u32), || fn_80acb130(obj as usize, head, other));
            head = platform::read_u32(obj as usize + 0x5C0);
        }
        i += 1;
    }
}

/// Gates both follower chains, then releases them.
///
/// `0x80064F50(x, 2)` must accept the owner and every node reached through
/// [`fn_80acb000`]; the first rejection returns `0` without touching the chains.
/// When every node passes, the shared release walk `0x80ACB540` runs and the
/// owner itself is retired with `0x80064D10(this, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80acb5d0` at `0x80ACB5D0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acb5d0_FUN_80acb5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x5C4` is the first of the two slot words.
///
/// # Returns
/// `1` when the gate accepted every node and the release ran, `0` when any node
/// was rejected.
///
/// # Side effects
/// Calls `0x80064F50` once per node, then `0x80ACB540` (the per-node retire walk)
/// and `0x80064D10(this, 0)`.
///
/// # Safety
/// Every node reached through [`fn_80acb000`] must be live; the two callees must
/// be mapped.
///
/// # Confidence
/// medium - the gate argument (`2`), the two-slot loop, the pre-read of the next
/// node and the final release pair are literal; `0x80064F50` has no export, so
/// its accept/reject rule is not established.
pub unsafe fn fn_80acb5d0(this: usize) -> u32 {
    if call2(W141_FN_80064F50, this as u32, 2) == 0 {
        return 0;
    }
    for slot in 0..2usize {
        let mut node = platform::read_u32(this + 0x5C4 + slot * 4);
        loop {
            let hit = platform::in_frame(crate::platform::rel(0x80AC_B000u32), || fn_80acb000(node as usize));
            if hit == 0 {
                break;
            }
            if call2(W141_FN_80064F50, hit, 2) == 0 {
                return 0;
            }
            node = platform::read_u32(hit as usize + 0x5C4 + slot * 4);
        }
    }
    let _ = call1(crate::platform::rel(W141_FN_80ACB540), this as u32);
    let _ = call2(W141_FN_80064D10, this as u32, 0);
    1
}
