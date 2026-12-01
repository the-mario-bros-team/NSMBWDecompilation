//! `daEnIbaramushi_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Binds the `wait_A_LmRm` clip and enters the walking holder state.
///
/// The clip is selected by `side * 5 + variant` from the table at
/// `0x80B2DF78`, attached to `+0x584`, blended with `1.0`, and the holder's
/// `+0x1C` update is run. The rate is set to `1.0`, the state byte at
/// `+0xEA8` becomes 3, and the actor's vtable `+0x9C` runs before the matrix
/// is rebuilt.
///
/// # Original
/// - Ghidra: `FUN_80a7bb00` at `0x80A7BB00` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bb00_FUN_80a7bb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with side byte `+0xEA1` and type `+0xEA4`.
///
/// # Side effects
/// Rebinds one animation, advances the holder, writes state byte 3 and
/// rebuilds the matrix.
///
/// # Safety
/// The model, animation holder and clip table must be valid.
///
/// # Confidence
/// high - the table index, blend values and vtable slots are explicit; the
/// clip-table role is inferred from the `wait_A_LmRm` string family.
pub unsafe fn fn_80a7bb00(actor: usize) {
    let side = platform::read_u8(actor + 0xEA1) as usize;
    let variant = platform::read_u8(actor + 0xEA4) as usize;
    let clip_name = platform::read_u32(crate::platform::rel(PTR_WAIT_A_LMRM_80B2DF78) + (side * 5 + variant) * 4);
    let mut clip_slot = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (actor + 0x540) as u32,
        clip_name,
    )]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        platform::read_f32(crate::platform::rel(DAT_80B2DE28)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        platform::read_f32(crate::platform::rel(DAT_80B2DDF8)) as f64,
        (actor + 0x584) as u32,
    );

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call2_f64(
        FN_80168FE0,
        platform::read_f32(crate::platform::rel(DAT_80B2DE20)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u8(actor + 0xEA8, 3);

    let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(
        platform::read_u32(class_vtable + 0x9C) as usize,
        actor as u32,
    );
    fn_80a7a030(actor);
    call1(crate::platform::rel(FN_80A7A170), actor as u32);
}

/// Per-frame walk handler of the `0xEB0`-byte actor.
///
/// The body first runs the animation update at [`fn_80a79df0`]. When the
/// footstep byte `+0xE9A` is set and the `+0xEA0` cooldown is clear, it arms a
/// `0x10`-frame cooldown, selects the `0x0800`/`0xF800` turn step from
/// `+0xEA1`, runs the side update, and plays footstep `0x1E1` through
/// [`fn_80a7ae80`]. It then advances the walk clip at `+0x584` or, when the
/// `+0xE9E` countdown is active, decrements that countdown and rebuilds the
/// matrix.
///
/// # Original
/// - Ghidra: `FUN_80a7bbf0` at `0x80A7BBF0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bbf0_FUN_80a7bbf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0xEB0`-byte actor with the walk clip at `+0x584`.
///
/// # Side effects
/// May write the cooldown, angle and timer fields; runs the holder update,
/// may play a sound and may switch to `0x80B73068`.
///
/// # Safety
/// The model, animation holders and vtable must be valid.
///
/// # Confidence
/// high - all branches, the two timer bytes and the state switch are explicit.
pub unsafe fn fn_80a7bbf0(actor: usize) {
    fn_80a79df0(actor);

    if platform::read_u8(actor + 0xE9A) != 0 && platform::read_u8(actor + 0xEA0) == 0 {
        platform::write_u8(actor + 0xEA0, 0x10);
        let step = if platform::read_u8(actor + 0xEA1) != 0 {
            0xF800u16
        } else {
            0x0800u16
        };
        platform::write_u16(actor + 0xE92, step);
        fn_80a79cc0(actor, 0, 1);
        fn_80a7ae80(actor);
    }

    if platform::read_u8(actor + 0xE9E) == 0 {
        call2_f64(
            FN_801680E0,
            platform::read_f32(crate::platform::rel(DAT_80B2DDF8)) as f64,
            (actor + 0x584) as u32,
        );
        if call1(FN_80169020, (actor + 0x584) as u32) == 0 {
            let holder_vtable = platform::read_u32(actor + 0x544) as usize;
            call1(
                platform::read_u32(holder_vtable + 0x1C) as usize,
                (actor + 0x544) as u32,
            );
            fn_80a7a030(actor);
            call1(crate::platform::rel(FN_80A7A170), actor as u32);
        } else if call1(crate::platform::rel(FN_80A7ACA0), actor as u32) == 0 {
            call2_f64(
                FN_80168FE0,
                platform::read_f32(crate::platform::rel(DAT_80B2DE20)) as f64,
                (actor + 0x584) as u32,
            );
            fn_80a7a030(actor);
            call1(crate::platform::rel(FN_80A7A170), actor as u32);
        } else {
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(DESC_80B73068) as u32,
            );
        }
    } else {
        platform::write_u8(
            actor + 0xE9E,
            platform::read_u8(actor + 0xE9E).wrapping_sub(1),
        );
        fn_80a7a030(actor);
        call1(crate::platform::rel(FN_80A7A170), actor as u32);
    }
}

