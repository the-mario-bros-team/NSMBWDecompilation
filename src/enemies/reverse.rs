//! `daEnReverse_c`: 3 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnReverse};

/// Sample_tobira.bti, the door texture loaded onto the model holder (reverse_load_sample_tobira_texture_80af4f90).
const TEXTURE_NAME: usize = 0x80B6_340C;
/// Float subtracted from the door's +0xB0 position before it is copied to the target (reverse_toggle_target_layer_on_button_in_reach_80af5040).
const Y_OFFSET: usize = 0x80B3_1404;
/// Float the square root of the squared distance is compared against (reverse_toggle_target_layer_on_button_in_reach_80af5040).
const DISTANCE_LIMIT: usize = 0x80B3_1408;


/// Loads `Sample_tobira.bti` onto the door's model holder.
///
/// Resolves the texture, resets the holder at `+0x524`, attaches the texture
/// through `0x800077A0` and finishes the holder. The flag at `+0x570` is
/// cleared first and the result reports whether the texture was found.
///
/// # Original
/// - Ghidra: `FUN_80af4f90` at `0x80AF4F90` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4f90_FUN_80af4f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; texture slot at `+0x540`, holder at `+0x524`.
///
/// # Returns
/// `true` when the texture handle was non-zero.
///
/// # Side effects
/// Writes `+0x570`, runs the model-holder lifecycle and binds the texture.
///
/// # Safety
/// `this` must be a live actor and the resource manager of `0x8042A44C` open.
///
/// # Confidence
/// medium - the texture name and holder calls are explicit; the two `main.dol`
/// allocator roles are inferred from the surrounding holder sequence.
pub unsafe fn reverse_load_sample_tobira_texture_80af4f90(this: usize) -> bool {
    let door = DaEnReverse::at(this);
    door.set_unk_570(0);
    let texture = call4(
        LOADER_REQUEST,
        door.unk_55c_addr(),
        crate::platform::rel(TEXTURE_NAME as u32), // "Sample_tobira.bti"
        0,
        platform::read_u32(0x8042_A44C),
    );
    if texture != 0 {
        call5(
            D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
            door.model_block_addr(),
            0xFFFF_FFFF,
            platform::read_u32(DAT_80377C48),
            0,
            0x20,
        );
        call5(
            0x8000_77A0,
            door.texture_holder_addr(),
            texture,
            0xFFFF_FFFF,
            0x7F,
            door.model_block_addr(),
        );
        call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, door.model_block_addr());
    }
    texture != 0
}

/// Toggles the door when player 2 presses the interaction button nearby.
///
/// The controller object is taken from the global pointer table at
/// `0x80377C88[param_3]`; its vtable slot `+0x20` is asked about button `2`.
/// When that succeeds and `target` is non-null, the actor's position is copied
/// (with a small y offset) onto the target, and a timer read from `0x802BE470`
/// flips the open flag at `+0x38F` once it falls below the constant at
/// `0x80B31408`.
///
/// # Original
/// - Ghidra: `FUN_80af5040` at `0x80AF5040` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5040_FUN_80af5040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; position at `+0xAC..+0xB4`.
/// * `target` - contact object receiving the position at `+0xAC`.
/// * `controller_index` - index into the controller pointer table.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// May write the target position, the target's `+0x38F` flag and the door's
/// position through `0x801C1650`.
///
/// # Safety
/// The controller pointer at `0x80377C88 + index*4` must be a valid object
/// with a vtable slot `+0x20`, and `target` must be a live actor.
///
/// # Confidence
/// medium - the vtable dispatch and the flag toggle are explicit; the meaning
/// of `0x802BE470` and of the pointer table entry is inferred from their use.
pub unsafe fn reverse_toggle_target_layer_on_button_in_reach_80af5040(this: usize, target: usize, controller_index: i32) {
    let door = DaEnReverse::at(this);
    let target_body = DBaseActor::at(target);
    let target_view = DActor::at(target);
    let controller = platform::read_u32(0x8037_7C88 + (controller_index as usize) * 4) as usize;
    let vtable = platform::read_u32(controller) as usize;
    let pressed = call2(
        platform::read_u32(vtable + 0x20) as usize,
        controller as u32,
        2,
    );
    if pressed == 0 || target == 0 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = door.unk_ac();
    position[1] = (door.unk_b0() - read_f32(crate::platform::rel(Y_OFFSET))).to_bits();
    position[2] = target_body.pos().z().to_bits();
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let square_distance = crate::platform::guest_fn!(0x801C_1650usize, fn(u32, u32) -> f32);
    let squared = square_distance(target_body.pos().addr, position.as_mut_ptr() as u32);

    let sqrt = crate::platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    if (sqrt(squared) as f64) < (read_f32(crate::platform::rel(DISTANCE_LIMIT)) as f64) {
        let open = target_view.layer();
        target_view.set_layer(if open == 0 { 1 } else { 0 });
    }
}

/// Releases the door's model holder and texture holder when ownership changed.
///
/// Compares the owner word at `+0x538` with the current scene handle from
/// `0x8016A5D0`. On mismatch it runs the holder's `+0x10` vtable slot and the
/// `0x8008F310` unlink helper.
///
/// # Original
/// - Ghidra: `FUN_80af5280` at `0x80AF5280` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af5280_FUN_80af5280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; holder at `+0x540`, owner word at `+0x538`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// May call the holder's release slot and `0x8008F310`.
///
/// # Safety
/// `+0x540` must hold an object whose vtable slot `+0x10` is callable.
///
/// # Confidence
/// medium - the compare and both calls are literal; the two engine roles are
/// inferred from the compare against a scene handle.
pub unsafe fn reverse_release_holders_on_owner_change_80af5280(this: usize) -> u32 {
    let door = DaEnReverse::at(this);
    let owner = call0_ret_u32(0x8016_A5D0);
    if door.owner() != owner {
        let vtable = platform::read_u32(door.texture_holder_addr() as usize) as usize;
        call1(platform::read_u32(vtable + 0x10) as usize, door.texture_holder_addr());
        call1(LOADER_FREE_RESOUCE, door.unk_55c_addr());
    }
    1
}
