//! `daFloorDokanEight_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8067f4d0Claimed, ActUnk8067f4d0Record, ActUnk8067f4d0Transform};
use crate::game::layouts::{ActUnk8067fc80};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaFloorDokanEight, FBase};
use crate::game::layouts::{DaFloorDokanEightEntry, DaFloorDokanEightRecord, DaFloorDokanEightStatus};
use crate::game::layouts::{DaFloorDokanEightNode};


/// Runs the `daFloorDokanEight_c::StateID_Move` state.
///
/// Rotates the object yaw `+0x104` and the 24 `s16` pipe tilt angles
/// `+0x36F4..+0x3724` by the signed step `+0x3732` (added when the direction
/// byte `+0x348` is clear, subtracted when it is set), re-places the eight pipe
/// controllers at `+0x3D4` (stride `0x74`) at radius `400.0` with a `8192`-unit
/// angular stride, flushes the 48 `0xE4`-byte geometry blocks that span
/// `+0xC34..+0x36F4`, and finally pushes the per-player weights
/// `+0x3734[i]` into the player parameters when `+0x372C` is set.
///
/// # Original
/// - Ghidra: `FUN_80680fd0` at `0x80680FD0` (676 bytes)
/// - Symbol: `daFloorDokanEight_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80680fd0_FUN_80680fd0.c`
///
/// # Arguments
/// * `this` - the eight-pipe floor object; yaw `+0x104`, direction `+0x348`,
///   controllers `+0x3D4`, blocks `+0xC34`, tilts `+0x36F4`, weight flag
///   `+0x372C`, step `+0x3732`, weights `+0x3734`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 25 signed halves, moves and updates eight controllers, flushes 48
/// geometry blocks and may store clamped weights into up to four players.
///
/// # Safety
/// `this` must be a live floor object; `0x80680CD0` and the player lookups are
/// called without null tests, exactly as the binary does.
///
/// # Confidence
/// high - both arms of the tilt update, the 24-half span, the contiguous block
/// run and every constant are literal. Two corrections to the wave-150 prose:
/// the pipe call's `f2`/`f4` are `0.0` (`0x807C9664`), not `48.0` (which lives
/// at `0x807C9668` and is unused here), and the per-player neutral weight is
/// that same `0.0`, so every non-zero weight is applied.
pub unsafe fn execute_state_move_80680fd0(this: usize) {
    // observed: the two prologue helpers run before the tilt update.
    abi_call1!(crate::platform::rel(0x8068_0CD0), this); // unknown: unexported REL helper
    crate::platform::in_frame(crate::platform::rel(0x8068_0E80u32), || spawn_floor_dokan_effect_80680e80(this));

    let step = DaFloorDokanEight::at(this).unk_3732();
    if crate::game::layouts::DActor::at(this as usize).facing() != 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_sub(step) as u16) as i16);
        for block in 0..3usize {
            for j in 0..8usize {
                let off = 0x36F4 + block * 0x10 + j * 2;
                let v = platform::read_u16(this + off) as i16;
                platform::write_u16(this + off, v.wrapping_sub(step) as u16);
            }
        }
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_add(step) as u16) as i16);
        for block in 0..3usize {
            for j in 0..8usize {
                let off = 0x36F4 + block * 0x10 + j * 2;
                let v = platform::read_u16(this + off) as i16;
                platform::write_u16(this + off, v.wrapping_add(step) as u16);
            }
        }
    }

    // Pipe controllers: 16768 + yaw, then 8192 per pipe.
    let radius = platform::read_f32(crate::platform::rel(0x807C_9660)); // 400.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_9664)); // 0.0
    let index = platform::read_f32(crate::platform::rel(0x807C_9644)) as i32 // 16768.0 truncated
        + (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32;
    for k in 0..8usize {
        let node = this + 0x3D4 + k * 0x74;
        call_f32x5_u32x2(
            0x800D_B7D0,
            radius,
            zero,
            -radius,
            zero,
            -radius,
            node as u32,
            (index + k as i32 * 8192) as u32,
        );
        vmethod0(node, 0x0C);
        vmethod0(node, 0x10);
    }

    // Geometry flush: the two 24-block runs are contiguous.
    for n in 0..24usize {
        abi_call1!(0x8007_FDA0, this + 0xC34 + n * 0xE4);
        abi_call1!(0x8007_FDA0, this + 0x2194 + n * 0xE4);
    }

    if DaFloorDokanEight::at(this).unk_372c() != 0 {
        let neutral = zero;
        for i in 0..4usize {
            let w = platform::read_f32(this + DaFloorDokanEight::OFFSET_UNK_3734 + i * 4);
            if w != neutral {
                let player = abi_call1!(0x8005_F900, i) as usize;
                if player != 0 {
                    call_f32_u32(0x8005_7820, w, player as u32);
                }
            }
        }
    }
}


// ---------------------------------------------------------------------------
// Wave 20: actor model loaders (0x80680560..0x80696D50)
//
// Seventeen NW4R resource-loading methods from the stage-actor range. Each one
// starts a resource accessor (`0x800690C0`), loads a BRRES container through
// `0x800DF180`, resolves one or more models/clips, binds them, and releases the
// accessor (`0x800690E0`). The BRRES and pane strings name the actor family.
// ---------------------------------------------------------------------------

