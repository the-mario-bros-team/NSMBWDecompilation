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
//! | `0x80015C10` | 208 B | Coin motion/fade used by `small_score_execute`; removes the only `partial` |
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

use crate::game::layouts::{Dat802ee0e8, Dat802ee148, Dat802ee180, Dat802ee4e0, Dat80354e60, Dat80354e90, Dat8042b6bc, Obj80025d20Record, Obj8002e5c0Record};
use crate::game::layouts::{Obj80014bf0Extent, Obj8001fe60Source, Obj80020d60, Obj80021010, Obj80035bb0, RecWarningNunchukExecuteStateExitWait, RecWarningOtherExecuteStateExitWait, RecWarningYoKoExecuteStateExitWait};
use crate::game::layouts::{D3dProc, DAcPy, DActor, DaEnBlockMain, DaEnDoor, DaEnShell, EGGCapTexture, LytTextBox, Obj80014a30, Obj80014ad0, Obj80014bf0, Obj80015860, Obj80015ad0, Obj80016760, Obj800168b0, Obj80016920, Obj80016940, Obj80016960, Obj800179e0, Obj80017ce0, Obj800180f0, Obj80018180, Obj800181f0, Obj80019120, Obj800191201D8, Obj8001b600, Obj8001bb10, Obj8001be80, Obj8001be80Target, Obj8001d770Parent, Obj8001ddb0, Obj8001ddb0This, Obj8001f3e0Parent, Obj8001fe60, Obj800205b0, Obj80020ff0, Obj800211b0, Obj800211b0This, Obj80022600, Obj80023980Parent, Obj80025d20, Obj800268d0Parent, Obj80027010Parent, Obj80027470, Obj8002a860Parent, Obj8002c890Parent, Obj8002e5c0, Obj8002ec70Parent, Obj80030f00Parent, Obj80032f00Parent, Obj80034120, Obj80034700, Obj800353f0Parent, Obj80036650Parent, Obj8003c710Parent, Obj8003d8f0Parent, Obj8003ed70};
use crate::platform::{self, read_u32, write_u32, read_u8, read_u16, read_f32, write_u8, write_u16, write_f32, call0, call1, call2, call3, call4, call5, call6, call7};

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
pub unsafe fn compare_name_after_colon_800142a0(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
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
pub unsafe fn release_resource_800149c0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8016_A030, this as u32, 0);
        if flags > 0 {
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
pub unsafe fn release_object_80015e40(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Admits an object through its `+0x0C` virtual method and stores it at
/// `this + 0x0C`.
///
/// Same shape as [`store_object_if_refused_80012780`](crate::subsystems::r80005_80014::store_object_if_refused_80012780).
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800168B0`.
/// - Address: `0x800168B0`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x8001690C`.
/// - Table: slot `1` of `0x802FFB50` (word at `0x802FFB54`), role unknown.
/// - Observed: `lwz r12,0(r31)`/`lwz r12,0x0C(r12)`, `r3 = r31` and
///   `bcctr 20,0`; `bne 0x800168F4` at `0x800168E4`: on a zero result
///   `stw r31,0x0C(r30)` and `addi r3,r30,4`; otherwise `li r3,0`.
///
/// # Arguments
/// * `this` - container whose `+0x0C` word receives the object.
/// * `object` - candidate object; its vtable slot `+0x0C` decides.
///
/// # Returns
/// `this + 4` when the predicate returns zero, otherwise `0`.
///
/// # Safety
/// `object` must carry a valid vtable at `+0`, and `this` must be writable at
/// `+0x0C`.
///
/// # Confidence
/// medium - the vtable slot, store and both returns are literal; the predicate's
/// meaning is inferred from the admission shape.
pub unsafe fn store_object_if_refused_800168b0(this: usize, object: u32) -> u32 {
    let obj800168b0 = Obj800168b0::at(this);
    let vtable = read_u32(object as usize) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
    let admitted = platform::call1(target, object);
    if admitted == 0 {
        obj800168b0.set_unk_c(object);
        this.wrapping_add(4) as u32
    } else {
        0
    }
}
// Lane P2 (s02, `0x8002xxxx`) note: the definitions below were found by wave
// 226 as function starts with no `functions.tsv` row. They never get a ledger
// row; each carries `# Original (untabled)` and stays here until a subsystem
// owner promotes it. See `work/phase15/lane-P2.md`.

use crate::runtime::cpp::{ptmf_scall, Descriptor};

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
pub unsafe fn release_object_8002c790(this: usize, flag: i32) -> usize {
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
/// - Observed: the same sequence as [`release_object_8002c790`] - null guard, destructor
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
/// high - identical instruction sequence to [`release_object_8002c790`] at a different
/// vtable slot.
pub unsafe fn release_object_8002ebb0(this: usize, flag: i32) -> usize {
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
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`release_object_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`release_object_8002c790`] at a different
/// vtable slot.
pub unsafe fn release_object_80030e30(this: usize, flag: i32) -> usize {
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
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`release_object_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`release_object_8002c790`] at a different
/// vtable slot.
pub unsafe fn release_object_80032e30(this: usize, flag: i32) -> usize {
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
pub unsafe fn release_object_80036330(this: usize, flag: i32) -> usize {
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
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`release_object_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`release_object_8002c790`] at a different
/// vtable slot.
pub unsafe fn release_object_8003c630(this: usize, flag: i32) -> usize {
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
///   guard, `0x802B9280(this)`, return `this`; same sequence as [`release_object_8002c790`].
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - identical instruction sequence to [`release_object_8002c790`] at a different
/// vtable slot.
pub unsafe fn release_object_8003d830(this: usize, flag: i32) -> usize {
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
/// [`crate::bosses::boss::s_f_state_id_d_en_boss_is_same_name`]; every branch and call is literal.
pub unsafe fn compare_name_after_colon_80037d80(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize, this as u32);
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
pub unsafe fn call_ptmf_scall_8002cae0(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`call_ptmf_scall_8002cae0`].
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
pub unsafe fn call_ptmf_scall_80031150(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`call_ptmf_scall_8002cae0`].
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
pub unsafe fn call_ptmf_scall_80033150(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`call_ptmf_scall_8002cae0`].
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
pub unsafe fn call_ptmf_scall_80035640(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`call_ptmf_scall_8002cae0`].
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
pub unsafe fn call_ptmf_scall_800368a0(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80040890 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80040890`.
/// - Address: `0x80040890`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x800408BC`; the `+0x18` sibling [`crate::runtime::cpp::s_f_state_id_execute_state_08c0`]
///   follows immediately.
/// - Table: slot `8` of `0x80306998` (word at `0x803069B8`), an 11-slot
///   function table.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12`,
///   `bl 0x802DCBFC`, nop, epilogue; identical to [`call_ptmf_scall_8002cae0`]. The
///   `+0x18` sibling is [`crate::runtime::cpp::s_f_state_id_execute_state_08c0`].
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
pub unsafe fn call_ptmf_scall_80040890(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn start_fade_in_8001bb10(this: usize) {
    let obj8001bb10 = Obj8001bb10::at(this);
    if crate::ui::lyt::m_fader_base_fade_in(this) {
        obj8001bb10.set_unk_1bc(0);
    }
}

/// Arms the `wipeCircle` fade-out phase and selects state record `2`.
///
/// Same body as [`start_fade_in_8001bb10`] through the `+0x04 -> 3` helper; the selector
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
///   [`start_fade_in_8001bb10`].
///
/// # Arguments
/// * `this` - live `wipeCircle` scene whose `+0x04`/`+0x0C`/`+0x1BC` are
///   writable.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`start_fade_in_8001bb10`].
///
/// # Confidence
/// high - only the immediate (`2`) and the helper address differ from
/// [`start_fade_in_8001bb10`].
pub unsafe fn start_fade_out_8001bb50(this: usize) {
    let obj8001bb10 = Obj8001bb10::at(this);
    if crate::ui::lyt::m_fader_base_fade_out(this) {
        obj8001bb10.set_unk_1bc(2);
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
pub unsafe fn select_phase_flags_8001be80(this: usize) {
    let obj8001be80 = Obj8001be80::at(this);
    if platform::call2(0x800C_9610, (this + 0x14) as u32, 0xFFFF_FFFF) != 0 {
        return;
    }
    let vtable = obj8001be80.unk_0() as usize;
    let get_phase = platform::read_u32(vtable + 0x10) as usize;
    if platform::call1(get_phase, this as u32) == 2 {
        obj8001be80.set_unk_4(1);
        obj8001be80.set_unk_8(obj8001be80.unk_8() | 0x01);
        let target = obj8001be80.unk_1ac() as usize;
        let target_view = Obj8001be80Target::at(target);
        target_view.set_unk_bb(target_view.unk_bb() & 0xFE);
    } else {
        obj8001be80.set_unk_4(0);
        obj8001be80.set_unk_8(obj8001be80.unk_8() | 0x02);
    }
    obj8001be80.set_unk_1b4(3);
}

/// wipeKuppa descriptor handler 1: same body as [`select_phase_flags_8001be80`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C430`.
/// - Address: `0x8001C430`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x8001C4C8`; one zero word follows.
/// - Table: slot `0` of `0x802EE0AC` (word at `0x802EE0AC`), the third word of
///   descriptor 1 in the `wipeKuppa` state table `0x802EE098`.
/// - Observed: word-for-word equal to [`select_phase_flags_8001be80`] apart from the
///   `bl 0x800C9610` displacement.
///
/// # Arguments
/// * `this` - wipeKuppa scene with the same layout contract.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`select_phase_flags_8001be80`].
///
/// # Confidence
/// high - identical instruction stream.
pub unsafe fn forward_8001c430(this: usize) {
    select_phase_flags_8001be80(this);
}

/// wipeMario descriptor handler 1: same body as [`select_phase_flags_8001be80`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C950`.
/// - Address: `0x8001C950`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x8001C9E8`; one zero word follows.
/// - Table: slot `0` of `0x802EE0D4` (word at `0x802EE0D4`), the third word of
///   descriptor 1 in the `wipeMario` state table `0x802EE0C0`.
/// - Observed: word-for-word equal to [`select_phase_flags_8001be80`] apart from the `bl`
///   displacement.
///
/// # Arguments
/// * `this` - wipeMario scene with the same layout contract.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`select_phase_flags_8001be80`].
///
/// # Confidence
/// high - identical instruction stream.
pub unsafe fn forward_8001c950(this: usize) {
    select_phase_flags_8001be80(this);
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
pub unsafe fn release_object_8001d6b0(this: usize, flag: i32) -> usize {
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
/// - Observed: the same guards as [`release_object_8001d6b0`]; the destructor call is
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
pub unsafe fn release_object_80025fe0(this: usize, flag: i32) -> usize {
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
/// - Observed: the same guards as [`release_object_8001d6b0`]; the destructor call is
///   `0x80095130(this, 0)` and the release is `0x80162920(this)`, the heap path
///   already documented by [`release_object_80036330`].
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
pub unsafe fn release_object_80026dc0(this: usize, flag: i32) -> usize {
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
/// the missing destructor call distinguishes it from [`release_object_8001d6b0`].
pub unsafe fn release_object_80026040(this: usize, flag: i32) -> usize {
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
/// [`crate::bosses::boss_demo::s_f_state_virtual_id_da_boss_demo_super_id`] walker at `0x8001D850` for the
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
pub unsafe fn get_base_state_number_8001d770(this: usize) -> u32 {
    let mut parent = this;
    for _ in 0..5 {
        let child = Obj8001d770Parent::at(parent).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
        if platform::call1(probe, child as u32) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        // observed: `+0x30` is loaded again after each probe.
        parent = Obj8001d770Parent::at(parent).unk_30() as usize;
    }
    // observed: the helper gets the fifth probed child itself.
    let found = platform::call1(0x8001_D850, parent as u32) as usize;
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
/// - Observed: instruction-for-instruction the same as [`get_base_state_number_8001d770`] except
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
/// Same chain contract as [`get_base_state_number_8001d770`].
///
/// # Confidence
/// high - identical shape to [`get_base_state_number_8001d770`] with only the helper address
/// changed.
pub unsafe fn get_inherited_state_number_80023980(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80023980Parent::at(parent).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
        if platform::call1(probe, child as u32) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if step != 4 {
            parent = Obj80023980Parent::at(parent).unk_30() as usize;
        }
    }
    let child = Obj80023980Parent::at(parent).unk_30() as usize;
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
/// match [`call_ptmf_scall_8002cae0`].
pub unsafe fn call_ptmf_scall_8001d9c0(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn scale_value_by_count_800205b0(this: usize, value: u32) -> f32 {
    let obj800205b0 = Obj800205b0::at(this);
    let count = obj800205b0.unk_5fc();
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
pub unsafe fn rotate_joint_angle_80025d20(this: usize, mode: u32, joint: u32) {
    let obj80025d20 = Obj80025d20::at(this);
    let angle_off = match mode {
        0x0B => 0x704,
        0x0E => 0x706,
        _ => return,
    };
    let record = obj80025d20.unk_4() as usize;
    let raw = Obj80025d20Record::at(record).unk_0_by_1(angle_off) as i16 as i32;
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
/// [`compare_name_after_colon_80037d80`] and [`crate::bosses::boss::s_f_state_id_d_en_boss_is_same_name`]; every branch and
/// call is literal.
pub unsafe fn compare_name_after_colon_8002bd20(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize, this as u32);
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
pub unsafe fn noop_80014ef0() {}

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
pub unsafe fn noop_80014f00() {}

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
pub unsafe fn noop_80015c00() {}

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
pub unsafe fn noop_80026da0() {}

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
pub unsafe fn noop_80026db0() {}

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
pub unsafe fn noop_8002a1f0() {}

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
pub unsafe fn noop_8002a220() {}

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
pub unsafe fn da_en_door_initialize_state_search() {}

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
pub unsafe fn da_en_door_finalize_state_search() {}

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
pub unsafe fn da_en_door_finalize_state_dummy() {}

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
pub unsafe fn da_en_door_finalize_state_close() {}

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
pub unsafe fn da_en_door_finalize_state_wait() {}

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
pub unsafe fn da_en_obj_coin_block_initialize_state_serch_rail_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_serch_rail_id() {}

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
pub unsafe fn da_en_obj_coin_block_initialize_state_serch_obj_pol_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_serch_obj_pol_id() {}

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
pub unsafe fn da_en_obj_coin_block_initialize_state_serch_water_move_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_serch_water_move_id() {}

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
pub unsafe fn da_en_obj_coin_block_initialize_state_serch_spin_lift_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_serch_spin_lift_id() {}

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
pub unsafe fn da_en_obj_coin_block_initialize_state_serch_spin_lift_child_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_serch_spin_lift_child_id() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_coin_wait() {}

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
pub unsafe fn da_en_obj_coin_block_finalize_state_block_wait() {}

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
pub unsafe fn da_en_togezo_base_finalize_state_walk() {}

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
pub unsafe fn da_en_togezo_base_finalize_state_turn() {}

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
pub unsafe fn warning_battery_finalize_state_disp_wait() {}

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
pub unsafe fn warning_battery_finalize_state_open_anime_end_wait() {}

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
pub unsafe fn warning_battery_initialize_state_low_battery_anime_end_wait() {}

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
pub unsafe fn warning_battery_finalize_state_low_battery_anime_end_wait() {}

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
pub unsafe fn warning_battery_finalize_state_disp_end_wait() {}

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
pub unsafe fn warning_battery_finalize_state_exit_anime_end_wait() {}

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
pub unsafe fn warning_error_info_initialize_state_disp_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_disp_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_open_anime_end_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_button_change() {}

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
pub unsafe fn warning_error_info_finalize_state_button_hit_anime_end_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_disp_end_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_hit_anime_end_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_exit_anime_end_wait() {}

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
pub unsafe fn warning_error_info_finalize_state_file_delete_wait() {}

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
pub unsafe fn warning_error_info_initialize_state_infinity_disp() {}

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
pub unsafe fn warning_error_info_execute_state_infinity_disp() {}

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
pub unsafe fn warning_error_info_finalize_state_infinity_disp() {}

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
pub unsafe fn noop_8001fa40() {}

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
pub unsafe fn noop_8001fa50() {}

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
pub unsafe fn noop_8001fa60() {}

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
pub unsafe fn noop_8001fcd0() {}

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
pub unsafe fn noop_8001fe40() {}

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
pub unsafe fn noop_80020390() {}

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
pub unsafe fn noop_800203b0() {}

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
pub unsafe fn noop_80026120() {}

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
pub unsafe fn noop_80026130() {}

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
pub unsafe fn noop_80026d90() {}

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
pub unsafe fn create_half_size_surface_80014a30(this: u32, arg2: u32, arg3: u32, arg4: u32) {
    let d3d_proc = D3dProc::at(this as usize);
    let record = platform::read_u32(platform::read_u32(0x8042_A480) as usize);
    let record_view = Obj80014a30::at(record as usize);
    let width = record_view.unk_4() >> 1;
    let height = record_view.unk_6() >> 1;
    let surface = platform::call3(0x802D_3700, width as u32, height as u32, 6);
    d3d_proc.set_unk_8(surface);
    platform::call3(0x8000_7510, this, arg2, 0);
    let object = d3d_proc.unk_4();
    platform::call2(0x8025_7640, object, arg3);
    let object = d3d_proc.unk_4();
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
pub unsafe fn noop_80015e30() {}

// ---------------------------------------------------------------------------
// 0x8001CD20 - refslice r01 (unreferenced .text prologue)
// ---------------------------------------------------------------------------

/// Writes each player's lives into the object at `r13-0xA930` (the results'
/// counters), after `0x800CEB80` has refreshed that object.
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
pub unsafe fn register_four_handlers_8001cd20() {
    let manager = platform::read_u32(0x8042_9FB0);
    if manager == 0 {
        return;
    }
    platform::call1(0x800C_EB80, manager);
    let mut i = 0u32;
    while i < 4 {
        let slot = Dat80354e60::at(0x8035_4E60).unk_0_by_4(i as usize);
        let handler = Dat80354e90::at(0x8035_4E90).unk_0_by_4(slot as usize);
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
pub unsafe fn handle_bullet_collision_8001ddb0(this: u32, other: u32) {
    let other_view = Obj8001ddb0::at(other as usize);
    let obj8001ddb0_this = Obj8001ddb0This::at(this as usize);
    let inner_other = other_view.unk_4();
    let inner_other_view = DActor::at(inner_other as usize);
    let inner_this = obj8001ddb0_this.unk_4();
    let inner_this_view = DActor::at(inner_this as usize);
    let state = inner_other_view.kind();
    if state == 1 {
        if platform::call3(0x8001_E0B0, inner_this, this, other) != 0 {
            obj8001ddb0_this.set_unk_a1(obj8001ddb0_this.unk_a1() | 2);
        } else {
            let vt = inner_other_view.as_d_base_actor().as_d_base().unk_60() as usize;
            let method = platform::read_u32(vt + 0x3F0) as usize;
            if platform::call1(method, inner_other) == 0 {
                platform::call2(0x8001_E850, inner_this, inner_other);
            }
        }
        return;
    }
    if state == 2 {
        let vt = inner_other_view.as_d_base_actor().as_d_base().unk_60() as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, inner_other);
        if platform::read_u8(kind as usize) >= 4 || other_view.unk_2d() == 0x0F {
            return;
        }
        if platform::call3(0x8001_E100, inner_this, this, other) != 0 {
            obj8001ddb0_this.set_unk_a1(obj8001ddb0_this.unk_a1() | 2);
        } else {
            let vt = inner_other_view.as_d_base_actor().as_d_base().unk_60() as usize;
            let method = platform::read_u32(vt + 0x3F0) as usize;
            if platform::call1(method, inner_other) == 0 {
                platform::call2(0x8001_E850, inner_this, inner_other);
            }
        }
        return;
    }
    if other_view.unk_2d() == 9 {
        let vt = inner_this_view.as_d_base_actor().as_d_base().unk_60() as usize;
        let method = platform::read_u32(vt + 0x15C) as usize;
        if platform::call1(method, inner_this) != 0 {
            obj8001ddb0_this.set_unk_a1(obj8001ddb0_this.unk_a1() | 2);
        }
    }
    if other_view.unk_2d() == 0x13 {
        let vt = inner_this_view.as_d_base_actor().as_d_base().unk_60() as usize;
        let method = platform::read_u32(vt + 0x160) as usize;
        if platform::call2(method, inner_this, other) != 0 {
            obj8001ddb0_this.set_unk_a1(obj8001ddb0_this.unk_a1() | 2);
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
pub unsafe fn record_block_hit_from_actor_80020d60(this: u32, actor: u32) {
    let actor_view = DActor::at(actor as usize);
    let da_en_block_main = DaEnBlockMain::at(this as usize);
    let state = actor_view.kind();
    if (state == 1 || state == 2) && actor != 0 {
        if da_en_block_main.unk_689() == 0
            && da_en_block_main.unk_660() != 0
        {
            let first = platform::call2(0x8005_6CF0, actor, 28);
            let second = if first == 0 {
                platform::call2(0x8005_6CF0, actor, 31)
            } else {
                0
            };
            if first != 0 || second != 0 {
                da_en_block_main.set_foot_flags(da_en_block_main.foot_flags() | 1);
            }
        }
        let vt = actor_view.as_d_base_actor().as_d_base().unk_60() as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, actor);
        let byte = platform::read_u8(kind as usize);
        let index = byte as i8 as i32;
        if index != -1 {
            let dest = this.wrapping_add(index as u32);
            let dest_view = Obj80020d60::at(dest as usize);
            dest_view.set_unk_668(byte);
            dest_view.set_unk_685(1);
        }
        let first = platform::call2(0x8005_6CF0, actor, 28);
        let second = if first == 0 {
            platform::call2(0x8005_6CF0, actor, 31)
        } else {
            0
        };
        if first != 0 || second != 0 {
            da_en_block_main.set_hit_type(2);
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
///   `0x08` stores `1` at `this+0x64C`, then `0x80020ED0(this, actor, arg)`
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
pub unsafe fn route_block_hit_callback_80021010(this: u32, actor: u32, arg: u32) {
    let da_en_block_main = DaEnBlockMain::at(this as usize);
    let actor_view = DActor::at(actor as usize);
    let flags = da_en_block_main.hit_mask();
    if flags & 0x28 != 0 {
        if flags & 0x08 != 0 {
            da_en_block_main.set_unk_64c(1);
        }
        platform::call3(0x8002_0ED0, this, actor, arg);
        return;
    }
    let state = actor_view.kind();
    if state == 1 || state == 2 {
        let vt = actor_view.as_d_base_actor().as_d_base().unk_60() as usize;
        let method = platform::read_u32(vt + 0x6C) as usize;
        let kind = platform::call1(method, actor);
        let byte = platform::read_u8(kind as usize);
        let index = byte as i8 as i32;
        if index != -1 {
            let dest = this.wrapping_add(index as u32);
            let dest_view = Obj80021010::at(dest as usize);
            dest_view.set_unk_681(arg.wrapping_add(1) as u8);
            dest_view.set_unk_670(byte);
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
pub unsafe fn noop_80021140() {}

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
pub unsafe fn noop_80021150() {}

// ---------------------------------------------------------------------------
// Unreferenced `.text` starts (slice `r02`, no data pointer names them)
// ---------------------------------------------------------------------------

/// Bounces an actor off a surface and clears its vertical speed.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800211B0`.
/// - Address: `0x800211B0`, extent `200` bytes, ending at the `bclr 20,0` at
///   `0x80021274`.
/// - Table: none - no data pointer names this start; it was found by
///   `scan-text.mjs` as a prologue-shaped `.text` entry.
/// - Observed: `stwu r1,-0x30`; saves `f31`, `r30`, `r31`; `r31 = *(r4+4)`;
///   returns when `r31 == 0`, when `*(f32)(r31+0xEC) >= 0`, when `f1 >= 0`, or
///   when `*(u8)(*(r3+4)+0x68C) != 0`; `*(u16)(host+0x662) = 1`; virtual slot
///   `+0x6C` on `r31`; copies the returned byte to `host+0x694`; then
///   `*(f32)(r31+0xB0) -= 2.0 * f1` and `*(f32)(r31+0xEC) = 0`.
///
/// # Arguments
/// * `this` - controller object whose `+4` word points at the receiving actor.
/// * `record` - record whose `+4` word points at the bounced actor (`r4`).
/// * `f1` - negative bounce distance multiplier.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 4`, `record + 4`, the two actors and the virtual slot must be live.
///
/// # Confidence
/// medium - every branch and store is literal; the field roles are inferred.
pub unsafe fn stop_falling_actor_on_block_800211b0(this: usize, record: u32, f1: f32) {
    let record_view = Obj800211b0::at(record as usize);
    let obj800211b0_this = Obj800211b0This::at(this);
    let actor = record_view.unk_4() as usize;
    let actor_view = DActor::at(actor);
    if actor == 0 {
        return;
    }
    if !(actor_view.as_d_base_actor().speed().y() > 0.0f32 && f1 > 0.0f32) {
        return;
    }
    let host = obj800211b0_this.unk_4() as usize;
    let host_view = DaEnBlockMain::at(host);
    if host_view.unk_68c() != 0 {
        return;
    }
    host_view.set_unk_662(1);
    let vtable = actor_view.as_d_base_actor().as_d_base().unk_60() as usize;
    let method = platform::read_u32(vtable + 0x6C) as usize;
    let result = platform::call1(method, actor as u32) as usize;
    host_view.set_hit_player(platform::read_u8(result));
    let y = actor_view.as_d_base_actor().pos().y();
    actor_view.as_d_base_actor().pos().set_y(y - 2.0f32 * f1);
    actor_view.as_d_base_actor().speed().set_y(0.0f32);
}

/// Spawns one of two dust effects at an actor's feet, offset by a state table.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80021910`.
/// - Address: `0x80021910`, extent `268` bytes, ending at the `bclr 20,0` at
///   `0x80021A18`.
/// - Table: none - no data pointer names this start.
/// - Observed: builds `(x, y, z)` from `+0xAC/+0xB0/+0xB4`; `z` is `-2500`
///   when `*(+0x690) == 2` or `*(u8)(+0x38F) == 0`, else `1500`; the byte at
///   `+0x68D` becomes a table index (`max((u8)(b-2), 1)`); mode `r4 == 3`
///   raises `y` by `24`, otherwise `bl 0x8016C890(0x80301E98, 0, &scratch, 0,
///   0)` with `scratch = (x, y + 0x8042B2D0[i], 5500)` and `y += 0x8042B2D8[i]`;
///   finally `bl 0x80064610(329, 0, &pos, 0, terrain)`.
///
/// # Arguments
/// * `this` - actor whose `+0xAC`/`+0xB0`/`+0xB4` position is used.
/// * `mode` - `3` selects the flat `24` height, any other value the tables.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be a live actor; the SDA tables and effect id `329` must be the
/// ones the shipped image carries.
///
/// # Confidence
/// medium - every load, table offset and call argument is literal; the effect
/// identities and the `+0x68D` state meaning are inferred.
pub unsafe fn spawn_block_effect_and_actor_80021910(this: usize, mode: u32) {
    let da_en_block_main = DaEnBlockMain::at(this);
    let x = da_en_block_main.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().pos().x();
    let mut y = da_en_block_main.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().pos().y();
    let z = if da_en_block_main.unk_690() == 2
        || da_en_block_main.as_d_en().as_d_actor_multi_state().as_d_actor().layer() == 0
    {
        -2500.0f32
    } else {
        1500.0f32
    };
    let raw = da_en_block_main.move_dir().wrapping_sub(2);
    let index = if (raw as i8) < 0 { 1u8 } else { raw };
    let offset = index as usize * 4;
    if mode == 3 {
        y += 24.0f32;
    } else {
        let scratch = crate::platform::GuestLocal::new([
            x,
            y + platform::read_f32(0x8042_B2D0usize + offset),
            5500.0f32,
        ]);
        platform::call5(
            0x8016_C890,
            0x8030_1E98,
            0,
            scratch.as_mut_ptr() as u32,
            0,
            0,
        );
        y += platform::read_f32(0x8042_B2D8usize + offset);
    }
    let pos = crate::platform::GuestLocal::new([x, y, z]);
    platform::call5(
        0x8006_4610,
        329,
        0,
        pos.as_mut_ptr() as u32,
        0,
        da_en_block_main.as_d_en().as_d_actor_multi_state().as_d_actor().layer() as u32,
    );
}

/// Dispatches an actor event to the state-machine helpers at this address band.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80022600`.
/// - Address: `0x80022600`, extent `196` bytes, ending at the `bclr 20,0` at
///   `0x800226C0`.
/// - Table: none - no data pointer names this start.
/// - Observed: `r6 = *(u32)(r4+0x10)`; event `4` calls
///   `0x80022370(this,4,(i8)*(r4+0x0C))` and, on success, `0x80022390(this)`;
///   a zero answer calls `0x80022810(this,r4,0)`, a non-zero one
///   `0x80022B10(this,r4,result,0)`; event `14` calls `0x80022810(this,r4,0)`;
///   any other event calls the same helper when `*(u8)(0x802EE308 + event)` is
///   non-zero.
///
/// # Arguments
/// * `this` - actor receiving the event.
/// * `record` - event record whose `+0x10` is the id and `+0x0C` a flag byte.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// The event table at `0x802EE308` must cover the id and `this` must be the
/// actor class the helpers expect.
///
/// # Confidence
/// medium - the ids, helper addresses and branch polarity are literal; the
/// event meanings are inferred.
pub unsafe fn dispatch_block_content_event_80022600(this: usize, record: u32) {
    let base = record as usize;
    let base_view = Obj80022600::at(base);
    let event = base_view.unk_10();
    if event == 4 {
        let flag = base_view.unk_c() as i8 as u32;
        if platform::call3(0x8002_2370, this as u32, 4, flag) != 0 {
            let result = platform::call1(0x8002_2390, this as u32);
            if result == 0 {
                platform::call3(0x8002_2810, this as u32, record, 0);
            } else {
                platform::call4(0x8002_2B10, this as u32, record, result, 0);
            }
        }
    } else if event == 14 {
        platform::call3(0x8002_2810, this as u32, record, 0);
    } else if platform::read_u8(0x802E_E308usize + event as usize) != 0 {
        platform::call3(0x8002_2810, this as u32, record, 0);
    }
}

/// Second event handler for the same record family as [`dispatch_block_content_event_80022600`].
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800226D0`.
/// - Address: `0x800226D0`, extent `148` bytes, ending at the `bclr 20,0` at
///   `0x80022760`.
/// - Table: none - no data pointer names this start.
/// - Observed: event `4` calls `0x80022370(this,4,(i8)*(r4+0x0C))` and returns
///   when it answers non-zero; event `14` calls `0x80022810(this,r4,1)`; the
///   common tail returns when `*(u8)(0x802EE308 + *(u32)(r4+0x10)) != 0`,
///   otherwise calls `0x80022810(this,r4,1)`.
///
/// # Arguments
/// * `this` - actor receiving the event.
/// * `record` - event record with the id at `+0x10` and a flag byte at `+0x0C`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Same contract as [`dispatch_block_content_event_80022600`].
///
/// # Confidence
/// medium - the branches, ids and helper calls are literal; the meaning of the
/// `1` selector and the event table is inferred.
pub unsafe fn dispatch_block_content_event_alt_800226d0(this: usize, record: u32) {
    let base = record as usize;
    let base_view = Obj80022600::at(base);
    let event = base_view.unk_10();
    if event == 4 {
        let flag = base_view.unk_c() as i8 as u32;
        if platform::call3(0x8002_2370, this as u32, 4, flag) != 0 {
            return;
        }
    } else if event == 14 {
        platform::call3(0x8002_2810, this as u32, record, 1);
    }
    let event = base_view.unk_10();
    if platform::read_u8(0x802E_E308usize + event as usize) != 0 {
        return;
    }
    platform::call3(0x8002_2810, this as u32, record, 1);
}

/// Installs one of three static descriptor sets on the sub-object at `+0x1EC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027470`.
/// - Address: `0x80027470`, extent `152` bytes, ending at the `bclr 20,0` at
///   `0x80027504`.
/// - Table: none - no data pointer names this start.
/// - Observed: `r7 = 0x802EE450`; mode `0` calls
///   `0x8006D090(this+0x1EC, this, r7+0x48, r7+0x54, r7+0x60)`, mode `2` the
///   same call with `r7+0x6C/r7+0x78/r7+0x84`, any other mode with
///   `r7+0x48/0/r7+0x60`; then `*(u32)(this+0x740) = 0`.
///
/// # Arguments
/// * `this` - actor owning the `+0x1EC` sub-object and the `+0x740` mode word.
/// * `mode` - selects the descriptor triple (`0`, `2`, or other).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x1EC` and `this + 0x740` must be writable and the static
/// descriptors at `0x802EE450` live.
///
/// # Confidence
/// medium - the three descriptor triples and the store are literal; the mode
/// meanings are inferred.
pub unsafe fn set_collision_sensors_80027470(this: usize, mode: u32) {
    let obj80027470 = Obj80027470::at(this);
    const BASE: u32 = 0x802E_E450;
    let (r5, r6, r7) = if mode == 0 {
        (BASE + 0x48, BASE + 0x54, BASE + 0x60)
    } else if mode == 2 {
        (BASE + 0x6C, BASE + 0x78, BASE + 0x84)
    } else {
        (BASE + 0x48, 0, BASE + 0x60)
    };
    platform::call5(
        0x8006_D090,
        this as u32 + 0x1EC,
        this as u32,
        r5,
        r6,
        r7,
    );
    obj80027470.set_unk_740(0);
}

/// Initialises the two descriptor records at `+0x728`/`+0x734` and installs a
/// mode-specific triple on the `+0x1EC` sub-object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027510`.
/// - Address: `0x80027510`, extent `224` bytes, ending at the `bclr 20,0` at
///   `0x800275EC`.
/// - Table: none - no data pointer names this start.
/// - Observed: stores `0x8000`/`0`/`0x8000`/`0` at `+0x728/+0x72C/+0x734/
///   +0x738`; mode `0` sets `+0x730 = 0x1000`, `+0x73C = 0x10000` and calls
///   `0x8006D090(this+0x1EC,this,this+0x728,this+0x734,0x802EE4B0)`; mode `2`
///   sets `+0x730 = 0xFFFF8000`, `+0x73C = 0x8000` and the same call with
///   `0x802EE4D4`; any other mode uses `0x802EE4B0` and a zero `r6`; then
///   `*(u32)(this+0x740) = 0`.
///
/// # Arguments
/// * `this` - actor owning the two records and the `+0x1EC` sub-object.
/// * `mode` - selects the record bounds and descriptor triple.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// All written fields must be live and the static descriptors readable.
///
/// # Confidence
/// medium - every constant and call argument is literal; the record fields'
/// roles are inferred.
pub unsafe fn init_collision_sensors_80027510(this: usize, mode: u32) {
    let obj80027470 = Obj80027470::at(this);
    obj80027470.set_unk_728(0x8000_0000);
    obj80027470.set_unk_72c(0);
    obj80027470.set_unk_734(0x8000_0000);
    obj80027470.set_unk_738(0);
    if mode == 0 {
        obj80027470.set_unk_730(0x1000);
        obj80027470.set_unk_73c(0x0001_0000);
        platform::call5(
            0x8006_D090,
            this as u32 + 0x1EC,
            this as u32,
            this as u32 + 0x728,
            this as u32 + 0x734,
            0x802E_E4B0,
        );
    } else if mode == 2 {
        obj80027470.set_unk_730(0xFFFF_8000);
        obj80027470.set_unk_73c(0x0000_8000);
        platform::call5(
            0x8006_D090,
            this as u32 + 0x1EC,
            this as u32,
            this as u32 + 0x728,
            this as u32 + 0x734,
            0x802E_E4D4,
        );
    } else {
        obj80027470.set_unk_730(0x1000);
        platform::call5(
            0x8006_D090,
            this as u32 + 0x1EC,
            this as u32,
            this as u32 + 0x728,
            0,
            0x802E_E4B0,
        );
    }
    obj80027470.set_unk_740(0);
}

/// Runs a two-branch actor interaction gated by the other actor's `+0x38C`
/// state.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B260`.
/// - Address: `0x8002B260`, extent `248` bytes, ending at the `bclr 20,0` at
///   `0x8002B354`.
/// - Table: none - no data pointer names this start.
/// - Observed: `r31 = *(r4+4)`; returns when `*(u8)(r31+0x38C) != 1`;
///   `r30 = *(r3+4)`; virtual slot `+0x284` on `r30`; when it answers zero,
///   `0x8002B3C0(r30)` then `0x8013F1C0(r31,r30)` must both be non-zero before
///   `*(u32)(r30+0x5D4) = 1`; otherwise `0x8013F100(r31)` must be non-zero and
///   virtual slot `+0x280` (if non-zero) is followed by slot `+0xD4` with
///   `0x803530D0`; both paths end with `*(u8)(this+0xA1) |= 2`.
///
/// # Arguments
/// * `this` - interacting object with the `+0xA1` flag byte.
/// * `other` - record whose `+4` word points at the other actor.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Both actor pointers, their `+0x60` vtables and slots must be live.
///
/// # Confidence
/// medium - the virtual slots, calls and flag update are literal; the state
/// byte's meaning is inferred.
pub unsafe fn try_enter_door_on_player_contact_8002b260(this: usize, other: u32) {
    let other_view = Obj8001ddb0::at(other as usize);
    let obj8001ddb0_this = Obj8001ddb0This::at(this);
    let other_actor = other_view.unk_4() as usize;
    let other_actor_view = DAcPy::at(other_actor);
    if other_actor_view.as_da_pl_base().as_d_actor().kind() != 1 {
        return;
    }
    let actor = obj8001ddb0_this.unk_4() as usize;
    let actor_view = DaEnDoor::at(actor);
    let vtable = actor_view.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().unk_60() as usize;
    if platform::call1(platform::read_u32(vtable + 0x284) as usize, actor as u32) == 0 {
        if platform::call1(0x8002_B3C0, actor as u32) == 0 {
            return;
        }
        if platform::call2(0x8013_F1C0, other_actor as u32, actor as u32) == 0 {
            return;
        }
        actor_view.set_unk_5d4(1);
    } else {
        if platform::call1(0x8013_F100, other_actor as u32) == 0 {
            return;
        }
        if platform::call1(platform::read_u32(vtable + 0x280) as usize, actor as u32) != 0 {
            platform::call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                0x8035_30D0,
            );
        }
    }
    obj8001ddb0_this.set_unk_a1(obj8001ddb0_this.unk_a1() | 2);
}

/// Classifies the terrain under an actor offset by two per-frame queries.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80035BB0`.
/// - Address: `0x80035BB0`, extent `180` bytes, ending at the `bclr 20,0` at
///   `0x80035C60`.
/// - Table: none - no data pointer names this start.
/// - Observed: `bl 0x8006CED0(&local, this)`; `x = local.x + *(r4)`,
///   `y = local.y + *(r4+4)`; `bl 0x80070BA0(terrain,x,y)`; when
///   `result & 0x400 != 0`, `bl 0x80070BF0(terrain,x,y)` returns the low byte,
///   which is passed through when `>= 2`; every other path returns `-1`.
///
/// # Arguments
/// * `this` - actor whose `+0x38F` terrain id is queried.
/// * `offset` - pointer to two floats added to the local position (`r4`).
///
/// # Returns
/// The low byte of the second query when the first query set bit `0x400` and
/// the byte is at least `2`, otherwise `-1`.
///
/// # Safety
/// `offset` must point at two readable floats and the terrain helpers must be
/// the shipped ones.
///
/// # Confidence
/// medium - the two calls and the `0x400`/`>= 2` gates are literal; the terrain
/// query meanings are inferred.
pub unsafe fn probe_terrain_kind_80035bb0(this: usize, offset: u32) -> i32 {
    let offset_view = Obj80035bb0::at(offset as usize);
    let d_actor = DActor::at(this);
    let local = crate::platform::GuestLocal::new([0.0f32; 2]);
    platform::call2(0x8006_CED0, local.as_mut_ptr() as u32, this as u32);
    let x = local[0] + offset_view.unk_0();
    let y = local[1] + offset_view.unk_4();
    let terrain = d_actor.layer() as u32;
    let flags = crate::platform::guest_fn!(0x8007_0BA0, fn(u32, f32, f32) -> u32)(
        terrain, x, y,
    );
    if flags & 0x400 == 0 {
        return -1;
    }
    let kind = crate::platform::guest_fn!(0x8007_0BF0, fn(u32, f32, f32) -> u32)(
        terrain, x, y,
    ) as u8;
    if kind >= 2 {
        kind as i32
    } else {
        -1
    }
}

/// Builds the `0x528..0x7D0` actor sub-objects (including a 4-byte allocation)
/// and returns the object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037EF0`.
/// - Address: `0x80037EF0`, extent `324` bytes, ending at the `bclr 20,0` at
///   `0x80038030`.
/// - Table: none - no data pointer names this start.
/// - Observed: `bl 0x80094E80(this)`; installs `0x80305950` at `+0x60` and on
///   `this+0x528`; `0x80169CD0(this+0x548)`; `0x80168D10(this+0x588)` then
///   `0x80303408` at `+0x588`; `0x8016A5E0(this+0x5D0)`; writes
///   `0x803295D8` then `0x80329548` at `+0x5C4`; `0x802D7AA0(this+0x650)`
///   then `0x80329958` there; clears `+0x764..+0x774`, `+0x778`, `+0x7B0`,
///   `+0x7CC`, `+0x7D0`; `0x802B9210(4)` supplies the `+0x51C` object
///   (`0x80305C50` vtable) after releasing the old one through its slot `+8`;
///   finally `*(u8)(this+0x36D) = 1` and `*(u32)(this+0x4FC) = 3`.
///
/// # Arguments
/// * `this` - actor being constructed.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must have the full `0x7D4`-byte frame and writable vtables.
///
/// # Confidence
/// medium - the construction order, constants and virtual slot are literal;
/// the sub-object roles are inferred.
pub unsafe fn init_shell_actor_80037ef0(this: usize) -> u32 {
    let da_en_shell = DaEnShell::at(this);
    platform::call1(0x8009_4E80, this as u32);
    da_en_shell.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().set_unk_60(0x8030_5950);
    platform::call2(0x8006_9020, this as u32 + 0x528, 0x8030_5950);
    da_en_shell.set_archive(0);
    platform::call1(0x8016_9CD0, this as u32 + 0x548);
    platform::call1(0x8016_8D10, this as u32 + 0x588);
    da_en_shell.set_unk_588(0x8030_3408);
    da_en_shell.set_tex_pat_res(0);
    da_en_shell.set_unk_5c4(0x8032_95D8);
    da_en_shell.set_unk_5c8(0);
    da_en_shell.set_unk_5cc(0);
    platform::call1(0x8016_A5E0, this as u32 + 0x5D0);
    da_en_shell.set_unk_5c4(0x8032_9548);
    da_en_shell.set_unk_5ec(0);
    platform::call1(0x802D_7AA0, this as u32 + 0x650);
    da_en_shell.set_unk_650(0x8032_9958);
    for offset in [0x764usize, 0x768, 0x770, 0x774, 0x778, 0x7B0, 0x7CC] {
        DaEnShell::at(this).set_unk_0_by_1(offset, 0);
    }
    da_en_shell.set_unk_76c(0);
    da_en_shell.set_unk_76d(0);
    da_en_shell.set_unk_7d0(0.0f32);
    let object = platform::call1(0x802B_9210, 4) as usize;
    if object != 0 {
        platform::write_u32(object, 0x8030_5C50);
    }
    let old = da_en_shell.as_d_en().unk_51c() as usize;
    if old != 0 {
        let vtable = platform::read_u32(old) as usize;
        platform::call2(platform::read_u32(vtable + crate::game::vslot::FUMI_CHECK_DTOR) as usize, old as u32, 1);
    }
    da_en_shell.as_d_en().set_unk_51c(object as u32);
    da_en_shell.as_d_en().as_d_actor_multi_state().as_d_actor().set_unk_36d(1);
    da_en_shell.as_d_en().set_unk_4fc(3);
    this as u32
}

/// Advances an actor's step state and runs its contact/ground effect branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027B00`.
/// - Address: `0x80027B00`, extent `512` bytes, ending at the `bclr 20,0` at
///   `0x80027CFC`.
/// - Table: none - no data pointer names this start.
/// - Observed: when `r4 == 0` or `*(f32)(this+0xEC) <= 0` (or NaN), `0x80096F60(this)`
///   must answer non-zero; the `+0x740` counter is incremented (capped at `3`)
///   and multiplies `*(f32)(+0xEC)` by `0x802EE4E0[step]` (by `0.3` when
///   `*(u8)(+0x45D)` is set); step `1` calls `0x8006A4B0(&local,this+0xAC)` and
///   `0x80198C30(manager,570,&local,0)`; step `3` copies the incoming `f1` to
///   `+0xE8` and sets bit `8`; `+0x1F8` gates `0x8006EF40(this+0x1EC,0)` and
///   bit `2` with `+0xEC = -2`; `0x80097050(this)` negates `+0xE8` and sets bit
///   `4`; bits `0x8000`+`0x3` of `+0x274` gate `0x800D9A30(+0x23C, mask, flag,
///   0)` and clear `0x8000` on success; then `0x800275F0(this)` and
///   `0x80097170(this,this+0xAC,1.0)`.
///
/// # Arguments
/// * `this` - actor owning the step counter and effect fields.
/// * `arg` - when non-zero, requires `+0xEC` not above zero to enter the step block.
/// * `arg5` - non-zero halves `+0xE8` after a step.
/// * `f1` - value copied to `+0xE8` when the counter reaches `3`.
///
/// # Returns
/// The OR of the four flag bits set during the update.
///
/// # Safety
/// `this`, its `+0x1EC` sub-object and the SDA manager must be live.
///
/// # Confidence
/// medium - the bit masks, table addresses and call order are literal; the
/// flag meanings and the step table's role are inferred.
pub unsafe fn update_bg_contact_bounce_80027b00(this: usize, arg: u32, arg5: u32, f1: f32) -> u32 {
    let obj80027470 = Obj80027470::at(this);
    let mut flags = 0u32;
    let mut traced = 0u32;
    let mut contact = 0u32;
    if arg == 0 || !(obj80027470.unk_ec() > 0.0f32) {
        let found = platform::call1(0x8009_6F60, this as u32);
        traced = found;
        if found != 0 {
            flags |= 1;
            let mut step = obj80027470.unk_740();
            obj80027470.set_unk_ec(0.0f32);
            if (step as i32) < 3 {
                step = step.wrapping_add(1);
                obj80027470.set_unk_740(step);
                if step == 1 {
                    let local = crate::platform::GuestLocal::new([0u32; 4]);
                    platform::call2(
                        0x8006_A4B0,
                        local.as_mut_ptr() as u32,
                        this as u32 + 0xAC,
                    );
                    platform::call4(
                        0x8019_8C30,
                        platform::read_u32(0x8042_9D60),
                        570,
                        local.as_mut_ptr() as u32,
                        0,
                    );
                }
                let step = obj80027470.unk_740();
                let speed = Dat802ee4e0::at(0x802E_E4E0).unk_0_by_4(step as usize);
                let slowed = obj80027470.unk_45d() != 0;
                obj80027470.set_unk_ec(speed);
                if slowed {
                    obj80027470.set_unk_ec(speed * 0.3f32);
                }
                if arg5 != 0 {
                    let v = obj80027470.unk_e8();
                    obj80027470.set_unk_e8(v * 0.5f32);
                }
            } else {
                obj80027470.set_unk_e8(f1);
                flags |= 8;
            }
        }
    }
    if obj80027470.unk_1f8() != 0 {
        contact = platform::call2(0x8006_EF40, this as u32 + 0x1EC, 0);
        if contact != 0 {
            flags |= 2;
            obj80027470.set_unk_ec(-2.0f32);
        }
    }
    let ground = platform::call1(0x8009_7050, this as u32);
    if ground != 0 {
        flags |= 4;
        let v = obj80027470.unk_e8();
        obj80027470.set_unk_e8(-v);
    }
    let word = obj80027470.unk_274();
    let combined = ground | traced | contact;
    if word & 0x8000 != 0 && word & 0x3 != 0 && obj80027470.unk_23c() != 0 {
        let mut select = 0u32;
        if obj80027470.unk_ec() > 0.0f32 {
            select = 1;
        }
        let mask = (combined & 0x001F_0000) | (combined & 0x0000_6000);
        if platform::call4(
            0x800D_9A30,
            obj80027470.unk_23c(),
            mask,
            select,
            0,
        ) == 0
        {
            let latest = obj80027470.unk_274();
            obj80027470.set_unk_274(latest & !0x8000);
        }
    }
    platform::call1(0x8002_75F0, this as u32);
    crate::platform::guest_fn!(0x8009_7170, fn(u32, u32, f32))(
        this as u32,
        this as u32 + 0xAC,
        1.0f32,
    );
    flags
}

/// Destroys the object through `0x8016A030` and releases its allocation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80014B80`.
/// - Address: `0x80014B80`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x80014BDC`.
/// - Table: slot `0` of `0x802FF678` (word at `0x802FF678`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body (the same test is repeated
///   twice); `bl 0x8016A030(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT`
///   before `bl 0x802B9280(this)`; `mr r3,r30`.
///
/// # Arguments
/// * `this` - object being destroyed; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object `0x8016A030` may destroy and an
/// allocation `0x802B9280` may release.
///
/// # Confidence
/// medium - the guards, call targets and signed test are literal; the
/// destructor's exact contract is inferred.
pub unsafe fn release_object_80014b80(this: usize, flags: i32) -> u32 {
    if this != 0 {
        if this != 0 {
            if this != 0 {
                platform::call2(0x8016_A030, this as u32, 0);
            }
        }
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800169F0`.
/// - Address: `0x800169F0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x80016A1C`.
/// - Table: slot `10` of `0x802FFD8C` (word at `0x802FFDB4`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,36` and
///   `bl 0x802DCBFC` are the entire body; the `nop` after the call is the
///   assembler's branch padding.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// `interface + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `object`'s vtable chain must be live.
///
/// # Confidence
/// high - the four register moves and the dispatcher call are the whole body.
pub unsafe fn call_interface_slot_24_800169f0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Splits a two-part name at `':'` and installs the second part through the
/// `+0x20` virtual method.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80016EE0`.
/// - Address: `0x80016EE0`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80016F64`.
/// - Table: slot `5` of `0x802FFD8C` (word at `0x802FFDA0`), role unknown.
/// - Observed: `bl 0x802E1C40(object, ':')`; on a hit the split point moves
///   one past the colon; `lwz r12,0(r30)`/`lwz r12,0x20(r12)`/`bcctr 20,1`
///   calls the container; `bl 0x802E1C40` on that result; then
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
/// literal; the meaning of the two string halves is inferred. Same body as
/// `compare_name_after_colon_800142a0`.
pub unsafe fn compare_name_after_colon_80016ee0(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

/// Releases the object when it is non-null and `flags` is non-negative.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017020`.
/// - Address: `0x80017020`, extent `64` bytes, ending at `bclr 20,0` at
///   `0x8001705C`.
/// - Table: slot `0` of `0x80300188` (word at `0x80300188`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` and `cmpi cr0,4,r4,0` guard
///   `bl 0x802B9280(this)`; the `bc 4,1` skips it when `r4 < 0`; the
///   epilogue is `mr r3,r31`.
///
/// # Arguments
/// * `this` - object being released; may be null.
/// * `flags` - `r4`; a negative value suppresses the release.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an allocation `0x802B9280` may release.
///
/// # Confidence
/// medium - the two guards, the call and the signed test are literal; the
/// object kind is inferred (the neighbouring `0x800170A0` destructor owns a
/// `+0x18` sub-object).
pub unsafe fn release_object_80017020(this: usize, flags: i32) -> u32 {
    if this != 0 && flags > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this as u32
}

/// Inserts `object` at `this+0xC` after its `+0xC` virtual method answers
/// zero, and returns `this+4`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018180`.
/// - Address: `0x80018180`, extent `96` bytes, ending at `bclr 20,0` at
///   `0x800181DC`.
/// - Table: slot `1` of `0x80300170` (word at `0x80300174`), role unknown.
/// - Observed: `r31 = r4`; `lwz r12,0(r31)`/`lwz r12,0xC(r12)`/`bcctr 20,1`
///   invokes the object's `+0xC` method; when it returns non-zero the body
///   returns `0`; otherwise `stw r31,0xC(r30)` and `addi r3,r30,4`.
///
/// # Arguments
/// * `this` - container receiving the object at `+0xC`.
/// * `object` - candidate inserted when its `+0xC` method returns zero.
///
/// # Returns
/// `this + 4` on success, `0` when the virtual call returned non-zero.
///
/// # Safety
/// `object` must carry a live vtable with a callable `+0xC` slot and `this`
/// must have a writable `+0xC` word.
///
/// # Confidence
/// medium - the slot, store and both returns are literal; the insert/accept
/// relationship is inferred.
pub unsafe fn store_object_if_refused_80018180(this: usize, object: u32) -> u32 {
    let obj80018180 = Obj80018180::at(this);
    let vtable = read_u32(object as usize) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize;
    if platform::call1(target, object) != 0 {
        0
    } else {
        obj80018180.set_unk_c(object);
        (this + 4) as u32
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800182A0`.
/// - Address: `0x800182A0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x800182CC`.
/// - Table: slot `10` of `0x803005AC` (word at `0x803005D4`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,36` and
///   `bl 0x802DCBFC` are the entire body, followed by the branch-padding `nop`.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and `object`'s vtable chain
/// must be live.
///
/// # Confidence
/// high - the four register moves and the dispatcher call are the whole body.
pub unsafe fn call_interface_slot_24_800182a0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Splits a two-part name at `':'` and installs the second part through the
/// `+0x20` virtual method.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80018C10`.
/// - Address: `0x80018C10`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80018C94`.
/// - Table: slot `5` of `0x803005AC` (word at `0x803005C0`), role unknown.
/// - Observed: `bl 0x802E1C40(object, ':')`; on a hit the split point moves
///   one past the colon; `lwz r12,0(r30)`/`lwz r12,0x20(r12)`/`bcctr 20,1`
///   calls the container; `bl 0x802E1C40` on that result; then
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
/// literal; the meaning of the two string halves is inferred. Same body as
/// `compare_name_after_colon_800142a0`.
pub unsafe fn compare_name_after_colon_80018c10(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800194D0`.
/// - Address: `0x800194D0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x800194FC`.
/// - Table: slot `10` of `0x803009BC` (word at `0x803009E4`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,36` and
///   `bl 0x802DCBFC` are the entire body, followed by the branch-padding `nop`.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and `object`'s vtable chain
/// must be live.
///
/// # Confidence
/// high - the four register moves and the dispatcher call are the whole body.
pub unsafe fn call_interface_slot_24_800194d0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Splits a two-part name at `':'` and installs the second part through the
/// `+0x20` virtual method.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80019900`.
/// - Address: `0x80019900`, extent `136` bytes, ending at `bclr 20,0` at
///   `0x80019984`.
/// - Table: slot `5` of `0x803009BC` (word at `0x803009D0`), role unknown.
/// - Observed: `bl 0x802E1C40(object, ':')`; on a hit the split point moves
///   one past the colon; `lwz r12,0(r30)`/`lwz r12,0x20(r12)`/`bcctr 20,1`
///   calls the container; `bl 0x802E1C40` on that result; then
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
/// literal; the meaning of the two string halves is inferred. Same body as
/// `compare_name_after_colon_800142a0`.
pub unsafe fn compare_name_after_colon_80019900(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001A1F0`.
/// - Address: `0x8001A1F0`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8001A21C`.
/// - Table: slot `10` of `0x80300D88` (word at `0x80300DB0`), role unknown.
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,36` and
///   `bl 0x802DCBFC` are the entire body, followed by the branch-padding `nop`.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and `object`'s vtable chain
/// must be live.
///
/// # Confidence
/// high - the four register moves and the dispatcher call are the whole body.
pub unsafe fn call_interface_slot_24_8001a1f0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Clears the SDA owner word, destroys the `+0x14` sub-object and releases the
/// object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001B400`.
/// - Address: `0x8001B400`, extent `112` bytes, ending at `bclr 20,0` at
///   `0x8001B46C`.
/// - Table: slot `0` of `0x80301244` (word at `0x80301244`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body; `li r0,0`/`stw r0,
///   -0x5A50(r13)` clears `0x80429C30`; `bl 0x800C89A0(this+0x14, -1)`;
///   `bl 0x8016DCA0(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`; epilogue `mr r3,r30`.
///
/// # Arguments
/// * `this` - object owning the `+0x14` sub-object; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must own a live `+0x14` sub-object and an allocation
/// `0x802B9280` may release, and `0x80429C30` must be writable.
///
/// # Confidence
/// medium - the SDA slot, both call targets, the `-1` argument and the signed
/// test are literal; the sub-object type is inferred.
pub unsafe fn clear_and_release_8001b400(this: usize, flags: i32) -> u32 {
    if this != 0 {
        write_u32(0x8042_9C30, 0);
        platform::call2(0x800C_89A0, (this + 0x14) as u32, 0xFFFF_FFFF);
        platform::call2(0x8016_DCA0, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Releases the object after its `0x8015F800` teardown.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001F320`.
/// - Address: `0x8001F320`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x8001F374`.
/// - Table: slot `0` of `0x80301B98` (word at `0x80301B98`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body; `li r4,0` and
///   `bl 0x8015F800(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`; epilogue `mr r3,r30`.
///
/// # Arguments
/// * `this` - object being torn down; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object `0x8015F800` may tear down and an
/// allocation `0x802B9280` may release.
///
/// # Confidence
/// medium - the guard, both calls, the zero argument and the signed test are
/// literal; the teardown contract is inferred.
pub unsafe fn release_object_8001f320(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001F630`.
/// - Address: `0x8001F630`, extent `48` bytes, ending at `bclr 20,0` at
///   `0x8001F65C`.
/// - Table: slot `8` of `0x80301B64` (word at `0x80301B84`), role unknown;
///   the same word is installed again at slot `8` of `0x80301B98`
///   (`0x80301BB8`).
/// - Observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,12` and
///   `bl 0x802DCBFC` are the entire body, followed by the branch-padding `nop`.
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Safety
/// `interface + 0xC` must hold a live descriptor and `object`'s vtable chain
/// must be live.
///
/// # Confidence
/// high - the four register moves and the dispatcher call are the whole body.
pub unsafe fn call_interface_slot_c_8001f630(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x0C)
}

/// Releases the object after its `0x8015F800` teardown.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800267F0`.
/// - Address: `0x800267F0`, extent `88` bytes, ending at `bclr 20,0` at
///   `0x80026844`.
/// - Table: slot `0` of `0x803029B4` (word at `0x803029B4`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` guards the body; `li r4,0` and
///   `bl 0x8015F800(this, 0)`; `cmpi cr0,31,r31,0` branches on `LT` before
///   `bl 0x802B9280(this)`; epilogue `mr r3,r30`.
///
/// # Arguments
/// * `this` - object being torn down; may be null.
/// * `flags` - `r4`; a negative value suppresses the freeing call.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object `0x8015F800` may tear down and an
/// allocation `0x802B9280` may release.
///
/// # Confidence
/// medium - the guard, both calls, the zero argument and the signed test are
/// literal; the teardown contract is inferred. Same body as `release_object_8001f320`.
pub unsafe fn release_object_800267f0(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

// ===========================================================================
// Lane P60 (`work/phase15/u2/u01.tsv`) - deleting destructor, five-link
// `+0x30` chain walkers and the `0x802DCBFC` member forwarders at `+0x0C`
// ===========================================================================
//
// The remaining data-referenced standard-prologue starts of the Phase 1.5
// pool. Every address below is preceded by a zero word and starts with a
// `stwu r1` prologue; extents run to the body's own `bclr 20,0`. Shape twins
// that this lane did not claim are listed with their reason in
// `work/phase15/lane-P60.md`.

// ---------------------------------------------------------------------------
// 0x80026F50 - deleting destructor through 0x8015F800
// ---------------------------------------------------------------------------

/// Tears the object down through `0x8015F800` and frees it for a positive
/// flag.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026F50`.
/// - Address: `0x80026F50`, extent `84` bytes, ending at the `bclr 20,0` at
///   `0x80026FA4`; two zero words follow.
/// - Table: slot `0` of `0x80302CE8` (word at `0x80302CE8`), role unknown.
/// - Observed: `cmpi cr0,3,r3,0` skips a null `this`; `li r4,0` then
///   `bl 0x8015F800(this, 0)`; `cmpi` on the saved `r4` and `bc 4,1` skip the
///   release for `flags <= 0`; otherwise `mr r3,r30` and
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object being torn down; may be null.
/// * `flags` - `r4`; only a positive value releases the allocation.
///
/// # Returns
/// `this`.
///
/// # Safety
/// A non-null `this` must be an object `0x8015F800` may tear down and an
/// allocation `0x802B9280` may release.
///
/// # Confidence
/// high - both guards, both calls and the signed test are literal; same body
/// as `0x800267F0` in this file.
pub unsafe fn release_object_80026f50(this: usize, flags: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if flags > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this as u32
}

// ---------------------------------------------------------------------------
// 0x80027010 - five-link `+0x30` chain walker, recursion target 0x800270F0
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x800270F0` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027010`.
/// - Address: `0x80027010`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x800270E8`; one zero word follows.
/// - Table: slot `7` of `0x80302CB4` (word at `0x80302CD0`), role unknown.
/// - Observed: five repetitions of `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0xC(r12)` / `bcctr 20,0`; a non-zero result branches to the
///   epilogue with the current parent in `r31`, a zero advances `r31`; after
///   the fifth zero `lwz r3,0x30(r31)`, `bl 0x800270F0` and `mr r31,r3`;
///   the epilogue calls `0x8015F930(r31)` and returns its `r3`.
///
/// # Arguments
/// * `this` - head of the chain (`r3`); each node stores the next at `+0x30`
///   and a vtable at `+0`.
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Every node reached must be live and expose a readable vtable with a
/// callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the `0x800270F0` call and the
/// `0x8015F930` tail are literal; the slot meanings are inferred.
pub unsafe fn get_base_state_number_80027010(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80027010Parent::at(parent).unk_30() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            parent = Obj80027010Parent::at(parent).unk_30() as usize;
        }
    }
    let child = Obj80027010Parent::at(parent).unk_30() as usize;
    let found = platform::call1(0x8002_70F0, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x80027260 - member forwarder at interface + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027260`.
/// - Address: `0x80027260`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8002728C`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slots `8` and `21` of `0x80302CB4` (words at `0x80302CD4` and
///   `0x80302D08`), role unknown.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`;
///   `bl 0x802DCBFC`; `ori r0,r0,0` (nop); the epilogue returns the
///   dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (`r3`).
/// * `object` - receiver forwarded as the call's `this` (`r4`).
///
/// # Returns
/// Whatever the selected member returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C` and `object` the
/// vtable the dispatcher walks.
///
/// # Confidence
/// high - the argument shuffle, descriptor offset and dispatcher address are
/// literal.
pub unsafe fn call_interface_slot_c_80027260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8002BDB0 - member forwarder at interface + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002BDB0`.
/// - Address: `0x8002BDB0`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8002BDDC`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slot `8` of `0x80303A54` (word at `0x80303A74`), role unknown.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`;
///   `bl 0x802DCBFC`; nop; epilogue; identical to [`call_interface_slot_c_80027260`].
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (`r3`).
/// * `object` - receiver forwarded as the call's `this` (`r4`).
///
/// # Returns
/// Whatever the selected member returns in `r3`.
///
/// # Safety
/// Same contract as [`call_interface_slot_c_80027260`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`call_interface_slot_c_80027260`].
pub unsafe fn call_interface_slot_c_8002bdb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8002C890 - five-link `+0x30` chain walker, recursion target 0x8002C970
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x8002C970` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002C890`.
/// - Address: `0x8002C890`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x8002C968`; one zero word follows.
/// - Table: slot `7` of `0x80303E98` (word at `0x80303EB4`), role unknown.
/// - Observed: five unrolled `lwz r3,0x30(r31)` / vtable `+0x0C` probes;
///   after the fifth zero `bl 0x8002C970`, `mr r31,r3`, then the common
///   `0x8015F930` tail; identical to [`get_base_state_number_80027010`] apart from the recursion
///   target.
///
/// # Arguments
/// * `this` - head of the chain (`r3`).
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Same chain contract as [`get_base_state_number_80027010`].
///
/// # Confidence
/// high - same shape as [`get_base_state_number_80027010`] with only the helper address changed.
pub unsafe fn get_base_state_number_8002c890(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj8002c890Parent::at(parent).unk_30() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            parent = Obj8002c890Parent::at(parent).unk_30() as usize;
        }
    }
    let child = Obj8002c890Parent::at(parent).unk_30() as usize;
    let found = platform::call1(0x8002_C970, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x80030F00 - five-link `+0x30` chain walker, recursion target 0x80030FE0
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x80030FE0` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80030F00`.
/// - Address: `0x80030F00`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x80030FD8`; one zero word follows.
/// - Table: slot `7` of `0x80304888` (word at `0x803048A4`), role unknown.
/// - Observed: five unrolled `lwz r3,0x30(r31)` / vtable `+0x0C` probes;
///   after the fifth zero `bl 0x80030FE0`, `mr r31,r3`, then the common
///   `0x8015F930` tail; identical to [`get_base_state_number_80027010`] apart from the recursion
///   target.
///
/// # Arguments
/// * `this` - head of the chain (`r3`).
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Same chain contract as [`get_base_state_number_80027010`].
///
/// # Confidence
/// high - same shape as [`get_base_state_number_80027010`] with only the helper address changed.
pub unsafe fn get_base_state_number_80030f00(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80030f00Parent::at(parent).unk_30() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            parent = Obj80030f00Parent::at(parent).unk_30() as usize;
        }
    }
    let child = Obj80030f00Parent::at(parent).unk_30() as usize;
    let found = platform::call1(0x8003_0FE0, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x80036650 - five-link `+0x30` chain walker, recursion target 0x80036730
// ---------------------------------------------------------------------------

/// Probes five `+0x30` children through their virtual `+0x0C`, then finishes
/// through `0x80036730` and `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80036650`.
/// - Address: `0x80036650`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x80036728`; one zero word follows.
/// - Table: slot `7` of `0x80305678` (word at `0x80305694`), role unknown.
/// - Observed: five unrolled `lwz r3,0x30(r31)` / vtable `+0x0C` probes;
///   after the fifth zero `bl 0x80036730`, `mr r31,r3`, then the common
///   `0x8015F930` tail; identical to [`get_base_state_number_80027010`] apart from the recursion
///   target.
///
/// # Arguments
/// * `this` - head of the chain (`r3`).
///
/// # Returns
/// The word at `+0x08` of the node `0x8015F930` receives.
///
/// # Safety
/// Same chain contract as [`get_base_state_number_80027010`].
///
/// # Confidence
/// high - same shape as [`get_base_state_number_80027010`] with only the helper address changed.
pub unsafe fn get_inherited_state_number_80036650(this: usize) -> u32 {
    let mut parent = this;
    for step in 0..5 {
        let child = Obj80036650Parent::at(parent).unk_30() as usize;
        if crate::game::bases::vmethod0(child, 0x0C) != 0 {
            return platform::call1(0x8015_F930, parent as u32);
        }
        if step != 4 {
            // 0x80036680: `+0x30` is loaded again after the probe.
            parent = Obj80036650Parent::at(parent).unk_30() as usize;
        }
    }
    let child = Obj80036650Parent::at(parent).unk_30() as usize;
    let found = platform::call1(0x8003_6730, child as u32) as usize;
    platform::call1(0x8015_F930, found as u32)
}

// ---------------------------------------------------------------------------
// 0x80037E10 - member forwarder at interface + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80037E10`.
/// - Address: `0x80037E10`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x80037E3C`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slot `8` of `0x80305914` (word at `0x80305934`), role unknown.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`;
///   `bl 0x802DCBFC`; nop; epilogue; identical to [`call_interface_slot_c_80027260`].
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (`r3`).
/// * `object` - receiver forwarded as the call's `this` (`r4`).
///
/// # Returns
/// Whatever the selected member returns in `r3`.
///
/// # Safety
/// Same contract as [`call_interface_slot_c_80027260`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`call_interface_slot_c_80027260`].
pub unsafe fn call_interface_slot_c_80037e10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8003DB40 - member forwarder at interface + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003DB40`.
/// - Address: `0x8003DB40`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8003DB6C`; the `+0x18` and `+0x24` siblings follow immediately.
/// - Table: slots `8` and `21` of `0x80306324` (words at `0x80306344` and
///   `0x80306378`), role unknown.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`;
///   `bl 0x802DCBFC`; nop; epilogue; identical to [`call_interface_slot_c_80027260`].
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (`r3`).
/// * `object` - receiver forwarded as the call's `this` (`r4`).
///
/// # Returns
/// Whatever the selected member returns in `r3`.
///
/// # Safety
/// Same contract as [`call_interface_slot_c_80027260`].
///
/// # Confidence
/// high - byte-for-byte the same thunk as [`call_interface_slot_c_80027260`].
pub unsafe fn call_interface_slot_c_8003db40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x0C)
}

// ---------------------------------------------------------------------------
// Lane P71 (v01, `0x8001AB14..0x800392E8`) - unreferenced `.text` starts
// ---------------------------------------------------------------------------

// The definitions below were found by the Phase 1.5 `.text` prologue scan: no
// data word names them, so they get no `functions.tsv` row, no ledger entry and
// no generated adapter. Each carries `# Original (untabled)` and stays in this
// range lane until its subsystem is understood. See
// `work/phase15/lane-P71.md`.

// ---------------------------------------------------------------------------
// 0x800277A0 - `balloon_coin` layout builder (obj_coin.brres)
// ---------------------------------------------------------------------------

/// Builds the coin layout: `obj_coin`, then the `balloon_coin` panes.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800277A0`.
/// - Address: `0x800277A0`, extent `576` bytes, ending at the `bclr 20,0` at
///   `0x800279E0`; the preceding word is zero and the word before it is the
///   neighbour body's `blr`.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan); it is an unreferenced body, not a pointer-table slot.
/// - Observed: `bl 0x800690C0(this+0x74C, -1, *(0x80377C48), 0, 0x20)`;
///   `lwz r3,0xffffa9b8(r13)` (`*(0x8042A038)`), `+4`, then
///   `bl 0x800DF180` with the strings at `0x80302D18`/`0x80302D2C`, stored at
///   `this+0x768`; `bl 0x80239E30(+0x768, 0x80302D2C)`, then
///   `bl 0x80169D90(+0x76C, &r1+0x28, +0x74C, 0x20, 1, 0)` and
///   `bl 0x80064BF0(+0x76C)`. When `r4 == 1` it repeats that sequence for the
///   `balloon_coin` (`0x80302D38`) and `balloon_coin_back`/`float_back`
///   (`0x80302D48`/`0x80302D5C`) panes through `0x80169D90`, `0x801650D0`,
///   `0x801651F0`, `0x80167420`, `0x80167800`, with `0x80169F80` at `1.0`;
///   finally `bl 0x800690E0(this+0x74C)`.
///
/// # Arguments
/// * `this` - layout owner whose `+0x74C` allocator/`+0x768` resource and the
///   `+0x76C`/`+0x7AC`/`+0x7EC`/`+0x82C`/`+0x864`/`+0x89C` panes are built
///   (`r3`).
/// * `mode` - `1` also builds the rear and float panes (`r4`).
///
/// # Returns
/// Nothing; the last call's `r3` is left as the result.
///
/// # Safety
/// `this` must be a live layout object; `0x80377C48` and `0x8042A038` must
/// hold the heap and model-manager pointers the original reads.
///
/// # Confidence
/// medium - every call, offset and literal comes from the listing; the pane
/// names come from the strings at `0x80302D18..0x80302D5C`, and the roles of
/// the `+0x76C`/`+0x7AC`/`+0x7EC` sub-objects are inferred from that sequence.
pub unsafe fn init_actor_resources_800277a0(this: usize, mode: i32) {
    let obj80027470 = Obj80027470::at(this);
    let heap = platform::read_u32(0x8037_7C48);
    platform::call5(
        0x8006_90C0,
        this.wrapping_add(0x74C) as u32,
        (-1i32) as u32,
        heap,
        0,
        0x20,
    );

    let manager = platform::read_u32(0x8042_A038);
    let resource = platform::call3(
        0x800D_F180,
        manager.wrapping_add(4),
        0x8030_2D2C,
        0x8030_2D18,
    );
    obj80027470.set_unk_768(resource);

    let obj_coin = platform::call2(0x8023_9E30, this.wrapping_add(0x768) as u32, 0x8030_2D2C);
    let mut local28 = platform::GuestLocal::at_frame(0x28, obj_coin);
    platform::call6(
        0x8016_9D90,
        this.wrapping_add(0x76C) as u32,
        local28.as_mut_ptr() as u32,
        this.wrapping_add(0x74C) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(0x8006_4BF0, this.wrapping_add(0x76C) as u32);

    if mode == 1 {
        let balloon = platform::call2(0x8023_9E30, this.wrapping_add(0x768) as u32, 0x8030_2D38);
        let mut local24 = platform::GuestLocal::at_frame(0x24, balloon);
        platform::call6(
            0x8016_9D90,
            this.wrapping_add(0x7AC) as u32,
            local24.as_mut_ptr() as u32,
            this.wrapping_add(0x74C) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(0x8006_4BF0, this.wrapping_add(0x7AC) as u32);

        let anim = platform::call2(0x8023_A0B0, this.wrapping_add(0x768) as u32, 0x8042_7850);
        let mut local1c = platform::GuestLocal::at_frame(0x1C, anim);
        let mut local20 = platform::GuestLocal::at_frame(0x20, balloon);
        platform::call5(
            0x8016_50D0,
            this.wrapping_add(0x82C) as u32,
            local20.as_mut_ptr() as u32,
            local1c.as_mut_ptr() as u32,
            this.wrapping_add(0x74C) as u32,
            0,
        );
        let mut local34 = platform::GuestLocal::at_frame(0x34, anim);
        platform::call4(
            0x8016_51F0,
            this.wrapping_add(0x82C) as u32,
            this.wrapping_add(0x7AC) as u32,
            local34.as_mut_ptr() as u32,
            0,
        );
        crate::platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
            this.wrapping_add(0x7AC) as u32,
            this.wrapping_add(0x82C) as u32,
            1.0,
        );

        let clip = platform::call2(0x8023_A270, this.wrapping_add(0x768) as u32, 0x8042_7850);
        let mut local14 = platform::GuestLocal::at_frame(0x14, clip);
        let mut local18 = platform::GuestLocal::at_frame(0x18, balloon);
        platform::call6(
            0x8016_7420,
            this.wrapping_add(0x89C) as u32,
            local18.as_mut_ptr() as u32,
            local14.as_mut_ptr() as u32,
            this.wrapping_add(0x74C) as u32,
            0,
            1,
        );
        let mut local30 = platform::GuestLocal::at_frame(0x30, anim);
        platform::call5(
            0x8016_7800,
            this.wrapping_add(0x89C) as u32,
            this.wrapping_add(0x7AC) as u32,
            local30.as_mut_ptr() as u32,
            0,
            0,
        );
        crate::platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
            this.wrapping_add(0x7AC) as u32,
            this.wrapping_add(0x89C) as u32,
            1.0,
        );

        let back = platform::call2(0x8023_9E30, this.wrapping_add(0x768) as u32, 0x8030_2D48);
        let mut local10 = platform::GuestLocal::at_frame(0x10, back);
        platform::call6(
            0x8016_9D90,
            this.wrapping_add(0x7EC) as u32,
            local10.as_mut_ptr() as u32,
            this.wrapping_add(0x74C) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(0x8006_4BF0, this.wrapping_add(0x7EC) as u32);

        let back_anim =
            platform::call2(0x8023_A0B0, this.wrapping_add(0x768) as u32, 0x8030_2D5C);
        let mut local08 = platform::GuestLocal::at_frame(0x08, back_anim);
        let mut local0c = platform::GuestLocal::at_frame(0x0C, back);
        platform::call5(
            0x8016_50D0,
            this.wrapping_add(0x864) as u32,
            local0c.as_mut_ptr() as u32,
            local08.as_mut_ptr() as u32,
            this.wrapping_add(0x74C) as u32,
            0,
        );
        let mut local2c = platform::GuestLocal::at_frame(0x2C, back_anim);
        platform::call4(
            0x8016_51F0,
            this.wrapping_add(0x864) as u32,
            this.wrapping_add(0x7EC) as u32,
            local2c.as_mut_ptr() as u32,
            0,
        );
        crate::platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
            this.wrapping_add(0x7EC) as u32,
            this.wrapping_add(0x864) as u32,
            1.0,
        );
    }

    platform::call1(0x8006_90E0, this.wrapping_add(0x74C) as u32);
}

// ---------------------------------------------------------------------------
// 0x80027E00 - places the coin transform at z, z+40 and z-40
// ---------------------------------------------------------------------------

/// Rebuilds the `+0x7C` matrix from the position/angle, then publishes it to
/// the `+0x76C`, `+0x7AC` and `+0x7EC` transforms at `z`, `z+40` and `z-40`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80027E00`.
/// - Address: `0x80027E00`, extent `612` bytes, ending at the `bclr 20,0` at
///   `0x80028064`; the preceding word is zero and the word before it is the
///   neighbour body's `blr`.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan); it is an unreferenced body, not a pointer-table slot.
/// - Observed: `lhz 0x748(this)` skips the body when non-zero;
///   `lfs +0xAC/+0xB0/+0xB4`, `fadds` adds the incoming `f1` to `y`;
///   `lha +0x100/+0x102/+0x104` feed a `0x80064AF0(&pos, &angles, 1)` call,
///   then `0x801C0BD0(+0x7C, x, y, z)`, the three angle setters
///   `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, `0x8016A170`/`0x8016A150`/
///   `0x8016A1A0` on `+0x76C`, and virtual slot `+0x14`. When `r4 == 1` it
///   repeats with `z+40` (at `+0x7AC`, scale vector `1.0` at `r1+0x34`) and
///   `z-40` (at `+0x7EC`) and zero angles.
///
/// # Arguments
/// * `this` - actor/layout object whose `+0x7C` position matrix and
///   `+0x76C`/`+0x7AC`/`+0x7EC` transforms are used (`r3`).
/// * `mode` - `1` also publishes the `z+40`/`z-40` transforms (`r4`).
/// * `f1` - height added to the `+0xB0` y coordinate (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live through `+0x7EC`, and the three transform objects must
/// carry vtables with a `+0x14` slot.
///
/// # Confidence
/// medium - every load, constant (`40.0` at `0x8042B390`, `1.0` at
/// `0x8042B374`), call and offset is literal; the transform roles are inferred
/// from the calls and the sibling `0x800277A0` builder.
pub unsafe fn update_actor_transform_80027e00(this: usize, mode: i32, f1: f32) {
    let obj80027470 = Obj80027470::at(this);
    if obj80027470.unk_748() != 0 {
        return;
    }

    let x = obj80027470.unk_ac();
    let y = obj80027470.unk_b0() + f1;
    let z = obj80027470.unk_b4();
    let mut position = platform::GuestLocal::at_frame(0x40, [x, y, z]);
    let mut angles = platform::GuestLocal::at_frame(0x2C, [0u16; 3]);
    angles[0] = obj80027470.unk_100();
    angles[1] = obj80027470.unk_102();
    angles[2] = obj80027470.unk_104();
    platform::call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    place_matrix(this, &mut position);

    let mut angle_y = platform::GuestLocal::at_frame(0x28, [0u16; 1]);
    angle_y[0] = angles[1];
    platform::call2(0x8016_EDD0, this.wrapping_add(0x7C) as u32, angle_y.as_ptr() as u32);
    let mut angle_x = platform::GuestLocal::at_frame(0x24, [0u16; 1]);
    angle_x[0] = angles[0];
    platform::call2(0x8016_ECB0, this.wrapping_add(0x7C) as u32, angle_x.as_ptr() as u32);
    let mut angle_z = platform::GuestLocal::at_frame(0x20, [0u16; 1]);
    angle_z[0] = angles[2];
    platform::call2(0x8016_EEF0, this.wrapping_add(0x7C) as u32, angle_z.as_ptr() as u32);
    publish_transform(this, 0x76C, this.wrapping_add(0xDC) as u32);

    if mode != 1 {
        return;
    }

    let base_z = position[2];
    let mut scale = platform::GuestLocal::at_frame(0x34, [1.0f32; 3]);
    angles[0] = 0;
    angles[1] = 0;
    angles[2] = 0;

    position[2] = base_z + 40.0;
    place_matrix(this, &mut position);
    let mut zero_b = platform::GuestLocal::at_frame(0x1C, [0u16; 1]);
    let mut zero_a = platform::GuestLocal::at_frame(0x18, [0u16; 1]);
    let mut zero_c = platform::GuestLocal::at_frame(0x14, [0u16; 1]);
    zero_b[0] = 0;
    zero_a[0] = 0;
    zero_c[0] = 0;
    platform::call2(0x8016_EDD0, this.wrapping_add(0x7C) as u32, zero_b.as_ptr() as u32);
    platform::call2(0x8016_ECB0, this.wrapping_add(0x7C) as u32, zero_a.as_ptr() as u32);
    platform::call2(0x8016_EEF0, this.wrapping_add(0x7C) as u32, zero_c.as_ptr() as u32);
    publish_transform(this, 0x7AC, scale.as_ptr() as u32);

    position[2] = base_z - 40.0;
    place_matrix(this, &mut position);
    let mut zero_b2 = platform::GuestLocal::at_frame(0x10, [0u16; 1]);
    let mut zero_a2 = platform::GuestLocal::at_frame(0x0C, [0u16; 1]);
    let mut zero_c2 = platform::GuestLocal::at_frame(0x08, [0u16; 1]);
    zero_b2[0] = 0;
    zero_a2[0] = 0;
    zero_c2[0] = 0;
    platform::call2(0x8016_EDD0, this.wrapping_add(0x7C) as u32, zero_b2.as_ptr() as u32);
    platform::call2(0x8016_ECB0, this.wrapping_add(0x7C) as u32, zero_a2.as_ptr() as u32);
    platform::call2(0x8016_EEF0, this.wrapping_add(0x7C) as u32, zero_c2.as_ptr() as u32);
    publish_transform(this, 0x7EC, scale.as_ptr() as u32);
}

/// Publishes the matrix at `this + 0x7C` to the `+offset` transform and runs
/// its virtual `+0x14` slot.
///
/// # Safety
/// `this + offset` must be a live transform object.
unsafe fn publish_transform(this: usize, offset: usize, scale: u32) {
    let transform = this.wrapping_add(offset);
    platform::call2(0x8016_A170, transform as u32, this.wrapping_add(0x7C) as u32);
    platform::call2(0x8016_A150, transform as u32, scale);
    platform::call2(0x8016_A1A0, transform as u32, 0);
    crate::game::bases::vmethod0(transform, 0x14);
}

/// Builds the matrix at `this + 0x7C` from the three floats at `position`.
///
/// # Safety
/// `this + 0x7C` must be a writable matrix.
unsafe fn place_matrix(this: usize, position: &mut platform::GuestLocal<[f32; 3]>) {
    crate::platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(
        this.wrapping_add(0x7C) as u32,
        position[0],
        position[1],
        position[2],
    );
}

// ---------------------------------------------------------------------------
// 0x8001AB14, 0x8001B614, 0x8001BE04, 0x8001C3D4, 0x8001C8F4 - empty leaves
// ---------------------------------------------------------------------------

// Five pointer-free `.text` starts whose whole body is one `blr`
// (`0x4E800020`). Each is preceded by the unconditional tail branch
// `b 0x80006EA0` of the neighbouring body, followed by two zero words and then
// a `stwu r1` prologue, so the extent is exactly four bytes. No argument was
// invented.

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001AB14`.
/// - Address: `0x8001AB14`, extent `4` bytes, the single word `blr` at
///   `0x8001AB14`; the preceding word is the neighbour's tail `b 0x80006EA0`
///   and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8001ab14() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001B614`.
/// - Address: `0x8001B614`, extent `4` bytes, the single word `blr` at
///   `0x8001B614`; the preceding word is the neighbour's tail `b 0x80006EA0`
///   and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8001b614() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001BE04`.
/// - Address: `0x8001BE04`, extent `4` bytes, the single word `blr` at
///   `0x8001BE04`; the preceding word is the neighbour's tail `b 0x80006EA0`
///   and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8001be04() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C3D4`.
/// - Address: `0x8001C3D4`, extent `4` bytes, the single word `blr` at
///   `0x8001C3D4`; the preceding word is the neighbour's tail `b 0x80006EA0`
///   and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8001c3d4() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001C8F4`.
/// - Address: `0x8001C8F4`, extent `4` bytes, the single word `blr` at
///   `0x8001C8F4`; the preceding word is the neighbour's tail `b 0x80006EA0`
///   and the following two words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_8001c8f4() {}

// ---------------------------------------------------------------------------
// 0x800212B0, 0x800217A0, 0x80035C9C - empty leaves
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800212B0`.
/// - Address: `0x800212B0`, extent `4` bytes, the single word `blr` at
///   `0x800212B0`; the preceding word is the neighbour's tail `b 0x800211B0`
///   and the following three words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_800212b0() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800217A0`.
/// - Address: `0x800217A0`, extent `4` bytes, the single word `blr` at
///   `0x800217A0`; the preceding word is the neighbour's tail `b 0x8006EF40`
///   and the following three words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_800217a0() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80035C9C`.
/// - Address: `0x80035C9C`, extent `4` bytes, the single word `blr` at
///   `0x80035C9C`; the preceding word is the neighbour's tail `b 0x80095D30`
///   and the following word is the next body's `stwu r1` prologue at
///   `0x80035CA0`.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the preceding word is an
/// unconditional branch and the next word begins a new body.
pub unsafe fn noop_80035c9c() {}

// ---------------------------------------------------------------------------
// 0x80038820, 0x800392E8 - empty leaves
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80038820`.
/// - Address: `0x80038820`, extent `4` bytes, the single word `blr` at
///   `0x80038820`; the preceding word is the neighbour's tail `b 0x80096060`
///   and the following three words are zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_80038820() {}

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800392E8`.
/// - Address: `0x800392E8`, extent `4` bytes, the single word `blr` at
///   `0x800392E8`; the preceding word is the neighbour's tail `b 0x800968E0`
///   and the following word is zero.
/// - Table: none - no data word references this start (unreferenced `.text`
///   prologue scan).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`; the neighbouring words are a
/// tail branch and zero padding.
pub unsafe fn noop_800392e8() {}

// ---------------------------------------------------------------------------
// 0x80015AD0 - selector frame counter and pane highlight rebuild
// ---------------------------------------------------------------------------

/// Advances a selector frame counter and rebuilds the highlighted pane.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80015AD0`.
/// - Address: `0x80015AD0`, extent `288` bytes, ending at the `bclr 20,0` at
///   `0x80015BF0`; the next word is a lone `blr` at `0x80015C00`.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `lbz r0,0x21F(this)` gates `bl 0x80015780(this)`;
///   `bl 0x800154E0(this)` always runs; `+0x200` increments, then `+0x208 == 4`
///   selects a `60` limit or `+0x204` supplies it, and a below-limit counter
///   returns early; otherwise `+0x200` becomes `0`, bit 0 of byte `+0xBB` is
///   cleared on the eight pointers at `+0x1D4..+0x1F0`, `+0x21F` becomes `0`,
///   the float `+0x1BC`/`+0x1C0` pair is copied to the selected object's
///   `+0x44`/`+0x48`, and `+0x1F8` receives the `li r0,4` constant.
///
/// # Arguments
/// * `this` - selector object holding the counters at `+0x200..+0x21F`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// Every pane pointer at `+0x1D4..+0x1F0` and the selected one at
/// `+0x1D8 + index*4` must be live and writable at `+0xBB`/`+0x44`.
///
/// # Confidence
/// medium - every branch, offset, mask and store is literal; the meaning of
/// the selector fields is inferred from the repeated eight-pane shape.
pub unsafe fn cycle_text_boxes_80015ad0(this: usize) {
    let obj80015ad0 = Obj80015ad0::at(this);
    if obj80015ad0.unk_21f() != 0 {
        platform::call1(0x8001_5780, this as u32);
    }
    platform::call1(0x8001_54E0, this as u32);
    let limit = obj80015ad0.unk_208();
    let count = obj80015ad0.unk_200().wrapping_add(1);
    obj80015ad0.set_unk_200(count);
    let due = if limit != 4 {
        (count as i32) >= (obj80015ad0.unk_204() as i32)
    } else {
        (count as i32) >= 60
    };
    if !due {
        return;
    }
    obj80015ad0.set_unk_200(0);
    for offset in [0x1D4usize, 0x1D8, 0x1DC, 0x1E0, 0x1E4, 0x1E8, 0x1EC, 0x1F0] {
        let object = Obj80015ad0::at(this).unk_0_by_1(offset) as usize;
        let flags = LytTextBox::at(object).as_lyt_pane().flags_bb() & 0xFE;
        LytTextBox::at(object).as_lyt_pane().set_flags_bb(flags);
    }
    let index = obj80015ad0.unk_218();
    obj80015ad0.set_unk_21f(0);
    let object = platform::read_u32(
        this.wrapping_add(0x1D8)
            .wrapping_add(index.wrapping_mul(4) as usize),
    ) as usize;
    LytTextBox::at(object).as_lyt_pane().scale().set_x(obj80015ad0.unk_1bc());
    LytTextBox::at(object).as_lyt_pane().scale().set_y(obj80015ad0.unk_1c0());
    obj80015ad0.set_unk_1f8(4);
}

// ---------------------------------------------------------------------------
// 0x8001A620 / 0x8001B310 - split a two-part name and compare the halves
// ---------------------------------------------------------------------------

/// Splits a two-part name at `':'` and compares the second half with `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001A620`.
/// - Address: `0x8001A620`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x8001A6A4`; three zero words follow.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `bl 0x802E1C40(object, ':')`; a hit moves the split one past
///   the colon; `lwz r12,0(r30)`/`lwz r12,0x20(r12)`/`bcctr` calls the
///   container's `+0x20` method; `bl 0x802E1C40(name, ':')` and
///   `bl 0x802E1AB4(result+1, split)` follow; `1` when that call returns zero,
///   otherwise `0`.
///
/// # Arguments
/// * `this` - container whose virtual `+0x20` slot supplies the name.
/// * `object` - string searched for `':'`.
///
/// # Returns
/// `1` when the comparison returned zero, otherwise `0`.
///
/// # Safety
/// `this` must carry a valid vtable at `+0`; `object` must be a live C string.
///
/// # Confidence
/// medium - the colon search, virtual slot, split bias and boolean return are
/// literal; the two name halves' meaning is inferred.
pub unsafe fn compare_name_after_colon_8001a620(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

/// Twin of [`compare_name_after_colon_8001a620`]: splits a two-part name and compares the halves.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001B310`.
/// - Address: `0x8001B310`, extent `132` bytes, ending at the `bclr 20,0` at
///   `0x8001B394`; three zero words follow.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: the same instruction sequence as [`compare_name_after_colon_8001a620`], including
///   `bl 0x802E1C40(object, ':')`, virtual `+0x20`, the second colon search,
///   `bl 0x802E1AB4(result+1, split)` and the `1`/`0` return.
///
/// # Arguments
/// * `this` - container whose virtual `+0x20` slot supplies the name.
/// * `object` - string searched for `':'`.
///
/// # Returns
/// `1` when the comparison returned zero, otherwise `0`.
///
/// # Safety
/// `this` must carry a valid vtable at `+0`; `object` must be a live C string.
///
/// # Confidence
/// high - the body is word-for-word the same as [`compare_name_after_colon_8001a620`] and
/// [`compare_name_after_colon_800142a0`], only the entry address differs.
pub unsafe fn compare_name_after_colon_8001b310(this: usize, object: u32) -> u32 {
    let first = platform::call2(0x802E_1C40, object, 0x3A);
    let split = if first != 0 {
        first.wrapping_add(1)
    } else {
        object
    };
    let vtable = read_u32(this) as usize;
    let target = read_u32(vtable + crate::game::vslot::S_STATE_ID_GET_NAME) as usize;
    let name = platform::call1(target, this as u32);
    let second = platform::call2(0x802E_1C40, name, 0x3A);
    let compared = platform::call2(0x802E_1AB4, second.wrapping_add(1), split);
    u32::from(compared == 0)
}

// ---------------------------------------------------------------------------
// 0x8001F3E0 / 0x800268D0 / 0x8002A860 - five-link +0x30 chain walkers
// ---------------------------------------------------------------------------

/// Walks five `+0x30` links, probes each child's virtual `+0x0C`, and hands
/// the survivor to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001F3E0`.
/// - Address: `0x8001F3E0`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x8001F4B8`; one zero word then the `0x8001F4C0` helper follows.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: five repetitions of `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0x0C(r12)` / `bcctr 20,0`; a non-zero answer jumps to the tail
///   with `r31` unchanged, a zero answer does `lwz r31,0x30(r31)`; after the
///   fifth zero answer `lwz r3,0x30(r31)` and `bl 0x8001F4C0` replace `r31`;
///   the tail calls `0x8015F930(r31)` and returns its `r3`.
///
/// # Arguments
/// * `this` - head of the `+0x30` object chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving parent or recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a valid first-word
/// vtable and callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the sixth-level helper call and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_base_state_number_8001f3e0(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for _ in 0..5 {
        let child = Obj8001f3e0Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: `+0x30` is loaded again after each probe.
        parent = Obj8001f3e0Parent::at(parent).unk_30() as usize;
    }
    let final_node = if result == 0 {
        // observed: the helper gets the fifth probed child itself.
        platform::call1(0x8001_F4C0, parent as u32)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Walks five `+0x30` links, probes each child's virtual `+0x0C`, and hands
/// the survivor to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800268D0`.
/// - Address: `0x800268D0`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x800269A8`; one zero word then the `0x800269B0` helper follows.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: the same five-probe `lwz r3,0x30(r31)` / `bcctr 0x0C` ladder as
///   [`get_base_state_number_8001f3e0`]; the sixth-level helper is `0x800269B0`, and the tail is
///   `bl 0x8015F930(r31)`.
///
/// # Arguments
/// * `this` - head of the `+0x30` object chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving parent or recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a valid first-word
/// vtable and callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the `0x800269B0` helper and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_base_state_number_800268d0(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj800268d0Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj800268d0Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj800268d0Parent::at(parent).unk_30();
        platform::call1(0x8002_69B0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Walks five `+0x30` links, probes each child's virtual `+0x0C`, and hands
/// the survivor to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002A860`.
/// - Address: `0x8002A860`, extent `216` bytes, ending at the `bclr 20,0` at
///   `0x8002A938`; one zero word then the `0x8002A940` helper follows.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: the same five-probe `lwz r3,0x30(r31)` / `bcctr 0x0C` ladder as
///   [`get_base_state_number_8001f3e0`]; the sixth-level helper is `0x8002A940`, and the tail is
///   `bl 0x8015F930(r31)`.
///
/// # Arguments
/// * `this` - head of the `+0x30` object chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving parent or recursion result.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a valid first-word
/// vtable and callable `+0x0C` slot; the chain must terminate.
///
/// # Confidence
/// high - the five unrolled probes, the `0x8002A940` helper and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_base_state_number_8002a860(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8002a860Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj8002a860Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj8002a860Parent::at(parent).unk_30();
        platform::call1(0x8002_A940, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

// ---------------------------------------------------------------------------
// 0x80023BD0 / 0x8002AAB0 / 0x8002EEC0 - member thunks at descriptor +0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80023BD0`.
/// - Address: `0x80023BD0`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x80023BFC`; the `+0x18` sibling starts at `0x80023C00`.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (nop); epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_ptmf_scall_80023bd0(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x0C))
}

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002AAB0`.
/// - Address: `0x8002AAB0`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8002AADC`; the `+0x18` sibling starts at `0x8002AAE0`.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (nop); epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_ptmf_scall_8002aab0(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x0C))
}

/// Forwards to the pointer-to-member at `interface + 0x0C`, passing `object`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002EEC0`.
/// - Address: `0x8002EEC0`, extent `44` bytes, ending at the `bclr 20,0` at
///   `0x8002EEEC`; the `+0x18` sibling starts at `0x8002EEF0`.
/// - Table: not recorded - no pointer entry accompanies this deferred slice;
///   earlier lane reports named the start.
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,12`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (nop); epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_ptmf_scall_8002eec0(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x0C))
}

// ---------------------------------------------------------------------------
// Phase 1.5 P96: 0x8001AEE0..0x8003D8F0 (slice work/phase15/w2/w00.tsv)
// ---------------------------------------------------------------------------

/// Dispatches the member selected by the `+0x24` pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8001AEE0`.
/// - Address: `0x8001AEE0`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8001AF0C`; the `+0x18` and `+0x0C` siblings follow at
///   `0x8001AF10`/`0x8001AF40`.
/// - Table: slot `10` of `0x80301170` (word at `0x80301198`), an 11-slot run.
/// - Observed: `mr r5,r3` keeps the interface; `mr r3,r4` moves the receiver
///   into `r3`; `addi r12,r5,0x24`; `bl 0x802DCBFC`; `ori r0,r0,0` (nop);
///   the epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x24`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal; the
/// same thunk appears at `0x800408C0` with offset `0x18`.
pub unsafe fn call_ptmf_scall_8001aee0(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x24))
}

/// Dispatches the member selected by the `+0x0C` pointer-to-member descriptor.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80026B20`.
/// - Address: `0x80026B20`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x80026B4C`; the `+0x18` and `+0x24` siblings follow at
///   `0x80026B50`/`0x80026B80`.
/// - Table: slot `8` of `0x80302980` (word at `0x803029A0`), an 11-slot run;
///   the same start is also slot `8` of `0x803029B4` (word at `0x803029D4`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (nop); epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_ptmf_scall_80026b20(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x0C))
}

/// Adds a signed controller angle to the first component of a joint rotation.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002E5C0`.
/// - Address: `0x8002E5C0`, extent `148` bytes, ending at the `bclr 20,0` at
///   `0x8002E650`; three zero words then `0x8002E660`.
/// - Table: slot `1` of `0x80304230` (word at `0x80304234`), a 4-slot run.
/// - Observed: `lwz r6,0x4(r3)`; `rlwinm r3,r4,1,0,30`; `add`;
///   `lha r0,0x6B4(r3)`; `mulli r0,r0,0x5A`; `srawi r0,r0,14`;
///   `addze r0,r0`; `xoris r0,r0,0x8000`; the
///   `0x4330_0000_8000_0000` biased `lfd` (`0x8042B458`); `fsubs f31,f0,f1`;
///   then `bl 0x80241710(joint, &rotation)`, `lfs f0,0x8(r1)`,
///   `fadds f0,f0,f31`, `stfs f0,0x8(r1)`, `bl 0x80241AA0(joint, &rotation)`.
///
/// # Arguments
/// * `this` - object whose `+0x04` points at the controller record (r3).
/// * `index` - halfword index into the record's `+0x6B4` array (r4).
/// * `joint` - joint whose rotation is decomposed and recomposed (r5).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this + 0x04` must point at a readable controller record with enough room
/// for `index`, and `joint` must accept the two rotation calls.
///
/// # Confidence
/// high - the halfword load, `90/0x4000` truncating conversion, signed bias
/// idiom and the call pair are literal; the rotation component (the first
/// float of the `r1+8` triple) is inferred from the `0x8(r1)` access.
pub unsafe fn rotate_joint_angle_8002e5c0(this: usize, index: u32, joint: u32) {
    let obj8002e5c0 = Obj8002e5c0::at(this);
    let record = obj8002e5c0.unk_4() as usize;
    let raw = Obj8002e5c0Record::at(record).unk_6b4_by_2((index as usize)) as i16 as i32;
    let degrees = (raw * 0x5A) / 0x4000;

    let mut rotation = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    platform::call2(0x8024_1710, joint, rotation.as_mut_ptr() as u32);
    rotation[0] = (f32::from_bits(rotation[0]) + degrees as f32).to_bits();
    platform::call2(0x8024_1AA0, joint, rotation.as_ptr() as u32);
}

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002EC70`.
/// - Address: `0x8002EC70`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x8002ED48`; one zero word then the recursive twin `0x8002ED50`.
/// - Table: slot `7` of `0x80304400` (word at `0x8030441C`), an 11-slot run.
/// - Observed: five repetitions of `lwz r3,0x30(r31)`, `lwz r12,0(r3)`,
///   `lwz r12,0x0C(r12)`, `bcctr` with `r3 = child`; a non-zero answer jumps
///   to the common tail with `r31` still the parent, a zero answer does
///   `lwz r31,0x30(r31)` and continues. After the fifth zero answer
///   `lwz r3,0x30(r31)` + `bl 0x8002ED50` replaces `r31`; the tail calls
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
/// high - the five unrolled probes, the sixth-level `0x8002ED50` call and the
/// `0x8015F930` tail are literal; the node roles are not named.
pub unsafe fn get_base_state_number_8002ec70(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8002ec70Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj8002ec70Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj8002ec70Parent::at(parent).unk_30();
        platform::call1(0x8002_ED50, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// Same body as [`get_base_state_number_8002ec70`] with the sixth-level recursion at
/// `0x80032FE0`; the two table runs install separate class callbacks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80032F00`.
/// - Address: `0x80032F00`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x80032FD8`; one zero word then the recursive twin `0x80032FE0`.
/// - Table: slot `7` of `0x80304D48` (word at `0x80304D64`), an 11-slot run.
/// - Observed: the five unrolled `+0x30`/vtable-`+0x0C` probes of
///   [`get_base_state_number_8002ec70`], then `lwz r3,0x30(r31)` + `bl 0x80032FE0` on the fifth
///   zero answer and `bl 0x8015F930(r31)` on the tail.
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
/// high - the probes, the `0x80032FE0` recursion and the `0x8015F930` tail are
/// literal; the node roles are not named.
pub unsafe fn get_base_state_number_80032f00(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj80032f00Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj80032f00Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj80032f00Parent::at(parent).unk_30();
        platform::call1(0x8003_2FE0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// Same body as [`get_base_state_number_8002ec70`] with the sixth-level recursion at
/// `0x800354D0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800353F0`.
/// - Address: `0x800353F0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x800354C8`; one zero word then the recursive twin `0x800354D0`.
/// - Table: slot `7` of `0x803052B0` (word at `0x803052CC`), an 11-slot run.
/// - Observed: the five unrolled `+0x30`/vtable-`+0x0C` probes of
///   [`get_base_state_number_8002ec70`], then `lwz r3,0x30(r31)` + `bl 0x800354D0` on the fifth
///   zero answer and `bl 0x8015F930(r31)` on the tail.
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
/// high - the probes, the `0x800354D0` recursion and the `0x8015F930` tail are
/// literal; the node roles are not named.
pub unsafe fn get_base_state_number_800353f0(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj800353f0Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj800353f0Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj800353f0Parent::at(parent).unk_30();
        platform::call1(0x8003_54D0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// Same body as [`get_base_state_number_8002ec70`] with the sixth-level recursion at
/// `0x8003C7F0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003C710`.
/// - Address: `0x8003C710`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x8003C7E8`; one zero word then the recursive twin `0x8003C7F0`.
/// - Table: slot `7` of `0x80305E60` (word at `0x80305E7C`), an 11-slot run.
/// - Observed: the five unrolled `+0x30`/vtable-`+0x0C` probes of
///   [`get_base_state_number_8002ec70`], then `lwz r3,0x30(r31)` + `bl 0x8003C7F0` on the fifth
///   zero answer and `bl 0x8015F930(r31)` on the tail.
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
/// high - the probes, the `0x8003C7F0` recursion and the `0x8015F930` tail are
/// literal; the node roles are not named.
pub unsafe fn get_base_state_number_8003c710(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8003c710Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj8003c710Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj8003c710Parent::at(parent).unk_30();
        platform::call1(0x8003_C7F0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

/// Dispatches the member selected by the `+0x0C` pointer-to-member descriptor.
///
/// Same body as [`call_ptmf_scall_80026b20`]; the two tables install it for separate
/// classes, and the `0x80305E60` run also holds [`get_base_state_number_8003c710`] at slot `7`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003C960`.
/// - Address: `0x8003C960`, extent `48` bytes, ending at the `bclr 20,0` at
///   `0x8003C98C`; the `+0x18` and `+0x24` siblings follow at
///   `0x8003C990`/`0x8003C9C0`.
/// - Table: slot `8` of `0x80305E60` (word at `0x80305E80`), an 11-slot run;
///   the same start is also slot `8` of `0x80305E94` (word at `0x80305EB4`).
/// - Observed: `mr r5,r3`; `mr r3,r4`; `addi r12,r5,0x0C`; `bl 0x802DCBFC`;
///   `ori r0,r0,0` (nop); epilogue returns the dispatcher's `r3`.
///
/// # Arguments
/// * `interface` - object whose `+0x0C` descriptor selects the member (r3).
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Safety
/// `interface` must expose a live descriptor at `+0x0C`.
///
/// # Confidence
/// high - the register shuffle, offset and dispatcher address are literal.
pub unsafe fn call_ptmf_scall_8003c960(interface: usize, object: usize) -> u32 {
    ptmf_scall(object, Descriptor::new(interface + 0x0C))
}

/// Walks up to five `+0x30` links, probes each child's virtual `+0x0C`, and
/// hands the surviving node to `0x8015F930`.
///
/// Same body as [`get_base_state_number_8002ec70`] with the sixth-level recursion at
/// `0x8003D9D0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003D8F0`.
/// - Address: `0x8003D8F0`, extent `220` bytes, ending at the `bclr 20,0` at
///   `0x8003D9C8`; one zero word then the recursive twin `0x8003D9D0`.
/// - Table: slot `7` of `0x80306324` (word at `0x80306340`), an 11-slot run.
/// - Observed: the five unrolled `+0x30`/vtable-`+0x0C` probes of
///   [`get_base_state_number_8002ec70`], then `lwz r3,0x30(r31)` + `bl 0x8003D9D0` on the fifth
///   zero answer and `bl 0x8015F930(r31)` on the tail.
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
/// high - the probes, the `0x8003D9D0` recursion and the `0x8015F930` tail are
/// literal; the node roles are not named.
pub unsafe fn get_base_state_number_8003d8f0(this: usize) -> u32 {
    let mut parent = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8003d8f0Parent::at(parent).unk_30();
        let vtable = read_u32(child as usize) as usize;
        result = platform::call1(read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            parent = Obj8003d8f0Parent::at(parent).unk_30() as usize;
        }
    }
    let final_node = if result == 0 {
        let child = Obj8003d8f0Parent::at(parent).unk_30();
        platform::call1(0x8003_D9D0, child)
    } else {
        parent as u32
    };
    platform::call1(0x8015_F930, final_node)
}

// ===========================================================================
// Lane P101 (unreferenced `.text` slice `x2/x00`) - five empty leaves in
// `0x800151EC..0x80019DF4`
// ===========================================================================
//
// Refreshed prologue-shaped starts that no data word names, re-read from
// `work/dol/main.elf`. Each body is exactly one `bclr 20,0` (`0x4E800020`);
// the preceding word is an unconditional tail branch, and the following words
// are zero or the next body's first instruction. No argument is invented.
// ---------------------------------------------------------------------------
// 0x800151EC - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800151EC`.
/// - Address: `0x800151EC`, extent `4` bytes, the single word `blr` at
///   `0x800151EC`; the preceding word is `b 0x80006EA0` and the next body
///   starts at `0x800151F0` (`addi r3,r3,4; b 0x800C9930`).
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
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by the next body's first instruction.
pub unsafe fn noop_800151ec() {}

// ---------------------------------------------------------------------------
// 0x800162D4 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x800162D4`.
/// - Address: `0x800162D4`, extent `4` bytes, the single word `blr` at
///   `0x800162D4`; the preceding word is `b 0x80006EA0`, two zero words
///   follow and the next body starts at `0x800162E0`.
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
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_800162d4() {}

// ---------------------------------------------------------------------------
// 0x80017454 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80017454`.
/// - Address: `0x80017454`, extent `4` bytes, the single word `blr` at
///   `0x80017454`; the preceding word is `b 0x80006EA0`, two zero words
///   follow, `0x80017460` is another empty leaf and the next non-empty body
///   starts at `0x80017470`.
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
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by an empty-leaf stub and zero padding.
pub unsafe fn noop_80017454() {}

// ---------------------------------------------------------------------------
// 0x80019104 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80019104`.
/// - Address: `0x80019104`, extent `4` bytes, the single word `blr` at
///   `0x80019104`; the preceding word is `b 0x80006EA0`, two zero words
///   follow and the next body starts at `0x80019110`.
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
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_80019104() {}

// ---------------------------------------------------------------------------
// 0x80019DF4 - empty unreferenced leaf
// ---------------------------------------------------------------------------

/// Empty unreferenced leaf; returns without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80019DF4`.
/// - Address: `0x80019DF4`, extent `4` bytes, the single word `blr` at
///   `0x80019DF4`; the preceding word is `b 0x80006EA0`, two zero words
///   follow and the next body starts at `0x80019E00`.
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
/// high - the 4-byte body is exactly one `blr`, preceded by a tail branch and
/// followed by zero padding.
pub unsafe fn noop_80019df4() {}

// ===========================================================================
// Lane P118 (deferred3 slice `g00`) - two large starts in `0x80014xxx..0x80015xxx`
// ===========================================================================
//
// `work/phase15/deferred3/g00.tsv` lists starts every earlier lane deferred as
// too large or oblique. Both bodies here are fully literal: every call target,
// branch test, constant and store was read from its own listing.

/// Initialises the GX display list from the two halfword extents under
/// `*(this + 8)`, builds a normalized quad and closes the FIFO.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80014BF0`.
/// - Address: `0x80014BF0`, extent `760` bytes, ending at the `bclr 20,0` at
///   `0x80014EE4`; the word at `0x80014BEC` is zero and the previous routine
///   ends at `0x80014BE8`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`.
/// - Observed: `stwu r1,-0x70`; `mflr`; saves `r29`-`r31`; `r29 = this`;
///   `r5 = *(this+8)`; `h4 = lhz *(r5+4)`, `h6 = lhz *(r5+6)`;
///   `r31 = h4 << 1`, `r30 = h6 << 1`; the `0x43300000`/`lfd` bias turns both
///   into floats; `0x801C9C10(h6, h4, 0.0, 0.0, h4<<1, h6<<1, 0.0, 1.0)`;
///   `0x801C9C60(0, 0, h4<<1, h6<<1)`; `0x801C9D20(0, 0)`;
///   `0x801C1350(r1+0x10, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0)` and
///   `0x801C9840(r1+0x10, 1)`; `0x802C0B60(*(this+8), 0)`; then the literal
///   GX-state calls `0x801C6AC0`..`0x801C86C0`; `0x801C8920(0, r1+0x0C, 0.0,
///   0.0, 0.0, 0.0)`; `0x801C8430(1, r1+0x08)` with `-1` at `r1+0x08`;
///   `0x801C9940(0x80377C58, 0)`; `0x801C9A60(0)`; `0x801C4070`;
///   `0x801C5570(128, 0, 4)`; and sixteen `stb` bytes
///   `0,0,0,0,1,0,1,0,1,1,1,1,0,1,0,1` to `0xCC008000`.
///
/// # Arguments
/// * `this` - object whose `+8` points at the record holding the two halfword
///   extents (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every call target, immediate, offset and float is literal; the GX
/// state each callee configures, and the meaning of the two extents, are
/// inferred from the call shapes only.
pub unsafe fn draw_extent_quad_80014bf0(this: u32) {
    let obj80014bf0 = Obj80014bf0::at(this as usize);
    let extent = obj80014bf0.unk_8() as usize;
    let extent_view = Obj80014bf0Extent::at(extent);
    let h4 = u32::from(extent_view.unk_4());
    let h6 = u32::from(extent_view.unk_6());
    let left = (h4 << 1) & 0xFFFE;
    let right = (h6 << 1) & 0xFFFE;

    let graph = platform::guest_fn!(
        0x801C_9C10usize,
        fn(u32, u32, f32, f32, f32, f32, f32, f32)
    );
    graph(h6, h4, 0.0, 0.0, left as f32, right as f32, 0.0, 1.0);
    platform::call4(0x801C_9C60, 0, 0, left, right);
    platform::call2(0x801C_9D20, 0, 0);

    let block = platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 0x40]);
    let quad = platform::guest_fn!(
        0x801C_1350usize,
        fn(u32, f32, f32, f32, f32, f32, f32)
    );
    quad(
        block.as_mut_ptr() as u32,
        0.0,
        1.0,
        0.0,
        1.0,
        0.0,
        1.0,
    );
    platform::call2(0x801C_9840, block.as_mut_ptr() as u32, 1);
    platform::call2(
        0x802C_0B60,
        obj80014bf0.unk_8(),
        0,
    );
    platform::call1(0x801C_6AC0, 0);
    platform::call1(0x801C_4A20, 1);
    platform::call6(0x801C_47D0, 0, 1, 4, 60, 0, 125);
    platform::call1(0x801C_8110, 0);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8130, 0);
    platform::call4(0x801C_8790, 0, 0, 0, 255);
    platform::call5(0x801C_82F0, 0, 15, 15, 15, 8);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 1);
    platform::call4(0x801C_8DC0, 0, 1, 0, 15);
    platform::call3(0x801C_8E70, 0, 7, 0);
    platform::call5(0x801C_86C0, 7, 0, 0, 7, 0);

    let zero = platform::GuestLocal::at_frame(0x0C, 0u32);
    let scatter = platform::guest_fn!(
        0x801C_8920usize,
        fn(u32, u32, f32, f32, f32, f32)
    );
    scatter(0, zero.as_ptr() as u32, 0.0, 0.0, 0.0, 0.0);
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    let minus_one = platform::GuestLocal::at_frame(0x08, 0xFFFF_FFFFu32);
    platform::call2(0x801C_8430, 1, minus_one.as_ptr() as u32);
    platform::call2(0x801C_9940, 0x8037_7C58, 0);
    platform::call1(0x801C_9A60, 0);
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call2(0x801C_37C0, 13, 1);
    platform::call5(0x801C_40B0, 0, 9, 0, 0, 0);
    platform::call5(0x801C_40B0, 0, 13, 1, 0, 0);
    platform::call3(0x801C_5570, 128, 0, 4);
    for byte in [0u8, 0, 0, 0, 1, 0, 1, 0, 1, 1, 1, 1, 0, 1, 0, 1] {
        platform::write_u8(0xCC00_8000, byte);
    }
}

/// Advances the scene state machine: selects one of the `+0x1D8` slots, marks
/// its target byte, publishes it and resets the `+0x1F8`/`+0x1CC` fields.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80015860`.
/// - Address: `0x80015860`, extent `488` bytes, ending at the `bclr 20,0` at
///   `0x80015A44`; the word at `0x8001585C` is zero and the next routine starts
///   at `0x80015A48`.
/// - Table: none - the `pointers` column is `0` in
///   `work/phase15/deferred3/g00.tsv`.
/// - Observed: `stwu r1,-0x20`; `mflr`; `r30 = this`; `state = *(this+0x1FC)`;
///   `*(this+0x210) = *(this+0x208)`; `state < 21` runs one of
///   `0x800153B0`/`0x80015210`/`0x80015580`/`0x80015200` and picks selector
///   `0`/`1`/`2`/`3` for `state` `0..3`/`4..7`/`8..15`/`16..20`, while
///   `state >= 21` sets selector `5` and marks `*(this+0x1E8)`, `+0x1EC` and
///   `+0x1F0`; the selected `*(this+0x1D8+selector*4)` has byte `+0xBB` bit 0
///   set; `0x800CDC60(pointer)`; `0x800C9A60(pointer, result, 103,
///   *(0x802EDDD0+state*4), 0)`; `+0x44`/`+0x48` of the target copy
///   `*(this+0x1BC)`/`*(this+0x1C0)`; `*(this+0x218) = selector`;
///   `*(this+0x1F4) = *(0x80429E00+0x3C) - 20.0`; byte `+0xBB` of
///   `*(this+0x1D4)`; if `*(this+0x21C) != 0` set `*(this+0x1F8) = 3`, else
///   write `1.0`/`0.025`/zeros to `+0x1A8`, `+0x1B0`, `+0x204`, `+0x200`,
///   `+0x214`, `+0x220`, `+0x1CC`, `+0x1D0` and `+0x1F8 = 1`; `+0x21E =
///   (state == 20)`; `+0x20C = 0`; `0x800156B0(this)`.
///
/// # Arguments
/// * `this` - scene object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch test, offset, constant and call target is literal;
/// the role of the selector array and of the `0x800CDC60` return is inferred
/// from the call shapes.
pub unsafe fn start_small_score_display_80015860(this: u32) {
    let set_flag = |pointer: u32| unsafe {
        let at = pointer as usize + 0xBB;
        platform::write_u8(at, platform::read_u8(at) | 1);
    };

    let t = this as usize;
    let t_view = Obj80015ad0::at(t);
    let state = t_view.unk_1fc() as i32;
    t_view.set_unk_210(t_view.unk_208());
    let index = t_view.unk_208();

    let selector;
    let pointer;
    if state < 21 {
        if state <= 3 {
            platform::call2(0x8001_53B0, this, index);
            selector = 0u32;
        } else if state <= 7 {
            platform::call2(0x8001_5210, this, index);
            selector = 1;
        } else if state <= 15 {
            platform::call2(0x8001_5580, this, index);
            selector = 2;
        } else {
            platform::call2(0x8001_5200, this, index);
            selector = 3;
        }
        pointer = Obj80015ad0::at(t).unk_1d8_by_4(selector as usize);
        set_flag(pointer);
    } else {
        selector = 5;
        set_flag(t_view.unk_1e8());
        set_flag(t_view.unk_1ec());
        set_flag(t_view.unk_1f0());
        pointer = t_view.unk_1f0();
    }

    let drawn = platform::call1(0x800C_DC60, pointer);
    let target = Obj80015ad0::at(t).unk_1d8_by_4(selector as usize);
    let table = platform::read_u32(0x802E_DDD0usize.wrapping_add(t_view.unk_1fc().wrapping_mul(4) as usize));
    platform::call5(0x800C_9A60, target, drawn, 103, table, 0);
    let target_view = LytTextBox::at(Obj80015ad0::at(t).unk_1d8_by_4(selector as usize) as usize);
    target_view.as_lyt_pane().scale().set_x(t_view.unk_1bc());
    target_view.as_lyt_pane().scale().set_y(t_view.unk_1c0());
    t_view.set_unk_218(selector);

    let clock = platform::read_u32(0x8042_9E00) as usize;
    let clock_view = Obj80015860::at(clock);
    t_view.set_unk_1f4(clock_view.unk_3c() - 20.0);
    set_flag(t_view.unk_1d4());

    if t_view.unk_21c() != 0 {
        t_view.set_unk_1f8(3);
    } else {
        t_view.set_unk_1a8(1.0);
        t_view.set_unk_1b0(0.025);
        t_view.set_unk_204(0);
        t_view.set_unk_200(0);
        t_view.set_unk_214(0);
        t_view.set_unk_220(0);
        t_view.set_unk_1cc(0.0);
        t_view.set_unk_1d0(0.0);
        t_view.set_unk_1f8(1);
    }

    t_view.set_unk_21e(u8::from(t_view.unk_1fc() == 20));
    t_view.set_unk_20c(0);
    platform::call1(0x8001_56B0, this);
}

/// Tail-dispatches through virtual slot `+0x28` of the object at `+0x7C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80020FF0`.
/// - Address: `0x80020FF0`, extent `20` bytes, ending at `bcctr 20,0` at
///   `0x80021000`; three zero words follow and the next untabled body begins at
///   `0x80021010`. The preceding word at `0x80020FEC` is `blr` (it closes the
///   body that restores with `addi r1,r1,32` at `0x80020FE8`).
/// - Table: none - `docs/UNTABLED_POINTER_TABLES.md` records no pointer word for
///   this thunk (a full-image scan for the little-endian word `0x80020FF0`
///   finds nothing); the thunk is the first 20 bytes of the call-site-only
///   cluster `gap:0x80020ff0` (#33), whose listed member entry is `0x80021010`
///   (216 bytes) after the padding.
/// - Observed: `lwz r3,0x7c(r3)` loads a child object, `lwz r12,0x0(r3)` its
///   vtable and `lwz r12,0x28(r12)` the method word; `mtspr ctr,r12` plus
///   `bcctr` then tail-call `slot28(child)`. No frame is built and no register
///   other than `r3`/`r12` is written, so `r4..r10` reach the method unchanged.
///
/// # Arguments
/// * `this` - owner object holding the dispatch target at `+0x7C`.
/// * `a`, `b`, `c` - the incoming `r4..r6`, forwarded to the method untouched.
///
/// # Returns
/// Whatever the method in vtable slot `+0x28` leaves in `r3`.
///
/// # Safety
/// `this + 0x7C` must hold a live object pointer, and that object's first word
/// must be a vtable whose `+0x28` slot is a valid function pointer taking the
/// child in `r3`.
///
/// # Confidence
/// high - all five instructions are literal; only the arity of the forwarded
/// `r4..r6` is a modelling choice, since the body itself never reads them.
pub unsafe fn forward_member7c_vslot28_80020ff0(this: usize, a: u32, b: u32, c: u32) -> u32 {
    let obj80020ff0 = Obj80020ff0::at(this);
    let child = obj80020ff0.unk_7c() as usize;
    let vtable = read_u32(child) as usize;
    platform::call4(read_u32(vtable + crate::game::vslot::S_STATE_MGR_GET_STATE_ID) as usize, child as u32, a, b, c)
}

/// Per-frame motion tail shared by the coin actors: counts down two halfword
/// timers and retires the actor when the first reaches zero.
///
/// The halfword at `+0x744` is decremented when non-zero. When the result is
/// at least `0xB4` the body returns; when it is exactly `0` the actor is handed
/// to the recursive shutdown marker `0x80162510` by a tail branch. Otherwise
/// the halfword at `+0x746` is decremented, or reloaded with `4` while bit 0 of
/// the halfword at `+0x748` is toggled.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for 0x80027D70.
/// - Evidence: `work/dol/main.elf` at `0x80027D70..0x80027DCC` (92 bytes).
///   The listed word `0x80027D6C` is zero padding, so the body starts at
///   `0x80027D70`.
/// - observed: `lhz r4,0x744(r3)` / `cmpwi cr0,r4,0` / `bc 12,2` around the
///   `addi r0,r4,-1` / `sth r0,0x744(r3)` pair; `cmplwi cr0,r0,0xB4` followed
///   by `bclr 4,0` (return at or above `0xB4`); `cmpwi cr0,r0,0` /
///   `bc 4,2` then the tail `b 0x80162510`; the `lhz r4,0x746(r3)` decrement
///   with `blr`; and the `li r4,4` / `sth r4,0x746(r3)` / `xori r0,r0,1` /
///   `sth r0,0x748(r3)` reload arm.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Updates the halfwords at `+0x744`, `+0x746` and `+0x748`; may hand the actor
/// to `0x80162510`.
///
/// # Safety
/// `this` must be live through `+0x748`. The tail call requires an actor whose
/// `+0x0B`/`+0x0A`/`+0x60` fields are readable, as `0x80162510` expects.
///
/// # Confidence
/// high - the two counters, the `0xB4` bound, the toggle and the tail branch
/// are literal.
pub unsafe fn tick_blink_timer_80027d70(this: usize) {
    let obj80027470 = Obj80027470::at(this);
    let mut timer = obj80027470.unk_744();
    if timer != 0 {
        timer = timer.wrapping_sub(1);
        obj80027470.set_unk_744(timer);
    }
    let timer = obj80027470.unk_744();
    if timer >= 0xb4 {
        return;
    }
    if timer == 0 {
        platform::call1(0x8016_2510, this as u32);
        return;
    }
    let reload = obj80027470.unk_746();
    if reload != 0 {
        obj80027470.set_unk_746(reload.wrapping_sub(1));
        return;
    }
    let toggle = obj80027470.unk_748();
    obj80027470.set_unk_746(4);
    obj80027470.set_unk_748(toggle ^ 1);
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800162a0`, extent 16 bytes, ending at `0x800162ac`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_800162a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80016980`, extent 16 bytes, ending at `0x8001698c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_80016980(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80017420`, extent 16 bytes, ending at `0x8001742c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_80017420(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// `and` with the mask at `this+0x1c`, then `neg`/`or`/`rlwinm r0,1,31,31`.
///
/// # Original (untabled)
/// - Address: `0x80017ce0`, extent 24 bytes, ending at `0x80017cf4`; no `functions.tsv` row.
/// - Observed: `lwz r0,0x1c(r3)` / `and r3,r4,r0` / `neg r0,r3` /
///   `or r0,r0,r3` / `rlwinm r3,r0,1,31,31` / `blr`.
///
/// # Arguments
/// - `this`: object holding the mask at `+0x1c`.
/// - `value`: word masked before the test.
///
/// # Returns
/// Bit 30 of `(-t | t)` where `t = value & mask`, as `0`/`1`.
///
/// # Safety
/// `this+0x1c` must be readable.
///
/// # Confidence
/// medium - the arithmetic is literal; the source predicate is ambiguous.
pub unsafe fn test_mask_bits_80017ce0(this: usize, value: u32) -> u32 {
    let obj80017ce0 = Obj80017ce0::at(this);
    let mask = obj80017ce0.unk_1c();
    let t = value & mask;
    (((t.wrapping_neg() | t) << 1) >> 31)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018160`, extent 16 bytes, ending at `0x8001816c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_80018160(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018250`, extent 16 bytes, ending at `0x8001825c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot1c_80018250(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800190e0`, extent 16 bytes, ending at `0x800190ec`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot10_800190e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800191b0`, extent 16 bytes, ending at `0x800191bc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_800191b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019460`, extent 16 bytes, ending at `0x8001946c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_80019460(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019dd0`, extent 16 bytes, ending at `0x80019ddc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot10_80019dd0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019ea0`, extent 16 bytes, ending at `0x80019eac`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_80019ea0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001a180`, extent 16 bytes, ending at `0x8001a18c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_8001a180(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001aaf0`, extent 16 bytes, ending at `0x8001aafc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot10_8001aaf0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001abc0`, extent 16 bytes, ending at `0x8001abcc`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot18_8001abc0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001ae70`, extent 16 bytes, ending at `0x8001ae7c`; no `functions.tsv` row.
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
pub unsafe fn forward_member18_vslot0c_8001ae70(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Loads `this+0x7c` and tail-dispatches its vtable entry `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80024100`, extent 20 bytes, ending at `0x80024110`; no `functions.tsv` row.
/// - Observed: `lwz r3,0x7c(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x7c` must hold a readable object whose vtable has `+0x10`.
///
/// # Confidence
/// high - the five instructions are literal.
pub unsafe fn forward_member7c_vslot10_80024100(this: usize) -> u32 {
    let obj80020ff0 = Obj80020ff0::at(this);
    let member = obj80020ff0.unk_7c() as usize;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_MGR_EXECUTE_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Clears four low flag bits of `[[this+8]+0x18]` and tail-calls `0x802C02C0`.
///
/// # Original (untabled)
/// - Address: `0x80014AD0`, extent 88 bytes, ending at `b 0x802C02C0` at `0x80014B24`.
/// - Observed: four `lbz r0,0x18(r8)` / clear / `stb` pairs on `[[this+8]+0x18]`:
///   `rlwinm ...,0,24,30` (clears bit 0), then `andi.` `0xFD`, `0xFB`, `0xF7`;
///   `li r4,0`; `li r5,0`; `li r6,1`; `li r7,-1`; `b 0x802C02C0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// medium - the four clears are literal (`~0x1`,`~0x2`,`~0x4`,
///   `~0x8`); the callee's meaning is unknown, `r7=-1` is passed through.
pub unsafe fn clear_texture_flags_80014ad0(this: usize) {
    let obj80014ad0 = Obj80014ad0::at(this);
    let obj = obj80014ad0.unk_8() as usize;
    let obj_view = EGGCapTexture::at(obj);
    obj_view.set_unk_18(obj_view.unk_18() & !0x01);
    obj_view.set_unk_18(obj_view.unk_18() & !0x02);
    obj_view.set_unk_18(obj_view.unk_18() & !0x04);
    obj_view.set_unk_18(obj_view.unk_18() & !0x08);
    platform::call7(0x802C_02C0, obj as u32, 0, 0, 1, 0xFFFF_FFFF, 0, 0);
}

/// Tail-calls `0x800C9500` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x800162F0`, extent 8 bytes, ending at `b 0x800C9500` at `0x800162F4`.
/// - Observed: `addi r3,r3,8`; `b 0x800C9500`.
/// # Returns
/// the callee's `r3`.
/// # Confidence
/// high - literal.
pub unsafe fn warning_battery_initialize_state_disp_wait(this: usize) -> u32 {
    platform::call1(0x800C_9500, this.wrapping_add(8) as u32)
}

/// Zeroes the counter at `+0x290`.
///
/// # Original (untabled)
/// - Address: `0x80016760`, extent 12 bytes, ending at `blr` at `0x80016768`.
/// - Observed: `li r0,0`; `stw r0,0x290(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store.
pub unsafe fn warning_battery_initialize_state_disp_end_wait(this: usize) {
    let obj80016760 = Obj80016760::at(this);
    obj80016760.set_unk_290(0);
}

/// Bumps the counter at `+0x290` and fires the `+0x1A0` callback at `120`.
///
/// # Original (untabled)
/// - Address: `0x80016770`, extent 44 bytes, ending at `bcctr 20,0` at `0x80016798`.
/// - Observed: `lwz r4,0x290(r3)`; `addi r0,r4,1`; `stw r0,0x290(r3)`;
///   `cmpi cr0,0,r0,120`; `bclr 12,0` (return while below `120`); then
///   `lwzu r12,0x1A0(r3)` slot `0x18` with `r4 = 0x80351FF8`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - the counter and threshold are literal; the slot
///   argument is a vtable descriptor table.
pub unsafe fn warning_battery_execute_state_disp_end_wait(this: usize) {
    let obj80016760 = Obj80016760::at(this);
    let next = obj80016760.unk_290().wrapping_add(1);
    obj80016760.set_unk_290(next);
    if (next as i32) < 120 {
        return;
    }
    let sub = this + 0x1A0;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_1FF8);
}

/// Stores zero through the out-pointer.
///
/// # Original (untabled)
/// - Address: `0x80016910`, extent 12 bytes, ending at `blr` at `0x80016918`.
/// - Observed: `li r0,0`; `stw r0,0x0(r4)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x800127E0`.
pub unsafe fn clear_word_80016910(_this: usize, out: usize) {
    write_u32(out, 0);
}

/// Virtual-slot trampoline: dispatches slot `+0x28` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x80016920`, extent 28 bytes, ending at `bcctr 20,0` at `0x80016938`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x28(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline; byte-identical to `0x800127F0`.
pub unsafe fn forward_member08_vslot28_with_arg04_80016920(this: usize) -> u32 {
    let obj80016920 = Obj80016920::at(this);
    let arg = obj80016920.unk_4();
    let obj = obj80016920.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_F_STATE_ID_INITIALIZE_STATE) as usize, obj as u32, arg)
}

/// Virtual-slot trampoline: dispatches slot `+0x2C` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x80016940`, extent 28 bytes, ending at `bcctr 20,0` at `0x80016958`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x2C(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline; byte-identical to `0x80012810`.
pub unsafe fn forward_member08_vslot2c_with_arg04_80016940(this: usize) -> u32 {
    let obj80016940 = Obj80016940::at(this);
    let arg = obj80016940.unk_4();
    let obj = obj80016940.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_F_STATE_ID_EXECUTE_STATE) as usize, obj as u32, arg)
}

/// Virtual-slot trampoline: dispatches slot `+0x30` of `[this+8]` with `[this+4]`.
///
/// # Original (untabled)
/// - Address: `0x80016960`, extent 28 bytes, ending at `bcctr 20,0` at `0x80016978`.
/// - Observed: `mr r4,r3`; `lwz r3,0x8(r3)`; `lwz r4,0x4(r4)`; `lwz r12,0x0(r3)`;
///   `lwz r12,0x30(r12)`; `bcctr 20,0`.
/// # Returns
/// the slot's `r3`.
/// # Confidence
/// high - literal trampoline; byte-identical to `0x80012830`.
pub unsafe fn forward_member08_vslot30_with_arg04_80016960(this: usize) -> u32 {
    let obj80016960 = Obj80016960::at(this);
    let arg = obj80016960.unk_4();
    let obj = obj80016960.unk_8() as usize;
    let vt = read_u32(obj) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_F_STATE_ID_FINALIZE_STATE) as usize, obj as u32, arg)
}

/// Seeds the mode word at `+0x224` from `+0x22F` and resets `+0x228`.
///
/// # Original (untabled)
/// - Address: `0x800179E0`, extent 44 bytes, ending at `blr` at `0x80017A08`.
/// - Observed: `lbz r0,0x22F(r3)`; `cmpi`; nonzero stores `2` at `+0x224` (via
///   `b 0x80017A00`), zero stores `1`; then `li r0,-1`; `stw r0,0x228(r3)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - the branch and both stores are literal.
pub unsafe fn warning_error_info_finalize_state_button_on_stage_anime_end_wait(this: usize) {
    let obj800179e0 = Obj800179e0::at(this);
    if obj800179e0.unk_22f() != 0 {
        obj800179e0.set_unk_224(2);
    } else {
        obj800179e0.set_unk_224(1);
    }
    obj800179e0.set_unk_228(0xFFFF_FFFF);
}

/// Tail-calls channel `17` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80017ED0`, extent 12 bytes, ending at `b 0x800C9380` at `0x80017ED8`.
/// - Observed: `li r4,17`; `addi r3,r3,8`; `b 0x800C9380`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn warning_error_info_initialize_state_disp_end_wait(this: usize) {
    platform::call2(0x800C_9380, this.wrapping_add(8) as u32, 17);
}

/// Tail-calls channel `19` on the `+0x8` sub-object.
///
/// # Original (untabled)
/// - Address: `0x80018050`, extent 16 bytes, ending at `b 0x800C92F0` at `0x8001805C`.
/// - Observed: `li r4,19`; `li r5,0`; `addi r3,r3,8`; `b 0x800C92F0`.
/// # Returns
/// nothing (tail call).
/// # Confidence
/// high - literal.
pub unsafe fn warning_error_info_initialize_state_exit_anime_end_wait(this: usize) {
    platform::call3(0x800C_92F0, this.wrapping_add(8) as u32, 19, 0);
}

/// Fires the `+0x1A0` callback once the global `+0x74` word is zero.
///
/// # Original (untabled)
/// - Address: `0x800180F0`, extent 40 bytes, ending at `bcctr 20,0` at `0x80018114`.
/// - Observed: `lwz r4,0xFFFFA938(r13)`; `lwz r0,0x74(r4)`; `cmpi`; `bclr 4,2`;
///   `lwzu r12,0x1A0(r3)` slot `0x18` with `r4 = 0x80352238`.
/// # Returns
/// nothing.
/// # Confidence
/// medium - literal; `bclr 4,2` returns while the word is non-zero, `r13`
///   is the fixed `0x8042F680` (the global is `0x80429FB8`), the incoming `r4`
///   (`sda`) is unused, and the slot argument is a vtable descriptor table.
pub unsafe fn warning_error_info_execute_state_file_delete_wait(this: usize, sda: u32) {
    // `lwz r4,-0x56C8(r13)` with the fixed `r13 = 0x8042F680`; the incoming
    // `r4` is overwritten before it is read.
    let _ = sda;
    let global = read_u32(0x8042_9FB8) as usize;
    let global_view = Obj800180f0::at(global);
    if global_view.unk_74() != 0 {
        return;
    }
    let sub = this + 0x1A0;
    let vt = read_u32(sub) as usize;
    platform::call2(read_u32(vt + crate::game::vslot::S_STATE_MGR_CHANGE_STATE) as usize, sub as u32, 0x8035_2238);
}

/// Stores zero through the out-pointer.
///
/// # Original (untabled)
/// - Address: `0x800181E0`, extent 12 bytes, ending at `blr` at `0x800181E8`.
/// - Observed: `li r0,0`; `stw r0,0x0(r4)`; `blr`.
/// # Returns
/// nothing.
/// # Confidence
/// high - one literal store; byte-identical to `0x800127E0`.
pub unsafe fn clear_word_800181e0(_this: usize, out: usize) {
    write_u32(out, 0);
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x800181F0`, extent 28 bytes, ending at `bcctr 20,0` at `0x80018208`.
/// - observed: `mr r4,r3; lwz r3,8(r3); lwz r4,4(r4); lwz r12,0(r3); lwz r12,0x28(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - all seven words literal.
pub unsafe fn forward_member08_vslot28_with_arg04_800181f0(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80018210`, extent 28 bytes, ending at `bcctr 20,0` at `0x80018228`.
/// - observed: same body as [`forward_member08_vslot28_with_arg04_800181f0`] with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_80018210(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80018230`, extent 28 bytes, ending at `bcctr 20,0` at `0x80018248`.
/// - observed: same body as [`forward_member08_vslot28_with_arg04_800181f0`] with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_80018230(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Clears bit 0 of the byte at `+0xBB` of the object named by `+0x1D8`.
///
/// # Original (untabled)
/// - `0x80019120`, extent 20 bytes, ending at `bclr 20,0` at `0x80019130`.
/// - observed: `lwz r3,0x1d8(r3); lbz r0,0xbb(r3); rlwinm r0,r0,0,24,30; stb r0,0xbb(r3)` (mask keeps bits 7..1, i.e. clears bit 0).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_initialize_state_start_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = object_view.unk_bb() & 0xFE;
    object_view.set_unk_bb(value);
}

/// Empty virtual method: returns immediately.
///
/// # Original (untabled)
/// - `0x800191C0`, extent 4 bytes, the single `bclr 20,0`.
/// - observed: `bclr 20,0`; pointer-referenced as its own table entry.
///
/// # Returns
/// `r3` passes through unchanged.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_finalize_state_start_wait() {}

/// Sets `+0x1E6 = 1`, forces bit 0 of the `+0xBB` byte, then tail-calls
/// `0x800C92F0(this + 4, 0, 0)`.
///
/// # Original (untabled)
/// - `0x800191D0`, extent 44 bytes, ending at `b 0x800C92F0` at `0x800191F8`.
/// - observed: `li r0,1; stb r0,0x1e6(r3)`, `lwz r6,0x1d8(r3)`,
///   `rlwinm r0,r0,0,24,30; ori r0,r0,1`, then `li r4,0; li r5,0; addi r3,r3,4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_initialize_state_open_anime_end_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(1);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = (object_view.unk_bb() & 0xFE) | 1;
    object_view.set_unk_bb(value);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 0, 0)
}

/// Clears `+0x1E6`.
///
/// # Original (untabled)
/// - `0x80019260`, extent 12 bytes, ending at `bclr 20,0` at `0x80019268`.
/// - observed: `li r0,0; stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_finalize_state_open_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(0);
}

/// Clears `+0x1E7`, then tail-calls `0x800C92F0(this + 4, 1, 0)`.
///
/// # Original (untabled)
/// - `0x80019270`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80019284`.
/// - observed: `li r0,0; stb r0,0x1e7(r3); li r4,1; li r5,0; addi r3,r3,4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_initialize_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e7(0);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 1, 0)
}

/// Returns if `+0x1E7` is clear; otherwise clears it and tail-calls the
/// virtual `+0x18` method of the holder at `+0x19C` with `r4 = 0x803523B8`.
///
/// # Original (untabled)
/// - `0x80019290`, extent 44 bytes, ending at `bcctr 20,0` at `0x800192B8`.
/// - observed: `lbz r0,0x1e7(r3); cmpi r0,0; bclr 12,2` (beqlr),
///   `stb r0,0x1e7(r3)`, `lis r4,0x8035; lwzu r12,0x19c(r3); addi r4,r4,9144;
///   lwz r12,0x18(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` on the early-out.
///
/// # Confidence
/// high - guards, slot and literal are exact.
pub unsafe fn warning_nunchuk_execute_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    if obj80019120.unk_1e7() == 0 {
        return this as u32;
    }
    obj80019120.set_unk_1e7(0);
    let object = this + 0x19C;
    let holder = crate::platform::read_u32(object) as usize;
    let holder_view = RecWarningNunchukExecuteStateExitWait::at(holder);
    let method = holder_view.unk_18() as usize;
    crate::platform::call2(method, object as u32, 0x8035_23B8)
}

/// Tail-calls `0x800C9490(this + 4, 1)`.
///
/// # Original (untabled)
/// - `0x800192C0`, extent 12 bytes, ending at `b 0x800C9490` at `0x800192C8`.
/// - observed: `li r4,1; addi r3,r3,4; b 0x800C9490`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_finalize_state_exit_wait(this: usize) -> u32 {
    crate::platform::call2(0x800C_9490, (this + 4) as u32, 1)
}

/// Sets `+0x1E6 = 1`, then tail-calls `0x800C92F0(this + 4, 2, 0)`.
///
/// # Original (untabled)
/// - `0x800192D0`, extent 24 bytes, ending at `b 0x800C92F0` at `0x800192E4`.
/// - observed: `li r0,1; stb r0,0x1e6(r3); li r4,2; li r5,0; addi r3,r3,4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_initialize_state_exit_anime_end_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(1);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 2, 0)
}

/// Clears `+0x1E5` and `+0x1E6`.
///
/// # Original (untabled)
/// - `0x80019350`, extent 16 bytes, ending at `bclr 20,0` at `0x8001935C`.
/// - observed: `li r0,0; stb r0,0x1e5(r3); stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_nunchuk_finalize_state_exit_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e5(0);
    obj80019120.set_unk_1e6(0);
}

/// Stores `0` through the `r4` pointer.
///
/// # Original (untabled)
/// - `0x800193F0`, extent 12 bytes, ending at `bclr 20,0` at `0x800193F8`.
/// - observed: `li r0,0; stw r0,0(r4)`; `r3` is unused.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn clear_word_800193f0(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80019400`, extent 28 bytes, ending at `bcctr 20,0` at `0x80019418`.
/// - observed: same thunk as [`forward_member08_vslot28_with_arg04_800181f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot28_with_arg04_80019400(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80019420`, extent 28 bytes, ending at `bcctr 20,0` at `0x80019438`.
/// - observed: same thunk with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_80019420(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x80019440`, extent 28 bytes, ending at `bcctr 20,0` at `0x80019458`.
/// - observed: same thunk with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_80019440(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Clears bit 0 of the byte at `+0xBB` of the object named by `+0x1D8`.
///
/// # Original (untabled)
/// - `0x80019E10`, extent 20 bytes, ending at `bclr 20,0` at `0x80019E20`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_start_wait`].
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_initialize_state_start_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = object_view.unk_bb() & 0xFE;
    object_view.set_unk_bb(value);
}

/// Empty virtual method: returns immediately.
///
/// # Original (untabled)
/// - `0x80019EB0`, extent 4 bytes, the single `bclr 20,0`.
/// - observed: `bclr 20,0`.
///
/// # Returns
/// `r3` passes through unchanged.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_finalize_state_start_wait() {}

/// Sets `+0x1E6 = 1`, forces bit 0 of `+0xBB`, then tail-calls
/// `0x800C92F0(this + 4, 0, 0)`.
///
/// # Original (untabled)
/// - `0x80019EC0`, extent 44 bytes, ending at `b 0x800C92F0` at `0x80019EE8`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_open_anime_end_wait`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_initialize_state_open_anime_end_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(1);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = (object_view.unk_bb() & 0xFE) | 1;
    object_view.set_unk_bb(value);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 0, 0)
}

/// Clears `+0x1E6`.
///
/// # Original (untabled)
/// - `0x80019F50`, extent 12 bytes, ending at `bclr 20,0` at `0x80019F58`.
/// - observed: `li r0,0; stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_finalize_state_open_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(0);
}

/// Clears `+0x1E7`, then tail-calls `0x800C92F0(this + 4, 1, 0)`.
///
/// # Original (untabled)
/// - `0x80019F60`, extent 24 bytes, ending at `b 0x800C92F0` at `0x80019F74`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_exit_wait`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_initialize_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e7(0);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 1, 0)
}

/// Guarded `+0x1E7` clear, then virtual `+0x18` tail call with
/// `r4 = 0x803524B8`.
///
/// # Original (untabled)
/// - `0x80019F80`, extent 44 bytes, ending at `bcctr 20,0` at `0x80019FA8`.
/// - observed: same shape as [`warning_nunchuk_execute_state_exit_wait`], but `addi r4,r4,9400`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` on the early-out.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_execute_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    if obj80019120.unk_1e7() == 0 {
        return this as u32;
    }
    obj80019120.set_unk_1e7(0);
    let object = this + 0x19C;
    let holder = crate::platform::read_u32(object) as usize;
    let holder_view = RecWarningOtherExecuteStateExitWait::at(holder);
    let method = holder_view.unk_18() as usize;
    crate::platform::call2(method, object as u32, 0x8035_24B8)
}

/// Tail-calls `0x800C9490(this + 4, 1)`.
///
/// # Original (untabled)
/// - `0x80019FB0`, extent 12 bytes, ending at `b 0x800C9490` at `0x80019FB8`.
/// - observed: `li r4,1; addi r3,r3,4; b 0x800C9490`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_finalize_state_exit_wait(this: usize) -> u32 {
    crate::platform::call2(0x800C_9490, (this + 4) as u32, 1)
}

/// Clears `+0x1E6`.
///
/// # Original (untabled)
/// - `0x8001A070`, extent 12 bytes, ending at `bclr 20,0` at `0x8001A078`.
/// - observed: `li r0,0; stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_other_finalize_state_exit_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(0);
}

/// Stores `0` through the `r4` pointer.
///
/// # Original (untabled)
/// - `0x8001A110`, extent 12 bytes, ending at `bclr 20,0` at `0x8001A118`.
/// - observed: `li r0,0; stw r0,0(r4)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn clear_word_8001a110(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001A120`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001A138`.
/// - observed: same thunk as [`forward_member08_vslot28_with_arg04_800181f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot28_with_arg04_8001a120(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001A140`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001A158`.
/// - observed: same thunk with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_8001a140(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001A160`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001A178`.
/// - observed: same thunk with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_8001a160(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Clears bit 0 of the byte at `+0xBB` of the object named by `+0x1D8`.
///
/// # Original (untabled)
/// - `0x8001AB30`, extent 20 bytes, ending at `bclr 20,0` at `0x8001AB40`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_start_wait`].
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_initialize_state_start_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = object_view.unk_bb() & 0xFE;
    object_view.set_unk_bb(value);
}

/// Empty virtual method: returns immediately.
///
/// # Original (untabled)
/// - `0x8001ABD0`, extent 4 bytes, the single `bclr 20,0`.
/// - observed: `bclr 20,0`.
///
/// # Returns
/// `r3` passes through unchanged.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_finalize_state_start_wait() {}

/// Sets `+0x1E6 = 1`, forces bit 0 of `+0xBB`, then tail-calls
/// `0x800C92F0(this + 4, 0, 0)`.
///
/// # Original (untabled)
/// - `0x8001ABE0`, extent 44 bytes, ending at `b 0x800C92F0` at `0x8001AC08`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_open_anime_end_wait`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_initialize_state_open_anime_end_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(1);
    let object = obj80019120.unk_1d8() as usize;
    let object_view = Obj800191201D8::at(object);
    let value = (object_view.unk_bb() & 0xFE) | 1;
    object_view.set_unk_bb(value);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 0, 0)
}

/// Clears `+0x1E6`.
///
/// # Original (untabled)
/// - `0x8001AC70`, extent 12 bytes, ending at `bclr 20,0` at `0x8001AC78`.
/// - observed: `li r0,0; stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_finalize_state_open_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(0);
}

/// Clears `+0x1E7`, then tail-calls `0x800C92F0(this + 4, 1, 0)`.
///
/// # Original (untabled)
/// - `0x8001AC80`, extent 24 bytes, ending at `b 0x800C92F0` at `0x8001AC94`.
/// - observed: byte-identical to [`warning_nunchuk_initialize_state_exit_wait`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_initialize_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e7(0);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 1, 0)
}

/// Guarded `+0x1E7` clear, then virtual `+0x18` tail call with
/// `r4 = 0x803525B8`.
///
/// # Original (untabled)
/// - `0x8001ACA0`, extent 44 bytes, ending at `bcctr 20,0` at `0x8001ACC8`.
/// - observed: same shape as [`warning_nunchuk_execute_state_exit_wait`], but `addi r4,r4,9656`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` on the early-out.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_execute_state_exit_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    if obj80019120.unk_1e7() == 0 {
        return this as u32;
    }
    obj80019120.set_unk_1e7(0);
    let object = this + 0x19C;
    let holder = crate::platform::read_u32(object) as usize;
    let holder_view = RecWarningYoKoExecuteStateExitWait::at(holder);
    let method = holder_view.unk_18() as usize;
    crate::platform::call2(method, object as u32, 0x8035_25B8)
}

/// Tail-calls `0x800C9490(this + 4, 1)`.
///
/// # Original (untabled)
/// - `0x8001ACD0`, extent 12 bytes, ending at `b 0x800C9490` at `0x8001ACD8`.
/// - observed: `li r4,1; addi r3,r3,4; b 0x800C9490`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_finalize_state_exit_wait(this: usize) -> u32 {
    crate::platform::call2(0x800C_9490, (this + 4) as u32, 1)
}

/// Sets `+0x1E6 = 1`, then tail-calls `0x800C92F0(this + 4, 2, 0)`.
///
/// # Original (untabled)
/// - `0x8001ACE0`, extent 24 bytes, ending at `b 0x800C92F0` at `0x8001ACF4`.
/// - observed: `li r0,1; stb r0,0x1e6(r3); li r4,2; li r5,0; addi r3,r3,4`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_initialize_state_exit_anime_end_wait(this: usize) -> u32 {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e6(1);
    crate::platform::call3(0x800C_92F0, (this + 4) as u32, 2, 0)
}

/// Clears `+0x1E5` and `+0x1E6`.
///
/// # Original (untabled)
/// - `0x8001AD60`, extent 16 bytes, ending at `bclr 20,0` at `0x8001AD6C`.
/// - observed: `li r0,0; stb r0,0x1e5(r3); stb r0,0x1e6(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn warning_yo_ko_finalize_state_exit_anime_end_wait(this: usize) {
    let obj80019120 = Obj80019120::at(this);
    obj80019120.set_unk_1e5(0);
    obj80019120.set_unk_1e6(0);
}

/// Stores `0` through the `r4` pointer.
///
/// # Original (untabled)
/// - `0x8001AE00`, extent 12 bytes, ending at `bclr 20,0` at `0x8001AE08`.
/// - observed: `li r0,0; stw r0,0(r4)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn clear_word_8001ae00(_this: usize, out: usize) {
    crate::platform::write_u32(out, 0);
}

/// Forwards to `vtable[0x28]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001AE10`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001AE28`.
/// - observed: same thunk as [`forward_member08_vslot28_with_arg04_800181f0`].
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot28_with_arg04_8001ae10(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x28) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x2C]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001AE30`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001AE48`.
/// - observed: same thunk with slot `0x2C`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot2c_with_arg04_8001ae30(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x2C) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Forwards to `vtable[0x30]` of the sub-object at `+0x08`.
///
/// # Original (untabled)
/// - `0x8001AE50`, extent 28 bytes, ending at `bcctr 20,0` at `0x8001AE68`.
/// - observed: same thunk with slot `0x30`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn forward_member08_vslot30_with_arg04_8001ae50(this: usize) -> u32 {
    let obj800181f0 = Obj800181f0::at(this);
    let object = obj800181f0.object() as usize;
    let arg = obj800181f0.arg();
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize;
    crate::platform::call2(method, object as u32, arg)
}

/// Returns when `+0x1C0` is zero; otherwise tail-calls `0x80006EA0(this + 0x14)`.
///
/// # Original (untabled)
/// - `0x8001B600`, extent 20 bytes, ending at `b 0x80006EA0` at `0x8001B610`.
/// - observed: `lbz r0,0x1c0(r3); cmpi r0,0; bclr 12,2` (beqlr),
///   `addi r3,r3,20; b 0x80006EA0`.
///
/// # Returns
/// The callee's `r3`, or unchanged `this` on the early-out.
///
/// # Confidence
/// high - literal.
pub unsafe fn entry_multi_layout_if_flag_set_8001b600(this: usize) -> u32 {
    let obj8001b600 = Obj8001b600::at(this);
    if obj8001b600.unk_1c0() == 0 {
        return this as u32;
    }
    crate::platform::call1(0x8000_6EA0, (this + 0x14) as u32)
}

/// Returns `table[index]` from the signed-halfword table at `0x802EE0E8`,
/// converted to `f32`.
///
/// # Original (untabled)
/// - `0x800204F0`, extent 56 bytes, ending at `bclr 20,0` at `0x80020524`.
/// - observed: `lis r3,0x802f; addi r3,r3,-7960`, `lhax r0,r3,r4`,
///   `xoris r0,r0,0x8000`, the `0x4330000080000000` double dance and
///   `fsubs f1,f0,f1` (the signed short -> float idiom).
///
/// # Returns
/// The `f32` value in `f1`.
///
/// # Confidence
/// high - table base, scale (`index * 2`) and conversion are literal.
pub unsafe fn get_table_802ee0e8_f32_800204f0(_this: usize, index: u32) -> f32 {
    let raw = Dat802ee0e8::at(0x802E_E0E8).unk_0_by_2(index as usize) as i16;
    raw as f32
}

/// Returns `table[index]` from `0x802EE148` as `f32`.
///
/// # Original (untabled)
/// - `0x80020530`, extent 56 bytes, ending at `bclr 20,0` at `0x80020564`.
/// - observed: same conversion as [`get_table_802ee0e8_f32_800204f0`], table base `-7864`.
///
/// # Returns
/// The `f32` value in `f1`.
///
/// # Confidence
/// high - literal.
pub unsafe fn get_table_802ee148_f32_80020530(_this: usize, index: u32) -> f32 {
    let raw = Dat802ee148::at(0x802E_E148).unk_0_by_2(index as usize) as i16;
    raw as f32
}

/// Returns `table[index]` from `0x802EE180` as `f32`.
///
/// # Original (untabled)
/// - `0x80020570`, extent 56 bytes, ending at `bclr 20,0` at `0x800205A4`.
/// - observed: same conversion as [`get_table_802ee0e8_f32_800204f0`], table base `-7808`.
///
/// # Returns
/// The `f32` value in `f1`.
///
/// # Confidence
/// high - literal.
pub unsafe fn get_table_802ee180_f32_80020570(_this: usize, index: u32) -> f32 {
    let raw = Dat802ee180::at(0x802E_E180).unk_0_by_2(index as usize) as i16;
    raw as f32
}

/// Returns `256.0 - table[index]` for the signed-halfword table at
/// `0x802EE148`.
///
/// # Original (untabled)
/// - `0x80020600`, extent 64 bytes, ending at `bclr 20,0` at `0x8002063C`.
/// - observed: the [`get_table_802ee148_f32_80020530`] conversion, then
///   `lfs f0,0xffff81f0(r2)` (`256.0` = `0x8042B270`) and `fsubs f1,f0,f1`.
///
/// # Returns
/// The `f32` value in `f1`.
///
/// # Confidence
/// high - literal; `0x8042B270` reads `0x43800000`.
pub unsafe fn get_256_minus_table_802ee148_80020600(_this: usize, index: u32) -> f32 {
    let raw = Dat802ee148::at(0x802E_E148).unk_0_by_2(index as usize) as i16;
    256.0 - raw as f32
}

/// Returns `0`.
///
/// # Original (untabled)
/// - `0x8002A200`, extent 8 bytes, ending at `bclr 20,0` at `0x8002A204`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_0_8002a200() -> u32 {
    0
}

/// Returns `0`.
///
/// # Original (untabled)
/// - `0x8002A210`, extent 8 bytes, ending at `bclr 20,0` at `0x8002A214`.
/// - observed: `li r3,0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - literal.
pub unsafe fn return_0_8002a210() -> u32 {
    0
}

/// Tail-calls `0x8002ADD0(this, byte@+0x5DB)`.
///
/// # Original (untabled)
/// - `0x8002B480`, extent 8 bytes, ending at `b 0x8002ADD0` at `0x8002B484`.
/// - observed: `lbz r4,0x5db(r3); b 0x8002ADD0`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_door_execute_state_search(this: usize) -> u32 {
    let da_en_door = DaEnDoor::at(this);
    let value = da_en_door.parent_info() as u32;
    crate::platform::call2(0x8002_ADD0, this as u32, value)
}

/// Tail-calls `0x80064D10(this, 1)`.
///
/// # Original (untabled)
/// - `0x8002B650`, extent 8 bytes, ending at `b 0x80064D10` at `0x8002B654`.
/// - observed: `li r4,1; b 0x80064D10`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_door_execute_state_dummy(this: usize) -> u32 {
    crate::platform::call2(0x8006_4D10, this as u32, 1)
}

