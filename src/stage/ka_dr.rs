//! `dKADr_c`: 4 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DKADr, SKADrNodeS, SResDictNodeS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BBD30
// ---------------------------------------------------------------------------

/// Builds the kanaami (wire-mesh) strip model of one object.
///
/// An instance block is opened at `+8` with tag `0x20`, the
/// `g3d_kanaami.brres` member is loaded through the name scratch block and
/// stored at `+0x24`, the `kanaami_large` model is created and bound at `+0x28`
/// and posted, and the instance block is closed.
///
/// # Original
/// - Ghidra: `FUN_800bbd30` at `0x800BBD30` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbd30_FUN_800bbd30.c`
/// - observed: `FUN_800690c0(param_1 + 8, 0xffffffff, DAT_80377c48, 0, 0x20);`,
///   `FUN_800df180(*(r13-0x5648) + 4, unaff_r13 + -0x7ab8,
///   s_g3d_kanaami_brres_80315bd4)`, `FUN_80239e30(param_1 + 0x24,
///   s_kanaami_large_80315be8)`, `FUN_80169d90(param_1 + 0x28, local_18,
///   param_1 + 8, 0x20, 1, 0)`, `FUN_80064bd0(param_1 + 0x28)` and
///   `thunk_FUN_8016a8e0(param_1 + 8)`.
///
/// # Arguments
/// - `this`: object that owns the `+8` instance block and the model handles.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one archive member, creates and binds one model, and runs four
/// instance calls.
///
/// # Safety
/// The archive manager must be mounted and `this + 8..+0x2C` writable.
///
/// # Confidence
/// high - both names, the tag, the six-argument bind and every store are
/// literal.
pub unsafe fn d_ka_dr_create_mdl(this: usize) {
    platform::call5(
        W88_INSTANCE_OPEN,
        (this + DKADr::OFFSET_UNK_8) as u32,
        0xffff_ffff,
        platform::read_u32(W88_DAT_80377C48 as usize),
        0,
        0x20,
    );
    let resource = platform::call3(
        W88_ARC_LOAD,
        read_u32(G_ARC_MANAGER) + 4,
        W88_G_NAME_SCRATCH as u32,
        W88_STR_KANAAMI_BRRES as u32,
    );
    DKADr::at(this).set_unk_24(resource);
    let mut model = crate::platform::GuestLocal::new( [0u32;
 1]);
    model[0] = platform::call2(
        W88_MODEL_CREATE,
        (this + DKADr::OFFSET_UNK_24) as u32,
        W88_STR_KANAAMI_LARGE as u32,
    );
    platform::call6(
        W88_MODEL_BIND,
        (this + DKADr::OFFSET_UNK_28) as u32,
        model.as_ptr() as u32,
        (this + DKADr::OFFSET_UNK_8) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W88_INSTANCE_POST, (this + DKADr::OFFSET_UNK_28) as u32);
    platform::call1(W88_INSTANCE_CLOSE, (this + DKADr::OFFSET_UNK_8) as u32);
}

// ---------------------------------------------------------------------------
// 0x800BBF00
// ---------------------------------------------------------------------------

/// Empty override; the original body is a single `blr`.
///
/// # Original
/// - Ghidra: `FUN_800bbf00` at `0x800BBF00` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbf00_FUN_800bbf00.c`
/// - observed: `void FUN_800bbf00(void) { return; }`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the export is an empty body.
pub unsafe fn d_ka_dr_top_point_set() {}

// ---------------------------------------------------------------------------
// 0x800BBE10
// ---------------------------------------------------------------------------

