//! `dIggyWanKusariPiece_c`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecDIggyWanKusariPieceCalcForDemoInterface, RecGlobalGBgScene};
use crate::bosses::boss::object_method;
use crate::game::layouts::DIggyWanKusariPiece;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BADC0
// ---------------------------------------------------------------------------

/// Re-applies the object's colour byte and rebuilds its draw list entry.
///
/// The whole body is skipped while the `+0x80` handle is non-zero. Otherwise
/// it copies a 4-byte value from the `+0x04` sub-object with `0x8000D5B0`,
/// replaces the low byte with the colour byte at `+0x40`, pushes the result
/// through `0x80168880` and finally calls the sub-object's vtable slot
/// `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_800badc0` at `0x800BADC0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800badc0_FUN_800badc0.c`
/// - observed: `if (*(int *)(param_1 + 0x80) == 0) {`,
///   `FUN_8000d5b0(&local_14,param_1 + 4,0,2);`,
///   `local_14 = CONCAT31(local_14._0_3_,*(undefined1 *)(param_1 + 0x40));`,
///   `FUN_80168880(param_1 + 4,0,2,&local_18,0);` and
///   `(**(code **)(*(int *)(param_1 + 4) + 0x14))(param_1 + 4);`.
///
/// # Arguments
/// - `this`: object with the draw sub-object at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the 4-byte colour word and calls the sub-object's `+0x14` slot.
///
/// # Safety
/// `this` must be live and its `+0x04` sub-object must expose a vtable.
///
/// # Confidence
/// medium - every offset and call is literal; the colour-byte role of `+0x40`
/// and the "draw list" role of `0x80168880` are inferred.
pub unsafe fn d_iggy_wan_kusari_piece_draw(this: usize) {
    if (DIggyWanKusariPiece::at(this).fallen() as i32) != 0 {
        return;
    }
    let mut value = crate::platform::GuestLocal::new( [0u8;
 4]);
    platform::call4(
        0x8000_D5B0,
        value.as_mut_ptr() as u32,
        DIggyWanKusariPiece::at(this).model_addr(),
        0,
        2,
    );
    // observed: `CONCAT31(local_14._0_3_, byte)` keeps the top three bytes
    // and replaces the least significant one.
    value[3] = DIggyWanKusariPiece::at(this).alpha();
    platform::call5(
        0x8016_8880,
        DIggyWanKusariPiece::at(this).model_addr(),
        0,
        2,
        value.as_ptr() as u32,
        0,
    );
    let update = object_method(this + 4, 0x14);
    platform::call1(update, DIggyWanKusariPiece::at(this).model_addr());
}

// ---------------------------------------------------------------------------
// 0x800BAF50
// ---------------------------------------------------------------------------

