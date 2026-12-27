//! daWakiAnkoh_c: rail-placement spawner in the d_basesNP rel.
//! It places a column of records for the current stage world and spawns its actors when the camera reaches the recorded start height.
//! States: da_waki_ankoh_execute_state_wait is the watch step, s_f_state_virtual_id_da_waki_ankoh_destruct the state destructor.
//! The per-frame entry points are da_waki_ankoh_execute_state_waki (placement gate) and da_waki_ankoh_execute_state_wait (watched-actor check).
//! Start reading at da_waki_ankoh_execute_state_waki, then waki_ankoh_reset_and_spawn_from_pattern_80746640 for the placement builder.

#![allow(unused_imports)]

use crate::game::layouts::{AgPlayerMgr, DActor, DBaseActor, DaWakiAnkoh, WakiAnkohCamera, WakiAnkohInterface, WakiAnkohScene, WakiAnkohSlot, WakiAnkohStage};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{D_BC_CHECK_WATER};
use crate::game::bases::*;
use crate::platform::rel;


/// Starts the placement pass once the camera has risen far enough above the recorded start height.
/// It then builds the placement records and signals the interface with the placement-ready event,
/// provided the wait timer has run out.
///
/// # Original
/// - Ghidra: `FUN_80747260` at `0x80747260` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747260_FUN_80747260.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the placement builder `0x80746640` and one interface virtual.
///
/// # Safety
/// The interface object must be live.
///
/// # Confidence
/// medium - the gate arithmetic, the event pointer and the virtual call are
/// literal; Ghidra prints [`waki_ankoh_tick_wait_or_scroll_x_advanced_80746510`] without arguments, and the receiver
/// is restored from that function's own export.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen, so the difference is how far the screen went sideways.
pub unsafe fn da_waki_ankoh_execute_state_waki(actor: usize) {
    let wa = DaWakiAnkoh::at(actor);
    let camera_y = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x38);
    let reference = platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEA8);
    if !(camera_y - reference < platform::read_f32(rel(0x807C_E47C))) && waki_ankoh_tick_wait_or_scroll_x_advanced_80746510(actor) {
        abi_call1!(rel(0x8074_6640), actor);
        let interface = wa.unk_394() as usize;
        let interface_obj = WakiAnkohInterface::at(interface as usize);
        abi_call2!(
            interface_obj.unk_18() as usize,
            actor + crate::enemies::common_ag::STATE_MGR,
            rel(0x8083_16A0u32)
        );
    }
}

/// Signals the interface with the gone event when there is no watched actor or the watched actor
/// cannot be found. Otherwise it signals the same event when the watched actor's y is below the
/// camera height plus camera scale.
///
/// # Original
/// - Ghidra: `FUN_80747310` at `0x80747310` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747310_FUN_80747310.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; watched pointer `+0x3DC`, interface
///   object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One interface virtual call with the `0x80831660` event, at most once.
///
/// # Safety
/// The interface object must be live.
///
/// # Confidence
/// medium - the three branches and the event pointer are literal; the
/// watched-actor lookup `0x80162D00` is identified only by its argument shape.
pub unsafe fn da_waki_ankoh_execute_state_wait(actor: usize) {
    let wa = DaWakiAnkoh::at(actor);
    let interface = wa.unk_394() as usize;
    let interface_obj = WakiAnkohInterface::at(interface as usize);
    let signal = interface_obj.unk_18() as usize;
    let watched = wa.unk_3dc();
    if watched == 0 {
        abi_call2!(signal, actor + crate::enemies::common_ag::STATE_MGR, rel(0x8083_1660u32));
        return;
    }
    let target = abi_call1!(0x8016_2D00, watched) as usize;
    let target_body = DBaseActor::at(target as usize);
    if target == 0 {
        abi_call2!(signal, actor + crate::enemies::common_ag::STATE_MGR, rel(0x8083_1660u32));
        return;
    }
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_obj = WakiAnkohCamera::at(camera as usize);
    let camera_y = camera_obj.unk_38();
    let camera_scale = camera_obj.unk_40();
    if target_body.pos().x() < camera_y + camera_scale {
        abi_call2!(signal, actor + crate::enemies::common_ag::STATE_MGR, rel(0x8083_1660u32));
    }
}


