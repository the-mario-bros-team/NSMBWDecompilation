//! Tombstone for the `0x80140000..0x80180000` range lane.
//!
//! # Status: Phase 1.5 staging
//!
//! The original pass translated twenty functions in this lane. All twenty are
//! now promoted to semantic modules. The file stays behind as the lane's
//! header and navigation point so the `subsystems::r80140_80180` path keeps
//! resolving, and it now also stages untabled `main.dol` starts from the
//! Phase 1.5 corpus (see the section at the end of this header).
//!
//! | band | functions | new home |
//! |---|---|---|
//! | world-map interaction object (`0x8014E4E0..0x80150AB0`) | 10 | [`crate::game::interaction`] |
//! | world-map actor animation/state (`0x80142580..0x80145C50`) | 5 | [`crate::game::worldmap`] |
//! | task/state helpers (`0x8015F200..0x8015F850`) | 3 | [`crate::game::task`] |
//! | NW4R layout transform/registration (`0x8016C9E0`, `0x8016D180`) | 2 | [`crate::ui::lyt`] |
//!
//! Every move cut the definition and its doc block from this file; no copy was
//! left behind, and the `# Original` address/evidence chain travelled with each
//! function. The final pass moved `0x80144030` [`crate::game::worldmap::wm_update_held_item`]
//! and the three task helpers, then emptied the rest of this file.
//!
//! # Original address range
//!
//! `0x80140000..0x80180000` (lane 11 in `docs/LANES.md`). The twenty promoted
//! functions cover `0x80142580..0x8016D180`; the full inventory, including the
//! untranslated neighbours that still make up most of the lane, is in
//! `docs/COVERAGE_r80140_80180.md`.
//!
//! # Why it exists
//!
//! `src/subsystems/` is the extraction layer: one file per address range,
//! translated in parallel without symbols. A function moves out only when its
//! subsystem is identified, it has a full doc/evidence block, and its
//! destination module is ready (`docs/ORGANIZATION.md`). This lane has finished
//! that loop; the file remains only because the module is still declared in
//! `src/subsystems/mod.rs`.
//!
//! # Dependencies
//!
//! The promoted code depends on [`crate::platform`] and, for the
//! effect/transform helpers, [`crate::engine::globals::SDA_BASE`]. The Phase
//! 1.5 staging bodies below use [`crate::platform`] only.
//!
//! # Start here
//!
//! Read the destination modules instead: [`crate::game::worldmap`] for the
//! actor and effect helpers, [`crate::game::task`] for the task list,
//! [`crate::game::interaction`] for the pick-up/release object and
//! [`crate::ui::lyt`] for the layout pair.
//!
//! # Glossary
//!
//! * **DOL** - the Wii executable container (`sys/main.dol`); its text starts
//!   at virtual `0x80004000`.
//! * **task list** - a header `{ table, u16 count, u16 index }` whose entries
//!   are called until one returns something other than `1`; promoted to
//!   [`crate::game::task`].
//! * **NW4R `lyt`** - Nintendo's layout library used for menus/HUD; the two
//!   layout helpers moved to [`crate::ui::lyt`].
//! * **r2 / r13** - PowerPC small-data base registers. Ghidra prints them as
//!   `unaff_r2` / `unaff_r13`; the r13 base is decoded in the destination
//!   modules, the r2 base is used by the promoted world-map float helpers.
//!
//! # Confidence summary
//!
//! The promoted functions' individual `# Confidence` notes moved with them;
//! three task helpers are `high`, `wm_update_held_item` is `medium` (inferred
//! "held item" role) and the layout pair is `medium`.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets with no `functions.tsv` row, so
//! they are transcribed here rather than promoted. They keep their
//! `# Original (untabled)` block, their `fn_<address>` names and no ledger row,
//! `generated.rs` adapter or `#[no_mangle]` symbol.

use crate::platform::{self, read_u32, write_u32};
use crate::runtime::cpp::{fn_802dcbfc, Descriptor};

