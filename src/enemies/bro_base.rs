//! `daEnBrosBase_c`: 17 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, BroBaseObject, DActor, DBaseActor, DEn, DaEnBrosBase};

/// Builds the `bros` model and its two animation records.
///
/// Clears the buffer at `+0x524`, loads `g3d/bros.brres` from the archive root
/// at `SDA_BASE - 0x5648`, resolves the `bros` model and the `walk`/`bros`
/// animation pair, binds the model into `+0x544` (with flag word `0x23`) and the
/// animations into `+0x584`/`+0x5C0`, then detaches the buffer.
///
/// # Original
/// - Ghidra: `FUN_80023f80` at `0x80023F80` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023f80_FUN_80023f80.c`
///
/// # Arguments
/// - `this`: model scene; buffer at `+0x524`, archive at `+0x540`, model at
///   `+0x544`, first animation at `+0x584`, animation handle at `+0x5BC`,
///   second animation record at `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads a BRRES archive and allocates a model plus two animation records;
/// writes `+0x540`, `+0x584` and `+0x5BC`; calls the shipped binding helpers.
///
/// # Safety
/// `+0x524` must be the cleared buffer and the archive root must be loaded; the
/// model and animation records must accept the six-operand bindings.
///
/// # Confidence
/// medium - every load, offset and operand is literal, but the two archive
/// lookups (`0x8023A0B0` for `"walk"`, `0x8023A200` for `"bros"`) and the
/// `0x23` flag word are identified only from their call shape and the adjacent
/// `.sdata` strings, not from recovered types.
pub unsafe fn da_en_bros_base_create_mdl(this: usize) {
    let bros_base = DaEnBrosBase::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(bros_base.unk_524_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_BROS),
        p32(S_G3D_BROS_BRRES),
    );
    crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_540(archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnBrosBase::OFFSET_UNK_540), p32(S_BROS)));
    platform::call6(
        MDL_CREATE,
        p32(bros_base.unk_544_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(bros_base.unk_524_addr() as usize),
        0x23,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(bros_base.unk_544_addr() as usize));

    let mut animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnBrosBase::OFFSET_UNK_540), p32(S_WALK)));
    platform::call5(
        ANM_CHR_CREATE,
        p32(bros_base.unk_584_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(animation.as_mut_ptr() as usize),
        p32(bros_base.unk_524_addr() as usize),
        0,
    );

    let mut second = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, p32(this + DaEnBrosBase::OFFSET_UNK_540), p32(S_BROS)));
    crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_5bc(*second);
    platform::call6(
        ANM_TEX_PAT_CREATE,
        p32(bros_base.unk_5c0_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(second.as_mut_ptr() as usize),
        p32(bros_base.unk_524_addr() as usize),
        0,
        1,
    );
    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(bros_base.unk_524_addr() as usize));

    // observed: the handle is re-read from `+0x5BC`, not taken from the local.
    let mut handle = crate::platform::GuestLocal::new(crate::game::layouts::DaEnBrosBase::at(this as usize).unk_5bc());
    platform::call5(
        ANM_TEX_PAT_SET_ANM,
        p32(bros_base.unk_5c0_addr() as usize),
        p32(bros_base.unk_544_addr() as usize),
        p32(handle.as_mut_ptr() as usize),
        0,
        1,
    );
}

/// Forwards the per-frame tick of the HUD sprite object to virtual slot
/// `+0x320` and reports success.
///
/// # Original
/// - Ghidra: `FUN_80024150` at `0x80024150` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024150_FUN_80024150.c`
///
/// # Arguments
/// - `this`: scene object with its vtable at `+0x60`.
///
/// # Returns
/// Always `1`; the virtual method's result is ignored.
///
/// # Side effects
/// One virtual call through `*(this + 0x60) + 0x320`.
///
/// # Safety
/// `this + 0x60` must point to a vtable with a valid `+0x320` slot.
///
/// # Confidence
/// high - the vtable load, slot offset and constant return are literal.
pub unsafe fn da_en_bros_base_do_delete(this: usize) -> u32 {
    let method = vtable_method(this, 0x60, 0x320);
    platform::call1(method, p32(this));
    1
}

