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
//! `work/phase15/lane-P9.md`. Bodies call their callees at the original
//! addresses, so no signature can drift.

use crate::platform::{self, write_u32};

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