/// Forwards to `vtable[0x2A4]` of the holder at `+0x60`.
///
/// # Original (untabled)
/// - `0x8002B660`, extent 16 bytes, ending at `bcctr 20,0` at `0x8002B66C`.
/// - observed: `lwz r12,0x60(r3); lwz r12,0x2a4(r12); mtspr ctr,r12; bcctr`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_door_initialize_state_close(this: usize) -> u32 {
    let da_en_door = DaEnDoor::at(this);
    let holder = da_en_door.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().unk_60() as usize;
    let holder_view = DaEnDoor::at(holder);
    let method = holder_view.unk_2a4() as usize;
    crate::platform::call1(method, this as u32)
}

/// Tail-calls `0x8006D090(this + 0x1EC, this, 0, 0, 0)`.
///
/// # Original (untabled)
/// - `0x80037660`, extent 24 bytes, ending at `b 0x8006D090` at `0x80037674`.
/// - observed: `mr r4,r3; li r5,0; li r6,0; li r7,0; addi r3,r3,492`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_obj_coin_block_initialize_state_coin_wait(this: usize) -> u32 {
    crate::platform::call5(
        0x8006_D090,
        (this + 0x1EC) as u32,
        this as u32,
        0,
        0,
        0,
    )
}

/// Tail-calls `0x80021740(this)`.
///
/// # Original (untabled)
/// - `0x800376E0`, extent 4 bytes, the single `b 0x80021740`.
/// - observed: an unconditional tail branch; no other instruction.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_obj_coin_block_initialize_state_block_wait(this: usize) -> u32 {
    crate::platform::call1(0x8002_1740, this as u32)
}

