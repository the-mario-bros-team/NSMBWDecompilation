//! `daEnNoko_c`: 44 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the walk state after four controller name checks.
///
/// The controller list must carry all four markers `0x80B763F0`,
/// `0x80B763B0`, `0x80B76430` and `0x80353B24`. The body then binds the
/// `walkA` clip and writes the walk speeds, the collision box and the two
/// state flags.
///
/// # Original
/// - Ghidra: `FUN_80ad10a0` at `0x80AD10A0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad10a0_FUN_80ad10a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0x77C`, `+0x114`, `+0x11C`, `+0xF4..+0xFC`,
/// `+0x620`, `+0x624`, `+0x628`, `+0x62C`, `+0xE8` and `+0x8C8`.
///
/// # Safety
/// The controller list and both holder objects must be valid.
///
/// # Confidence
/// high - the four compares and every store are literal.
pub unsafe fn fn_80ad10a0(this: usize) {
    if object_has_name(
        controller_slot(this + 0x394, 0x2C),
        crate::platform::rel(DAT_80B763F0),
        0x18,
    ) != 0
        && object_has_name(
            controller_slot(this + 0x394, 0x2C),
            crate::platform::rel(DAT_80B763B0),
            0x18,
        ) != 0
        && object_has_name(
            controller_slot(this + 0x394, 0x2C),
            crate::platform::rel(DAT_80B76430),
            0x18,
        ) != 0
        && object_has_name(
            controller_slot(this + 0x394, 0x2C),
            STATE_80353B24,
            0x18,
        ) != 0
    {
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(
            read_f32(crate::platform::rel(DAT_80B30820)) as f64,
            this,
            crate::platform::rel(STR_WALK_A) as u32,
            0,
        ));
    }

    let direction = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let forward = platform::read_u32(crate::platform::rel(DAT_80B30810) + direction * 4);
    let turn = platform::read_u32(crate::platform::rel(DAT_80B30884));
    let clamp = platform::read_u32(crate::platform::rel(DAT_80B30888));
    let speed = platform::read_u32(crate::platform::rel(DAT_80B3088C));
    let zero = platform::read_u32(crate::platform::rel(DAT_80B30824));

    platform::write_u32(this + 0x77C, 1);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(turn));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(f32::from_bits(clamp));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(forward));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(f32::from_bits(zero));
    platform::write_u32(this + 0x620, 1);
    platform::write_u32(this + 0x624, 0xFFFF_C000);
    platform::write_u32(this + 0x628, 0x4000);
    platform::write_u32(this + 0x62C, 0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(forward));
    platform::write_u32(this + 0x8C8, 0);
}

/// Main walk step: follows the target or gives up when it moves away.
///
/// The step first advances the holder at `+0x7FC`, then compares the distance
/// returned by [`fn_80ad0e00`] with two thresholds. A small distance resets
/// the forward speed to the per-direction value; a large one either changes to
/// `0x80B76430` or damps the actor to a stop. The tail runs the base motion
/// steps, the two ground probes and the `+0x274` collision-mask test.
///
/// # Original
/// - Ghidra: `FUN_80ad1240` at `0x80AD1240` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1240_FUN_80ad1240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xF4`, `+0xEC`, `+0x44C`; may change state twice.
///
/// # Safety
/// The holder, controller and ground probe objects must be valid.
///
/// # Confidence
/// medium - the float math is literal; the `0x8042C1A0` sign table is the
/// documented per-side `{+1, -1}` pair, and the `0x43300000` sequence is the
/// standard signed-int to `double` conversion.
pub unsafe fn fn_80ad1240(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x7FC) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x7FC) as u32,
    );

    let direction = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let distance = platform::in_frame(crate::platform::rel(0x80AD_0E00u32), || fn_80ad0e00(this));
    if distance.abs() <= read_f32(crate::platform::rel(DAT_80B30890)) {
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B30810) + direction * 4)));
    } else {
        // observed: signed-byte to double, biased by 2^52 (0x80B30840).
        let sign = platform::read_u8(DAT_8042C1A0 + direction) as i8 as i32 as u32;
        let biased = f64::from_bits(
            (0x4330_0000u64 << 32) | ((sign ^ 0x8000_0000) as u64),
        ) - read_f64(crate::platform::rel(DAT_80B30840));
        let scaled = ((biased as f32) as f64 * distance as f64) as f32;
        if read_f32(crate::platform::rel(DAT_80B30824)) <= scaled {
            switch_state(this, crate::platform::rel(DAT_80B76430));
            return;
        }
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(DAT_80B30824)));
    }

    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    let was_grounded = call1(FN_80070CB0, (this + 0x1EC) as u32);
    call1(FN_80096E60, this as u32);
    let grounded = call1(FN_80070CB0, (this + 0x1EC) as u32);

    if grounded == 0 {
        if was_grounded != 0
            && platform::read_u8(this + 0x45D) == 0
            && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(crate::platform::rel(DAT_80B30824))
        {
            let raised = crate::game::layouts::DEn::at(this as usize).unk_44c().x() + crate::game::layouts::DActor::at(this as usize).unk_310().x();
            crate::game::layouts::DEn::at(this as usize).unk_44c().set_x(raised);
        }
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B30824)));
        if platform::read_u8(this + 0x8AA) == 1 && platform::in_frame(crate::platform::rel(0x80AD_0F20u32), || fn_80ad0f20(this)) == 0 {
            switch_state(this, crate::platform::rel(DAT_80B763F0));
            return;
        }
    }

    let mask = 0x15u32.wrapping_shl(direction as u32);
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_88() & mask) != 0 {
        switch_state(this, crate::platform::rel(DAT_80B763F0));
    }
}

/// Resets the holder at `+0x588` and the two motion words.
///
/// # Original
/// - Ghidra: `FUN_80ad1490` at `0x80AD1490` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1490_FUN_80ad1490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Calls `0x80168FE0` on `+0x588`, writes 0.0 to `+0x164` and the constant at
/// `0x80B30828` to `+0x16C`.
///
/// # Safety
/// The holder at `+0x588` must be live.
///
/// # Confidence
/// high - the single call and the three stores are literal.
pub unsafe fn fn_80ad1490(this: usize) {
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(DAT_80B30824)) as f64,
        (this + 0x588) as u32,
    );
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(read_f32(crate::platform::rel(DAT_80B30824)));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B30828))));
}

/// Per-frame step that runs the base motion and retires on contact.
///
/// The holder at `+0x7FC` is stepped first, then the two base steps, the input
/// flag query, the position update and the class's `+0x2E4` collision query.
/// A non-zero collision query enters `0x80B763B0`.
///
/// # Original
/// - Ghidra: `FUN_80ad16a0` at `0x80AD16A0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad16a0_FUN_80ad16a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Runs five engine steps and may change state.
///
/// # Safety
/// The holder, probe and class vtable must be valid.
///
/// # Confidence
/// high - the call sequence, the flag test and the state word are literal.
pub unsafe fn fn_80ad16a0(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x7FC) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x7FC) as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B30824)));
    }

    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B30820)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let contact = call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32);
    if contact != 0 {
        switch_state(this, crate::platform::rel(DAT_80B763B0));
    }
}

/// Per-frame step that leaves when the target gets close.
///
/// Same base sequence as [`fn_80ad16a0`], but the `+0x2E4` query result is
/// discarded and [`fn_80ad0e00`]'s distance is compared with the departure
/// threshold `0x80B30894`.
///
/// # Original
/// - Ghidra: `FUN_80ad17a0` at `0x80AD17A0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad17a0_FUN_80ad17a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Runs the base steps and may change to `0x80B763F0`.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// high - the compare and the state word are literal.
pub unsafe fn fn_80ad17a0(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x7FC) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x7FC) as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B30824)));
    }

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x2E4) as usize, this as u32);

    if platform::in_frame(crate::platform::rel(0x80AD_0E00u32), || fn_80ad0e00(this)).abs() < read_f32(crate::platform::rel(DAT_80B30894)) {
        switch_state(this, crate::platform::rel(DAT_80B763F0));
    }
}

