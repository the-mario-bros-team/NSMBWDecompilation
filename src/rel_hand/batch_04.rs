//! Hand-written `d_basesNP` functions with loops and shared tails (batch 04).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, read_f32, read_i32, read_u16, read_u32, read_u8, write_f32, write_u16,
    write_u32, write_u8,
};

/// The method address in slot `offset` of the vtable whose pointer is at `field`.
unsafe fn virtual_slot(field: usize, offset: usize) -> usize {
    let vtable = read_u32(field) as usize;
    read_u32((vtable as u32).wrapping_add(offset as u32) as usize) as usize
}

/// `lfd`: a double read as two words.
unsafe fn read_double(addr: usize) -> f64 {
    let high = read_u32(addr);
    let low = read_u32(addr + 4);
    f64::from_bits((u64::from(high) << 32) | u64::from(low))
}

/// `stfd`: a double written as two words.
unsafe fn write_double(addr: usize, value: f64) {
    let bits = value.to_bits();
    write_u32(addr, (bits >> 32) as u32);
    write_u32(addr + 4, bits as u32);
}

/// Picks an action from the state byte and type halfword of the other object.
///
/// # Original (untabled)
/// - Address: `0x806E8490` (`d_basesNP`), 364 bytes.
pub unsafe fn react_to_contact_806e8490(this: usize, arg4: usize) {
    let other = read_u32(arg4 + 4) as usize;
    let owner = read_u32(this + 4) as usize;
    let kind = read_u8(other + 0x38C);
    if kind == 1 || kind == 2 {
        write_u32(owner + 0x6A8, 1);
        return;
    }
    if kind != 3 {
        return;
    }
    let profile = read_u16(other + 0x8);
    if matches!(
        profile,
        0x3B | 0xB0 | 0xB1 | 0xDD | 0x171 | 0x19C | 0x19D | 0x1F1 | 0x200 | 0x202 | 0x203 | 0x205 | 0x206 | 0x208
            | 0x214 | 0x215 | 0x22F | 0x233
    ) {
        return;
    }
    let states = owner + 0x394;
    let state = call1(virtual_slot(states, 0x28), states as u32);
    let id = call2(
        virtual_slot(state as usize, 0x14),
        state,
        platform::rel(0x8082_E448u32),
    );
    if id != 0 {
        let method = virtual_slot(owner + 0x60, 0xD4);
        call2(method, owner as u32, platform::rel(0x8082_E4C8u32));
    }
}

/// Lays out the parts, places them along the path and enters the first state.
///
/// # Original (untabled)
/// - Address: `0x806ED5D0` (`d_basesNP`), 968 bytes.
pub unsafe fn create_806ed5d0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;

    let param = read_u32(this + 4);
    let data = platform::rel(0x807C_BEE0usize);
    let extra = param & 7;
    let speed = read_f32(data + 0x70);
    let index = ((param >> 2) & 4) as usize;
    let height = read_f32(data + 176 + index);
    write_f32(this + 0xB4, height);
    let flag = (param >> 4) & 1;
    let mut cursor = this + 4136;
    write_f32(this + 0x1384, speed);
    write_u16(this + 0x59C, 630);
    write_u32(this + 0x1024, (this + 1008) as u32);
    if extra + 1 > 2 {
        let end = this + ((extra + 1) << 2) as usize + 4128;
        let mut part = this + 1444;
        loop {
            write_u32(cursor, part as u32);
            cursor += 4;
            part += 384;
            if cursor >= end {
                break;
            }
        }
    }
    if extra + 1 > 1 {
        write_u32(cursor, (this + 3748) as u32);
        cursor += 4;
    }
    write_u32(this + 0x1388, cursor as u32);

    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 64, x);
    let heap = read_u32(0x8037_7C48);
    write_f32(stack + 68, y);
    write_f32(stack + 72, z);
    call5(0x8006_90C0, (this + 980) as u32, -1i32 as u32, heap, 0, 32);

    let spacing = read_f32(data + 0xB8);
    let mut entry = this + 4132;
    loop {
        let part = read_u32(entry);
        let scale = read_f32(data + 0x70);
        platform::guest_fn!(platform::rel(0x806E_C2B0usize), fn(u32, u32, u32, u32, u32, f32))(
            part,
            (stack + 64) as u32,
            this as u32,
            (this + 980) as u32,
            0,
            scale,
        );
        let x = read_f32(stack + 64);
        entry += 4;
        write_f32(stack + 64, x - spacing);
        if entry >= cursor {
            break;
        }
    }
    call1(0x8006_90E0, (this + 980) as u32);

    let layer = read_u8(this + 0x38F);
    let mut entry = this + 4132;
    write_u8(this + 0x5A3, layer);
    call2(platform::rel(0x806E_C6D0usize), read_u32(this + 0x1024), (stack + 56) as u32);
    let px = read_f32(stack + 56);
    let ox = read_f32(this + 0xAC);
    let py = read_f32(stack + 60);
    write_f32(stack + 56, px - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 60, py - oy);
    call2(platform::rel(0x806E_C5F0usize), read_u32(entry), (stack + 48) as u32);

    let qx = read_f32(stack + 48);
    let ox = read_f32(this + 0xAC);
    let mut shape = this + 4164;
    let qy = read_f32(stack + 52);
    let layer_global = read_u8(0x8042_9D28);
    write_f32(stack + 48, qx - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 52, qy - oy);
    write_u8(this + 0x108E, layer_global);
    write_u8(this + 0x1089, 3);
    let a = read_f32(stack + 60);
    let b = read_f32(stack + 56);
    let c = read_f32(stack + 52);
    let d = read_f32(stack + 48);
    write_f32(stack + 40, b);
    write_f32(stack + 44, a);
    write_f32(stack + 32, d);
    write_f32(stack + 36, c);
    call4(0x800D_B4A0, shape as u32, this as u32, (stack + 40) as u32, (stack + 32) as u32);
    write_u32(shape + 0x3C, 0x0008_0004);
    call1(0x800D_AE80, shape as u32);
    let x = read_f32(stack + 48);
    let y = read_f32(stack + 52);
    shape += 92;
    write_f32(stack + 56, x);
    write_f32(stack + 60, y);

    loop {
        entry += 4;
        if entry >= cursor {
            break;
        }
        call2(platform::rel(0x806E_C5F0usize), read_u32(entry), (stack + 48) as u32);
        let qx = read_f32(stack + 48);
        let ox = read_f32(this + 0xAC);
        let qy = read_f32(stack + 52);
        let layer_global = read_u8(0x8042_9D28);
        write_f32(stack + 48, qx - ox);
        let oy = read_f32(this + 0xB0);
        write_f32(stack + 52, qy - oy);
        write_u8(shape + 0x4A, layer_global);
        write_u8(shape + 0x45, 3);
        let a = read_f32(stack + 60);
        let b = read_f32(stack + 56);
        let c = read_f32(stack + 52);
        let d = read_f32(stack + 48);
        write_f32(stack + 24, b);
        write_f32(stack + 28, a);
        write_f32(stack + 16, d);
        write_f32(stack + 20, c);
        call4(0x800D_B4A0, shape as u32, this as u32, (stack + 24) as u32, (stack + 16) as u32);
        write_u32(shape + 0x3C, 0x0008_0004);
        call1(0x800D_AE80, shape as u32);
        let x = read_f32(stack + 48);
        shape += 92;
        let y = read_f32(stack + 52);
        write_f32(stack + 56, x);
        write_f32(stack + 60, y);
    }

    call2(platform::rel(0x806E_C780usize), read_u32(entry - 4), (stack + 48) as u32);
    let qx = read_f32(stack + 48);
    let ox = read_f32(this + 0xAC);
    let layer_global = read_u8(0x8042_9D28);
    let qy = read_f32(stack + 52);
    write_f32(stack + 48, qx - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 52, qy - oy);
    write_u8(shape + 0x4A, layer_global);
    write_u8(shape + 0x45, 3);
    let a = read_f32(stack + 60);
    let b = read_f32(stack + 56);
    let c = read_f32(stack + 52);
    let d = read_f32(stack + 48);
    write_f32(stack + 8, b);
    write_f32(stack + 12, a);
    write_f32(stack, d);
    write_f32(stack + 4, c);
    call4(0x800D_B4A0, shape as u32, this as u32, (stack + 8) as u32, stack as u32);
    write_u32(shape + 0x3C, 0x0008_0004);
    call1(0x800D_AE80, shape as u32);

    let turn = (param >> 28) as u8;
    let has_flag = flag != 0;
    write_u32(this + 0x1380, 0);
    write_u8(this + 0x1392, turn);
    write_u8(this + 0x138C, u8::from(has_flag));
    let states = this + 916;
    if has_flag {
        call2(virtual_slot(states, 0x18), states as u32, platform::rel(0x8082_E6E8u32));
    } else if call2(platform::rel(0x806E_D080usize), this as u32, u32::from(turn)) == 0 {
        call2(virtual_slot(states, 0x18), states as u32, platform::rel(0x8082_E728u32));
    }
    1
}

/// Per-frame update: moves every part and its collision shape.
///
/// # Original (untabled)
/// - Address: `0x806ED9A0` (`d_basesNP`), 568 bytes.
pub unsafe fn execute_806ed9a0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    call1(platform::rel(0x806E_D260usize), this as u32);
    let states = this + 916;
    call1(virtual_slot(states, 0x10), states as u32);
    call1(platform::rel(0x806E_D340usize), this as u32);
    call1(platform::rel(0x806E_D460usize), this as u32);
    if read_u8(this + 0x138D) != 0 {
        call1(platform::rel(0x806E_D4B0usize), this as u32);
    }
    write_u8(this + 0x138D, 0);
    let mut entry = this + 4132;
    let base = read_u32(this + 0x1024) as usize;
    write_u16(this + 0x59C, 630);
    let end = read_u32(this + 0x1388) as usize;
    let x = read_f32(base + 0x16C);
    write_f32(this + 0xAC, x);
    let y = read_f32(base + 0x170);
    write_f32(this + 0xB0, y);
    let z = read_f32(base + 0x174);
    write_f32(this + 0xB4, z);
    loop {
        call1(platform::rel(0x806E_C4A0usize), read_u32(entry));
        entry += 4;
        if entry >= end {
            break;
        }
    }

    let first = read_u32(this + 0x1024);
    let mut entry = this + 4132;
    call2(platform::rel(0x806E_C6D0usize), first, (stack + 8) as u32);
    let px = read_f32(stack + 8);
    let ox = read_f32(this + 0xAC);
    let py = read_f32(stack + 12);
    write_f32(stack + 8, px - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 12, py - oy);
    call2(platform::rel(0x806E_C5F0usize), read_u32(entry), stack as u32);

    let qx = read_f32(stack);
    let mut shape = this + 4164;
    let ox = read_f32(this + 0xAC);
    let qy = read_f32(stack + 4);
    write_f32(stack, qx - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 4, qy - oy);
    call3(platform::rel(0x806E_D4E0usize), shape as u32, (stack + 8) as u32, stack as u32);
    let x = read_f32(stack);
    shape += 92;
    let y = read_f32(stack + 4);
    write_f32(stack + 8, x);
    write_f32(stack + 12, y);
    let end = read_u32(this + 0x1388) as usize;
    loop {
        entry += 4;
        if entry >= end {
            break;
        }
        call2(platform::rel(0x806E_C5F0usize), read_u32(entry), stack as u32);
        let qx = read_f32(stack);
        let ox = read_f32(this + 0xAC);
        let qy = read_f32(stack + 4);
        write_f32(stack, qx - ox);
        let oy = read_f32(this + 0xB0);
        write_f32(stack + 4, qy - oy);
        call3(platform::rel(0x806E_D4E0usize), shape as u32, (stack + 8) as u32, stack as u32);
        let x = read_f32(stack);
        shape += 92;
        let y = read_f32(stack + 4);
        write_f32(stack + 8, x);
        write_f32(stack + 12, y);
    }
    call2(platform::rel(0x806E_C780usize), read_u32(entry - 4), stack as u32);
    let qx = read_f32(stack);
    let ox = read_f32(this + 0xAC);
    let qy = read_f32(stack + 4);
    write_f32(stack, qx - ox);
    let oy = read_f32(this + 0xB0);
    write_f32(stack + 4, qy - oy);
    call3(platform::rel(0x806E_D4E0usize), shape as u32, (stack + 8) as u32, stack as u32);

    let now = read_u8(this + 0x1393);
    let mut previous = read_u8(this + 0x1394);
    let mut current = now;
    for player in 0..4u32 {
        if previous & 1 != 0 && current & 1 == 0 {
            let volume = read_f32(this + 0x1384);
            let object = call1(0x8005_F900, player);
            platform::guest_fn!(0x8005_7820, fn(u32, f32))(object, volume);
        }
        current >>= 1;
        previous >>= 1;
    }
    write_u8(this + 0x1394, now);
    1
}

/// Calls `0x806EC560` on every part.
///
/// # Original (untabled)
/// - Address: `0x806EDBE0` (`d_basesNP`), 76 bytes.
pub unsafe fn draw_parts_806edbe0(this: usize) -> u32 {
    let mut entry = this + 4132;
    let end = read_u32(this + 0x1388) as usize;
    loop {
        call1(platform::rel(0x806E_C560usize), read_u32(entry));
        entry += 4;
        if entry >= end {
            break;
        }
    }
    1
}

