//! `daRotBarnar_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SResLookupEntryS;
use crate::game::layouts::{DActor, DBaseActor, DaRotBarnar, FBase, SRotBarnarRecordS};
use crate::game::bases::*;


/// Steps the rotating fire cannon's aim angle and latches it at the stop.
///
/// `+0x348` selects a signed step of `+192` or `-192` from the halfword pair at
/// `0x807CD4F0`, which is added to the 16-bit angle at `+0x4A0`. The result is
/// compared against the matching limit (`+16384` or `-16384`) from
/// `0x807CD4F4` through `0x802DE514`; when the step reaches or passes the
/// limit, the angle is clamped and the cannon posts `0x80830958` on its
/// `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_8072c330` at `0x8072C330` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c330_FUN_8072c330.c`
///
/// # Arguments
/// * `this` - fire-cannon object; variant byte `+0x348`, angle `+0x4A0`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4A0` and calls virtual slot `+0x18` of `+0x394` with
/// `0x80830958` when the clamp triggers.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// medium - the step and limit tables and the two `0x802DE514` keys are read
/// literally; that helper's exact transform is `// inferred:` from the
/// compare-then-clamp shape used by [`build_line_spin_masks_806eae50`].
pub unsafe fn da_rot_barnar_execute_state_move(this: usize) {
    let rot_barnar = DaRotBarnar::at(this);
    let index = (DActor::at(this).facing() as usize) * 2;
    let limit = crate::game::layouts::RecDaRotBarnarExecuteStateMoveBlock::at(crate::platform::rel(0x807C_D4F4)).unk_0(index) as i16;
    let step = crate::game::layouts::RecDaRotBarnarExecuteStateMoveBlock::at(crate::platform::rel(0x807C_D4F0)).unk_0(index) as i16;

    let next = (rot_barnar.unk_4a0() as i16).wrapping_add(step);
    rot_barnar.set_unk_4a0(next as u16);

    let limit_key = abi_call1!(0x802D_E514, limit as i32 as u32);
    let next_key = abi_call1!(0x802D_E514, next as i32 as u32);
    if (limit_key as i32) <= (next_key as i32) {
        rot_barnar.set_unk_4a0(limit as u16);
        vmethod1(this + DaRotBarnar::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0958));
    }
}


/// Runs the `0x8072BC40` and `0x8072C200` refreshes in order.
///
/// # Original
/// - Ghidra: `FUN_8072c500` at `0x8072C500` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c500_FUN_8072c500.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8072BC40(this)` then `0x8072C200(this)`.
///
/// # Safety
/// `this` must be valid for both callees.
///
/// # Confidence
/// high - both direct calls and the repeated `mr r3,r31` are literal.
pub unsafe fn rot_barnar_run_refreshes(this: usize) {
    abi_call1!(crate::platform::rel(0x8072_BC40), this);
    abi_call1!(crate::platform::rel(0x8072_C200), this);
}

