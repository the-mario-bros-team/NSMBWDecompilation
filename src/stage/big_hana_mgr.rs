//! `daBigHanaMgr_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DBg, DaBigHanaMgr, FBase, MVec3, SBigHanaQueueS, SBigHanaSlotS, SCourseLaneMgrS, SSpawnRequestS, SSpriteRecordS, SStageInfoS, SStageObjectS};
use crate::game::bases::*;


/// Dispatches state `0x808286A0` when a higher player exists.
///
/// # Original
/// `FUN_80651910`, `0x80651910`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/80651910_FUN_80651910.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`da_big_hana_mgr_c_class_init`]. Ghidra lost this
///   argument on the call to [`big_hana_mgr_any_player_above`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`big_hana_mgr_any_player_above`] and dispatches through `+0x394`.
///
/// # Safety
/// `actor` and its interface vtable must be valid.
///
/// # Confidence
/// medium - the call and dispatch are explicit; the lost argument is inferred
/// from the callee's body.
pub unsafe fn da_big_hana_mgr_execute_state_wait(actor: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x8065_17C0u32), || big_hana_mgr_any_player_above(actor)) != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_86A0));
    }
}

/// Resets the 40-record global spawn ring, then re-registers the actor.
///
/// # Original
/// - Ghidra: `FUN_80651990` at `0x80651990` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651990_FUN_80651990.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x3D0` descriptor selects the sprite record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the owner's `+0x168` is zero, clears the ring count at `0x80828430`
/// and the two spawn words of each 12-byte record at `0x80828438`; then calls
/// [`crate::game::stage::actor_replace_cached_ref_168`] and `0x800D90C0` with the descriptor's
/// low byte.
///
/// # Safety
/// The scene pointer at `0x80429F10` must be initialised; `actor` must be live.
///
/// # Confidence
/// medium - the guard, the stores and the ring arithmetic are literal; the
/// role of `0x800A7640` is `// inferred:` from its body, which swaps the
/// cached actor at `owner + 0x168` after refreshing the previous one.
pub unsafe fn da_big_hana_mgr_initialize_state_waki(actor: usize) {
    // observed: 0x80429F10 holds a pointer to the scene/owner object; it is
    // written as `param_1 + 0x32C` in FUN_807B73D0.
    let owner = platform::read_u32(0x8042_9F10) as usize;

    if SCourseLaneMgrS::at(owner as usize).unk_168() == 0 {
        platform::write_u32(crate::platform::rel(0x8082_8430), 0);
        // 40 records of three words starting at +8. The C clears the first two
        // words of each record; the third (the record's height) is untouched.
        for index in 0..40usize {
            let record = crate::platform::rel(0x8082_8438) + index * 12;
            SBigHanaSlotS::at(record).set_unk_0(0xFFFF_FFFF);
            SBigHanaSlotS::at(record as usize).set_id_b(0xFFFF_FFFF);
        }
    }

    // [`crate::game::stage::actor_replace_cached_ref_168`]: stores the actor at `owner + 0x168`
    // after arming the previously cached one.
    abi_call2!(0x800A_7640, owner, actor);
    abi_call1!(0x800D_90C0, crate::game::layouts::DaBigHanaMgr::at(actor as usize).unk_3d0() & 0xFF);
}