/// Selects one `walk_st_*`/`walk_ed_*` clip pair from the in-REL table.
///
/// # Original
/// - Ghidra: `FUN_80a7bd30` at `0x80A7BD30` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bd30_FUN_80a7bd30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side, `+0xEA1..+0xEA3` the three
///   sub-state bytes, `+0x540` the model, `+0x544` the node holder and
///   `+0x584` the animation holder.
///
/// # Side effects
/// Computes the table entry as `0x80B2DE58 + side*0x90 + ea1*0x48 +
/// ea2*0x18 + ea3*8`, stores the `walk_ed_*` word's address in `+0x614`,
/// binds and starts the clip at rate `45.0`, refreshes `+0xE9B`/`+0xE9C`/
/// `+0xEA6`/`+0x618`, and clears the `+0xEA8` bit of the selected index.
///
/// # Safety
/// The model and both holders must be live.
///
/// # Confidence
/// medium - the index arithmetic is literal (`mulli 0x90/0x48/0x18`, `slwi 3`);
/// the field roles come from the sibling `pukupuku` block.
pub unsafe fn fn_80a7bd30(this: usize) {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let sub1 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea1() as usize;
    let sub2 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea2() as usize;
    let sub3 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea3() as usize;

    let entry = crate::platform::rel(W131_TABLE_80B2DE58) + side * 0x90 + sub1 * 0x48 + sub2 * 0x18 + sub3 * 0x08;
    let clip = platform::read_u32(entry);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_614((entry + 4) as u32);

    let anim = call2(W131_FN_8023A0B0, (this + 0x540) as u32, clip);
    let mut attach = crate::platform::GuestLocal::new( [anim]);
    call4(
        W131_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        attach.as_ptr() as u32,
        1,
    );
    call3_f64(
        W131_FN_80169F80,
        read_f32(crate::platform::rel(W131_DAT_80B2DE28)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        W131_FN_801680E0,
        read_f32(crate::platform::rel(W131_DAT_80B2DE28)) as f64,
        (this + 0x584) as u32,
    );
    w131_vt(this + 0x544, 0x1C);
    call2_f64(
        W131_FN_80168FE0,
        read_f32(crate::platform::rel(W131_DAT_80B2DE20)) as f64,
        (this + 0x584) as u32,
    );

    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9b(0);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea6(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea5());
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_618(crate::platform::rel(W131_DAT_80B2DE44) as u32);

    let rate = read_f32(crate::platform::rel(W131_DAT_80B2DE40));
    call2_f64(crate::platform::rel(W131_FN_80A7A2C0), rate as f64, this as u32);
    call2_f64(crate::platform::rel(W131_FN_80A7A360), rate as f64, this as u32);

    // 0x80A7BE54: `lbzx` from the per-side index table, then clear that bit.
    let index = platform::read_u8(crate::platform::rel(W131_TABLE_80B2DE38) + side * 2 + sub1);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8() & !(1u8 << index));
    call1(
        W131_FN_8008C380,
        (this + 0xD1C + index as usize * 0xA4) as u32,
    );
    call1(crate::platform::rel(W131_FN_80A7A030), this as u32);
    call1(crate::platform::rel(W131_FN_80A7A170), this as u32);
}

