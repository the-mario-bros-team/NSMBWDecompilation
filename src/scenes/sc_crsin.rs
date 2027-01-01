//! `dScCrsin_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ScCrsinActorArray, ScCrsinThisArray};
use crate::game::bases::*;
use crate::game::layouts::{DScCrsin, DScene, FBase};
use crate::game::layouts::{DInfo};
use crate::game::layouts::{DCdFile};
use crate::game::layouts::{ScCrsinPlayer};
use crate::game::layouts::{ScCrsinSlot};
use crate::game::layouts::{ScCrsinRecord};
use crate::game::layouts::{ScCrsinSoundRecord};
use crate::game::layouts::{UirScCrsinGlobal};
use crate::game::layouts::{UirScCrsinSlot2};
use crate::game::layouts::{UirScCrsinHead};
use crate::game::layouts::{UirScCrsinNode};
use crate::game::layouts::{UirScCrsinFirst};
use crate::game::layouts::{UirScCrsinManager};
use crate::game::layouts::{UirScCrsinManager2};
use crate::game::layouts::{UirScCrsinSecond};
use crate::game::layouts::{ScCrsinRow8};
use crate::game::layouts::{ScCrsinPlayerBase};


/// Constructs the object whose class vtable is `0x8081EEB8`.
///
/// # Original
/// `FUN_807B1700`, `0x807B1700`, 256 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b1700_FUN_807b1700.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x800E19B0`, `0x8015FC90`, `0x800C8950`, `0x8015F600` and
/// `0x8016F640`; writes `+0x60`, `+0x70..+0x88`, `+0x3BC`, ten main.dol words
/// at `0x80374188..0x803741AC`, and the global `0x8042A1B4`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn construct_sc_crsin_scene_807b1700(actor: usize) -> usize {
    let crsin = DScCrsin::at(actor);
    let scene_base = DScene::at(actor);
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_EEB8));
    crsin.set_layout_vtable(crate::platform::rel(0x8081_EF38));
    crsin.set_unk_78(crate::platform::rel(0x807D_1018));
    crsin.set_unk_7c(crate::platform::rel(0x8081_EF68));
    crsin.set_unk_80(crate::platform::rel(0x8081_EF80));
    crsin.set_unk_84(actor as u32);
    crsin.set_unk_88(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_3CA8u32)
    );
    crsin.set_layout_vtable(crate::platform::rel(0x8081_EF08));
    abi_call1!(0x800C_8950, actor + 0xB0);
    // unknown: 0x8015F600 constructs a fixed callback table at +0x3BC.
    abi_call3!(0x8015_F600, actor + 0x3BC, crate::platform::rel(0x8081_EE48u32), 3);

    // observed: ten consecutive mode words in main.dol are all set to 0x0E.
    platform::write_u32(0x8037_4188, 0x0E);
    platform::write_u32(0x8037_418C, 0x0E);
    platform::write_u32(0x8037_4190, 0x0E);
    platform::write_u32(0x8037_4194, 0x0E);
    platform::write_u32(0x8037_4198, 0x0E);
    platform::write_u32(0x8037_419C, 0x0E);
    platform::write_u32(0x8037_41A0, 0x0E);
    platform::write_u32(0x8037_41A4, 0x0E);
    platform::write_u32(0x8037_41A8, 0x0E);
    platform::write_u32(0x8037_41AC, 0x0E);

    scene_base.set_unk_70((actor + 0x3BC) as u32);
    platform::write_u32(0x8042_A1B4, actor as u32);
    abi_call1!(0x8016_F640, 10);
    actor
}

// ---------------------------------------------------------------------------
// Course-in screen members, game-over helpers and startup tails (0x807B)
// ---------------------------------------------------------------------------
//
// The `0x807B1800..0x807B2ED0` run belongs to the course-in screen whose state
// table is [`register_sc_crsin_states_807b3140`] and whose constructor is [`construct_sc_crsin_scene_807b1700`]: every body
// works on `this` with the NW4R layout at `+0x74`, the four-player presence
// bytes at `+0x3C4..+0x3C7` and the stage/timer words at `+0x390`/`+0x391`/
// `+0x3B4`/`+0x3B8`. The layout dispatches transitions through its own vtable
// slot `+0x18`, called here as `vmethod1(layout, 0x18, descriptor)`.

/// Releases one heap object when the free flag is positive.
///
/// # Original
/// - Ghidra: `FUN_807b1800` at `0x807b1800` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1800_FUN_807b1800.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value calls the release routine.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(obj)` when `obj != 0` and `free > 0`.
///
/// # Safety
/// `obj` must be null or a live heap block owned by this object.
///
/// # Confidence
/// medium - the guard and the return are literal, but the export prints the
/// release call without arguments; the object pointer is passed by the sibling
/// [`destroy_member_then_free_when_flagged_807b1880`] and by the other `0x802B9280` call sites in this file.
pub unsafe fn free_object_when_flagged_807b1800(obj: usize, free: i32) -> usize {
    if obj != 0 && free > 0 {
        abi_call1!(0x802B_9280, obj);
    }
    obj
}

/// Releases one heap object when the free flag is positive (second variant).
///
/// # Original
/// - Ghidra: `FUN_807b1840` at `0x807b1840` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1840_FUN_807b1840.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value calls the release routine.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(obj)` when `obj != 0` and `free > 0`.
///
/// # Safety
/// `obj` must be null or a live heap block owned by this object.
///
/// # Confidence
/// medium - same shape as [`free_object_when_flagged_807b1800`]; the release argument is dropped by
/// the export and restored from the sibling call sites.
pub unsafe fn free_object_when_flagged_807b1840(obj: usize, free: i32) -> usize {
    if obj != 0 && free > 0 {
        abi_call1!(0x802B_9280, obj);
    }
    obj
}

