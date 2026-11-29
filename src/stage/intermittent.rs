//! `daIntermittent_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets every ring slot and re-creates the `Wm_ob_spillarsign01` effect.
///
/// Clears the ten records, the live count and the cached height, sets the
/// countdown to `0x3C`, restores the actor's height fields at `+0xE0`/`+0x530`,
/// and spawns the sign at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80695830` at `0x80695830` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695830_FUN_80695830.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears 30 words of the ring, releases the `+0x129C` effect, and spawns
/// `Wm_ob_spillarsign01` at `+0xAC`.
///
/// # Safety
/// `actor` must be live and its `+0x129C` effect object valid.
///
/// # Confidence
/// high - the loop bound, the constant stores and the spawn call are literal.
pub unsafe fn fn_80695830(actor: usize) {
    actor_method0(actor, 0x98);
    abi_call1!(0x800D_AED0, actor + 0x129C);

    platform::write_u32(actor + 0x544, 0);
    let zero = platform::read_u32(crate::platform::rel(0x807C_9E90));
    let maximum = platform::read_u32(crate::platform::rel(0x807C_9E94));
    for index in 0..10usize {
        let slot = actor + 0x548 + index * 0x154;
        platform::write_u32(slot, 0);
        platform::write_u32(slot + 0xC, zero);
        platform::write_u32(slot + 0x10, maximum);
    }

    platform::write_f32(actor + 0xE0, platform::read_f32(crate::platform::rel(0x807C_9E90)));
    platform::write_f32(actor + 0x530, platform::read_f32(crate::platform::rel(0x807C_9E90)));
    platform::write_u32(actor + 0x534, 0x3C);

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_07B4u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Releases the `+0x129C` effect and runs the base-class virtual `+0x9C`.
///
/// # Original
/// - Ghidra: `FUN_80695990` at `0x80695990` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695990_FUN_80695990.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Frees the `+0x129C` effect object and calls the actor virtual.
///
/// # Safety
/// `actor` and the effect object must be live.
///
/// # Confidence
/// high - two calls, both explicit.
pub unsafe fn fn_80695990(actor: usize) {
    abi_call1!(0x800D_AE80, actor + 0x129C);
    actor_method0(actor, 0x9C);
}

/// Counts down the sign timer and updates or retires the sign effect.
///
/// `+0x534` is decremented. On reaching zero the actor switches to the
/// `0x8082B2A0` state; while it is in `1..0x3C` the sign is redrawn and, on the
/// first frame, a `0x307` event and one `Wm_ob_spillarsign01` burst are fired.
///
/// # Original
/// - Ghidra: `FUN_80695a20` at `0x80695A20` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695a20_FUN_80695a20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x534`, fires the `+0x394` state switch, the `0x307` event and the
/// `Wm_ob_spillarsign02` spawn.
///
/// # Safety
/// `actor`, `+0x394` and the `+0x1548` interface must be live.
///
/// # Confidence
/// high - the three-way timer split, event id and strings are literal.
pub unsafe fn fn_80695a20(actor: usize) {
    let remaining = platform::read_i32(actor + 0x534) - 1;
    platform::write_i32(actor + 0x534, remaining);

    if remaining < 1 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B2A0));
        return;
    }
    if remaining >= 0x3D {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    if remaining == 0x3C {
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_07B4u32),
            0,
            position.as_mut_ptr() as u32,
            0,
            0
        );

        // unknown: 0x80198C30 raises one event (id 0x307) at the actor
        // position; it consumes the 40-byte sample built by 0x8006A4B0.
        let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x307,
            sample.as_mut_ptr() as u32,
            0
        );
    }

    let vtable = platform::read_u32(actor + 0x1548) as usize;
    let spawn = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        spawn,
        actor + 0x1548,
        crate::platform::rel(0x807F_07C8u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Binds the `sandpillar` clip and the `sandpillar_end` animation.
///
/// The clip is fetched by name at `+0x430` and bound at `+0x434`; the end
/// animation is bound at `+0x460`. Both start at rate `0x807C9E90`, and the
/// record at `+0x538..+0x540` is seeded from `0x807C9E9C`/`0x807C9EA0`.
///
/// # Original
/// - Ghidra: `FUN_80695b20` at `0x80695B20` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695b20_FUN_80695b20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor with resource accessor at `+0x3EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds two NW4R animations and writes four floats.
///
/// # Safety
/// `actor` and its resource container must be live.
///
/// # Confidence
/// high - both strings, the binding calls and the four stores are literal.
pub unsafe fn fn_80695b20(actor: usize) {
    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807F_0764u32));
    platform::write_u32(actor + 0x430, clip);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + 0x434,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + 0x3F0) as u32,
        (actor + 0x434) as u32,
    );

    let end_anim = abi_call2!(0x8023_A190, actor + 0x3EC, crate::platform::rel(0x807F_0770u32));
    let mut end_slot = crate::platform::GuestLocal::new( [end_anim]);
    abi_call5!(
        0x8016_5FD0,
        actor + 0x460,
        actor + 0x3F0,
        end_slot.as_mut_ptr() as u32,
        0,
        1
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_9E90)),
        (actor + 0x460) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_9E90)),
        (actor + 0x460) as u32,
        0,
    );

    platform::write_f32(actor + 0x540, platform::read_f32(crate::platform::rel(0x807C_9E9C)));
    platform::write_f32(actor + 0xE0, platform::read_f32(crate::platform::rel(0x807C_9E90)));
    platform::write_f32(actor + 0x53C, platform::read_f32(crate::platform::rel(0x807C_9EA0)));
    platform::write_f32(actor + 0x538, platform::read_f32(crate::platform::rel(0x807C_9E9C)));
}

