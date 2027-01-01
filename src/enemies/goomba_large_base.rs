//! `daEnLkuriboBase_c`: 21 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


// ===========================================================================
// Model builder
// ===========================================================================

use super::common_ag::*;
use crate::game::layouts::{AgBoyoRecord, DBaseActor, DEn, DaEnLkuriboBase, GoombaLargeBaseContact, GoombaLargeBaseContactObject, GoombaLargeBaseNode};

/// Builds the `kuriboBig` model and both animation records of the scene.
///
/// Sequence, in original order:
/// 1. `0x800690C0(+0x524, -1, DAT_80377C48, 0, 0x20)` clears/allocates the
///    scratch buffer.
/// 2. `0x800DF180(*(r13 - 0x5648) + 4, "kuriboBig",
///    "g3d/kuriboBig.brres")` loads the archive into `+0x540`.
/// 3. `0x80239E30(+0x540, "kuriboBig")` resolves the model.
/// 4. `0x80169D90(+0x544, &model, +0x524, 0x23, 1, 0)` binds it into the
///    primary record and `0x80064BD0(+0x544)` applies it.
/// 5. `0x8023A0B0(+0x540, "walk")` resolves the clip (`r13 - 0x7DD8` is the
///    inline `.sdata` copy, not a name-table pointer).
/// 6. `0x801650D0(+0x584, &model, &clip, +0x524, 0)` binds model and clip into
///    the first animation record.
/// 7. `0x8023A200(+0x540, "walk")` resolves the second animation and its
///    handle is stored to `+0x5BC`.
/// 8. `0x80166830(+0x5C0, &model, &second, +0x524, 0, 1)` binds it.
/// 9. `0x80166BD0(+0x5C0, +0x544, &*(+0x5BC), 0, 0)` starts the animation
///    against the re-read handle, then `0x800690E0(+0x524)` detaches the
///    buffer.
///
/// # Original
/// - Ghidra: `FUN_80033310` at `0x80033310` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033310_FUN_80033310.c`
///
/// # Arguments
/// - `this`: `kuriboBig` scene; buffer `+0x524`, archive `+0x540`, model
///   `+0x544`, first animation `+0x584`, handle `+0x5BC`, second animation
///   `+0x5C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, allocates a model plus two animation records and
/// writes `+0x540`, `+0x5BC`.
///
/// # Safety
/// `+0x524` must be the cleared buffer, the archive root at
/// `SDA_BASE - 0x5648` must be loaded, and both records must accept the
/// six-/five-operand bindings.
///
/// # Confidence
/// medium - every load, offset, immediate and call is literal; the `0x23`
/// flag word and the roles of `0x8023A0B0`/`0x8023A200` are identified only
/// from their call shape and the adjacent `.sdata` strings. The body is the
/// `kuriboBig` twin of the already translated [`da_en_bros_base_create_mdl`], with the two
/// closing calls in the opposite order (`0x80166BD0` first, then
/// `0x800690E0`) and the final slot flags `(0, 0)` instead of `(0, 1)`.
pub unsafe fn da_en_lkuribo_base_create_mdl(this: usize) {
    let lkuribo_base = DaEnLkuriboBase::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(lkuribo_base.unk_524_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        p32(S_KURIBO_BIG_D),
        p32(S_G3D_KURIBO_BIG_BRRES_D),
    );
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_540(archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnLkuriboBase::OFFSET_UNK_540), p32(S_KURIBO_BIG_D)));
    platform::call6(
        MDL_CREATE,
        p32(lkuribo_base.unk_544_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(lkuribo_base.unk_524_addr() as usize),
        0x23,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(lkuribo_base.unk_544_addr() as usize));

    let mut animation = crate::platform::GuestLocal::new(platform::call2(
        RES_FILE_GET_RES_ANM_CHR,
        p32(this + DaEnLkuriboBase::OFFSET_UNK_540),
        p32(S_KURIBO_ANIM_WALK_D),
    ));
    platform::call5(
        ANM_CHR_CREATE,
        p32(lkuribo_base.unk_584_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(animation.as_mut_ptr() as usize),
        p32(lkuribo_base.unk_524_addr() as usize),
        0,
    );

    let mut second = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, p32(this + DaEnLkuriboBase::OFFSET_UNK_540), p32(S_KURIBO_ANIM_WALK_D)));
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_5bc(*second);
    platform::call6(
        ANM_TEX_PAT_CREATE,
        p32(lkuribo_base.unk_5c0_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(second.as_mut_ptr() as usize),
        p32(lkuribo_base.unk_524_addr() as usize),
        0,
        1,
    );

    // observed: the start call re-reads the handle from `+0x5BC` instead of
    // reusing the local, exactly as in `0x80023F80`.
    let mut handle = crate::platform::GuestLocal::new(crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_5bc());
    platform::call5(
        ANM_TEX_PAT_SET_ANM,
        p32(lkuribo_base.unk_5c0_addr() as usize),
        p32(lkuribo_base.unk_544_addr() as usize),
        p32(handle.as_mut_ptr() as usize),
        0,
        0,
    );
    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(lkuribo_base.unk_524_addr() as usize));
}

// ===========================================================================
// Sprite transform and bone binder
// ===========================================================================

