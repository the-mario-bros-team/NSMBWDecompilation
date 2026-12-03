//! `daEnKanonHead_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKanon_c` attach entry: snap the head onto the current player.
///
/// The player is fetched with `0x80162590`; when it exists the actor takes its
/// position `+0x75C..+0x764`, with X offset by the per-side word of
/// `0x80B2F478` and Y lowered by `0x80B2F424`. The side speed comes from
/// `0x80B2F480`, or from `0x80B2F488` when `+0x5D0` is set, and the five motion
/// words are then reset to `0x80B2F438`/`0x80B2F430`/`0x80B2F490`. Finally the
/// source pitch `+0x102` is copied, `+0x5D4` is cleared, `+0x114` takes
/// `0x80B2F494` and `+0x5DC` is primed with `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa28c0` at `0x80AA28C0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa28c0_FUN_80aa28c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4`, `+0xE8..+0xFC`, `+0x102`, `+0x114`, `+0x5D4` and
/// `+0x5DC`.
///
/// # Safety
/// The player object and the two constant tables must be readable.
///
/// # Confidence
/// high - every source field, table index and store is explicit.
pub unsafe fn fn_80aa28c0(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target == 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let offset_x = read_f32(crate::platform::rel(0x80B2_F478) + side * 4);
    let speed = if platform::read_i32(actor + 0x5D0) != 0 {
        platform::read_u32(crate::platform::rel(0x80B2_F488) + side * 4)
    } else {
        platform::read_u32(crate::platform::rel(0x80B2_F480) + side * 4)
    };

    // observed: the export stores the raw target position first and then
    // overwrites X and Y with the offset pair; only the final values are kept.
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(target + 0x75C) + offset_x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(read_f32(target + 0x760) - read_f32(crate::platform::rel(0x80B2_F424)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(target + 0x764)));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F438))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F490))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(target + 0x102)) as i16);
    platform::write_i32(actor + 0x5D4, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F494))));
    platform::write_u16(actor + 0x5DC, 0x400);
}

/// `daEnKanon_c` spin step: advance the frame, spin the head and release it
/// once the player leaves `Wait`.
///
/// The body runs [`fn_80aa26c0`], adds the spin delta `+0x5DC` to the yaw
/// `+0x100`, and then asks the player's owner for its state object. When that
/// object is no longer in `Wait` (`0x80B74788`) the actor switches to the
/// descriptor at `0x80B74908`.
///
/// # Original
/// - Ghidra: `FUN_80aa29b0` at `0x80AA29B0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa29b0_FUN_80aa29b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Runs the frame handler, writes the yaw, may switch state.
///
/// # Safety
/// The player owner at `+0x394` and both vtables must be valid.
///
/// # Confidence
/// high - the spin add, the owner query and the state switch are literal.
pub unsafe fn fn_80aa29b0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80AA_26C0u32), || fn_80aa26c0(actor));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(platform::read_u16(actor + 0x5DC))) as i16);

    let target = call1(FN_80162590, actor as u32) as usize;
    if target == 0 {
        return;
    }

    let owner = call1(
        platform::read_u32(platform::read_u32(target + 0x394) as usize + 0x28) as usize,
        (target + 0x394) as u32,
    ) as usize;
    let waiting = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(0x80B7_4788),
    );

    // observed: `(int)(-x | x) < 0` is the non-zero test on the state probe.
    if waiting != 0 {
        switch_state(actor, crate::platform::rel(0x80B7_4908));
    }
}

