//! `dEffBigBlockFrag_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DEffBigBlockFrag, SBlockFragSegmentS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80090590
// ---------------------------------------------------------------------------

/// Releases the optional edge models of a stage block.
///
/// Only block kinds `4` and `5` own the `+0x2A0` array; for those, one
/// [`STAGE_BLOCK_RELEASE_ONE`] call is made per entry at `+0x2D0`, stepping by
/// `0xC` bytes.
///
/// # Original
/// - Ghidra: `FUN_80090590` at `0x80090590` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80090590_FUN_80090590.c`
/// - observed: `if (*(int*)(param_1+0x2D8) - 4U < 2) { iVar2 = param_1+0x2A0;
///   for (iVar1 = 0; iVar1 < *(int*)(param_1+0x2D0); ++iVar1) {
///   FUN_800945d0(iVar2); iVar2 += 0xC; } }`
///
/// # Arguments
/// - `this`: stage block object.
///
/// # Side effects
/// Releases `+0x2D0` entries of the `+0x2A0` array.
///
/// # Safety
/// `this` must be a live block; the kind check is reproduced with wrapping
/// subtraction.
///
/// # Confidence
/// high - the guard, the bound and the stride are explicit.
pub unsafe fn stage_block_extras_release(this: usize) {
    if DEffBigBlockFrag::at(this).unk_2d8().wrapping_sub(4) < 2 {
        let mut entry = this + DEffBigBlockFrag::OFFSET_UNK_2A0;
        let count = crate::game::layouts::RecStageBlockExtrasReleaseThis::at(this as usize).unk_2d0() as i32;
        let mut index = 0i32;
        while index < count {
            platform::call1(STAGE_BLOCK_RELEASE_ONE, entry as u32);
            entry += 0xc;
            index += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800907D0
// ---------------------------------------------------------------------------

/// Destroys a stage block object.
///
/// Reinstalls the `0x8031133C` vtable, destroys the four embedded arrays with
/// `0x802DCA98` (0x2A0/0x230/0x180/0x80, element sizes 0x0C/0x1C/0x2C/0x40),
/// destroys the `+0x60` subobject, unlinks the `+0x54` list node and finally
/// frees the block when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_800907d0` at `0x800907D0` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800907d0_FUN_800907d0.c`
/// - observed: the four `FUN_802dca98` calls use destructors
///   `0x8000FBF0`, `0x800908B0`, `0x80165E70`, `0x80169D20`; the unlink uses
///   `FUN_80160f60(*(r13-0x5790), param_1+0x15)`, i.e. `this+0x54`.
///
/// # Arguments
/// - `this`: block address, or 0.
/// - `size`: when positive, the block storage is released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys four arrays, the `+0x60` subobject and the list link; may free the
/// block.
///
/// # Safety
/// A non-null `this` must be a live block and its list node must be linked.
///
/// # Confidence
/// high - every array base, element size and destructor address is explicit.
pub unsafe fn stage_block_destroy(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call4(
            DESTROY_ARRAY,
            (this + DEffBigBlockFrag::OFFSET_UNK_2A0) as u32,
            STAGE_BLOCK_DTOR_0 as u32,
            0xc,
            4,
        );
        platform::call4(
            DESTROY_ARRAY,
            (this + DEffBigBlockFrag::OFFSET_UNK_230) as u32,
            stage_block_element_delete as *const () as usize as u32,
            0x1c,
            4,
        );
        platform::call4(
            DESTROY_ARRAY,
            (this + DEffBigBlockFrag::OFFSET_UNK_180) as u32,
            STAGE_BLOCK_DTOR_2 as u32,
            0x2c,
            4,
        );
        platform::call4(
            DESTROY_ARRAY,
            (this + DEffBigBlockFrag::OFFSET_UNK_80) as u32,
            STAGE_BLOCK_DTOR_3 as u32,
            0x40,
            4,
        );
        platform::call2(CAMERA_BASE_DESTROY, (this + DEffBigBlockFrag::OFFSET_UNK_60) as u32, 0xffff_ffff);
        DEffBigBlockFrag::at(this).set_unk_0(STAGE_BLOCK_VTABLE as u32);
        platform::call2(LIST_REMOVE, STAGE_BLOCK_LIST as u32, (this + DEffBigBlockFrag::OFFSET_UNK_54) as u32);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800908B0
// ---------------------------------------------------------------------------

/// Destroys one stage-block array element.
///
/// # Original
/// - Ghidra: `FUN_800908b0` at `0x800908B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800908b0_FUN_800908b0.c`
/// - observed: `if (param_1 != 0 && 0 < param_2) FUN_802b9280(); return param_1;`
///
/// # Arguments
/// - `this`: element address, or 0.
/// - `size`: when positive, the element is freed.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the start of an allocation when `size > 0`.
///
/// # Confidence
/// medium - the delete call is printed without arguments; `r3`/`r4` still hold
/// the two parameters, as in the other Metrowerks deleting destructors.
pub unsafe fn stage_block_element_delete(this: usize, size: i32) -> usize {
    if this != 0 && size > 0 {
        platform::call2(DELETE_ONE, this as u32, size as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80090230
// ---------------------------------------------------------------------------

/// Advances the animated block's segment table by one frame.
///
/// # Original
/// - Ghidra: `FUN_80090230` at `0x80090230` (392 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80090230_FUN_80090230.c`
/// - observed: the countdown at `+0x48` reaches zero and sets `+0x50 = 1`;
///   otherwise the angle at `+0x38` advances by `0x800`, every entry of the
///   `+0x230` table is copied into `+4..+0x18`, [`stage_block_vertical_advance`]
///   and [`stage_block_position_add`] run, and the six words are written back.
///   The scale at `r2-0x6FE0` is applied when bit 4 of `+0x44` is set.
/// - observed: Ghidra also prints `unaff_GQR0`/`ldexpf` guards around the float
///   loads; they are treated as load-format artefacts because the recovered
///   body uses ordinary single-precision values.
///
/// # Arguments
/// - `this`: stage block object.
///
/// # Side effects
/// Writes the countdown, the angle, the copied segment words and `+0x50`;
/// calls `0x80090440` and `0x80090590` at the end of the active branch.
///
/// # Safety
/// `this` must be a live block whose `+0x230` table has `+0x2D0` entries.
///
/// # Confidence
/// medium - the timer and segment copies are literal; the two post helpers and
/// the scale's gameplay meaning are inferred.
pub unsafe fn stage_block_advance_segments(this: usize) {
    let eff_big_block_frag = DEffBigBlockFrag::at(this);
    let mut timer = eff_big_block_frag.unk_48();
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        eff_big_block_frag.set_unk_48(timer);
    }
    if timer == 0 {
        eff_big_block_frag.set_unk_50(1);
    } else {
        eff_big_block_frag.set_unk_38(eff_big_block_frag.unk_38().wrapping_add(0x800));
        if eff_big_block_frag.unk_2d0() > 0 {
            let scale = read_f32(W29_F_SEGMENT_SCALE) as f64;
            let mut entry = this + DEffBigBlockFrag::OFFSET_UNK_230;
            let mut index = 0i32;
            while index < eff_big_block_frag.unk_2d0() {
                eff_big_block_frag.set_unk_4(crate::game::layouts::RecStageBlockAdvanceSegmentsEntry::at(entry as usize).unk_0());
                eff_big_block_frag.set_unk_8(SBlockFragSegmentS::at(entry as usize).seg_b());
                eff_big_block_frag.set_unk_c(SBlockFragSegmentS::at(entry as usize).seg_c());
                eff_big_block_frag.set_unk_10(SBlockFragSegmentS::at(entry as usize).unk_c());
                eff_big_block_frag.set_unk_14(SBlockFragSegmentS::at(entry as usize).unk_10());
                eff_big_block_frag.set_unk_18(SBlockFragSegmentS::at(entry as usize).unk_14());
                stage_block_vertical_advance(this);
                let mut x = crate::game::layouts::RecStageBlockAdvanceSegmentsThis::at(this as usize).unk_10();
                let mut y = crate::game::layouts::RecStageBlockAdvanceSegmentsThis::at(this as usize).unk_14();
                let mut z = crate::game::layouts::RecStageBlockAdvanceSegmentsThis::at(this as usize).unk_18();
                if (eff_big_block_frag.unk_44() >> 4) & 1 != 0 {
                    x = (x as f64 * scale) as f32;
                    y = (y as f64 * scale) as f32;
                    z = (z as f64 * scale) as f32;
                }
                let offset = crate::platform::GuestLocal::new( [x, y, z]);
                stage_block_position_add(this, offset.as_ptr() as usize);
                SBlockFragSegmentS::at(entry as usize).set_unk_c(eff_big_block_frag.unk_10());
                SBlockFragSegmentS::at(entry as usize).set_unk_10(eff_big_block_frag.unk_14());
                SBlockFragSegmentS::at(entry as usize).set_unk_14(eff_big_block_frag.unk_18());
                crate::game::layouts::RecStageBlockAdvanceSegmentsEntry::at(entry as usize).set_unk_0( eff_big_block_frag.unk_4());
                SBlockFragSegmentS::at(entry as usize).set_seg_b(eff_big_block_frag.unk_8());
                SBlockFragSegmentS::at(entry as usize).set_seg_c(eff_big_block_frag.unk_c());
                entry += 0x1C;
                index += 1;
            }
        }
        platform::call1(W29_SEGMENT_FOLLOWUP_A, this as u32);
        platform::call1(W29_SEGMENT_FOLLOWUP_B, this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x80090600
// ---------------------------------------------------------------------------

/// Loads the big-renga block models for the current stage type.
///
/// The function resets the block's render buffer, loads the stage-type model
/// and BRRES names, and builds up to `+0x2D0` models at `+0x80` (stride
/// `0x40`) and companion meshes at `+0x180` (stride `0x2C`). Types `7`, `8`
/// and `9` also build the boss-kameck part and pick a 2.0 / 1.0 / 0.0 scale.
///
/// # Original
/// - Ghidra: `FUN_80090600` at `0x80090600` (464 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80090600_FUN_80090600.c`
/// - observed: the type index is `+0x2D8`, the count `+0x2D0`; the name
///   tables are indexed by `type*4 + slot` and `type*0x10 + slot*4`; the
///   virtual call is slot `+0x18` on the model object.
///
/// # Arguments
/// - `this`: block object (`+0x60` buffer, `+0x7C` resource, `+0x80` model
///   array).
///
/// # Side effects
/// Calls the archive loader and the model constructors and writes the model
/// and mesh arrays.
///
/// # Safety
/// The archive manager and the stage-type tables must be readable; the block
/// arrays must be sized as in the spawners.
///
/// # Confidence
/// medium - the array strides and scale selection are literal; the meaning of
/// `block_partsA` entries is inferred from their use.
pub unsafe fn stage_big_renga_block_setup(this: usize) {
    let eff_big_block_frag = DEffBigBlockFrag::at(this);
    platform::call5(
        0x8006_90C0,
        (this + DEffBigBlockFrag::OFFSET_UNK_60) as u32,
        0xFFFF_FFFF,
        platform::read_u32(TILE_HEAP),
        0,
        0x20,
    );
    let kind = eff_big_block_frag.unk_2d8() as usize;
    let resource = platform::call3(
        ARC_LOAD_SUB,
        (read_u32(G_ARC_MANAGER) + 4) as u32,
        crate::game::layouts::GlbW31BigRengaNamesAt80310ff8::at(W31_BIG_RENGA_NAMES as usize).unk_0(kind),
        crate::game::layouts::GlbW31BigRengaBrresAt803110b8::at(W31_BIG_RENGA_BRRES as usize).unk_0(kind),
    );
    eff_big_block_frag.set_unk_7c(resource);
    let count = crate::game::layouts::RecStageBigRengaBlockSetupThis::at(this as usize).unk_2d0() as usize;
    let mut model_offset = 0usize;
    let mut mesh_offset = 0usize;
    let mut name_offset = 0usize;
    let mut index = 0usize;
    while index < count {
        let name = crate::game::layouts::GlbW31BlockPartsNamesAt80311268::at(W31_BLOCK_PARTS_NAMES as usize).unk_0(kind).unk_0(name_offset);
        let mesh = platform::call2(0x8023_9E30, (this + DEffBigBlockFrag::OFFSET_UNK_7C) as u32, name);
        let model = this + model_offset + 0x80;
        // observed: the call site passes a 16-word stack buffer with the mesh
        // handle in its first word.
        let mut mesh_word = crate::platform::GuestLocal::new( [0u32;
 16]);
        mesh_word[0] = mesh;
        platform::call6(
            0x8016_9D90,
            model as u32,
            mesh_word.as_mut_ptr() as u32,
            (this + DEffBigBlockFrag::OFFSET_UNK_60) as u32,
            crate::game::layouts::GlbW31BlockModelSizeTableAt802f0130::at(W31_BLOCK_MODEL_SIZE_TABLE as usize).unk_0(kind),
            1,
            0,
        );
        platform::call1(0x8006_4BF0, model as u32);
        if (kind as u32).wrapping_sub(7) < 3 {
            let parts =
                platform::call2(0x8023_A190, (this + DEffBigBlockFrag::OFFSET_UNK_7C) as u32, W31_BOSS_KAMECK_PARTS as u32);
            let extra = this + mesh_offset + 0x180;
            let mut words = crate::platform::GuestLocal::new([mesh, parts]);
            platform::call6(
                0x8016_5C30,
                extra as u32,
                words.as_mut_ptr() as u32,
                words.as_mut_ptr() as u32 + 4,
                (this + DEffBigBlockFrag::OFFSET_UNK_60) as u32,
                0,
                1,
            );
            call_vtable_slot2(model, 0x18, extra as u32);
            platform::call3(0x8016_6340, extra as u32, 1, 0);
            if kind == 7 {
                call1_f64_ptr2(
                    0x8016_62F0,
                    read_f32(W31_F_TWO_B) as f64,
                    extra as u32,
                    0,
                );
            } else if kind == 8 {
                call1_f64_ptr2(
                    0x8016_62F0,
                    read_f32(W31_F_ONE_D) as f64,
                    extra as u32,
                    0,
                );
            } else {
                call1_f64_ptr2(
                    0x8016_62F0,
                    read_f32(W31_F_ZERO_D) as f64,
                    extra as u32,
                    0,
                );
            }
        }
        model_offset += 0x40;
        mesh_offset += 0x2C;
        name_offset += 4;
        index += 1;
    }
    platform::call1(0x8016_A8E0, (this + DEffBigBlockFrag::OFFSET_UNK_60) as u32);
}

// ---------------------------------------------------------------------------
// 0x80090440
// ---------------------------------------------------------------------------

/// Rebuilds the segment transforms of the animated stage block.
///
/// Every segment `i` of `0..[+0x2D0]` owns one seven-float record at
/// `+0x230 + i*0x1C`, one 0x40-byte model record at `+0x80 + i*0x40` and one
/// twelve-byte word triple at `+0x2A0 + i*0xC`. The three `u16` angles at
/// `+0x34..+0x3A` rotate the record's position, the rotated point becomes a
/// translation matrix, the three axis rotations are applied, and the result is
/// bound to the model record. Variants `4` and `5` (`[+0x2D8] - 4 < 2`) also
/// store the three words the model then reports at `+0xC`/`+0x1C`/`+0x2C` of
/// its 0x30-byte output block.
///
/// # Original
/// - Ghidra: `FUN_80090440` at `0x80090440` (332 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80090440_FUN_80090440.c`
/// - observed: the `iVar2 < *(int *)(iVar1 + 0x2d0)` loop, the `pfVar3 = iVar1 +
///   0x230` / `pfVar3 + 7` walk, `FUN_80064af0(&local_84,&local_8c,1)`,
///   `FUN_801c0bd0`, the `FUN_8016edd0`/`FUN_8016ecb0`/`FUN_8016eef0` triple,
///   `FUN_8016a170`/`FUN_8016a150`/`FUN_8016a1a0`, the
///   `*(int *)(iVar1 + 0x2d8) - 4U < 2` guard and the three stores at
///   `+0x2a0`/`+0x2a4`/`+0x2a8`.
/// - the object address arrives in `r3` through the `0x802DCD74` save helper,
///   so it is the `this` parameter here.
///
/// # Arguments
/// - `this`: animated stage block; `+0x28` is the base transform, `+0x34`,
///   `+0x36` and `+0x38` the three rotation angles.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites one matrix per model record and, for variants 4/5, three words per
/// segment.
///
/// # Safety
/// `this + 0x34 .. this + 0x2DC` must be readable/writable and must hold
/// `[+0x2D0]` records of each of the three strides.
///
/// # Confidence
/// medium - every call, stride and store is literal; the three words read from
/// the `0x80168180` output block are taken at `+0xC`/`+0x1C`/`+0x2C` because
/// Ghidra names only those three of the block's words.
pub unsafe fn d_eff_big_block_frag_draw_calc(this: usize) {
    let eff_big_block_frag = DEffBigBlockFrag::at(this);
    let count = eff_big_block_frag.unk_2d0();
    let mut position = this + DEffBigBlockFrag::OFFSET_UNK_230;
    let mut model = this + DEffBigBlockFrag::OFFSET_UNK_80;
    let mut out = this;
    let mut index = 0i32;
    while index < count {
        let mut point = crate::platform::GuestLocal::new( [
            SBlockFragSegmentS::at(position).unk_0(),
            crate::game::layouts::RecDEffBigBlockFragDrawCalcPosition::at(position as usize).seg_b(),
            crate::game::layouts::RecDEffBigBlockFragDrawCalcPosition::at(position as usize).seg_c(),
        ]);
        let angles = crate::platform::GuestLocal::new( [
            eff_big_block_frag.unk_34(),
            eff_big_block_frag.unk_36(),
            eff_big_block_frag.unk_38(),
        ]);
        platform::call3(
            W29_SEGMENT_ROTATE,
            point.as_mut_ptr() as u32,
            angles.as_ptr() as u32,
            1,
        );
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
        call3_f32_ptr(
            W29_MTX_TRANSLATION,
            point[0],
            point[1],
            point[2],
            matrix.as_mut_ptr() as u32,
        );
        let mut angle_y = crate::platform::GuestLocal::new( [angles[1], 0u16]);
        platform::call2(
            W29_MTX_ROTATE_A,
            matrix.as_mut_ptr() as u32,
            angle_y.as_mut_ptr() as u32,
        );
        let mut angle_x = crate::platform::GuestLocal::new( [angles[0], 0u16]);
        platform::call2(
            W29_MTX_ROTATE_B,
            matrix.as_mut_ptr() as u32,
            angle_x.as_mut_ptr() as u32,
        );
        let mut angle_z = crate::platform::GuestLocal::new( [angles[2], 0u16]);
        platform::call2(
            W29_MTX_ROTATE_C,
            matrix.as_mut_ptr() as u32,
            angle_z.as_mut_ptr() as u32,
        );
        platform::call2(W29_MODEL_SET_MATRIX, model as u32, matrix.as_ptr() as u32);
        platform::call2(W29_MODEL_SET_BASE, model as u32, (this + DEffBigBlockFrag::OFFSET_UNK_28) as u32);
        platform::call2(W29_MODEL_SET_FLAG, model as u32, 0);
        if eff_big_block_frag.unk_2d8().wrapping_sub(4) < 2 {
            // The helper fills a 0x30-byte block; only three of its words are
            // read back, at +0xC, +0x1C and +0x2C.
            let mut block = crate::platform::GuestLocal::new( [0u32; 12]);
            platform::call3(0x8016_8180, model as u32, 0, block.as_mut_ptr() as u32);
            DEffBigBlockFrag::at(out as usize).set_unk_2a0(block[3]);
            DEffBigBlockFrag::at(out as usize).set_unk_2a4(block[7]);
            DEffBigBlockFrag::at(out as usize).set_unk_2a8(block[11]);
        }
        position += 7 * 4;
        model += 0x40;
        out += 0xC;
        index += 1;
    }
}
