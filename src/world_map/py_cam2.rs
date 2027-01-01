//! `dWmPyCam2_c`: player-following camera mode 2, 10 functions.
//!
//! Start at [`update_player_camera_80c53c60`] (its first function). The fields are typed by the
//! [`DWmPyCam2`] view of guest memory (`layouts/worldmap/dWmPyCam2_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::RecBuildInterpolatedPositionSource;
use crate::game::layouts::RecClampPointZBounds;
use crate::game::layouts::RecClampPointZPoint;
use crate::game::layouts::RecCopyTravelSegmentFrom;
use crate::game::layouts::RecCopyTravelSegmentTo;
use crate::game::layouts::RecResolveSegmentHitDirection;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DWmPyCam2, DWmPyCamBase, DaWmPlayer, SceneA18C, WmPyCamBaseUnk4};


/// Per-frame update for the `0x80C53C60` effect body.
///
/// If the global object's `+0xB4` lies between this object's `+0x68` and
/// `+0x5C` bounds, the delta against the global `+0xC0` is added to `+0x2C`.
/// The body then calls two virtual slots (`+0x80`, then `+0x54` with the first
/// result), steps the interval object at `+0x7C`, integrates the three
/// velocities `+0x94/+0x98/+0x9C` into `+0x24/+0x28/+0x2C`, updates the `+0x74`
/// flag word through `0x80C56240`, and copies the integrated position to
/// `+0x0C/+0x10/+0x14`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53c60`, address `0x80C53C60`, size 356 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53c60_FUN_80c53c60.c`.
///
/// # Arguments
/// * `this` - effect/interval object; its own vtable pointer lives at `+0x04`.
///
/// # Side effects
/// The global `0x8042A1A0` object is read, never written. Two virtual calls,
/// one interval step and five position stores.
///
/// # Safety
/// The global object and the `+0x04` vtable must be live.
///
/// # Confidence
/// medium - the virtual slots and interval helper are exact, but the roles of
/// the global object and of `0x80C56240` are inferred from the field layout.
pub unsafe fn update_player_camera_80c53c60(this: usize) {
    let cam = DWmPyCam2::at(this);
    let cam_base = DWmPyCamBase::at(this);
    let global = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(global);
    let body = DBaseActor::at(global);
    let sample = demo.unk_b4();
    let inside = cam.unk_68() <= sample
        && sample <= cam.unk_5c();
    if inside {
        let delta = sample - body.prev_pos().z();
        cam_base.set_unk_2c(cam_base.unk_2c() + delta);
    }

    let handle = vcall1(this + 0x04, 0x80, this as u32);
    vcall2(this + 0x04, 0x54, this as u32, handle);
    platform::in_frame(crate::platform::rel(0x80C5_09B0u32), || compute_camera_velocity_80c509b0(this + 0x7C));

    cam_base.set_unk_24(cam_base.unk_24() + cam_base.camera_move().unk_18());
    cam_base.set_unk_28(cam_base.unk_28() + cam_base.camera_move().unk_1c());
    cam_base.set_unk_2c(cam_base.unk_2c() + cam_base.camera_move().unk_20());

    platform::call3(
        crate::platform::rel(0x80C5_6240),
        this as u32,
        1,
        cam_base.camera_move().unk_28() as u32,
    );

    cam_base.set_unk_c(cam_base.unk_24());
    cam_base.set_unk_10(cam_base.unk_28());
    cam_base.set_unk_14(cam_base.unk_2c());
}

