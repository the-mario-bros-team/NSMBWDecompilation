//! `dWmPyCam1_c`: player-following camera mode 1, 5 functions.
//!
//! Start at [`get_scene_phase_id_80c525a0`] (its first function). The fields are typed by the
//! [`DWmPyCam1`] view of guest memory (`layouts/worldmap/dWmPyCam1_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::RecBuildPositionFromOffsetsA;
use crate::game::layouts::RecBuildPositionFromOffsetsB;
use crate::game::layouts::RecBuildPositionFromOffsetsC;
use crate::game::layouts::RecBuildPositionFromOffsetsSource;
use crate::game::layouts::RecMoveActorAlongXFrom;
use crate::game::layouts::RecMoveActorAlongXTo;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DWmPyCam1, DWmPyCamBase, DaWmPlayer, WmPyCamBaseUnk4};


/// Returns the scenario-dependent boss phase id.
///
/// The global object at `0x8042A1A0` holds the mode word at `+0x240`. Mode `4`
/// returns `6` unless the staging word at `0x80C6C81C` is zero; mode `5`
/// returns `1` unless the word is one; every other mode returns `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c525a0`, address `0x80C525A0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c525a0_FUN_80c525a0.c`.
///
/// # Returns
/// `0`, `1` or `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The global at `0x8042A1A0` must point to a readable object.
///
/// # Confidence
/// medium - the phase ids and comparisons are exact; the meaning of the staging
/// byte is inferred.
pub unsafe fn get_scene_phase_id_80c525a0() -> u32 {
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(global);
    let mode = (wm_player.unk_240() as i32);
    let staging = platform::read_u32(crate::platform::rel(0x80C6_C81C));

    if mode == 4 {
        if staging != 0 {
            return 0;
        }
    } else if mode == 5 && staging != 1 {
        return 1;
    }
    6
}

/// Moves the actor along X against the target and updates the contact vector.
///
/// The function copies the two points to `+0x128..+0x13C`, asks the class slot
/// `+0x24` whether the points are acceptable, and, when they are, builds the
/// `+0xD0..+0xD8` contact vector, its length at `+0xF4`, and accumulates it
/// into `+0x10C..+0x114`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52730`, address `0x80C52730`, size 628 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52730_FUN_80c52730.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the side test is skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, possible feedback writes to
/// `+0x10C..+0x114`, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats and the class vtable at `+4` must be
/// valid.
///
/// # Confidence
/// medium - the branch tree and every arithmetic step are literal; the GQR
/// staging in the export is a spill of single-precision stores.
pub unsafe fn move_actor_along_x_80c52730(actor: usize, enabled: i32, from: usize, to: usize) {
    let cam = DWmPyCam1::at(actor);
    let cam_base = DWmPyCamBase::at(actor);
    cam.set_unk_128(platform::read_u32(from));
    cam.set_unk_12c(RecMoveActorAlongXFrom::at(from).unk_4());
    cam.set_unk_130(RecMoveActorAlongXFrom::at(from).unk_8());
    cam.set_unk_134(platform::read_u32(to));
    cam.set_unk_138(RecMoveActorAlongXTo::at(to).unk_4());
    cam.set_unk_13c(RecMoveActorAlongXTo::at(to).unk_8());

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let from_x = platform::read_f32(from);
    if enabled == 0 || from_x == platform::read_f32(to) {
        if enabled != 0 {
            cam.set_unk_10c(f32::from_bits(platform::read_u32(0x8037_7DC8)));
            cam.set_unk_110(f32::from_bits(platform::read_u32(0x8037_7DCC)));
            cam.set_unk_114(f32::from_bits(platform::read_u32(0x8037_7DD0)));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        if (mode != 0 || !(from_x > cam_base.unk_24()))
            && (mode != 1 || !(from_x < cam_base.unk_24()))
        {
            let vtable = cam_base.unk_4() as usize;
    let vtable_obj = WmPyCamBaseUnk4::at(vtable);
            let function = vtable_obj.unk_24() as usize;
            let accepted =
                platform::call3(function, actor as u32, from as u32, to as u32) as u8;
            cam.set_unk_140(accepted);

            if accepted != 0 {
                // The six contact components reset before the new vector.
                cam_base.set_unk_c4(zero);
                cam_base.set_unk_c8(zero);
                cam_base.set_unk_cc(zero);
                cam_base.camera_move_2().set_unk_c(zero);
                cam_base.camera_move_2().set_unk_10(zero);
                cam_base.camera_move_2().set_unk_14(zero);

                let mut dx;
                let mut dy;
                if platform::call1(D_WM_LIB_CHECK_ON_CENTER_LINE_X, from as u32) == 0 {
                    let mut edge = cam.unk_3c();
                    if edge <= from_x {
                        edge = cam_base.unk_24();
                    }
                    dy = RecMoveActorAlongXFrom::at(from).unk_4_f32() - cam_base.unk_28();
                    dx = from_x - edge;
                } else {
                    dy = zero;
                    dx = zero;
                }

                let dz = zero - cam_base.camera_move_2().unk_14();
                cam_base.camera_move_2().set_unk_0(dx);
                let dy_delta = dy - cam_base.camera_move_2().unk_10();
                let dx_delta = dx - cam_base.camera_move_2().unk_c();
                cam_base.camera_move_2().set_unk_4(dy);
                cam_base.camera_move_2().set_unk_8(zero);
                cam_base.camera_move_2().set_unk_28(1);

                let mut delta = crate::platform::GuestLocal::at_frame(8, [dx_delta, dy_delta, dz]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);
                let z_total = cam.unk_114() + zero;

                cam_base.camera_move_2().set_unk_24(length);
                cam.set_unk_10c(cam.unk_10c() + dx);
                cam.set_unk_110(cam.unk_110() + dy);
                cam.set_unk_114(z_total);
            }
        }
    } else {
        cam.set_unk_10c(f32::from_bits(platform::read_u32(0x8037_7DC8)));
        cam.set_unk_110(f32::from_bits(platform::read_u32(0x8037_7DCC)));
        cam.set_unk_114(f32::from_bits(platform::read_u32(0x8037_7DD0)));
    }
}

/// Builds a position from the source block and the three offset points.
///
/// The X/Z words come from `source + 0x24`/`+0x2C`; the Y is
/// `a.y + (c.y - b.y)`. When `blend` is zero the point is first rebuilt by
/// [`rebuild_point_y_offset_80c566f0`] and the Z is re-read from `a + 8`. The final Z always adds
/// `c.z - b.z`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c536f0`, address `0x80C536F0`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c536f0_FUN_80c536f0.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the `+0x24..+0x2C` position.
/// * `blend` - zero selects the [`rebuild_point_y_offset_80c566f0`] rebuild.
/// * `a`, `b`, `c` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// All five pointers must address three readable/writable floats.
///
/// # Confidence
/// medium - the stores and the branch are literal; the vectors are passed as
/// raw word copies exactly as the export prints them.
pub unsafe fn build_position_from_offsets_80c536f0(
    out: usize,
    source: usize,
    blend: i32,
    a: usize,
    b: usize,
    c: usize,
) {
    platform::write_u32(out, RecBuildPositionFromOffsetsSource::at(source).unk_24());
    platform::write_u32(out + 4, RecBuildPositionFromOffsetsSource::at(source).unk_28());
    platform::write_u32(out + 8, RecBuildPositionFromOffsetsSource::at(source).unk_2c());
    platform::write_u32(out + 8, RecBuildPositionFromOffsetsA::at(a).unk_8());

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        rebuild_point_y_offset_80c566f0(local.as_mut_ptr() as usize, source, a, b, c);
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out + 8, RecBuildPositionFromOffsetsA::at(a).unk_8());
    }

    platform::write_f32(
        out + 8,
        platform::read_f32(out + 8)
            + (RecBuildPositionFromOffsetsC::at(c).unk_8() - RecBuildPositionFromOffsetsB::at(b).unk_8()),
    );
}