/// Builds the three projected columns of a cylindrical strip.
///
/// A radius starting at `r2-0x696C` grows by `r2-0x6960`. Each of the three
/// `6`-float columns holds a `(x, y, z)` pair and its mirror: the projection is
/// `x = cos*r / (1 + sin*r)` and `y = r2-0x6964 / (1 + sin*r)` with
/// `z = -sin*r`. The angle is the `s16` at `+0x11C`.
///
/// # Original
/// - Ghidra: `FUN_800bbe10` at `0x800BBE10` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbe10_FUN_800bbe10.c`
/// - observed: `sVar6 = *(short *)(param_1 + 0x11c);`, the `FUN_80237c40` /
///   `FUN_80237bd0` pair, `dVar17 = (float)(dVar17 + (double)fVar5);`,
///   `fVar13 = fVar4 / fVar11;`, `*pfVar14 = fVar11;` and the six stores per
///   step with `pfVar14 = pfVar14 + 6;`.
///
/// # Arguments
/// - `this`: record whose `+0xD4..+0x118` receives 18 floats and whose `+0x11C`
///   holds the `s16` angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 18 floats at `this+0xD4`.
///
/// # Safety
/// `this+0xD4..+0x11E` must be readable/writable.
///
/// # Confidence
/// medium - the projection terms and the three steps are literal; the `s16`
/// angle conversion is the same `GQR3` default-mode reading as
/// [`d_game_com_calc_xy`].
pub unsafe fn d_ka_dr_calc_vtx_pos(this: usize) {
    let mut radius = read_f32(W104_F_696C);
    let angle = DKADr::at(this).unk_11c() as i16;
    // `sth r31` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = (read_f32(W104_F_6968) * angle as u16 as f32) as f64;
    let cosine = call1_f64(W100_TRIG_COS, radians);
    let sine = call1_f64(W104_TRIG_SIN, radians);
    let one = read_f32(W104_F_6970);
    let height = read_f32(W104_F_6964);
    let step = read_f32(W104_F_6960);
    let mut cursor = this + 0xd4;
    while cursor < this + DKADr::OFFSET_UNK_11C {
        let z = radius as f64 * sine;
        let horizontal = radius as f64 * cosine;
        radius += step;
        let denominator = one + z as f32;
        let y = height / denominator;
        let x = (one * horizontal as f32) / denominator;
        DKADr::at(cursor).set_unk_0(x);
        crate::game::layouts::RecDKaDrCalcVtxPosCursor::at(cursor as usize).set_unk_4( y);
        crate::game::layouts::RecDKaDrCalcVtxPosCursor::at(cursor as usize).set_unk_8( -z as f32);
        DKADr::at(cursor).set_unk_c(x);
        DKADr::at(cursor).set_unk_10(-y);
        DKADr::at(cursor).set_unk_14(-z as f32);
        cursor += 24;
    }
}

// ---------------------------------------------------------------------------
// 0x800BC140
// ---------------------------------------------------------------------------

