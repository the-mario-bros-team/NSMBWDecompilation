//! `dEnJrClownBase_c`: 25 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{RecDEnJrClownBaseInitializeStateFireOwner, RecSFStateVirtualIdDEnJrClownBaseSuperIdParent};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DBaseActor, DEnJrClownBase};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800A3100
// ---------------------------------------------------------------------------

/// Builds the clown-Jr stage model: archive handle, five named entries, three
/// bound nodes and the animation tie-ins.
///
/// The sequence is:
/// 1. `STAGE_BLOCK_INIT(this + 0x524, -1, <tile heap word>, 0, 0x20)`;
/// 2. [`ARC_LOAD_SUB`] loads `"g3d/koopaJr_clown.brres"` from `"koopaJr_clown"`
///    off the archive manager and the result is stored at `+0x540`;
/// 3. [`J3D_LOAD_ANM`] resolves `"koopaJr_clown"` on that handle and the model
///    is registered with [`FN_80169D90_A223`] under `+0x544`;
/// 4. the holder at `+0x548` is type-tested against [`W62_EFFECT_TYPE`] on its
///    `+0x08` slot and then driven with `(0x30001, 0)` on `+0x20`;
/// 5. `"getin"`, `"face"` and `"damage"` are looked up with
///    [`FN_8023A0B0_A223`]/[`FN_8023A120_A223`]/[`FN_8023A190_A223`] and bound
///    into the `+0x584`, `+0x5EC`, `+0x61C` and `+0x5BC` nodes, each followed
///    by the virtual `+0x18` attach and the two scale calls;
/// 6. [`FN_800690E0_A223`] tears the block down.
///
/// This is the clown-Jr twin of the `Wm_clown` constructor `d_en_boss_koopa_jr_base_initialize_state_fumi_hit_rot_damp`,
/// which uses the same callees with the `+0x600` node family.
///
/// # Original
/// - Ghidra: `FUN_800a3100` at `0x800A3100` (812 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a3100_FUN_800a3100.c`
/// - observed: `FUN_800690c0(param_1 + 0x524,0xffffffff,DAT_80377c48,0,0x20);`
///   then `FUN_800df180(*(int *)(unaff_r13 + -0x5648) + 4,
///   s_koopaJr_clown_80313718, s_g3d_koopaJr_clown_brres_80313700);`
/// - observed: `lwz r5,0x7c48(r4)` proves the fifth argument is the *word* at
///   `0x80377C48`, hence `read_u32(TILE_HEAP)`.
/// - observed: `local_38 = &DAT_802f8ff0;` is written to `r1+0x18` and its
///   address passed to the `+0x08` type test.
/// - observed: every float argument is `lfs f1,0xffff92bc(r2)` = `0.0f`.
///
/// # Arguments
/// - `this`: the clown-Jr actor; the block starts at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One archive load, five entry lookups, four node binds, three virtual
/// attaches and the block teardown.
///
/// # Safety
/// `this + 0x524 .. this + 0xD40` must be writable, the archive manager at
/// `G_ARC_MANAGER` must be mounted, and the vtables at `+0x544`/`+0x548` must
/// have live `+0x18`/`+0x08`/`+0x20` slots.
///
/// # Confidence
/// high - all 203 instructions were re-read: every call, argument register,
/// string and offset is literal. The only inference is the semantic naming of
/// the five animation/metadata calls.
pub unsafe fn d_en_jr_clown_base_create_model(this: usize) {
    platform::call5(
        STAGE_BLOCK_INIT,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0xFFFF_FFFF,
        read_u32(TILE_HEAP),
        0,
        0x20,
    );
    let archive = read_u32(G_ARC_MANAGER) as usize;
    let model = platform::call3(
        ARC_LOAD_SUB,
        (archive + 4) as u32,
        S_KOOPAJR_CLOWN_A223 as u32,
        S_KOOPAJR_BRRES_A223 as u32,
    );
    DEnJrClownBase::at(this as usize).set_res_file(model);
    let handle = platform::call2(
        J3D_LOAD_ANM,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_KOOPAJR_CLOWN_A223 as u32,
    );
    let mut entry = crate::platform::GuestLocal::new( [handle]);
    platform::call6(
        FN_80169D90_A223,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        entry.as_mut_ptr() as u32,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0x16b,
        1,
        0,
    );
    let mut holder = DEnJrClownBase::at(this as usize).unk_548() as usize;
    let mut matched = false;
    if holder != 0 {
        let mut type_word = crate::platform::GuestLocal::<u32>::new( W62_EFFECT_TYPE as u32);
        let ok = platform::call2(
            object_method(holder, 0x08),
            holder as u32,
            (type_word.as_mut_ptr() as *mut u32) as u32,
        );
        if ok != 0 {
            matched = true;
        }
    }
    if !matched {
        holder = 0;
    }
    platform::call3(
        object_method(holder, 0x20),
        holder as u32,
        0x30001,
        0,
    );
    platform::call1(J3D_FINISH, (this + DEnJrClownBase::OFFSET_MODEL) as u32);
    platform::call2(
        FN_8016A000_A223,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_UNK_D40) as u32,
    );
    // "getin"
    let getin = platform::call2(
        FN_8023A0B0_A223,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_GETIN_A223 as u32,
    );
    // `local_3c` (handle) precedes `local_40` (`"getin"`) in the original
    // stack frame, so the handle slot is the first argument.
    let mut pair = crate::platform::GuestLocal::new( [handle, getin]);
    let pair_ptr = pair.as_mut_ptr() as u32;
    platform::call5(
        FN_801650D0_A223,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
        pair_ptr,
        pair_ptr + 4,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0,
    );
    let mut single = crate::platform::GuestLocal::new( [getin]);
    platform::call4(
        FN_801651F0_A223,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        single.as_mut_ptr() as u32,
        1,
    );    let zero = read_f32(F_ZERO_A223);
    call1_f64_ptr2(
        FN_80169F80_A223,
        zero as f64,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );
    let _ = call1_f64_ptr(FN_801680E0_A223, zero as f64, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
    // "face"; observed: this first lookup is `bl 0x8023A200` (the `+0x618` one
    // below is 0x8023A120).
    let face = platform::call2(
        0x8023_A200,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_FACE_A223 as u32,
    );
    DEnJrClownBase::at(this as usize).set_unk_5e8(face);
    let mut face_pair = crate::platform::GuestLocal::new( [handle, face]);
    let face_pair_ptr = face_pair.as_mut_ptr() as u32;
    platform::call6(
        W104_ANM_BIND,
        (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
        face_pair_ptr,
        face_pair_ptr + 4,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0,
        1,
    );
    let mut face_single = crate::platform::GuestLocal::new( [DEnJrClownBase::at(this as usize).unk_5e8()]);
    platform::call5(
        W104_ANM_ATTACH,
        (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        face_single.as_mut_ptr() as u32,
        0,
        1,
    );
    let vtable = DEnJrClownBase::at(this as usize).model() as usize;
    platform::call2(
        read_u32(vtable + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call1_f64_ptr2(FN_80166F10_A223, zero as f64, (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32, 0);
    call1_f64_ptr2(FN_80166EF0_A223, zero as f64, (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32, 0);
    // second "face" lookup feeding the +0x61C node
    let face2 = platform::call2(
        FN_8023A120_A223,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_FACE_A223 as u32,
    );
    DEnJrClownBase::at(this as usize).set_unk_618(face2);
    let mut face2_pair = crate::platform::GuestLocal::new( [handle, face2]);
    let face2_pair_ptr = face2_pair.as_mut_ptr() as u32;
    platform::call5(
        FN_80167C40_A223,
        (this + DEnJrClownBase::OFFSET_ANIM) as u32,
        face2_pair_ptr,
        face2_pair_ptr + 4,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0,
    );
    let mut face2_single = crate::platform::GuestLocal::new( [DEnJrClownBase::at(this as usize).unk_618()]);
    platform::call4(
        FN_80167D60_A223,
        (this + DEnJrClownBase::OFFSET_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        face2_single.as_mut_ptr() as u32,
        1,
    );
    let vtable2 = DEnJrClownBase::at(this as usize).model() as usize;
    platform::call2(
        read_u32(vtable2 + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_ANIM) as u32,
    );
    let _ = call1_f64_ptr(FN_801680E0_A223, zero as f64, (this + DEnJrClownBase::OFFSET_ANIM) as u32);
    let _ = call1_f64_ptr(FN_80168FE0_A223, zero as f64, (this + DEnJrClownBase::OFFSET_ANIM) as u32);
    // "damage"
    let damage = platform::call2(
        FN_8023A190_A223,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_DAMAGE_A223 as u32,
    );
    let mut damage_pair = crate::platform::GuestLocal::new( [handle, damage]);
    let damage_pair_ptr = damage_pair.as_mut_ptr() as u32;
    platform::call6(
        FN_80165C30_A223,
        (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32,
        damage_pair_ptr,
        damage_pair_ptr + 4,
        (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32,
        0,
        1,
    );
    let vtable3 = DEnJrClownBase::at(this as usize).model() as usize;
    platform::call2(
        read_u32(vtable3 + vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE) as usize,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32,
    );
    let mut damage_single = crate::platform::GuestLocal::new( [damage]);
    platform::call5(
        FN_80165FD0_A223,
        (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        damage_single.as_mut_ptr() as u32,
        0,
        1,
    );
    call1_f64_ptr2(FN_80166310_A223, zero as f64, (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32, 0);
    call1_f64_ptr2(FN_801662F0_A223, zero as f64, (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32, 0);
    platform::call1(FN_800690E0_A223, (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32);
}

// ---------------------------------------------------------------------------
// 0x800A42B0
// ---------------------------------------------------------------------------

/// Builds the sprite/quad matrix of one actor's shadow quad.
///
/// The matrix is first translated to the actor position `+0xAC..+0xB4`, then
/// [`FN_8016ECB0_A223`]/[`FN_8016EEF0_A223`]/[`FN_8016EDD0_A223`] concatenate
/// the three `s16` descriptors at `+0x100`/`+0x104`/`+0x102`, and two explicit
/// translations of `+`/`-`[`0x774`] plus a `height` translation from the
/// virtual `+0x2F8` result are concatenated in between.
///
/// # Original
/// - Ghidra: `FUN_800a42b0` at `0x800A42B0` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a42b0_FUN_800a42b0.c`
/// - observed: `dVar1 = (double)(**(code **)(*(int *)(param_2 + 0x60) +
///   0x2f8))(param_2);` stored as a *single* with `stfs` (`0x800A42E8`), so
///   the virtual returns `f32`.
/// - observed: the four `FUN_801c0bd0` calls, each followed by
///   `FUN_801c0540(param_1,auStack_XX,param_1)`, and the three `sth` copies of
///   the halfwords at `+0x100`/`+0x102`/`+0x104`.
///
/// # Arguments
/// - `matrix`: destination 3x4 `f32` matrix (`0x30` bytes), `r3` in the
///   original.
/// - `actor`: the `Wm` actor; `+0x60` its vtable, `+0x774` its vertical span.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four matrices are built and concatenated into `matrix`.
///
/// # Safety
/// `matrix` must have room for twelve floats, `actor + 0x100..+0x104` and
/// `+0xAC..+0xB4`/`+0x774` must be readable, and the `+0x2F8` virtual slot must
/// return a float.
///
/// # Confidence
/// high - every call, offset and constant is literal; the only inference is
/// that the three halfwords are rotation descriptors, a role the callee
/// `0x8016EDD0` and its twins make explicit.
pub unsafe fn d_en_jr_clown_base_get_cockpit_mtx(matrix: usize, actor: usize) {
    let height = call1_f32(actor_method(actor, 0x2F8), actor as u32);
    let zero = read_f32(F_ZERO_A223);
    let mut centre = [zero.to_bits(), height.to_bits(), zero.to_bits()];
    call3_f32_ptr(
        FN_801C0BD0_A223,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        matrix as u32,
    );
    let mut rot_a = crate::platform::GuestLocal::<u16>::new( DBaseActor::at(actor).angle().x() as u16);
    platform::call2(
        W29_MTX_ROTATE_B,
        matrix as u32,
        (rot_a.as_mut_ptr() as *mut u16) as u32,
    );
    let mut push_up = crate::platform::GuestLocal::new( [0u32; 12]);
    call3_f32_ptr(
        FN_801C0BD0_A223,
        zero,
        DEnJrClownBase::at(actor).cockpit_offset(),
        zero,
        push_up.as_mut_ptr() as u32,
    );
    platform::call3(
        FN_801C0540_A223,
        matrix as u32,
        push_up.as_mut_ptr() as u32,
        matrix as u32,
    );
    let mut rot_b = crate::platform::GuestLocal::<u16>::new( DBaseActor::at(actor).angle().z() as u16);
    platform::call2(
        W29_MTX_ROTATE_C,
        matrix as u32,
        (rot_b.as_mut_ptr() as *mut u16) as u32,
    );
    let mut push_down = crate::platform::GuestLocal::new( [0u32; 12]);
    call3_f32_ptr(
        FN_801C0BD0_A223,
        zero,
        -DEnJrClownBase::at(actor).cockpit_offset(),
        zero,
        push_down.as_mut_ptr() as u32,
    );
    platform::call3(
        FN_801C0540_A223,
        matrix as u32,
        push_down.as_mut_ptr() as u32,
        matrix as u32,
    );
    let mut rot_c = crate::platform::GuestLocal::<u16>::new( DBaseActor::at(actor).angle().y() as u16);
    platform::call2(
        FN_8016EDD0_A223,
        matrix as u32,
        (rot_c.as_mut_ptr() as *mut u16) as u32,
    );
    let mut lift = crate::platform::GuestLocal::new( [0u32; 12]);
    call3_f32_ptr(
        FN_801C0BD0_A223,
        f32::from_bits(centre[0]),
        f32::from_bits(centre[1]),
        f32::from_bits(centre[2]),
        lift.as_mut_ptr() as u32,
    );
    platform::call3(
        FN_801C0540_A223,
        matrix as u32,
        lift.as_mut_ptr() as u32,
        matrix as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800A47B0
// ---------------------------------------------------------------------------

/// Re-binds the `"getin"` entry into the actor's `+0x584` node.
///
/// The body is the `"getin"` slice of [`d_en_jr_clown_base_create_model`] on its own: lookup with
/// [`FN_8023A0B0_A223`], four-argument bind into `+0x584`, then
/// [`FN_80169F80_A223`] with `0.0f` and [`FN_801680E0_A223`] with `1.0f`.
///
/// # Original
/// - Ghidra: `FUN_800a47b0` at `0x800A47B0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a47b0_FUN_800a47b0.c`
/// - observed: `local_18[0] = FUN_8023a0b0(param_1 + 0x540,unaff_r13 + -0x7c08);
///   FUN_801651f0(param_1 + 0x584,param_1 + 0x544,local_18,1);
///   FUN_80169f80((double)0.0f,param_1 + 0x544,param_1 + 0x584);
///   FUN_801680e0((double)1.0f,param_1 + 0x584);`
/// - observed: the second scale slot is `lfs f1,0xffff92b4(r2)` = `1.0f`, not
///   the `0.0f` used by `0x800A3100`.
///
/// # Arguments
/// - `this`: the clown actor; the model holder is `+0x540`, the node `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One lookup and one re-bind of the `"getin"` entry.
///
/// # Safety
/// `this + 0x540`, `+0x544` and `+0x584` must be live node/holder objects.
///
/// # Confidence
/// high - the four calls, both float constants and the `"getin"` string
/// (`0x80427A78`) are literal.
pub unsafe fn d_en_jr_clown_base_start_poyon_anim(this: usize) {
    let mut entry = crate::platform::GuestLocal::new( [0u32; 1]);
    entry[0] = platform::call2(
        FN_8023A0B0_A223,
        (this + DEnJrClownBase::OFFSET_RES_FILE) as u32,
        S_GETIN_A223 as u32,
    );
    platform::call4(
        FN_801651F0_A223,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        entry.as_ptr() as u32,
        1,
    );
    call1_f64_ptr2(
        FN_80169F80_A223,
        read_f32(F_ZERO_A223) as f64,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );
    let _ = call1_f64_ptr(
        FN_801680E0_A223,
        read_f32(F_ONE_B_A223) as f64,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800A7250
// ---------------------------------------------------------------------------

/// Walks a `+0x30` linked list and returns the node whose child passes the
/// virtual `+0x0C` test.
///
/// The original inlines five tests: for each node it asks the child at
/// `node + 0x30` whether it qualifies (virtual `+0x0C`, no arguments) and
/// returns the *parent* on the first non-zero answer. If the fifth test also
/// fails the function recurses on that same child
/// (`FUN_800a7250(*(param_1 + 0x30))`), so the walk continues down the list.
///
/// # Original
/// - Ghidra: `FUN_800a7250` at `0x800A7250` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7250_FUN_800a7250.c`
/// - observed: five copies of `iVar1 = (**(code **)(**(int **)(p + 0x30) +
///   0xc))(); if (iVar1 == 0) { p = *(int *)(p + 0x30); ... }`, with the four
///   `lwz r31,0x30(r31)` pops at `0x800A7280`/`72A0`/`72C0`/`72E0` and the
///   fifth test at `0x800A72E4` before the recursive call at `0x800A7308`.
/// - observed: on every non-zero test the body returns `r31`, i.e. the parent
///   node, not the child it tested.
///
/// # Arguments
/// - `node`: head of the link chain.
///
/// # Returns
/// The node whose `+0x30` child satisfies the `+0x0C` virtual test.
///
/// # Safety
/// Every `+0x30` link must be readable and each child's vtable `+0x0C` slot
/// must be callable; a null child is dereferenced by the original.
///
/// # Confidence
/// high - the five tests, the four pops and the recursive tail were counted in
/// the disassembly; the predicate's meaning is unknown but its shape is exact.
pub unsafe fn s_f_state_virtual_id_d_en_jr_clown_base_super_id(node: usize) -> usize {
    let mut parent = node;
    for _ in 0..4 {
        let child = RecSFStateVirtualIdDEnJrClownBaseSuperIdParent::at(parent).unk_30() as usize;
        if platform::call1(object_method(child, 0x0C), child as u32) != 0 {
            return parent;
        }
        parent = RecSFStateVirtualIdDEnJrClownBaseSuperIdParent::at(parent).unk_30() as usize;
    }
    let child = RecSFStateVirtualIdDEnJrClownBaseSuperIdParent::at(parent).unk_30() as usize;
    if platform::call1(object_method(child, 0x0C), child as u32) == 0 {
        return platform::in_frame(0x800A_7250u32, || s_f_state_virtual_id_d_en_jr_clown_base_super_id(RecSFStateVirtualIdDEnJrClownBaseSuperIdParent::at(parent).unk_30() as usize));
    }
    parent
}

// ---------------------------------------------------------------------------
// 0x800A73F0 / 0x800A7420
// ---------------------------------------------------------------------------

/// Forwards two operands to `0x802DCBFC` with the second one duplicated.
///
/// In plain English: `0x802DCBFC(second, second, first)`, with the `r12`
/// dispatch descriptor set to `first + 0x18`. The code is byte-identical to
/// `s_f_state_id_execute_state_800d7c20` in `src/engine/display.rs` apart from that descriptor offset.
///
/// # Original
/// - Ghidra: `FUN_800a73f0` at `0x800A73F0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a73f0_FUN_800a73f0.c`
/// - observed: `mr r5,r3; mr r3,r4; addi r12,r5,24; bl 0x802dcbfc`
/// - observed: the export prints `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: `r3`, the object whose `+0x18` descriptor drives the dispatch.
/// - `second`: `r4`, passed twice as the first two operands.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches.
///
/// # Safety
/// `first + 0x18` must hold the three-word dispatch descriptor and the
/// dispatched slot must be callable with `(second, second, first)`.
///
/// # Confidence
/// high - the three register operands are literal, and [`interface_call3`]
/// resolves the `first + 0x18` descriptor and forwards the same
/// `(second, second, first)` register window to the dispatched slot.
pub unsafe fn s_f_state_id_d_en_jr_clown_base_execute_state(first: u32, second: u32) {
    let _ = interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` forward, identical to [`s_f_state_id_d_en_jr_clown_base_execute_state`] except that the
/// `r12` descriptor is `first + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_800a7420` at `0x800A7420` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7420_FUN_800a7420.c`
/// - observed: `mr r5,r3; mr r3,r4; addi r12,r5,36; bl 0x802dcbfc`
/// - observed: the export again prints `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: `r3`, the object whose `+0x24` descriptor drives the dispatch.
/// - `second`: `r4`, passed twice as the first two operands.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches.
///
/// # Safety
/// `first + 0x24` must hold the three-word dispatch descriptor and the
/// dispatched slot must be callable with `(second, second, first)`.
///
/// # Confidence
/// high - same shape as [`s_f_state_id_d_en_jr_clown_base_execute_state`]; only the `+0x18` vs `+0x24`
/// descriptor offset distinguishes the two thunks.
pub unsafe fn s_f_state_id_d_en_jr_clown_base_finalize_state(first: u32, second: u32) {
    let _ = interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x800A2F40
// ---------------------------------------------------------------------------

/// Tears one actor instance down: reinstalls the embedded destructor's vtable,
/// destroys the two `0x114`-byte sub-object arrays, releases the six channel
/// objects and finally calls the base-class destructor.
///
/// `+0xBE8` holds the vtable pointer of an embedded object whose own destructor
/// is `0x8016D4B0`; `+0x798` and `+0x9C0` are each a two-element array of
/// `0x114`-byte records with the element destructor `0x80046410`; `+0x524`,
/// `+0x544`, `+0x5BC`, `+0x5EC`, `+0x654` and the two `0x80168D80` slots at
/// `+0x584`/`+0x61C` are the same channel objects [`d_en_jr_clown_base_start_hit_shake`] binds.
///
/// # Original
/// - Ghidra: `FUN_800a2f40` at `0x800A2F40` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a2f40_FUN_800a2f40.c`
/// - observed: `if (param_1 != 0)` guards the whole body and the function
///   returns `param_1` at `0x800A3040`.
/// - observed: `*puVar1 = &DAT_80329958` writes the vtable into `+0xBE8`
///   (`lis r4,0x8033 / addi r4,r4,-0x26A8` at `0x800A2F74`/`0x800A2F7C`),
///   then `bl 0x8016d4b0` and `bl 0x802d7b20(sub,0)`.
/// - observed: the two `0x802DCA98` calls carry the element destructor
///   `0x80046410`, the `0x114` stride and the count `2`, for the arrays at
///   `+0x9C0` and `+0x798` (`0x800A2F9C..0x800A2FC4`).
/// - observed: the null tests the export prints as `param_1 + 0x61C != 0` and
///   `param_1 + 0x584 != 0` are emitted twice in the code (`0x800A2F6C` and
///   `0x800A2F70` are the same `bc`), so they are always taken once `this` is
///   non-null; the bodies keep them as the original emits them.
///
/// # Arguments
/// - `this`: actor to tear down.
/// - `free_self`: the base destructor `0x80095130` is followed by
///   `0x80162920(this)` only when this is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the embedded sub-object, twelve array elements and six channels,
/// then runs the base destructor and possibly frees the actor.
///
/// # Safety
/// A non-null `this` must be a live instance whose `+0x798`/`+0x9C0` arrays and
/// channel objects are the ones this destructor expects; it is not callable
/// twice.
///
/// # Confidence
/// high - every guard, call and constant is literal; the callee roles are read
/// from their argument shapes.
pub unsafe fn d_en_jr_clown_base_destruct(this: usize, free_self: i32) -> usize {
    if this != 0 {
        let embedded = this + DEnJrClownBase::OFFSET_UNK_BE8;
        // observed: the export prints this null test twice.
        if embedded != 0 {
            write_u32(embedded, 0x8032_9958);
            platform::call1(0x8016_D4B0, embedded as u32);
            if embedded != 0 {
                platform::call2(0x802D_7B20, embedded as u32, 0);
            }
        }
        platform::call4(0x802D_CA98, (this + DEnJrClownBase::OFFSET_UNK_9C0) as u32, 0x8004_6410, 0x114, 2);
        platform::call4(0x802D_CA98, (this + DEnJrClownBase::OFFSET_UNK_798) as u32, 0x8004_6410, 0x114, 2);
        platform::in_frame(0x8007_F810u32, || d_bg_ctr_destruct(this + DEnJrClownBase::OFFSET_BG_COLLISION, -1));
        if this + DEnJrClownBase::OFFSET_ANIM != 0 {
            platform::call2(0x8016_8D80, (this + DEnJrClownBase::OFFSET_ANIM) as u32, 0);
        }
        platform::call2(0x8016_6A70, (this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32, 0xFFFF_FFFF);
        platform::call2(0x8016_5E70, (this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32, 0xFFFF_FFFF);
        if this + DEnJrClownBase::OFFSET_CHR_ANIM != 0 {
            platform::call2(0x8016_8D80, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32, 0);
        }
        platform::call2(0x8016_9D20, (this + DEnJrClownBase::OFFSET_MODEL) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_9060, (this + DEnJrClownBase::OFFSET_ALLOCATOR) as u32, 0xFFFF_FFFF);
        platform::in_frame(0x8009_5130u32, || d_en_dtor(this, 0));
        if free_self > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A4740
// ---------------------------------------------------------------------------

/// Binds the `"hit"` animation to one actor's `+0x540` channel.
///
/// The five-word stack entry is the `(id, ...)` record `0x801651F0` expects:
/// `entry[0]` is the id `0x8023A0B0` resolves for the name `"hit"`, and the
/// binding is then played with the two scales `0.0f` and `1.0f`.
///
/// # Original
/// - Ghidra: `FUN_800a4740` at `0x800A4740` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4740_FUN_800a4740.c`
/// - observed: the prologue has no register-saving helper, so the export's
///   `unaff_r13`/`unaff_r2` are the small-data bases: `addi r4,r13,-31720`
///   (`r13-0x7BE8`) at `0x800A4748` and `lfs f1,0xffff92bc(r2)`
///   (`0.0f`)/`lfs f1,0xffff92b4(r2)` (`1.0f`) at `0x800A4778`/`0x800A4788`.
/// - observed: `local_18[0] = FUN_8023a0b0(param_1 + 0x540,
///   r13-0x7BE8)` and `FUN_801651f0(param_1 + 0x584, param_1 + 0x544,
///   local_18, 1)` at `0x800A475C..0x800A4774`.
/// - observed: the two scale calls are `FUN_80169f80(0.0f, +0x544, +0x584)`
///   and `FUN_801680e0(1.0f, +0x584)` at `0x800A4784`/`0x800A4790`.
///
/// # Arguments
/// - `this`: actor whose `+0x540` channel is bound.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the name, binds and configures the two animation channels.
///
/// # Safety
/// `this + 0x540 .. this + 0x5A0` must be the channel objects the three
/// `0x8016_*` helpers expect and the string at `0x80427A98` must stay
/// NUL-terminated.
///
/// # Confidence
/// high - every call site and constant is literal; only the role of the
/// `0x801651F0` entry record is inferred from the wave-92 helpers.
pub unsafe fn d_en_jr_clown_base_start_hit_shake(this: usize) {
    // observed: the original's `local_18` is five words; only word 0 is written.
    let mut entry = crate::platform::GuestLocal::new( [0u32; 5]);
    entry[0] = platform::call2(0x8023_A0B0, (this + DEnJrClownBase::OFFSET_RES_FILE) as u32, W223B_S_HIT as u32);
    platform::call4(
        0x8016_51F0,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        entry.as_mut_ptr() as u32,
        1,
    );
    w223b_call_f32_ptr2(
        0x8016_9F80,
        read_f32(W223B_F_ZERO),
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );
    w223b_call_f32_ptr(0x8016_80E0, read_f32(W223B_F_ONE), (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
}

// ---------------------------------------------------------------------------
// 0x800A4AC0
// ---------------------------------------------------------------------------

/// Advances the two-way animation toggle and runs the current slot's `+0x14`
/// method.
///
/// `+0x78C` indexes two `0x114`-byte records at `+0x798`; the variable form of
/// `lwzu` also hands the selected record itself to the virtual call, so the
/// callee receives the record address, not the actor.
///
/// # Original
/// - Ghidra: `FUN_800a4ac0` at `0x800A4AC0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4ac0_FUN_800a4ac0.c`
/// - observed: `lwz r0,0x78C(r3) / mulli r0,r0,0x114 / add r3,r3,r0 /
///   lwzu r12,0x798(r3) / lwz r12,0x14(r12) / bcctr` at
///   `0x800A4AD4..0x800A4AEC`.
/// - observed: the toggle at `0x800A4AF0..0x800A4B08` is
///   `next = index + 1`, `sign = next >> 31`, `(next & 1) ^ sign - sign`,
///   which is `next & 1` for every non-negative `next` and a signed modulo-2
///   wrap otherwise.
///
/// # Arguments
/// - `this`: actor owning the toggle and the two records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call with the selected record as `r3`, then the toggle update.
///
/// # Safety
/// `+0x78C` must be `0` or `1` and `this + 0x798 + index*0x114` must hold a
/// live vtable whose `+0x14` slot takes the record address.
///
/// # Confidence
/// high - the `lwzu` and the three-instruction toggle are literal.
pub unsafe fn d_en_jr_clown_base_fade_spin_effect(this: usize) {
    let index = DEnJrClownBase::at(this as usize).spin_effect_index() as usize;
    let record = this + index * 0x114 + 0x798;
    platform::call1(object_method(record, 0x14), record as u32);

    let next = DEnJrClownBase::at(this as usize).spin_effect_index().wrapping_add(1);
    let sign = next >> 31;
    DEnJrClownBase::at(this as usize).set_spin_effect_index(((next & 1) ^ sign).wrapping_sub(sign));
}

// ---------------------------------------------------------------------------
// 0x800A4C10
// ---------------------------------------------------------------------------

/// Reports whether the actor is idle: both `+0xD2C` and `+0x74C` are clear.
///
/// # Original
/// - Ghidra: `FUN_800a4c10` at `0x800A4C10` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4c10_FUN_800a4c10.c`
/// - observed: `lwz r0,0xD2C(r3)` / `cmpi` and `lwz r0,0x74C(r3)` / `cmpi`
///   with the result built as `li r4,1` only on the double-zero path
///   (`0x800A4C10..0x800A4C30`).
///
/// # Arguments
/// - `this`: actor to test.
///
/// # Returns
/// `1` when both slots are zero, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xD2C` and `this+0x74C` must be readable.
///
/// # Confidence
/// high - three statements, all observed.
pub unsafe fn d_en_jr_clown_base_can_spin(this: usize) -> u32 {
    let mut idle = 0;
    if DEnJrClownBase::at(this as usize).unk_d2c() == 0 && DEnJrClownBase::at(this as usize).unk_74c() == 0 {
        idle = 1;
    }
    idle
}

// ---------------------------------------------------------------------------
// 0x800A5210
// ---------------------------------------------------------------------------

/// Runs the three-state angle ramp of one actor.
///
/// State `0` is a timed wind-up: it steps the `+0x102` accumulator by the
/// `+0xD14` word, reloads `+0xD14` from the twelve-byte table at `0x8042C1A0`
/// (indexed by the `+0x348` variant byte) times `8192.0f`, and counts the
/// `+0xD3C` timer down from its seeded value of `30` before moving to state
/// `1`. State `1` decays `+0xD14` by `0.9f`, raises its magnitude to that of
/// the word the virtual `+0x374` reports, restores the original sign, applies
/// it through the virtual `+0x370` and advances once the value is below
/// `0xB01`. State `2` clears `+0x788` and sets the `+0x794` "finished" byte.
/// The shared `0x800A4B20` pass then runs in every state.
///
/// # Original
/// - Ghidra: `FUN_800a5210` at `0x800A5210` (532 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a5210_FUN_800a5210.c`
/// - observed: `lbz r0,0xD29(r3)` gates the seed block
///   (`+0xD38 = 0`, `+0xD3C = 30`, `+0x788 = 1`, `bl 0x800A4990`) at
///   `0x800A5234..0x800A5260`; `+0x794` is cleared unconditionally first.
/// - observed: the state word `+0xD38` is dispatched with `cmpi` `0`/`1` at
///   `0x800A5264..0x800A5278`.
/// - observed: the state-0 table byte is sign-extended (`extsb`) and converted
///   with `xoris r0,r0,0x8000` over the `0x4330_0000` stack word, minus
///   [`W223B_D_SIGNED_BIAS`], then multiplied by `8192.0f` and truncated with
///   `fctiwz` (`0x800A527C..0x800A52D8`).
/// - observed: state 0 advances at `0x800A52DC` with
///   `bc 12,1` - branch when `CR0[GT]`, i.e. the advance runs for
///   `timer - 1 <= 0`, matching the export's `if (iVar4 < 1)`.
/// - observed: state 1 re-signs with the `0.0f` compare (`0x800A5398`) and
///   stores `sign * max(|value|, |+0x374 result|)` (`0x800A53AC..0x800A53C0`),
///   then calls the `+0x370` slot and tests `value < 0xB01`
///   (`0x800A53D4..0x800A53E8`).
/// - observed: the `0x4330_0000` words at `r1+0x8`/`r1+0x10` are only the two
///   conversion templates; no record word is written through them.
///
/// # Arguments
/// - `this`: actor with the `+0x348` variant byte, `+0x102`/`+0xD14` angles,
///   `+0xD38`/`+0xD3C` state and `+0x788`/`+0x794` flags.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates the two angles, the state word and the two flags, drives two
/// virtual methods in state `1` and calls `0x800A4990`/`0x800A4B20`.
///
/// # Safety
/// `this` must be a live actor of this class: `+0x60` must hold a vtable whose
/// `+0x374` and `+0x370` slots accept it, and `0x800A4990`/`0x800A4B20` must
/// be the same class's passes (both are outside this batch, so they are called
/// by absolute address).
///
/// # Confidence
/// high - the state dispatch, the two conversion chains, the sign handling and
/// every branch condition were read from the code bytes; the state names are
/// descriptive only.
pub unsafe fn d_en_jr_clown_base_calc_spin_rising(this: usize) {
    DEnJrClownBase::at(this as usize).set_unk_794(0);

    if DEnJrClownBase::at(this as usize).unk_d29() != 0 {
        DEnJrClownBase::at(this as usize).set_spin_step(0);
        DEnJrClownBase::at(this as usize).set_spin_timer(30);
        DEnJrClownBase::at(this as usize).set_unk_788(1);
        platform::call1(0x800A_4990, this as u32);
    }

    // observed: `xoris r0,r0,0x8000` on the word, `lfd` of the
    // `0x4330_0000` stack pair, then `fsubs` against [`W223B_D_SIGNED_BIAS`]
    // (`2^52 + 2^31`) is the signed word-to-float idiom.
    let signed_to_f32 = |word: i32| -> f32 {
        (f64::from_bits(0x4330_0000_0000_0000 | u64::from((word as u32) ^ 0x8000_0000))
            - read_f64(W223B_D_SIGNED_BIAS)) as f32
    };

    let state = (DEnJrClownBase::at(this as usize).spin_step() as u32);
    if state == 0 {
        let variant = DActor::at(this as usize).facing() as usize;
        let step = read_u8(W223B_STEP_TABLE + variant) as i8 as i32;
        let next_timer = (DEnJrClownBase::at(this as usize).spin_timer() as i32).wrapping_sub(1);

        let delta = DEnJrClownBase::at(this as usize).spin_speed() as i32;
        let accumulator = ((DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32).wrapping_add(delta);
        DBaseActor::at(this as usize).angle().set_y((accumulator as u16) as i16);
        DEnJrClownBase::at(this as usize).set_spin_timer(next_timer as u32);

        // observed: the table byte is sign-extended, converted and multiplied
        // by 8192.0f, then truncated through `fctiwz`.
        let angle = signed_to_f32(step) * read_f32(W223B_F_ANGLE_STEP);
        DEnJrClownBase::at(this as usize).set_spin_speed((angle as i32) as i16);

        if next_timer < 1 {
            DEnJrClownBase::at(this as usize).set_spin_step(1);
        }
    } else if state == 1 {
        let decayed =
            signed_to_f32(DEnJrClownBase::at(this as usize).spin_speed() as i32) * read_f32(W223B_F_ANGLE_DECAY);
        DEnJrClownBase::at(this as usize).set_spin_speed((decayed as i32) as i16);

        let stored = DEnJrClownBase::at(this as usize).spin_speed();
        let mut reach = signed_to_f32(stored as i32);
        if reach <= read_f32(W223B_F_ZERO) {
            reach = -reach;
        }

        let reported = signed_to_f32(
            platform::call1(actor_method(this, 0x374), this as u32) as i16 as i32,
        );
        let mut magnitude = reported;
        if magnitude < reach {
            magnitude = reach;
        }

        let sign = if signed_to_f32(stored as i32) <= read_f32(W223B_F_ZERO) {
            read_f32(W223B_F_NEG_ONE)
        } else {
            read_f32(W223B_F_ONE)
        };
        DEnJrClownBase::at(this as usize).set_spin_speed((f64::from(sign) * f64::from(magnitude)) as i32 as i16);

        platform::call1(actor_method(this, 0x370), this as u32);

        if (DEnJrClownBase::at(this as usize).spin_speed()) < 0xB01 {
            DEnJrClownBase::at(this as usize).set_spin_step((state + 1) as i32);
        }
    } else {
        DEnJrClownBase::at(this as usize).set_unk_794(1);
        DEnJrClownBase::at(this as usize).set_unk_788(0);
    }

    platform::call1(0x800A_4B20, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800A62F0
// ---------------------------------------------------------------------------

/// Starts the actor's "riding" state: zeroes the speed word, mirrors the child
/// record's state through the `+0x378` slot, seeds the `+0x76C` timer and
/// re-binds the `0x80357A34` record.
///
/// The two `+0x2DC` calls return the actor's owner; its `+0x5F8` field is the
/// record whose vtable slot `+0x14` decides the `+0x378` flag, and the owner's
/// own `+0x60` vtable slot `+0xD4` takes the `0x80357A34` record. The variant
/// byte `+0x348` is then refreshed from `0x800A4DF0`.
///
/// # Original
/// - Ghidra: `FUN_800a62f0` at `0x800A62F0` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a62f0_FUN_800a62f0.c`
/// - observed: `lfs f0,0xffff92bc(r2)` (`0.0f`) is stored at `+0x11C` before
///   anything else (`0x800A62F8`/`0x800A6308`).
/// - observed: the first owner fetch is
///   `lwz r12,0x60(r3) / lwz r12,0x2DC(r12) / bcctr` with `r3 = this`
///   (`0x800A630C..0x800A6318`), then `lwz r3,0x5F8(r3)`, its vtable `+0x14`
///   call at `0x800A631C..0x800A632C`.
/// - observed: `cmpi cr0,3,r3,0` selects `r4 = 1` at `0x800A6340` and `r4 = 0`
///   at `0x800A635C` for the `+0x378` slot.
/// - observed: `+0x76C = 32.0f + +0x754` is the `fadds f0,f1,f0` over
///   `lfs f1,0xffff9324(r2)` and `lfs f0,0x754(r31)`
///   (`0x800A636C..0x800A637C`).
/// - observed: the second `+0x2DC` call feeds the owner's `+0x60` vtable
///   `+0xD4` with `&DAT_80357A34` (`0x800A6384..0x800A63A4`), and
///   `stb r3,0x348(r31)` takes the `0x800A4DF0` result.
///
/// # Arguments
/// - `this`: actor whose riding state is started.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`, `+0x76C` and `+0x348`, and makes four virtual calls.
///
/// # Safety
/// `this` must be a live actor: `+0x60` must carry a vtable with valid `+0x2DC`
/// and `+0x378` slots, the returned owner must have a readable `+0x5F8` record
/// and a `+0x60` vtable with a `+0xD4` slot, and `0x800A4DF0` must be that
/// class's variant query (outside this batch, so called by address).
///
/// # Confidence
/// high - every load, store, constant and branch is literal; the "riding"
/// reading comes from the `32.0f` timer seed and the child state mirror.
pub unsafe fn d_en_jr_clown_base_initialize_state_fire(this: usize) {
    DBaseActor::at(this as usize).set_accel(read_f32(W223B_F_ZERO));

    let owner = platform::call1(actor_method(this, 0x2DC), this as u32) as usize;
    let child = RecDEnJrClownBaseInitializeStateFireOwner::at(owner).unk_5f8() as usize;
    let child_state = platform::call1(object_method(child, 0x14), child as u32);

    let set_state = actor_method(this, 0x378);
    platform::call2(set_state, this as u32, u32::from(child_state != 0));

    DEnJrClownBase::at(this as usize).set_target_y(read_f32(W223B_F_32) + DEnJrClownBase::at(this as usize).init_y());

    let owner = platform::call1(actor_method(this, 0x2DC), this as u32) as usize;
    platform::call2(
        actor_method(owner, 0xD4),
        owner as u32,
        W223B_BIND_RECORD as u32,
    );

    DActor::at(this as usize).set_facing(platform::call1(0x800A_4DF0, this as u32) as u8);
}

// ---------------------------------------------------------------------------
// 0x800A4990
// ---------------------------------------------------------------------------

/// Restarts the player-spin effect on the actor's `+0x78C`-selected spin
/// object.
///
/// The position triple `(+0xAC, +0xB0, +0xB4)` and a uniform scale triple built
/// from the `+0x60` vtable `+0x3AC` slot (a double) are prepared first, the
/// refresh `0x800A4AC0` runs, and the spin object at
/// `this + *(this+0x78C)*0x114 + 0x798` receives
/// `+0xA0("Wm_jr_playerspin", 0, &position, &meta, &scale)` where `meta` is
/// `{0, 0, +0x104}`. The `+0x3A8` slot is queried again and its low halfword is
/// passed to the same object's `+0x30` slot with mode `3`.
///
/// # Original
/// - Ghidra: `FUN_800a4990` at `0x800A4990` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4990_FUN_800a4990.c`
/// - observed: the three `lfs`/`stfs` pairs from `+0xAC`/`+0xB0`/`+0xB4`, the
///   `+0x3AC` `bcctr` whose `f1` is stored three times, and the
///   `sth` zero pair plus `lha 0x104(r31)`.
/// - observed: `FUN_800a4ac0(param_1)`, then
///   `(**(code **)(*piVar1 + 0xa0))(piVar1,s_Wm_jr_playerspin_80313738,0,
///   &local_14,&local_28,&local_20)` with `piVar1 = param_1 +
///   *(param_1+0x78c)*0x114 + 0x798`.
/// - observed: `(**(code **)(*(int *)(param_1 + 0x60) + 0x3a8))(param_1)`
///   followed by `(**(code **)(*piVar1 + 0x30))(piVar1,uVar2,3)`, with the
///   `+0x78C` word re-read for the second object pointer.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable, `+0x78C` the spin slot and
///   `+0x798 + slot*0x114` the spin object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual queries on `this`, one virtual query on its vtable, two calls on
/// the spin object and one `0x800A4AC0` refresh.
///
/// # Safety
/// `this` must be live, `+0x78C` must select an initialised 0x114-byte spin
/// object and both vtables must be live.
///
/// # Confidence
/// high - the argument order, the `0x114` stride and the `& 0xFFFF` mask are
/// literal; the meta triple's meaning is `// unknown:`.
pub unsafe fn d_en_jr_clown_base_create_spin_effect(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(this as usize).pos().x().to_bits();
    position[1] = DBaseActor::at(this as usize).pos().y().to_bits();
    position[2] = DBaseActor::at(this as usize).pos().z().to_bits();

    let vtable = read_u32(this + DActor::OFFSET_VPTR) as usize;
    let scale_of = crate::platform::guest_fn!(read_u32(vtable + vslot::D_EN_JR_CLOWN_BASE_GET_W255B_F_1_0) as usize, fn(u32) -> f64);
    let scale = scale_of(this as u32) as f32;
    let mut scales = crate::platform::GuestLocal::new( [scale; 3]);

    // observed: an s16 triple at r1+8 (`sth 0,8`, `sth 0,0xA`, `lha 0x104` /
    // `sth 0xC`).
    let mut meta = crate::platform::GuestLocal::new( [0u16; 3]);
    meta[0] = 0;
    meta[1] = 0;
    meta[2] = DBaseActor::at(this as usize).angle().z() as u16;

    let refresh = crate::platform::guest_fn!(W223C_SPIN_REFRESH, fn(u32));
    refresh(this as u32);

    let mut object = (this + DEnJrClownBase::at(this as usize).spin_effect_index() as usize * 0x114 + 0x798) as u32;
    platform::call6(
        object_method(object as usize, 0xa0),
        object,
        W223C_PLAYERSPIN_NAME as u32,
        0,
        position.as_mut_ptr() as u32,
        meta.as_mut_ptr() as u32,
        scales.as_mut_ptr() as u32,
    );

    let kind = platform::call1(read_u32(vtable + 0x3a8) as usize, this as u32);
    object = (this + DEnJrClownBase::at(this as usize).spin_effect_index() as usize * 0x114 + 0x798) as u32;
    platform::call3(
        object_method(object as usize, 0x30),
        object,
        kind & 0xFFFF,
        3,
    );
}

// ---------------------------------------------------------------------------
// 0x800A4DF0
// ---------------------------------------------------------------------------

/// Tests whether the `+0xD10` player sits at or behind the actor on x.
///
/// # Original
/// - Ghidra: `FUN_800a4df0` at `0x800A4DF0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4df0_FUN_800a4df0.c`
/// - observed: `if (*(int *)(param_1 + 0xd10) < 0) uVar1 = 0;` then
///   `iVar2 = FUN_8005f900(*(int *)(param_1 + 0xd10));` with `== 0 -> 0`,
///   `*(float *)(iVar2 + 0xac) <= *(float *)(param_1 + 0xac) -> 1` and `0`
///   otherwise.
/// - observed: the compare is `fcmpo cr0,f1,f0` on `+0xac` of both objects with
///   `bf cr0.lt` taking the `1` path.
///
/// # Arguments
/// - `this`: actor with the player index at `+0xD10` and its own x at `+0xAC`.
///
/// # Returns
/// `1` when the player exists and its x is not greater than the actor's x,
/// otherwise `0`.
///
/// # Side effects
/// One `0x8005F900` player lookup.
///
/// # Safety
/// `this` must be readable at `+0xD10`; a non-negative index must resolve to a
/// live player record with a readable `+0xAC`.
///
/// # Confidence
/// high - the three arms and the float compare are literal.
pub unsafe fn d_en_jr_clown_base_get_dir_for_atk_target(this: usize) -> u32 {
    let index = DEnJrClownBase::at(this as usize).unk_d10();
    if index < 0 {
        return 0;
    }
    let player = platform::call1(0x8005_F900, index as u32) as usize;
    if player == 0 {
        return 0;
    }
    if DBaseActor::at(player).pos().x() <= DBaseActor::at(this as usize).pos().x() {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800A65E0
// ---------------------------------------------------------------------------

/// Resets the actor for a ground/air transition and clears both spin groups.
///
/// Three `sdata2` floats seed `+0x114`, `+0xEC` and `+0xF8`; the `+0x60` vtable
/// `+0x384` slot (a double) fills `+0x774`; the `+0x750` threshold compared with
/// the actor's x selects the `+0x348` byte and the `0x8042C1B0` float written to
/// `+0xE8`; `+0xB4` takes the fourth `sdata2` float. The `+0x148` collision area
/// and the `+0x654` block are released, both two-entry `0x114`-byte groups
/// (`+0x798` and `+0x9C0`) get their `+0x14` slot called, and the `+0x394` slot
/// runs before `+0x360` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_800a65e0` at `0x800A65E0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a65e0_FUN_800a65e0.c`
/// - observed: the `param_1 + 0x114/+0xec/+0xf8` stores from
///   `r2-0x6CD8/-0x6CD4/-0x6CD0`, the `+0x384` `bcctr` stored at `+0x774`, and
///   `bVar5 = *(float *)(param_1 + 0x750) <= *(float *)(param_1 + 0xac)`.
/// - observed: `*(bool *)(param_1 + 0x348) = bVar5`,
///   `*(param_1 + 0xe8) = (&DAT_8042c1b0)[bVar5]`,
///   `FUN_8008c380(param_1 + 0x148)`, `FUN_8007f950(param_1 + 0x654)` and the
///   `r2-0x6CCC` store at `+0xB4`.
/// - observed: two two-iteration loops (`addi r31,r31,276`) calling
///   `(**(code **)(*piVar4 + 0x14))(piVar4)` from `+0x798` and `+0x9C0`, then
///   `(**(code **)(param_1 + 0x60) + 0x394)(param_1)` and `+0x360 = 1`.
///
/// # Arguments
/// - `this`: actor; `+0x60` its vtable, `+0x148` its collision area,
///   `+0x654` its secondary block and `+0x798`/`+0x9C0` its spin groups.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `sdata2` float stores, one `0x8042C1B0` read, two virtual queries, two
/// release calls, two groups of two `+0x14` calls and the `+0x360` latch.
///
/// # Safety
/// `this` must be live with valid vtables at `+0x60` and in both spin groups,
/// and `+0x148`/`+0x654` must be the objects their release calls expect.
///
/// # Confidence
/// high - every offset, the four `sdata2` constants, both loops and the latch
/// are literal.
pub unsafe fn d_en_jr_clown_base_initialize_state_die_fall(this: usize) {
    DBaseActor::at(this as usize).set_gravity(read_f32(SDA2_BASE - 0x6CD8));
    DBaseActor::at(this as usize).speed().set_y(read_f32(SDA2_BASE - 0x6CD4));
    DBaseActor::at(this as usize).speed_target().set_y(read_f32(SDA2_BASE - 0x6CD0));

    let vtable = read_u32(this + DActor::OFFSET_VPTR) as usize;
    let value_of = crate::platform::guest_fn!(read_u32(vtable + vslot::D_EN_JR_CLOWN_BASE_GET_W259A_TBL_F_8) as usize, fn(u32) -> f64);
    DEnJrClownBase::at(this as usize).set_cockpit_offset(value_of(this as u32) as f32);

    let below = DEnJrClownBase::at(this as usize).init_x() <= DBaseActor::at(this as usize).pos().x();
    let flag = if below { 1u32 } else { 0u32 };
    DActor::at(this as usize).set_facing(flag as u8);
    DBaseActor::at(this as usize).speed().set_x(read_f32(W84_VARIANT_TABLE + flag as usize * 4));

    platform::call1(COLLISION_AREA_UNREGISTER, (this + DActor::OFFSET_CC) as u32);
    platform::call1(W223C_REBUILD_654, (this + DEnJrClownBase::OFFSET_BG_COLLISION) as u32);
    DBaseActor::at(this as usize).pos().set_z(read_f32(SDA2_BASE - 0x6CCC));

    for base in [this + DEnJrClownBase::OFFSET_UNK_798, this + DEnJrClownBase::OFFSET_UNK_9C0] {
        for index in 0..2usize {
            let object = base + index * 0x114;
            platform::call1(object_method(object, 0x14), object as u32);
        }
    }

    platform::call1(read_u32(vtable + 0x394) as usize, this as u32);
    DActor::at(this as usize).set_action_state(1);
}

// ---------------------------------------------------------------------------
// 0x800A4270
// ---------------------------------------------------------------------------

/// Builds a transform in a `0x34`-byte stack block and copies it out.
///
/// # Original
/// - Ghidra: `FUN_800a4270` at `0x800A4270` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4270_FUN_800a4270.c`
/// - observed: `FUN_800a42b0(auStack_38);` and `FUN_8016f130(auStack_38,param_1)`
///   with a `52`-byte block, matching [`d_en_boss_koopa_jr_base_calc_face_pos`]'s copy-out shape.
/// - observed: the raw words also set `r4 = param_1` for the first call
///   (`mr r31,r3` then `mr r4,r31` at `0x800A428C`), which the export drops;
///   `0x800A42B0` reads its own `+0x60` vtable slot `+0x2F8` from `r4`.
///
/// # Arguments
/// - `out`: destination pointer for the finished transform.
///
/// # Side effects
/// Fills the stack block from `out`'s current transform and copies it back.
///
/// # Safety
/// `out` must be a live object readable at `+0x60` and writable for the block
/// `0x8016F130` copies.
///
/// # Confidence
/// high - both calls, their arguments and the `52`-byte block are literal.
pub unsafe fn d_en_jr_clown_base_get_cockpit_pos(out: u32, this: u32) {
    let mut block = crate::platform::GuestLocal::new( [0u32; 13]);
    // observed: `addi r3,r1,8` with `r4` (this) passed straight through.
    platform::call2(0x800A_42B0, block.as_mut_ptr() as u32, this);
    platform::call2(0x8016_F130, block.as_mut_ptr() as u32, out);
}

// ---------------------------------------------------------------------------
// 0x800A43E0
// ---------------------------------------------------------------------------

/// Decays one velocity pair and advances the `+0x744` depth counter.
///
/// # Original
/// - Ghidra: `FUN_800a43e0` at `0x800A43E0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a43e0_FUN_800a43e0.c`
/// - observed: `*(float *)(param_1 + 0xe8) = *(float *)(param_1 + 0xe8) *
///   DAT_802f080c;`, the `fVar1 < *(float *)(param_1 + 0xec)` guard that
///   multiplies `+0xEC` by the same word, and the `fctiwz`-truncated
///   `(int)*(short *)(param_1 + 0x744) * s__fffCH_802f0810._0_4_` stored back
///   at `+0x744`.
/// - observed: the `lha`/`xoris 0x8000`/`lfd 0x43300000_xxxxxxxx`/`fsubs`
///   sequence is the compiler's signed-short-to-double idiom; the body reads
///   the halfword as `i16` and widens it, which is that same value.
///
/// # Arguments
/// - `this`: actor; `+0xE8`/`+0xEC` are two velocities, `+0x744` an `i16`
///   counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two or three float stores and one halfword store.
///
/// # Safety
/// `this` must be readable and writable at `+0xE8..+0xEF` and `+0x744`.
///
/// # Confidence
/// high - the multipliers, the guard and the truncation are literal; the field
/// meanings are inferred from the operations alone.
pub unsafe fn d_en_jr_clown_base_speed_reduction(this: usize) {
    let factor = read_f32(F_SCALE_802F080C_D);
    let threshold = read_f32(F_THRESH_6D44_D);
    DBaseActor::at(this as usize).speed().set_x(DBaseActor::at(this as usize).speed().x() * factor);
    let depth = DBaseActor::at(this as usize).speed().y();
    if depth > threshold {
        DBaseActor::at(this as usize).speed().set_y(depth * factor);
    }
    let counter = DEnJrClownBase::at(this as usize).unk_744() as i16 as f32;
    DEnJrClownBase::at(this as usize).set_unk_744((counter * read_f32(F_STEP_802F0810_D)) as i32 as u16);
}

// ---------------------------------------------------------------------------
// 0x800A5440
// ---------------------------------------------------------------------------

/// Sets the actor state to `2` and hands over to the `+0x798` slot dispatcher.
///
/// # Original
/// - Ghidra: `FUN_800a5440` at `0x800A5440` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a5440_FUN_800a5440.c`
/// - observed: `*(undefined4 *)(param_1 + 0xd38) = 2;`,
///   `*(undefined4 *)(param_1 + 0x788) = 0;` and the tail branch
///   `b 0x800a4ac0`.
/// - observed: `0x800A4AC0` is declared `void FUN_800a4ac0(int param_1)` (it
///   dispatches the `+0x798 + index*0x114` vtable slot `+0x14` and advances
///   `+0x78C`), and `r3` still holds `this` at the branch, so the tail call is
///   reproduced with `this` in `r3`.
///
/// # Arguments
/// - `this`: actor; `+0xD38` is the state word and `+0x788` a cleared flag.
///
/// # Returns
/// Nothing (the original tail-branches, so the callee's result would be the
/// function's result, but the callee returns `void`).
///
/// # Side effects
/// Two word stores and one `0x800A4AC0` dispatch.
///
/// # Safety
/// `this` must be writable at `+0xD38`/`+0x788` and a live actor for the
/// dispatcher.
///
/// # Confidence
/// high - both stores and the destination are literal.
pub unsafe fn d_en_jr_clown_base_stop_spin_forcely(this: usize) {
    DEnJrClownBase::at(this as usize).set_spin_step(2);
    DEnJrClownBase::at(this as usize).set_unk_788(0);
    platform::call1(0x800A_4AC0, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800A7110
// ---------------------------------------------------------------------------

/// Releases one object through `0x8015F800` and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_800a7110` at `0x800A7110` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7110_FUN_800a7110.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`
///   with `FUN_802b9280(param_1)` and `return param_1;`, i.e. the same teardown
///   as [`s_f_state_virtual_id_d_en_toride_kokoopa_destruct`].
/// - observed: the doubled `cmpi r3,0` / `beq` at `0x800A7130`/`0x800A7134` is
///   the compiler's redundant null test; both calls sit inside the non-null
///   path.
///
/// # Arguments
/// - `this`: object to release; return value.
/// - `release`: positive to also free the storage.
///
/// # Returns
/// `this`, unchanged, so callers can chain the teardown.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, when `release > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object accepted by both callees.
///
/// # Confidence
/// high - both calls, their guards and the returned register are literal.
pub unsafe fn s_f_state_virtual_id_d_en_jr_clown_base_destruct(this: usize, release: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if release > 0 {
            platform::call1(DELETE_ONE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800A3AE0
// ---------------------------------------------------------------------------

/// Submits one "behind the actor" quad pair and updates its scratch motion.
///
/// The object's `+0x544` motion block is zeroed (`0x8016A1A0`), the `0x30`-byte
/// matrix is refreshed (`0x80168180(block, 0, &matrix)`), and the three row
/// entries `matrix +0x04`/`+0x14`/`+0x24` are copied to a three-float vector
/// that `0x80170980` transforms in place. The vector is negated, scaled by the
/// `+0x2FC` slot's result and added to the actor position
/// `(+0xAC, +0xB0, +0xB4)`; the `+0x300` slot supplies one uniform scale for
/// both submissions.
///
/// Each of the two `0x114`-stride sub-objects at `+0x9C0` then receives
/// `vtable+0xB0(sub, &position, &descriptor, &scale)` where the descriptor is
/// the `u16` triple `{0x600, 0, *(u16 *)(this + 0x104)}`.
///
/// # Original
/// - Ghidra: `FUN_800a3ae0` at `0x800A3AE0` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a3ae0_FUN_800a3ae0.c`
/// - observed: `FUN_8016a1a0(param_1 + 0x544,0)`,
///   `FUN_80168180(param_1 + 0x544,0,auStack_38)`, the `local_34`/`local_24`/
///   `local_14` copies into `local_44..local_3c`, `FUN_80170980(&local_44)`,
///   the three `fneg`, the `+0x2fc` and `+0x300` vcalls, the `0x600` halfword
///   and the two-iteration `piVar2 = piVar2 + 0x45` loop.
/// - extent: the `blr` sits at `0x800A3C74` (404 bytes) with four bytes of
///   padding before `0x800A3C80`.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable, `+0x104` the descriptor halfword,
///   `+0x544` the motion block and `+0x9C0` the two draw sub-objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears and rebuilds the `+0x544` block, calls three model helpers and two
/// vtable slots per sub-object.
///
/// # Safety
/// `this` must be writable through `+0x9C0 + 0x114` and its vtable slots
/// `+0x2FC`, `+0x300` and each sub-object's `+0xB0` must be valid.
///
/// # Confidence
/// medium - the arithmetic, the negations and the two calls are literal; the
/// `0x600` descriptor and the two matrix row entries are only named from their
/// role in the submission, and the `frsp` rounding the original applies after
/// each `fneg` is implicit in the `f32` locals here.
pub unsafe fn d_en_jr_clown_base_calc_prop_effect_only_follow(this: usize) {
    platform::call2(W29_MODEL_SET_FLAG, (this + DEnJrClownBase::OFFSET_MODEL) as u32, 0);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    platform::call3(
        0x8016_8180,
        (this + DEnJrClownBase::OFFSET_MODEL) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    let base = matrix.as_ptr() as usize;
    let mut vector = crate::platform::GuestLocal::new( [
        read_f32(base + 4),
        read_f32(base + 0x14),
        read_f32(base + 0x24),
    ]);
    platform::call1(W85_MTX_SET, vector.as_mut_ptr() as u32);

    let mut descriptor = crate::platform::GuestLocal::new( [0u16; 3]);
    descriptor[0] = 0x600;
    descriptor[2] = DBaseActor::at(this as usize).angle().z() as u16;

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
    ]);
    let vtable = read_u32(this + DActor::OFFSET_VPTR) as usize;
    let first_scale = vtable_f32_e(read_u32(vtable + vslot::D_EN_JR_CLOWN_BASE_GET_W256B_TBL_RATE_20) as usize, this as u32);
    position[0] += -vector[0] * first_scale;
    position[1] += -vector[1] * first_scale;
    position[2] += -vector[2] * first_scale;

    let uniform = vtable_f32_e(read_u32(vtable + vslot::D_EN_JR_CLOWN_BASE_GET_W256B_TBL_FACTOR_0_6) as usize, this as u32);
    let mut scale = crate::platform::GuestLocal::new( [uniform; 3]);

    let mut sub = this + DEnJrClownBase::OFFSET_UNK_9C0;
    for _ in 0..2 {
        platform::call4(
            object_method(sub, 0xb0),
            sub as u32,
            position.as_mut_ptr() as u32,
            descriptor.as_mut_ptr() as u32,
            scale.as_mut_ptr() as u32,
        );
        sub += 0x114;
    }
}

// ---------------------------------------------------------------------------
// 0x800A4B20
// ---------------------------------------------------------------------------

/// Submits the actor's position to both draw sub-objects with a forced mode.
///
/// The position is the raw actor point `(+0xAC, +0xB0, +0xB4)` (no direction
/// offset), the descriptor is `{0, 0, *(u16 *)(this + 0x104)}` and the uniform
/// scale comes from the `+0x3AC` slot. After each `vtable+0xB0` submission the
/// `+0x3A8` slot is asked for a value whose low half is written back into the
/// sub-object through `vtable+0x30(sub, value, 3)`.
///
/// # Original
/// - Ghidra: `FUN_800a4b20` at `0x800A4B20` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4b20_FUN_800a4b20.c`
/// - observed: `local_24 = *(undefined4 *)(param_1 + 0xac)` (the three point
///   words), the `+0x3ac` vcall, the two zero halfwords plus
///   `*(undefined2 *)(param_1 + 0x104)`, the `+0xb0` submission and the
///   `+0x3a8`/`+0x30` pair inside the two-iteration `piVar3 + 0x45` loop.
/// - extent: the `blr` sits at `0x800A4C04` (228 bytes) with four bytes of
///   padding before `0x800A4C10`.
///
/// # Arguments
/// - `this`: actor; `+0x60` is its vtable, `+0x104` the descriptor halfword and
///   `+0x798` the first of the two draw sub-objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls three vtable slots per sub-object; only the sub-objects are written.
///
/// # Safety
/// `this` must be readable at `+0xAC..+0xB4`, `+0x104` and `+0x798`, and the
/// slots `+0x3A8`, `+0x3AC` and each sub-object's `+0xB0`/`+0x30` must be valid.
///
/// # Confidence
/// medium - every offset and call is literal; the `3` mode argument and the
/// `& 0xFFFF` mask are observed, while the meaning of the value is not.
pub unsafe fn d_en_jr_clown_base_follow_spin_effect(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
    ]);
    let vtable = read_u32(this + DActor::OFFSET_VPTR) as usize;
    let uniform = vtable_f32_e(read_u32(vtable + vslot::D_EN_JR_CLOWN_BASE_GET_W255B_F_1_0) as usize, this as u32);
    let mut scale = crate::platform::GuestLocal::new( [uniform; 3]);

    let mut descriptor = crate::platform::GuestLocal::new( [0u16; 3]);
    descriptor[2] = DBaseActor::at(this as usize).angle().z() as u16;

    let mut sub = this + DEnJrClownBase::OFFSET_UNK_798;
    for _ in 0..2 {
        platform::call4(
            object_method(sub, 0xb0),
            sub as u32,
            position.as_mut_ptr() as u32,
            descriptor.as_mut_ptr() as u32,
            scale.as_mut_ptr() as u32,
        );
        let value = platform::call1(read_u32(vtable + 0x3a8) as usize, this as u32) & 0xffff;
        platform::call3(
            object_method(sub, 0x30),
            sub as u32,
            value,
            3,
        );
        sub += 0x114;
    }
}

// ---------------------------------------------------------------------------
// 0x800A7330
// ---------------------------------------------------------------------------

/// Compares the tail of one path against the object's own path.
///
/// Both strings are cut after their last `:` (`0x3A`) by `0x802E1C40` and the
/// two tails are compared with `0x802E1AB4`; equal tails yield `true`.
///
/// # Original
/// - Ghidra: `FUN_800a7330` at `0x800A7330` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a7330_FUN_800a7330.c`
/// - observed: `FUN_802e1c40(param_2,0x3a)`, the virtual
///   `(**(code **)(*param_1 + 0x20))(param_1)`, a second `FUN_802e1c40`, then
///   `FUN_802e1ab4(iVar1 + 1,param_2)` and `return iVar1 == 0;`.
/// - extent: the `blr` sits at `0x800A73B4` (132 bytes) with four bytes of
///   padding before `0x800A73B8`.
///
/// # Arguments
/// - `this`: object whose vtable `+0x20` slot returns its path string.
/// - `path`: candidate path.
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Side effects
/// Calls the virtual path getter and the two string helpers.
///
/// # Safety
/// `this` must carry a readable vtable and `path` must be a NUL-terminated
/// string; the second `0x802E1C40` result is advanced without a null check, as
/// in the original.
///
/// # Confidence
/// high - the same body as [`s_f_state_id_d_en_boss_koopa_jr_base_is_same_name`] at a different address.
pub unsafe fn s_f_state_id_d_en_jr_clown_base_is_same_name(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let object_path = platform::call1(object_method(this, 0x20), this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x800A3D30
// ---------------------------------------------------------------------------

/// Advances the actor's pending yaw (`+0x73C`) and yaw speed (`+0x740`).
///
/// Two regimes:
///
/// * `|speed| > 1.0` - free integration: `+0x73C += speed` and
///   `+0x740 *= 0.95`.
/// * otherwise - the angle is snapped onto a multiple of `180`: with
///   `ratio = +0x73C / 180`, the target is `180 * ceil(ratio)` (the original
///   computes `trunc(ratio)`, minus one when negative, plus one, then scales by
///   `180`) and `0x8015F480` is asked to approach it with step `1.0`.
///
/// The snap is guarded by a folding test on `(2 ^ remainder)`: `r7` is the
/// rounded value of `1.0` (i.e. `2`), `remainder` is `int(|+0x73C|) % 180`
/// (C truncating remainder, hence the magic `0xB60B60B7` / `srawi 7` quotient),
/// `mixed = r7 ^ remainder`, `folded = (mixed >> 1) - (mixed & r7)`, and the
/// body is skipped when `folded` is negative (`srwi r0,r0,31` at `0x800A3DE8`
/// keeps its sign bit, then `cmpwi`/`bne`), the `-1 < ...` test the Ghidra
/// export prints.
///
/// # Original
/// - Ghidra: `FUN_800a3d30` at `0x800A3D30` (380 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a3d30_FUN_800a3d30.c`
/// - observed: `if (DAT_802f0820 < *(float *)(unaff_r2 + -0x6d44))` ...
///   `fVar1 = *(float *)(param_1 + 0x73c);` / `if (fVar1 <= ...-0x6d44) fVar1 = -fVar1;`,
///   `iVar2 = iVar4 / 0xb4 + (iVar4 >> 0x1f);`,
///   `uVar3 = uVar5 ^ iVar4 + (iVar2 - (iVar2 >> 0x1f)) * -0xb4;`,
///   `if (-1 < (int)(((int)uVar3 >> 1) - (uVar3 & uVar5)))`,
///   `fVar1 = *(float *)(param_1 + 0x73c) / *(float *)(unaff_r2 + -0x6d38);` and
///   `thunk_FUN_8015f480(...,param_1 + 0x73c);`.
/// - extent: `stwu r1,-0x20` at `0x800A3D30` through `bclr` at `0x800A3EA8` =
///   380 bytes, exactly the `functions.tsv` size.
/// - observed constants: `0x8042C33C = 0.0f`, `0x8042C348 = 180.0f`,
///   `0x8042C340 = 0x43300000_80000000` (the `2^52` conversion pair) and
///   `0x802F0820 = 1.0f`, `0x802F0824 = 0.95f`.
///
/// # Arguments
/// - `this`: actor whose `+0x73C`/`+0x740` float pair is updated.
///
/// # Side effects
/// Two or three field writes plus one `0x8015F480` approach call.
///
/// # Safety
/// `this` must be a live actor of this class; `+0x73C` must hold an `f32`.
///
/// # Confidence
/// high - regime split, wrap period, decay constant, the `ceil` arithmetic and
/// the approach call are all literal, and so is the sign-bit guard.
pub unsafe fn d_en_jr_clown_base_calc_propeller_rot(this: usize) {
    let rounded_one = read_f32(W223_F_ONE);
    let mut mask: u32;
    if rounded_one < read_f32(W223_F_ZERO) {
        mask = rounded_one as i32 as u32;
    } else {
        mask = (rounded_one as i32 + 1) as u32;
    }
    let mut angle = DEnJrClownBase::at(this as usize).propeller_angle();
    if angle <= read_f32(W223_F_ZERO) {
        angle = -angle;
    }
    let int_angle = angle as i32;
    let mut speed = DEnJrClownBase::at(this as usize).propeller_speed();
    if speed <= read_f32(W223_F_ZERO) {
        speed = -speed;
    }
    if speed > read_f32(W223_F_ONE) {
        let pending = DEnJrClownBase::at(this as usize).propeller_angle();
        let rate = DEnJrClownBase::at(this as usize).propeller_speed();
        DEnJrClownBase::at(this as usize).set_propeller_angle(pending + rate);
        DEnJrClownBase::at(this as usize).set_propeller_speed(rate * read_f32(W223_F_DECAY));
        return;
    }
    let quotient = int_angle / 180;
    let remainder = int_angle - quotient * 180;
    let mixed = mask ^ (remainder as u32);
    let halved = (mixed as i32) >> 1;
    let folded = halved.wrapping_sub((mixed & mask) as i32);
    if folded < 0 {
        return;
    }
    let period = read_f32(W223_F_180);
    let ratio = DEnJrClownBase::at(this as usize).propeller_angle() / period;
    let whole = if ratio < read_f32(W223_F_ZERO) {
        ratio as i32 - 1
    } else {
        ratio as i32
    };
    let target = period * ((whole + 1) as f32);
    w223_call_f32_step_F(FN_8015F470_F, target, read_f32(W223_F_ONE), (this + DEnJrClownBase::OFFSET_PROPELLER_ANGLE) as u32);
}

// ---------------------------------------------------------------------------
// 0x800A4150
// ---------------------------------------------------------------------------

/// Sets the two motion fields from a world position, normalised by the vtable
/// scale.
///
/// Both components are divided by the same virtual slot `0x35C` (called twice,
/// once per component, exactly as in the original), then slot `0x37C` is run
/// and `0x800A4740` rebuilds the transform; `+0xD28` is flagged as dirty.
///
/// # Original
/// - Ghidra: `FUN_800a4150` at `0x800A4150` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4150_FUN_800a4150.c`
/// - observed: `dVar1 = (double)(**(code **)(*(int *)(param_1 + 0x60) + 0x35c))();`,
///   `*(float *)(param_1 + 0xe8) = (float)((double)*param_2 / dVar1);`,
///   the same call again for `param_2[1]` into `+0xEC`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x37c))(param_1);`,
///   `FUN_800a4740(param_1);` and `*(undefined1 *)(param_1 + 0xd28) = 1;`.
/// - extent: `stwu r1,-0x10` at `0x800A4150` through `bclr` at `0x800A41E0` =
///   148 bytes, exactly the `functions.tsv` size.
/// - correction: the divisions are `fdivs` (`0x800A4184`, `0x800A41A4`), so the
///   single-precision divide of the two floats is used here although the export
///   widens both operands to `double`.
///
/// # Arguments
/// - `this`: actor object.
/// - `position`: address of a two-float position block (`x`, `y`).
///
/// # Side effects
/// Two `f32` writes, two virtual calls, one transform rebuild and one flag
/// write.
///
/// # Safety
/// `this + 0x60` must hold a live vtable whose `0x35C` slot returns a non-zero
/// scale, and `position` must be readable for eight bytes.
///
/// # Confidence
/// high - all three slot numbers, both field offsets and the dirty flag are
/// literal.
pub unsafe fn d_en_jr_clown_base_set_bound_speed(this: usize, position: usize) {
    let scale_x = call1_f32(actor_method(this, 0x35C), this as u32);
    DBaseActor::at(this as usize).speed().set_x(read_f32(position) / scale_x);
    let scale_y = call1_f32(actor_method(this, 0x35C), this as u32);
    DBaseActor::at(this as usize).speed().set_y(read_f32(position + 4) / scale_y);
    platform::call1(actor_method(this, 0x37C), this as u32);
    platform::call1(FN_800A4740_F, this as u32);
    DEnJrClownBase::at(this as usize).set_unk_d28(1);
}

// ---------------------------------------------------------------------------
// 0x800A4480
// ---------------------------------------------------------------------------

/// Steers the actor's `+0x102` angle towards the vtable's target angle.
///
/// Virtual slot `0x370` returns the target as a `short`; the original sign
/// extends it (`extsh r4,r0` at `0x800A44B8`) and hands
/// `(this + 0x102, target, step)` to the `s16` approach helper `0x8015F4F0`.
///
/// # Original
/// - Ghidra: `FUN_800a4480` at `0x800A4480` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a4480_FUN_800a4480.c`
/// - observed: `sVar1 = (**(code **)(*(int *)(param_1 + 0x60) + 0x370))();`,
///   `FUN_8015f4f0(param_1 + 0x102,(int)sVar1,param_2);`.
/// - extent: `stwu r1,-0x10` at `0x800A4480` through `bclr` at `0x800A44D4` =
///   88 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: actor object.
/// - `step`: approach step passed through in `r5`.
///
/// # Side effects
/// One virtual call and one `s16` write at `+0x102`.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with the `0x370` slot.
///
/// # Confidence
/// high - one slot, one `extsh` and one helper call.
pub unsafe fn d_en_jr_clown_base_calc_dir_angle(this: usize, step: u32) {
    let target = platform::call1(actor_method(this, 0x370), this as u32);
    let target = (target as u16 as i16) as i32;
    platform::call3(
        FN_8015F4F0_F,
        (this + DBaseActor::OFFSET_ANGLE + 0x2) as u32,
        target as u32,
        step,
    );
}
