//! `daEnBarrel_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Ride-down step: snaps the actor to the ride height or falls to it.
///
/// When no rider is live the height word `+0xB0` is copied straight from the
/// ride height `+0x550`. Otherwise a `0x80078410` effect is spawned at the
/// actor's height and the state switches to `0x80B6EA98`.
///
/// # Original
/// - Ghidra: `FUN_80a08ff0` at `0x80A08FF0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08ff0_FUN_80a08ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0xAC`/`+0xB0` are its position, `+0x550` the
///   target ride height.
///
/// # Side effects
/// May write `+0xB0`, spawn a stage effect and switch the state.
///
/// # Safety
/// `actor` must be a live actor with the rider list at `+0x588`.
///
/// # Confidence
/// high - both branches and the switch are literal.
pub unsafe fn fn_80a08ff0(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x550)));
    } else {
        call4_f64x2(
            EN112_FN_80078410,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x() as f64,
            read_f32(actor + 0x550) as f64,
            platform::read_u32(EN112_DAT_80429DD0),
            0x16,
        );
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA98));
    }
}

/// Entry step that arms the walk timer before handing over to a ride state.
///
/// With no live rider the `+0x560` timer is set to `0x14` and the state goes to
/// `0x80B6EA18`. With a rider, the state also goes to `0x80B6EA18` unless the
/// rider's `+0x567` type is `3`, in which case the probe is repeated and the
/// state only changes when the repeat also fails.
///
/// # Original
/// - Ghidra: `FUN_80a090a0` at `0x80A090A0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a090a0_FUN_80a090a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x560` is a frame timer, `+0x567` the rider type.
///
/// # Side effects
/// Writes `+0x560` and may switch the state.
///
/// # Safety
/// `actor` must be a live actor with a valid rider list.
///
/// # Confidence
/// medium - the flow is literal, the timer's unit and the type byte's meaning
/// are inferred from the neighbouring steps.
pub unsafe fn fn_80a090a0(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
        platform::write_u16(actor + 0x560, 0x14);
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA18));
    } else if platform::read_u8(actor + 0x567) == 3 {
        if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
            switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA18));
        }
    } else {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA18));
    }
}

/// Fall step: applies gravity until the actor reaches the ride height.
///
/// # Original
/// - Ghidra: `FUN_80a091b0` at `0x80A091B0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a091b0_FUN_80a091b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0xEC` is the vertical offset, `+0x550` the ride
///   height, `+0x558` the per-frame gravity step.
///
/// # Side effects
/// With no live rider: sets one of the two `0x14` timers and switches to
/// `0x80B6EAD8`. With a rider: subtracts the gravity step from `+0xEC` and, once
/// the actor is below `+0x550 - 0x80B2AB5C`, either switches to `0x80B6EAD8`
/// (type `3`) or snaps the height, writes `0x80B2AB4C` into `+0xEC` and switches
/// to `0x80B6EB18`.
///
/// # Safety
/// `actor` must be a live actor with a valid rider list.
///
/// # Confidence
/// medium - the arithmetic is literal; the timer and type roles are inferred.
pub unsafe fn fn_80a091b0(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
        if platform::read_u8(actor + 0x567) == 3 {
            platform::write_u16(actor + 0x560, 0x14);
        } else {
            platform::write_u16(actor + 0x55E, 0x14);
        }
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EAD8));
    } else {
        let floor = read_f32(actor + 0x550) - read_f32(crate::platform::rel(EN112_DAT_80B2AB5C));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(actor + 0x558));
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < floor {
            if platform::read_u8(actor + 0x567) == 3 {
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EAD8));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(floor);
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(EN112_DAT_80B2AB4C)));
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EB18));
            }
        }
    }
}

/// Rise step: pulls the actor up to the ride height and reports arrival.
///
/// # Original
/// - Ghidra: `FUN_80a09310` at `0x80A09310` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a09310_FUN_80a09310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0xEC` offset, `+0x550` ride height, `+0x558` the
///   per-frame rise step, `+0x567` the rider type.
///
/// # Side effects
/// Adds the rise step to `+0xEC`; when the actor passes the ride height it
/// snaps `+0xB0`, arms a `0x14` timer and switches state. A type of `0`..`2`
/// with a live rider switches to `0x80B6EA98` instead.
///
/// # Safety
/// `actor` must be a live actor with a valid rider list.
///
/// # Confidence
/// medium - the three branch tails are literal, the state roles are inferred.
pub unsafe fn fn_80a09310(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(actor + 0x558));
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() > read_f32(actor + 0x550) {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(actor + 0x550));
            if platform::read_u8(actor + 0x567) == 3 {
                platform::write_u16(actor + 0x560, 0x14);
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA58));
            } else {
                platform::write_u16(actor + 0x55E, 0x14);
                switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA18));
            }
        }
    } else if platform::read_u8(actor + 0x567) == 3 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + read_f32(actor + 0x558));
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() > read_f32(actor + 0x550) {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(actor + 0x550));
            switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA58));
        }
    } else {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA98));
    }
}

