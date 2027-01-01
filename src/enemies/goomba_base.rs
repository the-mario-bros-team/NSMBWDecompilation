//! `daEnKuriboBase_c`: 12 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DaEnKuriboBase};

/// Probes the ground under the scene and reports whether the quicksand cell is
/// there.
///
/// The gate `0x80070CB0(this + 0x1EC)` first asks the `+0x1EC` sub-object
/// whether any bit of its `+0x88 & 0x1FE000` field is live; while that field is
/// clear the body returns `0` without touching the map. Otherwise the position
/// `0x8006CED0(&vec, this)` is resolved and its first two components are looked
/// up twice with the scene selector byte `+0x38F`: `0x80070BA0` returns the
/// flag word and `0x80070BF0` the cell word. The probe succeeds when the flag
/// word has bit `0x8000` set and the cell word reports type `3` in bits
/// `16..23`.
///
/// # Original
/// - Ghidra: `FUN_800319a0` at `0x8003_19A0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800319a0_FUN_800319a0.c`
/// - observed: `bl 0x80070cb0` / `cmpi` guard, then the same two lookups and
///   the same `0x8000` + cell-type-3 test as [`sand_effect_set`].
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC`, the `+0x1EC` sub-object and
///   the selector byte at `+0x38F`.
///
/// # Returns
/// `1` on the quicksand cell, `0` otherwise (and always `0` while the
/// `+0x1EC` gate is clear).
///
/// # Side effects
/// Reads the two cell tables inside the object at `SDA_BASE - 0x58B0` through
/// `0x80070BA0`/`0x80070BF0`. No writes.
///
/// # Safety
/// `this` must be readable at the listed offsets and both lookup tables must be
/// initialised.
///
/// # Confidence
/// high - every branch and bit test is literal; `// inferred:` the
/// "quicksand cell" reading comes from the spawn that the sibling body
/// [`da_en_kuribo_base_ryusa_effect`] performs with the same lookup pair, not from this body.
pub unsafe fn da_en_kuribo_base_check_ryusa(this: usize) -> u32 {
    let act = DActor::at(this);
    if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) != 0 {
        let mut position = crate::platform::GuestLocal::new([0.0f32; 3]);
        let position_ptr = position.as_mut_ptr() as usize;
        platform::call2(D_BASE_ACTOR_GET_CENTER_POS, p32(position_ptr), p32(this));

        // observed: both lookups re-read the same two words from the buffer.
        let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;
        let flag_word = call_2f_1u(D_BC_GET_UNIT_TYPE, position[0], position[1], selector);
        let cell_word = call_2f_1u(D_BC_GET_UNIT_KIND, position[0], position[1], selector);

        if (flag_word & 0x8000) != 0 && ((cell_word >> 16) & 0xFF) == 3 {
            return 1;
        }
    }
    0
}

