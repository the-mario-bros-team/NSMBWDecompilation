//! `daEnDfpakkun_c`: 14 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DaEnDfpakkun};

/// Constructs the fire-pipe (`dokan_fire`) actor: shared base, five members,
/// and the four vtable chains.
///
/// Store order matters - `+0x60` receives the base vtable first and the derived
/// one second, and `+0x718` receives `0x803295D8` first and `0x803033F0` after
/// `0x8016A5E0` has built the member. `+0x6D8` is the member whose vtable slot
/// `+0x08` is [`da_en_dpakkun_base_c_node_callback_destruct`], `+0x718` the one whose slot `+0x08` is
/// [`m3d_anm_chr_blend_destroy`].
///
/// # Original
/// - Ghidra: `FUN_800281c0` at `0x800281C0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800281c0_FUN_800281c0.c`
///
/// # Arguments
/// - `this`: zeroed storage for the actor; writable through `+0x72C`.
///
/// # Returns
/// `this`, so the caller can chain construction.
///
/// # Side effects
/// Writes seven vtables/words, zeroes `+0x540`, `+0x71C` and `+0x720`, and
/// calls six member constructors plus the shared base constructor.
///
/// # Safety
/// `this` must be writable through `+0x72C` and the member constructors must
/// accept the listed member addresses.
///
/// # Confidence
/// high - every store, offset and vtable word is literal; `// inferred:` the
/// `dokan_fire` class name comes from the `"dokan_fire_*"` animation names
/// bound by [`da_en_dfpakkun_set_move_anm`] and [`da_en_dfpakkun_set_search_anm`] on this same object.
pub unsafe fn da_en_dfpakkun_construct(this: usize) -> usize {
    let dfpakkun = DaEnDfpakkun::at(this);
    // observed: the callee reads `this` from `r3`, so it is passed explicitly
    // even though Ghidra types `0x80094E80` as taking no argument.
    platform::call1(D_EN_CT, p32(this));
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, VT_DOKAN_FIRE_BASE_60);
    platform::call1(D_HEAP_ALLOCATOR_CT, p32(dfpakkun.unk_524_addr() as usize));
    dfpakkun.set_unk_540(0);
    platform::call1(MDL_CT, p32(dfpakkun.unk_544_addr() as usize));
    platform::call1(FANM_CT, p32(this + DaEnDfpakkun::OFFSET_UNK_584));
    dfpakkun.set_unk_584(VT_DOKAN_FIRE_MODEL);
    platform::call1(D_CC_CT, p32(dfpakkun.unk_600_addr() as usize));
    dfpakkun.set_unk_6d8(VT_DOKAN_FIRE_6D8);
    dfpakkun.set_unk_6dc(p32(this));
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, VT_DOKAN_FIRE_BASE_60_FINAL);
    platform::call1(FANM_CT, p32(this + DaEnDfpakkun::OFFSET_UNK_6E0));
    dfpakkun.set_unk_6e0(VT_DOKAN_FIRE_MODEL);
    dfpakkun.set_unk_718(VT_DOKAN_FIRE_718_FIRST);
    dfpakkun.set_unk_71c(0);
    dfpakkun.set_unk_720(0);
    platform::call1(M_ALLOCATOR_CT, p32(dfpakkun.unk_724_addr() as usize));
    dfpakkun.set_unk_718(VT_DOKAN_FIRE_718);
    this
}

