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
//! # Evidence
//!
//! Ghidra exports for this range live in
//! `work/ghidra/main-gb/export/<addr>_<name>.c`; addresses are virtual
//! addresses of the unrelocated `main.dol` (image base `0x80004000`).
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets in `0x80242xxx..0x8025Axxx` with
//! no `functions.tsv` row, so they are transcribed here rather than promoted.
//! They keep their `fn_<address>` names, carry `# Original (untabled)` and get
//! no ledger row or generated adapter. See `work/phase15/lane-P15.md`.

use crate::platform::{self, read_u32, read_u8, write_u32};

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
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets with no `functions.tsv` row, so
//! they are transcribed here rather than promoted. They keep their
//! `# Original (untabled)` block, their `fn_<address>` names and no ledger row,
//! `generated.rs` adapter or `#[no_mangle]` symbol.

use crate::platform::{self, read_u16, read_u32, write_u16, write_u32};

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
