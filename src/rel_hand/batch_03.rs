//! `d_basesNP` functions with loops, shared tails and other odd shapes, written by hand
//! from the listings (batch 03).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call0, call1, call2, call3, call4, call5, call6, read_f32, read_u16, read_u32, read_u8, rel,
    write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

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

/// The double the compiler builds to turn a signed word into a float.
fn signed_double(value: u32) -> f64 {
    f64::from_bits(0x4330_0000_0000_0000 | u64::from(value ^ 0x8000_0000))
}

/// The double the compiler builds to turn an unsigned word into a float.
fn unsigned_double(value: u32) -> f64 {
    f64::from_bits(0x4330_0000_0000_0000 | u64::from(value))
}

unsafe fn read_f64(addr: usize) -> f64 {
    let high = read_u32(addr);
    let low = read_u32(addr + 4);
    f64::from_bits((u64::from(high) << 32) | u64::from(low))
}

/// A signed halfword, sign-extended to a register.
unsafe fn read_s16(addr: usize) -> u32 {
    read_u16(addr) as i16 as i32 as u32
}

/// The method at `slot` of the table whose pointer is at `object + table`.
unsafe fn vmethod(object: usize, table: usize, slot: usize) -> usize {
    let vtable = read_u32(object + table) as usize;
    read_u32(vtable + slot) as usize
}

/// Records `value` under `+0x04`'s count if it is one of the listed ids and not yet seen.
///
/// # Original (untabled)
/// - Address: `0x806A7D80` (`d_basesNP`), 340 bytes.
pub unsafe fn mark_listed_id_806a7d80(this: usize, value: u32) -> u32 {
    let mut index = 0u32;
    let mut offset = 0u32;
    while (index as i32) < (read_u32(this + 4) as i32) {
        if !((index as i32) >= 0 && (index as i32) < (read_u32(this + 0x10) as i32)) {
            call1(vmethod(this + 0xC, 0, 0x18), (this + 0xC) as u32);
        }
        let flags = read_u32(this + 0x14) as usize;
        if read_u8(flags + index as usize) & 1 == 0 {
            if !((index as i32) >= 0 && (index as i32) < (read_u32(this + 4) as i32)) {
                call1(vmethod(this, 0, 0x18), this as u32);
            }
            if value == read_u32(this + 8).wrapping_add(offset) {
                if !((index as i32) >= 0 && (index as i32) < (read_u32(this + 0x10) as i32)) {
                    call1(vmethod(this + 0xC, 0, 0x18), (this + 0xC) as u32);
                }
                let flags = read_u32(this + 0x14) as usize;
                let flag = read_u8(flags + index as usize);
                write_u8(flags + index as usize, flag | 1);
                let count = read_u32(this + 0x18);
                write_u32(this + 0x18, count.wrapping_add(1));
                return 1;
            }
        }
        offset = offset.wrapping_add(4);
        index = index.wrapping_add(1);
    }
    0
}

/// Sets up a fall step, clears the 112 words at `+0x428` and enters a state.
///
/// # Original (untabled)
/// - Address: `0x806A87B0` (`d_basesNP`), 396 bytes.
pub unsafe fn init_fall_806a87b0(this: usize) -> u32 {
    let bias = read_f64(rel(0x807C_A4C8usize));
    let height = read_f32(rel(0x807C_A4C0usize));
    let y = read_f32(this + 0xB0);
    let steps = platform::fsubs(signed_double(56), bias);
    let x = read_f32(this + 0xAC);
    let drop = read_f32(rel(0x807C_A4BCusize));
    write_f32(this + 0x414, x);
    let speed = div(height, steps);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x418, y);
    write_f32(this + 0x41C, z);
    write_f32(this + 0x424, speed);
    write_f32(this + 0x420, sub(y, drop));
    for index in 0..112usize {
        write_u32(this + 0x428 + index * 4, 0);
    }
    call2(vmethod(this, 0x60, 0xD4), this as u32, rel(0x8082_BB48u32));
    1
}

/// Runs the models, plays a sound and advances the two-step wait state.
///
/// # Original (untabled)
/// - Address: `0x806AA590` (`d_basesNP`), 476 bytes.
pub unsafe fn run_wait_806aa590(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(vmethod(this, 0x544, 0x1C), (this + 0x544) as u32);
    call1(vmethod(this, 0x5BC, 0x1C), (this + 0x5BC) as u32);
    call1(vmethod(this, 0x638, 0x1C), (this + 0x638) as u32);
    call1(vmethod(this, 0x60, 0x2B8), this as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    call2(vmethod(this, 0x60, 0x70), (stack + 16) as u32, this as u32);
    let id = read_u32(this);
    let sound = read_u32(0x8042_9D5C);
    call2(0x8006_A3F0, stack as u32, (stack + 16) as u32);
    call5(0x8019_8660, sound, 1427, id, stack as u32, 0);
    let state = read_u32(this + 0x360);
    if state == 1 {
        call2(vmethod(this, 0x60, 0x70), (stack + 8) as u32, this as u32);
        let scale = read_f32(rel(0x807C_A524usize));
        let step = read_f32(rel(0x807C_A50Cusize));
        let base = read_f32(this + 0x6B4);
        let offset = mul(scale, step);
        let height = read_f32(stack + 12);
        if height > add(base, offset) {
            let flags = read_u32(this + 0x120);
            write_u32(this + 0x120, flags | 8);
            for player in 0..4u32 {
                if u32::from(read_u8(0x8042_9CA8)) & (1u32 << player) != 0 {
                    let actor = call1(0x8005_F900, player) as usize;
                    call3(vmethod(actor, 0x60, 0x434), actor as u32, 67, 0);
                }
            }
            let state = read_u32(this + 0x360);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 2 {
        if call1(0x8016_9020, (this + 0x584) as u32) != 0 {
            call2(vmethod(this, 0x60, 0xD4), this as u32, rel(0x8082_BC84u32));
        }
    }
}

/// Two-state timed bounce of the rider, then turns it.
///
/// # Original (untabled)
/// - Address: `0x806AAD20` (`d_basesNP`), 572 bytes.
pub unsafe fn run_bounce_806aad20(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let table = rel(0x807C_A4E8usize);
    let oscillate = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
    call1(vmethod(this, 0x544, 0x1C), (this + 0x544) as u32);
    call1(vmethod(this, 0x5BC, 0x1C), (this + 0x5BC) as u32);
    call2(vmethod(this, 0x60, 0x70), (stack + 8) as u32, this as u32);
    let id = read_u32(this);
    let sound = read_u32(0x8042_9D5C);
    call2(0x8006_A3F0, stack as u32, (stack + 8) as u32);
    call5(0x8019_8660, sound, 1429, id, stack as u32, 0);
    let state = read_u32(this + 0x360);
    if state == 1 {
        let timer = read_u16(this + 0x6BC).wrapping_sub(1);
        write_u16(this + 0x6BC, timer);
        if (timer as i16) < 0 {
            call1(0x800E_81E0, (this + 0x6C8) as u32);
            let phase = read_f32(this + 0x6C8);
            let swing = oscillate((this + 0x6E0) as u32, phase);
            let base = read_f32(this + 0x6B4);
            let flag = read_u8(this + 0x6D8);
            let y = add(base, swing);
            let x = read_f32(this + 0xAC);
            let speed = read_f32(this + 0xE8);
            write_f32(this + 0xB0, y);
            let next_x = add(x, speed);
            write_u8(this + 0x348, 1);
            write_f32(this + 0xAC, next_x);
            if flag != 0 {
                let a = read_f32(table + 0x4C);
                let b = read_f32(table + 0x28);
                let c = read_f32(table + 0x48);
                let span = mul(a, b);
                let spawn = read_f32(this + 0x6B0);
                write_u8(this + 0x348, 0);
                let shift = -add(c, span);
                write_f32(this + 0xAC, add(spawn, shift));
                call1(rel(0x806A_A040usize), this as u32);
                let a = read_f32(table + 0x3C);
                let b = read_f32(table + 0x20);
                let state = read_u32(this + 0x360);
                let scale = read_f32(table + 4);
                let value = mul(a, b);
                let z = read_f32(table + 0x70);
                write_f32(this + 0x720, value);
                write_f32(this + 0xDC, scale);
                write_f32(this + 0xE0, scale);
                write_f32(this + 0xE4, scale);
                write_f32(this + 0xB4, z);
                write_u16(this + 0x6BC, 25);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
    } else if state == 2 {
        let timer = read_u16(this + 0x6BC).wrapping_sub(1);
        write_u16(this + 0x6BC, timer);
        if (timer as i16) < 0 {
            call1(0x800E_81E0, (this + 0x6C8) as u32);
            let phase = read_f32(this + 0x6C8);
            let swing = oscillate((this + 0x6E0) as u32, phase);
            let base = read_f32(this + 0x6B4);
            let x = read_f32(this + 0xAC);
            let y = add(base, swing);
            let speed = read_f32(this + 0xE8);
            let current = read_f32(this + 0x6C8);
            let target = read_f32(table + 0x2C);
            let next_x = add(x, speed);
            write_f32(this + 0xB0, y);
            write_f32(this + 0xAC, next_x);
            if target == current {
                write_u32(this + 0x6C0, 1);
                call2(vmethod(this, 0x60, 0xD4), this as u32, rel(0x8082_BC04u32));
            }
        }
    }
    let rate = call1(vmethod(this, 0x60, 0x2C4), this as u32);
    call2(rel(0x806A_A190usize), this as u32, rate as i16 as i32 as u32);
}

/// Binds both animations, places the actor beside its anchor and plays frame sounds.
///
/// # Original (untabled)
/// - Address: `0x806AC690` (`d_basesNP`), 500 bytes.
pub unsafe fn run_appear_806ac690(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let table = rel(0x807C_A588usize);
    let set_rate = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32));
    let set_speed = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    let get_frame = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);

    let name = call2(0x8023_A0B0, (this + 0x540) as u32, rel(0x807F_3F90u32));
    write_u32(stack + 4, name);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 1);
    let blend = read_f32(table + 0x18);
    set_rate((this + 0x544) as u32, (this + 0x584) as u32, blend);
    let speed = read_f32(table + 0x14);
    set_speed((this + 0x584) as u32, speed);

    let name = call2(0x8023_A0B0, (this + 0x540) as u32, rel(0x807F_3FA0u32));
    write_u32(stack, name);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, stack as u32, 1);
    let blend = read_f32(table + 0x18);
    set_rate((this + 0x5BC) as u32, (this + 0x5FC) as u32, blend);
    let speed = read_f32(table + 0x14);
    set_speed((this + 0x5FC) as u32, speed);

    let bias = read_f64(table + 0x60);
    let unit = read_f32(table + 0x50);
    let x_tiles = platform::fsubs(signed_double(5), bias);
    let anchor_x = read_f32(this + 0x634);
    let anchor_y = read_f32(this + 0x638);
    let x_offset = mul(unit, x_tiles);
    let y_tiles = platform::fsubs(signed_double(2), bias);
    let anchor_z = read_f32(this + 0x63C);
    let x = add(anchor_x, x_offset);
    write_f32(this + 0xB4, anchor_z);
    let y_offset = mul(unit, y_tiles);
    write_f32(this + 0xAC, x);
    write_f32(this + 0xB0, add(anchor_y, y_offset));

    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let flags = read_u32(this + 0x120);
    let facing = read_u8(0x8042_C1A0 + (side & 0xFF) as usize);
    write_u8(this + 0x348, side as u8);
    write_u32(this + 0x120, flags | 8);
    write_u16(this + 0x102, facing as i8 as u16);
    write_u8(this + 0x124, 1);
    let frame = get_frame((this + 0x584) as u32);
    let limit = read_f32(table + 0x54);
    if frame < limit {
        call3(vmethod(this, 0x8B4, 0x28), (this + 0x8B4) as u32, 1427, 0);
    }
    let check = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let at = read_f32(table + 0x58);
    if check((this + 0x584) as u32, at) != 0 {
        call3(vmethod(this, 0x8B4, 0x24), (this + 0x8B4) as u32, 1242, 0);
    }
    let frame = get_frame((this + 0x584) as u32);
    let limit = read_f32(table + 0x5C);
    if frame >= limit {
        call3(vmethod(this, 0x8B4, 0x28), (this + 0x8B4) as u32, 1428, 0);
    }
}