/// Resolves a hit between the segment at `+0x128`/`+0x134` and the world.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c543b0`, address `0x80C543B0`, size 244 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c543b0_FUN_80c543b0.c`.
///
/// # Arguments
/// * `magnitude` - signed impulse magnitude; its absolute value is stored.
/// * `actor` - object with the embedded collider at `+4` and the two segment
///   endpoints `+0x128`/`+0x134`.
/// * `direction` - three-word vector copied to `+0x11C/+0x120/+0x124`.
///
/// # Side effects
/// Sets flag bit `8` through `0x80C56240`, calls collider slot `+0x24`,
/// writes the result byte `+0x140`, and on a hit stores the magnitude at
/// `+0x118`, the direction, the relative offset `+0xB8..+0xC0`, and clears
/// `+0x285/+0x286`.
///
/// # Safety
/// The collider vtable and the two endpoints must be initialized.
///
/// # Confidence
/// high - the collider call and all stores are literal.
pub unsafe fn resolve_segment_hit_80c543b0(magnitude: f64, actor: usize, direction: usize) {
    let cam = DWmPyCam2::at(actor);
    let cam_base = DWmPyCamBase::at(actor);
    if cam_base.unk_78() & 8 != 0 {
        platform::call3(crate::platform::rel(0x80C5_6240), actor as u32, 8, 1);
    }

    let hit = vcall3(
        actor + 4,
        0x24,
        actor as u32,
        (actor + 0x128) as u32,
        (actor + 0x134) as u32,
    );
    cam.set_unk_140(hit as u8);

    if hit as u8 != 0 {
        cam_base.set_unk_118(magnitude.abs() as f32);
        cam_base.set_unk_11c(f32::from_bits(platform::read_u32(direction)));
        cam_base.set_unk_120(f32::from_bits(RecResolveSegmentHitDirection::at(direction).unk_4()));
        cam_base.set_unk_124(f32::from_bits(RecResolveSegmentHitDirection::at(direction).unk_8()));
        cam_base.set_unk_b8(cam.unk_134() - cam_base.unk_c());
        cam_base.set_unk_bc(cam.unk_138() - cam_base.unk_10());
        cam_base.set_unk_c0(cam.unk_13c() - cam_base.unk_14());
        cam.set_unk_286(0);
        cam.set_unk_285(0);
    }
}