/// Consumes the head of the 40-entry pending-effect queue and spawns the actor
/// it describes.
///
/// # Original
/// - Ghidra: `FUN_80651a60` at `0x80651A60` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651a60_FUN_80651a60.c`
///
/// # Arguments
/// * `this` - the spawner; byte/halfword of the queue entry, spawn handle
///   `+0x3D8` and the `+0xAC` position block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the queue count at `0x80828430` is positive and the visibility probe
/// returns true, the head entry's two words are packed into a 12-byte
/// descriptor and the 40-entry table at `0x80828438` is compacted, its last
/// entry marked with two `-1` words and the count decremented. Then
/// `0x806514D0` builds the actor and `0x80651830` binds its sprite.
///
/// # Safety
/// The queue block `0x80828430..0x80828610` must be writable and the actor and
/// stage tables reachable. The original's 20-byte frame slot at `r1+0x14` is
/// not initialised; the visibility probe's `0x80651640` writes its first three
/// floats (the spawn position), and the same slot goes to the factory. This
/// translation uses that slot itself.
///
/// # Confidence
/// medium - the queue layout (count at `+0`, 40 twelve-byte entries at `+8`
/// whose first two words are shifted while the third word of each slot stays
/// put), the `-1` words at `+0x1DC`/`+0x1E0` that clear the last entry's first
/// two words, the descriptor word
/// `0x807E5408` and both callees are literal; the entry field roles are
/// inferred from [`big_hana_mgr_create_actor_from_sprite`].
pub unsafe fn da_big_hana_mgr_execute_state_waki(this: usize) {
    let queue = crate::platform::rel(0x8082_8430usize);

    // observed: `0 < *(int*)0x80828430`.
    if SBigHanaQueueS::at(queue).unk_0() <= 0 {
        return;
    }
    // observed: `addi r4,r1,0x14` (0x80651A88): the uninitialised 20-byte
    // frame slot, which 0x80651640 (through big_hana_mgr_probe_vertical_extent) fills with three
    // floats when it accepts; the factory below gets the same slot.
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0u32; 5]);
    let scratch_ptr = scratch.as_mut_ptr() as usize;
    if !platform::in_frame(crate::platform::rel(0x8065_15B0u32), || big_hana_mgr_probe_vertical_extent(this, scratch_ptr)) {
        return;
    }

    // observed: descriptor = { 0x807E5408, -1, -1 }.
    let mut descriptor = crate::platform::GuestLocal::new( [crate::platform::rel(0x807E_5408u32), 0xFFFF_FFFF, 0xFFFF_FFFF]);

    if SBigHanaQueueS::at(queue).unk_0() > 0 {
        // observed: the head entry's two words replace the -1 placeholders.
        descriptor[1] = SBigHanaQueueS::at(queue as usize).unk_8();
        descriptor[2] = SBigHanaQueueS::at(queue as usize).unk_c();

        // observed: five outer blocks of `0x54` bytes (seven 12-byte entries
        // each); within a block the first two words of every entry are copied
        // from the next entry one slot up.
        let mut block = queue;
        for _ in 0..5 {
            for slot in 0..7usize {
                let dest = block + 8 + 12 * slot;
                let src = block + 0x14 + 12 * slot;
                SBigHanaSlotS::at(dest).set_unk_0(SBigHanaSlotS::at(src).unk_0());
                SBigHanaSlotS::at(dest as usize).set_id_b(SBigHanaSlotS::at(src as usize).id_b());
            }
            block += 0x54;
        }
        // observed: the tail covers entries 35..39 - four are shifted and the
        // last one is cleared below.
        for slot in 0..4usize {
            let dest = queue + SBigHanaQueueS::OFFSET_UNK_C * (35 + slot) + 8;
            let src = queue + SBigHanaQueueS::OFFSET_UNK_C * (36 + slot) + 8;
            SBigHanaSlotS::at(dest).set_unk_0(SBigHanaSlotS::at(src).unk_0());
            SBigHanaSlotS::at(dest as usize).set_id_b(SBigHanaSlotS::at(src as usize).id_b());
        }

        // observed: clear the last entry's word pair and shrink the count.
        let count = SBigHanaQueueS::at(queue).unk_0();
        SBigHanaQueueS::at(queue as usize).set_reset_a(0xFFFF_FFFF);
        SBigHanaQueueS::at(queue as usize).set_reset_b(0xFFFF_FFFF);
        SBigHanaQueueS::at(queue).set_unk_0(count - 1);
    }

    // observed: `addi r4,r1,0x14` (0x80651BF0): the slot filled above.
    let created = crate::platform::in_frame(crate::platform::rel(0x8065_14D0u32), || big_hana_mgr_create_actor_from_sprite(this, scratch.as_mut_ptr() as usize, descriptor.as_ptr() as usize));
    crate::game::layouts::DaBigHanaMgr::at(this as usize).set_unk_3d8(created);
    crate::platform::in_frame(crate::platform::rel(0x8065_1830u32), || big_hana_mgr_compute_scaled_float(this, descriptor.as_ptr() as usize));
}


