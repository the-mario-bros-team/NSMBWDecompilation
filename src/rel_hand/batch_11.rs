//! `d_en_bossNP` functions with loops and shared tails, written by hand from the listings (batch 11).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::rel_fill::fctiwz;

/// The big-endian double at `addr`.
unsafe fn read_f64(addr: usize) -> f64 {
    let high = read_u32(addr);
    let low = read_u32(addr + 4);
    f64::from_bits((u64::from(high) << 32) | u64::from(low))
}

/// The method in slot `slot` of the vtable whose pointer is stored at `vtable_at`.
unsafe fn method(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32((vtable as u32).wrapping_add(slot as u32) as usize) as usize
}

/// Walks the float at `this + acc` by a growing step (`this + 0x11C` per pass) until the step
/// passes `limit`; the sign of the float at `this + probe` picks the direction on every pass.
unsafe fn accumulate_until_limit(this: usize, probe: usize, acc: usize, limit: f32) {
    let mut speed = read_f32(this + probe);
    loop {
        if read_f32(this + probe) > limit {
            let step = read_f32(this + 0x11C);
            let value = read_f32(this + acc);
            speed = fsubs(f64::from(speed), f64::from(step));
            write_f32(this + acc, fsubs(f64::from(value), f64::from(speed)));
            if speed < limit {
                break;
            }
        } else {
            let step = read_f32(this + 0x11C);
            let value = read_f32(this + acc);
            speed = fadds(f64::from(speed), f64::from(step));
            write_f32(this + acc, fsubs(f64::from(value), f64::from(speed)));
            if speed > limit {
                break;
            }
        }
    }
}

/// State routine at `+0x540`: stops the players near the actor, plays the paired animations and
/// advances the state once the timer at `+0x624` has run out.
///
/// # Original (untabled)
/// - Address: `0x80C2D450` (`d_en_bossNP`), 1632 bytes.
pub unsafe fn run_intro_states_80c2d450(this: usize) {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let state = read_u32(this + 0x540);

    // Every state starts with the same two virtual calls.
    call1(method(this + 0x548, 0x1C), (this + 0x548) as u32);
    call1(method(this + 0x5C0, 0x14), (this + 0x5C0) as u32);

    let load_model = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let load_anim = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let strings = |offset: u32| platform::rel(0x80C6_33E0u32 + offset);
    let constant = |offset: usize| read_f32(platform::rel(0x80C5_7EC0usize + offset));

    // Looks up resource `name`, then binds it to both animations with the given settings.
    let play = |name: u32, slot: usize, blend: usize, rate: usize, mode: u32| {
        // Stores the resource and loads the settings. A blend and rate that are one constant are
        // loaded once, before the store; two constants are loaded after it.
        let settings = |at: usize, resource: u32| {
            if blend == rate {
                let value = constant(blend);
                write_u32(stack + at, resource);
                (value, value)
            } else {
                write_u32(stack + at, resource);
                (constant(blend), constant(rate))
            }
        };
        let first = call2(0x8023_A0B0, (this + 0x544) as u32, strings(name));
        let (f1, f2) = settings(slot, first);
        load_model((this + 0x548) as u32, (this + 0x588) as u32, (stack + slot) as u32, mode, f1, f2);
        let second = call2(0x8023_A200, (this + 0x544) as u32, strings(name));
        let (f1, f2) = settings(slot - 4, second);
        load_anim((this + 0x548) as u32, (this + 0x5C0) as u32, (stack + slot - 4) as u32, mode, 0, f1, f2);
    };

    // Pushes away every player still on the wrong side of the actor.
    let sweep_players = |buffer: usize, from_right: bool| {
        for player in 0..4u32 {
            if u32::from(read_u8(0x8042_9CA8)) & (1u32 << player) == 0 {
                continue;
            }
            let actor = call1(0x8005_F900, player);
            call2(0x8006_CED0, buffer as u32, actor);
            let x = read_f32(buffer);
            let own_x = read_f32(this + 0xAC);
            let beyond = if from_right { x >= own_x } else { x <= own_x };
            if !beyond {
                call2(0x8005_2170, actor, 173);
            }
        }
    };

    if state == 0 {
        let raw = read_u16(platform::rel(0x80C6_34DEusize)) as i16 as u32;
        write_u32(stack + 0x34, raw);
        let ratio = platform::guest_fn!(platform::rel(0x80C2_5CB0usize), fn(u32, u32, u32) -> f32)((this + 0x624) as u32, strings(156), (stack + 0x34) as u32);
        let angle = read_u16(platform::rel(0x80C6_34DCusize)) as i16 as i32;
        write_u16(stack + 6, 0);
        write_u16(stack + 4, angle.wrapping_neg() as u16);
        let turned = platform::guest_fn!(platform::rel(0x80C2_3940usize), fn(u32, u32, f32) -> u32)((stack + 6) as u32, (stack + 4) as u32, ratio);
        write_u16(this + 0x102, turned as u16);
        let count = read_u32(this + 0x624) as i32;
        let limit = read_u32(stack + 0x34) as i32;
        if count < limit {
            return;
        }
        write_u16(this + 0x102, read_u16(stack + 4));
        sweep_players(stack + 0x44, true);
        write_u32(this + 0x624, 0xFFFF_FFFF);
        write_u32(this + 0x540, 1);
    } else if state == 3 {
        let limit = (read_u16(platform::rel(0x80C6_34DEusize)) as i16 as i32) << 1;
        write_u32(stack + 0x18, limit as u32);
        let ratio = platform::guest_fn!(platform::rel(0x80C2_5CB0usize), fn(u32, u32, u32) -> f32)((this + 0x624) as u32, strings(160), (stack + 0x18) as u32);
        let angle = read_u16(platform::rel(0x80C6_34DCusize)) as i16 as i32;
        write_u16(stack, angle as u16);
        write_u16(stack + 2, angle.wrapping_neg() as u16);
        let turned = platform::guest_fn!(platform::rel(0x80C2_3940usize), fn(u32, u32, f32) -> u32)((stack + 2) as u32, stack as u32, ratio);
        let count = read_u32(this + 0x624) as i32;
        write_u16(this + 0x102, turned as u16);
        if count < limit {
            return;
        }
        write_u16(this + 0x102, read_u16(stack));
        sweep_players(stack + 0x38, false);
        write_u32(this + 0x624, 0xFFFF_FFFF);
        write_u32(this + 0x540, 4);
    } else if state == 1 || state == 4 {
        let count = read_u32(this + 0x624) as i32;
        let limit = read_u32(platform::rel(0x80C6_34E0usize)) as i32;
        if count < limit {
            return;
        }
        play(164, if state == 1 { 0x30 } else { 0x14 }, 0x10, 0x4, 1);
        write_u32(this + 0x624, 0xFFFF_FFFF);
        write_u32(this + 0x540, if state == 1 { 2 } else { 5 });
    } else if state == 2 || state == 5 {
        let limit = read_u32(platform::rel(0x80C6_34E4usize)) as i32;
        if call1(0x8016_9020, (this + 0x588) as u32) == 0 {
            return;
        }
        if call2(0x8016_6F20, (this + 0x5C0) as u32, 0) == 0 {
            return;
        }
        if (read_u32(this + 0x624) as i32) < limit {
            return;
        }
        if state == 5 {
            play(184, 0xC, 0x4, 0x4, 1);
            write_u32(this + 0x624, 0xFFFF_FFFF);
            write_u32(this + 0x540, 7);
            return;
        }
        let players = u32::from(read_u8(0x8042_9CA8));
        let count = (0..4).filter(|bit| players & (1u32 << bit) != 0).count();
        if count <= 1 {
            play(172, 0x28, 0x4, 0x4, 1);
            write_u32(this + 0x624, 0xFFFF_FFFF);
            write_u32(this + 0x540, 7);
        } else {
            play(144, 0x20, 0x0, 0x4, 0);
            write_u32(this + 0x624, 0xFFFF_FFFF);
            write_u32(this + 0x540, 3);
        }
    }
}

