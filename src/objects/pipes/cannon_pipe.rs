//! `daCannonPipe_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


// ---------------------------------------------------------------------------
// Wave 4: daCannonPipe_c stage actor (0x8066A040..0x8066B010)
// ---------------------------------------------------------------------------
//
// `daCannonPipe_c` is the pipe that fires the player as a cannon ball. The
// class name comes from the eight `s_daCannonPipe_c__StateID_*` strings in
// `fn_8066a820`; the registration callback is the destructor `0x8066AEC0`.
// The object layout below is `// inferred:` from the field offsets used by
// this cluster: `+0x60` vtable, `+0x44C` launch angle (s16), `+0x454`
// interface object, `+0x4BC` one-shot launch flag, `+0x524` model holder,
// `+0x540` model state word, `+0x544`/`+0x594` sub-objects, `+0x760` sprite
// record pointer, `+0x766` player index (byte), `+0x768` facing-down flag.

/// Updates the cannon-pipe launch angle from its sprite record.
///
/// Calls the shared update helper `0x80669530`, copies the sprite's halfword
/// at `+4` into the actor's `+0x44C`, and records whether that angle is below
/// `0x4000` (facing up) in the byte at `+0x768`.
///
/// # Original
/// `FUN_8066A040`, `0x8066A040`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a040_FUN_8066a040.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80669530` to select the sprite record at `+0x760`, then writes
/// `+0x44C` and `+0x768`.
///
/// # Safety
/// `actor` and the sprite pointer at `+0x760` must be valid.
///
/// # Confidence
/// high - one call, one halfword copy, one compare and one byte store.
pub unsafe fn fn_8066a040(actor: usize) {
    // observed: 0x80669530 selects the sprite record from the low nibble of
    // actor+4 and stores it at actor+0x760; the C drops the argument.
    abi_call1!(crate::platform::rel(0x8066_9530), actor);
    let angle = platform::read_u16(platform::read_u32(actor + 0x760) as usize + 4);
    platform::write_u16(actor + 0x44C, angle);
    if angle < 0x4000 {
        platform::write_u8(actor + 0x768, 1);
    } else {
        platform::write_u8(actor + 0x768, 0);
    }
}

/// Plays the cannon-pipe launch effect and forwards to the "waiting" state.
///
/// Rebuilds the actor's name/owner string into a stack buffer, queues sound
/// `0x29A` when the player index is below 4, and dispatches state descriptor
/// `0x80829508` (`StateID_WaitShoo`) through the interface object at `+0x454`
/// when the name lookup succeeded.
///
/// # Original
/// `FUN_8066A0B0`, `0x8066A0B0`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a0b0_FUN_8066a0b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object. Ghidra loses this argument because
///   the body starts with the `0x802DCD74` register-save thunk; the C recovers
///   it as `puVar2`, and the Rust passes it explicitly. The first instruction
///   after the save thunk is `lha r4,0x44C(r3)` (`0xA883044C`), a load: `r4` is
///   not an argument and `+0x44C` is not written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F4F0`, `0x80044550`, `0x80669560`,
/// `0x80069530`, `0x8006A4B0` and `0x80199390`; may dispatch the interface
/// virtual at `object+0x18`.
///
/// # Safety
/// `actor` must be live and the interface word at `+0x454` must be a valid
/// object when the name lookup returns non-zero.
///
/// # Confidence
/// high - the lost `this` is reconstructed from the prologue instructions;
/// every other call and store is explicit.
pub unsafe fn fn_8066a0b0(actor: usize) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    // unknown: 0x8015F4F0 formats/copies the actor name into +0x44E; its second
    // argument is the signed halfword at +0x44C and its third is the size 0x100.
    let name_result = abi_call3!(
        0x8015_F4F0,
        actor + 0x44E,
        platform::read_u16(actor + 0x44C) as i16 as i32 as u32,
        0x100
    );
    abi_call1!(0x8004_4550, actor);
    abi_call1!(crate::platform::rel(0x8066_9560), actor);

    if platform::read_u8(actor + 0x766) < 4 {
        // observed: r3 still holds the sign-extended byte at +0x766 when the
        // call to 0x80069530 is made.
        let sound_context =
            abi_call1!(0x8006_9530, platform::read_u8(actor + 0x766) as u32);
        // unknown: 0x8006A4B0 copies a three-float vector from actor+0xAC into
        // the 40-byte stack buffer consumed by the sound call.
        let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x29A,
            platform::read_u32(actor),
            sample.as_mut_ptr() as u32,
            sound_context
        );
    }

    if name_result != 0 {
        // observed: the dispatch target is descriptor 0x80829508, the
        // `StateID_WaitShoo` entry registered by fn_8066a820.
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9508));
    }
}

