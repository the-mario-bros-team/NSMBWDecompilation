//! `0x80200000..0x8025FFFF` - Broadcom BTE Bluetooth host stack (staging).
//!
//! # Status: promoted; Phase 1.5 untabled staging appended
//!
//! All 20 functions translated by this lane now live in [`crate::runtime::bt`],
//! organised by Bluetooth layer (HID host, BTM, HCI, L2CAP, RFCOMM, utilities).
//! Those promoted bodies are not copied here: the crate keeps exactly one
//! implementation per original address (`docs/ORGANIZATION.md`).
//!
//! Phase 1.5 untabled `main.dol` starts are the exception documented at the end
//! of this header: they have no `functions.tsv` row, so they cannot be promoted
//! yet and stay in this address range lane as staging bodies.
//!
//! The machine-readable provenance is still
//! `ledger/agents/r80200_80260.csv` (rows now point at `src/runtime/bt.rs`),
//! and the lane status is `docs/COVERAGE_r80200_80260.md`.
//!
//! # What remains in the range
//!
//! 1168 of the 1188 eligible entries (size `>= 16` bytes) are still
//! untranslated. New translations belong in [`crate::runtime::bt`] while they
//! serve the Bluetooth stack; a helper that proves to belong elsewhere should
//! go to that semantic module directly and cite this range in its `# Original`
//! block.
//!
//! Highest-value next targets, from the coverage document:
//!
//! | Address | Size | Why |
//! |---|---:|---|
//! | `0x8020AC78` | 396 | HCI queue function used by all three translated builders; translating it names the `+2/+4` header fields and closes the packet path. |
//! | `0x80200310` | 788 | HID-host slot allocator + connect-complete path; defines the full `0x11C` slot layout. |
//! | `0x80200624` | 196 | Disconnect by `BD_ADDR`; counterpart of `fn_8020213c`. |
//! | `0x8020E55C` | 176 | Worker called by the stored-link-key deletion path. |
//! | `0x80212810` | 144 | L2CAP deregistration worker behind `fn_80212648`. |
//! | `0x80214B5C` | 188 | Disconnect worker behind `fn_802006e8`. |
//! | `0x80218040` | 184 | PSM lookup used by `0x80212810`. |
//! | `0x8021CE04` | 176 | Only caller that appends the `fn_8021e44c` checksum byte. |
//! | `0x8023C280` | 908 | Only caller of `fn_80239a10`; would identify the 6-byte record format. |
//! | `0x80251930` | 1308 | Only caller of `fn_8024d390`; would identify the `0x803DFFB4` table. |
//!
//! Functions whose Ghidra body depends on `unaff_r13` stay untranslated until
//! the small-data-area base is recovered; encoding them now would guess an
//! address (see `docs/GLOSSARY.md`).
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! Slice `work/phase15/slices/s14.tsv` adds five verified data-referenced
//! starts below (`0x8022A3C0`, `0x8022AF70`, `0x8022B020`, `0x8022B0A0`,
//! `0x80242E20`). They have no `functions.tsv` row, so they are staged here
//! with `# Original (untabled)` and no ledger row, `generated.rs` adapter or
//! `#[no_mangle]` symbol. Their callbacks and the `RLAN`/`RLPA`/`RLVI`/`RLVC`
//! tags suggest NW4R animation/layout code rather than the Bluetooth stack;
//! they move to [`crate::ui::lyt`] once their subsystem is settled.
//!
//! Slice `work/phase15/slices/s15.tsv` adds fifteen verified starts in
//! `0x80243250..0x8025A150` below (`fn_80243250` ... `fn_8025a150`). They keep
//! their `fn_<address>` names, carry `# Original (untabled)` and get no ledger
//! row, `generated.rs` adapter or `#[no_mangle]` symbol. See
//! `work/phase15/lane-P15.md`.
//!
//! Slice `work/phase15/refslices/r17.tsv` (lane P51) adds two unreferenced
//! `blr` leaves below (`fn_8020b2a0`, `fn_80210228`). Each is exactly four
//! bytes and no data word names it. The r17 `stwu` starts at
//! `0x8021328C..0x8021441C` were skipped: they are the state handlers of
//! `fn_80213240`, an existing 4,916-byte body, reached by the `b` ladder at
//! `0x80213264`; see `work/phase15/lane-P51.md`.
//!
//! # Evidence
//!
//! Ghidra exports for this range live in
//! `work/ghidra/main-gb/export/<addr>_<name>.c`; addresses are virtual
//! addresses of the unrelocated `main.dol` (image base `0x80004000`).

use crate::platform::{
    self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32,
};

// ---------------------------------------------------------------------------
// 0x8022A3C0 - queue one buffer slice through 0x801CAA30
// ---------------------------------------------------------------------------

