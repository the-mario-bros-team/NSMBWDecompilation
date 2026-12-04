//! # Range `0x80005000..0x80014000` - promoted
//!
//! This address-range lane (`sys/main.dol`, DOL = the Wii's flat executable
//! format) has been **fully promoted**: every function it translated now lives
//! in a semantic module. Nothing is defined here any more.
//!
//! The range was an *address* partition, not a system. It mixed vertex-lane
//! storage, GX (the Wii GPU command FIFO) helpers, path-node accessors and two
//! node-array initialisers. Promotion split it by role:
//!
//! | Original function | Address | Now in |
//! |---|---|---|
//! | [`copy_12_floats`](crate::render::geometry::copy_12_floats) | `0x8000AE50` | `render/geometry.rs` |
//! | [`fn_8000b320`](crate::render::geometry::fn_8000b320) | `0x8000B320` | `render/geometry.rs` |
//! | [`store_four_lane_vertices`](crate::render::geometry::store_four_lane_vertices) | `0x8000D0D0` | `render/geometry.rs` |
//! | [`vec2_sub`](crate::render::geometry::vec2_sub) | `0x8000D870` | `render/geometry.rs` |
//! | [`vec2_differs_from`](crate::render::geometry::vec2_differs_from) | `0x8000D8A0` | `render/geometry.rs` |
//! | [`vec2_length`](crate::render::geometry::vec2_length) | `0x8000F900` | `render/geometry.rs` |
//! | [`fn_8000d190`](crate::game::path::fn_8000d190) | `0x8000D190` | `game/path.rs` |
//! | [`fn_8000d260`](crate::game::path::fn_8000d260) | `0x8000D260` | `game/path.rs` |
//! | [`fn_8000d3b0`](crate::game::path::fn_8000d3b0) | `0x8000D3B0` | `game/path.rs` |
//! | [`fn_8000d5b0`](crate::game::path::fn_8000d5b0) | `0x8000D5B0` | `game/path.rs` |
//! | [`fn_8000d660`](crate::game::path::fn_8000d660) | `0x8000D660` | `game/path.rs` |
//! | [`fn_8000de70`](crate::game::path::fn_8000de70) | `0x8000DE70` | `game/path.rs` |
//! | [`fn_8000df60`](crate::game::path::fn_8000df60) | `0x8000DF60` | `game/path.rs` |
//! | [`fn_8000e030`](crate::game::path::fn_8000e030) | `0x8000E030` | `game/path.rs` |
//! | [`fn_8000e840`](crate::game::path::fn_8000e840) | `0x8000E840` | `game/path.rs` |
//! | [`fn_8000ebf0`](crate::render::gx::fn_8000ebf0) | `0x8000EBF0` | `render/gx.rs` |
//! | [`fn_8000eeb0`](crate::render::gx::fn_8000eeb0) | `0x8000EEB0` | `render/gx.rs` |
//! | [`fn_8000ef20`](crate::render::gx::fn_8000ef20) | `0x8000EF20` | `render/gx.rs` |
//! | [`fn_8000f460`](crate::game::actor::fn_8000f460) | `0x8000F460` | `game/actor.rs` |
//! | [`fn_8000f4b0`](crate::game::actor::fn_8000f4b0) | `0x8000F4B0` | `game/actor.rs` |
//! | [`init_150_node_array`](crate::game::actor::init_150_node_array) | `0x80008440` | `game/actor.rs` |
//! | [`init_500_node_array`](crate::game::actor::init_500_node_array) | `0x800099D0` | `game/actor.rs` |
//!
//! No function of this lane was left unclassified. The evidence chain
//! (`# Original` address + `work/ghidra/main-gb/export/...` path) travels with
//! each function; the per-range ledger is `ledger/agents/r80005_80014.csv` and
//! the completion report is `docs/COVERAGE_r80005_80014.md`.
//!
//! ## Not translated from this range
//!
//! These were already documented as next targets, not promoted:
//!
//! * `0x80006870..0x80006C50` - constructor/destructor cluster (r13 globals,
//!   damaged bodies).
//! * `0x80007610`, `0x80007DE0` - GQR/paired-single effect setup (large, low
//!   Ghidra fidelity).
//! * `0x8000C5C0`, `0x8000CA50` - large state machines.
//! * `0x8000D0A0` - single-lane sibling of `store_four_lane_vertices`.
//! * `0x8000E910`, `0x8000EDD0` - quad fill and flush used by `render/gx.rs`.
//! * `0x8000F950`, `0x8000FBA0` - polyline generator and wrapper.
//! * `0x80011020..0x800126A0` - 2-player course-cursor accessors.
//! * `0x800129A0` - course-select guide state table (6204 bytes).
//!
//! See `docs/COVERAGE_r80005_80014.md` for sizes, rationale and ranking.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets with no `functions.tsv` row. They
//! are transcribed here, not promoted: their subsystem is not identified yet,
//! so they keep the `# Original (untabled)` evidence block and their
//! `fn_<address>` names. They have no ledger row and no generated adapter.

