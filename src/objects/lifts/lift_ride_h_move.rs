//! `daLiftRideHMove_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};


/// Tears down the `+0x57C` motion block and the `+0x508` holder.
///
/// # Original
/// - Ghidra: `FUN_806d4af0` at `0x806D4AF0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4af0_FUN_806d4af0.c`
///
/// # Arguments
/// * `actor` - lift actor of the `0x5C8`-byte copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800BFFC0(actor + 0x57C)` and `0x800DAED0(actor + 0x508)`.
///
/// # Safety
/// Both sub-objects must have been constructed.
///
/// # Confidence
/// high - both calls and both offsets are literal.
pub unsafe fn fn_806d4af0(actor: usize) {
    abi_call1!(0x800B_FFC0, actor + 0x57C);
    abi_call1!(0x800D_AED0, actor + 0x508);
}

/// Snaps the actor to the `+0x588` pose and spawns the burst when a player
/// presses into it.
///
/// # Original
/// - Ghidra: `FUN_806d4b50` at `0x806D4B50` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4b50_FUN_806d4b50.c`
///
/// # Arguments
/// * `actor` - lift actor; input masks `+0x358`/`+0x35C`, pose `+0x588..+0x590`,
///   motion block `+0x57C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When either player input mask overlaps the actor masks: restarts
/// `0x800BFF90(actor + 0x57C)`, switches to `0x8082D6D0`, copies the pose into
/// `+0xAC..+0xB4` and calls the burst `0x806D4A20`.
///
/// # Safety
/// `actor` must be live and the interface object valid.
///
/// # Confidence
/// high - both input masks, the three pose copies and the state object are
/// literal; the burst callee 0x806D4A20 stays untranslated (paired-single
/// export) and is called by address.
pub unsafe fn fn_806d4b50(actor: usize) {
    let masks = platform::read_u32(0x8042_A078) as usize;
    let input_a = platform::read_u32(masks + 4);
    let input_b = platform::read_u32(masks);
    if (input_a & platform::read_u32(actor + 0x35C)) != 0
        || (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) != 0
    {
        abi_call1!(0x800B_FF90, actor + 0x57C);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D6D0));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DaLiftRideHMove::at(actor as usize).unk_588()));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(crate::game::layouts::DaLiftRideHMove::at(actor as usize).unk_58c().to_bits()));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaLiftRideHMove::at(actor as usize).unk_590()));
        abi_call1!(crate::platform::rel(0x806D_4A20), actor);
    }
}

/// Advances the two-slot rider cycle and spawns the burst when it completes.
///
/// # Original
/// - Ghidra: `FUN_806d4c10` at `0x806D4C10` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4c10_FUN_806d4c10.c`
///
/// # Arguments
/// * `actor` - lift actor; slot index byte `+0x348`, two `u32` slots at `+0x5A4`,
///   record `+0x5B8`, counter `+0x5B4`, cycle block `+0x578`, output `+0x5A0`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the four-word command block `{index, +0x5B8, slot[index], slot[next]}`
/// and hands it to `0x800C0260(actor + 0x578, block, actor + 0x5A0)`; when that
/// reports success the index becomes `index + 1 & 1` (the C's `iVar2 & 1`).
/// When `+0x5B4` is set and neither player input mask overlaps the actor masks,
/// switches to `0x8082D690` and calls the burst `0x806D4A20`.
///
/// # Safety
/// `actor` must be live; `0x800C0260` must accept the four-word command block.
///
/// # Confidence
/// medium - every offset and store is literal; the argument roles of
/// `0x800C0260` and the meaning of the two `+0x5A4` slots are inferred from the
/// index arithmetic.
pub unsafe fn fn_806d4c10(actor: usize) {
    let mut command = crate::platform::GuestLocal::new( [0u32; 4]);
    let index = crate::game::layouts::DActor::at(actor as usize).facing() & 1;
    command[0] = index as u32;
    command[1] = crate::game::layouts::DaLiftRideHMove::at(actor as usize).unk_5b8();
    command[2] = platform::read_u32(actor + 0x5A4 + index as usize * 4);
    let next = index + 1;
    command[3] = platform::read_u32(actor + 0x5A4 + ((next as usize * 4) & 4));
    if abi_call3!(
        0x800C_0260,
        actor + 0x578,
        command.as_mut_ptr() as u32,
        actor + 0x5A0
    ) != 0
    {
        crate::game::layouts::DActor::at(actor as usize).set_facing(next & 1);
    }

    if crate::game::layouts::DaLiftRideHMove::at(actor as usize).unk_5b4() != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(masks + 4);
        let input_b = platform::read_u32(masks);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) == 0
        {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D690));
            abi_call1!(crate::platform::rel(0x806D_4A20), actor);
        }
    }
}