/// Runs the scene phase transition and publishes the flash block.
///
/// The function copies the player position into `+0x3C/+0x48`, copies it into
/// `+0x54/+0x60`, sets the staging byte `0x80C6C81C` to `4`, and selects one of
/// the phases `0`/`2`/`3`/`4` from the three scene tables. The fallback is
/// phase `5`, which either announces a discard through `0x8079A350` or snaps
/// the actor back to its base position. Staging `5`/`6` is chosen when the
/// `+0x60` scene word is already set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53860`, address `0x80C53860`, size 1024 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53860_FUN_80c53860.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r27,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Many `f32` position copies, the staging word, `0x80C71158..0x80C71178`
/// zeroes, the `+0x6C/+0x78` class slots, and a final
/// [`init_camera_move_params_80c508f0`] call on `+0x7C`.
///
/// # Safety
/// The manager, the scene tables and the actor must be live.
///
/// # Confidence
/// medium - the nested discovery chain and all constants are literal; the
/// scene tables' row meaning is inferred from their masks.
pub unsafe fn select_camera_view_by_link_nodes_80c53860(actor: usize) {
    let cam = DWmPyCam2::at(actor);
    let cam_base = DWmPyCamBase::at(actor);
    let manager = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(manager);
    let row = world_scene.unk_338c() as isize;
    let scene = (manager as isize + row * 0xBF8 + 0x1A0) as usize;
    let stage = (manager as isize + row * 0x16518 + 0x3394) as usize;
    let other = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(other);

    platform::call2(0x800F_1040, scene as u32, (actor + 0x3C) as u32);
    platform::call2(0x800F_1160, scene as u32, (actor + 0x48) as u32);

    let raised_y = cam.unk_44() + 130.0; // 0x80C592D8
    let dropped_z = cam.unk_50() + -100.0; // 0x80C592DC

    cam.set_unk_54(cam.unk_3c());
    cam.set_unk_58(cam.unk_40());
    cam.set_unk_5c(raised_y);
    cam.set_unk_60(cam.unk_48());
    cam.set_unk_64(cam.unk_4c());
    cam.set_unk_68(dropped_z);
    cam_base.set_unk_24(f32::from_bits(cam.unk_3c()));
    cam_base.set_unk_28(f32::from_bits(cam.unk_40()));
    cam_base.set_unk_2c(cam.unk_44());

    platform::write_u32(crate::platform::rel(0x80C6_C81C), 4);

    if platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0x60) == 0 {
        let slot = wm_player.unk_22c();
        let mut phase = 5i32;

        if platform::call3(0x800F_57A0, stage as u32, slot, 4) != 0
            && (platform::call2(D_WM_MAP_MODEL_CHECK_LINK_NODE, scene as u32, 0) != 0
                || platform::call2(D_WM_MAP_MODEL_CHECK_LINK_NODE, scene as u32, 1) != 0)
        {
            phase = 0;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 8) != 0
            && platform::call2(D_WM_MAP_MODEL_CHECK_LINK_NODE, scene as u32, 2) != 0
        {
            phase = 2;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x10) != 0
            && platform::call2(D_WM_MAP_MODEL_CHECK_LINK_NODE, scene as u32, 3) != 0
        {
            phase = 3;
        } else if platform::call3(0x800F_57A0, stage as u32, slot, 0x20) != 0
            && platform::call2(D_WM_MAP_MODEL_CHECK_LINK_NODE, scene as u32, 4) != 0
        {
            phase = 4;
        }

        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        if phase != 5 {
            platform::call3(
                0x800F_10D0,
                scene as u32,
                phase as u32,
                point.as_mut_ptr() as u32,
            );
            cam_base.set_unk_24(point[0]);
            cam_base.set_unk_28(point[1]);
            cam_base.set_unk_2c(point[2]);

            let vtable = cam_base.unk_4() as usize;
            let vtable_obj = WmPyCamBaseUnk4::at(vtable);
            let function = vtable_obj.unk_6c() as usize;
            platform::call1(function, actor as u32);
        }

        if platform::call1(crate::platform::rel(0x8079_A350), other as u32) == 0 {
            if phase == 5 {
                if platform::call2(crate::platform::rel(0x8079_A4B0), other as u32, slot) == 0 {
                    let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
                    let vtable = cam_base.unk_4() as usize;
                    let vtable_obj2 = WmPyCamBaseUnk4::at(vtable);
                    let function = vtable_obj2.unk_78() as usize;
                    platform::call2(
                        function,
                        fallback.as_mut_ptr() as u32,
                        actor as u32,
                    );
                    cam_base.set_unk_24(fallback[0]);
                    cam_base.set_unk_28(fallback[1]);
                    cam_base.set_unk_2c(fallback[2]);
                } else {
                    cam_base.set_unk_24(f32::from_bits(cam.unk_3c()));
                    cam_base.set_unk_28(f32::from_bits(cam.unk_40()));
                    cam_base.set_unk_2c(cam.unk_44());
                }
            }
        } else {
            let zero = platform::read_u32(crate::platform::rel(0x80C5_92B8));
            platform::write_u32(crate::platform::rel(0x80C7_1158), zero);
            platform::write_u32(crate::platform::rel(0x80C7_115C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1160), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1164), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1168), zero);
            platform::write_u32(crate::platform::rel(0x80C7_116C), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1170), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1174), zero);
            platform::write_u32(crate::platform::rel(0x80C7_1178), zero);
            platform::write_u32(crate::platform::rel(0x80C6_C81C), 5);
        }
    } else {
        let mut fallback = crate::platform::GuestLocal::new( [0f32; 3]);
        let vtable = cam_base.unk_4() as usize;
        let vtable_obj3 = WmPyCamBaseUnk4::at(vtable);
        let function = vtable_obj3.unk_78() as usize;
        platform::call2(function, fallback.as_mut_ptr() as u32, actor as u32);
        cam_base.set_unk_24(fallback[0]);
        cam_base.set_unk_28(fallback[1]);
        cam_base.set_unk_2c(fallback[2]);
        platform::write_u32(crate::platform::rel(0x80C6_C81C), 6);
    }

    init_camera_move_params_80c508f0(0.2, 15.0, 1.0, 0.05, actor + 0x7C);
}

