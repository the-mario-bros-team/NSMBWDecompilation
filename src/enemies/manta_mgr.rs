//! `daMantaMgr_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Allocates `0x4A0` bytes and constructs the actor whose vtable is
/// `0x807FF0CC` and whose interface table at `+0x39C` has 16 entries.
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
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807F_F0CC));
        // unknown: 0x802DC9A0 builds a callback table (stride 0x10, 0x10 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x39C,
            crate::platform::rel(0x806F_1D20u32),
            crate::platform::rel(0x806F_1D30u32),
            0x10,
            0x10
        );
    }
    object
}

/// Starts the respawn spawner.
///
/// Publishes the collision plane (`0x8042BB0C` and `0x8042BB08 + 128.0`) into
/// the actor box, arms the respawn timer from the spawn flags, collects the
/// level records through `0x806F2100` and either spawns them or kills the actor
/// when none are found.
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
/// `+0x394` countdown follows from [`fn_806f1ea0`].
pub unsafe fn fn_806f1d70(actor: usize) -> bool {
    let plane = platform::read_f32(0x8042_BB0C);
    let height = platform::read_f32(crate::platform::rel(0x807C_C0D0)) + platform::read_f32(0x8042_BB08);
    platform::write_f32(actor + 0x338, plane);
    platform::write_f32(actor + 0x33C, plane);
    platform::write_f32(actor + 0x340, height);
    platform::write_f32(actor + 0x344, height);
    // observed: rlwinm 24,16,27 - the low 16 bits of the flags are ignored.
    platform::write_u32(
        actor + 0x394,
        (platform::read_u32(actor + 4) >> 8) & 0xFFF0,
    );
    abi_call1!(crate::platform::rel(0x806F_2100), actor);
    let spawned = platform::read_i32(actor + 0x398) != 0;
    if spawned {
        abi_call1!(crate::platform::rel(0x806F_1FD0), actor);
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
    }
    spawned
}

/// Per-frame driver of the respawn spawner.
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
/// Calls [`fn_806f1ea0`] and then `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call order and the constant return are literal; `0x80064F50`
/// is a main.dol actor notification whose exact role is `// unknown:`.
pub unsafe fn fn_806f1e10(actor: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x806F_1EA0u32), || fn_806f1ea0(actor));
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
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
pub unsafe fn fn_806f1d30(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}


/// Counts the spawner's respawn timer down and re-spawns.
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
pub unsafe fn fn_806f1ea0(actor: usize) {
    let timer = platform::read_i32(actor + 0x394) - 1;
    platform::write_i32(actor + 0x394, timer);
    if timer < 1 {
        platform::write_u32(
            actor + 0x394,
            (platform::read_u32(actor + 4) >> 8) & 0xFFF0,
        );
        crate::platform::in_frame(crate::platform::rel(0x806F_1F40u32), || fn_806f1f40(actor));
        crate::platform::in_frame(crate::platform::rel(0x806F_1FD0u32), || fn_806f1fd0(actor));
    }
}

/// Retires every actor reachable from the global stage actor list.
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
pub unsafe fn fn_806f1ef0(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this);
    while node != 0 {
        abi_call1!(0x8016_2510, node);
        node = abi_call1!(0x8016_25D0, node);
    }
}

/// Retires the stage actors whose owner record matches `0x8082E970`.
///
/// Every node of the global actor list is asked for its owner through the
/// interface at `+0x394`, virtual `+0x28`; the owner's virtual `+0x14` compares
/// it with the descriptor and a non-zero answer releases the node.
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
pub unsafe fn fn_806f1f40(this: usize) {
    let mut node = abi_call1!(0x8016_25B0, this);
    while node != 0 {
        let owner = vmethod0(node as usize + 0x394, 0x28) as usize;
        let vtable = platform::read_u32(owner) as usize;
        let compare = platform::read_u32(vtable + 0x14) as usize;
        let matched = abi_call2!(compare, owner, crate::platform::rel(0x8082_E970u32));
        if matched != 0 {
            abi_call1!(0x8016_2510, node);
        }
        node = abi_call1!(0x8016_25D0, node);
    }
}

