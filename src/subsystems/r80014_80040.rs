//! Staging lane `0x80014000..0x80040000` - translated code promoted, none left.
//!
//! # What this file is
//!
//! This was the extraction lane for every function whose **entry address** is
//! in `0x80014000..0x80040000` of `sys/main.dol` (image base `0x80004000`).
//! Extraction lanes exist so parallel translators can work by address without
//! symbols; they are not reader-facing. On 2026-11-01 all 20 functions that
//! this lane had translated were promoted, by moving them, into the semantic
//! `ui` modules:
//!
//! | Cluster | Original entries | Destination |
//! |---|---|---|
//! | `pointGet` coin pop-up | `0x80014F10`, `0x80014FF0`, `0x80015160`, `0x800151D0` | [`crate::ui::hud`] |
//! | `batteryInfo` warning scene | `0x80015D60..0x80016870` (12 entries) | [`crate::ui::hud`] |
//! | `errorInfo` warning scene | `0x80016F70..0x800175C0` (4 entries) | [`crate::ui::hud`] |
//! | NW4R `lyt` primitives shared by all three | `0x80004244`/`0x8000423C` SDA anchors, `0x800C8xxx`/`0x800C9xxx` callees | [`crate::ui::lyt`] |
//!
//! **No promoted function definitions remain here.** The file is kept because
//! `src/subsystems/mod.rs` still declares the module. Phase 1.5 untabled
//! `main.dol` starts are appended below as staging bodies (see the section at
//! the end of this header); they are not promoted code, so they stay in this
//! range lane until their subsystem is understood.
//!
//! `pointGet`/`batteryInfo`/`errorInfo` were the only clusters in this lane
//! with strong string evidence (`*.brlyt`, `*.brlan`, `*.arc`). Their ledger
//! rows now point at `src/ui/hud.rs` and `src/ui/lyt.rs`.
//!
//! # Still staged in this range (not translated, not classified)
//!
//! These neighbours were identified by string evidence but have no translation
//! yet, so they remain first-pass next targets rather than promoted code. Sizes
//! and priorities come from `docs/COVERAGE_r80014_80040.md`:
//!
//! | Address | Size | Why it is interesting |
//! |---|---:|---|
//! | `0x80015C10` | 208 B | Coin motion/fade used by `fn_80015160`; removes the only `partial` |
//! | `0x80015780` | 216 B | Coin bounce tick, uses `r2` float `0.08` at `0x8042B1C0` |
//! | `0x80016A80` | 1012 B | `dWarningBattery_c` state table (5 `StateID_*` strings) |
//! | `0x80016430` | 596 B | `batteryInfo` per-frame update |
//! | `0x800174C0` | 256 B | Error window open animation (7-argument call, `0x10`-byte stack buffer) |
//! | `0x80017630` | 736 B | Remaining `errorInfo` state-machine body |
//! | `0x80018330` | 2168 B | `dWarningErrorInfo_c` state table (11 `StateID_*` strings) |
//! | `0x80018F20` | 352 B | `extensionControllerNunchuk` layout scene |
//! | `0x80019560` | 824 B | `dWarningNunchuk_c` state table |
//! | `0x8001B470` | 272 B | `wipeCircle` transition scene |
//!
//! Once translated, each belongs with its HUD/lyt peers: warning and info
//! windows in `ui/hud.rs`, transition wipes and menus in `ui/menu.rs`.
//!
//! # See also
//!
//! - `docs/COVERAGE_r80014_80040.md` - counts, verified tables and open
//!   questions for this range.
//! - [`crate::ui::hud`] - the three reconstructed scenes.
//! - [`crate::ui::lyt`] - the layout/animation primitives they use.
//!
//! # Phase 1.5 staging (untabled `main.dol` starts)
//!
//! The bodies below are pointer-table targets with no `functions.tsv` row, so
//! they are transcribed here rather than promoted. They keep their
//! `# Original (untabled)` block, their `fn_<address>` names and no ledger row
//! or generated adapter.

use crate::platform::{self, read_u32, write_u32};

/// Splits a two-part name at `':'` and installs the second part through the
/// `+0x20` virtual method.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800142A0`.
/// - Address: `0x800142A0`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80014324`.
/// - Table: slot `5` of `0x802FF644` (word at `0x802FF658`), role unknown.
/// - Observed: `bl 0x802E1C40(object, ':')`; on a hit the split point moves one
///   past the colon; `lwz r12,0(r30)`/`lwz r12,0x20(r12)`/`bcctr 20,0` calls the
///   container; `bl 0x802E1C40` on that result; then
///   `bl 0x802E1AB4(result+1, split)` and a `1`/`0` return.
///
/// # Arguments
/// * `this` - container whose virtual slot `+0x20` supplies the name.
/// * `object` - string searched for `':'`.
///
/// # Returns
/// `1` when `0x802E1AB4` returned zero, otherwise `0`.
///
/// # Safety
/// `this` must carry a valid vtable and `object` must be a live C string.
///
/// # Confidence
/// medium - the colon search, virtual slot, split bias and boolean return are
/// literal; the meaning of the two string halves is inferred.
pub unsafe fn fn_800142a0(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + 0x20) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

/// Destroys the object through `0x8016A030` and releases its allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800149C0`.
/// - Address: `0x800149C0`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x80014A1C`.
/// - Table: slot `0` of `0x802FF698` (word at `0x802FF698`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body (with two redundant repeated
///   tests on the same `cr0`), `bl 0x8016A030(this, 0)`, then
///   `cmpi cr0,31,r31,0` branches on `LT` before `bl 0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be the object `0x8016A030` expects and must carry an
/// allocation that `0x802B9280` releases.
///
/// # Confidence
/// medium - the guards, call and sign test are literal; the callee's destructor
/// contract is unidentified.
pub unsafe fn fn_800149c0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this as u32, 0);
        if flags >= 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Releases the object through `0x802B9280` when the delete flag is