/// Loads the `circle_ground_holeD8` model.
///
/// # Original
/// `FUN_80680560`, `0x80680560`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/80680560_FUN_80680560.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x774` and the model
///   holder at `+0x7B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_circle_ground_holeD8_807ecc88` from
/// `s_g3d_circle_ground_holeD8_brres_807ecc68`, stores the container at
/// `+0x7AC`, and binds the model with the `0x20` draw priority.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn load_floor_dokan_model_80680560(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x774,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_CC88u32),
        crate::platform::rel(0x807E_CC68u32)
    );
    DaFloorDokanEight::at(actor).set_unk_7ac(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaFloorDokanEight::OFFSET_UNK_7AC, crate::platform::rel(0x807E_CC88u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x7B4,
        binding.as_mut_ptr() as u32,
        actor + 0x774,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x774);
}

/// Loads the `obj_dokan` model and fills a `0x88`-byte model pair array.
///
/// # Original
/// `FUN_80680610`, `0x80680610`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/80680610_FUN_80680610.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x790`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_dokan_807eccb4` from `s_g3d_obj_dokan_brres_807ecca0` and
/// stores the container at `+0x7B0`. For every `0x88`-byte slot from `+0x7F4`
/// up to (excluding) `+0xC34`, binds pane `s_obj_dokan_A_807eccc0` at the slot
/// and `s_obj_dokan_B_807ecccc` at slot `+0x40`, finalising both.
///
/// # Safety
/// `actor` must be a live actor with room for the array at `+0x7F4..+0xC34`.
///
/// # Confidence
/// high - the loop bounds, stride and both panes are explicit.
pub unsafe fn load_floor_dokan_panes_80680610(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x790,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_CCB4u32),
        crate::platform::rel(0x807E_CCA0u32)
    );
    DaFloorDokanEight::at(actor).set_unk_7b0(resource);

    // observed: the C uses a counted loop with stride 0x88 and bound +0xC34.
    let mut cursor = actor + 0x7F4;
    while cursor < actor + 0xC34 {
        let pane_a = abi_call2!(0x8023_9E30, actor + DaFloorDokanEight::OFFSET_UNK_7B0, crate::platform::rel(0x807E_CCC0u32));
        let mut pane_a_binding = crate::platform::GuestLocal::new( [pane_a]);
        abi_call6!(
            0x8016_9D90,
            cursor,
            pane_a_binding.as_mut_ptr() as u32,
            actor + 0x790,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, cursor);

        let pane_b = abi_call2!(0x8023_9E30, actor + DaFloorDokanEight::OFFSET_UNK_7B0, crate::platform::rel(0x807E_CCCCu32));
        let mut pane_b_binding = crate::platform::GuestLocal::new( [pane_b]);
        abi_call6!(
            0x8016_9D90,
            cursor + 0x40,
            pane_b_binding.as_mut_ptr() as u32,
            actor + 0x790,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, cursor + 0x40);

        cursor += 0x88;
    }
    abi_call1!(0x8006_90E0, actor + 0x790);
}

/// Allocates `0x3758` bytes and constructs an unnamed actor with four
/// callback tables and two resource accessors.
///
/// # Original
/// `FUN_8067F4D0`, `0x8067f4d0`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/8067f4d0_FUN_8067f4d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807ECCD8` at `+0x60`, builds the `0x74`-stride
/// callback table at `+0x3D4` (8 entries, callbacks `0x800DB6F0` and
/// `0x80650B00`), initialises the two accessors at `+0x774` and `+0x790`,
/// builds the `0x88`-stride table at `+0x7F4` (8 entries, `0x8067F5D0` and
/// `0x8067F610`), and builds two `0xE4`-stride tables at `+0xC34` and
/// `+0x2194` (24 entries, `0x8007F7A0` and `0x8007F810`).
///
/// # Safety
/// The allocator, base constructor, accessor and table builders must be ready.
///
/// # Confidence
/// high - all four table geometries and callback pairs are explicit.
pub unsafe fn class_init_8067f4d0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3758) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_CCD8));
        // unknown: 0x802DC9A0 builds callback tables (stride / count).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3D4,
            0x800D_B6F0,
            crate::platform::rel(0x8065_0B00u32),
            0x74,
            8
        );
        abi_call1!(0x8006_9020, object + 0x774);
        abi_call1!(0x8006_9020, object + 0x790);
        DaFloorDokanEight::at(object).set_unk_7ac(0);
        DaFloorDokanEight::at(object).set_unk_7b0(0);
        abi_call1!(0x8016_9CD0, object + 0x7B4);
        abi_call5!(
            0x802D_C9A0,
            object + 0x7F4,
            crate::platform::rel(0x8067_F5D0u32),
            crate::platform::rel(0x8067_F610u32),
            0x88,
            8
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0xC34,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            0x18
        );
        abi_call5!(
            0x802D_C9A0,
            object + 0x2194,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            0x18
        );
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 123: 0x8068 bucket, the untried 0x80688610..0x8068FDA0 block
// ---------------------------------------------------------------------------

