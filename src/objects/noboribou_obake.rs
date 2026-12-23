//! `daNoboribouObake_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80705540Target};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaNoboribouObake, FBase};
use crate::game::layouts::{DaNoboribouObakeHolder, DaNoboribouObakePosition};


/// Allocates `0x408` bytes and constructs the `noboribou_obake` actor whose
/// vtable is `0x80804568`.
///
/// # Original
/// `FUN_80705540`, `0x80705540`, 116 bytes,
/// `work/ghidra/rel-d_basesNP/export/80705540_FUN_80705540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0`; writes
/// `+0x60`, `+0x394`, `+0x3B0`, `+0x3B4`, `+0x3F4` and `+0x3F8`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation and every store are explicit; the class name is
/// `// inferred:` from the adjacent `noboribou_obake` loader.
pub unsafe fn class_init_80705540() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x408) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_4568));
        abi_call1!(0x8006_9020, object + 0x394);
        DaNoboribouObake::at(object).set_unk_3b0(0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
        // observed: an interface half at +0x3F4 points back to the object.
        DaNoboribouObake::at(object).set_unk_3f4(crate::platform::rel(0x8080_4640));
        DaNoboribouObake::at(object).set_unk_3f8(object as u32);
    }
    object
}

/// Loads the `noboribou_obake` BRRES and binds its pane.
///
/// # Original
/// `FUN_80705710`, `0x80705710`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80705710_FUN_80705710.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_noboribou_obake_80804558` from
/// `s_g3d_noboribou_obake_brres_8080453c`, binds the same pane at `+0x3B4`,
/// and writes the model at `+0x3B0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn load_noboribou_model_80705710(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_4558u32),
        crate::platform::rel(0x8080_453Cu32)
    );
    DaNoboribouObake::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaNoboribouObake::OFFSET_UNK_3B0, crate::platform::rel(0x8080_4558u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Destroys the `0x80705xxx` height-follower actor.
///
/// This is the deleting destructor of the actor whose per-frame bodies are
/// [`execute_state_wait_80706510`]/[`execute_state_move_80706690`] and whose twelve 12-byte lane records start
/// at `+0x438` ([`bind_nut_empty_slot_80706410`]).
///
/// # Original
/// - Ghidra: `FUN_80705b00` at `0x80705B00` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705b00_FUN_80705b00.c`
///
/// # Arguments
/// * `this` - live actor of this family; part/child array at `+0x3B4`,
///   interface object at `+0x394`.
/// * `free` - caller delete flag; a positive value releases the storage.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Releases the `+0x3B4` member (`0x80169D20`, `-1`), the `+0x394` interface
/// (`0x80069060`, `-1`) and the base object (`0x800642B0`, `0`); for `free > 0`
/// it also calls `0x80162920(this)`.
///
/// # Safety
/// `this` must be `0` or a live object built by the matching constructor.
///
/// # Confidence
/// high - the null gate, both `li r4,-1` release arguments, the base destructor
/// and the signed `cmpi`/`bc 4,1` delete branch are read from the raw words.
pub unsafe fn destroy_height_follower_80705b00(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8016_9D20, this + 0x3B4, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x394, 0xFFFF_FFFF);
        abi_call2!(0x8006_42B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Emits `count` 16-unit-spaced screen lines starting at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80705890` at `0x80705890` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705890_FUN_80705890.c`
///
/// # Arguments
/// * `this` - object with screen x `+0xAC` and top y `+0xB0`.
/// * `count` - number of lines; the tail branch is a `do`/`while (--count != 0)`,
///   so a non-positive count runs `2^32 - 1` times, exactly as encoded.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80077860` emit per iteration on the graphics singleton `0x80429DD0`.
///
/// # Safety
/// The graphics singleton must be initialised. Ghidra's `unaff_GQR0` guards are
/// compiler noise for the scalar `psq_l`/`psq_st` spills and were dropped.
///
/// # Confidence
/// high - every iteration recomputes `(int)(-y)` with `fneg`+`fctiwz`, the step
/// is the literal `16.0` at `0x807CC620`, and the line id is `0x92`.
pub unsafe fn set_noboribou_tile_column_80705890(this: usize, count: u32) {
    let gfx = platform::read_u32(0x8042_9DD0);
    let x = DBaseActor::at(this).pos().x() as i32;
    let step = platform::read_f32(crate::platform::rel(0x807C_C620)); // 16.0
    let mut y = DBaseActor::at(this).pos().y();
    let mut remaining = count;
    loop {
        draw_screen_line(gfx, x, (-y) as i32, 0x92);
        y -= step;
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
}

/// Applies a position to the type-filtered `+0x3B8` object.
///
/// # Original
/// - Ghidra: `FUN_807057c0` at `0x8070_57C0` (204 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807057c0_FUN_807057c0.c`
///
/// # Arguments
/// * `this` - actor whose candidate object is at `+0x3B8`.
/// * `position` - pointer to three `f32` (`x`, `y`, `z`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Filters `+0x3B8` through the type word `0x802F_8FF0` (virtual `+0x08`),
/// builds a scratch handle with `0x8025_C660`/`0x8025_C470`, builds a matrix
/// from the position with `0x801C_0C60` and applies it through `0x8023_CFA0`.
///
/// # Safety
/// `position` must point to three readable floats; the accepted object must be
/// a valid NW4R drawable.
///
/// # Confidence
/// high - every call, argument register and the `0x802F_8FF0` type tag are
/// literal; it matches the already translated `scale_lift_huriko_texture_806caad0` shape.
pub unsafe fn apply_position_to_object_807057c0(this: usize, position: usize) {
    let mut type_word = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0);
    let mut object = DaNoboribouObake::at(this).unk_3b8() as usize;
    let accepted = object != 0
        && vmethod1(object, 0x08, (type_word.as_mut_ptr() as *mut u32) as u32) != 0;
    if !accepted {
        object = 0;
    }

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 20]);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);

    abi_call3!(0x8025_C660, scratch.as_mut_ptr() as u32, object, 0);
    let mut offset = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, scratch.as_mut_ptr() as u32, 0));
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(position),
        DaNoboribouObakePosition::at(position).unk_4(),
        DaNoboribouObakePosition::at(position).unk_8(),
        matrix.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (offset.as_mut_ptr() as *mut u32) as u32,
        0,
        matrix.as_mut_ptr() as u32
    );
}