/// Sets up the animation, hits every actor of profile 390 through slot `+0xD4` and plays a sound.
///
/// # Original (untabled)
/// - Address: `0x80C31290` (`d_en_bossNP`), 244 bytes.
pub unsafe fn start_and_notify_390_80c31290(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let resource = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_4180u32));
    write_u32(stack, resource);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let value = read_f32(platform::rel(0x80C5_80C0usize));
    let set_animation = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    set_animation((this + 0x604) as u32, (this + 0x644) as u32, value);
    let rate = read_f32(platform::rel(0x80C5_8098usize));
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    set_rate((this + 0x644) as u32, rate);
    let mut actor = call2(0x8016_2D50, 390, 0);
    while actor != 0 {
        let target = method(actor as usize + 0x60, 0xD4);
        call2(target, actor, platform::rel(0x8082_F0D0u32));
        actor = call2(0x8016_2D50, 390, actor);
    }
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0x788) as u32);
    call4(0x8019_7BF0, (this + 0x544) as u32, 1441, (stack + 8) as u32, 0);
    write_u32(this + 0x7AC, 1);
}

/// State routine at `+0x360`: four animation stages ending in the slot `+0xD4` call.
///
/// # Original (untabled)
/// - Address: `0x80C33E60` (`d_en_bossNP`), 712 bytes.
pub unsafe fn run_landing_states_80c33e60(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let gravity_at = platform::rel(0x80C5_81D8usize);
    let set_animation = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    // Looks up resource `name` and starts it with the common blend and rate.
    let play = |name: u32, slot: usize, mode: u32| {
        let resource = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(name));
        write_u32(stack + slot, resource);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + slot) as u32, mode);
        let blend = read_f32(platform::rel(0x80C5_81F8usize));
        set_animation((this + 0x604) as u32, (this + 0x644) as u32, blend);
        let rate = read_f32(platform::rel(0x80C5_81FCusize));
        set_rate((this + 0x644) as u32, rate);
    };
    // Raises the speed at `+0xEC` to the floor value.
    let clamp = || {
        let speed = read_f32(this + 0xEC);
        let floor = read_f32(gravity_at);
        if speed < floor {
            write_f32(this + 0xEC, floor);
        }
    };

    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
            let speed = read_f32(this + 0xEC);
            let floor = read_f32(gravity_at);
            if speed > floor {
                play(0x80C6_4A38, 8, 1);
                call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1443, 0);
                call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1262, 0);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            call1(0x8009_C860, this as u32);
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                play(0x80C6_4A48, 4, 1);
                clamp();
                call1(0x8009_C810, this as u32);
                call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1444, 0);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
            if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
                play(0x80C6_4998, 0, 0);
                let state = read_u32(this + 0x360);
                write_u16(this + 0x500, 15);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        4 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
            if read_u16(this + 0x500) == 0 {
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C6_F6B0u32));
            }
        }
        _ => {}
    }
}

/// Starts the jump: picks one of four arcs from how far across its range the actor is.
///
/// # Original (untabled)
/// - Address: `0x80C36720` (`d_en_bossNP`), 480 bytes.
pub unsafe fn start_jump_by_position_80c36720(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let constant = |offset: usize| read_f32(platform::rel(0x80C5_8288usize + offset));
    let info = read_u32(this + 0x754) as usize;
    if read_u32(info) != 0 {
        let name = read_u32(info + 0xC);
        let resource = call2(0x8023_A0B0, (this + 0x600) as u32, name);
        write_u32(stack, resource);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let blend = constant(0xC0);
        let set_animation = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        set_animation((this + 0x604) as u32, (this + 0x644) as u32, blend);
        let rate = constant(0xBC);
        let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        set_rate((this + 0x644) as u32, rate);
    }
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let first = base_x();
    let left = fadds(f64::from(read_f32(this + 0x840)), f64::from(first));
    let second = base_x();
    let right_offset = read_f32(this + 0x844);
    let x = read_f32(this + 0xAC);
    let right = fadds(f64::from(right_offset), f64::from(second));
    let limit = constant(0xBC);
    let from_left = fsubs(f64::from(left), f64::from(x)).abs();
    let width = fsubs(f64::from(left), f64::from(right)).abs();
    let mut ratio = (f64::from(from_left) / f64::from(width)) as f32;
    if ratio >= limit {
        ratio = limit;
    }
    let zero = constant(0xC0);
    let z_speed = constant(0x168);
    write_f32(this + 0xB4, z_speed);
    let index: usize = if ratio >= zero && ratio < constant(0x16C) {
        0
    } else if ratio >= constant(0x16C) && ratio < constant(0x170) {
        1
    } else if ratio >= constant(0x170) && ratio < constant(0x174) {
        2
    } else {
        3
    };
    let a = constant(344 + index * 4);
    let c = constant(328 + index * 4);
    let b = constant(312 + index * 4);
    let d = constant(0xC0);
    write_f32(this + 0x114, a);
    write_f32(this + 0xE8, b);
    write_f32(this + 0xEC, c);
    write_f32(this + 0xF0, d);
    call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1320, 0);
    call1(method(this + 0x60, 0x528), this as u32);
    call1(method(this + 0x60, 0x588), this as u32);
    write_u16(this + 0x500, 20);
    write_u32(this + 0x360, 1);
}