/// Destroys a heap object with an embedded `0x18`-byte sub-object.
///
/// # Original
/// - Ghidra: `FUN_807b1880` at `0x807b1880` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1880_FUN_807b1880.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(obj + 0x18, 0)` and, when `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live object whose `+0x18` sub-object is registered.
///
/// # Confidence
/// high - both guards, the `+0x18` base and the release are literal. The export
/// also tests `obj + 0x18 != 0`, which is implied by `obj != 0`.
pub unsafe fn destroy_member_then_free_when_flagged_807b1880(obj: usize, free: i32) -> usize {
    if obj != 0 {
        abi_call2!(0x8015_F9F0, obj + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

/// Destroys a second heap object with an embedded `0x18`-byte sub-object.
///
/// # Original
/// - Ghidra: `FUN_807b18e0` at `0x807b18e0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b18e0_FUN_807b18e0.c`
///
/// # Arguments
/// * `obj` - allocated object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(obj + 0x18, 0)` and, when `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live object whose `+0x18` sub-object is registered.
///
/// # Confidence
/// high - identical to [`destroy_member_then_free_when_flagged_807b1880`]; only the entry address differs.
pub unsafe fn destroy_member_then_free_when_flagged_807b18e0(obj: usize, free: i32) -> usize {
    if obj != 0 {
        abi_call2!(0x8015_F9F0, obj + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

/// Advances the course-in actor while it is armed and reports its existence.
///
/// # Original
/// - Ghidra: `FUN_807b1af0` at `0x807b1af0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1af0_FUN_807b1af0.c`
///
/// # Arguments
/// * `actor` - the course-in screen object.
///
/// # Returns
/// The export's `(-value | value) >> 31` fold, i.e. 1 when `0x800E1BE0`
/// returns non-zero and 0 when it returns zero.
///
/// # Side effects
/// When `0x80600510` returns 0 and the armed byte at `+0x390` is set, decrements
/// the countdown at `+0x3B4` (if non-zero), calls `0x800C9560(actor + 0xB0)`,
/// then invokes the virtual `+0x10` slot of the object at `+0xB0` with
/// `this = actor + 0xB0`.
///
/// # Safety
/// `actor` must be a live course-in object and the `+0xB0` member must have a
/// valid vtable.
///
/// # Confidence
/// medium - every guard, offset and the fold are literal; the roles of
/// `0x80600510` (pause check) and `0x800E1BE0` (liveness query) are `// inferred:`
/// from the `0x80600510` guard used by neighbouring bodies.
pub unsafe fn advance_course_in_actor_807b1af0(actor: usize) -> u32 {
    let crsin = DScCrsin::at(actor);
    let paused = call0_ret(crate::platform::rel(0x8060_0510));
    if paused == 0 && crsin.unk_390() != 0 {
        let countdown = crsin.countdown();
        if countdown != 0 {
            crsin.set_countdown(countdown - 1);
        }
        abi_call1!(0x800C_9560, actor + 0xB0);
        // observed: `(**(code **)(*(int *)(param_1 + 0xb8) + 0x10))(param_1 + 0xb0)`.
        let vtable = ptr_at(actor + 0xB8);
        abi_call1!(ptr_at(vtable + 0x10), actor + 0xB0);
    }
    let value = abi_call1!(0x800E_1BE0, actor);
    (value.wrapping_neg() | value) >> 31
}

/// Mounts every stage archive and selects the player set.
///
/// # Original
/// - Ghidra: `FUN_807b1c20` at `0x807b1c20` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1c20_FUN_807b1c20.c`
///
/// # Arguments
/// None; the counts come from the main.dol player tables.
///
/// # Returns
/// `1` when the archive list and the object/texture name lists were accepted,
/// `0` on the first rejected entry or rejected count query.
///
/// # Side effects
/// Calls `0x800934D0`/`0x80093170`/`0x800931B0` once per archive id (first the
/// literal `2` when `0x8042A220` is set, then each id of the `0x80374188` table),
/// then `0x80101F50`, `0x8005FFB0`, `0x801020F0`. On success it appends the
/// `0x8042A210` names from `0x80373DC8` and the `0x8042A20C` names from
/// `0x80373D88` to the resource manager at `0x8042A038 + 4`, and calls
/// `0x8008EBE0`.
///
/// # Safety
/// The main.dol player tables and the resource manager must be initialised.
///
/// # Confidence
/// medium - every call, table address and bound is literal; the meaning of the
/// `0x800934D0`/`0x80093170`/`0x800931B0` triple (archive open probe) and of
/// `0x800DF130` (name append) is `// inferred:` from the sibling bodies
/// [`sc_crsin_execute_state_init_stage_proc`] and [`sc_crsin_execute_state_create_replay_heap_proc`].
pub unsafe fn mount_stage_archives_807b1c20() -> u32 {
    if platform::read_u32(0x8042_A220) != 0 {
        abi_call1!(0x8009_34D0, 2);
        if abi_call1!(0x8009_3170, 2) == 0 {
            return 0;
        }
        if abi_call1!(0x8009_31B0, 2) == 0 {
            return 0;
        }
    }

    let mut index = 0i32;
    let mut entry = 0x8037_4188usize;
    loop {
        if platform::read_i32(0x8042_A218) <= index {
            break;
        }
        let id = platform::read_u32(entry);
        abi_call1!(0x8009_34D0, id);
        if abi_call1!(0x8009_3170, id) == 0 {
            return 0;
        }
        if abi_call1!(0x8009_31B0, id) == 0 {
            return 0;
        }
        entry += 4;
        index += 1;
    }

    call0_ret(0x8010_1F50);
    let players = call0_ret(0x8005_FFB0);
    // srawi sign-extends the player count after xori.
    let flipped = players ^ 1;
    let folded = ((flipped as i32) >> 1).wrapping_sub((flipped & players) as i32);
    if folded < 0 {
        abi_call1!(0x8009_34D0, 0);
        if abi_call1!(0x8009_3170, 0) == 0 {
            return 0;
        }
        if abi_call1!(0x8009_31B0, 0) == 0 {
            return 0;
        }
    }

    if call0_ret(0x8010_20F0) == 0 {
        return 0;
    }
    let manager = platform::read_u32(0x8042_A038) as usize;
    abi_call2!(0x800D_F130, manager + 4, 0x8037_3D7C);

    let mut name = 0x8037_3DC8usize;
    let mut i = 0i32;
    while i < platform::read_i32(0x8042_A210) {
        abi_call2!(0x800D_F130, manager + 4, platform::read_u32(name));
        name += 4;
        i += 1;
    }
    call0_ret(0x8010_1DC0);

    let mut texture = 0x8037_3D88usize;
    let mut j = 0i32;
    while j < platform::read_i32(0x8042_A20C) {
        abi_call2!(0x800D_F130, manager + 4, platform::read_u32(texture));
        texture += 4;
        j += 1;
    }
    call0_ret(0x8010_1CE0);
    call0_ret(0x8008_EBE0);
    1
}

/// Reports whether the `env` movie scene object still owns a layout.
///
/// # Original
/// - Ghidra: `FUN_807b1ee0` at `0x807b1ee0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1ee0_FUN_807b1ee0.c`
///
/// # Arguments
/// None; the resource manager pointer is read from `0x8042A038`.
///
/// # Returns
/// `value.leading_zeros() >> 5`, i.e. `1` when `0x800DF4E0(manager + 4)`
/// returns zero and `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8042A038` must hold a live resource manager.
///
/// # Confidence
/// high - the pointer chain and the `countLeadingZeros >> 5` fold are literal.
pub unsafe fn sc_crsin_is_done_loading() -> u32 {
    let manager = platform::read_u32(0x8042_A038) as usize;
    abi_call1!(0x800D_F4E0, manager + 4).leading_zeros() >> 5
}

/// Restores the `Stage` path in the resource manager and plays the stage-in
/// transition.
///
/// # Original
/// - Ghidra: `FUN_807b1f40` at `0x807b1f40` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1f40_FUN_807b1f40.c`
///
/// # Arguments
/// * `actor` - the course-in screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DF840(manager, "Stage" @ 0x8081EE54, 0x80373D7C, 0)` and then the
/// layout's `+0x18` slot with descriptor `0x80833CE8`.
///
/// # Safety
/// The resource manager at `0x8042A038` and the layout at `actor + 0x74` must be
/// live.
///
/// # Confidence
/// high - the manager pointer, both constants and the virtual call are literal.
pub unsafe fn sc_crsin_execute_state_init_stage_proc(actor: usize) {
    abi_call4!(
        0x800D_F840,
        platform::read_u32(0x8042_A038),
        crate::platform::rel(0x8081_EE54u32),
        0x8037_3D7C,
        0
    );
    vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3CE8));
}

/// Plays the stage-in transition when the layout still exists.
///
/// # Original
/// - Ghidra: `FUN_807b1fe0` at `0x807b1fe0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b1fe0_FUN_807b1fe0.c`
///
/// # Arguments
/// * `actor` - the course-in screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When [`sc_crsin_is_done_loading`] reports the layout is present, calls the layout's
/// `+0x18` slot with descriptor `0x80833D28`.
///
/// # Safety
/// The layout at `actor + 0x74` must be live when the query returns 1.
///
/// # Confidence
/// high - the query, the guard and the descriptor are literal.
pub unsafe fn sc_crsin_execute_state_res_wait_proc(actor: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x807B_1EE0u32), || sc_crsin_is_done_loading()) != 0 {
        vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3D28));
    }
}