/// Moves the actor by the manager's velocity and notifies the owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53f90`, address `0x80C53F90`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53f90_FUN_80c53f90.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24..+0x2C`.
/// * `notify` - non-zero runs the `+4` vtable slot `+0x4C`.
///
/// # Side effects
/// Adds the manager `+0xAC - +0xB8` delta to the actor X and the three
/// `0x80C71170..0x80C71178` accumulators.
///
/// # Safety
/// The manager at `0x8042A1A0` and the actor vtable must be live.
///
/// # Confidence
/// high - the only non-zero delta and all five writes are literal.
pub unsafe fn move_by_manager_velocity_80c53f90(actor: usize, notify: i32) {
    let cam_base = DWmPyCamBase::at(actor);
    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // 0.0
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(manager);
    let body = DBaseActor::at(manager);
    let delta_x = demo.unk_ac() - body.prev_pos().x();

    let y = cam_base.unk_28() + zero;
    let z = cam_base.unk_2c() + zero;

    cam_base.set_unk_24(cam_base.unk_24() + delta_x);
    cam_base.set_unk_28(y);
    cam_base.set_unk_2c(z);

    platform::write_f32(crate::platform::rel(0x80C7_1170), platform::read_f32(crate::platform::rel(0x80C7_1170)) + delta_x);
    platform::write_f32(crate::platform::rel(0x80C7_1174), platform::read_f32(crate::platform::rel(0x80C7_1174)) + zero);
    platform::write_f32(crate::platform::rel(0x80C7_1178), platform::read_f32(crate::platform::rel(0x80C7_1178)) + zero);

    if notify != 0 {
        let vtable = cam_base.unk_4() as usize;
    let vtable_obj = WmPyCamBaseUnk4::at(vtable);
        let function = vtable_obj.unk_4c() as usize;
        platform::call1(function, actor as u32);
    }
}

/// Builds an interpolated position and applies the source offset.
///
/// The function copies `source + 0x24..0x2C` into `out`, replaces the X with
/// `x`, and, when `blend` is zero, rebuilds the point through
/// [`rebuild_point_y_offset_80c566f0`]. The final X is then shifted by `end_x - start_x`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c55220`, address `0x80C55220`, size 192 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c55220_FUN_80c55220.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `source` - actor with the base position `+0x24..+0x2C`.
/// * `blend` - zero selects the [`rebuild_point_y_offset_80c566f0`] rebuild path.
/// * `base`, `start`, `end` - pointers to the three input points.
///
/// # Side effects
/// Writes three floats through `out` and calls [`rebuild_point_y_offset_80c566f0`] on the blend
/// path.
///
/// # Safety
/// All four pointers must address three readable floats and `out` must be
/// writable.
///
/// # Confidence
/// medium - the call order and the final offset are literal; the helper is
/// now [`rebuild_point_y_offset_80c566f0`].
pub unsafe fn build_interpolated_position_80c55220(
    out: usize,
    source: usize,
    blend: i32,
    base: usize,
    start: usize,
    end: usize,
) {
    platform::write_u32(out, RecBuildInterpolatedPositionSource::at(source).unk_24());
    platform::write_u32(out + 4, RecBuildInterpolatedPositionSource::at(source).unk_28());
    platform::write_u32(out + 8, RecBuildInterpolatedPositionSource::at(source).unk_2c());
    platform::write_u32(out, platform::read_u32(base));

    if blend == 0 {
        let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
        rebuild_point_y_offset_80c566f0(
            local.as_mut_ptr() as usize,
            source,
            base,
            start,
            end,
        );
        platform::write_f32(out, local[0]);
        platform::write_f32(out + 4, local[1]);
        platform::write_f32(out + 8, local[2]);
        platform::write_u32(out, platform::read_u32(base));
    }

    platform::write_f32(
        out,
        platform::read_f32(out) + (platform::read_f32(end) - platform::read_f32(start)),
    );
}