/// Builds the full sprite transform of the `kuriboBig` scene and then binds
/// the model with the `+0xDC..+0xE4 + +0x75C..+0x764` translation.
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
/// 9. `0x8016A170(+0x544, +0x7C)` binds the sprite, then
///    `0x8016A150(+0x544, &{+0xDC + +0x75C, +0xE0 + +0x760, +0xE4 + +0x764})`
///    binds the model offset and `0x8016A1A0(+0x544, 0)` resets its state.
///
/// # Original
/// - Ghidra: `FUN_800334f0` at `0x800334F0` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800334f0_FUN_800334f0.c`
///
/// # Arguments
/// - `this`: scene with position `+0xAC`, angles `+0x100`, sprite record
///   `+0x7C`, lift `+0xD4`, source `+0xDC..+0xE4`, model displacement
///   `+0x75C..+0x764` and model `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the three angles in place, emits two translation matrices, binds
/// the model and writes the composed translation record.
///
/// # Safety
/// `this + 0x7C` must be a live sprite record and `+0x544` a live model.
///
/// # Confidence
/// medium - the transform order, both `+0xD4` matrices, the six summed floats
/// and every call are literal; the NW4R helper roles are inferred from their
/// call shapes. Ghidra prints the zero constant as `unaff_r2 - 0x7B74`, which
/// the disassembly (`lfs f1,-0x7B74(r2)` at `0x8003356C` and `0x800335AC`)
/// confirms. The body is the `kuriboBig` twin of the already translated
/// `0x80024190`, differing only in the final three-float binding, which
/// `0x80024190` takes straight from `+0xDC`.
pub unsafe fn da_en_lkuribo_base_calc_mdl(this: usize) {
    let body = DBaseActor::at(this);
    let lkuribo_base = DaEnLkuriboBase::at(this);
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
    platform::call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        p32(position.as_mut_ptr() as usize),
        p32(angles.as_mut_ptr() as usize),
        1,
    );

    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    // observed: the second angle is written before the two vertical matrices,
    // the first between them and the third after both.
    let mut second = crate::platform::GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );

    let zero = platform::read_f32(F32_SDA2_ZERO_7B74_D);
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

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(lkuribo_base.unk_544_addr() as usize), p32(body.matrix_addr() as usize));

    // observed: the translation is the source position plus the model
    // displacement, summed per component from `+0xDC`/`+0x75C`,
    // `+0xE0`/`+0x760` and `+0xE4`/`+0x764`.
    let mut translation = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).scale().x() + crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_75c(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().y() + crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_760(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().z() + crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_764(),
    ]);
    platform::call2(
        SCN_LEAF_SET_SCALE,
        p32(lkuribo_base.unk_544_addr() as usize),
        p32(translation.as_mut_ptr() as usize),
    );
    platform::call2(SCN_LEAF_CALC, p32(lkuribo_base.unk_544_addr() as usize), 0);
}

/// Binds the `leg_left`, `leg_right` and `brow` animations of the model.
///
/// The three `(name, destination)` pairs are, in call order:
/// `("leg_left", +0x718)`, `("leg_right", +0x724)`, `("brow", +0x730)`.
/// For each pair the original
/// 1. asks `0x8023B200(&model_object, name)` for the bone node,
/// 2. takes its `+0x0C` word as the animation id (`0` when the lookup
///    answered null),
/// 3. `0x80168180(+0x544, id, &scratch)` builds the record into one shared
///    60-byte stack slot, and
/// 4. `0x8016F130(&scratch, destination)` copies it to the destination.
///
/// # Original
/// - Ghidra: `FUN_80033650` at `0x80033650` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033650_FUN_80033650.c`
///
/// # Arguments
/// - `this`: scene with model `+0x544` and the three animation destinations
///   `+0x718`/`+0x724`/`+0x730`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the three animation destination records.
///
/// # Safety
/// `+0x544` must be a live model, and each destination must be a writable
/// record of the size `0x8016F130` writes.
///
/// # Confidence
/// medium - the three names, the `+0xC` node word, all offsets and the
/// null-answer fallback are literal; the third name is the inline `.sdata`
/// string `"brow"` at `0x804278B0` (Ghidra prints it as `unaff_r13 - 0x7DD0`,
/// which the disassembly confirms). The roles of `0x8023B200`
/// (node/name lookup) and `0x80168180` (animation builder) are inferred from
/// their call shapes and from the `+0xC` field access.
pub unsafe fn da_en_lkuribo_base_calc_jnt(this: usize) {
    let lkuribo_base = DaEnLkuriboBase::at(this);
    let mut model_object = crate::platform::GuestLocal::new([platform::call1(FN_80168400_D, p32(lkuribo_base.unk_544_addr() as usize))]);
    let model_object_ptr = p32(model_object.as_mut_ptr() as usize);

    for (name, destination) in [
        (S_LEG_LEFT_D, 0x718usize),
        (S_LEG_RIGHT_D, 0x724),
        (S_BROW_D, 0x730),
    ] {
        let node = platform::call2(FN_8023B200_D, model_object_ptr, p32(name));
        let node_obj = GoombaLargeBaseNode::at(node as usize);
        let id = if node == 0 {
            0
        } else {
            node_obj.unk_c()
        };
        let mut scratch = crate::platform::GuestLocal::new([0u32; 15]);
        platform::call3(
            BMDL_GET_NODE_WORLD_MTX,
            p32(lkuribo_base.unk_544_addr() as usize),
            id,
            p32(scratch.as_mut_ptr() as usize),
        );
        platform::call2(
            FN_8016F130_D,
            p32(scratch.as_mut_ptr() as usize),
            p32(this + destination),
        );
    }
}

// ===========================================================================
// Mode dispatcher and burst body
// ===========================================================================

/// Dispatches on the four-argument mode predicate of the scene.
///
/// Sequence (observed): `0x800964A0(this, contact, object, 0)` answers the
/// mode.
/// - mode `1` and mode `3`: virtual `+0x2D8`, then `+0x2DC` of the `+0x60`
///   vtable, then set bit 1 of `*(contact + 0xA1)`, then forward the shared
///   `0x8035366C` record to virtual `+0xD4`;
/// - mode `0`: `0x80095C20(this, contact, object)` runs the base collision
///   reply;
/// - any other mode: nothing.
///
/// # Original
/// - Ghidra: `FUN_800337f0` at `0x800337F0` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800337f0_FUN_800337f0.c`
///
/// # Arguments
/// - `this`: the scene (class vtable at `+0x60`).
/// - `contact`: the collision record; byte `+0xA1` receives bit 1.
/// - `object`: forwarded as the third argument of the predicate and of
///   `0x80095C20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls, one byte update and, in mode `0`, one non-virtual
/// collision reply.
///
/// # Safety
/// `+0x60` must be a live vtable with the `+0xD4`/`+0x2D8`/`+0x2DC` slots and
/// `contact + 0xA1` writable.
///
/// # Confidence
/// high - the three modes, both byte operations and every slot are literal.
/// Ghidra prints the predicate as `FUN_800964a0()` with no operands; the
/// disassembly at `0x800337F8..0x80033818` sets `r6 = 0` and passes the three
/// live arguments, so the call is `(this, contact, object, 0)`. Modes `1` and
/// `3` have byte-identical bodies, which is why they share one arm.
pub unsafe fn da_en_lkuribo_base_normal_vs_pl_hit_check(this: usize, contact: usize, object: u32) {
    let contact_obj = GoombaLargeBaseContact::at(contact);
    let mode = platform::call4(FN_800964A0_D, p32(this), p32(contact), object, 0);
    if mode == 1 || mode == 3 {
        let first = vtable_method(this, 0x60, 0x2D8);
        platform::call1(first, p32(this));
        let second = vtable_method(this, 0x60, 0x2DC);
        platform::call1(second, p32(this));
        let flags = contact_obj.unk_a1();
        contact_obj.set_unk_a1(flags | 2);
        let animation = vtable_method(this, 0x60, 0xD4);
        platform::call2(animation, p32(this), p32(DAT_8035366C_D));
    } else if mode == 0 {
        platform::call3(FN_80095C20_D, p32(this), p32(contact), object);
    }
}