/// Builds the full sprite transform of the HUD object: it normalises the
/// three angles, emits the position, applies a `+0xD4`/`-0xD4` vertical
/// translation around the second and first angles, then binds the record.
///
/// Sequence (observed):
/// 1. copy position `+0xAC..+0xB4` and the signed angles `+0x100..+0x104`;
/// 2. `0x80064AF0(position, angles, 1)` normalises the angle triple in place;
/// 3. `0x801C0BD0(x, y, z, +0x7C)` writes the translation;
/// 4. the second angle is written through `0x8016EDD0`;
/// 5. a matrix translated by `(0, +0xD4, 0)` is concatenated onto `+0x7C`;
/// 6. the first angle is written through `0x8016ECB0`;
/// 7. a matrix translated by `(0, -0xD4, 0)` is concatenated;
/// 8. the third angle is written through `0x8016EEF0`;
/// 9. the sprite at `+0x544` is bound to `+0x7C` and `+0xDC` and reset.
///
/// # Original
/// - Ghidra: `FUN_80024190` at `0x80024190` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024190_FUN_80024190.c`
///
/// # Arguments
/// - `this`: scene with position `+0xAC`, angles `+0x100`, sprite record
///   `+0x7C`, emitter `+0x544` and source `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the three angles in place, emits two translation matrices and one
/// sprite binding.
///
/// # Safety
/// `this + 0x7C` must be a live sprite record and `+0x544` a live emitter.
///
/// # Confidence
/// medium - the transform order, the two `+0xD4` matrices and every call are
/// literal; the NW4R helper roles are inferred from their call shapes.
pub unsafe fn da_en_bros_base_calc_mdl(this: usize) {
    let body = DBaseActor::at(this);
    let bros_base = DaEnBrosBase::at(this);
    let mut position = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new([
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16,
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16,
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16,
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;
    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);

    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    // observed: the second angle is written before the first/last vertical
    // matrix, the first between the two, and the third after both.
    let mut second = crate::platform::GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );

    let zero = platform::read_f32(F32_SDA2_7D80_A);
    let lift = crate::game::layouts::DBaseActor::at(this as usize).center_offset().y();
    let mut up = crate::platform::GuestLocal::new([0u32; 13]);
    call_3f_1u(
        PSMTX_TRANS,
        zero,
        lift,
        zero,
        p32(up.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(body.matrix_addr() as usize),
        p32(up.as_mut_ptr() as usize),
        p32(body.matrix_addr() as usize),
    );

    let mut first = crate::platform::GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(body.matrix_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );

    let mut down = crate::platform::GuestLocal::new([0u32; 12]);
    call_3f_1u(
        PSMTX_TRANS,
        zero,
        -lift,
        zero,
        p32(down.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(body.matrix_addr() as usize),
        p32(down.as_mut_ptr() as usize),
        p32(body.matrix_addr() as usize),
    );

    let mut third = crate::platform::GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(body.matrix_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(bros_base.unk_544_addr() as usize), p32(body.matrix_addr() as usize));
    platform::call2(SCN_LEAF_SET_SCALE, p32(bros_base.unk_544_addr() as usize), p32(body.scale().addr as usize));
    platform::call2(SCN_LEAF_CALC, p32(bros_base.unk_544_addr() as usize), 0);
}

/// Binds the five animation records of the HUD emitter.
///
/// The five `(id, destination)` pairs are, in call order: `(6, +0x5EC)`,
/// `(4, +0x61C)`, `(0, +0x64C)`, `(0xE, +0x67C)`, `(0xB, +0x6AC)`.
///
/// # Original
/// - Ghidra: `FUN_800242C0` at `0x800242C0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800242c0_FUN_800242c0.c`
///
/// # Arguments
/// - `this`: scene whose emitter is at `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five animation lookups/bindings through `0x80168180`.
///
/// # Safety
/// `+0x544` must be a live emitter and the five destinations writable records.
///
/// # Confidence
/// high - every id and destination offset is literal.
pub unsafe fn da_en_bros_base_calc_jnt_mtx(this: usize) {
    let bros_base = DaEnBrosBase::at(this);
    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(bros_base.unk_544_addr() as usize), 6, p32(bros_base.unk_5ec_addr() as usize));
    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(bros_base.unk_544_addr() as usize), 4, p32(bros_base.unk_61c_addr() as usize));
    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(bros_base.unk_544_addr() as usize), 0, p32(bros_base.unk_64c_addr() as usize));
    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(bros_base.unk_544_addr() as usize), 0xE, p32(bros_base.unk_67c_addr() as usize));
    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(bros_base.unk_544_addr() as usize), 0xB, p32(bros_base.unk_6ac_addr() as usize));
}

