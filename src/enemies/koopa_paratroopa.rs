//! `daEnPata_c`: 23 functions.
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
    platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
    platform::in_frame(crate::platform::rel(0x80AE_2570u32), || fn_80ae2570(
        read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
        this,
        crate::platform::rel(W89_STR_WING_PATA) as u32,
        0,
    ));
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
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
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
    platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
    platform::in_frame(crate::platform::rel(0x80AE_2570u32), || fn_80ae2570(
        read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
        this,
        crate::platform::rel(W89_STR_WING_PATA) as u32,
        0,
    ));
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
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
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
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
        platform::in_frame(crate::platform::rel(0x80AE_2570u32), || fn_80ae2570(
            read_f32(crate::platform::rel(W89_F32_ONE)) as f64,
            this,
            crate::platform::rel(W89_STR_WING_PATA) as u32,
            0,
        ));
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
        platform::in_frame(crate::platform::rel(0x80AD_1010u32), || fn_80ad1010(this));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_0DA0))); // 3.5625
    }
    if platform::read_u32(this + 0xAA4) != 0
        && call1(FN_80169020, (this + 0x83C) as u32) != 0
    {
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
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
        platform::in_frame(crate::platform::rel(0x80AD_0E40u32), || fn_80ad0e40(read_f32(crate::platform::rel(W89_F32_ONE)) as f64, this, crate::platform::rel(W89_STR_FLYA) as u32, 0));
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


/// Registers the four `daEnPata_c` states: `UDfly` (up/down flight), `LRfly`
/// (left/right flight), `PataJ` (jump) and `PataJTurn` (jump turn). All use
/// vtable `0x80B6033C` and callback `0x80AE33C0`.
///
/// # Original
/// - Ghidra: `FUN_80ae3080` at `0x80AE3080` (824 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3080_FUN_80ae3080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four distinct `daEnPata_c::StateID_*` strings.
pub unsafe fn register_pata_states() {
    register_state(
        crate::platform::rel(0x80B7_6EC0),
        crate::platform::rel(0x80B7_6ED0),
        crate::platform::rel(0x80B6_02C8), // StateID_UDfly
        crate::platform::rel(0x80B6_033C),
        crate::platform::rel(0x80B6_0238),
        crate::platform::rel(0x80AE_33C0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_6F00),
        crate::platform::rel(0x80B7_6F10),
        crate::platform::rel(0x80B6_02E4), // StateID_LRfly
        crate::platform::rel(0x80B6_033C),
        crate::platform::rel(0x80B6_025C),
        crate::platform::rel(0x80AE_33C0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_6F40),
        crate::platform::rel(0x80B7_6F50),
        crate::platform::rel(0x80B6_0300), // StateID_PataJ
        crate::platform::rel(0x80B6_033C),
        crate::platform::rel(0x80B6_0280),
        crate::platform::rel(0x80AE_33C0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_6F80),
        crate::platform::rel(0x80B7_6F90),
        crate::platform::rel(0x80B6_031C), // StateID_PataJTurn
        crate::platform::rel(0x80B6_033C),
        crate::platform::rel(0x80B6_02A4),
        crate::platform::rel(0x80AE_33C0),
        None,
    );
}

/// Allocating constructor of the `0xAB0`-byte `wing_pata` actor.
///
/// Allocates `0xAB0` bytes, runs the non-standard base constructor
/// `0x80037EF0`, installs the temporary vtable `0x80B5B10C`, then builds the
/// whole skeleton: model holder `+0x7DC`, a `0` word at `+0x7F8`, the
/// `+0x7FC` owner, the `0x80B330E0` animation holder at `+0x83C`, the
/// `0x8016A5E0` sub-object at `+0x884` with the temporary callback
/// `0x803295D8` replaced by `0x80329548`, the `0x802D7AA0` helper at `+0x8D8`
/// (vtable `0x8032989C`, slot `+0x98` invoked immediately), the second vtable
/// `0x80B5B440` and owner back-pointer at `+0xA10`/`+0xA14`, the final class
/// vtable `0x80B5FED4`, and a second pair of holders at `+0xA1C`/`+0xA5C`.
///
/// # Original
/// - Ghidra: `FUN_80ae15b0` at `0x80AE15B0` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae15b0_FUN_80ae15b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory, writes the whole construction skeleton and makes one
/// virtual call on the `+0x8D8` helper.
///
/// # Safety
/// The allocator, both base constructors and the helper vtables must be
/// callable; the object is only valid while those addresses hold the code the
/// REL shipped.
///
/// # Confidence
/// high - the size, every offset and both helper vtables are literal; the
/// `-0x7FCD6764` literal in the export is the `0x8032989C` vtable.
pub unsafe fn fn_80ae15b0() -> usize {
    let this = call1(FN_801628C0, 0xAB0) as usize;
    if this == 0 {
        return this;
    }
    call1(FN_80037EF0, this as u32);
    platform::write_u32(this + 0x60, crate::platform::rel(0x80B5_B10C));
    call1(FN_80069020, (this + 0x7DC) as u32);
    platform::write_u32(this + 0x7F8, 0);
    call1(FN_80169CD0, (this + 0x7FC) as u32);
    call1(FN_80168D10, (this + 0x83C) as u32);
    platform::write_u32(this + 0x83C, crate::platform::rel(0x80B3_30E0));
    platform::write_u32(this + 0x874, 0);
    platform::write_u32(this + 0x878, 0x8032_95D8);
    platform::write_u32(this + 0x87C, 0);
    platform::write_u32(this + 0x880, 0);
    call1(FN_8016A5E0, (this + 0x884) as u32);
    platform::write_u32(this + 0x878, 0x8032_9548);
    platform::write_u32(this + 0x8A0, 0);
    call1(FN_802D7AA0, (this + 0x8D8) as u32);
    platform::write_u32(this + 0x9EC, 0);
    platform::write_u32(this + 0x9F0, 0);
    platform::write_u8(this + 0x9F4, 0);
    platform::write_u8(this + 0x9F5, 0);
    platform::write_u32(this + 0x9F8, 0);
    platform::write_u32(this + 0x9FC, 0);

    platform::write_u32(this + 0x8D8, 0x8032_989C);
    let helper_vtable = platform::read_u32(this + 0x8D8) as usize;
    let helper_init = platform::read_u32(helper_vtable + 0x98) as usize;
    call1(helper_init, (this + 0x8D8) as u32);

    platform::write_u32(this + 0xA10, crate::platform::rel(0x80B5_B440));
    platform::write_u32(this + 0xA14, this as u32);
    platform::write_u32(this + 0x60, crate::platform::rel(0x80B5_FED4));
    platform::write_u32(this + 0xA18, 0);
    call1(FN_80169CD0, (this + 0xA1C) as u32);
    call1(FN_80168D10, (this + 0xA5C) as u32);
    platform::write_u32(this + 0xA5C, crate::platform::rel(0x80B3_30E0));
    platform::write_u32(this + 0xAA0, 0);
    platform::write_u32(this + 0xAA4, 0);
    platform::write_u16(this + 0xAA8, 0);
    this
}

/// Base retire step plus the holder release once the actor is running.
///
/// `0x80AD0070` is the world-map base "retire" step; its export is printed
/// without arguments, but the receiver in `r3` is still this actor, because
/// the call is the first instruction of the body. When the state word
/// `+0x77C` is greater than `1`, the first animation holder `+0xA1C` is
/// released through its `+0x14` slot. The function reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80ae19b0` at `0x80AE19B0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae19b0_FUN_80ae19b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state word `+0x77C`, holder `+0xA1C`.
///
/// # Returns
/// `1`, the value the state machine expects from a handled step.
///
/// # Side effects
/// Runs the base retire step and may release one holder.
///
/// # Safety
/// `this` must be live and the `+0xA1C` holder's slot `+0x14` callable.
///
/// # Confidence
/// medium - the guard, the release and the return are literal; the base call
/// is printed without arguments, so its receiver is inferred from the register
/// it can only still hold at that point.
pub unsafe fn fn_80ae19b0(this: usize) -> u32 {
    platform::in_frame(crate::platform::rel(0x80AD_0070u32), || fn_80ad0070(this));
    if platform::read_i32(this + 0x77C) > 1 {
        invoke_slot(this + 0xA1C, 0x14);
    }
    1
}

/// Releases both `wing_pata` animation holders.
///
/// # Original
/// - Ghidra: `FUN_80ae1a00` at `0x80AE1A00` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1a00_FUN_80ae1a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; holders `+0xA5C` and `+0xA1C`.
///
/// # Side effects
/// Calls slot `+0x10` on `+0xA5C` and then on `+0xA1C`.
///
/// # Safety
/// Both holders must be live with a callable slot `+0x10`.
///
/// # Confidence
/// high - the two dispatches are the whole function.
pub unsafe fn fn_80ae1a00(this: usize) {
    invoke_slot(this + 0xA5C, 0x10);
    invoke_slot(this + 0xA1C, 0x10);
}

/// Rebuilds the `wing_pata` matrices from the `skl_root_shell` node.
///
/// `0x80AD0440` rebuilds the actor matrix; then, once the state word `+0x77C`
/// is above `1`, [`fn_80ae1cc0`] reads the `skl_root_shell` node frame, the
/// matrix holder `+0xA1C` is loaded with it (`0x8016A170`), scaled by the
/// `{1.0, 1.0, 1.0}` vector read from `0x80B30D98`, and committed with
/// `0x8016A1A0(holder, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80ae1a50` at `0x80AE1A50` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1a50_FUN_80ae1a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; state `+0x77C`, model `+0x7FC`, holder
///   `+0xA1C`.
///
/// # Side effects
/// Rewrites the actor matrix and the `+0xA1C` holder.
///
/// # Safety
/// `this` must be live and all three matrix helpers callable.
///
/// # Confidence
/// high - the vector, the three matrix calls and the state guard are literal.
pub unsafe fn fn_80ae1a50(this: usize) {
    platform::in_frame(crate::platform::rel(0x80AD_0440u32), || fn_80ad0440(this));
    if platform::read_i32(this + 0x77C) > 1 {
        let mut scratch = crate::platform::GuestLocal::new( [0u8; 52]);
        let scale = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(W89_F32_ONE)); 3]);
        platform::in_frame(crate::platform::rel(0x80AE_1CC0u32), || fn_80ae1cc0(this, scratch.as_mut_ptr() as usize));
        call2(
            FN_8016A170,
            (this + 0xA1C) as u32,
            scratch.as_mut_ptr() as u32,
        );
        call2(FN_8016A150, (this + 0xA1C) as u32, scale.as_ptr() as u32);
        call2(FN_8016A1A0, (this + 0xA1C) as u32, 0);
    }
}