/// Reduces an index modulo three.
///
/// The export prints the routine as two `subtract-3` loops because Ghidra
/// could not fold the compiler's divide-by-3 sequence back into a `%`. The
/// first block subtracts `0x18` (= 8 * 3) while decrementing a copy of the
/// quotient, which leaves the residue unchanged; the second loop then subtracts
/// three exactly `value / 3` times. The caller `FUN_80680ab0` uses the result
/// as a three-way slot number.
///
/// # Original
/// - Ghidra: `FUN_806809c0` at `0x806809C0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806809c0_FUN_806809c0.c`
///
/// # Arguments
/// * `value` - unsigned index.
///
/// # Returns
/// `value % 3`.
///
/// # Side effects
/// None; the local loop counters are the only writes.
///
/// # Safety
/// No pointers are touched.
///
/// # Confidence
/// medium - both loops are literal, but the first one is Ghidra's rendering of
/// the divide-by-3 magic-number correction; the residue-mod-3 invariant is what
/// makes the folded body provable.
pub unsafe fn fn_806809c0(value: u32) -> u32 {
    // observed: the C subtracts 0x18 (a multiple of 3) in the first loop and 3
    // in the second, so the returned word is the remainder modulo three.
    value % 3
}

/// Releases an object through two helpers and returns it.
///
/// When `this` is non-null it first calls `0x8015F800(this, 0)`; if `count` is
/// positive it then calls `0x802B9280(this, 0)`. The pointer is returned either
/// way.
///
/// # Original
/// - Ghidra: `FUN_80681480` at `0x80681480` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80681480_FUN_80681480.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `count` - release size; the second helper runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two deallocation calls.
///
/// # Safety
/// `this` must be null or a live object owned by this allocator.
///
/// # Confidence
/// high - the guard, both calls and the `li r4,0` are literal in the raw stream
/// and the export agrees.
pub unsafe fn destroy_floor_dokan_80681480(this: usize, count: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F800(this, 0) is the first release step.
        abi_call2!(0x8015_F800, this, 0);
        if count > 0 {
            // unknown: 0x802B9280(this, 0) is the allocator's free entry.
            abi_call2!(0x802B_9280, this, 0);
        }
    }
    this
}

/// Rebuilds the two mount-transform groups of the ring emitter from an angle.
///
/// # Original
/// - Ghidra: `FUN_80680720` at `0x80680720` (660 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80680720_FUN_80680720.c`
///
/// # Arguments
/// * `this` - emitter; `+0x7C` is the NW4R transform object, `+0xAC`/`+0xB0`/
///   `+0xB4` the source position and `+0x104` a signed angle halfword.
/// * `actor` - object whose `+0x80`/`+0x82`/`+0x84` signed halfwords are the
///   mount angles, whose own vtable slot `+0x14` is invoked, and whose
///   `+0x40` sibling repeats the same interface.
/// * `angle` - signed offset subtracted from `this[0x104]`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Translates and re-arms the transform at `this+0x7C` twice, calls three mount
/// setters (`0x8016EDD0`, `0x8016ECB0`, `0x8016EEF0`) and three transform
/// appliers (`0x8016A170`, `0x8016A150`, `0x8016A1A0`) for both `actor` and
/// `actor+0x40`, then runs each receiver's vtable slot `+0x14`.
///
/// # Safety
/// `this` and `actor` must expose the fields and vtables named above.
///
/// # Confidence
/// medium - every offset, constant and call target is literal; the four
/// `psq_l ...,qr3,w1` conversions need the main.dol GQR3 word, and the rotate
/// helper's parameter roles are inferred from its three-float signature.
pub unsafe fn rebuild_floor_dokan_mounts_80680720(this: usize, actor: usize, angle: i32) {
    // observed: `lfs` trio at the head, then three `lha` halfwords from the actor
    // and the signed `+0x104` angle; `h4` adds the two signed halfwords.
    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let z = DBaseActor::at(this).pos().z();
    let y_off = platform::read_f32(crate::platform::rel(0x807C_9660));
    let z_off = platform::read_f32(crate::platform::rel(0x807C_96A0));
    let radius1 = platform::read_f32(crate::platform::rel(0x807C_96A4));
    let radius2 = radius1 - platform::read_f32(crate::platform::rel(0x807C_96A8));
    let inv_scale = platform::read_f32(crate::platform::rel(0x807C_96AC));
    let base = DBaseActor::at(this).angle().z() as i32;
    let h7 = DaFloorDokanEight::at(actor).unk_80() as i32;
    let h6 = DaFloorDokanEight::at(actor).unk_82() as i32;
    let h4 = (DaFloorDokanEight::at(actor).unk_84() as i32) + base;
    let angle1 = (base - angle) as u16;
    let radians1 = (angle1 as f32) * inv_scale;
    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_9648)),
        platform::read_f32(crate::platform::rel(0x807C_9648)),
        platform::read_f32(crate::platform::rel(0x807C_9648)),
    ]);

    let base_y = y - y_off;
    let base_z = z - z_off;
    let cos1 = f32_of_f32(0x8023_7C40, radians1);
    let tx1 = x + radius1 * cos1;
    let angle2 = (base - angle) as u16;
    let radians2 = (angle2 as f32) * inv_scale;
    let sin1 = f32_of_f32(0x8023_7BD0, radians1);
    let ty1 = base_y + radius1 * sin1;

    call_f32x3_u32(
        0x801C_0BD0,
        tx1,
        ty1,
        base_z,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // Block D: the three mount angles on the `this+0x7C` object, in the order
    // h6, h7, h4 (r1+36, r1+32, r1+28 in the stream).
    let mut mount = crate::platform::GuestLocal::new( [0u16; 1]);
    mount[0] = h6 as u16;
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);
    mount[0] = h7 as u16;
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);
    mount[0] = h4 as u16;
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);

    // Block E: bind the transform, the 1.0 scale vector and a null, then run the
    // actor's own `+0x14` slot.
    abi_call2!(0x8016_A170, actor, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor, scale.as_mut_ptr() as usize);
    abi_call2!(0x8016_A1A0, actor, 0);
    vmethod0(actor, 0x14);

    let angle3 = (base - angle) as u16;
    let cos2 = f32_of_f32(0x8023_7C40, (angle3 as f32) * inv_scale);
    let tx2 = x + radius2 * cos2;
    let angle4 = (base - angle) as u16;
    let sin2 = f32_of_f32(0x8023_7BD0, (angle4 as f32) * inv_scale);
    let ty2 = base_y + radius2 * sin2;
    call_f32x3_u32(
        0x801C_0BD0,
        tx2,
        ty2,
        base_z,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // Block G: the same three mount angles plus the same three binders, but on
    // the sibling object at `actor+0x40`.
    let sibling = actor + FBase::OFFSET_MANAGER + 48;
    mount[0] = h6 as u16;
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);
    mount[0] = h7 as u16;
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);
    mount[0] = h4 as u16;
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, mount.as_mut_ptr() as usize);
    abi_call2!(0x8016_A170, sibling, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, sibling, scale.as_mut_ptr() as usize);
    abi_call2!(0x8016_A1A0, sibling, 0);
    vmethod0(sibling, 0x14);
}