/// Releases every collision shape.
///
/// # Original (untabled)
/// - Address: `0x806EDC30` (`d_basesNP`), 120 bytes.
pub unsafe fn release_shapes_806edc30(this: usize) -> u32 {
    let mut entry = this + 4132;
    let mut shape = this + 4164;
    call1(0x800D_AED0, shape as u32);
    let end = read_u32(this + 0x1388) as usize;
    shape += 92;
    loop {
        entry += 4;
        if entry >= end {
            break;
        }
        call1(0x800D_AED0, shape as u32);
        shape += 92;
    }
    call1(0x800D_AED0, shape as u32);
    1
}

/// Turns toward the stored target and sets the velocity.
///
/// # Original (untabled)
/// - Address: `0x806EE790` (`d_basesNP`), 312 bytes.
pub unsafe fn aim_at_target_806ee790(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let target_y = read_f32(this + 0x46C);
    let target_x = read_f32(this + 0x468);
    let x = read_f32(this + 0xAC);
    let target_z = read_f32(this + 0x470);
    let y = read_f32(this + 0xB0);
    let dx = target_x - x;
    write_f32(stack + 4, target_x);
    let dy = target_y - y;
    write_f32(stack + 8, target_y);
    write_f32(stack + 12, target_z);
    let result = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32)(dy, dx);
    let side = read_u8(this + 0x348);
    let mut angle = result as i16 as i32;
    if side == 0 {
        if (angle.wrapping_sub(8193) as u32 & 0xFFFF) <= 0x5FFF {
            angle = 8192;
        } else {
            let low = angle as u32 & 0xFFFF;
            if low > 0x8000 && low < 0xE000 {
                angle = -8192;
            }
        }
    } else {
        let low = angle as u32 & 0xFFFF;
        if low <= 0x5FFF {
            angle = 24576;
        } else if low > 0xA000 {
            angle = -24576;
        }
    }
    let base = read_u16(this + 0x6E0) as i16 as i32;
    let turned = angle.wrapping_add(base);
    let heading = turned as i16 as i32;
    write_u16(this + 0x104, (heading + 0x10000 - 16384) as u16);
    write_u16(stack + 2, turned as u16);
    let sample = f32::from(read_u16(stack + 2));
    let scale = read_f32(platform::rel(0x807C_BFC8usize));
    let cosine = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(scale * sample);
    let speed = read_f32(this + 0x6E4);
    write_f32(this + 0xE8, speed * cosine);
    write_u16(stack, heading as u16);
    let sample = f32::from(read_u16(stack));
    let scale = read_f32(platform::rel(0x807C_BFC8usize));
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(scale * sample);
    let speed = read_f32(this + 0x6E4);
    let zero = read_f32(platform::rel(0x807C_BFCCusize));
    write_f32(this + 0xF0, zero);
    write_f32(this + 0xEC, speed * sine);
}

/// Per-frame update: timers, homing on the target and the base-class steps.
///
/// # Original (untabled)
/// - Address: `0x806EE9D0` (`d_basesNP`), 496 bytes.
pub unsafe fn execute_806ee9d0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let timer = read_u16(this + 0x6E8) as i16 as i32;
    if timer == 0 {
        if read_u8(this + 0x1EA) == 0 {
            call1(0x8008_C330, (this + 328) as u32);
        }
    } else {
        write_u16(this + 0x6E8, (timer - 1) as u16);
    }
    let state = read_i32(this + 0x360);
    if state == 1 {
        if read_u16(this + 0x6F4) == 0 {
            let reload = read_u16(this + 0x6EA);
            write_u32(this + 0x360, 2);
            write_u16(this + 0x6F4, reload);
        }
    } else if state == 2 && read_u16(this + 0x6F4) != 0 {
        let target = read_u32(this + 0x6DC) as usize;
        if target != 0 {
            let ty = read_f32(target + 4);
            let y = read_f32(this + 0xB0);
            let tx = read_f32(target);
            let x = read_f32(this + 0xAC);
            let dy = ty - y;
            let zero = read_f32(platform::rel(0x807C_BFCCusize));
            let dx = tx - x;
            write_f32(stack + 28, dy);
            write_f32(stack + 24, dx);
            write_f32(stack + 32, zero);
            call1(0x8017_0980, (stack + 24) as u32);
            let accel = read_f32(this + 0x6F0);
            let ny = read_f32(stack + 28);
            let nz = read_f32(stack + 32);
            let ay = ny * accel;
            let nx = read_f32(stack + 24);
            let az = nz * accel;
            let vz = read_f32(this + 0xF0);
            let ax = nx * accel;
            let vy = read_f32(this + 0xEC);
            let sum_y = ay + vy;
            let vx = read_f32(this + 0xE8);
            let sum_z = az + vz;
            write_f32(stack + 12, ax);
            let sum_x = ax + vx;
            write_f32(stack + 16, ay);
            write_f32(stack + 20, az);
            write_f32(stack, sum_x);
            write_f32(stack + 4, sum_y);
            write_f32(stack + 8, sum_z);
            write_f32(this + 0xE8, sum_x);
            write_f32(this + 0xEC, sum_y);
            write_f32(this + 0xF0, sum_z);
            call1(0x8017_0980, (this + 232) as u32);
            let speed = read_f32(this + 0x6E4);
            let x = read_f32(this + 0xE8);
            let y = read_f32(this + 0xEC);
            let z = read_f32(this + 0xF0);
            write_f32(this + 0xE8, x * speed);
            write_f32(this + 0xEC, y * speed);
            write_f32(this + 0xF0, z * speed);
        }
    }
    call1(virtual_slot(this + 0x434, 0x14), (this + 1076) as u32);
    call1(0x8006_CD40, this as u32);
    let count = read_i32(this + 0x480);
    if count > 0 {
        write_u32(this + 0x480, (count - 1) as u32);
        call1(virtual_slot(this + 0x60, 0x140), this as u32);
    }
    call1(virtual_slot(this + 0x60, 0x13C), this as u32);
    if call1(virtual_slot(this + 0x60, 0x154), this as u32) != 0 {
        call1(virtual_slot(this + 0x60, 0x164), this as u32);
        call1(0x8016_2510, this as u32);
    }
}

/// Deletes every child that still exists.
///
/// # Original (untabled)
/// - Address: `0x806EEC30` (`d_basesNP`), 112 bytes.
pub unsafe fn delete_children_806eec30(this: usize) -> u32 {
    let mut slot = this;
    let mut index = 0i32;
    while index < read_i32(this + 0x394) {
        let child = call1(0x8016_2D00, read_u32(slot + 0x398));
        if child != 0 {
            call1(0x8016_2510, child);
        }
        slot += 4;
        index += 1;
    }
    1
}

/// Calls `0x806EE8D0` on every child of one class.
///
/// # Original (untabled)
/// - Address: `0x806EEEF0` (`d_basesNP`), 156 bytes.
pub unsafe fn notify_children_806eeef0(this: usize) {
    let mut slot = this;
    let mut index = 0i32;
    while index < read_i32(this + 0x394) {
        let child = call1(0x8016_2D00, read_u32(slot + 0x398));
        if child != 0 {
            let states = child as usize + 0x394;
            let state = call1(virtual_slot(states, 0x28), states as u32);
            let matched = call2(
                virtual_slot(state as usize, 0x14),
                state,
                platform::rel(0x8082_CB04u32),
            );
            if matched != 0 {
                call1(platform::rel(0x806E_E8D0usize), child);
            }
        }
        slot += 4;
        index += 1;
    }
}

/// Sets the side of every child, restarts those of one class and plays a sound.
///
/// # Original (untabled)
/// - Address: `0x806EEF90` (`d_basesNP`), 216 bytes.
pub unsafe fn start_children_806eef90(this: usize, arg4: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let mut slot = this;
    let mut index = 0i32;
    while index < read_i32(this + 0x394) {
        let child = call1(0x8016_2D00, read_u32(slot + 0x398));
        if child != 0 {
            write_u8(child as usize + 0x348, arg4 as u8);
            let states = child as usize + 0x394;
            let state = call1(virtual_slot(states, 0x28), states as u32);
            let matched = call2(
                virtual_slot(state as usize, 0x14),
                state,
                platform::rel(0x8082_CB04u32),
            );
            if matched != 0 {
                call1(virtual_slot(child as usize + 0x60, 0x11C), child);
            }
        }
        slot += 4;
        index += 1;
    }
    let sound = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 172) as u32);
    call4(0x8019_8C30, sound, 1410, stack as u32, 0);
}

/// Per-frame update of the object with its blocks, water check and ripple.
///
/// # Original (untabled)
/// - Address: `0x806F0690` (`d_basesNP`), 1148 bytes.
pub unsafe fn execute_806f0690(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let mode = read_u8(this + 0x965) as usize;
    let data = platform::rel(0x807C_BFF0usize);
    let names = platform::rel(0x807F_ED38usize);
    let halves = data + mode * 2;
    let words = data + mode * 4;
    let turn0 = read_u16(halves + 0x46);
    let f0 = read_f32(words + 0x20);
    let f1 = read_f32(words + 0x28);
    let f2 = read_f32(words + 0x30);
    let f3 = read_f32(words + 0x38);
    let turn1 = read_u16(halves + 0x4A);
    let turn2 = read_u16(halves + 0x4E);
    let turn3 = read_u16(halves + 0x52);
    let turn4 = read_u16(halves + 0x56);
    write_f32(this + 0x6D0, f0);
    write_f32(this + 0x6D4, f1);
    write_f32(this + 0x6DC, f2);
    write_f32(this + 0x6D8, f3);
    write_u16(this + 0x6EE, turn0);
    write_u16(this + 0x6E4, turn1);
    write_u16(this + 0x6E6, turn2);
    write_u16(this + 0x6EA, turn3);
    write_u16(this + 0x6EC, turn4);
    call1(virtual_slot(this + 0x430, 0x14), (this + 0x430) as u32);
    call1(virtual_slot(this + 0x468, 0x14), (this + 1128) as u32);
    call1(virtual_slot(this + 0x3F0, 0x1C), (this + 1008) as u32);
    call1(virtual_slot(this + 0x4C8, 0x14), (this + 1224) as u32);
    call1(virtual_slot(this + 0x394, 0x10), (this + 916) as u32);

    let side = read_u8(this + 0x348) as usize;
    let zero = read_f32(data + 0x14);
    let direction = read_u8(0x8042_C1A0 + side) as i8 as i32;
    let mut entered = 0u32;
    let was_in = read_u8(this + 0x958);
    write_f32(this + 0xDC, zero);
    let angle = direction.wrapping_mul(11520);
    write_f32(this + 0xE0, zero);
    write_f32(this + 0xE4, zero);
    write_u16(this + 0x102, angle as u16);
    write_u8(this + 0x959, was_in);
    write_u32(stack + 16, 0);
    let in_water = call2(platform::rel(0x806F_0DB0usize), this as u32, (stack + 16) as u32);
    write_u8(this + 0x958, u8::from(in_water != 0));
    if in_water != 0 && read_u8(this + 0x959) == 0 {
        entered = 1;
    }
    let manager = read_u32(0x8042_A008) as usize;
    let ground = (read_u32(manager + 0x30) >> 2) & 1;
    if ground != 0 && read_u8(this + 0x95B) == 0 {
        entered = 1;
    }
    write_u8(this + 0x95B, u8::from(ground != 0));

    if entered != 0 {
        let sound = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 24) as u32, (this + 172) as u32);
        call4(0x8019_7F00, sound, 560, (stack + 24) as u32, 0);
        let model = (this + 1004) as u32;
        let res = call2(0x8023_9E30, model, (names + 32) as u32);
        let anim = call2(0x8023_A0B0, model, (names + 52) as u32);
        write_u32(stack + 12, anim);
        call4(0x8016_51F0, (this + 1128) as u32, (this + 1008) as u32, (stack + 12) as u32, 1);
        let player = read_u32(this + 0x46C) as usize;
        call1(virtual_slot(player, 0x34), player as u32);
        write_u32(stack + 8, res);
        call4(virtual_slot(player, 0x50), player as u32, (stack + 8) as u32, 20, 1);
        let rate = read_f32(data + 0x94);
        platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))((this + 1008) as u32, (this + 1184) as u32, rate);
        let colour = call2(0x8023_A270, model, (names + 52) as u32);
        write_u32(stack + 4, colour);
        call5(0x8016_7800, (this + 1224) as u32, (this + 1008) as u32, (stack + 4) as u32, 1, 1);
        call2(virtual_slot(this + 0x3F0, 0x18), (this + 1008) as u32, (this + 1224) as u32);
        let deep = read_u32(stack + 16);
        let kind: u32 = if deep != 0 || ground != 0 { 1 } else { 0 };
        let words = data + (kind * 4) as usize;
        write_u8(this + 0x965, kind as u8);
        let f0 = read_f32(words + 0x20);
        let f2 = read_f32(words + 0x28);
        let f3 = read_f32(words + 0x30);
        let f4 = read_f32(words + 0x38);
        write_f32(this + 0x6D0, f0);
        let f1 = read_f32(words + 0x18);
        write_f32(this + 0x6D4, f2);
        write_f32(this + 0x6DC, f3);
        write_f32(this + 0x6D8, f4);
        platform::guest_fn!(0x800D_81D0, fn(u32, f32))((this + 1736) as u32, f1);
        let base = read_u16(this + 0x6E0);
        let halves = data + (kind * 2) as usize;
        let turn0 = read_u16(halves + 0x46);
        let turn1 = read_u16(halves + 0x4A);
        let turn2 = read_u16(halves + 0x4E);
        let turned = base.wrapping_add(turn0);
        let turn3 = read_u16(halves + 0x52);
        let turn4 = read_u16(halves + 0x56);
        write_u16(this + 0x6EE, turn0);
        write_u16(this + 0x6E4, turn1);
        write_u16(this + 0x6E6, turn2);
        write_u16(this + 0x6EA, turn3);
        write_u16(this + 0x6EC, turn4);
        write_u16(this + 0x6E0, turned);
    }

    if call2(0x8016_7B50, (this + 1224) as u32, 1) != 0 {
        let colour = call2(0x8023_A270, (this + 1004) as u32, (names + 44) as u32);
        write_u32(stack, colour);
        call5(0x8016_7800, (this + 1224) as u32, (this + 1008) as u32, stack as u32, 1, 0);
        call2(virtual_slot(this + 0x3F0, 0x18), (this + 1008) as u32, (this + 1224) as u32);
    }
    call1(0x800D_80D0, (this + 1736) as u32);
    let tilt = read_u16(this + 0x952);
    let sway = call1(0x800D_F890, (this + 1760) as u32);
    write_u16(this + 0x104, (u32::from(tilt).wrapping_add(sway)) as u16);
    call1(platform::rel(0x806F_0D00usize), this as u32);
    call1(platform::rel(0x806F_1170usize), this as u32);
    call1(platform::rel(0x806F_0C10usize), this as u32);
    if read_u8(this + 0x957) != 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    let x = read_f32(this + 0xAC);
    write_f32(stack + 32, x);
    let offset = read_f32(data + 0xB0);
    let y = read_f32(this + 0xB0);
    write_f32(stack + 36, y);
    let limit = read_f32(data + 0xB4);
    let z = read_f32(this + 0xB4);
    write_f32(stack + 40, z);
    let z = read_f32(this + 0xB4);
    write_f32(stack + 40, offset + z);
    let y = read_f32(this + 0xB0);
    if y > limit {
        if read_u8(this + 0x95A) == 0 {
            let method = virtual_slot(this + 0x4F4, 0xA0);
            call6(
                method,
                (this + 1268) as u32,
                (names + 68) as u32,
                0,
                (stack + 32) as u32,
                (this + 256) as u32,
                0,
            );
            write_u8(this + 0x95A, 1);
        }
    } else {
        write_u8(this + 0x95A, 0);
    }
    if read_u8(this + 0x95A) != 0 {
        let method = virtual_slot(this + 0x4F4, 0xB0);
        call4(method, (this + 1268) as u32, (stack + 32) as u32, 0, 0);
    }
    1
}