/// Enters the walk state with the `walkA` clip and a 0x28 frame limit.
///
/// # Original
/// - Ghidra: `FUN_80ad1860` at `0x80AD1860` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1860_FUN_80ad1860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0x500` and resets the block at `+0x148`.
///
/// # Safety
/// The holder pair and the `+0x148` block must be valid.
///
/// # Confidence
/// high - the clip name, the constant and the reset call are literal.
pub unsafe fn fn_80ad1860(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B30820)) as f64,
        this,
        crate::platform::rel(STR_WALK_A) as u32,
        0,
    ));
    crate::game::layouts::DEn::at(this as usize).set_timer_0(0x28);
    call1(FN_8008C380, (this + 0x148) as u32);
}

/// Follows the object referenced at `+0x368` into its own state.
///
/// When the referenced object exists, `0x80162D00` resolves it: a null result
/// runs the base cleanup `0x80162510`, otherwise the object is attached and
/// its `+0x6C` slot yields a byte copied to `+0x38D` before entering
/// `0x80353A64`.
///
/// # Original
/// - Ghidra: `FUN_80ad1920` at `0x80AD1920` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1920_FUN_80ad1920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; source pointer at `+0x368`.
///
/// # Side effects
/// May run the cleanup, attach the source, copy one byte and change state.
///
/// # Safety
/// The source object and its class vtable must be valid.
///
/// # Confidence
/// medium - the resolve-by-pointer call `0x80162D00` is modelled with the one
/// argument its call site prints, although another caller in the file uses it
/// with none.
pub unsafe fn fn_80ad1920(this: usize) {
    if crate::game::layouts::DActor::at(this as usize).unk_368() != 0 {
        let source = call1(
            FN_80162D00,
            crate::game::layouts::DActor::at(this as usize).unk_368(),
        ) as usize;
        if source == 0 {
            call1(FN_80162510, this as u32);
        } else {
            call2(FN_8003A240, this as u32, source as u32);
            let vtable = platform::read_u32(source + 0x60) as usize;
            let byte = call1(
                platform::read_u32(vtable + 0x6C) as usize,
                source as u32,
            ) as usize;
            crate::game::layouts::DActor::at(this as usize).set_owner_player((platform::read_u8(byte)) as i8);
            switch_state(this, STATE_80353A64);
        }
    }
}

/// Starts the entry walk with the `BGM_anim_walkA_1` clip and sets the step
/// countdown.
///
/// The clip index comes from `+0x8D4`; the countdown at `+0x8CC` is set to 3
/// and `+0x8D0` receives `|+0x102| / 3`.
///
/// # Original
/// - Ghidra: `FUN_80ad19c0` at `0x80AD19C0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad19c0_FUN_80ad19c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds one clip, writes `+0xE8`, `+0x8CC` and `+0x8D0`.
///
/// # Safety
/// The holder pair must be valid and `+0x8D4` in range.
///
/// # Confidence
/// high - the table read, the countdown and the two stores are literal.
pub unsafe fn fn_80ad19c0(this: usize) {
    let index = platform::read_i32(this + 0x8D4) as usize;
    platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B30898)) as f64,
        this,
        platform::read_u32(crate::platform::rel(PTR_BGM_WALK_A) + index * 4),
        1,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B30824))));
    platform::write_u32(this + 0x8CC, 3);

    let magnitude = call1(
        FN_802DE514,
        crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32 as u32,
    ) as i32;
    let divisor = platform::read_i32(this + 0x8CC);
    platform::write_u16(this + 0x8D0, (magnitude / divisor) as i16 as u16);
}

/// Finishes the walk-in turn and enters the walk cycle.
///
/// Once the countdown at `+0x8CC` reaches zero the facing angle is forced to
/// zero; before that the step decrements the countdown and advances `+0x102`
/// toward `+0x8D0`. The holder at `+0x83C` then decides whether the walk state
/// `0x80B764F0` is entered.
///
/// # Original
/// - Ghidra: `FUN_80ad1a50` at `0x80AD1A50` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1a50_FUN_80ad1a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x102`, `+0x8CC`; may change state.
///
/// # Safety
/// The holder and the angle step `0x8015F4F0` must be valid.
///
/// # Confidence
/// high - the countdown and both angle writes are literal.
pub unsafe fn fn_80ad1a50(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x7FC) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x7FC) as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B30824)));
    }

    if platform::read_i32(this + 0x8CC) < 1 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    } else {
        platform::write_i32(this + 0x8CC, platform::read_i32(this + 0x8CC) - 1);
        call3(
            FN_8015F4F0,
            (this + 0x102) as u32,
            0,
            read_i16(this + 0x8D0) as i32 as u32,
        );
    }

    if call1(FN_80169020, (this + 0x83C) as u32) != 0 {
        switch_state(this, crate::platform::rel(DAT_80B764F0));
    }
}

/// Starts the opposite-direction walk with a four-frame turn.
///
/// The target angle is the per-direction table entry; the countdown is 4 and
/// `+0x8D0` receives `|target| / 4`.
///
/// # Original
/// - Ghidra: `FUN_80ad1b20` at `0x80AD1B20` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1b20_FUN_80ad1b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Binds `walkA`, writes `+0xE8`, `+0x8CC` and `+0x8D0`.
///
/// # Safety
/// The holder pair must be valid.
///
/// # Confidence
/// high - every table read and store is literal.
pub unsafe fn fn_80ad1b20(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B3086C)) as f64,
        this,
        crate::platform::rel(STR_WALK_A) as u32,
        1,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B30824))));

    let direction = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target = read_i16(crate::platform::rel(DAT_80B3081C) + direction * 2);
    platform::write_u32(this + 0x8CC, 4);

    let magnitude = call1(FN_802DE514, target as i32 as u32) as i32;
    let divisor = platform::read_i32(this + 0x8CC);
    platform::write_u16(this + 0x8D0, (magnitude / divisor) as i16 as u16);
}

/// Advances the four-frame turn and enters `0x80B763B0` when it ends.
///
/// The facing angle moves toward the per-direction target by `+0x8D0` each
/// frame; on the last frame it snaps to the target and changes state.
///
/// # Original
/// - Ghidra: `FUN_80ad1bb0` at `0x80AD1BB0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1bb0_FUN_80ad1bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x102`, `+0x8CC`; may change state.
///
/// # Safety
/// The holder and `0x8015F4F0` must be valid.
///
/// # Confidence
/// high - the decrement, the angle step and the final snap are literal.
pub unsafe fn fn_80ad1bb0(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x7FC) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x7FC) as u32,
    );
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B30824)));
    }

    if platform::read_i32(this + 0x8CC) > 0 {
        let remaining = platform::read_i32(this + 0x8CC) - 1;
        platform::write_i32(this + 0x8CC, remaining);

        let direction = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let target = read_i16(crate::platform::rel(DAT_80B3081C) + direction * 2);
        call3(
            FN_8015F4F0,
            (this + 0x102) as u32,
            target as i32 as u32,
            read_i16(this + 0x8D0) as i32 as u32,
        );

        if remaining < 1 {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((target as u16) as i16);
            switch_state(this, crate::platform::rel(DAT_80B763B0));
        }
    }
}


/// Retires the actor when the controller's name probe matches.
///
/// `+0x77C == 0` selects the immediate retire path. Otherwise the state
/// object obtained from controller slot `+0x28` is compared against
/// `0x80353AA4`; a non-zero compare result also retires the actor. The
/// animation holder at `+0x7FC` is stepped through its `+0x14` slot in both
/// paths.
///
/// # Original
/// - Ghidra: `FUN_80ad0070` at `0x80AD0070` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0070_FUN_80ad0070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; state flag at `+0x77C`, holder at `+0x7FC`.
///
/// # Returns
/// The word returned by `0x800387D0` on the retire paths, otherwise 1.
///
/// # Side effects
/// Calls `0x800387D0`, releases the animation holder and may change state.
///
/// # Safety
/// The controller, state and holder vtables must be valid.
///
/// # Confidence
/// high - both branches, every offset and the two vtable slots are literal.
pub unsafe fn fn_80ad0070(this: usize) -> u32 {
    if platform::read_u32(this + 0x77C) == 0 {
        // observed: r3 still holds `this` at this call site though Ghidra
        // prints no arguments.
        return call1(FN_800387D0, this as u32);
    }

    let state = controller_slot(this + 0x394, 0x28);
    if object_has_name(state, STATE_80353AA4, 0x14) != 0 {
        call1(FN_800387D0, this as u32);
    }

    let holder = this + 0x7FC;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    1
}