/// Rebuilds the launch matrix of a billiard-style effect from the holder's
/// angles.
///
/// # Original
/// - Ghidra: `FUN_80705600` at `0x8070_5600` (260 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80705600_FUN_80705600.c`
///
/// # Arguments
/// * `this` - live actor; holder pointer `+4`.
/// * `mode` - matrix selector; `1` composes both angle channels `+0x3FC` and
///   `+0x404`, `2` only channel `+0x400`.
/// * `target` - address of the matrix pointer that is updated in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the target matrix into a 48-byte scratch block through
/// `0x801C_0500`, post-multiplies up to two rotation blocks built by
/// `0x801C_0BD0`/`0x801C_0C60` and concatenated with `0x801C_0540`, then copies
/// the result back into the pointed-to matrix.
///
/// # Safety
/// `target` must point to a writable matrix pointer and the holder at `+4`
/// must be valid. `0x801C_0500`/`0x801C_0540` follow the SDK
/// `(src)`/`(a, b, ab)` matrix ABI.
///
/// # Confidence
/// high - the `addic.` null-guard idiom hides the destination register of the
/// first `0x801C_0500` call in the export; the raw `addic. r4,r1,200` proves the
/// argument is the 48-byte local, and the trailing call reverses the two
/// pointers. The three-float forms load `0.0`/`1.0` from `0x807C_C618`/
/// `0x807C_C61C` and the angle from `+0x3FC`/`+0x400`/`+0x404`.
pub unsafe fn adjust_noboribou_node_matrix_80705600(this: usize, mode: u32, target: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_C618));
    let one = platform::read_f32(crate::platform::rel(0x807C_C61C));

    if mode == 1 {
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        let mut rotation = crate::platform::GuestLocal::new( [0f32; 12]);
        let destination = ActUnk80705540Target::at(target).unk_0() as usize;

        abi_call2!(0x801C_0500, destination, matrix.as_mut_ptr() as u32);

        let holder = FBase::at(this).params() as usize;
        call_f32x3_u32(
            0x801C_0BD0,
            zero,
            DaNoboribouObakeHolder::at(holder).unk_3fc(),
            zero,
            rotation.as_mut_ptr() as u32,
        );
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32,
            matrix.as_mut_ptr() as u32
        );

        call_f32x3_u32(
            0x801C_0C60,
            one,
            DaNoboribouObakeHolder::at(holder).unk_404(),
            one,
            rotation.as_mut_ptr() as u32,
        );
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32,
            matrix.as_mut_ptr() as u32
        );

        abi_call2!(0x801C_0500, matrix.as_mut_ptr() as u32, destination);
    } else if mode == 2 {
        let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
        let mut rotation = crate::platform::GuestLocal::new( [0f32; 12]);
        let destination = ActUnk80705540Target::at(target).unk_0() as usize;

        abi_call2!(0x801C_0500, destination, matrix.as_mut_ptr() as u32);

        let holder = FBase::at(this).params() as usize;
        call_f32x3_u32(
            0x801C_0BD0,
            zero,
            DaNoboribouObakeHolder::at(holder).unk_400(),
            zero,
            rotation.as_mut_ptr() as u32,
        );
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32,
            matrix.as_mut_ptr() as u32
        );

        abi_call2!(0x801C_0500, matrix.as_mut_ptr() as u32, destination);
    }
}
