//! `daEnBubble_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame step of the `bubble` actor.
///
/// The `+0xB72` word selects the ramping or the arming phase. In the ramping
/// phase `+0xB74` counts down, the motion passes run, the `0x80A2EB40` height
/// probe picks a tail speed from `0x80B2BC90`, the `+0xB58` random range seeds
/// `+0xB72`, and `0x80A2EA60`/`0x80A2E970` update the eight tail slots. In the
/// arming phase `0x80A2EA60` alone runs and a `+0xB72 == 1` hit clears the
/// block, submits sound `0x1CF` and re-arms the actor flags.
///
/// # Original
/// - Ghidra: `FUN_80a2ef70` at `0x80A2EF70` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ef70_FUN_80a2ef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, the `+0xB64..+0xB7A` ramp words, the actor flags and
/// may submit one positional sound.
///
/// # Safety
/// The probe, the sound manager and the actor must be live.
///
/// # Confidence
/// medium - all compares, stores and the sound id are literal; the four
/// `0x80A2EA60`/`EA60`/`E970`/`EC00` helpers are called by address because
/// their own exports are distorted, and the `+0xB58` random call is inferred to
/// be a bounded `0..=arg` draw.
pub unsafe fn fn_80a2ef70(actor: usize) {
    if platform::read_u16(actor + 0xB72) == 0 {
        if platform::read_u16(actor + 0xB74) != 0 {
            let timer = platform::read_u16(actor + 0xB74).wrapping_sub(1);
            platform::write_u16(actor + 0xB74, timer);
        }
        if platform::read_u16(actor + 0xB74) == 0 {
            call1(W123_FN_8006CDE0, actor as u32);
        }
        call1(W123_FN_8006CD40, actor as u32);

        if call2_f64(crate::platform::rel(W123_FN_80A2EB40), read_f32(crate::platform::rel(W123_FLOAT_80B2BCF4)) as f64, actor as u32) != 0 {
            let delta = (read_f32(actor + 0xB5C) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).abs() as u32;
            let index = ((((delta >> 4) & 0xFFF) + 1) * 4) & 0x7C;
            let speed = read_f32(crate::platform::rel(W123_TBL_80B2BC90) + index as usize);
            // observed: the table stores f32 values; sub-8.0 entries are
            // truncated to a halfword timer as well as the 8.0 speed seed.
            let truncated = speed as u32;
            if read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) <= speed {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BC60))));
                platform::write_u16(actor + 0xB74, truncated as u16);
            }

            let mut random = 0u32;
            if platform::read_u32(actor + 0xB58) != 0 {
                random = call1(W123_FN_800B2EE0, platform::read_u32(actor + 0xB58) + 1);
            }
            let total = platform::read_u32(actor + 0xB54).wrapping_add(random);
            platform::write_u16(actor + 0xB72, total as u16);
            if (total & 0xFFFF) < 2 {
                platform::write_u16(actor + 0xB72, 2);
            }
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() & !8);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() & !0x47);
            platform::write_u16(actor + 0xB70, 1);
        }
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) {
            platform::write_u32(actor + 0xB64, 1);
        }
        call1(crate::platform::rel(W123_FN_80A2EA60), actor as u32);
        call1(crate::platform::rel(W123_FN_80A2E970), actor as u32);
    } else {
        // inferred: the export drops the receiver here; it is the same actor.
        call1(crate::platform::rel(W123_FN_80A2EA60), actor as u32);
        if platform::read_u16(actor + 0xB72) == 1 {
            platform::write_u32(actor + 0xB64, 0);
            platform::write_u16(actor + 0xB68, 0);
            platform::write_u16(actor + 0xB6A, 0);
            platform::write_u16(actor + 0xB78, 0xFF);
            platform::write_u16(actor + 0xB7A, 0);
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(W123_FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(
                W123_FN_80197F00,
                platform::read_u32(W123_DAT_80429D5C),
                0x1CF,
                point.as_mut_ptr() as u32,
                0,
            );
            platform::write_u16(actor + 0xB70, 0);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() | 0x47);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 8);
        }
    }
    fn_80a2ee70(actor);
    fn_80a2ede0(actor);
    call1(crate::platform::rel(W123_FN_80A2EC00), actor as u32);
}

/// Selects the `-1.0` or `1.0` speed seed from the current `+0xE8` value.
///
/// # Original
/// - Ghidra: `FUN_80a2f170` at `0x80A2F170` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f170_FUN_80a2f170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the argument-less `0x800A16A0` step and writes `+0xE8`.
///
/// # Safety
/// `actor` must be live through `+0xE8`.
///
/// # Confidence
/// medium - the compare and both stores are literal; the leading call has no
/// visible argument or role in the export.
pub unsafe fn fn_80a2f170(actor: usize) {
    call1(W123_FN_800A16A0, actor as u32);
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() <= read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BCF8))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BC50))));
    }
}
