//! Range lane `0x80040000..0x80080000`: promoted bodies plus Phase 1.5 staging.
//!
//! The promotion passes emptied this file, and its ledger rows point at the
//! semantic modules below. Phase 1.5 now appends untabled `main.dol` starts (no
//! `functions.tsv` row) as staging bodies; each carries
//! `# Original (untabled)` and moves to a semantic module once its subsystem is
//! understood.
//!
//! # Promoted, by destination
//!
//! | Address | Function | New home |
//! |---|---|---|
//! | `0x80040540` | `fn_80040540` | [`crate::runtime::cpp`] |
//! | `0x800405A0` | `fn_800405a0` | [`crate::runtime::cpp`] |
//! | `0x80040720` | `fn_80040720` | [`crate::runtime::cpp`] |
//! | `0x80040800` | `fn_80040800` | [`crate::runtime::cpp`] |
//! | `0x800408C0` | `fn_800408c0` | [`crate::runtime::cpp`] |
//! | `0x800483F0` | `fn_800483f0` | [`crate::runtime::cpp`] (appended) |
//! | `0x80048C40` | `fn_80048c40` | [`crate::game::player`] |
//! | `0x8004B160` | `fn_8004b160` | [`crate::game::player`] |
//! | `0x8004B1A0` | `fn_8004b1a0` | [`crate::game::player`] |
//! | `0x8004B1C0` | `fn_8004b1c0` | [`crate::game::player`] |
//! | `0x8004B520` | `fn_8004b520` | [`crate::game::player`] |
//! | `0x8004BF00` | `fn_8004bf00` | [`crate::game::player`] |
//! | `0x8004BF80` | `fn_8004bf80` | [`crate::game::player`] |
//! | `0x8004CD20` | `fn_8004cd20` | [`crate::game::player`] |
//! | `0x8004DE30` | `fn_8004de30` | [`crate::runtime::cpp`] (appended) |
//! | `0x80041C00` | `fn_80041c00` | [`crate::game::actors::dokan`] |
//! | `0x80041D40` | `fn_80041d40` | [`crate::game::actors::dokan`] |
//! | `0x80042350` | `fn_80042350` | [`crate::game::actors::dokan`] |
//! | `0x80042970` | `fn_80042970` | [`crate::game::actors::dokan`] |
//! | `0x80042A70` | `fn_80042a70` | [`crate::game::actors::dokan`] |
//!
//! # Why the file is empty
//!
//! A range module is extraction staging, not a subsystem (see
//! `docs/ORGANIZATION.md`). Once every sampled function is understood, nothing
//! is left to stage. The ledger rows point at the destinations, and
//! `docs/COVERAGE_r80040_80080.md` keeps the inventory, the clustering and the
//! reading order for the rest of the range.
//!
//! # Range inventory
//!
//! `functions.tsv` lists 1,015 entries in this range; 874 are at least 16 bytes
//! and 141 are shorter. This lane sampled 20 entries for clear evidence rather
//! than address contiguity: all 20 are promoted (19 `translated`, 1 `partial`),
//! none remain staged. The other 854 eligible entries are unclassified; the
//! coverage doc lists the best next reads.
//!
//! # Where to read next
//!
//! * [`crate::game::player`] - the gameplay player's pose/state predicates and
//!   the two effect spawns, beside the sound library's sequence player.
//! * [`crate::runtime::cpp`] - destructor/vtable plumbing and the two generic
//!   byte-field helpers.
//! * [`crate::game::actors::dokan`] - the `obj_dokan` pipe actor.

// ---------------------------------------------------------------------------
// Phase 1.5 staging: untabled `main.dol` starts (no `functions.tsv` row).
//
// These bodies come from `work/phase15/slices/s03.tsv`. Every entry address is
// 4-byte aligned, starts with a standard `stwu r1` prologue and is immediately
// preceded by a zero word, so each is a real function start rather than an
// interior label or a jump-table arm. Extents were measured by walking the
// listing to its own `bclr 20,0`.
// ---------------------------------------------------------------------------

use crate::platform::{
    self, read_f32, read_u32, write_f32, write_u8, write_u16, write_u32,
};