/// Builds a matrix, turns it by the table angle and copies it out, for indexes 2 to 5.
///
/// # Original (untabled)
/// - Address: `0x806F1640` (`d_basesNP`), 120 bytes.
pub unsafe fn get_part_matrix_806f1640(this: usize, arg4: u32, arg5: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let index = arg4.wrapping_sub(2);
    if index > 3 {
        return;
    }
    let owner = read_u32(this + 4) as usize;
    let angle = read_u16(owner + (index * 2) as usize + 0x74A);
    call2(0x801C_0500, read_u32(arg5), (stack + 8) as u32);
    write_u16(stack, angle);
    call2(0x8016_EEF0, (stack + 8) as u32, stack as u32);
    let destination = read_u32(arg5);
    call2(0x801C_0500, (stack + 8) as u32, destination);
}

/// Binds the textures of every model in every group.
///
/// # Original (untabled)
/// - Address: `0x806F30F0` (`d_basesNP`), 596 bytes.
pub unsafe fn bind_textures_806f30f0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;

    let names = platform::rel(0x807F_F348usize);
    call1(platform::rel(0x806F_3350usize), this as u32);
    let mut group = this;
    let mut model = this + 500;
    let mut index = 0i32;
    while index < read_i32(this + 0xBEBC) {
        let count = call1(0x8016_8400, model as u32);
        write_u32(stack + 8, count);
        for offset in [
            7668usize, 7676, 7684, 7692, 7700, 7708, 7716, 7724, 7732, 7740, 7748, 7756, 7764, 7772, 7784, 7792,
            7800, 7808, 7816, 7824,
        ] {
            call3(0x8016_4C50, (names + offset) as u32, model as u32, 0);
        }
        let mut material = 0u32;
        loop {
            if material >= call1(0x8023_B8C0, (stack + 8) as u32) {
                break;
            }
            let texture = read_u32(group + 0x1F8);
            let mut matched = false;
            if texture != 0 {
                write_u32(stack, 0x802F_8FF0);
                if call2(virtual_slot(texture as usize, 0x8), texture, stack as u32) != 0 {
                    matched = true;
                }
            }
            let resource = if matched { texture } else { 0 };
            call3(0x8025_C660, (stack + 12) as u32, resource, material);
            let found = call2(0x8025_C510, (stack + 12) as u32, 0);
            write_u32(stack + 4, found);
            if found != 0 {
                call2(0x8023_D120, (stack + 4) as u32, 0);
            }
            material += 1;
        }
        model += 64;
        group += 64;
        index += 1;
    }
    1
}

/// Looks up `table[entry][case]` for the current colour and stores it in the group.
unsafe fn copy_colour_entry(table_field: usize, entry: usize, case: u8, first: usize, destination: usize) {
    let column = first + 0x10 * usize::from(case.min(5));
    let table = read_u32(table_field) as usize;
    let value = read_u32(table + entry + column);
    write_u32(destination, value);
}

/// Applies the animations of the current colour to every group and advances them.
///
/// # Original (untabled)
/// - Address: `0x806F3B80` (`d_basesNP`), 1904 bytes.
pub unsafe fn update_animations_806f3b80(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;

    let settings = read_u32(0x8042_A1B8) as usize;
    let colour = this + 0xBEB5;
    let old = read_u8(colour);
    let mut changed = false;
    let mut old_colour_anim = 0u32;
    let mut old_mode_anim = 0u32;
    if read_u8(settings + 0x19C) != 0 {
        return 1;
    }
    let wanted = read_u32(settings + 0x168);
    if u32::from(old) != wanted {
        write_u8(colour, wanted as u8);
        changed = true;
    }
    let big = this + 0x10000;
    write_u32(stack + 20, big as u32);
    write_u32(stack + 16, u32::from(old) * 44);
    write_u32(stack + 24, big as u32);

    let mut group = this;
    let mut body = this + 340;
    let mut model = this + 500;
    let mut chr = this + 3060;
    let mut srt = this + 16500;
    let mut clr = this + 27060;
    let mut pat = this + 0x92F4;
    let mut index = 0i32;
    let mut entry = 0usize;
    while index < read_i32(read_u32(stack + 24) as usize - 0x4144) {
        let case = read_u8(read_u32(stack + 20) as usize - 0x414B);
        if case != 0 {
            old_colour_anim = read_u32(group + 0xBD74);
            old_mode_anim = read_u32(group + 0xBE14);
        }
        copy_colour_entry(this + 0xBEB8, entry, case, 0x4, group + 0xBC34);
        let case = read_u8(colour);
        copy_colour_entry(this + 0xBEB8, entry, case, 0x8, group + 0xBCD4);
        let case = read_u8(colour);
        copy_colour_entry(this + 0xBEB8, entry, case, 0x10, group + 0xBE14);
        let case = read_u8(colour);
        copy_colour_entry(this + 0xBEB8, entry, case, 0xC, group + 0xBD74);

        if changed {
            let set_blend = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32));
            let chr_name = read_u32(group + 0xBC34);
            if chr_name != 0 {
                let anim = call2(0x8023_A0B0, body as u32, chr_name);
                write_u32(stack + 12, anim);
                let target = chr + usize::from(read_u8(colour)) * 56;
                call4(0x8016_51F0, target as u32, model as u32, (stack + 12) as u32, 1);
                let blend = read_f32(platform::rel(0x807C_C110usize));
                let target = chr + usize::from(read_u8(colour)) * 56;
                set_blend(model as u32, target as u32, blend);
                let frame = read_f32(platform::rel(0x807C_C110usize));
                let target = chr + usize::from(read_u8(colour)) * 56;
                platform::guest_fn!(0x8016_80E0, fn(u32, f32))(target as u32, frame);
                let rate = read_f32(platform::rel(0x807C_C114usize));
                let target = chr + usize::from(read_u8(colour)) * 56;
                platform::guest_fn!(0x8016_8FE0, fn(u32, f32))(target as u32, rate);
            }
            let srt_name = read_u32(group + 0xBCD4);
            if srt_name != 0 {
                let anim = call2(0x8023_A200, body as u32, srt_name);
                write_u32(stack + 8, anim);
                let target = srt + usize::from(read_u8(colour)) * 44;
                call5(0x8016_6BD0, target as u32, model as u32, (stack + 8) as u32, 0, 0);
                let blend = read_f32(platform::rel(0x807C_C110usize));
                let target = srt + usize::from(read_u8(colour)) * 44;
                set_blend(model as u32, target as u32, blend);
                let frame = read_f32(platform::rel(0x807C_C110usize));
                let target = srt + usize::from(read_u8(colour)) * 44;
                platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32))(target as u32, 0, frame);
                let rate = read_f32(platform::rel(0x807C_C114usize));
                let target = srt + usize::from(read_u8(colour)) * 44;
                platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32))(target as u32, 0, rate);
            }
            let clr_name = read_u32(group + 0xBE14);
            if clr_name != 0 {
                let anim = call2(0x8023_A270, body as u32, clr_name);
                write_u32(stack + 4, anim);
                let target = clr + usize::from(read_u8(colour)) * 44;
                call5(0x8016_7800, target as u32, model as u32, (stack + 4) as u32, 0, 0);
                let blend = read_f32(platform::rel(0x807C_C110usize));
                let target = clr + usize::from(read_u8(colour)) * 44;
                set_blend(model as u32, target as u32, blend);
                let frame = read_f32(platform::rel(0x807C_C110usize));
                let target = clr + usize::from(read_u8(colour)) * 44;
                platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32))(target as u32, 0, frame);
                let set_rate = platform::guest_fn!(0x8016_7B20, fn(u32, u32, f32));
                if old_mode_anim == read_u32(group + 0xBE14) && read_u8(colour) != 0 {
                    let previous = clr + read_u32(stack + 16) as usize;
                    let rate = platform::guest_fn!(0x8016_7B10, fn(u32, u32) -> f32)(previous as u32, 0);
                    let target = clr + usize::from(read_u8(colour)) * 44;
                    set_rate(target as u32, 0, rate);
                } else {
                    let rate = read_f32(platform::rel(0x807C_C114usize));
                    let target = clr + usize::from(read_u8(colour)) * 44;
                    set_rate(target as u32, 0, rate);
                }
            }
            let pat_name = read_u32(group + 0xBD74);
            if pat_name != 0 && old_colour_anim != pat_name {
                let anim = call2(0x8023_A190, body as u32, pat_name);
                write_u32(stack, anim);
                let target = pat + usize::from(read_u8(colour)) * 44;
                call5(0x8016_5FD0, target as u32, model as u32, stack as u32, 0, 0);
                let blend = read_f32(platform::rel(0x807C_C110usize));
                let target = pat + usize::from(read_u8(colour)) * 44;
                set_blend(model as u32, target as u32, blend);
                let frame = read_f32(platform::rel(0x807C_C110usize));
                let target = pat + usize::from(read_u8(colour)) * 44;
                platform::guest_fn!(0x8016_6310, fn(u32, u32, f32))(target as u32, 0, frame);
                let rate = read_f32(platform::rel(0x807C_C114usize));
                let target = pat + usize::from(read_u8(colour)) * 44;
                platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32))(target as u32, 0, rate);
            }
        }

        if read_u32(group + 0xBC34) != 0 {
            call1(virtual_slot(model, 0x1C), model as u32);
        }
        if read_u32(group + 0xBCD4) != 0 {
            let target = srt + usize::from(read_u8(colour)) * 44;
            call1(virtual_slot(target, 0x14), target as u32);
        }
        if read_u32(group + 0xBE14) != 0 {
            let target = clr + usize::from(read_u8(colour)) * 44;
            call1(virtual_slot(target, 0x14), target as u32);
        }
        if read_u32(group + 0xBD74) != 0 {
            let target = pat + usize::from(read_u8(colour)) * 44;
            call1(virtual_slot(target, 0x14), target as u32);
        }
        group += 4;
        entry += 100;
        body += 4;
        model += 64;
        chr += 336;
        srt += 264;
        clr += 264;
        pat += 264;
        index += 1;
    }
    1
}