/// Reloads the movie archive list and publishes the active player count.
///
/// # Original
/// - Ghidra: `FUN_807b22e0` at `0x807b22e0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b22e0_FUN_807b22e0.c`
///
/// # Arguments
/// * `actor` - the course-in screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008EB20(0x80377C48)` and `0x8008EC40(0x80429E98)`. When the first
/// `0x3B0`-byte player record has a non-zero `+0x2C` field, stores the byte at
/// `record->+0x0C -> +0x12` in `0x8042A220` and the non-zero test of
/// `record->+0x0C -> +0x0C` in `0x8042A21F`. Finally plays descriptor
/// `0x80833D68`.
///
/// # Safety
/// The main.dol player records and the layout at `actor + 0x74` must be live.
///
/// # Confidence
/// medium - all offsets and stores are literal; the player-table role of
/// `0x80429E98` is `// inferred:` from its use in [`sc_crsin_execute_state_effect_res_wait_proc`].
pub unsafe fn sc_crsin_execute_state_load_course_proc(actor: usize) {
    abi_call1!(0x8008_EB20, platform::read_u32(0x8037_7C48));
    abi_call1!(0x8008_EC40, platform::read_u32(0x8042_9E98));
    let mut slot = platform::read_u32(0x8042_9E98) as usize;
    let slot_view = ScCrsinSlot::at(slot);
    if slot_view.unk_2c() == 0 {
        slot = 0;
    }
    if slot != 0 {
        let record = ScCrsinSlot::at(slot).unk_c() as usize;
        let record_view = ScCrsinRecord::at(record);
        platform::write_u32(0x8042_A220, record_view.unk_12() as u32);
        platform::write_u8(0x8042_A21F, (record_view.unk_c() != 0) as u8);
    }
    vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3D68));
}