/// Deceleration step with the rider-impact branch.
///
/// While the vertical offset `+0xEC` is above `0x80B2AB98`, the step subtracts
/// `+0x554` from it. When the actor is at least `0x80B2AB9C` above the ride
/// height, or the `+0x56C` flag is already set, the step checks the remaining
/// offset against `0x80B2AB4C` and either clears the `0x40` bit of `+0x5B4` or
/// sets it, plays an effect on the rider and switches to `0x80B6EB58`.
/// Otherwise it arms `+0x56C` and multiplies `+0xEC` by `0x80B2AB94`.
///
/// # Original
/// - Ghidra: `FUN_80a09460` at `0x80A09460` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a09460_FUN_80a09460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x38D` is the signed player index, `+0x5B4` a
///   flag word whose bit `0x40` marks the impact.
///
/// # Side effects
/// Writes `+0xEC`, `+0x5B4`, `+0x56C`; may spawn the rider effect through the
/// rider's `vtable +0x3FC` and switch state.
///
/// # Safety
/// `actor + 0x38D` must index a live player object.
///
/// # Confidence
/// medium - the arithmetic and the flag writes are literal; the three constants
/// keep their export names because no text identifies them.
pub unsafe fn fn_80a09460(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) == 0 {
        platform::write_u16(actor + 0x55E, 0x14);
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EB98));
        return;
    }
    if read_f32(crate::platform::rel(EN112_DAT_80B2AB98)) <= read_f32(actor + 0xEC) {
        platform::write_f32(
            actor + 0xEC,
            read_f32(actor + 0xEC) - read_f32(actor + 0x554),
        );
    }
    let within_band = read_f32(actor + 0xB0) <= read_f32(actor + 0x550) - read_f32(crate::platform::rel(EN112_DAT_80B2AB9C));
    if !within_band && platform::read_i32(actor + 0x56C) == 0 {
        platform::write_u32(actor + 0x56C, 1);
        platform::write_f32(
            actor + 0xEC,
            read_f32(actor + 0xEC) * read_f32(crate::platform::rel(EN112_DAT_80B2AB94)),
        );
        return;
    }
    if read_f32(actor + 0xEC) < read_f32(crate::platform::rel(EN112_DAT_80B2AB4C)) {
        if read_f32(actor + 0xB0) >= read_f32(actor + 0x550) - read_f32(crate::platform::rel(EN112_DAT_80B2ABA0)) {
            let flags = platform::read_u32(actor + 0x5B4) & !0x40;
            platform::write_u32(actor + 0x5B4, flags);
        } else {
            let flags = platform::read_u32(actor + 0x5B4) | 0x40;
            platform::write_u32(actor + 0x5B4, flags);
            let player = call1(
                FN_8005F900,
                platform::read_u8(actor + 0x38D) as i8 as u32,
            ) as usize;
            let vtable = platform::read_u32(player + 0x60) as usize;
            call6_f64x2(
                platform::read_u32(vtable + 0x3FC) as usize,
                read_f32(crate::platform::rel(EN112_DAT_80B2AB48)) as f64,
                read_f32(player + 0x10C) as f64,
                player as u32,
                1,
                0,
                0,
            );
            switch_state(actor, crate::platform::rel(EN112_STATE_80B6EB58));
        }
    }
}