/// Copies one `skl_root_shell` node frame into a caller buffer.
///
/// The model holder `+0x7FC` yields a node container with `0x80168400`; the
/// node named `skl_root_shell` is looked up with `0x8023B200` and its `+0xC`
/// frame word is handed to `0x80168180` together with the output buffer.
///
/// # Original
/// - Ghidra: `FUN_80ae1cc0` at `0x80AE1CC0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1cc0_FUN_80ae1cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; model holder `+0x7FC`.
/// * `out` - pointer to the 12-word matrix buffer the frame is read into.
///
/// # Side effects
/// Writes `out` and refreshes the holder's cached transform.
///
/// # Safety
/// `out` must point to at least 48 writable bytes and `this` must be live.
///
/// # Confidence
/// medium - the lookup and the frame read are literal, but the `+0xC` field is
/// only established as the node frame by the shape of its use.
pub unsafe fn fn_80ae1cc0(this: usize, out: usize) {
    let mut holder = crate::platform::GuestLocal::new( [call1(FN_80168400, (this + 0x7FC) as u32)]);
    let node = call2(
        0x8023_B200,
        holder.as_mut_ptr() as u32,
        crate::platform::rel(W89_STR_SKL_ROOT_SHELL) as u32,
    ) as usize;
    let frame = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    call3(FN_80168180, (this + 0x7FC) as u32, frame, out as u32);
}

