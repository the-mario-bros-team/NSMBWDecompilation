//! `daLiftScalesStep_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806db0b0Pointer};
use crate::game::bases::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaLiftScalesStep, FBase};
use crate::game::layouts::{DaLiftScalesStepActor, DaLiftScalesStepRider};
use crate::game::layouts::{DaLiftScalesStepNode};


/// Constructs the actor whose class vtable is `0x807FBA7C`.
///
/// Builds two interface groups (`+0x58C` and `+0x5C8`) and a
/// `0x80069020`/`0x800DB130` pair of helper objects.
///
/// # Original
/// `FUN_806DB0E0`, `0x806DB0E0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806db0e0_FUN_806db0e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064110`, `0x80069020`, `0x802DC9A0`, `0x800DB130` and
/// `0x8015FC90` twice; writes `+0x60`, `+0x394..+0x3B4`, `+0x4F0`,
/// `+0x58C..+0x5E0`.
///
/// # Safety
/// `actor` must point to a whole writable object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn da_lift_scales_step_c(actor: usize) {
    // observed: 0x802DCD68 supplies `this`; omitted.
    abi_call1!(0x8006_4110, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807F_BA7C));
    abi_call1!(0x8006_9020, actor + 0x394);
    DaLiftScalesStep::at(actor).set_unk_3b0(0);
    // unknown: 0x802DC9A0 builds a callback table (stride 0x40, 3 entries).
    abi_call5!(
        0x802D_C9A0,
        actor + 0x3B4,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        3
    );
    abi_call1!(0x800D_B130, actor + 0x4F0);

    DaLiftScalesStep::at(actor).set_hold_interface(crate::platform::rel(0x807F_BB80));
    DaLiftScalesStep::at(actor).set_unk_590(crate::platform::rel(0x807D_1018));
    DaLiftScalesStep::at(actor).set_unk_594(crate::platform::rel(0x807F_BBB0));
    DaLiftScalesStep::at(actor).set_unk_598(crate::platform::rel(0x807F_BBC8));
    DaLiftScalesStep::at(actor).set_unk_59c(actor as u32);
    DaLiftScalesStep::at(actor).set_unk_5a0(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x5A4,
        actor + DaLiftScalesStep::OFFSET_UNK_590,
        actor + DaLiftScalesStep::OFFSET_UNK_594,
        0x8037_7A04
    );

    DaLiftScalesStep::at(actor).set_disp_interface(crate::platform::rel(0x807F_BB80));
    DaLiftScalesStep::at(actor).set_hold_interface(crate::platform::rel(0x807F_BB50));
    DaLiftScalesStep::at(actor).set_unk_5cc(crate::platform::rel(0x807D_1018));
    DaLiftScalesStep::at(actor).set_unk_5d0(crate::platform::rel(0x807F_BBB0));
    DaLiftScalesStep::at(actor).set_unk_5d4(crate::platform::rel(0x807F_BBC8));
    DaLiftScalesStep::at(actor).set_unk_5d8(actor as u32);
    DaLiftScalesStep::at(actor).set_unk_5dc(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x5E0,
        actor + DaLiftScalesStep::OFFSET_UNK_5CC,
        actor + DaLiftScalesStep::OFFSET_UNK_5D0,
        0x8037_7A04
    );
    DaLiftScalesStep::at(actor).set_disp_interface(crate::platform::rel(0x807F_BB50));
    // observed: 0x802DCDB4 is a compiler save/restore thunk; omitted.
}