/// Spawns `"Wm_en_quicksand"` through virtual slot `+0xA0` of the `+0x720`
/// member object.
///
/// `0x8006CED0(&vec, this)` resolves the scene position, and the three-`f32`
/// record handed to the virtual call is `{x, y, 5500.0}` - the two components
/// straight from the buffer and the `z` from `SDA2_BASE - 0x7BA4`. The call is
/// `(this + 0x720, "Wm_en_quicksand", 0, &record, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80031a30` at `0x8003_1A30` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031a30_FUN_80031a30.c`
/// - observed: `lfs r0,0xffff845c(r2)` loads `5500.0` into the third slot; the
///   export names it `*(unaff_r2 + -0x7ba4)` because the SDA2 word is a plain
///   `lfs` rather than a labelled constant.
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC` and the effect owner at
///   `+0x720`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through `*(this + 0x720) + 0xA0`, which spawns the effect
/// in the owning effect manager.
///
/// # Safety
/// `this` must be readable at `+0xAC` and `+0x720` must hold a live object
/// whose vtable entry `+0xA0` accepts the six-operand signature above.
///
/// # Confidence
/// high - all six operands and the `5500.0` height are literal; `// inferred:`
/// the "spawn effect" role comes from the quicksand archive name.
pub unsafe fn da_en_kuribo_base_ryusa_effect(this: usize) {
    let kuribo_base = DaEnKuriboBase::at(this);
    let mut position = crate::platform::GuestLocal::new([0.0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call2(D_BASE_ACTOR_GET_CENTER_POS, p32(position_ptr), p32(this));

    let mut point = crate::platform::GuestLocal::new([position[0], position[1], read_f32(F32_SDA2_7BA4_B)]);
    let point_ptr = point.as_mut_ptr() as usize;
    let method = vtable_method(kuribo_base.unk_720_addr() as usize, 0, 0xA0);
    platform::call6(
        method,
        p32(kuribo_base.unk_720_addr() as usize),
        p32(S_WM_EN_QUICKSAND_B),
        0,
        p32(point_ptr),
        0,
        0,
    );
}

/// Writes the object's `+0xB4` `z`: on the ground, or a fixed off-ground value.
///
/// While the selector byte `+0x38F` is clear the body adds the ground offset
/// for the player `+0x391` (the three-word table at `0x8042BB20`, no bounds
/// check) to the `+0x5EC` height and stores the sum. With `+0x38F` set it
/// instead stores the plain `SDA2_BASE - 0x7BA0` constant (`-2500.0`).
///
/// # Original
/// - Ghidra: `FUN_80031b30` at `0x8003_1B30` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031b30_FUN_80031b30.c`
/// - observed: `lis r4,0x8043` / `addi r4,r4,-17632` is `0x8042BB20`;
///   `lfsx f0,r4,r0` with `r0 = +0x391 * 4`.
///
/// # Arguments
/// - `this`: scene with the height at `+0x5EC`, the destination `+0xB4`, the
///   mode byte `+0x38F` and the player byte `+0x391`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `stfs` to `+0xB4`.
///
/// # Safety
/// `this` must be writable at `+0xB4` and readable at `+0x38F`, `+0x391` and
/// `+0x5EC`; `TABLE_GROUND_Z_B` must be readable.
///
/// # Confidence
/// high - two branches, one `lfsx`, one `fadds`, one `stfs`; `// inferred:` the
/// "ground height versus off-ground" reading comes from the `-2500.0` fallback
/// and the table values `1500.0`/`-2500.0`/`1.0`.
pub unsafe fn da_en_kuribo_base_set_layer_pos(this: usize) {
    if crate::game::layouts::DActor::at(this as usize).layer() == 0 {
        let index = platform::read_u8(this + DActor::OFFSET_UNK_391) as usize;
        let offset = read_f32(TABLE_GROUND_Z_B + index * 4);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DaEnKuriboBase::at(this as usize).unk_5ec() + offset);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(F32_SDA2_7BA0_B));
    }
}

