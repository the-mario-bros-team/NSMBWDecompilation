//! `daEnItem_c`: 64 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Spawns the `Wm_ob_itemget` sparkle at the actor position plus its offsets.
///
/// # Original
/// - Ghidra: `FUN_80a855a0` at `0x80A855A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a855a0_FUN_80a855a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` instance that was just collected.
///
/// # Side effects
/// Spawns one named effect; no actor field is written.
///
/// # Safety
/// The actor position and the three offset words must be readable.
///
/// # Confidence
/// high - the three additions, the name and the five call arguments are
/// explicit.
pub unsafe fn fn_80a855a0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());
    write_f32(base + 8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().z());
    call5(FN_8016C890, crate::platform::rel(DAT_80B4E3A8) as u32, 0, base as u32, 0, 0);
}

/// Spawns the burst effect and a `0x259` sound, then retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a85a20` at `0x80A85A20` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85a20_FUN_80a85a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was collected.
///
/// # Side effects
/// Spawns `Wm_en_burst_s`, requests sound `0x259` and calls the retire walk
/// `0x80162510`.
///
/// # Safety
/// The actor position, the effect manager at `0x80429D60` and the actor's
/// child list must be valid.
///
/// # Confidence
/// high - the position, the two ids and the retire call are explicit.
pub unsafe fn fn_80a85a20(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2E58C)));
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(DAT_80B2E620)));
    call5(FN_8016C890, crate::platform::rel(DAT_80B4E3B8) as u32, 0, base as u32, 0, 0);

    let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        FN_8006A4B0,
        out.as_mut_ptr() as usize as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x259,
        out.as_ptr() as usize as u32,
        0,
    );
    call1(FN_80162510, actor as u32);
}

/// Full collection: frees every rider, spawns the burst and retires the item.
///
/// The body first asks `0x80070B10` whether the collecting player is in the
/// carry state; when it is, the item releases up to four riders whose
/// `+0x2A78` handle resolves back to this actor.
///
/// # Original
/// - Ghidra: `FUN_80a85ad0` at `0x80A85AD0` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85ad0_FUN_80a85ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was collected.
///
/// # Side effects
/// Calls the embedded owner at `+0x148`, sets `+0x390 = 1`, detaches up to four
/// riders, spawns `Wm_en_burst_s`, requests sound `0x259` and retires the item
/// with mode `1`.
///
/// # Safety
/// The actor, its `+0x148` owner and every object returned by `0x8005F900`
/// must be valid.
///
/// # Confidence
/// high - the guard, the four-slot loop and the two ids are explicit.
pub unsafe fn fn_80a85ad0(actor: usize) {
    // observed: the original builds this triple before the guard and never
    // reads it; it is kept so the stack traffic matches the export.
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());
    write_f32(base + 8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().z());

    if call1(FN_80070B10, crate::game::layouts::DActor::at(actor as usize).layer() as u32) != 0 {
        call1(FN_8008C380, (actor + 0x148) as u32);
        crate::game::layouts::DActor::at(actor as usize).set_unk_390(true);

        let mut index = 0u32;
        while index < 4 {
            let player = call1(FN_8005F900, index) as usize;
            if player != 0 {
                let handle = platform::read_u32(player + 0x2A78);
                if call1(FN_80162D00, handle) as usize == actor {
                    call2(FN_8012E510, player as u32, actor as u32);
                }
            }
            index += 1;
        }

        let mut burst = crate::platform::GuestLocal::new( [0u32; 3]);
        let burst_base = burst.as_mut_ptr() as usize;
        write_f32(burst_base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
        write_f32(
            burst_base + 4,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y(),
        );
        write_f32(
            burst_base + 8,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + crate::game::layouts::DBaseActor::at(actor as usize).center_offset().z(),
        );
        call5(FN_8016C890, crate::platform::rel(DAT_80B4E3B8) as u32, 0, burst_base as u32, 0, 0);

        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            FN_80198C30,
            platform::read_u32(DAT_80429D60),
            0x259,
            out.as_ptr() as usize as u32,
            0,
        );
        call2(FN_80064D10, actor as u32, 1);
    }
}

/// Follows the parent lift down: subtracts the parent's `+0x83C` from y.
///
/// Both the live y `+0xB0` and the spawn y `+0xD50` are moved so the item
/// keeps its height offset on a moving lift.
///
/// # Original
/// - Ghidra: `FUN_80a85c70` at `0x80A85C70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85c70_FUN_80a85c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item riding the lift.
///
/// # Side effects
/// Writes `+0xB0` and `+0xD50`.
///
/// # Safety
/// `+0xBD0` must resolve to a live parent.
///
/// # Confidence
/// high - the handle resolution and both stores are explicit.
pub unsafe fn fn_80a85c70(actor: usize) {
    let parent = call1(FN_80162D00, platform::read_u32(actor + 0xBD0)) as usize;
    if parent != 0 {
        let lift = read_f32(parent + 0x83C);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - lift);
        write_f32(actor + 0xD50, read_f32(actor + 0xD50) - lift);
    }
}

/// Follows the parent lift sideways: adds the parent's `+0x838` to x.
///
/// # Original
/// - Ghidra: `FUN_80a85cd0` at `0x80A85CD0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85cd0_FUN_80a85cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item riding the lift.
///
/// # Side effects
/// Writes `+0xAC`.
///
/// # Safety
/// `+0xBD0` must resolve to a live parent.
///
/// # Confidence
/// high - the handle resolution and the addition are explicit.
pub unsafe fn fn_80a85cd0(actor: usize) {
    let parent = call1(FN_80162D00, platform::read_u32(actor + 0xBD0)) as usize;
    if parent != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(parent + 0x838));
    }
}

/// Chooses the y used when the item leaves the play field.
///
/// Three cases: a carried item (`+0x38F == 1`) uses `-2600.0`, an item of type
/// `0xB` uses `4000.0`, everything else uses `600.0`.
///
/// # Original
/// - Ghidra: `FUN_80a85d20` at `0x80A85D20` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85d20_FUN_80a85d20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being moved.
///
/// # Returns
/// The y value as `f32`; Ghidra prints a `double` only because it promoted the
/// loaded float.
///
/// # Side effects
/// None; both tests are reads.
///
/// # Safety
/// `actor` must be readable at `+0x38F` and `+0xDCA`.
///
/// # Confidence
/// high - the two guards and the three constants are explicit.
pub unsafe fn fn_80a85d20(actor: usize) -> f32 {
    if crate::game::layouts::DActor::at(actor as usize).layer() == 1 {
        return read_f32(crate::platform::rel(DAT_80B2E580));
    }
    if platform::read_u16(actor + 0xDCA) == 0xB {
        return read_f32(crate::platform::rel(DAT_80B2E5C8));
    }
    read_f32(crate::platform::rel(DAT_80B2E5B8))
}

/// Sets the release speed and switches to the landing or idle state.
///
/// The state record is `0x80B737F8` for item type `2`, `0x80B73778` for every
/// other type, and `0x80B737B8` when `0x80A89430` reports a high item type.
///
/// # Original
/// - Ghidra: `FUN_80a85d60` at `0x80A85D60` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85d60_FUN_80a85d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling item.
///
/// # Side effects
/// Writes `+0x114 = -0.1875` and changes state through vtable slot `+0xD4`.
///
/// # Safety
/// The class vtable at `+0x60` must be valid and the target state record live.
///
/// # Confidence
/// high - the guard, the three record addresses and the store are explicit.
pub unsafe fn fn_80a85d60(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    if call1(crate::platform::rel(0x80A8_9430), actor as u32) == 0 {
        let state = if platform::read_u16(actor + 0xDCA) == 2 {
            crate::platform::rel(0x80B7_37F8)
        } else {
            crate::platform::rel(0x80B7_3778)
        };
        switch_state(actor, state);
    } else {
        switch_state(actor, crate::platform::rel(0x80B7_37B8));
    }
}

/// Resets every motion field and switches to the same landing/idle state.
///
/// This is the "item appears and drops" reset: speeds are cleared, y is set to
/// the release height chosen by [`fn_80a85d20`], and the state change is the
/// one made by [`fn_80a85d60`].
///
/// # Original
/// - Ghidra: `FUN_80a85e10` at `0x80A85E10` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85e10_FUN_80a85e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Writes `+0xF4`, `+0xF8`, `+0xFC`, `+0x114`, `+0xEC`, `+0xB4` and changes
/// state through vtable slot `+0xD4`.
///
/// # Safety
/// The class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - five constant stores, the height call and the state change are
/// explicit.
pub unsafe fn fn_80a85e10(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));

    if call1(crate::platform::rel(0x80A8_9430), actor as u32) == 0 {
        let state = if platform::read_u16(actor + 0xDCA) == 2 {
            crate::platform::rel(0x80B7_37F8)
        } else {
            crate::platform::rel(0x80B7_3778)
        };
        switch_state(actor, state);
    } else {
        switch_state(actor, crate::platform::rel(0x80B7_37B8));
    }
}

/// Runs the `Wm_ob_itemappear` phase machine.
///
/// `+0xD78` counts the phase: `0` starts the appear effect, `1` waits for the
/// effect hook `+0xABC` slot `+0xB0`, `2` stops. The effect position is the
/// actor position raised by `8.0` (or `4.0` for item type `0xD`) and the
/// request is delayed by the byte counter at `+0xE02`.
///
/// # Original
/// - Ghidra: `FUN_80a85f10` at `0x80A85F10` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85f10_FUN_80a85f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that is appearing.
///
/// # Side effects
/// Decrements `+0xE02`, writes `+0xD78` and starts one effect through the
/// `+0xABC` hook.
///
/// # Safety
/// The hook at `+0xABC` must be a live object with slots `+0xA0`/`+0xB0`.
///
/// # Confidence
/// high - the countdown, both phases and the six-argument effect call are
/// explicit.
pub unsafe fn fn_80a85f10(actor: usize) {
    if platform::read_u32(actor + 0xD78) == 2 {
        return;
    }

    let mut delay = platform::read_u8(actor + 0xE02);
    if delay != 0 {
        delay -= 1;
        platform::write_u8(actor + 0xE02, delay);
    }
    if delay != 0 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    let height = if platform::read_u16(actor + 0xDCA) == 0xD {
        read_f32(crate::platform::rel(DAT_80B2E5C0))
    } else {
        read_f32(crate::platform::rel(DAT_80B2E58C))
    };
    write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + height);
    platform::write_u32(base + 8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    let phase = platform::read_u32(actor + 0xD78);
    if phase == 0 {
        platform::write_u32(actor + 0xD78, 1);
        let hook = platform::read_u32(actor + 0xABC) as usize;
        let name = if platform::read_u16(actor + 0xDCA) == 0xD {
            crate::platform::rel(DAT_80B4E3C8)
        } else {
            crate::platform::rel(DAT_80B4E3DC)
        };
        call6(
            platform::read_u32(hook + 0xA0) as usize,
            (actor + 0xABC) as u32,
            name as u32,
            0,
            base as u32,
            0,
            (actor + 0xDC) as u32,
        );
    } else if phase == 1 {
        let hook = platform::read_u32(actor + 0xABC) as usize;
        let finished = call4(
            platform::read_u32(hook + 0xB0) as usize,
            (actor + 0xABC) as u32,
            base as u32,
            0,
            (actor + 0xDC) as u32,
        );
        if finished == 0 {
            platform::write_u32(actor + 0xD78, 2);
        }
    }
}

/// Spawns the landing smoke that matches the surface and the collecting player.
///
/// The effect is chosen from the three-name table at [`DAT_80B4E434`]:
/// `0` = `Wm_ob_itemlandsmoke`, `1` = `Wm_ob_itemsndlandsmk` (surfaces `3`,
/// `0xC`, `0xF`), `2` = `Wm_ob_itemsealandsmk` (player in water).
///
/// # Original
/// - Ghidra: `FUN_80a86070` at `0x80A86070` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86070_FUN_80a86070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that landed.
///
/// # Side effects
/// Spawns one of three named effects `80.0` above the actor.
///
/// # Safety
/// The actor position and the collision block at `+0x1EC` must be valid.
///
/// # Confidence
/// high - the surface list, the player query and the three-entry table are
/// explicit; the table contents come from the REL relocations.
pub unsafe fn fn_80a86070(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_u32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    write_f32(base + 8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z() + read_f32(crate::platform::rel(DAT_80B2E628)));

    let mut kind = 0usize;
    let surface = call1(FN_80070720, (actor + 0x1EC) as u32) as u16;
    if surface == 3 || surface == 0xC || surface == 0xF {
        kind = 1;
    }
    if call2(FN_80075270, crate::game::layouts::DActor::at(actor as usize).layer() as u32, 0) != 0 {
        kind = 2;
    }
    call5(
        FN_8016C890,
        platform::read_u32(crate::platform::rel(DAT_80B4E434) + kind * 4),
        0,
        base as u32,
        0,
        0,
    );
}