/// Works out the sway range around the start point and prepares both sweep curves.
///
/// # Original (untabled)
/// - Address: `0x80C369D0` (`d_en_bossNP`), 556 bytes.
pub unsafe fn init_sway_range_80c369d0(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_D9D0, this as u32);
    let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, facing as u8);
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let base = base_x();
    let value = platform::guest_fn!(method(this + 0x60, 0x630), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xE7C, value);
    let value = platform::guest_fn!(method(this + 0x60, 0x62C), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xE8C, fadds(f64::from(base), f64::from(value)));
    let value = platform::guest_fn!(method(this + 0x60, 0x630), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xE80, -value);
    let value = platform::guest_fn!(method(this + 0x60, 0x62C), fn(u32) -> f32)(this as u32);
    let side = read_u8(this + 0x348);
    let sign = read_u8(0x8042_C1A0 + usize::from(side)) as i8;
    let other_end = fsubs(f64::from(base), f64::from(value));
    write_f32(this + 0xE90, other_end);
    // The sign converted to a float through the frame.
    let bias = read_f64(platform::rel(0x80C5_83A0usize));
    write_u32(stack + 4, i32::from(sign) as u32 ^ 0x8000_0000);
    let end = read_f32(this + usize::from(side) * 4 + 0xE8C);
    write_u32(stack, 0x4330_0000);
    let x = read_f32(this + 0xAC);
    let sign = fsubs(read_f64(stack), bias);
    let distance = fsubs(f64::from(end), f64::from(x));
    let zero = read_f32(platform::rel(0x80C5_8348usize));
    if (f64::from(sign) * f64::from(distance)) as f32 <= zero {
        write_u8(this + 0x348, side ^ 1);
    }
    let side = usize::from(read_u8(this + 0x348));
    let step = read_f32(platform::rel(0x80C5_8404usize));
    let limit = read_f32(platform::rel(0x80C5_8348usize));
    let speed = read_f32(this + side * 4 + 0xE7C);
    write_f32(this + 0xF4, speed);
    write_f32(this + 0xE8, limit);
    write_f32(this + 0x11C, step);
    let start = read_f32(this + 0xE8C);
    write_f32(this + 0xE84, start);
    accumulate_until_limit(this, 0xE7C, 0xE84, limit);
    let start = read_f32(this + 0xE90);
    write_f32(this + 0xE88, start);
    accumulate_until_limit(this, 0xE80, 0xE88, limit);
    let time = read_u16(platform::rel(0x80C6_5464usize));
    write_u16(this + 0x500, time);
    write_u32(this + 0x360, 1);
}

/// Per-frame step of the sway: turns around at each end and leaves when the timer runs out.
///
/// # Original (untabled)
/// - Address: `0x80C36C10` (`d_en_bossNP`), 500 bytes.
pub unsafe fn run_sway_states_80c36c10(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let zero = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, zero);
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let angle = read_u16(this + 0x102) as i16 as i32;
    let turn = read_u16(this + 0xAC0) as i16 as i32;
    write_u16(this + 0x102, angle.wrapping_add(turn) as u16);
    call1(method(this + 0x60, 0x570), this as u32);
    call1(method(this + 0x60, 0x544), this as u32);
    call1(method(this + 0x60, 0x548), this as u32);
    match read_u32(this + 0x360) {
        1 => {
            call3(0x8015_F4F0, (this + 0x104) as u32, 0, 128);
            if read_u8(this + 0x348) == 0 {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xE84);
                if x >= end {
                    let speed = read_f32(this + 0xE80);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            } else {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xE88);
                if x <= end {
                    let speed = read_f32(this + 0xE7C);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            }
            if read_u16(this + 0x500) == 0 {
                write_u32(this + 0x360, 3);
            }
        }
        2 => {
            let side = usize::from(read_u8(this + 0x348));
            let target = read_u16(platform::rel(0x80C5_8408usize) + side * 2) as i16 as u32;
            call3(0x8015_F4F0, (this + 0x104) as u32, target, 128);
            let side = read_u8(this + 0x348);
            let speed = read_f32(this + 0xE8);
            let zero = read_f32(platform::rel(0x80C5_8348usize));
            let stopped = if side == 0 { speed < zero } else { speed > zero };
            if stopped {
                write_u8(this + 0x348, side ^ 1);
                write_u32(this + 0x360, 1);
            }
        }
        3 => {
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C6_F9ACu32));
        }
        _ => {}
    }
}

/// Sends the slot `+0xD4` call to every profile 264 actor whose slot `+0x28` object passes a test.
///
/// # Original (untabled)
/// - Address: `0x80C38280` (`d_en_bossNP`), 180 bytes.
pub unsafe fn notify_profile_264_80c38280(this: usize) {
    call1(0x800A_9F70, this as u32);
    let mut actor = call2(0x8016_2D50, 264, 0);
    while actor != 0 {
        let base = actor as usize;
        let object = call1(method(base + 0x394, 0x28), (base + 0x394) as u32);
        let test = method(object as usize, 0x18);
        if call2(test, object, platform::rel(0x8082_C4FCu32)) != 0 {
            call2(method(base + 0x60, 0xD4), actor, platform::rel(0x8082_C4BCu32));
        }
        actor = call2(0x8016_2D50, 264, actor);
    }
}

