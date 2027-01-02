//! `d_basesNP` functions with loops, shared tails and other odd shapes, written by hand (batch 05).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, read_f32, read_u16, read_u32, read_u8, write_f32,
    write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

/// `fadds`.
fn add(a: f32, b: f32) -> f32 {
    platform::fadds(f64::from(a), f64::from(b))
}

/// `fsubs`.
fn sub(a: f32, b: f32) -> f32 {
    platform::fsubs(f64::from(a), f64::from(b))
}

/// `fmuls`.
fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

/// The original's integer-to-float idiom: the double `0x43300000_<low>` minus `bias`.
fn int_to_float(low: u32, bias: f64) -> f32 {
    platform::fsubs(f64::from_bits(0x4330_0000_0000_0000 | u64::from(low)), bias)
}

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Sine of an angle index (`0x80237BD0`).
unsafe fn sin_idx(index: f32) -> f32 {
    platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(index)
}

/// Cosine of an angle index (`0x80237C40`).
unsafe fn cos_idx(index: f32) -> f32 {
    platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(index)
}

/// A random float below `range` (`0x800B2F10`).
unsafe fn random_float(range: f32) -> f32 {
    platform::guest_fn!(0x800B_2F10, fn(f32) -> f32)(range)
}

/// Turns the angle towards its target and places the object on the swing.
///
/// # Original (untabled)
/// - Address: `0x807134B0` (`d_basesNP`), 472 bytes.
pub unsafe fn swing_turn_807134b0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_CB70usize);
    let mut passed = false;
    let target = read_u16(this + 0x6D4) as i16;
    let angle = i32::from(read_u16(this + 0x6D6) as i16).wrapping_add(182) as u32;
    let start_high = (i32::from(target).wrapping_add(16384) as u32 & 0xFFFF) > 0x7FFF;
    write_u16(this + 0x6D6, angle as u16);
    let remaining;
    if !start_high {
        let step = platform::guest_fn!(platform::rel(0x8071_37A0usize), fn(u32, u32, u32) -> f32);
        remaining = step(
            (this + 0x6D6) as u32,
            (this + 0x6D4) as u32,
            platform::rel(0x8080_6D3Au32),
        );
        let now = read_u16(this + 0x6D6);
        if (u32::from(now).wrapping_add(16384) & 0xFFFF) > 0x7FFF {
            passed = true;
        }
    } else {
        write_u16(stack + 4, angle as u16);
        write_u16(stack + 2, target as u16);
        let step = platform::guest_fn!(platform::rel(0x8071_3690usize), fn(u32, u32, u32) -> f32);
        remaining = step(
            (stack + 4) as u32,
            (stack + 2) as u32,
            platform::rel(0x8080_6D3Cu32),
        );
        let now = read_u16(this + 0x6D6);
        if (u32::from(now).wrapping_add(16384) & 0xFFFF) <= 0x7FFF {
            passed = true;
        }
    }
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 0x584) as u32, remaining);
    let method = method_at(this + 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    let method = method_at(this + 0x5BC, 0x14);
    call1(method, (this + 0x5BC) as u32);
    let left = sub(read_f32(constants), remaining);
    write_f32(this + 0x6DC, left);
    let manager = read_u32(0x8042_A008);
    if read_u8(manager as usize + 0x38) != 0 && left <= read_f32(constants + 8) {
        call1(0x800D_8A80, manager);
    }
    let speed = read_f32(this + 0x6D8);
    let table = platform::rel(0x807C_CBA4usize);
    let phase = read_u16(this + 0x6D6);
    let magnitude = speed.abs();
    let base = read_f32(table + 0x54);
    write_u16(stack, phase);
    let offset = add(speed, base);
    let length = read_f32(table + 0x58);
    let amplitude = sub(length, magnitude);
    let scale = read_f32(constants + 4);
    let sine = sin_idx(mul(scale, f32::from(phase)));
    let swing = mul(amplitude, sine);
    let origin = read_f32(platform::rel(0x8082_F8C0usize) + 4);
    write_f32(this + 0xB0, add(add(origin, offset), swing));
    if passed {
        let method = method_at(this + 0x60, 0xD4);
        call2(method, this as u32, platform::rel(0x8082_F95Cu32));
    }
}

/// Keeps swinging at constant speed and switches state at the quarter turns.
///
/// # Original (untabled)
/// - Address: `0x80713910` (`d_basesNP`), 336 bytes.
pub unsafe fn swing_spin_80713910(this: usize) {
    let shared = platform::rel(0x8082_F8C0usize);
    let method = method_at(this + 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    let speed = read_f32(this + 0x6D8);
    let table = platform::rel(0x807C_CBA4usize);
    let old = read_u16(this + 0x6D6) as i16;
    let magnitude = speed.abs();
    let base = read_f32(table + 0x54);
    let phase = i32::from(old).wrapping_add(182) as u16;
    write_u16(this + 0x6D6, phase);
    let length = read_f32(table + 0x58);
    let offset = add(speed, base);
    let amplitude = sub(length, magnitude);
    let scale = read_f32(platform::rel(0x807C_CB74usize));
    let sine = sin_idx(mul(scale, f32::from(phase)));
    let swing = mul(amplitude, sine);
    let origin = read_f32(shared + 4);
    let center = add(origin, offset);
    // fadds f0,f1,f0 keeps f1's NaN sign even when fabs made the swing NaN positive.
    let y = if center.is_nan() {
        center
    } else {
        add(center, swing)
    };
    write_f32(this + 0xB0, y);
    if read_u32(shared + 0xC) != 3 {
        return;
    }
    if old < 16384 && (read_u16(this + 0x6D6) as i16) >= 16384 {
        write_u16(this + 0x6D4, 16384);
        let method = method_at(this + 0x60, 0xD4);
        call2(method, this as u32, (shared + 220) as u32);
        return;
    }
    if old < -16384 && (read_u16(this + 0x6D6) as i16) >= -16384 {
        write_u16(this + 0x6D4, -16384i16 as u16);
        let method = method_at(this + 0x60, 0xD4);
        call2(method, this as u32, (shared + 220) as u32);
    }
}

/// Snaps the angle to its target and picks the swing speed from it.
///
/// # Original (untabled)
/// - Address: `0x80713A70` (`d_basesNP`), 144 bytes.
pub unsafe fn swing_snap_80713a70(this: usize) {
    let constants = platform::rel(0x807C_CB70usize);
    let frame = read_f32(constants);
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 0x584) as u32, frame);
    let phase = read_u16(this + 0x6D4);
    write_u16(this + 0x6D6, phase);
    let scale = read_f32(constants + 4);
    let sine = sin_idx(mul(scale, f32::from(phase)));
    let table = platform::rel(0x807C_CBA4usize);
    let factor = read_f32(constants + 8);
    let range = read_f32(table + 0x58);
    let high = read_f32(table + 0x50);
    let low = read_f32(table + 0x54);
    let value = add(sub(high, low), mul(range, sine));
    write_f32(this + 0x6D8, mul(factor, value));
}

/// The cosine of the fixed angle times the object's size.
///
/// # Original (untabled)
/// - Address: `0x80714660` (`d_basesNP`), 136 bytes.
pub unsafe fn cosine_size_80714660(this: usize) -> f32 {
    let constants = platform::rel(0x807C_CC10usize);
    let degrees = read_f32(0x8042_DCDC);
    let angle = fctiwz(mul(read_f32(constants + 0xC), degrees)) as u16;
    let scale = read_f32(platform::rel(0x807C_CC44usize));
    let cosine = cos_idx(mul(scale, f32::from(angle)));
    let size = platform::guest_fn!(platform::rel(0x8071_4640usize), fn(u32) -> f32)(this as u32);
    mul(size, cosine)
}