// ---------------------------------------------------------------------------
// Rectangle-gated spawner (0x807476B0..0x80747E20)
// ---------------------------------------------------------------------------

/// Destroys a state object when it is not null and frees its storage when the free flag is
/// positive. It returns the object unchanged.
///
/// # Original
/// - Ghidra: `FUN_807476b0` at `0x807476B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807476b0_FUN_807476b0.c`
///
/// # Arguments
/// * `state` - object pointer; may be null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object of the class owned by this slot.
///
/// # Confidence
/// high - the null guard, the call order and the sign test are literal.
pub unsafe fn s_f_state_virtual_id_da_waki_ankoh_destruct(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_807477d0` at `0x807477D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807477d0_FUN_807477d0.c`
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

/// Forwards the object to the interface's first dispatch slot and returns the result.
///
/// # Original
/// - Ghidra: `FUN_807477d0` at `0x807477D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807477d0_FUN_807477d0.c`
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
pub unsafe fn s_f_state_id_da_waki_ankoh_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80747800` at `0x80747800` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747800_FUN_80747800.c`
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

/// Forwards the object to the interface's second dispatch slot and returns the result.
///
/// # Original
/// - Ghidra: `FUN_80747800` at `0x80747800` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747800_FUN_80747800.c`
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
pub unsafe fn s_f_state_id_da_waki_ankoh_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Counts the wait timer down and reports success when it has run out. Otherwise it reports whether
/// the camera has risen past the start height.
///
/// # Original
/// - Ghidra: `FUN_80746510` at `0x80746510` (72 bytes)
/// - Extent: `0x80746510..0x80746558` (72 bytes), closing `blr` at `0x80746554`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746510_FUN_80746510.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor.
///
/// # Returns
/// `true` when the timer expired or the camera passed the threshold.
///
/// # Side effects
/// Writes `+0x3D4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the decrement and compare are literal; the camera field roles
/// (`0x80429E00 + 0x38`) are inferred from use in neighbouring actors.
pub unsafe fn waki_ankoh_tick_wait_or_scroll_x_advanced_80746510(actor: usize) -> bool {
    let wa = DaWakiAnkoh::at(actor);
    let remaining = wa.unk_3d4() - 1;
    wa.set_unk_3d4(remaining);
    if remaining < 1 {
        return true;
    }
    let camera_y = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x38);
    platform::read_f32(rel(0x807C_E3B0)) <= camera_y - wa.unk_3d8()
}

/// Checks whether any spawned record in the actor's list would be seen on screen at a given x
/// position. It returns 0 if a record that is inside the column band is still above the visible
/// camera range, otherwise 1.
///
/// # Original
/// - Ghidra: `FUN_80746560` at `0x80746560` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746560_FUN_80746560.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; count at `+0x3E0`, records at
///   `+0x3E4`.
/// * `position` - pointer to the world x coordinate to test.
///
/// # Returns
/// 0 when a record is outside the camera window, otherwise 1.
///
/// # Side effects
/// None.
///
/// # Safety
/// Every recorded object must be live; `position` must be readable.
///
/// # Confidence
/// medium - the band arithmetic and both early returns are literal; the
/// camera field roles and the record flag bit are inferred.
pub unsafe fn waki_ankoh_is_height_clear_of_spawned_80746560(actor: usize, position: usize) -> u32 {
    let wa = DaWakiAnkoh::at(actor);
    let x = platform::read_f32(position);
    let count = wa.unk_3e0();
    if count > 0 {
        let half = platform::read_f32(rel(0x807C_E3CC));
        let width = platform::read_f32(rel(0x807C_E3C0));
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let camera_obj = WakiAnkohCamera::at(camera as usize);
        let camera_y = camera_obj.unk_38();
        let camera_scale = camera_obj.unk_40();
        for index in 0..count as usize {
            let record = crate::game::layouts::DaWakiAnkoh::at(actor).unk_3e4_at(index) as usize;
            let y = DBaseActor::at(record).pos().y();
            let upper = y + half;
            let lower = y - half;
            if (upper <= x && x - width <= upper) || (lower <= x && x - width <= lower) {
                if (crate::game::layouts::DBaseActor::at(record).word_4() >> 0x1C & 1) == 0
                    && camera_y + platform::read_f32(rel(0x807C_E3C8)) * camera_scale
                        <= DBaseActor::at(record).pos().x()
                {
                    return 0;
                }
                if camera_y + platform::read_f32(rel(0x807C_E3C4)) * camera_scale
                    <= DBaseActor::at(record).pos().x()
                {
                    return 0;
                }
            }
        }
    }
    1
}