/// Returns the phase id selected by the current scene mode.
///
/// Mode `2` selects phase `4` unless the staging word is already `4`; mode `3`
/// selects phase `5` unless the staging word is already `5`; every other case
/// selects phase `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53ec0`, address `0x80C53EC0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53ec0_FUN_80c53ec0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `4`, `5` or `6`.
///
/// # Side effects
/// Reads the manager at `0x8042A1A0` and the staging word at `0x80C6C81C`.
///
/// # Safety
/// The manager pointer must be live.
///
/// # Confidence
/// high - the mode tests and the three results are literal.
pub unsafe fn get_scene_phase_id_80c53ec0() -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let mode = (wm_player.unk_240() as i32);
    if mode == 2 {
        if platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 4 {
            return 4;
        }
    } else if mode == 3 && platform::read_u32(crate::platform::rel(0x80C6_C81C)) != 5 {
        return 5;
    }
    6
}

/// Constructs the `owner == 2` effect object.
///
/// Runs the shared initializer [`init_player_camera_base_80c55db0`] with owner `2`, then replaces the
/// sub-object vtable at `+0x04` with `0x80C6C650`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c537c0`, address `0x80C537C0`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c537c0_FUN_80c537c0.c`.
///
/// # Arguments
/// * `this` - object to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole initializer block and the vtable at `+0x04`.
///
/// # Safety
/// `this` must cover every field written by [`init_player_camera_base_80c55db0`].
///
/// # Confidence
/// high - the owner constant and the vtable word are literal.
pub unsafe fn construct_owner2_player_camera_80c537c0(this: usize) -> usize {
    let cam_base = DWmPyCamBase::at(this);
    platform::in_frame(crate::platform::rel(0x80C5_5DB0u32), || init_player_camera_base_80c55db0(this, 2));
    cam_base.set_unk_4(crate::platform::rel(0x80C6_C650));
    this
}

/// Destroys an object through [`destroy_player_camera_arrays_80c55f30`], then releases it if asked.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53800`, address `0x80C53800`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53800_FUN_80c53800.c`.
///
/// # Arguments
/// * `this` - object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls [`destroy_player_camera_arrays_80c55f30`]`(this, 0)` and, when `free_it > 0`, `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn destroy_object_80c53800(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C5_5F30u32), || destroy_player_camera_arrays_80c55f30(this, 0));
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Copies a three-float point and clamps its Z between two bounds.
///
/// The point is copied verbatim first. When the upper bound at `+0x44` is
/// below the copied Z, Z is replaced by that bound; when the lower bound at
/// `+0x50` is above Z, Z is replaced by the lower bound.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c53e80`, address `0x80C53E80`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c53e80_FUN_80c53e80.c`.
///
/// # Arguments
/// * `out` - pointer to the three-float destination.
/// * `bounds` - object with the upper bound at `+0x44` and lower at `+0x50`.
/// * `point` - pointer to the three-float source.
///
/// # Side effects
/// Three stores, plus at most two Z corrections.
///
/// # Safety
/// `point + 12` and `bounds + 0x54` must be readable, `out + 12` writable.
///
/// # Confidence
/// high - the copy, both comparisons and both clamp stores are literal; the
/// export's `(float)` cast on the Z word is the `lfs` at `0x80C53E80`.
pub unsafe fn clamp_point_z_80c53e80(out: usize, bounds: usize, point: usize) {
    let z = RecClampPointZPoint::at(point).unk_8();
    let y = RecClampPointZPoint::at(point).unk_4();
    let x = platform::read_f32(point);
    platform::write_f32(out, x);
    platform::write_f32(out + 4, y);
    platform::write_f32(out + 8, z);

    let upper = RecClampPointZBounds::at(bounds).unk_44();
    if upper < z {
        platform::write_f32(out + 8, upper);
    }
    let lower = RecClampPointZBounds::at(bounds).unk_50();
    if lower <= platform::read_f32(out + 8) {
        return;
    }
    platform::write_f32(out + 8, lower);
}