/// Switches the `wing_pata` state when the controller names the right record.
///
/// The state object comes from controller slot `+0x28` and is compared
/// against the BSS record `0x80B76F90` through its `+0x14` name method. On a
/// match the class switches to the `0x80B76F50` record; otherwise the
/// `0x80AD07D0` turn helper runs.
///
/// # Original
/// - Ghidra: `FUN_80ae1d30` at `0x80AE1D30` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1d30_FUN_80ae1d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; controller `+0x394`, vtable `+0x60`.
///
/// # Side effects
/// May change the actor state or its facing.
///
/// # Safety
/// The controller, both state records and the class vtable must be valid.
///
/// # Confidence
/// medium - the dispatch chain is literal; the two BSS records are named only
/// by address because the export never prints their symbols.
pub unsafe fn fn_80ae1d30(this: usize) {
    let state = controller_slot(this + 0x394, 0x28);
    if object_has_name(state, crate::platform::rel(W89_STATE_B), 0x14) != 0 {
        switch_state(this, crate::platform::rel(W89_STATE_A));
    } else {
        platform::in_frame(crate::platform::rel(0x80AD_07D0u32), || fn_80ad07d0(this));
    }
}

/// Step the `+0xE8` lateral speed towards `-1.0` in the active direction.
///
/// With side byte `+0xA94` set the speed moves down by `0.015625` and clamps
/// at `-1.0`; otherwise it moves up and clamps at `+1.0`.
///
/// # Original
/// - Ghidra: `FUN_80ae22c0` at `0x80AE22C0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae22c0_FUN_80ae22c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xE8`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xE8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn fn_80ae22c0(this: usize) {
    let step = read_f32(crate::platform::rel(0x80B3_0DAC)); // 0.015625
    if platform::read_u8(this + 0xA94) != 0 {
        let value = read_f32(this + 0xE8) - step;
        write_f32(this + 0xE8, value);
        if value < read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4) {
            write_f32(this + 0xE8, read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4)); // -1.0
        }
        return;
    }
    let value = read_f32(this + 0xE8) + step;
    write_f32(this + 0xE8, value);
    if value > read_f32(crate::platform::rel(W89_SIDE_SPEED)) {
        write_f32(this + 0xE8, read_f32(crate::platform::rel(W89_SIDE_SPEED))); // +1.0
    }
}

