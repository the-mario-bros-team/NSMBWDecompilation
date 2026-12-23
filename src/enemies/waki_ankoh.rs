//! `daWakiAnkoh_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the placement pass once the camera reaches the recorded height.
///
/// The gate is `0x807CE47C <= camera_y - 0x80429DD0[0x8FEA8]` followed by
/// [`fn_80746510`]; on success it calls `0x80746640` and signals the interface
/// virtual `+0x18` with the `0x808316A0` event.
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
/// literal; Ghidra prints [`fn_80746510`] without arguments, and the receiver
/// is restored from that function's own export.
pub unsafe fn da_waki_ankoh_execute_state_waki(actor: usize) {
    let camera_y = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x38);
    let reference = platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEA8);
    if platform::read_f32(crate::platform::rel(0x807C_E47C)) <= camera_y - reference && fn_80746510(actor) {
        abi_call1!(crate::platform::rel(0x8074_6640), actor);
        let interface = platform::read_u32(actor + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            actor + 0x394,
            crate::platform::rel(0x8083_16A0u32)
        );
    }
}

/// Signals the `0x80831660` event when the watched actor is gone or behind.
///
/// With no watched pointer at `+0x3DC` the event fires immediately; otherwise
/// the resolved actor (or its failure) is tested, and the event also fires
/// when the actor's x is below the camera height plus its scale.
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
    let interface = platform::read_u32(actor + 0x394) as usize;
    let signal = platform::read_u32(interface + 0x18) as usize;
    let watched = platform::read_i32(actor + 0x3DC);
    if watched == 0 {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
        return;
    }
    let target = abi_call1!(0x8016_2D00, watched) as usize;
    if target == 0 {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
        return;
    }
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let camera_y = platform::read_f32(camera + 0x38);
    let camera_scale = platform::read_f32(camera + 0x40);
    if platform::read_f32(target + 0xAC) < camera_y + camera_scale {
        abi_call2!(signal, actor + 0x394, crate::platform::rel(0x8083_1660u32));
    }
}


// ---------------------------------------------------------------------------
// Rectangle-gated spawner (0x807476B0..0x80747E20)
// ---------------------------------------------------------------------------