/// Re-runs the name lookup and dispatches the `StateID_Wait` descriptor.
///
/// This is the short form of [`fn_8066a0b0`] used by the model/update path: it
/// rebuilds the name buffer, calls the shared release helpers, and when the
/// lookup succeeded dispatches descriptor `0x80829408` (`StateID_Wait`).
///
/// # Original
/// `FUN_8066A2C0`, `0x8066A2C0`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a2c0_FUN_8066a2c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object. (`lha r4,0x44C(r3)` loads the
///   halfword for `0x8015F4F0`; nothing is stored there.)
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F4F0`, `0x80044550`, `0x80669560`; may
/// dispatch through the interface at `+0x454`.
///
/// # Safety
/// `actor` must be live and `+0x454` must be a valid interface object.
///
/// # Confidence
/// high - the body is three calls and one conditional virtual call.
pub unsafe fn fn_8066a2c0(actor: usize) {
    let name_result = abi_call3!(
        0x8015_F4F0,
        actor + 0x44E,
        platform::read_u16(actor + 0x44C) as i16 as i32 as u32,
        0x100
    );
    abi_call1!(0x8004_4550, actor);
    abi_call1!(crate::platform::rel(0x8066_9560), actor);

    if name_result != 0 {
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9408));
    }
}

/// Leaves the rider's current state, or detaches when no player is bound.
///
/// # Original
/// - Ghidra: `FUN_80669F70` at `0x80669F70` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669f70_FUN_80669f70.c`
///
/// # Arguments
/// * `actor` - live rider/board object; state interface `+0x454`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When no player is bound ([`fn_80669230`] returns `0`), or when the global
/// detach gate `0x8013FAC0` reports true, dispatches state `0x80829488` through
/// interface slot `+0x18`.
///
/// # Safety
/// `actor` and its state interface must be live.
///
/// # Confidence
/// high - the two branches and the interface call are literal; the gate's
/// receiver is `r3` at `0x80669FB0`, which still holds the player returned by
/// `0x80669230`.
pub unsafe fn fn_80669f70(actor: usize) {
    let player = crate::platform::in_frame(crate::platform::rel(0x8066_9230u32), || fn_80669230(actor));
    if player == 0 || abi_call1!(0x8013_FAC0, player) != 0 {
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9488));
    }
}


