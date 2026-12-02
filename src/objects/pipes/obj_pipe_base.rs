//! `daObjPipeBase_c`: 4 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80045710 - build the dokan's four primitives
// ---------------------------------------------------------------------------

/// Creates the `obj_dokan` model, then builds the A and B shape nodes and the
/// four shape/polygon primitives that dress them, before attaching all four to
/// the material at `angle`.
///
/// # Original
/// - Ghidra: `FUN_80045710` at `0x80045710` (732 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045710_FUN_80045710.c`
///
/// # Arguments
/// - `angle`: `f64` in `f1`, forwarded to both `0x80166EF0`/`0x80167B20`
///   attach calls (the export types it `undefined8` because Ghidra lost the
///   floating-point prototype).
/// - `model`: object owning the `+0x394` scratch block, the `+0x3B0` model,
///   the `+0x3B4`/`+0x3F4` shape nodes and the four `+0x434..+0x4B8`
///   primitives.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills eight of the object's members and calls the model, shape and primitive
/// helpers listed in the constants above.
///
/// # Safety
/// `model` must own the whole `+0x394..+0x4E0` block and the game heap must be
/// live. The two strings must stay NUL-terminated.
///
/// # Confidence
/// medium - every call and every store is literal; the roles of the four
/// primitives and of the `0x227` argument are inferred from the shape of the
/// NW4R calls they sit between.
pub unsafe fn fn_80045710(angle: f64, model: usize) {
    platform::call5(
        W92_SCRATCH_INIT_800690C0,
        (model + 0x394) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W92_GAME_HEAP_80377C48 as usize),
        0,
        0x20,
    );
    let tree = platform::call3(
        W92_MODEL_LOOKUP_800DF180,
        (platform::read_u32(W92_FILE_HEAP_8042A038) + 4) as u32,
        W92_DOKAN_NAME_80307A4C as u32,
        W92_DOKAN_BRRES_80307A38 as u32,
    );
    platform::write_u32(model + 0x3B0, tree);

    // observed: shape node A at +0x3B4, node B at +0x3F4.
    let mut anim = crate::platform::GuestLocal::new( [0u32; 1]);
    anim[0] = platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (model + 0x3B0) as u32,
        W92_DOKAN_A_80307A58 as u32,
    );
    platform::call6(
        W92_SHAPE_BIND_80169D90,
        (model + 0x3B4) as u32,
        anim.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0x227,
        1,
        0,
    );
    platform::call1(W92_SHAPE_COMMIT_80064BF0, (model + 0x3B4) as u32);

    let b_anim = platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (model + 0x3B0) as u32,
        W92_DOKAN_B_80307A64 as u32,
    );
    let mut b_anim_out = crate::platform::GuestLocal::new( [0u32; 1]);
    b_anim_out[0] = b_anim;
    platform::call6(
        W92_SHAPE_BIND_80169D90,
        (model + 0x3F4) as u32,
        b_anim_out.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0x227,
        1,
        0,
    );
    platform::call1(W92_SHAPE_COMMIT_80064BF0, (model + 0x3F4) as u32);

    // observed: `&local_3C` holds the B animation, `&local_40` the A mesh.
    let a_mesh = platform::call2(
        W92_HANDLE_LOOKUP_8023A200,
        (model + 0x3B0) as u32,
        W92_DOKAN_A_80307A58 as u32,
    );
    let mut anim_arg = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut mesh_arg = crate::platform::GuestLocal::new( [0u32; 1]);
    anim_arg[0] = b_anim;
    mesh_arg[0] = a_mesh;
    platform::call6(
        W92_PRIM_BIND_80166830,
        (model + 0x434) as u32,
        anim_arg.as_mut_ptr() as u32,
        mesh_arg.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0,
        1,
    );
    let mut mesh_only = crate::platform::GuestLocal::new( [0u32; 1]);
    mesh_only[0] = a_mesh;
    platform::call5(
        W92_PRIM_SET_80166BD0,
        (model + 0x434) as u32,
        (model + 0x3B4) as u32,
        mesh_only.as_mut_ptr() as u32,
        0,
        1,
    );
    let shape_a = model + 0x3B4;
    let shape_a_slot =
        platform::read_u32(platform::read_u32(shape_a) as usize + 0x18) as usize;
    platform::call2(shape_a_slot, shape_a as u32, (model + 0x434) as u32);
    w92_call_f64_u32_u32(W92_PRIM_ATTACH_80166EF0, angle, (model + 0x434) as u32, 0);

    // observed: the same pair for the B half at +0x460/+0x4B8.
    let b_mesh = platform::call2(
        W92_HANDLE_LOOKUP_8023A200,
        (model + 0x3B0) as u32,
        W92_DOKAN_B_80307A64 as u32,
    );
    let mut shape_b_anim = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut shape_b_mesh = crate::platform::GuestLocal::new( [0u32; 1]);
    shape_b_anim[0] = b_anim;
    shape_b_mesh[0] = b_mesh;
    platform::call6(
        W92_PRIM_BIND_80166830,
        (model + 0x460) as u32,
        shape_b_anim.as_mut_ptr() as u32,
        shape_b_mesh.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0,
        1,
    );
    let mut b_mesh_only = crate::platform::GuestLocal::new( [0u32; 1]);
    b_mesh_only[0] = b_mesh;
    platform::call5(
        W92_PRIM_SET_80166BD0,
        (model + 0x460) as u32,
        (model + 0x3F4) as u32,
        b_mesh_only.as_mut_ptr() as u32,
        0,
        1,
    );
    let shape_b = model + 0x3F4;
    let shape_b_slot =
        platform::read_u32(platform::read_u32(shape_b) as usize + 0x18) as usize;
    platform::call2(shape_b_slot, shape_b as u32, (model + 0x460) as u32);
    w92_call_f64_u32_u32(W92_PRIM_ATTACH_80166EF0, angle, (model + 0x460) as u32, 0);

    // observed: polygons use the 0x8023A270 lookup but the same "_A"/"_B"
    // names, and attach to the same two nodes.
    let a_poly_mesh = platform::call2(
        W92_HANDLE_LOOKUP_8023A270,
        (model + 0x3B0) as u32,
        W92_DOKAN_A_80307A58 as u32,
    );
    let mut poly_anim = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut poly_mesh = crate::platform::GuestLocal::new( [0u32; 1]);
    poly_anim[0] = b_anim;
    poly_mesh[0] = a_poly_mesh;
    platform::call6(
        W92_POLY_BIND_80167420,
        (model + 0x48C) as u32,
        poly_anim.as_mut_ptr() as u32,
        poly_mesh.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0,
        1,
    );
    let mut poly_mesh_only = crate::platform::GuestLocal::new( [0u32; 1]);
    poly_mesh_only[0] = a_poly_mesh;
    platform::call5(
        W92_POLY_SET_80167800,
        (model + 0x48C) as u32,
        (model + 0x3B4) as u32,
        poly_mesh_only.as_mut_ptr() as u32,
        0,
        1,
    );
    let poly_a_slot =
        platform::read_u32(platform::read_u32(shape_a) as usize + 0x18) as usize;
    platform::call2(poly_a_slot, shape_a as u32, (model + 0x48C) as u32);
    w92_call_f64_u32_u32(W92_POLY_ATTACH_80167B20, angle, (model + 0x48C) as u32, 0);

    let b_poly_mesh = platform::call2(
        W92_HANDLE_LOOKUP_8023A270,
        (model + 0x3B0) as u32,
        W92_DOKAN_B_80307A64 as u32,
    );
    let mut poly_b_anim = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut poly_b_mesh = crate::platform::GuestLocal::new( [0u32; 1]);
    poly_b_anim[0] = b_anim;
    poly_b_mesh[0] = b_poly_mesh;
    platform::call6(
        W92_POLY_BIND_80167420,
        (model + 0x4B8) as u32,
        poly_b_anim.as_mut_ptr() as u32,
        poly_b_mesh.as_mut_ptr() as u32,
        (model + 0x394) as u32,
        0,
        1,
    );
    let mut b_poly_only = crate::platform::GuestLocal::new( [0u32; 1]);
    b_poly_only[0] = b_poly_mesh;
    platform::call5(
        W92_POLY_SET_80167800,
        (model + 0x4B8) as u32,
        (model + 0x3F4) as u32,
        b_poly_only.as_mut_ptr() as u32,
        0,
        1,
    );
    let poly_b_slot =
        platform::read_u32(platform::read_u32(shape_b) as usize + 0x18) as usize;
    platform::call2(poly_b_slot, shape_b as u32, (model + 0x4B8) as u32);
    w92_call_f64_u32_u32(W92_POLY_ATTACH_80167B20, angle, (model + 0x4B8) as u32, 0);

    platform::call1(W92_MODEL_FLUSH_8016A8E0, (model + 0x394) as u32);
}