/// Tests whether the actor is standing over ground code `3` inside a
/// quicksand-flagged column.
///
/// The `+0x1EC` probe must report a hit, the horizontal position comes from
/// `0x8006CED0`, and the ground word from `0x80070BA0` must carry bit `0x8000`
/// while the height byte from `0x80070BF0` must equal 3.
///
/// # Original
/// - Ghidra: `FUN_80ad01b0` at `0x80AD01B0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad01b0_FUN_80ad01b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; probe at `+0x1EC`, direction byte at `+0x38F`.
///
/// # Returns
/// 1 when the ground word is quicksand-flagged and the ground code is 3.
///
/// # Side effects
/// Calls the probe, position query and two ground queries.
///
/// # Safety
/// The probe object and the two query helpers must be valid.
///
/// # Confidence
/// high - the mask, the code compare and the early return are literal.
pub unsafe fn fn_80ad01b0(this: usize) -> u32 {
    let hit = call1(FN_80070CB0, (this + 0x1EC) as u32);
    if hit != 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
        call2(
            FN_8006CED0,
            position.as_mut_ptr() as u32,
            this as u32,
        );
        let direction = platform::read_u8(this + 0x38F) as u32;
        let ground = call3_f64_f64(
            FN_80070BA0,
            position[0] as f64,
            position[1] as f64,
            direction,
        );
        let height = call3_f64_f64(
            FN_80070BF0,
            position[0] as f64,
            position[1] as f64,
            direction,
        );
        if (ground & 0x8000) != 0 && ((height >> 16) & 0xFF) == 3 {
            return 1;
        }
    }
    0
}

/// Spawns the `Wm_en_quicksand` effect at the actor position.
///
/// The world-position query fills the first two words of the effect block;
/// the third word is the constant at `0x80B30848`. The block is handed to the
/// effect owner at `+0x8D8` through vtable slot `+0xA0`.
///
/// # Original
/// - Ghidra: `FUN_80ad0240` at `0x80AD0240` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0240_FUN_80ad0240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; effect owner at `+0x8D8`.
///
/// # Side effects
/// Reads the actor position and spawns one `Wm_en_quicksand` effect.
///
/// # Safety
/// The effect owner vtable and the position query must be valid.
///
/// # Confidence
/// high - the block layout, the string and the slot are literal.
pub unsafe fn fn_80ad0240(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    call2(
        FN_8006CED0,
        position.as_mut_ptr() as u32,
        this as u32,
    );
    let effect = crate::platform::GuestLocal::new( [
        position[0],
        position[1],
        read_f32(crate::platform::rel(DAT_80B30848)),
    ]);
    let owner = this + 0x8D8;
    let vtable = platform::read_u32(owner) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        owner as u32,
        crate::platform::rel(STR_WM_QUICKSAND) as u32,
        0,
        effect.as_ptr() as u32,
        0,
        0,
    );
}

/// Rebuilds the actor matrix from the model transform and the ground offset.
///
/// The model transform at `+0x7C` is rebuilt from the position and the
/// three-halfword rotation at `+0x100..+0x104`, then the three components of
/// `+0x464..+0x46C` are attached as an offset and the list at `+0x7FC` is
/// refreshed.
///
/// # Original
/// - Ghidra: `FUN_80ad0440` at `0x80AD0440` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0440_FUN_80ad0440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; matrix `+0x7C`, rotation `+0x100`.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and updates the holder at `+0x7FC`.
///
/// # Safety
/// `this` must be a live actor and the matrix helpers callable.
///
/// # Confidence
/// medium - every call and offset is literal; the roles of `0x8016EF50` and
/// `0x80038360` follow their call shape only.
pub unsafe fn fn_80ad0440(this: usize) {
    // unknown: engine begin/reset call; no parameters are printed.
    call1(FN_80038360, this as u32);

    let vtable = platform::read_u32(this + 0x60) as usize;
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(
        platform::read_u32(vtable + 0x330) as usize,
        position.as_mut_ptr() as u32,
        this as u32,
    );

    let rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    // observed: position + rotation -> matrix input.
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    call4(
        FN_8016EF50,
        (this + 0x7C) as u32,
        ((rotation.as_ptr().add(0) as *const u16)) as u32,
        ((rotation.as_ptr().add(1) as *const u16)) as u32,
        ((rotation.as_ptr().add(2) as *const u16)) as u32,
    );
    call2(FN_8016A170, (this + 0x7FC) as u32, (this + 0x7C) as u32);

    // observed: the three words are copied in ascending offset order.
    let offset = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0x464),
        platform::read_u32(this + 0x468),
        platform::read_u32(this + 0x46C),
    ]);
    call2(
        FN_8016A150,
        (this + 0x7FC) as u32,
        offset.as_ptr() as u32,
    );
    call2(FN_8016A1A0, (this + 0x7FC) as u32, 0);
}

/// Turns the actor toward the other object's X side.
///
/// The side code comes from `0x80064A30` over the two X terms; when it differs
/// from the stored direction byte and the actor is active (`+0x77C & 0xFF`),
/// the direction byte, the per-direction angle and the sign of the field at
/// `+0x8A8` are updated and the class's `+0x30C` slot runs.
///
/// # Original
/// - Ghidra: `FUN_80ad0690` at `0x80AD0690` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0690_FUN_80ad0690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
/// * `other` - object whose X position selects the side.
///
/// # Returns
/// 1 when the actor turned, 0 when it was already facing that way or idle.
///
/// # Side effects
/// Writes `+0x348`, `+0x102` and negates the halfword at `+0x8A8`.
///
/// # Safety
/// Both objects must be live; the class vtable must expose `+0x30C`.
///
/// # Confidence
/// medium - the stores are literal; `0x80064A30`'s exact direction encoding is
/// inferred from its use as a table index.
pub unsafe fn fn_80ad0690(this: usize, other: usize) -> u32 {
    let side = call2_f64_f64(
        FN_80064A30,
        (read_f32(other + 0xAC) + read_f32(other + 0xD0)) as f64,
        (read_f32(this + 0xAC) + read_f32(this + 0xD0)) as f64,
    ) as u8;

    if platform::read_u8(this + 0x348) == side
        || (platform::read_u32(this + 0x77C) & 0xFF) == 0
    {
        return 0;
    }

    platform::write_u8(this + 0x348, side);
    platform::write_u16(
        this + 0x102,
        platform::read_u16(crate::platform::rel(DAT_80B3081C) + side as usize * 2),
    );
    let flipped = read_i16(this + 0x8A8).wrapping_neg();
    platform::write_u16(this + 0x8A8, flipped as u16);
    let vtable = platform::read_u32(this + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x30C) as usize, this as u32);
    1
}