/// Registers the eight `daCannonPipe_c` state descriptors.
///
/// Each descriptor uses vtable `0x807E8DB0`, nine parameter words from a
/// 0x24-byte block, callback [`fn_8066aec0`], and a node at `descriptor-0x10`.
/// After the states the function computes two floating-point values from
/// main.dol constants and performs a one-time setup guarded by `0x80829630`.
///
/// # Original
/// `FUN_8066A820`, `0x8066A820`, 1,684 bytes,
/// `work/ghidra/rel-d-basesNP/export/8066a820_FUN_8066a820.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds eight 0x30-byte descriptors and eight registry nodes, writes the
/// floats at `0x808295F8`/`0x808295FC`, and initialises the BSS block at
/// `0x80829600..0x80829630`.
///
/// # Safety
/// The REL state data and the BSS descriptors must be readable/writable; run
/// once during boot.
///
/// # Confidence
/// high - all eight state strings and every descriptor field are explicit.
pub unsafe fn fn_8066a820() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    register_state_desc(
        crate::platform::rel(0x8082_9408),
        crate::platform::rel(0x807E_8C98),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8B78),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_93F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9448),
        crate::platform::rel(0x807E_8CB8),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8B9C),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_9438),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9488),
        crate::platform::rel(0x807E_8CDC),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8BC0),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_9478),
    );
    register_state_desc(
        crate::platform::rel(0x8082_94C8),
        crate::platform::rel(0x807E_8D00),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8BE4),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_94B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9508),
        crate::platform::rel(0x807E_8D24),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8C08),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_94F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9548),
        crate::platform::rel(0x807E_8D48),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8C2C),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_9538),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9588),
        crate::platform::rel(0x807E_8D6C),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8C50),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_9578),
    );
    register_state_desc(
        crate::platform::rel(0x8082_95C8),
        crate::platform::rel(0x807E_8D90),
        crate::platform::rel(0x807E_8DB0),
        crate::platform::rel(0x807E_8C74),
        crate::platform::rel(0x8066_AEC0),
        crate::platform::rel(0x8082_95B8),
    );

    // unknown: 0x8042B7D0/B7D4/B7D8 are main.dol float constants; 0x807C8E48 is
    // a REL float. The exact gameplay meaning of the sum/product is not named.
    let scale = platform::read_f32(0x8042_B7D0);
    let sum = platform::read_f32(0x8042_B7D8)
        + platform::read_f32(0x8042_B7D0)
        + platform::read_f32(0x8042_B7D4);
    platform::write_f32(crate::platform::rel(0x8082_95FC), platform::read_f32(crate::platform::rel(0x807C_8E48)) * scale);
    platform::write_f32(crate::platform::rel(0x8082_95F8), sum);

    if platform::read_u8(crate::platform::rel(0x8082_9630)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_9604), platform::read_u32(crate::platform::rel(0x807C_8DC0usize)));
        platform::write_u32(crate::platform::rel(0x8082_9608), 0x2600);
        platform::write_u32(crate::platform::rel(0x8082_960C), 6);
        platform::write_u8(crate::platform::rel(0x8082_9630), 1);
    }
    platform::write_u32(crate::platform::rel(0x8082_9600), platform::read_u32(crate::platform::rel(0x8082_95FC)));
}

/// Destroys a registered `daCannonPipe_c` state object.
///
/// # Original
/// `FUN_8066AEC0`, `0x8066AEC0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066aec0_FUN_8066aec0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - descriptor/state object, or null.
/// * `free` - positive when the caller owns the storage.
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
/// high - standard registered destructor shape, identical to `fn_80650980`.
pub unsafe fn fn_8066aec0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8066a7c0` at `0x8066A7C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066a7c0_FUN_8066a7c0.c`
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
/// - Ghidra: `FUN_8066a7c0` at `0x8066A7C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066a7c0_FUN_8066a7c0.c`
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
pub unsafe fn fn_8066a7c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8066a7f0` at `0x8066A7F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066a7f0_FUN_8066a7f0.c`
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
/// - Ghidra: `FUN_8066a7f0` at `0x8066A7F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066a7f0_FUN_8066a7f0.c`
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
pub unsafe fn fn_8066a7f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}


/// Returns the player actor bound to the actor's slot byte, if any.
///
/// # Original
/// - Ghidra: `FUN_80669230` at `0x80669230` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669230_FUN_80669230.c`
///
/// # Arguments
/// * `actor` - live actor; slot byte at `+0x766`.
///
/// # Returns
/// The player actor when the slot is `0..3`, the player exists and its mask bit
/// is set; otherwise `0`.
///
/// # Side effects
/// Replaces the slot byte with `0xFF` when the bound player cannot be used.
///
/// # Safety
/// The main.dol player table must be initialised.
///
/// # Confidence
/// medium - the guard, the mask test and the invalid-slot write are literal;
/// `0x8005F900` is the player fetch modelled by [`player_actor`].
pub unsafe fn fn_80669230(actor: usize) -> usize {
    let slot = platform::read_u8(actor + 0x766) as i8;
    if slot >= 0 && slot < 4 {
        let player = platform::call1(0x8005_F900, slot as u32) as usize;
        if player != 0
            && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << (slot as u32))) != 0
        {
            return player;
        }
        platform::write_u8(actor + 0x766, 0xFF);
    }
    0
}