/// Spawns the per-slot effect for player `this[+0x374D]` at the scaled position
/// around `this[+0xAC..+0xB4]`.
///
/// # Original
/// - Ghidra: `FUN_80680e80` at `0x80680E80` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80680e80_FUN_80680e80.c`
///
/// # Arguments
/// * `this` - manager object; `+0x374C` kind byte, `+0x374D` player index
///   (`-1` = inactive), `+0x3750` slot index, `+0x36F4` angle table,
///   `+0x3724` radial scale, `+0x2194` entry base with stride `0xE4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two trig calls, one player lookup through `0x8005F900`, and one spawn call
/// through `0x80050D40` with a three-float position.
///
/// # Safety
/// `this` must be a live manager and the resolved player must be valid.
///
/// # Confidence
/// medium - everything in the body is literal; the callee `0x80050D40` is an
/// unclaimed main.dol spawn helper, so the meaning of its fourth argument is
/// inferred from the call shape.
pub unsafe fn spawn_floor_dokan_effect_80680e80(this: usize) {
    let player_index = DaFloorDokanEight::at(this).unk_374d();
    // observed: `lbz` + `extsb` + `cmpi -1`.
    if player_index as i8 == -1 {
        return;
    }

    let index = DaFloorDokanEight::at(this).unk_3750() as usize;
    let radius = DaFloorDokanEight::at(this).unk_3724();
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_96AC));
    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y() - platform::read_f32(crate::platform::rel(0x807C_9660));
    let z = DBaseActor::at(this).pos().z();

    // observed: the same phase is recomputed for the two calls.
    let raw_phase = platform::read_u16(this + DaFloorDokanEight::OFFSET_UNK_36F4 + index * 2) as i16;
    let cosine_phase = raw_phase.wrapping_add(0x4000) as u16;
    let cosine = f32_of_f32(0x8023_7C40, cosine_phase as f32 * inverse256);
    let sine_phase = (platform::read_u16(this + DaFloorDokanEight::OFFSET_UNK_36F4 + index * 2) as i16)
        .wrapping_add(0x4000) as u16;
    let sine = f32_of_f32(0x8023_7BD0, sine_phase as f32 * inverse256);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = x + radius * cosine;
    position[1] = y + radius * sine;
    position[2] = z;

    let player = abi_call1!(0x8005_F900, player_index as i8 as i32);
    if player == 0 {
        return;
    }

    // unknown: 0x80050D40 is an unclaimed main.dol spawn helper; the arguments
    // are the player, the per-slot entry, the position and the kind byte.
    abi_call4!(
        0x8005_0D40,
        player,
        this + DaFloorDokanEight::OFFSET_UNK_2194 + index * 0xE4,
        position.as_ptr() as u32,
        DaFloorDokanEight::at(this).unk_374c()
    );
}