/// Step the `+0xE8` lateral speed towards zero.
///
/// With side byte `+0xA94` set the speed moves up by `0.015625`, otherwise
/// down; both branches clamp at `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80ae2330` at `0x80AE2330` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2330_FUN_80ae2330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xE8`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xE8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn fn_80ae2330(this: usize) {
    let step = read_f32(crate::platform::rel(0x80B3_0DAC)); // 0.015625
    if platform::read_u8(this + 0xA94) != 0 {
        let value = read_f32(this + 0xE8) + step;
        write_f32(this + 0xE8, value);
        if value > read_f32(crate::platform::rel(W89_F32_ZERO)) {
            write_f32(this + 0xE8, read_f32(crate::platform::rel(W89_F32_ZERO)));
        }
        return;
    }
    let value = read_f32(this + 0xE8) - step;
    write_f32(this + 0xE8, value);
    if value < read_f32(crate::platform::rel(W89_F32_ZERO)) {
        write_f32(this + 0xE8, read_f32(crate::platform::rel(W89_F32_ZERO)));
    }
}

/// Step the `+0xEC` forward speed towards `-1.0` in the active direction.
///
/// Same shape as [`fn_80ae22c0`] but on the forward speed.
///
/// # Original
/// - Ghidra: `FUN_80ae23a0` at `0x80AE23A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae23a0_FUN_80ae23a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xEC`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn fn_80ae23a0(this: usize) {
    let step = read_f32(crate::platform::rel(0x80B3_0DAC)); // 0.015625
    if platform::read_u8(this + 0xA94) != 0 {
        let value = read_f32(this + 0xEC) - step;
        write_f32(this + 0xEC, value);
        if value < read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4) {
            write_f32(this + 0xEC, read_f32(crate::platform::rel(W89_SIDE_SPEED) + 4)); // -1.0
        }
        return;
    }
    let value = read_f32(this + 0xEC) + step;
    write_f32(this + 0xEC, value);
    if value > read_f32(crate::platform::rel(W89_SIDE_SPEED)) {
        write_f32(this + 0xEC, read_f32(crate::platform::rel(W89_SIDE_SPEED))); // +1.0
    }
}

