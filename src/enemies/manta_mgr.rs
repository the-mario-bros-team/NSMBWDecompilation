//! daMantaMgr_c: the respawn spawner of the manta group (unit manta_mgr, file d_basesNP), a 0x4A0-byte object built on dActor_c. It is not an enemy itself.
//! It keeps a collision plane and height, and a respawn timer armed from its flags word; when the timer expires it retires the matching spawns and creates one actor (profile 0x20F) per collected record.
//! Its records are filled from the stage spawn specs by manta_mgr_collect_matching_specs_806f2100, which keeps only the specs on the spawner's own side (character byte at +0x349).
//! States: create (da_manta_mgr_create, the start) and execute (da_manta_mgr_execute, the per-frame step, with the timer step manta_mgr_tick_timer_and_respawn_if_expired_806f1ea0).
//! Start at manta_mgr_collect_matching_specs_806f2100 for the record collection and at manta_mgr_spawn_collected_records_806f1fd0 for the spawn.

#![allow(unused_imports)]

use crate::game::layouts::{DBase};
use crate::game::layouts::{DActor, DaMantaMgr, MantaSpawnRecord, SpawnedRecordActor};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Allocates the 0x4A0-byte spawner, runs the base constructor, installs the class vtable and
/// builds the record callback table; returns the spawner, or zero if the allocation fails.
///
/// # Original
/// `FUN_806F1CB0`, `0x806F1CB0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f1cb0_FUN_806f1cb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110` and `0x802DC9A0`; writes `+0x60` and the
/// callback table at `+0x39C`.
///
/// # Safety
/// The allocator, base constructor and callback-table builder must be
/// initialised.
///
/// # Confidence
/// high - allocation, vtable and table geometry are explicit; the class
/// identity is `// unknown:`.
pub unsafe fn da_manta_mgr_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A0) as usize;
    let mgr = DaMantaMgr::at(object);
    let fbase = DBase::at(object);
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        fbase.set_unk_60(rel(0x807F_F0CC));
        // unknown: 0x802DC9A0 builds a callback table (stride 0x10, 0x10 entries).
        abi_call5!(
            0x802D_C9A0,
            mgr.unk_39c_addr() as usize,
            rel(0x806F_1D20u32),
            rel(0x806F_1D30u32),
            0x10,
            0x10
        );
    }
    object
}

/// Create step: publishes the collision plane and height into the box, reloads the respawn timer
/// from the flags, collects the stage records and spawns them; when none are found it kills the
/// spawner. Returns true when records were spawned.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1d70` at `0x806F1D70` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1d70_FUN_806f1d70.c`
///
/// # Arguments
/// - `actor`: live spawner; flags `+0x4`, box `+0x338..+0x344`, timer `+0x394`,
///   record count `+0x398`.
///
/// # Returns
/// `true` when at least one spawn record was collected.
///
/// # Side effects
/// Writes the box and timer, calls `0x806F2100` and then either
/// `0x806F1FD0(actor)` or the kill `0x80064D10(actor, 1)`.
///
/// # Safety
/// `actor` must be live and the level actor list at `0x80429E98` initialised.
///
/// # Confidence
/// medium - every store and both branches are literal; the meaning of the
/// `+0x394` countdown follows from [`manta_mgr_tick_timer_and_respawn_if_expired_806f1ea0`].
pub unsafe fn da_manta_mgr_create(actor: usize) -> bool {
    let mgr = DaMantaMgr::at(actor);
    let act = DActor::at(actor);
    let plane = platform::read_f32(0x8042_BB0C);
    let height = platform::read_f32(rel(0x807C_C0D0)) + platform::read_f32(0x8042_BB08);
    act.set_unk_338(plane);
    act.set_unk_33c(plane);
    act.set_unk_340(height);
    act.set_unk_344(height);
    // observed: rlwinm 24,16,27 - the low 16 bits of the flags are ignored.
    mgr.set_unk_394(((platform::read_u32(actor + 4) >> 8) & 0xFFF0) as i32);
    abi_call1!(rel(0x806F_2100), actor);
    let spawned = mgr.unk_398() != 0;
    if spawned {
        abi_call1!(rel(0x806F_1FD0), actor);
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
    }
    spawned
}