/// Installs the four box words and the collision-block pointers.
///
/// This is the canonical `daEn...` five-argument collision binder: probe at
/// `+0x1EC`, owner, a three-word box at `+0x620`, the sign/limit pair at
/// `+0x614` and the response block at `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80ad0740` at `0x80AD0740` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0740_FUN_80ad0740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes eleven words and calls the collision binder `0x8006D090`.
///
/// # Safety
/// The probe at `+0x1EC` must be a live collision object.
///
/// # Confidence
/// high - every constant and the single call are literal.
pub unsafe fn fn_80ad0740(this: usize) {
    platform::write_u32(this + 0x614, 0);
    platform::write_u32(this + 0x618, 0);
    platform::write_u32(this + 0x61C, 0xC000);
    platform::write_u32(this + 0x630, 1);
    platform::write_u32(this + 0x634, 0x6000);
    platform::write_u32(this + 0x638, 0x9000);
    platform::write_u32(this + 0x63C, 0x6000);
    platform::write_u32(this + 0x620, 1);
    platform::write_u32(this + 0x624, 0xFFFF_C000);
    platform::write_u32(this + 0x628, 0x4000);
    platform::write_u32(this + 0x62C, 0);

    call5(
        FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
}

/// Reverses the walking direction or enters the turn state.
///
/// When the state object's name probe matches `0x80B763F0` the class changes
/// to `0x80B763B0`; otherwise the actor's forward speed at `+0xE8` is negated.
///
/// # Original
/// - Ghidra: `FUN_80ad07d0` at `0x80AD07D0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad07d0_FUN_80ad07d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Either changes state or writes the negated speed at `+0xE8`.
///
/// # Safety
/// The controller/state vtable must be valid.
///
/// # Confidence
/// high - the compare, the state word and the negation are literal.
pub unsafe fn fn_80ad07d0(this: usize) {
    let state = controller_slot(this + 0x394, 0x28);
    if object_has_name(state, crate::platform::rel(DAT_80B763F0), 0x14) != 0 {
        switch_state(this, crate::platform::rel(DAT_80B763B0));
    } else {
        let speed = read_f32(this + 0xE8);
        write_f32(this + 0xE8, -speed);
    }
}

/// Steps the facing angle toward the per-direction target angle.
///
/// The class's `+0x304` slot returns the target direction index and the
/// per-frame angle delta; the target angle is looked up in `0x80B3081C` and
/// the current `+0x102` is clamped to it once the remaining magnitude is no
/// larger.
///
/// # Original
/// - Ghidra: `FUN_80ad0860` at `0x80AD0860` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0860_FUN_80ad0860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Returns
/// `true` when the clamp was reached on this frame.
///
/// # Side effects
/// Adds the returned delta to `+0x102` and may write the target angle.
///
/// # Safety
/// The class vtable slot `+0x304` must be callable.
///
/// # Confidence
/// high - the delta add, the table lookup and the clamp compare are literal;
/// `0x802DE514` is the documented integer absolute value.
pub unsafe fn fn_80ad0860(this: usize) -> bool {
    let vtable = platform::read_u32(this + 0x60) as usize;
    let mut index = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut delta = crate::platform::GuestLocal::new( [0u16; 1]);
    call3(
        platform::read_u32(vtable + 0x304) as usize,
        this as u32,
        index.as_mut_ptr() as u32,
        delta.as_mut_ptr() as u32,
    );

    let current = read_i16(this + 0x102).wrapping_add(delta[0] as i16);
    platform::write_u16(this + 0x102, current as u16);

    let target = read_i16(crate::platform::rel(DAT_80B3081C) + index[0] as usize * 2);
    let target_abs = call1(FN_802DE514, target as i32 as u32) as i32;
    let current_abs = call1(FN_802DE514, current as i32 as u32) as i32;
    if target_abs <= current_abs {
        platform::write_u16(this + 0x102, target as u16);
    }
    target_abs <= current_abs
}

/// Reports the current direction byte and its per-direction angle.
///
/// # Original
/// - Ghidra: `FUN_80ad0900` at `0x80AD0900` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0900_FUN_80ad0900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; direction byte at `+0x348`.
/// * `out_index` - receives the direction byte as a word.
/// * `out_angle` - receives the halfword at `0x80B30818 + index * 2`.
///
/// # Side effects
/// Writes the two caller out-parameters.
///
/// # Safety
/// Both out pointers must be writable.
///
/// # Confidence
/// high - the two stores are literal.
pub unsafe fn fn_80ad0900(this: usize, out_index: usize, out_angle: usize) {
    let direction = platform::read_u8(this + 0x348);
    platform::write_u32(out_index, direction as u32);
    platform::write_u16(
        out_angle,
        platform::read_u16(crate::platform::rel(DAT_80B30818) + direction as usize * 2),
    );
}

/// Places the actor above the quicksand surface.
///
/// When the "swallowed" byte `+0x38F` is clear the height at `+0xB4` is the
/// stored surface height plus the per-variant offset from `0x8042BB20`;
/// otherwise it snaps to the constant at `0x80B3084C`.
///
/// # Original
/// - Ghidra: `FUN_80ad0920` at `0x80AD0920` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0920_FUN_80ad0920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; variant at `+0x391`, surface at `+0x8C4`.
///
/// # Side effects
/// Writes the height word at `+0xB4`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - both branches and the table address are literal.
pub unsafe fn fn_80ad0920(this: usize) {
    if platform::read_u8(this + 0x38F) == 0 {
        let offset = read_f32(
            DAT_8042BB20 + platform::read_u8(this + 0x391) as usize * 4,
        );
        write_f32(this + 0xB4, read_f32(this + 0x8C4) + offset);
    } else {
        write_f32(this + 0xB4, read_f32(crate::platform::rel(DAT_80B3084C)));
    }
}

/// Spawns the quicksand parameter block and registers its scroll callback.
///
/// The block at `+0x484` receives a 15-word descriptor: orientation word,
/// position, two fixed words, the branch kind and eight zero words. The Y
/// component and the first word depend on whether the controller list carries
/// the `0x80B764B0` name.
///
/// # Original
/// - Ghidra: `FUN_80ad0ab0` at `0x80AD0AB0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0ab0_FUN_80ad0ab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; flag at `+0x77C`, block at `+0x484`.
///
/// # Returns
/// The word returned by the effect spawner `0x800B8700`.
///
/// # Side effects
/// Fills the stack block, spawns the effect and registers the callback.
///
/// # Safety
/// The controller list and both spawn helpers must be valid.
///
/// # Confidence
/// medium - the block layout is literal, but four table words are copied
/// without a proven field role.
pub unsafe fn fn_80ad0ab0(this: usize) -> u32 {
    let listed = object_has_name(
        controller_slot(this + 0x394, 0x3C),
        crate::platform::rel(DAT_80B764B0),
        0x14,
    );
    let index = platform::read_u32(this + 0x77C) as usize * 4;

    let (orientation, tail, x, y, z) = if listed == 0 {
        (
            platform::read_u32(crate::platform::rel(DAT_80B30858) + index),
            platform::read_u32(crate::platform::rel(DAT_80B30870)),
            platform::read_u32(this + 0xAC),
            read_f32(this + 0xB0) + read_f32(crate::platform::rel(DAT_80B30860) + index),
            read_f32(this + 0xB4),
        )
    } else {
        (
            1,
            platform::read_u32(crate::platform::rel(DAT_80B30874)),
            platform::read_u32(this + 0xAC),
            read_f32(this + 0xB0) - read_f32(crate::platform::rel(DAT_80B3086C)),
            read_f32(this + 0xB4) + read_f32(crate::platform::rel(DAT_80B30868)),
        )
    };

    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[0] = orientation;
    block[1] = x;
    block[2] = y.to_bits();
    block[3] = z.to_bits();
    block[4] = platform::read_u32(crate::platform::rel(DAT_80B30870));
    block[5] = platform::read_u32(crate::platform::rel(DAT_80B30820));
    block[6] = tail;
    let zero = platform::read_u32(crate::platform::rel(DAT_80B30824));
    for word in block.iter_mut().skip(7) {
        *word = zero;
    }

    let result = call3(
        FN_800B8700,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Enters the "hit by quicksand" path when neither controller name matches.
///
/// Both `0x80353A24` and `0x80358004` must be absent from the state object's
/// name probe. The body then latches `+0x8A4`, saves the forward speed at
/// `+0x8B8`, zeroes `+0xE8..+0xF0` and either changes to `0x803539E4` or
/// applies the `0x801680E0` blend.
///
/// # Original
/// - Ghidra: `FUN_80ad0c90` at `0x80AD0C90` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0c90_FUN_80ad0c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// Writes `+0x8A4`, `+0x8B8`, `+0xE8`, `+0xEC`, `+0xF0`; may change state or
/// run the blend helper.
///
/// # Safety
/// The controller/state vtables and the holder at `+0x83C` must be valid.
///
/// # Confidence
/// high - both name compares, the five stores and the branch are literal.
pub unsafe fn fn_80ad0c90(this: usize) {
    if object_has_name(
        controller_slot(this + 0x394, 0x28),
        STATE_80353A24,
        0x14,
    ) == 0
        && object_has_name(
            controller_slot(this + 0x394, 0x28),
            STATE_80358004,
            0x14,
        ) == 0
    {
        let zero = platform::read_u32(crate::platform::rel(DAT_80B30824));
        platform::write_u32(this + 0x8A4, 1);
        platform::write_u32(this + 0x8B8, platform::read_u32(this + 0xE8));
        platform::write_u32(this + 0xE8, zero);
        platform::write_u32(this + 0xEC, zero);
        platform::write_u32(this + 0xF0, zero);

        if platform::read_u32(this + 0x77C) == 0 {
            switch_state(this, STATE_803539E4);
        } else {
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B30868)) as f64,
                (this + 0x83C) as u32,
            );
        }
    }
}