/// Decrements the `+0x748` countdown and either launches the burst or steps
/// the state machine.
///
/// Sequence (observed): the side flag is
/// `!(0.0 <= *(f32 *)(contact_object + 0xE8))`, i.e. `1` when that float is
/// negative. `+0x748` is decremented as a signed halfword.
/// - when the new value is below `1`:
///   1. the contact object's class byte is the first byte of the pointer
///      returned by virtual `+0x6C`;
///   2. virtual `+0x15C` of this scene runs;
///   3. `0x8006CED0(&position, this)` reads the scene position;
///   4. `0x80066630(*(r13 - 0x5940), &position, side, 3, 0)` requests the
///      effect;
///   5. the launch record is written: `+0x414 = side_table[side]`
///      (`{1.5, -1.5}` at `0x8042C1B0`), `+0x418 = 3.9`, `+0x41C = -4.0`,
///      `+0x420 = -0.24375`, `+0x424 = 0x80357BF4`, `+0x428` = the `+0x510`
///      effect handle, `+0x42C = 0xFFFFFFFF`, `+0x430 = side`,
///      `+0x431 = class byte`, `+0x432 = 1`;
/// - otherwise: the three-word descriptor `{0, -1, 0x80034140}` is copied to
///   the stack, installed through `0x80034060(this, &descriptor)` and virtual
///   `+0x2D4` is called.
///
/// # Original
/// - Ghidra: `FUN_80033a30` at `0x80033A30` (456 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033a30_FUN_80033a30.c`
///
/// # Arguments
/// - `this`: the scene; countdown `+0x748`, effect handle `+0x510`, launch
///   record `+0x414..+0x432`.
/// - `_unused`: Ghidra's `param_2`; no instruction in the body reads `r4`.
/// - `contact`: collision record; word `+0x04` is the contact object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Decrements `+0x748`, reads a position, requests one effect and either
/// writes the ten-word launch record or installs a state descriptor.
///
/// # Safety
/// `contact + 4` must hold a live object with a `+0x60` vtable, and the whole
/// `+0x414..+0x432` range must be writable.
///
/// # Confidence
/// medium - every offset, immediate, table and call is literal, and the dead
/// eight-word stack copy is documented below; the roles of the launch record
/// fields and of the `0x80357BF4` / `0xFFFFFFFF` words are inferred from their
/// stores, not from recovered types.
///
/// observed (Ghidra artefact): the original copies eight words from
/// `0x802EE678` into the stack block and then overwrites `+0x00..+0x0C` of it
/// with the four floats before anything reads them, so those four words
/// (`0x802EE678..0x802EE684`, all zero) are never live and are not modelled.
/// Words `0x10`/`0x14`/`0x18`/`0x1C` (`0x80357BF4`, `0`, `0xFFFFFFFF`, `0`)
/// are the ones actually stored.
pub unsafe fn da_en_lkuribo_base_hit_callback_fire(this: usize, _unused: u32, contact: usize) -> u32 {
    let contact_obj = GoombaLargeBaseContact::at(contact);
    let contact_object = contact_obj.unk_4() as usize;
    // observed: `clz(0.0 <= v) >> 5`, i.e. `1` when `v` is negative.
    let side = (!(platform::read_f32(F32_SDA2_ZERO_7B74_D) <= platform::read_f32(
        contact_object + GoombaLargeBaseContactObject::OFFSET_UNK_E8,
    ))) as u32;

    let remaining = crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_748() as i16 - 1;
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_748(remaining as u16);

    if remaining < 1 {
        let name = platform::call1(vtable_method(contact_object, 0x60, 0x6C), p32(contact_object));
        let class_byte = platform::read_u8(name as usize);

        let reset = vtable_method(this, 0x60, 0x15C);
        platform::call1(reset, p32(this));

        let mut position = crate::platform::GuestLocal::new([0u32; 3]);
        platform::call2(
            D_BASE_ACTOR_GET_CENTER_POS,
            p32(position.as_mut_ptr() as usize),
            p32(this),
        );
        platform::call5(
            FN_80066630_D,
            platform::read_u32(G_SDA_5940_D),
            p32(position.as_mut_ptr() as usize),
            side,
            3,
            0,
        );

        let side_velocity =
            crate::game::layouts::AgTblTableSide8042c1b0D::at(TABLE_SIDE_8042C1B0_D).item_0_f32(side as usize);
        let lift = platform::read_f32(F32_SDA2_6DAC_D);
        let forward = platform::read_f32(F32_SDA2_6DA8_D);
        let spin = platform::read_f32(F32_SDA2_6DB0_D);

        let handle = platform::call1(FN_8009F6D0_D, p32(this + DEn::OFFSET_UNK_510));

        crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
        crate::game::layouts::DEn::at(this as usize).set_death_speed_x(side_velocity);
        crate::game::layouts::DEn::at(this as usize).set_death_speed_y(lift);
        crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(forward);
        crate::game::layouts::DEn::at(this as usize).set_death_accel(spin);
        crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(DAT_802EE688_D));
        crate::game::layouts::DEn::at(this as usize).set_death_unk_428(handle);
        crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(DAT_802EE690_D));
        crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
        crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(class_byte);
    } else {
        let mut descriptor = crate::platform::GuestLocal::new([
            platform::read_u32(DAT_80304DEC_D),
            platform::read_u32(DAT_80304DF0_D),
            platform::read_u32(PTR_FN_80304DF4_D),
        ]);
        platform::call2(
            FN_80034060_D,
            p32(this),
            p32(descriptor.as_mut_ptr() as usize),
        );
        let release = vtable_method(this, 0x60, 0x2D4);
        platform::call1(release, p32(this));
    }

    1
}

