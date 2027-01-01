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
//! `generated.rs` adapter or `#[no_mangle]` symbol. Lane P32 staged the `l09`
//! leaf slice: one four-byte `blr` leaf at `0x8014ABF0`
//! (`work/phase15/lane-P32.md`). Lane P48 adds the `r14` unreferenced starts in
//! this range: `0x8017E0C0` and the two empty leaves `0x80172DD0`/`0x8017391C`
//! (`work/phase15/lane-P48.md`). Lane P94 adds ten starts from the deferred
//! pool `work/phase15/deferred/d05.tsv` between `0x8014A410` and `0x80169A30`
//! (`work/phase15/lane-P94.md`).

use crate::game::layouts::{Obj80160ae0Dst, Obj8016a540Out};
use crate::game::layouts::{Obj801639a0Base, Obj801648b0Table, Obj80164d60Pool, Obj80164d60Table, Obj8016aa70From, Obj8016aa70Out, Obj8016aa70To, Obj8017d7d0Array, Obj8017d7d0Base, Obj8017d920Base, Obj801848f0Record};
use crate::game::layouts::{Obj80159630Base, Obj80160ae0, Obj80160ae0Target, Obj80163b00, Obj80163b00BoundsPtr, Obj80163b00CameraPtr, Obj8016f050Arg4, Obj80170a00, Obj80170a90, Obj80170b40, Obj8017fab0ResSetPtr};
use crate::game::layouts::{DWarningManager, DaYoshi, Obj80123a10, Obj8014a410, Obj8014adb0, Obj8014fcc0Owner, Obj80152130, Obj80154470, Obj80158e10, Obj80159630, Obj80159630First, Obj80159630Second, Obj80159630Source, Obj80159d50, Obj80159dc0, Obj80159de0, Obj80159e00, Obj8015a610Object, Obj8015a810, Obj8015b150, Obj8015b1c0, Obj8015b1e0, Obj8015b200, Obj8015bc90, Obj8015bc90Object, Obj8015cd90, Obj8015cd90State, Obj8015d160Sub, Obj8015d730Sub, Obj8015dad0Source, Obj8015dc40, Obj8015dcb0, Obj8015dcd0, Obj8015dcf0, Obj80163390, Obj801639a0, Obj80165780, Obj80165780Target, Obj80168de0, Obj80169a30, Obj80169a30Slot, Obj8016a540, Obj8016ac40, Obj8016ac80, Obj8016b960, Obj8016be80, Obj8016be80Member, Obj8016c070, Obj8016c110, Obj8016d820, Obj8016d820Source, Obj8016d9a0, Obj8016f050, Obj8016f840, Obj8016f870, Obj80170d30, Obj80170d80, Obj80170e60, Obj80170f40, Obj80171420, Obj80173d90, Obj8017d110, Obj8017d110Arg6, Obj8017d740, Obj8017d7d0, Obj8017d7d0Record, Obj8017d7d0Source, Obj8017d920Entry, Obj8017dae0, Obj8017dae0Anim, Obj8017dae0Block, Obj8017dae0Pane, Obj8017dae0Res, Obj8017dae0Target, Obj8017e420Arg4, Obj8017f560, Obj8017fab0, Obj8017fab0Buf, Obj8017fab0Mem, Obj8017fab0Pane, Obj8017fab0Sec, Obj8017fdc0, Obj8017fdc0Entry, Obj8017ff10, Obj801848f0, Obj801848f0Info};
use crate::platform::{self, read_f32, read_u8, read_u16, read_u32, write_f32, write_u8, write_u16, write_u32, GuestLocal, call0, call1, call2, call3, call4, call5, call6, call7};
use crate::runtime::cpp::{ptmf_scall, Descriptor};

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
pub unsafe fn call_ptmf_scall_8014a660(object: usize, receiver: usize) -> u32 {
    let (target, adjusted) =
        crate::runtime::cpp::ptmf_scall_target(receiver, Descriptor::new(object + 0x0C));
    crate::platform::call3(target & !3, adjusted as u32, receiver as u32, object as u32)
}