use crate::platform::{self, read_u32, write_u32};

/// Destroys the warning-window sub-object at `+0x24`, the object itself and its
/// allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800067E0`.
/// - Address: `0x800067E0`, extent `108` bytes, ending at `bclr 20,0` (the
///   shared epilogue at `0x80006848`).
/// - Table: slot `0` of `0x8034FBC0` (word at `0x8034FBC0`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the whole body; `addic. r3,r3,36`
///   guards `bl 0x80229030(r3+0x24, 0)`; `bl 0x802B63B0(this, 0)` follows;
///   `cmpi cr0,31,r31,0` then branches on `LT` before `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x24` sub-object is destroyed; may be null.
/// * `flags` - second argument (`r4`); a negative value suppresses the freeing
///   call.
///
/// # Returns
/// `this`, as the shipped `mr r3,r30` epilogue does.
///
/// # Safety
/// `this`, when non-null, must point at a live object with a live `+0x24`
/// sub-object and its allocation must match `0x802B9280`'s allocator.
///
/// # Confidence
/// medium - every branch, store and call target is literal; only the role of
/// `+0x24` and of the `r4` flag word is inferred.
pub unsafe fn fn_800067e0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        if this.wrapping_add(0x24) != 0 {
            platform::call2(0x8022_9030, this.wrapping_add(0x24) as u32, 0);
        }
        platform::call2(0x802B_63B0, this as u32, 0);
        if flags >= 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Passes the low byte of `0x800B1410`'s result to `0x800B1310`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80006A70`.
/// - Address: `0x80006A70`, extent `44` bytes, ending at `bclr 20,0` at
///   `0x80006A98`.
/// - Table: slot `2` of `0x802FE418` (word at `0x802FE420`), role unknown.
/// - Observed: `mr r3,r4` discards the incoming `r3`; `bl 0x800B1410`,
///   `rlwinm r3,r3,0,24,31`, `bl 0x800B1310`, then the frame is restored.
///
/// # Arguments
/// * `_this` - incoming `r3`, overwritten before it is read.
/// * `value` - incoming `r4`, forwarded to `0x800B1410`.
///
/// # Returns
/// `0x800B1310`'s `r3`.
///
/// # Confidence
/// medium - the register moves, mask and both call targets are literal; the
/// meaning of the byte passed between the two callees is unknown.
pub unsafe fn fn_80006a70(_this: u32, value: u32) -> u32 {
    let narrowed = platform::call1(0x800B_1410, value) & 0xFF;
    platform::call1(0x800B_1310, narrowed)
}