/// Re-anchors one named lift node's transform to its projected source point.
///
/// `record`/`index` are resolved by `0x8023B300` into a record whose `+8` word
/// is the offset of a name string. That name is compared with the four node
/// names behind `0x802F0D40`; any other name returns without touching the
/// matrix. On a match the caller's 0x30-byte matrix is copied to the stack, its
/// translation column is taken relative to the `this+4` node position,
/// perspective-projected by [`point_project_onto_z0_plane`], re-added to that position and
/// written back, and the matrix is finally scaled uniformly by the projection
/// factor left in `f1`.
///
/// # Original
/// - Ghidra: `FUN_800bc140` at `0x800BC140` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc140_FUN_800bc140.c`
/// - observed: `iVar2 = FUN_8023b300(param_4);`, `iVar5 = *(int *)(iVar2 + 8);`,
///   the `PTR_s_left_down_802f0d40` scan with
///   `FUN_802e1ab4(iVar3,*ppuVar4)` and the `0x802f0d4f` bound,
///   `FUN_801c0500(*param_3);`, the three `local_44/34/24` translation reads,
///   `uVar6 = FUN_800bbdd0(&local_90,&local_9c);` with the three
///   `local_9c/98/94` re-adds, `FUN_801c0c60(uVar6,uVar6,uVar6,auStack_80);`,
///   `FUN_801c0540(auStack_50,auStack_80,auStack_50);` and
///   `FUN_801c0500(auStack_50,*param_3);`.
/// - observed: `addic. r4,r1,0x60` + `beq` is the null test Ghidra prints as
///   `if (&stack0x00000000 != (undefined1 *)0x50)`; it guards the copy of
///   `*param_3` into the 0x30-byte stack matrix at `r1+0x60` whose translation
///   column is exactly `local_44`/`local_34`/`local_24`.
/// - observed: `0x801C0C60` receives the value `0x800BBDD0` leaves in `f1`, the
///   projection factor `one / (one - z)`; the export prints it three times
///   because the callee's floating-point arguments are not modelled.
///
/// # Arguments
/// - `this`: lift element; `+4` is the node whose position is the anchor.
/// - `index`: second argument of the `0x8023B300` lookup.
/// - `matrix`: pointer to the 0x30-byte transform that is rewritten in place.
/// - `record`: first argument of the `0x8023B300` lookup.
///
/// # Returns
/// Nothing; a name that matches none of the four entries returns early.
///
/// # Side effects
/// One or two `strcmp` calls, three stack matrices and three stores into
/// `matrix`'s translation column plus its upper 3x3.
///
/// # Safety
/// `matrix` must point at a readable/writable 0x30-byte matrix, `this + 4` must
/// be a live node and the resolved name record must be readable.
///
/// # Confidence
/// medium - the lookup, the four-name scan, the projection and the scale are
/// literal; the role of the `0x8023B300` `+8` word as a string offset is
/// inferred from the `strcmp` argument, and `0x801C0C60`'s arguments come from
/// `f1` rather than from the export's `uVar6`.
pub unsafe fn d_ka_dr_node_callback_timing_b(this: usize, index: u32, matrix: usize, record: u32) {
    let point_project_onto_z0_plane =
        crate::platform::guest_fn!(0x800B_BDD0usize, fn(usize, usize));
    let dka_dr = DKADr::at(this);
    let entry = platform::call2(W114_NAME_LOOKUP, record, index) as usize;
    let mut slot = W114_NODE_NAMES;
    loop {
        // observed: `iVar3 = (iVar5 == 0) ? 0 : iVar2 + iVar5;` is re-evaluated
        // inside the scan even though its inputs never change.
        let name = if entry == 0 {
            0
        } else {
            let offset = crate::game::layouts::RecDKaDrNodeCallbackTimingBEntry::at(entry as usize)
                .name_offset();
            if offset == 0 {
                0
            } else {
                (entry as u32).wrapping_add(offset as u32)
            }
        };
        if platform::call2(W114_STRCMP, name, read_u32(slot)) == 0 {
            break;
        }
        slot += 4;
        if slot >= W114_NODE_NAMES_END {
            return;
        }
    }

    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x60, [0f32; 12]);
    platform::call2(
        W114_MATRIX_COPY,
        read_u32(matrix),
        scratch.as_mut_ptr() as u32,
    );

    let node = dka_dr.unk_4() as usize;
    let mut delta = crate::platform::GuestLocal::at_frame(
        0x20,
        [
            scratch[3] - SKADrNodeS::at(node as usize).offset_x(),
            scratch[7] - SKADrNodeS::at(node as usize).offset_y(),
            scratch[11] - SKADrNodeS::at(node as usize).offset_z(),
        ],
    );
    let mut projected = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    point_project_onto_z0_plane(delta.as_mut_ptr() as usize, projected.as_mut_ptr() as usize);
    // observed: `fdivs f1,f0,f1` inside `0x800BBDD0` leaves the factor in `f1`;
    // `0x801C0C60` is then called with it three times.
    let denom_base = read_f32(W88_F_256_6970);
    let factor = denom_base / (denom_base - delta[2]);

    let node = dka_dr.unk_4() as usize;
    scratch[3] = projected[0] + SKADrNodeS::at(node as usize).offset_x();
    scratch[7] = projected[1] + SKADrNodeS::at(node as usize).offset_y();
    scratch[11] = projected[2] + SKADrNodeS::at(node as usize).offset_z();

    let mut scale_matrix = crate::platform::GuestLocal::at_frame_unwritten(0x30, [0f32; 12]);
    call3_f32_ptr(
        W114_MATRIX_SCALE,
        factor,
        factor,
        factor,
        scale_matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        W88_MATRIX_MUL,
        scratch.as_mut_ptr() as u32,
        scale_matrix.as_mut_ptr() as u32,
        scratch.as_mut_ptr() as u32,
    );
    platform::call2(
        W114_MATRIX_COPY,
        scratch.as_mut_ptr() as u32,
        read_u32(matrix),
    );
}