/// Plays the "hard hit" reaction against the player record and stores the
/// resulting colour/hit descriptor.
///
/// The side is chosen by `0x80064A30` from the `+0xAC + +0xD0` sums of the two
/// objects. The body then spawns `"Wm_mr_hardhit"` at the player's position
/// with z = `SDA2 - 0x7D58`, calls virtual slot `+0x158` of `this`, fills the
/// seven-word record at `+0x414` (four colour floats, two table words and one
/// resolved key), reads the player's virtual `+0x6C` byte and publishes the
/// `+0x430..+0x432` flags.
///
/// # Original
/// - Ghidra: `FUN_80024720` at `0x80024720` (412 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024720_FUN_80024720.c`
///
/// # Arguments
/// - `this`: HUD scene (vtable `+0x60`, position `+0xAC`, key slot `+0x510`,
///   record `+0x414`).
/// - `_arg`: the original `r4`, overwritten before use.
/// - `target`: two-word handle whose `+4` word is the player object.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Spawns an effect, invokes two virtual methods, and writes `+0x414..+0x432`.
///
/// # Safety
/// Both objects must be live and expose the `+0x60` vtable slots used here.
///
/// # Confidence
/// medium - every call, offset and store is literal, but the colour table and
/// the two shared `0x802EE4xx` words have inferred roles.
pub unsafe fn da_en_bros_base_hit_callback_hip_attk(this: usize, _arg: u32, target: usize) -> u32 {
    let hit_record = AgContactRecord::at(target);
    let player = hit_record.owner() as usize;
    let player_body = DBaseActor::at(player as usize);
    let side = call_2f_2u(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        player_body.pos().x() + player_body.center_offset().x(),
        0,
        0,
    ) as u8;

    let mut position = crate::platform::GuestLocal::new([
        player_body.pos().x(),
        player_body.pos().y(),
        platform::read_f32(F32_SDA2_7D58),
    ]);
    platform::call5(
        D_EF_CREATE_EFFECT_CHANGE,
        p32(S_WM_MR_HARDHIT),
        0,
        p32(position.as_mut_ptr() as usize),
        0,
        0,
    );

    let method = vtable_method(this, 0x60, 0x158);
    platform::call1(method, p32(this));

    // observed: `+0x414` receives the first colour word bit-for-bit through an
    // `lwzx`/`stfs` pair, so the table entry is reinterpreted as an `f32`.
    let colour = crate::game::layouts::AgTblTableHitColours::at(TABLE_HIT_COLOURS).item_0_f32(side as usize);
    let shared_424 = platform::read_u32(DAT_802EE420);
    let key = platform::call1(D_EN_COMBO_CALC_PL_FUMI_CNT, p32(player));
    let resolved = platform::call2(D_EN_COMBO_GET_COMBO_SCORE, p32(this + DEn::OFFSET_UNK_510), key);
    let shared_42c = platform::read_u32(DAT_802EE428);

    let digit_slot = vtable_method(player, 0x60, 0x6C);
    let digit_ptr = platform::call1(digit_slot, p32(player)) as usize;
    let digit = platform::read_u8(digit_ptr);

    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(colour);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(platform::read_f32(F32_SDA2_6DAC));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(platform::read_f32(F32_SDA2_6DA8));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(platform::read_f32(F32_SDA2_6DB0));
    crate::game::layouts::DEn::at(this as usize).set_death_state(shared_424);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(resolved);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(shared_42c);
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(digit);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    1
}

