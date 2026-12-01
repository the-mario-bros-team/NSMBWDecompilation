//! `daLiftWaterWheel_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Restores the `lift_suisha` spawn position, clears the tilt and re-binds the
/// model.
///
/// # Original
/// - Ghidra: `FUN_806E2FD0` at `0x806E2FD0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e2fd0_FUN_806e2fd0.c`
///
/// # Arguments
/// * `actor` - live `lift_suisha` actor; spawn position `+0x8A8..+0x8B0`,
///   animation handle `+0x7B0..+0x7BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the stored spawn position back to `+0xAC..+0xB4`, resets the plank
/// angle `+0x8C4` to `0xF000` and the tilt `+0x8C6` to `0`, and when the
/// `+0x8C8` variant byte is set repositions the animation through
/// `0x800C10F0`/`0x800C1580`. Then stops the planks ([`fn_806e2ca0`]) and
/// installs the three words from `0x807FCBF8..0x807FCC00` at
/// `+0x7B0..+0x7B8`.
///
/// # Safety
/// `actor` must be live and the animation object at `+0x7BC` valid when
/// `+0x8C8` is set.
///
/// # Confidence
/// medium - all stores are literal; the `0x800C10F0` and `0x807FCBF8` roles
/// are `// inferred:` from the surrounding animation handle.
pub unsafe fn fn_806e2fd0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x8A8)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x8AC)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x8B0)));
    platform::write_u16(actor + 0x8C4, 0xF000);
    platform::write_u16(actor + 0x8C6, 0);

    if platform::read_u8(actor + 0x8C8) != 0 {
        let position = crate::platform::GuestLocal::new( [
            platform::read_u32(actor + 0x8A8),
            platform::read_u32(actor + 0x8AC),
        ]);
        // unknown: 0x800C10F0 sets a frame/rate on the animation object from a
        // float and an eight-byte position pair.
        call_f32_u32x4(
            0x800C_10F0,
            platform::read_f32(crate::platform::rel(0x807C_BBD0)),
            (actor + 0x7BC) as u32,
            position.as_ptr() as u32,
            1,
            0,
        );
        abi_call1!(0x800C_1580, actor + 0x7BC);
    }

    fn_806e2ca0(actor);

    // unknown: the three words installed at +0x7B0..+0x7B8 form the animation
    // handle record; the export only names the source addresses.
    let first = platform::read_u32(crate::platform::rel(0x807F_CBF8));
    platform::write_u32(actor + 0x7B4, platform::read_u32(crate::platform::rel(0x807F_CBFC)));
    platform::write_u32(actor + 0x7B0, first);
    platform::write_u32(actor + 0x7B8, platform::read_u32(crate::platform::rel(0x807F_CC00)));
}

