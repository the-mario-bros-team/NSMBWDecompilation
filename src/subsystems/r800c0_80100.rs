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

use crate::platform::{self, read_u32, write_u32};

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
pub unsafe fn fn_800d8020(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800d8540(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let member = this.wrapping_add(0x14);
        write_u32(member as usize, 0x8032_9958);
        platform::call1(0x8016_D4B0, member);
        if member != 0 {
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
pub unsafe fn fn_800dbc00(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dc090(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dc190(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dd000(this: u32, other: u32) -> u32 {
    let t = this as usize;
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        write_u32(t + 0x0C, other);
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
pub unsafe fn fn_800dda70(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800ddbc0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8032_92C8);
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
pub unsafe fn fn_800e4db0() -> u32 {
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
pub unsafe fn fn_800e4de0() -> u32 {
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
pub unsafe fn fn_800e4e10() -> u32 {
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
pub unsafe fn fn_800e6310(this: u32, kind: u32, arg: u32) -> u32 {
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
pub unsafe fn fn_800e68b0(this: u32, arg4: u32, kind: u32, arg6: u32) -> u32 {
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
pub unsafe fn fn_800c1010(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800c7330(this: u32, other: u32) -> u32 {
    if crate::game::bases::vmethod0(other as usize, 0x0C) == 0 {
        write_u32(this as usize + 0x0C, other);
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
pub unsafe fn fn_800c88c0(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800cc350(this: u32) -> u32 {
    platform::call1(0x800C_C390, this);
    let volume = platform::read_f32(this as usize + 0x10);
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
pub unsafe fn fn_800cc580(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dc350(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800ee250(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800ee2b0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        let base = this as usize;
        write_u32(base, 0x8032_BBB8);
        let items = read_u32(base + 0xB64);
        if items != 0 {
            let count = read_u32(base + 0xB68);
            let mut i = 0u32;
            while i < count {
                let entry = read_u32(items as usize + i as usize * 4);
                platform::call1(0x800F_1AA0, entry);
                i += 1;
            }
            platform::call1(0x802B_9280, items);
        }
        let child = read_u32(base + 0xBF4);
        if child != 0 {
            crate::game::bases::vmethod1(child as usize, 8, 1);
        }
        platform::call4(
            0x802D_CA98,
            this.wrapping_add(0xC8),
            0x800F_E3D0,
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
pub unsafe fn fn_800e9fd0(holder: u32, this: u32) -> u32 {
    crate::runtime::cpp::fn_802dcbfc(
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
pub unsafe fn fn_800f2620(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800f6e30(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A340, this.wrapping_add(0x158), 0xFFFF_FFFF);
        platform::call2(0x8016_A780, this.wrapping_add(0x13C), 0xFFFF_FFFF);
        platform::call2(0x800F_2770, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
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
pub unsafe fn fn_800fe2a0(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dcdc0() {}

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
pub unsafe fn fn_800ddfb0() {}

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
pub unsafe fn fn_800ddfc0() {}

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
pub unsafe fn fn_800ddfe0() {}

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
pub unsafe fn fn_800ddff0() {}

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
pub unsafe fn fn_800de010() {}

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
pub unsafe fn fn_800de270() {}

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
pub unsafe fn fn_800de280() {}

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
pub unsafe fn fn_800df750() {}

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
pub unsafe fn fn_800e4730() {}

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
pub unsafe fn fn_800e4790() {}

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
pub unsafe fn fn_800e5370() {}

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
pub unsafe fn fn_800e9cf0() {}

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
pub unsafe fn fn_800e9d00() {}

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
pub unsafe fn fn_800e9d90() {}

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
pub unsafe fn fn_800e9da0() {}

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
pub unsafe fn fn_800e9dc0() {}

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
pub unsafe fn fn_800e9dd0() {}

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
pub unsafe fn fn_800e9df0() {}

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
pub unsafe fn fn_800e9e00() {}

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
pub unsafe fn fn_800e9ee0() {}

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
pub unsafe fn fn_800e9fa0() {}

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
pub unsafe fn fn_800e9fb0() {}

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
pub unsafe fn fn_800e9fc0() {}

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
pub unsafe fn fn_800f2610() {}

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
pub unsafe fn fn_800c70c0() {}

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
pub unsafe fn fn_800c7120() {}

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
pub unsafe fn fn_800c7180() {}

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
pub unsafe fn fn_800c71e0() {}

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
pub unsafe fn fn_800cb070() {}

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
pub unsafe fn fn_800cb220() {}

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
pub unsafe fn fn_800cc570() {}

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
pub unsafe fn fn_800cc5e0() {}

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
pub unsafe fn fn_800cc690() {}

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
pub unsafe fn fn_800cc710() {}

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
pub unsafe fn fn_800cc860() {}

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
pub unsafe fn fn_800cfbc0() {}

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
pub unsafe fn fn_800cfbd0() {}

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
pub unsafe fn fn_800d4780() {}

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
pub unsafe fn fn_800d5060() {}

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
pub unsafe fn fn_800d79e0() {}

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
pub unsafe fn fn_800d79f0() {}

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
pub unsafe fn fn_800d7a90() {}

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
pub unsafe fn fn_800d7aa0() {}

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
pub unsafe fn fn_800d7b00() {}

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
pub unsafe fn fn_800d7b10() {}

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
pub unsafe fn fn_800daf30() {}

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
pub unsafe fn fn_800db120() {}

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
pub unsafe fn fn_800dbbf0() {}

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
pub unsafe fn fn_800dc6e0() {}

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
pub unsafe fn fn_800dca10() {}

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
pub unsafe fn fn_800dcb60() {}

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
pub unsafe fn fn_800dcc90() {}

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
pub unsafe fn fn_800c7520(holder: u32, object: u32) -> u32 {
    crate::runtime::cpp::fn_802dcbfc(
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
pub unsafe fn fn_800cc5f0(this: u32, deleting: i32) -> u32 {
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

/// Same `0x8016A030` destructor + optional free as [`fn_800cc5f0`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800CC6A0`; reached from the
///   data word at `0x8031777C`.
/// - Address: `0x800CC6A0`, extent `100` bytes, ending at the `bclr 20,0` at
///   `0x800CC700`.
/// - Table: slot `0` of the 7-word vtable run at `0x8031777C` (word at
///   `0x8031777C`), the vtable's deleting destructor.
/// - Observed: the [`fn_800cc5f0`] shape with three dead `beq` tests between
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
/// high - identical to the literal [`fn_800cc5f0`] body except that one more
/// dead `beq` block matches the deeper inline base chain.
pub unsafe fn fn_800cc6a0(this: u32, deleting: i32) -> u32 {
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

/// Same `0x8016A030` destructor + optional free as [`fn_800cc6a0`].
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
/// high - the instruction sequence matches [`fn_800cc6a0`] with only the
/// displacement to the shared epilogue differing.
pub unsafe fn fn_800cc720(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Builds the four corners of the `+4` box into the original's `r1 + 8` stack
/// array. Shared by [`fn_800cc9a0`] and [`fn_800ccb40`].
///
/// The centre is at `+4`/`+8`/`+0xC`, the half-extent at `+0x10`, and the
/// `r2-0x6708` scale multiplies the extent. The original writes twelve floats
/// at `r1+8..+0x34`; `GuestLocal::at_frame(0x08, ..)` keeps that slot so the
/// callee sees the original's frame.
///
/// # Safety
/// `this` must be readable through `+0x10`.
unsafe fn box_corners(this: u32) -> platform::GuestLocal<[f32; 12]> {
    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x6708);
    let x = platform::read_f32(this as usize + 0x04);
    let y = platform::read_f32(this as usize + 0x08);
    let z = platform::read_f32(this as usize + 0x0C);
    let half = platform::read_f32(this as usize + 0x10) * scale;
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
pub unsafe fn fn_800cc9a0(this: u32) -> u32 {
    let corners = box_corners(this);
    platform::call2(
        0x800C_B080,
        platform::read_u32(this as usize + 0x18),
        corners.as_mut_ptr() as u32,
    );
    platform::call1(0x800C_B5B0, platform::read_u32(this as usize + 0x14));
    1
}

// ---------------------------------------------------------------------------
// 0x800CCB40 - vtable slot 1: gate on 0x800CD250, then the same corners
// ---------------------------------------------------------------------------

/// Returns `1` early when `0x800CD250(this)` is zero, otherwise runs the same
/// corner build and writers as [`fn_800cc9a0`].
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
///   `0x800CB5B0` pair of [`fn_800cc9a0`] and also ends with `li r3,1`.
///
/// # Arguments
/// - `this`: same record as [`fn_800cc9a0`] (`r3`), also passed to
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
pub unsafe fn fn_800ccb40(this: u32) -> u32 {
    if platform::call1(0x800C_D250, this) != 0 {
        let corners = box_corners(this);
        platform::call2(
            0x800C_B080,
            platform::read_u32(this as usize + 0x18),
            corners.as_mut_ptr() as u32,
        );
        platform::call1(0x800C_B5B0, platform::read_u32(this as usize + 0x14));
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
pub unsafe fn fn_800ccc40(this: u32, owner: u32, texture_index: u32) -> u32 {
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
    write_u32(this as usize + 0x1C, spline);
    let node = alloc(0x0C);
    let record = if node != 0 {
        platform::call1(0x800C_B470, node)
    } else {
        0
    };
    write_u32(this as usize + 0x18, record);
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
pub unsafe fn fn_800dbc60(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800dc2e0(this: u32, deleting: i32) -> u32 {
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
///   Byte-identical to the staged [`fn_800dd000`].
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
/// and [`fn_800dd000`] is the same byte sequence at `0x800DD000`.
pub unsafe fn fn_800dcf90(this: u32, object: u32) -> u32 {
    if crate::game::bases::vmethod0(object as usize, 0x0C) == 0 {
        write_u32(this as usize + 0x0C, object);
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
pub unsafe fn fn_800dd190(holder: u32, object: u32) -> u32 {
    crate::runtime::cpp::fn_802dcbfc(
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
/// are literal; [`fn_800d8020`] is the same shape at `0x800D8020`.
pub unsafe fn fn_800dd830(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800dd8c0(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800de380(this: u32, other: u32) -> u32 {
    let accepted = crate::game::bases::vmethod0(other as usize, 0x0C);
    if accepted != 0 {
        write_u32((this + 0x0C) as usize, other);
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
pub unsafe fn fn_800de480(interface: u32, object: u32) -> u32 {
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
pub unsafe fn fn_800de8b0(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800e3550(this: u32, source: u32, scale: f32) {
    let mut out = platform::GuestLocal::new([0f32; 2]);
    let vtable = read_u32(source as usize);
    let method = read_u32((vtable + 0x14) as usize);
    platform::call2(method as usize, out.as_mut_ptr() as u32, source);
    platform::write_f32(this as usize, out[0]);
    platform::write_f32((this + 4) as usize, out[1]);
    platform::write_f32((this + 8) as usize, scale);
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
pub unsafe fn fn_800e3600(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_800ea5a0(this: u32, text: u32) -> u32 {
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
pub unsafe fn fn_800f3500(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        write_u32(this as usize, 0x8032_BE20);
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
pub unsafe fn fn_800db4a0(this: u32, arg4: u32, first: u32, second: u32) {
    write_u32((this + 4) as usize, arg4);
    let mut pair_a = platform::GuestLocal::at_frame(
        0x10,
        [
            platform::read_f32(first as usize),
            platform::read_f32(first as usize + 4),
        ],
    );
    let mut pair_b = platform::GuestLocal::at_frame(
        8,
        [
            platform::read_f32(second as usize),
            platform::read_f32(second as usize + 4),
        ],
    );
    platform::call3(
        0x800D_B590,
        this,
        pair_a.as_mut_ptr() as u32,
        pair_b.as_mut_ptr() as u32,
    );
    let vtable = read_u32(this as usize) as usize;
    let slot = read_u32(vtable + 0x0C) as usize;
    platform::call1(slot, this);
    let x = platform::read_f32((this + 0x24) as usize);
    let y = platform::read_f32((this + 0x28) as usize);
    let xx = platform::fmuls(x as f64, x as f64);
    let yy = platform::fmuls(y as f64, y as f64);
    let sum = platform::fadds(xx as f64, yy as f64);
    let length = crate::platform::guest_fn!(0x802B_E470, fn(f32) -> f32)(sum);
    platform::write_f32((this + 0x34) as usize, length);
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
pub unsafe fn fn_800dece0(this: u32, arg4: u32, desc: u32) {
    if read_u32((desc + 8) as usize) != 0 {
        platform::write_u32((this + 0x10) as usize, 0x2020_2020);
        let source = read_u32((desc + 0x0C) as usize);
        let length = platform::call1(0x802D_C69C, source);
        let count = if length > 4 { 4 } else { length };
        platform::call3(0x8000_4364, this.wrapping_add(0x10), source, count);
    } else {
        let target = read_u32(this as usize);
        let vtable = read_u32(target as usize) as usize;
        let slot = read_u32(vtable + 0x0C) as usize;
        let value = platform::call3(slot, target, arg4, read_u32((this + 0x10) as usize));
        let index = read_u32((this + 0x0C) as usize);
        let capacity = read_u32((this + 8) as usize);
        if index < capacity {
            let base = read_u32((this + 4) as usize);
            platform::write_u32((base + (index << 2)) as usize, value);
            platform::write_u32((this + 0x0C) as usize, index + 1);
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
pub unsafe fn fn_800e2410(_this: u32, object: u32, index: u32, value: u32) {
    let entry = read_u32(0x802F_2FA8usize + index as usize * 4);
    platform::call4(0x800B_3540, object, entry, value, 0);
    let manager = read_u32(0x8042_A1C8usize);
    if manager != 0 {
        let record = read_u32(manager.wrapping_add(0x11E8) as usize);
        if record != 0 {
            let offset = read_u32(0x8035_4E60usize + value as usize * 4) << 2;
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
pub unsafe fn fn_800e3710() -> u32 {
    let table = platform::call1(
        0x800E_3640,
        platform::read_u8(0x8042_A068usize) as u32,
    );
    let mut outer = 0u32;
    let mut offset = 0u32;
    loop {
        let count = platform::read_u16(table as usize) as u32;
        if outer >= count {
            return 1;
        }
        let entry = read_u32((table + 4) as usize).wrapping_add(offset);
        if platform::read_u16(entry as usize) == 3 {
            let count = platform::read_u16((entry + 2) as usize) as i32;
            let data = read_u32((entry + 4) as usize);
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
pub unsafe fn fn_800e78e0(this: u32, object: u32, name: u32, mode: u32) {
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
pub unsafe fn fn_800e7970(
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
pub unsafe fn fn_800e8d30(this: u32) {
    let token = crate::platform::guest_fn!(0x8016_A5D0, fn() -> u32)();
    if read_u32((this + 0x14) as usize) != token {
        let base = read_u32((this + 0x1C) as usize);
        let count = read_u32((this + 0x20) as usize);
        let mut node = read_u32((this + 0x24) as usize);
        let end = base.wrapping_add(count);
        let mut index = 0u32;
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
pub unsafe fn fn_800daf20() {}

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
pub unsafe fn fn_800dbf40() {}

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
pub unsafe fn fn_800dfdcc() {}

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
pub unsafe fn fn_800e35f8() {}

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
pub unsafe fn fn_800e37c0() {}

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
pub unsafe fn fn_800e82c0() {}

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
pub unsafe fn fn_800e901c() {}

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
pub unsafe fn fn_800eb5bc() {}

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
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, offset and constant (`16.0`, `0.0`) is literal; the
/// three helpers' roles are inferred from their identical `(this, pair, flag)`
/// shape and the shared `+0x50`/`+0x54` pair.
pub unsafe fn fn_800c5080(this: u32, step: f32) {
    let x = platform::read_f32(this as usize + 0x40);
    let y = platform::read_f32(this as usize + 0x44);
    let halfword = platform::read_u16(this as usize + 0x64);
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32));
    clock(this, step);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = platform::read_f32(this as usize + 0x38);
        let dy = platform::read_f32(this as usize + 0x3C);
        platform::write_f32(this as usize + 0x40, x);
        platform::write_f32(this as usize + 0x44, y);
        platform::write_u16(this as usize + 0x64, halfword);
        platform::write_f32(this as usize + 0x38, -dx);
        platform::write_f32(this as usize + 0x3C, -dy);
        return;
    }
    let angle = platform::read_u16(this as usize + 0x64) as i16;
    if angle < 0 {
        let px = platform::read_f32(this as usize + 0x50);
        let py = platform::read_f32(this as usize + 0x54);
        let nx = px + step - 16.0;
        let ny = py - step + 16.0;
        platform::write_f32(this as usize + 0x38, 0.0);
        platform::write_f32(this as usize + 0x3C, platform::read_f32(this as usize + 0x60));
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4D50, this, pair.as_ptr() as u32, 1);
    } else if angle >= 0x4000 {
        let value = platform::read_f32(this as usize + 0x60);
        platform::write_f32(this as usize + 0x38, -value);
        platform::write_f32(this as usize + 0x3C, 0.0);
        platform::call3(0x800C_4E50, this, this.wrapping_add(0x50), 1);
    }
}

/// Same `+0x64` direction/step state as [`fn_800c5080`], but the bands are
/// shifted by `0x8000` and the two helpers receive flag `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800C52E0`.
/// - Address: `0x800C52E0`, extent 296 bytes, ending at the `bclr 20,0` at
///   `0x800C5404`; two zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v05.tsv`; no data word
///   names it.
/// - Observed: same prologue and `0x800C4F50`/`0x800C18B0` pair as
///   [`fn_800c5080`]. Non-zero again swaps `+0x40`/`+0x44` and negates the
///   direction. Zero tests `(angle + 0x8000)` as a halfword: below zero (the
///   non-negative angles) negates `+0x60` into `+0x3C`, writes `0.0` to
///   `+0x38` and calls `0x800C4E50(this, this+0x50, 0)`; the other side is a
///   no-op unless `angle + 0x4000` is non-negative, where it calls
///   `0x800C4D50(this, &pair, 0)` after the same `16.0` shift.
///
/// # Arguments
/// * `this` - state object (`r3`) whose `+0x38..+0x64` fields are updated.
/// * `step` - step distance (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - literal branches and constants; the `0x8000`/`0x4000` bands are
/// transcribed exactly, not normalised.
pub unsafe fn fn_800c52e0(this: u32, step: f32) {
    let x = platform::read_f32(this as usize + 0x40);
    let y = platform::read_f32(this as usize + 0x44);
    let halfword = platform::read_u16(this as usize + 0x64);
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32));
    clock(this, step);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = platform::read_f32(this as usize + 0x38);
        let dy = platform::read_f32(this as usize + 0x3C);
        platform::write_f32(this as usize + 0x40, x);
        platform::write_f32(this as usize + 0x44, y);
        platform::write_u16(this as usize + 0x64, halfword);
        platform::write_f32(this as usize + 0x38, -dx);
        platform::write_f32(this as usize + 0x3C, -dy);
        return;
    }
    let angle = platform::read_u16(this as usize + 0x64) as i16;
    if angle.wrapping_add(-0x8000) >= 0 {
        if angle.wrapping_add(0x4000) < 0 {
            return;
        }
        let px = platform::read_f32(this as usize + 0x50);
        let py = platform::read_f32(this as usize + 0x54);
        let nx = px + step - 16.0;
        let ny = py - step + 16.0;
        platform::write_f32(this as usize + 0x38, platform::read_f32(this as usize + 0x60));
        platform::write_f32(this as usize + 0x3C, 0.0);
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4D50, this, pair.as_ptr() as u32, 0);
    } else {
        let value = platform::read_f32(this as usize + 0x60);
        platform::write_f32(this as usize + 0x38, 0.0);
        platform::write_f32(this as usize + 0x3C, -value);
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
///   [`fn_800c5080`] when the second call is non-zero. Zero uses
///   `(angle + 0x4000)`: below zero calls `0x800C4C50(this, &pair, 0)` with
///   the pair at `r1+0x10`; at or above zero, negative angles do nothing and
///   non-negative angles write `0.0`/`+0x60`, shift `+0x50` by `step` and
///   `16.0`, and call `0x800C4B50(this, &pair, 0)` with the pair at `r1+8`.
///
/// # Arguments
/// * `this` - state object (`r3`) whose `+0x38..+0x64` fields are updated.
/// * `step` - step distance (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - literal branches, stack slots and constants; the helper roles are
/// inferred from the shared `(this, pair, flag)` shape.
pub unsafe fn fn_800c5410(this: u32, step: f32) {
    let x = platform::read_f32(this as usize + 0x40);
    let y = platform::read_f32(this as usize + 0x44);
    let halfword = platform::read_u16(this as usize + 0x64);
    let clock = crate::platform::guest_fn!(0x800C_4F50usize, fn(u32, f32));
    clock(this, step);
    if platform::call1(0x800C_18B0, this) != 0 {
        let dx = platform::read_f32(this as usize + 0x38);
        let dy = platform::read_f32(this as usize + 0x3C);
        platform::write_f32(this as usize + 0x40, x);
        platform::write_f32(this as usize + 0x44, y);
        platform::write_u16(this as usize + 0x64, halfword);
        platform::write_f32(this as usize + 0x38, -dx);
        platform::write_f32(this as usize + 0x3C, -dy);
        return;
    }
    let angle = platform::read_u16(this as usize + 0x64) as i16;
    if angle.wrapping_add(0x4000) < 0 {
        let py = platform::read_f32(this as usize + 0x54);
        let value = platform::read_f32(this as usize + 0x60);
        let ny = py - step + 16.0;
        platform::write_f32(this as usize + 0x38, value);
        platform::write_f32(this as usize + 0x3C, 0.0);
        let pair = platform::GuestLocal::at_frame(0x10, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, platform::read_f32(this as usize + 0x50));
        platform::write_f32(pair.as_ptr() as usize + 4, ny);
        platform::call3(0x800C_4C50, this, pair.as_ptr() as u32, 0);
    } else if angle >= 0 {
        let px = platform::read_f32(this as usize + 0x50);
        let value = platform::read_f32(this as usize + 0x60);
        let nx = px + step - 16.0;
        platform::write_f32(this as usize + 0x38, 0.0);
        platform::write_f32(this as usize + 0x3C, value);
        let pair = platform::GuestLocal::at_frame(0x08, [0u32; 2]);
        platform::write_f32(pair.as_ptr() as usize, nx);
        platform::write_f32(pair.as_ptr() as usize + 4, platform::read_f32(this as usize + 0x54));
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
pub unsafe fn fn_800c8cc0(this: u32, name: u32) -> u32 {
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
        platform::write_u32(this as usize + 0x84, this.wrapping_add(0xAC));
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
pub unsafe fn fn_800cae70(this: u32, flag: u32) {
    platform::call3(0x801C_5570, 0x80, 0, 4);
    platform::write_f32(0xCC00_8000, platform::read_f32(this as usize));
    platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 4));
    platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 8));
    if flag == 0 {
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x0C));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x10));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x14));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x18));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x1C));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x20));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x24));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x28));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x2C));
    } else {
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x0C));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x10));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x14));
        platform::write_f32(0xCC00_8000, 0.0);
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x18));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x1C));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x20));
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, 1.0);
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x24));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x28));
        platform::write_f32(0xCC00_8000, platform::read_f32(this as usize + 0x2C));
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
pub unsafe fn fn_800cb810(this: u32) {
    let _ = crate::game::bases::vmethod0(this as usize, 0x20);
    let first = platform::call1(0x802D_2F20, 0);
    let second = platform::call1(0x802D_2F80, 1);
    let child = platform::read_u32(this as usize + 0x0C);
    let value = platform::read_f32(this as usize + 0x10);
    let byte = platform::read_u8(this as usize + 0x14);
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
pub unsafe fn fn_800cdec0() {}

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
pub unsafe fn fn_800d0030(this: u32, index: u32, arg2: u32, arg3: u32) {
    if platform::read_u8(this as usize + 0x18) != 0 {
        return;
    }
    let base = platform::read_u32(0x8042_9E98);
    let record_address = base.wrapping_add(index.wrapping_mul(944));
    let record = if platform::read_u32(record_address as usize + 0x2C) == 0 {
        0
    } else {
        record_address
    };
    let source = platform::call2(0x8008_E3D0, record, arg2);
    platform::write_u32(this as usize + 0x04, platform::read_u32(source as usize + 0x04));
    platform::write_u32(this as usize, platform::read_u32(source as usize));
    platform::write_u32(this as usize + 0x0C, platform::read_u32(source as usize + 0x0C));
    platform::write_u32(this as usize + 0x08, platform::read_u32(source as usize + 0x08));
    platform::write_u32(this as usize + 0x10, platform::read_u32(source as usize + 0x10));
    platform::write_u8(this as usize + 0x09, index as u8);
    platform::write_u8(this as usize + 0x0A, arg2 as u8);
    platform::write_u8(this as usize + 0x18, 1);
    platform::write_u8(this as usize + 0x1A, 0);
    platform::write_u8(this as usize + 0x19, 1);
    platform::write_u16(this as usize + 0x1C, 0);
    platform::write_u32(this as usize + 0x20, arg3);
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
///   `0x8042A440`, marks `this+0x1A = 1`, sets `0x8042900C = 3`, and calls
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
pub unsafe fn fn_800d0100(this: u32) {
    let flags = platform::read_u8(0x8042_9CF8);
    platform::write_u8(0x8042_9CF8, flags | 0x0F);
    let scene = platform::read_u32(0x8042_A204);
    let controller = platform::read_u32(0x8042_A1C8);
    let mode_byte = platform::read_u8(controller as usize + 0x120C);
    if scene == 4 {
        let _ = platform::call1(0x800B_0DB0, 1);
    } else {
        let _ = platform::call1(0x800B_0DB0, platform::read_u32(this as usize + 0x20));
    }
    if platform::read_u8(this as usize + 0x12) != 0 {
        platform::write_u32(0x8042_900C, 0);
        let _ = platform::call3(
            0x8010_2690,
            mode_byte as u32,
            platform::read_u8(0x8042_A24E) as u32,
            0,
        );
        return;
    }
    let index = platform::read_u8(this as usize + 0x09);
    let base = platform::read_u32(0x8042_9E98);
    let record_address = base.wrapping_add((index as u32).wrapping_mul(944));
    let record = if platform::read_u32(record_address as usize + 0x2C) == 0 {
        0
    } else {
        record_address
    };
    let found = platform::call2(0x8008_E3D0, record, platform::read_u8(this as usize + 0x0A) as u32);
    let found_byte = platform::read_u8(found as usize + 0x0D);
    if platform::read_u8(controller as usize + 0x120E) as u32 == index as u32 {
        if found_byte as u32 == platform::read_u8(controller as usize + 0x120F) as u32 {
            platform::write_u32(this as usize + 0x14, 2);
        } else {
            platform::write_u32(this as usize + 0x14, 1);
        }
    } else {
        platform::write_u32(this as usize + 0x14, 0);
    }
    let active = platform::call2(0x8008_E5C0, record, found_byte as u32) & 0xFF;
    let _ = platform::call1(0x8006_A240, active);
    let low = platform::call2(0x8008_E5F0, record, found_byte as u32);
    let _ = platform::call1(0x8006_A260, low & 0x0F);
    let slot = platform::read_u32(0x8042_A440);
    let _ = platform::call2(0x8019_D470, slot, (low & 0x0F) << 28);
    platform::write_u8(this as usize + 0x1A, 1);
    let packed = (platform::read_u8(this as usize + 0x0A) as u32 & !0x0F00)
        | (((platform::read_u8(this as usize + 0x09) & 0x0F) as u32) << 8);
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
pub unsafe fn fn_800d03a0(_this: u32, vector: u32, kind: u32, mode: u32, arg: u32) {
    let node = platform::call1(0x802B_9210, 36);
    if node != 0 {
        platform::write_u32(node as usize, 0);
        platform::write_u32(node as usize + 0x04, 0);
        platform::write_u32(node as usize + 0x08, node);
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
        platform::write_f32(node as usize + 0x0C, platform::read_f32(vector as usize));
        platform::write_f32(node as usize + 0x10, platform::read_f32(vector as usize + 4));
        platform::write_f32(node as usize + 0x14, platform::read_f32(vector as usize + 8));
        platform::write_u16(node as usize + 0x20, kind as u16);
        platform::write_u32(node as usize + 0x18, selector);
        platform::write_u32(node as usize + 0x1C, arg);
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
///   bit 2 of `this+0x18` is clear it ORs in bit 0, writes `1` to
///   `0x80429CF8`, and clears bit 2. It then reads a 12-byte descriptor from
///   `0x802F1198 + (this+0x04)*12`, keeps it on the original stack slot
///   `r1+8`, and — only when all three words are non-zero — calls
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
pub unsafe fn fn_800d0a70(this: u32) {
    if platform::call1(0x800B_3B20, 0) != 0 {
        return;
    }
    let mut flags = platform::read_u8(this as usize + 0x18);
    if flags & 0x04 == 0 {
        flags |= 0x01;
        platform::write_u8(0x8042_9CF8, 1);
        flags &= 0xFB;
        platform::write_u8(this as usize + 0x18, flags);
    }
    let index = platform::read_u32(this as usize + 0x04);
    let entry = 0x802F_1198u32.wrapping_add(index.wrapping_mul(12));
    let words = [
        platform::read_u32(entry as usize),
        platform::read_u32(entry as usize + 4),
        platform::read_u32(entry as usize + 8),
    ];
    if words.iter().all(|&word| word != 0) {
        let descriptor = platform::GuestLocal::at_frame(0x08, words);
        let _ = crate::runtime::cpp::fn_802dcbfc(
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
pub unsafe fn fn_800d8960(this: u32, index: u32, flags: u32, arg: u32) {
    if flags & 0x02 != 0 {
        let entry = platform::read_u32(0x8032_8D58u32.wrapping_add(index.wrapping_mul(4)) as usize);
        let mut offset = 0u32;
        for slot in 0..4u32 {
            if platform::call1(0x8006_10E0, slot) != 0 {
                let base = platform::read_u32(0x8042_A028);
                let record = platform::read_u32(base.wrapping_add(offset).wrapping_add(4) as usize);
                let present = platform::read_u8(record as usize + 0x55);
                if present != 0 {
                    let object = platform::read_u32(record as usize + 0x04);
                    let table = platform::read_u32(0x8037_7C88u32.wrapping_add(object.wrapping_mul(4)) as usize);
                    let call = crate::platform::guest_fn!(0x802B_C9A0usize, fn(u32, u32, u32, f32));
                    call(
                        table,
                        platform::read_u32(entry as usize + 4),
                        arg,
                        platform::read_f32(entry as usize),
                    );
                }
            }
            offset += 4;
        }
    }
    if flags & 0x01 != 0 {
        let entry = platform::read_u32(0x8032_8D38u32.wrapping_add(index.wrapping_mul(4)) as usize);
        platform::write_f32(this as usize + 0x14, platform::read_f32(entry as usize));
        let second = platform::read_f32(entry as usize + 4);
        platform::write_f32(this as usize + 0x18, second);
        platform::write_f32(this as usize + 0x18, second * 2.0);
        platform::write_f32(this as usize + 0x1C, platform::read_f32(entry as usize + 8));
        platform::write_f32(this as usize + 0x20, platform::read_f32(entry as usize + 0x0C));
        platform::write_f32(this as usize + 0x24, platform::read_f32(entry as usize + 0x10));
        platform::write_u8(this as usize + 0x38, 1);
    }
    platform::write_u8(this as usize + 0x39, 0xFF);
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
pub unsafe fn fn_800c0010(this: u32, arg4: u32, f1: f32, f2: f32, f3: f32) {
    platform::write_f32((this + 0x1C0) as usize, f3);
    platform::write_f32((this + 0x1C4) as usize, f3);
    platform::write_f32((this + 0x1C8) as usize, f3);

    let manager = platform::read_u32(0x8042_A038);
    let created = platform::call3(
        0x800D_F180,
        manager.wrapping_add(4),
        0x8031_6670,
        0x8031_6658,
    );
    platform::write_u32(this as usize, created);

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
pub unsafe fn fn_800c06c0(this: u32) {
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
    let value = platform::read_u32((this + 0x12C) as usize);
    let scale = if (value as i32) < 2 {
        0.0
    } else {
        value.wrapping_sub(2) as f32
    };
    platform::write_f32((this + 0x124) as usize, scale);
}