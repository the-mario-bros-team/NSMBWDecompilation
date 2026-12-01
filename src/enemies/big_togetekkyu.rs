//! `daEnBigTogetekkyu_c`: 1 function.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame handler of the `Wm_en_iron` actor.
///
/// Runs the base hooks, refreshes the `+0x1EC` controller, then:
/// * when the `+0x564` latch is set, probes with `0x800957B0` and clears the
///   latch once `+0xEC` is no longer the baseline word;
/// * writes the wall byte at `+0x348` from `+0xAC - +0xB8` and the baseline;
/// * while the controller reports no pad input, clamps `+0x11C`; otherwise
///   plays the landing smoke, reflects `+0xE8` through [`fn_80a151f0`], clears
///   `+0xEC` and updates [`fn_80a15490`];
/// * dispatches the two `0x15 << dir` action bits to [`fn_80a151e0`] and
///   [`fn_80a15310`] after [`fn_80a153e0`] has run the wobble;
/// * sends the `0x2D5` footstep request when `+0xE8` is not the baseline.
///
/// # Original
/// - Ghidra: `FUN_80a14e80` at `0x80A14E80` (572 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14e80_FUN_80a14e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Many field writes, up to two sound requests and the `+0x1EC` controller
/// updates.
///
/// # Safety
/// `this` and the controller at `+0x1EC` must be live; the sound manager at
/// `0x80429D60` must be valid. The effect helpers write through the local
/// position buffers.
///
/// # Confidence
/// medium - every branch, mask, table base and call is literal; the semantic
/// role of the `0x15` action mask and of the `0x800957B0` probe is inferred.
pub unsafe fn fn_80a14e80(this: usize) {
    // observed: 0x8006CD90 prints no argument for the same r3 reason.
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    let gathered = call1(FN_80070CB0, (this + 0x1EC) as u32);
    platform::write_u32(this + 0x560, gathered);
    call1(FN_80072BC0, (this + 0x1EC) as u32);

    if platform::read_u8(this + 0x564) != 0 {
        let _ = call4_f64_f64_f64(
            FN_800957B0,
            read_f64(crate::platform::rel(DAT_80B2B104)),
            read_f32(crate::platform::rel(DAT_80B2B0E4)) as f64,
            read_f32(crate::platform::rel(DAT_80B2B108)) as f64,
            this as u32,
        );
        if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().y() {
            platform::write_u8(this + 0x564, 0);
        }
    }

    let wall = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x() < read_f32(crate::platform::rel(DAT_80B2B0EC));
    crate::game::layouts::DActor::at(this as usize).set_facing(wall as u8);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(DAT_80B2B0EC)));
    } else {
        if platform::read_u32(this + 0x560) == 0 {
            let volume = fn_80a14de0(this);
            let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            call5(
                FN_80198FC0,
                platform::read_u32(DAT_80429D60),
                0x2D6,
                position.as_mut_ptr() as u32,
                volume as u32,
                0,
            );
            fn_80a15260(this);
            platform::write_u8(this + 0x564, 1);
        }
        if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().x() {
            fn_80a151f0(this);
        }
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2B0EC)));
        fn_80a15490(this);
    }

    if call2(
        FN_8006EF40,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    ) != 0
    {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2B0EC)));
    }
    call2(FN_8006FA40, (this + 0x1EC) as u32, 0);
    call2(FN_8006FA40, (this + 0x56C) as u32, 0);

    let direction = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << direction) != 0 {
        if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
            platform::write_u8(this + 0x564, 1);
        }
        fn_80a151e0();
        fn_80a15310(this);
    }

    fn_80a153e0(this);

    if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().x() {
        let volume = fn_80a14de0(this);
        let mut position = crate::platform::GuestLocal::new( [0u8; 8]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call6(
            FN_801995A0,
            platform::read_u32(DAT_80429D60),
            0x2D5,
            platform::read_u32(this),
            position.as_mut_ptr() as u32,
            volume as u32,
            0,
        );
    }
}
