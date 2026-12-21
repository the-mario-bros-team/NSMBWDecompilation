//! `daWmToride_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobToride` (fortress door) course object in caller storage.
///
/// # Original
/// - Ghidra: `FUN_807848c0` at `0x807848C0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807848c0_FUN_807848c0.c`
///
/// # Arguments
/// * `actor` - writable `cobToride` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80818B58`, creates four
/// `0x38`-byte animation slots at `+0x1B4`, writes the intermediate interface
/// vtable `0x803295D8` at `+0x294` and then replaces it with `0x807FEF40`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal; the two-step `+0x294` vtable
/// write is preserved.
pub unsafe fn fn_807848c0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8B58));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    platform::write_u32(actor + 0x298, 0);
    platform::write_u32(actor + 0x294, 0x8032_95D8);
    platform::write_u32(actor + 0x29C, 0);
    abi_call1!(0x8016_A5E0, actor + 0x2A0);
    platform::write_u32(actor + 0x294, crate::platform::rel(0x807F_EF40));
    actor
}


/// Per-frame driver of the `cobToride` course object.
///
/// Loads the model, runs the transform and event passes, then spawns the
/// door-open effect through `0x80789A80` when the player is close enough. The
/// spawn is attempted in two situations: either the stage is not in the
/// alternate mode (and `0x80162D50(0x284)` fails), or the player is in the
/// alternate mode and the extra condition `0x800FD820 == 1` holds.
///
/// # Original
/// - Ghidra: `FUN_80784a30` at `0x80784A30` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784a30_FUN_80784a30.c`
///
/// # Arguments
/// * `actor` - live `cobToride` object.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Rebuilds the model, copies the position into `+0x128..+0x134` and may create
/// the `0x80789A80` effect object (variant 1 or 2).
///
/// # Safety
/// `actor` must be live; the `0x8042A24D` world byte and the `0x8042A18C`
/// scene pointer must be initialised.
///
/// # Confidence
/// medium - the branch tree and every call address are literal; the
/// `0x800FD8A0`/`0x800FD820` predicates are named by argument shape only.
pub unsafe fn fn_80784a30(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8078_4C70u32), || fn_80784c70(actor));
    let scale = platform::read_u32(crate::platform::rel(0x807C_F8F0));
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, scale);
    crate::platform::in_frame(crate::platform::rel(0x8078_4E50u32), || fn_80784e50(actor));
    crate::platform::in_frame(crate::platform::rel(0x8078_4F00u32), || fn_80784f00(actor));
    let world = platform::read_u8(0x8042_A24D) as u32;
    if abi_call1!(0x800F_B2D0, world) == 0 {
        if abi_call1!(0x800F_D8A0, actor) == 0
            && crate::platform::in_frame(crate::platform::rel(0x8078_56E0u32), || fn_807856e0()) != 0
            && abi_call2!(0x8016_2D50, 0x284, 0) == 0
        {
            let manager = abi_call1!(crate::platform::rel(0x8078_9B10), world);
            abi_call3!(crate::platform::rel(0x8078_9A80), manager, actor, 2);
        }
    } else if abi_call1!(0x800F_D8A0, actor) == 0 && crate::platform::in_frame(crate::platform::rel(0x8078_56E0u32), || fn_807856e0()) != 0 {
        let variant = if abi_call1!(0x800F_D820, actor) == 1 {
            2
        } else {
            1
        };
        let manager = abi_call1!(crate::platform::rel(0x8078_9B10), world);
        abi_call3!(crate::platform::rel(0x8078_9A80), manager, actor, variant);
    }
    1
}