/// Destroys a `0x42C`-embedded sub-object, then the `+0x3D0` sub-object, and
/// optionally frees the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041400`.
/// - Address: `0x80041400`, extent `0xA0` bytes (end `0x800414A0`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80306A28` (word at `0x80306A68`), role unknown.
/// - Observed: `stwu r1,-0x20`; `mflr`; null test on `r3`; saves `r29/r30/r31`;
///   `r30 = r4`, `r29 = r3`; `addic. r31,r3,0x42C` guards the member teardown;
///   stores `0x80329958` at `r31`; `bl 0x8016D4B0(r31)`; a second `r31 != 0`
///   test guards `bl 0x802D7B20(r31,0)`; `bl 0x80069060(r29+0x3D0,-1)`;
///   `bl 0x800671B0(r29,0)`; `free_it > 0` guards `bl 0x80162920(r29)`; returns
///   `r29`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the member destructor, installs its vtable, tears down the `+0x3D0`
/// child and may free the whole object.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x42C` and `+0x3D0` members
/// were constructed.
///
/// # Confidence
/// medium - the null guard, vtable store, member offsets and all four calls are
/// literal; the member roles come from the destructor shape only.
pub unsafe fn fn_80041400(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        let member = t + 0x42C;
        if member != 0 {
            write_u32(member, 0x8032_9958);
            platform::call1(0x8016_D4B0, member as u32);
            if member != 0 {
                platform::call2(0x802D_7B20, member as u32, 0);
            }
        }
        platform::call2(0x8006_9060, (t + 0x3D0) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Destroys one object through the base destructor and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041860`.
/// - Address: `0x80041860`, extent `0x58` bytes (end `0x800418B8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80306CB4` (word at `0x80306CB4`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8015F800(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard; `bl 0x802B9280(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` destructor and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn fn_80041860(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Walks up to five `+0x30` links while each child's virtual `+0x0C` test
/// returns zero, then finishes through `0x80041A00` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041920`.
/// - Address: `0x80041920`, extent `0xDC` bytes (end `0x800419FC`), ending at the `bclr 20,0`.
/// - Table: slot `7` of `0x80306C80` (word at `0x80306C9C`), role unknown.
/// - Observed: five repetitions of `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0xC(r12)` / `bcctr 20,0`; each non-zero result branches to the
///   epilogue with the parent in `r31`, each zero result advances `r31`; after
///   the fifth zero the code loads the next child, calls `0x80041A00(child)`
///   and replaces `r31`; the epilogue calls `0x8015F930(r31)` and returns its
///   result.
///
/// # Arguments
/// - `this`: head of the linked chain (`r3`). Each node stores its next node at
///   `+0x30` and a vtable at `+0`.
///
/// # Returns
/// The word at `+0x08` of the node that `0x8015F930` receives (`0x8015F930`
/// itself is `lwz r3,0x8(r3); blr`).
///
/// # Side effects
/// Up to six virtual calls through slot `+0x0C`, one `0x80041A00` call and one
/// `0x8015F930` call.
///
/// # Safety
/// Every node reached must be live and every `+0x30` child must expose a
/// readable vtable with a callable `+0x0C` slot.
///
/// # Confidence
/// medium - the depth of five, the `+0x30` link, the `+0x0C` virtual slot and
/// the two tail helpers are literal; the meaning of the per-node test is
/// inferred from the chain shape (`0x80041A00` repeats the same probe).
pub unsafe fn fn_80041920(this: u32) -> u32 {
    let mut node = this as usize;
    let mut probe = 0;
    while probe < 5 {
        let child = read_u32(node + 0x30) as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, node as u32);
        }
        node = child;
        probe += 1;
    }
    let child = read_u32(node + 0x30) as usize;
    let tail = platform::call1(0x8004_1A00, child as u32) as usize;
    platform::call1(0x8015_F930, tail as u32)
}

/// Forwards `(a, b)` to the `0x802DCBFC` dispatcher, with `a` also used as the
/// descriptor carrier and `a + 0x0C` as the descriptor offset.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80041B70`.
/// - Address: `0x80041B70`, extent `0x30` bytes (end `0x80041BA0`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80306C80` (word at `0x80306CA0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`, `r3 = r4`,
///   `r12 = r5 + 0x0C`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop); epilogue returns
///   the callee's `r3`.
///
/// # Arguments
/// - `a`: interface object (`r3`); its `+0x0C` descriptor is dispatched.
/// - `b`: receiver (`r4`), also left in `r4` for the selected method.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// `a` must expose a live interface descriptor at `+0x0C`, and `b` the vtable
/// the dispatcher walks.
///
/// # Confidence
/// high - the argument shuffle, `+0x0C` offset and dispatcher address are
/// literal; the dispatcher's register contract is documented on
/// [`crate::game::bases::interface_call_thunk`].
pub unsafe fn fn_80041b70(a: u32, b: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x0C)
}

/// Destroys one object through `0x800671B0` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80042EC0`.
/// - Address: `0x80042EC0`, extent `0x58` bytes (end `0x80042F18`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80307070` (word at `0x803070B0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x800671B0(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard;
///   `bl 0x80162920(r30)`; epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800671B0(this,0)` and possibly `0x80162920(this)`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800671B0`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn fn_80042ec0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Forwards `(a, b)` to the `0x802DCBFC` dispatcher at descriptor offset
/// `a + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80043740`.
/// - Address: `0x80043740`, extent `0x30` bytes (end `0x80043770`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x8030735C` (word at `0x8030737C`), role unknown.
/// - Observed: the same twelve-instruction body as [`fn_80041b70`]: `r5 = r3`,
///   `r3 = r4`, `r12 = r5 + 0x0C`, `bl 0x802DCBFC`, return the callee's `r3`.
///
/// # Arguments
/// - `a`: interface object (`r3`), descriptor at `+0x0C`.
/// - `b`: receiver (`r4`), forwarded unchanged.
///
/// # Returns
/// The selected method's `r3`.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// Same contract as [`fn_80041b70`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`fn_80041b70`].
pub unsafe fn fn_80043740(a: u32, b: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x0C)
}

