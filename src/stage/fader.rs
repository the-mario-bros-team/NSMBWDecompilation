//! `dFader_c`: 6 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{SFaderLayoutS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B0A20
// ---------------------------------------------------------------------------

/// Publishes the transition value to the scene object and runs vtable slot
/// `+0x14`.
///
/// The mode word's `0x0400_0000` bit forces the published value to `1` instead
/// of the caller's value.
///
/// # Original
/// - Ghidra: `FUN_800b0a20` at `0x800B0A20` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0a20_FUN_800b0a20.c`
/// - observed: `FUN_8016dce0(*(r13 - 0x5240), param_1);` then
///   `(**(code **)(**(int **)(r13 - 0x5240) + 0x14))();`, with the mode test
///   choosing `1`.
///
/// # Arguments
/// - `value`: transition value published to the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes into the scene object through `0x8016DCE0` and calls its `+0x14`
/// method.
///
/// # Safety
/// `r13-0x5240` must hold a live object with the slot installed.
///
/// # Confidence
/// medium - the guard, the store call and the slot are literal; the vcall
/// receiver is restored from the vtable owner.
pub unsafe fn d_fader_start_fade_in(value: u32) {
    let scene = read_u32(W50_G_SCENE);
    if read_u32(W50_G_MODE_FLAGS) & 0x0400_0000 == 0 {
        platform::call2(0x8016_DCE0, scene, value);
    } else {
        platform::call2(0x8016_DCE0, scene, 1);
    }
    let vtable = SVtableObjectS::at(scene as usize).vtable() as usize;
    platform::call1(read_u32(vtable + crate::game::vslot::M_FADER_BASE_FADE_IN) as usize, scene);
}

// ---------------------------------------------------------------------------
// 0x800B0A90
// ---------------------------------------------------------------------------

/// Sibling of [`d_fader_start_fade_in`] that runs vtable slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_800b0a90` at `0x800B0A90` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0a90_FUN_800b0a90.c`
/// - observed: the same mode test and `0x8016dce0` pair, then
///   `(**(code **)(**(int **)(r13 - 0x5240) + 0x18))();`.
///
/// # Arguments
/// - `value`: transition value published to the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes into the scene object and calls its `+0x18` method.
///
/// # Safety
/// Same contract as [`d_fader_start_fade_in`].
///
/// # Confidence
/// medium - only the vtable slot differs from the literal sibling.
pub unsafe fn d_fader_start_fade_out(value: u32) -> u32 {
    let scene = read_u32(W50_G_SCENE);
    if read_u32(W50_G_MODE_FLAGS) & 0x0400_0000 == 0 {
        platform::call2(0x8016_DCE0, scene, value);
    } else {
        platform::call2(0x8016_DCE0, scene, 1);
    }
    let vtable = SVtableObjectS::at(scene as usize).vtable() as usize;
    platform::call1(read_u32(vtable + crate::game::vslot::M_FADER_BASE_FADE_OUT) as usize, scene)
}

// ---------------------------------------------------------------------------
// 0x800B0B00
// ---------------------------------------------------------------------------

/// Runs vtable slot `+0x1C` on the current scene object.
///
/// Ghidra could not recover the jump table behind this slot and modelled the
/// indirect branch as a call; the translation keeps the dispatch through the
/// slot word.
///
/// # Original
/// - Ghidra: `FUN_800b0b00` at `0x800B0B00` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0b00_FUN_800b0b00.c`
/// - observed: `(**(code **)(**(int **)(unaff_r13 + -0x5240) + 0x1c))();`
///   preceded by the "could not recover jumptable" warning.
///
/// # Arguments
/// None; the receiver is `r13-0x5240`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the slot does.
///
/// # Safety
/// The scene object must have a callable `+0x1C` slot.
///
/// # Confidence
/// low - only the slot load and the indirect call are certain; the callee body
/// is a jump table Ghidra could not recover.
pub unsafe fn d_fader_calc() {
    let scene = read_u32(W50_G_SCENE);
    let vtable = SVtableObjectS::at(scene as usize).vtable() as usize;
    platform::call1(read_u32(vtable + crate::game::vslot::M_FADER_BASE_CALC) as usize, scene);
}

