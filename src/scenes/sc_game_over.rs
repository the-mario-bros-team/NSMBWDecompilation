//! `dScGameOver_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dScGameOver_c` screen in place.
///
/// Runs base constructor `0x800E19B0`, installs class vtable `0x8081F350` at
/// `+0x60`, creates the six-entry callback table at `+0x84`, builds the NW4R
/// interface group at `+0x8C`, and stores the callback table pointer at
/// `+0x70`.
///
/// # Original
/// `FUN_807b3c70`, `0x807B3C70`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b3c70_FUN_807b3c70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F600` (callback table) and `0x8015FC90` (interface wrapper);
/// writes `+0x60`, `+0x70`, `+0x84`, `+0x8C..+0x98`, and `+0xA0`/`+0xA4`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dScGameOver_c` table and vtable family.
pub unsafe fn fn_807b3c70(actor: usize) -> usize {
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here, as with 0x8006C420 above.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_F350));
    // unknown: 0x8015F600 constructs a fixed callback table at +0x84.
    abi_call3!(0x8015_F600, actor + 0x84, crate::platform::rel(0x8081_F338u32), 6);
    platform::write_u32(actor + 0x8C, crate::platform::rel(0x8081_F3D0));
    platform::write_u32(actor + 0x90, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x94, crate::platform::rel(0x8081_F400));
    platform::write_u32(actor + 0x98, crate::platform::rel(0x8081_F418));
    platform::write_u32(actor + 0x9C, actor as u32);
    platform::write_u32(actor + 0xA0, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0xA4,
        actor + 0x90,
        actor + 0x94,
        crate::platform::rel(0x8083_3F28u32)
    );
    platform::write_u32(actor + 0x8C, crate::platform::rel(0x8081_F3A0));
    platform::write_u32(actor + 0x70, (actor + 0x84) as u32);
    actor
}

/// Releases one game-over object when the free flag is positive.
///
/// # Original
/// - Ghidra: `FUN_807b3d70` at `0x807b3d70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3d70_FUN_807b3d70.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value calls the release routine.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(obj)` when `obj != 0` and `free > 0`.
///
/// # Safety
/// `obj` must be null or a live heap block owned by this object.
///
/// # Confidence
/// medium - the export prints the release without arguments; the pointer is
/// restored from the sibling destructors in this file.
pub unsafe fn fn_807b3d70(obj: usize, free: i32) -> usize {
    if obj != 0 && free > 0 {
        abi_call1!(0x802B_9280, obj);
    }
    obj
}