/// Rounds the requested slice against the object's base/cursor words and
/// submits it to `0x801CAA30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022A3C0`; reached from the
///   data word at `0x8034CCA0`.
/// - Address: `0x8022A3C0`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x8022A43C`.
/// - Table: word at `0x8034CCA0` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `base = [this+0x14]`, `cursor = [this+0x18]`; round
///   `cursor + r5 + 31` and `base + 31` down to 32; when the first is above
///   the second replace `r5` with `(base - cursor + 31) & !31`; store `r6` at
///   `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x6C`; call
///   `0x801CAA30(this+0x28, r4, r5, cursor, 0x80239ED0, [this+0x68])`;
///   return `result != 0`.
///
/// # Arguments
/// * `this` - object owning the slice state (r3).
/// * `arg4` - first forwarded word (r4).
/// * `arg5` - requested size before rounding (r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801CAA30` returns non-zero, else `0`.
///
/// # Confidence
/// medium - every mask, offset and store is literal; the `0/-1`-style result is
/// read as the boolean the original's zero test makes it.
pub unsafe fn fn_8022a3c0(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    let base = read_u32(this as usize + 0x14);
    let cursor = read_u32(this as usize + 0x18);
    let end_rounded = cursor.wrapping_add(arg5).wrapping_add(31) & !31;
    let base_rounded = base.wrapping_add(31) & !31;
    let size = if end_rounded > base_rounded {
        base.wrapping_sub(cursor).wrapping_add(31) & !31
    } else {
        arg5
    };
    write_u32(this as usize + 0x0C, arg6);
    write_u32(this as usize + 0x10, arg7);
    write_u8(this as usize + 0x6C, 1);
    let result = platform::call6(
        0x801C_AA30,
        this.wrapping_add(0x28),
        arg4,
        size,
        cursor,
        0x8023_9ED0,
        read_u32(this as usize + 0x68),
    );
    (result != 0) as u32
}

// ---------------------------------------------------------------------------
// 0x8022AF70 - submit a callback into the +0xD8 queue
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue, submits `(r4,r5)` through `0x801D8A60` and
/// records the outcome at `+0x16A`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022AF70`; reached from the
///   data words at `0x8034CD28` and `0x8034EF20`.
/// - Address: `0x8022AF70`, extent 164 bytes, ending at the `bclr 20,0` at
///   `0x8022B010`.
/// - Table: words at `0x8034CD28` and `0x8034EF20` (two pointer sites in slice
///   s14), role unknown.
/// - Observed: store `r6` at `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x16A`;
///   `0x801D8BD0(this+0xD8,[this+0x18],0)`; then
///   `0x801D8A60(this+0xD8,r4,r5,0x8023A9C0,this+0x1C)`; `cntlzw`/`rlwinm`
///   turns `result == 0` into `1`; that path calls
///   `0x80229D60(this+0x14,r5)`, the other clears `+0x16A`; returns the flag.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801D8A60` returns zero (success), else `0`.
///
/// # Confidence
/// medium - the queue offsets, both calls and the `cntlzw` zero test are
/// literal; failure is inferred from the cleared `+0x16A` flag.
pub unsafe fn fn_8022af70(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    write_u32(this as usize + 0x0C, arg6);
    write_u32(this as usize + 0x10, arg7);
    write_u8(this as usize + 0x16A, 1);
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        read_u32(this as usize + 0x18),
        0,
    );
    let result = platform::call5(
        0x801D_8A60,
        this.wrapping_add(0xD8),
        arg4,
        arg5,
        0x8023_A9C0,
        this.wrapping_add(0x1C),
    );
    let ok = (result == 0) as u32;
    if ok != 0 {
        platform::call2(0x8022_9D60, this.wrapping_add(0x14), arg5);
    } else {
        write_u8(this as usize + 0x16A, 0);
    }
    ok
}