// ---------------------------------------------------------------------------
// 0x8014A660 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014A660`; reached from the
///   data words at `0x803265D8` and `0x8032660C`.
/// - Address: `0x8014A660`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8014A68C`.
/// - Table: words at `0x803265D8` and `0x8032660C` (two pointer sites in slice
///   s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; the epilogue restores
///   `r0`/`r1` and returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn fn_8014a660(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x8014ADB0 - decrement two counters and run the per-frame teardown helpers
// ---------------------------------------------------------------------------

/// Decrements two `+0x514`/`+0x51C` counters while non-zero, then runs the
/// per-frame helpers, a virtual `+0x14` call and the `+0x424` update.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014ADB0`; reached from the
///   data word at `0x80326654`.
/// - Address: `0x8014ADB0`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x8014AE2C`.
/// - Table: word at `0x80326654` (single pointer site in slice s11).
/// - Observed: `lwz r4,0x514(r3)` and `lwz r4,0x51C(r3)` are each tested for
///   zero and, when non-zero, stored back minus one; `bl 0x8014AC10` with
///   `r3 = this`; `bl 0x800B8110` with `this+0x520`; `lwz r12,0x3F8(r31)` /
///   `lwz r12,0x14(r12)` / `bcctr` with `r3 = this+0x3F8`; `bl 0x8007FDA0`
///   with `this+0x424`; `li r3,1` returns.
///
/// # Arguments
/// * `this` - object owning the counters, the `+0x3F8` sub-object and the
///   `+0x424`/`+0x520` state (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both counter guards, the offsets, the virtual slot and every call
/// target are literal.
pub unsafe fn fn_8014adb0(this: u32) -> u32 {
    let base = this as usize;
    let first = read_u32(base + 0x514);
    if first != 0 {
        write_u32(base + 0x514, first - 1);
    }
    let second = read_u32(base + 0x51C);
    if second != 0 {
        write_u32(base + 0x51C, second - 1);
    }
    platform::call1(0x8014_AC10, this);
    platform::call1(0x800B_8110, this.wrapping_add(0x520));
    let vtable = read_u32(base + 0x3F8) as usize;
    platform::call1(
        platform::read_u32(vtable + 0x14) as usize,
        this.wrapping_add(0x3F8),
    );
    platform::call1(0x8007_FDA0, this.wrapping_add(0x424));
    1
}

// ---------------------------------------------------------------------------
// Phase 1.5 staging: untabled `main.dol` starts
// ---------------------------------------------------------------------------

/// Destroys the object's embedded sub-object at `+0x0C` and then its `+0x00`
/// sub-object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80169EF0`, extent `56` bytes, ending at `bclr 20,0` at
///   `0x80169F24`.
/// - Table: slot `2` of `0x80329640` (word at `0x80329648`), role unknown.
/// - Observed: `bl 0x80169C20(this + 0x0C)`; then `bl 0x80168B20(this)`; no
///   branches and no other stores.
///
/// # Arguments
/// * `this` - object whose two embedded sub-objects are torn down.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object of the destructor's class (the two callees
/// read the sub-object addresses).
///
/// # Confidence
/// medium - both call targets and the `+0x0C` offset are literal; the class
/// role comes only from the table slot.
pub unsafe fn fn_80169ef0(this: usize) {
    platform::call1(0x8016_9C20, (this + 0x0C) as u32);
    platform::call1(0x8016_8B20, this as u32);
}

/// Destroys the object through `0x801683E0` and then its embedded `+0x0C`
/// sub-object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80169F40`, extent `52` bytes, ending at `bclr 20,0` at
///   `0x80169F70`.
/// - Table: slot `5` of `0x80329640` (word at `0x80329654`), role unknown.
/// - Observed: `bl 0x801683E0(this)`; then `bl 0x80169C90(this + 0x0C)`.
///
/// # Arguments
/// * `this` - object being destroyed.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object of the destructor's class.
///
/// # Confidence
/// medium - the two calls are literal; the class role is inferred from the
/// table run shared with `0x80169EF0`.
pub unsafe fn fn_80169f40(this: usize) {
    platform::call1(0x8016_83E0, this as u32);
    platform::call1(0x8016_9C90, (this + 0x0C) as u32);
}