/// Destroys a `game::bases` object and optionally frees it.
///
/// Fourth copy of the 88-byte registered-destructor body. Behaviour matches
/// [`destroy_bases_object_80722560`].
///
/// # Original
/// - Ghidra: `FUN_8072c830` at `0x8072C830` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8072c830_FUN_8072c830.c`
///
/// # Arguments
/// * `this` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - raw words match `0x80722560` exactly apart from the branch offsets.
pub unsafe fn rot_barnar_destroy_bases_object(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8072c950` at `0x8072C950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c950_FUN_8072c950.c`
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
/// - Ghidra: `FUN_8072c950` at `0x8072C950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c950_FUN_8072c950.c`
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
pub unsafe fn call_interface_slot_18_8072c950(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072c980` at `0x8072C980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c980_FUN_8072c980.c`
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
/// - Ghidra: `FUN_8072c980` at `0x8072C980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c980_FUN_8072c980.c`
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
pub unsafe fn call_interface_slot_24_8072c980(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/fire_rot_cannon.brres` with its gun pane, flame pane and clip.
///
/// # Original
/// `FUN_8072B8D0`, `0x8072B8D0`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072b8d0_FUN_8072b8d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - rotating-fire-cannon object; accessor `+0x3D0`, resource
///   `+0x3EC`, gun model `+0x3F0`, flame model `+0x430`, clip word `+0x470`,
///   clip object `+0x474`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `fire_rot_cannon` at priority `0x20` and
/// `fire_effect1x4_right` at priority `0x224`, creates the
/// `fire_effect1x4_right` clip, starts it from the clip word at `+0x470`,
/// then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both panes, the clip and the two animation calls are explicit.
pub unsafe fn rot_barnar_load_fire_cannon_model(actor: usize) {
    let rot_barnar = DaRotBarnar::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaRotBarnar::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_C3B0u32),
        crate::platform::rel(0x8080_C394u32)
    );
    rot_barnar.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaRotBarnar::OFFSET_UNK_3EC, crate::platform::rel(0x8080_C3B0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotBarnar::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaRotBarnar::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotBarnar::OFFSET_UNK_3F0);

    let flame = abi_call2!(0x8023_9E30, actor + DaRotBarnar::OFFSET_UNK_3EC, crate::platform::rel(0x8080_C3C0u32));
    let mut flame_binding = crate::platform::GuestLocal::new( [flame]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotBarnar::OFFSET_UNK_430,
        flame_binding.as_mut_ptr() as u32,
        actor + DaRotBarnar::OFFSET_UNK_3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotBarnar::OFFSET_UNK_430);

    let clip = abi_call2!(0x8023_A270, actor + DaRotBarnar::OFFSET_UNK_3EC, crate::platform::rel(0x8080_C3C0u32));
    rot_barnar.set_unk_470(clip);
    let mut clip_model = crate::platform::GuestLocal::new( [flame]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaRotBarnar::OFFSET_UNK_474,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + DaRotBarnar::OFFSET_UNK_3D0,
        0,
        1
    );

    let mut clip_slot = crate::platform::GuestLocal::new( [rot_barnar.unk_470()]);
    abi_call5!(
        0x8016_7800,
        actor + DaRotBarnar::OFFSET_UNK_474,
        actor + DaRotBarnar::OFFSET_UNK_430,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaRotBarnar::OFFSET_UNK_3D0);
}

/// Copies the `fire_rot_cannon_gun` pane transform into the actor's gun
/// matrix at `+0x4A8`.
///
/// # Original
/// `FUN_8072C180`, `0x8072C180`, 112 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072c180_FUN_8072c180.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - rotating-fire-cannon object; model `+0x3F0`, gun matrix
///   `+0x4A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up the `fire_rot_cannon_gun` pane id, asks `0x80168180` for its
/// transform in a 60-byte scratch block, and copies it to `+0x4A8`.
///
/// # Safety
/// `actor` must be live and the pane must exist in its bound model.
///
/// # Confidence
/// high - the pane name, the null check and the two calls are explicit.
pub unsafe fn rot_barnar_copy_gun_pane_transform(actor: usize) {
    let mut source = crate::platform::GuestLocal::new( [0u32; 2]);
    source[0] = abi_call1!(0x8016_8400, actor + DaRotBarnar::OFFSET_UNK_3F0);
    let entry = abi_call2!(0x8023_B200, source.as_ptr() as u32, crate::platform::rel(0x8080_C3D8u32));
    let pane_id = if entry == 0 {
        0
    } else {
        SResLookupEntryS::at(entry as usize).unk_c()
    };

    // The C passes a 60-byte stack block to 0x80168180.
    let mut buffer = crate::platform::GuestLocal::new( [0u32; 15]);
    abi_call3!(0x8016_8180, actor + DaRotBarnar::OFFSET_UNK_3F0, pane_id, buffer.as_mut_ptr() as u32);
    abi_call2!(0x8016_F130, buffer.as_mut_ptr() as u32, actor + DaRotBarnar::OFFSET_UNK_4A8);
}

/// Positions the two `Wm_en_fireburner*` effect panes on the fire cannon.
///
/// # Original
/// `FUN_8072C200`, `0x8072C200`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072c200_FUN_8072c200.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - rotating-fire-cannon object; position words `+0x4B4..+0x4BC`,
///   angle `+0x4A0`, flip word `+0x4D0`, flag word `+4`, effect objects
///   `+0x1374` and `+0x149C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one six-word effect record (two pad words, the angle, then the
/// three-word position) and invokes virtual slot `+0xA0` twice: first on
/// `+0x1374` with `Wm_en_fireburner4ind`/`Wm_en_fireburner6ind` chosen by
/// `(flag & 7) < 2`, then on `+0x149C` with `Wm_en_fireburner`.
///
/// # Safety
/// `actor` must be live and both effect objects constructed.
///
/// # Confidence
/// high - the record layout, branch and both virtual calls are explicit.
pub unsafe fn rot_barnar_position_fireburner_panes(actor: usize) {
    let rot_barnar = DaRotBarnar::at(actor);
    // Record at the original's `r1+8`: the rotation is three halfwords
    // (`sth` 0, 0, angle at +0x08/+0x0A/+0x0C of the frame), so the angle is the
    // high half of word 1; words 2..4 (`r1+0x10`) hold actor +0x4B4, +0x4B8
    // and +0x4BC.
    let mut record = crate::platform::GuestLocal::at_frame(8, [0u32; 5]);
    let raw_angle = rot_barnar.unk_4a0();
    let angle = if rot_barnar.unk_4d0() == 0 {
        raw_angle
    } else {
        // observed: the C subtracts 0x8000 in 16-bit arithmetic.
        raw_angle ^ 0x8000
    };
    record[1] = (angle as u32) << 16;
    record[2] = rot_barnar.unk_4b4();
    record[3] = rot_barnar.unk_4b8();
    record[4] = rot_barnar.unk_4bc();

    let first_name: u32 = if (FBase::at(actor).params() & 7) < 2 {
        crate::platform::rel(0x8080_C3EC)
    } else {
        crate::platform::rel(0x8080_C404)
    };

    let first_vtable = rot_barnar.unk_1374() as usize;
    let first_method = platform::read_u32(first_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        first_method,
        actor + DaRotBarnar::OFFSET_UNK_1374,
        first_name,
        0,
        (record.as_mut_ptr().add(2) as *mut u32) as u32,
        (record.as_mut_ptr().add(0) as *mut u32) as u32,
        0
    );

    let second_vtable = rot_barnar.unk_149c() as usize;
    let second_method = platform::read_u32(second_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        second_method,
        actor + DaRotBarnar::OFFSET_UNK_149C,
        crate::platform::rel(0x8080_C41Cu32),
        0,
        (record.as_mut_ptr().add(2) as *mut u32) as u32,
        (record.as_mut_ptr().add(0) as *mut u32) as u32,
        0
    );
}

/// Ends the fire-cannon frame and retires both collision records.
///
/// # Original
/// - Ghidra: `FUN_8072BA10` at `0x8072BA10` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072ba10_FUN_8072ba10.c`
///
/// # Arguments
/// * `actor` - rotating fire cannon; interface `+0x394`, clip `+0x474`, the
///   two 0x2290-byte motion records at `+0x11A4`/`+0x1288`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Refreshes both interfaces, steps the GQR-rejected per-frame body
/// `0x8072C000`, releases the two motion records, plays sound `0x2F9`, and
/// calls `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live; `0x8072C000` is address-only in this file.
///
/// # Confidence
/// medium - all calls and offsets are literal, but `0x8072C000` is
/// GQR-rejected and `0x8072C1F0` is a bare `blr`.
pub unsafe fn rot_barnar_end_frame_retire_records(actor: usize) -> u32 {
    vmethod0(actor + DaRotBarnar::OFFSET_UNK_394, 0x10);
    vmethod0(actor + DaRotBarnar::OFFSET_UNK_474, 0x14);
    // unknown: 0x8072C000 is the paired-single transform step.
    abi_call1!(crate::platform::rel(0x8072_C000), actor);
    abi_call1!(0x8007_FDA0, actor + DaRotBarnar::OFFSET_UNK_11A4);
    // observed: 0x8072C1F0 is a four-byte `blr`; it takes no arguments.
    platform::call0(crate::platform::rel(0x8072_C1F0));
    abi_call1!(0x8007_FDA0, actor + DaRotBarnar::OFFSET_UNK_1288);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x2F9,
        FBase::at(actor).id(),
        sample.as_mut_ptr() as u32,
        0
    );
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Releases every collision record of the fire cannon when the delete reason
/// is 2.
///
/// # Original
/// - Ghidra: `FUN_8072BAD0` at `0x8072BAD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072bad0_FUN_8072bad0.c`
///
/// # Arguments
/// * `actor` - fire cannon; record count `+0x4CC`, first record `+0x4D4`.
/// * `reason` - actor delete reason forwarded to `0x80064490`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For reason 2, calls `0x8008C2C0` on each `0xA4`-byte record, then calls the
/// base delete handler.
///
/// # Safety
/// `actor` and its record array must be live.
///
/// # Confidence
/// high - the reason test, stride and count are literal.
pub unsafe fn rot_barnar_release_collision_records(actor: usize, reason: i32) {
    if reason == 2 {
        let count = crate::game::layouts::RecRotBarnarReleaseCollisionRecordsActor::at(actor as usize).unk_4cc();
        let mut record = actor + DaRotBarnar::OFFSET_UNK_4D4;
        let mut index = 0;
        while index < count {
            abi_call1!(0x8008_C2C0, record);
            record += 0xA4;
            index += 1;
        }
    }
    abi_call2!(0x8006_4490, actor, reason as u32);
}

/// Runs the two model release hooks of the fire cannon.
///
/// # Original
/// - Ghidra: `FUN_8072BB50` at `0x8072BB50` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072bb50_FUN_8072bb50.c`
///
/// # Arguments
/// * `actor` - fire cannon; model `+0x3F0`, clip holder `+0x430`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls virtual slot `+0x14` on both model holders.
///
/// # Safety
/// Both holders must have live vtables.
///
/// # Confidence
/// high - both slots and the constant return are literal.
pub unsafe fn rot_barnar_run_model_release_hooks(actor: usize) -> u32 {
    vmethod0(actor + DaRotBarnar::OFFSET_UNK_3F0, 0x14);
    vmethod0(actor + DaRotBarnar::OFFSET_UNK_430, 0x14);
    1
}

/// Reads the clip model's matrix into `+0x4B4`.
///
/// # Original
/// - Ghidra: `FUN_8072BEA0` at `0x8072BEA0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072bea0_FUN_8072bea0.c`
///
/// # Arguments
/// * `actor` - fire cannon; clip holder `+0x430`, destination `+0x4B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies a 52-byte matrix through `0x80168180`/`0x8016F130`.
///
/// # Safety
/// `actor` must be live and `+0x4B4` writable.
///
/// # Confidence
/// high - the frame size and both calls are explicit.
pub unsafe fn rot_barnar_read_clip_matrix(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    abi_call3!(0x8016_8180, actor + DaRotBarnar::OFFSET_UNK_430, 0, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_F130, matrix.as_mut_ptr() as u32, actor + DaRotBarnar::OFFSET_UNK_4B4);
}

/// Rebuilds the fire cannon's `0xA4`-stride collision array.
///
/// # Original
/// - Ghidra: `FUN_8072BF60` at `0x8072BF60` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072bf60_FUN_8072bf60.c`
///
/// # Arguments
/// * `actor` - fire cannon; variant `actor + 4 & 7`, count `+0x4CC`, records
///   from `+0x4D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects the count from `0x807CD4A0[variant]`, then builds each record with
/// `0x8008C3E0(record, actor, 0x807CD448)` and finalises it with
/// `0x8008C330`.
///
/// # Safety
/// `actor` and the record array must be large enough for the selected count.
///
/// # Confidence
/// high - the variant mask, table and stride are literal.
pub unsafe fn rot_barnar_rebuild_collision_array(actor: usize) {
    let variant = (FBase::at(actor).params() & 7) as usize;
    let count = crate::game::layouts::RecRotBarnarRebuildCollisionArrayBlock::at(crate::platform::rel(0x807C_D4A0)).unk_0(variant) as i32;
    DaRotBarnar::at(actor).set_unk_4cc(count as u32);

    let mut record = actor + DaRotBarnar::OFFSET_UNK_4D4;
    let mut index = 0;
    while index < count {
        abi_call3!(0x8008_C3E0, record, actor, crate::platform::rel(0x807C_D448u32));
        abi_call1!(0x8008_C330, record);
        record += 0xA4;
        index += 1;
    }
}

/// Rebuilds the two mount transforms from the position and the signed angle.
///
/// Takes the snapshot at `+0xAC`, rotates it by `+0x100..+0x104`, mounts it on
/// `this+0x3F0`, then repeats the whole block for the second mount `this+0x430`
/// using the `+0x4A0` angle (flipped by `0x8000` when `+0x4D0` is set) and the
/// `+0x4A8`/`+0x4AC` radial offset.
///
/// # Original
/// - Ghidra: `FUN_8072bc40` at `0x8072BC40` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072bc40_FUN_8072bc40.c`
///
/// # Arguments
/// * `this` - object with `+0xAC..+0xB4` position, `+0x100..+0x104` angle,
///   `+0x4A0` angle, `+0x4A8`/`+0x4AC` offsets, `+0x4D0` half-turn flag and the
///   two mounts at `+0x3F0`/`+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds three 48-byte matrices, calls `0x80064AF0`, `0x801C0BD0`,
/// `0x801C0540`, the three mount setters and three binders per mount, then
/// [`rot_barnar_copy_gun_pane_transform`] and [`rot_barnar_read_clip_matrix`].
///
/// # Safety
/// `this` must expose both mounts and the NW4R matrix helpers must be callable.
///
/// # Confidence
/// high - both `qr3` loads are u16 (GQR3 = 0x00050005); every call, constant and
/// matrix argument is literal.
pub unsafe fn rot_barnar_rebuild_mount_transforms(this: usize) {
    let base_actor = DBaseActor::at(this);
    let rot_barnar = DaRotBarnar::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_D480));
    let eight = platform::read_f32(crate::platform::rel(0x807C_D484));
    let minus_eight = platform::read_f32(crate::platform::rel(0x807C_D488));
    let thirteen = platform::read_f32(crate::platform::rel(0x807C_D498));
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_D49C));

    // observed: a 3-float position and a 3-halfword angle triple are passed to
    // 0x80064AF0 in place; the helper rewrites both in the stack slots.
    let mut position = crate::platform::GuestLocal::at_frame(
        0x30,
        [
            base_actor.pos().x(),
            base_actor.pos().y(),
            base_actor.pos().z(),
        ],
    );
    let mut angle3 = crate::platform::GuestLocal::at_frame(
        0x28,
        [
            (base_actor.angle().x() as u16),
            (base_actor.angle().y() as u16),
            (base_actor.angle().z() as u16),
        ],
    );
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as usize,
        angle3.as_mut_ptr() as usize,
        1
    );

    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0xa0, [0u32; 12]);
    let mut offset = crate::platform::GuestLocal::at_frame_unwritten(0x70, [0u32; 12]);
    let out = matrix.as_mut_ptr() as u32;
    call_f32x3_u32(0x801C_0BD0, position[0], position[1], position[2], out);
    // observed: each setter takes a pointer to one halfword.
    let mut half = crate::platform::GuestLocal::at_frame(0x18, [0u16; 1]);
    half[0] = angle3[1];
    abi_call2!(0x8016_EDD0, out, half.as_mut_ptr() as usize);
    let half = crate::platform::GuestLocal::at_frame(0x14, angle3[0]);
    abi_call2!(0x8016_ECB0, out, half.as_mut_ptr() as usize);

    call_f32x3_u32(0x801C_0BD0, zero, eight, zero, offset.as_mut_ptr() as u32);
    abi_call3!(0x801C_0540, out, offset.as_mut_ptr() as u32, out);
    let half = crate::platform::GuestLocal::at_frame(0x10, angle3[2]);
    let offset = crate::platform::GuestLocal::at_frame_unwritten(0x40, [0u32; 12]);
    abi_call2!(0x8016_EEF0, out, half.as_mut_ptr() as usize);
    call_f32x3_u32(
        0x801C_0BD0,
        zero,
        minus_eight,
        zero,
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(0x801C_0540, out, offset.as_mut_ptr() as u32, out);

    abi_call2!(0x8016_A170, this + DaRotBarnar::OFFSET_UNK_3F0, out);
    abi_call2!(
        0x8016_A150,
        this + DaRotBarnar::OFFSET_UNK_3F0,
        this + DBaseActor::OFFSET_SCALE
    );
    abi_call2!(0x8016_A1A0, this + DaRotBarnar::OFFSET_UNK_3F0, 0);
    abi_call1!(crate::platform::rel(0x8072_C180), this);

    // observed: the second mount uses the radial offset (0.0, 13.0).
    let radius = crate::platform::GuestLocal::at_frame(0x20, [zero, thirteen]);
    let _ = radius.as_ptr();
    let angle = if rot_barnar.unk_4d0() == 0 {
        rot_barnar.unk_4a0() as i16 as i32
    } else {
        (rot_barnar.unk_4a0() as i16 as i32) - 0x8000
    } as u16;
    let radians = angle as f32 * inverse256;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);
    let mut radial = crate::platform::GuestLocal::at_frame(0x30, [zero; 3]);
    let offset_x = radius[0];
    let offset_y = radius[1];
    radial[0] = rot_barnar.unk_4a8() + (offset_x * cosine - offset_y * sine);
    radial[1] = rot_barnar.unk_4ac() + (offset_x * sine + offset_y * cosine);
    radial[2] = rot_barnar.unk_4b0();
    abi_call3!(0x8006_4AF0, radial.as_mut_ptr() as usize, 0, 1);
    call_f32x3_u32(0x801C_0BD0, radial[0], radial[1], radial[2], out);
    let half = crate::platform::GuestLocal::at_frame(0xc, angle);
    abi_call2!(0x8016_EEF0, out, half.as_mut_ptr() as usize);
    abi_call2!(0x8016_A170, this + DaRotBarnar::OFFSET_UNK_430, out);
    abi_call2!(
        0x8016_A150,
        this + DaRotBarnar::OFFSET_UNK_430,
        this + DaRotBarnar::OFFSET_UNK_4C0
    );
    abi_call2!(0x8016_A1A0, this + DaRotBarnar::OFFSET_UNK_430, 0);
    abi_call1!(crate::platform::rel(0x8072_BEA0), this);
}