/// Rolls each of the two materials' visibility at random and applies it.
///
/// # Original (untabled)
/// - Address: `0x806F5470` (`d_basesNP`), 168 bytes.
pub unsafe fn randomise_visibility_806f5470(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let model = (this + 1348) as u32;
    let file = call1(0x8016_8400, model);
    write_u32(stack, file);
    let names = platform::rel(0x8080_1530usize);
    for index in 0..2usize {
        let roll = call1(0x800B_2EE0, 100);
        let shift = (roll ^ 0xA).leading_zeros();
        let visible = (10u32.checked_shl(shift).unwrap_or(0) >> 31) as u8;
        write_u8(this + index + 0x764, visible);
        let name = read_u32(names + index * 4);
        let found = call2(0x8023_B200, stack as u32, name);
        let material = if found != 0 { read_u32(found as usize + 0xC) } else { 0 };
        let visible = read_u8(this + index + 0x764);
        call3(0x8000_D660, model, material, u32::from(visible));
    }
}

/// Copies the two materials' visibility from another object and applies it.
///
/// # Original (untabled)
/// - Address: `0x806F5520` (`d_basesNP`), 152 bytes.
pub unsafe fn copy_visibility_806f5520(this: usize, arg4: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let model = (this + 1348) as u32;
    let file = call1(0x8016_8400, model);
    write_u32(stack, file);
    let names = platform::rel(0x8080_1530usize);
    for index in 0..2usize {
        let source = read_u8(arg4 + index + 0x764);
        write_u8(this + index + 0x764, source);
        let name = read_u32(names + index * 4);
        let found = call2(0x8023_B200, stack as u32, name);
        let material = if found != 0 { read_u32(found as usize + 0xC) } else { 0 };
        let visible = read_u8(this + index + 0x764);
        call3(0x8000_D660, model, material, u32::from(visible));
    }
}

/// Initialises positions, the two hit cylinders and the material visibility.
///
/// # Original (untabled)
/// - Address: `0x806F5770` (`d_basesNP`), 396 bytes.
pub unsafe fn create_806f5770(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_C1C0usize);
    let zero = read_f32(data + 0x4);
    let c0 = read_f32(data + 0x8);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x74C, x);
    let c1 = read_f32(data + 0xC);
    write_f32(this + 0x758, x);
    let c2 = read_f32(data + 0x10);
    write_f32(this + 0x750, y);
    let c3 = read_f32(data + 0x14);
    write_f32(this + 0x754, z);
    write_f32(this + 0x75C, y);
    write_f32(this + 0x760, z);
    write_f32(this + 0xDC, zero);
    write_f32(this + 0xE0, zero);
    write_f32(this + 0xE4, zero);
    write_f32(stack + 4, zero);
    write_f32(stack + 8, zero);
    write_f32(stack + 12, zero);
    write_f32(stack + 16, c0);
    write_f32(stack + 20, c1);
    write_f32(stack + 24, c2);
    write_f32(stack + 28, c3);
    write_u32(stack + 32, 0);
    write_u32(stack + 36, 0);
    write_u32(stack + 40, 0);
    let layer = read_u8(this + 0x38F);
    call6(
        0x8007_FB10,
        (this + 1412) as u32,
        this as u32,
        (stack + 16) as u32,
        3,
        u32::from(layer),
        (stack + 4) as u32,
    );
    call1(0x8007_F900, (this + 1412) as u32);
    let c0 = read_f32(data + 0x18);
    let c1 = read_f32(data + 0xC);
    let c2 = read_f32(data + 0x1C);
    let c3 = read_f32(data + 0x14);
    write_f32(stack + 16, c0);
    write_f32(stack + 20, c1);
    write_f32(stack + 24, c2);
    write_f32(stack + 28, c3);
    write_u32(stack + 32, 0);
    write_u32(stack + 36, 0);
    write_u32(stack + 40, 0);
    let layer = read_u8(this + 0x38F);
    call6(
        0x8007_FB10,
        (this + 1640) as u32,
        this as u32,
        (stack + 16) as u32,
        3,
        u32::from(layer),
        (stack + 4) as u32,
    );
    call1(0x8007_F900, (this + 1640) as u32);
    let model = (this + 1348) as u32;
    let file = call1(0x8016_8400, model);
    write_u32(stack, file);
    let names = platform::rel(0x8080_1530usize);
    for index in 0..2usize {
        write_u8(this + index + 0x764, 0);
        let name = read_u32(names + index * 4);
        let found = call2(0x8023_B200, stack as u32, name);
        let material = if found != 0 { read_u32(found as usize + 0xC) } else { 0 };
        call3(0x8000_D660, model, material, 0);
    }
    1
}

/// Runs a state step, a virtual and `0x8007FDA0` on both hit cylinders.
///
/// # Original (untabled)
/// - Address: `0x806F5900` (`d_basesNP`), 124 bytes.
pub unsafe fn execute_806f5900(this: usize) -> u32 {
    call1(virtual_slot(this + 0x394, 0x10), (this + 916) as u32);
    call1(virtual_slot(this + 0x60, 0x2A0), this as u32);
    let mut cylinder = this + 1412;
    for _ in 0..2 {
        call1(0x8007_FDA0, cylinder as u32);
        cylinder += 228;
    }
    1
}

/// Calls `0x8007F950` on both hit cylinders.
///
/// # Original (untabled)
/// - Address: `0x806F59E0` (`d_basesNP`), 80 bytes.
pub unsafe fn release_cylinders_806f59e0(this: usize) -> u32 {
    let mut cylinder = this + 1412;
    for _ in 0..2 {
        call1(0x8007_F950, cylinder as u32);
        cylinder += 228;
    }
    1
}

/// Awards the collector, plays the sound and effect, and deletes itself.
///
/// # Original (untabled)
/// - Address: `0x806F6AF0` (`d_basesNP`), 848 bytes.
pub unsafe fn collect_806f6af0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;

    let player = read_u32(arg5 + 4) as usize;
    let score = read_u32(0x8042_A050);
    let names = platform::rel(0x8080_1BA0usize);
    let id = call1(virtual_slot(player + 0x60, 0x6C), player as u32) as usize;
    let number = read_u8(id) as i8 as i32 as u32;
    let count = read_u32(this + 0x720);
    call4(0x800E_2410, score, (this + 172) as u32, count.wrapping_sub(1), number);
    let manager_slot = platform::rel(0x8082_ED60usize);
    let manager = read_u32(manager_slot);
    if manager != 0 {
        let id = call1(virtual_slot(player + 0x60, 0x6C), player as u32) as usize;
        let number = read_u8(id) as i8 as i32 as u32;
        let count = read_u32(this + 0x720);
        call3(platform::rel(0x806F_8EB0usize), manager, number, count);
    }
    let id = call1(virtual_slot(player + 0x60, 0x6C), player as u32) as usize;
    let number = read_u8(id) as i8 as i32;
    let count = read_u32(this + 0x720);
    let manager = read_u32(manager_slot);
    let record = manager.wrapping_add(number.wrapping_mul(12) as u32) as usize;
    let channel = read_u32(record + 0x78) as i16 as i32 as u32;
    let jingle = match count {
        1 => Some((32usize, 1527u32)),
        2 => Some((24, 1528)),
        3 => Some((16, 1529)),
        4 => Some((8, 1530)),
        _ => None,
    };
    if let Some((offset, sound_id)) = jingle {
        let sound = read_u32(0x8042_9D60);
        let position = (stack + offset) as u32;
        call2(0x8006_A4B0, position, (this + 172) as u32);
        call5(0x8019_8FC0, sound, sound_id, position, channel, 0);
    }
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    let z = read_f32(platform::rel(0x807C_C278usize));
    write_f32(stack + 40, x);
    write_f32(stack + 44, y);
    write_f32(stack + 48, z);
    let kind = read_u32(this + 0x524);
    write_u32(stack, 0xFFFF_FFFF);
    let colour: Option<[u8; 4]> = match kind {
        0 => Some([255, 255, 0, 255]),
        1 => Some([115, 255, 0, 255]),
        2 => Some([0, 203, 255, 255]),
        3 => Some([220, 0, 255, 255]),
        _ => None,
    };
    if let Some(colour) = colour {
        for (offset, value) in colour.iter().copied().enumerate() {
            write_u8(stack + offset, value);
        }
    }
    let effect = (this + 1828) as u32;
    call6(
        virtual_slot(this + 0x724, 0xA0),
        effect,
        (names + 80) as u32,
        0,
        (stack + 40) as u32,
        0,
        0,
    );
    let vtable = read_u32(this + 0x724) as usize;
    let red = u32::from(read_u8(stack));
    let method = read_u32(vtable + 0x58) as usize;
    let green = u32::from(read_u8(stack + 1));
    let blue = u32::from(read_u8(stack + 2));
    let alpha = u32::from(read_u8(stack + 3));
    call6(method, effect, red, green, blue, alpha, 3);
    call1(virtual_slot(this + 0x724, 0x94), effect);
    let form = read_u32(player + 0x14D4);
    let effect_name = match form {
        0 => names + 100,
        1 => names + 120,
        2 => names + 140,
        3 => names + 160,
        _ => player,
    };
    call5(0x8016_C890, effect_name as u32, 0, (stack + 40) as u32, 0, 0);
    call1(0x8016_2510, this as u32);
    1
}

/// Builds the matrices of the four wobbling models.
///
/// # Original (untabled)
/// - Address: `0x80700050` (`d_basesNP`), 368 bytes.
pub unsafe fn update_matrices_80700050(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_C4A0usize);
    let c34 = read_f32(data + 0x34);
    let magic = read_double(data + 0x18);
    let y = read_f32(this + 0xB0);
    write_u32(stack + 28, 3 ^ 0x8000_0000);
    let relative = y - c34;
    let c30 = read_f32(data + 0x30);
    write_u32(stack + 24, 0x4330_0000);
    // The int-to-float conversion of 3.
    let three = (read_double(stack + 24) - magic) as f32;
    let base = c30 + relative;
    let mut divisor = read_f32(data + 0x20);
    if divisor < three {
        divisor = three;
    }
    let numerator = read_f32(data + 0x38);
    let magic = read_double(data + 0x18);
    let mut model = this + 1348;
    let step = (f64::from(numerator) / f64::from(divisor)) as f32;
    let matrix = (this + 124) as u32;
    for index in 0..4u32 {
        write_u32(stack + 28, index ^ 0x8000_0000);
        let x = read_f32(this + 0xAC);
        write_u32(stack + 24, 0x4330_0000);
        let z = read_f32(this + 0xB4);
        write_f32(stack + 12, x);
        let number = (read_double(stack + 24) - magic) as f32;
        write_f32(stack + 20, z);
        let height = base + step * number;
        write_f32(stack + 16, height);
        platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(matrix, x, height, z);
        let ry = read_u16(this + 0x102);
        write_u16(stack + 8, ry);
        call2(0x8016_EDD0, matrix, (stack + 8) as u32);
        let rx = read_u16(this + 0x100);
        write_u16(stack + 4, rx);
        call2(0x8016_ECB0, matrix, (stack + 4) as u32);
        let rz = read_u16(this + 0x104);
        write_u16(stack, rz);
        call2(0x8016_EEF0, matrix, stack as u32);
        call2(0x8016_A170, model as u32, matrix);
        call2(0x8016_A150, model as u32, (this + 220) as u32);
        model += 64;
    }
}

/// Reads the sizes from the parameter word and sets the sensor rectangle.
///
/// # Original (untabled)
/// - Address: `0x80701040` (`d_basesNP`), 428 bytes.
pub unsafe fn create_80701040(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_C4F0usize);
    let magic = read_double(data + 0x30);
    let param = read_u32(this + 4);
    write_u32(stack + 24, 0x4330_0000);
    let width = ((param >> 4) & 0xF) + 1;
    let height_bits = (param >> 8) & 0xF;
    write_u32(stack + 16, 0x4330_0000);
    let height = height_bits + 1;
    write_u32(stack + 28, ((width << 4) & 0x000F_FFF0) ^ 0x8000_0000);
    let width_px = (read_double(stack + 24) - magic) as f32;
    write_u32(stack + 20, ((height << 4) & 0x000F_FFF0) ^ 0x8000_0000);
    let switch = (param & 0xF) | ((param >> 16) & 0xF0);
    let half = read_f32(data + 0x24);
    let half_width = half * width_px;
    let height_px = (read_double(stack + 16) - magic) as f32;
    write_u8(this + 0x412, switch as u8);
    let negative_width = -half_width;
    write_u16(this + 0x3F8, ((param >> 16) & 3) as u16);
    let half_height = half * height_px;
    write_u32(this + 0x3F0, param >> 28);
    write_u16(this + 0x404, ((param >> 24) & 3) as u16);
    write_u8(this + 0x413, ((param >> 26) & 1) as u8);
    write_u16(this + 0x3F4, height as u16);
    write_u16(this + 0x3F6, width as u16);
    write_f32(this + 0x3D0, half_height);
    write_f32(this + 0x3D4, negative_width);
    write_f32(this + 0x3D8, half_height);
    write_f32(this + 0x3DC, half_width);
    call3(0x8008_C3E0, (this + 328) as u32, this as u32, data as u32);
    let a = read_f32(this + 0x3D0);
    let b = read_f32(this + 0x3D4);
    let c = read_f32(this + 0x3D8);
    let d = read_f32(this + 0x3DC);
    write_f32(this + 0x164, a);
    write_f32(this + 0x168, b);
    write_f32(this + 0x16C, c);
    write_f32(this + 0x170, d);
    call1(0x8008_C330, (this + 328) as u32);
    let states = this + 916;
    call2(virtual_slot(this + 0x394, 0x18), states as u32, platform::rel(0x8082_F190u32));
    let scale = read_f32(data + 0x28);
    let negative_width_2 = -half_width;
    let margin = read_f32(data + 0x2C);
    let top = read_f32(0x8042_BB0C);
    let scaled_height = scale * half_height;
    let bottom = read_f32(0x8042_BB08);
    let top = margin + top;
    write_f32(this + 0x320, half_height);
    let bottom = margin + bottom;
    let scaled_width = scale * half_width;
    write_f32(this + 0x324, negative_width_2);
    write_f32(this + 0x318, scaled_height);
    write_f32(this + 0x31C, scaled_width);
    write_f32(this + 0x338, top);
    write_f32(this + 0x33C, top);
    write_f32(this + 0x340, bottom);
    write_f32(this + 0x344, bottom);
    write_f32(stack, top);
    write_f32(stack + 4, top);
    write_f32(stack + 8, bottom);
    write_f32(stack + 12, bottom);
    1
}