/// Lazily builds the four cardinal direction pairs, then stores the selected
/// direction scaled by a per-index sign factor into `+0xE8`, `+0xEC`, `+0xF0`.
///
/// The first call fills `TABLE_DOKAN_DIRECTION` with the four pairs
/// `(0, 1)`, `(0, -1)`, `(1, 0)`, `(-1, 0)` and sets the guard byte. Every call
/// then reads the pair selected by `+0x6A8`, multiplies both components by
/// `TABLE_DIRECTION_SIGN[direction]`, and writes them to `+0xE8`/`+0xEC`; the
/// third component is always the `0.0` constant.
///
/// # Original
/// - Ghidra: `FUN_800286f0` at `0x800286F0` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800286f0_FUN_800286f0.c`
///
/// # Arguments
/// - `this`: object with the pair index at `+0x6A8` and the vector at `+0xE8`.
/// - `direction`: index `0..3` into `TABLE_DIRECTION_SIGN`; `2` is `0.0` and
///   therefore zeroes the vector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call, eight `f32` stores to `TABLE_DOKAN_DIRECTION` plus the
/// guard byte; every call writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `this` must be writable at `+0xE8..+0xF0`; `direction` must be `0..3` and
/// `+0x6A8` must be `0..3` (both indices are used unguarded, as in the
/// original).
///
/// # Confidence
/// medium - the guard, the eight stores, the two indices and the sign multiply
/// are literal; `// inferred:` the pairs look like a cardinal direction table
/// and the vector like a velocity/heading, but nothing in the body proves it.
pub unsafe fn da_en_dfpakkun_set_move_speed(this: usize, direction: u32) {
    let dfpakkun = DaEnDfpakkun::at(this);
    if platform::read_u8(G_SDA_5A28) == 0 {
        let zero = platform::read_f32(F32_SDA2_7CD0);
        let one = platform::read_f32(F32_SDA2_7CDC);
        let minus_one = platform::read_f32(F32_SDA2_7CCC);
        // observed: the eight stores, in shipped order.
        let pairs = [
            zero, one,       // (0, 1)
            zero, minus_one, // (0, -1)
            one, zero,       // (1, 0)
            minus_one, zero, // (-1, 0)
        ];
        let mut i = 0;
        while i < pairs.len() {
            crate::game::layouts::AgTblTableDokanDirection::at(TABLE_DOKAN_DIRECTION).set_item_0_f32(i as usize, pairs[i]);
            i += 1;
        }
        platform::write_u8(G_SDA_5A28, 1);
    }

    let pair_index = dfpakkun.unk_6a8() as usize;
    let sign = crate::game::layouts::AgTblTableDirectionSign::at(TABLE_DIRECTION_SIGN).item_0_f32(direction as usize);
    let x = platform::read_f32(TABLE_DOKAN_DIRECTION + pair_index * 8);
    let y = platform::read_f32(TABLE_DOKAN_DIRECTION + pair_index * 8 + 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(sign * x);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(sign * y);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(F32_SDA2_7CD0));
}

/// Binds the `"dokan_fire_st"` animation to both model records of the actor.
///
/// Both records get the same model handle from `0x80239E30`; each record is
/// then bound through `0x801651F0`, its virtual slot `+0x34` is called once,
/// and the model handle is pushed through virtual slot `+0x50` at index `0`
/// (first record) and `6`, `1`, `2` (second record). The playback rates are
/// applied by `0x801656C0` at rate `1.0`, and the scale is finally applied to
/// the model record by `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_80028780` at `0x80028780` (424 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80028780_FUN_80028780.c`
///
/// # Arguments
/// - `this`: the actor built by [`da_en_dfpakkun_construct`].
/// - `scale`: `f32` scale forwarded to `0x80169F80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds two animation records, four virtual slot `+0x50` writes, two rate
/// applications and one scale application.
///
/// # Safety
/// The members at `+0x540`, `+0x544`, `+0x584`, `+0x6E0` and `+0x718` must be
/// constructed and the archive at `+0x540` must hold `"dokan_fire_st"`.
///
/// # Confidence
/// medium - the strings, the four virtual indices and every operand are
/// literal; the frame layout of the saved `f31` is Ghidra's `psq_st` artefact
/// (see `docs/COVERAGE_WAVE203_LANED.md`) and contributes no arithmetic.
pub unsafe fn da_en_dfpakkun_set_move_anm(this: usize, scale: f32) {
    let dfpakkun = DaEnDfpakkun::at(this);
    let model = platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(G_SDA_7E28));

    let mut animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(S_DOKAN_FIRE_ST)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(animation.as_mut_ptr() as usize),
        1,
    );
    let first = dfpakkun.unk_6e4() as usize;
    platform::call1(vtable_method(first, 0, 0x34), p32(first));
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(first, 0, 0x50),
        p32(first),
        p32(slot.as_mut_ptr() as usize),
        0,
        1,
    );

    let mut second_animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(S_DOKAN_FIRE_ST)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(second_animation.as_mut_ptr() as usize),
        1,
    );
    let second = dfpakkun.unk_588() as usize;
    platform::call1(vtable_method(second, 0, 0x34), p32(second));
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        6,
        1,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        1,
        1,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        2,
        1,
    );

    call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(F32_SDA2_7CDC),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        0,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
    );
    call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(F32_SDA2_7CDC),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        1,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
    );
    call_f32_2u(
        MDL_SET_ANM,
        scale,
        p32(dfpakkun.unk_544_addr() as usize),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
    );
}