/// Posts the positional sound `0x1FE` at the actor's `+0xAC` position.
///
/// # Original
/// - Ghidra: `FUN_80033d40` at `0x80033D40` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033d40_FUN_80033d40.c`
/// - observed: the only `blr` is at `0x80033D88`; the remaining four bytes of
///   the reported extent are the `0x00000000` alignment word before the
///   four-byte stub at `0x80033D90`.
///
/// # Arguments
/// - `this`: actor; `+0xAC`/`+0xB0` are the position pair copied into the
///   two-word record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two-word stack record and posts one positional sound through the
/// `SDA_BASE - 0x5924` manager.
///
/// # Safety
/// `this` must be readable at `+0xAC` and the sound manager must be live.
///
/// # Confidence
/// high - the two calls, the sound id `0x1FE` and the four argument registers
/// are literal; the shape is identical to the tail of `da_en_jimen_pakkun_base_hit_callback_fire` above.
pub unsafe fn da_en_lkuribo_base_hipsplit_se(this: usize) {
    let body = DBaseActor::at(this);
    let manager = platform::read_u32(G_SDA_5924_F);
    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        body.pos().addr,
    );
    platform::call4(
        FN_80197F00_F,
        manager,
        0x1FE,
        p32(record.as_mut_ptr() as usize),
        0,
    );
}

/// Plays the generic actor hit reaction: spawns `Wm_en_hit`, posts sound
/// `0x17B`, then overwrites the fourteen-word hit record at `+0x414`.
///
/// Sequence (observed): `0x800954D0(this, {+0xAC, +0xB0, 5500.0f})`,
/// `0x8006A4B0(&record, this + 0xAC)`, `0x80197F00(manager, 0x17B, &record,
/// 0)`, then eleven stores.
///
/// The `+0x414` word is loaded `lwzx`-style from the `0x8042C1B0` side table
/// and stored with `stfs`, so the table entry is a bit-reinterpreted `f32`.
/// `+0x418..+0x420` are the three SDA2 floats `3.9f`, `-4.0f` and `-0.24375f`
/// (`r2 - 0x6DAC`, `-0x6DA8`, `-0x6DB0`), `+0x424..+0x42C` are the three
/// words of the `0x802EE6A8` descriptor, `+0x430` is the side, `+0x431` the
/// `0x802EE6B5` byte (`0xFF`) and `+0x432` is latched to `1`.
///
/// # Original
/// - Ghidra: `FUN_80033f10` at `0x80033F10` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80033f10_FUN_80033f10.c`
/// - observed: the `blr` is at `0x8003405C`, so the extent is exactly
///   `0x150`. Ghidra's `DAT_802ee6a8`/`DAT_802ee6b4` block is the
///   `lis 0x802f` / `addi -0x1968` pair, i.e. `0x802EE698 + 0x10..0x1D`.
/// - observed: the eight stores at `0x80034028..0x80034050` only re-copy the
///   already-live values into the function's own dead stack slots
///   (`0x28..0x34(r1)`, `0x38..0x40(r1)`, `0x44(r1)`); they are omitted here.
///
/// # Arguments
/// - `this`: actor; `+0xAC`/`+0xB0` the position, `+0xB8` the x extent, `+0x414`
///   the hit record.
///
/// # Returns
/// Nothing (Ghidra's `void` return is confirmed by the untouched `r3` at the
/// `blr`).
///
/// # Side effects
/// Spawns one effect, posts one positional sound and writes eleven words.
///
/// # Safety
/// `this` must be live and the effect/sound managers initialised.
///
/// # Confidence
/// high - every load, store, table index and constant is literal. The side
/// byte is 1 exactly when `x - +0xB8 < 0.0f` or that difference is unordered:
/// the shipped sequence is `fcmpo cr0,f1,f0` / `cror 2,1,2` (EQ = EQ|GT) /
/// `mfcr` / `rlwinm 3,31,31` / `cntlzw` / `rlwinm 27,24,31`, whose `cntlzw`
/// only reaches 1 when the merged `GT|EQ` bit is clear - i.e. for `LT` and for
/// `UN`. This matches `da_en_shell_set_death_info_hasami`; the earlier wording had the polarity
/// inverted and was corrected in the final audit, and the Rust form was moved
/// from `<` to `!(>=)` in wave 227 so the NaN case answers 1 like the console.
pub unsafe fn da_en_lkuribo_base_set_death_info_hasami(this: usize) {
    let body = DBaseActor::at(this);
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    // observed: fcmpo/cror 2,1,2/mfcr/rlwinm/cntlzw yields 1 iff the
    // difference is not `>= 0.0`, i.e. for strictly negative **and** unordered.
    let side = if !((x - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x()) >= read_f32(F32_SDA2_7B74_E)) {
        1u32
    } else {
        0u32
    };

    // observed: the vector handed to 0x800954D0 is built at 0x18(r1) from the
    // two live position words and the SDA2 5500.0f; the copies at 0x10(r1)
    // and 0x14(r1) are dead.
    let mut effect_position = crate::platform::GuestLocal::new([x, y, read_f32(F32_SDA2_7B70_E)]);
    platform::call2(
        FN_800954D0_E,
        this as u32,
        p32(effect_position.as_mut_ptr() as usize),
    );

    let manager = platform::read_u32(G_SDA_5924_F);
    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        body.pos().addr,
    );
    platform::call4(
        FN_80197F00_F,
        manager,
        0x17B,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    // observed: `lwzx` off `0x8042C1B0` followed by `stfs` - the table entry is
    // reinterpreted as a float, exactly as in `da_en_bros_base_hit_callback_hip_attk`.
    let colour = read_f32(TABLE_HIT_COLOURS + side as usize * 4);
    let shared_424 = platform::read_u32(DAT_802EE6A8_E);
    let shared_428 = crate::game::layouts::AgTblDat802ee6a8E::at(DAT_802EE6A8_E).word_4();
    let shared_42c = crate::game::layouts::AgTblDat802ee6a8E::at(DAT_802EE6A8_E).word_8();
    let flag = crate::game::layouts::AgTblDat802ee6a8E::at(DAT_802EE6A8_E).word_d_u8();

    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(colour);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(F32_SDA2_6DAC));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(F32_SDA2_6DB0));
    crate::game::layouts::DEn::at(this as usize).set_death_state(shared_424);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(shared_428);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(shared_42c);
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(flag);
    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
}