/// Bounce step: damps the offset and picks the next ride state.
///
/// # Original
/// - Ghidra: `FUN_80a09650` at `0x80A09650` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a09650_FUN_80a09650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x5B4` flag word, `+0x554` a damping step.
///
/// # Side effects
/// With no rider (or type `3`): subtracts `+0x554` while `+0xEC` is below
/// `0x80B2ABB0` and switches to `0x80B6EC18` once the actor has passed the ride
/// height. Otherwise: clears the `0x40` flag, switches to `0x80B6EBD8` when the
/// actor is still above `+0x550 - 0x80B2AB50`, or scales `+0xEC`, switches to
/// `0x80B6EB18` and rewrites `+0x554` with `0x80B2ABAC`.
///
/// # Safety
/// `actor` must be a live actor with a valid rider list.
///
/// # Confidence
/// medium - the flow is literal, the state roles are inferred.
pub unsafe fn fn_80a09650(actor: usize) {
    let has_rider = platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) != 0;
    if !has_rider || platform::read_u8(actor + 0x567) == 3 {
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(EN112_DAT_80B2ABB0)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(actor + 0x554));
        }
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() > read_f32(actor + 0x550) {
            switch_state(actor, crate::platform::rel(EN112_STATE_80B6EC18));
        }
        return;
    }
    let floor = read_f32(actor + 0x550) - read_f32(crate::platform::rel(EN112_DAT_80B2AB50));
    platform::write_u32(actor + 0x5B4, platform::read_u32(actor + 0x5B4) & !0x40);
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < floor {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EBD8));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(EN112_DAT_80B2ABA8)));
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EB18));
        // observed: `lfs r0,0x64(r31)` (0x80B2ABAC) / `stfs`: the float at the address.
        platform::write_u32(actor + 0x554, platform::read_u32(crate::platform::rel(EN112_DAT_80B2ABAC) as usize));
    }
}

/// Landing step: halves the remaining offset as the actor settles.
///
/// The `+0x566` byte counts how many riders are still aboard; it is used as a
/// height tolerance and is shifted right by two once the actor is that far
/// below the ride height. The export converts it with the standard
/// `CONCAT44(0x43300000, byte)` sequence, i.e. a plain unsigned byte value.
///
/// # Original
/// - Ghidra: `FUN_80a09880` at `0x80A09880` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a09880_FUN_80a09880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x554` deceleration, `+0x566` rider count.
///
/// # Side effects
/// Writes `+0xEC`, `+0x554`, `+0x566`, `+0xB0` and may switch state.
///
/// # Safety
/// `actor` must be a live actor with a valid rider list.
///
/// # Confidence
/// medium - the arithmetic is literal; the `+0x566` role is inferred from its
/// use as a distance.
pub unsafe fn fn_80a09880(actor: usize) {
    let has_rider = platform::in_frame(crate::platform::rel(0x80A0_8DC0u32), || fn_80a08dc0(actor)) != 0;
    if !has_rider || platform::read_u8(actor + 0x567) == 3 {
        let reduced = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() - read_f32(actor + 0x554);
        let slow = read_f32(actor + 0x554) <= read_f32(crate::platform::rel(EN112_DAT_80B2AB4C));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(reduced);
        if slow {
            if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() > read_f32(actor + 0x550) {
                let scaled = reduced * read_f32(crate::platform::rel(EN112_DAT_80B2ABA8));
                // observed: `lfs`/`stfs`: the float at the address.
                platform::write_u32(actor + 0x554, platform::read_u32(crate::platform::rel(EN112_DAT_80B2ABC4) as usize));
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(scaled);
                if platform::read_u8(actor + 0x566) == 0 {
                    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(actor + 0x550));
                    switch_state(actor, crate::platform::rel(EN112_STATE_80B6EA18));
                }
            }
        } else if crate::game::layouts::DBaseActor::at(actor as usize).pos().y()
            < read_f32(actor + 0x550) - platform::read_u8(actor + 0x566) as f32
        {
            let scaled = reduced * read_f32(crate::platform::rel(EN112_DAT_80B2AB94));
            // observed: `lfs`/`stfs`: the float at the address.
            platform::write_u32(actor + 0x554, platform::read_u32(crate::platform::rel(EN112_DAT_80B2ABA4) as usize));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(scaled);
            platform::write_u8(
                actor + 0x566,
                platform::read_u8(actor + 0x566) >> 2,
            );
        }
    } else {
        switch_state(actor, crate::platform::rel(EN112_STATE_80B6EB18));
    }
}