/// Creates the water-surface actor from the packed parameter word at `self+4`.
///
/// The `u32` at `+4` carries five fields: bit 0 is the facing flag, bits 8-11
/// the map ring index, bits 16-19 the vertical offset and bits 24-27 the
/// altitude ring. The body writes those into `+0x348`, `+0x374C`, `+0x3730`
/// (also mirrored at `+0x104`), computes the water height into `+0x3732`,
/// builds eight 0x74-byte wave segments, copies eight 0x88-byte node records,
/// then creates 24 pairs of render nodes from the 24 x 3 function-pointer table
/// at `0x807ECB48` and finally registers the looping sound and the next
/// `StateID`.
///
/// # Original
/// - Ghidra: `FUN_8067fc80` at `0x8067FC80` (1,676 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067fc80_FUN_8067fc80.c`
///
/// # Arguments
/// - `this`: water-surface actor; parameter word `+4`, ring byte `+0x348`,
///   altitude `+0x3730`/`+0x3732`, segments `+0x3D4` (8 x 0x74), node records
///   `+0x7F4` (8 x 0x88), node arrays `+0xC34`/`+0x2194` (24 x 0xE4),
///   transform `+0x36F4`, sound handle `+0x3728`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live actor, `*(void**)0x80429D40` the sound manager and
/// the `.data` table at `0x807ECB48` readable.
///
/// # Confidence
/// medium - the packed-word field extraction, the height formula, all eight
/// segments, the eight node records, the 24 triple table reads and every
/// constant are literal. The `0x8007FAD0`/`0x8007FD80`/`0x8007F900` NW4R
/// helpers and the `0x8082A728` `StateID` are named by slot only; the record
/// height at `+0x3724` is `400.0 - 48.0` (the wave-141 prose said `d - 48`).
pub unsafe fn create_floor_dokan_water_8067fc80(this: usize) -> u32 {
    let word = FBase::at(this).params();
    let vertical = ((word >> 4) & 0xF) as f32;
    // observed: (10.0 * (1.0 / 25.0)) * 32.0 * (1.0 + d), truncated to `s16`.
    let height = (10.0f32 * (1.0 / 25.0)) * 32.0 * (1.0 + vertical);

    DActor::at(this).set_facing((word & 1) as u8);
    DaFloorDokanEight::at(this).set_unk_374c(((word >> 8) & 0xF) as u8);
    // observed: ((word >> 24) & 0xF) << 12, negated and kept as `s16`.
    let ring = ((((word >> 24) & 0xF) << 12) as u16).wrapping_neg();
    DaFloorDokanEight::at(this).set_unk_3730((ring) as i16);
    DBaseActor::at(this).angle().set_z((ring) as i16);
    DBaseActor::at(this).scale().set_x(1.0);
    DBaseActor::at(this).scale().set_y(1.0);
    DBaseActor::at(this).scale().set_z(1.0);
    DBaseActor::at(this).pos().set_z(-10.0);
    DaFloorDokanEight::at(this).set_unk_3732((height as i32 as u16) as i16);
    if DActor::at(this).layer() == 1 {
        DBaseActor::at(this).pos().set_z(-3490.0);
    }
    ActUnk8067fc80::at(this).set_unk_b4(DBaseActor::at(this).pos().z() - 10.0 * (((word >> 16) & 0xF) as f32));

    abi_call1!(crate::platform::rel(0x8068_0560), this);
    abi_call1!(crate::platform::rel(0x8068_0610), this);

    // Eight wave segments, each rotated a further 45 degrees.
    for index in 0..8usize {
        let segment = this + 0x3D4 + index * 0x74;
        let phase = 16768i32
            .wrapping_add((index as i32) * 0x2000)
            .wrapping_add(DaFloorDokanEight::at(this).unk_3730() as i32);
        call_f32x5_u32x7(
            0x800D_B740,
            400.0,
            0.0,
            -400.0,
            0.0,
            -400.0,
            segment as u32,
            this as u32,
            phase as i16 as i32 as u32,
            0,
            7456,
            1,
            1,
        );
        platform::write_u8(this + index * 0x74 + 0x41E, platform::read_u8(0x8042_9D28));
        platform::write_u8(this + index * 0x74 + 0x41B, 0x0D);
        platform::write_u32(this + index * 0x74 + 0x410, 0x10000);
        abi_call1!(0x800D_AE80, segment);
    }

    DaFloorDokanEight::at(this).set_unk_3724(400.0 - 48.0);

    // Eight node records at `+0x7F4`, stride 0x88.
    for index in 0..8usize {
        let record = this + 0x7F4 + index * 0x88;
        DaFloorDokanEightRecord::at(record as usize).set_unk_80(DBaseActor::at(this).angle().x() as u16);
        DaFloorDokanEightRecord::at(record as usize).set_unk_82(DBaseActor::at(this).angle().y() as u16);
        let offset = (DBaseActor::at(this).angle().z())
            .wrapping_sub((index as i32 * 0x2000) as i16);
        DaFloorDokanEightRecord::at(record as usize).set_unk_84(offset as u16);
    }

    DBaseActor::at(this).center_offset().set_y(-400.0);
    DBaseActor::at(this).center_offset().set_x(0.0);
    DBaseActor::at(this).center_offset().set_z(0.0);

    // observed: the three UV pairs each node array cycles through, read from
    // the `0x807C9670..0x807C9690` block.
    let texture_a = crate::platform::GuestLocal::<[[f32; 2]; 3]>::new([[-18.0, -48.0], [-30.0, -2.0], [16.0, -2.0]]);
    let uv_a = crate::platform::GuestLocal::<[[f32; 2]; 3]>::new([[18.0, -80.0], [-16.0, -80.0], [30.0, -80.0]]);
    // observed 0x80680104/0x8068010C: the third pair of the 0x68 block is
    // (16.0, -2.0) and the third pair of the 0x50 block is (32.0, -80.0).
    let texture_b = crate::platform::GuestLocal::<[[f32; 2]; 3]>::new([[-18.0, -48.0], [-32.0, -2.0], [16.0, -2.0]]);
    let uv_b = crate::platform::GuestLocal::<[[f32; 2]; 3]>::new([[18.0, -80.0], [-16.0, -80.0], [32.0, -80.0]]);
    let scale = crate::platform::GuestLocal::new( [1.0f32, 1.0, 1.0]);
    let mut phase = DaFloorDokanEight::at(this).unk_3730();

    for node in 0..24usize {
        let sub = node % 3;
        let node_a = this + 0xC34 + node * 0xE4;
        let node_b = this + 0x2194 + node * 0xE4;
        let transform = this + 0x36F4 + node * 2;
        let table = crate::platform::rel(0x807E_CB48) + node * 12;
        let facing = DActor::at(this).layer() as u32;
        let triple = [
            platform::read_u32(table),
            platform::read_u32(table + 4),
            platform::read_u32(table + 8),
        ];

        call_u32x10(
            0x8007_FAD0,
            node_a as u32,
            this as u32,
            texture_a.elem_ptr(sub) as u32,
            uv_a.elem_ptr(sub) as u32,
            triple[0],
            triple[1],
            triple[2],
            1,
            facing,
            scale.as_ptr() as u32,
        );
        call_u32x10(
            0x8007_FAD0,
            node_b as u32,
            this as u32,
            texture_b.elem_ptr(sub) as u32,
            uv_b.elem_ptr(sub) as u32,
            triple[0],
            triple[1],
            triple[2],
            1,
            facing,
            scale.as_ptr() as u32,
        );

        ActUnk8067f4d0Transform::at(transform).set_unk_0(phase as u16);
        abi_call2!(0x8007_FD80, node_a, transform);
        abi_call2!(0x8007_FD80, node_b, transform);

        let status = this + node * 0xE4;
        if sub == 0 {
            DaFloorDokanEightStatus::at(status as usize).set_unk_d00(10);
            DaFloorDokanEightStatus::at(status as usize).set_unk_2260(10);
        } else {
            platform::write_u32(
                status + DaFloorDokanEightStatus::OFFSET_UNK_D04,
                DaFloorDokanEightStatus::at(status as usize).unk_d04() | 0x0080_0000,
            );
            platform::write_u32(
                status + DaFloorDokanEightStatus::OFFSET_UNK_2264,
                DaFloorDokanEightStatus::at(status as usize).unk_2264() | 0x0080_0000,
            );
        }
        platform::write_u32(
            status + DaFloorDokanEightStatus::OFFSET_UNK_D04,
            DaFloorDokanEightStatus::at(status as usize).unk_d04() | 0x0038_0000,
        );
        abi_call1!(0x8007_F900, node_a);
        platform::write_u32(
            status + DaFloorDokanEightStatus::OFFSET_UNK_2264,
            DaFloorDokanEightStatus::at(status as usize).unk_2264() | 0x0438_0000,
        );
        abi_call1!(0x8007_F900, node_b);

        if sub == 2 {
            phase = phase.wrapping_add(0x2000);
        }
    }

    DaFloorDokanEight::at(this).set_unk_374d(0xFF);
    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y() - 400.0,
        400.0,
        0.0,
    ]);
    let handle = abi_call2!(
        0x8006_6890,
        platform::read_u32(0x8042_9D40),
        position.as_ptr() as u32
    );
    DaFloorDokanEight::at(this).set_unk_3728(handle);
    vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_A728));
    1
}