/// Spawns actor `0x20F` at every collected `+0x39C` record.
///
/// Each 16-byte record is `[x, y, z, flags]`; the flags word is ORed with
/// `0x80000000` and passed as the spawn argument. The new actor inherits the
/// spawner's character byte `+0x349` and gets a `96x64` collision box (`48` and
/// `32` from main.dol, scaled by `2.0`).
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
pub unsafe fn fn_806f1fd0(actor: usize) {
    // observed: 0x807CC0D4 is 2.0f.
    let scale = platform::read_f32(crate::platform::rel(0x807C_C0D4));
    let mut record = actor + 0x39C;
    let mut index = 0;
    // the listing re-reads the count at every test (0x806F20C0).
    while index < platform::read_i32(actor + 0x398) {
        // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            platform::read_u32(record),
            platform::read_u32(record + 4),
            platform::read_u32(record + 8),
        ]);
        let spawn_id = platform::read_u32(record + 0xC) | 0x8000_0000;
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
            platform::write_u8(spawned + 0x349, platform::read_u8(actor + 0x349));
            platform::write_u8(spawned + 0x366, 0);
            platform::write_u16(spawned + 0x364, platform::read_u16(0x8030_C364));
            // observed: 0x8030C354 = 48 and 0x8030C358 = 32 are the box extents.
            let half_width = platform::read_i32(0x8030_C354) as f32;
            let half_depth = platform::read_i32(0x8030_C358) as f32;
            platform::write_f32(spawned + 0x318, scale * half_width);
            platform::write_f32(spawned + 0x31C, scale * half_depth);
        }
        record += 0x10;
        index += 1;
    }
}

/// Collects the `0xE0` stage spawn specs into the `+0x39C` record ring.
///
/// Resolves the stage record `[0x80429E98] + 944 * [0x8042A1C8][0x120E]` and
/// clears it when its `+0x2C` word is zero. It then walks the `+0x24` spec
/// array (count `+0x94`, stride 16) and keeps every entry whose type word is
/// `0xE0` and whose `+8` word matches the low nibble of `this + 4`. Each kept
/// entry becomes a 16-byte `[x, y, z, word]` record at `+0x39C`; the count at
/// `+0x398` is advanced. The point is `(originX + spec[2], originY - spec[4],
/// base + 80 * (count & 3))`, where the origin is the type-`0xE0` record
/// `0x8030A040 + 0xE0 * 40` (`+4`/`+8`) and `base` is `1500.0` when
/// `spec[0xD] == 0`, else `-1800.0`. A spec is kept only when
/// `0x8008E770(stageRecord, &point) & 0xFF` equals the character byte at
/// `+0x349`, i.e. when the point lies on the actor's own section side.
/// [`fn_806f1fd0`] later spawns one `0x20F` actor per collected record.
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
/// `originY - spec[4]` exactly as in [`fn_8068f220`].
pub unsafe fn fn_806f2100(this: usize) {
    let stage_index = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let mut stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    if platform::read_u32(stage + 0x2C) == 0 {
        stage = 0;
    }

    let specs = platform::read_u32(stage + 0x24) as usize;
    let count = platform::read_i32(stage + 0x94);
    let mask = platform::read_u32(this + 4) & 0xF;
    platform::write_u32(this + 0x398, 0);

    // observed: 0x8030A040 + 0xE0 * 40 is the type-0xE0 record; +4/+8 are its
    // world origin, the same cells fn_8068f220 reads as record[4]/record[8].
    let origin_x = platform::read_u32(0x8030_C344) as i32;
    let origin_y = platform::read_u32(0x8030_C348) as i32;

    let mut index = 0i32;
    let mut spec = specs;
    while index < count {
        if platform::read_u16(spec) == 0xE0 && (platform::read_u32(spec + 8) & 0xF) == mask {
            let slot = platform::read_u32(this + 0x398);
            let x = (origin_x + platform::read_u16(spec + 2) as i32) as f32;
            let y = (origin_y - platform::read_u16(spec + 4) as i32) as f32;
            let base = if platform::read_u8(spec + 0xD) != 0 {
                -1800.0f32
            } else {
                1500.0f32
            };
            let z = base + 80.0f32 * (slot & 3) as f32;

            let mut probe = crate::platform::GuestLocal::new( [x, y, z]);
            let side = abi_call2!(0x8008_E770, stage, probe.as_mut_ptr() as usize);
            if (side & 0xFF) == platform::read_u8(this + 0x349) as u32 {
                let record = this + 0x39C + slot as usize * 0x10;
                platform::write_f32(record, x);
                platform::write_f32(record + 4, y);
                platform::write_f32(record + 8, z);
                platform::write_u32(record + 0xC, platform::read_u32(spec + 8));
                platform::write_u32(this + 0x398, slot + 1);
            }
        }
        spec += 0x10;
        index += 1;
    }
}