/// Sets up the sizes, collision and line segments, then enters the first state.
///
/// # Original (untabled)
/// - Address: `0x80714830` (`d_basesNP`), 560 bytes.
pub unsafe fn create_80714830(this: usize) -> u32 {
    let constants = platform::rel(0x807C_CC08usize);
    call1(platform::rel(0x8071_46F0usize), this as u32);
    let group = constants + 8;
    let scale = read_f32(group + 4);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let size = platform::guest_fn!(platform::rel(0x8071_4640usize), fn(u32) -> f32)(this as u32);
    let factor = read_f32(constants + 0x44);
    let kind = read_u8(0x8042_9D28);
    let reach = mul(size, factor);
    let origin = read_f32(constants + 0x48);
    write_u8(this + 0x5CE, kind);
    let third = read_f32(constants + 0x4C);
    let setup = platform::guest_fn!(
        0x800D_B180,
        fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32)
    );
    setup(
        (this + 0x584) as u32,
        this as u32,
        0,
        1,
        0,
        origin,
        origin,
        third,
        reach,
        -reach,
    );
    write_u8(this + 0x5C6, 0);
    write_u8(this + 0x5CB, 10);
    call1(0x800D_AE80, (this + 0x584) as u32);
    let f6 = read_f32(constants + 0x48);
    let f5 = read_f32(constants + 0x50);
    let f4 = read_f32(constants + 0x54);
    let f3 = read_f32(constants + 0x58);
    let f2 = read_f32(group + 0x14);
    let f1 = read_f32(group + 0x18);
    let f0 = read_f32(group + 0x1C);
    let f7 = read_f32(group + 0x20);
    let f8 = read_f32(group + 0x24);
    let f9 = read_f32(group + 0x28);
    write_f32(this + 0x320, f6);
    write_f32(this + 0x324, f5);
    write_f32(this + 0x318, f4);
    write_f32(this + 0x31C, f3);
    write_f32(this + 0x624, f6);
    write_f32(this + 0x64C, f2);
    write_f32(this + 0x674, f1);
    write_f32(this + 0x69C, f0);
    write_f32(this + 0x60C, f6);
    write_f32(this + 0x610, f6);
    write_f32(this + 0x614, f6);
    write_f32(this + 0x634, f6);
    write_f32(this + 0x638, f7);
    write_f32(this + 0x63C, f6);
    write_f32(this + 0x65C, f6);
    write_f32(this + 0x660, f8);
    write_f32(this + 0x664, f6);
    write_f32(this + 0x684, f6);
    write_f32(this + 0x688, f9);
    write_f32(this + 0x68C, f6);
    for offset in [
        0x618usize, 0x61C, 0x620, 0x640, 0x644, 0x648, 0x668, 0x66C, 0x670, 0x690, 0x694, 0x698,
    ] {
        write_f32(this + offset, f6);
    }
    for index in 0..4usize {
        call2(
            0x802B_E800,
            (this + 0x5F0) as u32,
            (this + 0x600 + index * 40) as u32,
        );
        let count = read_u32(this + 0x5FC);
        write_u32(this + 0x5FC, count.wrapping_add(1));
    }
    let f5 = read_f32(constants + 0x48);
    let f1 = read_f32(constants + 8 + 0xC);
    let f4 = read_f32(constants + 0x5C);
    let f0 = -f1;
    let f3 = read_f32(constants + 0x60);
    let f2 = read_f32(constants + 0x64);
    write_f32(this + 0x6E8, f5);
    write_f32(this + 0x700, f4);
    write_f32(this + 0x718, f3);
    write_f32(this + 0x730, f2);
    write_f32(this + 0x6E0, f5);
    write_f32(this + 0x6F8, f0);
    write_f32(this + 0x710, f1);
    write_f32(this + 0x728, f5);
    write_f32(this + 0x6E4, f5);
    write_f32(this + 0x6FC, f5);
    write_f32(this + 0x714, f5);
    write_f32(this + 0x72C, f5);
    for index in 0..4usize {
        call2(
            0x802B_E800,
            (this + 0x6C4) as u32,
            (this + 0x6D4 + index * 24) as u32,
        );
        let count = read_u32(this + 0x6D0);
        write_u32(this + 0x6D0, count.wrapping_add(1));
    }
    call1(platform::rel(0x8071_4D00usize), this as u32);
    let method = method_at(this + 0x60, 0xD4);
    call2(method, this as u32, platform::rel(0x8082_FA20u32));
    1
}

/// Recolours both materials of the model and recalculates it.
///
/// # Original (untabled)
/// - Address: `0x80714BC0` (`d_basesNP`), 148 bytes.
pub unsafe fn recolour_80714bc0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    for index in 0..2u32 {
        call4(
            0x8000_D5B0,
            (stack + 4) as u32,
            (this + 0x544) as u32,
            index,
            2,
        );
        let alpha = read_u8(this + 0x580);
        write_u8(stack + 7, alpha);
        let colour = read_u32(stack + 4);
        write_u32(stack, colour);
        call5(
            0x8016_8880,
            (this + 0x544) as u32,
            index,
            2,
            stack as u32,
            0,
        );
    }
    let method = method_at(this + 0x544, 0x14);
    call1(method, (this + 0x544) as u32);
    1
}

/// Moves the height towards its goal with a capped speed and ends the state once it settles.
///
/// # Original (untabled)
/// - Address: `0x80716370` (`d_basesNP`), 240 bytes.
pub unsafe fn settle_height_80716370(this: usize) {
    let goal = read_f32(this + 0x670);
    let constants = platform::rel(0x807C_CCA8usize);
    let height = read_f32(this + 0xB0);
    let limit = read_f32(constants + 0x70);
    let distance = sub(goal, height);
    let mut pull = mul(distance, read_f32(constants + 0x6C));
    let lower = -limit;
    write_f32(this + 0x114, pull);
    if pull < lower {
        pull = lower;
    } else if pull > limit {
        pull = limit;
    }
    let speed = read_f32(this + 0xEC);
    let height = read_f32(this + 0xB0);
    let sum = add(speed, pull);
    let damping = read_f32(constants + 0x74);
    let zero = read_f32(platform::rel(0x807C_CD30usize));
    write_f32(this + 0x114, pull);
    let speed = mul(sum, damping);
    write_f32(this + 0xEC, speed);
    let height = add(height, speed);
    let positive = speed > zero;
    write_f32(this + 0xB0, height);
    let magnitude = if positive { speed } else { -speed };
    if !(magnitude < read_f32(constants + 0x78)) {
        return;
    }
    let zero = read_f32(platform::rel(0x807C_CD30usize));
    let gap = if distance > zero { distance } else { -distance };
    if !(gap < read_f32(constants + 0x7C)) {
        return;
    }
    let goal = read_f32(this + 0x670);
    write_f32(this + 0xB0, goal);
    let method = method_at(this + 0x60, 0xD4);
    call2(method, this as u32, platform::rel(0x8082_FAE0u32));
}

/// Stops the object and starts its wait timer.
///
/// # Original (untabled)
/// - Address: `0x80716460` (`d_basesNP`), 64 bytes.
pub unsafe fn start_wait_80716460(this: usize) {
    let constants = platform::rel(0x807C_CCA8usize);
    let time = read_f32(constants + 0x10);
    let zero = read_f32(platform::rel(0x807C_CD30usize));
    let time = fctiwz(time);
    let gravity = read_f32(platform::rel(0x807C_CCA8usize));
    write_f32(this + 0xE8, zero);
    write_f32(this + 0xEC, gravity);
    write_f32(this + 0xF0, zero);
    write_u16(this + 0x7C4, time as u16);
}

/// Static initialiser: builds the 17 state descriptors and registers their destructors.
///
/// # Original (untabled)
/// - Address: `0x80716C90` (`d_basesNP`), 3268 bytes.
pub unsafe fn init_states_80716c90() {
    const NAMES: [usize; 17] = [
        1364, 1392, 1424, 1456, 1488, 1520, 1556, 1596, 1632, 1672, 1712, 1752, 1784, 1816, 1848,
        1880, 1916,
    ];
    let data = platform::rel(0x8080_75E0usize);
    let bss = platform::rel(0x8082_FAD0usize);
    for (index, name) in NAMES.iter().enumerate() {
        // Three pointer-to-member descriptors of three words each.
        let mut words = [0u32; 9];
        for (word, value) in words.iter_mut().enumerate() {
            *value = read_u32(data + 0x2F0 + index * 36 + word * 4);
        }
        let state = bss + 16 + index * 64;
        call2(0x8015_F7C0, state as u32, (data + name) as u32);
        write_u32(state, platform::rel(0x8080_7D7Cu32));
        // The descriptors are stored last first.
        for (slot, source) in [6usize, 7, 8, 3, 4, 5, 0, 1, 2].iter().enumerate() {
            write_u32(state + 0xC + slot * 4, words[*source]);
        }
        call3(
            platform::rel(0x8060_0160usize),
            state as u32,
            platform::rel(0x8071_7960u32),
            (bss + index * 64) as u32,
        );
    }
}

/// Creates the model and its animations and picks a random starting frame.
///
/// # Original (untabled)
/// - Address: `0x80719D90` (`d_basesNP`), 436 bytes.
pub unsafe fn create_80719d90(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x8080_8870usize);
    let constants = platform::rel(0x807C_CE38usize);
    let kind = read_u32(this + 4) & 0xF;
    write_u32(this + 0x5BC, kind);
    let heap = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, !0u32, heap, 0, 32);
    let archive = read_u32(0x8042_A038);
    let file = call3(
        0x800D_F180,
        archive.wrapping_add(4),
        (names + 40) as u32,
        (names + 12) as u32,
    );
    write_u32(this + 0x540, file);
    let model = call2(0x8023_9E30, (this + 0x540) as u32, (names + 40) as u32);
    write_u32(stack + 8, model);
    call6(
        0x8016_9D90,
        (this + 0x544) as u32,
        (stack + 8) as u32,
        (this + 0x524) as u32,
        32,
        1,
        0,
    );
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let animation = call2(0x8023_A0B0, (this + 0x540) as u32, (names + 56) as u32);
    write_u32(stack, animation);
    write_u32(stack + 4, model);
    call5(
        0x8016_50D0,
        (this + 0x584) as u32,
        (stack + 4) as u32,
        stack as u32,
        (this + 0x524) as u32,
        0,
    );
    write_u32(stack + 12, animation);
    call4(
        0x8016_51F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        (stack + 12) as u32,
        0,
    );
    let blend = read_f32(constants + 0x28);
    platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
        (this + 0x544) as u32,
        (this + 0x584) as u32,
        blend,
    );
    let x = read_f32(this + 0xAC);
    let shift_x = read_f32(constants + 0x2C);
    let frames = read_f32(this + 0x5AC);
    let x = add(x, shift_x);
    let y = read_f32(this + 0xB0);
    let shift_y = read_f32(constants + 0x30);
    write_f32(this + 0xAC, x);
    write_f32(this + 0xB0, sub(y, shift_y));
    let count = platform::guest_fn!(0x802D_CC4C, fn(f32) -> u32)(frames);
    let position = read_f32(this + 0xAC);
    let seed = read_u32(0x8042_A200);
    let bias = read_f64(constants + 0x38);
    let sum = fctiwz(position).wrapping_add(seed);
    let quotient = sum.checked_div(count).unwrap_or(0);
    let remainder = sum.wrapping_sub(quotient.wrapping_mul(count));
    let start = int_to_float(remainder, bias);
    platform::guest_fn!(0x8016_8FE0, fn(u32, f32))((this + 0x584) as u32, start);
    call1(0x8006_90E0, (this + 0x524) as u32);
    let method = method_at(this + 0x60, 0x20);
    call1(method, this as u32);
    1
}

