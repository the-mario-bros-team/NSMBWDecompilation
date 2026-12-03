//! `daManhole_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Clamps the `+0xB4` value, advances the `+0x104` angle and runs the two base
/// functions.
///
/// # Original
/// - Ghidra: `FUN_806efa90` at `0x806efa90` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efa90_FUN_806efa90.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40` and `0x8006CDE0`, clamps `+0xB4` to `0x807CBFE8` and adds
/// `0x800` to the `+0x104` angle.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the clamp and angle step are literal; the export drops the `this`
/// argument of `0x8006CD40`, which is restored here.
pub unsafe fn fn_806efa90(this: usize) {
    // observed: Ghidra drops the `this` argument of 0x8006CD40.
    abi_call1!(0x8006_CD40, this);
    abi_call1!(0x8006_CDE0, this);
    let limit = platform::read_f32(crate::platform::rel(0x807C_BFE8));
    if limit <= platform::read_f32(this + 0xB4) {
        platform::write_f32(this + 0xB4, limit);
    }
    platform::write_u16(this + 0x104, platform::read_u16(this + 0x104).wrapping_add(0x800));
}

/// Caches the current position in `+0x448` and resets the motion fields.
///
/// # Original
/// - Ghidra: `FUN_806ef9e0` at `0x806EF9E0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef9e0_FUN_806ef9e0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC..+0xB4`, aim point `+0x438..+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position into `+0x448..+0x450`, calls `0x801611C0` with the
/// horizontal deltas, and writes `+0x114`, `+0xF4`, `+0xF8`, `+0xFC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three position word copies, the `fsubs` deltas, the two-float
/// `0x801611C0` call (`f1 = dy`, `f2 = dx`, as in `FUN_806b9800`) and the four
/// constants `0x807CBFE0 = -0.1875`, `0x807CBFDC = 0.0`, `0x807CBFE4 = -8.0`
/// are literal.
pub unsafe fn fn_806ef9e0(this: usize) {
    platform::write_u32(this + 0x448, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x44C, platform::read_u32(this + 0xB0));
    platform::write_u32(this + 0x450, platform::read_u32(this + 0xB4));

    let dx = platform::read_f32(this + 0x438) - platform::read_f32(this + 0xAC);
    let dy = platform::read_f32(this + 0x43C) - platform::read_f32(this + 0xB0);
    // observed: the z delta is materialised on the stack but `0x801611C0`
    // only consumes the two horizontal components.
    let _dz = platform::read_f32(this + 0x440) - platform::read_f32(this + 0xB4);
    call_f32x2(0x8016_11C0, dy, dx);

    platform::write_f32(this + 0x114, -0.1875);
    platform::write_f32(this + 0xF4, 0.0);
    platform::write_f32(this + 0xF8, -8.0);
    platform::write_f32(this + 0xFC, 0.0);
}


/// Constructs the unnamed `0x458`-byte actor whose loader is
/// [`fn_806f46a0`] (`g3d/bros_mega.brres`).
///
/// # Original
/// `FUN_806EF6A0`, `0x806EF6A0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ef6a0_FUN_806ef6a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Installs the base vtable `0x803017D0`, then the class vtable `0x807FEB08`,
/// the accessor `+0x3D0`, the model slot `+0x404` and clears `+0x3EC`,
/// `+0x3F4`, `+0x400`, `+0x410`, `+0x444`.
///
/// # Safety
/// The heap and shared base constructor must be ready.
///
/// # Confidence
/// high - the allocation and every store are explicit.
pub unsafe fn fn_806ef6a0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x458) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, 0x8030_17D0);
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        platform::write_u32(actor + 0x3F4, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_EB08));
        platform::write_u32(actor + 0x400, 0);
        abi_call1!(0x8016_A2F0, actor + 0x404);
        platform::write_u32(actor + 0x410, 0);
        platform::write_u32(actor + 0x444, 0);
    }
    actor
}

/// Sixth `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806efd70` at `0x806EFD70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efd70_FUN_806efd70.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - identical to [`fn_806e0720`] except the branch words
/// (`0x4BA6FA69`, `0x4BBC94D9`).
pub unsafe fn fn_806efd70(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806efe90` at `0x806EFE90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efe90_FUN_806efe90.c`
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
/// - Ghidra: `FUN_806efe90` at `0x806EFE90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efe90_FUN_806efe90.c`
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
pub unsafe fn fn_806efe90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806efec0` at `0x806EFEC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efec0_FUN_806efec0.c`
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
/// - Ghidra: `FUN_806efec0` at `0x806EFEC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806efec0_FUN_806efec0.c`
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
pub unsafe fn fn_806efec0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
