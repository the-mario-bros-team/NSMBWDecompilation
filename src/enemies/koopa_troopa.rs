//! `daEnNoko_c`: 11 functions.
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
        fn_80ad0e40(
            read_f32(crate::platform::rel(DAT_80B30820)) as f64,
            this,
            crate::platform::rel(STR_WALK_A) as u32,
            0,
        );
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
    let distance = fn_80ad0e00(this);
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
        if platform::read_u8(this + 0x8AA) == 1 && fn_80ad0f20(this) == 0 {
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

    if fn_80ad0e00(this).abs() < read_f32(crate::platform::rel(DAT_80B30894)) {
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
    fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B30820)) as f64,
        this,
        crate::platform::rel(STR_WALK_A) as u32,
        0,
    );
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
    fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B30898)) as f64,
        this,
        platform::read_u32(crate::platform::rel(PTR_BGM_WALK_A) + index * 4),
        1,
    );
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
    fn_80ad0e40(
        read_f32(crate::platform::rel(DAT_80B3086C)) as f64,
        this,
        crate::platform::rel(STR_WALK_A) as u32,
        1,
    );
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