/// Scatters the 200 pieces on the first frame of each, then drifts and wraps them around the view.
///
/// # Original (untabled)
/// - Address: `0x8071A560` (`d_basesNP`), 2044 bytes.
pub unsafe fn update_pieces_8071a560(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 98]);
    let stack = locals.as_mut_ptr() as usize;
    let kind = read_u32(this + 4) & 0xFF;
    let view = read_u32(0x8042_9E00) as usize;
    let constants = platform::rel(0x807C_CE80usize);
    if kind == 1 {
        let mut wind = read_f32(constants + 0x18);
        let actor = call2(0x8016_2D50, 121, 0) as usize;
        if actor != 0 {
            wind = read_f32(actor + 0x394);
        }
        let f30 = read_f32(constants + 0x30);
        let f23 = read_f32(constants + 0x20);
        let f24 = read_f32(constants + 0x24);
        let f31 = read_f32(constants + 0x28);
        let f22 = read_f32(constants + 0x2C);
        let f29 = read_f32(constants + 0x34);
        let f28 = read_f32(constants + 0x38);
        let f27 = read_f32(constants + 0x3C);
        let f26 = read_f32(constants + 0x40);
        let f25 = read_f32(constants + 0x44);
        for index in 0..200usize {
            let scalar = this + index * 4;
            let point = this + 0xCC4 + index * 12;
            let phase_at = this + 0x1624 + index * 2;
            let size = add(f23, random_float(read_f32(constants + 0x24)));
            let state = read_u8(this + index + 0x5BC) as i8;
            let fall = mul(f24, size);
            let speed = mul(f31, size);
            if state == 0 {
                write_f32(scalar + 0x684, speed);
                let depth = mul(f30, size);
                let range = read_f32(constants);
                write_f32(scalar + 0x9A4, fall);
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let y = sub(top, mul(height, random_float(range)));
                let width = read_f32(view + 0x40);
                let left = read_f32(view + 0x38);
                let range = read_f32(constants);
                let x = add(left, mul(width, random_float(range)));
                write_f32(point, x);
                write_f32(point + 4, y);
                write_f32(point + 8, depth);
                let step = read_u8(this + index + 0x5BC);
                write_u8(this + index + 0x5BC, step.wrapping_add(1));
                let phase = call1(0x800B_2EE0, 0x10000);
                write_u16(phase_at, phase as u16);
            } else if state == 1 {
                let phase = read_u16(phase_at);
                let sine = sin_idx(mul(f29, f32::from(phase)));
                let rate = read_f32(scalar + 0x9A4);
                let sway = mul(f31, sine);
                let turn = fctiwz(mul(f28, rate));
                write_u16(phase_at, u32::from(phase).wrapping_add(turn) as u16);
                let along = read_f32(scalar + 0x684);
                let down = read_f32(scalar + 0x9A4);
                let push = mul(wind, along);
                let z = read_f32(point + 8);
                let y = read_f32(point + 4);
                let gust_x = mul(f27, push);
                let y = add(y, mul(f31, down));
                let left = read_f32(view + 0x38);
                let gust_y = mul(f26, push);
                let x = read_f32(point);
                let move_x = add(sway, gust_x);
                let mut y = add(y, down);
                let edge = sub(left, f22);
                let move_x = add(move_x, gust_y);
                let mut x = add(x, move_x);
                if x < edge {
                    let width = read_f32(view + 0x40);
                    x = add(x, add(mul(f25, f22), width));
                } else {
                    let width = read_f32(view + 0x40);
                    if x > add(f22, add(left, width)) {
                        x = sub(x, add(mul(f25, f22), width));
                    }
                }
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let bottom = sub(sub(top, height), f22);
                if y < bottom {
                    let width = read_f32(view + 0x40);
                    let left = read_f32(view + 0x38);
                    let across = mul(width, random_float(read_f32(constants)));
                    let height = read_f32(view + 0x44);
                    let span = mul(f25, f22);
                    x = add(sub(left, f22), add(f22, across));
                    y = add(y, add(span, height));
                } else if y > add(f22, top) {
                    let width = read_f32(view + 0x40);
                    let left = read_f32(view + 0x38);
                    let across = mul(width, random_float(read_f32(constants)));
                    let height = read_f32(view + 0x44);
                    let span = mul(f25, f22);
                    x = add(sub(left, f22), add(f22, across));
                    y = sub(y, add(span, height));
                }
                write_f32(point, x);
                write_f32(point + 4, y);
                write_f32(point + 8, z);
            }
        }
        let magnitude = wind.abs();
        let one = read_f32(constants);
        let bias = read_f64(constants + 0x68);
        let rest = sub(one, magnitude);
        let square = mul(rest, rest);
        let first = int_to_float(30, bias);
        let strength = sub(one, square);
        write_u8(this + 0x5B5, 220);
        let second = int_to_float(255, bias);
        let first = mul(first, strength);
        write_u8(this + 0x5B6, 120);
        let second = mul(second, strength);
        write_u8(this + 0x5B4, 255);
        write_u8(this + 0x5B8, 255);
        write_u8(this + 0x5B7, fctiwz(first) as u8);
        write_u8(this + 0x5B9, 255);
        write_u8(this + 0x5BA, 255);
        write_u8(this + 0x5BB, fctiwz(second) as u8);
    } else {
        if call1(0x8006_A200, 1) & 0xFF != 0 {
            let value = read_f32(constants);
            write_f32(this + 0x17C0, value);
        }
        let target = read_f32(constants + 0x18);
        let step = read_f32(constants + 0x48);
        platform::guest_fn!(0x8015_F470, fn(u32, f32, f32))((this + 0x17C0) as u32, target, step);
        let scale = read_f32(constants + 0x4C);
        let level = read_f32(this + 0x17C0);
        let angle = i32::from(read_u16(this + 0x17C4) as i16);
        let turn = mul(scale, level);
        write_u16(this + 0x17B4, angle as u16);
        let f25 = read_f32(constants + 0x28);
        let f26 = read_f32(constants + 0x54);
        let f27 = read_f32(constants + 0x20);
        let f28 = read_f32(constants + 0x34);
        let f30 = read_f32(constants + 0x60);
        let f29 = read_f32(constants + 0x5C);
        let f31 = read_f32(constants + 0x44);
        let delta = fctiwz(turn).wrapping_add(100) as u16 as i16;
        write_u16(this + 0x17C4, angle.wrapping_add(i32::from(delta)) as u16);
        for index in 0..200usize {
            let scalar = this + index * 4;
            let point = this + 0xCC4 + index * 12;
            let phase_at = this + 0x1624 + index * 2;
            let depth = add(f25, random_float(read_f32(constants + 0x50)));
            let range = read_f32(constants);
            let factor = add(f26, random_float(range));
            let range = read_f32(constants + 0x24);
            let fall = mul(depth, factor);
            let speed = add(f27, random_float(range));
            let margin = if index < 10 {
                read_f32(constants + 0x58)
            } else {
                read_f32(constants + 0x1C)
            };
            let state = read_u8(this + index + 0x5BC) as i8;
            if state == 0 {
                write_f32(scalar + 0x684, speed);
                let range = read_f32(constants);
                write_f32(scalar + 0x9A4, fall);
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let drop = mul(height, random_float(range));
                let width = read_f32(view + 0x40);
                let above = add(margin, top);
                let left = read_f32(view + 0x38);
                let range = read_f32(constants);
                let y = sub(above, sub(drop, margin));
                let across = mul(width, random_float(range));
                let x = add(sub(left, margin), add(margin, across));
                write_f32(point, x);
                write_f32(point + 4, y);
                write_f32(point + 8, depth);
                let step = read_u8(this + index + 0x5BC);
                write_u8(this + index + 0x5BC, step.wrapping_add(1));
                let phase = call1(0x800B_2EE0, 0x10000);
                write_u16(phase_at, phase as u16);
            } else if state == 1 {
                let phase = read_u16(phase_at);
                let sine = sin_idx(mul(f28, f32::from(phase)));
                let rate = read_f32(scalar + 0x9A4);
                let sway = mul(f25, sine);
                let turn = fctiwz(mul(f29, rate));
                write_u16(phase_at, u32::from(phase).wrapping_add(turn) as u16);
                let x = read_f32(point);
                let mut y = read_f32(point + 4);
                let z = read_f32(point + 8);
                if index < 10 {
                    let rate = read_f32(scalar + 0x9A4);
                    y = add(y, mul(f30, rate));
                }
                let left = read_f32(view + 0x38);
                let mut x = add(x, sway);
                let down = read_f32(scalar + 0x9A4);
                let edge = sub(left, margin);
                let mut y = sub(y, down);
                if x < edge {
                    let width = read_f32(view + 0x40);
                    x = add(x, add(mul(f31, margin), width));
                } else {
                    let width = read_f32(view + 0x40);
                    if x > add(margin, add(left, width)) {
                        x = sub(x, add(mul(f31, margin), width));
                    }
                }
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let bottom = sub(sub(top, height), margin);
                if y < bottom {
                    let width = read_f32(view + 0x40);
                    let left = read_f32(view + 0x38);
                    let across = mul(width, random_float(read_f32(constants)));
                    let height = read_f32(view + 0x44);
                    let span = mul(f31, margin);
                    x = add(sub(left, margin), add(margin, across));
                    y = add(y, add(span, height));
                } else if y > add(margin, top) {
                    let width = read_f32(view + 0x40);
                    let left = read_f32(view + 0x38);
                    let across = mul(width, random_float(read_f32(constants)));
                    let height = read_f32(view + 0x44);
                    let span = mul(f31, margin);
                    x = add(sub(left, margin), add(margin, across));
                    y = sub(y, add(span, height));
                }
                write_f32(point, x);
                write_f32(point + 4, y);
                write_f32(point + 8, z);
            }
        }
        write_u8(this + 0x5B4, 255);
        write_u8(this + 0x5B5, 255);
        write_u8(this + 0x5B6, 255);
        write_u8(this + 0x5B7, 100);
        write_u8(this + 0x5B8, 135);
        write_u8(this + 0x5B9, 230);
        write_u8(this + 0x5BA, 255);
        write_u8(this + 0x5BB, 255);
    }
    let origin = read_f32(constants + 0x18);
    let scale_z = read_f32(constants + 0x64);
    write_f32(this + 0xAC, origin);
    write_f32(this + 0xB0, origin);
    write_f32(this + 0xB4, scale_z);
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    translate((this + 0x7C) as u32, origin, origin, scale_z);
    let one = read_f32(constants);
    let scale = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32));
    scale((stack + 16) as u32, one, one, one);
    call3(
        0x801C_0540,
        (this + 0x7C) as u32,
        (stack + 16) as u32,
        (this + 0x7C) as u32,
    );
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let one = read_f32(constants);
    write_f32(this + 0x5AC, one);
    write_f32(this + 0x5B0, one);
    1
}