/// Creates the heap for the title screen's recorded demo plays (four of them).
///
/// # Original
/// - Ghidra: `FUN_807b29a0` at `0x807b29a0` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b29a0_FUN_807b29a0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r31,r3` is the incoming object.
///
/// # Arguments
/// * `actor` - the course-in screen object, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the stage byte `0x80315B97` bit 0 is set, probes the four per-player
/// archive names built by `0x801024A0` from template `0x80373D7C` and stores a
/// `1` in `this + 0x3C4 + i` for each that `0x8016B410` accepts. When the stage
/// id `0x80315B98` is 0 it probes player 1 and sets/clears bit 2 of the global
/// word `0x80429F80`. Finally selects descriptor `0x80833EA8`, `0x80833E68`
/// or clears `0x80315B98` and `0x8042A224` before replaying `0x80833EA8`.
///
/// # Safety
/// The layout at `this + 0x74` and the main.dol archive tables must be live.
///
/// # Confidence
/// medium - the probe loop, the bit mask and the three descriptors are literal;
/// the meaning of the `0x3C4` bytes (player joined) is `// inferred:` from
/// [`sc_crsin_initialize_state_effect_res_wait_proc`] and [`sc_crsin_execute_state_replay_res_wait_proc`] which test the same array.
pub unsafe fn sc_crsin_execute_state_create_replay_heap_proc(actor: usize) {
    let crsin = DScCrsin::at(actor);
    let mut path = crate::platform::GuestLocal::new( [0u32; 14]); // observed: the export reserves 0x38 bytes.

    if platform::read_u8(0x8031_5B97) & 1 != 0 {
        let mut player = 0i32;
        while player < 4 {
            abi_call5!(
                0x8010_24A0,
                path.as_mut_ptr() as u32,
                0x8037_3D7C,
                platform::read_u32(0x8031_5B98),
                platform::read_u8(0x8031_5B94) as u32,
                player
            );
            if abi_call1!(0x8016_B410, path.as_ptr() as u32) != 0 {
                ScCrsinActorArray::at(actor).set_unk_3c4(player as usize, 1);
            }
            player += 1;
        }
    }

    if platform::read_u32(0x8031_5B98) == 0 {
        abi_call5!(
            0x8010_24A0,
            path.as_mut_ptr() as u32,
            0x8037_3D7C,
            1,
            platform::read_u8(0x8031_5B94) as u32,
            0
        );
        let present = abi_call1!(0x8016_B410, path.as_ptr() as u32);
        let mut flags = platform::read_u32(0x8042_9F80) & !4u32;
        if present != 0 {
            flags = platform::read_u32(0x8042_9F80) | 4;
        }
        // observed 0x807B2A24: the `0x807B2A68` store is inside the
        // `0x80315B98 == 0` arm; the other path skips it entirely.
        platform::write_u32(0x8042_9F80, flags);
    }

    if platform::read_u8(0x8031_5B97) & 1 == 0 {
        vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3EA8));
    } else if platform::read_u8(crsin.player_present_addr() as usize) == 0 {
        platform::write_u32(0x8031_5B98, 0);
        platform::write_u8(0x8042_A224, 0);
        vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3EA8));
    } else {
        vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3E68));
    }
}

/// Maps every placed object kind to its effect index for all four players.
///
/// # Original
/// - Ghidra: `FUN_807b2b10` at `0x807b2b10` (540 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b2b10_FUN_807b2b10.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). Neither takes nor returns an
///   argument: the image never reads `r3` (the first instruction after the
///   save is `li r29,0`), so the signature stays argument-free.
///
/// # Arguments
/// None; the four player records start at the main.dol table `0x80429E98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four `0x3B0`-stride player records whose `+0x2C` field is
/// non-zero, walks the object array at `+0x28` (count at `+0x98`, four-byte
/// records) and calls `0x80101F00(index)` for each kind id. The id-to-index
/// mapping is the flattened jump table in the export.
///
/// # Safety
/// The main.dol player records and their object arrays must be live.
///
/// # Confidence
/// medium - every id and index in the mapping is literal. The export folds the
/// `0xD2 < id && 0x14F < id` test inside an enclosing `id < 0x151` guard, so it
/// can only match `0x150`; the reconstruction keeps that printed behaviour
/// rather than assuming a wider range.
pub unsafe fn sc_crsin_initialize_state_effect_res_wait_proc() {
    let mut slot = 0i32;
    loop {
        let base = platform::read_u32(0x8042_9E98) as usize + slot as usize * 0x3B0;
        let mut player = base;
        if (DCdFile::at(base as usize).areas() as i32) == 0 {
            player = 0;
        }
        if player != 0 {
            let count = ScCrsinPlayerBase::at(player).unk_98();
            if count != 0 {
                let mut record = ScCrsinPlayerBase::at(player).unk_28() as usize;
                let mut i = 0i32;
                while i < count {
                    let kind = platform::read_u16(record);
                    match kind {
                        0x16C => {
                            abi_call1!(0x8010_1F00, 4);
                        }
                        0x151 | 0x174 => {
                            abi_call1!(0x8010_1F00, 6);
                        }
                        0xC0 | 0xBD => {
                            abi_call1!(0x8010_1F00, 3);
                        }
                        0xD3 => {
                            abi_call1!(0x8010_1F00, 0x0B);
                        }
                        0x150 => {
                            abi_call1!(0x8010_1F00, 5);
                        }
                        0x15B => {
                            abi_call1!(0x8010_1F00, 4);
                        }
                        0x158 | 0x15D => {
                            abi_call1!(0x8010_1F00, 8);
                        }
                        0x154 | 0x17D => {
                            abi_call1!(0x8010_1F00, 7);
                        }
                        0x15C | 0x16D => {
                            abi_call1!(0x8010_1F00, 9);
                        }
                        0x17F => {
                            abi_call1!(0x8010_1F00, 10);
                        }
                        0x177 => {
                            abi_call1!(0x8010_1F00, 5);
                        }
                        0x195 | 0x196 | 0x198 => {
                            abi_call1!(0x8010_1F00, 0x0B);
                        }
                        0x1A3 => {
                            abi_call1!(0x8010_1F00, 0x0C);
                        }
                        0x188 => {
                            abi_call1!(0x8010_1F00, 3);
                            abi_call1!(0x8010_1F00, 4);
                            abi_call1!(0x8010_1F00, 6);
                        }
                        // observed: 0x197 matches no arm in the export.
                        _ => {}
                    }
                    record += 4;
                    i += 1;
                }
            }
        }
        slot += 1;
        if slot > 3 {
            break;
        }
    }
}