/// Deleting destructor: destroys through `0x802B8C20` and frees when the delete
/// flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016A4D0`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8016A524`.
/// - Table: slot `0` of `0x803296D8` (word at `0x803296D8`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `bl 0x802B8C20(this, 0)`; a signed
///   `ble` on `flags` skips `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x802B8C20` expects, and a positive
/// `flags` must denote a heap allocation `0x802B9280` can release.
///
/// # Confidence
/// medium - the guard, callees and sign test are literal; the class behind the
/// table is unidentified.
pub unsafe fn fn_8016a4d0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x802B_8C20, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Deleting destructor: destroys through `0x8016DCA0` and frees when the delete
/// flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016ABE0`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8016AC34`.
/// - Table: slot `0` of `0x80329708` (word at `0x80329708`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `bl 0x8016DCA0(this, 0)`; a signed
///   `ble` on `flags` skips `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x8016DCA0` expects.
///
/// # Confidence
/// medium - the `0x8016DCA0` destructor makes this the `0x8085`-less sibling of
/// `0x8016A4D0`; the class itself is unidentified.
pub unsafe fn fn_8016abe0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_DCA0, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Deleting destructor with no separate destroy call: only releases the heap
/// block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016AF50`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x8016AF8C`.
/// - Table: slot `0` of `0x803297E8` (word at `0x803297E8`), role unknown.
/// - Observed: `cmpi r3,0` and a signed `ble` on `flags` both skip the body;
///   `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A positive `flags` on a non-null `this` must denote a heap allocation.
///
/// # Confidence
/// medium - the two guards and the single call are literal; the absence of a
/// destroy call means the class has nothing else to release.
pub unsafe fn fn_8016af50(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Calls the object's stored `+0x0C` callback with the `+0x10` argument, caches
/// the result at `+0x14`, refreshes the object, and returns a boolean for the
/// cached value.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016B960`, extent `84` bytes, ending at `bclr 20,0` at
///   `0x8016B9B0`.
/// - Table: slot `1` of `0x80329770` (word at `0x80329774`), role unknown.
/// - Observed: `lwz r12,0x0C(this)`; `lwz r3,0x10(this)`; `bcctrl`;
///   `stw r3,0x14(this)`; `bl 0x8016B4D0(this)`; `lwz r3,0x14(this)` then
///   `neg`/`or`/`rlwinm 1,31,31` to produce `0`/`1`.
///
/// # Arguments
/// * `this` - object owning the callback and the argument word.
///
/// # Returns
/// `1` when the combined `word | -word` has bit 30 set (the compiler's boolean
/// test on a value that is expected to be a small integer), otherwise `0`.
///
/// # Safety
/// `this` must be live and `this + 0x0C` must hold the address of a function
/// taking the `+0x10` word in `r3`.
///
/// # Confidence
/// medium - the indirect call, both stores and the follow-up call are literal;
/// the callback's contract and the meaning of the cached word are inferred.
pub unsafe fn fn_8016b960(this: usize) -> u32 {
    let target = read_u32(this + 0x0C) as usize;
    let argument = read_u32(this + 0x10);
    let value = platform::call1(target, argument);
    write_u32(this + 0x14, value);
    platform::call1(0x8016_B4D0, this as u32);
    let cached = read_u32(this + 0x14);
    let combined = cached | cached.wrapping_neg();
    (combined >> 30) & 1
}

/// Deleting destructor: destroys through `0x8016B440` and releases through
/// `0x8016B4B0` when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016B9C0`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8016BA14`.
/// - Table: slot `0` of `0x8032975C` (word at `0x8032975C`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `bl 0x8016B440(this, 0)`; a signed
///   `ble` on `flags` skips `bl 0x8016B4B0(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x8016B440` expects.
///
/// # Confidence
/// medium - the guards and both callees are literal; `0x8016B4B0` is the
/// class's own release helper rather than the `0x802B9280` allocator.
pub unsafe fn fn_8016b9c0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_B440, this as u32, 0);
        if flags > 0 {
            platform::call1(0x8016_B4B0, this as u32);
        }
    }
    this as u32
}