/// Four-state flight of the rider, then turns it, voices it and places its sound.
///
/// # Original (untabled)
/// - Address: `0x806ACCD0` (`d_basesNP`), 980 bytes.
pub unsafe fn run_flight_806accd0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let table = rel(0x807C_A588usize);
    let oscillate = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
    call1(vmethod(this, 0x544, 0x1C), (this + 0x544) as u32);
    call1(vmethod(this, 0x5BC, 0x1C), (this + 0x5BC) as u32);
    call1(0x800E_81E0, (this + 0x784) as u32);
    let state = read_u32(this + 0x360);
    if state == 1 {
        let timer = read_u16(this + 0x640).wrapping_sub(1);
        write_u16(this + 0x640, timer);
        if (timer as i16) < 0 {
            call1(0x800E_81E0, (this + 0x6A8) as u32);
            let phase = read_f32(this + 0x6A8);
            let swing = oscillate((this + 0x644) as u32, phase);
            let base = read_f32(this + 0x638);
            let y = add(base, swing);
            let facing = read_u8(0x8042_C1A0);
            write_u8(this + 0x348, 0);
            let a = read_f32(table + 0x4C);
            write_f32(this + 0xB0, y);
            let side = facing as i8 as i32 as u32;
            let flag = read_u8(this + 0x6B8);
            let view = read_u32(0x8042_9E00) as usize;
            let b = read_f32(table + 0x30);
            let width = read_f32(view + 0x40);
            let c = read_f32(table + 0x68);
            let scaled = mul(a, width);
            let time = read_f32(this + 0x6B0);
            let reach = add(b, scaled);
            let bias = read_f64(table + 0x60);
            let x = read_f32(this + 0xAC);
            let distance = mul(c, reach);
            let direction = platform::fsubs(signed_double(side), bias);
            let step = div(distance, time);
            write_f32(this + 0xAC, add(x, mul(direction, step)));
            if flag != 0 {
                let view = read_u32(0x8042_9E00) as usize;
                let anchor = read_f32(this + 0x634);
                let width = read_f32(view + 0x40);
                let scaled = mul(a, width);
                write_u8(this + 0x348, 1);
                write_u16(this + 0x640, 70);
                let reach = add(b, scaled);
                write_f32(this + 0xAC, add(anchor, reach));
                call1(vmethod(this, 0x79C, 0x10), (this + 0x79C) as u32);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
    } else if state == 2 {
        let timer = read_u16(this + 0x640).wrapping_sub(1);
        write_u16(this + 0x640, timer);
        if timer as i16 == 0 {
            write_u16(stack + 16, 0);
            write_u16(stack + 18, 0);
            write_u16(stack + 20, 0);
            call3(0x8016_8180, (this + 0x544) as u32, 15, (stack + 88) as u32);
            let x = read_f32(table + 0x18);
            let y = read_f32(table + 0x20);
            let make_translation = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
            make_translation((stack + 40) as u32, x, y, x);
            call3(0x801C_0540, (stack + 88) as u32, (stack + 40) as u32, (stack + 88) as u32);
            call2(0x8016_F130, (stack + 88) as u32, (stack + 24) as u32);
            let angle: u16 = if read_u8(this + 0x348) != 0 { 0xC000 } else { 0x4000 };
            write_u16(stack + 18, angle);
            call6(
                vmethod(this, 0x79C, 0xA0),
                (this + 0x79C) as u32,
                rel(0x807F_3FD8u32),
                0,
                (this + 0xAC) as u32,
                (stack + 16) as u32,
                0,
            );
            let state = read_u32(this + 0x360);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 3 {
        call1(0x800E_81E0, (this + 0x6A8) as u32);
        let phase = read_f32(this + 0x6A8);
        let swing = oscillate((this + 0x644) as u32, phase);
        let base = read_f32(this + 0x638);
        let y = add(base, swing);
        let a = read_f32(table + 0x4C);
        let side = read_u8(this + 0x348);
        write_f32(this + 0xB0, y);
        let facing = read_u8(0x8042_C1A0 + side as usize);
        let view = read_u32(0x8042_9E00) as usize;
        let b = read_f32(table + 0x30);
        let width = read_f32(view + 0x40);
        let c = read_f32(table + 0x68);
        let scaled = mul(a, width);
        let time = read_f32(this + 0x6B0);
        let reach = add(b, scaled);
        let bias = read_f64(table + 0x60);
        let x = read_f32(this + 0xAC);
        let current = read_f32(this + 0x6A8);
        let distance = mul(c, reach);
        let end = read_f32(table + 0x18);
        let direction = platform::fsubs(signed_double(facing as i8 as i32 as u32), bias);
        let step = div(distance, time);
        let moved = mul(direction, step);
        write_f32(this + 0xAC, add(x, moved));
        if end == current {
            call1(vmethod(this, 0x79C, 0x10), (this + 0x79C) as u32);
            let state = read_u32(this + 0x360);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 4 {
        if read_u8(this + 0x794) != 0 {
            call2(vmethod(this, 0x60, 0xD4), this as u32, rel(0x8082_BD04u32));
        }
    }
    let rate = call1(vmethod(this, 0x60, 0x2BC), this as u32);
    call2(rel(0x806A_C430usize), this as u32, rate as i16 as i32 as u32);
    call1(vmethod(this, 0x60, 0x2AC), this as u32);
    call3(vmethod(this, 0x8B4, 0x28), (this + 0x8B4) as u32, 1430, 0);
    let get_y = platform::guest_fn!(0x800B_30E0, fn() -> f32);
    let get_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let y = get_y();
    let x = get_x();
    write_f32(stack + 8, x);
    let sound = read_u32(0x8042_9D60);
    write_f32(stack + 12, y);
    let id = read_u32(this);
    call2(0x8006_A3F0, stack as u32, (stack + 8) as u32);
    call5(0x8019_9390, sound, 1431, id, stack as u32, 0);
}

/// Stores the position, then updates each of the eight-byte slots for the first ready player.
///
/// # Original (untabled)
/// - Address: `0x806AD0B0` (`d_basesNP`), 436 bytes.
pub unsafe fn update_voices_806ad0b0(this: usize, position: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let set_volume = platform::guest_fn!(0x8026_7420, fn(u32, u32, f32));
    let set_pan = platform::guest_fn!(0x8026_74C0, fn(u32, f32));
    let x = read_f32(position);
    let y = read_f32(position + 4);
    write_f32(this + 0xA4, x);
    write_f32(this + 0xA8, y);
    for player in 0..4u32 {
        if (call2(0x8027_5560, this as u32, player) as i32) <= 0 {
            continue;
        }
        let listener = read_u32(this + 0x5C);
        call4(0x8019_ECE0, listener, (this + 0x64) as u32, (this + 0xA4) as u32, 0);
        let mut slot = this;
        let mut index = 0u32;
        while index < read_u32(this + 0x54) {
            let sound = read_u32(slot + 0x74) as usize;
            if sound != 0 {
                let manager = read_u32(0x8042_A488);
                let id = read_u32(sound + 0x9C);
                let muted = !call2(0x8019_6660, manager, id);
                if muted & 1 != 0 {
                    let handle = read_u32(slot + 0x74);
                    let volume = read_f32(this + 0x64);
                    if handle != 0 {
                        set_volume(handle, 0, volume);
                    }
                } else {
                    let system = read_u32(0x8042_A4A8) as usize;
                    let mode = read_u32(system + 0x14);
                    if mode == 3 || (mode == 2 && read_u32(system + 0x10) == 3) {
                        let handle = read_u32(slot + 0x74);
                        let volume = read_f32(this + 0x64);
                        if handle != 0 {
                            set_volume(handle, 0, volume);
                        }
                    }
                }
                if muted & 8 != 0 {
                    let sound = read_u32(slot + 0x74) as usize;
                    let manager = read_u32(0x8042_A488) as usize;
                    let player_object = read_u32(manager + 0x100);
                    let id = if sound != 0 { read_u32(sound + 0x9C) } else { 0xFFFF_FFFF };
                    call3(0x8027_5780, player_object, id, stack as u32);
                    let pitch = read_u32(this + 0x68);
                    if (pitch as i32) < 0 {
                        let handle = read_u32(slot + 0x74);
                        let value = read_u32(stack + 12);
                        if handle != 0 {
                            call2(0x8026_7390, handle, value.wrapping_add(pitch));
                        }
                    } else {
                        let handle = read_u32(slot + 0x74);
                        let value = read_u32(stack + 12);
                        if handle != 0 {
                            call2(0x8026_7390, handle, value);
                        }
                    }
                }
                if muted & 2 != 0 {
                    let handle = read_u32(slot + 0x74);
                    let pan = read_f32(this + 0x70);
                    if handle != 0 {
                        set_pan(handle, pan);
                    }
                }
            }
            slot += 8;
            index = index.wrapping_add(1);
        }
        break;
    }
}

/// The first of `count` eight-byte slots at `+0x74` with no handle, its volume reset; else 0.
unsafe fn claim_free_slot(this: usize, count: u32) -> usize {
    for index in 0..count as usize {
        if read_u32(this + index * 8 + 0x74) == 0 {
            let slot = this + index * 8;
            let volume = read_f32(rel(0x807C_A59Cusize));
            write_f32(slot + 0x78, volume);
            return slot + 0x74;
        }
    }
    0
}

/// The slot whose sound has `id`, else 0.
unsafe fn find_slot_by_id(this: usize, count: u32, id: u32) -> usize {
    for index in 0..count as usize {
        let sound = read_u32(this + index * 8 + 0x74) as usize;
        if sound != 0 && id == read_u32(sound + 0x9C) {
            return this + index * 8 + 0x74;
        }
    }
    0
}

/// Sets the 3D parameters named `name` on the sound in `slot` when its type asks for them.
unsafe fn apply_named_effect(stack: usize, slot: usize, id: u32, name: u32) {
    let manager = read_u32(0x8042_A488) as usize;
    let player = read_u32(manager + 0x100);
    if call2(0x8027_5770, player, id) == 1 {
        call2(0x8027_2C40, stack as u32, slot as u32);
        let handle = read_u32(stack);
        if handle != 0 {
            call3(0x8027_2A10, handle, 0, name);
        }
        call1(0x8027_2D40, stack as u32);
    }
}

/// Starts sound `id` in a free slot.
///
/// # Original (untabled)
/// - Address: `0x806AD290` (`d_basesNP`), 232 bytes.
pub unsafe fn start_in_free_slot_806ad290(this: usize, id: u32, position: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = claim_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    slot as u32
}

/// Starts sound `id` in a free slot and names its effect.
///
/// # Original (untabled)
/// - Address: `0x806AD380` (`d_basesNP`), 296 bytes.
pub unsafe fn start_in_free_slot_with_effect_806ad380(this: usize, id: u32, name: u32, position: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let count = read_u32(this + 0x54);
    let slot = claim_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    apply_named_effect(stack, slot, id, name);
    slot as u32
}

/// Starts sound `id` in a free slot with a parameter.
///
/// # Original (untabled)
/// - Address: `0x806AD4B0` (`d_basesNP`), 244 bytes.
pub unsafe fn start_in_free_slot_with_param_806ad4b0(this: usize, id: u32, param: u32, position: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = claim_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A488);
    call3(0x8019_6190, manager, slot as u32, param);
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    slot as u32
}

/// Holds sound `id`: reuses its slot or claims a free one.
///
/// # Original (untabled)
/// - Address: `0x806AD5B0` (`d_basesNP`), 328 bytes.
pub unsafe fn hold_sound_806ad5b0(this: usize, id: u32, position: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let mut slot = find_slot_by_id(this, count, id);
    if slot == 0 {
        slot = claim_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    slot as u32
}

/// Holds sound `id` and names its effect.
///
/// # Original (untabled)
/// - Address: `0x806AD700` (`d_basesNP`), 392 bytes.
pub unsafe fn hold_sound_with_effect_806ad700(this: usize, id: u32, name: u32, position: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let count = read_u32(this + 0x54);
    let mut slot = find_slot_by_id(this, count, id);
    if slot == 0 {
        slot = claim_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    apply_named_effect(stack, slot, id, name);
    slot as u32
}

/// Holds sound `id` with a parameter.
///
/// # Original (untabled)
/// - Address: `0x806AD890` (`d_basesNP`), 340 bytes.
pub unsafe fn hold_sound_with_param_806ad890(this: usize, id: u32, param: u32, position: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let mut slot = find_slot_by_id(this, count, id);
    if slot == 0 {
        slot = claim_free_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A488);
    call3(0x8019_6190, manager, slot as u32, param);
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    slot as u32
}

/// Prepares sound `id` in a free slot.
///
/// # Original (untabled)
/// - Address: `0x806AD9F0` (`d_basesNP`), 232 bytes.
pub unsafe fn prepare_in_free_slot_806ad9f0(this: usize, id: u32, position: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let slot = claim_free_slot(this, count);
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B270, this as u32, slot as u32, id, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, id, position);
    slot as u32
}

/// Aims at the target point, clamps the angle and sets the velocity from it.
///
/// # Original (untabled)
/// - Address: `0x806AE580` (`d_basesNP`), 284 bytes.
pub unsafe fn aim_velocity_806ae580(this: usize) {
    let atan2s = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
    let cos_idx = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sin_idx = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let target_y = read_f32(this + 0x46C);
    let y = read_f32(this + 0xB0);
    let target_x = read_f32(this + 0x468);
    let x = read_f32(this + 0xAC);
    let raw = atan2s(sub(target_y, y), sub(target_x, x));
    let side = read_u8(this + 0x348);
    let mut angle = i32::from(raw as i16);
    if side == 0 {
        if angle > 12288 {
            angle = 12288;
        } else if angle < -12288 {
            angle = -12288;
        }
    } else if (angle as u32 & 0xFFFF) <= 0x4FFF {
        angle = 20480;
    } else if (angle.wrapping_add(20479) as u32 & 0xFFFF) <= 0x4FFE {
        angle = -20480;
    }
    let speed = read_f32(rel(0x807C_A628usize));
    let to_index = read_f32(rel(0x807C_A61Cusize));
    let cosine = cos_idx(mul(to_index, f32::from(angle as u16)));
    write_f32(this + 0xE8, mul(speed, cosine));
    let to_index = read_f32(rel(0x807C_A61Cusize));
    let sine = sin_idx(mul(to_index, f32::from(angle as u16)));
    let velocity_y = mul(speed, sine);
    let velocity_z = read_f32(rel(0x807C_A620usize));
    write_f32(this + 0xEC, velocity_y);
    write_f32(this + 0xF0, velocity_z);
    write_u16(this + 0x104, angle.wrapping_sub(16384) as u16);
}

/// Builds a swinging chain from its settings word and enters its first state.
///
/// # Original (untabled)
/// - Address: `0x806B3C40` (`d_basesNP`), 868 bytes.
pub unsafe fn create_swing_806b3c40(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let cos_idx = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let set_quad = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32));

    let settings = read_u32(this + 4);
    let table = rel(0x807C_AA18usize);
    let links = ((settings >> 12) & 0xF).wrapping_add(1);
    let kind = (settings >> 16) & 3;
    let bits = (settings & 0x700) << 3;
    let start = ((((settings & 0x3F) << 26) as i32) >> 20) as u32;
    let bias = read_f64(table + 0x40);
    let count = platform::fsubs(unsigned_double(links), bias);
    let unit = read_f32(table + 0x28);
    let swinging = settings & 0x0020_0000;
    let offset = read_f32(table + 32 + ((settings >> 16) & 4) as usize);
    let span = mul(unit, count);
    let kind_value = platform::fsubs(unsigned_double(kind), bias);
    let kind_unit = read_f32(table + 0x2C);
    let mut length = mul(kind_unit, kind_value);
    let amplitude = platform::fsubs(unsigned_double(bits), bias);
    write_u32(this + 0x1328, 0);
    write_u16(this + 0x1354, start as u16);
    write_f32(this + 0x1340, amplitude);
    write_f32(this + 0x133C, offset);
    if swinging != 0 {
        let step = read_f32(table + 0x30);
        let y = read_f32(this + 0xB0);
        let reach = mul(step, length);
        let pivot = sub(y, offset);
        length = add(length, offset);
        write_f32(this + 0x1338, reach);
        write_f32(this + 0x1348, pivot);
    } else {
        let extra = read_f32(table + 0x38);
        let reach = read_f32(table + 0x34);
        length = add(length, extra);
        let y = read_f32(this + 0xB0);
        write_f32(this + 0x1338, reach);
        write_f32(this + 0x1348, sub(y, length));
    }
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x132C, x);
    write_f32(this + 0x1330, y);
    write_f32(this + 0x1334, z);
    if swinging != 0 {
        let phase = read_u16(this + 0x1356);
        let reach = read_f32(this + 0x1338);
        let angle = (phase << 1).wrapping_add(0x8000);
        let to_index = read_f32(table + 0x1C);
        let cosine = cos_idx(mul(to_index, f32::from(angle)));
        length = mul(reach, cosine);
        let extra = read_f32(this + 0x133C);
        length = add(length, reach);
        length = add(length, extra);
    }
    let link = read_f32(table + 0x30);
    let pivot = read_f32(this + 0x1348);
    let drop = mul(link, length);
    write_f32(this + 0x1330, add(pivot, drop));
    let init_heap = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32));
    init_heap((this + 0x510) as u32, 64, 32, 2, 2048, 0, 0, 8, 128);

    let link = read_f32(table + 0x30);
    let quad = this + 0x3F0;
    let base = read_f32(table + 0x2C);
    let drop = mul(link, length);
    let top = read_f32(this + 0x1330);
    let y = read_f32(this + 0xB0);
    let bottom = add(span, base);
    let edge = read_f32(table + 0x28);
    let rise = sub(top, y);
    let zero = read_f32(table + 0x34);
    let height = sub(bottom, edge);
    write_f32(stack + 16, zero);
    let far = add(edge, drop);
    write_f32(stack + 20, rise);
    write_f32(this + 0x134C, far);
    let angle = read_s16(this + 0x1358);
    write_f32(this + 0x1350, height);
    let rise = read_f32(stack + 20);
    set_quad(quad as u32, this as u32, angle, 1, 0, zero, rise, far, height, -height);

    write_u8(quad + 0x47, 10);
    write_u32(quad + 0x3C, 0xD80);
    let to_index = read_f32(table + 0x1C);
    let cosine = cos_idx(mul(to_index, 8192.0));
    let numerator = read_f32(table + 0x3C);
    let diagonal = div(numerator, cosine);
    let zero = read_f32(table + 0x34);
    set_quad((quad + 96) as u32, this as u32, 0, 1, 0, zero, zero, zero, diagonal, zero);

    let zero = read_f32(table + 0x34);
    write_u8(quad + 0xA7, 10);
    write_u32(quad + 0x9C, 0x900);
    set_quad((quad + 192) as u32, this as u32, 0, 1, 0, zero, zero, zero, zero, -diagonal);

    write_u8(quad + 0x107, 10);
    let angle = read_s16(this + 0x1358);
    write_u32(quad + 0xFC, 0x480);
    call3(rel(0x806B_3770usize), this as u32, (stack + 16) as u32, angle);
    call1(rel(0x806B_38B0usize), this as u32);
    write_f32(this + 0x1344, length);
    let angle = u32::from(read_u16(this + 0x1358));
    let place = platform::guest_fn!(rel(0x806B_3AC0usize), fn(u32, u32, f32, f32));
    place(this as u32, angle, span, length);
    let mode = (settings >> 28) & 0xF;
    write_u8(this + 0x135C, mode as u8);
    if mode != 0 {
        if call1(rel(0x806B_3BE0usize), this as u32) == 0 {
            call2(vmethod(this, 0x394, 0x18), (this + 0x394) as u32, rel(0x8082_C298u32));
        }
    } else {
        call2(vmethod(this, 0x394, 0x18), (this + 0x394) as u32, rel(0x8082_C258u32));
    }
    1
}