/// Allocates and constructs the `0x3E0`-byte object used by the handlers below.
///
/// The shared base constructor `0x80066FC0` installs the `+0x394` interface
/// vtable and the `+0x3AC` helper. This function then overwrites `+0x60` with
/// the derived vtable `0x807E5328`, seeds the float threshold at `+0x3D4` from
/// `0x807C8758`, and clears `+0x3D8`.
///
/// # Original
/// `FUN_80651390`, `0x80651390`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/80651390_FUN_80651390.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` if the allocator failed.
///
/// # Side effects
/// Allocates `0x3E0` bytes through `0x801628C0`, runs the base constructor, and
/// writes three class fields.
///
/// # Safety
/// The allocator and base constructor must be callable. The class identity is
/// unknown: the object is **not** the `daBigShell` actor, whose model loader
/// reaches `+0x4F4`.
///
/// # Confidence
/// high - allocation size, vtable, and field stores are explicit; only the
/// class name is unknown.
pub unsafe fn da_big_hana_mgr_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3E0) as usize;
    if object == 0 {
        return 0;
    }

    // observed: Ghidra lost the `this` argument to 0x80066FC0; its body writes
    // the object's +0x394 interface vtable and +0x3AC helper.
    abi_call1!(0x8006_6FC0, object);

    platform::write_u32(object + DaBigHanaMgr::OFFSET_VPTR, crate::platform::rel(0x807E_5328));

    // observed: 0x807C8758 is a float constant; store its raw bits without
    // changing the value.
    crate::game::layouts::RecDaBigHanaMgrCClassInitObject::at(object as usize).set_unk_3d4( platform::read_u32(crate::platform::rel(0x807C_8758)));
    DaBigHanaMgr::at(object as usize).set_unk_3d8(0);

    object
}

/// Advances the object's state when the scene clock reaches a threshold.
///
/// The condition is `0x807C8758 <= scene[0x38] - camera[0x8FEA8]`. When true,
/// the actor's low flag nibble is copied to `+0x3D0` and state `0x80828620` is
/// dispatched; otherwise the generic teardown `0x80162510` runs.
///
/// # Original
/// `FUN_806513F0`, `0x806513F0`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806513f0_FUN_806513f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`da_big_hana_mgr_c_class_init`].
///
/// # Returns
/// `true` when the threshold condition held, matching the C's `bVar1`.
///
/// # Side effects
/// Reads the scene/camera pointers at `0x80429E00`/`0x80429DD0`, writes
/// `+0x3D0`, and either dispatches through `+0x394` or calls `0x80162510`.
///
/// # Safety
/// `actor`, the scene object, and the camera owner must be valid.
///
/// # Confidence
/// medium - the comparison is explicit; the clock source and the lost argument
/// to `0x80162510` are inferred from the surrounding code.
pub unsafe fn big_hana_mgr_advance_state_on_clock(actor: usize) -> bool {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let camera = platform::read_u32(0x8042_9DD0) as usize;

    let delta = DBg::at(scene).unk_38()
        - crate::game::layouts::RecBigHanaMgrAdvanceStateOnClockCamera::at(camera).unk_8fea8();
    // bge tests the cleared LT bit, including an unordered comparison.
    let expired = !(delta < platform::read_f32(crate::platform::rel(0x807C_8758)));

    if expired {
        crate::game::layouts::DaBigHanaMgr::at(actor as usize).set_unk_3d0(FBase::at(actor).params() & 0xF);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_8620));
    } else {
        // observed: the C shows `func_0x80162510();`; the teardown body needs
        // an object argument, so the actor is passed explicitly.
        abi_call1!(0x8016_2510, actor);
    }

    expired
}

/// Calls the object's interface virtual `+0x10` and returns the constant 1.
///
/// # Original
/// `FUN_80651470`, `0x80651470`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/80651470_FUN_80651470.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`da_big_hana_mgr_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Dispatches through the interface vtable at `+0x394`, slot `+0x10`.
///
/// # Safety
/// `actor + 0x394` must hold a valid vtable whose `+0x10` entry is a function
/// accepting `this = actor + 0x394`.
///
/// # Confidence
/// high - the call and the constant return are explicit.
pub unsafe fn big_hana_mgr_call_iface_virtual10(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    1
}

