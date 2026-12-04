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
/// `1` when `0x802E1AB4` returned non-zero, otherwise `0`.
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
    u32::from(compared != 0)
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
//!
//! # Phase 1.5 - untabled `main.dol` starts
//!
//! The definitions below were found by wave 226 as function starts with no
//! `functions.tsv` row (the `work/phase15/slices/s02.tsv` lane). They never get
//! a ledger row; each carries `# Original (untabled)` and stays here until a
//! subsystem owner promotes it. All fourteen were checked against
//! `work/dol/main.elf`: the word before each start is `blr` or zero, and the
//! extent ends at the function's own `bclr 20,0`. Skips and their reasons are
//! recorded in `work/phase15/lane-P2.md`.

use crate::platform;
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