/// Splashes when the item lands in water.
///
/// The body reads the world x/z of the actor with `0x8006CED0`, probes the
/// surface twice (`0x80070BA0`/`0x80070BF0`) with the player id byte `+0x38F`,
/// and requests the splash `0x800943F0` when the surface is `3` and the probe
/// reports bit `0x8000`.
///
/// # Original
/// - Ghidra: `FUN_80a86160` at `0x80A86160` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86160_FUN_80a86160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that reached the water.
///
/// # Side effects
/// May request one splash effect; no actor field is written.
///
/// # Safety
/// The actor and the stage collision data must be valid.
///
/// # Confidence
/// high - both probes, the two masks and the splash call are explicit.
pub unsafe fn fn_80a86160(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    let base = point.as_mut_ptr() as usize;
    call2(FN_8006CED0, base as u32, actor as u32);

    let direction = crate::game::layouts::DActor::at(actor as usize).layer() as u32;
    let x = read_f32(base);
    let z = read_f32(base + 4);
    let kind = call3_f64_f64(FN_80070BA0, x as f64, z as f64, direction);
    let surface = call3_f64_f64(FN_80070BF0, x as f64, z as f64, direction);
    if ((surface >> 0x10) & 0xFF) == 3 && (kind & 0x8000) != 0 {
        call1(FN_800943F0, base as u32);
    }
}

/// Spawns the `Wm_ob_startail` trail while item type `2` is active.
///
/// The body asks the model root `+0x394` for its current object (slot `+0x28`),
/// compares that object against `0x803580C4` with slot `+0x14`, and starts the
/// trail through the `+0x86C` effect hook when the comparison returns zero.
///
/// # Original
/// - Ghidra: `FUN_80a861e0` at `0x80A861E0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a861e0_FUN_80a861e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item of type `2` (star).
///
/// # Side effects
/// May start one effect through the `+0x86C` hook.
///
/// # Safety
/// The vtable at `+0x394` and the hook at `+0x86C` must be live.
///
/// # Confidence
/// medium - the two vtable receivers are inferred from the register setup
/// because Ghidra prints the first call without arguments.
pub unsafe fn fn_80a861e0(actor: usize) {
    if platform::read_u16(actor + 0xDCA) != 2 {
        return;
    }

    let root = (actor + 0x394) as u32;
    let vtable = platform::read_u32(actor + 0x394) as usize;
    let object = call1(platform::read_u32(vtable + 0x28) as usize, root) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let result = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        object as u32,
        0x8035_80C4,
    );
    // observed: Ghidra prints `-1 < (int)(-u | u)`, the `u == 0` test.
    if result == 0 {
        let hook = platform::read_u32(actor + 0x86C) as usize;
        call6(
            platform::read_u32(hook + 0xA0) as usize,
            (actor + 0x86C) as u32,
            crate::platform::rel(DAT_80B4E440) as u32,
            0,
            (actor + 0xC0C) as u32,
            0,
            0,
        );
    }
}

/// Spawns the `Wm_ob_itempropeller` effect for item type `0xB`.
///
/// The structure is the same as [`fn_80a861e0`] with one more guard: the
/// wobble byte `+0xE00` must be zero.
///
/// # Original
/// - Ghidra: `FUN_80a86280` at `0x80A86280` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86280_FUN_80a86280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - propeller item.
///
/// # Side effects
/// May start one effect through the `+0x86C` hook.
///
/// # Safety
/// The vtable at `+0x394` and the hook at `+0x86C` must be live.
///
/// # Confidence
/// medium - the two vtable receivers are inferred from the register setup.
pub unsafe fn fn_80a86280(actor: usize) {
    if platform::read_u16(actor + 0xDCA) != 0xB || platform::read_u8(actor + 0xE00) != 0 {
        return;
    }

    let root = (actor + 0x394) as u32;
    let vtable = platform::read_u32(actor + 0x394) as usize;
    let object = call1(platform::read_u32(vtable + 0x28) as usize, root) as usize;
    let object_vtable = platform::read_u32(object) as usize;
    let result = call2(
        platform::read_u32(object_vtable + 0x14) as usize,
        object as u32,
        0x8035_80C4,
    );
    // observed: Ghidra prints `-1 < (int)(-u | u)`, the `u == 0` test.
    if result == 0 {
        let hook = platform::read_u32(actor + 0x86C) as usize;
        call6(
            platform::read_u32(hook + 0xA0) as usize,
            (actor + 0x86C) as u32,
            crate::platform::rel(DAT_80B4E450) as u32,
            0,
            (actor + 0xC18) as u32,
            0,
            0,
        );
    }
}

/// Spawns the falling-item effect: red-coin variant or plain fall.
///
/// `+0xDB0` selects `Wm_ob_redcioinitem02` (`0x80B4E464`) when non-zero and
/// `Wm_ob_itemfall` (`0x80B4E47C`) otherwise. The effect is emitted through the
/// `+0x994` hook, `8.0` above the actor.
///
/// # Original
/// - Ghidra: `FUN_80a86330` at `0x80A86330` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86330_FUN_80a86330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts falling.
///
/// # Side effects
/// Starts one effect through the `+0x994` hook.
///
/// # Safety
/// The hook at `+0x994` must be live.
///
/// # Confidence
/// high - the guard, both names and the six arguments are explicit.
pub unsafe fn fn_80a86330(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    write_f32(base + 4, crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2E58C)));
    platform::write_u32(base + 8, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    let hook = platform::read_u32(actor + 0x994) as usize;
    let name = if platform::read_u32(actor + 0xDB0) == 0 {
        crate::platform::rel(DAT_80B4E47C)
    } else {
        crate::platform::rel(DAT_80B4E464)
    };
    call6(
        platform::read_u32(hook + 0xA0) as usize,
        (actor + 0x994) as u32,
        name as u32,
        0,
        base as u32,
        0,
        0,
    );
}

/// Runs the contact test and latches the held flag.
///
/// Returns the raw contact result and mirrors it to `+0x45D`, so the next
/// frame can tell a fresh pickup from an ongoing carry.
///
/// # Original
/// - Ghidra: `FUN_80a86420` at `0x80A86420` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86420_FUN_80a86420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being tested.
///
/// # Returns
/// `true` when the contact test reported a hit.
///
/// # Side effects
/// Writes `+0x45D = 1` on a hit.
///
/// # Safety
/// The actor position and the contact data must be valid.
///
/// # Confidence
/// high - the single call, the store and the return value are explicit.
pub unsafe fn fn_80a86420(actor: usize) -> bool {
    let hit = call2(FN_80097700, actor as u32, (actor + 0xAC) as u32);
    if hit != 0 {
        platform::write_u8(actor + 0x45D, 1);
    }
    hit != 0
}

/// Applies the held/released damping after a contact test.
///
/// The old `+0x45D` value is read first, then `0x80097170(1.0, actor,
/// &position)` refreshes the contact state. A released item gets `-8.0` and
/// `-0.1875`; an item that just became held scales `+0xF8` by `0.5` and sets
/// `+0x114` to `0.5 * 0x8042C1B8`.
///
/// # Original
/// - Ghidra: `FUN_80a86470` at `0x80A86470` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86470_FUN_80a86470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being carried or dropped.
///
/// # Side effects
/// Writes `+0xF8` and `+0x114`; `0x80097170` may write `+0x45D`.
///
/// # Safety
/// The actor and the object at `0x8042C1B8` must be valid.
///
/// # Confidence
/// medium - the `0x8042C1B8` multiplier has no owner in this REL.
pub unsafe fn fn_80a86470(actor: usize) {
    let was_held = platform::read_u8(actor + 0x45D);
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );

    if platform::read_u8(actor + 0x45D) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    } else if was_held == 0 {
        let half = read_f32(crate::platform::rel(DAT_80B2E59C));
        let scaled = half * read_f32(DAT_8042C1B8);
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() * half);
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(scaled);
    }
}

/// Selects one switch clip and binds it to the `+0x804` animation block.
///
/// The clip name comes from `(&DAT_80B4E4B0)[index]` (`out`, `out2`, `out3`,
/// `wait`, `wait2`); the loop/attach flag comes from
/// `(&DAT_80B2E62C)[index]`. The selected clip is bound through `0x801651F0`,
/// the blend through `0x80169F80` and the rate through `0x801680E0`, then the
/// index is stored at `+0xD88`.
///
/// # Original
/// - Ghidra: `FUN_80a86540` at `0x80A86540` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86540_FUN_80a86540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item actor.
/// * `clip_index` - zero-based entry in the name/flag tables (`0..4`).
///
/// # Side effects
/// Rebinds `+0x804` and writes `+0xD88`.
///
/// # Safety
/// The model at `+0x540` and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - both table indirections and all four calls are explicit.
pub unsafe fn fn_80a86540(actor: usize, clip_index: i32) {
    let name = platform::read_u32(crate::platform::rel(DAT_80B4E4B0) + clip_index as usize * 4);
    let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (actor + 0x540) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0x804) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as usize as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2E62C) + clip_index as usize * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x804) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        (actor + 0x804) as u32,
    );
    platform::write_u32(actor + 0xD88, clip_index as u32);
}

/// Ensures the `wait` clip is selected.
///
/// No-op when `+0xD88` already holds `3` (`wait`); otherwise delegates to
/// [`fn_80a86540`].
///
/// # Original
/// - Ghidra: `FUN_80a865e0` at `0x80A865E0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a865e0_FUN_80a865e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item actor.
///
/// # Side effects
/// May rebind `+0x804` and write `+0xD88`.
///
/// # Safety
/// Same as [`fn_80a86540`].
///
/// # Confidence
/// high - the guard, the index and the call are explicit.
pub unsafe fn fn_80a865e0(actor: usize) {
    if platform::read_u32(actor + 0xD88) == 3 {
        return;
    }
    fn_80a86540(actor, 3);
}

/// Steps `+0xEC` toward `+0xF8` by the `+0x114` step.
///
/// Returns `1` once the target is reached (and clamps to it), `0` otherwise.
/// This is the small linear interpolator used by the pop frames.
///
/// # Original
/// - Ghidra: `FUN_80a86610` at `0x80A86610` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86610_FUN_80a86610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose value is stepping.
///
/// # Returns
/// `1` when the value reached the goal, `0` while it is still moving.
///
/// # Side effects
/// Writes the stepped value back to `+0xEC`.
///
/// # Safety
/// `actor` must be readable/writable at `+0xEC`, `+0xF8`, `+0x114`.
///
/// # Confidence
/// high - all three branches and the clamp are explicit.
pub unsafe fn fn_80a86610(actor: usize) -> u32 {
    let mut current = crate::game::layouts::DBaseActor::at(actor as usize).speed().y();
    let step = crate::game::layouts::DBaseActor::at(actor as usize).gravity();
    let goal = crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y();
    let mut reached = 0u32;

    if goal <= current {
        if current <= goal {
            if current == goal {
                reached = 1;
            }
        } else {
            current -= step;
            if current < goal {
                reached = 1;
                current = goal;
            }
        }
    } else {
        current += step;
        if goal < current {
            reached = 1;
            current = goal;
        }
    }

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(current);
    reached
}

/// Opens the pop sequence: clears the motion fields and chooses the twirl rate.
///
/// `+0xDC8` is set to `5` (the "popping" phase), the countdown `+0xD7C` is
/// cleared, and the side byte `+0xDF2` selects `+/-0.7` after a pickup or
/// `0.5`/`1.8` otherwise. The choice depends on `0x80A86510`, which is not
/// translated in this pass.
///
/// # Original
/// - Ghidra: `FUN_80a86680` at `0x80A86680` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86680_FUN_80a86680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was hit.
///
/// # Side effects
/// Writes eight actor fields and changes `+0xDC8`.
///
/// # Safety
/// `actor` must be writable; `0x80A86510` must be callable with no arguments
/// (its export takes none).
///
/// # Confidence
/// high - every store and both rate constants are explicit.
pub unsafe fn fn_80a86680(actor: usize) {
    platform::write_u16(actor + 0xDC8, 5);
    platform::write_u32(actor + 0xDBC, 1);
    platform::write_u32(actor + 0xD80, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E640))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E658))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5F8))));

    let side = platform::read_u8(actor + 0xDF2);
    if call0_ret_u32(crate::platform::rel(0x80A8_6510)) == 0 {
        let rate = if side == 0 {
            crate::platform::rel(DAT_80B2E678)
        } else {
            crate::platform::rel(DAT_80B2E674)
        };
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(rate)));
    } else {
        let rate = if side == 0 {
            crate::platform::rel(DAT_80B2E59C)
        } else {
            crate::platform::rel(DAT_80B2E670)
        };
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(rate)));
    }
}