// ---------------------------------------------------------------------------
// 0x800B0B20
// ---------------------------------------------------------------------------

/// Draws the fader and then the list of 2D pictures (`dFader_c::draw`).
///
/// `0x8016DAA0` is `mFader_c::draw`; `0x80163280` is `m2d::draw`, which draws
/// every listed picture and empties the list.
///
/// # Original
/// - Ghidra: `FUN_800b0b20` at `0x800B0B20` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0b20_FUN_800b0b20.c`
/// - observed: `FUN_8016daa0();` then `thunk_FUN_80163280();`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The two callees' effects.
///
/// # Safety
/// Both addresses must be callable with no arguments.
///
/// # Confidence
/// high - the two zero-argument calls are literal.
pub unsafe fn d_fader_draw() {
    platform::call0(0x8016_DAA0);
    platform::call0(0x8016_3280);
}

// ---------------------------------------------------------------------------
// 0x800B0B50
// ---------------------------------------------------------------------------

/// Allocates the six archive handles of a scene transition.
///
/// Each missing handle is created by `0x802B9240(resource_id, archive, 4)` and
/// then wrapped by its own loader with a four-byte colour block (`00 00 00 FF`).
/// The five resource ids are `0x1BC` four times and `0x1C4` once; the last pair
/// is a `0x18` handle with an `80 80` size block and a `0x58` handle with the
/// same colour block, finished by `0x800EDF70`.
///
/// # Original
/// - Ghidra: `FUN_800b0b50` at `0x800B0B50` (604 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0b50_FUN_800b0b50.c`
/// - observed: the six `if (*(int *)(r13 + -0x57xx) == 0)` blocks,
///   `iVar4 = DAT_80377c48; if (param_1 != 0) iVar4 = param_1;` and the final
///   `FUN_800edf70(); uVar3 = 1;`.
///
/// # Arguments
/// - `archive`: archive handle, or `0` to use `DAT_80377C48`.
///
/// # Returns
/// `1` when every handle now exists, `0` on the first failed load.
///
/// # Side effects
/// Writes the six `r13-0x576x` handle words and creates six resources.
///
/// # Safety
/// The archive handle must be a live archive; each loader must accept the
/// handle and a four-byte block.
///
/// # Confidence
/// high - every guard, id, block value and store address is literal.
pub unsafe fn d_fader_create_fader(archive: usize) -> u32 {
    let source = if archive != 0 {
        archive
    } else {
        read_u32(W50_ARCHIVE_DEFAULT) as usize
    };
    if read_u32(W50_G_HANDLE_0) == 0 {
        let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
        colour[3] = 0xFF;
        let mut handle = 0u32;
        let raw = platform::call3(0x802B_9240, 0x1BC, source as u32, 4);
        if raw != 0 {
            handle = platform::call3(
                0x8001_C170,
                raw,
                colour.as_mut_ptr() as u32,
                0,
            );
        }
        write_u32(W50_G_HANDLE_0, handle);
        if handle == 0 {
            return 0;
        }
    }
    if read_u32(W50_G_HANDLE_1) == 0 {
        let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
        colour[3] = 0xFF;
        let mut handle = 0u32;
        let raw = platform::call3(0x802B_9240, 0x1BC, source as u32, 4);
        if raw != 0 {
            handle = platform::call3(
                0x8001_BB90,
                raw,
                colour.as_mut_ptr() as u32,
                0,
            );
        }
        write_u32(W50_G_HANDLE_1, handle);
        if handle == 0 {
            return 0;
        }
    }
    if read_u32(W50_G_HANDLE_2) == 0 {
        let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
        colour[3] = 0xFF;
        let mut handle = 0u32;
        let raw = platform::call3(0x802B_9240, 0x1BC, source as u32, 4);
        if raw != 0 {
            handle = platform::call3(
                0x8001_C690,
                raw,
                colour.as_mut_ptr() as u32,
                0,
            );
        }
        write_u32(W50_G_HANDLE_2, handle);
        if handle == 0 {
            return 0;
        }
    }
    if read_u32(W50_G_HANDLE_3) == 0 {
        let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
        colour[3] = 0xFF;
        let mut handle = 0u32;
        let raw = platform::call3(0x802B_9240, 0x1C4, source as u32, 4);
        if raw != 0 {
            handle = platform::call3(
                0x8001_B3A0,
                raw,
                colour.as_mut_ptr() as u32,
                0,
            );
        }
        write_u32(W50_G_HANDLE_3, handle);
        if handle == 0 {
            return 0;
        }
    }
    let mut handle4 = 0u32;
    let raw4 = platform::call3(0x802B_9240, 0x18, source as u32, 4);
    if raw4 != 0 {
        let mut sizes = crate::platform::GuestLocal::new( [0x80u32;
 2]);
        handle4 = platform::call3(
            0x8016_AB90,
            raw4,
            sizes.as_mut_ptr() as u32,
            0,
        );
    }
    write_u32(W50_G_HANDLE_4, handle4);
    if handle4 == 0 {
        return 0;
    }
    let mut colour = crate::platform::GuestLocal::new( [0u8;
 4]);
    colour[3] = 0xFF;
    let mut handle5 = 0u32;
    let raw5 = platform::call3(0x802B_9240, 0x58, source as u32, 4);
    if raw5 != 0 {
        handle5 = platform::call3(
            0x800E_DF20,
            raw5,
            colour.as_mut_ptr() as u32,
            0,
        );
    }
    write_u32(W50_G_HANDLE_5, handle5);
    if handle5 == 0 {
        return 0;
    }
    // observed: r3 is still 0x800EDF20's result (the handle just stored).
    platform::call1(0x800E_DF70, handle5);
    1
}