/// Installs a three-word state descriptor into `+0x74C..+0x754` and restarts
/// the `+0x758` state machine.
///
/// When the current descriptor is non-zero (`0x802DCB90(+0x74C) != 0`) the
/// body first sets `+0x758 = 2` and re-dispatches, then copies `record[0]`,
/// `record[1]`, `record[2]` into `+0x74C`, `+0x750`, `+0x754`, clears
/// `+0x758` and dispatches again.
///
/// # Original
/// - Ghidra: `FUN_80034060` at `0x80034060` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034060_FUN_80034060.c`
/// - observed: both dispatches put `this + 0x74C` in `r12` before the
///   `bl 0x802DCBFC`; the stub takes its table pointer from `r12`, so only
///   `r3` is an argument here (same convention as the other `0x802DCBFC`
///   call sites in this module).
///
/// # Arguments
/// - `this`: actor whose record lives at `+0x74C`.
/// - `record`: address of three readable words `{state, arg, handler}`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May store `2` in `+0x758`, then writes the three-record words and `0`.
///
/// # Safety
/// `this + 0x74C` and `record` must be readable/writable as described, and the
/// descriptor at `this + 0x74C` must be live.
///
/// # Confidence
/// high - the guard, the copy order and both dispatches are literal; both use
/// `r3 = this` and `addi r12,r30,0x74C`, which `interface_call` models. The roles
/// of the three words are inferred from [`DAT_80304DF8_E`]
/// (`{0, -1, 0x80034120}`).
pub unsafe fn da_en_lkuribo_base_set_boyo_func(this: usize, record: usize) {
    let rec_record = AgBoyoRecord::at(record);
    if platform::call1(FN_802DCB90_E, (this + DaEnLkuriboBase::OFFSET_UNK_74C) as u32) != 0 {
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_758(2);
        interface_call(this, this as u32, 0x74C);
    }

    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_750(rec_record.unk_4());
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_74c(platform::read_u32(record));
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_754(rec_record.unk_8());
    crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_758(0);
    interface_call(this, this as u32, 0x74C);
}

/// Per-frame update of the damage-state record `+0x74C`.
///
/// State `0` arms the record: the three scale copies `+0x75C`/`+0x760`/`+0x764`
/// become `0.0f`, the angle `+0x76C` is cleared, the count `+0x768` becomes
/// `2` and the state becomes `1`.
///
/// State `1` advances `+0x76C` by a quarter turn (`0x2000`) and evaluates
/// `sin(1/256 * old_angle)`, then
/// `scale = 0.5 * ((count < 2 ? 0.2 * 0.5 : 0.2) * (1.0 + sin))` into all
/// three scale copies. When the angle wraps back to `0` the count is
/// decremented and, on dropping below `1`, the `0x80304DF8` descriptor
/// `{0, -1, 0x80034120}` is installed through [`da_en_lkuribo_base_set_boyo_func`].
///
/// # Original
/// - Ghidra: `FUN_80034140` at `0x80034140` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034140_FUN_80034140.c`
/// - observed: the `blr` is at `0x80034250`; the extent is `0x114` (276
///   bytes), which is what `functions.tsv` reports (the wave-206 lane JSON's
///   `136` is a prologue-artefact value).
/// - observed: Ghidra's `ldexpf`/GQR jungle at `0x800341A8` is the
///   `extsh` + `psq_l ... ,1,3` integer-to-float conversion: the stacked
///   halfword is `extsh(old + 0x2000) - 0x4000` (`addi r0,r3,-0x4000`),
///   widened unsigned, so the sine argument is `(u16)(old - 0x2000) / 256`.
///
/// # Arguments
/// - `this`: actor carrying the record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x75C..+0x764`, `+0x768`, `+0x76C` and `+0x758`; on the terminal
/// frame calls [`da_en_lkuribo_base_set_boyo_func`], which re-dispatches the state record.
///
/// # Safety
/// `this` must be writable over `+0x758..+0x770`; `0x80237BD0` must be the
/// sine wrapper and `0x802DCBFC` must accept the installed descriptor.
///
/// # Confidence
/// high - both states, all six SDA2 constants (`0.0f`, `1/256`, `1.0f`,
/// `0.2f`, `0.5f` and the `0.5f` damper) and the signed count test
/// (`bge` after `addic.`) are literal. The float order
/// `0.5 * (weight * (1.0 + sin))` keeps the original's two multiplications.
pub unsafe fn da_en_lkuribo_base_fire_boyo_proc(this: usize) {
    let state = crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_758();

    if state == 0 {
        let zero = read_f32(F32_SDA2_7B74_E);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_75c(zero);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_760(zero);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_764(zero);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_76c(0);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_768(2);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_758(1);
    } else if state == 1 {
        let angle = crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_76c() as i16;
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_76c(angle.wrapping_add(0x2000) as u16);

        // `extsh r3,r0; addi r0,r3,-0x4000; sth; psq_l ..,1,3`: the new angle
        // minus a quarter turn, widened unsigned.
        let turn = angle.wrapping_add(0x2000).wrapping_sub(0x4000) as u16;
        let wave = call_f32_f32_a(FN_80237BD0_A, read_f32(F32_SDA2_7B6C_E) * turn as f32);

        let mut weight = read_f32(F32_SDA2_7B64_E);
        if (crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_768() as i32) < 2 {
            weight *= read_f32(F32_SDA2_7B60_E);
        }
        let scale = read_f32(F32_SDA2_7B60_E) * (weight * (read_f32(F32_SDA2_7B68_E) + wave));

        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_75c(scale);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_760(scale);
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_764(scale);

        if crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_76c() as i16 == 0 {
            let next = crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_768().wrapping_sub(1);
            crate::game::layouts::DaEnLkuriboBase::at(this as usize).set_unk_768(next);
            if (next as i32) < 1 {
                let mut record = crate::platform::GuestLocal::new([
                    platform::read_u32(DAT_80304DF8_E),
                    crate::game::layouts::AgTblDat80304df8E::at(DAT_80304DF8_E).word_4(),
                    crate::game::layouts::AgTblDat80304df8E::at(DAT_80304DF8_E).word_8(),
                ]);
                platform::in_frame(0x8003_4060u32, || da_en_lkuribo_base_set_boyo_func(this, record.as_mut_ptr() as usize));
            }
        }
    }
}