/// Re-opens every mounted stage archive and the two fixed player archives.
///
/// # Original
/// - Ghidra: `FUN_807b2d40` at `0x807b2d40` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b2d40_FUN_807b2d40.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r25,r3` is the incoming object, read only at the tail
///   (`lwz r12,116(r25)`).
///
/// # Arguments
/// * `actor` - the archive-screen object, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the `0x8042A218` ids, probes `0x80092FD0` and `0x800930A0` with
/// `0x8042A44C` and hands both results to `0x80093440`; any failure jumps to the
/// common exit. Archive `2` is handled when `0x8042A220` is set and archive `0`
/// when `0x8005FFB0` does not report a single player. Plays descriptor
/// `0x80833EE8`.
///
/// # Safety
/// The main.dol archive table must be live and the layout at `actor + 0x74` must
/// have a valid vtable.
///
/// # Confidence
/// medium - the loop, the short-circuit probes and the descriptor are literal;
/// `0x80092FD0`/`0x800930A0` (archive open and size probe) is `// inferred:`
/// from [`open_and_size_movie_archive_807b4cd0`], which uses the same triple for archive `0xD`.
pub unsafe fn sc_crsin_execute_state_effect_res_wait_proc(actor: usize) {
    let mut i = 0i32;
    while i < platform::read_i32(0x8042_A218) {
        let id = platform::read_u32(0x8037_4188 + i as usize * 4);
        let opened = abi_call3!(0x8009_2FD0, id, 0, platform::read_u32(0x8042_A44C));
        let sized = if opened == 0 {
            0
        } else {
            abi_call3!(0x8009_30A0, id, 0, platform::read_u32(0x8042_A44C))
        };
        if opened == 0 || sized == 0 {
            return;
        }
        abi_call3!(0x8009_3440, id, opened, sized);
        i += 1;
    }

    if platform::read_u32(0x8042_A220) != 0 {
        let opened = abi_call3!(0x8009_2FD0, 2, 0, platform::read_u32(0x8042_A44C));
        let sized = if opened == 0 {
            0
        } else {
            abi_call3!(0x8009_30A0, 2, 0, platform::read_u32(0x8042_A44C))
        };
        if opened == 0 || sized == 0 {
            return;
        }
        abi_call3!(0x8009_3440, 2, opened, sized);
    }

    if call0_ret(0x8005_FFB0) != 1 {
        let opened = abi_call3!(0x8009_2FD0, 0, 0, platform::read_u32(0x8042_A44C));
        let sized = if opened == 0 {
            0
        } else {
            abi_call3!(0x8009_30A0, 0, 0, platform::read_u32(0x8042_A44C))
        };
        if opened == 0 || sized == 0 {
            return;
        }
        abi_call3!(0x8009_3440, 0, opened, sized);
    }

    vmethod1(actor + 0x74, 0x18, crate::platform::rel(0x8083_3EE8));
}

/// Starts the course-in timer when the screen is idle and no player is active.
///
/// # Original
/// - Ghidra: `FUN_807b2ed0` at `0x807b2ed0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b2ed0_FUN_807b2ed0.c`
///
/// # Arguments
/// * `actor` - the course-in screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E37D0(0, actor + 4)` only when all of these hold: `+0x391` is
/// clear, `0x80600510` returns 0, the byte at `0x8042A2D8 + 0xB8E` is clear, and
/// either `+0x3B8` is 0 or the active player's `+0x1C` word has a bit of
/// `0x0F0F` set.
///
/// # Safety
/// `actor` must be live and the main.dol player table readable.
///
/// # Confidence
/// high - all four guards, the mask and the call arguments are literal.
pub unsafe fn sc_crsin_execute_state_disp_end_check(actor: usize) {
    let crsin = DScCrsin::at(actor);
    let fbase = FBase::at(actor);
    if crsin.unk_391() != 0 {
        return;
    }
    if call0_ret(crate::platform::rel(0x8060_0510)) != 0 {
        return;
    }
    let global = platform::read_u32(0x8042_A2D8) as usize;
    let global_fields = UirScCrsinGlobal::at(global);
    if global_fields.unk_b8e() != 0 {
        return;
    }
    if (crsin.unk_3b8() as i32) != 0 {
        let player = platform::read_u32(0x8042_9F50) as usize
            + platform::read_u32(0x8042_A464) as usize * 4
            + 4;
        let slot = platform::read_u32(player) as usize;
        let slot_fields = UirScCrsinSlot2::at(slot);
        if slot_fields.unk_1c() & 0x0F0F == 0 {
            return;
        }
    }
    abi_call2!(0x800E_37D0, 0, fbase.params());
}

/// Registers the `Object`/`Mario` layout entry and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807b15d0` at `0x807B15D0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b15d0_FUN_807b15d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One `0x800DF7D0` registration with the manager at `0x8042A038`, the
/// `Object` string `0x8081EE38`, the Mario pointer table `0x8081EDAC`, id
/// `0x23` and a zero flag.
///
/// # Safety
/// The main.dol manager and both strings must be live.
///
/// # Confidence
/// medium - every argument is literal; the callee's contract is inferred from
/// the `Object` string and the Mario pointer table.
pub unsafe fn sc_crsin_load_default_object_res_phase() -> u32 {
    abi_call5!(
        0x800D_F7D0,
        platform::read_u32(0x8042_A038),
        crate::platform::rel(0x8081_EE38u32),
        crate::platform::rel(0x8081_EDACu32),
        0x23,
        0
    );
    1
}

