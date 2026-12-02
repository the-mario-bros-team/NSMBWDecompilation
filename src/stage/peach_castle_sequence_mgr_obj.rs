//! `daPeachCastleSequenceMgrObj_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `0xB8`-byte actor allocated by [`fn_80720600`].
///
/// Runs the actor base constructor, installs class vtable `0x8080A010`, builds
/// the layout/interface group at `+0x70..+0x84`, and the NW4R interface wrapper
/// at `+0x88`. The interface vtable is replaced by `0x8080A060`.
///
/// # Original
/// `FUN_80720720`, `0x80720720`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720720_FUN_80720720.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420` and `0x8015FC90`; writes `+0x60`, `+0x70..+0x88`.
///
/// # Safety
/// `actor` must point to at least `0xB8` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - the body is explicit; the class identity is `// unknown:`.
pub unsafe fn fn_80720720(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_A010));
    platform::write_u32(actor + 0x70, crate::platform::rel(0x8080_A090));
    platform::write_u32(actor + 0x74, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x78, crate::platform::rel(0x8080_A0C0));
    platform::write_u32(actor + 0x7C, crate::platform::rel(0x8080_A0D8));
    platform::write_u32(actor + 0x80, actor as u32);
    platform::write_u32(actor + 0x84, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x88,
        actor + 0x74,
        actor + 0x78,
        crate::platform::rel(0x8083_01C8u32)
    );
    platform::write_u32(actor + 0x70, crate::platform::rel(0x8080_A060));
    actor
}

/// Frees a Peach-castle block-family object without the destructor pass.
///
/// # Original
/// - Ghidra: `FUN_80720890` at `0x80720890` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720890_FUN_80720890.c`
///
/// # Arguments
/// * `this` - object handle, possibly `0`.
/// * `free` - positive when the block may be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the allocator release `0x802B9280` when both `this != 0` and
/// `free > 0`. Unlike [`fn_80720230`] there is no destructor call first.
///
/// # Safety
/// `this` must be null or an allocated block owned by `0x802B9280`.
///
/// # Confidence
/// medium - the flags and the release call are literal, but the export prints
/// `func_0x802b9280()` without an argument; the sibling functions in this window
/// pass the object in `r3`, which is reproduced here as an
/// `// inferred:` recovered argument.
pub unsafe fn fn_80720890(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        // inferred: the argument is dropped by Ghidra; sibling at 0x80720230
        // passes `this` in r3.
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Runs the short respawn debounce driven by the two words at `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80720a90` at `0x80720a90` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720a90_FUN_80720a90.c`
///
/// # Arguments
/// * `this` - owner of the timer state: `+0xAC` state, `+0xB0` countdown,
///   `+0xB4` arming flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In state `0` an armed flag starts a `0x14` frame countdown; in state `1` the
/// countdown is decremented and, when it reaches `0`, `0x800B4F80` is called and
/// all three fields are cleared.
///
/// # Safety
/// `this` must be live for `+0xB4`.
///
/// # Confidence
/// medium - every load/store and branch is literal; the callee at `0x800B4F80`
/// is printed with no arguments, so its role stays `// unknown:`, and the call is
/// emitted address-only exactly as the export shows.
pub unsafe fn fn_80720a90(this: usize) {
    if (crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).unk_ac() as i32) == 0 {
        if crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).unk_b4() != 0 {
            crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_b0(0x14);
            crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_ac(1);
        }
    } else if (crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).unk_ac() as i32) == 1 {
        let remaining = (crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).unk_b0() as i32) - 1;
        crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_b0(remaining as u32);
        if remaining < 1 {
            // unknown: 0x800B4F80; no argument survives in the export.
            platform::call0(0x800B_4F80);
            crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_b4(0);
            crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_b0(0);
            crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_ac(0);
        }
    }
}