/// Returns the actor's X-derived height from the object with id `0x79`.
///
/// The export declares no parameters because the incoming `r3` is unused; the
/// actor is looked up through `0x80162D50(0x79, 0)` and its `+0x394` field is
/// returned. When the lookup fails the zero constant at `0x80B30824` is used.
///
/// # Original
/// - Ghidra: `FUN_80ad0e00` at `0x80AD0E00` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0e00_FUN_80ad0e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_this` - passed by every caller in `r3`; unused by the original body.
///
/// # Returns
/// The `f32` field at `+0x394` of the looked-up object, or 0.0.
///
/// # Side effects
/// Calls the object lookup.
///
/// # Safety
/// The lookup must return either 0 or a readable object.
///
/// # Confidence
/// high - the lookup, the field and the fallback constant are literal.
pub unsafe fn fn_80ad0e00(_this: usize) -> f32 {
    let object = call2(FN_80162D50, 0x79, 0) as usize;
    if object != 0 {
        read_f32(object + 0x394)
    } else {
        read_f32(crate::platform::rel(DAT_80B30824))
    }
}

/// Binds the walk clip into the holder pair at `+0x7F8..+0x83C`.
///
/// This is the two-holder animation binder used by every state entry: the clip
/// name is looked up with `0x8023A0B0`, attached with `0x801651F0`, and the
/// frame is applied with `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_80ad0e40` at `0x80AD0E40` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0e40_FUN_80ad0e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - promoted `f64` frame value (`undefined8` in the export).
/// * `actor` - quicksand actor.
/// * `_param_3` - printed but unused by the body.
/// * `flag` - loop/play flag for the binder.
///
/// # Side effects
/// Rebinds the holder at `+0x7FC` and applies the frame.
///
/// # Safety
/// Both holders must be live and the clip-name lookup must succeed.
///
/// # Confidence
/// high - the three calls and their argument shapes are literal.
pub unsafe fn fn_80ad0e40(frame: f64, actor: usize, name: u32, flag: u32) {
    let mut clip = crate::platform::GuestLocal::new([call2(FN_8023A0B0, (actor + 0x7F8) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0x83C) as u32,
        (actor + 0x7FC) as u32,
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        frame,
        (actor + 0x7FC) as u32,
        (actor + 0x83C) as u32,
    );
}

/// Binds the walk clip into the alternate holder pair at `+0x544..+0x588`.
///
/// Same shape as [`fn_80ad0e40`]; only the two holder offsets differ.
///
/// # Original
/// - Ghidra: `FUN_80ad0eb0` at `0x80AD0EB0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0eb0_FUN_80ad0eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - promoted `f64` frame value.
/// * `actor` - quicksand actor.
/// * `_param_3` - printed but unused.
/// * `flag` - loop/play flag.
///
/// # Side effects
/// Rebinds the holder at `+0x548` and applies the frame.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - identical to [`fn_80ad0e40`] with the second holder pair.
pub unsafe fn fn_80ad0eb0(frame: f64, actor: usize, name: u32, flag: u32) {
    let mut clip = crate::platform::GuestLocal::new([call2(FN_8023A0B0, (actor + 0x544) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        frame,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
}

/// Tests whether the actor can step forward onto valid ground.
///
/// A ground query one step ahead of the actor must not return code 8, and the
/// ray probe `0x800757B0` must find a surface between the current Y and the
/// Y minus the margin at `0x80B30880`.
///
/// # Original
/// - Ghidra: `FUN_80ad0f20` at `0x80AD0F20` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0f20_FUN_80ad0f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; direction byte at `+0x348`.
///
/// # Returns
/// 1 when the forward ground is walkable and within the Y window.
///
/// # Side effects
/// Runs two ground queries; no actor memory is written.
///
/// # Safety
/// `this` must be a live actor and the probe helpers callable.
///
/// # Confidence
/// high - both compares and the two ground calls are literal.
pub unsafe fn fn_80ad0f20(this: usize) -> u32 {
    let direction = platform::read_u8(this + 0x348) as usize;
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(this + 0xAC) + read_f32(crate::platform::rel(DAT_80B30878) + direction * 4),
        read_f32(crate::platform::rel(DAT_80B3086C)) + read_f32(this + 0xB0),
        read_f32(this + 0xB4),
    ]);

    let code = call3_f64_f64(
        FN_80070BF0,
        position[0] as f64,
        (read_f32(this + 0xB0) - read_f32(crate::platform::rel(DAT_80B30868))) as f64,
        platform::read_u8(this + 0x38F) as u32,
    );
    if ((code >> 16) & 0xFF) == 8 {
        return 0;
    }

    let mut ground = crate::platform::GuestLocal::new( read_f32(crate::platform::rel(DAT_80B30824)));
    let hit = call5(
        FN_800757B0,
        position.as_mut_ptr() as u32,
        ((ground.as_mut_ptr() as *mut f32)) as u32,
        platform::read_u8(this + 0x38F) as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit == 0
        || position[1] <= *ground
        || *ground <= read_f32(this + 0xB0) - read_f32(crate::platform::rel(DAT_80B30880))
    {
        0
    } else {
        1
    }
}

/// Spawns the landing-smoke effect, choosing the soft or standard variant.
///
/// The ground object's state at `+0x1EC` selects the sound variant: code
/// `0xC` plays `Wm_en_sndlandsmk_s`, everything else `Wm_en_landsmoke_s`.
///
/// # Original
/// - Ghidra: `FUN_80ad1010` at `0x80AD1010` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1010_FUN_80ad1010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor; ground probe at `+0x1EC`.
///
/// # Side effects
/// Spawns one effect through `0x8016C890`.
///
/// # Safety
/// The ground probe and effect spawner must be valid.
///
/// # Confidence
/// high - the two strings, the block layout and the code compare are literal.
pub unsafe fn fn_80ad1010(this: usize) {
    let position = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0xAC),
        platform::read_u32(this + 0xB0),
        platform::read_u32(crate::platform::rel(DAT_80B30848)),
    ]);
    // observed: the ground object reports a small state code through 0x80070720.
    let code = call1(0x8007_0720, (this + 0x1EC) as u32) as u16;
    let name = if code == 0xC {
        crate::platform::rel(STR_WM_SND_LANDSMK)
    } else {
        crate::platform::rel(STR_WM_LANDSMOKE)
    };
    call5(
        FN_8016C890,
        name as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Reverses the actor when the current state is `0x80B763B0`.
///
/// # Original
/// - Ghidra: `FUN_80ad1df0` at `0x80AD1DF0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad1df0_FUN_80ad1df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - quicksand actor.
///
/// # Side effects
/// May enter `0x80B763F0`.
///
/// # Safety
/// The controller/state vtable must be valid.
///
/// # Confidence
/// high - the single compare and state change are literal.
pub unsafe fn fn_80ad1df0(this: usize) {
    if object_has_name(
        controller_slot(this + 0x394, 0x28),
        crate::platform::rel(DAT_80B763B0),
        0x14,
    ) != 0
    {
        switch_state(this, crate::platform::rel(DAT_80B763F0));
    }
}

/// Deleting-destructor forwarder at `0x80AD2660`.
///
/// # Original
/// - Ghidra: `FUN_80ad2660` at `0x80AD2660` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2660_FUN_80ad2660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released after the base destructor.
///
/// # Returns
/// `this`, as the deleting-destructor calling convention expects.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and may call the heap release `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, the base-destructor call and the flag test are
/// literal.
pub unsafe fn fn_80ad2660(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN65_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_802B9280, this as u32);
        }
    }
    this
}

