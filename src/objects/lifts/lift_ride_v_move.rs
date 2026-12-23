//! `daLiftRideVMove_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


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
    let masks = platform::read_u32(0x8042_A078) as usize;
    let input_a = platform::read_u32(masks + 4);
    let input_b = platform::read_u32(masks);
    if (input_a & platform::read_u32(actor + 0x35C)) != 0
        || (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) != 0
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
        actor + DBaseActor::OFFSET_POS + 4
    ) != 0
    {
        platform::write_u8(actor + 0x598, next & 1);
    }

    if platform::read_u32(actor + 0x594) != 0 {
        // `lwz r5,-0x5F88(r3)`: `0x8042A078` holds a pointer to the two words.
        let input = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(input + 4);
        let input_b = platform::read_u32(input);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) == 0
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


/// Allocates and constructs the unnamed `0x5A0`-byte lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d7570` at `0x806D7570` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7570_FUN_806d7570.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806d7570(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x5A0`-byte allocation fails.
///
/// # Side effects
/// Same skeleton as [`fn_806d44b0`] with the smaller `0x5A0` object and the
/// vtable `0x807FB32C`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store and call argument is explicit; the class
/// identity is `// unknown:`.
pub unsafe fn fn_806d7570() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5A0) as usize;
    if actor != 0 {
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u8(actor + 0x3D0, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_B32C));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        platform::write_u32(actor + 0x3F0, 0);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3F4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3,
        );
        abi_call1!(0x800D_B130, actor + 0x508);
    }
    actor
}

/// Releases one lift actor of the `0x590`-byte copy and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806d8140` at `0x806D8140` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8140_FUN_806d8140.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer, as the C does.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` when non-null and `0x802B9280(actor)` when
/// `free > 0`.
///
/// # Safety
/// `actor` must be a live object of this family.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_806d8140(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Spawns the same `Wm_en_burst_ss` row from the alternate count field.
///
/// # Original
/// - Ghidra: `FUN_806d7a30` at `0x806D7A30` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d7a30_FUN_806d7a30.c`
///
/// # Arguments
/// * `this` - actor; count field `+0x58C`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns `(this[0x58C] * 0.0625) as i32` effects through `0x8016C890`.
///
/// # Safety
/// `this` must be live and `0x8016C890` must accept the effect descriptor.
///
/// # Confidence
/// high - the body is [`fn_806d4a20`] with the `0x807CB788..0x807CB794` pool
/// (0.0625, 8.0, 32.0, 16.0) and the descriptor string at `0x807FB31C`, which
/// is also `"Wm_en_burst_ss"`.
pub unsafe fn fn_806d7a30(this: usize) {
    let count = (platform::read_f32(this + 0x58C) * platform::read_f32(crate::platform::rel(0x807C_B788))) as i32;
    let step = platform::read_f32(crate::platform::rel(0x807C_B794)); // 16.0
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x() + platform::read_f32(crate::platform::rel(0x807C_B78C)), // +8.0
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z() + platform::read_f32(crate::platform::rel(0x807C_B790)), // +32.0
    ]);

    let mut index = 0i32;
    while index < count {
        abi_call5!(0x8016_C890, crate::platform::rel(0x807F_B31Cu32), 0, position.as_mut_ptr(), 0, 0);
        position[0] += step;
        index += 1;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d8260` at `0x806D8260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8260_FUN_806d8260.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d8260` at `0x806D8260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8260_FUN_806d8260.c`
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
pub unsafe fn fn_806d8260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d8290` at `0x806D8290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8290_FUN_806d8290.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d8290` at `0x806D8290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d8290_FUN_806d8290.c`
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
pub unsafe fn fn_806d8290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