/// Applies the boss/character row selected by the manager word to the audio
/// layer and the four entry tables.
///
/// The pair `+4` (row nibble and row byte) comes from the actor word unless
/// `[0x80429F7C] + 0xAF4` is non-negative, in which case the manager's `+0x22`
/// and `+0x23` bytes win. The selected entry's `+0xD` byte chooses the audio
/// bank; the four `0x3B0`-byte entries then push their `0x18`-byte records into
/// `0x8006A750` before the pane virtual `+0x74[0x18]` runs.
///
/// # Original
/// - Ghidra: `FUN_807b23b0` at `0x807B23B0` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b23b0_FUN_807b23b0.c`
///
/// # Arguments
/// * `this` - row actor; packed row word `+4`, pane object `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the audio helpers `0x8006A240`, `0x8006A260`, `0x8019D470`,
/// `0x8006A730`, `0x8006A6F0` and `0x8006A750`, and the pane virtual slot
/// `+0x74[0x18]` with `0x80833DA8`.
///
/// # Safety
/// `this`, `[0x80429F7C]` and `[0x80429E98]` must be live; the entry tables are
/// read with the documented `0x3B0` stride.
///
/// # Confidence
/// medium - every offset, nibble and call argument is literal; the meanings of
/// the row nibble and the audio-bank byte are inferred from their consumers.
pub unsafe fn sc_crsin_execute_state_init_sound_proc(this: usize) {
    let crsin = DScCrsin::at(this);
    let fbase = FBase::at(this);
    let packed = fbase.params();
    let mut table_index = (packed >> 8) & 0xF;
    let mut row = packed & 0xFF;

    let manager = platform::read_u32(0x8042_9F7C) as usize;
    if (DInfo::at(manager).unk_af4() as i32) >= 0 {
        table_index = DInfo::at(manager).unk_22() as u32;
        row = DInfo::at(manager).unk_23() as u32;
    }

    let mut entry = platform::read_u32(0x8042_9E98) as usize + table_index as usize * 0x3B0;
    if DCdFile::at(entry as usize).areas() == 0 {
        entry = 0;
    }
    if row == 0xFF {
        let head = DCdFile::at(entry as usize).unk_c() as usize;
        let head_fields = UirScCrsinHead::at(head);
        row = head_fields.unk_10() as u32;
    }

    let record = abi_call2!(0x8008_E3D0, entry, row) as usize;
    let sound_view = ScCrsinSoundRecord::at(record);
    let bank = abi_call2!(
        0x8008_E5C0,
        entry,
        sound_view.unk_d() as u32
    );
    abi_call1!(0x8006_A240, bank & 0xFF);
    let layer = abi_call2!(
        0x8008_E5F0,
        entry,
        sound_view.unk_d() as u32
    );
    abi_call1!(0x8006_A260, layer & 0xF);
    abi_call2!(
        0x8019_D470,
        platform::read_u32(0x8042_A4A8),
        (layer & 0xFF) >> 4
    );
    let handle = call0_ret(0x8006_A250);
    abi_call2!(0x8006_A730, handle, 0);
    platform::call0(0x8006_A6F0);

    for index in 0..4usize {
        let mut table =
            platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
        if DCdFile::at(table as usize).areas() == 0 {
            table = 0;
        }
        if table != 0 {
            let mut node = DCdFile::at(table as usize).areas() as usize;
            if node != 0 {
                // observed: the count `+0x9C` is loaded again for every test.
                let mut walked = 0u32;
                while walked < DCdFile::at(table as usize).unk_9c() {
                    abi_call1!(0x8006_A750, UirScCrsinNode::at(node).unk_16());
                    node += 0x18;
                    walked += 1;
                }
            }
        }
    }

    let vtable = crsin.layout_vtable() as usize;
    abi_call2!(ptr_at(vtable + 0x18), this + 0x74, crate::platform::rel(0x8083_3DA8u32));
}

/// Applies the player-slot mode table and refreshes the pane row.
///
/// When `0x807B1EE0` reports non-zero, a `[0x80315B98] == 2` build writes the
/// fixed sixteen-word mode table; otherwise, when `0x8042A21F` is set, the two
/// slot pairs are rebuilt from the `[0x8042A028]` manager table. The pane
/// virtual `+0x74[0x18]` then runs with `0x80833E28`.
///
/// # Original
/// - Ghidra: `FUN_807b27a0` at `0x807B27A0` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b27a0_FUN_807b27a0.c`
///
/// # Arguments
/// * `this` - pane owner; only `+0x74` is read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x80354E50..0x80354E8C` mode globals, sets `+0x54` on the two
/// slot managers and calls the pane virtual slot.
///
/// # Safety
/// `[0x8042A028]` must be the player-manager base; the `0x80354E90` table must
/// hold five readable words per slot index. `0x807B1EE0` is unclaimed.
///
/// # Confidence
/// medium - every global, index and comparison is literal; the two mode branches
/// are reproduced from the raw words, including the `+0x54` byte stores.
pub unsafe fn sc_crsin_execute_state_res_wait_proc2(this: usize) {
    let crsin = DScCrsin::at(this);
    if call0_ret(crate::platform::rel(0x807B_1EE0)) != 0 {
        if platform::read_i32(0x8031_5B98) == 2 {
            platform::write_u32(0x8035_4E70, 1);
            platform::write_u32(0x8035_4E80, 0);
            platform::write_u32(0x8035_4E74, 1);
            platform::write_u32(0x8035_4E84, 0);
            platform::write_u32(0x8035_4E7C, 1);
            platform::write_u32(0x8035_4E8C, 0);
            platform::write_u32(0x8035_4E50, 1);
            platform::write_u32(0x8035_4E60, 0);
            platform::write_u32(0x8035_4E54, 1);
            platform::write_u32(0x8035_4E64, 1);
            platform::write_u32(0x8035_4E58, 1);
            platform::write_u32(0x8035_4E68, 3);
            platform::write_u32(0x8035_4E5C, 1);
            platform::write_u32(0x8035_4E6C, 2);
            platform::write_u32(0x8035_4E78, 1);
            platform::write_u32(0x8035_4E88, 0);
        } else if platform::read_u8(0x8042_A21F) != 0 {
            let managers = platform::read_u32(0x8042_A028) as usize;
            for slot in 0..2usize {
                let first = 0x8035_4E50 + slot * 8;
                let first_fields = UirScCrsinFirst::at(first);
                let second = 0x8035_4E60 + slot * 8;
                let second_fields = UirScCrsinSecond::at(second);
                first_fields.set_unk_0(1);
                let manager = ScCrsinRow8::at(managers + slot * 8).unk_4() as usize;
                let manager_fields = UirScCrsinManager::at(manager);
                manager_fields.set_unk_54(1);
                let index = second_fields.unk_0() as usize;
                platform::write_u32(0x8035_4E70 + index * 4, 1);
                if platform::read_i32(0x8035_4E90 + index * 4) < 5 {
                    platform::write_i32(0x8035_4E90 + index * 4, 5);
                }
                first_fields.set_unk_4(1);
                platform::write_u32(0x8035_4E80 + index * 4, 0);
                let manager = ScCrsinRow8::at(managers + slot * 8).unk_8() as usize;
                let manager_fields_2 = UirScCrsinManager2::at(manager);
                manager_fields_2.set_unk_54(1);
                let index = second_fields.unk_4() as usize;
                platform::write_u32(0x8035_4E70 + index * 4, 1);
                if platform::read_i32(0x8035_4E90 + index * 4) < 5 {
                    platform::write_i32(0x8035_4E90 + index * 4, 5);
                }
                platform::write_u32(0x8035_4E80 + index * 4, 0);
            }
        }
        let vtable = crsin.layout_vtable() as usize;
        abi_call2!(ptr_at(vtable + 0x18), this + 0x74, crate::platform::rel(0x8083_3E28u32));
    }
}