/// Binds one named clip to the `+0x584` holder, blends it onto `+0x544` and
/// re-applies the `1.0f` scale on `+0x584`.
///
/// Sequence (observed): `0x8023A0B0(+0x540, clip)` resolves the handle,
/// `0x801651F0(+0x584, +0x544, &handle, flag)` binds it, `0x80169F80(blend,
/// +0x544, +0x584)` applies the blend, and `0x801680E0(1.0f, +0x584)` restores
/// the scale.
///
/// # Original
/// - Ghidra: `FUN_80034260` at `0x80034260` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034260_FUN_80034260.c`
/// - observed: the `blr` is at `0x800342E0`; the extent is `0x84` (132 bytes)
///   from `functions.tsv` (the lane JSON's `16` is a prologue artefact). The
///   prologue saves the blend with `stfd r31,0x20(r1)` and
///   `psq_st f31,0x28(r1),0,0`, which proves it is a 64-bit `f64` operand.
/// - observed: the object pointer is `r3` and the flag is `r5`
///   (`mr r30,r3` / `mr r31,r5`); Ghidra folds both into `param_1`/`param_2`
///   because `r4` (the clip) is only forwarded to `0x8023A0B0`, where the
///   decompiler dropped it.
///
/// # Arguments
/// - `blend`: the `f64` blend weight (the callers pass a `0.0f` load).
/// - `this`: the actor; `+0x540` model bank, `+0x544` model, `+0x584` holder.
/// - `clip`: the clip-name address for `0x8023A0B0`.
/// - `flag`: the fourth argument of `0x801651F0` (`1` at both call sites).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the holder, starts the blend and rewrites the holder scale.
///
/// # Safety
/// `this` must be live, `clip` must point to a NUL-terminated name and the
/// model bank must be initialised.
///
/// # Confidence
/// high - four calls, the `f64` receiver and the `lfs` `1.0f` tail are literal;
/// the shape is the twin of `da_en_jimen_pakkun_base_set_anm` in the wave-205 block.
pub unsafe fn da_en_lkuribo_base_set_anm(blend: f64, this: usize, clip: u32, flag: u32) {
    let lkuribo_base = DaEnLkuriboBase::at(this);
    let handle = crate::platform::GuestLocal::new( platform::call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnLkuriboBase::OFFSET_UNK_540) as u32, clip));
    platform::call4(
        ANM_CHR_SET_ANM,
        lkuribo_base.unk_584_addr(),
        lkuribo_base.unk_544_addr(),
        p32((handle.as_ptr() as *const u32) as usize),
        flag,
    );
    w205f_call_f64_u32x2(
        FN_80169F80_F,
        blend,
        lkuribo_base.unk_544_addr(),
        lkuribo_base.unk_584_addr(),
    );
    call_f32_1u(
        BANM_SET_RATE,
        read_f32(F32_SDA2_7B68_E),
        lkuribo_base.unk_584_addr(),
    );
}

/// Binds one named clip to the secondary `+0x5C0` animation record and fades it
/// in.
///
/// Sequence (observed): `0x8023A200(+0x540, clip)` resolves the handle,
/// `0x80166BD0(+0x5C0, +0x544, &handle, 0, flag)` binds it, virtual slot `+0x18`
/// of `*(+0x544)` is called with `(+0x544, +0x5C0)`, then `0x80166EF0(0.0f,
/// +0x5C0, 0)` and `0x80166F10(1.0f, +0x5C0, 0)` set the two weights.
///
/// # Original
/// - Ghidra: `FUN_800342f0` at `0x800342F0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800342f0_FUN_800342f0.c`
/// - observed: the `blr` is at `0x8003437C`, so the extent is `0x90` exactly.
///   The object is `r3`, the clip is the forwarded `r4` and the flag is `r5`
///   (`mr r31,r5` then `mr r7,r31`); Ghidra prints `param_3` for the flag.
/// - observed: `0x80166EF0`/`0x80166F10` take their rate in `f1` and the
///   `+0x5C0` record plus index in `r3`/`r4`.
///
/// # Arguments
/// - `this`: the actor; `+0x540` model bank, `+0x544` model, `+0x5C0` the
///   secondary animation record.
/// - `clip`: the clip-name address for `0x8023A200`.
/// - `flag`: the fifth argument of `0x80166BD0` (`1` at both call sites).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the secondary record, calls one virtual method and writes two
/// weights.
///
/// # Safety
/// `this` must be live and `clip` must point to a NUL-terminated name.
///
/// # Confidence
/// high - every call, both constants, the virtual slot `+0x18` and both `0`
/// indices are literal.
pub unsafe fn da_en_lkuribo_base_set_tex_anm(this: usize, clip: u32, flag: u32) {
    let lkuribo_base = DaEnLkuriboBase::at(this);
    let mut handle = crate::platform::GuestLocal::new( platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + DaEnLkuriboBase::OFFSET_UNK_540) as u32, clip));
    platform::call5(
        ANM_TEX_PAT_SET_ANM,
        lkuribo_base.unk_5c0_addr(),
        lkuribo_base.unk_544_addr(),
        p32((handle.as_mut_ptr() as *mut u32) as usize),
        0,
        flag,
    );

    let method = vtable_method(lkuribo_base.unk_544_addr() as usize, 0, 0x18);
    platform::call2(method, lkuribo_base.unk_544_addr(), lkuribo_base.unk_5c0_addr());

    call_f32_2u(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(F32_SDA2_7B74_E),
        lkuribo_base.unk_5c0_addr(),
        0,
    );
    call_f32_2u(
        FN_80166F10_E,
        read_f32(F32_SDA2_7B68_E),
        lkuribo_base.unk_5c0_addr(),
        0,
    );
}