/// Refreshes an owner word after comparing it with `0x8016A5D0`'s result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F320`.
/// - Address: `0x8000F320`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x8000F364`.
/// - Table: slot `2` of `0x802FE490` (word at `0x802FE498`), role unknown.
/// - Observed: `bl 0x8016A5D0(this)`; `lwz r0,0x1C(this)`;
///   `cmpl cr0,r0,r3`; on inequality `stw 0,0x24(this)` and
///   `bl 0x8016A090(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x1C` owner word is checked; may be null, in which
///   case the call still runs (the original does not test it).
///
/// # Returns
/// Nothing; the shared epilogue returns the caller's `r3` untouched.
///
/// # Safety
/// `this` must be a live object; `0x8016A5D0` and `0x8016A090` use it directly.
///
/// # Confidence
/// medium - the compare, store and call targets are literal; the owner/refresh
/// relationship is inferred from the `+0x24`/`+0x1C` pair.
pub unsafe fn fn_8000f320(this: usize) {
    let current = platform::call1(0x8016_A5D0, this as u32);
    if read_u32(this + 0x1C) != current {
        write_u32(this + 0x24, 0);
        platform::call1(0x8016_A090, this as u32);
    }
}

/// Refreshes an owner word after comparing it with `0x8016A5D0`'s result.
///
/// Same shape as [`fn_8000f320`] and byte-identical in `main.dol`; the two
/// table runs install it as separate object callbacks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F410`.
/// - Address: `0x8000F410`, extent `72` bytes, ending at `bclr 20,0` at
///   `0x8000F454`.
/// - Table: slot `2` of `0x802FE430` (word at `0x802FE438`), role unknown.
/// - Observed: `bl 0x8016A5D0(this)`; `lwz r0,0x1C(this)`;
///   `cmpl cr0,r0,r3`; on inequality `stw 0,0x24(this)` and
///   `bl 0x8016A090(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x1C` owner word is checked.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object for the two guest calls.
///
/// # Confidence
/// medium - the body is literal; the duplicate install points show it is a
/// separate callback, not the same address in two slots.
pub unsafe fn fn_8000f410(this: usize) {
    let current = platform::call1(0x8016_A5D0, this as u32);
    if read_u32(this + 0x1C) != current {
        write_u32(this + 0x24, 0);
        platform::call1(0x8016_A090, this as u32);
    }
}

/// Destroys the sub-object at `+0x8`, the object and its allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F730`.
/// - Address: `0x8000F730`, extent `116` bytes, ending at `bclr 20,0` at
///   `0x8000F7A0`.
/// - Table: slot `0` of `0x802FE430` (word at `0x802FE430`), role unknown.
/// - Observed: `bl 0x8016A630(this+8, -1)`; `cmpi cr0,30,r30,0` then
///   `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x8` sub-object is destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`, matching `mr r3,r30` in the epilogue.
///
/// # Safety
/// A non-null `this` must own a live `+0x8` sub-object and an allocation from
/// the allocator `0x802B9280` releases.
///
/// # Confidence
/// medium - the guard, the `-1` argument, the two calls and the sign test are
/// literal; the sub-object type is inferred.
pub unsafe fn fn_8000f730(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A630, this.wrapping_add(0x08) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8016_A030, this as u32, 0);
        }
        if flags >= 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Destroys the object through `0x80258780` and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F840`.
/// - Address: `0x8000F840`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x8000F878`.
/// - Table: slot `2` of `0x802FE450` (word at `0x802FE458`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0`; on non-zero `li r4,0` and
///   `bl 0x80258780(this, 0)`; epilogue `mr r3,r31`.
///
/// # Arguments
/// * `this` - object passed to `0x80258780`; may be null.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x80258780` expects.
///
/// # Confidence
/// medium - the single guard and call are literal; the callee's exact destructor
/// contract is not identified.
pub unsafe fn fn_8000f840(this: usize) -> u32 {
    if this != 0 {
        platform::call2(0x8025_8780, this as u32, 0);
    }
    this as u32
}