/// Binds `"dokan_fire_neck"` and `"dokan_fire_wait"`, then applies the two
/// scales to the animation record and the model record.
///
/// Same binding protocol as [`da_en_dfpakkun_set_move_anm`] with two differences: the first
/// record receives virtual slot `+0x50` at indices `0`, `3`, `4`, `5` with flag
/// `0`, the second at `6`, `1`, `2` with flag `1`, and between the two bindings
/// the *first* scale is stored into the record field `+0x30` by `0x80168FE0`.
/// The second scale goes to `0x80169F80` at the end.
///
/// # Original
/// - Ghidra: `FUN_80028930` at `0x80028930` (560 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80028930_FUN_80028930.c`
///
/// # Arguments
/// - `this`: the actor built by [`da_en_dfpakkun_construct`].
/// - `neck_scale`: `f32` stored into the neck record's `+0x30`.
/// - `model_scale`: `f32` applied to the model record at the end.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two animation bindings, seven virtual slot `+0x50` writes, one field store,
/// two rate applications and one scale application.
///
/// # Safety
/// Same member requirements as [`da_en_dfpakkun_set_move_anm`]; the archive must hold both
/// `"dokan_fire_neck"` and `"dokan_fire_wait"`.
///
/// # Confidence
/// medium - the strings, the seven virtual indices and both scales are
/// literal; the `f30`/`f31` save block is the same `psq_st` artefact as in
/// [`da_en_dfpakkun_set_move_anm`] and carries no arithmetic.
pub unsafe fn da_en_dfpakkun_set_search_anm(this: usize, neck_scale: f32, model_scale: f32) {
    let dfpakkun = DaEnDfpakkun::at(this);
    let model = platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(G_SDA_7E28));

    let mut neck = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(S_DOKAN_FIRE_NECK)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(neck.as_mut_ptr() as usize),
        1,
    );
    let first = dfpakkun.unk_6e4() as usize;
    platform::call1(vtable_method(first, 0, 0x34), p32(first));
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(first, 0, 0x50),
        p32(first),
        p32(slot.as_mut_ptr() as usize),
        0,
        0,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(first, 0, 0x50),
        p32(first),
        p32(slot.as_mut_ptr() as usize),
        3,
        0,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(first, 0, 0x50),
        p32(first),
        p32(slot.as_mut_ptr() as usize),
        4,
        0,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(first, 0, 0x50),
        p32(first),
        p32(slot.as_mut_ptr() as usize),
        5,
        0,
    );

    call_f32_1u(FANM_SET_FRAME, neck_scale, p32(this + DaEnDfpakkun::OFFSET_UNK_6E0));

    let mut wait = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(S_DOKAN_FIRE_WAIT)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(wait.as_mut_ptr() as usize),
        0,
    );
    let second = dfpakkun.unk_588() as usize;
    platform::call1(vtable_method(second, 0, 0x34), p32(second));
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        6,
        1,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        1,
        1,
    );
    let mut slot = crate::platform::GuestLocal::new(model);
    platform::call4(
        vtable_method(second, 0, 0x50),
        p32(second),
        p32(slot.as_mut_ptr() as usize),
        2,
        1,
    );

    call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(F32_SDA2_7CDC),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        0,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
    );
    call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(F32_SDA2_7CDC),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        1,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
    );
    call_f32_2u(
        MDL_SET_ANM,
        model_scale,
        p32(dfpakkun.unk_544_addr() as usize),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
    );
}