/// Advances the `+0x58C` spin offset and pushes a nibble-scaled reach through
/// virtual `+0xE0`.
///
/// # Original
/// - Ghidra: `FUN_806d4d30` at `0x806D4D30` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4d30_FUN_806d4d30.c`
///
/// # Arguments
/// * `this` - live actor; spawn nibble in the low four bits of `+0x4`, spin
///   speed `+0xEC`, spin offset `+0x58C`, reach origin `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0(this)`, stores `+0x58C += +0xEC`, calls the `+0x60` vtable
/// slot `+0xE0` with `(float, this)`, then `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x60` vtable must be live and slot `+0xE0` must take `(f32, this)`.
///
/// # Confidence
/// high - the `rlwinm r6,r4,0,28,31` nibble mask, the `0x43300000`/`2^52`
/// integer conversion, `0x807CB66C = 16.0` and `0x807CB640 = 0.5` are literal;
/// the slot is entered with `r3 = this` and its float in `f1` (Ghidra prints the
/// argument as `(double)` from the missing prototype).
pub unsafe fn fn_806d4d30(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    // observed: 0x807CB66C = 16.0 and 0x807CB640 = 0.5.
    let steps = ((platform::read_u32(this + 4) & 0xF) + 1) as f32;
    crate::game::layouts::DaLiftRideHMove::at(this as usize).set_unk_58c(crate::game::layouts::DaLiftRideHMove::at(this as usize).unk_58c() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    let reach = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + 0.5 * (16.0 * steps);
    let slot = ptr_at(ptr_at(this + 0x60) + 0xE0);
    call_f32_u32(slot, reach, this as u32);
    abi_call2!(0x8006_4F50, this, 0);
}


// ---------------------------------------------------------------------------
// Number-panel lift actor (0x806D5110..0x806D6E90)
// ---------------------------------------------------------------------------
//
// `// inferred:` the `0xF10`-byte actor built by [`fn_806d5290`] owns
//   * nine `0x5C`-byte motion/panel records at `+0xBB4` (built by the
//     `0x802DC9A0` array helper),
//   * eight `0x58`-byte flat panel records at `+0x4C4`,
//   * sixteen three-byte digit records at `+0x784` (current index, previous
//     index, frame timer),
//   * 128 eight-byte "ridden" slots at `+0x7B4` (u32 id, 30-frame counter),
//   * NW4R model holders at `+0x3F4` and `+0x498`.
// The per-frame dispatcher [`fn_806d6d50`] walks the arrays; the record helpers
// below are shared with the sibling score/lift-number displays in this module
// (compare `fn_806f0140`'s `0x5C`-stride motion array).

/// Releases one number-panel actor and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_806d5110` at `0x806D5110` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5110_FUN_806d5110.c`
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
/// `actor` must be a live object of this family; `free` must reflect whether
/// the allocation is heap-owned.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_806d5110(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Allocates and constructs the unnamed `0x5C8`-byte lift actor.
///
/// # Original
/// - Ghidra: `FUN_806d44b0` at `0x806D44B0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d44b0_FUN_806d44b0.c`
///
/// # Arguments
/// None; the C signature is `int FUN_806d44b0(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x5C8`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, clears the byte at `+0x3D0`,
/// installs the vtable `0x807FAE94` at `+0x60`, initialises the holders at
/// `+0x3D4` and `+0x508`, clears `+0x3F0` and builds the three-element
/// `0x40`-stride array at `+0x3F4`.
///
/// # Safety
/// The heap allocator, the base constructor and the NW4R builders must be
/// available.
///
/// # Confidence
/// high - every allocation, store and call argument is explicit. The class
/// identity is `// unknown:`; only the size and vtable identify the copy.
pub unsafe fn fn_806d44b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5C8) as usize;
    if actor != 0 {
        // observed: the export prints `func_0x80066fc0()` with no argument;
        // r3 still holds the new object, which is what the sibling
        // constructors in this file pass.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u8(actor + 0x3D0, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_AE94));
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

/// Spawns a row of `Wm_en_burst_ss` effects along the actor's x axis.
///
/// # Original
/// - Ghidra: `FUN_806d4a20` at `0x806D4A20` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d4a20_FUN_806d4a20.c`
///
/// # Arguments
/// * `this` - actor; count field `+0x5AC`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns `(this[0x5AC] * 0.0625) as i32` effects through `0x8016C890`, moving
/// the x coordinate by `16.0` after each spawn.
///
/// # Safety
/// `this` must be live and `0x8016C890` must accept the effect descriptor.
///
/// # Confidence
/// high - the truncating `fctiwz`, the three position offsets
/// (`0x807CB664` = 8.0, `0x807CB668` = 32.0), the x step `0x807CB66C` = 16.0 and
/// the count scale `0x807CB660` = 0.0625 were read from the ELF; the descriptor
/// string at `0x807FAE84` is `"Wm_en_burst_ss"`.
pub unsafe fn fn_806d4a20(this: usize) {
    let count = (crate::game::layouts::DaLiftRideHMove::at(this as usize).unk_5ac() * platform::read_f32(crate::platform::rel(0x807C_B660))) as i32;
    let step = platform::read_f32(crate::platform::rel(0x807C_B66C)); // 16.0
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + platform::read_f32(crate::platform::rel(0x807C_B664)), // +8.0
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807C_B668)), // +32.0
    ]);

    let mut index = 0i32;
    while index < count {
        abi_call5!(0x8016_C890, crate::platform::rel(0x807F_AE84u32), 0, position.as_mut_ptr(), 0, 0);
        position[0] += step;
        index += 1;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806d5230` at `0x806D5230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5230_FUN_806d5230.c`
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
/// - Ghidra: `FUN_806d5230` at `0x806D5230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5230_FUN_806d5230.c`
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
pub unsafe fn fn_806d5230(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806d5260` at `0x806D5260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5260_FUN_806d5260.c`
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
/// - Ghidra: `FUN_806d5260` at `0x806D5260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806d5260_FUN_806d5260.c`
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
pub unsafe fn fn_806d5260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