// --- 126b.3 `0x80A7C600` `daEnIbaramushi_c` sway -----------------------------

/// Advances the sway phase and publishes the antiphase `1.0 +/- 0.125*sin`
/// scale pair.
///
/// The state step runs first ([`fn_80a79df0`]), then `+0xE98` advances by `0x800`
/// (1/8 turn) and the heading `+0x100` by `0x300`. Four shared updates follow
/// (`0x8006CDE0`, [`fn_800955f0`] through the stage helper, `0x80097170` with
/// unit weight at `this+0xAC`, and the sine envelope [`fn_80a79630`] on
/// `this+0xE64`). The freshly written phase then drives
/// `+0x6AC = 1.0 + t` and `+0x6B0 = 1.0 - t`.
///
/// # Original
/// - Ghidra: `FUN_80a7c600` at `0x80A7C600` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7c600_FUN_80a7c600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnIbaramushi_c` actor; `+0xE98` the `s16` sway phase,
///   `+0x100` the `s16` heading, `+0xE64` the envelope record.
///
/// # Side effects
/// Writes `+0xE98`, `+0x100`, `+0x6AC`, `+0x6B0` and the envelope record; calls
/// the five helpers above and `0x80237BD0`.
///
/// # Safety
/// The actor and its `+0xE64` envelope record must be live.
///
/// # Confidence
/// high - the `0x800`/`0x300` steps, the unit-weight call, the `0.125` amplitude
/// and both `1.0` bases are literal; the `qr3` load is the pinned u16 widen.
pub unsafe fn fn_80a7c600(this: usize) {
    fn_80a79df0(this);

    let phase = (crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e98() as i16).wrapping_add(0x800);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e98(phase as u16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((crate::game::layouts::DBaseActor::at(this as usize).angle().x().wrapping_add(0x300) as u16) as i16);

    let _ = call1(0x8006_CDE0, this as u32);
    let _ = call1(0x8009_55F0, this as u32);
    let _ = call3_f64(0x8009_7170, 1.0, this as u32, (this + 0xAC) as u32);
    fn_80a79630(this + 0xE64);

    let sway = read_f32(crate::platform::rel(W144_F32_80B2E160))
        * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2DE24)));
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_6ac(read_f32(crate::platform::rel(W143_F32_80B2DE28)) + sway);
    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_6b0(read_f32(crate::platform::rel(W143_F32_80B2DE28)) - sway);
}