/// Builds the fire-door animation pair.
///
/// Sequence, in original order:
/// 1. `0x80239E30(+0x540, "pakkun")` resolves the model; the result is the
///    value stored into every animation slot below.
/// 2. `0x8023A0B0(+0x540, "dokan_fire_neck")` resolves the primary animation,
///    `0x801651F0(+0x6E0, +0x544, &animation, 1)` binds it.
/// 3. The primary group `*(this + 0x6E4)` is reset through virtual `+0x34` and
///    then programmed through virtual `+0x50` with `(slot, flag)` pairs
///    `(0, 0)`, `(3, 0)`, `(4, 0)`, `(5, 0)`.
/// 4. `0x80168FE0(alpha, +0x6E0)` writes the group alpha from the first
///    incoming float.
/// 5. `0x8023A0B0(+0x540, "dokan_fire_attack")`, `0x801651F0(+0x584, +0x544,
///    &animation, 1)`, group `*(this + 0x588)` reset through `+0x34` and
///    programmed with `(6, 1)`, `(1, 1)`, `(2, 1)`.
/// 6. `0x801656C0(1.0, +0x718, 0, +0x6E0)` and `(1.0, +0x718, 1, +0x584)`
///    attach both groups to the transform record.
/// 7. `0x80169F80(scale, +0x544, +0x718)` applies the transform to the model.
///
/// # Original
/// - Ghidra: `FUN_80028b60` at `0x80028B60` (560 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80028b60_FUN_80028b60.c`
///
/// # Arguments
/// * `this` - door scene; archive `+0x540`, models `+0x544`/`+0x584`, groups
///   `+0x6E0`/`+0x584`, transform `+0x718`.
/// * `alpha` - group alpha written to `+0x6E0 + 0x30` (first float, `f1`).
/// * `scale` - scale applied to the model by `0x80169F80` (second float, `f2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves two animations inside the loaded archive and writes the model,
/// animation, group and transform records listed above.
///
/// # Safety
/// `this` must be a live door scene whose archive is loaded; the group
/// pointers read from `+0x6E4`/`+0x588` must be valid and their vtables must
/// carry slots `+0x34`/`+0x50`.
///
/// # Confidence
/// medium - every offset, slot index, flag and call is literal; the roles of
/// virtual `+0x34` (reset) and `+0x50` (slot programming) are inferred from the
/// argument pattern, and the SDA name at `0x80427858` is inline string data
/// rather than the pointer a name table would hold.
pub unsafe fn da_en_dfpakkun_set_attack_anm(this: usize, alpha: f32, scale: f32) {
    let dfpakkun = DaEnDfpakkun::at(this);
    let model = platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_NAME_PAKKUN));

    let mut neck_animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_ANIM_FIRE_NECK)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(neck_animation.as_mut_ptr() as usize),
        1,
    );

    let neck_group = dfpakkun.unk_6e4() as usize;
    platform::call1(vtable_method(neck_group, 0, 0x34), p32(neck_group));
    let neck_slot = vtable_method(neck_group, 0, 0x50);
    for (slot, flag) in [(0u32, 0u32), (3, 0), (4, 0), (5, 0)] {
        let mut value = crate::platform::GuestLocal::new(model);
        platform::call4(
            neck_slot,
            p32(neck_group),
            p32(value.as_mut_ptr() as usize),
            slot,
            flag,
        );
    }

    w204_call_f32_1u(FANM_SET_FRAME, alpha, p32(this + DaEnDfpakkun::OFFSET_UNK_6E0));

    let mut attack_animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_ANIM_FIRE_ATTACK)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(attack_animation.as_mut_ptr() as usize),
        1,
    );

    let attack_group = dfpakkun.unk_588() as usize;
    platform::call1(vtable_method(attack_group, 0, 0x34), p32(attack_group));
    let attack_slot = vtable_method(attack_group, 0, 0x50);
    for (slot, flag) in [(6u32, 1u32), (1, 1), (2, 1)] {
        let mut value = crate::platform::GuestLocal::new(model);
        platform::call4(
            attack_slot,
            p32(attack_group),
            p32(value.as_mut_ptr() as usize),
            slot,
            flag,
        );
    }

    w204_call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        read_f32(W204_F32_ONE),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        0,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
    );
    w204_call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        read_f32(W204_F32_ONE),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        1,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
    );
    call_f32_2u(MDL_SET_ANM, scale, p32(dfpakkun.unk_544_addr() as usize), p32(this + DaEnDfpakkun::OFFSET_UNK_718));
}

