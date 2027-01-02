//! Hand-written `d_enemiesNP` functions with loops and shared tails (batch 14).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32,
    write_u8,
};

fn add(a: f32, b: f32) -> f32 {
    platform::fadds(f64::from(a), f64::from(b))
}

fn sub(a: f32, b: f32) -> f32 {
    platform::fsubs(f64::from(a), f64::from(b))
}

fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

fn div(a: f32, b: f32) -> f32 {
    (f64::from(a) / f64::from(b)) as f32
}

/// `lfd`: a double read as two words.
unsafe fn read_double(addr: usize) -> f64 {
    let high = read_u32(addr);
    let low = read_u32(addr + 4);
    f64::from_bits((u64::from(high) << 32) | u64::from(low))
}

/// The method address in slot `offset` of the vtable whose pointer is at `field`.
unsafe fn virtual_slot(field: usize, offset: usize) -> usize {
    let vtable = read_u32(field) as usize;
    read_u32((vtable as u32).wrapping_add(offset as u32) as usize) as usize
}

/// Calls the virtual method in slot `offset` on `object`, vtable pointer at `object + at`.
unsafe fn call_virtual(object: usize, at: usize, offset: usize) -> u32 {
    let method = virtual_slot(object + at, offset);
    call1(method, object as u32)
}

/// Changes state through slot `+0xD4` of the vtable at `+0x60`.
unsafe fn change_state(this: usize, state: u32) {
    let method = virtual_slot(this + 0x60, 0xD4);
    call2(method, this as u32, state);
}

/// Whether the current state of the machine at `+0x394` is (a kind of) `id`.
unsafe fn in_state(this: usize, id: u32) -> bool {
    let machine = this + 0x394;
    let current = virtual_slot(machine, 0x28);
    let state = call1(current, machine as u32);
    let is_kind = virtual_slot(state as usize, 0x14);
    call2(is_kind, state, id) != 0
}

/// Whether the actor is in one of the three states `80a3ea20` tests together.
unsafe fn in_any_of_three_states(this: usize) -> bool {
    in_state(this, 0x8035_3970) || in_state(this, 0x8035_2AF4) || in_state(this, 0x8035_2B34)
}

/// Sets `+0xB0` from the parent height at `+0x6EC` and the offset at `+0x61C`.
unsafe fn follow_parent_height(this: usize, data: usize) {
    let parent = read_f32(this + 0x6EC);
    let base = read_f32(data + 0x58);
    let offset = read_f32(this + 0x61C);
    write_f32(this + 0xB0, add(sub(parent, base), offset));
}

/// Places the effect at `+0x698` under the actor through `0x800146A0`.
unsafe fn place_effect(this: usize, data: usize, x_offset: Option<usize>) {
    let base = read_f32(data + 0x58);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    let sum = add(base, y);
    let dx = x_offset.map_or(base, |offset| read_f32(data + offset));
    platform::guest_fn!(0x8001_46A0, fn(u32, f32, f32))((this + 1688) as u32, sub(x, dx), -sum);
}

/// Moves the child chain, places its effect and runs the actor's state.
///
/// # Original (untabled)
/// - Address: `0x80A3EA20` (`d_enemiesNP`), 2136 bytes.
pub unsafe fn execute_80a3ea20(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let pending = read_u32(this + 0xAA0);
    let data = platform::rel(0x80B2_C4E8usize);
    if pending != 0 {
        call1(0x8016_2510, this as u32);
        return 1;
    }
    if !in_any_of_three_states(this) {
        call1(0x8007_F950, (this + 1332) as u32);
    }
    call_virtual(this + 0x394, 0, 0x10);

    let mode = read_u32(this + 0x718);
    if mode == 0 {
        if read_u32(this + 0x71C) != 0 {
            call1(platform::rel(0x80A3_F6F0usize), this as u32);
        } else {
            if in_any_of_three_states(this) {
                follow_parent_height(this, data);
            }
            if read_u32(this + 0xAA4) != 0 {
                call1(platform::rel(0x80A3_F8F0usize), this as u32);
            }
        }
    } else if mode == 8 {
        if in_any_of_three_states(this) {
            follow_parent_height(this, data);
        }
    } else if mode == 3 {
        call1(platform::rel(0x80A3_F840usize), this as u32);
    } else if mode == 5 {
        call1(platform::rel(0x80A3_F9A0usize), this as u32);
    } else if mode == 6 {
        call1(platform::rel(0x80A3_FA30usize), this as u32);
    } else if mode == 4 || mode == 7 {
        let mut child = call1(0x8016_25B0, this as u32);
        if child != 0 {
            let margin = read_f32(data + 0x58);
            loop {
                call2(platform::rel(0x8064_F990usize), (stack + 12) as u32, child);
                let x = read_f32(stack + 12);
                write_f32(this + 0xAC, add(margin, x));
                call2(platform::rel(0x8064_F990usize), stack as u32, child);
                let y = read_f32(stack + 4);
                write_f32(this + 0xB0, sub(y, margin));
                if in_state(this, 0x8035_2AF4) || in_state(this, 0x8035_2B34) {
                    let y = read_f32(this + 0xB0);
                    let offset = read_f32(this + 0x61C);
                    write_f32(this + 0xB0, add(y, offset));
                }
                let y = read_f32(this + 0xB0);
                let x = read_f32(this + 0xAC);
                let sum = add(margin, y);
                platform::guest_fn!(0x8001_46A0, fn(u32, f32, f32))((this + 1688) as u32, sub(x, margin), -sum);
                child = call1(0x8016_25D0, child);
                if child == 0 {
                    break;
                }
            }
        }
    } else {
        call1(platform::rel(0x80A3_F7A0usize), this as u32);
    }

    call1(0x8002_17B0, this as u32);
    if in_any_of_three_states(this) {
        let base = read_f32(data + 0x58);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        let sum = add(base, y);
        let z = read_f32(this + 0xB4);
        platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32))((this + 1688) as u32, sub(x, base), -sum, z);
        let angle = read_f32(this + 0xDC);
        platform::guest_fn!(0x8001_46D0, fn(u32, f32))((this + 1688) as u32, angle);
    } else {
        let kind = read_u32(this + 0xA7C);
        if kind == 0 {
            if in_state(this, 0x8035_3930) && read_u32(this + 0x71C) != 0 {
                place_effect(this, data, None);
            }
        } else if kind == 0x10 {
            let lift = read_f32(data + 0x80);
            let y = read_f32(this + 0xB0);
            let x = read_f32(this + 0xAC);
            let sum = add(lift, y);
            let base = read_f32(data + 0x58);
            platform::guest_fn!(0x8001_46A0, fn(u32, f32, f32))((this + 1688) as u32, sub(x, base), -sum);
            let angle = if read_u16(this + 0x748) != 0 {
                read_f32(data + 0x54)
            } else {
                read_f32(data + 0x64)
            };
            platform::guest_fn!(0x8001_46D0, fn(u32, f32))((this + 1688) as u32, angle);
        }
    }

    let kind = read_u32(this + 0xA7C);
    if kind == 0 || kind == 0xD {
        if in_state(this, platform::rel(0x80B7_06E8u32)) && read_u32(this + 0x71C) != 0 {
            place_effect(this, data, None);
        } else if read_u32(this + 0xAA4) != 0 {
            place_effect(this, data, None);
        } else if in_state(this, 0x8035_8084) || in_state(this, 0x8035_80C4) {
            place_effect(this, data, Some(0x84));
        }
        if read_u32(this + 0xA7C) == 0xD {
            let player = call1(0x8016_2590, this as u32) as usize;
            if player != 0 {
                let x = read_f32(player + 0x8E0);
                write_f32(this + 0xAC, x);
                let side = read_u8(this + 0xA98);
                let y = read_f32(player + 0x8E4);
                write_f32(this + 0xB0, y);
                let lift = read_f32(platform::rel(0x80B2_A7CCusize));
                let z = read_f32(player + 0x8E8);
                let lifted = add(y, lift);
                write_f32(this + 0xB4, z);
                write_f32(this + 0xB0, lifted);
                let shift = if side == 1 {
                    read_f32(platform::rel(0x80B2_A7C4usize))
                } else {
                    read_f32(platform::rel(0x80B2_A7C8usize))
                };
                write_f32(this + 0xAC, add(x, shift));
                let base = read_f32(data + 0x58);
                let y = read_f32(this + 0xB0);
                let x = read_f32(this + 0xAC);
                let sum = add(base, y);
                let z = read_f32(this + 0xB4);
                platform::guest_fn!(0x8001_46B0, fn(u32, f32, f32, f32))((this + 1688) as u32, sub(x, base), -sum, z);
                let angle = read_f32(player + 0x8F8);
                platform::guest_fn!(0x8001_46D0, fn(u32, f32))((this + 1688) as u32, angle);
            }
        }
    }

    call1(platform::rel(0x80A3_F630usize), this as u32);
    call1(platform::rel(0x80A3_F6D0usize), this as u32);
    if read_u8(this + 0xA9B) == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    if read_u8(this + 0xA9A) == 0 {
        call1(0x8007_FDA0, (this + 1332) as u32);
    }
    1
}