/// Per-frame step: runs the timer step, sends the actor its notification, and returns one to keep
/// the actor alive.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1e10` at `0x806F1E10` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1e10_FUN_806f1e10.c`
///
/// # Arguments
/// - `actor`: live spawner.
///
/// # Returns
/// Always `1` (keep the actor alive).
///
/// # Side effects
/// Calls [`manta_mgr_tick_timer_and_respawn_if_expired_806f1ea0`] and then `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call order and the constant return are literal; `0x80064F50`
/// is a main.dol actor notification whose exact role is `// unknown:`.
pub unsafe fn da_manta_mgr_execute(actor: usize) -> u32 {
    // `bl 0x806F1EA0`, called by address as the listing does.
    platform::call1(rel(0x806F_1EA0usize), actor as u32);
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Destructor forwarder: releases the candidate object when it is non-null and the count is
/// positive, then returns it.
///
/// # Original
/// - Ghidra: `FUN_806f1d30` at `0x806F1D30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1d30_FUN_806f1d30.c`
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
pub unsafe fn manta_mgr_delete_if_flag_positive_806f1d30(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}


/// Timer step: counts the respawn timer down; on expiry it reloads the timer from the flags,
/// retires the matching spawns and spawns the collected records.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1ea0` at `0x806F1EA0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1ea0_FUN_806f1ea0.c`
///
/// # Arguments
/// - `actor`: live spawner; timer `+0x394`, flags `+0x4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x394`; on expiry it reloads `(flags >> 8) & 0xFFF0`, then
/// calls `0x806F1F40` (retire matching spawns) and `0x806F1FD0` (spawn).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the rlwinm mask, the compare and the two calls are literal.
pub unsafe fn manta_mgr_tick_timer_and_respawn_if_expired_806f1ea0(actor: usize) {
    let mgr = DaMantaMgr::at(actor);
    let timer = mgr.unk_394().wrapping_sub(1);
    mgr.set_unk_394(timer);
    if timer < 1 {
        mgr.set_unk_394(((platform::read_u32(actor + 4) >> 8) & 0xFFF0) as i32);
        // `bl 0x806F1F40` / `bl 0x806F1FD0`, called by address as the listing does.
        platform::call1(rel(0x806F_1F40usize), actor as u32);
        platform::call1(rel(0x806F_1FD0usize), actor as u32);
    }
}

/// Releases every node of the stage actor list, starting from the given root.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1ef0` at `0x806F1EF0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1ef0_FUN_806f1ef0.c`
///
/// # Arguments
/// * `this` - object whose `+0x14` payload heads the stage actor list; the
///   disassembly shows it arriving in `r3` (`work/rel-d_basesNP`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162510` (release) for every node of the list walked by
/// `0x801625B0`/`0x801625D0`.
///
/// # Safety
/// The global actor list must be initialised; iteration invalidates nodes.
///
/// # Confidence
/// high - the loop, the advance and the release call are literal.
pub unsafe fn manta_mgr_release_all_connect_children_806f1ef0(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this);
    while node != 0 {
        abi_call1!(0x8016_2510, node);
        node = abi_call1!(0x8016_25D0, node);
    }
}

/// Retires every stage actor whose owner matches the spawner's owner descriptor.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1f40` at `0x806F1F40` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1f40_FUN_806f1f40.c`
///
/// # Arguments
/// * `this` - object whose `+0x14` payload heads the stage actor list; the
///   caller `0x806F1EA0` forwards its actor in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the two virtual slots and `0x80162510` for matching nodes.
///
/// # Safety
/// The global actor list must be initialised and every node's `+0x394`
/// interface must be live.
///
/// # Confidence
/// medium - the calls and the non-zero test are literal; the interface slot
/// roles (`+0x28` owner, `+0x14` compare) are `// inferred:`.
pub unsafe fn manta_mgr_release_children_matching_state_806f1f40(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this);
    while node != 0 {
        let owner = vmethod0(node as usize + 0x394, 0x28) as usize;
        let vtable = platform::read_u32(owner) as usize;
        let compare = platform::read_u32(vtable + 0x14) as usize;
        let matched = abi_call2!(compare, owner, rel(0x8082_E970u32));
        if matched != 0 {
            abi_call1!(0x8016_2510, node);
        }
        node = abi_call1!(0x8016_25D0, node);
    }
}

/// Spawn step: creates one actor per collected record, copies the spawner's character byte into it
/// and sets its two span values from the shared extents.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1fd0` at `0x806F1FD0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1fd0_FUN_806f1fd0.c`
///
/// # Arguments
/// - `actor`: live spawner; count `+0x398`, records `+0x39C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064680` (spawn) per record and writes the new actor's `+0x318`,
/// `+0x31C`, `+0x349`, `+0x364` and `+0x366`.
///
/// # Safety
/// `actor` must be live and the records filled by `0x806F2100`.
///
/// # Confidence
/// medium - the loop, the spawn call and the stores are literal; the
/// paired-single scaffolding around the extents hides the exact `int -> float`
/// conversion, which is the standard `2^52` bias idiom.
pub unsafe fn manta_mgr_spawn_collected_records_806f1fd0(actor: usize) {
    let mgr = DaMantaMgr::at(actor);
    let act = DActor::at(actor);
    // observed: 0x807CC0D4 is 2.0f.
    let scale = platform::read_f32(rel(0x807C_C0D4));
    let mut record = mgr.unk_39c_addr() as usize;
    let mut index = 0;
    // the listing re-reads the count at every test (0x806F20C0).
    while index < mgr.unk_398() {
        // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            MantaSpawnRecord::at(record).x().to_bits(),
            MantaSpawnRecord::at(record).y().to_bits(),
            MantaSpawnRecord::at(record).z().to_bits(),
        ]);
        let spawn_id = MantaSpawnRecord::at(record).spawn_word() | 0x8000_0000;
        let spawned = abi_call6!(
            0x8006_4680,
            0x20F,
            actor,
            spawn_id,
            position.as_mut_ptr() as u32,
            0,
            0
        ) as usize;
        if spawned != 0 {
            SpawnedRecordActor::at(spawned).set_character(act.unk_349());
            SpawnedRecordActor::at(spawned).set_unk_366(0);
            SpawnedRecordActor::at(spawned).set_shared_hw(platform::read_u16(0x8030_C364));
            // observed: 0x8030C354 = 48 and 0x8030C358 = 32 are the box extents.
            let half_width = platform::read_i32(0x8030_C354) as f32;
            let half_depth = platform::read_i32(0x8030_C358) as f32;
            SpawnedRecordActor::at(spawned).set_span_lo(scale * half_width);
            SpawnedRecordActor::at(spawned).set_span_hi(scale * half_depth);
        }
        record += 0x10;
        index += 1;
    }
}

