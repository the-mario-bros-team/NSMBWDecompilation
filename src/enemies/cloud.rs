//! `daEnCloud_c`: 6 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B2_C330`.
const F32_80B2C330: usize = 0x80B2_C330;
/// Module data at `0x80B2_C338`.
const F32_80B2C338: usize = 0x80B2_C338;
/// Module data at `0x80B2_C2A8`.
const F32_80B2C2A8: usize = 0x80B2_C2A8;
/// Module data at `0x80B2_C33C`.
const F32_80B2C33C: usize = 0x80B2_C33C;
/// Module data at `0x80B2_C340`.
const F32_80B2C340: usize = 0x80B2_C340;
/// Module data at `0x80B2_C314`.
const F32_80B2C314: usize = 0x80B2_C314;
/// Module data at `0x80B2_C344`.
const F32_80B2C344: usize = 0x80B2_C344;
/// Module data at `0x80B2_C2AC`.
const F32_80B2C2AC: usize = 0x80B2_C2AC;
/// Module data at `0x80B2_C348`.
const F32_80B2C348: usize = 0x80B2_C348;
/// Module data at `0x80B2_C34C`.
const F32_80B2C34C: usize = 0x80B2_C34C;
/// Module data at `0x80B2_C350`.
const F32_80B2C350: usize = 0x80B2_C350;
/// Module data at `0x80B2_C2BC`.
const F32_80B2C2BC: usize = 0x80B2_C2BC;
/// Module data at `0x80B2_C2C0`.
const F32_80B2C2C0: usize = 0x80B2_C2C0;
/// Module data at `0x80B2_C358`.
const F32_80B2C358: usize = 0x80B2_C358;
/// Module data at `0x80B2_C2F0`.
const F32_80B2C2F0: usize = 0x80B2_C2F0;
/// Module data at `0x80B2_C360`.
const F32_80B2C360: usize = 0x80B2_C360;
/// Module data at `0x80B2_C35C`.
const F32_80B2C35C: usize = 0x80B2_C35C;
/// Module data at `0x80B2_C364`.
const F32_80B2C364: usize = 0x80B2_C364;
/// Module data at `0x80B2_C2C4`.
const F32_80B2C2C4: usize = 0x80B2_C2C4;
/// Module data at `0x80B2_C370`.
const F32_80B2C370: usize = 0x80B2_C370;
/// Module data at `0x80B2_C374`.
const F32_80B2C374: usize = 0x80B2_C374;
/// Module data at `0x80B2_C2F4`.
const F32_80B2C2F4: usize = 0x80B2_C2F4;
/// Module data at `0x80B2_C378`.
const F32_80B2C378: usize = 0x80B2_C378;
/// Module data at `0x80B2_C37C`.
const F32_80B2C37C: usize = 0x80B2_C37C;
/// Module data at `0x80B2_C380`.
const F32_80B2C380: usize = 0x80B2_C380;
/// Module data at `0x80B2_C384`.
const F32_80B2C384: usize = 0x80B2_C384;
/// Module data at `0x80B2_C388`.
const F32_80B2C388: usize = 0x80B2_C388;
/// Module data at `0x80B2_C38C`.
const F32_80B2C38C: usize = 0x80B2_C38C;
/// Module data at `0x80B2_C394`.
const F32_80B2C394: usize = 0x80B2_C394;
/// Module data at `0x80B2_C398`.
const F32_80B2C398: usize = 0x80B2_C398;
use super::common_ag::*;
use crate::game::layouts::{CliffChikuwaOwner, CliffVec3, DBaseActor, DaEnCloud};

/// The float 0.0: the zero-length guard, the segment reset and the idle speed.
const ZERO: usize = 0x80B2_C314;
/// The float 80.0 that scales each player's +0x7AF0 threshold into the reach distance.
const PLAYER_REACH: usize = 0x80B2_C2B0;
/// Module data at `0x8042_A200`.
const DATA_8042A200: usize = 0x8042_A200;