/// Loads `g3d/model.brres` for the `cobToride` object and binds its panes.
///
/// Reads the `actor` argument (`r3`), loads the `cobToride` pane, builds four
/// `0x38`-byte door slots from the name table at `0x80818B10` (with the flags
/// byte table at `0x807CF8F8`), then binds the `cobToride`/`LeftDoor`/
/// `RightDoor` names onto the three extra nodes at `+0x294`.
///
/// # Original
/// - Ghidra: `FUN_80784c70` at `0x80784C70` (480 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784c70_FUN_80784c70.c`
/// - Removed: the modelled `_savegpr_22` prologue call (`0x802DCD60`) and the
///   `_restgpr_22` epilogue call (`0x802DCDAC`). The prologue `bl` returns no
///   value; `mr r22,r3` and `addi r3,r3,0x188` use the incoming object.
///
/// # Arguments
/// * `actor` - the `cobToride` object, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens/closes the model archive, writes the four door bindings, the per-door
/// flag bytes at `+0x1E8 + i*0x38` and runs the animation setup.
///
/// # Safety
/// `actor` must be the live `cobToride` object and the `0x80818B10`
/// pointer table must hold four valid pane-name strings.
///
/// # Confidence
/// medium - the loop bounds, strides and both string tables are literal; the
/// `0x8016xxxx` calls are named by argument shape only.
pub unsafe fn fn_80784c70(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8B30u32), // observed: "cobToride"
        crate::platform::rel(0x8081_8B20u32)  // observed: "g3d/model.brres"
    );
    platform::write_u32(actor + 0x1A4, resource);
    let root_pane = abi_call2!(0x8023_9E30, actor + 0x1A4, crate::platform::rel(0x8081_8B30u32));
    let mut root = crate::platform::GuestLocal::new( root_pane);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1A8,
        (root.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0x20,
        1,
        0
    );
    // observed: only element 0 is stored before the call; the remaining words
    // are indeterminate on the original stack and are zero-filled here.
    let mut group = crate::platform::GuestLocal::new( [0u32; 11]);
    group[0] = root_pane;
    abi_call5!(
        0x8016_5520,
        actor + 0x294,
        group.as_mut_ptr() as u32,
        8,
        actor + 0x188,
        0
    );
    for index in 0..4usize {
        let name = platform::read_u32(crate::platform::rel(0x8081_8B10) + index * 4);
        let mut binding = crate::platform::GuestLocal::new( root_pane);
        let mut pane = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, actor + 0x1A4, name));
        let slot = actor + 0x1B4 + index * 0x38;
        abi_call5!(
            0x8016_50D0,
            slot,
            (binding.as_mut_ptr() as *mut u32) as u32,
            (pane.as_mut_ptr() as *mut u32) as u32,
            actor + 0x188,
            0
        );
        platform::write_u8(
            actor + 0x1E8 + index * 0x38,
            platform::read_u32(crate::platform::rel(0x807C_F8F8) + index * 4) as u8,
        );
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_F908)), slot as u32);
        call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_F908)), slot as u32);
    }
    abi_call1!(0x800D_FBE0, actor + 0x25C);
    abi_call4!(0x800D_F990, actor + 0x1A8, actor + 0x25C, crate::platform::rel(0x8081_8B30u32), 0);
    for index in 0..3usize {
        let node = actor + 0x1B4 + index * 0x38;
        abi_call1!(0x800D_FBE0, node);
        abi_call4!(0x800D_F990, actor + 0x1A8, node, crate::platform::rel(0x8081_8B3Cu32), 0);
        abi_call4!(0x800D_F990, actor + 0x1A8, node, crate::platform::rel(0x8081_8B48u32), 0);
    }
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_F90C)),
        (actor + 0x294) as u32,
        0,
        (actor + 0x25C) as u32,
    );
    let vtable = platform::read_u32(actor + 0x1A8) as usize;
    abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        actor + 0x1A8,
        actor + 0x294
    );
    abi_call1!(0x800F_2A20, actor + 0x1A8);
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Copies the `cobToride` transform into its model object.
///
/// # Original
/// - Ghidra: `FUN_80784e50` at `0x80784E50` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784e50_FUN_80784e50.c`
///
/// # Arguments
/// * `actor` - object whose `+0x100..+0x104` rotation is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `actor + 0x1A8`.
///
/// # Safety
/// `actor` must be live and its `+0x1A8` model interface must be initialised.
///
/// # Confidence
/// medium - the rotation copies are literal; the three `0x8016xxxx` callees
/// are identified by argument shape only.
pub unsafe fn fn_80784e50(actor: usize) {
    let mut rot_x = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    let mut rot_y = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    let mut rot_z = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        (rot_x.as_mut_ptr() as *mut u16) as u32,
        (rot_y.as_mut_ptr() as *mut u16) as u32,
        (rot_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, actor + 0x1A8, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A8, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A8, 0);
}