/// Builds the matrix of the attachment with the given id and writes it out.
///
/// # Original (untabled)
/// - Address: `0x807025C0` (`d_basesNP`), 396 bytes.
pub unsafe fn get_attachment_matrix_807025c0(this: usize, arg4: u32, arg5: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;

    let table = platform::rel(0x807C_C57Cusize);
    let owner = read_u32(this + 4) as usize;
    let end = table + 5;
    let mut part = owner + 1860;
    let mut entry = table;
    loop {
        if arg4 == u32::from(read_u8(entry)) {
            let matrix = (stack + 208) as u32;
            call2(0x801C_0500, read_u32(arg5), matrix);
            let y = read_f32(part + 0x2C);
            let x = read_f32(platform::rel(0x807C_C530usize));
            platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))((stack + 64) as u32, x, y, x);
            call3(0x801C_0540, matrix, (stack + 64) as u32, matrix);
            let angle = read_u16(part + 0x1A);
            write_u16(stack + 8, angle);
            call2(0x8016_ECB0, matrix, (stack + 8) as u32);
            let angle = read_u16(part + 0x34);
            write_u16(stack + 4, angle);
            call2(0x8016_EEF0, matrix, (stack + 4) as u32);
            let destination = read_u32(arg5);
            call2(0x801C_0500, matrix, destination);
            return;
        }
        entry += 1;
        part += 144;
        if entry >= end {
            break;
        }
    }
    if arg4 == 3 {
        if read_u8(owner + 0xE08) != 0 {
            let lean = read_u16(owner + 0xE04) as i16 as i32;
            let matrix = (stack + 160) as u32;
            let turn = read_u16(owner + 0x778) as i16 as i32;
            let roll = read_u16(owner + 0x104) as i16 as i32;
            let angle = ((-lean) as i16 as i32) - turn - roll;
            call2(0x801C_0500, read_u32(arg5), matrix);
            write_u16(stack, angle as u16);
            call2(0x8016_EEF0, matrix, stack as u32);
            let destination = read_u32(arg5);
            call2(0x801C_0500, matrix, destination);
        }
    } else if arg4 == 2 {
        let matrix = (stack + 112) as u32;
        call2(0x801C_0500, read_u32(arg5), matrix);
        let source = read_u32(this + 4) as usize;
        let x = read_f32(source + 0xA14);
        let y = read_f32(source + 0xA18);
        let z = read_f32(source + 0xA1C);
        platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32))((stack + 16) as u32, x, y, z);
        call3(0x801C_0540, matrix, (stack + 16) as u32, matrix);
        let destination = read_u32(arg5);
        call2(0x801C_0500, matrix, destination);
    }
}

/// Reads the rotation settings from the parameter word.
///
/// # Original (untabled)
/// - Address: `0x80706DA0` (`d_basesNP`), 164 bytes.
pub unsafe fn create_80706da0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;

    let zero = read_f32(platform::rel(0x807C_C708usize));
    let param = read_u32(this + 4);
    write_f32(this + 0xD0, zero);
    let random = (param >> 12) & 1;
    let range = param.rotate_left(15) & 0x7800;
    let speed = param.rotate_left(17) & 0x1E0;
    write_f32(this + 0xD4, zero);
    write_f32(this + 0xD8, zero);
    write_u8(this + 0x39C, param as u8);
    write_u16(this + 0x398, range as u16);
    write_u16(this + 0x396, speed as u16);
    write_u8(this + 0x39B, 0);
    write_u8(this + 0x39A, random as u8);
    if random != 0 {
        let signed = speed as u16 as i16 as i32;
        write_u32(stack + 4, signed as u32 ^ 0x8000_0000);
        write_u32(stack, 0x4330_0000);
        let magic = read_double(platform::rel(0x807C_C710usize));
        let converted = (read_double(stack) - magic) as f32;
        let factor = read_f32(platform::rel(0x807C_C70Cusize));
        let scaled = converted * factor;
        write_u32(stack + 8, 0xFFF8_0000);
        write_u32(stack + 12, crate::rel_fill::fctiwz(scaled));
        let result = read_u32(stack + 12);
        write_u16(this + 0x396, result as u16);
    }
    write_u16(this + 0x392, 0);
    write_u16(this + 0x394, 0);
    write_u16(this + 0x104, -16384i32 as u16);
    1
}

/// Swings or spins, pausing at the turning points.
///
/// # Original (untabled)
/// - Address: `0x80706E50` (`d_basesNP`), 312 bytes.
pub unsafe fn execute_80706e50(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let wait = read_u8(this + 0x39B);
    if wait != 0 {
        write_u8(this + 0x39B, wait - 1);
        return 1;
    }
    let phase = read_u16(this + 0x394);
    write_u16(this + 0x392, phase);
    write_u16(stack, phase);
    let sample = f32::from(read_u16(stack));
    let unit = read_f32(platform::rel(0x807C_C718usize));
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(unit * sample);
    let range = read_u16(this + 0x398) as i16 as i32;
    write_u32(stack + 12, range as u32 ^ 0x8000_0000);
    let centre = read_f32(platform::rel(0x807C_C71Cusize));
    write_u32(stack + 8, 0x4330_0000);
    let magic = read_double(platform::rel(0x807C_C710usize));
    let amplitude = (read_double(stack + 8) - magic) as f32;
    let spinning = read_u8(this + 0x39A);
    let phase = read_u16(this + 0x394) as i16 as i32;
    let speed = read_u16(this + 0x396) as i16 as i32;
    let offset = amplitude * sine;
    let next = phase.wrapping_add(speed);
    write_u16(this + 0x394, next as u16);
    write_u32(stack + 16, 0xFFF8_0000);
    write_u32(stack + 20, crate::rel_fill::fctiwz(centre + offset));
    let angle = read_u32(stack + 20);
    write_u16(this + 0x104, angle as u16);
    let quadrant = next as u32 & 0xC000;
    let before = read_u16(this + 0x392) as u32 & 0xC000;
    let (first, second) = if spinning != 0 { (0, 0x8000) } else { (0x4000, 0xC000) };
    if before != quadrant && (quadrant == first || quadrant == second) {
        let param = read_u32(this + 4);
        write_u8(this + 0x39B, (param.rotate_left(20) & 0xF0) as u8);
    }
    1
}

/// Loads the model and the animations of the variant picked by the parameter word.
///
/// # Original (untabled)
/// - Address: `0x807084E0` (`d_basesNP`), 844 bytes.
pub unsafe fn create_807084e0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;

    let heap = read_u32(0x8037_7C48);
    let param = read_u32(this + 4);
    let names = platform::rel(0x8080_4C58usize);
    let mut texture = 0u32;
    let mut animation = 0u32;
    let allocator = (this + 1316) as u32;
    call5(0x8006_90C0, allocator, -1i32 as u32, heap, 0, 32);
    let large = (param >> 4) & 0xF;
    let (file, inner) = if large == 0 { (12, 36) } else { (48, 76) };
    let archive = read_u32(0x8042_A038);
    let resource = call3(0x800D_F180, archive.wrapping_add(4), (names + inner) as u32, (names + file) as u32);
    write_u32(this + 0x540, resource);
    let variant = param & 0xF;
    let name_offset = match (large == 0, variant) {
        (true, 0) => Some(96usize),
        (true, 1) => Some(112),
        (true, 2) => Some(128),
        (true, 3) => Some(144),
        (false, 0) => Some(160),
        (false, 1) => Some(180),
        (false, 2) => Some(200),
        (false, 3) => Some(220),
        _ => None,
    };
    let resource_file = (this + 1344) as u32;
    if let Some(offset) = name_offset {
        texture = call2(0x8023_9E30, resource_file, (names + offset) as u32);
    }
    write_u32(stack + 8, texture);
    call6(0x8016_9D90, (this + 1348) as u32, (stack + 8) as u32, allocator, 32, 1, 0);
    call1(0x8006_4BF0, (this + 1348) as u32);
    if let Some(offset) = name_offset {
        animation = call2(0x8023_A0B0, resource_file, (names + offset) as u32);
    }
    write_u32(stack, animation);
    let chr = (this + 1412) as u32;
    write_u32(stack + 4, texture);
    call5(0x8016_50D0, chr, (stack + 4) as u32, stack as u32, allocator, 0);
    write_u32(stack + 12, animation);
    call4(0x8016_51F0, chr, (this + 1348) as u32, (stack + 12) as u32, 0);
    let blend = read_f32(platform::rel(0x807C_C780usize));
    platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))((this + 1348) as u32, chr, blend);
    let length = read_f32(this + 0x5AC);
    let frames = platform::guest_fn!(0x802D_CC4C, fn(f32) -> u32)(length);
    let time = read_u32(0x8042_A200);
    write_u32(stack + 16, 0x4330_0000);
    let start = time.wrapping_sub(time.checked_div(frames).unwrap_or(0).wrapping_mul(frames));
    let magic = read_double(platform::rel(0x807C_C788usize));
    write_u32(stack + 20, start);
    let time_in_anim = (read_double(stack + 16) - magic) as f32;
    platform::guest_fn!(0x8016_8FE0, fn(u32, f32))(chr, time_in_anim);
    call1(0x8006_90E0, allocator);
    call1(virtual_slot(this + 0x60, 0x20), this as u32);
    1
}

/// Loads the layout or models of the sign, depending on its kind.
///
/// # Original (untabled)
/// - Address: `0x80708C00` (`d_basesNP`), 1016 bytes.
pub unsafe fn create_80708c00(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;

    let names = platform::rel(0x8080_4FE0usize);
    let mut demo = 0u32;
    let save = read_u32(0x8042_A1C8) as usize;
    let param = read_u32(this + 4);
    let manager = read_u32(0x8042_9DF0);
    let world = read_u8(save + 0x120E);
    let name = call3(0x8008_13F0, manager, u32::from(world), 1);
    if read_u8(name as usize) != 0 && call2(0x802E_1AB4, name, (names + 12) as u32) == 0 {
        demo = 1;
    }
    let zero = read_f32(platform::rel(0x807C_C79Cusize));
    let low = param & 0xFF;
    write_u8(this + 0x2476, 0);
    write_f32(this + 0x2478, zero);
    write_u16(this + 0x247C, 0);
    if low != 0 {
        let high = (param >> 8) & 0xFF;
        if high == 2 {
            write_u8(this + 0x244C, 7);
        } else if high == 1 {
            write_u8(this + 0x244C, 6);
        }
    } else {
        write_u8(this + 0x244C, low as u8);
    }
    let kind = read_u8(this + 0x244C);
    let allocator = (this + 296) as u32;
    let (file, inner) = if demo == 0 { (28usize, 48usize) } else { (60, 92) };
    let resource = (this + 9268) as u32;
    let find = |offset: usize| call2(0x8023_9F20, resource, (names + offset) as u32);
    let load = platform::guest_fn!(0x8000_A0C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32));
    if kind < 6 {
        let heap = read_u32(0x8037_7C48);
        call5(0x8006_90C0, allocator, -1i32 as u32, heap, 0, 32);
        let archive = read_u32(0x8042_A038);
        call3(0x800D_F180, archive.wrapping_add(4), (names + inner) as u32, (names + file) as u32);
    } else if kind == 7 {
        let heap = read_u32(0x8037_7C48);
        call5(0x8006_90C0, allocator, -1i32 as u32, heap, 0, 32);
        let archive = read_u32(0x8042_A038);
        let found = call3(0x800D_F180, archive.wrapping_add(4), (names + inner) as u32, (names + file) as u32);
        write_u32(this + 0x2434, found);
        for (slot, offset) in [(48usize, 112usize), (52, 124), (56, 136), (60, 112), (64, 124)] {
            let value = find(offset);
            write_u32(stack + slot, value);
        }
        write_u32(stack, allocator);
        load(
            (this + 324) as u32,
            (stack + 64) as u32,
            (stack + 60) as u32,
            (stack + 56) as u32,
            (stack + 52) as u32,
            (stack + 48) as u32,
            -1i32 as u32,
            5,
            allocator,
        );
        for slot in [28usize, 32, 36, 40, 44] {
            let value = find(148);
            write_u32(stack + slot, value);
        }
        write_u32(stack, allocator);
        load(
            (this + 4796) as u32,
            (stack + 44) as u32,
            (stack + 40) as u32,
            (stack + 36) as u32,
            (stack + 32) as u32,
            (stack + 28) as u32,
            -1i32 as u32,
            5,
            allocator,
        );
        write_u8(this + 0x1EC, 2);
        write_u8(this + 0x1364, 1);
        call1(0x8006_90E0, allocator);
        let start = read_f32(platform::rel(0x807C_C7A0usize));
        write_f32(this + 0x2438, start);
        write_u16(this + 0x245C, 0);
        write_f32(this + 0x2460, start);
        call1(virtual_slot(this + 0x60, 0x20), this as u32);
    } else if kind == 6 {
        let heap = read_u32(0x8037_7C48);
        call5(0x8006_90C0, allocator, -1i32 as u32, heap, 0, 32);
        let archive = read_u32(0x8042_A038);
        let found = call3(0x800D_F180, archive.wrapping_add(4), (names + 184) as u32, (names + 164) as u32);
        write_u32(this + 0x2434, found);
        for (slot, offset) in [(8usize, 196usize), (12, 208), (16, 220), (20, 232), (24, 244)] {
            let value = find(offset);
            write_u32(stack + slot, value);
        }
        write_u32(stack, allocator);
        load(
            (this + 324) as u32,
            (stack + 24) as u32,
            (stack + 20) as u32,
            (stack + 16) as u32,
            (stack + 12) as u32,
            (stack + 8) as u32,
            -1i32 as u32,
            5,
            allocator,
        );
        write_u8(this + 0x1EC, 0);
        call1(0x8006_90E0, allocator);
        let zero = read_f32(platform::rel(0x807C_C79Cusize));
        let start = read_f32(platform::rel(0x807C_C7A0usize));
        write_f32(this + 0x2438, start);
        write_u16(this + 0x245C, 0);
        write_f32(this + 0x2460, start);
        write_f32(this + 0x2464, zero);
        write_f32(this + 0x2468, zero);
        write_f32(this + 0x246C, zero);
        write_f32(this + 0x2470, zero);
        write_u16(this + 0x2474, 0);
        call1(virtual_slot(this + 0x60, 0x20), this as u32);
    }
    1
}