/// Destroys a game-over object with an embedded `0x18`-byte sub-object.
///
/// # Original
/// - Ghidra: `FUN_807b3db0` at `0x807b3db0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3db0_FUN_807b3db0.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(obj + 0x18, 0)` and, when `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live object whose `+0x18` sub-object is registered.
///
/// # Confidence
/// high - both guards, the `+0x18` base and the release are literal.
pub unsafe fn fn_807b3db0(obj: usize, free: i32) -> usize {
    if obj != 0 {
        abi_call2!(0x8015_F9F0, obj + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

/// Destroys a second game-over object with an embedded `0x18`-byte sub-object.
///
/// # Original
/// - Ghidra: `FUN_807b3e10` at `0x807b3e10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3e10_FUN_807b3e10.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(obj + 0x18, 0)` and, when `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live object whose `+0x18` sub-object is registered.
///
/// # Confidence
/// high - identical to [`fn_807b3db0`]; only the entry address differs.
pub unsafe fn fn_807b3e10(obj: usize, free: i32) -> usize {
    if obj != 0 {
        abi_call2!(0x8015_F9F0, obj + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

/// Reports a non-zero result from the game-over liveness query.
///
/// # Original
/// - Ghidra: `FUN_807b3f50` at `0x807b3f50` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3f50_FUN_807b3f50.c`
///
/// # Arguments
/// None; the export prints a no-argument call to `0x800E1BE0`.
///
/// # Returns
/// The `(-value | value) >> 31` fold, i.e. 1 when the call returns non-zero.
///
/// # Side effects
/// Calls `0x800E1BE0`.
///
/// # Safety
/// Whatever state `0x800E1BE0` reads must be initialised.
///
/// # Confidence
/// low - the fold is literal, but the export drops the argument that
/// [`fn_807b1af0`] passes to the same callee, so only the sequence is certain.
pub unsafe fn fn_807b3f50(this: u32) -> u32 {
    let value = crate::platform::call1(0x800E_1BE0, this);
    (value.wrapping_neg() | value) >> 31
}

/// Hands the current sound handle to the scene player and requests mode 3.
///
/// # Original
/// - Ghidra: `FUN_807b4230` at `0x807b4230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4230_FUN_807b4230.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80102A40`, then `0x800E1E60(3, handle, 0)`.
///
/// # Safety
/// The main.dol scene/sound manager must be initialised.
///
/// # Confidence
/// medium - the call order and arguments are literal; the role of `0x80102A40`
/// (current sound handle) is `// inferred:` from the argument position.
pub unsafe fn fn_807b4230() {
    let handle = call0_ret(0x8010_2A40);
    abi_call3!(0x800E_1E60, 3, handle, 0);
}


/// Registers the six `dScGameOver_c` state descriptors.
///
/// The states are `LoGoStartWait`, `DrawDispEndWait`,
/// `MultiCourseSelectSceneWait`, `GameOverDispEndWait`, `ContinueEndWait` and
/// `SaveEndWait`. All use state vtable `0x8081F684` and destructor
/// [`fn_807b48f0`].
///
/// # Original
/// `FUN_807b4440`, `0x807B4440`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b4440_FUN_807b4440.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six descriptors at `0x80833F28..0x80834094` and pushes six registry
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn fn_807b4440() {
    register_state_desc(
        crate::platform::rel(0x8083_3F28),
        crate::platform::rel(0x8081_F588), // dScGameOver_c::StateID_LoGoStartWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F4B0),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_3F18),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3F68),
        crate::platform::rel(0x8081_F5B0), // dScGameOver_c::StateID_DrawDispEndWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F4D4),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_3F58),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3FA8),
        crate::platform::rel(0x8081_F5D8), // dScGameOver_c::StateID_MultiCourseSelectSceneWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F4F8),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_3F98),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3FE8),
        crate::platform::rel(0x8081_F60C), // dScGameOver_c::StateID_GameOverDispEndWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F51C),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_3FD8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4028),
        crate::platform::rel(0x8081_F638), // dScGameOver_c::StateID_ContinueEndWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F540),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_4018),
    );
    register_state_desc(
        crate::platform::rel(0x8083_4068),
        crate::platform::rel(0x8081_F660), // dScGameOver_c::StateID_SaveEndWait
        crate::platform::rel(0x8081_F684),
        crate::platform::rel(0x8081_F564),
        crate::platform::rel(0x807B_48F0),
        crate::platform::rel(0x8083_4058),
    );
}

/// Destroys one registered `dScGameOver_c` state object.
///
/// # Original
/// `FUN_807b48f0`, `0x807B48F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b48f0_FUN_807b48f0.c`.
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
pub unsafe fn fn_807b48f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Unmounts the archives and layers of the movie-scene screen.
///
/// # Original
/// - Ghidra: `FUN_807b4a10` at `0x807b4a10` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4a10_FUN_807b4a10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80164C10(0)`, `0x80164CD0(0)`, `0x80164D60(0)`, `0x802D2F80(0)`,
/// `0x80164E30`, `0x80164E40`, `0x80093F10(0, 1)`, `0x80093F10(0, 0)`,
/// `0x80093F10(0, 4)`, `0x800067A0` and `0x80164B90(0)` in that order.
///
/// # Safety
/// The main.dol archive, layer and camera managers must be initialised.
///
/// # Confidence
/// high - every call, argument and the order are literal.
pub unsafe fn fn_807b4a10() {
    abi_call1!(0x8016_4C10, 0);
    abi_call1!(0x8016_4CD0, 0);
    abi_call1!(0x8016_4D60, 0);
    abi_call1!(0x802D_2F80, 0);
    call0_ret(0x8016_4E30);
    call0_ret(0x8016_4E40);
    abi_call2!(0x8009_3F10, 0, 1);
    abi_call2!(0x8009_3F10, 0, 0);
    abi_call2!(0x8009_3F10, 0, 4);
    call0_ret(0x8000_67A0);
    abi_call1!(0x8016_4B90, 0);
}

/// Opens and sizes archive `0xD`.
///
/// # Original
/// - Ghidra: `FUN_807b4cd0` at `0x807b4cd0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4cd0_FUN_807b4cd0.c`
///
/// # Arguments
/// None; the mount context is the global `0x8042A44C`.
///
/// # Returns
/// `1` when both probes succeed, otherwise `0`.
///
/// # Side effects
/// Calls `0x80092FD0(0xD, 0, context)` and `0x800930A0(0xD, 0, context)`; when
/// both are non-zero, passes them to `0x80093440(0xD, opened, sized)`.
///
/// # Safety
/// Archive `0xD` must be present in the main.dol mount context.
///
/// # Confidence
/// medium - the id, the short-circuit order and the success value are literal;
/// the probe roles are `// inferred:` from the identical triple in
/// [`fn_807b2d40`].
pub unsafe fn fn_807b4cd0() -> u32 {
    let opened = abi_call3!(0x8009_2FD0, 0xD, 0, platform::read_u32(0x8042_A44C));
    if opened == 0 {
        return 0;
    }
    let sized = abi_call3!(0x8009_30A0, 0xD, 0, platform::read_u32(0x8042_A44C));
    if sized == 0 {
        return 0;
    }
    abi_call3!(0x8009_3440, 0xD, opened, sized);
    1
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807b43e0` at `0x807B43E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b43e0_FUN_807b43e0.c`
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
/// - Ghidra: `FUN_807b43e0` at `0x807B43E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b43e0_FUN_807b43e0.c`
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
pub unsafe fn fn_807b43e0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807b4410` at `0x807B4410` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4410_FUN_807b4410.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807b4410` at `0x807B4410` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4410_FUN_807b4410.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_807b4410(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0xC)
}