/// Builds the ten-word hit record at `+0x414` and plays the hit sound.
///
/// Five steps, all literal:
/// 1. `x` and `y` are the scene position `+0xAC`/`+0xB0`; the side flag is
///    `!(x - *(this + 0xB8) >= 0.0)` - `1` when the shifted `x` is below the
///    `SDA2_BASE - 0x7BA8` zero, `0` otherwise (unordered counts as below,
///    which is what the original `fcmpo` + `cror` + `cntlzw` sequence yields);
/// 2. `0x800954D0(this, {x, y, 5500.0})` spawns `"Wm_en_hit"` at that point;
/// 3. the sound handle `*(r13 - 0x5924)` receives
///    `0x80197F00(handle, 0x17B, &screen_record, 0)` where `screen_record` is
///    the eight-byte projection of `this + 0xAC` built by `0x8006A4B0`;
/// 4. the record fields are written: the side-dependent `±1.5` colour
///    (`0x8042C1B0[side]`), the three `SDA2_BASE - 0x6DAC/-0x6DA8/-0x6DB0`
///    words (`3.9`, `-4.0`, `-0.24375`) at `+0x418..+0x420`, and the three
///    words `0x802EE640/+0x14/+0x18` (`0x80357BF4`, `-1`, `-1`) at
///    `+0x424..+0x42C`;
/// 5. `+0x432` is set to `1`, then `+0x430` receives the side flag and `+0x431`
///    the byte at `0x802EE64D` (`0xFF`).
///
/// # Original
/// - Ghidra: `FUN_80031b70` at `0x8003_1B70` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031b70_FUN_80031b70.c`
/// - observed: the export folds the side flag into
///   `countLeadingZeros((uint)(T <= local_50 - *(float *)(param_1 + 0xb8)))`,
///   i.e. `1` when the comparison fails; the `psq_st`/`psq_l` pairs are plain
///   `f31`/`f30`/`f29` saves with `GQR0 = 0` and carry no value.
/// - observed: the eight-byte record produced by `0x8006A4B0` is only two
///   `f32`; the four words of `0x802EE630` copied to the stack at `0x28..0x34`
///   and the stores emitted after the callee-save restores in the tail are dead
///   and are not reproduced.
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`, the `+0xB8` offset,
///   the hit record at `+0x414..+0x432` and the selector byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One hit-effect spawn, one sound event, and eleven stores into the scene.
///
/// # Safety
/// `this` must be readable/writable at the listed offsets; the SDA2 words, the
/// `0x8042C1B0` colour pair, the `0x802EE630` record and the sound handle must
/// be valid.
///
/// # Confidence
/// medium - every store, both calls and the side computation are literal; the
/// field roles (colour, knockback triple, descriptor pointer) are inferred from
/// the sibling hit bodies (`fn_8002...` uses the same three SDA2 words as
/// "colour words"), not from this body.
pub unsafe fn da_en_kuribo_base_set_death_info_hasami(this: usize) {
    let body = DBaseActor::at(this);
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let below = !((x - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x()) >= read_f32(F32_SDA2_7BA8_B));
    let side = below as usize;

    // observed: r1+0x18..+0x20 = {x, y, 5500.0}; r1+0x10 holds a dead copy.
    let mut hit = crate::platform::GuestLocal::new([x, y, read_f32(F32_SDA2_7BA4_B)]);
    let hit_ptr = hit.as_mut_ptr() as usize;
    platform::call2(FN_800954D0_B, p32(this), p32(hit_ptr));

    // observed: the sound record is the two-float projection of +0xAC..+0xB0.
    let manager = platform::read_u32(G_SDA_5924_B);
    let mut screen = crate::platform::GuestLocal::new([0.0f32; 2]);
    let screen_ptr = screen.as_mut_ptr() as usize;
    platform::call2(D_AUDIO_CVT_SND_OBJCT_POS, p32(screen_ptr), p32(body.pos().addr as usize));
    platform::call4(FN_80197F00_B, manager, 0x17B, p32(screen_ptr), 0);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(read_f32(TABLE_HIT_COLOURS + side * 4));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(F32_SDA2_6DAC));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(F32_SDA2_6DB0));
    crate::game::layouts::DEn::at(this as usize).set_death_state(crate::game::layouts::AgTblTableEffectDescB::at(TABLE_EFFECT_DESC_B).word_10());
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(crate::game::layouts::AgTblTableEffectDescB::at(TABLE_EFFECT_DESC_B).word_14());
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(crate::game::layouts::AgTblTableEffectDescB::at(TABLE_EFFECT_DESC_B).word_18());
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(crate::game::layouts::AgTblTableEffectDescB::at(TABLE_EFFECT_DESC_B).word_1d_u8());
}

/// Classifies the two ground cells either side of the object into `+0x1E7`.
///
/// The horizontal centre is `*(this + 0xAC) + *(this + 0x164)` and the half
/// width is `*(this + 0x16C) + 3.0` (`SDA2_BASE - 0x7B9C`); the vertical
/// coordinate is `*(this + 0xB0) + *(this + 0x168)`. Both `centre ± width` are
/// looked up with the selector `+0x38F`. A side "hits" when `0x80070BA0` reports
/// bit `0x400` and `0x80070BF0`'s low byte is at least `2`. If neither side
/// hits, `+0x1E7` becomes `3`; if one of them does, it becomes `1` or `2`
/// depending on whether the player byte `+0x391` is zero.
///
/// # Original
/// - Ghidra: `FUN_80031cc0` at `0x8003_1CC0` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031cc0_FUN_80031cc0.c`
/// - observed: the four `ldexpf` fragments and `unaff_GQR0` tests in the export
///   are the `psq_st`/`psq_l` saves of `f31`/`f30`/`f29` with `GQR0 = 0`; the
///   "removing unreachable block" warnings are the duplicated epilogue.
/// - observed: the reproduced branch order is the inverted `fcmpo` pair
///   `bc 12,2` / `bc 4,0` around `cmpli r30,2` / `cmpli r3,2`, which is
///   `(right_hit || left_hit)`.
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC`/`+0xB0`, the offsets at
///   `+0x164..+0x16C`, the selector byte `+0x38F`, the player byte `+0x391`
///   and the destination `+0x1E7`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four cell lookups and one byte store at `+0x1E7`.
///
/// # Safety
/// `this` must be readable at the listed offsets and writable at `+0x1E7`, and
/// the two lookup tables inside the object at `SDA_BASE - 0x58B0` must be
/// initialised.
///
/// # Confidence
/// medium - the arithmetic, the four calls and the two-level branch are literal;
/// `// inferred:` the "cell type < 2 means no ground" reading of the second
/// lookup is taken from the neighbouring probe bodies, which use the same two
/// lookups with a different bit test.
pub unsafe fn da_en_kuribo_base_set_cc_line(this: usize) {
    let act = DActor::at(this);
    let half_width = read_f32(F32_SDA2_7B9C_B) + crate::game::layouts::DActor::at(this as usize).cc().unk_24();
    let centre_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DActor::at(this as usize).cc().unk_1c();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DActor::at(this as usize).cc().unk_20();
    let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;

    let right_flag = call_2f_1u(D_BC_GET_UNIT_TYPE, centre_x + half_width, y, selector);
    let right_cell = call_2f_1u(D_BC_GET_UNIT_KIND, centre_x + half_width, y, selector) as u8;
    let left_flag = call_2f_1u(D_BC_GET_UNIT_TYPE, centre_x - half_width, y, selector);
    let left_cell = call_2f_1u(D_BC_GET_UNIT_KIND, centre_x - half_width, y, selector) as u8;

    let right_hit = (right_flag & 0x400) != 0 && right_cell >= 2;
    let left_hit = (left_flag & 0x400) != 0 && left_cell >= 2;
    if right_hit || left_hit {
        if !act.unk_391() {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(1);
        } else {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(2);
        }
    } else {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(3);
    }
}