/// Resets the `0x77C`-flagged state record and its zero/limit fields.
///
/// # Original (untabled)
/// - `0x8003ED70`, extent 60 bytes, ending at `bclr 20,0` at `0x8003EDA8`.
/// - observed: `lfs f1,0xffff8640(r2)` (`0.0`), `lfs f0,0xffff8650(r2)`
///   (`-4.0`), `lfs f2,0xffff8680(r2)` (`-1.0`); stores `+0xE8=-1.0`,
///   `+0x77C=2`, `+0xD0/+0xD4/+0xD8/+0x168=0.0`, `+0xF8/+0x118=-4.0`,
///   `+0x898=0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all four r2 constants resolved (`0x8042B6C0/50/80`).
pub unsafe fn da_en_togezo_base_initialize_state_pipo(this: usize) {
    let obj8003ed70 = Obj8003ed70::at(this);
    obj8003ed70.set_unk_e8(-1.0);
    obj8003ed70.set_unk_77c(2);
    obj8003ed70.set_unk_d0(0.0);
    obj8003ed70.set_unk_d4(0.0);
    obj8003ed70.set_unk_d8(0.0);
    obj8003ed70.set_unk_168(0.0);
    obj8003ed70.set_unk_f8(-4.0);
    obj8003ed70.set_unk_118(-4.0);
    obj8003ed70.set_unk_898(0);
}