/// Gates the actor's contact against the other actor's horizontal extent.
///
/// # Original
/// - Ghidra: `FUN_806692b0` at `0x806692B0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806692b0_FUN_806692b0.c`
///
/// # Arguments
/// * `actor` - live actor; interface at `+0x454`, slot byte `+0x766`.
/// * `other` - the other actor; `x` at `+0xAC`, mode word `+0x1090`.
///
/// # Returns
/// `1` when the interface reports the object and the two `x` spans overlap;
/// `0` when the interface reports nothing, the slot is unset, or the spans are
/// disjoint.
///
/// # Safety
/// Both actors must be live and the interface at `+0x454` must be valid.
///
/// # Confidence
/// medium - the two virtual calls, the `0xFF` slot test and the span
/// comparisons are literal; the role of `+0x1090` is `// inferred:` (variant
/// select for the half-width).
pub unsafe fn fn_806692b0(actor: usize, other: usize) -> u32 {
    let interface = vmethod0(actor + 0x454, 0x28) as usize;
    let detected = vmethod1(interface, 0x14, crate::platform::rel(0x8082_9408));
    if detected == 0 {
        return 0;
    }

    if platform::read_u8(actor + 0x766) != 0xFF {
        return 0;
    }

    let mut half_width = platform::read_f32(crate::platform::rel(0x807C_8E14));
    if platform::read_i32(other + 0x1090) == 3 {
        half_width = platform::read_f32(crate::platform::rel(0x807C_8E10));
    }
    let margin = platform::read_f32(crate::platform::rel(0x807C_8E18));
    let own_x = DBaseActor::at(actor).pos().x();
    let other_x = DBaseActor::at(other).pos().x();

    if margin + own_x < half_width + other_x || other_x - half_width < own_x - margin {
        0
    } else {
        1
    }
}

/// Claims a player slot for the actor when none is bound yet.
///
/// # Original
/// - Ghidra: `FUN_806693d0` at `0x806693D0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806693d0_FUN_806693d0.c`
///
/// # Arguments
/// * `actor` - live actor; slot byte `+0x766`.
/// * `slot` - player index to record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `slot` to `+0x766` only when the byte is currently `0xFF`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - one guard and one store, both literal.
pub unsafe fn fn_806693d0(actor: usize, slot: u8) {
    if platform::read_u8(actor + 0x766) != 0xFF {
        return;
    }
    platform::write_u8(actor + 0x766, slot);
}

/// Activates the two embedded `0x60`-byte objects.
///
/// # Original
/// - Ghidra: `FUN_806693f0` at `0x806693F0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806693f0_FUN_806693f0.c`
///
/// # Arguments
/// * `actor` - live actor; array `+0x69C..+0x75C`, flag `+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call only, initialises each `0x60`-byte element with
/// `0x800DAE80` and sets `+0x764 = 1`.
///
/// # Safety
/// The array elements must be writable `0x800DAE80`-compatible objects.
///
/// # Confidence
/// high - the guard, the stride and the flag write are literal.
pub unsafe fn fn_806693f0(actor: usize) {
    if platform::read_u8(actor + 0x764) == 0 {
        let mut element = actor + 0x69C;
        while element < actor + 0x75C {
            abi_call1!(0x800D_AE80, element);
            element += 0x60;
        }
        platform::write_u8(actor + 0x764, 1);
    }
}

