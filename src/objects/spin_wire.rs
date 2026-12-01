//! `daSpinWire_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Registers the single `daStand_c` state and its four tuning words.
///
/// The state is `StateID_Wait...`; the descriptor is `0x80831268`, the nine
/// parameter words start at `0x8080ED80`, and the state vtable is
/// `0x8080EDC0`. After registration the four words at
/// `0x80831298..0x808312A4` are copied from `0x807CDD68`, `0x807CDD6C`,
/// `0x807CDD64` and `0x807CDD70` in that order.
///
/// # Original
/// `FUN_8073C970`, `0x8073C970`, 336 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c970_FUN_8073c970.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor, links its node at `0x80831258`, and copies
/// four configuration words.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor, parameter and copied word is explicit.
pub unsafe fn fn_8073c970() {
    register_state_desc(
        crate::platform::rel(0x8083_1268),
        crate::platform::rel(0x8080_EDA8),
        crate::platform::rel(0x8080_EDC0),
        crate::platform::rel(0x8080_ED80),
        crate::platform::rel(0x8073_CAC0),
        crate::platform::rel(0x8083_1258),
    );
    platform::write_u32(crate::platform::rel(0x8083_1298), platform::read_u32(crate::platform::rel(0x807C_DD68)));
    platform::write_u32(crate::platform::rel(0x8083_129C), platform::read_u32(crate::platform::rel(0x807C_DD6C)));
    platform::write_u32(crate::platform::rel(0x8083_12A0), platform::read_u32(crate::platform::rel(0x807C_DD64)));
    platform::write_u32(crate::platform::rel(0x8083_12A4), platform::read_u32(crate::platform::rel(0x807C_DD70)));
}

/// Destroys one registered `daStand_c` state object.
///
/// # Original
/// `FUN_8073CAC0`, `0x8073CAC0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073cac0_FUN_8073cac0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_8073cac0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the unnamed `0x410`-byte `lift_turi_ashiba_wire` actor.
///
/// # Original
/// `FUN_8073C2A0`, `0x8073C2A0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c2a0_FUN_8073c2a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x410` bytes, runs the shared base constructor, installs vtable
/// `0x8080EB70`, builds the accessor `+0x3E0`, the zeroed resource `+0x3FC`
/// and the model holder `+0x400`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the wire-lift pairing comes
/// from [`fn_8073c310`].
pub unsafe fn fn_8073c2a0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x410) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_EB70));
        abi_call1!(0x8006_9020, actor + 0x3E0);
        platform::write_u32(actor + 0x3FC, 0);
        abi_call1!(0x8016_A2F0, actor + 0x400);
    }
    actor
}

/// Loads `g3d/lift_turi_ashiba_wire.brres` and its single wire pane.
///
/// # Original
/// `FUN_8073C310`, `0x8073C310`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c310_FUN_8073c310.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - hanging-wire lift object from [`fn_8073c2a0`]; accessor
///   `+0x3E0`, resource `+0x3FC`, model `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `lift_turi_ashiba_wire` at priority `0x20`, then
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names are explicit.
pub unsafe fn fn_8073c310(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3E0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_EB58u32),
        crate::platform::rel(0x8080_EB38u32)
    );
    platform::write_u32(actor + 0x3FC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3FC, crate::platform::rel(0x8080_EB58u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x400,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3E0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x400);
    abi_call1!(0x8006_90E0, actor + 0x3E0);
}

/// Loads `g3d/poltergeist.brres` and its `pol_shokudai` pane.
///
/// # Original
/// `FUN_8073C810`, `0x8073C810`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073c810_FUN_8073c810.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - poltergeist object; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `pol_shokudai` at priority `0x20`, then closes the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names are explicit.
pub unsafe fn fn_8073c810(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_EC84u32),
        crate::platform::rel(0x8080_EC6Cu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x8080_EC90u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Writes the board actor's four-word box block.
///
/// # Original
/// - Ghidra: `FUN_8073C3C0` at `0x8073C3C0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c3c0_FUN_8073c3c0.c`
///
/// # Arguments
/// * `actor` - the board actor; block `+0x318..+0x324`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0.0` into `+0x320` and `+0x324`, `16.0` into `+0x318` and `736.0`
/// into `+0x31C` (the constants are at `0x807CDD38..0x807CDD40`).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all four addresses and the constant words are literal.
pub unsafe fn fn_8073c3c0(actor: usize) {
    platform::write_u32(actor + 0x320, platform::read_u32(crate::platform::rel(0x807C_DD38))); // 0.0f
    platform::write_u32(actor + 0x324, platform::read_u32(crate::platform::rel(0x807C_DD38))); // 0.0f
    platform::write_u32(actor + 0x318, platform::read_u32(crate::platform::rel(0x807C_DD3C))); // 16.0f
    platform::write_u32(actor + 0x31C, platform::read_u32(crate::platform::rel(0x807C_DD40))); // 736.0f
}

/// Releases the board actor's `+0x430` model holder.
///
/// # Original
/// - Ghidra: `FUN_8073C700` at `0x8073C700` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c700_FUN_8073c700.c`
///
/// # Arguments
/// * `actor` - the board actor; holder `+0x430`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls the holder release `0x8007F950` once.
///
/// # Safety
/// `actor` must be live and the holder constructed.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn fn_8073c700(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + 0x430);
    1
}

/// Rebuilds the actor transform from the untouched `+0xAC..+0xB4` position.
///
/// This is [`fn_8073af20`] without the `8.0` y lift and without the `+0x4A4`
/// virtual: it copies the position and the three rotation halfwords
/// `+0x100..+0x104`, runs `0x80064AF0`, builds `+0x7C` with `0x801C0BD0`,
/// installs pitch `+0x100`, yaw `+0x102` and roll `+0x104`, then binds the
/// matrix and the `+0xDC` transform to the model `+0x3F0`.
///
/// # Original
/// - Ghidra: `FUN_8073c730` at `0x8073C730` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073c730_FUN_8073c730.c`
///
/// # Arguments
/// * `this` - live actor with an initialised `+0x3F0` model.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and re-applies the model transforms.
///
/// # Safety
/// `this` and its `+0x3F0` model must be live.
///
/// # Confidence
/// high - the raw words are [`fn_8073af20`] minus the `fadds` with
/// `0x807CDCAC` and minus the trailing virtual; the three angle setters are in
/// the `+0x100`, `+0x102`, `+0x104` order.
pub unsafe fn fn_8073c730(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + 0x7C) as u32,
    );
    abi_call2!(0x8016_ECB0, (this + 0x7C) as u32, rotation.as_ptr() as u32);
    abi_call2!(0x8016_EDD0, (this + 0x7C) as u32, rotation.as_ptr().add(1) as u32);
    abi_call2!(0x8016_EEF0, (this + 0x7C) as u32, rotation.as_ptr().add(2) as u32);
    abi_call2!(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    abi_call2!(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    abi_call2!(0x8016_A1A0, (this + 0x3F0) as u32, 0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073cbe0` at `0x8073CBE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073cbe0_FUN_8073cbe0.c`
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
/// - Ghidra: `FUN_8073cbe0` at `0x8073CBE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073cbe0_FUN_8073cbe0.c`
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
pub unsafe fn fn_8073cbe0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073cc10` at `0x8073CC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073cc10_FUN_8073cc10.c`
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
/// - Ghidra: `FUN_8073cc10` at `0x8073CC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073cc10_FUN_8073cc10.c`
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
pub unsafe fn fn_8073cc10(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