/// `daEnKanon_c` bounce step: ring the yaw, play the touch sound and tick the
/// holder.
///
/// When `+0x500` is zero the actor switches to the descriptor at `0x80B74948`
/// and nothing else happens. Otherwise the frame handler runs, the bounce
/// counter `+0x5DE` is incremented as a byte, the yaw `+0x100` receives the
/// two-entry halfword of `0x80B2F3F8`, the touch sound plays, and the `+0x544`
/// holder is ticked through its virtual `+0x1C` in both arms.
///
/// # Original
/// - Ghidra: `FUN_80aa2a80` at `0x80AA2A80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2a80_FUN_80aa2a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x5DE` and `+0x100`, may switch state, ticks the holder.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the gate, the byte counter, the table add and the holder tick are
/// literal.
pub unsafe fn fn_80aa2a80(actor: usize) {
    if platform::read_u16(actor + 0x500) == 0 {
        switch_state(actor, crate::platform::rel(0x80B7_4948));
    } else {
        platform::in_frame(crate::platform::rel(0x80AA_26C0u32), || fn_80aa26c0(actor));

        let count = platform::read_u8(actor + 0x5DE).wrapping_add(1);
        platform::write_u8(actor + 0x5DE, count);
        // observed: `(count >> 1) & 2` indexes the two-entry table by halfword.
        let index = ((count as usize) >> 1) & 2;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16)
                .wrapping_add(platform::read_u16(crate::platform::rel(0x80B2_F3F8) + index))) as i16);

        platform::in_frame(crate::platform::rel(0x80AA_2620u32), || fn_80aa2620(actor));
    }

    let holder_vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
}

/// `daEnKanon_c` homing step: steer the head towards the player.
///
/// The delta from the actor to the player position `+0x75C/+0x760` is
/// normalised with `0x80170A00`, scaled by `0x80B2F438` and added to `+0xAC` and
/// `+0xB0`. When both axis residuals fall below `0x80B2F498` the actor switches
/// to the descriptor at `0x80B74988`. The touch sound then plays and a non-zero
/// yaw is advanced by `0x800`, snapping to zero while it stays within
/// `+/-0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa2b40` at `0x80AA2B40` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2b40_FUN_80aa2b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Moves the actor, may switch state, writes the yaw, plays one sound.
///
/// # Safety
/// The player object and the class vtable must be valid.
///
/// # Confidence
/// high - the normalise/scale/add step, the reach test and the yaw wrap are
/// literal.
pub unsafe fn fn_80aa2b40(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target == 0 {
        return;
    }

    let target_x = read_f32(target + 0x75C);
    let target_y = read_f32(target + 0x760);
    let mut delta = crate::platform::GuestLocal::new( [
        target_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        target_y - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        read_f32(crate::platform::rel(0x80B2_F430)),
    ]);
    call1(0x8017_0A00, delta.as_mut_ptr() as u32);

    let speed = read_f32(crate::platform::rel(0x80B2_F438));
    delta[0] *= speed;
    delta[1] *= speed;
    delta[2] *= speed;

    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + delta[0];
    let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + delta[1];
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);

    let reach = read_f32(crate::platform::rel(0x80B2_F498));
    if (target_x - x).abs() < reach && (target_y - y).abs() < reach {
        switch_state(actor, crate::platform::rel(0x80B7_4988));
    }

    platform::in_frame(crate::platform::rel(0x80AA_2620u32), || fn_80aa2620(actor));

    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) != 0 {
        let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x800);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle) as i16);
        // observed: `(int)signed + 0x400U < 0x800` is the +/-0x400 wrap test.
        if ((angle as i16 as i32).wrapping_add(0x400) as u32) < 0x800 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
        }
    }
}

/// `daEnKanon_c` placement: copy the player position onto the actor.
///
/// # Original
/// - Ghidra: `FUN_80aa2cb0` at `0x80AA2CB0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2cb0_FUN_80aa2cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4` when a player exists.
///
/// # Safety
/// The player object must be readable while it is alive.
///
/// # Confidence
/// high - three copies behind one null guard.
pub unsafe fn fn_80aa2cb0(actor: usize) {
    let target = call0_ret_u32(FN_80162590) as usize;
    if target != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(target + 0x75C)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(target + 0x760)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(target + 0x764)));
    }
}


/// Allocates and constructs one `daEnKanon_c` actor (size `0x5E0`).
///
/// Installs class vtable `0x80B52EF0`, initialises the actor sub-object at
/// `+0x524`, zeroes `+0x540`, constructs the embedded list at `+0x544`, and
/// installs the holder at `+0x584` with vtable `0x80B330E0`.
///
/// # Original
/// - Ghidra: `FUN_80aa1fb0` at `0x80AA1FB0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1fb0_FUN_80aa1fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and vtable are explicit; class identity comes from
/// the adjacent `daEnKanon_c` state table.
pub unsafe fn alloc_kanon_actor() -> usize {
    let base = call1(FN_801628C0, 0x5E0) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_2EF0));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(0x80B3_30E0));
    }
    base
}