/// Initialises the two 0x40-byte sub-objects owned by this record.
///
/// Calls the 0x40-byte record initialiser `0x80169CD0` on the record itself and
/// then on the sub-object at `+0x40`, and finally returns the record pointer, so
/// it is usable as a chained constructor tail.
///
/// # Original
/// - Ghidra: `FUN_8067f5d0` at `0x8067F5D0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f5d0_FUN_8067f5d0.c`
///
/// # Arguments
/// * `record` - the 0x80-byte record to initialise; its second sub-object
///   starts at `+0x40`.
///
/// # Returns
/// `record` unchanged.
///
/// # Side effects
/// `0x80169CD0` writes each 0x40-byte record's embedded list/model header.
///
/// # Safety
/// `record` must point to 0x80 writable bytes.
///
/// # Confidence
/// high - both calls, the `+0x40` displacement and the `mr r3,r31` return are
/// literal; `0x80169CD0` is the 0x40-byte sub-object initialiser listed in
/// `docs/COVERAGE_WAVE10_BASES.md:216` and `COVERAGE_WAVE20_BASES.md:97`.
pub unsafe fn init_floor_dokan_record_8067f5d0(record: usize) -> usize {
    abi_call1!(0x8016_9CD0, record);
    abi_call1!(0x8016_9CD0, record + 0x40);
    record
}