/// Collects the stage's spawn specifications of type 0xE0 that match this spawner's player and
/// character into the record ring, and sets the record count.
///
/// # Original
/// - Ghidra: `FUN_806f2100` at `0x806F2100` (520 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f2100_FUN_806f2100.c`
///
/// # Arguments
/// * `this` - respawn spawner; player nibble `+4`, character byte `+0x349`,
///   ring count `+0x398`, records `+0x39C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears then refills `+0x398`/`+0x39C` (four 16-byte slots) and calls the
/// section query `0x8008E770` once per candidate.
///
/// # Safety
/// `this` must be live, the two `main.dol` tables (`0x8042A1C8`, `0x80429E98`)
/// must be initialised, and the stage record's `+0x24` spec array must be
/// readable even in the null-record case (the original reads `+0x24`/`+0x94`
/// from address `0` then as well).
///
/// # Confidence
/// high - the prologue `bl 0x802DCD64` is only `_savegpr_26`, so `r3` is `this`;
/// the four Ghidra `in_f28..in_f31`/`GQR0` blocks are the callee-saved FPR
/// stores at `sp+0x50..0x88`, not arguments. Both `int -> f32` conversions are
/// the signed `2^52 + 2^31` bias idiom (`0x807CC0D8`), the constants
/// `0x807CC0E0 = -1800.0`, `0x807CC0E4 = 1500.0` and `0x807CC0E8 = 80.0` were
/// read from the REL, and the `subf`/`neg` pair flips `spec[4] - originY` into
/// `originY - spec[4]` exactly as in [`spawn_group_object_8068f220`].
pub unsafe fn manta_mgr_collect_matching_specs_806f2100(this: usize) {
    let mgr = DaMantaMgr::at(this);
    let act = DActor::at(this);
    let stage_index = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let mut stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    if platform::read_u32(stage + 0x2C) == 0 {
        stage = 0;
    }

    let specs = platform::read_u32(stage + 0x24) as usize;
    let count = platform::read_i32(stage + 0x94);
    let mask = platform::read_u32(this + 4) & 0xF;
    mgr.set_unk_398(0 as i32);

    // observed: 0x8030A040 + 0xE0 * 40 is the type-0xE0 record; +4/+8 are its
    // world origin, the same cells spawn_group_object_8068f220 reads as record[4]/record[8].
    let origin_x = platform::read_u32(0x8030_C344u32 as usize) as i32;
    let origin_y = platform::read_u32(0x8030_C348u32 as usize) as i32;

    let mut index = 0i32;
    let mut spec = specs;
    while index < count {
        if crate::game::layouts::AgStageSpawnEntry::at(spec).id() == 0xE0 && (crate::game::layouts::AgStageSpawnEntry::at(spec).params() & 0xF) == mask {
            let slot = (mgr.unk_398() as u32);
            let x = (origin_x + crate::game::layouts::AgStageSpawnEntry::at(spec).x() as i32) as f32;
            let y = (origin_y - crate::game::layouts::AgStageSpawnEntry::at(spec).y() as i32) as f32;
            let base = if crate::game::layouts::AgStageSpawnEntry::at(spec).unk_d() != 0 {
                -1800.0f32
            } else {
                1500.0f32
            };
            let z = base + 80.0f32 * (slot & 3) as f32;

            let mut probe = GuestLocal::new([x, y, z]);
            let side = abi_call2!(0x8008_E770, stage, probe.as_mut_ptr() as usize);
            if (side & 0xFF) == act.unk_349() as u32 {
                let record = mgr.unk_39c_addr() as usize + slot as usize * 0x10;
                MantaSpawnRecord::at(record).set_x(x);
                MantaSpawnRecord::at(record).set_y(y);
                MantaSpawnRecord::at(record).set_z(z);
                MantaSpawnRecord::at(record).set_spawn_word(crate::game::layouts::AgStageSpawnEntry::at(spec).params());
                mgr.set_unk_398((slot + 1) as i32);
            }
        }
        spec += 0x10;
        index += 1;
    }
}