// ---------------------------------------------------------------------------
// 0x800B0DB0
// ---------------------------------------------------------------------------

/// Reports whether the transition state `state` has finished loading.
///
/// With the forced bit set, the answer is the readiness of the `0x18` handle.
/// Otherwise `0`, `2`, `3`, `4` and `1` each poll one handle; state `5` sets the
/// layout byte `+0x1C1` and falls through to the state-`1` poll. Any other
/// state reports `0`.
///
/// # Original
/// - Ghidra: `FUN_800b0db0` at `0x800B0DB0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0db0_FUN_800b0db0.c`
/// - observed: the `& 0x4000000` test, the `param_1 == 0/5/1/2/3/4` chain, the
///   `*(undefined1 *)(*(int *)(r13 + -0x5a50) + 0x1c1) = 1;` store and the five
///   `FUN_8016dae0` polls.
///
/// # Arguments
/// - `state`: transition state selector.
///
/// # Returns
/// `1` when the selected handle reports ready, else `0`.
///
/// # Side effects
/// State `5` writes the layout byte `+0x1C1`.
///
/// # Safety
/// The selected `r13` word must be null or a valid handle for `0x8016DAE0`.
///
/// # Confidence
/// high - the branch tree, the byte store and the five handles are literal.
pub unsafe fn d_fader_set_fader(state: i32) -> u32 {
    if read_u32(W50_G_MODE_FLAGS) & 0x0400_0000 != 0 {
        return platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_4));
    }
    if state == 0 {
        if platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_4)) != 0 {
            return 1;
        }
    } else {
        if state == 5 {
            let layout = read_u32(W50_G_LAYOUT) as usize;
            SFaderLayoutS::at(layout as usize).set_unk_1c1(1);
        } else if state != 1 {
            if state == 2 {
                return u32::from(platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_0)) != 0);
            }
            if state == 3 {
                return u32::from(platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_1)) != 0);
            }
            if state != 4 {
                return 0;
            }
            return u32::from(platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_2)) != 0);
        }
        if platform::call1(0x8016_DAE0, read_u32(W50_G_HANDLE_3)) != 0 {
            return 1;
        }
    }
    0
}