/// Destroys the sub-object at `+0x8`, the object and its allocation.
///
/// Byte-identical to [`fn_8000f730`]; the second table run installs the same
/// callback for a different object kind.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F880`.
/// - Address: `0x8000F880`, extent `116` bytes, ending at `bclr 20,0` at
///   `0x8000F8F0`.
/// - Table: slot `0` of `0x802FE490` (word at `0x802FE490`), role unknown.
/// - Observed: `bl 0x8016A630(this+8, -1)`; `cmpi cr0,30,r30,0` then
///   `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object whose `+0x8` sub-object is destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// Same as [`fn_8000f730`].
///
/// # Confidence
/// medium - the body is literal and matches the sibling install; the object
/// kind behind this run is unknown.
pub unsafe fn fn_8000f880(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A630, this.wrapping_add(0x08) as u32, 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(0x8016_A030, this as u32, 0);
        }
        if flags >= 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Admits an object through its `+0x0C` virtual method and stores it at
/// `this + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012780`.
/// - Address: `0x80012780`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x800127DC`.
/// - Table: slot `1` of `0x802FEAA0` (word at `0x802FEAA4`), role unknown.
/// - Observed: `lwz r12,0(r31)`/`lwz r12,0x0C(r12)`, `r3 = r31` and
///   `bcctr 20,0`; if the result is non-zero, `stw r31,0x0C(r30)` and
///   `addi r3,r30,4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container whose `+0x0C` word receives the object.
/// * `object` - candidate object; its vtable slot `+0x0C` decides.
///
/// # Returns
/// `this + 4` when the virtual call returned non-zero, otherwise `0`.
///
/// # Safety
/// `object` must carry a valid vtable at `+0`, and `this` must be writable at
/// `+0x0C`.
///
/// # Confidence
/// medium - the vtable slot, store and both returns are literal; the predicate's
/// meaning is inferred from the admission shape.
pub unsafe fn fn_80012780(this: usize, object: u32) -> u32 {
    let vtable = read_u32(object as usize) as usize;
    let target = read_u32(vtable + 0x0C) as usize;
    let admitted = platform::call1(target, object);
    if admitted != 0 {
        write_u32(this + 0x0C, object);
        this.wrapping_add(4) as u32
    } else {
        0
    }
}

/// Forwards `object` through the member-function descriptor at `this + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012910`.
/// - Address: `0x80012910`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8001293C`.
/// - Table: slot `10` of `0x802FF644` (word at `0x802FF66C`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`,
///   `bl 0x802DCBFC`, then the frame is restored.
///
/// # Arguments
/// * `interface` - object carrying the descriptor at `+0x24`.
/// * `object` - receiver passed in `r3` to the resolved method.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// The descriptor at `interface + 0x24` and the object's vtable chain must be
/// live.
///
/// # Confidence
/// high - the register shuffle is the canonical `0x802DCBFC` thunk shape and
/// the descriptor offset is literal.
pub unsafe fn fn_80012910(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call(interface, object, 0x24)
}

// ===========================================================================
// Lane P20 (leaf slice `l00`) - 25 four-byte leaves in `0x8000F400..0x800124A0`
// ===========================================================================
//
// 25 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Every start was re-read from `work/dol/main.elf`: the
// preceding word is `blr` or zero and the following word is zero, so the
// extent is exactly four bytes. No argument was invented.

// ---------------------------------------------------------------------------
// 0x8000F400 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F400`.
/// - Address: `0x8000F400`, extent `4` bytes, the single word `blr` at
///   `0x8000F400`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `5` of `0x802FE430` (word at `0x802FE444`), role unknown.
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
pub unsafe fn fn_8000f400() {}

// ---------------------------------------------------------------------------
// 0x80010F60 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80010F60`.
/// - Address: `0x80010F60`, extent `4` bytes, the single word `blr` at
///   `0x80010F60`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEB68`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80010f60() {}

// ---------------------------------------------------------------------------
// 0x80011110 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011110`.
/// - Address: `0x80011110`, extent `4` bytes, the single word `blr` at
///   `0x80011110`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEB98`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011110() {}

// ---------------------------------------------------------------------------
// 0x80011230 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011230`.
/// - Address: `0x80011230`, extent `4` bytes, the single word `blr` at
///   `0x80011230`; the preceding word is zero and the following word is zero.
/// - Table: slot `14` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEBF8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011230() {}