/// Per-frame update of the swinging chain.
///
/// # Original (untabled)
/// - Address: `0x806B3FB0` (`d_basesNP`), 500 bytes.
pub unsafe fn execute_swing_806b3fb0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let cos_idx = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sin_idx = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let table = rel(0x807C_AA18usize);
    if read_u8(this + 0x135C) == 0 && call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    write_u16(this + 0x51E, 128);
    write_u16(this + 0x514, 16);
    write_u16(this + 0x516, 1);
    write_u16(this + 0x51A, 32);
    write_u16(this + 0x51C, 16);
    call1(vmethod(this, 0x394, 0x10), (this + 0x394) as u32);
    if read_u8(this + 0x135A) != 0 {
        call2(0x8006_4D10, this as u32, 1);
        return 1;
    }
    let frame = call1(rel(0x806B_39B0usize), this as u32);
    if read_u8(this + 0x135B) != 0 {
        write_u16(this + 0x510, 256);
        write_u8(this + 0x135B, 0);
    } else if frame != u32::from(read_u8(this + 0x135D)) {
        let value = read_u16(this + 0x51E);
        write_u16(this + 0x510, value);
    }
    write_u8(this + 0x135D, frame as u8);
    call1(0x800D_F890, (this + 0x510) as u32);
    let settings = read_u32(this + 4);
    let phase = read_u16(this + 0x1356);
    if settings & 0x0020_0000 != 0 {
        let reach = read_f32(this + 0x1338);
        let angle = (phase << 1).wrapping_add(0x8000);
        let to_index = read_f32(table + 0x1C);
        let cosine = cos_idx(mul(to_index, f32::from(angle)));
        let mut length = mul(reach, cosine);
        let extra = read_f32(this + 0x133C);
        let link = read_f32(table + 0x30);
        let pivot = read_f32(this + 0x1348);
        length = add(length, reach);
        let edge = read_f32(table + 0x28);
        length = add(length, extra);
        write_f32(this + 0x1344, length);
        let drop = mul(link, length);
        let top = add(pivot, drop);
        let far = add(edge, drop);
        write_f32(this + 0x1330, top);
        write_f32(this + 0x134C, far);
    }
    let to_index = read_f32(table + 0x1C);
    let sine = sin_idx(mul(to_index, f32::from(phase)));
    let amplitude = read_f32(this + 0x1340);
    let top = read_f32(this + 0x1330);
    let swing = mul(amplitude, sine);
    let y = read_f32(this + 0xB0);
    let zero = read_f32(table + 0x34);
    let rise = sub(top, y);
    let angle = fctiwz(swing) as u16;
    write_u16(this + 0x1358, angle);
    write_f32(stack + 8, zero);
    write_f32(stack + 12, rise);
    call3(rel(0x806B_3770usize), this as u32, (stack + 8) as u32, angle as i16 as i32 as u32);
    call1(rel(0x806B_3900usize), this as u32);
    let length = read_f32(this + 0x1344);
    let angle = u32::from(read_u16(this + 0x1358));
    let place = platform::guest_fn!(0x800B_CA40, fn(u32, u32, f32));
    place((this + 0x524) as u32, angle, length);
    1
}