/// Drives one frame of the `daLiftWaterWheel_c` water-wheel lift.
///
/// Gates on the two-word rider mask, advances the wheel angle by the clamped
/// signed delta, either integrates the actor's x from that delta or reads the
/// wheel x/y back from the `+0x7BC` geometry object, detects a collision and
/// restores the pre-move position, plays cue `0x2B4` on the first blocked frame
/// and `0x2B3` on every moving frame, and posts `0x8082E0B0` when no rider bit
/// matches.
///
/// # Original
/// - Ghidra: `FUN_806e3090` at `0x806E3090` (728 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3090_FUN_806e3090.c`
///
/// # Arguments
/// * `this` - lift actor; rider mask `+0x358`/`+0x35C`, geometry `+0x7BC`,
///   previous delta `+0x8B4`, blocked latch `+0x8B8`, rider gate `+0x8BC`,
///   cooldown `+0x8C0`, angle `+0x8C4`, delta `+0x8C6`, geometry flag `+0x8C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes position, angle and delta, decrements the cooldown, and plays cues
/// `0x2B3`/`0x2B4`; may post `0x8082E0B0` and return early.
///
/// # Safety
/// `this` must be a live lift actor, `0x8042A078` must hold the two-word rider
/// mask and `0x80429D60` the audio manager.
///
/// # Confidence
/// high - the mask test, the `-256..256` clamp, the `0.5 * 8.0 / 2048.0` step,
/// the `16` cooldown and both cue ids are literal; the `0x800Cxxxx` geometry
/// helpers are named by address only.
pub unsafe fn fn_806e3090(this: usize) {
    if platform::read_u32(this + 0x8BC) != 0 {
        let mask = platform::read_u32(0x8042_A078) as usize;
        // observed: the upper mask word is tested against `+0x35C` first.
        let hit = (platform::read_u32(mask + 4) & platform::read_u32(this + 0x35C)) != 0
            || (platform::read_u32(mask) & platform::read_u32(this + 0x358)) != 0;
        if !hit {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_E0B0));
            return;
        }
    }

    let saved = [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ];
    let angle0 = platform::read_u16(this + 0x8C4) as i16;
    let geo = platform::read_u8(this + 0x8C8);

    abi_call1!(crate::platform::rel(0x806E_2E40), this);

    let mut delta = platform::read_u16(this + 0x8C6) as i16;
    if delta < -256 {
        platform::write_u16(this + 0x8C6, 0xFF00);
        delta = -256;
    } else if delta > 256 {
        platform::write_u16(this + 0x8C6, 0x0100);
        delta = 256;
    }

    let angle = (platform::read_u16(this + 0x8C4) as i16).wrapping_add(delta);
    platform::write_u16(this + 0x8C4, angle as u16);

    let step = platform::read_f32(crate::platform::rel(0x807C_BBF4))
        * platform::read_f32(crate::platform::rel(0x807C_BBD4))
        * -(delta as f32)
        / platform::read_f32(crate::platform::rel(0x807C_BBF8));

    if geo != 0 {
        abi_call1!(0x800C_1510, this + 0x7BC);
        abi_call1!(0x800C_1230, this + 0x7BC);
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x800C_12B0, point.as_mut_ptr(), this + 0x7BC);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(point[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(point[1]);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + step);
    }

    if platform::read_u32(this + 0x8C0) != 0 {
        platform::write_u32(this + 0x8C0, platform::read_u32(this + 0x8C0) - 1);
    }
    abi_call1!(crate::platform::rel(0x806E_26B0), this);
    let blocked = abi_call1!(crate::platform::rel(0x806E_2B10), this) != 0;

    if blocked {
        platform::write_u16(this + 0x8C4, angle0 as u16);
        platform::write_u16(this + 0x8C6, 0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(saved[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(saved[1]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(saved[2]);
        abi_call1!(crate::platform::rel(0x806E_26B0), this);
        if geo != 0 {
            let back = crate::platform::GuestLocal::new( [saved[0], saved[1]]);
            abi_call2!(0x800C_12D0, this + 0x7BC, back.as_ptr());
        }
        if platform::read_u32(this + 0x8C0) == 0
            && platform::read_u32(this + 0x8B8) == 0
            && platform::read_f32(this + 0x8B4) != 0.0
        {
            platform::write_u32(this + 0x8C0, 16);
            let mut out = crate::platform::GuestLocal::new( [0u8; 12]);
            abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2B4u32,
                out.as_mut_ptr(),
                0u32
            );
        }
        platform::write_u32(this + 0x8B8, 1);
    } else {
        platform::write_u32(this + 0x8B8, 0);
    }

    let delta = platform::read_u16(this + 0x8C6) as i16;
    platform::write_f32(this + 0x8B4, delta as f32);
    if delta != 0 && platform::read_u32(this + 0x8B8) == 0 {
        let mut out = crate::platform::GuestLocal::new( [0u8; 12]);
        abi_call2!(0x8006_A4B0, out.as_mut_ptr(), this + 0xAC);
        abi_call6!(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x2B3u32,
            platform::read_u32(this),
            out.as_mut_ptr(),
            delta as i32 as u32,
            0u32
        );
    }

    abi_call1!(crate::platform::rel(0x806E_2BF0), this);
    abi_call1!(crate::platform::rel(0x806E_27A0), this);
}