/// Which side of the nearby actor `0x80064740` finds this actor is on.
///
/// # Original (untabled)
/// - Address: `0x80A4CDC0` (`d_enemiesNP`), 148 bytes.
pub unsafe fn classify_side_80a4cdc0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;

    if call2(0x8006_4740, this as u32, stack as u32) == 0 {
        return 1;
    }
    let dx = read_f32(stack);
    let reach = read_f32(platform::rel(0x80B2_CAD4usize));
    if dx.abs() < reach {
        let dy = read_f32(stack + 4);
        let limit = read_f32(platform::rel(0x80B2_CAC0usize));
        if dy < limit {
            1
        } else {
            0
        }
    } else {
        let dy = read_f32(stack + 4);
        let limit = read_f32(platform::rel(0x80B2_CAC0usize));
        if dy < limit {
            3
        } else {
            2
        }
    }
}

/// 0 when an active player is within `range` of the actor's x, else 1.
unsafe fn no_player_within_x(this: usize, range: f32) -> u32 {
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index) as usize;
        if player != 0 && u32::from(read_u8(0x8042_9CA8)) & (1u32 << index) != 0 {
            let theirs = read_f32(player + 0xAC);
            let own = read_f32(this + 0xAC);
            if sub(theirs, own).abs() <= range {
                return 0;
            }
        }
    }
    1
}

/// Whether no active player is within a horizontal range.
///
/// # Original (untabled)
/// - Address: `0x80A4F190` (`d_enemiesNP`), 192 bytes.
pub unsafe fn no_player_near_80a4f190(this: usize) -> u32 {
    let range = read_f32(platform::rel(0x80B2_CB8Cusize));
    no_player_within_x(this, range)
}

/// Whether no active player is within a horizontal range.
///
/// # Original (untabled)
/// - Address: `0x80A52130` (`d_enemiesNP`), 192 bytes.
pub unsafe fn no_player_near_80a52130(this: usize) -> u32 {
    let range = read_f32(platform::rel(0x80B2_CC6Cusize));
    no_player_within_x(this, range)
}

/// Sets up the fire bar from its parameters and lays out its fireballs.
///
/// # Original (untabled)
/// - Address: `0x80A56070` (`d_enemiesNP`), 684 bytes.
pub unsafe fn create_80a56070(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;

    let param = read_u32(this + 4);
    let data = platform::rel(0x80B2_CEB8usize);
    let length = param & 0xF;
    let double = (param >> 4) & 1;
    let count = (length << double).wrapping_add(1);
    let variant = (param >> 20) & 1;
    write_u16(this + 0x2484, length as u16);
    write_u16(this + 0x2486, double as u16);
    write_u32(this + 0x2478, count);
    write_u32(this + 0x247C, variant);
    call1(platform::rel(0x80A5_64A0usize), this as u32);

    let dc = read_f32(data + 0x34);
    let param = read_u32(this + 4);
    let size = read_f32(data + 0x30);
    let size_offset = read_f32(0x8042_BB08);
    let zero = read_f32(0x8042_BB0C);
    let size = add(size, size_offset);
    let height = read_f32(0x8042_BB20 + ((param >> 14) & 4) as usize);
    let speed = read_f32(data + 0x2C);
    let flag = (param >> 16) & 1;
    write_f32(this + 0x320, speed);
    write_f32(this + 0x324, speed);
    write_f32(stack + 8, zero);
    write_f32(stack + 12, zero);
    write_f32(stack + 16, size);
    write_f32(stack + 20, size);
    write_f32(this + 0x338, zero);
    write_f32(this + 0x33C, zero);
    write_f32(this + 0x340, size);
    write_f32(this + 0x344, size);
    write_u8(this + 0x391, flag as u8);
    write_f32(this + 0xB4, height);
    write_u16(this + 0x2480, 0);
    write_f32(this + 0xDC, dc);
    write_f32(this + 0xE0, dc);
    write_f32(this + 0xE4, dc);
    call1(platform::rel(0x80A5_6470usize), this as u32);

    let doubled = read_u16(this + 0x2486);
    let mut balls = u32::from(read_u16(this + 0x2484));
    if doubled == 1 {
        balls = (balls << 1) & 0xFFFE;
    }
    call3(0x8008_C3E0, (this + 328) as u32, this as u32, data as u32);
    let c3c = read_f32(data + 0x3C);
    let c2c = read_f32(data + 0x2C);
    let c38 = read_f32(data + 0x38);
    write_f32(this + 0x164, c2c);
    write_f32(this + 0x168, c38);
    write_f32(this + 0x16C, c3c);
    write_f32(this + 0x170, c3c);
    call1(0x8008_C330, (this + 328) as u32);

    let mut collider = this + 1360;
    let mut index = 0i32;
    while index < balls as i32 {
        call3(0x8008_C3E0, collider as u32, this as u32, data as u32);
        call1(0x8008_C330, collider as u32);
        collider += 164;
        index += 1;
    }

    let segments = read_u16(this + 0x2484);
    let mut index = 0i32;
    let mut radius = read_f32(data + 0x40);
    if segments != 0 {
        let step = radius;
        let scale = read_f32(data + 0x44);
        let mut entry = this;
        while index < i32::from(read_u16(this + 0x2484)) {
            let angle = read_u16(this + 0x2480);
            write_u16(stack + 6, angle);
            let value = f32::from(read_u16(stack + 6));
            let cos = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(mul(scale, value));
            write_f32(entry + 0x1EF0, mul(radius, cos));
            let angle = read_u16(this + 0x2480);
            write_u16(stack + 4, angle);
            let value = f32::from(read_u16(stack + 4));
            let sin = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(mul(scale, value));
            write_f32(entry + 0x1EF4, mul(radius, sin));

            if read_u16(this + 0x2486) == 1 {
                let opposite = (read_u16(this + 0x2480)).wrapping_add(0x8000);
                write_u16(stack + 2, opposite);
                let value = f32::from(read_u16(stack + 2));
                let cos = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(mul(scale, value));
                let n = i32::from(read_u16(this + 0x2484));
                let slot = this.wrapping_add((index + n).wrapping_mul(12) as usize);
                write_f32(slot + 0x1EF0, mul(radius, cos));
                write_u16(stack, opposite);
                let value = f32::from(read_u16(stack));
                let sin = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(mul(scale, value));
                let n = i32::from(read_u16(this + 0x2484));
                let slot = this.wrapping_add((index + n).wrapping_mul(12) as usize);
                write_f32(slot + 0x1EF4, mul(radius, sin));
            }
            radius = add(radius, step);
            entry += 12;
            index += 1;
        }
    }
    change_state(this, platform::rel(0x80B7_16B0u32));
    call1(platform::rel(0x80A5_6B00usize), this as u32);
    1
}

/// Removes the colliders of every fireball.
///
/// # Original (untabled)
/// - Address: `0x80A56400` (`d_enemiesNP`), 104 bytes.
pub unsafe fn delete_colliders_80a56400(this: usize) -> u32 {
    call1(platform::rel(0x80A5_6DB0usize), this as u32);
    let mut collider = this + 1360;
    let mut index = 0i32;
    while index < read_u32(this + 0x2478) as i32 {
        call1(0x8008_C380, collider as u32);
        collider += 164;
        index += 1;
    }
    1
}

/// Updates the models and, in the idle states, the four parts.
///
/// # Original (untabled)
/// - Address: `0x80A57DE0` (`d_enemiesNP`), 312 bytes.
pub unsafe fn draw_80a57de0(this: usize) -> u32 {
    let data = platform::rel(0x80B7_16E0u32);
    call_virtual(this + 0x79C, 0, 0x10);
    if !in_state(this, data + 616) && !in_state(this, data + 680) && !in_state(this, data + 808) {
        call_virtual(this + 0x560, 0, 0x14);
        if read_u32(this + 0x1150) != 0 {
            let mut part = this + 1976;
            for _ in 0..4 {
                call1(platform::rel(0x80A5_78B0usize), part as u32);
                part += 608;
            }
        }
    }
    1
}