// ---------------------------------------------------------------------------
// 0x800459F0 - derive the `+0xE0` speed from `+0x5C8`
// ---------------------------------------------------------------------------

/// Writes `scale * +0x5C8` to `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_800459F0` at `0x800459F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800459f0_FUN_800459f0.c`
///
/// # Arguments
/// - `this`: object with the input at `+0x5C8` and the output at `+0xE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One float store.
///
/// # Safety
/// `this + 0x5C8` and `this + 0xE0` must be readable/writable floats.
///
/// # Confidence
/// medium - the multiply and the two offsets are literal; the SDA factor is
/// known only by address.
pub unsafe fn fn_800459f0(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(read_f32(W92_SPEED_SCALE_8042B820) * crate::game::layouts::DaObjPipeBase::at(this as usize).unk_5c8());
}

// ---------------------------------------------------------------------------
// 0x80045B10 - release the track and refresh the speed
// ---------------------------------------------------------------------------

/// Releases the `+0x4E4` animation track, refreshes `+0xE0` and reports
/// success.
///
/// # Original
/// - Ghidra: `FUN_80045B10` at `0x80045B10` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045b10_FUN_80045b10.c`
///
/// # Arguments
/// - `this`: object owning the track at `+0x4E4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `0x8007FDA0(this + 0x4E4)` and [`fn_800459f0`].
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - one call, one call to a body in this file, one constant return.
pub unsafe fn fn_80045b10(this: usize) -> u32 {
    platform::call1(W92_TRACK_RELEASE_8007FDA0, (this + 0x4E4) as u32);
    fn_800459f0(this);
    1
}

// ---------------------------------------------------------------------------
// 0x80045D00 - set the track speed
// ---------------------------------------------------------------------------

/// Stores the new speed at `+0x5C8` and retimes the `+0x4E4` track to
/// `speed + bias`.
///
/// # Original
/// - Ghidra: `FUN_80045D00` at `0x80045D00` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045d00_FUN_80045d00.c`
///
/// # Arguments
/// - `speed`: new speed, `f64` in `f1` (the export's `double` parameter).
/// - `this`: object owning `+0x5C8` and the track at `+0x4E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One float store and one retime call.
///
/// # Safety
/// `this + 0x4E4` must be a live track.
///
/// # Confidence
/// medium - the store and the call are literal; the bias word is known only by
/// address.
pub unsafe fn fn_80045d00(speed: f64, this: usize) {
    crate::game::layouts::DaObjPipeBase::at(this as usize).set_unk_5c8(speed as f32);
    w92_call_f64_u32_u32(
        W92_TRACK_RETIME_8007FD10,
        read_f32(W92_SPEED_BIAS_8042B828) as f64 + speed,
        (this + 0x4E4) as u32,
        0,
    );
}