/// Creates a stage actor from a sprite record and returns its first word.
///
/// The sprite id is `descriptor[+4] & 0xFF`, looked up with `0x800D90C0`. The
/// stage object is `0x80429E98[stage_info[0x120E]]`, then the halfword at
/// `descriptor[+8] * 0x10 + stage[+0x3C] + sprite[+2] * 0x10 + 0x0C` selects
/// the actor resource. `0x80064610(0xAF, id, out, 0, 0)` builds it; the
/// function returns the created object's first word, or 0 on failure.
///
/// # Original
/// `FUN_806514D0`, `0x806514D0`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/806514d0_FUN_806514d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `param_1` - owning actor (unused in the visible body).
/// * `out` - 20-byte scratch/output buffer passed to `0x80064610`.
/// * `descriptor` - 12-byte record: name pointer at `+0`, byte id at `+4`,
///   table index at `+8`.
///
/// # Returns
/// The new actor's first word, or `0` when creation failed.
///
/// # Side effects
/// Calls the sprite lookup, the stage table, and the actor factory.
///
/// # Safety
/// The descriptor, stage tables, and sprite tables must be readable; when the
/// stage object's `+0x2C` is zero the C substitutes a null stage pointer and
/// still reads `+0x3C`, which is preserved.
///
/// # Confidence
/// medium - the table chain is explicit; the record roles are inferred from
/// `src/game/stage.rs` and `0x80651A60`.
pub unsafe fn big_hana_mgr_create_actor_from_sprite(param_1: usize, out: usize, descriptor: usize) -> u32 {
    let s_spawn_request_s = SSpawnRequestS::at(descriptor);
    let _ = param_1;

    // unknown: 0x800D90C0 maps a byte id to a sprite record; +2 is the sprite
    // index used by the caller-side table expression.
    let sprite = abi_call1!(0x800D_90C0, s_spawn_request_s.sprite_id() & 0xFF) as usize;

    let stage_index =
        SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if SStageObjectS::at(stage as usize).valid() == 0 {
        0
    } else {
        stage
    };

    let table = SStageObjectS::at(stage as usize).sprite_table() as usize
        + SSpriteRecordS::at(sprite as usize).table_index() as usize * 0x10
        + 0x0C;
    let resource = platform::read_u16(elem(
        table,
        s_spawn_request_s.param(),
        0x10,
    ));

    // unknown: 0x80064610 registers/builds an actor of type 0xAF from the
    // resource id; the last two arguments are zero in every caller here.
    let created = abi_call5!(0x8006_4610, 0xAF, resource, out, 0, 0);
    if created == 0 {
        0
    } else {
        platform::read_u32(created as usize)
    }
}

/// Probes the object's vertical extent against the current scene clock.
///
/// The function first calls the rejected paired-single routine `0x80651640`.
/// If that returns zero the answer is `false`. It then calls `0x80651590`; a
/// zero result means `true`, otherwise the object's `+0x3D4` float is compared
/// with `scene[0x38] + scene[0x40] - probe[0xAC]`.
///
/// # Original
/// `FUN_806515B0`, `0x806515B0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/806515b0_FUN_806515b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`da_big_hana_mgr_c_class_init`].
/// * `out` - three writable `f32` words, passed straight on to `0x80651640`
///   (its `out`), which fills them when it returns non-zero.
///
/// # Returns
/// The boolean described above.
///
/// # Side effects
/// Calls `0x80651640` and `0x80651590` by address and reads the scene floats.
///
/// # Safety
/// `actor` and the scene object must be valid and `out` must address three
/// writable floats. `0x80651590` is truncated in the export, so its non-zero
/// path is unknown.
///
/// # Confidence
/// medium - the comparison is explicit; both helper callees are address-only.
pub unsafe fn big_hana_mgr_probe_vertical_extent(actor: usize, out: usize) -> bool {
    // unknown: 0x80651640 is the rejected paired-single reconstruction; it
    // uses its return value as a boolean. The original passes r3 = actor and
    // its own entry r4 (`out`) through (0x806515C4).
    if abi_call2!(crate::platform::rel(0x8065_1640), actor, out) == 0 {
        return false;
    }

    // partial: 0x80651590 returns 0 when actor[+0x3D8] is zero; the non-zero
    // path hits `halt_baddata()` in the export.
    let probe = abi_call1!(crate::platform::rel(0x8065_1590), actor) as usize;
    if probe == 0 {
        return true;
    }

    let scene = platform::read_u32(0x8042_9E00) as usize;
    let limit = DBg::at(scene as usize).unk_38() + DBg::at(scene as usize).unk_40();
    crate::game::layouts::DaBigHanaMgr::at(actor as usize).unk_3d4() <= limit - DBaseActor::at(probe as usize).pos().x()
}