/// Sets the scale from a curve, swapping the X and Y curves by direction.
///
/// # Original (untabled)
/// - Address: `0x806B57E0` (`d_basesNP`), 244 bytes.
pub unsafe fn apply_scale_curve_806b57e0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800E_81E0, (this + 0x6DC) as u32);
    let phase = read_f32(this + 0x6DC);
    let sample = platform::guest_fn!(0x800E_8770, fn(u32, u32, f32));
    sample(stack as u32, rel(0x8082_C314u32), phase);
    let (first, second) = if read_u16(this + 0x6D6) != 0 { (0, 4) } else { (4, 0) };
    for (curve, field) in [(first, 0xDCusize), (second, 0xE0), (8, 0xE4)] {
        let method = vmethod(this, 0x60, 0x284);
        let factor = platform::guest_fn!(method, fn(u32) -> f32)(this as u32);
        let value = read_f32(stack + curve);
        write_f32(this + field, mul(value, factor));
    }
}

/// In mode 2, resets each part, then forwards to the base.
///
/// # Original (untabled)
/// - Address: `0x806B72C0` (`d_basesNP`), 128 bytes.
pub unsafe fn reset_parts_806b72c0(this: usize, mode: i32) -> u32 {
    if mode == 2 {
        let mut part = this + 0xCD4;
        let mut index = 0i32;
        while index < read_u32(this + 0x53C) as i32 {
            call1(0x8008_C2C0, part as u32);
            part += 164;
            index += 1;
        }
    }
    call2(0x8006_4490, this as u32, mode as u32)
}

/// Draws each part.
///
/// # Original (untabled)
/// - Address: `0x806B7560` (`d_basesNP`), 100 bytes.
pub unsafe fn draw_parts_806b7560(this: usize) -> u32 {
    let mut part = this + 0xCD4;
    let mut index = 0i32;
    while index < read_u32(this + 0x53C) as i32 {
        call1(0x8008_C380, part as u32);
        part += 164;
        index += 1;
    }
    1
}

/// Launches the projectile along its angle with the size of its kind.
///
/// # Original (untabled)
/// - Address: `0x806BB470` (`d_basesNP`), 328 bytes.
pub unsafe fn launch_806bb470(this: usize) {
    let cos_idx = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sin_idx = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let table = rel(0x807F_6678usize);
    let settings = read_u32(this + 4);
    let angle = read_u16(this + 0x6DC);
    let speed = read_f32(table + ((settings & 0xF) << 2) as usize);
    let to_index = read_f32(rel(0x807C_ACCCusize));
    let cosine = cos_idx(mul(to_index, f32::from(angle)));
    let angle = read_u16(this + 0x6DC);
    let to_index = read_f32(rel(0x807C_ACCCusize));
    let sine = sin_idx(mul(to_index, f32::from(angle)));
    let velocity_y = mul(speed, sine);
    let settings = read_u32(this + 4);
    let velocity_x = mul(speed, cosine);
    let angle = read_u16(this + 0x6DC);
    let velocity_z = read_f32(rel(0x807C_ACB0usize));
    let scale_at = table + ((settings & 0xF) << 2) as usize;
    let size_at = table + ((settings & 0xF) << 3) as usize;
    write_f32(this + 0xE8, velocity_x);
    write_f32(this + 0xEC, velocity_y);
    write_f32(this + 0xF0, velocity_z);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, angle.wrapping_sub(16384));
    let scale = read_f32(scale_at + 0x10);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let height = read_f32(size_at + 0x30);
    let width = read_f32(size_at + 0x2C);
    let height = mul(scale, height);
    let width = mul(scale, width);
    write_u8(this + 0x1E6, 1);
    write_f32(this + 0x16C, width);
    write_f32(this + 0x170, height);
    call1(0x8008_C330, (this + 0x148) as u32);
    call1(rel(0x806B_AED0usize), this as u32);
    write_u8(this + 0x708, 1);
    write_u32(this + 0x70C, 0);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    write_u32(this + 0x6E0, 0);
}

/// True if any of the three wall or floor checks of the sensor at `+0x1EC` hits.
unsafe fn sensor_hit(this: usize) -> bool {
    let sensor = (this + 0x1EC) as u32;
    call1(0x8006_DB30, sensor) != 0 || call2(0x8006_EF40, sensor, 0) != 0 || call2(0x8006_FA40, sensor, 0) != 0
}