/// Releases both sub-objects of a record and optionally frees it.
///
/// Twin of [`s_f_state_virtual_id_da_waki_parabom_destruct`] for the 0x40-byte model/anim holder pair: when
/// `record` is non-null it runs `0x80169D20(record + 0x40, -1)` and
/// `0x80169D20(record, -1)`, then calls the heap free `0x802B9280` when
/// `free > 0`. The record is returned either way.
///
/// # Original
/// - Ghidra: `FUN_8067f610` at `0x8067F610` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067f610_FUN_8067f610.c`
///
/// # Arguments
/// * `record` - record to release, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `record` unchanged.
///
/// # Side effects
/// Releases two 0x40-byte holders and may free `record`.
///
/// # Safety
/// `record` must be null or a live record produced by [`init_floor_dokan_record_8067f5d0`].
///
/// # Confidence
/// high - both release calls, the `-1` argument, the signed `free > 0` test
/// and the reload of `r30` into `r3` are literal.
pub unsafe fn destroy_floor_dokan_record_8067f610(record: usize, free: i32) -> usize {
    if record != 0 {
        abi_call2!(0x8016_9D20, record + 0x40, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, record, 0xFFFF_FFFF);
        if free > 0 {
            abi_call1!(0x802B_9280, record);
        }
    }
    record
}

/// Rebuilds the four per-player slot flags and the four published levels.
///
/// Zeroes `+0x372C` and the eight `+0x3734..+0x374B` words/bytes, then for each
/// of the eight `0x74`-stride blocks reads the `+0x3E4` node chain: for every
/// node whose element is non-null and has kind `+0x38C == 1` or `2`, the actor
/// vtable slot `+0x6C` (via `+0x60`) yields a record whose signed first byte is
/// a slot index; a valid index sets that `+0x3744` slot byte. A second loop over
/// the four slots re-seeds `+0x3734 + i*4` from the signed halfword
/// `+0x3732`: `0.5 * (±(400.0 * f(0.00390625 * (u16)angle)))`, negated when
/// `+0x348` is clear, and sets `+0x372C = 1` for every slot it seeded. The four
/// `+0x3744` bytes are finally copied to `+0x3748`.
///
/// # Original
/// - Ghidra: `FUN_80680cd0` at `0x80680CD0` (424 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80680cd0_FUN_80680cd0.c`
///
/// # Arguments
/// * `this` - manager; node chains `+0x3E4 + block*0x74`, source angle
///   `+0x3732`, variant byte `+0x348`, outputs `+0x372C..+0x374B`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x372C` latch, the four `+0x3734` floats, the eight slot bytes
/// and copies `+0x3744..+0x3747` to `+0x3748..+0x374B`. Calls the actor slot and
/// `0x80237BD0`.
///
/// # Safety
/// `this` must be live through `+0x374B`; every node element must be a live
/// actor with a `+0x60` vtable.
///
/// # Confidence
/// medium - every offset, the `8`/`0xC0`-derived `0x74` block stride, the
/// `+0x38C` kinds, the `+0x6C` slot and the four-slot loop are literal, and
/// `GQR3 = 0x00050005` makes the `psq_l ...,qr3` load a plain `u16`. The roles
/// of `0x80237BD0` (angle-to-unit conversion) and of the `+0x3732` halfword are
/// `// inferred:`; the `unaff_GQR0`/`ldexpf` blocks are `f29..f31` spills and
/// are not emitted.
pub unsafe fn rebuild_floor_dokan_slot_levels_80680cd0(this: usize) {
    // observed: 0x807C9664 is 0.0f, used as the initial value of every output.
    let zero = platform::read_u32(crate::platform::rel(0x807C_9664));
    DaFloorDokanEight::at(this).set_unk_372c(0);
    DaFloorDokanEight::at(this).set_unk_3744(0);
    DaFloorDokanEight::at(this).set_unk_3734(f32::from_bits(zero));
    DaFloorDokanEight::at(this).set_unk_3745(0);
    DaFloorDokanEight::at(this).set_unk_3738(f32::from_bits(zero));
    DaFloorDokanEight::at(this).set_unk_3746(0);
    DaFloorDokanEight::at(this).set_unk_373c(f32::from_bits(zero));
    DaFloorDokanEight::at(this).set_unk_3747(0);
    DaFloorDokanEight::at(this).set_unk_3740(f32::from_bits(zero));

    let mut block = 0usize;
    while block < 8 {
        let mut node = platform::read_u32(this + block * 0x74 + 0x3E4) as usize;
        while node != 0 {
            let element = DaFloorDokanEightNode::at(node).unk_4() as usize;
            if element != 0 {
                let kind = DActor::at(element).kind();
                if kind == 1 || kind == 2 {
                    // observed: `(**(code **)(*(int *)(element + 0x60) + 0x6C))()`
                    // returns the record pointer in r3; its first byte is the slot.
                    let record = actor_method0(element, 0x6C) as usize;
                    let slot = ActUnk8067f4d0Record::at(record).unk_0() as i8;
                    if slot != -1 {
                        // observed: `add r3,r31,r0` with `r0` sign-extended.
                        platform::write_u8(
                            (this + DaFloorDokanEight::OFFSET_UNK_3744).wrapping_add(slot as isize as usize),
                            1,
                        );
                    }
                }
            }
            node = DaFloorDokanEightNode::at(node).unk_c() as usize;
        }
        block += 1;
    }

    // observed: 0x807C9660 = 400.0f, 0x807C96AC = 0.00390625f, 0x807C96B0 = 0.5f.
    let scale = platform::read_f32(crate::platform::rel(0x807C_9660));
    let quant = platform::read_f32(crate::platform::rel(0x807C_96AC));
    let half = platform::read_f32(crate::platform::rel(0x807C_96B0));

    let mut index = 0usize;
    while index < 4 {
        if platform::read_u8(this + index + 0x3748) == 1
            && platform::read_u8(this + index + 0x3744) == 0
        {
            // observed: `lha`/`sth` round-trip then `psq_l ...,qr3` gives the
            // unsigned 16-bit sample (GQR3 load type 5, scale 0).
            let sample = DaFloorDokanEight::at(this).unk_3732() as u16 as f32;
            let angle = call_f32_f32(0x8023_7BD0, quant * sample);
            let mut value = scale * angle;
            if DActor::at(this).facing() == 0 {
                value = -value;
            }
            platform::write_f32(this + DaFloorDokanEight::OFFSET_UNK_3734 + index * 4, half * value);
            DaFloorDokanEight::at(this).set_unk_372c(1);
        }
        index += 1;
    }

    platform::write_u8(this + DaFloorDokanEight::OFFSET_UNK_3748, DaFloorDokanEight::at(this).unk_3744());
    platform::write_u8(this + DaFloorDokanEight::OFFSET_UNK_3749, DaFloorDokanEight::at(this).unk_3745());
    platform::write_u8(this + DaFloorDokanEight::OFFSET_UNK_374A, DaFloorDokanEight::at(this).unk_3746());
    platform::write_u8(this + DaFloorDokanEight::OFFSET_UNK_374B, DaFloorDokanEight::at(this).unk_3747());
}