/// The pop/twirl animation state machine (`+0xDC8` = phase 0..5).
///
/// Phase `0` chooses the first pop pose by item variant `+0xDAC` and arms the
/// `0x20`-frame timer `+0xD7C`. Phase `1` waits until the vertical speed
/// `+0xEC` turns negative, records the side in `+0xDF2`, and advances to `3`.
/// Phase `2` runs the base frame step and falls through to `3` once the tilt
/// `+0xE8` reaches zero. Phase `3` counts `+0xD7C` down and restarts the pop
/// through [`fn_80a86680`]. Any other phase steps the clip frame `+0xD80`
/// through the `+0xF8`/`+0x114` pair and emits sound `0x25B` until frame `6`.
///
/// # Original
/// - Ghidra: `FUN_80a86750` at `0x80A86750` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86750_FUN_80a86750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item in the pop sequence.
///
/// # Side effects
/// Writes the tilt/speed/frame fields, plays sound `0x25B`, and advances the
/// holder at `+0x544` through slot `+0x1C`.
///
/// # Safety
/// The actor, the effect manager `0x80429D60` and the holder at `+0x544` must
/// be live.
///
/// # Confidence
/// high - every phase, both tables and the sound call are explicit. Ghidra
/// prints `FUN_80a85d20()` without the actor because it lost the parameter;
/// the call is modelled as [`fn_80a85d20`] with the actor.
pub unsafe fn fn_80a86750(actor: usize) {
    if platform::read_u16(actor + 0xDC8) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
        platform::write_u32(actor + 0xD7C, 0x20);

        let rate_684 = platform::read_u32(crate::platform::rel(DAT_80B2E684));
        let scale_680 = platform::read_u32(crate::platform::rel(DAT_80B2E680));
        let rate_670 = platform::read_u32(crate::platform::rel(DAT_80B2E670));
        let scale_5e4 = platform::read_u32(crate::platform::rel(DAT_80B2E5E4));
        let speed_5c4 = platform::read_u32(crate::platform::rel(DAT_80B2E5C4));
        let rate_590 = platform::read_u32(crate::platform::rel(DAT_80B2E590));
        let zero = platform::read_u32(crate::platform::rel(DAT_80B2E4B4));

        if platform::read_u32(actor + 0xDAC) == 3 {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E67C))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(scale_5e4));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(scale_680));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(rate_684));
            platform::write_u32(actor + 0xDBC, 1);
            platform::write_u16(actor + 0xDC8, 2);
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E688))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed_5c4));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(rate_590));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(rate_670));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(zero));
            platform::write_u32(actor + 0xDBC, 0);
            platform::write_u16(actor + 0xDC8, 1);
        }
    }

    let zero = read_f32(crate::platform::rel(DAT_80B2E4B4));
    let phase = platform::read_u16(actor + 0xDC8);
    if phase == 2 {
        call1(FN_8006CD90, actor as u32);
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() == zero {
            platform::write_u16(actor + 0xDC8, 3);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        }
    } else if phase == 1 {
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < zero {
            platform::write_u8(actor + 0xDF2, 0);
            if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() < zero {
                platform::write_u8(actor + 0xDF2, 1);
            }
            platform::write_u32(actor + 0xDBC, 1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            platform::write_u16(actor + 0xDC8, 3);
        }
    } else if phase == 3 {
        if platform::read_u32(actor + 0xD7C) != 0 {
            let count = platform::read_u32(actor + 0xD7C) - 1;
            platform::write_u32(actor + 0xD7C, count);
        }
        if platform::read_u32(actor + 0xD7C) == 0 {
            fn_80a86680(actor);
        }
    } else {
        if fn_80a86610(actor) != 0 {
            let frame = platform::read_u32(actor + 0xD80) + 1;
            platform::write_u32(actor + 0xD80, frame);
            if frame < 6 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E640) + frame as usize * 4)));
                crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E658) + frame as usize * 4)));
            } else {
                platform::write_u32(actor + 0xD80, 6);
            }
        }
        if platform::read_u32(actor + 0xD80) == 5 && zero <= crate::game::layouts::DBaseActor::at(actor as usize).speed().y() {
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E68C))));
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B2E5E0)) as f64,
                (actor + 0x804) as u32,
            );
        }
        call1(FN_8006CD90, actor as u32);
        call1(FN_800955F0, actor as u32);

        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            out.as_mut_ptr() as usize as u32,
            (actor + 0xAC) as u32,
        );
        call5(
            FN_80199390,
            platform::read_u32(DAT_80429D60),
            0x25B,
            platform::read_u32(actor),
            out.as_ptr() as usize as u32,
            0,
        );
    }

    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}

/// Starts the `out` pop pose and resets the appear delay.
///
/// # Original
/// - Ghidra: `FUN_80a869f0` at `0x80A869F0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a869f0_FUN_80a869f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that enters the pop.
///
/// # Side effects
/// Rebinds the `out` clip, sets `+0xE02 = 0x1A`, `+0xD78 = 0` and copies the
/// spawn y `+0xD50` into `+0xB0`.
///
/// # Safety
/// Same as [`fn_80a86540`].
///
/// # Confidence
/// high - the clip index, the three stores and the copy are explicit.
pub unsafe fn fn_80a869f0(actor: usize) {
    fn_80a86540(actor, 0);
    platform::write_u8(actor + 0xE02, 0x1A);
    platform::write_u32(actor + 0xD78, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0xD50)));
}

/// Per-frame follow + landing handler for items with a parent or a floor.
///
/// Follows the parent for modes `+0xDA4` `1`/`2`, advances the `+0x544`
/// holder, runs the appear machine, and switches to the landing branch when
/// the animation frame passes `26.0`. The `+0x804` animation block finishing
/// forces the `wait` clip and [`fn_80a85e10`].
///
/// # Original
/// - Ghidra: `FUN_80a86a50` at `0x80A86A50` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86a50_FUN_80a86a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs up to six helper calls, including two address-only callees
/// (`0x80A85EF0`, `0x80A85650`).
///
/// # Safety
/// Every holder and the `+0x804` animation block must be live.
///
/// # Confidence
/// high - the thresholds, the two modes and the four calls are explicit.
pub unsafe fn fn_80a86a50(actor: usize) {
    if platform::read_u32(actor + 0xDA4) == 1 {
        fn_80a85c70(actor);
    } else if platform::read_u32(actor + 0xDA4) == 2 {
        fn_80a85cd0(actor);
    }

    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    fn_80a85f10(actor);

    let frame = call1_ret_f32(FN_80168080, (actor + 0x804) as u32);
    if read_f32(crate::platform::rel(DAT_80B2E690)) <= frame {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if call1(FN_80169020, (actor + 0x804) as u32) != 0 {
        fn_80a865e0(actor);
        fn_80a85e10(actor);
    }
}

/// Per-frame variant that keeps the item in the `wait` clip while airborne.
///
/// Same follow modes as [`fn_80a86a50`], but the holder is advanced through
/// [`fn_80a85590`]'s vtable slot and the landing call is guarded by item state
/// `+0xD94 != 3`.
///
/// # Original
/// - Ghidra: `FUN_80a86b60` at `0x80A86B60` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86b60_FUN_80a86b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs the follow step, the appear machine and up to three landing calls.
///
/// # Safety
/// Every holder and the `+0x804` animation block must be live.
///
/// # Confidence
/// high - the two modes, the state guard and the call order are explicit.
pub unsafe fn fn_80a86b60(actor: usize) {
    if platform::read_u32(actor + 0xDA4) == 1 {
        fn_80a85c70(actor);
    } else if platform::read_u32(actor + 0xDA4) == 2 {
        fn_80a85cd0(actor);
    }

    call1(crate::platform::rel(0x80A8_5590), actor as u32);
    fn_80a85f10(actor);

    if call1(FN_80169020, (actor + 0x804) as u32) != 0 {
        fn_80a85e10(actor);
        if platform::read_u32(actor + 0xD94) != 3 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        }
    }
}

/// Enters the drop or the "switch pops" state.
///
/// Item type `0xB` (propeller) takes the first branch: it records the side by
/// comparing x against the stage bounds, resets the pop pose and plays the
/// appear effect. Every other type records the spawn x `+0x238`, selects the
/// `out2` clip [`fn_80a86540`] and runs the contact test.
///
/// # Original
/// - Ghidra: `FUN_80a86bf0` at `0x80A86BF0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86bf0_FUN_80a86bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that just spawned.
///
/// # Side effects
/// Writes the motion fields, calls `0x80A85200(actor, 1)` (its export
/// truncates after eight stores) and `0x80A86600` (`out2` clip).
///
/// # Safety
/// The stage objects at `0x80429DD0`/`0x80429E00` must be live.
///
/// # Confidence
/// medium - the two stage globals and the truncated callee are address-only.
pub unsafe fn fn_80a86bf0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));

    if platform::read_u16(actor + 0xDCA) == 0xB {
        let field = platform::read_u32(DAT_80429DD0) as usize;
        let mode = platform::read_u8(field + 0x90079);
        if mode == 1 || mode == 3 {
            let reference = platform::read_u32(DAT_80429E00) as usize;
            let limit = read_f32(reference + 0x38)
                + read_f32(reference + 0x40) * read_f32(crate::platform::rel(DAT_80B2E59C));
            if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= limit {
                platform::write_u8(actor + 0xDF2, 0);
            } else {
                platform::write_u8(actor + 0xDF2, 1);
            }
        } else {
            platform::write_u8(actor + 0xDF2, 0);
        }

        fn_80a86680(actor);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C8))));
        if platform::read_u32(actor + 0xDB0) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E698))));
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E694))));
        }
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5F8))));
        platform::write_u8(actor + 0xE02, 2);
        platform::write_u32(actor + 0xD78, 0);
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E69C))));
        platform::write_u16(actor + 0xDC8, 0);
        platform::write_u16(actor + 0xDD0, 0x40);
        platform::write_u16(actor + 0xDD2, 0);
        platform::write_u8(actor + 0xDFA, 1);
        platform::write_u8(actor + 0xDF4, 0);
        // partial: 0x80A85200 writes eight render fields, then its export ends
        // in halt_baddata(); only the two stores are modelled by the callee.
        call2(crate::platform::rel(0x80A8_5200), actor as u32, 1);
        crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
        fn_80a86420(actor);
    }
}

/// Per-frame dispatch between the propeller and the normal item paths.
///
/// Type `0xB` runs the pop machine and the fall effect directly; every other
/// type arms the `+0xDC8` phase once, then runs the shared frame steps.
///
/// # Original
/// - Ghidra: `FUN_80a86d70` at `0x80A86D70` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86d70_FUN_80a86d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs up to seven helper calls and may change state.
///
/// # Safety
/// All holders, the class vtable and the effect hooks must be live.
///
/// # Confidence
/// high - both branches and every call are explicit.
pub unsafe fn fn_80a86d70(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
        fn_80a86330(actor);
        fn_80a86750(actor);
    } else {
        fn_80a86330(actor);
        if platform::read_u16(actor + 0xDC8) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
            crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
            platform::write_u16(actor + 0xDC8, 1);
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
            platform::write_u8(actor + 0xE02, 0);
            platform::write_u32(actor + 0xD78, 0);
        } else {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
            call1(FN_8006CDE0, actor as u32);
            call1(FN_800955F0, actor as u32);
            call2(crate::platform::rel(0x80A8_5260), actor as u32, 1);
            call1(crate::platform::rel(0x80A8_5470), actor as u32);
            call1(crate::platform::rel(0x80A8_5590), actor as u32);
            fn_80a86470(actor);
        }
    }
}

/// Drops the item onto the owner player from `48.0` above the stage floor.
///
/// # Original
/// - Ghidra: `FUN_80a86e40` at `0x80A86E40` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86e40_FUN_80a86e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts falling.
///
/// # Side effects
/// Clears the motion fields, selects the `wait2` clip [`fn_80a86540`], and
/// copies the owner position when `+0xD90` resolves.
///
/// # Safety
/// The stage object at `0x80429E00` must be live.
///
/// # Confidence
/// high - the clip index, the timer and the two position writes are explicit.
pub unsafe fn fn_80a86e40(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    fn_80a86540(actor, 4);
    platform::write_u32(actor + 0xE08, 0xE);

    let player = call1(FN_8005F900, platform::read_u32(actor + 0xD90)) as usize;
    if player != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(player + 0xAC)));
        let reference = platform::read_u32(DAT_80429E00) as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(reference + 0x3C) - read_f32(crate::platform::rel(DAT_80B2E6A0)));
    }
}