/// Second deleting-destructor forwarder at `0x80AD26C0`; same body as
/// [`fn_80ad2660`] (the export differs only in padding).
///
/// # Original
/// - Ghidra: `FUN_80ad26c0` at `0x80AD26C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad26c0_FUN_80ad26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to destroy.
/// - `flags` - if positive, the memory is released.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - identical statement sequence to `0x80AD2660`.
pub unsafe fn fn_80ad26c0(this: usize, flags: i32) -> usize {
    if this != 0 {
        call2(EN65_FN_8015F800, this as u32, 0);
        if flags > 0 {
            call1(EN65_FN_802B9280, this as u32);
        }
    }
    this
}

/// Constant producer returning the state descriptor `0x80353B24`.
///
/// # Original
/// - Ghidra: `FUN_80ad2720` at `0x80AD2720` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2720_FUN_80ad2720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The analysis address `0x80353B24`.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - the export is a single constant return.
pub unsafe fn fn_80ad2720() -> u32 {
    EN65_STATE_80353B24
}

/// Constant producer returning the state descriptor `0x80353AA4`.
///
/// # Original
/// - Ghidra: `FUN_80ad2730` at `0x80AD2730` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2730_FUN_80ad2730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The analysis address `0x80353AA4`.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - single constant return.
pub unsafe fn fn_80ad2730() -> u32 {
    EN65_STATE_80353AA4
}

/// Walks the `+0x30` chain until a five-level inlined predicate accepts a
/// child, then recurses.
///
/// Observed: each level reads `child = *(object + 0x30)`, takes that child's
/// vtable from `*(child)` and calls slot `+0x0C`; a non-zero answer returns
/// the *parent* object. After five failures the search recurses on the sixth
/// child. This is the same unrolled shape as [`fn_80a05ac0`], so it is
/// translated with the same loop.
///
/// # Original
/// - Ghidra: `FUN_80ad2820` at `0x80AD2820` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2820_FUN_80ad2820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - head of the chain; `+0x30` is the link.
///
/// # Returns
/// The last object whose child was accepted, or the recursive result.
///
/// # Side effects
/// Calls one virtual predicate per visited link.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable; the recursion is
/// bounded only by the chain length.
///
/// # Confidence
/// medium - the shape matches `0x80A05AC0` exactly, but the predicate's
/// meaning and the owner class are not established.
pub unsafe fn fn_80ad2820(object: usize) -> usize {
    // observed: five inlined predicate checks, then one tail recursion.
    let mut current = object;
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x80AD_2820u32), || fn_80ad2820(platform::read_u32(current + 0x30) as usize))
}

