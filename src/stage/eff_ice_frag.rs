//! `dEffIceFrag_c`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DEffIceFrag, MAng3, MVec3, SIceFragSegmentS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800912A0
// ---------------------------------------------------------------------------

/// Loads the ice-piece block models for the current block variant.
///
/// The selector is `(this+0x44 >> 4) & 3`. It initialises the `+0x60`
/// subobject, loads the matching BRRES pair through `0x800DF180`, then creates
/// four 0x0C-byte model slots at `+0x80` from the three ice-piece names
/// (repeating every three) and finishes the model group.
///
/// # Original
/// - Ghidra: `FUN_800912a0` at `0x800912A0` (256 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800912a0_FUN_800912a0.c`
/// - observed: `FUN_800690c0(iVar1+0x60, -1, DAT_80377c48, 0, 0x20)`; the
///   name tables are `0x803113A0`, `0x803113E0` and `0x80311478`; the loop
///   runs four times with `iVar5 += 0xC`.
///
/// # Arguments
/// - `this`: stage block object.
///
/// # Side effects
/// Loads one BRRES, creates four models, and writes `+0x7C`/`+0x80..`.
///
/// # Safety
/// `this` must be a live block and the archive mounted.
///
/// # Confidence
/// medium - the selector, the three tables and the four-step loop are observed;
/// the model-slot meaning is inferred from the block layout in `0x800907D0`.
pub unsafe fn ice_piece_models_load(this: usize) {
    let eff_ice_frag = DEffIceFrag::at(this);
    let selector = (eff_ice_frag.unk_44() >> 4) & 3;
    platform::call5(
        STAGE_BLOCK_INIT,
        (this + DEffIceFrag::OFFSET_UNK_60) as u32,
        0xffff_ffff,
        read_u32(TILE_HEAP),
        0,
        0x20,
    );
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    let name = crate::game::layouts::GlbIcePieceNamesAt803113a0::at(ICE_PIECE_NAMES as usize).unk_0(selector as usize);
    let brres = crate::game::layouts::GlbIcePieceBrresAt803113e0::at(ICE_PIECE_BRRES as usize).unk_0(selector as usize);
    let model = platform::call3(ARC_LOAD_SUB, archive as u32, name, brres);
    eff_ice_frag.set_unk_7c(model);
    let mut slot = this + DEffIceFrag::OFFSET_UNK_80;
    let mut index = 0u32;
    loop {
        let table_index = selector as usize * 3 + (index % 3) as usize;
        let name = crate::game::layouts::GlbIcepieceModelNamesAt80311478::at(ICEPIECE_MODEL_NAMES as usize).unk_0(table_index);
        let mut argument = crate::platform::GuestLocal::new( [0u32;
 1]);
        argument[0] = platform::call2(J3D_LOAD_ANM, (this + DEffIceFrag::OFFSET_UNK_7C) as u32, name);
        platform::call6(
            J3D_SETUP,
            slot as u32,
            argument.as_ptr() as u32,
            (this + DEffIceFrag::OFFSET_UNK_60) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(J3D_FINISH, slot as u32);
        index += 1;
        slot += 0xc;
        if index >= 4 {
            break;
        }
    }
    platform::call1(FN_800690E0_A223, (this + DEffIceFrag::OFFSET_UNK_60) as u32);
}

// ---------------------------------------------------------------------------
// 0x800913A0
// ---------------------------------------------------------------------------

/// Rebuilds the four segment matrices of a conveyor block.
///
/// # Original
/// - Ghidra: `FUN_800913a0` at `0x800913A0` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800913a0_FUN_800913a0.c`
/// - observed: four iterations, each rotates the `+0xB0` position by the three
///   `u16` angles at `+0x110/+0x112/+0x114`, builds a translation matrix, applies
///   the three rotations in the order y, x, z, and binds it to the model at
///   `+0x80`.
///
/// # Arguments
/// - `this`: `this` comes from the `__savegprlr_27` prologue helper, which
///   preserves the incoming `r3`; the object is otherwise not a parameter in
///   Ghidra's signature.
///
/// # Side effects
/// Writes four 12-word matrices at `+0x80`, `+0x8C`, `+0x98` and `+0xA4`.
///
/// # Safety
/// `this+0xB0..this+0xDC` and `+0x110..+0x11A` must be readable.
///
/// # Confidence
/// medium - the matrix call order is observed; the axis meanings are inferred
/// from the three GX rotation helpers.
pub unsafe fn stage_block_four_segment_matrices(this: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32;
 12]);
    let mut i = 0usize;
    while i < 4 {
        let position_addr = this + DEffIceFrag::OFFSET_UNK_B0 + i * 0x0C;
        let angle_addr = this + DEffIceFrag::OFFSET_UNK_110 + i * 6;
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
        let model = this + DEffIceFrag::OFFSET_UNK_80 + i * 0x0C;
        platform::call2(W29_MODEL_SET_MATRIX, model as u32, matrix.as_ptr() as u32);
        platform::call2(W29_MODEL_SET_BASE, model as u32, (this + DEffIceFrag::OFFSET_UNK_28) as u32);
        platform::call2(W29_MODEL_SET_FLAG, model as u32, 0);
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800914C0
// ---------------------------------------------------------------------------

/// Resets the four segment positions to the block origin.
///
/// # Original
/// - Ghidra: `FUN_800914c0` at `0x800914C0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800914c0_FUN_800914c0.c`
/// - observed: loads `+0x04/+0x08/+0x0C` once and writes the same triple to
///   `+0xB0`, `+0xBC`, `+0xC8` and `+0xD4`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// Writes twelve words.
///
/// # Safety
/// `this+0x04..this+0xDC` must be writable.
///
/// # Confidence
/// high - a literal four-way copy.
pub unsafe fn stage_block_four_segment_reset(this: usize) {
    let eff_ice_frag = DEffIceFrag::at(this);
    let x = eff_ice_frag.unk_4();
    let y = eff_ice_frag.unk_8();
    let z = eff_ice_frag.unk_c();
    let mut cursor = this + DEffIceFrag::OFFSET_UNK_B0;
    for _ in 0..4 {
        crate::game::layouts::RecStageBlockFourSegmentResetCursor::at(cursor as usize).set_x( x);
        crate::game::layouts::RecStageBlockFourSegmentResetCursor::at(cursor as usize).set_y( y);
        crate::game::layouts::RecStageBlockFourSegmentResetCursor::at(cursor as usize).set_z( z);
        cursor += 0x0C;
    }
}

// ---------------------------------------------------------------------------
// 0x80091520
// ---------------------------------------------------------------------------

/// Initialises the four-segment motion table and copies the selected row.
///
/// # Original
/// - Ghidra: `FUN_80091520` at `0x80091520` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091520_FUN_80091520.c`
/// - observed: on first use the twelve `r2-0x6FAC..0x6F80` constants are copied
///   into `0x80356060..0x8035609C`, with `+0x88/+0x94/+0x98/+0x9C` mirrored
///   from earlier entries. The selector is bit 0 of `+0x44`; the chosen
///   eight-word row is copied into `+0xE0..+0x10C`, with `r2-0x6F7C` (`0.0f`)
///   written at every fourth slot.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// May write the global table and the one-time flag at `r13-0x57A8`; writes
/// sixteen words of the block.
///
/// # Safety
/// `this+0x44`, `+0xE0..+0x10C` and the BSS flag must be writable.
///
/// # Confidence
/// high - all stores and the row stride are literal.
pub unsafe fn stage_block_four_segment_motion_init(this: usize) {
    let eff_ice_frag = DEffIceFrag::at(this);
    if read_u8(W29_F4_TABLE_INIT) == 0 {
        write_u32(W29_F4_MOTION_TABLE, read_u32(W29_F4_MOTION_0));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_4( read_u32(W29_F4_MOTION_1));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_c( read_u32(W29_F4_MOTION_3));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_18( read_u32(W29_F4_MOTION_5));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_8( read_u32(W29_F4_MOTION_2));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_10( read_u32(W29_F4_MOTION_4));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_14( read_u32(W29_F4_MOTION_5));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_1c( read_u32(W29_F4_MOTION_7));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_20( read_u32(W29_F4_MOTION_8));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_24( read_u32(W29_F4_MOTION_9));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_2c( read_u32(W29_F4_MOTION_10));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_30( read_u32(W29_F4_MOTION_11));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_28( read_u32(W29_F4_MOTION_0));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_34( read_u32(W29_F4_MOTION_3));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_38( read_u32(W29_F4_MOTION_5));
        crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).set_unk_3c( read_u32(W29_F4_MOTION_1));
        write_u8(W29_F4_TABLE_INIT, 1);
    }
    let row = (eff_ice_frag.unk_44() & 1) as usize * 0x20;
    let zero = read_u32(W29_F_ZERO);
    eff_ice_frag.set_unk_e8(zero);
    eff_ice_frag.set_unk_e0(crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_0(row));
    let a = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_8_x1(row);
    let b = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_c_x1(row);
    let c = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_10_x1(row);
    let d = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_14_x1(row);
    let e = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_18_x1(row);
    let f = crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_1c_x1(row);
    eff_ice_frag.set_unk_e4(crate::game::layouts::GlbW29F4MotionTableAt80356060::at(W29_F4_MOTION_TABLE as usize).unk_4_x1(row));
    eff_ice_frag.set_unk_ec(a);
    eff_ice_frag.set_unk_f0(b);
    eff_ice_frag.set_unk_f4(zero);
    eff_ice_frag.set_unk_f8(c);
    eff_ice_frag.set_unk_fc(d);
    eff_ice_frag.set_unk_100(zero);
    eff_ice_frag.set_unk_104(e);
    eff_ice_frag.set_unk_108(f);
    eff_ice_frag.set_unk_10c(zero);
}

