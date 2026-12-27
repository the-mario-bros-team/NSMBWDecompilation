//! `daJrFloorFireMgr_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806a8560Entry};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaJrFloorFireMgr};
use crate::game::layouts::{DaJrFloorFireMgrExisting, DaJrFloorFireMgrSpawned, FBase};
use crate::game::layouts::{DaJrFloorFireMgrOut};


/// Constructs the actor whose class vtable is `0x807F3508`.
///
/// Shares the two interface groups and the class-vtable layout of
/// [`da_floor_jr_c_mgr_da_floor_jr_c_mgr_c`], but stops after the second wrapper: this class has no
/// `0x807EDF98`/`0x807EDF48` helper blocks.
///
/// # Original
/// `FUN_806A8640`, `0x806A8640`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8640_FUN_806a8640.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064110` and `0x8015FC90` twice; writes `+0x60`,
/// `+0x394..+0x3EC` and `+0x410`.
///
/// # Safety
/// `actor` must point to a whole writable object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - every store and both interface wrappers are explicit; the class
/// identity is `// unknown:`.
pub unsafe fn construct_jr_floor_fire_mgr_806a8640(actor: usize) {
    // observed: 0x802DCD60 supplies `this`; omitted.
    abi_call1!(0x8006_4110, actor);
    DaJrFloorFireMgr::at(actor).set_unk_394(crate::platform::rel(0x807E_DFE8));
    platform::write_u32(actor + DBase::OFFSET_VPTR, 0x8030_EBB8);
    DaJrFloorFireMgr::at(actor).set_unk_398(crate::platform::rel(0x807E_E058));
    DaJrFloorFireMgr::at(actor).set_unk_39c(crate::platform::rel(0x807D_1018));
    DaJrFloorFireMgr::at(actor).set_unk_3a0(crate::platform::rel(0x807E_E088));
    DaJrFloorFireMgr::at(actor).set_unk_3a4(crate::platform::rel(0x807E_E0A0));
    DaJrFloorFireMgr::at(actor).set_unk_3a8(actor as u32);
    DaJrFloorFireMgr::at(actor).set_unk_3ac(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3B0,
        actor + DaJrFloorFireMgr::OFFSET_UNK_39C,
        actor + DaJrFloorFireMgr::OFFSET_UNK_3A0,
        0x8037_7A04
    );

    DaJrFloorFireMgr::at(actor).set_unk_3d4(crate::platform::rel(0x807E_E058));
    DaJrFloorFireMgr::at(actor).set_unk_398(crate::platform::rel(0x807E_E028));
    DaJrFloorFireMgr::at(actor).set_unk_3d8(crate::platform::rel(0x807D_1018));
    DaJrFloorFireMgr::at(actor).set_unk_3dc(crate::platform::rel(0x807E_E088));
    DaJrFloorFireMgr::at(actor).set_unk_3e0(crate::platform::rel(0x807E_E0A0));
    DaJrFloorFireMgr::at(actor).set_unk_3e4(actor as u32);
    DaJrFloorFireMgr::at(actor).set_unk_3e8(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3EC,
        actor + DaJrFloorFireMgr::OFFSET_UNK_3D8,
        actor + DaJrFloorFireMgr::OFFSET_UNK_3DC,
        0x8037_7A04
    );

    DaJrFloorFireMgr::at(actor).set_unk_3d4(crate::platform::rel(0x807E_E028));
    DaJrFloorFireMgr::at(actor).set_unk_410((actor + DaJrFloorFireMgr::OFFSET_UNK_398) as u32);
    DaJrFloorFireMgr::at(actor).set_unk_394(crate::platform::rel(0x807E_DFA8));
    platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_3508));
    // observed: 0x802DCDAC is a compiler save/restore thunk; omitted.
}

/// Allocates `0x5F0` bytes and forwards to [`construct_jr_floor_fire_mgr_806a8640`].
///
/// # Original
/// `FUN_806A8560`, `0x806a8560`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8560_FUN_806a8560.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls [`construct_jr_floor_fire_mgr_806a8640`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`construct_jr_floor_fire_mgr_806a8640`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn class_init_806a8560() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5F0) as usize;
    if actor != 0 {
        // observed: the C drops the `this` argument of 0x806A8640.
        crate::platform::in_frame(crate::platform::rel(0x806A_8640u32), || construct_jr_floor_fire_mgr_806a8640(actor));
    }
    actor
}