/// Per-frame update of the projectile: moves it, breaks it on hits and removes it off screen.
///
/// # Original (untabled)
/// - Address: `0x806BB5C0` (`d_basesNP`), 1360 bytes.
pub unsafe fn execute_projectile_806bb5c0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let table = rel(0x807F_6678usize);
    let hit_actors = platform::guest_fn!(rel(0x8065_C9A0usize), fn(u32, u32, u32, f32, f32, f32) -> u32);

    call1(vmethod(this, 0x434, 0x14), (this + 0x434) as u32);
    call1(0x8006_CD40, this as u32);
    call1(vmethod(this, 0x60, 0x134), this as u32);
    let age = read_u32(this + 0x6E0);
    let limit = read_u32(table + 0xC);
    if (age as i32) < (limit as i32) {
        call1(rel(0x806B_B220usize), this as u32);
    }
    call1(rel(0x806B_B230usize), this as u32);
    let kind = read_u32(this + 4) & 0xF;
    if kind == 0 {
        call2(0x8006_CED0, (stack + 60) as u32, this as u32);
        let id = read_u32(this);
        let sound = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 24) as u32, (stack + 60) as u32);
        call5(0x8019_9390, sound, 1482, id, (stack + 24) as u32, 0);
    } else if kind == 1 {
        call2(0x8006_CED0, (stack + 48) as u32, this as u32);
        let id = read_u32(this);
        let sound = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 16) as u32, (stack + 48) as u32);
        call5(0x8019_9390, sound, 1483, id, (stack + 16) as u32, 0);
    }
    let finder = call2(0x8016_2D50, 23, 0);

    let mut broken = false;
    let kind = read_u32(this + 4) & 0xF;
    if kind == 0 {
        broken = sensor_hit(this);
    } else if kind == 1 {
        let hits = read_u32(this + 0x70C);
        let window = read_u32(table + 0x40);
        if (hits as i32) > 0 {
            let timer = read_u32(this + 0x710);
            if !((timer as i32) < (window as i32)) {
                write_u32(this + 0x70C, hits.wrapping_sub(1));
                write_u32(this + 0x710, 0xFFFF_FFFF);
            }
        }
        let hits = read_u32(this + 0x70C);
        let max = read_u32(table + 0x3C);
        let mut found = 0u32;
        if (hits as i32) < (max as i32) {
            let factor = read_f32(table + 0x18);
            let scale = read_f32(this + 0xDC);
            let x = read_f32(this + 0xAC);
            let radius = mul(factor, scale);
            let y = read_f32(this + 0xB0);
            found = hit_actors(finder, 0, 0, x, y, radius);
            let total = read_u32(this + 0x70C).wrapping_add(found);
            write_u32(this + 0x70C, total);
            if (found as i32) > 0 {
                write_u32(this + 0x710, 0xFFFF_FFFF);
            }
        }
        if (found as i32) <= 0 {
            broken = sensor_hit(this);
        }
    }

    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let layer = u32::from(read_u8(this + 0x38F));
    let check_tile = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let tile = check_tile(layer, 0, x, y);

    if broken || tile != 0 {
        let kind = read_u32(this + 4) & 0xF;
        let mut found = 0u32;
        if kind == 1 {
            let scale = read_f32(this + 0xDC);
            let x = read_f32(this + 0xAC);
            let factor = read_f32(table + 0x1C);
            let y = read_f32(this + 0xB0);
            let radius = mul(factor, scale);
            found = hit_actors(finder, 0, 0, x, y, radius);
        }
        let view = read_u32(0x8042_9E00) as usize;
        let margin = read_f32(table + 0x44);
        let top = read_f32(view + 0x3C);
        let y = read_f32(this + 0xB0);
        let above = y > add(top, margin);
        let kind = read_u32(this + 4) & 0xF;
        if kind == 0 {
            let quake = read_u32(0x8042_A008);
            call5(0x800D_8C60, quake, 7, 1, 0, 0);
        } else if kind == 1 && (found as i32) <= 0 {
            let quake = read_u32(0x8042_A008);
            call5(0x800D_8C60, quake, 6, 1, 0, 0);
        }
        if (found as i32) <= 0 && call2(0x8006_4F50, this as u32, 2) == 0 {
            let kind = read_u32(this + 4) & 0xF;
            if kind == 0 {
                let sound = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
                call4(0x8019_8C30, sound, 1484, (stack + 8) as u32, 0);
            } else if kind == 1 && !above {
                let sound = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                call4(0x8019_8C30, sound, 1485, stack as u32, 0);
            }
        }
        call2(vmethod(this, 0x394, 0x18), (this + 0x394) as u32, rel(0x8082_C83Cu32));
        return;
    }

    let behaviour = (read_u32(this + 4) >> 4) & 0xF;
    if behaviour == 0 {
        call2(0x8006_4F50, this as u32, 0);
    } else if behaviour == 1 {
        let was_off = read_u8(this + 0x708);
        let off = u32::from(call2(0x8006_4F50, this as u32, 2) != 0);
        write_u8(this + 0x708, off as u8);
        if was_off == 0 && off != 0 {
            call1(0x8016_2510, this as u32);
        }
    } else if behaviour == 2 {
        // Stays as it is.
    } else if behaviour == 3 {
        let angle = read_u16(this + 0x6DC) as i16 as i32;
        let view = read_u32(0x8042_9E00) as usize;
        let top = read_f32(view + 0x3C);
        let left = read_f32(view + 0x38);
        let height = read_f32(view + 0x44);
        let width = read_f32(view + 0x40);
        write_f32(stack + 40, left);
        write_f32(stack + 44, top);
        write_f32(stack + 32, width);
        write_f32(stack + 36, height);
        let mut gone = false;
        if (angle.wrapping_add(16383) as u32 & 0xFFFF) <= 0x7FFE {
            let right = add(left, width);
            let half = read_f32(this + 0x318);
            let x = read_f32(this + 0xAC);
            gone = sub(x, half) > right;
        }
        if !gone && angle >= 1 {
            let half = read_f32(this + 0x31C);
            let y = read_f32(this + 0xB0);
            let top = read_f32(stack + 44);
            gone = sub(y, half) > top;
        }
        if !gone && (angle.wrapping_add(16384) as u32 & 0xFFFF) > 0x8000 {
            let half = read_f32(this + 0x318);
            let x = read_f32(this + 0xAC);
            let left = read_f32(stack + 40);
            gone = add(x, half) < left;
        }
        if !gone && (angle.wrapping_add(32767) as u32 & 0xFFFF) <= 0x7FFE {
            let half = read_f32(this + 0x31C);
            let y = read_f32(this + 0xB0);
            let top = read_f32(stack + 44);
            let height = read_f32(stack + 36);
            gone = add(y, half) < sub(top, height);
        }
        if gone {
            call1(0x8016_2510, this as u32);
        }
    } else {
        call2(0x8006_4F50, this as u32, 0);
    }
}

/// Turns the model node whose name is in the sixteen-entry list by its joint angle step.
///
/// # Original (untabled)
/// - Address: `0x806C0D40` (`d_basesNP`), 204 bytes.
pub unsafe fn turn_joint_node_806c0d40(this: usize, _arg4: u32, matrix: usize, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let actor = read_u32(this + 4) as usize;
    let table = rel(0x807C_AF08usize);
    let name_offset = read_u32(data as usize + 8);
    let mut angle_at = actor + 0x4C4;
    let mut name_at = table;
    let end = table + 64;
    let mut previous = 0u32;
    loop {
        let angle = read_s16(angle_at);
        let delta = angle.wrapping_sub(previous);
        let name = if name_offset != 0 { data.wrapping_add(name_offset) } else { 0 };
        let wanted = read_u32(name_at);
        if call2(0x802E_1AB4, name, wanted) == 0 {
            let source = read_u32(matrix);
            call2(0x801C_0500, source, (stack + 8) as u32);
            write_u16(stack, delta as u16);
            call2(0x8016_EEF0, (stack + 8) as u32, stack as u32);
            let target = read_u32(matrix);
            call2(0x801C_0500, (stack + 8) as u32, target);
            break;
        }
        name_at += 4;
        previous = angle;
        angle_at += 2;
        if name_at >= end {
            break;
        }
    }
}

/// Aims at the point at `+0x468`, clamps the angle and sets the velocity from it.
///
/// # Original (untabled)
/// - Address: `0x806C1D40` (`d_basesNP`), 356 bytes.
pub unsafe fn aim_velocity_806c1d40(this: usize) {
    let atan2s = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
    let cos_idx = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let sin_idx = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let table = rel(0x807C_AF98usize);
    let target_y = read_f32(this + 0x46C);
    let target_x = read_f32(this + 0x468);
    let x = read_f32(this + 0xAC);
    let _target_z = read_f32(this + 0x470);
    let y = read_f32(this + 0xB0);
    let raw = atan2s(sub(target_y, y), sub(target_x, x));
    let side = read_u8(this + 0x348);
    let mut angle = i32::from(raw as i16);
    let low = angle as u32 & 0xFFFF;
    if side == 0 {
        if (angle.wrapping_sub(12289) as u32 & 0xFFFF) <= 0x4FFF {
            angle = 12288;
        } else if low > 0x8000 && low < 0xD000 {
            angle = -12288;
        }
    } else if low <= 0x4FFF {
        angle = 20480;
    } else if low > 0xB000 {
        angle = -20480;
    }
    let none = read_f32(table + 0x50);
    let mut speed = read_f32(this + 0x10C);
    if none == speed {
        let level = call1(vmethod(this, 0x60, 0x114), this as u32);
        speed = read_f32(table + 96 + (level << 2) as usize);
    }
    write_u16(this + 0x104, angle.wrapping_sub(16384) as u16);
    let to_index = read_f32(table + 0x68);
    let cosine = cos_idx(mul(to_index, f32::from(angle as u16)));
    write_f32(this + 0xE8, mul(speed, cosine));
    let to_index = read_f32(table + 0x68);
    let sine = sin_idx(mul(to_index, f32::from(angle as u16)));
    let velocity_y = mul(speed, sine);
    let velocity_z = read_f32(table + 0x50);
    write_f32(this + 0xF0, velocity_z);
    write_f32(this + 0xEC, velocity_y);
}

/// The nearest player still in play, or 0.
///
/// # Original (untabled)
/// - Address: `0x806C1EB0` (`d_basesNP`), 228 bytes.
pub unsafe fn nearest_player_806c1eb0(this: usize) -> u32 {
    let mut best = read_f32(rel(0x807C_B004usize));
    let mut best_player = -1i32;
    for player in 0..4i32 {
        let actor = call1(0x8005_F900, player as u32) as usize;
        if actor == 0 || call2(0x8005_6CF0, actor as u32, 4) != 0 {
            continue;
        }
        let anchor = call1(0x8016_2590, this as u32) as usize;
        let actor_x = read_f32(actor + 0xAC);
        let x = read_f32(anchor + 0xAC);
        let actor_y = read_f32(actor + 0xB0);
        let y = read_f32(anchor + 0xB0);
        let dx = sub(actor_x, x);
        let dy = sub(actor_y, y);
        let distance = add(mul(dx, dx), mul(dy, dy));
        if best > distance {
            best = distance;
            best_player = player;
        }
    }
    if best_player == -1 {
        return 0;
    }
    call1(0x8005_F900, best_player as u32)
}

