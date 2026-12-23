//! `daFireBall_Pakkun_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


/// Returns the shared global block at `0x80353F0C` (twin entry).
///
/// # Original
/// - Ghidra: `FUN_8067d200` at `0x8067D200` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d200_FUN_8067d200.c`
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
/// None.
///
/// # Confidence
/// high - byte-for-byte identical to [`fn_8067c3a0`] (`3c608035`/`38633f0c`/
/// `4e800020` at `0x8067D200`).
pub unsafe fn fn_8067d200() -> u32 {
    0x8035_3F0C
}

/// Binds the collision block to the actor and stores the probe pointer.
///
/// `0x8006D090` receives the block at `+0x1EC`, the actor itself, and the three
/// 12-byte descriptors at `0x807C9580`/`0x807C958C`/`0x807C9598`. The byte range
/// `0x2DC` starts at `+0x2DC` and its address is cached at `+0x23C`.
///
/// # Original
/// - Ghidra: `FUN_8067C9C0` at `0x8067C9C0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067c9c0_FUN_8067c9c0.c`
///
/// # Arguments
/// * `actor` - live actor; collision block `+0x1EC`, probe range `+0x2DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises `+0x1EC` through `0x8006D090` and writes `actor + 0x2DC` to
/// `+0x23C`.
///
/// # Safety
/// `actor` must be live and writable up to `+0x2DC`.
///
/// # Confidence
/// high - the three descriptor addresses are the raw `0x807C9570 + 0x10/0x1C/
/// 0x28` values and the single pointer store is explicit.
pub unsafe fn fn_8067c9c0(actor: usize) {
    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        crate::platform::rel(0x807C_9580u32),
        crate::platform::rel(0x807C_958Cu32),
        crate::platform::rel(0x807C_9598u32),
    );
    platform::write_u32(actor + 0x23C, (actor + DActor::OFFSET_RC) as u32);
}

/// Dispatches the fire effect with a scale taken from a two-entry table.
///
/// The scale index is bit 20 of the actor flags word at `+0x4` (`>> 18 & 4`),
/// selecting `0x807C95D8` (`1.0`) or `0x807C95DC` (`2.0`). The chosen float is
/// replicated into a three-element vector on the stack, and the interface at
/// `+0x42C` is invoked through its vtable slot `+0xA0` with
/// `(this, "Wm_en_pakkunfire", 0, actor + 0xAC, 0, vector)`.
///
/// # Original
/// - Ghidra: `FUN_8067CAA0` at `0x8067CAA0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067caa0_FUN_8067caa0.c`
///
/// # Arguments
/// * `actor` - live actor; flags `+0x4`, position `+0xAC`, interface `+0x42C`.
///
/// # Returns
/// Nothing (the vtable result is discarded).
///
/// # Side effects
/// Calls the `+0x42C` interface method at vtable offset `+0xA0`, which is
/// expected to spawn or scale the `Wm_en_pakkunfire` effect.
///
/// # Safety
/// `actor` must be live and the `+0x42C` sub-object must hold a valid vtable
/// with a callable `+0xA0` slot that accepts the six arguments above.
///
/// # Confidence
/// high - the bit extraction (`rlwinm` 14,29,29 = `>> 18 & 4`), both table
/// constants (`1.0`/`2.0` read from the ELF), the name pointer `0x807EC5BC`
/// (`"Wm_en_pakkunfire"` without its length byte) and the `lwzu`-based slot
/// address are all literal.
pub unsafe fn fn_8067caa0(actor: usize) {
    let index = ((platform::read_u32(actor + 4) >> 18) & 4) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_95D8) + index);
    let mut size = crate::platform::GuestLocal::new( [scale; 3]);

    // observed: the object keeps its vtable pointer at +0x42C (`lwzu r12,
    // 0x42C(r3)`), so the slot address is loaded and called directly.
    let vtable = platform::read_u32(actor + 0x42C) as usize;
    let slot = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        slot,
        actor + 0x42C,
        crate::platform::rel(0x807E_C5BCu32),
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        size.as_mut_ptr(),
    );
}

/// Resets both collision probes without querying the ground.
///
/// Identical to [`fn_8067bc30`] minus the `0x800D9940` hit test: it runs the
/// `0x8006DB30` probe, clears `0x8006FA40`/`0x8006EF40`, and returns the flag
/// word at `+0x274`.
///
/// # Original
/// - Ghidra: `FUN_8067CD10` at `0x8067CD10` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067cd10_FUN_8067cd10.c`
///
/// # Arguments
/// * `actor` - live actor; collision block `+0x1EC`, flags `+0x274`.
///
/// # Returns
/// The raw flag word at `+0x274`.
///
/// # Side effects
/// Runs the three probe helpers; no flag is modified.
///
/// # Safety
/// `actor` must be live and the collision block initialised.
///
/// # Confidence
/// high - the three calls and the single return load are explicit.
pub unsafe fn fn_8067cd10(actor: usize) -> u32 {
    abi_call1!(0x8006_DB30, actor + DActor::OFFSET_BC);
    abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0);
    abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0);

    platform::read_u32(actor + 0x274)
}