/// Per-frame update: players bending the plants or the hanging objects.
///
/// # Original (untabled)
/// - Address: `0x80709000` (`d_basesNP`), 3132 bytes.
pub unsafe fn execute_80709000(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 158]);
    let stack = locals.as_mut_ptr() as usize;

    let course = read_u32(0x8042_9DD0) as usize;
    let data = platform::rel(0x807C_C798usize);
    let constant = |offset: usize| read_f32(data + offset);

    let find_player = |index: u32| call1(0x8005_F900, index) as usize;
    let random = platform::guest_fn!(0x800B_2F10, fn(f32) -> f32);
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let square_distance = platform::guest_fn!(0x801C_1650, fn(u32, u32) -> f64);
    let square_root = platform::guest_fn!(0x802B_E470, fn(f64) -> f64);
    let chase = platform::guest_fn!(0x8015_F140, fn(u32, f32, f32, f32, f32));
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));

    find_player(0);
    let zero = constant(0x4);
    let camera = read_u32(0x8042_9E00) as usize;
    let margin = constant(0x10);
    let left_edge = read_f32(camera + 0x38);
    let width = read_f32(camera + 0x40);
    let top_edge = read_f32(camera + 0x3C);
    let left = left_edge - margin;
    let height = read_f32(camera + 0x44);
    let right_edge = left_edge + width;
    let top = margin + top_edge;
    let bottom_edge = top_edge - height;
    write_f32(stack + 48, zero);
    let right = margin + right_edge;
    write_f32(stack + 52, zero);
    let bottom = bottom_edge - margin;
    write_f32(stack + 56, zero);
    if read_u8(course + 0x90118) == 0 && read_u8(0x8042_9CFA) & 1 != 0 {
        return 1;
    }
    if call1(0x800B_3B50, -1i32 as u32) != 0 {
        return 1;
    }

    for index in 0..4u32 {
        let player = find_player(index);
        if player == 0 {
            continue;
        }
        let x = read_f32(player + 0xAC);
        write_f32(stack + 48, x);
        let z = read_f32(stack + 68);
        let y = read_f32(player + 0xB0);
        write_f32(stack + 52, y);
        write_f32(stack + 56, z);
        let pushing = call2(0x8005_6CF0, player as u32, 43);
        let value = (this + 9316 + index as usize * 4) as u32;
        if pushing != 0 {
            let a = constant(0x14);
            let b = constant(0x18);
            let c = constant(0x1C);
            let d = constant(0x8);
            chase(value, a, b, c, d);
        } else {
            let a = constant(0x4);
            let b = constant(0x20);
            let c = constant(0x24);
            let d = constant(0x28);
            chase(value, a, b, c, d);
        }
    }

    let count = read_u16(this + 0x2474);
    write_u32(stack + 172, u32::from(count));
    let state = read_u8(this + 0x244C);
    write_u32(stack + 168, 0x4330_0000);
    let magic = read_double(data + 0x98);
    let converted = (read_double(stack + 168) - magic) as f32;
    let step = constant(0x2C);
    write_u32(stack + 176, 0xFFF8_0000);
    write_u32(stack + 180, crate::rel_fill::fctiwz(converted + step));
    let count = read_u32(stack + 180);
    write_u16(this + 0x2474, count as u16);

    if state == 7 {
        let pressed = call1(0x8006_A1D0, 1) & 0xFF;
        call1(0x8006_A200, 1);
        if pressed != 0 {
            if read_u8(this + 0x2476) != 0 {
                write_u8(this + 0x2476, 0);
            } else {
                write_u8(this + 0x2476, 1);
            }
        }
        let strength = (this + 9336) as u32;
        let a = if read_u8(this + 0x2476) == 0 { constant(0x8) } else { constant(0x38) };
        let b = constant(0x18);
        let c = constant(0x30);
        let d = constant(0x34);
        chase(strength, a, b, c, d);
        write_u16(this + 0x247C, 0);
        if call1(0x8006_A200, 1) != 0 {
            write_u16(this + 0x247C, 1);
        }

        write_double(stack + 232, f64::from(constant(0x24)));
        let level = read_double(data + 0x70);
        write_double(stack + 248, level);
        write_double(stack + 192, f64::from(constant(0x10)));
        write_double(stack + 200, f64::from(constant(0x50)));
        write_double(stack + 208, f64::from(constant(0x54)));
        write_double(stack + 216, f64::from(constant(0x58)));
        write_double(stack + 224, f64::from(constant(0x60)));
        write_double(stack + 240, f64::from(constant(0x38)));
        let rest = constant(0x7C);
        let f24 = constant(0x4);
        let f21 = constant(0x64);
        let f20 = constant(0x18);
        let f19 = constant(0x68);
        let f18 = constant(0x20);
        let f17 = constant(0x44);
        let f16 = constant(0x8);
        let f15 = constant(0x4C);
        let f25 = constant(0x3C);
        let f23 = constant(0x1C);
        let f22 = constant(0x48);
        write_double(stack + 256, f64::from(rest));

        for i in 0..100usize {
            let word = this + i * 4;
            let pair = this + i * 8;
            let vector = this + i * 12;
            let half = this + i * 2;
            let source = this + 3296 + i * 12;
            let entry = read_u32(0x8042_9DD0) as usize + 0x90000 + i * 12;
            if read_u8(entry - 0x6C8) == 0xFF {
                continue;
            }
            let phase = read_u32(word + 0x510);
            if phase == 0 {
                let f14 = f25 + random(constant(0x40));
                let f26 = f17 + random(constant(0x20));
                let f27 = f20 + random(constant(0x18));
                let tilt = f23 * f26;
                write_f32(word + 0x6A0, f27);
                write_f32(word + 0x830, f14);
                write_f32(word + 0x9C0, f24);
                write_f32(word + 0xB50, f24);
                write_f32(pair + 0x1F0, tilt);
                write_f32(pair + 0x1F4, tilt);
                let x = read_f32(entry - 0x6D0);
                let x = platform::guest_fn!(0x8010_1AA0, fn(f32) -> f32)(x);
                write_f32(entry - 0x6D0, x);
                let f2 = f22 * f26;
                let y = read_f32(entry - 0x6CC);
                write_f32(vector + 0xCE0, x);
                write_f32(vector + 0xCE4, y + f2);
                write_f32(vector + 0xCE8, f16);
                let next = read_u32(word + 0x510).wrapping_add(1);
                write_u32(word + 0x510, next);
                let angle = call1(0x800B_2EE0, 0x10000);
                write_u16(half + 0x1190, angle as u16);
                let f1 = f15 * f26;
                let base = read_double(stack + 192) as f32;
                write_f32(word + 0x1818, f27);
                let f0 = base * f26;
                write_f32(word + 0x19A8, f14);
                write_f32(word + 0x1B38, f24);
                write_f32(word + 0x1CC8, f16);
                write_f32(pair + 0x1368, f1);
                write_f32(pair + 0x136C, f0);
                let y = read_f32(entry - 0x6CC);
                let x = read_f32(entry - 0x6D0);
                write_f32(vector + 0x1E58, x);
                write_f32(vector + 0x1E5C, y);
                write_f32(vector + 0x1E60, f16);
            }
            if phase <= 1 {
                let x = read_f32(source);
                write_f32(stack + 60, x);
                let y = read_f32(source + 4);
                write_f32(stack + 64, y);
                let z = read_f32(source + 8);
                write_f32(stack + 68, z);
                write_u8(this + i + 0x1258, 1);
                write_u8(this + i + 0x23D0, 1);
                let x = read_f32(stack + 60);
                if x < left || x > right || {
                    let y = read_f32(stack + 64);
                    y > top || y < bottom
                } {
                    write_u8(this + i + 0x1258, 0);
                    write_u8(this + i + 0x23D0, 0);
                    continue;
                }

                let strength = read_f32(this + 0x2478);
                let matrix = (stack + 120) as u32;
                let speed = read_f32(word + 0x9C0);
                let f2 = strength * f16;
                let f0 = read_double(stack + 208) as f32;
                let size = read_f32(word + 0x6A0);
                let f0 = f0 * speed;
                let f1 = constant(0x4);
                let f5 = f2 * size;
                let angle = read_u16(half + 0x1190) as i16 as i32;
                let first = crate::rel_fill::fctiwz(f0);
                let f0 = read_double(stack + 200) as f32;
                write_u32(stack + 168, 0xFFF8_0000);
                write_u32(stack + 172, first);
                let f0 = f0 * f5;
                let f2 = constant(0x1C);
                let first = read_u32(stack + 172);
                write_u32(stack + 176, 0xFFF8_0000);
                write_u32(stack + 180, crate::rel_fill::fctiwz(f0));
                let second = read_u32(stack + 180);
                write_u16(half + 0x1190, (angle as u32).wrapping_add(second).wrapping_add(first) as u16);
                translate(matrix, f1, f2, f1);
                let strength = read_f32(this + 0x2478);
                let f0 = read_double(stack + 216) as f32;
                let size = read_f32(word + 0x6A0);
                let f0 = f0 * strength * size;
                write_u32(stack + 184, 0xFFF8_0000);
                write_u32(stack + 188, crate::rel_fill::fctiwz(f0));
                let bend = read_u32(stack + 188);
                write_u16(stack + 8, bend as u16);
                call2(0x8016_EEF0, matrix, (stack + 8) as u32);
                let f1 = constant(0x4);
                let f2 = constant(0x5C);
                translate((stack + 72) as u32, f1, f2, f1);
                call3(0x801C_0540, matrix, (stack + 72) as u32, matrix);
                call2(0x8016_F130, matrix, (stack + 36) as u32);

                let base_x = read_f32(entry - 0x6D0);
                let tip_x = read_f32(stack + 36);
                let tip_y = read_f32(stack + 40);
                let x = base_x + tip_x;
                let z = read_f32(stack + 68);
                let mut f14 = constant(0x4);
                write_f32(stack + 60, x);
                let base_y = read_f32(entry - 0x6CC);
                let y = base_y + tip_y;
                write_f32(stack + 64, y);
                write_f32(vector + 0xCE0, x);
                write_f32(vector + 0xCE4, y);
                write_f32(vector + 0xCE8, z);
                let swing = read_f32(word + 0x1B38);
                write_f32(stack + 16, swing);
                let f0 = read_double(stack + 224) as f32;
                let strength = read_f32(this + 0x2478);
                let size = read_f32(word + 0x6A0);
                let swing = f0 * strength * size;
                write_f32(stack + 16, swing);
                write_f32(word + 0x1B38, swing);

                for j in 0..4u32 {
                    let player = find_player(j);
                    if player == 0 {
                        continue;
                    }
                    let radius = this + 0x2464 + j as usize * 4;
                    let x = read_f32(player + 0xAC);
                    write_f32(stack + 48, x);
                    let object_y = read_f32(stack + 64);
                    let player_y = read_f32(player + 0xB0);
                    let object_z = read_f32(stack + 68);
                    write_f32(stack + 52, player_y);
                    write_f32(stack + 56, object_z);
                    if player_y < object_y {
                        continue;
                    }
                    let lifted = player_y + f21 * (player_y - object_y);
                    write_f32(stack + 52, lifted);
                    let distance = square_root(square_distance((stack + 48) as u32, (stack + 60) as u32));
                    if distance < f64::from(read_f32(radius)) {
                        let object_y = read_f32(stack + 64);
                        write_f32(stack + 52, object_y);
                        let distance = square_root(square_distance((stack + 48) as u32, (stack + 60) as u32));
                        let reach = read_f32(radius);
                        let timer = read_u16(this + 0x2474);
                        let ratio = (distance / f64::from(reach)) as f32;
                        write_u16(stack + 4, timer);
                        f14 = f20 * ratio;
                        f14 += f20;
                        let sample = f32::from(read_u16(stack + 4));
                        let wave = sine(f19 * sample);
                        let f3 = f18 * wave;
                        let player_x = read_f32(stack + 48);
                        let object_x = read_f32(stack + 60);
                        let f2 = f16 - f14;
                        let f3 = f17 + f3;
                        f14 = f2 * f3;
                        if player_x > object_x {
                            f14 = -f14;
                        }
                    }
                }

                let mut speed = read_f32(word + 0x9C0);
                write_f32(stack + 16, speed);
                if f24 != f14 {
                    if speed > f24 {
                        if f14 < f24 {
                            speed = -speed;
                            write_f32(stack + 16, speed);
                        }
                    } else if f14 > f24 {
                        speed = -speed;
                        write_f32(stack + 16, speed);
                    }
                    let f0 = read_double(stack + 232) as f32;
                    let f2 = constant(0x18);
                    let f1 = f0 * f14;
                    let f3 = constant(0x1C);
                    let f4 = constant(0x40);
                    chase((stack + 16) as u32, f1, f2, f3, f4);
                    if f24 == read_f32(word + 0xB50) {
                        let speed = read_f32(stack + 16);
                        if speed > f16 || f64::from(speed) < read_double(stack + 240) {
                            let x = read_f32(stack + 60);
                            let z = read_f32(stack + 68);
                            let x = x + f15;
                            let speed = read_f32(stack + 16);
                            let limit = read_double(stack + 248);
                            let y = read_f32(stack + 64);
                            write_f32(stack + 28, y);
                            write_f32(stack + 32, z);
                            write_f32(stack + 24, x);
                            let effects = read_u32(0x8042_9D40);
                            let direction = if f64::from(speed) >= limit { 0 } else { 1 };
                            call5(0x8006_6630, effects, (stack + 24) as u32, direction, 1, 0);
                            write_f32(word + 0xB50, f16);
                        }
                    }
                } else {
                    let f2 = constant(0x78);
                    let f4 = constant(0x34);
                    chase((stack + 16) as u32, f24, f2, f2, f4);
                }
                let speed = read_f32(stack + 16);
                write_f32(word + 0x9C0, speed);
            }
            if read_u16(this + 0x247C) != 0 {
                let f0 = read_double(stack + 256) as f32;
                write_f32(pair + 0x1F0, f0);
            } else {
                let current = read_f32(pair + 0x1F0);
                let f2 = constant(0x40);
                write_f32(stack + 12, current);
                let f3 = constant(0x8);
                let target = read_f32(pair + 0x1F4);
                chase((stack + 12) as u32, target, f2, f3, f2);
                let current = read_f32(stack + 12);
                write_f32(pair + 0x1F0, current);
            }
        }

        let f1 = constant(0x4);
        let timer = read_u16(this + 0x245C);
        let z = read_f32(this + 0xB4);
        write_u16(this + 0x245C, timer.wrapping_add(200));
        translate((this + 124) as u32, f1, f1, z);
        call2(0x8016_A170, (this + 324) as u32, (this + 124) as u32);
        let z = read_f32(this + 0xB4);
        let back = constant(0x80);
        let f1 = constant(0x4);
        translate((this + 124) as u32, f1, f1, z - back);
        call2(0x8016_A170, (this + 4796) as u32, (this + 124) as u32);
    } else if state == 6 {
        let f15 = constant(0x8);
        write_f32(this + 0x2460, f15);
        let f19 = constant(0x18);
        let f20 = constant(0x68);
        let f21 = constant(0x20);
        let f22 = constant(0x44);
        let f27 = constant(0x94);
        let f16 = constant(0x4);
        let f17 = constant(0x84);
        let f18 = constant(0x10);
        let f23 = constant(0x8C);
        let f24 = constant(0x90);
        let f25 = constant(0x64);
        let f26 = constant(0x1C);

        for i in 0..100usize {
            let word = this + i * 4;
            let pair = this + i * 8;
            let vector = this + i * 12;
            let half = this + i * 2;
            let source = this + 3296 + i * 12;
            let entry = read_u32(0x8042_9DD0) as usize + 0x90000 + i * 12;
            if read_u8(entry - 0xB78) == 0xFF {
                continue;
            }
            let phase = read_u32(word + 0x510);
            if phase > 1 {
                continue;
            }
            if phase == 0 {
                let f1 = random(constant(0x18));
                write_f32(word + 0x6A0, f15);
                write_f32(word + 0x830, f19 + f1);
                write_f32(word + 0x9C0, f16);
                write_f32(word + 0xB50, f15);
                write_f32(pair + 0x1F0, f17);
                write_f32(pair + 0x1F4, f18);
                let y = read_f32(entry - 0xB7C);
                let x = read_f32(entry - 0xB80);
                write_f32(vector + 0xCE0, x);
                write_f32(vector + 0xCE4, y);
                write_f32(vector + 0xCE8, f15);
                let next = read_u32(word + 0x510).wrapping_add(1);
                write_u32(word + 0x510, next);
                let angle = call1(0x800B_2EE0, 0x10000);
                write_u16(half + 0x1190, angle as u16);
                write_f32(this + 0x2460, f15);
            }
            let x = read_f32(source);
            write_f32(stack + 60, x);
            let y = read_f32(source + 4);
            write_f32(stack + 64, y);
            let z = read_f32(source + 8);
            write_f32(stack + 68, z);
            write_u8(this + i + 0x1258, 1);
            let x = read_f32(stack + 60);
            if x < left || x > right || {
                let y = read_f32(stack + 64);
                y > top || y < bottom
            } {
                write_u8(this + i + 0x1258, 0);
                continue;
            }
            write_f32(this + 0x2460, f15);
            let mut f14 = constant(0x4);
            for j in 0..4u32 {
                let player = find_player(j);
                if player == 0 {
                    continue;
                }
                let radius = this + 0x2464 + j as usize * 4;
                let x = read_f32(player + 0xAC);
                write_f32(stack + 48, x);
                let object_y = read_f32(stack + 64);
                let player_y = read_f32(player + 0xB0);
                let object_z = read_f32(stack + 68);
                write_f32(stack + 52, player_y);
                write_f32(stack + 56, object_z);
                if player_y < object_y {
                    continue;
                }
                let distance = square_root(square_distance((stack + 48) as u32, (stack + 60) as u32));
                if distance < f64::from(read_f32(radius)) {
                    let distance = square_root(square_distance((stack + 48) as u32, (stack + 60) as u32));
                    let reach = read_f32(radius);
                    let nearest = read_f32(this + 0x2460);
                    let ratio = (distance / f64::from(reach)) as f32;
                    f14 = f19 * ratio;
                    f14 += f19;
                    if f14 < nearest {
                        write_f32(this + 0x2460, f14);
                        let c = constant(0x88);
                        let d = constant(0x28);
                        chase((this + 9312) as u32, f14, f19, c, d);
                    }
                    let timer = read_u16(this + 0x2474);
                    write_u16(stack + 2, timer);
                    let sample = f32::from(read_u16(stack + 2));
                    let wave = sine(f20 * sample);
                    let f3 = f21 * wave;
                    let player_x = read_f32(stack + 48);
                    let object_x = read_f32(stack + 60);
                    let f2 = f15 - f14;
                    let f3 = f22 + f3;
                    f14 = f2 * f3;
                    if player_x > object_x {
                        f14 = -f14;
                    }
                }
            }
            let nearest = read_f32(this + 0x2460);
            write_f32(word + 0xB50, nearest);
            let angle = read_u16(half + 0x1190) as i16 as i32;
            write_u16(stack, angle as u16);
            let sample = f32::from(read_u16(stack));
            let wave = sine(f20 * sample);
            let rate = read_f32(word + 0x830);
            let pull = f24 * f14;
            let size = read_f32(word + 0x6A0);
            let f2 = f23 * rate;
            let f4 = constant(0x8);
            let f1 = wave * size;
            let f4 = f4 + f25;
            let f1 = f1 + pull;
            write_u32(stack + 184, 0xFFF8_0000);
            write_u32(stack + 188, crate::rel_fill::fctiwz(f2));
            let turn = read_u32(stack + 188);
            write_u16(half + 0x1190, (angle as u32).wrapping_add(turn) as u16);
            let speed = read_f32(word + 0x9C0);
            write_f32(stack + 20, speed);
            if f16 != f14 {
                if speed.abs() < f26 + f1.abs() {
                    let f0 = f1 * f4;
                    let f2 = constant(0x88);
                    let d = constant(0x18);
                    chase((stack + 20) as u32, f27 * f0, f2, f25, d);
                }
            } else {
                let f2 = constant(0x88);
                let f3 = constant(0x8);
                let d = constant(0x28);
                chase((stack + 20) as u32, f1, f2, f3, d);
                let f2 = constant(0x40);
                let f1 = constant(0x8);
                let d = constant(0x28);
                chase((this + 9312) as u32, f1, f2, f2, d);
            }
            let speed = read_f32(stack + 20);
            write_f32(word + 0x9C0, speed);
        }

        let f1 = constant(0x4);
        let timer = read_u16(this + 0x245C);
        let z = read_f32(this + 0xB4);
        write_u16(this + 0x245C, timer.wrapping_add(200));
        translate((this + 124) as u32, f1, f1, z);
        call2(0x8016_A170, (this + 324) as u32, (this + 124) as u32);
    }
    1
}