/// Advances the sign climb and spawns the two sand-pillar effects.
///
/// Refreshes the `+0x434` holder, fires the `0x308` event, spawns
/// `Wm_ob_sandpillar01/02` at `+0x1290`, steps the climb with
/// [`fn_80695760`], adds `+0x538` to `+0xE0` and clamps it at `0x807C9E98`.
/// Crossing the first threshold arms `+0x540`; reaching the top switches to
/// the `0x8082B2E0` state.
///
/// # Original
/// - Ghidra: `FUN_80695c20` at `0x80695C20` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695c20_FUN_80695c20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `Wm_ob_sandpillar0*` spawns, one `0x308` event, and the climb fields
/// `+0xE0`/`+0x538`/`+0x540`.
///
/// # Safety
/// `actor`, `+0x434`, `+0x12F8`, `+0x1420` and `+0x1548` must be live.
///
/// # Confidence
/// medium - all calls and offsets are literal; the GQR prologue makes the
/// exact float/double conversions unprovable, and the effect roles are
/// inferred from their names.
pub unsafe fn fn_80695c20(actor: usize) {
    vmethod0(actor + 0x434, 0x14);

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    let vtable = platform::read_u32(actor + 0x1548) as usize;
    let spawn = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        spawn,
        actor + 0x1548,
        crate::platform::rel(0x807F_07C8u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    // unknown: 0x80199390 raises one event (id 0x308) and takes the actor's
    // first word as its context argument.
    let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x308,
        platform::read_u32(actor),
        sample.as_mut_ptr() as u32,
        0
    );

    let first_vtable = platform::read_u32(actor + 0x12F8) as usize;
    let first_spawn = platform::read_u32(first_vtable + 0xA0) as usize;
    abi_call6!(
        first_spawn,
        actor + 0x12F8,
        crate::platform::rel(0x807F_0A70u32),
        0,
        actor + 0x1290,
        0,
        0
    );
    let second_vtable = platform::read_u32(actor + 0x1420) as usize;
    let second_spawn = platform::read_u32(second_vtable + 0xA0) as usize;
    abi_call6!(
        second_spawn,
        actor + 0x1420,
        crate::platform::rel(0x807F_0A5Cu32),
        0,
        actor + 0x1290,
        0,
        0
    );

    fn_80695760(actor);

    let height = platform::read_f32(actor + 0xE0) + platform::read_f32(actor + 0x538);
    platform::write_f32(actor + 0xE0, height);
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_9E98));
    if height < ceiling {
        if platform::read_f32(crate::platform::rel(0x807C_9F34)) * ceiling <= height {
            platform::write_f32(actor + 0x540, platform::read_f32(crate::platform::rel(0x807C_9F38)) * platform::read_f32(crate::platform::rel(0x807C_9E9C)));
        }
    } else {
        platform::write_f32(actor + 0xE0, ceiling);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B2E0));
    }
}