/// Model node callback: turns the named joint by the angles of the owner.
///
/// # Original (untabled)
/// - Address: `0x80A5A010` (`d_enemiesNP`), 372 bytes.
pub unsafe fn turn_joint_80a5a010(this: usize, _arg4: u32, model: u32, resource: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;

    let entry = call2(0x8023_B300, resource, _arg4);
    let offset = read_u32(entry as usize + 8);
    let name = if offset != 0 { entry.wrapping_add(offset) } else { 0 };
    if call2(0x802E_1AB4, name, platform::rel(0x80B4_68C4u32)) != 0 {
        return;
    }
    let owner = read_u32(this + 4) as usize;
    write_u32(stack + 40, 0x4330_0000);
    let raw_x = read_u16(owner + 0x780);
    let raw_y = read_u16(owner + 0x782);
    let raw_z = read_u16(owner + 0x784);
    let magic = read_double(platform::rel(0x80B2_CFC0usize));
    write_u32(stack + 48, 0x4330_0000);
    write_u32(stack + 56, 0x4330_0000);
    let scaled = |raw: u16| (i32::from(raw as i16) * 90) / 16384;
    write_u32(stack + 44, scaled(raw_x) as u32 ^ 0x8000_0000);
    let turn_x = platform::fsubs(read_double(stack + 40), magic);
    write_u16(stack + 16, raw_x);
    write_u32(stack + 52, scaled(raw_y) as u32 ^ 0x8000_0000);
    let turn_y_bits = read_double(stack + 48);
    write_u16(stack + 18, raw_y);
    let turn_y = platform::fsubs(turn_y_bits, magic);
    write_u32(stack + 60, scaled(raw_z) as u32 ^ 0x8000_0000);
    let turn_z_bits = read_double(stack + 56);
    write_u16(stack + 20, raw_z);
    let turn_z = platform::fsubs(turn_z_bits, magic);
    write_u16(stack + 8, raw_x);
    write_u16(stack + 10, raw_y);
    write_u16(stack + 12, raw_z);
    write_u16(stack, raw_x);
    write_u16(stack + 2, raw_y);
    write_u16(stack + 4, raw_z);
    call2(0x8024_1710, model, (stack + 24) as u32);
    let z = read_f32(stack + 32);
    let x = read_f32(stack + 24);
    let y = read_f32(stack + 28);
    let z = add(z, turn_z);
    let x = add(x, turn_x);
    let y = add(y, turn_y);
    write_f32(stack + 32, z);
    write_f32(stack + 24, x);
    write_f32(stack + 28, y);
    call2(0x8024_1AA0, model, (stack + 24) as u32);
}

/// The first unused 8-byte slot (from `+0x74`) of the first `count`, or 0.
unsafe fn find_free_slot(this: usize, count: u32) -> usize {
    for index in 0..count as usize {
        if read_u32(this + index * 8 + 0x74) == 0 {
            let volume = read_f32(platform::rel(0x80B2_D0C4usize));
            write_f32(this + index * 8 + 0x78, volume);
            return this + index * 8 + 116;
        }
    }
    0
}

/// The slot whose sound has id `id`, or 0.
unsafe fn find_slot_of(this: usize, count: u32, id: u32) -> usize {
    for index in 0..count as usize {
        let sound = read_u32(this + index * 8 + 0x74) as usize;
        if sound != 0 && id == read_u32(sound + 0x9C) {
            return this + index * 8 + 116;
        }
    }
    0
}

/// Gives the sound just started the position `position`, if it is a 3D one.
unsafe fn set_sound_position(slot: usize, sound_id: u32, position: u32, stack: usize) {
    let manager = read_u32(0x8042_A488);
    let archive = read_u32(manager as usize + 0x100);
    if call2(0x8027_5770, archive, sound_id) == 1 {
        call2(0x8027_2C40, stack as u32, slot as u32);
        let sound = read_u32(stack);
        if sound != 0 {
            call3(0x8027_2A10, sound, 0, position);
        }
        call1(0x8027_2D40, stack as u32);
    }
}

/// Starts a sound in a free slot.
///
/// # Original (untabled)
/// - Address: `0x80A5C850` (`d_enemiesNP`), 232 bytes.
pub unsafe fn start_sound_80a5c850(this: usize, sound_id: u32, arg5: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = find_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg5);
    slot as u32
}

/// Starts a positioned sound in a free slot.
///
/// # Original (untabled)
/// - Address: `0x80A5C940` (`d_enemiesNP`), 296 bytes.
pub unsafe fn start_positioned_sound_80a5c940(this: usize, sound_id: u32, position: u32, arg6: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let count = read_u32(this + 0x54);
    let slot = find_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg6);
    set_sound_position(slot, sound_id, position, stack);
    slot as u32
}

/// Starts a sound in a free slot, registering it with the manager first.
///
/// # Original (untabled)
/// - Address: `0x80A5CA70` (`d_enemiesNP`), 244 bytes.
pub unsafe fn start_tracked_sound_80a5ca70(this: usize, sound_id: u32, arg5: u32, arg6: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = find_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A488);
    call3(0x8019_6190, manager, slot as u32, arg5);
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg6);
    slot as u32
}

/// Holds a sound: reuses its slot, or takes a free one.
///
/// # Original (untabled)
/// - Address: `0x80A5CB70` (`d_enemiesNP`), 328 bytes.
pub unsafe fn hold_sound_80a5cb70(this: usize, sound_id: u32, arg5: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let mut slot = find_slot_of(this, count, sound_id);
    if slot == 0 {
        slot = find_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg5);
    slot as u32
}

/// Holds a positioned sound.
///
/// # Original (untabled)
/// - Address: `0x80A5CCC0` (`d_enemiesNP`), 392 bytes.
pub unsafe fn hold_positioned_sound_80a5ccc0(this: usize, sound_id: u32, position: u32, arg6: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let count = read_u32(this + 0x54);
    let mut slot = find_slot_of(this, count, sound_id);
    if slot == 0 {
        slot = find_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg6);
    set_sound_position(slot, sound_id, position, stack);
    slot as u32
}

/// Holds a sound, registering it with the manager first.
///
/// # Original (untabled)
/// - Address: `0x80A5CE50` (`d_enemiesNP`), 340 bytes.
pub unsafe fn hold_tracked_sound_80a5ce50(this: usize, sound_id: u32, arg5: u32, arg6: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let mut slot = find_slot_of(this, count, sound_id);
    if slot == 0 {
        slot = find_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A488);
    call3(0x8019_6190, manager, slot as u32, arg5);
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg6);
    slot as u32
}

/// Prepares a sound in a free slot.
///
/// # Original (untabled)
/// - Address: `0x80A5CFB0` (`d_enemiesNP`), 232 bytes.
pub unsafe fn prepare_sound_80a5cfb0(this: usize, sound_id: u32, arg5: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = find_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B270, this as u32, slot as u32, sound_id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, sound_id, arg5);
    slot as u32
}

/// Collision with another actor: starts an effect or turns around.
///
/// # Original (untabled)
/// - Address: `0x80A5FC30` (`d_enemiesNP`), 440 bytes.
pub unsafe fn react_to_collision_80a5fc30(this: usize, arg4: usize, arg5: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B7_1C90u32);
    let other = read_u32(arg5 + 4) as usize;
    if in_state(other, data + 272) {
        let other = read_u32(arg5 + 4) as usize;
        let own_x = read_f32(this + 0xAC);
        let their_x = read_f32(other + 0xAC);
        let manager = read_u32(0x8042_9D5C);
        let direction = u32::from(!(their_x < own_x));
        call2(0x8006_A4B0, stack as u32, (this + 172) as u32);
        call4(0x8019_7F00, manager, 379, stack as u32, 0);
        call2(platform::rel(0x80A5_FDF0usize), this as u32, direction);
    } else if in_state(this, data + 80) || in_state(this, data + 16) {
        let side = read_u8(this + 0x348);
        let x = read_f32(arg4 + 0x5C);
        let flip = (side == 0 && x < read_f32(platform::rel(0x80B2_D238usize)))
            || (side == 1 && x > read_f32(platform::rel(0x80B2_D238usize)));
        if flip {
            let side = read_u8(this + 0x348);
            let value = read_f32(this + 0xE8);
            let side = u32::from(side ^ 1);
            write_u8(this + 0x348, side as u8);
            let table = platform::rel(0x80B2_D230usize);
            let word = read_u32(table + (side << 2) as usize);
            write_f32(this + 0xE8, -value);
            write_u8(this + 0x5B8, word as u8);
        }
    }
}