/// State machine of the launcher: appear, wait, open, then turn toward its side.
///
/// # Original (untabled)
/// - Address: `0x8070E400` (`d_basesNP`), 788 bytes.
pub unsafe fn execute_8070e400(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_C900usize);
    call1(virtual_slot(this + 0x544, 0x1C), (this + 1348) as u32);
    call1(virtual_slot(this + 0x5C0, 0x14), (this + 1472) as u32);
    let state = read_i32(this + 0x360);
    let model = (this + 1348) as u32;
    if state == 1 {
        let scale = read_f32(this + 0xDC);
        write_f32(stack + 8, scale);
        let target = read_f32(data + 0xA8);
        let rate = read_f32(data + 24 + 0x70);
        let done = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32)((stack + 8) as u32, target, rate);
        let scale = read_f32(stack + 8);
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        if done != 0 {
            let state = read_u32(this + 0x360);
            write_u16(this + 0x794, 30);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
    } else if state == 2 {
        if read_u16(this + 0x794) != 0 {
            return;
        }
        let name = platform::rel(0x8080_5708u32);
        let anim = call2(0x8023_A0B0, (this + 1344) as u32, name);
        write_u32(stack + 4, anim);
        call4(0x8016_51F0, (this + 1412) as u32, model, (stack + 4) as u32, 0);
        let blend = read_f32(data);
        platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(model, (this + 1412) as u32, blend);
        let frame = read_f32(data + 0xA8);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 1412) as u32, frame);
        let srt = call2(0x8023_A200, (this + 1344) as u32, name);
        write_u32(this + 0x5BC, srt);
        write_u32(stack, srt);
        call5(0x8016_6BD0, (this + 1472) as u32, model, stack as u32, 0, 0);
        call2(virtual_slot(this + 0x544, 0x18), model, (this + 1472) as u32);
        let rate = read_f32(data + 0xA8);
        platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32))((this + 1472) as u32, 0, rate);
        call1(0x800A_16A0, this as u32);
        call2(virtual_slot(this + 0x69C, 0x18), (this + 1692) as u32, 0x8035_8CD8);
        let sound = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 16) as u32, (this + 172) as u32);
        call4(0x8019_7F00, sound, 1392, (stack + 16) as u32, 0);
        let side = read_u8(this + 0x348) as usize;
        let lift = read_f32(data + 24 + 0x50);
        let speed_x = read_f32(data + 0x144);
        let angle = read_u16(data + 8 + side * 2);
        let speed_y = read_f32(data + 0x148);
        write_u32(this + 0x620, 0);
        let object = read_u32(this + 0xB10);
        write_u16(this + 0x102, angle);
        write_f32(this + 0x114, -lift);
        write_f32(this + 0xEC, speed_x);
        write_f32(this + 0xF8, speed_y);
        // r4 still holds the zero stored at +0x620.
        call2(virtual_slot(object as usize, 0x8), object, 0);
        let state = read_u32(this + 0x360);
        write_u32(this + 0x360, state.wrapping_add(1));
    } else if state == 3 {
        let step = read_u32(this + 0x628);
        let offset = (step << 1) as i32 as isize;
        let target = read_u16((data + 16).wrapping_add_signed(offset)) as i16 as i32;
        call3(0x8015_F4F0, (this + 260) as u32, target as u32, 512);
        let side = read_u8(this + 0x348);
        let facing = read_u8(this + 0x459);
        if side == facing {
            let index = usize::from(facing) * 2;
            let x = read_u16(this + 0x100);
            let spin = read_u16(0x8042_C2DC);
            let turn = read_u16(data + 320 + index);
            let y = read_u16(this + 0x102);
            write_u16(this + 0x100, x.wrapping_add(spin));
            write_u16(this + 0x102, y.wrapping_sub(turn));
        } else {
            let index = usize::from(facing) * 2;
            let spin = read_u16(0x8042_C2DC);
            let x = read_u16(this + 0x100);
            let turn = read_u16(data + 320 + index);
            let y = read_u16(this + 0x102);
            write_u16(this + 0x100, x.wrapping_sub(spin));
            write_u16(this + 0x102, y.wrapping_add(turn));
        }
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let size = read_f32(data + 0xA8);
        platform::guest_fn!(0x8009_7170, fn(u32, u32, f32))(this as u32, (this + 172) as u32, size);
        let checker = call1(virtual_slot(this + 0x69C, 0x28), (this + 1692) as u32);
        let matched = call2(virtual_slot(checker as usize, 0x14), checker, 0x8035_8D18);
        if matched != 0 {
            call2(0x8006_4F50, this as u32, 0);
        }
    }
}

