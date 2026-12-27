//! `dEffWanChain_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DEffWanChain, MAng3, MVec3, SWanChainSegmentS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800919A0
// ---------------------------------------------------------------------------

/// Loads the six wanwan block models.
///
/// Initialises the `+0x60` subobject, loads `g3d_wanwan.brres` with the path
/// buffer at `r13-0x7C50`, then creates six 0x0C-byte model slots at `+0x80`
/// from the two names alternating at `r13-0x7C58`.
///
/// # Original
/// - Ghidra: `FUN_800919a0` at `0x800919A0` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800919a0_FUN_800919a0.c`
/// - observed: `FUN_800df180(*(r13-0x5648)+4, r13-0x7c50,
///   s_g3d_wanwan_brres_80311500)`; the name is
///   `*(u32*)(r13-0x7c58 + (uVar2 & 1) * 4)`; the loop runs six times with
///   `iVar3 += 0xC`.
///
/// # Arguments
/// - `this`: stage block object.
///
/// # Side effects
/// Loads one BRRES, creates six models and writes `+0x7C`/`+0x80..`.
///
/// # Safety
/// `this` must be a live block and the archive mounted.
///
/// # Confidence
/// high - the six-step loop, the two names and all three calls are explicit.
pub unsafe fn wanwan_models_load(this: usize) {
    platform::call5(
        STAGE_BLOCK_INIT,
        (this + DEffWanChain::OFFSET_UNK_60) as u32,
        0xffff_ffff,
        read_u32(TILE_HEAP),
        0,
        0x20,
    );
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    let model = platform::call3(
        ARC_LOAD_SUB,
        archive as u32,
        G_WANWAN_PATH as u32,
        WANWAN_BRRES as u32,
    );
    DEffWanChain::at(this).set_unk_7c(model);
    let mut slot = this + DEffWanChain::OFFSET_UNK_80;
    let mut index = 0u32;
    loop {
        let name = read_u32(G_WANWAN_NAMES + (index & 1) as usize * 4);
        let mut argument = crate::platform::GuestLocal::new( [0u32;
 1]);
        argument[0] = platform::call2(J3D_LOAD_ANM, (this + DEffWanChain::OFFSET_UNK_7C) as u32, name);
        platform::call6(
            J3D_SETUP,
            slot as u32,
            argument.as_ptr() as u32,
            (this + DEffWanChain::OFFSET_UNK_60) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(J3D_FINISH, slot as u32);
        index += 1;
        slot += 0xc;
        if index >= 6 {
            break;
        }
    }
    platform::call1(J3D_FINALIZE, (this + DEffWanChain::OFFSET_UNK_60) as u32);
}

// ---------------------------------------------------------------------------
// 0x80091A80
// ---------------------------------------------------------------------------

/// Rebuilds the six segment matrices of a water-wheel block.
///
/// # Original
/// - Ghidra: `FUN_80091a80` at `0x80091A80` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091a80_FUN_80091a80.c`
/// - observed: six iterations, each rotates the `+0xC8` position by the three
///   `u16` angles at `+0x158/+0x15A/+0x15C`, builds a translation matrix, applies
///   the three rotations in the order y, x, z, and binds it to the model at
///   `+0x80`.
///
/// # Arguments
/// - `this`: object preserved by the `__savegprlr_27` prologue helper.
///
/// # Side effects
/// Writes six 12-word matrices at `+0x80..+0xC4`.
///
/// # Safety
/// `this+0xC8..+0x10C` and `+0x158..+0x176` must be readable.
///
/// # Confidence
/// medium - the matrix call order is observed; the axis meanings are inferred.
pub unsafe fn stage_block_six_segment_matrices(this: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32;
 12]);
    let mut i = 0usize;
    while i < 6 {
        let position_addr = this + DEffWanChain::OFFSET_UNK_C8 + i * 0x0C;
        let angle_addr = this + DEffWanChain::OFFSET_UNK_158 + i * 6;
        let mut position = crate::platform::GuestLocal::new( [
            MVec3::at(position_addr).x(),
            MVec3::at(position_addr as usize).y(),
            MVec3::at(position_addr as usize).z(),
        ]);
        let angles = crate::platform::GuestLocal::new( [
            MAng3::at(angle_addr).unk_0(),
            MAng3::at(angle_addr as usize).unk_2(),
            MAng3::at(angle_addr as usize).unk_4(),
        ]);
        platform::call3(
            W29_SEGMENT_ROTATE,
            position.as_mut_ptr() as u32,
            angles.as_ptr() as u32,
            1,
        );
        call3_f32_ptr(
            W29_MTX_TRANSLATION,
            position[0],
            position[1],
            position[2],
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
        let model = this + DEffWanChain::OFFSET_UNK_80 + i * 0x0C;
        platform::call2(W29_MODEL_SET_MATRIX, model as u32, matrix.as_ptr() as u32);
        platform::call2(W29_MODEL_SET_BASE, model as u32, (this + DEffWanChain::OFFSET_UNK_28) as u32);
        platform::call2(W29_MODEL_SET_FLAG, model as u32, 0);
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80091BA0
// ---------------------------------------------------------------------------

/// Resets the six segment positions to `(origin.x, origin.y, 3250.0f)`.
///
/// # Original
/// - Ghidra: `FUN_80091ba0` at `0x80091BA0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091ba0_FUN_80091ba0.c`
/// - observed: `+0x04/+0x08` are read once and `r2-0x6F6C` supplies the z; the
///   same triple is written to `+0xC8`, `+0xD4`, `+0xE0`, `+0xEC`, `+0xF8` and
///   `+0x104`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// Writes eighteen words.
///
/// # Safety
/// `this+0x04..+0x10C` must be writable.
///
/// # Confidence
/// high - a literal six-way copy; `3250.0f` was read from the shipped ELF.
pub unsafe fn stage_block_six_segment_reset(this: usize) {
    let eff_wan_chain = DEffWanChain::at(this);
    let x = eff_wan_chain.unk_4();
    let y = eff_wan_chain.unk_8();
    let z = read_u32(W29_F_SEGMENT_Z);
    let mut cursor = this + DEffWanChain::OFFSET_UNK_C8;
    for _ in 0..6 {
        crate::game::layouts::RecStageBlockSixSegmentResetCursor::at(cursor as usize).set_x( x);
        crate::game::layouts::RecStageBlockSixSegmentResetCursor::at(cursor as usize).set_y( y);
        crate::game::layouts::RecStageBlockSixSegmentResetCursor::at(cursor as usize).set_z( z);
        cursor += 0x0C;
    }
}

// ---------------------------------------------------------------------------
// 0x80091C10
// ---------------------------------------------------------------------------

/// Initialises the six-segment motion table and copies it into the block.
///
/// # Original
/// - Ghidra: `FUN_80091c10` at `0x80091C10` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091c10_FUN_80091c10.c`
/// - observed: on first use the nine `r2-0x6F68..0x6F48` constants are copied
///   into `0x803560A0..0x803560CC`, with `+0xBC/+0xC4/+0xCC` mirrored from
///   earlier entries. The eighteen words are then copied into
///   `+0x110..+0x154`, with `2.0f` at every third slot.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// May write the global table and the one-time flag at `r13-0x57A0`; writes
/// eighteen words of the block.
///
/// # Safety
/// The BSS flag and `this+0x110..+0x154` must be writable.
///
/// # Confidence
/// high - all stores are literal; the table values were read from the ELF.
pub unsafe fn stage_block_six_segment_motion_init(this: usize) {
    let eff_wan_chain = DEffWanChain::at(this);
    if read_u8(W29_F6_TABLE_INIT) == 0 {
        write_u32(W29_F6_MOTION_TABLE, read_u32(W29_F_MOTION_0));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_4( read_u32(W29_F_MOTION_1));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_c( read_u32(W29_F_MOTION_3));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_14( read_u32(W29_F_MOTION_5));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_8( read_u32(W29_F_MOTION_2));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_10( read_u32(W29_F_MOTION_4));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_18( read_u32(W29_F_MOTION_6));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_20( read_u32(W29_F_MOTION_7));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_28( read_u32(W29_F_MOTION_8));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_1c( read_u32(W29_F_MOTION_3));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_24( read_u32(W29_F_MOTION_1));
        crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).set_unk_2c( read_u32(W29_F_MOTION_5));
        write_u8(W29_F6_TABLE_INIT, 1);
    }
    let two = read_u32(W29_F_MOTION_STRIDE);
    eff_wan_chain.set_unk_110(read_u32(W29_F6_MOTION_TABLE));
    eff_wan_chain.set_unk_114(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_4());
    eff_wan_chain.set_unk_118(two);
    eff_wan_chain.set_unk_11c(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_8());
    eff_wan_chain.set_unk_120(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_c());
    eff_wan_chain.set_unk_124(two);
    eff_wan_chain.set_unk_128(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_10());
    eff_wan_chain.set_unk_12c(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_14());
    eff_wan_chain.set_unk_130(two);
    eff_wan_chain.set_unk_134(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_18());
    eff_wan_chain.set_unk_138(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_1c());
    eff_wan_chain.set_unk_13c(two);
    eff_wan_chain.set_unk_140(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_20());
    eff_wan_chain.set_unk_144(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_24());
    eff_wan_chain.set_unk_148(two);
    eff_wan_chain.set_unk_14c(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_28());
    eff_wan_chain.set_unk_150(crate::game::layouts::GlbW29F6MotionTableAt803560a0::at(W29_F6_MOTION_TABLE as usize).unk_2c());
    eff_wan_chain.set_unk_154(two);
}

// ---------------------------------------------------------------------------
// 0x80091D10
// ---------------------------------------------------------------------------

/// Clears the six-segment angle table.
///
/// # Original
/// - Ghidra: `FUN_80091d10` at `0x80091D10` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091d10_FUN_80091d10.c`
/// - observed: eighteen `u16` stores of zero at `+0x158..+0x17A`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Safety
/// `this+0x158..+0x17A` must be writable.
///
/// # Confidence
/// high - literal zero fill.
pub unsafe fn stage_block_six_segment_angles_clear(this: usize) {
    let mut cursor = this + DEffWanChain::OFFSET_UNK_158;
    for _ in 0..18 {
        write_u16(cursor, 0);
        cursor += 2;
    }
}

// ---------------------------------------------------------------------------
// 0x80091D60
// ---------------------------------------------------------------------------

/// Advances the six segment positions and yaw angles by one frame.
///
/// # Original
/// - Ghidra: `FUN_80091d60` at `0x80091D60` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091d60_FUN_80091d60.c`
/// - observed: three iterations cover six segments; each vertical velocity is
///   integrated with the clamp at `+0x20`, each position xyz is advanced, and
///   the `u16` angle at `+0x15C`/`+0x162` (then `+0x168`/`+0x16E`, then
///   `+0x174`/`+0x17A`) is bumped by `+0x600` or `-0x600` depending on the sign
///   of the x velocity at `r2-0x6F7C`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// Writes six positions, six velocities and six `u16` angles.
///
/// # Safety
/// `this+0x20..+0x17A` must be readable/writable.
///
/// # Confidence
/// high - every offset and both angle steps are literal.
pub unsafe fn stage_block_six_segment_advance(this: usize) {
    let eff_wan_chain = DEffWanChain::at(this);
    // r2 - 0x6F40 (0x8042C140)
    let threshold = read_f32(crate::boot::entry::SDA2_BASE - 0x6F40);
    for i in 0..3usize {
        let pos = this + i * 0x18;
        let ang = this + i * 0x0C;
        let mut vy = SWanChainSegmentS::at(pos as usize).unk_114() + eff_wan_chain.unk_3c();
        SWanChainSegmentS::at(pos as usize).set_unk_114(vy);
        if vy < eff_wan_chain.unk_20() {
            vy = eff_wan_chain.unk_20();
            SWanChainSegmentS::at(pos as usize).set_unk_114(vy);
        }
        SWanChainSegmentS::at(pos as usize).set_unk_c8(
            SWanChainSegmentS::at(pos as usize).unk_c8()
                + SWanChainSegmentS::at(pos as usize).unk_110(),
        );
        SWanChainSegmentS::at(pos as usize)
            .set_unk_cc(SWanChainSegmentS::at(pos as usize).unk_cc() + vy);
        SWanChainSegmentS::at(pos as usize).set_unk_d0(
            SWanChainSegmentS::at(pos as usize).unk_d0()
                + SWanChainSegmentS::at(pos as usize).unk_118(),
        );
        if !(SWanChainSegmentS::at(pos as usize).unk_110() >= threshold) {
            DEffWanChain::at(ang as usize)
                .set_unk_15c(DEffWanChain::at(ang as usize).unk_15c().wrapping_add(0x600));
        } else {
            DEffWanChain::at(ang as usize)
                .set_unk_15c(DEffWanChain::at(ang as usize).unk_15c().wrapping_sub(0x600));
        }
        let mut vy = SWanChainSegmentS::at(pos as usize).unk_120() + eff_wan_chain.unk_3c();
        SWanChainSegmentS::at(pos as usize).set_unk_120(vy);
        if vy < eff_wan_chain.unk_20() {
            vy = eff_wan_chain.unk_20();
            SWanChainSegmentS::at(pos as usize).set_unk_120(vy);
        }
        SWanChainSegmentS::at(pos as usize).set_unk_d4(
            SWanChainSegmentS::at(pos as usize).unk_d4()
                + SWanChainSegmentS::at(pos as usize).unk_11c(),
        );
        SWanChainSegmentS::at(pos as usize)
            .set_unk_d8(SWanChainSegmentS::at(pos as usize).unk_d8() + vy);
        SWanChainSegmentS::at(pos as usize).set_unk_dc(
            SWanChainSegmentS::at(pos as usize).unk_dc()
                + SWanChainSegmentS::at(pos as usize).unk_124(),
        );
        if !(SWanChainSegmentS::at(pos as usize).unk_11c() >= threshold) {
            DEffWanChain::at(ang as usize)
                .set_unk_162(DEffWanChain::at(ang as usize).unk_162().wrapping_add(0x600));
        } else {
            DEffWanChain::at(ang as usize)
                .set_unk_162(DEffWanChain::at(ang as usize).unk_162().wrapping_sub(0x600));
        }
    }
}