/// The saved link register can alias the vtable word read by __ptmf_scall.
///
/// # Safety
/// As for `call_ptmf_scall_8014a660`, with a writable guest LR save slot.
pub unsafe fn call_ptmf_scall_8014a660_with_lr(object: usize, receiver: usize, lr: u32) -> u32 {
    let saved_lr = crate::platform::GuestLocal::at_frame(0x14, lr);
    let _ = saved_lr.as_ptr();
    call_ptmf_scall_8014a660(object, receiver)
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
pub unsafe fn decrement_counters_and_tick_8014adb0(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj8014adb0::at(base);
    let first = base_view.unk_514();
    if first != 0 {
        base_view.set_unk_514(first - 1);
    }
    let second = base_view.unk_51c();
    if second != 0 {
        base_view.set_unk_51c(second - 1);
    }
    platform::call1(0x8014_AC10, this);
    platform::call1(0x800B_8110, this.wrapping_add(0x520));
    let vtable = base_view.unk_3f8() as usize;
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
pub unsafe fn remove_mdl_callback_and_bmdl_80169ef0(this: usize) {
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
pub unsafe fn play_bmdl_and_calc_blend_80169f40(this: usize) {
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
pub unsafe fn clear_then_release_8016a4d0(this: usize, flags: i32) -> u32 {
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
pub unsafe fn clear_then_release_8016abe0(this: usize, flags: i32) -> u32 {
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
pub unsafe fn release_if_flagged_8016af50(this: usize, flags: i32) -> u32 {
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
/// `1` when the cached word is not zero (the sign bit of `word | -word`),
/// otherwise `0`.
///
/// # Safety
/// `this` must be live and `this + 0x0C` must hold the address of a function
/// taking the `+0x10` word in `r3`.
///
/// # Confidence
/// medium - the indirect call, both stores and the follow-up call are literal;
/// the callback's contract and the meaning of the cached word are inferred.
pub unsafe fn invoke_callback_test_bit_8016b960(this: usize) -> u32 {
    let obj8016b960 = Obj8016b960::at(this);
    let target = obj8016b960.callback_target() as usize;
    let argument = obj8016b960.callback_arg();
    let value = platform::call1(target, argument);
    obj8016b960.set_callback_result(value);
    platform::call1(0x8016_B4D0, this as u32);
    let cached = obj8016b960.callback_result();
    // observed 0x8016B998..0x8016B9A0: the sign of `cached | -cached`.
    (cached != 0) as u32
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
pub unsafe fn clear_then_release_8016b9c0(this: usize, flags: i32) -> u32 {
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
pub unsafe fn release_member_and_owner_8016be80(this: usize) {
    let obj8016be80 = Obj8016be80::at(this);
    let member = obj8016be80.unk_10() as usize;
    let member_view = Obj8016be80Member::at(member);
    if member != 0 {
        let owner = member_view.unk_18();
        platform::call1(0x802B_7680, member as u32);
        obj8016be80.set_unk_10(0);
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
pub unsafe fn clear_then_release_8016c130(this: usize, flags: i32) -> u32 {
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
pub unsafe fn create_object_1c_8016c270() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x1C, heap);
    if object != 0 {
        write_u32(object as usize, 0x8034_FC50);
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
pub unsafe fn create_object_9038_8016c2c0() -> u32 {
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
pub unsafe fn create_object_8b4_8016c310() -> u32 {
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
pub unsafe fn create_object_24_8016c360() -> u32 {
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
pub unsafe fn teardown_sub_then_release_80175440(this: usize, flags: i32) -> u32 {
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
pub unsafe fn release_owned_then_self_8017d740(this: usize, flags: i32) -> u32 {
    let obj8017d740 = Obj8017d740::at(this);
    if this != 0 {
        let first = obj8017d740.unk_18();
        obj8017d740.set_unk_0(0x8032_AFF8);
        if first != 0 {
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, first);
        }
        let second = obj8017d740.unk_14();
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

// ---------------------------------------------------------------------------
// Lane P12 (s12, `0x8014Bxxx..0x8015Fxxx`) - fifteen untabled starts.
//
// Slice s12 of the Phase 1.5 corpus. Every address below was checked against
// `work/dol/main.elf`: a zero word precedes it, it opens with `stwu r1`, and
// its extent was measured by recursive descent to its own `bclr 20,0`. The
// listings are in `work/phase15/laneP12-disasm/` and the report is
// `work/phase15/lane-P12.md`. No ledger row, adapter or `#[no_mangle]` name.
// ---------------------------------------------------------------------------

/// Calls a guest function `u32 -> f32` (the animation-frame query shape).
unsafe fn lane_p12_call_u32_f32(addr: usize, a: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    function(a)
}

/// Calls a guest function `(f32, u32) -> u32` (the clip-threshold query shape).
unsafe fn lane_p12_call_f32_u32(addr: usize, a: f32, b: u32) -> u32 {
    let function = crate::platform::guest_fn!(addr, fn(f32, u32) -> u32);
    function(a, b)
}

// ---------------------------------------------------------------------------
// 0x8014B2C0 - allocate the WorldMap player actor and run its constructor
// ---------------------------------------------------------------------------

/// Allocates a `0x17C8`-byte WorldMap player actor and runs its constructor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014B2C0`.
/// - Address: `0x8014B2C0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8014B2EC`; the constructor `0x8014B2F0` follows immediately.
/// - Table: slot `51` of `0x8032663C` (word at `0x80326708`), a 52-slot run.
/// - Observed: `li r3,0x17C8`; `bl 0x801628C0` (the shared allocator);
///   `cmpi r3,0` + `bc 12,2` skip the constructor when allocation failed;
///   `bl 0x8014B2F0(allocated)`; the epilogue returns whatever `r3` holds, so
///   a failed allocation returns `0` and a successful one returns the
///   constructor's result.
///
/// # Arguments
/// None - the size is the literal `0x17C8`.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` returned null.
///
/// # Safety
/// The guest heap used by `0x801628C0` must be initialised; the constructor
/// `0x8014B2F0` requires a writable `0x17C8`-byte block.
///
/// # Confidence
/// high - the size, allocator, null guard and pass-through return are literal;
/// the constructor is the already-translated `wm_player_init`.
pub unsafe fn create_object_17c8_8014b2c0() -> u32 {
    let object = platform::call1(0x8016_28C0, 0x17C8);
    if object != 0 {
        platform::call1(0x8014_B2F0, object)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8014F3E0 - re-seed the lift timer, or commit the attachment on a stall
// ---------------------------------------------------------------------------

/// Re-seeds the attachment lift timer, or commits the attachment when the
/// requested angle does not advance past the current one.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014F3E0`.
/// - Address: `0x8014F3E0`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8014F464`; two zero words then `0x8014F470` follow.
/// - Table: word at `0x80326740` (single pointer site in slice s12), role
///   unknown.
/// - Observed: `lwz r0,0x1524(this)`; when it is zero the body calls
///   `0x8014ED00(this, 0x80376E88)` and returns. Otherwise it reads the signed
///   halfword `+0x102`, passes it through `0x802DE514`, then calls virtual slot
///   `+0x444` of the `+0x60` vtable with `(this, byte +0x1540)`, sign-extends
///   the result, passes it through `0x802DE514` again, and only when the new
///   angle is not greater than the first (`cmp` + `bc 12,1`) calls
///   `0x8014F470(this)`.
///
/// # Arguments
/// * `this` - WorldMap player actor (r3): `+0x14D8` target, `+0x1524`
///   secondary-target slot, `+0x1540` variant byte.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live actor; when `+0x1524` is non-zero the `+0x60` vtable
/// must carry a callable `+0x444` slot.
///
/// # Confidence
/// medium - every load, branch and call is literal; the angle slots and the
/// "stalled" meaning of the compare are inferred from the attach cluster.
pub unsafe fn start_yoshi_eat_when_turned_8014f3e0(this: usize) {
    let da_yoshi = DaYoshi::at(this);
    if da_yoshi.unk_1524() == 0 {
        platform::call2(0x8014_ED00, this as u32, 0x8037_6E88);
    } else {
        let current = platform::call1(
            0x802D_E514,
            ((da_yoshi.as_da_pl_base().as_d_actor().as_d_base_actor().angle().y() as u16) as i16) as i32 as u32,
        );
        let vtable = da_yoshi.as_da_pl_base().unk_60() as usize;
        let requested = platform::call2(
            read_u32(vtable + 0x444) as usize,
            this as u32,
            da_yoshi.unk_1540() as u32,
        );
        let wrapped = platform::call1(
            0x802D_E514,
            (requested as u16 as i16) as i32 as u32,
        );
        if (wrapped as i32) <= (current as i32) {
            platform::call1(0x8014_F470, this as u32);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8014FBC0 - animation-frame gate for the attach lift/settle step
// ---------------------------------------------------------------------------

/// Counts the target animation down from nine frames, then runs the lift step
/// and chooses between settle and range check from a ten-frame query.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014FBC0`.
/// - Address: `0x8014FBC0`, extent `144` bytes, ending at the `bclr 20,0` at
///   `0x8014FC4C`; the next body starts at `0x8014FC50`.
/// - Table: word at `0x80326770` (single pointer site in slice s12), role
///   unknown.
/// - Observed: `0x80168080(target + 0x60)` returns the frame in `f1`;
///   `9.0f - frame` is converted with `fctiwz` and stored at `+0x1530` only
///   when the unsigned result is at most nine (`cmpli 9` + `bc 12,1`);
///   `0x8014F290(this)` returning non-zero ends the body; otherwise
///   `0x801690E0(target + 0x60, 10.0f)` selects `0x8014F590(this)` when
///   non-zero and `0x8014FAD0(this)` when zero.
///
/// # Arguments
/// * `this` - WorldMap player actor (r3) with the target at `+0x14D8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and the target at `+0x14D8` must be live, and the target's `+0x60`
/// animation holder must be readable.
///
/// # Confidence
/// medium - the float constants were read from `0x8042DAAC` (9.0) and
/// `0x8042DA54` (10.0), and every branch is literal; the countdown's displayed
/// meaning is inferred.
pub unsafe fn update_yoshi_eat_big_action_8014fbc0(this: usize) {
    let da_yoshi = DaYoshi::at(this);
    let anim = da_yoshi.unk_14d8();
    let frame = lane_p12_call_u32_f32(0x8016_8080, anim + 0x60);
    let count = (platform::read_f32(0x8042_DAAC) - frame) as i32;
    if (count as u32) <= 9 {
        da_yoshi.set_unk_1530(count as u32);
    }
    if platform::call1(0x8014_F290, this as u32) != 0 {
        return;
    }
    let anim = da_yoshi.unk_14d8() + 0x60;
    if lane_p12_call_f32_u32(0x8016_90E0, platform::read_f32(0x8042_DA54), anim) != 0 {
        platform::call1(0x8014_F590, this as u32);
    } else {
        platform::call1(0x8014_FAD0, this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8014FCC0 - clear the attach state at the end of the target animation
// ---------------------------------------------------------------------------

/// Clears the attach state once the target's animation passes eight and nine
/// frames, and resets the attachment phase at the clip end.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014FCC0`.
/// - Address: `0x8014FCC0`, extent `156` bytes, ending at the `bclr 20,0` at
///   `0x8014FD58`; one zero word then `0x8014FD60` follow.
/// - Table: word at `0x8032677C` (single pointer site in slice s12), role
///   unknown.
/// - Observed: `0x80168080(target + 0x60)` compared against `8.0f` with
///   `fcmpo` + `bc 4,0`, so only a frame below eight calls `0x80151AC0(this)`;
///   then `0x801690E0(target + 0x60, 9.0f)` non-zero calls
///   `0x80056CB0(this, 176)` and stores `0` at `target + 0x294`; finally
///   `0x80169020(target + 0x60)` non-zero calls
///   `0x8014ED00(this, 0x80376E88)`.
///
/// # Arguments
/// * `this` - WorldMap player actor (r3) with the target at `+0x14D8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and the target at `+0x14D8` must be live; the target's animation
/// holder and the owner word at `+0x294` must be readable/writable.
///
/// # Confidence
/// medium - the constants (`8.0f` at `0x8042DA74`, `9.0f` at `0x8042DAAC`) and
/// all three calls are literal; the state-bit roles are inferred.
pub unsafe fn update_yoshi_eat_fail_action_8014fcc0(this: usize) {
    let da_yoshi = DaYoshi::at(this);
    let anim = da_yoshi.unk_14d8() + 0x60;
    let frame = lane_p12_call_u32_f32(0x8016_8080, anim);
    if frame < platform::read_f32(0x8042_DA74) {
        platform::call1(0x8015_1AC0, this as u32);
    }
    let anim = da_yoshi.unk_14d8() + 0x60;
    if lane_p12_call_f32_u32(0x8016_90E0, platform::read_f32(0x8042_DAAC), anim) != 0 {
        platform::call2(0x8005_6CB0, this as u32, 176);
        let owner = da_yoshi.unk_14d8() as usize;
        let owner_view = Obj8014fcc0Owner::at(owner);
        owner_view.set_unk_294(0);
    }
    let anim = da_yoshi.unk_14d8() + 0x60;
    if platform::call1(0x8016_9020, anim) != 0 {
        platform::call2(0x8014_ED00, this as u32, 0x8037_6E88);
    }
}

// ---------------------------------------------------------------------------
// 0x801522B0 - route a candidate event to consider/select while idle
// ---------------------------------------------------------------------------

/// Routes a candidate event to the consider or select helper while the
/// controlled player is idle, then sets status bit `0x02` on success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801522B0`.
/// - Address: `0x801522B0`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x80152358`; two zero words then `0x80152360` follow.
/// - Table: word at `0x802F5834` (single pointer site in slice s12), role
///   unknown.
/// - Observed: `this + 4` is the owner passed to the player-state query
///   `0x8004DD00`; a non-zero answer returns. `lbz +0x2D(this)` is compared
///   with `0xF` and `0x10`: kind `0xF` calls `0x801501D0(owner, target)` and
///   kind `0x10` calls `0x801503E0(owner, *(target + 4))`; either non-zero
///   result ORs `0x02` into `target + 0xA1`.
///
/// # Arguments
/// * `this` - event/candidate wrapper (r3): owner pointer at `+0x04`, kind at
///   `+0x2D`.
/// * `target` - candidate record (r4): kind word at `+0x04`, status byte at
///   `+0xA1`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live with a readable `+0x04` owner; `target` must be a live
/// record whose `+0xA1` byte is writable.
///
/// # Confidence
/// medium - the two kind values, the owner load and both callees are literal;
/// the "idle"/"selected" roles come from `0x8004DD00` and the interaction
/// module's names for `0x801501D0`/`0x801503E0`.
pub unsafe fn mark_target_on_kind_match_801522b0(this: usize, target: usize) {
    let obj80123a10 = Obj80123a10::at(this);
    let target_view = Obj80123a10::at(target);
    let owner = obj80123a10.actor();
    if platform::call1(0x8004_DD00, owner) != 0 {
        return;
    }
    let kind = obj80123a10.unk_2d();
    if kind == 0x0F && platform::call2(0x8015_01D0, owner, target as u32) != 0 {
        target_view.set_unk_a1(target_view.unk_a1() | 0x02);
    } else if kind == 0x10 {
        let candidate = target_view.actor();
        if platform::call2(0x8015_03E0, owner, candidate) != 0 {
            target_view.set_unk_a1(target_view.unk_a1() | 0x02);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80154470 - five-link +0x30 chain walker with a sixth-level recursion
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80154470`.
/// - Address: `0x80154470`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x80154548`; one zero word then `0x80154550` follows.
/// - Table: slot `7` of `0x803271C4` (word at `0x803271E0`), an 11-slot run.
/// - Observed: five repetitions of `lwz r3,0x30(r31)`, `lwz r12,0(r3)`,
///   `lwz r12,0x0C(r12)`, `bcctr` with `r3 = child`; a non-zero answer jumps
///   to the common tail with `r31` still the parent, a zero answer does
///   `lwz r31,0x30(r31)` and continues. After the fifth zero answer
///   `lwz r3,0x30(r31)` + `bl 0x80154550` replaces `r31`; the tail calls
///   `0x8015F930(r31)` and returns its `r3`.
///
/// # Arguments
/// * `this` - head of the `+0x30` object chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving parent or recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a valid first-word
/// vtable and a callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the sixth-level `0x80154550` call and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_ancestor_number_80154470(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj80154470::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + 0x0C) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj80154470::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj80154470::at(parent).unk_30();
        platform::call1(0x8015_4550, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

// ---------------------------------------------------------------------------
// 0x801576E0 - allocate a 0x5A4-byte object and run its constructor
// ---------------------------------------------------------------------------

/// Allocates a `0x5A4`-byte object and runs its constructor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801576E0`.
/// - Address: `0x801576E0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8015770C`; the constructor `0x80157710` follows immediately.
/// - Table: slot `18` of `0x803272D8` (word at `0x80327320`), a 19-slot run.
/// - Observed: `li r3,0x5A4`; `bl 0x801628C0`; `cmpi r3,0` + `bc 12,2` skip
///   the constructor when allocation failed; `bl 0x80157710(allocated)`; the
///   epilogue returns `r3`, so a failed allocation returns `0`.
///
/// # Arguments
/// None - the size is the literal `0x5A4`.
///
/// # Returns
/// The new object, or `0` when the allocator returned null.
///
/// # Safety
/// The guest heap used by `0x801628C0` must be initialised; the constructor
/// requires a writable `0x5A4`-byte block.
///
/// # Confidence
/// medium - the size, allocator, guard and pass-through return are literal;
/// the class behind `0x80157710` is untabled and unidentified.
pub unsafe fn create_object_5a4_801576e0() -> u32 {
    let object = platform::call1(0x8016_28C0, 0x05A4);
    if object != 0 {
        platform::call1(0x8015_7710, object)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80157810 - free-only deleting destructor
// ---------------------------------------------------------------------------

/// Releases the object through `0x802B9280` when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80157810`.
/// - Address: `0x80157810`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8015784C`; the next body starts at `0x80157850`.
/// - Table: slot `0` of `0x803277C0` (word at `0x803277C0`), a 4-slot run.
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `cmpi r4,0` +
///   `bc 4,1` skip a non-positive `flag`; `bl 0x802B9280(this)`; `mr r3,r31`;
///   `bclr 20,0`. There is no separate destructor call.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `flag` - positive values release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A positive `flag` on a non-null `this` must denote a heap block
/// `0x802B9280` can release.
///
/// # Confidence
/// high - both guards, the single call and the `r31` return are literal.
pub unsafe fn release_if_flagged_80157810(this: usize, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

// ---------------------------------------------------------------------------
// 0x8015A2B0 - compare the part after ':' of the virtual name and the argument
// ---------------------------------------------------------------------------

/// Compares the value after the last `':'` of the virtual name with the part
/// after the first `':'` of the argument string.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A2B0`.
/// - Address: `0x8015A2B0`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8015A334`; one zero word then `0x8015A340` follows.
/// - Table: slot `5` of `0x80327988` (word at `0x8032799C`), an 11-slot run.
/// - Observed: `0x802E1C40(object, ':')`; a hit moves the split point one
///   past the colon. Virtual slot `+0x20` of `this` supplies the name;
///   `0x802E1C40(name, ':')` is followed by `+1` unconditionally;
///   `0x802E1AB4` (`strcmp`) then compares that position with the split point.
///   The result is `1` when `strcmp` returned zero, else `0`.
///
/// # Arguments
/// * `this` - container whose virtual slot `+0x20` returns the name (r3).
/// * `object` - C string searched for `':'` (r4).
///
/// # Returns
/// `1` when the suffixes are equal, otherwise `0`.
///
/// # Safety
/// `this` must carry a valid vtable and `object`/the name must be live C
/// strings.
///
/// # Confidence
/// medium - the colon searches, virtual slot and equality test are literal;
/// the name-matching role is inferred from the `strchr`/`strcmp` sequence.
pub unsafe fn name_suffix_matches_8015a2b0(this: usize, object: u32) -> u32 {
    let split = {
        let colon = platform::call2(0x802E_1C40, object, 0x3A);
        if colon != 0 {
            colon.wrapping_add(1)
        } else {
            object
        }
    };
    let vtable = read_u32(this) as usize;
    let name = platform::call1(read_u32(vtable + crate::game::vslot::SF_STATE_IDC_D_GAME_DISPLAY_C_GET_NAME) as usize, this as u32);
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, colon.wrapping_add(1), split);
    u32::from(compared == 0)
}

// ---------------------------------------------------------------------------
// 0x8015A580 - destroy the +0x208 and +0x70 sub-objects and optionally free
// ---------------------------------------------------------------------------

/// Destroys the embedded `+0x208`/`+0x70` sub-objects and optionally frees the
/// object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A580`.
/// - Address: `0x8015A580`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x8015A600`; two zero words then `0x8015A610` follow.
/// - Table: slot `16` of `0x80327D38` (word at `0x80327D78`), an 18-slot run.
/// - Observed: a null `this` skips the body. `addic. r0,r3,0x208` (repeated
///   once) and `addic. r3,r0,24` guard `0x8015F9F0(this + 0x220, 0)`;
///   `0x800C89A0(this + 0x70, -1)` and `0x8006C490(this, 0)` follow; then a
///   positive `flag` calls `0x80162920(this)`. The result is `this` from `r30`.
///
/// # Arguments
/// * `this` - object being destroyed (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x208` and `+0x70`
/// sub-objects accept the destructor calls.
///
/// # Confidence
/// medium - every offset and call is literal; the redundant `addic.` null
/// tests are kept, and the sub-object roles are inferred.
pub unsafe fn pausewindow_dt(this: usize, flag: i32) -> u32 {
    let this = this as u32;
    if this != 0 {
        let sub_object = this.wrapping_add(0x208);
        if sub_object != 0 && sub_object.wrapping_add(24) != 0 {
            platform::call2(0x8015_F9F0, sub_object.wrapping_add(24), 0);
        }
        platform::call2(0x800C_89A0, this.wrapping_add(0x70), 0xFFFF_FFFF);
        platform::call2(0x8006_C490, this, 0);
        if flag > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8015A810 - tear down both embedded sub-objects and return true
// ---------------------------------------------------------------------------

/// Tears down the `+0x208` and `+0x70` sub-objects when both ready bytes are
/// set, then returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A810`.
/// - Address: `0x8015A810`, extent `112` bytes, ending at the `bclr 20,0` at
///   `0x8015A87C`; the next body starts at `0x8015A880`.
/// - Table: slot `6` of `0x80327D38` (word at `0x80327D50`), an 18-slot run.
/// - Observed: `lbz +0x290` and `lbz +0x291` must both be non-zero;
///   `lwzu r12,0x208(this)` then calls vtable slot `+0x10` with
///   `r3 = this + 0x208`; `bl 0x800C9560(this + 0x70)`; `lwz r12,0x78(this)`
///   then calls slot `+0x10` with `r3 = this + 0x70`; `li r3,1` returns.
///
/// # Arguments
/// * `this` - object owning the two embedded sub-objects (r3).
///
/// # Returns
/// `1`.
///
/// # Safety
/// When both bytes are set, `this + 0x208` and the word at `this + 0x78` must
/// hold valid vtables with a callable `+0x10` slot.
///
/// # Confidence
/// medium - every load, slot and store is literal; the second sub-object's
/// vtable at `+0x78` (rather than at its own base `+0x70`) is kept as
/// observed, and the ready-byte roles are inferred.
pub unsafe fn pausewindow_execute(this: usize) -> u32 {
    let obj8015a810 = Obj8015a810::at(this);
    if obj8015a810.unk_290() != 0 && obj8015a810.unk_291() != 0 {
        let sub_object = this + 0x208;
        let vtable = read_u32(sub_object) as usize;
        platform::call1(read_u32(vtable + crate::game::vslot::S_FSTATE_MGR_EXECUTE_STATE) as usize, sub_object as u32);
        platform::call1(0x800C_9560, (this + 0x70) as u32);
        let vtable = obj8015a810.unk_78() as usize;
        platform::call1(read_u32(vtable + crate::game::vslot::LYT_BASE_COPY_TRANSLATED_MATRIX) as usize, (this + 0x70) as u32);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8015B150 - admit a candidate when its +0x0C virtual returns zero
// ---------------------------------------------------------------------------

/// Admits an object whose virtual `+0x0C` returns zero and stores it at
/// `this + 0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015B150`.
/// - Address: `0x8015B150`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x8015B1AC`; the next body starts at `0x8015B1B0`.
/// - Table: slot `1` of `0x80327DE8` (word at `0x80327DEC`), a 3-slot run.
/// - Observed: `lwz r12,0(object)` / `lwz r12,0x0C(r12)` / `bcctr` with
///   `r3 = object`; when the answer is zero (`cmpi r3,0` + `bc 4,2` to the
///   false arm) the body does `stw object,0x0C(this)` and returns
///   `this + 4`; otherwise it returns `0`.
///
/// # Arguments
/// * `this` - container whose `+0x0C` word receives the object (r3).
/// * `object` - candidate object; its vtable slot `+0x0C` decides (r4).
///
/// # Returns
/// `this + 4` when the virtual returned zero, otherwise `0`.
///
/// # Safety
/// `object` must carry a valid vtable at `+0`, and `this` must be writable at
/// `+0x0C`.
///
/// # Confidence
/// medium - the slot, store, both returns and the inverted admission test are
/// literal; the predicate's meaning is inferred.
pub unsafe fn attach_child_if_accepted_8015b150(this: usize, object: u32) -> u32 {
    let obj8015b150 = Obj8015b150::at(this);
    let vtable = read_u32(object as usize) as usize;
    let admitted = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, object);
    if admitted == 0 {
        obj8015b150.set_unk_c(object);
        this.wrapping_add(4) as u32
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8015B8A0 - second copy of the ':'-suffix name comparison
// ---------------------------------------------------------------------------

/// Compares the value after the last `':'` of the virtual name with the part
/// after the first `':'` of the argument string.
///
/// Instruction-for-instruction twin of [`name_suffix_matches_8015a2b0`] at another slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015B8A0`.
/// - Address: `0x8015B8A0`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8015B924`; one zero word then `0x8015B930` follows.
/// - Table: slot `5` of `0x80328060` (word at `0x80328074`), an 11-slot run.
/// - Observed: `0x802E1C40(object, ':')` with the same one-past-the-colon
///   split, virtual slot `+0x20`, `0x802E1C40(name, ':')` + 1, then
///   `0x802E1AB4`; `1` is returned when `strcmp` returned zero.
///
/// # Arguments
/// * `this` - container whose virtual slot `+0x20` returns the name (r3).
/// * `object` - C string searched for `':'` (r4).
///
/// # Returns
/// `1` when the suffixes are equal, otherwise `0`.
///
/// # Safety
/// Same contract as [`name_suffix_matches_8015a2b0`].
///
/// # Confidence
/// medium - identical instruction sequence to [`name_suffix_matches_8015a2b0`] at a different
/// table slot; the name-matching role is inferred.
pub unsafe fn name_suffix_matches_8015b8a0(this: usize, object: u32) -> u32 {
    let split = {
        let colon = platform::call2(0x802E_1C40, object, 0x3A);
        if colon != 0 {
            colon.wrapping_add(1)
        } else {
            object
        }
    };
    let vtable = read_u32(this) as usize;
    let name = platform::call1(read_u32(vtable + crate::game::vslot::SF_STATE_IDC_PAUSEWINDOW_C_GET_NAME) as usize, this as u32);
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, colon.wrapping_add(1), split);
    u32::from(compared == 0)
}

// ---------------------------------------------------------------------------
// 0x8015C220 - free-only deleting destructor
// ---------------------------------------------------------------------------

/// Releases the object through `0x802B9280` when the delete flag is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015C220`.
/// - Address: `0x8015C220`, extent `64` bytes, ending at the `bclr 20,0` at
///   `0x8015C25C`; the next body starts at `0x8015C260`.
/// - Table: slot `0` of `0x80328250` (word at `0x80328250`), a 4-slot run.
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `cmpi r4,0` +
///   `bc 4,1` skip a non-positive `flag`; `bl 0x802B9280(this)`; `mr r3,r31`;
///   `bclr 20,0`. Same shape as [`release_if_flagged_80157810`], with no destructor call.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `flag` - positive values release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// A positive `flag` on a non-null `this` must denote a heap block
/// `0x802B9280` can release.
///
/// # Confidence
/// high - both guards, the single call and the `r31` return are literal.
pub unsafe fn release_if_flagged_8015c220(this: usize, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

// ---------------------------------------------------------------------------
// 0x8015F0A0 - third copy of the ':'-suffix name comparison
// ---------------------------------------------------------------------------

/// Compares the value after the last `':'` of the virtual name with the part
/// after the first `':'` of the argument string.
///
/// Instruction-for-instruction twin of [`name_suffix_matches_8015a2b0`] at another slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015F0A0`.
/// - Address: `0x8015F0A0`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8015F124`; one zero word then a `b 0x801B8620` thunk follows.
/// - Table: slot `5` of `0x803289EC` (word at `0x80328A00`), an 11-slot run.
/// - Observed: `0x802E1C40(object, ':')` with the one-past-the-colon split,
///   virtual slot `+0x20`, `0x802E1C40(name, ':')` + 1, then `0x802E1AB4`;
///   `1` is returned when `strcmp` returned zero.
///
/// # Arguments
/// * `this` - container whose virtual slot `+0x20` returns the name (r3).
/// * `object` - C string searched for `':'` (r4).
///
/// # Returns
/// `1` when the suffixes are equal, otherwise `0`.
///
/// # Safety
/// Same contract as [`name_suffix_matches_8015a2b0`].
///
/// # Confidence
/// medium - identical instruction sequence to [`name_suffix_matches_8015a2b0`] at a different
/// table slot; the name-matching role is inferred.
pub unsafe fn name_suffix_matches_8015f0a0(this: usize, object: u32) -> u32 {
    let split = {
        let colon = platform::call2(0x802E_1C40, object, 0x3A);
        if colon != 0 {
            colon.wrapping_add(1)
        } else {
            object
        }
    };
    let vtable = read_u32(this) as usize;
    let name = platform::call1(read_u32(vtable + crate::game::vslot::SF_STATE_IDC_D_SC_BOOT_C_GET_NAME) as usize, this as u32);
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, colon.wrapping_add(1), split);
    u32::from(compared == 0)
}

// ---------------------------------------------------------------------------
// 0x8017D7D0 - two-phase record builder (values array, then cleared records)
// ---------------------------------------------------------------------------

/// Builds a `+0x14` word array from the source's `+0x0C` count and then a
/// `+0x18` record array from its `+0x0E` count.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017D7D0`; reached from the
///   data word at `0x8032B004`.
/// - Address: `0x8017D7D0`, extent 328 bytes, ending at the `bclr 20,0` at
///   `0x8017D914`.
/// - Table: word at `0x8032B004` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `stw source,0x0C(this)` and `stw 0,0x14(this)`;
///   `lhz r6,0x0C(source)`; allocate `count << 2` through
///   `0x801D5540` and store it at `+0x14`; for each entry in the list at
///   `this+0x0C` load its `+0x14` offset table, add the offset to the entry
///   pointer and call virtual slot `+0x0C` on `r5` with `r4 = 0x74696D67`,
///   `r6 = 0`; store each result in the array; then allocate
///   `[source+0x0E] << 4` and store it at `+0x18`, save the count halfword at
///   `+0x1C`, zero it through `0x800046B4`, and clear every 16-byte record
///   (`+0/4/8` words, `+0xC` halfword, `+0xE` byte).
///
/// # Arguments
/// * `this` - owner of the two output arrays (r3).
/// * `source` - record header read for both counts (r4).
/// * `sink` - object whose virtual slot `+0x0C` converts an entry (r5).
///
/// # Returns
/// Nothing: the original leaves `r3` from the last loop compare and never
/// establishes a result, so one is not invented.
///
/// # Confidence
/// medium - both allocation sizes, every offset and the virtual slot are
/// literal; the meaning of the `0x74696D67` word and of the two arrays is
/// inferred from their use.
pub unsafe fn build_record_arrays_8017d7d0(this: u32, source: u32, sink: u32) {
    let obj8017d7d0 = Obj8017d7d0::at(this as usize);
    let source_view = Obj8017d7d0Source::at(source as usize);
    let values = source_view.value_count() as u32;
    obj8017d7d0.set_unk_c(source);
    obj8017d7d0.set_unk_14(0);
    if values != 0 {
        let allocator = read_u32(0x8037_8008);
        let array = platform::call2(0x801D_5540, allocator, (values << 2) & 0x0003_FFFC);
        obj8017d7d0.set_unk_14(array);
        if array != 0 {
            let base = obj8017d7d0.unk_c().wrapping_add(0x14);
            let mut index = 0u32;
            while index < read_u16(obj8017d7d0.unk_c() as usize + 0x0C) as u32 {
                let entry = base.wrapping_add(Obj8017d7d0Base::at((base as usize)).unk_0_by_4(index as usize));
                let vtable = read_u32(sink as usize);
                let method = read_u32(vtable as usize + 0x0C);
                let value = platform::call4(method as usize, sink, 0x7469_6D67, entry, 0);
                let dest = read_u32(this as usize + 0x14);
                Obj8017d7d0Array::at(dest as usize).set_unk_0_by_4(index as usize, value);
                index += 1;
            }
        }
    }
    let records = source_view.record_count() as u32;
    let allocator = read_u32(0x8037_8008);
    let array = platform::call2(0x801D_5540, allocator, records << 4);
    obj8017d7d0.set_unk_18(array);
    if array != 0 {
        let records = source_view.record_count() as u32;
        obj8017d7d0.set_unk_1c(records as u16);
        platform::call3(0x8000_46B4, array, 0, records << 4);
        let mut index = 0u32;
        while index < source_view.record_count() as u32 {
            let record = read_u32(this as usize + 0x18).wrapping_add(index << 4);
            let record_view = Obj8017d7d0Record::at(record as usize);
            if record != 0 {
                record_view.set_unk_0(0);
                record_view.set_unk_4(0);
                record_view.set_unk_e(0);
                record_view.set_unk_8(0);
                record_view.set_unk_c(0);
            }
            index += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8017D920 - attach every entry of the list at this+0x0C to an object
// ---------------------------------------------------------------------------

/// Walks the list at `this+0x0C` and lets virtual slots `+0x3C`/`+0x40` of
/// `object` accept each entry, recording accepted ones at `this+0x18`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017D920`; reached from the
///   data word at `0x8032B008`.
/// - Address: `0x8017D920`, extent 256 bytes, ending at the `bclr 20,0` at
///   `0x8017DA1C`.
/// - Table: word at `0x8032B008` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `lwz r6,0x0C(this)`; `r31 = list + [list+0x10]`; loop while
///   `index < u16[list+0x0E]`; add the word at `r31 + index*4` to the list
///   base; if the entry's `+0x15` byte is zero call virtual slot `+0x3C`,
///   else slot `+0x40`, both with `(r3,r4,r5) = (object, entry, r5)`; on a
///   non-zero result store `this` at `record+8`, the index halfword at
///   `record+0xC` and call `0x80184310` (first branch) or `0x80183500`
///   (second) with `(result, record)`.
///
/// # Arguments
/// * `this` - owner of the list and of the `+0x18` record array (r3).
/// * `object` - receiver of the two virtual slots (r4).
/// * `arg5` - forwarded unchanged as the virtual call's `r5`.
///
/// # Returns
/// The index reached by the final loop test (the count, or zero for an empty
/// list).
///
/// # Confidence
/// medium - the stride, count offset, both virtual slots and the two record
/// stores are literal; what the slots accept is inferred from the branch on
/// the entry's `+0x15` flag.
pub unsafe fn dispatch_entries_by_flag_8017d920(this: u32, object: u32, arg5: u32) -> u32 {
    let obj8017d7d0 = Obj8017d7d0::at(this as usize);
    let list = obj8017d7d0.unk_c();
    let list_view = Obj8017d7d0Source::at(list as usize);
    let base = list.wrapping_add(list_view.unk_10());
    let mut index = 0u32;
    while index < list_view.record_count() as u32 {
        let entry = list.wrapping_add(Obj8017d920Base::at((base as usize)).unk_0_by_4(index as usize));
        let entry_view = Obj8017d920Entry::at(entry as usize);
        let flag = entry_view.unk_15();
        let vtable = read_u32(object as usize);
        let method = read_u32(vtable as usize + if flag == 0 { 0x3C } else { 0x40 });
        let result = platform::call3(method as usize, object, entry, arg5);
        if result != 0 {
            let records = obj8017d7d0.unk_18();
            let record = records.wrapping_add(index << 4);
            Obj8017d7d0Record::at(record as usize).set_unk_8(this);
            Obj8017d7d0Record::at(record as usize).set_unk_c(index as u16);
            let records = obj8017d7d0.unk_18();
            let record = records.wrapping_add(index << 4);
            if flag == 0 {
                platform::call2(0x8018_4310, result, record);
            } else {
                platform::call2(0x8018_3500, result, record);
            }
        }
        index += 1;
    }
    index
}

// ---------------------------------------------------------------------------
// 0x8017E3C0 - destructor: base teardown, then optional heap release
// ---------------------------------------------------------------------------

/// Runs the base teardown at `0x801837D0` and optionally frees `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017E3C0`; reached from the
///   data word at `0x8032B010`.
/// - Address: `0x8017E3C0`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x8017E414`.
/// - Table: word at `0x8032B010` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `cmpi r3,0` guards the whole body; `li r4,0` then
///   `bl 0x801837D0`; `cmpi r4,0` with `ble` skipping `bl 0x802B9280`;
///   `mr r3,this` in the epilogue.
///
/// # Arguments
/// * `this` - object to tear down; null is accepted (r3).
/// * `deleting` - the heap release runs only when this is positive (r4).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the null guard, both calls and the delete test are literal.
pub unsafe fn clear_then_release_8017e3c0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8018_37D0, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8017E420 - virtual reset and 16-byte block hand-off
// ---------------------------------------------------------------------------

/// Calls virtual slot `+0x60`, then hands `0x801845A0`'s two-word result and a
/// `0x00FF00FF` tag to `0x8017F0B0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017E420`; reached from the
///   data word at `0x8032B110`.
/// - Address: `0x8017E420`, extent 112 bytes, ending at the `bclr 20,0` at
///   `0x8017E48C`.
/// - Table: word at `0x8032B110` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `lbz r0,0x50(r4)` and `rlwinm. r0,r0,29,31,31` gate the body on
///   bit `0x08`; `lwz r12,0(r3)` / `lwz r12,0x60(r12)` / `bcctr` with `r3`
///   unchanged; `lis r4,0xFF` / `addi r0,r4,0xFF` stores `0x00FF00FF` at
///   `r1+8`; `bl 0x801845A0` stores `r3` at `r1+0x10` and `r4` at `r1+0x14`;
///   `bl 0x8017F0B0` with `(r3,r4,r5) = (r1+0x10, this+0x4C, r1+8)`.
///
/// # Arguments
/// * `this` - object whose virtual slot `+0x60` is called (r3).
/// * `arg4` - object whose `+0x50` byte carries the `0x08` gate (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the virtual slot, gate bit, constant and stack layout are literal;
/// the two-word `0x801845A0` result is read through `guest_fn!` as `r3:r4`.
pub unsafe fn draw_layout_pane_outline_8017e420(this: u32, arg4: u32) {
    let arg4_view = Obj8017e420Arg4::at(arg4 as usize);
    if arg4_view.unk_50() & 0x08 != 0 {
        let vtable = read_u32(this as usize);
        let method = read_u32(vtable as usize + 0x60);
        platform::call1(method as usize, this);
        let result = platform::guest_fn!(0x8018_45A0, fn(u32) -> u64)(this);
        let words = GuestLocal::at_frame(0x10, [(result >> 32) as u32, result as u32]);
        let tag = GuestLocal::at_frame(8, 0x00FF_00FFu32);
        platform::call3(
            0x8017_F0B0,
            words.as_ptr() as u32,
            this.wrapping_add(0x4C),
            tag.as_ptr() as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8017F560 - destructor: drain the +0x0C linked list, then free
// ---------------------------------------------------------------------------

/// Drains the intrusive list at `this+0x0C`, releases its nodes through the
/// `0x80378008` allocator and optionally frees `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017F560`; reached from the
///   data word at `0x8032B218`.
/// - Address: `0x8017F560`, extent 168 bytes, ending at the `bclr 20,0` at
///   `0x8017F604`.
/// - Table: word at `0x8032B218` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `cmpi r3,0` guards the body; store `0x8032B210` at `+0`; the
///   list head is `[this+0x10]` and the sentinel `this+0x10`; each iteration
///   saves the node, advances the head, calls `0x8018A540(this+0x0C, &node)`
///   and `0x801D5550([0x80378008], node)`; then `0x8018A4B0(this+0x0C,0)`;
///   a positive `r4` calls `0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3).
/// * `deleting` - positive requests the heap release (r4).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the vtable word, list offsets, both calls and the delete flag are
/// literal.
pub unsafe fn free_list_then_release_8017f560(this: u32, deleting: i32) -> u32 {
    let obj8017f560 = Obj8017f560::at(this as usize);
    if this != 0 {
        obj8017f560.set_unk_0(0x8032_B210);
        let sentinel = this.wrapping_add(0x10);
        let mut node = obj8017f560.unk_10();
        while node != sentinel {
            let current = node;
            node = read_u32(node as usize);
            let slot = GuestLocal::at_frame(8, current);
            platform::call2(
                0x8018_A540,
                this.wrapping_add(0x0C),
                slot.as_ptr() as u32,
            );
            let allocator = read_u32(0x8037_8008);
            platform::call2(0x801D_5550, allocator, current);
        }
        platform::call2(0x8018_A4B0, this.wrapping_add(0x0C), 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8017FDC0 - build tagged objects from a resource's entry list
// ---------------------------------------------------------------------------

/// Scans a resource's entry list and builds one `0x20`-byte object per tagged
/// entry, inserting it into the list at `this+4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017FDC0`; reached from the
///   data word at `0x8032B248`.
/// - Address: `0x8017FDC0`, extent 328 bytes, ending at the `bclr 20,0` at
///   `0x8017FF04`.
/// - Table: word at `0x8032B248` (single pointer site in slice s14), role
///   unknown.
/// - Observed: `bl 0x8017E560(r4)` and return zero when it is zero; entries
///   start at `resource + u16[resource+0x0C]`, count is
///   `u16[resource+0x0E]`; a word satisfying `x + 0x8F9F0000 == 0x6931` and a
///   header word satisfying `x + 0xADB40000` in `{0x414E,0x5041,0x5649,
///   0x5643,0x4D43,0x5453,0x5450}` allocate `0x20` bytes through
///   `0x801D5540` and call `0x8017D700`, then virtual slot `+0x0C` with
///   `(object, entry, r5)`; a built object is inserted with
///   `0x8018A590(this+4, &object, built+4)`; the next entry is
///   `entry + u32[entry+4]`.
///
/// # Arguments
/// * `this` - list owner that receives the built objects (r3).
/// * `resource` - resource whose entry table is walked (r4).
/// * `arg5` - forwarded to the object's virtual initialiser (r5).
///
/// # Returns
/// The last object built (also re-inserted on later entries), or zero.
///
/// # Confidence
/// medium - the two magic tests, both list offsets, the allocation and the
/// virtual slot are literal; the tags are the NW4R `RLAN`/`RLPA`/`RLVI`/
/// `RLVC`/`RLMC`/`RLTS`/`RLTP` section words.
pub unsafe fn build_entries_by_kind_8017fdc0(this: u32, resource: u32, arg5: u32) -> u32 {
    let resource_view = Obj8017fdc0::at(resource as usize);
    if platform::call1(0x8017_E560, resource) == 0 {
        return 0;
    }
    let mut entry = resource.wrapping_add(resource_view.entry_offset() as u32);
    let count = resource_view.entry_count() as u32;
    let mut index = 0u32;
    let mut built = 0u32;
    while index < count {
        let tag = Obj8017fdc0Entry::at(entry as usize).unk_0();
        if tag.wrapping_add(0x8F9F_0000) == 0x6931 {
            let header = resource_view.unk_0();
            let kind = header.wrapping_add(0xADB4_0000);
            if matches!(
                kind,
                0x414E | 0x5041 | 0x5649 | 0x5643 | 0x4D43 | 0x5453 | 0x5450
            ) {
                let allocator = read_u32(0x8037_8008);
                let object = platform::call2(0x801D_5540, allocator, 0x20);
                let object = if object != 0 {
                    platform::call1(0x8017_D700, object)
                } else {
                    0
                };
                if object != 0 {
                    let vtable = read_u32(object as usize);
                    let method = read_u32(vtable as usize + 0x0C);
                    platform::call3(method as usize, object, entry, arg5);
                    built = object;
                }
            }
        }
        if built != 0 {
            let slot = GuestLocal::at_frame(8, this.wrapping_add(8));
            platform::call3(
                0x8018_A590,
                this.wrapping_add(4),
                slot.as_ptr() as u32,
                built.wrapping_add(4),
            );
        }
        entry = entry.wrapping_add(Obj8017fdc0Entry::at(entry as usize).unk_4());
        index += 1;
    }
    built
}

// ===========================================================================
// Lane P33 (leaf slice `l10`) - 28 four-byte leaves in
// `0x80159050..0x8015DBF0`
// ===========================================================================
//
// 28 pointer-table targets whose whole body is one `blr` (`0x4E800020`).
// Every start was re-read from `work/dol/main.elf`: the following word is
// zero and the preceding word is `blr` or zero, so the extent is exactly
// four bytes. The pointer sites lie in three 12-byte record runs (each
// record is `-1`, a handler word, `0`), followed by name strings.
// No argument was invented.

// ---------------------------------------------------------------------------
// 0x80159050 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159050`.
/// - Address: `0x80159050`, extent `4` bytes, the single word `blr` at
///   `0x80159050`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `6` of the 12-byte record run at `0x80327854`
///   (word at `0x803278A0`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn game_display_finalize_state_proc_goal_settle_up() {}

// ---------------------------------------------------------------------------
// 0x80159060 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159060`.
/// - Address: `0x80159060`, extent `4` bytes, the single word `blr` at
///   `0x80159060`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `11` of the 12-byte record run at `0x80327854`
///   (word at `0x803278DC`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn game_display_initialize_state_proc_goal_end() {}

// ---------------------------------------------------------------------------
// 0x801590A0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801590A0`.
/// - Address: `0x801590A0`, extent `4` bytes, the single word `blr` at
///   `0x801590A0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `9` of the 12-byte record run at `0x80327854`
///   (word at `0x803278C4`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn game_display_finalize_state_proc_goal_end() {}

// ---------------------------------------------------------------------------
// 0x8015AC60 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015AC60`.
/// - Address: `0x8015AC60`, extent `4` bytes, the single word `blr` at
///   `0x8015AC60`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `2` of the 12-byte record run at `0x80327E94`
///   (word at `0x80327EB0`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn pausewindow_initialize_state_init_wait() {}

// ---------------------------------------------------------------------------
// 0x8015CCB0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015CCB0`.
/// - Address: `0x8015CCB0`, extent `4` bytes, the single word `blr` at
///   `0x8015CCB0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `11` of the 12-byte record run at `0x803282E4`
///   (word at `0x8032836C`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_fade_out_wait() {}

// ---------------------------------------------------------------------------
// 0x8015CD30 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015CD30`.
/// - Address: `0x8015CD30`, extent `4` bytes, the single word `blr` at
///   `0x8015CD30`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `9` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328354`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_fade_out_wait() {}

// ---------------------------------------------------------------------------
// 0x8015CDD0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015CDD0`.
/// - Address: `0x8015CDD0`, extent `4` bytes, the single word `blr` at
///   `0x8015CDD0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `12` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328378`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_wii_strap_key_wait() {}

// ---------------------------------------------------------------------------
// 0x8015CDE0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015CDE0`.
/// - Address: `0x8015CDE0`, extent `4` bytes, the single word `blr` at
///   `0x8015CDE0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `17` of the 12-byte record run at `0x803282E4`
///   (word at `0x803283B4`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_wii_strap_disp_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015CE70 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015CE70`.
/// - Address: `0x8015CE70`, extent `4` bytes, the single word `blr` at
///   `0x8015CE70`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `15` of the 12-byte record run at `0x803282E4`
///   (word at `0x8032839C`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_wii_strap_disp_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D140 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D140`.
/// - Address: `0x8015D140`, extent `4` bytes, the single word `blr` at
///   `0x8015D140`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `24` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328408`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_controller_information_sound_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D150 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D150`.
/// - Address: `0x8015D150`, extent `4` bytes, the single word `blr` at
///   `0x8015D150`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `29` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328444`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_controller_information_key_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D1B0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D1B0`.
/// - Address: `0x8015D1B0`, extent `4` bytes, the single word `blr` at
///   `0x8015D1B0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `27` of the 12-byte record run at `0x803282E4`
///   (word at `0x8032842C`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_controller_information_key_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D1C0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D1C0`.
/// - Address: `0x8015D1C0`, extent `4` bytes, the single word `blr` at
///   `0x8015D1C0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `32` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328468`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_controller_information_disp_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D280 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D280`.
/// - Address: `0x8015D280`, extent `4` bytes, the single word `blr` at
///   `0x8015D280`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `30` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328450`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_controller_information_disp_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D290 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D290`.
/// - Address: `0x8015D290`, extent `4` bytes, the single word `blr` at
///   `0x8015D290`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `35` of the 12-byte record run at `0x803282E4`
///   (word at `0x8032848C`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_nand_command_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D320 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D320`.
/// - Address: `0x8015D320`, extent `4` bytes, the single word `blr` at
///   `0x8015D320`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `33` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328474`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_nand_command_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D390 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D390`.
/// - Address: `0x8015D390`, extent `4` bytes, the single word `blr` at
///   `0x8015D390`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `36` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328498`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_exist_file_check() {}

// ---------------------------------------------------------------------------
// 0x8015D470 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D470`.
/// - Address: `0x8015D470`, extent `4` bytes, the single word `blr` at
///   `0x8015D470`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `39` of the 12-byte record run at `0x803282E4`
///   (word at `0x803284BC`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_nand_space_check() {}

// ---------------------------------------------------------------------------
// 0x8015D630 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D630`.
/// - Address: `0x8015D630`, extent `4` bytes, the single word `blr` at
///   `0x8015D630`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `42` of the 12-byte record run at `0x803282E4`
///   (word at `0x803284E0`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_create_file() {}

// ---------------------------------------------------------------------------
// 0x8015D6F0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D6F0`.
/// - Address: `0x8015D6F0`, extent `4` bytes, the single word `blr` at
///   `0x8015D6F0`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `45` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328504`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_load() {}

// ---------------------------------------------------------------------------
// 0x8015D700 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D700`.
/// - Address: `0x8015D700`, extent `4` bytes, the single word `blr` at
///   `0x8015D700`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `65` of the 12-byte record run at `0x803282E4`
///   (word at `0x803285F4`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_proc_end() {}

// ---------------------------------------------------------------------------
// 0x8015D720 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D720`.
/// - Address: `0x8015D720`, extent `4` bytes, the single word `blr` at
///   `0x8015D720`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `63` of the 12-byte record run at `0x803282E4`
///   (word at `0x803285DC`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_proc_end() {}

// ---------------------------------------------------------------------------
// 0x8015D840 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D840`.
/// - Address: `0x8015D840`, extent `4` bytes, the single word `blr` at
///   `0x8015D840`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `57` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328594`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_button_input_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D8E0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D8E0`.
/// - Address: `0x8015D8E0`, extent `4` bytes, the single word `blr` at
///   `0x8015D8E0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `60` of the 12-byte record run at `0x803282E4`
///   (word at `0x803285B8`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_window_exit_wait() {}

// ---------------------------------------------------------------------------
// 0x8015D9B0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015D9B0`.
/// - Address: `0x8015D9B0`, extent `4` bytes, the single word `blr` at
///   `0x8015D9B0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `48` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328528`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_go_to_error_fade_out() {}

// ---------------------------------------------------------------------------
// 0x8015DBD0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DBD0`.
/// - Address: `0x8015DBD0`, extent `4` bytes, the single word `blr` at
///   `0x8015DBD0`; the preceding word is another `blr`
///   (the neighbouring body's epilogue) and the following word is zero.
/// - Table: slot `66` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328600`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_finalize_state_error_window_on_stage_wait() {}

// ---------------------------------------------------------------------------
// 0x8015DBE0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DBE0`.
/// - Address: `0x8015DBE0`, extent `4` bytes, the single word `blr` at
///   `0x8015DBE0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `71` of the 12-byte record run at `0x803282E4`
///   (word at `0x8032863C`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_initialize_state_error_infinity_disp() {}

// ---------------------------------------------------------------------------
// 0x8015DBF0 - empty leaf (state-handler record)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DBF0`.
/// - Address: `0x8015DBF0`, extent `4` bytes, the single word `blr` at
///   `0x8015DBF0`; the preceding word is zero and the
///   following word is zero.
/// - Table: slot `70` of the 12-byte record run at `0x803282E4`
///   (word at `0x80328630`), role unknown; each record is `-1`, a
///   handler word, `0`, and a name string table follows the run.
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
pub unsafe fn sc_boot_execute_state_error_infinity_disp() {}

// ===========================================================================
// Lane P32 (leaf slice `l09`) - 1 four-byte leaf in
// `0x8014ABF0`
// ===========================================================================
//
// One pointer-table target whose whole body is one `blr`
// (`0x4E800020`). The start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr` or zero. No argument was invented.

// ---------------------------------------------------------------------------
// 0x8014ABF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014ABF0`.
/// - Address: `0x8014ABF0`, extent `4` bytes, the single word `blr` at
///   `0x8014ABF0`; the preceding and following words are zero.
/// - Table: word `12` of the 52-word pointer table at `0x8032663C` (word at `0x8032666C`), role unknown.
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
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ply_ice_delete_ready() {}

// ===========================================================================
// Lane P34 (leaf slice `l11`) - 13 four-byte leaves in
// `0x8015DC00..0x80171AB0`
// ===========================================================================
//
// 13 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Each start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr`, a branch or zero. No argument was invented.
// ---------------------------------------------------------------------------
// 0x8015DC00 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DC00`.
/// - Address: `0x8015DC00`, extent `4` bytes, the single word `blr` at
///   `0x8015DC00`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x80328624` in slice `l11`, role unknown.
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
pub unsafe fn sc_boot_finalize_state_error_infinity_disp() {}

// ---------------------------------------------------------------------------
// 0x80160060 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80160060`.
/// - Address: `0x80160060`, extent `4` bytes, the single word `blr` at
///   `0x80160060`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x80328B30` in slice `l11`, role unknown.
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
pub unsafe fn noop_80160060() {}

// ---------------------------------------------------------------------------
// 0x80162210 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80162210`.
/// - Address: `0x80162210`, extent `4` bytes, the single word `blr` at
///   `0x80162210`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x80329444` in slice `l11`, role unknown.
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
pub unsafe fn noop_80162210() {}

// ---------------------------------------------------------------------------
// 0x8016A470 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016A470`.
/// - Address: `0x8016A470`, extent `4` bytes, the single word `blr` at
///   `0x8016A470`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x8042DCD4` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016a470() {}

// ---------------------------------------------------------------------------
// 0x8016A570 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016A570`.
/// - Address: `0x8016A570`, extent `4` bytes, the single word `blr` at
///   `0x8016A570`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803296E8` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016a570() {}

// ---------------------------------------------------------------------------
// 0x8016A580 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016A580`.
/// - Address: `0x8016A580`, extent `4` bytes, the single word `blr` at
///   `0x8016A580`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803296EC` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016a580() {}

// ---------------------------------------------------------------------------
// 0x8016B4C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016B4C0`.
/// - Address: `0x8016B4C0`, extent `4` bytes, the single word `blr` at
///   `0x8016B4C0`; the preceding word is zero and the following word is zero.
/// - Table: pointer words at `0x80329778` and `0x8032978C` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016b4c0() {}

// ---------------------------------------------------------------------------
// 0x8016C2B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C2B0`.
/// - Address: `0x8016C2B0`, extent `4` bytes, the single word `blr` at
///   `0x8016C2B0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803297A0` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016c2b0() {}

// ---------------------------------------------------------------------------
// 0x8016C300 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C300`.
/// - Address: `0x8016C300`, extent `4` bytes, the single word `blr` at
///   `0x8016C300`; the preceding word is another `blr` (the neighbouring body's epilogue) and the following word is zero.
/// - Table: pointer word at `0x803297B4` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016c300() {}

// ---------------------------------------------------------------------------
// 0x8016C350 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C350`.
/// - Address: `0x8016C350`, extent `4` bytes, the single word `blr` at
///   `0x8016C350`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803297C8` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016c350() {}

// ---------------------------------------------------------------------------
// 0x8016C3A0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C3A0`.
/// - Address: `0x8016C3A0`, extent `4` bytes, the single word `blr` at
///   `0x8016C3A0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803297DC` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016c3a0() {}

// ---------------------------------------------------------------------------
// 0x8016C3F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C3F0`.
/// - Address: `0x8016C3F0`, extent `4` bytes, the single word `blr` at
///   `0x8016C3F0`; the preceding word is zero and the following word is zero.
/// - Table: pointer word at `0x803297F0` in slice `l11`, role unknown.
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
pub unsafe fn noop_8016c3f0() {}

// ---------------------------------------------------------------------------
// 0x80171AB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80171AB0`.
/// - Address: `0x80171AB0`, extent `4` bytes, the single word `blr` at
///   `0x80171AB0`; the preceding word is another `blr` (the neighbouring body's epilogue) and the following word is zero.
/// - Table: pointer word at `0x8032AF80` in slice `l11`, role unknown.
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
pub unsafe fn noop_80171ab0() {}

// ===========================================================================
// Lane P48 - `work/phase15/refslices/r14.tsv` unreferenced starts in
// `0x8017xxxx` (three of the slice's twenty-eight starts fall in this lane)
// ===========================================================================
//
// These starts have no `functions.tsv` row and no data word in `main.dol`
// points at them. Each was re-read from `work/dol/main.elf`; the tables below
// therefore say "unreferenced by data" instead of naming a pointer site.

// ---------------------------------------------------------------------------
// 0x8017E0C0 - five-argument text/record lookup with a 4-byte code buffer
// ---------------------------------------------------------------------------

/// Looks up two keys, appends either a 32-bit code or the `0x8032B07C`
/// separator, then returns the matched record index and optionally its value.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017E0C0`.
/// - Address: `0x8017E0C0`, extent `328` bytes, ending at the `bclr 20,0` at
///   `0x8017E204`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
/// - Observed: `0x8019FA00(this,arg4)` and `0x8019FEA0(this,arg4)` gate the
///   body (`-1`/zero skip it); with `arg5 == 0` it calls
///   `0x8017DFE0(this,arg6)`; otherwise it builds the bytes
///   `[arg5>>16, arg5>>8, arg5, arg5>>24, 0]` at `r1+8`, repeats the
///   `0x8019FA00`/`0x8019FEA0` pair on that buffer, calls
///   `0x8019FA00(this,arg6)` and `0x8019FEA0(this,0x8032B07C)`; the common
///   tail calls `0x8019FEA0(this,0x8032B07C)`, then for a non-`-1` index
///   `0x8019F9B0(this,index,r1+0x10)`, `0x8019FE50(r1+0x10)`,
///   `0x8019FE80(r1+0x10)` (stored through `arg7` when non-zero) and
///   `0x8019FE90(r1+0x10)`; the `-1` path returns `0`.
///
/// # Arguments
/// * `this` - object the two lookup helpers walk (r3).
/// * `arg4` - first key passed to both helpers (r4).
/// * `arg5` - 32-bit code; zero selects the `arg6` key path (r5).
/// * `arg6` - second key (r6).
/// * `arg7` - optional out-pointer for the `0x8019FE80` value (r7).
///
/// # Returns
/// The matched index from `0x8019F9B0`'s record when one exists, else `0`.
///
/// # Safety
/// `arg7` must be writable when non-zero; the lookup helpers require the
/// object layout they normally walk.
///
/// # Confidence
/// medium - every branch, byte extraction, call and stack offset is literal;
/// the meaning of the two keys and of the `0x8032B07C` separator is inferred.
pub unsafe fn find_archive_resource_8017e0c0(
    this: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
) -> u32 {
    let mut found = u32::MAX;
    if platform::call2(0x8019_FA00, this, arg4) != u32::MAX
        && platform::call2(0x8019_FEA0, this, arg4) != 0
    {
        if arg5 == 0 {
            found = platform::call2(0x8017_DFE0, this, arg6);
        } else {
            let text = GuestLocal::at_frame(
                8,
                [
                    (arg5 >> 24) as u8,
                    (arg5 >> 16) as u8,
                    (arg5 >> 8) as u8,
                    arg5 as u8,
                    0,
                ],
            );
            let text_ptr = text.as_ptr() as u32;
            if platform::call2(0x8019_FA00, this, text_ptr) != u32::MAX
                && platform::call2(0x8019_FEA0, this, text_ptr) != 0
            {
                found = platform::call2(0x8019_FA00, this, arg6);
                platform::call2(0x8019_FEA0, this, 0x8032_B07C);
            }
        }
        platform::call2(0x8019_FEA0, this, 0x8032_B07C);
    }
    if found == u32::MAX {
        return 0;
    }
    let record = GuestLocal::at_frame_unwritten(0x10, [0u8; 0x30]);
    let record_ptr = record.as_ptr() as u32;
    platform::call3(0x8019_F9B0, this, found, record_ptr);
    let value = platform::call1(0x8019_FE50, record_ptr);
    if arg7 != 0 {
        let extra = platform::call1(0x8019_FE80, record_ptr);
        write_u32(arg7 as usize, extra);
    }
    platform::call1(0x8019_FE90, record_ptr);
    value
}

// ---------------------------------------------------------------------------
// 0x80172DD0 - empty leaf between a tail branch and zero padding
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80172DD0`.
/// - Address: `0x80172DD0`, extent `4` bytes, the single `blr` at
///   `0x80172DD0`; the preceding word is the tail branch `b 0x80172BE0` at
///   `0x80172DCC` and the following word is zero.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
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
/// high - the 4-byte body is exactly one `blr` and both neighbours are a
/// terminator or zero.
pub unsafe fn noop_80172dd0() {}

// ---------------------------------------------------------------------------
// 0x8017391C - empty leaf after a tail-call thunk, before a `stwu` prologue
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017391C`.
/// - Address: `0x8017391C`, extent `4` bytes, the single `blr` at
///   `0x8017391C`; the preceding word is the tail branch `b 0x801E14E0` at
///   `0x80173918` and the following word opens the `stwu r1,-0x10(r1)`
///   function at `0x80173920`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   slice `r14`.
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
/// high - the 4-byte body is exactly one `blr`, the word before it is an
/// unconditional tail branch, and a new prologue follows.
pub unsafe fn noop_8017391c() {}

// ---------------------------------------------------------------------------
// 0x80153370 - forward through the member dispatcher at object + 0x24
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x24`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80153370`; reached from the
///   data words at `0x803271EC` and `0x80327220`.
/// - Address: `0x80153370`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8015339C`; the next `+0x18` forwarder at `0x801533A0` follows.
/// - Table: slot `10` of the run at `0x803271C4` (word at `0x803271EC`) and
///   slot `10` of the run at `0x803271F8` (word at `0x80327220`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,36`; `bl 0x802DCBFC`;
///   `ori r0,r0,0`; the epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x24` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the transcribed `+0x0C` siblings.
pub unsafe fn call_ptmf_scall_80153370(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x24))
}

// ---------------------------------------------------------------------------
// 0x80159D50 - link an object into the container after a virtual test
// ---------------------------------------------------------------------------

/// Links `object` into `this` when the object's virtual `+0x0C` slot returns
/// zero, and returns the new slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159D50`; reached from the
///   data word at `0x803277AC`.
/// - Address: `0x80159D50`, extent 96 bytes, ending at the `bclr 20,0` at
///   `0x80159DAC`; two zero words follow.
/// - Table: slot `1` of the run at `0x803277A8` (word at `0x803277AC`).
/// - Observed: `mr r31,r4` / `mr r30,r3`; `mr r3,r31`; `lwz r12,0(r31)` /
///   `lwz r12,0x0C(r12)` / `bcctr` call virtual slot `+0x0C` on `object`;
///   when the result is zero, `stw r31,0x0C(r30)` stores `object` at
///   `this+0x0C` and `addi r3,r30,4` returns `this+4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container that receives the link (r3).
/// * `object` - object tested through virtual slot `+0x0C` (r4).
///
/// # Returns
/// `this + 4` when the test returns zero, otherwise `0`.
///
/// # Confidence
/// medium - the double indirection, the test polarity and the stored offset
/// are literal; the virtual slot's meaning is inferred.
pub unsafe fn attach_child_if_accepted_80159d50(this: u32, object: u32) -> u32 {
    let obj80159d50 = Obj80159d50::at(this as usize);
    let vtable = platform::read_u32(object as usize) as usize;
    let used = platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, object);
    if used == 0 {
        obj80159d50.set_unk_c(object);
        this.wrapping_add(4)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80159E80 - forward through the member dispatcher at object + 0x24
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x24`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159E80`; reached from the
///   data word at `0x803279B0`.
/// - Address: `0x80159E80`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x80159EAC`; the next `+0x18` forwarder at `0x80159EB0` follows.
/// - Table: slot `10` of the run at `0x80327988` (word at `0x803279B0`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,36`; `bl 0x802DCBFC`;
///   `ori r0,r0,0`; the epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x24` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the transcribed `+0x0C` siblings.
pub unsafe fn call_ptmf_scall_80159e80(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x24))
}

// ---------------------------------------------------------------------------
// 0x8015A430 - deleting destructor over 0x802B9280
// ---------------------------------------------------------------------------

/// Releases `this` through `0x802B9280` when `flag` is positive and returns
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A430`; reached from the
///   data word at `0x80327E00`.
/// - Address: `0x8015A430`, extent 64 bytes, ending at the `bclr 20,0` at
///   `0x8015A46C`; the next `stwu` function at `0x8015A470` follows.
/// - Table: slot `0` of the run at `0x80327E00` (word at `0x80327E00`).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `cmpi r4,0` +
///   `bc 4,1` skip a non-positive `flag`; `bl 0x802B9280` releases `this`;
///   `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null test, the positive-`flag` guard, the single release call
/// and the `this` return are literal.
pub unsafe fn release_if_flagged_8015a430(this: u32, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8015A890 - run the sub-object update when both flags are set
// ---------------------------------------------------------------------------

/// Calls `0x80006EA0` on `this+0x70` when the two bytes at `this+0x290` and
/// `this+0x291` are both non-zero, and always returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A890`; reached from the
///   data word at `0x80327D5C`.
/// - Address: `0x8015A890`, extent 64 bytes, ending at the `bclr 20,0` at
///   `0x8015A8CC`; the next `stwu` function at `0x8015A8D0` follows.
/// - Table: slot `9` of the run at `0x80327D38` (word at `0x80327D5C`).
/// - Observed: `lbz r0,0x290(r3)` + `cmpi`/`bc 12,2` skip when zero;
///   `lbz r0,0x291(r3)` does the same; `addi r3,r3,112` + `bl 0x80006EA0`
///   run the sub-object update; `li r3,1` is the return value.
///
/// # Arguments
/// * `this` - object with the two flags and the sub-object at `+0x70` (r3).
///
/// # Returns
/// `1`, always.
///
/// # Confidence
/// high - both byte tests, the `+0x70` receiver and the constant return are
/// literal.
pub unsafe fn pausewindow_draw(this: u32) -> u32 {
    let obj8015a810 = Obj8015a810::at(this as usize);
    if obj8015a810.unk_290() != 0 && obj8015a810.unk_291() != 0 {
        platform::call1(0x8000_6EA0, this.wrapping_add(0x70));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8015B290 - forward through the member dispatcher at object + 0x24
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x24`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015B290`; reached from the
///   data word at `0x80328088`.
/// - Address: `0x8015B290`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8015B2BC`; the next `+0x18` forwarder at `0x8015B2C0` follows.
/// - Table: slot `10` of the run at `0x80328060` (word at `0x80328088`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,36`; `bl 0x802DCBFC`;
///   `ori r0,r0,0`; the epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x24` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the transcribed `+0x0C` siblings.
pub unsafe fn call_ptmf_scall_8015b290(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x24))
}

// ---------------------------------------------------------------------------
// 0x8015DC40 - link an object into the container after a virtual test
// ---------------------------------------------------------------------------

/// Links `object` into `this` when the object's virtual `+0x0C` slot returns
/// zero, and returns the new slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DC40`; reached from the
///   data word at `0x8032823C`.
/// - Address: `0x8015DC40`, extent 96 bytes, ending at the `bclr 20,0` at
///   `0x8015DC9C`; two zero words follow.
/// - Table: slot `1` of the run at `0x80328238` (word at `0x8032823C`).
/// - Observed: `mr r31,r4` / `mr r30,r3`; `mr r3,r31`; `lwz r12,0(r31)` /
///   `lwz r12,0x0C(r12)` / `bcctr` call virtual slot `+0x0C` on `object`;
///   when the result is zero, `stw r31,0x0C(r30)` stores `object` at
///   `this+0x0C` and `addi r3,r30,4` returns `this+4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container that receives the link (r3).
/// * `object` - object tested through virtual slot `+0x0C` (r4).
///
/// # Returns
/// `this + 4` when the test returns zero, otherwise `0`.
///
/// # Confidence
/// medium - identical to `attach_child_if_accepted_80159d50`; the double indirection, the test
/// polarity and the stored offset are literal.
pub unsafe fn attach_child_if_accepted_8015dc40(this: u32, object: u32) -> u32 {
    let obj8015dc40 = Obj8015dc40::at(this as usize);
    let vtable = platform::read_u32(object as usize) as usize;
    let used = platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, object);
    if used == 0 {
        obj8015dc40.set_unk_c(object);
        this.wrapping_add(4)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8015DD40 - forward through the member dispatcher at object + 0x24
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x24`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015DD40`; reached from the
///   data word at `0x80328A14`.
/// - Address: `0x8015DD40`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8015DD6C`; the next `+0x18` forwarder at `0x8015DD70` follows.
/// - Table: slot `10` of the run at `0x803289EC` (word at `0x80328A14`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,36`; `bl 0x802DCBFC`;
///   `ori r0,r0,0`; the epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x24` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the transcribed `+0x0C` siblings.
pub unsafe fn call_ptmf_scall_8015dd40(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x24))
}

// ---------------------------------------------------------------------------
// 0x801663B0 - deleting destructor over 0x80168D80 / 0x802B9280
// ---------------------------------------------------------------------------

/// Runs the `0x80168D80` destructor and releases `this` through `0x802B9280`
/// when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801663B0`; reached from the
///   data word at `0x80329538`.
/// - Address: `0x801663B0`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x80166404`; two zero words follow.
/// - Table: slot `0` of the run at `0x80329538` (word at `0x80329538`).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `li r4,0` +
///   `bl 0x80168D80` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x802B9280` frees `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal; the sequence is the same as `clear_then_release_80124d10`.
pub unsafe fn clear_then_release_801663b0(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_8D80, this, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80166F90 - deleting destructor over 0x80168D80 / 0x802B9280
// ---------------------------------------------------------------------------

/// Runs the `0x80168D80` destructor and releases `this` through `0x802B9280`
/// when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80166F90`; reached from the
///   data word at `0x80329568`.
/// - Address: `0x80166F90`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x80166FE4`; two zero words follow.
/// - Table: slot `0` of the run at `0x80329568` (word at `0x80329568`).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `li r4,0` +
///   `bl 0x80168D80` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x802B9280` frees `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal; identical to `clear_then_release_801663b0`.
pub unsafe fn clear_then_release_80166f90(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_8D80, this, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80167BD0 - deleting destructor over 0x80168D80 / 0x802B9280
// ---------------------------------------------------------------------------

/// Runs the `0x80168D80` destructor and releases `this` through `0x802B9280`
/// when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80167BD0`; reached from the
///   data word at `0x80329598`.
/// - Address: `0x80167BD0`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x80167C24`; two zero words follow.
/// - Table: slot `0` of the run at `0x80329598` (word at `0x80329598`).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `li r4,0` +
///   `bl 0x80168D80` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x802B9280` frees `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal; identical to `clear_then_release_801663b0`.
pub unsafe fn clear_then_release_80167bd0(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_8D80, this, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8016AC80 - update the alpha byte from the mode and the two halfword limits
// ---------------------------------------------------------------------------

/// Updates the byte at `this+0x13` from the mode word at `this+4` and the
/// unsigned halfwords at `this+0x0A`/`this+0x0C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016AC80`; reached from the
///   data word at `0x8032971C`.
/// - Address: `0x8016AC80`, extent 176 bytes, ending at the `bclr 20,0` at
///   `0x8016AD2C`; the next `stwu` function at `0x8016AD30` follows.
/// - Table: slot `5` of the run at `0x80329708` (word at `0x8032971C`).
/// - Observed: `bl 0x8016DD80`; `lhz r6,0x0C` and `lhz r5,0x0A` are compared
///   unsigned and `r6` becomes the smaller; `lwz r0,4` selects the arm:
///   `1` stores `0`, `0` stores `0xFF`, `2` stores
///   `255 - (((r6 << 8) & 0x00FFFF00) - (r6 & 0xFFFF)) / r5`, and `3` stores
///   the quotient without the complement; other modes store nothing.
///
/// # Arguments
/// * `this` - object whose `+0x04` mode and `+0x0A`/`+0x0C` limits drive the
///   update (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, mask, subtraction and store is literal; the
/// halfword roles and the zero-divisor result are inferred.
pub unsafe fn compute_ratio_byte_8016ac80(this: u32) {
    let obj8016ac80 = Obj8016ac80::at(this as usize);
    platform::call1(0x8016_DD80, this);
    let high = obj8016ac80.unk_c() as u32;
    let low = obj8016ac80.unk_a() as u32;
    let mut value = high;
    if value > low {
        value = low;
    }
    match obj8016ac80.unk_4() {
        1 => obj8016ac80.set_unk_13(0),
        0 => obj8016ac80.set_unk_13(0xFF),
        mode @ (2 | 3) => {
            let low16 = value & 0xFFFF;
            let scaled = (value << 8) & 0x00FF_FF00;
            let numerator = scaled.wrapping_sub(low16);
            let quotient = if low != 0 {
                (numerator as i32) / (low as i32)
            } else {
                0
            };
            let byte = if mode == 2 { 255 - quotient } else { quotient };
            obj8016ac80.set_unk_13(byte as u8);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x8016C010 - deleting destructor over 0x8016B440 / 0x8016B4B0
// ---------------------------------------------------------------------------

/// Runs the `0x8016B440` destructor and releases `this` through `0x8016B4B0`
/// when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C010`; reached from the
///   data word at `0x80329748`.
/// - Address: `0x8016C010`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x8016C064`; two zero words follow.
/// - Table: slot `0` of the run at `0x80329748` (word at `0x80329748`).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip a null `this`; `li r4,0` +
///   `bl 0x8016B440` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x8016B4B0` releases `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal.
pub unsafe fn clear_then_release_8016c010(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_B440, this, 0);
        if flag > 0 {
            platform::call1(0x8016_B4B0, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8016C3B0 - allocate a 0x20-byte object and install vtable 0x8034FC08
// ---------------------------------------------------------------------------

/// Allocates a `0x20`-byte object from the current heap and installs vtable
/// `0x8034FC08`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C3B0`.
/// - Address: `0x8016C3B0`, extent `60` bytes, ending at the `bclr 20,0` at
///   `0x8016C3E8`; the two preceding words are zero.
/// - Table: slot `1` of the run at `0x803297E8` (word at `0x803297EC`), role
///   unknown; it is the last of the five sibling allocators
///   `0x8016C270..0x8016C360` already staged above.
/// - Observed: `li r3,32`; `lwz r4,0xFFFF9DE0(r13)` (`0x80429460`, the current
///   heap); `bl 0x802B9220`; when `r3` is non-zero, `lis r4,0x8035` /
///   `addi r4,r4,-1016` (`0x8034FC08`) / `stw r4,0(r3)`; `r3` is returned
///   unchanged.
///
/// # Arguments
/// None; the size and heap are literals/globals.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The heap at `0x80429460` must be initialised.
///
/// # Confidence
/// medium - the size, heap slot, call target and vtable are literal; the class
/// whose vtable is installed is unidentified (same convention as the four
/// staged siblings).
pub unsafe fn create_object_20_8016c3b0() -> u32 {
    let heap = read_u32(0x8042_9460);
    let object = platform::call2(0x802B_9220, 0x20, heap);
    if object != 0 {
        write_u32(object as usize, 0x8034_FC08);
    }
    object
}

// ---------------------------------------------------------------------------
// 0x8016D820 - decay a +0x128 level and add the source's +0x28 when present
// ---------------------------------------------------------------------------

/// Runs the `0x8016D440` update, decays `+0x128` by one SDA2 step, then adds
/// the `+0x28` value of the object returned by `0x802D87C0` when its `+0xB8`
/// word is set.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016D820`.
/// - Address: `0x8016D820`, extent `116` bytes, ending at the `bclr 20,0` at
///   `0x8016D890`; the preceding two words are zero.
/// - Table: slot `35` of the run at `0x803298A4` (word at `0x80329930`), role
///   unknown.
/// - Observed: `bl 0x8016D440(this)`; `lfs f1,0x128(this)` compared with the
///   SDA2 float `0x8042DD0C` (`r2-0x5374`) using `fcmpo`/`cror` so the
///   subtraction is skipped when `f1 < f0` or unordered, otherwise
///   `fsubs` + `stfs`; `bl 0x802D87C0(this)`; when non-zero and
///   `[r3+0xB8] != 0`, `f1 = [this+0x128]`, `f0 = [r3+0x28]`,
///   `fadds f0,f1,f0` and `stfs f0,0x128(this)`.
///
/// # Arguments
/// * `this` - object owning the `+0x128` level and the `+0xB8`-checked event
///   (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the compare/subtract polarity, both callee targets and every offset
/// are literal.
pub unsafe fn adjust_level_by_source_8016d820(this: u32) {
    let base = this as usize;
    let base_view = Obj8016d820::at(base);
    platform::call1(0x8016_D440, this);
    let level = base_view.unk_128();
    let step = read_f32(0x8042_DD0C);
    if level >= step {
        base_view.set_unk_128(level - step);
    }
    let source = platform::call1(0x802D_87C0, this);
    let source_view = Obj8016d820Source::at(source as usize);
    if source != 0 && source_view.unk_b8() != 0 {
        let value = base_view.unk_128() + source_view.unk_28();
        base_view.set_unk_128(value);
    }
}

// ---------------------------------------------------------------------------
// 0x8016D9A0 - build an animation frame from arg5 and publish it on `this`
// ---------------------------------------------------------------------------

/// Copies the three-float point at `arg5` into a stack vector, builds the
/// `0x802DB6C0` frame helper on it, runs virtual slots `+0x8C`/`+0x94`, then
/// destroys the helper.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016D9A0`.
/// - Address: `0x8016D9A0`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x8016DA48`; the preceding two words are zero.
/// - Table: slot `38` of the run at `0x80329800` (word at `0x80329898`), role
///   unknown.
/// - Observed: `stw r4,0x24(this)`; `0x8016F130(arg5, r1+8)` writes the
///   three-float vector; `0x802DB6C0(r1+0x14, this)`,
///   `0x802DB750(r1+0x14, 0)`, `0x802DB8C0(r1+0x14, r1+8)`;
///   virtual slots `+0x8C` and `+0x94` of `this` with `r4 = r1+0x38`;
///   `0x802DB970(r1+0x14)` and `0x802DB710(r1+0x14, -1)` tear the helper
///   down.
///
/// # Arguments
/// * `this` - object receiving `arg4` at `+0x24` and the virtual calls (r3).
/// * `arg4` - word stored at `this+0x24` (r4).
/// * `arg5` - source of the three-float point (r5).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, offset and store is literal; the classes behind the
/// `0x802DB6xx` helper and the two virtual slots are unidentified.
pub unsafe fn emit_one_shot_effect_at_pos_8016d9a0(this: u32, arg4: u32, arg5: u32) -> u32 {
    let obj8016d9a0 = Obj8016d9a0::at(this as usize);
    obj8016d9a0.set_unk_24(arg4);
    let mut vector = GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    platform::call2(0x8016_F130, arg5, vector.as_ptr() as u32);
    let mut work = GuestLocal::at_frame_unwritten(0x14, [0u32; 13]);
    let helper = work.as_ptr() as u32;
    platform::call2(0x802D_B6C0, helper, this);
    platform::call2(0x802D_B750, helper, 0);
    platform::call2(0x802D_B8C0, helper, vector.as_ptr() as u32);
    let vtable = obj8016d9a0.unk_0();
    let get = read_u32(
        vtable as usize + crate::game::vslot::M_EF_EFFECT_COPY_MATRIX_TO_FIELD44_AND_FLAG2,
    );
    platform::call2(get as usize, this, arg5);
    let vtable = obj8016d9a0.unk_0();
    let set = read_u32(vtable as usize + crate::game::vslot::M_EF_EFFECT_UPDATE);
    platform::call1(set as usize, this);
    platform::call1(0x802D_B970, helper);
    platform::call2(0x802D_B710, helper, 0xFFFF_FFFF);
    1
}

// ---------------------------------------------------------------------------
// 0x80170D80 - derive the +0x44 progress byte from the +0x0A/+0x0C pair
// ---------------------------------------------------------------------------

/// Updates the `+0x44` progress byte from the `+0x0A`/`+0x0C` halfwords and the
/// `+0x04` mode, then runs virtual slot `+0x28` and returns `0x8016DD80`'s
/// result.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170D80`.
/// - Address: `0x80170D80`, extent `212` bytes, ending at the `bclr 20,0` at
///   `0x80170E50`; the preceding two words are zero.
/// - Table: slot `5` of the run at `0x8031BA24` (word at `0x8031BA38`) and
///   slot `5` of `0x80329C30` (word at `0x80329C44`), role unknown.
/// - Observed: `bl 0x8016DD80(this)` keeps its `r3`; `r5 = lhz 0x0C(this)`,
///   `r4 = lhz 0x0A(this)`, and `r5` is clamped to `r4`; a four-way switch on
///   `[this+4]` stores `0xFF` (0), `0` (1), `255 - ((r5<<8 & 0x00FFFF00) -
///   (r5 & 0xFFFF)) / r4` (2) or the quotient itself (3) at `+0x44`; then
///   `lwz r12,0(r3)` / `lwz r12,0x28(r12)` / `bcctr` runs the virtual slot
///   and the saved `0x8016DD80` result is returned.
///
/// # Arguments
/// * `this` - object with the `+0x04` mode and `+0x0A`/`+0x0C` halfwords (r3).
///
/// # Returns
/// The word returned by `0x8016DD80`.
///
/// # Confidence
/// high - the clamp, the four switch arms, the signed `divw` and the virtual
/// slot are literal; the mode meanings are not identified.
pub unsafe fn compute_ratio_byte_80170d80(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj80170d80::at(base);
    let result = platform::call1(0x8016_DD80, this);
    let denominator = base_view.unk_a() as u32;
    let mut numerator = base_view.unk_c() as u32;
    if numerator > denominator {
        numerator = denominator;
    }
    match base_view.unk_4() {
        0 => base_view.set_unk_44(0xFF),
        1 => base_view.set_unk_44(0),
        2 => {
            if denominator != 0 {
                let low = numerator & 0xFFFF;
                let scaled = (numerator << 8) & 0x00FF_FF00;
                let quotient = scaled.wrapping_sub(low) as i32 / denominator as i32;
                base_view.set_unk_44(255u32.wrapping_sub(quotient as u32) as u8);
            }
        }
        3 => {
            if denominator != 0 {
                let low = numerator & 0xFFFF;
                let scaled = (numerator << 8) & 0x00FF_FF00;
                let quotient = scaled.wrapping_sub(low) as i32 / denominator as i32;
                base_view.set_unk_44(quotient as u8);
            }
        }
        _ => {}
    }
    let vtable = base_view.unk_0();
    let method = read_u32(vtable as usize + crate::game::vslot::M_WIPE_FADER_CALC_MTX);
    platform::call1(method as usize, this);
    result
}

// ---------------------------------------------------------------------------
// 0x80173D90 - deleting destructor of the four-record home-menu widget group
// ---------------------------------------------------------------------------

/// Destroys the `+0x1A0` timer and the four `0x68`-byte record groups, clears
/// the manager's `+0x1EC` ready byte and optionally frees `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80173D90`.
/// - Address: `0x80173D90`, extent `164` bytes, ending at the `bclr 20,0` at
///   `0x80173E30`; the word before it is the `bclr 20,0` of the previous
///   function and the following word is zero.
/// - Table: slot `0` of the one-word table at `0x80329F40` (word
///   `0x80329F40`); the same vtable is installed by the constructor
///   `0x80173CD0` (`src/ui/menu.rs`, `PTR_80329F38`).
/// - Observed: `cmpi r3,0` guards everything; `lis r5,0x8033` / `addi
///   r5,r5,-24776` stores `0x80329F38` at `+0x1F0`; `[0x80377F98] = 0`;
///   `+0x1EC = 0`; `0x801AB640(this+0x1A0)`; then four iterations of
///   `0x801AB640(r31)` with `r31 += 0x68`; a positive `r4` calls
///   `0x802B9280(this)`; `r3` is returned.
///
/// # Arguments
/// * `this` - widget-group manager to destroy (r3); null is accepted.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// high - the vtable, both zero stores, the five teardown calls and the delete
/// guard are literal; the class is the home-menu widget group constructed at
/// `0x80173CD0`.
pub unsafe fn teardown_records_then_release_80173d90(this: u32, deleting: i32) -> u32 {
    let obj80173d90 = Obj80173d90::at(this as usize);
    if this != 0 {
        obj80173d90.set_unk_1f0(0x8032_9F38);
        write_u32(0x8037_7F98, 0);
        obj80173d90.set_unk_1ec(0);
        platform::call1(0x801A_B640, this.wrapping_add(0x1A0));
        let mut record = this;
        let mut index = 0;
        while index < 4 {
            platform::call1(0x801A_B640, record);
            record = record.wrapping_add(0x68);
            index += 1;
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8017D110 - dispatch arg5 through the +0x04 child's virtual slots
// ---------------------------------------------------------------------------

/// Runs virtual slots `+0x28` and `+0x64` of the child at `+0x04`, then
/// forwards to one of `0x8017A120`, `0x8017AF70` or `0x8017BA40` selected by
/// `arg5`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017D110`.
/// - Address: `0x8017D110`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x8017D1C4`; the preceding two words are zero.
/// - Table: slot `0` of the two-word table at `0x8032AF38` (word
///   `0x8032AF38`), role unknown.
/// - Observed: `r3 = [this+4]`; virtual slot `+0x28`, then slot `+0x64` of the
///   returned object; `r5 = [this+8]`, `r4 = slot result`; `arg5 == 1` calls
///   `0x8017A120(r5, r4, arg6)`, `arg5 == 2` calls `0x8017AF70(r5, r4)`, and
///   `arg5 == 0` calls `0x8017BA40(r5, r4)` only when
///   `[arg6+0x10] & 0x0800` is set. The incoming `r4` is never read.
///
/// # Arguments
/// * `this` - object holding the child at `+0x04` and the target at `+0x08`
///   (r3).
/// * `_arg4` - unused incoming register (r4).
/// * `arg5` - selector `0`, `1` or `2` (r5).
/// * `arg6` - word tested through `+0x10` and forwarded as the third argument
///   in mode `1` (r6).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both virtual slots, the `0x0800` test, the three targets and the
/// argument order are literal.
pub unsafe fn dispatch_home_button_pane_event_8017d110(this: u32, _arg4: u32, arg5: u32, arg6: u32) {
    let obj8017d110 = Obj8017d110::at(this as usize);
    let arg6_view = Obj8017d110Arg6::at(arg6 as usize);
    let child = obj8017d110.unk_4();
    let vtable = read_u32(child as usize);
    let method = read_u32(vtable as usize + 0x28);
    let object = platform::call1(method as usize, child);
    let vtable = read_u32(object as usize);
    let method = read_u32(vtable as usize + 0x64);
    let value = platform::call1(method as usize, object);
    let target = obj8017d110.unk_8();
    match arg5 {
        0 => {
            if arg6_view.unk_10() & 0x0800 != 0 {
                platform::call2(0x8017_BA40, target, value);
            }
        }
        1 => {
            platform::call3(0x8017_A120, target, value, arg6);
        }
        2 => {
            platform::call2(0x8017_AF70, target, value);
        }
        _ => {}
    }
}

// ===========================================================================
// Phase 1.5 lane P80: unreferenced `.text` starts (no data word names them).
//
// Source slice: `work/phase15/v2/v10.tsv`.  Of its 28 prologue-shaped starts,
// 4 are the trailing `bclr 20,0` of the function before them (the scan sees a
// `blr` after a conditional branch); 9 more are real starts left for a later
// pass because their bodies are large.  The 11 starts in this range are below
// and the 4 starts below `0x80140000` are in `r80100_80140.rs`.  Every body
// carries `# Original (untabled)`, is placed by address and never gets a
// ledger row.
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x80158F60 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80158F60`.
/// - Address: `0x80158F60`, extent `4` bytes, the single word `blr` at
///   `0x80158F60`; the preceding word is the unconditional tail branch
///   `b 0x80159630` at `0x80158F5C` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_80158f60() {}

// ---------------------------------------------------------------------------
// 0x80159AE4 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159AE4`.
/// - Address: `0x80159AE4`, extent `4` bytes, the single word `blr` at
///   `0x80159AE4`; the preceding word is the unconditional tail branch
///   `b 0x800B3B60` at `0x80159AE0` and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following word is zero.
pub unsafe fn noop_80159ae4() {}

// ---------------------------------------------------------------------------
// 0x80159D10 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159D10`.
/// - Address: `0x80159D10`, extent `4` bytes, the single word `blr` at
///   `0x80159D10`; the preceding word is the unconditional tail branch
///   `b 0x800B3B60` at `0x80159D0C` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_80159d10() {}

// ---------------------------------------------------------------------------
// 0x80160A10 - empty leaf after terminator and padding
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80160A10`.
/// - Address: `0x80160A10`, extent `4` bytes, the single word `blr` at
///   `0x80160A10`; the preceding words `0x80160A08`/`0x80160A0C` are zero
///   (after the neighbouring body's `bclr 20,0` at `0x80160A04`) and the
///   following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr` and both neighbouring words
/// are terminators or zero.
pub unsafe fn noop_80160a10() {}

// ---------------------------------------------------------------------------
// 0x80162B18 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80162B18`.
/// - Address: `0x80162B18`, extent `4` bytes, the single word `blr` at
///   `0x80162B18`; the preceding word is the unconditional tail branch
///   `b 0x80162A70` at `0x80162B14` and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following word is zero.
pub unsafe fn noop_80162b18() {}

// ---------------------------------------------------------------------------
// 0x80162BA4 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80162BA4`.
/// - Address: `0x80162BA4`, extent `4` bytes, the single word `blr` at
///   `0x80162BA4`; the preceding word is the unconditional tail branch
///   `b 0x80160F10` at `0x80162BA0` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_80162ba4() {}

// ---------------------------------------------------------------------------
// 0x80163390 - call a virtual slot on list nodes at or below a key
// ---------------------------------------------------------------------------

/// Walks the global list at `0x80377AB0` and calls slot `+0x0C` of each
/// node's vtable when the node's key byte is less than or equal to `key`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80163390`.
/// - Address: `0x80163390`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x80163414`; the two following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `0x80228FF0(0x80377AB0, 0)` returns the first node; the loop
///   compares the unsigned byte at `node+0x0C` with `key` and, when
///   `byte <= key`, calls slot `+0x0C` of the vtable at `node+0x08` with
///   `(node, 0)`; `0x80228FF0(0x80377AB0, node)` advances and the loop ends
///   when it returns zero.
///
/// # Arguments
/// * `key` - upper bound compared against each node's key byte (r3).
///
/// # Returns
/// Nothing; the epilogue restores the saved registers.
///
/// # Confidence
/// high - the walker, the comparison polarity, the virtual slot and the
/// `r4 = 0` argument are literal (`0x80228FF0` leaves `r4` untouched).
pub unsafe fn notify_list_above_key_80163390(key: u32) {
    let list = 0x8037_7AB0usize;
    let mut node = platform::call2(0x8022_8FF0, list as u32, 0);
    while node != 0 {
        if (Obj80163390::at(node as usize).unk_c() as u32) > key {
            let vtable = Obj80163390::at(node as usize).unk_8();
            let method = read_u32(vtable as usize + 0x0C);
            platform::call2(method as usize, node, 0);
        }
        node = platform::call2(0x8022_8FF0, list as u32, node);
    }
}

// ---------------------------------------------------------------------------
// 0x80163680 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80163680`.
/// - Address: `0x80163680`, extent `4` bytes, the single word `blr` at
///   `0x80163680`; the preceding word is the unconditional tail branch
///   `b 0x802B6680` at `0x8016367C` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_80163680() {}

// ---------------------------------------------------------------------------
// 0x80164C44 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80164C44`.
/// - Address: `0x80164C44`, extent `4` bytes, the single word `blr` at
///   `0x80164C44`; the preceding word is the unconditional tail branch
///   `b 0x802CD4B0` at `0x80164C40` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_80164c44() {}

// ---------------------------------------------------------------------------
// 0x8016807C - empty leaf between two tail branches
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016807C`.
/// - Address: `0x8016807C`, extent `4` bytes, the single word `blr` at
///   `0x8016807C`; the preceding word is the unconditional tail branch
///   `b 0x80249C90` at `0x80168078` and the next function starts at
///   `0x80168080` with no padding.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr` and the preceding word is a
/// tail branch.
pub unsafe fn noop_8016807c() {}

// ---------------------------------------------------------------------------
// 0x8016C124 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C124`.
/// - Address: `0x8016C124`, extent `4` bytes, the single word `blr` at
///   `0x8016C124`; the preceding word is the unconditional tail branch
///   `b 0x802B8F70` at `0x8016C120` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_8016c124() {}


// ---------------------------------------------------------------------------
// Lane P81 (slice v11) - unreferenced `.text` starts in `0x8016D..0x80170..`.
//
// Fourteen verified starts from `work/phase15/v2/v11.tsv`. Every address was
// checked against `work/dol/main.elf`: its first word opens a body, the word
// before it is a terminator, branch or zero, and the extent was measured to
// its own `bclr 20,0`. Reports: `work/phase15/lane-P81.md`.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8016DE00 - scale two angles and hand the rotated pair to 0x8016DEC0
// ---------------------------------------------------------------------------

/// Scales the incoming angle by three SDA2 factors, runs the `0x802E8590`
/// reduction, and passes the resulting sine/cosine pair to `0x8016DEC0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016DE00`.
/// - Address: `0x8016DE00`, extent `184` bytes, ending at the `bclr 20,0` at
///   `0x8016DEB4`; two zero words follow.
/// - Table: none - no data word points at `0x8016DE00` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `lfs f0,0x8042DD18` (`0.5`), `fmuls f1,f0,f1`; `lfs f2` from
///   `0x8042DD14` (`0.7111111`) and `f0` from `0x8042DD10` (`2*pi/256`), then
///   `fmuls f1,f2,f1` and `fmuls f1,f0,f1`; `bl 0x802E8590(f1)`, `frsp`;
///   `f1 = result * f3`, `f4 = f1 * f2`, `f2 = -f1`, `f3 = -f4`, with
///   `f5 = f3` and `f6 = f4`; `bl 0x8016DEC0(r3, r4, 0, f1..f6)`.
///
/// # Arguments
/// * `this` - first object handed to `0x8016DEC0` (r3).
/// * `arg4` - second object handed to `0x8016DEC0` (r4).
/// * `f1` - angle scaled by the three SDA2 factors (f1).
/// * `f2`, `f3`, `f4` - multipliers that scale the reduced result (f2..f4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the multiply order, both calls and the six float arguments are
/// literal; the roles of `0x802E8590` and `0x8016DEC0` are unidentified.
pub unsafe fn set_frustum_from_fovy_8016de00(this: u32, arg4: u32, f1: f32, f2: f32, f3: f32, f4: f32) {
    let a = read_f32(0x8042_DD18);
    let b = read_f32(0x8042_DD10);
    let c = read_f32(0x8042_DD14);
    let scaled = b * (c * (a * f1));
    let reduce = crate::platform::guest_fn!(0x802E_8590, fn(f32) -> f32);
    let reduced = reduce(scaled);
    let first = reduced * f3;
    let second = first * f2;
    let submit = crate::platform::guest_fn!(
        0x8016_DEC0,
        fn(u32, u32, u32, f32, f32, f32, f32, f32, f32)
    );
    submit(this, arg4, 0, first, -first, -second, second, f3, f4);
}

// ---------------------------------------------------------------------------
// 0x8016F050 - derive the three halfword angles of a joystick record
// ---------------------------------------------------------------------------

/// Measures the `+0x08`/`+0x28` vector, normalises its length through
/// `0x80237BA0` when it is non-zero, and writes three `atan2s` results into
/// the record at `arg4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F050`.
/// - Address: `0x8016F050`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x8016F128`; one zero word follows.
/// - Table: none - no data word points at `0x8016F050` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `f31 = [this+8]^2 + [this+0x28]^2`; `fcmpo`/`cror 2,0,2`
///   against the SDA2 `0.0` at `0x8042DD28`, so only a positive sum calls
///   `0x80237BA0(sum)`; `f2 = sum * (1/sqrt(sum))`; `f1 = -[this+0x18]`,
///   `bl 0x801611C0(f1, f2)`; the `extsh` result is stored at `arg4+0` and,
///   when it is neither `0x4000` nor `-0x4000`, `arg4+4` is cleared and
///   `0x801611C0(-[this+0x20], [this+0])` fills `arg4+2`; in the `+-0x4000`
///   case `0x801611C0` runs on `([this+8],[this+0x28])` and
///   `([this+0x10],[this+0x14])` for `arg4+2`/`arg4+4`.
///
/// # Arguments
/// * `this` - source record with the six floats at `+0x08..+0x28` (r3).
/// * `arg4` - three-halfword destination at `+0, +2, +4` (r4).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable through `+0x28` and `arg4` writable for 6 bytes.
///
/// # Confidence
/// high - the length test, both polarities of the `0x4000` branch, every
/// load offset and the three `0x801611C0` calls are literal.
pub unsafe fn compute_rotation_angles_8016f050(this: u32, arg4: u32) {
    let arg4_view = Obj8016f050Arg4::at(arg4 as usize);
    let base = this as usize;
    let base_view = Obj8016f050::at(base);
    let threshold = read_f32(0x8042_DD28);
    let y = base_view.unk_28();
    let x = base_view.unk_8();
    let sum = (x * x) + (y * y);
    let mut f2 = threshold;
    if !(sum <= threshold) {
        let inverse = crate::platform::guest_fn!(0x8023_7BA0, fn(f32) -> f32);
        f2 = sum * inverse(sum);
    }
    let angle = |y: f32, x: f32| -> u32 {
        let atan2 = crate::platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
        atan2(y, x)
    };
    let first = angle(-base_view.unk_18(), f2);
    arg4_view.set_unk_0(first as u16);
    let signed = first as u16 as i16 as i32;
    if signed == 0x4000 || signed == -0x4000 {
        arg4_view.set_unk_4(0);
        let value = angle(-base_view.unk_20(), base_view.unk_0());
        arg4_view.set_unk_2(value as u16);
    } else {
        let value = angle(base_view.unk_8(), base_view.unk_28());
        arg4_view.set_unk_2(value as u16);
        let other = angle(base_view.unk_10(), base_view.unk_14());
        arg4_view.set_unk_4(other as u16);
    }
}

// ---------------------------------------------------------------------------
// 0x8016F5C8 - empty leaf after the 0x8016F590 tail branch
// ---------------------------------------------------------------------------

/// Empty leaf: the original is a single `bclr 20,0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F5C8`.
/// - Address: `0x8016F5C8`, extent `4` bytes, the `bclr 20,0` itself;
///   `0x8016F5C4` is the tail `b 0x8016F500` and one zero word follows.
/// - Table: none - no data word points at `0x8016F5C8` (unreferenced `.text`
///   start; the preceding word is the branch).
/// - Observed: only `4E800020`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing - the empty leaf.
///
/// # Confidence
/// medium - the word is a lone `blr` in alignment padding after a tail
/// branch, so it may be reached only through a computed pointer.
pub unsafe fn noop_8016f5c8() {}

// ---------------------------------------------------------------------------
// 0x8016F650 - empty leaf after the 0x8016F640 tail branch
// ---------------------------------------------------------------------------

/// Empty leaf: the original is a single `bclr 20,0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F650`.
/// - Address: `0x8016F650`, extent `4` bytes, the `bclr 20,0` itself;
///   `0x8016F64C` is the tail `b 0x8016F550` and three zero words follow.
/// - Table: none - no data word points at `0x8016F650` (unreferenced `.text`
///   start; the preceding word is the branch).
/// - Observed: only `4E800020`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing - the empty leaf.
///
/// # Confidence
/// medium - the word is a lone `blr` in alignment padding after a tail
/// branch, so it may be reached only through a computed pointer.
pub unsafe fn noop_8016f650() {}

// ---------------------------------------------------------------------------
// 0x8016F6D0 - empty constructor registered at 0x8016F690
// ---------------------------------------------------------------------------

/// Empty constructor: `addi r4,r4,-2352` at `0x8016F690` passes this address
/// as the constructor argument of `0x802DC9A0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F6D0`.
/// - Address: `0x8016F6D0`, extent `4` bytes, the `bclr 20,0` itself;
///   two zero words precede and three follow.
/// - Table: none - no data word points at `0x8016F6D0`; the immediate
///   `0x3884F6D0` (`addi r4,r4,-2352`) at `0x8016F690` is the constructor
///   argument for the record at `0x80377CA8`.
/// - Observed: only `4E800020`; the registering body `0x8016F670` calls
///   `0x802DC9A0(0x80377CA8, this, 0x8016F6E0, 24, 4)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing - the empty constructor.
///
/// # Confidence
/// high - the address is passed as a function pointer by the literal
/// `addi` immediate, so it is a real (empty) constructor.
pub unsafe fn noop_8016f6d0() {}

// ---------------------------------------------------------------------------
// 0x8016F870 - format a debug message into the object's scratch buffer
// ---------------------------------------------------------------------------

/// Formats `(format, arg)` into the buffer owned by `[this]` and submits it
/// through `0x8016FD30` with the object's six arguments and the float.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F870`.
/// - Address: `0x8016F870`, extent `264` bytes, ending at the `bclr 20,0` at
///   `0x8016F978`; one zero word follows.
/// - Table: none - no data word points at `0x8016F870` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `0x802DCD5C` saves `r21..r31` (elided); the body returns early
///   when `[this+0x15] == 0`; `r9 == 1` selects step `-4`, else `4`;
///   `0x801D4860([this], 4)` is halved after `-36`; `0x801D49A0([this], 0)`
///   and `0x801D4460([this], size, step)` give the buffer; `0x800046B4`
///   clears it; `0x802E15DC(buffer, size, r10, stack-arg)` returns the count;
///   `0x8016FD30(this, r4..r9, buffer, count, f1)`; `0x801D4710([this],
///   buffer)` releases it.
///
/// # Arguments
/// * `this` - object holding the buffer descriptor at `+0` (r3).
/// * `a1`..`a6` - the six words forwarded to `0x8016FD30` (r4..r9).
/// * `format` - format word given to `0x802E15DC` (r10).
/// * `arg` - first incoming stack word, the format argument.
/// * `f1` - float forwarded to `0x8016FD30`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `[this]` must be a valid text buffer descriptor and the six forwarded
/// words must suit `0x8016FD30`.
///
/// # Confidence
/// medium - every call, argument and the `4`/`-4` step are literal; the
/// roles of `0x8016FD30`, `0x802E15DC` and the buffer descriptor are inferred
/// from their use (a debug-message submit path).
pub unsafe fn format_and_submit_buffer_8016f870(
    this: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    format: u32,
    arg: u32,
    f1: f32,
) {
    let base = this as usize;
    let base_view = Obj8016f870::at(base);
    if base_view.unk_15() == 0 {
        return;
    }
    let step = if a6 == 1 { 0xFFFF_FFFC } else { 4 };
    let raw = platform::call2(0x801D_4860, base_view.unk_0(), 4);
    let size = raw.wrapping_sub(36) >> 1;
    platform::call2(0x801D_49A0, base_view.unk_0(), 0);
    let buffer = platform::call3(0x801D_4460, base_view.unk_0(), size, step);
    if buffer == 0 {
        return;
    }
    platform::call3(0x8000_46B4, buffer, 0, size);
    let count = platform::call4(0x802E_15DC, buffer, size, format, arg);
    let submit = crate::platform::guest_fn!(
        0x8016_FD30,
        fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, f32)
    );
    submit(this, a1, a2, a3, a4, a5, a6, buffer, count, f1);
    platform::call2(0x801D_4710, base_view.unk_0(), buffer);
}

// ---------------------------------------------------------------------------
// 0x8016F980 - walk and release the list at this+8
// ---------------------------------------------------------------------------

/// Walks the list at `this+8` while `[this]` is non-zero, calls `0x8016FE40`
/// on each node, then releases the list head with `0x80228DD0(this+8, 20)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F980`.
/// - Address: `0x8016F980`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8016FA08`; one zero word follows.
/// - Table: none - no data word points at `0x8016F980` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `lwz r0,0(r3)`; when non-zero, `0x80228FF0(this+8, 0)` starts
///   the walk, each iteration reads the next node with
///   `0x80228FF0(this+8, node)`, calls `0x8016FE40(this, node)` and advances;
///   after the loop `0x80228DD0(this+8, 20)`.
///
/// # Arguments
/// * `this` - owner of the list flag at `+0` and the list at `+8` (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the flag test, the three call targets, the `20` size and the
/// loop order are literal.
pub unsafe fn clear_node_list_8016f980(this: u32) {
    let base = this as usize;
    if read_u32(base) != 0 {
        let mut node = platform::call2(0x8022_8FF0, this.wrapping_add(8), 0);
        while node != 0 {
            let next = platform::call2(0x8022_8FF0, this.wrapping_add(8), node);
            platform::call2(0x8016_FE40, this, node);
            node = next;
        }
    }
    platform::call2(0x8022_8DD0, this.wrapping_add(8), 20);
}

// ---------------------------------------------------------------------------
// 0x8016FC70 - build a screen rectangle from four integer bounds
// ---------------------------------------------------------------------------

/// Converts four integer bounds to singles, builds the `0x801C1350`
/// rectangle, runs the three `0x801C` setup calls and the `0x8016FA10`
/// submit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016FC70`.
/// - Address: `0x8016FC70`, extent `192` bytes, ending at the `bclr 20,0` at
///   `0x8016FD2C`; the next word is the `0x8016FD30` prologue.
/// - Table: none - no data word points at `0x8016FC70` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: four `xoris ...,0x8000` + `lis 0x4330` + `lfd`/`fsubs` pairs
///   with the `0x8042ACC0` double (`2^52 + 2^31`) convert the signed
///   `r4`, `r4+r6`, `r5`, `r5+r7` words to singles `f3`, `f4`, `f1`, `f2`;
///   `0x801C1350(r1+0x38, f1..f6)`; `0x801C9840(r1+0x38, 1)`;
///   `0x801C04D0(r1+8)`; `0x801C9940(r1+8, 0)`; `0x801C9A60(0)`;
///   `0x8016FA10(this)`.
///
/// # Arguments
/// * `this` - object forwarded to `0x8016FA10` (r3).
/// * `row` - first vertical bound (r4).
/// * `column` - first horizontal bound (r5).
/// * `height` - added to `row` for the second bound (r6).
/// * `width` - added to `column` for the second bound (r7).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the four signed conversions, every call, the stack slots and the
/// final receiver are literal; only the rectangle's field order is unnamed.
pub unsafe fn flush_text_page_ortho_8016fc70(this: u32, row: u32, column: u32, height: u32, width: u32) {
    let mut rect = GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    let mut cell = GuestLocal::at_frame_unwritten(8, [0u32; 11]);
    let f3 = row as i32 as f32;
    let f4 = row.wrapping_add(height) as i32 as f32;
    let f1 = column as i32 as f32;
    let f2 = column.wrapping_add(width) as i32 as f32;
    let build = crate::platform::guest_fn!(
        0x801C_1350,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    // observed: `lfs f5,-0x5338(r2)` / `lfs f6,-0x5334(r2)`, the near and far planes.
    let near = platform::read_f32(0x8042_DD48);
    let far = platform::read_f32(0x8042_DD4C);
    build(rect.as_ptr() as u32, f1, f2, f3, f4, near, far);
    platform::call2(0x801C_9840, rect.as_ptr() as u32, 1);
    platform::call1(0x801C_04D0, cell.as_ptr() as u32);
    platform::call2(0x801C_9940, cell.as_ptr() as u32, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call1(0x8016_FA10, this);
}

// ---------------------------------------------------------------------------
// 0x80170000 - the 0x8016F870 variant with a doubled count
// ---------------------------------------------------------------------------

/// Same submit path as `0x8016F870`, but the formatted count from
/// `0x802E4390` is doubled before `0x801704D0` receives it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170000`.
/// - Address: `0x80170000`, extent `272` bytes, ending at the `bclr 20,0` at
///   `0x8017010C`; the next word is the `0x80170110` prologue.
/// - Table: none - no data word points at `0x80170000` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: the `0x8016F870` shape with `0x802E4390` in place of
///   `0x802E15DC`, `rlwinm r0,r3,1,0,30` doubling its result, and
///   `0x801704D0` as the final submit; the same `[this+0x15]` gate,
///   `-36`/halving, `4`/`-4` step, `0x800046B4` clear and `0x801D4710`
///   release.
///
/// # Arguments
/// * `this` - object holding the buffer descriptor at `+0` (r3).
/// * `a1`..`a6` - the six words forwarded to `0x801704D0` (r4..r9).
/// * `format` - format word given to `0x802E4390` (r10).
/// * `arg` - first incoming stack word, the format argument.
/// * `f1` - float forwarded to `0x801704D0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `[this]` must be a valid text buffer descriptor and the six forwarded
/// words must suit `0x801704D0`.
///
/// # Confidence
/// medium - the call sequence, the doubling and the step select are literal;
/// the roles of `0x801704D0`/`0x802E4390` are inferred from the twin above.
pub unsafe fn format_and_submit_buffer_80170000(
    this: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    format: u32,
    arg: u32,
    f1: f32,
) {
    let base = this as usize;
    let base_view = Obj8016f870::at(base);
    if base_view.unk_15() == 0 {
        return;
    }
    let step = if a6 == 1 { 0xFFFF_FFFC } else { 4 };
    let raw = platform::call2(0x801D_4860, base_view.unk_0(), 4);
    let size = raw.wrapping_sub(36) >> 1;
    platform::call2(0x801D_49A0, base_view.unk_0(), 0);
    let buffer = platform::call3(0x801D_4460, base_view.unk_0(), size, step);
    if buffer == 0 {
        return;
    }
    platform::call3(0x8000_46B4, buffer, 0, size);
    let count = platform::call4(0x802E_4390, buffer, size, format, arg);
    let submit = crate::platform::guest_fn!(
        0x8017_04D0,
        fn(u32, u32, u32, u32, u32, u32, u32, u32, u32, f32)
    );
    submit(this, a1, a2, a3, a4, a5, a6, buffer, count.wrapping_shl(1), f1);
    platform::call2(0x801D_4710, base_view.unk_0(), buffer);
}

// ---------------------------------------------------------------------------
// 0x80170410 - build the second screen rectangle from four integer bounds
// ---------------------------------------------------------------------------

/// Converts four integer bounds to singles and runs the `0x801C1350`
/// rectangle setup, then the `0x801701A0` submit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170410`.
/// - Address: `0x80170410`, extent `192` bytes, ending at the `bclr 20,0` at
///   `0x801704CC`; the next word is the `0x801704D0` prologue.
/// - Table: none - no data word points at `0x80170410` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: the `0x8016FC70` sequence with the same four signed
///   `xoris`/`0x4330`/`0x8042ACC0` conversions, `0x801C1350(r1+0x38, f1..f6)`,
///   `0x801C9840(r1+0x38, 1)`, `0x801C04D0(r1+8)`,
///   `0x801C9940(r1+8, 0)`, `0x801C9A60(0)`, ending in
///   `0x801701A0(this)`.
///
/// # Arguments
/// * `this` - object forwarded to `0x801701A0` (r3).
/// * `row` - first vertical bound (r4).
/// * `column` - first horizontal bound (r5).
/// * `height` - added to `row` for the second bound (r6).
/// * `width` - added to `column` for the second bound (r7).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the four signed conversions, every call and the final receiver are
/// literal.
pub unsafe fn draw_rect_cell_80170410(this: u32, row: u32, column: u32, height: u32, width: u32) {
    let mut rect = GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    let mut cell = GuestLocal::at_frame_unwritten(8, [0u32; 11]);
    let f3 = row as i32 as f32;
    let f4 = row.wrapping_add(height) as i32 as f32;
    let f1 = column as i32 as f32;
    let f2 = column.wrapping_add(width) as i32 as f32;
    let build = crate::platform::guest_fn!(
        0x801C_1350,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    // observed: `lfs f5,-0x5338(r2)` / `lfs f6,-0x5334(r2)`, the near and far planes.
    let near = platform::read_f32(0x8042_DD48);
    let far = platform::read_f32(0x8042_DD4C);
    build(rect.as_ptr() as u32, f1, f2, f3, f4, near, far);
    platform::call2(0x801C_9840, rect.as_ptr() as u32, 1);
    platform::call1(0x801C_04D0, cell.as_ptr() as u32);
    platform::call2(0x801C_9940, cell.as_ptr() as u32, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call1(0x8017_01A0, this);
}

// ---------------------------------------------------------------------------
// 0x80170A00 - normalise a three-float vector to unit length
// ---------------------------------------------------------------------------

/// Measures the vector at `this` with `0x801C14C0` and, when it is longer
/// than epsilon, scales all three components to the `0x8042DD58` target.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170A00`.
/// - Address: `0x80170A00`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x80170A80`; three zero words follow.
/// - Table: none - no data word points at `0x80170A00` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `bl 0x801C14C0(this)` returns the length; `fabs` then
///   `fcmpo`/`cror 2,0,2` against the `0x8042DD54` epsilon, so the body
///   returns `0` when `|length| <= epsilon`; otherwise
///   `scale = 0x8042DD58 / length` and `+0`, `+4`, `+8` are multiplied by it
///   with `fmuls`, stored back, and `1` is returned.
///
/// # Arguments
/// * `this` - vector of three singles at `+0`, `+4`, `+8` (r3).
///
/// # Returns
/// `1` when the vector was scaled, `0` when it was at or below epsilon.
///
/// # Confidence
/// high - the compare polarity, the three `fmuls` and the `0`/`1` returns are
/// literal; `0x801C14C0` reads as a length.
pub unsafe fn set_vector_length_80170a00(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj80170a00::at(base);
    let length = crate::platform::guest_fn!(0x801C_14C0, fn(u32) -> f32)(this);
    let magnitude = length.abs();
    if magnitude > read_f32(0x8042_DD54) {
        let scale = read_f32(0x8042_DD58) / length;
        let x = base_view.unk_0();
        let y = base_view.unk_4();
        let z = base_view.unk_8();
        base_view.set_unk_0(x * scale);
        base_view.set_unk_4(y * scale);
        base_view.set_unk_8(z * scale);
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80170A90 - rotate a two-float pair by a halfword angle
// ---------------------------------------------------------------------------

/// Rotates the `+4`/`+8` pair of `this` by the halfword at `angle`,
/// scaled by `1/256`, using the `0x80237C40`/`0x80237BD0` sine pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170A90`.
/// - Address: `0x80170A90`, extent `168` bytes, ending at the `bclr 20,0` at
///   `0x80170B34`; two zero words follow.
/// - Table: none - no data word points at `0x80170A90` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: `lha r0,0(r4)` / `sth` / `psq_l ...,1,3` (GQR3 unsigned
///   halfword to single), `fmuls` by the `0x8042DD50` `1/256`, `bl
///   0x80237C40`; the same halfword conversion runs again into
///   `0x80237BD0`; the pair is `(first*[+4] - second*[+8])` and
///   `(second*[+4] + first*[+8])`, stored at `+4`/`+8`.
///
/// # Arguments
/// * `this` - pair at `+4`/`+8` (r3).
/// * `angle` - pointer to a halfword angle, read unsigned, in `1/256` units (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the loads, scaling, both call targets and the four products are
/// literal; the `psq_l ...,1,3` GQR3 conversion and the sine/cosine roles are
/// read from the encoding, not from a symbol.
pub unsafe fn rotate_vector_yz_80170a90(this: u32, angle: u32) {
    let base = this as usize;
    let base_view = Obj80170a90::at(base);
    let scale = read_f32(0x8042_DD50);
    let raw = read_u16(angle as usize) as f32;
    let first = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(raw * scale);
    let raw_again = read_u16(angle as usize) as f32;
    let second = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(raw_again * scale);
    let x = base_view.unk_4();
    let z = base_view.unk_8();
    let a = first * x;
    let b = second * z;
    let c = second * x;
    let d = first * z;
    base_view.set_unk_4(a - b);
    base_view.set_unk_8(c + d);
}

// ---------------------------------------------------------------------------
// 0x80170B40 - rotate the +0/+8 pair by a halfword angle
// ---------------------------------------------------------------------------

/// Rotates the `+0`/`+8` pair of `this` by the halfword at `angle`,
/// scaled by `1/256`, using the `0x80237C40`/`0x80237BD0` sine pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170B40`.
/// - Address: `0x80170B40`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x80170BE8`; one zero word follows.
/// - Table: none - no data word points at `0x80170B40` (unreferenced `.text`
///   start; the preceding word is zero).
/// - Observed: the same `lha`/`sth`/`psq_l ...,1,3` and `1/256` conversion,
///   `0x80237C40` into `f31`, `0x80237BD0` into `f1` with `f2 = -f1`; the
///   pair is `(-second*[+0] + first*[+8])` stored at `+8` and
///   `(first*[+0] + second*[+8])` stored at `+0`.
///
/// # Arguments
/// * `this` - pair at `+0`/`+8` (r3).
/// * `angle` - pointer to a halfword angle, read unsigned, in `1/256` units (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, product and store is literal; the GQR3 conversion
/// and the sine/cosine roles are read from the encoding.
pub unsafe fn rotate_vector_xz_80170b40(this: u32, angle: u32) {
    let base = this as usize;
    let base_view = Obj80170b40::at(base);
    let scale = read_f32(0x8042_DD50);
    let raw = read_u16(angle as usize) as f32;
    let first = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(raw * scale);
    let raw_again = read_u16(angle as usize) as f32;
    let second = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(raw_again * scale);
    let z = base_view.unk_8();
    let x = base_view.unk_0();
    let a = first * z;
    let b = second * z;
    let c = -second * x;
    let d = first * x;
    base_view.set_unk_8(c + a);
    base_view.set_unk_0(d + b);
}

// ---------------------------------------------------------------------------
// 0x80170938 - empty leaf after the 0x801AC500 tail branch
// ---------------------------------------------------------------------------

/// Empty leaf: the original is a single `bclr 20,0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170938`.
/// - Address: `0x80170938`, extent `4` bytes, the `bclr 20,0` itself;
///   `0x80170934` is the tail `b 0x801AC500` and one zero word follows.
/// - Table: none - no data word points at `0x80170938` (unreferenced `.text`
///   start; the preceding word is the branch).
/// - Observed: only `4E800020`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing - the empty leaf.
///
/// # Confidence
/// medium - the word is a lone `blr` in alignment padding after a tail
/// branch, so it may be reached only through a computed pointer.
pub unsafe fn noop_80170938() {}

// ===========================================================================
// Lane P94 (deferred slice `work/phase15/deferred/d05.tsv`) - ten starts in
// `0x8014A410..0x80169A30`
// ===========================================================================
//
// The deferred pool holds starts that an earlier lane report mentioned and
// that were still bodyless. Every extent below is a recursive-descent
// measurement on `work/dol/main.elf`; each start is a standard `stwu` and the
// word before it is zero.

// ---------------------------------------------------------------------------
// 0x8014A410 - walk five +0x30 links testing virtual slot +0x0C
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links, stopping at the first whose virtual slot
/// `+0x0C` reports non-zero, then runs the `+0x30` fallback and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014A410`; reached from the
///   data word at `0x803265D4`.
/// - Address: `0x8014A410`, extent 220 bytes, ending at the `bclr 20,0` at
///   `0x8014A4E8`; one zero word follows.
/// - Table: single data word at `0x803265D4` (no `functions.tsv` run base).
/// - Observed: `lwz r3,0x30(r31)`; `lwz r12,0x0(r3)` /
///   `lwz r12,0x0C(r12)` / `mtctr` / `bcctr`; `cmpi r3,0` + `bne` leave the
///   parent in `r31`; `lwz r31,0x30(r31)` descends. That pair repeats five
///   times (`0x8014A444`, `0x8014A464`, `0x8014A484`, `0x8014A4A4`). After the
///   fifth zero test, `lwz r3,0x30(r31)` + `bl 0x8014A4F0` replaces `r31`
///   with the result; finally `mr r3,r31` + `bl 0x8015F930`.
///
/// # Arguments
/// * `this` - head of the `+0x30` chain (r3).
///
/// # Returns
/// Nothing; the result of the final `0x8015F930` call is ignored.
///
/// # Confidence
/// medium - the five unrolled tests, the `+0x30` descent, the `+0x0C` virtual
/// call, the `0x8014A4F0` fallback and the final `0x8015F930` are literal; the
/// interfaces behind `+0x0C` and `0x8014A4F0` are unnamed.
pub unsafe fn get_ancestor_number_8014a410(this: u32) -> u32 {
    let mut node = this;
    let mut matched = false;
    for probe in 0..5 {
        let child = Obj8014a410::at(node as usize).unk_30();
        let vtable = read_u32(child as usize);
        let test = read_u32(vtable as usize + 0x0C) as usize;
        if platform::call1(test, child) != 0 {
            matched = true;
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            node = Obj8014a410::at(node as usize).unk_30();
        }
    }
    if !matched {
        let child = Obj8014a410::at(node as usize).unk_30();
        node = platform::call1(0x8014_A4F0, child);
    }
    // observed: the result of `0x8015F930` stays in r3 through the epilogue.
    platform::call1(0x8015_F930, node)
}

// ---------------------------------------------------------------------------
// 0x80163300 - remove the list nodes whose +0x0C key is below `key`
// ---------------------------------------------------------------------------

/// Walks the list at `0x80377AB0` and runs the `+0x0C` virtual method on every
/// node whose key byte at `+0x0C` is below `key`, stopping at the first key
/// that is not below it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80163300`; the preceding
///   word is zero and no data word names the start.
/// - Address: `0x80163300`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x80163384`; one zero word follows.
/// - Table: none - no data word in `main.dol` points at `0x80163300`
///   (deferred pool).
/// - Observed: `li r4,0`; `lis r31,0x8037` / `addi r3,r31,31408`
///   (`0x80377AB0`); `bl 0x80228FF0` starts the walk. The loop loads
///   `lbz r0,0x0C(node)`, `cmpl r0,r29`, and `bc 4,0` leaves when
///   `key_byte >= key`; otherwise `lwz r12,0(r30)` / `lwz r12,0x0C(r12)` /
///   `bcctr` runs the virtual method, then `bl 0x80228FF0(list, node)` yields
///   the next node.
///
/// # Arguments
/// * `key` - lower bound compared unsigned with the `+0x0C` byte (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the compare polarity, the `+0x0C` virtual slot and both
/// `0x80228FF0` calls are literal; that helper's role as the list successor is
/// inferred from its `(list, node)` shape.
pub unsafe fn notify_list_until_key_80163300(key: u32) {
    let mut node = platform::call2(0x8022_8FF0, 0x8037_7AB0, 0);
    while node != 0 {
        if Obj80163390::at(node as usize).unk_c() as u32 >= key {
            break;
        }
        let vtable = Obj80163390::at(node as usize).unk_8();
        platform::call1(read_u32(vtable as usize + 0x0C) as usize, node);
        node = platform::call2(0x8022_8FF0, 0x8037_7AB0, node);
    }
}

// ---------------------------------------------------------------------------
// 0x80163420 - remove the list nodes whose +0x0C key is in `[lower, upper]`
// ---------------------------------------------------------------------------

/// Walks the list at `0x80377AB0` and runs the `+0x0C` virtual method on every
/// node whose key byte at `+0x0C` lies in the inclusive range
/// `lower..=upper`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80163420`; the preceding
///   word is zero and no data word names the start.
/// - Address: `0x80163420`, extent 156 bytes, ending at the `bclr 20,0` at
///   `0x801634B8`; one zero word follows.
/// - Table: none - no data word in `main.dol` points at `0x80163420`
///   (deferred pool).
/// - Observed: the same `0x80377AB0` walk with `0x80228FF0`. The loop loads
///   `lbz r0,0x0C(node)`, compares with `r29` (the r4 argument) and
///   `bc 12,1` leaves when `key_byte > upper`; it compares with `r28` (the r3
///   argument) and `bc 12,0` skips the virtual call when
///   `key_byte < lower`; otherwise `lwz r12,0(r30)` / `lwz r12,0x0C(r12)` /
///   `bcctr` runs it.
///
/// # Arguments
/// * `lower` - inclusive lower bound (r3).
/// * `upper` - inclusive upper bound (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both compare polarities, the `+0x0C` virtual slot and the
/// `0x80228FF0` walk are literal; the successor role of the helper is
/// inferred.
pub unsafe fn notify_list_in_key_range_80163420(lower: u32, upper: u32) {
    let mut node = platform::call2(0x8022_8FF0, 0x8037_7AB0, 0);
    while node != 0 {
        let key = Obj80163390::at(node as usize).unk_c() as u32;
        if key > upper {
            break;
        }
        if key >= lower {
            let vtable = Obj80163390::at(node as usize).unk_8();
            platform::call1(read_u32(vtable as usize + 0x0C) as usize, node);
        }
        node = platform::call2(0x8022_8FF0, 0x8037_7AB0, node);
    }
}

// ---------------------------------------------------------------------------
// 0x801639A0 - build a translated identity matrix into +0x34..+0x60
// ---------------------------------------------------------------------------

/// Runs `0x80163A60`, builds an identity matrix at the original's `r1+0x18`
/// translated by the `+0x88/+0x8C/+0x90` floats, copies its twelve words into
/// `this+0x34..0x60`, then runs `0x80163A90`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801639A0`; reached from the
///   data word at `0x803294D0`.
/// - Address: `0x801639A0`, extent 192 bytes, ending at the `bclr 20,0` at
///   `0x80163A5C`; the callee `0x80163A60` begins immediately after.
/// - Table: single data word at `0x803294D0` (no `functions.tsv` run base).
/// - Observed: `bl 0x80163A60(this)`; `addi r3,r1,0x18` + `bl 0x801C04D0`
///   writes the identity matrix; `lfs f1,0x88(this)`, `lfs f2,0x8C(this)`,
///   `lfs f3,0x90(this)` are passed with `r3 = r4 = r1+0x18` to
///   `0x801C0C10` (copy then add the translation); the resulting twelve words
///   at `r1+0x18..0x44` are copied to `this+0x34..0x60`; `bl 0x80163A90(this)`.
///
/// # Arguments
/// * `this` - object receiving the matrix at `+0x34..0x60` (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, float source and copy is literal; `0x801C04D0` is the
/// identity writer and `0x801C0C10` the source-to-destination translate build
/// read from their own listings, while the meaning of the `+0x34` matrix is
/// inferred.
pub unsafe fn rebuild_transform_matrix_801639a0(this: u32) {
    let obj801639a0 = Obj801639a0::at(this as usize);
    platform::call1(0x8016_3A60, this);
    let mut matrix = GuestLocal::at_frame_unwritten(0x18, [0u32; 12]);
    platform::call1(0x801C_04D0, matrix.as_mut_ptr() as u32);
    let translate = crate::platform::guest_fn!(0x801C_0C10, fn(f32, f32, f32, u32, u32) -> u32);
    translate(
        obj801639a0.unk_88(),
        obj801639a0.unk_8c(),
        obj801639a0.unk_90(),
        matrix.as_mut_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    let base = this as usize;
    for i in 0..12u32 {
        Obj801639a0Base::at(base).set_unk_34_by_4((i as usize), read_u32(matrix.as_ptr() as usize + (i as usize) * 4));
    }
    platform::call1(0x8016_3A90, this);
}

// ---------------------------------------------------------------------------
// 0x801648B0 - destroy one entry or the whole global array by index
// ---------------------------------------------------------------------------

/// Removes one entry of the global object array at `0x8042A3D4` when `index`
/// is non-negative, or destroys and frees the whole array when it is negative;
/// the `0x80164A40` tail then runs for every call.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801648B0`; the preceding
///   word is zero and no data word names the start.
/// - Address: `0x801648B0`, extent 224 bytes, ending at the `bclr 20,0` at
///   `0x8016498C`; the next `stwu` function at `0x80164990` follows.
/// - Table: none - no data word in `main.dol` points at `0x801648B0`
///   (deferred pool).
/// - Observed: `lwz r30,0xFFFFAD54(r13)` (`0x8042A3D4`); a null table skips
///   everything. `rlwinm r31,r3,2,0,29` makes the slot and `lwzx r0,r30,r31`
///   must be non-zero. `cmpi r3,0` + `bc 12,0` send a negative index to the
///   loop arm: `lwz r0,0xFFFFAD50(r13)` (`0x8042A3D0`) is the count, every
///   non-zero `[cursor]` gets virtual slot `+0x18` with `r4 = 1`, then the
///   array is freed through `0x802B9280` and `0x8042A3D4` is cleared. The
///   non-negative arm runs the same virtual call on `[table + index*4]` and
///   stores zero there. Both arms reach `0x80164A40(index)`.
///
/// # Arguments
/// * `index` - signed array index (r3); negative means "all entries".
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every compare, slot calculation, virtual slot, free and clear is
/// literal; the array's element type and the meaning of `0x80164A40` are
/// inferred.
pub unsafe fn release_table_entry_801648b0(index: i32) {
    let table = read_u32(0x8042_A3D4);
    if table != 0 {
        let slot = (index as u32) << 2;
        let entry = Obj801648b0Table::at(table as usize).unk_0_by_1(slot as usize);
        if entry != 0 {
            if index < 0 {
                let count = read_u32(0x8042_A3D0);
                let mut cursor = table as usize;
                let mut i = 0u32;
                while i < count {
                    let object = read_u32(cursor);
                    if object != 0 {
                        let vtable = read_u32(object as usize);
                        platform::call2(
                            read_u32(vtable as usize + 0x18) as usize,
                            object,
                            1,
                        );
                    }
                    cursor += 4;
                    i += 1;
                }
                platform::call1(0x802B_9280, table);
                write_u32(0x8042_A3D4, 0);
            } else {
                let vtable = read_u32(entry as usize);
                platform::call2(read_u32(vtable as usize + 0x18) as usize, entry, 1);
                Obj801648b0Table::at(table as usize).set_unk_0_by_1(slot as usize, 0);
            }
        }
    }
    platform::call1(0x8016_4A40, index as u32);
}

// ---------------------------------------------------------------------------
// 0x80164D60 - tear down one indexed entry with a copied matrix and flag
// ---------------------------------------------------------------------------

/// Copies the matrix behind `0x80164B30(index)` into the original's `r1+0x10`
/// slot, calls virtual slot `+0x24` on the indexed global object with that
/// matrix and the `0x80164B40` flag byte, then runs the `0x8042A3DC` and
/// `0x80259110`/`90`/`80259280` teardown tails.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80164D60`; the preceding
///   word is zero and no data word names the start.
/// - Address: `0x80164D60`, extent 196 bytes, ending at the `bclr 20,0` at
///   `0x80164E20`; one zero word follows.
/// - Table: none - no data word in `main.dol` points at `0x80164D60`
///   (deferred pool).
/// - Observed: `lwz r4,0xFFFFAD54(r13)` (`0x8042A3D4`) and
///   `lwzx r0,r4,r31` must both be non-zero. `bl 0x80164B30` leaves a pointer
///   at `r1+8`; `0x802540B0(r1+8, r1+0x10)` copies the matrix behind it (its
///   `0x801C0500` call writes twelve words). `bl 0x80164B40` supplies the low
///   byte. The virtual call is `lwz r3,[table+index*4]`,
///   `lwz r12,0x24(vtable)` with `r4 = r1+0x10`, `r5 = byte`,
///   `r6 = [0x8042A3CC]`. The tail clears one `0x8042A3DC` slot through
///   `0x802C6660` and calls `0x80259110`, `0x80259190`, `0x80259280` on
///   `0x8042A3CC`.
///
/// # Arguments
/// * `index` - array index (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, slot and offset is literal; the copied object is the
/// matrix read by `0x802540B0` through `0x801C0500`, and the virtual slot
/// `+0x24` interface is unnamed.
pub unsafe fn calc_scene_view_for_draw_80164d60(index: i32) {
    let table = read_u32(0x8042_A3D4);
    let slot = ((index as u32) << 2) as usize;
    if table != 0 && Obj80164d60Table::at(table as usize).unk_0_by_1(slot) != 0 {
        let key = crate::platform::guest_fn!(0x8016_4B30, fn() -> u32)();
        let key_slot = GuestLocal::at_frame(8, [key]);
        let mut matrix = GuestLocal::at_frame_unwritten(0x10, [0u32; 12]);
        platform::call2(
            0x8025_40B0,
            key_slot.as_ptr() as u32,
            matrix.as_mut_ptr() as u32,
        );
        let flag = crate::platform::guest_fn!(0x8016_4B40, fn() -> u32)() as u8;
        let object = Obj80164d60Table::at(table as usize).unk_0_by_1(slot);
        let vtable = read_u32(object as usize);
        platform::call4(
            read_u32(vtable as usize + 0x24) as usize,
            object,
            matrix.as_mut_ptr() as u32,
            flag as u32,
            read_u32(0x8042_A3CC),
        );
    }
    let pool = read_u32(0x8042_A3DC);
    if pool != 0 {
        let object = Obj80164d60Pool::at(pool as usize).unk_0_by_1(slot);
        if object != 0 {
            platform::call2(0x802C_6660, object, read_u32(0x8042_A3CC));
        }
    }
    platform::call1(0x8025_9110, read_u32(0x8042_A3CC));
    platform::call1(0x8025_9190, read_u32(0x8042_A3CC));
    platform::call1(0x8025_9280, read_u32(0x8042_A3CC));
}

// ---------------------------------------------------------------------------
// 0x80165780 - forward to virtual slot +0x40 when +4 accepts the descriptor
// ---------------------------------------------------------------------------

/// If `[this+4]` accepts the descriptor `0x803086B4`, forwards `message` to
/// its virtual slot `+0x40`; otherwise it forwards to the null pointer exactly
/// as the original does.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80165780`; the preceding
///   word is zero and no data word names the start.
/// - Address: `0x80165780`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x8016581C`; the next `stwu` function at `0x80165820` follows.
/// - Table: none - no data word in `main.dol` points at `0x80165780`
///   (deferred pool).
/// - Observed: `lwz r31,4(this)`; when non-zero,
///   `lis r4,0x8030` / `addi r4,r4,-31052` (`0x803086B4`) is stored at
///   `r1+8` and `lwz r12,8(vtable)` / `bcctr` is called with `r4 = r1+8`;
///   a non-zero result sets `r30 = 1`. `cmpi r30,0` then selects `r31` or
///   zero, and `lwz r12,0x40(vtable)` / `bcctr` is called with `r4 = r29`.
///
/// # Arguments
/// * `this` - object whose `+4` member is probed (r3).
/// * `message` - word forwarded as the virtual call's `r4` (r4).
///
/// # Returns
/// The virtual slot `+0x40` result in `r3`.
///
/// # Confidence
/// medium - the descriptor, the `+8` probe and the `+0x40` forward are
/// literal; the descriptor's meaning and the `message` type are inferred.
pub unsafe fn forward_if_supported_80165780(this: u32, message: u32) -> u32 {
    let obj80165780 = Obj80165780::at(this as usize);
    let target = obj80165780.unk_4();
    let mut supported = 0u32;
    if target != 0 {
        let descriptor = GuestLocal::at_frame(0x08, [0x802F_86B4u32]);
        let vtable = read_u32(target as usize);
        if platform::call2(
            read_u32(vtable as usize + 0x08) as usize,
            target,
            descriptor.as_ptr() as u32,
        ) != 0
        {
            supported = 1;
        }
    }
    let chosen = if supported != 0 { target } else { 0 };
    let vtable = read_u32(chosen as usize);
    platform::call2(read_u32(vtable as usize + 0x40) as usize, chosen, message)
}

// ---------------------------------------------------------------------------
// 0x801661D0 - call 0x80166280 for every child reported by +4
// ---------------------------------------------------------------------------

/// If `[this+4]` accepts descriptor `0x80308588`, walks the count at
/// `chosen+0x18` and calls `0x80166280(this, index)` for each entry.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801661D0`; reached from the
///   data word at `0x8032952C`.
/// - Address: `0x801661D0`, extent 172 bytes, ending at the `bclr 20,0` at
///   `0x80166278`; one zero word follows.
/// - Table: single data word at `0x8032952C` (no `functions.tsv` run base).
/// - Observed: `lwz r31,4(this)`; `lis r4,0x8030` / `addi r4,r4,-31352`
///   (`0x80308588`) goes to `lwz r12,8(vtable)` / `bcctr` with `r4 = r1+8`;
///   a non-zero result keeps `r31`, otherwise `li r31,0`.
///   `lwz r30,0x18(r31)` is the count; the loop is `cmp r31,r30` +
///   `bc 12,0` with `mr r3,r29` / `mr r4,r31` / `bl 0x80166280` and
///   `addi r31,r31,1`.
///
/// # Arguments
/// * `this` - object whose `+4` sub-object supplies the child count (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the descriptor probe, the `+0x18` count and the loop polarity are
/// literal; the meaning of `0x80166280` and the child record are inferred.
pub unsafe fn run_indexed_helper_loop_801661d0(this: u32) {
    let obj80165780 = Obj80165780::at(this as usize);
    let target = obj80165780.unk_4();
    let mut supported = 0u32;
    if target != 0 {
        let descriptor = GuestLocal::at_frame(0x08, [0x802F_8588u32]);
        let vtable = read_u32(target as usize);
        if platform::call2(
            read_u32(vtable as usize + 0x08) as usize,
            target,
            descriptor.as_ptr() as u32,
        ) != 0
        {
            supported = 1;
        }
    }
    let chosen = if supported != 0 { target } else { 0 };
    let chosen_view = Obj80165780Target::at(chosen as usize);
    let count = chosen_view.unk_18();
    let mut index = 0u32;
    while (index as i32) < count as i32 {
        platform::call2(0x8016_6280, this, index);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80166DD0 - call 0x80166E80 for every child reported by +4
// ---------------------------------------------------------------------------

/// If `[this+4]` accepts descriptor `0x803085F0`, walks the count at
/// `chosen+0x18` and calls `0x80166E80(this, index)` for each entry.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80166DD0`; reached from the
///   data word at `0x8032955C`.
/// - Address: `0x80166DD0`, extent 172 bytes, ending at the `bclr 20,0` at
///   `0x80166E78`; one zero word follows.
/// - Table: single data word at `0x8032955C` (no `functions.tsv` run base).
/// - Observed: the same shape as `run_indexed_helper_loop_801661d0` with the descriptor
///   `lis r4,0x8030` / `addi r4,r4,-31248` (`0x803085F0`) and the per-entry
///   call `bl 0x80166E80`; the count is `lwz r30,0x18(r31)` and the loop is
///   `cmp r31,r30` + `bc 12,0`.
///
/// # Arguments
/// * `this` - object whose `+4` sub-object supplies the child count (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the descriptor probe, the `+0x18` count and the loop polarity are
/// literal; the meaning of `0x80166E80` and the child record are inferred.
pub unsafe fn run_indexed_helper_loop_80166dd0(this: u32) {
    let obj80165780 = Obj80165780::at(this as usize);
    let target = obj80165780.unk_4();
    let mut supported = 0u32;
    if target != 0 {
        let descriptor = GuestLocal::at_frame(0x08, [0x802F_85F0u32]);
        let vtable = read_u32(target as usize);
        if platform::call2(
            read_u32(vtable as usize + 0x08) as usize,
            target,
            descriptor.as_ptr() as u32,
        ) != 0
        {
            supported = 1;
        }
    }
    let chosen = if supported != 0 { target } else { 0 };
    let chosen_view = Obj80165780Target::at(chosen as usize);
    let count = chosen_view.unk_18();
    let mut index = 0u32;
    while (index as i32) < count as i32 {
        platform::call2(0x8016_6E80, this, index);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80169A30 - advance the +6 slot index modulo the handle's entry count
// ---------------------------------------------------------------------------

/// Reports the current `+6` index to the optional object at `[this+0x2C]`
/// through virtual slot `+0x10`, then advances that halfword index modulo the
/// entry count returned by `0x8023B360(handle)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80169A30`; reached from the
///   data word at `0x80329668`.
/// - Address: `0x80169A30`, extent 144 bytes, ending at the `bclr 20,0` at
///   `0x80169ABC`; the next `stwu` function at `0x80169AC0` follows.
/// - Table: single data word at `0x80329668` (no `functions.tsv` run base).
/// - Observed: `mr r7,r4`, `mr r30,r6`, `mr r29,r5`;
///   `lwz r3,0x2C(this)` and `lhz r31,6(slot)`. When the object is non-zero,
///   `lwz r0,0(handle)` is stored at `r1+8` and virtual slot `+0x10` is called
///   with `r4 = index`, `r5 = r7` (the r4 argument), `r6 = r1+8`. Then
///   `mr r3,r29` + `bl 0x8023B360` gives the count; `addi r4,r31,1`,
///   `divwu`/`mullw`/`subf` compute `(index+1) % count`, and `sth` writes it
///   back to `6(r30)`.
///
/// # Arguments
/// * `this` - owner of the optional `+0x2C` reporter (r3).
/// * `message` - word forwarded as the virtual call's `r5` (r4).
/// * `handle` - container handle whose first word is passed and whose
///   `0x8023B360` entry count bounds the index (r5).
/// * `slot` - record whose `+6` halfword is the index (r6).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the virtual slot, the stack word, the modulo idiom and the store
/// are literal; the handle/slot roles are inferred from their use. A zero
/// entry count traps in the original `divwu`; the Rust arm returns zero there
/// instead.
pub unsafe fn advance_slot_index_80169a30(this: u32, message: u32, handle: u32, slot: u32) {
    let obj80169a30 = Obj80169a30::at(this as usize);
    let slot_view = Obj80169a30Slot::at(slot as usize);
    let object = obj80169a30.unk_2c();
    let index = slot_view.unk_6();
    if object != 0 {
        let held = GuestLocal::at_frame(8, [read_u32(handle as usize)]);
        let vtable = read_u32(object as usize);
        platform::call4(
            read_u32(vtable as usize + 0x10) as usize,
            object,
            index as u32,
            message,
            held.as_ptr() as u32,
        );
    }
    let count = platform::call1(0x8023_B360, handle);
    // With a zero divisor divwu produces zero, leaving the dividend intact.
    let incremented = index as u32 + 1;
    let next = incremented.checked_rem(count).unwrap_or(incremented);
    slot_view.set_unk_6(next as u16);
}

// ---------------------------------------------------------------------------
// 0x8014B130 - tear down the `+0x520` member chain and optionally free
// ---------------------------------------------------------------------------

/// Destroys the seven null-guarded members built from `this+0x520`, then the
/// four `+0x394` views and the base object, and frees `this` when `deleting`
/// is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014B130`; reached from the
///   data word at `0x8032667C`.
/// - Address: `0x8014B130`, extent 388 bytes, ending at the `bclr 20,0` at
///   `0x8014B2B0`; the preceding word is zero.
/// - Table: word at `0x8032667C` (single pointer site in slice w02).
/// - Observed: with `base = this+0x520`, the members at `base+0x704`,
///   `+0x5E0`, `+0x4BC`, `+0x398` and `+0x274` are passed to
///   `0x802D7B20(member, 0)`; `base+0x13C` gets the vtable `0x80339958`, is
///   passed to `0x8016D4B0`, then released; `base+0x18` is released. The
///   `0x8007F810(this+0x424,-1)`, `0x801676A0(this+0x3F8,-1)`,
///   `0x80169D20(this+0x3B4,-1)`, `0x80069060(this+0x394,-1)` and
///   `0x800642B0(this,0)` tails follow; a positive `deleting` runs
///   `0x80162920(this)`.
///
/// # Arguments
/// * `this` - object to tear down, or zero to return immediately (r3).
/// * `deleting` - positive to free the allocation (r4).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every offset, vtable and call is literal; the member roles are
/// inferred from the destructor shape and the `addic.` null tests.
pub unsafe fn teardown_members_then_release_8014b130(this: u32, deleting: i32) -> u32 {
    if this == 0 {
        return this;
    }
    let base = this.wrapping_add(0x520);
    if base != 0 {
        for offset in [0x6F4u32, 0x5D0, 0x4AC, 0x388, 0x264] {
            let parent = base.wrapping_add(offset);
            let member = parent.wrapping_add(0x10);
            if parent != 0 && member != 0 {
                platform::call2(0x802D_7B20, member, 0);
            }
        }
        let tagged = base.wrapping_add(0x13C);
        if base.wrapping_add(0x12C) != 0 && tagged != 0 {
            platform::write_u32(tagged as usize, 0x8032_9958);
            platform::call1(0x8016_D4B0, tagged);
            platform::call2(0x802D_7B20, tagged, 0);
        }
        let tail = base.wrapping_add(0x18);
        if base.wrapping_add(8) != 0 && tail != 0 {
            platform::call2(0x802D_7B20, tail, 0);
        }
    }
    platform::call2(0x8007_F810, this.wrapping_add(0x424), 0xFFFF_FFFF);
    platform::call2(0x8016_76A0, this.wrapping_add(0x3F8), 0xFFFF_FFFF);
    platform::call2(0x8016_9D20, this.wrapping_add(0x3B4), 0xFFFF_FFFF);
    platform::call2(0x8006_9060, this.wrapping_add(0x394), 0xFFFF_FFFF);
    platform::call2(0x8006_42B0, this, 0);
    if deleting > 0 {
        platform::call1(0x8016_2920, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8014F9B0 - run the attach countdown and choose the attach reaction
// ---------------------------------------------------------------------------

/// Converts the `+0x14D8` owner's `+0x60` phase into a `10 - phase` countdown
/// (stored at `+0x1530` while it is at most nine frames) and drives the four
/// attach reactions through `0x8014F290`, `0x801690E0` and the `+0x14D8`
/// interface.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8014F9B0`; reached from the
///   data word at `0x80326764`.
/// - Address: `0x8014F9B0`, extent 276 bytes, ending at the `bclr 20,0` at
///   `0x8014FAC0`; the preceding word is zero.
/// - Table: word at `0x80326764` (single pointer site in slice w02).
/// - Observed: `0x80162D00(this+0x1520)` keeps the result in `r31`;
///   `0x80168080(owner+0x60)` returns `f1` and `(9.0 - f1)` is truncated with
///   `fctiwz`; an unsigned count `<= 9` is stored at `+0x1530`. A non-zero
///   `0x8014F290(this)` ends the body. Otherwise the `owner+0x60` probes with
///   `r2-0x562C` and `r2-0x55CC` select `0x8014F590(this)` or the
///   `0x80150830`/`0x80150150`/`0x80057E70(this,0xBD,0)` trio and clear the
///   owner's `+0x294`. When both probes miss, a third `0x80168080` result at
///   or above `r2-0x55C8` calls `0x8014ED00(this,0x80376E88)`.
///
/// # Arguments
/// * `this` - attach owner holding `+0x14D8`, `+0x1520` and `+0x1530` (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every constant, probe and store is literal; the "attach" role is
/// inferred from the `+0x14D8` owner and the countdown.
pub unsafe fn update_yoshi_swallow_action_8014f9b0(this: u32) {
    let base = this as usize;
    let base_view = DaYoshi::at(base);
    let holder = base_view.unk_1520();
    let child = platform::call1(0x8016_2D00, holder);
    let owner = base_view.unk_14d8();
    let phase = crate::platform::guest_fn!(0x8016_8080usize, fn(u32) -> f32);
    let elapsed = phase(owner + 0x60);
    let limit = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x55D4);
    let count = (limit - elapsed) as i32;
    if (count as u32) <= 9 {
        base_view.set_unk_1530(count as u32);
    }
    if platform::call1(0x8014_F290, this) != 0 {
        return;
    }
    let probe = crate::platform::guest_fn!(0x8016_90E0usize, fn(u32, f32) -> u32);
    let first = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x562C);
    let first_owner = base_view.unk_14d8();
    if probe(first_owner + 0x60, first) != 0 {
        platform::call1(0x8014_F590, this);
        return;
    }
    let second = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x55CC);
    let second_owner = base_view.unk_14d8();
    if probe(second_owner + 0x60, second) != 0 {
        platform::call2(0x8015_0830, this, child);
        platform::call1(0x8015_0150, this);
        platform::call3(0x8005_7E70, this, 0xBD, 0);
        let owner = base_view.unk_14d8();
        Obj8014fcc0Owner::at(owner as usize).set_unk_294(0);
        return;
    }
    let third_owner = base_view.unk_14d8();
    let elapsed = phase(third_owner + 0x60);
    let threshold = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x55C8);
    if elapsed >= threshold {
        platform::call2(0x8014_ED00, this, 0x8037_6E88);
    }
}

// ---------------------------------------------------------------------------
// 0x80152130 - compare an attacker/target pair and dispatch the hit reaction
// ---------------------------------------------------------------------------

/// Compares the `+0x1524`/`+0x3A8` pair state of two objects and dispatches
/// the `0x80053940` reaction with the table value selected by the target's
/// `+0x60` vtable slot `+0xE8` (kind 0) or the `r2-0x5A58` constant (kind 2).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80152130`; reached from the
///   data word at `0x802F5810`.
/// - Address: `0x80152130`, extent 376 bytes, ending at the `bclr 20,0` at
///   `0x801522A4`; the preceding word is zero.
/// - Table: word at `0x802F5810` (single pointer site in slice w02).
/// - Observed: `r30 = [this+4]`, `r31 = [target+4]`; `[r30+0x1524]` gates the
///   whole body, kind `2` also needs `[r31+0x1524]`, and kinds `0`/`2` reject
///   the pair when either `+0x3A8` word points at the other object. The
///   `0x80151E50` and `0x80152020` probes and `0x80047580(r30,r31)` gate the
///   two kind arms. Kind `0` calls `0x80053940(r30,this,target,f1,0)` with
///   `f1` from `0x802F58F8[(index<<2)&0x3FC]` where `index` is the target's
///   `[+0x60]` slot `+0xE8` result passed with `r4=-1`; kind `2` uses
///   `f1 = r2-0x5A58` and `r6 = 2`.
///
/// # Arguments
/// * `this` - attacker side; its `+4` object supplies `+0x1524`/`+0x3A8` (r3).
/// * `target` - target side; its `+4` object supplies `+0x1524`/`+0x3A8` and
///   the `+0x60` vtable (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every guard, index and call argument is literal; the pair/reaction
/// roles are inferred from the two object layouts.
pub unsafe fn handle_yoshi_player_collision_80152130(this: u32, target: u32) {
    let obj80123a10 = Obj80123a10::at(this as usize);
    let target_view = Obj80123a10::at(target as usize);
    let self_object = obj80123a10.actor();
    let self_object_view = DaYoshi::at(self_object as usize);
    let target_object = target_view.actor();
    let target_object_view = Obj80152130::at(target_object as usize);
    if self_object_view.unk_1524() == 0 {
        return;
    }
    let kind = target_view.unk_2c();
    if kind == 2 && target_object_view.unk_1524() == 0 {
        return;
    }
    if kind == 0 || kind == 2 {
        let target_owner = target_object_view.unk_3a8();
        if self_object == target_owner {
            return;
        }
        let self_owner = self_object_view.as_da_pl_base().unk_3a8();
        if target_object == self_owner {
            return;
        }
    }
    if platform::call2(0x8015_1E50, this, target) != 0 {
        return;
    }
    if target_view.unk_2c() == 0
        && target_object_view.unk_38c() == 1
    {
        if platform::call2(0x8004_7580, self_object, target_object) != 0 {
            return;
        }
        if platform::call2(0x8015_2020, this, target) != 0 {
            return;
        }
        let vtable = target_object_view.unk_60();
        let index = platform::call2(
            platform::read_u32((vtable + 0xE8) as usize) as usize,
            target_object,
            0xFFFF_FFFF,
        );
        let value =
            platform::read_f32(0x802F_58F8usize.wrapping_add((index as usize & 0xFF) << 2));
        let reaction = crate::platform::guest_fn!(0x8005_3940usize, fn(u32, u32, u32, f32, u32));
        reaction(self_object, this, target, value, 0);
    }
    if target_view.unk_2c() == 2 {
        if platform::call2(0x8004_7580, self_object, target_object) != 0 {
            return;
        }
        if platform::call2(0x8015_2020, this, target) != 0 {
            return;
        }
        let value = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5658);
        let reaction = crate::platform::guest_fn!(0x8005_3940usize, fn(u32, u32, u32, f32, u32));
        reaction(self_object, this, target, value, 2);
    }
}

// ---------------------------------------------------------------------------
// 0x8015A610 - initialise the `+0x70` panel and its nine binding groups
// ---------------------------------------------------------------------------

/// Initialises the panel at `this+0x70` with the nine string/binding groups
/// from `0x803279B8`/`0x802F59E0`, stores the `+0x290` state, then applies the
/// `0x800B4DE0`/`0x80315B9D` mode bits to `[this+0x24C]+0xBB`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015A610`; reached from the
///   data word at `0x80327D38`.
/// - Address: `0x8015A610`, extent 508 bytes, ending at the `bclr 20,0` at
///   `0x8015A808`; the preceding word is zero.
/// - Table: word at `0x80327D38` (single pointer site in slice w02).
/// - Observed: an already-set `+0x290` returns `1`; `0x800C8CB0(panel,
///   0x80327CB0, 0)` failing returns `0`. The panel's `+8` vtable slot `+0x14`
///   is called, then the nine `0x800C8FB0`/`0x800C90F0`/`0x800C8F20`/
///   `0x800C8E40`/`0x800C8DD0`/`0x800C8EB0`/`0x800C8D60` registrations use
///   the `0x803279B8` offsets `0x104/0x154/0x1B8/0x1F0/0x230/0x298/0x2EC`
///   and `0x802F59E0`/`0x802F5A10`/`0x802F5A20`, plus `this+0x244/+0x254/
///   +0x258/+0x278` and `0x804293E8`. `+0x7C=0x8D`, `+0x290=1` and the five
///   neighbouring bytes/word are cleared. `0x800B4DE0` returning zero with
///   `r13-0x6F4E == 5` and `0x80315B9D != 0x23` sets bit 0 of
///   `[this+0x24C]+0xBB`; otherwise bit 0 is cleared. A second read of
///   `0x80315B9D` in `0x20..0x22` sets bit 0 again. Finally `0x8015AB20(this)`
///   and `0x800C9500(panel)` run and `1` is returned.
///
/// # Arguments
/// * `this` - owner of the `+0x70` panel and the `+0x24C` object (r3).
///
/// # Returns
/// `1` after a successful initialisation, `0` when the first panel call
/// failed, or `1` immediately when `+0x290` was already set.
///
/// # Confidence
/// medium - every table, offset and argument is literal; the panel/binding
/// roles are inferred from the call shapes.
pub unsafe fn pausewindow_create(this: u32) -> u32 {
    let obj8015a810 = Obj8015a810::at(this as usize);
    if obj8015a810.unk_290() != 0 {
        return 1;
    }
    let panel = this + 0x70;
    let table = 0x8032_79B8u32;
    if platform::call3(0x800C_8CB0, panel, table + 0x2F8, 0) == 0 {
        return 0;
    }
    let vtable = obj8015a810.unk_78();
    platform::call3(
        platform::read_u32((vtable + 0x14) as usize) as usize,
        panel,
        table + 0x310,
        0,
    );
    platform::call3(0x800C_8FB0, panel, table + 0x104, 7);
    platform::call4(0x800C_90F0, panel, table + 0x154, 0x802F_59E0, 11);
    platform::call5(0x800C_8F20, panel, table + 0x1B8, 0x802F_5A10, 1, 4);
    platform::call5(0x800C_8F20, panel, table + 0x1F0, 0x802F_5A20, 2, 3);
    platform::call4(0x800C_8E40, panel, table + 0x230, this + 0x244, 4);
    platform::call4(0x800C_8DD0, panel, 0x8042_93E8, this + 0x254, 1);
    platform::call4(0x800C_8EB0, panel, table + 0x298, this + 0x258, 8);
    platform::call4(0x800C_8D60, panel, table + 0x2EC, this + 0x278, 3);
    obj8015a810.set_unk_7c(0x8D);
    obj8015a810.set_unk_291(0);
    obj8015a810.set_unk_290(1);
    obj8015a810.set_unk_294(0);
    obj8015a810.set_unk_28c(0);
    obj8015a810.set_unk_295(0);
    obj8015a810.set_unk_293(0);

    let probe = crate::platform::guest_fn!(0x800B_4DE0usize, fn() -> u32);
    let probe_result = probe();
    let entry = platform::read_u8(0x8031_5B9D);
    let special = probe_result == 0
        && platform::read_u16((crate::engine::globals::SDA_BASE - 0x6F4E) as usize) == 5
        && entry != 0x23;
    let object = obj8015a810.unk_24c();
    let old = Obj8015a610Object::at(object as usize).unk_bb();
    Obj8015a610Object::at(object as usize).set_unk_bb(if special { (old & 0xFE) | 1 } else { old & 0xFE });
    let entry = platform::read_u8(0x8031_5B9D);
    if entry.wrapping_add(0xE0) <= 2 {
        let object = obj8015a810.unk_24c();
        let old = Obj8015a610Object::at(object as usize).unk_bb();
        Obj8015a610Object::at(object as usize).set_unk_bb((old & 0xFE) | 1);
    }
    platform::call1(0x8015_AB20, this);
    platform::call1(0x800C_9500, panel);
    1
}

// ---------------------------------------------------------------------------
// 0x80167A00 - call 0x80167AB0 for every child reported by +4
// ---------------------------------------------------------------------------

/// If `[this+4]` accepts the `0x802F8658` (`AnmObjTexSrtOverride`) type
/// descriptor, walks the count at `chosen+0x18` and calls
/// `0x80167AB0(this, index)` for each entry.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80167A00`; reached from the
///   data word at `0x8032958C`.
/// - Address: `0x80167A00`, extent 172 bytes, ending at the `bclr 20,0` at
///   `0x80167AA8`; the following word is zero.
/// - Table: word at `0x8032958C` (single pointer site in slice w02).
/// - Observed: `lwz r31,4(this)`; `lis r4,0x8030` / `addi r4,r4,-31144`
///   sign-extends to `0x802F8658` (the `{0x15,"AnmObjTexSrtOverride"}`
///   descriptor), stored at `r1+8` and passed to the `+8` virtual slot of
///   `[r31]`; a non-zero result sets `r30=1`. `cmpi r30,0` selects `r31` or
///   zero, `lwz r30,0x18(r31)` is the count, and the loop is `cmp r31,r30` +
///   `bc 12,0` with `mr r3,r29` / `mr r4,r31` / `bl 0x80167AB0` /
///   `addi r31,r31,1`.
///
/// # Arguments
/// * `this` - object whose `+4` sub-object supplies the child count (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the descriptor probe, the `+0x18` count and the loop polarity are
/// literal; the meaning of `0x80167AB0` and the child record are inferred.
pub unsafe fn run_indexed_helper_loop_80167a00(this: u32) {
    let obj80165780 = Obj80165780::at(this as usize);
    let target = obj80165780.unk_4();
    let mut supported = 0u32;
    if target != 0 {
        let descriptor = crate::platform::GuestLocal::at_frame(8, [0x802F_8658u32]);
        let vtable = platform::read_u32(target as usize);
        if platform::call2(
            platform::read_u32((vtable + 0x08) as usize) as usize,
            target,
            descriptor.as_ptr() as u32,
        ) != 0
        {
            supported = 1;
        }
    }
    let chosen = if supported != 0 { target } else { 0 };
    let chosen_view = Obj80165780Target::at(chosen as usize);
    let count = chosen_view.unk_18();
    let mut index = 0u32;
    while (index as i32) < count as i32 {
        platform::call2(0x8016_7AB0, this, index);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80168DE0 - clamp the virtual angle step and publish it
// ---------------------------------------------------------------------------

/// Reads the target's `+0x20`/`+0x2C` virtual values, clamps the second one
/// against the `r2-0x53D0` threshold and the `+0x28`/`+0x2C` bounds with the
/// `+0x34` flag bits, and passes the result to the `+0x1C` virtual slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80168DE0`; reached from the
///   data words at `0x8030341C`, `0x80313BFC` and `0x80329544`.
/// - Address: `0x80168DE0`, extent 292 bytes, ending at the `bclr 20,0` at
///   `0x80168F00`; the preceding word is zero.
/// - Table: words at `0x8030341C`, `0x80313BFC` and `0x80329544` (three
///   pointer sites in slice w02).
/// - Observed: `[this+4]`'s vtable slots `+0x20` and `+0x2C` are called with
///   no extra arguments; the second result is multiplied by `r2-0x53CC`
///   only when it is below `r2-0x53D0` (the `mfcr`/`rlwinm` less-than bit at
///   `0x80168E34` is kept for the later test; `c002ac30`/`c002ac34` are
///   `0.0`/`-1.0`, so this is `abs`). The first result is stored at `+0x30`.
///   With `+0x34` bit 1 (or the below-threshold bit) the value is
///   `primary-secondary`, `[this+0x2C]` (bit 0 set) or
///   `primary+(max-secondary)` (bit 0 clear); otherwise it is
///   `primary+secondary`, then either clamps to `+0x28-(r2-0x53C8)`
///   (`1.0`, bit 0 set) or wraps above `+0x28` (bit 0 clear).
///   The final value is forwarded to `[this+4]`'s `+0x1C` slot in `f1`.
///
/// # Arguments
/// * `this` - object whose `+4` target supplies the two virtual values and
///   whose `+0x28`/`+0x2C`/`+0x34` fields drive the clamp (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every field, constant and branch is literal; the angle/step role
/// is inferred from the virtual names and the clamp shape.
pub unsafe fn advance_frame_wrapped_80168de0(this: u32) {
    let obj80168de0 = Obj80168de0::at(this as usize);
    let target = obj80168de0.unk_4();
    let vtable = platform::read_u32(target as usize);
    let primary_fn = crate::platform::guest_fn!(
        platform::read_u32((vtable + 0x20) as usize) as usize,
        fn(u32) -> f32
    );
    let primary = primary_fn(target);
    let secondary_fn = crate::platform::guest_fn!(
        platform::read_u32((vtable + 0x2C) as usize) as usize,
        fn(u32) -> f32
    );
    let mut secondary = secondary_fn(target);
    let threshold = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x53D0);
    let below = secondary < threshold;
    if below {
        secondary *= platform::read_f32(crate::boot::entry::SDA2_BASE - 0x53CC);
    }
    obj80168de0.set_unk_30(primary);
    let flags = obj80168de0.unk_34();
    let max = obj80168de0.unk_28();
    let value = if below || flags & 0x02 != 0 {
        if primary >= secondary {
            primary - secondary
        } else if flags & 0x01 != 0 {
            obj80168de0.unk_2c()
        } else {
            primary + (max - secondary)
        }
    } else {
        let combined = primary + secondary;
        if flags & 0x01 != 0 {
            let bound = max - platform::read_f32(crate::boot::entry::SDA2_BASE - 0x53C8);
            if combined >= bound {
                bound
            } else {
                combined
            }
        } else if combined >= max {
            combined - max
        } else {
            combined
        }
    };
    let target = obj80168de0.unk_4();
    let vtable = platform::read_u32(target as usize);
    let setter = crate::platform::guest_fn!(
        platform::read_u32((vtable + 0x1C) as usize) as usize,
        fn(u32, f32)
    );
    setter(target, value);
}

// ---------------------------------------------------------------------------
// 0x8016C070 - submit a request through the eight-argument 0x8016B2A0
// ---------------------------------------------------------------------------

/// Submits `[this+0x0C]` to `0x8016B2A0` with the `+0x1C` handle (or the
/// `r13-0x525C` default), the `+9` mode and the `+0xA` byte, stores the
/// returned handle at `+0x10` plus its two out-words at `+0x14`/`+0x18`,
/// and returns whether the lookup succeeded.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016C070`; reached from the
///   data word at `0x8032974C`.
/// - Address: `0x8016C070`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x8016C10C`; the preceding word is zero.
/// - Table: word at `0x8032974C` (single pointer site in slice w02).
/// - Observed: `lwz r5,0x1C(this)` falls back to `r13-0x525C`;
///   `[this+9] == 1` selects mode `1`, otherwise `2`; `r3=[this+0x0C]`,
///   `r4=0`, `r7=0`, `r8=r1+0xC`, `r9=r1+8`, `r10=[this+0xA]`. The
///   `0x8016B2A0` result is stored at `+0x10`; when non-zero the out-words
///   become `+0x14` and `+0x18`. `0x8016B4D0(this)` follows and the
///   `neg`/`or`/`rlwinm 1,31,31` idiom returns `result != 0`.
///
/// # Arguments
/// * `this` - request object holding `+0x0C`, `+0x1C`, `+0x9` and `+0xA` (r3).
///
/// # Returns
/// `1` when `0x8016B2A0` returned a non-zero handle, otherwise `0`.
///
/// # Confidence
/// medium - the eight argument registers, the two out-slots and the default
/// handle are literal; the request/lookup roles are inferred.
pub unsafe fn execute_dvd_ram_load_command_8016c070(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj8016c070::at(base);
    let fallback = platform::read_u32(
        (crate::engine::globals::SDA_BASE - 0x525C) as usize,
    );
    let handle = base_view.unk_1c();
    let selected = if handle != 0 { handle } else { fallback };
    let mode = if base_view.unk_9() == 1 { 1u32 } else { 2u32 };
    let flag = base_view.unk_a() as u32;
    let out = crate::platform::GuestLocal::at_frame(8, [0u32; 2]);
    let result = call8_u32(
        0x8016_B2A0,
        [
            base_view.unk_c(),
            0,
            selected,
            mode,
            0,
            out.as_mut_ptr() as u32 + 4,
            out.as_mut_ptr() as u32,
            flag,
        ],
    );
    base_view.set_unk_10(result);
    if result != 0 {
        base_view.set_unk_14(out[1]);
        base_view.set_unk_18(out[0]);
    }
    platform::call1(0x8016_B4D0, this);
    if result != 0 { 1 } else { 0 }
}

/// Calls a guest function whose eight integer arguments travel in `r3..r10`.
///
/// The host helper set stops at [`crate::platform::call7`], so this lane keeps
/// its own eight-register bridge next to the one body that needs it.
unsafe fn call8_u32(addr: usize, args: [u32; 8]) -> u32 {
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(addr, &args, &[])
            .expect("eight-argument guest call")
            .r3
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        let call: extern "C" fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32 =
            core::mem::transmute(addr);
        call(
            args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7],
        )
    }
}

// ---------------------------------------------------------------------------
// 0x801848F0 - insert or update one animation entry in the `+0x28` table
// ---------------------------------------------------------------------------

/// Updates entry `word at +0x50 >> 28` in the table at `[this+0x28]`:
/// it rewrites the four-byte record, runs the `0x80182100`/`0x80182380`/
/// `0x80182190` helpers, and when the `+0x4C`/`+0x50` pair equals the
/// `0x802F5EA0` marker and the entry is the first, recomputes the pair with
/// `0x801835A0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801848F0`; reached from the
///   data word at `0x8032B3E0`.
/// - Address: `0x801848F0`, extent 368 bytes, ending at the `bclr 20,0` at
///   `0x80184A5C`; the preceding word is zero.
/// - Table: word at `0x8032B3E0` (single pointer site in slice w02).
/// - Observed: `index = [info+0x50]>>28`; the body returns unless
///   `index < [info+0x4C]>>28` and `index < ([info+0x4C]>>20)&0xF`.
///   `0x80182100(info,(index+1)&0xFF)`, `0x80182380(info,index,value)`,
///   `0x80182190(info,count)`, then `0x80182080(info)` returns the record
///   base and the four bytes `01 04 3C 00` go to `base + ((index<<2)&0x3FC)`.
///   `0x8017E6D0(this+0xE4,count)` follows; when both `+0x4C` and `+0x50`
///   equal `0x802F5EA0` and `count == 1`, `0x801835A0(r1+0x10,info,0)` fills
///   two floats that are stored back at `+0x4C`/`+0x50`.
///
/// # Arguments
/// * `this` - animation owner whose `+0x28` table and `+0x4C`/`+0x50` pair are
///   updated (r3).
/// * `value` - word forwarded to `0x80182380` (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every bitfield, constant and call is literal; the animation-entry
/// role is inferred from the `0x801821xx`/`0x80182380` family.
pub unsafe fn append_material_texture_801848f0(this: u32, value: u32) {
    let obj801848f0 = Obj801848f0::at(this as usize);
    let info = obj801848f0.unk_28();
    let info_view = Obj801848f0Info::at(info as usize);
    let index = info_view.unk_50() >> 28;
    let limit = info_view.unk_4c() >> 28;
    if index >= limit {
        return;
    }
    let second_limit = (info_view.unk_4c() >> 20) & 0xF;
    if index >= second_limit {
        return;
    }
    platform::call2(0x8018_2100, info, (index + 1) & 0xFF);
    // The info pointer and the count are loaded again after every call.
    platform::call3(0x8018_2380, obj801848f0.unk_28(), index, value);
    let info = obj801848f0.unk_28();
    let count = Obj801848f0Info::at(info as usize).unk_50() >> 28;
    platform::call2(0x8018_2190, info, count);
    let record = platform::call1(0x8018_2080, obj801848f0.unk_28());
    let offset = ((index << 2) & 0x3FC) as usize;
    Obj801848f0Record::at(record as usize).set_unk_0_by_1(offset, 0x0104_3C00);
    let info = obj801848f0.unk_28();
    let count = Obj801848f0Info::at(info as usize).unk_50() >> 28;
    platform::call2(0x8017_E6D0, this + 0xE4, count);
    let marker = platform::read_f32(0x802F_5EA0);
    if obj801848f0.unk_4c() != marker {
        return;
    }
    if obj801848f0.unk_50() != marker {
        return;
    }
    let info = obj801848f0.unk_28();
    let count = Obj801848f0Info::at(info as usize).unk_50() >> 28;
    if count != 1 {
        return;
    }
    let out = crate::platform::GuestLocal::at_frame(0x10, [0u32; 2]);
    platform::call3(0x8018_35A0, out.as_mut_ptr() as u32, info, 0);
    obj801848f0.set_unk_4c(platform::read_f32(out.as_ptr() as usize));
    obj801848f0.set_unk_50(platform::read_f32(out.as_ptr() as usize + 4));
}

// ===========================================================================
// Lane P107 (unreferenced slice `work/phase15/x2/x06.tsv`) - colour blend in
// `0x8016AA70..0x8016AB80`
// ===========================================================================
//
// One of the slice's genuine prologue starts. The other in-range starts are
// interior early returns, loop-tail epilogues or the already-staged
// `0x80165780`; `work/phase15/lane-P107.md` records each decision.

// ---------------------------------------------------------------------------
// 0x8016AA70 - blend two 4-byte colour records into a third
// ---------------------------------------------------------------------------

/// Blends the four bytes of `from` and `to` with weight `t` and stores them at
/// `out`; `out[i] = trunc(from[i] * (1 - t) + to[i] * t)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016AA70`.
/// - Address: `0x8016AA70`, extent 276 bytes, ending at the `bclr 20,0` at
///   `0x8016AB80`; the preceding word is the `bclr 20,0` at `0x8016AA68` and
///   the word between them is zero.
/// - Table: none - no data word names the address (`work/phase15/x2/x06.tsv`,
///   `unreferenced`).
/// - Observed: `stwu r1,-0x40(r1)`; `lis r7,0x4330` builds the `2^52` bias for
///   each byte loaded with `lbz` from `r4`/`r5`; `lfs f0,-0x53A0(r2)` (1.0f)
///   minus `f1` gives `f9 = 1 - t`; byte values come from `fsubs` against the
///   `r2-0x5398` `2^52` double; the four results are `fmuls` by `f9` (from)
///   and `f1` (to), `fadds`ed, converted with `fctiwz` and stored as `stb` to
///   `r3+0..3`. The epilogue restores `r1` only; there is no `mflr`.
///
/// # Arguments
/// * `out` - destination 4-byte record (r3).
/// * `from` - source record whose bytes get weight `1 - t` (r4).
/// * `to` - source record whose bytes get weight `t` (r5).
/// * `t` - blend weight in `f1`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be writable for four bytes and `from`/`to` readable for four.
///
/// # Confidence
/// high - the `2^52` byte conversion, the `1 - f1` factor, the four `fctiwz`
/// truncations and the store order are literal.
pub unsafe fn lerp_four_bytes_8016aa70(out: u32, from: u32, to: u32, t: f32) {
    let keep = 1.0f32 - t;
    let mut index = 0usize;
    while index < 4 {
        let a = Obj8016aa70From::at(from as usize).unk_0_by_1(index) as f32;
        let b = Obj8016aa70To::at(to as usize).unk_0_by_1(index) as f32;
        let blended = (a * keep + b * t) as i32;
        Obj8016aa70Out::at(out as usize).set_unk_0_by_1(index, blended as u8);
        index += 1;
    }
}

// ===========================================================================
// Lane P113 (residual sweep) - two starts at `0x80159630` and `0x80170E60`
// ===========================================================================
//
// Both were still residual after the 2026-12-04 refresh; the colour blend at
// `0x8016AA70` had been staged by lane P107, so it is not repeated here.

/// Builds a translation, a non-uniform scale and a second translation into the
/// object's `+0x14` matrix.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170E60`; reached from the
///   data word at `0x80329C50`.
/// - Address: `0x80170E60`, extent 208 bytes, ending at the `bclr 20,0` at
///   `0x80170F30`; the next routine starts at `0x80170F40`.
/// - Table: word at `0x80329C50` (single pointer site), role unknown.
/// - Observed: `stwu r1,-0x90`; `f2 = entry f1`; `f31 = (SDA2-0x5318) /
///   (256 - *(this+0x44))`; `0x801C0BD0(this+0x14, SDA2-0x5314, f1,
///   SDA2-0x5310)` builds a translation; `0x801C0C60(r1+0x38, f31,
///   ((SDA2-0x5308)*f31)/((SDA2-0x530C)**(this+0x48)), SDA2-0x5310)` builds a
///   scale and `0x801C0540(this+0x14, r1+0x38, this+0x14)` concatenates it;
///   then `0x801C0BD0(r1+8, SDA2-0x5304, SDA2-0x5304, SDA2-0x5310)` and a
///   second `0x801C0540` finish the matrix.
///
/// # Arguments
/// * `this` - object whose `+0x14` matrix is replaced (`r3`).
/// * `t` - translation component in `f1`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the entire call sequence and every constant slot are literal; the
/// `PSMTXTrans`/`PSMTXScale`/`PSMTXConcat` roles are inferred from the call
/// shapes.
pub unsafe fn set_fader_texture_matrix_80170e60(this: u32, _t: f32) {
    let obj80170e60 = Obj80170e60::at(this as usize);
    let base = crate::boot::entry::SDA2_BASE;
    let left = read_f32(base - 0x5314);
    let depth = read_f32(base - 0x5310);
    let divisor = 256 - obj80170e60.unk_44() as u32;
    let factor = read_f32(base - 0x5318) / divisor as f32;
    let top = read_f32(base - 0x5308);
    let multiplier = read_f32(base - 0x530C);
    let edge = read_f32(base - 0x5304);

    let translate = crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    let scale = crate::platform::guest_fn!(0x801C_0C60usize, fn(u32, f32, f32, f32));

    let matrix = this.wrapping_add(0x14);
    translate(matrix, left, left, depth);
    let mut local = GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    let middle = (top * factor) / (multiplier * obj80170e60.unk_48());
    scale(local.as_mut_ptr() as u32, factor, middle, depth);
    platform::call3(0x801C_0540, matrix, local.as_mut_ptr() as u32, matrix);

    let mut offset = GuestLocal::at_frame_unwritten(0x08, [0u32; 12]);
    translate(offset.as_mut_ptr() as u32, edge, edge, depth);
    platform::call3(0x801C_0540, matrix, offset.as_mut_ptr() as u32, matrix);
}

/// Runs the three `0x802F59B8`/`0x802F59C4` index pairs: marks the first
/// object's `+0xBB` flag, draws the second through `0x800B37E0`, then clears
/// the second flag.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80159630`.
/// - Address: `0x80159630`, extent 360 bytes, ending at the `bclr 20,0` at
///   `0x80159798`; the next routine starts at `0x801597A0`.
/// - Table: none - found by `work/phase15/scan-text.mjs` as an unreferenced
///   `.text` start.
/// - Observed: `stwu r1,-0x80`; save `r27`..`r31`; `r27 = this`; three passes
///   read index A from `0x802F59B8` and index B from `0x802F59C4`, take
///   `*(this + index*4 + 0x494)`, set `a+0xBB = (a+0xBB & 0xFE) | 1`, and if
///   `b+0xBB & 1` copy twelve words of `*(this+0x52C)`'s `+0x84..+0xB0` block
///   into `r1+0x18..+0x44`, put the three floats at `r1+0x08..+0x10`
///   (the last from `SDA2-0x54C0`), call `0x800B37E0(r1+8, 0)` and
///   `0x8016C890(0x803276B4, 0, r1+8, 0, 0)`; afterwards
///   `b+0xBB &= 0xFE`.
///
/// # Arguments
/// * `this` - owner object with the two three-entry tables (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every table read, offset, mask and call is literal; the twelve-word
/// block and the two roles are inferred from the surrounding calls.
pub unsafe fn spawn_effects_at_marker_panes_80159630(this: u32) {
    let constant = read_f32(crate::boot::entry::SDA2_BASE - 0x54C0);
    let mut index = 0u32;
    while index < 3 {
        let first = read_u32((0x802F_59B8 + index * 4) as usize);
        let second = read_u32((0x802F_59C4 + index * 4) as usize);
        let first_object = read_u32(this.wrapping_add(first << 2).wrapping_add(0x494) as usize);
        let first_object_view = Obj80159630First::at(first_object as usize);
        let flags = first_object_view.unk_bb();
        first_object_view.set_unk_bb((flags & 0xFE) | 1);

        let second_object = read_u32(this.wrapping_add(second << 2).wrapping_add(0x494) as usize);
        let second_object_view = Obj80159630Second::at(second_object as usize);
        if second_object_view.unk_bb() & 1 != 0 {
            let source = Obj80159630::at(this as usize + index as usize * 4).unk_52c();
            let source_view = Obj80159630Source::at(source as usize);
            let block = GuestLocal::at_frame_unwritten(0x08, [0u32; 16]);
            let base = block.as_mut_ptr();
            let base_view = Obj80159630Base::at(base as usize - 8);
            base_view.set_unk_18(source_view.unk_84());
            base_view.set_unk_1c(source_view.unk_88());
            base_view.set_unk_20(source_view.unk_8c());
            base_view.set_unk_24(f32::from_bits(source_view.unk_90() as u32));
            base_view.set_unk_28(source_view.unk_94());
            base_view.set_unk_2c(source_view.unk_98());
            base_view.set_unk_30(source_view.unk_9c());
            base_view.set_unk_34(f32::from_bits(source_view.unk_a0() as u32));
            base_view.set_unk_38(source_view.unk_a4());
            base_view.set_unk_3c(source_view.unk_a8());
            base_view.set_unk_40(source_view.unk_ac());
            base_view.set_unk_44(source_view.unk_b0());
            base_view.set_unk_8(base_view.unk_24());
            base_view.set_unk_c(base_view.unk_34());
            base_view.set_unk_10(constant);
            let request = base as u32;
            let left = platform::call_registers(0x800B_37E0, &[request, 0], &[])
                .expect("0x800B37E0 call");
            // observed: only r3..r7 are set for `bl 0x8016C890`; r8..r10 are what
            // `0x800B37E0` left there.
            let [_, _, _, r8, r9, r10] = left.r5_r10;
            platform::call_registers(0x8016_C890, &[0x8032_76B4, 0, request, 0, 0, r8, r9, r10], &[])
                .expect("0x8016C890 call");
        }
        let second = read_u32((0x802F_59C4 + index * 4) as usize);
        let closing = read_u32(this.wrapping_add(second << 2).wrapping_add(0x494) as usize);
        let closing_view = Obj80159630Second::at(closing as usize);
        closing_view.set_unk_bb(closing_view.unk_bb() & 0xFE);
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// Lane P113 (continued) - two data-referenced empty leaves at `0x8015AD70`
// and `0x8015C700`
// ---------------------------------------------------------------------------

/// Empty data-referenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015AD70`; reached from the
///   data word at `0x80327E98`.
/// - Address: `0x8015AD70`, extent 4 bytes, the single word `bclr 20,0`; three
///   zero words follow and the neighbouring routines bracket it on both sides.
/// - Table: word at `0x80327E98` (single pointer site), role unknown.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the pointer table names this exact address and the body is one
/// `blr` followed by zero padding.
pub unsafe fn pausewindow_finalize_state_init_wait() {}

/// Empty data-referenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8015C700`; reached from the
///   data word at `0x803282E8`.
/// - Address: `0x8015C700`, extent 4 bytes, the single word `bclr 20,0`; three
///   zero words follow and the neighbouring routines bracket it on both sides.
/// - Table: word at `0x803282E8` (single pointer site), role unknown.
/// - Observed: the whole body is `bclr 20,0` (`0x4E800020`); no instruction
///   reads an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the pointer table names this exact address and the body is one
/// `blr` followed by zero padding.
pub unsafe fn sc_boot_finalize_state_reset_wait() {}

// ===========================================================================
// Lane P116 - deferred2 slice `work/phase15/deferred2/e02.tsv` -
// `0x80170E60` in `0x80170E60..0x80170F30`
// ===========================================================================
//
// One of the large/oblique bodies earlier lanes deferred. The extent is a
// recursive-descent measurement on `work/dol/main.elf`; the start is a
// standard `stwu` and the word before it is zero.

// ---------------------------------------------------------------------------
// 0x80170E60 - build the scaled `+0x14` matrix from the `+0x44`/`+0x48` fields
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x80160AE0 - smooth-chase a 3D vector toward a target and return distance
// ---------------------------------------------------------------------------

/// Smoothly advances the 3D vector at `dst` toward `target` by `ratio` (clamped
/// to `[min_step, max_step]`) and returns the remaining Euclidean distance.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80160AE0`.
/// - Address: `0x80160AE0`, extent 560 bytes, ending at `bclr 20,0` at
///   `0x80160D0C`.
/// - Table: none - unreferenced start in `main.dol`.
/// - Observed: compares the three `f32` components of `dst` (`r3`) and `target`
///   (`r4`); if any component differs, computes `diff = dst - target` in a
///   stack `Vec3` at `0x14(r1)` and calls `0x801C14C0` (`VECMag`); if the
///   length is below `min_step` (`f3`), snaps `dst` to `target`; otherwise
///   scales `diff` and its length by `ratio` (`f1`), snaps if `|len * ratio|`
///   is below `FLT_EPSILON` (`SDA2 - 0x5480`), clamps the step vector to
///   `max_step` (`f2`) or `min_step` (`f3`), and subtracts it from `dst`;
///   finally returns `0x802BE470` (`sqrtf`) of the squared distance between
///   `dst` and `target`.
///
/// # Arguments
/// * `dst` - pointer to the current 3D vector (`r3`), updated in place.
/// * `target` - pointer to the target 3D vector (`r4`).
/// * `ratio` - step scale factor (`f1`).
/// * `max_step` - upper clamp on step length (`f2`).
/// * `min_step` - lower clamp / snap threshold on step length (`f3`).
///
/// # Returns
/// Remaining distance between `dst` and `target` (`f1`).
///
/// # Confidence
/// high - every load, comparison, branch, store and callee is literal.
pub unsafe fn move_toward_target_80160ae0(
    dst: u32,
    target: u32,
    ratio: f32,
    max_step: f32,
    min_step: f32,
) -> f32 {
    let dst_view = Obj80160ae0Dst::at(dst as usize);
    let target_view = Obj80160ae0Target::at(target as usize);
    let dst_x = dst_view.unk_0();
    let tgt_x = target_view.unk_0();
    let differs = if dst_x != tgt_x {
        true
    } else if dst_view.unk_4() != target_view.unk_4() {
        true
    } else {
        dst_view.unk_8() != target_view.unk_8()
    };

    if differs {
        let dz = platform::fsubs(
            dst_view.unk_8() as f64,
            target_view.unk_8() as f64,
        );
        let dy = platform::fsubs(
            dst_view.unk_4() as f64,
            target_view.unk_4() as f64,
        );
        let dx = platform::fsubs(
            dst_view.unk_0() as f64,
            target_view.unk_0() as f64,
        );
        let diff_vec = GuestLocal::at_frame(0x14, [dx, dy, dz]);
        let diff_ptr = diff_vec.as_mut_ptr() as u32;
        let diff_ptr_view = Obj80160ae0::at(diff_ptr as usize);
        let len = platform::guest_fn!(0x801C_14C0, fn(u32) -> f32)(diff_ptr);

        if len < min_step {
            dst_view.set_unk_0(target_view.unk_0());
            dst_view.set_unk_4(target_view.unk_4());
            dst_view.set_unk_8(target_view.unk_8());
        } else {
            let scaled_len = platform::fmuls(len as f64, ratio as f64);
            let mut vx = platform::fmuls(diff_ptr_view.unk_0() as f64, ratio as f64);
            let mut vy = platform::fmuls(diff_ptr_view.unk_4() as f64, ratio as f64);
            let mut vz = platform::fmuls(diff_ptr_view.unk_8() as f64, ratio as f64);
            diff_ptr_view.set_unk_0(vx);
            diff_ptr_view.set_unk_4(vy);
            diff_ptr_view.set_unk_8(vz);

            let abs_scaled = f32::from_bits(scaled_len.to_bits() & 0x7FFF_FFFF);
            let eps = read_f32(crate::boot::entry::SDA2_BASE - 0x5480);
            if abs_scaled < eps {
                dst_view.set_unk_0(target_view.unk_0());
                dst_view.set_unk_4(target_view.unk_4());
                dst_view.set_unk_8(target_view.unk_8());
            } else {
                if scaled_len > max_step {
                    let s = max_step / scaled_len;
                    vx = platform::fmuls(vx as f64, s as f64);
                    vy = platform::fmuls(vy as f64, s as f64);
                    vz = platform::fmuls(vz as f64, s as f64);
                    diff_ptr_view.set_unk_0(vx);
                    diff_ptr_view.set_unk_4(vy);
                    diff_ptr_view.set_unk_8(vz);
                } else if scaled_len < min_step {
                    let s = min_step / scaled_len;
                    vx = platform::fmuls(vx as f64, s as f64);
                    vy = platform::fmuls(vy as f64, s as f64);
                    vz = platform::fmuls(vz as f64, s as f64);
                    diff_ptr_view.set_unk_0(vx);
                    diff_ptr_view.set_unk_4(vy);
                    diff_ptr_view.set_unk_8(vz);
                }
                let nx = platform::fsubs(
                    dst_view.unk_0() as f64,
                    diff_ptr_view.unk_0() as f64,
                );
                dst_view.set_unk_0(nx);
                let ny = platform::fsubs(
                    dst_view.unk_4() as f64,
                    diff_ptr_view.unk_4() as f64,
                );
                dst_view.set_unk_4(ny);
                let nz = platform::fsubs(
                    dst_view.unk_8() as f64,
                    diff_ptr_view.unk_8() as f64,
                );
                dst_view.set_unk_8(nz);
            }
        }
    }

    let rx = platform::fsubs(
        dst_view.unk_0() as f64,
        target_view.unk_0() as f64,
    );
    let ry = platform::fsubs(
        dst_view.unk_4() as f64,
        target_view.unk_4() as f64,
    );
    let rz = platform::fsubs(
        dst_view.unk_8() as f64,
        target_view.unk_8() as f64,
    );
    let sq_x = platform::fmuls(rx as f64, rx as f64);
    let sq_y = platform::fmuls(ry as f64, ry as f64);
    let sq_z = platform::fmuls(rz as f64, rz as f64);
    let sum_xy = platform::fadds(sq_x as f64, sq_y as f64);
    let sum_xyz = platform::fadds(sq_z as f64, sum_xy as f64);
    platform::guest_fn!(0x802B_E470, fn(f32) -> f32)(sum_xyz)
}

// ---------------------------------------------------------------------------
// 0x80163B00 - configure orthographic 2D camera and draw layout
// ---------------------------------------------------------------------------

/// Configures a stack orthographic camera from the layout bounds (adjusting
/// horizontal aspect when widescreen mode is active) and invokes the virtual
/// draw method at `vtable + 0x34` on `this + 0x10`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80163B00`; reached from the
///   data word at `0x803294CC`.
/// - Address: `0x80163B00`, extent 368 bytes, ending at `bclr 20,0` at
///   `0x80163C6C`.
/// - Table: word at `0x803294CC` (single pointer site), virtual draw callback.
/// - Observed: queries bounds into `0x18(r1)` via `0x802AD520`, initializes a
///   stack camera at `0x28(r1)` via `0x802D0CC0`, reads screen dimensions from
///   `0x803504E0`/`0x803504EC` and aspect flag at `SDA - 0x4778`, calls
///   `0x802C6AE0` with the 6 ortho planes (`0.0`/`500.0` from `SDA2`), optionally
///   writes the aspect scale to `0x50(r1)..0x58(r1)`, activates the camera via
///   `0x802D0F40`, and calls `vtable[0x34](this + 0x10, this + 0x30)`.
///
/// # Arguments
/// * `this` - 2D layout draw wrapper object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every memory access, float conversion, stack object and virtual call
/// is literal.
pub unsafe fn draw_with_ortho_camera_80163b00(this: u32) {
    let bounds = GuestLocal::at_frame(0x18, [0u32; 4]);
    let bounds_ptr = bounds.as_mut_ptr() as u32;
    let bounds_ptr_view = Obj80163b00BoundsPtr::at(bounds_ptr as usize);
    platform::call2(0x802A_D520, bounds_ptr, this.wrapping_add(0x10));

    let near = read_f32(crate::boot::entry::SDA2_BASE - 0x5450);
    let far = read_f32(crate::boot::entry::SDA2_BASE - 0x5434);
    let camera = GuestLocal::at_frame(0x28, [0u32; 34]);
    let camera_ptr = camera.as_mut_ptr() as u32;
    let camera_ptr_view = Obj80163b00CameraPtr::at(camera_ptr as usize);
    platform::call1(0x802D_0CC0, camera_ptr);

    let width_u16 = read_u16(0x8035_04E0) as u64;
    let height_u16 = read_u16(0x8035_04EC) as u64;
    let aspect_flag = read_u32((crate::engine::globals::SDA_BASE - 0x4778) as usize);
    let is_wide = aspect_flag.wrapping_sub(1).leading_zeros() >> 5;

    let bias_addr = crate::boot::entry::SDA2_BASE - 0x5440;
    let bias_addr_view = Obj80163b00::at(bias_addr);
    let bias = f64::from_bits(
        ((bias_addr_view.unk_0() as u64) << 32) | (bias_addr_view.unk_4() as u64),
    );
    let h_f = platform::fsubs(f64::from_bits(0x4330_0000_0000_0000 | height_u16), bias);
    let w_f = platform::fsubs(f64::from_bits(0x4330_0000_0000_0000 | width_u16), bias);

    let left = if is_wide != 0 {
        platform::fmuls(h_f as f64, bounds_ptr_view.unk_0() as f64) / w_f
    } else {
        bounds_ptr_view.unk_0()
    };
    let right = if is_wide != 0 {
        platform::fmuls(h_f as f64, bounds_ptr_view.unk_8() as f64) / w_f
    } else {
        bounds_ptr_view.unk_8()
    };

    camera_ptr_view.set_unk_0(0);
    let top = bounds_ptr_view.unk_4();
    let bottom = bounds_ptr_view.unk_c();
    platform::guest_fn!(0x802C_6AE0, fn(u32, f32, f32, f32, f32, f32, f32))(
        camera_ptr, top, bottom, left, right, near, far,
    );

    if is_wide != 0 {
        let sx = w_f / h_f;
        let one = read_f32(crate::boot::entry::SDA2_BASE - 0x544C);
        camera_ptr_view.set_unk_28(sx);
        camera_ptr_view.set_unk_2c(one);
        camera_ptr_view.set_unk_30(one);
    }

    platform::call1(0x802D_0F40, camera_ptr);

    let lyt_obj = this.wrapping_add(0x10);
    let vtable = read_u32(lyt_obj as usize);
    let draw_fn = read_u32(vtable.wrapping_add(0x34) as usize);
    platform::call2(draw_fn as usize, lyt_obj, this.wrapping_add(0x30));
}

// ---------------------------------------------------------------------------
// 0x80170F40 - draw full-screen solid or textured fader quad via GX
// ---------------------------------------------------------------------------

/// Draws a full-screen orthographic quad via GX, either solid-colored (when
/// `this + 0x44 == 0xFF`) or textured with the object's texture and matrix
/// fields (when `0 < *(this + 0x44) < 0xFF`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80170F40`; reached from the
///   data words at `0x8031BA3C` and `0x80329C48`.
/// - Address: `0x80170F40`, extent 1152 bytes, ending at `bclr 20,0` at
///   `0x801713BC`.
/// - Table: words at `0x8031BA3C` and `0x80329C48`, virtual fader draw method.
/// - Observed: returns early when `*(u8*)(this + 0x44) == 0`; builds an ortho
///   projection in `0x90(r1)` (`0x801C1350`, `0x801C9840`) and identity view
///   matrix in `0x60(r1)` (`0x801C04D0`, `0x801C9940`, `0x801C9A60`); if
///   `*(u8*)(this + 0x44) == 0xFF` configures solid GX state and emits 4 XYZ
///   vertices to `0xCC008000` (`GXWGFifo`), else initializes/loads a texture
///   at `0x10(r1)` (`0x801C6D90`, `0x801C74C0`) and texture matrix at `0x30(r1)`
///   (`0x801C0500`, `0x801C9A80`) and emits 4 XYZ+UV vertices to `0xCC008000`.
///
/// # Arguments
/// * `this` - fader object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every GX state call, stack buffer, constant load and FIFO write is
/// literal.
pub unsafe fn draw_fader_quad_80170f40(this: u32) {
    let obj80170f40 = Obj80170f40::at(this as usize);
    let half_w_base = read_f32(crate::boot::entry::SDA2_BASE - 0x52F8);
    let alpha_state = obj80170f40.unk_44();
    let scale = obj80170f40.unk_48();
    let half_w = platform::fmuls(half_w_base as f64, scale as f64);
    if alpha_state == 0 {
        return;
    }

    let c_top = read_f32(crate::boot::entry::SDA2_BASE - 0x52F4);
    let c_bot = read_f32(crate::boot::entry::SDA2_BASE - 0x52F0);
    let c_zero = read_f32(crate::boot::entry::SDA2_BASE - 0x5310);
    let c_one = read_f32(crate::boot::entry::SDA2_BASE - 0x531C);

    let proj = GuestLocal::at_frame(0x90, [0u32; 16]);
    let proj_ptr = proj.as_mut_ptr() as u32;
    platform::guest_fn!(0x801C_1350, fn(u32, f32, f32, f32, f32, f32, f32))(
        proj_ptr, c_top, c_bot, -half_w, half_w, c_zero, c_one,
    );
    platform::call2(0x801C_9840, proj_ptr, 1);

    let view = GuestLocal::at_frame(0x60, [0u32; 12]);
    let view_ptr = view.as_mut_ptr() as u32;
    platform::call1(0x801C_04D0, view_ptr);
    platform::call2(0x801C_9940, view_ptr, 0);
    platform::call1(0x801C_9A60, 0);

    let fifo = 0xCC00_8000usize;
    if obj80170f40.unk_44() >= 0xFF {
        platform::call0(0x801C_4070);
        platform::call0(0x801C_47C0);
        platform::call2(0x801C_37C0, 9, 1);
        platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
        platform::call1(0x801C_6AC0, 1);

        let color = GuestLocal::at_frame(0x0C, obj80170f40.unk_10());
        platform::call2(0x801C_69E0, 4, color.as_ptr() as u32);
        platform::call7(0x801C_6AF0, 4, 0, 0, 0, 0, 0, 2);
        platform::call1(0x801C_4A20, 0);
        platform::call1(0x801C_8110, 0);
        platform::call1(0x801C_81F0, 0);
        platform::call1(0x801C_88F0, 1);
        platform::call2(0x801C_8250, 0, 4);
        platform::call4(0x801C_8790, 0, 255, 255, 4);
        platform::call4(0x801C_8DC0, 0, 1, 0, 15);
        platform::call1(0x801C_8E10, 1);
        platform::call1(0x801C_8E40, 1);
        platform::call3(0x801C_8E70, 0, 0, 0);
        platform::call1(0x801C_5860, 2);
        platform::call3(0x801C_5570, 128, 0, 4);

        let neg_hw = -half_w;
        write_f32(fifo, neg_hw);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F4));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));

        write_f32(fifo, half_w);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F4));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));

        write_f32(fifo, half_w);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F0));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));

        write_f32(fifo, neg_hw);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F0));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
    } else {
        platform::call0(0x801C_4070);
        platform::call0(0x801C_47C0);
        platform::call2(0x801C_37C0, 9, 1);
        platform::call2(0x801C_37C0, 13, 1);
        platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
        platform::call5(0x801C_40B0, 0, 13, 1, 4, 0);
        platform::call1(0x801C_6AC0, 0);

        let color = GuestLocal::at_frame(0x08, obj80170f40.unk_10());
        platform::call2(0x801C_69E0, 4, color.as_ptr() as u32);
        platform::call7(0x801C_6AF0, 4, 0, 0, 0, 0, 0, 2);

        let tex_obj = GuestLocal::at_frame(0x10, [0u32; 8]);
        let tex_ptr = tex_obj.as_mut_ptr() as u32;
        let tex_data = obj80170f40.unk_4c();
        let tex_w = obj80170f40.unk_50() & 0xFFFF;
        let tex_h = obj80170f40.unk_54() & 0xFFFF;
        platform::guest_fn!(0x801C_6D90, fn(u32, u32, u32, u32, u32, u32, u32, u32))(
            tex_ptr, tex_data, tex_w, tex_h, 0, 0, 0, 0,
        );
        platform::call2(0x801C_74C0, tex_ptr, 0);

        let tex_mtx = GuestLocal::at_frame(0x30, [0u32; 12]);
        let tex_mtx_ptr = tex_mtx.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, this.wrapping_add(0x14), tex_mtx_ptr);
        platform::call3(0x801C_9A80, tex_mtx_ptr, 30, 1);

        platform::call6(0x801C_47D0, 0, 1, 4, 30, 0, 125);
        platform::call1(0x801C_4A20, 1);
        platform::call1(0x801C_8110, 0);
        platform::call1(0x801C_81F0, 0);
        platform::call1(0x801C_88F0, 1);
        platform::call5(0x801C_82F0, 0, 15, 15, 15, 15);
        platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
        platform::call5(0x801C_8330, 0, 7, 7, 7, 4);
        platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
        platform::call4(0x801C_8790, 0, 0, 0, 255);
        platform::call4(0x801C_8DC0, 1, 4, 5, 15);
        platform::call1(0x801C_8EB0, 1);
        platform::call5(0x801C_86C0, 4, 0, 1, 4, 0);
        platform::call3(0x801C_8E70, 0, 0, 0);
        platform::call1(0x801C_5860, 2);
        platform::call3(0x801C_5570, 128, 0, 4);

        let neg_hw = -half_w;
        write_f32(fifo, neg_hw);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F4));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));

        write_f32(fifo, half_w);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F4));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x531C));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));

        write_f32(fifo, half_w);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F0));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x531C));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x531C));

        write_f32(fifo, neg_hw);
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x52F0));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x5310));
        write_f32(fifo, read_f32(crate::boot::entry::SDA2_BASE - 0x531C));
    }
}

// ---------------------------------------------------------------------------
// 0x8017DAE0 - nw4r::lyt::AnimTransformBasic::Animate (pane animation)
// ---------------------------------------------------------------------------

/// Applies the animation resource entry `idx` from `this` to the layout pane
/// `pane`, handling `'RLPA'` (SRT/pane floats), `'RLVI'` (visibility bit), and
/// `'RLVC'` (vertex color components).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017DAE0`; reached from the
///   data word at `0x8032B010`.
/// - Address: `0x8017DAE0`, extent 480 bytes, ending at `bclr 20,0` at
///   `0x8017DCBC`.
/// - Table: word at `0x8032B010` (single pointer site), `nw4r::lyt::AnimTransformBasic::Animate`.
/// - Observed: indexes `res = *(this + 0x0C)` via `*(res + 0x10) + idx * 4`,
///   walks the `*(u8*)(anim + 0x14)` sub-blocks and dispatches on the FourCC
///   (`0x524C5041` `'RLPA'` via `0x8017D520` into `pane + 0x2C + target * 4`,
///   `0x524C5649` `'RLVI'` via `0x8017D430` into bit 0 of `pane + 0xCF`, and
///   `0x524C5643` `'RLVC'` via `0x8017D520`, `+ 0.5` at `0x802F5E2C`, GQR2
///   `psq_st` u8 quantization, and `vtable[0x30](pane, target, byte)`).
///
/// # Arguments
/// * `this` - `AnimTransformBasic` instance (`r3`).
/// * `idx` - animation content index (`r4`).
/// * `pane` - target `nw4r::lyt::Pane` (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every offset, FourCC dispatch, evaluator call, and virtual call is
/// literal; `psq_st ..., 1, 2` models standard GQR2 u8 clamping.
pub unsafe fn apply_anim_blocks_8017dae0(this: u32, idx: u32, pane: u32) {
    let obj8017dae0 = Obj8017dae0::at(this as usize);
    let pane_view = Obj8017dae0Pane::at(pane as usize);
    let res = obj8017dae0.unk_c();
    let res_view = Obj8017dae0Res::at(res as usize);
    let half = read_f32(0x802F_5E2C);
    let table_off = res_view.unk_10();
    let entry_off = read_u32(res.wrapping_add(table_off).wrapping_add(idx << 2) as usize);
    let anim = res.wrapping_add(entry_off);
    let anim_view = Obj8017dae0Anim::at(anim as usize);

    let mut block_ptr = anim.wrapping_add(0x18);
    let mut block_idx = 0u32;
    while (block_idx as i32) < (anim_view.unk_14() as i32) {
        let block_off = read_u32(block_ptr as usize);
        let block = anim.wrapping_add(block_off);
        let block_view = Obj8017dae0Block::at(block as usize);
        let kind = block_view.unk_0();
        let mut target_ptr = block.wrapping_add(0x08);

        let tag = kind.wrapping_add(0xADB4_0000);
        if tag == 0x5041 {
            // 'RLPA'
            let frame = obj8017dae0.unk_10();
            let mut i = 0u32;
            while (i as i32) < (block_view.unk_4() as i32) {
                let target_off = read_u32(target_ptr as usize);
                let target = block.wrapping_add(target_off);
                let keys = target.wrapping_add(Obj8017dae0Target::at(target as usize).unk_8());
                let key_num = Obj8017dae0Target::at(target as usize).unk_4() as u32;
                let val = platform::guest_fn!(0x8017_D520, fn(u32, u32, f32) -> f32)(
                    keys, key_num, frame,
                );
                let slot = Obj8017dae0Target::at(target as usize).unk_1() as u32;
                write_f32(pane.wrapping_add(slot << 2).wrapping_add(0x2C) as usize, val);
                target_ptr = target_ptr.wrapping_add(4);
                i = i.wrapping_add(1);
            }
        } else if tag == 0x5649 {
            // 'RLVI'
            let frame = obj8017dae0.unk_10();
            let mut i = 0u32;
            while (i as i32) < (block_view.unk_4() as i32) {
                let target_off = read_u32(target_ptr as usize);
                let target = block.wrapping_add(target_off);
                let keys = target.wrapping_add(Obj8017dae0Target::at(target as usize).unk_8());
                let key_num = Obj8017dae0Target::at(target as usize).unk_4() as u32;
                let res_val = platform::guest_fn!(0x8017_D430, fn(u32, u32, f32) -> u32)(
                    keys, key_num, frame,
                );
                let bit = if (res_val & 0xFFFF) != 0 { 1u8 } else { 0u8 };
                let old = pane_view.unk_cf();
                pane_view.set_unk_cf((old & 0xFE) | bit);
                target_ptr = target_ptr.wrapping_add(4);
                i = i.wrapping_add(1);
            }
        } else if tag == 0x5643 {
            // 'RLVC'
            let count = block_view.unk_4() as i32;
            let frame = obj8017dae0.unk_10();
            if count > 0 {
                let mut i = 0u32;
                while (i as i32) < (block_view.unk_4() as i32) {
                    let target_off = read_u32(target_ptr as usize);
                    let target = block.wrapping_add(target_off);
                    let keys = target.wrapping_add(Obj8017dae0Target::at(target as usize).unk_8());
                    let key_num = Obj8017dae0Target::at(target as usize).unk_4() as u32;
                    let val = platform::guest_fn!(0x8017_D520, fn(u32, u32, f32) -> f32)(
                        keys, key_num, frame,
                    );
                    let rounded = platform::fadds(val as f64, half as f64);
                    let byte = if rounded <= 0.0 || rounded.is_nan() {
                        0u32
                    } else if rounded >= 255.0 {
                        255u32
                    } else {
                        rounded as u8 as u32
                    };
                    let vtable = pane_view.unk_0();
                    let set_vtx_color = read_u32(vtable.wrapping_add(0x30) as usize);
                    let elem = Obj8017dae0Target::at(target as usize).unk_1() as u32;
                    platform::call3(set_vtx_color as usize, pane, elem, byte);
                    target_ptr = target_ptr.wrapping_add(4);
                    i = i.wrapping_add(1);
                }
            }
        }

        block_ptr = block_ptr.wrapping_add(4);
        block_idx = block_idx.wrapping_add(1);
    }
}

// ---------------------------------------------------------------------------
// 0x8017FAB0 - nw4r::lyt::Layout::Build
// ---------------------------------------------------------------------------

/// Parses a binary `'RLYT'` layout resource and constructs the pane hierarchy
/// and group container in `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8017FAB0`; reached from the
///   data word at `0x8032B244`.
/// - Address: `0x8017FAB0`, extent 772 bytes, ending at `bclr 20,0` at
///   `0x8017FDB0`.
/// - Table: word at `0x8032B244` (single pointer site), `nw4r::lyt::Layout::Build`.
/// - Observed: validates the `'RLYT'` header via `0x8017E590`, initializes a
///   4-word `ResBlockSet` at `0x08(r1)` (`{txl1, fnl1, mat1, res_acc}`), walks
///   `*(u16*)(buf + 0x0E)` sections starting at `buf + *(u16*)(buf + 0x0C)`,
///   and dispatches on FourCC (`lyt1`, `txl1`, `fnl1`, `mat1`, `pan1`/`pic1`/
///   `txt1`/`wnd1`/`bnd1` via `0x80180240` and `0x80183910`, `pas1`/`pae1`,
///   `grp1` via `mspAllocator` at `0x80378008` + `0x801D5540`/`0x8017F450`/
///   `0x8017F6E0`, and `grs1`/`gre1`); returns `1` on success or `0` on bad
///   header.
///
/// # Arguments
/// * `this` - `nw4r::lyt::Layout` instance (`r3`).
/// * `buf` - pointer to the `'RLYT'` binary resource (`r4`).
/// * `res_acc` - `nw4r::lyt::ResourceAccessor` pointer (`r5`).
///
/// # Returns
/// `1` if the `'RLYT'` header was valid and parsed, `0` otherwise (`r3`).
///
/// # Confidence
/// high - every FourCC branch, allocator call, linked-list init and store is
/// literal.
pub unsafe fn parse_layout_sections_8017fab0(this: u32, buf: u32, res_acc: u32) -> u32 {
    let buf_view = Obj8017fab0Buf::at(buf as usize);
    let obj8017fab0 = Obj8017fab0::at(this as usize);
    if platform::call2(0x8017_E590, buf, 0x524C_5954) == 0 {
        return 0;
    }

    let res_set = GuestLocal::at_frame(0x08, [0u32, 0u32, 0u32, res_acc]);
    let res_set_ptr = res_set.as_mut_ptr() as u32;
    let res_set_ptr_view = Obj8017fab0ResSetPtr::at(res_set_ptr as usize);

    let mut parent_pane = 0u32;
    let mut last_pane = 0u32;
    let mut has_root_group = false;
    let mut group_depth = 0u32;
    let mut sec_idx = 0u32;
    let mut sec = buf.wrapping_add(buf_view.section_offset() as u32);

    while (sec_idx as i32) < (buf_view.section_count() as i32) {
        let kind = Obj8017fab0Sec::at(sec as usize).unk_0();
        match kind {
            0x6C79_7431 => {
                // 'lyt1'
                let origin = if Obj8017fab0Sec::at(sec as usize).unk_8() != 0 {
                    1u8
                } else {
                    0u8
                };
                obj8017fab0.set_unk_20(origin);
                obj8017fab0.set_unk_18(Obj8017fab0Sec::at(sec as usize).unk_c());
                obj8017fab0.set_unk_1c(Obj8017fab0Sec::at(sec as usize).unk_10());
            }
            0x7478_6C31 => {
                // 'txl1'
                res_set_ptr_view.set_unk_0(sec);
            }
            0x666E_6C31 => {
                // 'fnl1'
                res_set_ptr_view.set_unk_4(sec);
            }
            0x6D61_7431 => {
                // 'mat1'
                res_set_ptr_view.set_unk_8(sec);
            }
            0x626E_6431 | 0x7061_6E31 | 0x7069_6331 | 0x7478_7431 | 0x776E_6431 => {
                // 'bnd1', 'pan1', 'pic1', 'txt1', 'wnd1'
                let pane = platform::call3(0x8018_0240, kind, sec, res_set_ptr);
                if pane != 0 {
                    if obj8017fab0.unk_10() == 0 {
                        obj8017fab0.set_unk_10(pane);
                    }
                    if parent_pane != 0 {
                        platform::call2(0x8018_3910, parent_pane, pane);
                    }
                    last_pane = pane;
                }
            }
            0x7061_7331 => {
                // 'pas1'
                parent_pane = last_pane;
            }
            0x7061_6531 => {
                // 'pae1'
                last_pane = parent_pane;
                parent_pane = Obj8017fab0Pane::at(parent_pane as usize).unk_c();
            }
            0x6772_7031 => {
                // 'grp1'
                if !has_root_group {
                    has_root_group = true;
                    let alloc = read_u32(0x8037_8008);
                    let mem = platform::call2(0x801D_5540, alloc, 12);
                    if mem != 0 {
                        let head = mem.wrapping_add(4);
                        Obj8017fab0Mem::at(mem as usize).set_unk_4(0);
                        Obj8017fab0Mem::at(mem as usize).set_unk_8(0);
                        Obj8017fab0Mem::at(mem as usize).set_unk_0(0);
                        Obj8017fab0Mem::at(mem as usize).set_unk_4(head);
                        Obj8017fab0Mem::at(mem as usize).set_unk_8(head);
                    }
                    obj8017fab0.set_unk_14(mem);
                } else if obj8017fab0.unk_14() != 0 && group_depth == 1 {
                    let root_pane = obj8017fab0.unk_10();
                    let alloc = read_u32(0x8037_8008);
                    let mem = platform::call2(0x801D_5540, alloc, 44);
                    let group = if mem != 0 {
                        platform::call3(0x8017_F450, mem, sec, root_pane)
                    } else {
                        0
                    };
                    if group != 0 {
                        platform::call2(0x8017_F6E0, obj8017fab0.unk_14(), group);
                    }
                }
            }
            0x6772_7331 => {
                // 'grs1'
                group_depth = group_depth.wrapping_add(1);
            }
            0x6772_6531 => {
                // 'gre1'
                group_depth = group_depth.wrapping_sub(1);
            }
            _ => {}
        }

        sec = sec.wrapping_add(Obj8017fab0Sec::at(sec as usize).unk_4());
        sec_idx = sec_idx.wrapping_add(1);
    }

    1
}




/// Returns the word at `this + 0x04`.
///
/// The two instructions are the getter that pairs with the tabled setter
/// [`crate::resource::registry::m_print_my_print_base_set_font`] (`stw r4,0x4(r3)` at
/// `0x8016F830`). They belong to the same 8-byte accessor cluster: `0x8016F830`
/// stores `+0x04`, this body loads it, `0x8016F850` stores a byte at `+0x14`
/// and `0x8016F860` loads it, then the first `stwu` body of the block starts
/// at `0x8016F870`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8016F840`.
/// - Address: `0x8016F840`, extent `8` bytes, ending at the `bclr 20,0` at
///   `0x8016F844`; two zero words follow at `0x8016F848` and the next start is
///   `0x8016F850`.
/// - Set: candidate `0x8016F838` of `work/p13/set6.txt`. The words at
///   `0x8016F838`/`0x8016F83C` are the zero pad after the `bclr` at
///   `0x8016F834`, so the body starts eight bytes after the candidate; the
///   word at the candidate itself is `0x00000000`.
/// - Table: none - `0x8016F840` is not a slot in any table listed in
///   `docs/UNTABLED_POINTER_TABLES.md`, and no word of any `PT_LOAD` segment
///   equals `0x8016F840` (scanned over the whole image), so it is reachable
///   only through a runtime-built vtable or an untabled caller.
/// - Observed: `lwz r3,0x4(r3)` then `bclr 20,0`; no prologue, no stack frame,
///   no save/restore and no other instruction.
///
/// # Arguments
/// * `this` - object whose `+0x04` word is read (`r3` in, `r3` out).
///
/// # Returns
/// The word stored at `this + 0x04`.
///
/// # Safety
/// `this + 0x04` must be a readable word. A null `this` is not tested, so the
/// caller guarantees a live object; nothing is written.
///
/// # Confidence
/// high - both instructions and the 8-byte extent are literal, and the setter
/// at `0x8016F830` fixes the field offset.
pub unsafe fn get_unk_4_8016f840(this: usize) -> u32 {
    let obj8016f840 = Obj8016f840::at(this);
    obj8016f840.unk_4()
}

/// `li r3,0; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x80168b30`, extent 8 bytes, ending at `0x80168b34`; no `functions.tsv` row.
/// - Observed: `li r3,0` / `blr`.
///
/// # Returns
/// `0` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_0_80168b30() -> u32 { 0 }

/// Tail branch to `0x802b8b10` with the incoming registers unchanged.
///
/// # Original (untabled)
/// - Address: `0x8016a6e0`, extent 4 bytes, ending at `0x8016a6e0`; no `functions.tsv` row.
/// - Observed: `b 0x802b8b10`.
///
/// # Arguments
/// - `this`: forwarded in `r3` as received.
///
/// # Returns
/// Whatever the target returns.
///
/// # Safety
/// The target must accept the caller's argument registers.
///
/// # Confidence
/// high - single literal branch.
pub unsafe fn forward_to_relay_fields_8016a6e0(this: usize) -> u32 {
    crate::platform::call1(0x802b_8b10, this as u32)
}

/// Tail branch to `0x802b8b30` with the incoming registers unchanged.
///
/// # Original (untabled)
/// - Address: `0x8016a6f0`, extent 4 bytes, ending at `0x8016a6f0`; no `functions.tsv` row.
/// - Observed: `b 0x802b8b30`.
///
/// # Arguments
/// - `this`: forwarded in `r3` as received.
///
/// # Returns
/// Whatever the target returns.
///
/// # Safety
/// The target must accept the caller's argument registers.
///
/// # Confidence
/// high - single literal branch.
pub unsafe fn forward_to_relay_field_8016a6f0(this: usize) -> u32 {
    crate::platform::call1(0x802b_8b30, this as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80158090`, extent 16 bytes, ending at `0x8015809c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_80158090(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80158e90`, extent 16 bytes, ending at `0x80158e9c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot18_80158e90(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159d40`, extent 16 bytes, ending at `0x80159d4c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot28_80159d40(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159e20`, extent 16 bytes, ending at `0x80159e2c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_80159e20(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015ad60`, extent 16 bytes, ending at `0x8015ad6c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot18_8015ad60(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015b220`, extent 16 bytes, ending at `0x8015b22c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_8015b220(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015c610`, extent 16 bytes, ending at `0x8015c61c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_8015c610(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Virtual-slot trampoline: dispatches slot `+0x18` of the sub-object at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015C6F0`, extent 16 bytes, ending at `bcctr 20,0` at `0x8015C6FC`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x18(r12)`; `mtspr ctr,r12`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - four literal instructions; receiver and slot offset explicit.
pub unsafe fn dispatch_member18_vslot18_8015c6f0(this: usize) -> u32 {
    let sub = this + 0x18;
    let vt = read_u32(sub) as usize;
    platform::call1(read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize, sub as u32)
}

/// Virtual-slot trampoline: dispatches slot `+0x28` of the sub-object at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015CA40`, extent 16 bytes, ending at `bcctr 20,0` at `0x8015CA4C`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn dispatch_member18_vslot28_8015ca40(this: usize) -> u32 {
    let sub = this + 0x18;
    let vt = read_u32(sub) as usize;
    platform::call1(read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize, sub as u32)
}

/// Virtual-slot trampoline: dispatches slot `+0x0C` of the sub-object at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DC10`, extent 16 bytes, ending at `bcctr 20,0` at `0x8015DC1C`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0xC(r12)`; `mtspr ctr,r12`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn dispatch_member18_vslot0c_8015dc10(this: usize) -> u32 {
    let sub = this + 0x18;
    let vt = read_u32(sub) as usize;
    platform::call1(read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize, sub as u32)
}

/// Virtual-slot trampoline: dispatches slot `+0x1C` of the sub-object at `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DD10`, extent 16 bytes, ending at `bcctr 20,0` at `0x8015DD1C`.
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x1C(r12)`; `mtspr ctr,r12`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline.
pub unsafe fn dispatch_member18_vslot1c_8015dd10(this: usize) -> u32 {
    let sub = this + 0x18;
    let vt = read_u32(sub) as usize;
    platform::call1(read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize, sub as u32)
}

/// Stores three words into `+0x4C`/`+0x50`/`+0x54`.
///
/// # Original (untabled)
/// - Address: `0x80170D30`, extent 16 bytes, ending at `blr` at `0x80170D3C`.
/// - Observed: `stw r4,0x4C(r3)`; `stw r5,0x50(r3)`; `stw r6,0x54(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - three literal stores.
pub unsafe fn store_three_words_80170d30(this: usize, a: u32, b: u32, c: u32) {
    let obj80170d30 = Obj80170d30::at(this);
    obj80170d30.set_unk_4c(a);
    obj80170d30.set_unk_50(b);
    obj80170d30.set_unk_54(c);
}

/// Constant-return predicate.
///
/// # Original (untabled)
/// - `0x8014AC00..0x8014AC08` (8 bytes): `li r3,1`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1_8014ac00() -> u32 {
    1
}

/// State clear.
///
/// # Original (untabled)
/// - `0x80158E10..0x80158E24` (0x14 bytes): `+0x43C=0`, `+0x451=0`, `+0x453=0`.
/// - Observed: one `stw`, two `stb`, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - offsets and constants literal.
pub unsafe fn game_display_initialize_state_proc_main_game(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    obj80158e10.set_unk_43c(0);
    obj80158e10.set_unk_451(0);
    obj80158e10.set_unk_453(0);
}

/// Mode gate.
///
/// # Original (untabled)
/// - `0x80158E30..0x80158E84` (0x54 bytes): if `+0x438 == 1`, zeroes `+0x440`
///   and tail-calls slot `+0x18` on `this+0x390` with `0x803770B8`; otherwise,
///   when byte `+0x44C` is non-zero, tail-calls the same slot with
///   `0x803770F8`; `beqlr`s when `+0x44C` is zero.
/// - Observed: two `bcctr` tail calls, later block reached by `bc`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both descriptors, the gate words and the branch target literal.
pub unsafe fn game_display_execute_state_proc_main_game(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    if obj80158e10.unk_438() == 1 {
        obj80158e10.set_unk_440(0);
        let object = this + 0x390;
        call2(read_u32(read_u32(object) as usize + 0x18) as usize, object as u32, 0x8037_70B8);
    } else if obj80158e10.unk_44c() != 0 {
        let object = this + 0x390;
        call2(read_u32(read_u32(object) as usize + 0x18) as usize, object as u32, 0x8037_70F8);
    }
}

/// State init.
///
/// # Original (untabled)
/// - `0x80158EB0..0x80158EC4` (0x14 bytes): `+0x43C=1`, `+0x438=0`, `blr`.
/// - Observed: two word stores.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all five words literal.
pub unsafe fn game_display_initialize_state_proc_main_pause(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    obj80158e10.set_unk_43c(1);
    obj80158e10.set_unk_438(0);
}

/// Mode gate.
///
/// # Original (untabled)
/// - `0x80158ED0..0x80158EF4` (0x24 bytes): `+0x440 != 1` → `bnelr`; else
///   `lwzu r12,0x390(r3)` and tail-call slot `+0x18` with `0x80377078`.
/// - Observed: one tail `bcctr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - gate word, offset and descriptor literal.
pub unsafe fn game_display_execute_state_proc_main_pause(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    if obj80158e10.unk_440() != 1 {
        return;
    }
    let object = this + 0x390;
    call2(read_u32(read_u32(object) as usize + 0x18) as usize, object as u32, 0x8037_7078);
}

/// Field clear.
///
/// # Original (untabled)
/// - `0x80158F00..0x80158F0C` (0xC bytes): `+0x440=0`; `blr`.
/// - Observed: one word store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn game_display_finalize_state_proc_main_pause(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    obj80158e10.set_unk_440(0);
}

/// Carry/init handler.
///
/// # Original (untabled)
/// - `0x80158F10..0x80158F60` (0x50 bytes): sets `+0x40C=10`, `+0x410=50`,
///   `+0x444=1`, byte `+0x453=1`, `+0x400=0`; computes
///   `extsh((*(*(r13-0x5610)+4)+0xFFF) >> 12)` and stores it at `*(r13-0x56D0)+4`;
///   `beqlr`s when byte `(r13-0x569E)` is zero, else tail-branches `0x80159630`.
/// - Observed: `srawi`/`extsh` pair, conditional `bclr 12,2`, tail `b` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - globals, shifts and both terminators literal.
pub unsafe fn game_display_initialize_state_proc_goal_settle_up(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    obj80158e10.set_unk_40c(10);
    obj80158e10.set_unk_410(50);
    obj80158e10.set_unk_444(1);
    obj80158e10.set_unk_453(1);
    obj80158e10.set_unk_400(0);
    let size = read_u32(read_u32(crate::engine::globals::SDA_BASE - 0x5610) as usize + 0x4);
    let pages = (((size as i32).wrapping_add(0xFFF)) >> 12) as i16 as i32 as u32;
    write_u32(read_u32(crate::engine::globals::SDA_BASE - 0x56D0) as usize + 0x4, pages);
    if read_u8(crate::engine::globals::SDA_BASE - 0x569E) != 0 {
        call1(0x8015_9630, this as u32);
    }
}

/// Counter step.
///
/// # Original (untabled)
/// - `0x80159070..0x80159098` (0x28 bytes): compares `+0x400` with `+0x408`;
///   increments when below, zeroes `+0x444` when not.
/// - Observed: `cmp` + `bc 4,0` selects the second block; both end in `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - comparison and both terminators literal.
pub unsafe fn game_display_execute_state_proc_goal_end(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    let current = obj80158e10.unk_400();
    let limit = obj80158e10.unk_408();
    if (current as i32) < limit as i32 {
        obj80158e10.set_unk_400(current.wrapping_add(1));
    } else {
        obj80158e10.set_unk_444(0);
    }
}

/// Out-parameter clear (duplicate of `0x8010E6D0`).
///
/// # Original (untabled)
/// - `0x80159DB0..0x80159DBC` (0xC bytes): `li r0,0`; `stw r0,0(r4)`; `blr`.
/// - Observed: `r3` is unread.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn clear_word_80159db0(_this: usize, target: usize) {
    write_u32(target, 0);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x80159DC0..0x80159DDC` (0x1C bytes): `(this[8], this[4])` through slot
///   `+0x28` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot28_with_arg_80159dc0(this: usize) {
    let obj80159dc0 = Obj80159dc0::at(this);
    let object = obj80159dc0.unk_8() as usize;
    let arg = obj80159dc0.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x28) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x80159DE0..0x80159DFC` (0x1C bytes): slot `+0x2C` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot2c_with_arg_80159de0(this: usize) {
    let obj80159de0 = Obj80159de0::at(this);
    let object = obj80159de0.unk_8() as usize;
    let arg = obj80159de0.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x2C) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x80159E00..0x80159E1C` (0x1C bytes): slot `+0x30` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot30_with_arg_80159e00(this: usize) {
    let obj80159e00 = Obj80159e00::at(this);
    let object = obj80159e00.unk_8() as usize;
    let arg = obj80159e00.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x30) as usize, object as u32, arg);
}

/// State clear.
///
/// # Original (untabled)
/// - `0x8015AE50..0x8015AE6C` (0x1C bytes): zeroes bytes `+0x294`, `+0x292`,
///   `+0x293` and stores `-1` at `+0x288`.
/// - Observed: three `stb`, one `stw`, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - offsets and constants literal.
pub unsafe fn pausewindow_finalize_state_open_anime_end_wait(this: usize) {
    let obj8015a810 = Obj8015a810::at(this);
    obj8015a810.set_unk_294(0);
    obj8015a810.set_unk_292(0);
    obj8015a810.set_unk_293(0);
    obj8015a810.set_unk_288(0xFFFF_FFFF);
}

/// Field clear.
///
/// # Original (untabled)
/// - `0x8015AF40..0x8015AF4C` (0xC bytes): `+0x294=0`; `blr`.
/// - Observed: one byte store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn pausewindow_finalize_state_button_change_anime_end_wait(this: usize) {
    let obj8015a810 = Obj8015a810::at(this);
    obj8015a810.set_unk_294(0);
}

/// Pause-window forwarder.
///
/// # Original (untabled)
/// - `0x8015AF50..0x8015AF54` (4 bytes): `b 0x8015AC30`.
/// - Observed: `r3` forwarded untouched; target is `void`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one word literal.
pub unsafe fn pausewindow_initialize_state_pause_disp(this: u32) {
    call1(0x8015_AC30, this);
}

/// Global-handle forwarder.
///
/// # Original (untabled)
/// - `0x8015B020..0x8015B02C` (0xC bytes): `lwz r3,(r13-0x53B8)`; `li r4,0`;
///   `b 0x8010C780`.
/// - Observed: `(handle, 0)` tail call.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn pausewindow_finalize_state_pause_disp() {
    call2(0x8010_C780, read_u32(crate::engine::globals::SDA_BASE - 0x53B8), 0);
}

/// Pause-window select.
///
/// # Original (untabled)
/// - `0x8015B030..0x8015B04C` (0x1C bytes): `+0x294=1`; `r4=*(this+0x284)+9`;
///   `r3=this+0x70`; `r5=0`; `b 0x800C92F0`.
/// - Observed: `addi r4,r4,9`, `addi r3,r3,0x70`, tail branch.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all constants and offsets literal.
pub unsafe fn pausewindow_initialize_state_hit_anime_end_wait(this: usize) {
    let obj8015a810 = Obj8015a810::at(this);
    let index = obj8015a810.unk_284().wrapping_add(9);
    obj8015a810.set_unk_294(1);
    call3(0x800C_92F0, (this + 0x70) as u32, index, 0);
}

/// Field clear.
///
/// # Original (untabled)
/// - `0x8015B0B0..0x8015B0BC` (0xC bytes): `+0x294=0`; `blr`.
/// - Observed: one byte store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn pausewindow_finalize_state_hit_anime_end_wait(this: usize) {
    let obj8015a810 = Obj8015a810::at(this);
    obj8015a810.set_unk_294(0);
}

/// Pause-window select.
///
/// # Original (untabled)
/// - `0x8015B0C0..0x8015B0D8` (0x18 bytes): `+0x294=1`; `r4=2`; `r5=0`;
///   `r3=this+0x70`; `b 0x800C92F0`.
/// - Observed: tail branch with the pane already rebased.
///
/// # Returns
/// The tail callee's `r3`.
///
/// # Confidence
/// high - all constants and offsets literal.
pub unsafe fn pausewindow_initialize_state_clouse_anime_end_wait(this: usize) -> u32 {
    let obj8015a810 = Obj8015a810::at(this);
    obj8015a810.set_unk_294(1);
    call3(0x800C_92F0, (this + 0x70) as u32, 2, 0)
}

/// Field clear.
///
/// # Original (untabled)
/// - `0x8015B140..0x8015B14C` (0xC bytes): `+0x294=0`; `blr`.
/// - Observed: one byte store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn pausewindow_finalize_state_clouse_anime_end_wait(this: usize) {
    let obj8015a810 = Obj8015a810::at(this);
    obj8015a810.set_unk_294(0);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8015B1C0..0x8015B1DC` (0x1C bytes): slot `+0x28` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot28_with_arg_8015b1c0(this: usize) {
    let obj8015b1c0 = Obj8015b1c0::at(this);
    let object = obj8015b1c0.unk_8() as usize;
    let arg = obj8015b1c0.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x28) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8015B1E0..0x8015B1FC` (0x1C bytes): slot `+0x2C` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot2c_with_arg_8015b1e0(this: usize) {
    let obj8015b1e0 = Obj8015b1e0::at(this);
    let object = obj8015b1e0.unk_8() as usize;
    let arg = obj8015b1e0.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x2C) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8015B200..0x8015B21C` (0x1C bytes): slot `+0x30` of `*(this[8])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot30_with_arg_8015b200(this: usize) {
    let obj8015b200 = Obj8015b200::at(this);
    let object = obj8015b200.unk_8() as usize;
    let arg = obj8015b200.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x30) as usize, object as u32, arg);
}

/// Leaf byte predicate over the object at `+0xF0`.
///
/// # Original (untabled)
/// - Extent: `0x8015BC90..0x8015BCA8` (24 bytes), ends at `bclr 20,0`; two zero
///   words precede it.
/// - observed: `lwz r3,0xF0(r3)` / `lbz r3,0x208(r3)` / `neg r0,r3` /
///   `or r0,r0,r3` / `rlwinm r3,r0,1,31,31` - the canonical `x != 0` test.
///
/// # Returns
/// `1` when the byte is non-zero, else `0`.
///
/// # Confidence
/// high - six instructions, no calls, and the `neg`/`or` idiom is the standard
/// non-zero test.
pub unsafe fn test_object_flag_8015bc90(this: usize) -> u32 {
    let obj8015bc90 = Obj8015bc90::at(this);
    let object = obj8015bc90.unk_f0() as usize;
    let object_view = Obj8015bc90Object::at(object);
    let flag = object_view.unk_208();
    u32::from(flag != 0)
}

/// Stores the hook address `0x8015B960` through the SDA1 pointer and reports `1`.
///
/// # Original (untabled)
/// - Extent: `0x8015BCF0..0x8015BD08` (24 bytes), ends at `bclr 20,0`; the
///   preceding body returns at `0x8015BCEC`.
/// - observed: `lwz r4,-0x5728(r13)` / `lis r5,0x8016` / `addi r5,r5,-0x46A0` /
///   `li r3,1` / `stw r5,0(r4)`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one global load, one store, one constant.
pub unsafe fn install_handler_8015bcf0() -> u32 {
    let slot = read_u32(crate::boot::entry::SDA1_BASE - 0x5728) as usize;
    write_u32(slot, 0x8015_B960);
    1
}

/// Ticks the two `+0x108`/`+0x10C` counters and then, once the decremented
/// `+0x10C` counter has stopped being positive, hands the `+0x74` state object
/// to its `+0x18` slot with state id `0x80377548`.
///
/// # Original (untabled)
/// - Extent: `0x8015CD90..0x8015CDC4` (52 bytes), ends at the `bcctr 20,0` tail
///   dispatch.
/// - observed: two `lwz`, `addic.`/`stw` and `addi`/`stw` decrements, then
///   `bclr 12,1` (return while the first result is still greater than zero),
///   `lwzu r12,0x74(r3)`, `lis r4,0x8037` / `addi r4,r4,0x7548`,
///   `lwz r12,0x18(r12)`, `bcctr`.
///
/// # Returns
/// Nothing; the tail dispatch leaves the state object in `r3`.
///
/// # Confidence
/// medium-high - the decrements, the positive test and the slot are literal; the
/// `+0x18` slot's role (state-id setter) is inferred from the sibling bodies and
/// from `0x80377548` being `dScBoot_c::StateID_WiiStrapDispEnd`.
pub unsafe fn sc_boot_execute_state_wii_strap_key_wait(this: usize) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let first = obj8015cd90.unk_10c() as i32;
    let second = obj8015cd90.unk_108();
    obj8015cd90.set_unk_10c(first.wrapping_sub(1) as u32);
    obj8015cd90.set_unk_108(second.wrapping_sub(1));
    if first.wrapping_sub(1) > 0 {
        return;
    }
    let state = obj8015cd90.unk_74() as usize;
    let state_view = Obj8015cd90State::at(state);
    platform::call3(
        state_view.unk_18() as usize,
        (this + 0x74) as u32,
        0x8037_7548,
        second,
    );
}

/// Tail-calls `0x8010E490` on the SDA1 singleton with a zero second argument.
///
/// # Original (untabled)
/// - Extent: `0x8015CF60..0x8015CF6C` (12 bytes); ends at `b 0x8010E490`.
/// - observed: `lwz r3,-0x53A8(r13)` / `li r4,0` / `b`.
///
/// # Returns
/// Whatever `0x8010E490` returns in `r3`.
///
/// # Confidence
/// high - the tail branch is explicit; only the callee's meaning is unknown.
pub unsafe fn sc_boot_finalize_state_wii_strap_fade_out() -> u32 {
    let singleton = read_u32(crate::boot::entry::SDA1_BASE - 0x53A8);
    platform::call2(0x8010_E490, singleton, 0)
}

/// Ticks the two signed counters at `+0x108`/`+0x10C` down by one while they are
/// positive, then hands the `+0x74` state object to its `+0x18` slot with state
/// id `0x80377648` when the `+0x102` byte is set.
///
/// # Original (untabled)
/// - Extent: `0x8015D0F0..0x8015D13C` (76 bytes), ends at the `bcctr 20,0` tail
///   dispatch.
/// - observed: two `lwz`/`cmpi`/`bc 4,1` guards around `addi -1`/`stw` (each
///   decrement is skipped when the counter is not greater than zero), then
///   `lbz r0,0x102(r3)` / `bclr 12,2` (return when zero) / `lwzu r12,0x74(r3)` /
///   `lis r4,0x8037` / `addi r4,r4,0x7648` / `lwz r12,0x18(r12)` / `bcctr`.
///
/// # Arguments
/// - `this`: boot-scene object with the `+0x74` state machine.
/// - `param_5`: `r5` reaches the dispatch untouched; the body never writes it.
///
/// # Returns
/// Nothing; the tail dispatch leaves the state object in `r3`.
///
/// # Confidence
/// medium-high - both guards, the `+0x102` test and the slot are literal; the
/// `r5` pass-through is the caller's word.
pub unsafe fn sc_boot_execute_state_controller_information_sound_wait(this: usize, param_5: u32) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let first = obj8015cd90.unk_108() as i32;
    if first > 0 {
        obj8015cd90.set_unk_108(first.wrapping_sub(1) as u32);
    }
    let second = obj8015cd90.unk_10c() as i32;
    if second > 0 {
        obj8015cd90.set_unk_10c(second.wrapping_sub(1) as u32);
    }
    if obj8015cd90.unk_102() == 0 {
        return;
    }
    let state = obj8015cd90.unk_74() as usize;
    let state_view = Obj8015cd90State::at(state);
    platform::call3(
        state_view.unk_18() as usize,
        (this + 0x74) as u32,
        0x8037_7648,
        param_5,
    );
}

/// Ticks `+0x108` while it is positive, ticks `+0x10C` unconditionally, then
/// latches `+0x20C` of the `+0xFC` sub-object and dispatches state `0x80377688`
/// once the ticked `+0x10C` value is no longer positive.
///
/// # Original (untabled)
/// - Extent: `0x8015D160..0x8015D1A8` (72 bytes), ends at the `bcctr 20,0` tail
///   dispatch.
/// - observed: `lwz`/`cmpi`/`bc 4,1` guard around the first decrement,
///   `addic.` - `stw` for the second, `bclr 12,1` (return while the second
///   result is still greater than zero), then
///   `lwz r5,0xFC(r3)` / `li r0,1` / `stw r0,0x20C(r5)` /
///   `lis r4,0x8037` / `addi r4,r4,0x7688` / `lwzu r12,0x74(r3)` / `bcctr`.
///
/// # Returns
/// Nothing; the tail dispatch leaves the state object in `r3` and the latched
/// sub-object in `r5`.
///
/// # Confidence
/// medium-high - the two decrement forms differ exactly as written, and the
/// `+0xFC`/`+0x20C` latch is literal.
pub unsafe fn sc_boot_execute_state_controller_information_key_wait(this: usize) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let first = obj8015cd90.unk_108() as i32;
    if first > 0 {
        obj8015cd90.set_unk_108(first.wrapping_sub(1) as u32);
    }
    let second = obj8015cd90.unk_10c() as i32;
    obj8015cd90.set_unk_10c(second.wrapping_sub(1) as u32);
    if second.wrapping_sub(1) > 0 {
        return;
    }
    let sub = obj8015cd90.unk_fc() as usize;
    let sub_view = Obj8015d160Sub::at(sub);
    sub_view.set_unk_20c(1);
    let state = obj8015cd90.unk_74() as usize;
    let state_view = Obj8015cd90State::at(state);
    platform::call3(
        state_view.unk_18() as usize,
        (this + 0x74) as u32,
        0x8037_7688,
        sub as u32,
    );
}

/// Tail-calls `0x800E1680` on the SDA1 singleton.
///
/// # Original (untabled)
/// - Extent: `0x8015D640..0x8015D648` (8 bytes); ends at `b 0x800E1680`.
/// - observed: `lwz r3,-0x5640(r13)` / `b`.
///
/// # Returns
/// Whatever `0x800E1680` returns in `r3`.
///
/// # Confidence
/// high - two instructions.
pub unsafe fn sc_boot_initialize_state_load() -> u32 {
    let singleton = read_u32(crate::boot::entry::SDA1_BASE - 0x5640);
    platform::call1(0x800E_1680, singleton)
}

/// Tail-calls `0x801017D0` with two zero words.
///
/// # Original (untabled)
/// - Extent: `0x8015D710..0x8015D71C` (12 bytes); ends at `b 0x801017D0`.
/// - observed: `li r3,0` / `li r4,0` / `b`.
///
/// # Returns
/// Whatever `0x801017D0` returns in `r3`.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn sc_boot_execute_state_proc_end() -> u32 {
    platform::call2(0x8010_17D0, 0, 0)
}

/// Clears `+0x28C` of the `+0xF4` sub-object and sets its `+0x295` byte.
///
/// # Original (untabled)
/// - Extent: `0x8015D730..0x8015D74C` (28 bytes), ends at `bclr 20,0`.
/// - observed: `lwz r4,0xF4(r3)` / `li r5,0` / `li r0,1` / `stw r5,0x28C(r4)` /
///   `lwz r3,0xF4(r3)` (reload) / `stb r0,0x295(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - five stores/loads and no calls.
pub unsafe fn sc_boot_initialize_state_new_save_file_disp(this: usize) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let sub = obj8015cd90.unk_f4() as usize;
    Obj8015d730Sub::at(sub).set_unk_28c(0);
    let sub = obj8015cd90.unk_f4() as usize;
    Obj8015d730Sub::at(sub).set_unk_295(1);
}

/// When the `+0x297` byte of the `+0xF4` sub-object is clear, dispatches state
/// `0x803778C8` on the `+0x74` state machine.
///
/// # Original (untabled)
/// - Extent: `0x8015D750..0x8015D778` (40 bytes), ends at the `bcctr 20,0` tail
///   dispatch.
/// - observed: `lwz r4,0xF4(r3)` / `lbz r0,0x297(r4)` / `cmpi` / `bclr 4,2`
///   (return when the byte is non-zero) / `lwzu r12,0x74(r3)` /
///   `lis r4,0x8037` / `addi r4,r4,0x78C8` / `lwz r12,0x18(r12)` / `bcctr`.
///
/// # Arguments
/// - `param_5`: `r5` reaches the dispatch untouched.
///
/// # Returns
/// Nothing; the tail dispatch leaves the state object in `r3`.
///
/// # Confidence
/// medium-high - the guard, the state id and the slot are literal.
pub unsafe fn sc_boot_execute_state_new_save_file_disp(this: usize, param_5: u32) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let sub = obj8015cd90.unk_f4() as usize;
    let sub_view = Obj8015d730Sub::at(sub);
    if sub_view.unk_297() != 0 {
        return;
    }
    let state = obj8015cd90.unk_74() as usize;
    let state_view = Obj8015cd90State::at(state);
    platform::call3(
        state_view.unk_18() as usize,
        (this + 0x74) as u32,
        0x8037_78C8,
        param_5,
    );
}

/// Sets the `+0x105` byte.
///
/// # Original (untabled)
/// - Extent: `0x8015D7B0..0x8015D7BC` (12 bytes), ends at `bclr 20,0`.
/// - observed: `li r0,1` / `stb r0,0x105(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - two instructions.
pub unsafe fn sc_boot_initialize_state_button_input_wait(this: usize) {
    let obj8015cd90 = Obj8015cd90::at(this);
    obj8015cd90.set_unk_105(1);
}

/// Sets the `+0x296` byte of the `+0xF4` sub-object.
///
/// # Original (untabled)
/// - Extent: `0x8015D850..0x8015D860` (16 bytes), ends at `bclr 20,0`.
/// - observed: `lwz r3,0xF4(r3)` / `li r0,1` / `stb r0,0x296(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn sc_boot_initialize_state_window_exit_wait(this: usize) {
    let obj8015cd90 = Obj8015cd90::at(this);
    let sub = obj8015cd90.unk_f4() as usize;
    let sub_view = Obj8015d730Sub::at(sub);
    sub_view.set_unk_296(1);
}

/// Latches the `+0x78` word of the SDA1 object into the SDA1 block and sets its
/// `+0xB8F` byte.
///
/// # Original (untabled)
/// - Extent: `0x8015DAD0..0x8015DAEC` (28 bytes), ends at `bclr 20,0`.
/// - observed: `lwz r3,-0x56C8(r13)` / `li r0,1` / `lwz r4,-0x53A8(r13)` /
///   `lwz r3,0x78(r3)` / `stb r0,0xB8F(r4)` / `stw r3,0xB50(r4)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - two globals and two stores.
pub unsafe fn sc_boot_initialize_state_error_window_on_stage_wait() {
    let source = read_u32(crate::boot::entry::SDA1_BASE - 0x56C8) as usize;
    let source_view = Obj8015dad0Source::at(source);
    let block = read_u32(crate::boot::entry::SDA1_BASE - 0x53A8) as usize;
    let block_view = DWarningManager::at(block);
    let value = source_view.unk_78();
    block_view.set_unk_b8f(1);
    block_view.set_unk_b50(value);
}

/// Clears the word behind the pointer passed in `r4`.
///
/// # Original (untabled)
/// - Extent: `0x8015DCA0..0x8015DCAC` (12 bytes), ends at `bclr 20,0`.
/// - observed: `li r0,0` / `stw r0,0(r4)`; `r3` is never read.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - two instructions.
pub unsafe fn clear_word_8015dca0(_this: usize, out: usize) {
    write_u32(out, 0);
}

/// Forwards `(this->+0x08, this->+0x04)` to slot `+0x28` of the `+0x08`
/// object's vtable.
///
/// # Original (untabled)
/// - Extent: `0x8015DCB0..0x8015DCCC` (28 bytes), ends at `bcctr 20,0`.
/// - observed: `mr r4,r3` / `lwz r3,0x8(r3)` / `lwz r4,0x4(r4)` /
///   `lwz r12,0(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Returns
/// Whatever the virtual method returns in `r3`.
///
/// # Confidence
/// high - the fetch, the slot and the tail dispatch are literal.
pub unsafe fn call_obj8_vslot28_with_arg_8015dcb0(this: usize) -> u32 {
    let obj8015dcb0 = Obj8015dcb0::at(this);
    let object = obj8015dcb0.unk_8() as usize;
    let argument = obj8015dcb0.unk_4();
    let method = read_u32(read_u32(object) as usize + 0x28) as usize;
    platform::call2(method, object as u32, argument)
}

/// Slot `+0x2C` twin of [`call_obj8_vslot28_with_arg_8015dcb0`].
///
/// # Original (untabled)
/// - Extent: `0x8015DCD0..0x8015DCEC` (28 bytes), ends at `bcctr 20,0`.
/// - observed: same fetch as [`call_obj8_vslot28_with_arg_8015dcb0`] with `lwz r12,0x2C(r12)`.
///
/// # Returns
/// Whatever the virtual method returns in `r3`.
///
/// # Confidence
/// high - only the slot differs.
pub unsafe fn call_obj8_vslot2c_with_arg_8015dcd0(this: usize) -> u32 {
    let obj8015dcd0 = Obj8015dcd0::at(this);
    let object = obj8015dcd0.unk_8() as usize;
    let argument = obj8015dcd0.unk_4();
    let method = read_u32(read_u32(object) as usize + 0x2C) as usize;
    platform::call2(method, object as u32, argument)
}

/// Slot `+0x30` twin of [`call_obj8_vslot28_with_arg_8015dcb0`].
///
/// # Original (untabled)
/// - Extent: `0x8015DCF0..0x8015DD0C` (28 bytes), ends at `bcctr 20,0`.
/// - observed: same fetch as [`call_obj8_vslot28_with_arg_8015dcb0`] with `lwz r12,0x30(r12)`.
///
/// # Returns
/// Whatever the virtual method returns in `r3`.
///
/// # Confidence
/// high - only the slot differs.
pub unsafe fn call_obj8_vslot30_with_arg_8015dcf0(this: usize) -> u32 {
    let obj8015dcf0 = Obj8015dcf0::at(this);
    let object = obj8015dcf0.unk_8() as usize;
    let argument = obj8015dcf0.unk_4();
    let method = read_u32(read_u32(object) as usize + 0x30) as usize;
    platform::call2(method, object as u32, argument)
}

/// Constant leaf: returns `1`.
///
/// # Original (untabled)
/// - Extent: `0x8015FFE0..0x8015FFE8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_1_8015ffe0() -> u32 {
    1
}

/// Constant leaf: returns `1`.
///
/// # Original (untabled)
/// - Extent: `0x8015FFF0..0x8015FFF8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_1_8015fff0() -> u32 {
    1
}

/// Constant leaf: returns `1`.
///
/// # Original (untabled)
/// - Extent: `0x80160010..0x80160018` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_1_80160010() -> u32 {
    1
}

/// Constant leaf: returns `1`.
///
/// # Original (untabled)
/// - Extent: `0x80160050..0x80160058` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,1`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_1_80160050() -> u32 {
    1
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x80160070..0x80160078` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_80160070() -> u32 {
    0
}

/// Constant leaf: returns `2`.
///
/// # Original (untabled)
/// - Extent: `0x801663A0..0x801663A8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,2`.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_2_801663a0() -> u32 {
    2
}

/// Constant leaf: returns `2`.
///
/// # Original (untabled)
/// - Extent: `0x80166410..0x80166418` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,2`.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_2_80166410() -> u32 {
    2
}

/// Constant leaf: returns `3`.
///
/// # Original (untabled)
/// - Extent: `0x80166F80..0x80166F88` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,3`.
///
/// # Returns
/// `3`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_3_80166f80() -> u32 {
    3
}

/// Constant leaf: returns `3`.
///
/// # Original (untabled)
/// - Extent: `0x80166FF0..0x80166FF8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,3`.
///
/// # Returns
/// `3`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_3_80166ff0() -> u32 {
    3
}

/// Constant leaf: returns `4`.
///
/// # Original (untabled)
/// - Extent: `0x80167BC0..0x80167BC8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,4`.
///
/// # Returns
/// `4`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_4_80167bc0() -> u32 {
    4
}

/// Constant leaf: returns `4`.
///
/// # Original (untabled)
/// - Extent: `0x80167C30..0x80167C38` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,4`.
///
/// # Returns
/// `4`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_4_80167c30() -> u32 {
    4
}

/// Adapter that injects the `sdata2` constant at `SDA2 - 0x53B8` as `f1` and
/// tail-jumps to `0x80169F80`, leaving `r3`/`r4` as received.
///
/// # Original (untabled)
/// - Extent: `0x80169F30..0x80169F38` (8 bytes); ends at `b 0x80169F80`.
/// - observed: `lfs f1,-0x53B8(r2)` / `b 0x80169F80`; the target immediately
///   does `fmr f31,f1`, so the float is a real argument.
///
/// # Arguments
/// - `this`: `r3` pass-through (the target stores it but does not use it).
/// - `object`: `r4` pass-through (the target's dispatch receiver).
///
/// # Returns
/// The target's `r3`.
///
/// # Confidence
/// medium-high - the constant load and the tail branch are literal; the target's
/// argument shape is read from its prologue.
pub unsafe fn set_anim_with_default_rate_80169f30(this: usize, object: usize) -> u32 {
    let value = read_f32(crate::boot::entry::SDA2_BASE - 0x53B8);
    let target = crate::platform::guest_fn!(0x8016_9F80, fn(f32, usize, usize) -> u32);
    target(value, this, object)
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A460..0x8016A468` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a460() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A530..0x8016A538` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a530() -> u32 {
    0
}

/// Fills a four-word descriptor: the `sdata2` address `SDA2 - 0x53B0`, the
/// `+0x10` word of `this`, the caller's third word, and zero.
///
/// # Original (untabled)
/// - Extent: `0x8016A540..0x8016A560` (32 bytes), ends at `bclr 20,0`.
/// - observed: `addi r0,r2,-0x53B0` / `stw r0,0(r4)` / `li r0,0` /
///   `lwz r3,0x10(r3)` / `stw r3,4(r4)` / `stw r5,8(r4)` / `stw r0,0xC(r4)`.
///
/// # Arguments
/// - `this`: object whose `+0x10` word is copied.
/// - `out`: descriptor to fill.
/// - `value`: third descriptor word (from `r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - four stores, one load, one address.
pub unsafe fn fill_out_record_8016a540(this: usize, out: usize, value: u32) {
    let out_view = Obj8016a540Out::at(out);
    let obj8016a540 = Obj8016a540::at(this);
    out_view.set_unk_0((crate::boot::entry::SDA2_BASE - 0x53B0) as u32);
    out_view.set_unk_4(obj8016a540.unk_10());
    out_view.set_unk_8(value);
    out_view.set_unk_c(0);
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A560..0x8016A568` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a560() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A590..0x8016A598` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a590() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A5A0..0x8016A5A8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a5a0() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A5B0..0x8016A5B8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a5b0() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016A5C0..0x8016A5C8` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016a5c0() -> u32 {
    0
}

/// Mode switch: `0` clears `+0x04` and stores `0xFF` at `+0x13`, `1` stores `1`
/// and `0` there, and any other value is ignored.
///
/// # Original (untabled)
/// - Extent: `0x8016AC40..0x8016AC78` (56 bytes), ends at the second `bclr 20,0`.
/// - observed: `cmpi r4,0` / `bc 4,2` to the second arm, `stw r4=0,0x4(r3)` /
///   `stb r0=0xFF,0x13(r3)`; the second arm re-tests `r4 == 1` with `bclr 4,2`
///   and stores `1` / `0`.
///
/// # Arguments
/// - `this`: object with the mode word at `+0x04` and the byte at `+0x13`.
/// - `mode`: only `0` and `1` are acted on.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both arms are literal.
pub unsafe fn set_mode_flags_8016ac40(this: usize, mode: u32) {
    let obj8016ac40 = Obj8016ac40::at(this);
    if mode != 0 {
        if mode != 1 {
            return;
        }
        obj8016ac40.set_unk_4(1);
        obj8016ac40.set_unk_13(0);
        return;
    }
    obj8016ac40.set_unk_4(0);
    obj8016ac40.set_unk_13(0xFF);
}

/// Tail-calls `0x8016B190` on the SDA1 singleton; `r4..r7` pass through.
///
/// # Original (untabled)
/// - Extent: `0x8016B210..0x8016B218` (8 bytes); ends at `b 0x8016B190`.
/// - observed: `lwz r3,-0x5254(r13)` / `b`.
///
/// # Returns
/// Whatever `0x8016B190` returns in `r3`.
///
/// # Confidence
/// high - two instructions; the remaining argument words are the caller's.
pub unsafe fn forward_to_8016b190_8016b210() -> u32 {
    let singleton = read_u32(crate::boot::entry::SDA1_BASE - 0x5254);
    platform::call1(0x8016_B190, singleton)
}

/// Null-guarded tail call into `0x802B8F70`.
///
/// # Original (untabled)
/// - Extent: `0x8016C110..0x8016C124` (20 bytes), ends at `b 0x802B8F70`.
/// - observed: `lwz r3,0x10(r3)` / `cmpi r3,0` / `bclr 12,2` (return when null) /
///   `li r4,0` / `b`.
///
/// # Returns
/// `0` when the `+0x10` field is null, else the callee's `r3`.
///
/// # Confidence
/// high - the guard and the tail branch are literal.
pub unsafe fn free_owned_object_8016c110(this: usize) -> u32 {
    let obj8016c110 = Obj8016c110::at(this);
    let object = obj8016c110.unk_10();
    if object == 0 {
        return 0;
    }
    platform::call2(0x802B_8F70, object, 0)
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016D630..0x8016D638` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016d630() -> u32 {
    0
}

/// Constant leaf: returns `0`.
///
/// # Original (untabled)
/// - Extent: `0x8016D810..0x8016D818` (8 bytes), ends at `bclr 20,0`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one instruction.
pub unsafe fn return_0_8016d810() -> u32 {
    0
}

/// Four-way fade driver: advances the `+0x0C` value by the `+0x10` delta, with
/// the `+0x04` ceiling and `+0x08` floor, while the `+0x14` state word is `1`.
///
/// # Original (untabled)
/// - Extent: `0x80171420..0x8017156C` (332 bytes), ends at the last `bclr 20,0`;
///   the four case blocks are laid out after the dispatch chain.
/// - observed: `lwz r0,0x14(r3)` / `cmpi r0,1` / `bclr 4,2`; then a compare chain
///   on `+0x18` branching to `0x80171454` / `0x80171490` / `0x801714C0` /
///   `0x801714F4` and returning for any other value. Cases 0 and 3-first arm use
///   `fsubs` on `[0x802F5A50]` (= `1.0f`) as a stop offset and set `+0x14 = 0`;
///   case 1 and 3-second arm subtract `+0x10` and clamp on the `+0x08` floor;
///   case 2 adds `+0x10`, and on overshoot stores `value - (ceiling - floor)`;
///   the `+0x1C` byte selects which arm of case 3 runs and is set/cleared there.
/// - `fcmpo` + `cror` + `bclr 4,2` pairs return without a store on the
///   unordered/not-reached side, which `>=`/`<=` reproduce.
///
/// # Arguments
/// - `this`: fade record: `+0x04` ceiling, `+0x08` floor, `+0x0C` current,
///   `+0x10` delta, `+0x14` active state, `+0x18` mode, `+0x1C` phase byte.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium-high - all offsets, the four case ids, the `1.0f` constant and the
/// clamps are literal; the meaning of the two extrapolated fields is inferred.
pub unsafe fn advance_ramp_by_mode_80171420(this: usize) {
    let obj80171420 = Obj80171420::at(this);
    if obj80171420.unk_14() != 1 {
        return;
    }
    match obj80171420.unk_18() {
        0 => {
            let limit = platform::fsubs(obj80171420.unk_4() as f64, read_f32(0x802F_5A50) as f64);
            let value = platform::fadds(obj80171420.unk_c() as f64, obj80171420.unk_10() as f64);
            obj80171420.set_unk_c(value);
            if value >= limit {
                obj80171420.set_unk_c(limit);
                obj80171420.set_unk_14(0);
            }
        }
        1 => {
            let floor = obj80171420.unk_8();
            let value = platform::fsubs(obj80171420.unk_c() as f64, obj80171420.unk_10() as f64);
            obj80171420.set_unk_c(value);
            if value <= floor {
                obj80171420.set_unk_c(floor);
                obj80171420.set_unk_14(0);
            }
        }
        2 => {
            let ceiling = obj80171420.unk_4();
            let value = platform::fadds(obj80171420.unk_c() as f64, obj80171420.unk_10() as f64);
            obj80171420.set_unk_c(value);
            if value >= ceiling {
                let overshoot = platform::fsubs(ceiling as f64, obj80171420.unk_8() as f64);
                obj80171420.set_unk_c(platform::fsubs(value as f64, overshoot as f64));
            }
        }
        3 => {
            if obj80171420.unk_1c() == 0 {
                let limit =
                    platform::fsubs(obj80171420.unk_4() as f64, read_f32(0x802F_5A50) as f64);
                let value =
                    platform::fadds(obj80171420.unk_c() as f64, obj80171420.unk_10() as f64);
                obj80171420.set_unk_c(value);
                if value >= limit {
                    obj80171420.set_unk_c(limit);
                    obj80171420.set_unk_1c(1);
                }
            } else {
                let floor = obj80171420.unk_8();
                let value =
                    platform::fsubs(obj80171420.unk_c() as f64, obj80171420.unk_10() as f64);
                obj80171420.set_unk_c(value);
                if value <= floor {
                    obj80171420.set_unk_c(floor);
                    obj80171420.set_unk_1c(0);
                }
            }
        }
        _ => {}
    }
}

/// Returns the static address `0x80378010`.
///
/// # Original (untabled)
/// - Extent: `0x80172670..0x8017267C` (12 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8038` / `addi r3,r3,-0x7FF0`.
///
/// # Returns
/// `0x80378010`.
///
/// # Confidence
/// high - two address instructions.
pub unsafe fn return_data_80378010_80172670() -> u32 {
    0x8037_8010
}

/// Argument-shuffling thunk: calls `0x8017E0C0` with `(this + 4, this + 0x30,
/// r4, r5, r6)`.
///
/// # Original (untabled)
/// - Extent: `0x8017E2F0..0x8017E310` (32 bytes); ends at `b 0x8017E0C0`.
/// - observed: `mr r8,r4` / `mr r0,r5` / `mr r7,r6` / `addi r4,r3,0x30` /
///   `mr r5,r8` / `mr r6,r0` / `addi r3,r3,4` / `b`.
///
/// # Arguments
/// - `this`: base object; both sub-objects are handed over as pointers.
/// - `a`, `b`, `c`: the caller's third, fourth and fifth words, moved into
///   `r5`/`r6`/`r7`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - every move is explicit and the tail branch is the last word.
pub unsafe fn forward_find_resource_to_members_8017e2f0(this: usize, a: u32, b: u32, c: u32) -> u32 {
    platform::call5(
        0x8017_E0C0,
        (this + 4) as u32,
        (this + 0x30) as u32,
        a,
        b,
        c,
    )
}

/// Returns the static address `0x80377FD8`.
///
/// # Original (untabled)
/// - Extent: `0x8017E4D0..0x8017E4DC` (12 bytes), ends at `bclr 20,0`.
/// - observed: `lis r3,0x8037` / `addi r3,r3,0x7FD8`.
///
/// # Returns
/// `0x80377FD8`.
///
/// # Confidence
/// high - two address instructions.
pub unsafe fn return_data_80377fd8_8017e4d0() -> u32 {
    0x8037_7FD8
}

/// Null-guarded dispatch through slot `+0x44` with `r5 = 1`.
///
/// # Original (untabled)
/// - Extent: `0x8017FF10..0x8017FF30` (32 bytes), ends at `bcctr 20,0`.
/// - observed: `lwz r3,0x10(r3)` / `cmpi r3,0` / `bclr 12,2` (return when null) /
///   `lwz r12,0(r3)` / `li r5,1` / `lwz r12,0x44(r12)` / `bcctr`.
///
/// # Arguments
/// - `arg4`: `r4` reaches the dispatch untouched.
///
/// # Returns
/// `0` when the field is null, else the virtual method's `r3`.
///
/// # Confidence
/// high - the guard, the slot and the constant are literal.
pub unsafe fn call_object_vslot44_8017ff10(this: usize, arg4: u32) -> u32 {
    let obj8017ff10 = Obj8017ff10::at(this);
    let object = obj8017ff10.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let method = read_u32(read_u32(object) as usize + 0x44) as usize;
    platform::call3(method, object as u32, arg4, 1)
}

/// Null-guarded dispatch through slot `+0x48` with `r5 = 1`.
///
/// # Original (untabled)
/// - Extent: `0x8017FF40..0x8017FF60` (32 bytes), ends at `bcctr 20,0`.
/// - observed: same shape as [`call_object_vslot44_8017ff10`] with `lwz r12,0x48(r12)`.
///
/// # Arguments
/// - `arg4`: `r4` reaches the dispatch untouched.
///
/// # Returns
/// `0` when the field is null, else the virtual method's `r3`.
///
/// # Confidence
/// high - only the slot differs from [`call_object_vslot44_8017ff10`].
pub unsafe fn call_object_vslot48_8017ff40(this: usize, arg4: u32) -> u32 {
    let obj8017ff10 = Obj8017ff10::at(this);
    let object = obj8017ff10.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let method = read_u32(read_u32(object) as usize + 0x48) as usize;
    platform::call3(method, object as u32, arg4, 1)
}

/// Unguarded dispatch through slot `+0x18` with `r4 = 0`.
///
/// # Original (untabled)
/// - Extent: `0x8017FF70..0x8017FF84` (20 bytes), ends at `bcctr 20,0`.
/// - observed: `lwz r12,0(r3)` / `li r4,0` / `lwz r12,0x18(r12)` / `bcctr`.
///
/// # Returns
/// The virtual method's `r3`.
///
/// # Confidence
/// high - four instructions.
pub unsafe fn call_virtual_slot_18_8017ff70(this: usize) -> u32 {
    let method = read_u32(read_u32(this) as usize + 0x18) as usize;
    platform::call2(method, this as u32, 0)
}

/// Null-guarded dispatch through slot `+0x58` with `r6 = 1`.
///
/// # Original (untabled)
/// - Extent: `0x8017FF90..0x8017FFB0` (32 bytes), ends at `bcctr 20,0`.
/// - observed: `lwz r3,0x10(r3)` / `cmpi r3,0` / `bclr 12,2` /
///   `lwz r12,0(r3)` / `li r6,1` / `lwz r12,0x58(r12)` / `bcctr`.
///
/// # Arguments
/// - `arg4`, `arg5`: `r4`/`r5` reach the dispatch untouched.
///
/// # Returns
/// `0` when the field is null, else the virtual method's `r3`.
///
/// # Confidence
/// high - the guard, the slot and the constant are literal.
pub unsafe fn call_object_vslot58_8017ff90(this: usize, arg4: u32, arg5: u32) -> u32 {
    let obj8017ff10 = Obj8017ff10::at(this);
    let object = obj8017ff10.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let method = read_u32(read_u32(object) as usize + 0x58) as usize;
    platform::call4(method, object as u32, arg4, arg5, 1)
}

/// Null-guarded dispatch through slot `+0x10`.
///
/// # Original (untabled)
/// - Extent: `0x8017FFC0..0x8017FFDC` (28 bytes), ends at `bcctr 20,0`.
/// - observed: `lwz r3,0x10(r3)` / `cmpi r3,0` / `bclr 12,2` /
///   `lwz r12,0(r3)` / `lwz r12,0x10(r12)` / `bcctr`.
///
/// # Returns
/// `0` when the field is null, else the virtual method's `r3`; the remaining
/// argument words are the caller's.
///
/// # Confidence
/// high - the guard and the slot are literal.
pub unsafe fn call_object_vslot10_8017ffc0(this: usize) -> u32 {
    let obj8017ff10 = Obj8017ff10::at(this);
    let object = obj8017ff10.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let method = read_u32(read_u32(object) as usize + 0x10) as usize;
    platform::call1(method, object as u32)
}

/// Null-guarded dispatch through slot `+0x14`.
///
/// # Original (untabled)
/// - Extent: `0x8017FFE0..0x8017FFFC` (28 bytes), ends at `bcctr 20,0`.
/// - observed: same shape as [`call_object_vslot10_8017ffc0`] with `lwz r12,0x14(r12)`.
///
/// # Returns
/// `0` when the field is null, else the virtual method's `r3`.
///
/// # Confidence
/// high - only the slot differs.
pub unsafe fn call_object_vslot14_8017ffe0(this: usize) -> u32 {
    let obj8017ff10 = Obj8017ff10::at(this);
    let object = obj8017ff10.unk_10() as usize;
    if object == 0 {
        return 0;
    }
    let method = read_u32(read_u32(object) as usize + 0x14) as usize;
    platform::call1(method, object as u32)
}

/// Sets the flag byte at `this + 0x451` to `1`.
///
/// # Original (untabled)
/// - Address: `0x80158EA0`; extent 12 bytes; no `functions.tsv` row.
/// - Terminator: `bclr 20,0` at `0x80158EA8`; one zero word at `0x80158EAC`.
/// - Data-word site: `0x80327858`, the pointer of the `0`/`-1`/pointer triplet
///   at `0x80327850`.
/// - Observed: `li r0,1` / `stb r0,0x451(r3)` / `bclr 20,0`.
///
/// # Arguments
/// * `this` - object with a writable byte at `+0x451`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal constant, offset and store width.
pub unsafe fn game_display_finalize_state_proc_main_game(this: usize) {
    let obj80158e10 = Obj80158e10::at(this);
    obj80158e10.set_unk_451(1);
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159E30`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x80159E3C`.
/// - Data-word site: `0x80327754`, slot 3 of the table at `0x80327748`; the
///   duplicate table at `0x80327778` holds the same value at `0x80327784`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot14_80159e30(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159E40`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x80159E4C`.
/// - Data-word site: `0x8032775C`, slot 5 of the table at `0x80327748`; the
///   duplicate table at `0x80327778` holds the same value at `0x8032778C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot1c_80159e40(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159E50`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x80159E5C`.
/// - Data-word site: `0x80327760`, slot 6 of the table at `0x80327748`; the
///   duplicate table at `0x80327778` holds the same value at `0x80327790`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot20_80159e50(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159E60`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x80159E6C`.
/// - Data-word site: `0x80327764`, slot 7 of the table at `0x80327748`; the
///   duplicate table at `0x80327778` holds the same value at `0x80327794`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot24_80159e60(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x80159E70`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x80159E7C`.
/// - Data-word site: `0x8032776C`, slot 9 of the table at `0x80327748`; the
///   duplicate table at `0x80327778` holds the same value at `0x8032779C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot2c_80159e70(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015A880`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8015A88C`.
/// - Data-word site: `0x80327D90`, slot 2 of the table at `0x80327D88`; the
///   duplicate table at `0x80327DB8` holds the same value at `0x80327DC0`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot10_8015a880(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Clears the word at `out`.
///
/// # Original (untabled)
/// - Address: `0x8015B1B0`; extent 12 bytes; no `functions.tsv` row.
/// - Terminator: `bclr 20,0` at `0x8015B1B8`; one zero word at `0x8015B1BC`.
/// - Data-word site: `0x80327DF0`, immediately after `0x8015B150` at
///   `0x80327DEC`; `0x80327DF4` is zero.
/// - Observed: `li r0,0` / `stw r0,0x0(r4)` / `bclr 20,0`; `r3` is not read.
///
/// # Arguments
/// * `_this` - unused receiver (`r3`).
/// * `out` - word to clear (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal constant, offset and store width.
pub unsafe fn clear_word_8015b1b0(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B230`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8015B23C`.
/// - Data-word site: `0x80327D94`, slot 3 of the table at `0x80327D88`; the
///   duplicate table at `0x80327DB8` holds the same value at `0x80327DC4`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot14_8015b230(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B240`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8015B24C`.
/// - Data-word site: `0x80327D9C`, slot 5 of the table at `0x80327D88`; the
///   duplicate table at `0x80327DB8` holds the same value at `0x80327DCC`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot1c_8015b240(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B250`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8015B25C`.
/// - Data-word site: `0x80327DA0`, slot 6 of the table at `0x80327D88`; the
///   duplicate table at `0x80327DB8` holds the same value at `0x80327DD0`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot20_8015b250(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B260`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015B26C`; no `functions.tsv` row.
/// - Data word: `0x80327DA4` (slot 2 of the five-entry run at `0x80327D9C`:
///   `0x8015B240, 0x8015B250, 0x8015B260, 0x8015B270, 0x8015B280`), and
///   `0x80327DD4` (slot 1 of the four-entry copy at `0x80327DD0`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `lwzu` leaves `r3 = this + 0x18`, so the callee's receiver
///   is the embedded member and the other argument registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot24_8015b260(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B270`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015B27C`; no `functions.tsv` row.
/// - Data word: `0x80327DA8` (slot 3 of the run at `0x80327D9C`), and
///   `0x80327DD8` (slot 2 of the copy at `0x80327DD0`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18` and the other argument
///   registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot28_8015b270(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015B280`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015B28C`; no `functions.tsv` row.
/// - Data word: `0x80327DAC` (slot 4 of the run at `0x80327D9C`), and
///   `0x80327DDC` (slot 3 of the copy at `0x80327DD0`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `0x8015B290` (the `+0x24` descriptor forwarder) follows the
///   terminator, and `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot2c_8015b280(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DC20`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015DC2C`; no `functions.tsv` row.
/// - Data word: `0x803281E4` (offset `+0x14` of the run at `0x803281D0`);
///   the sibling run at `0x80328200` repeats the value at `0x80328214`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18` and the other argument
///   registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot14_8015dc20(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DC30`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015DC3C`; no `functions.tsv` row.
/// - Data word: `0x803281FC` (offset `+0x2C` of the run at `0x803281D0`);
///   the sibling run at `0x80328200` repeats the value at `0x8032822C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `0x8015DC40` (the `+0x0C`-test link body) follows the
///   terminator, and `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot2c_8015dc30(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DD20`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015DD2C`; no `functions.tsv` row.
/// - Data word: `0x803281F0` (offset `+0x20` of the run at `0x803281D0`);
///   the sibling run at `0x80328200` repeats the value at `0x80328220`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18` and the other argument
///   registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot20_8015dd20(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8015DD30`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8015DD3C`; no `functions.tsv` row.
/// - Data word: `0x803281F4` (offset `+0x24` of the run at `0x803281D0`);
///   the sibling run at `0x80328200` repeats the value at `0x80328224`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18` and the other argument
///   registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot24_8015dd30(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Returns constant `0`.
///
/// # Original (untabled)
/// - Address: `0x8015F910`, extent 8 bytes, ending at the `blr` at
///   `0x8015F914`; no `functions.tsv` row.
/// - Data word: `0x80328A34` (slot 1 of the four-entry accessor run at
///   `0x80328A30`: `0x8015F8D0, 0x8015F910, 0x8015F920, 0x8015F930`, then two
///   zero words).
/// - Observed: `li r3,0` / `blr`; the preceding `bclr 20,0` at `0x8015F900`
///   and the zero words at `0x8015F904`/`0x8015F908`/`0x8015F90C` separate it
///   from the previous body.
///
/// # Returns
/// `0` in `r3`.
///
/// # Confidence
/// high - the two words are the whole body.
pub unsafe fn return_0_8015f910() -> u32 {
    0
}


/// Returns constant `1`.
///
/// # Original (untabled)
/// - Address: `0x80160000`, extent 8 bytes, ending at the `blr` at
///   `0x80160004`; no `functions.tsv` row.
/// - Data word: `0x80328B44` (slot 1 of the table at `0x80328B40`, whose slot
///   0 is `0x8015FFF0`; the table ends where `0x0000000A` starts at
///   `0x80328B48`).
/// - Observed: `li r3,1` / `blr`; the preceding `0x8015FFF0` slot points at
///   the identical `li r3,1`/`blr` twin.
///
/// # Returns
/// `1` in `r3`.
///
/// # Confidence
/// high - the two words are the whole body.
pub unsafe fn return_1_80160000() -> u32 {
    1
}

/// Returns the small-data address `r13 - 0x6244` (`0x8042943C`), the ASCII
/// string `Base`.
///
/// # Original (untabled)
/// - Address: `0x80160AC0`, extent 8 bytes, ending at the `blr` at
///   `0x80160AC4`; no `functions.tsv` row.
/// - Data word: `0x80328B2C` (slot 1 of the pointer run at `0x80328B28`:
///   `0x80160070, 0x80160AC0, 0x80160060, 0x8015FFE0, ...`, ending before
///   `0x0000000A` at `0x80328B48`).
/// - Observed: `addi r3,r13,-0x6244` / `blr`; three zero words precede at
///   `0x80160AB4..0x80160ABC`, and the bytes at `0x8042943C` are `Base\0`.
///
/// # Returns
/// `(SDA_BASE - 0x6244) as u32` in `r3`.
///
/// # Confidence
/// high - the addend is literal and `r13` is `0x8042F680`.
pub unsafe fn get_base_string_addr_80160ac0() -> u32 {
    (crate::engine::globals::SDA_BASE - 0x6244) as u32
}
