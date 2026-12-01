//! `daEnPata_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `wing_pata` state `4`: bind `flyA` and `wing_pata`, then pick a
/// spawn speed.
///
/// The two binders run at frame `1.0`, the state word `+0x77C` becomes `4`,
/// and bit 8 of the actor flag word at `+0x4` selects the direction: off it
/// keeps the side byte and sets the `0x20` timer with a positive speed, on it
/// the speed is zeroed and the `0x80` timer armed. Both write the per-side
/// speed from `0x80B30D60` into `+0x118`.
///
/// # Original
/// - Ghidra: `FUN_80ae25e0` at `0x80AE25E0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae25e0_FUN_80ae25e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, side `+0xA94`, timer
///   `+0xA96`, speeds `+0xEC`/`+0x118`, phase `+0x360`.
///
/// # Side effects
/// Binds both clips and writes the state, timer and speeds.
///
/// # Safety
/// `this` must be live with both holders and the clip/model pointers bound.
///
/// # Confidence
/// medium - every store and table is literal; the role of bit 8 of `+0x4` is
/// inferred as the reversed-spawn direction.
pub unsafe fn fn_80ae25e0(this: usize) {
    fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
    fn_80ae2570(
        read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
        this,
        crate::platform::rel(W89_STR_WING_PATA) as u32,
        0,
    );
    platform::write_u32(this + 0x77C, 4);

    let side = platform::read_u8(this + 0xA94) as usize;
    if (platform::read_u32(this + 4) >> 8) & 1 == 0 {
        let speed = read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4 * side);
        platform::write_u16(this + 0xA96, 0x20);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(speed);
        crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(speed);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    } else {
        let speed = read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4 * side);
        platform::write_u16(this + 0xA96, 0x80);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W89_F32_ZERO)));
        crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(speed);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    }
}

/// `wing_pata` phase machine: `1` decelerate, `2` settle, `3` wait for the
/// controller.
///
/// Both holders are stepped through slot `+0x1C` and the `+0xAA4` effect latch
/// is released once `0x80169020` reports the `+0x83C` clip finished. Phase `1`
/// calls [`fn_80ae23a0`], runs the base step `0x8006CD40` and counts `+0xA96`
/// down to phase `2`. Phase `2` calls [`fn_80ae2410`], runs the base step and
/// starts the `0x1E`-frame countdown at `+0x500` once the forward speed
/// reaches `0.0`, moving to phase `3`. Phase `3` returns to phase `1` with the
/// `0x80` timer as soon as the countdown expires.
///
/// # Original
/// - Ghidra: `FUN_80ae26c0` at `0x80AE26C0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae26c0_FUN_80ae26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0x7FC`/`+0xA1C`/`+0x83C`, latch
///   `+0xAA4`, timer `+0xA96`, countdown `+0x500`, phase `+0x360`.
///
/// # Side effects
/// Releases the latch, steps both holders and rewrites `+0x360`/`+0xA96`/
/// `+0x500`.
///
/// # Safety
/// `this` must be live with all holders bound.
///
/// # Confidence
/// high - the three phases, the timers and the latch release are literal.
pub unsafe fn fn_80ae26c0(this: usize) {
    invoke_slot(this + 0x7FC, 0x1C);
    invoke_slot(this + 0xA1C, 0x1C);

    if platform::read_u32(this + 0xAA4) != 0
        && call1(FN_80169020, (this + 0x83C) as u32) != 0
    {
        fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
        platform::write_u32(this + 0xAA4, 0);
    }

    let phase = crate::game::layouts::DActor::at(this as usize).action_state();
    if phase == 1 {
        fn_80ae23a0(this);
        call1(FN_8006CD40, this as u32);
        let timer = read_i16(this + 0xA96) - 1;
        platform::write_u16(this + 0xA96, timer as u16);
        if timer < 1 {
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if phase == 2 {
        fn_80ae2410(this);
        call1(FN_8006CD40, this as u32);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() == read_f32(crate::platform::rel(W89_F32_ZERO)) {
            crate::game::layouts::DEn::at(this as usize).set_timer_0(0x1E);
            crate::game::layouts::DActor::at(this as usize).set_action_state(3);
        }
    } else if phase == 3 && (crate::game::layouts::DEn::at(this as usize).timer_0() as i16) == 0 {
        platform::write_u16(this + 0xA96, 0x80);
        let side = platform::read_u8(this + 0xA94) ^ 1;
        platform::write_u8(this + 0xA94, side);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    }
}

/// Enters the `wing_pata` state `3`: bind both clips, then reverse the side.
///
/// The two binders run at frame `1.0`, `+0x77C` becomes `3`, and bit 8 of the
/// actor flag word at `+0x4` again selects the direction. In the reversed case
/// the side byte `+0xA94` and the class side byte `+0x348` are flipped and the
/// `0x80` timer is armed; both branches zero `+0xEC`. Finally the second
/// halfword of the rotation triple (`+0x102`) is loaded from the per-side
/// angle table at `0x80B3081C`.
///
/// # Original
/// - Ghidra: `FUN_80ae2800` at `0x80AE2800` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2800_FUN_80ae2800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, side `+0xA94`/`+0x348`,
///   timer `+0xA96`, speeds `+0xE8`/`+0xF4`, angle `+0x102`, phase `+0x360`.
///
/// # Side effects
/// Binds both clips, flips the side and writes the timer, speeds and angle.
///
/// # Safety
/// `this` must be live with both holders and the clip/model pointers bound.
///
/// # Confidence
/// medium - the tables, the flip and every store are literal; the role of bit
/// 8 of `+0x4` is inferred as the reversed-spawn direction.
pub unsafe fn fn_80ae2800(this: usize) {
    fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
    fn_80ae2570(
        read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
        this,
        crate::platform::rel(W89_STR_WING_PATA) as u32,
        0,
    );
    platform::write_u32(this + 0x77C, 3);

    if (platform::read_u32(this + 4) >> 8) & 1 == 0 {
        let side = platform::read_u8(this + 0xA94) as usize;
        let speed = read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4 * side);
        platform::write_u16(this + 0xA96, 0x20);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    } else {
        let side = (platform::read_u8(this + 0xA94) ^ 1) as usize;
        platform::write_u8(this + 0xA94, side as u8);
        crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);
        let speed = read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4 * side);
        platform::write_u16(this + 0xA96, 0x80);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W89_F32_ZERO)));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W89_F32_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(crate::platform::rel(W89_SIDE_ANGLE) + 2 * platform::read_u8(this + 0xA94) as usize)) as i16);
}