/// Returns 1 when the actor has reached the margin before the end it is heading for.
///
/// # Original (untabled)
/// - Address: `0x80C394A0` (`d_en_bossNP`), 168 bytes.
pub unsafe fn is_near_range_end_80c394a0(this: usize) -> u32 {
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let first = base_x();
    let left = fadds(f64::from(read_f32(this + 0x840)), f64::from(first));
    let second = base_x();
    let right_offset = read_f32(this + 0x844);
    let side = read_u8(this + 0x348);
    let right = fadds(f64::from(right_offset), f64::from(second));
    let x = read_f32(this + 0xAC);
    let margin = read_f32(platform::rel(0x80C5_85F8usize));
    let reached = if side == 0 {
        x >= fsubs(f64::from(left), f64::from(margin))
    } else {
        x <= fadds(f64::from(margin), f64::from(right))
    };
    u32::from(reached)
}

/// Turns around and sets the deceleration from the current speed and a frame count.
///
/// # Original (untabled)
/// - Address: `0x80C39C00` (`d_en_bossNP`), 196 bytes.
pub unsafe fn start_turn_around_80c39c00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let mut frames: i32 = 80;
    let tuned = read_u16(platform::rel(0x80C6_62C6usize)) as i16 as i32;
    if tuned > 0 {
        frames = tuned;
    }
    let speed = read_f32(this + 0xE8);
    let magnitude = speed.abs();
    // The frame count converted to a float through the frame.
    write_u32(stack + 4, frames as u32 ^ 0x8000_0000);
    write_u32(stack, 0x4330_0000);
    let bias = read_f64(platform::rel(0x80C5_85E0usize));
    let frames = fsubs(read_f64(stack), bias);
    let side = read_u8(this + 0x348);
    let zero = read_f32(platform::rel(0x80C5_859Cusize));
    write_u8(this + 0x348, side ^ 1);
    let per_frame = (f64::from(magnitude) / f64::from(frames)) as f32;
    write_f32(this + 0xF4, zero);
    write_u8(this + 0x678, 2);
    write_f32(this + 0x11C, per_frame);
    let divisor = read_f32(platform::rel(0x80C6_62B0usize));
    let scale = read_f32(platform::rel(0x80C6_6324usize));
    let ratio = ((f64::from(speed) / f64::from(divisor)) as f32).abs();
    write_f32(this + 0x11C, (f64::from(scale) * f64::from(ratio)) as f32);
    let result = call1(0x800A_A2A0, this as u32);
    write_u32(this + 0x764, result);
    result
}

/// Like the sway set-up at `0x80C369D0`, for the second sweep with its own tables and timer.
///
/// # Original (untabled)
/// - Address: `0x80C3A4A0` (`d_en_bossNP`), 528 bytes.
pub unsafe fn init_counted_sway_80c3a4a0(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_D9D0, this as u32);
    let count = platform::guest_fn!(method(this + 0x60, 0x664), fn(u32) -> f32)(this as u32);
    write_u32(stack, 0xFFF8_0000);
    write_u32(stack + 4, fctiwz(count));
    let count = read_u32(stack + 4);
    write_u32(this + 0xAC8, count);
    let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, facing as u8);
    let value = platform::guest_fn!(method(this + 0x60, 0x660), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xE94, value);
    let value = platform::guest_fn!(method(this + 0x60, 0x65C), fn(u32) -> f32)(this as u32);
    let centre = read_f32(this + 0xE84);
    write_f32(this + 0xEA4, fadds(f64::from(centre), f64::from(value)));
    let value = platform::guest_fn!(method(this + 0x60, 0x660), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xE98, -value);
    let value = platform::guest_fn!(method(this + 0x60, 0x65C), fn(u32) -> f32)(this as u32);
    let centre = read_f32(this + 0xE84);
    let side = usize::from(read_u8(this + 0x348));
    let other_end = fsubs(f64::from(centre), f64::from(value));
    let x = read_f32(this + 0xAC);
    let zero = read_f32(platform::rel(0x80C5_859Cusize));
    write_f32(this + 0xEA8, other_end);
    let end = read_f32(this + side * 4 + 0xEA4);
    let mut distance = fsubs(f64::from(end), f64::from(x));
    if !(distance > zero) {
        distance = -distance;
    }
    let near = read_f32(platform::rel(0x80C5_8598usize));
    if distance < near {
        let side = read_u8(this + 0x348);
        write_u8(this + 0x348, side ^ 1);
    }
    let side = usize::from(read_u8(this + 0x348));
    let limit = read_f32(platform::rel(0x80C5_859Cusize));
    let step = read_f32(platform::rel(0x80C5_8610usize));
    let speed = read_f32(this + side * 4 + 0xE94);
    write_f32(this + 0xF4, speed);
    write_f32(this + 0xE8, limit);
    write_f32(this + 0x11C, step);
    let start = read_f32(this + 0xEA4);
    write_f32(this + 0xE9C, start);
    accumulate_until_limit(this, 0xE94, 0xE9C, limit);
    let start = read_f32(this + 0xEA8);
    write_f32(this + 0xEA0, start);
    accumulate_until_limit(this, 0xE98, 0xEA0, limit);
    write_u32(this + 0x360, 1);
}

/// Per-frame step of the counted sway: each turn uses up one of the passes at `+0xAC8`.
///
/// # Original (untabled)
/// - Address: `0x80C3A6C0` (`d_en_bossNP`), 636 bytes.
pub unsafe fn run_counted_sway_80c3a6c0(this: usize) {
    let zero_at = platform::rel(0x80C5_859Cusize);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let speed = read_f32(this + 0xEC);
        let zero = read_f32(zero_at);
        if speed < zero {
            write_f32(this + 0xEC, zero);
        }
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let angle = read_u16(this + 0x102) as i16 as i32;
    let turn = read_u16(this + 0xAC0) as i16 as i32;
    write_u16(this + 0x102, angle.wrapping_add(turn) as u16);
    call1(method(this + 0x60, 0x570), this as u32);
    call1(method(this + 0x60, 0x544), this as u32);
    call1(method(this + 0x60, 0x548), this as u32);
    match read_u32(this + 0x360) {
        1 => {
            call3(0x8015_F4F0, (this + 0x104) as u32, 0, 128);
            if read_u8(this + 0x348) == 0 {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xE9C);
                if x >= end {
                    let speed = read_f32(this + 0xE98);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            } else {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xEA0);
                if x <= end {
                    let speed = read_f32(this + 0xE94);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            }
        }
        2 => {
            let side = usize::from(read_u8(this + 0x348));
            let target = read_u16(platform::rel(0x80C5_8614usize) + side * 2) as i16 as u32;
            call3(0x8015_F4F0, (this + 0x104) as u32, target, 128);
            let side = read_u8(this + 0x348);
            let speed = read_f32(this + 0xE8);
            let zero = read_f32(zero_at);
            let stopped = if side == 0 { speed < zero } else { speed > zero };
            if stopped {
                let passes = read_u32(this + 0xAC8);
                write_u8(this + 0x348, side ^ 1);
                write_u32(this + 0xAC8, passes.wrapping_sub(1));
                write_u32(this + 0x360, 1);
            }
            if read_u32(this + 0xAC8) as i32 <= 0 {
                write_u32(this + 0x360, 3);
            }
        }
        3 => {
            let reached = if read_u8(this + 0x348) == 0 {
                let margin = read_f32(platform::rel(0x80C5_85A4usize));
                let end = read_f32(this + 0xEA8);
                let x = read_f32(this + 0xAC);
                x >= fadds(f64::from(margin), f64::from(end))
            } else {
                let end = read_f32(this + 0xEA4);
                let margin = read_f32(platform::rel(0x80C5_85A4usize));
                let x = read_f32(this + 0xAC);
                x <= fsubs(f64::from(end), f64::from(margin))
            };
            if reached {
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C6_FC34u32));
            }
        }
        _ => {}
    }
}