/// Advances the HUD tilt angle by the per-player step and clamps it.
///
/// The `+0x348` byte selects one `i16` limit from `0x8042C1A4` and one `i16`
/// step from `SDA2 - 0x7D48`. The step is added to `+0x102`; if the normalised
/// new angle still compares at or below the normalised limit, the limit is
/// written back and the function reports that the clamp was reached.
///
/// # Original
/// - Ghidra: `FUN_80024C60` at `0x80024C60` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024c60_FUN_80024c60.c`
///
/// # Arguments
/// - `this`: scene with player index `+0x348` and angle `+0x102`.
///
/// # Returns
/// `true` when the clamp was applied (the limit was stored).
///
/// # Side effects
/// Always writes the stepped angle; may overwrite it with the limit.
///
/// # Safety
/// `this + 0x348` must index the two per-player tables.
///
/// # Confidence
/// high - the index scaling, both `lhax` loads, the store and the compare are
/// literal; only the meaning of the two tables is inferred.
pub unsafe fn da_en_bros_base_calc_turn_angle(this: usize) -> bool {
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = platform::read_u16(TABLE_ANGLE_LIMITS + index) as i16;
    let step = platform::read_u16(TABLE_ANGLE_STEPS + index) as i16;
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(step) as u16) as i16);

    let clamped_to = platform::call1(ABS, limit as i32 as u32) as i32;
    let attempted = platform::call1(
        ABS,
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32 as u32,
    ) as i32;
    if clamped_to <= attempted {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((limit as u16) as i16);
        true
    } else {
        false
    }
}

/// Spawns the landing-smoke effect at the object position.
///
/// Query `0x80070720(+0x1EC)` selects `"Wm_en_sndlandsmk_s"` when its low
/// 16 bits are `0xC`, otherwise `"Wm_en_landsmoke_s"`. Both calls receive the
/// position `(+0xAC, +0xB0, SDA2 - 0x7D58)` and a zero vector.
///
/// # Original
/// - Ghidra: `FUN_80024DE0` at `0x80024DE0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024de0_FUN_80024de0.c`
///
/// # Arguments
/// - `this`: object with the animation query at `+0x1EC` and the position at
///   `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect spawn through `0x8016C890`.
///
/// # Safety
/// `this + 0x1EC` must be a valid record for `0x80070720`.
///
/// # Confidence
/// high - both strings, the `0xC` selector and the two vectors are literal.
pub unsafe fn da_en_bros_base_landon_effect(this: usize) {
    let act = DActor::at(this);
    let mut zero = crate::platform::GuestLocal::new([platform::read_f32(F32_SDA2_7D54); 3]);
    let mut position = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(F32_SDA2_7D58),
    ]);
    let kind = platform::call1(D_BC_GET_FOOT_ATTR, p32(act.bc().addr as usize)) & 0xFFFF;
    let name = if kind == 0xC {
        S_WM_EN_SNDLANDSMK_S
    } else {
        S_WM_EN_LANDSMOKE_S
    };
    platform::call5(
        M_EF_CREATE_EFFECT,
        p32(name),
        0,
        p32(position.as_mut_ptr() as usize),
        0,
        p32(zero.as_mut_ptr() as usize),
    );
}