/// Per-frame fall and wobble handler.
///
/// Repeats the drop placement of [`fn_80a86e40`], decrements the ring timer
/// `+0xE08`, and toggles the wobble byte `+0xE00` every `14` frames. After six
/// toggles it stores y `600.0` and switches to the `0x80B73738` state.
///
/// # Original
/// - Ghidra: `FUN_80a86ed0` at `0x80A86ED0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86ed0_FUN_80a86ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item falling to its owner.
///
/// # Side effects
/// Writes the position, `+0xE08`, `+0xE0C`, `+0xE00`, `+0xB4` and may change
/// state.
///
/// # Safety
/// The stage object and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - the counter, the parity test and the state record are explicit.
pub unsafe fn fn_80a86ed0(actor: usize) {
    let player = call1(FN_8005F900, platform::read_u32(actor + 0xD90)) as usize;
    if player != 0 {
        platform::write_u32(actor + 0xAC, platform::read_u32(player + 0xAC));
        let reference = platform::read_u32(DAT_80429E00) as usize;
        write_f32(
            actor + 0xB0,
            read_f32(reference + 0x3C) - read_f32(crate::platform::rel(DAT_80B2E6A0)),
        );
    }

    if platform::read_u32(actor + 0xE08) != 0 {
        let timer = platform::read_u32(actor + 0xE08) - 1;
        platform::write_u32(actor + 0xE08, timer);
    }
    if platform::read_u32(actor + 0xE08) == 0 {
        platform::write_u32(actor + 0xE08, 0xE);
        let step = platform::read_u32(actor + 0xE0C) + 1;
        platform::write_u32(actor + 0xE0C, step);
        if (step as i32) < 6 {
            let wobble = if step & 1 == 0 { 0 } else { 1 };
            platform::write_u8(actor + 0xE00, wobble);
        } else {
            platform::write_u8(actor + 0xE00, 0);
            platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(DAT_80B2E5B8)));
            switch_state(actor, crate::platform::rel(0x80B7_3738));
        }
    }

    if platform::read_u16(actor + 0xDCA) == 0xB {
        let holder = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(holder + 0x1C) as usize,
            (actor + 0x544) as u32,
        );
    } else {
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }
}

/// Enters the "rise" pose used when the item leaves a block.
///
/// The tilt `+0xE8` comes from `0x80A84ED0` unless the rise flag `+0xDFB` is
/// already set, in which case it is cleared. The input latch `+0xE04` and the
/// active byte `+0xE10` are armed, and a fresh contact halves the twirl.
///
/// # Original
/// - Ghidra: `FUN_80a87310` at `0x80A87310` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87310_FUN_80a87310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts rising.
///
/// # Side effects
/// Writes `+0xE8`, `+0xDF4`, `+0xE04`, `+0xE10`, and on a hit `+0xF8`/`+0x114`.
///
/// # Safety
/// The actor and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// medium - the `0x8042C1B8` multiplier is address-only.
pub unsafe fn fn_80a87310(actor: usize) {
    if platform::read_u8(actor + 0xDFB) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    platform::write_u8(actor + 0xDF4, 1);
    platform::write_u32(actor + 0xE04, 1);

    if fn_80a86420(actor) {
        let half = read_f32(crate::platform::rel(DAT_80B2E59C));
        let scaled = half * read_f32(DAT_8042C1B8);
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() * half);
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(scaled);
    }
    platform::write_u8(actor + 0xE10, 1);
}

/// Main per-frame input handler for the switch item.
///
/// Runs the base frame steps, the splash check and the appear machine, then
/// handles the four input bits of `0x80096E60`:
/// bit `0` = active/pop, bit `1` = spin down, bit `2` = mirror and negate the
/// tilt. A successful collection (`0x80065110`) plays the burst and retires;
/// otherwise the item steps its y, may switch from state `3`, and updates the
/// fall effect.
///
/// # Original
/// - Ghidra: `FUN_80a873c0` at `0x80A873C0` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a873c0_FUN_80a873c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Many field writes, sound/effect calls and possible state changes. The
/// address-only callees are `0x80A85C30`, `0x80A86160`, `0x80A85AD0`,
/// `0x80A85520`, `0x80A85590`, `0x80A85650` and `0x80A85EF0`.
///
/// # Safety
/// The whole item actor and every embedded holder must be live.
///
/// # Confidence
/// high - every branch, mask and store is explicit.
pub unsafe fn fn_80a873c0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    fn_80a85f10(actor);

    let mut latch = 0u8;
    if platform::read_u16(actor + 0xDD6) == 0 {
        let flags = call1(FN_80096E60, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 == 0 {
            platform::write_u8(actor + 0xE10, 0);
            latch = 0;
        } else {
            if platform::read_u32(actor + 0xD94) == 4 || platform::read_u32(actor + 0xD94) == 7 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
            }
            if platform::read_u8(actor + 0xDFB) == 1 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
                platform::write_u8(actor + 0xDFB, 2);
            }
            if platform::read_u32(actor + 0xE04) != 0 || platform::read_u8(actor + 0xDF4) == 0 {
                fn_80a86070(actor);
                fn_80a865e0(actor);
            }
            platform::write_u8(actor + 0xE10, 1);
            latch = 1;
        }

        platform::write_u32(actor + 0xE04, 0);
        if flags & 4 != 0 {
            let side = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(actor as usize).set_facing(side);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
        if flags & 2 != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E8))));
        }
        fn_80a86470(actor);

        if call1(FN_80065110, actor as u32) != 0 {
            fn_80a85a20(actor);
            return;
        }
    }

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
    if platform::read_u32(actor + 0xD94) == 3
        && crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(DAT_80B2E4B4))
    {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        platform::write_u32(actor + 0xD94, 1);
    }
    if call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0 {
        fn_80a85ad0(actor);
    }
    call1(crate::platform::rel(0x80A8_5520), actor as u32);
    call1(crate::platform::rel(0x80A8_5590), actor as u32);
    platform::write_u8(actor + 0xDF4, latch);
}

/// Arms the drop-speed pair for the current rise flag.
///
/// When `+0xDFB` is clear the actor gets `+0xEC = 4.0` and a side-selected
/// turn rate at `+0xE8`; when it is set both motion words are cleared. The
/// ground probe `0x80097170` then runs with scale `1.0`, followed by the
/// contact test.
///
/// # Original
/// - Ghidra: `FUN_80a875b0` at `0x80A875B0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a875b0_FUN_80a875b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Writes `+0xE8`/`+0xEC`, runs the ground probe and the contact test.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// high - both branches and the two calls are explicit.
pub unsafe fn fn_80a875b0(actor: usize) {
    if platform::read_u8(actor + 0xDFB) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B8) + side * 4)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
    fn_80a86420(actor);
}

/// Per-frame update of the held-item state that plays the `0x264` sound.
///
/// Runs the three base steps and the appear machine. While the `+0xDD6`
/// guard is clear it reads the input mask from `0x80096E60`; bit `0` is the
/// release input, which picks `+0xEC` from `4.0`/`2.0`, refreshes the landing
/// smoke and emits the sound through `0x80198C30`. Bit `1` sets `+0xEC` to
/// `-2.0`; bit `2` mirrors `+0x348` and negates `+0xE8`. A successful
/// collection (`0x80065110`) retires the item, otherwise the y is stepped with
/// [`fn_80a85d20`] and the fall handler runs.
///
/// # Original
/// - Ghidra: `FUN_80a87640` at `0x80A87640` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87640_FUN_80a87640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - held item being updated.
///
/// # Side effects
/// Field writes, one effect sound, the collection burst and up to two
/// address-only helpers (`0x80A85C30`, `0x80A85EF0`, `0x80A85650`,
/// `0x80A85590`, `0x80A86160`).
///
/// # Safety
/// The actor, its holder chain and the effect manager at `0x80429D60` must be
/// live.
///
/// # Confidence
/// high - every branch, mask and call is explicit in the export.
pub unsafe fn fn_80a87640(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    fn_80a85f10(actor);

    if platform::read_u16(actor + 0xDD6) == 0 {
        let flags = call1(FN_80096E60, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 != 0 {
            if platform::read_u8(actor + 0x45C) == 0 {
                if platform::read_u8(actor + 0x45D) == 0 {
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
                } else {
                    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E0))));
                }
                fn_80a86070(actor);
                fn_80a865e0(actor);

                let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
                call2(
                    FN_8006A4B0,
                    out.as_mut_ptr() as usize as u32,
                    (actor + 0xAC) as u32,
                );
                call4(
                    FN_80198C30,
                    platform::read_u32(DAT_80429D60),
                    0x264,
                    out.as_ptr() as usize as u32,
                    0,
                );
            }
            if platform::read_u8(actor + 0xDFB) == 1 {
                platform::write_u8(actor + 0xDFB, 2);
                let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B8) + side * 4)));
            }
        }
        if flags & 2 != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        }
        if flags & 4 != 0 {
            let side = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
            crate::game::layouts::DActor::at(actor as usize).set_facing(side);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
        fn_80a86470(actor);

        if call1(FN_80065110, actor as u32) != 0 {
            fn_80a85a20(actor);
            return;
        }
    }

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
    if call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0 {
        fn_80a85ad0(actor);
    }
    call1(crate::platform::rel(0x80A8_5590), actor as u32);
}

/// Arms the drop or the launch variant selected by `+0xDC0`.
///
/// Phase `0` clears the pop phase `+0xDC8`, runs the pop machine, nudges
/// `+0xB0` by `16.0` away from the direction stored in `+0xDAC`, and arms the
/// `+0xD74` timer. Phases `1`/`2` set the side byte `+0xDF2`, take the y from
/// [`fn_80a85d20`], arm the pop phase `3` and clear the two motion words.
///
/// # Original
/// - Ghidra: `FUN_80a877e0` at `0x80A877E0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a877e0_FUN_80a877e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop or the launch.
///
/// # Side effects
/// Writes `+0xDC8`, `+0xD74`, `+0xE02`, `+0xD78`, `+0xDF2`, `+0xB4`, `+0xD7C`,
/// `+0xDBC`, `+0xEC` and `+0xE8`, and runs the pop machine.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - all three phases and every store are explicit.
pub unsafe fn fn_80a877e0(actor: usize) {
    if platform::read_u32(actor + 0xDC0) == 0 {
        platform::write_u16(actor + 0xDC8, 0);
        fn_80a86750(actor);
        if platform::read_u32(actor + 0xDAC) == 3 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(DAT_80B2E5AC)));
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5AC)));
        }
        platform::write_u32(actor + 0xD74, 0x10);
        platform::write_u8(actor + 0xE02, 2);
        platform::write_u32(actor + 0xD78, 0);
    } else {
        let side = if platform::read_u32(actor + 0xDC0) == 1 {
            0
        } else {
            1
        };
        platform::write_u8(actor + 0xDF2, side);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
        platform::write_u16(actor + 0xDC8, 3);
        platform::write_u32(actor + 0xD7C, 0x20);
        platform::write_u32(actor + 0xDBC, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        fn_80a86750(actor);
    }
}

/// Per-frame update of the arm-then-drop state.
///
/// Counts `+0xD74` down, calls `0x80A85EF0` on the last step and `0x80A85650`
/// at zero, runs the base steps while `+0xDBC` is clear, then the pop and
/// appear machines.
///
/// # Original
/// - Ghidra: `FUN_80a878e0` at `0x80A878E0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a878e0_FUN_80a878e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xD74` and runs up to five helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the two countdown tests and every call are explicit.
pub unsafe fn fn_80a878e0(actor: usize) {
    if platform::read_i32(actor + 0xD74) != 0 {
        let timer = platform::read_i32(actor + 0xD74) - 1;
        platform::write_i32(actor + 0xD74, timer);
    }
    if platform::read_i32(actor + 0xD74) == 1 {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
    if platform::read_i32(actor + 0xD74) == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if platform::read_u32(actor + 0xDBC) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    fn_80a86750(actor);
    fn_80a85f10(actor);
}

/// Enters the drop state, with a special path for item type `0xB`.
///
/// Type `0xB` sets the drop variant `+0xDAC = 2`, clears the pop phase, runs
/// the pop machine and uses `4000.0` as y. Every other type takes the y from
/// [`fn_80a85d20`], clears the motion words and sets `+0xEC = 4.0`. Both paths
/// arm the `+0xDD4`/`+0xDD6` timers, the appear delay and the contact test;
/// the non-`0xB` path also arms the `out2` clip and halves a fresh contact.
///
/// # Original
/// - Ghidra: `FUN_80a87980` at `0x80A87980` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87980_FUN_80a87980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Field writes, the pop machine, `0x80A85EF0`, `0x80A86600` and the contact
/// test; a hit halves `+0xF8`, `+0xEC` and sets `+0x114`.
///
/// # Safety
/// The actor and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// high - both type paths and the damped-contact block are explicit.
pub unsafe fn fn_80a87980(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        platform::write_u32(actor + 0xDAC, 2);
        platform::write_u16(actor + 0xDC8, 0);
        fn_80a86750(actor);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(read_f32(crate::platform::rel(DAT_80B2E5C8)));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    platform::write_u16(actor + 0xDD4, 8);
    platform::write_u16(actor + 0xDD6, 1);
    call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    platform::write_u8(actor + 0xE02, 2);
    platform::write_u32(actor + 0xD78, 0);
    platform::write_u32(actor + 0xDBC, 0);
    platform::write_u32(actor + 0xD84, 0);

    if platform::read_u16(actor + 0xDCA) != 0xB {
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
        if fn_80a86420(actor) {
            let half = read_f32(crate::platform::rel(DAT_80B2E59C));
            let scaled = half * read_f32(DAT_8042C1B8);
            let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * half;
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() * half);
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(scaled);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
        }
    }
}