// ---------------------------------------------------------------------------
// 0x80091620
// ---------------------------------------------------------------------------

/// Clears the four-segment angle table.
///
/// # Original
/// - Ghidra: `FUN_80091620` at `0x80091620` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091620_FUN_80091620.c`
/// - observed: twelve `u16` stores of zero at `+0x110..+0x126`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Safety
/// `this+0x110..+0x126` must be writable.
///
/// # Confidence
/// high - literal zero fill.
pub unsafe fn stage_block_four_segment_angles_clear(this: usize) {
    let mut cursor = this + DEffIceFrag::OFFSET_UNK_110;
    for _ in 0..12 {
        write_u16(cursor, 0);
        cursor += 2;
    }
}

// ---------------------------------------------------------------------------
// 0x80091660
// ---------------------------------------------------------------------------

/// Advances the four segment positions and yaw angles by one frame.
///
/// # Original
/// - Ghidra: `FUN_80091660` at `0x80091660` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091660_FUN_80091660.c`
/// - observed: two iterations cover four segments; the vertical velocity is
///   integrated with the clamp at `+0x20`, the position xyz is advanced, and
///   the `u16` angle at `+0x114`/`+0x11A` (then `+0x120`/`+0x126`) is bumped by
///   `+0x600` or `-0x600` depending on the sign of the x velocity at `r2-0x6F7C`.
///
/// # Arguments
/// - `this`: block object.
///
/// # Side effects
/// Writes four positions, four velocities and four `u16` angles.
///
/// # Safety
/// `this+0x20..+0x126` must be readable/writable.
///
/// # Confidence
/// high - every offset and both angle steps are literal.
pub unsafe fn stage_block_four_segment_advance(this: usize) {
    let eff_ice_frag = DEffIceFrag::at(this);
    let threshold = read_f32(W29_F_ZERO);
    for i in 0..2usize {
        let pos = this + i * 0x18;
        let ang = this + i * 0x0C;
        let mut vy = SIceFragSegmentS::at(pos as usize).speed_y() + eff_ice_frag.unk_3c();
        SIceFragSegmentS::at(pos as usize).set_speed_y(vy);
        if vy < eff_ice_frag.unk_20() {
            vy = eff_ice_frag.unk_20();
            SIceFragSegmentS::at(pos as usize).set_speed_y(vy);
        }
        SIceFragSegmentS::at(pos as usize).set_pos_x(SIceFragSegmentS::at(pos as usize).pos_x() + SIceFragSegmentS::at(pos as usize).speed_x());
        SIceFragSegmentS::at(pos as usize).set_pos_y(SIceFragSegmentS::at(pos as usize).pos_y() + vy);
        SIceFragSegmentS::at(pos as usize).set_pos_z(SIceFragSegmentS::at(pos as usize).pos_z() + SIceFragSegmentS::at(pos as usize).speed_z());
        if SIceFragSegmentS::at(pos as usize).speed_x() < threshold {
            DEffIceFrag::at(ang as usize).set_unk_114(DEffIceFrag::at(ang as usize).unk_114().wrapping_add(0x600));
        } else {
            DEffIceFrag::at(ang as usize).set_unk_114(DEffIceFrag::at(ang as usize).unk_114().wrapping_sub(0x600));
        }
        let mut vy = SIceFragSegmentS::at(pos as usize).unk_f0() + eff_ice_frag.unk_3c();
        SIceFragSegmentS::at(pos as usize).set_unk_f0(vy);
        if vy < eff_ice_frag.unk_20() {
            vy = eff_ice_frag.unk_20();
            SIceFragSegmentS::at(pos as usize).set_unk_f0(vy);
        }
        SIceFragSegmentS::at(pos as usize).set_unk_bc(SIceFragSegmentS::at(pos as usize).unk_bc() + SIceFragSegmentS::at(pos as usize).unk_ec());
        SIceFragSegmentS::at(pos as usize).set_unk_c0(SIceFragSegmentS::at(pos as usize).unk_c0() + vy);
        SIceFragSegmentS::at(pos as usize).set_unk_c4(SIceFragSegmentS::at(pos as usize).unk_c4() + SIceFragSegmentS::at(pos as usize).unk_f4());
        if SIceFragSegmentS::at(pos as usize).unk_ec() < threshold {
            DEffIceFrag::at(ang as usize).set_unk_11a(DEffIceFrag::at(ang as usize).unk_11a().wrapping_add(0x600));
        } else {
            DEffIceFrag::at(ang as usize).set_unk_11a(DEffIceFrag::at(ang as usize).unk_11a().wrapping_sub(0x600));
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80091100
// ---------------------------------------------------------------------------

/// Initialises a four-segment stage block from its type and origin.
///
/// The function loads the ice-piece model set through `0x800912A0`, then
/// writes the three default velocities `1.0f`, the angle limit `240`
/// (`0xF0`), `-0.1875f` at `+0x3C` and `-4.0f` at `+0x20`, before resetting
/// the segment positions, the motion table and the angle table.
///
/// # Original
/// - Ghidra: `FUN_80091100` at `0x80091100` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80091100_FUN_80091100.c`
/// - observed: `FUN_800912A0()`, then `+0x28/+0x2C/+0x30 = 1.0f`,
///   `+0x48 = 0xF0`, `+0x3C = -0.1875f`, `+0x20 = -4.0f`, then the three
///   four-segment helpers `0x800914C0`/`0x80091520`/`0x80091620`.
///
/// # Arguments
/// - `this`: four-segment block object.
///
/// # Side effects
/// Loads the ice-piece models and writes the block's default fields.
///
/// # Safety
/// `this+0x20..+0x48` must be writable and the archive live.
///
/// # Confidence
/// high - every immediate was read from the shipped ELF.
pub unsafe fn stage_block_four_segment_construct(this: usize) {
    let eff_ice_frag = DEffIceFrag::at(this);
    // observed: the original calls `FUN_800912A0()` with `this` still in r3;
    // that helper preserves r3 through its prologue.
    ice_piece_models_load(this);
    let one = read_u32(W31_F_ONE_E);
    eff_ice_frag.set_unk_28(one);
    eff_ice_frag.set_unk_2c(one);
    eff_ice_frag.set_unk_30(one);
    eff_ice_frag.set_unk_48(0xF0);
    crate::game::layouts::RecStageBlockFourSegmentConstructThis::at(this as usize).set_unk_3c( read_u32(W31_F_MINUS_01875));
    crate::game::layouts::RecStageBlockFourSegmentConstructThis::at(this as usize).set_unk_20( read_u32(W31_F_MINUS_FOUR));
    stage_block_four_segment_reset(this);
    stage_block_four_segment_motion_init(this);
    stage_block_four_segment_angles_clear(this);
}