/// Destroys a state object and optionally releases its storage.
///
/// The generic state destructor `0x8015F800` runs on a non-null receiver; the
/// storage is freed through `0x802B9280` only when `free` is positive. The
/// receiver is returned unchanged, as in the C.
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
pub unsafe fn fn_807476b0(state: usize, free: i32) -> usize {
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
pub unsafe fn fn_807477d0(interface: usize, object: u32) -> u32 {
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
pub unsafe fn fn_80747800(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Counts down the actor timer and tests the camera window.
///
/// Decrements the counter at `+0x3D4`; a value below 1 succeeds immediately,
/// otherwise the result is whether `0x807CE3B0` is at most the camera height
/// minus the actor's start height at `+0x3D8`.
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
pub unsafe fn fn_80746510(actor: usize) -> bool {
    let remaining = platform::read_i32(actor + 0x3D4) - 1;
    platform::write_i32(actor + 0x3D4, remaining);
    if remaining < 1 {
        return true;
    }
    let camera_y = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x38);
    platform::read_f32(crate::platform::rel(0x807C_E3B0)) <= camera_y - platform::read_f32(actor + 0x3D8)
}

/// Scans the actor's recorded objects for an overlap with a world position.
///
/// Each entry of the `+0x3E4` array is tested against the half-width band
/// `0x807CE3CC` around the requested x and the width `0x807CE3C0`; a hit then
/// asks whether the object is still visible against the camera height at
/// `0x80429E00 + 0x38` scaled by `0x807CE3C8`/`0x807CE3C4`.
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
pub unsafe fn fn_80746560(actor: usize, position: usize) -> u32 {
    let x = platform::read_f32(position);
    let count = platform::read_i32(actor + 0x3E0);
    if count > 0 {
        let half = platform::read_f32(crate::platform::rel(0x807C_E3CC));
        let width = platform::read_f32(crate::platform::rel(0x807C_E3C0));
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let camera_y = platform::read_f32(camera + 0x38);
        let camera_scale = platform::read_f32(camera + 0x40);
        for index in 0..count as usize {
            let record = platform::read_u32(actor + 0x3E4 + index * 4) as usize;
            let y = platform::read_f32(record + 0xB0);
            let upper = y + half;
            let lower = y - half;
            if (upper <= x && x - width <= upper) || (lower <= x && x - width <= lower) {
                if (platform::read_u32(record + 4) >> 0x1C & 1) == 0
                    && camera_y + platform::read_f32(crate::platform::rel(0x807C_E3C8)) * camera_scale
                        <= platform::read_f32(record + 0xAC)
                {
                    return 0;
                }
                if camera_y + platform::read_f32(crate::platform::rel(0x807C_E3C4)) * camera_scale
                    <= platform::read_f32(record + 0xAC)
                {
                    return 0;
                }
            }
        }
    }
    1
}

/// Spawns up to 100 chained type-`0x145` records into the actor array.
///
/// Each iteration calls `0x80162D50(0x145, previous)`; a null result ends the
/// loop. The new pointer is stored at `+0x3E4 + count * 4` and `+0x3E0` is
/// incremented, then the new pointer becomes the next search seed.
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
pub unsafe fn fn_80746890(actor: usize) {
    let mut previous = 0usize;
    for _ in 0..100 {
        let spawned = abi_call2!(0x8016_2D50, 0x145, previous) as usize;
        if spawned == 0 {
            return;
        }
        let count = platform::read_i32(actor + 0x3E0);
        platform::write_u32(actor + 0x3E4 + count as usize * 4, spawned as u32);
        platform::write_i32(actor + 0x3E0, count + 1);
        previous = spawned;
    }
}

/// Rebuilds the rail-placement actor's placement records for the current world.
///
/// Clears the `+0x3E0..+0x570` block, spawns the up-to-100 type-`0x145` chain,
/// builds a 50-byte scene name, then for each descriptor slot of the current
/// world variant calls one of the three `main.dol` name/position builders
/// through [`interface_call4`] (`r3..r6`, descriptor `0x807CE410 + 12*index`),
/// spawns a type-`0x145` actor at
/// `(min_x + width + 96 + i*108, y, 1500)` and records the spawned object's
/// first word in `+0x3DC`.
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
pub unsafe fn fn_80746640(actor: usize) {
    platform::write_u32(actor + 0x3E0, 0);
    for pass in 0..2usize {
        for k in 0..48usize {
            platform::write_u32(actor + 0x3E4 + pass * 0xC0 + k * 4, 0);
        }
    }
    platform::write_u32(actor + 0x564, 0);
    platform::write_u32(actor + 0x568, 0);
    platform::write_u32(actor + 0x56C, 0);
    platform::write_u32(actor + 0x570, 0);

    crate::platform::in_frame(crate::platform::rel(0x8074_6890u32), || fn_80746890(actor));

    let mut name = crate::platform::GuestLocal::new( [0u8; 50]);
    abi_call3!(crate::platform::rel(0x8074_6910), actor, name.as_mut_ptr() as u32, 50);

    // observed: 0x807CE438 = `{0,0,0,1,1,1,0,1}` and 0x807CE3D0 = `{2,2,3,3}`.
    let world = abi_call1!(0x800B_2EE0, 8) as usize;
    let variant = platform::read_u32(crate::platform::rel(0x807C_E438) + world * 4) as usize;
    let count = platform::read_u32(crate::platform::rel(0x807C_E3D0) + variant * 4) as usize;
    let list = crate::platform::rel(0x807C_E3E0) + variant * 12;

    let scene = platform::read_u32(0x8042_9E00) as usize;
    let mut x = platform::read_f32(crate::platform::rel(0x807C_E458))
        + (platform::read_f32(scene + 0x38) + platform::read_f32(scene + 0x40));
    let z = platform::read_f32(crate::platform::rel(0x807C_E45C));
    let pitch = platform::read_f32(crate::platform::rel(0x807C_E460));

    for i in 0..count {
        let index = platform::read_i32(list + i * 4);
        if index != -1 {
            // 0x80746800..0x80746810: r4 = &probe, r5 = name, r6 = 50,
            // r12 = 0x807CE410 + 12*index, r3 = actor. interface_call4 runs
            // the dispatcher instead of assuming every record is `{0,-1,target}`.
            let mut probe = crate::platform::GuestLocal::new( [0.0f32; 1]);
            let hit = interface_call4::<u32>(
                crate::platform::rel(0x807C_E410),
                actor as u32,
                index as u32 * 12,
                probe.as_mut_ptr() as u32,
                name.as_mut_ptr() as u32,
                50,
            );
            if hit != 0 {
                let position = crate::platform::GuestLocal::new( [x, probe[0], z]);
                let spawned =
                    abi_call2!(crate::platform::rel(0x8074_7120), actor, position.as_ptr() as u32) as usize;
                if spawned != 0 {
                    // observed: 0x80747120 is typed void but leaves the spawned
                    // object pointer in r3; the body reads its first word.
                    platform::write_u32(actor + 0x3DC, platform::read_u32(spawned));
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

pub unsafe fn fn_80746910(actor: usize, out: usize) {
    // observed: the opening `0x802DCD70` and closing `0x802DCDBC` are the
    // `_savegpr_26`/`_restgpr` compiler fragments; `r3`/`r4` survive them, so
    // the real arguments are `actor` and `out`.
    let mut bounds = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view() as u32,
        platform::read_u32(actor + 0x3D0) & 0xFF,
        bounds.as_mut_ptr() as u32
    );

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let ceiling = platform::read_f32(camera + 0x3C);
    let lower = ceiling - platform::read_f32(camera + 0x44);
    let step = platform::read_f32(crate::platform::rel(0x807C_E3C0));
    let count = (bounds[3] * platform::read_f32(crate::platform::rel(0x807C_E464))) as i32;

    let mut sample = crate::platform::GuestLocal::new( [bounds[1]]);
    for index in 0..count {
        if sample[0] - step >= ceiling || sample[0] <= lower {
            platform::write_u32(out + index as usize * 4, 0);
        } else if fn_80746560(actor, sample.as_ptr() as usize) != 0 {
            platform::write_u32(out + index as usize * 4, 1);
        } else {
            platform::write_u32(out + index as usize * 4, 0);
        }
        sample[0] -= step;
    }
}

/// Picks one occupied column of the stage grid in front of the actor.
///
/// Fills a stack rectangle from `0x8008_E890` for the player slot in
/// `+0x3D0 & 0xFF`, converts the rectangle's `y` into a column index against the
/// camera band (`(camera[0x3C] - 16.0)`), and scans `camera[0x44]/32` columns of
/// the caller's grid, collecting the indices of non-zero entries. When at least
/// one is found it picks one at random (`0x800B_2EE0(count)`), clears that grid
/// cell, and returns the corresponding `y` as `rect.y - 32*index - 16.0`.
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
pub unsafe fn fn_80746f90(this: usize, out: usize, grid: usize) -> bool {
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        platform::read_u32(this + 0x3D0) & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let camera = platform::read_u32(0x8042_9E00) as usize;
    let step = platform::read_f32(crate::platform::rel(0x807C_E464)); // 0.03125
    let rows = (platform::read_f32(camera + 0x44) * step) as i32;
    let start = ((rect[1] - (platform::read_f32(camera + 0x3C) - platform::read_f32(crate::platform::rel(0x807C_E3CC))))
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
            rect[1] - platform::read_f32(crate::platform::rel(0x807C_E3C0)) * cell as f32
                - platform::read_f32(crate::platform::rel(0x807C_E3CC)),
        );
    }

    count > 0
}

/// Picks a free world slot next to the object and reports whether it found one.
///
/// Quantises the object's y extent: `0x8008E890` fills the stage rectangle from
/// the low byte of `+0x3D0`, `count = 0.5 * speed * 0.03125` slots are scanned
/// from `start = |y - 0x800B30E0()| * 0.03125`, and every nonzero word in the
/// caller's slot table is collected. With no candidate the fallback
/// [`fn_80746f90`] is used and its answer reduced to a boolean; otherwise one
/// candidate is chosen at random, its slot word is cleared and `out` receives
/// the slot centre `y - 32 * index - 16`.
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
/// * `param_4` - forwarded unchanged to [`fn_80746f90`].
///
/// # Returns
/// `1` when a slot was claimed, `0` otherwise.
///
/// # Side effects
/// Calls `0x8008E890`, `0x800B30E0`, `0x800B2EE0`; clears one `table` word;
/// writes `out`; the fallback inherits [`fn_80746f90`]'s effects.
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
pub unsafe fn fn_80746c20(
    this: usize,
    out: usize,
    table: usize,
    param_4: usize,
) -> u32 {
    // observed: same three-instruction stage lookup as big_hana_mgr_create_actor_from_sprite/fn_80749510.
    let player = platform::read_u32(0x8042_A1C8) as usize;
    let index = platform::read_u8(player + 0x120E) as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + index * 0x3B0;
    let stage = if platform::read_u32(stage + 0x2C) == 0 {
        0
    } else {
        stage
    };

    // observed: four-float rectangle; only the y element is used here.
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage,
        platform::read_u32(this + 0x3D0) & 0xFF,
        rect.as_mut_ptr() as u32
    );
    let y = rect[1];

    let now = call0_f32(0x800B_30E0);
    let speed = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x44);
    let span = platform::read_f32(crate::platform::rel(0x807C_E464));
    let count = (platform::read_f32(crate::platform::rel(0x807C_E468)) * speed * span) as i32;
    let start = ((y - now).abs() * span) as i32;

    // observed: the export reserves 50 words, the same size as the fallback's
    // own candidate list; the original performs no bound check either.
    let mut candidates = [0i32; 50];
    let mut found = 0usize;
    let mut offset = 0i32;
    while offset < count {
        if platform::read_u32(table + (start + offset) as usize * 4) != 0 {
            candidates[found] = start + offset;
            found += 1;
        }
        offset += 1;
    }

    if found == 0 {
        let answer = abi_call4!(crate::platform::rel(0x8074_6F90), this, out, table, param_4);
        return ((answer.wrapping_neg() | answer) >> 31) & 1;
    }

    let pick = abi_call1!(0x800B_2EE0, found as u32) as usize;
    let chosen = candidates[pick];
    platform::write_u32(table + chosen as usize * 4, 0);
    platform::write_f32(
        out,
        (y - platform::read_f32(crate::platform::rel(0x807C_E3C0)) * chosen as f32)
            - platform::read_f32(crate::platform::rel(0x807C_E3CC)),
    );
    1
}

/// Drops a ground-snapped copy of a point and spawns effect `0x145`.
///
/// Copies the three floats behind `position`, probes the floor with
/// `0x80075270` using the two camera axes from `0x800B30C0`/`0x800B30E0` and
/// the mode byte at `+0x38F`, and clamps the y coordinate to `floor - 40.0`
/// when the probe succeeds. The adjusted point is handed to `0x80064610` with
/// id `0x145` and kind word `0x10001010`.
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
/// high - the probe is the same `call_f32x2_u32x2(0x80075270, x, y, mode,
/// &out)` shape already used at `fn_8074b770`; the `40.0` bound is
/// `0x807CE480` and the clamp branch is the `fcmpo` + `bc` pair.
pub unsafe fn fn_80747120(this: usize, position: usize) {
    // `addi r5,r1,0xC`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(0xC, [
        platform::read_f32(position),
        platform::read_f32(position + 4),
        platform::read_f32(position + 8),
    ]);

    let camera_x = call_f32_0(0x800B_30C0);
    let camera_y = call_f32_0(0x800B_30E0);
    // observed: 0x807CE47C is 0.0, the initial value of the probe result.
    let mut floor = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_E47C)));

    let hit = call_f32x2_u32x2(
        0x8007_5270,
        camera_x,
        camera_y,
        platform::read_u8(this + 0x38F) as u32,
        ((floor.as_mut_ptr() as *mut f32)) as u32,
    );

    if hit != 0 {
        // observed: 0x807CE480 is 40.0; the clamp applies only when the
        // ceiling is strictly below the point.
        let ceiling = *floor - platform::read_f32(crate::platform::rel(0x807C_E480));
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
    );
}

/// Tests whether any player actor overlaps a rectangle derived from the
/// selected scene slot.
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
pub unsafe fn fn_80746400(this: usize) -> u32 {
    let table = platform::read_u32(0x8042_9E98) as usize;
    let scene = platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let mut slot = table + scene * 0x3B0;
    if platform::read_u32(slot + 0x2C) == 0 {
        slot = 0;
    }

    let mut area = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        slot,
        platform::read_u32(this + 0x3D0) & 0xFF,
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
            let x = platform::read_f32(player + 0xAC);
            let y = platform::read_f32(player + 0xB0);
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
