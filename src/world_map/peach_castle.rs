//! `daWmPeachCastle_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `peach` actor and its three-slot pane pool.
///
/// # Original
/// - Ghidra: `FUN_80776df0` at `0x80776df0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776df0_FUN_80776df0.c`
///
/// # Arguments
/// * `this` - storage for the new actor.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs `0x800F5FD0`, installs vtable `0x808176C0` at `+0x60`, `-1` at
/// `+0x184`, builds the wrapper at `+0x188`, clears `+0x1A4`, initialises
/// `+0x1A8`, and builds a 3-entry `0x38`-stride pane pool at `+0x1E8`.
/// The interface vtable group at `+0x290` is finished with `0x803295D8`
/// then `0x807FEF40`.
///
/// # Safety
/// `this` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call, vtable and store is literal.
pub unsafe fn fn_80776df0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_76C0));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(0x802D_C9A0, this + 0x1E8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    platform::write_u32(this + 0x294, 0);
    platform::write_u32(this + 0x290, 0x8032_95D8);
    platform::write_u32(this + 0x298, 0);
    abi_call1!(0x8016_A5E0, this + 0x29C);
    platform::write_u32(this + 0x290, crate::platform::rel(0x807F_EF40));
    this
}


/// Starts the `peach` actor: loads the model, places it and seeds its motion.
///
/// # Original
/// - Ghidra: `FUN_80776f60` at `0x80776f60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776f60_FUN_80776f60.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Always `1` (the "actor started" result consumed by the state machine).
///
/// # Side effects
/// Calls [`fn_80777150`] (model load), [`fn_807772a0`] (transform) and
/// [`fn_807770b0`] (per-frame), copies the position `+0xAC..+0xB4` to
/// `+0x128..+0x130` and writes the constant `0x807CF4D0` to `+0x134`.
///
/// # Safety
/// `this` must be a constructed actor.
///
/// # Confidence
/// high - the call order, both copies and the constant are literal.
pub unsafe fn fn_80776f60(this: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8077_7150u32), || fn_80777150(this));
    crate::platform::in_frame(crate::platform::rel(0x8077_72A0u32), || fn_807772a0(this));
    crate::platform::in_frame(crate::platform::rel(0x8077_70B0u32), || fn_807770b0(this));
    platform::write_u32(this + 0x128, platform::read_u32(this + 0xAC));
    platform::write_u32(this + 0x12C, platform::read_u32(this + 0xB0));
    platform::write_u32(this + 0x130, platform::read_u32(this + 0xB4));
    platform::write_u32(this + 0x134, platform::read_u32(crate::platform::rel(0x807C_F4D0)));
    1
}

/// Runs one frame of the `peach` actor.
///
/// # Original
/// - Ghidra: `FUN_807770b0` at `0x807770b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807770b0_FUN_807770b0.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the `FlagA0` pane ([`fn_807774d0`]), updates the model through
/// its vtable slot `+0x18`, clears `+0x2B8` ([`fn_80777130`]) and, unless the
/// actor state is `8`, queues event `9` through `0x801016B0`.
///
/// # Safety
/// `this` and its model must be live.
///
/// # Confidence
/// medium - the export drops the `this` argument of `0x807774D0`; the vtable
/// call and the event arguments are literal.
pub unsafe fn fn_807770b0(this: usize) {
    // observed: the export prints `FUN_807774d0()` without its `this`.
    crate::platform::in_frame(crate::platform::rel(0x8077_74D0u32), || fn_807774d0(this));
    // observed: the C calls the vtable slot at +0x18 with (model, animation).
    vmethod1(this + 0x1A8, 0x18, (this + 0x290) as u32);
    fn_80777130(this);
    let state = abi_call1!(0x800F_D820, this);
    if state != 8 {
        abi_call5!(
            0x8010_16B0,
            platform::read_u32(0x8042_A1AC),
            9,
            this,
            platform::read_u32(0x8042_A1A0),
            200
        );
    }
}

/// Clears the actor flag word at `+0x2B8`.
///
/// # Original
/// - Ghidra: `FUN_80777130` at `0x80777130` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777130_FUN_80777130.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `this + 0x2B8`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn fn_80777130(this: usize) {
    platform::write_u32(this + 0x2B8, 0);
}