/// Rebinds one animation record of the `+0x540` archive and applies the scale.
///
/// The name is resolved through `0x8023A0B0(archive, name)`, the resulting
/// animation is bound into `+0x584` through `0x801651F0`, the model is scaled
/// with `0x80169F80`, and `0x801680E0` finally receives
/// `SDA2 - 0x7D78`.
///
/// # Original
/// - Ghidra: `FUN_80024E80` at `0x80024E80` (132 bytes, ending at `0x80024F04`;
///   the ledger size field says `16`, but the prologue/epilogue span the full
///   body)
/// - Evidence: `work/ghidra/main-gb/export/80024e80_FUN_80024e80.c`
///
/// # Arguments
/// - `this`: model scene (archive `+0x540`, model `+0x544`, animation
///   `+0x584`).
/// - `name`: animation name forwarded to `0x8023A0B0`.
/// - `flag`: fourth operand of `0x801651F0`.
/// - `scale`: value applied by `0x80169F80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves and binds an animation, writes `+0x584`, and applies two scales.
///
/// # Safety
/// `+0x540` must be a loaded archive and `+0x544`/`+0x584` live records.
///
/// # Confidence
/// medium - all operands are literal, but Ghidra drops the name operand of
/// `0x8023A0B0`; it is visible in the raw `r4` at `0x80024EAC` and restored
/// here. The flag role is inferred.
pub unsafe fn da_en_bros_base_set_anm(this: usize, name: usize, flag: u32, scale: f32) {
    let bros_base = DaEnBrosBase::at(this);
    let mut animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnBrosBase::OFFSET_UNK_540), p32(name)));
    platform::call4(
        FN_801651F0_A,
        p32(bros_base.unk_584_addr() as usize),
        p32(bros_base.unk_544_addr() as usize),
        p32(animation.as_mut_ptr() as usize),
        flag,
    );
    call_f32_2u(MDL_SET_ANM, scale, p32(bros_base.unk_544_addr() as usize), p32(bros_base.unk_584_addr() as usize));
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(F32_SDA2_7D78),
        p32(bros_base.unk_584_addr() as usize),
    );
}

/// Plays either the forward or backward walk animation.
///
/// `+0x6E8` selects the name: zero uses the shared `"walk"` string at
/// `SDA_BASE - 0x7E60`, non-zero uses `"walk_back"` at `0x80302408`. The
/// caller's scale is forwarded unchanged and the flag operand is `0`.
///
/// # Original
/// - Ghidra: `FUN_80024F10` at `0x80024F10` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024f10_FUN_80024f10.c`
///
/// # Arguments
/// - `this`: model scene with the direction word at `+0x6E8`.
/// - `scale`: playback scale forwarded to [`da_en_bros_base_set_anm`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls [`da_en_bros_base_set_anm`].
///
/// # Safety
/// Same requirements as [`da_en_bros_base_set_anm`].
///
/// # Confidence
/// high - the branch, both name addresses and the zero flag are literal.
pub unsafe fn da_en_bros_base_set_move_anm(this: usize, scale: f32) {
    if crate::game::layouts::DaEnBrosBase::at(this as usize).unk_6e8() == 0 {
        da_en_bros_base_set_anm(this, S_WALK, 0, scale);
    } else {
        da_en_bros_base_set_anm(this, S_WALK_BACK, 0, scale);
    }
}

/// Plays the walk animation with the shared `SDA2 - 0x7D44` scale.
///
/// # Original
/// - Ghidra: `FUN_80024F40` at `0x80024F40` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024f40_FUN_80024f40.c`
///
/// # Arguments
/// - `this`: model scene, forwarded in `r3` to [`da_en_bros_base_set_move_anm`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Tail-calls [`da_en_bros_base_set_move_anm`] with the `.sdata2` scale.
///
/// # Safety
/// Same requirements as [`da_en_bros_base_set_move_anm`].
///
/// # Confidence
/// high - the single `lfs` and the tail `b` are literal; Ghidra's `void`
/// signature hides the forwarded `r3`.
pub unsafe fn da_en_bros_base_dir_proc(this: usize) {
    da_en_bros_base_set_move_anm(this, platform::read_f32(F32_SDA2_7D44));
}