/// Per-frame update of the drop state, split by item type.
///
/// Type `0xB` waits for `+0xDD6` and then runs the fall handler and the pop
/// machine. Every other type reads the input mask, runs the splash check and
/// on bit `0` arms `+0xDF4`, the landing smoke, the `wait` clip and the reset
/// helper; then damping, collection and the shared y step.
///
/// # Original
/// - Ghidra: `FUN_80a87a90` at `0x80A87A90` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87a90_FUN_80a87a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Field writes, the splash check, the collection burst and up to six
/// address-only helpers.
///
/// # Safety
/// The actor, its holder chain and the effect manager must be live.
///
/// # Confidence
/// high - both type paths, the input bit and the collection branch are
/// explicit.
pub unsafe fn fn_80a87a90(actor: usize) {
    if platform::read_u32(actor + 0xDBC) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    fn_80a85f10(actor);

    if platform::read_u16(actor + 0xDCA) == 0xB {
        if platform::read_u16(actor + 0xDD6) == 0 {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
            fn_80a86750(actor);
        }
    } else {
        let flags = call1(FN_80096E60, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 != 0 {
            platform::write_u8(actor + 0xDF4, 1);
            fn_80a86070(actor);
            fn_80a865e0(actor);
            fn_80a85e10(actor);
        }
        fn_80a86470(actor);

        if call1(FN_80065110, actor as u32) == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
            if platform::read_u16(actor + 0xDD6) == 0
                && call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0
            {
                fn_80a85ad0(actor);
            }
        } else {
            fn_80a85a20(actor);
        }
    }
}

/// Enters the ground-move state: side turn rate, then a speed of `4.0` or
/// `-4.0` depending on `+0xD94 == 5`.
///
/// Also arms the `+0xDD8` timer, ensures the `out2` clip and runs the contact
/// test.
///
/// # Original
/// - Ghidra: `FUN_80a87bb0` at `0x80A87BB0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87bb0_FUN_80a87bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the ground move.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0xDD8`, then calls `0x80A86600` and the
/// contact test.
///
/// # Safety
/// The actor and the item state word must be live.
///
/// # Confidence
/// high - the two speed constants and the timer are explicit.
pub unsafe fn fn_80a87bb0(actor: usize) {
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B8) + side * 4)));
    if platform::read_u32(actor + 0xD94) == 5 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6AC))));
    }
    platform::write_u16(actor + 0xDD8, 8);
    call1(crate::platform::rel(0x80A8_6600), actor as u32);
    fn_80a86420(actor);
}

/// Per-frame update of the ground-move state.
///
/// Runs the base steps and the damping helper, advances the `+0xDD8` timer and
/// when it reaches zero calls the reset, `wait` clip and drop helpers.
///
/// # Original
/// - Ghidra: `FUN_80a87c40` at `0x80A87C40` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87c40_FUN_80a87c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xDD8` and runs up to six helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the countdown and the three exit calls are explicit.
pub unsafe fn fn_80a87c40(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    fn_80a86470(actor);
    call1(crate::platform::rel(0x80A8_5590), actor as u32);

    if platform::read_u16(actor + 0xDD8) != 0 {
        let timer = platform::read_u16(actor + 0xDD8) - 1;
        platform::write_u16(actor + 0xDD8, timer);
    }
    if platform::read_u16(actor + 0xDD8) == 0 {
        fn_80a85e10(actor);
        fn_80a865e0(actor);
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
}

/// Resets the motion words and re-arms the ground contact box.
///
/// Clears `+0xF4`/`+0xFC`, sets the release speed `-8.0`, the animation step
/// `-0.1875`, both timers `+0xDC8`/`+0xDD8`, `+0xDFA = 1`, `+0xDF4 = 0`, and
/// calls `0x80A85200` with mode `1` before caching the x position.
///
/// # Original
/// - Ghidra: `FUN_80a87cc0` at `0x80A87CC0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87cc0_FUN_80a87cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being reset.
///
/// # Side effects
/// Several field writes, the address-only `0x80A85200` call and the `+0x238`
/// cache.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - every store is explicit.
pub unsafe fn fn_80a87cc0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    platform::write_u16(actor + 0xDC8, 0);
    platform::write_u16(actor + 0xDD8, 0);
    platform::write_u8(actor + 0xDFA, 1);
    platform::write_u8(actor + 0xDF4, 0);
    call2(crate::platform::rel(0x80A8_5200), actor as u32, 1);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
}

/// Per-frame update of the reset state: waits for the fall to reach the floor.
///
/// While `+0xEC` is at or below `0.0` it stops the fall once, arms
/// `+0xDD8 = 1`, runs the stand helper with mode `1` and applies the damping.
///
/// # Original
/// - Ghidra: `FUN_80a87d50` at `0x80A87D50` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87d50_FUN_80a87d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xEC` through the engine, writes `+0xDD8` and runs up to six
/// helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the float guard and the two timers are explicit.
pub unsafe fn fn_80a87d50(actor: usize) {
    if platform::read_u16(actor + 0xDD8) == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(DAT_80B2E4B4)) {
        if platform::read_u16(actor + 0xDD8) == 0 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
            platform::write_u16(actor + 0xDD8, 1);
        }
        call2(crate::platform::rel(0x80A8_5260), actor as u32, 1);
        fn_80a86470(actor);
    }
}

/// Enters the hover or the launch variant selected by `+0xD98 == 3`.
///
/// The hover branch drops `+0xB0` by `32.0`, clears `+0xEC` and writes the
/// AABB `0/16/0/32` plus extents `272/272/96/96`. The other branch sets the
/// upward speed `3.0`, the `0x1C` timer, the release speed and the turn rate.
/// Both then run the contact test and [`fn_80a85d20`]; the hover branch
/// finishes with the `-0.0625` animation step and the `-2.0` fall speed.
///
/// # Original
/// - Ghidra: `FUN_80a87de0` at `0x80A87DE0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87de0_FUN_80a87de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the state.
///
/// # Side effects
/// Many field writes; the contact test and the y selector are called.
///
/// # Safety
/// The actor and its motion words must be live.
///
/// # Confidence
/// high - both variants and every constant are explicit.
pub unsafe fn fn_80a87de0(actor: usize) {
    if platform::read_i32(actor + 0xD98) == 3 {
        let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(DAT_80B2E6B0));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8))));
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 4)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 8)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 12)));
        crate::game::layouts::DActor::at(actor as usize).set_unk_338(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_33c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_340(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_344(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5A8))));
        platform::write_u16(actor + 0xDCC, 0x1C);
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }

    fn_80a86420(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
    platform::write_u8(actor + 0x45D, 0);

    if platform::read_i32(actor + 0xD98) == 3 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6BC))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        platform::write_u16(actor + 0xDCC, 0x1C);
    }
}

/// Retires the hover state after its timer expires and awards the score.
///
/// Advances the yaw by `0x1000`, bubbles `+0xB0` by `12.0` while the hover
/// variant counts down, and on expiry selects `0x80060250` or `0x800B5180`
/// through the global byte `0x8042A21F`, requests the score effect through
/// `0x800E20A0` and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a87f20` at `0x80A87F20` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87f20_FUN_80a87f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin-like item being retired.
///
/// # Side effects
/// Writes `+0x102`, `+0xB0`, `+0xDCC`, calls the score helpers and
/// `0x80162510`.
///
/// # Safety
/// The actor, the player array at `0x8042A1C8` and the effect manager must be
/// live.
///
/// # Confidence
/// high - the timer, the two score paths and the retire call are explicit.
pub unsafe fn fn_80a87f20(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let mut retire = false;
    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x1000);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw) as i16);

    if platform::read_i32(actor + 0xD98) == 3 {
        if platform::read_u16(actor + 0xDCC) == 0 {
            retire = true;
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5D0)));
        } else {
            let timer = platform::read_u16(actor + 0xDCC) - 1;
            platform::write_u16(actor + 0xDCC, timer);
        }
    } else if platform::read_u16(actor + 0xDCC) == 0 {
        retire = true;
    } else {
        let timer = platform::read_u16(actor + 0xDCC) - 1;
        platform::write_u16(actor + 0xDCC, timer);
    }

    if retire {
        if platform::read_u8(DAT_8042A21F) == 0 {
            // observed: the export reads the word and narrows it to `char`.
            call1(FN_80060250, (platform::read_u32(actor + 0xD90) as u8) as u32);
        } else {
            call1(FN_800B5180, platform::read_u32(actor + 0xD90));
        }
        call6_f64x2(
            FN_800E20A0,
            read_f32(crate::platform::rel(DAT_80B2E4B4)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E4B4)) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            0,
            platform::read_u32(actor + 0xD90),
        );
        call1(FN_80162510, actor as u32);
    }
}

/// Re-arms the drop when the `+0xDFE` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80a88040` at `0x80A88040` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88040_FUN_80a88040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being re-armed.
///
/// # Side effects
/// Calls the `wait` clip, the reset helper and `0x80A85EF0`.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the single guard and the three calls are explicit.
pub unsafe fn fn_80a88040(actor: usize) {
    if platform::read_u8(actor + 0xDFE) != 0 {
        fn_80a865e0(actor);
        fn_80a85e10(actor);
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
}

/// Resets the motion words and installs the ground trigger box.
///
/// Clears `+0xF4`/`+0xFC`/`+0xE8`/`+0xEC`/`+0xF0`, sets the release speed and
/// the `-0.1875` animation step, `+0xDFA = 3`, `+0xDF4 = 0`, then builds the
/// trigger descriptor `+0xBD4` (`0x800, 0, 0`) and passes it to `0x8006D090`
/// with the read-only words `0x80B2E518`/`0x80B2E530`.
///
/// # Original
/// - Ghidra: `FUN_80a88090` at `0x80A88090` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88090_FUN_80a88090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being placed.
///
/// # Side effects
/// Many field writes, one trigger registration and the `+0x238` cache.
///
/// # Safety
/// The collision probe at `+0x1EC` and the two descriptor words must be
/// valid.
///
/// # Confidence
/// high - every store and the five call arguments are explicit.
pub unsafe fn fn_80a88090(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    platform::write_u8(actor + 0xDFA, 3);
    platform::write_u8(actor + 0xDF4, 0);
    platform::write_u32(actor + 0xBD4, 0x800);
    platform::write_u32(actor + 0xBD8, 0);
    platform::write_u32(actor + 0xBDC, 0);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        (actor + 0xBD4) as u32,
        crate::platform::rel(DAT_80B2E518) as u32,
        crate::platform::rel(DAT_80B2E530) as u32,
    );
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
    platform::write_u32(actor + 0xD74, 0);
}

/// Per-frame update of the placed state.
///
/// Counts `+0xD74` down; at zero it runs the fall helper, the base steps, the
/// stand helper with mode `0` and the damping.
///
/// # Original
/// - Ghidra: `FUN_80a88150` at `0x80A88150` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88150_FUN_80a88150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xD74` and runs five helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the countdown and all five calls are explicit.
pub unsafe fn fn_80a88150(actor: usize) {
    if platform::read_i32(actor + 0xD74) != 0 {
        let timer = platform::read_i32(actor + 0xD74) - 1;
        platform::write_i32(actor + 0xD74, timer);
    }
    if platform::read_i32(actor + 0xD74) == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        call2(crate::platform::rel(0x80A8_5260), actor as u32, 0);
        fn_80a86470(actor);
    }
}