/// Returns whether any of the four players is above `actor` on the `+0xAC` axis.
///
/// The loop probes indices 0..3 through `0x8005F900`. A null player is skipped;
/// a player whose `+0xAC` float is greater than the actor's makes the result
/// `1`. If all four are absent or lower, the result is `0`.
///
/// # Original
/// `FUN_806517C0`, `0x806517C0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806517c0_FUN_806517c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - object whose `+0xAC` float is the reference height.
///
/// # Returns
/// `1` when a higher player exists, `0` otherwise.
///
/// # Side effects
/// Calls `0x8005F900` up to four times.
///
/// # Safety
/// The actor and the player table behind `0x8005F900` must be valid.
///
/// # Confidence
/// medium - the loop is explicit; `0x8005F900` is typed `void` in its own C
/// file but used as a pointer here, so the return value is treated as a pointer.
pub unsafe fn big_hana_mgr_any_player_above(actor: usize) -> u32 {
    let mut index = 0u32;
    loop {
        // unknown: 0x8005F900 resolves a player index through 0x80354E10 and
        // 0x80162D00; the export types it void but the caller uses r3.
        let other = abi_call1!(0x8005_F900, index);
        if other != 0
            && DBaseActor::at(other as usize).pos().x() > crate::game::layouts::DBaseActor::at(actor as usize).pos().x()
        {
            return 1;
        }

        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Computes a scaled float from the current sprite record and stores it at `+0x3D4`.
///
/// The resource halfword is read at
/// `descriptor[+8] * 0x10 + stage[+0x3C] + sprite[+2] * 0x10 + 0x0E`, converted
/// to a double with the `0x43300000` integer trick, and scaled by the float at
/// `0x807C8768` after subtracting the double at `0x807C8770`.
///
/// # Original
/// `FUN_80651830`, `0x80651830`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80651830_FUN_80651830.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`da_big_hana_mgr_c_class_init`].
/// * `descriptor` - 12-byte record with the byte id at `+4` and table index at
///   `+8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the float at `actor + 0x3D4`; calls `0x800D90C0` and reads the stage
/// tables.
///
/// # Safety
/// The descriptor and both stage tables must be valid; the null-stage path is
/// preserved from the C.
///
/// # Confidence
/// medium - the arithmetic is explicit; the record roles and the float's
/// physical meaning are inferred.
pub unsafe fn big_hana_mgr_compute_scaled_float(actor: usize, descriptor: usize) {
    let s_spawn_request_s = SSpawnRequestS::at(descriptor);
    let sprite = abi_call1!(0x800D_90C0, s_spawn_request_s.sprite_id() & 0xFF) as usize;

    let stage_index =
        SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if SStageObjectS::at(stage as usize).valid() == 0 {
        0
    } else {
        stage
    };

    let table = SStageObjectS::at(stage as usize).sprite_table() as usize
        + SSpriteRecordS::at(sprite as usize).table_index() as usize * 0x10
        + 0x0E;
    let raw = platform::read_u16(elem(
        table,
        s_spawn_request_s.param(),
        0x10,
    ));

    // observed: the C's `(double)CONCAT44(0x43300000, u16)` is the classic
    // unsigned-int-to-double bit construction; the subtrahend is a double
    // constant at 0x807C8770.
    let converted =
        f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_8770));

    DaBigHanaMgr::at(actor).set_unk_3d4(platform::read_f32(crate::platform::rel(0x807C_8768)) * converted as f32);
}