/// State routine at `+0x360` for the dive: four animation stages with two shared trailing calls.
///
/// # Original (untabled)
/// - Address: `0x80C3AB00` (`d_en_bossNP`), 764 bytes.
pub unsafe fn run_dive_states_80c3ab00(this: usize) {
    let zero_at = platform::rel(0x80C5_859Cusize);
    let passed_frame = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    // Raises the speed at `+0xEC` to zero; returns whether it did.
    let clamp = || {
        let speed = read_f32(this + 0xEC);
        let zero = read_f32(zero_at);
        if speed < zero {
            write_f32(this + 0xEC, zero);
            true
        } else {
            false
        }
    };

    let frame = read_f32(platform::rel(0x80C5_8618usize));
    if passed_frame((this + 0x644) as u32, frame) != 0 {
        let speed = platform::guest_fn!(method(this + 0x60, 0x668), fn(u32) -> f32)(this as u32);
        write_f32(this + 0xEC, speed);
    }
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call1(method(this + 0x6D8, 0x1C), (this + 0x6D8) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if read_u32(this + 0x794) & 1 == 0 {
                let frame = platform::guest_fn!(method(this + 0x60, 0x504), fn(u32) -> f32)(this as u32);
                if passed_frame((this + 0x644) as u32, frame) != 0 {
                    let flags = read_u32(this + 0x794);
                    write_u32(this + 0x794, flags | 1);
                }
            }
            if read_u32(this + 0x794) & 2 != 0 {
                let frame = platform::guest_fn!(method(this + 0x60, 0x508), fn(u32) -> f32)(this as u32);
                if passed_frame((this + 0x644) as u32, frame) != 0 {
                    let flags = read_u32(this + 0x794);
                    write_u32(this + 0x794, flags & !2);
                }
            }
            if read_u32(this + 0x794) == 1 {
                call1(0x800A_A4F0, this as u32);
                write_u32(this + 0x360, 2);
            }
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
        }
        2 => {
            let frame = read_f32(platform::rel(0x80C5_85F8usize));
            if passed_frame((this + 0x644) as u32, frame) != 0 {
                let rate = read_f32(zero_at);
                set_rate((this + 0x644) as u32, rate);
                let object = call1(method(this + 0x60, 0x658), this as u32);
                let rate = read_f32(zero_at);
                set_rate(object.wrapping_add(1412), rate);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
        }
        3 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 && clamp() {
                let rate = read_f32(platform::rel(0x80C5_85A0usize));
                set_rate((this + 0x644) as u32, rate);
                let object = call1(method(this + 0x60, 0x658), this as u32);
                let rate = read_f32(platform::rel(0x80C5_85A0usize));
                set_rate(object.wrapping_add(1412), rate);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        4 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                clamp();
            }
            if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
                call1(method(this + 0x60, 0x4B0), this as u32);
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C6_FAF4u32));
            }
        }
        _ => {}
    }
    if call1(method(this + 0x60, 0x50C), this as u32) != 0 {
        call1(method(this + 0x60, 0x574), this as u32);
    }
    call1(method(this + 0x60, 0x590), this as u32);
}

/// Starts the second jump: picks one of four arcs from how far across its range the actor is.
///
/// # Original (untabled)
/// - Address: `0x80C3BA30` (`d_en_bossNP`), 488 bytes.
pub unsafe fn start_jump_by_position_80c3ba30(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let constant = |offset: usize| read_f32(platform::rel(0x80C5_84C0usize + offset));
    let info = read_u32(this + 0x754) as usize;
    if read_u32(info) != 0 {
        let name = read_u32(info + 0xC);
        let resource = call2(0x8023_A0B0, (this + 0x600) as u32, name);
        write_u32(stack, resource);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let blend = constant(0xDC);
        let set_animation = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        set_animation((this + 0x604) as u32, (this + 0x644) as u32, blend);
        let rate = constant(0xE0);
        let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        set_rate((this + 0x644) as u32, rate);
    }
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let first = base_x();
    let left = fadds(f64::from(read_f32(this + 0x840)), f64::from(first));
    let second = base_x();
    let right_offset = read_f32(this + 0x844);
    let x = read_f32(this + 0xAC);
    let right = fadds(f64::from(right_offset), f64::from(second));
    let limit = constant(0xE0);
    let from_left = fsubs(f64::from(left), f64::from(x)).abs();
    let width = fsubs(f64::from(left), f64::from(right)).abs();
    let mut ratio = (f64::from(from_left) / f64::from(width)) as f32;
    if ratio >= limit {
        ratio = limit;
    }
    let zero = constant(0xDC);
    let z_speed = constant(0x100);
    write_f32(this + 0xB4, z_speed);
    let index: usize = if ratio >= zero && ratio < constant(0x1A8) {
        0
    } else if ratio >= constant(0x1A8) && ratio < constant(0x1AC) {
        1
    } else if ratio >= constant(0x1AC) && ratio < constant(0x1B0) {
        2
    } else {
        3
    };
    call1(method(this + 0x60, 0x528), this as u32);
    let a = constant(408 + index * 4);
    let c = constant(392 + index * 4);
    let b = constant(376 + index * 4);
    let d = constant(0xDC);
    write_u16(this + 0x500, 20);
    write_f32(this + 0x114, a);
    write_f32(this + 0xE8, b);
    write_f32(this + 0xEC, c);
    write_f32(this + 0xF0, d);
    call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1354, 0);
    call1(method(this + 0x60, 0x588), this as u32);
    write_u32(this + 0x360, 1);
}