/// Spawns up to 100 chained actors of type 0x145 and appends each one to the record list.
///
/// # Original
/// - Ghidra: `FUN_80746890` at `0x80746890` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746890_FUN_80746890.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; count `+0x3E0`, array `+0x3E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates up to 100 actors and grows the stored count.
///
/// # Safety
/// `actor` must be live; the spawn helper must be initialised.
///
/// # Confidence
/// high - the type word, the 100-iteration cap, the two stores and the chain
/// are literal.
pub unsafe fn waki_ankoh_spawn_chain_actors_80746890(actor: usize) {
    let wa = DaWakiAnkoh::at(actor);
    let mut previous = 0usize;
    for _ in 0..100 {
        let spawned = abi_call2!(0x8016_2D50, 0x145, previous) as usize;
        if spawned == 0 {
            return;
        }
        let offset = (wa.unk_3e0() as u32) << 2;
        let base = (actor as u32).wrapping_add(DaWakiAnkoh::OFFSET_UNK_3E4 as u32);
        platform::write_u32(base.wrapping_add(offset) as usize, spawned as u32);
        wa.set_unk_3e0(wa.unk_3e0().wrapping_add(1));
        previous = spawned;
    }
}

/// Clears the record list and the four trailing counters, spawns the chain of records, reads the
/// scene name, and then places one spawned record for each occupied slot of the current world
/// variant. It stores the first word of the last placed record in the watched id.
///
/// # Original
/// - Ghidra: `FUN_80746640` at `0x80746640` (592 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746640_FUN_80746640.c`
///
/// # Arguments
/// * `actor` - the rail-placement actor; count `+0x3E0`, array `+0x3E4`,
///   spawned-record word `+0x3DC`, surface byte `+0x38F`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears 388 bytes of the record block and spawns up to 103 actors (the
/// `+0x3E4` chain plus one per descriptor slot).
///
/// # Safety
/// The scene object cell `0x80429E00` must be live and `0x80746890` may
/// allocate up to 100 actors of type `0x145`.
///
/// # Confidence
/// medium - all 148 words decoded, the trampoline decoded instruction by
/// instruction and all four tables plus the three floats read; the per-slot
/// dispatch at `0x80746810` now goes through [`interface_call4`] instead of a
/// hand-rolled `{0,-1,target}` shortcut. `0x80746910`, `0x80747120` and
/// `0x800B2EE0` stay address-only, and `0x80747120`'s return register is a
/// documented quirk (`// observed:` below).
pub unsafe fn waki_ankoh_reset_and_spawn_from_pattern_80746640(actor: usize) {
    let wa = DaWakiAnkoh::at(actor);
    wa.set_unk_3e0(0 as i32);
    for pass in 0..2usize {
        for k in 0..48usize {
            platform::write_u32(actor + DaWakiAnkoh::OFFSET_UNK_3E4 + pass * 0xC0 + k * 4, 0);
        }
    }
    wa.set_unk_564(0);
    wa.set_unk_568(0);
    wa.set_unk_56c(0);
    wa.set_unk_570(0);

    crate::platform::in_frame(rel(0x8074_6890u32), || waki_ankoh_spawn_chain_actors_80746890(actor));

    let mut name = GuestLocal::new([0u8; 50]);
    abi_call3!(rel(0x8074_6910), actor, name.as_mut_ptr() as u32, 50);

    // observed: 0x807CE438 = `{0,0,0,1,1,1,0,1}` and 0x807CE3D0 = `{2,2,3,3}`.
    let world = abi_call1!(0x800B_2EE0, 8) as usize;
    let variant = platform::read_u32(rel(0x807C_E438) + world * 4) as usize;
    let count = platform::read_u32(rel(0x807C_E3D0) + variant * 4) as usize;
    let list = rel(0x807C_E3E0) + variant * 12;

    let scene = platform::read_u32(0x8042_9E00) as usize;
    let scene_obj = WakiAnkohScene::at(scene as usize);
    let mut x = platform::read_f32(rel(0x807C_E458))
        + (scene_obj.unk_38() + scene_obj.unk_40());
    let z = platform::read_f32(rel(0x807C_E45C));
    let pitch = platform::read_f32(rel(0x807C_E460));

    for i in 0..count {
        let index = platform::read_i32(list + i * 4);
        if index != -1 {
            // 0x80746800..0x80746810: r4 = &probe, r5 = name, r6 = 50,
            // r12 = 0x807CE410 + 12*index, r3 = actor. interface_call4 runs
            // the dispatcher instead of assuming every record is `{0,-1,target}`.
            let mut probe = GuestLocal::new([0.0f32; 1]);
            let hit = interface_call4::<u32>(
                rel(0x807C_E410),
                actor as u32,
                index as u32 * 12,
                probe.as_mut_ptr() as u32,
                name.as_mut_ptr() as u32,
                50,
            );
            if hit != 0 {
                let position = GuestLocal::new([x, probe[0], z]);
                let spawned =
                    abi_call2!(rel(0x8074_7120), actor, position.as_ptr() as u32) as usize;
                if spawned != 0 {
                    // observed: 0x80747120 is typed void but leaves the spawned
                    // object pointer in r3; the body reads its first word.
                    wa.set_unk_3dc((platform::read_u32(spawned)) as i32);
                }
            }
        }
        x += pitch;
    }
}