/// The scene's per-frame step: pause handling, input latching and reset requests.
///
/// # Original (untabled)
/// - Address: `0x806C30A0` (`d_basesNP`), 1164 bytes.
pub unsafe fn execute_scene_806c30a0(this: usize) -> u32 {
    if call1(0x800B_3B50, 0xFFFF_FFFF) == 0 {
        let object = read_u32(0x8042_A440) as usize;
        if call1(vmethod(object, 0, 0x10), object as u32) == 1 && read_u8(0x8042_9CFA) & 0xF == 0 {
            call1(0x800E_4010, read_u32(0x8042_A078));
            call0(0x8008_DED0);
            call1(0x8007_6BC0, read_u32(0x8042_9DC0));
            call1(0x8006_6F70, read_u32(0x8042_9D40));
            call1(0x8006_C1C0, read_u32(0x8042_9D88));
            call1(0x800E_7530, read_u32(0x8042_A0D0));
        }
        call1(0x8009_23D0, read_u32(0x8042_9EE8));
        call1(0x8006_91B0, read_u32(0x8042_9D50));
        call1(0x800E_3930, read_u32(0x8042_A070));
        call1(0x800D_0270, read_u32(0x8042_9FC0));
        call0(0x8006_0970);
        call0(0x8008_C9E0);
        call0(0x8008_0630);
        call0(0x8006_0A10);
        call1(0x8006_6EC0, read_u32(0x8042_9D40));
        call1(0x8006_8620, read_u32(0x8042_9D48));
        let manager = read_u32(0x8042_9F10) as usize;
        write_u32(manager + 0x138, 0);
        call1(0x800A_7D30, read_u32(0x8042_9F10));
        let manager = read_u32(0x8042_9F10) as usize;
        let count = read_u32(manager + 0x174);
        if (count as i32) > 0 {
            write_u32(manager + 0x174, count.wrapping_sub(1));
        }
        call0(0x8005_F5C0);
    }

    let buttons = read_u8(0x8042_9CFA);
    let pads = read_u32(0x8042_9F50) as usize;
    if buttons & 2 != 0 {
        let mut busy = false;
        for player in 0..4u32 {
            let actor = call1(0x8005_F900, player) as usize;
            if actor != 0 && call1(vmethod(actor, 0x60, 0x120), actor as u32) != 0 {
                busy = true;
            }
        }
        if busy {
            for pad in 0..4usize {
                let core = read_u32(pads + 4 + pad * 4) as usize;
                let trigger = read_u32(core + 0x1C);
                if trigger != 0 {
                    let held = read_u32(this + 0x70 + pad * 4);
                    write_u32(this + 0x70 + pad * 4, held | trigger);
                }
                let core = read_u32(pads + 4 + pad * 4) as usize;
                let shake = read_u8(core + 0x8C);
                if shake != 0 {
                    write_u8(this + 0x80 + pad, shake);
                }
            }
        }
    }

    if call1(0x800B_3B50, 0xFFFF_FFFF) == 0 && read_u8(0x8042_9CFA) & 2 == 0 {
        for pad in 0..4usize {
            let latched = read_u32(this + 0x70 + pad * 4);
            if latched != 0 {
                let core = read_u32(pads + 4 + pad * 4) as usize;
                let held = read_u32(core + 0x14);
                write_u32(core + 0x30, latched & held);
                write_u32(this + 0x70 + pad * 4, 0);
            }
            let core = read_u32(pads + 4 + pad * 4) as usize;
            let shake = read_u8(this + 0x80 + pad);
            write_u8(core + 0x8D, shake);
            write_u8(this + 0x80 + pad, 0);
        }
    }

    let paused = u32::from(read_u32(0x8042_A204) != 0);
    let manager = read_u32(0x8042_A488);
    call2(0x8019_6E90, manager, paused);
    let is_busy = platform::guest_fn!(0x8010_21B0, fn() -> u32);
    if is_busy() == 0 {
        let request = read_u32(0x8042_A204);
        let flags = read_u8(0x8042_A224);
        write_u8(0x8042_A224, flags & 0xFE);
        if request != 0 && request != 2 && read_u8(0x8042_A226) == 0 {
            let pending = read_u32(0x8042_A2E0);
            write_u32(0x8042_A204, 0);
            if (pending as i32) > 0 {
                write_u32(0x8042_A2E0, pending.wrapping_sub(1));
            }
            for index in 0..4usize {
                let list = read_u32(0x8042_A028) as usize;
                call1(0x800D_C990, read_u32(list + index * 4 + 4));
            }
            call1(0x801B_E2F0, 1);
        }
    }

    if call1(0x800B_3B50, 0xFFFF_FFFF) == 0 && read_u8(0x8042_9CFA) & 0xF == 0 {
        let object = read_u32(0x8042_A440) as usize;
        if call1(vmethod(object, 0, 0x10), object as u32) == 1 {
            let frames = read_u32(0x8042_A200);
            write_u32(0x8042_A200, frames.wrapping_add(1));
        }
    }
    call1(0x800D_1260, read_u32(0x8042_9FD8));
    1
}

/// Builds one state id object from the three descriptors at `source` and registers its destructor.
///
/// With `parent`, the id overrides a base class state and keeps the base id at `+0x30`.
unsafe fn register_state(source: usize, parent: Option<usize>, name: usize, object: usize, node: usize) {
    let mut words = [0u32; 9];
    for (index, word) in words.iter_mut().enumerate() {
        *word = read_u32(source + index * 4);
    }
    let base = parent.map(|getter| platform::guest_fn!(getter, fn() -> u32)());
    call2(0x8015_F7C0, object as u32, name as u32);
    if base.is_none() {
        write_u32(object, rel(0x807F_897Cu32));
    }
    for (slot, &from) in [6usize, 7, 8, 3, 4, 5, 0, 1, 2].iter().enumerate() {
        write_u32(object + 0xC + slot * 4, words[from]);
    }
    let destructor = match base {
        Some(base_id) => {
            write_u32(object, rel(0x807F_8948u32));
            write_u32(object + 0x30, base_id);
            rel(0x806C_5A30u32)
        }
        None => rel(0x806C_59D0u32),
    };
    call3(rel(0x8060_0160usize), object as u32, destructor, node as u32);
}

/// Static initialiser: builds the class's thirteen state ids.
///
/// # Original (untabled)
/// - Address: `0x806C4F70` (`d_basesNP`), 2656 bytes.
pub unsafe fn init_state_ids_806c4f70() {
    let data = rel(0x807F_80B8usize);
    let objects = rel(0x8082_CBF8usize);
    // (descriptors, base getter, name, object, destructor node)
    let states: [(usize, usize, usize, usize, usize); 13] = [
        (0x500, 0x806C_5A90, 0x6D4, 0x0C, 0x00),
        (0x524, 0x806C_3920, 0x6F0, 0x4C, 0x40),
        (0x548, 0, 0x710, 0x90, 0x80),
        (0x56C, 0, 0x730, 0xD0, 0xC0),
        (0x590, 0, 0x754, 0x110, 0x100),
        (0x5B4, 0, 0x774, 0x150, 0x140),
        (0x5D8, 0x806C_3930, 0x798, 0x18C, 0x180),
        (0x5FC, 0, 0x7B8, 0x1D0, 0x1C0),
        (0x620, 0x806C_3940, 0x7D8, 0x20C, 0x200),
        (0x644, 0x806C_3950, 0x7F8, 0x24C, 0x240),
        (0x668, 0x806C_3960, 0x81C, 0x28C, 0x280),
        (0x68C, 0x806C_3970, 0x844, 0x2CC, 0x2C0),
        (0x6B0, 0x806C_3980, 0x868, 0x30C, 0x300),
    ];
    for (source, getter, name, object, node) in states {
        let parent = if getter != 0 { Some(rel(getter)) } else { None };
        register_state(data + source, parent, data + name, objects + object, objects + node);
    }
}

/// Creates the actor from its settings word and enters its first state.
///
/// # Original (untabled)
/// - Address: `0x806C73D0` (`d_basesNP`), 536 bytes.
pub unsafe fn create_806c73d0(this: usize) -> u32 {
    let table = rel(0x807C_B0B0usize);
    call1(rel(0x806C_77E0usize), this as u32);
    let z_scale = read_f32(table + 0x44);
    let scale = read_f32(table + 0x40);
    write_f32(this + 0xDC, scale);
    let a = read_f32(table + 0x2C);
    write_f32(this + 0xE0, z_scale);
    let b = read_f32(table + 0x30);
    write_f32(this + 0xE4, z_scale);
    let c = read_f32(table + 0x48);
    write_u32(this + 0x490, 0);
    let d = read_f32(table + 0x4C);
    let area = read_u8(0x8042_9D28);
    write_u8(this + 0x47A, area);
    let e = read_f32(table + 0x50);
    let set_quad = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32));
    set_quad((this + 0x430) as u32, this as u32, 0, 1, 0, a, b, c, d, e);

    let settings = read_u32(this + 4);
    if (settings >> 20) & 1 != 0 {
        let manager = read_u32(0x8042_9F7C) as usize;
        if (read_u32(manager + 0xAF4) as i32) < 0 {
            return 2;
        }
    }

    let low = read_f32(0x8042_BB0C);
    let base = read_f32(table + 0x60);
    let high = read_f32(0x8042_BB08);
    let first = add(base, low);
    let half = read_f32(table + 0x54);
    let second = add(base, high);
    let width = read_f32(table + 0x58);
    let height = read_f32(table + 0x5C);
    write_f32(this + 0x320, half);
    write_f32(this + 0x324, half);
    write_f32(this + 0x318, width);
    write_f32(this + 0x31C, height);
    write_f32(this + 0x338, first);
    write_f32(this + 0x33C, first);
    write_f32(this + 0x340, second);
    write_f32(this + 0x344, second);
    write_u16(this + 0x104, 0);
    call1(0x800D_AE80, (this + 0x430) as u32);

    let flags = read_u8(this + 0x49F);
    let kind = (settings >> 4) & 3;
    write_u8(this + 0x498, (settings & 3) as u8);
    write_u8(this + 0x49F, flags & 0x7F);
    if kind == 0 {
        write_u8(this + 0x499, 1);
    } else if kind == 1 {
        let value = read_u32(0x8042_9CA0);
        write_u8(this + 0x499, value as u8);
    }
    let speed_kind = (settings >> 12) & 3;
    write_u32(this + 0x490, (settings >> 8) & 1);
    write_u8(this + 0x49D, 0);
    write_u8(this + 0x49A, speed_kind as u8);
    if speed_kind == 2 {
        write_u8(this + 0x49B, 1);
    } else if speed_kind == 3 {
        let value = read_u32(0x8042_9CA0);
        write_u8(this + 0x49B, value as u8);
    }
    let mut delay = (settings >> 16) & 0xF;
    if delay == 0 {
        delay = 5;
    }
    write_u16(this + 0x494, (delay << 6) as u16);
    write_u16(this + 0x496, (delay << 6) as u16);
    write_u8(this + 0x49C, 0);
    write_u8(this + 0x49E, 0);
    let state = if kind == 2 { 0x8082_D0C8u32 } else { 0x8082_D088u32 };
    call2(vmethod(this, 0x394, 0x18), (this + 0x394) as u32, rel(state));
    1
}