// ---------------------------------------------------------------------------
// 0x8022B020 - submit a raw buffer into the +0xD8 queue
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue and submits `(r4,r5)` through `0x801D8AE0`,
/// handing a positive result to `0x80229DD0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022B020`; reached from the
///   data word at `0x8034CD2C`.
/// - Address: `0x8022B020`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x8022B098`.
/// - Table: word at `0x8034CD2C` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `0x801D8BD0(this+0xD8,[this+0x18],0)`; `r31 = result =
///   0x801D8AE0(this+0xD8,r4,r5)`; a signed `bgt` on `r31` calls
///   `0x80229DD0(this+0x14,r31)`; the epilogue returns `r31`.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
///
/// # Returns
/// `0x801D8AE0`'s result (an error code or byte count).
///
/// # Confidence
/// high - the queue offsets, both calls and the signed test are literal.
pub unsafe fn fn_8022b020(this: u32, arg4: u32, arg5: u32) -> u32 {
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        read_u32(this as usize + 0x18),
        0,
    );
    let result = platform::call3(0x801D_8AE0, this.wrapping_add(0xD8), arg4, arg5);
    if (result as i32) > 0 {
        platform::call2(0x8022_9DD0, this.wrapping_add(0x14), result);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8022B0A0 - submit a callback through 0x801D8B50
// ---------------------------------------------------------------------------

/// Resets the `+0xD8` queue, submits `(r4,r5)` through `0x801D8B50` and uses
/// the same zero-is-success convention as `0x8022AF70`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8022B0A0`; reached from the
///   data word at `0x8034CD30`.
/// - Address: `0x8022B0A0`, extent 168 bytes, ending at the `bclr 20,0` at
///   `0x8022B144`.
/// - Table: word at `0x8034CD30` (single pointer site in slice s14), role
///   unknown.
/// - Observed: store `r6` at `+0x0C`, `r7` at `+0x10`, byte `1` at `+0x16A`;
///   `0x801D8BD0(this+0xD8,[this+0x18],0)`; then
///   `0x801D8B50(this+0xD8,r4,r5,0x8023A9C0,this+0x1C)`; a zero result calls
///   `0x80229DD0(this+0x14,r5)`, the non-zero path clears `+0x16A`; the
///   epilogue returns `result == 0`.
///
/// # Arguments
/// * `this` - object owning the queue (r3).
/// * `arg4`/`arg5` - submitted words (r4/r5).
/// * `arg6`/`arg7` - stored at `+0x0C`/`+0x10` (r6/r7).
///
/// # Returns
/// `1` when `0x801D8B50` returns zero, else `0`.
///
/// # Confidence
/// medium - the queue offsets, both calls and the `cntlzw` test are literal;
/// the two status conventions are inferred from the cleared `+0x16A` flag.
pub unsafe fn fn_8022b0a0(this: u32, arg4: u32, arg5: u32, arg6: u32, arg7: u32) -> u32 {
    write_u32(this as usize + 0x0C, arg6);
    write_u32(this as usize + 0x10, arg7);
    write_u8(this as usize + 0x16A, 1);
    platform::call3(
        0x801D_8BD0,
        this.wrapping_add(0xD8),
        read_u32(this as usize + 0x18),
        0,
    );
    let result = platform::call5(
        0x801D_8B50,
        this.wrapping_add(0xD8),
        arg4,
        arg5,
        0x8023_A9C0,
        this.wrapping_add(0x1C),
    );
    if result == 0 {
        platform::call2(0x8022_9DD0, this.wrapping_add(0x14), arg5);
    } else {
        write_u8(this as usize + 0x16A, 0);
    }
    (result == 0) as u32
}

// ---------------------------------------------------------------------------
// 0x80242E20 - advance one float state and change the actor state
// ---------------------------------------------------------------------------

/// Advances `+0x18` by `[+0x1C] * 1.0`, calls the `+0x28` function with three
/// floats and enters state 8.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80242E20`; reached from the
///   data word at `0x8034E1C4`.
/// - Address: `0x80242E20`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80242EA0`.
/// - Table: word at `0x8034E1C4` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `f0 = 0.0` (`r2-0x4A90`); `f1 = [+0x1C]`; `fcmpu` returns
///   when they are equal; `f3 = [+0x18] + [+0x1C] * 1.0` (`r13-0x5C78`);
///   `r12 = [+0x28]`; `f1 = [+0x20]`, `f2 = [+0x24]`; `bcctr` with `r3 = this`
///   and the three floats; store the returned `f1` at `+0x18`; then call
///   virtual slot `+0x0C` with `r4 = 8`, `r5 = 0`, `r6 = 0`.
///
/// # Arguments
/// * `this` - object whose float state advances (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both constants, the three float arguments and the state change are
/// literal; the meaning of the `+0x28` callback and of state 8 is inferred.
pub unsafe fn fn_80242e20(this: u32) {
    if read_f32(this as usize + 0x1C) == 0.0 {
        return;
    }
    let rate = read_f32(this as usize + 0x1C);
    let sum = read_f32(this as usize + 0x18) + rate * 1.0;
    let method = read_u32(this as usize + 0x28);
    let f1 = read_f32(this as usize + 0x20);
    let f2 = read_f32(this as usize + 0x24);
    let result =
        platform::guest_fn!(method as usize, fn(u32, f32, f32, f32) -> f32)(this, f1, f2, sum);
    write_f32(this as usize + 0x18, result);
    let vtable = read_u32(this as usize);
    let slot = read_u32(vtable as usize + 0x0C);
    platform::call4(slot as usize, this, 8, 0, 0);
}
//
// # Phase 1.5 staging (untabled `main.dol` starts), continued
//
// The bodies below are pointer-table targets in `0x80242xxx..0x802678xx` with
// no `functions.tsv` row, so they are transcribed here rather than promoted.
// They keep their `fn_<address>` names, carry `# Original (untabled)` and get
// no ledger row, `generated.rs` adapter or `#[no_mangle]` symbol. Lane P15
// wrote the `0x80242xxx..0x8025Axxx` slice (see `work/phase15/lane-P15.md`);
// the `0x8025A1E0..0x80267890` bodies belong to a sibling lane.

// Lane P15 (s15, `0x80242xxx..0x8025Axxx`) note: these definitions were found
// by wave 226 as function starts with no `functions.tsv` row. They never get a
// ledger row; each carries `# Original (untabled)` and stays here until a
// subsystem owner promotes it.

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80243250`.
/// - Address: `0x80243250`, extent `68` bytes, ending at the `bclr 20,0` at
///   `0x80243290`; three zero words follow.
/// - Table: slot `2` of `0x8034E1A8` (word at `0x8034E1B0`), role unknown.
/// - Observed: three redundant `cmpi r3,0` guards fold into one null test, then
///   `li r4,0` / `bl 0x80249A70(this,0)`; `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn fn_80243250(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802432A0`.
/// - Address: `0x802432A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802432CC`.
/// - Table: slot `4` of `0x8034E1EC` (word at `0x8034E1FC`), role unknown.
/// - Observed: `lwz r12,0(r3)` / `lwz r12,0x14(r12)` / `bcctrl 20,0` call the
///   vtable slot, then `addi r3,r3,4` biases the result before the epilogue.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - the vtable word, slot, call and bias are literal; the accessor's
/// purpose is inferred from the returned member pointer.
pub unsafe fn fn_802432a0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80243370`.
/// - Address: `0x80243370`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x802433AC`; three zero words follow.
/// - Table: slot `0` of `0x8034E310` (word at `0x8034E310`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn fn_80243370(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244A30`.
/// - Address: `0x80244A30`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80244A5C`.
/// - Table: slot `4` of `0x8034E2C0` (word at `0x8034E2D0`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_80244a30(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244A70`.
/// - Address: `0x80244A70`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80244A9C`.
/// - Table: slot `2` of `0x8034E310` (word at `0x8034E318`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_80244a70(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80244B40`.
/// - Address: `0x80244B40`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x80244B7C`; three zero words follow.
/// - Table: slot `0` of `0x8034E430` (word at `0x8034E430`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn fn_80244b40(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246030`.
/// - Address: `0x80246030`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8024605C`.
/// - Table: slot `4` of `0x8034E3E0` (word at `0x8034E3F0`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_80246030(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246070`.
/// - Address: `0x80246070`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8024609C`.
/// - Table: slot `2` of `0x8034E430` (word at `0x8034E438`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_80246070(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Runs the `0x80249A70` destructor when `this` is non-null and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80246140`.
/// - Address: `0x80246140`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8024617C`.
/// - Table: slot `0` of `0x8034E550` (word at `0x8034E550`), role unknown.
/// - Observed: `cmpi r3,0` guards the body, `li r4,0` / `bl 0x80249A70(this,0)`
///   run the destructor, and `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object destroyed through `0x80249A70`; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an object accepted by `0x80249A70`.
///
/// # Confidence
/// high - the null guard, the call pair and the return of `r31` are literal.
pub unsafe fn fn_80246140(this: usize) -> usize {
    if this != 0 {
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80247680`.
/// - Address: `0x80247680`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802476AC`.
/// - Table: slot `4` of `0x8034E500` (word at `0x8034E510`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_80247680(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method and returns the word at `result + 4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x802496A0`.
/// - Address: `0x802496A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x802496CC`.
/// - Table: slot `4` of `0x8034E640` (word at `0x8034E650`), role unknown.
/// - Observed: the same `lwz r12,0(r3)` / `0x14(r12)` / `bcctrl` accessor as
///   [`fn_802432a0`], with `addi r3,r3,4` after the call.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x14` is called.
///
/// # Returns
/// The callee's `r3` plus `4`.
///
/// # Safety
/// `this` must carry a valid vtable, and its `+0x14` entry must return a
/// pointer that is safe to bias by four bytes.
///
/// # Confidence
/// medium - identical instruction sequence to [`fn_802432a0`] at a different
/// table slot.
pub unsafe fn fn_802496a0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Releases `this` through `0x802B9280` when it is non-null and `flag >= 0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024D1D0`.
/// - Address: `0x8024D1D0`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8024D20C`; three zero words follow.
/// - Table: slot `1` of `0x8034E710` (word at `0x8034E714`), role unknown.
/// - Observed: `cmpi r3,0` guards on `this`; `cmpi r4,0` plus `bc 4,1` skips
///   the release for a negative `flag`; `bl 0x802B9280` frees it, then
///   `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `flag` - `r4`; negative values suppress the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be an allocation owned by `0x802B9280`'s allocator.
///
/// # Confidence
/// high - the two guards, the release call and the return of `r31` are literal.
pub unsafe fn fn_8024d1d0(this: usize, flag: i32) -> usize {
    if this != 0 && flag >= 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Clears three embedded quads and the three byte flags of a container.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8024D8B0`.
/// - Address: `0x8024D8B0`, extent `80` bytes, ending at the `bclr 20,0` at
///   `0x8024D8FC`; two zero words follow.
/// - Table: slot `2` of `0x8034E710` (word at `0x8034E718`), role unknown.
/// - Observed: `addi r3,r3,8` / `bl 0x801C04D0`, then the same quad reset at
///   `+0x38` and `+0x68`; `li r0,0` and three `stb` clear `+6`, `+5` and `+4`.
///
/// # Arguments
/// * `this` - container with quads at `+8`, `+0x38` and `+0x68`.
///
/// # Returns
/// Nothing; `r3` is left as the last quad reset's result.
///
/// # Safety
/// `this` must be a live object with writable quads at the three offsets and
/// writable flag bytes at `+4..+6`.
///
/// # Confidence
/// high - the three resets and the three byte stores are literal; the quads'
/// role as transforms is inferred from `0x801C04D0`.
pub unsafe fn fn_8024d8b0(this: usize) {
    platform::call1(0x801C_04D0, this.wrapping_add(8) as u32);
    platform::call1(0x801C_04D0, this.wrapping_add(0x38) as u32);
    platform::call1(0x801C_04D0, this.wrapping_add(0x68) as u32);
    write_u8(this + 6, 0);
    write_u8(this + 5, 0);
    write_u8(this + 4, 0);
}

/// Restores the vtable, tears down the `+0xD4` child and destroys `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80258910`.
/// - Address: `0x80258910`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x80258990`; three zero words follow.
/// - Table: slot `0` of `0x8034E7D0` (word at `0x8034E7D0`), role unknown.
/// - Observed: stores the `0x8034E7F4` vtable at `+0`; `cmpi cr1,5` tests the
///   `+0xD4` child, `lbz +0xD9` must be `1`, and the child's vtable `+8` runs
///   with `r4=1`; finally `0x80249A70(this,0)` and `mr r3,r31`.
///
/// # Arguments
/// * `this` - object whose vtable and `+0xD4` child are released; may be null.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be the object type whose vtable is `0x8034E7F4`,
/// with a valid `+0xD4` child when that word is non-zero.
///
/// # Confidence
/// medium - every store, test and call is literal; the child's type and the
/// `+0xD9` flag's meaning are inferred.
pub unsafe fn fn_80258910(this: usize) -> usize {
    if this != 0 {
        let child = read_u32(this + 0xD4) as usize;
        write_u32(this, 0x8034_E7F4);
        if child != 0 && read_u8(this + 0xD9) == 1 {
            let vtable = read_u32(child) as usize;
            let target = read_u32(vtable + 8) as usize;
            platform::call2(target, child as u32, 1);
        }
        platform::call2(0x8024_9A70, this as u32, 0);
    }
    this
}

/// Invokes virtual slot `+0x0C` on every object in the `+0x04` array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025A150`.
/// - Address: `0x8025A150`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8025A1D4`; two zero words follow.
/// - Table: slot `6` of `0x8034E830` (word at `0x8034E848`), role unknown.
/// - Observed: loops while `i < *(this+0x10)`, loads
///   `*(*(this+4) + i*4)`, and calls its vtable `+0x0C` with `r4=6`, `r5=0`
///   and `r6 = value`; no result is stored.
///
/// # Arguments
/// * `this` - container with an object array at `+0x04` and its count at `+0x10`.
/// * `value` - `r6`, forwarded unchanged to every child.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, its array pointer and every non-null child must be live objects;
/// each child must carry a valid vtable.
///
/// # Confidence
/// medium - the count, array stride, three argument registers and slot are
/// literal; the event code `6` and the `value` meaning are inferred.
pub unsafe fn fn_8025a150(this: usize, value: u32) {
    let count = read_u32(this + 0x10);
    let array = read_u32(this + 4) as usize;
    let mut index = 0u32;
    while index < count {
        let object = read_u32(array + (index as usize) * 4) as usize;
        let vtable = read_u32(object) as usize;
        let target = read_u32(vtable + 0x0C) as usize;
        platform::call4(target, object as u32, 6, 0, value);
        index = index.wrapping_add(1);
    }
}
// ---------------------------------------------------------------------------
// Phase 1.5 lane P16 - slice s16 (0x8025A1E0..0x80267890)
//
// These bodies are pointer-table targets with no functions.tsv row, so they
// are transcribed here rather than promoted. They keep their
// `# Original (untabled)` block, their `fn_<address>` names and no ledger row,
// `generated.rs` adapter or `#[no_mangle]` symbol. Lane P15 owns the
// 0x80242xxx..0x8025Axxx slice above.
// ---------------------------------------------------------------------------

/// Runs the `+0x0C` virtual method of every element in the `+0x08` array with
/// `(7, 0, context)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025A1E0`.
/// - Address: `0x8025A1E0`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x8025A264`.
/// - Table: slot `7` of `0x8034E830` (word at `0x8034E84C`), role unknown.
/// - Observed: `mr r28,this`; `mr r29,r4`; a comparison of `r30` with
///   `lwz r0,0x14(this)` drives the loop; each iteration loads
///   `lwzx r3,*(this+8),r31`, fetches the element's vtable `+0x0C`, sets
///   `r4=7`, `r5=0`, `r6=r29` and `bcctr 20,0`; `r30 += 1`, `r31 += 4`.
///
/// # Arguments
/// * `this` - object whose `+0x08` array of object pointers and `+0x14` count
///   are walked.
/// * `context` - `r4`, forwarded unchanged in `r6` to every virtual call.
///
/// # Returns
/// `this` when the array is empty, otherwise the last virtual call's `r3`
/// (the body never writes `r3` after the loop).
///
/// # Safety
/// `this + 0x08`/`+0x14` must be readable, the array must hold `count` live
/// object pointers, and every element must carry a vtable at `+0` whose `+0x0C`
/// slot accepts four integer arguments.
///
/// # Confidence
/// medium - the loop bounds, element stride, argument registers and slot are
/// literal; the meaning of `7` and of `r4` is inferred.
pub unsafe fn fn_8025a1e0(this: usize, context: u32) -> u32 {
    let mut last = this as u32;
    let array = read_u32(this + 0x08) as usize;
    let count = read_u32(this + 0x14);
    let mut offset = 0u32;
    let mut index = 0u32;
    while index != count {
        let element = read_u32(array + offset as usize) as usize;
        let vtable = read_u32(element) as usize;
        let target = read_u32(vtable + 0x0C) as usize;
        last = platform::call4(target, element as u32, 7, 0, context);
        index = index.wrapping_add(1);
        offset = offset.wrapping_add(4);
    }
    last
}

/// Calls the `+0x14` virtual method of `this` and returns its result plus four.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025C3E0`.
/// - Address: `0x8025C3E0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8025C40C`.
/// - Table: slot `4` of `0x8034E8B0` (word at `0x8034E8C0`), role unknown.
/// - Observed: `lwz r12,0(r3)`/`lwz r12,0x14(r12)`/`mtspr ctr`/`bcctr 20,0`;
///   the epilogue then does `addi r3,r3,4` before restoring `lr` and `r1`.
///
/// # Arguments
/// * `this` - receiver of the virtual call.
///
/// # Returns
/// The virtual method's `r3`, plus four.
///
/// # Safety
/// `this` must carry a valid vtable at `+0` whose `+0x14` slot takes `this`.
///
/// # Confidence
/// medium - the vtable slot and the `+4` adjustment are literal; what the
/// method returns and why four is added are inferred.
pub unsafe fn fn_8025c3e0(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Calls the `+0x14` virtual method of `this` and returns its result plus four.
///
/// Byte-identical to [`fn_8025c3e0`]; installed in a different vtable run.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F230`.
/// - Address: `0x8025F230`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8025F25C`.
/// - Table: slot `4` of `0x8034E988` (word at `0x8034E998`), role unknown.
/// - Observed: `lwz r12,0(r3)`/`lwz r12,0x14(r12)`/`mtspr ctr`/`bcctr 20,0`;
///   the epilogue does `addi r3,r3,4`.
///
/// # Arguments
/// * `this` - receiver of the virtual call.
///
/// # Returns
/// The virtual method's `r3`, plus four.
///
/// # Safety
/// Same as [`fn_8025c3e0`].
///
/// # Confidence
/// medium - the body is literal and identical to the sibling install; the
/// class behind the table is unidentified.
pub unsafe fn fn_8025f230(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x14) as usize;
    platform::call1(target, this as u32).wrapping_add(4)
}

/// Destroys the object through `0x802571F0(this, 0)` and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8025F270`.
/// - Address: `0x8025F270`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x8025F2AC`.
/// - Table: slot `2` of `0x8034E988` (word at `0x8034E990`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` then two identical `beq` skips (the second
///   is redundant); when non-null, `li r4,0` and `bl 0x802571F0`; the epilogue
///   returns `mr r3,r31` (the saved `this`).
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x802571F0` expects.
///
/// # Confidence
/// medium - the guard, call target and return are literal; the destructor's
/// class is unidentified.
pub unsafe fn fn_8025f270(this: usize) -> u32 {
    if this != 0 {
        platform::call2(0x8025_71F0, this as u32, 0);
    }
    this as u32
}

/// Copies one ten-byte row of the `0x80309028` table, selected by `111 * f1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80267800`.
/// - Address: `0x80267800`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80267884`.
/// - Table: slot `1` of `0x8034EA60` (word at `0x8034EA64`), role unknown.
/// - Observed: an int-to-double `0x4330`/`xoris` pair forms `111.0`;
///   `fsubs`/`fmuls f0,111.0,f1`/`fctiwz` convert, `cmpi r3,111` keeps the
///   value only when `<= 111`, `srawi`/`andc` clamp it to `>= 0`, `mulli` by
///   ten indexes the table, and five `lhz`/`sth` pairs copy ten bytes to `r5`.
///
/// # Arguments
/// * `scale` - `f1`, multiplied by the fixed constant `111`.
/// * `destination` - `r5`, five halfwords written at `+0..+8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `destination` must be writable for ten bytes; the constant table at
/// `0x80309028` must be mapped.
///
/// # Confidence
/// medium - the conversion, clamp, stride and table base are literal; the
/// table's meaning (a row of five `u16`) is inferred from the copy shape.
pub unsafe fn fn_80267800(scale: f32, destination: usize) {
    write_table_row(0x8030_9028, 111, scale, destination);
}

/// Copies one ten-byte row of the `0x80309488` table, selected by `96 * f1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80267890`.
/// - Address: `0x80267890`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80267914`.
/// - Table: slot `1` of `0x8034EA50` (word at `0x8034EA54`), role unknown.
/// - Observed: the same `0x4330`/`xoris`/`fctiwz` sequence as
///   [`fn_80267800`], with `96.0` and `96` as the bound and the table based at
///   `0x80309488`; five `lhz`/`sth` pairs copy ten bytes to `r5`.
///
/// # Arguments
/// * `scale` - `f1`, multiplied by the fixed constant `96`.
/// * `destination` - `r5`, five halfwords written at `+0..+8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same as [`fn_80267800`].
///
/// # Confidence
/// medium - the body is literal and matches the `111` sibling apart from the
/// constant and table; the table's meaning is inferred.
pub unsafe fn fn_80267890(scale: f32, destination: usize) {
    write_table_row(0x8030_9488, 96, scale, destination);
}

/// Converts `bound * scale` to a clamped row index and copies the row.
///
/// Shared by [`fn_80267800`] and [`fn_80267890`]; mirrors the shipped
/// `fctiwz` (out-of-range and NaN give `0x80000000`), the signed `<= bound`
/// test and the `srawi`/`andc` clamp to zero.
///
/// # Safety
/// `base + index * 10` must be readable and `destination` writable.
unsafe fn write_table_row(base: usize, bound: i32, scale: f32, destination: usize) {
    let product = bound as f32 * scale;
    let truncated = if product.is_nan()
        || product >= 2_147_483_648.0
        || product < -2_147_483_648.0
    {
        i32::MIN
    } else {
        product as i32
    };
    let index = if truncated <= bound {
        truncated.max(0)
    } else {
        bound
    } as usize;
    let row = base + index * 10;
    for lane in 0..5 {
        write_u16(destination + lane * 2, read_u16(row + lane * 2));
    }
}

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 1 four-byte leaf in
// `0x80229D40..0x80229D40`
// ===========================================================================
//
// One pointer-table target whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x80229D40 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229D40`.
/// - Address: `0x80229D40`, extent `4` bytes, the single word `blr` at
///   `0x80229D40`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x8034CD58`, `0x8034EC78` and `0x8034EF50` in slice `l11`, role unknown.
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
/// and the neighbouring words are a terminator or zero.
pub unsafe fn fn_80229d40() {}

// ===========================================================================
// Lane P51 (refslices/r17) - 2 unreferenced `blr` leaves in
// `0x8020B2A0..0x80210228`
// ===========================================================================
//
// Two 4-byte leaves found by `scan-text.mjs` in executable `.text` that no
// data word in `main.dol` names. Each start was re-read from
// `work/dol/main.elf`: the body is exactly one `blr` (`0x4E800020`), the
// preceding word is a tail branch, and the next function starts immediately
// after. No argument was invented.

// ---------------------------------------------------------------------------
// 0x8020B2A0 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8020B2A0`.
/// - Address: `0x8020B2A0`, extent `4` bytes, the single word `blr` at
///   `0x8020B2A0`; the preceding word is the `b 0x802038C8` at `0x8020B29C`,
///   and the next body starts with `stwu r1,-0x20(r1)` at `0x8020B2A4`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and the next body.
pub unsafe fn fn_8020b2a0() {}

// ---------------------------------------------------------------------------
// 0x80210228 - empty leaf (unreferenced)
// ---------------------------------------------------------------------------

/// Empty leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80210228`.
/// - Address: `0x80210228`, extent `4` bytes, the single word `blr` at
///   `0x80210228`; the preceding word is the `b 0x8021254C` at `0x80210224`,
///   and the next body starts with `stwu r1,-0x30(r1)` at `0x8021022C`.
/// - Table: no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r17.tsv`), role unknown.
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
/// high - the 4-byte body is exactly one `blr`, it is unreferenced by data, and
/// the neighbours are a tail branch and the next body.
pub unsafe fn fn_80210228() {}

// ---------------------------------------------------------------------------
// Lane P52 (refslices/r18, `0x8021AB38..0x80229BF0`)
//
// Of the 28 prologue-shaped starts that no data word names, 26 are interior
// code of two already-tabled RFCOMM dispatchers: the seven mux-state handlers
// (`0x8021AB38..0x8021B3DC`) lie inside `0x8021AAF4` (2652 bytes,
// `runtime::bt::fn_8021aaf4`) and are reached only by the `b` chain at
// `0x8021AB18..0x8021AB30` from its jump table `0x8035BD98`; the six port-state
// handlers (`0x8021B7C8..0x8021BFD0`) lie inside `0x8021B738` (2476 bytes,
// `runtime::bt::fn_8021b738`) and are reached only by `0x8021B7AC..0x8021B7C0`.
// The thirteen `blr` candidates are return blocks, jump-table arms or dead
// fall-through words of neighbouring functions. Only the two standalone
// palette-cursor bodies below are real starts; they are byte-identical twins.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x80229740 - advance a palette cursor to the next whole row (float offset)
// ---------------------------------------------------------------------------

/// Snaps a palette object's `+0x2C` cursor to the next whole row.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229740`.
/// - Address: `0x80229740`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80229800`; three zero words follow and the next body starts at
///   `0x80229810`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r18.tsv`), and no direct `b`/`bl` in the image targets it.
/// - Observed: `object = [r4]`, `count = [object+0x58]`; when `count > 0` take
///   the step from `[object+0x44]`, or from `0x8022D440(object)` when byte
///   `+0x43` is zero; `unit = count * step`; store
///   `offset + unit * (trunc(([object+0x2C] - offset) / unit) + 1)` at `+0x2C`,
///   where `offset` is the single at `[r4+8]`. The `xoris`/`0x4330` pairs are
///   the integer-to-single conversions (bias at `r2-0x4C60`) and `fctiwz` the
///   truncation.
///
/// # Arguments
/// * `_unused` - `r3`, never read.
/// * `context` - `r4`; `context[0]` is the object and `context+8` the row
///   offset.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, offset and conversion is literal; the field roles are
/// the ones `runtime::bt::fn_802293b0`/`fn_80229860` already established for the
/// same palette object, and this body is their standalone kind-`9` arm.
pub unsafe fn fn_80229740(_unused: u32, context: usize) {
    let object = read_u32(context) as usize;
    let count = read_u32(object + 0x58) as i32;
    if count > 0 {
        let step = if read_u8(object + 0x43) == 0 {
            platform::in_frame(0x8022_D440, || crate::runtime::bt::fn_8022d440(object)) as f32
        } else {
            read_f32(object + 0x44)
        };
        let unit = count as f32 * step;
        let offset = read_f32(context + 8);
        let current = read_f32(object + 0x2C);
        let steps = (current - offset) / unit;
        let next = (steps as i32 as u32).wrapping_add(1) as f32;
        write_f32(object + 0x2C, offset + unit * next);
    }
}

// ---------------------------------------------------------------------------
// 0x80229BF0 - same palette-cursor body as 0x80229740
// ---------------------------------------------------------------------------

/// Snaps a palette object's `+0x2C` cursor to the next whole row.
///
/// Byte-for-byte twin of [`fn_80229740`] (same instructions, same
/// `0x8022D440` callee); it is a second object family's entry point.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80229BF0`.
/// - Address: `0x80229BF0`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x80229CB0`; three zero words follow and the next code starts at
///   `0x80229CC0`.
/// - Table: none - no data word in `main.dol` names it (`unreferenced`,
///   `refslices/r18.tsv`), and no direct `b`/`bl` in the image targets it.
/// - Observed: identical to `0x80229740`: `object = [r4]`, `count =
///   [object+0x58]`, step from `[object+0x44]` or `0x8022D440(object)` when
///   byte `+0x43` is zero, then the same `unit`/`fctiwz`/`+1` row snap into
///   `+0x2C` using the single offset at `[r4+8]`.
///
/// # Arguments
/// * `_unused` - `r3`, never read.
/// * `context` - `r4`; `context[0]` is the object and `context+8` the row
///   offset.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is the same word-for-word sequence as `0x80229740`, which
/// was verified against its own listing.
pub unsafe fn fn_80229bf0(_unused: u32, context: usize) {
    let object = read_u32(context) as usize;
    let count = read_u32(object + 0x58) as i32;
    if count > 0 {
        let step = if read_u8(object + 0x43) == 0 {
            platform::in_frame(0x8022_D440, || crate::runtime::bt::fn_8022d440(object)) as f32
        } else {
            read_f32(object + 0x44)
        };
        let unit = count as f32 * step;
        let offset = read_f32(context + 8);
        let current = read_f32(object + 0x2C);
        let steps = (current - offset) / unit;
        let next = (steps as i32 as u32).wrapping_add(1) as f32;
        write_f32(object + 0x2C, offset + unit * next);
    }
}