/// Allocates and initialises the `0x5D8`-byte `lift_taru` actor.
///
/// The class vtable written at `+0x60` is `0x80B34320`. The shell creates the
/// `+0x524` transform object, leaves the `+0x540` model handle null, and
/// initialises the `+0x544` holder through `0x8016A2F0` and the `+0x578`
/// sub-object through `0x800DB130`.
///
/// # Original
/// - Ghidra: `FUN_80a08460` at `0x80A08460` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08460_FUN_80a08460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5D8` bytes and writes the vtable and the four holder offsets.
///
/// # Safety
/// The allocator, the base constructor and both holder initialisers must be
/// callable.
///
/// # Confidence
/// high - allocation size, vtable and every store are literal.
pub unsafe fn fn_80a08460() -> usize {
    let object = call1(EN83_FN_801628C0, 0x5D8) as usize;
    if object != 0 {
        call1(EN83_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN83_VT_80B34320));
        call1(EN83_FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(EN83_FN_8016A2F0, (object + 0x544) as u32);
        call1(EN83_FN_800DB130, (object + 0x578) as u32);
    }
    object
}

/// Tears down a `lift_taru` actor through the `+0x578` holder and returns it.
///
/// The teardown target is `0x800DAE00`, not the `0x8015F800` used by the plain
/// family, so this variant owns the `0x578` sub-object that the sibling
/// freeing helpers do not. The heap release `0x802B9280` still runs for a
/// positive `mode`.
///
/// # Original
/// - Ghidra: `FUN_80a084d0` at `0x80A084D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a084d0_FUN_80a084d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive the object is also returned to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x800DAE00(this, 0)`, then `0x802B9280(this)` when `mode > 0`.
///
/// # Safety
/// `this` must be a live object or null and must own the `+0x578` holder.
///
/// # Confidence
/// high - guard, both calls and the returned pointer are literal.
pub unsafe fn fn_80a084d0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN83_FN_800DAE00, this as u32, 0);
        if mode > 0 {
            call1(EN83_FN_802B9280, this as u32);
        }
    }
    this
}

/// Binds `g3d/lift_taru.brres` to a `lift_taru` actor and commits its model
/// and animation holders.
///
/// Steps, in export order:
///
/// 1. configure the `+0x524` transform with mask `0xFFFFFFFF`, the parameter
///    word at `0x80377C48` and a `0x20`-byte zone;
/// 2. load the resource through `0x800DF180(<res-manager word> + 4,
///    "lift_taru", "g3d/lift_taru.brres")` and store the result at `+0x540`;
/// 3. gather the `lift_taru` node into a four-word local and commit the
///    `+0x544` holder with `0x8016A3A0(holder, &local, &transform, 0x20, 1,
///    0)`;
/// 4. finalise the holder with `0x80064BF0` and release the transform with
///    `0x800690E0`.
///
/// The two strings are read from the export's own symbol names
/// (`s_lift_taru_80b34310`, `s_g3d_lift_taru_brres_80b342fc`), so the identity
/// is evidence, not inference. Only `local[0]` is written by the body; the
/// other three words are whatever the stack held.
///
/// # Original
/// - Ghidra: `FUN_80a086d0` at `0x80A086D0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a086d0_FUN_80a086d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - `lift_taru` instance whose `+0x524` transform is already
///   initialised.
///
/// # Side effects
/// Writes `+0x540` and the `+0x544` holder; allocates the model resource.
///
/// # Safety
/// `actor` must be a live `lift_taru` actor and the resource manager word at
/// `0x8042A038` must be valid.
///
/// # Confidence
/// high - every call, argument and offset is literal, and the two strings come
/// from named export symbols.
pub unsafe fn fn_80a086d0(actor: usize) {
    call5(
        EN83_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN83_DAT_80377C48),
        0,
        0x20,
    );

    // observed: the loader receives the resource-manager word first, then the
    // model name and the resource path, in that order.
    let model = call3(
        EN83_FN_800DF180,
        platform::read_u32(EN83_DAT_8042A038) + 4,
        crate::platform::rel(EN83_NAME_80B34310) as u32,
        crate::platform::rel(EN83_PATH_80B342FC) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    // observed: only element 0 is written; the rest of the four-word local is
    // passed as-is.
    let mut node = crate::platform::GuestLocal::new( [0u32; 4]);
    node[0] = call2(EN83_FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(EN83_NAME_80B34310) as u32);
    call6(
        EN83_FN_8016A3A0,
        (actor + 0x544) as u32,
        node.as_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(EN83_FN_80064BF0, (actor + 0x544) as u32);
    call1(EN83_FN_800690E0, (actor + 0x524) as u32);
}

/// Frees one object and returns it: `0x8015F800(object, 0)`, then the heap
/// release for a positive mode.
///
/// The same helper opens every family of this REL; this copy belongs to the
/// `basabasa` actor.
///
/// # Original
/// - Ghidra: `FUN_80a0a240` at `0x80A0A240` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a240_FUN_80a0a240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for a positive `mode`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal.
pub unsafe fn fn_80a0a240(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(W98_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(W98_FN_802B9280, this as u32);
        }
    }
    this
}