/// Refreshes the pose flag of the `0x80024xxx` scene and replays its walk
/// animation.
///
/// The body re-derives the walk flag from the pose pair before doing anything
/// else: `+0x6E8` becomes `0` when the current pose byte `+0x714` equals the
/// target pose byte `+0x348`, and `1` otherwise. `+0x6F4` and `+0x6EC` are
/// cleared unconditionally. `0x80024F10` then plays the animation that matches
/// `+0x6E8` (forward or walk-back) with the `r2 - 0x7D80` (zero) frame delta.
///
/// The freshly computed flag is compared against the *word* at `+0x6E8`; a
/// mismatch replays `0x80024F40`, which re-enters the animation chooser with
/// the `r2 - 0x7D44` delta. The two virtual slots on the `+0x60` vtable close
/// the frame: `+0x2D0` then `+0x2DC`, both with `this` as receiver.
///
/// # Original
/// - Ghidra: `FUN_80024f60` at `0x80024F60` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80024f60_FUN_80024f60.c`
///
/// # Arguments
/// - `this`: scene (pose `+0x714`, target pose `+0x348`, flags `+0x6E8`/
///   `+0x6EC`/`+0x6F4`, vtable at `+0x60`, animation carrier at `+0x584`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three flag stores, two animation replays and two virtual calls.
///
/// # Safety
/// `this` must be a live scene whose `+0x60` vtable exposes `+0x2D0`/`+0x2DC`;
/// the animation owners must be accepted by `0x80024F10`/`0x80024F40`.
///
/// # Confidence
/// high - every load, compare and store is literal; only the
/// forward/walk-back meaning of the two `0x80024F10` arms is inferred from that
/// callee's own two string arguments.
pub unsafe fn da_en_bros_base_initialize_state_move(this: usize) {
    let pose = crate::game::layouts::DaEnBrosBase::at(this as usize).unk_714();
    crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_6f4(0);
    let walk = if pose == crate::game::layouts::DActor::at(this as usize).facing() {
        0
    } else {
        1
    };
    crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_6e8(walk);
    crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_6ec(0);

    call_f32_arg_u32(DA_EN_BROS_BASE_SET_MOVE_ANM, read_f32(F32_SDA2_7D80), p32(this));
    if u32::from(pose) != walk {
        platform::call1(DA_EN_BROS_BASE_DIR_PROC, p32(this));
    }

    platform::call1(vtable_method(this, 0x60, 0x2D0), p32(this));
    platform::call1(vtable_method(this, 0x60, 0x2DC), p32(this));
}