/// Releases the `waterbubble` effect actor.
///
/// Advances the `+0x3B4` model object through its `+0x1C` slot, dispatches the
/// interface descriptor embedded at `+0x42C`, then runs the generic actor step
/// `0x8006CD40`.
///
/// # Original
/// - Ghidra: `FUN_8064b660` at `0x8064B660` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b660_FUN_8064b660.c`
///
/// # Arguments
/// * `this` - actor built by `class_init_8064b1c0` (0x440 bytes); model object at
///   `+0x3B4`, descriptor record at `+0x42C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The model slot `+0x1C` runs, the descriptor target runs, and `0x8006CD40`
/// runs the shared actor step.
///
/// # Safety
/// `+0x3B4` must hold a live vtable and `+0x42C` must hold one of the
/// `0x807C_85A0` records.
///
/// # Confidence
/// high - `addi r12,r31,1068` is `this + 0x42C` (not `+0x438`), `mr r3,r31`
/// leaves `this` in `r3`, and the `+0x1C` slot plus the `0x8006CD40` call are
/// literal. `class_init_8064b1c0` copies `0x802F_D328..0x802F_D330` into the record and
/// the class initialiser overwrites it with
/// `0x807C_85A0 + (*(this + 4) & 3) * 12`, whose four records are
/// `{0, -1, 0x8064_B6C0}`, `{0, -1, 0x8064_B6F0}`, `{0, -1, 0x8064_B720}` and
/// `{0, -1, 0x8064_B750}`; the dispatch below reproduces `0x802D_CBFC`
/// (negative index = literal function address).