/// Stores `+0x11C = 0.0` and `+0x114 = -0.1875`.
///
/// # Original (untabled)
/// - `0x8003EDB0`, extent 20 bytes, ending at `bclr 20,0` at `0x8003EDC0`.
/// - observed: `lfs f1,0xffff8640(r2)` (`0.0`), `lfs f0,0xffff8684(r2)`
///   (`-0.1875`), `stfs f1,0x11c(r3); stfs f0,0x114(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both constants resolved (`0x8042B6C0`, `0x8042B704`).
pub unsafe fn da_en_togezo_base_finalize_state_pipo(this: usize) {
    let obj8003ed70 = Obj8003ed70::at(this);
    obj8003ed70.set_unk_11c(0.0);
    obj8003ed70.set_unk_114(-0.1875);
}

/// Stores `+0x884 = 0x8000` and `+0xF4 = 0.0625`.
///
/// # Original (untabled)
/// - `0x8003F530`, extent 24 bytes, ending at `bclr 20,0` at `0x8003F544`.
/// - observed: `lfs f0,0xffff8640(r2)` (`0x3D800000` = `0.0625`), `lis r4,1; addi r0,r4,-32768`
///   (`0x8000`), `stw r0,0x884(r3); stfs f0,0xf4(r3)`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - literal.
pub unsafe fn da_en_togezo_base_initialize_state_change_pipo(this: usize) {
    let obj8003ed70 = Obj8003ed70::at(this);
    obj8003ed70.set_unk_884(0x8000);
    obj8003ed70.set_unk_f4(0.0);
}