/// Loads the `cobPeachCastle` model and its three flag panes.
///
/// # Original
/// - Ghidra: `FUN_80777150` at `0x80777150` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777150_FUN_80777150.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; the object under construction is the incoming `r3` (`mr r24,r3`).
///
/// # Arguments
/// * `this` - the actor under construction, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `0x808175D4` wrapper, loads `cobPeachCastle` from
/// `g3d/model.brres` (`0x808175C8`/`0x808175D8`), installs the model at
/// `+0x1A4`, fills the three `0x38`-stride pane records at `+0x1E8` from the
/// `cobPeachCastleFlag` names at `0x808175BC` (colour bytes at `0x807CF4D4`,
/// clip time `0x807CF4E0`), binds the pane group at `+0x290`, then releases
/// the wrapper (`0x800F2A20`, `0x800690E0`).
///
/// # Safety
/// Must run on the target with the actor under construction.
///
/// # Confidence
/// high - every address, pool size and loop bound is literal.
pub unsafe fn fn_80777150(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_75D8u32),
        crate::platform::rel(0x8081_75C8u32)
    );
    platform::write_u32(this + 0x1A4, archive);
    let model = abi_call2!(0x8023_9E30, this + 0x1A4, crate::platform::rel(0x8081_75D8u32));
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        this + 0x1A8,
        model_word.as_mut_ptr() as u32,
        this + 0x188,
        0x20,
        1,
        0
    );
    for index in 0..3usize {
        let name = platform::read_u32(crate::platform::rel(0x8081_75BC) + index * 4);
        let pane = abi_call2!(0x8023_A0B0, this + 0x1A4, name);
        let mut model_arg = crate::platform::GuestLocal::new( [model]);
        let mut pane_arg = crate::platform::GuestLocal::new( [pane]);
        let record = this + 0x1E8 + index * 0x38;
        abi_call5!(
            0x8016_50D0,
            record,
            model_arg.as_mut_ptr() as u32,
            pane_arg.as_mut_ptr() as u32,
            this + 0x188,
            0
        );
        platform::write_u8(record + 0x34, platform::read_u32(crate::platform::rel(0x807C_F4D4) + index * 4) as u8);
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_F4E0)),
            record as u32,
        );
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_F4E0)),
            record as u32,
        );
    }
    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        0x8016_5520,
        this + 0x290,
        model_arg.as_mut_ptr() as u32,
        8,
        this + 0x188,
        0
    );
    abi_call1!(0x800F_2A20, this + 0x1A8);
    abi_call1!(0x8006_90E0, this + 0x188);
}

/// Places the `cobPeachCastle` model from its position and three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_807772a0` at `0x807772a0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807772a0_FUN_807772a0.c`
///
/// # Arguments
/// * `this` - actor; position at `+0xAC..+0xB4`, angles at
///   `+0x100..+0x104`, matrix at `+0x7C`, model at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical sequence to [`fn_80776b50`] but with the model at `+0x1A8`.
///
/// # Safety
/// The actor and its model must be live.
///
/// # Confidence
/// high - the position words are the lost `f32` arguments of `0x801C0BD0`;
/// all other calls are literal.
pub unsafe fn fn_807772a0(this: usize) {
    // observed: the three position words are the lost arguments of 0x801C0BD0.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(this + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(this + 0x104));
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + 0x1A8, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A8, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A8, 0);
}

/// Handles one door/flag event of the `cobPeachCastle` actor.
///
/// # Original
/// - Ghidra: `FUN_80777350` at `0x80777350` (380 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777350_FUN_80777350.c`
///
/// # Arguments
/// * `this` - actor; main door at `+0x220`, second door at `+0x258`, done
///   flag at `+0x139`.
/// * `event` - animation/event id; `-1` is ignored.
/// * `start` - nonzero to start the matching door animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Events `0x11`/`0x13` build the main `LeftDoor` pane
/// ([`fn_80777550`]); events `0x4E`/`0x14` build the second door
/// ([`fn_807775e0`]) and event `0x4E` also reopens the castle gate
/// ([`fn_80777670`]). Each start sets the clip speed, then plays sound cue
/// `0x31` or `0x32`. The tail polls `0x80169020` and raises `+0x139` when the
/// animation is finished; any other event raises it immediately.
///
/// # Safety
/// Both door objects and the pane group at `+0x290` must be live.
///
/// # Confidence
/// medium - the branches are literal; the roles of the event ids and the two
/// `0x80105240` sound cues are inferred from the surrounding names.
pub unsafe fn fn_80777350(this: usize, event: i32, start: u32) {
    if event == -1 {
        return;
    }
    if platform::call1(0x800F_60E0, this as u32) == 0 {
        platform::write_u8(this + 0x139, 1);
        return;
    }
    if start != 0 {
        if event == 0x11 || event == 0x13 {
            crate::platform::in_frame(crate::platform::rel(0x8077_7550u32), || fn_80777550(this));
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_F4E0)),
                (this + 0x220) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_F4E4)),
                (this + 0x220) as u32,
            );
            abi_call4!(
                0x8010_5240,
                platform::read_u32(0x8042_A27C),
                0x31,
                this + 0xAC,
                1
            );
        } else if event == 0x4E || event == 0x14 {
            if event == 0x4E {
                crate::platform::in_frame(crate::platform::rel(0x8077_7670u32), || fn_80777670(this as u32));
            }
            crate::platform::in_frame(crate::platform::rel(0x8077_75E0u32), || fn_807775e0(this));
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_F4E0)),
                (this + 0x258) as u32,
            );
            call_f32_u32(
                0x8016_80E0,
                platform::read_f32(crate::platform::rel(0x807C_F4E8)),
                (this + 0x258) as u32,
            );
            abi_call4!(
                0x8010_5240,
                platform::read_u32(0x8042_A27C),
                0x32,
                this + 0xAC,
                1
            );
        }
    }
    if event == 0x11 || event == 0x13 {
        if abi_call1!(0x8016_9020, this + 0x220) != 0 {
            platform::write_u8(this + 0x139, 1);
        }
    } else if event == 0x4E || event == 0x14 {
        if abi_call1!(0x8016_9020, this + 0x258) != 0 {
            platform::write_u8(this + 0x139, 1);
        }
    } else {
        platform::write_u8(this + 0x139, 1);
    }
}