// ---------------------------------------------------------------------------
// 0x800113D0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800113D0`.
/// - Address: `0x800113D0`, extent `4` bytes, the single word `blr` at
///   `0x800113D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC04`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800113d0() {}

// ---------------------------------------------------------------------------
// 0x80011460 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011460`.
/// - Address: `0x80011460`, extent `4` bytes, the single word `blr` at
///   `0x80011460`; the preceding word is zero and the following word is zero.
/// - Table: slot `18` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC28`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011460() {}

// ---------------------------------------------------------------------------
// 0x800115A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800115A0`.
/// - Address: `0x800115A0`, extent `4` bytes, the single word `blr` at
///   `0x800115A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `21` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC4C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800115a0() {}

// ---------------------------------------------------------------------------
// 0x800115B0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800115B0`.
/// - Address: `0x800115B0`, extent `4` bytes, the single word `blr` at
///   `0x800115B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `26` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC88`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800115b0() {}

// ---------------------------------------------------------------------------
// 0x80011630 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011630`.
/// - Address: `0x80011630`, extent `4` bytes, the single word `blr` at
///   `0x80011630`; the preceding word is zero and the following word is zero.
/// - Table: slot `24` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEC70`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011630() {}

// ---------------------------------------------------------------------------
// 0x800117A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800117A0`.
/// - Address: `0x800117A0`, extent `4` bytes, the single word `blr` at
///   `0x800117A0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `30` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FECB8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800117a0() {}

// ---------------------------------------------------------------------------
// 0x800118A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800118A0`.
/// - Address: `0x800118A0`, extent `4` bytes, the single word `blr` at
///   `0x800118A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `38` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED18`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800118a0() {}

// ---------------------------------------------------------------------------
// 0x80011920 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011920`.
/// - Address: `0x80011920`, extent `4` bytes, the single word `blr` at
///   `0x80011920`; the preceding word is zero and the following word is zero.
/// - Table: slot `36` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED00`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011920() {}

// ---------------------------------------------------------------------------
// 0x80011A70 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011A70`.
/// - Address: `0x80011A70`, extent `4` bytes, the single word `blr` at
///   `0x80011A70`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `42` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED48`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011a70() {}

// ---------------------------------------------------------------------------
// 0x80011B70 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011B70`.
/// - Address: `0x80011B70`, extent `4` bytes, the single word `blr` at
///   `0x80011B70`; the preceding word is zero and the following word is zero.
/// - Table: slot `50` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEDA8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011b70() {}

// ---------------------------------------------------------------------------
// 0x80011BF0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011BF0`.
/// - Address: `0x80011BF0`, extent `4` bytes, the single word `blr` at
///   `0x80011BF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `48` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FED90`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011bf0() {}

// ---------------------------------------------------------------------------
// 0x80011D40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011D40`.
/// - Address: `0x80011D40`, extent `4` bytes, the single word `blr` at
///   `0x80011D40`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `54` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEDD8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011d40() {}

// ---------------------------------------------------------------------------
// 0x80011E40 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011E40`.
/// - Address: `0x80011E40`, extent `4` bytes, the single word `blr` at
///   `0x80011E40`; the preceding word is zero and the following word is zero.
/// - Table: slot `62` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE38`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011e40() {}

// ---------------------------------------------------------------------------
// 0x80011EC0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80011EC0`.
/// - Address: `0x80011EC0`, extent `4` bytes, the single word `blr` at
///   `0x80011EC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `60` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE20`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80011ec0() {}

// ---------------------------------------------------------------------------
// 0x80012010 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012010`.
/// - Address: `0x80012010`, extent `4` bytes, the single word `blr` at
///   `0x80012010`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `66` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEE68`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80012010() {}

// ---------------------------------------------------------------------------
// 0x80012110 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012110`.
/// - Address: `0x80012110`, extent `4` bytes, the single word `blr` at
///   `0x80012110`; the preceding word is zero and the following word is zero.
/// - Table: slot `74` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEEC8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80012110() {}

