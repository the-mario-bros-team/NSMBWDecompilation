//! `daFireBall_Bros_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


/// Constructs a `daFireBlitz_c` actor (`0x558` bytes).
///
/// Allocates the object, runs the base constructor `0x80066FC0` (Ghidra drops
/// its `this` argument), installs class vtable `0x80306A20`, initialises the
/// motion holder at `+0x3D0`, stores effect vtable `0x80317860` at `+0x3EC`,
/// copies the tuning word `0x807C94D8` to `+0x3FC`, and initialises the two
/// embedded `0x80329958` blocks at `+0x42C`. The final vtable store at `+0x60`
/// is `0x807EC3B0`.
///
/// # Original
/// `FUN_8067BA70`, `0x8067BA70`, 216 bytes,
/// `work/ghidra/rel-d_basesNP/export/8067ba70_FUN_8067ba70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls base/sub-object constructors, and writes the object
/// fields listed above.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daFireBlitz_c` state table and vtable cluster.
pub unsafe fn fn_8067ba70() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x558) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, 0x8030_6A20);
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0x8031_7860);
        platform::write_u32(actor + 0x3FC, platform::read_u32(crate::platform::rel(0x807C_94D8)));
        platform::write_u32(actor + 0x400, 0);
        platform::write_u32(actor + 0x404, 0);
        platform::write_u32(actor + 0x408, 0);
        platform::write_u32(actor + 0x410, 0);
        platform::write_u32(actor + 0x414, 1);
        platform::write_u32(actor + 0x428, 0);
        // unknown: 0x802D7AA0 initialises a fixed four-word sub-object.
        abi_call1!(0x802D_7AA0, actor + 0x42C);
        platform::write_u32(actor + 0x42C, 0x8032_9958);
        platform::write_u32(actor + 0x540, 0);
        platform::write_u32(actor + 0x544, 0);
        platform::write_u8(actor + 0x548, 0);
        platform::write_u8(actor + 0x549, 0);
        platform::write_u32(actor + 0x54C, 0);
        platform::write_u32(actor + 0x550, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_C3B0));
    }
    actor
}

/// Returns the shared global block at `0x80353F0C`.
///
/// One of two identical REL entries (see [`fn_8067d200`]) whose whole body is
/// `lis r3,0x8035` / `addi r3,r3,0x3f0c` / `blr`. `0x80353F0C` is
/// `main.dol` BSS: `docs/COVERAGE_WAVE92_PLAYER.md` records that
/// `0x80353F0C..0x8035404C` is filled from four nine-word blocks at
/// `0x80306B60`. `0x8011B210` in `game::worldmap` returns the same pointer.
///
/// # Original
/// - Ghidra: `FUN_8067c3a0` at `0x8067C3A0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c3a0_FUN_8067c3a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant pointer `0x80353F0C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is read or written.
///
/// # Confidence
/// high - the two `lis`/`addi` words and the `blr` are literal. What the block
/// represents to this caller is `// unknown:`; only the address is certain.
pub unsafe fn fn_8067c3a0() -> u32 {
    0x8035_3F0C
}

/// Probes the ground block, raises a flag on a hit, and resets both probes.
///
/// This is the short sibling of [`fn_80667d00`]: it runs the collision probe
/// `0x8006DB30` on `+0x1EC`, feeds its result to the ground query `0x800D9940`
/// on `+0x2DC`, sets bit `0x8000` of the flag word at `+0x274` when the query
/// reports a hit, then clears the two probe helpers in `0x8006FA40`/
/// `0x8006EF40` order and returns the flag word.
///
/// # Original
/// - Ghidra: `FUN_8067BC30` at `0x8067BC30` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067bc30_FUN_8067bc30.c`
///
/// # Arguments
/// * `actor` - live actor; collision block `+0x1EC`, probe object `+0x2DC`,
///   flags `+0x274`.
///
/// # Returns
/// The raw flag word at `+0x274` after the optional `0x8000` update.
///
/// # Side effects
/// May OR `0x8000` into `+0x274`; resets the probes with `0x8006FA40` and
/// `0x8006EF40`.
///
/// # Safety
/// `actor` must be live and both probe blocks initialised.
///
/// # Confidence
/// high - the four calls, the `0x8000` bit and the offset set are explicit in
/// the raw words, and the shape matches the already-translated [`fn_80667d00`].
pub unsafe fn fn_8067bc30(actor: usize) -> u32 {
    let probe = abi_call1!(0x8006_DB30, actor + DActor::OFFSET_BC);
    let hit = abi_call4!(0x800D_9940, actor + DActor::OFFSET_RC, probe, 0, 0);
    if hit != 0 {
        let flags = platform::read_u32(actor + 0x274);
        platform::write_u32(actor + 0x274, flags | 0x8000);
    }
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0);

    platform::read_u32(actor + 0x274)
}