/// Per-slot landing handler: when the actor is in state 1 or 2, claims the
/// `+0x374D`/`+0x3750` slot and tests the slot's `+0xCD8 - +0xCE0` distance.
///
/// # Original
/// - Ghidra: `FUN_80680ab0` at `0x8068_0AB0` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80680ab0_FUN_80680ab0.c`
///
/// # Arguments
/// * `index` - slot number, also the `% 3` selector for [`fn_806809c0`].
/// * `table` - base of the `0xE4`-stride slot array (slot word at `+0xD0C`,
///   distances at `+0xCD4..+0xCE0`, shared `+0x374D`/`+0x3750` claim fields).
/// * `actor` - state owner; state byte at `+0x38C`, vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `index % 3 == 0`, bit `0x10` of the slot word is set and
/// `0x80056CF0(actor, 0xA4)` is non-zero, copies the first byte returned by
/// actor slot `+0x6C` into `table + 0x374D` and stores `index` at
/// `table + 0x3750`. Then, when `+0xCD8 - +0xCE0 > 0.0`, calls
/// `0x80056370(actor, table, 1)`.
///
/// # Safety
/// `table` must hold at least `index + 1` slots, `actor` must be live, and
/// `index % 3 == 0` must imply a valid `+0x6C` slot.
///
/// # Confidence
/// high - the 1-or-2 state guard, the `% 3` gate, the `0x10` mask (MSB bit 27),
/// the two `0xE4` strides and the `0.0` threshold are all literal. The two dead
/// component subtractions at `+0xCD4`/`+0xCDC` are not reproduced.
pub unsafe fn handle_floor_dokan_landing_80680ab0(index: u32, table: usize, actor: usize) {
    let state = DActor::at(actor).kind();
    if state != 1 && state != 2 {
        return;
    }

    if fn_806809c0(index) == 0 {
        let entry = table + index as usize * 0xE4;
        if DaFloorDokanEightEntry::at(entry as usize).unk_d0c() & 0x10 != 0
            && abi_call2!(0x8005_6CF0, actor, 0xA4) != 0
        {
            let claimed = actor_method0(actor, 0x6C) as usize;
            DaFloorDokanEight::at(table).set_unk_374d(ActUnk8067f4d0Claimed::at(claimed).unk_0());
            DaFloorDokanEight::at(table).set_unk_3750(index);
        }
    }

    let entry = table + index as usize * 0xE4;
    if DaFloorDokanEightEntry::at(entry as usize).unk_cd8() - DaFloorDokanEightEntry::at(entry as usize).unk_ce0()
        > platform::read_f32(crate::platform::rel(0x807C_9664))
    {
        abi_call3!(0x8005_6370, actor, table, 1);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806815a0` at `0x806815A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806815a0_FUN_806815a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806815a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806815d0` at `0x806815D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806815d0_FUN_806815d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806815d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