/// Spawns or refreshes the child in one of the owner's 56 slot handles.
///
/// The owner arrives in `r3` and the source record in `r4`.
/// [`map_x_to_slot_index_806a8a40`] maps the source X to a slot index
/// `0..0x37`; the handle at `owner + 0x428 + index * 4` is resolved through
/// `0x80162D00`. A missing child is spawned with profile `0x135`, its `+0x774`
/// and `+0x77C` words become `slot` (incoming `r5`), and the new handle is
/// stored back; an existing child only copies `+0x77C` into `+0x774`.
///
/// # Original
/// - Ghidra: `FUN_806a8980` at `0x806A8980` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8980_FUN_806a8980.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3`/`mr r28,r4`/`mr r29,r5` right after it are the owner,
///   the source record and the slot, and the epilogue `bl` was being passed
///   `handle`, which is simply the routine's `r3` return.
///
/// # Arguments
/// * `owner` - owner actor, incoming `r3`; 56 slot handles at `+0x428`.
/// * `source` - source record, incoming `r4`; forwarded to [`map_x_to_slot_index_806a8a40`].
/// * `slot` - value written to the child's `+0x774` and `+0x77C`.
///
/// # Returns
/// The surviving child handle, or `0` when the source maps to no slot.
///
/// # Side effects
/// One slot lookup, possibly one actor spawn through `0x80064610` with the
/// 40-byte record filled by `0x806A8AA0`, and two child stores.
///
/// # Safety
/// The owner's slot array must be readable and the spawned actor writable.
///
/// # Confidence
/// medium - the slot arithmetic, the profile id and the two child stores are
/// literal; the two arguments of `0x806A8A40` are dropped by the
/// export and are supplied as `(owner, source)` from the sibling call in
/// `0x806A8AA0`, and the meaning of `slot` stays `// unknown:`.
pub unsafe fn spawn_or_refresh_slot_child_806a8980(owner: usize, source: usize, slot: u32) -> u32 {
    let index = map_x_to_slot_index_806a8a40(owner, source) as i32;
    let mut handle = 0u32;
    if index >= 0 {
        let entry = owner + index as usize * 4 + 0x428;
        let current = ActUnk806a8560Entry::at(entry as usize).unk_0();
        let existing = abi_call1!(0x8016_2D00, current) as usize;
        if existing == 0 {
            // observed: `r1 + 8`, filled by 0x806A8AA0 (three floats);
            // 0x80064610 keeps its address in `0x80429D98`.
            let params = FBase::at(owner).params() & 1;
            let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
            abi_call3!(
                crate::platform::rel(0x806A_8AA0),
                record.as_mut_ptr() as u32,
                owner,
                source
            );
            let spawned = abi_call5!(
                0x8006_4610,
                0x135,
                params,
                record.as_mut_ptr() as u32,
                0,
                0
            ) as usize;
            DaJrFloorFireMgrSpawned::at(spawned).set_unk_77c(slot);
            DaJrFloorFireMgrSpawned::at(spawned).set_unk_774(slot);
            handle = platform::read_u32(spawned);
            ActUnk806a8560Entry::at(entry as usize).set_unk_0(handle);
        } else {
            DaJrFloorFireMgrExisting::at(existing).set_unk_774(DaJrFloorFireMgrExisting::at(existing).unk_77c());
            handle = current;
        }
    }
    handle
}

/// Maps a world X coordinate to one of the 56 child slots.
///
/// `+0x424` is the per-slot width; the index is
/// `(x - (width * DAT_807CA4D0 + (+0x414 - DAT_807CA4D4))) / width`, truncated
/// toward zero. Anything outside `0..0x37` becomes `-1`.
///
/// # Original
/// - Ghidra: `FUN_806a8a40` at `0x806A8A40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8a40_FUN_806a8a40.c`
///
/// # Arguments
/// * `owner` - the owner; width `+0x424`, origin `+0x414`.
/// * `position` - address of the X coordinate (`float`).
///
/// # Returns
/// The slot index `0..0x37`, or `-1` when out of range.
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be readable and `position` must point at a readable `f32`.
///
/// # Confidence
/// high - the arithmetic, the `0x37` bound and the `-1` sentinel are literal;
/// only the two `DAT_807CA4Cx` offsets stay `// unknown:`.
pub unsafe fn map_x_to_slot_index_806a8a40(owner: usize, position: usize) -> i32 {
    let scale = DaJrFloorFireMgr::at(owner).unk_424();
    let base = scale * platform::read_f32(crate::platform::rel(0x807C_A4D0))
        + (DaJrFloorFireMgr::at(owner).unk_414() - platform::read_f32(crate::platform::rel(0x807C_A4D4)));
    let index = crate::rel_fill::fctiwz((platform::read_f32(position) - base) / scale) as i32;
    if index < 0 || index > 0x37 {
        -1
    } else {
        index
    }
}