/// Binds the `"walk"` clip to the `+0x584` holder, blends it, and starts the
/// `+0x5C0` part animation at a random frame.
///
/// Sequence (observed, in order):
///
/// 1. `0x8023A0B0(+0x540, r13 - 0x7DE8)` resolves the clip handle; the SDA
///    string at `r13 - 0x7DE8` is `0x80427898`, the four bytes `"walk"`.
/// 2. `0x801651F0(+0x584, +0x544, &handle, 0)` binds it without looping.
/// 3. `0x80169F80(2.0, +0x544, +0x584)` blends the clip in at `2.0`.
/// 4. `0x801680E0(2.0, +0x584)` sets the holder's playback rate.
/// 5. `0x80169F80(0.0, +0x544, +0x5C0)` binds the second part at `0.0`.
/// 6. `0x80166F10(1.0, +0x5C0, 0)` sets its rate to `1.0`.
/// 7. `0x80166F40(+0x5C0, 0, 0)` clears its `+0x34` state byte.
/// 8. `0x80166EF0((f32)0x800B2EE0(0xB4), +0x5C0, 0)` sets a start frame drawn
///    from `[0, 180)`.
///
/// # Original
/// - Ghidra: `FUN_80031df0` at `0x80031DF0` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031df0_FUN_80031df0.c`
/// - observed: the prologue (`stwu r1,-0x20`, `mfspr`, `stw r31`) and the
///   single `blr` at `0x80031EB0` give a real extent of `0xC4` = 196 bytes,
///   exactly the manifest size.
/// - observed: the frame immediate is built by `li r3,0xB4` /
///   `bl 0x800b2ee0`, then the classic unsigned `2^52` conversion
///   (`lis r0,0x4330` / `stw` / `lfd 0xffff8470(r2)` / `fsubs`), i.e.
///   `(f32)(u32)result`; `0x8042B4F0` holds `0x4330000000000000`.
/// - observed: `lfs r1,0xffff8468(r2)` (2.0), `lfs r1,0xffff8458(r2)` (0.0)
///   and `lfs r1,0xffff846c(r2)` (1.0) load the three blend constants.
///
/// # Arguments
/// - `actor`: the live actor; `+0x540` is the model bank, `+0x544`/`+0x5C0`
///   the two part objects and `+0x584` the clip holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves and binds the `"walk"` clip, copies two blend values, sets two
/// rates and one state byte, and advances the shared LCG record once.
///
/// # Safety
/// `actor` must be live and the model bank, both part objects and the holder
/// must be initialised.
///
/// # Confidence
/// high - every call target, offset and constant is literal; the only
/// inference is the `"walk"` identity, which the SDA bytes at `0x80427898`
/// spell out directly.
///
/// # Note
/// The two `0x80169F80`/`0x801680E0` callees read `f1` as a *double*
/// (`stfd r31` / `fmr f31,f1` in their prologues) while the caller loads the
/// constant with `lfs`, so the original passes the 32-bit pattern into a
/// 64-bit slot. The reconstruction keeps the numeric value and widens it
/// (`read_f32(..) as f64`), which is the convention already used by
/// [`da_en_jimen_pakkun_base_set_anm`] and by `crate::game::enemies` for the same callee.
pub unsafe fn da_en_kuribo_base_set_walk_anm(actor: usize) {
    let kuribo_base = DaEnKuriboBase::at(actor);
    let handle = crate::platform::GuestLocal::new( platform::call2(RES_FILE_GET_RES_ANM_CHR, kuribo_base.unk_540_addr(), p32(SDA_BASE - 0x7DE8)));
    platform::call4(
        ANM_CHR_SET_ANM,
        kuribo_base.unk_584_addr(),
        kuribo_base.unk_544_addr(),
        p32((handle.as_ptr() as *const u32) as usize),
        0,
    );
    w205f_call_f64_u32x2(
        MDL_SET_ANM,
        read_f32(F32_SDA2_7B98_C) as f64,
        kuribo_base.unk_544_addr(),
        kuribo_base.unk_584_addr(),
    );
    let _ = call_f64_u32(BANM_SET_RATE, read_f32(F32_SDA2_7B98_C) as f64, kuribo_base.unk_584_addr());
    w205f_call_f64_u32x2(
        MDL_SET_ANM,
        read_f32(F32_SDA2_7BA8_C) as f64,
        kuribo_base.unk_544_addr(),
        kuribo_base.unk_5c0_addr(),
    );
    w205f_call_f64_u32x2(
        FN_80166F10_C,
        read_f32(F32_SDA2_7B94_C) as f64,
        kuribo_base.unk_5c0_addr(),
        0,
    );
    let _ = platform::call3(FN_80166F40_C, kuribo_base.unk_5c0_addr(), 0, 0);
    let frame = platform::call1(FN_800B2EE0_C, 0xB4) as f32;
    w205f_call_f64_u32x2(ANM_TEX_PAT_SET_FRAME, frame as f64, kuribo_base.unk_5c0_addr(), 0);
}