/// Compares the `:`-suffix of the object's name against `name`.
///
/// Observed:
///
/// 1. find `':'` in `name` (`0x802E1C40(name, 0x3A)`); when found, skip it;
/// 2. fetch the object's name through virtual slot `+0x20`;
/// 3. find `':'` in that name and compare the two suffixes with `0x802E1AB4`.
///
/// The callee identities are inferred from the colon handling; the body is the
/// same as [`fn_80a05ba0`].
///
/// # Original
/// - Ghidra: `FUN_80ad2900` at `0x80AD2900` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad2900_FUN_80ad2900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object` - object providing a name through vtable slot `+0x20`.
/// - `name` - C string that may carry a `:` prefix.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// One virtual call and two string helpers; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable readable.
///
/// # Confidence
/// medium - flow is explicit; the string-helper identities are inferred.
pub unsafe fn fn_80ad2900(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(EN65_FN_802E1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(EN65_FN_802E1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(EN65_FN_802E1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// Argument-swapping forwarder at `0x80AD29C0`.
///
/// # Original
/// - Ghidra: `FUN_80ad29c0` at `0x80AD29C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad29c0_FUN_80ad29c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the `(second, second, first)` reshuffle is literal; neither the
/// target's role nor the meaning of the two words is established.
pub unsafe fn fn_80ad29c0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the argument-swapping forwarder at `0x80AD29F0`.
///
/// # Original
/// - Ghidra: `FUN_80ad29f0` at `0x80AD29F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad29f0_FUN_80ad29f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - identical literal reshuffle; target role unknown.
pub unsafe fn fn_80ad29f0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Probes the ground at `x +/- dz` and reduces the two hits to the side byte
/// `1`, `2` or `3`.
///
/// # Original
/// - Ghidra: `FUN_80ad0960` at `0x80AD0960` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0960_FUN_80ad0960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC`/`+0xB0` the position, `+0x164..+0x16C` the
///   probe offsets, `+0x38F` the probe layer, `+0x391` the raised flag and
///   `+0x1E7` the result byte.
///
/// # Side effects
/// Writes `+0x1E7` on every path (`1` raised, `2` raised-flagged, `3` clear).
///
/// # Safety
/// The ground-probe helpers must be callable for the actor's layer.
///
/// # Confidence
/// high - both probes, the `0x400` bit test, the `>= 2` comparisons and the
/// three result stores are literal; the only `psq` pairs are the `qr0` spills.
pub unsafe fn fn_80ad0960(this: usize) {
    let base_x = read_f32(this + 0xAC) + read_f32(this + 0x164);
    let base_y = read_f32(this + 0xB0) + read_f32(this + 0x168);
    let dz = read_f32(this + 0x16C);
    let layer = platform::read_u8(this + 0x38F) as u32;

    let forward_bits = w132_call_ffu(W132_FN_80070BA0, base_x + dz, base_y, layer);
    let forward_code = w132_call_ffu(W132_FN_80070BF0, base_x + dz, base_y, layer) as u8;
    let backward_bits = w132_call_ffu(W132_FN_80070BA0, base_x - dz, base_y, layer);
    let backward_code = w132_call_ffu(W132_FN_80070BF0, base_x - dz, base_y, layer) as u8;

    let hit = (forward_bits & 0x400 != 0 && forward_code >= 2)
        || (backward_bits & 0x400 != 0 && backward_code >= 2);
    if hit {
        if platform::read_u8(this + 0x391) == 0 {
            platform::write_u8(this + 0x1E7, 1);
        } else {
            platform::write_u8(this + 0x1E7, 2);
        }
    } else {
        platform::write_u8(this + 0x1E7, 3);
    }
}

/// Allocating constructor of the `0xA18`-byte `nokonokoA` actor.
///
/// # Original
/// - Ghidra: `FUN_80acf800` at `0x80ACF800` (272 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf800_FUN_80acf800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Builds the class word at `+0x60`, the model holder at `+0x7DC`, the two
/// animation holders at `+0x7FC`/`+0x83C`, the clip pair at `+0x878`, the
/// callback member at `+0x8D8` (its class word is installed and its `+0x98`
/// slot dispatched) and the `+0xA10`/`+0xA14` back-pointer pair.
///
/// # Safety
/// The class words and vtable at `0x8032989C` must be live REL data.
///
/// # Confidence
/// high - the allocation size, all sixteen stores, the three holder builders
/// and the single slot dispatch are literal; the base constructor receives the
/// still-live `r3`, which Ghidra prints as a zero-argument call.
pub unsafe fn fn_80acf800() -> usize {
    let actor = call1(W134_FN_801628C0, 0xA18) as usize;
    if actor == 0 {
        return 0;
    }

    let _ = call1(W134_FN_80037EF0, actor as u32);
    platform::write_u32(actor + 0x60, crate::platform::rel(W134_VT_80B5B10C));
    let _ = call1(W134_FN_80069020, (actor + 0x7DC) as u32);
    platform::write_u32(actor + 0x7F8, 0);
    let _ = call1(W134_FN_80169CD0, (actor + 0x7FC) as u32);
    let _ = call1(W134_FN_80168D10, (actor + 0x83C) as u32);
    platform::write_u32(actor + 0x83C, crate::platform::rel(W134_VT_80B330E0));

    platform::write_u32(actor + 0x874, 0);
    platform::write_u32(actor + 0x878, W134_WORD_803295D8);
    platform::write_u32(actor + 0x87C, 0);
    platform::write_u32(actor + 0x880, 0);
    let _ = call1(W134_FN_8016A5E0, (actor + 0x884) as u32);

    // observed: `+0x878` is written twice; the first word is observable to the
    // `+0x884` constructor above.
    platform::write_u32(actor + 0x878, W134_WORD_80329548);
    platform::write_u32(actor + 0x8A0, 0);
    let _ = call1(W134_FN_802D7AA0, (actor + 0x8D8) as u32);

    platform::write_u32(actor + 0x9EC, 0);
    platform::write_u32(actor + 0x9F0, 0);
    platform::write_u8(actor + 0x9F4, 0);
    platform::write_u8(actor + 0x9F5, 0);
    platform::write_u32(actor + 0x9F8, 0);
    platform::write_u32(actor + 0x9FC, 0);
    platform::write_u32(actor + 0x8D8, W134_WORD_8032989C);
    w131_vt(actor + 0x8D8, 0x98);

    platform::write_u32(actor + 0xA10, crate::platform::rel(W134_WORD_80B5B440));
    platform::write_u32(actor + 0xA14, actor as u32);
    actor
}

/// Deleting thunk of the `nokonokoA` actor: release, then optionally free.
///
/// # Original
/// - Ghidra: `FUN_80acf910` at `0x80ACF910` (64 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf910_FUN_80acf910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object, or `0`.
/// - `flag`: only a positive value frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x802B9280(this)` when `this != 0 && flag > 0`.
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the two guards and the single call are the whole body.
pub unsafe fn fn_80acf910(this: u32, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        let _ = call1(W134_FN_802B9280, this);
    }
    this
}

/// Spawn initialiser of the `nokonokoA` actor: model, animation and collision
/// record.
///
/// # Original
/// - Ghidra: `FUN_80acf950` at `0x80ACF950` (720 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acf950_FUN_80acf950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the new actor; bit 0 of `+4` selects the shell variant, bit 16
///   seeds `+0x391`, bits 14-15 select the `z` table entry.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Binds the model (via [`fn_80acfc20`]), loads the shell nodes, writes the
/// `+0xD0..+0xE4` and `+0x318..+0x324` extent words, seeds the position copies
/// at `+0x8AC`, installs the `+0x5F0` collision record and registers the area at
/// `+0x148`, writes the `+0x8C4` phase from the shared 4-bit counter, dispatches
/// the class `+0x320` slot and commits the `0x8006D090` block.
///
/// # Safety
/// The actor must be a live instance and the two `main.dol` tables
/// (`0x8042BB18`, `0x8042BB20`) must be mapped; `0x80429D40` must be live.
///
/// # Confidence
/// medium - every store, constant and call is literal, but the `0x8042BB18`
/// byte and the `0x8042BB20` float are read at run time instead of transcribed,
/// and the `0x802DCD68`/`0x802DCDB4` pair are the `_savegpr`/`_restgpr` helpers
/// that preserve `r3`.
pub unsafe fn fn_80acf950(this: usize) -> u32 {
    let spawn = platform::read_u32(this + 4);
    let variant = spawn & 1;
    platform::write_u8(this + 0x8AA, variant as u8);

    platform::in_frame(crate::platform::rel(0x80AC_FC20u32), || fn_80acfc20(this));

    // observed: `2^52` idiom for `(f32)variant`, then `fsubs` into `f1`.
    let variant_f = (f64::from_bits(0x4330_0000_0000_0000 | variant as u64)
        - read_f64(crate::platform::rel(W134_DAT_80B30838))) as f32;
    let _ = w130_call6_f64(
        W134_FN_800381B0,
        variant_f as f64,
        this as u32,
        crate::platform::rel(W134_STR_NOKONOKO_A),
        crate::platform::rel(W134_STR_G3D_NOKONOKO_A),
        crate::platform::rel(W134_STR_NOKONOKO_SHELL),
        crate::platform::rel(W134_STR_TNOKONOKO_SHELL),
    );

    let one = read_f32(crate::platform::rel(W134_DAT_80B30820));
    let zero = read_f32(crate::platform::rel(W134_DAT_80B30824));
    let eight = read_f32(crate::platform::rel(W134_DAT_80B30828));
    let sixteen = read_f32(crate::platform::rel(W134_DAT_80B3082C));
    let twenty_eight = read_f32(crate::platform::rel(W134_DAT_80B30830));
    let thirty_two = read_f32(crate::platform::rel(W134_DAT_80B30834));

    write_f32(this + 0xDC, one);
    write_f32(this + 0xE0, one);
    write_f32(this + 0xE4, one);
    write_f32(this + 0xD0, zero);
    write_f32(this + 0xD4, eight);
    write_f32(this + 0xD8, zero);
    write_f32(this + 0x320, zero);
    write_f32(this + 0x324, sixteen);
    write_f32(this + 0x318, twenty_eight);
    write_f32(this + 0x31C, thirty_two);

    let _ = call2(W134_FN_8016A000, (this + 0x7FC) as u32, (this + 0xA10) as u32);
    let _ = call1(W134_FN_80065CB0, this as u32);

    let side = call2(W134_FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    // observed: `+4` is re-read here and again for the `z` index below.
    let other = ((platform::read_u32(this + 4) >> 16) & 1) as u8;
    let yaw = platform::read_u16(crate::platform::rel(W134_TABLE_80B3081C) + 2 * side as usize);
    // observed: `lfsx` of the per-spawn `z`, index `(spawn >> 14) & 4`.
    let z_index = (platform::read_u32(this + 4) >> 14) & 4;
    let z = read_f32(W134_TABLE_8042BB20 + z_index as usize);

    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let old_z = read_f32(this + 0xB4);

    platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) | 0x1_0000);
    platform::write_u8(this + 0x348, side);
    platform::write_u8(this + 0x391, other);
    platform::write_u16(this + 0x102, yaw);
    write_f32(this + 0x8AC, x);
    write_f32(this + 0x8B0, y);
    write_f32(this + 0x8B4, old_z);
    write_f32(this + 0xB4, z);

    let _ = call3(W134_FN_80166F40, (this + 0x878) as u32, 1, 0);
    let _ = call3_f64(
        W134_FN_80169F80,
        zero as f64,
        (this + 0x7FC) as u32,
        (this + 0x878) as u32,
    );
    let _ = call3_f64(W134_FN_80166EF0, variant_f as f64, (this + 0x878) as u32, 0);
    let _ = call3_f64(W134_FN_80166F10, zero as f64, (this + 0x878) as u32, 0);

    // observed: the store order of the two records is not ascending.
    platform::write_u32(this + 0x614, 0);
    platform::write_u32(this + 0x618, 0);
    platform::write_u32(this + 0x61C, 0xC000);
    platform::write_u32(this + 0x630, 1);
    platform::write_u32(this + 0x634, 0x6000);
    platform::write_u32(this + 0x638, 0x9000);
    platform::write_u32(this + 0x63C, 0x6000);
    platform::write_u32(this + 0x620, 1);
    platform::write_u32(this + 0x624, 0xC000);
    platform::write_u32(this + 0x628, 0x4000);
    platform::write_u32(this + 0x62C, 0);

    write_f32(this + 0x5F0, read_f32(crate::platform::rel(W134_DAT_80B307E8)));
    write_f32(this + 0x5F4, read_f32(crate::platform::rel(W134_DAT_80B307EC)));
    write_f32(this + 0x5F8, read_f32(crate::platform::rel(W134_DAT_80B307F0)));
    write_f32(this + 0x5FC, read_f32(crate::platform::rel(W134_DAT_80B307F4)));
    platform::write_u8(this + 0x600, 3);
    platform::write_u8(this + 0x601, 0);
    platform::write_u32(this + 0x604, 0x4F);
    platform::write_u32(this + 0x608, 0xFFBA_FFFE);
    platform::write_u16(this + 0x60C, 0);
    platform::write_u32(this + 0x610, platform::read_u32(crate::platform::rel(W134_WORD_80B30808)));

    let kind = platform::read_u8(W134_TABLE_8042BB18 + other as usize) as u32;
    let _ = call4(
        W134_FN_8008C440,
        (this + 0x148) as u32,
        this as u32,
        (this + 0x5F0) as u32,
        kind,
    );
    let _ = call1(W134_FN_8008C330, (this + 0x148) as u32);

    // observed: `oris r0,r0,0x8000` + `lfd` - the same `2^52 + 2^31` idiom on
    // the shared 4-bit effect counter.
    let effect_mgr = platform::read_u32(W134_PTR_80429D40) as usize;
    let counter = platform::read_u32(effect_mgr + 0x28);
    let phase = (f64::from_bits(0x4330_0000_0000_0000 | (counter | 0x8000_0000) as u64)
        - read_f64(crate::platform::rel(W134_DAT_80B30840))) as f32;
    write_f32(this + 0x8C4, sixteen * phase);
    let effect_mgr = platform::read_u32(W134_PTR_80429D40) as usize;
    platform::write_u32(
        effect_mgr + 0x28,
        platform::read_u32(effect_mgr + 0x28).wrapping_add(1) & 0xF,
    );

    let _ = w134_class_slot1(this, 0x320);
    let _ = call5(
        W134_FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    write_f32(this + 0x238, read_f32(this + 0xAC));
    1
}

/// Binds the `nokonokoA` model, its `walkA` clip and its shell clip pair.
///
/// # Original
/// - Ghidra: `FUN_80acfc20` at `0x80ACFC20` (332 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acfc20_FUN_80acfc20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7DC` is the model holder, `+0x7F8` the model,
///   `+0x7FC` the record, `+0x83C` the clip pair, `+0x878` the second clip
///   holder, `+0x874` its animation word.
///
/// # Side effects
/// Resets the holder, loads `g3d/nokonokoA.brres`, binds the `0x23`-byte
/// record, attaches `walkA`, builds the material animation and the second clip
/// pair, dispatches the class `+0x324` slot, finishes the holder and commits
/// `0x80166BD0`.
///
/// # Safety
/// The actor and the archive at `0x8042A038` must be live.
///
/// # Confidence
/// high - the two record sizes (`0x23` and the `0x80166830` blend `1`), all
/// three name lookups, the store order and the seven calls are literal.
pub unsafe fn fn_80acfc20(this: usize) {
    let _ = call5(
        W134_FN_800690C0,
        (this + 0x7DC) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W134_WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        W134_FN_800DF180,
        platform::read_u32(W134_PTR_8042A038) + 4,
        crate::platform::rel(W134_STR_NOKONOKO_A),
        crate::platform::rel(W134_STR_G3D_NOKONOKO_A),
    );
    platform::write_u32(this + 0x7F8, model);

    let mut node = crate::platform::GuestLocal::new( call2(W134_FN_80239E30, (this + 0x7F8) as u32, crate::platform::rel(W134_STR_NOKONOKO_A)));
    let _ = call6(
        W134_FN_80169D90,
        (this + 0x7FC) as u32,
        ((node.as_ptr() as *const u32)) as u32,
        (this + 0x7DC) as u32,
        0x23,
        1,
        0,
    );
    let _ = call1(W134_FN_80064BD0, (this + 0x7FC) as u32);

    let mut anim = crate::platform::GuestLocal::new( call2(W134_FN_8023A0B0, (this + 0x7F8) as u32, crate::platform::rel(W134_STR_WALK_A)));
    let _ = call5(
        W134_FN_801650D0,
        (this + 0x83C) as u32,
        ((node.as_ptr() as *const u32)) as u32,
        ((anim.as_ptr() as *const u32)) as u32,
        (this + 0x7DC) as u32,
        0,
    );

    let mut shell = crate::platform::GuestLocal::new( call2(W134_FN_8023A200, (this + 0x7F8) as u32, crate::platform::rel(W134_STR_NOKONOKO_A)));
    platform::write_u32(this + 0x874, *shell);
    let _ = call6(
        W134_FN_80166830,
        (this + 0x878) as u32,
        ((node.as_ptr() as *const u32)) as u32,
        ((shell.as_mut_ptr() as *mut u32)) as u32,
        (this + 0x7DC) as u32,
        0,
        1,
    );

    let _ = w134_class_slot1(this, 0x324);
    let _ = call1(W134_FN_800690E0, (this + 0x7DC) as u32);

    let mut clip = crate::platform::GuestLocal::new( platform::read_u32(this + 0x874));
    let _ = call5(
        W134_FN_80166BD0,
        (this + 0x878) as u32,
        (this + 0x7FC) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        0,
        1,
    );
}

/// Chooses the learner's controller mode from the three key masks.
///
/// # Original
/// - Ghidra: `FUN_80acfe60` at `0x80ACFE60` (220 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80acfe60_FUN_80acfe60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x60` is the class vtable, slots `+0x314` and
///   `+0x318` are the arming test and the mode setter.
///
/// # Returns
/// `0` when the scene query fails, otherwise `1`.
///
/// # Side effects
/// Dispatches `+0x314`, then `+0x318` with `0`, `1` or `2` depending on which of
/// the keys `2`, `4`, `8` is held (highest priority first).
///
/// # Safety
/// The class vtable and the input system must be live.
///
/// # Confidence
/// high - the nested three-way ladder and its modes are literal; the two
/// zero-argument exports (`0x80095240`, `0x8006A200`) are called with the
/// still-live `r3`/`r4` in the stream.
pub unsafe fn fn_80acfe60(this: usize) -> u32 {
    if call1(W134_FN_80095240, this as u32) == 0 {
        return 0;
    }
    if w134_class_slot1(this, 0x314) == 0 {
        return 1;
    }
    if call1(W134_FN_8006A200, 2) != 0 {
        let _ = w134_class_slot2(this, 0x318, 0);
    } else if call1(W134_FN_8006A200, 4) != 0 {
        let _ = w134_class_slot2(this, 0x318, 1);
    } else if call1(W134_FN_8006A200, 8) != 0 {
        let _ = w134_class_slot2(this, 0x318, 2);
    }
    1
}

// --- 122a. `docs/SPEC_WAVE139_ENEMIES.md` ranks 1-12 ------------------------

/// Side-steps the `+0x8A8` angle toward the side's Ã‚±30Ã‚° bound.
///
/// `+0x348` is the two-valued side byte; the target pair is the shipped
/// `{-5461, +5461}` (`0x1555` = 30Ã‚° in 16-bit turn units) and the step is
/// `0x400` (5.625Ã‚° per frame).
///
/// # Original
/// - Ghidra: `FUN_80ad0a90` at `0x80AD0A90` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ad0a90_FUN_80ad0a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side index and `+0x8A8` the `i16`
///   destination angle.
///
/// # Returns
/// The callee's arrival flag: `1` when `+0x8A8` reached the target, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F4F0(this + 0x8A8, target, 0x400)`, which rewrites
/// the angle field.
///
/// # Safety
/// The actor must be live. The side byte is not bounds-checked: the shipped
/// `lhax` allows `0..255`, so a synthetic actor with a larger byte reads
/// deterministically into the following float block, as the original does.
///
/// # Confidence
/// high - all eight words are decoded from the ELF, the tail target is the
/// module-0 import addend `0x8015F4F0`, and the sibling at `0x80AE2530` uses
/// the same shape with `{-16384, +16384}` and a `0x1000` step.
pub unsafe fn fn_80ad0a90(this: usize) -> u32 {
    let side = platform::read_u8(this + 0x348) as usize;
    // observed: `lhax r4,r4,r0` with r4 = 2 * side reads the s16 table entry.
    let target = read_i16(crate::platform::rel(W140_TABLE_80B30850) + side * 2) as i32;
    call3(
        W140_FN_8015F4F0,
        (this + 0x8A8) as u32,
        target as u32,
        0x400,
    )
}