/// For a node with the expected name, offsets the matrix translation by the actor's two angles.
///
/// # Original (untabled)
/// - Address: `0x80C3BCF0` (`d_en_bossNP`), 272 bytes.
pub unsafe fn shift_node_by_angles_80c3bcf0(this: usize, _arg4: u32, matrix: u32, node: u32) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, node, _arg4);
    let name_offset = read_u32(data as usize + 8);
    let name = if name_offset != 0 { data.wrapping_add(name_offset) } else { 0 };
    if call2(0x802E_1AB4, name, platform::rel(0x80C6_63D8u32)) != 0 {
        return;
    }
    let actor = read_u32(this + 4) as usize;
    write_u32(stack + 0x10, 0x4330_0000);
    let angle_790 = read_u16(actor + 0x790) as i16 as i32;
    let angle_eb8 = read_u16(actor + 0xEB8) as i16 as i32;
    // Both shifts are converted to floats through the frame.
    write_u32(stack + 0x18, 0x4330_0000);
    let bias = read_f64(platform::rel(0x80C5_85E0usize));
    write_u32(stack + 0x14, (angle_790 * 90 / 16384) as u32 ^ 0x8000_0000);
    let shift_y = read_f64(stack + 0x10);
    write_u32(stack + 0x1C, (angle_eb8 * 90 / 16384) as u32 ^ 0x8000_0000);
    let shift_y = fsubs(shift_y, bias);
    let shift_x = fsubs(read_f64(stack + 0x18), bias);
    call2(0x8024_1710, matrix, stack as u32);
    let y = read_f32(stack + 8);
    let x = read_f32(stack + 4);
    let y = fadds(f64::from(y), f64::from(shift_y));
    let x = fadds(f64::from(x), f64::from(shift_x));
    write_f32(stack + 8, y);
    write_f32(stack + 4, x);
    call2(0x8024_1AA0, matrix, stack as u32);
}

/// Static initializer: fills the parameter tables, then builds 22 state objects.
///
/// # Original (untabled)
/// - Address: `0x80C3BE20` (`d_en_bossNP`), 4872 bytes.
pub unsafe fn init_static_tables_80c3be20() {
    // The original's frame of 0x380 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 222]);
    let stack = locals.as_mut_ptr() as usize;
    let bss = platform::rel(0x80C6_F9E8usize);
    let data = platform::rel(0x80C6_5F20usize);
    let constants = platform::rel(0x80C5_84C0usize);

    let guard = read_u8(bss + 0x580);
    let f4 = read_f32(constants + 0xE0);
    let f3 = read_f32(constants + 0x14C);
    let f2 = read_f32(constants + 0x13C);
    let f1 = read_f32(constants + 0x1D0);
    let f0 = read_f32(constants + 0x1D4);
    let ranges = data + 64;
    for (slot, offset, value) in [(0x38, 0x14, f3), (0x30, 0x1C, f2), (0x28, 0x24, f1), (0x20, 0x2C, f0)] {
        write_f32(stack + slot, f4);
        write_f32(stack + slot + 4, value);
        write_f32(ranges + offset, f4);
        write_f32(ranges + offset + 4, value);
    }
    write_u32(data + 0x318, 1145);
    let ids = data + 0x318;
    let values: [u32; 14] = [1146, 1147, 1148, 1097, 1149, 1136, 1139, 1141, 1142, 1097, 1143, 1097, 1097, 1097];
    for (index, value) in values.iter().enumerate() {
        write_u32(ids + 8 * (index + 1), *value);
    }

    if guard == 0 {
        let z = read_f32(constants + 0xDC);
        let pairs = data + 912;
        let a = read_f32(constants + 0x1B4);
        let b = read_f32(constants + 0x10C);
        let c = read_f32(constants + 0x1D8);
        let d = read_f32(constants + 0xE8);
        for (slot, offset, first, second) in [(0x18, 0x7C, z, c), (0x10, 0x84, a, b), (0x8, 0x8C, z, a), (0x0, 0x94, d, b)] {
            write_f32(stack + slot, first);
            write_f32(stack + slot + 4, second);
            write_f32(pairs + offset, first);
            write_f32(pairs + offset + 4, second);
        }
        write_u8(bss + 0x580, 1);
    }

    // (name offset in `data`, address of the function giving the last member), per object.
    let objects: [(usize, usize); 22] = [
        (3832, 0x80C3_7D60),
        (3868, 0x80C3_7D70),
        (3900, 0x80C3_7D80),
        (3936, 0x80C3_7D90),
        (3968, 0x80C3_D2B0),
        (4008, 0x80C3_D2A0),
        (4048, 0x80C3_D290),
        (4080, 0x80C3_D280),
        (4116, 0x80C3_D270),
        (4152, 0x80C3_7DA0),
        (4192, 0x80C3_D260),
        (4228, 0x80C3_D250),
        (4264, 0x80C3_D240),
        (4300, 0x80C3_D230),
        (4336, 0x80C3_D220),
        (4376, 0x80C3_D210),
        (4416, 0x80C3_D200),
        (4456, 0x80C3_7DB0),
        (4492, 0x80C3_7DC0),
        (4528, 0x80C3_D1F0),
        (4568, 0x80C3_7DD0),
        (4612, 0x80C3_7DE0),
    ];
    for (index, &(name, getter)) in objects.iter().enumerate() {
        // Three member-function descriptors of three words each, staged on the stack.
        let source = data + 0xBE0 + index * 0x24;
        let staged = stack + 0x334 - index * 0x24;
        let mut words = [0u32; 9];
        for (word, value) in words.iter_mut().enumerate() {
            *value = read_u32(source + word * 4);
        }
        for (word, value) in words.iter().enumerate() {
            write_u32(staged + word * 4, *value);
        }
        let last = platform::guest_fn!(platform::rel(getter), fn() -> u32)();
        let node = bss + index * 64;
        let object = node + 12;
        call2(0x8015_F7C0, object as u32, (data + name) as u32);
        for (slot, word) in [6usize, 7, 8, 3, 4, 5, 0, 1, 2].iter().enumerate() {
            words[slot] = read_u32(staged + word * 4);
        }
        for (slot, value) in words.iter().enumerate() {
            write_u32(object + 0xC + slot * 4, *value);
        }
        write_u32(object, platform::rel(0x80C6_7150u32));
        write_u32(object + 0x30, last);
        call3(platform::rel(0x80C0_0160usize), object as u32, platform::rel(0x80C3_D190u32), node as u32);
    }
}