/// Releases an actor object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8067D140` at `0x8067D140` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067d140_FUN_8067d140.c`
///
/// # Arguments
/// * `actor` - actor pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`fn_8067c340`] with one null guard.
pub unsafe fn fn_8067d140(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Releases an actor object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8067D1A0` at `0x8067D1A0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8067d1a0_FUN_8067d1a0.c`
///
/// # Arguments
/// * `actor` - actor pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - identical to [`fn_8067c340`] including the duplicated null guard.
pub unsafe fn fn_8067d1a0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Tests whether an actor is inside an active area or its ground probe is idle.
///
/// # Original
/// - Ghidra: `FUN_8067cd60` at `0x8067CD60` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067cd60_FUN_8067cd60.c`
///
/// # Arguments
/// * `this` - actor; flag word at `+0x274`, probe sub-object at `+0x1EC`.
///
/// # Returns
/// `true` when bit `0x200000` is set, or the probe reports a live target, or
/// the low flag fields are non-zero, or the probe's type is `3`.
///
/// # Side effects
/// Calls the probe queries `0x80070CB0` and `0x80070720`; no writes.
///
/// # Safety
/// `this` must be live with an initialised `+0x1EC` sub-object.
///
/// # Confidence
/// high - the two masked tests (`0x3F`, `0x3C000000`), the early-outs and the
/// low-half `== 3` comparison are raw-word verified.
pub unsafe fn fn_8067cd60(this: usize) -> bool {
    let flags = platform::read_u32(this + 0x274);
    if flags & 0x0020_0000 == 0 {
        if abi_call1!(0x8007_0CB0, this + DActor::OFFSET_BC) != 0 {
            return true;
        }
        if flags & 0x3F != 0 || flags & 0x3C00_0000 != 0 {
            return true;
        }
    }
    // observed: `rlwinm r0,r3,0,16,31` keeps only the low 16 bits.
    (abi_call1!(0x8007_0720, this + DActor::OFFSET_BC) & 0xFFFF) == 3
}

/// Third copy of [`fn_80673c80`].
///
/// # Original
/// - Ghidra: `FUN_8067d3d0` at `0x8067D3D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d3d0_FUN_8067d3d0.c`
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
pub unsafe fn fn_8067d3d0(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Heap-allocating constructor for the `0x560`-byte object with the
/// `+0x60` vtable `0x807EC5D0`.
///
/// # Original
/// - Ghidra: `FUN_8067c690` at `0x8067_C690` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067c690_FUN_8067c690.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x560` bytes, runs `0x80066FC0`, installs the intermediate
/// `+0x60` vtable `0x80306A20`, starts `+0x3D0` (`0x80069020`), sets
/// `+0x3EC = 0x80317860` and `+0x3FC = 0.0`, clears `+0x400`, `+0x404`,
/// `+0x408`, `+0x410`, `+0x428`, sets `+0x414 = 1`, starts the `+0x42C`
/// sub-object (`0x802D7AA0`) and gives it vtable `0x80329958`, clears
/// `+0x540`, `+0x544`, `+0x548`, `+0x549`, `+0x54C`, `+0x550`, and finally
/// installs `0x807EC5D0` at `+0x60`.
///
/// # Safety
/// The heap and the three constructors must be usable.
///
/// # Confidence
/// high - the allocation size, all three vtable/constructor addresses, every
/// offset and the byte-versus-word widths of the clears are literal. The
/// `0x80066FC0` call is printed without arguments because it has no prototype;
/// `r3` still holds the new object, as in the neighbouring factories.
pub unsafe fn fn_8067c690() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x560) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8006_6FC0, object);
    platform::write_u32(object + DBase::OFFSET_VPTR, 0x8030_6A20);

    abi_call1!(0x8006_9020, object + 0x3D0);
    platform::write_u32(object + 0x3EC, 0x8031_7860);
    platform::write_f32(object + 0x3FC, platform::read_f32(crate::platform::rel(0x807C_9570)));

    platform::write_u32(object + 0x400, 0);
    platform::write_u32(object + 0x404, 0);
    platform::write_u32(object + 0x408, 0);
    platform::write_u32(object + 0x410, 0);
    platform::write_u32(object + 0x414, 1);
    platform::write_u32(object + 0x428, 0);

    abi_call1!(0x802D_7AA0, object + 0x42C);
    platform::write_u32(object + 0x42C, 0x8032_9958);
    platform::write_u32(object + 0x540, 0);
    platform::write_u32(object + 0x544, 0);
    platform::write_u8(object + 0x548, 0);
    platform::write_u8(object + 0x549, 0);
    platform::write_u32(object + 0x54C, 0);
    platform::write_u32(object + 0x550, 0);

    platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_C5D0));
    object
}

/// `0x8067C490` under a different consumer: walks `+0x30` until the child's
/// virtual slot `+0xC` reports non-zero.
///
/// The raw words are identical to `0x8067C490` (same prologue, same five
/// unrolled probes, same self-call displacement) and differ only in the
/// function address, so the body is the same loop.
///
/// # Original
/// - Ghidra: `FUN_8067d2f0` at `0x8067_D2F0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d2f0_FUN_8067d2f0.c`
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
/// high - the body is byte-identical to the decoded `0x8067C490`; the probe,
/// the descend and both early exits are literal.
pub unsafe fn fn_8067d2f0(this: usize) -> usize {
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
/// - Ghidra: `FUN_8067d490` at `0x8067D490` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d490_FUN_8067d490.c`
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
/// - Ghidra: `FUN_8067d490` at `0x8067D490` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d490_FUN_8067d490.c`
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
pub unsafe fn fn_8067d490(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067d4c0` at `0x8067D4C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d4c0_FUN_8067d4c0.c`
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
/// - Ghidra: `FUN_8067d4c0` at `0x8067D4C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067d4c0_FUN_8067d4c0.c`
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
pub unsafe fn fn_8067d4c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