/// Releases the object's `+0x10` member block and any owner saved at its
/// `+0x18`, then clears the member pointer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016BE80`, extent `100` bytes, ending at `bclr 20,0` at
///   `0x8016BEE0`.
/// - Table: slot `2` of `0x8032975C` (word at `0x80329764`), role unknown.
/// - Observed: `lwz r4,0x10(this)` and a null guard; `lwz r31,0x18(r4)`;
///   `bl 0x802B7680(r4)`; `stw 0,0x10(this)`; when `r31` is non-zero,
///   `bl 0x802B8F70(r31, 0)`.
///
/// # Arguments
/// * `this` - object owning the member block.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// A non-null `+0x10` member must be a block `0x802B7680` can release, with a
/// readable word at `+0x18`.
///
/// # Confidence
/// medium - the load order, null guards and both calls are literal; the
/// `+0x18` owner word's role is inferred.
pub unsafe fn fn_8016be80(this: usize) {
    let member = read_u32(this + 0x10) as usize;
    if member != 0 {
        let owner = read_u32(member + 0x18);
        platform::call1(0x802B_7680, member as u32);
        write_u32(this + 0x10, 0);
        if owner != 0 {
            platform::call2(0x802B_8F70, owner, 0);
        }
    }
}

/// Deleting destructor: destroys through `0x802BA500` and frees when the delete
/// flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016C130`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8016C184`.
/// - Table: slot `0` of `0x80329730` (word at `0x80329730`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `bl 0x802BA500(this, 0)`; a signed
///   `ble` on `flags` skips `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x802BA500` expects.
///
/// # Confidence
/// medium - the guard, both callees and the sign test are literal; the class
/// behind the table is unidentified.
pub unsafe fn fn_8016c130(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x802B_A500, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Allocates a `0x1C`-byte object from the current heap and installs vtable
/// `0x8035FC50`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016C270`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x8016C2A8`.
/// - Table: slot `1` of `0x80329798` (word at `0x8032979C`), role unknown.
/// - Observed: `li r3,28`; `lwz r4,0xFFFF9DE0(r13)` (absolute `0x80429460`,
///   the heap handle); `bl 0x802B9220`; when the result is non-zero,
///   `stw 0x8035FC50,0(r3)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The heap at `0x80429460` must be initialised.
///
/// # Confidence
/// medium - the size, heap slot, allocator and vtable are literal; the class
/// whose vtable is installed is unidentified.
pub unsafe fn fn_8016c270() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x1C, heap);
    if object != 0 {
        write_u32(object as usize, 0x8035_FC50);
    }
    object
}

/// Allocates a `0x9038`-byte object from the current heap and installs vtable
/// `0x8034FC20`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016C2C0`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x8016C2FC`.
/// - Table: slot `1` of `0x803297AC` (word at `0x803297B0`), role unknown.
/// - Observed: `lis r3,1` / `addi r3,r3,-28616` (size `0x9038`);
///   `lwz r4,0xFFFF9DE0(r13)` (absolute `0x80429460`); `bl 0x802B9220`; when
///   the result is non-zero, `stw 0x8034FC20,0(r3)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The heap at `0x80429460` must be initialised.
///
/// # Confidence
/// medium - the size, heap slot, allocator and vtable are literal; the class
/// whose vtable is installed is unidentified.
pub unsafe fn fn_8016c2c0() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x9038, heap);
    if object != 0 {
        write_u32(object as usize, 0x8034_FC20);
    }
    object
}