/// Chooses the hit side against a second object and applies the result to the
/// `+0x348`/`+0x102` state.
///
/// The side byte comes from `0x80064A30(other + 0xAC + other + 0xD0,
/// this + 0xAC + this + 0xD0)` - note the *other* object is the first operand.
/// The `+0x394` member's virtual `+0x28` returns an object whose virtual
/// `+0x14` is then queried with the `0x8035362C` BSS object; a non-zero answer
/// makes the body hand the `0x803535EC` object to this object's virtual
/// `+0xD4`. Finally `+0x102` becomes the `0x8042C1A4` limit selected by the
/// side (`{8192, -8192, 1024, -1024}`) and virtual `+0x2C8` runs.
///
/// # Original
/// - Ghidra: `FUN_80034380` at `0x80034380` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034380_FUN_80034380.c`
/// - observed: the `blr` is at `0x80034448`, so the extent is `0xCC` exactly.
/// - observed: the "non-zero" test is `neg` / `or` / `rlwinm. r0,r0,0,31,31`
///   (the exported text prints the rotate wrongly); it is the sign bit of
///   `-x | x`, i.e. `x != 0`.
///
/// # Arguments
/// - `this`: actor; `+0x394` member object, `+0x60` vtable, `+0x348` side byte,
///   `+0x102` angle limit.
/// - `other`: the second actor compared by `0x80064A30`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348` and `+0x102`, may invoke virtual `+0xD4`, and always runs
/// virtual `+0x2C8`.
///
/// # Safety
/// Both actors must be live, the `+0x394` member must expose slots `+0x28` and
/// its result slot `+0x14`, and the table at `0x8042C1A4` must be readable.
///
/// # Confidence
/// high - the operand order of `0x80064A30`, the two virtual chains, the
/// `lhzx` index scaling and the `+0x348`-selected limit are literal. The two
/// `0x8035xxxx` objects are BSS data whose type is unknown.
pub unsafe fn da_en_lkuribo_base_set_turn_by_player_hit(this: usize, other: usize) {
    let other_body = DBaseActor::at(other);
    let side = call_2f_2u(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        other_body.pos().x() + other_body.center_offset().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        0,
        0,
    ) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);

    let member = vtable_method(this + 0x394, 0, 0x28);
    let queried = platform::call1(member, (this + crate::enemies::common_ag::STATE_MGR) as u32) as usize;

    let query = vtable_method(queried, 0, 0x14);
    let found = platform::call2(query, queried as u32, DAT_8035362C_E as u32);

    if found != 0 {
        let attach = vtable_method(this, 0x60, 0xD4);
        platform::call2(attach, this as u32, DAT_803535EC_E as u32);
    }

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((crate::game::layouts::AgTblTableAngleLimits::at(TABLE_ANGLE_LIMITS).item_0_u16(side as usize)) as i16);

    let refresh = vtable_method(this, 0x60, 0x2C8);
    platform::call1(refresh, this as u32);
}

/// Forwards `{+0x73C, +0x734, +0x738}` to the owner object's virtual `+0x408`.
///
/// `0x8005F900(+0x744)` resolves the owner object, then virtual `+0x408` is
/// invoked on it with this actor and the three-float stack vector. The word
/// order is genuinely `x = +0x73C`, `y = +0x734`, `z = +0x738`.
///
/// # Original
/// - Ghidra: `FUN_800344c0` at `0x800344C0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800344c0_FUN_800344c0.c`
/// - observed: the `blr` is at `0x80034518`, so the extent is `0x5C` exactly.
///
/// # Arguments
/// - `this`: actor; `+0x744` owner handle and the `+0x734`/`+0x738`/`+0x73C`
///   word triple.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one virtual method; no field of `this` is written.
///
/// # Safety
/// `+0x744` must resolve to an object exposing the `+0x60` vtable slot
/// `+0x408`.
///
/// # Confidence
/// high - the resolver, the slot, the receiver and the three loads (in their
/// unusual order) are literal.
pub unsafe fn da_en_lkuribo_base_press_attach(this: usize) {
    let owner = platform::call1(DA_PY_MNG_GET_PLAYER, crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_744()) as usize;

    let mut vector = crate::platform::GuestLocal::new([
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_73c(),
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_734(),
        crate::game::layouts::DaEnLkuriboBase::at(this as usize).unk_738(),
    ]);

    let method = vtable_method(owner, 0x60, 0x408);
    platform::call2(
        method,
        owner as u32,
        p32(vector.as_mut_ptr() as usize),
    );
}

/// Plays the `"damage"` clip pair and zeroes the render-state words.
///
/// [`da_en_lkuribo_base_set_anm`] is called with a `0.0f` blend and the `"damage"` name, then
/// [`da_en_lkuribo_base_set_tex_anm`] with the same name and flag `1`. Afterwards `+0xE8`,
/// `+0xEC` and `+0xF0` become `0.0f`, `+0x102` becomes `0` and `+0x390`
/// becomes `1`.
///
/// # Original
/// - Ghidra: `FUN_80034840` at `0x80034840` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034840_FUN_80034840.c`
/// - observed: the `blr` is at `0x800348A4`, so the extent is `0x68` exactly.
///   The blend is loaded with `lfs` from `r2 - 0x7B74` (`0.0f`) and the clip
///   is `addi r4,r13,-0x7DC8`, i.e. the string `"damage"` at `0x804278B8`.
///
/// # Arguments
/// - `this`: actor; `+0x540`/`+0x544`/`+0x584`/`+0x5C0` model and animation
///   records, `+0xE8..+0xF0` the scale triple.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two clip binds, one virtual call through `da_en_lkuribo_base_set_tex_anm`, and five stores.
///
/// # Safety
/// `this` must be a live actor whose model bank is initialised.
///
/// # Confidence
/// high - both calls, the string operand, the `0.0f` and the five stores are
/// literal. [`da_en_lkuribo_base_initialize_state_hip_split`] is the byte-identical twin.
pub unsafe fn da_en_lkuribo_base_initialize_state_press(this: usize) {
    platform::in_frame(0x8003_4260u32, || da_en_lkuribo_base_set_anm(
        read_f32(F32_SDA2_7B74_E) as f64,
        this,
        S_DAMAGE_E as u32,
        1,
    ));
    platform::in_frame(0x8003_42F0u32, || da_en_lkuribo_base_set_tex_anm(this, S_DAMAGE_E as u32, 1));

    let zero = read_f32(F32_SDA2_7B74_E);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(true);
}

/// Twin of [`da_en_lkuribo_base_initialize_state_press`]: the same `"damage"` bind pair and the same five
/// final stores.
///
/// # Original
/// - Ghidra: `FUN_80034a90` at `0x80034A90` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80034a90_FUN_80034a90.c`
/// - observed: the `blr` is at `0x80034AF4`, so the extent is `0x68` exactly.
///   All 26 instructions are word-for-word identical to `0x80034840`.
///
/// # Arguments
/// - `this`: actor, same field layout as [`da_en_lkuribo_base_initialize_state_press`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_en_lkuribo_base_initialize_state_press`].
///
/// # Safety
/// Same as [`da_en_lkuribo_base_initialize_state_press`].
///
/// # Confidence
/// high - identical instruction sequence to [`da_en_lkuribo_base_initialize_state_press`].
pub unsafe fn da_en_lkuribo_base_initialize_state_hip_split(this: usize) {
    platform::in_frame(0x8003_4260u32, || da_en_lkuribo_base_set_anm(
        read_f32(F32_SDA2_7B74_E) as f64,
        this,
        S_DAMAGE_E as u32,
        1,
    ));
    platform::in_frame(0x8003_42F0u32, || da_en_lkuribo_base_set_tex_anm(this, S_DAMAGE_E as u32, 1));

    let zero = read_f32(F32_SDA2_7B74_E);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(true);
}