/// Enters the placed state, split by item type `0xB`.
///
/// Type `0xB` sets the release speed, the turn rate, the pop phase `1`, the
/// `0x1E8` trigger (which carries no box words) and the `0x20` pop instead of
/// the `0x40` pop. Other types install the full trigger box and the `out2`
/// clip. Both share the `+0xD74 = 8` timer and the appear delay.
///
/// # Original
/// - Ghidra: `FUN_80a881d0` at `0x80A881D0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a881d0_FUN_80a881d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the placed state.
///
/// # Side effects
/// Field writes, up to two trigger registrations and one `0x80A86600` call.
///
/// # Safety
/// The collision probe at `+0x1EC` and the class vtable must be live.
///
/// # Confidence
/// high - both type paths and every store are explicit.
pub unsafe fn fn_80a881d0(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        platform::write_u16(actor + 0xDC8, 1);
        call5(
            FN_8006D090,
            (actor + 0x1EC) as u32,
            actor as u32,
            0,
            crate::platform::rel(DAT_80B2E524) as u32,
            0,
        );
        crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E688))));
        platform::write_u32(actor + 0xD7C, 0x20);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C8))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        platform::write_u8(actor + 0xDF4, 0);
        platform::write_u32(actor + 0xBD4, 0x800);
        platform::write_u32(actor + 0xBD8, 0);
        platform::write_u32(actor + 0xBDC, 0);
        call5(
            FN_8006D090,
            (actor + 0x1EC) as u32,
            actor as u32,
            (actor + 0xBD4) as u32,
            crate::platform::rel(DAT_80B2E524) as u32,
            crate::platform::rel(DAT_80B2E530) as u32,
        );
        crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
    }
    platform::write_u32(actor + 0xD74, 8);
    platform::write_u8(actor + 0xE02, 2);
    platform::write_u32(actor + 0xD78, 0);
    platform::write_u32(actor + 0xDAC, 2);
    platform::write_u32(actor + 0xDBC, 0);
}

/// Per-frame update of the moving item, split by item type.
///
/// Type `0xB` counts `+0xD74` down and runs the base, appear and pop steps.
/// Every other type applies the stand helper and reads three engine queries,
/// builds a four-bit mask and, when only bit `0` survives, arms the `wait`
/// clip and the landing/idle switch.
///
/// # Original
/// - Ghidra: `FUN_80a88300` at `0x80A88300` (384 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88300_FUN_80a88300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Field writes and up to nine calls, including the address-only
/// `0x80A85260`, `0x80A85650` and `0x80A85590`.
///
/// # Safety
/// The actor, its ground probe `+0x1EC` and its class vtable must be live.
///
/// # Confidence
/// high - both paths and the four-bit mask are explicit.
pub unsafe fn fn_80a88300(actor: usize) {
    if platform::read_i32(actor + 0xD74) != 0 {
        let timer = platform::read_i32(actor + 0xD74) - 1;
        platform::write_i32(actor + 0xD74, timer);
    }
    if platform::read_i32(actor + 0xD74) == 1 {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }

    let ready = if platform::read_u16(actor + 0xDCA) == 0xB {
        platform::read_i32(actor + 0xD74) == 0
    } else {
        true
    };
    if ready {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if platform::read_u32(actor + 0xDBC) == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    fn_80a85f10(actor);

    if platform::read_u16(actor + 0xDCA) == 0xB {
        fn_80a86750(actor);
    } else {
        let mut flags = 0u32;
        let mut carry = 0u32;
        if platform::read_i32(actor + 0xD74) == 0 {
            call2(crate::platform::rel(0x80A8_5260), actor as u32, 0);
            carry = call1(FN_80096F60, actor as u32);
            if call1(FN_80070CB0, (actor + 0x1EC) as u32) != 0 {
                flags = 1;
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            }
        }
        if call2(FN_8006EF40, (actor + 0x1EC) as u32, carry) != 0 {
            flags |= 2;
        }
        if call1(FN_80097050, actor as u32) != 0 {
            flags |= 4;
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        }
        if flags == 1 {
            fn_80a865e0(actor);
            fn_80a85d60(actor);
        }
        fn_80a86470(actor);
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }
}

/// Chooses the launch velocity for item type `0xB` or for the bounce state.
///
/// Type `0xB` takes the y from [`fn_80a85d20`] and either a randomised
/// horizontal/vertical pair (`0.5 + rand(0.5)`, `3.5 + rand(1.1) - 1.0`) when
/// `+0xDA8 == 0`, or the side-symmetric `1.8` tilt with `2.5` at `+0xEC`.
/// Other types use `0.3 + rand(0.7)` with `2.5 + rand(2.1)` on the randomised
/// path, or the `1.8` tilt with `3.4` on the fixed path. The chosen state is
/// then armed through [`fn_80a881d0`].
///
/// # Original
/// - Ghidra: `FUN_80a88480` at `0x80A88480` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88480_FUN_80a88480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose launch is chosen.
///
/// # Side effects
/// Writes `+0xB4`, `+0xE8`, `+0xEC`, `+0xF0`, `+0xD7C` and calls
/// [`fn_80a881d0`]. The Ghidra GQR save/restore pseudo-ops are not real calls
/// and are omitted.
///
/// # Safety
/// The actor and its side byte `+0x348` must be readable.
///
/// # Confidence
/// medium - the flow is explicit, but the `0x800B2F10` jitter helper is
/// modelled from its call shape only.
pub unsafe fn fn_80a88480(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
        let speed = read_f32(crate::platform::rel(DAT_80B2E5E4));
        if platform::read_u32(actor + 0xDA8) == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E59C)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E59C)) as f64 + jitter;
            if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
                x = -x;
            }
            let jitter2 = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E6D0)) as f64) as f64;
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x as f32);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y((read_f32(crate::platform::rel(DAT_80B2E5C4)) as f64 + jitter2) as f32 - read_f32(crate::platform::rel(DAT_80B2E590)));
            fn_80a881d0(actor);
            platform::write_u32(actor + 0xD7C, 0x40);
            return;
        }
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6C0) + side * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    } else if platform::read_u32(actor + 0xDA8) == 0 {
        let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E678)) as f64) as f64;
        let mut x = read_f32(crate::platform::rel(DAT_80B2E6D4)) as f64 + jitter;
        if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            x = -x;
        }
        let jitter2 = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E6D8)) as f64) as f64;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x as f32);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y((read_f32(crate::platform::rel(DAT_80B2E5E4)) as f64 + jitter2) as f32);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    } else {
        let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6C8) + side * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6DC))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    fn_80a881d0(actor);
}

/// Enters the bounce state, with a special path for item type `0xB`.
///
/// Type `0xB` drops `+0xB0` by `8.0`, sets the pop phase `2`, the twirl rate
/// `0.0625`, the `-0.046875` step, `+0xDF2` from the side byte and the `0x10`
/// timer. The other types use `0.3 + rand(0.7)` on the randomised path or the
/// side-symmetric `2.0` tilt, then run the state entry and the damped contact.
///
/// # Original
/// - Ghidra: `FUN_80a88610` at `0x80A88610` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88610_FUN_80a88610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the bounce.
///
/// # Side effects
/// Many field writes, the `0x800B2F10` jitter calls, [`fn_80a881d0`] and the
/// contact test.
///
/// # Safety
/// The actor, its side byte and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the jitter helper is modelled from its
/// call shape only.
pub unsafe fn fn_80a88610(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(DAT_80B2E58C)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
        platform::write_u32(actor + 0xDAC, 3);
        platform::write_u16(actor + 0xDC8, 2);
        platform::write_u8(actor + 0xE02, 2);
        platform::write_u32(actor + 0xD78, 0);
        platform::write_u32(actor + 0xDBC, 1);
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E67C))));
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E684))));
        platform::write_u8(actor + 0xDF2, crate::game::layouts::DActor::at(actor as usize).facing());
        platform::write_u32(actor + 0xD74, 0x10);

        let tilt = read_f32(crate::platform::rel(DAT_80B2E680));
        if platform::read_u32(actor + 0xDA8) == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E59C)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E680)) as f64 + jitter;
            if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
                x = -x;
            }
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x as f32);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E0))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            platform::write_u32(actor + 0xD7C, 0x40);
        } else {
            let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6E0) + side * 4)));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(tilt);
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            platform::write_u32(actor + 0xD7C, 0x20);
        }
    } else {
        if platform::read_u32(actor + 0xDA8) == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E678)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E6D4)) as f64 + jitter;
            if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
                x = -x;
            }
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x as f32);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        } else {
            let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6E8) + side * 4)));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        }
        fn_80a881d0(actor);
        if fn_80a86420(actor) {
            let half = read_f32(crate::platform::rel(DAT_80B2E59C));
            let scaled = half * read_f32(DAT_8042C1B8);
            let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * half;
            crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() * half);
            crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(scaled);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
        }
        platform::write_u32(actor + 0xDAC, 3);
    }
}

/// Dispatches the per-frame update between the `0xB` and the generic paths.
///
/// Type `0xB` runs the timer, base, appear and pop steps directly; every other
/// type forwards to [`fn_80a88300`] with the same actor.
///
/// # Original
/// - Ghidra: `FUN_80a88810` at `0x80A88810` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88810_FUN_80a88810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// The `0xB` path runs five helpers; the other path forwards to
/// [`fn_80a88300`].
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the type guard and both paths are explicit.
pub unsafe fn fn_80a88810(actor: usize) {
    if platform::read_u16(actor + 0xDCA) == 0xB {
        if platform::read_i32(actor + 0xD74) != 0 {
            let timer = platform::read_i32(actor + 0xD74) - 1;
            platform::write_i32(actor + 0xD74, timer);
        }
        if platform::read_i32(actor + 0xD74) == 1 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        }
        if platform::read_i32(actor + 0xD74) == 0 {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
        }
        if platform::read_u32(actor + 0xDBC) == 0 {
            call1(FN_8006CDE0, actor as u32);
            call1(FN_800955F0, actor as u32);
        }
        fn_80a85f10(actor);
        fn_80a86750(actor);
    } else {
        fn_80a88300(actor);
    }
}

/// Enters the hover variant that keeps the actor above the owner.
///
/// The `+0xD98 == 3` branch drops `+0xB0` by `80.0`, writes the AABB
/// `0/16/0/32` and extents `272/272/96/96`, then runs the ground probe with
/// scale `1.0` and the y selector. The other branch rises by `16.0`, sets the
/// upward speed `3.0`, the `0x1C` timer and the release speed. Both finish
/// with the `-0.0625` step and the `-2.0` fall speed when the hover variant is
/// active.
///
/// # Original
/// - Ghidra: `FUN_80a888c0` at `0x80A888C0` (324 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a888c0_FUN_80a888c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the state.
///
/// # Side effects
/// Many field writes, the ground probe and the y selector.
///
/// # Safety
/// The actor and its motion words must be live.
///
/// # Confidence
/// high - both variants and every constant are explicit.
pub unsafe fn fn_80a888c0(actor: usize) {
    if platform::read_i32(actor + 0xD98) == 3 {
        let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(crate::platform::rel(DAT_80B2E628));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8))));
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 4)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 8)));
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 12)));
        crate::game::layouts::DActor::at(actor as usize).set_unk_338(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_33c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_340(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
        crate::game::layouts::DActor::at(actor as usize).set_unk_344(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
    } else {
        let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5AC));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5A8))));
        platform::write_u16(actor + 0xDCC, 0x1C);
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);
    }

    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + 0xAC) as u32,
    );
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(fn_80a85d20(actor));
    platform::write_u8(actor + 0x45D, 0);

    if platform::read_i32(actor + 0xD98) == 3 {
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6BC))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        platform::write_u16(actor + 0xDCC, 0x1C);
    }
}

/// Advances the yaw and adds ten to the player counter when the timer expires.
///
/// The counter lives at `0x80354EA0`; the player index at `+0xD90` selects a
/// word in the table at `0x80354E60`, which in turn selects the counter slot.
/// The state then switches to the BSS record `0x80B73AF8`.
///
/// # Original
/// - Ghidra: `FUN_80a88a20` at `0x80A88A20` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88a20_FUN_80a88a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin-like item being updated.
///
/// # Side effects
/// Advances `+0x102`, decrements `+0xDCC`, adds ten to a `main.dol` counter and
/// changes state.
///
/// # Safety
/// The player table at `0x80354E60` and the class vtable must be valid.
///
/// # Confidence
/// medium - the two `main.dol` tables are address-only; their element types are
/// `// unknown:`.
pub unsafe fn fn_80a88a20(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let yaw = (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(0x1000);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw) as i16);

    if platform::read_u16(actor + 0xDCC) == 0 {
        let player = platform::read_i32(actor + 0xD90);
        let slot = platform::read_i32(player as usize * 4 + DAT_80354E60);
        let counter = platform::read_i32(slot as usize * 4 + DAT_80354EA0);
        platform::write_i32(slot as usize * 4 + DAT_80354EA0, counter + 10);
        switch_state(actor, crate::platform::rel(STATE_80B73AF8));
    } else {
        let timer = platform::read_u16(actor + 0xDCC) - 1;
        platform::write_u16(actor + 0xDCC, timer);
    }
}

