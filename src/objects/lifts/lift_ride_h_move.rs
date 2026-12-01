//! `daLiftRideHMove_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
    let input_a = platform::read_u32(0x8042_A078 + 4);
    let input_b = platform::read_u32(0x8042_A078);
    if (input_a & platform::read_u32(actor + 0x35C)) != 0
        || (input_b & platform::read_u32(actor + 0x358)) != 0
    {
        abi_call1!(0x800B_FF90, actor + 0x57C);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D6D0));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x588)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x58C)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x590)));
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
    let index = platform::read_u8(actor + 0x348) & 1;
    command[0] = index as u32;
    command[1] = platform::read_u32(actor + 0x5B8);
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
        platform::write_u8(actor + 0x348, next & 1);
    }

    if platform::read_u32(actor + 0x5B4) != 0 {
        let input_a = platform::read_u32(0x8042_A078 + 4);
        let input_b = platform::read_u32(0x8042_A078);
        if (input_a & platform::read_u32(actor + 0x35C)) == 0
            && (input_b & platform::read_u32(actor + 0x358)) == 0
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