/// Runs the `cobToride` door state machine for one frame.
///
/// Picks a door state (`+0x2C4`) from the stage mode and player sub-state,
/// starts the matching animation and defers the sound/effect schedule to
/// `0x801016B0`. The state stays `-1` when no door may open.
///
/// # Original
/// - Ghidra: `FUN_80784f00` at `0x80784F00` (536 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80784f00_FUN_80784f00.c`
///
/// # Arguments
/// * `actor` - live `cobToride` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the door state `+0x2C4`, the open flags `+0x2C0`/`+0x2D4`, restarts
/// animation slots and may call `0x801016B0` with a 200-frame delay.
///
/// # Safety
/// The predicate globals `0x8042A1AC`/`0x8042A24D` and the scene pointer
/// `0x8042A18C` must be initialised.
///
/// # Confidence
/// medium - all offsets, states and call addresses are literal; the
/// `0x800FD8A0`/`0x800FD820`/`0x800FD920`/`0x800FD880` predicates are named by
/// argument shape only, and the first `0x800FD8A0` call loses its argument in
/// the export.
pub unsafe fn fn_80784f00(actor: usize) {
    platform::write_u8(actor + 0x2D4, 0);
    let scheduler = platform::read_u32(0x8042_A1AC);
    platform::write_u32(actor + 0x2C4, 0xFFFF_FFFF);
    platform::write_u8(actor + 0x2C0, 0);
    // observed: the first call prints with no argument; the actor is passed by
    // every other call site of 0x800FD8A0 and is forwarded here.
    if abi_call1!(0x800F_D8A0, actor) == 0 {
        if abi_call1!(0x800F_D820, actor) == 1 {
            platform::write_u32(actor + 0x2C4, 6);
        }
    } else {
        let mode = abi_call1!(0x800F_D820, actor);
        if mode.wrapping_sub(2) < 3 {
            if abi_call1!(0x800F_D920, actor) == 0 {
                platform::write_u32(actor + 0x2C4, 5);
            } else {
                platform::write_u32(actor + 0x2C4, 0x1A);
            }
            abi_call2!(0x8016_5780, actor + 0x294, 1);
            call_f32_u32x3(
                0x8016_56C0,
                platform::read_f32(crate::platform::rel(0x807C_F90C)),
                (actor + 0x294) as u32,
                1,
                (actor + 0x1B4) as u32,
            );
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_F908)),
                (actor + 0x1B4) as u32,
            );
            crate::platform::in_frame(crate::platform::rel(0x8078_5580u32), || fn_80785580(actor));
        } else if mode == 6 {
            if abi_call1!(0x800F_D880, actor) == 0 {
                platform::write_u32(actor + 0x2C4, 7);
            } else {
                platform::write_u32(actor + 0x2C4, 6);
            }
            crate::platform::in_frame(crate::platform::rel(0x8078_5580u32), || fn_80785580(actor));
        } else if mode == 5 || mode == 7 {
            abi_call2!(0x8016_5780, actor + 0x294, 1);
            call_f32_u32x3(
                0x8016_56C0,
                platform::read_f32(crate::platform::rel(0x807C_F90C)),
                (actor + 0x294) as u32,
                1,
                (actor + 0x1B4) as u32,
            );
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_F908)),
                (actor + 0x1B4) as u32,
            );
            platform::write_u32(actor + 0x2C4, 5);
            crate::platform::in_frame(crate::platform::rel(0x8078_5580u32), || fn_80785580(actor));
        } else if (mode == 0 || mode == 8) && abi_call1!(0x800F_D880, actor) == 0 {
            platform::write_u8(actor + 0x2C0, 1);
            abi_call2!(0x8016_5780, actor + 0x294, 1);
            call_f32_u32x3(
                0x8016_56C0,
                platform::read_f32(crate::platform::rel(0x807C_F90C)),
                (actor + 0x294) as u32,
                1,
                (actor + 0x1B4) as u32,
            );
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(actor + 0x1DC) - platform::read_f32(crate::platform::rel(0x807C_F90C)),
                (actor + 0x1B4) as u32,
            );
            crate::platform::in_frame(crate::platform::rel(0x8078_5580u32), || fn_80785580(actor));
        }
    }
    let state = platform::read_i32(actor + 0x2C4);
    if state >= 0 {
        abi_call5!(0x8010_16B0, scheduler, state, actor, 0, 200);
    }
    fn_80785120(actor);
}

/// Clears the `cobToride` sound/effect timer.
///
/// # Original
/// - Ghidra: `FUN_80785120` at `0x80785120` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785120_FUN_80785120.c`
///
/// # Arguments
/// * `actor` - any object with the door layout.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the word at `+0x2BC` (700 decimal in the export).
///
/// # Safety
/// `actor` must be readable/writable at `+0x2BC`.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn fn_80785120(actor: usize) {
    platform::write_u32(actor + 0x2BC, 0);
}