/// Releases both part objects through their virtual destructors.
///
/// Slot `+0x1C` of the `+0x544` object's vtable is called with the object
/// itself, then slot `+0x14` of the `+0x5C0` object's vtable. This is the
/// teardown counterpart of the bind sequence in [`da_en_kuribo_base_set_walk_anm`].
///
/// # Original
/// - Ghidra: `FUN_80032300` at `0x80032300` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80032300_FUN_80032300.c`
/// - observed: `lwz r12,0x544(r3)` / `lwz r12,0x1c(r12)` / `mtctr` /
///   `bcctr` with `r3 = r3 + 0x544`, then `lwz r12,0x5c0(r31)` /
///   `lwz r12,0x14(r12)` / `bcctr` with `r3 = r31 + 0x5C0`. The only `blr` is
///   `bcctr` with `r3 = r31 + 0x5C0`. The terminal `blr` is at `0x8003234C`,
///   so the real extent is `0x50` = 80 bytes, exactly the manifest size.
///
/// # Arguments
/// - `this`: object owning both parts at `+0x544` and `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual destructor calls; whatever they release is owned elsewhere.
///
/// # Safety
/// Both members must hold live objects with readable vtables.
///
/// # Confidence
/// high - the two vtable offsets, the two receiver adjustments and the call
/// order are literal.
pub unsafe fn da_en_kuribo_base_play_walk_anm(this: usize) {
    let kuribo_base = DaEnKuriboBase::at(this);
    let release_a = vtable_method(this, 0x544, 0x1C);
    platform::call1(release_a, p32(kuribo_base.unk_544_addr() as usize));
    let release_b = vtable_method(this, 0x5C0, 0x14);
    platform::call1(release_b, p32(kuribo_base.unk_5c0_addr() as usize));
}

