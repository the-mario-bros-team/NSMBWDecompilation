//! `daKinokoLift_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Refreshes the cached halfword from the actor named by `+0x1328`.
///
/// When `0x80162D00` cannot resolve the stored id the actor marks itself as
/// gone at `+0x135A`; otherwise the halfword at the record's `+0x394` is copied
/// to `+0x1356`.
///
/// # Original
/// - Ghidra: `FUN_806b42d0` at `0x806B42D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b42d0_FUN_806b42d0.c`
///
/// # Arguments
/// * `actor` - owner; id `+0x1328`, gone flag `+0x135A`, halfword `+0x1356`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One id lookup and one store.
///
/// # Safety
/// The id table behind `0x80162D00` must be live.
///
/// # Confidence
/// high - the lookup, both branches and both offsets are literal.
pub unsafe fn fn_806b42d0(actor: usize) {
    // unknown: 0x80162D00 resolves a stored actor id to its object.
    let record = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x1328)) as usize;
    if record == 0 {
        platform::write_u8(actor + 0x135A, 1);
    } else {
        platform::write_u16(actor + 0x1356, platform::read_u16(record + 0x394));
    }
}


// ---------------------------------------------------------------------------
// Wave 22: array and teardown helpers (0x806B33C0..0x806B3960, 0x806B4870)
// ---------------------------------------------------------------------------
//
// The `0x1360`-byte class built by [`fn_806b33c0`] owns five inline arrays
// created with `0x802DC9A0(stride, count)`: a 3×`0x60` block at `+0x3F0`, a
// `0x100`×`0xC` block at `+0x558`, a 9×8 block at `+0x1160`, a 9×`0xC` block
// at `+0x11C8`, a 3×8 block at `+0x1234` and a 3×`0x40` block at `+0x1254`.
// [`fn_806b38b0`]/[`fn_806b3960`]/[`fn_806b3900`] walk the 3×`0x60` block;
// [`fn_806b3570`]/[`fn_806b35f0`]/[`fn_806b3690`] destroy it together with the
// other arrays. No string names this class, so the attribution is
// `// unknown:`.

/// Builds the `0x1360`-byte object with its five inline arrays.
///
/// # Original
/// `FUN_806b33c0`, `0x806b33c0`, 344 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b33c0_FUN_806b33c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes vtable `0x807F54B0` at
/// `+0x60`, initialises the accessor at `+0x3D4` and a sub-interface at
/// `+0x528` (vtable cycled through `0x807F55D0`, `0x807F55B0`, `0x807F5590`),
/// and creates the six arrays described in the section header.
///
/// # Safety
/// The allocator, base constructor and array builders must be ready.
///
/// # Confidence
/// high - every array descriptor, vtable and field store is explicit; the
/// save/restore fragments `0x802DCD70`/`0x802DCDBC` are omitted as documented
/// compiler helpers.
pub unsafe fn fn_806b33c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1360) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_54B0));
        abi_call1!(0x8006_9020, actor + 0x3D4);

        // 3 elements of 0x60 bytes: constructor 0x806691D0, destructor 0x800DB130.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x3F0,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            3
        );

        // observed: +0x528 is initialised once, then its vtable is replaced
        // before each following array is built.
        platform::write_u32(actor + 0x524, 0);
        abi_call1!(0x8016_A010, actor + 0x528);
        platform::write_u32(actor + 0x528, crate::platform::rel(0x807F_55D0));
        platform::write_u32(actor + 0x550, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x554, 0xFF);

        // 0x100 elements of 0xC bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x558,
            crate::platform::rel(0x806B_3520u32),
            crate::platform::rel(0x806B_3530u32),
            0x0C,
            0x100
        );
        platform::write_u16(actor + 0x115C, 0);

        platform::write_u32(actor + 0x528, crate::platform::rel(0x807F_55B0));
        // 9 elements of 8 bytes: constructor/destructor 0x80601D10.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x1160,
            crate::platform::rel(0x8064_D780u32),
            crate::platform::rel(0x8060_1D10u32),
            8,
            9
        );

        platform::write_u32(actor + 0x528, crate::platform::rel(0x807F_5590));
        // 9 elements of 0xC bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x11C8,
            crate::platform::rel(0x806B_3520u32),
            crate::platform::rel(0x806B_3530u32),
            0x0C,
            9
        );
        // 3 elements of 8 bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x1234,
            crate::platform::rel(0x8064_D780u32),
            crate::platform::rel(0x8060_1D10u32),
            8,
            3
        );
        // 3 elements of 0x40 bytes: constructor/destructor pair 0x80169CD0/0x80169D20.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x1254,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3
        );
    }
    actor
}