/// Recounts the riders on the second copy and resizes the board.
///
/// # Original
/// - Ghidra: `FUN_806db6e0` at `0x806DB6E0` (752 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db6e0_FUN_806db6e0.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r30,r3` right after it is the actor, and the epilogue `bl` was
///   passed `this` even though `r3` holds the `256` frame constant there.
///
/// # Arguments
/// - `this`: the ridden-board actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the per-player flags at `+0x584..+0x587`, the rider counter `+0x56C`
/// and the span `+0x57C`, then walks the `+0x500` child list: every player adds
/// one to the counter, plus one for kind `2` with a `0x1520` rider and one when
/// the virtual `+0x3C8` test succeeds. Each player's flag becomes `1` (plain
/// rider) or `2` (carrying an `0x1C`/`0x1F` item). Finally the
/// `+0x55C`/`+0x560`/`+0x564`/`+0x568` history is compared with the flags and
/// the two animation frames `+0x4C8`/`+0x4DC` are stepped by `0x100`/`0x80` or
/// `0x80`/`0x40`.
///
/// # Safety
/// The actor helper and the child list must be valid.
///
/// # Confidence
/// medium - every offset, count and frame step is literal; the state selector
/// folds Ghidra's `~(value - 1 | 1 - value) >> 31` into `value == 1`, and the
/// `0x1520` rider word is `// inferred:` as a carried object.
pub unsafe fn recount_lift_scales_step_riders_806db6e0(this: usize) {
    // observed: the C keeps fourteen words here, but only the first four can be
    // written because the index is a player slot byte.
    let mut flags = [0u32; 14];
    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_588(0);
    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(0);
    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_57c(platform::read_f32(crate::platform::rel(0x807C_B8E8)));
    clear_lift_scales_step_presence_806db9d0(this);

    let mut node = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_500() as usize;
    while node != 0 {
        let rider = DaLiftScalesStepNode::at(node).unk_4() as usize;
        let kind = DActor::at(rider).kind();
        if kind == 1 || kind == 2 {
            let pointer = actor_method0(rider, 0x6C) as usize;
            // observed: `*pcVar4` is a signed char, so `-1` becomes
            // `0xFFFFFFFF` in the C.
            let index = ActUnk806db0b0Pointer::at(pointer).unk_0() as i8;
            if index == -1 {
                let count = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_56c() + 1;
                crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(count);
            } else {
                let base = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_56c();
                crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(base + 1);
                if kind == 2 {
                    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(base + 2);
                    if abi_call1!(0x8016_2D00, DaLiftScalesStepRider::at(rider).unk_1520()) != 0 {
                        let count = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_56c() + 1;
                        crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(count);
                    }
                } else if actor_method0(rider, 0x3C8) != 0 {
                    let count = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_56c() + 1;
                    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(count);
                }

                let plain = abi_call2!(0x8005_6CF0, rider, 0x1C) == 0
                    && abi_call2!(0x8005_6CF0, rider, 0x1F) == 0;
                let slot = index as usize;
                if slot < flags.len() {
                    flags[slot] = if plain { 1 } else { 2 };
                }
                if slot < 4 {
                    platform::write_u8(this + slot + 0x584, 1);
                }
            }
        } else {
            let count = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_56c() + 1;
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_56c(count);
        }

        crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_588(1);
        let distance = DaLiftScalesStepNode::at(node).unk_24();
        let span = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_57c() + (distance - crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_578());
        crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_57c(span);
        node = DaLiftScalesStepNode::at(node).unk_c() as usize;
    }

    let mut change = 0u32;
    for block in 0..2usize {
        for half in 0..2usize {
            let offset = 0x55C + block * 8 + half * 4;
            let value = flags[block * 2 + half];
            let previous = platform::read_u32(this + offset);
            if previous == 0 && value != 0 {
                change = if value == 1 { 1 } else { 2 };
            } else if previous != 0 && value == 0 {
                change = 1;
            }
            platform::write_u32(this + offset, value);
        }
    }

    if change != 0 {
        if change == 2 {
            let frame = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_4c8().wrapping_add(0x100);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4c8(frame);
            let second = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_4dc().wrapping_add(0x80);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4dc(second);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4cc(0x20);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4e0(4);
        } else {
            let frame = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_4c8().wrapping_add(0x80);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4c8(frame);
            let second = crate::game::layouts::DaLiftScalesStep::at(this as usize).unk_4dc().wrapping_add(0x40);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4dc(second);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4cc(0x10);
            crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4e0(0x10);
        }
        crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4d0(0x100);
        crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_4e4(0x80);
    }
}

