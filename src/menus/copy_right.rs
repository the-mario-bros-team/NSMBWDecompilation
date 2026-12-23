//! `daCopyRight_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaCopyRight};
use crate::game::layouts::{UirCopyRightPlayer};
use crate::game::layouts::{DaCopyRightC};
use crate::game::layouts::{UirCopyRightWorld};


/// Raises the actor's height by the current player's `+0x3F8` speed.
///
/// # Original
/// - Ghidra: `FUN_80652410` at `0x80652410` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652410_FUN_80652410.c`
///
/// # Arguments
/// * `actor` - actor whose height lives at `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current player through `0x80162590` and adds its `+0x3F8` float to
/// `actor + 0xB0`.
///
/// # Safety
/// The player getter must return a live player; `actor` must be live.
///
/// # Confidence
/// medium - the addend offset is literal, but `0x80162590` is called without
/// arguments by the export; its identity as the player getter is `// inferred:`
/// from every other call site in this REL.
pub unsafe fn copy_right_execute_state_wait(actor: usize) {
    let copy_right = DaCopyRight::at(actor);
    let player = abi_call1!(0x8016_2590, actor) as usize;
    let player_fields = UirCopyRightPlayer::at(player);
    let height = copy_right.unk_b0() + player_fields.unk_3f8();
    copy_right.set_unk_b0(height);
}


/// Allocates and constructs the `0x430`-byte class object used below.
///
/// # Original
/// - Ghidra: `FUN_806520E0` at `0x806520E0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806520e0_FUN_806520e0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x430` bytes through `0x801628C0`, runs the shared base
/// constructor `0x80066FC0`, installs the vtable `0x807E5558` at `+0x60`,
/// constructs the resource accessor at `+0x3D0`, clears `+0x3EC` and builds the
/// model adapter at `+0x3F0`.
///
/// # Safety
/// The allocator and the base constructor must be callable.
///
/// # Confidence
/// medium - every size, store and call is literal; Ghidra drops the base
/// constructor's `this`, restored as `object`, and the class name is unknown.
pub unsafe fn da_copy_right_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x430) as usize;
    let object_fields = DaCopyRightC::at(object);
    if object == 0 {
        return 0;
    }

    // observed: Ghidra lost the `this` argument of the base constructor.
    abi_call1!(0x8006_6FC0, object);

    object_fields.set_unk_60(crate::platform::rel(0x807E_5558));
    // unknown: 0x8016A740 constructs the resource accessor at +0x3D0.
    abi_call1!(0x8016_A740, object + 0x3D0);
    object_fields.set_unk_3ec(0);
    // unknown: 0x80169CD0 constructs the model adapter at +0x3F0.
    abi_call1!(0x8016_9CD0, object + 0x3F0);

    object
}

/// Ticks the model adapter at `+0x3F0` and reports success.
///
/// # Original
/// - Ghidra: `FUN_806521F0` at `0x806521F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806521f0_FUN_806521f0.c`
///
/// # Arguments
/// * `actor` - object built by [`da_copy_right_c_class_init`].
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls the adapter's virtual slot `+0x14` with `this = actor + 0x3F0`.
///
/// # Safety
/// `actor + 0x3F0` must hold a live adapter vtable.
///
/// # Confidence
/// high - the single virtual dispatch and the constant return are literal.
pub unsafe fn call_member_3f0_slot_14_806521f0(actor: usize) -> u32 {
    vmethod0(actor + 0x3F0, 0x14);
    1
}