/// Releases a `nokonokoB` record: `0x8015F800(this, 0)`, then frees the
/// storage through `0x802B9280` when the caller's flag is strictly positive.
///
/// # Original
/// - Ghidra: `FUN_80035320` at `0x80035320` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035320_FUN_80035320.c`
/// - observed: the only `blr` is at `0x80035374`, so the real extent is
///   `0x58` (88 bytes), exactly the `functions.tsv` size; eight zero bytes
///   follow up to the next entry at `0x80035380`.
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: destroy flag; `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged, so the caller can chain the release.
///
/// # Side effects
/// Destroys the embedded sub-object and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body one-to-one, and it is byte-identical to [`s_f_state_virtual_id_da_en_dpakkun_base_destruct`].
pub unsafe fn s_f_state_id_da_en_lkuribo_base_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Second copy of [`s_f_state_id_da_en_lkuribo_base_destruct`] with one extra, unreachable null test.
///
/// The shipped stream tests `r3` twice against zero (`cmpi` at `0x80035388`
/// is followed by two `beq cr0` arms, `0x800353A0` and `0x800353A4`). The
/// second test re-reads the same `cr0` the first branch already resolved, so
/// it is never taken and adds no parameter; the body is otherwise the same
/// release wrapper.
///
/// # Original
/// - Ghidra: `FUN_80035380` at `0x80035380` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035380_FUN_80035380.c`
/// - observed: the only `blr` is at `0x800353D8`, so the real extent is
///   `0x5C` (92 bytes) and matches `functions.tsv`; four zero bytes follow.
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: destroy flag; `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the embedded sub-object and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - the stream is [`s_f_state_id_da_en_lkuribo_base_destruct`] plus the dead `beq cr0,2` at
/// `0x800353A4`; the decompiler prints the duplicate as a nested
/// `if (param_1 != 0)`.
pub unsafe fn s_f_state_virtual_id_da_en_lkuribo_base_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        // observed: the original re-tests the same `cr0` here; always true.
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Descends the `+0x30` child chain, probing virtual slot `+0x0C` of each
/// child, and returns the node that was current when a probe answered
/// non-zero.
///
/// The shipped body unrolls five levels and then tail-recurses on `+0x30`;
/// every level performs `child = *(node + 0x30); probe(child); node = child`,
/// so the recursion is a loop and the reconstruction keeps it as one.
///
/// # Original
/// - Ghidra: `FUN_800354d0` at `0x800354D0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800354d0_FUN_800354d0.c`
/// - observed: the only `blr` is at `0x800355AC`, so the real extent is
///   `0xDC` (220 bytes); `functions.tsv` counts four alignment bytes after it.
///
/// # Arguments
/// - `this`: first node of the chain; it is never probed itself.
///
/// # Returns
/// The node whose `+0x30` child reported non-zero. When five levels all
/// answer zero the original recurses on the next child, which this loop
/// performs by advancing `node`.
///
/// # Side effects
/// One word load and one virtual call per level; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word and that child must
/// hold a readable vtable with a valid `+0x0C` slot.
///
/// # Confidence
/// high - `lwz r3,0x30(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0xc(r12)` /
/// `bcctr` / `cmpi` / `beq` / `lwz r31,0x30(r31)` repeat five times and end in
/// `lwz r3,0x30(r31)` / `bl 0x800354d0` / `mr r31,r3`; byte-identical to
/// [`s_f_state_virtual_id_da_en_dpakkun_base_super_id`].
pub unsafe fn s_f_state_virtual_id_da_en_lkuribo_base_super_id(this: usize) -> usize {
    let mut node = this;
    loop {
        let child = GoombaLargeBaseNode::at(node as usize).unk_30() as usize;
        if platform::call1(vtable_method(child, 0, 0x0C), p32(child)) != 0 {
            return node;
        }
        // 0x80035500: `+0x30` is loaded again after the probe.
        node = GoombaLargeBaseNode::at(node as usize).unk_30() as usize;
    }
}

/// Compares the tail of `this`'s name after the first `:` with the tail of
/// `key` after its first `:`.
///
/// Sequence (observed): `0x802E1C40(key, ':')` locates the separator and the
/// comparison pointer becomes `hit + 1` only when a separator exists; virtual
/// slot `+0x20` of `this` then yields the object's name, `0x802E1C40(name,
/// ':')` locates its separator, and `0x802E1AB4(name_tail + 1, key_tail)`
/// decides the result.
///
/// # Original
/// - Ghidra: `FUN_800355b0` at `0x800355B0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800355b0_FUN_800355b0.c`
/// - observed: the only `blr` is at `0x80035634`, so the real extent is
///   `0x84` (132 bytes); `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key`
/// must be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `cmpi` map one-to-one; byte-identical to
/// [`s_f_state_id_da_en_dpakkun_base_is_same_name`], including the unguarded `name_tail + 1` when the name has
/// no separator.
pub unsafe fn s_f_state_id_da_en_lkuribo_base_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(STRRCHR, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, name, 0x3A);

    platform::call2(STRCMP, tail.wrapping_add(1), key_tail) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_80035670` at `0x80035670` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035670_FUN_80035670.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
///   `bl 0x802dcbfc` / `ori r0,r0,0` (no-op) / epilogue; the only `blr` is at
///   `0x8003569C`, so the real extent is `0x2C` (44 bytes) and `functions.tsv`
///   counts four alignment bytes.
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface; used as the
///   `+0x18` interface selector.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - twelve literal instructions, and the `r12` selector matches the
/// trampoline body at `0x802DCBFC`. `platform::call3` cannot express the
/// `r12` selector, so it is recorded here instead of in the call.
pub unsafe fn s_f_state_id_da_en_lkuribo_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Second `+0x18` interface forward, byte-identical to [`s_f_state_id_da_en_lkuribo_base_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_800356a0` at `0x800356A0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800356a0_FUN_800356a0.c`
/// - observed: the only `blr` is at `0x800356CC`, so the real extent is
///   `0x2C` (44 bytes); `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `a`: source object; `a + 0x18` is the interface selector.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a + 0x18` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_lkuribo_base_execute_state`] (same `addi r12,r5,0x18`).
pub unsafe fn s_f_state_id_da_en_lkuribo_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