/// Copies the owner position and velocity, then updates the item height.
///
/// When the player query `0x80162590` resolves, the actor position
/// `+0xAC..+0xB4` is overwritten from owner `+0x8E0..+0x8E8` and the three
/// velocity words `+0xDC/+0xE0/+0xE4` from owner `+0x8F8`. If the item is
/// still attached (`0x80A85650` non-zero), the `0x800B1100` effect/score
/// request runs with the two words at `+0xC00`/`+0xC04`. The tail takes the y
/// from [`fn_80a85d20`], adding `80.0` when no player carries the item.
///
/// # Original
/// - Ghidra: `FUN_80a88d50` at `0x80A88D50` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88d50_FUN_80a88d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item following the owner.
///
/// # Side effects
/// Copies eight words, may run `0x800B1100`, `0x80A85520` and `0x80A85590`,
/// and writes `+0xB4`.
///
/// # Safety
/// The owner object and the `main.dol` player array must be live.
///
/// # Confidence
/// medium - the `0x800B1100` argument roles are inferred from the call shape.
pub unsafe fn fn_80a88d50(actor: usize) {
    let owner = call0_ret_u32(FN_80162590) as usize;
    if owner != 0 {
        platform::write_u32(actor + 0xAC, platform::read_u32(owner + 0x8E0));
        platform::write_u32(actor + 0xB0, platform::read_u32(owner + 0x8E4));
        platform::write_u32(actor + 0xB4, platform::read_u32(owner + 0x8E8));
        let velocity = platform::read_u32(owner + 0x8F8);
        platform::write_u32(actor + 0xDC, velocity);
        platform::write_u32(actor + 0xE0, velocity);
        platform::write_u32(actor + 0xE4, velocity);

        if call1(crate::platform::rel(0x80A8_5650), actor as u32) != 0 {
            call5_f64x2(
                FN_800B1100,
                read_f32(actor + 0xC00) as f64,
                read_f32(actor + 0xC04) as f64,
                platform::read_u32(DAT_80429F30),
                platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
                1,
            );
        }
        call1(crate::platform::rel(0x80A8_5520), actor as u32);
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }

    let release_y = fn_80a85d20(actor);
    write_f32(actor + 0xB4, release_y);
    if platform::read_u8(actor + 0x38F) == 0 {
        write_f32(actor + 0xB4, release_y + read_f32(crate::platform::rel(DAT_80B2E628)));
    }
}

// ---------------------------------------------------------------------------
// 29. Wave 26: two `daEnItem_c` helpers next to the wave-25 run
// ---------------------------------------------------------------------------
//
// These two addresses sit between the wave-24 and wave-25 blocks and were the
// only complete, untranslated exports in that range. They reuse
// [`fn_80a86540`], which wave 25 already translated.

/// Binds the `out2` clip (`index 1`) through [`fn_80a86540`].
///
/// # Original
/// - Ghidra: `FUN_80a86600` at `0x80A86600` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86600_FUN_80a86600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` actor.
///
/// # Side effects
/// Rebinds `+0x804` and writes `+0xD88`.
///
/// # Safety
/// The clip tables and the animation block must be valid.
///
/// # Confidence
/// high - a single tail call with a literal index.
pub unsafe fn fn_80a86600(actor: usize) {
    fn_80a86540(actor, 1);
}

/// Binds the `out3` clip (`index 2`), raises the "held" byte and clears the
/// fall timer.
///
/// `+0xE02 = 0x1A`, `+0xD78 = 0`, then the position height `+0xB0` is copied
/// from `+0xD50`.
///
/// # Original
/// - Ghidra: `FUN_80a86b00` at `0x80A86B00` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86b00_FUN_80a86b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` actor.
///
/// # Side effects
/// Rebinds `+0x804`, writes `+0xD88`, `+0xE02`, `+0xD78` and `+0xB0`.
///
/// # Safety
/// The clip tables, `+0xD50` and the animation block must be valid.
///
/// # Confidence
/// high - the call, the two constants and the copied height are explicit.
pub unsafe fn fn_80a86b00(actor: usize) {
    fn_80a86540(actor, 2);
    platform::write_u8(actor + 0xE02, 0x1A);
    platform::write_u32(actor + 0xD78, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(actor + 0xD50));
}

/// Reports whether the actor's fade byte differs from its recorded target.
///
/// # Original
/// - Ghidra: `FUN_80a85610` at `0x80A85610` (64 bytes)
/// - Extent: `0x80A85610..0x80A85650` (64 bytes), closing `blr` at `0x80A8564C`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85610_FUN_80a85610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Returns
/// `1` when the `+0xBEC` word is zero, when `+0xDFF` is `-1`, or when it
/// differs from `+0xE03`; `0` only when both bytes are valid and equal.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the two signed-byte loads and the `(a-b)|(b-a)` sign test are the
/// whole body. The extent in `functions.tsv` (100 bytes) includes the next
/// prologue; the reachable span ends at the second `blr` (64 bytes).
pub unsafe fn fn_80a85610(actor: usize) -> u32 {
    if platform::read_u32(actor + 0xBEC) != 0 {
        let other = platform::read_u8(actor + 0xDFF) as i8 as i32;
        if other != -1 {
            let own = platform::read_u8(actor + 0xE03) as i8 as i32;
            return (own.wrapping_sub(other) | other.wrapping_sub(own)) as u32 >> 0x1F;
        }
    }
    1
}

/// Counts down the `+0xDD4` hold while the `+0xDD6` latch is set.
///
/// # Original
/// - Ghidra: `FUN_80a85c30` at `0x80A85C30` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85c30_FUN_80a85c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Side effects
/// Decrements `+0xDD4` when it is non-zero; when it reaches zero it clears the
/// `+0xDD6` latch.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the three guards and the two stores are literal.
pub unsafe fn fn_80a85c30(actor: usize) {
    if platform::read_u16(actor + 0xDD6) == 0 {
        return;
    }
    let count = platform::read_u16(actor + 0xDD4);
    if count != 0 {
        platform::write_u16(actor + 0xDD4, count - 1);
    }
    if platform::read_u16(actor + 0xDD4) != 0 {
        return;
    }
    platform::write_u16(actor + 0xDD6, 0);
}

/// Turns a zero random stamp into `1` and returns the value minus one.
///
/// # Original
/// - Ghidra: `FUN_80a86510` at `0x80A86510` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86510_FUN_80a86510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x8005FEF0() - 1`, or `0` when the stamp is zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// The stamp helper must be callable.
///
/// # Confidence
/// high - the clamp and the subtraction are the whole body.
pub unsafe fn fn_80a86510() -> i32 {
    let value = call0_ret_u32(W124_FN_8005FEF0) as i32;
    let value = if value == 0 { 1 } else { value };
    value - 1
}

// --- 121b. `0x80A80000` bucket rows ----------------------------------------

/// Re-arms the `+0x17C` gate word and registers the `+0x148` collision area.
///
/// # Original
/// - Ghidra: `FUN_80a85ef0` at `0x80A85EF0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85ef0_FUN_80a85ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x17C` is the flag word and `+0x148` the collision
///   area.
///
/// # Side effects
/// Sets bit `0x8000` of `+0x17C`, then tail-branches to the `main.dol`
/// collision-area register `0x8008C330(this + 0x148)`.
///
/// # Safety
/// The actor and its collision area must be live.
///
/// # Confidence
/// high - the `ori r0,r0,0x8000` store and the tail branch are literal; the REL
/// import table names the callee as `0x8008C330`, the register counterpart of
/// the ledgered `0x8008C380`.
pub unsafe fn fn_80a85ef0(this: usize) {
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_34(crate::game::layouts::DActor::at(this as usize).cc().unk_34() | 0x8000);
    let _ = call1(W139_FN_8008C330, (this + 0x148) as u32);
}

/// Effect-band thunk with a signed player byte (`+0xDFF`).
///
/// # Original
/// - Ghidra: `FUN_80a863d0` at `0x80A863D0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a863d0_FUN_80a863d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xDFF` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8B00` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0xDFF)`, `r5 = 7`, `r6 = 2`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// high - the nine words are decoded from the ELF and the tail branch is
/// confirmed by the REL import addend `0x800D8B00`.
pub unsafe fn fn_80a863d0(this: usize) {
    let player = crate::game::layouts::DaEnItem::at(this as usize).unk_dff() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    let _ = call6(W139_FN_800D8B00, object, player, 7, 2, 0, 0);
}

/// Effect-band thunk with row `0` and no band bits.
///
/// # Original
/// - Ghidra: `FUN_80a86400` at `0x80A86400` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86400_FUN_80a86400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xDFF` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8D30` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0xDFF)` and `r5 = r6 = r7 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// medium - the instruction sequence and the `0x800D8D30` tail target (REL
/// import addend) are exact, but the callee has no `main.dol` export, so its
/// role is inferred from its position after `FUN_800d8c60` and its identical
/// `extsb.` player test.
pub unsafe fn fn_80a86400(this: usize) {
    let player = crate::game::layouts::DaEnItem::at(this as usize).unk_dff() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    // observed: the callee saves only r3..r6, so the r7 fill is documented but
    // not read; it is kept to mirror the shared call shape.
    let _ = call5(W139_FN_800D8D30, object, player, 0, 0, 0);
}

// --- 127b.2 `0x80A85650` one-shot shot resolver ------------------------------