/// Dispatches one of two `0x8005Cxxx` calls by the `flag`.
///
/// # Original
/// - Ghidra: `FUN_80720980` at `0x80720980` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720980_FUN_80720980.c`
///
/// # Arguments
/// * `_this` - unused first argument.
/// * `flag` - non-zero selects `0x8005CA50`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls one of the two effect functions with the global at
/// `0x80429C94`.
///
/// # Safety
/// `0x80429C94` must hold a live effect pool.
///
/// # Confidence
/// high - both arms load the same recomputed `-0x630C` global and end in a
/// tail branch; the export truncates at both `halt_baddata` sites.
pub unsafe fn fn_80720980(_this: usize, flag: u32) -> u32 {
    let pool = platform::read_u32(0x8042_9C94);
    if flag != 0 {
        abi_call2!(0x8005_CA50, pool, 0)
    } else {
        abi_call1!(0x8005_C930, pool)
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_807208d0` at `0x807208D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807208d0_FUN_807208d0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_807208d0(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Dispatches virtual slot `0x10` on the `0x70` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_80720920` at `0x80720920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720920_FUN_80720920.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x70`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x70) + 0x10)(this + 0x70)`.
///
/// # Safety
/// `this + 0x70` must hold a live vtable with a valid `0x10` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_80720920(this: usize) -> u32 {
    vmethod0(this + 0x70, 0x10);
    1
}

/// Applies the boss-defeat state to the actor and the global effect pool.
///
/// # Original
/// - Ghidra: `FUN_807209b0` at `0x8072_09B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807209b0_FUN_807209b0.c`
///
/// # Arguments
/// * `this` - live actor; defeated flag byte `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when the global course-state halfword `0x8042_8730` equals `0x2EE`
/// (the shipped "final level" id): stores `1` at `this + 0xB4`, calls
/// [`fn_80720980`]`(this, 0)`, then stores `1` at `+0x58` and `+0x94` of the
/// pool pointed to by `0x8042_9C94`.
///
/// # Safety
/// `this` must be live and `0x8042_9C94` must hold a valid effect pool while
/// the state equals `0x2EE`.
///
/// # Confidence
/// high - the `lhz` (Ghidra's `_DAT_80428730` overlapping symbol is a 16-bit
/// field here), the `cmpli 0x2EE`, both pool stores and the `fn_80720980`
/// call are explicit; the pool field offsets `+0x58`/`+0x94` are the same
/// pair written by the already-translated [`fn_8073dc50`].
pub unsafe fn fn_807209b0(this: usize) {
    if platform::read_u16(0x8042_8730) == 0x2EE {
        crate::game::layouts::DaPeachCastleSequenceMgrObj::at(this as usize).set_unk_b4(1);
        fn_80720980(this, 0);
        let pool = platform::read_u32(0x8042_9C94) as usize;
        platform::write_u32(pool + 0x58, 1);
        platform::write_u32(pool + 0x94, 1);
    }
}


/// Registers the single `daPeachCastleSequenceMgrObj_c` state.
///
/// The state string is truncated in the Ghidra symbol as `s_...`; the
/// descriptor is `0x808301C8`, the nine parameter words start at
/// `0x8080A170`, and the shared state vtable is `0x8080A1C0`.
///
/// # Original
/// `FUN_80720DF0`, `0x80720DF0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720df0_FUN_80720df0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor and links its node at `0x808301B8`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn fn_80720df0() {
    register_state_desc(
        crate::platform::rel(0x8083_01C8),
        crate::platform::rel(0x8080_A194),
        crate::platform::rel(0x8080_A1C0),
        crate::platform::rel(0x8080_A170),
        crate::platform::rel(0x8072_0F00),
        crate::platform::rel(0x8083_01B8),
    );
}

/// Destroys one registered `daPeachCastleSequenceMgrObj_c` state object.
///
/// # Original
/// `FUN_80720F00`, `0x80720F00`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720f00_FUN_80720f00.c`.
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
pub unsafe fn fn_80720f00(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates `0xB8` bytes and constructs a small actor.
///
/// # Original
/// `FUN_80720600`, `0x80720600`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720600_FUN_80720600.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0xB8` bytes from `0x801628C0` and calls [`fn_80720720`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_80720600() {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0xB8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x8072_0720u32), || fn_80720720(object));
    }
}

/// Finishes the in-place constructor and publishes the helper object.
///
/// # Original
/// - Ghidra: `FUN_80720630` at `0x80720630` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720630_FUN_80720630.c`
///
/// # Arguments
/// * `this` - object whose class vtable is installed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x80064110`, installs the class vtable `0x80809F38` at `+0x60`, then
/// stores `0x80162B00(0x168, this, 0, 0)` in the global `0x808301F8`. This is the
/// in-place tail that [`fn_807205d0`] reaches after its `0x398`-byte allocation.
///
/// # Safety
/// `this` must be a zeroed object at least `0x168` bytes long.
///
/// # Confidence
/// high - the vtable, the size and the global are literal; the allocator role of
/// `0x80162B00` is `// observed:` from this store and the wave-30 note.
pub unsafe fn fn_80720630(this: usize) -> usize {
    platform::call1(0x8006_4110, this as u32);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8080_9F38));
    platform::write_u32(crate::platform::rel(0x8083_01F8), abi_call4!(0x8016_2B00, 0x168, this, 0, 0));
    this
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_80721020` at `0x80721020` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80721020_FUN_80721020.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_80721020() -> u32 {
    0x8037_7A04
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80720d90` at `0x80720D90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720d90_FUN_80720d90.c`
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
/// - Ghidra: `FUN_80720d90` at `0x80720D90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720d90_FUN_80720d90.c`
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
pub unsafe fn fn_80720d90(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80720dc0` at `0x80720DC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720dc0_FUN_80720dc0.c`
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
/// - Ghidra: `FUN_80720dc0` at `0x80720DC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720dc0_FUN_80720dc0.c`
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
pub unsafe fn fn_80720dc0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0xC)
}