/// First 48-byte deleting-destructor forwarder of the `basabasa` actor.
///
/// # Original
/// - Ghidra: `FUN_80a0a360` at `0x80A0A360` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a360_FUN_80a0a360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - the argument shuffle is literal and `interface_call` models the
/// hidden `r12` this-adjust pointer.
pub unsafe fn fn_80a0a360(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of [`fn_80a0a360`].
///
/// # Original
/// - Ghidra: `FUN_80a0a390` at `0x80A0A390` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0a390_FUN_80a0a390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80a0a360`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn fn_80a0a390(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Releases the `+0x578` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a08cb0` at `0x80A08CB0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08cb0_FUN_80a08cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x578` is one of its sub-objects.
///
/// # Returns
/// `1`, the export's unconditional success value.
///
/// # Side effects
/// Runs the sub-object release `0x800DAED0(actor + 0x578)`.
///
/// # Safety
/// `actor + 0x578` must be a live sub-object.
///
/// # Confidence
/// high - one call and one constant.
pub unsafe fn fn_80a08cb0(actor: usize) -> u32 {
    call1(EN112_FN_800DAED0, (actor + 0x578) as u32);
    1
}

/// Adopts the player slot of the first live rider in the `+0x588` list.
///
/// A rider is live while its `+0x38C` byte is `1`. For the first such rider the
/// step copies the low byte of the rider's `+0x1090` word into `+0x567` and the
/// byte returned by the rider's `vtable +0x6C` getter into `+0x38D` (the
/// actor's signed player index).
///
/// # Original
/// - Ghidra: `FUN_80a08dc0` at `0x80A08DC0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08dc0_FUN_80a08dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x588` is the head of the rider list.
///
/// # Returns
/// `1` when a live rider was found, `0` otherwise.
///
/// # Side effects
/// Writes `+0x567` and `+0x38D`; calls the rider getter.
///
/// # Safety
/// Every list node must belong to this actor and its payload must be live.
///
/// # Confidence
/// medium - the two field roles are inferred from the three steps that read
/// them, and no name in the export identifies the list.
pub unsafe fn fn_80a08dc0(actor: usize) -> u32 {
    let mut node = platform::read_u32(actor + 0x588) as usize;
    while node != 0 {
        let rider = platform::read_u32(node + 0x04) as usize;
        if platform::read_u8(rider + 0x38C) == 1 {
            platform::write_u8(
                actor + 0x567,
                platform::read_u32(rider + 0x1090) as u8,
            );
            let vtable = platform::read_u32(rider + 0x60) as usize;
            let get_player = platform::read_u32(vtable + 0x6C) as usize;
            let player = platform::read_u8(call1(get_player, rider as u32) as usize);
            platform::write_u8(actor + 0x38D, player);
            return 1;
        }
        node = platform::read_u32(node + 0x0C) as usize;
    }
    0
}

/// Builds the four-bit mask of player slots occupied by live riders.
///
/// # Original
/// - Ghidra: `FUN_80a08e40` at `0x80A08E40` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a08e40_FUN_80a08e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - rider actor; `+0x588` is the rider list, `+0x568` the mask.
///
/// # Side effects
/// Clears `+0x568`, then sets bit `n` for every live rider whose getter returns
/// `n < 4`.
///
/// # Safety
/// Every list node and rider must be live for the duration of the walk.
///
/// # Confidence
/// high - the shift, the range test and the store are literal.
pub unsafe fn fn_80a08e40(actor: usize) {
    platform::write_u32(actor + 0x568, 0);
    let mut node = platform::read_u32(actor + 0x588) as usize;
    while node != 0 {
        let rider = platform::read_u32(node + 0x04) as usize;
        if platform::read_u8(rider + 0x38C) == 1 {
            let vtable = platform::read_u32(rider + 0x60) as usize;
            let get_player = platform::read_u32(vtable + 0x6C) as usize;
            let player = platform::read_u8(call1(get_player, rider as u32) as usize);
            if (player as u32) < 4 {
                let mask = platform::read_u32(actor + 0x568) | (1u32 << player);
                platform::write_u32(actor + 0x568, mask);
            }
        }
        node = platform::read_u32(node + 0x0C) as usize;
    }
}