/// Release wrapper for the `0x8015F800` sub-object.
///
/// The same skeleton as [`s_f_state_virtual_id_da_en_bros_base_destruct`]: run `0x8015F800(this, 0)`, then free
/// a positive `mode`. The original repeats the null test inside the taken
/// branch (`cmpi`/`beq` at `0x80032EB0` and `0x80032EB4`) because the test is
/// the inlined body's own guard; it is reproduced.
///
/// # Original
/// - Ghidra: `FUN_80032e90` at `0x80032E90` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80032e90_FUN_80032e90.c`
/// - observed: the terminal `blr` is at `0x80032EE8`, so the real extent is
///   `0x5C` = 92 bytes, exactly the manifest size. The twin
///   [`s_f_state_virtual_id_da_en_bros_base_destruct`] is also 92 bytes and carries the same extra branch.
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `mode`: `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One release and, for a positive `mode`, one free.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - the same three instructions as the translated `0x8001D710` /
/// `0x8001F380` / [`s_f_state_virtual_id_da_en_bros_base_destruct`], including the redundant inner branch.
pub unsafe fn s_f_state_virtual_id_da_en_kuribo_base_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        if this != 0 {
            platform::call2(S_STATE_ID_DT, p32(this), 0);
        }
        if mode > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks up to five links of the `+0x30` chain, then recurses.
///
/// At each level the *child* at `+0x30` is probed through its own virtual slot
/// `+0x0C`; a non-zero answer returns the current node. When all five probes
/// answer zero the body recurses on the fifth node's `+0x30`, so the search
/// depth is unbounded exactly as in the original.
///
/// # Original
/// - Ghidra: `FUN_80032fe0` at `0x80032FE0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80032fe0_FUN_80032fe0.c`
/// - observed: the export prints the nested `if` chain ending in
///   `param_1 = FUN_80032fe0(*(param_1 + 0x30))`; the terminal `blr` is at
///   `0x800330BC`, so the real extent is `0xE0` = 224 bytes, exactly the
///   manifest size.
/// - observed: probe sites `0x80032FF4`, `0x80033018`, `0x8003303C`,
///   `0x80033060` and `0x80033084`; the five non-zero arms all converge on
///   `0x800330A0`/`0x800330A8`, `mr r3,r31`.
///
/// # Arguments
/// - `node`: start of the chain.
///
/// # Returns
/// The first node whose child's `+0x0C` slot answers non-zero, or, when five
/// links answer zero first, the result of the same search from the fifth
/// child.
///
/// # Side effects
/// One virtual call per link visited; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word, and each of those
/// words must point at an object with a readable vtable.
///
/// # Confidence
/// high - word-for-word identical to [`s_f_state_virtual_id_da_en_bros_base_super_id`] (same five probes, same
/// tail recursion, same `mr r3,r31` returns).
pub unsafe fn s_f_state_virtual_id_da_en_kuribo_base_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let keep = platform::call1(vtable_method(child, 0, 0x0C), p32(child));
        if keep != 0 {
            return current;
        }
        // 0x80033010: `+0x30` is loaded again after the probe.
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }

    // Recursion head: the fifth child, the last one tested (`lwz r3,0x30(r31)`
    // at `0x80033094` with r31 = its parent, then `bl 0x80032fe0`).
    platform::in_frame(0x8003_2FE0u32, || s_f_state_virtual_id_da_en_kuribo_base_super_id(current))
}

/// Compares the tail of `name` after the first `':'` against this object's
/// current name, taken from virtual slot `+0x20`.
///
/// The argument is advanced past its separator only when a separator exists;
/// the object's name is *always* advanced by one, so a candidate name without
/// a `':'` is compared from its second character onward. The two tails are
/// then compared through `0x802E1AB4` and equality is returned.
///
/// # Original
/// - Ghidra: `FUN_800330c0` at `0x800330C0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800330c0_FUN_800330c0.c`
/// - observed: `li r4,0x3A` / `bl 0x802e1c40` with the guard at
///   `0x800330E8`, the `+0x20` virtual call with `r3 = r30` at `0x800330F4`,
///   then `addi r3,r3,1` with no null test at `0x80033114` and
///   `bl 0x802e1ab4`; `li r3,1` / `li r3,0` at `0x80033124`/`0x8003312C`.
///   The terminal `blr` is at `0x80033144`, so the real extent is `0x88` = 136
///   bytes, exactly the manifest size.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns its name.
/// - `name`: needle name, a NUL-terminated string.
///
/// # Returns
/// `true` when the two `':'` tails compare equal.
///
/// # Side effects
/// One virtual call and two string walks; no writes.
///
/// # Safety
/// `name` and the name returned by slot `+0x20` must be readable
/// NUL-terminated strings.
///
/// # Confidence
/// medium - byte-identical to the translated [`s_f_state_id_da_en_bros_base_is_same_name`] apart from the
/// three `bl` displacements (three words differ), so the sequence is proven;
/// the string-helper identities are inferred from this call shape only.
pub unsafe fn s_f_state_id_da_en_kuribo_base_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(STRRCHR, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, current, 0x3A);
    platform::call2(STRCMP, tail.wrapping_add(1), key as u32) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// The raw words are `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