/// Binds the `sandpillar_end` clip into the `+0x434` holder.
///
/// This is the shorter sibling of [`fn_80695b20`]: it reuses the existing
/// model at `+0x3F0`, fetches `sandpillar_end` at `+0x430`, binds it, sets the
/// blend time and starts the `+0x460` animation.
///
/// # Original
/// - Ghidra: `FUN_80696050` at `0x80696050` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696050_FUN_80696050.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds `+0x434` and restarts `+0x460`.
///
/// # Safety
/// `actor` and its resource container must be live.
///
/// # Confidence
/// high - the string, the binding call and both start calls are literal.
pub unsafe fn fn_80696050(actor: usize) {
    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807F_0770u32));
    platform::write_u32(actor + 0x430, clip);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + 0x434,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + 0x3F0) as u32,
        (actor + 0x434) as u32,
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + 0x460) as u32,
        0,
    );
}

/// Advances the sign animation and either respawns it or retires the actor.
///
/// When the `+0x460` animation has finished the ten-slot ring is released and
/// the actor switches to `0x8082B260`; a finished `+0x434` clip releases the
/// `+0x129C` effect and runs the base `+0x98` virtual; otherwise, while the
/// clip progress is below `0x807C9F40`, the two `Wm_ob_sandpillar` effects are
/// refreshed.
///
/// # Original
/// - Ghidra: `FUN_806960f0` at `0x806960F0` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806960f0_FUN_806960f0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the ring, calls the base virtual, or spawns both sand bursts.
///
/// # Safety
/// `actor`, its animations and the two effect interfaces must be live.
///
/// # Confidence
/// medium - the branch skeleton and every call are literal; the animation
/// return values are printed as doubles and the slot release is delegated to
/// the untranslated `0x806954C0`.
pub unsafe fn fn_806960f0(actor: usize) {
    call_u32x2_f32(0x8016_62E0, (actor + 0x460) as u32, 0);
    vmethod0(actor + 0x434, 0x14);
    vmethod0(actor + 0x460, 0x14);

    if abi_call2!(0x8016_6320, actor + 0x460, 0) != 0 {
        // unknown: 0x806954C0 releases every live ring slot; it is not
        // translated in this pass.
        abi_call1!(crate::platform::rel(0x8069_54C0), actor);

        platform::write_u32(actor + 0x544, 0);
        let zero = platform::read_u32(crate::platform::rel(0x807C_9E90));
        let maximum = platform::read_u32(crate::platform::rel(0x807C_9E94));
        for index in 0..10usize {
            let slot = actor + 0x548 + index * 0x154;
            platform::write_u32(slot, 0);
            platform::write_u32(slot + 0xC, zero);
            platform::write_u32(slot + 0x10, maximum);
        }
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B260));
        return;
    }

    if call_f32_u32x2(
        0x8016_6330,
        platform::read_f32(crate::platform::rel(0x807C_9F3C)),
        (actor + 0x460) as u32,
        0,
    ) != 0
    {
        actor_method0(actor, 0x98);
        abi_call1!(0x800D_AED0, actor + 0x129C);
        return;
    }

    let progress = call_u32x2_f32(0x8016_62E0, (actor + 0x460) as u32, 0);
    if progress < platform::read_f32(crate::platform::rel(0x807C_9F40)) {
        let first_vtable = platform::read_u32(actor + 0x12F8) as usize;
        let first_spawn = platform::read_u32(first_vtable + 0xA0) as usize;
        abi_call6!(
            first_spawn,
            actor + 0x12F8,
            crate::platform::rel(0x807F_0A70u32),
            0,
            actor + 0x1290,
            0,
            0
        );
        let second_vtable = platform::read_u32(actor + 0x1420) as usize;
        let second_spawn = platform::read_u32(second_vtable + 0xA0) as usize;
        abi_call6!(
            second_spawn,
            actor + 0x1420,
            crate::platform::rel(0x807F_0A5Cu32),
            0,
            actor + 0x1290,
            0,
            0
        );
    }
}

// ---------------------------------------------------------------------------
// Wave 156: the 584-to-576-byte band (0x80695E00..0x807C22C0)
// ---------------------------------------------------------------------------