/// Fills a per-slot output array with 1 where a sample point along the camera column is free of
/// records, and 0 where it is outside the camera range or blocked.
///
pub unsafe fn waki_ankoh_fill_column_free_flags_80746910(actor: usize, out: usize) {
    let wa = DaWakiAnkoh::at(actor);
    // observed: the opening `0x802DCD70` and closing `0x802DCDBC` are the
    // `_savegpr_26`/`_restgpr` compiler fragments; `r3`/`r4` survive them, so
    // the real arguments are `actor` and `out`.
    let mut bounds = GuestLocal::new([0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view() as u32,
        wa.unk_3d0() & 0xFF,
        bounds.as_mut_ptr() as u32
    );

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_obj = WakiAnkohCamera::at(camera as usize);
    let ceiling = camera_obj.unk_3c();
    let lower = ceiling - camera_obj.unk_44();
    let step = platform::read_f32(rel(0x807C_E3C0));
    let count = (bounds[3] * platform::read_f32(rel(0x807C_E464))) as i32;

    let mut sample = GuestLocal::new([bounds[1]]);
    for index in 0..count {
        if sample[0] - step >= ceiling || sample[0] <= lower {
            platform::write_u32(out + index as usize * 4, 0);
        } else if waki_ankoh_is_height_clear_of_spawned_80746560(actor, sample.as_ptr() as usize) != 0 {
            platform::write_u32(out + index as usize * 4, 1);
        } else {
            platform::write_u32(out + index as usize * 4, 0);
        }
        sample[0] -= step;
    }
}

/// Picks one occupied column of the stage grid in front of the actor, clears its entry, and returns
/// its y position through the output pointer. It returns false when no column is occupied.
///
/// # Original
/// - Ghidra: `FUN_80746f90` at `0x80746F90` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746f90_FUN_80746f90.c`
///
/// # Arguments
/// * `this` - actor; player-slot word `+0x3D0`.
/// * `out` - address of the `f32` result.
/// * `grid` - address of the `i32` column array indexed from the computed
///   starting column.
///
/// # Returns
/// `true` when at least one column was occupied, `false` otherwise.
///
/// # Side effects
/// Calls `0x8008_E890` and `0x800B_2EE0`, clears one grid word and writes one
/// float through `out`.
///
/// # Safety
/// `out` must be writable for four bytes and `grid` readable for
/// `start + camera[0x44]/32` words.
///
/// # Confidence
/// high - the rectangle call, the two truncating `/32` conversions
/// (`0x807C_E464` = 0.03125), the scan, the random pick and the
/// `32.0`/`16.0` result (`0x807C_E3C0`/`0x807C_E3CC`) are literal. The stack
/// array holds 50 words, exactly the maximum `camera[0x44]/32`.
pub unsafe fn waki_ankoh_take_random_set_row_height_80746f90(this: usize, out: usize, grid: usize) -> bool {
    let wa = DaWakiAnkoh::at(this);
    let mut rect = GuestLocal::new([0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        wa.unk_3d0() & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_obj = WakiAnkohCamera::at(camera as usize);
    let step = platform::read_f32(rel(0x807C_E464)); // 0.03125
    let rows = (camera_obj.unk_44() * step) as i32;
    let start = ((rect[1] - (camera_obj.unk_3c() - platform::read_f32(rel(0x807C_E3CC))))
        .abs()
        * step) as i32;

    let mut cells = [0i32; 50];
    let mut count = 0usize;
    let mut offset = 0i32;
    while offset < rows {
        let cell = start.wrapping_add(offset);
        if platform::read_u32((grid as isize + cell as isize * 4) as usize) != 0 {
            // observed: the original indexes its 50-word stack array without a
            // bounds check; `rows <= 50` for every camera band.
            cells[count] = cell;
            count += 1;
        }
        offset += 1;
    }

    if count > 0 {
        let pick = abi_call1!(0x800B_2EE0, count as u32) as usize;
        let cell = cells[pick];
        platform::write_u32((grid as isize + cell as isize * 4) as usize, 0);
        platform::write_f32(
            out,
            rect[1] - platform::read_f32(rel(0x807C_E3C0)) * cell as f32
                - platform::read_f32(rel(0x807C_E3CC)),
        );
    }

    count > 0
}

/// Picks a free slot from the caller's table near the actor and writes its y centre to the output.
/// It falls back to waki_ankoh_take_random_set_row_height_80746f90 when the table has no free slot.
///
/// # Original
/// - Ghidra: `FUN_80746c20` at `0x8074_6C20` (424 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746c20_FUN_80746c20.c`
///
/// # Arguments
/// * `this` - object whose player byte at `+0x3D0` selects the rectangle.
/// * `out` - receives the chosen slot's y centre.
/// * `table` - caller-owned word slots, indexed in 1/32 world units.
/// * `param_4` - forwarded unchanged to [`waki_ankoh_take_random_set_row_height_80746f90`].
///
/// # Returns
/// `1` when a slot was claimed, `0` otherwise.
///
/// # Side effects
/// Calls `0x8008E890`, `0x800B30E0`, `0x800B2EE0`; clears one `table` word;
/// writes `out`; the fallback inherits [`waki_ankoh_take_random_set_row_height_80746f90`]'s effects.
///
/// # Safety
/// `out` and `table` must be valid for the indices this body derives, and the
/// stage tables behind `0x8042A1C8`/`0x80429E98` must be live.
///
/// # Confidence
/// high - the paired-single prologue is the `_savefpr_31`/GQR-0 noise; the
/// three `F63` words are `fabs f2,f1` (`0xFC40_0A10`), `frsp f2,f2`
/// (`0xFC40_1018`) and two `fctiwz` (`0xFC00_001E`, `0xFC20_081E`), so the two
/// truncations are literal. `0x807C_E470` is `0x4330000080000000`
/// (`2^52 + 2^31`), the signed int-to-`f64` idiom, so `chosen as f32` is
/// exact; the remaining constants are `0.5` (`0x807C_E468`), `0.03125`
/// (`0x807C_E464`), `32.0` (`0x807C_E3C0`) and `16.0` (`0x807C_E3CC`).
pub unsafe fn waki_ankoh_pick_free_slot_80746c20(
    this: usize,
    out: usize,
    table: usize,
    param_4: usize,
) -> u32 {
    let wa = DaWakiAnkoh::at(this);
    // observed: same three-instruction stage lookup as big_hana_mgr_create_actor_from_sprite/waki_kokoopa_fire_refresh_rect_80749510.
    let player = platform::read_u32(0x8042_A1C8) as usize;
    let rec_player = AgPlayerMgr::at(player as usize);
    let index = rec_player.unk_120e() as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
    let stage = if WakiAnkohStage::at(stage as usize).unk_2c() == 0 {
        0
    } else {
        stage
    };

    // observed: four-float rectangle; only the y element is used here.
    let mut rect = GuestLocal::at_frame_unwritten(8, [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage,
        wa.unk_3d0() & 0xFF,
        rect.as_mut_ptr() as u32
    );
    let y = rect[1];

    let now = call0_f32(0x800B_30E0);
    let speed = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x44);
    let span = platform::read_f32(rel(0x807C_E464));
    let fctiwz = |x: f32| if x.is_nan() { i32::MIN } else { x as i32 };
    let count = fctiwz(platform::read_f32(rel(0x807C_E468)) * speed * span);
    let start = fctiwz((y - now).abs() * span) as u32;

    // The PPC advances r5 past the 50 reserved words if more slots match.
    // Keep those writes in guest memory, never beyond a host array.
    #[cfg(feature = "guest-memory")]
    let slots = GuestLocal::at_frame_unwritten(0x18, [0u32; 50]);
    #[cfg(feature = "guest-memory")]
    let candidates = slots.as_mut_ptr() as u32;
    let slot = |index: u32| (table as u32).wrapping_add(index.wrapping_mul(4)) as usize;
    let mut found = 0u32;
    for offset in 0..count {
        let index = start.wrapping_add(offset as u32);
        if platform::read_u32(slot(index)) != 0 {
            #[cfg(feature = "guest-memory")]
            platform::write_u32(candidates.wrapping_add(found.wrapping_mul(4)) as usize, index);
            found += 1;
        }
    }

    if found == 0 {
        let answer = abi_call4!(rel(0x8074_6F90), this, out, table, param_4);
        return ((answer.wrapping_neg() | answer) >> 31) & 1;
    }

    let pick = abi_call1!(0x800B_2EE0, found);
    #[cfg(feature = "guest-memory")]
    let chosen = platform::read_u32(candidates.wrapping_add(pick.wrapping_mul(4)) as usize);
    #[cfg(not(feature = "guest-memory"))]
    let chosen = (0..count)
        .map(|offset| start.wrapping_add(offset as u32))
        .filter(|&index| platform::read_u32(slot(index)) != 0)
        .nth(pick as usize)
        .unwrap();
    platform::write_u32(slot(chosen), 0);
    platform::write_f32(
        out,
        (y - platform::read_f32(rel(0x807C_E3C0)) * chosen as i32 as f32)
            - platform::read_f32(rel(0x807C_E3CC)),
    );
    1
}

/// Copies a point, lowers its y to the floor minus 40 when the floor probe succeeds and the point
/// is above that level, and spawns effect 0x145 at the point.
///
/// # Original
/// - Ghidra: `FUN_80747120` at `0x80747120` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747120_FUN_80747120.c`
///
/// # Arguments
/// * `this` - actor whose `+0x38F` byte selects the probe mode.
/// * `position` - three consecutive `f32` (x, y, z) to copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80075270` and `0x80064610`.
///
/// # Safety
/// `position..position+12` must be readable.
///
/// # Confidence
/// high - the probe is the same `call_f32x2_u32x2(D_BC_CHECK_WATER, x, y, mode,
/// &out)` shape already used at `para_bomb_spawner_is_any_player_in_rect_8074b770`; the `40.0` bound is
/// `0x807CE480` and the clamp branch is the `fcmpo` + `bc` pair.
pub unsafe fn waki_ankoh_spawn_actor_0x145_below_water_80747120(this: usize, position: usize) -> u32 {
    let act = DActor::at(this);
    // `addi r5,r1,0xC`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(0xC, [
        platform::read_f32(position),
        platform::read_f32(position + 4),
        platform::read_f32(position + 8),
    ]);

    let camera_x = call_f32_0(0x800B_30C0);
    let camera_y = call_f32_0(0x800B_30E0);
    // observed: 0x807CE47C is 0.0, the initial value of the probe result.
    let mut floor = GuestLocal::new(platform::read_f32(rel(0x807C_E47C)));

    let hit = call_f32x2_u32x2(
        D_BC_CHECK_WATER,
        camera_x,
        camera_y,
        act.layer() as u32,
        ((floor.as_mut_ptr() as *mut f32)) as u32,
    );

    if hit != 0 {
        // observed: 0x807CE480 is 40.0; the clamp applies only when the
        // ceiling is strictly below the point.
        let ceiling = *floor - platform::read_f32(rel(0x807C_E480));
        if ceiling < point[1] {
            point[1] = ceiling;
        }
    }

    // unknown: 0x80064610 spawns/queues an effect by id (0x145) with the
    // type word 0x10001010 and the three-float point.
    abi_call5!(
        0x8006_4610,
        0x145u32,
        0x1000_1010u32,
        point.as_ptr() as u32,
        0u32,
        0u32
    )
}

/// Returns 1 when any active player's position lies inside the stage rectangle for the actor's
/// player slot, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80746400` at `0x80746400` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80746400_FUN_80746400.c`
///
/// # Arguments
/// * `this` - actor; the rectangle selector is `u8 @ +0x3D0`.
///
/// # Returns
/// `1` when a player's `+0xAC`/`+0xB0` falls inside the rectangle, else `0`.
///
/// # Side effects
/// Reads the globals at `0x8042A1C8`, `0x8042A1C8 + 0x120E` and
/// `0x80429E98`, and calls `0x8008E890` and `0x8005F900`.
///
/// # Safety
/// The scene-table globals must be initialised and the four-component
/// rectangle query must be able to fill its output.
///
/// # Confidence
/// medium - the four comparisons match the folded `fcmpo`/`cror` windows and
/// the two global bases are explicit; the meaning of the four returned
/// components is `// inferred:` from their use as
/// `[min_x, centre_y, width, height]`.
pub unsafe fn waki_ankoh_is_any_player_in_stage_rect_80746400(this: usize) -> u32 {
    let wa = DaWakiAnkoh::at(this);
    let table = platform::read_u32(0x8042_9E98) as usize;
    let scene = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let mut slot = table + scene * 0x3B0;
    if WakiAnkohSlot::at(slot as usize).unk_2c() == 0 {
        slot = 0;
    }

    let mut area = GuestLocal::new([0f32; 4]);
    abi_call3!(
        0x8008_E890,
        slot,
        wa.unk_3d0() & 0xFF,
        area.as_mut_ptr()
    );

    let min_x = area[0];
    let centre_y = area[1];
    let max_x = area[0] + area[2];
    let min_y = area[1] - area[3];

    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 {
            let x = DBaseActor::at(player).pos().x();
            let y = DBaseActor::at(player).pos().y();
            if min_x <= x && x < max_x && y <= centre_y && min_y < y {
                return 1;
            }
        }
        index += 1;
        if index > 3 {
            return 0;
        }
    }
}