/// Binds and plays the `Koopa` door-open animation once.
///
/// # Original
/// - Ghidra: `FUN_80785580` at `0x80785580` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785580_FUN_80785580.c`
///
/// # Arguments
/// * `actor` - live `cobToride` object; one-shot flag `+0x2D4`, binding
///   `+0x2C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call it sets `+0x2D4`, resolves the `Koopa` pane through
/// `0x80168400`/`0x80164F00`, binds it and plays the `0x29D` animation.
///
/// # Safety
/// `actor` must have its `+0x1A8` model interface initialised.
///
/// # Confidence
/// medium - the one-shot flag, the `Koopa` string and the animation id are
/// literal; the pane-lookup calls are identified by argument shape.
pub unsafe fn fn_80785580(actor: usize) {
    if platform::read_u8(actor + 0x2D4) == 0 {
        platform::write_u8(actor + 0x2D4, 1);
        let tree = abi_call1!(0x8016_8400, actor + 0x1A8);
        let mut root = crate::platform::GuestLocal::new( tree);
        let pane = abi_call2!(0x8016_4F00, (root.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x8081_8C78u32));
        abi_call3!(0x8016_8230, actor + 0x1A8, pane, actor + 0x2C8);
        abi_call5!(
            0x800F_2A00,
            0x29D,
            actor,
            platform::read_u32(actor + 4),
            actor + 0x2C8,
            0
        );
    }
}

/// Spawns the `cobToride` door object through the generic factory.
///
/// # Original
/// - Ghidra: `FUN_80785600` at `0x80785600` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785600_FUN_80785600.c`
///
/// # Arguments
/// * `value` - forwarded to [`fn_80785640`] as its `open` flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Asks `0x80162D50` for a `0x280`-byte object and configures it.
///
/// # Safety
/// The factory must be able to allocate `0x280` bytes.
///
/// # Confidence
/// high - the factory id, the size class and the forwarding call are literal.
pub unsafe fn fn_80785600(value: u32) {
    let door = abi_call2!(0x8016_2D50, 0x280, 0);
    platform::in_frame(crate::platform::rel(0x8078_5640u32), || {
        fn_80785640(door as usize, value);
    });
}

/// Positions and starts the spawned `cobToride` door object.
///
/// # Original
/// - Ghidra: `FUN_80785640` at `0x80785640` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785640_FUN_80785640.c`
///
/// # Arguments
/// * `door` - object returned by the `0x280` factory.
/// * `open` - non-zero plays the `0x49` door sound.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes scale/rotation at `+0x25C`, may emit sound `0x49` and always starts
/// the `cobToride` animation `0x29` through `0x80103310`.
///
/// # Safety
/// `door` must be a live `cobToride` object.
///
/// # Confidence
/// medium - the sound ids, animation id and string are literal; the
/// `0x80168FE0`/`0x801680E0` pair is identified as a transform write by shape.
pub unsafe fn fn_80785640(door: usize, open: u32) {
    call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_F908)), (door + 0x25C) as u32);
    call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_F90C)), (door + 0x25C) as u32);
    if open != 0 {
        abi_call4!(
            0x8010_5240,
            platform::read_u32(0x8042_A27C),
            0x49,
            door + 0xAC,
            1
        );
    }
    abi_call6!(
        0x8010_3310,
        platform::read_u32(0x8042_A26C),
        0x29,
        door + 0x1A8,
        crate::platform::rel(0x8081_8B30u32),
        0,
        0
    );
}

/// Reports whether the current stage may spawn a `cobToride` door.
///
/// Returns 1 when the world byte at `0x8042A24D` is not `7`, or when the
/// stage check `0x800FAE40(7, 0x25)` succeeds.
///
/// # Original
/// - Ghidra: `FUN_807856e0` at `0x807856E0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807856e0_FUN_807856e0.c`
///
/// # Arguments
/// None. The C declares one unused argument; no call site reads it.
///
/// # Returns
/// 1 when spawning is allowed, 0 otherwise.
///
/// # Side effects
/// None beyond the stage query.
///
/// # Safety
/// The global world byte must be initialised.
///
/// # Confidence
/// high - the two conditions are literal.
pub unsafe fn fn_807856e0() -> u32 {
    if platform::read_u8(0x8042_A24D) != 7 {
        return 1;
    }
    (abi_call2!(0x800F_AE40, 7, 0x25) == 0) as u32
}