/// Spawns up to 150 pieces at random places, then moves them and wraps them around the view.
///
/// # Original (untabled)
/// - Address: `0x8071B130` (`d_basesNP`), 1488 bytes.
pub unsafe fn update_pieces_8071b130(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 114]);
    let stack = locals.as_mut_ptr() as usize;
    let limit = i32::from(read_u16(this + 0x12FC) as i16);
    let constants = platform::rel(0x807C_CEF0usize);
    let stage = read_u32(0x8042_A1C8) as usize;
    let view = read_u32(0x8042_9E00) as usize;
    let count = if limit < 150 { limit } else { 150 };
    let margin = read_f32(constants + 0x1C);
    let to_angle = read_f32(constants + 0x50);
    let one = read_f32(constants);
    let f18 = read_f32(constants + 0x24);
    let f19 = read_f32(constants + 0x2C);
    let f24 = read_f32(constants + 0x44);
    let f25 = read_f32(constants + 0x40);
    let f22 = read_f32(constants + 0x3C);
    let f23 = read_f32(constants + 0x38);
    let f20 = read_f32(constants + 0x34);
    let f21 = read_f32(constants + 0x30);
    let f26 = read_f32(constants + 0x48);
    let f27 = read_f32(constants + 0x4C);
    let bias = read_f64(constants + 0x58);
    let f29 = read_f32(constants + 0x18);
    let hidden = read_f32(constants + 0x20);
    // Whether the current stage is the one with three separate columns.
    let special = || {
        read_u8(stage + 0x120C) == 1
            && read_u8(stage + 0x120D) == 0x17
            && read_u8(stage + 0x120E) == 0
    };
    for index in 0..150usize {
        let scalar = this + index * 4;
        let point = this + 0xAC4 + index * 12;
        let phase_at = this + 0x11CC + index * 2;
        if (index as i32) >= count {
            write_f32(scalar + 0x614, hidden);
            continue;
        }
        let state = read_u8(this + index + 0x57C) as i8;
        if state == 0 {
            let depth = add(f18, random_float(read_f32(constants + 0x28)));
            let factor = add(f19, random_float(read_f32(constants + 0x10)));
            let size = random_float(read_f32(constants));
            write_f32(scalar + 0x614, size);
            write_f32(scalar + 0x86C, mul(factor, depth));
            let (x, y) = if special() {
                let (width, base) = match index % 3 {
                    0 => (f20, f21),
                    1 => (f22, f23),
                    _ => (f24, f25),
                };
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let drop = mul(height, random_float(read_f32(constants)));
                let range = read_f32(constants);
                let y = sub(add(margin, top), sub(drop, margin));
                let x = add(base, mul(width, random_float(range)));
                (x, y)
            } else {
                let height = read_f32(view + 0x44);
                let top = read_f32(view + 0x3C);
                let drop = mul(height, random_float(read_f32(constants)));
                let width = read_f32(view + 0x40);
                let above = add(margin, top);
                let left = read_f32(view + 0x38);
                let range = read_f32(constants);
                let y = sub(above, sub(drop, margin));
                let across = mul(width, random_float(range));
                (add(sub(left, margin), add(margin, across)), y)
            };
            write_f32(point, x);
            write_f32(point + 4, y);
            write_f32(point + 8, depth);
            let step = read_u8(this + index + 0x57C);
            write_u8(this + index + 0x57C, step.wrapping_add(1));
            let phase = call1(0x800B_2EE0, 0x10000);
            write_u16(phase_at, phase as u16);
        } else if state == 1 {
            let phase = read_u16(phase_at);
            let sine = sin_idx(mul(f26, f32::from(phase)));
            let rate = read_f32(scalar + 0x86C);
            let turn = fctiwz(mul(f27, rate));
            let sway = mul(sine, rate);
            let phase = u32::from(phase).wrapping_add(turn) as u16;
            write_u16(phase_at, phase);
            let signed = int_to_float((i32::from(phase as i16) as u32) ^ 0x8000_0000, bias);
            let doubled = fctiwz(mul(to_angle, signed)) as u16;
            let sine = sin_idx(mul(f26, f32::from(doubled)));
            let pulse = add(one, sine);
            let size = read_f32(this + 0x1300);
            write_f32(scalar + 0x614, mul(size, pulse));
            let rate = read_f32(scalar + 0x86C);
            let drift = read_f32(this + 0x1304);
            let x = read_f32(point);
            let drift = mul(drift, rate);
            let y = read_f32(point + 4);
            let stage_kind = read_u8(stage + 0x120C);
            let mut x = add(x, sway);
            let z = read_f32(point + 8);
            let mut y = add(y, drift);
            let columns =
                stage_kind == 1 && read_u8(stage + 0x120D) == 0x17 && read_u8(stage + 0x120E) == 0;
            if !columns {
                let left = read_f32(view + 0x38);
                if x < sub(left, margin) {
                    let width = read_f32(view + 0x40);
                    x = add(x, add(mul(f29, margin), width));
                } else {
                    let width = read_f32(view + 0x40);
                    if x > add(margin, add(left, width)) {
                        x = sub(x, add(mul(f29, margin), width));
                    }
                }
            }
            let height = read_f32(view + 0x44);
            let top = read_f32(view + 0x3C);
            if y < sub(sub(top, height), margin) {
                y = add(y, add(mul(f29, margin), height));
            } else if y > add(margin, top) {
                y = sub(y, add(mul(f29, margin), height));
            }
            write_f32(point, x);
            write_f32(point + 4, y);
            write_f32(point + 8, z);
        }
    }
    let origin = read_f32(constants + 0x20);
    let scale_z = read_f32(constants + 0x54);
    write_f32(this + 0xAC, origin);
    write_f32(this + 0xB0, origin);
    write_f32(this + 0xB4, scale_z);
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    translate((this + 0x7C) as u32, origin, origin, scale_z);
    let unit = read_f32(constants);
    let scale = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32));
    scale((stack + 16) as u32, unit, unit, unit);
    call3(
        0x801C_0540,
        (this + 0x7C) as u32,
        (stack + 16) as u32,
        (this + 0x7C) as u32,
    );
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    write_u8(this + 0x574, 255);
    write_u8(this + 0x575, 255);
    write_u8(this + 0x576, 0);
    write_u8(this + 0x577, 255);
    write_u8(this + 0x578, 255);
    write_u8(this + 0x579, 0);
    write_u8(this + 0x57A, 0);
    write_u8(this + 0x57B, 255);
    1
}