/// Clears the four per-player presence bytes.
///
/// # Original
/// - Ghidra: `FUN_806db9d0` at `0x806DB9D0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db9d0_FUN_806db9d0.c`
///
/// # Arguments
/// * `this` - lift actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores zero at `+0x584`, `+0x585`, `+0x586` and `+0x587`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - four byte stores are literal.
pub unsafe fn clear_lift_scales_step_presence_806db9d0(this: usize) {
    let mut offset = 0;
    while offset < 4 {
        platform::write_u8(this + DaLiftScalesStep::OFFSET_UNK_584 + offset, 0);
        offset += 1;
    }
}

/// Steps the animation frames of the player standing on the lift.
///
/// # Original
/// - Ghidra: `FUN_806db9f0` at `0x806DB9F0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db9f0_FUN_806db9f0.c`
///
/// # Arguments
/// * `actor` - player object; frames `+0x4C8` and `+0x4DC`, rate words
///   `+0x4CC`, `+0x4E0`, `+0x4D0` and `+0x4E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the two frames by `0x100` and `0x80` and resets the four rate words
/// to `0x20`/`4`/`0x100`/`0x80`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - all six stores and both increments are literal.
pub unsafe fn advance_lift_scales_step_phases_806db9f0(actor: usize) {
    let frame = DaLiftScalesStep::at(actor).unk_4c8().wrapping_add(0x100);
    DaLiftScalesStep::at(actor).set_unk_4c8(frame);
    let second = DaLiftScalesStep::at(actor).unk_4dc().wrapping_add(0x80);
    DaLiftScalesStep::at(actor).set_unk_4dc(second);
    DaLiftScalesStep::at(actor).set_unk_4cc(0x20);
    DaLiftScalesStep::at(actor).set_unk_4e0(4);
    DaLiftScalesStep::at(actor).set_unk_4d0(0x100);
    DaLiftScalesStep::at(actor).set_unk_4e4(0x80);
}

/// Reports whether any presence byte is set on this player.
///
/// # Original
/// - Ghidra: `FUN_806dba30` at `0x806DBA30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dba30_FUN_806dba30.c`
///
/// # Arguments
/// * `actor` - player object; presence bytes `+0x584..+0x588`.
///
/// # Returns
/// The OR of the five bytes, `0` or non-zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the loop bounds `+0x584..+0x588` and the final byte are literal.
pub unsafe fn check_lift_scales_step_presence_806dba30(actor: usize) -> u8 {
    let mut value = 0u8;
    let mut offset = 0x584;
    while offset < 0x588 {
        value |= platform::read_u8(actor + offset);
        offset += 1;
    }
    value | DaLiftScalesStepActor::at(actor).unk_588()
}

/// Detaches the object from its owner and releases its interfaces.
///
/// # Original
/// - Ghidra: `FUN_806dbae0` at `0x806DBAE0` (64 bytes)
/// - Symbol: `daLiftScalesStep_c::executeState_Release()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbae0_FUN_806dbae0.c`
///
/// # Arguments
/// * `this` - object being destroyed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CDE0` (no explicit argument in the C), `0x8006CD40(this)` and
/// `0x80064F50(this, 0)`.
///
/// # Safety
/// `this` must be a live object with the interfaces those helpers expect.
///
/// # Confidence
/// medium - the second and third calls are literal; the export prints the first
/// one without arguments, so `this` is `// inferred:` to still be in `r3`.
pub unsafe fn execute_state_release_806dbae0(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);
    abi_call2!(0x8006_4F50, this, 0);
}

/// Stops the lift's motion interface and clears the player flags.
///
/// # Original
/// - Ghidra: `FUN_806dbb20` at `0x806DBB20` (56 bytes)
/// - Symbol: `daLiftScalesStep_c::initializeState_NoDisp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbb20_FUN_806dbb20.c`
///
/// # Arguments
/// * `this` - lift actor; motion interface `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0(+0x4F0)` and clears the four flags with [`clear_lift_scales_step_presence_806db9d0`].
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both calls and the interface offset are literal.
pub unsafe fn initialize_state_no_disp_806dbb20(this: usize) {
    abi_call1!(0x800D_AED0, this + 0x4F0);
    clear_lift_scales_step_presence_806db9d0(this);
}