/// Walking step: keeps facing the target, attacks when the timer runs out and reacts to the floor.
///
/// # Original (untabled)
/// - Address: `0x80C3EF10` (`d_en_bossNP`), 540 bytes.
pub unsafe fn run_walk_step_80c3ef10(this: usize) {
    let zero_at = platform::rel(0x80C5_8824usize);
    let interval_at = platform::rel(0x80C6_7568usize);
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    let timer = read_u32(this + 0xE78);
    write_u32(this + 0xE78, timer.wrapping_sub(1));
    if call1(platform::rel(0x80C3_E370usize), this as u32) == 0 {
        let zero = read_f32(zero_at);
        write_f32(this + 0xE8, zero);
        let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        let side = u32::from(read_u8(this + 0x348));
        if side != facing {
            let speed = read_f32(this + 0xF4);
            write_u8(this + 0x348, (side ^ 1) as u8);
            write_f32(this + 0xF4, -speed);
            let interval = read_u16(interval_at) as i16 as u32;
            write_u32(this + 0xE78, interval);
        }
    } else if read_u32(this + 0xE78) as i32 <= 0 {
        let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        let side = u32::from(read_u8(this + 0x348));
        if side != facing {
            let speed = read_f32(this + 0xF4);
            write_u8(this + 0x348, (side ^ 1) as u8);
            write_f32(this + 0xF4, -speed);
        }
        let interval = read_u16(interval_at) as i16 as u32;
        write_u32(this + 0xE78, interval);
    }
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x80C3_E1A0usize), this as u32);
    call1(method(this + 0x60, 0x52C), this as u32);
    if call2(0x8007_2CB0, (this + 0x1EC) as u32, 0) != 0 {
        let zero = read_f32(zero_at);
        write_f32(this + 0xE8, zero);
    }
    let value = call1(method(this + 0x60, 0x4C4), this as u32);
    call2(0x800A_A620, this as u32, value as i16 as u32);
    let base = read_f32(this + 0xE9C);
    let y = read_f32(this + 0xB0);
    let height = read_f32(platform::rel(0x80C6_7564usize));
    if y <= fadds(f64::from(base), f64::from(height)) {
        if read_u32(this + 0x848) as i32 <= 0 {
            if call2(platform::rel(0x80C3_E270usize), this as u32, (this + 0xE94) as u32) != 0 {
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_00BCu32));
            } else {
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_00FCu32));
            }
        } else {
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_003Cu32));
        }
        call1(method(this + 0x394, 0x1C), (this + 0x394) as u32);
    }
}

/// State routine at `+0x360`: waits to be hit, then counts down the recovery frames.
///
/// # Original (untabled)
/// - Address: `0x80C3FB50` (`d_en_bossNP`), 504 bytes.
pub unsafe fn run_recovery_states_80c3fb50(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call2(0x8016_6280, (this + 0x67C) as u32, 1);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let zero = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, zero);
    }
    let result = call1(0x800A_A2A0, this as u32);
    write_u32(this + 0x764, result);
    let may_leave = call1(method(this + 0x60, 0x480), this as u32);
    call1(0x800A_A400, this as u32);
    call1(method(this + 0x60, 0x578), this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if call1(0x800A_B650, this as u32) == 0 {
                return;
            }
            let attacker = call1(method(this + 0x60, 0x4CC), this as u32);
            write_u32(this + 0x770, attacker);
            let object = read_u32(this + 0x5F8);
            let test = method(object as usize, 0x14);
            if call1(test, object) != 0 && read_u32(this + 0x798) == 1 {
                let frames = call1(method(this + 0x60, 0x4A8), this as u32);
                write_u32(this + 0x768, frames as i16 as u32);
            } else {
                let frames = call1(method(this + 0x60, 0x4A4), this as u32) as i16;
                // Converted to a float, divided and truncated, all through the frame.
                write_u32(stack + 4, i32::from(frames) as u32 ^ 0x8000_0000);
                let rate = read_f32(this + 0xACC);
                write_u32(stack, 0x4330_0000);
                let bias = read_f64(platform::rel(0x80C5_8878usize));
                let frames = fsubs(read_f64(stack), bias);
                let quotient = (f64::from(frames) / f64::from(rate)) as f32;
                write_u32(stack + 8, 0xFFF8_0000);
                write_u32(stack + 12, fctiwz(quotient));
                let count = read_u32(stack + 12);
                write_u32(this + 0x768, count);
            }
            write_u32(this + 0x360, 2);
        }
        2 => {
            let mut attacker = read_u32(this + 0x770);
            if attacker != 0 {
                attacker = call1(0x8016_2D00, attacker);
            }
            call2(0x800A_A6A0, this as u32, attacker);
            let left = read_u32(this + 0x768).wrapping_sub(1);
            write_u32(this + 0x768, left);
            if left as i32 <= 0 && may_leave != 0 {
                call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_027Cu32));
            }
        }
        _ => {}
    }
}