/// Allocates the actor and constructs all of its members.
///
/// # Original (untabled)
/// - Address: `0x8071C770` (`d_basesNP`), 644 bytes.
pub unsafe fn construct_8071c770() -> u32 {
    let object = call1(0x8016_28C0, 0x1_ACD0);
    if object == 0 {
        return object;
    }
    let this = object as usize;
    call1(0x8006_6FC0, object);
    let member = this + 0x3D0;
    write_u32(this + 0x60, platform::rel(0x8080_96B0u32));
    call1(0x8006_9020, member as u32);
    write_u32(member + 0x1C, 0);
    call1(0x8016_9CD0, (member + 32) as u32);
    call1(0x8016_9CD0, (member + 96) as u32);
    write_u32(member + 0xA0, 0x8032_95D8);
    write_u32(member + 0xA4, 0);
    write_u32(member + 0xA8, 0);
    call1(0x8016_A5E0, (member + 172) as u32);
    write_u32(member + 0xA0, 0x8032_9578);
    write_u32(member + 0xC8, 0);
    write_u32(member + 0xCC, 0x8032_95D8);
    write_u32(member + 0xD0, 0);
    write_u32(member + 0xD4, 0);
    call1(0x8016_A5E0, (member + 216) as u32);
    write_u32(member + 0xCC, 0x8032_9578);
    let second = this + 0x514;
    write_u32(member + 0xF4, 0);
    call1(0x8006_9020, second as u32);
    call1(0x8006_9020, (second + 28) as u32);
    write_u32(second + 0x38, 0);
    let third = second + 64;
    write_u32(second + 0x3C, 0);
    call1(0x8016_A010, third as u32);
    write_u32(third, platform::rel(0x807E_35A8u32));
    let ctor = platform::rel(0x8060_1E60u32);
    let dtor = platform::rel(0x8060_1CD0u32);
    call5(0x802D_C9A0, (third + 72) as u32, ctor, dtor, 12, 4400);
    write_u32(third + 0xCE88, !0u32);
    write_u32(third + 0xCE8C, 255);
    let fourth = second + 0xCEDC;
    call1(0x8016_A010, fourth as u32);
    write_u32(fourth, platform::rel(0x807E_35C8u32));
    call5(0x802D_C9A0, (fourth + 392) as u32, ctor, dtor, 12, 20);
    let ctor4 = platform::rel(0x8064_6D50u32);
    let dtor4 = platform::rel(0x8064_6C90u32);
    call5(0x802D_C9A0, (fourth + 752) as u32, ctor4, dtor4, 4, 20);
    call5(0x802D_C9A0, (fourth + 832) as u32, ctor4, dtor4, 4, 20);
    write_u32(second + 0xD300, 0);
    write_u32(second + 0xD304, 0);
    call1(0x8006_9020, (this + 0x1_A49C) as u32);
    write_u32(this + 0x1_A4B8, 0);
    write_u32(this + 0x1_A4BC, 0);
    call5(
        0x802D_C9A0,
        (this + 0x1_A4C0) as u32,
        0x8016_9CD0,
        0x8016_9D20,
        64,
        2,
    );
    call5(
        0x802D_C9A0,
        (this + 0x1_A540) as u32,
        platform::rel(0x806F_3010u32),
        0x8016_76A0,
        44,
        2,
    );
    call5(
        0x802D_C9A0,
        (this + 0x1_A5A0) as u32,
        platform::rel(0x8065_BF50u32),
        platform::rel(0x8065_7200u32),
        296,
        6,
    );
    call5(0x802D_C9A0, (this + 0x1_ACA8) as u32, ctor, dtor, 12, 3);
    object
}

/// Places the actor, creates its collision and light, and enters the first state.
///
/// # Original (untabled)
/// - Address: `0x8071CA00` (`d_basesNP`), 500 bytes.
pub unsafe fn create_8071ca00(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let shared = platform::rel(0x8082_FFE0usize);
    let constants = platform::rel(0x8080_9620usize);
    let origin_x = read_f32(shared);
    let shift_x = read_f32(constants + 4);
    let origin_z = read_f32(shared + 8);
    let x = add(origin_x, shift_x);
    let shift_z = read_f32(constants + 0xC);
    let origin_y = read_f32(shared + 4);
    let shift_y = read_f32(constants + 8);
    let z = add(origin_z, shift_z);
    let y = add(origin_y, shift_y);
    write_f32(this + 0xAC, x);
    let factors = platform::rel(0x807C_D010usize);
    write_f32(this + 0xB0, y);
    write_f32(this + 0xB4, z);
    write_f32(stack, x);
    let width = read_f32(constants + 0x10);
    write_f32(stack + 4, y);
    let height = read_f32(constants + 0x1C);
    write_f32(stack + 8, z);
    write_u32(shared + 0xC, 0);
    call1(platform::rel(0x8071_CC00usize), this as u32);
    let value = read_f32(this + 0xAC);
    write_f32(stack + 24, value);
    let manager = read_u32(0x8042_A100);
    let value = read_f32(this + 0xB0);
    write_f32(stack + 28, value);
    let value = read_f32(this + 0xB4);
    write_f32(stack + 32, value);
    write_f32(stack + 36, width);
    write_f32(stack + 40, height);
    write_u8(stack + 49, 0);
    write_u8(stack + 48, 0);
    let light = call2(0x800E_B5C0, manager, (stack + 24) as u32);
    write_u32(this + 0x1_A484, light);
    let setup = platform::guest_fn!(0x800E_BBE0, fn(u32, u32, u32, u32, f32));
    setup((this + 0x514) as u32, (this + 0xAC) as u32, 1, 0, width);
    let drop = read_f32(constants + 0x14);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let tall = sub(height, drop);
    let x = read_f32(this + 0xAC);
    let y = sub(y, drop);
    let mode = read_u32(constants);
    write_f32(stack + 12, x);
    write_f32(stack + 16, y);
    write_f32(stack + 20, z);
    let setup = platform::guest_fn!(0x800E_AA00, fn(u32, u32, u32, u32, f32, f32));
    setup(
        (this + 0x3D0) as u32,
        (stack + 12) as u32,
        mode & 0xFF,
        1,
        width,
        tall,
    );
    let reach = read_f32(constants + 0x18);
    let zero = read_f32(factors + 4);
    let below = sub(reach, height);
    let half = read_f32(factors);
    let above = add(height, reach);
    write_f32(this + 0x318, width);
    let half_width = mul(half, width);
    let half_height = mul(half, below);
    write_f32(this + 0x320, half_width);
    write_f32(this + 0x324, half_height);
    write_f32(this + 0x31C, above);
    write_f32(this + 0x1_AC90, zero);
    write_f32(this + 0x1_AC94, zero);
    write_u8(this + 0x1_ACCC, 1);
    let a = read_f32(constants + 0x4C);
    let b = read_f32(constants + 0x48);
    let base = mul(a, b);
    let top = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    let top = add(base, top);
    let left = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
    let depth = read_f32(factors + 8);
    write_f32(this + 0x1_A48C, left);
    write_f32(this + 0x1_A490, top);
    write_f32(this + 0x1_A494, depth);
    write_u8(this + 0x1_A59A, 0);
    let flag = read_u8(constants + 0x71);
    write_u8(this + 0x1_A59B, u8::from(flag != 0));
    let method = method_at(this + 0x394, 0x18);
    call2(method, (this + 0x394) as u32, (shared + 32) as u32);
    1
}