/// Sets up the particle's velocity, hitbox and three sensors from the parameter word.
///
/// # Original (untabled)
/// - Address: `0x80712250` (`d_basesNP`), 712 bytes.
pub unsafe fn create_80712250(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;

    let param = read_u32(this + 4);
    let data = platform::rel(0x807C_CAD0usize);
    let size = param & 0xF;
    write_u32(stack + 16, 0x4330_0000);
    let zero = read_f32(data + 0x68);
    write_u32(stack + 20, size);
    let centred = (param >> 4) & 1;
    let index = ((param >> 2) & 4) as usize;
    let magic = read_double(data + 0x98);
    let size_f = (read_double(stack + 16) - magic) as f32;
    write_f32(this + 0xDC, zero);
    let factor = read_f32(data + 96 + index);
    write_f32(this + 0xE0, zero);
    write_f32(this + 0xE4, zero);
    write_u8(this + 0x64C, centred as u8);
    if param & 0x1000 != 0 {
        let depth = read_f32(data + 0x6C);
        write_f32(this + 0xB4, depth);
    }
    let offset_x;
    let reach;
    if centred != 0 {
        let x = read_f32(this + 0xAC);
        let half = read_f32(data + 0x74);
        let y = read_f32(this + 0xB0);
        let x = x + half;
        offset_x = read_f32(data + 0x70);
        let y = y + half;
        reach = read_f32(data + 0x78);
        write_f32(this + 0xAC, x);
        write_f32(this + 0xB0, y);
    } else {
        reach = read_f32(data + 0x7C);
        if size & 1 != 0 {
            offset_x = read_f32(data + 0x80);
        } else {
            let x = read_f32(this + 0xAC);
            let half = read_f32(data + 0x74);
            offset_x = read_f32(data + 0x70);
            write_f32(this + 0xAC, x + half);
        }
    }
    let scaled = size_f * factor;
    let flip = (param >> 8) & 1;
    let unit = read_f32(data + 0x78);
    write_u32(stack + 20, flip);
    let length = unit * scaled;
    write_u32(stack + 16, 0x4330_0000);
    let c0 = read_f32(data + 0x84);
    let c1 = read_f32(data + 0x88);
    write_f32(this + 0x320, offset_x);
    let magic = read_double(data + 0x98);
    let flip_f = (read_double(stack + 16) - magic) as f32;
    let c2 = read_f32(data + 0x68);
    write_f32(this + 0x324, reach);
    write_f32(this + 0x318, c0);
    write_f32(this + 0x31C, c1);
    // r4 still holds the "centred" bit.
    platform::guest_fn!(platform::rel(0x8071_1F60usize), fn(u32, u32, f32, f32, f32))(
        this as u32,
        centred,
        length,
        flip_f,
        c2,
    );

    let allocate = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32));
    write_u32(stack, 128);
    allocate((this + 1572) as u32, 64, 32, 2, 2048, 0, 0, 8, 128);
    write_u32(stack, 128);
    allocate((this + 1592) as u32, 64, 32, 2, 2048, 0, 0, 8, 128);

    let unit = read_f32(data + 0x78);
    let base = read_f32(data + 0x8C);
    let f1 = unit * size_f;
    write_u16(stack + 8, 8192);
    let f0 = base + f1;
    let f0 = f0 - unit;
    let extent = factor * f0;
    let sample = f32::from(read_u16(stack + 8));
    let angle_unit = read_f32(data + 0x90);
    let cosine = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(angle_unit * sample);

    let unit = read_f32(data + 0x78);
    let sensors = this + 1284;
    let bias = read_f32(data + 0x80);
    let half_length = unit * factor;
    let negative_extent = -extent;
    let sum = bias + half_length;
    let slant = (f64::from(sum) / f64::from(cosine)) as f32;
    let f1 = read_f32(data + 0x94);
    let sensor = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32));
    sensor(sensors as u32, this as u32, 0, 1, 0, f1, f1, half_length, extent, negative_extent);
    let f3 = read_f32(data + 0x94);
    write_u8(sensors + 0x47, 10);
    write_u32(sensors + 0x3C, 0x0008_0D80);
    sensor((sensors + 96) as u32, this as u32, -8192i32 as u32, 1, 0, extent, half_length, f3, slant, f3);
    let f3 = read_f32(data + 0x94);
    write_u8(sensors + 0xA7, 10);
    write_u32(sensors + 0x9C, 0x0008_0900);
    sensor((sensors + 192) as u32, this as u32, 8192, 1, 0, -extent, half_length, f3, f3, -slant);
    write_u8(sensors + 0x107, 10);
    write_u32(sensors + 0xFC, 0x0008_0480);
    call1(platform::rel(0x8071_2030usize), this as u32);
    1
}

/// Places the object from its table entry and sets up its hit cylinder.
///
/// # Original (untabled)
/// - Address: `0x807128B0` (`d_basesNP`), 724 bytes.
pub unsafe fn create_807128b0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_CB70usize);
    let table = platform::rel(0x807C_CBA4usize);
    let param = read_u32(this + 4);
    write_u32(stack + 8, 0x4330_0000);
    let entry = table + (param.rotate_left(4) & 0xF0) as usize;
    write_u32(stack + 16, 0x4330_0000);
    write_u32(this + 0x6CC, param & 0xF);
    write_u32(this + 0x6D0, entry as u32);
    call1(platform::rel(0x8071_2B90usize), this as u32);
    let scale = read_f32(data);
    write_f32(this + 0xDC, scale);
    let entry = read_u32(this + 0x6D0) as usize;
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let rx = read_u16(0x8042_A3F0);
    write_u16(this + 0x100, rx);
    let ry = read_u16(0x8042_A3F2);
    write_u16(this + 0x102, ry);
    let rz = read_u16(0x8042_A3F4);
    write_u16(this + 0x104, rz);
    let phase = read_u16(entry + 0xC);
    write_u16(this + 0x6D4, phase);
    write_u16(this + 0x6D6, phase);
    write_u16(stack + 2, phase);
    let sample = f32::from(read_u16(stack + 2));
    let unit = read_f32(data + 4);
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let wave = sine(unit * sample);

    let amplitude = read_f32(table + 0x58);
    let base = read_f32(table + 0x50);
    let drop = read_f32(table + 0x54);
    let f1 = amplitude * wave;
    let factor = read_f32(data + 8);
    let f3 = base - drop;
    let phase = read_u16(this + 0x6D6);
    let f1 = f3 - f1;
    let f0 = factor * f1;
    write_f32(this + 0x6D8, f0);
    let f31 = f0 + drop;
    write_u16(stack, phase);
    let f30 = f0 + amplitude;
    let sample = f32::from(read_u16(stack));
    let unit = read_f32(data + 4);
    let wave = sine(unit * sample);

    let origin = platform::rel(0x8082_F8C0usize);
    let entry = read_u32(this + 0x6D0) as usize;
    let ox = read_f32(origin);
    let oy = read_f32(origin + 4);
    let f4 = f30 * wave;
    let oz = read_f32(origin + 8);
    let f5 = oy + f31;
    let ex = read_f32(entry + 8);
    let c = read_f32(data + 0x10);
    let x = ox + ex;
    write_f32(this + 0xB4, oz);
    let y = f5 + f4;
    write_f32(this + 0xAC, x);
    let magic = read_double(data + 0x18);
    write_f32(this + 0xB0, y);
    let f5 = read_f32(data + 8);
    let second = read_i32(entry + 4);
    let first = read_i32(entry);
    let f4 = read_f32(data + 0xC);
    write_u32(stack + 12, second.wrapping_neg() as u32 ^ 0x8000_0000);
    let layer = read_u8(this + 0x38F);
    write_u32(stack + 20, first as u32 ^ 0x8000_0000);
    let negative_second = (read_double(stack + 8) - magic) as f32;
    let first_f = (read_double(stack + 16) - magic) as f32;
    let width = (f5 * negative_second) * f4;
    let height = (f5 * first_f) * f4;
    write_f32(this + 0xD8, c);
    write_f32(this + 0xD4, width);
    write_f32(this + 0xD0, height);
    let second = read_i32(entry + 4);
    let first = read_i32(entry);
    write_u32(stack + 12, first as u32 ^ 0x8000_0000);
    write_u32(stack + 20, second.wrapping_neg() as u32 ^ 0x8000_0000);
    // Stored the other way round from the pair above.
    let first_f = (read_double(stack + 8) - magic) as f32;
    let negative_second = (read_double(stack + 16) - magic) as f32;
    let size_x = f4 * first_f;
    let size_y = f4 * negative_second;
    let cylinder = (this + 1512) as u32;
    platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32))(
        cylinder,
        this as u32,
        0,
        0,
        0,
        3,
        u32::from(layer),
        0,
        c,
        c,
        size_x,
        size_y,
        f5,
    );
    call1(0x8007_F900, cylinder);

    let entry = read_u32(this + 0x6D0) as usize;
    let magic = read_double(data + 0x18);
    let first = read_i32(entry);
    let second = read_i32(entry + 4);
    write_u32(stack + 20, first as u32 ^ 0x8000_0000);
    let f4 = read_f32(data + 0xC);
    write_u32(stack + 12, second as u32 ^ 0x8000_0000);
    let a0 = (read_double(stack + 16) - magic) as f32;
    let a1 = (read_double(stack + 8) - magic) as f32;
    let negative = second.wrapping_neg();
    write_u32(stack + 20, first as u32 ^ 0x8000_0000);
    write_u32(stack + 12, negative as u32 ^ 0x8000_0000);
    let f6 = f4 * a0;
    let again = (read_double(stack + 16) - magic) as f32;
    let f7 = f4 * a1;
    let f2 = (read_double(stack + 8) - magic) as f32;
    let f3 = read_f32(data + 8);
    let c = read_f32(data + 0x10);
    write_f32(this + 0x318, f6);
    let f2 = f3 * f2;
    let f1 = f3 * again;
    write_f32(this + 0x31C, f7);
    let f2 = f4 * f2;
    write_u8(this + 0x6E0, 0);
    let f1 = f4 * f1;
    write_f32(this + 0x324, f2);
    write_f32(this + 0x320, f1);
    write_f32(this + 0x6DC, c);
    call2(virtual_slot(this + 0x60, 0xD4), this as u32, platform::rel(0x8082_F8DCu32));
    1
}

/// The swaying height for the current phase advanced by `arg4` degrees.
///
/// # Original (untabled)
/// - Address: `0x807131C0` (`d_basesNP`), 144 bytes.
pub unsafe fn sway_height_807131c0(this: usize, arg4: i16) -> f32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;

    let advance = i32::from(arg4) * 182;
    let phase = read_u16(this + 0x6D6) as i16 as i32;
    let table = platform::rel(0x807C_CBA4usize);
    let drop = read_f32(table + 0x54);
    write_u16(stack, phase.wrapping_add(advance) as u16);
    let amplitude = read_f32(table + 0x58);
    let sample = f32::from(read_u16(stack));
    let unit = read_f32(platform::rel(0x807C_CB74usize));
    let wave = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(unit * sample);
    let swing = amplitude * wave;
    let origin_y = read_f32(platform::rel(0x8082_F8C0usize) + 4);
    (origin_y + drop) + swing
}

/// Restarts the sway from the table entry's phase.
///
/// # Original (untabled)
/// - Address: `0x80713410` (`d_basesNP`), 152 bytes.
pub unsafe fn reset_sway_80713410(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;

    let data = platform::rel(0x807C_CB70usize);
    let frame = read_f32(data + 0x10);
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 1412) as u32, frame);
    let entry = read_u32(this + 0x6D0) as usize;
    let phase = read_u16(entry + 0xC);
    write_u16(this + 0x6D4, phase);
    write_u16(this + 0x6D6, phase);
    write_u16(stack, phase);
    let sample = f32::from(read_u16(stack));
    let unit = read_f32(data + 4);
    let wave = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(unit * sample);
    let factor = read_f32(data + 8);
    let table = platform::rel(0x807C_CBA4usize);
    let amplitude = read_f32(table + 0x58);
    let base = read_f32(table + 0x50);
    let drop = read_f32(table + 0x54);
    let swing = amplitude * wave;
    write_f32(this + 0x6D8, factor * ((base - drop) - swing));
}