/// Integrates the local position and the two global accumulators.
///
/// The X/Y fields at `+0x24`/`+0x28` advance by the constant at `0x80C592B8`;
/// the Z field at `+0x2C` advances by the difference of the scene object's
/// fields at `+0xB4` and `+0xC0`, where the scene pointer is read from
/// `0x8042A1A0`. The same deltas are added to the globals at
/// `0x80C71170..0x80C71178`. A nonzero `update` dispatches vtable slot
/// `+0x4C` on the `+4` sub-object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c52670`, address `0x80C52670`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c52670_FUN_80c52670.c`.
///
/// # Arguments
/// * `this` - object with the `+0x24..+0x2C` position.
/// * `update` - nonzero to dispatch the `+0x4C` slot.
///
/// # Side effects
/// Six float accumulations and one optional virtual call.
///
/// # Safety
/// `this` and the three globals must be writable; the vtable at `+4` must be
/// valid when `update` is nonzero.
///
/// # Confidence
/// medium - every offset and store is literal; the receiver of the argument-less
/// virtual call is supplied as `this` from the vtable-at-`+4` shape.
pub unsafe fn integrate_local_position_80c52670(this: usize, update: i32) {
    let cam_base = DWmPyCamBase::at(this);
    let step = platform::read_f32(crate::platform::rel(0x80C5_92B8));
    let scene = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(scene);
    let body = DBaseActor::at(scene);
    let z_step = demo.unk_b4() - body.prev_pos().z();

    cam_base.set_unk_24(cam_base.unk_24() + step);
    cam_base.set_unk_28(cam_base.unk_28() + step);
    cam_base.set_unk_2c(cam_base.unk_2c() + z_step);
    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + step);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + z_step);

    if update != 0 {
        vcall1(this + 4, 0x4C, this as u32);
    }
}

/// Destroys an object through [`destroy_player_camera_arrays_80c55f30`], then releases it if asked.
///
/// Same shape as [`destroy_object_80c53800`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c51ec0`, address `0x80C51EC0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c51ec0_FUN_80c51ec0.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c53800`] after relocation.
pub unsafe fn destroy_object_80c51ec0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || destroy_player_camera_arrays_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}