/// Destroys one element of a `0xC`-stride array and optionally frees it.
///
/// # Original
/// `FUN_806b3530`, `0x806b3530`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3530_FUN_806b3530.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `element` - array element, or zero.
/// * `free` - positive when the array owns the element.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(element)` when `free > 0`.
///
/// # Safety
/// `element` must be null or allocated by the array owner.
///
/// # Confidence
/// high - the guard and the single free are explicit; the decompiler omits the
/// free's argument, which is still `r3`.
pub unsafe fn fn_806b3530(element: usize, free: i32) -> usize {
    if element != 0 && free > 0 {
        abi_call1!(0x802B_9280, element);
    }
    element
}

/// Destroys the `0x1360`-byte object's `+0x30` array and its base.
///
/// # Original
/// `FUN_806b3570`, `0x806b3570`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3570_FUN_806b3570.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`fn_806b33c0`], or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Destroys the `0x100`-element array at `+0x30` with `0x802DCA98`, calls the
/// base teardown `0x8016A030(actor, 0)`, and optionally frees `actor`.
///
/// # Safety
/// `actor` must be null or a live object of this layout.
///
/// # Confidence
/// high - the array descriptor, base call and optional free are explicit.
pub unsafe fn fn_806b3570(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0x30, crate::platform::rel(0x806B_3530u32), 0x0C, 0x100);
        // observed: the repeated `param_1 != 0` tests are Ghidra copies of the
        // same guard; the base teardown is unconditional here.
        abi_call2!(0x8016_A030, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Destroys the `0x1360`-byte object's `+0xC38` array and its base.
///
/// # Original
/// `FUN_806b35f0`, `0x806b35f0`, 160 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b35f0_FUN_806b35f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object of this layout, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Destroys the 9-element array at `+0xC38` and the `0x100`-element array at
/// `+0x30`, calls `0x8016A030(actor, 0)`, and optionally frees `actor`.
///
/// # Safety
/// `actor` must be null or live.
///
/// # Confidence
/// high - both array descriptors and the base call are explicit; the class is
/// `// unknown:`.
pub unsafe fn fn_806b35f0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0xC38, crate::platform::rel(0x8060_1D10u32), 8, 9);
        abi_call4!(0x802D_CA98, actor + 0x30, crate::platform::rel(0x806B_3530u32), 0x0C, 0x100);
        abi_call2!(0x8016_A030, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Destroys the four arrays of a larger object and its base.
///
/// # Original
/// `FUN_806b3690`, `0x806b3690`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3690_FUN_806b3690.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object of this layout, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Destroys the 3-element `+0xD0C`, 9-element `+0xCA0`, 9-element `+0xC38`
/// and `0x100`-element `+0x30` arrays, calls `0x8016A030(actor, 0)`, and
/// optionally frees `actor`.
///
/// # Safety
/// `actor` must be null or live.
///
/// # Confidence
/// high - all four array descriptors and the base call are explicit; the class
/// is `// unknown:`.
pub unsafe fn fn_806b3690(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + 0xD0C, crate::platform::rel(0x8060_1D10u32), 8, 3);
        abi_call4!(0x802D_CA98, actor + 0xCA0, crate::platform::rel(0x806B_3530u32), 0x0C, 9);
        abi_call4!(0x802D_CA98, actor + 0xC38, crate::platform::rel(0x8060_1D10u32), 8, 9);
        abi_call4!(0x802D_CA98, actor + 0x30, crate::platform::rel(0x806B_3530u32), 0x0C, 0x100);
        abi_call2!(0x8016_A030, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Resets the three `0x60`-byte elements at `+0x3F0`.
///
/// # Original
/// `FUN_806b38b0`, `0x806b38b0`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b38b0_FUN_806b38b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`fn_806b33c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80` on `+0x3F0`, `+0x450` and `+0x4B0`.
///
/// # Safety
/// `actor` must be live and the three elements initialised.
///
/// # Confidence
/// high - the loop bounds and stride are explicit.
pub unsafe fn fn_806b38b0(actor: usize) {
    let mut element = actor + 0x3F0;
    loop {
        abi_call1!(0x800D_AE80, element);
        element += 0x60;
        if element >= actor + 0x510 {
            break;
        }
    }
}

/// Destroys the three `0x60`-byte elements at `+0x3F0` through their virtual
/// `+0xC` slot.
///
/// # Original
/// `FUN_806b3900`, `0x806b3900`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3900_FUN_806b3900.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`fn_806b33c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches virtual `+0xC` on each element; each element's first word must be
/// a vtable.
///
/// # Safety
/// `actor` must be live and each element must have a valid vtable.
///
/// # Confidence
/// high - the loop and the virtual slot are explicit.
pub unsafe fn fn_806b3900(actor: usize) {
    let mut element = actor + 0x3F0;
    loop {
        vmethod0(element, 0x0C);
        element += 0x60;
        if element >= actor + 0x510 {
            break;
        }
    }
}

/// Releases the three `0x60`-byte elements at `+0x3F0`.
///
/// # Original
/// `FUN_806b3960`, `0x806b3960`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b3960_FUN_806b3960.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`fn_806b33c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0` on `+0x3F0`, `+0x450` and `+0x4B0`.
///
/// # Safety
/// `actor` must be live and the three elements initialised.
///
/// # Confidence
/// high - the loop bounds and stride are explicit.
pub unsafe fn fn_806b3960(actor: usize) {
    let mut element = actor + 0x3F0;
    loop {
        abi_call1!(0x800D_AED0, element);
        element += 0x60;
        if element >= actor + 0x510 {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 118: `0x135C` actor record helpers (0x806B3B50..0x806B42D0)
// ---------------------------------------------------------------------------

/// Finds the first actor of type `0x23A` whose `+0x396` byte equals `kind`.
///
/// `0x80162D50(type, previous)` walks the active-actor list: passing the
/// previously returned actor yields the next one, and the first call passes
/// zero. The walk stops at the end of the list or at the matching byte.
///
/// # Original
/// - Ghidra: `FUN_806b3b50` at `0x806B3B50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3b50_FUN_806b3b50.c`
///
/// # Arguments
/// * `kind` - value compared with the byte at `+0x396`.
///
/// # Returns
/// The matching actor, or `0` when the list ends without a match.
///
/// # Side effects
/// One actor-list lookup per candidate.
///
/// # Safety
/// The active-actor list must be walkable.
///
/// # Confidence
/// high - the list walk, the type id and the byte compare are literal; that the
/// second argument is the previous actor is visible in the loop's reuse of the
/// result.
pub unsafe fn fn_806b3b50(kind: u32) -> usize {
    let mut actor = 0usize;
    loop {
        // unknown: 0x80162D50 returns the next actor of the given type.
        actor = abi_call2!(0x8016_2D50, 0x23A, actor) as usize;
        if actor == 0 {
            return 0;
        }
        if kind == platform::read_u8(actor + 0x396) as u32 {
            return actor;
        }
    }
}

/// Copies the record header, then dispatches the `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_806b3bb0` at `0x806B3BB0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3bb0_FUN_806b3bb0.c`
///
/// # Arguments
/// * `actor` - target carrying `+0x1328`, `+0x1356` and the `+0x394`
///   interface.
/// * `record` - source record; its first word and `+0x394` halfword are copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two fields, then tail-calls virtual slot `+0x18` of the
/// `+0x394` interface with descriptor `0x8082C2D8`.
///
/// # Safety
/// Both objects must be live and the interface valid.
///
/// # Confidence
/// high - `lwz`/`lhz`/`stw`/`sth`, the `lwzu r12,0x394(r3)` load and the
/// `bcctr` through slot `+0x18` are literal; the "jump table" Ghidra reported
/// at `0x806B3BD4` is this indirect call, not a table.
pub unsafe fn fn_806b3bb0(actor: usize, record: usize) {
    let value = platform::read_u16(record + 0x394);
    platform::write_u32(actor + 0x1328, platform::read_u32(record));
    platform::write_u16(actor + 0x1356, value);
    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_C2D8));
}

/// Looks up the record named by `+0x135C` and copies its header onto the
/// actor.
///
/// # Original
/// - Ghidra: `FUN_806b3be0` at `0x806B3BE0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3be0_FUN_806b3be0.c`
///
/// # Arguments
/// * `actor` - actor with the `+0x135C` record id.
///
/// # Returns
/// The resolved record, or `0` when the lookup fails.
///
/// # Side effects
/// On success runs `fn_806b3bb0(actor, record)`.
///
/// # Safety
/// `0x806B3B50` and the record table must be live.
///
/// # Confidence
/// high - the lookup, the null guard and the follow-up call are literal.
pub unsafe fn fn_806b3be0(actor: usize) -> usize {
    let record = crate::platform::in_frame(crate::platform::rel(0x806B_3B50u32), || fn_806b3b50(platform::read_u8(actor + 0x135C) as u32));
    if record != 0 {
        fn_806b3bb0(actor, record);
    }
    record
}

/// Returns the four-bit mask of occupied seats.
///
/// Walks the three 96-byte buckets at `this+0x3F0`, `+0x450` and `+0x4B0` (limit
/// `this+0x510`); each bucket's `+0x10` list links through `+0xC` and stores the
/// element at `+4`. For state-1 elements the id from virtual `+0x6C` and, if
/// present, the id of the linked actor at `0x8012DBE0` are OR-ed in; state-2
/// elements contribute only their own id. Ids outside `0..3` are ignored.
///
/// # Original
/// - Ghidra: `FUN_806b39b0` at `0x806B39B0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b39b0_FUN_806b39b0.c`
///
/// # Arguments
/// * `this` - actor owning the three buckets.
///
/// # Returns
/// The occupied-seat mask (`bit n` set for player id `n`).
///
/// # Side effects
/// Three list walks and up to six virtual `+0x6C` probes.
///
/// # Safety
/// `this` must be live and every element's `+0x60` must hold a valid vtable.
///
/// # Confidence
/// high - the three buckets, both state tests and the mask shift are literal;
/// the virtual slot is the same player-id getter used by the actor family.
pub unsafe fn fn_806b39b0(this: usize) -> u32 {
    let mut mask = 0u32;
    let mut bucket = this + 0x3F0;
    while bucket < this + 0x510 {
        let mut node = platform::read_u32(bucket + 0x10) as usize;
        while node != 0 {
            let element = platform::read_u32(node + 4) as usize;
            let state = platform::read_u8(element + 0x38C);
            if state == 1 {
                let vtable = platform::read_u32(element + DBase::OFFSET_VPTR) as usize;
                let method = platform::read_u32(vtable + 0x6C) as usize;
                let id_ptr = abi_call1!(method, element) as usize;
                let id = platform::read_u8(id_ptr) as i8 as i32;
                if (id as u32) < 4 {
                    mask |= 1u32 << id;
                    let linked = abi_call1!(0x8012_DBE0, element) as usize;
                    if linked != 0 {
                        let vtable = platform::read_u32(linked + 0x60) as usize;
                        let method = platform::read_u32(vtable + 0x6C) as usize;
                        let id_ptr = abi_call1!(method, linked) as usize;
                        let id = platform::read_u8(id_ptr) as i8 as i32;
                        if (id as u32) < 4 {
                            mask |= 1u32 << id;
                        }
                    }
                }
            } else if state == 2 {
                let vtable = platform::read_u32(element + DBase::OFFSET_VPTR) as usize;
                let method = platform::read_u32(vtable + 0x6C) as usize;
                let id_ptr = abi_call1!(method, element) as usize;
                let id = platform::read_u8(id_ptr) as i8 as i32;
                if (id as u32) < 4 {
                    mask |= 1u32 << id;
                }
            }
            node = platform::read_u32(node + 0xC) as usize;
        }
        bucket += 0x60;
    }
    mask
}

// ---------------------------------------------------------------------------
// Wave 136: class-B hand-off bodies (0x80600990..0x806FF3F0)
// ---------------------------------------------------------------------------

/// Copies a scaled two-float payload into a staged render buffer.
///
/// Prepares the 32-byte scratch region at `this+0x3D4`, copies two floats plus
/// the `+0x524`/`+0x3D4` addresses through `0x800BC950`, then releases the
/// scratch region.
///
/// # Original
/// - Ghidra: `FUN_806b3ac0` at `0x806B3AC0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3ac0_FUN_806b3ac0.c`
///
/// # Arguments
/// * `this` - object: scratch region `+0x3D4` and payload `+0x524`.
/// * `arg` - fifth argument of the copy helper.
/// * `a`, `b` - the two floats travelling in `f1`/`f2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three external calls; the middle one performs the copy.
///
/// # Safety
/// `this` must be a live object and the scratch region must be writable.
///
/// # Confidence
/// medium - the three calls and every register are decoded; the argument
/// mapping is taken from the raw stream because Ghidra's `undefined8` model of
/// the parameter pair splits it in the wrong place. The meaning of
/// `0x800690C0`'s third word (the `0x80377C48` cell) is unknown.
pub unsafe fn fn_806b3ac0(this: usize, arg: usize, a: f32, b: f32) {
    // unknown: 0x800690C0(dst, -1, *(0x80377C48), 0, 0x20) sets up the scratch
    // buffer at this+0x3D4.
    abi_call5!(
        0x8006_90C0,
        this + 0x3D4,
        0xFFFF_FFFF,
        ptr_at(0x8037_7C48),
        0,
        0x20
    );
    // unknown: 0x800BC950(f1, f2, this+0x524, this+0x3D4, arg) copies the
    // two-float payload.
    call_f32x2_u32x3(
        0x800B_C950,
        a,
        b,
        (this + 0x524) as u32,
        (this + 0x3D4) as u32,
        arg as u32,
    );
    // unknown: 0x800690E0(this+0x3D4) releases the scratch buffer.
    abi_call1!(0x8006_90E0, this + 0x3D4);
}

// ---------------------------------------------------------------------------
// Wave 140: the last class-C `qr3` specifications and the `0x8062` bucket
// ---------------------------------------------------------------------------

/// Writes the two rotated rail endpoints of a gate/door-like base object.
///
/// Copies the object's stored radius into `+0x444`, records the caller's
/// position and 1/65536-turn angle, then writes the two `0x2000`-offset angle
/// halfwords and the four XZ endpoint floats, rotated about the caller's
/// position by `angle`.
///
/// # Original
/// - Ghidra: `FUN_806b3770` at `0x806B3770` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b3770_FUN_806b3770.c`
///
/// # Arguments
/// * `this` - object with valid `+0x134C`, `+0x1350` and `+0x430..+0x500`.
/// * `pos` - two readable `f32` (x, z).
/// * `angle` - 1/65536-turn angle; the body converts it to 1/256-turn units.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine object stores and two trig calls (`0x80237C40` cosine, `0x80237BD0`
/// sine). The four `stfs` to `r1+0x10..0x1C` happen after the register restores,
/// inside the frame being destroyed; they are compiler spill and are omitted.
///
/// # Safety
/// `this` must be writable over `+0x430..+0x500`; `pos` must hold two floats.
///
/// # Confidence
/// high - the raw stream is fully decoded; the only callees are sin/cos and the
/// `qr3` load is `u16` (GQR3 = 0x00050005).
pub unsafe fn fn_806b3770(this: usize, pos: *const f32, angle: i16) {
    // observed: `lfs` pair at entry; the position is re-read after the trig
    // calls, so both reads are kept.
    let input_x = platform::read_f32(pos as usize);
    let input_z = platform::read_f32(pos as usize + 4);

    // observed: a plain `f32` copy, not a pointer store.
    platform::write_f32(this + 0x444, platform::read_f32(this + 0x134C));
    platform::write_f32(this + 0x43C, input_x);
    platform::write_f32(this + 0x440, input_z);
    platform::write_u16(this + 0x430, angle as u16);

    // observed: the halfword is staged at r1+0x0A and read through `qr3`
    // (GQR3 = 0x00050005: type 5 = u16, scale 0).
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_AA34));
    let radians = (angle as u16) as f32 * inverse256;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);

    let width = platform::read_f32(this + 0x1350);
    let radius = platform::read_f32(this + 0x134C);

    platform::write_u16(this + 0x490, (angle as u16).wrapping_sub(0x2000));
    platform::write_u16(this + 0x4F0, (angle as u16).wrapping_add(0x2000));

    let x = platform::read_f32(pos as usize);
    let z = platform::read_f32(pos as usize + 4);
    // observed: `fneg` on the width word, then the four `fmuls`/`fadds` pairs.
    platform::write_f32(this + 0x49C, x + (width * cosine - radius * sine));
    platform::write_f32(this + 0x4A0, z + (width * sine + radius * cosine));
    platform::write_f32(this + 0x4FC, x + (-width * cosine - radius * sine));
    platform::write_f32(this + 0x500, z + (-width * sine + radius * cosine));
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806b46f0` at `0x806B46F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b46f0_FUN_806b46f0.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - byte-for-byte the same word sequence as [`fn_806b1380`]; the `bl`
/// displacements resolve to `0x8015_F800` and `0x802B_9280`.
pub unsafe fn fn_806b46f0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b4810` at `0x806B4810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4810_FUN_806b4810.c`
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
/// - Ghidra: `FUN_806b4810` at `0x806B4810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4810_FUN_806b4810.c`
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
pub unsafe fn fn_806b4810(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b4840` at `0x806B4840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4840_FUN_806b4840.c`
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
/// - Ghidra: `FUN_806b4840` at `0x806B4840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4840_FUN_806b4840.c`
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
pub unsafe fn fn_806b4840(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