/// Rebuilds the per-record radial motion offsets for the current angle.
///
/// Rotates the `+0x4A0` angle (flipped by `0x8000` when `+0x4D0` is set), then
/// fills `+0x4CC` records of stride `0xA4` with the position offset of a ring
/// whose radius starts at `19.0` and grows by an eight-entry table step.
///
/// # Original
/// - Ghidra: `FUN_8072c000` at `0x8072C000` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c000_FUN_8072c000.c`
///
/// # Arguments
/// * `this` - object with `+0xAC`/`+0xB0` position, `+0x4A0` angle,
///   `+0x4A8`/`+0x4AC` offsets, `+0x4CC` record count and `+0x4D0` half-turn flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4F0`/`+0x4F4` of every record and calls the cosine/sine helpers.
///
/// # Safety
/// `this` must have `+0x4CC` valid records of `0xA4` bytes from `this`.
///
/// # Confidence
/// medium - both `qr3` loads are u16 (GQR3 = 0x00050005); the eight-entry table
/// at `0x807CD4C0` is read as signed integers (its last word is the `19.0`
/// float cell, transcribed literally).
pub unsafe fn rot_barnar_rebuild_radial_offsets(this: usize) {
    let rot_barnar = DaRotBarnar::at(this);
    let f_base = FBase::at(this);
    let base_actor = DBaseActor::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_D480));
    let mut radius = platform::read_f32(crate::platform::rel(0x807C_D4DC));
    let angle = if rot_barnar.unk_4d0() == 0 {
        rot_barnar.unk_4a0() as i16 as i32
    } else {
        (rot_barnar.unk_4a0() as i16 as i32) - 0x8000
    } as u16;
    let radians = angle as f32 * platform::read_f32(crate::platform::rel(0x807C_D49C));
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);

    // observed: `lwzx` + `xoris 0x8000` + the 2^52 double is the signed-int
    // to float ladder; the index is `(this[4] & 7)` and bit 8 of `this[4]` adds
    // the 0.25 cell at 0x807CD4E0.
    let mut step =
        crate::game::layouts::RecRotBarnarRebuildRadialOffsetsBlock::at(crate::platform::rel(0x807C_D4C0)).unk_0((f_base.params() & 7) as usize) as i32
            as f32;
    if (f_base.params() >> 8) & 1 != 0 {
        step += platform::read_f32(crate::platform::rel(0x807C_D4E0));
    }

    let position_x = rot_barnar.unk_4a8();
    let position_y = rot_barnar.unk_4ac();
    for record in 0..rot_barnar.unk_4cc() as i32 {
        let base = this + record as usize * 0xA4;
        SRotBarnarRecordS::at(base as usize).set_field_4f0((position_x + (zero * cosine - radius * sine)) - base_actor.pos().x());
        SRotBarnarRecordS::at(base as usize).set_field_4f4((position_y + (zero * sine + radius * cosine)) - base_actor.pos().y());
        radius += step;
    }
}