/// Step the `+0xEC` forward speed towards zero.
///
/// Same shape as [`fn_80ae2330`] but on the forward speed.
///
/// # Original
/// - Ghidra: `FUN_80ae2410` at `0x80AE2410` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2410_FUN_80ae2410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `wing_pata` actor; speed `+0xEC`, side `+0xA94`.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both branches, the step and the two clamps are literal.
pub unsafe fn fn_80ae2410(this: usize) {
    let step = read_f32(crate::platform::rel(0x80B3_0DAC)); // 0.015625
    if platform::read_u8(this + 0xA94) != 0 {
        let value = read_f32(this + 0xEC) + step;
        write_f32(this + 0xEC, value);
        if value > read_f32(crate::platform::rel(W89_F32_ZERO)) {
            write_f32(this + 0xEC, read_f32(crate::platform::rel(W89_F32_ZERO)));
        }
        return;
    }
    let value = read_f32(this + 0xEC) - step;
    write_f32(this + 0xEC, value);
    if value < read_f32(crate::platform::rel(W89_F32_ZERO)) {
        write_f32(this + 0xEC, read_f32(crate::platform::rel(W89_F32_ZERO)));
    }
}

/// Binds a named clip to the `+0xA1C`/`+0xA5C` holder pair.
///
/// `0x8023A0B0` looks the clip up on the model whose pointer sits at
/// `+0xA18`, `0x801651F0` attaches it to the `+0xA1C` matrix together with the
/// caller flag, and `0x80169F80` applies the frame that arrives in `f1`.
///
/// # Original
/// - Ghidra: `FUN_80ae2570` at `0x80AE2570` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2570_FUN_80ae2570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - blend frame, printed as an `undefined8` (an `f64` in `f1`).
/// * `actor` - `wing_pata` actor; model `+0xA18`, holders `+0xA1C`/`+0xA5C`.
/// * `name` - the clip-name pointer the caller passes.
/// * `flag` - loop/play flag forwarded to `0x801651F0`.
///
/// # Side effects
/// Binds the clip and applies the frame.
///
/// # Safety
/// `actor` must be live and `name` must point to a valid clip name.
///
/// # Confidence
/// medium - the export prints `0x8023A0B0` with only the holder argument, but
/// the caller passes the clip-name pointer in this slot and the lookup cannot
/// work without it, so it is forwarded; that is the one inference here.
pub unsafe fn fn_80ae2570(frame: f64, actor: usize, name: u32, flag: u32) {
    let clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (actor + 0xA18) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0xA5C) as u32,
        (actor + 0xA1C) as u32,
        clip.as_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        frame,
        (actor + 0xA1C) as u32,
        (actor + 0xA5C) as u32,
    );
}