/// Consumes an armed shot request against one player slot.
///
/// The request is armed by `+0xBEC != 0` and a slot other than `-1` at
/// `+0xDFF`. After resolving the player with `0x8005F900`, a dead player
/// disarms the request. State `+0xDCA == 6` always consumes the shot and state
/// `2` consumes it through the player's `+0x3D8` slot; every other state maps
/// its id to the player kind that must match, selects a clip index and either
/// reports a direct hit (`2`) or asks `0x80145AC0` for a generic one (`1`).
///
/// # Original
/// - Ghidra: `FUN_80a85650` at `0x80A85650` (976 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85650_FUN_80a85650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the shooter; `+0xBEC` the request word, `+0xDFF` the `s8` player
///   slot, `+0xDCA` the requesting state id.
///
/// # Returns
/// `1` when the request was consumed, `0` when it was disarmed or ignored.
///
/// # Side effects
/// May clear `+0xBEC` and `+0xDFF`, plays SE `0x116` through `0x80198C30`, and
/// calls `0x800E24B0`/`0x800A7860`/`0x80162510` plus [`fn_80a863d0`],
/// [`fn_80a86400`] and [`fn_80a855a0`].
///
/// # Safety
/// `this`, the player object and the player's vtable must be valid.
///
/// # Confidence
/// high - the guard pair, the six state arms, the `kind`-to-clip table and both
/// hit values are literal; only the `0x8005F900` slot argument is inferred from
/// the `extsb` staged in `r3` at `0x80A85680`.
pub unsafe fn fn_80a85650(this: usize) -> u32 {
    if crate::game::layouts::DaEnItem::at(this as usize).unk_bec() == 0 {
        return 0;
    }
    let slot = crate::game::layouts::DaEnItem::at(this as usize).unk_dff() as i8;
    if slot == -1 {
        return 0;
    }

    let player = call1(W145_FN_8005F900, slot as u32) as usize;
    if call1(W145_FN_8004DD00, player as u32) != 0 {
        crate::game::layouts::DaEnItem::at(this as usize).set_unk_bec(0);
        crate::game::layouts::DaEnItem::at(this as usize).set_unk_dff(0xFF);
        return 0;
    }

    let state = crate::game::layouts::DaEnItem::at(this as usize).unk_dca();
    if state == 6 {
        fn_80a863d0(this);
        w141_vcall0(player as u32, 0x418);
        call4(
            W145_FN_800E24B0,
            platform::read_u32(DAT_8042A050),
            8,
            slot as u32,
            1,
        );
        fn_80a855a0(this);
        call1(FN_80162510, this as u32);
        return 1;
    }

    if w141_vcall0(player as u32, 0xE0) != 0 {
        crate::game::layouts::DaEnItem::at(this as usize).set_unk_bec(0);
        crate::game::layouts::DaEnItem::at(this as usize).set_unk_dff(0xFF);
        return 0;
    }

    if state == 2 {
        fn_80a863d0(this);
        let target = call1(W145_FN_8005FB90, slot as u32) as usize;
        if target != 0 {
            let vtable = platform::read_u32(target + 0x60) as usize;
            let slot_fn = platform::read_u32(vtable + 0x3D8) as usize;
            call3(slot_fn, target as u32, 0, 0x294);
        }
        call4(
            W145_FN_800E24B0,
            platform::read_u32(DAT_8042A050),
            4,
            slot as u32,
            1,
        );
        call2(
            W145_FN_800A7860,
            platform::read_u32(DAT_80429F10),
            slot as u32,
        );
        fn_80a855a0(this);
        call1(FN_80162510, this as u32);
        return 1;
    }

    // observed: `lwz` of the word at `player+0x14E0`, then `extsb` of its low
    // byte; that byte is the player kind.
    let kind = (platform::read_u32(player + 0x14E0) as u8 as i8) as i32;
    let mut index: u32 = 6;
    let mut hit: u32 = 0;

    if state == 0xB {
        if kind == 4 {
            index = 2;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 4) != 0 {
            hit = 1;
        }
    } else if state == 0xE {
        if kind == 5 {
            index = 3;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 5) != 0 {
            hit = 1;
        }
    } else if state == 1 {
        if kind == 2 {
            index = 1;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 2) != 0 {
            hit = 1;
        }
    } else if state == 4 {
        if kind == 6 {
            index = 5;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 6) != 0 {
            hit = 1;
        }
    } else if state == 0 {
        if kind == 1 || kind == 2 || ((kind as u32).wrapping_sub(4) & 0xFF) < 3 {
            index = 0;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 1) != 0 {
            hit = 1;
        }
    } else if state == 0xD {
        if kind == 3 {
            index = 4;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 3) != 0 {
            hit = 1;
        }
    }

    if hit == 0 {
        return 0;
    }

    if hit == 2 && index != 6 {
        fn_80a863d0(this);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            0x8019_8C30,
            platform::read_u32(DAT_80429D60),
            0x116,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    if hit == 1 {
        fn_80a86400(this);
        call2(
            W145_FN_800A7860,
            platform::read_u32(DAT_80429F10),
            slot as u32,
        );
    }

    call4(
        W145_FN_800E24B0,
        platform::read_u32(DAT_8042A050),
        4,
        slot as u32,
        1,
    );
    fn_80a855a0(this);
    call1(FN_80162510, this as u32);
    1
}

// --- 128c.3 `0x80A87030` item-actor swim bob --------------------------------

/// Bobs the floating item actor on the water surface with the one `qr3` read.
///
/// With the `+0xDD6` latch set the whole swim/ground section is skipped. On the
/// surface (`+0xDA0` non-zero) the body compares `water_level - 8.0` against
/// `+0xB0`, adds the global drift to x and writes
/// `level - 8.0 - 4.0 + 4.0 * sin16((f32)(u16)+0xDF0 / 256)`, advancing the
/// angle by `0x400` (1/16 turn). On the ground it consumes the `0x80096E60`
/// flags: bit 0 arms `+0xDF3`, zeroes the fall speeds and, when the previous
/// frame was airborne, runs the smoke and burst stages; bit 1 sets the sink
/// speed `-1.0`. The collected-actor probe `0x80065110` retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a87030` at `0x80A87030` (732 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87030_FUN_80a87030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the item actor; `+0xAC`/`+0xB0`/`+0xB4` position, `+0xE8`/`+0xEC`
///   fall speeds, `+0xD94`/`+0xD9C`/`+0xDA0`/`+0xDA4` state words, `+0xD6C` the
///   burst timer, `+0xDCA` the state id, `+0xDCC` the splash timer, `+0xDD6` the
///   hold latch, `+0xDF0` the bob angle, `+0xDF3`/`+0xDF4` the ground latches and
///   `+0xE04` the input latch.
///
/// # Side effects
/// Writes the position and up to eight state words, may play the burst/splash
/// stages and may switch to `0x80B737B8` through the `+0xD4` slot.
///
/// # Safety
/// The actor, its class vtable and the two `main.dol` manager objects must be
/// live.
///
/// # Confidence
/// high - the single `qr3` site is the `(f32)(u16)` widen pinned by
/// `docs/REL_ELF_MAPPING.md`; every other branch, step and constant is literal.
/// The export's `+0xE04 != 0 || +0xDF4 == 0` test is kept (the specification's
/// "and" reading is wrong; `0x80A873C0` carries the identical branch).
pub unsafe fn fn_80a87030(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    fn_80a85c30(this);
    fn_80a85f10(this);

    let zero = read_f32(crate::platform::rel(W146_F32_80B2E4B4));
    let mut armed = false;

    if crate::game::layouts::DaEnItem::at(this as usize).unk_dd6() == 0 {
        if crate::game::layouts::DaEnItem::at(this as usize).unk_da0() != 0 {
            let level = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FEC4)
                - read_f32(crate::platform::rel(W146_F32_80B2E58C));
            if level >= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
                crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x()
                        + read_f32(platform::read_u32(DAT_8042A100) as usize + 0x8C0));
                // observed: the `qr3` load at `0x80A870F8` is one unsigned
                // halfword (`GQR3 = 0x00050005`, `W = 1`, `I = 3`), so
                // `psq_l f1,0(r4),1,qr3` is `f1 = (f32)*(u16 *)r4`.
                let angle = crate::game::layouts::DaEnItem::at(this as usize).unk_df0();
                let phase = angle as f32 * read_f32(crate::platform::rel(W146_F32_80B2E6A4));
                let amplitude = read_f32(crate::platform::rel(W146_F32_80B2E5C0));
                crate::game::layouts::DBaseActor::at(this as usize).pos().set_y((level - amplitude) + amplitude * w141_sin16(phase));
                crate::game::layouts::DaEnItem::at(this as usize).set_unk_df0(angle.wrapping_add(0x400));
            }
        } else {
            let flags = call1(FN_80096E60, this as u32);
            fn_80a86160(this);
            if flags & 1 != 0 {
                armed = true;
                crate::game::layouts::DaEnItem::at(this as usize).set_unk_df3(1);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
                if crate::game::layouts::DaEnItem::at(this as usize).unk_e04() != 0
                    || crate::game::layouts::DaEnItem::at(this as usize).unk_df4() == 0
                {
                    fn_80a86070(this);
                    fn_80a865e0(this);
                }
            }
            crate::game::layouts::DaEnItem::at(this as usize).set_unk_e04(0);
            if flags & 2 != 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W146_F32_80B2E5E8)));
            }
            if (crate::game::layouts::DaEnItem::at(this as usize).unk_dca() as i16) == 14 && armed {
                if crate::game::layouts::DaEnItem::at(this as usize).unk_d6c() != 0 {
                    crate::game::layouts::DaEnItem::at(this as usize).set_unk_d6c(crate::game::layouts::DaEnItem::at(this as usize).unk_d6c() - 1);
                }
                if crate::game::layouts::DaEnItem::at(this as usize).unk_d6c() == 0 {
                    switch_state(this, crate::platform::rel(W146_STATE_80B737B8));
                }
            }
            fn_80a86470(this);
            if crate::game::layouts::DaEnItem::at(this as usize).unk_df3() == 0 && crate::game::layouts::DaEnItem::at(this as usize).unk_da4() == 2 {
                fn_80a85cd0(this);
            }
        }

        if call1(FN_80065110, this as u32) != 0 {
            fn_80a85a20(this);
            return;
        }
    }

    if crate::game::layouts::DaEnItem::at(this as usize).unk_da0() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(fn_80a85d20(this));
    }

    if crate::game::layouts::DaEnItem::at(this as usize).unk_d94() == 3 {
        if crate::game::layouts::DaEnItem::at(this as usize).unk_d9c() == 0 {
            if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= zero {
                fn_80a85ef0(this);
                crate::game::layouts::DaEnItem::at(this as usize).set_unk_d94(1);
            }
        } else {
            if crate::game::layouts::DaEnItem::at(this as usize).unk_dcc() != 0 {
                crate::game::layouts::DaEnItem::at(this as usize).set_unk_dcc(crate::game::layouts::DaEnItem::at(this as usize).unk_dcc().wrapping_sub(1));
            }
            if crate::game::layouts::DaEnItem::at(this as usize).unk_dcc() == 1 {
                fn_80a85ef0(this);
                crate::game::layouts::DaEnItem::at(this as usize).set_unk_d94(1);
            }
        }
    }

    fn_80a85590(this);
    fn_80a85520(this);
    if fn_80a85650(this) == 0 {
        fn_80a85ad0(this);
    }
    crate::game::layouts::DaEnItem::at(this as usize).set_unk_df4(armed as u8);
}

// --- 131b.12 `0x80A88BC0` 10-segment spiral position solver (`qr3`) ---------

/// Decays the scroll, advances the phase and solves the ten spiral positions.
///
/// `+0xD60` loses `0.25` per frame down to a `0.0` floor and is added to the
/// phase `+0xD5C`. Each of the ten `u16` angles at `+0xDDC + i*2` (two `qr3`
/// loads of the same halfword) is scaled by `1/256` and used as the radian
/// argument of the cosine/sine pair; the solved point is
/// `(this + phase*cos, this.y + phase*sin + 16.0, this.z + 20.0)` written to
/// `+0xC24 + i*0xC`, which is exactly the array [`fn_80a84a00`] renders. When
/// the scroll has stopped the `+0xDDA` countdown is decremented and the actor is
/// disposed at zero.
///
/// # Original
/// - Ghidra: `FUN_80a88bc0` at `0x80A88BC0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88bc0_FUN_80a88bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spiral actor; `+0xAC..+0xB4` origin, `+0xD5C` phase, `+0xD60`
///   scroll, `+0xDDA` countdown, `+0xDDC` the ten `u16` angles, `+0xC24` the
///   solved positions.
///
/// # Side effects
/// Writes the scroll, the phase and ten position triples; may dispose the actor.
///
/// # Safety
/// `this` must be the allocated actor; the angle and position arrays must hold
/// ten entries.
///
/// # Confidence
/// high - both `psq_l ...,1,qr3` sites are the unsigned-halfword widen pinned by
/// `GQR3 = 0x00050005`, the `1/256`, `16.0` and `20.0` constants are literal,
/// and the `y` term adds `16.0` after the single-precision narrowing exactly as
/// the export shows.
pub unsafe fn fn_80a88bc0(this: usize) {
    let zero = read_f32(crate::platform::rel(0x80B2_E4B4));
    let scroll = crate::game::layouts::DaEnItem::at(this as usize).unk_d60() - read_f32(crate::platform::rel(0x80B2_E5DC));
    crate::game::layouts::DaEnItem::at(this as usize).set_unk_d60(scroll);
    if scroll < zero {
        crate::game::layouts::DaEnItem::at(this as usize).set_unk_d60(zero);
    }
    crate::game::layouts::DaEnItem::at(this as usize).set_unk_d5c(crate::game::layouts::DaEnItem::at(this as usize).unk_d5c() + crate::game::layouts::DaEnItem::at(this as usize).unk_d60());

    let unit = read_f32(crate::platform::rel(0x80B2_E6A4));
    let y_offset = read_f32(crate::platform::rel(0x80B2_E5AC));
    let z_offset = read_f32(crate::platform::rel(0x80B2_E6F0));
    let origin_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let origin_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let origin_z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();

    for i in 0..10usize {
        // observed: the same halfword is staged twice (once per trig call).
        let angle = w142_qr3_u16(this + 0xDDC + i * 2) as f64;
        let radians = (unit as f64 * angle) as f32;
        let cosine = w147_cos16(radians);
        let sine = w147_sin16(radians);
        let phase = crate::game::layouts::DaEnItem::at(this as usize).unk_d5c();

        write_f32(
            this + 0xC24 + i * 0xC,
            origin_x + (phase as f64 * cosine as f64) as f32,
        );
        let inner = origin_y + (phase as f64 * sine as f64) as f32;
        write_f32(
            this + 0xC28 + i * 0xC,
            (y_offset as f64 + inner as f64) as f32,
        );
        write_f32(
            this + 0xC2C + i * 0xC,
            (z_offset as f64 + origin_z as f64) as f32,
        );
    }

    if crate::game::layouts::DaEnItem::at(this as usize).unk_d60() == zero {
        let countdown = crate::game::layouts::DaEnItem::at(this as usize).unk_dda();
        if countdown != 0 {
            crate::game::layouts::DaEnItem::at(this as usize).set_unk_dda(countdown - 1);
        }
        if crate::game::layouts::DaEnItem::at(this as usize).unk_dda() == 0 {
            call1(0x8016_2510, this as u32);
        }
    }
}