/// Destroys one registered object and optionally frees it.
///
/// Byte-identical to [`destruct_and_free_when_flagged_80650020`]; the pair are two instantiations of the
/// same registered destructor.
///
/// # Original
/// - Ghidra: `FUN_80651F60` at `0x80651F60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651f60_FUN_80651f60.c`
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
pub unsafe fn big_hana_mgr_destroy_registered_object(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns `0` when `+0x3D8` is null, otherwise dispatches it.
///
/// # Original
/// - Ghidra: `FUN_80651590` at `0x80651590` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651590_FUN_80651590.c`
///
/// # Arguments
/// * `this` - object with the optional pointer at `+0x3D8`.
///
/// # Returns
/// `0` or the callee's value.
///
/// # Side effects
/// Only the callee's effects.
///
/// # Safety
/// `+0x3D8` must be null or a live object.
///
/// # Confidence
/// high - `lwz`/`cmpi`/`bc` and the `li r3,0` return are literal, and the
/// fall-through is a tail branch to `0x80162D00`.
pub unsafe fn big_hana_mgr_dispatch_if_set(this: usize) -> u32 {
    let value = crate::game::layouts::DaBigHanaMgr::at(this as usize).unk_3d8();
    if value == 0 {
        0
    } else {
        abi_call1!(0x8016_2D00, value)
    }
}

/// Scans a `3 x 20` probe grid for a free spawn cell and reports the hit.
///
/// The grid starts at `32.0 + cam[+0x38] + cam[+0x40]` on X and
/// `8.0 + (probe[1] - probe[3])` on Z, advances by `16.0` per step, and calls
/// the collision query `0x80070BA0(x, z, this[+0x38F])` in row-major order.
/// A cell counts as free when the query returns `0` or `2`. Every occupied
/// cell re-arms the countdown to `3`; the third consecutive free cell clears
/// it, writes the hit and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80651640` at `0x80651640` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651640_FUN_80651640.c`
///
/// # Arguments
/// * `this` - character/scene object; character id `+0x349`, collision layer
///   `+0x38F`, place height `+0xB4`.
/// * `out` - three writable `f32` words: `x`, `z - 40.0`, `this[+0xB4]`.
///
/// # Returns
/// `1` when a cell was accepted (and `out` was written), otherwise `0`.
///
/// # Side effects
/// `0x8008E410(player, this[+0x349], &probe)` writes a 16-byte probe record
/// into the stack; only words `1` and `3` are read. `0x80070BA0` is the ground
/// query and may touch game state.
///
/// # Safety
/// `this` must be live and `out` must address three writable floats.
///
/// # Confidence
/// medium - every constant, offset and branch decodes literally from
/// `0x80651640..0x806517BC` (`32.0` at `0x807C875C`, `8.0` at `0x807C8760`,
/// `40.0` at `0x807C8764`, `16.0` at `0x807C8768`), and the `ps_add`/`ps_sub`
/// words are plain `fadds`/`fsubs` (`0xEFC0082A` is `fadds f30,f0,f1`), so the
/// GQR/`ldexpf` reconstruction in the export is compiler noise. The grid's
/// meaning and the two probe words are `// inferred:` from the shape; wave 3
/// rejected this body as a paired-single artifact, which this decode disproves.
pub unsafe fn big_hana_mgr_scan_spawn_grid(this: usize, out: usize) -> u32 {
    let m_vec3 = MVec3::at(out);
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let cam_sum = DBg::at(camera as usize).unk_38() + DBg::at(camera as usize).unk_40();

    let mut scene = platform::read_u32(0x8042_9E98)
        + SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as u32 * 0x3B0;
    if crate::game::layouts::RecBigHanaMgrScanSpawnGridScene::at(scene as usize).valid() == 0 {
        scene = 0;
    }

    // observed: 0x8008E410 writes four words; only +4 and +0xC are read back.
    let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call3!(
        0x8008_E410,
        scene,
        crate::game::layouts::DActor::at(this as usize).unk_349(),
        probe.as_mut_ptr() as u32
    );

    let step = platform::read_f32(crate::platform::rel(0x807C_8768)); // 16.0
    let drop = platform::read_f32(crate::platform::rel(0x807C_8764)); // 40.0
    let mut x = platform::read_f32(crate::platform::rel(0x807C_875C)) + cam_sum; // 32.0
    let z_origin = platform::read_f32(crate::platform::rel(0x807C_8760)) // 8.0
        + (f32::from_bits(probe[1]) - f32::from_bits(probe[3]));

    for _row in 0..3 {
        let mut z = z_origin;
        let mut countdown = -1i32;
        for _col in 0..20 {
            let ground =
                call_f32x2_u32(0x8007_0BA0, x, z, crate::game::layouts::DActor::at(this as usize).layer() as u32);
            if ground == 0 || ground == 2 {
                if countdown > 0 {
                    countdown -= 1;
                    if countdown == 0 {
                        m_vec3.set_x(x);
                        m_vec3.set_y(z - drop);
                        m_vec3.set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z());
                        return 1;
                    }
                }
            } else {
                countdown = 3;
            }
            z += step;
        }
        x += step;
    }
    0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80652080` at `0x80652080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652080_FUN_80652080.c`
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
/// - Ghidra: `FUN_80652080` at `0x80652080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80652080_FUN_80652080.c`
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
pub unsafe fn call_interface_slot_18_80652080(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806520b0` at `0x806520B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806520b0_FUN_806520b0.c`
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
/// - Ghidra: `FUN_806520b0` at `0x806520B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806520b0_FUN_806520b0.c`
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
pub unsafe fn call_interface_slot_24_806520b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
