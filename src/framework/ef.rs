//! `mEf`: 4 functions.
//!
//! Moved from `src/game/stage.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::stage::*;
    use crate::game::layouts::LevelEffect;


// ---------------------------------------------------------------------------
// 0x80094DE0
// ---------------------------------------------------------------------------

/// Destroys one stage-effect entry and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80094de0` at `0x80094DE0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80094de0_FUN_80094de0.c`
/// - observed: `if (entry != 0) { 0x802D7B20(entry,0); if (0 < size)
///   0x802B9280(entry); } return entry;`
///
/// # Arguments
/// - `entry`: effect entry.
/// - `size`: positive means "free".
///
/// # Returns
/// The same `entry` pointer.
///
/// # Safety
/// `entry` must be null or a live effect entry.
///
/// # Confidence
/// high - two guarded calls.
pub unsafe fn stage_effect_entry_destroy(entry: usize, size: i32) -> usize {
    if entry != 0 {
        platform::call2(0x802D_7B20, entry as u32, 0);
        if size > 0 {
            platform::call1(0x802B_9280, entry as u32);
        }
    }
    entry
}

// ---------------------------------------------------------------------------
// 0x800A8AB0
// ---------------------------------------------------------------------------

/// Constructor: build the shared sub-object, install the vtable and clear the
/// tail fields.
///
/// The base constructor `0x802D7AA0` is called with `this` still in `r3` (the
/// prologue only copies `r3` into `r31`), then the vtable `0x80329958` is
/// stored at `+0x00` and six trailing fields are zeroed: two words at
/// `+0x114`/`+0x118`, two bytes at `+0x11C`/`+0x11D` and two words at
/// `+0x120`/`+0x124`. `r3` is reloaded from `r31` before the stores, so the
/// constructor returns `this` in `r3` as the C++ ABI expects.
///
/// # Original
/// - Ghidra: `FUN_800a8ab0` at `0x800A8AB0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a8ab0_FUN_800a8ab0.c`
/// - observed: `FUN_802d7aa0();`, `*param_1 = &DAT_80329958;`,
///   `param_1[0x45] = 0;`, `param_1[0x46] = 0;`,
///   `*(undefined1 *)(param_1 + 0x47) = 0;`,
///   `*(undefined1 *)((int)param_1 + 0x11d) = 0;`,
///   `param_1[0x48] = 0;`, `param_1[0x49] = 0;` and `return param_1;`.
/// - extent: `stwu r1,-0x10` at `0x800A8AB0` through `bclr 20,0` at
///   `0x800A8B04` = 88 bytes, exactly the `functions.tsv` size.
/// - correction: the export prints the two byte stores through an `int`
///   pointer (`param_1 + 0x47`), but the raw words are `stb r0,0x11c(r31)`
///   (`0x981F011C`) and `stb r0,0x11d(r31)` (`0x981F011D`), i.e. single bytes.
///
/// # Arguments
/// - `this`: object to construct (at least `0x128` bytes).
///
/// # Returns
/// `this`.
///
/// # Side effects
/// One base-constructor call and seven field writes.
///
/// # Safety
/// `this` must point at writable storage of the full object size, since
/// `0x802D7AA0` writes the base sub-object before the vtable store.
///
/// # Confidence
/// high - the call, the vtable address and all six clear offsets are literal.
pub unsafe fn m_ef_level_effect_construct(this: usize) -> usize {
    platform::call1(W29_SUBOBJECT_CTOR, this as u32);
    let effect = LevelEffect::at(this);
    LevelEffect::at(this).set_unk_0_by_1(LevelEffect::OFFSET_VPTR, W88_VT_80329958 as u32);
    effect.set_unk_114(0);
    effect.set_unk_118(0);
    effect.set_unk_11c(0);
    effect.set_unk_11d(0);
    effect.set_unk_120(0);
    effect.set_unk_124(0);
    this
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::{RecMEfLevelEffectDestroyThis, RecMEfLevelOneEffectDestroyThis};
    use crate::ui::hud::*;
    use crate::game::layouts::LevelEffect;


/// Deleting destructor that installs the `0x80329958` vtable.
///
/// The body writes the base vtable, unlinks the object through `0x8016D4B0`,
/// then releases the base sub-object through `0x802D7B20(this, 0)` and, for a
/// positive `mode`, frees the storage through `0x802B9280(this)`. The redundant
/// null test at `0x80025F94` is emitted by the compiler even though the first
/// guard already proves `this` non-null; it is reproduced to keep the shape
/// identical to the original.
///
/// # Original
/// - Ghidra: `FUN_80025f60` at `0x80025F60` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80025f60_FUN_80025f60.c`
/// - Twin: `0x80032A30` (`work/ghidra/main-gb/export/80032a30_FUN_80032a30.c`)
///   by the same instructions, but not translated yet.
///
/// # Arguments
/// - `this`: object to destroy; may be null, in which case nothing happens.
/// - `mode`: `> 0` also frees the storage (signed comparison).
///
/// # Returns
/// `this`, unchanged - the original leaves the receiver in `r3`.
///
/// # Side effects
/// One vtable store, one list unlink and up to two release calls.
///
/// # Safety
/// A non-null `this` must be a live object whose first word is writable and
/// that `0x8016D4B0`/`0x802D7B20` accept.
///
/// # Confidence
/// high - the vtable word, both calls, the free guard and the return value are
/// literal; the class itself is unidentified (`// unknown:` which class owns
/// `0x80329958`).
pub unsafe fn m_ef_level_effect_destroy(this: usize, mode: i32) -> usize {
    if this != 0 {
        RecMEfLevelEffectDestroyThis::at(this).set_unk_0_by_1(LevelEffect::OFFSET_VPTR, p32(DAT_80329958));
        platform::call1(FN_8016D4B0, p32(this));
        if this != 0 {
            platform::call2(FN_802D7B20, p32(this), 0);
        }
        if mode > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Deleting destructor that installs the `0x80329958` vtable.
///
/// Byte-identical to [`m_ef_level_effect_destroy`]: write the base vtable, unlink through
/// `0x8016D4B0`, release the base sub-object through `0x802D7B20(this, 0)`
/// and, for a positive `mode`, free through `0x802B9280(this)`. The redundant
/// null test at `0x80032A68` is compiler-emitted even though the outer guard
/// already proves `this` non-null; it is reproduced for shape fidelity.
///
/// # Original
/// - Ghidra: `FUN_80032a30` at `0x80032A30` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80032a30_FUN_80032a30.c`
/// - observed: the terminal `blr` is at `0x80032AA4`, so the real extent is
///   `0x78` = 120 bytes, exactly the manifest size. The eight extra bytes
///   against the 116-byte twin come from the duplicated `beq` at `0x80032A54`
///   (target `0x80032A7C`), which re-tests the *same* `cr0` set by
///   `cmpi cr0,3,r3,0` at `0x80032A38` and is therefore unreachable - it is
///   the only part of the body Rust cannot express, and it has no effect.
/// - Twin: `0x80025F60` (`work/ghidra/main-gb/export/80025f60_FUN_80025f60.c`);
///   the twin lacks the duplicated branch, hence 116 bytes.
///
/// # Arguments
/// - `this`: object to destroy; may be null, in which case nothing happens.
/// - `mode`: `> 0` also frees the storage (signed comparison).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One vtable store, one list unlink and up to two release calls.
///
/// # Safety
/// A non-null `this` must be a live object whose first word is writable and
/// that `0x8016D4B0`/`0x802D7B20` accept.
///
/// # Confidence
/// high - same instruction sequence as the translated [`m_ef_level_effect_destroy`]; the
/// vtable word, both calls, the free guard and the return value are literal.
/// `// unknown:` which class owns `0x80329958`.
pub unsafe fn m_ef_level_one_effect_destroy(this: usize, mode: i32) -> usize {
    if this != 0 {
        RecMEfLevelOneEffectDestroyThis::at(this).set_unk_0_by_1(LevelEffect::OFFSET_VPTR, p32(DAT_80329958));
        platform::call1(FN_8016D4B0, p32(this));
        if this != 0 {
            platform::call2(FN_802D7B20, p32(this), 0);
        }
        if mode > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}
}