/// Rebuilds the player-link arrays, then replays a layout descriptor.
///
/// When the stage byte `0x80315B97` has bit 0 set, probes each joined player's
/// archive through `0x801024A0` and returns early on a probe failure. Then it
/// walks the four `0x803741D0` player pointers, detaches each, records the
/// `+0xBC` id in the `0x80354E60` order table, publishes the `+0xC0`/`+0xC4`
/// words and the constant `5`, swaps a displaced id between slots and clears the
/// `0x80354EA0` scratch word. Finally it clears `0x80429CC0` and sends the
/// `0x80833EA8` descriptor to virtual `+0x18` of `this + 0x74`.
///
/// # Original
/// - Ghidra: `FUN_807b2050` at `0x807B2050` (620 bytes) - TSV extent only; the
///   reachable body is 624 bytes because the final `blr` falls outside it.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b2050_FUN_807b2050.c`
///
/// # Arguments
/// * `this` - the owner (entry `r3`, preserved by the `0x802DCD4C` prologue, so
///   Ghidra prints no parameter); joined flags `+0x3C4`, interface object
///   `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `0x80354E50..0x80354EA0`, `0x80429CC0` and the `0x80429F7C+0x380`
/// byte, and calls the layout descriptor on `this + 0x74`.
///
/// # Safety
/// `this` must be live, the four `0x803741D0` entries readable, and the id at
/// each player's `+0xBC` either negative or in `0..4`.
///
/// # Confidence
/// medium - every store, loop bound and constant is literal; the four
/// collision arms are the compiler-unrolled form of the id swap.
pub unsafe fn sc_crsin_execute_state_replay_res_wait_proc(this: usize) {
    if (platform::read_u8(0x8031_5B97) & 1) != 0 {
        for i in 0..4usize {
            if ScCrsinThisArray::at(this).unk_3c4(i as usize) != 0 {
                let slot = 0x8037_41D0 + i * 4;
                if platform::read_u32(slot) == 0 {
                    // `_DAT_80377C48` is the contents of the builder data cell.
                    abi_call2!(0x8010_1FF0, platform::read_u32(0x8037_7C48), i as u32);
                }
                let object = platform::read_u32(slot);
                let mut name = crate::platform::GuestLocal::new( [0u8; 0x38]);
                abi_call5!(
                    0x8010_24A0,
                    name.as_mut_ptr() as u32,
                    0x8037_3D7C,
                    platform::read_u32(0x8031_5B90 + 8),
                    platform::read_u8(0x8031_5B90 + 4) as u32,
                    i as u32,
                );
                let probe = abi_call3!(
                    0x800D_DEA0,
                    object,
                    platform::read_u32(0x8042_A22C),
                    name.as_mut_ptr() as u32,
                );
                if probe == 0 {
                    // The original jumps to the `__restgprlr_17` tail here.
                    return;
                }
            }
        }
    }

    for i in 0..4usize {
        let player = platform::read_u32(0x8037_41D0 + i * 4) as usize;
        let player_view = ScCrsinPlayer::at(player);
        if player == 0 {
            platform::write_u32(0x8035_4E50 + i * 4, 0);
        } else {
            abi_call1!(0x800D_DF00, player);
            if i == 0 {
                abi_call1!(0x800B_2EB0, player_view.unk_b0());
                let record = platform::read_u32(0x8042_9F7C) as usize;
                let flag = if player_view.unk_cd() != 0 { 1u8 } else { 0 };
                DInfo::at(record).set_unk_380(flag);
            }
            let new_id = player_view.unk_bc();
            if new_id < 0 {
                platform::write_u32(0x8035_4E50 + i * 4, 0);
            } else {
                let old = platform::read_u32(0x8035_4E60 + i * 4);
                platform::write_u32(0x8035_4E50 + i * 4, 1);
                platform::write_u32(0x8035_4E60 + i * 4, new_id as u32);
                let index = new_id as usize;
                platform::write_u32(0x8035_4E70 + index * 4, player_view.unk_c0());
                platform::write_u32(0x8035_4E80 + index * 4, player_view.unk_c4());
                platform::write_u32(0x8035_4E90 + index * 4, 5);
                // observed: the four arms are an unrolled swap. The first other
                // slot that already held `new_id` takes the displaced `old` id.
                for j in 0..4usize {
                    if j != i && platform::read_u32(0x8035_4E60 + j * 4) == new_id as u32 {
                        platform::write_u32(0x8035_4E60 + j * 4, old);
                        break;
                    }
                }
            }
        }
        let current = platform::read_u32(0x8035_4E60 + i * 4) as usize;
        platform::write_u32(0x8035_4EA0 + current * 4, 0);
    }

    platform::write_u32(0x8042_9CC0, 0);
    let object = this + 0x74;
    vmethod1(object, 0x18, crate::platform::rel(0x8083_3EA8));
}