/// Rebuilds the `FlagA0` pane and binds it to the castle model.
///
/// # Original
/// - Ghidra: `FUN_807774d0` at `0x807774d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807774d0_FUN_807774d0.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases and rebuilds the pane at `+0x1E8` with the name `FlagA0`
/// (`0x80817660`, index `0x0F`), sets its clip speed from `0x807CF4E8`,
/// and binds it as pane slot `0` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - both pane ids, the name pointer and the clip constant are literal.
pub unsafe fn fn_807774d0(this: usize) {
    abi_call1!(0x800D_FBE0, this + 0x1E8);
    abi_call5!(
        0x800D_FB00,
        this + 0x1A8,
        this + 0x1E8,
        0x0F,
        crate::platform::rel(0x8081_7660u32),
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x1E8) as u32,
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        0,
        (this + 0x1E8) as u32,
    );
}

/// Rebuilds the main `LeftDoor` pane and binds it to the castle model.
///
/// # Original
/// - Ghidra: `FUN_80777550` at `0x80777550` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777550_FUN_80777550.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases and rebuilds the pane at `+0x220` with the name `LeftDoor`
/// (`0x808176B8`, index `2`), sets both clip times from `0x807CF4E0` and
/// binds it as pane slot `1` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - both pane ids, the name pointer and the clip constants are literal.
pub unsafe fn fn_80777550(this: usize) {
    abi_call1!(0x800D_FBE0, this + 0x220);
    abi_call5!(
        0x800D_FB00,
        this + 0x1A8,
        this + 0x220,
        2,
        crate::platform::rel(0x8081_76B8u32),
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x220) as u32,
    );
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x220) as u32,
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        1,
        (this + 0x220) as u32,
    );
}

/// Rebuilds the second `LeftDoor` pane at `+0x258`.
///
/// # Original
/// - Ghidra: `FUN_807775e0` at `0x807775e0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807775e0_FUN_807775e0.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_80777550`] but for the door record at `+0x258`; the pane is
/// still bound as slot `1` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - the duplicate body differs only in the record offset, which is
/// literal.
pub unsafe fn fn_807775e0(this: usize) {
    abi_call1!(0x800D_FBE0, this + 0x258);
    abi_call5!(
        0x800D_FB00,
        this + 0x1A8,
        this + 0x258,
        2,
        crate::platform::rel(0x8081_76B8u32),
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x258) as u32,
    );
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x258) as u32,
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        1,
        (this + 0x258) as u32,
    );
}

/// Opens the castle gate when the local player is not already past it.
///
/// # Original
/// - Ghidra: `FUN_80777670` at `0x80777670` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777670_FUN_80777670.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800FD8A0` reports no active player, allocates a `0x10`-entry,
/// `0x28`-stride object through `0x800E0380(_DAT_8042A040, -1)` and
/// `0x800CE3F0`, then writes mode `2` to `manager + 0x60` (`0x80429F7C`).
///
/// # Safety
/// The global manager and allocator must be live.
///
/// # Confidence
/// medium - the calls and the store are literal; the meaning of the
/// allocation (gate effect vs. message) is inferred from the caller.
pub unsafe fn fn_80777670(this: u32) {
    if platform::call1(0x800F_D8A0, this) == 0 {
        let object = abi_call2!(
            0x800E_0380,
            platform::read_u32(0x8042_A040),
            0xFFFF_FFFF
        );
        abi_call4!(0x800C_E3F0, object, 0, 0x28, 0x10);
        let manager = platform::read_u32(0x8042_9F7C) as usize;
        platform::write_u32(manager + 0x60, 2);
    }
}