/// Builds the plain-door animation pair (both records use `"dokan_attack"`).
///
/// Same shape as [`da_en_dfpakkun_set_attack_anm`] with four differences:
/// * the group alpha written to `+0x6E0` is the constant `0.0`, not an
///   argument, and it is written **before** the group's virtual calls;
/// * `0x8023A0B0` is called a second time with the same `"dokan_attack"` name;
/// * the second `0x80168FE0(0.0, +0x584)` is issued for the second record as
///   well, immediately after its binding;
/// * the incoming float is only used by the closing `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_80028d90` at `0x80028D90` (556 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80028d90_FUN_80028d90.c`
///
/// # Arguments
/// * `this` - door scene, offsets as in [`da_en_dfpakkun_set_attack_anm`].
/// * `scale` - scale applied by the closing `0x80169F80` (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`da_en_dfpakkun_set_attack_anm`], plus the second alpha store on `+0x584`.
///
/// # Safety
/// As [`da_en_dfpakkun_set_attack_anm`].
///
/// # Confidence
/// medium - literal offsets, slots and flags; the same inference on virtual
/// slots `+0x34`/`+0x50` as the fire-door twin.
pub unsafe fn da_en_dfpakkun_set_eat_anm(this: usize, scale: f32) {
    let dfpakkun = DaEnDfpakkun::at(this);
    let model = platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_NAME_PAKKUN));

    let mut primary_animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_ANIM_ATTACK)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(primary_animation.as_mut_ptr() as usize),
        1,
    );
    w204_call_f32_1u(FANM_SET_FRAME, read_f32(W204_F32_ZERO), p32(this + DaEnDfpakkun::OFFSET_UNK_6E0));

    let primary_group = dfpakkun.unk_6e4() as usize;
    platform::call1(vtable_method(primary_group, 0, 0x34), p32(primary_group));
    let primary_slot = vtable_method(primary_group, 0, 0x50);
    for (slot, flag) in [(0u32, 0u32), (3, 0), (4, 0), (5, 0)] {
        let mut value = crate::platform::GuestLocal::new(model);
        platform::call4(
            primary_slot,
            p32(primary_group),
            p32(value.as_mut_ptr() as usize),
            slot,
            flag,
        );
    }

    let mut secondary_animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnDfpakkun::OFFSET_UNK_540), p32(W204_ANIM_ATTACK)));
    platform::call4(
        ANM_CHR_SET_ANM,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
        p32(dfpakkun.unk_544_addr() as usize),
        p32(secondary_animation.as_mut_ptr() as usize),
        1,
    );
    w204_call_f32_1u(FANM_SET_FRAME, read_f32(W204_F32_ZERO), p32(this + DaEnDfpakkun::OFFSET_UNK_584));

    let secondary_group = dfpakkun.unk_588() as usize;
    platform::call1(vtable_method(secondary_group, 0, 0x34), p32(secondary_group));
    let secondary_slot = vtable_method(secondary_group, 0, 0x50);
    for (slot, flag) in [(6u32, 1u32), (1, 1), (2, 1)] {
        let mut value = crate::platform::GuestLocal::new(model);
        platform::call4(
            secondary_slot,
            p32(secondary_group),
            p32(value.as_mut_ptr() as usize),
            slot,
            flag,
        );
    }

    w204_call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        read_f32(W204_F32_ONE),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        0,
        p32(this + DaEnDfpakkun::OFFSET_UNK_6E0),
    );
    w204_call_f32_3u(
        ANM_CHR_BLEND_ATTACH,
        read_f32(W204_F32_ONE),
        p32(this + DaEnDfpakkun::OFFSET_UNK_718),
        1,
        p32(this + DaEnDfpakkun::OFFSET_UNK_584),
    );
    call_f32_2u(MDL_SET_ANM, scale, p32(dfpakkun.unk_544_addr() as usize), p32(this + DaEnDfpakkun::OFFSET_UNK_718));
}