/// `wing_pata` phase machine with the angle step folded in.
///
/// Both holders are stepped, the un-translated angle/height step
/// [`W89_FN_80AE2250`] runs, the `+0xAA4` latch is released once the `+0x83C`
/// clip finishes, and the phase word `+0x360` then drives [`fn_80ae22c0`] /
/// [`fn_80ae2330`] exactly as [`fn_80ae26c0`] does. Phase `2` additionally
/// flips the side bytes `+0xA94`/`+0x348` when the lateral speed reaches
/// `0.0`; phase `3` waits for class slot `+0x2E4` before returning to `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae2910` at `0x80AE2910` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2910_FUN_80ae2910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0x7FC`/`+0xA1C`/`+0x83C`, latch
///   `+0xAA4`, timer `+0xA96`, phase `+0x360`, side `+0xA94`.
///
/// # Side effects
/// Releases the latch, steps both holders, and rewrites the phase, timer and
/// side bytes.
///
/// # Safety
/// `this` must be live with all holders bound and class slot `+0x2E4`
/// callable.
///
/// # Confidence
/// medium - every call and store is literal; `0x80AE2250` is not translated
/// (it is `GQR`-scaled), so its effect on `+0xB0`/`+0xAA8` is not reproduced.
pub unsafe fn fn_80ae2910(this: usize) {
    invoke_slot(this + 0x7FC, 0x1C);
    invoke_slot(this + 0xA1C, 0x1C);
    call1(crate::platform::rel(W89_FN_80AE2250), this as u32);

    if platform::read_u32(this + 0xAA4) != 0
        && call1(FN_80169020, (this + 0x83C) as u32) != 0
    {
        fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
        platform::write_u32(this + 0xAA4, 0);
    }

    let phase = crate::game::layouts::DActor::at(this as usize).action_state();
    if phase == 1 {
        fn_80ae22c0(this);
        call1(FN_8006CD40, this as u32);
        let timer = read_i16(this + 0xA96) - 1;
        platform::write_u16(this + 0xA96, timer as u16);
        if timer < 1 {
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if phase == 2 {
        fn_80ae2330(this);
        call1(FN_8006CD40, this as u32);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() == read_f32(crate::platform::rel(W89_F32_ZERO)) {
            crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            let side = platform::read_u8(this + 0xA94) ^ 1;
            platform::write_u8(this + 0xA94, side);
            crate::game::layouts::DActor::at(this as usize).set_facing(side);
        }
    } else if phase == 3 && w89_class_slot(this, 0x2E4) != 0 {
        platform::write_u16(this + 0xA96, 0x80);
        crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    }
}

/// Enters the `wing_pata` state `2`: dive, with both clips rebound.
///
/// When the controller's `+0x2C` list reports the record `0x80B76F90` through
/// slot `+0x18`, both the `flyA` and the `wing_pata` clips are rebound. The
/// state word becomes `2`, the lateral speed `+0xE8` is taken from the
/// per-side table `0x80B30DB8` through the class side byte `+0x348`, and
/// `+0x114`, `+0xF8` and `+0x168` are seeded with `-0.140625`, `-4.0` and
/// `8.0`.
///
/// # Original
/// - Ghidra: `FUN_80ae2a70` at `0x80AE2A70` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2a70_FUN_80ae2a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; controller `+0x394`, state `+0x77C`, side
///   `+0x348`, speeds `+0xE8`/`+0xF8`/`+0x114`/`+0x168`.
///
/// # Side effects
/// May rebind both clips and writes five motion fields.
///
/// # Safety
/// `this` must be live and the controller list callable.
///
/// # Confidence
/// medium - every table and store is literal; the `0x80B76F90` record is
/// identified only by address.
pub unsafe fn fn_80ae2a70(this: usize) {
    let node = controller_slot(this + 0x394, 0x2C);
    if object_has_name(node, crate::platform::rel(W89_STATE_B), 0x18) != 0 {
        fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
        fn_80ae2570(
            read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
            this,
            crate::platform::rel(W89_STR_WING_PATA) as u32,
            0,
        );
    }
    platform::write_u32(this + 0x77C, 2);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B3_0DC0))); // -0.140625
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W89_SIDE_OFFSET) + 4 * side));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(0x80B3_0DC4))); // -4.0
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(read_f32(crate::platform::rel(0x80B3_0D88))); // 8.0
}