/// Advances the `daIntermittent_c` Splush climb and steps its phase word.
///
/// Re-commits the `+0x434` clip, re-emits the two `Wm_ob_sandpillar` effects and
/// the `Wm_ob_spillarsign02` effect, fires SE `0x308`, integrates the climb
/// speed through [`fn_80695760`], adds it to the height `+0xE0`, applies the two
/// `0.95`-crossing limit rules and runs the two-state phase word `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_80695e00` at `0x80695E00` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695e00_FUN_80695e00.c`
///
/// # Arguments
/// * `actor` - the `daIntermittent_c` sand pillar; clip holder `+0x434`,
///   effect holders `+0x12F8`/`+0x1420`/`+0x1548`, effect anchor `+0x1290`,
///   height `+0xE0`, speed `+0x538`, acceleration `+0x53C`, limit `+0x540`,
///   phase `+0x360`, countdown `+0x534`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three named element emissions, one positional event through the sound
/// manager, the climb stores, and - only on the `+0x360 == 2` arm - a state
/// record dispatch through `+0x394`'s `+0x18` slot.
///
/// # Safety
/// `+0x434`, `+0x12F8`, `+0x1420`, `+0x1548` and `+0x394` must expose valid
/// vtables, and the manager cell `0x80429D60` must hold a live sound manager.
///
/// # Confidence
/// high - all 146 words decode; the only soft spot (the `flag` local the export
/// prints as an uninitialised `bool`) is the `li r4,0`/`li r4,1` pair at
/// `0x80695F2C`/`0x80695F54`, so the body has exactly one parameter.
pub unsafe fn fn_80695e00(actor: usize) {
    vmethod0(actor + 0x434, 0x14);

    // The element `+0xA0` slot emits (name, 0, position, 0, 0).
    vmethod5(actor + 0x12F8, 0xA0, crate::platform::rel(0x807F_0A70), 0, (actor + 0x1290) as u32, 0, 0);
    vmethod5(actor + 0x1420, 0xA0, crate::platform::rel(0x807F_0A5C), 0, (actor + 0x1290) as u32, 0, 0);

    // observed: the sign effect gets (x, y, 5500.0) built on the stack; z of the
    // actor is replaced by `*(f32*)0x807C9F10`.
    let mut sign_pos = crate::platform::GuestLocal::new( [0u32; 3]);
    sign_pos[0] = platform::read_u32(actor + 0xAC);
    sign_pos[1] = platform::read_u32(actor + 0xB0);
    sign_pos[2] = platform::read_u32(crate::platform::rel(0x807C_9F10));
    vmethod5(
        actor + 0x1548,
        0xA0,
        crate::platform::rel(0x807F_07C8),
        0,
        sign_pos.as_ptr() as u32,
        0,
        0,
    );

    // A 40-byte positional sample built from the actor position, then the
    // five-argument spawn `fn_80695c20` also uses for id `0x308`.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 10]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x308,
        platform::read_u32(actor),
        sample.as_ptr() as u32,
        0
    );

    // Both values are read before the integrator and reused after it.
    let old_height = platform::read_f32(actor + 0xE0);
    let old_speed = platform::read_f32(actor + 0x538);
    fn_80695760(actor);

    let mut flag = false;
    let speed = platform::read_f32(actor + 0x538);
    platform::write_f32(actor + 0xE0, old_height + speed);

    if speed == 0.0 {
        // observed: `0x807C9E9C` is 0.017f.
        if old_speed > 0.0 {
            platform::write_f32(actor + 0x540, -platform::read_f32(crate::platform::rel(0x807C_9E9C)));
            flag = true;
        } else if old_speed < 0.0 {
            platform::write_f32(actor + 0x540, platform::read_f32(crate::platform::rel(0x807C_9E9C)));
        }
    }

    // observed: `0x807C9E98` is 0.95f. The two arms are the upward and the
    // downward crossing, not a clamp; the else of the outer test is the
    // upward crossing, exactly as `0x80695FC8..0x8069600C` encodes it.
    let height = platform::read_f32(actor + 0xE0);
    let threshold = platform::read_f32(crate::platform::rel(0x807C_9E98));
    if threshold <= old_height || height < threshold {
        if threshold < old_height && height <= threshold {
            platform::write_f32(actor + 0x540, 0.0);
        }
    } else {
        platform::write_f32(actor + 0x540, 0.0);
    }

    let phase = platform::read_u32(actor + 0x360);
    if phase == 1 {
        let left = platform::read_i32(actor + 0x534) - 1;
        platform::write_i32(actor + 0x534, left);
        if left == 0 {
            platform::write_u32(actor + 0x360, 2);
        }
    } else if phase == 2 && flag {
        // `0x8082B320` is this REL's BSS: an opaque 0x40-byte state record
        // whose address is the argument.
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B320));
    }
}