/// Runs the state, moves the light and collision, and fades the effects in.
///
/// # Original (untabled)
/// - Address: `0x8071CDA0` (`d_basesNP`), 884 bytes.
pub unsafe fn execute_8071cda0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let factors = platform::rel(0x807C_D010usize);
    let names = platform::rel(0x8080_9538usize);
    let method = method_at(this + 0x394, 0x10);
    call1(method, (this + 0x394) as u32);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0xD784, y);
    call1(0x800E_CAE0, (this + 0x514) as u32);
    let constants = platform::rel(0x8080_9620usize);
    let shared = platform::rel(0x8082_FFE0usize);
    let y = read_f32(this + 0xB0);
    let shift = read_f32(constants + 8);
    let origin = read_f32(shared + 4);
    let drop = read_f32(constants + 0x14);
    let start = add(origin, shift);
    let width = read_f32(constants + 0x10);
    let lowered = sub(y, drop);
    let height = sub(y, start);
    write_f32(this + 0x4CC, lowered);
    write_f32(this + 0x504, sub(height, drop));
    call1(0x800E_AA70, (this + 0x3D0) as u32);
    let reach = read_f32(constants + 0x18);
    let half = read_f32(factors);
    let below = sub(reach, height);
    write_f32(this + 0x318, width);
    let half_width = mul(half, width);
    let above = add(height, reach);
    let half_height = mul(half, below);
    write_f32(this + 0x320, half_width);
    let light = read_u32(this + 0x1_A484);
    write_f32(this + 0x324, half_height);
    write_f32(this + 0x31C, above);
    let manager = read_u32(0x8042_A100);
    let setup = platform::guest_fn!(0x800E_BBA0, fn(u32, u32, u32, f32, f32));
    setup(manager, (this + 0xAC) as u32, light, width, height);
    call1(platform::rel(0x8071_D1A0usize), this as u32);
    let mode = read_u32(platform::rel(0x8082_FFECusize));
    if mode == 0 || mode == 3 {
        let time = read_u32(platform::rel(0x8080_9620usize) + 0x74);
        let bias = read_f64(factors + 0x18);
        let top = read_f32(factors + 0xC);
        let frames = int_to_float(time ^ 0x8000_0000, bias);
        let rate = (f64::from(top) / f64::from(frames)) as f32;
        write_f32(this + 0x1_AC94, rate);
    }
    let high = read_f32(factors + 0x10);
    let fade = read_f32(this + 0x1_AC90);
    let rate = read_f32(this + 0x1_AC94);
    let sum = add(fade, rate);
    write_f32(this + 0x1_AC90, sum);
    let fade = if sum > high {
        high
    } else {
        let low = read_f32(factors + 4);
        if sum < low {
            low
        } else {
            sum
        }
    };
    let low = read_f32(factors + 4);
    write_f32(this + 0x1_AC90, fade);
    if fade > low {
        let view = read_u32(0x8042_9E00) as usize;
        let constants = platform::rel(0x8080_9620usize);
        let lift = read_f32(constants + 0x68);
        let top = read_f32(view + 0x3C);
        let effect_y = add(top, lift);
        let effect_x = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
        let size = read_f32(constants + 0x6C);
        let depth = read_f32(factors + 8);
        write_f32(stack + 48, effect_x);
        write_f32(stack + 52, effect_y);
        write_f32(stack + 56, depth);
        write_u16(stack + 4, 0);
        write_u16(stack + 6, 0);
        write_u16(stack + 8, 0x8000);
        write_f32(stack + 36, size);
        write_f32(stack + 40, size);
        write_f32(stack + 44, size);
        let effect = this + 0x1_AA40;
        let method = method_at(effect, 0xA0);
        call6(
            method,
            effect as u32,
            (names + 108) as u32,
            0,
            (stack + 48) as u32,
            (stack + 4) as u32,
            (stack + 36) as u32,
        );
        let half = read_f32(factors);
        let one = read_f32(factors + 0x10);
        let stretch = mul(half, width);
        write_f32(stack + 28, one);
        write_f32(stack + 24, stretch);
        write_f32(stack + 32, one);
        let method = method_at(effect, 0x74);
        call4(method, effect as u32, (stack + 24) as u32, 0, 3);
        let factor = read_f32(constants + 0x64);
        let table = read_u32(effect) as usize;
        let fade = read_f32(this + 0x1_AC90);
        let method = read_u32(table + 0x2C) as usize;
        platform::guest_fn!(method, fn(u32, u32, f32))(effect as u32, 3, mul(fade, factor));
    }
    let low = read_f32(factors + 4);
    let fade = read_f32(this + 0x1_AC90);
    if fade > low {
        let constants = platform::rel(0x8080_9620usize);
        let view = read_u32(0x8042_9E00) as usize;
        let alpha = read_u8(constants + 0x70);
        write_u8(stack, alpha);
        let top = read_f32(view + 0x3C);
        let effect_x = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
        let depth = read_f32(factors + 0x14);
        write_f32(stack + 12, effect_x);
        write_f32(stack + 16, top);
        write_f32(stack + 20, depth);
        let effect = this + 0x1_AB68;
        let method = method_at(effect, 0xA0);
        call6(
            method,
            effect as u32,
            (names + 128) as u32,
            0,
            (stack + 12) as u32,
            0,
            0,
        );
        let fade = read_f32(this + 0x1_AC90);
        let blend = platform::guest_fn!(platform::rel(0x8071_D120usize), fn(u32, u32, f32) -> u32);
        let value = blend((names + 107) as u32, stack as u32, fade);
        let method = method_at(effect, 0x58);
        call6(method, effect as u32, 255, 255, 255, value & 0xFF, 3);
        call1(0x8016_CFD0, (this + 0x1_AB68) as u32);
    }
    let frames = read_u32(this + 0x1_A488);
    write_u32(this + 0x1_A488, frames.wrapping_add(1));
    1
}

/// Checks for activation, plays the matching sound when the state changes and updates the model.
///
/// # Original (untabled)
/// - Address: `0x8071F630` (`d_basesNP`), 336 bytes.
pub unsafe fn execute_8071f630(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    if call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    let method = method_at(this + 0x3B4, 0x1C);
    call1(method, (this + 0x3B4) as u32);
    call1(platform::rel(0x8071_F050usize), this as u32);
    write_u32(stack, 0);
    let current = call2(platform::rel(0x8071_F390usize), this as u32, stack as u32);
    let pressed = read_u32(stack);
    let previous = u32::from(read_u8(this + 0x55C));
    let change = if pressed != 0 {
        Some((2u32, 1u32))
    } else if current != previous {
        Some((1, 0))
    } else {
        None
    };
    if let Some((animation, sound_kind)) = change {
        let speed = read_f32(platform::rel(0x807C_D07Cusize));
        let blend = read_f32(platform::rel(0x807C_D078usize));
        let play =
            platform::guest_fn!(platform::rel(0x8071_EFB0usize), fn(u32, u32, u32, f32, f32));
        play(this as u32, animation, 1, speed, blend);
        call2(platform::rel(0x8071_F0B0usize), this as u32, sound_kind);
        let sound = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
        call4(0x8019_8C30, sound, 709, (stack + 8) as u32, 0);
    }
    write_u8(this + 0x55C, current as u8);
    if call1(0x8016_9020, (this + 0x3F4) as u32) != 0 {
        let speed = read_f32(platform::rel(0x807C_D07Cusize));
        let blend = read_f32(platform::rel(0x807C_D078usize));
        let play =
            platform::guest_fn!(platform::rel(0x8071_EFB0usize), fn(u32, u32, u32, f32, f32));
        play(this as u32, 0, 0, speed, blend);
    }
    call1(platform::rel(0x8071_F2E0usize), this as u32);
    1
}

/// Releases its parts from any player still holding this actor.
///
/// # Original (untabled)
/// - Address: `0x80723F90` (`d_basesNP`), 140 bytes.
pub unsafe fn release_80723f90(this: usize) -> u32 {
    call1(0x8008_C380, (this + 0x148) as u32);
    call1(0x8007_F950, (this + 0x4CC) as u32);
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index);
        if player != 0 {
            let carried = read_u32(player as usize + 0x2A78);
            if call1(0x8016_2D00, carried) == this as u32 {
                call2(0x8012_E510, player, this as u32);
            }
        }
    }
    1
}

/// Reacts to what touched the actor, depending on the other actor's kind and profile.
///
/// # Original (untabled)
/// - Address: `0x80726DF0` (`d_basesNP`), 376 bytes.
pub unsafe fn hit_80726df0(own: usize, other: usize) {
    let target = read_u32(other + 4) as usize;
    let this = read_u32(own + 4) as usize;
    let kind = read_u8(target + 0x38C);
    if kind == 1 || kind == 2 {
        write_u32(this + 0x87C, 1);
        return;
    }
    if kind != 3 {
        return;
    }
    let profile = read_u16(target + 8);
    if matches!(
        profile,
        0x3B | 0xB0
            | 0xB1
            | 0xDD
            | 0x128
            | 0x171
            | 0x19C
            | 0x19D
            | 0x1F1
            | 0x200
            | 0x202
            | 0x203
            | 0x205
            | 0x206
            | 0x208
            | 0x214
            | 0x215
            | 0x22F
            | 0x233
    ) {
        return;
    }
    let get = method_at(this + 0x394, 0x28);
    let current = call1(get, (this + 0x394) as u32);
    let compare = method_at(current as usize, 0x14);
    if call2(compare, current, platform::rel(0x8083_05D8u32)) != 0 {
        let method = method_at(this + 0x60, 0xD4);
        call2(method, this as u32, platform::rel(0x8083_0658u32));
    }
}

/// Checks each nearby player, then updates itself.
///
/// # Original (untabled)
/// - Address: `0x8072AB10` (`d_basesNP`), 136 bytes.
pub unsafe fn execute_8072ab10(this: usize) -> u32 {
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index);
        if player != 0 && call2(0x8005_6CF0, player, 50) == 0 {
            call3(platform::rel(0x8072_AD60usize), this as u32, player, index);
        }
    }
    call1(platform::rel(0x8072_AC00usize), this as u32);
    1
}

/// Releases every part.
///
/// # Original (untabled)
/// - Address: `0x8072BBC0` (`d_basesNP`), 116 bytes.
pub unsafe fn release_8072bbc0(this: usize) -> u32 {
    let mut part = this + 0x4D4;
    let mut index = 0i32;
    while index < read_u32(this + 0x4CC) as i32 {
        call1(0x8008_C380, part as u32);
        part += 164;
        index += 1;
    }
    call1(0x8007_F950, (this + 0x11A4) as u32);
    call1(0x8007_F950, (this + 0x1288) as u32);
    1
}

/// Model callback: tilts the `skl_root`-like node by the actor's angle.
///
/// # Original (untabled)
/// - Address: `0x8072C430` (`d_basesNP`), 208 bytes.
pub unsafe fn node_callback_8072c430(this: usize, _arg4: u32, result: u32, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let offset = read_u32(data as usize + 8);
    let name = if offset != 0 {
        data.wrapping_add(offset)
    } else {
        0
    };
    if call2(0x802E_1AB4, name, platform::rel(0x8080_C3D8u32)) == 0 {
        let owner = read_u32(this + 4) as usize;
        let angle = i32::from(read_u16(owner + 0x4A0) as i16);
        let bias = read_f64(platform::rel(0x807C_D4E8usize));
        let degrees = angle.wrapping_mul(90) / 0x4000;
        let turn = int_to_float(degrees as u32 ^ 0x8000_0000, bias);
        call2(0x8024_1710, result, stack as u32);
        let z = read_f32(stack + 8);
        write_f32(stack + 8, add(z, turn));
        call2(0x8024_1AA0, result, stack as u32);
    }
}