/// Copies a travel segment and updates the contact vector.
///
/// The function copies the two points into `+0x128..+0x13C`. When `enabled` is
/// zero or the two Z coordinates match, it optionally clears
/// `+0x10C..+0x114`, gates on the staging word `0x80C6C81C` (`5`/`4` against
/// the limit `+0x2C`), and asks the class slot `+0x24` whether the points are
/// acceptable. When they are, it builds the `+0xD0..+0xD8` contact vector, its
/// length at `+0xF4` through `0x801C14C0`, and accumulates it into
/// `+0x10C..+0x114`. If `0x800FA1D0` rejects the point, the vertical/horizontal
/// deltas fall back to the actor's `+0x44`/`+0x2C`/`+0x28` limits. When the two
/// points differ the X component of the contact vector is zero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c54050`, address `0x80C54050`, size 864 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c54050_FUN_80c54050.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0x24` and the contact accumulator
///   `+0x10C`.
/// * `enabled` - when zero the Z equality and reset tests are skipped.
/// * `from` - first point (`x`, `y`, `z`).
/// * `to` - second point (`x`, `y`, `z`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six copies into `+0x128..+0x13C`, the contact vector and length writes,
/// possible accumulator updates, and the class slot `+0x24` call.
///
/// # Safety
/// Both points must hold three floats, the class vtable at `+4` must be valid,
/// and `0x800FA1D0`/`0x801C14C0` must accept the values.
///
/// # Confidence
/// medium - the branch tree, every arithmetic step and both mode constants are
/// literal; the export's GQR staging is paired-single register noise, the roles
/// of `0x800FA1D0` and the class check are inferred, and the sibling
/// [`move_actor_along_x_80c52730`] shows the same contact shape with different offsets.
pub unsafe fn move_camera_along_z_80c54050(actor: usize, enabled: i32, from: usize, to: usize) {
    let cam = DWmPyCam2::at(actor);
    let cam_base = DWmPyCamBase::at(actor);
    cam.set_unk_128(platform::read_u32(from));
    cam.set_unk_12c(RecCopyTravelSegmentFrom::at(from).unk_4());
    cam.set_unk_130(RecCopyTravelSegmentFrom::at(from).unk_8());
    cam.set_unk_134(f32::from_bits(platform::read_u32(to)));
    cam.set_unk_138(f32::from_bits(RecCopyTravelSegmentTo::at(to).unk_4()));
    cam.set_unk_13c(f32::from_bits(RecCopyTravelSegmentTo::at(to).unk_8()));

    let zero = platform::read_f32(crate::platform::rel(0x80C5_92B8)); // observed: 0.0
    let from_x = platform::read_f32(from);
    let from_z = RecCopyTravelSegmentFrom::at(from).unk_8_f32();

    if enabled == 0 || from_z == RecCopyTravelSegmentTo::at(to).unk_8_f32() {
        if enabled != 0 {
            cam.set_unk_10c(f32::from_bits(platform::read_u32(0x8037_7DC8)));
            cam.set_unk_110(f32::from_bits(platform::read_u32(0x8037_7DCC)));
            cam.set_unk_114(f32::from_bits(platform::read_u32(0x8037_7DD0)));
        }

        let mode = platform::read_i32(crate::platform::rel(0x80C6_C81C));
        // observed 0x80C54134/0x80C5414C: `bgt` and `bge`, so NaN goes on.
        if (mode != 5 || !(from_z > cam_base.unk_2c()))
            && (mode != 4 || !(from_z < cam_base.unk_2c()))
        {
            let same_point = from_x == platform::read_f32(to)
                && RecCopyTravelSegmentFrom::at(from).unk_4_f32() == RecCopyTravelSegmentTo::at(to).unk_4_f32()
                && from_z == RecCopyTravelSegmentTo::at(to).unk_8_f32();

            let accepted = if same_point {
                cam.set_unk_140(1);
                true
            } else {
                let vtable = cam_base.unk_4() as usize;
    let vtable_obj = WmPyCamBaseUnk4::at(vtable);
                let function = vtable_obj.unk_24() as usize;
                let verdict =
                    platform::call3(function, actor as u32, from as u32, to as u32) as u8;
                cam.set_unk_140(verdict);
                verdict != 0
            };

            if accepted {
                // The six contact components reset before the new vector.
                cam_base.set_unk_c4(zero);
                cam_base.set_unk_c8(zero);
                cam_base.set_unk_cc(zero);
                cam_base.camera_move_2().set_unk_c(zero);
                cam_base.camera_move_2().set_unk_10(zero);
                cam_base.camera_move_2().set_unk_14(zero);

                let mut dy = zero;
                let mut dz = zero;
                if platform::call1(0x800F_A1D0, from as u32) == 0 {
                    dy = RecCopyTravelSegmentFrom::at(from).unk_4_f32() - cam_base.unk_28();
                    // observed 0x80C5421C..0x80C5423C: `from.z` is loaded after
                    // the calls; `bge` also takes the `+0x44` arm for NaN.
                    let from_z = RecCopyTravelSegmentFrom::at(from).unk_8_f32();
                    dz = if !(from_z < cam.unk_44()) {
                        from_z - cam.unk_44()
                    } else {
                        from_z - cam_base.unk_2c()
                    };
                }

                // observed 0x80C54240..0x80C54274: the points are compared again
                // after the calls.
                let same_point = platform::read_f32(from) == platform::read_f32(to)
                    && RecCopyTravelSegmentFrom::at(from).unk_4_f32() == RecCopyTravelSegmentTo::at(to).unk_4_f32()
                    && RecCopyTravelSegmentFrom::at(from).unk_8_f32() == RecCopyTravelSegmentTo::at(to).unk_8_f32();
                let dx = if same_point {
                    platform::read_f32(from) - cam_base.unk_24()
                } else {
                    zero
                };
                let dx_delta = dx - cam_base.camera_move_2().unk_c();
                let dy_delta = dy - cam_base.camera_move_2().unk_10();
                let dz_delta = dz - cam_base.camera_move_2().unk_14();

                cam_base.camera_move_2().set_unk_0(dx);
                cam_base.camera_move_2().set_unk_4(dy);
                cam_base.camera_move_2().set_unk_8(dz);
                cam_base.camera_move_2().set_unk_28(1);

                let mut delta = crate::platform::GuestLocal::new( [dx_delta, dy_delta, dz_delta]);
                let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);

                cam_base.camera_move_2().set_unk_24(length);
                // observed 0x80C54348..0x80C54350: loaded back after the call.
                let moved_x = cam_base.camera_move_2().unk_0();
                let moved_y = cam_base.camera_move_2().unk_4();
                let moved_z = cam_base.camera_move_2().unk_8();
                cam.set_unk_10c(cam.unk_10c() + moved_x);
                cam.set_unk_110(cam.unk_110() + moved_y);
                cam.set_unk_114(cam.unk_114() + moved_z);
            }
        }
    } else {
        cam.set_unk_10c(f32::from_bits(platform::read_u32(0x8037_7DC8)));
        cam.set_unk_110(f32::from_bits(platform::read_u32(0x8037_7DCC)));
        cam.set_unk_114(f32::from_bits(platform::read_u32(0x8037_7DD0)));
    }
}