/// Allocates and constructs one `daEnCliffChikuwa_c` actor (size `0x9A60`).
///
/// Observed layout: class vtable `0x80B3E878` at `+0x060`; the usual
/// `+0x524` sub-object; a zero `+0x540`; an owner object at `+0x544`
/// initialised by `0x8016A010` and then given vtable `0x80B3EAF8`. Six
/// fixed-capacity containers follow, all with 500 slots:
///
/// | offset | element size | constructor | destructor |
/// |---|---:|---|---|
/// | `+0x5B0` | `8` | `0x80A2FC30` | `0x80A00240` |
/// | `+0x1D20` | `4` | `0x80A2FC40` | `0x80A22AE0` |
/// | `+0x24F0` | `4` | `0x80A2FC40` | `0x80A22AE0` |
/// | `+0x4430` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
/// | `+0x5BA0` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
/// | `+0x82DC` | `0x0C` | `0x80A2FC50` | `0x80A00200` |
///
/// The last store clears the word at `+0x9A4C`.
///
/// # Original
/// - Ghidra: `FUN_80a39de0` at `0x80A39DE0` (308 bytes)
/// - Extent: `0x80A39DE0..0x80A39F14` (308 bytes), closing `blr` at `0x80A39F10`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a39de0_FUN_80a39de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates roughly 39 KiB of heap memory and builds six containers.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`]; all six constructor and
/// destructor words must be valid in the original image.
///
/// # Confidence
/// high - allocation size, container arguments and offsets are explicit; the
/// class label comes from the adjacent `daEnCliffChikuwa_c` state table.
pub unsafe fn alloc_cliff_chikuwa_actor() -> usize {
    let base = call1(F_BASE_NW, 0x9A60) as usize;
    let base_chikuwa = DaEnCloud::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B3_E878));
        call1(D_HEAP_ALLOCATOR_CT, base_chikuwa.unk_524_addr());
        base_chikuwa.set_unk_540(0);
        call1(SCN_LEAF_CT, base_chikuwa.element_addr());
        platform::write_u32(base_chikuwa.element_addr() as usize, crate::platform::rel(0x80B3_EAF8));
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_5B0) as u32,
            crate::platform::rel(0x80A2_FC30),
            crate::platform::rel(0x80A0_0240),
            8,
            500,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_1D20) as u32,
            crate::platform::rel(0x80A2_FC40),
            crate::platform::rel(0x80A2_2AE0),
            4,
            500,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_24F0) as u32,
            crate::platform::rel(0x80A2_FC40),
            crate::platform::rel(0x80A2_2AE0),
            4,
            500,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_4430) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_5BA0) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        call5(
            CONSTRUCT_ARRAY,
            (base + DaEnCloud::OFFSET_UNK_82DC) as u32,
            crate::platform::rel(0x80A2_FC50),
            crate::platform::rel(0x80A0_0200),
            0x0C,
            500,
        );
        base_chikuwa.set_owner_link(0);
    }
    base // r3: the new actor, or 0 (`mr r3,r28`)
}


/// Normalises a three-float direction vector in place into `out`.
///
/// Computes `len = sqrt(x*x + y*y + z*z)` through `0x802E8868` and divides each
/// component by it. When `len` equals the module's zero constant the result is
/// three copies of that constant instead, which is how the export guards the
/// division.
///
/// # Original
/// - Ghidra: `FUN_80a3a000` at `0x80A3A000` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3a000_FUN_80a3a000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `src`: three consecutive `f32` components.
/// - `out`: destination for the normalised components (may alias nothing).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three `f32` values at `out`; nothing else is touched.
///
/// # Safety
/// `src` and `out` must each be readable/writable for three `f32` values.
///
/// # Confidence
/// medium - the arithmetic and the guard are literal; `0x802E8868` is read as
/// the single-precision square root from its use and from `(float)` cast, and
/// `0x80B2C314` is only known to be the "already zero" constant.
pub unsafe fn cloud_normalize_vec3_into_80a3a000(src: usize, out: usize) {
    let out_v3 = CliffVec3::at(out);
    let src_v3 = CliffVec3::at(src);
    let x = read_f32(src);
    let y = src_v3.y();
    let z = src_v3.z();
    // observed 0x80A3A034/0x80A3A038: `fadds f0,f1,f0` (x*x + y*y) then
    // `fadds f1,f2,f0` (z*z + that).
    let len = call1_f64_ret_f64(SQRT, (x * x + y * y + z * z) as f64) as f32;
    let zero = read_f32(crate::platform::rel(ZERO));
    if zero == len {
        write_f32(out, zero);
        out_v3.set_y(zero);
        out_v3.set_z(zero);
    } else {
        write_f32(out, x / len);
        out_v3.set_y(y / len);
        out_v3.set_z(z / len);
    }
}

/// Normalises the direction from `from` to `to` into `out`.
///
/// Builds the difference vector on the stack and passes it to
/// [`cloud_normalize_vec3_into_80a3a000`].
///
/// # Original
/// - Ghidra: `FUN_80a3a0a0` at `0x80A3A0A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3a0a0_FUN_80a3a0a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `from`: source point, three `f32` values.
/// - `to`: target point, three `f32` values.
/// - `out`: destination for the normalised direction.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three `f32` values at `out`.
///
/// # Safety
/// `from` and `to` must be readable for three `f32` values and `out` writable
/// for three.
///
/// # Confidence
/// high - the three subtractions and the tail call are literal.
pub unsafe fn cloud_normalize_direction_between_points_80a3a0a0(from: usize, to: usize, out: usize) {
    let from_v3 = CliffVec3::at(from);
    let to_v3 = CliffVec3::at(to);
    let dx = read_f32(to) - read_f32(from);
    let dy = to_v3.y() - from_v3.y();
    let dz = to_v3.z() - from_v3.z();
    // The export builds the vector in a three-float stack slot; keep it in a
    // local so the callee can read it.
    let diff = crate::platform::GuestLocal::new( [dx, dy, dz]);
    platform::in_frame(crate::platform::rel(0x80A3_A000u32), || cloud_normalize_vec3_into_80a3a000(diff.as_ptr() as usize, out));
}