// ---------------------------------------------------------------------------
// 0x800121D0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800121D0`.
/// - Address: `0x800121D0`, extent `4` bytes, the single word `blr` at
///   `0x800121D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `75` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEED4`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800121d0() {}

// ---------------------------------------------------------------------------
// 0x800121E0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800121E0`.
/// - Address: `0x800121E0`, extent `4` bytes, the single word `blr` at
///   `0x800121E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `80` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF10`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800121e0() {}

// ---------------------------------------------------------------------------
// 0x800122A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800122A0`.
/// - Address: `0x800122A0`, extent `4` bytes, the single word `blr` at
///   `0x800122A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `81` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF1C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800122a0() {}

// ---------------------------------------------------------------------------
// 0x80012450 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80012450`.
/// - Address: `0x80012450`, extent `4` bytes, the single word `blr` at
///   `0x80012450`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `87` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF64`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80012450() {}

// ---------------------------------------------------------------------------
// 0x800124A0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800124A0`.
/// - Address: `0x800124A0`, extent `4` bytes, the single word `blr` at
///   `0x800124A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `90` of the 12-byte record table at `0x802FEB4C` (word
///   at `0x802FEF88`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800124a0() {}

// ---------------------------------------------------------------------------
// 0x8000F030 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Registers a looked-up model with four SDA lists and then writes one value
/// into every node of the model's node collection.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F030`.
/// - Address: `0x8000F030`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x8000F0E8`; the next word is zero and `0x8000F0F0` is the sibling
///   suffix builder.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `bl 0x80168400` with `r3 = this` stores its result at
///   `r1+0x0C`; four `bl 0x80164C50` calls pass `r13-0x7F58`, `-0x7F50`,
///   `-0x7F48`, `-0x7F40` plus `this` and `arg`; the loop calls
///   `0x8023B860(handle, i)`, follows the element's `+0x3C` relative offset
///   plus `0x20`, and calls `0x8023D120(node, 2)` while
///   `i < 0x8023B8C0(handle)`.
///
/// # Arguments
/// * `this` - model holder passed to `0x80168400` and to the four SDA calls.
/// * `arg` - second argument of the four `0x80164C50` registrations.
///
/// # Returns
/// Nothing; the epilogue returns the last callee's `r3`, which callers ignore.
///
/// # Confidence
/// medium - every call target, SDA offset and the `+0x3C`/`+0x20` arithmetic
/// is literal; the roles of the four SDA lists and of `0x8023D120`'s `2` are
/// inferred from the sibling `fn_8000f0f0`.
pub unsafe fn fn_8000f030(this: u32, arg: u32) {
    let model = platform::call1(0x8016_8400, this);
    let mut handle = platform::GuestLocal::at_frame(0x0C, model);
    platform::call3(0x8016_4C50, 0x8042_7728, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7730, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7738, this, arg);
    platform::call3(0x8016_4C50, 0x8042_7740, this, arg);
    let mut index = 0u32;
    loop {
        let count = platform::call1(0x8023_B8C0, handle.as_mut_ptr() as u32);
        if index >= count {
            break;
        }
        let element = platform::call2(0x8023_B860, handle.as_mut_ptr() as u32, index);
        let rel = platform::read_u32(element as usize + 0x3C);
        let node = if rel != 0 {
            element.wrapping_add(rel)
        } else {
            0
        }
        .wrapping_add(0x20);
        let mut slot = platform::GuestLocal::at_frame(0x08, node);
        platform::call2(0x8023_D120, slot.as_mut_ptr() as u32, 2);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8000F1B0 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Three-character suffix builder: the same collection walk as
/// [`fn_8000f0f0`](crate::framework::d3d::fn_8000f0f0), but it writes through
/// `0x8023D520`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8000F1B0` (the two-character
///   sibling `0x8000F0F0` is tabled and already reconstructed).
/// - Address: `0x8000F1B0`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x8000F260`; zero words precede `0x8000F270`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `i = 0`; while `i < 0x8023B8C0(handle)` it calls
///   `0x8023B860(handle, i)`, resolves `+0x3C` relative plus `0x20`, loads
///   `*source` into `r1+0x08`, calls `0x8023D520(node, param, &word)` and
///   `0x8023CA80(node, 0)`.
///
/// # Arguments
/// * `handle` - node-collection handle (`r3`), re-read by the count call.
/// * `param` - selector forwarded to `0x8023D520` (`r4`).
/// * `source` - readable pointer whose word is copied into the argument block
///   on every iteration (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is instruction-for-instruction the tabled sibling
/// `0x8000F0F0` with only the writer (`0x8023D520` instead of `0x8023D3C0`)
/// changed, so the argument order follows the reconstructed sibling.
pub unsafe fn fn_8000f1b0(handle: u32, param: u32, source: u32) {
    let mut index = 0u32;
    loop {
        let count = platform::call1(0x8023_B8C0, handle);
        if index >= count {
            break;
        }
        let element = platform::call2(0x8023_B860, handle, index);
        let rel = platform::read_u32(element as usize + 0x3C);
        let node = if rel != 0 {
            element.wrapping_add(rel)
        } else {
            0
        }
        .wrapping_add(0x20);
        let mut slot = platform::GuestLocal::at_frame(0x0C, node);
        let mut point = platform::GuestLocal::at_frame(0x08, platform::read_u32(source as usize));
        platform::call3(
            0x8023_D520,
            slot.as_mut_ptr() as u32,
            param,
            point.as_mut_ptr() as u32,
        );
        platform::call2(0x8023_CA80, slot.as_mut_ptr() as u32, 0);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800125C0 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Rebinds a model when the requested id changes, stopping two collection
/// slots and restoring the manager's "enabled" bit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800125C0`.
/// - Address: `0x800125C0`, extent `212` bytes, ending at the `bclr 20,0` at
///   `0x80012694`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: returns immediately when `[this+0x40C] == id`; otherwise
///   `0x800F9840(id)` is stored at `+0x410`, `id` at `+0x40C`, then
///   `0x80010B50(this, arg)` and (unless `arg == 1`) `0x80010DD0(this)`.
///   The tail clears bit 0 of `[[this+0x3EC]+0xBB]` and calls
///   `0x8008F000(global+8, i, [this+0x408] & 0xFF, id & 0xFF)` for `i = 0,1`;
///   a non-zero result sets bit 0 and stops the loop.
///
/// # Arguments
/// * `this` - object owning the `+0x3EC`/`+0x408`/`+0x40C`/`+0x410` fields.
/// * `id` - requested model id (`r4`).
/// * `arg` - mode word (`r5`); `1` suppresses the second setup call.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, store, mask and call target is literal; the model and
/// manager roles are inferred from the field layout.
pub unsafe fn fn_800125c0(this: u32, id: u32, arg: u32) {
    if platform::read_u32(this as usize + 0x40C) == id {
        return;
    }
    let handle = platform::call1(0x800F_9840, id);
    platform::write_u32(this as usize + 0x410, handle);
    platform::write_u32(this as usize + 0x40C, id);
    platform::call2(0x8001_0B50, this, arg);
    if arg != 1 {
        platform::call1(0x8001_0DD0, this);
    }
    let manager = platform::read_u32(this as usize + 0x3EC);
    let pattern = platform::read_u32(this as usize + 0x408) & 0xFF;
    let base = platform::read_u32(0x8042_9F7C).wrapping_add(8);
    platform::write_u8(
        manager as usize + 0xBB,
        platform::read_u8(manager as usize + 0xBB) & 0xFE,
    );
    let mut i = 0u32;
    while i < 2 {
        if platform::call4(0x8008_F000, base, i, pattern, id & 0xFF) != 0 {
            let current = platform::read_u32(this as usize + 0x3EC);
            platform::write_u8(
                current as usize + 0xBB,
                (platform::read_u8(current as usize + 0xBB) & 0xFE) | 1,
            );
            break;
        }
        i += 1;
    }
}
