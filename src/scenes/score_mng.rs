//! `dScoreMng_c`: 2 functions.
//!
//! Moved from `src/game/scene.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{SoundTableCueData, SoundTableSmallData};
use crate::game::scene::*;
use crate::game::layouts::{UirScoreMngObject};


// ===========================================================================
// Scene sound dispatch (`0x800E2220`, `0x800E2340`).
//
// The two routines below turn a scene/sound id into a cue: both resolve the id
// through `0x8005FB90`, fall back to id `0` when the object rejects it, and then
// pass a table entry to the sequencer (`0x800B3540`) plus a secondary sound
// command.  They are the "scene lifecycle ends -> play sound" hooks.
// ===========================================================================

/// Starts a scene sound cue with a caller-supplied receiver and id.
///
/// In plain English: unless the id is `-1`, look it up; if the object exists
/// and its vtable slot `+0xE0` rejects it, use id `0` instead.  Then call the
/// sequencer with the table entry for `index`, and finally either the
/// per-index small command (`index < 5`) or the generic cue command.
///
/// # Original
/// - Ghidra: `FUN_800e2220` at `0x800E2220` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800e2220_FUN_800e2220.c`
/// - Sibling: `0x800E22F0` wraps this routine with a position vector.
///
/// # Arguments
/// * `_unused` - first argument; **not read** by the body.
/// * `receiver` - object passed to `0x800B3540` in `r3`.
/// * `index` - table index (`< 5` selects the small command path).
/// * `cue` - sound/scene id, `-1` means "no cue".
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005FB90`, one vtable slot, `0x800B3540`, and
/// `0x80060690`/`0x80060460`; reads the two `0x802F2F..` tables.
///
/// # Safety
/// `receiver` must be acceptable to `0x800B3540`; `index` must be in range for
/// the tables (the original does not check).
///
/// # Confidence
/// medium - all branches are visible; the vtable call is printed with no
/// argument, so its receiver is `// unknown:`.
pub unsafe fn scene_play_sound(_unused: u32, receiver: u32, index: u32, cue: i32) {
    if cue == -1 {
        return;
    }

    let mut resolved = cue;
    let object = platform::call1(0x8005_FB90, cue as u32) as usize;
    let object_fields = UirScoreMngObject::at(object);
    if object != 0 {
        // `(**(code **)(*(int *)(object + 0x60) + 0xE0))()`: Ghidra shows no
        // args, but `r3` is still the object at 0x800E2260.
        let vtable = object_fields.unk_60() as usize;
        let slot = platform::read_u32(vtable + 0xE0) as usize;
        if platform::call1(slot, object as u32) != 0 {
            resolved = 0;
        }
    }

    // 0x800E2288: table entry for this index; third argument is the id.
    let entry = SoundTableCueData::at(SOUND_TABLE_CUE).unk_0(index as usize);
    platform::call4(0x800B_3540, receiver, entry, resolved as u32, 0);

    if index < 5 {
        let small = SoundTableSmallData::at(SOUND_TABLE_SMALL).unk_0(index as usize);
        platform::call2(0x8006_0690, small, resolved as u32);
    } else {
        platform::call3(0x8006_0460, resolved as u32, 1, 1);
    }
}

/// Starts a scene sound cue by table index only.
///
/// In plain English: id `8` takes the special path (`0x800B35B0` plus a
/// constant cue `1`); every other id resolves the object, reverb entry and cue
/// entry from the two `0x802F2F..` tables and passes them to the sequencer.
///
/// # Original
/// - Ghidra: `FUN_800e2340` at `0x800E2340` (128 bytes)
/// - Extent: `0x800E2340..0x800E23C0` (128 bytes), closing `blr` at `0x800E23BC`.
/// - Evidence: `work/ghidra/main-gb/export/800e2340_FUN_800e2340.c`
///
/// # Arguments
/// * `_unused` - first argument; **not read** by the body.
/// * `receiver` - object passed to `0x800B3540` in `r3`.
/// * `index` - table index; `8` is the special case.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B35B0`, `0x80060590`, `0x80060690` and `0x800B3540`.
///
/// # Safety
/// `receiver` must be acceptable to `0x800B3540`; `index` must index both
/// tables.
///
/// # Confidence
/// high - every branch, table base and constant is visible; table value
/// meanings are `// unknown:`.
pub unsafe fn scene_play_sound_index(_unused: u32, receiver: u32, index: i32) {
    if index == 8 {
        platform::call1(0x800B_35B0, receiver);
        platform::call1(0x8006_0590, 1);
        return;
    }

    let offset = index as u32 as usize * 4;
    let small = platform::read_u32(SOUND_TABLE_CUE_B + offset);
    // Observed: the small command runs first and passes -1 as its second word.
    platform::call2(0x8006_0690, small, 0xFFFF_FFFF);
    let reverb = platform::read_u32(SOUND_TABLE_REVERB + offset);
    platform::call4(0x800B_3540, receiver, reverb, 0xFFFF_FFFF, 0);
}