/// Steps one stage node and reports whether it has settled off-screen.
///
/// The `+0x54` accumulator loses a fixed step per call and is clamped at the
/// `r2-0x69A0` floor. The position at `+0x44`/`+0x48`/`+0x4C` is integrated
/// with the `+0x50`/`+0x58` velocities, the two angle halves at `+0x5C`/`+0x60`
/// advance by `0x800` and `0x400`, and the node is retired (`+0x80 = 1`) once
/// its y drops below the scene's bottom edge minus the `r2-0x699C` margin.
///
/// # Original
/// - Ghidra: `FUN_800baf50` at `0x800BAF50` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800baf50_FUN_800baf50.c`
/// - observed: the `+0x80` guard, `fVar2 = *(float *)(param_1 + 0x54) -
///   *(float *)(unaff_r2 + -0x69a4);`, the clamp against `r2-0x69a0`, the
///   `+0x800`/`+0x400` halfword adds and the
///   `*(int *)(unaff_r13 + -0x5880) + 0x3c` / `+0x44` bound test.
///
/// # Arguments
/// - `this`: node with the `+0x44..+0x60` motion fields and `+0x80` state.
///
/// # Returns
/// `1` when the node was already retired or has just been retired, else `0`.
///
/// # Side effects
/// Writes six motion fields, two angle halfwords and the `+0x80` state.
///
/// # Safety
/// `this` must be a writable node of this layout and the BG scene must be live.
///
/// # Confidence
/// high - every field, step and bound is literal.
pub unsafe fn d_iggy_wan_kusari_piece_collapse_move(this: usize) -> u32 {
    if DIggyWanKusariPiece::at(this).fallen() != 0 {
        return 1;
    }
    let floor = read_f32(W88_F_69A0);
    let stepped = DIggyWanKusariPiece::at(this).speed_y() - read_f32(W88_F_69A4);
    DIggyWanKusariPiece::at(this).set_speed_y(stepped);
    if stepped < floor {
        DIggyWanKusariPiece::at(this).set_speed_y(floor);
    }
    let y = DIggyWanKusariPiece::at(this).pos_y() + DIggyWanKusariPiece::at(this).speed_y();
    DIggyWanKusariPiece::at(this).set_pos_x(DIggyWanKusariPiece::at(this).pos_x() + DIggyWanKusariPiece::at(this).speed_x());
    let margin = read_f32(W88_F_699C);
    DIggyWanKusariPiece::at(this).set_pos_y(y);
    DIggyWanKusariPiece::at(this).set_pos_z(DIggyWanKusariPiece::at(this).pos_z() + DIggyWanKusariPiece::at(this).speed_z());
    DIggyWanKusariPiece::at(this).set_angle_x(((DIggyWanKusariPiece::at(this).angle_x() as u16).wrapping_add(0x800)) as i16);
    DIggyWanKusariPiece::at(this).set_angle_z(((DIggyWanKusariPiece::at(this).angle_z() as u16).wrapping_add(0x400)) as i16);
    let scene = read_u32(G_BG_SCENE) as usize;
    let bottom = (RecGlobalGBgScene::at(scene).unk_3c() - RecGlobalGBgScene::at(scene).unk_44()) - margin;
    if y < bottom {
        DIggyWanKusariPiece::at(this).set_fallen(1);
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800BB010
// ---------------------------------------------------------------------------

/// Re-seeds the position and velocity of one node from its angle pair.
///
/// One radius is picked from the two-row `r2-0x6998` table by `side`, scaled by
/// the trig result of `r2-0x69B4` plus the `r2-0x6990` bias, and stored at
/// `+0x50`. The second trig result of `r2-0x6988` plus the `r2-0x698C` bias
/// becomes `+0x54`, and the `r2-0x69B0` word is copied to `+0x58`.
///
/// # Original
/// - Ghidra: `FUN_800bb010` at `0x800BB010` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb010_FUN_800bb010.c`
/// - observed: the two `FUN_800b2f10((double)...)` calls, the
///   `*(float *)(unaff_r2 + -0x6998 + param_2 * 4)` row select, the
///   `+0x50`/`+0x54` stores and `*(undefined4 *)(param_1 + 0x58) =
///   *(undefined4 *)(unaff_r2 + -0x69b0);`.
///
/// # Arguments
/// - `this`: node with the `+0x50..+0x58` motion fields.
/// - `side`: row selector, `0` or `1` (the caller passes a bool).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three stores per call.
///
/// # Safety
/// `this + 0x50..+0x58` must be writable.
///
/// # Confidence
/// medium - the stores and the row stride are literal; the two `f64` arguments
/// come from the `f1` registers, so the `f64` ABI is inferred.
pub unsafe fn d_iggy_wan_kusari_piece_set_collapse_speed(this: usize, side: u32) {
    let angle = call1_f64(W88_TRIG, read_f32(W88_F_69B4) as f64);
    let second = read_f32(W88_F_6988);
    let radius = read_f32(W88_F_RADIUS_TABLE + side as usize * 4);
    DIggyWanKusariPiece::at(this).set_speed_x(radius * (read_f32(W88_F_6990) as f64 + angle) as f32);
    let offset = call1_f64(W88_TRIG, second as f64);
    write_u32(this + DIggyWanKusariPiece::OFFSET_SPEED_Z, read_u32(W88_W_69B0));
    DIggyWanKusariPiece::at(this).set_speed_y((read_f32(W88_F_698C) as f64 + offset) as f32);
}

// ---------------------------------------------------------------------------
// 0x800BABB0
// ---------------------------------------------------------------------------

/// Builds the `wanwan_boss_iggy` model handle and its `magic_chainAB` animation
/// on an `0x84`-byte boss record.
///
/// # Original
/// - Ghidra: `FUN_800babb0` at `0x800BABB0` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800babb0_FUN_800babb0.c`
/// - observed: `FUN_800df180(*(int *)(unaff_r13 + -0x5648) + 4,
///   s_wanwan_boss_iggy_80315b44, s_g3d_wanwan_boss_iggy_brres_80315b28);`,
///   the `param_1[0x19]`-selected descriptor load, the
///   `FUN_8016a3a0(param_1 + 1, local_1c, param_2, 0x120, 1, 0)` binding, the
///   `s_magic_chainAB_80315b58` lookup and the four animation calls.
///
/// # Arguments
/// - `this`: boss record (`+0x04` model, `+0x10` animation, `+0x14` blend).
/// - `animation`: second argument of every model builder (the animation owner).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the archive handle at `+0x00`, the animation id at `+0x10` and runs
/// the `0x8016A3A0`/`0x80167420`/`0x80167800` chain plus two virtual calls.
///
/// # Safety
/// The archive manager must be live and `this+0x04..+0x1C` writable.
///
/// # Confidence
/// medium - every call and store is literal; the roles of `+0x10`/`+0x14` and
/// of the two descriptor slots are inferred from the call order.
pub unsafe fn d_iggy_wan_kusari_piece_create_mdl(this: usize, animation: u32) {
    let manager = read_u32(G_ARC_MANAGER) as usize;
    let archive = platform::call3(
        0x800D_F180,
        (manager + 4) as u32,
        W94_S_WANWAN_IGGY as u32,
        W94_S_G3D_WANWAN_IGGY as u32,
    );
    DIggyWanKusariPiece::at(this).set_archive(archive);

    let selector = ((DIggyWanKusariPiece::at(this).index().wrapping_add(1) * 4) & 4) as usize;
    let descriptor = read_u32(W94_T_IGGY_ANIM + selector);
    // observed: `bl 0x80239E30` looks the model up by that name in the
    // archive (`this`); its result, not the name, is handed on (`r1 + 0x14`,
    // and again at `r1 + 0x10` for the animation).
    let resource = platform::call2(0x8023_9E30, this as u32, descriptor);
    let mut model = crate::platform::GuestLocal::new( [resource]);
    platform::call6(
        0x8016_A3A0,
        DIggyWanKusariPiece::at(this).model_addr(),
        model.as_mut_ptr() as u32,
        animation,
        0x120,
        1,
        0,
    );

    let name = platform::call2(0x8023_A270, this as u32, W94_S_MAGIC_CHAIN_AB as u32);
    DIggyWanKusariPiece::at(this).set_chain_res(name);
    let mut animation_id = crate::platform::GuestLocal::new( [resource]);
    let mut animation_name = crate::platform::GuestLocal::new( [name]);
    platform::call6(
        0x8016_7420,
        DIggyWanKusariPiece::at(this).anim_addr(),
        animation_id.as_mut_ptr() as u32,
        animation_name.as_mut_ptr() as u32,
        animation,
        0,
        1,
    );
    let mut stored = crate::platform::GuestLocal::new( [DIggyWanKusariPiece::at(this).chain_res()]);
    platform::call5(
        0x8016_7800,
        DIggyWanKusariPiece::at(this).anim_addr(),
        DIggyWanKusariPiece::at(this).model_addr(),
        stored.as_mut_ptr() as u32,
        0,
        0,
    );
    call_vtable_slot2(this + 4, 0x18, DIggyWanKusariPiece::at(this).anim_addr());
    platform::call1(0x8006_4BD0, DIggyWanKusariPiece::at(this).model_addr());
}

// ---------------------------------------------------------------------------
// 0x800BACD0
// ---------------------------------------------------------------------------

/// Places the record's `+0x44..+0x60` transform into the model at `+0x04`.
///
/// Runs only while `+0x80` is zero. The position triple at `+0x44..+0x4C` and
/// the three `u16` rotation angles at `+0x5C..+0x60` are handed to
/// `0x80064AF0`, which builds a 3x4 matrix through `0x801C0BD0`; the three
/// angles are then re-applied by `0x8016EDD0`/`0x8016EEF0`/`0x8016ECB0`
/// (y, z, x, in that call order) before the matrix is bound to the model and a
/// uniform scale from `0x8042C6CC` is copied in.
///
/// # Original
/// - Ghidra: `FUN_800bacd0` at `0x800BACD0` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bacd0_FUN_800bacd0.c`
/// - observed: `if (*(int *)(param_1 + 0x80) == 0)`, the three `local_48..40`
///   float loads from `+0x44..+0x4C`, the three `local_5c..58` `u16` loads from
///   `+0x5C..+0x60`, `FUN_80064af0(&local_48,&local_5c,1)`,
///   `FUN_801c0bd0(...,auStack_38)`, the three rotation calls,
///   `FUN_8016a170(param_1 + 4,auStack_38)` and the repeated
///   `*(undefined4 *)(unaff_r2 + -0x69b4)` scale triple.
///
/// # Arguments
/// - `this`: record with the transform at `+0x44` and the model at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 0x34-byte matrix on the stack and binds it to the model.
///
/// # Safety
/// `this+0x04` must be a live model and `this+0x44..+0x60` readable.
///
/// # Confidence
/// high - the guard, all six field loads, the three rotation calls and the two
/// model calls are literal; only the axis order is inferred from the call
/// order.
pub unsafe fn d_iggy_wan_kusari_piece_calc_mdl(this: usize) {
    if (DIggyWanKusariPiece::at(this).fallen() as i32) != 0 {
        return;
    }
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = read_u32(this + DIggyWanKusariPiece::OFFSET_POS_X);
    point[1] = read_u32(this + DIggyWanKusariPiece::OFFSET_POS_Y);
    point[2] = read_u32(this + DIggyWanKusariPiece::OFFSET_POS_Z);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[0] = DIggyWanKusariPiece::at(this).angle_x() as u16;
    angles[1] = DIggyWanKusariPiece::at(this).angle_y() as u16;
    angles[2] = DIggyWanKusariPiece::at(this).angle_z() as u16;

    platform::call3(
        0x8006_4AF0,
        point.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    w94_call_f64x3_u32(
        0x801C_0BD0,
        f32::from_bits(point[0]) as f64,
        f32::from_bits(point[1]) as f64,
        f32::from_bits(point[2]) as f64,
        matrix.as_mut_ptr() as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [angles[1]]);
    platform::call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);
    *angle = [angles[2]];
    platform::call2(0x8016_EEF0, matrix.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);
    *angle = [angles[0]];
    platform::call2(0x8016_ECB0, matrix.as_mut_ptr() as u32, angle.as_mut_ptr() as u32);

    platform::call2(0x8016_A170, DIggyWanKusariPiece::at(this).model_addr(), matrix.as_mut_ptr() as u32);
    let scale = read_u32(W94_F_UNIFORM_SCALE);
    let mut uniform = crate::platform::GuestLocal::new( [scale, scale, scale]);
    platform::call2(
        0x8016_A150,
        DIggyWanKusariPiece::at(this).model_addr(),
        uniform.as_mut_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800BAE50
// ---------------------------------------------------------------------------

/// Ticks one lift node through its `+0x14` interface.
///
/// # Original
/// - Ghidra: `FUN_800bae50` at `0x800BAE50` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bae50_FUN_800bae50.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x14) + 0x14))();` with the
///   "Treating indirect jump as call" note.
///
/// # Arguments
/// - `this`: lift node whose `+0x14` word is the interface.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever slot `+0x14` does.
///
/// # Safety
/// `this + 0x14` must point at a live interface with a callable `+0x14` slot.
///
/// # Confidence
/// medium - the slot is literal; the one-argument arity is proven by
/// `0x800BA2E0`, which calls `FUN_800bae50(iVar2)` for every list node.
pub unsafe fn d_iggy_wan_kusari_piece_calc_for_demo(this: usize) {
    let interface = DIggyWanKusariPiece::at(this).unk_14_u32() as usize;
    // observed: `lwzu r12,0x14(r3)`: r3 = this + 0x14 at the `bctr`.
    platform::call1(RecDIggyWanKusariPieceCalcForDemoInterface::at(interface).unk_14() as usize, DIggyWanKusariPiece::at(this).anim_addr());
}

// ---------------------------------------------------------------------------
// 0x800BAE60
// ---------------------------------------------------------------------------

/// Rebuilds a lift node's heading, midpoint and its three derived words.
///
/// The `x`/`z` gap between the node's start (`+0x68..+0x70`) and end
/// (`+0x74..+0x7C`) is squared; when it exceeds `r2-0x69B0` the square root is
/// recovered through the reciprocal-square-root helper. The two angle slots
/// `+0x5C`/`+0x5E` and the midpoint at `+0x44`/`+0x48` are then written, plus
/// the raw `r2-0x69A8` word at `+0x4C`.
///
/// # Original
/// - Ghidra: `FUN_800bae60` at `0x800BAE60` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bae60_FUN_800bae60.c`
/// - observed: `uVar6 = FUN_801611c0();`, `*(undefined2 *)(param_1 + 0x5e) =
///   uVar6;`, `dVar8 = fVar4 * fVar4 + fVar5 * fVar5;` with the
///   `r2-0x69b0` guard and `FUN_80237ba0(dVar8)`,
///   `uVar6 = FUN_801611c0(-(double)(fVar1 - fVar2),dVar7);`, the three
///   `fVar1 * (a + b)` stores and `*(undefined4 *)(param_1 + 0x4c) = uVar3;`.
///
/// # Arguments
/// - `this`: lift node; `+0x68..+0x7C` are the two endpoints.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x44`, `+0x48`, `+0x4C`, `+0x5C`, `+0x5E` and `+0x60`.
///
/// # Safety
/// `this + 0x44..+0x7C` must be readable/writable.
///
/// # Confidence
/// medium - the arithmetic and stores are literal; the first `0x801611C0`
/// call is printed without arguments, so its result is taken from `r3` the way
/// [`d_hana_body_base_calc_pos_angle`] already does for the same helper.
pub unsafe fn d_iggy_wan_kusari_piece_calc_pos_angle(this: usize) {
    let dz = DIggyWanKusariPiece::at(this).end_z() - DIggyWanKusariPiece::at(this).start_z();
    let end_y = DIggyWanKusariPiece::at(this).end_y();
    let dx = DIggyWanKusariPiece::at(this).end_x() - DIggyWanKusariPiece::at(this).start_x();
    let start_y = DIggyWanKusariPiece::at(this).start_y();
    // observed: f1 = dx (`+0x74 - +0x68`), f2 = dz (`+0x7C - +0x70`).
    let angle = crate::platform::guest_fn!(W100_ANGLE_CONV, fn(f32, f32) -> u32);
    let heading = angle(dx, dz) as u16;
    DIggyWanKusariPiece::at(this).set_angle_y(heading as i16);
    let square = dz * dz + dx * dx;
    let mut length = read_f32(W88_W_69B0);
    if !(square <= length) {
        let inverse = call1_f64(W100_RSQRT, square as f64) as f32;
        length = square * inverse;
    }
    let bearing = call2_f64_i16(W100_ANGLE_CONV, -(end_y - start_y) as f64, length as f64);
    let scale = read_f32(SDA2_BASE - 0x69AC);
    let tail = read_u32(SDA2_BASE - 0x69A8);
    DIggyWanKusariPiece::at(this).set_angle_x(bearing as i16);
    DIggyWanKusariPiece::at(this).set_angle_z(0);
    DIggyWanKusariPiece::at(this).set_pos_x(
        scale * (DIggyWanKusariPiece::at(this).start_x() + DIggyWanKusariPiece::at(this).end_x()),
    );
    DIggyWanKusariPiece::at(this).set_pos_y(
        scale * (DIggyWanKusariPiece::at(this).start_y() + DIggyWanKusariPiece::at(this).end_y()),
    );
    write_u32(this + DIggyWanKusariPiece::OFFSET_POS_Z, tail);
}