/// Destroys one object through `0x800DAE00` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044400`.
/// - Address: `0x80044400`, extent `0x58` bytes (end `0x80044458`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80318E48` (word at `0x80318E48`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x800DAE00(r30,0)`; `cmpwi r31,0` + `bc 4,1` guard;
///   `bl 0x802B9280(r30)`; epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800DAE00(this,0)` and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800DAE00`.
///
/// # Confidence
/// high - the null gate, both calls and the `free_it > 0` test are literal.
pub unsafe fn fn_80044400(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x800D_AE00, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Initialises a `0x44E`-sized object: runs two base constructors, then stamps
/// the `+0x3F8` self pointer, the `+0x3FC` float default and the `+0x400` byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044760`.
/// - Address: `0x80044760`, extent `0x58` bytes (end `0x800447B8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803074B0` (word at `0x803074B0`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x80044460(r31)`;
///   `sth 0x4000` to `+0x44E`; `bl 0x80044550(r31)`;
///   `lfs f0, r2-0x789C`; `stw r31+0x404` at `+0x3F8`; `stfs f0` at `+0x3FC`;
///   `stb 9` at `+0x400`; `li r3,1`; `blr`.
///
/// # Arguments
/// - `this`: object base (`r3`), already allocated.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the `+0x3F8..+0x401` initialisation block and calls both base
/// constructors.
///
/// # Safety
/// `this` must be writable for at least `0x44E` bytes and accepted by both
/// constructors.
///
/// # Confidence
/// high - every store, offset and the single `r2` float load are literal.
pub unsafe fn fn_80044760(this: u32) -> u32 {
    let t = this as usize;
    platform::call1(0x8004_4460, this);
    write_u16(t + 0x44E, 0x4000);
    platform::call1(0x8004_4550, this);
    let default = read_f32(crate::boot::entry::SDA2_BASE - 0x789C);
    write_u32(t + 0x3F8, (t + 0x404) as u32);
    write_f32(t + 0x3FC, default);
    write_u8(t + 0x400, 9);
    1
}

/// Calls `0x8016A5D0`, and when its result differs from `+0x3BC`, invokes the
/// `+0x3C8` sub-object's virtual `+0x10` method; always returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044850`.
/// - Address: `0x80044850`, extent `0x50` bytes (end `0x800448A0`), ending at the `bclr 20,0`.
/// - Table: slot `3` of `0x803074B0` (word at `0x803074BC`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x8016A5D0` (the callee
///   only reads `r13-0x5298` and returns it); `lwz r0,0x3BC(r31)`;
///   `cmpl cr0,r0,r3`; `beq` the virtual call; otherwise
///   `lwz r12,0x3C8(r31)`, `lwz r12,0x10(r12)`, `bcctr` with `r3 = r31+0x3C8`;
///   `li r3,1`; epilogue.
///
/// # Arguments
/// - `this`: object base (`r3`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One call to `0x8016A5D0` and possibly one virtual call through `+0x3C8`.
///
/// # Safety
/// `this` must be readable through `+0x3C8`, and the `+0x3C8` sub-object's
/// vtable must expose a callable `+0x10` slot.
///
/// # Confidence
/// high - the comparison, the unconditional `1` return and both call sites are
/// literal.
pub unsafe fn fn_80044850(this: u32) -> u32 {
    let t = this as usize;
    let current = platform::call1(0x8016_A5D0, this);
    if read_u32(t + 0x3BC) != current {
        crate::game::bases::vmethod0(t + 0x3C8, 0x10);
    }
    1
}

/// Tears down the `+0x4E4` child and returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80045CD0`.
/// - Address: `0x80045CD0`, extent `0x28` bytes (end `0x80045CF8`), ending at the `bclr 20,0`.
/// - Table: slot `2` of `0x80307A7C` (word at `0x80307A84`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `addi r3,r3,0x4E4`; `bl 0x8007F950`;
///   `li r3,1`; epilogue.
///
/// # Arguments
/// - `this`: object base (`r3`); `0x8007F950` reads only `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Unlinks and destroys the `+0x4E4` child through `0x8007F950`.
///
/// # Safety
/// `this+0x4E4` must be a live child accepted by `0x8007F950`.
///
/// # Confidence
/// high - the single call, the `+0x4E4` bias and the `1` return are literal.
pub unsafe fn fn_80045cd0(this: u32) -> u32 {
    platform::call1(0x8007_F950, this + 0x4E4);
    1
}

/// Destroys the `+0x3E0` sub-object, then the base object, and optionally frees
/// the allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80046000`.
/// - Address: `0x80046000`, extent `0x70` bytes (end `0x80046070`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80307B50` (word at `0x80307B90`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8007F810(r30+0x3E0,-1)`; a repeated `r30 != 0` test guards
///   `bl 0x800671B0(r30,0)`; `free_it > 0` guards `bl 0x80162920(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the `+0x3E0` child and the base object; may free the allocation.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x3E0` child was constructed.
///
/// # Confidence
/// high - the offsets, the `-1` argument, the redundant null re-test and the
/// `free_it > 0` guard are literal.
pub unsafe fn fn_80046000(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call2(0x8007_F810, (t + 0x3E0) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8006_71B0, this, 0);
        }
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Destroys a six-element array at `+0x74`, runs the `0x80197380` destructor,
/// and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800465F0`.
/// - Address: `0x800465F0`, extent `0x80` bytes (end `0x80046670`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803089C8` (word at `0x803089C8`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; null test on `r3`; `r31 = r4`, `r30 = r3`;
///   three extra `beq` re-tests of the same `r3 == 0` compare (unreachable after
///   the first gate); `bl 0x802DCA98(r3+0x74, 0x80046490, 8, 6)`;
///   `bl 0x80197380(r30,0)`; `free_it > 0` guard; `bl 0x802B9280(r30)`;
///   epilogue returns `r30`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Destroys the six `0x08`-byte elements at `+0x74`, runs the cue destructor and
/// may free the object.
///
/// # Safety
/// A non-null `this` must be a live object with a six-element array at `+0x74`
/// built by `0x80046490`.
///
/// # Confidence
/// high - the array helper, element dtor, count/stride pair, destructor and
/// free guard are literal; the three repeated `beq`s are noted as dead.
pub unsafe fn fn_800465f0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call4(0x802D_CA98, (t + 0x74) as u32, 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Stores `other` in the free slot at `+0x0C` after the `+0x0C` virtual test
/// succeeds, returning the slot address; otherwise returns zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80059120`.
/// - Address: `0x80059120`, extent `0x60` bytes (end `0x80059180`), ending at the `bclr 20,0`.
/// - Table: slot `1` of `0x80308988` (word at `0x8030898C`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; `r3 = r31`;
///   `lwz r12,0(r31)` / `lwz r12,0xC(r12)` / `bcctr`; on a non-zero result
///   `li r3,0`, otherwise `stw r31,0xC(r30)` and `addi r3,r30,4`; epilogue.
///
/// # Arguments
/// - `this`: container (`r3`), writes its `+0x0C` slot.
/// - `other`: candidate object (`r4`), also the virtual-call receiver.
///
/// # Returns
/// `this + 4` on success, `0` when the virtual test is non-zero.
///
/// # Side effects
/// One virtual call and, on success, one store.
///
/// # Safety
/// `other` must expose a readable vtable with a callable `+0x0C` slot; `this`
/// must be writable at `+0x0C`.
///
/// # Confidence
/// high - the branch polarity, the `+0x0C` store and the two return values are
/// literal.
pub unsafe fn fn_80059120(this: u32, other: u32) -> u32 {
    let t = this as usize;
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        write_u32(t + 0x0C, other);
        (t + 4) as u32
    } else {
        0
    }
}

/// Destroys one object through `0x8015F800` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8005B090`.
/// - Address: `0x8005B090`, extent `0x58` bytes (end `0x8005B0E8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x803095DC` (word at `0x803095DC`), role unknown.
/// - Observed: instruction-for-instruction [`fn_80041860`]: null gate on `r3`,
///   `bl 0x8015F800(r30,0)`, `free_it > 0` guard and `bl 0x802B9280(r30)`.
///
/// # Arguments
/// - `this`: object base, or zero (`r3`).
/// - `free_it`: positive to release the object through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` destructor and possibly the shared deallocator.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8015F800`.
///
/// # Confidence
/// high - the body matches [`fn_80041860`] word for word.
pub unsafe fn fn_8005b090(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys one object through `0x800671B0` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061B00`.
/// - Address: `0x80061B00`, extent `0x58` bytes (end `0x80061B58`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80309760` (word at `0x803097A0`), role unknown.
/// - Observed: instruction-for-instruction [`fn_80042ec0`]: null gate on `r3`,
///   `bl 0x800671B0(r30,0)`, `free_it > 0` guard and `bl 0x80162920(r30)`.
///
/// # Arguments
/// - `this`: object base, or zero (`r3`).
/// - `free_it`: positive to release the object through `0x80162920` (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x800671B0(this,0)` and possibly `0x80162920(this)`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800671B0`.
///
/// # Confidence
/// high - the body matches [`fn_80042ec0`] word for word.
pub unsafe fn fn_80061b00(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8006_71B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Phase 1.5 staging, slice s04: untabled `main.dol` starts (no tsv row).
//
// Every entry address below is 4-byte aligned, opens with a standard `stwu r1`
// prologue and is immediately preceded by a zero word; extents were measured
// by walking the listing to its own terminal `bclr 20,0` / tail `bcctr`.
// ---------------------------------------------------------------------------

/// Advances every record of the array at `+0x3DC` through `0x8007FDA0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062920`.
/// - Address: `0x80062920`, extent `0x54` bytes (end `0x80062974`), ending at the `bclr 20,0`.
/// - Table: slot `6` of `0x80309A1C` (word at `0x80309A34`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `lwz r0,0x3D8(r3)`;
///   `cmpi cr0,r0,0`; `beq` the whole walk when the count is non-zero;
///   `r31 = *(r3+0x3DC)`, `r30 = *(r3+0x3E0)`; `bl 0x8007FDA0(r31)`;
///   `r31 += 0xE4`; `cmpl r31,r30`; `blt` the loop; epilogue with no explicit
///   `r3` assignment.
///
/// # Arguments
/// * `this` - object base (`r3`); `+0x3D8` is the skip word and
///   `+0x3DC..+0x3E0` the record array bounds.
///
/// # Returns
/// None observed; the original leaves `r3` as whatever the last loop call
/// returned.
///
/// # Side effects
/// Calls `0x8007FDA0` once per `0xE4`-byte record.
///
/// # Safety
/// A zero `+0x3D8` word requires `+0x3DC`/`+0x3E0` to bound a live array of
/// `0xE4`-byte records accepted by `0x8007FDA0`.
///
/// # Confidence
/// medium - the guard polarity, bounds, stride and call are literal; the
/// record role is inferred from the stride and the callee.
pub unsafe fn fn_80062920(this: u32) {
    let t = this as usize;
    if read_u32(t + 0x3D8) == 0 {
        let mut record = read_u32(t + 0x3DC) as usize;
        let end = read_u32(t + 0x3E0) as usize;
        while record < end {
            platform::call1(0x8007_FDA0, record as u32);
            record += 0xE4;
        }
    }
}

/// Tail-dispatches through virtual slot `+0x0C` of the object at `+0x30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062C20`.
/// - Address: `0x80062C20`, extent `0x28` bytes (end `0x80062C48`), ending at the tail `bcctr 20,0`.
/// - Table: slot `7` of `0x80309BD8` (word at `0x80309BF4`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; saves `r31`; `r31 = r3`;
///   `r3 = *(r3+0x30)`; `r12 = *r3`; `r12 = *(r12+0x0C)`; `mtctr r12`;
///   `bcctr 20,0`. There is no epilogue: `r4` and the following argument
///   registers pass through untouched.
///
/// # Arguments
/// * `this` - outer object (`r3`); its `+0x30` child is the receiver.
/// * `arg` - forwarded unchanged in `r4`.
///
/// # Returns
/// The selected method's `r3`, returned directly by the tail branch.
///
/// # Side effects
/// Whatever virtual slot `+0x0C` of the child does.
///
/// # Safety
/// `this+0x30` must hold a live child whose vtable exposes a callable `+0x0C`
/// slot accepting the forwarded word.
///
/// # Confidence
/// medium - the child bias, slot and tail branch are literal; only the
/// forwarded `r4` argument shape is inferred.
pub unsafe fn fn_80062c20(this: u32, arg: u32) -> u32 {
    let child = read_u32(this as usize + 0x30) as usize;
    let vtable = read_u32(child) as usize;
    let entry = read_u32(vtable + 0x0C) as usize;
    platform::call2(entry, child as u32, arg)
}

/// Forwards a two-word call to the `0x802DCBFC` dispatcher at `first + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062E70`.
/// - Address: `0x80062E70`, extent `0x30` bytes (end `0x80062EA0`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80309BD8` (word at `0x80309BF8`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3`; `r3 = r4`;
///   `r12 = r5 + 0x0C`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop); epilogue.
///   `r4` still holds `second`, so the selected method receives it twice.
///
/// # Arguments
/// * `first` - interface object (`r3`); its `+0x0C` descriptor selects the method.
/// * `second` - receiver in `r3`/`r4`, also passed as the second method word.
///
/// # Returns
/// The dispatcher's `r3` is left in place; no explicit return is observed.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// `first+0x0C` must be a live descriptor and `second` must be the object the
/// selected method expects.
///
/// # Confidence
/// high - every register move, the `+0x0C` offset and the dispatcher address
/// are literal, matching the documented `interface_call3` thunk shape.
pub unsafe fn fn_80062e70(first: u32, second: u32) {
    let _ = crate::game::bases::interface_call3::<u32>(
        first as usize,
        second,
        0x0C,
        second,
        first,
    );
}

/// Releases the 32 part models and two model records when the stream word is
/// stale, then returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063630`.
/// - Address: `0x80063630`, extent `0xA8` bytes (end `0x800636D8`), ending at the `bclr 20,0`.
/// - Table: slot `3` of `0x80309CB0` (word at `0x80309CBC`), role unknown.
/// - Observed: `stwu r1,-0x20`; `bl 0x8007F950(this+0x558)`; `bl 0x8016A5D0`
///   with the previous `r3` still live; `cmpl` the result against `+0x3A8`;
///   when different, a 32-iteration loop over `+0x3C0` (stride `0xC`) calls
///   each record's `+0x10` virtual slot, then the same slot on `+0x3B4` and
///   `+0x540`; `li r3,1`; epilogue.
///
/// # Arguments
/// * `this` - object base (`r3`); `+0x558` linked node, `+0x3A8` stream word,
///   `+0x3C0` part array, `+0x3B4`/`+0x540` model records.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One `0x8007F950` unlink, one stream query and up to 34 virtual releases.
///
/// # Safety
/// `this` must be live with valid vtables on every part and model record.
///
/// # Confidence
/// high - the comparison, count, stride and all call sites are literal.
pub unsafe fn fn_80063630(this: u32) -> u32 {
    let t = this as usize;
    let unlinked = platform::call1(0x8007_F950, (t + 0x558) as u32);
    let stream = platform::call1(0x8016_A5D0, unlinked);
    if read_u32(t + 0x3A8) != stream {
        let mut part = t + 0x3C0;
        let mut index = 0;
        while index < 32 {
            let vtable = read_u32(part) as usize;
            let release = read_u32(vtable + 0x10) as usize;
            platform::call1(release, part as u32);
            part += 0x0C;
            index += 1;
        }
        for model in [t + 0x3B4, t + 0x540] {
            let vtable = read_u32(model) as usize;
            let release = read_u32(vtable + 0x10) as usize;
            platform::call1(release, model as u32);
        }
    }
    1
}

/// Tears down the `+0x558` node, the `+0x540`/`+0x3B4` models, the `+0x3C0`
/// part array and the `+0x394` context, then optionally releases the base.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063770`.
/// - Address: `0x80063770`, extent `0xA4` bytes (end `0x80063814`), ending at the `bclr 20,0`.
/// - Table: slot `16` of `0x80309CB0` (word at `0x80309CF0`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `r31 = r4`, `r30 = r3`;
///   `bl 0x8007F810(+0x558,-1)`; `bl 0x8016A340(+0x540,-1)`;
///   `bl 0x802DCA98(+0x3C0,0x8016A340,0xC,0x20)`; `bl 0x8016A340(+0x3B4,-1)`;
///   `bl 0x80069060(+0x394,-1)`; `bl 0x800642B0(this,0)`;
///   `free_it > 0` guards `bl 0x80162920(this)`; epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to run the `0x80162920` base release (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases four members, runs the array destructor and may release the base.
///
/// # Safety
/// A non-null `this` must be a live object with the listed members constructed.
///
/// # Confidence
/// high - every offset, element destructor, count and stride is literal.
pub unsafe fn fn_80063770(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        platform::call2(0x8007_F810, (t + 0x558) as u32, 0xFFFF_FFFF);
        platform::call2(0x8016_A340, (t + 0x540) as u32, 0xFFFF_FFFF);
        platform::call4(0x802D_CA98, (t + 0x3C0) as u32, 0x8016_A340, 12, 32);
        platform::call2(0x8016_A340, (t + 0x3B4) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_9060, (t + 0x394) as u32, 0xFFFF_FFFF);
        platform::call2(0x8006_42B0, this, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Reports whether `0x80064540` succeeds and the `+0x3D0` word is non-zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063B60`.
/// - Address: `0x80063B60`, extent `0x4C` bytes (end `0x80063BAC`), ending at the `bclr 20,0`.
/// - Table: slot `10` of `0x80307B50` (word at `0x80307B78`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x80064540`;
///   `beq` the zero return; otherwise `lwz r3,0x3D0(r31)`, `neg r0,r3`,
///   `or r0,r0,r3`, `rlwinm r3,r0,1,31,31`, which is non-zero exactly when
///   the word is non-zero; epilogue.
///
/// # Arguments
/// * `this` - object base (`r3`).
///
/// # Returns
/// `1` when the callee answers non-zero and `+0x3D0` is non-zero; otherwise
/// `0`.
///
/// # Side effects
/// One `0x80064540` call.
///
/// # Safety
/// `this` must be accepted by `0x80064540` and readable at `+0x3D0`.
///
/// # Confidence
/// high - the branch polarity and the `(-v | v) >> 31` idiom are literal.
pub unsafe fn fn_80063b60(this: u32) -> u32 {
    let t = this as usize;
    if platform::call1(0x8006_4540, this) == 0 {
        0
    } else {
        (read_u32(t + 0x3D0) != 0) as u32
    }
}

/// Forwards a two-word call to the `0x802DCBFC` dispatcher at `first + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063EF0`.
/// - Address: `0x80063EF0`, extent `0x30` bytes (end `0x80063F20`), ending at the `bclr 20,0`.
/// - Table: slot `8` of `0x80309F20` (word at `0x80309F40`), role unknown.
/// - Observed: the same twelve-instruction body as [`fn_80062e70`]:
///   `r5 = r3`, `r3 = r4`, `r12 = r5 + 0x0C`, `bl 0x802DCBFC`, nop, epilogue.
///
/// # Arguments
/// * `first` - interface object (`r3`), descriptor at `+0x0C`.
/// * `second` - receiver (`r4`), forwarded unchanged.
///
/// # Returns
/// The dispatcher's `r3` is left in place.
///
/// # Side effects
/// Whatever the selected interface method does.
///
/// # Safety
/// Same contract as [`fn_80062e70`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`fn_80062e70`].
pub unsafe fn fn_80063ef0(first: u32, second: u32) {
    let _ = crate::game::bases::interface_call3::<u32>(
        first as usize,
        second,
        0x0C,
        second,
        first,
    );
}

/// Frees the object when both it and the size selector are positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067060`.
/// - Address: `0x80067060`, extent `0x40` bytes (end `0x800670A0`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030EE00` (word at `0x8030EE00`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `cmpi cr0,r4,0` + `ble`
///   skip; `bl 0x802B9280`; epilogue returns `r31 = this`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Possibly one `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live allocation accepted by `0x802B9280`.
///
/// # Confidence
/// high - both guards and the free call are literal.
pub unsafe fn fn_80067060(this: u32, free_it: i32) -> u32 {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x58` and `+0x1C` sub-objects and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067320`.
/// - Address: `0x80067320`, extent `0x8C` bytes (end `0x800673AC`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x80311E80` (word at `0x80311E80`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; repeated `r3 == 0` tests
///   (dead after the first gate); `addic. r0,r3,0x40` then `addic. r3,r0,0x18`
///   guard `bl 0x8015F9F0(+0x58,0)`; `addic. r0,r30,4` then `addic. r3,r0,0x18`
///   guard `bl 0x8015F9F0(+0x1C,0)`; `free_it > 0` guards `bl 0x802B9280`;
///   epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Up to two sub-object destructor calls and one free.
///
/// # Safety
/// A non-null `this` must be live with initialized `+0x58` and `+0x1C` members.
///
/// # Confidence
/// high - the offsets, the two `0x8015F9F0` calls and the free guard are
/// literal; the repeated null tests are dead on the non-null path.
pub unsafe fn fn_80067320(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        if this != 0 {
            if t + 0x40 != 0 && t + 0x58 != 0 {
                platform::call2(0x8015_F9F0, (t + 0x58) as u32, 0);
            }
            if t + 4 != 0 && t + 0x1C != 0 {
                platform::call2(0x8015_F9F0, (t + 0x1C) as u32, 0);
            }
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `+0x30` release and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80067AE0`.
/// - Address: `0x80067AE0`, extent `0x58` bytes (end `0x80067B38`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030EF60` (word at `0x8030EF60`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `r31 = r4`, `r30 = r3`;
///   `li r4,0`; `bl 0x8015F800(r30,0)`; `free_it > 0` guards `bl 0x802B9280`;
///   epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x8015F800` destructor call and possibly one free.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800`.
///
/// # Confidence
/// high - both calls and the free guard are literal.
pub unsafe fn fn_80067ae0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the 14-element array at `+0x64`, runs `0x80197380`, and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80069AE0`.
/// - Address: `0x80069AE0`, extent `0x78` bytes (end `0x80069B58`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8032E008` (word at `0x8032E008`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; repeated `r3 == 0` test;
///   `bl 0x802DCA98(r3+0x64,0x80069A00,0x14,0x0E)`; `bl 0x80197380(r30,0)`
///   after `li r4,0`; `free_it > 0` guards `bl 0x802B9280`; epilogue returns
///   `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the array destructor over 14 `0x14`-byte elements, the `0x80197380`
/// destructor and possibly one free.
///
/// # Safety
/// A non-null `this` must be live with a 14-element array at `+0x64` built by
/// `0x80069A00`.
///
/// # Confidence
/// high - the element destructor, count/stride pair, destructor and free guard
/// are literal; the repeated null test is dead on the non-null path.
pub unsafe fn fn_80069ae0(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let t = this as usize;
        if this != 0 {
            platform::call4(0x802D_CA98, (t + 0x64) as u32, 0x8006_9A00, 20, 14);
            platform::call2(0x8019_7380, this, 0);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `0x80198BB0` release and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80069D70`.
/// - Address: `0x80069D70`, extent `0x58` bytes (end `0x80069DC8`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x8030F0C0` (word at `0x8030F0C0`), role unknown.
/// - Observed: `stwu r1,-0x10`; null gate on `r3`; `li r4,0`;
///   `bl 0x80198BB0(r30,0)`; `free_it > 0` guards `bl 0x802B9280`; epilogue
///   returns `r30`.
///
/// # Arguments
/// * `this` - object base, or zero (`r3`).
/// * `free_it` - positive to release the object (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x80198BB0` release and possibly one free.
///
/// # Safety
/// A non-null `this` must be accepted by `0x80198BB0`.
///
/// # Confidence
/// high - the release call, the explicit zero and the free guard are literal.
pub unsafe fn fn_80069d70(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8019_8BB0, this, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Orders two actors by the adjusted `+0x152C` value, greater first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007C950`.
/// - Address: `0x8007C950`, extent `0x64` bytes (end `0x8007C9B4`), ending at the `bclr 20,0`.
/// - Table: slot `0` of `0x802EF8B0` (word at `0x802EF8B0`), the four-entry
///   comparator table indexed by the selection byte in `fn_8007ca90`.
/// - Observed: `stwu r1,-0x20`; `r5 = r3`, `r31 = r4`; loads
///   `G_CAMERA_OWNER` (`r13-0x58B0`); calls `0x8007C7D0` twice with `r3` =
///   manager and `f1` = each actor's `+0x152C` float; `fmr f31` the first
///   result; `fcmpo f31,f1`; `mfcr r3`; `rlwinm r3,r3,2,31,31` extracts the
///   greater-than bit; epilogue.
///
/// # Arguments
/// * `a` - first actor (`r3`).
/// * `b` - second actor (`r4`).
///
/// # Returns
/// `1` when the adjusted `a+0x152C` value is greater than `b`'s; otherwise `0`.
///
/// # Side effects
/// Two `0x8007C7D0` depth adjustments.
///
/// # Safety
/// Both actors must be readable at `+0x152C` and the camera owner at
/// `G_CAMERA_OWNER` must be live for `0x8007C7D0`.
///
/// # Confidence
/// high - the two loads, the manager argument, the compare and the extracted
/// CR bit are literal.
pub unsafe fn fn_8007c950(a: u32, b: u32) -> u32 {
    let manager = read_u32(crate::game::stage::G_CAMERA_OWNER) as usize;
    let first = crate::game::stage::fn_8007c7d0(read_f32(a as usize + 0x152C), manager);
    let second = crate::game::stage::fn_8007c7d0(read_f32(b as usize + 0x152C), manager);
    (first > second) as u32
}

/// Orders two actors by the adjusted `+0x152C` value, lesser first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8007C9C0`.
/// - Address: `0x8007C9C0`, extent `0x64` bytes (end `0x8007CA24`), ending at the `bclr 20,0`.
/// - Table: slot `2` of `0x802EF8B0` (word at `0x802EF8B8`), the four-entry
///   comparator table indexed by the selection byte in `fn_8007ca90`.
/// - Observed: the same body as [`fn_8007c950`], except the final
///   `rlwinm r3,r3,1,31,31` extracts the less-than bit instead of the
///   greater-than bit.
///
/// # Arguments
/// * `a` - first actor (`r3`).
/// * `b` - second actor (`r4`).
///
/// # Returns
/// `1` when the adjusted `a+0x152C` value is less than `b`'s; otherwise `0`.
///
/// # Side effects
/// Two `0x8007C7D0` depth adjustments.
///
/// # Safety
/// Same contract as [`fn_8007c950`].
///
/// # Confidence
/// high - only the extracted CR bit differs from [`fn_8007c950`].
pub unsafe fn fn_8007c9c0(a: u32, b: u32) -> u32 {
    let manager = read_u32(crate::game::stage::G_CAMERA_OWNER) as usize;
    let first = crate::game::stage::fn_8007c7d0(read_f32(a as usize + 0x152C), manager);
    let second = crate::game::stage::fn_8007c7d0(read_f32(b as usize + 0x152C), manager);
    (first < second) as u32
}

// ---------------------------------------------------------------------------
// 0x800413D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800413D0`.
/// - Address: `0x800413D0`, extent `4` bytes, the single word `blr` at
///   `0x800413D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `78` of `0x80306A28` (word at `0x80306B5C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800413d0() {}

// ---------------------------------------------------------------------------
// 0x800413E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800413E0`.
/// - Address: `0x800413E0`, extent `4` bytes, the single word `blr` at
///   `0x800413E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `77` of `0x80306A28` (word at `0x80306B58`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800413e0() {}

// ---------------------------------------------------------------------------
// 0x800423C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800423C0`.
/// - Address: `0x800423C0`, extent `4` bytes, the single word `blr` at
///   `0x800423C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80306E38` (word at `0x80306E3C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800423c0() {}

// ---------------------------------------------------------------------------
// 0x800423D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800423D0`.
/// - Address: `0x800423D0`, extent `4` bytes, the single word `blr` at
///   `0x800423D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80306E38` (word at `0x80306E38`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800423d0() {}

// ---------------------------------------------------------------------------
// 0x80044AB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044AB0`.
/// - Address: `0x80044AB0`, extent `4` bytes, the single word `blr` at
///   `0x80044AB0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `166` of `0x80307588` (word at `0x8030781C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80044ab0() {}

// ---------------------------------------------------------------------------
// 0x80044B70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80044B70`.
/// - Address: `0x80044B70`, extent `4` bytes, the single word `blr` at
///   `0x80044B70`; the preceding word is zero and the following word is zero.
/// - Table: slot `165` of `0x80307588` (word at `0x80307818`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80044b70() {}

// ---------------------------------------------------------------------------
// 0x80061A60 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061A60`.
/// - Address: `0x80061A60`, extent `4` bytes, the single word `blr` at
///   `0x80061A60`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `1` of `0x80309868` (word at `0x80309868`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80061a60() {}

// ---------------------------------------------------------------------------
// 0x80061A70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061A70`.
/// - Address: `0x80061A70`, extent `4` bytes, the single word `blr` at
///   `0x80061A70`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309850` (word at `0x80309850`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80061a70() {}

// ---------------------------------------------------------------------------
// 0x80061AD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061AD0`.
/// - Address: `0x80061AD0`, extent `4` bytes, the single word `blr` at
///   `0x80061AD0`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `1` of `0x8030983C` (word at `0x8030983C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80061ad0() {}

// ---------------------------------------------------------------------------
// 0x80061AE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80061AE0`.
/// - Address: `0x80061AE0`, extent `4` bytes, the single word `blr` at
///   `0x80061AE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x8030983C` (word at `0x80309844`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80061ae0() {}

// ---------------------------------------------------------------------------
// 0x80062810 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062810`.
/// - Address: `0x80062810`, extent `4` bytes, the single word `blr` at
///   `0x80062810`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80309A1C` (word at `0x80309A20`) and a second
///   reference at `0x80309B28`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80062810() {}

// ---------------------------------------------------------------------------
// 0x80062820 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062820`.
/// - Address: `0x80062820`, extent `4` bytes, the single word `blr` at
///   `0x80062820`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x80309A1C` (word at `0x80309A24`) and a second
///   reference at `0x80309B2C`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80062820() {}

// ---------------------------------------------------------------------------
// 0x80062830 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062830`.
/// - Address: `0x80062830`, extent `4` bytes, the single word `blr` at
///   `0x80062830`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of `0x80309A1C` (word at `0x80309A2C`) and a second
///   reference at `0x80309B34`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80062830() {}

// ---------------------------------------------------------------------------
// 0x80062910 - empty leaf (two pointer tables)
// ---------------------------------------------------------------------------

/// Empty leaf named by two pointer tables; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80062910`.
/// - Address: `0x80062910`, extent `4` bytes, the single word `blr` at
///   `0x80062910`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of `0x80309A1C` (word at `0x80309A38`) and a second
///   reference at `0x80309B40`; role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, both pointer words name it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80062910() {}

// ---------------------------------------------------------------------------
// 0x80063070 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063070`.
/// - Address: `0x80063070`, extent `4` bytes, the single word `blr` at
///   `0x80063070`; the preceding word is another `blr` (the neighbouring
///   body's terminator) and the following word is zero.
/// - Table: slot `3` of `0x80309D84` (word at `0x80309D8C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063070() {}

// ---------------------------------------------------------------------------
// 0x80063080 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063080`.
/// - Address: `0x80063080`, extent `4` bytes, the single word `blr` at
///   `0x80063080`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309D84` (word at `0x80309D84`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063080() {}

// ---------------------------------------------------------------------------
// 0x80063620 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063620`.
/// - Address: `0x80063620`, extent `4` bytes, the single word `blr` at
///   `0x80063620`; the preceding word is zero and the following word is zero.
/// - Table: slot `13` of `0x80309CB0` (word at `0x80309CE0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063620() {}

// ---------------------------------------------------------------------------
// 0x80063740 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063740`.
/// - Address: `0x80063740`, extent `4` bytes, the single word `blr` at
///   `0x80063740`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309D94` (word at `0x80309D94`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063740() {}

// ---------------------------------------------------------------------------
// 0x80063750 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063750`.
/// - Address: `0x80063750`, extent `4` bytes, the single word `blr` at
///   `0x80063750`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of `0x80309D94` (word at `0x80309D98`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063750() {}

// ---------------------------------------------------------------------------
// 0x80063760 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063760`.
/// - Address: `0x80063760`, extent `4` bytes, the single word `blr` at
///   `0x80063760`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of `0x80309D94` (word at `0x80309D9C`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063760() {}

// ---------------------------------------------------------------------------
// 0x80063BC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BC0`.
/// - Address: `0x80063BC0`, extent `4` bytes, the single word `blr` at
///   `0x80063BC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `56` of `0x80309DA8` (word at `0x80309E84`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063bc0() {}

// ---------------------------------------------------------------------------
// 0x80063BD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BD0`.
/// - Address: `0x80063BD0`, extent `4` bytes, the single word `blr` at
///   `0x80063BD0`; the preceding word is zero and the following word is zero.
/// - Table: slot `57` of `0x80309DA8` (word at `0x80309E88`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063bd0() {}

// ---------------------------------------------------------------------------
// 0x80063BE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BE0`.
/// - Address: `0x80063BE0`, extent `4` bytes, the single word `blr` at
///   `0x80063BE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309EAC` (word at `0x80309EAC`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063be0() {}

// ---------------------------------------------------------------------------
// 0x80063BF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063BF0`.
/// - Address: `0x80063BF0`, extent `4` bytes, the single word `blr` at
///   `0x80063BF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309E94` (word at `0x80309E94`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063bf0() {}

// ---------------------------------------------------------------------------
// 0x80063C30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80063C30`.
/// - Address: `0x80063C30`, extent `4` bytes, the single word `blr` at
///   `0x80063C30`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of `0x80309EC4` (word at `0x80309EC4`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80063c30() {}

//
// Phase 1.5 lane P22: 4-byte `blr` leaves referenced by data pointers.
//
// ---------------------------------------------------------------------------
// 0x80040AF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040AF0`.
/// - Address: `0x80040AF0`, extent `4` bytes, the single word `blr` at
///   `0x80040AF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `68` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80040af0() {}

// ---------------------------------------------------------------------------
// 0x80040D70 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040D70`.
/// - Address: `0x80040D70`, extent `4` bytes, the single word `blr` at
///   `0x80040D70`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `70` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_80040d70() {}

// ---------------------------------------------------------------------------
// 0x800412B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412B0`.
/// - Address: `0x800412B0`, extent `4` bytes, the single word `blr` at
///   `0x800412B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `54` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800412b0() {}

// ---------------------------------------------------------------------------
// 0x800412C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412C0`.
/// - Address: `0x800412C0`, extent `4` bytes, the single word `blr` at
///   `0x800412C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `56` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800412c0() {}

// ---------------------------------------------------------------------------
// 0x800412D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800412D0`.
/// - Address: `0x800412D0`, extent `4` bytes, the single word `blr` at
///   `0x800412D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `55` of the function-pointer array at `0x80306A28`, role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are terminators or zero.
pub unsafe fn fn_800412d0() {}