/// Builds and commits the `daEnKanon_c` model transform.
///
/// The position comes from `+0xAC..+0xB4` with the `+0xB0` height lowered by
/// one constant, and the three Euler angles from `+0x100..+0x104`. The body
/// writes the position matrix into `+0x7C`, applies yaw, tilts the matrix by
/// `+0x5C8` and by its negation, applies pitch and roll, then commits the
/// matrix and the scale at `+0xDC` to the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80aa21e0` at `0x80AA21E0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa21e0_FUN_80aa21e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor with an initialised `+0x544` holder.
///
/// # Side effects
/// Rebuilds the matrix at `+0x7C` and updates the model transform.
///
/// # Safety
/// The holder, the matrix block and the tilt word at `+0x5C8` must be valid.
///
/// # Confidence
/// medium - the angle order and every matrix call are literal; the first
/// `0x801C0BD0` is printed with one argument, so the three position words it
/// saves on the stack are passed back in (`// inferred:`).
pub unsafe fn fn_80aa21e0(actor: usize) {
    let x = read_f32(actor + 0xAC);
    let y = read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B2_F438));
    let z = read_f32(actor + 0xB4);
    let rotation = [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ];

    // inferred: the export keeps (x, y, z) in three stack words and then prints
    // `0x801C0BD0(+0x7C)` with one argument. Every other call site of that
    // helper takes three coordinates and the destination matrix, and these are
    // exactly the three saved words.
    call4_f64x3(
        0x801C_0BD0,
        x as f64,
        y as f64,
        z as f64,
        (actor + 0x7C) as u32,
    );

    let yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(0x8016_EDD0, (actor + 0x7C) as u32, yaw.as_ptr() as u32);

    let tilt = read_f32(actor + 0x5C8) as f64;
    let zero = read_f32(crate::platform::rel(0x80B2_F430)) as f64;
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(0x801C_0BD0, zero, tilt, zero, scratch.as_mut_ptr() as u32);
    call3(
        0x801C_0540,
        (actor + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(0x8016_ECB0, (actor + 0x7C) as u32, pitch.as_ptr() as u32);

    call4_f64x3(0x801C_0BD0, zero, -tilt, zero, scratch.as_mut_ptr() as u32);
    call3(
        0x801C_0540,
        (actor + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(0x8016_EEF0, (actor + 0x7C) as u32, roll.as_ptr() as u32);

    call2(0x8016_A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    call2(0x8016_A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
    call2(0x8016_A1A0, (actor + 0x544) as u32, 0);
}

/// Binds the `g3d/karon.brres` model and the `karon_head`/`head_anim` clips.
///
/// The model object at `+0x524` is created first, then `g3d/karon.brres` is
/// loaded under the name `karon` and stored at `+0x540`. The `karon_head` mesh
/// is bound to the holder at `+0x544` with animation id `0x20`, the clip
/// `head_anim` is bound to `+0x584`, its key is attached to `+0x544` and the
/// blend at `0x80B2F420` is finally applied.
///
/// # Original
/// - Ghidra: `FUN_80aa2310` at `0x80AA2310` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2310_FUN_80aa2310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor whose `+0x524` sub-object is initialised.
///
/// # Side effects
/// Allocates the model resource and writes `+0x540`; binds two holders.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - both names, the animation id and every holder store are explicit.
pub unsafe fn fn_80aa2310(actor: usize) {
    call5(
        0x8006_90C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "karon"
        crate::platform::rel(0x80B5_2EB8),
        // "g3d/karon.brres"
        crate::platform::rel(0x80B5_2EA8),
    );
    platform::write_u32(actor + 0x540, model);

    // "karon_head"
    let head = call2(0x8023_9E30, (actor + 0x540) as u32, crate::platform::rel(0x80B5_2EC0));
    let mut head_slot = crate::platform::GuestLocal::new( [head]);
    call6(
        0x8016_9D90,
        (actor + 0x544) as u32,
        head_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(0x8006_4BD0, (actor + 0x544) as u32);

    // "head_anim"
    let clip = call2(0x8023_A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B5_2ECC));
    let mut body_ref = crate::platform::GuestLocal::new( [head]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        0x8016_50D0,
        (actor + 0x584) as u32,
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        0x8016_51F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip_ref.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_F420)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call1(0x8006_90E0, (actor + 0x524) as u32);
}

/// Spawns the `Wm_en_landsmoke_s` landing effect at the actor's feet.
///
/// The effect point is `(x, y, 0x80B2F460)`. When `+0x5CC == 1` the effect also
/// receives a uniform `0x80B2F468` scale, otherwise it is spawned with the
/// default scale.
///
/// # Original
/// - Ghidra: `FUN_80aa2580` at `0x80AA2580` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2580_FUN_80aa2580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor that provides `x`, `y` and `+0x5CC`.
///
/// # Side effects
/// Spawns one effect through `0x8016C890`.
///
/// # Safety
/// The effect system must be initialised.
///
/// # Confidence
/// high - the branch, the two vectors and the five-argument spawn are literal.
pub unsafe fn fn_80aa2580(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(crate::platform::rel(0x80B2_F460)),
    ]);

    if platform::read_i32(actor + 0x5CC) == 1 {
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x80B2_F468)); 3]);
        call5(
            FN_8016C890,
            // "Wm_en_landsmoke_s"
            crate::platform::rel(0x80B5_2ED8),
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_mut_ptr() as u32,
        );
    } else {
        call5(
            FN_8016C890,
            crate::platform::rel(0x80B5_2ED8),
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }
}