/// Releases the two embedded `0x60`-byte objects.
///
/// # Original
/// - Ghidra: `FUN_80669460` at `0x80669460` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669460_FUN_80669460.c`
///
/// # Arguments
/// * `actor` - live actor; array `+0x69C..+0x75C`, flag `+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x764` is set, dispatches the element virtual at `+0x0C` for each of
/// the two `0x60`-byte objects.
///
/// # Safety
/// Each element must hold a valid vtable.
///
/// # Confidence
/// medium - the loop and the dispatch are literal; the virtual slot `+0x0C` is
/// `// inferred:` as the element destructor.
pub unsafe fn fn_80669460(actor: usize) {
    if platform::read_u8(actor + 0x764) == 0 {
        return;
    }
    let mut element = actor + 0x69C;
    while element < actor + 0x75C {
        vmethod0(element, 0x0C);
        element += 0x60;
    }
}

/// Deactivates the two embedded `0x60`-byte objects.
///
/// # Original
/// - Ghidra: `FUN_806694c0` at `0x806694C0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806694c0_FUN_806694c0.c`
///
/// # Arguments
/// * `actor` - live actor; array `+0x69C..+0x75C`, flag `+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x764` is set, calls `0x800DAED0` on each element and clears the flag.
///
/// # Safety
/// The array elements must be live.
///
/// # Confidence
/// high - the guard, the loop, the call and the flag clear are literal.
pub unsafe fn fn_806694c0(actor: usize) {
    if platform::read_u8(actor + 0x764) == 0 {
        return;
    }
    let mut element = actor + 0x69C;
    while element < actor + 0x75C {
        abi_call1!(0x800D_AED0, element);
        element += 0x60;
    }
    platform::write_u8(actor + 0x764, 0);
}

/// Publishes the per-variant table pointer for the actor.
///
/// # Original
/// - Ghidra: `FUN_80669530` at `0x80669530` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669530_FUN_80669530.c`
///
/// # Arguments
/// * `actor` - live actor; variant `(flags +0x04) & 0xF`, pointer `+0x760`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x807C8DC0 + variant * 8` when the variant is below `7`, otherwise
/// the base table `0x807C8DC0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the mask, the bound and the store are literal; the table contents
/// are `// unknown:`.
pub unsafe fn fn_80669530(actor: usize) {
    let variant = (platform::read_u32(actor + 4) & 0xF) as usize;
    let table = if variant < 7 {
        crate::platform::rel(0x807C_8DC0) + variant * 8
    } else {
        crate::platform::rel(0x807C_8DC0)
    };
    platform::write_u32(actor + 0x760, table as u32);
}

/// Tests whether the rider may still claim a seat on the board.
///
/// # Original
/// - Ghidra: `FUN_80669DC0` at `0x80669DC0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669dc0_FUN_80669dc0.c`
///
/// # Arguments
/// * `actor` - rider/board object; offset `+0x394`, flag `+0x765`.
/// * `other` - candidate player; ready byte `+0x38C`, seat query virtual
///   `+0x6C`, contact box `+0xEA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the candidate is ready, its seat index is `0..3`, the global player
/// mask selects it, the contact box reports a hit and [`fn_806692b0`] accepts
/// the span, records the seat with [`fn_806693d0`].
///
/// # Safety
/// Both objects must be live and the world transform readable.
///
/// # Confidence
/// medium - the five gates and the offset vector are literal; the box and
/// transform helpers are unprototyped.
pub unsafe fn fn_80669dc0(actor: usize, other: usize) {
    if DActor::at(other).kind() != 1 {
        return;
    }

    let descriptor_ptr = {
        // observed: the seat query goes through the class vtable at +0x60.
        let function = ptr_at(ptr_at(other + 0x60) + 0x6C);
        let describe = crate::platform::guest_fn!(function, fn(u32) -> u32);
        describe(other as u32) as usize
    };
    let slot = platform::read_u8(descriptor_ptr);
    let seat = slot as i8;
    if seat < 0
        || seat >= 4
        || (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << (seat as u32))) == 0
        || abi_call1!(0x8005_E500, other + 0xEA4) == 0
        || crate::platform::in_frame(crate::platform::rel(0x8066_92B0u32), || fn_806692b0(actor, other)) == 0
    {
        return;
    }

    let mut point = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + platform::read_f32(actor + 0x394),
        DBaseActor::at(actor).pos().y() + platform::read_f32(actor + 0x398),
        DBaseActor::at(actor).pos().z() + platform::read_f32(actor + 0x39C),
    ]);
    let inside = abi_call3!(
        0x8013_F9E0,
        other,
        point.as_mut_ptr() as u32,
        (platform::read_u8(actor + 0x765) != 0) as u32
    );
    if inside != 0 {
        fn_806693d0(actor, slot);
    }
}