/// Rebuilds both model matrices and updates the five collision parts.
///
/// # Original (untabled)
/// - Address: `0x806CB690` (`d_basesNP`), 348 bytes.
pub unsafe fn execute_models_806cb690(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let make_translation = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    let matrix = (this + 0x7C) as u32;
    let turn = read_s16(this + 0x472);
    let angle = read_s16(this + 0x104);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    make_translation(matrix, x, y, z);
    write_u16(stack + 12, turn as u16);
    call2(0x8016_ECB0, matrix, (stack + 12) as u32);
    write_u16(stack + 8, angle as u16);
    call2(0x8016_EEF0, matrix, (stack + 8) as u32);
    call2(0x8016_A170, (this + 0x3F4) as u32, matrix);
    call2(0x8016_A150, (this + 0x3F4) as u32, (this + 0xDC) as u32);
    call1(vmethod(this, 0x3F4, 0x14), (this + 0x3F4) as u32);

    let z = read_f32(this + 0xB4);
    let lift = read_f32(this + 0x544);
    let y = read_f32(this + 0xB0);
    let z = add(z, lift);
    let x = read_f32(this + 0xAC);
    make_translation(matrix, x, y, z);
    write_u16(stack + 4, turn as u16);
    call2(0x8016_ECB0, matrix, (stack + 4) as u32);
    write_u16(stack, angle as u16);
    call2(0x8016_EEF0, matrix, stack as u32);
    call2(0x8016_A170, (this + 0x400) as u32, matrix);
    call2(0x8016_A150, (this + 0x400) as u32, (this + 0xDC) as u32);
    call1(vmethod(this, 0x400, 0x14), (this + 0x400) as u32);

    if read_u32(this + 0x40C) != 0 {
        let mut part = this + 0x484;
        let end = this + 0x53C;
        loop {
            let z = read_f32(this + 0xB4);
            let y = read_f32(this + 0xB0);
            let x = read_f32(this + 0xAC);
            write_f32(stack + 16, x);
            write_f32(stack + 20, y);
            write_f32(stack + 24, z);
            call3(rel(0x806C_AD10usize), part as u32, (stack + 16) as u32, angle);
            part += 92;
            if part >= end {
                break;
            }
        }
    }
    1
}

/// Reports a hit on `other` to its player according to the side the actor came from.
///
/// # Original (untabled)
/// - Address: `0x806CD810` (`d_basesNP`), 116 bytes.
pub unsafe fn hit_by_side_806cd810(this: usize, other: usize, side: i32) {
    let kind = read_u8(other + 0x38C);
    if kind != 1 {
        return;
    }
    let speed = read_f32(this + 0x9B1C);
    let limit = read_f32(rel(0x807C_B350usize));
    if side != 0 {
        if speed > limit {
            call3(0x8005_6370, other as u32, this as u32, 6);
        }
    } else if speed < limit {
        call3(0x8005_6370, other as u32, this as u32, 5);
    }
}

/// Reports a hit on a player when the actor is rising.
///
/// # Original (untabled)
/// - Address: `0x806CE310` (`d_basesNP`), 64 bytes.
pub unsafe fn hit_rising_806ce310(this: usize, other: usize) {
    if read_u8(other + 0x38C) != 1 {
        return;
    }
    let speed = read_f32(this + 0xEC);
    let limit = read_f32(rel(0x807C_B3A0usize));
    if speed > limit {
        call3(0x8005_6370, other as u32, this as u32, 1);
    }
}

/// Reports a hit on a player when the actor is falling.
///
/// # Original (untabled)
/// - Address: `0x806CE350` (`d_basesNP`), 64 bytes.
pub unsafe fn hit_falling_806ce350(this: usize, other: usize) {
    if read_u8(other + 0x38C) != 1 {
        return;
    }
    let speed = read_f32(this + 0xEC);
    let limit = read_f32(rel(0x807C_B3A0usize));
    if speed < limit {
        call3(0x8005_6370, other as u32, this as u32, 2);
    }
}

/// The name of the model node at `data`, or 0.
unsafe fn node_name(data: u32) -> u32 {
    let offset = read_u32(data as usize + 8);
    if offset != 0 {
        data.wrapping_add(offset)
    } else {
        0
    }
}

/// An angle halfword in whole degrees of a quarter turn: `angle * 90 / 0x4000`.
fn degrees(angle: i32, bias: f64) -> f32 {
    platform::fsubs(signed_double((angle.wrapping_mul(90) / 0x4000) as u32), bias)
}

/// Sets one node's X rotation from the actor's `+0x658` angle.
///
/// # Original (untabled)
/// - Address: `0x806CF5D0` (`d_basesNP`), 204 bytes.
pub unsafe fn turn_node_806cf5d0(this: usize, _arg4: u32, matrix: u32, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let name = node_name(data);
    if call2(0x802E_1AB4, name, rel(0x807F_A5F4u32)) != 0 {
        return;
    }
    let actor = read_u32(this + 4) as usize;
    let angle = i32::from(read_u16(actor + 0x658) as i16);
    let bias = read_f64(rel(0x807C_B480usize));
    let value = degrees(angle.wrapping_neg(), bias);
    call2(0x8024_1710, matrix, stack as u32);
    write_f32(stack, value);
    call2(0x8024_1AA0, matrix, stack as u32);
}

/// Counter-rotates two nodes against the actor's roll angle.
///
/// # Original (untabled)
/// - Address: `0x806D18F0` (`d_basesNP`), 412 bytes.
pub unsafe fn turn_nodes_806d18f0(this: usize, _arg4: u32, matrix: u32, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let name = node_name(data);
    if call2(0x802E_1AB4, name, rel(0x807F_A9C8u32)) == 0 {
        let actor = read_u32(this + 4) as usize;
        let roll = i32::from(read_u16(actor + 0x104) as i16);
        let _pitch = read_u16(actor + 0x100);
        let _yaw = read_u16(actor + 0x102);
        let bias = read_f64(rel(0x807C_B530usize));
        let value = degrees(roll.wrapping_neg(), bias);
        call2(0x8024_1710, matrix, (stack + 8) as u32);
        let current = read_f32(stack + 8);
        write_f32(stack + 8, sub(current, value));
        call2(0x8024_1AA0, matrix, (stack + 8) as u32);
    }
    let name = node_name(data);
    if call2(0x802E_1AB4, name, rel(0x807F_A9D0u32)) == 0 {
        let actor = read_u32(this + 4) as usize;
        let roll = i32::from(read_u16(actor + 0x104) as i16);
        let _pitch = read_u16(actor + 0x100);
        let _yaw = read_u16(actor + 0x102);
        let bias = read_f64(rel(0x807C_B530usize));
        let value = degrees(roll.wrapping_neg(), bias);
        call2(0x8024_1710, matrix, (stack + 8) as u32);
        let actor = read_u32(this + 4) as usize;
        let current = read_f32(stack + 8);
        let ratio = read_f32(actor + 0x544);
        write_f32(stack + 8, add(current, mul(value, ratio)));
        call2(0x8024_1AA0, matrix, (stack + 8) as u32);
    }
}

/// Counter-rotates one node against the roll angle and sets another from `+0x762`.
///
/// # Original (untabled)
/// - Address: `0x806D3020` (`d_basesNP`), 396 bytes.
pub unsafe fn turn_nodes_806d3020(this: usize, _arg4: u32, matrix: u32, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let name = node_name(data);
    if call2(0x802E_1AB4, name, rel(0x807F_ABCCu32)) == 0 {
        let actor = read_u32(this + 4) as usize;
        let roll = i32::from(read_u16(actor + 0x104) as i16);
        let _pitch = read_u16(actor + 0x100);
        let _yaw = read_u16(actor + 0x102);
        let bias = read_f64(rel(0x807C_B5E8usize));
        let value = degrees(roll.wrapping_neg(), bias);
        call2(0x8024_1710, matrix, (stack + 8) as u32);
        let current = read_f32(stack + 8);
        write_f32(stack + 8, sub(current, value));
        call2(0x8024_1AA0, matrix, (stack + 8) as u32);
    }
    let name = node_name(data);
    if call2(0x802E_1AB4, name, rel(0x807F_ABD4u32)) == 0 {
        let actor = read_u32(this + 4) as usize;
        let _pitch = read_u16(actor + 0x100);
        let _yaw = read_u16(actor + 0x102);
        let _roll = read_u16(actor + 0x104);
        call2(0x8024_1710, matrix, (stack + 8) as u32);
        let actor = read_u32(this + 4) as usize;
        let angle = i32::from(read_u16(actor + 0x762) as i16);
        let bias = read_f64(rel(0x807C_B5E8usize));
        write_f32(stack + 8, degrees(angle, bias));
        call2(0x8024_1AA0, matrix, (stack + 8) as u32);
    }
}