/// Sets up the blooper: colliders, models and the first state.
///
/// # Original (untabled)
/// - Address: `0x80A61550` (`d_enemiesNP`), 712 bytes.
pub unsafe fn create_80a61550(this: usize) -> u32 {
    let data = platform::rel(0x80B2_D2B0usize);
    let states = platform::rel(0x80B7_1EC0u32);
    call4(0x800B_86F0, (this + 1156) as u32, 4, 1, 1);
    call1(platform::rel(0x80A6_1830usize), this as u32);

    let mut visible = 1u8;
    if read_u8(0x8042_9D19) != 0 {
        let half = u32::from(read_u16(0x8042_9D18));
        let flags = read_u32(0x8042_A078) as usize;
        let _high = read_u32(flags);
        let low = read_u32(flags + 4);
        if low & half == 0 {
            visible = 0;
        }
    }
    write_u8(this + 0x72D, visible);

    write_u32(this + 0x6E4, 0);
    write_u32(this + 0x6E8, 0);
    write_u32(this + 0x6EC, 0x8000);
    write_u32(this + 0x6F0, 0);
    write_u32(this + 0x6F4, 0);
    write_u32(this + 0x6F8, -32768i32 as u32);
    write_u32(this + 0x6FC, 0);
    write_u32(this + 0x700, 0x8000);
    write_u32(this + 0x704, 0);
    call5(
        0x8006_D090,
        (this + 492) as u32,
        this as u32,
        (this + 1776) as u32,
        (this + 1764) as u32,
        (this + 1788) as u32,
    );

    let zero = read_f32(data + 0x128);
    let one = read_f32(data + 0x12C);
    write_f32(this + 0xD0, zero);
    write_f32(this + 0xD4, zero);
    write_f32(this + 0xD8, zero);
    write_f32(this + 0x11C, one);
    write_f32(this + 0x114, one);
    write_f32(this + 0xE8, zero);
    write_f32(this + 0xEC, zero);
    write_f32(this + 0xF0, zero);
    write_f32(this + 0xF4, zero);
    write_f32(this + 0xF8, zero);
    write_f32(this + 0xFC, zero);
    call3(0x8008_C3E0, (this + 328) as u32, this as u32, (data + 252) as u32);

    let visible = read_u8(this + 0x72D);
    let zero = read_f32(data + 0x128);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x71C, x);
    write_f32(this + 0x720, y);
    write_f32(this + 0x724, z);
    write_f32(this + 0x320, zero);
    write_f32(this + 0x324, zero);

    if visible != 0 {
        let scale = read_f32(data + 0x130);
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        call1(0x8008_C330, (this + 328) as u32);
        let kind = read_u32(this + 4) >> 28;
        write_u8(this + 0x731, kind as u8);
        if kind.wrapping_sub(1) <= 2 {
            let reach = read_f32(data + 0x134);
            let x = read_f32(this + 0xAC);
            let y = read_f32(this + 0xB0);
            let hit = platform::guest_fn!(0x8007_0BA0, fn(u32, f32, f32) -> u32)(0, add(reach, x), sub(y, reach));
            let wet = u8::from(hit & 0x0001_0000 != 0);
            write_u8(this + 0x72E, wet);
            let x = read_f32(this + 0xAC);
            let shift = read_f32(data + 0x134);
            let y = read_f32(this + 0xB0);
            let moved = add(x, shift);
            let z = read_f32(this + 0xB4);
            write_f32(this + 0x720, y);
            let first = read_f32(data + 0xD4);
            write_f32(this + 0xAC, moved);
            let second = read_f32(data + 0xD0);
            write_f32(this + 0x71C, moved);
            write_f32(this + 0x724, z);
            platform::guest_fn!(platform::rel(0x80A6_1A80usize), fn(u32, u32, u32, f32, f32))(
                this as u32, 7, 0, first, second,
            );
            change_state(this, states + 528);
        } else {
            let zero = read_f32(data + 0x128);
            let speed = read_f32(data + 0x24);
            write_f32(this + 0xE8, zero);
            write_f32(this + 0xF0, zero);
            write_f32(this + 0xEC, -speed);
            change_state(this, states + 16);
        }
    } else {
        write_f32(this + 0xDC, zero);
        write_f32(this + 0xE0, zero);
        write_f32(this + 0xE4, zero);
        write_u8(this + 0x731, 0);
        change_state(this, states + 464);
    }
    call_virtual(this, 0x60, 0x28C);
    call1(platform::rel(0x80A6_1C00usize), this as u32);
    call1(platform::rel(0x80A6_1D60usize), this as u32);
    write_u8(this + 0x730, 1);
    1
}

/// Copies a state's three member-pointer triples to the stack, where they stay
/// across the base constructor.
unsafe fn read_triples(source: usize, stack: usize) {
    let mut words = [0u32; 9];
    for (index, word) in words.iter_mut().enumerate() {
        *word = read_u32(source + index * 4);
    }
    for (index, word) in words.iter().enumerate() {
        write_u32(stack + index * 4, *word);
    }
}

/// The nine words of [`read_triples`] in the order the object takes them.
unsafe fn load_triples(stack: usize) -> [u32; 9] {
    let mut words = [0u32; 9];
    for (word, index) in words.iter_mut().zip([6usize, 7, 8, 3, 4, 5, 0, 1, 2]) {
        *word = read_u32(stack + index * 4);
    }
    words
}

/// Stores the triples into the state object, from `+0xC`.
unsafe fn store_triples(object: usize, words: [u32; 9]) {
    for (index, word) in words.iter().enumerate() {
        write_u32(object + 0xC + index * 4, *word);
    }
}

/// Static initialiser: builds the unit's 21 state objects and registers them.
///
/// # Original (untabled)
/// - Address: `0x80A64370` (`d_enemiesNP`), 4064 bytes.
pub unsafe fn init_states_80a64370() {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 198]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B4_82E0usize);
    let states = platform::rel(0x80B7_1EC0usize);
    const NAMES: [usize; 19] = [
        1580, 1612, 1640, 1672, 1704, 1740, 1772, 1800, 1828, 1860, 1896, 1936, 1968, 2008, 2048, 2088, 2128, 2160,
        2188,
    ];
    for (index, name) in NAMES.iter().enumerate() {
        let frame = stack + 720 - index * 36;
        let object = states + 16 + index * 64;
        read_triples(data + 824 + index * 36, frame);
        call2(0x8015_F7C0, object as u32, (data + name) as u32);
        let words = load_triples(frame);
        write_u32(object, platform::rel(0x80B4_8BFCu32));
        store_triples(object, words);
        call3(
            platform::rel(0x80A0_0160usize),
            object as u32,
            platform::rel(0x80A6_5350u32),
            (object - 16) as u32,
        );
    }

    let vtable = platform::rel(0x80B4_8BC8u32);
    let callback = platform::rel(0x80A6_53B0u32);

    read_triples(data + 1508, stack + 36);
    let extra = platform::guest_fn!(platform::rel(0x80A6_1540usize), fn() -> u32)();
    let object = states + 1228;
    call2(0x8015_F7C0, object as u32, (data + 2220) as u32);
    let words = load_triples(stack + 36);
    store_triples(object, words);
    write_u32(object, vtable);
    write_u32(object + 0x30, extra);
    call3(platform::rel(0x80A0_0160usize), object as u32, callback, (states + 1216) as u32);

    read_triples(data + 1544, stack);
    let extra = platform::guest_fn!(platform::rel(0x80A6_5410usize), fn() -> u32)();
    let object = states + 1292;
    call2(0x8015_F7C0, object as u32, (data + 2248) as u32);
    let words = load_triples(stack);
    store_triples(object, words);
    write_u32(object, vtable);
    write_u32(object + 0x30, extra);
    call3(platform::rel(0x80A0_0160usize), object as u32, callback, (states + 1280) as u32);
}