/// Runs the state, updates its parts and checks whether it left the screen.
///
/// # Original (untabled)
/// - Address: `0x8072DED0` (`d_basesNP`), 140 bytes.
pub unsafe fn execute_8072ded0(this: usize) -> u32 {
    let method = method_at(this + 0x394, 0x10);
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8072_E860usize), this as u32);
    for index in 0..5usize {
        call1(0x8007_FDA0, (this + 0x438 + index * 228) as u32);
    }
    call1(platform::rel(0x8072_DFE0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Model callback: rotates or moves the named nodes by the actor's values.
///
/// # Original (untabled)
/// - Address: `0x8072E230` (`d_basesNP`), 548 bytes.
pub unsafe fn node_callback_8072e230(this: usize, _arg4: u32, result: u32, node: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x8080_CB70usize);
    let data = call2(0x8023_B300, node, _arg4);
    let offset = read_u32(data as usize + 8);
    let name = || {
        if offset != 0 {
            data.wrapping_add(offset)
        } else {
            0
        }
    };
    if call2(0x802E_1AB4, name(), (names + 12) as u32) == 0 {
        let owner = read_u32(this + 4) as usize;
        let angle = i32::from(read_u16(owner + 0x934) as i16);
        let bias = read_f64(platform::rel(0x807C_D5E0usize));
        let degrees = angle.wrapping_neg().wrapping_mul(90) / 0x4000;
        let turn = int_to_float(degrees as u32 ^ 0x8000_0000, bias);
        call2(0x8024_1710, result, (stack + 48) as u32);
        write_f32(stack + 56, turn);
        call2(0x8024_1AA0, result, (stack + 48) as u32);
        return;
    }
    // (node name, source offset in the owner, stack offset of the vector)
    for (node_name, source, local) in [
        (28, 0x8B4, 36),
        (40, 0x8BC, 24),
        (52, 0x8C4, 12),
        (64, 0x8CC, 0),
    ] {
        if call2(0x802E_1AB4, name(), (names + node_name) as u32) == 0 {
            let owner = read_u32(this + 4) as usize;
            let z = read_f32(platform::rel(0x807C_D5B0usize));
            let y = read_f32(owner + source + 4);
            let x = read_f32(owner + source);
            write_f32(stack + local, x);
            write_f32(stack + local + 4, y);
            write_f32(stack + local + 8, z);
            call2(0x8024_1A00, result, (stack + local) as u32);
            return;
        }
    }
}

/// Places each chain link along the swing angle and draws the end piece.
///
/// # Original (untabled)
/// - Address: `0x8072F5F0` (`d_basesNP`), 812 bytes.
pub unsafe fn update_chain_8072f5f0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let position = stack + 84;
    let rotation = stack + 28;
    let constants = platform::rel(0x807C_D640usize);
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(position, x);
    write_f32(position + 4, y);
    write_f32(position + 8, z);
    for offset in [0usize, 2, 4] {
        let angle = read_u16(this + 0x100 + offset);
        write_u16(rotation + offset, angle);
    }
    let angle = read_u16(this + 0x104);
    let scale = read_f32(constants + 4);
    let sine = sin_idx(mul(scale, f32::from(angle)));
    let angle = read_u16(this + 0x104);
    let scale = read_f32(constants + 4);
    let cosine = cos_idx(mul(scale, f32::from(angle)));
    let length = read_f32(constants + 8);
    let side = read_f32(constants + 0xC);
    let a = mul(length, sine);
    let half = read_f32(constants + 0x10);
    let b = mul(side, cosine);
    let x = read_f32(position);
    let c = mul(length, cosine);
    let y = read_f32(position + 4);
    let step_y = add(a, b);
    let z = read_f32(position + 8);
    let d = mul(side, sine);
    let step_x = sub(c, d);
    let step_z = length;
    let z = add(z, mul(length, half));
    let y = add(y, mul(step_y, half));
    let x = add(x, mul(step_x, half));
    write_f32(position + 8, z);
    write_f32(position + 4, y);
    write_f32(position, x);
    let mut model = read_u32(this + 0x3FC) as usize;
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    let mut index = 0i32;
    while index < read_u32(this + 0x400) as i32 {
        call3(0x8006_4AF0, position as u32, rotation as u32, 1);
        let z = read_f32(position + 8);
        let y = read_f32(position + 4);
        let x = read_f32(position);
        translate((this + 0x7C) as u32, x, y, z);
        for (source, local, rotate) in [
            (2, 24, 0x8016_EDD0usize),
            (0, 20, 0x8016_ECB0),
            (4, 16, 0x8016_EEF0),
        ] {
            let angle = read_u16(rotation + source);
            write_u16(stack + local, angle);
            call2(rotate, (this + 0x7C) as u32, (stack + local) as u32);
        }
        call2(0x8016_A170, model as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, model as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, model as u32, 0);
        let method = method_at(model, 0x14);
        call1(method, model as u32);
        let x = read_f32(position);
        model += 12;
        let y = read_f32(position + 4);
        index += 1;
        let z = read_f32(position + 8);
        write_f32(position, add(x, step_x));
        write_f32(position + 4, add(y, step_y));
        write_f32(position + 8, add(z, step_z));
    }
    let half = read_f32(constants + 0x10);
    let back_z = mul(step_z, half);
    let back_y = mul(step_y, half);
    let y = read_f32(position + 4);
    let back_x = mul(step_x, half);
    let x = read_f32(position);
    let z = read_f32(position + 8);
    let y = sub(y, back_y);
    let x = sub(x, back_x);
    let z = sub(z, back_z);
    write_f32(position, x);
    write_f32(position + 4, y);
    write_f32(position + 8, z);
    call3(0x8006_4AF0, position as u32, rotation as u32, 1);
    let z = read_f32(position + 8);
    let y = read_f32(position + 4);
    let x = read_f32(position);
    translate((this + 0x7C) as u32, x, y, z);
    for (source, local, rotate) in [
        (2, 12, 0x8016_EDD0usize),
        (0, 8, 0x8016_ECB0),
        (4, 4, 0x8016_EEF0),
    ] {
        let angle = read_u16(rotation + source);
        write_u16(stack + local, angle);
        call2(rotate, (this + 0x7C) as u32, (stack + local) as u32);
    }
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let method = method_at(this + 0x3F0, 0x14);
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Submits the models for drawing once per frame.
///
/// # Original (untabled)
/// - Address: `0x8072F930` (`d_basesNP`), 156 bytes.
pub unsafe fn draw_8072f930(this: usize) -> u32 {
    let shown = call1(0x8007_F950, (this + 0x404) as u32);
    let frame = call1(0x8016_A5D0, shown);
    if read_u32(this + 0x3E4) != frame {
        let method = method_at(this + 0x3F0, 0x10);
        call1(method, (this + 0x3F0) as u32);
        let mut model = read_u32(this + 0x3FC) as usize;
        let mut index = 0i32;
        while index < read_u32(this + 0x400) as i32 {
            let method = method_at(model, 0x10);
            call1(method, model as u32);
            model += 12;
            index += 1;
        }
    }
    1
}

/// Runs the state, updates its parts, clears the player index and checks the screen.
///
/// # Original (untabled)
/// - Address: `0x80730E10` (`d_basesNP`), 140 bytes.
pub unsafe fn execute_80730e10(this: usize) -> u32 {
    let method = method_at(this + 0x394, 0x10);
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8073_1D10usize), this as u32);
    for index in 0..5usize {
        call1(0x8007_FDA0, (this + 0x4D8 + index * 228) as u32);
    }
    write_u8(this + 0xA04, 0xFF);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Reads the settings, clears the slots and creates the ring of children.
///
/// # Original (untabled)
/// - Address: `0x80732820` (`d_basesNP`), 548 bytes.
pub unsafe fn create_80732820(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let settings = read_u32(this + 4);
    let nibble = |shift: u32| (settings >> shift) & 0xF;
    let bias = read_f64(platform::rel(0x807C_D7A8usize));
    let width = int_to_float((nibble(20) + 1) << 4, bias);
    let height = int_to_float((nibble(24) + 1) << 4, bias);
    let count = nibble(16) + 1;
    write_u32(this + 0x430, nibble(0));
    write_u32(this + 0x434, nibble(4));
    write_u32(this + 0x438, nibble(8));
    write_u32(this + 0x43C, nibble(12) * 60);
    let spread = 0xDFF2u32 / count;
    write_u16(this + 0x444, count as u16);
    write_f32(this + 0x44C, width);
    write_f32(this + 0x450, height);
    write_f32(this + 0x454, width);
    for slot in 0..16usize {
        write_u32(this + 0x3D0 + slot * 4, 0);
        write_u16(this + 0x410 + slot * 2, 0);
    }
    write_u16(this + 0x446, spread as u16);
    let scale = read_f32(platform::rel(0x807C_D7A0usize));
    let mut angle = 0u32;
    let mut index = 0u32;
    while (index as i32) < i32::from(read_u16(this + 0x444)) {
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 4, x);
        write_f32(stack + 8, y);
        write_f32(stack + 12, z);
        let cosine = cos_idx(mul(scale, f32::from(angle as u16)));
        let radius = read_f32(this + 0x454);
        let x = read_f32(stack + 4);
        write_f32(stack + 4, add(x, mul(radius, cosine)));
        let sine = sin_idx(mul(scale, f32::from(angle as u16)));
        let radius = read_f32(this + 0x454);
        let y = read_f32(stack + 8);
        write_f32(stack + 8, add(y, mul(radius, sine)));
        call3(
            platform::rel(0x8073_2B90usize),
            this as u32,
            (stack + 4) as u32,
            index,
        );
        let step = i32::from(read_u16(this + 0x446) as i16);
        index += 1;
        angle = angle.wrapping_add(step as u32);
    }
    let method = method_at(this + 0x394, 0x18);
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_0D20u32));
    1
}