/// Offsets and turns the node of chain link `node_id`.
///
/// # Original (untabled)
/// - Address: `0x806D55A0` (`d_basesNP`), 212 bytes.
pub unsafe fn place_link_node_806d55a0(this: usize, node_id: u32, matrix: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let ids = rel(0x807C_B6A0usize);
    let actor = read_u32(this + 4) as usize;
    let mut link = actor + 0x4C4;
    let work = (stack + 56) as u32;
    for index in 0..8usize {
        if node_id == u32::from(read_u8(ids + index)) {
            let source = read_u32(matrix);
            call2(0x801C_0500, source, work);
            let y = read_f32(link + 0x2C);
            let zero = read_f32(rel(0x807C_B688usize));
            let make_translation = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
            make_translation((stack + 8) as u32, zero, y, zero);
            call3(0x801C_0540, work, (stack + 8) as u32, work);
            let turn = read_u16(link + 0x1A);
            write_u16(stack + 4, turn);
            call2(0x8016_ECB0, work, (stack + 4) as u32);
            let roll = read_u16(link + 0x34);
            write_u16(stack, roll);
            call2(0x8016_EEF0, work, stack as u32);
            let target = read_u32(matrix);
            call2(0x801C_0500, work, target);
            break;
        }
        link += 88;
    }
}

/// Creates the spawner: builds its shared table once and spawns its first row.
///
/// # Original (untabled)
/// - Address: `0x806E17D0` (`d_basesNP`), 376 bytes.
pub unsafe fn create_spawner_806e17d0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let settings = read_u32(this + 4);
    write_u8(this + 0x124, 0);
    write_u8(this + 0x3A0, ((settings >> 28) & 1) as u8);
    if read_u8(rel(0x8082_E098usize)) == 0 {
        let entries = rel(0x807F_C9C0usize);
        write_u32(entries, 0);
        write_u32(entries + 8, 1);
        write_u32(entries + 0x10, 3);
        write_u32(entries + 0x18, 2);
        write_u8(rel(0x8082_E098usize), 1);
    }
    let entry = rel(0x807F_C9C0usize) + (((settings >> 16) & 3) << 3) as usize;
    let side = (settings >> 16) & 3;
    let form = u32::from(read_u8(entry + 4));
    let single = u32::from(read_u8(this + 0x3A0));
    let actor_id = read_u32(entry);
    let step_scale = read_f32(rel(0x807C_BB00usize));
    let steps = rel(0x807C_BB18usize) + (form << 4) as usize;
    let param = (settings & 0xF0) | (actor_id | ((single & 0xF) << 28));
    let step_x = read_f32(steps + 8);
    let step_y = read_f32(steps + 0xC);
    let step_x = mul(step_scale, step_x);
    let step_y = mul(step_scale, step_y);
    write_u8(this + 0x348, side as u8);
    let z = read_f32(this + 0xB4);
    write_u16(this + 0x398, 128);
    let y = read_f32(this + 0xB0);
    write_u32(this + 0x394, param);
    let x = read_f32(this + 0xAC);
    write_f32(stack, x);
    write_f32(stack + 4, y);
    write_f32(stack + 8, z);
    if settings & 1 == 0 {
        for _ in 0..4 {
            let param = read_u32(this + 0x394);
            call6(0x8006_4680, 472, this as u32, param, stack as u32, 0, 0);
            let x = read_f32(stack);
            let y = read_f32(stack + 4);
            write_f32(stack, add(x, step_x));
            write_f32(stack + 4, add(y, step_y));
        }
    } else {
        write_u16(this + 0x398, 2);
    }
    1
}

/// Spawns on a timer and removes children that left the screen.
///
/// # Original (untabled)
/// - Address: `0x806E1950` (`d_basesNP`), 360 bytes.
pub unsafe fn execute_spawner_806e1950(this: usize) -> u32 {
    if read_u8(this + 0x3A0) == 0 && call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    let timer = read_u16(this + 0x398).wrapping_sub(1);
    write_u16(this + 0x398, timer);
    if timer == 0 {
        write_u16(this + 0x398, 128);
        let param = read_u32(this + 0x394);
        call6(0x8006_4680, 472, this as u32, param, (this + 0xAC) as u32, 0, 0);
    }
    let side = read_u8(this + 0x348);
    if side == 2 {
        let view = read_u32(0x8042_9E00) as usize;
        let width = read_f32(view + 0x40);
        let left = read_f32(view + 0x38);
        let right = add(left, width);
        let mut child = call1(0x8016_25B0, this as u32);
        let margin = read_f32(rel(0x807C_BB04usize));
        let limit = add(margin, right);
        while child != 0 {
            let x = read_f32(child as usize + 0xAC);
            if limit <= x {
                call1(0x8016_2510, child);
            }
            child = call1(0x8016_25D0, child);
        }
    } else if side == 3 {
        let mut child = call1(0x8016_25B0, this as u32);
        let margin = read_f32(rel(0x807C_BB04usize));
        while child != 0 {
            let view = read_u32(0x8042_9E00) as usize;
            let x = read_f32(child as usize + 0xAC);
            let left = read_f32(view + 0x38);
            if sub(left, margin) >= x {
                call1(0x8016_2510, child);
            }
            child = call1(0x8016_25D0, child);
        }
    }
    1
}

/// Per-frame update: removes the actor when it falls into water or touches its target.
///
/// # Original (untabled)
/// - Address: `0x806E1DA0` (`d_basesNP`), 360 bytes.
pub unsafe fn execute_floater_806e1da0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let table = rel(0x807C_BB08usize);
    if read_u8(this + 0x578) == 0 && read_u8(this + 0x348) <= 1 && call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);
    call1(vmethod(this, 0x508, 0xC), (this + 0x508) as u32);
    let speed = read_f32(this + 0xEC);
    let still = read_f32(table + 0x64);
    if speed > still {
        let mut level = read_f32(table + 0x80);
        let world = read_u32(0x8042_9DD0) as usize;
        let water = read_f32(world + 0x90000 + 0x38);
        if water < level {
            level = water;
        }
        let margin = read_f32(table + 0x84);
        let y = read_f32(this + 0xB0);
        let level = add(level, margin);
        if y >= level {
            call1(0x8016_2510, this as u32);
            return 1;
        }
    }
    if read_u8(this + 0x348) <= 1 {
        let offset_x = read_f32(this + 0x320);
        write_f32(stack + 16, offset_x);
        let factor = read_f32(table + 0x58);
        let offset_y = read_f32(this + 0x324);
        write_f32(stack + 20, offset_y);
        let depth = read_f32(table + 0x68);
        let scale = read_f32(this + 0x570);
        let first = read_f32(table + 0x88);
        let radius = mul(factor, scale);
        let second = read_f32(table + 0x8C);
        write_f32(stack + 28, depth);
        write_f32(stack + 24, radius);
        write_f32(stack, first);
        write_f32(stack + 4, first);
        write_f32(stack + 8, second);
        write_f32(stack + 12, second);
        let layer = u32::from(read_u8(this + 0x349));
        if call4(0x800B_56E0, (this + 0xAC) as u32, (stack + 16) as u32, stack as u32, layer) != 0 {
            call1(0x8016_2510, this as u32);
        }
    }
    let scale = read_f32(this + 0x570);
    let update = platform::guest_fn!(0x800C_0750, fn(u32, u32, f32));
    update((this + 0x3D4) as u32, (this + 0xAC) as u32, scale);
    1
}

/// Reads the four 224-byte boxes at `+0x430`; the results stay in its own frame.
///
/// # Original (untabled)
/// - Address: `0x806E2BF0` (`d_basesNP`), 96 bytes.
pub unsafe fn read_boxes_806e2bf0(this: usize) {
    read_f32(rel(0x807C_BBD4usize));
    let mut entry = this + 0x430;
    let end = this + 0x7B0;
    loop {
        read_f32(entry + 0xD0);
        read_f32(entry + 0xD8);
        read_f32(entry + 0xCC);
        read_f32(entry + 0xD4);
        entry += 224;
        read_f32(this + 0xB4);
        if entry >= end {
            break;
        }
    }
}

/// True if the enabled value at `+0x57C` is above the limit.
///
/// # Original (untabled)
/// - Address: `0x806E5CA0` (`d_basesNP`), 48 bytes.
pub unsafe fn is_above_806e5ca0(this: usize) -> u32 {
    if read_u8(this + 0x593) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x57C);
    let limit = read_f32(rel(0x807C_BD20usize));
    u32::from(value > limit)
}

/// True if the enabled value at `+0x57C` is below the limit.
///
/// # Original (untabled)
/// - Address: `0x806E5CD0` (`d_basesNP`), 48 bytes.
pub unsafe fn is_below_806e5cd0(this: usize) -> u32 {
    if read_u8(this + 0x593) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x57C);
    let limit = read_f32(rel(0x807C_BD20usize));
    u32::from(value < limit)
}

/// True if `+0x57C` is past the limit on the given side, unless the state is 1.
///
/// # Original (untabled)
/// - Address: `0x806E5D00` (`d_basesNP`), 92 bytes.
pub unsafe fn is_past_806e5d00(this: usize, _arg4: u32, side: i32) -> u32 {
    if read_u8(this + 0x593) == 1 {
        return 0;
    }
    let value = read_f32(this + 0x57C);
    let limit = read_f32(rel(0x807C_BD20usize));
    if side != 0 {
        u32::from(value > limit)
    } else {
        u32::from(value < limit)
    }
}

/// True if the enabled value at `+0x45C` is above the limit.
///
/// # Original (untabled)
/// - Address: `0x806E6E40` (`d_basesNP`), 48 bytes.
pub unsafe fn is_above_806e6e40(this: usize) -> u32 {
    if read_u8(this + 0x471) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x45C);
    let limit = read_f32(rel(0x807C_BD58usize));
    u32::from(value > limit)
}

/// True if the enabled value at `+0x45C` is below the limit.
///
/// # Original (untabled)
/// - Address: `0x806E6E70` (`d_basesNP`), 48 bytes.
pub unsafe fn is_below_806e6e70(this: usize) -> u32 {
    if read_u8(this + 0x471) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x45C);
    let limit = read_f32(rel(0x807C_BD58usize));
    u32::from(value < limit)
}

/// True if `+0x45C` is past the limit on the given side, unless the state is 1.
///
/// # Original (untabled)
/// - Address: `0x806E6EA0` (`d_basesNP`), 92 bytes.
pub unsafe fn is_past_806e6ea0(this: usize, _arg4: u32, side: i32) -> u32 {
    if read_u8(this + 0x471) == 1 {
        return 0;
    }
    let value = read_f32(this + 0x45C);
    let limit = read_f32(rel(0x807C_BD58usize));
    if side != 0 {
        u32::from(value > limit)
    } else {
        u32::from(value < limit)
    }
}