/// Advances the `0xEB0` walker's clip chain for one frame.
///
/// The actor carries two parallel clip cursors: `+0x614` walks a list of clip
/// names and `+0x618` walks the matching frame-time floats. Both point into the
/// shipped tables at `0x80B2DE58` (36 eight-byte `{start, end}` clip records)
/// and `0x80B2DE44` (the single `40.0` timing entry, terminated by the address
/// `0x80B2DE48`). The record is selected by four bytes:
///
/// ```text
/// index = +0x348 * 18 + +0xEA1 * 9 + old(+0xEA3) * 3 + old(+0xEA2)
/// ```
///
/// which is the byte arithmetic `0x24`/`0x12`/`6`/`2` of the export multiplied
/// by the record size. The body also:
///
/// * on entry to the state (`+0xE9A != 0 && +0xEA0 == 0`) seeds `+0xEA0 = 0x10`,
///   the `+0xE92` halfword step and, when the clip pointer is already at the end
///   marker, plays the landing sound `0x1E2`, the `Wm_en_landsmoke_s` effect and
///   advances the pair/row ladder (`+0xEA1` toggle, `+0xEA2`/`+0xEA3` swap,
///   `+0x348` flip) before rebinding the animation;
/// * while `+0xE9E == 0`, runs the clip/landing machine `+0xEA6` times, which
///   either plays the next name of the current list, or, once the timing cursor
///   reaches the end marker, asks [`fn_80a7ab90`] whether the ladder can advance
///   and rebinds the start clip of the newly selected record;
/// * otherwise counts `+0xE9E` down and only refreshes the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a7bec0` at `0x80A7BEC0` (1464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a7bec0_FUN_80a7bec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_19` prologue call (`0x802DCD54`); `r3` is
///   the incoming walker (`mr r23,r3`), not a helper return.
///
/// # Arguments
/// - `this`: the `0xEB0`-byte walker, passed in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x5B8`, `+0x614`/`+0x618`, `+0xE80`, `+0xE8`,
/// `+0xE92`, `+0xE9B..+0xE9E`, `+0xEA0..+0xEA3`, `+0xEA6` and `+0xEA8`; rebinds
/// animations through `0x801651F0`/`0x80169F80`/`0x801680E0`/`0x80168FE0`,
/// runs the holder's `+0x1C` and the actor's `+0x9C`/`+0xD4` virtual slots,
/// plays sound `0x1E2` and spawns `Wm_en_landsmoke_s`.
///
/// # Safety
/// The actor must be a constructed `0xEB0`-byte walker whose `0x540`/`0x544`/
/// `0x584` holders and `+0x618` clip cursor are valid, and the `+0xD1C`
/// collision boxes (stride `0xA4`) must be initialised.
///
/// # Confidence
/// medium - all 366 instructions decode and every table, name list, sound id
/// and constant was re-read from the image; the meaning of the `+0xE92` step and
/// of the `+0xEA0`/`+0xEA1`/`+0xEA2`/`+0xEA3` ladder is read from this body's
/// use only, and the `+0x618` end marker doubles as the address of `0.25f`.
pub unsafe fn fn_80a7bec0(this: usize) {
    fn_80a79df0(this);

    // observed: `lbz r24,0xEA6` - the loop count of the clip machine.
    let frames = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea6();
    let mut mode = frames;

    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9a() != 0 && crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea0() == 0 {
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea0(0x10);
        // observed: `addi r5,r0,2048` / `addi r5,r0,-2048` by the `+0xEA1` bit.
        let mut step: i32 = if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea1() != 0 {
            -0x800
        } else {
            0x800
        };
        // observed: `cmpl` of `+0x618` against `0x80B2DE48`.
        let at_end =
            crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_618() as usize == crate::platform::rel(W157_CLIP_END_80B2DE48);
        if at_end {
            step = -step;
        }
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e92(step as u16);

        if at_end {
            // observed: `lbz r0,0xE9B` / `beq` / the `+0xE80` frame restart.
            if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9b() != 0 {
                call2_f64(
                    FN_80168FE0,
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e80() as f64,
                    (this + 0x584) as u32,
                );
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9b(0);
            }
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_5b8(3);
            // observed: `addi r3,r3,1` / `rlwinm r3,r3,0,31,31`.
            let pair = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea1().wrapping_add(1) & 1;
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea1(pair);
            // observed: the `+0x348` toggle, then the `+0xEA2`/`+0xEA3` swap.
            if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                crate::game::layouts::DActor::at(this as usize).set_facing(1);
            } else {
                crate::game::layouts::DActor::at(this as usize).set_facing(0);
            }
            let old_a2 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea2();
            let old_a3 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea3();
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea3(old_a2);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea2(old_a3);
            // observed: `mulli 144` / `mulli 72` / `mulli 24` / `rlwinm 3`.
            let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            let index = side * 18 + pair as usize * 9 + old_a3 as usize * 3 + old_a2 as usize;
            // `+0x614` starts on the *end* name of the record (record + 4).
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_614((crate::platform::rel(W157_TBL_80B2DE58) + index * 8 + 4) as u32);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_618(crate::platform::rel(W157_F32_80B2DE44) as u32);
            fn_80a7a2c0(read_f32(crate::platform::rel(W157_F32_80B2DE44)) as f64, this);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(1);
            // observed: the `(side, pair)` collision-box bit and its `0xA4` box.
            let bit = platform::read_u8(crate::platform::rel(W157_TBL_80B2DE38) + side * 2 + pair as usize);
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8() & !(1u8 << bit));
            call1(FN_8008C380, (this + 0xD1C + bit as usize * 0xA4) as u32);
        } else {
            mode = 2;
            crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea6(2);
        }

        fn_80a79cc0(this, 0, 1);
        fn_80a7ae80(this);
    }

    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9e() == 0 {
        let neutral = read_f32(crate::platform::rel(W157_F32_80B2DE20));
        let smoke_scale = read_f32(crate::platform::rel(W157_F32_80B2E158));
        let smoke_lift = read_f32(crate::platform::rel(W157_F32_80B2E154));

        let mut remaining = mode as u32;
        loop {
            // observed: the landing block is gated by `+0xE9B`, the `+0xE7C`
            // countdown and the clip pointer being exactly at the end marker.
            if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9b() == 0
                && !fn_80a7a3c0(this)
                && crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_618() as usize == crate::platform::rel(W157_CLIP_END_80B2DE48)
            {
                // observed: `lfs f1,+0xE80` / `bl 0x80168080` / `stfs +0xE80`.
                let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e80(frame);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(neutral);
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(3);
                // observed: `lwz r12,0x60` / `lwz r12,0x9C` / `mtspr 9`.
                let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call1(
                    platform::read_u32(vtable + 0x9C) as usize,
                    this as u32,
                );
                crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9b(1);
                // observed: `lwz r19,-25252(0x80530000)` = `_DAT_80429D5C`.
                let sound = platform::read_u32(DAT_80429D5C);
                let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
                call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
                call4(
                    FN_80197F00,
                    sound,
                    0x1E2,
                    point.as_mut_ptr() as u32,
                    0,
                );
                // observed: the smoke point is the `(side, pair)` `0x688` record
                // with its y biased by `0x80B2E154`.
                let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                let pair = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea1() as usize;
                let bit = platform::read_u8(crate::platform::rel(W157_TBL_80B2DE38) + side * 2 + pair);
                let record = this + bit as usize * 0xC + 0x688;
                let mut smoke = crate::platform::GuestLocal::new( [0u32; 3]);
                write_f32(
                    smoke.as_mut_ptr() as usize,
                    read_f32(record),
                );
                write_f32(
                    smoke.as_mut_ptr() as usize + 4,
                    read_f32(record + 4) - smoke_lift,
                );
                write_f32(
                    smoke.as_mut_ptr() as usize + 8,
                    read_f32(record + 8),
                );
                // observed: `lbu 0x80B73158` seeds the three shared scales once.
                if platform::read_u8(crate::platform::rel(W157_DAT_80B73158)) == 0 {
                    write_f32(crate::platform::rel(W157_DAT_80B7315C), smoke_scale);
                    write_f32(crate::platform::rel(W157_DAT_80B7315C) + 4, smoke_scale);
                    write_f32(crate::platform::rel(W157_DAT_80B7315C) + 8, smoke_scale);
                    platform::write_u8(crate::platform::rel(W157_DAT_80B73158), 1);
                }
                call5(
                    FN_8016C890,
                    crate::platform::rel(W157_STR_80B4C8A4) as u32,
                    0,
                    smoke.as_mut_ptr() as u32,
                    0,
                    crate::platform::rel(W157_DAT_80B7315C) as u32,
                );
            }

            // observed: `bl 0x8006CD40` then `bl 0x80169020(+0x584)`.
            call1(FN_8006CD40, this as u32);
            let busy = call1(FN_80169020, (this + 0x584) as u32);
            if busy == 0 {
                // observed: the holder's `+0x1C` slot, then the matrix pair.
                let holder = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_544() as usize;
                call1(
                    platform::read_u32(holder + 0x1C) as usize,
                    (this + 0x544) as u32,
                );
                fn_80a7a030(this);
                fn_80a7a170(this);
            } else {
                let cursor = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_618() as usize;
                if cursor >= crate::platform::rel(W157_CLIP_END_80B2DE48) {
                    // observed: `bl 0x80A7AB90` and the `+0xD4` refusal path.
                    if fn_80a7ab90(this) == 0 {
                        w157_set_state(this, crate::platform::rel(W157_DESC_80B73028));
                    } else {
                        // observed: the start name of the current record, the
                        // `1` flag, and the `45.0`/`40.0` blend pair.
                        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
                        let pair = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea1() as usize;
                        let old_a2 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea2() as usize;
                        let old_a3 = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea3() as usize;
                        let index = side * 18 + pair * 9 + old_a2 * 3 + old_a3;
                        let record = crate::platform::rel(W157_TBL_80B2DE58) + index * 8;
                        let name = platform::read_u32(record);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_614((record + 4) as u32);
                        let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
                            (this + 0x540) as u32,
                            name,
                        ));
                        call4(
                            FN_801651F0,
                            (this + 0x584) as u32,
                            (this + 0x544) as u32,
                            ((clip.as_mut_ptr() as *mut u32)) as u32,
                            1,
                        );
                        call3_f64(
                            FN_80169F80,
                            read_f32(crate::platform::rel(W157_F32_80B2DE28)) as f64,
                            (this + 0x544) as u32,
                            (this + 0x584) as u32,
                        );
                        call2_f64(
                            FN_801680E0,
                            read_f32(crate::platform::rel(W157_F32_80B2DE28)) as f64,
                            (this + 0x584) as u32,
                        );
                        let holder = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_544() as usize;
                        call1(
                            platform::read_u32(holder + 0x1C) as usize,
                            (this + 0x544) as u32,
                        );
                        call2_f64(FN_80168FE0, neutral as f64, (this + 0x584) as u32);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9b(0);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea6(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea5());
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_618(crate::platform::rel(W157_F32_80B2DE44) as u32);
                        fn_80a7a2c0(read_f32(crate::platform::rel(W157_F32_80B2DE40)) as f64, this);
                        fn_80a7a360(read_f32(crate::platform::rel(W157_F32_80B2DE40)) as f64, this);
                        let bit = platform::read_u8(crate::platform::rel(W157_TBL_80B2DE38) + side * 2 + pair);
                        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_ea8(crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_ea8() & !(1u8 << bit));
                        call1(FN_8008C380, (this + 0xD1C + bit as usize * 0xA4) as u32);
                        fn_80a7a030(this);
                        fn_80a7a170(this);
                    }
                } else {
                    // observed: play the next name of the current list.
                    let name_cursor = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_614() as usize;
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_614((name_cursor + 4) as u32);
                    let name = platform::read_u32(name_cursor);
                    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0, (this + 0x540) as u32, name));
                    call4(
                        FN_801651F0,
                        (this + 0x584) as u32,
                        (this + 0x544) as u32,
                        ((clip.as_mut_ptr() as *mut u32)) as u32,
                        1,
                    );
                    call3_f64(
                        FN_80169F80,
                        read_f32(crate::platform::rel(W157_F32_80B2DE28)) as f64,
                        (this + 0x544) as u32,
                        (this + 0x584) as u32,
                    );
                    call2_f64(
                        FN_801680E0,
                        read_f32(crate::platform::rel(W157_F32_80B2DE28)) as f64,
                        (this + 0x584) as u32,
                    );
                    let holder = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_544() as usize;
                    call1(
                        platform::read_u32(holder + 0x1C) as usize,
                        (this + 0x544) as u32,
                    );
                    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9c() == 0 {
                        call2_f64(FN_80168FE0, neutral as f64, (this + 0x584) as u32);
                    }
                    // observed: `lfs f28,0(r19)` / `addi r0,r19,4` / `stw +0x618`.
                    let frame = read_f32(cursor);
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_618((cursor + 4) as u32);
                    fn_80a7a2c0(frame as f64, this);
                    fn_80a7a360(frame as f64, this);
                    if crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9c() != 0 {
                        let _ = fn_80a7a3c0(this);
                    }
                    crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9c(0);
                    fn_80a7a030(this);
                    fn_80a7a170(this);
                }
            }

            // observed: `addic. r24,r24,-1` / `bc 4,2` back to the block entry.
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    } else {
        // observed: `addi r0,r3,-1` / `stb` then only the matrix pair.
        let next = crate::game::layouts::DaEnIbaramushi::at(this as usize).unk_e9e().wrapping_sub(1);
        crate::game::layouts::DaEnIbaramushi::at(this as usize).set_unk_e9e(next);
        fn_80a7a030(this);
        fn_80a7a170(this);
    }
}