/// Initialises the `0x77C` state record from the `+0x348` band index, unless
/// the record is already in state `2`; then stores `+0x11C = 0.0`.
///
/// # Original (untabled)
/// - `0x8003F550`, extent 136 bytes, ending at `bclr 20,0` at `0x8003F5D8`.
/// - observed: `lwz r0,0x77c(r3); cmpi r0,2; bc 12,2,0x8003F5CC` (skip when
///   already `2`); else `lbz r0,0x348(r3)`, `lhax r11,r2-0x79C4,r0*2`,
///   `+0x77C=2`, `+0x102=halfword`, `+0x614=0, +0x618=0, +0x61C=0x6000,
///   +0x620=1, +0x624=-0x3000, +0x628=0x3000, +0x62C=-0x6000, +0x630=1,
///   +0x634=0x2000, +0x638=-0x2000, +0x63C=0x6000, +0x16C=6.0`; then
///   `+0x11C=0.0`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - branch sense, table base and all literals are exact.
pub unsafe fn da_en_togezo_base_finalize_state_change_pipo(this: usize) {
    let obj8003ed70 = Obj8003ed70::at(this);
    if obj8003ed70.unk_77c() != 2 {
        let index = obj8003ed70.unk_348() as usize;
        let value = Dat8042b6bc::at(0x8042_B6BC).unk_0_by_2(index);
        obj8003ed70.set_unk_77c(2);
        obj8003ed70.set_unk_102(value);
        obj8003ed70.set_unk_614(0);
        obj8003ed70.set_unk_618(0);
        obj8003ed70.set_unk_61c(0x6000);
        obj8003ed70.set_unk_620(1);
        obj8003ed70.set_unk_624(0xFFFF_D000);
        obj8003ed70.set_unk_628(0x3000);
        obj8003ed70.set_unk_62c(0xFFFF_A000);
        obj8003ed70.set_unk_630(1);
        obj8003ed70.set_unk_634(0x2000);
        obj8003ed70.set_unk_638(0xFFFF_E000);
        obj8003ed70.set_unk_63c(0x6000);
        obj8003ed70.set_unk_16c(6.0);
    }
    obj8003ed70.set_unk_11c(0.0);
}