/// `wing_pata` landing/walk step: ground probe plus collision dispatch.
///
/// Both holders are stepped, then the six standard base steps run
/// (`0x8006CDE0` position, `0x800955F0`, `0x80097170` matrix, `0x80096F60`,
/// `0x8006EF40` collision, `0x80097050`). A positive ground probe
/// (`0x80070CB0` on `+0x1EC`) raises the landing smoke [`fn_80ad1010`] and
/// seeds `+0xEC` with `3.5625`. The `+0xAA4` latch is released as elsewhere.
/// Collision bits `0x3C000000` of `+0x274` zero the forward speed; the side
/// band `0x15 << +0x348` either switches to the `0x80B76F90` record and
/// releases the controller when the `+0xA9A` countdown is spent, or snaps the
/// current height to `+0xB8`.
///
/// # Original
/// - Ghidra: `FUN_80ae2b50` at `0x80AE2B50` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2b50_FUN_80ae2b50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders, ground probe `+0x1EC`, collision
///   mask `+0x274`, height `+0xAC`, side `+0x348`, countdown `+0xA9A`.
///
/// # Side effects
/// Steps the holders and base systems, may raise the landing smoke and may
/// change state.
///
/// # Safety
/// `this` must be live with all holders, the collision record and the ground
/// probe initialised.
///
/// # Confidence
/// medium - every call, mask and store is literal; the individual base steps
/// are identified only by address, and `+0xB8` is read as the snapped height
/// from its use.
pub unsafe fn fn_80ae2b50(this: usize) {
    invoke_slot(this + 0x7FC, 0x1C);
    invoke_slot(this + 0xA1C, 0x1C);

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
        this as u32,
        (this + 0xAC) as u32,
    );
    call1(FN_80096F60, this as u32);
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        fn_80ad1010(this);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_0DA0))); // 3.5625
    }
    if platform::read_u32(this + 0xAA4) != 0
        && call1(FN_80169020, (this + 0x83C) as u32) != 0
    {
        fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
        platform::write_u32(this + 0xAA4, 0);
    }

    let mask = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if (mask & 0x3C00_0000) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W89_F32_ZERO)));
    }
    if (mask & (0x15u32 << crate::game::layouts::DActor::at(this as usize).facing())) != 0 {
        if read_i16(this + 0xA9A) < 1 {
            switch_state(this, crate::platform::rel(W89_STATE_B));
            invoke_slot(this + 0x394, 0x1C);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
        }
    }
}

/// `wing_pata` idle step: same base stack as [`fn_80ae2b50`] without the
/// landing smoke.
///
/// The extra `0x8006CD90` step runs before `0x8006CDE0`. A positive ground
/// probe still seeds `+0xEC` with `3.5625`, collision bits `0x3C000000` zero
/// it, and the side band `0x15 << +0x348` either switches to the `0x80B76F50`
/// record or flips the side byte and mirrors the lateral speed `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_80ae2d00` at `0x80AE2D00` (376 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2d00_FUN_80ae2d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders, ground probe `+0x1EC`, collision
///   mask `+0x274`, speeds `+0xE8`/`+0xEC`, side `+0x348`.
///
/// # Side effects
/// Steps the holders and base systems, may change state or reverse the side.
///
/// # Safety
/// `this` must be live with all holders, the collision record and the ground
/// probe initialised.
///
/// # Confidence
/// medium - every call, mask and store is literal; the individual base steps
/// are identified only by address.
pub unsafe fn fn_80ae2d00(this: usize) {
    invoke_slot(this + 0x7FC, 0x1C);
    invoke_slot(this + 0xA1C, 0x1C);

    if platform::read_u32(this + 0xAA4) != 0
        && call1(FN_80169020, (this + 0x83C) as u32) != 0
    {
        fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0);
        platform::write_u32(this + 0xAA4, 0);
    }

    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);
    call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    call1(FN_80097050, this as u32);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_0DA0))); // 3.5625
    }
    let mask = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if (mask & 0x3C00_0000) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W89_F32_ZERO)));
    }
    if (mask & (0x15u32 << crate::game::layouts::DActor::at(this as usize).facing())) == 0 {
        if w89_class_slot(this, 0x2E4) != 0 {
            switch_state(this, crate::platform::rel(W89_STATE_A));
            invoke_slot(this + 0x394, 0x1C);
        }
    } else {
        let side = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(side);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
}