/// Releases the actor's owned sub-object when the scene handle changed.
///
/// Compares the owner word at `+0x538` with the current scene handle from
/// `0x8016A5D0`. On mismatch it runs the holder's `+0x10` vtable slot on the
/// holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a3ca30` at `0x80A3CA30` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3ca30_FUN_80a3ca30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; holder at `+0x544`, owner word at `+0x538`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May call the holder's release slot.
///
/// # Safety
/// `+0x544` must hold an object whose vtable slot `+0x10` is callable.
///
/// # Confidence
/// medium - the compare and the call are literal; the two engine roles are
/// inferred from the compare against a scene handle.
pub unsafe fn cloud_call_element_vslot10_if_owner_differs_80a3ca30(this: usize) -> u32 {
    let chikuwa = DaEnCloud::at(this);
    let owner = call0_ret_u32(0x8016_A5D0);
    if chikuwa.bound_owner() != owner {
        let vtable = platform::read_u32(chikuwa.element_addr() as usize) as usize;
        call1(
            platform::read_u32(vtable + 0x10) as usize,
            chikuwa.element_addr(),
        );
    }
    1
}

/// Releases the six element arrays of the first bucket container.
///
/// # Original
/// - Ghidra: `FUN_80a3ca80` at `0x80A3CA80` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3ca80_FUN_80a3ca80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the container base; `0` is a no-op.
/// - `flags`: positive values release the block itself.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Unlinks the arrays at `+0x82DC`, `+0x5BA0`, `+0x4430`, `+0x24F0`, `+0x1D20`
/// and `+0x5B0`, releases the `+0x544` object, resets `+0x524` and runs the
/// base teardown.
///
/// # Safety
/// The storage must be the one built by the matching constructor.
///
/// # Confidence
/// high - the six counts, the element sizes and the four teardown calls are
/// literal.
pub unsafe fn cloud_destroy_80a3ca80(this: usize, flags: i32) -> usize {
    let chikuwa = DaEnCloud::at(this);
    if this != 0 {
        call4(
            DESTROY_ARR,
            (this + DaEnCloud::OFFSET_UNK_82DC) as u32,
            crate::platform::rel(W117_FN_80A00200) as u32,
            0xC,
            500,
        );
        let element = chikuwa.element_addr() as usize;
        if element != 0 {
            call4(
                DESTROY_ARR,
                (this + DaEnCloud::OFFSET_UNK_5BA0) as u32,
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                500,
            );
            call4(
                DESTROY_ARR,
                (this + DaEnCloud::OFFSET_UNK_4430) as u32,
                crate::platform::rel(W117_FN_80A00200) as u32,
                0xC,
                500,
            );
            call4(
                DESTROY_ARR,
                (this + DaEnCloud::OFFSET_UNK_24F0) as u32,
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                500,
            );
            call4(
                DESTROY_ARR,
                (this + DaEnCloud::OFFSET_UNK_1D20) as u32,
                crate::platform::rel(W117_FN_80A22AE0) as u32,
                4,
                500,
            );
            call4(
                DESTROY_ARR,
                (this + DaEnCloud::OFFSET_UNK_5B0) as u32,
                crate::platform::rel(W117_FN_80A00240) as u32,
                8,
                500,
            );
            call2(SCN_LEAF_DT, element as u32, 0);
        }
        call2(D_HEAP_ALLOCATOR_DT, chikuwa.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if flags > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Steps all 150 segments of the Fire Snake body.
///
/// The body runs two passes:
///
/// 1. a four-player pass writes one distance threshold per slot at
///    `+0x7AF0[4]` through `0x8015F140`; which of the three constant quartets
///    is used depends on five `0x80056CF0` state probes (`0x53`, `0x2B`, `0xC`,
///    `0x2E`, `0x29`) on the last live player slot. The order counter at
///    `+0x7B04` then advances while it is below `0x2F`, below `500`, the stage
///    word `0x8042A200` has its low two bits clear and the `+0x9A4C` object
///    exists;
/// 2. a 150-iteration loop over the per-segment state at `+0x2CC0`. States 2
///    and 3 build the segment position/colour/mesh angle, state 10 repeats the
///    build after a launch, state 1 seeds a fresh segment (`+0x3490`,
///    `+0x3C60`, `+0x1550`, the two colour quads and the random `+0x7310`
///    angle) and state 0 arms the next segment. The nearest of the four
///    players, measured against the matching `+0x7AF0` threshold, turns the
///    segment into state 10 and copies `+0x82DC..`/`+0x5BA0..` for the launch.
///    After the 150th segment the body commits the tail with `0x801C0BD0` and
///    `0x8016A170` and resets the `+0x7B00` band.
///
/// # Original
/// - Ghidra: `FUN_80a3a4a0` at `0x80A3A4A0` (2620 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a3a4a0_FUN_80a3a4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD40` entry call; it is `_savegpr_14`, and
///   the actor is the incoming `r3` (`mr r15,r3`).
///
/// # Arguments
/// * `actor` - the live Fire Snake body manager (`r3`). The body is a member
///   function, as every sibling in this family is.
///
/// # Side effects
/// Writes the four `+0x7AF0` thresholds, the `+0x7B04` counter and, for each of
/// the 150 segments, the `+0x2CC0`/`+0x1550`/`+0x1D20`/`+0x24F0`/`+0x3490`/
/// `+0x3C60` state, the `+0x4430`/`+0x5BA0`/`+0x82DC` vectors of `0xC`-byte
/// records and the `+0x7310`/`+0x76F8`/`+0x7B0A`/`+0x7EF2` halfword tables.
/// It also runs the model matrix and the tail commit at the end.
///
/// # Safety
/// The actor must be fully constructed (`+0x544` holder and the `0x9F84`-byte
/// allocation), the four player slots must be queryable, and the stage manager
/// behind `0x80429DD0` must be live. The `+0x7AF0` array is indexed `0..3`.
///
/// # Confidence
/// medium - all 655 instructions decode and every table, constant and call
/// address is literal; the roles of `0x801C1650`/`0x802BE470` (a probe point and
/// its distance) and of the `+0x3490`/`+0x3C60`/`+0x5B0` floats are inferred
/// from this body's staging only, and the four `0x8015F140` quartets are cited
/// by their data addresses because their meaning is unknown.
pub unsafe fn cloud_step_150_segments_with_player_thresholds_80a3a4a0(actor: usize) {
    let body = DBaseActor::at(actor);
    let chikuwa = DaEnCloud::at(actor);
    // observed: `li r3,0` / `bl 0x8005F900` - slot 0 is queried once before the
    // loop so that the first probe never sees a null slot.
    let _ = call1(DA_PY_MNG_GET_PLAYER, 0);
    // observed: `addis r3,1(r15)` / `lwz r3,0x9A4C(r3)` / `bl 0x80162D00`.
    let owner = call1(F_MANAGER_SEARCH_BASE_BY_ID, chikuwa.owner_link()) as usize;
    let owner_body = DBaseActor::at(owner as usize);
    let parent = CliffChikuwaOwner::at(owner as usize);

    // observed: the three words at `sp+100..108` start as `0.0`.
    let mut near = [0u32; 3];
    // r17: the last non-null player slot of the pass.
    let mut player = 0usize;

    for slot in 0..4usize {
        let found = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
        if found != 0 {
            player = found;
        }
        let dst = (actor + crate::game::layouts::DaEnCloud::OFFSET_UNK_7AF0 + slot * 4) as u32;
        // observed: `cmpi` on `0x53` skips the slot entirely.
        if call2(DA_PL_BASE_IS_STATUS, player as u32, 0x53) != 0 {
            continue;
        }
        let carrying = call2(DA_PL_BASE_IS_STATUS, player as u32, 0x2B) != 0
            || call2(DA_PL_BASE_IS_STATUS, player as u32, 0x0C) != 0;
        // The riding probes run only when the carrying ones were both clear.
        let riding = !carrying
            && (call2(DA_PL_BASE_IS_STATUS, player as u32, 0x2E) != 0
                || call2(DA_PL_BASE_IS_STATUS, player as u32, 0x29) != 0);
        if carrying {
            // observed: 1.0 / 0.25 / 0.1 / 0x80B2C33C.
            call5_f64x4(
                S_LIB_ADD_CALC,
                read_f32(crate::platform::rel(F32_80B2C330)) as f64,
                read_f32(crate::platform::rel(F32_80B2C338)) as f64,
                read_f32(crate::platform::rel(F32_80B2C2A8)) as f64,
                read_f32(crate::platform::rel(F32_80B2C33C)) as f64,
                dst,
            );
        } else if riding {
            // observed: 0.6 / 0.25 / 0.1 / 0x80B2C33C.
            call5_f64x4(
                S_LIB_ADD_CALC,
                read_f32(crate::platform::rel(F32_80B2C340)) as f64,
                read_f32(crate::platform::rel(F32_80B2C338)) as f64,
                read_f32(crate::platform::rel(F32_80B2C2A8)) as f64,
                read_f32(crate::platform::rel(F32_80B2C33C)) as f64,
                dst,
            );
        } else {
            // observed: 0.0 / 0.1 / 0.1 / 0x80B2C348.
            call5_f64x4(
                S_LIB_ADD_CALC,
                read_f32(crate::platform::rel(F32_80B2C314)) as f64,
                read_f32(crate::platform::rel(F32_80B2C344)) as f64,
                read_f32(crate::platform::rel(F32_80B2C2AC)) as f64,
                read_f32(crate::platform::rel(F32_80B2C348)) as f64,
                dst,
            );
        }
    }

    // observed: `lwz r4,0x7B04` / `cmpi 0x2F` (bge) / `0x8042A200 & 3` (bne) /
    // `cmpi r27,0` (beq) / `cmpi 500` (bge) / `stw r4+1`.
    let count = chikuwa.wake_count() as i32;
    if count < 0x2F
        && platform::read_u32(DATA_8042A200) & 3 == 0
        && owner != 0
        && count < 500
    {
        chikuwa.set_wake_count(count.wrapping_add(1) as u32);
    }

    // `f16`: starts at 1.0 (`lfs f16,0x88(r28)`), is reloaded from `+0x7B00`
    // by the player scan of a built segment and multiplied by `f15` in every
    // segment's tail, so it carries over from one segment to the next.
    let mut level = read_f32(crate::platform::rel(F32_80B2C330));

    for index in 0..150usize {
        // `f15`: segment speed factor, reset to 1.0 at the top of every pass
        // (`lfs f15,0x88(r28)` at `0x80A3A744`).
        let mut speed = read_f32(crate::platform::rel(F32_80B2C330));
        // `r26`/`iVar13`: the 4-byte per-segment record (`+0x2CC0` state).
        let seg = actor + index * 4;
        // `r24`/`iVar19`: the 2-byte per-segment record (`+0x7310` angle).
        let half = actor + index * 2;
        // `r25`/`iVar23`: the 12-byte per-segment vectors.
        let vec = actor + index * 12;
        // `r23`/`iVar21`: the 8-byte per-segment scale pair (`+0x5B0`).
        let lane = actor + index * 8;

        let state = platform::read_u32(seg + DaEnCloud::OFFSET_UNK_2CC0);
        let mut build = state == 2 || state == 3 || state == 10;

        if state == 0 {
            // observed: `lfs f15,0x6C(r28)` (0.0) and the two guards.
            speed = read_f32(crate::platform::rel(F32_80B2C314));
            if owner != 0
                && parent.force_state3() == 0
                // `cmp r17,r0; bgt` skips: the segment wakes while
                // `index <= +0x7B04` (signed).
                && (index as i32) <= (chikuwa.wake_count() as i32)
            {
                platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, 1);
            }
        } else if state == 1 {
            // observed: `lfs f1,0x98(r28)` (0.6) / `bl 0x800B2F10`.
            let random = call1_f64_ret_f32(D_GAME_COM_RND_F, 0.6f32 as f64);
            let length = read_f32(crate::platform::rel(F32_80B2C34C)) + random;
            // observed: `fmuls f1,f19,f16` (0.5 * length) at `+0x3490`.
            write_f32(seg + DaEnCloud::OFFSET_UNK_3490, read_f32(crate::platform::rel(F32_80B2C350)) * length);
            // observed: `fmuls f0,f16,f20` / `fadds f0,f21,f0` (4.5 + 1.5*len).
            write_f32(
                seg + DaEnCloud::OFFSET_UNK_3C60,
                read_f32(crate::platform::rel(F32_80B2C2BC)) + length * read_f32(crate::platform::rel(F32_80B2C2C0)),
            );
            w157_copy_position(actor, vec + crate::game::layouts::DaEnCloud::OFFSET_UNK_4430);
            // observed: `lis r3,0x10000` / `bl 0x800B2EE0` - random halfword.
            let angle = call1(D_GAME_COM_RND_INT, 0x10000) as u16;
            platform::write_u16(half + DaEnCloud::OFFSET_UNK_7310, angle);
            // observed: `stb r29` x4 with `r29 = 0xFF`.
            for offset in 0..4 {
                crate::game::layouts::DaEnCloud::at(seg).set_unk_1d20_at_u8(offset, 0xFF);
            }
            // observed: the second quad is `{0, 0, 0, 0xFF}`.
            platform::write_u32(seg + DaEnCloud::OFFSET_UNK_24F0, 0x0000_00FF);
            platform::write_u32(seg + DaEnCloud::OFFSET_UNK_1550, 0x96);
            // observed: `fmuls f0,f22,f23` / `fdivs f15,f0,f23`.
            let seed = read_f32(crate::platform::rel(F32_80B2C358)) * read_f32(crate::platform::rel(F32_80B2C2F0));
            write_f32(lane + DaEnCloud::OFFSET_UNK_5B0, seed);
            write_f32(lane + DaEnCloud::OFFSET_UNK_5B4, seed);
            speed = seed / read_f32(crate::platform::rel(F32_80B2C2F0));
            platform::write_u16(half + DaEnCloud::OFFSET_UNK_7B0A, 0);
            platform::write_u16(half + DaEnCloud::OFFSET_UNK_7EF2, 0);
            write_f32(vec + DaEnCloud::OFFSET_UNK_82DC, read_f32(crate::platform::rel(F32_80B2C314)));
            write_f32(vec + DaEnCloud::OFFSET_UNK_82E0, read_f32(crate::platform::rel(F32_80B2C314)));
            write_f32(vec + DaEnCloud::OFFSET_UNK_82E4, read_f32(crate::platform::rel(F32_80B2C314)));
            if owner != 0 {
                // observed: `lha r0,0x102` / `xoris 0x8000` / `lfd` / `fsubs` /
                // `fdivs 8192.0` / `fneg` / `fmuls 26.0` / `fsubs` from `+0x5F8`.
                let yaw = owner_body.angle().y() as f32;
                let offset = read_f32(crate::platform::rel(F32_80B2C360))
                    * -(yaw / read_f32(crate::platform::rel(F32_80B2C35C)));
                write_f32(vec + DaEnCloud::OFFSET_UNK_4430, parent.anchor_x() - offset);
                platform::write_u32(vec + DaEnCloud::OFFSET_UNK_4434, parent.anchor_y().to_bits());
                write_f32(vec + DaEnCloud::OFFSET_UNK_4438, length);
                platform::write_u16(
                    half + DaEnCloud::OFFSET_UNK_7B0A,
                    platform::read_u16(half + DaEnCloud::OFFSET_UNK_7B0A)
                        .wrapping_add(owner_body.angle().x() as u16),
                );
                platform::write_u16(
                    half + DaEnCloud::OFFSET_UNK_7EF2,
                    platform::read_u16(half + DaEnCloud::OFFSET_UNK_7EF2)
                        .wrapping_add(owner_body.angle().y() as u16),
                );
            }
            // observed: `lfs f1,0x3C60` / `lfd 65536.0` / `fmuls` / `fctiwz` /
            // `sth 0x76F8`.
            platform::write_u16(
                half + DaEnCloud::OFFSET_UNK_76F8,
                (read_f32(crate::platform::rel(F32_80B2C364)) * read_f32(seg + DaEnCloud::OFFSET_UNK_3C60)) as i32 as u16,
            );
            platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, state + 1);
            build = true;
        }

        if build {
            // observed: `lfs f0,0(r22)` x3 into `sp+88..96`.
            let mut point = [
                read_f32(vec + DaEnCloud::OFFSET_UNK_4430),
                read_f32(vec + DaEnCloud::OFFSET_UNK_4434),
                read_f32(vec + DaEnCloud::OFFSET_UNK_4438),
            ];
            // observed: `lha r16,0x7310` / `sth` / `psq_l f0,0(r1+14),qr3,W=1`
            // - the halfword is widened to `f32` by GQR3 = 0x00050005.
            let mut angle = platform::read_u16(half + DaEnCloud::OFFSET_UNK_7310);
            let sine = w157_sin(angle as f32);
            // observed: 25.0 * `+0x3C60`, truncated and clamped into the halfword.
            let advance = (read_f32(crate::platform::rel(F32_80B2C2C4)) * read_f32(seg + DaEnCloud::OFFSET_UNK_3C60)) as i32;
            platform::write_u16(half + DaEnCloud::OFFSET_UNK_7310, angle.wrapping_add(advance as u16));
            // observed: `li r0,1200` / `fmuls f1,f2,f1` - 1200.0 * sin.
            let step = (1200.0f32 * sine) as i32;
            let first = (step as u16).wrapping_add(platform::read_u16(half + DaEnCloud::OFFSET_UNK_7B0A));
            // observed: `sth r0,12(r1)` / `psq_l f0,0(r1+12),qr3,W=1` / // cosine.
            let cosine = w157_cos(first as f32);
            let second = platform::read_u16(half + DaEnCloud::OFFSET_UNK_7EF2);
            // observed: `sth r0,10(r1)` / `psq_l ...` / `fmr f14,f1`.
            let sin_second = w157_sin(second as f32);
            let combo = cosine * sin_second;
            // observed: `lha r0,0x7B0A` / `add r0,r16,r0` / `sth r0,8(r1)`.
            let third = (step as u16).wrapping_add(platform::read_u16(half + DaEnCloud::OFFSET_UNK_7B0A));
            let sin_third = w157_sin(third as f32);

            let length = read_f32(seg + DaEnCloud::OFFSET_UNK_3C60);
            let mut out = crate::platform::GuestLocal::new( [0u32; 4]);
            write_f32(out.as_mut_ptr() as usize, length);
            // observed: `fmuls f6,f16,f5` (f16 = cos*sin, f5 = length) and
            // `fmuls f3,f1,f5`, then `fadds` onto the copied x/y.
            point[0] += combo * length;
            // `fadds f5,f2,f3` then `fadds f0,f5,f0`: left to right.
            point[1] = (point[1] + sin_third * length)
                + read_f32(crate::platform::rel(F32_80B2C370)) * length;
            write_f32(out.as_mut_ptr() as usize + 4, point[0]);
            write_f32(out.as_mut_ptr() as usize + 8, point[1]);
            // observed: 0.2 / 0.1 / 0.025 / 0.0001.
            call5_f64x4(
                S_LIB_ADD_CALC,
                read_f32(crate::platform::rel(F32_80B2C374)) as f64,
                read_f32(crate::platform::rel(F32_80B2C344)) as f64,
                read_f32(crate::platform::rel(F32_80B2C2F4)) as f64,
                read_f32(crate::platform::rel(F32_80B2C378)) as f64,
                out.as_mut_ptr() as u32,
            );
            write_f32(seg + DaEnCloud::OFFSET_UNK_3C60, f32::from_bits(out[0]));
            write_f32(vec + DaEnCloud::OFFSET_UNK_4430, point[0]);
            write_f32(vec + DaEnCloud::OFFSET_UNK_4434, point[1]);
            write_f32(vec + DaEnCloud::OFFSET_UNK_4438, point[2]);

            let now = platform::read_u32(seg + DaEnCloud::OFFSET_UNK_2CC0);
            if now == 2 {
                // observed: `cmpi r4,0` / `bgt` skips / `stw state+1` (i.e. 3).
                let timer = platform::read_i32(seg + DaEnCloud::OFFSET_UNK_1550);
                if timer <= 0 {
                    platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, 3);
                }
                platform::write_u32(seg + DaEnCloud::OFFSET_UNK_1550, timer.wrapping_sub(1) as u32);
                // observed: 60.0 / 0.025 / 0.5 / 0.01 applied to `+0x5B0`.
                call5_f64x4(
                    S_LIB_ADD_CALC,
                    read_f32(crate::platform::rel(F32_80B2C2F0)) as f64,
                    read_f32(crate::platform::rel(F32_80B2C37C)) as f64,
                    read_f32(crate::platform::rel(F32_80B2C350)) as f64,
                    read_f32(crate::platform::rel(F32_80B2C380)) as f64,
                    (lane + crate::game::layouts::DaEnCloud::OFFSET_UNK_5B0) as u32,
                );
                let shrunk = read_f32(lane + DaEnCloud::OFFSET_UNK_5B0);
                write_f32(lane + DaEnCloud::OFFSET_UNK_5B0, shrunk);
                write_f32(lane + DaEnCloud::OFFSET_UNK_5B4, shrunk);
            } else if now == 3 {
                // observed: `lbz r3,3(r21)` and `cmpli r3,8` (bge subtracts 8).
                let raw3 = platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3);
                let adjusted = if raw3 >= 8 { raw3 - 8 } else { 0 };
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 1, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 1));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 2, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 2));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3, adjusted);
                // observed: `cmpi r0,0` (bne) and `cmp r17,r0` (bne) gate the
                // `0x80064D10(actor, 1)` landing call.
                if adjusted == 0 && index == chikuwa.wake_count() as usize {
                    let timer = platform::read_i32(seg + DaEnCloud::OFFSET_UNK_1550);
                    // `cmpi r16,0; bgt` skips the call.
                    if timer <= 0 {
                        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
                    }
                    platform::write_u32(seg + DaEnCloud::OFFSET_UNK_1550, timer.wrapping_sub(1) as u32);
                }
                speed = adjusted as f32 / read_f32(crate::platform::rel(F32_80B2C384));
            }

            // observed: `cmpi r27,0` (beq) and `lwz r0,0x5F4` (beq) - a live
            // `0x5F4` word forces the segment into state 3.
            if owner != 0 && parent.force_state3() != 0 {
                platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, 3);
            }

            // observed: `lfs f16,0x7B00` then the four-player nearest scan.
            level = chikuwa.alpha_level();
            for slot in 0..4usize {
                // observed: `lfs f0,0x7AF0(r19)` / `fmuls f14,f0,f29`
                // (`f29 = lfs 0x8(r28)`, 80.0 at `0x80B2C2B0`).
                let threshold = crate::game::layouts::DaEnCloud::at(actor).unk_7af0_at_f32(slot);
                let limit = threshold * read_f32(crate::platform::rel(PLAYER_REACH));
                let found = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
                if found == 0 || call2(DA_PL_BASE_IS_STATUS, found as u32, 0x53) != 0 {
                    continue;
                }
                // observed: `lfs f0,172(r18)` / `lfs f1,176(r18)` + 10.0 /
                // `lfs f0,96(r1)` - (player x, player y + 10, segment z).
                let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
                write_f32(probe.as_mut_ptr() as usize, DBaseActor::at(found as usize).pos().x());
                write_f32(
                    probe.as_mut_ptr() as usize + 4,
                    DBaseActor::at(found as usize).pos().y() + read_f32(crate::platform::rel(F32_80B2C388)),
                );
                write_f32(probe.as_mut_ptr() as usize + 8, point[2]);
                // observed: 0x801C1650 returns the squared distance in f1, and
                // 0x802BE470 (a square root) takes it straight from f1.
                let squared =
                    call2_ret_f32(PSVEC_SQUARE_DISTANCE, probe.as_mut_ptr() as u32, (vec + crate::game::layouts::DaEnCloud::OFFSET_UNK_4430) as u32);
                let distance = w141_sqrtf(squared);
                if distance < limit {
                    write_f32(vec + DaEnCloud::OFFSET_UNK_82DC, f32::from_bits(probe[0]));
                    write_f32(vec + DaEnCloud::OFFSET_UNK_82E0, f32::from_bits(probe[1]));
                    write_f32(vec + DaEnCloud::OFFSET_UNK_82E4, f32::from_bits(probe[2]));
                    platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, 10);
                }
            }

            if platform::read_u32(seg + DaEnCloud::OFFSET_UNK_2CC0) == 10 {
                // observed: `bl 0x80A3A0A0(sp+88, +0x82DC, sp+76)`.
                let mut offset = crate::platform::GuestLocal::new( [0u32; 3]);
                platform::in_frame(crate::platform::rel(0x80A3_A0A0u32), || cloud_normalize_direction_between_points_80a3a0a0(vec + crate::game::layouts::DaEnCloud::OFFSET_UNK_4430, vec + crate::game::layouts::DaEnCloud::OFFSET_UNK_82DC, offset.as_mut_ptr() as usize));
                // observed: `fmuls f1,f31,f1` / `fsubs` against `+0x5BA0`.
                let dx = read_f32(crate::platform::rel(F32_80B2C38C)) * f32::from_bits(offset[0]);
                let dy = read_f32(crate::platform::rel(F32_80B2C38C)) * f32::from_bits(offset[1]);
                write_f32(vec + DaEnCloud::OFFSET_UNK_5BA0, read_f32(vec + DaEnCloud::OFFSET_UNK_5BA0) - dx);
                write_f32(vec + DaEnCloud::OFFSET_UNK_5BA4, read_f32(vec + DaEnCloud::OFFSET_UNK_5BA4) - dy);
                write_f32(vec + DaEnCloud::OFFSET_UNK_5BA8, read_f32(vec + DaEnCloud::OFFSET_UNK_5BA8));
                // observed: `lbz r3,3(r21)` / `cmpli r3,17` (bge subtracts 17).
                let raw3 = platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3);
                let adjusted = if raw3 >= 17 { raw3 - 17 } else { 0 };
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 1, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 1));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 2, platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 2));
                platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3, adjusted);
                speed = adjusted as f32 / read_f32(crate::platform::rel(F32_80B2C384));
                if adjusted == 0 {
                    platform::write_u32(seg + DaEnCloud::OFFSET_UNK_2CC0, 3);
                }
            }
        }

        // --- shared per-segment tail (`0x80A3AD0C`) -------------------------
        // observed: `lbz r3,0x7B09` / `addi r0,r3,254` / `cmpli 1`.
        let shade = chikuwa.shade();
        // `fmuls f16,f16,f15`.
        level *= speed;
        // `bgt` keeps 0xFF: shades 2 and 3 tint red and green to 250.
        let (red, green) = if shade.wrapping_sub(2) <= 1 {
            (250u8, 250u8)
        } else {
            (0xFFu8, 0xFFu8)
        };
        // observed: `lfd 163.0` / `fmuls f0,f0,f16` / `fctiwz` / `stb`.
        let alpha = (read_f32(crate::platform::rel(F32_80B2C394)) * level) as i32 as u8;
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_1D20, red);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_1D21, green);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_1D22, 0xFF);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_1D23, alpha);
        // observed: `lbz r0,3(r21)` kept as the alpha of `{199, 207, 0xFF, a}`.
        let fade = platform::read_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0, 199);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 1, 207);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 2, 0xFF);
        platform::write_u8(seg + DaEnCloud::OFFSET_UNK_24F0 + 3, fade);
    }

    // observed: the tail commit of the 150-segment body.
    call4_f64x3(
        PSMTX_TRANS,
        read_f32(crate::platform::rel(F32_80B2C314)) as f64,
        read_f32(crate::platform::rel(F32_80B2C314)) as f64,
        chikuwa.scale_z() as f64,
        body.matrix_addr(),
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, chikuwa.element_addr(), body.matrix_addr());
    // observed: 1.0 / 0.25 / 0.1 / 0.001 into the `+0x7B00` band
    // (`lfs f4,0xF0(r28)` is 0x80B2C398, not 0x80B2C390).
    call5_f64x4(
        S_LIB_ADD_CALC,
        read_f32(crate::platform::rel(F32_80B2C330)) as f64,
        read_f32(crate::platform::rel(F32_80B2C338)) as f64,
        read_f32(crate::platform::rel(F32_80B2C344)) as f64,
        read_f32(crate::platform::rel(F32_80B2C398)) as f64,
        (actor + DaEnCloud::OFFSET_ALPHA_LEVEL) as u32,
    );
}