/// Allocates a `0x8B4`-byte object from the current heap and installs vtable
/// `0x8034FC38`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016C310`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x8016C348`.
/// - Table: slot `1` of `0x803297C0` (word at `0x803297C4`), role unknown.
/// - Observed: `li r3,2228` (`0x8B4`); `lwz r4,0xFFFF9DE0(r13)` (absolute
///   `0x80429460`); `bl 0x802B9220`; when the result is non-zero,
///   `stw 0x8034FC38,0(r3)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The heap at `0x80429460` must be initialised.
///
/// # Confidence
/// medium - the size, heap slot, allocator and vtable are literal; the class
/// whose vtable is installed is unidentified.
pub unsafe fn fn_8016c310() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x8B4, heap);
    if object != 0 {
        write_u32(object as usize, 0x8034_FC38);
    }
    object
}

/// Allocates a `0x24`-byte object from the current heap and installs vtable
/// `0x8034FC68`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8016C360`, extent `60` bytes, ending at `bclr 20,0` at
///   `0x8016C398`.
/// - Table: slot `1` of `0x803297D4` (word at `0x803297D8`), role unknown.
/// - Observed: `li r3,36`; `lwz r4,0xFFFF9DE0(r13)` (absolute `0x80429460`);
///   `bl 0x802B9220`; when the result is non-zero, `stw 0x8034FC68,0(r3)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The heap at `0x80429460` must be initialised.
///
/// # Confidence
/// medium - the size, heap slot, allocator and vtable are literal; the class
/// whose vtable is installed is unidentified.
pub unsafe fn fn_8016c360() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x24, heap);
    if object != 0 {
        write_u32(object as usize, 0x8034_FC68);
    }
    object
}

/// Deleting destructor for an object with an embedded sub-object at `+0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x80175440`, extent `108` bytes, ending at `bclr 20,0` at
///   `0x801754A8`.
/// - Table: slot `0` of `0x8032B088` (word at `0x8032B088`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `addic. r3,r3,0x24` forms
///   `this + 0x24` and sets `cr0`; a `beq` skips `bl 0x8018A4B0(this+0x24, 0)`;
///   then `bl 0x80184C00(this, 0)`; a signed `ble` on `flags` skips
///   `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be a live object; the `+0x24` sub-object and the
/// class destructor at `0x80184C00` must accept the receiver.
///
/// # Confidence
/// medium - the `addic.` test is transcribed literally (it can only skip the
/// sub-object destructor for an address that is exactly `0`); the two
/// destructors' roles are inferred.
pub unsafe fn fn_80175440(this: usize, flags: i32) -> u32 {
    if this != 0 {
        let sub_object = this.wrapping_add(0x24);
        if sub_object != 0 {
            platform::call2(0x8018_A4B0, sub_object as u32, 0);
        }
        platform::call2(0x8018_4C00, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Deleting destructor that clears the vtable first and releases the two
/// optional blocks at `+0x18` and `+0x14`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x8017D740`, extent `140` bytes, ending at `bclr 20,0` at
///   `0x8017D7C8`.
/// - Table: slot `0` of `0x8032B000` (word at `0x8032B000`), role unknown.
/// - Observed: `cmpi r3,0` guards the body; `stw 0x8032AFF8,0(r3)`; for each
///   of `+0x18` and `+0x14`, a non-zero block is passed to
///   `bl 0x801D5550(*(0x80378008), block)`; a signed `ble` on `flags` skips
///   `bl 0x802B9280(this)`; `mr r3,this`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; values above zero request the heap release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// The two optional blocks must belong to the allocator held at `0x80378008`;
/// a non-null `this` must be a live object of the destructor's class.
///
/// # Confidence
/// medium - the vtable word, both guarded frees, their order and the delete
/// flag are literal; the class and the allocator's role are inferred.
pub unsafe fn fn_8017d740(this: usize, flags: i32) -> u32 {
    if this != 0 {
        let first = read_u32(this + 0x18);
        write_u32(this, 0x8032_AFF8);
        if first != 0 {
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, first);
        }
        let second = read_u32(this + 0x14);
        if second != 0 {
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, second);
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}