/// `bl 0x802dcbfc` / `ori r0,r0,0`: the first operand travels in `r5` *and*
/// selects the interface descriptor `a + 0x18` in `r12`, while the second
/// operand is passed twice (`r3` and `r4`).
///
/// # Original
/// - Ghidra: `FUN_80033180` at `0x80033180` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033180_FUN_80033180.c`
/// - observed: the decompiled body prints `FUN_802dcbfc(param_2, param_2,
///   param_1)` because the export drops the `r12` operand. The `blr` at
///   `0x800331AC` gives a real extent of `0x30` = 48 bytes, exactly the
///   manifest size.
///
/// # Arguments
/// - `a`: object whose interface table lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` performs; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - byte-identical to the translated [`s_f_state_id_da_en_dpakkun_execute_state`] apart from the `bl`
/// displacement.
///
/// # Note
/// `interface_call` models the `r12` selector directly; the `+0x18` interface
/// offset is the third argument.
pub unsafe fn s_f_state_id_da_en_kuribo_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to `0x802DCBFC` with the interface at `a + 0x24`.
///
/// Twin of [`s_f_state_id_da_en_kuribo_base_execute_state`]; the only difference is `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_800331b0` at `0x800331B0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800331b0_FUN_800331b0.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` /
///   `bl 0x802dcbfc`; the `blr` at `0x800331DC` gives a real extent of `0x30`
///   = 48 bytes, exactly the manifest size.
///
/// # Arguments
/// - `a`: object whose interface table lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` performs; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - byte-identical to the translated [`s_f_state_id_da_en_dpakkun_finalize_state`] apart from the `bl`
/// displacement.
pub unsafe fn s_f_state_id_da_en_kuribo_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