/// Restarts the lift's motion interface and clears the player flags.
///
/// # Original
/// - Ghidra: `FUN_806dbb80` at `0x806DBB80` (56 bytes)
/// - Symbol: `daLiftScalesStep_c::initializeState_Disp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbb80_FUN_806dbb80.c`
///
/// # Arguments
/// * `this` - lift actor; motion interface `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80(+0x4F0)` and clears the four flags with [`clear_lift_scales_step_presence_806db9d0`].
/// This is the counterpart of [`initialize_state_no_disp_806dbb20`], which uses `0x800DAED0`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both calls and the interface offset are literal.
pub unsafe fn initialize_state_disp(this: usize) {
    abi_call1!(0x800D_AE80, this + 0x4F0);
    clear_lift_scales_step_presence_806db9d0(this);
}

/// Refreshes the lift and copies the actor heading into the motion block.
///
/// # Original
/// - Ghidra: `FUN_806dbbd0` at `0x806DBBD0` (72 bytes)
/// - Symbol: `daLiftScalesStep_c::executeState_Disp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbbd0_FUN_806dbbd0.c`
///
/// # Arguments
/// * `this` - lift actor; heading `+0x104`, motion block `+0x530`/`+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-runs [`recount_lift_scales_step_riders_806db6e0`], copies the 16-bit heading `+0x104` into `+0x530`, and
/// calls virtual `+0xC` of the `+0x4F0` motion block.
///
/// # Safety
/// `this` must be live and the motion block initialised.
///
/// # Confidence
/// medium - the copy and the virtual slot are literal; the export prints
/// `FUN_806db6e0()` without an argument, so `this` is `// inferred:` to still be
/// in `r3`.
pub unsafe fn execute_state_disp(this: usize) {
    abi_call1!(crate::platform::rel(0x806D_B6E0), this);
    crate::game::layouts::DaLiftScalesStep::at(this as usize).set_unk_530(crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16);
    vmethod0(this + 0x4F0, 0xC);
}