/// Steps the `+0x74C` fade value toward one entry of `0x802EE4F0`.
///
/// The target is `TABLE[index]` loaded with `lfsx` (so the table is `f32`,
/// `[0.0, 90.0, 10.0, 80.0, ...]`), the step is the constant `3.0`
/// (`r2 - 0x7CC8`) and the destination is `this + 0x74C`. The caller-visible
/// result is the `0x8015F480` completion flag; either way the new value is then
/// pushed to the primary group's alpha through `0x80168FE0`.
///
/// The `bl` at `0x800295D0` targets the thunk `0x8015F470`; the body of
/// `0x8015F480` is what runs, so the helper is called at its real entry.
///
/// # Original
/// - Ghidra: `FUN_800295a0` at `0x800295A0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800295a0_FUN_800295a0.c`
///
/// # Arguments
/// * `this` - door scene; fade word at `+0x74C`, primary group at `+0x6E0`.
/// * `index` - target index; the original forms the byte offset with
///   `rlwinm r0,r4,2,0,29`, so only the low 30 bits of the product survive.
///
/// # Returns
/// `1` when the fade value reached the target, `0` while it is still moving.
///
/// # Side effects
/// Writes `+0x74C` and the alpha field `+0x6E0 + 0x30`.
///
/// # Safety
/// `this` must be a live door scene and `0x802EE4F0 + index*4` readable.
///
/// # Confidence
/// high - one indexed `lfsx`, one constant load, two calls; the completion
/// semantics are the documented behaviour of `0x8015F480`.
pub unsafe fn da_en_dfpakkun_neck_chase(this: usize, index: i32) -> u32 {
    let dfpakkun = DaEnDfpakkun::at(this);
    let target = read_f32(W204_TABLE_FADE + (index as u32 as usize) * 4);
    let reached = w204_call_2f_1u(
        INT_S_LIB_CHASE_T,
        target,
        read_f32(W204_F32_STEP),
        p32(this + DaEnDfpakkun::OFFSET_UNK_74C),
    );
    w204_call_f32_1u(FANM_SET_FRAME, dfpakkun.unk_74c(), p32(this + DaEnDfpakkun::OFFSET_UNK_6E0));
    reached
}

/// Spawns the door effect actor (`0x6A`) at the scene's `+0x5DC` position.
///
/// The packed mask is `*(this + 0x6A8) | (*(u8 *)(this + 0x348) << 8) |
/// (*(this + 0x748) << 4)`; the three floats at `+0x5DC`, `+0x5E0`, `+0x5E4`
/// are copied to a stack vector and handed to the factory as
/// `0x80064610(0x6A, mask, &vector, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80029600` at `0x80029600` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80029600_FUN_80029600.c`
///
/// # Arguments
/// * `this` - door scene; mask words at `+0x6A8`/`+0x748`, owner byte at
///   `+0x348`, position at `+0x5DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect actor through `0x80064610`.
///
/// # Safety
/// `this` must be a live door scene; the factory must accept effect id `0x6A`.
///
/// # Confidence
/// high - the mask arithmetic (`rlwinm 8,0,23` / `rlwinm 4,0,27` / two `or`)
/// and the vector copy are literal.
pub unsafe fn da_en_dfpakkun_fire_set(this: usize) {
    let dfpakkun = DaEnDfpakkun::at(this);
    let packed = dfpakkun.unk_6a8()
        | ((crate::game::layouts::DActor::at(this as usize).facing() as u32) << 8)
        | (dfpakkun.unk_748() << 4);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        dfpakkun.unk_5dc(),
        dfpakkun.unk_5e0(),
        dfpakkun.unk_5e4(),
    ]);
    platform::call5(
        D_ACTOR_CONSTRUCT,
        0x6A,
        packed,
        p32(position.as_mut_ptr() as usize),
        0,
        0,
    );
}