/// Places the model from the physics position and angles.
///
/// # Original (untabled)
/// - Address: `0x80A659A0` (`d_enemiesNP`), 392 bytes.
pub unsafe fn update_model_80a659a0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    if read_u8(this + 0x5BD) == 0 {
        return 1;
    }
    let timer = read_u8(this + 0x5C1);
    if timer < 0x30 && timer & 2 != 0 {
        return 1;
    }
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 32, x);
    write_f32(stack + 36, y);
    write_f32(stack + 40, z);
    let rx = read_u16(this + 0x100);
    write_u16(stack + 12, rx);
    let ry = read_u16(this + 0x102);
    write_u16(stack + 14, ry);
    let rz = read_u16(this + 0x104);
    write_u16(stack + 16, rz);
    call3(0x8006_4AF0, (stack + 32) as u32, (stack + 12) as u32, 1);
    let x = read_f32(stack + 32);
    let y = read_f32(stack + 36);
    let z = read_f32(stack + 40);
    let matrix = (this + 124) as u32;
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(matrix, x, y, z);
    let rz = read_u16(stack + 16);
    write_u16(stack + 8, rz);
    call2(0x8016_EEF0, matrix, (stack + 8) as u32);
    let ry = read_u16(stack + 14);
    write_u16(stack + 4, ry);
    call2(0x8016_EDD0, matrix, (stack + 4) as u32);
    let rx = read_u16(stack + 12);
    write_u16(stack, rx);
    call2(0x8016_ECB0, matrix, stack as u32);
    let model = (this + 1348) as u32;
    call2(0x8016_A170, model, matrix);

    let cz = read_f32(this + 0x46C);
    let cy = read_f32(this + 0x468);
    let cx = read_f32(this + 0x464);
    write_f32(stack + 20, cx);
    let k = read_f32(platform::rel(0x80B2_D4D4usize));
    write_f32(stack + 24, cy);
    write_f32(stack + 28, cz);
    let sx = read_f32(this + 0xDC);
    let dx = sub(cx, sx);
    write_f32(stack + 20, dx);
    let dx = platform::fmuls(f64::from(dx), f64::from(k));
    let sy = read_f32(this + 0xE0);
    let dy = sub(cy, sy);
    let out_x = add(dx, sx);
    write_f32(stack + 24, dy);
    let dy = platform::fmuls(f64::from(dy), f64::from(k));
    let sz = read_f32(this + 0xE4);
    write_f32(stack + 20, out_x);
    let out_y = add(dy, sy);
    let dz = sub(cz, sz);
    write_f32(stack + 24, out_y);
    let dz = platform::fmuls(f64::from(dz), f64::from(k));
    write_f32(stack + 28, add(dz, sz));
    call2(0x8016_A150, model, (stack + 20) as u32);
    call2(0x8016_A1A0, model, 0);
    call_virtual(this + 1348, 0, 0x14);
    1
}

/// Whether the actor is within the screen band of the object at `0x80429E00`.
///
/// # Original (untabled)
/// - Address: `0x80A69520` (`d_enemiesNP`), 128 bytes.
pub unsafe fn is_in_screen_band_80a69520(this: usize) -> u32 {
    if call1(0x8009_54A0, this as u32) == 0 {
        return 0;
    }
    let camera = read_u32(0x8042_9E00) as usize;
    let margin = read_f32(platform::rel(0x80B2_D728usize));
    let left = read_f32(camera + 0x38);
    let x = read_f32(this + 0xAC);
    if x < sub(left, margin) {
        return 0;
    }
    let width = read_f32(camera + 0x40);
    if x > add(margin, add(left, width)) {
        return 0;
    }
    1
}

/// The sound volume `0x80198FC0` takes, from a distance.
unsafe fn sound_distance(data: usize, distance: f64, divisor_at: usize) -> u32 {
    let divisor = read_f32(data + divisor_at);
    let scale = read_f32(data + 0x70);
    let ratio = (distance / f64::from(divisor)) as f32;
    crate::rel_fill::fctiwz(mul(scale, ratio))
}

/// Plays the looping sound of a pile from its position (`locals` at `stack`).
unsafe fn play_pile_sound_from_position(this: usize, data: usize, near: usize, far: usize, ids: (u32, u32), stack: usize) {
    let param = read_u32(this + 4);
    if (param >> 20) & 1 == 0 {
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 28, x);
        write_f32(stack + 32, y);
        write_f32(stack + 36, z);
        let distance = platform::guest_fn!(platform::rel(near), fn(u32) -> f64)(this as u32);
        let divisor = read_f32(data + 0x74);
        let scale = read_f32(data + 0x70);
        let ratio = (distance / f64::from(divisor)) as f32;
        let manager = read_u32(0x8042_9D60);
        let value = crate::rel_fill::fctiwz(mul(scale, ratio));
        write_u32(stack + 40, 0xFFF8_0000);
        write_u32(stack + 44, value);
        let volume = read_u32(stack + 44);
        call2(0x8006_A4B0, (stack + 8) as u32, (stack + 28) as u32);
        call5(0x8019_8FC0, manager, ids.0, (stack + 8) as u32, volume as u16 as i16 as u32, 0);
    } else {
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 16, x);
        write_f32(stack + 20, y);
        write_f32(stack + 24, z);
        let distance = platform::guest_fn!(platform::rel(far), fn(u32) -> f64)(this as u32);
        let value = sound_distance(data, distance, 0x78);
        write_u32(stack + 40, 0xFFF8_0000);
        write_u32(stack + 44, value);
        let volume = read_u32(stack + 44) as u16 as i16;
        if i32::from(volume) < 600 {
            let manager = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (stack + 16) as u32);
            call5(0x8019_8FC0, manager, ids.1, stack as u32, volume as u32, 0);
        }
    }
}

/// Plays the looping sound of a pile from the screen centre's side.
unsafe fn play_pile_sound_from_screen(this: usize, data: usize, near: usize, far: usize, ids: (u32, u32), stack: usize) {
    let param = read_u32(this + 4);
    if (param >> 20) & 1 == 0 {
        let x = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
        write_f32(stack + 28, x);
        let y = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
        write_f32(stack + 32, y);
        let z = read_f32(this + 0xB4);
        write_f32(stack + 36, z);
        let distance = platform::guest_fn!(platform::rel(near), fn(u32) -> f64)(this as u32);
        let divisor = read_f32(data + 0x74);
        let scale = read_f32(data + 0x70);
        let ratio = (distance / f64::from(divisor)) as f32;
        let manager = read_u32(0x8042_9D60);
        let value = crate::rel_fill::fctiwz(mul(scale, ratio));
        write_u32(stack + 40, 0xFFF8_0000);
        write_u32(stack + 44, value);
        let volume = read_u32(stack + 44);
        call2(0x8006_A4B0, (stack + 8) as u32, (stack + 28) as u32);
        call5(0x8019_8FC0, manager, ids.0, (stack + 8) as u32, volume as u16 as i16 as u32, 0);
    } else {
        let x = read_f32(this + 0xAC);
        write_f32(stack + 16, x);
        let y = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
        write_f32(stack + 20, y);
        let z = read_f32(this + 0xB4);
        write_f32(stack + 24, z);
        let distance = platform::guest_fn!(platform::rel(far), fn(u32) -> f64)(this as u32);
        let value = sound_distance(data, distance, 0x78);
        write_u32(stack + 40, 0xFFF8_0000);
        write_u32(stack + 44, value);
        let volume = read_u32(stack + 44) as u16 as i16;
        if i32::from(volume) < 600 {
            let manager = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (stack + 16) as u32);
            call5(0x8019_8FC0, manager, ids.1, stack as u32, volume as u32, 0);
        }
    }
}

/// Plays the pile's sound, louder the closer it is to the screen.
///
/// # Original (untabled)
/// - Address: `0x80A698E0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn play_sound_80a698e0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_D6C0usize);
    play_pile_sound_from_position(this, data, 0x80A6_95A0, 0x80A6_9600, (742, 737), stack);
}

/// Plays the pile's sound placed at the screen centre.
///
/// # Original (untabled)
/// - Address: `0x80A69B40` (`d_enemiesNP`), 292 bytes.
pub unsafe fn play_screen_sound_80a69b40(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_D6C0usize);
    play_pile_sound_from_screen(this, data, 0x80A6_95A0, 0x80A6_9600, (744, 739), stack);
}

/// The pile's fall: drop, wait, then rise back.
///
/// # Original (untabled)
/// - Address: `0x80A69CD0` (`d_enemiesNP`), 320 bytes.
pub unsafe fn move_down_cycle_80a69cd0(this: usize) {
    let data = platform::rel(0x80B2_D6C0usize);
    let step = read_u32(this + 0x360);
    if step == 1 {
        call_virtual(this, 0x60, 0x2B4);
        let y = read_f32(this + 0xB0);
        let speed = read_f32(this + 0x10C);
        let home = read_f32(this + 0x5E8);
        let depth = read_f32(data + 0x7C);
        let y = sub(y, speed);
        let bottom = sub(home, depth);
        write_f32(this + 0xB0, y);
        if y <= bottom {
            let stop = read_f32(data + 0x54);
            write_u16(this + 0x500, 60);
            write_f32(this + 0x10C, stop);
            write_f32(this + 0xB0, bottom);
            write_u32(this + 0x360, 2);
        }
    } else if step == 2 {
        if read_u16(this + 0x500) == 0 {
            write_u32(this + 0x360, 3);
        }
    } else if step == 3 {
        call_virtual(this, 0x60, 0x2B4);
        let y = read_f32(this + 0xB0);
        let speed = read_f32(this + 0x10C);
        let extra = read_u32(this + 0x694);
        write_f32(this + 0xB0, sub(y, speed));
        if extra != 0 {
            call1(platform::rel(0x80A6_97A0usize), this as u32);
        }
        let home = read_f32(this + 0x5E8);
        let margin = read_f32(data + 0x74);
        let y = read_f32(this + 0xB0);
        let target = sub(home, margin);
        if y <= target {
            let wait = read_u32(this + 0x698);
            write_f32(this + 0xB0, target);
            write_u16(this + 0x500, wait as u16);
            change_state(this, 0x8035_3C24);
        }
    }
}