/// Emits the two rotated shadow quads and their culling extents.
///
/// A byte at `+0x768` selects which of two mirrored geometries is emitted. Both
/// convert the actor angle `+0x44E` (1/256-turn units) through the two
/// `0x80237xxx` table interpolators, scale by the 16.0 half-size, submit two
/// eight-argument records into `+0x69C` and `+0x6FC`, and finally push the three
/// extents into the culling owner at `+0x4D4`.
///
/// # Original
/// - Ghidra: `FUN_80669560` at `0x80669560` (916 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669560_FUN_80669560.c`
///
/// # Arguments
/// * `this` - actor; mirror flag `+0x768`, angle `+0x44E`, origin `+0x3A0`/
///   `+0x3A4`, shadow records `+0x69C`/`+0x6FC`, culling owner `+0x4D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both 0x60-byte shadow records through `0x800DB210`, then the three
/// extent bytes of the culling owner through `0x8007FCE0`/`FD10`/`FD40`.
///
/// # Safety
/// `this` must be live and both records writable; the two table interpolators and
/// `0x800DB210` must be initialised.
///
/// # Confidence
/// high - both mirror arms are transcribed instruction for instruction; the only
/// external facts are `GQR3 = 0x00050005` (documented in
/// `docs/REL_ELF_MAPPING.md`, type 5 unsigned 16-bit, scale 0) and the meaning of
/// the two `0x80237xxx` table interpolators.
pub unsafe fn fn_80669560(this: usize) {
    let angle = platform::read_u16(this + 0x44E);
    let origin_x = platform::read_f32(this + 0x3A0);
    let origin_z = platform::read_f32(this + 0x3A4);
    let one_over_256 = platform::read_f32(crate::platform::rel(0x807C_8E1C)); // 0.00390625
    let half = platform::read_f32(crate::platform::rel(0x807C_8E20)); // 16.0
    let full = platform::read_f32(crate::platform::rel(0x807C_8E24)); // 32.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_8E28)); // 0.0

    // observed: the three extents pushed into the culling owner at the tail.
    let extent_a;
    let extent_b;
    let extent_c;

    if platform::read_u8(this + 0x768) == 1 {
        // observed: mirrored geometry, angle biased by -0x4000.
        let biased = angle.wrapping_sub(0x4000) as i16;
        let radians = biased as u16 as f32 * one_over_256;
        let sin = f32_of_f32(0x8023_7C40, radians);
        let cos = f32_of_f32(0x8023_7BD0, radians);
        let half_x = half * sin;
        let half_z = half * cos;

        let mut point = crate::platform::GuestLocal::new( [origin_x - half_x, origin_z - half_z]);
        extent_a = (origin_x + half_x) - full;
        extent_b = origin_z + half_z;
        extent_c = origin_x + half_x;
        call_f32x3_u32x6(
            0x800D_B210,
            zero,
            full,
            zero,
            (this + 0x69C) as u32,
            this as u32,
            point.as_mut_ptr() as u32,
            biased as i32 as u32,
            1u32,
            0u32,
        );

        // observed: the second quad reuses the same point and the reciprocal
        // square root of the squared offsets.
        let a = -half - point[0];
        let b = zero - point[1];
        let at = call_f32x2(0x8016_11C0, b, a) as i32;
        let sum = a * a + b * b;
        let distance = if sum > zero {
            sum * crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(sum)
        } else {
            zero
        };
        call_f32x3_u32x6(
            0x800D_B210,
            zero,
            zero,
            -distance,
            (this + 0x6FC) as u32,
            this as u32,
            point.as_mut_ptr() as u32,
            (at.wrapping_sub(0x8000) as i16 as i32) as u32,
            1u32,
            0u32,
        );
    } else {
        // observed: base geometry, angle biased by +0x4000.
        let biased = angle.wrapping_add(0x4000) as i16;
        let radians = biased as u16 as f32 * one_over_256;
        let sin = f32_of_f32(0x8023_7C40, radians);
        let cos = f32_of_f32(0x8023_7BD0, radians);
        let half_x = half * sin;
        let half_z = half * cos;

        let mut point = crate::platform::GuestLocal::new( [origin_x - half_x, origin_z - half_z]);
        extent_a = origin_x + half_x;
        extent_c = full + extent_a;
        extent_b = origin_z + half_z;
        call_f32x3_u32x6(
            0x800D_B210,
            zero,
            zero,
            -full,
            (this + 0x69C) as u32,
            this as u32,
            point.as_mut_ptr() as u32,
            angle.wrapping_sub(0x4000) as i16 as i32 as u32,
            1u32,
            0u32,
        );

        let a = half - point[0];
        // observed: the image subtracts the BSS word 0x80829600, which is zero
        // in the shipped image; the pool 0.0 at 0x807C8E28 is a different word.
        let b = zero - point[1];
        let at = call_f32x2(0x8016_11C0, b, a) as i32;
        let sum = a * a + b * b;
        let distance = if sum > zero {
            sum * crate::platform::guest_fn!(0x8023_7BA0usize, fn(f32) -> f32)(sum)
        } else {
            zero
        };
        call_f32x3_u32x6(
            0x800D_B210,
            zero,
            distance,
            zero,
            (this + 0x6FC) as u32,
            this as u32,
            point.as_mut_ptr() as u32,
            (at as i16 as i32) as u32,
            1u32,
            0u32,
        );
    }

    // observed: both arms share this tail; the culling extents are pushed in
    // the f1-first call shape of 0x8007FCE0/0x8007FD10/0x8007FD40.
    abi_call1!(crate::platform::rel(0x8066_93F0), this);
    call_f32_u32(0x8007_FCE0, extent_a, (this + 0x4D4) as u32);
    call_f32_u32(0x8007_FD10, extent_b, (this + 0x4D4) as u32);
    call_f32_u32(0x8007_FD40, extent_c, (this + 0x4D4) as u32);
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80668f60` at `0x80668F60` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668f60_FUN_80668f60.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the same two-guard body as `0x80606A10`.
pub unsafe fn fn_80668f60(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80668fa0` at `0x80668FA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668fa0_FUN_80668fa0.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical to `0x80668F60`.
pub unsafe fn fn_80668fa0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: destroys the `+0x18` member, optionally frees, returns.
///
/// # Original
/// - Ghidra: `FUN_80668fe0` at `0x80668FE0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80668fe0_FUN_80668fe0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls the `+0x18` destructor and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the same body as `0x80606A90`.
pub unsafe fn fn_80668fe0(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Deleting destructor: destroys the sub-object at `+0x18` and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_80669040` at `0x80669040` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669040_FUN_80669040.c`
///
/// # Arguments
/// * `this` - object with a destructible sub-object at `+0x18`, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged (`mr r3,r30` before the epilogue).
///
/// # Side effects
/// Calls `0x8015_F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B_9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - byte-identical to the already-translated [`fn_80614470`]: the three
/// guards (`cmpi cr0,3,r3,0`, `addic. r3,r3,24`, `cmpi cr0,31,r31,0`) and both
/// call targets were read from the raw words.
pub unsafe fn fn_80669040(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Deleting destructor: runs the `0x800D_AE00` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806691d0` at `0x806691D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806691d0_FUN_806691d0.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x800D_AE00(this, 0)` when `this != 0` and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x800D_AE00`.
///
/// # Confidence
/// high - the guard, the `li r4,0` second argument and the
/// `cmpi cr0,31,r31,0` / `ble` free test are literal; same body as the
/// translated [`fn_806948f0`], only the teardown address differs.
pub unsafe fn fn_806691d0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x800D_AE00, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}