/// Lists the files the areas of a course name, and requests the `Stage/Texture`
/// and `Object` groups.
///
/// For every live group record it appends the four 32-byte archive names, adds
/// `"rail"` for the four `Pa3_` rail archives, walks the group's `u16` id list
/// against the `0x8031A834` name registry, and finally issues the two
/// `dres_mng` requests and hands the name object `0x80833DE8` to the `+0x74`
/// interface.
///
/// # Original
/// - Ghidra: `FUN_807b2550` at `0x807B2550` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b2550_FUN_807b2550.c`
///
/// # Arguments
/// * `this` - object whose `+0x74` interface takes the final name object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Appends up to `4 * (4 + 1 + list)` strings to the two name arrays, then
/// issues the two `0x800DF7D0` requests and one `+0x74` slot call.
///
/// # Safety
/// The group table `0x80429E98`, the name arrays `0x80373D88`/`0x80373DC8`,
/// their count cells and the registry `0x8031A834` must be initialised; every
/// live group record must have a readable name block and `u16` list.
///
/// # Confidence
/// medium - all four strings, the four `Pa3_` compares, the two requests, the
/// registry walk and every constant are literal; the *contents* of the registry
/// and of the group table are runtime data and stay address-named.
pub unsafe fn sc_crsin_execute_state_init_stage_proc2(this: usize) {
    // unknown: 0x8042A038 is the dres resource manager; 0x80429E98 points at the
    // four `0x3B0`-byte group records.
    let manager = platform::read_u32(0x8042_A038);

    for index in 0..4usize {
        let record = platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
        if DCdFile::at(record).areas() == 0 {
            continue;
        }

        let names = DCdFile::at(record).unk_8() as usize;
        for offset in [0x00usize, 0x20, 0x40, 0x60] {
            if platform::read_u8(names + offset) != 0 {
                // observed: 0x802E19F8 is `strncpy` with a 0x20 bound; the copy
                // goes to the Stage/Texture collector 0x80101C60.
                let mut slot = crate::platform::GuestLocal::new( [0u8; 0x20]);
                abi_call3!(
                    0x802E_19F8,
                    slot.as_mut_ptr() as u32,
                    (names + offset) as u32,
                    0x20
                );
                abi_call1!(0x8010_1C60, slot.as_mut_ptr() as u32);
            }
        }

        // observed: 0x802E1AB4 is `strcmp`; the four rail archives also pull the
        // "rail" object name (0x8081EEA0).
        let last = names + 0x60;
        if abi_call2!(0x802E_1AB4, last, crate::platform::rel(0x8081_EE5Cu32)) == 0
            || abi_call2!(0x802E_1AB4, last, crate::platform::rel(0x8081_EE68u32)) == 0
            || abi_call2!(0x802E_1AB4, last, crate::platform::rel(0x8081_EE78u32)) == 0
            || abi_call2!(0x802E_1AB4, last, crate::platform::rel(0x8081_EE88u32)) == 0
        {
            abi_call1!(0x8010_1D40, crate::platform::rel(0x8081_EEA0u32));
        }

        let count = DCdFile::at(record).unk_98();
        if count != 0 {
            let mut list = DCdFile::at(record).unk_28() as usize;
            for _ in 0..count {
                let id = platform::read_u16(list) as usize;
                // observed: 0x8031A834 holds pointers to `NULL`-terminated
                // `const char*` arrays (for example {"kuribo","wing"}).
                let mut entry = platform::read_u32(0x8031_A834 + id * 4) as usize;
                if entry != 0 {
                    while platform::read_u32(entry) != 0 {
                        abi_call1!(0x8010_1D40, platform::read_u32(entry));
                        entry += 4;
                    }
                }
                list += 4;
            }
        }
    }

    // observed: the two requests use the Stage/Texture and Object name arrays.
    abi_call5!(
        0x800D_F7D0,
        manager,
        crate::platform::rel(0x8081_EEA8u32),
        0x8037_3D88,
        platform::read_u32(0x8042_A20C),
        0
    );
    abi_call5!(
        0x800D_F7D0,
        manager,
        crate::platform::rel(0x8081_EE38u32),
        0x8037_3DC8,
        platform::read_u32(0x8042_A210),
        0
    );
    vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3DE8));
}


/// Registers the ten `dScCrsin_c` state descriptors.
///
/// The course-in scene runs an alternating stage/resource/effect sequence:
/// `initStageProc`, `resWaitProc`, `loadCourseProc`, `initSoundProc`, the
/// second stage/resource pair, the replay heap and resource waits and
/// `DispEndCheck`. All use the shared state vtable `0x8081F2F8` and the
/// destructor [`destroy_sc_crsin_state_807b38f0`].
///
/// The prelude calls `0x8015F600` to register a two-entry table at
/// `0x80833C90` from the function-pointer table `0x8081EE40`.
///
/// # Original
/// `FUN_807b3140`, `0x807B3140`, 1,968 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b3140_FUN_807b3140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 10 0x30-byte descriptors from `0x80833CA8` through
/// `0x80833EE8` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all ten state strings, the parameter blocks, the prelude
/// call and the shared vtable are explicit.
pub unsafe fn register_sc_crsin_states_807b3140() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    // unknown: 0x8015F600 registers a two-entry name/context table at
    // 0x80833C90 from the pointer table 0x8081EE40.
    abi_call3!(0x8015_F600, crate::platform::rel(0x8083_3C90u32), crate::platform::rel(0x8081_EE40u32), 2);
    register_state_desc(
        crate::platform::rel(0x8083_3CA8),
        crate::platform::rel(0x8081_F180), // dScCrsin_c::StateID_initStageProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F018),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3C98),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3CE8),
        crate::platform::rel(0x8081_F1A8), // dScCrsin_c::StateID_resWaitProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F03C),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3CD8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3D28),
        crate::platform::rel(0x8081_F1C8), // dScCrsin_c::StateID_loadCourseProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F060),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3D18),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3D68),
        crate::platform::rel(0x8081_F1EC), // dScCrsin_c::StateID_initSoundProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F084),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3D58),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3DA8),
        crate::platform::rel(0x8081_F210), // dScCrsin_c::StateID_initStageProc2
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F0A8),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3D98),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3DE8),
        crate::platform::rel(0x8081_F234), // dScCrsin_c::StateID_resWaitProc2
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F0CC),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3DD8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3E28),
        crate::platform::rel(0x8081_F258), // dScCrsin_c::StateID_createReplayHeapProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F0F0),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3E18),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3E68),
        crate::platform::rel(0x8081_F284), // dScCrsin_c::StateID_replayResWaitProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F114),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3E58),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3EA8),
        crate::platform::rel(0x8081_F2AC), // dScCrsin_c::StateID_effectResWaitProc
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F138),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3E98),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3EE8),
        crate::platform::rel(0x8081_F2D4), // dScCrsin_c::StateID_DispEndCheck
        crate::platform::rel(0x8081_F2F8),
        crate::platform::rel(0x8081_F15C),
        crate::platform::rel(0x807B_38F0),
        crate::platform::rel(0x8083_3ED8),
    );
}

/// Destroys one registered `dScCrsin_c` state object.
///
/// # Original
/// `FUN_807b38f0`, `0x807B38F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807b38f0_FUN_807b38f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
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
pub unsafe fn destroy_sc_crsin_state_807b38f0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_807b30e0` at `0x807B30E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b30e0_FUN_807b30e0.c`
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
/// - Ghidra: `FUN_807b30e0` at `0x807B30E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b30e0_FUN_807b30e0.c`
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
pub unsafe fn call_interface_slot_18_807b30e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807b3110` at `0x807B3110` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3110_FUN_807b3110.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807b3110` at `0x807B3110` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b3110_FUN_807b3110.c`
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
pub unsafe fn call_interface_slot_c_807b3110(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