/// Requests the `daEnKanon_c` touch sound at the actor position.
///
/// `+0x5CC == 1` selects sound `0x1D7`, anything else sound `0x1D4`. Both are
/// requested from the sound manager word at `0x80429D5C`, with the first word of
/// the actor as owner and the vector built from `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80aa2620` at `0x80AA2620` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2620_FUN_80aa2620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor; its first word is the request owner.
///
/// # Side effects
/// Copies the position into a stack vector and issues one sound request.
///
/// # Safety
/// The sound manager must be initialised.
///
/// # Confidence
/// high - both sound ids, the owner word and the shared argument tuple are
/// literal.
pub unsafe fn fn_80aa2620(actor: usize) {
    let owner = platform::read_u32(actor);
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        0x8006_A4B0,
        vector.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );

    let sound = if platform::read_i32(actor + 0x5CC) == 1 {
        0x1D7
    } else {
        0x1D4
    };
    call5(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        sound,
        owner,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// `daEnKanon_c` frame handler: integrate the launch velocity, then probe both
/// sides of the head.
///
/// The actor is recovered from the `0x802DCD74` section prologue, runs the two
/// base updates, integrates `+0x5BC..+0x5C4` into the position, and branches on
/// the `+0x1EC` animation/ground query. While that query reports zero the three
/// velocity words are cleared; otherwise `+0xEC` is reset, a four-step counter
/// at `+0x5D4` walks `+0x5DC` down by `0x100` (steps 0 and 1) or zeroes `+0xE8`
/// and `+0x5DC` (steps 2 and up, clamped at 4), the landing effect is spawned
/// while the counter is below 4, and the velocity is re-seeded from
/// `+0x20C..+0x214`. The tail probes the two side offsets of `0x8042C1A0` and
/// ORs both collision masks into `+0x274`.
///
/// # Original
/// - Ghidra: `FUN_80aa26c0` at `0x80AA26C0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa26c0_FUN_80aa26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the actor is the incoming `r3`
///   (`mr r31,r3`).
///
/// # Arguments
/// - `actor`: the `daEnKanon_c` actor, passed in `r3`.
///
/// # Side effects
/// Moves the actor, writes `+0xE8`/`+0xEC`/`+0x5BC..+0x5C4`/`+0x5D4`/`+0x5DC`,
/// may spawn the landing effect, and ORs two probe masks into `+0x274`.
///
/// # Safety
/// `actor` must be the live actor.
///
/// # Confidence
/// medium - the frame flow is literal; the `2^52` side conversion is modelled as
/// the signed table value it computes and `0x80072CB0` is left unnamed.
pub unsafe fn fn_80aa26c0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    write_f32(actor + 0xAC, read_f32(actor + 0xAC) + read_f32(actor + 0x5BC));
    write_f32(actor + 0xB0, read_f32(actor + 0xB0) + read_f32(actor + 0x5C0));
    write_f32(actor + 0xB4, read_f32(actor + 0xB4) + read_f32(actor + 0x5C4));

    let zero = read_f32(crate::platform::rel(0x80B2_F430));
    if call1(0x8007_2BC0, (actor + 0x1EC) as u32) == 0 {
        write_f32(actor + 0x5BC, zero);
        write_f32(actor + 0x5C0, zero);
        write_f32(actor + 0x5C4, zero);
    } else {
        let mut step = platform::read_i32(actor + 0x5D4);
        write_f32(actor + 0xEC, zero);
        if step < 2 {
            platform::write_u16(
                actor + 0x5DC,
                platform::read_u16(actor + 0x5DC).wrapping_sub(0x100),
            );
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B2_F420)));
            step += 1;
            platform::write_i32(actor + 0x5D4, step);
        } else {
            step += 1;
            if step > 3 {
                step = 4;
            }
            platform::write_i32(actor + 0x5D4, step);
            write_f32(actor + 0xE8, zero);
            platform::write_u16(actor + 0x5DC, 0);
        }

        if platform::read_i32(actor + 0x5D4) < 4 {
            platform::in_frame(crate::platform::rel(0x80AA_2580u32), || fn_80aa2580(actor));
        }

        platform::write_u32(actor + 0x5BC, platform::read_u32(actor + 0x20C));
        platform::write_u32(actor + 0x5C0, platform::read_u32(actor + 0x210));
        platform::write_u32(actor + 0x5C4, platform::read_u32(actor + 0x214));
    }

    // observed: `clz` of the comparison selects the side row of 0x8042C1A0.
    let behind = read_f32(actor + 0xAC) < read_f32(actor + 0x238);
    let first_side = if behind { 1 } else { 0 };
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let first = platform::read_u8(DAT_8042C1A0 + first_side) as i8 as f32;
    let mut first_probe = crate::platform::GuestLocal::new( [first]);
    let mut mask = call2(
        0x8007_2CB0,
        (actor + 0x1EC) as u32,
        first_probe.as_mut_ptr() as u32,
    );

    let second_side = if behind { 0 } else { 1 };
    let second = platform::read_u8(DAT_8042C1A0 + second_side) as i8 as f32;
    let mut second_probe = crate::platform::GuestLocal::new( [second]);
    mask |= call2(
        0x8007_2CB0,
        (actor + 0x1EC) as u32,
        second_probe.as_mut_ptr() as u32,
    );

    platform::write_u32(actor + 0x274, platform::read_u32(actor + 0x274) | mask);
}