/// non-negative.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80015E40`.
/// - Address: `0x80015E40`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x80015E7C`.
/// - Table: slot `0` of `0x802FFB68` (word at `0x802FFB68`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` and `cmpi cr0,4,r4,0`; only when `r3 != 0`
///   and `r4 >= 0` does `bl 0x802B9280(this)` run; `mr r3,r31` returns `this`.
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `flags` - `r4`; a negative value skips the release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an allocation owned by `0x802B9280`'s allocator.
///
/// # Confidence
/// high - the two tests and the single guarded call are literal; only the
/// meaning of the flag word is inferred.
pub unsafe fn fn_80015e40(this: usize, flags: i32) -> u32 {
    if this != 0 && flags >= 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Admits an object through its `+0x0C` virtual method and stores it at
/// `this + 0x0C`.
///
/// Same shape as [`fn_80012780`](crate::subsystems::r80005_80014::fn_80012780).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800168B0`.
/// - Address: `0x800168B0`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x8001690C`.
/// - Table: slot `1` of `0x802FFB50` (word at `0x802FFB54`), role unknown.
/// - Observed: `lwz r12,0(r31)`/`lwz r12,0x0C(r12)`, `r3 = r31` and
///   `bcctr 20,0`; on a non-zero result `stw r31,0x0C(r30)` and
///   `addi r3,r30,4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container whose `+0x0C` word receives the object.
/// * `object` - candidate object; its vtable slot `+0x0C` decides.
///
/// # Returns
/// `this + 4` when admitted, otherwise `0`.
///
/// # Safety
/// `object` must carry a valid vtable at `+0`, and `this` must be writable at
/// `+0x0C`.
///
/// # Confidence
/// medium - the vtable slot, store and both returns are literal; the predicate's
/// meaning is inferred from the admission shape.
pub unsafe fn fn_800168b0(this: usize, object: u32) -> u32 {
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
// Lane P2 (s02, `0x8002xxxx`) note: the definitions below were found by wave
// 226 as function starts with no `functions.tsv` row. They never get a ledger
// row; each carries `# Original (untabled)` and stays here until a subsystem
// owner promotes it. See `work/phase15/lane-P2.md`.

use crate::runtime::cpp::{fn_802dcbfc, Descriptor};

// ---------------------------------------------------------------------------
// 0x8002C790 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002C790`.
/// - Address: `0x8002C790`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8002C7E4`; two zero words follow.
/// - Table: slot `0` of `0x80303ECC` (word at `0x80303ECC`), an 11-slot
///   function table.
/// - Observed: `cmpi r3,0` + `bc 12,2` skip the whole body for a null `this`;
///   `li r4,0` + `bl 0x8015F800` run the destructor; `cmpi r31,0` + `bc 4,1`
///   keep the free from running for a non-positive `flag`; `mr r3,r30` +
///   `bl 0x802B9280` free the object; `mr r3,r30` returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, the two calls, the positive-flag guard and the return
/// of `r30` are literal.
pub unsafe fn fn_8002c790(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8002EBB0 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002EBB0`.
/// - Address: `0x8002EBB0`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8002EC04`; two zero words follow.
/// - Table: slot `0` of `0x80304434` (word at `0x80304434`), an 11-slot
///   function table.
/// - Observed: the same sequence as [`fn_8002c790`] - null guard, destructor
///   `0x8015F800(this, 0)`, `flag > 0` guard, `0x802B9280(this)`, return `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`fn_8002c790`] at a different
/// vtable slot.
pub unsafe fn fn_8002ebb0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80030E30 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80030E30`.
/// - Address: `0x80030E30`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x80030E84`; two zero words follow.
/// - Table: slot `0` of `0x803048BC` (word at `0x803048BC`), an 11-slot
///   function table.
/// - Observed: null guard, destructor `0x8015F800(this, 0)`, positive-`flag`
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`fn_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`fn_8002c790`] at a different
/// vtable slot.
pub unsafe fn fn_80030e30(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80032E30 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80032E30`.
/// - Address: `0x80032E30`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x80032E84`; two zero words follow.
/// - Table: slot `0` of `0x80304D7C` (word at `0x80304D7C`), an 11-slot
///   function table.
/// - Observed: null guard, destructor `0x8015F800(this, 0)`, positive-`flag`
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`fn_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`fn_8002c790`] at a different
/// vtable slot.
pub unsafe fn fn_80032e30(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80036330 - deleting destructor over 0x80095130 / 0x80162920
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object through the game heap.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80036330`.
/// - Address: `0x80036330`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x80036384`; two zero words follow.
/// - Table: slot `16` of `0x80307588` (word at `0x803075C8`), a 166-slot table
///   also named by `src/game/player.rs`.
/// - Observed: null guard `cmpi r3,0` + `bc 12,2`; `li r4,0` + `bl 0x80095130`
///   run this class's destructor; `cmpi r31,0` + `bc 4,1` guard the release;
///   `mr r3,r30` + `bl 0x80162920` free through the heap word at `0x80377C48`;
///   `mr r3,r30` returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the guards, both call targets and the return of `r30` are literal;
/// the heap used by `0x80162920` is read inside that callee.
pub unsafe fn fn_80036330(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8009_5130, this as u32, 0);
        if flag > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8003C630 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003C630`.
/// - Address: `0x8003C630`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8003C684`; two zero words follow.
/// - Table: slot `0` of `0x80305E94` (word at `0x80305E94`), an 11-slot
///   function table.
/// - Observed: null guard, destructor `0x8015F800(this, 0)`, positive-`flag`
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`fn_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`fn_8002c790`] at a different
/// vtable slot.
pub unsafe fn fn_8003c630(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8003D830 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003D830`.
/// - Address: `0x8003D830`, extent `88` bytes, ending at the `bclr 20,0` at
///   `0x8003D884`; two zero words follow.
/// - Table: slot `0` of `0x80306358` (word at `0x80306358`), an 11-slot
///   function table.
/// - Observed: null guard, destructor `0x8015F800(this, 0)`, positive-`flag`
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`fn_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`fn_8002c790`] at a different
/// vtable slot.
pub unsafe fn fn_8003d830(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80037D80 - compare the tails of two ':'-separated paths
// ---------------------------------------------------------------------------

/// Compares the tails of two `:`-separated paths and returns `true` when equal.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037D80`.
/// - Address: `0x80037D80`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x80037E04`; two zero words follow.
/// - Table: slot `5` of `0x80305914` (word at `0x80305928`), an 11-slot
///   function table.
/// - Observed: `mr r31,r4` keeps the path; `li r4,0x3A` + `bl 0x802E1C40`
///   find its last `:` and `bc 12,2` skips `addi r31,r3,1` when there is none;
///   `lwz r12,0(r30)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0` call virtual slot `+0x20` for this object's path, then
///   `bl 0x802E1C40` on it, `addi r3,r3,1`, `mr r4,r31` and
///   `bl 0x802E1AB4` compare the tails; the body returns `1` when equal and
///   `0` otherwise.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its path string (r3).
/// * `path` - candidate path string (r4).
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Confidence
/// high - the same instruction sequence is already translated as
/// [`crate::bosses::boss::fn_8009ab80`]; every branch and call is literal.
pub unsafe fn fn_80037d80(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x8002CAE0 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002CAE0`.
/// - Address: `0x8002CAE0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8002CB0C`; the `+0x18` sibling follows immediately.
/// - Table: slot `8` of `0x80303E98` (word at `0x80303EB8`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3` keeps the object; `mr r3,r4` makes the second
///   argument the receiver; `addi r12,r5,12` loads the descriptor;
///   `bl 0x802DCBFC` dispatches it; `ori r0,r0,0` is a nop; the epilogue
///   restores `r0`/`r1` and returns the dispatcher's `r3`.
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
/// the meaning of the two arguments comes from the existing `0x800408C0`
/// sibling in [`crate::runtime::cpp`].
pub unsafe fn fn_8002cae0(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80031150 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80031150`.
/// - Address: `0x80031150`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8003117C`; the `+0x18` sibling follows immediately.
/// - Table: slot `8` of `0x80304888` (word at `0x803048A8`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`fn_8002cae0`].
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the existing `0x800408C0` sibling.
pub unsafe fn fn_80031150(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80033150 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80033150`.
/// - Address: `0x80033150`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8003317C`; the `+0x18` sibling follows immediately.
/// - Table: slot `8` of `0x80304D48` (word at `0x80304D68`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`fn_8002cae0`].
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the existing `0x800408C0` sibling.
pub unsafe fn fn_80033150(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80035640 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80035640`.
/// - Address: `0x80035640`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8003566C`; the `+0x18` sibling follows immediately.
/// - Table: slot `8` of `0x803052B0` (word at `0x803052D0`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`fn_8002cae0`].
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the existing `0x800408C0` sibling.
pub unsafe fn fn_80035640(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x800368A0 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800368A0`.
/// - Address: `0x800368A0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800368CC`; the `+0x18` sibling follows immediately.
/// - Table: slot `8` of `0x80305678` (word at `0x80305698`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`fn_8002cae0`].
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the existing `0x800408C0` sibling.
pub unsafe fn fn_800368a0(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80040890 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040890`.
/// - Address: `0x80040890`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800408BC`; the `+0x18` sibling [`crate::runtime::cpp::fn_800408c0`]
///   follows immediately.
/// - Table: slot `8` of `0x80306998` (word at `0x803069B8`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`fn_8002cae0`]. The
///   `+0x18` sibling is [`crate::runtime::cpp::fn_800408c0`].
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the existing `0x800408C0` sibling.
pub unsafe fn fn_80040890(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ===========================================================================
// Lane P1 (s01, `work/phase15/slices/s01.tsv`) - wipe-scene slots,
// deleting destructors, chain walkers and member forwarders
// ===========================================================================
//
// The 15 bodies below cover the distinct shapes among the 28 s01 candidates
// (the two wipe descriptor twins delegate to the reviewed wipeDokan body).
// The other 13 are verified starts but word-for-word (or, for the chain
// walkers, shape-for-shape) twins of an address written here; they are
// deferred so each shape has one reviewed transcription in this lane.

// ---------------------------------------------------------------------------
// 0x8001BB10 / 0x8001BB50 - wipeCircle slots 3 and 4
// ---------------------------------------------------------------------------

/// Arms the `wipeCircle` fade-in phase and selects state record `0`.
///
/// The shared phase helper moves `+0x04` from `0` to `2` and clears the frame
/// counter at `+0x0C`; only when it fires is the class's own state selector at
/// `+0x1BC` set to `0`. This is the `wipeCircle` sibling of
/// [`crate::ui::hud::d285_arm_fade_in`], which writes `+0x1B4` instead.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001BB10`.
/// - Address: `0x8001BB10`, extent `56` bytes, ending at the `bclr 20,0` at
///   `0x8001BB48`; one zero word follows.
/// - Table: slot `3` of the `0x80301244` method array (word at `0x80301250`),
///   the `wipeCircle` vtable body (`VT_WIPE_CIRCLE` header `0x8030123C`).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `bl 0x8016DD20`; `cmpi cr0,3,r3,0`;
///   `bc 12,2` skips; `li r0,0`; `stw r0,0x1BC(r31)`; epilogue; `blr`.
///
/// # Arguments
/// * `this` - live `wipeCircle` scene whose `+0x04`/`+0x0C`/`+0x1BC` are
///   writable.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be the scene class `0x8016DD20` expects, with a writable
/// `+0x1BC`.
///
/// # Confidence
/// high - the guarded store and the phase-helper call are literal; only the
/// field role is inferred from the neighbouring `wipeDokan`/`wipeKuppa` bodies.
pub unsafe fn fn_8001bb10(this: usize) {
    if crate::ui::lyt::fn_8016dd20(this) {
        platform::write_u32(this + 0x1BC, 0);
    }
}

/// Arms the `wipeCircle` fade-out phase and selects state record `2`.
///
/// Same body as [`fn_8001bb10`] through the `+0x04 -> 3` helper; the selector
/// at `+0x1BC` is written as `2`. It is the `wipeCircle` sibling of
/// [`crate::ui::hud::d285_arm_fade_out`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001BB50`.
/// - Address: `0x8001BB50`, extent `56` bytes, ending at the `bclr 20,0` at
///   `0x8001BB88`; one zero word follows.
/// - Table: slot `4` of the `0x80301244` method array (word at `0x80301254`),
///   the `wipeCircle` vtable body.
/// - Observed: `bl 0x8016DD50`; on a non-zero answer `li r0,2` and
///   `stw r0,0x1BC(r31)`; the prologue and epilogue are identical to
///   [`fn_8001bb10`].
///
/// # Arguments
/// * `this` - live `wipeCircle` scene whose `+0x04`/`+0x0C`/`+0x1BC` are
///   writable.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`fn_8001bb10`].
///
/// # Confidence
/// high - only the immediate (`2`) and the helper address differ from
/// [`fn_8001bb10`].
pub unsafe fn fn_8001bb50(this: usize) {
    if crate::ui::lyt::fn_8016dd50(this) {
        platform::write_u32(this + 0x1BC, 2);
    }
}

// ---------------------------------------------------------------------------
// 0x8001BE80 / 0x8001C430 / 0x8001C950 - wipe descriptor state handler 1
// ---------------------------------------------------------------------------

/// wipeDokan descriptor handler 1: advances the wipe state from the layout
/// phase.
///
/// The animation query `0x800C9610(this + 0x14, -1)` gates the body: a
/// non-zero answer returns immediately. Otherwise the virtual `+0x10` phase
/// getter runs; phase `2` selects `+0x04 = 1`, sets bit 0 of `+0x08` and clears
/// bit 0 of the target scene's `+0xBB`; any other phase selects `+0x04 = 0`
/// and sets bit 1 of `+0x08`. Both paths finish with `+0x1B4 = 3`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001BE80`.
/// - Address: `0x8001BE80`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x8001BF18`; one zero word follows.
/// - Table: slot `0` of `0x802EE084` (word at `0x802EE084`), the third word of
///   descriptor 1 in the `wipeDokan` state table `0x802EE070`.
/// - Observed: `li r4,-1`; `addi r3,r3,0x14`; `bl 0x800C9610`; `bc 4,2`
///   returns on a non-zero answer; `lwz r12,0(r31)` / `lwz r12,0x10(r12)` /
///   `bcctr 20,0`; `cmpi r3,2`; `bc 4,2` selects the else arm; the phase-2 arm
///   stores `+0x04 = 1`, sets `+0x08 |= 1`, clears the low bit at
///   `[[this+0x1AC]+0xBB]` via `rlwinm 0,24,30`; the else arm stores
///   `+0x04 = 0` and sets `+0x08 |= 2`; both reach `li r0,3` /
///   `stw r0,0x1B4(r31)`.
///
/// # Arguments
/// * `this` - wipeDokan scene with the layout at `+0x14`, flags at `+0x08`, a
///   live `+0x1AC` target object and the state word at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x14` must be a running layout, `this + 0x1AC` a live object and
/// both `+0x08` and `+0x1B4` writable.
///
/// # Confidence
/// medium - every branch, store and call is literal; the `+0x08` bit meanings
/// are inferred from the two arms, and the `+0x10` slot is assumed to be the
/// layout phase getter.
pub unsafe fn fn_8001be80(this: usize) {
    if platform::call2(0x800C_9610, (this + 0x14) as u32, 0xFFFF_FFFF) != 0 {
        return;
    }
    let vtable = platform::read_u32(this) as usize;
    let get_phase = platform::read_u32(vtable + 0x10) as usize;
    if platform::call1(get_phase, this as u32) == 2 {
        platform::write_u32(this + 0x04, 1);
        platform::write_u8(this + 0x08, platform::read_u8(this + 0x08) | 0x01);
        let target = platform::read_u32(this + 0x1AC) as usize;
        platform::write_u8(target + 0xBB, platform::read_u8(target + 0xBB) & 0xFE);
    } else {
        platform::write_u32(this + 0x04, 0);
        platform::write_u8(this + 0x08, platform::read_u8(this + 0x08) | 0x02);
    }
    platform::write_u32(this + 0x1B4, 3);
}

/// wipeKuppa descriptor handler 1: same body as [`fn_8001be80`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C430`.
/// - Address: `0x8001C430`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x8001C4C8`; one zero word follows.
/// - Table: slot `0` of `0x802EE0AC` (word at `0x802EE0AC`), the third word of
///   descriptor 1 in the `wipeKuppa` state table `0x802EE098`.
/// - Observed: word-for-word equal to [`fn_8001be80`] apart from the
///   `bl 0x800C9610` displacement.
///
/// # Arguments
/// * `this` - wipeKuppa scene with the same layout contract.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`fn_8001be80`].
///
/// # Confidence
/// high - identical instruction stream.
pub unsafe fn fn_8001c430(this: usize) {
    fn_8001be80(this);
}

/// wipeMario descriptor handler 1: same body as [`fn_8001be80`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C950`.
/// - Address: `0x8001C950`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x8001C9E8`; one zero word follows.
/// - Table: slot `0` of `0x802EE0D4` (word at `0x802EE0D4`), the third word of
///   descriptor 1 in the `wipeMario` state table `0x802EE0C0`.
/// - Observed: word-for-word equal to [`fn_8001be80`] apart from the `bl`
///   displacement.
///
/// # Arguments
/// * `this` - wipeMario scene with the same layout contract.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`fn_8001be80`].
///
/// # Confidence
/// high - identical instruction stream.
pub unsafe fn fn_8001c950(this: usize) {
    fn_8001be80(this);
}

// ---------------------------------------------------------------------------
// 0x8001D6B0 / 0x80025FE0 / 0x80026DC0 - deleting destructors
// ---------------------------------------------------------------------------

/// Conditionally runs a destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001D6B0`.
/// - Address: `0x8001D6B0`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x8001D704`; two zero words follow.
/// - Table: slot `0` of `0x80301790` (word at `0x80301790`), an 11-slot
///   function table.
/// - Observed: `cmpi cr0,3,r3,0` + `bc 12,2` skip the whole body for a null
///   `this`; `li r4,0` + `bl 0x8015F800` run the destructor; `cmpi cr0,31,r31,0`
///   + `bc 4,1` keep the free from running for a non-positive `flag`;
///   `mr r3,r30` + `bl 0x802B9280` free the object; `mr r3,r30` returns
///   `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the return of
/// `r30` are literal.
pub unsafe fn fn_8001d6b0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Conditionally runs the `0x802D7B20` destructor and frees the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80025FE0`.
/// - Address: `0x80025FE0`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x80026034`; two zero words follow.
/// - Table: slot `0` of `0x80329A28` (word at `0x80329A28`), a 44-slot
///   function table.
/// - Observed: the same guards as [`fn_8001d6b0`]; the destructor call is
///   `0x802D7B20(this, 0)` and the release stays `0x802B9280(this)`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - both guards and both call targets are literal.
pub unsafe fn fn_80025fe0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x802D_7B20, this as u32, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Conditionally runs the `0x80095130` destructor and frees through the game
/// heap.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026DC0`.
/// - Address: `0x80026DC0`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x80026E14`; two zero words follow.
/// - Table: slot `16` of `0x803029E8` (word at `0x80302A28`), a 161-slot table.
/// - Observed: the same guards as [`fn_8001d6b0`]; the destructor call is
///   `0x80095130(this, 0)` and the release is `0x80162920(this)`, the heap path
///   already documented by [`fn_80036330`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - both guards and both call targets are literal.
pub unsafe fn fn_80026dc0(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(0x8009_5130, this as u32, 0);
        if flag > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Releases the object without running a destructor when `flag` is positive.
///
/// This is the free-only variant of the deleting destructors above: a non-null
/// `this` alone is not enough, the body reaches `0x802B9280` only when `flag`
/// is also positive, then returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026040`.
/// - Address: `0x80026040`, extent `60` bytes, ending at the `bclr 20,0` at
///   `0x8002607C`; the next body starts immediately at `0x80026080`.
/// - Table: slot `0` of `0x80302740` (word at `0x80302740`), a 4-slot function
///   table.
/// - Observed: `cmpi cr0,3,r3,0` + `bc 12,2` skip the body for a null `this`;
///   `cmpi cr0,4,r4,0` + `bc 4,1` also skip a non-positive `flag`;
///   `mr r3,r31` + `bl 0x802B9280` release the object; `mr r3,r31` returns
///   `this`. There is no destructor call.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `flag` - positive values release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - both guards, the single call and the return of `r31` are literal;
/// the missing destructor call distinguishes it from [`fn_8001d6b0`].
pub unsafe fn fn_80026040(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8001D770 / 0x80023980 - five-link +0x30 chain walkers
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// returns the `+0x08` word of the first parent whose probe answered.
///
/// If all five probes answer zero the body recurses through the translated
/// [`crate::bosses::boss_demo::fn_8001d850`] walker at `0x8001D850` for the
/// sixth child and returns that walker's `+0x08` word. It is the `+0x08`
/// getter variant of that twin, which returns the parent itself.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001D770`.
/// - Address: `0x8001D770`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x8001D848`; one zero word follows.
/// - Table: slot `7` of `0x8030175C` (word at `0x80301778`), an 11-slot
///   function table.
/// - Observed: five copies of `lwz r3,0x30(r31)`; `lwz r12,0(r3)`;
///   `lwz r12,0xC(r12)`; `mtspr ctr,r12`; `bcctr 20,0`; `cmpi r3,0` with
///   `bc 4,2` returning; between probes `lwz r31,0x30(r31)`; after the fifth
///   failure `lwz r3,0x30(r31)`; `bl 0x8001D850`; `mr r31,r3`; the common tail
///   `mr r3,r31`; `bl 0x8015F930`; epilogue.
///
/// # Arguments
/// * `this` - head of the `+0x30` animation/child chain (r3).
///
/// # Returns
/// The `+0x08` word of the parent whose child probe answered non-zero, or of
/// the `0x8001D850` recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object whose first word is a valid
/// vtable and whose slot `+0x0C` is callable; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the branch distances, the `0x8001D850`
/// call and the `0x8015F930` tail are literal; only the slot meanings are
/// inferred from the existing twin.
pub unsafe fn fn_8001d770(this: usize) -> u32 {
    let mut parent = this;
    for _ in 0..5 {
        let child = platform::read_u32(parent + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0x0C) as usize;
        if platform::call1(probe, child as u32) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        parent = child;
    }
    let child = platform::read_u32(parent + 0x30) as usize;
    let found = platform::call1(0x8001_D850, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

/// Second five-link `+0x30` chain walker, recursing through `0x80023A60`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80023980`.
/// - Address: `0x80023980`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x80023A58`; one zero word follows.
/// - Table: slot `7` of `0x80302360` (word at `0x8030237C`), an 11-slot
///   function table.
/// - Observed: instruction-for-instruction the same as [`fn_8001d770`] except
///   that the recursion target is `0x80023A60`; the common `0x8015F930` tail is
///   unchanged.
///
/// # Arguments
/// * `this` - head of the `+0x30` chain (r3).
///
/// # Returns
/// The `+0x08` word of the selected parent or recursion result.
///
/// # Safety
/// Same chain contract as [`fn_8001d770`].
///
/// # Confidence
/// high - identical shape to [`fn_8001d770`] with only the helper address
/// changed.
pub unsafe fn fn_80023980(this: usize) -> u32 {
    let mut parent = this;
    for _ in 0..5 {
        let child = platform::read_u32(parent + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0x0C) as usize;
        if platform::call1(probe, child as u32) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        parent = child;
    }
    let child = platform::read_u32(parent + 0x30) as usize;
    let found = platform::call1(0x8002_3A60, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x8001D9C0 - member dispatcher forwarder at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001D9C0`.
/// - Address: `0x8001D9C0`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8001D9EC`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slots `8` and `21` of `0x8030175C` (words at `0x8030177C` and
///   `0x803017B0`), an 11-slot function table.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`; `bl 0x802DCBFC`;
///   `ori r0,r0,0`; the epilogue restores `r0`/`r1` and leaves the
///   dispatcher's `r3` untouched.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// high - the descriptor offset, argument swap and tail return are literal and
/// match [`fn_8002cae0`].
pub unsafe fn fn_8001d9c0(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x800205B0 - timer fraction
// ---------------------------------------------------------------------------

/// Converts the `+0x5FC` counter and `value` into a `0..256` ramp.
///
/// The two integer-to-single conversions use the `0x4330`/`2^52` bias pair at
/// `0x8042B288`, so the arithmetic is `256 - (256 / count) * value`, with each
/// step rounded to single precision. The incoming `f1`/`f2` are overwritten by
/// the two constants before they are read, so neither is an argument.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800205B0`.
/// - Address: `0x800205B0`, extent `68` bytes, ending at the `bclr 20,0` at
///   `0x800205F4`; two zero words follow.
/// - Table: slot `0` of `0x802EE2A4` (word at `0x802EE2A4`), a 1-slot table.
/// - Observed: `lfd f2,0x8208(r2)` (`2^52`); `lwz r3,0x5FC(r3)`;
///   `stw r3,0xC(r1)`; `lfs f1,0x81F0(r2)` (`256.0`); `stw r0,0x8(r1)`
///   (`0x4330` bias); `lfd f0,0x8(r1)`; `stw r4,0x14(r1)`; `fsubs f0,f0,f2`;
///   `fdivs f3,f1,f0`; `lfd f0,0x10(r1)`; `fsubs f0,f0,f2`; `fmuls f0,f3,f0`;
///   `fsubs f1,f1,f0`; epilogue. The stored `r4` is the low word of the second
///   biased double.
///
/// # Arguments
/// * `this` - object whose `+0x5FC` word is the counter (r3).
/// * `value` - value subtracted from the ramp (r4, read as an unsigned word by
///   the bias conversion).
///
/// # Returns
/// `256 - (256 / count) * value` in single precision.
///
/// # Safety
/// `this + 0x5FC` must be a readable word; a zero counter follows the
/// original's IEEE division.
///
/// # Confidence
/// high - both constants were read from the image (`0x8042B288` = `2^52`,
/// `0x8042B270` = `256.0f`), and the operation order is literal.
pub unsafe fn fn_800205b0(this: usize, value: u32) -> f32 {
    let count = platform::read_u32(this + 0x5FC);
    let step = 256.0f32 / count as f32;
    256.0f32 - step * value as f32
}

// ---------------------------------------------------------------------------
// 0x80025D20 - joint rotation bias for modes 0x0B and 0x0E
// ---------------------------------------------------------------------------

/// Adds a signed controller angle (converted from 16-bit to degrees) to the
/// third component of a joint rotation.
///
/// Mode `0x0B` reads the halfword at `record + 0x704`; mode `0x0E` reads
/// `+0x706`; any other mode returns without a call. The angle is
/// `raw * 90 / 0x4000`, truncated toward zero (the `srawi` + `addze` pair),
/// converted with the signed `xoris 0x8000` / `2^52` idiom, added in single
/// precision to the rotation's third float and written back through the same
/// decompose/recompose pair.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80025D20`.
/// - Address: `0x80025D20`, extent `244` bytes, ending at the `bclr 20,0` at
///   `0x80025E14`; two zero words follow.
/// - Table: slot `1` of `0x80302740` (word at `0x80302744`), a 4-slot
///   function table.
/// - Observed: `cmpli r4,0xB`; `bc 12,2` selects the `+0x704` arm;
///   `cmpli r4,0xE`; `bc 12,2` selects the `+0x706` arm; the other modes take
///   the tail branch at `0x80025DFC`; each arm does `lwz r4,0x4(r3)`,
///   `lha r0,0x704/0x706(r4)`, `mulli r0,r0,0x5A`, `srawi r0,r0,14`,
///   `addze r0,r0`, `xoris r0,r0,0x8000`, the `0x4330` biased `lfd`, and
///   `fsubs f31,f0,f1`; then `bl 0x80241710(joint, &rotation)`,
///   `lfs f0,0x1C/0x10(r1)`, `fadds f0,f0,f31`, `stfs`, and
///   `bl 0x80241AA0(joint, &rotation)`.
///
/// # Arguments
/// * `this` - object whose `+0x04` points at the controller record (r3).
/// * `mode` - `0x0B` selects `+0x704`, `0x0E` selects `+0x706` (r4).
/// * `joint` - joint whose rotation is decomposed and recomposed (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x04` must point at a live controller, `mode` must be one of the
/// two handled values (others just return), and `joint` must accept the two
/// rotation calls.
///
/// # Confidence
/// high - the mode tests, signed halfword loads, `90/0x4000` conversion, bias
/// idiom and the two call pairs are literal.
pub unsafe fn fn_80025d20(this: usize, mode: u32, joint: u32) {
    let angle_off = match mode {
        0x0B => 0x704,
        0x0E => 0x706,
        _ => return,
    };
    let record = platform::read_u32(this + 0x04) as usize;
    let raw = platform::read_u16(record + angle_off) as i16 as i32;
    let degrees = (raw * 0x5A) / 0x4000;

    let mut rotation = crate::platform::GuestLocal::new([0u32; 3]);
    platform::call2(0x8024_1710, joint, rotation.as_mut_ptr() as u32);
    rotation[2] = (f32::from_bits(rotation[2]) + degrees as f32).to_bits();
    platform::call2(0x8024_1AA0, joint, rotation.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x8002BD20 - compare the tails of two ':'-separated paths
// ---------------------------------------------------------------------------

/// Compares the tails of two `:`-separated paths and returns `true` when equal.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002BD20`.
/// - Address: `0x8002BD20`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x8002BDA4`; two zero words follow.
/// - Table: slot `5` of `0x80303A54` (word at `0x80303A68`), an 11-slot
///   function table.
/// - Observed: `mr r31,r4` keeps the path; `li r4,0x3A` + `bl 0x802E1C40`
///   find its last `:` and `bc 12,2` skips `addi r31,r3,1` when there is none;
///   `lwz r12,0(r30)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0` call virtual slot `+0x20` for this object's path, then
///   `li r4,0x3A` + `bl 0x802E1C40` on it, `mr r4,r31`, `addi r3,r3,1` and
///   `bl 0x802E1AB4` compare the tails; the body returns `1` when equal and
///   `0` otherwise.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its path string (r3).
/// * `path` - candidate path string (r4).
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Safety
/// `this` must carry a readable vtable and a callable `+0x20` slot; `path`
/// must be a readable NUL-terminated string.
///
/// # Confidence
/// high - the same instruction sequence is already translated as
/// [`fn_80037d80`] and [`crate::bosses::boss::fn_8009ab80`]; every branch and
/// call is literal.
pub unsafe fn fn_8002bd20(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, object_colon + 1, rhs as u32) == 0
}

// ===========================================================================
// Lane P20 (leaf slice `l00`) - 3 four-byte leaves in `0x80014EF0..0x80015C00`
// ===========================================================================
//
// 3 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Every start was re-read from `work/dol/main.elf`: the
// preceding word is `blr` or zero and the following word is zero, so the
// extent is exactly four bytes. No argument was invented.

// ---------------------------------------------------------------------------
// 0x80014EF0 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80014EF0`.
/// - Address: `0x80014EF0`, extent `4` bytes, the single word `blr` at
///   `0x80014EF0`; the preceding word is zero and the following word is zero.
/// - Table: slot `5` of `0x802FF678` (word at `0x802FF68C`), role unknown.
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
pub unsafe fn fn_80014ef0() {}

// ---------------------------------------------------------------------------
// 0x80014F00 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80014F00`.
/// - Address: `0x80014F00`, extent `4` bytes, the single word `blr` at
///   `0x80014F00`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of `0x802FF698` (word at `0x802FF6A8`), role unknown.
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
pub unsafe fn fn_80014f00() {}

// ---------------------------------------------------------------------------
// 0x80015C00 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80015C00`.
/// - Address: `0x80015C00`, extent `4` bytes, the single word `blr` at
///   `0x80015C00`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x802EDDA4` (word
///   at `0x802EDDCC`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80015c00() {}

//
// Phase 1.5 lane P22: 4-byte `blr` leaves referenced by data pointers.
//
// ---------------------------------------------------------------------------
// 0x80026DA0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026DA0`.
/// - Address: `0x80026DA0`, extent `4` bytes, the single word `blr` at
///   `0x80026DA0`; the preceding word is zero and the following word is zero.
/// - Table: slot `160` of the function-pointer array at `0x803029E8`, role unknown.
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
pub unsafe fn fn_80026da0() {}

// ---------------------------------------------------------------------------
// 0x80026DB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026DB0`.
/// - Address: `0x80026DB0`, extent `4` bytes, the single word `blr` at
///   `0x80026DB0`; the preceding word is zero and the following word is zero.
/// - Table: slot `159` of the function-pointer array at `0x803029E8`, role unknown.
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
pub unsafe fn fn_80026db0() {}

// ---------------------------------------------------------------------------
// 0x8002A1F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002A1F0`.
/// - Address: `0x8002A1F0`, extent `4` bytes, the single word `blr` at
///   `0x8002A1F0`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 4-word pointer run at `0x803033F8` (word at `0x80303404`), and slot `1` of the 2-word run at `0x803295E8` (word at `0x803295EC`), role unknown.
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
pub unsafe fn fn_8002a1f0() {}

// ---------------------------------------------------------------------------
// 0x8002A220 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002A220`.
/// - Address: `0x8002A220`, extent `4` bytes, the single word `blr` at
///   `0x8002A220`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 4-word pointer run at `0x80303428` (word at `0x8030342C`), slot `1` of the 4-word run at `0x803157C8` (word at `0x803157CC`), and slot `1` of the 4-word run at `0x80315830` (word at `0x80315834`), role unknown.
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
pub unsafe fn fn_8002a220() {}

// ---------------------------------------------------------------------------
// 0x8002B460 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B460`.
/// - Address: `0x8002B460`, extent `4` bytes, the single word `blr` at
///   `0x8002B460`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x80303908` (records are `{handler, 0, -1}`; word at `0x8030392C`), role unknown.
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
pub unsafe fn fn_8002b460() {}

// ---------------------------------------------------------------------------
// 0x8002B470 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B470`.
/// - Address: `0x8002B470`, extent `4` bytes, the single word `blr` at
///   `0x8002B470`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x80303908` (records are `{handler, 0, -1}`; word at `0x80303914`), role unknown.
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
pub unsafe fn fn_8002b470() {}

// ---------------------------------------------------------------------------
// 0x8002B640 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B640`.
/// - Address: `0x8002B640`, extent `4` bytes, the single word `blr` at
///   `0x8002B640`; the preceding word is zero and the following word is zero.
/// - Table: slot `13` of the 12-byte record table at `0x80303908` (records are `{handler, 0, -1}`; word at `0x803039A4`), role unknown.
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
pub unsafe fn fn_8002b640() {}

// ---------------------------------------------------------------------------
// 0x8002B680 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B680`.
/// - Address: `0x8002B680`, extent `4` bytes, the single word `blr` at
///   `0x8002B680`; the preceding word is zero and the following word is zero.
/// - Table: slot `7` of the 12-byte record table at `0x80303908` (records are `{handler, 0, -1}`; word at `0x8030395C`), role unknown.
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
pub unsafe fn fn_8002b680() {}

// ---------------------------------------------------------------------------
// 0x8002B770 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B770`.
/// - Address: `0x8002B770`, extent `4` bytes, the single word `blr` at
///   `0x8002B770`; the preceding word is zero and the following word is zero.
/// - Table: slot `10` of the 12-byte record table at `0x80303908` (records are `{handler, 0, -1}`; word at `0x80303980`), role unknown.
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
pub unsafe fn fn_8002b770() {}

// ---------------------------------------------------------------------------
// 0x80037340 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037340`.
/// - Address: `0x80037340`, extent `4` bytes, the single word `blr` at
///   `0x80037340`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x803056F8`), role unknown.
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
pub unsafe fn fn_80037340() {}

// ---------------------------------------------------------------------------
// 0x80037350 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037350`.
/// - Address: `0x80037350`, extent `4` bytes, the single word `blr` at
///   `0x80037350`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x803056E0`), role unknown.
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
pub unsafe fn fn_80037350() {}

// ---------------------------------------------------------------------------
// 0x800373E0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800373E0`.
/// - Address: `0x800373E0`, extent `4` bytes, the single word `blr` at
///   `0x800373E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x8030571C`), role unknown.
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
pub unsafe fn fn_800373e0() {}

// ---------------------------------------------------------------------------
// 0x800373F0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800373F0`.
/// - Address: `0x800373F0`, extent `4` bytes, the single word `blr` at
///   `0x800373F0`; the preceding word is zero and the following word is zero.
/// - Table: slot `4` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305704`), role unknown.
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
pub unsafe fn fn_800373f0() {}

// ---------------------------------------------------------------------------
// 0x80037480 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037480`.
/// - Address: `0x80037480`, extent `4` bytes, the single word `blr` at
///   `0x80037480`; the preceding word is zero and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305740`), role unknown.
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
pub unsafe fn fn_80037480() {}

// ---------------------------------------------------------------------------
// 0x80037490 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037490`.
/// - Address: `0x80037490`, extent `4` bytes, the single word `blr` at
///   `0x80037490`; the preceding word is zero and the following word is zero.
/// - Table: slot `7` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305728`), role unknown.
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
pub unsafe fn fn_80037490() {}

// ---------------------------------------------------------------------------
// 0x80037520 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037520`.
/// - Address: `0x80037520`, extent `4` bytes, the single word `blr` at
///   `0x80037520`; the preceding word is zero and the following word is zero.
/// - Table: slot `12` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305764`), role unknown.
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
pub unsafe fn fn_80037520() {}

// ---------------------------------------------------------------------------
// 0x80037530 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037530`.
/// - Address: `0x80037530`, extent `4` bytes, the single word `blr` at
///   `0x80037530`; the preceding word is zero and the following word is zero.
/// - Table: slot `10` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x8030574C`), role unknown.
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
pub unsafe fn fn_80037530() {}

// ---------------------------------------------------------------------------
// 0x800375C0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800375C0`.
/// - Address: `0x800375C0`, extent `4` bytes, the single word `blr` at
///   `0x800375C0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305788`), role unknown.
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
pub unsafe fn fn_800375c0() {}

// ---------------------------------------------------------------------------
// 0x800375D0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800375D0`.
/// - Address: `0x800375D0`, extent `4` bytes, the single word `blr` at
///   `0x800375D0`; the preceding word is zero and the following word is zero.
/// - Table: slot `13` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305770`), role unknown.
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
pub unsafe fn fn_800375d0() {}

// ---------------------------------------------------------------------------
// 0x80037680 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037680`.
/// - Address: `0x80037680`, extent `4` bytes, the single word `blr` at
///   `0x80037680`; the preceding word is zero and the following word is zero.
/// - Table: slot `16` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x80305794`), role unknown.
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
pub unsafe fn fn_80037680() {}

// ---------------------------------------------------------------------------
// 0x800376F0 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800376F0`.
/// - Address: `0x800376F0`, extent `4` bytes, the single word `blr` at
///   `0x800376F0`; the preceding word is zero and the following word is zero.
/// - Table: slot `19` of the 12-byte record table at `0x803056D4` (records are `{handler, 0, -1}`; word at `0x803057B8`), role unknown.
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
pub unsafe fn fn_800376f0() {}

// ---------------------------------------------------------------------------
// 0x8003F170 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003F170`.
/// - Address: `0x8003F170`, extent `4` bytes, the single word `blr` at
///   `0x8003F170`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x80306700` (records are `{handler, 0, -1}`; word at `0x8030670C`), role unknown.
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
pub unsafe fn fn_8003f170() {}

// ---------------------------------------------------------------------------
// 0x8003F420 - empty leaf (12-byte record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003F420`.
/// - Address: `0x8003F420`, extent `4` bytes, the single word `blr` at
///   `0x8003F420`; the preceding word is zero and the following word is zero.
/// - Table: slot `13` of the 12-byte record table at `0x80306700` (records are `{handler, 0, -1}`; word at `0x8030679C`), role unknown.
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
pub unsafe fn fn_8003f420() {}

// ===========================================================================
// Lane P21 (leaf slice `l01`) - 28 four-byte leaves in `0x800163E0..0x80026D90`
// ===========================================================================
//
// 28 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Every start was re-read from `work/dol/main.elf`: the
// address word is `blr`, the following word is zero and the preceding word
// is `blr` or zero, so each extent is exactly four bytes. No argument was
// invented.

// ---------------------------------------------------------------------------
// 0x800163E0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800163E0`.
/// - Address: `0x800163E0`, extent `4` bytes, the single word `blr` at
///   `0x800163E0`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC00`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800163e0() {}

// ---------------------------------------------------------------------------
// 0x80016690 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80016690`.
/// - Address: `0x80016690`, extent `4` bytes, the single word `blr` at
///   `0x80016690`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC24`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80016690() {}

// ---------------------------------------------------------------------------
// 0x800166A0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800166A0`.
/// - Address: `0x800166A0`, extent `4` bytes, the single word `blr` at
///   `0x800166A0`; the preceding word is zero and the following word is zero.
/// - Table: slot `8` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC60`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800166a0() {}

// ---------------------------------------------------------------------------
// 0x80016750 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80016750`.
/// - Address: `0x80016750`, extent `4` bytes, the single word `blr` at
///   `0x80016750`; the preceding word is zero and the following word is zero.
/// - Table: slot `6` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC48`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80016750() {}

// ---------------------------------------------------------------------------
// 0x800167A0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800167A0`.
/// - Address: `0x800167A0`, extent `4` bytes, the single word `blr` at
///   `0x800167A0`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC6C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800167a0() {}

// ---------------------------------------------------------------------------
// 0x80016860 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80016860`.
/// - Address: `0x80016860`, extent `4` bytes, the single word `blr` at
///   `0x80016860`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `12` of the 12-byte record table at `0x802FFBFC` (word at
///   `0x802FFC90`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80016860() {}

// ---------------------------------------------------------------------------
// 0x80017460 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017460`.
/// - Address: `0x80017460`, extent `4` bytes, the single word `blr` at
///   `0x80017460`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300238`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80017460() {}

// ---------------------------------------------------------------------------
// 0x800174B0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800174B0`.
/// - Address: `0x800174B0`, extent `4` bytes, the single word `blr` at
///   `0x800174B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300220`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800174b0() {}

// ---------------------------------------------------------------------------
// 0x80017620 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017620`.
/// - Address: `0x80017620`, extent `4` bytes, the single word `blr` at
///   `0x80017620`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300244`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80017620() {}

// ---------------------------------------------------------------------------
// 0x80017B10 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017B10`.
/// - Address: `0x80017B10`, extent `4` bytes, the single word `blr` at
///   `0x80017B10`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `9` of the 12-byte record table at `0x8030021C` (word at
///   `0x8030028C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80017b10() {}

// ---------------------------------------------------------------------------
// 0x80017EC0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017EC0`.
/// - Address: `0x80017EC0`, extent `4` bytes, the single word `blr` at
///   `0x80017EC0`; the preceding word is zero and the following word is zero.
/// - Table: slot `15` of the 12-byte record table at `0x8030021C` (word at
///   `0x803002D4`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80017ec0() {}

// ---------------------------------------------------------------------------
// 0x80017F60 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017F60`.
/// - Address: `0x80017F60`, extent `4` bytes, the single word `blr` at
///   `0x80017F60`; the preceding word is zero and the following word is zero.
/// - Table: slot `18` of the 12-byte record table at `0x8030021C` (word at
///   `0x803002F8`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80017f60() {}

// ---------------------------------------------------------------------------
// 0x80018040 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018040`.
/// - Address: `0x80018040`, extent `4` bytes, the single word `blr` at
///   `0x80018040`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `21` of the 12-byte record table at `0x8030021C` (word at
///   `0x8030031C`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80018040() {}

// ---------------------------------------------------------------------------
// 0x800180D0 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800180D0`.
/// - Address: `0x800180D0`, extent `4` bytes, the single word `blr` at
///   `0x800180D0`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `24` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300340`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_800180d0() {}

// ---------------------------------------------------------------------------
// 0x80018120 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018120`.
/// - Address: `0x80018120`, extent `4` bytes, the single word `blr` at
///   `0x80018120`; the preceding word is zero and the following word is zero.
/// - Table: slot `27` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300364`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80018120() {}

// ---------------------------------------------------------------------------
// 0x80018130 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018130`.
/// - Address: `0x80018130`, extent `4` bytes, the single word `blr` at
///   `0x80018130`; the preceding word is zero and the following word is zero.
/// - Table: slot `32` of the 12-byte record table at `0x8030021C` (word at
///   `0x803003A0`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80018130() {}

// ---------------------------------------------------------------------------
// 0x80018140 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018140`.
/// - Address: `0x80018140`, extent `4` bytes, the single word `blr` at
///   `0x80018140`; the preceding word is zero and the following word is zero.
/// - Table: slot `31` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300394`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80018140() {}

// ---------------------------------------------------------------------------
// 0x80018150 - empty leaf (record table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018150`.
/// - Address: `0x80018150`, extent `4` bytes, the single word `blr` at
///   `0x80018150`; the preceding word is zero and the following word is zero.
/// - Table: slot `30` of the 12-byte record table at `0x8030021C` (word at
///   `0x80300388`; each record is `-1`, a handler word, `0`), role unknown.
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
pub unsafe fn fn_80018150() {}

// ---------------------------------------------------------------------------
// 0x8001FA40 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001FA40`.
/// - Address: `0x8001FA40`, extent `4` bytes, the single word `blr` at
///   `0x8001FA40`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `159` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E7C`), role unknown.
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
pub unsafe fn fn_8001fa40() {}

// ---------------------------------------------------------------------------
// 0x8001FA50 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001FA50`.
/// - Address: `0x8001FA50`, extent `4` bytes, the single word `blr` at
///   `0x8001FA50`; the preceding word is zero and the following word is zero.
/// - Table: slot `163` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E8C`), role unknown.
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
pub unsafe fn fn_8001fa50() {}

// ---------------------------------------------------------------------------
// 0x8001FA60 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001FA60`.
/// - Address: `0x8001FA60`, extent `4` bytes, the single word `blr` at
///   `0x8001FA60`; the preceding word is zero and the following word is zero.
/// - Table: slot `161` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E84`), role unknown.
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
pub unsafe fn fn_8001fa60() {}

// ---------------------------------------------------------------------------
// 0x8001FCD0 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001FCD0`.
/// - Address: `0x8001FCD0`, extent `4` bytes, the single word `blr` at
///   `0x8001FCD0`; the preceding word is `blr` and the following word is zero.
/// - Table: slot `12` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301C30`), role unknown.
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
pub unsafe fn fn_8001fcd0() {}

// ---------------------------------------------------------------------------
// 0x8001FE40 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001FE40`.
/// - Address: `0x8001FE40`, extent `4` bytes, the single word `blr` at
///   `0x8001FE40`; the preceding word is zero and the following word is zero.
/// - Table: slot `164` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E90`), role unknown.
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
pub unsafe fn fn_8001fe40() {}

// ---------------------------------------------------------------------------
// 0x80020390 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80020390`.
/// - Address: `0x80020390`, extent `4` bytes, the single word `blr` at
///   `0x80020390`; the preceding word is zero and the following word is zero.
/// - Table: slot `160` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E80`), role unknown.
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
pub unsafe fn fn_80020390() {}

// ---------------------------------------------------------------------------
// 0x800203B0 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800203B0`.
/// - Address: `0x800203B0`, extent `4` bytes, the single word `blr` at
///   `0x800203B0`; the preceding word is zero and the following word is zero.
/// - Table: slot `162` of the 166-slot function-pointer array at `0x80301C00` (word at
///   `0x80301E88`), role unknown.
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
pub unsafe fn fn_800203b0() {}

// ---------------------------------------------------------------------------
// 0x80026120 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026120`.
/// - Address: `0x80026120`, extent `4` bytes, the single word `blr` at
///   `0x80026120`; the preceding word is zero and the following word is zero.
/// - Table: slot `3` of the 4-slot function-pointer array at `0x80302740` (word at
///   `0x8030274C`), role unknown.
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
pub unsafe fn fn_80026120() {}

// ---------------------------------------------------------------------------
// 0x80026130 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026130`.
/// - Address: `0x80026130`, extent `4` bytes, the single word `blr` at
///   `0x80026130`; the preceding word is zero and the following word is zero.
/// - Table: slot `2` of the 4-slot function-pointer array at `0x80302740` (word at
///   `0x80302748`), role unknown.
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
pub unsafe fn fn_80026130() {}

// ---------------------------------------------------------------------------
// 0x80026D90 - empty leaf (pointer array)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026D90`.
/// - Address: `0x80026D90`, extent `4` bytes, the single word `blr` at
///   `0x80026D90`; the preceding word is zero and the following word is zero.
/// - Table: slot `158` of the 161-slot function-pointer array at `0x803029E8` (word at
///   `0x80302C60`), role unknown.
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
pub unsafe fn fn_80026d90() {}

// ---------------------------------------------------------------------------
// 0x80014A30 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Builds a surface from the half-size fields of the current scene record and
/// attaches it to an object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80014A30`.
/// - Address: `0x80014A30`, extent `148` bytes, ending at the `bclr 20,0` at
///   `0x80014AC4`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `[r13-0x5200]` dereferences to a record whose `+0x04`/`+0x06`
///   halfwords are shifted right by one; `0x802D3700(width, height, 6)`'s
///   result is stored at `this+0x08`; `0x80007510(this, arg2, 0)` follows, then
///   `0x80257640([this+0x04], arg3)` and `0x80257670([this+0x04], arg4)`.
///
/// # Arguments
/// * `this` - object receiving the surface at `+0x08` (`r3`).
/// * `arg2` - second argument of `0x80007510` (`r4`).
/// * `arg3` - forwarded to `0x80257640` (`r5`).
/// * `arg4` - forwarded to `0x80257670` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the shift, both field offsets, the literal `6` and all four call
/// targets are observed; the scene-record and surface roles are inferred.
pub unsafe fn fn_80014a30(this: u32, arg2: u32, arg3: u32, arg4: u32) {
    let record = platform::read_u32(platform::read_u32(0x8042_A480) as usize);
    let width = platform::read_u16(record as usize + 0x04) >> 1;
    let height = platform::read_u16(record as usize + 0x06) >> 1;
    let surface = platform::call3(0x802D_3700, width as u32, height as u32, 6);
    platform::write_u32(this as usize + 0x08, surface);
    platform::call3(0x8000_7510, this, arg2, 0);
    let object = platform::read_u32(this as usize + 0x04);
    platform::call2(0x8025_7640, object, arg3);
    let object = platform::read_u32(this as usize + 0x04);
    platform::call2(0x8025_7670, object, arg4);
}

// ---------------------------------------------------------------------------
// 0x80015E30 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Empty element-constructor callback of a 12-byte record array.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80015E30`.
/// - Address: `0x80015E30`, extent `4` bytes, the single `blr` at
///   `0x80015E30`; the preceding word is zero and the next word is zero.
/// - Table: none - no data word in `main.dol` points at it; it is passed as
///   the element constructor to `0x802DC9A0` by `0x800FDA50` (see
///   `crate::ui::hud::FN_80015E30`), so the original builds the pointer in code.
/// - Observed: the whole body is `blr` (`0x4E800020`); no argument register is
///   read, so the record bytes are left as the caller wrote them.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, and two independent semantic
/// reconstructions already name `0x80015E30` as the no-op record constructor.
pub unsafe fn fn_80015e30() {}

// ---------------------------------------------------------------------------
// 0x8001CD20 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Releases four handlers registered on a global manager.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001CD20`.
/// - Address: `0x8001CD20`, extent `136` bytes, ending at the `bclr 20,0` at
///   `0x8001CDA8`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `[r13-0x56D0]` is the manager; when non-null,
///   `0x800CEB80(manager)` runs and a four-step loop reads
///   `slot = [0x80354E60 + i*4]`, `handler = [0x80354E90 + slot*4]`, then
///   calls `0x800CE940(manager, handler, i)`.
///
/// # Arguments
/// None; every input comes from the SDA pointer and the two literal tables.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the tables, index scaling and call targets are literal; the
/// manager/handler roles follow from the release call shape.
pub unsafe fn fn_8001cd20() {
    let manager = platform::read_u32(0x8042_9FB0);
    if manager == 0 {
        return;
    }
    platform::call1(0x800C_EB80, manager);
    let mut i = 0u32;
    while i < 4 {
        let slot = platform::read_u32(0x8035_4E60 + i as usize * 4);
        let handler = platform::read_u32(0x8035_4E90 + slot as usize * 4);
        platform::call3(0x800C_E940, manager, handler, i);
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8001DDB0 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Dispatches a two-object interaction by the second object's `+0x38C` state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001DDB0`.
/// - Address: `0x8001DDB0`, extent `416` bytes, ending at the `bclr 20,0` at
///   `0x8001DF50`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `inner_this = [this+4]`, `inner_other = [other+4]`; state `1`
///   tries `0x8001E0B0(inner_this, this, other)` and otherwise
///   `vtable[+0x3F0]` plus `0x8001E850`; state `2` gates on
///   `vtable[+0x6C]`'s first byte `< 4` and `other+0x2D != 0x0F`, then the same
///   pair with `0x8001E100`; any other state tests `other+0x2D` for `9`
///   (`vtable[+0x15C]` on `inner_this`) and `0x13` (`vtable[+0x160]` with
///   `other`). Every success sets bit 1 of `this+0xA1`.
///
/// # Arguments
/// * `this` - dispatcher object (`r3`), its `+4` is used as the first actor.
/// * `other` - actor object (`r4`), its `+4` is used as the second actor.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all state tests, masks, offsets and call targets are literal; the
/// actor/interface roles are inferred from the `+0x60` vtable and `+0x38C`
/// state byte.
pub unsafe fn fn_8001ddb0(this: u32, other: u32) {
    let inner_other = platform::read_u32(other as usize + 0x04);
    let inner_this = platform::read_u32(this as usize + 0x04);
    let state = platform::read_u8(inner_other as usize + 0x38C);
    if state == 1 {
        if platform::call3(0x8001_E0B0, inner_this, this, other) != 0 {
            platform::write_u8(this as usize + 0xA1, platform::read_u8(this as usize + 0xA1) | 2);
        } else {
            let vt = platform::read_u32(inner_other as usize + 0x60) as usize;
            let method = platform::read_u32(vt + 0x3F0) as usize;
            if platform::call1(method, inner_other) == 0 {
                platform::call2(0x8001_E850, inner_this, inner_other);
            }
        }
        return;
    }
    if state == 2 {
        let vt = platform::read_u32(inner_other as usize + 0x60) as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, inner_other);
        if platform::read_u8(kind as usize) >= 4 || platform::read_u8(other as usize + 0x2D) == 0x0F {
            return;
        }
        if platform::call3(0x8001_E100, inner_this, this, other) != 0 {
            platform::write_u8(this as usize + 0xA1, platform::read_u8(this as usize + 0xA1) | 2);
        } else {
            let vt = platform::read_u32(inner_other as usize + 0x60) as usize;
            let method = platform::read_u32(vt + 0x3F0) as usize;
            if platform::call1(method, inner_other) == 0 {
                platform::call2(0x8001_E850, inner_this, inner_other);
            }
        }
        return;
    }
    if platform::read_u8(other as usize + 0x2D) == 9 {
        let vt = platform::read_u32(inner_this as usize + 0x60) as usize;
        let method = platform::read_u32(vt + 0x15C) as usize;
        if platform::call1(method, inner_this) != 0 {
            platform::write_u8(this as usize + 0xA1, platform::read_u8(this as usize + 0xA1) | 2);
        }
    }
    if platform::read_u8(other as usize + 0x2D) == 0x13 {
        let vt = platform::read_u32(inner_this as usize + 0x60) as usize;
        let method = platform::read_u32(vt + 0x160) as usize;
        if platform::call2(method, inner_this, other) != 0 {
            platform::write_u8(this as usize + 0xA1, platform::read_u8(this as usize + 0xA1) | 2);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80020D60 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Applies a script event to an actor and records the resulting controller
/// flags.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80020D60`.
/// - Address: `0x80020D60`, extent `264` bytes, ending at the `bclr 20,0` at
///   `0x80020E68`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: only states `1`/`2` of `[actor+0x38C]` proceed; when
///   `[this+0x689] == 0` and `[this+0x660] != 0`, `0x80056CF0(actor, 28/31)`
///   sets bit 0 of `[this+0x68A]`; `vtable[+0x6C]` supplies a signed index and
///   a byte stored at `this+index+0x668` plus a `1` at `+0x685`; a second
///   `0x80056CF0` pair stores `2` at `[this+0x680]`; finally
///   `0x80020910(this, actor)` always runs.
///
/// # Arguments
/// * `this` - manager whose flags live at `+0x660`..`+0x68A` (`r3`).
/// * `actor` - actor receiving the event, nullable (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the state tests, signed index, masks and every call target are
/// literal; the meaning of the two `0x80056CF0` probes is inferred.
pub unsafe fn fn_80020d60(this: u32, actor: u32) {
    let state = platform::read_u8(actor as usize + 0x38C);
    if (state == 1 || state == 2) && actor != 0 {
        if platform::read_u8(this as usize + 0x689) == 0
            && platform::read_u16(this as usize + 0x660) != 0
        {
            let first = platform::call2(0x8005_6CF0, actor, 28);
            let second = if first == 0 {
                platform::call2(0x8005_6CF0, actor, 31)
            } else {
                0
            };
            if first != 0 || second != 0 {
                platform::write_u8(
                    this as usize + 0x68A,
                    platform::read_u8(this as usize + 0x68A) | 1,
                );
            }
        }
        let vt = platform::read_u32(actor as usize + 0x60) as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, actor);
        let byte = platform::read_u8(kind as usize);
        let index = byte as i8 as i32;
        if index != -1 {
            let dest = this.wrapping_add(index as u32);
            platform::write_u8(dest as usize + 0x668, byte);
            platform::write_u8(dest as usize + 0x685, 1);
        }
        let first = platform::call2(0x8005_6CF0, actor, 28);
        let second = if first == 0 {
            platform::call2(0x8005_6CF0, actor, 31)
        } else {
            0
        };
        if first != 0 || second != 0 {
            platform::write_u8(this as usize + 0x680, 2);
        }
    }
    platform::call2(0x8002_0910, this, actor);
}

// ---------------------------------------------------------------------------
// 0x80021010 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Routes one input event by the manager's `+0x60C` flags or the actor's state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80021010`.
/// - Address: `0x80021010`, extent `212` bytes, ending at the `bclr 20,0` at
///   `0x800210E4`; zero words follow.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start. A
///   `b 0x80021010` thunk at `0x800210F0` also targets it.
/// - Observed: `flags = [this+0x60C]`; if `flags & 0x28` is set, a set bit
///   `0x10` stores `1` at `this+0x64C`, then `0x80020ED0(this, actor, arg)`
///   runs. Otherwise states `1`/`2` of `[actor+0x38C]` read `vtable[+0x6C]`,
///   and a signed byte other than `-1` stores `arg+1` at `this+index+0x681`
///   and the byte at `+0x670`; other states call `0x80020F40` and, on a zero
///   result, `0x80021100`.
///
/// # Arguments
/// * `this` - manager owning the `+0x60C`/`+0x64C` flags (`r3`).
/// * `actor` - actor whose state byte is read (`r4`).
/// * `arg` - event value (`r5`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - all masks, offsets, signed-byte conversion and call targets are
/// literal; the flag meanings are inferred.
pub unsafe fn fn_80021010(this: u32, actor: u32, arg: u32) {
    let flags = platform::read_u32(this as usize + 0x60C);
    if flags & 0x28 != 0 {
        if flags & 0x10 != 0 {
            platform::write_u32(this as usize + 0x64C, 1);
        }
        platform::call3(0x8002_0ED0, this, actor, arg);
        return;
    }
    let state = platform::read_u8(actor as usize + 0x38C);
    if state == 1 || state == 2 {
        let vt = platform::read_u32(actor as usize + 0x60) as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, actor);
        let byte = platform::read_u8(kind as usize);
        let index = byte as i8 as i32;
        if index != -1 {
            let dest = this.wrapping_add(index as u32);
            platform::write_u8(dest as usize + 0x681, arg.wrapping_add(1) as u8);
            platform::write_u8(dest as usize + 0x670, byte);
        }
    } else if platform::call3(0x8002_0F40, this, actor, arg) == 0 {
        platform::call3(0x8002_1100, this, actor, arg);
    }
}

// ---------------------------------------------------------------------------
// 0x80021140 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// First empty pad callback of the three-entry pad table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80021140`.
/// - Address: `0x80021140`, extent `4` bytes, the single `blr` at
///   `0x80021140`; three zero words precede and three follow.
/// - Table: none - no data word in `main.dol` points at it; the sibling
///   `0x80021150` and the `0x80021160` thunk are named together in
///   `crate::game::enemies` as the pad callbacks, so the pointers are built in
///   code.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr` and a semantic reconstruction already
/// names it a pad callback.
pub unsafe fn fn_80021140() {}

// ---------------------------------------------------------------------------
// 0x80021150 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Second empty pad callback of the three-entry pad table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80021150`.
/// - Address: `0x80021150`, extent `4` bytes, the single `blr` at
///   `0x80021150`; three zero words precede and three follow.
/// - Table: none - no data word in `main.dol` points at it; named with
///   `0x80021140`/`0x80021160` in `crate::game::enemies` as the pad callbacks.
/// - Observed: the whole body is `blr` (`0x4E800020`).
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the body is exactly one `blr` and a semantic reconstruction already
/// names it a pad callback.
pub unsafe fn fn_80021150() {}