/// Starts the third jump: picks one of four arcs from how far across its range the actor is.
///
/// # Original (untabled)
/// - Address: `0x80C40C50` (`d_en_bossNP`), 468 bytes.
pub unsafe fn start_jump_by_position_80c40c50(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let constant = |offset: usize| read_f32(platform::rel(0x80C5_8748usize + offset));
    let resource = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_7664u32));
    write_u32(stack, resource);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let blend = constant(0xDC);
    let set_animation = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    set_animation((this + 0x604) as u32, (this + 0x644) as u32, blend);
    let rate = constant(0xD8);
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    set_rate((this + 0x644) as u32, rate);
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let first = base_x();
    let left = fadds(f64::from(read_f32(this + 0x840)), f64::from(first));
    let second = base_x();
    let right_offset = read_f32(this + 0x844);
    let x = read_f32(this + 0xAC);
    let right = fadds(f64::from(right_offset), f64::from(second));
    let limit = constant(0xD8);
    let from_left = fsubs(f64::from(left), f64::from(x)).abs();
    let width = fsubs(f64::from(left), f64::from(right)).abs();
    let mut ratio = (f64::from(from_left) / f64::from(width)) as f32;
    if ratio >= limit {
        ratio = limit;
    }
    let zero = constant(0xDC);
    let z_speed = constant(0x198);
    write_f32(this + 0xB4, z_speed);
    let index: usize = if ratio >= zero && ratio < constant(0x19C) {
        0
    } else if ratio >= constant(0x19C) && ratio < constant(0x108) {
        1
    } else if ratio >= constant(0x108) && ratio < constant(0x1A0) {
        2
    } else {
        3
    };
    let a = constant(392 + index * 4);
    let c = constant(376 + index * 4);
    let b = constant(360 + index * 4);
    let d = constant(0xDC);
    write_u16(this + 0x500, 20);
    write_f32(this + 0x114, a);
    write_f32(this + 0xE8, b);
    write_f32(this + 0xEC, c);
    write_f32(this + 0xF0, d);
    call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1416, 0);
    call1(method(this + 0x60, 0x588), this as u32);
    call1(method(this + 0x60, 0x528), this as u32);
    write_u32(this + 0x360, 1);
}

/// Like the sway set-up at `0x80C369D0`, with this variant's slots, offsets and timer.
///
/// # Original (untabled)
/// - Address: `0x80C40F00` (`d_en_bossNP`), 556 bytes.
pub unsafe fn init_sway_range_80c40f00(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_D9D0, this as u32);
    let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, facing as u8);
    let base_x = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let base = base_x();
    let value = platform::guest_fn!(method(this + 0x60, 0x6A8), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xEA4, value);
    let value = platform::guest_fn!(method(this + 0x60, 0x6A4), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xEB4, fadds(f64::from(base), f64::from(value)));
    let value = platform::guest_fn!(method(this + 0x60, 0x6A8), fn(u32) -> f32)(this as u32);
    write_f32(this + 0xEA8, -value);
    let value = platform::guest_fn!(method(this + 0x60, 0x6A4), fn(u32) -> f32)(this as u32);
    let side = read_u8(this + 0x348);
    let sign = read_u8(0x8042_C1A0 + usize::from(side)) as i8;
    let other_end = fsubs(f64::from(base), f64::from(value));
    write_f32(this + 0xEB8, other_end);
    // The sign converted to a float through the frame.
    let bias = read_f64(platform::rel(0x80C5_8878usize));
    write_u32(stack + 4, i32::from(sign) as u32 ^ 0x8000_0000);
    let end = read_f32(this + usize::from(side) * 4 + 0xEB4);
    write_u32(stack, 0x4330_0000);
    let x = read_f32(this + 0xAC);
    let sign = fsubs(read_f64(stack), bias);
    let distance = fsubs(f64::from(end), f64::from(x));
    let zero = read_f32(platform::rel(0x80C5_8824usize));
    if (f64::from(sign) * f64::from(distance)) as f32 <= zero {
        write_u8(this + 0x348, side ^ 1);
    }
    let side = usize::from(read_u8(this + 0x348));
    let step = read_f32(platform::rel(0x80C5_8884usize));
    let limit = read_f32(platform::rel(0x80C5_8824usize));
    let speed = read_f32(this + side * 4 + 0xEA4);
    write_f32(this + 0xF4, speed);
    write_f32(this + 0xE8, limit);
    write_f32(this + 0x11C, step);
    let start = read_f32(this + 0xEB4);
    write_f32(this + 0xEAC, start);
    accumulate_until_limit(this, 0xEA4, 0xEAC, limit);
    let start = read_f32(this + 0xEB8);
    write_f32(this + 0xEB0, start);
    accumulate_until_limit(this, 0xEA8, 0xEB0, limit);
    let time = read_u16(platform::rel(0x80C6_75A8usize));
    write_u16(this + 0x500, time);
    write_u32(this + 0x360, 1);
}

/// Per-frame step of the sway set up at `0x80C40F00`.
///
/// # Original (untabled)
/// - Address: `0x80C41140` (`d_en_bossNP`), 500 bytes.
pub unsafe fn run_sway_states_80c41140(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let zero = read_f32(platform::rel(0x80C5_8824usize));
        write_f32(this + 0xEC, zero);
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let angle = read_u16(this + 0x102) as i16 as i32;
    let turn = read_u16(this + 0xAC0) as i16 as i32;
    write_u16(this + 0x102, angle.wrapping_add(turn) as u16);
    call1(method(this + 0x60, 0x570), this as u32);
    call1(method(this + 0x60, 0x544), this as u32);
    call1(method(this + 0x60, 0x548), this as u32);
    match read_u32(this + 0x360) {
        1 => {
            call3(0x8015_F4F0, (this + 0x104) as u32, 0, 128);
            if read_u8(this + 0x348) == 0 {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xEAC);
                if x >= end {
                    let speed = read_f32(this + 0xEA8);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            } else {
                let x = read_f32(this + 0xAC);
                let end = read_f32(this + 0xEB0);
                if x <= end {
                    let speed = read_f32(this + 0xEA4);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, speed);
                }
            }
            if read_u16(this + 0x500) == 0 {
                write_u32(this + 0x360, 3);
            }
        }
        2 => {
            let side = usize::from(read_u8(this + 0x348));
            let target = read_u16(platform::rel(0x80C5_88F0usize) + side * 2) as i16 as u32;
            call3(0x8015_F4F0, (this + 0x104) as u32, target, 128);
            let side = read_u8(this + 0x348);
            let speed = read_f32(this + 0xE8);
            let zero = read_f32(platform::rel(0x80C5_8824usize));
            let stopped = if side == 0 { speed < zero } else { speed > zero };
            if stopped {
                write_u8(this + 0x348, side ^ 1);
                write_u32(this + 0x360, 1);
            }
        }
        3 => {
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_04BCu32));
        }
        _ => {}
    }
}
