//! Staging lane `0x800C0000..0x80100000`.
//!
//! The Phase 1.5 brief's range table jumps from `r80080_800c0` (ending at
//! `0x800C0000`) to `r80100_80140` (starting at `0x80100000`), so this module
//! closes the gap. Like its neighbours it is an address partition, not a
//! subsystem: it holds untabled `main.dol` bodies that are reached only from
//! data words, have no `functions.tsv` row and therefore never get a ledger
//! row. Each carries a full `# Original (untabled)` block.
//!
//! Slice `work/phase15/slices/s09.tsv` covers 28 such starts
//! (`0x800D8020..0x800E68B0`). Lane P9 wrote the verified bodies below; the
//! skipped starts are either byte-identical siblings of a body staged here or
//! float-heavy vector/collision walks, and are listed in
//! `work/phase15/lane-P9.md`. Lane P30 appended the `l07` leaf slice
//! (`0x800DCDC0..0x800F2610`): 25 four-byte `blr` leaves, each reached only
//! from a pointer table, with no arguments or ledger row
//! (`work/phase15/lane-P30.md`). Bodies call their callees at the original
//! addresses, so no signature can drift.
//!
//! Slice `work/phase15/slices/band-c10.tsv` adds the remaining standard-prologue
//! starts in the same band. Lane P23 wrote the bodies after the P9 block; every
//! start was checked against `main.elf` (the four bytes before it are zero and
//! the first word is `stwu r1`), and the addresses already staged by P9 or by
//! the neighbouring `r80080_800c0` lane are not repeated here.
//!
//! Lane P75 appended twelve unreferenced starts from
//! `work/phase15/v2/v05.tsv` (`0x800C5080..0x800D8960`): standard-prologue
//! bodies and one empty leaf, each reached by no data word. The skipped starts
//! are interior labels or jump-table arms immediately after a branch, or
//! larger state machines that could not be settled safely; they are listed in
//! `work/phase15/lane-P75.md`.
//!
//! Slice `work/phase15/v2/v06.tsv` adds 28 unreferenced `.text` starts
//! (`0x800D8D30..0x800EB5BC`). Lane P76 wrote the 15 verified bodies after the
//! P23 block: seven prologue bodies and eight four-byte `blr` leaves. The
//! skipped starts are large float/vector walks and jump-table init loops,
//! listed with reasons in `work/phase15/lane-P76.md`.
//!
//! Slice `work/phase15/v2/v07.tsv` adds 28 more unreferenced `.text` starts
//! (`0x800EBBE0..0x800F69F0`). Lane P77 wrote the 15 verified prologue bodies
//! after the P76 block; the two `blr` entries are an interior loop exit and a
//! leaf skipped by a branch, and the other eleven are large float/jump-table
//! walks. They are listed with reasons in `work/phase15/lane-P77.md`.
//!
//! Slice `work/phase15/w2/w01.tsv` is the refreshed remaining data-referenced
//! standard-prologue starts. Lane P97 appended the nine starts in this band
//! (`0x800D1F80..0x800E33C0`); the same slice's other starts had already been
//! staged by P9/P23, or remain the very large float/jump-table walks listed
//! with reasons in `work/phase15/lane-P97.md`.
//!
//! Slice `work/phase15/x2/x04.tsv` adds 28 more unreferenced `.text` starts
//! (`0x800EBBE0..0x8010096C`); it is the refreshed leftover set of `v07`
//! (lane P77) plus later starts. Lane P105 appended ten verified prologue
//! bodies (`0x800EEE90..0x800FC5C0`); three entries were already staged by
//! earlier lanes, and the rest are interior returns or large float/jump-table
//! walks listed with reasons in `work/phase15/lane-P105.md`.
//!
//! Slice `work/phase15/x2/x03.tsv` adds 28 unreferenced `.text` starts
//! (`0x800C18A0..0x800EAB20`). Lane P104 wrote ten verified bodies here: six
//! empty `blr` leaves and four integer/constructor prologues. Five entries were
//! already staged by earlier lanes; five `blr` entries are loop-tail or
//! conditional-skip return labels rather than new starts, and the remaining
//! large float/vector spline and jump-table prologues could not be settled
//! safely. All reasons are in `work/phase15/lane-P104.md`.

use crate::game::layouts::{Vec3};
use crate::game::layouts::{Dat802f2fa8, Dat802f3058, Dat802f3320, Dat80354e60, Obj800d1260Rows, Obj800d1dc0Table, Obj800d2060Thresholds, Obj800ebbe0QuadAt, Obj800ecae0Rb, Obj800ecae0Wm, Obj800ecae0Wm2, Obj800ecae0Wm3, Obj800ecae0Wm4, Obj800ee2b0ItemArray};
use crate::game::layouts::{Obj800c12d0Source, Obj800c3170V118At, Obj800c3170V120At, Obj800c3170V130At, Obj800c3170V138At, Obj800cae70, Obj800cb230Entry, Obj800cceb0V, Obj800cceb0VertsAt, Obj800d03a0Vector, Obj800d0a70Entry, Obj800d1dc0, Obj800d4ef0Front, Obj800d5070Source, Obj800d8960Entry, Obj800d9130Half, Obj800d9130Pair, Obj800d9420Destination, Obj800d9420Point, Obj800daf40Node, Obj800db4a0, Obj800db4a0Second, Obj800db9d0Node, Obj800dd160, Obj800dd170, Obj800dd180, Obj800dde70, Obj800dde80, Obj800dde90, Obj800de360, Obj800de370, Obj800de460, Obj800de470, Obj800e1690Node, Obj800e33c0, Obj800e3710Table, Obj800e4010Entry, Obj800e41c0, Obj800e4b60InfoAt, Obj800e9540, Obj800e9a80, Obj800eab20PosAt, Obj800eab20RotAt, Obj800eab20ScaleAt, Obj800ebbe0Pos, Obj800ebbe0Tbl, Obj800ecae0, Obj800ecae0Tbl, Obj800ee4d0P, Obj800f54d0Record, Obj800f6130A, Obj800f6130B, Obj800f6220, Obj800f6220B, Obj800f6410Vector, Obj800f65c0A, Obj800f65c0B, Obj800f69f0, Obj800f7560, Obj800f7560Vec08At, Obj800f8130, Obj800f9d30This, Obj800f9fc0, Obj800f9fc0Low, Obj800fb9e0, Obj800fb9e0P2, Obj800fc5c0, Obj800fd630Text, Obj800fe060, Obj800fe110, RecApplyFlagRecord};
use crate::game::layouts::{DCdFile, DLineMng, DPoleRope, DRide2Point, DStageTimer, DWmDemoActor, ExtentBox, FBase, Obj800c0010, Obj800c06c0, Obj800c12d0, Obj800c12f0, Obj800c1530, Obj800c1580, Obj800c3170, Obj800c55a0, Obj800c7330, Obj800c73a0, Obj800c8cc0, Obj800cb230, Obj800cb810, Obj800cc350, Obj800ccc40, Obj800cceb0, Obj800cfb9c, Obj800d0030, Obj800d0100, Obj800d03a0, Obj800d0a70, Obj800d0fe0, Obj800d0fe0Entry, Obj800d1190Manager, Obj800d1260Gate2, Obj800d1260Owner, Obj800d1260SlotObject, Obj800d1260Slots, Obj800d1260State, Obj800d16f0, Obj800d16f0Other, Obj800d16f0Owner, Obj800d1f80, Obj800d1f80Holder, Obj800d1f80Sub, Obj800d4ef0, Obj800d4ef0Holder, Obj800d5070, Obj800d5070Holder, Obj800d5070Params, Obj800d75a0, Obj800d75a0Record, Obj800d7650, Obj800d7880, Obj800d8960, Obj800d8d30, Obj800d9130, Obj800d9130Entry, Obj800d9130Manager, Obj800d9420, Obj800d9420Record, Obj800daf40, Obj800daf40Child, Obj800daf40Extra, Obj800db2f0, Obj800db2f0Config, Obj800db800, Obj800db9d0, Obj800db9d0Target, Obj800dc6c0, Obj800dca00, Obj800dcf90, Obj800dd000, Obj800de380, Obj800dece0, Obj800e0c20Image, Obj800e0c20Source, Obj800e1690, Obj800e1690Player, Obj800e33c0Fields, Obj800e3550, Obj800e3710, Obj800e4010, Obj800e4010Gate, Obj800e4b50, Obj800e4b60, Obj800e4b60Obj1, Obj800e4b60Obj2, Obj800e4b60Obj3, Obj800e5380, Obj800e5390, Obj800e53a0, Obj800e53b0, Obj800e53c0, Obj800e53e0, Obj800e53f0, Obj800e8130, Obj800e8370, Obj800e8370Node, Obj800e85a0, Obj800e85a0Node, Obj800e8770, Obj800e8770Node, Obj800e8d30, Obj800e98f0, Obj800e98f0Config, Obj800e98f0Node, Obj800eab20, Obj800ebbe0, Obj800ebbe0Slot, Obj800ebbe0Wm, Obj800ecae0Player, Obj800ede10Base, Obj800ee2b0, Obj800ee4d0, Obj800ef370, Obj800f0440, Obj800f1710, Obj800f2390, Obj800f2530, Obj800f2d40, Obj800f54d0, Obj800f54d0Element, Obj800f5850, Obj800f6130, Obj800f6410, Obj800f65c0, Obj800f6710, Obj800f7ad0, Obj800f7ad0Table, Obj800f7b40, Obj800f7ca0, Obj800f8130Actor, Obj800f8130Context, Obj800f8130Info, Obj800f8130Source, Obj800f8820, Obj800f9d30, Obj800fc5c0Manager, Obj800fcbb0, Obj800fd630, Obj800fd630Records, Obj800fdd60, Obj800ff230, Obj800ff230Holder, Obj800ff230Node, Obj800ff320, RecordCursor};
use crate::platform::{self, read_u16, read_u32, read_u8, write_f32, write_u8, write_u16, write_u32, read_f32, call0, call1, call2, call3, call4, call5, call6, call7};

/// Finds the `:` after a key, calls the object's virtual `+0x20` slot, then
/// compares the second field with the first.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D8020`; reached from the
///   data word at `0x80318BF4`.
/// - Address: `0x800D8020`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800D80A4`.
/// - Table: slot `5` of `0x80318BE0` (word at `0x80318BF4`), role unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`;
///   `bl 0x802E1C40(r31, 0x3A)` (first `:`) and, when it returns non-zero,
///   `r31 = result + 1`; then `lwz r12,0(r30)` / `lwz r12,0x20(r12)` /
///   `bcctrl` (virtual slot `0x20` on `r30`); `bl 0x802E1C40(r3, 0x3A)`;
///   `bl 0x802E1AB4(result + 1, r31)`; returns `1` when that byte compare is
///   zero, otherwise `0`.
///
/// # Arguments
/// - `this`: object (`r3`) whose virtual `+0x20` slot is called.
/// - `text`: first key string (`r4`), advanced past its first `:`.
///
/// # Returns
/// `1` when the field after the second `:` matches `text`, otherwise `0`.
///
/// # Side effects
/// One virtual call; no stores into `this`.
///
/// # Safety
/// `this` must expose a readable vtable with a callable `+0x20` slot; `text`
/// must point at a readable NUL-terminated string.
///
/// # Confidence
/// medium - every call, offset and branch is literal; that the two strings are
/// `:`-separated keys is inferred from the `0x3A` search and byte compare.
pub unsafe fn match_name_suffix_800d8020(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Restores a member's vtable, runs its `0x8016D4B0` destructor and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D8540`; reached from the
///   data word at `0x80318C28`.
/// - Address: `0x800D8540`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800D85C4`.
/// - Table: slot `0` of `0x80318C28` (word at `0x80318C28`), single-slot run.
/// - Observed: null gate on `r3`; `r30 = r4`, `r29 = r3`; `r31 = this + 0x14`;
///   `0x80329958` stored at `[r31]`; `bl 0x8016D4B0(r31)`; `bl
///   0x802D7B20(r31, 0)`; `deleting > 0` guards `bl 0x802B9280(this)`; the
///   epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the `+0x14` member and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object with a constructed `+0x14` member.
///
/// # Confidence
/// medium - the vtable word, member offset, both calls and the free guard are
/// literal; the member's type is inferred from the shared `0x8016D4B0` shape.
pub unsafe fn destroy_object_800d8540(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let member = this.wrapping_add(0x14);
        if member != 0 {
            write_u32(member as usize, 0x8032_9958);
            platform::call1(0x8016_D4B0, member);
            platform::call2(0x802D_7B20, member, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys one object through `0x800DAE00` and optionally frees it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DBC00`; reached from the
///   data word at `0x80318E30`.
/// - Address: `0x800DBC00`, extent 84 bytes, ending at the `bclr 20,0` at
///   `0x800DBC54`.
/// - Table: slot `0` of `0x80318E30` (word at `0x80318E30`); a four-slot run
///   whose other entries name neighbouring starts.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; `li r4,0` / `bl 0x800DAE00(this, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x800DAE00` destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800DAE00`.
///
/// # Confidence
/// high - the null gate, the `0` delete flag and the free guard are literal.
pub unsafe fn destroy_object_800dbc00(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x800D_AE00, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Releases two embedded children at `+0x74` and `+0x2C`, then optionally frees
/// the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DC090`; reached from the
///   data word at `0x80318E94`.
/// - Address: `0x800DC090`, extent 140 bytes, ending at the `bclr 20,0` at
///   `0x800DC11C`.
/// - Table: slot `0` of `0x80318E94` (word at `0x80318E94`), single-slot run.
/// - Observed: null gate on `r3`; `r31 = r4`, `r30 = r3`; `addic.` chain
///   `this + 0x5C` then `+ 0x18` (the dead zero tests are `addic.` on a valid
///   pointer) reaching `bl 0x8015F9F0(this + 0x74, 0)`; a second chain
///   `this + 0x8` then `+ 0xC` then `+ 0x18` reaching
///   `bl 0x8015F9F0(this + 0x2C, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F9F0` destructor on the `+0x74` and `+0x2C` children and may
/// free the object.
///
/// # Safety
/// A non-null `this` must be a live object whose two children were constructed.
///
/// # Confidence
/// medium - the two chains and both call targets are literal; the chain
/// arithmetic (`0x5C+0x18`, `0x8+0xC+0x18`) is followed through `addic.`.
pub unsafe fn destroy_object_800dc090(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F9F0, this.wrapping_add(0x74), 0);
        platform::call2(0x8015_F9F0, this.wrapping_add(0x2C), 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Releases the embedded child at `+0x18`, then optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DC190`; reached from the
///   data word at `0x80318ED0`.
/// - Address: `0x800DC190`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800DC1EC`.
/// - Table: slot `0` of `0x80318ED0` (word at `0x80318ED0`), ten-slot run.
/// - Observed: null gate on `r3`; `r31 = r4`, `r30 = r3`;
///   `addic. r3,r3,24` + `beq` skip; `li r4,0` / `bl 0x8015F9F0(this + 0x18,
///   0)`; `deleting > 0` (`bc 4,1`) guards `bl 0x802B9280(this)`; the epilogue
///   returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F9F0` destructor on the `+0x18` child and may free the
/// object.
///
/// # Safety
/// A non-null `this` must be a live object with a constructed `+0x18` child.
///
/// # Confidence
/// high - the `+0x18` bias, the `0` delete flag and the free guard are literal.
pub unsafe fn destroy_object_800dc190(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let child = this.wrapping_add(0x18);
        if child != 0 {
            platform::call2(0x8015_F9F0, child, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Claims the free slot at `+0x0C` when `other`'s virtual `+0x0C` test returns
/// zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DD000`; reached from the
///   data word at `0x80318FA4`.
/// - Address: `0x800DD000`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800DD05C`.
/// - Table: slot `1` of `0x80318FA0` (word at `0x80318FA4`), three-slot run.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; `r3 = r31`;
///   `lwz r12,0(r31)` / `lwz r12,0xC(r12)` / `bcctrl`; on a zero result
///   `stw r31,0xC(r30)` and return `this + 4`, otherwise return `0`.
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
/// high - the branch polarity, the `+0x0C` store and both returns are literal.
pub unsafe fn attach_child_800dd000(this: u32, other: u32) -> u32 {
    let t = this as usize;
    let t_view = Obj800dd000::at(t);
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        t_view.set_unk_c(other);
        this.wrapping_add(4)
    } else {
        0
    }
}

/// Shared deallocator wrapper: frees `this` when `deleting` is positive and
/// returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDA70`; reached from the
///   data word at `0x80319358`.
/// - Address: `0x800DDA70`, extent 60 bytes, ending at the `bclr 20,0` at
///   `0x800DDAAC`.
/// - Table: slot `0` of `0x80319358` (word at `0x80319358`), four-slot run.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r3`;
///   `deleting > 0` (`bc 4,1`) guards `bl 0x802B9280(this)`; the epilogue
///   returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free the object through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be an allocation accepted by `0x802B9280`.
///
/// # Confidence
/// high - the null gate and the positive-delete guard are literal.
pub unsafe fn free_object_800dda70(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Restores the vtable, destroys the `+0x40` and `+0x1C` members, and optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDBC0`; reached from the
///   data word at `0x803192D0`.
/// - Address: `0x800DDBC0`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x800DDC48`.
/// - Table: slot `0` of `0x803192D0` (word at `0x803192D0`), single-slot run.
/// - Observed: null gate on `r3`; `r31 = r4`, `r30 = r3`; `0x803292C8` stored
///   at `[this]`; `bl 0x8008F310(this + 0x40)`; `bl 0x8008F170(this + 0x40,
///   -1)`; `addic.` chain `this + 4` then `+ 0x18` reaching
///   `bl 0x8015F9F0(this + 0x1C, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Restores the vtable, releases the `+0x40` and `+0x1C` members and may free
/// the object.
///
/// # Safety
/// A non-null `this` must be a live object with constructed `+0x40`/`+0x1C`
/// members; `+0x40` must be accepted by `0x8008F310`/`0x8008F170`.
///
/// # Confidence
/// medium - the vtable word, member offsets and all four calls are literal; the
/// two `addic.` zero tests are dead on a valid pointer.
pub unsafe fn destroy_object_800ddbc0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8031_92C8);
        let member = this.wrapping_add(0x40);
        platform::call1(0x8008_F310, member);
        platform::call2(0x8008_F170, member, 0xFFFF_FFFF);
        let child = this.wrapping_add(0x1C);
        if child != 0 {
            platform::call2(0x8015_F9F0, child, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `0x8008F760` sound-manager initialiser and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4DB0`; reached from the
///   data word at `0x8031B080`.
/// - Address: `0x800E4DB0`, extent 32 bytes, ending at the `bclr 20,0` at
///   `0x800E4DD0`.
/// - Table: slot `0` of `0x8031B080` (word at `0x8031B080`), three-slot run;
///   slot `1` is `0x800E4DE0`, slot `2` is `0x800E4E10`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `bl 0x8008F760`; `li r3,1`; epilogue.
///   `0x8008F760` sets its own `r3..r6` and ignores the incoming argument
///   registers, so no arguments are forwarded.
///
/// # Arguments
/// None - the wrapper sets `1` as its result and passes the incoming registers
/// through untouched.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Initialises the sound manager through `0x8008F760`.
///
/// # Safety
/// Safe to call once the SDK heap is up; no guest pointer is dereferenced here.
///
/// # Confidence
/// high - the single call, the ignored incoming registers and the `1` return are
/// literal.
pub unsafe fn forward_to_d_dyl_init_async_800e4db0() -> u32 {
    platform::call0(0x8008_F760);
    1
}

/// Calls the `0x8008F7B0` sound-manager readiness check and returns it as a
/// boolean.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4DE0`; reached from the
///   data word at `0x8031B084`.
/// - Address: `0x800E4DE0`, extent 40 bytes, ending at the `bclr 20,0` at
///   `0x800E4E08`.
/// - Table: slot `1` of `0x8031B080` (word at `0x8031B084`), three-slot run.
/// - Observed: `stwu r1,-0x10`; `mflr`; `bl 0x8008F7B0`; `neg r0,r3` /
///   `or r0,r0,r3` / `rlwinm r3,r0,1,31,31` (that is `(r3 != 0) as u32`);
///   epilogue. `0x8008F7B0` reads only SDA, so the incoming `r3` is not used.
///
/// # Arguments
/// None - the callee ignores the incoming registers.
///
/// # Returns
/// `1` when `0x8008F7B0` returns non-zero, otherwise `0`.
///
/// # Side effects
/// One readiness query.
///
/// # Safety
/// The sound-manager state read by `0x8008F7B0` must be initialised.
///
/// # Confidence
/// high - the callee body ignores `r3`, and the `neg`/`or`/`rlwinm` idiom is
/// the literal boolean conversion.
pub unsafe fn is_dyl_async_init_done_800e4de0() -> u32 {
    // 0x8008F7B0 reads only SDA; the zero here never reaches a callee read.
    let ready = platform::call1(0x8008_F7B0, 0);
    if ready != 0 {
        1
    } else {
        0
    }
}

/// Runs the `0x8006C690` callback-table installer and reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4E10`; reached from the
///   data word at `0x8031B088`.
/// - Address: `0x800E4E10`, extent 32 bytes, ending at the `bclr 20,0` at
///   `0x800E4E30`.
/// - Table: slot `2` of `0x8031B080` (word at `0x8031B088`), three-slot run.
/// - Observed: `stwu r1,-0x10`; `mflr`; `bl 0x8006C690`; `li r3,1`; epilogue.
///   `0x8006C690` stores two literal handlers in SDA and ignores its arguments.
///
/// # Arguments
/// None - the wrapper sets `1` as its result.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Installs the two callbacks through `0x8006C690`.
///
/// # Safety
/// No guest pointer is dereferenced by this body; the callee only writes SDA.
///
/// # Confidence
/// high - the single call and the `1` return are literal.
pub unsafe fn forward_to_d_base_init_loader_800e4e10() -> u32 {
    platform::call0(0x8006_C690);
    1
}

/// Dispatches a kind selector to one of four `0x800E5xxx`/`0x800E6xxx`
/// handlers, or to `0x80229860` for every other value.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E6310`; reached from the
///   data word at `0x8031B1A0`.
/// - Address: `0x800E6310`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x800E6390`.
/// - Table: slot `1` of `0x8031B19C` (word at `0x8031B1A0`), three-slot run;
///   slot `2` is `0x800E68B0`.
/// - Observed: compare `r4` against `11`, `2`, `1`, `15` in that order; the
///   handler in each arm gets `r3 = this` and `r4 = r5` and returns `1`, `2`,
///   `0`, `0` respectively; every other value falls to `bl 0x80229860` with
///   the entry `r3`/`r4`/`r5` intact.
///
/// # Arguments
/// - `this`: object (`r3`) forwarded to the chosen handler.
/// - `kind`: selector (`r4`), one of `1`, `2`, `11`, `15`, or anything else.
/// - `arg`: handler argument (`r5`), moved into `r4` for the four handlers.
///
/// # Returns
/// `1` for kind `11`, `2` for kind `2`, `0` for kinds `1` and `15`, otherwise
/// the `0x80229860` result.
///
/// # Side effects
/// One handler call.
///
/// # Safety
/// `this` must be valid for the selected handler and for `0x80229860` on the
/// default path.
///
/// # Confidence
/// high - the comparison order, the `r4 = r5` moves, the four constants and the
/// default call are literal.
pub unsafe fn dispatch_message_tag_process_800e6310(this: u32, kind: u32, arg: u32) -> u32 {
    match kind {
        11 => {
            platform::call2(0x800E_5820, this, arg);
            1
        }
        2 => {
            platform::call2(0x800E_5AD0, this, arg);
            2
        }
        1 => {
            platform::call2(0x800E_5A70, this, arg);
            0
        }
        15 => {
            platform::call2(0x800E_6290, this, arg);
            0
        }
        _ => platform::call3(0x8022_9860, this, kind, arg),
    }
}

/// Dispatches a kind selector to one of four handlers, with the last argument
/// moved into the handler's `r4`/`r5`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E68B0`; reached from the
///   data word at `0x8031B1A4`.
/// - Address: `0x800E68B0`, extent 120 bytes, ending at the `bclr 20,0` at
///   `0x800E6928`.
/// - Table: slot `2` of `0x8031B19C` (word at `0x8031B1A4`), three-slot run.
/// - Observed: compare `r5` against `2`, `1`, `11`, `15` in that order;
///   kind `2` moves `r6` into `r5` and calls `0x800E6680(this, r4, r6)`, then
///   returns `2`; kind `1` moves `r6` into `r4` and calls `0x800E65E0(this,
///   r6)`, then returns `0`; kind `11` moves `r6` into `r5` and calls
///   `0x800E63A0(this, r4, r6)`, then returns `1`; kind `15` returns `0`
///   without a call; every other value falls to `bl 0x80229990` with all four
///   entry registers intact.
///
/// # Arguments
/// - `this`: object (`r3`) forwarded to the chosen handler.
/// - `arg4`: second argument (`r4`), forwarded to the `2`/`11` handlers.
/// - `kind`: selector (`r5`), one of `1`, `2`, `11`, `15`, or anything else.
/// - `arg6`: last argument (`r6`), moved into the handler's `r4`/`r5`.
///
/// # Returns
/// `2` for kind `2`, `1` for kind `11`, `0` for kinds `1` and `15`, otherwise
/// the `0x80229990` result.
///
/// # Side effects
/// One handler call for kinds `1`, `2`, `11` and for the default path.
///
/// # Safety
/// `this` and `arg4` must be valid for the selected handler; the default path
/// forwards all four words to `0x80229990`.
///
/// # Confidence
/// high - the selector order, the argument moves, the four constants and the
/// default call are literal; `0x800E65E0` reads only `r4`, so the unset `r5`
/// in the kind-`1` arm is harmless.
pub unsafe fn dispatch_message_tag_calc_rect_800e68b0(this: u32, arg4: u32, kind: u32, arg6: u32) -> u32 {
    match kind {
        2 => {
            platform::call3(0x800E_6680, this, arg4, arg6);
            2
        }
        1 => {
            platform::call2(0x800E_65E0, this, arg6);
            0
        }
        11 => {
            platform::call3(0x800E_63A0, this, arg4, arg6);
            1
        }
        15 => 0,
        _ => platform::call4(0x8022_9990, this, arg4, kind, arg6),
    }
}

/// Releases the embedded child at `+0x18`, then optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C1010`; reached from the
///   data word at `0x80316C50`.
/// - Address: `0x800C1010`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800C106C`.
/// - Table: slot `0` of `0x80316C50` (word at `0x80316C50`); the preceding two
///   words are zero and the following words are `0x800C7490`/`0x800C74A0`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; `addic. r3,r3,24` + `beq` skip; `li r4,0` / `bl
///   0x8015F9F0(this + 0x18, 0)`; `deleting > 0` (`bc 4,1`) guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F9F0` destructor on the `+0x18` child and may free the
/// object through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live object with a constructed `+0x18` child.
///
/// # Confidence
/// high - the null gate, the `+0x18` bias, the `0` delete flag and the free
/// guard are literal.
pub unsafe fn destroy_object_800c1010(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let child = this.wrapping_add(0x18);
        if child != 0 {
            platform::call2(0x8015_F9F0, child, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Claims the free slot at `+0x0C` when `other`'s virtual `+0x0C` test returns
/// zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7330`; reached from the
///   data word at `0x80316C84`.
/// - Address: `0x800C7330`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800C738C`.
/// - Table: slot `1` of `0x80316C80` (word at `0x80316C84`); slot `0` is
///   `0x800C1070` and slot `2` is `0x800C7390`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; `r3 = r31`;
///   `lwz r12,0(r31)` / `lwz r12,0xC(r12)` / `bcctrl`; on a zero result
///   `stw r31,0xC(r30)` and return `this + 4`, otherwise return `0`.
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
/// high - the branch polarity, the `+0x0C` store and both returns are literal.
pub unsafe fn attach_child_800c7330(this: u32, other: u32) -> u32 {
    let obj800c7330 = Obj800c7330::at(this as usize);
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        obj800c7330.set_unk_c(other);
        this.wrapping_add(4)
    } else {
        0
    }
}

/// Compares the `:`-separated tail of `text` with the object's `+0x20`
/// virtual string.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C88C0`; reached from the
///   data word at `0x80317420`.
/// - Address: `0x800C88C0`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800C8944`.
/// - Table: word at `0x80317420` in a callback pointer run; its neighbours are
///   `0x8015F8D0` before and `0x8015F920` after.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; search `0x3A`
///   in `r4` with `bl 0x802E1C40`, advancing `r31` past it when found; virtual
///   slot `+0x20` on `r30`; search `0x3A` in the result; `bl 0x802E1AB4` with
///   `r3 = result + 1`, `r4 = r31`; returns `1` when that byte compare is
///   zero, otherwise `0`.
///
/// # Arguments
/// - `this`: object (`r3`) whose virtual `+0x20` string is compared.
/// - `text`: first key string (`r4`), advanced past its first `:`.
///
/// # Returns
/// `1` when the field after the second `:` matches `text`, otherwise `0`.
///
/// # Side effects
/// One virtual call; no stores.
///
/// # Safety
/// `this` must expose a readable vtable with a callable `+0x20` slot; `text`
/// must point at a readable NUL-terminated string.
///
/// # Confidence
/// medium - every call, offset and branch is literal; that the two strings are
/// `:`-separated keys is inferred from the `0x3A` search and byte compare.
pub unsafe fn match_name_suffix_800c88c0(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let field = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, field, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Re-runs the `0x800CC390` channel initialiser, then publishes `+0x10` through
/// `0x8000EDF0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC350`; reached from the
///   data word at `0x80317744`.
/// - Address: `0x800CC350`, extent 56 bytes, ending at the `bclr 20,0` at
///   `0x800CC388`.
/// - Table: slot `1` of `0x80317740` (word at `0x80317744`); slot `0` is
///   `0x800CC570`, the two following words are zero and `0x80317750` names
///   `0x800CC5F0`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `bl 0x800CC390(this)`
///   re-initialises the channel; `lfs f1,0x10(this)`; `li r3,0` / `li r4,0`;
///   `bl 0x8000EDF0`. `0x8000EDF0` never reads `f1` (its body touches only
///   `r3`, `r4` and SDA), so the load is dead there; the epilogue returns the
///   callee's `r3`.
///
/// # Arguments
/// - `this`: channel object (`r3`) handed to `0x800CC390`; its `+0x10` float is
///   loaded into `f1` and forwarded even though `0x8000EDF0` ignores it.
///
/// # Returns
/// The `r3` result of `0x8000EDF0`.
///
/// # Side effects
/// Re-initialises the channel and performs one `0x8000EDF0` update.
///
/// # Safety
/// `this` must be a live channel object accepted by `0x800CC390`.
///
/// # Confidence
/// high - the call order, the `0x10` offset and the forwarded `f1` were checked
/// against both listings.
pub unsafe fn draw_dark_setting_mask_screen_800cc350(this: u32) -> u32 {
    let obj800cc350 = Obj800cc350::at(this as usize);
    platform::call1(0x800C_C390, this);
    let volume = obj800cc350.unk_10();
    let update = crate::platform::guest_fn!(0x8000_EDF0usize, fn(f32, u32, u32) -> u32);
    update(volume, 0, 0)
}

/// Runs the `0x8016A030` base destructor and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC580`; reached from the
///   data word at `0x80317730`.
/// - Address: `0x800CC580`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800CC5DC`.
/// - Table: slot `0` of `0x80317730` (word at `0x80317730`); the following
///   words are `0x8000F720`, `0x8016A090`, `0x8016A0E0` and `0x800CC570`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; two further `beq` tests of `r3` are dead here (the null gate
///   already ruled zero out); `li r4,0` / `bl 0x8016A030(this, 0)`;
///   `deleting > 0` guards `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8016A030`.
///
/// # Confidence
/// high - the null gate, the dead tests, the `0` argument and the free guard
/// are literal.
pub unsafe fn destroy_object_800cc580(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Releases the embedded child at `+0x18`, then optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DC350`; reached from the
///   data word at `0x80318F70`.
/// - Address: `0x800DC350`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800DC3AC`.
/// - Table: slot `0` of `0x80318F70` (word at `0x80318F70`); the preceding two
///   words are zero and the following words are `0x800DCF50`/`0x800DCF10`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; `addic. r3,r3,24` + `beq` skip; `li r4,0` / `bl
///   0x8015F9F0(this + 0x18, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F9F0` destructor on the `+0x18` child and may free the
/// object.
///
/// # Safety
/// A non-null `this` must be a live object with a constructed `+0x18` child.
///
/// # Confidence
/// high - the body matches the `0x800C1010` shape byte for byte apart from the
/// address table it is reached from.
pub unsafe fn destroy_object_800dc350(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let child = this.wrapping_add(0x18);
        if child != 0 {
            platform::call2(0x8015_F9F0, child, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Runs the `0x80170CD0` member teardown and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EE250`; reached from the
///   data word at `0x8031BA24`.
/// - Address: `0x800EE250`, extent 84 bytes, ending at the `bclr 20,0` at
///   `0x800EE2A4`.
/// - Table: slot `0` of `0x8031BA24` (word at `0x8031BA24`); the preceding
///   word is `0x800EE130` and the following words are `0x80170D40`,
///   `0x8016DD10`, `0x8016DD20` and `0x8016DD50`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; `li r4,0` / `bl 0x80170CD0(this, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the member teardown and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x80170CD0`.
///
/// # Confidence
/// high - the null gate, the `0` argument and the free guard are literal.
pub unsafe fn destroy_object_800ee250(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8017_0CD0, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the `+0xB64` array, the `+0xBF4` child and the `+0x8`..`+0x158`
/// members, then optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EE2B0`; reached from the
///   data word at `0x8031BBC0`.
/// - Address: `0x800EE2B0`, extent 280 bytes, ending at the `bclr 20,0` at
///   `0x800EE3C8`.
/// - Table: slot `0` of `0x8031BBC0` (word at `0x8031BBC0`), the word directly
///   after the `mtCourseOBJ` name; the following words are `0` and `6`, not
///   code pointers.
/// - Observed: null gate on `r3`; vtable word `0x8032BBB8` stored at `[this]`;
///   when `[this+0xB64]` is non-zero, loops `i < [this+0xB68]`, calling
///   `0x800F1AA0([this+0xB64][i])`, then frees `[this+0xB64]` through
///   `0x802B9280`; when `[this+0xBF4]` is non-zero, calls its virtual slot
///   `+0x08` with `r4 = 1`; `bl 0x802DCA98(this + 0xC8, 0x800FE3D0, 0x48,
///   0x10)` destroys the 16-element `0x48`-byte array; `bl 0x801676A0(this +
///   0x9C, -1)`; `bl 0x80165E70(this + 0x70, -1)`; when `this+0x48 != 0`,
///   `bl 0x80167EC0(this + 0x48, 0)`; `bl 0x80169D20(this + 8, -1)`;
///   `deleting > 0` guards `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Restores the vtable, frees the entry array, releases the `+0xBF4` child,
/// destroys the `0xC8` record array and the `+0x8`..`+0x158` members, and may
/// free the object.
///
/// # Safety
/// A non-null `this` must be a fully constructed object with a valid
/// `[this+0xB64]`/`[this+0xB68]` array and live `+0xBF4`/`+0xC8`/`+0x9C`/
/// `+0x70`/`+0x48`/`+0x8` members.
///
/// # Confidence
/// medium - every call, offset, loop bound and store is literal; the array
/// record roles (`0x800FE3D0`, `0x48`, `0x10`) are inferred from the
/// `0x802DCA98` destructor-array shape.
pub unsafe fn destroy_object_800ee2b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        let base_view = Obj800ee2b0::at(base);
        base_view.set_vtable(0x8031_BBB8);
        let items = base_view.item_array();
        if items != 0 {
            let mut i = 0u32;
            while (i as i32) < base_view.item_count() as i32 {
                let entry = Obj800ee2b0ItemArray::at(base_view.item_array() as usize).unk_0_by_4(i as usize);
                platform::call1(0x800F_1AA0, entry);
                i += 1;
            }
            platform::call1(0x802B_9280, base_view.item_array());
        }
        let child = base_view.child();
        if child != 0 {
            crate::game::bases::vmethod1(child as usize, 8, 1);
        }
        platform::call4(
            0x802D_CA98,
            this.wrapping_add(0xC8),
            0x800E_E3D0,
            0x48,
            0x10,
        );
        platform::call2(0x8016_76A0, this.wrapping_add(0x9C), 0xFFFF_FFFF);
        platform::call2(0x8016_5E70, this.wrapping_add(0x70), 0xFFFF_FFFF);
        let block = this.wrapping_add(0x48);
        if block != 0 {
            platform::call2(0x8016_7EC0, block, 0);
        }
        platform::call2(0x8016_9D20, this.wrapping_add(8), 0xFFFF_FFFF);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Dispatches the pointer-to-member descriptor at `holder + 0x24` on `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9FD0`; reached from the
///   data word at `0x8031B374`.
/// - Address: `0x800E9FD0`, extent 44 bytes, ending at the `bclr 20,0` at
///   `0x800E9FFC`.
/// - Table: slot `5` of `0x8031B360` (word at `0x8031B374`); slots `0..4` are
///   `0x800EA5A0`, `0x8015F920`, `0x8015F930`, `0x800EA030`, `0x800EA000`,
///   and the next word is the `wanwan_chainA` string.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3` (descriptor holder),
///   `r3 = r4` (object); `r12 = r5 + 0x24`; `bl 0x802DCBFC`; `ori r0,r0,0`;
///   epilogue. `0x802DCBFC` is the CodeWarrior pointer-to-member dispatcher,
///   so `r12` names the three-word descriptor at `holder + 0x24`.
///
/// # Arguments
/// - `holder`: object holding the pointer-to-member descriptor at `+0x24`
///   (`r3`); not passed to the member itself.
/// - `this`: object pointer the descriptor's `this` adjustment applies to
///   (`r4`).
///
/// # Returns
/// The dispatched member's `r3` result.
///
/// # Side effects
/// Only the dispatched member's effects.
///
/// # Safety
/// `holder + 0x24` must hold a live three-word descriptor and the resolved
/// member must accept `this` as its only argument.
///
/// # Confidence
/// medium - the register moves, `+0x24` offset and dispatcher target are
/// literal; the descriptor role is inferred from `0x802DCBFC`'s documented
/// representation.
pub unsafe fn call_member_pointer_at_24_800e9fd0(holder: u32, this: u32) -> u32 {
    crate::runtime::cpp::ptmf_scall(
        this as usize,
        crate::runtime::cpp::Descriptor::new(holder.wrapping_add(0x24) as usize),
    )
}

/// Runs the `0x8016A030` base destructor and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F2620`; reached from the
///   data word at `0x8031BC1C`.
/// - Address: `0x800F2620`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800F267C`.
/// - Table: slot `0` of `0x8031BC1C` (word at `0x8031BC1C`); the preceding
///   five words are zero and the following words are `0x8000F720`,
///   `0x8016A090`, `0x8016A0E0` and `0x800F2530`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; two further `beq` tests of `r3` are dead here; `li r4,0` /
///   `bl 0x8016A030(this, 0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8016A030`.
///
/// # Confidence
/// high - the null gate, the dead tests, the `0` argument and the free guard
/// are literal.
pub unsafe fn destroy_object_800f2620(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Releases the `+0x158`, `+0x13C` and `+0x60` members, then optionally frees
/// the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F6E30`; reached from the
///   data word at `0x8031BEA0`.
/// - Address: `0x800F6E30`, extent 112 bytes, ending at the `bclr 20,0` at
///   `0x800F6EA0`.
/// - Table: slot `5` of `0x8031BE8C` (word at `0x8031BEA0`); slot `4` is
///   `0x801628B0`, slot `6` is `0x8006C660`, slot `7` is `0x8006CA50`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r4`,
///   `r30 = r3`; `r3 = this+0x158`, `r4 = -1`, `bl 0x8016A340`; `r3 =
///   this+0x13C`, `r4 = -1`, `bl 0x8016A780`; `r3 = this`, `r4 = 0`,
///   `bl 0x800F2770`; `deleting > 0` guards `bl 0x802B9280(this)`; the
///   epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases the three members and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object whose `+0x158`, `+0x13C` and `+0x60`
/// sub-objects were constructed.
///
/// # Confidence
/// high - the member offsets, both `-1` flags, the `0` argument and the free
/// guard are literal.
pub unsafe fn destroy_object_800f6e30(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A340, this.wrapping_add(0x158), 0xFFFF_FFFF);
        platform::call2(0x8016_A780, this.wrapping_add(0x13C), 0xFFFF_FFFF);
        platform::call2(0x800F_2770, this, 0);
        if deleting > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Shared deallocator wrapper: frees `this` when `deleting` is positive and
/// returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FE2A0`; reached from the
///   data word at `0x8031C338`.
/// - Address: `0x800FE2A0`, extent 60 bytes, ending at the `bclr 20,0` at
///   `0x800FE2DC`.
/// - Table: slot `0` of `0x8031C338` (word at `0x8031C338`); the preceding two
///   words are zero and the following words are `0x800FF230`/`0x800FF320`.
/// - Observed: `stwu r1,-0x10`; `mflr`; null gate on `r3`; `r31 = r3`;
///   `deleting > 0` guards `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free the object through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be an allocation accepted by `0x802B9280`.
///
/// # Confidence
/// high - the null gate and the positive-delete guard are literal.
pub unsafe fn free_object_800fe2a0(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ===========================================================================
// Lane P30 (leaf slice `l07`) - 25 four-byte leaves in
// `0x800DCDC0..0x800F2610`
// ===========================================================================
//
// 25 pointer-table targets whose whole body is one `blr` (`0x4E800020`).
// Every start was re-read from `work/dol/main.elf`: the following word is
// zero and the preceding word is zero except for `0x800E5370`, whose
// predecessor is an unconditional `b`; the extent is exactly four bytes. No
// argument was invented.

// ---------------------------------------------------------------------------
// 0x800DCDC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DCDC0`.
/// - Address: `0x800DCDC0`, extent `4` bytes, the single word `blr` at
///   `0x800DCDC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x8031904C` (word at `0x80319104`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn remocon_mng_d_connect_d_extension_finalize_state_other() {}

// ---------------------------------------------------------------------------
// 0x800DDFB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDFB0`.
/// - Address: `0x800DDFB0`, extent `4` bytes, the single word `blr` at
///   `0x800DDFB0`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x803193EC` (word at `0x803193F0`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_finalize_state_start_wait() {}

// ---------------------------------------------------------------------------
// 0x800DDFC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDFC0`.
/// - Address: `0x800DDFC0`, extent `4` bytes, the single word `blr` at
///   `0x800DDFC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x803193EC` (word at `0x803193FC`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_execute_state_start_wait() {}

// ---------------------------------------------------------------------------
// 0x800DDFE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDFE0`.
/// - Address: `0x800DDFE0`, extent `4` bytes, the single word `blr` at
///   `0x800DDFE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x803193EC` (word at `0x80319414`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_finalize_state_wait() {}

// ---------------------------------------------------------------------------
// 0x800DDFF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DDFF0`.
/// - Address: `0x800DDFF0`, extent `4` bytes, the single word `blr` at
///   `0x800DDFF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of the 12-byte record table at `0x803193EC` (word at `0x80319420`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_execute_state_wait() {}

// ---------------------------------------------------------------------------
// 0x800DE010 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE010`.
/// - Address: `0x800DE010`, extent `4` bytes, the single word `blr` at
///   `0x800DE010`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x803193EC` (word at `0x80319438`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_finalize_state_play() {}

// ---------------------------------------------------------------------------
// 0x800DE270 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE270`.
/// - Address: `0x800DE270`, extent `4` bytes, the single word `blr` at
///   `0x800DE270`; the preceding word is zero and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x803193EC` (word at `0x8031945C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_finalize_state_play_end() {}

// ---------------------------------------------------------------------------
// 0x800DE280 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE280`.
/// - Address: `0x800DE280`, extent `4` bytes, the single word `blr` at
///   `0x800DE280`; the preceding word is zero and the following word is zero.
/// - Table: slot `10` of the 12-byte record table at `0x803193EC` (word at `0x80319468`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn replay_play_execute_state_play_end() {}

// ---------------------------------------------------------------------------
// 0x800DF750 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DF750`.
/// - Address: `0x800DF750`, extent `4` bytes, the single word `blr` at
///   `0x800DF750`; the preceding word is zero and the following word is zero.
/// - Table: the pointer word at `0x80319568`, first of four consecutive pointer words (`0x80319568..0x80319574`); no record base was identified, role unknown.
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
pub unsafe fn noop_800df750() {}

// ---------------------------------------------------------------------------
// 0x800E4730 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4730`.
/// - Address: `0x800E4730`, extent `4` bytes, the single word `blr` at
///   `0x800E4730`; the preceding word is zero and the following word is zero.
/// - Table: slot `7` of the word array at `0x8031B0D4` (word at `0x8031B0F0`), also slot `0` of the five-word run at `0x8034FEA4` (word at `0x8034FEA4`), role unknown.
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
pub unsafe fn noop_800e4730() {}

// ---------------------------------------------------------------------------
// 0x800E4790 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4790`.
/// - Address: `0x800E4790`, extent `4` bytes, the single word `blr` at
///   `0x800E4790`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of the word array at `0x8031B0D4` (word at `0x8031B0F4`), also slot `1` of the five-word run at `0x8034FEA4` (word at `0x8034FEA8`), role unknown.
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
pub unsafe fn noop_800e4790() {}

// ---------------------------------------------------------------------------
// 0x800E5370 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E5370`.
/// - Address: `0x800E5370`, extent `4` bytes, the single word `blr` at
///   `0x800E5370`; the preceding word is an unconditional `b` (`0x4807A294`)
///   that ends the preceding body, and the following word is zero.
/// - Table: slot `9` of the word array at `0x8031B0D4` (word at `0x8031B0F8`), also slot `2` of the five-word run at `0x8034FEA4` (word at `0x8034FEAC`), role unknown.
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
pub unsafe fn noop_800e5370() {}

// ---------------------------------------------------------------------------
// 0x800E9CF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9CF0`.
/// - Address: `0x800E9CF0`, extent `4` bytes, the single word `blr` at
///   `0x800E9CF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B1D8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_initialize_state_ready() {}

// ---------------------------------------------------------------------------
// 0x800E9D00 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9D00`.
/// - Address: `0x800E9D00`, extent `4` bytes, the single word `blr` at
///   `0x800E9D00`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B1C0`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_ready() {}

// ---------------------------------------------------------------------------
// 0x800E9D90 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9D90`.
/// - Address: `0x800E9D90`, extent `4` bytes, the single word `blr` at
///   `0x800E9D90`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B1FC`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_initialize_state_normal() {}

// ---------------------------------------------------------------------------
// 0x800E9DA0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9DA0`.
/// - Address: `0x800E9DA0`, extent `4` bytes, the single word `blr` at
///   `0x800E9DA0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B1E4`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_normal() {}

// ---------------------------------------------------------------------------
// 0x800E9DC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9DC0`.
/// - Address: `0x800E9DC0`, extent `4` bytes, the single word `blr` at
///   `0x800E9DC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B220`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_initialize_state_tight() {}

// ---------------------------------------------------------------------------
// 0x800E9DD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9DD0`.
/// - Address: `0x800E9DD0`, extent `4` bytes, the single word `blr` at
///   `0x800E9DD0`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B208`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_tight() {}

// ---------------------------------------------------------------------------
// 0x800E9DF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9DF0`.
/// - Address: `0x800E9DF0`, extent `4` bytes, the single word `blr` at
///   `0x800E9DF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `11` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B244`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_initialize_state_release() {}

// ---------------------------------------------------------------------------
// 0x800E9E00 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9E00`.
/// - Address: `0x800E9E00`, extent `4` bytes, the single word `blr` at
///   `0x800E9E00`; the preceding word is zero and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B22C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_release() {}

// ---------------------------------------------------------------------------
// 0x800E9EE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9EE0`.
/// - Address: `0x800E9EE0`, extent `4` bytes, the single word `blr` at
///   `0x800E9EE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `12` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B250`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_collapse() {}

// ---------------------------------------------------------------------------
// 0x800E9FA0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9FA0`.
/// - Address: `0x800E9FA0`, extent `4` bytes, the single word `blr` at
///   `0x800E9FA0`; the preceding word is zero and the following word is zero.
/// - Table: slot `17` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B28C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_initialize_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800E9FB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9FB0`.
/// - Address: `0x800E9FB0`, extent `4` bytes, the single word `blr` at
///   `0x800E9FB0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B274`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_finalize_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800E9FC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9FC0`.
/// - Address: `0x800E9FC0`, extent `4` bytes, the single word `blr` at
///   `0x800E9FC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `16` of the 12-byte record table at `0x8031B1BC` (word at `0x8031B280`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn wan_kusari_execute_state_dead() {}

// ---------------------------------------------------------------------------
// 0x800F2610 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F2610`.
/// - Address: `0x800F2610`, extent `4` bytes, the single word `blr` at
///   `0x800F2610`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of the six-word array at `0x8031BC20` (word at `0x8031BC30`; the count word `6` follows at `0x8031BC38`), role unknown.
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
pub unsafe fn noop_800f2610() {}

// ===========================================================================
// Lane P29 (leaf slice `l06`) - 28 four-byte leaves in `0x800C70C0..0x800DCC90`
// ===========================================================================
//
// Every start is a pointer-table target whose whole body is one `blr`
// (`0x4E800020`). Each was re-read from `work/dol/main.elf`: the word after
// it is zero and the word before it is zero or another `blr`, so the extent is
// exactly four bytes. No argument was invented.

// ---------------------------------------------------------------------------
// 0x800C70C0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C70C0`; reached from a
///   data word in the table below.
/// - Address: `0x800C70C0`, extent `4` bytes, the single word `blr` at
///   `0x800C70C0`; the preceding word is zero and the following word is zero.
/// - Table: row `63` of the 75-row `dLineMng_c` state table at `0x80316D28`
///   (word at `0x80317024`; each row is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn line_mng_finalize_state_circle4x4_rightup() {}

// ---------------------------------------------------------------------------
// 0x800C7120 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7120`; reached from a
///   data word in the table below.
/// - Address: `0x800C7120`, extent `4` bytes, the single word `blr` at
///   `0x800C7120`; the preceding word is zero and the following word is zero.
/// - Table: row `66` of the 75-row `dLineMng_c` state table at `0x80316D28`
///   (word at `0x80317048`; each row is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn line_mng_finalize_state_circle4x4_left_up() {}

// ---------------------------------------------------------------------------
// 0x800C7180 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7180`; reached from a
///   data word in the table below.
/// - Address: `0x800C7180`, extent `4` bytes, the single word `blr` at
///   `0x800C7180`; the preceding word is zero and the following word is zero.
/// - Table: row `69` of the 75-row `dLineMng_c` state table at `0x80316D28`
///   (word at `0x8031706C`; each row is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn line_mng_finalize_state_circle4x4_left_down() {}

// ---------------------------------------------------------------------------
// 0x800C71E0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C71E0`; reached from a
///   data word in the table below.
/// - Address: `0x800C71E0`, extent `4` bytes, the single word `blr` at
///   `0x800C71E0`; the preceding word is zero and the following word is zero.
/// - Table: row `72` of the 75-row `dLineMng_c` state table at `0x80316D28`
///   (word at `0x80317090`; each row is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn line_mng_finalize_state_circle4x4_right_down() {}

// ---------------------------------------------------------------------------
// 0x800CB070 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CB070`; reached from a
///   data word in the table below.
/// - Address: `0x800CB070`, extent `4` bytes, the single word `blr` at
///   `0x800CB070`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the five-word table at `0x80317804` (word at
///   `0x8031780C`), role unknown.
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
pub unsafe fn noop_800cb070() {}

// ---------------------------------------------------------------------------
// 0x800CB220 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CB220`; reached from a
///   data word in the table below.
/// - Address: `0x800CB220`, extent `4` bytes, the single word `blr` at
///   `0x800CB220`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the five-word table at `0x803177E8` (word at
///   `0x803177F0`), role unknown.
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
pub unsafe fn noop_800cb220() {}

// ---------------------------------------------------------------------------
// 0x800CC570 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC570`; reached from a
///   data word in the table below.
/// - Address: `0x800CC570`, extent `4` bytes, the single word `blr` at
///   `0x800CC570`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of the six-word table at `0x80317730` (word at
///   `0x80317740`), role unknown.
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
pub unsafe fn noop_800cc570() {}

// ---------------------------------------------------------------------------
// 0x800CC5E0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC5E0`; reached from a
///   data word in the table below.
/// - Address: `0x800CC5E0`, extent `4` bytes, the single word `blr` at
///   `0x800CC5E0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `4` of the six-word table at `0x80317750` (word at
///   `0x80317760`), role unknown.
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
pub unsafe fn noop_800cc5e0() {}

// ---------------------------------------------------------------------------
// 0x800CC690 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC690`; reached from a
///   data word in the table below.
/// - Address: `0x800CC690`, extent `4` bytes, the single word `blr` at
///   `0x800CC690`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `4` of the six-word table at `0x8031777C` (word at
///   `0x8031778C`), role unknown.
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
pub unsafe fn noop_800cc690() {}

// ---------------------------------------------------------------------------
// 0x800CC710 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC710`; reached from a
///   data word in the table below.
/// - Address: `0x800CC710`, extent `4` bytes, the single word `blr` at
///   `0x800CC710`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of both six-word tables at `0x803177A0` and
///   `0x803177C4` (words at `0x803177B4` and `0x803177D8`), role unknown.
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
pub unsafe fn noop_800cc710() {}

// ---------------------------------------------------------------------------
// 0x800CC860 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC860`; reached from a
///   data word in the table below.
/// - Address: `0x800CC860`, extent `4` bytes, the single word `blr` at
///   `0x800CC860`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the five-word table at `0x80317804` (word at
///   `0x80317804`), role unknown.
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
pub unsafe fn noop_800cc860() {}

// ---------------------------------------------------------------------------
// 0x800CFBC0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CFBC0`; reached from a
///   data word in the table below.
/// - Address: `0x800CFBC0`, extent `4` bytes, the single word `blr` at
///   `0x800CFBC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the four-word tables at `0x80317A38`, `0x80329730`
///   and `0x8034FE38` (words at `0x80317A44`, `0x8032973C` and `0x8034FE44`),
///   role unknown.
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
pub unsafe fn noop_800cfbc0() {}

// ---------------------------------------------------------------------------
// 0x800CFBD0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CFBD0`; reached from a
///   data word in the table below.
/// - Address: `0x800CFBD0`, extent `4` bytes, the single word `blr` at
///   `0x800CFBD0`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the four-word tables at `0x80317A38`, `0x80329730`
///   and `0x8034FE38` (words at `0x80317A40`, `0x80329738` and `0x8034FE40`),
///   role unknown.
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
pub unsafe fn noop_800cfbd0() {}

// ---------------------------------------------------------------------------
// 0x800D4780 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D4780`; reached from a
///   data word in the table below.
/// - Address: `0x800D4780`, extent `4` bytes, the single word `blr` at
///   `0x800D4780`; the preceding word is zero and the following word is zero.
/// - Table: slot `11` of the 46-word function table at `0x80317D38` (word
///   at `0x80317D64`), role unknown.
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
pub unsafe fn noop_800d4780() {}

// ---------------------------------------------------------------------------
// 0x800D5060 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D5060`; reached from a
///   data word in the table below.
/// - Address: `0x800D5060`, extent `4` bytes, the single word `blr` at
///   `0x800D5060`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `1` of the four-word table at `0x80317DF8` (word at
///   `0x80317DFC`), role unknown.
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
pub unsafe fn noop_800d5060() {}

// ---------------------------------------------------------------------------
// 0x800D79E0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D79E0`; reached from a
///   data word in the table below.
/// - Address: `0x800D79E0`, extent `4` bytes, the single word `blr` at
///   `0x800D79E0`; the preceding word is zero and the following word is zero.
/// - Table: record `2` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318AD0`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_initialize_state_accel() {}

// ---------------------------------------------------------------------------
// 0x800D79F0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D79F0`; reached from a
///   data word in the table below.
/// - Address: `0x800D79F0`, extent `4` bytes, the single word `blr` at
///   `0x800D79F0`; the preceding word is zero and the following word is zero.
/// - Table: record `0` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318AB8`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_finalize_state_accel() {}

// ---------------------------------------------------------------------------
// 0x800D7A90 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7A90`; reached from a
///   data word in the table below.
/// - Address: `0x800D7A90`, extent `4` bytes, the single word `blr` at
///   `0x800D7A90`; the preceding word is zero and the following word is zero.
/// - Table: record `5` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318AF4`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_initialize_state_move() {}

// ---------------------------------------------------------------------------
// 0x800D7AA0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7AA0`; reached from a
///   data word in the table below.
/// - Address: `0x800D7AA0`, extent `4` bytes, the single word `blr` at
///   `0x800D7AA0`; the preceding word is zero and the following word is zero.
/// - Table: record `3` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318ADC`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_finalize_state_move() {}

// ---------------------------------------------------------------------------
// 0x800D7B00 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7B00`; reached from a
///   data word in the table below.
/// - Address: `0x800D7B00`, extent `4` bytes, the single word `blr` at
///   `0x800D7B00`; the preceding word is zero and the following word is zero.
/// - Table: record `8` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318B18`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_initialize_state_decel() {}

// ---------------------------------------------------------------------------
// 0x800D7B10 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7B10`; reached from a
///   data word in the table below.
/// - Address: `0x800D7B10`, extent `4` bytes, the single word `blr` at
///   `0x800D7B10`; the preceding word is zero and the following word is zero.
/// - Table: record `6` of the twelve-byte records at `0x80318AB0` (word at
///   `0x80318B00`; each record is `0`, `-1`, a handler), role unknown.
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
pub unsafe fn pos_go_and_come_exe_frm_finalize_state_decel() {}

// ---------------------------------------------------------------------------
// 0x800DAF30 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DAF30`; reached from a
///   data word in the table below.
/// - Address: `0x800DAF30`, extent `4` bytes, the single word `blr` at
///   `0x800DAF30`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the four-word table at `0x80318E60` (word at
///   `0x80318E64`), role unknown.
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
pub unsafe fn noop_800daf30() {}

// ---------------------------------------------------------------------------
// 0x800DB120 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DB120`; reached from a
///   data word in the table below.
/// - Address: `0x800DB120`, extent `4` bytes, the single word `blr` at
///   `0x800DB120`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the four-word tables at `0x80318E30`, `0x80318E48`
///   and `0x80318E60` (words at `0x80318E3C`, `0x80318E54` and `0x80318E6C`),
///   role unknown.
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
pub unsafe fn noop_800db120() {}

// ---------------------------------------------------------------------------
// 0x800DBBF0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DBBF0`; reached from a
///   data word in the table below.
/// - Address: `0x800DBBF0`, extent `4` bytes, the single word `blr` at
///   `0x800DBBF0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: slot `3` of the four-word table at `0x80318E18` (word at
///   `0x80318E24`), role unknown.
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
pub unsafe fn noop_800dbbf0() {}

// ---------------------------------------------------------------------------
// 0x800DC6E0 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DC6E0`; reached from a
///   data word in the table below.
/// - Address: `0x800DC6E0`, extent `4` bytes, the single word `blr` at
///   `0x800DC6E0`; the preceding word is zero and the following word is zero.
/// - Table: record `0` of the fifteen `dConnect_c` source records at
///   `0x80319048` (word at `0x80319050`; each record is `0`, `-1`, a handler),
///   role unknown.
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
pub unsafe fn remocon_mng_d_connect_finalize_state_shutdown() {}

// ---------------------------------------------------------------------------
// 0x800DCA10 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DCA10`; reached from a
///   data word in the table below.
/// - Address: `0x800DCA10`, extent `4` bytes, the single word `blr` at
///   `0x800DCA10`; the preceding word is zero and the following word is zero.
/// - Table: record `6` of the fifteen `dConnect_c` source records at
///   `0x80319048` (word at `0x80319098`; each record is `0`, `-1`, a handler),
///   role unknown.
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
pub unsafe fn remocon_mng_d_connect_d_extension_finalize_state_wait() {}

// ---------------------------------------------------------------------------
// 0x800DCB60 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DCB60`; reached from a
///   data word in the table below.
/// - Address: `0x800DCB60`, extent `4` bytes, the single word `blr` at
///   `0x800DCB60`; the preceding word is zero and the following word is zero.
/// - Table: record `9` of the fifteen `dConnect_c` source records at
///   `0x80319048` (word at `0x803190BC`; each record is `0`, `-1`, a handler),
///   role unknown.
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
pub unsafe fn remocon_mng_d_connect_d_extension_finalize_state_none() {}

// ---------------------------------------------------------------------------
// 0x800DCC90 - empty leaf
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DCC90`; reached from a
///   data word in the table below.
/// - Address: `0x800DCC90`, extent `4` bytes, the single word `blr` at
///   `0x800DCC90`; the preceding word is zero and the following word is zero.
/// - Table: record `12` of the fifteen `dConnect_c` source records at
///   `0x80319048` (word at `0x803190E0`; each record is `0`, `-1`, a handler),
///   role unknown.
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
pub unsafe fn remocon_mng_d_connect_d_extension_finalize_state_freestyle() {}

// ---------------------------------------------------------------------------
// Lane P63 (u-slice `u04`): the remaining data-referenced standard-prologue
// starts of `0x800C7520..0x800DD830`. Every start re-read from
// `work/dol/main.elf`; the word before each is `0x4E800420` (`bcctr`) or zero,
// so none is an interior label. Skipped starts and their reasons are in
// `work/phase15/lane-P63.md`.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x800C7520 - vtable slot 10: pointer-to-member on holder + 0x24
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member descriptor at `holder + 0x24` on `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C7520`; reached from the
///   data word at `0x80317434`.
/// - Address: `0x800C7520`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800C754C`.
/// - Table: slot `10` of the 11-word vtable run at `0x8031740C` (word at
///   `0x80317434`); the run ends there, two zero words follow, and the next
///   vtable begins at `0x800C89A0`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3` (holder), `r3 = r4`
///   (object); `r12 = r5 + 0x24`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue.
///   `0x802DCBFC` is the CodeWarrior pointer-to-member dispatcher, so `r12`
///   names the three-word descriptor at `holder + 0x24`.
///
/// # Arguments
/// - `holder`: object holding the pointer-to-member descriptor at `+0x24`
///   (`r3`); not passed to the member itself.
/// - `object`: receiver the descriptor's `this` adjustment applies to (`r4`).
///
/// # Returns
/// The dispatched member's `r3` result.
///
/// # Side effects
/// Only the dispatched member's effects.
///
/// # Safety
/// `holder + 0x24` must hold a live three-word descriptor and the resolved
/// member must accept `object` as its only argument.
///
/// # Confidence
/// medium - the register moves, the `+0x24` offset and the dispatcher target
/// are literal; the descriptor role is inferred from `0x802DCBFC`'s documented
/// representation.
pub unsafe fn call_member_pointer_at_24_800c7520(holder: u32, object: u32) -> u32 {
    crate::runtime::cpp::ptmf_scall(
        object as usize,
        crate::runtime::cpp::Descriptor::new(holder.wrapping_add(0x24) as usize),
    )
}

// ---------------------------------------------------------------------------
// 0x800CC5F0 - deleting destructor, vtable slot 0 at 0x80317750
// ---------------------------------------------------------------------------

/// Runs the `0x8016A030` base destructor and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC5F0`; reached from the
///   data word at `0x80317750`.
/// - Address: `0x800CC5F0`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x800CC64C`.
/// - Table: slot `0` of the 6-word vtable run at `0x80317750` (word at
///   `0x80317750`), the vtable's deleting destructor.
/// - Observed: `cmpi cr0,3,r3,0` null gate; `r31 = r4` (delete flag),
///   `r30 = r3`; two further `beq` tests of the already-non-null `r3` are
///   dead; `li r4,0` / `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` /
///   `bc 4,1` (`ble`) skips the free; `bl 0x802B9280(this)`; `mr r3,r30`
///   returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8016A030`.
///
/// # Confidence
/// high - the null gate, the dead tests, the `0` argument and the free guard
/// are literal.
pub unsafe fn destroy_object_800cc5f0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CC6A0 - deleting destructor, vtable slot 0 at 0x8031777C
// ---------------------------------------------------------------------------

/// Same `0x8016A030` destructor + optional free as [`destroy_object_800cc5f0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC6A0`; reached from the
///   data word at `0x8031777C`.
/// - Address: `0x800CC6A0`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x800CC700`.
/// - Table: slot `0` of the 7-word vtable run at `0x8031777C` (word at
///   `0x8031777C`), the vtable's deleting destructor.
/// - Observed: the [`destroy_object_800cc5f0`] shape with three dead `beq` tests between
///   the null gate and `li r4,0` / `bl 0x8016A030(this, 0)`; the delete flag
///   is still `r31` (`ble` skips `bl 0x802B9280`), and `mr r3,r30` returns
///   `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8016A030`.
///
/// # Confidence
/// high - identical to the literal [`destroy_object_800cc5f0`] body except that one more
/// dead `beq` block matches the deeper inline base chain.
pub unsafe fn destroy_object_800cc6a0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CC720 - deleting destructor, vtable slot 0 at 0x803177A0
// ---------------------------------------------------------------------------

/// Same `0x8016A030` destructor + optional free as [`destroy_object_800cc6a0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC720`; reached from the
///   data word at `0x803177A0`.
/// - Address: `0x800CC720`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x800CC780`.
/// - Table: slot `0` of the 7-word vtable run at `0x803177A0` (word at
///   `0x803177A0`), the vtable's deleting destructor.
/// - Observed: `stwu r1,-0x10`; `mflr`; `cmpi cr0,3,r3,0`; `r31 = r4`,
///   `r30 = r3`; three dead `beq` tests; `li r4,0` / `bl 0x8016A030(this, 0)`;
///   `ble` on `deleting`; `bl 0x802B9280(this)`; `mr r3,r30`; epilogue.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8016A030`.
///
/// # Confidence
/// high - the instruction sequence matches [`destroy_object_800cc6a0`] with only the
/// displacement to the shared epilogue differing.
pub unsafe fn destroy_object_800cc720(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Builds the four corners of the `+4` box into the original's `r1 + 8` stack
/// array. Shared by [`update_extent_quad_800cc9a0`] and [`update_extent_quad_800ccb40`].
///
/// The centre is at `+4`/`+8`/`+0xC`, the half-extent at `+0x10`, and the
/// `r2-0x6708` scale multiplies the extent. The original writes twelve floats
/// at `r1+8..+0x34`; `GuestLocal::at_frame(0x08, ..)` keeps that slot so the
/// callee sees the original's frame.
///
/// # Safety
/// `this` must be readable through `+0x10`.
unsafe fn box_corners(this: u32) -> platform::GuestLocal<[f32; 12]> {
    let extent_box = ExtentBox::at(this as usize);
    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6708);
    let x = extent_box.center_x();
    let y = extent_box.center_y();
    let z = extent_box.center_z();
    let half = extent_box.half_extent() * scale;
    let mut corners = platform::GuestLocal::at_frame(0x08, [0.0f32; 12]);
    corners[0] = x - half;
    corners[1] = y + half;
    corners[2] = z;
    corners[3] = x - half;
    corners[4] = y - half;
    corners[5] = z;
    corners[6] = x + half;
    corners[7] = y - half;
    corners[8] = z;
    corners[9] = x + half;
    corners[10] = y + half;
    corners[11] = z;
    corners
}

// ---------------------------------------------------------------------------
// 0x800CC9A0 - vtable slot 1: build and publish the four box corners
// ---------------------------------------------------------------------------

/// Builds four box corners from the centre and half-extent, feeds them to
/// `0x800CB080` and runs `0x800CB5B0`, then reports success.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC9A0`; reached from the
///   data word at `0x80317884`.
/// - Address: `0x800CC9A0`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x800CCA34`.
/// - Table: slot `1` of the 4-word vtable run at `0x80317880` (word at
///   `0x80317884`); slot `0` is `0x800CC8E0`, the following two are
///   `0x800CCA40` and `0x800CD110`.
/// - Observed: `lfs f2,-0x6708(r2)`; `f2 *= *(f32*)(this+0x10)`;
///   `f4 = x - f2`, `f0 = x + f2`; `f3 = y + f2`, `f1 = y - f2`; twelve
///   `stfs` at `r1+8..0x34` build `(x-h,y+h,z)`, `(x-h,y-h,z)`,
///   `(x+h,y-h,z)`, `(x+h,y+h,z)`; `lwz r3,0x18(this)` /
///   `bl 0x800CB080(this, r1+8)`; `lwz r3,0x14(this)` / `bl 0x800CB5B0`;
///   `li r3,1`; epilogue.
///
/// # Arguments
/// - `this`: record whose `+4`/`+8`/`+0xC` is the centre, `+0x10` the extent,
///   `+0x18`/`+0x14` the two callee objects (`r3`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the `r1+8` stack array and calls `0x800CB080`/`0x800CB5B0`.
///
/// # Safety
/// `this` must be readable through `+0x18` and both stored pointers must be
/// live objects accepted by their callee.
///
/// # Confidence
/// high - every float load/store and both call targets are literal; only the
/// semantic names of the two writers are inferred.
pub unsafe fn update_extent_quad_800cc9a0(this: u32) -> u32 {
    let extent_box = ExtentBox::at(this as usize);
    let corners = box_corners(this);
    platform::call2(
        0x800C_B080,
        extent_box.quad(),
        corners.as_mut_ptr() as u32,
    );
    platform::call1(0x800C_B5B0, extent_box.mask());
    1
}

// ---------------------------------------------------------------------------
// 0x800CCB40 - vtable slot 1: gate on 0x800CD250, then the same corners
// ---------------------------------------------------------------------------

/// Returns `1` early when `0x800CD250(this)` is zero, otherwise runs the same
/// corner build and writers as [`update_extent_quad_800cc9a0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCB40`; reached from the
///   data word at `0x8031786C`.
/// - Address: `0x800CCB40`, extent `172` bytes, ending at the `bclr 20,0` at
///   `0x800CCBE8`.
/// - Table: slot `1` of the 4-word vtable run at `0x80317868` (word at
///   `0x8031786C`); slot `0` is `0x800CCA80`.
/// - Observed: `bl 0x800CD250(this)`; `cmpi cr0,3,r3,0` / `bne` into the
///   corner block; the zero path is `li r3,1` / `b` to the epilogue; the
///   corner block repeats the twelve `stfs` and the `0x800CB080` /
///   `0x800CB5B0` pair of [`update_extent_quad_800cc9a0`] and also ends with `li r3,1`.
///
/// # Arguments
/// - `this`: same record as [`update_extent_quad_800cc9a0`] (`r3`), also passed to
///   `0x800CD250`.
///
/// # Returns
/// `1` on both paths.
///
/// # Side effects
/// Calls `0x800CD250`; on a non-zero result it also calls
/// `0x800CB080`/`0x800CB5B0` after filling the `r1+8` stack array.
///
/// # Safety
/// `this` must be accepted by `0x800CD250` and readable through `+0x18`.
///
/// # Confidence
/// high - the gate, both `li r3,1` returns and the duplicated corner block are
/// literal.
pub unsafe fn update_extent_quad_800ccb40(this: u32) -> u32 {
    let extent_box = ExtentBox::at(this as usize);
    if platform::call1(0x800C_D250, this) != 0 {
        let corners = box_corners(this);
        platform::call2(
            0x800C_B080,
            extent_box.quad(),
            corners.as_mut_ptr() as u32,
        );
        platform::call1(0x800C_B5B0, extent_box.mask());
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800CCC40 - vtable slot 0: constructor of the corner record
// ---------------------------------------------------------------------------

/// Initialises the record, allocates its `0x6C` spline and `0xC` mask records,
/// wires them through `0x800CB490` and returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCC40`; reached from the
///   data word at `0x80317850`.
/// - Address: `0x800CCC40`, extent `188` bytes, ending at the `bclr 20,0` at
///   `0x800CCCF8`.
/// - Table: slot `0` of the 4-word vtable run at `0x80317850` (word at
///   `0x80317850`); the following three are `0x800CCD00`, `0x800CCD60`,
///   `0x800CD0D0`.
/// - Observed: `0x8016A960(r4, 0x800, [0x8042AE10], 0x80317818, 0x20, 0)`;
///   `bl 0x802B9210(0x6C)`; when non-zero `0x800CB0F0(f1=f2=0.0f from
///   `r2-0x6704`, new, this+4)`; store the result at `this+0x1C`;
///   `bl 0x802B9210(0xC)`; when non-zero `0x800CB470(new)`; store at
///   `this+0x18`; `0x800CB490(record, r4, *(this+0x1C), 1, r5)`;
///   `0x8016A9B0(r4)`; `li r3,1`.
///
/// # Arguments
/// - `this`: record to build (`r3`).
/// - `owner`: resource/heap handle forwarded to `0x8016A960`,
///   `0x800CB490` and `0x8016A9B0` (`r4`).
/// - `texture_index`: fifth argument forwarded to `0x800CB490` (`r5`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Initialises a resource block, allocates and constructs two child records.
///
/// # Safety
/// `this` must be writable for `0x20` bytes and the allocator and archive
/// loader must be live.
///
/// # Confidence
/// medium - every call, offset and allocation size is literal; the roles of
/// the three arguments come from the sibling `0x800CB490` prototype.
pub unsafe fn init_spline_mask_800ccc40(this: u32, owner: u32, texture_index: u32) -> u32 {
    let obj800ccc40 = Obj800ccc40::at(this as usize);
    platform::call6(
        0x8016_A960,
        owner,
        0x800,
        platform::read_u32(0x8042_AE10),
        0x8031_7818,
        0x20,
        0,
    );
    let zero = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6704);
    let alloc = platform::guest_fn!(0x802B_9210usize, fn(u32) -> u32);
    let mut spline = alloc(0x6C);
    if spline != 0 {
        let build = platform::guest_fn!(0x800C_B0F0usize, fn(f32, f32, u32, u32) -> u32);
        spline = build(zero, zero, spline, this.wrapping_add(4));
    }
    obj800ccc40.set_spline(spline);
    let node = alloc(0x0C);
    let record = if node != 0 {
        platform::call1(0x800C_B470, node)
    } else {
        0
    };
    obj800ccc40.set_mask(record);
    platform::call5(0x800C_B490, record, owner, spline, 1, texture_index);
    platform::call1(0x8016_A9B0, owner);
    1
}

// ---------------------------------------------------------------------------
// 0x800DBC60 - deleting destructor, vtable slot 0 at 0x80318E18
// ---------------------------------------------------------------------------

/// Runs the `0x800DAE00` base destructor and optionally frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DBC60`; reached from the
///   data word at `0x80318E18`.
/// - Address: `0x800DBC60`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x800DBCB4`.
/// - Table: slot `0` of the 4-word vtable method run at `0x80318E18` (word at
///   `0x80318E18`), the deleting destructor of the vtable whose header words
///   are `0x80318E10`/`0x80318E14` (both zero).
/// - Observed: `cmpi cr0,3,r3,0` null gate; `r31 = r4`, `r30 = r3`;
///   `li r4,0` / `bl 0x800DAE00(this, 0)`; `cmpi cr0,31,r31,0` / `bc 4,1`
///   skips `bl 0x802B9280(this)`; `mr r3,r30` returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs the base destructor and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x800DAE00`.
///
/// # Confidence
/// high - the null gate, the base-destructor call, the free guard and the
/// returned receiver are literal.
pub unsafe fn destroy_object_800dbc60(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x800D_AE00, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800DC2E0 - deleting destructor at vtable slot 0 of 0x80318F40
// ---------------------------------------------------------------------------

/// Releases the `+0x18` member through `0x8015F9F0`, then optionally frees
/// `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DC2E0`; reached from the
///   data word at `0x80318F40`.
/// - Address: `0x800DC2E0`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x800DC340`.
/// - Table: slot `0` of the 10-word vtable run at `0x80318F40` (word at
///   `0x80318F40`); slot `1` is `0x800DCF50`.
/// - Observed: `cmpi cr0,3,r3,0` null gate; `r31 = r4`, `r30 = r3`; one dead
///   repeat of the gate; `addic. r3,r3,0x18` / `beq` skips the member
///   teardown; `li r4,0` / `bl 0x8015F9F0(this+0x18, 0)`; `ble` on `deleting`
///   skips `bl 0x802B9280(this)`; `mr r3,r30` returns `this`.
///
/// # Arguments
/// - `this`: object base, or zero to return immediately (`r3`).
/// - `deleting`: positive to release the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Teardown of the `+0x18` member and a possible free.
///
/// # Safety
/// A non-null `this` must have a live `+0x18` member accepted by `0x8015F9F0`.
///
/// # Confidence
/// high - the `addic.`/`beq` gate, the `+0x18` address and both guards are
/// literal.
pub unsafe fn destroy_object_800dc2e0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let member = this.wrapping_add(0x18);
        if member != 0 {
            platform::call2(0x8015_F9F0, member, 0);
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800DCF90 - vtable slot 1: adopt object when its virtual +0xC is zero
// ---------------------------------------------------------------------------

/// Calls the object's virtual `+0xC` slot; on a zero result stores the object
/// at `this + 0xC` and returns `this + 4`, otherwise returns `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DCF90`; reached from the
///   data word at `0x80318F04`.
/// - Address: `0x800DCF90`, extent `96` bytes, ending at the `bclr 20,0` at
///   `0x800DCFEC`.
/// - Table: slot `1` of the 3-word run at `0x80318F00` (word at
///   `0x80318F04`); slot `0` is `0x800DC1F0`.
/// - Observed: `r31 = r4`, `r30 = r3`; `mr r3,r31`; `lwz r12,0(r31)` /
///   `lwz r12,0xC(r12)` / `bcctr`; `cmpi cr0,3,r3,0`; on zero
///   `stw r31,0xC(r30)` and `addi r3,r30,4`, else `li r3,0`; epilogue.
///   Byte-identical to the staged [`attach_child_800dd000`].
///
/// # Arguments
/// - `this`: container (`r3`), writes its `+0x0C` slot on success.
/// - `object`: candidate object (`r4`), also the virtual-call receiver.
///
/// # Returns
/// `this + 4` on success, `0` when the virtual test is non-zero.
///
/// # Side effects
/// One virtual call and, on success, one store.
///
/// # Safety
/// `object` must expose a readable vtable with a callable `+0xC` slot; `this`
/// must be writable at `+0x0C`.
///
/// # Confidence
/// high - the branch polarity, the `+0xC` store and both returns are literal,
/// and [`attach_child_800dd000`] is the same byte sequence at `0x800DD000`.
pub unsafe fn attach_child_800dcf90(this: u32, object: u32) -> u32 {
    let obj800dcf90 = Obj800dcf90::at(this as usize);
    if crate::game::bases::vmethod0(object as usize, 0x0C) == 0 {
        obj800dcf90.set_unk_c(object);
        this.wrapping_add(4)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800DD190 - vtable slot 10: pointer-to-member on holder + 0x24
// ---------------------------------------------------------------------------

/// Dispatches the pointer-to-member descriptor at `holder + 0x24` on `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DD190`; reached from the
///   data word at `0x8031928C`.
/// - Address: `0x800DD190`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800DD1BC`.
/// - Table: slot `10` of the 11-word vtable run at `0x80319264` (word at
///   `0x8031928C`); two zero words follow, then the run at `0x80319298` whose
///   slot `5` is `0x800DD830`.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r5 = r3` (holder), `r3 = r4`
///   (object); `r12 = r5 + 0x24`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue.
///
/// # Arguments
/// - `holder`: object holding the pointer-to-member descriptor at `+0x24`
///   (`r3`).
/// - `object`: receiver the descriptor's `this` adjustment applies to (`r4`).
///
/// # Returns
/// The dispatched member's `r3` result.
///
/// # Side effects
/// Only the dispatched member's effects.
///
/// # Safety
/// `holder + 0x24` must hold a live three-word descriptor and the resolved
/// member must accept `object` as its only argument.
///
/// # Confidence
/// medium - the register moves, the `+0x24` offset and the dispatcher target
/// are literal; the descriptor role is inferred from `0x802DCBFC`'s documented
/// representation.
pub unsafe fn call_member_pointer_at_24_800dd190(holder: u32, object: u32) -> u32 {
    crate::runtime::cpp::ptmf_scall(
        object as usize,
        crate::runtime::cpp::Descriptor::new(holder.wrapping_add(0x24) as usize),
    )
}

// ---------------------------------------------------------------------------
// 0x800DD830 - vtable slot 5: `:`-separated key compare
// ---------------------------------------------------------------------------

/// Splits `text` at its first `:`, calls the object's virtual `+0x20` slot and
/// compares the field after the second `:` with the saved key tail.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DD830`; reached from the
///   data word at `0x803192AC`.
/// - Address: `0x800DD830`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x800DD8B4`.
/// - Table: slot `5` of the 11-word vtable run at `0x80319298` (word at
///   `0x803192AC`); slot `0` is `0x800DD770`.
/// - Observed: `bl 0x802E1C40(r4, 0x3A)`, `r31 = result + 1` when non-zero;
///   `mr r3,r30` / `lwz r12,0(r30)` / `lwz r12,0x20(r12)` / `bcctr` (virtual
///   `+0x20` on `r3`); `li r4,0x3A` / `bl 0x802E1C40(r3, 0x3A)`;
///   `addi r3,r3,1` / `mr r4,r31` / `bl 0x802E1AB4`; returns `1` when that
///   compare is zero, otherwise `0`.
///
/// # Arguments
/// - `this`: object whose virtual `+0x20` slot is called (`r3`).
/// - `text`: first key string (`r4`), advanced past its first `:`.
///
/// # Returns
/// `1` when the field after the second `:` matches `text`, otherwise `0`.
///
/// # Side effects
/// One virtual call; no stores into `this`.
///
/// # Safety
/// `this` must expose a readable vtable with a callable `+0x20` slot; `text`
/// must point at a readable NUL-terminated string.
///
/// # Confidence
/// high - the two `0x3A` searches, the `+0x20` virtual slot and both returns
/// are literal; [`match_name_suffix_800d8020`] is the same shape at `0x800D8020`.
pub unsafe fn match_name_suffix_800dd830(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

// ===========================================================================
// Lane P64 - remaining data-referenced standard-prologue starts
// ===========================================================================
//
// Slice `work/phase15/u2/u05.tsv`: eight of its 28 candidates fall in this
// band. Every start was re-read from `work/dol/main.elf` (word 0 is `stwu r1`
// and the preceding word is `blr`, a branch, `nop` or zero); the ones not
// written here are listed with their reason in `work/phase15/lane-P64.md`.
// The two `0x24` bodies are the shipped `0x802DCBFC` member-dispatch thunk
// shape, not ordinary virtual calls.

/// Compares the tails of two `:`-separated strings and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DD8C0`; reached from the
///   data word at `0x80319278`.
/// - Address: `0x800DD8C0`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800DD944`; the following words are zero.
/// - Table: slot `5` of the run at `0x80319264` (word at `0x80319278`), role
///   unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`;
///   `bl 0x802E1C40(r31, 0x3A)` and, when non-zero, `r31 = result + 1`;
///   virtual slot `+0x20` on `r30`; `bl 0x802E1C40` on its result;
///   `bl 0x802E1AB4(result + 1, r31)`; returns `1` when that byte compare is
///   zero, otherwise `0`.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot is called (`r3`).
/// * `text` - first key string (`r4`), advanced past its first `:`.
///
/// # Returns
/// `1` when the two tails match, otherwise `0`.
///
/// # Confidence
/// medium - every call and branch is literal; the strings being
/// `:`-separated keys is inferred from the `0x3A` search and byte compare.
pub unsafe fn match_name_suffix_800dd8c0(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Accepts a second object through its virtual `+0x0C` slot and stores it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE380`; reached from the
///   data word at `0x80319344`.
/// - Address: `0x800DE380`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x800DE3DC`; the next leaf body starts at `0x800DE3E0`.
/// - Table: slot `1` of the run at `0x80319340` (word at `0x80319344`), role
///   unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r4`, `r30 = r3`; `r3 = r31`;
///   virtual slot `+0x0C` on the second object; when the result is non-zero,
///   `stw r31,0xC(r30)` and the result is `r30 + 4`; otherwise `0`.
///
/// # Arguments
/// * `this` - container receiving the object at `+0x0C` (`r3`).
/// * `other` - object queried through its virtual `+0x0C` slot (`r4`).
///
/// # Returns
/// `this + 4` on acceptance, otherwise `0`.
///
/// # Confidence
/// medium - the virtual slot, the `+0x0C` store and both return arms are
/// literal; what the slot tests is inferred from the acceptance branch.
pub unsafe fn attach_child_800de380(this: u32, other: u32) -> u32 {
    let obj800de380 = Obj800de380::at(this as usize);
    let refused = crate::game::bases::vmethod0(other as usize, 0x0C);
    if refused == 0 {
        obj800de380.set_unk_c(other);
        this.wrapping_add(4)
    } else {
        0
    }
}

/// Forwards both register arguments to the member descriptor at `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE480`; reached from the
///   data word at `0x80319524`.
/// - Address: `0x800DE480`, extent 44 bytes, ending at the `bclr 20,0` at
///   `0x800DE4AC`; the `+0x18` sibling starts at `0x800DE4B0`.
/// - Table: slot `10` of the run at `0x803194FC` (word at `0x80319524`), role
///   unknown.
/// - Observed: `mr r5,r3` keeps the descriptor object, `mr r3,r4` makes the
///   second argument the receiver, `addi r12,r5,0x24` loads the descriptor and
///   `bl 0x802DCBFC` dispatches it; `ori r0,r0,0` is a nop; the dispatcher
///   returns its own `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r3`/`r4` (`r4`).
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - the register moves and descriptor offset are the whole body; the
/// callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_800de480(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Compares the tails of two `:`-separated strings and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DE8B0`; reached from the
///   data word at `0x80319510`.
/// - Address: `0x800DE8B0`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800DE934`; the next leaf body starts at `0x800DE940`.
/// - Table: slot `5` of the run at `0x803194FC` (word at `0x80319510`), role
///   unknown.
/// - Observed: identical instruction sequence to `0x800DD8C0`:
///   `bl 0x802E1C40(text, 0x3A)`, virtual `+0x20` on `this`, a second
///   `0x802E1C40`, then `bl 0x802E1AB4(result + 1, key)`; returns `1` when
///   the compare is zero.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot is called (`r3`).
/// * `text` - first key string (`r4`).
///
/// # Returns
/// `1` when the two tails match, otherwise `0`.
///
/// # Confidence
/// medium - the listing is byte-for-byte the same shape as `0x800DD8C0`.
pub unsafe fn match_name_suffix_800de8b0(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Reads a two-float result through a virtual `+0x14` slot and stores a triple.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E3550`; reached from the
///   data word at `0x8031B038`.
/// - Address: `0x800E3550`, extent 96 bytes, ending at the `bclr 20,0` at
///   `0x800E35B0`; the following words are zero.
/// - Table: slot `4` of the run at `0x8031B028` (word at `0x8031B038`), role
///   unknown.
/// - Observed: `stwu r1,-0x20`; saves `f31` (`stfd`/`psq_st`) and `r31`;
///   `f31 = f2`, `r31 = r3`; `r3 = r1 + 8`; `lwz r12,0(r4)` /
///   `lwz r12,0x14(r12)` / `bcctr`; then `lfs` the two output words and
///   `stfs` them at `r31 + 0`/`+4`, and `stfs f31,8(r31)`.
///
/// # Arguments
/// * `this` - destination triple (`r3`).
/// * `source` - object whose virtual `+0x14` slot fills the pair (`r4`).
/// * `scale` - third float stored at `this + 8` (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the virtual slot, the two output words and the `f2` store are
/// literal; the pair is treated as two `f32`s because the stores are `stfs`.
pub unsafe fn store_source_point_800e3550(this: u32, source: u32, scale: f32) {
    let obj800e3550 = Obj800e3550::at(this as usize);
    let mut out = platform::GuestLocal::at_frame_unwritten(8, [0f32; 2]);
    let vtable = read_u32(source as usize);
    let method = read_u32((vtable + 0x14) as usize);
    platform::call2(method as usize, out.as_mut_ptr() as u32, source);
    obj800e3550.set_unk_0(out[0]);
    obj800e3550.set_unk_4(out[1]);
    obj800e3550.set_unk_8(scale);
}

/// Frees `this` when a positive deleting flag arrives, then returns it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E3600`; reached from the
///   data word at `0x8031B028`.
/// - Address: `0x800E3600`, extent 60 bytes, ending at the `bclr 20,0` at
///   `0x800E363C`; the next leaf body starts at `0x800E3640`.
/// - Table: slot `0` of the run at `0x8031B028` (word at `0x8031B028`), role
///   unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; `cmpi r3,0` and
///   `cmpi r4,0` both guard `bl 0x802B9280`; the epilogue returns `r31`.
///
/// # Arguments
/// * `this` - object to release (`r3`), returned unchanged.
/// * `deleting` - only a positive value runs the free (`r4`).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - both comparison arms and the free call are literal; the free is
/// `operator delete` by the `(this, deleting)` calling convention.
pub unsafe fn free_object_800e3600(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Compares the tails of two `:`-separated strings and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EA5A0`; reached from the
///   data word at `0x8031B360`.
/// - Address: `0x800EA5A0`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800EA624`; the following words are zero.
/// - Table: slot `5` of the run at `0x8031B34C` (word at `0x8031B360`), role
///   unknown.
/// - Observed: the same sequence as `0x800DD8C0`/`0x800DE8B0`:
///   `bl 0x802E1C40(text, 0x3A)`, virtual `+0x20` on `this`, a second
///   `0x802E1C40`, then `bl 0x802E1AB4(result + 1, key)`; returns `1` when
///   the compare is zero.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot is called (`r3`).
/// * `text` - first key string (`r4`).
///
/// # Returns
/// `1` when the two tails match, otherwise `0`.
///
/// # Confidence
/// medium - the listing is the same shape as the other `0x3A`-key bodies here.
pub unsafe fn match_name_suffix_800ea5a0(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Destroys 64 embedded 0x18-byte records, then frees `this` if asked.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F3500`; reached from the
///   data word at `0x8031BE28`.
/// - Address: `0x800F3500`, extent 148 bytes, ending at the `bclr 20,0` at
///   `0x800F3594`; the following words are zero.
/// - Table: slot `0` of the run at `0x8031BE28` (word at `0x8031BE28`), role
///   unknown.
/// - Observed: `stwu r1,-0x20`; null gate on `r3`; `stw 0x8032BE20,0(r3)`
///   installs a vtable; a 64-iteration loop reads the word at
///   `this + i*0x18 + 0x15F24` and, when non-zero, calls
///   `0x800F5A80(this + i*0x18 + 0x15F18)`; after the loop a positive `r4`
///   runs `bl 0x802B9280(this)`; returns `this`.
///
/// # Arguments
/// * `this` - owning object, or zero to return immediately (`r3`).
/// * `deleting` - positive to free the allocation (`r4`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the vtable word, the `0x18` stride, the 64 bounds and both calls
/// are literal; that the records are destructed children is inferred from the
/// vtable install and the per-record call.
pub unsafe fn destroy_object_800f3500(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8031_BE20);
        let mut index = 0u32;
        while index < 64 {
            let entry = this
                .wrapping_add(0x15F18)
                .wrapping_add(index.wrapping_mul(0x18));
            let present = read_u32(
                this.wrapping_add(0x15F24)
                    .wrapping_add(index.wrapping_mul(0x18)) as usize,
            );
            if present != 0 {
                platform::call1(0x800F_5A80, entry);
            }
            index += 1;
        }
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Feeds two float pairs to `0x800DB590`, runs the `+0x0C` virtual slot, and
/// stores the length of the `+0x24` vector.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DB4A0`.
/// - Address: `0x800DB4A0`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x800DB524`; the following words are zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`; no data word
///   names this start.
/// - Observed: `stwu r1,-0x20`; saves `r31`; `r31 = r3`, `[r3+4] = r4`;
///   copies `r5`'s two floats to `r1+0x10` and `r6`'s two floats to `r1+8`;
///   `bl 0x800DB590(this, r1+0x10, r1+8)`, which writes `+0x4C..+0x58`;
///   `lwz r12,0(r31)` / `lwz r12,0x0C(r12)` / `bcctr`; loads `+0x24`/`+0x28`,
///   `fmuls` each by itself, `fadds` them, `bl 0x802BE470`, and `stfs` the
///   result at `+0x34`.
///
/// # Arguments
/// * `this` - object that owns the vector and the `+0x0C` virtual slot (`r3`).
/// * `arg4` - word stored at `this + 4` (`r4`).
/// * `first` - pointer to the first two-float pair (`r5`).
/// * `second` - pointer to the second two-float pair (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the call order, the stack slots, the virtual slot and the squared
/// sum are literal; the two pairs are treated as `f32` because the copies and
/// the callee's stores are `lfs`/`stfs`.
pub unsafe fn init_ride_point_800db4a0(this: u32, arg4: u32, first: u32, second: u32) {
    let first_view = Obj800db4a0::at(first as usize);
    let second_view = Obj800db4a0Second::at(second as usize);
    let d_ride2_point = DRide2Point::at(this as usize);
    d_ride2_point.set_unk_4(arg4);
    let mut pair_a = platform::GuestLocal::at_frame(
        0x10,
        [
            first_view.unk_0(),
            first_view.unk_4(),
        ],
    );
    let mut pair_b = platform::GuestLocal::at_frame(
        8,
        [
            second_view.unk_0(),
            second_view.unk_4(),
        ],
    );
    platform::call3(
        0x800D_B590,
        this,
        pair_a.as_mut_ptr() as u32,
        pair_b.as_mut_ptr() as u32,
    );
    let vtable = d_ride2_point.vtable() as usize;
    let slot = read_u32(vtable + 0x0C) as usize;
    platform::call1(slot, this);
    let x = d_ride2_point.unk_24();
    let y = d_ride2_point.unk_28();
    let xx = platform::fmuls(x as f64, x as f64);
    let yy = platform::fmuls(y as f64, y as f64);
    let sum = platform::fadds(xx as f64, yy as f64);
    let length = crate::platform::guest_fn!(0x802B_E470, fn(f32) -> f32)(sum);
    d_ride2_point.set_length(length);
}

/// Copies a short descriptor payload into `this`, or appends a virtual result
/// to the `+0x04` array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DECE0`.
/// - Address: `0x800DECE0`, extent 180 bytes, ending at the `bclr 20,0` at
///   `0x800DED90`; the following words are zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x10`; saves `r31`/`r30`; if `[r5+8] != 0`, writes
///   `0x20202020` at `this+0x10`, takes `r31 = [r5+0x0C]`, measures it with
///   `bl 0x802DC69C`, then `bl 0x80004364(this+0x10, r31, min(length,4))`;
///   otherwise loads `r3 = [this]`, `r5 = [this+0x10]`, and calls virtual slot
///   `+0x0C` with `(r3, r4, r5)`; the returned word is stored into the array
///   at `[this+4]` when `[this+0x0C] < [this+8]`, and that index is bumped.
///
/// # Arguments
/// * `this` - owning object (`r3`).
/// * `arg4` - forwarded unchanged as the virtual call's `r4`.
/// * `desc` - descriptor; `+8` selects the copy path and `+0x0C` is the source
///   string.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, store, bound and call target is literal; the virtual
/// slot's second argument (`r5`) is the four-byte payload word, while `r4` is
/// passed through because the body never sets it.
pub unsafe fn set_tag_text_or_append_value_800dece0(this: u32, arg4: u32, desc: u32) {
    let desc_view = Obj800dece0::at(desc as usize);
    let obj800dece0 = Obj800dece0::at(this as usize);
    if desc_view.capacity() != 0 {
        let source = desc_view.count();
        obj800dece0.set_tag_text(0x2020_2020);
        let length = platform::call1(0x802D_C69C, source);
        let count = if (length as i32) > 4 { 4 } else { length };
        platform::call3(0x8000_4364, this.wrapping_add(0x10), source, count);
    } else {
        let target = obj800dece0.target();
        let vtable = read_u32(target as usize) as usize;
        let slot = read_u32(vtable + 0x0C) as usize;
        let value = platform::call3(slot, target, arg4, obj800dece0.tag_text());
        let index = obj800dece0.count();
        let capacity = obj800dece0.capacity();
        if index < capacity {
            let base = obj800dece0.values();
            platform::write_u32(base.wrapping_add(index << 2) as usize, value);
            obj800dece0.set_count(index + 1);
        }
    }
}

/// Dispatches a spawn request and adds the index to a per-entry counter.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E2410`.
/// - Address: `0x800E2410`, extent 148 bytes, ending at the `bclr 20,0` at
///   `0x800E24A0`; the following words are zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x10`; `r3 = r4` (the incoming `r3` is unused);
///   `r4 = [0x802F2FA8 + r5*4]`, `r5 = r6`, `r6 = 0`, then
///   `bl 0x800B3540`; if `[0x8042A1C8]` and its `+0x11E8` record are non-zero,
///   `r0 = [0x80354E60 + r6*4] << 2`, and `[record + 0x2C4] += r5 + 1`.
///
/// # Arguments
/// * `_this` - unused entry `r3`; the body overwrites it with `r4`.
/// * `object` - first word handed to `0x800B3540` (`r4`).
/// * `index` - table index and the value added to the counter (`r5`).
/// * `value` - third argument to `0x800B3540` and the counter table index
///   (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - both tables, the global chain, the shift and the counter update
/// are literal; the callee's text/row roles come from its own body.
pub unsafe fn create_small_score_and_tally_800e2410(_this: u32, object: u32, index: u32, value: u32) {
    let entry = Dat802f2fa8::at(0x802F_2FA8).unk_0_by_4(index as usize);
    platform::call4(0x800B_3540, object, entry, value, 0);
    let manager = read_u32(0x8042_A1C8usize);
    if manager != 0 {
        let record = read_u32(manager.wrapping_add(0x11E8) as usize);
        if record != 0 {
            let offset = Dat80354e60::at(0x8035_4E60).unk_0_by_4(value as usize) << 2;
            let counter_at = record.wrapping_add(offset).wrapping_add(0x2C4);
            let counter = read_u32(counter_at as usize);
            write_u32(counter_at as usize, counter.wrapping_add(index).wrapping_add(1));
        }
    }
}

/// Walks the scene table and rejects it when a checked node is absent.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E3710`.
/// - Address: `0x800E3710`, extent 176 bytes, ending at the `bclr 20,0` at
///   `0x800E37BC`; the next start at `0x800E37C0` is another `blr`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x20`; `r31 = 0x800E3640(byte at 0x8042A068)`;
///   the outer loop reads the `u16` count at `[r31]`, then each eight-byte
///   entry at `[r31+4] + i*8`; only entries whose first `u16` is `3` are
///   checked; their `+2` `u16` is a count and `+4` a `u16` array pointer, walked
///   backwards while `bl 0x8008F610(word)` is non-zero; any zero returns `0`;
///   finishing all entries returns `1`.
///
/// # Arguments
/// None - the index is read from the SDA byte.
///
/// # Returns
/// `1` when every checked node is present, otherwise `0`.
///
/// # Confidence
/// medium - the table stride, the kind test, the backwards walk and both
/// returns are literal; the table's role as a scene node list is inferred from
/// the neighbouring `0x800E3640`/`0x800E36xx` readers.
pub unsafe fn check_entries_ready_800e3710() -> u32 {
    let table = platform::call1(
        0x800E_3640,
        platform::read_u8(0x8042_A068usize) as u32,
    );
    let table_view = Obj800e3710Table::at(table as usize);
    let mut outer = 0u32;
    let mut offset = 0u32;
    loop {
        let count = table_view.unk_0() as u32;
        if outer >= count {
            return 1;
        }
        let entry = table_view.unk_4().wrapping_add(offset);
        let entry_view = Obj800e3710::at(entry as usize);
        if entry_view.unk_0() == 3 {
            let count = entry_view.unk_2() as i32;
            let data = entry_view.unk_4();
            let mut index = count - 1;
            while index >= 0 {
                let at = data.wrapping_add((index as u32) << 1);
                if platform::call1(0x8008_F610, platform::read_u16(at as usize) as u32) == 0 {
                    return 0;
                }
                index -= 1;
            }
        }
        offset = offset.wrapping_add(8);
        outer += 1;
    }
}

/// Resolves a key through `0x80168400`/`0x8023B200` and hands it to a four-arg
/// helper.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E78E0`.
/// - Address: `0x800E78E0`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x800E7964`; the following words are zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x20`; saves `r31`/`r30`/`r29`/`r28`; `r28 = r3`,
///   `r29 = r4`, `r30 = r5`, `r31 = r6`; `bl 0x80168400(r29)`, stores the
///   result at `r1+8`, `bl 0x8023B200(r1+8, r30)`; when the result is non-zero
///   takes `r5 = [result+0x0C]`, otherwise `r5 = 0`; then
///   `bl 0x800E7880(r28, r29, r5, r31)`.
///
/// # Arguments
/// * `this` - first argument to the four-arg helper (`r3`).
/// * `object` - object whose key is resolved (`r4`).
/// * `name` - second key word (`r5`).
/// * `mode` - fourth argument to the helper (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all four saved registers, both helper calls and the `+0x0C` load
/// are literal; the key/name roles are inferred from the two shared helpers.
pub unsafe fn get_node_pos_by_name_800e78e0(this: u32, object: u32, name: u32, mode: u32) {
    let handle = platform::call1(0x8016_8400, object);
    let mut key = platform::GuestLocal::at_frame(8, handle);
    let found = platform::call2(0x8023_B200, key.as_mut_ptr() as u32, name);
    let index = if found != 0 {
        read_u32(found.wrapping_add(0x0C) as usize)
    } else {
        0
    };
    platform::call4(0x800E_7880, this, object, index, mode);
}

/// Forwards a key word plus two floats through three transform helpers.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E7970`.
/// - Address: `0x800E7970`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x800E79EC`; the next body starts at `0x800E79F0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x30`; saves `f31`/`f30` and `r31`/`r30`;
///   `f30 = f1`, `f31 = f2`, `r31 = r4`, `r30 = r3`; stores `[r5]` at `r1+8`;
///   `bl 0x801651F0(r31, r30, r1+8, r6)`; then
///   `bl 0x80169F80(f30, r30, r31)` and `bl 0x801680E0(f31, r31)`.
///
/// # Arguments
/// * `this` - first transform object (`r3`).
/// * `dst` - second transform object (`r4`).
/// * `packed` - address of one key word (`r5`).
/// * `arg6` - fourth argument of `0x801651F0`, passed through (`r6`).
/// * `f1` - first scale (`f1`).
/// * `f2` - second scale (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the three calls and both scale registers are literal; `r6` is
/// forwarded because the body never writes it but `0x801651F0` reads it.
pub unsafe fn set_model_chr_anim_and_rate_800e7970(
    this: u32,
    dst: u32,
    packed: u32,
    arg6: u32,
    f1: f32,
    f2: f32,
) {
    let mut word = platform::GuestLocal::at_frame(8, read_u32(packed as usize));
    platform::call4(
        0x8016_51F0,
        dst,
        this,
        word.as_mut_ptr() as u32,
        arg6,
    );
    crate::platform::guest_fn!(0x8016_9F80, fn(f32, u32, u32) -> u32)(f1, this, dst);
    crate::platform::guest_fn!(0x8016_80E0, fn(f32, u32) -> u32)(f2, dst);
}

/// Runs the `+0x10` virtual slot over the node list when its frame token
/// changed.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E8D30`.
/// - Address: `0x800E8D30`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800E8DB0`; the following words are zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: `stwu r1,-0x20`; `r30 = r3`; `bl 0x8016A5D0()`; if the token
///   equals `[this+0x14]` return; otherwise `r31 = [this+0x1C] + [this+0x20]`,
///   `r30 = [this+0x24]`, and for each node call the virtual `+0x10` slot on
///   `node+4` (vtable at `[node+4]`), advancing with `[node+0x54]`.
///
/// # Arguments
/// * `this` - object with the frame token and node list (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the token call, the equality gate, the list bounds and the
/// `+0x54` link are literal; the slot's role is unknown.
pub unsafe fn update_node_list_if_heap_changed_800e8d30(this: u32) {
    let obj800e8d30 = Obj800e8d30::at(this as usize);
    let token = crate::platform::guest_fn!(0x8016_A5D0, fn() -> u32)();
    if obj800e8d30.unk_14() != token {
        let base = obj800e8d30.unk_1c();
        let count = obj800e8d30.unk_20();
        let mut node = obj800e8d30.unk_24();
        let end = base.wrapping_add(count) as i32;
        let mut index = 0i32;
        while index < end {
            let vtable = read_u32(node.wrapping_add(4) as usize) as usize;
            let slot = read_u32(vtable + 0x10) as usize;
            platform::call1(slot, node.wrapping_add(4));
            node = read_u32(node.wrapping_add(0x54) as usize);
            index += 1;
        }
    }
}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DAF20`.
/// - Address: `0x800DAF20`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800DAF20`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is an
///   unconditional `b` that ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800daf20() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DBF40`.
/// - Address: `0x800DBF40`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800DBF40`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is an
///   unconditional `b` that ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800dbf40() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DFDCC`.
/// - Address: `0x800DFDCC`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800DFDCC`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is a conditional
///   `bc` that ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800dfdcc() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E35F8`.
/// - Address: `0x800E35F8`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800E35F8`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is a conditional
///   `bc` that ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800e35f8() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E37C0`.
/// - Address: `0x800E37C0`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800E37C0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is the `blr`
///   that ends `0x800E3710`.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800e37c0() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E82C0`.
/// - Address: `0x800E82C0`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800E82C0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is a conditional
///   `bc` that ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800e82c0() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E901C`.
/// - Address: `0x800E901C`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800E901C`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is a `bdnz` that
///   ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800e901c() {}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EB5BC`.
/// - Address: `0x800EB5BC`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800EB5BC`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v06.tsv`.
/// - Observed: only `blr` (`0x4E800020`); the preceding word is a `bdnz` that
///   ends the previous body.
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800eb5bc() {}

// ---------------------------------------------------------------------------
// Slice `work/phase15/v2/v05.tsv` - unreferenced `.text` starts, lane P75.
// The addresses below are the standard-prologue/empty-leaf candidates in
// `0x800C1580..0x800D8960`; each is reached by no data word, has no
// `functions.tsv` row and is staged here without a ledger row.
// ---------------------------------------------------------------------------

/// Advances a float-driven direction/step state, choosing one of three
/// `0x800C4xxx` step helpers from the sign and the `+0x64` angle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5080`.
/// - Address: `0x800C5080`, extent 288 bytes, ending at the `bclr 20,0` at
///   `0x800C519C`; the next word is the `stwu r1` of `0x800C51A0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it, so its caller is unknown.
/// - Observed: `f31 = f1`; saves `+0x40`/`+0x44` and the `+0x64` halfword;
///   `bl 0x800C4F50(this, f1)`; then `0x800C18B0(this)`. Non-zero swaps
///   `+0x40`/`+0x44`, negates `+0x38`/`+0x3C` and restores the halfword. Zero
///   reads the signed `+0x64`: below zero adds/subtracts `f1` around
///   `+0x50`/`+0x54`, shifts by `16.0`, stores `0.0`/`+0x60`, and calls
///   `0x800C4D50(this, &pair, 1)`; at `0x4000` and above it negates `+0x60`
///   into `+0x38`, stores `0.0` in `+0x3C` and calls
///   `0x800C4E50(this, this+0x50, 1)`; in between it does nothing.
///
/// # Arguments
/// * `this` - state object (`r3`) whose `+0x38..+0x64` fields are updated.
/// * `step` - distance added to or subtracted from the position (`f1`).
/// * `rate` - factor `0x800C4F50` applies to `+0x60` (`f2`, passed on untouched).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, offset and constant (`16.0`, `0.0`) is literal; the
/// three helpers' roles are inferred from their identical `(this, pair, flag)`
/// shape and the shared `+0x50`/`+0x54` pair.
pub unsafe fn step_line_circle_lower_right_upper_left_800c5080(this: u32, step: f32, rate: f32) {
    let d_line_mng = DLineMng::at(this as usize);
    let x = d_line_mng.unk_40();
    let y = d_line_mng.unk_44();
    let halfword = d_line_mng.unk_64();
    // observed: `f2` is never set before this `bl`; `0x800C4F50` multiplies `+0x60` by it.
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32, f32));
    clock(this, step, rate);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = d_line_mng.unk_38();
        let dy = d_line_mng.unk_3c();
        d_line_mng.set_unk_40(x);
        d_line_mng.set_unk_44(y);
        d_line_mng.set_unk_64(halfword);
        d_line_mng.set_unk_38(-dx);
        d_line_mng.set_unk_3c(-dy);
        return;
    }
    let angle = d_line_mng.unk_64() as i16;
    if angle < 0 {
        let px = d_line_mng.unk_50();
        let py = d_line_mng.unk_54();
        let nx = px + step - 16.0;
        let ny = py - step + 16.0;
        d_line_mng.set_unk_38(0.0);
        d_line_mng.set_unk_3c(d_line_mng.unk_60());
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4D50, this, pair.as_ptr() as u32, 1);
    } else if angle >= 0x4000 {
        let value = d_line_mng.unk_60();
        d_line_mng.set_unk_38(-value);
        d_line_mng.set_unk_3c(0.0);
        platform::call3(0x800C_4E50, this, this.wrapping_add(0x50), 1);
    }
}

/// Same `+0x64` direction/step state as [`step_line_circle_lower_right_upper_left_800c5080`], but the bands are
/// shifted by `0x8000` and the two helpers receive flag `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C52E0`.
/// - Address: `0x800C52E0`, extent 296 bytes, ending at the `bclr 20,0` at
///   `0x800C5404`; two zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: same prologue and `0x800C4F50`/`0x800C18B0` pair as
///   [`step_line_circle_lower_right_upper_left_800c5080`]. Non-zero again swaps `+0x40`/`+0x44` and negates the
///   direction. Zero tests `(angle + 0x8000)` as a halfword: below zero (the
///   non-negative angles) negates `+0x60` into `+0x3C`, writes `0.0` to
///   `+0x38` and calls `0x800C4E50(this, this+0x50, 0)`; the other side is a
///   no-op unless `angle + 0x4000` is non-negative, where it calls
///   `0x800C4D50(this, &pair, 0)` after the same `16.0` shift.
///
/// # Arguments
/// * `this` - state object (`r3`) whose `+0x38..+0x64` fields are updated.
/// * `step` - step distance (`f1`).
/// * `rate` - factor `0x800C4F50` applies to `+0x60` (`f2`, passed on untouched).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - literal branches and constants; the `0x8000`/`0x4000` bands are
/// transcribed exactly, not normalised.
pub unsafe fn step_line_circle_shifted_lower_right_upper_left_800c52e0(this: u32, step: f32, rate: f32) {
    let d_line_mng = DLineMng::at(this as usize);
    let x = d_line_mng.unk_40();
    let y = d_line_mng.unk_44();
    let halfword = d_line_mng.unk_64();
    // observed: `f2` is never set before this `bl`; `0x800C4F50` multiplies `+0x60` by it.
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32, f32));
    clock(this, step, rate);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = d_line_mng.unk_38();
        let dy = d_line_mng.unk_3c();
        d_line_mng.set_unk_40(x);
        d_line_mng.set_unk_44(y);
        d_line_mng.set_unk_64(halfword);
        d_line_mng.set_unk_38(-dx);
        d_line_mng.set_unk_3c(-dy);
        return;
    }
    let angle = d_line_mng.unk_64() as i16;
    if angle.wrapping_add(-0x8000) >= 0 {
        if angle.wrapping_add(0x4000) < 0 {
            return;
        }
        let px = d_line_mng.unk_50();
        let py = d_line_mng.unk_54();
        let nx = px + step - 16.0;
        let ny = py - step + 16.0;
        d_line_mng.set_unk_38(d_line_mng.unk_60());
        d_line_mng.set_unk_3c(0.0);
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4D50, this, pair.as_ptr() as u32, 0);
    } else {
        let value = d_line_mng.unk_60();
        d_line_mng.set_unk_38(0.0);
        d_line_mng.set_unk_3c(-value);
        platform::call3(0x800C_4E50, this, this.wrapping_add(0x50), 0);
    }
}

/// Third `+0x64` direction/step variant, using the `0x800C4C50`/`0x800C4B50`
/// helpers and a `0x4000` band around zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C5410`.
/// - Address: `0x800C5410`, extent 308 bytes, ending at the `bclr 20,0` at
///   `0x800C5540`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: saves `+0x40`/`+0x44`/`+0x64`, calls `0x800C4F50(this, f1)`
///   and `0x800C18B0(this)`, and swaps/negates exactly like
///   [`step_line_circle_lower_right_upper_left_800c5080`] when the second call is non-zero. Zero uses
///   `(angle + 0x4000)`: below zero calls `0x800C4C50(this, &pair, 0)` with
///   the pair at `r1+0x10`; at or above zero, negative angles do nothing and
///   non-negative angles write `0.0`/`+0x60`, shift `+0x50` by `step` and
///   `16.0`, and call `0x800C4B50(this, &pair, 0)` with the pair at `r1+8`.
///
/// # Arguments
/// * `this` - state object (`r3`) whose `+0x38..+0x64` fields are updated.
/// * `step` - step distance (`f1`).
/// * `rate` - factor `0x800C4F50` applies to `+0x60` (`f2`, passed on untouched).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - literal branches, stack slots and constants; the helper roles are
/// inferred from the shared `(this, pair, flag)` shape.
pub unsafe fn step_line_circle_lower_left_upper_right_800c5410(this: u32, step: f32, rate: f32) {
    let d_line_mng = DLineMng::at(this as usize);
    let x = d_line_mng.unk_40();
    let y = d_line_mng.unk_44();
    let halfword = d_line_mng.unk_64();
    // observed: `f2` is never set before this `bl`; `0x800C4F50` multiplies `+0x60` by it.
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32, f32));
    clock(this, step, rate);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = d_line_mng.unk_38();
        let dy = d_line_mng.unk_3c();
        d_line_mng.set_unk_40(x);
        d_line_mng.set_unk_44(y);
        d_line_mng.set_unk_64(halfword);
        d_line_mng.set_unk_38(-dx);
        d_line_mng.set_unk_3c(-dy);
        return;
    }
    let angle = d_line_mng.unk_64() as i16;
    if angle.wrapping_add(0x4000) < 0 {
        let py = d_line_mng.unk_54();
        let value = d_line_mng.unk_60();
        let ny = py - step + 16.0;
        d_line_mng.set_unk_38(value);
        d_line_mng.set_unk_3c(0.0);
        let pair = platform::GuestLocal::at_frame(0x10, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, d_line_mng.unk_50());
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4C50, this, pair.as_ptr() as u32, 0);
    } else if angle >= 0 {
        let px = d_line_mng.unk_50();
        let value = d_line_mng.unk_60();
        let nx = px + step - 16.0;
        d_line_mng.set_unk_38(0.0);
        d_line_mng.set_unk_3c(value);
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, d_line_mng.unk_54());
        platform::call3(0x800C_4B50, this, pair.as_ptr() as u32, 0);
    }
}

/// Builds a 100-byte stack name from two fixed prefixes plus `name`, then
/// hands it to `0x80006B60(this+0xAC, buffer, 0)`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C8CC0`.
/// - Address: `0x800C8CC0`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x800C8D5C`; the next word is the `stwu r1` of `0x800C8D60`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `0x800046B4(r1+8, 0, 100)` clears the buffer; three
///   `0x802E1A68` appends with limit `99` use the SDA strings at
///   `0x80427C00` and `0x80427BF8`, then `r4` (`name`); `r3 = this+0xAC`,
///   `r4 = buffer`, `r5 = 0` and `bl 0x80006B60`. A zero result returns `0`;
///   otherwise `this+0xAC` is stored at `this+0x84` and `1` is returned.
///
/// # Arguments
/// * `this` - object (`r3`) whose `+0xAC` name is registered.
/// * `name` - final path component appended to the buffer (`r4`).
///
/// # Returns
/// `1` when `0x80006B60` succeeds, otherwise `0`.
///
/// # Confidence
/// medium - every call, limit and offset is literal; the two SDA blobs read as
/// `"US/"` and `"Layo..."`, so they are path prefixes.
pub unsafe fn request_layout_archive_by_name_800c8cc0(this: u32, name: u32) -> u32 {
    let obj800c8cc0 = Obj800c8cc0::at(this as usize);
    let buffer = platform::GuestLocal::at_frame(0x08, [0u8; 100]);
    platform::call3(0x8000_46B4, buffer.as_ptr() as u32, 0, 100);
    platform::call3(0x802E_1A68, buffer.as_ptr() as u32, 0x8042_7C00, 99);
    platform::call3(0x802E_1A68, buffer.as_ptr() as u32, 0x8042_7BF8, 99);
    platform::call3(0x802E_1A68, buffer.as_ptr() as u32, name, 99);
    let result = platform::call3(
        0x8000_6B60,
        this.wrapping_add(0xAC),
        buffer.as_ptr() as u32,
        0,
    );
    if result == 0 {
        0
    } else {
        obj800c8cc0.set_unk_84(this.wrapping_add(0xAC));
        1
    }
}

/// Emits four vertex triples to the GX FIFO, filling the second half with
/// constant `0.0`/`1.0` attribute words when `flag` is non-zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CAE70`.
/// - Address: `0x800CAE70`, extent 344 bytes, ending at the `bclr 20,0` at
///   `0x800CAFC4`; two zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `0x801C5570(0x80, 0, 4)`, then `stfs` to `0xCC018000-0x8000`
///   (`0xCC008000`) writes `this+0x0..0x2C` four times three floats. With
///   `r4 == 0` those are the straight triples; otherwise each triple is
///   followed by two constants read from `r2-0x6738` (`0.0`) and
///   `r2-0x6720` (`1.0`) in the order `0,0`, `0,1`, `1,1`, `1,0`.
///
/// # Arguments
/// * `this` - record holding twelve floats at `+0x00..+0x2F` (`r3`).
/// * `flag` - non-zero selects the constant-padded form (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every FIFO store and constant is literal; the ten GX FIFO stores
/// are not compared by the lockstep gate, so this body's evidence is the
/// listing alone. What the primitive `0x80` and the extra attribute words mean
/// is not settled.
pub unsafe fn draw_quad_800cae70(this: u32, flag: u32) {
    let obj800cae70 = Obj800cae70::at(this as usize);
    platform::call3(0x801C_5570, 0x80, 0, 4);
    platform::write_f32(0xCC00_8000, obj800cae70.unk_0());
    platform::write_f32(0xCC00_8000, obj800cae70.unk_4());
    platform::write_f32(0xCC00_8000, obj800cae70.unk_8());
    if flag == 0 {
        platform::write_f32(0xCC00_8000, obj800cae70.unk_c());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_10());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_14());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_18());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_1c());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_20());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_24());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_28());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_2c());
    } else {
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, obj800cae70.unk_c());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_10());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_14());
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, obj800cae70.unk_18());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_1c());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_20());
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, obj800cae70.unk_24());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_28());
        platform::write_f32(0xCC00_8000, obj800cae70.unk_2c());
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, 0.0);
    }
}

/// Runs this object's virtual `+0x20` slot, brackets a virtual `+0xC` call
/// with two `0x802D2F20`/`0x802D2F80` ordering calls, and restores them.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CB810`.
/// - Address: `0x800CB810`, extent 144 bytes, ending at the `bclr 20,0` at
///   `0x800CB89C`; the next word is the `stwu r1` of `0x800CB8A0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `bcctr 20,0` (LK=1) through `*(this)+0x20` with `this` in `r3`;
///   `0x802D2F20(0)` and `0x802D2F80(1)`; then the object at `this+0xC` is
///   called through its `+0xC` slot with `r4 = 1`, `f1 = this+0x10` and
///   `r5 = this+0x14` (byte); finally `0x802D2F80` and `0x802D2F20` receive
///   the saved results masked to eight bits.
///
/// # Arguments
/// * `this` - object (`r3`) with a `+0xC` child object and `+0x10` float.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every slot, register and mask is literal; the `+0x14` byte's role
/// and the point of the two ordering calls are inferred.
pub unsafe fn draw_child_alpha_only_800cb810(this: u32) {
    let obj800cb810 = Obj800cb810::at(this as usize);
    let _ = crate::game::bases::vmethod0(this as usize, 0x20);
    let first = platform::call1(0x802D_2F20, 0);
    let second = platform::call1(0x802D_2F80, 1);
    let child = obj800cb810.child();
    let value = obj800cb810.unk_10();
    let byte = obj800cb810.unk_14();
    let vtable = platform::read_u32(child as usize);
    let method = platform::read_u32(vtable as usize + 0x0C);
    let call = crate::platform::guest_fn!(method as usize, fn(u32, u32, f32, u32) -> u32);
    let _ = call(child, 1, value, byte as u32);
    let _ = platform::call1(0x802D_2F80, second & 0xFF);
    let _ = platform::call1(0x802D_2F20, first & 0xFF);
}

/// Empty leaf: returns immediately.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CDEC0`.
/// - Address: `0x800CDEC0`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800CDEC0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; the preceding
///   word is zero and the following words are code.
/// - Observed: only `blr` (`0x4E800020`).
///
/// # Arguments
/// None - the leaf reads no registers.
///
/// # Returns
/// Nothing; `r3` is left unchanged.
///
/// # Confidence
/// high - the whole body is the single `blr` word.
pub unsafe fn noop_800cdec0() {}

/// Fills this object's first `0x14` bytes from a `0x3B0`-byte record selected
/// by `index`, then marks it initialised.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0030`.
/// - Address: `0x800D0030`, extent 204 bytes, ending at the `bclr 20,0` at
///   `0x800D00F8`; the next word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: returns immediately when `this+0x18` is non-zero; otherwise
///   `index * 944` indexes the pointer at `0x80429E98`, and a record whose
///   `+0x2C` word is zero becomes null (the call still receives it);
///   `0x8008E3D0(record, arg2)` supplies five words copied to
///   `this+0x00..+0x10`; stores bytes `index` at `+0x09`, `arg2` at `+0x0A`,
///   `1` at `+0x18`/`+0x19`, `0` at `+0x1A`, a zero halfword at `+0x1C`, and
///   `arg3` at `+0x20`.
///
/// # Arguments
/// * `this` - object (`r3`) whose header is filled.
/// * `index` - record index (`r4`), also stored at `+0x09`.
/// * `arg2` - second argument of the lookup (`r5`), also stored at `+0x0A`.
/// * `arg3` - word stored at `+0x20` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all offsets, the `944` stride and the null substitution are
/// literal; the record's meaning is inferred from the successful path only.
pub unsafe fn init_record_cursor_800d0030(this: u32, index: u32, arg2: u32, arg3: u32) {
    let record_cursor = RecordCursor::at(this as usize);
    if record_cursor.initialised() != 0 {
        return;
    }
    let base = platform::read_u32(0x8042_9E98);
    let record_address = base.wrapping_add(index.wrapping_mul(944));
    let record_address_view = DCdFile::at(record_address as usize);
    let record = if record_address_view.areas() == 0 {
        0
    } else {
        record_address
    };
    let source = platform::call2(0x8008_E3D0, record, arg2);
    let source_view = Obj800d0030::at(source as usize);
    record_cursor.set_unk_4(source_view.unk_4());
    record_cursor.set_unk_0(source_view.unk_0());
    record_cursor.set_unk_c(source_view.unk_c());
    record_cursor.set_unk_8(source_view.unk_8());
    record_cursor.set_unk_10(source_view.unk_10());
    record_cursor.set_index(index as u8);
    record_cursor.set_selector(arg2 as u8);
    record_cursor.set_initialised(1);
    record_cursor.set_unk_1a(0);
    record_cursor.set_unk_19(1);
    record_cursor.set_unk_1c(0);
    record_cursor.set_unk_20(arg3);
}

/// Applies a scene/slot selection: either starts a slot through
/// `0x80102690` or finds an actor and drives the four-slot managers.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0100`.
/// - Address: `0x800D0100`, extent 368 bytes, ending at the `bclr 20,0` at
///   `0x800D026C`; `0x800D0270` starts a different leaf.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: sets `0x0F` in `0x80429CF8`; calls `0x800B0DB0` with `1` when
///   the word at `0x8042A204` is `4`, otherwise with `this+0x20`. When
///   `this+0x12` is non-zero it clears `0x8042900C` and calls
///   `0x80102690(mode, 0x8042A24E byte, 0)`. Otherwise it looks up
///   `this+0x09` in the `944`-stride table at `0x80429E98`, calls
///   `0x8008E3D0(record, this+0x0A)`, writes `this+0x14` as `0`, `1` or `2`
///   from the `0x8042B3D6`/`0x8042B3D7` bytes, calls
///   `0x8008E5C0`/`0x8008E5F0` with the found byte at `+0x0D`, forwards their
///   results to `0x8006A240`/`0x8006A260`, stores a packed word in
///   `0x8042A4A8`, marks `this+0x1A = 1`, sets `0x8042900C = 3`, and calls
///   `0x800E1E60(5, packed, 0)`.
///
/// # Arguments
/// * `this` - controller (`r3`) whose `+0x09`/`+0x0A`/`+0x12`/`+0x14`/
///   `+0x1A`/`+0x20` fields are read or written.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, SDA address, mask and store is literal; the actor and
/// scene meanings are inferred from the neighbouring `0x800D0xxx` bodies.
pub unsafe fn apply_selected_destination_as_next_scene_800d0100(this: u32) {
    let record_cursor = RecordCursor::at(this as usize);
    let flags = platform::read_u8(0x8042_9CF8);
    platform::write_u8(0x8042_9CF8, flags | 0x0F);
    let scene = platform::read_u32(0x8042_A204);
    let controller = platform::read_u32(0x8042_A1C8);
    let controller_view = Obj800d0100::at(controller as usize);
    let mode_byte = controller_view.mode();
    if scene == 4 {
        let _ = platform::call1(0x800B_0DB0, 1);
    } else {
        let _ = platform::call1(0x800B_0DB0, record_cursor.unk_20());
    }
    if record_cursor.unk_12() != 0 {
        platform::write_u32(0x8042_900C, 0);
        let _ = platform::call3(
            0x8010_2690,
            mode_byte as u32,
            platform::read_u8(0x8042_A24E) as u32,
            0,
        );
        return;
    }
    let index = record_cursor.index();
    let base = platform::read_u32(0x8042_9E98);
    let record_address = base.wrapping_add((index as u32).wrapping_mul(944));
    let record_address_view = DCdFile::at(record_address as usize);
    let record = if record_address_view.areas() == 0 {
        0
    } else {
        record_address
    };
    let found = platform::call2(0x8008_E3D0, record, record_cursor.selector() as u32);
    let found_view = Obj800d0030::at(found as usize);
    // observed: `+0x9` and `found+0xD` are loaded again at each use
    // (0x800D01B4, 0x800D01CC, 0x800D01F0, 0x800D0204), after the `+0x14`
    // store and the calls, so an overlapping `found` reads what they wrote.
    if controller_view.index() as u32 == record_cursor.index() as u32 {
        if found_view.unk_d() as u32 == controller_view.unk_120f() as u32 {
            record_cursor.set_unk_14(2);
        } else {
            record_cursor.set_unk_14(1);
        }
    } else {
        record_cursor.set_unk_14(0);
    }
    let active = platform::call2(0x8008_E5C0, record, found_view.unk_d() as u32) & 0xFF;
    let _ = platform::call1(0x8006_A240, active);
    let low = platform::call2(0x8008_E5F0, record, found_view.unk_d() as u32);
    let _ = platform::call1(0x8006_A260, low & 0x0F);
    let slot = platform::read_u32(0x8042_A4A8);
    let _ = platform::call2(0x8019_D470, slot, (low >> 4) & 0x0F);
    record_cursor.set_unk_1a(1);
    let packed = (record_cursor.selector() as u32 & !0x0F00)
        | (((record_cursor.index() & 0x0F) as u32) << 8);
    platform::write_u32(0x8042_900C, 3);
    let _ = platform::call3(0x800E_1E60, 5, packed, 0);
}

/// Allocates a 36-byte node, links it into the list at `0x80429FD0`, and fills
/// it from a three-float vector and three scalar arguments.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D03A0`.
/// - Address: `0x800D03A0`, extent 200 bytes, ending at the `bclr 20,0` at
///   `0x800D0464`; four zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `0x802DCD74` saves `r27..r31`; `0x802B9210(36)` allocates;
///   the new node gets `{0, 0, self}` then `0x80160FE0(0x80429FD0, node)`;
///   the second argument's three floats land at `+0x0C..+0x14`, the halfword
///   at `+0x20`, the mode argument maps `1/2/3` to `3/4/5` (otherwise `1`)
///   at `+0x18`, and the last argument lands at `+0x1C`; `0x802DCDC0`
///   restores the registers.
///
/// # Arguments
/// * `_this` - original `r3`; the body never reads it.
/// * `vector` - pointer to three floats (`r4`).
/// * `kind` - halfword stored at `+0x20` (`r5`).
/// * `mode` - selector mapped onto `+0x18` (`r6`).
/// * `arg` - word stored at `+0x1C` (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the allocation, list call and all stores are literal; the list
/// head's meaning and the `1/2/3 -> 3/4/5` mapping purpose are inferred.
pub unsafe fn alloc_list_node_800d03a0(_this: u32, vector: u32, kind: u32, mode: u32, arg: u32) {
    let vector_view = Obj800d03a0Vector::at(vector as usize);
    let node = platform::call1(0x802B_9210, 36);
    let node_view = Obj800d03a0::at(node as usize);
    if node != 0 {
        node_view.set_unk_0(0);
        node_view.set_unk_4(0);
        node_view.set_unk_8(node);
        let _ = platform::call2(0x8016_0FE0, 0x8042_9FD0, node);
    }
    if node != 0 {
        let selector = if mode == 1 {
            3
        } else if mode == 2 {
            4
        } else if mode == 3 {
            5
        } else {
            1
        };
        node_view.set_unk_c(vector_view.unk_0());
        node_view.set_unk_10(vector_view.unk_4());
        node_view.set_unk_14(vector_view.unk_8());
        node_view.set_unk_20(kind as u16);
        node_view.set_selector(selector);
        node_view.set_unk_1c(arg);
    }
}

/// Sets two `+0x18` flag bits and then dispatches the 12-byte descriptor
/// chosen by `this+0x04` through the C++ PMF call at `0x802DCBFC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0A70`.
/// - Address: `0x800D0A70`, extent 164 bytes, ending at the `bclr 20,0` at
///   `0x800D0B10`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `0x800B3B20()` returning non-zero ends the body. Otherwise, if
///   bit 2 of `this+0x18` is set it ORs in bit 0, writes `1` to
///   `0x80429CF8`, and clears bit 2. It then reads a 12-byte descriptor from
///   `0x802F1198 + (this+0x04)*12`, keeps it on the original stack slot
///   `r1+8`, and â€” only when all three words are non-zero â€” calls
///   `0x802DCBFC` with `r3 = this` and `r12` pointing at that descriptor.
///
/// # Arguments
/// * `this` - owner object (`r3`) whose `+0x18` flags and `+0x04` index are
///   used.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the flag writes, table stride, three-word check and PMF dispatch
/// are literal; the descriptor's member target is resolved by the shared
/// helper rather than guessed.
pub unsafe fn dispatch_indexed_member_pointer_unless_warning_800d0a70(this: u32) {
    let obj800d0a70 = Obj800d0a70::at(this as usize);
    if platform::call1(0x800B_3B20, this) != 0 {
        return;
    }
    let mut flags = obj800d0a70.flags();
    if flags & 0x04 != 0 {
        flags |= 0x01;
        platform::write_u8(0x8042_9FE0, 1);
        flags &= 0xFB;
        obj800d0a70.set_flags(flags);
    }
    let index = obj800d0a70.descriptor_index();
    let entry = 0x802F_1198u32.wrapping_add(index.wrapping_mul(12));
    let entry_view = Obj800d0a70Entry::at(entry as usize);
    let words = [entry_view.unk_0(), entry_view.unk_4(), entry_view.unk_8()];
    if words.iter().any(|&word| word != 0) {
        let descriptor = platform::GuestLocal::at_frame(0x08, words);
        let _ = crate::runtime::cpp::ptmf_scall(
            this as usize,
            crate::runtime::cpp::Descriptor::new(descriptor.as_ptr() as usize),
        );
    }
}

/// Applies four actor slots to this object, optionally overwriting the
/// `+0x14..+0x24` vector from a second table and writing `+0x38`/`+0x39`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D8960`.
/// - Address: `0x800D8960`, extent 276 bytes, ending at the `bclr 20,0` at
///   `0x800D8A70`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: `0x802DCD64` saves `r23..r31`; when bit 1 of `flags` is set it
///   loops `i = 0..3`, skipping `0x800610E0(i) == 0`. For each live slot it
///   takes `record = [0x8042A028][i]`'s `+0x04`, the table entry
///   `[0x80328D58 + index*4]`, and when `record+0x55` is non-zero calls
///   `0x802BC9A0([0x80377C88 + record[4]*4], entry[1], arg, f1 = entry[0])`.
///   When bit 0 of `flags` is set it copies five floats from
///   `[0x80328D38 + index*4]` to `+0x14..+0x24` and multiplies `+0x18` by
///   `2.0`; `+0x38` becomes `1` and `+0x39` becomes `0xFF`.
///
/// # Arguments
/// * `this` - actor (`r3`) whose `+0x14..+0x39` fields are updated.
/// * `index` - table selector (`r4`).
/// * `flags` - bit 0 selects the vector copy, bit 1 the four-slot loop (`r5`).
/// * `arg` - forwarded to `0x802BC9A0` as `r5` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the loops, tables, masks and `2.0` constant are literal; the
/// record fields and the slot loop's purpose are inferred.
pub unsafe fn start_quake_and_rumble_preset_800d8960(this: u32, index: u32, flags: u32, arg: u32) {
    let obj800d8960 = Obj800d8960::at(this as usize);
    if flags & 0x02 != 0 {
        let entry = platform::read_u32(0x8031_8D58u32.wrapping_add(index.wrapping_mul(4)) as usize);
        let mut offset = 0u32;
        for slot in 0..4u32 {
            if platform::call1(0x8006_10E0, slot) != 0 {
                let base = platform::read_u32(0x8042_A028);
                let record = platform::read_u32(base.wrapping_add(offset).wrapping_add(4) as usize);
                let record_view = Obj800d8960::at(record as usize);
                let present = record_view.present();
                if present != 0 {
                    let object = record_view.object_id();
                    let table = platform::read_u32(0x8037_7C88u32.wrapping_add(object.wrapping_mul(4)) as usize);
                    let call = crate::platform::guest_fn!(0x802B_C9A0usize, fn(u32, u32, u32, f32));
                    call(
                        table,
                        Obj800d8960Entry::at(entry as usize).unk_4().to_bits(),
                        arg,
                        Obj800d8960Entry::at(entry as usize).unk_0(),
                    );
                }
            }
            offset += 4;
        }
    }
    if flags & 0x01 != 0 {
        let entry = platform::read_u32(0x8031_8D38u32.wrapping_add(index.wrapping_mul(4)) as usize);
        obj800d8960.set_unk_14(Obj800d8960Entry::at(entry as usize).unk_0());
        let second = Obj800d8960Entry::at(entry as usize).unk_4();
        obj800d8960.set_unk_18(second);
        obj800d8960.set_unk_18(second * 2.0);
        obj800d8960.set_unk_1c(Obj800d8960Entry::at(entry as usize).unk_8());
        obj800d8960.set_unk_20(Obj800d8960Entry::at(entry as usize).unk_c());
        obj800d8960.set_unk_24(Obj800d8960Entry::at(entry as usize).unk_10());
        obj800d8960.set_unk_38(1);
    }
    obj800d8960.set_unk_39(0xFF);
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P74: unreferenced `.text` starts in `0x800C0xxx`, from
// `work/phase15/v2/v04.tsv`. The seven `blr`-shaped rows in that slice are
// trailing epilogues and are skipped; see `work/phase15/lane-P74.md`.
// ---------------------------------------------------------------------------

/// Builds the object's `0x800DF180` resource, a one-time `0x80316640` record
/// and two `0x80169D90`/`0x80166830` models.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C0010`.
/// - Address: `0x800C0010`, extent `0x188` bytes (end `0x800C0198`), ending at
///   the `bclr 20,0` at `0x800C0194`.
/// - Table: none - no data word points at `0x800C0010` (unreferenced `.text`
///   start; the preceding word is a `blr`).
/// - Observed: stores `f3` at `+0x1C0`/`+0x1C4`/`+0x1C8`;
///   `0x800DF180(*(0x8042A038)+4, 0x80316670, 0x80316658)` stores its result
///   at `this+0`; when the byte at `0x80429F88` is zero it writes the literal
///   `0x80316600` into `0x80316650`/`0x80316654` and sets that byte;
///   `0x800BC2E0(this+4, r4, this, 0x80316640, f1, f2, f3)`;
///   `0x80239E30(this, 0x80316680)` feeds `0x80169D90(this+0x154, ...)`,
///   `0x80064BF0`, `0x8023A200` and `0x80166830(this+0x194, ...)`; then
///   `0x80166BD0`, vtable slot `+0x18` on `this+0x154` with `this+0x194`, and
///   `0x80166EF0(this+0x194, 0, f2)`.
///
/// # Arguments
/// * `this` - owning object.
/// * `arg4` - model/resource key (`r4`), forwarded to `0x800BC2E0` and
///   `0x80166830`.
/// * `f1`, `f2`, `f3` - three float arguments; `f3` is also copied to
///   `+0x1C0..+0x1C8`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must own the `+4`, `+0x154` and `+0x194` sub-objects and
/// `*(0x8042A038)` must be a live manager.
///
/// # Confidence
/// medium - every call, stack slot and store is literal; the model roles are
/// inferred from the `0x80169D90`/`0x80166830` sibling pairs.
pub unsafe fn create_animated_lift_model_800c0010(this: u32, arg4: u32, f1: f32, f2: f32, f3: f32) {
    let obj800c0010 = Obj800c0010::at(this as usize);
    obj800c0010.set_unk_1c0(f3);
    obj800c0010.set_unk_1c4(f3);
    obj800c0010.set_unk_1c8(f3);

    let manager = platform::read_u32(0x8042_A038);
    let created = platform::call3(
        0x800D_F180,
        manager.wrapping_add(4),
        0x8031_6670,
        0x8031_6658,
    );
    obj800c0010.set_unk_0(created);

    if platform::read_u8(0x8042_9F88) == 0 {
        platform::write_u32(0x8031_6650, 0x8031_6600);
        platform::write_u32(0x8031_6654, 0x8031_6600);
        platform::write_u8(0x8042_9F88, 1);
    }

    let model = crate::platform::guest_fn!(
        0x800B_C2E0usize,
        fn(u32, u32, u32, u32, f32, f32, f32)
    );
    model(this.wrapping_add(4), arg4, this, 0x8031_6640, f1, f2, f3);

    let scratch = crate::platform::GuestLocal::at_frame(0x08, [0u32; 4]);
    let at = |offset: u32| scratch.elem_ptr(((offset - 0x08) / 4) as usize) as u32;
    let first = platform::call2(0x8023_9E30, this, 0x8031_6680);
    platform::write_u32(at(0x10) as usize, first);
    platform::call6(
        0x8016_9D90,
        this.wrapping_add(0x154),
        at(0x10),
        arg4,
        0x23,
        1,
        0,
    );
    platform::call1(0x8006_4BF0, this.wrapping_add(0x154));

    let second = platform::call2(0x8023_A200, this, 0x8031_6680);
    platform::write_u32(at(0x08) as usize, second);
    platform::write_u32(at(0x0C) as usize, first);
    platform::call6(
        0x8016_6830,
        this.wrapping_add(0x194),
        at(0x0C),
        at(0x08),
        arg4,
        0,
        1,
    );
    platform::write_u32(at(0x14) as usize, second);
    platform::call5(
        0x8016_6BD0,
        this.wrapping_add(0x194),
        this.wrapping_add(0x154),
        at(0x14),
        0,
        1,
    );
    crate::game::bases::vmethod1(
        this.wrapping_add(0x154) as usize,
        0x18,
        this.wrapping_add(0x194),
    );
    let finish = crate::platform::guest_fn!(0x8016_6EF0usize, fn(u32, u32, f32));
    finish(this.wrapping_add(0x194), 0, f2);
}

/// Recomputes `this+0x124` from `this+0x12C` after reinitialising the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C06C0`.
/// - Address: `0x800C06C0`, extent `0x8C` bytes (end `0x800C074C`), ending at
///   the `bclr 20,0` at `0x800C0748`.
/// - Table: none - no data word points at `0x800C06C0` (unreferenced `.text`
///   start; the preceding word is a `blr` after an epilogue).
/// - Observed: `0x800690C0(this, -1, *(0x80377C48), 0, 0x20)`, then
///   `0x800C0310(this)` and `0x800690E0(this)`; if the signed word at
///   `+0x12C` is below `2` it stores `0.0` (`0x8042C818`) at `+0x124`,
///   otherwise it converts `(+0x12C - 2)` to `f32` through the
///   `0x43300000`/`xoris 0x8000` idiom and stores it.
///
/// # Arguments
/// * `this` - owning object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must own a live `+0x124`/`+0x12C` pair and be accepted by
/// `0x800690C0`.
///
/// # Confidence
/// medium - the calls, gate and stores are literal; the value at `+0x124` is
/// only known as a scale derived from `+0x12C`.
pub unsafe fn create_model_heap_and_update_scale_800c06c0(this: u32) {
    let obj800c06c0 = Obj800c06c0::at(this as usize);
    platform::call5(
        0x8006_90C0,
        this,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    platform::call1(0x800C_0310, this);
    platform::call1(0x8006_90E0, this);
    let value = obj800c06c0.unk_12c();
    let scale = if (value as i32) < 2 {
        0.0
    } else {
        value.wrapping_sub(2) as f32
    };
    obj800c06c0.set_unk_124(scale);
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P78: unreferenced `.text` starts in `0x800F6xxx..0x8010xxxx`,
// from `work/phase15/v2/v08.tsv`. The `blr` rows in that slice that are not
// empty leaves are return arms or epilogues of their neighbours; see
// `work/phase15/lane-P78.md`.
// ---------------------------------------------------------------------------

/// Adds an actor's `+0x0C` position vector to the three floats its virtual
/// `+0xAC` slot writes, using the per-scenario record selected by `+0x338C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F8130`.
/// - Address: `0x800F8130`, extent 184 bytes, ending at the `bclr 20,0` at
///   `0x800F81E8`; the word at `0x800F81EC` is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; no data word
///   names it, and the four words before it are a `blr` and three zeros.
/// - Observed: `stwu r1,-0x30`; `r31 = actor`, `r30 = out`; reads the context
///   at `0x8042A18C`, forms `context + 0x60000 + *(context+0x338C) * 16136 -
///   14348` and calls `0x800F32F0(record, *(*(actor+0x688)+8))`; loads the
///   virtual `+0xAC` slot from `*(actor+0x60)` and calls it with
///   `(r1+8, actor, *(*(actor+0x688)+4))`; paired-single `ps_add` of the
///   returned object's `+0x0C`/`+0x10`/`+0x14` and the three stack floats,
///   then three `stfs` to `out+0`/`+4`/`+8`.
///
/// # Arguments
/// * `out` - destination vector (`r3`), three floats.
/// * `actor` - object (`r4`) whose `+0x60` vtable and `+0x688` record are used.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `actor` must be a live object with the `+0x60` vtable and `+0x688`
/// sub-record; `*(0x8042A18C)` must be the scenario context.
///
/// # Confidence
/// medium - every load, call, stack slot and store is literal; the vector's
/// meaning is inferred from the paired-single add.
pub unsafe fn compute_actor_point_800f8130(out: u32, actor: u32) {
    let actor_view = Obj800f8130Actor::at(actor as usize);
    let context = read_u32(0x8042_A18C);
    let context_view = Obj800f8130Context::at(context as usize);
    let index = context_view.record_index();
    let record = context
        .wrapping_add(0x60000)
        .wrapping_add(index.wrapping_mul(16136))
        .wrapping_sub(14348);
    let info = actor_view.info();
    let info_view = Obj800f8130Info::at(info as usize);
    let source = platform::call2(0x800F_32F0, record, info_view.point_index());
    let source_view = Obj800f8130Source::at(source as usize);

    let scratch = platform::GuestLocal::at_frame(0x08, [0u32; 6]);
    let scratch_addr = scratch.elem_ptr(0) as u32;
    let scratch_addr_view = Obj800f8130::at(scratch_addr as usize);
    let slot = read_u32((actor_view.unk_60() + 0xAC) as usize);
    platform::call3(
        slot as usize,
        scratch_addr,
        actor,
        info_view.unk_4(),
    );

    let x = source_view.pos_x()
        + scratch_addr_view.unk_0();
    let y = source_view.pos_y()
        + scratch_addr_view.unk_4();
    let z = source_view.pos_z()
        + scratch_addr_view.unk_8();
    platform::write_f32(out as usize, x);
    platform::write_f32((out + 4) as usize, y);
    platform::write_f32((out + 8) as usize, z);
}

/// Re-runs an actor's setup at `0x800F64E0`, then either registers two
/// callbacks and calls virtual `+0x94`, or returns zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F8680`.
/// - Address: `0x800F8680`, extent 164 bytes, ending at the `bclr 20,0` at
///   `0x800F8724`; two zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x10`; `extsh r4,r4`; `0x800F64E0(this, mode, 0)`;
///   `0x800F6AB0(this)` returning zero ends the body with `r3 = 0`; otherwise
///   `0x80103390(*(0x8042A26C), 14, this+0xAC, 0, 0)`,
///   `0x80105240(*(0x8042A27C), 86, this+0xAC, 1)`,
///   `*(this+0xB0) -= *(0x8042CFE0)`, and virtual `+0x94` from
///   `*(this+0x60)`; returns `1`.
///
/// # Arguments
/// * `this` - actor (`r3`).
/// * `mode` - halfword selector (`r4`), sign-extended by `extsh`.
///
/// # Returns
/// `1` when `0x800F6AB0` accepted the actor, otherwise `0`.
///
/// # Safety
/// `this` must be a live actor at the `0x800F64E0`/`0x800F6AB0` stage.
///
/// # Confidence
/// medium - the guard, both registrations, the float subtraction and the
/// vtable slot are literal; the callback roles are inferred from their
/// arguments.
pub unsafe fn finish_demo_jump_with_effect_and_sound_800f8680(this: u32, mode: i32) -> u32 {
    let d_wm_demo_actor = DWmDemoActor::at(this as usize);
    platform::call3(0x800F_64E0, this, (mode as i16) as u32, 0);
    if platform::call1(0x800F_6AB0, this) == 0 {
        return 0;
    }
    platform::call5(
        0x8010_3390,
        read_u32(0x8042_A26C),
        14,
        this.wrapping_add(0xAC),
        0,
        0,
    );
    platform::call4(
        0x8010_5240,
        read_u32(0x8042_A27C),
        86,
        this.wrapping_add(0xAC),
        1,
    );
    let height = d_wm_demo_actor.unk_b0()
        - platform::read_f32(0x8042_CFE0);
    d_wm_demo_actor.set_unk_b0(height);
    let slot = read_u32((d_wm_demo_actor.as_d_wm_actor().unk_60() + 0x94) as usize);
    platform::call1(slot as usize, this);
    1
}

/// Checks the first nonempty node list in the five-entry table at `0x802F33C0`.
/// Returns `1` if all visited nodes pass or all five lists are empty.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F9080`.
/// - Address: `0x800F9080`, extent 180 bytes, ending at the `bclr 20,0` at
///   `0x800F9134`; two zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero word after an epilogue.
/// - Observed: `stwu r1,-0x20`; loops `i = 0..5` over the halfword table at
///   `0x802F33C0`; `0x80162D50(table[i], node)` walks a node list, and for each
///   node `virtual +0xF4(node)` is ANDed into a running flag via
///   `(v | -v) >> 31`. Only an empty list advances the table index.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when every visited node's `+0xF4` result has bit 0 set.
///
/// # Safety
/// `0x80162D50` must be able to walk nodes of the table's ids.
///
/// # Confidence
/// medium - the loop bounds, list walk, vtable slot and bit test are literal;
/// the table's semantics are unknown.
pub unsafe fn all_nodes_pass_800f9080() -> u32 {
    let mut flag = 1u32;
    let mut i = 0u32;
    while i < 5 {
        let id = platform::read_u16((0x802F_33C0 + i * 2) as usize) as u32;
        let mut node = platform::call2(0x8016_2D50, id, 0);
        if node == 0 {
            i += 1;
            continue;
        }
        while node != 0 {
            let slot = read_u32(FBase::at(node as usize).unk_60().wrapping_add(0xF4) as usize);
            let result = platform::call1(slot as usize, node);
            let bit = flag & result;
            flag = (bit.wrapping_neg() | bit) >> 31;
            let id = platform::read_u16((0x802F_33C0 + i * 2) as usize) as u32;
            node = platform::call2(0x8016_2D50, id, node);
        }
        break;
    }
    flag
}

/// Converts the two halfwords in the current info record into a rectangle
/// around `this+0`/`this+4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F9D30`.
/// - Address: `0x800F9D30`, extent 112 bytes, ending at the `bclr 20,0` at
///   `0x800F9DA0`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x20`; loads `*(0x8042A480)` then its first word and
///   the halfwords at `+4`/`+6`; converts each with the `0x43300000`/`lfd`
///   - `*(0x8042D008)` double idiom, scales by the float at `0x8042D000` and
///   writes `x - scale*v4` to `+0` and `-y + scale*v6` to `+4`.
///
/// # Arguments
/// * `this` - two-float object (`r3`) whose `+0`/`+4` are rewritten.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `*(0x8042A480)` must point at the current info record.
///
/// # Confidence
/// medium - the conversion, scale and both stores are literal; the geometric
/// meaning of the two fields is inferred.
pub unsafe fn offset_point_by_scaled_screen_size_800f9d30(this: u32) {
    let obj800f9d30_this = Obj800f9d30This::at(this as usize);
    let info = read_u32(read_u32(0x8042_A480) as usize) as usize;
    let info_view = Obj800f9d30::at(info);
    let bias = f64::from_bits(0x4330_0000_0000_0000);
    let x = obj800f9d30_this.unk_0();
    let y = obj800f9d30_this.unk_4();
    let scale = platform::read_f32(0x8042_D000);

    let raw1 = info_view.unk_4() as u32;
    let v1 = (f64::from_bits(0x4330_0000_0000_0000 | raw1 as u64) - bias) as f32;
    obj800f9d30_this.set_unk_0(x - scale * v1);

    let raw2 = info_view.unk_6() as u32;
    let v2 = (f64::from_bits(0x4330_0000_0000_0000 | raw2 as u64) - bias) as f32;
    obj800f9d30_this.set_unk_4(-y + scale * v2);
}

/// Interpolates the two halfwords of the current info record into two
/// two-float rectangles.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F9FC0`.
/// - Address: `0x800F9FC0`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x800FA060`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x20`; `fshared = *(0x8042D014) - f1`; converts the
///   current info record's `+4`/`+6` halfwords with the `0x43300000`/`lfd`
///   double idiom; writes `fshared*v4`, `f1*v4`, `fshared*v6`, `f1*v6` to
///   `r3+0`, `r4+0`, `r3+4`, `r4+4`.
///
/// # Arguments
/// * `low` - first two-float destination (`r3`).
/// * `high` - second two-float destination (`r4`).
/// * `t` - interpolation factor (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `*(0x8042A480)` must point at the current info record.
///
/// # Confidence
/// medium - the conversion and four stores are literal; the two destinations
/// are read as a low/high rectangle pair from their order.
pub unsafe fn compute_screen_bounds_800f9fc0(low: u32, high: u32, t: f32) {
    let high_view = Obj800f9fc0::at(high as usize);
    let low_view = Obj800f9fc0Low::at(low as usize);
    let constant = platform::read_f32(0x8042_D014);
    let shared = constant - t;
    let info =
        || Obj800f9d30::at(platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize);
    low_view.set_unk_0(shared * info().unk_4() as f32);
    high_view.set_unk_0(t * info().unk_4() as f32);
    low_view.set_unk_4(shared * info().unk_6() as f32);
    high_view.set_unk_4(t * info().unk_6() as f32);
}

/// Maps a control/panel kind to a slot index and writes a byte flag to `out`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FC850`.
/// - Address: `0x800FC850`, extent 224 bytes, ending at the `bclr 20,0` at
///   `0x800FC930`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x10`; zeroes an eight-byte stack table and `*out`;
///   switches on `kind` (`6` sets all seven bytes, `0` sets
///   `0x0A/0x09/0x0C..0x0E`, `1..5` only remap the return index); then
///   `r3 = table[index]`; when that byte is `1` the original index is returned,
///   otherwise the remapped index (`6 -> 6`, `5 -> 3`, `4 -> 5`, `2 -> 4`,
///   `1 -> 2`, `0 -> 1`).
///
/// # Arguments
/// * `kind` - selector (`r3`).
/// * `index` - table index and fallback (`r4`).
/// * `out` - byte written with `0` at entry (`r5`).
///
/// # Returns
/// `index` when `table[index] == 1`, otherwise the mapped index.
///
/// # Safety
/// `out` must be a writable byte.
///
/// # Confidence
/// medium - every branch, byte store and the final table test are literal;
/// the kind meanings are unknown.
pub unsafe fn map_kind_index_800fc850(kind: u32, index: u32, out: u32) -> u32 {
    let table = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
    let base = table.elem_ptr(0) as u32;
    for i in 0..7 {
        platform::write_u8((base + i) as usize, 0);
    }
    platform::write_u8(out as usize, 0);

    let mut mapped = index;
    match kind {
        6 => {
            for offset in [0x08u32, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E] {
                platform::write_u8((base + offset) as usize, 1);
            }
            platform::write_u8(out as usize, 1);
        }
        0 => {
            for offset in [0x0Au32, 0x09, 0x0E, 0x0D, 0x0C] {
                platform::write_u8((base + offset) as usize, 1);
            }
            mapped = 1;
        }
        1 => mapped = 2,
        2 => mapped = 4,
        4 => mapped = 5,
        5 => mapped = 3,
        3 => mapped = 6,
        _ => {}
    }

    if platform::read_u8((base + index) as usize) == 1 {
        index
    } else {
        mapped
    }
}

/// Collects the `mtR` strings of a list into a 14-byte record array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FD630`.
/// - Address: `0x800FD630`, extent 224 bytes, ending at the `bclr 20,0` at
///   `0x800FD710`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a `b` into the body.
/// - Observed: `stwu r1,-0x20`; `0x80168400(list)` seeds an iterator on the
///   stack; loops while `i < 0x8023B8C0(&iter)`, takes
///   `0x8023B800(&iter, i)`, follows the object's `+8` offset to its string,
///   requires the `0x802DC69C` length to be 12 or 13 and the first bytes to be
///   `m`/`t`/`R`, then copies 14 bytes to `records + 8 + count*14` and
///   increments `records+4`.
///
/// # Arguments
/// * `records` - header (`r3`): `+4` count, records from `+8`, stride 14.
/// * `list` - iterable object (`r4`).
///
/// # Returns
/// The final iterator count, as the original leaves it in `r3`.
///
/// # Safety
/// `list` must be accepted by `0x80168400`; `records` must have room for the
/// listed strings.
///
/// # Confidence
/// medium - the loop, string test, copy and count store are literal; the
/// record layout is inferred from the stride and copy size.
pub unsafe fn collect_named_records_800fd630(records: u32, list: u32) -> u32 {
    let records_view = Obj800fd630Records::at(records as usize);
    let iter = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
    let iter_addr = iter.elem_ptr(0) as u32;
    let first = platform::call1(0x8016_8400, list);
    platform::write_u32(iter_addr as usize, first);

    let mut i = 0u32;
    loop {
        let count = platform::call1(0x8023_B8C0, iter_addr);
        if i >= count {
            return count;
        }
        let element = platform::call2(0x8023_B800, iter_addr, i);
        let element_view = Obj800fd630::at(element as usize);
        let offset = element_view.text_offset();
        let text = if offset == 0 {
            0
        } else {
            element.wrapping_add(offset)
        };
        let text_view = Obj800fd630Text::at(text as usize);
        let length = platform::call1(0x802D_C69C, text);
        if length.wrapping_sub(12) <= 1
            && text_view.unk_0() == 0x6D
            && text_view.unk_1() == 0x74
            && text_view.unk_2() == 0x52
        {
            let stored = records_view.count();
            let destination = records.wrapping_add(stored.wrapping_mul(14)).wrapping_add(8);
            platform::call3(0x802E_19F8, destination, text, 14);
            records_view.set_count(stored.wrapping_add(1));
        }
        i += 1;
    }
}

/// Advances a `+0x1B8` state machine through its virtual `+0x70`/`+0x80`
/// slots.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FDD60`.
/// - Address: `0x800FDD60`, extent 424 bytes, ending at the `bclr 20,0` at
///   `0x800FDF08`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x10`; dispatches on `*(this+0x1B8)`:
///   `0` stores `1`; `1` calls virtual `+0x70(this, *(this+0x1C4), 0)` and
///   stores `2`; `2` calls `+0x74(this)` and, when non-zero,
///   `+0x70(this, 5, 1)` and stores `4`; `4` and `6` call `+0x74(this)` and,
///   when non-zero, `+0x80(this, 1)`, store `30` at `+0x1C0` and `7` at
///   `+0x1B8`; `7` decrements `+0x1C0` while positive, otherwise
///   `+0x80(this, 0)` and stores `8`; `8` returns `1`.
///
/// # Arguments
/// * `this` - actor (`r3`).
///
/// # Returns
/// `1` in state `8`, otherwise `0`.
///
/// # Safety
/// `this` must carry the `+0x60` vtable and the `+0x1B8` state word.
///
/// # Confidence
/// medium - every state, compare, virtual slot and store is literal; the
/// slot roles are inferred from their arguments.
pub unsafe fn advance_timed_anim_state_machine_800fdd60(this: u32) -> u32 {
    let obj800fdd60 = Obj800fdd60::at(this as usize);
    let mut result = 0u32;
    match obj800fdd60.state() {
        0 => obj800fdd60.set_state(1),
        1 => {
            let slot = read_u32((obj800fdd60.unk_60() + 0x70) as usize);
            platform::call3(
                slot as usize,
                this,
                obj800fdd60.unk_1c4(),
                0,
            );
            obj800fdd60.set_state(2);
        }
        2 => {
            let slot = read_u32((obj800fdd60.unk_60() + 0x74) as usize);
            if platform::call1(slot as usize, this) != 0 {
                let slot = read_u32((obj800fdd60.unk_60() + 0x70) as usize);
                platform::call3(slot as usize, this, 5, 1);
                obj800fdd60.set_state(4);
            }
        }
        4 => {
            let slot = read_u32((obj800fdd60.unk_60() + 0x74) as usize);
            if platform::call1(slot as usize, this) != 0 {
                let slot = read_u32((obj800fdd60.unk_60() + 0x80) as usize);
                platform::call2(slot as usize, this, 1);
                obj800fdd60.set_timer(30);
                obj800fdd60.set_state(7);
            }
        }
        6 => {
            let slot = read_u32((obj800fdd60.unk_60() + 0x74) as usize);
            if platform::call1(slot as usize, this) != 0 {
                let slot = read_u32((obj800fdd60.unk_60() + 0x80) as usize);
                platform::call2(slot as usize, this, 1);
                obj800fdd60.set_timer(30);
                obj800fdd60.set_state(7);
            }
        }
        7 => {
            let timer = obj800fdd60.timer();
            if (timer as i32) <= 0 {
                let slot = read_u32((obj800fdd60.unk_60() + 0x80) as usize);
                platform::call2(slot as usize, this, 0);
                obj800fdd60.set_state(8);
            } else {
                obj800fdd60.set_timer(timer - 1);
            }
        }
        8 => result = 1,
        _ => {}
    }
    result
}

/// Walks the `0x800FE050` group table forwards, verifying every listed id with
/// `0x8008F620`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FE060`.
/// - Address: `0x800FE060`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x800FE100`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: `stwu r1,-0x20`; takes the header from `0x800FE050`, loops its
///   eight-byte records, and for a record whose first halfword is zero walks
///   the `+4` id array forwards, requiring `0x8008F620(id) == 1`; returns `0`
///   on the first failure and `1` after the last record.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when every listed id passes, otherwise `0`.
///
/// # Safety
/// `0x800FE050` must return a valid header and `0x8008F620` must accept the
/// ids.
///
/// # Confidence
/// medium - the record stride, counts, loop bounds and the `== 1` test are
/// literal; the group's meaning is unknown.
pub unsafe fn all_table_ids_set_800fe060() -> u32 {
    let header = crate::runtime::os::call0_ret(0x800F_E050);
    let header_view = Obj800fe060::at(header as usize);
    let records = header_view.unk_0() as u32;
    let mut entry = 0u32;
    while entry < records {
        let base = header_view.unk_4();
        let record = base.wrapping_add(entry.wrapping_mul(8));
        let record_view = Obj800e3710::at(record as usize);
        if record_view.unk_0() == 0 {
            let ids = record_view.unk_4();
            let count = record_view.unk_2() as u32;
            let mut i = 0u32;
            while i < count {
                let id = platform::read_u16(ids.wrapping_add(i.wrapping_mul(2)) as usize) as u32;
                if platform::call1(0x8008_F620, id) != 1 {
                    return 0;
                }
                i += 1;
            }
        }
        entry += 1;
    }
    1
}

/// Walks the `0x800FE050` group table backwards, verifying every listed id
/// with `0x8008F610`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FE110`.
/// - Address: `0x800FE110`, extent 168 bytes, ending at the `bclr 20,0` at
///   `0x800FE1B8`; the word at `0x800FE1BC` is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a zero after a `blr`.
/// - Observed: the `0x800FE060` shape with the id array walked from
///   `count-1` down to `1` (`r27 = count-1`, pointer `-2` each step) and
///   `0x8008F610(id)` required to be non-zero; returns `0` on failure and `1`
///   after the last record.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when every visited id passes, otherwise `0`.
///
/// # Safety
/// `0x800FE050` must return a valid header and `0x8008F610` must accept the
/// ids.
///
/// # Confidence
/// medium - the count, backwards pointer walk and test are literal; the
/// group's meaning is unknown.
pub unsafe fn all_table_ids_ready_800fe110() -> u32 {
    let header = crate::runtime::os::call0_ret(0x800F_E050);
    let header_view = Obj800fe110::at(header as usize);
    let mut entry = 0u32;
    while entry < header_view.unk_0() as u32 {
        let base = header_view.unk_4();
        let record = base.wrapping_add(entry.wrapping_mul(8));
        let record_view = Obj800e3710::at(record as usize);
        if record_view.unk_0() == 0 {
            let count = record_view.unk_2() as u32;
            let ids = record_view.unk_4();
            let mut index = count.wrapping_sub(1);
            let mut address = ids.wrapping_add(index.wrapping_mul(2));
            while (index as i32) >= 0 {
                let id = platform::read_u16(address as usize) as u32;
                if platform::call1(0x8008_F610, id) == 0 {
                    return 0;
                }
                address = address.wrapping_sub(2);
                index = index.wrapping_sub(1);
            }
        }
        entry += 1;
    }
    1
}

/// Empty leaf: the whole body is one `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FDF90`.
/// - Address: `0x800FDF90`, extent 4 bytes, the single word `blr` at
///   `0x800FDF90`; the preceding word is zero after the `0x800FDF40` epilogue
///   and four zero words follow before `0x800FDFA0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`.
/// - Observed: `bclr 20,0` only.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, in its own zero-padded slot.
pub unsafe fn noop_800fdf90() {}

/// Empty leaf: the whole body is one `blr`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FE1C0`.
/// - Address: `0x800FE1C0`, extent 4 bytes, the single word `blr` at
///   `0x800FE1C0`; the preceding word is zero after the `0x800FE110` epilogue
///   and four zero words follow before `0x800FE1D0`.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`.
/// - Observed: `bclr 20,0` only.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, in its own zero-padded slot.
pub unsafe fn noop_800fe1c0() {}
/// Reads a scene/course pair from the global state and dispatches one of two
/// virtual `+0x14` slots, or returns early when a distance test passes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EDE10`.
/// - Address: `0x800EDE10`, extent 148 bytes, ending at the `bclr 20,0` at
///   `0x800EDEA4`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: `lbz` at `this+0xD30A`; when it is zero it loads the float pair
///   at `*(0x80429E00)+0x3C/0x44`, subtracts `16.0` (`r2-0x6218`), compares
///   `this+0xD270`, and returns when that value is below the difference. It
///   then reads the byte at `this+0xD308`, maps `(byte+0xFF)&0xFF` and calls
///   virtual slot `+0x14` on `this+0x40` when the result is above one, else on
///   the object pointed to by `this+0xCEDC`.
///
/// # Arguments
/// * `this` - owning object with the `+0x40` and `+0xCEDC` sub-objects.
///
/// # Returns
/// Nothing; both exits are tail calls whose result is dropped.
///
/// # Safety
/// `this` must own readable `+0xD30A`/`+0xD308` bytes and the two sub-objects
/// must expose a callable virtual `+0x14` slot.
///
/// # Confidence
/// medium - every load, compare and store is literal; the fields are only
/// known by offset.
pub unsafe fn call_vslot14_on_members_if_in_view_800ede10(this: u32) {
    let obj800ebbe0 = Obj800ebbe0::at(this as usize);
    if obj800ebbe0.gate() == 0 {
        let base = platform::read_u32(0x8042_9E00);
        let base_view = Obj800ede10Base::at(base as usize);
        let top = base_view.top();
        let bottom = base_view.bottom();
        let margin = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6218);
        let value = obj800ebbe0.unk_d270();
        if value < (top - bottom) - margin {
            return;
        }
    }
    let flag = obj800ebbe0.kind();
    // 0x800EDE7C is `bctrl`: flags 1 and 2 call both members.
    if ((flag.wrapping_add(0xFF)) & 0xFF) <= 1 {
        let _ = crate::game::bases::vmethod0((this + 0xCEDC) as usize, 0x14);
    }
    let _ = crate::game::bases::vmethod0((this + 0x40) as usize, 0x14);
}

/// Projects a point through `0x800FC4F0` and registers three transforms.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EF370`.
/// - Address: `0x800EF370`, extent 176 bytes, ending at the `bclr 20,0` at
///   `0x800EF420`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: calls `0x800F0630(this, *(r13-0x6E48), 1.0, -1.0)`, projects
///   `this+8` through `0x800FC4F0` into a three-float `r1+8` slot against
///   `0x8031BAE0`, copies those floats to `+0xB70..+0xB78`, registers
///   `0x80105440(...) -> +0xB94`, `0x80105240` and `0x80103420(...) ->
///   +0xB7C`.
///
/// # Arguments
/// * `this` - object whose `+0xB70` block holds the projected vector.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object accepted by the four call targets.
///
/// # Confidence
/// medium - calls and stores are literal; the `0x8031BAE0` descriptor's meaning
/// is inferred from the projection call.
pub unsafe fn start_wm_model_anim_sounds_and_effect_800ef370(this: u32) {
    let obj800ef370 = Obj800ef370::at(this as usize);
    let build = platform::guest_fn!(0x800F_0630usize, fn(u32, u32, f32, f32));
    build(
        this,
        platform::read_u32(0x8042_8838),
        platform::read_f32(crate::boot::entry::SDA2_BASE - 0x61B0),
        platform::read_f32(crate::boot::entry::SDA2_BASE - 0x61A0),
    );
    let mut projected = platform::GuestLocal::at_frame(0x08, [0.0f32; 3]);
    let project = platform::guest_fn!(0x800F_C4F0usize, fn(u32, u32, u32));
    project(
        projected.as_ptr() as u32,
        this.wrapping_add(0x08),
        0x8031_BAE0,
    );
    obj800ef370.set_unk_b70(projected[0]);
    obj800ef370.set_unk_b74(projected[1]);
    obj800ef370.set_unk_b78(projected[2]);
    let first = platform::call6(
        0x8010_5440,
        platform::read_u32(0x8042_A27C),
        59,
        0,
        0,
        1,
        1,
    );
    obj800ef370.set_unk_b94(first);
    let _ = platform::call4(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        116,
        this.wrapping_add(0xBDC),
        1,
    );
    let second = platform::call5(
        0x8010_3420,
        platform::read_u32(0x8042_A26C),
        44,
        this.wrapping_add(0xB70),
        0,
        0,
    );
    obj800ef370.set_unk_b7c(second);
}

/// Stops the colour animations whose name matches at their last or first frame.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F02C0`.
/// - Address: `0x800F02C0`, extent 180 bytes, ending at the `bclr 20,0` at
///   `0x800F0374`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: walks 16 names at `this+0x548` and compares each with
///   `0x802E1AB4`; on a match it sets the rate to `0.0` through
///   `0x80166310(panel, index, 0.0)`, then the frame through
///   `0x801662F0(panel, index, f1)`. With a non-zero flag `f1` is the result
///   of `0x80166360(panel, 0)` (frame maximum), otherwise `0.0`. The walk
///   does not stop at the first match.
///
/// # Arguments
/// * `this` - object owning the record array at `+0x548` and panel at `+0x70`.
/// * `name` - name compared with each record.
/// * `flag` - non-zero selects the last frame, zero selects frame `0.0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and `name` must be readable; the panel calls must accept this object.
///
/// # Confidence
/// high - the loop bound, stride, calls and float arguments are literal.
pub unsafe fn update_panel_by_name_800f02c0(this: u32, name: u32, flag: u32) {
    let mut record = this.wrapping_add(0x548);
    for index in 0..16u32 {
        if platform::call2(0x802E_1AB4, name, record) == 0 {
            let panel = this.wrapping_add(0x70);
            let set_rate = platform::guest_fn!(0x8016_6310usize, fn(u32, u32, f32));
            let frame_max = platform::guest_fn!(0x8016_6360usize, fn(u32, u32) -> f32);
            let set_frame = platform::guest_fn!(0x8016_62F0usize, fn(u32, u32, f32));
            set_rate(panel, index, 0.0);
            // observed: the maximum comes back in `f1` and stays there as the
            // frame argument; it is always read from entry 0, not `index`.
            let frame = if flag != 0 { frame_max(panel, 0) } else { 0.0 };
            set_frame(panel, index, frame);
        }
        record = record.wrapping_add(0x14);
    }
}

/// Stops the texture animations whose name matches at their last or first frame.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F0380`.
/// - Address: `0x800F0380`, extent 180 bytes, ending at the `bclr 20,0` at
///   `0x800F0434`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: the same 16-record walk as `0x800F02C0`, but the records begin
///   at `this+0x688`, the panel is `this+0x9C`, and the calls are
///   `0x80167B40(panel, index, 0.0)` and `0x80167B20(panel, index, f1)`, with
///   `f1` from `0x80167B80(panel, 0)` when the flag is non-zero, else `0.0`.
///
/// # Arguments
/// * `this` - object owning the record array at `+0x688` and panel at `+0x9C`.
/// * `name` - name compared with each record.
/// * `flag` - non-zero selects the last frame, zero selects frame `0.0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and `name` must be readable; the panel calls must accept this object.
///
/// # Confidence
/// high - the loop bound, stride, calls and float arguments are literal.
pub unsafe fn update_panel_by_name_800f0380(this: u32, name: u32, flag: u32) {
    let mut record = this.wrapping_add(0x688);
    for index in 0..16u32 {
        if platform::call2(0x802E_1AB4, name, record) == 0 {
            let panel = this.wrapping_add(0x9C);
            let set = platform::guest_fn!(0x8016_7B40usize, fn(u32, u32, f32) -> u32);
            set(panel, index, 0.0);
            // `0x80167B20` takes its frame in f1: 0.0, or with `flag` the
            // float `0x80167B80(panel, 0)` returns.
            let mut frame = 0.0f32;
            if flag != 0 {
                frame = platform::guest_fn!(0x8016_7B80usize, fn(u32, u32) -> f32)(panel, 0);
            }
            platform::guest_fn!(0x8016_7B20usize, fn(u32, u32, f32) -> u32)(panel, index, frame);
        }
        record = record.wrapping_add(0x14);
    }
}

/// Drives sixteen `0x48`-byte slider records at `this+0xDC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F0440`.
/// - Address: `0x800F0440`, extent 204 bytes, ending at the `bclr 20,0` at
///   `0x800F050C`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: for each of 16 records, when the record word is non-zero and
///   its name matches it calls `0x801680E0(slider, f1)` then
///   `0x80168FE0(slider, f1)`; the flag path feeds `0.01` (`r2-0x6198`) and
///   `*(record+0x100) - 1.0` (`r2-0x61B0`), the other path feeds `0.0`
///   (`r2-0x61AC`) twice. Panel/record/slider pointers advance by `0x48`.
///
/// # Arguments
/// * `this` - object owning the panels at `+0xC8` and sliders at `+0xD8`.
/// * `name` - name compared with each record.
/// * `flag` - selects the value-driving path.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and `name` must be readable; the slider calls must accept this object.
///
/// # Confidence
/// medium - the loop, constants and calls are literal; the field meanings are
/// inferred from the float stores.
pub unsafe fn set_anim_frames_by_name_800f0440(this: u32, name: u32, flag: u32) {
    let one = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x61B0);
    let mut record = this;
    let mut panel = this.wrapping_add(0xC8);
    let mut slider = this.wrapping_add(0xD8);
    for _ in 0..16u32 {
        if Obj800f0440::at(record as usize).active() != 0
            && platform::call2(0x802E_1AB4, panel, name) == 0
        {
            let set = platform::guest_fn!(0x8016_80E0usize, fn(u32, f32));
            let move_to = platform::guest_fn!(0x8016_8FE0usize, fn(u32, f32));
            if flag != 0 {
                set(
                    slider,
                    platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6198),
                );
                move_to(
                    slider,
                    Obj800f0440::at(record as usize).unk_100() - one,
                );
            } else {
                set(slider, 0.0);
                move_to(slider, 0.0);
            }
        }
        record = record.wrapping_add(0x48);
        panel = panel.wrapping_add(0x48);
        slider = slider.wrapping_add(0x48);
    }
}

/// Sets or clears bit `0x100` on the object found through the lookup chain.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F1710`.
/// - Address: `0x800F1710`, extent 156 bytes, ending at the `bclr 20,0` at
///   `0x800F17AC`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: `0x800F0F70(this, *(r13-0x6EEC))` ends the body when non-zero;
///   otherwise `0x800F0F30` yields the key, `0x80168400(this+8)` is stored at
///   `r1+8`, `0x8023B2A0(&slot, key)` yields an object, and bit `0x100` of
///   `object+0x14` is set when the flag is non-zero, else cleared by
///   `rlwinm 0,24,22`.
///
/// # Arguments
/// * `this` - object holding the `+8` lookup value.
/// * `flag` - non-zero sets bit `0x100`, zero clears it.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be accepted by the lookup helpers; the returned object must have
/// a writable `+0x14` word.
///
/// # Confidence
/// medium - calls, offsets and mask are literal; the global at `0x80428794` and
/// the flag are unnamed.
pub unsafe fn set_object_flag_800f1710(this: u32, flag: u32) {
    let word = platform::read_u32(0x8042_8794);
    if platform::call2(0x800F_0F70, this, word) == 0 {
        return;
    }
    let key = platform::call2(0x800F_0F30, this, platform::read_u32(0x8042_8794));
    let lookup = platform::call1(0x8016_8400, this.wrapping_add(8));
    let mut slot = platform::GuestLocal::at_frame(0x08, lookup);
    let object = platform::call2(0x8023_B2A0, slot.as_ptr() as u32, key);
    let object_view = Obj800f1710::at(object as usize);
    if object == 0 {
        return;
    }
    let bits = object_view.flags();
    let bits = if flag != 0 { bits | 0x100 } else { bits & !0x100 };
    object_view.set_flags(bits);
}

/// Allocates a 56-byte node and fills its four flag bytes and trailing word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F2390`.
/// - Address: `0x800F2390`, extent 208 bytes, ending at the `bclr 20,0` at
///   `0x800F2460`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: allocates 56 bytes, runs `0x802C56D0` on it when non-null,
///   calls `0x802C32B0(node, owner)`, three times calls `0x802C8000` on
///   `node+8` with selectors `(0,0,1)`, `(1,0x80,1)`, `(2,0x82,1)`, copies the
///   four bytes at the source pointer to `+0x24..+0x27`, stores the word at
///   `+0x28`, and returns the node.
///
/// # Arguments
/// * `owner` - first argument forwarded to `0x802C32B0` (`r4`).
/// * `bytes` - pointer to four bytes copied to `+0x24`.
/// * `value` - word stored at `+0x28`.
///
/// # Returns
/// The new node, or zero when allocation failed.
///
/// # Safety
/// `bytes` must point at four readable bytes.
///
/// # Confidence
/// medium - allocations, calls and stores are literal; the three selector
/// triples are passed through unchanged.
pub unsafe fn create_bytes_node_800f2390(owner: u32, bytes: u32, value: u32) -> u32 {
    let mut node = platform::call1(0x802B_9210, 56);
    if node != 0 {
        node = platform::call1(0x802C_56D0, node);
    }
    platform::call2(0x802C_32B0, node, owner);
    platform::call4(0x802C_8000, node.wrapping_add(8), 0, 0, 1);
    platform::call4(0x802C_8000, node.wrapping_add(8), 1, 0x80, 1);
    platform::call4(0x802C_8000, node.wrapping_add(8), 2, 0x82, 1);
    for index in 0..4u32 {
        platform::write_u8(
            (node + 0x24 + index) as usize,
            platform::read_u8((bytes + index) as usize),
        );
    }
    Obj800f2390::at(node as usize).set_unk_28(value);
    node
}

/// Rebuilds a 192-entry, `0x54`-byte child table from the source and a word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F2D40`.
/// - Address: `0x800F2D40`, extent 160 bytes, ending at the `bclr 20,0` at
///   `0x800F2DE0`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: stores `*(source+4)` at `this+0x3F04`, calls `0x800F2B60` on
///   each of 192 children starting at `this+4`, then `0x800F2BC0(this,
///   source, arg)`, `0x800F3190(this, index)` for `index` 0..192, and
///   `0x800F2DF0`/`0x800F30C0` on `(this, source)`.
///
/// # Arguments
/// * `this` - object whose child table starts at `+4`.
/// * `source` - record whose `+4` word is copied and forwarded to the walks.
/// * `arg` - third argument to `0x800F2BC0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and `source` must be live; the child walks touch 192 records.
///
/// # Confidence
/// medium - the count, stride and calls are literal; the record contents are
/// only reached through their callees.
pub unsafe fn init_record_table_800f2d40(this: u32, source: u32, arg: u32) {
    let source_view = Obj800f2d40::at(source as usize);
    platform::write_u32(
        (this + 0x3F04) as usize,
        source_view.unk_4(),
    );
    let mut child = this.wrapping_add(4);
    for _ in 0..192u32 {
        platform::call1(0x800F_2B60, child);
        child = child.wrapping_add(0x54);
    }
    platform::call3(0x800F_2BC0, this, source, arg);
    for index in 0..192u32 {
        platform::call2(0x800F_3190, this, index);
    }
    platform::call2(0x800F_2DF0, this, source);
    platform::call2(0x800F_30C0, this, source);
}

/// Returns the word at `+0x4C` of the first of 192 records whose name matches.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F31E0`.
/// - Address: `0x800F31E0`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x800F3260`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: 192 records of `0x54` bytes, name at record `+4` compared with
///   `0x802E1AB4`; a match returns `*(this + index*0x54 + 0x4C)`, otherwise
///   the function returns `-1`.
///
/// # Arguments
/// * `this` - object owning the record array.
/// * `name` - name to find.
///
/// # Returns
/// The matching record's `+0x4C` word, or `0xFFFFFFFF`.
///
/// # Safety
/// `this` and `name` must be readable.
///
/// # Confidence
/// medium - the bound, stride, compare and return offset are literal.
pub unsafe fn find_course_no_800f31e0(this: u32, name: u32) -> u32 {
    let mut record = this.wrapping_add(4);
    for index in 0..192u32 {
        if platform::call2(0x802E_1AB4, record.wrapping_add(4), name) == 0 {
            return platform::read_u32((this + index * 0x54 + 0x4C) as usize);
        }
        record = record.wrapping_add(0x54);
    }
    0xFFFF_FFFF
}

/// Calls `0x800F33C0` on the first of 192 records whose name matches.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F3270`.
/// - Address: `0x800F3270`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x800F32EC`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: the same 192-record `0x54`-byte walk as `0x800F31E0`; on a
///   match it calls `0x800F33C0(this + index*0x54 + 4, arg)` and returns that
///   result, otherwise returns zero.
///
/// # Arguments
/// * `this` - object owning the record array.
/// * `name` - name to find.
/// * `arg` - forwarded to `0x800F33C0`.
///
/// # Returns
/// The callee's result, or zero when no record matches.
///
/// # Safety
/// `this` and `name` must be readable; the matched record must be accepted by
/// `0x800F33C0`.
///
/// # Confidence
/// medium - the bound, stride, compare and call are literal.
pub unsafe fn find_point_by_name_and_get_link_800f3270(this: u32, name: u32, arg: u32) -> u32 {
    let mut record = this.wrapping_add(4);
    for index in 0..192u32 {
        if platform::call2(0x802E_1AB4, record.wrapping_add(4), name) == 0 {
            return platform::call2(0x800F_33C0, this + index * 0x54 + 4, arg);
        }
        record = record.wrapping_add(0x54);
    }
    0
}

/// Finds the record index whose two four-byte fields match the arguments in
/// either order.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F5850`.
/// - Address: `0x800F5850`, extent 216 bytes, ending at the `bclr 20,0` at
///   `0x800F5928`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: loops `index < *(this+0x10)`, and for each gets two strings
///   from `0x800F5830(this, index)`; compares `first+1`/`second+5` (then the
///   swapped pair) with the two arguments using `0x802E1BD0(_, _, 4)`; the
///   first full match returns the index, otherwise `-1`.
///
/// # Arguments
/// * `this` - object whose `+0x10` word is the record count.
/// * `first` - first four-byte key (`r4`).
/// * `second` - second four-byte key (`r5`).
///
/// # Returns
/// The matching index, or `0xFFFFFFFF`.
///
/// # Safety
/// `this`, both keys and the returned strings must be readable.
///
/// # Confidence
/// medium - the loop, offsets and compares are literal; the two keys' meaning
/// is inferred from the four-byte compares.
pub unsafe fn find_matching_pair_800f5850(this: u32, first: u32, second: u32) -> u32 {
    let obj800f5850 = Obj800f5850::at(this as usize);
    let mut index = 0u32;
    while (index as i32) < obj800f5850.count() as i32 {
        let pair_a = platform::call2(0x800F_5830, this, index);
        let pair_b = platform::call2(0x800F_5830, this, index);
        let word_a = pair_a.wrapping_add(1);
        let word_b = pair_b.wrapping_add(5);
        let direct = platform::call3(0x802E_1BD0, word_a, first, 4) == 0
            && platform::call3(0x802E_1BD0, word_b, second, 4) == 0;
        let swapped = !direct && platform::call3(0x802E_1BD0, word_b, first, 4) == 0
            && platform::call3(0x802E_1BD0, word_a, second, 4) == 0;
        if direct || swapped {
            return index;
        }
        index += 1;
    }
    0xFFFF_FFFF
}

/// Looks up an object whose `+0x60` virtual `+0x58` slot returns a small code.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F6020`.
/// - Address: `0x800F6020`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800F60A4`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: `0x80162DB0(2, arg)` returns the candidate; when zero it stores
///   zero through `out` and returns zero. Otherwise it calls the actor vtable
///   at `+0x60` slot `+0x58`; when `(result-1)` is at most three it stores the
///   candidate through `out`, else zero, and returns the candidate.
///
/// # Arguments
/// * `arg` - passed as the second argument to `0x80162DB0`.
/// * `out` - word destination for the selected object (or zero).
///
/// # Returns
/// The candidate object, or zero when the lookup failed.
///
/// # Safety
/// `out` must be writable; a non-zero candidate must expose an actor vtable.
///
/// # Confidence
/// medium - the call, unsigned range test and stores are literal; the code
/// range `1..=4` is what the `addi -1`/`cmpli 3` pair means.
pub unsafe fn find_typed_object_800f6020(arg: u32, out: u32) -> u32 {
    let object = platform::call2(0x8016_2DB0, 2, arg);
    if object == 0 {
        platform::write_u32(out as usize, 0);
        return 0;
    }
    let code = crate::game::bases::actor_method0(object as usize, 0x58);
    if code.wrapping_sub(1) <= 3 {
        platform::write_u32(out as usize, object);
    } else {
        platform::write_u32(out as usize, 0);
    }
    object
}

/// Normalises a vector on the original stack slot and stores its heading.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F6410`.
/// - Address: `0x800F6410`, extent 164 bytes, ending at the `bclr 20,0` at
///   `0x800F64B4`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: copies the three floats at `vector` to `r1+0x14`, normalises
///   them with `0x80170980(&vector)`, and when `|x|` and `|z|` are both below
///   `0.1` (`r2-0x60D0`) rewrites the vector to `(0,0,-1)` (`r2-0x60CC`,
///   `r2-0x60C8`); then `0x801611C0(x, z)` is stored as a halfword at both
///   `this+0x102` and `this+0x108`.
///
/// # Arguments
/// * `this` - object receiving the two heading halfwords.
/// * `vector` - pointer to three readable floats (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `vector` must point at three readable floats; `this` must be writable.
///
/// # Confidence
/// medium - the constant comparisons, clamp values and stores are literal; the
/// two halfwords are inferred to be the same heading.
pub unsafe fn set_heading_from_vector_800f6410(this: u32, vector: u32) {
    let vector_view = Obj800f6410Vector::at(vector as usize);
    let obj800f6410 = Obj800f6410::at(this as usize);
    let mut normal = platform::GuestLocal::at_frame(
        0x14,
        [
            vector_view.unk_0(),
            vector_view.unk_4(),
            vector_view.unk_8(),
        ],
    );
    platform::call1(0x8017_0980, normal.as_ptr() as u32);
    let threshold = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60D0);
    if normal[0].abs() < threshold && normal[2].abs() < threshold {
        normal[0] = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60CC);
        normal[1] = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60CC);
        normal[2] = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60C8);
    }
    let heading = platform::guest_fn!(0x8016_11C0usize, fn(f32, f32) -> u32)(normal[0], normal[2]);
    obj800f6410.set_unk_102(heading as u16);
    obj800f6410.set_unk_108(heading as u16);
}

/// Builds a 32-byte range object and a 12-byte cursor, then dispatches the
/// cursor's virtual `+0x20` slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F6710`.
/// - Address: `0x800F6710`, extent 208 bytes, ending at the `bcctr 20,0` at
///   `0x800F67E0` (an unconditional tail call); the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: `0x8016A960(this+0x13C, -1, *(0x80377C48), 0, 0x20, 0)`;
///   `0x800DF180(*(0x8042A038)+4, a, b)` to `r1+0xC`; `0x80239E30(&r1+0xC,
///   c)` to `r1+8`; `0x8016A3A0(this+0x158, &r1+8, this+0x13C, 0x20, 1, 0)`;
///   allocates 12 bytes, initialises it with `0x8016A010` and vtable
///   `0x8031BC14`, stores it at `this+0x164`, and tail-calls its `+0x20`
///   virtual with `(this+0x13C, this+0x158)`.
///
/// # Arguments
/// * `this` - object owning the `+0x13C`, `+0x158` and `+0x164` blocks.
/// * `a` - first word forwarded to `0x800DF180`.
/// * `b` - second word forwarded to `0x800DF180`.
/// * `c` - word forwarded to `0x80239E30`.
///
/// # Returns
/// Nothing; the last call is a tail call whose result is dropped.
///
/// # Safety
/// `this` must be live and the new cursor must expose a callable `+0x20` slot.
///
/// # Confidence
/// medium - every call, allocation and store is literal; the two stack words
/// are the original's `r1+8`/`r1+0xC` slots.
pub unsafe fn create_smdl_with_callback_800f6710(this: u32, a: u32, b: u32, c: u32) {
    let obj800f6710 = Obj800f6710::at(this as usize);
    platform::call6(
        0x8016_A960,
        this.wrapping_add(0x13C),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0,
    );
    let found = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038).wrapping_add(4),
        a,
        b,
    );
    let mut first = platform::GuestLocal::at_frame(0x0C, found);
    let second = platform::call2(0x8023_9E30, first.as_ptr() as u32, c);
    let mut second = platform::GuestLocal::at_frame(0x08, second);
    platform::call6(
        0x8016_A3A0,
        this.wrapping_add(0x158),
        second.as_ptr() as u32,
        this.wrapping_add(0x13C),
        0x20,
        1,
        0,
    );
    let node = platform::call1(0x802B_9210, 12);
    if node != 0 {
        platform::call1(0x8016_A010, node);
        platform::write_u32(node as usize, 0x8031_BC14);
    }
    obj800f6710.set_unk_164(node);
    let vtable = platform::read_u32(node as usize);
    let slot = platform::read_u32((vtable + 0x20) as usize);
    let dispatch = platform::guest_fn!(slot as usize, fn(u32, u32, u32));
    dispatch(
        node,
        this.wrapping_add(0x13C),
        this.wrapping_add(0x158),
    );
    platform::call1(0x8016_A9B0, this.wrapping_add(0x13C));
}

/// Converts a two-float direction to an angle and forwards it with three
/// floats and the original stack halfword.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F69F0`.
/// - Address: `0x800F69F0`, extent 184 bytes, ending at the `bclr 20,0` at
///   `0x800F6AA8`; the preceding word is zero.
/// - Table: none - `unreferenced` in `work/phase15/v2/v07.tsv`; no data word
///   names it.
/// - Observed: `0x801611C0(*(vec), *(vec+8))` yields a halfword stored at
///   `r1+8`, then `0x800F6940(this, a, b, c, f1, f2, f3, &r1+8)` is called
///   with the three incoming floats.
///
/// # Arguments
/// * `this` - object forwarded as `r3`.
/// * `a`, `b`, `c` - integer arguments forwarded as `r4..r6`.
/// * `f1`, `f2`, `f3` - floats forwarded unchanged.
/// * `vec` - pointer to two floats at `+0` and `+8` (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `vec` must point at two readable floats; `0x800F6940` must accept them.
///
/// # Confidence
/// medium - the calls, float moves and stack slot are literal; the angle's
/// units come from `0x801611C0`.
pub unsafe fn init_demo_jump_facing_direction_800f69f0(
    this: u32,
    a: u32,
    b: u32,
    c: u32,
    f1: f32,
    f2: f32,
    f3: f32,
    vec: u32,
) {
    let vec_view = Obj800f69f0::at(vec as usize);
    let angle = platform::guest_fn!(0x8016_11C0usize, fn(f32, f32) -> u32)(
        vec_view.unk_0(),
        vec_view.unk_8(),
    );
    let mut halfword = platform::GuestLocal::at_frame(0x08, angle as u16);
    let draw = platform::guest_fn!(
        0x800F_6940usize,
        fn(u32, u32, u32, u32, f32, f32, f32, u32)
    );
    draw(
        this,
        a,
        b,
        c,
        f1,
        f2,
        f3,
        halfword.as_ptr() as u32,
    );
}

/// Releases the two embedded children at `+0x58` and `+0x1C`, then optionally
/// frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C0F10`.
/// - Address: `0x800C0F10`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x800C0F94`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: null gate on `r3`; the `addic.` chains `this+0x40` -> `+0x18`
///   and `this+4` -> `+0x18` (dead null tests on a valid base) reach
///   `0x8015F9F0(this+0x58, 0)` and `0x8015F9F0(this+0x1C, 0)`; a positive
///   `r4` then runs `0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values free the allocation (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs both child destructors and may free the object.
///
/// # Safety
/// A non-null `this` must be a live object accepted by `0x8015F9F0`, and
/// `0x802B9280` must own its allocation when `deleting > 0`.
///
/// # Confidence
/// medium - the two calls, the `0x18` biases and the free guard are literal;
/// the dead `addic.` tests are compiler null checks on embedded members.
pub unsafe fn destroy_object_800c0f10(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F9F0, this.wrapping_add(0x58), 0);
        platform::call2(0x8015_F9F0, this.wrapping_add(0x1C), 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Advances a scene-mode state byte when the mode table reports a change.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0FE0`.
/// - Address: `0x800D0FE0`, extent 280 bytes, ending at the `bclr 20,0` at
///   `0x800D10F8`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: `0x802DCD74` saves `r27..r31`; `context = *(0x8042A1C8)`,
///   `state = *(context+0x1204)`; returns when `state+0x297` is non-zero;
///   `0x8005F900(*(this+0xC))` must return non-zero; the `+0x1C` word of
///   `*(*(0x80429F50) + 4 + index*4)` sets/clears bits `0x4`/`0x8` of
///   `this+0x14` (only in modes `1`/`0`); when that value changes, stores it
///   at `this+0x14` and `state+0x284`; otherwise virtual slot `+0x20` of
///   `*(0x80377C88 + index*4)` is called with `2304`; a non-zero result sets
///   `state+0x296`, also `state+0x298` in mode `0`, and `this+4 = 6`; a zero
///   result falls back to `0x800B53A0(index)`, which sets `state+0x299`,
///   `state+0x284 = 1` and `this+4 = 6`.
///
/// # Arguments
/// * `this` - state object whose `+0x0C` index, `+0x14` mode and `+4` step are
///   updated (`r3`).
///
/// # Side effects
/// Calls the player factory, a virtual slot and the fallback; writes the state
/// record and the step word.
///
/// # Safety
/// The global context (`0x8042A1C8`), manager table (`0x80429F50`), object
/// table (`0x80377C88`) and the referenced objects must be live.
///
/// # Confidence
/// medium - every offset, mask, branch and call is literal; the role of the
/// `+0x14`/`+0x284` pair as a mode is inferred from the two bit tests.
pub unsafe fn update_player_mode_choice_input_800d0fe0(this: u32) {
    let obj800d0fe0 = Obj800d0fe0::at(this as usize);
    let context = read_u32(0x8042_A1C8);
    let context_view = Obj800d0100::at(context as usize);
    let state = context_view.state();
    let state_view = Obj800d0fe0::at(state as usize);
    if state_view.unk_297() != 0 {
        return;
    }
    let mut mode = obj800d0fe0.mode();
    let table = read_u32(0x8042_9F50);
    let index = obj800d0fe0.index();
    if platform::call1(0x8005_F900, index) == 0 {
        return;
    }
    let entry = read_u32((table.wrapping_add(index << 2) as usize).wrapping_add(4));
    let entry_view = Obj800d0fe0Entry::at(entry as usize);
    let flags = entry_view.flags();
    if flags & 0x4 != 0 && mode == 1 {
        mode = 0;
    }
    if flags & 0x8 != 0 && mode == 0 {
        mode = 1;
    }
    if mode != obj800d0fe0.mode() {
        obj800d0fe0.set_mode(mode);
        state_view.set_unk_284(mode);
        return;
    }
    let object = read_u32((0x8037_7C88u32.wrapping_add(index << 2)) as usize);
    if crate::game::bases::vmethod1(object as usize, 0x20, 2304) != 0 {
        state_view.set_unk_296(1);
        if mode == 0 {
            state_view.set_unk_298(1);
        }
        obj800d0fe0.set_unk_4(6);
    } else if platform::call1(0x800B_53A0, index) != 0 {
        state_view.set_unk_299(1);
        state_view.set_unk_284(1);
        obj800d0fe0.set_unk_4(6);
    }
}

/// Arms one of two scene transitions selected by the `0x8042A1C8` context.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D1100`.
/// - Address: `0x800D1100`, extent 140 bytes, ending at the `bclr 20,0` at
///   `0x800D118C`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: `context = *(0x8042A1C8)`, `state = *(context+0x1204)`; returns
///   when `state+0x297` is non-zero; when `state+0x284 == 1`, sets `this+0x1B`
///   and byte `0x80429FE0` to `1` and `this+4` to `0`; otherwise tests bit 27
///   (`0x10`) of word `0x80429F80`: when set, `0x800B0DB0(5)` then
///   `0x800E1E60(11, 0, 0)`; when clear, `0x80102260(3, 0, 2, 5)`.
///
/// # Arguments
/// * `this` - state object whose `+0x1B` flag and `+4` step are written (`r3`).
///
/// # Side effects
/// Writes two flags in the first branch; otherwise calls one of two transition
/// helpers.
///
/// # Safety
/// The global context (`0x8042A1C8`) and the scene globals must be live.
///
/// # Confidence
/// medium - the context chain, the three branches and every argument are
/// literal; the `+0x284`/`+0x1B` meaning is inferred from neighbouring bodies.
pub unsafe fn start_next_scene_by_context_state_800d1100(this: u32) {
    let obj800d0fe0 = Obj800d0fe0::at(this as usize);
    let context = read_u32(0x8042_A1C8);
    let context_view = Obj800d0100::at(context as usize);
    let state = context_view.state();
    let state_view = Obj800d0fe0::at(state as usize);
    if state_view.unk_297() != 0 {
        return;
    }
    if state_view.unk_284() == 1 {
        obj800d0fe0.set_unk_1b(1);
        write_u8(0x8042_9FE0, 1);
        obj800d0fe0.set_unk_4(0);
    } else if read_u32(0x8042_9F80) & 0x10 != 0 {
        platform::call1(0x800B_0DB0, 5);
        platform::call3(0x800E_1E60, 11, 0, 0);
    } else {
        platform::call4(0x8010_2260, 3, 0, 2, 5);
    }
}

/// Builds a record with eight register fields and one stacked byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D2610`.
/// - Address: `0x800D2610`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x800D268C`; the following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d02.tsv`; no data word
///   names this start.
/// - Observed: `stwu r1,-0x10`; stores `r4` at `+4`, the byte
///   `*(0x8042CA20 + r9)` at `+0x20`, the low bytes of `r10` and of the first
///   stacked word (`r1+0x1B`) at `+0x22`/`+0x23`, and `r6`/`r7`/`r8` at
///   `+0x28`/`+0x2C`/`+0x30`; `0x80160AD0(this+0x34, 0, 8)`; the low byte of
///   `r5` at `+0x3C`; `0x800D2510(this)`; `0x800D2690(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object being initialised (r3).
/// * `arg4` - word stored at `+4` (r4).
/// * `arg5` - low byte stored at `+0x3C` (r5).
/// * `arg6` - word stored at `+0x28` (r6).
/// * `arg7` - word stored at `+0x2C` (r7).
/// * `arg8` - word stored at `+0x30` (r8).
/// * `arg9` - index into the byte table at `0x8042CA20` (r9).
/// * `arg10` - low byte stored at `+0x22` (r10).
/// * stacked - first stack argument; its low byte is stored at `+0x23`
///   (`r1+0x18`, read as the byte at `r1+0x1B`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Fills the record and runs the two `0x800D2510`/`0x800D2690` initialisers.
///
/// # Safety
/// `this` must be a writable 0x40-byte record; the table at `0x8042CA20` must
/// be readable.
///
/// # Confidence
/// medium - every offset, call and store order is literal; the stacked byte is
/// read from the original frame slot so a guest caller's argument is preserved.
pub unsafe fn init_pole_rope_800d2610(
    this: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
    arg9: u32,
    arg10: u32,
) -> u32 {
    let d_pole_rope = DPoleRope::at(this as usize);
    let stacked = platform::GuestLocal::at_frame_unwritten(0x1B, 0u8);
    let stacked_byte = *stacked;
    d_pole_rope.set_unk_4(arg4);
    d_pole_rope.set_unk_20(read_u8(0x8042_CA20usize.wrapping_add(arg9 as usize)));
    d_pole_rope.set_unk_22(arg10 as u8);
    d_pole_rope.set_unk_23(stacked_byte);
    d_pole_rope.set_unk_28(arg6);
    d_pole_rope.set_unk_2c(arg7);
    d_pole_rope.set_unk_30(arg8);
    platform::call3(0x8016_0AD0, this.wrapping_add(0x34), 0, 8);
    d_pole_rope.set_unk_3c(arg5 as u8);
    platform::call1(0x800D_2510, this);
    platform::call1(0x800D_2690, this)
}

// ---------------------------------------------------------------------------
// Slice `work/phase15/deferred/d03.tsv` - large/oblique bodyless starts, lane
// P92. These six starts were deferred from the standard-prologue slices; each
// is reached by no data word (`pointers` is `0` in the slice), has no
// `functions.tsv` row and is staged here without a ledger row. The other
// twenty-two starts are float/vector state machines or jump-table loops that
// could not be settled safely; `work/phase15/lane-P92.md` lists them.
// ---------------------------------------------------------------------------

/// Applies one global state record through the `0x80377C88` handler table.
///
/// # Safety
/// `record` must point at a readable record whose `+0x55` byte can be read.
unsafe fn apply_flag_record(record: u32, slot: u32, arg: u32) {
    let record_view = Obj800d8960::at(record as usize);
    let entry = read_u32(0x8042_7F68u32.wrapping_add(slot.wrapping_mul(4)) as usize);
    let entry_view = RecApplyFlagRecord::at(entry as usize);
    let word0 = entry_view.unk_0();
    let word1 = entry_view.unk_4();
    if record_view.present() != 0 {
        let id = record_view.object_id().wrapping_mul(4);
        let target = read_u32(0x8037_7C88u32.wrapping_add(id) as usize);
        platform::call4(0x802B_C980, target, word1, word0, arg);
    }
}

/// Sets the `+0x39` byte and ORs `flags` into the `+0x30` word of a controller,
/// after pushing the state through up to four global flag records.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D8D30`.
/// - Address: `0x800D8D30`, extent 256 bytes, ending at the `bclr 20,0` at
///   `0x800D8E30`; the next word is zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: `extsb.` the `r4` byte; a negative index applies the record at
///   `[0x8042A028] + (index << 2) + 4` once, a non-negative index applies the
///   four records at `[0x8042A028] + 4, 8, 0xC, 0x10`; each record whose
///   `+0x55` byte is non-zero dispatches `[0x80377C88 + record[4]*4]` through
///   `0x802BC980(handler, entry[1], entry[0], arg)`; `entry` is
///   `[0x80427F68 + slot*4]`; finally `stb r4,0x39(this)` and
///   `stw (this[0x30] | flags),0x30(this)`.
///
/// # Arguments
/// * `this` - controller object (`r3`).
/// * `index` - signed byte (`r4`) selecting one record or the four-record run.
/// * `slot` - index (`r5`) into the entry table at `0x80427F68`.
/// * `flags` - mask (`r6`) ORed into `this+0x30`.
/// * `arg` - fourth handler argument (`r7`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four handler calls and the two `this` stores.
///
/// # Confidence
/// medium - every offset, branch and call is literal; the meaning of the
/// records and the `0x802BC980` handler is inferred from the shared shape.
pub unsafe fn apply_flags_to_records_800d8d30(this: u32, index: u32, slot: u32, flags: u32, arg: u32) {
    let obj800d8d30 = Obj800d8d30::at(this as usize);
    let signed = index as u8 as i8 as i32;
    if signed >= 0 {
        let base = read_u32(0x8042_A028);
        let record = read_u32(
            base
                .wrapping_add((signed as u32).wrapping_shl(2))
                .wrapping_add(4) as usize,
        );
        apply_flag_record(record, slot, arg);
    } else {
        let base = read_u32(0x8042_A028);
        for i in 0..4u32 {
            let record = read_u32(
                base
                    .wrapping_add(i.wrapping_mul(4))
                    .wrapping_add(4) as usize,
            );
            apply_flag_record(record, slot, arg);
        }
    }
    obj800d8d30.set_unk_39(index as u8);
    obj800d8d30.set_unk_30(obj800d8d30.unk_30() | flags);
}

/// Before saving: collects the game's current values (player records, map state)
/// into the save record.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E1690`.
/// - Address: `0x800E1690`, extent 428 bytes, ending at the `bclr 20,0` at
///   `0x800E183C`; the next word is the `stwu r1` of `0x800E1840`.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: `r31 = 0x800E0380(this, -1)`; `0x800B5400`; then
///   `0x800CE100(r31, [0x80429CC0])`; a four-step loop reads the index word
///   from `0x80354E60 + 4i` and calls `0x800CE060`, `0x800CE080`,
///   `0x800CE0A0`, `0x800CE0C0` and `0x800CE0E0` with the low bytes of the
///   parallel tables at `0x80354E70`, `0x80354E90`, `0x80354E80` and the
///   sign-extended byte of `0x80354EA0`; a ten-by-four loop calls
///   `0x800BBBB0(player, i, j)`, passes its three words masked to bytes to
///   `0x800CE470`/`0x800CE4B0`/`0x800CE4F0`, then passes
///   `player[0x395 + i]` to `0x800CE530`; finally `0x800BBC70(player, 4)`
///   feeds `0x800CE550`, `player[0x380]` goes to `r31+7`, and bit 0 of
///   `r31+2` is cleared.
///
/// # Arguments
/// * `this` - player argument (`r3`) handed to `0x800E0380`.
///
/// # Returns
/// Nothing; the built object is not returned.
///
/// # Side effects
/// Builds and initialises the table object and copies ten record groups.
///
/// # Confidence
/// medium - every table base, loop bound and call is literal; the roles of the
/// setters are inferred from their identical `(object, index, value)` shape.
pub unsafe fn populate_object_tables_800e1690(this: u32) {
    let object = platform::call2(0x800E_0380, this, 0xFFFF_FFFF);
    let object_view = Obj800e1690::at(object as usize);
    let player = read_u32(0x8042_9F7C);
    let player_view = Obj800e1690Player::at(player as usize);
    let _ = platform::call1(0x800B_5400, object);
    platform::call2(0x800C_E100, object, read_u32(0x8042_9CC0));
    for i in 0..4u32 {
        let index = read_u32((0x8035_4E60u32.wrapping_add(i.wrapping_mul(4))) as usize);
        platform::call3(0x800C_E060, object, index, i);
        let scaled = index.wrapping_mul(4);
        let a = read_u32(0x8035_4E70u32.wrapping_add(scaled) as usize) & 0xFF;
        platform::call3(0x800C_E080, object, index, a);
        let b = read_u32(0x8035_4E90u32.wrapping_add(scaled) as usize) & 0xFF;
        platform::call3(0x800C_E0A0, object, index, b);
        let c = read_u32(0x8035_4E80u32.wrapping_add(scaled) as usize) & 0xFF;
        platform::call3(0x800C_E0C0, object, index, c);
        let d = read_u32(0x8035_4EA0u32.wrapping_add(scaled) as usize) as u8 as i8 as i32 as u32;
        platform::call3(0x800C_E0E0, object, index, d);
    }
    for group in 0..10u32 {
        let mut sub = 0u32;
        while sub < 4 {
            let node = platform::call3(0x800B_BBB0, player, group, sub);
            let node_view = Obj800e1690Node::at(node as usize);
            let w0 = node_view.unk_0() & 0xFF;
            platform::call4(0x800C_E470, object, group, sub, w0);
            let w1 = node_view.unk_4() & 0xFF;
            platform::call4(0x800C_E4B0, object, group, sub, w1);
            let w2 = node_view.unk_8() & 0xFF;
            platform::call4(0x800C_E4F0, object, group, sub, w2);
            sub += 1;
        }
        let byte = platform::read_u8(
            player.wrapping_add(group & 0xFF) as usize + 0x395,
        );
        platform::call3(0x800C_E530, object, group, byte as u32);
    }
    let value = platform::call2(0x800B_BC70, player, 4);
    platform::call2(0x800C_E550, object, value);
    object_view.set_unk_7(player_view.unk_380());
    object_view.set_unk_2(object_view.unk_2() & 0xFE);
}

/// Runs one frame of the stage timer/countdown when the game mode is idle.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E3930`.
/// - Address: `0x800E3930`, extent 296 bytes, ending at the `bclr 20,0` at
///   `0x800E3A58`; the next word is zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: returns when `[0x8042A220]` is non-zero, when the byte at
///   `0x80315B9D` is `0x28` or `0x23`, or when `[0x8042A21F]` is non-zero;
///   the virtual `+0x10` slot of `[0x8042A440]` must return `1`; then
///   `0x800B3B50(-1)` must be zero, `this+0xC` must be zero and `this+4` must
///   be non-zero before 92 is subtracted (clamped to 0 with a `0x800E3A60`
///   call); with `this+0xA` and `this+0xB` clear, the quotient
///   `(this[4]+4095) >> 12` must be `<= 100`, then `this+0xB` is set and
///   `0x8019BC50([0x8042A4A8], 16)` runs; finally `0x80101960()`'s non-zero
///   result receives the same quotient through `0x80159AC0`.
///
/// # Arguments
/// * `this` - timer object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts the timer down, sets `this+0xB`, and may call the message helper.
///
/// # Confidence
/// medium - every global, branch and constant is literal; the two globals at
/// `0x8042A220`/`0x8042A21F` and the `0x80159AC0` call are inferred scheduler
/// state from their use.
pub unsafe fn tick_stage_timer_800e3930(this: u32) {
    let d_stage_timer = DStageTimer::at(this as usize);
    if read_u32(0x8042_A220) != 0 {
        return;
    }
    let state = platform::read_u8(0x8031_5B9D);
    if state == 0x28 || read_u8(0x8042_A21F) != 0 || state == 0x23 {
        return;
    }
    let object = read_u32(0x8042_A440);
    // 0x800E3990: the cntlzw idiom continues only when the result is 1;
    // every other exit below goes to the tail at 0x800E3A28, not epilogue.
    if crate::game::bases::vmethod0(object as usize, 0x10) == 1
        && platform::call1(0x800B_3B50, 0xFFFF_FFFF) == 0
        && d_stage_timer.unk_c() == 0
    {
        let mut timer = d_stage_timer.unk_4();
        if timer != 0 {
            timer = timer.wrapping_sub(92);
            d_stage_timer.set_unk_4(timer);
            if (timer as i32) < 0 {
                d_stage_timer.set_unk_4(0);
                platform::call1(0x800E_3A60, this);
            }
            if d_stage_timer.unk_a() == 0 {
                let quotient = ((d_stage_timer.unk_4() as i32).wrapping_add(4095) >> 12) as i16;
                if quotient <= 100 && d_stage_timer.unk_b() == 0 {
                    d_stage_timer.set_unk_b(1);
                    platform::call2(0x8019_BC50, read_u32(0x8042_A4A8), 16);
                }
            }
        }
    }
    let player = platform::guest_fn!(0x8010_1960usize, fn() -> u32)();
    if player != 0 {
        let count = ((d_stage_timer.unk_4() as i32).wrapping_add(4095) >> 12) as i16;
        platform::call2(0x8015_9AC0, player, count as u32);
    }
}

/// Initialises the `0x800EE4D0` object from a three-float parameter block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EE4D0`.
/// - Address: `0x800EE4D0`, extent 316 bytes, ending at the `bclr 20,0` at
///   `0x800EE60C`; the next word is the `stwu r1` of `0x800EE610`.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: the three floats at `r7` go to `this+0xBDC..+0xBE4`, `+0xB64`
///   is cleared, `0x802B9210(28)` allocates a node whose first word is
///   `0x803214B0` and stores it at `+0xBF4`, `+0x7C8..+0x7D0` are cleared,
///   then `0x800EE610(this, r4)`, `0x800EFB50(this)`,
///   `0x800EE930(this, r4, r5, r6)`, `0x800FD590(this+0x7DC, this+8)` and
///   `0x800B3F50(this+8, 0)` run; when `[0x8042A24D]==2` and
///   `[0x8042A24E]==1`, `0x800EEFF0(this, player[0x380], 1)` runs;
///   `0x800F17B0(this, 0)` follows, `+0xB7C..+0xB94` (seven words) become
///   `-1`, and `1` is returned.
///
/// # Arguments
/// * `this` - object (`r3`).
/// * `arg4` - value forwarded to `0x800EE610` and `0x800EE930` (`r4`).
/// * `arg5`, `arg6` - third and fourth `0x800EE930` arguments (`r5`, `r6`).
/// * `params` - pointer to the three floats (`r7`).
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Allocates the `+0xBF4` node, clears and fills the listed fields and runs the
/// five initialisers.
///
/// # Confidence
/// medium - every call, offset and store is literal; the node's class and the
/// `0x800EE610`/`0x800EFB50`/`0x800EE930` roles are inferred from their
/// argument shape.
pub unsafe fn init_wm_map_model_800ee4d0(this: u32, arg4: u32, arg5: u32, arg6: u32, params: u32) -> u32 {
    let obj800ee2b0 = Obj800ee2b0::at(this as usize);
    let p = params as usize;
    let p_view = Obj800ee4d0P::at(p);
    obj800ee2b0.set_unk_bdc(p_view.unk_0());
    obj800ee2b0.set_unk_be0(p_view.unk_4());
    obj800ee2b0.set_unk_be4(p_view.unk_8());
    obj800ee2b0.set_item_array(0);
    let node = platform::call1(0x802B_9210, 28);
    let node_view = Obj800ee4d0::at(node as usize);
    if node != 0 {
        node_view.set_unk_0(0x8032_14B0);
        node_view.set_unk_4(0);
        node_view.set_unk_8(0);
        node_view.set_unk_c(0);
        node_view.set_unk_d(0);
        node_view.set_unk_e(0);
        node_view.set_unk_18(0);
    }
    obj800ee2b0.set_child(node);
    obj800ee2b0.set_unk_7d0(0);
    obj800ee2b0.set_unk_7cc(0);
    obj800ee2b0.set_unk_7c8(0);
    platform::call2(0x800E_E610, this, arg4);
    let _ = platform::call1(0x800E_FB50, this);
    platform::call4(0x800E_E930, this, arg4, arg5, arg6);
    platform::call2(0x800F_D590, this.wrapping_add(0x7DC), this.wrapping_add(8));
    platform::call2(0x800B_3F50, this.wrapping_add(8), 0);
    if platform::read_u8(0x8042_A24D) == 2 && platform::read_u8(0x8042_A24E) == 1 {
        let player = read_u32(0x8042_9F7C);
        let player_view = Obj800e1690Player::at(player as usize);
        let index = player_view.unk_380();
        platform::call3(0x800E_EFF0, this, index as u32, 1);
    }
    platform::call2(0x800F_17B0, this, 0);
    for offset in [0xB7Cu32, 0xB80, 0xB84, 0xB88, 0xB8C, 0xB90, 0xB94] {
        write_u32(this.wrapping_add(offset) as usize, 0xFFFF_FFFF);
    }
    1
}

/// Toggles the 15-entry `+0xD8 + slot*72` panel run and returns whether
/// `0x800F0730` produced no change.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EF430`.
/// - Address: `0x800EF430`, extent 316 bytes, ending at the `bclr 20,0` at
///   `0x800EF56C`; the next word is the `stwu r1` of `0x800EF570`.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: fifteen iterations load `f1 = [0x802F3320 + 4i]` and call
///   `0x801690E0(this + this[0xB6C]*72 + 0xD8, f1)`; when that returns non-zero
///   a `9`-byte buffer at `r1+8` is formatted by `0x802E16E8(buffer, 9,
///   0x8032BAEC, i)` with a `0` terminator at `+8`, and
///   `0x80103310([0x8042A26C], 0x2B, this+8, buffer, 0, 0)` runs; for `i != 14`
///   `0x801051D0([0x8042A27C], 0x38, this+8, buffer, 1)` then
///   `0x80101080([0x8042A1A0])` run, while `i == 14` runs
///   `0x80101070([0x8042A1A0])` then `0x801051D0(..., 0x39, this+8,
///   0x8032BAF8, 1)`; the same container is polled through `0x80169020`, and
///   when it is non-zero `0x801034E0([0x8042A26C], this[0xB7C])` and
///   `0x801055D0([0x8042A27C], this[0xB94])` run; the result is
///   `(cntlzw(0x800F0730(this)) >> 5)`, i.e. `1` when that call returned `0`.
///
/// # Arguments
/// * `this` - panel manager (`r3`).
///
/// # Returns
/// `1` when `0x800F0730(this)` returned `0`, otherwise `0`.
///
/// # Side effects
/// Enables the panel(s), formats and pushes the label strings, and refreshes
/// the linked state.
///
/// # Confidence
/// medium - every branch, table base and call is literal; the `0x80101070`/
/// `0x80101080` pair and the panel string are inferred from the alternating
/// `0x38`/`0x39` uses.
pub unsafe fn play_anim_frame_sounds_until_stop_800ef430(this: u32) -> u32 {
    let obj800ef370 = Obj800ef370::at(this as usize);
    let mut buffer = platform::GuestLocal::at_frame(0x08, [0u8; 9]);
    for i in 0..15u32 {
        let container = this
            .wrapping_add(obj800ef370.unk_b6c().wrapping_mul(72))
            .wrapping_add(0xD8);
        let value = Dat802f3320::at(0x802F_3320).unk_0_by_4((i as usize));
        let check = platform::guest_fn!(0x8016_90E0usize, fn(u32, f32) -> u32);
        if check(container, value) == 0 {
            continue;
        }
        let format = platform::guest_fn!(0x802E_16E8usize, fn(u32, u32, u32, u32) -> u32);
        format(buffer.as_ptr() as u32, 9, 0x8031_BAEC, i);
        // observed 0x800EF498: the terminator is stored after the format call.
        buffer[8] = 0;
        platform::call6(
            0x8010_3310,
            read_u32(0x8042_A26C),
            0x2B,
            this.wrapping_add(8),
            buffer.as_ptr() as u32,
            0,
            0,
        );
        if i != 14 {
            platform::call5(
                0x8010_51D0,
                read_u32(0x8042_A27C),
                0x38,
                this.wrapping_add(8),
                buffer.as_ptr() as u32,
                1,
            );
            platform::call1(0x8010_1080, read_u32(0x8042_A1A0));
        } else {
            platform::call1(0x8010_1070, read_u32(0x8042_A1A0));
            platform::call5(
                0x8010_51D0,
                read_u32(0x8042_A27C),
                0x39,
                this.wrapping_add(8),
                0x8031_BAF8,
                1,
            );
        }
    }
    let container = this
        .wrapping_add(obj800ef370.unk_b6c().wrapping_mul(72))
        .wrapping_add(0xD8);
    if platform::call1(0x8016_9020, container) != 0 {
        platform::call2(0x8010_34E0, read_u32(0x8042_A26C), obj800ef370.unk_b7c());
        platform::call2(0x8010_55D0, read_u32(0x8042_A27C), obj800ef370.unk_b94());
    }
    (platform::call1(0x800F_0730, this) == 0) as u32
}

/// Tries four pointer-to-member descriptors with two mode bytes and commits
/// the first that answers `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7880`.
/// - Address: `0x800D7880`, extent 244 bytes, ending at the `bclr 20,0` at
///   `0x800D7974`; the next word is zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d03.tsv`; no data word
///   points at the start.
/// - Observed: `r28 = 0x800D7780(this)`; an eight-step loop uses descriptor
///   `0x802F2C58 + (i & 3)*12` with `[0x8042CB00 + (i>>2)*4]` in `r7` and
///   stack `0.0`/`0` in `r4`/`r5`, calls it through the `0x802DCBFC` PMF
///   dispatcher with `r3=this`, `r6=r28`, and on a non-zero answer stores
///   `[0x8042A200]` at `this+0x70`, the mode byte at `this+0x74`, dispatches
///   virtual `+0x18` with `[0x80328AA0 + (i&3)*4]`, and stops; both the success
///   and the exhausted path call `0x800D7480(this)`.
///
/// # Arguments
/// * `this` - object (`r3`) whose descriptor is tried.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to eight PMF dispatches, the two `this` stores on success, and the
/// `0x800D7480` tail call.
///
/// # Confidence
/// medium - the do/while shape, descriptor stride and both tables are literal;
/// the descriptor roles are inferred from the dispatcher and the mode table.
pub unsafe fn select_go_and_come_move_handler_800d7880(this: u32) {
    let obj800d7880 = Obj800d7880::at(this as usize);
    let owner = platform::call1(0x800D_7780, this);
    let zero_float = platform::GuestLocal::at_frame(0x0C, 0.0f32);
    let zero_word = platform::GuestLocal::at_frame(0x08, 0u32);
    for i in 0..8u32 {
        let index = i & 3;
        let mode = read_u32(0x8042_CB00u32.wrapping_add((i >> 2).wrapping_mul(4)) as usize);
        let (target, receiver) = crate::runtime::cpp::ptmf_scall_target(
            this as usize,
            crate::runtime::cpp::Descriptor::new(0x802F_2C58 + (index as usize) * 12),
        );
        let call = platform::guest_fn!(target, fn(usize, u32, u32, u32, u32) -> u32);
        let answer = call(
            receiver,
            zero_float.as_ptr() as u32,
            zero_word.as_ptr() as u32,
            owner,
            mode,
        );
        if answer != 0 {
            obj800d7880.set_unk_70(read_u32(0x8042_A200));
            obj800d7880.set_unk_74(mode as u8);
            crate::game::bases::vmethod1(
                this as usize,
                0x18,
                read_u32(0x8031_8AA0u32.wrapping_add(index.wrapping_mul(4)) as usize),
            );
            break;
        }
    }
    let _ = platform::call1(0x800D_7480, this);
}

// ---------------------------------------------------------------------------
// 0x800FCBB0 - advance one shell/course selection cell
// ---------------------------------------------------------------------------

/// Advances the selected shell cell: latches a pending timer or runs the
/// probe/commit pair and reports whether a state change happened.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FCBB0`.
/// - Address: `0x800FCBB0`, extent 240 bytes, ending at the `bclr 20,0` at
///   `0x800FCC9C`; the preceding word is zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; reached from
///   the direct `0x800F_CBB0` call in the world-map update.
/// - Observed: `lbz r28,-0x5433(r13)` / `lwz r30,-0x5704(r13)` before the
///   `0x800FCA50` gate; a zero gate stores `42` at both `+0x395` and `+0x39F`
///   of `context+index`. Otherwise a zero `+0x3A9` runs `0x800FCDC0(index)`;
///   a hit calls `0x800FCDB0()`, latches `+0x3A9=1`, copies `+0x395` to
///   `+0x39F`, sets `+0x395=42` and returns 1; a miss returns
///   `0x800FCCA0(index)`. A nonzero `+0x3A9` runs `0x800FCDA0()`, decrements
///   `+0x3A9`, and calls `0x800FCCA0(index)` when it reaches zero.
///
/// # Arguments
/// None; the index and context come from `r13-0x5433` and `r13-0x5704`.
///
/// # Returns
/// `1` after a commit, otherwise the `0x800FCCA0` result (or `0`).
///
/// # Safety
/// The shell byte, context pointer and the four tabled callees must be live.
///
/// # Confidence
/// medium - every branch, offset, byte and callee is literal; the exact
/// meaning of `+0x3A9` (a pending-action counter) is inferred from the
/// decrement/latch pair.
pub unsafe fn step_toad_help_course_select_800fcbb0() -> u32 {
    let index = platform::read_u8(crate::boot::entry::SDA1_BASE - 0x5433);
    let context = platform::read_u32(crate::boot::entry::SDA1_BASE - 0x5704);
    let gate = platform::guest_fn!(0x800F_CA50usize, fn() -> u32)();
    if gate == 0 {
        let cell = context.wrapping_add(index as u32) as usize;
        Obj800fcbb0::at(cell).set_unk_39f(42);
        Obj800fcbb0::at(cell).set_unk_395(42);
        return 0;
    }

    let cell = context.wrapping_add(index as u32) as usize;
    if Obj800fcbb0::at(cell).unk_3a9() == 0 {
        let found = platform::guest_fn!(0x800F_CDC0usize, fn(u32) -> u32)(index as u32);
        if found != 0 {
            platform::guest_fn!(0x800F_CDB0usize, fn())();
            Obj800fcbb0::at(cell).set_unk_3a9(1);
            let previous = Obj800fcbb0::at(cell).unk_395();
            Obj800fcbb0::at(cell).set_unk_39f(previous);
            Obj800fcbb0::at(cell).set_unk_395(42);
            return 1;
        }
        return platform::guest_fn!(0x800F_CCA0usize, fn(u32) -> u32)(index as u32);
    }

    let cleared = platform::guest_fn!(0x800F_CDA0usize, fn() -> u32)();
    if cleared != 0 {
        let pending = Obj800fcbb0::at(cell).unk_3a9().wrapping_sub(1);
        Obj800fcbb0::at(cell).set_unk_3a9(pending);
    }
    if Obj800fcbb0::at(cell).unk_3a9() == 0 {
        return platform::guest_fn!(0x800F_CCA0usize, fn(u32) -> u32)(index as u32);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800F2530 - drive the four interface slots of one model node
// ---------------------------------------------------------------------------

/// Builds the interface descriptor for `[this+8]`, sets both presets and
/// dispatches the four interface calls, ending with the matrix copy.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F2530`.
/// - Address: `0x800F2530`, extent 216 bytes, ending at the `bclr 20,0` at
///   `0x800F2604`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `0x802CDD00(&r1+0x10, [this+8])` fills the 16-byte descriptor
///   and `0x802CDF40(&descriptor, 1)` sets both presets. Slot `+0x20` runs
///   twice on `[this+8]` with `(2,0)` and `(2,1)`; slot `+0x0C` runs on the
///   descriptor's object with `(1,0,0)` and `(4,0,&r1+0x20)`. Between them
///   `0x80164B30()` is stored at `r1+8`, `0x802540B0(&r1+8,&r1+0x20)` copies
///   the 0x30-byte matrix, and `0x802CE2A0(&descriptor,0)` destroys it.
///
/// # Arguments
/// * `this` - object whose `+8` slot is the model node (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+8` must hold a node with a readable vtable; the stack descriptor and
/// matrix must fit their frame slots.
///
/// # Confidence
/// high - every call, slot, argument and stack offset is literal; the
/// descriptor/matrix sizes come from `0x802CDD00` and `0x802540B0`.
pub unsafe fn calc_shadow_volume_model_800f2530(this: u32) {
    let base = this as usize;
    let base_view = Obj800f2530::at(base);
    let descriptor = platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 4]);
    let matrix = platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 12]);

    let descriptor_ptr = descriptor.as_ptr() as u32;
    platform::call2(0x802C_DD00, descriptor_ptr, base_view.unk_8());
    platform::call2(0x802C_DF40, descriptor_ptr, 1);

    let node = base_view.unk_8();
    let vtable = platform::read_u32(node as usize) as usize;
    platform::call3(platform::read_u32(vtable + 0x20) as usize, node, 2, 0);

    let object = platform::read_u32(descriptor_ptr as usize);
    let object_vtable = platform::read_u32(object as usize) as usize;
    platform::call4(
        platform::read_u32(object_vtable + 0x0C) as usize,
        object,
        1,
        0,
        0,
    );

    let node = base_view.unk_8();
    let vtable = platform::read_u32(node as usize) as usize;
    platform::call3(platform::read_u32(vtable + 0x20) as usize, node, 2, 1);

    let context = platform::guest_fn!(0x8016_4B30usize, fn() -> u32)();
    let holder = platform::GuestLocal::at_frame(0x08, context);
    platform::call2(
        0x8025_40B0,
        holder.as_ptr() as u32,
        matrix.as_ptr() as u32,
    );

    let object = platform::read_u32(descriptor_ptr as usize);
    let object_vtable = platform::read_u32(object as usize) as usize;
    platform::call4(
        platform::read_u32(object_vtable + 0x0C) as usize,
        object,
        4,
        0,
        matrix.as_ptr() as u32,
    );
    platform::call2(0x802C_E2A0, descriptor_ptr, 0);
}

// ---------------------------------------------------------------------------
// 0x800F7B40 - step the node state between idle, active and countdown
// ---------------------------------------------------------------------------

/// Steps the `+0x6C8` mode value: a negative value probes the `+0x80` slot, a
/// value of one runs the `0xDC`/`0xD8`/`0x7C` slots, anything else counts down.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F7B40`.
/// - Address: `0x800F7B40`, extent 300 bytes, ending at the `bclr 20,0` at
///   `0x800F7C68`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: a nonzero byte at `+0x6E4` returns immediately. A negative
///   `+0x6C8` runs slot `+0x80` (vtable at `+0x60`) and, with `+0x6C4 == 4`,
///   runs slot `+0xEC`, copies `+0x690` to `+0x68C`, sets byte `+0x694=1`, then
///   calls `0x80100900()` and `0x800F78E0(this)` when it returns zero. A value
///   of one runs slot `+0xDC` (stored as a byte at `+0x694`), then slot `+0xD8`:
///   a nonzero result copies `+0x68C` to `+0x690` and replaces `+0x68C` with
///   `([+0x68C] == 0)`, before slot `+0x7C`. Any other value decrements
///   `+0x6C8`.
///
/// # Arguments
/// * `this` - actor whose state bytes/words and `+0x60` vtable are used (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The `+0x60` vtable slots `0x7C`, `0x80`, `0xD8`, `0xDC`, `0xEC` must accept
/// `(this)`; the `+0x6C8`/`+0x6E4` fields must be readable.
///
/// # Confidence
/// high - the three-way split, every slot and both call targets are literal;
/// the `rlwinm 27,5,31` on `cntlzw` reduces to `x == 0`.
pub unsafe fn step_map_enemy_wait_countdown_800f7b40(this: u32) {
    let base = this as usize;
    let base_view = Obj800f7b40::at(base);
    if base_view.unk_6e4() != 0 {
        return;
    }

    let mode = base_view.unk_6c8() as i32;
    if mode <= 0 {
        let vtable = base_view.unk_60() as usize;
        if platform::call1(platform::read_u32(vtable + 0x80) as usize, this) == 0 {
            return;
        }
        if base_view.unk_6c4() as i32 != 4 {
            return;
        }
        if base_view.unk_6e4() == 0 {
            let vtable = base_view.unk_60() as usize;
            platform::call1(platform::read_u32(vtable + 0xEC) as usize, this);
            let pending = base_view.unk_690();
            base_view.set_unk_694(1);
            base_view.set_unk_68c(pending);
        }
        let ready = platform::guest_fn!(0x8010_0900usize, fn() -> u32)();
        if ready == 0 {
            platform::call1(0x800F_78E0, this);
        }
        return;
    }

    if mode == 1 {
        let vtable = base_view.unk_60() as usize;
        let byte = platform::call1(platform::read_u32(vtable + 0xDC) as usize, this);
        base_view.set_unk_694(byte as u8);

        let vtable = base_view.unk_60() as usize;
        let result = platform::call1(platform::read_u32(vtable + 0xD8) as usize, this);
        if result != 0 {
            let current = base_view.unk_68c();
            base_view.set_unk_690(current);
            base_view.set_unk_68c(u32::from(current == 0));
        }

        let vtable = base_view.unk_60() as usize;
        platform::call1(platform::read_u32(vtable + 0x7C) as usize, this);
    }

    let count = base_view.unk_6c8();
    base_view.set_unk_6c8(count.wrapping_sub(1));
}

// ---------------------------------------------------------------------------
// 0x800FF230 - apply the selected entry transform to a text/interface node
// ---------------------------------------------------------------------------

/// Applies the `mode` transform to `out`: mode 1 scales the probe's middle
/// float by `0.98`, other nonzero modes copy the node's `+0x38..+0x40`
/// triplet.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FF230`.
/// - Address: `0x800FF230`, extent 236 bytes, ending at the `bclr 20,0` at
///   `0x800FF318`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `0x8023B300(model, mode)` resolves the node, then bit 11 of
///   `[[this+4]+0x160]` and mode `0` skip the transform. Mode 1 calls
///   `0x802418B0(out, &r1+0x14)` and scales `r1+0x18` by the `r2-0x6004`
///   `0.98`; other modes store the node's `+0x38/+0x3C/+0x40` floats. Both
///   paths call `0x80241BE0(out, &r1+0x14)`. When bit 26 of `[+0x164]` is set
///   and mode is 1, `0x800FF180(this+4, &r1+8, 0x8031C274)` runs and
///   `0x80241BE0(out, &r1+8)` applies the second record.
///
/// # Arguments
/// * `this` - holder whose `+4` object carries the flags (r3).
/// * `mode` - transform selector (r4); `0` skips, `1` scales.
/// * `out` - output object handed to both `0x80241..` calls (r5).
/// * `model` - handle resolved through `0x8023B300` (r6).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `out` must be the interface object accepted by `0x802418B0`/`0x80241BE0`;
/// `model` must be a valid `0x8023B300` handle.
///
/// # Confidence
/// high - both bit masks, the `0.98` constant, the three node floats and the
/// call order are literal.
pub unsafe fn adjust_yoshi_anm_node_translate_800ff230(this: u32, mode: u32, out: u32, model: u32) {
    let base = this as usize;
    let base_view = Obj800ff230::at(base);
    let node = platform::call2(0x8023_B300, model, mode);
    let node_view = Obj800ff230Node::at(node as usize);
    let transform = platform::GuestLocal::at_frame_unwritten(0x14, [0.0f32; 3]);
    let second = platform::GuestLocal::at_frame_unwritten(0x08, [0.0f32; 3]);

    let holder = base_view.holder() as usize;
    if Obj800ff230Holder::at(holder).unk_160() & 0x0010_0000 == 0 && mode != 0 {
        // Bind the unwritten slot before storing the node coordinates.
        let ptr = transform.as_mut_ptr() as usize;
        if mode == 1 {
            platform::call2(0x8024_18B0, out, ptr as u32);
            let middle = platform::read_f32(ptr + 4);
            let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6004);
            platform::write_f32(ptr + 4, platform::fmuls(middle as f64, scale as f64));
        } else {
            platform::write_f32(ptr, node_view.unk_38());
            platform::write_f32(ptr + 4, node_view.unk_3c());
            platform::write_f32(ptr + 8, node_view.unk_40());
        }
        platform::call2(0x8024_1BE0, out, ptr as u32);
    }

    let holder = base_view.holder() as usize;
    if Obj800ff230Holder::at(holder).flags() & 0x0000_0020 != 0 && mode == 1 {
        platform::call3(
            0x800F_F180,
            holder as u32,
            second.as_ptr() as u32,
            0x8031_C274,
        );
        platform::call2(0x8024_1BE0, out, second.as_ptr() as u32);
    }
}

/// Advances a clamped counter by a float step and returns the state code that
/// selects one of four transition arms.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D1F80`; reached from the
///   data word at `0x802F1228`.
/// - Address: `0x800D1F80`, extent 208 bytes, ending at the `bclr 20,0` at
///   `0x800D2050`; the next words are zero.
/// - Table: slot `1` of `0x802F1228` (word at `0x802F1228`), a single-slot run.
/// - Observed: `f0 = this+0x1C + f1`, stored back; `flags = byte[this->0xC+0x23]`;
///   `flags & 2` returns `6`. Otherwise `reach = this->4+0xD4`, the upper limit
///   is `[this->0xC+0x14] - 2*reach`; the lower bound is `0.0` when bit 0 of
///   `flags` is set, else `-reach`. `this+0x1C >= upper` stores the upper limit
///   and returns `2`; `> lower` returns `0`; otherwise it either stores the
///   lower bound and returns `4` or calls `0x800D2460(sub, this)` and
///   `0x800D2200(this)` and returns `1`.
///
/// # Arguments
/// - `this`: state object (`r3`) with the counter at `+0x1C`.
/// - `step`: per-call increment (`f1`), single precision.
///
/// # Returns
/// `0`, `1`, `2`, `4` or `6` in `r3`.
///
/// # Confidence
/// medium - every load, comparison, store and call target is literal; the field
/// names (`reach`, `upper`, `bound`) are descriptive only.
pub unsafe fn advance_clamped_offset_forward_800d1f80(this: u32, step: f32) -> u32 {
    let base = this as usize;
    let base_view = Obj800d1f80::at(base);
    let sub = base_view.unk_c() as usize;
    let sub_view = Obj800d1f80Sub::at(sub);
    base_view.set_counter(platform::fadds(
            base_view.counter() as f64,
            step as f64,
        ));

    let flags = sub_view.flags();
    if flags & 0x02 != 0 {
        return 6;
    }

    let holder = base_view.unk_4() as usize;
    let holder_view = Obj800d1f80Holder::at(holder);
    let reach = holder_view.reach();
    let upper = platform::fsubs(
        sub_view.limit() as f64,
        platform::fmuls(2.0, reach as f64) as f64,
    );
    let lower = if flags & 0x01 != 0 { 0.0f32 } else { -reach };

    let value = base_view.counter();
    if value >= upper {
        base_view.set_counter(upper);
        return 2;
    }
    // observed: `fcmpo` / `cror 2,0,2` / `bne`: anything but `<= lower`
    // (a NaN counter included) returns 0 without a store.
    if !(value <= lower) {
        return 0;
    }
    if flags & 0x01 != 0 {
        base_view.set_counter(lower);
        return 4;
    }
    platform::call2(0x800D_2460, sub as u32, this);
    platform::call1(0x800D_2200, this);
    1
}

/// Runs the same counter clamp as [`advance_clamped_offset_forward_800d1f80`] but splits two threshold
/// arrays and stores the two scan counts.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D2060`; reached from the
///   data words at `0x802F1234`, `0x802F1240` and `0x802F124C`.
/// - Address: `0x800D2060`, extent 412 bytes, ending at the `bclr 20,0` at
///   `0x800D21FC`; the next words are zero.
/// - Table: slot `1` of `0x802F1234` (word at `0x802F1234`), a three-pointer
///   run whose other entries name the same start.
/// - Observed: `counter -= f1`; `flags & 2` returns `6`. When
///   `this->4+0x38C == 1`, the radius grows by `5.0` or `6.0` for
///   `+0x1090 == 0` or `3`. The clamp compares `this+0x1C` against `2*radius`
///   and against `this->0xC+0x14` (+radius unless bit 0 is set), then scans the
///   `byte[this->0xC+0x3C] - 1` floats at `this->0xC+0x2C`, storing the first
///   count at `this+0x2C`, the second at `this+0x2E` and the remainder at
///   `this+0x20`.
///
/// # Arguments
/// - `this`: state object (`r3`).
/// - `step`: decrement for the counter (`f1`).
///
/// # Returns
/// `0`, `1`, `2`, `4` or `6` in `r3`.
///
/// # Confidence
/// medium - all thresholds, array strides and the two `ctr` loops are literal;
/// the callback at `0x800D2200` and the two byte counters are described by use.
pub unsafe fn retreat_clamped_offset_and_scan_segments_800d2060(this: u32, step: f32) -> u32 {
    let base = this as usize;
    let base_view = Obj800d1f80::at(base);
    let sub = base_view.unk_c() as usize;
    let sub_view = Obj800d1f80Sub::at(sub);
    base_view.set_counter(platform::fsubs(
            base_view.counter() as f64,
            step as f64,
        ));

    let flags = sub_view.flags();
    if flags & 0x02 != 0 {
        return 6;
    }

    let holder = base_view.unk_4() as usize;
    let holder_view = Obj800d1f80Holder::at(holder);
    let mut radius = holder_view.reach();
    if holder_view.unk_38c() == 1 {
        let kind = holder_view.unk_1090();
        if kind == 0 {
            radius = platform::fadds(radius as f64, 5.0);
        } else if kind == 3 {
            radius = platform::fadds(radius as f64, 6.0);
        }
    }

    let base_limit = sub_view.limit();
    let upper = if flags & 0x01 == 0 {
        platform::fadds(base_limit as f64, radius as f64)
    } else {
        base_limit
    };
    let reach = platform::fmuls(2.0, radius as f64);

    let value = base_view.counter();
    let mut state = 0u32;
    if value <= reach {
        base_view.set_counter(reach);
        state = 2;
    } else if value >= upper {
        if flags & 0x01 != 0 {
            base_view.set_counter(upper);
            state = 4;
        } else {
            platform::call1(0x800D_2200, this);
            state = 1;
        }
    }

    let count = sub_view.threshold_count() as u32;
    let thresholds = sub_view.thresholds() as usize;
    let mut remainder = base_view.counter();
    let mut ctr = count.wrapping_sub(1);
    let mut offset = 0u32;
    let mut used = 0u32;
    while ctr != 0 {
        let threshold = Obj800d2060Thresholds::at(thresholds).unk_0_by_1(offset as usize);
        if remainder <= threshold {
            break;
        }
        remainder = platform::fsubs(remainder as f64, threshold as f64);
        offset += 4;
        used += 1;
        ctr = ctr.wrapping_sub(1);
    }
    base_view.set_scan_count_a(used as u8);

    remainder = platform::fsubs(
        base_view.counter() as f64,
        radius as f64,
    );
    ctr = count.wrapping_sub(1);
    offset = 0;
    used = 0;
    while ctr != 0 {
        let threshold = Obj800d2060Thresholds::at(thresholds).unk_0_by_1(offset as usize);
        if remainder <= threshold {
            break;
        }
        remainder = platform::fsubs(remainder as f64, threshold as f64);
        offset += 4;
        used += 1;
        ctr = ctr.wrapping_sub(1);
    }
    base_view.set_scan_count_b(used as u8);
    base_view.set_unk_20(remainder);
    state
}

/// Builds a rotated placement matrix from the object's angle triple and copies
/// it through the caller's transform pointer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D4EF0`; reached from the
///   data word at `0x80317E10`.
/// - Address: `0x800D4EF0`, extent 364 bytes, ending at the `bclr 20,0` at
///   `0x800D505C`; `0x800D5060` is a separate empty leaf.
/// - Table: slot `3` of `0x80317E10` (word at `0x80317E18`), a four-slot run.
/// - Observed: resolves `0x8023B300(r6)`, compares `node+8` with the string at
///   `0x80427CC0`; only on a match and with `this->4+0x204` in `{1,2}` it copies
///   the transform, builds a rotation with `0x8016F130`, multiplies a
///   translation of `(100,0,0)` from `0x801C0BD0`/`0x801C0540`, derives an angle
///   with `0x80160EA0`/`0x80160E80`, and for kind `2` applies the `+0x1FC..+0x200`
///   halfword angles through `0x8016EDD0`/`0x8016EEF0` before copying back.
///
/// # Arguments
/// - `this`: object base (`r3`).
/// - `_arg4`: unused second word (`r4`).
/// - `target`: pointer to the transform destination pointer (`r5`).
/// - `source`: record resolved by `0x8023B300` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call, stack offset and halfword source is literal; the dead
/// triple stores at `r1+0x10`/`r1+0x18` are omitted because only one halfword is
/// read by each rotation call.
pub unsafe fn rotate_named_node_matrix_800d4ef0(this: u32, _arg4: u32, target: u32, source: u32) {
    let base = this as usize;
    let base_view = Obj800d4ef0::at(base);
    let node = platform::call2(0x8023_B300, source, _arg4);
    let node_view = Obj800ff230Node::at(node as usize);
    let offset = node_view.unk_8();
    let name = if offset != 0 {
        node.wrapping_add(offset)
    } else {
        0
    };
    if platform::call2(0x802E_1AB4, name, 0x8042_7CC0) != 0 {
        return;
    }

    let holder = base_view.unk_4() as usize;
    let holder_view = Obj800d4ef0Holder::at(holder);
    let kind = holder_view.kind();
    if kind.wrapping_sub(1) > 1 {
        return;
    }

    // r1+0x08..r1+0xB0, matching the original's overlapping scratch layout.
    let mut frame = platform::GuestLocal::at_frame_unwritten(0x08, [0u32; 0x2A]);
    let front = frame.as_mut_ptr() as u32;
    let front_view = Obj800d4ef0Front::at(front as usize);
    let matrix = front + 0x60;
    let vector_a = front + 0x24;
    let translation = front + 0x30;
    let vector_b = front + 0x18;
    let angle_a = front + 0x04;
    let angle_b = front;

    platform::call2(0x801C_0500, platform::read_u32(target as usize), matrix);
    platform::call2(0x8016_F130, matrix, vector_a);

    let x = platform::read_f32(0x8042_CA60);
    let zero = platform::read_f32(0x8042_CA38);
    let translate = crate::platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    translate(translation, x, zero, zero);
    platform::call3(0x801C_0540, matrix, translation, matrix);

    platform::call2(0x8016_F130, matrix, vector_b);
    platform::call2(0x8016_0EA0, vector_a, vector_b);
    let angle = platform::call2(0x8016_0E80, vector_a, vector_b);

    // The original re-loads the destination transform before the two rotations.
    platform::call2(0x801C_0500, platform::read_u32(target as usize), matrix);

    if kind == 2 {
        let angles = base_view.unk_4() as usize;
        let z = Obj800d4ef0Holder::at(angles).unk_1fe() as i16;
        let y = Obj800d4ef0Holder::at(angles).unk_1fc() as i16;
        let x = Obj800d4ef0Holder::at(angles).unk_200() as i16;
        platform::write_u16(angle_a as usize, angle.wrapping_sub(z as u32) as u16);
        front_view.set_unk_10(y as u16);
        front_view.set_unk_12(z as u16);
        front_view.set_unk_14(x as u16);
        platform::call2(0x8016_EDD0, matrix, angle_a);
    }

    let angles = base_view.unk_4() as usize;
    let x = Obj800d4ef0Holder::at(angles).unk_1fc() as i16;
    let y = Obj800d4ef0Holder::at(angles).unk_1fe() as i16;
    let z = Obj800d4ef0Holder::at(angles).unk_200() as i16;
    platform::write_u16(angle_b as usize, z as u16);
    front_view.set_unk_8(x as u16);
    front_view.set_unk_a(y as u16);
    front_view.set_unk_c(z as u16);
    platform::call2(0x8016_EEF0, matrix, angle_b);
    platform::call2(0x801C_0500, matrix, platform::read_u32(target as usize));
}

/// Rebuilds the object's `+0x784` scale vector through the virtual `+0xA0`
/// angle and hands the result to `0x80250DF0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D5070`; reached from the
///   data word at `0x80317DF8`.
/// - Address: `0x800D5070`, extent 240 bytes, ending at the `bclr 20,0` at
///   `0x800D5160`; the next words are zero.
/// - Table: slot `3` of `0x80317DF8` (word at `0x80317E00`), a four-slot run.
/// - Observed: only mode `r4 == 1` acts. `0x801C0500(*(r5), r1+0x18)`,
///   the `[this+4]` virtual `+0xA0` slot stores an angle at `r1+8`,
///   `0x8016EDD0(r1+0x18, r1+8)`, `0x801C0500(r1+0x18, *(r5))`, then the three
///   floats at `*(r5+4)` are scaled by `[this+4+0x784]` into `r1+0xC` and passed
///   with `r3 = r5` to `0x80250DF0`.
///
/// # Arguments
/// - `this`: object base (`r3`).
/// - `mode`: selector; anything but `1` returns (`r4`).
/// - `params`: pointer whose `+0` is a transform pointer and `+4` a float triple
///   (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, call and scale read is literal; the `addic.` guards
/// are stack-address tests that cannot fail, and the purpose of `0x80250DF0`
/// (a three-float setter on `params`) is inferred from its arguments.
pub unsafe fn rotate_and_scale_node_world_mtx_800d5070(this: u32, mode: u32, params: u32) {
    let params_view = Obj800d5070Params::at(params as usize);
    if mode != 1 {
        return;
    }
    let base = this as usize;
    let base_view = Obj800d5070::at(base);
    let mut matrix = platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 12]);
    let mut angle = platform::GuestLocal::at_frame(0x08, 0u16);
    let mut vector = platform::GuestLocal::at_frame_unwritten(0x0C, [0f32; 3]);

    platform::call2(
        0x801C_0500,
        params_view.unk_0(),
        matrix.as_mut_ptr() as u32,
    );

    let holder = base_view.unk_4();
    let holder_view = Obj800d5070Holder::at(holder as usize);
    let vtable = holder_view.unk_0();
    let method = platform::read_u32(vtable as usize + crate::game::vslot::D_PLAYER_MDL_GET_FIELD_780);
    let get_angle = crate::platform::guest_fn!(method, fn(u32) -> u32);
    platform::write_u16(angle.as_mut_ptr() as usize, get_angle(holder) as u16);
    platform::call2(
        0x8016_EDD0,
        matrix.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32,
    );
    platform::call2(
        0x801C_0500,
        matrix.as_mut_ptr() as u32,
        params_view.unk_0(),
    );

    let source = params_view.unk_4() as usize;
    let source_view = Obj800d5070Source::at(source);
    vector[0] = source_view.unk_0();
    vector[1] = source_view.unk_4();
    vector[2] = source_view.unk_8();
    let scale = holder_view.unk_784();
    let x = platform::fmuls(vector[0] as f64, scale as f64);
    let y = platform::fmuls(vector[1] as f64, scale as f64);
    let z = platform::fmuls(vector[2] as f64, scale as f64);
    let set = crate::platform::guest_fn!(0x8025_0DF0, fn(u32, f32, f32, f32));
    set(params, x, y, z);
}

/// Advances a cursor through one 16-byte record and returns whether the
/// remaining span was consumed.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D75A0`; reached from the
///   data word at `0x802F2C6C`.
/// - Address: `0x800D75A0`, extent 168 bytes, ending at the `bclr 20,0` at
///   `0x800D7648`; the next words are zero.
/// - Table: slot `1` of `0x802F2C6C` (word at `0x802F2C6C`), a single-slot run.
/// - Observed: `limit = this+0x68`, `start = *cursor`, `end = start + limit`,
///   `scale = f32[this + (index << 4) + 0x44]`. For `target >= end`,
///   `*out += scale * limit` and `*cursor = end` and returns `0`; otherwise
///   stores `scale` at `this+0x60`, `limit - (target - start)` at `this+0x64`
///   and `*out + scale * (target - start)` at `this+0x5C` and returns `1`. The
///   `0x4330` sequences are unsigned `u32` to single conversions.
///
/// # Arguments
/// - `this`: record owner (`r3`).
/// - `out`: pointer to the accumulating float (`r4`).
/// - `cursor`: pointer to the `u32` cursor (`r5`).
/// - `target`: position to advance to (`r6`).
/// - `index`: record index, `<< 4` (`r7`).
///
/// # Returns
/// `0` when the span is complete, `1` when it is still in progress.
///
/// # Confidence
/// medium - every offset, comparison and store is literal; the unsigned
/// conversions reduce to `u32 as f32`, which is correctly rounded like the
/// `0x4330`-bias double sequence.
pub unsafe fn advance_linear_segment_800d75a0(
    this: u32,
    out: u32,
    cursor: u32,
    target: u32,
    index: u32,
) -> u32 {
    let base = this as usize;
    let base_view = Obj800d75a0::at(base);
    let limit = base_view.unk_68();
    if limit == 0 {
        return 0;
    }
    let record = this.wrapping_add(index << 4) as usize;
    let record_view = Obj800d75a0Record::at(record);
    let scale = record_view.unk_44();
    let start = platform::read_u32(cursor as usize);
    let end = start.wrapping_add(limit);
    if target >= end {
        let value = platform::fadds(
            platform::read_f32(out as usize) as f64,
            platform::fmuls(scale as f64, limit as f32 as f64) as f64,
        );
        platform::write_f32(out as usize, value);
        platform::write_u32(cursor as usize, end);
        0
    } else {
        let delta = target.wrapping_sub(start);
        base_view.set_rate(scale);
        base_view.set_remaining(limit.wrapping_sub(delta));
        let value = platform::fadds(
            platform::read_f32(out as usize) as f64,
            platform::fmuls(scale as f64, delta as f32 as f64) as f64,
        );
        base_view.set_value(value);
        1
    }
}

/// Quadratic variant of [`advance_linear_segment_800d75a0`]: the remaining span is scaled from the
/// record's two floats and the `0.5` SDA constant.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D7650`; reached from the
///   data word at `0x802F2C78`.
/// - Address: `0x800D7650`, extent 192 bytes, ending at the `bclr 20,0` at
///   `0x800D7710`; the next words are zero.
/// - Table: slot `1` of `0x802F2C78` (word at `0x802F2C78`), a single-slot run.
/// - Observed: `limit = this+0x6C`, `start = *cursor`, `end = start + limit`,
///   `a = f32[this + (index << 4) + 0x40]`, `b = f32[... + 0x44]` and the SDA
///   constant at `0x8042CAF8` (`0.5`). For `target >= end`, `*out` becomes
///   `f32[... + 0x3C]` and `*cursor = end`, returning `0`. Otherwise
///   `this+0x60 = b - a*delta`, `this+0x64 = limit - delta`, and
///   `this+0x5C = *out + (b*delta - 0.5*a*delta*delta)` with
///   `delta = target - start`, returning `1`.
///
/// # Arguments
/// - `this`: record owner (`r3`).
/// - `out`: pointer to the accumulating float (`r4`).
/// - `cursor`: pointer to the `u32` cursor (`r5`).
/// - `target`: position to advance to (`r6`).
/// - `index`: record index, `<< 4` (`r7`).
///
/// # Returns
/// `0` when the span is complete, `1` when it is still in progress.
///
/// # Confidence
/// medium - all four float operations are kept in single precision in the
/// original's order; the `0x4330` sequences reduce to `u32 as f32`.
pub unsafe fn advance_quadratic_segment_800d7650(
    this: u32,
    out: u32,
    cursor: u32,
    target: u32,
    index: u32,
) -> u32 {
    let base = this as usize;
    let base_view = Obj800d7650::at(base);
    let limit = base_view.unk_6c();
    let record = this.wrapping_add(index << 4) as usize;
    let record_view = Obj800d75a0Record::at(record);
    let start = platform::read_u32(cursor as usize);
    let end = start.wrapping_add(limit);
    if target >= end {
        platform::write_f32(out as usize, record_view.unk_3c());
        platform::write_u32(cursor as usize, end);
        return 0;
    }

    let delta = target.wrapping_sub(start);
    let a = record_view.unk_40();
    let b = record_view.unk_44();
    let half = platform::read_f32(0x8042_CAF8);
    let linear = platform::fsubs(
        b as f64,
        platform::fmuls(a as f64, delta as f32 as f64) as f64,
    );
    base_view.set_unk_60(linear);
    base_view.set_unk_64(limit.wrapping_sub(delta));

    let slope = platform::fmuls(b as f64, delta as f32 as f64);
    let curve = platform::fmuls(delta as f32 as f64, platform::fmuls(a as f64, delta as f32 as f64) as f64);
    let drop = platform::fmuls(half as f64, curve as f64);
    let offset = platform::fsubs(slope as f64, drop as f64);
    let value = platform::fadds(
        platform::read_f32(out as usize) as f64,
        offset as f64,
    );
    base_view.set_unk_5c(value);
    1
}

/// Advances a wrap-around angle toward a span and rebuilds a scaled 2-D
/// direction vector, recomputing the steering angle on an eight-tick timer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D9420`; reached from the
///   data word at `0x80318D84`.
/// - Address: `0x800D9420`, extent 316 bytes, ending at the `bclr 20,0` at
///   `0x800D955C`; the next words are zero.
/// - Table: slot `2` of `0x80318D80` (word at `0x80318D84`), a two-slot run.
/// - Observed: `record = this->4 + (i16[this+0x1E] << 4)`, `step =
///   f32[record+8]`, `span = f32[record+4]`. When `step != 0` the value at
///   `*this->0x18` is moved toward `span`, clamped to it; when `step == 0` it is
///   set to `span`. Then `this+0x2C` counts down; at zero it is reset to `8`,
///   `0x801611C0(f32[this+0xC]-f32[p+4], f32[this+8]-f32[p])` stores an angle
///   at `this+0x24` (`p = this->0x10`). Finally the `i16` angle scaled by the
///   `0.00390625` SDA constant drives `0x80237C40`/`0x80237BD0`, whose results
///   scale `*this->0x18` into `this->0x14[0..1]`, with `this->0x14[2] = 0.0`.
///
/// # Arguments
/// - `this`: state object (`r3`) with the pointers at `+0x10`, `+0x14`, `+0x18`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, timer, call and store is literal; the `psq_l` GQR3
/// halfword load is an unsigned conversion (GQR3 = `0x00050005`).
pub unsafe fn update_rail_follower_velocity_800d9420(this: u32) {
    let base = this as usize;
    let base_view = Obj800d9420::at(base);
    let record = base_view.unk_4().wrapping_add(
        ((base_view.index() as i16 as i32) << 4) as u32,
    ) as usize;
    let record_view = Obj800d9420Record::at(record);
    let step = record_view.step();
    let span = record_view.span();
    let value_ptr = base_view.unk_18();
    let mut value = platform::read_f32(value_ptr as usize);
    if step != 0.0 {
        if value < span {
            value = platform::fadds(value as f64, step as f64);
            if value > span {
                value = span;
            }
        } else if value > span {
            value = platform::fsubs(value as f64, step as f64);
            if value < span {
                value = span;
            }
        }
    } else {
        value = span;
    }
    platform::write_f32(value_ptr as usize, value);

    if base_view.timer() > 0 {
        base_view.set_timer(base_view.timer() - 1);
    } else {
        base_view.set_timer((8u32 as i32));
        let point = base_view.unk_10() as usize;
        let point_view = Obj800d9420Point::at(point);
        let dy = platform::fsubs(
            base_view.unk_c() as f64,
            point_view.unk_4() as f64,
        );
        let dx = platform::fsubs(
            base_view.unk_8() as f64,
            point_view.unk_0() as f64,
        );
        let atan2s = crate::platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
        base_view.set_angle(atan2s(dy, dx) as u16);
    }

    let angle = platform::fmuls(
        base_view.angle() as f64,
        0.00390625,
    );
    let cosine = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sine = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let source = base_view.unk_18() as usize;
    let destination = base_view.unk_14() as usize;
    Obj800d9420Destination::at(destination).set_unk_0(platform::fmuls(platform::read_f32(source) as f64, cosine(angle) as f64));
    let source = base_view.unk_18() as usize;
    let destination = base_view.unk_14() as usize;
    Obj800d9420Destination::at(destination).set_unk_4(platform::fmuls(platform::read_f32(source) as f64, sine(angle) as f64));
    Obj800d9420Destination::at(destination).set_unk_8(0.0);
}

/// Rotates and translates the centre by the object's `+0x40` angle, writes the
/// bounding corners and the two deltas, and runs the virtual `+0x10` slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DB2F0`; reached from the
///   data word at `0x80318E48`.
/// - Address: `0x800DB2F0`, extent 348 bytes, ending at the `bclr 20,0` at
///   `0x800DB44C`; the `bcctrl` at `0x800DB408` is a virtual call that falls
///   through.
/// - Table: slot `1` of `0x80318E48` (word at `0x80318E48`), a four-slot run.
/// - Observed: copies `this+0x1C/+0x20` to `+0x2C/+0x30`, `sin`/`cos` of
///   `i16[this+0x40] * 0.00390625`, then combines the four ordered floats
///   `+0x4C..+0x5C` with `0x80101AA0([this+4+0xAC])` and `[this+4+0xB0]` into
///   `+0x14..+0x20`, their two differences into `+0x24/+0x28`, calls the
///   `+0x00` vtable `+0x10`, clears `+0x10` and byte `+0x46`, and stores
///   `+0x20 - +0x30` at `+0x38`.
///
/// # Arguments
/// - `this`: object base (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every float operation is kept single precision in the listing's
/// order; `0x80101AA0` is treated as `f32 -> f32` because the caller loads `f1`
/// with `lfs` and consumes the result with `fadds`.
pub unsafe fn update_rotated_segment_endpoints_800db2f0(this: u32) {
    let base = this as usize;
    let base_view = Obj800db2f0::at(base);
    let angle = platform::fmuls(
        base_view.angle() as f64,
        0.00390625,
    );
    let sine_of = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let cosine_of = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sine = sine_of(angle);
    let cosine = cosine_of(angle);

    let centre_x = base_view.unk_1c();
    let centre_y = base_view.unk_20();
    base_view.set_unk_2c(centre_x);
    base_view.set_unk_30(centre_y);

    let config = base_view.unk_4() as usize;
    let config_view = Obj800db2f0Config::at(config);
    let offset_of = crate::platform::guest_fn!(0x8010_1AA0, fn(f32) -> f32);
    let offset = offset_of(config_view.unk_ac());

    let a = base_view.unk_58();
    let b = base_view.unk_54();
    let c = base_view.unk_5c();
    let x0 = base_view.unk_4c();
    let y0 = base_view.unk_50();

    let rotated_a = platform::fsubs(
        platform::fmuls(a as f64, cosine as f64) as f64,
        platform::fmuls(b as f64, sine as f64) as f64,
    );
    let rotated_c = platform::fsubs(
        platform::fmuls(c as f64, cosine as f64) as f64,
        platform::fmuls(b as f64, sine as f64) as f64,
    );
    let lifted_a = platform::fadds(
        platform::fmuls(a as f64, sine as f64) as f64,
        platform::fmuls(b as f64, cosine as f64) as f64,
    );
    let lifted_c = platform::fadds(
        platform::fmuls(c as f64, sine as f64) as f64,
        platform::fmuls(b as f64, cosine as f64) as f64,
    );

    let x_top = platform::fadds(
        offset as f64,
        platform::fadds(x0 as f64, rotated_a as f64) as f64,
    );
    let y_top = platform::fadds(
        config_view.unk_b0() as f64,
        platform::fadds(y0 as f64, lifted_a as f64) as f64,
    );
    let x_bottom = platform::fadds(
        offset as f64,
        platform::fadds(x0 as f64, rotated_c as f64) as f64,
    );
    let y_bottom = platform::fadds(
        config_view.unk_b0() as f64,
        platform::fadds(y0 as f64, lifted_c as f64) as f64,
    );

    base_view.set_unk_14(x_top);
    base_view.set_unk_18(y_top);
    base_view.set_unk_1c(x_bottom);
    base_view.set_unk_20(y_bottom);
    base_view.set_unk_24(platform::fsubs(x_top as f64, x_bottom as f64));
    base_view.set_unk_28(platform::fsubs(y_top as f64, y_bottom as f64));

    let vtable = base_view.unk_0();
    let method = platform::read_u32(vtable as usize + crate::game::vslot::D_RIDE_CTR_ADVANCE_CHILD_NODES);
    let draw = crate::platform::guest_fn!(method, fn(u32));
    draw(this);

    base_view.set_unk_10(0);
    let delta = platform::fsubs(
        base_view.unk_20() as f64,
        base_view.unk_30() as f64,
    );
    base_view.set_unk_46(0);
    base_view.set_unk_38(delta);
}

/// Maps a normalised value onto a four-segment piecewise-linear table and
/// writes the two result floats.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E33C0`; reached from the
///   data word at `0x8031B034`.
/// - Address: `0x800E33C0`, extent 384 bytes, ending at the `bclr 20,0` at
///   `0x800E3540`; the `bcctrl` at `0x800E33EC` is a virtual call that falls
///   through.
/// - Table: slot `4` of `0x8031B028` (word at `0x8031B034`), a six-slot run.
/// - Observed: `x = virtual +0x1C slot on r4`; then one of four arms
///   `[0x14,0x18)`, `[0x18,0x1C)`, `[0x1C,0x20)`, `[0x20,0x24)` computes a
///   linear blend of the `+0x04`/`+0x08`/`+0x0C`/`+0x10` fields and writes
///   `this+0x00`/`this+0x04`; values outside every arm leave the outputs
///   untouched.
///
/// # Arguments
/// - `this`: output object (`r3`), two floats at `+0x00`/`+0x04`.
/// - `table`: object (`r4`) whose `+0x1C` virtual slot returns the input and
///   whose `+0x04..+0x24` fields are the keys and the four endpoints.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every arm, boundary, subtraction, product and division is literal;
/// the four endpoints are unnamed key/limit pairs.
pub unsafe fn lerp_piecewise_800e33c0(this: u32, table: u32) {
    let base = this as usize;
    let base_view = Obj800e33c0::at(base);
    let fields = table as usize;
    let fields_view = Obj800e33c0Fields::at(fields);
    let vtable = fields_view.vtable();
    let method = platform::read_u32(vtable as usize + 0x1C);
    let read_value = crate::platform::guest_fn!(method, fn(u32) -> f32);
    let x = read_value(table);

    let t0 = fields_view.unk_4();
    let t1 = fields_view.unk_8();
    let t2 = fields_view.unk_c();
    let t3 = fields_view.unk_10();
    let k14 = fields_view.unk_14();
    let k18 = fields_view.unk_18();
    let k1c = fields_view.unk_1c();
    let k20 = fields_view.unk_20();
    let k24 = fields_view.unk_24();

    if k14 <= x && x < k18 {
        let range = platform::fsubs(k18 as f64, k14 as f64);
        let blend = platform::fmuls(
            platform::fsubs(x as f64, k14 as f64) as f64,
            platform::fsubs(t2 as f64, t0 as f64) as f64,
        );
        base_view.set_unk_0(platform::fadds(t0 as f64, (blend / range) as f64));
        base_view.set_unk_4(t3);
    } else if k18 <= x && x < k1c {
        let range = platform::fsubs(k1c as f64, k18 as f64);
        let blend = platform::fmuls(
            platform::fsubs(x as f64, k18 as f64) as f64,
            platform::fsubs(t3 as f64, t1 as f64) as f64,
        );
        base_view.set_unk_4(platform::fsubs(t3 as f64, (blend / range) as f64));
        base_view.set_unk_0(t2);
    } else if k1c <= x && x < k20 {
        let range = platform::fsubs(k20 as f64, k1c as f64);
        let blend = platform::fmuls(
            platform::fsubs(x as f64, k1c as f64) as f64,
            platform::fsubs(t2 as f64, t0 as f64) as f64,
        );
        base_view.set_unk_0(platform::fsubs(t2 as f64, (blend / range) as f64));
        base_view.set_unk_4(t1);
    } else if k20 <= x && x < k24 {
        let range = platform::fsubs(k24 as f64, k20 as f64);
        let blend = platform::fmuls(
            platform::fsubs(x as f64, k20 as f64) as f64,
            platform::fsubs(t3 as f64, t1 as f64) as f64,
        );
        base_view.set_unk_4(platform::fadds(t1 as f64, (blend / range) as f64));
        base_view.set_unk_0(t0);
    }
}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CFC78`.
/// - Address: `0x800CFC78`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800CFC78`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`). The preceding word is the
///   unconditional `b 0x802B9280` that ends the previous body; the next three
///   words are zero padding before the setter at `0x800CFC80`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its framing branch/padding are literal; that the stub
/// is reached as a function is inferred from that padding.
pub unsafe fn noop_800cfc78() {}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D02CC`.
/// - Address: `0x800D02CC`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800D02CC`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`), after the unconditional
///   `b 0x800D0100` ending the previous body and before the tiny
///   `stw r3,-0x56b8(r13)`/`blr` setter at `0x800D02D0`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its neighbours are literal; the empty stub's role is
/// inferred from the function run it sits in.
pub unsafe fn noop_800d02cc() {}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0510`.
/// - Address: `0x800D0510`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800D0510`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`), after the unconditional
///   `b 0x800D03A0` ending the previous body and before three zero words and
///   the list walker starting at `0x800D0520`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its framing branch/padding are literal.
pub unsafe fn noop_800d0510() {}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D1F08`.
/// - Address: `0x800D1F08`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800D1F08`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`), after the unconditional
///   `b 0x800D19E0` ending the previous body and before zero padding and the
///   `stwu r1,-0x10` body at `0x800D1F10`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its framing branch/padding are literal.
pub unsafe fn noop_800d1f08() {}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D2450`.
/// - Address: `0x800D2450`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800D2450`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`), after the unconditional
///   `b 0x800D2390` ending the previous body and before zero padding and the
///   `stwu r1,-0x30` body at `0x800D2460`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its framing branch/padding are literal.
pub unsafe fn noop_800d2450() {}

/// Empty leaf stub; returns without reading or writing anything.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D5BC0`.
/// - Address: `0x800D5BC0`, extent 4 bytes, ending at the `bclr 20,0` at
///   `0x800D5BC0`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: the single word `0x4E800020` (`blr`), after the unconditional
///   `b 0x800B3E50` ending the previous body and before three zero words and
///   another empty leaf at `0x800D5BD0`.
///
/// # Arguments
/// None - the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// medium - the word and its framing branch/padding are literal.
pub unsafe fn noop_800d5bc0() {}

/// Builds the Metrowerks 64-bit `1 << bit` mask through the guest helper
/// `0x802DD1EC`.
///
/// # Original
/// Host-side helper for the untabled bodies below; no guest address.
///
/// # Confidence
/// high - `0x802DD1EC` is the 64-bit left-shift helper returning `r3:r4`, so
/// [`platform::guest_fn!`] reconstructs it as a `u64`.
unsafe fn shift64(bit: u32) -> u64 {
    let shift = crate::platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
    shift(0, 1, bit)
}

/// Updates the 64-entry input table: decrements each live counter, drops the
/// mask bit when a counter reaches one, and plays the boundary sounds.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4010`.
/// - Address: `0x800E4010`, extent 428 bytes, ending at the `bclr 20,0` at
///   `0x800E41B8`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: loop `i = 0..64` over `this + i*4`; skip when
///   `[entry+0x488] == 0`, else decrement it. When `[0x8042A6C8]+0xBCA` is
///   non-zero, call `0x8019BD20([0x8042AE28], 8)`, clear the 64-bit mask from
///   `this`/`this+4` through `0x802DD1EC`, zero the entry and
///   `this+i+0x588`, and store `0xFF` at `this+0x6C8`. Otherwise, when the
///   decremented count is one, store `0xFF` at `this+0x6C8`, call
///   `0x8019BD20` when `[entry+0x5C8]` is zero, and set or clear the mask from
///   bit 0 of `this+i+0x588`. When the count is above one and bit 1 of that
///   byte is set, call `0x80195380([0x8042AE08], 0xAB, 1)` for counts 64/128/
///   192 or `0x80195380(..., 0xAA, 1)` for multiples of 64.
///
/// # Arguments
/// * `this` - object whose `+0x488` counter array, `+0x588` byte flags and
///   `+0`/`+4` 64-bit mask this updates (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must cover 64 words at `+0x488`, 64 words at `+0x5C8`, 64 bytes at
/// `+0x588` and the mask words at `+0`/`+4`.
///
/// # Confidence
/// medium - every call, offset, mask operation and loop bound is literal; the
/// meaning of the counter/flag table is inferred from its shape.
pub unsafe fn tick_switch_flag_timers_800e4010(this: u32) {
    let base = this as usize;
    let base_view = Obj800e4010::at(base);
    let mut i = 0u32;
    while i < 64 {
        let entry = base + i as usize * 4;
        let entry_view = Obj800e4010Entry::at(entry);
        let count = entry_view.unk_488();
        if count != 0 {
            let next = count - 1;
            entry_view.set_unk_488(next);
            let gate = read_u32(0x8042_9D48) as usize;
            let gate_view = Obj800e4010Gate::at(gate);
            if gate_view.unk_bca() != 0 {
                platform::call2(0x8019_BD20, read_u32(0x8042_A4A8), 8);
                let mask = shift64(i);
                let high = (mask >> 32) as u32;
                let low = mask as u32;
                base_view.set_mask_hi(base_view.mask_hi() & !high);
                base_view.set_mask_lo(base_view.mask_lo() & !low);
                entry_view.set_unk_488(0);
                Obj800e4010::at(base).set_unk_588_by_1(i as usize, 0);
                base_view.set_unk_6c8(0xFF);
            } else if next == 0 {
                base_view.set_unk_6c8(0xFF);
                if entry_view.unk_5c8() == 0 {
                    platform::call2(0x8019_BD20, read_u32(0x8042_A4A8), 8);
                }
                let mask = shift64(i);
                let high = (mask >> 32) as u32;
                let low = mask as u32;
                if Obj800e4010::at(base).unk_588_by_1(i as usize) & 1 != 0 {
                    base_view.set_mask_hi(base_view.mask_hi() | high);
                    base_view.set_mask_lo(base_view.mask_lo() | low);
                } else {
                    base_view.set_mask_hi(base_view.mask_hi() & !high);
                    base_view.set_mask_lo(base_view.mask_lo() & !low);
                }
            } else if Obj800e4010::at(base).unk_588_by_1(i as usize) & 2 != 0 {
                if next == 64 || next == 128 || next == 192 {
                    platform::call3(0x8019_5380, read_u32(0x8042_A488), 0xAB, 1);
                } else if next & 0x3F == 0 {
                    platform::call3(0x8019_5380, read_u32(0x8042_A488), 0xAA, 1);
                }
            }
        }
        i += 1;
    }
}

/// Applies one entry of the switch's 64-slot input table: updates the 64-bit
/// mask, the per-slot value/timer words and the per-slot flag byte.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E41C0`; called from the
///   switch state code at `src/enemies/hnswich.rs` (e.g. the `0x800E41C0`
///   call sites there pass the two-word mask and a slot index).
/// - Address: `0x800E41C0`, extent 676 bytes, ending at the `bclr 20,0` at
///   `0x800E4460`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: `r3` = mask/table object, `r4` = slot index, `r5` = value,
///   `r6` and `r7` = mode selectors, `r8` = flag, `r9` = timer. When `r6` is
///   zero, `r5 == 0` clears the 64-bit mask, otherwise the mask is set and,
///   with `r7 == 0`, bit 0 of `[this+i+0x588]` is set, while `r7 != 0` clears
///   it; when `r6` is non-zero the same split runs except the `r7 == 0` path
///   clears bit 0 and the `r7 != 0` path also clears the mask. Each storing
///   path writes `r5*10` to `[this+i*4+0x488]` and `r9` to
///   `[this+i*4+0x5C8]`, then sets or clears bit 1 of the flag byte from `r8`.
///   The mask is built by `0x802DD1EC(0, 1, i)`.
///
/// # Arguments
/// * `masks` - object with the two mask words at `+0`/`+4` and the tables at
///   `+0x488`/`+0x5C8`/`+0x588` (r3).
/// * `index` - table slot, 0..63 (r4).
/// * `arg5` - value stored as `arg5 * 10` (r5); zero selects the mask-only
///   path.
/// * `arg6` - first mode selector (r6).
/// * `arg7` - second mode selector (r7).
/// * `arg8` - flag that drives bit 1 of the slot byte (r8).
/// * `arg9` - timer/owner word stored at `+0x5C8` (r9).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `masks` must be the live object passed by the switch code, with readable
/// mask words and writable `+0x488`/`+0x5C8`/`+0x588` entries.
///
/// # Confidence
/// medium - every branch, store, mask bit and multiplier is literal; the slot
/// meanings are inferred from the call sites in `src/enemies/hnswich.rs`.
pub unsafe fn set_timed_switch_flag_800e41c0(
    masks: u32,
    index: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
    arg9: u32,
) {
    let base = masks as usize;
    let base_view = Obj800e4010::at(base);
    let entry = base + (index as u8 as usize) * 4;
    let entry_view = Obj800e41c0::at(entry);
    let byte_addr = masks.wrapping_add(index).wrapping_add(0x588) as usize;
    let mask = shift64(index);
    let high = (mask >> 32) as u32;
    let low = mask as u32;
    let set_mask = |on: bool| unsafe {
        if on {
            base_view.set_mask_hi(base_view.mask_hi() | high);
            base_view.set_mask_lo(base_view.mask_lo() | low);
        } else {
            base_view.set_mask_hi(base_view.mask_hi() & !high);
            base_view.set_mask_lo(base_view.mask_lo() & !low);
        }
    };
    let store = || unsafe {
        entry_view.set_unk_488(arg5.wrapping_mul(10));
        entry_view.set_unk_5c8(arg9);
    };
    let flag_bit1 = || unsafe {
        let byte = read_u8(byte_addr);
        if arg8 != 0 {
            write_u8(byte_addr, byte | 2);
        } else {
            write_u8(byte_addr, byte & 0xFD);
        }
    };
    if arg6 != 0 {
        if arg5 == 0 {
            set_mask(true);
        } else if arg7 != 0 {
            set_mask(false);
            store();
            write_u8(byte_addr, read_u8(byte_addr) | 1);
            flag_bit1();
        } else {
            set_mask(true);
            store();
            write_u8(byte_addr, read_u8(byte_addr) & 0xFE);
            flag_bit1();
        }
    } else if arg5 == 0 {
        set_mask(false);
    } else if arg7 != 0 {
        set_mask(true);
        store();
        write_u8(byte_addr, read_u8(byte_addr) & 0xFE);
        flag_bit1();
    } else {
        set_mask(false);
        store();
        write_u8(byte_addr, read_u8(byte_addr) | 1);
        flag_bit1();
    }
}

/// Constructs one object from a key/record pair: resolves the record, clamps
/// the index, converts two record halfwords to floats and finishes the object
/// through its own initializers and virtual `+0x0C` slot.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D9130`.
/// - Address: `0x800D9130`, extent 352 bytes, ending at the `bclr 20,0` at
///   `0x800D928C`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: `r3` = object (stored at `+0x1C = 0`, `+0x4 = 0`);
///   `0x800D90C0(arg4)` looks the key up and returns zero for a miss, which
///   makes the body return zero. Otherwise it indexes the `944`-byte record
///   table at `[0x8042A818]` by the byte at `[0x8042AB48]+0x120E`, selects the
///   record itself only when `[record+0x2C] != 0`, and takes the halfword base
///   at `[record+0x3C]`. It stores the entry count at `+0x1C`, `arg5` at
///   `+0x10`, `arg6`/`arg7` at `+0x14`/`+0x18`, the `half_base + (entry+2)*16`
///   address at `+0x4`, `arg9` at `+0x2A`, and four halfwords at `+0x1E`/
///   `+0x20`/`+0x22`/`+0x26`/`+0x28`. The two `lhax`/`lha` values at
///   `half_base + (entry+2)*16 + slot*16` become `*arg5` and `-arg5[1]`
///   through the `0x4330`/`2^52` int-to-float conversion. Finally it calls
///   `0x800D9290`/`0x800D9370` with `this` and the virtual `+0x0C` slot, then
///   returns 1.
///
/// # Arguments
/// * `this` - object being constructed (r3).
/// * `arg4` - lookup key handed to `0x800D90C0` (r4).
/// * `arg5` - two-float destination (r5).
/// * `arg6`, `arg7` - words stored at `+0x14`/`+0x18` (r6, r7).
/// * `arg8` - record slot index; clamped to zero when `arg8 >= count` (r8).
/// * `arg9` - byte stored at `+0x2A` (r9).
///
/// # Returns
/// `1` when the key resolved and the object was finished, `0` on a lookup
/// miss.
///
/// # Safety
/// `this` must be a writable constructed-size object, `arg4` a key known to
/// the table, `arg5` two writable floats, and the record table must be live.
///
/// # Confidence
/// medium - every offset, call and conversion is literal; the `+0x2C` gate is
/// mirrored exactly even though its zero path would dereference the sentinel
/// `0`, as the sibling lookup `0x800D90C0` has the same unguarded shape.
pub unsafe fn init_rail_follower_800d9130(
    this: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
    arg9: u32,
) -> u32 {
    let base = this as usize;
    let base_view = Obj800d9130::at(base);
    base_view.set_count(0);
    base_view.set_unk_4(0);
    let entry = platform::call1(0x800D_90C0, arg4);
    let entry_view = Obj800d9130Entry::at(entry as usize);
    if entry == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A1C8) as usize;
    let manager_view = Obj800d9130Manager::at(manager);
    let table = read_u32(0x8042_9E98) as usize;
    let index = manager_view.unk_120e() as usize * 944;
    let record = table + index;
    let record = if Obj800d0030::at(record as usize).unk_2c() != 0 {
        record as u32
    } else {
        0
    };
    let count = entry_view.count();
    let slot = if count as u32 > arg8 { arg8 } else { 0 };
    let half_base = Obj800d0030::at(record as usize).unk_3c();
    let entry_offset = ((entry_view.unk_2() as u32) << 4) & 0xFFFF_FFF0;
    let half = half_base.wrapping_add(entry_offset);
    let half_view = Obj800d9130Half::at(half as usize);
    let slot_offset = (slot << 4) & 0x000F_FFF0;
    let pair = half.wrapping_add(slot_offset);
    let pair_view = Obj800d9130Pair::at(pair as usize);
    base_view.set_count(count);
    base_view.set_unk_10(arg5);
    write_f32(arg5 as usize, (pair_view.unk_0() as i16) as f32);
    write_f32(
        arg5 as usize + 0x4,
        -(pair_view.unk_2() as i16 as i32) as f32,
    );
    base_view.set_unk_14(arg6);
    base_view.set_unk_18(arg7);
    base_view.set_unk_4(half);
    base_view.set_slot(slot as u16);
    base_view.set_unk_20(slot as u16);
    base_view.set_unk_22(half_view.unk_c());
    base_view.set_unk_2a(arg9 as u8);
    base_view.set_unk_26(entry_view.unk_6());
    base_view.set_unk_28(pair_view.unk_e());
    platform::call1(0x800D_9290, this);
    platform::call1(0x800D_9370, this);
    let vtable = base_view.unk_0();
    let method = read_u32(vtable as usize + 0x0C);
    platform::call1(method as usize, this);
    1
}

/// Runs the multi-condition gate that drives the switch/state transition and
/// then refreshes or clears four sub-objects.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D1260`.
/// - Address: `0x800D1260`, extent 592 bytes, ending at the `bclr 20,0` at
///   `0x800D14AC`.
/// - Table: none - no data word names this start (unreferenced `.text`).
/// - Observed: early returns from `0x800D0B50()`, `[this+0x1D]`,
///   `0x800B3B50(-2)`, `0x80101960()->+0x43C`, bit 0 of `[this+0x18]`,
///   `0x8042A960`, `0x8042AB84 == 2`, `0x8042AB9F`, and (only when
///   `0x8042AB84 == 0`) `[0x8042A95C]+0x26D`. It then calls virtual `+0x10`
///   on `[0x8042ADC0]` and returns when that returns 1, returns on
///   `[0x8042A6C8]+0xBCB`, returns unless `[0x804290B0] == 0x2EE`, and takes
///   the `0x8005F880(0)`/`0x800B63A0([0x8042A8D0]+4, 0x10)` path when the
///   mode is 1/4 or `[this+0x1C] != 0`, otherwise falls into the four-slot
///   loop over `[0x8042A8D0]`. The transition either sets `0x8042A960` or
///   clears `[this+0x1B]`, sets bit 0 of `[this+0x18]`, stores `4` at
///   `[this+4]` and `1` at `[0x8042A95C]+0x269`. The loop calls
///   `0x8005F900(i)`, tests bit 4 of `[slot_object+0x1C]`, calls
///   `0x8005F880(i)` and then `0x800D11F0(this, i)`; when `0x8042A961` and
///   `0x8042A960` are both non-zero it calls `0x800DC9A0` on the four
///   `+4`-spaced entries of the array at `[0x8042A9A8]`.
///
/// # Arguments
/// * `this` - state object with the mode/flag bytes at `+0x18`..`+0x1D` and
///   the state word at `+0x4` (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live state object; the globals read here must have been
/// initialised by the boot code.
///
/// # Confidence
/// medium - every call, global, test and store is literal; the meaning of the
/// mode selectors and of the four-slot table is inferred from their use.
pub unsafe fn check_pause_menu_request_800d1260(this: u32) {
    let base = this as usize;
    let base_view = Obj800d0fe0::at(base);
    let first = crate::platform::guest_fn!(0x800D_0B50usize, fn() -> u32)();
    if first != 0 {
        return;
    }
    if base_view.unk_1d() != 0 {
        return;
    }
    if platform::call1(0x800B_3B50, (-2i32) as u32) != 0 {
        return;
    }
    let state = crate::platform::guest_fn!(0x8010_1960usize, fn() -> u32)();
    let state_view = Obj800d1260State::at(state as usize);
    if state_view.unk_43c() != 0 {
        return;
    }
    if base_view.unk_18() & 1 != 0 {
        return;
    }
    if read_u8(0x8042_9FE0) != 0 {
        return;
    }
    let mode = read_u32(0x8042_A204);
    if mode == 2 {
        return;
    }
    if read_u8(0x8042_A21F) != 0 {
        return;
    }
    if mode == 0 {
        let owner = read_u32(0x8042_9FDC);
        if Obj800d1260Owner::at(owner as usize).unk_26d() != 0 {
            return;
        }
    }
    let target = read_u32(0x8042_A440);
    let vtable = read_u32(target as usize);
    let method = read_u32(vtable as usize + 0x10);
    if platform::call1(method as usize, target) == 1 {
        return;
    }
    let gate = read_u32(0x8042_9D48);
    let gate_view = Obj800e4010Gate::at(gate as usize);
    if gate != 0 && gate_view.unk_bcb() != 0 {
        return;
    }
    if read_u16(0x8042_8730) != 0x2EE {
        return;
    }
    let mode = read_u32(0x8042_A204);
    let slots = read_u32(0x8042_9F50);
    let slots_view = Obj800d1260Slots::at(slots as usize);
    if mode == 1 || mode == 4 || base_view.unk_1c() != 0 {
        let gate2 = read_u32(0x8042_9F7C);
        let gate2_view = Obj800d1260Gate2::at(gate2 as usize);
        if gate2_view.unk_b5a() != 0 {
            return;
        }
        let mut run_transition = platform::call1(0x8005_F880, 0) != 0;
        if run_transition {
            run_transition = platform::call2(0x800B_63A0, slots_view.unk_4(), 0x10) != 0;
        }
        if run_transition {
            if read_u32(0x8042_A204) == 1 {
                platform::call2(0x800D_11F0, this, 0);
                base_view.set_unk_1b(0);
                base_view.set_unk_18(base_view.unk_18() | 1);
                base_view.set_unk_4(4);
            } else {
                write_u8(0x8042_9FE0, 1);
            }
            let owner = read_u32(0x8042_9FDC);
            Obj800d1260Owner::at(owner as usize).set_unk_269(1);
            return;
        }
    }
    let mut i = 0u32;
    while i < 4 {
        if platform::call1(0x8005_F900, i) != 0
            && Obj800d1260SlotObject::at(slots_view.unk_4_by_4(i as usize) as usize).unk_1c() & 0x10
                != 0
            && platform::call1(0x8005_F880, i) != 0
        {
            platform::call2(0x800D_11F0, this, i);
        }
        i += 1;
    }
    if read_u8(0x8042_9FE1) != 0 && read_u8(0x8042_9FE0) != 0 {
        let mut j = 0u32;
        while j < 4 {
            platform::call1(
                0x800D_C9A0,
                Obj800d1260Rows::at(read_u32(0x8042_A028) as usize).unk_4_by_4(j as usize),
            );
            j += 1;
        }
    }
}

/// Registers two named effect chains when the object is in mode `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800EEE90`, extent 352 bytes, ending at the `bclr 20,0` at
///   `0x800EEFEC`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it. The tail branch at `0x800EEE7C` jumps over the preceding `blr`
///   into this start.
/// - Observed: `stwu r1,-0x50`; `mflr`; `__save_gpr`; only runs when
///   `lwz 0x7D8(this) == 1`; for two records it reads a signed count from
///   `r13-0x5570..`, a descriptor from `0x80428800..` and a label from
///   `0x80428810..`, converts the count with the `xoris 0x8000` /
///   `0x4330000080000000` idiom, and calls `0x800F11F0(this, arg, descriptor,
///   1, 0.0, count)` to get an index. It then builds `this + index*72 + 0xD8`,
///   calls `0x800DFBE0(node)` and `0x800DF990(this+8, node, label, 1)`, and
///   calls the second variant `0x800F1550` with the same arguments. After the
///   loop it repeats the build/`0x800DFBE0`/`0x800DF990` pair once for the
///   `0x80428820` label (`"W304"`) with no scale, then registers the
///   `0x80428824` (`"shadow"`) label with `r6 = 0`.
///
/// # Arguments
/// * `this` - object whose `+0x7D8` mode gates the work and whose `+0xD8`
///   array receives the effect nodes.
/// * `arg4` - second word forwarded to both index helpers.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object accepted by `0x800DFBE0`/`0x800DF990`; the
/// SDA pointer slots must hold the descriptors and strings listed above.
///
/// # Confidence
/// medium - every offset, count and call is literal; the two index helpers and
/// the `+0xD8` record layout are inferred from the register flow.
pub unsafe fn create_map_model_anims_800eee90(this: u32, arg4: u32) {
    let obj800ee2b0 = Obj800ee2b0::at(this as usize);
    if obj800ee2b0.mode() != 1 {
        return;
    }
    let build = platform::guest_fn!(0x800F_11F0usize, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let variant = platform::guest_fn!(0x800F_1550usize, fn(u32, u32, u32, u32, f32, f32) -> u32);
    for i in 0..2u32 {
        let count = platform::read_u32(
            (crate::boot::entry::SDA1_BASE - 0x5570 + i as usize * 4) as usize,
        );
        let descriptor = platform::read_u32((0x8042_8800usize + i as usize * 4) as usize);
        let label = platform::read_u32((0x8042_8810usize + i as usize * 4) as usize);
        let value = (count as i32) as f32;
        let index = build(this, arg4, descriptor, 1, 0.0, value);
        let node = this
            .wrapping_add(index.wrapping_mul(72))
            .wrapping_add(0xD8);
        platform::call1(0x800D_FBE0, node);
        platform::call4(0x800D_F990, this.wrapping_add(8), node, label, 1);
        let _ = variant(this, arg4, descriptor, 1, 0.0, value);
    }
    let tail_label =
        platform::read_u32((crate::boot::entry::SDA1_BASE - 0x6E60) as usize);
    let index = build(this, arg4, tail_label, 1, 0.0, 0.0);
    let node = this
        .wrapping_add(index.wrapping_mul(72))
        .wrapping_add(0xD8);
    platform::call1(0x800D_FBE0, node);
    platform::call4(0x800D_F990, this.wrapping_add(8), node, tail_label, 0);
    platform::call4(
        0x800D_F990,
        this.wrapping_add(8),
        node,
        (crate::boot::entry::SDA1_BASE - 0x6E5C) as u32,
        0,
    );
}

/// Runs the sixteen `+0xD8` destructor slots and tears down the ordinal
/// sub-objects.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800EFC70`, extent 408 bytes, ending at the `bclr 20,0` at
///   `0x800EFE04`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: walks sixteen `0x48`-byte records from `this+0xD8`; for each,
///   when the word at `record+4` is non-zero, it loads the record vtable at
///   `[record]` and calls slot `+0x14` with `r3 = record`. It then tests the
///   `+0x74` and `+0xA0` sub-objects with a literal descriptor (`0x802F8588`
///   and `0x802F8658`) through their vtable slot `+0x08`, and on success calls
///   slot `+0x14` on `this+0x70` and `this+0x9C`. Finally it walks the
///   `this+0xB64` pointer array (`this+0xB68` entries) calling `0x800F1B70`
///   on each element, and dispatches slot `+0x1C` on `this+0x08`.
///
/// # Arguments
/// * `this` - object owning the sixteen records and the ordinal arrays.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Every record with a non-zero `+4` word must expose a callable vtable, and
/// the `+0xB64` entries must be valid `0x800F1B70` arguments.
///
/// # Confidence
/// medium - the loop bounds, strides and vtable slots are literal; the
/// descriptors' identity is unknown.
pub unsafe fn play_map_model_anims_800efc70(this: u32) {
    let obj800ee2b0 = Obj800ee2b0::at(this as usize);
    let mut record = this.wrapping_add(0xD8);
    let mut cursor = this;
    for _ in 0..16u32 {
        if Obj800f0440::at(cursor as usize).active() != 0 {
            crate::game::bases::vmethod0(record as usize, 0x14);
        }
        record = record.wrapping_add(0x48);
        cursor = cursor.wrapping_add(0x48);
    }
    let first = obj800ee2b0.unk_74();
    let first_ok = first != 0 && {
        let mut tag = platform::GuestLocal::at_frame(0x0C, 0x802F_8588u32);
        crate::game::bases::vmethod1(first as usize, 0x08, tag.as_ptr() as u32) != 0
    };
    if first_ok {
        crate::game::bases::vmethod0((this + 0x70) as usize, 0x14);
    }
    let second = obj800ee2b0.unk_a0();
    let second_ok = second != 0 && {
        let mut tag = platform::GuestLocal::at_frame(0x08, 0x802F_8658u32);
        crate::game::bases::vmethod1(second as usize, 0x08, tag.as_ptr() as u32) != 0
    };
    if second_ok {
        crate::game::bases::vmethod0((this + 0x9C) as usize, 0x14);
    }
    let mut index = 0u32;
    while (index as i32) < obj800ee2b0.item_count() as i32 {
        let list = obj800ee2b0.item_array();
        let child = platform::read_u32((list + index * 4) as usize);
        platform::call1(0x800F_1B70, child);
        index += 1;
    }
    crate::game::bases::vmethod0((this + 0x08) as usize, 0x1C);
}

/// Applies a per-object visibility pass and folds the result with two loops.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F01B0`, extent 260 bytes, ending at the `bclr 20,0` at
///   `0x800F02B0`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `stwu r1,-0x40`; `mflr`; `__save_gpr`; calls
///   `0x800FB4B0(this, arg, &r1+0xC, f1)`, then stores
///   `0x80168400(this+8)` at `r1+8`. It loops while
///   `0x8023B760(&r1+8, &r1+0xC)` returns non-zero, calling
///   `0x800F0010(this, &r1+0xC, f1)` each time and folding `r30 &= result`
///   into a boolean; the byte at `r1+0x17` is incremented per iteration. It
///   then calls `0x800F0860(this, arg)` and walks `this+0xB64`
///   (`this+0xB68` entries), calling `0x800F1B90(node, arg)` and, when that is
///   non-zero, `0x800F1B80(node, this)`, folding each result into the same
///   boolean.
///
/// # Arguments
/// * `this` - object owning the `+0xB64` pointer array.
/// * `arg4` - word forwarded to `0x800FB4B0`, `0x800F0010`, `0x800F0860` and
///   `0x800F1B90`.
/// * `f1` - float forwarded to `0x800FB4B0` and `0x800F0010`.
///
/// # Returns
/// `1` when every folded test is non-zero, otherwise `0`.
///
/// # Safety
/// The `+0xB64` entries must be valid for both `0x800F1Bxx` calls; the scratch
/// object at `r1+0xC` must stay readable by the two helpers.
///
/// # Confidence
/// medium - both loops, the fold polarity and the scratch offsets are literal;
/// the helpers' semantics are inferred from their use as predicates.
pub unsafe fn play_route_anims_and_check_done_800f01b0(this: u32, arg4: u32, f1: f32) -> u32 {
    let obj800ee2b0 = Obj800ee2b0::at(this as usize);
    let prepare = platform::guest_fn!(0x800F_B4B0usize, fn(u32, u32, u32, f32) -> u32);
    let apply = platform::guest_fn!(0x800F_0010usize, fn(u32, u32, f32) -> u32);
    let mut scratch = platform::GuestLocal::at_frame(0x0C, [0u8; 12]);
    prepare(this, arg4, scratch.as_mut_ptr() as u32, f1);
    let mut cursor = platform::GuestLocal::at_frame(
        0x08,
        platform::call1(0x8016_8400, this.wrapping_add(8)),
    );
    let mut combined = 1u32;
    loop {
        if platform::call2(
            0x8023_B760,
            cursor.as_mut_ptr() as u32,
            scratch.as_mut_ptr() as u32,
        ) == 0
        {
            break;
        }
        let result = apply(this, scratch.as_mut_ptr() as u32, f1);
        combined = u32::from(combined & result != 0);
        scratch[11] = scratch[11].wrapping_add(1);
    }
    platform::call2(0x800F_0860, this, arg4);
    let mut index = 0u32;
    while (index as i32) < obj800ee2b0.item_count() as i32 {
        let list = obj800ee2b0.item_array();
        let node = platform::read_u32((list + index * 4) as usize);
        if platform::call2(0x800F_1B90, node, arg4) != 0 {
            let result = platform::call2(0x800F_1B80, node, this);
            combined = u32::from(combined & result != 0);
        }
        index += 1;
    }
    combined
}

/// Parses the `R<n><n>` entries of a record list and appends each to the
/// `+0x15F18` table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F54D0`, extent 468 bytes, ending at the `bclr 20,0` at
///   `0x800F56A0`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `0x80168400(arg)` fills the `r1+0xC` container; the loop walks
///   it with `0x8023B2A0`/`0x8023B360`. An element whose `+8` word is non-zero
///   resolves to `element + offset`; that record is accepted only when
///   `0x802DC69C(record) == 9`, `record[0] == 'R'`, and `record[4]` and
///   `record[8]` are ASCII digits. The record is stored at
///   `this + 0x15F18 + count*0x18` (`count = lwz 0x14(this)`), parsed with
///   `0x802E19F8(record, ..., 10)`, copied into the `r1+0x18`/`r1+0x10`
///   five-byte buffers through `0x800F9270`/`0x800F92C0`, passed through
///   `0x800F59E0(record, 20)`, `0x800F5C10` and `0x800F5A90` with `(this,
///   &r1+0x18, &r1+0x10, record, 20, 1)`, then `+0x14(this)` is incremented and
///   `0x800F5E60(this, record)` and `0x800F5D40(this, &r1+8, count)` run.
///
/// # Arguments
/// * `this` - object whose `+0x14` is the table count and whose `+0x15F18`
///   holds the `0x18`-byte records.
/// * `arg4` - list/container argument to `0x80168400`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The list element pointers and the `+0x15F18` table must be writable; the
/// `r1+0x18`/`r1+0x10` buffers must stay readable by both builders.
///
/// # Confidence
/// medium - every offset, test and call is literal; the record and text
/// semantics are inferred from the digits and the `'R'` prefix.
pub unsafe fn collect_numbered_records_800f54d0(this: u32, arg4: u32) {
    let obj800f54d0 = Obj800f54d0::at(this as usize);
    let mut container = platform::GuestLocal::at_frame(
        0x0C,
        platform::call1(0x8016_8400, arg4),
    );
    let mut found = platform::GuestLocal::at_frame(0x08, 0u32);
    let mut text_a = platform::GuestLocal::at_frame(0x18, [0u8; 5]);
    let mut text_b = platform::GuestLocal::at_frame(0x10, [0u8; 5]);
    let mut index = 0u32;
    loop {
        let count = platform::call1(0x8023_B360, container.as_mut_ptr() as u32);
        if index >= count {
            break;
        }
        let element = platform::call2(
            0x8023_B2A0,
            container.as_mut_ptr() as u32,
            index,
        );
        let element_view = Obj800f54d0Element::at(element as usize);
        *found = element;
        let offset = element_view.unk_8();
        let record = if offset != 0 {
            element.wrapping_add(offset)
        } else {
            0
        };
        let record_view = Obj800f54d0Record::at(record as usize);
        if platform::call1(0x802D_C69C, record) == 9
            && record_view.unk_0() == 0x52
            && record_view.unk_4().wrapping_sub(48) <= 9
            && record_view.unk_8().wrapping_sub(48) <= 9
        {
            let slot = obj800f54d0.count();
            let destination = this
                .wrapping_add(0x15F18)
                .wrapping_add(slot.wrapping_mul(0x18));
            platform::call3(0x802E_19F8, destination, record, 10);
            platform::call2(0x800F_9270, destination, text_a.as_mut_ptr() as u32);
            platform::call2(0x800F_92C0, destination, text_b.as_mut_ptr() as u32);
            platform::call2(0x800F_59E0, destination, 20);
            platform::call6(
                0x800F_5C10,
                this,
                text_a.as_mut_ptr() as u32,
                text_b.as_mut_ptr() as u32,
                destination,
                20,
                1,
            );
            platform::call6(
                0x800F_5A90,
                this,
                text_a.as_mut_ptr() as u32,
                text_b.as_mut_ptr() as u32,
                destination,
                20,
                1,
            );
            let new_count = slot.wrapping_add(1);
            obj800f54d0.set_count(new_count);
            platform::call2(0x800F_5E60, this, destination);
            platform::call3(
                0x800F_5D40,
                this,
                found.as_mut_ptr() as u32,
                new_count.wrapping_sub(1),
            );
        }
        index += 1;
    }
}

/// Sets four fields from a segment scale and a signed count.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F6130`, extent 240 bytes, ending at the `bclr 20,0` at
///   `0x800F621C`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `stwu r1,-0x70`; saves `f28..f31`; `f0 = 2.0 * f1`
///   (`lfs r2-0x60E8`, `fmuls`) and `f2 = -f0`; converts the signed `r6`
///   through `xoris 0x8000`/`lfd 0x4330000080000000`/`fsubs`; reads the three
///   floats at `r4` and `r5`, computes `sqrt(dx*dx+dz*dz)` via `0x802BE470`,
///   and stores `f2` at `+0x118`, `-2*f1/n` at `+0x114`, `f1` at `+0xEC` and
///   `sqrt/n` at `+0x10C`. The `dx`/`dy`/`dz` words are also spilled to
///   `r1+8..+0x10`.
///
/// # Arguments
/// * `this` - object receiving the four floats.
/// * `a` - first three-float vector (`r4`).
/// * `b` - second three-float vector (`r5`).
/// * `count` - signed divisor (`r6`).
/// * `f1` - scale/leaf value (`f1`).
/// * `f2` - value stored at `+0x118` (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `a` and `b` must each point at three readable floats; `this` must be
/// writable; `count` must not be zero.
///
/// # Confidence
/// medium - the arithmetic, offsets and `sqrt` call are literal; the field
/// meanings are inferred.
pub unsafe fn init_demo_jump_arc_from_speed_800f6130(this: u32, a: u32, b: u32, count: i32, f1: f32, f2: f32) {
    let a_view = Obj800f6130A::at(a as usize);
    let b_view = Obj800f6130B::at(b as usize);
    let obj800f6130 = Obj800f6130::at(this as usize);
    let two = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60E8);
    let scaled = two * f1;
    let negated = -scaled;
    let n = count as f32;
    let dx = b_view.unk_0() - a_view.unk_0();
    let dy = b_view.unk_4() - a_view.unk_4();
    let dz = b_view.unk_8() - a_view.unk_8();
    let mut spilled = platform::GuestLocal::at_frame(0x08, [dx, dy, dz]);
    let _ = spilled.as_ptr();
    let ratio = negated / n;
    let length = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32)(dx * dx + dz * dz);
    obj800f6130.set_unk_118(f2);
    obj800f6130.set_unk_114(ratio);
    obj800f6130.set_unk_ec(f1);
    obj800f6130.set_unk_10c(length / n);
}

/// Sets four fields from a segment direction and a signed count.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F6220`, extent 248 bytes, ending at the `bclr 20,0` at
///   `0x800F6314`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it. The tail branch at `0x800F6124` targets this start.
/// - Observed: `stwu r1,-0x70`; saves `f28..f31`; converts the signed `r6`
///   through the `xoris 0x8000` idiom; computes `f4 = f1*n - dy`,
///   `f28 = -2*f4/n^2`, and `sqrt(dx*dx+dz*dz)/n`; stores `f2` at `+0x118`,
///   `-2*(f1*n-dy)/n^2` at `+0x114`, `f1` at `+0xEC` and the length ratio at
///   `+0x10C`. The deltas are spilled to `r1+8..+0x10`.
///
/// # Arguments
/// * `this` - object receiving the four floats.
/// * `a` - first three-float vector (`r4`).
/// * `b` - second three-float vector (`r5`).
/// * `count` - signed divisor (`r6`).
/// * `f1` - scale value used in the `f1*n - dy` term (`f1`).
/// * `f2` - value stored at `+0x118` (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `a` and `b` must each point at three readable floats; `this` must be
/// writable; `count` must not be zero.
///
/// # Confidence
/// medium - the arithmetic, offsets and `sqrt` call are literal; the field
/// meanings are inferred.
pub unsafe fn init_demo_jump_arc_to_target_800f6220(this: u32, a: u32, b: u32, count: i32, f1: f32, f2: f32) {
    let a_view = Obj800f6220::at(a as usize);
    let b_view = Obj800f6220B::at(b as usize);
    let obj800f6130 = Obj800f6130::at(this as usize);
    let n = count as f32;
    let dx = b_view.unk_0() - a_view.unk_0();
    let dy = b_view.unk_4() - a_view.unk_4();
    let dz = b_view.unk_8() - a_view.unk_8();
    let mut spilled = platform::GuestLocal::at_frame(0x08, [dx, dy, dz]);
    let _ = spilled.as_ptr();
    let offset = f1 * n - dy;
    let ratio = (-2.0 * offset) / (n * n);
    let length = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32)(dx * dx + dz * dz);
    obj800f6130.set_unk_118(f2);
    obj800f6130.set_unk_114(ratio);
    obj800f6130.set_unk_ec(f1);
    obj800f6130.set_unk_10c(length / n);
}

/// Reports whether a point lies nearer the third than the second marker.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F65C0`, extent 328 bytes, ending at the `bclr 20,0` at
///   `0x800F6704`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `stwu r1,-0x60`; saves `f30`/`f31`; computes three horizontal
///   lengths through `0x802BE470` - `distance(b, a)`,
///   `distance(this+0xB8, a)` and `distance(this+0xAC, a)` - spilling each
///   delta triple to `r1+0x20`, `r1+0x14` and `r1+0x08`. Returns `1` only when
///   `second < first` and `third >= first` (`fcmpo`/`bc 4,0` and the
///   `cror 2,1,2`/`bc 4,2` pair against `r2-0x60CC` = `0.0`).
///
/// # Arguments
/// * `this` - object whose `+0xAC` and `+0xB8` markers are compared.
/// * `a` - reference point (`r4`).
/// * `b` - second marker point (`r5`).
///
/// # Returns
/// `1` when the third marker is at least as far as the first and the second is
/// closer than the first, otherwise `0`.
///
/// # Safety
/// `a` and `b` must point at three readable floats; `this` must expose the
/// eight floats at `+0xAC..+0xC0`.
///
/// # Confidence
/// medium - the three distance computations and both branches are literal; the
/// marker roles are inferred from the callers' offsets.
pub unsafe fn test_distance_order_800f65c0(this: u32, a: u32, b: u32) -> u32 {
    let a_view = Obj800f65c0A::at(a as usize);
    let b_view = Obj800f65c0B::at(b as usize);
    let obj800f65c0 = Obj800f65c0::at(this as usize);
    let ax = a_view.unk_0();
    let ay = a_view.unk_4();
    let az = a_view.unk_8();
    let dx1 = b_view.unk_0() - ax;
    let dy1 = b_view.unk_4() - ay;
    let dz1 = b_view.unk_8() - az;
    let mut first_store = platform::GuestLocal::at_frame(0x20, [dx1, dy1, dz1]);
    let _ = first_store.as_ptr();
    let first = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32)(dx1 * dx1 + dz1 * dz1);
    let dx2 = obj800f65c0.unk_b8() - ax;
    let dy2 = obj800f65c0.unk_bc() - ay;
    let dz2 = obj800f65c0.unk_c0() - az;
    let mut second_store = platform::GuestLocal::at_frame(0x14, [dx2, dy2, dz2]);
    let _ = second_store.as_ptr();
    let second = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32)(dx2 * dx2 + dz2 * dz2);
    let dx3 = obj800f65c0.unk_ac() - ax;
    let dy3 = obj800f65c0.unk_b0() - ay;
    let dz3 = obj800f65c0.unk_b4() - az;
    let mut third_store = platform::GuestLocal::at_frame(0x08, [dx3, dy3, dz3]);
    let _ = third_store.as_ptr();
    let third = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32)(dx3 * dx3 + dz3 * dz3);
    u32::from(second < first && third >= first)
}

/// Rebuilds the `+0x698` sample block and the `+0x6B2` heading.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F7CA0`, extent 256 bytes, ending at the `bclr 20,0` at
///   `0x800F7D9C`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `0x800F8050(&r1+0x20, this)` fills a three-float sample stored
///   at `+0x698..+0x6A0`; `+0x6A4..+0x6AC` copy `+0xAC..+0xB4`; `+0x10C` gets
///   `f1`, `+0x114`/`+0x118` get `-5.0`/`-10.0` (`r2-0x60B0`/`-0x60AC`), and
///   `+0x6B6` is zeroed. A second `0x800F8050(&r1+0x14, this)` yields a point;
///   its `x`/`z` minus `+0xAC`/`+0xB4` feed `0x801611C0` (angle), stored as a
///   halfword at `+0x6B2`. `0x800F8730(this)` then sets `+0x6B8` to `1` or
///   `0`.
///
/// # Arguments
/// * `this` - object owning the sample and heading fields.
/// * `f1` - value stored at `+0x10C` (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live object accepted by `0x800F8050` and `0x800F8730`.
///
/// # Confidence
/// medium - every store and call is literal; the `-5`/`-10` constants and the
/// heading halfword are inferred from their use.
pub unsafe fn setup_map_enemy_move_to_next_point_800f7ca0(this: u32, f1: f32) {
    let obj800f7ca0 = Obj800f7ca0::at(this as usize);
    let mut sample = platform::GuestLocal::at_frame(0x20, [0.0f32; 3]);
    platform::call2(0x800F_8050, sample.as_mut_ptr() as u32, this);
    obj800f7ca0.set_unk_698(sample[0]);
    obj800f7ca0.set_unk_69c(sample[1]);
    obj800f7ca0.set_unk_6a0(sample[2]);
    obj800f7ca0.set_unk_6a4(obj800f7ca0.unk_ac());
    obj800f7ca0.set_unk_6a8(obj800f7ca0.unk_b0());
    obj800f7ca0.set_unk_6ac(obj800f7ca0.unk_b4());
    obj800f7ca0.set_unk_10c(f1);
    obj800f7ca0.set_unk_114(platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60B0));
    obj800f7ca0.set_unk_118(platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60AC));
    obj800f7ca0.set_unk_6b6(0);
    let mut point = platform::GuestLocal::at_frame(0x14, [0.0f32; 3]);
    platform::call2(0x800F_8050, point.as_mut_ptr() as u32, this);
    let dx = point[0] - obj800f7ca0.unk_ac();
    let dz = point[2] - obj800f7ca0.unk_b4();
    let angle = platform::guest_fn!(0x8016_11C0usize, fn(f32, f32) -> u32)(dx, dz);
    obj800f7ca0.set_unk_6b2(angle as u16);
    let okay = platform::call1(0x800F_8730, this);
    obj800f7ca0.set_unk_6b8(u32::from(okay != 0));
}

/// Builds a transform at `+0x7C` from the actor position and rotates it.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800F8820`, extent 340 bytes, ending at the `bclr 20,0` at
///   `0x800F8970`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `stwu r1,-0xA0`; saves `f29..f31`; calls virtual slot `+0x1C`
///   on `object`; builds a translation matrix at `this+0x7C` with
///   `0x801C0BD0(x = +0xAC, y = +0xB0+f1, z = +0xB4)`; passes the three
///   halfwords `+0x100..+0x104` to `0x8016EF50(this+0x7C, &x, &y, &z)`; builds
///   a second matrix at `r1+0x38` with `(0, -f1, 0)` and concatenates it with
///   `0x801C0540(this+0x7C, &m, this+0x7C)`; then calls
///   `0x8016A170(object, this+0x7C)`, `0x8016A150(object, this+0xDC)`,
///   `0x8016A1A0(object, 0)` and `0x800F6910(this, f2, f3)`.
///
/// # Arguments
/// * `this` - actor owning the `+0x7C` transform and `+0x100` angles.
/// * `object` - object whose virtual `+0x1C` slot is called.
/// * `f1` - Y lift added to the translation and negated for the second matrix.
/// * `f2` - first float forwarded to `0x800F6910`.
/// * `f3` - second float forwarded to `0x800F6910`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live actor and `object` must expose callable virtual slots
/// for `0x8016A170`/`0x8016A150`/`0x8016A1A0`.
///
/// # Confidence
/// medium - every matrix call, angle and offset is literal; the final helper's
/// arguments are inferred from the register flow.
pub unsafe fn update_demo_actor_model_and_shadow_800f8820(this: u32, object: u32, f1: f32, f2: f32, f3: f32) {
    let obj800f8820 = Obj800f8820::at(this as usize);
    crate::game::bases::vmethod0(object as usize, 0x1C);
    let x = obj800f8820.unk_ac();
    let y = obj800f8820.unk_b0() + f1;
    let z = obj800f8820.unk_b4();
    crate::game::bases::call_f32x3_u32(0x801C_0BD0, x, y, z, this.wrapping_add(0x7C));
    let mut angle_x =
        platform::GuestLocal::at_frame(0x08, obj800f8820.unk_100());
    let mut angle_y =
        platform::GuestLocal::at_frame(0x0C, obj800f8820.unk_102());
    let mut angle_z =
        platform::GuestLocal::at_frame(0x10, obj800f8820.unk_104());
    platform::call4(
        0x8016_EF50,
        this.wrapping_add(0x7C),
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32,
    );
    let mut offset = platform::GuestLocal::at_frame_unwritten(0x38, [0u32; 12]);
    crate::game::bases::call_f32x3_u32(0x801C_0BD0, 0.0, -f1, 0.0, offset.as_mut_ptr() as u32);
    platform::call3(
        0x801C_0540,
        this.wrapping_add(0x7C),
        offset.as_mut_ptr() as u32,
        this.wrapping_add(0x7C),
    );
    platform::call2(0x8016_A170, object, this.wrapping_add(0x7C));
    platform::call2(0x8016_A150, object, this.wrapping_add(0xDC));
    platform::call2(0x8016_A1A0, object, 0);
    platform::guest_fn!(0x800F_6910usize, fn(u32, f32, f32))(this, f2, f3);
}

/// Builds the `this` rectangle from the manager's `+0x240` mode.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800FC5C0`, extent 552 bytes, ending at the `bclr 20,0` at
///   `0x800FC7E4`.
/// - Table: none - `unreferenced` in `work/phase15/x2/x04.tsv`; no data word
///   names it.
/// - Observed: `stwu r1,-0x50`; saves `f30`/`f31`; loads the manager at
///   `r13-0x54E0`, calls `0x80100940`, and switches on `manager+0x240`. For
///   modes `2`, `3`, `4` and `5` it reads `manager+0xAC..+0xB4`, halves `f1`
///   and `f2` (`r2-0x6080` = `0.5`), and writes the six floats
///   `(x-dx, y, z-dz, x+dx, y, z+dz)` into `this+0..+0x14`; other modes leave
///   `this` untouched. The `fcmpo`/`frsp` pairs are redundant NaN guards that
///   do not change the stored values.
///
/// # Arguments
/// * `this` - six-float rectangle destination (`r3`).
/// * `f1` - full width before halving (`f1`).
/// * `f2` - full depth before halving (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be writable and the manager SDA slot must be live.
///
/// # Confidence
/// medium - the mode test, the four identical arms and every offset are
/// literal; the four modes collapsing to one output is inferred from the
/// listings.
pub unsafe fn set_bounds_from_center_800fc5c0(this: u32, f1: f32, f2: f32) {
    let obj800fc5c0 = Obj800fc5c0::at(this as usize);
    let manager = platform::read_u32((crate::boot::entry::SDA1_BASE - 0x54E0) as usize);
    let manager_view = Obj800fc5c0Manager::at(manager as usize);
    platform::call0(0x8010_0940);
    let mode = manager_view.unk_240();
    if (2..=5).contains(&mode) {
        let center_x = manager_view.unk_ac();
        let center_y = manager_view.unk_b0();
        let center_z = manager_view.unk_b4();
        let half = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6080);
        let dx = f1 * half;
        let dz = f2 * half;
        obj800fc5c0.set_unk_0(center_x - dx);
        obj800fc5c0.set_unk_4(center_y);
        obj800fc5c0.set_unk_8(center_z - dz);
        obj800fc5c0.set_unk_c(center_x + dx);
        obj800fc5c0.set_unk_10(center_y);
        obj800fc5c0.set_unk_14(center_z + dz);
    }
}

/// Samples a scalar-float Hermite spline at `t`, searching its node list.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800E85A0`, extent 456 bytes, ending at the `bclr 20,0` at
///   `0x800E8764`; the preceding word is zero.
/// - Table: none known - `deferred3/g02.tsv` lists no run-base or slot.
/// - Observed: `count = [this+0x18]`, list head `[this+0x8]`, tail
///   `[this+0x10]`; a node is `{next +0x8, value f32 +0xC, tangent f32 +0x10,
///   key f32 +0x14}`. A one-node list returns the head value. `t > head.key`
///   returns the head value and `t >= tail.key` returns the tail value.
///   Otherwise the body binary-searches (`key == t` narrows the high bound,
///   a miss narrows the low bound), walks to the two neighbouring nodes and
///   evaluates the cubic Hermite form
///   `value0*h00 + value1*h01 + den*(tangent0*h10 + tangent1*h11)` with
///   `h00 = 1+2t^3-3t^2`, `h10 = t^3-2t^2+t`, `h01 = -2t^3+3t^2`,
///   `h11 = t^3-t^2` and `den = key1-key0`; the constants are the SDA2 words
///   at `r2-0x6318..r2-0x6324` (`-2, 3, 2, 1`). There are no calls.
///
/// # Arguments
/// * `this` - spline object with `+0x8`, `+0x10` and `+0x18` (`r3`).
/// * `f1` - sample key (`f1`).
///
/// # Returns
/// The interpolated scalar.
///
/// # Safety
/// The node chain must be readable through the two neighbouring nodes.
///
/// # Confidence
/// high - every branch, list link, key and float operation is literal; the
/// Hermite factorisation is the same expression sequence as the listing.
pub unsafe fn hermite_lookup_800e85a0(this: u32, f1: f32) -> f32 {
    let base = this as usize;
    let base_view = Obj800e85a0::at(base);
    let count = base_view.count();
    let head = base_view.head();
    let head_view = Obj800e85a0Node::at(head as usize);
    if count == 1 {
        return head_view.unk_c();
    }
    let head_key = head_view.key();
    if f1 <= head_key {
        return head_view.unk_c();
    }
    let tail = base_view.tail();
    let tail_view = Obj800e85a0Node::at(tail as usize);
    let tail_key = tail_view.key();
    if f1 >= tail_key {
        return tail_view.unk_c();
    }

    let mut lo = 0u32;
    let mut hi = count.wrapping_sub(1);
    while lo != hi.wrapping_sub(1) && lo != hi {
        let sum = lo.wrapping_add(hi);
        let mid = ((sum.wrapping_add((sum >> 30) & 1)) as i32 >> 1) as u32;
        let mut node = head;
        let mut index = 0u32;
        while index < mid && index < count {
            node = Obj800e85a0Node::at(node as usize).next();
            index += 1;
        }
        if f1 == Obj800e85a0Node::at(node as usize).key() {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    let mut node_lo = head;
    let mut index = 0u32;
    while index < lo && index < count {
        node_lo = Obj800e85a0Node::at(node_lo as usize).next();
        index += 1;
    }
    let mut node_hi = head;
    index = 0;
    while index < hi && index < count {
        node_hi = Obj800e85a0Node::at(node_hi as usize).next();
        index += 1;
    }

    let key_lo = Obj800e85a0Node::at(node_lo as usize).key();
    let key_hi = Obj800e85a0Node::at(node_hi as usize).key();
    let value_lo = Obj800e85a0Node::at(node_lo as usize).unk_c();
    let value_hi = Obj800e85a0Node::at(node_hi as usize).unk_c();
    let tangent_lo = Obj800e85a0Node::at(node_lo as usize).tangent();
    let tangent_hi = Obj800e85a0Node::at(node_hi as usize).tangent();

    let d = platform::fsubs(f1 as f64, key_lo as f64);
    let den = platform::fsubs(key_hi as f64, key_lo as f64);
    let inv = 1.0f32 / den;
    let d2 = platform::fmuls(d as f64, d as f64);
    let a = platform::fmuls(inv as f64, d2 as f64);
    let b = platform::fmuls(a as f64, inv as f64);
    let two_a = platform::fmuls(2.0, a as f64);
    let c = platform::fmuls(d as f64, b as f64);
    let three_b = platform::fmuls(3.0, b as f64);
    let c_inv = platform::fmuls(c as f64, inv as f64);
    let h10 = platform::fadds(d as f64, platform::fsubs(c as f64, two_a as f64) as f64);
    let h00 = platform::fadds(
        1.0,
        platform::fsubs(
            platform::fmuls(2.0, c_inv as f64) as f64,
            three_b as f64,
        ) as f64,
    );
    let h01 = platform::fadds(
        platform::fmuls(-2.0, c_inv as f64) as f64,
        three_b as f64,
    );
    let h11 = platform::fsubs(c as f64, a as f64);

    let term_lo = platform::fmuls(value_lo as f64, h00 as f64);
    let term_hi = platform::fmuls(value_hi as f64, h01 as f64);
    let term_tan_lo = platform::fmuls(tangent_lo as f64, h10 as f64);
    let term_tan_hi = platform::fmuls(tangent_hi as f64, h11 as f64);
    let sum = platform::fadds(term_lo as f64, term_hi as f64);
    let sum = platform::fadds(term_tan_lo as f64, sum as f64);
    platform::fadds(term_tan_hi as f64, sum as f64)
}

/// Samples an integer Hermite spline at `t`, truncating the result to an int.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800E8370`, extent 552 bytes, ending at the `bclr 20,0` at
///   `0x800E8594`; the preceding word is zero.
/// - Table: none known - `deferred3/g02.tsv` lists no run-base or slot.
/// - Observed: the same list search as `0x800E85A0` (`count [this+0x18]`,
///   head `+0x8`, tail `+0x10`, node `{next +0x8, value i32 +0xC, tangent
///   i32 +0x10, key f32 +0x14}`), but the head/tail shortcuts return the
///   value word and the two neighbours' value and tangent words are converted
///   as signed integers through the `xoris 0x8000`/`2^52` idiom. It evaluates
///   the same Hermite form in singles and ends with `fctiwz`.
///
/// # Arguments
/// * `this` - spline object (`r3`).
/// * `f1` - sample key (`f1`).
///
/// # Returns
/// The interpolated value truncated toward zero.
///
/// # Safety
/// The node chain and its integer fields must be readable.
///
/// # Confidence
/// medium - the search, conversions and stores are literal; the two integer
/// fields are inferred to be the value and tangent from the Hermite terms.
pub unsafe fn hermite_lookup_int_800e8370(this: u32, f1: f32) -> u32 {
    let base = this as usize;
    let base_view = Obj800e8370::at(base);
    let count = base_view.count();
    let head = base_view.head();
    let head_view = Obj800e8370Node::at(head as usize);
    if count == 1 {
        return head_view.unk_c();
    }
    let head_key = head_view.key();
    if f1 <= head_key {
        return head_view.unk_c();
    }
    let tail = base_view.tail();
    let tail_view = Obj800e8370Node::at(tail as usize);
    let tail_key = tail_view.key();
    if f1 >= tail_key {
        return tail_view.unk_c();
    }

    let mut lo = 0u32;
    let mut hi = count.wrapping_sub(1);
    while lo != hi.wrapping_sub(1) && lo != hi {
        let sum = lo.wrapping_add(hi);
        let mid = ((sum.wrapping_add((sum >> 30) & 1)) as i32 >> 1) as u32;
        let mut node = head;
        let mut index = 0u32;
        while index < mid && index < count {
            node = Obj800e8370Node::at(node as usize).next();
            index += 1;
        }
        if f1 == Obj800e8370Node::at(node as usize).key() {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    let mut node_lo = head;
    let mut index = 0u32;
    while index < lo && index < count {
        node_lo = Obj800e8370Node::at(node_lo as usize).next();
        index += 1;
    }
    let mut node_hi = head;
    index = 0;
    while index < hi && index < count {
        node_hi = Obj800e8370Node::at(node_hi as usize).next();
        index += 1;
    }

    let key_lo = Obj800e8370Node::at(node_lo as usize).key();
    let key_hi = Obj800e8370Node::at(node_hi as usize).key();
    let value_lo = Obj800e8370Node::at(node_lo as usize).unk_c() as i32 as f32;
    let value_hi = Obj800e8370Node::at(node_hi as usize).unk_c() as i32 as f32;
    let tangent_lo = Obj800e8370Node::at(node_lo as usize).unk_10() as i32 as f32;
    let tangent_hi = Obj800e8370Node::at(node_hi as usize).unk_10() as i32 as f32;

    let d = platform::fsubs(f1 as f64, key_lo as f64);
    let den = platform::fsubs(key_hi as f64, key_lo as f64);
    let inv = 1.0f32 / den;
    let d2 = platform::fmuls(d as f64, d as f64);
    let a = platform::fmuls(inv as f64, d2 as f64);
    let b = platform::fmuls(a as f64, inv as f64);
    let two_a = platform::fmuls(2.0, a as f64);
    let c = platform::fmuls(d as f64, b as f64);
    let three_b = platform::fmuls(3.0, b as f64);
    let c_inv = platform::fmuls(c as f64, inv as f64);
    let h10 = platform::fadds(d as f64, platform::fsubs(c as f64, two_a as f64) as f64);
    let h00 = platform::fadds(
        1.0,
        platform::fsubs(
            platform::fmuls(2.0, c_inv as f64) as f64,
            three_b as f64,
        ) as f64,
    );
    let h01 = platform::fadds(
        platform::fmuls(-2.0, c_inv as f64) as f64,
        three_b as f64,
    );
    let h11 = platform::fsubs(c as f64, a as f64);

    let term_lo = platform::fmuls(value_lo as f64, h00 as f64);
    let term_hi = platform::fmuls(value_hi as f64, h01 as f64);
    let term_tan_lo = platform::fmuls(tangent_lo as f64, h10 as f64);
    let term_tan_hi = platform::fmuls(tangent_hi as f64, h11 as f64);
    let sum = platform::fadds(term_lo as f64, term_hi as f64);
    let sum = platform::fadds(term_tan_lo as f64, sum as f64);
    let value = platform::fadds(term_tan_hi as f64, sum as f64);
    (value as i32) as u32
}

/// Samples a three-float Hermite spline at `t` into `out`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800E8770`, extent 828 bytes, ending at the `bclr 20,0` at
///   `0x800E8AA8`; the preceding word is zero.
/// - Table: none known - `deferred3/g02.tsv` lists no run-base or slot.
/// - Observed: `out` is `r3`, the curve is `r4` and the key is `f1`; `count =
///   [curve+0x18]`, head `+0x8`, tail `+0x10`, and a node is `{next +0x8,
///   value xyz +0xC/+0x10/+0x14, tangent xyz +0x18/+0x1C/+0x20, key f32
///   +0x24}`. One node, `t <= head.key` or `t >= tail.key` copies the node's
///   three value floats to `out`. Otherwise the body binary-searches on
///   `+0x24`, walks to the two neighbours, evaluates the same cubic Hermite
///   form per component and stores `x`, `y`, `z` at `out+0..+8`. There are no
///   calls.
///
/// # Arguments
/// * `out` - three-float destination (`r3`).
/// * `curve` - spline object (`r4`).
/// * `f1` - sample key (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The node chain must be readable and `out` must be writable.
///
/// # Confidence
/// high - every branch, key, component offset and float operation is literal.
pub unsafe fn hermite_vec3_lookup_800e8770(out: u32, curve: u32, f1: f32) {
    let out_view = Vec3 { addr: out as u32 };
    let base = curve as usize;
    let base_view = Obj800e8770::at(base);
    let count = base_view.count();
    let head = base_view.head();
    let head_view = Obj800e8770Node::at(head as usize);
    if count == 1 || f1 <= head_view.key() {
        out_view.set_x(head_view.unk_c());
        out_view.set_y(head_view.unk_10());
        out_view.set_z(head_view.unk_14());
        return;
    }
    let tail = base_view.tail();
    let tail_view = Obj800e8770Node::at(tail as usize);
    if f1 >= tail_view.key() {
        out_view.set_x(tail_view.unk_c());
        out_view.set_y(tail_view.unk_10());
        out_view.set_z(tail_view.unk_14());
        return;
    }

    let mut lo = 0u32;
    let mut hi = count.wrapping_sub(1);
    while lo != hi.wrapping_sub(1) && lo != hi {
        let sum = lo.wrapping_add(hi);
        let mid = ((sum.wrapping_add((sum >> 30) & 1)) as i32 >> 1) as u32;
        let mut node = head;
        let mut index = 0u32;
        while index < mid && index < count {
            node = Obj800e8770Node::at(node as usize).next();
            index += 1;
        }
        if f1 == Obj800e8770Node::at(node as usize).key() {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    let mut node_lo = head;
    let mut index = 0u32;
    while index < lo && index < count {
        node_lo = Obj800e8770Node::at(node_lo as usize).next();
        index += 1;
    }
    let mut node_hi = head;
    index = 0;
    while index < hi && index < count {
        node_hi = Obj800e8770Node::at(node_hi as usize).next();
        index += 1;
    }
    let low = node_lo as usize;
    let low_view = Obj800e8770Node::at(low);
    let high = node_hi as usize;
    let high_view = Obj800e8770Node::at(high);

    let key_lo = low_view.key();
    let key_hi = high_view.key();
    let d = platform::fsubs(f1 as f64, key_lo as f64);
    let den = platform::fsubs(key_hi as f64, key_lo as f64);
    let inv = 1.0f32 / den;
    let d2 = platform::fmuls(d as f64, d as f64);
    let a = platform::fmuls(inv as f64, d2 as f64);
    let b = platform::fmuls(a as f64, inv as f64);
    let two_a = platform::fmuls(2.0, a as f64);
    let c = platform::fmuls(d as f64, b as f64);
    let three_b = platform::fmuls(3.0, b as f64);
    let c_inv = platform::fmuls(c as f64, inv as f64);
    let h10 = platform::fadds(d as f64, platform::fsubs(c as f64, two_a as f64) as f64);
    let h00 = platform::fadds(
        1.0,
        platform::fsubs(
            platform::fmuls(2.0, c_inv as f64) as f64,
            three_b as f64,
        ) as f64,
    );
    let h01 = platform::fadds(
        platform::fmuls(-2.0, c_inv as f64) as f64,
        three_b as f64,
    );
    let h11 = platform::fsubs(c as f64, a as f64);

    let low_x = low_view.unk_c();
    let low_y = low_view.unk_10();
    let low_z = low_view.unk_14();
    let high_x = high_view.unk_c();
    let high_y = high_view.unk_10();
    let high_z = high_view.unk_14();
    let tan_low_x = low_view.unk_18();
    let tan_low_y = low_view.unk_1c();
    let tan_low_z = low_view.unk_20();
    let tan_high_x = high_view.unk_18();
    let tan_high_y = high_view.unk_1c();
    let tan_high_z = high_view.unk_20();

    let x_lo = platform::fmuls(low_x as f64, h00 as f64);
    let y_lo = platform::fmuls(low_y as f64, h00 as f64);
    let z_lo = platform::fmuls(low_z as f64, h00 as f64);
    let x_hi = platform::fmuls(high_x as f64, h01 as f64);
    let y_hi = platform::fmuls(high_y as f64, h01 as f64);
    let z_hi = platform::fmuls(high_z as f64, h01 as f64);
    let x = platform::fadds(x_lo as f64, x_hi as f64);
    let x = platform::fadds(x as f64, platform::fmuls(tan_low_x as f64, h10 as f64) as f64);
    let x = platform::fadds(x as f64, platform::fmuls(tan_high_x as f64, h11 as f64) as f64);
    let y = platform::fadds(y_lo as f64, y_hi as f64);
    let y = platform::fadds(y as f64, platform::fmuls(tan_low_y as f64, h10 as f64) as f64);
    let y = platform::fadds(y as f64, platform::fmuls(tan_high_y as f64, h11 as f64) as f64);
    let z = platform::fadds(z_lo as f64, z_hi as f64);
    let z = platform::fadds(z as f64, platform::fmuls(tan_low_z as f64, h10 as f64) as f64);
    let z = platform::fadds(z as f64, platform::fmuls(tan_high_z as f64, h11 as f64) as f64);

    out_view.set_x(x);
    out_view.set_y(y);
    out_view.set_z(z);
}

// ===========================================================================
// Lane P113 (residual sweep) - two empty leaves at `0x800FA61C`/`0x800FA620`
// ===========================================================================
//
// Both were still residual after the 2026-12-04 refresh. The pair sits between
// the `bclr 20,0` at `0x800FA618` and the zero padding before the next routine
// at `0x800FA630`, so each is a separate one-word body.

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FA61C`.
/// - Address: `0x800FA61C`, extent 4 bytes, the single word `bclr 20,0`; the
///   preceding routine ends at `0x800FA618` with `bclr 20,0`, its sibling
///   starts at `0x800FA620`, and the next non-empty routine starts at
///   `0x800FA630` after three zero words.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// medium-high - the body is exactly one `blr`; a three-word zero run follows,
/// so it is a staged empty leaf rather than a branch target inside a routine.
pub unsafe fn noop_800fa61c() {}

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FA620`.
/// - Address: `0x800FA620`, extent 4 bytes, the single word `bclr 20,0`; the
///   preceding word is the `bclr 20,0` of `0x800FA61C`, and two zero words
///   separate it from the next routine at `0x800FA630`.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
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
/// medium-high - the body is exactly one `blr` followed by zero padding; the
/// two-word pair is treated as two adjacent empty leaves.
pub unsafe fn noop_800fa620() {}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P115 - deferred2 starts of `work/phase15/deferred2/e01.tsv`
//
// Three of the twenty deferred starts in this band were settled here; the rest
// are large float/vector state machines or stack-ABI bodies, listed with
// reasons in `work/phase15/lane-P115.md`.
// ---------------------------------------------------------------------------

/// Selects one of the line states from the quantised `+0x40`/`+0x44` pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C1580`.
/// - Address: `0x800C1580`, extent `372` bytes, ending at the `bclr 20,0` at
///   `0x800C16F4`; two zero words follow and the next routine starts at
///   `0x800C1700`.
/// - Table: none - no data word points at it; called from code such as the
///   enemies that use it.
/// - Observed: `stwu r1,-0x40`; `+0x6A = 0`; `fmod(*(+0x40), 2.75)` must be
///   inside `(-0.1f, 0.1f)` or the default state is taken; both `+0x40` and
///   `+0x44` are truncated to `16.0f` steps, the first minus `16.0f`; the pair
///   is passed to `0x800C17A0`; kind `6`/`4` writes `+0x50`/`+0x54` and calls
///   virtual `+0x18` on `this+0x6C` with `0x80358F50`/`0x80358F90`, otherwise
///   `0x80358E50` is used.
///
/// # Arguments
/// * `this` - line object (`r3`); `f1` is not read from the caller.
///
/// # Returns
/// Nothing; the epilogue leaves the last virtual call's `r3`.
///
/// # Confidence
/// medium - the fmod gate, quantisation, kind tests and state constants are
/// literal; the state roles are inferred from their names.
pub unsafe fn change_line_state_by_left_unit_800c1580(this: u32) {
    let obj800c1580 = Obj800c1580::at(this as usize);
    let fmod = platform::guest_fn!(0x802E_8614, fn(f64, f64) -> f64);
    let reduced = fmod(obj800c1580.angle() as f64, 16.0);
    obj800c1580.set_unk_6a(0);
    if !(reduced > -0.1f32 as f64 && reduced < 0.1f32 as f64) {
        let vtable = obj800c1580.unk_6c() as usize;
        platform::call2(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_STATE_MGR_CHANGE_STATE) as usize,
            this + 0x6C,
            0x8035_8E50,
        );
        return;
    }

    let angle = obj800c1580.angle();
    let lateral = obj800c1580.lateral();
    let angle_step = (angle / 16.0f32) as i32;
    let lateral_step = (lateral / 16.0f32) as i32;
    let first = angle_step as f32 * 16.0f32 - 16.0f32;
    let second = lateral_step as f32 * 16.0f32;
    let kind = platform::guest_fn!(0x800C_17A0, fn(f64, f64) -> u32)(
        first as f64,
        second as f64,
    );

    if kind == 6 || kind == 4 {
        obj800c1580.set_unk_50(first);
        obj800c1580.set_unk_54(second);
        let name = if kind == 6 { 0x8035_8F50 } else { 0x8035_8F90 };
        let vtable = obj800c1580.unk_6c() as usize;
        platform::call2(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_STATE_MGR_CHANGE_STATE) as usize,
            this + 0x6C,
            name,
        );
    } else {
        let vtable = obj800c1580.unk_6c() as usize;
        platform::call2(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_STATE_MGR_CHANGE_STATE) as usize,
            this + 0x6C,
            0x8035_8E50,
        );
    }
}

/// Applies a sine/cosine offset to every eligible child node.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DAF40`.
/// - Address: `0x800DAF40`, extent `468` bytes, ending at the `bclr 20,0` at
///   `0x800DB114`; two zero words follow and the next routine starts at
///   `0x800DB120`.
/// - Table: slot `2` of each sibling vtable `0x80318E30`, `0x80318E48` and
///   `0x80318E60` (word sites `0x80318E38`/`0x80318E50`/`0x80318E68`).
/// - Observed: `stwu r1,-0x80`; the `+0x40` angle is scaled by `0x8042CC60`
///   and passed to sine `0x80237BD0` and cosine `0x80237C40`; the deltas are
///   `*(+0x1C)-*(+0x2C)` and `*(+0x20)-*(+0x30)`; the `+0x10` list is walked
///   through `+0x0C`; nodes without bit `4` in `+0x30` move `+0x8`'s `x`/`y`
///   by `*(+0x24)` times cosine/sine (through `0x80101AA0` for `x`) or by the
///   deltas when `+0x43 == 1`, and add the movement to `+0x4`'s
///   `+0x310`/`+0x314` when it is non-null; bit `0x40` of `this+0x3C` skips
///   `y`.
///
/// # Arguments
/// * `this` - parent object with the angle, list and movement fields (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every offset, call, angle conversion and store is literal; the
/// node/parent roles are inferred from the shared `+0x310`/`+0x314` deltas.
pub unsafe fn advance_child_nodes_800daf40(this: u32) {
    let obj800daf40 = Obj800daf40::at(this as usize);
    let angle = obj800daf40.angle() as f32;
    let unit = platform::read_f32(0x8042_CC60);
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(angle * unit);
    let cosine = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(angle * unit);
    let dx = platform::fsubs(
        obj800daf40.unk_1c() as f64,
        obj800daf40.unk_2c() as f64,
    );
    let dy = platform::fsubs(
        obj800daf40.unk_20() as f64,
        obj800daf40.unk_30() as f64,
    );
    let wave = platform::guest_fn!(0x8010_1AA0, fn(f32) -> f32);

    let mut child = obj800daf40.child_head();
    while child != 0 {
        let flags = Obj800daf40Child::at(child as usize).flags();
        if flags & 4 == 0 {
            let node = Obj800daf40Child::at(child as usize).unk_8();
            let node_view = Obj800daf40Node::at(node as usize);
            let old_x = node_view.unk_0();
            let old_y = node_view.unk_4();
            if obj800daf40.mode() != 1 {
                let amount = Obj800daf40Child::at(child as usize).unk_24();
                let offset_x = platform::fmuls(amount as f64, cosine as f64);
                let offset_y = platform::fmuls(amount as f64, sine as f64);
                if flags & 8 == 0 {
                    let value = platform::fadds(
                        obj800daf40.unk_1c() as f64,
                        offset_x as f64,
                    );
                    node_view.set_unk_0(wave(value));
                }
                if obj800daf40.unk_3c() & 0x40 == 0 {
                    let value = platform::fadds(
                        obj800daf40.unk_20() as f64,
                        offset_y as f64,
                    );
                    node_view.set_unk_4(platform::fsubs(
                            value as f64,
                            Obj800daf40Child::at(child as usize).unk_28() as f64,
                        ));
                }
            } else {
                if flags & 8 == 0 {
                    node_view.set_unk_0(platform::fadds(old_x as f64, dx as f64));
                }
                if obj800daf40.unk_3c() & 0x40 == 0 {
                    node_view.set_unk_4(platform::fadds(old_y as f64, dy as f64));
                }
            }
            let extra = Obj800daf40Child::at(child as usize).unk_4();
            let extra_view = Obj800daf40Extra::at(extra as usize);
            if extra != 0 {
                extra_view.set_accum_x(platform::fadds(
                        extra_view.accum_x() as f64,
                        platform::fsubs(
                            node_view.unk_0() as f64,
                            old_x as f64,
                        ) as f64,
                    ));
                extra_view.set_accum_y(platform::fadds(
                        extra_view.accum_y() as f64,
                        platform::fsubs(
                            node_view.unk_4() as f64,
                            old_y as f64,
                        ) as f64,
                    ));
            }
        }
        child = Obj800daf40Child::at(child as usize).next();
    }
}

/// Moves the children of an orientation object by rotation or by a fixed delta.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800DB9D0`.
/// - Address: `0x800DB9D0`, extent `540` bytes, ending at the `bclr 20,0` at
///   `0x800DBBEC`; the next word `0x800DBBF0` is an empty `bclr` leaf.
/// - Table: slot `2` of vtable `0x80318E10` (method array `0x80318E18`);
///   installed by `construct_ride_node_800db6f0`, per `src/engine/display.rs`.
/// - Observed: `stwu r1,-0x50`; when `+0x43 != 1` the angle
///   `s16(+0x40)-s16(+0x70)` and `*(+0x1C)`/`*(+0x20)` feed `0x800B3000`,
///   whose two floats are added to `+0x54`/`+0x58` (the second minus
///   `child+0x28`) and stored at `node+0x0`/`node+0x4`; when `+0x43 == 1`
///   `node+0x0`/`node+0x4` move by `*(+0xAC)-*(+0xB8)` and
///   `*(+0xB0)-*(+0xBC)`; both paths walk `+0x10` through `+0x0C`, skip nodes
///   with bit `4` in `+0x30`, honour bit `0x40` of `this+0x3C` for `y`, and
///   add the movement to `child+0x4`'s `+0x310`/`+0x314` when non-null.
///
/// # Arguments
/// * `this` - orientation/list object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, angle, call and store is literal; the rotation's
/// pair semantics come from `0x800B3000` (two-float output).
pub unsafe fn rotate_or_shift_children_800db9d0(this: u32) {
    let obj800db9d0 = Obj800db9d0::at(this as usize);
    if obj800db9d0.unk_43() != 1 {
        let angle = (obj800db9d0.unk_40() as i16)
            .wrapping_sub(obj800db9d0.unk_70() as i16);
        let rotate = platform::guest_fn!(0x800B_3000, fn(u32, u32, f32, f32));
        let mut child = obj800db9d0.unk_10();
        while child != 0 {
            if platform::call1(0x800D_9900, child) == this
                && Obj800daf40Child::at(child as usize).flags() & 4 == 0
            {
                let node = Obj800daf40Child::at(child as usize).unk_8();
                let old_x = Obj800db9d0Node::at(node as usize).unk_0();
                let old_y = Obj800db9d0Node::at(node as usize).unk_4();
                let rotated = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
                rotate(
                    rotated.as_mut_ptr() as u32,
                    angle as i32 as u32,
                    Obj800daf40Child::at(child as usize).unk_1c(),
                    Obj800daf40Child::at(child as usize).unk_20(),
                );
                let new_x = platform::fadds(
                    platform::read_f32(rotated.elem_ptr(0) as usize) as f64,
                    obj800db9d0.unk_54() as f64,
                );
                Obj800db9d0Node::at(node as usize).set_unk_0(new_x);
                if obj800db9d0.unk_3c() & 0x40 == 0 {
                    let new_y = platform::fsubs(
                        platform::fadds(
                            platform::read_f32(rotated.elem_ptr(1) as usize) as f64,
                            obj800db9d0.unk_58() as f64,
                        ) as f64,
                        Obj800daf40Child::at(child as usize).unk_28() as f64,
                    );
                    Obj800db9d0Node::at(node as usize).set_unk_4(new_y);
                }
                let extra = Obj800daf40Child::at(child as usize).unk_4();
                if extra != 0 {
                    Obj800daf40Extra::at(extra as usize).set_accum_x(platform::fadds(
                            Obj800daf40Extra::at(extra as usize).accum_x() as f64,
                            platform::fsubs(
                                Obj800db9d0Node::at(node as usize).unk_0() as f64,
                                old_x as f64,
                            ) as f64,
                        ));
                    Obj800daf40Extra::at(extra as usize).set_accum_y(platform::fadds(
                            Obj800daf40Extra::at(extra as usize).accum_y() as f64,
                            platform::fsubs(
                                Obj800db9d0Node::at(node as usize).unk_4() as f64,
                                old_y as f64,
                            ) as f64,
                        ));
                }
            }
            child = Obj800daf40Child::at(child as usize).next();
        }
        return;
    }

    let target = obj800db9d0.unk_4();
    let target_view = Obj800db9d0Target::at(target as usize);
    let dx = platform::fsubs(
        target_view.unk_ac() as f64,
        target_view.unk_b8() as f64,
    );
    let dy = platform::fsubs(
        target_view.unk_b0() as f64,
        target_view.unk_bc() as f64,
    );
    let mut child = obj800db9d0.unk_10();
    while child != 0 {
        if platform::call1(0x800D_9900, child) == this
            && Obj800daf40Child::at(child as usize).flags() & 4 == 0
        {
            let node = Obj800daf40Child::at(child as usize).unk_8();
            let old_x = Obj800db9d0Node::at(node as usize).unk_0();
            let old_y = Obj800db9d0Node::at(node as usize).unk_4();
            Obj800db9d0Node::at(node as usize).set_unk_0(platform::fadds(old_x as f64, dx as f64));
            if obj800db9d0.unk_3c() & 0x40 == 0 {
                Obj800db9d0Node::at(node as usize).set_unk_4(platform::fadds(old_y as f64, dy as f64));
            }
            let extra = Obj800daf40Child::at(child as usize).unk_4();
            if extra != 0 {
                Obj800daf40Extra::at(extra as usize).set_accum_x(platform::fadds(
                        Obj800daf40Extra::at(extra as usize).accum_x() as f64,
                        platform::fsubs(
                            Obj800db9d0Node::at(node as usize).unk_0() as f64,
                            old_x as f64,
                        ) as f64,
                    ));
                Obj800daf40Extra::at(extra as usize).set_accum_y(platform::fadds(
                        Obj800daf40Extra::at(extra as usize).accum_y() as f64,
                        platform::fsubs(
                            Obj800db9d0Node::at(node as usize).unk_4() as f64,
                            old_y as f64,
                        ) as f64,
                    ));
            }
        }
        child = Obj800daf40Child::at(child as usize).next();
    }
}

/// Builds the two side offsets of a ribbon from three scaled angles.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800DB800`, extent 460 bytes, ending at the `bclr 20,0` at
///   `0x800DB9C8`; the next word `0x800DB9CC` is zero.
/// - Table: none known - `deferred3/g02.tsv` lists no run-base or slot.
/// - Observed: `stwu r1,-0x40`; saves `this+0x54/+0x58` at `+0x2C/+0x30`;
///   `angle0 = i16[this+0x40]` scaled by `1/256` (`0x8042CC60`) drives sine
///   `0x80237BD0` and cosine `0x80237C40`, and the body rebuilds
///   `+0x54/+0x58` from `this+0x4C/+0x50`, `this+0x5C/+0x60` and the
///   `+0xAC/+0xB0` fields of the `+0x4` record. `angle1 = angle0 - [this+0x68]`
///   drives the next sine/cosine pair and stores `+0x54/+0x58 +
///   this+0x64*(cos,sin)` at `+0x14/+0x18`; `angle2 = (angle1 +
///   [this+0x6C]) & 0xFFFF` drives the third pair and stores the same form at
///   `+0x1C/+0x20`. It then calls the `+0x00` vtable slot `+0x10` with `this`
///   and clears `+0x10` and byte `+0x46`.
///
/// # Arguments
/// * `this` - ribbon object with the angles, side scale and vtable (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live and its vtable must expose a callable `+0x10` slot.
///
/// # Confidence
/// medium-high - every angle, offset, float operation, store and virtual slot
/// is literal; the three angle fields are inferred to be a centre pair plus
/// two side offsets from their use.
pub unsafe fn update_arc_segment_endpoints_800db800(this: u32) {
    let base = this as usize;
    let base_view = Obj800db800::at(base);
    let config = base_view.unk_4() as usize;
    let config_view = Obj800db2f0Config::at(config);
    let unit = platform::read_f32(0x8042_CC60);
    let sin_of = crate::platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let cos_of = crate::platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);

    let center_x = base_view.unk_54();
    let center_y = base_view.unk_58();
    base_view.set_unk_2c(center_x);
    base_view.set_unk_30(center_y);

    let angle0 = platform::fmuls(
        base_view.angle() as f32 as f64,
        unit as f64,
    );
    let sine0 = sin_of(angle0);
    let cosine0 = cos_of(angle0);

    let c4c = base_view.unk_4c();
    let c50 = base_view.unk_50();
    let c54 = base_view.unk_54();
    let c58 = base_view.unk_58();
    let c5c = base_view.unk_5c();
    let c60 = base_view.unk_60();
    let c64 = base_view.unk_64();

    let rotated_x = platform::fsubs(
        platform::fmuls(c5c as f64, cosine0 as f64) as f64,
        platform::fmuls(c60 as f64, sine0 as f64) as f64,
    );
    let rotated_y = platform::fadds(
        platform::fmuls(c5c as f64, sine0 as f64) as f64,
        platform::fmuls(c60 as f64, cosine0 as f64) as f64,
    );
    let side_x = platform::fadds(c4c as f64, rotated_x as f64);
    let side_y = platform::fadds(c50 as f64, rotated_y as f64);
    let center_x = platform::fadds(
        config_view.unk_ac() as f64,
        side_x as f64,
    );
    let center_y = platform::fadds(
        config_view.unk_b0() as f64,
        side_y as f64,
    );
    base_view.set_unk_54(center_x);
    base_view.set_unk_58(center_y);

    let angle1_raw = (base_view.angle() as i16 as i32)
        .wrapping_sub(base_view.unk_68() as i32)
        as i16;
    let angle1 = platform::fmuls(angle1_raw as u16 as f32 as f64, unit as f64);
    let sine1 = sin_of(angle1);
    let cosine1 = cos_of(angle1);
    let left_x = platform::fadds(
        center_x as f64,
        platform::fmuls(c64 as f64, cosine1 as f64) as f64,
    );
    let left_y = platform::fadds(
        center_y as f64,
        platform::fmuls(c64 as f64, sine1 as f64) as f64,
    );
    base_view.set_unk_14(left_x);
    base_view.set_unk_18(left_y);

    let angle2 = (angle1_raw as u16)
        .wrapping_add(base_view.unk_6c() as u16) as i16;
    let angle2 = platform::fmuls(angle2 as u16 as f32 as f64, unit as f64);
    let sine2 = sin_of(angle2);
    let cosine2 = cos_of(angle2);
    let right_x = platform::fadds(
        center_x as f64,
        platform::fmuls(c64 as f64, cosine2 as f64) as f64,
    );
    let right_y = platform::fadds(
        center_y as f64,
        platform::fmuls(c64 as f64, sine2 as f64) as f64,
    );
    base_view.set_unk_1c(right_x);
    base_view.set_unk_20(right_y);

    let vtable = base_view.unk_0() as usize;
    let slot = platform::read_u32(vtable + 0x10) as usize;
    platform::call1(slot, this);
    base_view.set_unk_10(0);
    base_view.set_unk_46(0);
}

/// Accumulates a 4.0-scaled normal along the `+0x24` node chain.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row.
/// - Address: `0x800E98F0`, extent 392 bytes, ending at the `bclr 20,0` at
///   `0x800E9A74`; the preceding word is zero.
/// - Table: none known - `deferred3/g02.tsv` lists no run-base or slot.
/// - Observed: `stwu r1,-0x70`; `r28 = this`; the `+0x28` record supplies
///   `(x,y,z) = (f32[+0x61C]-f32[+0x628], f32[+0x620]-f32[+0x62C],
///   f32[+0x654]-f32[+0x654])`; `0x80170980(&vector)` normalises it and the
///   body scales it by `4.0` (`r2-0x62C8`). The first node is `[this+0x24]`,
///   the count is the signed sum `[this+0x1C]+[this+0x20]`, and `+0x54` is
///   the next-node link. Each node gets `prev` at `+0x34/+0x38/+0x3C`,
///   `prev+step` at `+0x40/+0x44/+0x48`, then `0x800EA7D0(node)` rebuilds
///   `+0x10..+0x18`/`+0x28..+0x2C`; `prev` advances to the new triple.
///
/// # Arguments
/// * `this` - trail owner with the `+0x1C/+0x20` count, `+0x24` head and
///   `+0x28` record (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The `+0x28` record and the `+0x54` node chain must be readable; each node
/// must expose the `+0x34..+0x48` fields.
///
/// # Confidence
/// medium-high - the vector, scale, count, node stride and call are literal;
/// the trail role is inferred from the accumulating `prev+step` stores.
pub unsafe fn lay_out_nodes_800e98f0(this: u32) {
    let base = this as usize;
    let base_view = Obj800e98f0::at(base);
    let config = base_view.config() as usize;
    let config_view = Obj800e98f0Config::at(config);
    let mut normal = platform::GuestLocal::at_frame(
        0x38,
        [
            platform::fsubs(
                config_view.unk_61c() as f64,
                config_view.unk_628() as f64,
            ),
            platform::fsubs(
                config_view.unk_620() as f64,
                config_view.unk_62c() as f64,
            ),
            platform::fsubs(
                config_view.unk_654() as f64,
                config_view.unk_654() as f64,
            ),
        ],
    );
    platform::call1(0x8017_0980, normal.as_ptr() as u32);
    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x62C8);
    let step_x = platform::fmuls(normal[0] as f64, scale as f64);
    let step_y = platform::fmuls(normal[1] as f64, scale as f64);
    let step_z = platform::fmuls(normal[2] as f64, scale as f64);

    let mut prev_x = config_view.unk_628();
    let mut prev_y = config_view.unk_62c();
    let mut prev_z = config_view.unk_654();
    let end = (base_view.count_a() as i32).wrapping_add(base_view.count_b() as i32);
    if end <= 0 {
        return;
    }
    let mut node = base_view.node_head();
    let mut index = 0i32;
    while index < end {
        Obj800e98f0Node::at(node as usize).set_unk_34(prev_x);
        let next_x = platform::fadds(prev_x as f64, step_x as f64);
        Obj800e98f0Node::at(node as usize).set_unk_38(prev_y);
        let next_y = platform::fadds(prev_y as f64, step_y as f64);
        Obj800e98f0Node::at(node as usize).set_unk_3c(prev_z);
        let next_z = platform::fadds(prev_z as f64, step_z as f64);
        Obj800e98f0Node::at(node as usize).set_unk_40(next_x);
        Obj800e98f0Node::at(node as usize).set_unk_44(next_y);
        Obj800e98f0Node::at(node as usize).set_unk_48(next_z);
        platform::call2(0x800E_A7D0, node, base_view.config());
        prev_x = next_x;
        prev_y = next_y;
        prev_z = next_z;
        node = Obj800e98f0Node::at(node as usize).next();
        index += 1;
    }
}

// ===========================================================================
// Lane P119 - deferred3/g01 starts in `0x800C1xxx..0x800CBxxx`
// ===========================================================================
//
// Slice `work/phase15/deferred3/g01.tsv` re-derives fifteen large/oblique
// bodyless starts that every earlier lane deferred. Only the free starts are
// staged here; the ones already written by the residual sweep and the ones
// too oblique to settle are listed in `work/phase15/lane-P119.md`.

/// Steers the object's `+0x60` angle toward a target edge, walking a linked
/// `+0x6C` child while the current coordinate stays at or below the target.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C12F0`.
/// - Address: `0x800C12F0`, extent 512 bytes, ending at the `bclr 20,0` at
///   `0x800C14EC`; the next routine begins at `0x800C14F0`.
/// - Table: none - `deferred3` in `work/phase15/deferred3/g01.tsv`; the
///   preceding word is zero.
/// - Observed: `stwu r1,-0xA0`; saves `f31 = f32[this+0x60]`, `f27 = f1`,
///   `f28 = f2`; two `0x800C12B0(&pair, this)` calls copy
///   `(+0x40, +0x44)`; `x = pair1[0]`, `y = pair2[1]`; when
///   `|f27 - x| < 0.01` (`0x8042C848`) it returns `y`; otherwise
///   `0x800C1510(this, f1)` stores `+/-|f2|` at `+0x60`, and while
///   `f29 <= f27` it calls child vtable slot `+0x28` on the embedded object
///   at `+0x6C`, slot `+0x10` of the returned object with
///   `0x80361C50`, `0x800C1230(this)`, decrements a `0x4000` guard, and
///   re-reads the pair; finally `0x800C1510(this, f31)` restores the angle
///   and the last `y` is returned.
///
/// # Arguments
/// * `this` - object with the `+0x40`/`+0x44` pair, `+0x60` angle, `+0x68`
///   direction byte and embedded controller at `+0x6C` (`r3`).
/// * `target` - coordinate to compare against (`f1`).
/// * `step` - magnitude moved by `0x800C1510` (`f2`); its absolute value is
///   used.
///
/// # Returns
/// The object's `+0x44` value after the walk.
///
/// # Side effects
/// The `+0x60` angle and up to `0x4000` child-slot calls.
///
/// # Confidence
/// medium - calls, stores and loop guards are literal; the controller roles
/// are inferred from the slot offsets and the `+0x40`/`+0x44` pair.
pub unsafe fn advance_line_until_x_800c12f0(this: u32, target: f32, step: f32) -> f32 {
    let obj800c12f0 = Obj800c12f0::at(this as usize);
    let restore = obj800c12f0.restore_value();
    let magnitude = step.abs();

    let mut first = platform::GuestLocal::at_frame_unwritten(0x30, [0.0f32; 2]);
    platform::call2(0x800C_12B0, first.as_mut_ptr() as u32, this);
    let x = first[0];

    let mut second = platform::GuestLocal::at_frame_unwritten(0x28, [0.0f32; 2]);
    platform::call2(0x800C_12B0, second.as_mut_ptr() as u32, this);
    let mut y = second[1];

    if (target - x).abs() < 0.01 {
        return y;
    }

    let set_angle = platform::guest_fn!(0x800C_1510usize, fn(u32, f32) -> u32);
    let advance = platform::guest_fn!(0x800C_1230usize, fn(u32) -> u32);
    let signed_step = if target > x { magnitude } else { -magnitude };
    let _ = set_angle(this, signed_step);

    let offset = if target > x { 0x20 } else { 0x10 };
    let mut first = platform::GuestLocal::at_frame_unwritten(offset, [0.0f32; 2]);
    let mut second = platform::GuestLocal::at_frame_unwritten(offset - 8, [0.0f32; 2]);
    let mut current_x = x;
    let mut guard = 0x4000u32;
    loop {
        if !(current_x <= target) {
            break;
        }
        let child = p119_vcall0(this.wrapping_add(0x6C), 0x28);
        if p119_vcall1(child, 0x10, 0x8035_8E50) != 0 {
            break;
        }
        let _ = advance(this);
        guard = guard.wrapping_sub(1);
        if guard == 0 {
            break;
        }
        platform::call2(0x800C_12B0, first.as_mut_ptr() as u32, this);
        current_x = first[0];
        platform::call2(0x800C_12B0, second.as_mut_ptr() as u32, this);
        y = second[1];
    }
    let _ = set_angle(this, restore);
    y
}

/// Builds and submits the ten-vertex strip around `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CB230`.
/// - Address: `0x800CB230`, extent 504 bytes, ending at the `bclr 20,0` at
///   `0x800CB424`; two zero words follow.
/// - Table: none - `deferred3` in `work/phase15/deferred3/g01.tsv`; the
///   preceding word is zero.
/// - Observed: `stwu r1,-0xE0`; constructs ten 12-byte vertices on the stack
///   with `0x802DC9A0(array, 0x80015E30, 0x8001FBF0, 12, 10)`; the
///   `0x4330`/`xoris` conversion gives `10.0`, and `360.0` (`0x8042C94C`)
///   divided by it is the `36.0` angle step; for each of the ten lanes,
///   `0x8015F140(this+0x3C+4*i, f1=[this+0x14+4*i], 0.05, 2.0, 0.2)` is
///   clamped by `0x800CB430` against
///   `0.5 * ([this+0x64] + [this+0x68])` and stored back at
///   `+0x14+4*i`; then ten vertices are filled with
///   `x = [this+8] + amp*cos(0.7111111*angle)`,
///   `y = [this+0xC] + amp*sin(0.7111111*angle)`,
///   `z = [this+0x10]`, where `amp = [this+0x3C+4*i]` and `angle` starts at
///   `0.0` and steps by `36.0`; each goes through
///   `0x800E2D00([this+4], i, &vertex)`; finally `0x800E2C70([this+4])` and
///   `0x802DCA98(array, 0x8001FBF0, 12, 10)` release the array.
///
/// # Arguments
/// * `this` - record with the amplitude lanes at `+0x14`, the strip header at
///   `+4`, the base `+0xC`/`+0x10` and the two clamps at `+0x64`/`+0x68`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ten `0x800E2D00` submissions, the two array helpers, and the per-lane
/// amplitude stores.
///
/// # Confidence
/// medium - calls, offsets, constants and loop bounds are literal; the
/// vertex-strip meaning is inferred from the `0x800E2D00` shape.
pub unsafe fn update_ring_strip_800cb230(this: u32) {
    let obj800cb230 = Obj800cb230::at(this as usize);
    let mut vertices = platform::GuestLocal::new([0u32; 30]);
    platform::call5(
        0x802D_C9A0,
        vertices.as_mut_ptr() as u32,
        0x8001_5E30,
        0x8000_FBF0,
        12,
        10,
    );

    let step = 360.0f32 / 10.0;
    let clamp = platform::guest_fn!(0x8015_F140usize, fn(u32, f32, f32, f32, f32) -> f32);
    let blend = platform::guest_fn!(0x800C_B430usize, fn(f32, f32) -> f32);
    let mut index = 0u32;
    while index < 10 {
        let result = clamp(
            this.wrapping_add(0x3C).wrapping_add(index.wrapping_mul(4)),
            platform::read_f32((this + 0x14 + index * 4) as usize),
            0.05,
            2.0,
            0.2,
        );
        if result.abs() <= platform::read_f32(0x8042_C970) {
            let current = obj800cb230.unk_64();
            let other = obj800cb230.unk_68();
            let value = platform::read_f32((this + 0x3C + index * 4) as usize);
            let target = 0.5 * (current + other);
            let next = if value > target {
                blend(current, target)
            } else {
                blend(target, other)
            };
            platform::write_f32((this + 0x14 + index * 4) as usize, next);
        }
        index += 1;
    }

    let scale = platform::read_f32(0x8042_C954);
    let cosf = platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32);
    let sinf = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    let mut angle = 0.0f32;
    index = 0;
    while index < 10 {
        let cos = cosf(scale * angle);
        let sin = sinf(scale * angle);
        angle += step;
        let amplitude = platform::read_f32((this + 0x3C + index * 4) as usize);
        let entry = (vertices.as_mut_ptr() as usize) + index as usize * 12;
        let entry_view = Obj800cb230Entry::at(entry);
        entry_view.set_unk_0(obj800cb230.center_x() + amplitude * cos);
        entry_view.set_unk_4(obj800cb230.center_y() + amplitude * sin);
        entry_view.set_unk_8(obj800cb230.center_z());
        platform::call3(
            0x800E_2D00,
            obj800cb230.unk_4(),
            index,
            entry as u32,
        );
        index += 1;
    }
    platform::call1(0x800E_2C70, obj800cb230.unk_4());
    platform::call4(
        0x802D_CA98,
        vertices.as_mut_ptr() as u32,
        0x8000_FBF0,
        12,
        10,
    );
}

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object`.
///
/// # Safety
/// `object` must be a live C++ object whose first word is a vtable.
unsafe fn p119_vcall0(object: u32, slot: u32) -> u32 {
    let vtable = platform::read_u32(object as usize);
    let method = platform::read_u32((vtable + slot) as usize);
    platform::call1(method as usize, object)
}

/// Calls virtual slot `slot` of `object`'s vtable with `r3 = object` and
/// `r4 = arg`.
///
/// # Safety
/// `object` must be a live C++ object whose first word is a vtable.
unsafe fn p119_vcall1(object: u32, slot: u32, arg: u32) -> u32 {
    let vtable = platform::read_u32(object as usize);
    let method = platform::read_u32((vtable + slot) as usize);
    platform::call2(method as usize, object, arg)
}
// ===========================================================================
// Lane P121 (deferred3 slice `work/phase15/deferred3/g03.tsv`) - three starts
// earlier lanes deferred: `0x800FA350` and `0x800FF320` in this range.
// ===========================================================================
//
// Both were still live after the 2026-12-04 refresh (`g03.tsv`, no pointer
// words). The extent of each is a recursive-descent measurement on
// `work/dol/main.elf`; the word before each start is a branch or zero, and
// each body ends on `bclr 20,0` before the next start.

// ---------------------------------------------------------------------------
// 0x800FA350 - two-row eligibility scan folding a state value
// ---------------------------------------------------------------------------

/// Scans the two rows of the table keyed by `table & 0xFF`, merges the
/// eligibility result with `0x800FA5E0`, and returns the folded state.
///
/// The gather at `0x800F9370` fills a 0x48-byte local from `arg4`; the two
/// row counts come from `0x800FA630`, the next index in each row from
/// `0x800FA6C0` (whose argument is advanced by one after every step), and the
/// per-entry record from `0x800F56B0` + id from `0x800F9530`. `0x800FA8C0`
/// and `0x800FA9C0` select the state update for ids accepted by
/// `0x80080CE3A0`'s manager, and each accepted entry sets the "seen" flag.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FA350`.
/// - Address: `0x800FA350`, extent 644 bytes, ending at the `bclr 20,0` at
///   `0x800FA5D4`; the word at `0x800FA34C` is `b 0x800FA350`, the next start
///   is `0x800FA5E0`.
/// - Table: none - no data word names it (`pointers=0` in `deferred3/g03.tsv`).
/// - Observed: `stwu r1,-0x50`; `r28 = r3 & 0xFF`; `0x800F9370(r28,r4,&r1+8)`;
///   `r27 = 0x800E0380([r13-0x5640],-1)`; `arg4 <= 0` returns
///   `0x800FA5E0(0,2)`. Otherwise two rows (`0x800FA630` count) walk
///   `0x800FA6C0` indices; a zero index resolves through `0x800F56B0`/
///   `0x800F9530` and a `38` id folds `2`, otherwise an eligible entry runs
///   `0x800FA8C0`/`0x800FA9C0` and `0x800CE3A0(r27,r28,id)`; row 0 picks
///   states `1`/`3` from kind/tests `0x800FB150`/`0x800FB1F0`, row 1 from
///   `0x800FB240`/`0x800FB1A0`; every eligible entry sets `r25 = 1`; when no
///   entry was eligible and no row had a positive count, `2` is folded.
///
/// # Arguments
/// * `table` - low byte indexes the gather (`r3`; only `& 0xFF` is used).
/// * `arg4` - gate/count argument forwarded to `0x800F9370` (`r4`).
/// * `arg5` - record table walked by `0x800F56B0` (`r5`).
///
/// # Returns
/// The folded state (`r3`), always one of `0..=3`.
///
/// # Safety
/// The record table, the `r13-0x5640` manager word and every reached
/// `0x800F56B0` record must be live; the helpers must be callable.
///
/// # Confidence
/// medium - every branch, offset, counter and call is literal; the roles of
/// `0x800FA8C0`/`0x800FA9C0` and the two predicate helpers are inferred from
/// how their results feed the state fold.
pub unsafe fn calc_map_point_route_open_status_800fa350(table: u32, arg4: u32, arg5: u32) -> u32 {
    let index = table & 0xFF;
    let mut local = platform::GuestLocal::at_frame_unwritten(0x08, [0u8; 0x48]);
    let local_ptr = local.as_mut_ptr() as u32;
    platform::call3(0x800F_9370, index, arg4, local_ptr);
    let manager = platform::call2(
        0x800E_0380,
        read_u32(crate::boot::entry::SDA1_BASE - 0x5640),
        0xFFFF_FFFF,
    );

    let mut state = 0u32;
    if arg4 == 0 || (arg4 as i32) < 0 {
        return platform::call2(0x800F_A5E0, 0, 2);
    }

    let mut seen = false;
    let mut any_count = false;
    let mut row = 0u32;
    while row < 2 {
        let count = platform::call3(0x800F_A630, local_ptr, row, arg5);
        if (count as i32) > 0 {
            any_count = true;
        }
        let mut step = 0u32;
        let mut next = 0u32;
        while (step as i32) < count as i32 {
            next = platform::call4(0x800F_A6C0, local_ptr, row, next, arg5);
            let mut eligible = false;
            if next == 0 {
                let record = platform::call2(0x800F_56B0, arg5, next);
                let id = platform::call1(0x800F_9530, record);
                if id == 38 {
                    state = platform::call2(0x800F_A5E0, state, 2);
                } else {
                    eligible = true;
                }
            } else if (next as i32) > 0 {
                eligible = true;
            }

            if eligible {
                let record = platform::call2(0x800F_56B0, arg5, next);
                let id = platform::call1(0x800F_9530, record);
                let gate = platform::call2(0x800F_A8C0, index, id);
                let selector = platform::call3(0x800F_A9C0, index, id, next);
                platform::call3(0x800C_E3A0, manager, index, id);
                if gate.wrapping_sub(1) <= 3 {
                    if row == 0 {
                        if selector == 2 && platform::call2(0x800F_B150, table, id) == 0 {
                            state = platform::call2(0x800F_A5E0, state, 1);
                        } else if selector == 4 {
                            state = platform::call2(0x800F_A5E0, state, 1);
                        } else if platform::call2(0x800F_B1F0, table, id) != 0
                            || platform::call2(0x800F_B150, table, id) != 0
                        {
                            state = platform::call2(0x800F_A5E0, state, 3);
                        }
                    } else if row == 1 {
                        if selector == 3 {
                            state = platform::call2(0x800F_A5E0, state, 1);
                        } else if platform::call2(0x800F_B240, table, id) != 0
                            || platform::call2(0x800F_B1A0, table, id) != 0
                        {
                            state = platform::call2(0x800F_A5E0, state, 3);
                        }
                    }
                    seen = true;
                }
            }
            next = next.wrapping_add(1);
            step = step.wrapping_add(1);
        }
        row += 1;
    }

    if !seen && !any_count {
        state = platform::call2(0x800F_A5E0, state, 2);
    }
    state
}
// ---------------------------------------------------------------------------
// 0x800FF320 - apply a mode-selected transform to the `*r5` matrix
// ---------------------------------------------------------------------------

/// Copies the matrix at `*matrix_ptr` to the frame, applies the transform
/// selected by `mode` (`15`, `17`, `18..=23`), and stores it back.
///
/// Mode `15` derives a `+0x3F4`/`+0x3F8` clamp and a `3 * +0x3F8`
/// translation, builds the translation with `0x801C0BD0`, concatenates it
/// through `0x801C0540`, and publishes the result with `0x801C0500`. Mode `17`
/// optionally runs `0x800FF6A0(this+4,17,matrix)`, then concatenates a
/// `0x801C0C60` scale. Modes `18..=23` call `0x800FF6A0` when `+0x208 == 1`,
/// otherwise `0x800FF6B0` selects either the identity writer `0x801C04D0` or
/// the copied matrix.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FF320`.
/// - Address: `0x800FF320`, extent 616 bytes, ending at the `bclr 20,0` at
///   `0x800FF588`; the preceding word `0x800FF31C` is zero and the next start
///   is `0x800FF590`.
/// - Table: none - no data word names it (`pointers=0` in `deferred3/g03.tsv`).
/// - Observed: `stwu r1,-0xE0`; `0x8023B300(r6)` runs after
///   `[[this+4]+0x208] != 0`; `mode-18 <= 5` selects `18..=23`, `15` and `17`
///   are tested directly, all other modes return. Mode `15` reads
///   `+0x3F4`/`+0x3F8`, the `+0x164 & 0x20` flag, `extsh`-clamps two
///   `-5000.0 * speed` results, stores `3 * +0x3F8` at `r1+0x20`, and passes
///   the three halfwords at `r1+8/0xC/0x10` to `0x8016EF50`. The common
///   sequence is `0x801C0500(*matrix_ptr, r1+0x90)`, optional
///   `0x800FF6A0`, `0x801C0BD0`/`0x801C0C60` + `0x801C0540`, then
///   `0x801C0500(r1+0x90, *matrix_ptr)`; `0x801C04D0` writes the identity.
///
/// # Arguments
/// * `this` - object whose `+4` record owns the `+0x164`/`+0x208`/`+0x294`
///   fields (`r3`).
/// * `mode` - transform selector (`r4`).
/// * `matrix_ptr` - pointer to the matrix word (`r5`).
/// * `node` - node/index forwarded to `0x8023B300` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `matrix_ptr` and `*matrix_ptr` must be live; the `0x801C....`
/// matrix helpers and `0x800FF6A0`/`0x800FF6B0` must be callable.
///
/// # Confidence
/// medium - every gate, offset, float operation and call is literal; the
/// matrix/translation roles are inferred from the `0x801C0BD0`/`0x801C0C60`/
/// `0x801C0540` call shapes.
pub unsafe fn adjust_yoshi_joint_matrix_800ff320(this: u32, mode: u32, matrix_ptr: u32, node: u32) {
    let obj800ff320 = Obj800ff320::at(this as usize);
    let record = obj800ff320.record();
    if Obj800ff230Holder::at(record as usize).unk_208() == 0 {
        return;
    }
    platform::call2(0x8023_B300, node, mode);

    if mode.wrapping_sub(18) <= 5 {
        let record = obj800ff320.record();
        if Obj800ff230Holder::at(record as usize).unk_294() != 1 {
            return;
        }
        let matrix = platform::GuestLocal::at_frame_unwritten(0x90, [0u32; 12]);
        let matrix_at = matrix.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, read_u32(matrix_ptr as usize), matrix_at);
        let record = obj800ff320.record();
        if Obj800ff230Holder::at(record as usize).unk_208() == 1 {
            platform::call3(0x800F_F6A0, record, mode, matrix_at);
        } else {
            let changed = platform::call2(0x800F_F6B0, record, mode);
            if changed == 0 {
                platform::call1(0x801C_04D0, read_u32(matrix_ptr as usize));
            } else {
                platform::call2(0x801C_0500, changed, read_u32(matrix_ptr as usize));
            }
        }
        return;
    }

    if mode == 15 {
        let record = obj800ff320.record();
        let first_speed = Obj800ff230Holder::at(record as usize).first_speed();
        let mut value = 0i32;
        if first_speed > 0.0 && Obj800ff230Holder::at(record as usize).flags() & 0x20 == 0 {
            value = (-5000.0f32 * first_speed) as i32;
        }
        let mut translation = [0.0f32; 3];
        let second_speed = Obj800ff230Holder::at(record as usize).second_speed();
        if second_speed > 0.0 {
            let second = (-5000.0f32 * second_speed) as i32;
            if (value as i16 as i32) > (second as i16 as i32) {
                value = second;
            }
            translation[0] = 3.0f32 * second_speed;
        }

        let matrix = platform::GuestLocal::at_frame_unwritten(0x90, [0u32; 12]);
        let matrix_at = matrix.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, read_u32(matrix_ptr as usize), matrix_at);

        let halfwords = platform::GuestLocal::at_frame_unwritten(0x08, [0u8; 12]);
        let half_at = halfwords.as_mut_ptr() as u32;
        platform::write_u16(half_at as usize, value as u16);
        platform::write_u16(half_at as usize + 4, 0);
        platform::write_u16(half_at as usize + 8, 0);
        platform::call4(0x8016_EF50, matrix_at, half_at + 8, half_at + 4, half_at);

        let transform = platform::GuestLocal::at_frame_unwritten(0x60, [0u32; 12]);
        let transform_at = transform.as_mut_ptr() as u32;
        crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(
            transform_at,
            translation[0],
            translation[1],
            translation[2],
        );
        platform::call3(0x801C_0540, matrix_at, transform_at, matrix_at);
        platform::call2(0x801C_0500, matrix_at, read_u32(matrix_ptr as usize));
        return;
    }

    if mode == 17 {
        let matrix = platform::GuestLocal::at_frame_unwritten(0x90, [0u32; 12]);
        let matrix_at = matrix.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, read_u32(matrix_ptr as usize), matrix_at);
        let record = obj800ff320.record();
        if Obj800ff230Holder::at(record as usize).unk_208() == 1 {
            platform::call3(0x800F_F6A0, record, mode, matrix_at);
        }
        let record = obj800ff320.record();
        if Obj800ff230Holder::at(record as usize).unk_294() == 1 {
            return;
        }
        let scale = platform::GuestLocal::at_frame_unwritten(0x30, [0u32; 12]);
        let scale_at = scale.as_mut_ptr() as u32;
        crate::platform::guest_fn!(0x801C_0C60usize, fn(u32, f32, f32, f32))(
            scale_at, 0.0, 0.0, 0.0,
        );
        platform::call3(0x801C_0540, matrix_at, scale_at, matrix_at);
        platform::call2(0x801C_0500, matrix_at, read_u32(matrix_ptr as usize));
        let record = obj800ff320.record();
        platform::call3(0x800F_F6A0, record, 0x17, matrix_at);
    }
}

/// Builds a four-vertex quad from `this+0x20..0x24`, transforms it by the
/// rotation/translation at `this+0x10..0x1E` plus the offset at
/// `this+0x04..0x0C`, submits it to `0x800CB080`, and updates `this+0x28`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CCEB0`.
/// - Address: `0x800CCEB0`, extent `424` bytes, ending at `bclr 20,0` at
///   `0x800CD054`.
/// - Table: data-ref site `0x8031783C`, role unknown.
/// - Observed: scales `this+0x20` by `324.8` and `this+0x24` by `252.0` into
///   four quad vertices at `r1+0x60` (`f31 = 0.5 * height`); builds a matrix at
///   `r1+0x90` via `0x8016EE30` (`-lha[this+0x1E]`) and `0x8016EF50`
///   (`0, lha[this+0x1C], 0`), concatenates translation `this+0x10..0x18` via
///   `0x801C0BD0`/`0x801C0540`, subtracts `f31` from each vertex Y, transforms
///   all four vertices via `0x801C1160`, adds `this+0x04..0x0C`, calls
///   `0x800CB080(this->0x30, verts)` and `0x800CB5B0(this->0x28)`, returns `1`.
///
/// # Arguments
/// * `this` - object pointer (`r3`) holding offset, translation, rotation,
///   dimensions, and target pointers at `+0x28`/`+0x30`.
///
/// # Returns
/// Always `1`.
///
/// # Safety
/// `this` must be readable and `0x8016EE30`/`0x8016EF50`/`0x801C0BD0`/
/// `0x801C0540`/`0x801C1160`/`0x800CB080`/`0x800CB5B0` must be callable.
///
/// # Confidence
/// medium - every constant, stack buffer, loop step, and call is literal;
/// semantic field names are inferred from the quad/matrix operations.
pub unsafe fn update_quad_transform_800cceb0(this: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj800cceb0::at(base);
    let width_raw = base_view.unk_20();
    let height_raw = base_view.unk_24();
    let quad_w = 324.8f32 * width_raw;
    let quad_h = 252.0f32 * height_raw;
    let half_h = 0.5f32 * quad_h;

    let verts = platform::GuestLocal::at_frame_unwritten(0x60, [0.0f32; 12]);
    let verts_at = verts.as_mut_ptr() as u32;
    let verts_at_view = Obj800cceb0VertsAt::at(verts_at as usize);
    verts_at_view.set_unk_0(0.0);
    verts_at_view.set_unk_4(0.0);
    verts_at_view.set_unk_8(0.0);
    verts_at_view.set_unk_c(0.0);
    verts_at_view.set_unk_10(quad_h);
    verts_at_view.set_unk_14(0.0);
    verts_at_view.set_unk_18(quad_w);
    verts_at_view.set_unk_1c(quad_h);
    verts_at_view.set_unk_20(0.0);
    verts_at_view.set_unk_24(quad_w);
    verts_at_view.set_unk_28(0.0);
    verts_at_view.set_unk_2c(0.0);

    let angle_z = platform::GuestLocal::at_frame_unwritten(0x14, 0u16);
    let angle_z_at = angle_z.as_mut_ptr() as u32;
    let neg_z = (base_view.angle_z() as i16 as i32).wrapping_neg() as u16;
    write_u16(angle_z_at as usize, neg_z);

    let mtx = platform::GuestLocal::at_frame_unwritten(0x90, [0u32; 12]);
    let mtx_at = mtx.as_mut_ptr() as u32;
    platform::call2(0x8016_EE30, mtx_at, angle_z_at);

    let rx = platform::GuestLocal::at_frame_unwritten(0x10, 0u16);
    let rx_at = rx.as_mut_ptr() as u32;
    let ry = platform::GuestLocal::at_frame_unwritten(0x0C, 0u16);
    let ry_at = ry.as_mut_ptr() as u32;
    let rz = platform::GuestLocal::at_frame_unwritten(0x08, 0u16);
    let rz_at = rz.as_mut_ptr() as u32;
    write_u16(rz_at as usize, 0);
    write_u16(ry_at as usize, base_view.angle_y());
    write_u16(rx_at as usize, 0);
    platform::call4(0x8016_EF50, mtx_at, rx_at, ry_at, rz_at);

    let trans = platform::GuestLocal::at_frame_unwritten(0x30, [0u32; 12]);
    let trans_at = trans.as_mut_ptr() as u32;
    crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(
        trans_at,
        base_view.unk_10(),
        base_view.unk_14(),
        base_view.unk_18(),
    );
    platform::call3(0x801C_0540, mtx_at, trans_at, mtx_at);

    let mut i = 0u32;
    while i < 4 {
        let v = verts_at.wrapping_add(i.wrapping_mul(12));
        let v_view = Obj800cceb0V::at(v as usize);
        let y = v_view.unk_4() - half_h;
        v_view.set_unk_4(y);
        platform::call3(0x801C_1160, mtx_at, v, v);
        v_view.set_unk_0(v_view.unk_0() + base_view.unk_4());
        v_view.set_unk_4(v_view.unk_4() + base_view.unk_8());
        v_view.set_unk_8(v_view.unk_8() + base_view.unk_c());
        i = i.wrapping_add(1);
    }

    platform::call2(0x800C_B080, base_view.unk_30(), verts_at);
    platform::call1(0x800C_B5B0, base_view.unk_28());
    1
}

/// Tests `this` against a rotated segment/collider `other` by stepping along
/// its length in 8-unit increments, projecting into local space via
/// `0x800B3000`, and linking `this` into `other->0x10` on hit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D16F0`.
/// - Address: `0x800D16F0`, extent `752` bytes, ending at `bclr 20,0` at
///   `0x800D19DC`.
/// - Table: data-ref site `0x802F11F8`, role unknown.
/// - Observed: checks `(this+0x2B & other+0x22) != 0`; calls `other` vtable
///   slot `+0x0C` for a 16-bit angle, evaluates `0x80237BD0`/`0x80237C40` on
///   `(u16 as f32) * 0.00390625`, steps `dist` from `4.0` to `other->0x14 - 4.0`
///   by `8.0`, checks `|owner->0xAC - px| <= 4.0` and `|y_top - py| <= 4.0` or
///   `|owner->0xB0 - py| <= 4.0`; on proximity calls `0x800B3000` with
///   `-extsh(angle)`, stores `out.y - owner->0xD4` at `this+0x1C`, checks bounds
///   `[lo, other->0x14 - 2.0 * owner->0xD4]` (`lo = 0.0` if `other+0x23 & 1`
///   else `-owner->0xD4`), prepends `this` to the singly-linked list at
///   `other+0x10` (next at `+0x08`) if absent, and returns `1` (else `0`).
///
/// # Arguments
/// * `this` - collider/sensor object (`r3`) owning `this->0x04`.
/// * `other` - target object (`r4`) with vtable slot `+0x0C` and linked list at `+0x10`.
///
/// # Returns
/// `1` if `this` overlapped `other`, otherwise `0`.
///
/// # Safety
/// `this`, `this->0x04`, `other`, and its vtable `+0x0C` slot must be live;
/// `0x80237BD0`, `0x80237C40`, and `0x800B3000` must be callable.
///
/// # Confidence
/// medium - every branch, float comparison, linked-list walk, and call is
/// literal; GQR3 paired-single load is transcribed as `u16 as f32`.
pub unsafe fn link_sensor_to_rotated_line_800d16f0(this: u32, other: u32) -> u32 {
    let base = this as usize;
    let base_view = Obj800d16f0::at(base);
    let other_base = other as usize;
    let other_base_view = Obj800d16f0Other::at(other_base);
    if (base_view.unk_2b() & other_base_view.unk_22()) == 0 {
        return 0;
    }

    let vtbl = other_base_view.unk_0();
    let slot = read_u32((vtbl + 0x0C) as usize);
    let angle_raw = platform::call1(slot as usize, other);

    let angle_fidx = 0.00390625f32 * ((angle_raw as u16) as f32);
    let sin_v = crate::platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32)(angle_fidx);
    let cos_v = crate::platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32)(angle_fidx);

    let owner = base_view.owner() as usize;
    let owner_view = Obj800d16f0Owner::at(owner);
    let neg_angle = (angle_raw as i16 as i32).wrapping_neg();
    let mut dist = 4.0f32;
    let radius_y = owner_view.radius_y();
    let radius_x = owner_view.radius_x();
    let owner_y = owner_view.unk_b0();
    let owner_x = owner_view.unk_ac();
    let limit = other_base_view.unk_14() - 4.0f32;
    let owner_top = owner_y + (2.0f32 * radius_y);

    let out_vec = platform::GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
    let out_vec_at = out_vec.as_mut_ptr() as u32;

    while dist <= limit {
        let px = other_base_view.pos_x() - (dist * sin_v);
        let py = (dist * cos_v) + other_base_view.pos_y();

        if (owner_x - px).abs() <= 4.0f32
            && ((owner_top - py).abs() <= 4.0f32 || (owner_y - py).abs() <= 4.0f32)
        {
            let owner2 = base_view.owner() as usize;
            let owner2_view = Obj800d16f0Owner::at(owner2);
            let dx = (radius_x + owner2_view.unk_ac())
                - other_base_view.pos_x();
            let dy = (radius_y + owner2_view.unk_b0())
                - other_base_view.pos_y();
            crate::platform::guest_fn!(0x800B_3000usize, fn(u32, u32, f32, f32))(
                out_vec_at,
                (neg_angle as i16 as i32) as u32,
                dx,
                dy,
            );

            let local_y = platform::read_f32((out_vec_at + 4) as usize) - radius_y;
            base_view.set_unk_1c(local_y);

            let hi = other_base_view.unk_14() - (2.0f32 * radius_y);
            let lo = if (other_base_view.unk_23() & 1) != 0 {
                0.0f32
            } else {
                -radius_y
            };
            let stored_y = base_view.unk_1c();
            if stored_y <= hi && stored_y >= lo {
                let head = other_base_view.list_head();
                let mut cur = head;
                let mut not_found = true;
                while cur != 0 {
                    if cur == this {
                        not_found = false;
                        break;
                    }
                    cur = Obj800d16f0::at(cur as usize).next();
                }
                if not_found {
                    base_view.set_next(head);
                    other_base_view.set_list_head(this);
                }
                return 1;
            }
        }
        dist += 8.0f32;
    }

    0
}

/// Initializes system/graphics/audio manager subobjects on `this`, allocates
/// heap-backed objects from `0x8042AE10`, configures display/GX buffers, and
/// sets up the global state at `0x80429B30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E4B60`.
/// - Address: `0x800E4B60`, extent `580` bytes, ending at `bclr 20,0` at
///   `0x800E4DA0`.
/// - Table: data-ref site `0x8031B104`, role unknown.
/// - Observed: calls `0x801CAD30`, `0x801DB840`, `this` vtable slot `+0x30`;
///   reads heap `0x8042AE10` (`r13-0x4870`), calls `0x802BC560(this->0x38, heap)`
///   and `0x8016EB50(this->0x18)`; allocates/initializes `this+0x44` (12B),
///   `this+0x48` (16B) plus two 20B children via `0x802BC1A0`/`0x802BC270`,
///   and `this+0x4C` (192B, RGBA `(0,0,0,255)` at `+0x14..+0x17`, `0x802BB9A0`);
///   queries `0x802C78F0(&info)` and configures `0x802D2610`/`0x802D0AE0`/
///   `0x802D1B50`/`0x802BA630`; allocates `this+0x28` (76B via `0x801B4B30`/
///   `0x802BA480`); calls `0x802B7AC0`, stores `0x801DFB20() + 232` to
///   `0x80429B30` (`r13-0x5B50`), calls `0x802BD310`,
///   `0x802D7410(64, 100, 1, heap, 1)`, `0x802D74B0(0x802F300C)`,
///   `0x802356F0(63)`, and `0x802B9170(this->0x18)`.
///
/// # Arguments
/// * `this` - system/manager object (`r3`) receiving allocated subobjects at
///   `+0x28`, `+0x44`, `+0x48`, and `+0x4C`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, its vtable `+0x30` slot, globals `0x8042AE10`/`0x80429B30`, and all
/// called engine/SDK routines must be live.
///
/// # Confidence
/// medium - every allocation size, alignment, field store, stack buffer, and
/// call is literal; subobject roles are inferred from allocation patterns.
pub unsafe fn initialize_egg_system_800e4b60(this: u32) {
    let base = this as usize;
    let base_view = Obj800e4b60::at(base);
    platform::call0(0x801C_AD30);
    platform::call0(0x801D_B840);

    let vtbl = base_view.unk_0();
    platform::call1(read_u32((vtbl + 0x30) as usize) as usize, this);

    let heap = read_u32(0x8042_AE10);
    platform::call2(0x802B_C560, base_view.unk_38(), heap);
    platform::call1(0x8016_EB50, base_view.unk_18());

    let obj1 = platform::call3(0x802B_9240, 12, heap, 4);
    let obj1_view = Obj800e4b60Obj1::at(obj1 as usize);
    if obj1 != 0 {
        obj1_view.set_unk_0(0);
        obj1_view.set_unk_4(0);
        obj1_view.set_unk_8(0);
        platform::call3(0x802B_BDD0, obj1, base_view.unk_3c(), 0);
    }
    base_view.set_unk_44(obj1);

    let obj2 = platform::call3(0x802B_9240, 16, heap, 4);
    let obj2_view = Obj800e4b60Obj2::at(obj2 as usize);
    if obj2 != 0 {
        obj2_view.set_unk_0(0);
        obj2_view.set_unk_4(0);
        obj2_view.set_unk_8(0);
        obj2_view.set_unk_c(0);
        obj2_view.set_unk_d(0);
    }
    base_view.set_unk_48(obj2);

    let mut i = 0u32;
    while i < 2 {
        let mut item = platform::call3(0x802B_9240, 20, heap, 4);
        if item != 0 {
            item = platform::call2(0x802B_C1A0, item, base_view.unk_1c());
        }
        platform::call2(0x802B_C270, base_view.unk_48(), item);
        i = i.wrapping_add(1);
    }

    let mut obj3 = platform::call3(0x802B_9240, 192, heap, 4);
    if obj3 != 0 {
        obj3 = platform::call2(0x802B_B580, obj3, 1);
    }
    base_view.set_unk_4c(obj3);
    Obj800e4b60Obj3::at(obj3 as usize).set_unk_14(0);
    Obj800e4b60Obj3::at(obj3 as usize).set_unk_15(0);
    Obj800e4b60Obj3::at(obj3 as usize).set_unk_16(0);
    Obj800e4b60Obj3::at(obj3 as usize).set_unk_17(0xFF);
    platform::call1(0x802B_B9A0, base_view.unk_4c());

    let info = platform::GuestLocal::at_frame_unwritten(0x18, [0u8; 44]);
    let info_at = info.as_mut_ptr() as u32;
    let info_at_view = Obj800e4b60InfoAt::at(info_at as usize);
    platform::call1(0x802C_78F0, info_at);

    let h_18 = info_at_view.unk_0();
    let h_1a = info_at_view.unk_2();
    let w_1c = info_at_view.unk_4();
    let w_20 = info_at_view.unk_8();
    let h_2c = info_at_view.unk_14();
    let h_2e = info_at_view.unk_16();

    let buf08 = platform::GuestLocal::at_frame_unwritten(0x08, 0u32);
    let buf08_at = buf08.as_mut_ptr() as u32;
    let buf10 = platform::GuestLocal::at_frame_unwritten(0x10, [0u16; 2]);
    let buf10_at = buf10.as_mut_ptr() as u32;
    let buf14 = platform::GuestLocal::at_frame_unwritten(0x14, [0u16; 2]);
    let buf14_at = buf14.as_mut_ptr() as u32;

    write_u16(buf14_at as usize, h_2c);
    write_u16((buf14_at + 2) as usize, h_2e);
    write_u16(buf10_at as usize, h_1a);
    write_u16((buf10_at + 2) as usize, h_1a);
    write_u32(buf08_at as usize, w_1c);

    platform::call4(0x802D_2610, h_18 as u32, h_1a as u32, buf08_at, w_20);
    platform::call3(0x802D_0AE0, buf14_at, buf10_at, 0);
    platform::call0(0x802D_1B50);
    platform::call0(0x802B_A630);

    let mut obj4 = platform::call3(0x802B_9240, 76, heap, 4);
    if obj4 != 0 {
        let arg = platform::guest_fn!(0x801B_4B30, fn() -> u32)();
        obj4 = platform::call3(0x802B_A480, obj4, arg, 4);
    }
    base_view.set_unk_28(obj4);

    platform::call0(0x802B_7AC0);
    let global_base = platform::guest_fn!(0x801D_FB20, fn() -> u32)();
    write_u32(0x8042_9B30, global_base.wrapping_add(232));
    platform::call0(0x802B_D310);
    platform::call5(0x802D_7410, 64, 100, 1, heap, 1);
    platform::call1(0x802D_74B0, 0x802F_300C);
    platform::call1(0x8023_56F0, 63);
    platform::call1(0x802B_9170, base_view.unk_18());
}

/// Integrates a linked chain of rope/tail segments starting from `this->0x24`
/// with damping (`-0.5`), gravity (`-2.5`), floor/Z clamping, tail blending
/// toward the target point, and 4-unit segment length normalization.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9540`.
/// - Address: `0x800E9540`, extent `932` bytes, ending at `bclr 20,0` at
///   `0x800E98E0`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: reads anchor `(owner+0x628..0x630)` and target
///   `(owner+0x61C, owner+0x620, owner+0x654)` from `owner = this->0x28`; calls
///   `0x800E9060(this)` for a blend ratio, computes
///   `blend_count = (this->0x1C as f32 * ratio) as i32` and
///   `blend_step = 1.0 / blend_count as f32`; loops `total = this->0x1C + this->0x20`
///   times over `node = this->0x24` (next at `node+0x54`), updating
///   `next = node.p1 + (-0.5) * (cur - node.p0) - (0, 2.5, 0)`, clamping
///   `next.y >= target.y` and `next.z >= target.z`, lerping toward `target` for
///   `i >= this->0x1C - blend_count`, normalizing `next - cur` via `0x801C14C0`
///   to length `4.0`, storing `cur`/`end` into `node+0x34..0x48`, and calling
///   `0x800EA7D0(node, this->0x28)`.
///
/// # Arguments
/// * `this` - chain controller object (`r3`) with segment count at `+0x1C`,
///   extra count at `+0x20`, head node at `+0x24`, and owner at `+0x28`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `this->0x28`, and the linked list of `total` nodes at `this->0x24`
/// must be live; `0x800E9060`, `0x801C14C0`, and `0x800EA7D0` must be callable.
///
/// # Confidence
/// medium - every float operation, clamp, blend condition, and call is literal;
/// chain/segment field names are inferred from the vector recurrence.
pub unsafe fn update_chain_chomp_chain_800e9540(this: u32) {
    let base = this as usize;
    let base_view = Obj800e98f0::at(base);
    let owner = base_view.config() as usize;
    let owner_view = Obj800e98f0Config::at(owner);
    let mut cur_x = owner_view.unk_628();
    let mut cur_y = owner_view.unk_62c();
    let mut cur_z = owner_view.unk_630();
    let target_x = owner_view.unk_61c();
    let target_y = owner_view.unk_620();
    let target_z = owner_view.unk_654();

    let ratio = crate::platform::guest_fn!(0x800E_9060usize, fn(u32) -> f32)(this);
    let count = base_view.count_a() as i32;
    let extra = base_view.count_b() as i32;
    let total = count.wrapping_add(extra);

    let blend_count = ((count as f32) * ratio) as i32;
    let blend_step = 1.0f32 / (blend_count as f32);
    let mut blend = 0.0f32;
    let mut node = base_view.node_head();

    if total <= 0 {
        return;
    }

    let vec_buf = platform::GuestLocal::at_frame_unwritten(0x5C, [0.0f32; 3]);
    let vec_at = vec_buf.as_mut_ptr() as u32;
    let vec_at_view = Obj800e9540::at(vec_at as usize);

    let mut i = 0i32;
    while i < total {
        let nb = node as usize;
        let nb_view = Obj800e98f0Node::at(nb);
        let p0_x = nb_view.unk_34();
        let p0_y = nb_view.unk_38();
        let p0_z = nb_view.unk_3c();
        let p1_x = nb_view.unk_40();
        let p1_y = nb_view.unk_44();
        let p1_z = nb_view.unk_48();

        let dx = cur_x - p0_x;
        let dy = cur_y - p0_y;
        let dz = cur_z - p0_z;

        let mut next_x = p1_x + (-0.5f32 * dx);
        let mut next_y = (p1_y + (-0.5f32 * dy)) - 2.5f32;
        let mut next_z = p1_z + (-0.5f32 * dz);

        if next_y < target_y {
            next_y = target_y;
        }
        if next_z < target_z {
            next_z = target_z;
        }

        let thresh = (base_view.count_a() as i32).wrapping_sub(blend_count);
        if i >= thresh {
            blend += blend_step;
            let inv = 1.0f32 - blend;
            next_x = (blend * target_x) + (inv * next_x);
            next_y = (blend * target_y) + (inv * next_y);
            next_z = (blend * target_z) + (inv * next_z);
        }

        vec_at_view.set_unk_0(next_x - cur_x);
        vec_at_view.set_unk_4(next_y - cur_y);
        vec_at_view.set_unk_8(next_z - cur_z);
        let mag = crate::platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(vec_at);
        let scale = 4.0f32 / mag;

        let sx = vec_at_view.unk_0() * scale;
        let sy = vec_at_view.unk_4() * scale;
        let sz = vec_at_view.unk_8() * scale;

        nb_view.set_unk_34(cur_x);
        nb_view.set_unk_38(cur_y);
        nb_view.set_unk_3c(cur_z);

        let end_x = cur_x + sx;
        let end_y = cur_y + sy;
        let end_z = cur_z + sz;

        nb_view.set_unk_40(end_x);
        nb_view.set_unk_44(end_y);
        nb_view.set_unk_48(end_z);

        platform::call2(0x800E_A7D0, node, base_view.config());

        cur_x = end_x;
        cur_y = end_y;
        cur_z = end_z;
        i = i.wrapping_add(1);
        node = nb_view.next();
    }
}

/// Integrates a linked chain of segments starting from `this->0x24` with
/// damping (`-0.75`) and 4-unit segment length normalization (without gravity
/// or tail blending).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E9A80`.
/// - Address: `0x800E9A80`, extent `616` bytes, ending at `bclr 20,0` at
///   `0x800E9CE4`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: reads anchor `(owner+0x628..0x630)` from `owner = this->0x28`
///   and `total = this->0x1C + this->0x20`; when `total > 0`, walks `node =
///   this->0x24` (`node+0x54`), computes `next = node.p1 + (-0.75) * (cur -
///   node.p0)`, normalizes `next - cur` via `0x801C14C0` to length `4.0`,
///   writes `cur`/`end` into `node+0x34..0x48`, and calls
///   `0x800EA7D0(node, this->0x28)`.
///
/// # Arguments
/// * `this` - chain controller object (`r3`) with counts at `+0x1C`/`+0x20`,
///   head node at `+0x24`, and owner at `+0x28`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `this->0x28`, and the linked list of `total` nodes at `this->0x24`
/// must be live; `0x801C14C0` and `0x800EA7D0` must be callable.
///
/// # Confidence
/// medium - every float operation, loop bound, store, and call is literal;
/// chain/segment field names are inferred from `update_chain_chomp_chain_800e9540`.
pub unsafe fn normalize_chain_segments_800e9a80(this: u32) {
    let base = this as usize;
    let base_view = Obj800e98f0::at(base);
    let owner = base_view.config() as usize;
    let owner_view = Obj800e98f0Config::at(owner);
    let count = base_view.count_a() as i32;
    let extra = base_view.count_b() as i32;
    let total = count.wrapping_add(extra);

    let mut cur_x = owner_view.unk_628();
    let mut cur_y = owner_view.unk_62c();
    let mut cur_z = owner_view.unk_630();
    let mut node = base_view.node_head();

    if total <= 0 {
        return;
    }

    let vec_buf = platform::GuestLocal::at_frame_unwritten(0x74, [0.0f32; 3]);
    let vec_at = vec_buf.as_mut_ptr() as u32;
    let vec_at_view = Obj800e9a80::at(vec_at as usize);

    let mut i = 0i32;
    while i < total {
        let nb = node as usize;
        let nb_view = Obj800e98f0Node::at(nb);
        let p0_x = nb_view.unk_34();
        let p0_y = nb_view.unk_38();
        let p0_z = nb_view.unk_3c();
        let p1_x = nb_view.unk_40();
        let p1_y = nb_view.unk_44();
        let p1_z = nb_view.unk_48();

        let dx = cur_x - p0_x;
        let dy = cur_y - p0_y;
        let dz = cur_z - p0_z;

        let next_x = p1_x + (-0.75f32 * dx);
        let next_y = p1_y + (-0.75f32 * dy);
        let next_z = p1_z + (-0.75f32 * dz);

        vec_at_view.set_unk_0(next_x - cur_x);
        vec_at_view.set_unk_4(next_y - cur_y);
        vec_at_view.set_unk_8(next_z - cur_z);
        let mag = crate::platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(vec_at);
        let scale = 4.0f32 / mag;

        let sx = vec_at_view.unk_0() * scale;
        let sy = vec_at_view.unk_4() * scale;
        let sz = vec_at_view.unk_8() * scale;

        nb_view.set_unk_34(cur_x);
        nb_view.set_unk_38(cur_y);
        nb_view.set_unk_3c(cur_z);

        let end_x = cur_x + sx;
        let end_y = cur_y + sy;
        let end_z = cur_z + sz;

        nb_view.set_unk_40(end_x);
        nb_view.set_unk_44(end_y);
        nb_view.set_unk_48(end_z);

        platform::call2(0x800E_A7D0, node, base_view.config());

        cur_x = end_x;
        cur_y = end_y;
        cur_z = end_z;
        i = i.wrapping_add(1);
        node = nb_view.next();
    }
}

/// Updates the primary model at `this+0x20` (unless the global state at
/// `0x8042A1C8` matches `(7, 0x17, 3)`) and, when `this+0x141` is `2` or `3`,
/// updates the secondary model at `this+0x60`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EAB20`.
/// - Address: `0x800EAB20`, extent `616` bytes, ending at `bclr 20,0` at
///   `0x800EAD84`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: copies `this+0x104..0x118` into local `pos`/`scale` and zeroes
///   `rot`; returns early if bytes `+0x120C..+0x120E` of `*(0x8042A1C8)` equal
///   `7, 0x17, 3`; otherwise calls `0x80064AF0(&pos, &rot, 1)`, builds a
///   transform matrix via `0x801C0BD0`/`0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`,
///   applies it to `this+0x20` (`0x8016A170`/`0x8016A150`/`0x8016A1A0`), calls
///   `0x800EAD90` three times (`(1,0)`, `(2,1)`, `(3,2)`), and invokes
///   `this+0x20` vtable slot `+0x14`. If `this+0x141` is `2` or `3`, repeats
///   with `this+0x11C..0x130` on `this+0x60`, calling `0x800EAE90` twice
///   (`(1,0)`, `(2,1)`) and `this+0x60` vtable slot `+0x14`.
///
/// # Arguments
/// * `this` - actor/model owner (`r3`) with submodels at `+0x20` and `+0x60`.
/// * `param` - forwarded fourth argument (`r4`) passed to `0x800EAD90` and
///   `0x800EAE90`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `*(0x8042A1C8)`, the submodel vtables at `this+0x20` and `this+0x60`,
/// and all called matrix/model helpers must be live.
///
/// # Confidence
/// medium - every guard, stack buffer, matrix helper, and virtual call is
/// literal; submodel roles are inferred from the `0x8016A1..` call sequence.
pub unsafe fn update_water_draw_models_800eab20(this: u32, param: u32) {
    let base = this as usize;
    let base_view = Obj800eab20::at(base);

    let pos = platform::GuestLocal::at_frame_unwritten(0x34, [0.0f32; 3]);
    let pos_at = pos.as_mut_ptr() as u32;
    let pos_at_view = Obj800eab20PosAt::at(pos_at as usize);
    let scale = platform::GuestLocal::at_frame_unwritten(0x28, [0.0f32; 3]);
    let scale_at = scale.as_mut_ptr() as u32;
    let scale_at_view = Obj800eab20ScaleAt::at(scale_at as usize);
    let rot = platform::GuestLocal::at_frame_unwritten(0x20, [0u16; 3]);
    let rot_at = rot.as_mut_ptr() as u32;
    let rot_at_view = Obj800eab20RotAt::at(rot_at as usize);

    pos_at_view.set_unk_0(base_view.unk_104());
    pos_at_view.set_unk_4(base_view.unk_108());
    pos_at_view.set_unk_8(base_view.unk_10c());
    scale_at_view.set_unk_0(base_view.unk_110());
    scale_at_view.set_unk_4(base_view.unk_114());
    scale_at_view.set_unk_8(base_view.unk_118());
    rot_at_view.set_unk_0(0);
    rot_at_view.set_unk_2(0);
    rot_at_view.set_unk_4(0);

    let mgr = read_u32(0x8042_A1C8) as usize;
    let mgr_view = Obj800d0100::at(mgr);
    if mgr_view.mode() == 7 && mgr_view.unk_120d() == 0x17 && mgr_view.index() == 3 {
        return;
    }

    let mtx = platform::GuestLocal::at_frame_unwritten(0x40, [0u32; 12]);
    let mtx_at = mtx.as_mut_ptr() as u32;

    platform::call3(0x8006_4AF0, pos_at, rot_at, 1);
    crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(
        mtx_at,
        pos_at_view.unk_0(),
        pos_at_view.unk_4(),
        pos_at_view.unk_8(),
    );

    let ry1 = platform::GuestLocal::at_frame_unwritten(0x1C, 0u16);
    let ry1_at = ry1.as_mut_ptr() as u32;
    write_u16(ry1_at as usize, rot_at_view.unk_2());
    platform::call2(0x8016_EDD0, mtx_at, ry1_at);

    let rx1 = platform::GuestLocal::at_frame_unwritten(0x18, 0u16);
    let rx1_at = rx1.as_mut_ptr() as u32;
    write_u16(rx1_at as usize, rot_at_view.unk_0());
    platform::call2(0x8016_ECB0, mtx_at, rx1_at);

    let rz1 = platform::GuestLocal::at_frame_unwritten(0x14, 0u16);
    let rz1_at = rz1.as_mut_ptr() as u32;
    write_u16(rz1_at as usize, rot_at_view.unk_4());
    platform::call2(0x8016_EEF0, mtx_at, rz1_at);

    let model1 = this.wrapping_add(0x20);
    platform::call2(0x8016_A170, model1, mtx_at);
    platform::call2(0x8016_A150, model1, scale_at);
    platform::call2(0x8016_A1A0, model1, 0);
    platform::call4(0x800E_AD90, this, 1, 0, param);
    platform::call4(0x800E_AD90, this, 2, 1, param);
    platform::call4(0x800E_AD90, this, 3, 2, param);

    let vtbl1 = read_u32(model1 as usize);
    platform::call1(read_u32((vtbl1 + 0x14) as usize) as usize, model1);

    let state = base_view.unk_141();
    if state.wrapping_sub(2) > 1 {
        return;
    }

    let px = base_view.unk_11c();
    let py = base_view.unk_120();
    let pz = base_view.unk_124();
    pos_at_view.set_unk_0(px);
    pos_at_view.set_unk_4(py);
    pos_at_view.set_unk_8(pz);
    scale_at_view.set_unk_0(base_view.unk_128());
    scale_at_view.set_unk_4(base_view.unk_12c());
    scale_at_view.set_unk_8(base_view.unk_130());
    rot_at_view.set_unk_0(0);
    rot_at_view.set_unk_2(0);
    rot_at_view.set_unk_4(0);

    crate::platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(mtx_at, px, py, pz);

    let ry2 = platform::GuestLocal::at_frame_unwritten(0x10, 0u16);
    let ry2_at = ry2.as_mut_ptr() as u32;
    write_u16(ry2_at as usize, rot_at_view.unk_2());
    platform::call2(0x8016_EDD0, mtx_at, ry2_at);

    let rx2 = platform::GuestLocal::at_frame_unwritten(0x0C, 0u16);
    let rx2_at = rx2.as_mut_ptr() as u32;
    write_u16(rx2_at as usize, rot_at_view.unk_0());
    platform::call2(0x8016_ECB0, mtx_at, rx2_at);

    let rz2 = platform::GuestLocal::at_frame_unwritten(0x08, 0u16);
    let rz2_at = rz2.as_mut_ptr() as u32;
    write_u16(rz2_at as usize, rot_at_view.unk_4());
    platform::call2(0x8016_EEF0, mtx_at, rz2_at);

    let model2 = this.wrapping_add(0x60);
    platform::call2(0x8016_A170, model2, mtx_at);
    platform::call2(0x8016_A150, model2, scale_at);
    platform::call2(0x8016_A1A0, model2, 0);
    platform::call4(0x800E_AE90, this, 1, 0, param);
    platform::call4(0x800E_AE90, this, 2, 1, param);

    let vtbl2 = read_u32(model2 as usize);
    platform::call1(read_u32((vtbl2 + 0x14) as usize) as usize, model2);
}

/// Scans the 3x3 16-unit tile neighbourhood around `this+0x40..0x44` and
/// dispatches each tile's collision type through the 33-entry jump table at
/// `0x803169A0`, stopping on the first hit.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C3170`.
/// - Address: `0x800C3170`, extent `2196` bytes, ending at `bclr 20,0` at
///   `0x800C3A00`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: truncates `this+0x40..0x4C` to integer floats (`v130`, `v138`),
///   computes base tile `(trunc(x/16)*16 - 16, trunc(y/16)*16 - 16)`, loops
///   `3x3` stepping by `16.0`, queries tile type via `0x800C17A0(tx, ty)`, and
///   switches on `0..=0x20` (`0x803169A0`) calling `0x800C2070..0x800C3050`
///   (case `4` falls through from `0x800C2160` to `0x800C21C0` on zero); returns
///   immediately when any collision check returns non-zero.
///
/// # Arguments
/// * `this` - collision query object (`r3`) holding position/previous position
///   floats at `+0x40..+0x4C`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be readable at `+0x40..+0x50` and all tile collision callees at
/// `0x800C17A0` and `0x800C2070..0x800C3050` must be live.
///
/// # Confidence
/// medium - every float truncation, loop step, jump-table arm, stack copy, and
/// fallthrough is literal; tile semantics are inferred from the 16-unit grid.
pub unsafe fn check_surrounding_line_units_800c3170(this: u32) {
    let base = this as usize;
    let base_view = Obj800c3170::at(base);

    let v138 = platform::GuestLocal::at_frame_unwritten(0x138, [0.0f32; 2]);
    let v138_at = v138.as_mut_ptr() as u32;
    let v138_at_view = Obj800c3170V138At::at(v138_at as usize);
    let v130 = platform::GuestLocal::at_frame_unwritten(0x130, [0.0f32; 2]);
    let v130_at = v130.as_mut_ptr() as u32;
    let v130_at_view = Obj800c3170V130At::at(v130_at as usize);
    let v118 = platform::GuestLocal::at_frame_unwritten(0x118, [0.0f32; 2]);
    let v118_at = v118.as_mut_ptr() as u32;
    let v118_at_view = Obj800c3170V118At::at(v118_at as usize);
    let v120 = platform::GuestLocal::at_frame_unwritten(0x120, [0.0f32; 2]);
    let v120_at = v120.as_mut_ptr() as u32;
    let v120_at_view = Obj800c3170V120At::at(v120_at as usize);
    // fctiwz returns the integer-indefinite value on NaN.
    let truncate = |value: f32| {
        if value.is_nan() {
            i32::MIN as f32
        } else {
            value as i32 as f32
        }
    };
    let x48 = truncate(base_view.unk_48());
    let x4c = truncate(base_view.unk_4c());
    v138_at_view.set_unk_0(x48);
    v138_at_view.set_unk_4(x4c);

    let x40 = truncate(base_view.unk_40());
    let x44 = truncate(base_view.unk_44());
    v130_at_view.set_unk_0(x40);
    v130_at_view.set_unk_4(x44);

    let fx = base_view.unk_40();
    let fy = base_view.unk_44();
    let ix = truncate(fx / 16.0);
    let iy = truncate(fy / 16.0);
    let base_x = platform::fsubs(platform::fmuls(16.0, ix as f64) as f64, 16.0);
    let base_y = platform::fsubs(platform::fmuls(16.0, iy as f64) as f64, 16.0);

    v118_at_view.set_unk_0(base_x);
    v118_at_view.set_unk_4(base_y);

    let query_tile = platform::guest_fn!(0x800C_17A0usize, fn(f32, f32) -> u32);

    let mut row = 0i32;
    while row < 3 {
        v118_at_view.set_unk_0(base_x);
        let mut col = 0i32;
        while col < 3 {
            let tx = v118_at_view.unk_0();
            let ty = v118_at_view.unk_4();
            let tile_type = query_tile(tx, ty);

            let hit = match tile_type {
                1 => platform::call4(0x800C_2070, this, v118_at, v138_at, v130_at) != 0,
                2 => platform::call4(0x800C_20F0, this, v118_at, v138_at, v130_at) != 0,
                4 => {
                    platform::call4(0x800C_2160, this, v118_at, v138_at, v130_at) != 0
                        || platform::call4(0x800C_21C0, this, v118_at, v138_at, v130_at) != 0
                }
                5 => platform::call4(0x800C_2220, this, v118_at, v138_at, v130_at) != 0,
                6 => platform::call4(0x800C_2280, this, v118_at, v138_at, v130_at) != 0,
                8 => platform::call4(0x800C_2360, this, v118_at, v138_at, v130_at) != 0,
                9 => platform::call4(0x800C_22E0, this, v118_at, v138_at, v130_at) != 0,
                10 => platform::call4(0x800C_2460, this, v118_at, v138_at, v130_at) != 0,
                11 => platform::call4(0x800C_23F0, this, v118_at, v138_at, v130_at) != 0,
                12 => platform::call4(0x800C_24F0, this, v118_at, v138_at, v130_at) != 0,
                13 => platform::call4(0x800C_2580, this, v118_at, v138_at, v130_at) != 0,
                14 => platform::call4(0x800C_2610, this, v118_at, v138_at, v130_at) != 0,
                15 => platform::call4(0x800C_2690, this, v118_at, v138_at, v130_at) != 0,
                16..=32 => {
                    let (target, shift_x, shift_y, slot): (usize, f32, f32, u32) = match tile_type {
                        16 => (0x800C_2700, 0.0, 0.0, 0x110),
                        17 => (0x800C_2930, 0.0, 0.0, 0xF0),
                        18 => (0x800C_27F0, 0.0, 0.0, 0x100),
                        19 => (0x800C_2B90, 0.0, 0.0, 0xD0),
                        20 => (0x800C_2A60, 0.0, 0.0, 0xE0),
                        21 => (0x800C_2DE0, 0.0, 0.0, 0x80),
                        22 => (0x800C_2DE0, -16.0, 0.0, 0x90),
                        23 => (0x800C_2CB0, 0.0, 0.0, 0xA0),
                        24 => (0x800C_2CB0, -16.0, 0.0, 0xB0),
                        25 => (0x800C_2DE0, 0.0, 16.0, 0x70),
                        26 => (0x800C_2CB0, -16.0, 16.0, 0xC0),
                        27 => (0x800C_2F20, 0.0, 0.0, 0x60),
                        28 => (0x800C_3050, -16.0, 0.0, 0x10),
                        29 => (0x800C_2F20, 0.0, 16.0, 0x50),
                        30 => (0x800C_2F20, -16.0, 16.0, 0x40),
                        31 => (0x800C_3050, 0.0, 16.0, 0x30),
                        32 => (0x800C_3050, -16.0, 16.0, 0x20),
                        _ => unreachable!(),
                    };
                    let pos_arg = if shift_x != 0.0 || shift_y != 0.0 {
                        let cx = v118_at_view.unk_0();
                        let cy = v118_at_view.unk_4();
                        let nx = if shift_x != 0.0 {
                            platform::fsubs(cx as f64, 16.0)
                        } else {
                            cx
                        };
                        let ny = if shift_y != 0.0 {
                            platform::fadds(cy as f64, 16.0)
                        } else {
                            cy
                        };
                        v120_at_view.set_unk_0(nx);
                        v120_at_view.set_unk_4(ny);
                        v120_at
                    } else {
                        v118_at
                    };
                    // Each case has its own pair of writable line endpoints.
                    let tmp5 = platform::GuestLocal::at_frame_unwritten(slot, [0.0f32; 2]);
                    let tmp6 = platform::GuestLocal::at_frame_unwritten(slot - 8, [0.0f32; 2]);
                    let tmp5_at = tmp5.as_mut_ptr() as u32;
                    let tmp6_at = tmp6.as_mut_ptr() as u32;
                    write_f32(tmp5_at as usize, v138_at_view.unk_0());
                    write_f32((tmp5_at + 4) as usize, v138_at_view.unk_4());
                    write_f32(tmp6_at as usize, v130_at_view.unk_0());
                    write_f32((tmp6_at + 4) as usize, v130_at_view.unk_4());
                    platform::call4(target, this, pos_arg, tmp5_at, tmp6_at) != 0
                }
                _ => false,
            };

            if hit {
                return;
            }

            let nx = platform::fadds(v118_at_view.unk_0() as f64, 16.0);
            v118_at_view.set_unk_0(nx);
            col += 1;
        }
        let ny = platform::fadds(v118_at_view.unk_4() as f64, 16.0);
        v118_at_view.set_unk_4(ny);
        row += 1;
    }
}

/// Initializes a fluid/surface wave renderer instance, loading its archive
/// models, material colours, quad strip vertices, 20 ripple slots, and optional
/// secondary surface model when `kind` is `1` or `2`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EBBE0`.
/// - Address: `0x800EBBE0`, extent `1988` bytes, ending at `bclr 20,0` at
///   `0x800EC3A0`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: stores `pos` (`r4`), `width * 0.125` (`f1`), `width_mod8`,
///   `mode` (`r5`), `kind` (`r6`), and stage-override flag at `+0xD30A` from
///   `*(0x8042A1C8)+0x120C..0x120E`; allocates heap via `0x800690C0`, loads
///   models via `0x800DF180`/`0x80239F20`/`0x8000B370`, extracts material
///   colours via `0x80239E30`/`0x8023B800`/`0x8023D300`, populates up to 1100
///   quads via `0x8000D0D0`, clears 20x200 ripple tables (`stride 0xA38`),
///   builds the world matrix via `0x801C0BD0`/`0x8016A170`, initializes the
///   secondary model (`+0xCEDC`) and 20 particle slots + 12 sub-models when
///   `kind` is `1` or `2`, and closes the heap via `0x800690E0`.
///
/// # Arguments
/// * `this` - surface renderer object (`r3`).
/// * `pos` - pointer (`r4`) to three `f32` position coordinates.
/// * `mode` - follow/anchor mode word (`r5`) stored at `this+0xD2E8`.
/// * `kind` - fluid kind byte (`r6`) stored at `this+0xD308`.
/// * `width` - surface span in world units (`f1`), divided by `8.0` for segment
///   count.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, `pos`, global managers at `0x8042A1C8`/`0x8042A038`/`0x80429DD0`,
/// `0x8031B590` tables, and all model/archive callees must be live.
///
/// # Confidence
/// medium - every offset, loop count, table lookup, and callee argument is
/// literal; fluid/ripple naming is inferred from the `0x8000B370`/`0x8000D0D0`
/// mesh strip calls.
pub unsafe fn create_wave_surface_draw_800ebbe0(this: u32, pos: u32, mode: u32, kind: u32, width: f32) {
    let pos_view = Obj800ebbe0Pos::at(pos as usize);
    let base = this as usize;
    let base_view = Obj800ebbe0::at(base);
    let mgr = read_u32(0x8042_A1C8) as usize;
    let mgr_view = Obj800d0100::at(mgr);
    let tbl = 0x8031_B590usize;
    let tbl_view = Obj800ebbe0Tbl::at(tbl);

    let mut variant = kind;
    let seg_f = platform::fmuls(width as f64, 0.125);
    let width_i = width as i32 as u32;

    base_view.set_kind(kind as u8);
    base_view.set_unk_d26c(pos_view.unk_0());
    base_view.set_unk_d270(pos_view.unk_4());
    base_view.set_unk_d274(pos_view.unk_8());
    base_view.set_unk_d284(seg_f);
    base_view.set_unk_d309((width_i & 7) as u8);
    base_view.set_mode(mode);
    base_view.set_gate(0);

    let b0 = mgr_view.mode();
    if (b0 == 7 && mgr_view.unk_120d() == 2)
        || (b0 == 7 && mgr_view.unk_120d() == 0x17 && mgr_view.index() == 3)
        || (b0 == 1 && mgr_view.unk_120d() == 0x17 && mgr_view.index() == 0)
    {
        variant = 3;
    }
    if b0 == 7 && mgr_view.unk_120d() == 2 {
        base_view.set_gate(1);
    }
    if mgr_view.mode() == 7
        && mgr_view.unk_120d() == 0x17
        && mgr_view.index() == 3
    {
        base_view.set_gate(2);
    }

    platform::call5(
        0x8006_90C0,
        this,
        0xFFFF_FFFF,
        read_u32(0x8037_7C48),
        0,
        32,
    );

    let var_off = ((variant & 0xFF) << 2) as usize;
    let res_mgr = read_u32(0x8042_A038);
    let r38 = platform::call3(
        0x800D_F180,
        res_mgr.wrapping_add(4),
        Obj800ebbe0Tbl::at(tbl).unk_50_by_1(var_off),
        Obj800ebbe0Tbl::at(tbl).unk_e0_by_1(var_off),
    );
    base_view.set_unk_38(r38);

    if base_view.kind().wrapping_sub(1) <= 1 {
        let res_mgr2 = read_u32(0x8042_A038);
        let r3c = platform::call3(
            0x800D_F180,
            res_mgr2.wrapping_add(4),
            Obj800ebbe0Tbl::at(tbl).unk_258_by_1(var_off),
            Obj800ebbe0Tbl::at(tbl).unk_288_by_1(var_off),
        );
        base_view.set_unk_3c(r3c);
    }

    let quad = platform::GuestLocal::at_frame_unwritten(0x58, [0.0f32; 12]);
    let quad_at = quad.as_mut_ptr() as u32;
    let quad_init: [f32; 12] = [
        0.0, 0.0, 0.0, 8.0, 0.0, 0.0, 8.0, -8.0, 0.0, 0.0, -8.0, 0.0,
    ];
    for (idx, val) in quad_init.iter().enumerate() {
        Obj800ebbe0QuadAt::at((quad_at as usize)).set_unk_0_by_4(idx, *val);
    }

    let sp28 = platform::GuestLocal::at_frame_unwritten(0x28, 0u32);
    let sp28_at = sp28.as_mut_ptr() as u32;
    let sp2c = platform::GuestLocal::at_frame_unwritten(0x2C, 0u32);
    let sp2c_at = sp2c.as_mut_ptr() as u32;
    let sp30 = platform::GuestLocal::at_frame_unwritten(0x30, 0u32);
    let sp30_at = sp30.as_mut_ptr() as u32;
    let sp34 = platform::GuestLocal::at_frame_unwritten(0x34, 0u32);
    let sp34_at = sp34.as_mut_ptr() as u32;
    let sp38 = platform::GuestLocal::at_frame_unwritten(0x38, 0u32);
    let sp38_at = sp38.as_mut_ptr() as u32;
    let sp3c = platform::GuestLocal::at_frame_unwritten(0x3C, 0u32);
    let sp3c_at = sp3c.as_mut_ptr() as u32;
    let sp14 = platform::GuestLocal::at_frame_unwritten(0x14, 0u32);
    let sp14_at = sp14.as_mut_ptr() as u32;
    let sp08 = platform::GuestLocal::at_frame_unwritten(0x08, 0u32);
    let sp08_at = sp08.as_mut_ptr() as u32;

    write_u32(
        sp28_at as usize,
        platform::call2(
            0x8023_9F20,
            this.wrapping_add(0x38),
            Obj800ebbe0Tbl::at(tbl).unk_1c0_by_1(var_off),
        ),
    );
    write_u32(
        sp2c_at as usize,
        platform::call2(
            0x8023_9F20,
            this.wrapping_add(0x38),
            Obj800ebbe0Tbl::at(tbl).unk_150_by_1(var_off),
        ),
    );
    platform::call7(
        0x8000_B370,
        this.wrapping_add(0x40),
        base_view.kind() as u32,
        sp2c_at,
        sp28_at,
        0xFFFF_FFFF,
        133,
        this,
    );

    write_u32(
        sp34_at as usize,
        platform::call2(
            0x8023_9E30,
            this.wrapping_add(0x38),
            Obj800ebbe0Tbl::at(tbl).unk_234_by_1(var_off),
        ),
    );
    let mat = platform::call2(0x8023_B800, sp34_at, 0);
    let mat_view = Obj800fd630::at(mat as usize);
    let mat_off = mat_view.unk_3c();
    let mat_ptr = if mat_off != 0 {
        mat.wrapping_add(mat_off)
    } else {
        0
    };
    write_u32(sp30_at as usize, mat_ptr.wrapping_add(0x20));

    platform::call3(0x8023_D300, sp30_at, 1, sp3c_at);
    write_u8((sp3c_at + 3) as usize, 255);
    base_view.set_unk_cec8(read_u32(sp3c_at as usize));

    platform::call3(0x8023_D300, sp30_at, 2, sp3c_at);
    write_u8((sp3c_at + 3) as usize, 255);
    base_view.set_unk_cecc(read_u32(sp3c_at as usize));

    if base_view.kind() == 0 {
        base_view.set_unk_cec8(Dat802f3058::at(0x802F_3058).unk_2bc());
        base_view.set_unk_cecc(Dat802f3058::at(0x802F_3058).unk_2c0());
    }

    let count = base_view.unk_d284() as i32;
    base_view.set_count(count as u32);
    if count > 1100 {
        base_view.set_count(1100);
    }
    base_view.set_unk_ced0(base_view.count());

    let mut i = 0i32;
    while i < base_view.count() as i32 {
        platform::call3(0x8000_D0D0, this.wrapping_add(0x40), quad_at, i as u32);
        for off in [0usize, 12, 24, 36] {
            let v = Obj800ebbe0QuadAt::at((quad_at as usize)).unk_0_by_1(off);
            Obj800ebbe0QuadAt::at((quad_at as usize)).set_unk_0_by_1(off, platform::fadds(v as f64, 8.0));
        }
        i += 1;
    }

    for slot in 0usize..20 {
        let sb = base + slot * 0xA38;
        let sb_view = Obj800ebbe0Slot::at(sb);
        sb_view.set_unk_dc70(0);
        sb_view.set_unk_dc74(0);
        sb_view.set_row_type(0);
        sb_view.set_unk_d94c(1.0);
        for k in 0usize..200 {
            Obj800ebbe0Slot::at(sb).set_unk_d30c_by_4(k, 0.0);
            Obj800ebbe0Slot::at(sb).set_unk_d62c_by_4(k, 1.0);
            Obj800ebbe0Slot::at(sb).set_unk_d950_by_4(k, 0);
            Obj800ebbe0Slot::at(sb).set_unk_dc78_by_1(k, 0);
        }
    }

    let x_pos = if base_view.mode() == 0 {
        let wm = read_u32(0x8042_9DD0) as usize;
        let wm_view = Obj800ebbe0Wm::at(wm);
        wm_view.unk_8fe64()
    } else {
        base_view.unk_d26c()
    };
    let y_pos = base_view.unk_d270();
    let z_pos = base_view.unk_d274();
    let trans_mtx = platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    trans_mtx(this.wrapping_add(0xD288), x_pos, y_pos, z_pos);
    platform::call2(
        0x8016_A170,
        this.wrapping_add(0x40),
        this.wrapping_add(0xD288),
    );

    if base_view.kind().wrapping_sub(1) <= 1 {
        write_u32(
            sp14_at as usize,
            platform::call2(0x8023_9F20, this.wrapping_add(0x3C), tbl_view.unk_368()),
        );
        platform::call5(
            0x8000_AEC0,
            this.wrapping_add(0xCEDC),
            sp14_at,
            0xFFFF_FFFF,
            133,
            this,
        );

        write_u32(
            sp34_at as usize,
            platform::call2(
                0x8023_9E30,
                this.wrapping_add(0x3C),
                Obj800ebbe0Tbl::at(tbl).unk_258_by_1(var_off),
            ),
        );
        let mat2 = platform::call2(0x8023_B800, sp34_at, 0);
        let mat2_view = Obj800fd630::at(mat2 as usize);
        let mat2_off = mat2_view.unk_3c();
        let mat2_ptr = if mat2_off != 0 {
            mat2.wrapping_add(mat2_off)
        } else {
            0
        };
        write_u32(sp30_at as usize, mat2_ptr.wrapping_add(0x20));

        platform::call3(0x8023_D300, sp30_at, 1, sp3c_at);
        write_u8((sp3c_at + 3) as usize, 255);
        platform::call3(0x8023_D300, sp30_at, 2, sp38_at);
        write_u8((sp38_at + 3) as usize, 255);

        trans_mtx(this.wrapping_add(0xD2B8), x_pos, 0.0, 0.0);
        platform::call2(
            0x8016_A170,
            this.wrapping_add(0xCEDC),
            this.wrapping_add(0xD2B8),
        );

        let rand_f = platform::guest_fn!(0x800B_2F10usize, fn(f32) -> f32);
        let c1 = read_u32(sp3c_at as usize);
        let c2 = read_u32(sp38_at as usize);
        for slot in 0usize..20 {
            Obj800ebbe0::at(base).set_unk_d064_by_c(slot, 0.0);
            Obj800ebbe0::at(base).set_unk_d068_by_c(slot, 0.0);
            Obj800ebbe0::at(base).set_unk_d06c_by_c(slot, 0.0);
            Obj800ebbe0::at(base).set_unk_d1a4_by_1(slot, 0);
            let r = rand_f(2.5);
            Obj800ebbe0::at(base).set_unk_d154_by_4(slot, platform::fadds(7.5, r as f64));
            Obj800ebbe0::at(base).set_unk_d1b8_by_1(slot, (slot % 12) as u8);
            Obj800ebbe0::at(base).set_unk_d1cc_by_4(slot, c1);
            Obj800ebbe0::at(base).set_unk_d21c_by_4(slot, c2);
        }

        for j in 0usize..12 {
            write_u32(
                sp08_at as usize,
                platform::call2(
                    0x8023_9F20,
                    this.wrapping_add(0x3C),
                    Obj800ebbe0Tbl::at(tbl).unk_368_by_4(j),
                ),
            );
            platform::call3(
                0x8000_B320,
                this.wrapping_add(0xCEDC),
                j as u32,
                sp08_at,
            );
        }
    }

    platform::call1(0x8006_90E0, this);
}

/// Steps the fluid/surface wave simulation, ripple propagation (20 slots),
/// quad-strip vertex heights, and optional player-damage / wave-height table
/// updates.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800ECAE0`.
/// - Address: `0x800ECAE0`, extent `4908` bytes, ending at `bclr 20,0` at
///   `0x800EDE08`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: returns early when `this+0xD30A == 0` and `this+0xD270` is below
///   camera bottom minus `16.0`; selects wave amplitudes/frequencies and scrolls
///   UVs (`+0xCED8`/`+0xCEDA`) by `this+0xD308` and stage IDs at
///   `*(0x8042A1C8)+0x120C..0x120E`; calls `0x800EC3B0` when unpaused and
///   `kind` is `1` or `2`; updates world matrix (`0x801C0BD0`/`0x801C0C60`/
///   `0x801C0540`/`0x8016A170`) and wave phases (`+0xD300`/`+0xD304`); steps 20
///   ripple slots via jump table `0x8031B99C`, `0x8015F140`, and `0x80237BD0`;
///   rebuilds `0..=count` strip quads via jump table `0x8031B928`, `0x8000D0D0`,
///   and `0x8000D0A0`; when `this+0xD30A` is `1` or `2`, tests all 4 players
///   (`0x8005F900`/`0x8004DB40`/vtable `+0x3F4`) and writes up to 80 visible
///   surface Y samples to `*(0x80429DD0)+0x8FECC`.
///
/// # Arguments
/// * `this` - surface renderer object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, global managers at `0x80429E00`/`0x8042A1C8`/`0x80429DD0`/
/// `0x80429CFA`, `0x802F3058` wave tables, and all called helpers must be live.
///
/// # Confidence
/// medium - every branch, jump-table arm, float operation, and loop bound is
/// literal; wave/ripple naming is inferred from the `0x80237BD0` sine calls and
/// `0x8000D0D0` mesh updates.
pub unsafe fn update_wave_surface_800ecae0(this: u32) {
    let base = this as usize;
    let base_view = Obj800ebbe0::at(base);
    let tbl = 0x802F_3058usize;
    let tbl_view = Obj800ecae0Tbl::at(tbl);

    let mode_flag = base_view.gate();
    let mut amp1 = tbl_view.unk_60();
    let mut amp2 = tbl_view.unk_68();
    let cam = read_u32(0x8042_9E00) as usize;
    let cam_view = Obj800ede10Base::at(cam);
    let mgr = read_u32(0x8042_A1C8) as usize;
    let mgr_view = Obj800d0100::at(mgr);

    let mut phase1_acc = 0u32;
    let mut phase2_acc = 0u32;
    let mut d_phase1 = -2000i32;
    let mut d_phase2 = 1900i32;
    let mut step1: i16 = 14000;
    let mut step2: i16 = 9000;
    let mut vis_count = 0i32;
    let mut vis_off = 0usize;

    if mode_flag == 0 {
        let cam_h = cam_view.bottom();
        let cam_top = cam_view.top();
        let limit = platform::fsubs(platform::fsubs(cam_top as f64, cam_h as f64) as f64, 16.0);
        if base_view.unk_d270() < limit {
            return;
        }
    }

    let kind = base_view.kind();
    let paused = read_u8(0x8042_9CFA) & 1;

    if kind == 1 {
        step1 = 18000;
        step2 = 10000;
        amp1 = tbl_view.unk_70();
        amp2 = tbl_view.unk_78();
        d_phase1 = -900;
        d_phase2 = 800;
        if mode_flag == 2 {
            amp1 = 2.0;
            amp2 = 2.0;
            step1 = 10000;
            step2 = 5000;
            d_phase1 = -900;
            d_phase2 = 1000;
        }
        if paused == 0 {
            let cur = base_view.unk_ced8() as i16;
            let mut next = if mode_flag == 0 {
                cur.wrapping_add(5)
            } else {
                cur.wrapping_add(2)
            };
            if next > 1024 {
                next = next.wrapping_sub(1024);
            }
            base_view.set_unk_ced8(next as u16);
        }
    } else if kind == 2 {
        d_phase1 = -1500;
        amp1 = tbl_view.unk_80();
        amp2 = tbl_view.unk_88();
        step1 = 13000;
        step2 = 9000;
        d_phase2 = 1400;
        if paused == 0 {
            let mut next = (base_view.unk_ced8() as i16).wrapping_add(7);
            if next > 1024 {
                next = next.wrapping_sub(1024);
            }
            base_view.set_unk_ced8(next as u16);
        }
    } else if kind == 4 {
        step1 = 19000;
        step2 = 4500;
        amp2 = 1.5;
        d_phase1 = 200;
        d_phase2 = -200;
        if paused == 0 {
            let mut next = (base_view.unk_ced8() as i16).wrapping_sub(7);
            if next < -1024 {
                next = next.wrapping_add(1024);
            }
            base_view.set_unk_ced8(next as u16);
        }
    } else {
        if paused == 0 {
            let mut next1 = (base_view.unk_ced8() as i16).wrapping_sub(4);
            if next1 < -1024 {
                next1 = next1.wrapping_add(1024);
            }
            base_view.set_unk_ced8(next1 as u16);

            let mut next2 = (base_view.unk_ceda() as i16).wrapping_add(2);
            if next2 > 1024 {
                next2 = next2.wrapping_sub(1024);
            }
            base_view.set_unk_ceda(next2 as u16);
        }
        let m0 = mgr_view.mode();
        let m1 = mgr_view.unk_120d();
        let m2 = mgr_view.index();
        if (m0 == 3 && m1 == 0x15 && m2 != 1) || (m0 == 3 && m1 == 0x17 && m2 != 1) {
            amp1 = 0.5;
            amp2 = 0.5;
            step1 = 14000;
            step2 = 9000;
            d_phase1 = -1400;
            d_phase2 = 1500;
        }
        if m0 == 4 && mgr_view.unk_120d() == 0 {
            amp1 = 0.5;
            amp2 = 0.5;
            step1 = 20000;
            step2 = 15000;
            d_phase1 = -1400;
            d_phase2 = 1500;
        }
        if m0 == 5 && mgr_view.unk_120d() == 2 {
            amp1 = f32::from_bits(0x3F4C_CCCD);
            amp2 = amp1;
            step1 = 14000;
            step2 = 9000;
            d_phase1 = -1400;
            d_phase2 = 1500;
        }
    }

    let mode_flag2 = base_view.gate();
    if mode_flag2 == 1 {
        step1 = 1900;
        step2 = 7000;
        amp1 = 40.0;
        amp2 = -4.0;
        d_phase1 = 120;
        d_phase2 = 900;
    } else if mode_flag2 == 0
        && base_view.kind().wrapping_sub(1) <= 1
        && paused == 0
    {
        platform::call1(0x800E_C3B0, this);
    }

    let tick = base_view.unk_d2ec().wrapping_add(1);
    base_view.set_unk_d2ec(tick);
    let frame_idx = (tick >> 2) & 7;

    let x10 = if base_view.mode() == 0 {
        platform::read_f32((read_u32(0x8042_9DD0) as usize) + 0x8FE64)
    } else {
        base_view.unk_d26c()
    };
    let y14 = base_view.unk_d270();
    let z18 = base_view.unk_d274();

    let trans_mtx = platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    trans_mtx(
        this.wrapping_add(0xD288),
        x10,
        y14,
        platform::fadds(4.0, z18 as f64),
    );

    if base_view.unk_d309() != 0 {
        let mtx20 = platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 12]);
        let mtx20_at = mtx20.as_mut_ptr() as u32;
        let span = platform::fmuls(8.0, base_view.unk_d284() as f64);
        let scale_x = platform::fadds(4.0, span as f64) / span;
        platform::guest_fn!(0x801C_0C60usize, fn(u32, f32, f32, f32))(
            mtx20_at, scale_x, 1.0, 1.0,
        );
        platform::call3(
            0x801C_0540,
            this.wrapping_add(0xD288),
            mtx20_at,
            this.wrapping_add(0xD288),
        );
    }

    platform::call2(
        0x8016_A170,
        this.wrapping_add(0x40),
        this.wrapping_add(0xD288),
    );

    let cam_x = platform::read_f32((read_u32(0x8042_9E00) as usize) + 0x38);
    let wm_x = platform::read_f32((read_u32(0x8042_9DD0) as usize) + 0x8FE64);
    let d2f0 = platform::fmuls(platform::fsubs(cam_x as f64, wm_x as f64) as f64, 0.125) as i32;
    base_view.set_unk_d2f0(d2f0 as u32);

    if (read_u8(0x8042_9CFA) & 1) == 0 {
        base_view.set_unk_d300(base_view.unk_d300().wrapping_add(d_phase1 as u32));
        base_view.set_unk_d304(base_view.unk_d304().wrapping_add(d_phase2 as u32));
    }

    let add_calc = platform::guest_fn!(0x8015_F140usize, fn(u32, f32, f32, f32, f32));
    let sin_fidx = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    let eps_001 = f32::from_bits(0x3A83_126F);
    let c_03 = f32::from_bits(0x3E99_999A);
    let c_07 = f32::from_bits(0x3F33_3333);
    let c_01 = f32::from_bits(0x3DCC_CCCD);
    let eps_0001 = f32::from_bits(0x38D1_B717);

    for slot in 0usize..20 {
        let slot_off = slot * 0xA38;
        let slot4 = slot * 4;
        let wm = read_u32(0x8042_9DD0) as usize;
        let mut f15 = 1850.0_f32;
        let mut f14 = tbl_view.unk_9c();
        if Obj800ecae0Wm::at(wm).unk_901e4_by_1(slot) == 0 {
            continue;
        }

        let rb = base + slot_off;
        let rtype = Obj800ebbe0Slot::at(rb).row_type();
        let mut f2 = tbl_view.unk_30();
        let mut f3 = tbl_view.unk_34();
        let mut f4 = tbl_view.unk_38();
        let mut f17 = tbl_view.unk_90();

        match rtype {
            0 => f15 = tbl_view.unk_98(),
            1 => {
                f15 = tbl_view.unk_a4();
                f14 = tbl_view.unk_a8();
            }
            2 => {
                f15 = tbl_view.unk_b0();
                f14 = tbl_view.unk_b4();
            }
            3 => {
                f15 = tbl_view.unk_bc();
                f14 = tbl_view.unk_c0();
            }
            4..=9 => {
                let d = ((rtype - 4) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_ec_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_f0_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_e4_by_1(d);
            }
            10 => {
                f15 = tbl_view.unk_cc();
                f14 = tbl_view.unk_d0();
                f2 = tbl_view.unk_3c();
                f3 = tbl_view.unk_40();
                f4 = tbl_view.unk_44();
                f17 = tbl_view.unk_c4();
            }
            11 => {
                f15 = tbl_view.unk_dc();
                f14 = tbl_view.unk_e0();
                f2 = tbl_view.unk_48();
                f3 = tbl_view.unk_4c();
                f4 = tbl_view.unk_50();
                f17 = tbl_view.unk_d4();
            }
            13 => {
                f15 = tbl_view.unk_14c();
                f14 = tbl_view.unk_150();
                f17 = tbl_view.unk_144();
                f2 = tbl_view.unk_154();
                f3 = tbl_view.unk_158();
                f4 = tbl_view.unk_15c();
            }
            14 | 15 => {
                let d = ((rtype - 14) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_168_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_16c_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_160_by_1(d);
                f2 = tbl_view.unk_180();
                f3 = tbl_view.unk_184();
                f4 = tbl_view.unk_188();
            }
            16 | 17 => {
                let d = ((rtype - 16) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_194_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_198_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_18c_by_1(d);
                f2 = tbl_view.unk_1ac();
                f3 = tbl_view.unk_1b0();
                f4 = tbl_view.unk_1b4();
            }
            18 | 19 => {
                let d = ((rtype - 18) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_1c0_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_1c4_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_1b8_by_1(d);
                f2 = tbl_view.unk_1d8();
                f3 = tbl_view.unk_1dc();
                f4 = tbl_view.unk_1e0();
            }
            20 => {
                f15 = tbl_view.unk_1ec();
                f14 = tbl_view.unk_1f0();
                f17 = tbl_view.unk_1e4();
                f2 = tbl_view.unk_1f4();
                f3 = tbl_view.unk_1f8();
                f4 = tbl_view.unk_1fc();
            }
            21 | 22 => {
                let d = ((rtype - 21) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_208_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_20c_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_200_by_1(d);
                f2 = tbl_view.unk_220();
                f3 = tbl_view.unk_224();
                f4 = tbl_view.unk_228();
            }
            23 | 24 => {
                let d = ((rtype - 23) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_234_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_238_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_22c_by_1(d);
                f2 = tbl_view.unk_24c();
                f3 = tbl_view.unk_250();
                f4 = tbl_view.unk_254();
            }
            25 | 26 => {
                let d = ((rtype - 25) as usize) * 0x10;
                f15 = Obj800ecae0Tbl::at(tbl).unk_260_by_1(d);
                f14 = Obj800ecae0Tbl::at(tbl).unk_264_by_1(d);
                f17 = Obj800ecae0Tbl::at(tbl).unk_258_by_1(d);
                f2 = tbl_view.unk_278();
                f3 = tbl_view.unk_27c();
                f4 = tbl_view.unk_280();
            }
            27 => {
                f15 = tbl_view.unk_28c();
                f14 = tbl_view.unk_290();
                f17 = tbl_view.unk_284();
                f2 = tbl_view.unk_294();
                f3 = tbl_view.unk_298();
                f4 = tbl_view.unk_29c();
            }
            28 => {
                f15 = tbl_view.unk_2a8();
                f14 = tbl_view.unk_2ac();
                f17 = tbl_view.unk_2a0();
                f2 = tbl_view.unk_2b0();
                f3 = tbl_view.unk_2b4();
                f4 = tbl_view.unk_2b8();
            }
            _ => {}
        }

        if rtype.wrapping_sub(4) <= 5 {
            f2 = tbl_view.unk_54();
            f3 = tbl_view.unk_58();
            f4 = tbl_view.unk_5c();
        }

        if base_view.gate() != 0 && (read_u8(0x8042_9CFA) & 1) != 0 {
            if Obj800ecae0Wm::at(wm).unk_901d0_by_1(slot).wrapping_sub(10) <= 2 {
                continue;
            }
        }

        let state = Obj800ebbe0Slot::at(rb).unk_dc74();
        if state == 0 {
            let wm2 = read_u32(0x8042_9DD0) as usize;
            let act = Obj800ecae0Wm2::at(wm2).unk_901e4_by_1(slot);
            if act != 0 && act < 99 {
                let in_bounds = if Obj800ecae0Wm2::at(wm2).unk_901d0_by_1(slot).wrapping_sub(10) <= 2 {
                    true
                } else {
                    let rx = Obj800ecae0Wm2::at(wm2).unk_90130_by_1(slot4);
                    let max_x = platform::fadds(
                        x10 as f64,
                        platform::fmuls(8.0, base_view.unk_d284() as f64) as f64,
                    );
                    let ry = Obj800ecae0Wm2::at(wm2).unk_90180_by_1(slot4);
                    rx > x10
                        && rx < max_x
                        && y14 < platform::fadds(8.0, ry as f64)
                        && y14 > platform::fsubs(ry as f64, 8.0)
                };
                if in_bounds {
                    let rx = Obj800ecae0Wm2::at(wm2).unk_90130_by_1(slot4);
                    let idx = platform::fmuls(platform::fsubs(rx as f64, x10 as f64) as f64, 0.125)
                        as i32;
                    Obj800ebbe0Slot::at(rb).set_unk_dc70(idx as u32);
                    let wm3 = read_u32(0x8042_9DD0) as usize;
                    Obj800ebbe0Slot::at(rb).set_row_type(Obj800ecae0Wm3::at(wm3).unk_901d0_by_1(slot));
                    for k in 0usize..200 {
                        Obj800ecae0Rb::at(rb).set_unk_dc78_by_1(k, 0);
                        Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(k, 0.0);
                    }
                    let wm4 = read_u32(0x8042_9DD0) as usize;
                    Obj800ecae0Wm4::at(wm4).set_unk_901e4_by_1(slot, 99);
                    Obj800ebbe0Slot::at(rb).set_unk_dc74(Obj800ebbe0Slot::at(rb).unk_dc74().wrapping_add(1));
                }
            }
        } else if state == 1 {
            let d94c_ptr = (rb + 0xD94C) as u32;
            add_calc(d94c_ptr, 0.0, f2, f3, f4);
            if platform::read_f32(d94c_ptr as usize) < eps_001 {
                write_f32(d94c_ptr as usize, 1.0);
                Obj800ebbe0Slot::at(rb).set_unk_dc74(Obj800ebbe0Slot::at(rb).unk_dc74().wrapping_add(1));
            }
        } else if state == 2 {
            let mut done = 0i32;
            for k in 0usize..200 {
                if Obj800ecae0Rb::at(rb).unk_dc78_by_1(k) == 2 {
                    done += 1;
                }
            }
            if (done as f32) >= f17 {
                Obj800ebbe0Slot::at(rb).set_unk_dc74(0);
                let wm2 = read_u32(0x8042_9DD0) as usize;
                Obj800ecae0Wm2::at(wm2).set_unk_901e4_by_1(slot, 0);
            }
        }

        let mut k = 0i32;
        while (k as f32) < f17 {
            let ku = k as usize;
            let kf = k as f32;
            let t = kf / f17;
            let t2 = platform::fmuls(t as f64, t as f64);
            let t3 = platform::fmuls(t as f64, t2 as f64);
            let f16 = platform::fmuls(
                platform::fsubs(1.0, t3 as f64) as f64,
                platform::fadds(c_03 as f64, platform::fmuls(c_07 as f64, t as f64) as f64)
                    as f64,
            );
            let st = Obj800ecae0Rb::at(rb).unk_dc78_by_1(ku);
            if st == 0 {
                let prog = platform::fsubs(1.0, Obj800ebbe0Slot::at(rb).unk_d94c() as f64);
                if prog > t {
                    Obj800ecae0Rb::at(rb).set_unk_d950_by_4(ku, 0);
                    Obj800ecae0Rb::at(rb).set_unk_d62c_by_4(ku, 1.0);
                    Obj800ecae0Rb::at(rb).set_unk_dc78_by_1(ku, st.wrapping_add(1));
                }
            } else if st == 1 {
                let skip = Obj800ebbe0Slot::at(rb).row_type() == 0x0B
                    && Obj800ecae0Rb::at(rb).unk_d30c_by_4(ku) < -0.5_f32;
                if !skip {
                    let ang_u16 = Obj800ecae0Rb::at(rb).unk_d950_by_4(ku) as u16;
                    let s = sin_fidx(platform::fmuls(0.00390625, (ang_u16 as f32) as f64));
                    Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(ku, s);

                    let cur_ang = Obj800ecae0Rb::at(rb).unk_d950_by_4(ku) as i32;
                    let next_ang = platform::fadds((cur_ang as f32) as f64, f15 as f64) as i32;
                    Obj800ecae0Rb::at(rb).set_unk_d950_by_4(ku, next_ang as u32);

                    let cur_s = Obj800ecae0Rb::at(rb).unk_d30c_by_4(ku);
                    let damp = Obj800ecae0Rb::at(rb).unk_d62c_by_4(ku);
                    let scaled =
                        platform::fmuls(platform::fmuls(cur_s as f64, f16 as f64) as f64, damp as f64);
                    Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(ku, scaled);

                    if Obj800ebbe0Slot::at(rb).row_type() != 0x0B {
                        if scaled < 0.0 {
                            Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(ku, platform::fmuls(scaled as f64, 0.5));
                        }
                    } else if scaled < 0.0 {
                        Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(ku, platform::fmuls(scaled as f64, 4.0));
                    }

                    add_calc((rb + 0xD62C + ku * 4) as u32, 0.0, c_01, f14, eps_0001);
                    if Obj800ecae0Rb::at(rb).unk_d62c_by_4(ku) < eps_0001 {
                        Obj800ecae0Rb::at(rb).set_unk_d30c_by_4(ku, 0.0);
                        Obj800ecae0Rb::at(rb).set_unk_d950_by_4(ku, 0);
                        Obj800ecae0Rb::at(rb).set_unk_dc78_by_1(ku, Obj800ecae0Rb::at(rb).unk_dc78_by_1(ku).wrapping_add(1));
                    }
                }
            }
            k += 1;
        }
    }

    let quad = platform::GuestLocal::at_frame_unwritten(0x50, [0.0f32; 12]);
    let quad_at = quad.as_mut_ptr() as u32;
    let quad_at_view = Obj800ecae0::at(quad_at as usize);

    let mut seg = 0i32;
    while seg <= base_view.count() as i32 {
        let x0 = platform::fmuls(8.0, (seg as f32) as f64);
        let x1 = platform::fmuls(8.0, ((seg + 1) as f32) as f64);

        quad_at_view.set_unk_0(x0);
        quad_at_view.set_unk_4(0.0);
        quad_at_view.set_unk_8(0.0);
        quad_at_view.set_unk_c(x1);
        quad_at_view.set_unk_10(0.0);
        quad_at_view.set_unk_14(0.0);
        quad_at_view.set_unk_18(x1);
        quad_at_view.set_unk_1c(-8.0);
        quad_at_view.set_unk_20(0.0);
        quad_at_view.set_unk_24(x0);
        quad_at_view.set_unk_28(-8.0);
        quad_at_view.set_unk_2c(0.0);

        let a1 = base_view.unk_d300().wrapping_add(phase1_acc) as u16;
        let s1 = sin_fidx(platform::fmuls(0.00390625, (a1 as f32) as f64));
        let mut qy = platform::fadds(
            0.0,
            platform::fmuls(platform::fadds(1.0, s1 as f64) as f64, amp1 as f64) as f64,
        );

        let a2 = base_view.unk_d304().wrapping_add(phase2_acc) as u16;
        let s2 = sin_fidx(platform::fmuls(0.00390625, (a2 as f32) as f64));
        phase1_acc = phase1_acc.wrapping_add(step1 as i32 as u32);
        phase2_acc = phase2_acc.wrapping_add(step2 as i32 as u32);
        qy = platform::fadds(
            qy as f64,
            platform::fmuls(platform::fadds(1.0, s2 as f64) as f64, amp2 as f64) as f64,
        );
        quad_at_view.set_unk_4(qy);

        let wm = read_u32(0x8042_9DD0) as usize;
        for slot in 0usize..20 {
            let mut r_scale = 20.0_f32;
            if Obj800ecae0Wm::at(wm).unk_901e4_by_1(slot) == 0 {
                continue;
            }
            let rb = base + slot * 0xA38;
            let mut r_rad = tbl_view.unk_90();
            let rt = Obj800ebbe0Slot::at(rb).row_type();
            match rt {
                0 => r_scale = tbl_view.unk_94(),
                1 => r_scale = tbl_view.unk_a0(),
                2 => r_scale = tbl_view.unk_ac(),
                3 => r_scale = tbl_view.unk_b8(),
                4..=9 => {
                    let d = ((rt - 4) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_e8_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_e4_by_1(d);
                }
                10 => {
                    r_scale = tbl_view.unk_c8();
                    r_rad = tbl_view.unk_c4();
                }
                11 => {
                    r_scale = tbl_view.unk_d8();
                    r_rad = tbl_view.unk_d4();
                }
                13 => {
                    r_scale = tbl_view.unk_148();
                    r_rad = tbl_view.unk_144();
                }
                14 | 15 => {
                    let d = ((rt - 14) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_164_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_160_by_1(d);
                }
                16 | 17 => {
                    let d = ((rt - 16) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_190_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_18c_by_1(d);
                }
                18 | 19 => {
                    let d = ((rt - 18) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_1bc_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_1b8_by_1(d);
                }
                20 => {
                    r_scale = tbl_view.unk_1e8();
                    r_rad = tbl_view.unk_1e4();
                }
                21 | 22 => {
                    let d = ((rt - 21) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_204_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_200_by_1(d);
                }
                23 | 24 => {
                    let d = ((rt - 23) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_230_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_22c_by_1(d);
                }
                25 | 26 => {
                    let d = ((rt - 25) as usize) * 0x10;
                    r_scale = Obj800ecae0Tbl::at(tbl).unk_25c_by_1(d);
                    r_rad = Obj800ecae0Tbl::at(tbl).unk_258_by_1(d);
                }
                27 => {
                    r_scale = tbl_view.unk_288();
                    r_rad = tbl_view.unk_284();
                }
                28 => {
                    r_scale = tbl_view.unk_2a4();
                    r_rad = tbl_view.unk_2a0();
                }
                _ => {}
            }

            if Obj800ebbe0Slot::at(rb).unk_dc74() == 0 {
                continue;
            }
            let center = Obj800ebbe0Slot::at(rb).unk_dc70() as i32;
            if seg >= center && (seg as f32) < platform::fadds(r_rad as f64, (center as f32) as f64)
            {
                let d = (seg - center) as usize;
                let h = Obj800ecae0Rb::at(rb).unk_d30c_by_4(d);
                qy = platform::fadds(qy as f64, platform::fmuls(r_scale as f64, h as f64) as f64);
                quad_at_view.set_unk_4(qy);
            }
            let center2 = Obj800ebbe0Slot::at(rb).unk_dc70() as i32;
            if (seg as f32) > platform::fsubs((center2 as f32) as f64, r_rad as f64)
                && seg < center2
            {
                let d = (center2 - seg) as usize;
                let h = Obj800ecae0Rb::at(rb).unk_d30c_by_4(d);
                qy = platform::fadds(qy as f64, platform::fmuls(r_scale as f64, h as f64) as f64);
                quad_at_view.set_unk_4(qy);
            }
        }

        if seg < base_view.count() as i32 {
            platform::call3(0x8000_D0D0, this.wrapping_add(0x40), quad_at, seg as u32);
        }
        if seg != 0 {
            platform::call4(
                0x8000_D0A0,
                this.wrapping_add(0x40),
                quad_at,
                1,
                (seg - 1) as u32,
            );
        }

        if base_view.gate().wrapping_sub(1) <= 1 {
            let qx = quad_at_view.unk_0();
            let qy_cur = quad_at_view.unk_4();
            for p in 0u32..4 {
                let player = platform::call1(0x8005_F900, p);
                let player_view = Obj800ecae0Player::at(player as usize);
                if player != 0 {
                    let px = player_view.unk_ac();
                    let wx = platform::fadds(x10 as f64, qx as f64);
                    if wx > platform::fsubs(px as f64, 4.0) && wx < platform::fadds(4.0, px as f64)
                    {
                        let py = player_view.unk_b0();
                        let wy = platform::fsubs(
                            platform::fadds(y14 as f64, qy_cur as f64) as f64,
                            10.0,
                        );
                        if py < wy && platform::call2(0x8004_DB40, player, 4) == 0 {
                            let vtbl = player_view.unk_60();
                            platform::call3(read_u32((vtbl + 0x3F4) as usize) as usize, player, 0, 7);
                        }
                    }
                }
            }
            let wx = platform::fadds(x10 as f64, qx as f64);
            let cam_x2 = cam_view.unk_38();
            if wx > cam_x2
                && wx < platform::fadds(cam_x2 as f64, cam_view.unk_40() as f64)
            {
                if vis_count < 80 {
                    let wy = platform::fsubs(
                        platform::fadds(y14 as f64, qy_cur as f64) as f64,
                        10.0,
                    );
                    let wm2 = read_u32(0x8042_9DD0) as usize;
                    Obj800ecae0Wm2::at(wm2).set_unk_8fecc_by_1(vis_off, wy);
                }
                vis_count += 1;
                vis_off += 4;
            }
        }

        seg += 1;
    }

    base_view.set_unk_d2f8(frame_idx);
}

/// Initializes a world-map actor's path node, position, visibility flag,
/// animation timer helper at `+0x6D0`, and uniform scale from `+0x6C0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800F7560`.
/// - Address: `0x800F7560`, extent `512` bytes, ending at `bclr 20,0` at
///   `0x800F775C`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: queries `0x800BBC10` using `*(0x80429F7C)`, `*(0x8042A24D)`, and
///   `this+4 & 0xF`; computes map table entry `*(0x8042A18C) + 0x5C7F4 +
///   idx*16136`; resolves negative `node_id` via `0x80100720`; initializes
///   `this+0x184` via `0x800F7060`, vtable `+0xC0`, and `0x800F71A0`; fetches
///   node via `0x800F32F0` and offset via vtable `+0xAC`, storing their vector
///   sum at `this+0xAC..0xB4`; sets `this+0x6B7` via `0x800F7400` and
///   `0x800FC140`; calls `0x800F81F0`; allocates a 28-byte object (`0x802B9210`,
///   vtable `0x803214B0`) at `this+0x6D0` initialized from `*(this+0x6C0)+0x58`;
///   copies uniform scale `*(this+0x6C0)+4` to `this+0xDC..0xE4`.
///
/// # Arguments
/// * `this` - world-map actor (`r3`).
/// * `arg1` - forwarded argument (`r4`) passed to `0x800F7060`.
/// * `node_id` - signed node index (`r5`); when negative, resolved via
///   `0x80100720`.
/// * `arg3` - forwarded argument (`r6`) passed to `0x800F7060`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this`, its vtable at `+0x60`, its sub-objects at `+0x688` and `+0x6C0`, and
/// the world-map globals at `0x8042A18C`/`0x80429F7C`/`0x8042A24D` must be live.
///
/// # Confidence
/// medium - every call, signed halfword load, vector sum, and field store is
/// literal; world-map actor role is inferred from the `0x800F32F0`/`0x80100720`
/// helpers.
pub unsafe fn init_map_actor_from_node_800f7560(this: u32, arg1: u32, mut node_id: u32, arg3: u32) {
    let base = this as usize;
    let base_view = Obj800f8130Actor::at(base);
    let id_lo = base_view.unk_4() & 0xF;
    let map_mgr = read_u32(0x8042_A18C);
    let map_mgr_view = Obj800f8130Context::at(map_mgr as usize);
    let save_mgr = read_u32(0x8042_9F7C);
    let world = read_u8(0x8042_A24D) as u32;

    let buf20 = platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 4]);
    let buf20_at = buf20.as_mut_ptr() as u32;
    platform::call4(0x800B_BC10, save_mgr, world, id_lo, buf20_at);

    let entry_idx = map_mgr_view.record_index();
    let map_entry = map_mgr
        .wrapping_add(0x5C7F4)
        .wrapping_add(entry_idx.wrapping_mul(16136));

    if (node_id as i32) < 0 {
        node_id = platform::call2(0x8010_0720, map_mgr, base_view.unk_4() & 0xF);
    }

    let r8 = read_u32((buf20_at + 8) as usize);
    platform::call6(
        0x800F_7060,
        this.wrapping_add(0x184),
        arg1,
        node_id,
        map_entry,
        arg3,
        r8,
    );

    let vtbl = base_view.unk_60();
    let v_c0 = platform::call1(read_u32((vtbl + 0xC0) as usize) as usize, this);
    platform::call2(0x800F_71A0, this.wrapping_add(0x184), v_c0);

    let p688 = base_view.info();
    let p688_view = Obj800f8130Info::at(p688 as usize);
    let node = platform::call2(0x800F_32F0, map_entry, p688_view.point_index()) as usize;
    let node_view = Obj800f8130Source::at(node);

    let vec08 = platform::GuestLocal::at_frame_unwritten(0x08, [0.0f32; 3]);
    let vec08_at = vec08.as_mut_ptr() as u32;
    let vec08_at_view = Obj800f7560Vec08At::at(vec08_at as usize);
    let vtbl2 = base_view.unk_60();
    let p688_2 = base_view.info();
    let p688_2_view = Obj800f8130Info::at(p688_2 as usize);
    platform::call3(
        read_u32((vtbl2 + 0xAC) as usize) as usize,
        vec08_at,
        this,
        p688_2_view.unk_4(),
    );

    let x = platform::fadds(
        node_view.pos_x() as f64,
        vec08_at_view.unk_0() as f64,
    );
    let y = platform::fadds(
        node_view.pos_y() as f64,
        vec08_at_view.unk_4() as f64,
    );
    let z = platform::fadds(
        node_view.pos_z() as f64,
        vec08_at_view.unk_8() as f64,
    );
    base_view.set_unk_ac(x);
    base_view.set_unk_b0(y);
    base_view.set_unk_b4(z);

    let mut flag = 0u8;
    if platform::guest_fn!(0x800F_7400usize, fn() -> u32)() != 0
        && platform::call2(
            0x800F_C140,
            read_u8(0x8042_A24D) as u32,
            base_view.unk_4() & 0xF,
        ) == 0
    {
        flag = 1;
    }
    base_view.set_unk_6b7(flag);

    platform::call1(0x800F_81F0, this);

    let obj = platform::call1(0x802B_9210, 28);
    let obj_view = Obj800ee4d0::at(obj as usize);
    if obj != 0 {
        let ob = obj as usize;
        let ob_view = Obj800ee4d0::at(ob);
        ob_view.set_unk_0(0x8032_14B0);
        ob_view.set_unk_4(0);
        ob_view.set_unk_8(0);
        ob_view.set_unk_c(0);
        ob_view.set_unk_d(0);
        ob_view.set_unk_e(0);
        ob_view.set_unk_18(0);
    }

    let p6c0 = base_view.unk_6c0();
    base_view.set_unk_6d0(obj);
    let p6c0_58 = p6c0.wrapping_add(0x58);
    let p6c0_58_view = Obj800f7560::at(p6c0_58 as usize);
    obj_view.set_unk_18(p6c0_58);
    let h0 = (p6c0_58_view.unk_0() as i16 as i32).wrapping_sub(1);
    obj_view.set_unk_4(h0 as u32);
    let h2 = p6c0_58_view.unk_2() as i16 as i32;
    obj_view.set_unk_8(h2 as u32);

    base_view.set_unk_6dc(0xFFFF_FFFF);
    base_view.set_unk_6e0(0xFFFF_FFFF);
    base_view.set_unk_6d8(1);

    let scale = platform::read_f32((base_view.unk_6c0() + 4) as usize);
    base_view.set_unk_dc(scale);
    base_view.set_unk_e0(scale);
    base_view.set_unk_e4(scale);
    base_view.set_unk_6b6(1);
    base_view.set_unk_6e4(0);
}

/// Records level completion flags into the active save slot and updates
/// world-map progression state (secret/normal exits, World 8-Castle clear,
/// star/Toad House unlocks, and finalizer `0x801027C0`).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800FB9E0`.
/// - Address: `0x800FB9E0`, extent `844` bytes, ending at `bclr 20,0` at
///   `0x800FBD28`.
/// - Table: none - unreferenced `.text` start.
/// - Observed: stores `is_super_guide` (`r4`) at `*(0x80429F7C)+0x6D`; fetches
///   active save block via `0x800E0380(*(0x8042A040), -1)`; unless `(world==2 &&
///   level==3 && *(0x80429F7C)+0x380 != 0 && is_secret != 0)`, calls
///   `0x800FB1F0(world, level)`, inspects existing completion bits via
///   `0x800CE3C0`, writes result code `2..=5` to `*(0x80429F7C)+0x60`, and sets
///   the new bit (`16`/`32`/`128`/`256`) via `0x800CE3F0`; handles level-type
///   `5` (`0x800F9840`/`0x800FC190`), World 8-23 clear (`0x800FB040`/
///   `0x800FBDA0`), conditional unlocks (`0x800FC9C0`/`0x800FBED0`), level `38`
///   world bytes at `+0x395`/`+0x3A9`, and finishes with `0x801027C0`.
///
/// # Arguments
/// * `is_secret` - non-zero for secret exit (`r3`).
/// * `is_super_guide` - non-zero for Super Guide completion (`r4`).
/// * `world` - world index (`r5`).
/// * `level` - level index (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Globals at `0x80429F7C` and `0x8042A040`, the save block returned by
/// `0x800E0380`, and all progression callees must be live.
///
/// # Confidence
/// medium - every condition, flag mask, store, and call is literal; progression
/// parameter names are inferred from the bitmasks (`0x10`/`0x20`/`0x80`/`0x100`).
pub unsafe fn record_level_completion_800fb9e0(is_secret: u32, is_super_guide: u32, world: u32, level: u32) {
    let g_mgr = read_u32(0x8042_9F7C) as usize;
    let g_mgr_view = Obj800e1690Player::at(g_mgr);
    g_mgr_view.set_unk_6d(is_super_guide as u8);

    let mut do_update = true;
    if world == 2
        && level == 3
        && read_u8((read_u32(0x8042_9F7C) as usize) + 0x380) != 0
        && is_secret != 0
    {
        do_update = false;
    }

    let save = platform::call2(0x800E_0380, read_u32(0x8042_A040), 0xFFFF_FFFF);
    let save_view = Obj800e1690::at(save as usize);

    if do_update {
        platform::call2(0x800F_B1F0, world, level);
        if is_super_guide != 0 {
            if is_secret == 0 {
                let code = if platform::call4(0x800C_E3C0, save, world, level, 16) != 0
                    || platform::call4(0x800C_E3C0, save, world, level, 128) != 0
                {
                    4
                } else {
                    2
                };
                write_u32((read_u32(0x8042_9F7C) as usize) + 0x60, code);
                platform::call4(0x800C_E3F0, save, world, level, 128);
            } else {
                let code = if platform::call4(0x800C_E3C0, save, world, level, 32) != 0
                    || platform::call4(0x800C_E3C0, save, world, level, 256) != 0
                {
                    5
                } else {
                    3
                };
                write_u32((read_u32(0x8042_9F7C) as usize) + 0x60, code);
                platform::call4(0x800C_E3F0, save, world, level, 256);
            }
        } else if is_secret != 0 {
            let code = if platform::call4(0x800C_E3C0, save, world, level, 32) != 0
                || platform::call4(0x800C_E3C0, save, world, level, 256) != 0
            {
                5
            } else {
                3
            };
            write_u32((read_u32(0x8042_9F7C) as usize) + 0x60, code);
            platform::call4(0x800C_E3F0, save, world, level, 32);
        } else {
            let code = if platform::call4(0x800C_E3C0, save, world, level, 16) != 0 {
                4
            } else {
                2
            };
            write_u32((read_u32(0x8042_9F7C) as usize) + 0x60, code);
            platform::call4(0x800C_E3F0, save, world, level, 16);
        }
    }

    if platform::call1(0x800F_9840, level) == 5 {
        let v9c = read_u32((read_u32(0x8042_9F7C) as usize) + 0x9C);
        platform::call3(0x800F_C190, world, v9c, 4);
    }

    if platform::call2(0x800F_B040, 7, 23) != 0 {
        platform::call0(0x800F_BDA0);
        write_u32((read_u32(0x8042_9F7C) as usize) + 0x44, 0);
        save_view.set_unk_3(0);
        save_view.set_unk_4(0);
        save_view.set_unk_5(0);
    } else if world == 7 && level == 23 {
        write_u32((read_u32(0x8042_9F7C) as usize) + 0x3C, world);
        write_u32((read_u32(0x8042_9F7C) as usize) + 0x40, 0);
        let p = read_u32(0x8042_9F7C) as usize;
        let p_view = Obj800e1690Player::at(p);
        p_view.set_unk_44(p_view.unk_48());
    }

    let check_c9c0 = platform::guest_fn!(0x800F_C9C0usize, fn() -> u32);
    if check_c9c0() == 0 && read_u32((read_u32(0x8042_9F7C) as usize) + 0x64) != 0 {
        platform::call3(0x800F_BED0, world, 38, 176);
    }
    if check_c9c0() != 0 && read_u32((read_u32(0x8042_9F7C) as usize) + 0x68) != 0 {
        platform::call3(0x800F_BED0, world, 38, 176);
    }

    if level == 38 {
        let p1 = read_u32(0x8042_9F7C).wrapping_add(world) as usize;
        let p1_view = Obj800fb9e0::at(p1);
        p1_view.set_unk_395(42);
        let p2 = read_u32(0x8042_9F7C).wrapping_add(world) as usize;
        let p2_view = Obj800fb9e0P2::at(p2);
        p2_view.set_unk_3a9(3);
    }

    platform::call0(0x8010_27C0);
}

/// Copies the source's two-float point pair into the line object's `+0x40` and
/// `+0x44` fields.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C12D0`; no data word holds
///   the address and no branch targets it.
/// - Address: `0x800C12D0`, extent `20` bytes, ending at the `bclr 20,0` at
///   `0x800C12E0`. The set-3 entry `0x800C12C4` is the three zero words in
///   front of it; the sibling leaf `0x800C12B0` copies the pair the other way
///   (`+0x40`/`+0x44` of `r4` into `0`/`4` of `r3`).
/// - Table: none - row 163 of `docs/UNTABLED_POINTER_TABLES.md`
///   (`## Unreferenced entries`) starts in this padding and lists the entry
///   `0x800C12F0`, which follows after this leaf.
/// - Observed: `lfs f1,0(r4)`, `lfs f0,4(r4)`; `stfs f1,0x40(r3)`,
///   `stfs f0,0x44(r3)`; `bclr 20,0`.
///
/// # Arguments
/// * `this` - line object (`r3`), writable at `+0x40..+0x47`.
/// * `source` - two-float pair (`r4`), readable through `+0x07`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `source` must be readable for eight bytes and `this` writable at
/// `+0x40..+0x47`.
///
/// # Confidence
/// high - the two loads, two stores and the return are literal; `+0x40`/`+0x44`
/// are the point pair of this line object per `change_line_state_by_left_unit_800c1580` and `advance_line_until_x_800c12f0`.
pub unsafe fn copy_line_point_800c12d0(this: usize, source: usize) {
    let source_view = Obj800c12d0Source::at(source);
    let obj800c12d0 = Obj800c12d0::at(this);
    let x = source_view.unk_0();
    let y = source_view.unk_4();
    obj800c12d0.set_unk_40(x);
    obj800c12d0.set_unk_44(y);
}

/// Returns the 16-bit heading at `+0x64` shifted by `0x4000` (a quarter turn),
/// the direction taken from the `+0x68` flag, wrapped to 16 bits.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C1530`; no data word holds
///   the address and no branch targets it.
/// - Address: `0x800C1530`, extent `36` bytes, ending at the `bclr 20,0` at
///   `0x800C1550`, with the earlier conditional return `bclr 12,2` (`beqlr`) at
///   `0x800C1544`. The set-3 entry `0x800C1528` is the two zero words in front
///   of it.
/// - Table: none - row 164 of `docs/UNTABLED_POINTER_TABLES.md`
///   (`## Unreferenced entries`) starts in this padding and lists the entry
///   `0x800C1580` (staged as `change_line_state_by_left_unit_800c1580`), which follows after the
///   untranslated leaf at `0x800C1560`.
/// - Observed: `lbz r0,0x68(r3)`, `lhz r4,0x64(r3)`, `cmpi cr0,0,r0,0`;
///   `addi r0,r4,0x4000` then `rlwinm r3,r0,0,16,31`; `bclr 12,2` returns that
///   value when the flag is zero; otherwise `addi r0,r4,-0x4000`, the same
///   `rlwinm`, and `bclr 20,0`.
///
/// # Arguments
/// * `this` - line object (`r3`), readable at `+0x64` and `+0x68`.
///
/// # Returns
/// `(+0x64 + 0x4000) & 0xFFFF` when the `+0x68` byte is zero, otherwise
/// `(+0x64 - 0x4000) & 0xFFFF`.
///
/// # Safety
/// `this` must be readable through `+0x69`.
///
/// # Confidence
/// high - the branch, both addends and both masks are literal; that `+0x64` is
/// a 16-bit heading and `0x4000` a quarter turn is inferred from the
/// `0x800C1510`/`0x800C12F0` line-angle code in `src/stage/line_mng.rs`.
pub unsafe fn get_quarter_turned_heading_800c1530(this: usize) -> u32 {
    let obj800c1530 = Obj800c1530::at(this);
    let flag = obj800c1530.flip();
    let base = obj800c1530.base_angle() as u32;
    if flag == 0 {
        return base.wrapping_add(0x4000) & 0xFFFF;
    }
    base.wrapping_sub(0x4000) & 0xFFFF
}

/// Thunk of vtable slot `4`: tail-branches to the shared `0x800CB810` body.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CB7E0`; reached only from
///   the vtable word at `0x803177D4`.
/// - Address: `0x800CB7E0`, extent `4` bytes, the single word `b 0x800CB810`
///   (`0x48000030`); three zero words follow before the sibling thunk
///   `0x800CB7F0` (and three more before `0x800CB800`). The set-3 entry
///   `0x800CB7D8` is the two zero words in front of it.
/// - Table: slot `4` of the seven-word method array at `0x803177C4` (word at
///   `0x803177D4`), the vtable whose header is `0x803177BC` - the
///   `W112_DAT_803177BC` overlay object of `overlay_object_arm_record_mask`, documented in
///   `src/game/stage.rs`. Its sibling slots are `0x800CB7F0` (array
///   `0x803177A0`, header `0x80317798`) and `0x800CB800` (array `0x8031777C`,
///   header `0x80317774`); all three branch to the same body.
///   `docs/UNTABLED_POINTER_TABLES.md` catalogues only the neighbouring
///   `0x803177E8` run, so this slot is not in its tables.
/// - Observed: the whole body is `b 0x800CB810`; no argument register is
///   touched, so `r3` is forwarded unchanged.
///
/// # Arguments
/// * `this` - the overlay object (`r3`), forwarded unchanged.
///
/// # Returns
/// The callee's `r3`; `0x800CB810` leaves the result of its last `0x802D2F20`
/// call there.
///
/// # Safety
/// `this` must be an object whose vtable header is `0x803177BC`, and the shared
/// body must accept it.
///
/// # Confidence
/// high - a single branch word; the slot word, the header constant and the
/// three-thunk fan-in (`0x800CB7E0`, `0x800CB7F0`, `0x800CB800` all target
/// `0x800CB810`) are literal.
pub unsafe fn forward_to_800cb810_800cb7e0(this: u32) -> u32 {
    crate::platform::call1(0x800C_B810, this)
}

/// Reads the player-mode byte at `[0x8042A1C8] + 0x120E` and tail-branches to
/// `0x800D0030` with it as the record index.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800D0010`; no data word holds
///   the address and no `bl`/`b` in `main.dol` targets it, so it is an
///   unreferenced `.text` leaf in this build.
/// - Address: `0x800D0010`, extent `24` bytes, ending at the tail
///   `b 0x800D0030` at `0x800D0024` (there is no `blr`: the body is a pure tail
///   branch). The set-3 entry `0x800D0004` is the three zero words in front of
///   it.
/// - Table: none - row 168 of `docs/UNTABLED_POINTER_TABLES.md`
///   (`## Unreferenced entries`) starts in this padding and lists the entry
///   `0x800D02E0` (staged as `clear_owner_and_delete_800d02e0`); the callee `0x800D0030` follows
///   the body after two zero words, and no table word names this leaf.
/// - Observed: `lwz r7,-0x54B8(r13)` (`[0x8042A1C8]`, the player manager);
///   `mr r0,r4`; `mr r6,r5`; `lbz r4,0x120E(r7)`; `mr r5,r0`;
///   `b 0x800D0030`.
///
/// # Arguments
/// * `this` - first word for the callee (`r3`).
/// * `a` - caller's second word (`r4`), moved to `r5`.
/// * `b` - caller's third word (`r5`), moved to `r6`.
///
/// # Returns
/// Nothing; the callee `0x800D0030` is void in its staging body, so the `r3`
/// left behind is not a result.
///
/// # Safety
/// `[0x8042A1C8]` must hold the live player manager (the slot is documented in
/// `src/bosses/boss_koopa_jr_demo.rs` and read the same way by `da_en_hnswich_execute_state_push_on`),
/// and `this` must be acceptable to `0x800D0030`.
///
/// # Confidence
/// high - every register move and the branch target are literal; the manager
/// identity and the `0x120E` mode byte come from the callee's own use of
/// `index * 944` and from its callers.
pub unsafe fn init_record_cursor_for_current_index_800d0010(this: u32, a: u32, b: u32) {
    let manager = crate::platform::read_u32(0x8042_A1C8);
    let manager_view = Obj800d0100::at(manager as usize);
    let mode = manager_view.index() as u32;
    crate::platform::call4(0x800D_0030, this, mode, a, b);
}

/// Copies `source + 0x20..+0x6C0` into a 0x3FE0-byte stack buffer, stamps the
/// save image's `+6` byte into the copy, and hands the buffer to the
/// `0x800CF080` consumer.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E0C20`.
/// - Address: `0x800E0C20`, extent `252` bytes, ending at the `bclr 20,0` at
///   `0x800E0D18`; the word at `0x800E0D1C` is zero and the next body starts at
///   `0x800E0D20` with the same four-word dynamic-frame prologue.
/// - Table: none - no data word and no `b`/`bl`/`bc` in `main.dol` names it. The
///   gap row `0x800e0c1c` of `docs/UNTABLED_POINTER_TABLES.md` (unreferenced
///   table, row 182) names only the later entry `0x800E1690` (432 B). Its one
///   caller is `0x8063D3B0` in a REL overlay (`src/menus/point_result_multi.rs`).
/// - Observed: dynamic frame, not `stwu` - `rlwinm r11,r1,0,27,31` /
///   `mr r12,r1` / `subfic r11,r11,-16352` / `stwux r1,r1,r11`, i.e. 0x3FE0
///   bytes; `lr` is saved at `+0x04(r12)`, `r31` at `-0x04(r12)` and `r30` at
///   `-0x08(r12)`; `r30 = r3`, then `0x800CFBB0(r3)` puts the save-image base
///   `0x8035DCC0` in `r31`.
/// - Observed: the copy is one contiguous `source + 0x20 .. + 0x6C0` block
///   (0x6A0 bytes) laid down at `r1 + 0x20`: an 8-byte head at `+0x20..+0x28`
///   (`stw`/`sth`/`stb`/`stb`), two 105-iteration `bdnz` loops of `lwzu`/`stwu`
///   8-byte moves covering `+0x28..+0x370` and `+0x370..+0x6B8`, then
///   `lhz`/`lhz`/`lwz` at `+0x6B8`/`+0x6BA`/`+0x6BC`.
/// - Observed: `lbz r0,0x6(r31)` overwrites byte `+0x26` of the stack copy,
///   then `0x800CF080(*(r13-0x56C8), r1+0x20)` runs; its result is stored with
///   `stb r3,0x0(r30)` and returned zero-extended (`rlwinm r3,r3,0,24,31`).
///
/// # Arguments
/// * `source` - the object (`r3`); copied from `+0x20` through `+0x6C0` and
///   stamped at `+0x00`.
///
/// # Returns
/// The consumer's byte, zero-extended (`result & 0xFF`). The only known caller
/// (`0x8063D3B0`) discards it.
///
/// # Safety
/// `source` must be readable `+0x20..+0x6C0` and writable at `+0x00`;
/// `0x80429FB8` (`r13-0x56C8`) must hold the live owner word; `0x800CFBB0`
/// must return a readable save image (its `+6` byte), and `0x800CF080` must
/// accept 0x6A0 marshalled bytes at the buffer.
///
/// # Confidence
/// high - the frame arithmetic, both loop counts, the byte patch, the calls and
/// the zero-extended return are literal; only the record's field names are
/// unknown.
pub unsafe fn marshal_object_to_save_800e0c20(source: usize) -> u32 {
    let source_view = Obj800e0c20Source::at(source);
    let image = platform::call1(0x800C_FBB0, source as u32) as usize;
    // stwux leaves the runtime's fixed-frame base at the incoming r1.
    // The buffer starts at (r1 & !31) - 0x3FE0 + 0x20.
    let buffer = crate::platform::GuestLocal::at_frame_unwritten(
        0u32.wrapping_sub(0x3FC0 + 31),
        [0u8; 0x3FA0 + 31],
    );
    let dest = (buffer.as_ptr() as usize + 31) & !31;
    platform::call3(0x8000_4364, dest as u32, image as u32, 0x3FA0);
    for off in (0..0x6a0).step_by(4) {
        platform::write_u32(dest + off, platform::read_u32(source + 0x20 + off));
    }
    let image_view = Obj800e0c20Image::at(image);
    platform::write_u8(dest + 6, image_view.unk_6());
    let result = platform::call2(0x800C_F080, platform::read_u32(0x8042_9FB8), dest as u32);
    let byte = (result & 0xFF) as u8;
    source_view.set_unk_0(byte);
    byte as u32
}

/// Initialises an embedded 0x18-byte sub-object: four `0.0` floats, the byte at
/// `+0x10` set to `1`, and `+0x14` cleared.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800E8130`.
/// - Address: `0x800E8130`, extent `40` bytes, ending at the `bclr 20,0` at
///   `0x800E8154`; the word at `0x800E812C` is the zero alignment word and the
///   word at `0x800E8158` is zero, after which `0x800E8160` starts its
///   `stwu r1,-0x10(r1)` body.
/// - Table: none - the gap row `0x800e812c` of
///   `docs/UNTABLED_POINTER_TABLES.md` (unreferenced table, row 6) counts four
///   prologue entries from `0x800E8160` on (1900 B); this prologue-less leaf is
///   not counted and no data word names it. It is reached only by `bl` from REL
///   overlays - the `0x800E8130(object + off)` constructor calls staged in
///   `src/bosses/bomb_jr_c.rs`, `castle_lemmy_ball.rs`,
///   `castle_lemmy_throw_ball.rs`, `iggy_castle.rs` and the `*_demo.rs` files.
/// - Observed: `lfs f0,-0x6330(r2)` = `0.0` (SDA2 `0x8042CD50`); `li r4,0`;
///   `li r0,1`; `stfs f0` to `+0x00`, `+0x04`, `+0x08`, `+0x0C`; `stw r4` to
///   `+0x14`; `stb r0` to `+0x10`; return.
///
/// # Arguments
/// * `this` - the sub-object (`r3`), at least `0x18` writable bytes.
///
/// # Returns
/// Nothing; `r3` is left equal to `this`.
///
/// # Safety
/// `this` must be writable `+0x00..+0x18`.
///
/// # Confidence
/// high - all ten instructions are literal and the `r2-0x6330` slot holds
/// `0.0`.
pub unsafe fn init_zeroed_subobject_800e8130(this: usize) {
    let obj800e8130 = Obj800e8130::at(this);
    // observed: f0 = *(r2-0x6330) = 0.0f, stored four times.
    obj800e8130.set_unk_0(0.0);
    obj800e8130.set_unk_4(0.0);
    obj800e8130.set_unk_8(0.0);
    obj800e8130.set_unk_c(0.0);
    // observed: `stw r4,0x14(r3)` before `stb r0,0x10(r3)`.
    obj800e8130.set_unk_14(0);
    obj800e8130.set_unk_10(1);
}

/// Stores two words at `+0x7D4`/`+0x7D8` and resets three `-1` sentinels.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800EE470`.
/// - Address: `0x800EE470`, extent `28` bytes, ending at the `bclr 20,0` at
///   `0x800EE488`; the preceding word `0x800EE46C` is the `bclr` that ends the
///   previous body, and the word at `0x800EE48C` is zero, after which
///   `0x800EE490` starts another body (`lwz r4,-0x54F4(r13)`).
/// - Table: none - the gap row `0x800ee470` of
///   `docs/UNTABLED_POINTER_TABLES.md` (unreferenced table, row 195) names only
///   the prologue entry `0x800EE4D0` (320 B, staged as `init_wm_map_model_800ee4d0`). No data
///   word and no `b`/`bl`/`bc` in `main.dol` names this leaf.
/// - Observed: `li r0,-1`; `stw r4,0x7D4(r3)`; `stw r5,0x7D8(r3)`; `stw r0`
///   to `+0xBEC`, `+0xBF0`, `+0xBE8` (that order); return.
///
/// # Arguments
/// * `this` - object (`r3`).
/// * `a` - stored at `+0x7D4` (incoming `r4`).
/// * `b` - stored at `+0x7D8` (incoming `r5`).
///
/// # Returns
/// Nothing; `r3` is left equal to `this`.
///
/// # Safety
/// `this` must be writable through `+0xBF4`.
///
/// # Confidence
/// high - the two argument stores, the `-1` constant and all three sentinel
/// offsets are literal.
pub unsafe fn store_pair_reset_sentinels_800ee470(this: usize, a: u32, b: u32) {
    let obj800ee2b0 = Obj800ee2b0::at(this);
    obj800ee2b0.set_unk_7d4(a);
    obj800ee2b0.set_mode(b);
    obj800ee2b0.set_unk_bec(u32::MAX);
    obj800ee2b0.set_unk_bf0(u32::MAX);
    obj800ee2b0.set_unk_be8(u32::MAX);
}

/// `li r0,5; stw r0,0x78(r3); blr` state-word setter.
///
/// # Original (untabled)
/// - Address: `0x800cfb9c`, extent 12 bytes, ending at `0x800cfba4`; no `functions.tsv` row.
/// - Observed: `li r0,5` / `stw r0,0x78(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x78` state word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this` must point at a writable object.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn set_state_800cfb9c(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(5);
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800c1210`, extent 20 bytes, ending at `0x800c1220`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x18`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn dispatch_member_vslot18_800c1210(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = obj800cfb9c.member() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Returns `1` when `this+0x40` equals the word at `this+0x7c`.
///
/// # Original (untabled)
/// - Address: `0x800c7290`, extent 24 bytes, ending at `0x800c72a4`; no `functions.tsv` row.
/// - Observed: `lwz r4,0x7c(r3)` / `addi r0,r3,0x40` / `subf r0,r4,r0` /
///   `cntlzw r0,r0` / `rlwinm r3,r0,27,5,31` / `blr`.
///
/// # Arguments
/// - `this`: object under test.
///
/// # Returns
/// `1` on equality, else `0`.
///
/// # Safety
/// `this+0x7c` must be readable.
///
/// # Confidence
/// high - `cntlzw` + `rlwinm` is the equality idiom.
pub unsafe fn is_member_at_self_40_800c7290(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let stored = obj800cfb9c.member();
    (this as u32 + 0x40 == stored) as u32
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x2c`.
///
/// # Original (untabled)
/// - Address: `0x800c7310`, extent 20 bytes, ending at `0x800c7320`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x2c(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x2c`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn dispatch_member_vslot2c_800c7310(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = obj800cfb9c.member() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x1c`.
///
/// # Original (untabled)
/// - Address: `0x800c7400`, extent 20 bytes, ending at `0x800c7410`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x1c(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x1c`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn dispatch_member_vslot1c_800c7400(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = obj800cfb9c.member() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Stores `this+0x40` at `this+0x7c`, then tail-dispatches its `+0x18` slot.
///
/// # Original (untabled)
/// - Address: `0x800c7420`, extent 28 bytes, ending at `0x800c7438`; no `functions.tsv` row.
/// - Observed: `addi r0,r3,0x40` / `stw r0,0x7c(r3)` / `mr r3,r0` /
///   `lwz r12,0x0(r3)` / `lwz r12,0x18(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// The embedded object at `this+0x40` must hold a readable vtable.
///
/// # Confidence
/// high - all seven instructions are literal.
pub unsafe fn store_member_dispatch_vslot18_800c7420(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = this + 0x40;
    obj800cfb9c.set_member(member as u32);
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x800c7440`, extent 20 bytes, ending at `0x800c7450`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x20(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x20`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn dispatch_member_vslot20_800c7440(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = obj800cfb9c.member() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x800c7460`, extent 20 bytes, ending at `0x800c7470`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x24(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x24`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn dispatch_member_vslot24_800c7460(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let member = obj800cfb9c.member() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x4`.
///
/// # Original (untabled)
/// - Address: `0x800c7480`, extent 16 bytes, ending at `0x800c748c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x4(r3)` / `lwz r12,0x28(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x4`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x4` must hold a readable vtable with `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member4_vslot28_800c7480(this: usize) -> u32 {
    let member = this + 0x4;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `li r0,4; stw r0,0x78(r3); blr` state-word setter.
///
/// # Original (untabled)
/// - Address: `0x800cfb84`, extent 12 bytes, ending at `0x800cfb8c`; no `functions.tsv` row.
/// - Observed: `li r0,4` / `stw r0,0x78(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x78` state word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this` must point at a writable object.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn set_state_800cfb84(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(4);
}

/// `li r0,6; stw r0,0x78(r3); blr` state-word setter.
///
/// # Original (untabled)
/// - Address: `0x800cfb90`, extent 12 bytes, ending at `0x800cfb98`; no `functions.tsv` row.
/// - Observed: `li r0,6` / `stw r0,0x78(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x78` state word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this` must point at a writable object.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn set_state_800cfb90(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(6);
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800dc560`, extent 16 bytes, ending at `0x800dc56c`; no `functions.tsv` row.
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
pub unsafe fn dispatch_member18_vslot28_800dc560(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800dc810`, extent 16 bytes, ending at `0x800dc81c`; no `functions.tsv` row.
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
pub unsafe fn dispatch_member18_vslot18_800dc810(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800dcb40`, extent 16 bytes, ending at `0x800dcb4c`; no `functions.tsv` row.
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
pub unsafe fn dispatch_member18_vslot18_800dcb40(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800dd130`, extent 16 bytes, ending at `0x800dd13c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x1c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot1c_800dd130(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800de350`, extent 16 bytes, ending at `0x800de35c`; no `functions.tsv` row.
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
pub unsafe fn dispatch_member18_vslot0c_800de350(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800de450`, extent 16 bytes, ending at `0x800de45c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x1c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot1c_800de450(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x4` and tail-branches to `0x801ea940` with it in `r3`.
///
/// # Original (untabled)
/// - Address: `0x800e4b50`, extent 8 bytes, ending at `0x800e4b54`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x4(r3)` / `b 0x801ea940`; `f1`/`f2` are passed on
///   untouched, and `0x801EA940` stores them at `+0xB0`/`+0xB4` of its record.
///
/// # Arguments
/// - `this`: object holding the forwarded pointer at `+0x4`.
/// - `x`, `y`: the float pair (`f1`, `f2`) handed to the target.
///
/// # Returns
/// Whatever the target returns.
///
/// # Safety
/// `this+0x4` must be readable and the target must accept one argument.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn forward_inner_to_801ea940_800e4b50(this: usize, x: f32, y: f32) -> u32 {
    let obj800e4b50 = Obj800e4b50::at(this);
    let inner = obj800e4b50.inner();
    let target = crate::platform::guest_fn!(0x801E_A940usize, fn(u32, f32, f32) -> u32);
    target(inner, x, y)
}

/// Advances the `+0x3C`/`+0x44` rates and tail-branches to `0x800C3170`.
///
/// # Original (untabled)
/// - Address: `0x800C55A0`, extent `0x800C55A0..0x800C55E0` (64 bytes), ending at
///   the tail branch `b 0x800C3170` at `0x800C55DC`; the preceding word is zero.
/// - Observed: `f3 = [r3+0x3C] + (-0.0625)` (`r2 - 0x67D0`), `f2 = [r3+0x40]`,
///   `f1 = [r3+0x38]`; `f1 = f2 + f1`; `[r3+0x40] = f1`; `f0 = -4.0`
///   (`r2 - 0x67CC`); `f3 = max(f3, f0)`; `f0 = [r3+0x44]`; `[r3+0x3C] = f3`;
///   `f0 = f0 + f3`; `[r3+0x44] = f0`; `b 0x800C3170` with `r3 = this`,
///   `f1 = old[0x40] + old[0x38]`, `f2 = old[0x40]`, `f3 = clamped rise`.
///
/// # Returns
/// `0x800C3170`'s result.
///
/// # Confidence
/// high - every load, the clamp and the three outgoing float registers are literal.
pub unsafe fn line_mng_execute_state_fall_down(this: usize) -> u32 {
    let obj800c55a0 = Obj800c55a0::at(this);
    let mut rise = crate::platform::fadds(obj800c55a0.rise() as f64, -0.0625);
    let lateral = obj800c55a0.lateral();
    let carry = obj800c55a0.carry();
    let sum = crate::platform::fadds(lateral as f64, carry as f64);
    obj800c55a0.set_lateral(sum);
    if rise < -4.0 {
        rise = -4.0;
    }
    let total = obj800c55a0.unk_44();
    obj800c55a0.set_rise(rise);
    obj800c55a0.set_unk_44(crate::platform::fadds(total as f64, rise as f64));
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_3170, &[this as u32], &[f64::from(sum), f64::from(lateral), f64::from(rise)]).expect("guest call (1 word, 3 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64, f64) -> u32 = core::mem::transmute(0x800C_3170usize);
    function(this as u32, f64::from(sum), f64::from(lateral), f64::from(rise))
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64, f64) -> u32 = core::mem::transmute(0x800C_3170usize);
    function(this as u32, f64::from(sum), f64::from(lateral), f64::from(rise))
}
}

/// Tail-branches to `0x800C51A0` with `f1 = 16.0`, `f2 = 651.8992`.
///
/// # Original (untabled)
/// - Address: `0x800C6F50`, extent `0x800C6F50..0x800C6F5C` (12 bytes), ending at
///   the tail branch `b 0x800C51A0`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x6818` (`0x8042C868`, `16.0`); `lfs f2,r2-0x6798`
///   (`0x8042C8E8`, `651.8992`); `b 0x800C51A0` with `r3` unchanged.
///
/// # Returns
/// Whatever `0x800C51A0` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image; `0x800C51A0` reads only `f1`.
pub unsafe fn line_mng_execute_state_circle2x2_leftup(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_51A0, &[this as u32], &[16.0, 651.899_17]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_51A0usize);
    function(this as u32, 16.0, 651.899_17)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_51A0usize);
    function(this as u32, 16.0, 651.899_17)
}
}

/// Tail-branches to `0x800C5080` with `f1 = 16.0`, `f2 = 651.8992`.
///
/// # Original (untabled)
/// - Address: `0x800C6FB0`, extent `0x800C6FB0..0x800C6FBC` (12 bytes), ending at
///   the tail branch `b 0x800C5080`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x6818` (`16.0`); `lfs f2,r2-0x6798` (`651.8992`);
///   `b 0x800C5080`.
///
/// # Returns
/// Whatever `0x800C5080` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle2x2_rightup(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_5080, &[this as u32], &[16.0, 651.899_17]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5080usize);
    function(this as u32, 16.0, 651.899_17)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5080usize);
    function(this as u32, 16.0, 651.899_17)
}
}

/// Tail-branches to `0x800C52E0` with `f1 = 16.0`, `f2 = 651.8992`.
///
/// # Original (untabled)
/// - Address: `0x800C7010`, extent `0x800C7010..0x800C701C` (12 bytes), ending at
///   the tail branch `b 0x800C52E0`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x6818` (`16.0`); `lfs f2,r2-0x6798` (`651.8992`);
///   `b 0x800C52E0`.
///
/// # Returns
/// Whatever `0x800C52E0` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle2x2_left_down(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_52E0, &[this as u32], &[16.0, 651.899_17]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_52E0usize);
    function(this as u32, 16.0, 651.899_17)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_52E0usize);
    function(this as u32, 16.0, 651.899_17)
}
}

/// Tail-branches to `0x800C5410` with `f1 = 16.0`, `f2 = 651.8992`.
///
/// # Original (untabled)
/// - Address: `0x800C7070`, extent `0x800C7070..0x800C707C` (12 bytes), ending at
///   the tail branch `b 0x800C5410`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x6818` (`16.0`); `lfs f2,r2-0x6798` (`651.8992`);
///   `b 0x800C5410`.
///
/// # Returns
/// Whatever `0x800C5410` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle2x2_right_down(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_5410, &[this as u32], &[16.0, 651.899_17]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5410usize);
    function(this as u32, 16.0, 651.899_17)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5410usize);
    function(this as u32, 16.0, 651.899_17)
}
}

/// Tail-branches to `0x800C5080` with `f1 = 32.0`, `f2 = 325.9496`.
///
/// # Original (untabled)
/// - Address: `0x800C70D0`, extent `0x800C70D0..0x800C70DC` (12 bytes), ending at
///   the tail branch `b 0x800C5080`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x67E8` (`0x8042C898`, `32.0`); `lfs f2,r2-0x6790`
///   (`0x8042C8F0`, `325.9496`); `b 0x800C5080`.
///
/// # Returns
/// Whatever `0x800C5080` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle4x4_rightup(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_5080, &[this as u32], &[32.0, 325.949_58]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5080usize);
    function(this as u32, 32.0, 325.949_58)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5080usize);
    function(this as u32, 32.0, 325.949_58)
}
}

/// Tail-branches to `0x800C51A0` with `f1 = 32.0`, `f2 = 325.9496`.
///
/// # Original (untabled)
/// - Address: `0x800C7130`, extent `0x800C7130..0x800C713C` (12 bytes), ending at
///   the tail branch `b 0x800C51A0`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x67E8` (`32.0`); `lfs f2,r2-0x6790` (`325.9496`);
///   `b 0x800C51A0`.
///
/// # Returns
/// Whatever `0x800C51A0` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle4x4_left_up(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_51A0, &[this as u32], &[32.0, 325.949_58]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_51A0usize);
    function(this as u32, 32.0, 325.949_58)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_51A0usize);
    function(this as u32, 32.0, 325.949_58)
}
}

/// Tail-branches to `0x800C52E0` with `f1 = 32.0`, `f2 = 325.9496`.
///
/// # Original (untabled)
/// - Address: `0x800C7190`, extent `0x800C7190..0x800C719C` (12 bytes), ending at
///   the tail branch `b 0x800C52E0`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x67E8` (`32.0`); `lfs f2,r2-0x6790` (`325.9496`);
///   `b 0x800C52E0`.
///
/// # Returns
/// Whatever `0x800C52E0` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle4x4_left_down(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_52E0, &[this as u32], &[32.0, 325.949_58]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_52E0usize);
    function(this as u32, 32.0, 325.949_58)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_52E0usize);
    function(this as u32, 32.0, 325.949_58)
}
}

/// Tail-branches to `0x800C5410` with `f1 = 32.0`, `f2 = 325.9496`.
///
/// # Original (untabled)
/// - Address: `0x800C71F0`, extent `0x800C71F0..0x800C71FC` (12 bytes), ending at
///   the tail branch `b 0x800C5410`; the preceding word is zero.
/// - Observed: `lfs f1,r2-0x67E8` (`32.0`); `lfs f2,r2-0x6790` (`325.9496`);
///   `b 0x800C5410`.
///
/// # Returns
/// Whatever `0x800C5410` leaves in `r3`.
///
/// # Confidence
/// high - both pool words were read from the image.
pub unsafe fn line_mng_execute_state_circle4x4_right_down(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_5410, &[this as u32], &[32.0, 325.949_58]).expect("guest call (1 word, 2 floats)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5410usize);
    function(this as u32, 32.0, 325.949_58)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, f64, f64) -> u32 = core::mem::transmute(0x800C_5410usize);
    function(this as u32, 32.0, 325.949_58)
}
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800C73A0`, extent `0x800C73A0..0x800C73BC` (28 bytes), ending at
///   the `bcctr` at `0x800C73B8`; the preceding word is zero.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the thunk shape is identical to `0x80098230`.
pub unsafe fn call_object_vslot28_with_arg_800c73a0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x800C73C0`, extent `0x800C73C0..0x800C73DC` (28 bytes), ending at
///   the `bcctr` at `0x800C73D8`; the preceding word is zero.
/// - Observed: same shape as `0x800C73A0` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot2c_with_arg_800c73c0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x800C73E0`, extent `0x800C73E0..0x800C73FC` (28 bytes), ending at
///   the `bcctr` at `0x800C73F8`; the preceding word is zero.
/// - Observed: same shape as `0x800C73A0` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot30_with_arg_800c73e0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Tail-branches on the `r5` word to one of two display-list builders.
///
/// # Original (untabled)
/// - Address: `0x800CB050`, extent `0x800CB050..0x800CB068` (24 bytes), ending at
///   the tail branch `b 0x800CAD20` at `0x800CB064`; the preceding word is zero.
/// - Observed: `cmpi cr0,0,r5,0`; `bc 12,2` skips to `addi r3,r3,4` + `b 0x800CAD20`
///   when `r5 == 0`; the non-zero path is `addi r3,r3,4` + `b 0x800CAE70`. Both
///   callees test `r4` and read `r3` as a four-float vector; only `0x800CAD20`
///   also consumes `f1`.
///
/// # Returns
/// The chosen callee's result.
///
/// # Confidence
/// medium - the split is literal; the third argument (`r4`) is only observed to be
/// tested by the callees, so it is forwarded as given.
pub unsafe fn dispatch_quad_draw_by_flag_800cb050(this: usize, arg: u32, select: u32, scale: f32) -> u32 {
    let vector = (this + 4) as u32;
    if select == 0 {
        #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_AD20, &[vector, arg], &[f64::from(scale)]).expect("guest call (2 words, 1 float)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, u32, f64) -> u32 = core::mem::transmute(0x800C_AD20usize);
    function(vector, arg, f64::from(scale))
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, u32, f64) -> u32 = core::mem::transmute(0x800C_AD20usize);
    function(vector, arg, f64::from(scale))
}
    } else {
        #[cfg(feature = "guest-memory")]
{
    #[cfg(feature = "guest-memory")]
{
    crate::platform::call_registers(0x800C_AE70, &[vector, arg], &[]).expect("guest call (2 words)").r3
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0x800C_AE70usize);
    function(vector, arg)
}
}
#[cfg(not(feature = "guest-memory"))]
{
    let function: extern "C" fn(u32, u32) -> u32 = core::mem::transmute(0x800C_AE70usize);
    function(vector, arg)
}
    }
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x800CC800`, extent `0x800CC800..0x800CC808` (8 bytes), ending at
///   the `bclr 20,0` at `0x800CC804`; the preceding word is zero.
/// - Observed: `li r3,1`; `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_1_800cc800() -> u32 {
    1
}

/// Returns the constant `3`.
///
/// # Original (untabled)
/// - Address: `0x800CC850`, extent `0x800CC850..0x800CC858` (8 bytes), ending at
///   the `bclr 20,0` at `0x800CC854`; the preceding word is the `blr` at
///   `0x800CC84C`.
/// - Observed: `li r3,3`; `blr`.
///
/// # Returns
/// `3`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_3_800cc850() -> u32 {
    3
}

/// Stores `1` at `this + 0x78`.
///
/// # Original (untabled)
/// - Address: `0x800CFB60`, extent `0x800CFB60..0x800CFB6C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800CFB68`; the preceding word is the `blr` at
///   `0x800CFB5C`.
/// - Observed: `li r0,1`; `stw r0,0x78(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_state_800cfb60(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(1);
}

/// Stores `2` at `this + 0x78`.
///
/// # Original (untabled)
/// - Address: `0x800CFB6C`, extent `0x800CFB6C..0x800CFB78` (12 bytes), ending at
///   the `bclr 20,0` at `0x800CFB74`; the preceding word is the `blr` at
///   `0x800CFB68`.
/// - Observed: `li r0,2`; `stw r0,0x78(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_state_800cfb6c(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(2);
}

/// Stores `3` at `this + 0x78`.
///
/// # Original (untabled)
/// - Address: `0x800CFB78`, extent `0x800CFB78..0x800CFB84` (12 bytes), ending at
///   the `bclr 20,0` at `0x800CFB80`; the preceding word is the `blr` at
///   `0x800CFB74`.
/// - Observed: `li r0,3`; `stw r0,0x78(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_state_800cfb78(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(3);
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x800CFBE0`, extent `0x800CFBE0..0x800CFBE8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800CFBE4`; the preceding word is zero.
/// - Observed: `li r3,0`; `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_0_800cfbe0() -> u32 {
    0
}

/// Clears the `+0x1B`/`+0x1C` state or re-arms it, then drops the `+0x4` word.
///
/// # Original (untabled)
/// - Address: `0x800D1190`, extent `0x800D1190..0x800D11E4` (84 bytes), ending at
///   the `bclr 20,0` at `0x800D11E0`; the preceding word is the `blr` at
///   `0x800D118C`.
/// - Observed: `lwz r4,r13-0x5AA4` (`0x80429BDC`); `lbz r0,0x269(r4)`; `bclr 4,2`
///   (return when that byte is non-zero); `lbz r0,0x1C(r3)`; on non-zero:
///   `stb 0,0x1C`, `stb 0,0x1B`, `stb 0,r13-0x5AA0` (`0x80429BE0`), and
///   `stb [r3+0x18] & 0xFE`; on zero: `stb 1,0x1B` and `stb 1,r13-0x5AA0`; both
///   paths end with `stw 0,0x4(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the SDA addresses, both arms and the byte mask are literal.
pub unsafe fn toggle_global_flag_800d1190(this: usize) {
    let obj800d0fe0 = Obj800d0fe0::at(this);
    let manager = crate::platform::read_u32(0x8042_9FDC) as usize;
    let manager_view = Obj800d1190Manager::at(manager);
    if manager_view.unk_269() != 0 {
        return;
    }
    if obj800d0fe0.unk_1c() != 0 {
        obj800d0fe0.set_unk_1c(0);
        obj800d0fe0.set_unk_1b(0);
        crate::platform::write_u8(0x8042_9FE0, 0);
        let flags = obj800d0fe0.unk_18() & 0xFE;
        obj800d0fe0.set_unk_18(flags);
    } else {
        obj800d0fe0.set_unk_1b(1);
        crate::platform::write_u8(0x8042_9FE0, 1);
    }
    obj800d0fe0.set_unk_4(0);
}

/// Places `this` on the descriptor's list when the point is inside its span.
///
/// # Original (untabled)
/// - Address: `0x800D1DC0`, extent `0x800D1DC0..0x800D1F08` (328 bytes), ending at
///   the tail branch `b 0x800D19E0` at `0x800D1F04`; the preceding word is zero.
/// - Observed: `cmpi cr0,0,r5,0` picks the `f32` 16.0 (`r2 - 0x6678`) or 4.0
///   (`r2 - 0x668C`) tolerance into `f1`; `[r3+0x2B] & [r4+0x22]` gates the body;
///   `|[r7+0xAC] - [r6+0]| <= f1`; `[r7+0xB0]` within 4.0 of `[r6+4]`;
///   `[r3+0x1C] = 3.0 * [r7+0xD4]` (`r2 - 0x6698` is 3.0); `[r4+0x14]` gets that
///   scale added unless bit 0 of `[r4+0x23]` is set; then `[r3+0x1C]` must not
///   exceed it. The `[r4+0x10]` list is walked through `+0x8` links and `this` is
///   pushed (via `+0x8`/`+0x10`) when absent. Finally `[r3+0x2C] = 0`, the
///   remaining `2 * scale` is consumed from the `[r4+0x2C]` table in
///   `[r4+0x3C] - 1` steps of `+4` bytes while it exceeds each entry, the index
///   goes to `[r3+0x2E]` and the remainder to `[r3+0x20]`, returning 1. Every
///   failure path tail-branches to `0x800D19E0` with `r3`/`r4`/`r5` intact.
///
/// # Returns
/// `1` on the placement path, else `0x800D19E0`'s result.
///
/// # Confidence
/// high - the guards, the list walk and the table loop are literal; only the
/// meaning of the `r5` tolerance selector is not identified.
pub unsafe fn attach_to_range_list_800d1dc0(this: usize, other: usize, wide: u32) -> u32 {
    let obj800d16f0 = Obj800d16f0::at(this);
    let other_view = Obj800d16f0Other::at(other);
    let limit = if wide != 0 { 16.0f32 } else { 4.0 };

    if (obj800d16f0.unk_2b() & other_view.unk_22()) == 0 {
        return crate::platform::call3(0x800D_19E0, this as u32, other as u32, wide);
    }

    let object = obj800d16f0.owner() as usize;
    let object_view = Obj800d16f0Owner::at(object);
    let point = other_view.unk_28() as usize;
    let point_view = Obj800d1dc0::at(point);
    let dx = (object_view.unk_ac() - point_view.unk_0()).abs();
    if !(dx <= limit) {
        return crate::platform::call3(0x800D_19E0, this as u32, other as u32, wide);
    }

    let point_y = point_view.unk_4();
    let span = object_view.unk_b0();
    if !(span >= point_y - 4.0 && span <= point_y + 4.0) {
        return crate::platform::call3(0x800D_19E0, this as u32, other as u32, wide);
    }

    let scale = object_view.radius_y();
    let threshold = crate::platform::fmuls(2.0, scale as f64);
    obj800d16f0.set_unk_1c(threshold);
    let mut height = other_view.unk_14();
    if (other_view.unk_23() & 1) == 0 {
        height = crate::platform::fadds(height as f64, scale as f64);
    }
    if !(threshold <= height) {
        return crate::platform::call3(0x800D_19E0, this as u32, other as u32, wide);
    }

    let head = other_view.list_head();
    let mut link = head as usize;
    let mut found = false;
    while link != 0 {
        if link == this {
            found = true;
            break;
        }
        link = Obj800d16f0::at(link).next() as usize;
    }
    if !found {
        obj800d16f0.set_next(head);
        other_view.set_list_head(this as u32);
    }

    obj800d16f0.set_unk_2c(0);
    let mut remaining = crate::platform::fsubs(threshold as f64, scale as f64);
    let count = other_view.unk_3c() as u32;
    let mut index = 0u32;
    let iterations = count.wrapping_sub(1);
    if iterations != 0 {
        let table = other_view.unk_2c() as usize;
        let mut offset = 0usize;
        while index < iterations {
            let entry = Obj800d1dc0Table::at(table).unk_0_by_1(offset);
            if remaining <= entry {
                break;
            }
            remaining = crate::platform::fsubs(remaining as f64, entry as f64);
            offset += 4;
            index += 1;
        }
    }
    obj800d16f0.set_unk_2e(index as u8);
    obj800d16f0.set_unk_20(remaining);
    1
}

/// Advances the `+0x48` timer of one `+0x48`-strided entry.
///
/// # Original (untabled)
/// - Address: `0x800D7720`, extent `0x800D7720..0x800D7778` (88 bytes), ending at
///   the `bclr 20,0` at `0x800D7774`; the preceding word is zero.
/// - Observed: `rlwinm r0,r7,4,0,27`; `add r7,r3,r0`; `lwz r8,0(r5)`;
///   `lwz r0,0x48(r7)`; `subf r9,r8,r6`; `add r0,r8,r0`; `cmpl r6,r0`;
///   `bc 12,0` (when `r6 < r0`): `stfs 0.0,0x60(r3)`;
///   `stfs [r7+0x3C],0x5C(r3)`; `stw [r7+0x48]-r9,0x64(r3)`; `li r3,1`; else
///   `stfs [r7+0x3C],0(r4)`; `stw r0,0(r5)`; `li r3,0`.
///
/// # Returns
/// `1` while the timer runs, `0` when it expires (and the entry time is published).
///
/// # Confidence
/// high - every offset, the wrap arithmetic and both arms are literal.
pub unsafe fn step_timed_value_800d7720(this: usize, out: usize, clock: usize, now: u32, index: u32) -> u32 {
    let obj800d75a0 = Obj800d75a0::at(this);
    let entry = this + index.wrapping_mul(16) as usize;
    let entry_view = Obj800d75a0Record::at(entry);
    let start = crate::platform::read_u32(clock);
    let length = entry_view.unk_48();
    let elapsed = now.wrapping_sub(start);
    let end = start.wrapping_add(length);
    if now < end {
        obj800d75a0.set_rate(0.0);
        obj800d75a0.set_value(entry_view.unk_3c());
        obj800d75a0.set_remaining(length.wrapping_sub(elapsed));
        1
    } else {
        crate::platform::write_f32(out, entry_view.unk_3c());
        crate::platform::write_u32(clock, end);
        0
    }
}

/// Integrates the `+0x60`/`+0x5C` rates and restarts the timer when it expires.
///
/// # Original (untabled)
/// - Address: `0x800D7A00`, extent `0x800D7A00..0x800D7A80` (128 bytes), ending at
///   the `bcctr` at `0x800D7A7C`; the preceding word is zero, and the `blr` at
///   `0x800D7A80` belongs to the next export.
/// - Observed: `lbz r4,0x74(r3)`; `rlwinm r4,r4,4,0,27`; `f2 = [r3+r4*16+0x40]`;
///   `f1 = [r3+0x60] + f2`; `[r3+0x64] -= 1`; `[r3+0x60] = f1`;
///   `[r3+0x5C] += f1`; `bclr 4,2` (return while the count is non-zero); then the
///   reset source is `[r3+0x68]` (stored to `+0x64`, argument `0x80371760`) or
///   `[r3+0x6C]` (`0x803717A0`); each path tail-branches to vtable slot `+0x18`
///   with `r3 = this`.
///
/// # Returns
/// `this` on the early `bclr` path, else the virtual slot's result.
///
/// # Confidence
/// high - the rate arithmetic, the two reset words and the slot call are literal.
pub unsafe fn pos_go_and_come_exe_frm_execute_state_accel(this: usize) -> u32 {
    let obj800d75a0 = Obj800d75a0::at(this);
    let entry = this + obj800d75a0.unk_74() as usize * 16;
    let entry_view = Obj800d75a0Record::at(entry);
    let count = obj800d75a0.remaining().wrapping_sub(1);
    let rate = crate::platform::fadds(
        obj800d75a0.rate() as f64,
        entry_view.unk_40() as f64,
    );
    let value = crate::platform::fadds(obj800d75a0.value() as f64, rate as f64);
    obj800d75a0.set_remaining(count);
    obj800d75a0.set_rate(rate);
    obj800d75a0.set_value(value);
    if count != 0 {
        return this as u32;
    }
    let reset = obj800d75a0.unk_68();
    let argument = if reset != 0 {
        obj800d75a0.set_remaining(reset);
        0x8037_1760
    } else {
        obj800d75a0.set_remaining(obj800d75a0.unk_6c());
        0x8037_17A0
    };
    let vtable = obj800d75a0.unk_0() as usize;
    let method = crate::platform::read_u32(vtable + 0x18) as usize;
    crate::platform::call2(method, this as u32, argument)
}

/// Integrates `+0x60` into `+0x5C` and restarts from `+0x6C` when the timer ends.
///
/// # Original (untabled)
/// - Address: `0x800D7AB0`, extent `0x800D7AB0..0x800D7AF4` (68 bytes), ending at
///   the `bcctr` at `0x800D7AF0`; the preceding word is zero.
/// - Observed: `[r3+0x64] -= 1`; `[r3+0x5C] = [r3+0x5C] + [r3+0x60]`;
///   `bclr 4,2` while the count is non-zero; else `[r3+0x64] = [r3+0x6C]` and a
///   tail branch to vtable slot `+0x18` with argument `0x803717A0`.
///
/// # Returns
/// `this` on the early `bclr` path, else the virtual slot's result.
///
/// # Confidence
/// high - the two field updates and the slot call are literal.
pub unsafe fn pos_go_and_come_exe_frm_execute_state_move(this: usize) -> u32 {
    let obj800d75a0 = Obj800d75a0::at(this);
    let count = obj800d75a0.remaining().wrapping_sub(1);
    obj800d75a0.set_remaining(count);
    obj800d75a0.set_value(crate::platform::fadds(
            obj800d75a0.value() as f64,
            obj800d75a0.rate() as f64,
        ));
    if count != 0 {
        return this as u32;
    }
    obj800d75a0.set_remaining(obj800d75a0.unk_6c());
    let vtable = obj800d75a0.unk_0() as usize;
    let method = crate::platform::read_u32(vtable + 0x18) as usize;
    crate::platform::call2(method, this as u32, 0x8037_17A0)
}

/// Subtracts the entry rate from `+0x60` and restarts from the entry's `+0x48`.
///
/// # Original (untabled)
/// - Address: `0x800D7B20`, extent `0x800D7B20..0x800D7B78` (88 bytes), ending at
///   the `bcctr` at `0x800D7B74`; the preceding word is zero.
/// - Observed: `lbz r4,0x74(r3)`; `rlwinm r4,r4,4,0,27`; `f1 = [r3+0x60] - f2`
///   with `f2 = [r3+r4*16+0x40]`; `[r3+0x64] -= 1`; `[r3+0x60] = f1`;
///   `[r3+0x5C] += f1`; `bclr 4,2` while the count is non-zero; else
///   `[r3+0x64] = [entry+0x48]` and a tail branch to vtable slot `+0x18` with
///   argument `0x803717E0`.
///
/// # Returns
/// `this` on the early `bclr` path, else the virtual slot's result.
///
/// # Confidence
/// high - the subtraction, the count and the slot call are literal.
pub unsafe fn pos_go_and_come_exe_frm_execute_state_decel(this: usize) -> u32 {
    let obj800d75a0 = Obj800d75a0::at(this);
    let entry = this + obj800d75a0.unk_74() as usize * 16;
    let entry_view = Obj800d75a0Record::at(entry);
    let count = obj800d75a0.remaining().wrapping_sub(1);
    let rate = crate::platform::fsubs(
        obj800d75a0.rate() as f64,
        entry_view.unk_40() as f64,
    );
    let value = crate::platform::fadds(obj800d75a0.value() as f64, rate as f64);
    obj800d75a0.set_remaining(count);
    obj800d75a0.set_rate(rate);
    obj800d75a0.set_value(value);
    if count != 0 {
        return this as u32;
    }
    obj800d75a0.set_remaining(entry_view.unk_48());
    let vtable = obj800d75a0.unk_0() as usize;
    let method = crate::platform::read_u32(vtable + 0x18) as usize;
    crate::platform::call2(method, this as u32, 0x8037_17E0)
}

/// Seeds `+0x5C`/`+0x60` from the selected entry.
///
/// # Original (untabled)
/// - Address: `0x800D7B80`, extent `0x800D7B80..0x800D7BA0` (32 bytes), ending at
///   the `bclr 20,0` at `0x800D7B9C`; the preceding word is zero.
/// - Observed: `lbz r0,0x74(r3)`; `rlwinm r0,r0,4,0,27`; `lfs f0,r2-0x659C`
///   (`0.0`); `stfs f0,0x60(r3)`; `add r4,r3,r0`; `lfs f0,0x3C(r4)`;
///   `stfs f0,0x5C(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the two stores and the entry addressing are literal.
pub unsafe fn pos_go_and_come_exe_frm_initialize_state_wait(this: usize) {
    let obj800d75a0 = Obj800d75a0::at(this);
    let entry = this + obj800d75a0.unk_74() as usize * 16;
    let entry_view = Obj800d75a0Record::at(entry);
    obj800d75a0.set_rate(0.0);
    obj800d75a0.set_value(entry_view.unk_3c());
}

/// Toggles the low bit of the `+0x74` entry index.
///
/// # Original (untabled)
/// - Address: `0x800D7BA0`, extent `0x800D7BA0..0x800D7BAC` (12 bytes), ending at
///   the `bclr 20,0` at `0x800D7BA8`; the preceding word is the `blr` at
///   `0x800D7B9C`.
/// - Observed: `lbz r0,0x74(r3)`; `xori r0,r0,1`; `stb r0,0x74(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one read, one xor and one store.
pub unsafe fn pos_go_and_come_exe_frm_finalize_state_wait(this: usize) {
    let obj800d75a0 = Obj800d75a0::at(this);
    let index = obj800d75a0.unk_74() ^ 1;
    obj800d75a0.set_unk_74(index);
}

/// Decrements `+0x64` and hands the slot to `0x80371720` when it reaches zero.
///
/// # Original (untabled)
/// - Address: `0x800D7BB0`, extent `0x800D7BB0..0x800D7BE0` (48 bytes), ending at
///   the `bcctr` at `0x800D7BDC`; the preceding word is the `blr` at
///   `0x800D7BAC`.
/// - Observed: `lwz r0,0x64(r3)`; `addic. r0,r0,-1`; `stw r0,0x64(r3)`;
///   `bclr 4,2` while non-zero; else `[r3+0x64] = [r3+0x6C]` and a tail branch to
///   vtable slot `+0x18` with argument `0x80371720`.
///
/// # Returns
/// `this` on the early `bclr` path, else the virtual slot's result.
///
/// # Confidence
/// high - the countdown and the slot call are literal.
pub unsafe fn pos_go_and_come_exe_frm_execute_state_wait(this: usize) -> u32 {
    let obj800d75a0 = Obj800d75a0::at(this);
    let count = obj800d75a0.remaining().wrapping_sub(1);
    obj800d75a0.set_remaining(count);
    if count != 0 {
        return this as u32;
    }
    obj800d75a0.set_remaining(obj800d75a0.unk_6c());
    let vtable = obj800d75a0.unk_0() as usize;
    let method = crate::platform::read_u32(vtable + 0x18) as usize;
    crate::platform::call2(method, this as u32, 0x8037_1720)
}

/// Resets the `+0x50` and `+0x58` words.
///
/// # Original (untabled)
/// - Address: `0x800DC6C0`, extent `0x800DC6C0..0x800DC6D4` (20 bytes), ending at
///   the `bclr 20,0` at `0x800DC6D0`; the preceding word is the `blr` at
///   `0x800DC6BC`.
/// - Observed: `li r4,-1`; `li r0,0`; `stw r4,0x50(r3)`; `stw r0,0x58(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - two stores.
pub unsafe fn remocon_mng_d_connect_initialize_state_shutdown(this: usize) {
    let obj800dc6c0 = Obj800dc6c0::at(this);
    obj800dc6c0.set_unk_50(0xFFFF_FFFF);
    obj800dc6c0.set_unk_58(0);
}

/// Stores the state `3` at `this + 8`.
///
/// # Original (untabled)
/// - Address: `0x800DCA00`, extent `0x800DCA00..0x800DCA0C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DCA08`; the preceding word is zero.
/// - Observed: `li r0,3`; `stw r0,0x8(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn remocon_mng_d_connect_d_extension_initialize_state_wait(this: usize) {
    let obj800dca00 = Obj800dca00::at(this);
    obj800dca00.set_unk_8(3);
}

/// Stores the state `1` at `this + 8`.
///
/// # Original (untabled)
/// - Address: `0x800DCC80`, extent `0x800DCC80..0x800DCC8C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DCC88`; the preceding word is zero.
/// - Observed: `li r0,1`; `stw r0,0x8(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn remocon_mng_d_connect_d_extension_initialize_state_freestyle(this: usize) {
    let obj800dca00 = Obj800dca00::at(this);
    obj800dca00.set_unk_8(1);
}

/// Stores the state `2` at `this + 8`.
///
/// # Original (untabled)
/// - Address: `0x800DCDB0`, extent `0x800DCDB0..0x800DCDBC` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DCDB8`; the preceding word is zero.
/// - Observed: `li r0,2`; `stw r0,0x8(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn remocon_mng_d_connect_d_extension_initialize_state_other(this: usize) {
    let obj800dca00 = Obj800dca00::at(this);
    obj800dca00.set_unk_8(2);
}

/// Stores zero through the output pointer.
///
/// # Original (untabled)
/// - Address: `0x800DCFF0`, extent `0x800DCFF0..0x800DCFFC` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DCFF8`; the preceding word is the `blr` at
///   `0x800DCFEC`.
/// - Observed: `li r0,0`; `stw r0,0(r4)`; `blr`; `r3` is untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn clear_word_800dcff0(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Stores zero through the output pointer.
///
/// # Original (untabled)
/// - Address: `0x800DD060`, extent `0x800DD060..0x800DD06C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DD068`; the preceding word is the `blr` at
///   `0x800DD05C`.
/// - Observed: `li r0,0`; `stw r0,0(r4)`; `blr`; `r3` is untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn clear_word_800dd060(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800DD070`, extent `0x800DD070..0x800DD08C` (28 bytes), ending at
///   the `bcctr` at `0x800DD088`; the preceding word is the zero at `0x800DD06C`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the thunk shape is identical to `0x80098230`.
pub unsafe fn call_object_vslot28_with_arg_800dd070(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x800DD090`, extent `0x800DD090..0x800DD0AC` (28 bytes), ending at
///   the `bcctr` at `0x800DD0A8`; the preceding word is zero.
/// - Observed: same shape as `0x800DD070` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot2c_with_arg_800dd090(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x800DD0B0`, extent `0x800DD0B0..0x800DD0CC` (28 bytes), ending at
///   the `bcctr` at `0x800DD0C8`; the preceding word is zero.
/// - Observed: same shape as `0x800DD070` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot30_with_arg_800dd0b0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800DD0D0`, extent `0x800DD0D0..0x800DD0EC` (28 bytes), ending at
///   the `bcctr` at `0x800DD0E8`; the preceding word is zero.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the thunk shape is identical to `0x80098230`.
pub unsafe fn call_object_vslot28_with_arg_800dd0d0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x800DD0F0`, extent `0x800DD0F0..0x800DD10C` (28 bytes), ending at
///   the `bcctr` at `0x800DD108`; the preceding word is zero.
/// - Observed: same shape as `0x800DD0D0` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot2c_with_arg_800dd0f0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x800DD110`, extent `0x800DD110..0x800DD12C` (28 bytes), ending at
///   the `bcctr` at `0x800DD128`; the preceding word is zero.
/// - Observed: same shape as `0x800DD0D0` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot30_with_arg_800dd110(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Stores zero at `this + 0x58`.
///
/// # Original (untabled)
/// - Address: `0x800DDFA0`, extent `0x800DDFA0..0x800DDFAC` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DDFA8`; the preceding word is zero.
/// - Observed: `li r0,0`; `stw r0,0x58(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn replay_play_initialize_state_start_wait(this: usize) {
    let obj800dc6c0 = Obj800dc6c0::at(this);
    obj800dc6c0.set_unk_58(0);
}

/// Stores `1` at `this + 0x58`.
///
/// # Original (untabled)
/// - Address: `0x800DDFD0`, extent `0x800DDFD0..0x800DDFDC` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DDFD8`; the preceding word is zero.
/// - Observed: `li r0,1`; `stw r0,0x58(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn replay_play_initialize_state_wait(this: usize) {
    let obj800dc6c0 = Obj800dc6c0::at(this);
    obj800dc6c0.set_unk_58(1);
}

/// Stores `2` at `this + 0x58`.
///
/// # Original (untabled)
/// - Address: `0x800DE000`, extent `0x800DE000..0x800DE00C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800DE008`; the preceding word is zero.
/// - Observed: `li r0,2`; `stw r0,0x58(r3)`; `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one store.
pub unsafe fn replay_play_initialize_state_play(this: usize) {
    let obj800dc6c0 = Obj800dc6c0::at(this);
    obj800dc6c0.set_unk_58(2);
}

/// Seeds the transform block `+0x58..+0x9C` with its defaults.
///
/// # Original (untabled)
/// - Address: `0x800DE210`, extent `0x800DE210..0x800DE264` (84 bytes), ending at
///   the `bclr 20,0` at `0x800DE260`; the preceding word is zero.
/// - Observed: `f2 = 0.0` (`r2 - 0x6408`), `f1 = -1.0` (`r2 - 0x6404`),
///   `f0 = 1.0` (`r2 - 0x6400`), `r0 = 0`, `r4 = 3`; `stw r4,0x58(r3)`;
///   `stw r0` at `+0x64`, `+0x68`, `+0x6C`, `+0x70`; `stfs` of `f2` at `+0x78`,
///   `f1` at `+0x7C`, `f2` at `+0x80`, `f0` at `+0x84`, `f2` at
///   `+0x88/+0x8C/+0x90/+0x94/+0x98`; `sth r0,0x9C(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every store and pool constant is literal.
pub unsafe fn replay_play_initialize_state_play_end(this: usize) {
    let obj800dc6c0 = Obj800dc6c0::at(this);
    obj800dc6c0.set_unk_58(3);
    obj800dc6c0.set_unk_64(0);
    obj800dc6c0.set_unk_68(0);
    obj800dc6c0.set_unk_6c(0);
    obj800dc6c0.set_unk_70(0);
    obj800dc6c0.set_unk_78(0.0);
    obj800dc6c0.set_unk_7c(-1.0);
    obj800dc6c0.set_unk_80(0.0);
    obj800dc6c0.set_unk_84(1.0);
    obj800dc6c0.set_unk_88(0.0);
    obj800dc6c0.set_unk_8c(0.0);
    obj800dc6c0.set_unk_90(0.0);
    obj800dc6c0.set_unk_94(0.0);
    obj800dc6c0.set_unk_98(0.0);
    obj800dc6c0.set_unk_9c(0);
}

/// Forwards through the object at `this + 8` to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800DE3F0`, extent `0x800DE3F0..0x800DE40C` (28 bytes), ending at
///   the `bcctr` at `0x800DE408`; the preceding word is zero.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0(r3)`;
///   `lwz r12,0x28(r12)`; `mtspr ctr,r12`; `bcctr`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - the thunk shape is identical to `0x80098230`.
pub unsafe fn call_object_vslot28_with_arg_800de3f0(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_INITIALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x800DE410`, extent `0x800DE410..0x800DE42C` (28 bytes), ending at
///   the `bcctr` at `0x800DE428`; the preceding word is zero.
/// - Observed: same shape as `0x800DE3F0` with `lwz r12,0x2c(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot2c_with_arg_800de410(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_EXECUTE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Forwards through the object at `this + 8` to vtable slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x800DE430`, extent `0x800DE430..0x800DE44C` (28 bytes), ending at
///   the `bcctr` at `0x800DE448`; the preceding word is zero.
/// - Observed: same shape as `0x800DE3F0` with `lwz r12,0x30(r12)`.
///
/// # Returns
/// The virtual method's result.
///
/// # Confidence
/// high - only the slot offset differs.
pub unsafe fn call_object_vslot30_with_arg_800de430(this: usize) -> u32 {
    let obj800c73a0 = Obj800c73a0::at(this);
    let object = obj800c73a0.object() as usize;
    let argument = obj800c73a0.argument();
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_FINALIZE_STATE) as usize;
    crate::platform::call2(method, object as u32, argument)
}

/// Returns the word at `this + 0x44`.
///
/// # Original (untabled)
/// - Address: `0x800E5380`, extent `0x800E5380..0x800E5388` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E5384`; the preceding word is zero.
/// - Observed: `lwz r3,0x44(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x44]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_44_800e5380(this: usize) -> u32 {
    let obj800e5380 = Obj800e5380::at(this);
    obj800e5380.unk_44()
}

/// Returns the word at `this + 0x24`.
///
/// # Original (untabled)
/// - Address: `0x800E5390`, extent `0x800E5390..0x800E5398` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E5394`; the preceding word is zero.
/// - Observed: `lwz r3,0x24(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x24]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_24_800e5390(this: usize) -> u32 {
    let obj800e5390 = Obj800e5390::at(this);
    obj800e5390.unk_24()
}

/// Returns the word at `this + 0x4C`.
///
/// # Original (untabled)
/// - Address: `0x800E53A0`, extent `0x800E53A0..0x800E53A8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E53A4`; the preceding word is zero.
/// - Observed: `lwz r3,0x4c(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x4C]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_4c_800e53a0(this: usize) -> u32 {
    let obj800e53a0 = Obj800e53a0::at(this);
    obj800e53a0.unk_4c()
}

/// Returns the word at `this + 0x48`.
///
/// # Original (untabled)
/// - Address: `0x800E53B0`, extent `0x800E53B0..0x800E53B8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E53B4`; the preceding word is zero.
/// - Observed: `lwz r3,0x48(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x48]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_48_800e53b0(this: usize) -> u32 {
    let obj800e53b0 = Obj800e53b0::at(this);
    obj800e53b0.unk_48()
}

/// Returns `[this + 0x50] + 0x4C`, or zero when `[this + 0x50]` is null.
///
/// # Original (untabled)
/// - Address: `0x800E53C0`, extent `0x800E53C0..0x800E53D4` (20 bytes), ending at
///   the `bclr 20,0` at `0x800E53D0`; the preceding word is zero.
/// - Observed: `lwz r3,0x50(r3)`; `cmpi cr0,0,r3,0`; `bclr 12,2` (return `0`);
///   `addi r3,r3,76`; `blr`.
///
/// # Returns
/// `[this + 0x50] + 0x4C`, or `0`.
///
/// # Confidence
/// high - one load, one null test and one add.
pub unsafe fn inner_plus_4c_or_null_800e53c0(this: usize) -> u32 {
    let obj800e53c0 = Obj800e53c0::at(this);
    let inner = obj800e53c0.unk_50();
    if inner == 0 {
        return 0;
    }
    inner.wrapping_add(0x4c)
}

/// Returns the word at `this + 0x54`.
///
/// # Original (untabled)
/// - Address: `0x800E53E0`, extent `0x800E53E0..0x800E53E8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E53E4`; the preceding word is zero.
/// - Observed: `lwz r3,0x54(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x54]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_54_800e53e0(this: usize) -> u32 {
    let obj800e53e0 = Obj800e53e0::at(this);
    obj800e53e0.unk_54()
}

/// Returns the word at `this + 0x40`.
///
/// # Original (untabled)
/// - Address: `0x800E53F0`, extent `0x800E53F0..0x800E53F8` (8 bytes), ending at
///   the `bclr 20,0` at `0x800E53F4`; the preceding word is zero.
/// - Observed: `lwz r3,0x40(r3)`; `blr`.
///
/// # Returns
/// `[this + 0x40]`.
///
/// # Confidence
/// high - one load.
pub unsafe fn get_unk_40_800e53f0(this: usize) -> u32 {
    let obj800e53f0 = Obj800e53f0::at(this);
    obj800e53f0.unk_40()
}

/// Tail-branches to `0x800E9540`.
///
/// # Original (untabled)
/// - Address: `0x800E9DB0`, extent `0x800E9DB0..0x800E9DB4` (4 bytes), a single
///   tail branch `b 0x800E9540`; the preceding word is zero.
/// - Observed: the body is only `b 0x800E9540`; the callee reads `r3`.
///
/// # Returns
/// Whatever `0x800E9540` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch.
pub unsafe fn wan_kusari_execute_state_normal(this: usize) -> u32 {
    crate::platform::call1(0x800E_9540, this as u32)
}

/// Tail-branches to `0x800E98F0`.
///
/// # Original (untabled)
/// - Address: `0x800E9DE0`, extent `0x800E9DE0..0x800E9DE4` (4 bytes), a single
///   tail branch `b 0x800E98F0`; the preceding word is zero.
/// - Observed: the body is only `b 0x800E98F0`; the callee reads `r3`.
///
/// # Returns
/// Whatever `0x800E98F0` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch.
pub unsafe fn wan_kusari_execute_state_tight(this: usize) -> u32 {
    crate::platform::call1(0x800E_98F0, this as u32)
}

/// Tail-branches to `0x800E9A80`.
///
/// # Original (untabled)
/// - Address: `0x800E9E10`, extent `0x800E9E10..0x800E9E14` (4 bytes), a single
///   tail branch `b 0x800E9A80`; the preceding word is zero.
/// - Observed: the body is only `b 0x800E9A80`; the callee reads `r3`.
///
/// # Returns
/// Whatever `0x800E9A80` leaves in `r3`.
///
/// # Confidence
/// high - one literal branch.
pub unsafe fn wan_kusari_execute_state_release(this: usize) -> u32 {
    crate::platform::call1(0x800E_9A80, this as u32)
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x800F2A50`, extent `0x800F2A50..0x800F2A58` (8 bytes), ending at
///   the `bclr 20,0` at `0x800F2A54`; the preceding word is zero.
/// - Observed: `li r3,0`; `blr`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn d_wm_actor_get_actor_type() -> u32 {
    0
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x800F6E00`, extent `0x800F6E00..0x800F6E08` (8 bytes), ending at
///   the `bclr 20,0` at `0x800F6E04`; the preceding word is zero.
/// - Observed: `li r3,1`; `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_1_800f6e00() -> u32 {
    1
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x800F6E10`, extent `0x800F6E10..0x800F6E18` (8 bytes), ending at
///   the `bclr 20,0` at `0x800F6E14`; the preceding word is zero.
/// - Observed: `li r3,1`; `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_1_800f6e10() -> u32 {
    1
}

/// Returns the constant `1`.
///
/// # Original (untabled)
/// - Address: `0x800F6E20`, extent `0x800F6E20..0x800F6E28` (8 bytes), ending at
///   the `bclr 20,0` at `0x800F6E24`; the preceding word is zero.
/// - Observed: `li r3,1`; `blr`.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_1_800f6e20() -> u32 {
    1
}

/// Tail-dispatches slot `+0x10` of the sub-object at `this + 0x7C`.
///
/// # Original (untabled)
/// - Address: `0x800C1290`, extent `0x800C1290..0x800C12A4` (20 bytes), ending at
///   the `bcctr 20,0` at `0x800C12A0`; the preceding word is the `blr` at
///   `0x800C128C`.
/// - Data word: `0x80316BA8`, the `+0x10` slot of the table at `0x80316B98` (copy at
///   `0x80316BE8`).
/// - Observed: `lwz r3,0x7C(r3)`; `lwz r12,0(r3)`; `lwz r12,0x10(r12)`;
///   `mtspr ctr,r12`; `bcctr`. The receiver is the `+0x7C` pointer, not `this`;
///   `r4` and up pass through untouched.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - five literal instructions; receiver load and slot offset explicit.
pub unsafe fn dispatch_member_vslot10_800c1290(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let object = obj800cfb9c.member() as usize;
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_EXECUTE_STATE) as usize;
    crate::platform::call1(method, object as u32)
}

/// Tail-dispatches slot `+0x28` of the sub-object at `this + 0x7C`.
///
/// # Original (untabled)
/// - Address: `0x800C14F0`, extent `0x800C14F0..0x800C1504` (20 bytes), ending at
///   the `bcctr 20,0` at `0x800C1500`, which is followed by three zero words; the
///   preceding word is the `blr` at `0x800C14EC`.
/// - Data word: `0x80316BC0`, the `+0x28` slot of the table at `0x80316B98` (copy at
///   `0x80316C00`).
/// - Observed: `lwz r3,0x7C(r3)`; `lwz r12,0(r3)`; `lwz r12,0x28(r12)`;
///   `mtspr ctr,r12`; `bcctr`; only the slot offset differs from `0x800C1290`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - five literal instructions plus the zero padding after the terminator.
pub unsafe fn dispatch_member_vslot28_800c14f0(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let object = obj800cfb9c.member() as usize;
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_GET_STATE_ID) as usize;
    crate::platform::call1(method, object as u32)
}

/// Tail-dispatches slot `+0xC` of the sub-object at `this + 0x7C`.
///
/// # Original (untabled)
/// - Address: `0x800C7200`, extent `0x800C7200..0x800C7214` (20 bytes), ending at
///   the `bcctr 20,0` at `0x800C7210`; the preceding word is the zero at
///   `0x800C71FC`, the next word the zero at `0x800C7214`.
/// - Data word: `0x80316BA4`, the `+0xC` slot of the table at `0x80316B98` (copy at
///   `0x80316BE4`).
/// - Observed: `lwz r3,0x7C(r3)`; `lwz r12,0(r3)`; `lwz r12,0xC(r12)`;
///   `mtspr ctr,r12`; `bcctr`; only the slot offset differs from `0x800C1290`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - five literal instructions, flanked by zero padding.
pub unsafe fn dispatch_member_vslot0c_800c7200(this: usize) -> u32 {
    let obj800cfb9c = Obj800cfb9c::at(this);
    let object = obj800cfb9c.member() as usize;
    let vtable = crate::platform::read_u32(object) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_INITIALIZE_STATE) as usize;
    crate::platform::call1(method, object as u32)
}

/// Stores zero through the `r4` output pointer.
///
/// # Original (untabled)
/// - Address: `0x800C7390`, extent `0x800C7390..0x800C739C` (12 bytes), ending at
///   the `bclr 20,0` at `0x800C7398`; the preceding word is the `blr` at
///   `0x800C738C`.
/// - Data word: `0x80316C88`, the `+0x70` slot of the table at `0x80316C18`.
/// - Observed: `li r0,0`; `stw r0,0(r4)`; `bclr 20,0`. `r3` is never read; `r4` is
///   the pointer written.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - three literal instructions; the store target register is explicit.
pub unsafe fn clear_word_800c7390(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Tail-dispatches slot `+0xC` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800C7490`, extent `0x800C7490..0x800C74A0` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800C749C`; the preceding word is the `bcctr` ending the
///   `lwzu r12,0x4(r3)` thunk at `0x800C7480`.
/// - Data word: `0x80316C24`, the `+0xC` slot of the table at `0x80316C18` (copy at
///   `0x80316C54`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0xC(r12)`; `mtspr ctr,r12`;
///   `bcctr`. The receiver is `this + 0x18`; `r4` and up pass through untouched.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions, preceded by a different-family sibling.
pub unsafe fn dispatch_member18_vslot0c_800c7490(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x10` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800C74A0`, extent `0x800C74A0..0x800C74B0` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800C74AC`; the preceding word is the `bcctr` at
///   `0x800C749C`.
/// - Data word: `0x80316C28`, the `+0x10` slot of the table at `0x80316C18` (copy at
///   `0x80316C58`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x10(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800C7490`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot10_800c74a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// Tail-dispatches slot `+0x14` of the member vtable at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800C74B0`, extent `0x800C74B0..0x800C74C0` (16 bytes), ending at
///   the `bcctr 20,0` at `0x800C74BC`; the preceding word is the `bcctr` at
///   `0x800C74AC`.
/// - Data word: `0x80316C2C`, the `+0x14` slot of the table at `0x80316C18` (copy at
///   `0x80316C5C`).
/// - Observed: `lwzu r12,0x18(r3)`; `lwz r12,0x14(r12)`; `mtspr ctr,r12`;
///   `bcctr`; only the slot offset differs from `0x800C7490`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot14_800c74b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vtable = crate::platform::read_u32(member) as usize;
    let method = crate::platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(method, member as u32)
}

/// State-word `0x78` = `0` setter (`lwzu`-free leaf).
///
/// # Original (untabled)
/// - Address: `0x800cfb54`, extent 12 bytes (`0x800cfb54..0x800cfb60`).
/// - Terminator: `bclr 20,0` at `0x800cfb5c`; no `functions.tsv` row.
/// - Data word: `0x803179fc`, `0x80317a14`, `0x80317a2c` hold this address.
/// - Observed: `li r0,0` / `stw r0,0x78(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x78` state word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this` must point at a writable object.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn set_state_800cfb54(this: usize) {
    let obj800cfb9c = Obj800cfb9c::at(this);
    obj800cfb9c.set_state(0);
}

/// Word `+0x4` = `2` setter.
///
/// # Original (untabled)
/// - Address: `0x800d0bf0`, extent 12 bytes (`0x800d0bf0..0x800d0bfc`).
/// - Terminator: `bclr 20,0` at `0x800d0bf8`; no `functions.tsv` row.
/// - Data word: `0x802f11ac` holds this address.
/// - Observed: `li r0,2` / `stw r0,0x4(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x4` word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this + 0x4` must be writable.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn set_unk_4_800d0bf0(this: usize) {
    let obj800d0fe0 = Obj800d0fe0::at(this);
    obj800d0fe0.set_unk_4(2);
}

/// `1.0f` small-data float getter (`lfs f1; blr` leaf).
///
/// # Original (untabled)
/// - Address: `0x800d3270`, extent 8 bytes (`0x800d3270..0x800d3278`).
/// - Terminator: `bclr 20,0` at `0x800d3274`; no `functions.tsv` row.
/// - Data word: constant read at `0x8042ca34` (`r2 - 0x664C`), value
///   `0x3f800000` (`1.0f`); the pointer table word `0x80317de8` holds this address.
/// - Observed: `lfs f1,0xffff99b4(r2)` / `blr`.
///
/// # Returns
/// `1.0f` in `f1`.
///
/// # Safety
/// The fixed small-data word at `0x8042ca34` must be readable.
///
/// # Confidence
/// high - both instructions and the constant value are literal.
pub unsafe fn get_global_8042ca34_800d3270() -> f32 {
    crate::platform::read_f32(0x8042_ca34)
}


/// Word `+0x8` = `0` setter.
///
/// # Original (untabled)
/// - Address: `0x800dcb50`, extent 12 bytes (`0x800dcb50..0x800dcb5c`).
/// - Terminator: `bclr 20,0` at `0x800dcb58`; no `functions.tsv` row.
/// - Data word: `0x803190d4` holds this address.
/// - Observed: `li r0,0` / `stw r0,0x8(r3)` / `blr`.
///
/// # Arguments
/// - `this`: object whose `+0x8` word is overwritten.
///
/// # Returns
/// Nothing; `r3` still holds `this`.
///
/// # Safety
/// `this + 0x8` must be writable.
///
/// # Confidence
/// high - the three instructions are literal.
pub unsafe fn remocon_mng_d_connect_d_extension_initialize_state_none(this: usize) {
    let obj800dca00 = Obj800dca00::at(this);
    obj800dca00.set_unk_8(0);
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800c74c0`, extent 16 bytes (`0x800c74c0..0x800c74d0`).
/// - Terminator: `bcctr 20,0` at `0x800c74cc`; no `functions.tsv` row.
/// - Data word: `0x80316c30` and `0x80316c60` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x18`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot18_800c74c0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x1c`.
///
/// # Original (untabled)
/// - Address: `0x800c74d0`, extent 16 bytes (`0x800c74d0..0x800c74e0`).
/// - Terminator: `bcctr 20,0` at `0x800c74dc`; no `functions.tsv` row.
/// - Data word: `0x80316c34` and `0x80316c64` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x1c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x1c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot1c_800c74d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x800c74e0`, extent 16 bytes (`0x800c74e0..0x800c74f0`).
/// - Terminator: `bcctr 20,0` at `0x800c74ec`; no `functions.tsv` row.
/// - Data word: `0x80316c38` and `0x80316c68` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x20`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x20`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot20_800c74e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x800c74f0`, extent 16 bytes (`0x800c74f0..0x800c7500`).
/// - Terminator: `bcctr 20,0` at `0x800c74fc`; no `functions.tsv` row.
/// - Data word: `0x80316c3c` and `0x80316c6c` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x24`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x24`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot24_800c74f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800c7500`, extent 16 bytes (`0x800c7500..0x800c7510`).
/// - Terminator: `bcctr 20,0` at `0x800c750c`; no `functions.tsv` row.
/// - Data word: `0x80316c40` and `0x80316c70` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x28`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot28_800c7500(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x2c`.
///
/// # Original (untabled)
/// - Address: `0x800c7510`, extent 16 bytes (`0x800c7510..0x800c7520`).
/// - Terminator: `bcctr 20,0` at `0x800c751c`; no `functions.tsv` row.
/// - Data word: `0x80316c44` and `0x80316c74` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x2c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x2c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot2c_800c7510(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x800dc980`, extent 16 bytes (`0x800dc980..0x800dc990`).
/// - Terminator: `bcctr 20,0` at `0x800dc98c`; no `functions.tsv` row.
/// - Data word: `0x80318ea8` and `0x80318ed8` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x10`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_800dc980(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x800dcf10`, extent 16 bytes (`0x800dcf10..0x800dcf20`).
/// - Terminator: `bcctr 20,0` at `0x800dcf1c`; no `functions.tsv` row.
/// - Data word: `0x80318f48` and `0x80318f78` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x10`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_800dcf10(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x0c`.
///
/// # Original (untabled)
/// - Address: `0x800dcf20`, extent 16 bytes (`0x800dcf20..0x800dcf30`).
/// - Terminator: `bcctr 20,0` at `0x800dcf2c`; no `functions.tsv` row.
/// - Data word: `0x80318ea4` and `0x80318ed4` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x0c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x0c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_800dcf20(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x800dcf30`, extent 16 bytes (`0x800dcf30..0x800dcf40`).
/// - Terminator: `bcctr 20,0` at `0x800dcf3c`; no `functions.tsv` row.
/// - Data word: `0x80318eac` and `0x80318edc` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x14`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x14`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot14_800dcf30(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x2c`.
///
/// # Original (untabled)
/// - Address: `0x800dcf40`, extent 16 bytes (`0x800dcf40..0x800dcf50`).
/// - Terminator: `bcctr 20,0` at `0x800dcf4c`; no `functions.tsv` row.
/// - Data word: `0x80318ec4` and `0x80318ef4` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x2c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x2c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot2c_800dcf40(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x0c`.
///
/// # Original (untabled)
/// - Address: `0x800dcf50`, extent 16 bytes (`0x800dcf50..0x800dcf60`).
/// - Terminator: `bcctr 20,0` at `0x800dcf5c`; no `functions.tsv` row.
/// - Data word: `0x80318f44` and `0x80318f74` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x0c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x0c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_800dcf50(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x800dcf60`, extent 16 bytes (`0x800dcf60..0x800dcf70`).
/// - Terminator: `bcctr 20,0` at `0x800dcf6c`; no `functions.tsv` row.
/// - Data word: `0x80318f4c` and `0x80318f7c` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x14`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x14`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot14_800dcf60(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x800dcf70`, extent 16 bytes (`0x800dcf70..0x800dcf80`).
/// - Terminator: `bcctr 20,0` at `0x800dcf7c`; no `functions.tsv` row.
/// - Data word: `0x80318f60` and `0x80318f90` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x28`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot28_800dcf70(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x2c`.
///
/// # Original (untabled)
/// - Address: `0x800dcf80`, extent 16 bytes (`0x800dcf80..0x800dcf90`).
/// - Terminator: `bcctr 20,0` at `0x800dcf8c`; no `functions.tsv` row.
/// - Data word: `0x80318f64` and `0x80318f94` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x2c`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x2c`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot2c_800dcf80(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x800dd140`, extent 16 bytes (`0x800dd140..0x800dd150`).
/// - Terminator: `bcctr 20,0` at `0x800dd14c`; no `functions.tsv` row.
/// - Data word: `0x80318eb8` and `0x80318ee8` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x20`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x20`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot20_800dd140(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// `lwzu r12,0x18(r3)` this-adjusting thunk to vtable slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x800dd150`, extent 16 bytes (`0x800dd150..0x800dd160`).
/// - Terminator: `bcctr 20,0` at `0x800dd15c`; no `functions.tsv` row.
/// - Data word: `0x80318ebc` and `0x80318eec` hold this address.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object; the sub-object at `this + 0x18` is the receiver.
///
/// # Returns
/// The `r3` left by slot `+0x24`, forwarded untyped as `u32`.
///
/// # Safety
/// `this + 0x18` must hold a readable vtable with a function at `+0x24`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot24_800dd150(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches member slot `+0x1C` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DD160`; extent `0x800DD160..0x800DD170` (16 B, four
///   instructions), ending at the `bcctr 20,0` at `0x800DD16C`.
/// - Data word `0x80318F54` = `0x800DD160`; the same slot block
///   `0x80318F4C..0x80318F64` names `0x800DCF60`, `0x800DCB40`, `0x800DCF70`
///   and `0x800DCF80`.
/// - Ghidra: none - no `functions.tsv` row for `0x800DD160`.
/// - Observed: `85830018 lwzu r12,0x18(r3)` (`r3 += 0x18`, `r12 = [r3]`);
///   `818C001C lwz r12,0x1C(r12)`; `7D8903A6 mtspr ctr,r12`;
///   `4E800420 bcctr 20,0` (`bctr`). No frame, nothing saved, `r4..r10`
///   untouched.
///
/// # Arguments
/// - `this`: object whose `+0x18` word is a polymorphic member's vtable.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged by the tail branch.
///
/// # Side effects
/// One virtual tail call with receiver `this + 0x18`.
///
/// # Safety
/// `this + 0x18` must be readable and hold a table whose `+0x1C` entry accepts
/// the member as receiver.
///
/// # Confidence
/// high - four literal instructions; the slot index is the literal `0x1C`.
pub unsafe fn dispatch_member18_vslot1c_800dd160(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dd160::at(table);
    let slot = table_view.unk_1c() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x20` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DD170`; extent `0x800DD170..0x800DD180` (16 B), `bcctr 20,0`
///   at `0x800DD17C`.
/// - Data word `0x80318F58` = `0x800DD170` (slot block `0x80318F4C..0x80318F64`).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0020 lwz r12,0x20(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x20` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot20_800dd170(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dd170::at(table);
    let slot = table_view.unk_20() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x24` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DD180`; extent `0x800DD180..0x800DD190` (16 B), `bcctr 20,0`
///   at `0x800DD18C`.
/// - Data word `0x80318F5C` = `0x800DD180` (last of the three thunks in the
///   `0x80318F50` run).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0024 lwz r12,0x24(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x24` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot24_800dd180(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dd180::at(table);
    let slot = table_view.unk_24() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x28` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DDE70`; extent `0x800DDE70..0x800DDE80` (16 B), `bcctr 20,0`
///   at `0x800DDE7C`; a zero word precedes it at `0x800DDE6C`.
/// - Data word `0x80319300` = `0x800DDE70`; in the thunk run
///   `0x803192E8..0x80319304` every entry's offset in the run equals the slot
///   it dispatches.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0028 lwz r12,0x28(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x28` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot28_800dde70(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dde70::at(table);
    let slot = table_view.unk_28() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x18` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DDE80`; extent `0x800DDE80..0x800DDE90` (16 B), `bcctr 20,0`
///   at `0x800DDE8C`.
/// - Data word `0x803192F0` = `0x800DDE80` (offset `+0x18` in the
///   `0x803192E8..0x80319304` run, matching the slot it dispatches).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0018 lwz r12,0x18(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x18` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot18_800dde80(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dde80::at(table);
    let slot = table_view.unk_18() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x10` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DDE90`; extent `0x800DDE90..0x800DDEA0` (16 B), `bcctr 20,0`
///   at `0x800DDE9C`.
/// - Data word `0x803192E8` = `0x800DDE90`; first thunk of the run
///   `0x803192E8..0x80319304` whose entries name `0x800DDE90`, `0x800DE360`,
///   `0x800DDE80`, `0x800DE460`, `0x800DE470`, `0x800DDE70`, `0x800DE370`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0010 lwz r12,0x10(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x10` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot10_800dde90(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800dde90::at(table);
    let slot = table_view.unk_10() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x14` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DE360`; extent `0x800DE360..0x800DE370` (16 B), `bcctr 20,0`
///   at `0x800DE36C`.
/// - Data word `0x803192EC` = `0x800DE360` (offset `+0x14` in the thunk run,
///   matching the slot it dispatches).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0014 lwz r12,0x14(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x14` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot14_800de360(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800de360::at(table);
    let slot = table_view.unk_14() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x2C` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DE370`; extent `0x800DE370..0x800DE380` (16 B), `bcctr 20,0`
///   at `0x800DE37C`.
/// - Data word `0x80319304` = `0x800DE370`; last word of the thunk run, followed
///   by the two zero words at `0x80319308`/`0x8031930C`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C002C lwz r12,0x2C(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x2C` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot2c_800de370(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800de370::at(table);
    let slot = table_view.unk_2c() as usize;
    platform::call1(slot, member as u32)
}

/// Clears the word the caller passes in `r4`.
///
/// # Original (untabled)
/// - Address `0x800DE3E0`; extent `0x800DE3E0..0x800DE3EC` (12 B), `bclr 20,0`
///   at `0x800DE3E8`, then the zero word `0x800DE3EC`.
/// - Data word `0x80319348` = `0x800DE3E0`; the run also names
///   `0x800DE450` (`0x803192F4`) and `0x800DE3F0`/`0x800DE410`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38000000 li r0,0`; `90040000 stw r0,0(r4)`;
///   `4E800020 bclr 20,0`. `r3` is neither read nor written.
///
/// # Arguments
/// - `_this`: slot receiver arriving in `r3`, unused by the body.
/// - `slot`: word cleared through `r4`.
///
/// # Returns
/// Nothing; `r3` passes straight back to the caller.
///
/// # Safety
/// `slot` must be a writable, word-aligned address.
///
/// # Confidence
/// high - three literal instructions.
pub unsafe fn clear_word_800de3e0(_this: usize, slot: usize) {
    platform::write_u32(slot, 0);
}

/// Tail-dispatches member slot `+0x20` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DE460`; extent `0x800DE460..0x800DE470` (16 B), `bcctr 20,0`
///   at `0x800DE46C`.
/// - Data word `0x803192F8` = `0x800DE460` (offset `+0x20` in the thunk run,
///   matching the slot it dispatches).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0020 lwz r12,0x20(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x20` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot20_800de460(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800de460::at(table);
    let slot = table_view.unk_20() as usize;
    platform::call1(slot, member as u32)
}

/// Tail-dispatches member slot `+0x24` on the subobject at `this + 0x18`.
///
/// # Original (untabled)
/// - Address `0x800DE470`; extent `0x800DE470..0x800DE480` (16 B), `bcctr 20,0`
///   at `0x800DE47C`.
/// - Data word `0x803192FC` = `0x800DE470` (offset `+0x24` in the thunk run,
///   matching the slot it dispatches).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `85830018 lwzu r12,0x18(r3)`; `818C0024 lwz r12,0x24(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x18` must hold a table pointer with a callable `+0x24` entry.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn dispatch_member18_vslot24_800de470(this: usize) -> u32 {
    let member = this + 0x18;
    let table = platform::read_u32(member) as usize;
    let table_view = Obj800de470::at(table);
    let slot = table_view.unk_24() as usize;
    platform::call1(slot, member as u32)
}

/// Stores five single-precision arguments at `this + 0x14..0x24`.
///
/// # Original (untabled)
/// - Address `0x800E33A0`; extent `0x800E33A0..0x800E33B8` (24 B, six
///   instructions), ending at the `bclr 20,0` at `0x800E33B4`; two zero words
///   follow at `0x800E33B8`/`0x800E33BC`.
/// - Data word `0x8031B030` = `0x800E33A0`; the run `0x8031B028..0x8031B03C`
///   names `0x800E3600`, `0x800E32F0`, `0x800E33A0`, `0x800E33C0`,
///   `0x800E3550`, `0x800E35C0`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `D0230014 stfs f1,0x14(r3)`; `D0430018 stfs f2,0x18(r3)`;
///   `D063001C stfs f3,0x1C(r3)`; `D0830020 stfs f4,0x20(r3)`;
///   `D0A30024 stfs f5,0x24(r3)`; `4E800020 bclr 20,0`. No frame.
///
/// # Arguments
/// - `this`: object receiving the five floats.
/// - `a`, `b`, `c`, `d`, `e`: values forwarded in `f1..f5`.
///
/// # Returns
/// Nothing; the guest never writes `r3`.
///
/// # Safety
/// `this + 0x14` through `+0x27` must be writable.
///
/// # Confidence
/// high - the five stores and their displacements are literal.
pub unsafe fn store_five_floats_800e33a0(this: usize, a: f32, b: f32, c: f32, d: f32, e: f32) {
    let obj800e33c0_fields = Obj800e33c0Fields::at(this);
    obj800e33c0_fields.set_unk_14(a);
    obj800e33c0_fields.set_unk_18(b);
    obj800e33c0_fields.set_unk_1c(c);
    obj800e33c0_fields.set_unk_20(d);
    obj800e33c0_fields.set_unk_24(e);
}

/// Constant-`1` slot: answers `1` without touching any argument.
///
/// # Original (untabled)
/// - Address `0x800F6DF0`; extent `0x800F6DF0..0x800F6DF8` (8 B), `bclr 20,0`
///   at `0x800F6DF4`; zero words at `0x800F6DEC` and `0x800F6DF8`/
///   `0x800F6DFC` separate it from the identical trio at `0x800F6E00`,
///   `0x800F6E10` and `0x800F6E20`.
/// - Data word `0x8031BEB0` = `0x800F6DF0`; neighbours `0x8031BEAC`
///   (`0x8006CA60`) and `0x8031BEB4` (`0x8001D1B0`).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38600001 li r3,1`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `1`.
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_1_800f6df0() -> u32 {
    1
}

/// Tail-dispatches slot `+0x88` of the actor virtual base at `this + 0x60`.
///
/// `lwz r12,0x60(r3)` fetches the embedded base pointer, `lwz r12,0x88(r12)`
/// its slot, and the `bcctr` jumps there with `this` (not the base) as
/// receiver; `r4..r10` pass through untouched.
///
/// # Original (untabled)
/// - Address `0x800F7AD0`; extent `0x800F7AD0..0x800F7AE0` (16 B), `bcctr 20,0`
///   at `0x800F7ADC`; a zero word precedes it at `0x800F7ACC`.
/// - Data word `0x802F33E0` = `0x800F7AD0`, in a handler list delimited by
///   `0xFFFFFFFF` words (`0x802F33DC`, `0x802F33E8`) and followed by
///   `0x800F7A50` at `0x802F33EC`; the entry is case data, not a vtable slot.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `81830060 lwz r12,0x60(r3)`; `818C0088 lwz r12,0x88(r12)`;
///   `7D8903A6 mtspr ctr,r12`; `4E800420 bcctr 20,0`. No frame.
///
/// # Arguments
/// - `this`: actor whose `+0x60` word is the virtual base pointer.
///
/// # Returns
/// The slot's `r3`, forwarded unchanged.
///
/// # Safety
/// `this + 0x60` must be readable and point at a table whose `+0x88` entry
/// takes `this` as its receiver.
///
/// # Confidence
/// high - four literal instructions; only the actor role of `+0x60` is
/// inferred (the neighbouring `0x800F7AE0` body uses the same `+0x60` base).
pub unsafe fn dispatch_table_vslot88_800f7ad0(this: usize) -> u32 {
    let obj800f7ad0 = Obj800f7ad0::at(this);
    let table = obj800f7ad0.unk_60() as usize;
    let table_view = Obj800f7ad0Table::at(table);
    let slot = table_view.unk_88() as usize;
    platform::call1(slot, this as u32)
}

/// Constant-`646` slot: an entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1A0`; extent `0x800FD1A0..0x800FD1A8` (8 B), `bclr 20,0`
///   at `0x800FD1A4`.
/// - Data word `0x8031C190` = `0x800FD1A0`; the table runs `0x8031C18C`
///   (`0x800F95EC`) then `646, 647, 650, 648, 649, 651, 652` and `653, 653,
///   -1` at `0x8031C1A8..0x8031C1B4` - the ids are not in numeric order.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38600286 li r3,646`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `646` (`0x286`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_646_800fd1a0() -> u32 {
    646
}

/// Constant-`647` slot: second entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1A8`; extent `0x800FD1A8..0x800FD1B0` (8 B), `bclr 20,0`
///   at `0x800FD1AC`.
/// - Data word `0x8031C194` = `0x800FD1A8`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38600287 li r3,647`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `647` (`0x287`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_647_800fd1a8() -> u32 {
    647
}

/// Constant-`650` slot: third entry of the id table at `0x8031C190`, out of
/// numeric order.
///
/// # Original (untabled)
/// - Address `0x800FD1B0`; extent `0x800FD1B0..0x800FD1B8` (8 B), `bclr 20,0`
///   at `0x800FD1B4`.
/// - Data word `0x8031C198` = `0x800FD1B0`; the next entry is `648`, so the
///   order is deliberate, not an id sequence.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `3860028A li r3,650`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `650` (`0x28A`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_650_800fd1b0() -> u32 {
    650
}

/// Constant-`648` slot: fourth entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1B8`; extent `0x800FD1B8..0x800FD1C0` (8 B), `bclr 20,0`
///   at `0x800FD1BC`.
/// - Data word `0x8031C19C` = `0x800FD1B8`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38600288 li r3,648`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `648` (`0x288`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_648_800fd1b8() -> u32 {
    648
}

/// Constant-`649` slot: fifth entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1C0`; extent `0x800FD1C0..0x800FD1C8` (8 B), `bclr 20,0`
///   at `0x800FD1C4`.
/// - Data word `0x8031C1A0` = `0x800FD1C0`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `38600289 li r3,649`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `649` (`0x289`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_649_800fd1c0() -> u32 {
    649
}

/// Constant-`651` slot: sixth entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1C8`; extent `0x800FD1C8..0x800FD1D0` (8 B), `bclr 20,0`
///   at `0x800FD1CC`.
/// - Data word `0x8031C1A4` = `0x800FD1C8`.
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `3860028B li r3,651`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `651` (`0x28B`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_651_800fd1c8() -> u32 {
    651
}

/// Constant-`652` slot: seventh entry of the id table at `0x8031C190`.
///
/// # Original (untabled)
/// - Address `0x800FD1D0`; extent `0x800FD1D0..0x800FD1D8` (8 B), `bclr 20,0`
///   at `0x800FD1D4`.
/// - Data word `0x8031C1A8` = `0x800FD1D0`; the untargeted rest of the table
///   holds `0x800FD1D8` (`653`), `0x800FD1E0` (`653`) and `0x800FD1E8` (`-1`).
/// - Ghidra: none - no `functions.tsv` row.
/// - Observed: `3860028C li r3,652`; `4E800020 bclr 20,0`. No frame, no reads.
///
/// # Arguments
/// None; `r3..r10` are ignored.
///
/// # Returns
/// `652` (`0x28C`).
///
/// # Safety
/// None - the body touches no memory.
///
/// # Confidence
/// high - two literal instructions.
pub unsafe fn return_652_800fd1d0() -> u32 {
    652
}

/// Returns the constant `653` (`0x28D`).
///
/// Two-word stub reached through a function-pointer table; it loads `r3` and
/// returns, so every argument register is ignored.
///
/// # Original (untabled)
/// - Address: `0x800FD1D8`
/// - Extent: `0x800FD1D8..0x800FD1E0` (8 bytes: `li r3,653`; `blr`).
/// - Terminator: `blr` at `0x800FD1DC`.
/// - Data-word site: `0x8031C1AC`, slot 4 of the table at `0x8031C1A0`
///   (`800FD1C0, 800FD1C8, 800FD1D0, 800FD1D8, 800FD1E0`).
/// - Observed: `3860028d` / `4e800020`; `0x800FD1E0` repeats this body.
///
/// # Returns
/// `653` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_653_800fd1d8() -> u32 {
    653
}

/// Returns the constant `653` (`0x28D`); byte-for-byte twin of
/// [`return_653_800fd1d8`] reached from the next table slot.
///
/// # Original (untabled)
/// - Address: `0x800FD1E0`
/// - Extent: `0x800FD1E0..0x800FD1E8` (8 bytes: `li r3,653`; `blr`).
/// - Terminator: `blr` at `0x800FD1E4`.
/// - Data-word site: `0x8031C1B0`, slot 5 of the table at `0x8031C1A0`.
/// - Observed: `3860028d` / `4e800020`.
///
/// # Returns
/// `653` in `r3`.
///
/// # Confidence
/// high - identical word pair to `0x800FD1D8`.
pub unsafe fn return_653_800fd1e0() -> u32 {
    653
}