/// Builds an aim point 224 units above an actor plus a counted forward advance.
///
/// Computes `0.5 * owner[+0x424] + (owner[+0x414] - 224)`, adds
/// `owner[+0x424] * count` where `count` comes from [`map_x_to_slot_index_806a8a40`], and stores
/// the resulting three-float point (`x`, `owner[+0x420]`, `5500.0`).
///
/// # Original
/// - Ghidra: `FUN_806a8aa0` at `0x806A8AA0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8aa0_FUN_806a8aa0.c`
///
/// # Arguments
/// * `out` - destination for three `f32` values.
/// * `owner` - actor supplying `+0x414`, `+0x420` and `+0x424`.
/// * `position` - second argument of [`map_x_to_slot_index_806a8a40`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]` and calls [`map_x_to_slot_index_806a8a40`].
///
/// # Safety
/// `out` must be writable for three floats and `owner` must be a live actor.
///
/// # Confidence
/// medium - every operand is literal; the multiply at `0x806A8B1C` is read as a
/// multiply by the integer count, which is the only reading under which the
/// `0x43300000` ladder has a consumer (see the note at the site).
pub unsafe fn compute_slot_spawn_position_806a8aa0(out: usize, owner: usize, position: usize) {
    let forward = DaJrFloorFireMgr::at(owner).unk_424();
    // observed: f2 = 0.5 * f3, f0 = f1 - 224.0, f31 = f2 + f0.
    let base = forward * 0.5 + (DaJrFloorFireMgr::at(owner).unk_414() - 224.0);

    let count = map_x_to_slot_index_806a8a40(owner, position);
    // observed: `xoris`/`lis 0x4330`/`lfd`/`fsubs` - count -> f32.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u32 as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_A4C8));

    // inferred: `fmuls f1,f1,f2` multiplies the forward scalar by the integer
    // count; the register-class mismatch is inherited from the export.
    platform::write_f32(out, base + forward * converted as f32);
    DaJrFloorFireMgrOut::at(out).set_unk_4(DaJrFloorFireMgr::at(owner).unk_420());
    DaJrFloorFireMgrOut::at(out).set_unk_8(5500.0); // observed: 0x807CA4D8
}

/// Destroys one registered `daJrFloorFire_c` state object of vtable `0x807F3858`.
///
/// # Original
/// - Ghidra: `FUN_806a93d0` at `0x806A93D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a93d0_FUN_806a93d0.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the guard, teardown and free test are literal. Class attribution is
/// inferred from the `daJrFloorFire_c::StateID_Burn`/`StateID_Vanish` names at
/// `0x807F3810`/`0x807F3830` preceding this vtable.
pub unsafe fn destruct_and_free_when_flagged_806a93d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806a95b0` at `0x806A95B0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a95b0_FUN_806a95b0.c`
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the two strings through `0x802E1C40` (find `':'`) and `0x802E1AB4`
/// (compare).
///
/// # Safety
/// Both strings must be NUL-terminated; the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - instruction-for-instruction identical to [`compare_name_suffix_80699190`] (only the
/// `bl` displacements differ).
pub unsafe fn compare_object_name_suffix_806a95b0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    abi_call2!(0x802E_1AB4, (object_separator as usize) + 1, tail) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a9670` at `0x806A9670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9670_FUN_806a9670.c`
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
pub unsafe fn call_interface_slot_18_806a9670(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a96a0` at `0x806A96A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a96a0_FUN_806a96a0.c`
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
pub unsafe fn call_interface_slot_24_806a96a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
