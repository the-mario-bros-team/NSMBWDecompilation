//! `daEnMouse_c`: 8 functions.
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
pub unsafe fn fn_80acc4b0(this: usize) {
    fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        0,
        0,
    );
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
pub unsafe fn fn_80accb80(this: usize) {
    fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        1,
        0,
    );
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
pub unsafe fn fn_80accdb0(this: usize) {
    fn_80acadd0(
        read_f32(crate::platform::rel(EN114_DAT_80B30648)) as f64,
        read_f32(crate::platform::rel(EN114_DAT_80B30644)) as f64,
        this,
        1,
        0,
    );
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
pub unsafe fn fn_80acc520(this: usize) {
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
pub unsafe fn fn_80acc740(this: usize) {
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
pub unsafe fn fn_80acce20(this: usize) {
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
        w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
    }

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let limit = read_i16(this + (facing << 1) + 0x5D0) as u32;
    if call3(0x8015_F4F0, (this + 0x102) as u32, limit, 0x400) != 0 {
        w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76138));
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
pub unsafe fn fn_80accc00(this: usize) {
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
            w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
        }
    } else if facing as u32 == record[0] {
        w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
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
pub unsafe fn fn_80acc8f0(this: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    if fn_80acb280(this, record.as_mut_ptr() as usize) != 0 {
        if crate::game::layouts::DActor::at(this as usize).facing() as u32 != record[0] {
            crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
        }
        w141_vcall(this as u32, 0xD4, crate::platform::rel(W145_TOKEN_80B76178));
        return;
    }

    let other = fn_80acb000(crate::game::layouts::DaEnMouse::at(this as usize).unk_5c0() as usize) as usize;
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