/// Plays the pile's sound, louder the closer it is to the screen.
///
/// # Original (untabled)
/// - Address: `0x80A6ADA0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn play_sound_80a6ada0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_D778usize);
    play_pile_sound_from_position(this, data, 0x80A6_AAD0, 0x80A6_AA60, (742, 737), stack);
}

/// Plays the pile's sound placed at the screen centre.
///
/// # Original (untabled)
/// - Address: `0x80A6B000` (`d_enemiesNP`), 292 bytes.
pub unsafe fn play_screen_sound_80a6b000(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_D778usize);
    play_pile_sound_from_screen(this, data, 0x80A6_AAD0, 0x80A6_AA60, (744, 739), stack);
}

/// The pile's rise: go up, wait, then come back down.
///
/// # Original (untabled)
/// - Address: `0x80A6B1A0` (`d_enemiesNP`), 320 bytes.
pub unsafe fn move_up_cycle_80a6b1a0(this: usize) {
    let data = platform::rel(0x80B2_D778usize);
    let step = read_u32(this + 0x360);
    if step == 1 {
        call_virtual(this, 0x60, 0x2B4);
        let y = read_f32(this + 0xB0);
        let speed = read_f32(this + 0x10C);
        let depth = read_f32(data + 0x7C);
        let home = read_f32(this + 0x5E8);
        let y = add(y, speed);
        let top = add(depth, home);
        write_f32(this + 0xB0, y);
        if y >= top {
            let stop = read_f32(data + 0x54);
            write_u16(this + 0x500, 60);
            write_f32(this + 0x10C, stop);
            write_f32(this + 0xB0, top);
            write_u32(this + 0x360, 2);
        }
    } else if step == 2 {
        if read_u16(this + 0x500) == 0 {
            write_u32(this + 0x360, 3);
        }
    } else if step == 3 {
        call_virtual(this, 0x60, 0x2B4);
        let y = read_f32(this + 0xB0);
        let speed = read_f32(this + 0x10C);
        let extra = read_u32(this + 0x694);
        write_f32(this + 0xB0, add(y, speed));
        if extra != 0 {
            call1(platform::rel(0x80A6_AC60usize), this as u32);
        }
        let margin = read_f32(data + 0x74);
        let home = read_f32(this + 0x5E8);
        let y = read_f32(this + 0xB0);
        let target = add(margin, home);
        if y >= target {
            let wait = read_u32(this + 0x698);
            write_f32(this + 0xB0, target);
            write_u16(this + 0x500, wait as u16);
            change_state(this, 0x8035_3C24);
        }
    }
}

/// Picks the height to settle at, searching downwards for water.
///
/// # Original (untabled)
/// - Address: `0x80A6F500` (`d_enemiesNP`), 468 bytes.
pub unsafe fn find_surface_80a6f500(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_DA30usize);
    let random = call1(0x800B_2EE0, 8);
    write_u32(this + 0x854, random);
    call1(0x8007_2BC0, (this + 492) as u32);
    if read_u32(this + 0x274) & 0x0001_0000 != 0 {
        let y = read_f32(this + 0xB0);
        write_f32(this + 0x850, y);
        return;
    }
    let stage = read_u32(0x8042_A1C8) as usize;
    let file = read_u32(0x8042_9E98);
    let area = u32::from(read_u8(stage + 0x120E));
    let mut course = file.wrapping_add(area.wrapping_mul(944));
    if read_u32(course as usize + 0x2C) == 0 {
        course = 0;
    }
    let zone = u32::from(read_u8(this + 0x349));
    call3(0x8008_E410, course, zone, stack as u32);
    let top = read_f32(stack + 4);
    let size = read_f32(stack + 12);
    let mut height = read_f32(this + 0xB0);
    let bottom = sub(top, size);
    let half = read_f32(data + 0x78);
    let first = read_f32(data + 0x7C);
    let step = read_f32(data + 0x3C);
    let second = read_f32(data + 0x40);

    let probe = |height: f32| {
        // Water or lava at this height.
        let x = read_f32(this + 0xAC);
        platform::guest_fn!(0x8007_0BA0, fn(u32, f32, f32) -> u32)(0, x, height) & 0x8001 != 0
    };
    let mut found = false;
    for _ in 0..24 {
        if probe(sub(height, half)) {
            if sub(height, first) <= bottom {
                found = true;
                break;
            }
            if probe(sub(sub(height, step), half)) && probe(sub(sub(height, second), half)) {
                found = true;
                break;
            }
        }
        height = sub(height, step);
    }
    if found {
        write_f32(this + 0x850, height);
    } else {
        call2(0x8006_4D10, this as u32, 0);
    }
}

/// Moves with the physics and changes state when the animation ends.
///
/// # Original (untabled)
/// - Address: `0x80A6F960` (`d_enemiesNP`), 508 bytes.
pub unsafe fn run_attack_80a6f960(this: usize) {
    call_virtual(this + 1348, 0, 0x1C);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call_virtual(this, 0x60, 0x300) == 0 {
        if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
            let value = read_f32(platform::rel(0x80B2_DA80usize));
            write_f32(this + 0xEC, value);
        }
        if call2(0x8006_FA40, (this + 492) as u32, 0) != 0 {
            let x = read_f32(this + 0xB8);
            let y = read_f32(this + 0xBC);
            let z = read_f32(this + 0xC0);
            write_f32(this + 0xAC, x);
            write_f32(this + 0xB0, y);
            write_f32(this + 0xB4, z);
        }
    }
    let animation = (this + 1412) as u32;
    if call1(0x8016_9020, animation) != 0 {
        let kind = read_u32(this + 0x858);
        let rest = platform::rel(0x80B7_29A4u32);
        if kind == 2 {
            change_state(this, rest);
        } else if kind == 1 && read_u32(this + 0x860) == 1 && read_u32(this + 0x85C) == 1 {
            change_state(this, rest);
        } else if call1(0x800B_2EE0, 2) == 0 {
            change_state(this, rest);
        } else {
            change_state(this, 0x8035_2C74);
        }
    } else {
        let frame = platform::guest_fn!(0x8016_8080, fn(u32) -> f64)(animation);
        let mark = read_f32(platform::rel(0x80B2_DAC8usize));
        if f64::from(mark) == frame {
            call_virtual(this, 0x60, 0x2F8);
        }
    }
}

/// Removes the collider of every segment.
///
/// # Original (untabled)
/// - Address: `0x80A70C60` (`d_enemiesNP`), 104 bytes.
pub unsafe fn delete_segments_80a70c60(this: usize) -> u32 {
    let mut segment = this + 1348;
    let mut index = 0i32;
    while index < read_u32(this + 0x540).wrapping_add(1) as i32 {
        call1(0x800B_6520, segment as u32);
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
    1
}

/// Draws every segment unless the draw is being skipped.
///
/// # Original (untabled)
/// - Address: `0x80A70CE0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn draw_segments_80a70ce0(this: usize) -> u32 {
    let current = call1(0x8016_A5D0, this as u32);
    if read_u32(this + 0x538) != current {
        let mut segment = this + 1348;
        let mut index = 0i32;
        while index < read_u32(this + 0x540).wrapping_add(1) as i32 {
            call_virtual(segment, 0, 0x10);
            call_virtual(segment + 72, 0, 0x10);
            call_virtual(segment + 8, 0, 0x10);
            call1(0x8008_C380, (segment + 196) as u32);
            call1(0x8008_C380, (segment + 360) as u32);
            segment = read_u32(segment + 0x238) as usize;
            index += 1;
        }
    }
    1
}