/// The position of child `index` on the ring.
///
/// # Original (untabled)
/// - Address: `0x80732AD0` (`d_basesNP`), 184 bytes.
pub unsafe fn ring_position_80732ad0(this: usize, index: u32, out: usize) {
    let index = index & 0xFFFF;
    let step = i32::from(read_u16(this + 0x446) as i16);
    let start = i32::from(read_u16(this + 0x448) as i16);
    let angle = i32::from(step.wrapping_mul(index as i32) as i16).wrapping_add(start) as u16;
    let scale = read_f32(platform::rel(0x807C_D7A0usize));
    let cosine = cos_idx(mul(scale, f32::from(angle)));
    let radius = read_f32(this + 0x454);
    let x = read_f32(this + 0xAC);
    write_f32(out, add(x, mul(radius, cosine)));
    let scale = read_f32(platform::rel(0x807C_D7A0usize));
    let sine = sin_idx(mul(scale, f32::from(angle)));
    let radius = read_f32(this + 0x454);
    let y = read_f32(this + 0xB0);
    write_f32(out + 4, add(y, mul(radius, sine)));
}

/// Collision flags at a point (`0x80070BA0`).
unsafe fn tile_flags(x: f32, y: f32) -> u32 {
    platform::guest_fn!(0x8007_0BA0, fn(u32, f32, f32) -> u32)(0, x, y)
}

/// Counts the free tiles upwards and stores the length in pixels.
///
/// # Original (untabled)
/// - Address: `0x807354C0` (`d_basesNP`), 284 bytes.
pub unsafe fn measure_up_807354c0(this: usize) {
    let constants = platform::rel(0x807C_D8E8usize);
    let settings = read_u32(this + 4);
    let x = read_f32(this + 0xAC);
    let half = read_f32(constants + 0xC);
    let rise = read_f32(constants + 0x10);
    let limit = ((settings >> 16) & 0xFF) as i32;
    let y = read_f32(this + 0xB0);
    let left = sub(x, half);
    let right = add(half, x);
    let step = read_f32(constants + 4);
    let mut height = add(rise, y);
    let mut count = 0i32;
    while count < limit {
        let first = tile_flags(left, height);
        let second = tile_flags(right, height);
        if first & 1 != 0 && second & 1 != 0 {
            break;
        }
        height = add(height, step);
        count += 1;
    }
    let bias = read_f64(constants + 0x18);
    let tile = read_f32(constants + 4);
    let tiles = int_to_float(count as u32 ^ 0x8000_0000, bias);
    write_f32(this + 0x64C, mul(tile, tiles));
}

/// Places the tile whose number is in `table` (indexed by the actor's type).
unsafe fn place_tile(this: usize, table: usize, x: u32, y: u32) {
    let kind = read_u32(this + 0x63C) as usize;
    let tile = read_u32(table.wrapping_add(kind.wrapping_mul(4)));
    let manager = read_u32(0x8042_9DD0);
    call5(
        0x8007_7860,
        manager,
        x & 0xFFFF,
        y & 0xFFFF,
        0,
        tile & 0xFFFF,
    );
}

/// Shared body of the two upward tile writers; `tables` is the offset of their six tile tables.
unsafe fn write_tiles_up(this: usize, tables: usize) {
    let constants = platform::rel(0x807C_D8E8usize);
    let half = read_f32(constants + 0x10);
    let zero = read_f32(constants + 8);
    let own_x = read_f32(this + 0xAC);
    let own_y = read_f32(this + 0xB0);
    let length = read_f32(this + 0x648);
    let x = sub(own_x, half);
    let mut y = add(half, own_y);
    // At the edge only the first row is written.
    let mut only_first = false;
    let (first, second) = if zero == length {
        (tables, tables + 12)
    } else if read_f32(this + 0x644) == length {
        let check = platform::guest_fn!(0x8007_0BF0, fn(u32, f32, f32) -> u32);
        if check(0, x, y) & 0xFF != 4 {
            return;
        }
        only_first = true;
        (tables, tables + 12)
    } else {
        (tables + 24, tables + 36)
    };
    let left_x = fctiwz(x);
    let row = fctiwz(-y);
    place_tile(this, constants + first, left_x, row);
    let tile = read_f32(constants + 4);
    let right_x = fctiwz(add(tile, x));
    place_tile(this, constants + second, right_x, fctiwz(-y));
    if only_first {
        return;
    }
    let tile = read_f32(constants + 4);
    let left_x = fctiwz(x);
    let right_x = fctiwz(add(tile, x));
    loop {
        let top = read_f32(this + 0x550);
        let span = read_f32(this + 0x644);
        if !(y < sub(add(top, span), tile)) {
            break;
        }
        y = add(y, tile);
        place_tile(this, constants + tables + 48, left_x, fctiwz(-y));
        place_tile(this, constants + tables + 60, right_x, fctiwz(-y));
    }
}

/// Writes the two-tile-wide column of tiles upwards.
///
/// # Original (untabled)
/// - Address: `0x807355E0` (`d_basesNP`), 844 bytes.
pub unsafe fn write_tiles_up_807355e0(this: usize) {
    write_tiles_up(this, 32);
}

/// Writes the other set of two-tile-wide tiles upwards.
///
/// # Original (untabled)
/// - Address: `0x80735930` (`d_basesNP`), 844 bytes.
pub unsafe fn write_tiles_up_80735930(this: usize) {
    write_tiles_up(this, 104);
}

/// Counts the free tiles sideways and stores the length in pixels.
///
/// # Original (untabled)
/// - Address: `0x80735EC0` (`d_basesNP`), 284 bytes.
pub unsafe fn measure_right_80735ec0(this: usize) {
    let constants = platform::rel(0x807C_D998usize);
    let settings = read_u32(this + 4);
    let y = read_f32(this + 0xB0);
    let half = read_f32(constants + 0xC);
    let reach = read_f32(constants + 0x10);
    let limit = ((settings >> 16) & 0xFF) as i32;
    let x = read_f32(this + 0xAC);
    let upper = add(half, y);
    let lower = sub(y, half);
    let step = read_f32(constants + 4);
    let mut across = add(reach, x);
    let mut count = 0i32;
    while count < limit {
        let first = tile_flags(across, upper);
        let second = tile_flags(across, lower);
        if first & 1 != 0 && second & 1 != 0 {
            break;
        }
        across = add(across, step);
        count += 1;
    }
    let bias = read_f64(constants + 0x18);
    let tile = read_f32(constants + 4);
    let tiles = int_to_float(count as u32 ^ 0x8000_0000, bias);
    write_f32(this + 0x64C, mul(tile, tiles));
}

/// Writes the two-tile-high row of tiles sideways.
///
/// # Original (untabled)
/// - Address: `0x80735FE0` (`d_basesNP`), 840 bytes.
pub unsafe fn write_tiles_right_80735fe0(this: usize) {
    let constants = platform::rel(0x807C_D998usize);
    let half = read_f32(constants + 0x10);
    let zero = read_f32(constants);
    let own_x = read_f32(this + 0xAC);
    let own_y = read_f32(this + 0xB0);
    let length = read_f32(this + 0x648);
    let mut x = add(half, own_x);
    let y = add(half, own_y);
    // At the edge only the first column is written.
    let mut only_first = false;
    let (first, second) = if zero == length {
        (32, 44)
    } else if read_f32(this + 0x644) == length {
        let check = platform::guest_fn!(0x8007_0BF0, fn(u32, f32, f32) -> u32);
        if check(0, x, y) & 0xFF != 0xC {
            return;
        }
        only_first = true;
        (32, 44)
    } else {
        (56, 68)
    };
    place_tile(this, constants + first, fctiwz(x), fctiwz(-y));
    let tile = read_f32(constants + 4);
    place_tile(this, constants + second, fctiwz(x), fctiwz(add(tile, -y)));
    if only_first {
        return;
    }
    let tile = read_f32(constants + 4);
    let upper = fctiwz(-y);
    let lower = fctiwz(add(tile, -y));
    loop {
        let end = read_f32(this + 0x54C);
        let span = read_f32(this + 0x644);
        if !(x < sub(add(end, span), tile)) {
            break;
        }
        x = add(x, tile);
        place_tile(this, constants + 80, fctiwz(x), upper);
        place_tile(this, constants + 92, fctiwz(x), lower);
    }
}