// ===========================================================================
// 85. Wave 104: the `0x80AE0000` bucket
//     (`0x80AE33C0..0x80AE4600` and `0x80AE6D70..0x80AE8F40`)
// ===========================================================================
//
// Two blocks that the earlier passes only reached at their edges.
//
// * `0x80AE3080` (`register_pata_fly_states`, already translated) registers the
//   four `daEnPata_c::StateID_UDfly` / `_LRfly` / `_PataJ` / `_PataJTurn`
//   records. The functions here are the pieces those records use: the shared
//   per-registration callback (`0x80AE33C0`), two deleting-destructor
//   forwarders, the `0x6C8`-byte `daEnPata_c` constructor with the
//   `g3d/poltergeist.brres` binder, the two-holder placement, the shared
//   expiring contact test, the player-box test and two state steps.
// * `0x80AEA530..0x80AEA8E0` is the state-descriptor skeleton that
//   `register_puku_states` (`0x80AE9990`, already translated) names in its
//   `daEnPuku_c` records: the registration callback (its death-record twin at
//   `0x80AEA590` is byte-identical and left out), four constant
//   producers (the extra callback words of `Ice`, `EatOut`, `DieOther` and
//   `DieFall`), the `+0x30` chain walker, the `:`-suffix name predicate and two
//   deleting-destructor forwarders.
// * `0x80AE6D70..0x80AE8F40` continues `daEnPuku_c` itself: the damage-record
//   step, the effect spawner, the attack pursuit pair and the
//   `WaterMove`/`LrSwim`/`LrTurnSwim`/`LrSrcSwim`/`EscapeSwim` steps of the
//   fifteen records registered at `0x80B771C0..0x80B7754C`.
//
// Every address here is a synthetic analysis address (base `0x80A00000`).

/// Shared per-registration callback of the four Pata fly states.
///
/// Calls `0x8015F800(state, 0)` on a non-null state and, only for a positive
/// mode, the extra dispose call `0x802B9280(state)`. The state pointer is
/// returned unchanged, exactly like the module-wide callback [`fn_80ab4fc0`].
///
/// # Original
/// - Ghidra: `FUN_80ae33c0` at `0x80AE33C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae33c0_FUN_80ae33c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls two engine helpers; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - the guard, the two calls and the `> 0` test are literal, and the
/// callback is installed four times by `0x80AE3080`.
pub unsafe fn fn_80ae33c0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if mode > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

/// First 48-byte deleting-destructor forwarder of the Pata fly records.
///
/// # Original
/// - Ghidra: `FUN_80ae34e0` at `0x80AE34E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae34e0_FUN_80ae34e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn fn_80ae34e0(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`fn_80ae34e0`].
///
/// # Original
/// - Ghidra: `FUN_80ae3510` at `0x80AE3510` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae3510_FUN_80ae3510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of this class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE34E0`.
pub unsafe fn fn_80ae3510(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}

// --- 127b.1 `0x80AE2250` `qr3` wing step ------------------------------------

/// Swings a wing vertically from a 16-bit angle.
///
/// The angle at `+0xAA8` is read as `s16`, widened through the `qr3` halfword
/// load (one unsigned 16-bit element, `GQR3 = 0x00050005`), scaled by `1/256`
/// and handed to `sin_angle16` at `0x80237BD0`. The same angle then advances by
/// `0xC00` (3/16 turn) and is stored back, and the wing height becomes
/// `+0x8B0 + 1.5 * sin`.
///
/// # Original
/// - Ghidra: `FUN_80ae2250` at `0x80AE2250` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae2250_FUN_80ae2250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAA8` the `s16` wing angle in 16-bit turn units,
///   `+0x8B0` the base height, `+0xB0` the output y.
///
/// # Side effects
/// Writes `+0xAA8` and `+0xB0`; calls `0x80237BD0`.
///
/// # Safety
/// None beyond a valid `this` pointer.
///
/// # Confidence
/// high - the `lha`/`sth` round-trip, the one `qr3` widen, the `0xC00` step and
/// the `1.5` amplitude are literal in the raw stream.
pub unsafe fn fn_80ae2250(this: usize) {
    let angle = platform::read_u16(this + 0xAA8) as i16;
    let phase = (angle as u16) as f32 * read_f32(crate::platform::rel(W145_F32_80B30DA4));
    let wing = w141_sin16(phase);

    platform::write_u16(this + 0xAA8, angle.wrapping_add(0xC00) as u16);
    write_f32(
        this + 0xB0,
        read_f32(this + 0x8B0) + read_f32(crate::platform::rel(W145_F32_80B30DA8)) * wing,
    );
}
