//! `daWireRemocon_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the `remo_kanaami` rider-seat selector by one frame.
///
/// Polls `0x80756FD0` for the player mask, switches the active rider slot
/// `+0x63D`, and drives the seat offset `+0x620` with a velocity/spring state
/// machine: free fall when empty, a clamped velocity ramp while riding, and a
/// four-step settle table after a limit hit. Sounds `0x2F4` (rolling) and
/// `0x2F5` (limit impact) are submitted through `0x801995A0`/`0x80198C30`.
///
/// # Original
/// - Ghidra: `FUN_80757320` at `0x80757320` (1,032 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757320_FUN_80757320.c`
///
/// # Arguments
/// * `this` - the `0x640`-byte ride actor; limits `+0x618`/`+0x61C`, offset
///   `+0x620`, velocity `+0x624`, published `+0x104`/`+0x62A`, slot `+0x63D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the seat transform fields and submits up to two sounds.
///
/// # Safety
/// `this` must be live and `[0x80429D60]` must hold the sound manager.
///
/// # Confidence
/// medium - the state machine, both clamps, the step table and the sound ids are
/// literal; `0x80757280` and `0x802DE514` stay address-only calls.
pub unsafe fn fn_80757320(this: usize) {
    let mut chosen = crate::platform::GuestLocal::new( [0u8; 8]);
    let mask = abi_call2!(crate::platform::rel(0x8075_6FD0), this, chosen.as_mut_ptr()) as u8;

    if mask == 0 {
        // observed: no pad - release the seat when the slot reports no rider.
        let slot = platform::read_u8(this + 0x63D) as i8;
        if abi_call2!(crate::platform::rel(0x8075_7060), this, slot as i32 as u32) != 0 {
            platform::write_u8(this + 0x63D, 0xFF);
            platform::write_u16(this + 0x624, 0);
            platform::write_u16(this + 0x628, 0);
        }
    } else {
        let slot = platform::read_u8(this + 0x63D) as i8;
        // observed: the mask byte is read before the `slot != -1` test, so a
        // slot of -1 reads one byte before 0x807CE9D0.
        let table_entry = crate::platform::rel(0x807C_E9D0usize).wrapping_add(slot as isize as usize);
        let slot_mask = platform::read_u8(table_entry);
        if slot_mask & mask == 0
            && slot != -1
            && abi_call2!(crate::platform::rel(0x8075_7060), this, slot as i32 as u32) != 0
        {
            platform::write_u8(this + 0x63D, 0xFF);
        }
        if (platform::read_u8(this + 0x63D) as i8) < 0 {
            platform::write_u8(this + 0x63D, chosen[0]);
            abi_call1!(crate::platform::rel(0x8075_7140), this);
            platform::write_u8(this + 0x63C, 0);
        }
        if platform::read_u8(this + 0x63D) as i8 == chosen[0] as i8 {
            platform::write_u16(this + 0x630, 1);
        }
    }

    let slot = platform::read_u8(this + 0x63D) as i8;
    let mut velocity = platform::read_u16(this + 0x624) as i16;
    let mut offset = platform::read_u32(this + 0x620) as i32;
    let base = platform::read_u16(this + 0x614) as i16;
    let mut quake = false;

    if slot < 0 {
        // observed: no rider - gravity towards zero, then a dead zone of 0x80.
        platform::write_u8(this + 0x63C, 0);
        if offset != 0 {
            if offset < 0 {
                velocity = velocity.wrapping_add(0x100);
                if velocity > 0x3FF {
                    velocity = 0x400;
                }
            } else {
                velocity = velocity.wrapping_sub(0x100);
                if velocity < -0x3FF {
                    velocity = -0x400;
                }
            }
            offset = offset.wrapping_add(velocity as i32);
            if (offset as u32).wrapping_add(0x80) <= 0x100 {
                offset = 0;
            }
            platform::write_u16(this + 0x624, velocity as u16);
            platform::write_u32(this + 0x620, offset as u32);
            platform::write_u16(this + 0x104, base.wrapping_sub(offset as i16) as u16);
        }
    } else if platform::read_u8(this + 0x63C) == 0 {
        // observed: normal scroll - target from the input helper, then a ramp.
        let target = abi_call1!(crate::platform::rel(0x8075_71E0), this) as u16 as i16;
        platform::write_u16(this + 0x628, target as u16);
        let mut step = target >> 10;
        if target < 0 && (target as u16 & 0x3FF) != 0 {
            step += 1;
        }
        let previous = velocity;
        velocity = velocity.wrapping_add(step);
        platform::write_u16(this + 0x624, velocity as u16);
        if target < 0 {
            if velocity < -0x17F {
                velocity = -0x180;
            }
        } else if velocity > 0x17F {
            velocity = 0x180;
        }
        platform::write_u16(this + 0x624, velocity as u16);
        offset = offset.wrapping_add(velocity as i32);
        platform::write_u32(this + 0x620, offset as u32);
        if (previous < 0 && velocity > 0) || (previous > 0 && velocity < 0) {
            abi_call1!(crate::platform::rel(0x8075_7220), this);
        }

        let maximum = platform::read_u32(this + 0x618) as i32;
        if offset >= maximum {
            offset = maximum;
            quake = velocity >= 0x28;
            platform::write_u8(this + 0x62C, 0);
            platform::write_u8(this + 0x62D, 0xC);
            platform::write_u8(this + 0x62E, 0);
            if quake {
                platform::write_u8(this + 0x63C, 1);
            }
            velocity = 0;
            platform::write_u16(this + 0x624, 0);
            platform::write_u32(this + 0x620, offset as u32);
        }
        let minimum = platform::read_u32(this + 0x61C) as i32;
        if offset <= minimum {
            offset = minimum;
            platform::write_u8(this + 0x62C, 1);
            platform::write_u8(this + 0x62D, 0xC);
            platform::write_u8(this + 0x62E, 0);
            if velocity <= -0x28 {
                quake = true;
                platform::write_u8(this + 0x63C, 1);
            }
            velocity = 0;
            platform::write_u16(this + 0x624, 0);
            platform::write_u32(this + 0x620, offset as u32);
        }

        if quake {
            // observed: impact sound at the +0xAC sound position.
            abi_call2!(0x8004_39B0, this, mask as u32);
            let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2F5u32,
                position.as_ptr(),
                0u32
            );
        }

        platform::write_u16(this + 0x104, base.wrapping_sub(offset as i16) as u16);
        let amplitude = abi_call1!(0x802D_E514, velocity as i32 as u32) as u16 as i16;
        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + 0xAC);
        abi_call6!(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x2F4u32,
            platform::read_u32(this),
            position.as_ptr(),
            amplitude as i32 as u32,
            0u32
        );
    } else {
        // observed: settle - a 12-frame run of the four-step table.
        if platform::read_u8(this + 0x62D) != 0 {
            let countdown = platform::read_u8(this + 0x62D) - 1;
            platform::write_u8(this + 0x62D, countdown);
        }
        let index = platform::read_u8(this + 0x62E) as usize
            + platform::read_u8(this + 0x62C) as usize * 4;
        let step = platform::read_i32(crate::platform::rel(0x807C_E9E0) + index * 4);
        offset = offset.wrapping_add(step);
        platform::write_u32(this + 0x620, offset as u32);
        let next = (platform::read_u8(this + 0x62E) + 1) & 3;
        platform::write_u8(this + 0x62E, next);
        platform::write_u16(this + 0x104, base.wrapping_sub(offset as i16) as u16);
        if platform::read_u8(this + 0x62D) == 0 {
            platform::write_u8(this + 0x63C, 0);
            abi_call1!(crate::platform::rel(0x8075_7220), this);
        }
    }

    // observed: the common tail re-reads the offset and publishes 3 * offset.
    let final_offset = platform::read_u32(this + 0x620) as i32;
    platform::write_u16(this + 0x62A, (final_offset as i16).wrapping_mul(3) as u16);
    abi_call1!(crate::platform::rel(0x8075_7280), this);
}