/// Registers both colliders of every segment.
///
/// # Original (untabled)
/// - Address: `0x80A71A10` (`d_enemiesNP`), 108 bytes.
pub unsafe fn enter_colliders_80a71a10(this: usize) {
    let mut segment = this + 1348;
    let mut index = 0i32;
    while index < read_u32(this + 0x540).wrapping_add(1) as i32 {
        call1(0x8008_C330, (segment + 196) as u32);
        call1(0x8008_C330, (segment + 360) as u32);
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Updates the segments and breaks them one at a time, tail by tail.
///
/// # Original (untabled)
/// - Address: `0x80A72600` (`d_enemiesNP`), 436 bytes.
pub unsafe fn break_segments_80a72600(this: usize) {
    let mut segment = this + 1348;
    let mut index = 0i32;
    while index < read_u32(this + 0x540).wrapping_add(1) as i32 {
        call_virtual(segment + 8, 0, 0x1C);
        if index < read_u32(this + 0x93C) as i32 {
            call_virtual(segment, 0, 0x44);
        }
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
    let step = read_u32(this + 0x360);
    if step == 1 {
        if read_u16(this + 0x500) != 0 {
            return;
        }
        let broken = read_u32(this + 0x93C) as i32;
        let mut segment = this + 1348;
        if broken > 0 {
            // The original follows the links eight at a time, then the rest.
            let eights = if broken > 8 && broken <= 0x7FFF_FFFE { ((broken - 8 + 7) as u32 >> 3) * 8 } else { 0 };
            for _ in 0..eights {
                segment = read_u32(segment + 0x238) as usize;
            }
            let broken = read_u32(this + 0x93C) as i32;
            for _ in eights as i32..broken {
                segment = read_u32(segment + 0x238) as usize;
            }
        }
        call_virtual(segment, 0, 0x40);
        let broken = read_u32(this + 0x93C);
        let count = read_u32(this + 0x540);
        let broken = broken.wrapping_add(1);
        write_u32(this + 0x93C, broken);
        if (broken as i32) < count.wrapping_add(1) as i32 {
            write_u16(this + 0x500, 7);
        } else {
            write_u16(this + 0x500, 180);
            write_u32(this + 0x360, 2);
        }
    } else if step == 2 && read_u16(this + 0x500) == 0 {
        call2(0x8006_4D10, this as u32, 1);
    }
}

/// The two words of `1 << index`, from the 64-bit shift helper.
unsafe fn bit_mask(index: u32) -> (u32, u32) {
    let mask = platform::guest_fn!(0x802D_D1EC, fn(u32, u32, u32) -> u64)(0, 1, index);
    ((mask >> 32) as u32, mask as u32)
}

/// Sets up from the parameters; returns 2 when it must not exist.
///
/// # Original (untabled)
/// - Address: `0x80A76B10` (`d_enemiesNP`), 936 bytes.
pub unsafe fn create_80a76b10(this: usize) -> u32 {
    let data = platform::rel(0x80B2_DCE8usize);
    let profile = read_u16(this + 0x8);
    let stage = read_u32(0x8042_A1C8) as usize;
    write_u32(this + 0x88C, 0);
    write_u32(this + 0x884, 0);
    if profile == 0x49 {
        write_u32(this + 0x88C, 1);
        write_u32(this + 0x884, 1);
    } else if profile == 0x4A {
        write_u32(this + 0x88C, 2);
        write_u32(this + 0x884, 2);
    } else if profile == 0x4B {
        write_u32(this + 0x88C, 3);
        write_u32(this + 0x884, 0);
    } else if profile == 0x4C {
        write_u32(this + 0x88C, 4);
        write_u32(this + 0x884, 0);
    }
    call1(platform::rel(0x80A7_71D0usize), this as u32);

    let param = read_u32(this + 4);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x844, x);
    write_f32(this + 0x848, y);
    write_f32(this + 0x84C, z);
    write_u32(this + 0x864, 2);
    if (param >> 30) & 1 != 0 {
        let manager = read_u32(0x8042_A1C8) as usize;
        let mode = read_u32(0x8031_5B98);
        let world = read_u8(manager + 0x120C);
        let course = read_u8(manager + 0x120D);
        if !(mode == 4 && world == 5 && course == 5) {
            let save = read_u32(0x8042_9F7C) as usize;
            if (read_u32(save + 0xAF4) as i32) < 0 {
                return 2;
            }
        }
    }

    let count = param & 0xF;
    write_u32(this + 0x874, count);
    if count >= 2 {
        write_u32(this + 0x874, 1);
    }
    let kind = read_u32(this + 0x884);
    write_u32(this + 0x878, (param >> 8) & 0xF);
    let shifted = (param >> 4) & 0xF;
    let special = (param >> 20) & 0xF;
    write_u32(this + 0x880, (param >> 12) & 0xF);
    write_u32(this + 0x888, (param >> 28) & 1);
    write_u32(this + 0x87C, 54);
    write_u16(this + 0x870, ((param >> 16) & 0xF) as u16);
    write_u32(this + 0x86C, (param >> 31) & 1);
    if kind == 0 {
        write_u32(this + 0x890, (param >> 24) & 7);
    } else if kind == 2 && (param >> 24) & 7 != 0 {
        write_u32(this + 0x884, 3);
    }

    let hanging = read_u16(this + 0x870);
    let speed_x = read_f32(data + 0x88);
    let speed_y = read_f32(data + 0x8C);
    write_f32(this + 0x320, speed_x);
    write_f32(this + 0x324, speed_y);
    if hanging != 0 {
        if read_u32(this + 0x874) == 0 {
            let y = read_f32(this + 0xB0);
            let lift = read_f32(data + 0x90);
            write_f32(this + 0xB0, add(y, lift));
        } else {
            let y = read_f32(this + 0xB0);
            let lift = read_f32(data + 0x90);
            write_u16(this + 0x104, 0x8000);
            write_f32(this + 0xB0, sub(y, lift));
        }
        let zero = read_f32(data + 0x94);
        write_f32(this + 0x318, zero);
        write_f32(this + 0x31C, zero);
    }
    if special != 0 {
        write_u32(this + 0x87C, 0);
    }
    if shifted != 0 {
        let x = read_f32(this + 0xAC);
        let shift = read_f32(data + 0x8C);
        write_f32(this + 0xAC, add(x, shift));
    }

    if read_u32(this + 0x878) == 0 {
        let items = read_u32(0x8042_9F30);
        let area = u32::from(read_u8(stage + 0x120E));
        let x = read_f32(this + 0x844);
        let y = read_f32(this + 0x848);
        let taken = platform::guest_fn!(0x800B_0FD0, fn(u32, u32, f32, f32) -> u32)(items, area, x, y);
        if taken & 0xFFFF != 0 {
            let flag = read_u32(0x8042_9D14) as usize;
            let value = read_u8(flag);
            write_u8(flag, value | 1);
            return 2;
        }
    }

    if read_u32(this + 0x884) == 0 {
        if special != 0 {
            write_u32(this + 0x85C, 0);
        } else {
            write_u32(this + 0x85C, 1);
        }
    } else {
        write_u32(this + 0x85C, 0);
    }

    if read_u16(this + 0x870) == 0 {
        if read_u32(this + 0x874) == 1 {
            let x = read_f32(this + 0xAC);
            let shift = read_f32(data + 0x98);
            let y = read_f32(this + 0xB0);
            let x = sub(x, shift);
            write_u16(this + 0x104, 0x8000);
            let y = add(y, shift);
            write_f32(this + 0xAC, x);
            write_f32(this + 0xB0, y);
        } else {
            let y = read_f32(this + 0xB0);
            let shift = read_f32(data + 0x98);
            write_f32(this + 0xB0, sub(y, shift));
        }
    }

    let players = read_u8(0x8042_9D19);
    if players != 0 {
        write_u16(this + 0x89E, u16::from(players).wrapping_sub(1));
    } else {
        write_u16(this + 0x89E, 0);
    }
    let index = u32::from(read_u8(0x8042_9D18));
    if index != 0 {
        let (high, low) = bit_mask(index - 1);
        let first = read_u32(0x8042_9D20);
        let second = read_u32(0x8042_9D24);
        write_u32(0x8042_9D20, first & !high);
        write_u32(0x8042_9D24, second & !low);
    }
    call1(platform::rel(0x80A7_7A50usize), this as u32);
    call1(0x8007_F900, (this + 1876) as u32);
    call1(platform::rel(0x80A7_7C30usize), this as u32);
    write_u8(this + 0x8A8, 0xFF);
    1
}

/// Per-frame setup before the states run.
///
/// # Original (untabled)
/// - Address: `0x80A76EC0` (`d_enemiesNP`), 392 bytes.
pub unsafe fn pre_execute_80a76ec0(this: usize) -> u32 {
    let mut active = true;
    if read_u8(this + 0x354) != 0 {
        call1(0x8007_F950, (this + 1876) as u32);
        let owner = u32::from(read_u8(this + 0x354));
        let (high, low) = bit_mask(owner.wrapping_sub(1));
        let flags = read_u32(0x8042_A078) as usize;
        let first = read_u32(flags);
        let second = read_u32(flags + 4);
        if (first & high) | (second & low) != 0 {
            write_u8(this + 0x124, 1);
            call1(0x8007_F900, (this + 1876) as u32);
        } else {
            active = false;
            write_u8(this + 0x124, 0);
        }
    }
    if active {
        call_virtual(this + 0x394, 0, 0x10);
        call1(0x8007_FDA0, (this + 1876) as u32);
    }
    if in_state(this, platform::rel(0x80B7_2E28u32)) {
        if read_u8(this + 0x8AE) == 0 {
            if read_u16(this + 0x870) == 0 {
                call2(0x8006_4F50, this as u32, 0);
            }
        } else {
            let player = call1(0x8016_2590, this as u32) as usize;
            if player != 0 {
                let x = read_f32(player + 0x8E0);
                write_f32(this + 0xAC, x);
                let y = read_f32(player + 0x8E4);
                write_f32(this + 0xB0, y);
                let z = read_f32(player + 0x8E8);
                write_f32(this + 0xB4, z);
                let scale = read_f32(player + 0x8F8);
                write_f32(this + 0xDC, scale);
                write_f32(this + 0xE0, scale);
                write_f32(this + 0xE4, scale);
            }
        }
    }
    write_u16(this + 0x8A0, 0);
    write_u8(this + 0x8A7, 0xFF);
    write_u8(this + 0x8A9, 0xFF);
    write_u8(this + 0x8AA, 0xFF);
    write_u8(this + 0x8AB, 0xFF);
    write_u8(this + 0x8AC, 0xFF);
    write_u16(this + 0x89C, 0);
    call1(platform::rel(0x80A7_8000usize), this as u32);
    1
}

/// Builds the model matrix and reads the mouth position from it.
///
/// # Original (untabled)
/// - Address: `0x80A77050` (`d_enemiesNP`), 320 bytes.
pub unsafe fn update_model_80a77050(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_DCE8usize);
    if read_u8(this + 0x8AD) != 0 {
        return 1;
    }
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    let matrix = (this + 124) as u32;
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(matrix, x, y, z);
    let ry = read_u16(this + 0x102);
    write_u16(stack + 8, ry);
    call2(0x8016_EDD0, matrix, (stack + 8) as u32);
    let rx = read_u16(this + 0x100);
    write_u16(stack + 4, rx);
    call2(0x8016_ECB0, matrix, (stack + 4) as u32);
    let a = read_f32(data + 0x88);
    let b = read_f32(data + 0x8C);
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))((stack + 64) as u32, a, b, a);
    call3(0x801C_0540, matrix, (stack + 64) as u32, matrix);
    let rz = read_u16(this + 0x104);
    write_u16(stack, rz);
    call2(0x8016_EEF0, matrix, stack as u32);
    let a = read_f32(data + 0x88);
    let b = read_f32(data + 0x9C);
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))((stack + 16) as u32, a, b, a);
    call3(0x801C_0540, matrix, (stack + 16) as u32, matrix);
    let model = (this + 1348) as u32;
    call2(0x8016_A170, model, matrix);
    call2(0x8016_A150, model, (this + 220) as u32);
    call2(0x8016_A1A0, model, 0);
    call_virtual(this + 1348, 0, 0x14);
    call3(0x8016_8180, model, 0, (stack + 112) as u32);
    let pz = read_f32(stack + 156);
    let py = read_f32(stack + 140);
    let px = read_f32(stack + 124);
    write_f32(this + 0x850, px);
    write_f32(this + 0x854, py);
    write_f32(this + 0x858, pz);
    1
}