/// Stores `+0xD0 = 0.0`, `+0xD4 = 6.0`, `+0xD8 = 0.0`, `+0x11C = 0.0`.
///
/// # Original (untabled)
/// - `0x8003F7B0`, extent 28 bytes, ending at `bclr 20,0` at `0x8003F7C8`.
/// - observed: `lfs f1,0xffff8640(r2)` (`0.0`), `lfs f0,0xffff864c(r2)`
///   (`6.0`); `stfs f1,0xd0; stfs f0,0xd4; stfs f1,0xd8; stfs f1,0x11c`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both constants resolved (`0x8042B6C0`, `0x8042B6CC`).
pub unsafe fn da_en_togezo_base_finalize_state_change_togezo(this: usize) {
    let obj8003ed70 = Obj8003ed70::at(this);
    obj8003ed70.set_unk_d0(0.0);
    obj8003ed70.set_unk_d4(6.0);
    obj8003ed70.set_unk_d8(0.0);
    obj8003ed70.set_unk_11c(0.0);
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// Immediately precedes the `batteryInfo` scene body `0x800162C0` in the image.
///
/// # Original (untabled)
/// - Address: `0x800162b0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800162bc`; data word at `0x802ffaf8` (twin `0x802ffb28`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot10_800162b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80016990`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001699c`; data word at `0x802ffafc` (twin `0x802ffb2c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot14_80016990(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800169a0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800169ac`; data word at `0x802ffb04` (twin `0x802ffb34`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot1c_800169a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800169b0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800169bc`; data word at `0x802ffb08` (twin `0x802ffb38`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot20_800169b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800169c0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800169cc`; data word at `0x802ffb0c` (twin `0x802ffb3c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot24_800169c0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800169d0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800169dc`; data word at `0x802ffb10` (twin `0x802ffb40`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot28_800169d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x800169e0`, extent `16` bytes, ending at `bcctr 20,0` at `0x800169ec`; data word at `0x802ffb14` (twin `0x802ffb44`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot2c_800169e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// Followed at `0x80017440` by the `errorInfo` close thunk `warning_error_info_draw`.
///
/// # Original (untabled)
/// - Address: `0x80017430`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001743c`; data word at `0x80300118` (twin `0x80300148`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot10_80017430(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018170`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001817c`; data word at `0x8030011c` (twin `0x8030014c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot14_80018170(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018260`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001826c`; data word at `0x80300128` (twin `0x80300158`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot20_80018260(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018270`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001827c`; data word at `0x8030012c` (twin `0x8030015c`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot24_80018270(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018280`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001828c`; data word at `0x80300130` (twin `0x80300160`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot28_80018280(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80018290`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001829c`; data word at `0x80300134` (twin `0x80300164`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot2c_80018290(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019470`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001947c`; data word at `0x80300784` (twin `0x803007b4`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot14_80019470(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1c` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019480`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001948c`; data word at `0x8030078c` (twin `0x803007bc`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1c(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot1c_80019480(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80019490`, extent `16` bytes, ending at `bcctr 20,0` at `0x8001949c`; data word at `0x80300790` (twin `0x803007c0`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` / `bcctr 20,0`; receiver becomes `this+0x18`.
///
/// # Returns
/// The callee's `r3`; only `r3` is read, the rest of the register window is forwarded untouched.
///
/// # Confidence
/// high - the four instructions are literal and the slot offset is explicit.
pub unsafe fn forward_member18_vslot20_80019490(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800194A0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x800194AC`; no `functions.tsv` row.
/// - Data word: `0x80300794` (slot `+0x14` of the table at `0x80300780`);
///   the sibling table at `0x803007B0` holds the same value at `0x803007C4`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`. `lwzu` leaves `r3 = this + 0x18`, so the callee's receiver
///   is the embedded member; the other argument registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn forward_member18_vslot24_800194a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800194B0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x800194BC`; no `functions.tsv` row.
/// - Data word: `0x80300798` (slot `+0x18` of the table at `0x80300780`);
///   the sibling table at `0x803007B0` holds the same value at `0x803007C8`.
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
pub unsafe fn forward_member18_vslot28_800194b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x800194C0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x800194CC`; no `functions.tsv` row.
/// - Data word: `0x8030079C` (slot `+0x1C` of the table at `0x80300780`);
///   the sibling table at `0x803007B0` holds the same value at `0x803007CC`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot2c_800194c0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A190`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A19C`; no `functions.tsv` row.
/// - Data word: `0x80300B54` (slot `+0x14` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B84`.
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
pub unsafe fn forward_member18_vslot14_8001a190(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A1A0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A1AC`; no `functions.tsv` row.
/// - Data word: `0x80300B5C` (slot `+0x1C` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B8C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot1c_8001a1a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A1B0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A1BC`; no `functions.tsv` row.
/// - Data word: `0x80300B60` (slot `+0x20` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B90`.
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
pub unsafe fn forward_member18_vslot20_8001a1b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A1C0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A1CC`; no `functions.tsv` row.
/// - Data word: `0x80300B64` (slot `+0x24` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B94`.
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
pub unsafe fn forward_member18_vslot24_8001a1c0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A1D0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A1DC`; no `functions.tsv` row.
/// - Data word: `0x80300B68` (slot `+0x28` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B98`.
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
pub unsafe fn forward_member18_vslot28_8001a1d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001A1E0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001A1EC`; no `functions.tsv` row.
/// - Data word: `0x80300B6C` (slot `+0x2C` of the table at `0x80300B40`);
///   the sibling table at `0x80300B70` holds the same value at `0x80300B9C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot2c_8001a1e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AE80`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AE8C`; no `functions.tsv` row.
/// - Data word: `0x80300F3C` (slot `+0x1C` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F6C`
///   (its slot `+0x0C`).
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
pub unsafe fn forward_member18_vslot14_8001ae80(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AE90`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AE9C`; no `functions.tsv` row.
/// - Data word: `0x80300F44` (slot `+0x24` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F74`
///   (its slot `+0x14`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot1c_8001ae90(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AEA0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AEAC`; no `functions.tsv` row.
/// - Data word: `0x80300F48` (slot `+0x28` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F78`
///   (its slot `+0x18`).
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
pub unsafe fn forward_member18_vslot20_8001aea0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AEB0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AEBC`; no `functions.tsv` row.
/// - Data word: `0x80300F4C` (slot `+0x2C` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F7C`
///   (its slot `+0x1C`).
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
pub unsafe fn forward_member18_vslot24_8001aeb0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AEC0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AECC`; no `functions.tsv` row.
/// - Data word: `0x80300F50` (slot `+0x30` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F80`
///   (its slot `+0x20`).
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
pub unsafe fn forward_member18_vslot28_8001aec0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001AED0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001AEDC`; no `functions.tsv` row.
/// - Data word: `0x80300F54` (slot `+0x34` of the table at `0x80300F20`);
///   the sibling table at `0x80300F60` holds the same value at `0x80300F84`
///   (its slot `+0x24`).
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot2c_8001aed0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001CC90`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001CC9C`; no `functions.tsv` row.
/// - Data word: `0x8030ED98` (slot `+0x18` of the table at `0x8030ED80`);
///   the sibling table at `0x8030EDB0` holds the same value at `0x8030EDC8`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot18_8001cc90(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001CCA0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001CCAC`; no `functions.tsv` row.
/// - Data word: `0x8030ED9C` (slot `+0x1C` of the table at `0x8030ED80`);
///   the sibling table at `0x8030EDB0` holds the same value at `0x8030EDCC`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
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
pub unsafe fn forward_member18_vslot1c_8001cca0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8001CCE0`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001CCEC`; no `functions.tsv` row.
/// - Data word: `0x8030ED90` (slot `+0x10` of the table at `0x8030ED80`);
///   the sibling table at `0x8030EDB0` holds the same value at `0x8030EDC0`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18` and the other argument
///   registers pass through. The four words after it up to `0x8001CD00` are
///   padding (`li r3,1` / `blr`, then zero words), not part of this body.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn forward_member18_vslot10_8001cce0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Returns constant `0`.
///
/// # Original (untabled)
/// - Address: `0x8001F890`, extent 8 bytes, ending at the `blr` at
///   `0x8001F894`; no `functions.tsv` row.
/// - Data word: `0x80301E78` (slot `+0x18` of the 14-slot table at
///   `0x80301E60`, whose trailing name string `Wm_en_burst_s` starts at
///   `0x80301E98`).
/// - Observed: `li r3,0` / `blr`; no other register is touched.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - the two instructions are literal.
pub unsafe fn return_0_8001f890() -> u32 {
    0
}

/// Returns constant `0`.
///
/// # Original (untabled)
/// - Address: `0x8001FE50`, extent 8 bytes, ending at the `blr` at
///   `0x8001FE54`; no `functions.tsv` row.
/// - Data word: `0x80301CE0` (slot `+0x10` of the table at `0x80301CD0`).
/// - Observed: `li r3,0` / `blr`; the two zero words at `0x8001FE58` are
///   padding before the next entry at `0x8001FE60`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - the two instructions are literal.
pub unsafe fn return_0_8001fe50() -> u32 {
    0
}

/// Reloads the fourth argument and tail-dispatches vtable entry `+0x220`.
///
/// # Original (untabled)
/// - Address: `0x8001FE60`, extent 16 bytes, ending at the `bcctr 20,0` at
///   `0x8001FE70`; no `functions.tsv` row.
/// - Data word: `0x80301CF0` (slot `+0x20` of the table at `0x80301CD0`).
/// - Observed: `lwz r12,0x60(r3)` / `lwz r4,0x4(r5)` / `lwz r12,0x220(r12)` /
///   `mtspr ctr,r12` / `bcctr 20,0`; `r3` and `r5` pass through unchanged,
///   only `r4` is replaced by the word at `[r5 + 4]`.
///
/// # Arguments
/// * `this` - object whose `+0x60` word is the vtable pointer.
/// * `_arg4` - incoming `r4`; overwritten before the branch.
/// * `source` - the caller's `r5`; `[source + 4]` becomes the callee's `r4`
///   and `source` itself stays in `r5`.
///
/// # Returns
/// The callee's `r3`.
///
/// # Confidence
/// high - five instructions, every operand literal.
pub unsafe fn forward_to_vslot220_with_source_8001fe60(this: usize, _arg4: u32, source: usize) -> u32 {
    let source_view = Obj8001fe60Source::at(source);
    let obj8001fe60 = Obj8001fe60::at(this);
    let vt = obj8001fe60.unk_60() as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::D_EN_FORWARD_TO_ACTOR_SLOT_3F4) as usize;
    crate::platform::call3(
        f,
        this as u32,
        source_view.unk_4(),
        source as u32,
    )
}

/// Returns the sdata2 single at `r2 - 0x7E18`.
///
/// # Original (untabled)
/// - Address: `0x800203A0`, extent 8 bytes, ending at the `blr` at
///   `0x800203A4`; no `functions.tsv` row.
/// - Data word: `0x80301E94` (slot `+0x34`, the last of the 14 slots of the
///   table at `0x80301E60`).
/// - Observed: `lfs f1,0xFFFF81E8(r2)` / `blr`. With the image's
///   `r2 = 0x80433080` the displacement `-0x7E18` selects `0x8042B268`,
///   whose stored word is `0x00000000`, i.e. `+0.0`.
///
/// # Returns
/// `0.0f`.
///
/// # Confidence
/// high - the displacement and the stored word are literal; the constant is
/// exactly `+0.0`.
pub unsafe fn get_global_8042b268_800203a0() -> f32 {
    crate::platform::read_f32(0x8042_B268)
}

/// This-adjustor thunk: tail-dispatches `vtable[0x28]` of the sub-object at
/// `this + 0x4` with that sub-object as the receiver.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80029580`.
/// - Address: `0x80029580`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8002958C`; the next word (`0x80029590`) is the sibling thunk, so this
///   body has no data-word site.
/// - Observed: `lwzu r12,0x4(r3)` loads the sub-object's first word (its vtable)
///   into `r12` and leaves `r3 = this + 4`; `lwz r12,0x28(r12)` is slot `+0x28`;
///   `mtspr ctr,r12` / `bcctr 20,0` tail-call it. `r4` is never read.
///
/// # Arguments
/// * `this` - outer object; only `+0x04` is read.
///
/// # Returns
/// The dispatched slot's `r3`.
///
/// # Confidence
/// high - four literal instructions, no branches or immediates to interpret.
pub unsafe fn forward_subobject04_vslot28_80029580(this: u32) -> u32 {
    // observed: the `lwzu` writeback is the receiver of the call.
    let interface = this + 4;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_MGR_GET_STATE_ID) as usize,
        interface,
    )
}

/// This-adjustor thunk: tail-dispatches `vtable[0x28]` of the sub-object at
/// `this + 0x18` with that sub-object as the receiver.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80029590`.
/// - Address: `0x80029590`, extent `0x10` bytes, ending at the `bcctr 20,0` at
///   `0x8002959C`; the next word (`0x800295A0`, `stwu r1,0xFFFFFFF0`) starts a
///   real body, so there is no padding word here.
/// - Observed: identical in shape to [`forward_subobject04_vslot28_80029580`] with the adjustor `0x18`
///   instead of `0x04`; the same `+0x28` slot.
///
/// # Arguments
/// * `this` - outer object; only `+0x18` is read.
///
/// # Returns
/// The dispatched slot's `r3`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn forward_subobject18_vslot28_80029590(this: u32) -> u32 {
    let interface = this + 0x18;
    let vtable = crate::platform::read_u32(interface as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize,
        interface,
    )
}