/// State node-arm callback of the `0xA58`-byte `keronpa` plant family.
///
/// A null node is returned untouched. Otherwise `0x8015F800(node, 0)` detaches
/// it and a positive `count` also calls the arm helper `0x802B9280(node)`.
///
/// # Original
/// - Ghidra: `FUN_80aa3190` at `0x80AA3190` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3190_FUN_80aa3190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the same three-part body as [`fn_80aa1bf0`], called by the family's
/// own state table.
pub unsafe fn fn_80aa3190(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(0x8015_F800, node as u32, 0);
        if count > 0 {
            call1(0x802B_9280, node as u32);
        }
    }
    node
}

/// `0x802DCBFC` state-destructor forwarder (`keronpa` family copy).
///
/// # Original
/// - Ghidra: `FUN_80aa32b0` at `0x80AA32B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa32b0_FUN_80aa32b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80aa1f50`].
///
/// # Confidence
/// medium - the three-argument call is literal; the `r12` receiver shuffle is
/// outside the printed body.
pub unsafe fn fn_80aa32b0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder (`keronpa` family copy).
///
/// # Original
/// - Ghidra: `FUN_80aa32e0` at `0x80AA32E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa32e0_FUN_80aa32e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80aa1f50`].
///
/// # Confidence
/// medium - identical to [`fn_80aa32b0`]; the call is literal.
pub unsafe fn fn_80aa32e0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