/// Releases an actor object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8067C340` at `0x8067C340` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067c340_FUN_8067c340.c`
///
/// # Arguments
/// * `actor` - actor pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - the double null guard is a compiler duplicate (`0x8067C360` and
/// `0x8067C364` both test the same `cr0` result) and the two calls are literal.
pub unsafe fn fn_8067c340(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Sets the `+0xE8..+0xF0` vector from the player variant and a table row.
///
/// # Original
/// - Ghidra: `FUN_8067bd00` at `0x8067BD00` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067bd00_FUN_8067bd00.c`
///
/// # Arguments
/// * `this` - object with the variant byte at `+0x348`.
/// * `row` - table row selector; only the low byte is used.
/// * `variant` - variant byte to compare against `+0x348` (selects the second
///   4-byte half of the 8-byte row).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8` (scaled variant), `+0xEC` (table value) and `+0xF0`
/// (`0x807C94D8`).
///
/// # Safety
/// `this` must be live; the two `0x807C9510`/`0x807C9538` tables are REL data
/// and the character table at `0x8042C1A0` is `main.dol` data.
///
/// # Confidence
/// high - the row index arithmetic, both `lfsx` loads and the three stores are
/// literal; the signed-byte conversion is the same `2^52 + 2^31` idiom already
/// decoded in [`fn_806b5a80`].
pub unsafe fn fn_8067bd00(this: usize, row: u32, variant: u32) {
    let index = DActor::at(this).facing();
    // observed: `rlwinm r4,r4,3,21,28` keeps eight bits, and the equality
    // result contributes the low 4-byte half of the row.
    let half = if index as u32 == variant { 4usize } else { 0 };
    let offset = (row & 0xFF) as usize * 8 + half;

    // observed: `(&DAT_8042c1a0)[+0x348]` is a signed byte converted through
    // the `0x43300000` magic and the `2^52 + 2^31` double at `0x807C9560`.
    let character = platform::read_u8(0x8042_C1A0 + index as usize) as i8;
    DBaseActor::at(this).speed().set_x((character as f32) * platform::read_f32(crate::platform::rel(0x807C_9510) + offset));
    DBaseActor::at(this).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_9538) + offset));
    DBaseActor::at(this).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_94D8)));
}

/// Second copy of [`fn_80673c80`].
///
/// # Original
/// - Ghidra: `FUN_8067c570` at `0x8067C570` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c570_FUN_8067c570.c`
///
/// # Arguments
/// * `object` - object whose `+0x20` virtual returns its name string.
/// * `name` - wanted name; its `:` prefix is skipped when present.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// Same as [`fn_80673c80`].
///
/// # Confidence
/// high - byte-for-byte identical to [`fn_80673c80`] apart from the address.
pub unsafe fn fn_8067c570(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Walks the `+0x30` chain until the child's virtual slot `+0xC` reports
/// non-zero, returning the last node whose child reported zero.
///
/// The raw body probes the child of the current node, returns the current node
/// on a non-zero report, and otherwise descends. Every five descents it
/// re-enters itself, which is a plain loop (the recursive call receives exactly
/// the node the loop would have moved to), so the body is a single `while`.
///
/// # Original
/// - Ghidra: `FUN_8067c490` at `0x8067_C490` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c490_FUN_8067c490.c`
///
/// # Arguments
/// * `this` - head of the chain; each node links its child at `+0x30`.
///
/// # Returns
/// The last node whose child's virtual slot `+0xC` returned zero, or `this`.
///
/// # Side effects
/// One virtual call per visited node.
///
/// # Safety
/// Every `+0x30` link must point at a live object whose first word is a vtable
/// with a callable slot `+0xC`; there is no null check in the original.
///
/// # Confidence
/// high - the probe (`vtable[+0xC]` on `*(node + 0x30)`) and the
/// `bne`/`beq` pair that select "return node" versus "descend" are literal; the
/// recursive tail is the same loop.
pub unsafe fn fn_8067c490(this: usize) -> usize {
    let mut node = this;
    loop {
        let child = platform::read_u32(node + 0x30) as usize;
        if vmethod0(child, 0xC) != 0 {
            return node;
        }
        node = child;
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8067c630` at `0x8067C630` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c630_FUN_8067c630.c`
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
/// - Ghidra: `FUN_8067c630` at `0x8067C630` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c630_FUN_8067c630.c`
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
pub unsafe fn fn_8067c630(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067c660` at `0x8067C660` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c660_FUN_8067c660.c`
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
/// - Ghidra: `FUN_8067c660` at `0x8067C660` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c660_FUN_8067c660.c`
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
pub unsafe fn fn_8067c660(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