/// Clears the single word at `this + 0x5D0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B500`.
/// - Address: `0x8002B500`, extent `0xC` bytes, ending at the `bclr 20,0` at
///   `0x8002B508`; the data-word site is `0x8002B50C` (one zero word) and the
///   next entry starts at `0x8002B510`.
/// - Observed: `li r0,0` then `stw r0,0x5d0(r3)`; nothing is returned, `r4` is
///   untouched.
///
/// # Arguments
/// * `this` - object whose `+0x5D0` counter/handle word is reset.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the literal store and zero immediate are unambiguous.
pub unsafe fn da_en_door_finalize_state_open(this: u32) {
    let da_en_door = DaEnDoor::at(this as usize);
    da_en_door.set_unk_5d0(0);
}

/// Clears `+0x5CC` and `+0x5D4`, then tail-calls `vtable[0x2B0]` with `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8002B740`.
/// - Address: `0x8002B740`, extent `0x1C` bytes, ending at the `bcctr 20,0` at
///   `0x8002B758`; the data-word site is `0x8002B75C` (one zero word) followed
///   by the bare `blr` leaf at `0x8002B760`.
/// - Observed: two `li r0,0` / `stw` pairs (`0x5CC`, `0x5D4`), then
///   `lwz r12,0x60(r3)` / `lwz r12,0x2b0(r12)` / `mtspr ctr` / `bcctr 20,0`.
///   `r3` is not rewritten, so the slot receives `this`; the slot's `r3`
///   survives as the result.
///
/// # Arguments
/// * `this` - object carrying the vtable pointer at `+0x60`.
///
/// # Returns
/// The slot's `r3`.
///
/// # Side effects
/// Two stores and one indirect tail call.
///
/// # Confidence
/// high - stores, slot offsets and the tail dispatch are all literal.
pub unsafe fn da_en_door_initialize_state_wait(this: u32) -> u32 {
    let da_en_door = DaEnDoor::at(this as usize);
    da_en_door.set_unk_5cc(0);
    da_en_door.set_unk_5d4(0);
    let vtable = da_en_door.as_d_en().as_d_actor_multi_state().as_d_actor().as_d_base_actor().as_d_base().unk_60();
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + 0x2B0) as usize,
        this,
    )
}