/// Removes every collider, then runs the class's own cleanup.
///
/// # Original (untabled)
/// - Address: `0x80A7A690` (`d_enemiesNP`), 112 bytes.
pub unsafe fn delete_colliders_80a7a690(this: usize) -> u32 {
    call1(0x8008_C380, (this + 328) as u32);
    let mut group = this + 1716;
    let end = this + 3356;
    loop {
        let mut collider = group;
        let group_end = group + 820;
        loop {
            call1(0x8008_C380, collider as u32);
            collider += 164;
            if collider >= group_end {
                break;
            }
        }
        group += 820;
        if group >= end {
            break;
        }
    }
    call1(platform::rel(0x80A7_A640usize), this as u32)
}

/// Builds the ice shapes of the nine parts and creates them.
///
/// # Original (untabled)
/// - Address: `0x80A7B0C0` (`d_enemiesNP`), 640 bytes.
pub unsafe fn create_ice_80a7b0c0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 206]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x80B2_DDF0usize);
    let infos = stack + 144;
    let destructor = platform::rel(0x80A0_B5A0u32);
    call5(0x802D_C9A0, infos as u32, platform::rel(0x80A7_B340u32), destructor, 60, 9);

    let mut width = read_f32(data + 0x30);
    let factor = read_f32(data + 0x260);
    write_u32(infos, 4096);
    let product = mul(factor, width);
    let divisor = read_f32(0x8035_8B68);
    let y = read_f32(this + 0x624);
    let x = read_f32(this + 0x620);
    let quotient = div(product, divisor);
    let x_offset = read_f32(data + 0x338);
    let extra = read_f32(data + 0x270);
    let z = read_f32(this + 0x61C);
    let size = read_f32(data + 0x33C);
    let y = sub(y, width);
    let x = sub(x, x_offset);
    write_f32(infos + 4, z);
    let tall = add(extra, quotient);
    let drop = read_f32(data + 0x340);
    write_f32(infos + 8, x);
    let small = read_f32(data + 0x344);
    write_f32(infos + 12, y);
    let grow = read_f32(data + 0x38);
    write_f32(infos + 16, size);
    write_f32(infos + 20, size);
    write_f32(infos + 24, tall);

    let mut info = infos;
    for index in 0..6usize {
        width = add(width, grow);
        info += 60;
        write_u32(info, 0x10_1000);
        let part = u32::from(read_u8(data + 812 + index));
        call3(0x8016_8180, (this + 1348) as u32, part, (stack + 96) as u32);
        call2(0x8016_F130, (stack + 96) as u32, (info + 4) as u32);
        let product = mul(factor, width);
        let divisor = read_f32(0x8035_8B68);
        let pos_x = read_f32(info + 8);
        let ratio = div(product, divisor);
        let pos_x = sub(pos_x, drop);
        let tall = add(small, ratio);
        write_f32(info + 8, pos_x);
        let pos_y = read_f32(info + 12);
        write_f32(info + 12, sub(pos_y, width));
        write_f32(info + 16, small);
        write_f32(info + 20, small);
        write_f32(info + 24, tall);
    }

    let drop = read_f32(data + 0x34C);
    let factor = read_f32(data + 0x260);
    let base = read_f32(data + 0x270);
    let small = read_f32(data + 0x350);
    let grow = read_f32(data + 0x38);
    for index in 0..2usize {
        info += 60;
        write_u32(info, 0x10_1000);
        width = add(width, grow);
        let part = u32::from(read_u8(data + 820 + index));
        call3(0x8016_8180, (this + 1348) as u32, part, (stack + 48) as u32);
        let b = read_f32(data + 0x30);
        let a = read_f32(data + 0x348);
        platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(stack as u32, a, b, b);
        call3(0x801C_0540, (stack + 48) as u32, stack as u32, (stack + 48) as u32);
        call2(0x8016_F130, (stack + 48) as u32, (info + 4) as u32);
        let product = mul(factor, width);
        let divisor = read_f32(0x8035_8B68);
        let pos_x = read_f32(info + 8);
        let ratio = div(product, divisor);
        let pos_x = sub(pos_x, drop);
        let tall = add(base, ratio);
        write_f32(info + 8, pos_x);
        let pos_y = read_f32(info + 12);
        write_f32(info + 12, sub(pos_y, width));
        write_f32(info + 16, small);
        write_f32(info + 20, small);
        write_f32(info + 24, tall);
    }

    let result = call3(0x800B_8700, (this + 1156) as u32, infos as u32, 9);
    call4(0x802D_CA98, infos as u32, destructor, 60, 9);
    result
}

/// Spawns the effects of a hit on this actor's own collider.
///
/// # Original (untabled)
/// - Address: `0x80A7B910` (`d_enemiesNP`), 256 bytes.
pub unsafe fn hit_effects_80a7b910(this: usize, collider: u32, arg5: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    if (this + 328) as u32 != collider {
        return 1;
    }
    call2(0x8006_CED0, (stack + 12) as u32, this as u32);
    let x = read_f32(stack + 12);
    let back = read_f32(platform::rel(0x80B2_E050usize));
    let z = read_f32(stack + 20);
    let x = sub(x, back);
    let y = read_f32(stack + 16);
    write_f32(stack + 4, y);
    let step = read_f32(platform::rel(0x80B2_E0B8usize));
    write_f32(stack + 12, x);
    write_f32(stack, x);
    write_f32(stack + 8, z);
    for _ in 0..2 {
        let start = read_f32(stack + 12);
        write_f32(stack, start);
        for _ in 0..2 {
            let manager = read_u32(0x8042_9D40);
            call4(0x8006_6740, manager, stack as u32, 5, 0);
            let x = read_f32(stack);
            write_f32(stack, add(x, step));
        }
        let y = read_f32(stack + 4);
        write_f32(stack + 4, add(y, step));
    }
    call3(0x8009_F9D0, this as u32, collider, arg5)
}