/// Starts the rotating fire cannon: decodes the variant/flip bits, sizes the
/// two motion records and dispatches the initial state.
///
/// Runs the sibling defaults pass, derives `variant = flags & 7` and
/// `flip = (flags >> 4) & 1`, clears the gun angle, sets the unit scale and the
/// `min(16 * (variant + 4), 128) / 64` size factor, seeds the near/far planes,
/// builds the two `0x8007FA40` motion ranges (which differ per flip arm),
/// rebuilds the collision array, installs the three callbacks, binds the model
/// and clip pair at frame `1.0` and dispatches interface state `0x80830918`.
///
/// # Original
/// - Ghidra: `FUN_8072b670` at `0x8072B670` (600 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072b670_FUN_8072b670.c`
///
/// # Arguments
/// * `actor` - the fire cannon; flags `+0x04`, scale `+0xDC..+0xE4`,
///   position `+0xB4`, angle `+0x104`, motion records `+0x11A4`/`+0x1288`,
///   callbacks `+0x12D4..+0x12DC`, model `+0x3F0`, clip `+0x474`, interface
///   `+0x394`.
///
/// # Returns
/// `1` - create success.
///
/// # Side effects
/// Writes the scale, size, planes, angle, flip word, motion ranges and the three
/// callback slots; commits the interface state.
///
/// # Safety
/// The interface at `+0x394` must expose a valid `+0x18` slot and the NW4R
/// model/clip objects must be constructible at `+0x3F0`/`+0x474`.
///
/// # Confidence
/// high - every operand is a literal or an image constant and all eight call
/// targets are named. The raw words show the two arms the other way round from
/// the wave-154 prose: the `flip == 0` arm's second range is `(-8, 24, 8, 8)`
/// and the flipped arm's is `(-8, 8, 8, -8)`.
pub unsafe fn rot_barnar_start_cannon(actor: usize) -> u32 {
    let rot_barnar = DaRotBarnar::at(actor);
    let base_actor = DBaseActor::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8072_B8D0u32), || rot_barnar_load_fire_cannon_model(actor));

    let flags = FBase::at(actor).params();
    let variant = flags & 0x7;
    let flip = (flags >> 4) & 0x1;

    rot_barnar.set_unk_4a0(0);
    DActor::at(actor).set_facing(1);

    // observed: 0x807CD46C is 1.0f.
    let one = platform::read_f32(crate::platform::rel(0x807C_D46C));
    base_actor.scale().set_x(one);
    base_actor.scale().set_y(one);
    base_actor.scale().set_z(one);

    // 16.0 * (variant + 4), clamped to 128.0, then divided by 64.
    let mut size = platform::read_f32(crate::platform::rel(0x807C_D470)) * (variant + 4) as f32;
    let limit = platform::read_f32(crate::platform::rel(0x807C_D474));
    if limit < size {
        size = limit;
    }
    size *= platform::read_f32(crate::platform::rel(0x807C_D478));

    rot_barnar.set_unk_4c0(one);
    rot_barnar.set_unk_4c4(size);
    rot_barnar.set_unk_4c8(one);
    base_actor.pos().set_z(platform::read_f32(crate::platform::rel(0x807C_D47C)));
    rot_barnar.set_unk_4d0(flip);

    let zero = platform::read_f32(crate::platform::rel(0x807C_D480));
    let range8 = platform::read_f32(crate::platform::rel(0x807C_D484));
    let minus8 = platform::read_f32(crate::platform::rel(0x807C_D488));
    let range24 = platform::read_f32(crate::platform::rel(0x807C_D48C));
    let range16 = platform::read_f32(crate::platform::rel(0x807C_D470));

    if flip == 0 {
        crate::game::layouts::RecRotBarnarStartCannonActor::at(actor as usize).set_angle( 0);
    } else {
        crate::game::layouts::RecRotBarnarStartCannonActor::at(actor as usize).set_angle( 0x8000);
    }
    base_actor.center_offset().set_x(zero);
    base_actor.center_offset().set_y(range8);
    base_actor.center_offset().set_z(zero);

    // observed: the first range is identical in both arms.
    call_f64x4_u32x8(
        0x8007_FA40,
        minus8 as f64,
        range16 as f64,
        range8 as f64,
        zero as f64,
        (actor + DaRotBarnar::OFFSET_UNK_11A4) as u32,
        actor as u32,
        0,
        0,
        0,
        1,
        0,
        0,
    );
    if flip == 0 {
        call_f64x4_u32x8(
            0x8007_FA40,
            minus8 as f64,
            range24 as f64,
            range8 as f64,
            range8 as f64,
            (actor + DaRotBarnar::OFFSET_UNK_1288) as u32,
            actor as u32,
            0,
            0,
            0,
            1,
            0,
            0,
        );
    } else {
        call_f64x4_u32x8(
            0x8007_FA40,
            minus8 as f64,
            range8 as f64,
            range8 as f64,
            minus8 as f64,
            (actor + DaRotBarnar::OFFSET_UNK_1288) as u32,
            actor as u32,
            0,
            0,
            0,
            1,
            0,
            0,
        );
    }

    crate::platform::in_frame(crate::platform::rel(0x8072_BF60u32), || rot_barnar_rebuild_collision_array(actor));
    abi_call1!(0x8007_F900, actor + DaRotBarnar::OFFSET_UNK_11A4);
    abi_call2!(0x8007_FD80, actor + DaRotBarnar::OFFSET_UNK_1288, actor + DaRotBarnar::OFFSET_UNK_4A0);
    abi_call1!(0x8007_F900, actor + DaRotBarnar::OFFSET_UNK_1288);

    // observed: the three callback words are written after the collision
    // rebuild, so that pass still sees the old (null) slots.
    rot_barnar.set_unk_12d4(crate::platform::rel(0x8072_BF40));
    rot_barnar.set_unk_12d8(crate::platform::rel(0x8072_BF30));
    rot_barnar.set_unk_12dc(crate::platform::rel(0x8072_BF50));

    abi_call2!(0x8016_A000, actor + DaRotBarnar::OFFSET_UNK_3F0, actor + DaRotBarnar::OFFSET_UNK_136C);
    abi_call3!(0x8016_7B60, actor + DaRotBarnar::OFFSET_UNK_474, 0, 0);
    // observed: the frame argument is `lfs f1,36(r31)` = 0x807CD46C = 1.0f.
    call_f32_u32x2(
        0x8016_9F80,
        one,
        (actor + DaRotBarnar::OFFSET_UNK_430) as u32,
        (actor + DaRotBarnar::OFFSET_UNK_474) as u32,
    );
    vmethod1(actor + DaRotBarnar::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8083_0918));
    1
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8072c1f0` at `0x8072C1F0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072c1f0_FUN_8072c1f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn rot_barnar_noop() {}