/// Runs the four-phase arming state machine of the course-select scene.
///
/// The prologue is fixed: advance the `+0x584` animation player, release the
/// `+0x544` sub-object through its slot `+0x1C`, then run the two shared frame
/// updates `0x8006CDE0` and `0x800955F0`.
///
/// The walk flag (`r31`, `false` on entry) is only armed while the scene's
/// virtual slot `+0x300` answers `0`: `0x80072BC0(+0x1EC)` then decides it, and
/// a true answer zeroes the `+0xE8`/`+0xEC`/`+0xF0` translation (the model
/// walks on the spot). `0x8006FA40(+0x1EC, NULL)` re-zeroes `+0xE8` when the
/// model chain reports completion.
///
/// The `+0x360` phase word then selects one of two timed arms; any other value
/// falls straight through to the epilogue:
///
/// - **phase `1`** - the `+0x2C8` slot supplies the arm limit. When the
///   `+0x584` player has played at least that long, slot `+0x2EC` runs and the
///   phase becomes `2`.
/// - **phase `2`** - the `+0x2CC` slot supplies the limit, which is also handed
///   to `0x801690E0` in `f1`. A non-zero answer runs slot `+0x2F0` and leaves
///   the phase untouched. Otherwise the elapsed time is compared against the
///   limit: short of it, `0x80024190` rebuilds the segment and slot `+0x2E8`
///   runs; past it, `0x80169020` gates the decrement of `+0x6F0` - while the
///   counter stays positive slot `+0x28C` re-arms, and when it reaches zero the
///   walk flag decides whether the `+0xD4` slot receives `0x80352BB4`.
///
/// # Original
/// - Ghidra: `FUN_80025800` at `0x80025800` (508 bytes; the manifest's 16 is
///   wrong - see the block header)
/// - Evidence: `work/ghidra/main-gb/export/80025800_FUN_80025800.c`
///
/// # Arguments
/// - `this`: scene (phase `+0x360`, counter `+0x6F0`, translation
///   `+0xE8..+0xF0`, model chain `+0x1EC`, player `+0x584`, sub-object
///   `+0x544`, vtable at `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine virtual slots (`+0x300`, `+0x2C8`, `+0x2EC`, `+0x2CC`, `+0x2F0`,
/// `+0x2E8`, `+0x28C`, `+0xD4`, `+0x1C` of `+0x544`), three translation
/// stores, one phase store and one counter store.
///
/// # Safety
/// All cited offsets must hold the objects the original expects; the `+0x60`
/// vtable must expose the nine slots above.
///
/// # Confidence
/// medium - every branch, offset and store is literal, and the phase word's two
/// arms are proven by the `+0x360` compares, but the *game meaning* of the four
/// phases (arming, hold, decrement, release) is inferred from the surrounding
/// course-select bodies.
pub unsafe fn da_en_bros_base_execute_state_air_attack(this: usize) {
    let act = DActor::at(this);
    let bros_base = DaEnBrosBase::at(this);
    let _ = call_u32_f32(BANM_GET_FRAME, p32(bros_base.unk_584_addr() as usize));
    platform::call1(vtable_method(bros_base.unk_544_addr() as usize, 0, 0x1C), p32(bros_base.unk_544_addr() as usize));
    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));

    let mut walked = false;
    if platform::call1(vtable_method(this, 0x60, 0x300), p32(this)) == 0 {
        walked = platform::call1(D_BC_CHECK_FOOT_ENM, p32(act.bc().addr as usize)) != 0;
        if walked {
            let zero = read_f32(F32_SDA2_7D80);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
        }
        if platform::call2(D_BC_CHECK_WALL, p32(act.bc().addr as usize), 0) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_7D80));
        }
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() as i32 {
        1 => {
            let limit = call_u32_f32(vtable_method(this, 0x60, 0x2C8), p32(this));
            let elapsed = call_u32_f32(BANM_GET_FRAME, p32(bros_base.unk_584_addr() as usize));
            if limit <= elapsed {
                platform::call1(vtable_method(this, 0x60, 0x2EC), p32(this));
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
        2 => {
            let limit = call_u32_f32(vtable_method(this, 0x60, 0x2CC), p32(this));
            if call_f32_arg_u32(FANM_CHECK_FRAME, limit, p32(bros_base.unk_584_addr() as usize)) != 0 {
                platform::call1(vtable_method(this, 0x60, 0x2F0), p32(this));
            } else {
                let elapsed = call_u32_f32(BANM_GET_FRAME, p32(bros_base.unk_584_addr() as usize));
                if limit <= elapsed {
                    if platform::call1(FANM_IS_STOP, p32(bros_base.unk_584_addr() as usize)) != 0 {
                        let left = crate::game::layouts::DaEnBrosBase::at(this as usize).unk_6f0() - 1;
                        crate::game::layouts::DaEnBrosBase::at(this as usize).set_unk_6f0(left);
                        if left < 1 {
                            if walked {
                                platform::call2(
                                    vtable_method(this, 0x60, 0xD4),
                                    p32(this),
                                    p32(DAT_80352BB4),
                                );
                            }
                        } else {
                            platform::call1(vtable_method(this, 0x60, 0x28C), p32(this));
                        }
                    }
                } else {
                    platform::call1(DA_EN_BROS_BASE_CALC_MDL, p32(this));
                    platform::call1(vtable_method(this, 0x60, 0x2E8), p32(this));
                }
            }
        }
        _ => {}
    }
}

/// Release wrapper for the `0x8015F800` sub-object.
///
/// Byte-identical in effect to [`s_f_state_virtual_id_da_boss_demo_destruct`] and [`s_f_state_virtual_id_da_bullet_destruct`]: run
/// `0x8015F800(this, 0)`, then free a positive `mode`. The original repeats the
/// null test inside the taken branch (`cmpi`/`beq` twice) because the call is
/// the inlined body's own guard; it is reproduced for shape fidelity.
///
/// # Original
/// - Ghidra: `FUN_80026850` at `0x80026850` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026850_FUN_80026850.c`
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
/// high - the same three instructions as the translated `0x8001D710`, plus the
/// redundant branch at `0x80026874`, which re-tests the outer `cr0` without a
/// new compare.
pub unsafe fn s_f_state_virtual_id_da_en_bros_base_destruct(this: usize, mode: i32) -> usize {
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

/// Walks up to five links of the `+0x30` animation chain.
///
/// At each level the child is probed through virtual slot `+0xC`; a non-zero
/// answer returns the current parent. If all five probes answer zero, the body
/// recurses on the last child's `+0x30`. `0x8001D850` and `0x8001F4C0` are the
/// same body; this copy differs only in its address.
///
/// # Original
/// - Ghidra: `FUN_800269b0` at `0x800269B0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800269b0_FUN_800269b0.c`
///
/// # Arguments
/// - `this`: head of the animation chain.
///
/// # Returns
/// The first parent whose child answered non-zero, or the recursive result.
///
/// # Side effects
/// Calls virtual slot `+0xC` up to five times per level.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a readable vtable; the
/// chain must eventually end (the original has the same unbounded recursion).
///
/// # Confidence
/// high - byte-identical to the translated `0x8001D850`; the five unrolled
/// probes and the tail recursion are literal.
pub unsafe fn s_f_state_virtual_id_da_en_bros_base_super_id(this: usize) -> usize {
    let mut object = this;
    let mut probes = 5;
    while probes != 0 {
        let child = BroBaseObject::at(object as usize).unk_30() as usize;
        let test = vtable_method(object, 0x30, 0xC);
        // observed: r3 = the child (`lwz r3,0x30(r3)`) at the `bctrl`.
        if platform::call1(test, p32(child)) != 0 {
            return object;
        }
        object = child;
        probes -= 1;
    }
    platform::in_frame(0x8002_69B0u32, || s_f_state_virtual_id_da_en_bros_base_super_id(BroBaseObject::at(object as usize).unk_30() as usize))
}

/// Compares the part of a name that follows the first `':'`.
///
/// Both strings are searched for `0x3A`; the needle keeps everything after the
/// separator, and the candidate name comes from the object's virtual slot
/// `+0x20`. The two tails are compared through `0x802E1AB4`, and the body
/// answers `true` when they are equal.
///
/// Note the asymmetry that the original really has: the needle's post-colon
/// pointer is only advanced when `0x802E1C40` found a separator, while the
/// candidate's pointer is advanced unconditionally (`addi r3,r3,1` with no null
/// test), so a candidate without a separator compares from offset `1`. The
/// reconstruction keeps both behaviours.
///
/// # Original
/// - Ghidra: `FUN_80026a90` at `0x80026A90` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026a90_FUN_80026a90.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the candidate name.
/// - `name`: needle name, a NUL-terminated string.
///
/// # Returns
/// `true` when the two post-colon tails compare equal.
///
/// # Side effects
/// One virtual call and two string walks; no writes.
///
/// # Safety
/// `name` and the string returned by slot `+0x20` must be readable
/// NUL-terminated strings.
///
/// # Confidence
/// medium - byte-identical to the translated `0x8001D930`, so the sequence is
/// proven, but `0x802E1C40`/`0x802E1AB4` are identified as string helpers only
/// by this call shape.
pub unsafe fn s_f_state_id_da_en_bros_base_is_same_name(this: usize, name: usize) -> bool {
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
/// embedded interface descriptor at `a + 0x18` in `r12`.
///
/// The raw words are `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
/// `bl 0x802dcbfc`, so the first operand becomes the third call argument and
/// the second operand is passed twice. `0x802DCBFC` is the three-word
/// descriptor trampoline (`r12[0]` is added to `r3`, `r12[1]` selects a vtable
/// slot, `r12[2]` is the table base), which is why the descriptor address and
/// not the bare object pointer travels in `r12`.
///
/// # Original
/// - Ghidra: `FUN_80026b50` at `0x80026B50` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026b50_FUN_80026b50.c`
/// - observed: the decompiled body prints `FUN_802dcbfc(b, b, a)` because the
///   export drops the `r12` operand.
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word descriptor.
///
/// # Confidence
/// high - twelve literal instructions, and the `r12` selector matches the
/// trampoline body at `0x802DCBFC`.
pub unsafe fn s_f_state_id_da_en_bros_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Twin of [`s_f_state_id_da_en_bros_base_execute_state`] with the descriptor at `a + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80026b80` at `0x80026B80` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026b80_FUN_80026b80.c`
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_bros_base_execute_state`] apart from `addi r12,r5,0x24`.
pub unsafe fn s_f_state_id_da_en_bros_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
