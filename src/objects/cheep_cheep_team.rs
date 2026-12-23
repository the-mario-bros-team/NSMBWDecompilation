//! `daTeamPukuPuku_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


/// Kills the owner once none of the four spawned handles resolves.
///
/// # Original
/// - Ghidra: `FUN_80742600` at `0x80742600` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742600_FUN_80742600.c`
///
/// # Arguments
/// - `actor`: owning marker actor; handle array `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x80162D00` lookups and, when all four are dead, one
/// `0x80064D10(actor, 0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the counting loop, the `== 4` gate and the kill call are literal;
/// the C prints `0x80162D00` without an argument, so the handle word is passed
/// as `// inferred:` from the only value the loop holds.
pub unsafe fn fn_80742600(actor: usize) {
    let mut dead = 0;
    for slot in 0..4 {
        let handle = platform::read_u32(actor + 0x3D0 + slot * 4);
        if handle != 0 && abi_call1!(0x8016_2D00, handle) == 0 {
            dead += 1;
        }
    }
    if dead == 4 {
        abi_call2!(0x8006_4D10, actor, 0);
    }
}


/// Destroys the owner and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80742800` at `0x80742800` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742800_FUN_80742800.c`
///
/// # Arguments
/// - `owner`: object to tear down, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// `0x8015F800(owner, 0)` and, for `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be live or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - the standard registered-state destructor shape.
pub unsafe fn fn_80742800(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80742920` at `0x80742920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742920_FUN_80742920.c`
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
pub unsafe fn fn_80742920(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80742950` at `0x80742950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742950_FUN_80742950.c`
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
/// - Ghidra: `FUN_80742950` at `0x80742950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742950_FUN_80742950.c`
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
pub unsafe fn fn_80742950(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Looks up a word in the `0x807CE100` table by variant and query result.
///
/// # Original
/// - Ghidra: `FUN_807422F0` at `0x807422F0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807422f0_FUN_807422f0.c`
///
/// # Arguments
/// - `actor`: marker actor; variant word `+0x3E4`.
///
/// # Returns
/// The table word at `0x807CE100 + (variant * 2 + query) * 4`.
///
/// # Side effects
/// None except the `0x800B2EE0` query.
///
/// # Safety
/// `actor` must be live; the index must stay inside the table.
///
/// # Confidence
/// medium - the index arithmetic and the table base are literal; the role of
/// `0x800B2EE0(2)` is `// unknown:`.
pub unsafe fn fn_807422f0(actor: usize) -> u32 {
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    let query = abi_call1!(0x800B_2EE0, 2) as i32;
    let index = platform::read_i32(actor + 0x3E4) * 2 + query;
    platform::read_u32(crate::platform::rel(0x807C_E100) + index as usize * 4)
}

/// Builds the bit mask of distinct player variants used this frame.
///
/// With no variants the mask stays `0`; a count of exactly 4 returns `0xF`
/// immediately; otherwise up to eight queries pick bits until the requested
/// number of distinct variants is collected.
///
/// # Original
/// - Ghidra: `FUN_80742340` at `0x80742340` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742340_FUN_80742340.c`
///
/// # Arguments
/// - `actor`: marker actor. The C recovers the object through the
///   `0x802DCD74` register-save thunk, so the object is modelled as an
///   argument; variant count `+0x3F0`.
///
/// # Returns
/// The mask, as the `0x802DCDC0` epilogue returns it.
///
/// # Side effects
/// Only the `0x800B2EE0(4)` queries.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the fast path, the counting loop and the eight-try cap are
/// literal; `0x802DCD74`/`0x802DCDC0` are the compiler save/restore fragments
/// described in the module header, and the range of `0x800B2EE0(4)` is
/// `// inferred:` to stay below 4.
pub unsafe fn fn_80742340(actor: usize) -> u32 {
    let count = platform::read_u32(actor + 0x3F0);
    let mut mask = 0u32;
    if count != 0 {
        if count == 4 {
            mask = 0xF;
        } else {
            let mut picked = 0u32;
            let mut tries = 0;
            loop {
                if count <= picked {
                    break;
                }
                let bit = abi_call1!(0x800B_2EE0, 4);
                // observed: the C masks the shifted bit with 0xFF.
                if mask & (1u32 << bit) == 0 {
                    picked += 1;
                    mask |= (1u32 << bit) & 0xFF;
                }
                tries += 1;
                if tries >= 8 {
                    break;
                }
            }
        }
    }
    mask
}

/// Spawns one per-player effect actor and stores its handle in the slot.
///
/// Type `0x9F` is used for the even variant and `0xA1` for the odd one; the
/// returned word (or the raw spawn record) is stored at `+0x3D0 + slot * 4`.
///
/// # Original
/// - Ghidra: `FUN_807423E0` at `0x807423E0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807423e0_FUN_807423e0.c`
///
/// # Arguments
/// - `actor`: owning marker actor; class flags `+0x38F`.
/// - `position`: pointer to the three-float spawn position.
/// - `flags`: packed spawn flags built by the caller.
/// - `variant`: `0` selects type `0x9F`, anything else selects `0xA1`.
/// - `slot`: destination index into the four-word handle array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the spawn factory `0x80064680` and writes one handle word.
///
/// # Safety
/// `actor` must be live, `position` readable and `slot` 0..3.
///
/// # Confidence
/// high - both type literals, the six arguments and the guarded store are
/// literal.
pub unsafe fn fn_807423e0(actor: usize, position: usize, flags: u32, variant: i32, slot: usize) {
    let kind = if variant == 0 { 0x9F } else { 0xA1 };
    let spawned = abi_call6!(
        0x8006_4680,
        kind,
        actor,
        flags,
        position,
        0,
        DActor::at(actor).layer()
    );
    if spawned != 0 {
        platform::write_u32(actor + slot * 4 + 0x3D0, platform::read_u32(spawned as usize));
    }
}

/// Returns the `+0x3E8` pointer, or a random value below `4` when it is null.
///
/// # Original
/// - Ghidra: `FUN_807422d0` at `0x807422D0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807422d0_FUN_807422d0.c`
///
/// # Arguments
/// * `this` - object with the optional pointer at `+0x3E8`.
///
/// # Returns
/// The non-null pointer, otherwise `0x800B2EE0(4)`.
///
/// # Side effects
/// Only the RNG call when the pointer is null.
///
/// # Safety
/// `this` must be live and the RNG initialised.
///
/// # Confidence
/// high - `cmpi`/`bclr 4,2` returns on non-zero, and the fall-through is
/// `li r3,4` plus a tail branch to `0x800B2EE0`.
pub unsafe fn fn_807422d0(this: usize) -> u32 {
    let value = platform::read_u32(this + 0x3E8);
    if value != 0 {
        value
    } else {
        abi_call1!(0x800B_2EE0, 4)
    }
}

/// Spawns the four per-player marker actors, positioned with the layout selected
/// by the incoming `mode`.
///
/// The marker's packed config word at `+4` is decoded by the caller at
/// `0x80742200` into nibbles (mode `bits 28..31`, variant `bits 24..27`, table
/// index `bits 20..23`, count `bits 16..19`, flag `+0x348` from `bit 30`) and
/// this body is then entered with the mode still in `r4` (`0x80742240`).
///
/// # Original
/// - Ghidra: `FUN_80742470` at `0x80742470` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80742470_FUN_80742470.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `mr r21,r3` / `mr r22,r4`
///   after the `0x802DCD58` save stub, `lis r20,0x807D`/`addi r20,r20,-0x7F00`
///   (= `0x807CE100`), `rlwinm r3,r3,12,0,19` + `oris r3,r3,0x4000`,
///   `rlwinm r0,r0,31,0,0` on the `+0x348` byte, `slw`+`rlwinm ...,0,24,31`
///   for the variant, and `cmpwi`/`cmplwi` on `r22` against `0`/`1`.
/// - Caller: `0x80742240` in `0x80742200`, which passes `r3` = marker and
///   `r4` = the low nibble of `*(marker + 4)`.
///
/// # Arguments
/// * `this` - marker actor; position `+0xAC..+0xB4`, table index `+0x3E8`,
///   variant index `+0x3E4`, count `+0x3F0`, flag byte `+0x348`.
/// * `mode` - layout selector: `0`, `1`, anything else (three offset pairs).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four [`fn_807423e0`] spawns, each preceded by [`fn_807422f0`] (spawn table
/// word) and, on the first/only iteration count, [`fn_807422d0`] (table row) and
/// [`fn_80742340`] (presence mask).
///
/// # Safety
/// `this` must be live; `mode` is expected to be the `0..15` nibble the caller
/// decodes, and the offset tables only carry rows for indices `0..3`.
///
/// # Confidence
/// high - the six table bases are `0x807CE100 + {0x10,0x50,0x90,0xD0,0x110,0x150}`
/// along with a `16 * index` stride, the packed flags are
/// `((+0x348 & 1) << 31) | 0x40000000 | (slot << 4) | ((word & 0xFFF) << 12)`
/// and the variant is `mask & (1 << slot)`. `observed:` the two argument
/// registers come from the save-stub caller, and Ghidra's 64-bit return model
/// swaps them (`iVar1` is `r3`, `(int)uVar12` is `r4`).
pub unsafe fn fn_80742470(this: usize, mode: u32) {
    let index = fn_807422d0(this) as usize;
    let mask = crate::platform::in_frame(crate::platform::rel(0x8074_2340u32), || fn_80742340(this));
    let base = crate::platform::rel(0x807C_E100) + index * 0x10;
    // `addi r4,r1,8`: 0x807423E0 hands it to 0x80064680, which keeps this
    // slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0.0f32; 3]);

    for slot in 0..4usize {
        let word = crate::platform::in_frame(crate::platform::rel(0x8074_22F0u32), || fn_807422f0(this));
        let mut x = DBaseActor::at(this).pos().x();
        let mut y = DBaseActor::at(this).pos().y();
        let z = DBaseActor::at(this).pos().z();

        if mode == 0 {
            x += platform::read_f32(base + 0x10 + slot * 4);
            y += platform::read_f32(base + 0x50 + slot * 4);
        } else if mode == 1 {
            x += platform::read_f32(base + 0x90 + slot * 4);
            y += platform::read_f32(base + 0xD0 + slot * 4);
        } else {
            x += platform::read_f32(base + 0x110 + slot * 4);
            y += platform::read_f32(base + 0x150 + slot * 4);
        }

        position[0] = x;
        position[1] = y;
        position[2] = z;

        let flags = ((DActor::at(this).facing() as u32 & 1) << 31)
            | 0x4000_0000
            | ((slot as u32) << 4)
            | ((word & 0xFFF) << 12);
        let variant = ((mask & (1u32 << slot)) & 0xFF) as i32;

        let position_ptr = position.as_mut_ptr() as usize;
        crate::platform::in_frame(crate::platform::rel(0x8074_23E0u32), || fn_807423e0(
            this,
            position_ptr,
            flags,
            variant,
            slot,
        ));
    }
}