/// Release helper for the `0xAB0`-byte lift family.
///
/// # Original
/// - Ghidra: `FUN_806db2c0` at `0x806DB2C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db2c0_FUN_806db2c0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage is returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x802B9280` when `object != 0` and `free > 0`; the export prints the
/// call without arguments because the prototype is unknown.
///
/// # Safety
/// `object` must be a live heap block of this family.
///
/// # Confidence
/// high - byte-for-byte the same two guards as [`free_when_flagged_806d1670`].
pub unsafe fn free_when_flagged_806db2c0(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Constructs the `daLiftScalesStep_c` lift actor.
///
/// Resets the state/width words, computes the two window widths from the low
/// nibble of the actor flags, builds the `+0x4F0` state record and the two
/// 16-halfword display parameter blocks, pushes the **Disp** descriptor into
/// `+0x5C8` and the **Hold** descriptor into `+0x58C`, and hands the shifted
/// actor position to the `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_806db340` at `0x806DB340` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db340_FUN_806db340.c`
///
/// # Arguments
/// * `actor` - the lift actor; flags `+0x004`, position `+0x0AC`, scale
///   `+0x0DC`, tilt `+0x318..+0x324`, state interface `+0x394`, emitters
///   `+0x4C8`/`+0x4DC`, state record `+0x4F0`, windows `+0x570..+0x578`,
///   interfaces `+0x58C`/`+0x5C8`.
///
/// # Returns
/// `1` - the last word before the epilogue is `li r3,1`.
///
/// # Side effects
/// Writes the width/offset block, the two display parameter blocks, the two
/// state descriptors and the interface position.
///
/// # Safety
/// `actor` must be a fresh, zeroed actor; `+0x394`, `+0x58C` and `+0x5C8` must
/// expose a callable `+0x18` slot and `+0x4F0` must be writable.
///
/// # Confidence
/// high - every store, both integer-to-float conversions, both descriptor
/// pushes and the final interface write are literal. The export's
/// `unaff_GQR0`/`ldexpf` block is the `qr0` prologue save of `f31`, not body
/// code.
pub unsafe fn create_lift_scales_step_806db340(actor: usize) -> u32 {
    let index = FBase::at(actor).params() & 0xF;
    let f = index as f32;

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    DaLiftScalesStep::at(actor).set_unk_57c(0.0);
    DaLiftScalesStep::at(actor).set_unk_58a(1);
    DaLiftScalesStep::at(actor).set_unk_580(0);
    DaLiftScalesStep::at(actor).set_unk_582(0);

    // unknown: 0x806DB9D0 pre-initialises the `+0x4F0` record (24-byte export,
    // no ledger row); it is also called by 0x806DB6E0/0x806DBB20/0x806DBB80.
    abi_call1!(crate::platform::rel(0x806D_B9D0), actor);

    let flags = FBase::at(actor).params();
    DaLiftScalesStep::at(actor).set_unk_589(((flags >> 4) & 1) as u8);

    // observed: 16.0f is `0x807CB8EC`; the `2^52` bias at `0x807CB908` makes
    // the integer-to-float conversion exact.
    DaLiftScalesStep::at(actor).set_window_size(16.0 * f);
    DaLiftScalesStep::at(actor).set_window_index(index);
    DaLiftScalesStep::at(actor).set_unk_48c(0.0);
    DaLiftScalesStep::at(actor).set_unk_490(0.0);
    DaLiftScalesStep::at(actor).set_unk_494(0.0);
    DaLiftScalesStep::at(actor).set_unk_4c4(0);
    DaLiftScalesStep::at(actor).set_unk_4b0(0);
    DaLiftScalesStep::at(actor).set_unk_4b2(0);
    DaLiftScalesStep::at(actor).set_unk_4b4(0);

    // unknown: 0x800C06C0 constructs the state-interface holder at `+0x394`.
    abi_call1!(0x800C_06C0, actor + 0x394);

    // observed: 8.0f is `0x807CB8F4`, 4.0f is `0x807CB8F8`, 4096.0f is
    // `0x807CB8F0`.
    let band = 8.0 * f;
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(4096.0);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(4096.0);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(4096.0);
    DaLiftScalesStep::at(actor).set_unk_578(band + 4.0);
    DaLiftScalesStep::at(actor).set_unk_53a(platform::read_u8(0x8042_9D28));

    // unknown: 0x800DB180 installs the state record from five floats and five
    // words (2.0 is `0x807CB8FC`, the 8.0 third argument is `0x807CB8F4`).
    call_f64x5_u32x5(
        0x800D_B180,
        2.0,
        0.0,
        8.0,
        (band + 4.0) as f64,
        -(band + 4.0) as f64,
        (actor + 0x4F0) as u32,
        actor as u32,
        ((crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16) as i16) as i32 as u32,
        1,
        platform::read_u8(0x8042_9D28) as u32,
    );

    // observed: `2.0 * band + 16.0` is `16.0 * (index + 1)`.
    let width = 16.0 * f + 16.0;
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(0.0);
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(0.0);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(width);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(width);

    // observed: `0x8082DC28` is the Disp descriptor, `0x8082DB68` the Hold
    // descriptor; both are built by the class registrar `register_lift_scales_step_states_806dbed0`.
    vmethod1(actor + DaLiftScalesStep::OFFSET_DISP_INTERFACE, 0x18, crate::platform::rel(0x8082_DC28));
    vmethod1(actor + DaLiftScalesStep::OFFSET_HOLD_INTERFACE, 0x18, crate::platform::rel(0x8082_DB68));

    // unknown: 0x800DF860 packs eight halfwords into a display parameter block
    // (`d_rot_shake_init_800df860`); the `0x800` words are per-block scaling constants.
    call_u32x9(0x800D_F860, (actor + DaLiftScalesStep::OFFSET_UNK_4C8) as u32, 0x80, 0x10, 2, 0x800, 0, 0, 8, 0x80);
    call_u32x9(0x800D_F860, (actor + DaLiftScalesStep::OFFSET_UNK_4DC) as u32, 0x40, 0x10, 2, 0x800, 0, 0, 8, 0x80);

    // observed: 0.5f is `0x807CB900`, 2.0f is `0x807CB8FC`.
    let offset = -(0.5 * DaLiftScalesStep::at(actor).window_size()) + 2.0;
    DaLiftScalesStep::at(actor).set_window_offset(offset);
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + offset,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    // observed: f1 still holds `lfs f1,0x574(r27)` (0x806DB510) at the call.
    crate::platform::guest_fn!(0x800C_0750usize, fn(u32, u32, f32))(
        (actor + 0x394) as u32,
        position.as_ptr() as u32,
        DaLiftScalesStep::at(actor).window_size(),
    );

    1
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806db300` at `0x806DB300` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db300_FUN_806db300.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_when_flagged_806db300(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}


/// Allocates the `0x608`-byte lift actor and runs its in-place constructor.
///
/// # Original
/// - Ghidra: `FUN_806db0b0` at `0x806DB0B0` (48 bytes)
/// - Symbol: `daLiftScalesStep_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806db0b0_FUN_806db0b0.c`
///
/// # Arguments
/// None; the C signature is `void FUN_806db0b0(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x608`-byte allocation fails.
///
/// # Side effects
/// Calls `0x801628C0(0x608)` and, when it succeeds, the in-place constructor
/// [`da_lift_scales_step_c`] with the new object.
///
/// # Safety
/// The heap allocator and the NW4R builders used by [`da_lift_scales_step_c`] must be
/// available.
///
/// # Confidence
/// high - the allocation size and the single call are literal.
pub unsafe fn class_init_806db0b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x608) as usize;
    if actor != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806D_B0E0u32), || da_lift_scales_step_c(actor));
    }
    actor
}


/// Registers the four `daLiftScalesStep_c` states.
///
/// The states are `StateID_Hold...`, `StateID_Rele...`, `StateID_NoDi...` and
/// `StateID_Disp...`. All four use vtable `0x807FBD80`, the destructor
/// `0x806DC210`, and parameter blocks from `0x807FBC60` to `0x807FBCCC`
/// (stride `0x24`).
///
/// # Original
/// `FUN_806DBED0`, `0x806DBED0`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/806dbed0_FUN_806dbed0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four state descriptors at `0x8082DB68..0x8082DC28` and pushes their
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state name, parameter block and the vtable are explicit.
pub unsafe fn register_lift_scales_step_states_806dbed0() {
    register_state_desc(
        crate::platform::rel(0x8082_DB68),
        crate::platform::rel(0x807F_BCF0),
        crate::platform::rel(0x807F_BD80),
        crate::platform::rel(0x807F_BC60),
        crate::platform::rel(0x806D_C210),
        crate::platform::rel(0x8082_DB58),
    );
    register_state_desc(
        crate::platform::rel(0x8082_DBA8),
        crate::platform::rel(0x807F_BD14),
        crate::platform::rel(0x807F_BD80),
        crate::platform::rel(0x807F_BC84),
        crate::platform::rel(0x806D_C210),
        crate::platform::rel(0x8082_DB98),
    );
    register_state_desc(
        crate::platform::rel(0x8082_DBE8),
        crate::platform::rel(0x807F_BD38),
        crate::platform::rel(0x807F_BD80),
        crate::platform::rel(0x807F_BCA8),
        crate::platform::rel(0x806D_C210),
        crate::platform::rel(0x8082_DBD8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_DC28),
        crate::platform::rel(0x807F_BD5C),
        crate::platform::rel(0x807F_BD80),
        crate::platform::rel(0x807F_BCCC),
        crate::platform::rel(0x806D_C210),
        crate::platform::rel(0x8082_DC18),
    );
}

/// Destroys one registered `daLiftScalesStep_c` state object.
///
/// # Original
/// `FUN_806DC210`, `0x806DC210`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806dc210_FUN_806dc210.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_lift_scales_step_state_806dc210(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806dbe70` at `0x806DBE70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbe70_FUN_806dbe70.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806dbe70(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806dbea0` at `0x806DBEA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806dbea0_FUN_806dbea0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_806dbea0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