/// Writes the actor's transform from its position and angle fields.
///
/// # Original
/// - Ghidra: `FUN_80652230` at `0x80652230` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652230_FUN_80652230.c`
///
/// # Arguments
/// * `actor` - live actor; position at `+0xAC..+0xB4`, three `u16` angles at
///   `+0x100..+0x104`, transform at `+0x7C`, parent transform at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Offsets the copied position through `0x80064AF0`, builds the transform with
/// `0x801C0BD0`, installs the three angles, and copies both transforms into the
/// model adapter at `+0x3F0`.
///
/// # Safety
/// `actor` must be live and the model adapter at `+0x3F0` constructed.
///
/// # Confidence
/// medium - every load, store and call is literal; the role of `0x80064AF0`
/// (position offset by the angle triple) is `// inferred:` from its arguments.
pub unsafe fn write_copy_right_transform_80652230(actor: usize) {
    let copy_right = DaCopyRight::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        copy_right.unk_ac(),
        copy_right.unk_b0().to_bits(),
        copy_right.unk_b4(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        copy_right.unk_100(),
        copy_right.unk_102(),
        copy_right.unk_104(),
    ]);

    // inferred: 0x80064AF0 turns the angle triple into a position offset; the
    // C prints only the two stack pointers and the count 1.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr(),
        angles.as_mut_ptr(),
        1
    );

    call_f32x3_u32(
        0x801C_0BD0,
        f32::from_bits(position[0]),
        f32::from_bits(position[1]),
        f32::from_bits(position[2]),
        (actor + 0x7C) as u32,
    );

    // observed: the three angle setters receive copies of the `u16` fields in
    // the order 0x102, 0x100, 0x104.
    abi_call2!(0x8016_EDD0, actor + 0x7C, angles.as_ptr() as u32 + 2);
    abi_call2!(0x8016_ECB0, actor + 0x7C, angles.as_ptr() as u32);
    abi_call2!(0x8016_EEF0, actor + 0x7C, angles.as_ptr() as u32 + 4);

    // unknown: 0x8016A170/0x8016A150/0x8016A1A0 copy transforms into the model
    // adapter and enable its draw path.
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Loads `g3d/Copyrights.brres` and binds its `CopyRights` pane.
///
/// # Original
/// - Ghidra: `FUN_80652340` at `0x80652340` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652340_FUN_80652340.c`
///
/// # Arguments
/// * `actor` - object built by [`da_copy_right_c_class_init`]; accessor at `+0x3D0`,
///   archive at `+0x3EC`, adapter at `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the accessor, loads the archive (`s_Copyrights_807E553C` plus the
/// path `s__g3d_Copyrights_brres_807E5523 + 1`), looks the `CopyRights` pane up
/// through `0x80239E30`, and feeds it to the adapter.
///
/// # Safety
/// `actor` must be constructed and the arc system initialised.
///
/// # Confidence
/// high - the strings, offsets and call sequence are literal.
pub unsafe fn load_copyright_brres_80652340(actor: usize) {
    let copy_right = DaCopyRight::at(actor);
    // unknown: 0x8016A7F0 constructs a resource accessor; 0x80377C48 is the
    // main.dol arena handle and 0x20 the alignment.
    abi_call6!(
        0x8016_A7F0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive. The
    // third argument is the path string with its leading '/' (string + 1).
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_553Cu32),
        crate::platform::rel(0x807E_5524u32),
    );
    copy_right.set_unk_3ec(archive);

    let mut pane = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807E_5548u32)));
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        (pane.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D0,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8016_A8E0, actor + 0x3D0);
}

/// Destroys one registered object and optionally frees it.
///
/// Byte-identical to [`destruct_and_free_when_flagged_80650020`].
///
/// # Original
/// - Ghidra: `FUN_806525E0` at `0x806525E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806525e0_FUN_806525e0.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the signed test are literal.
pub unsafe fn destroy_registered_object_when_flagged_806525e0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns when `this + 0xB0` is below `8.0 + world + 0x3C`; otherwise marks the
/// object through `0x80162510`.
///
/// The export truncates at the `cror`/`bnelr` pair, but the raw words recover
/// the full tail: `cror cr0.EQ,cr0.GT,cr0.EQ` folds `this >= limit`, and the
/// following `bnelr` returns for the lower half.
///
/// # Original
/// - Ghidra: `FUN_80652310` at `0x80652310` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652310_FUN_80652310.c`
///
/// # Arguments
/// * `this` - actor whose `+0xB0` float is tested and then forwarded.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162510(this)` when the float is at or above the limit.
///
/// # Safety
/// `this` and the `0x80429E00` world record must be live.
///
/// # Confidence
/// high - the `fcmpo`/`cror` fold, the `8.0` (`0x807C8778`) constant, the two
/// fields and the tail call are literal.
pub unsafe fn delete_copy_right_above_limit_80652310(this: usize) {
    let copy_right = DaCopyRight::at(this);
    let world = platform::read_u32(0x8042_9E00) as usize;
    let world_fields = UirCopyRightWorld::at(world);
    let limit = 8.0 + world_fields.unk_3c();
    if copy_right.unk_b0() < limit {
        return;
    }
    abi_call1!(0x8016_2510, this);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80652700` at `0x80652700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652700_FUN_80652700.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80652700` at `0x80652700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652700_FUN_80652700.c`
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
pub unsafe fn call_interface_slot_18_80652700(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80652730` at `0x80652730` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652730_FUN_80652730.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80652730` at `0x80652730` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652730_FUN_80652730.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_80652730(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