/// Deleting-destructor wrapper: destroy the record, then free it when asked.
///
/// `0x8015F800(this, 0)` performs no call of its own for a non-negative flag,
/// then `0x802B9280(this)` releases the object when `free > 0`. The first
/// argument is always returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_8002a740` at `0x8002A740` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002a740_FUN_8002a740.c`
///
/// # Arguments
/// * `this` - record to destroy; may be null.
/// * `free` - release flag; only values above zero free the record.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs the record destructor and, for `free > 0`, the deallocator.
///
/// # Safety
/// `this` must be null or a live record of this class.
///
/// # Confidence
/// high - the two-test ladder and the `> 0` compare are literal.
pub unsafe fn s_f_state_id_da_en_dfpakkun_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Second deleting-destructor wrapper, byte-equivalent to [`s_f_state_id_da_en_dfpakkun_destruct`].
///
/// The body repeats the null test at `0x8002A7C4` before the destructor call
/// (`bc 12,2` on the same `cr0` bits that `0x8002A7A8` wrote). Nothing writes
/// `cr0` between the two branches, so the repeat is dead and the observable
/// behaviour is identical to [`s_f_state_id_da_en_dfpakkun_destruct`].
///
/// # Original
/// - Ghidra: `FUN_8002a7a0` at `0x8002A7A0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002a7a0_FUN_8002a7a0.c`
///
/// # Arguments
/// * `this` - record to destroy; may be null.
/// * `free` - release flag; only values above zero free the record.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// As [`s_f_state_id_da_en_dfpakkun_destruct`].
///
/// # Safety
/// As [`s_f_state_id_da_en_dfpakkun_destruct`].
///
/// # Confidence
/// high - the duplicate branch is the only textual difference.
pub unsafe fn s_f_state_virtual_id_da_en_dfpakkun_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks up the `+0x30` child chain and returns the node whose child's virtual
/// `+0x0C` slot answers non-zero.
///
/// # Original
/// - Ghidra: `FUN_8002a940` at `0x8002A940` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002a940_FUN_8002a940.c`
///
/// # Arguments
/// - `node`: start of the chain.
///
/// # Returns
/// The first node for which `node[+0x30]->vtable[0x0C](node[+0x30])` is
/// non-zero, or, when the chain ends first, the result of the same search
/// starting one link further along.
///
/// # Side effects
/// One virtual call per link visited; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word, and each of those
/// words must point at an object with a readable vtable.
///
/// # Confidence
/// high - the body is a five-fold unrolled
/// `lwz r3,0x30(r31)` / `lwz r12,0(r3)` / `lwz r12,0xc(r12)` / `bcctr` /
/// `cmpi` / `beq` with a `bl 0x8002a940` tail, and the two return arms are
/// `mr r3,r31` at `0x8002AA00`/`0x8002AA08`.
///
/// # Note
/// The original unrolls five probes and then *calls itself* on the next link,
/// so the search depth is unbounded (a pure tail call that the compiler did
/// not convert to a `b`). The reconstruction keeps the unbounded walk as a
/// loop: same result, no host stack growth. Note that the non-zero arm returns
/// the *parent*, i.e. the check is made on the child but the parent is kept.
pub unsafe fn s_f_state_virtual_id_da_en_dfpakkun_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let keep = platform::call1(vtable_method(child, 0, 0x0C), p32(child));
        if keep != 0 {
            return current;
        }
        // 0x8002A970: `+0x30` is loaded again after the probe.
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Compares the tail of `name` after the last `':'` against this object's
/// current name, taken from virtual slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_8002aa20` at `0x8002AA20` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002aa20_FUN_8002aa20.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the current name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when the two tails compare equal.
///
/// # Side effects
/// One virtual call through `+0x20`; no writes.
///
/// # Safety
/// `name` and the name returned by the virtual call must be readable
/// NUL-terminated strings.
///
/// # Confidence
/// high - the 34 words are identical to [`is_same_name`] except for the two
/// `bl` displacements, including the unconditional `addi r3,r3,1` applied to
/// the *second* search result (`0x8002AA74`) and the conditional
/// `addi r31,r3,1` applied to the first (`0x8002AA50`).
///
/// # Note
/// The two separators are handled asymmetrically on purpose: the argument's
/// tail advances only when `':'` was found, while the current name's tail is
/// always advanced by one, so a name without a separator is compared from its
/// second character onward.
pub unsafe fn s_f_state_id_da_en_dfpakkun_is_same_name(this: usize, name: usize) -> bool {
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
/// # Original
/// - Ghidra: `FUN_8002aae0` at `0x8002AAE0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002aae0_FUN_8002aae0.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x18` as an interface table.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802dcbfc` /
/// `ori r0,r0,0` (padding) map one-to-one.
///
/// # Note
/// `interface_call` models the `r12` interface selector directly, reading the
/// descriptor at the object's embedded interface offset.
pub unsafe fn s_f_state_id_da_en_dfpakkun_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x24` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_8002ab10` at `0x8002AB10` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ab10_FUN_8002ab10.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x24` as an interface table.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_dfpakkun_execute_state`] with `addi r12,r5,0x24` instead of
/// `0x18`.
pub unsafe fn s_f_state_id_da_en_dfpakkun_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
