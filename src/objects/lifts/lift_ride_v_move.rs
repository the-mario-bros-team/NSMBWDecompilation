//! `daLiftRideVMove_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Tears down the `+0x56C` motion block and the `+0x508` holder.
///
/// # Original
/// - Ghidra: `FUN_806d7b00` at `0x806D7B00` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7b00_FUN_806d7b00.c`
///
/// # Arguments
/// * `actor` - lift actor of the `0x5A0`-byte copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800BFFC0(actor + 0x56C)` and `0x800DAED0(actor + 0x508)`.
///
/// # Safety
/// Both sub-objects must have been constructed.
///
/// # Confidence
/// high - both calls and both offsets are literal.
pub unsafe fn fn_806d7b00(actor: usize) {
    abi_call1!(0x800B_FFC0, actor + 0x56C);
    abi_call1!(0x800D_AED0, actor + 0x508);
}

/// Spawns the burst when a player presses into the lift.
///
/// # Original
/// - Ghidra: `FUN_806d7b70` at `0x806D7B70` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7b70_FUN_806d7b70.c`
///
/// # Arguments
/// * `actor` - lift actor; input masks `+0x358`/`+0x35C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When either player input mask overlaps the actor masks: switches to
/// `0x8082D8A8` and calls the burst `0x806D7A30`. Unlike [`fn_806d4b50`] this
/// copy has no `+0x57C` restart and no pose copy.
///
/// # Safety
/// `actor` must be live and the interface object valid.
///
/// # Confidence
/// high - both input masks, the state object and the call are literal.
pub unsafe fn fn_806d7b70(actor: usize) {
    let input_a = platform::read_u32(0x8042_A078 + 4);
    let input_b = platform::read_u32(0x8042_A078);
    if (input_a & platform::read_u32(actor + 0x35C)) != 0
        || (input_b & platform::read_u32(actor + 0x358)) != 0
    {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D8A8));
        abi_call1!(crate::platform::rel(0x806D_7A30), actor);
    }
}

/// Resets the `+0x508` holder and the `+0xE8` motion triple.
///
/// # Original
/// - Ghidra: `FUN_806d7be0` at `0x806D7BE0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7be0_FUN_806d7be0.c`
///
/// # Arguments
/// * `actor` - lift actor of the `0x5A0`-byte copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80(actor + 0x508)` and copies `DAT_807CB768` into `+0xE8`,
/// `+0xEC` and `+0xF0`. That global is `0x00000000` in the synthetic image, so
/// the three stores zero the velocity triple.
///
/// # Safety
/// `actor` must be live and `+0x508` constructed.
///
/// # Confidence
/// high - the reset call, the three stores and the source address are literal;
/// the constant was read from `work/rels/elf/d_basesNP.elf`.
pub unsafe fn fn_806d7be0(actor: usize) {
    abi_call1!(0x800D_AE80, actor + 0x508);
    let value = platform::read_u32(crate::platform::rel(0x807C_B768));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(value));
}

/// Advances the two-slot rider cycle of the `0x5A0`-byte copy.
///
/// # Original
/// - Ghidra: `FUN_806d7c40` at `0x806D7C40` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7c40_FUN_806d7c40.c`
///
/// # Arguments
/// * `actor` - lift actor; slot index byte `+0x598`, two `u32` slots at `+0x584`,
///   record `+0x590`, counter `+0x594`, cycle block `+0x568`, output `+0xB0`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same command block as [`fn_806d4c10`] but writing into the position `+0xB0`;
/// on success the index becomes `index + 1 & 1`, and when `+0x594` is set with
/// no player input it switches to `0x8082D868` and calls `0x806D7A30`.
///
/// # Safety
/// `actor` must be live; `0x800C0260` must accept the four-word command block.
///
/// # Confidence
/// medium - every offset and store is literal; the roles of `0x800C0260`'s
/// arguments and of the two `+0x584` slots are inferred.
pub unsafe fn fn_806d7c40(actor: usize) {
    let mut command = crate::platform::GuestLocal::new( [0u32; 4]);
    let index = platform::read_u8(actor + 0x598) & 1;
    command[0] = index as u32;
    command[1] = platform::read_u32(actor + 0x590);
    command[2] = platform::read_u32(actor + 0x584 + index as usize * 4);
    let next = index + 1;
    command[3] = platform::read_u32(actor + 0x584 + ((next as usize * 4) & 4));
    if abi_call3!(
        0x800C_0260,
        actor + 0x568,
        command.as_mut_ptr() as u32,
        actor + 0xB0
    ) != 0
    {
        platform::write_u8(actor + 0x598, next & 1);
    }

    if platform::read_u32(actor + 0x594) != 0 {
        let input_a = platform::read_u32(0x8042_A078 + 4);
        let input_b = platform::read_u32(0x8042_A078);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + 0x358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D868));
            abi_call1!(crate::platform::rel(0x806D_7A30), actor);
        }
    }
}

/// Advances the `+0xB0` lift offset and pushes a nibble-scaled height through
/// virtual `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_806d7d60` at `0x806D7D60` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7d60_FUN_806d7d60.c`
///
/// # Arguments
/// * `this` - live actor; spawn nibble in the low four bits of `+0x4`, lift
///   speed `+0xEC`, lift offset `+0xB0`, reach origin `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0(this)`, stores `+0xB0 += +0xEC`, calls the `+0x60` vtable
/// slot `+0xE0` with `(float, this)`, then `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x60` vtable must be live and slot `+0xE0` must take `(f32, this)`.
///
/// # Confidence
/// high - byte-for-byte the `0x806D4D30` body with `+0x58C` replaced by `+0xB0`
/// and `0x807CB794 = 16.0` / `0x807CB76C = 0.5`; the instruction order and the
/// `rlwinm` nibble mask match.
pub unsafe fn fn_806d7d60(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    // observed: 0x807CB794 = 16.0 and 0x807CB76C = 0.5.
    let steps = ((platform::read_u32(this + 4) & 0xF) + 1) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    let reach = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + 0.5 * (16.0 * steps);
    let slot = ptr_at(ptr_at(this + 0x60) + 0xE0);
    call_f32_u32(slot, reach, this as u32);
    abi_call2!(0x8006_4F50, this, 0);
}