/// Stores one sdata2 float into the three words at `+0x75C`, `+0x760` and
/// `+0x764`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80034120`.
/// - Address: `0x80034120`, extent `0x14` bytes, ending at the `bclr 20,0` at
///   `0x80034130`; the data-word site is `0x80034134..0x8003413C` (three zero
///   words) and the next entry starts at `0x80034140`.
/// - Observed: `lfs f0,r2-0x7B74` with `r2 = 0x80433080` reads `0x8042B50C`,
///   whose image word is `0x00000000` (`0.0f`); it is stored three times with
///   `stfs`. `r4` is untouched and nothing is returned.
///
/// # Arguments
/// * `this` - object whose `+0x75C..+0x768` float triple is zeroed.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the constant's image word is read at `0x8042B50C`; the three stores
/// and the base register are literal.
pub unsafe fn zero_three_floats_80034120(this: u32) {
    let obj80034120 = Obj80034120::at(this as usize);
    // sdata2 `0x8042B50C` = `0.0f` (`lfs f0,r2-0x7B74`, r2 = 0x80433080).
    const ZERO: f32 = 0.0;
    obj80034120.set_unk_75c(ZERO);
    obj80034120.set_unk_760(ZERO);
    obj80034120.set_unk_764(ZERO);
}

/// Tail-dispatches `vtable[0x1C]` of the sub-object held at `this + 0x7C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80034700`.
/// - Address: `0x80034700`, extent `0x14` bytes, ending at the `bcctr 20,0` at
///   `0x80034710`; the data-word site is `0x80034714..0x8003471C` (three zero
///   words) and the next entry starts at `0x80034720`.
/// - Observed: `lwz r3,0x7c(r3)` replaces the receiver with the sub-object,
///   `lwz r12,0x0(r3)` fetches its vtable word and `lwz r12,0x1c(r12)` the slot;
///   `r4` is never read.
///
/// # Arguments
/// * `this` - outer object; only `+0x7C` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - three literal loads and the `bcctr`.
pub unsafe fn forward_member7c_vslot1c_80034700(this: u32) -> u32 {
    let obj80034700 = Obj80034700::at(this as usize);
    let object = obj80034700.unk_7c();
    let vtable = crate::platform::read_u32(object as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_MGR_REFRESH_STATE) as usize,
        object,
    )
}

/// Tail-dispatches `vtable[0x0C]` of the sub-object held at `this + 0x7C`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003A220`.
/// - Address: `0x8003A220`, extent `0x14` bytes, ending at the `bcctr 20,0` at
///   `0x8003A230`; the data-word site is `0x8003A234..0x8003A23C` (three zero
///   words) and the next entry starts at `0x8003A240`.
/// - Observed: the same three-load shape as [`forward_member7c_vslot1c_80034700`] with slot `+0x0C`.
///
/// # Arguments
/// * `this` - outer object; only `+0x7C` is read.
///
/// # Returns
/// The slot's `r3`.
///
/// # Confidence
/// high - three literal loads and the `bcctr`.
pub unsafe fn forward_member7c_vslot0c_8003a220(this: u32) -> u32 {
    let obj80034700 = Obj80034700::at(this as usize);
    let object = obj80034700.unk_7c();
    let vtable = crate::platform::read_u32(object as usize);
    crate::platform::call1(
        crate::platform::read_u32(vtable as usize + crate::game::vslot::S_STATE_MGR_INITIALIZE_STATE) as usize,
        object,
    )
}

/// Writes zero through `out` and reports `0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8003C000`.
/// - Address: `0x8003C000`, extent `0x10` bytes, ending at the `bclr 20,0` at
///   `0x8003C00C`; the next word (`0x8003C010`, `stwu`) starts a real body, so
///   there is no data-word site.
/// - Observed: `li r0,0` / `stw r0,0x0(r4)` / `li r3,0` / `bclr`. `r3` is
///   written but never read, so it is only the result.
///
/// # Arguments
/// * `_this` - incoming `r3`, never read.
/// * `out` - first word of the `r4` block; receives `0`.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - four literal instructions.
pub unsafe fn clear_word_8003c000(_this: u32, out: u32) -> u32 {
    crate::platform::write_u32(out as usize, 0);
    0
}
