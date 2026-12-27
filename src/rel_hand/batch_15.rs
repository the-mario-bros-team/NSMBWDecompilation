//! `d_enemiesNP` functions written by hand from the listings (batch 15).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, read_f32, read_u16, read_u32, read_u8, write_f32,
    write_u16, write_u32, write_u8,
};

/// The method at `slot` of the vtable stored at `object + table`.
unsafe fn virtual_method(object: usize, table: usize, slot: usize) -> usize {
    let vtable = read_u32((object as u32).wrapping_add(table as u32) as usize) as usize;
    read_u32((vtable as u32).wrapping_add(slot as u32) as usize) as usize
}

/// Virtual `+0xD4` of the actor's vtable with a state id.
unsafe fn change_state(this: usize, state: u32) {
    let method = virtual_method(this, 0x60, 0xD4);
    call2(method, this as u32, state);
}

/// Asks the state manager at `+0x394` for its state id and compares it with `state`.
unsafe fn in_state(this: usize, state: u32) -> bool {
    let get = virtual_method(this, 0x394, 0x28);
    let current = call1(get, (this + 0x394) as u32);
    let compare = virtual_method(current as usize, 0, 0x14);
    call2(compare, current, state) != 0
}

/// Reads a signed halfword.
unsafe fn read_s16(addr: usize) -> i32 {
    read_u16(addr) as i16 as i32
}

/// `nw4r::math::SinFIdx`.
unsafe fn sin_fidx(index: f32) -> f32 {
    platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(index)
}

/// `PSMTXTrans`.
unsafe fn mtx_trans(mtx: usize, x: f32, y: f32, z: f32) {
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))(mtx as u32, x, y, z);
}

/// Advances two angles, moves, stretches the body by a sine wave and may change state.
///
/// # Original (untabled)
/// - Address: `0x80A7C4F0` (`d_enemiesNP`), 240 bytes.
pub unsafe fn pulse_scale_80a7c4f0(this: usize) {
    let data = platform::rel(0x80B2_DDF0usize);
    call1(platform::rel(0x80A7_9DF0usize), this as u32);
    let phase = read_s16(this + 0xE98);
    let angle = read_s16(this + 0x100);
    let next = phase + 4096;
    write_u16(this + 0xE98, next as u16);
    write_u16(this + 0x100, (angle + 768) as u16);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let value = read_f32(data + 0x38);
    platform::guest_fn!(0x8009_7170, fn(u32, u32, f32))(this as u32, (this + 172) as u32, value);
    call1(platform::rel(0x80A7_9630usize), (this + 0xE64) as u32);
    let step = read_f32(data + 0x34);
    let sine = sin_fidx((next as u16 as f32) * step);
    let amplitude = read_f32(data + 0x36C);
    let one = read_f32(data + 0x38);
    let wave = amplitude * sine;
    write_f32(this + 0x6AC, one + wave);
    write_f32(this + 0x6B0, one - wave);
    if (next as i16) >= 0 && phase < 0 {
        change_state(this, platform::rel(0x80B7_30E8u32));
    }
}

/// Advances the phase at `+0xE96` and stores its sine at `+0xE94`.
///
/// # Original (untabled)
/// - Address: `0x80A7C730` (`d_enemiesNP`), 160 bytes.
pub unsafe fn sway_angle_80a7c730(this: usize) {
    let data = platform::rel(0x80B2_DDF0usize);
    call1(platform::rel(0x80A7_9DF0usize), this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let value = read_f32(data + 0x38);
    platform::guest_fn!(0x8009_7170, fn(u32, u32, f32))(this as u32, (this + 172) as u32, value);
    call1(platform::rel(0x80A7_9630usize), (this + 0xE64) as u32);
    let phase = (read_s16(this + 0xE96) + 4096) as u32;
    write_u16(this + 0xE96, phase as u16);
    let step = read_f32(data + 0x34);
    let sine = sin_fidx((phase as u16 as f32) * step);
    let amplitude = read_f32(data + 0x374);
    write_u16(this + 0xE94, crate::rel_fill::fctiwz(amplitude * sine) as u16);
}

/// Sets up the fish: model, collision, ice status, speeds and first state.
///
/// # Original (untabled)
/// - Address: `0x80A81E80` (`d_enemiesNP`), 396 bytes.
pub unsafe fn create_80a81e80(this: usize) -> u32 {
    let data = platform::rel(0x80B2_E348usize);
    call1(platform::rel(0x80A8_2010usize), this as u32);
    let facing = call2(0x8009_6240, this as u32, (this + 172) as u32);
    let index = ((facing << 1) & 0x1FE) as usize;
    let scale = read_f32(data + 0x48);
    let size = read_f32(data + 0x4C);
    let angle = read_u16(data + 40 + index);
    write_u8(this + 0x348, facing as u8);
    write_u16(this + 0x102, angle);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0xD0, size);
    write_f32(this + 0xD4, size);
    write_f32(this + 0xD8, size);
    call3(0x8008_C3E0, (this + 328) as u32, this as u32, data as u32);
    call1(0x8008_C330, (this + 328) as u32);
    let ice = read_f32(data + 0x50);
    write_f32(this + 0x340, ice);
    write_f32(this + 0x344, ice);
    call4(0x800B_86F0, (this + 1156) as u32, 1, 1, 1);
    let direction = read_u8(this + 0x348) as usize;
    let settings = read_u32(this + 4);
    write_u8(this + 0x36D, 0);
    let speed = read_f32(data + 48 + direction * 4);
    write_f32(this + 0xE8, speed);
    write_f32(this + 0xF4, speed);
    if (settings >> 4) & 1 != 0 {
        let low = read_f32(data + 0x4C);
        let high = read_f32(data + 0x54);
        write_f32(this + 0x320, low);
        write_f32(this + 0x324, low);
        write_f32(this + 0x318, high);
        write_f32(this + 0x31C, high);
    } else {
        let low = read_f32(data + 0x4C);
        write_f32(this + 0x320, low);
        write_f32(this + 0x324, low);
    }
    let height = platform::guest_fn!(platform::rel(0x80A8_2B00usize), fn(u32) -> f32)(this as u32);
    let limit = read_f32(data + 0x5C);
    let offset = read_f32(data + 0x58);
    write_f32(this + 0x5E0, height);
    let lowered = height - offset;
    write_f32(this + 0x5E4, height);
    write_f32(this + 0xB0, lowered);
    write_f32(this + 0xB4, limit);
    let sample = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
    write_f32(this + 0x5DC, sample);
    let blend = read_f32(data + 0x4C);
    write_u8(this + 0x5D5, 2);
    platform::guest_fn!(platform::rel(0x80A8_2BB0usize), fn(u32, u32, u32, f32))(
        this as u32,
        platform::rel(0x80B4_DCBCu32),
        0,
        blend,
    );
    change_state(this, platform::rel(0x80B7_3578u32));
    let method = virtual_method(this, 0x394, 0x1C);
    call1(method, (this + 916) as u32);
    1
}

/// Per-frame update of the fish: water height, splashes, state changes and screen-out check.
///
/// # Original (untabled)
/// - Address: `0x80A82100` (`d_enemiesNP`), 284 bytes.
pub unsafe fn execute_80a82100(this: usize) -> u32 {
    let previous = read_f32(this + 0x5E0);
    write_f32(this + 0x5E4, previous);
    let height = platform::guest_fn!(platform::rel(0x80A8_2B00usize), fn(u32) -> f32)(this as u32);
    write_f32(this + 0x5E0, height);
    let method = virtual_method(this, 0x394, 0x10);
    call1(method, (this + 916) as u32);
    let crossing = call1(platform::rel(0x80A8_25F0usize), this as u32);
    if crossing != 0 {
        call2(platform::rel(0x80A8_26F0usize), this as u32, crossing);
    }
    if read_u8(this + 0x5D6) == 0 {
        let inside = call1(platform::rel(0x80A8_2840usize), this as u32);
        write_u8(this + 0x5D6, inside as u8);
        if inside & 0xFF != 0 && read_u8(this + 0x390) == 0 {
            change_state(this, platform::rel(0x80B7_35F8u32));
        }
    }
    let sample = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
    let frozen = read_u8(this + 0x390);
    write_f32(this + 0x5DC, sample);
    let check = frozen != 0 || in_state(this, 0x8035_8004) || read_u32(this + 0x5EC) != 0;
    if check {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Contact callback: pushes, flips or records the other actor.
///
/// # Original (untabled)
/// - Address: `0x80A84BA0` (`d_enemiesNP`), 336 bytes.
pub unsafe fn contact_80a84ba0(mine: usize, theirs: usize) {
    let data = platform::rel(0x80B2_E420usize);
    let other = read_u32(theirs + 4) as usize;
    let this = read_u32(mine + 4) as usize;
    let kind = read_u8(other + 0x38C);
    if kind == 3 {
        let profile = read_u16(other + 8);
        if profile == 0x3C {
            if read_u16(this + 0xDCA) == 0xB {
                return;
            }
            if read_u16(other + 0xDCA) == 0xB {
                return;
            }
            if read_u8(this + 0xDF4) == 0 && read_u8(other + 0xDF4) == 0 {
                let overlap = read_f32(mine + 0x84);
                let zero = read_f32(data + 0x94);
                let direction = read_f32(mine + 0x64);
                if overlap >= zero {
                    let factor = read_f32(data + 0x1BC);
                    let x = read_f32(this + 0xAC);
                    write_f32(this + 0xAC, x + factor * direction);
                }
            }
        } else if profile == 0x3B {
            write_u8(this + 0xDF9, 1);
            let zero = read_f32(data + 0x94);
            let overlap = read_f32(this + 0x1C4);
            let direction = read_f32(this + 0x1A4);
            if overlap < zero {
                let factor = read_f32(data + 0x1C0);
                let x = read_f32(this + 0xAC);
                write_f32(this + 0xAC, x + factor * direction);
                let speed = read_f32(this + 0xE8);
                write_f32(this + 0xE8, -speed);
            }
        }
    } else if kind == 1 || kind == 2 {
        if kind == 2 && read_u8(theirs + 0x2D) == 0xF {
            write_u32(this + 0xBEC, 0);
            return;
        }
        write_u8(this + 0xDF5, kind);
        let method = virtual_method(other, 0x60, 0x6C);
        let player = call1(method, other as u32) as usize;
        let number = read_u8(player);
        write_u8(this + 0xDFF, number);
        write_u32(this + 0xBEC, other as u32);
    }
}

/// Places the ten linked pieces on the actor and resets their scales and angles.
///
/// # Original (untabled)
/// - Address: `0x80A88AC0` (`d_enemiesNP`), 228 bytes.
pub unsafe fn reset_pieces_80a88ac0(this: usize) {
    let data = platform::rel(0x80B2_E420usize);
    let y_offset = read_f32(data + 0x2D0);
    let x_offset = read_f32(data + 0x18C);
    let scale = read_f32(data + 0x170);
    let mut angle = 0u32;
    for pair in 0..5usize {
        for half in 0..2usize {
            let piece = pair * 2 + half;
            let z = read_f32(this + 0xB4);
            let y = read_f32(this + 0xB0);
            let x = read_f32(this + 0xAC);
            write_f32(this + 0xC24 + piece * 12, x);
            write_f32(this + 0xC28 + piece * 12, x_offset + y);
            write_f32(this + 0xC2C + piece * 12, y_offset + z);
            write_f32(this + 0xC9C + piece * 12, scale);
            write_f32(this + 0xCA0 + piece * 12, scale);
            write_f32(this + 0xCA4 + piece * 12, scale);
            write_u16(this + 0xD14 + piece * 6, 0);
            write_u16(this + 0xD16 + piece * 6, 0);
            write_u16(this + 0xD18 + piece * 6, 0);
            write_u16(this + 0xDDC + piece * 2, angle as u16);
            angle = angle.wrapping_add(6553);
        }
    }
    let first = read_f32(data + 0x94);
    let second = read_f32(data + 0x2D4);
    write_f32(this + 0xD5C, first);
    write_f32(this + 0xD60, second);
    write_u8(this + 0xDF7, 1);
    write_u16(this + 0xDDA, 10);
}

/// Starts the item coming out: position, speeds and water handling.
///
/// # Original (untabled)
/// - Address: `0x80A88E20` (`d_enemiesNP`), 452 bytes.
pub unsafe fn start_item_80a88e20(this: usize) {
    let data = platform::rel(0x80B2_E420usize);
    let id = read_u32(this + 0x368);
    let parent = call1(0x8016_2D00, id) as usize;
    let method = virtual_method(parent, 0x60, 0x6C);
    let player = call1(method, parent as u32) as usize;
    let table = data + 728;
    let number = read_u8(player);
    write_u8(this + 0xE03, number);
    let direction = read_u8(this + 0x348) as usize;
    let parent_speed = read_f32(parent + 0xE8);
    let kind = read_u16(this + 0xDCA);
    let base = read_f32(table + direction * 4);
    let rise = read_f32(data + 0x170);
    let speed = base + parent_speed;
    if kind == 0xB {
        let a = read_f32(data + 0x264);
        let b = read_f32(data + 0x94);
        let c = read_f32(data + 0x1A8);
        let d = read_f32(data + 0x268);
        write_f32(this + 0x11C, a);
        write_f32(this + 0xF4, b);
        write_f32(this + 0xB4, c);
        write_f32(this + 0x114, d);
    } else {
        write_u8(this + 0xDF4, 0);
        let z = platform::guest_fn!(platform::rel(0x80A8_5D20usize), fn(u32) -> f32)(this as u32);
        let y = read_f32(this + 0xB0);
        let a = read_f32(data + 0x194);
        let b = read_f32(data + 0x190);
        let raised = y + rise;
        let c = read_f32(data + 0x94);
        write_f32(this + 0xB4, z);
        write_f32(this + 0xB0, raised);
        write_f32(this + 0x114, a);
        write_f32(this + 0xF4, rise);
        write_f32(this + 0xF8, b);
        write_f32(this + 0xFC, c);
        write_u8(this + 0x45C, 0);
        write_u8(this + 0x45E, 0);
    }
    let zero = read_f32(data + 0x94);
    let threshold = read_f32(data + 0x2D8);
    write_f32(this + 0xE8, speed);
    write_f32(this + 0xEC, rise);
    write_f32(this + 0xF0, zero);
    if speed.abs() < threshold {
        let direction = read_u8(this + 0x348) as usize;
        let value = read_f32(table + direction * 4);
        write_f32(this + 0xE8, value);
    }
    write_u16(this + 0x460, 3);
    write_u8(this + 0x462, 0);
    write_u32(this + 0xD70, 4);
    call1(platform::rel(0x80A8_5EF0usize), this as u32);
    let kind = read_u16(this + 0xDCA);
    write_u8(this + 0x45D, 0);
    if kind != 0xB {
        if call1(platform::rel(0x80A8_6420usize), this as u32) != 0 {
            let fall = read_f32(this + 0xF8);
            let factor = read_f32(data + 0x17C);
            let gravity = read_f32(0x8042_C1B8);
            let rising = read_f32(this + 0xEC);
            let fall = fall * factor;
            let gravity = factor * gravity;
            let rising = rising * factor;
            write_f32(this + 0xF8, fall);
            write_f32(this + 0x114, gravity);
            write_f32(this + 0xEC, rising);
        }
        call1(platform::rel(0x80A8_6600usize), this as u32);
    }
}

/// Registers the twenty-one state ids of this unit (static initializer).
///
/// # Original (untabled)
/// - Address: `0x80A895F0` (`d_enemiesNP`), 4048 bytes.
pub unsafe fn static_init_states_80a895f0() {
    const NAMES: [usize; 20] = [
        2596, 2624, 2656, 2688, 2716, 2748, 2780, 2816, 2848, 2884, 2920, 2952, 2984, 3016, 3056,
        3100, 3152, 3184, 3220, 3256,
    ];
    // The original's frame of 800 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 198]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B4_E168usize);
    let bss = platform::rel(0x80B7_36A8usize);

    for (i, &name) in NAMES.iter().enumerate() {
        let slot = stack + 720 - 36 * i;
        copy_words(data + 0x730 + 36 * i, slot);
        let state = bss + 16 + 64 * i;
        call2(0x8015_F7C0, state as u32, (data + name) as u32);
        write_u32(state, platform::rel(0x80B4_EE94u32));
        fill_state(state, slot);
        call3(
            platform::rel(0x80A0_0160usize),
            state as u32,
            platform::rel(0x80A8_A5C0u32),
            (bss + 64 * i) as u32,
        );
    }

    copy_words(data + 0xA00, stack);
    let object = platform::guest_fn!(platform::rel(0x80A8_A680usize), fn() -> u32)();
    let state = bss + 1292;
    call2(0x8015_F7C0, state as u32, (data + 3292) as u32);
    fill_state(state, stack);
    write_u32(state, platform::rel(0x80B4_EE60u32));
    write_u32(state + 0x30, object);
    call3(
        platform::rel(0x80A0_0160usize),
        state as u32,
        platform::rel(0x80A8_A620u32),
        (bss + 1280) as u32,
    );
}

/// Reads nine words, then writes them.
unsafe fn copy_words(from: usize, to: usize) {
    let mut words = [0u32; 9];
    for (n, word) in words.iter_mut().enumerate() {
        *word = read_u32(from + 4 * n);
    }
    for (n, word) in words.iter().enumerate() {
        write_u32(to + 4 * n, *word);
    }
}

/// Copies the three member pointers from the frame into a state id, last one first.
unsafe fn fill_state(state: usize, slot: usize) {
    const ORDER: [usize; 9] = [6, 7, 8, 3, 4, 5, 0, 1, 2];
    let mut words = [0u32; 9];
    for index in ORDER {
        words[index] = read_u32(slot + 4 * index);
    }
    for (n, index) in ORDER.into_iter().enumerate() {
        write_u32(state + 0xC + 4 * n, words[index]);
    }
}

/// Plays the hit-or-jump transition of the plant and re-arms its wait timer.
///
/// # Original (untabled)
/// - Address: `0x80A8FEF0` (`d_enemiesNP`), 264 bytes.
pub unsafe fn start_attack_80a8fef0(this: usize) -> u32 {
    if read_u32(this + 0x764) == 1 {
        let method = virtual_method(this, 0x60, 0x2A4);
        let offset = platform::guest_fn!(method, fn(u32) -> f32)(this as u32);
        let y = read_f32(this + 0xB0);
        write_u16(this + 0x104, 0x8000);
        write_f32(this + 0xB0, y + offset);
    } else {
        change_state(this, platform::rel(0x80B7_3E78u32));
    }
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(platform::rel(0x80A9_0030usize), this as u32, stack as u32);
    let distance = read_f32(stack);
    let zero = read_f32(platform::rel(0x80B2_E974usize));
    if distance >= zero {
        write_u8(this + 0x348, 0);
    } else {
        write_u8(this + 0x348, 1);
    }
    let direction = read_u8(this + 0x348) as usize;
    let angle = read_u16(platform::rel(0x80B2_E950usize) + direction * 2);
    write_u16(this + 0x102, angle);
    let rate = read_f32(platform::rel(0x80B2_E974usize));
    write_u32(this + 0x770, 60);
    platform::guest_fn!(0x8003_0140, fn(u32, u32, u32, f32))(
        this as u32,
        platform::rel(0x80B5_00BCu32),
        0,
        rate,
    );
    change_state(this, platform::rel(0x80B7_3DF8u32));
    1
}

/// Per-state update of the fire plant: animation events and fireball spawn.
///
/// # Original (untabled)
/// - Address: `0x80A90490` (`d_enemiesNP`), 504 bytes.
pub unsafe fn attack_update_80a90490(this: usize) {
    let data = platform::rel(0x80B2_E950usize);
    let method = virtual_method(this, 0x544, 0x1C);
    call1(method, (this + 1348) as u32);
    if read_u32(this + 0x764) == 0 {
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
            let zero = read_f32(data + 0x24);
            write_f32(this + 0xEC, zero);
        }
    }
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(platform::rel(0x80A9_0030usize), this as u32, stack as u32);
    call1(platform::rel(0x80A9_0110usize), this as u32);
    if call1(0x8016_9020, (this + 1412) as u32) != 0 {
        write_u32(this + 0x770, 120);
        let rate = read_f32(data + 0x24);
        platform::guest_fn!(0x8003_0140, fn(u32, u32, u32, f32))(
            this as u32,
            platform::rel(0x80B5_00BCu32),
            0,
            rate,
        );
        change_state(this, platform::rel(0x80B7_3DF8u32));
        let method = virtual_method(this, 0x394, 0x1C);
        call1(method, (this + 916) as u32);
        return;
    }
    let check_frame = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let frame = read_f32(data + 0x40);
    if check_frame((this + 1412) as u32, frame) != 0 {
        let method = virtual_method(this, 0x60, 0x2C0);
        call1(method, this as u32);
        return;
    }
    let frame = read_f32(data + 0x44);
    if check_frame((this + 1412) as u32, frame) == 0 {
        return;
    }
    if read_u32(this + 0x764) != 1 {
        let method = virtual_method(this, 0x60, 0x2C4);
        if call1(method, this as u32) == 0 {
            return;
        }
    }
    let high = read_u32(this + 0x774);
    let distance = read_f32(stack);
    let limit = read_f32(data + 0x48);
    let near = distance.abs() < limit;
    let shot: u32 = if high == 0 {
        if near { 0 } else { 2 }
    } else if near {
        1
    } else {
        3
    };
    let method = virtual_method(this, 0x60, 0x2BC);
    let result = call1(method, this as u32);
    let direction = read_u8(this + 0x348) as u32;
    let mut param = direction << 8;
    param = (param & !0xFFF0_0000) | (result.rotate_left(20) & 0xFFF0_0000);
    param |= shot << 4;
    call5(0x8006_4610, 106, param | 4, (this + 1864) as u32, 0, 0);
}

/// Sets the scale of one named resource node from the owner.
///
/// # Original (untabled)
/// - Address: `0x80A96470` (`d_enemiesNP`), 144 bytes.
pub unsafe fn scale_joint_80a96470(this: usize, arg4: u32, result: usize, resource: u32) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let node = call2(0x8023_B300, resource, arg4) as usize;
    let offset = read_u32(node + 8) as usize;
    let name = if offset != 0 { node.wrapping_add(offset) } else { 0 };
    if call2(0x802E_1AB4, name as u32, platform::rel(0x80B5_1248u32)) == 0 {
        let owner = read_u32(this + 4) as usize;
        let fixed = read_f32(platform::rel(0x80B2_ED38usize));
        let x = read_f32(owner + 0x5F8);
        write_f32(stack, x);
        write_f32(stack + 4, fixed);
        write_f32(stack + 8, fixed);
        call2(0x8024_1A00, result as u32, stack as u32);
    }
}

/// Reacts to a contact: enemy stomp check, then state-dependent handling.
///
/// # Original (untabled)
/// - Address: `0x80A98580` (`d_enemiesNP`), 296 bytes.
pub unsafe fn player_contact_80a98580(this: usize, mine: usize, theirs: usize) {
    let mut result = 0u32;
    let other = read_u32(theirs + 4) as usize;
    if in_state(this, platform::rel(0x80B7_4388u32)) {
        result = call4(0x8009_64A0, this as u32, mine as u32, theirs as u32, 0);
    }
    if result == 1 || result == 3 {
        write_u8(this + 0x600, 0);
        call2(platform::rel(0x80A9_8780usize), this as u32, other as u32);
    } else if result == 2 {
        let method = virtual_method(other, 0x60, 0x3FC);
        let jump = read_f32(platform::rel(0x80B2_EEB8usize));
        let speed = read_f32(other + 0x10C);
        platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32))(
            other as u32,
            1,
            0,
            0,
            jump,
            speed,
        );
        let rising = read_f32(this + 0xEC);
        let limit = read_f32(platform::rel(0x80B2_EEB4usize));
        if rising > limit {
            write_f32(this + 0xEC, limit);
        }
    } else {
        let method = virtual_method(other, 0x60, 0x3F4);
        call3(method, other as u32, this as u32, 0);
    }
}

/// Starts the fall-to-death state, turning away according to the old facing.
///
/// # Original (untabled)
/// - Address: `0x80A99840` (`d_enemiesNP`), 144 bytes.
pub unsafe fn die_fall_80a99840(this: usize) {
    let angle = read_s16(this + 0x102);
    call1(0x800A_16A0, this as u32);
    let kind = read_u8(this + 0x600);
    write_u16(this + 0x102, angle as u16);
    if kind != 2 {
        let speed = read_f32(this + 0xEC);
        let address = platform::rel(0x80B2_EF98usize);
        let bits = (u64::from(read_u32(address)) << 32) | u64::from(read_u32(address + 4));
        write_f32(this + 0xEC, (f64::from(speed) * f64::from_bits(bits)) as f32);
        if angle >= 0 {
            write_u16(this + 0x102, 16384);
        } else {
            write_u16(this + 0x102, (-16384i32) as u16);
        }
        let zero = read_f32(platform::rel(0x80B2_EEB4usize));
        write_f32(this + 0xE8, zero);
    }
    write_u16(this + 0x5FE, 0);
}

/// Creates the rotating cannon: settings, heap, model, collision and shot slots.
///
/// # Original (untabled)
/// - Address: `0x80A9A8F0` (`d_enemiesNP`), 608 bytes.
pub unsafe fn create_80a9a8f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let settings = read_u32(this + 4);
    write_u8(this + 0x348, settings as u8);
    write_u8(this + 0xC81, (((settings >> 16) & 7) + 1) as u8);
    let data = platform::rel(0x80B5_1C50usize);
    let constants = platform::rel(0x80B2_EFD8usize);
    write_u8(this + 0xC80, (settings >> 8) as u8);
    write_u8(this + 0xC83, ((settings >> 31) & 1) as u8);
    write_u8(this + 0xC87, ((settings >> 30) & 1) as u8);
    if (settings >> 28) & 1 != 0 {
        let first = call1(0x800B_2EE0, 2);
        let count = read_u8(this + 0xC81) as i32;
        let mut pick = first & 0xFF;
        let mut slot = count - 1;
        while slot >= 0 {
            let fixed = u32::from(read_u8(this + 0xC80));
            let bit = 1u32 << slot;
            if ((((fixed & bit) as i32) >> slot) as u32) & 0xFF == 0 {
                pick = call1(0x800B_2EE0, 2) & 0xFF;
            }
            if pick != 0 {
                let mask = u32::from(read_u8(this + 0xC82));
                write_u8(this + 0xC82, (mask | (bit & 0xFF)) as u8);
            }
            slot -= 1;
        }
    } else {
        write_u8(this + 0xC82, (settings >> 20) as u8);
    }
    let heap = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 1316) as u32, 0xFFFF_FFFF, heap, 0, 32);
    let manager = read_u32(0x8042_A038);
    let res = call3(
        0x800D_F180,
        manager.wrapping_add(4),
        (data + 52) as u32,
        (data + 24) as u32,
    );
    write_u32(this + 0x540, res);
    call1(platform::rel(0x80A9_B070usize), this as u32);
    call1(0x8006_90E0, (this + 1316) as u32);
    let count = read_u8(this + 0xC81);
    let scale = read_f32(constants + 8);
    let count = f32::from(count);
    let step = read_f32(constants + 0x20);
    let c = read_f32(constants + 0xC);
    let d = read_f32(constants + 0x10);
    let e = read_f32(constants + 0x14);
    let height = step * count;
    let f = read_f32(constants + 0x18);
    let g = read_f32(constants + 0x1C);
    let h = read_f32(constants + 0x24);
    write_f32(this + 0xDC, scale);
    let layer = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0x320, c);
    write_f32(this + 0x324, d);
    write_f32(this + 0x318, e);
    write_f32(this + 0x31C, f);
    write_f32(this + 0x9E8, g);
    write_f32(this + 0x9EC, height);
    write_f32(this + 0x9F0, h);
    write_f32(this + 0x9F4, c);
    write_u32(this + 0x9F8, platform::rel(0x80A9_B2B0u32));
    write_u32(this + 0x9FC, 0);
    write_u32(this + 0xA00, platform::rel(0x80A9_B2E0u32));
    call6(
        0x8007_FB10,
        (this + 2308) as u32,
        this as u32,
        (this + 2536) as u32,
        3,
        layer,
        (this + 220) as u32,
    );
    let flags = read_u32(this + 0x9D4);
    write_u32(this + 0x9D4, flags | 0x40);
    call1(0x8007_F900, (this + 2308) as u32);
    write_u8(this + 0xC86, 0);
    let words = data + 12;
    let mut slot = 0u32;
    while (slot as i32) < i32::from(read_u8(this + 0xC81)) {
        call2(platform::rel(0x80A9_AF50usize), this as u32, slot);
        let first = read_u32(data + 0xC);
        let second = read_u32(words + 4);
        let third = read_u32(words + 8);
        write_u32(stack, first);
        write_u32(stack + 4, second);
        write_u32(stack + 8, third);
        call3(platform::rel(0x80A9_B1B0usize), this as u32, stack as u32, slot);
        let bit = 1u32.checked_shl(slot).unwrap_or(0);
        let mask = u32::from(read_u8(this + 0xC86));
        slot += 1;
        write_u8(this + 0xC86, (mask | (bit & 0xFF)) as u8);
    }
    write_u32(this + 0xC24, 0);
    1
}

/// Updates the model matrices of every cannon barrel.
///
/// # Original (untabled)
/// - Address: `0x80A9AC20` (`d_enemiesNP`), 736 bytes.
pub unsafe fn update_barrels_80a9ac20(this: usize) -> u32 {
    // The original's frame of 0xE0 bytes; `stack` is its `r1 + 8`, so `r1 + N` is `stack + N - 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let at = |offset: usize| stack + offset - 8;
    let mtx = this + 124;
    let mtx32 = mtx as u32;
    let fired = read_u32(this + 0xC24);
    let constants = platform::rel(0x80B2_EFD8usize);
    if fired != 0 {
        let mut index = 0u32;
        let mut model = this + 1348;
        while (index as i32) < i32::from(read_u8(this + 0xC81)) {
            let bit = 1u32.checked_shl(index).unwrap_or(0) & 0xFF;
            if u32::from(read_u8(this + 0xC85)) & bit == 0 {
                let record = this + index as usize * 12;
                let angles = this + index as usize * 2;
                let x = read_f32(record + 0xB64);
                write_f32(at(0x28), x);
                let y = read_f32(record + 0xB68);
                write_f32(at(0x2C), y);
                let z = read_f32(record + 0xB6C);
                write_f32(at(0x30), z);
                let yaw = read_u16(angles + 0xC38);
                let pitch = read_u16(angles + 0xC28);
                write_u16(at(0x20), pitch);
                write_u16(at(0x22), yaw);
                write_u16(at(0x24), 0);
                call3(0x8006_4AF0, at(0x28) as u32, at(0x20) as u32, 1);
                let z = read_f32(at(0x30));
                let y = read_f32(at(0x2C));
                let x = read_f32(at(0x28));
                mtx_trans(mtx, x, y, z);
                let angle = read_u16(at(0x22));
                write_u16(at(0x1C), angle);
                call2(0x8016_EDD0, mtx32, at(0x1C) as u32);
                let zero = read_f32(constants + 0xC);
                let up = read_f32(constants + 0x24);
                mtx_trans(at(0x68), zero, up, zero);
                call3(0x801C_0540, mtx32, at(0x68) as u32, mtx32);
                let angle = read_u16(at(0x20));
                write_u16(at(0x18), angle);
                call2(0x8016_ECB0, mtx32, at(0x18) as u32);
                let zero = read_f32(constants + 0xC);
                let up = read_f32(constants + 0x1C);
                mtx_trans(at(0x38), zero, up, zero);
                call3(0x801C_0540, mtx32, at(0x38) as u32, mtx32);
                let angle = read_u16(at(0x24));
                write_u16(at(0x14), angle);
                call2(0x8016_EEF0, mtx32, at(0x14) as u32);
                call2(0x8016_A170, model as u32, mtx32);
                call2(0x8016_A150, model as u32, (this + 220) as u32);
                call2(0x8016_A1A0, model as u32, 0);
                let method = virtual_method(model, 0, 0x14);
                call1(method, model as u32);
            }
            model += 64;
            index += 1;
        }
    } else {
        let x = read_f32(this + 0xAC);
        write_f32(at(0x28), x);
        let mut model = this + 1348;
        let y = read_f32(this + 0xB0);
        write_f32(at(0x2C), y);
        let spacing = read_f32(constants + 0x20);
        let z = read_f32(this + 0xB4);
        write_f32(at(0x30), z);
        let mut index = 0u32;
        while (index as i32) < i32::from(read_u8(this + 0xC81)) {
            let y = read_f32(this + 0xB0);
            let number = index as i32 as f32;
            write_f32(at(0x2C), y + spacing * number);
            let yaw = read_u16(this + index as usize * 2 + 0xC38);
            write_u16(at(0x22), yaw);
            write_u16(at(0x20), 0);
            write_u16(at(0x24), 0);
            call3(0x8006_4AF0, at(0x28) as u32, at(0x20) as u32, 1);
            let z = read_f32(at(0x30));
            let y = read_f32(at(0x2C));
            let x = read_f32(at(0x28));
            mtx_trans(mtx, x, y, z);
            let angle = read_u16(at(0x24));
            write_u16(at(0x10), angle);
            call2(0x8016_EEF0, mtx32, at(0x10) as u32);
            let angle = read_u16(at(0x20));
            write_u16(at(0xC), angle);
            call2(0x8016_ECB0, mtx32, at(0xC) as u32);
            let angle = read_u16(at(0x22));
            write_u16(at(0x8), angle);
            call2(0x8016_EDD0, mtx32, at(0x8) as u32);
            call2(0x8016_A170, model as u32, mtx32);
            call2(0x8016_A150, model as u32, (this + 220) as u32);
            call2(0x8016_A1A0, model as u32, 0);
            let method = virtual_method(model, 0, 0x14);
            call1(method, model as u32);
            model += 64;
            index += 1;
        }
    }
    1
}

/// Whether the state is one of the four the walker treats alike, checked in order.
unsafe fn in_any_of_four_states(this: usize) -> bool {
    let data = platform::rel(0x80B7_4638u32);
    in_state(this, data + 144)
        || in_state(this, data + 208)
        || in_state(this, data + 272)
        || in_state(this, data + 336)
}

/// Per-frame update of the walking cannonball: zone check, reaction and screen-out check.
///
/// # Original (untabled)
/// - Address: `0x80A9E8A0` (`d_enemiesNP`), 580 bytes.
pub unsafe fn execute_80a9e8a0(this: usize) -> u32 {
    if in_any_of_four_states(this) && call1(platform::rel(0x80A9_FDE0usize), this as u32) != 0 {
        return 1;
    }
    let method = virtual_method(this, 0x394, 0x10);
    call1(method, (this + 916) as u32);
    call1(platform::rel(0x80AA_0370usize), this as u32);
    call1(platform::rel(0x80AA_0450usize), this as u32);
    if !in_any_of_four_states(this) {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Draws the six chain models in one state, otherwise the body model.
///
/// # Original (untabled)
/// - Address: `0x80A9EAF0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn draw_80a9eaf0(this: usize) -> u32 {
    if in_state(this, platform::rel(0x80B7_4844u32)) {
        let mut model = this + 1420;
        for _ in 0..6 {
            let method = virtual_method(model, 0, 0x14);
            call1(method, model as u32);
            model += 64;
        }
    } else {
        let method = virtual_method(this, 0x54C, 0x14);
        call1(method, (this + 1356) as u32);
    }
    1
}

/// Rotates the named joint of the cannonball by its owner's angle.
///
/// # Original (untabled)
/// - Address: `0x80A9FC70` (`d_enemiesNP`), 212 bytes.
pub unsafe fn turn_joint_80a9fc70(this: usize, arg4: u32, result: usize, resource: u32) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let node = call2(0x8023_B300, resource, arg4) as usize;
    let offset = read_u32(node + 8) as usize;
    let name = if offset != 0 { node.wrapping_add(offset) } else { 0 };
    if call2(0x802E_1AB4, name as u32, platform::rel(0x80B5_28C0u32)) == 0 {
        let owner = read_u32(this + 4) as usize;
        let raw = read_s16(owner + 0x85C);
        let turn = (-raw).wrapping_mul(90) / 16384;
        call2(0x8024_1710, result as u32, stack as u32);
        let x = read_f32(stack);
        write_f32(stack, x + turn as f32);
        call2(0x8024_1AA0, result as u32, stack as u32);
    }
}

/// Initialises the six jointed segments and the arm's speeds, then plays its sound.
///
/// # Original (untabled)
/// - Address: `0x80AA10B0` (`d_enemiesNP`), 500 bytes.
pub unsafe fn start_fall_80aa10b0(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_F228usize);
    call1(0x800A_16A0, this as u32);
    let first = data + 368;
    let second = data + 392;
    let lift = read_f32(data + 0xD4);
    let zero = read_f32(data + 0xCC);
    for segment in 0..6usize {
        let record = this + segment * 12;
        let angles = this + segment * 6;
        let x = read_f32(this + 0xAC);
        write_f32(record + 0x768, x);
        let x_speed = read_f32(first + segment * 4);
        let y = read_f32(this + 0xB0);
        write_f32(record + 0x76C, y);
        let raised = y + lift;
        let z = read_f32(this + 0xB4);
        write_f32(record + 0x770, z);
        write_f32(record + 0x76C, raised);
        write_f32(record + 0x7B0, x_speed);
        if read_u8(this + 0x348) != 0 {
            let value = read_f32(record + 0x7B0);
            write_f32(record + 0x7B0, -value);
        }
        let value = read_f32(record + 0x7B0);
        write_f32(this + 0x81C + segment * 4, value);
        let y_speed = read_f32(second + segment * 4);
        write_f32(record + 0x7B4, y_speed);
        write_f32(record + 0x7B8, zero);
        write_u16(angles + 0x7F8, 0);
        write_u16(angles + 0x7FA, 16384);
        write_u16(angles + 0x7FC, 0);
    }
    let kind = read_u16(this + 0x872);
    let a = read_f32(data + 0xC8);
    let b = read_f32(data + 0xD0);
    let c = read_f32(data + 0x1A0);
    let d = read_f32(data + 0x100);
    let e = read_f32(data + 0xCC);
    let f = read_f32(data + 0x134);
    let g = read_f32(data + 0x1A4);
    write_f32(this + 0x83C, c);
    write_f32(this + 0x840, a);
    write_f32(this + 0x118, b);
    write_f32(this + 0x114, a);
    write_f32(this + 0xF8, b);
    write_f32(this + 0xEC, d);
    write_f32(this + 0xE8, e);
    write_f32(this + 0x318, f);
    write_f32(this + 0x31C, g);
    if kind == 1 {
        let manager = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 172) as u32);
        call4(0x8019_7F00, manager, 469, (stack + 8) as u32, 0);
    } else if read_u32(this + 0x858) == 0 {
        let manager = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 172) as u32);
        call4(0x8019_7F00, manager, 466, stack as u32, 0);
    }
}

/// Spins and moves the six jointed segments.
///
/// # Original (untabled)
/// - Address: `0x80AA12C0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_segments_80aa12c0(this: usize) {
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);
    let zero = read_f32(platform::rel(0x80B2_F2F4usize));
    for i in 0..6usize {
        let angles = this + i * 6;
        let record = this + i * 12;
        let x_angle = read_s16(angles + 0x7F8);
        write_u16(angles + 0x7F8, (x_angle + 2048) as u16);
        let y_angle = read_s16(angles + 0x7FA);
        write_u16(angles + 0x7FA, (y_angle + 1024) as u16);
        call2(platform::rel(0x80AA_02D0usize), this as u32, i as u32);
        call2(platform::rel(0x80AA_0270usize), this as u32, i as u32);
        if read_f32(record + 0x7B4) < zero {
            write_f32(this + 0x81C + i * 4, zero);
        }
        let x = read_f32(record + 0x768);
        let x_speed = read_f32(record + 0x7B0);
        write_f32(record + 0x768, x + x_speed);
        let y = read_f32(record + 0x76C);
        let y_speed = read_f32(record + 0x7B4);
        write_f32(record + 0x76C, y + y_speed);
        let z = read_f32(record + 0x770);
        let z_speed = read_f32(record + 0x7B8);
        write_f32(record + 0x770, z + z_speed);
    }
}

/// Moves `value` at `address` by the overlap, scaled down when the overlap is large.
unsafe fn push_apart(address: usize, overlap: f32) {
    let size = overlap.abs();
    let limit = read_f32(platform::rel(0x80B2_F6A4usize));
    if size < limit {
        let value = read_f32(address);
        write_f32(address, value + overlap);
    } else {
        let value = read_f32(address);
        let factor = read_f32(platform::rel(0x80B2_F6F0usize));
        write_f32(address, value + factor * overlap);
    }
}

/// Marks the other bullet as pushed and records the pair once.
///
/// `0x80AA7680` also takes the bullet hit in `r5`, loaded at `0x80AA7324` and still there.
unsafe fn mark_pushed(this: usize, owner: usize, other: usize) {
    write_u32(owner + 0x9CC, 1);
    if read_u32(owner + 0x9D8) == 0 {
        call3(platform::rel(0x80AA_7680usize), this as u32, owner as u32, other as u32);
    }
}

/// Plays the clash sound at the actor and kills it.
unsafe fn clash(this: usize, point: usize) {
    let manager = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, point as u32, (this + 172) as u32);
    call4(0x8019_7F00, manager, 448, point as u32, 0);
    call1(platform::rel(0x80AA_7B90usize), this as u32);
}

/// Contact callback between bullets and the things that stop them.
///
/// # Original (untabled)
/// - Address: `0x80AA7300` (`d_enemiesNP`), 504 bytes.
pub unsafe fn bullet_contact_80aa7300(this: usize, mine: usize, theirs: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    if read_u32(this + 0x9F4) != 1 {
        return;
    }
    let other = read_u32(theirs + 4) as usize;
    let owner = read_u32(mine + 4) as usize;
    let other_kind = read_u16(other + 8);
    let owner_kind = read_u16(owner + 8);
    let dx = read_f32(mine + 0x6C);
    let dy = read_f32(mine + 0x8C);
    if other_kind == 0x7F {
        push_apart(owner + 0xB0, dy);
        mark_pushed(this, owner, other);
    } else if owner_kind == 0x80 && other_kind == 0x80 {
        push_apart(owner + 0xAC, dx);
        push_apart(owner + 0xB0, dy);
        mark_pushed(this, owner, other);
    } else if other_kind == 0x81 {
        if read_u8(this + 0x348) != read_u8(other + 0x348) {
            clash(this, stack + 8);
        }
    } else if other_kind == 0x82 {
        clash(this, stack);
    }
}

/// Records where a shell or player was struck, for the effect and the score.
///
/// # Original (untabled)
/// - Address: `0x80AA7ED0` (`d_enemiesNP`), 420 bytes.
pub unsafe fn record_hit_80aa7ed0(this: usize, contact: usize, theirs: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`, so `r1 + N` is `stack + N - 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let at = |offset: usize| stack + offset - 8;
    let other = read_u32(theirs + 4) as usize;
    if other == 0 {
        return 1;
    }
    let other_x = read_f32(other + 0xAC);
    let other_offset = read_f32(other + 0xD0);
    let x = read_f32(this + 0xAC);
    let offset = read_f32(this + 0xD0);
    let side = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32) -> u32)(
        this as u32,
        x + offset,
        other_x + other_offset,
    ) & 0xFF;
    let method = virtual_method(other, 0x60, 0x6C);
    let player = call1(method, other as u32) as usize;
    let number = read_u8(player);
    let point_y = read_f32(contact + 0x94);
    let point_x = read_f32(contact + 0x90);
    let z = read_f32(platform::rel(0x80B2_F788usize));
    write_f32(at(0x8), point_x);
    write_f32(at(0xC), point_y);
    write_f32(at(0x10), point_x);
    write_f32(at(0x14), point_y);
    write_f32(at(0x18), z);
    call2(0x8009_54D0, this as u32, at(0x10) as u32);
    let method = virtual_method(other, 0x60, 0x3E8);
    let slot = call1(method, other as u32) as u8 as i8;
    call3(0x8006_5B80, other as u32, slot as i32 as u32, 0);
    let source = platform::rel(0x80B2_F790usize);
    let mut words = [0u32; 8];
    for (n, word) in words.iter_mut().enumerate() {
        *word = read_u32(source + 4 * n);
    }
    let index = ((side << 2) & 0x3FC) as usize;
    write_u32(at(0x20), words[0]);
    let speed_x = read_f32(0x8042_C1B0 + index);
    write_u32(at(0x24), words[1]);
    let speed_y = read_f32(0x8042_C2D4);
    write_u32(at(0x28), words[2]);
    let speed_z = read_f32(0x8042_C2D8);
    write_u32(at(0x2C), words[3]);
    let gravity = read_f32(0x8042_C2D0);
    write_u32(at(0x30), words[4]);
    write_u32(at(0x34), words[5]);
    write_u32(at(0x38), words[6]);
    write_u32(at(0x3C), words[7]);
    write_f32(at(0x20), speed_x);
    write_f32(at(0x24), speed_y);
    write_f32(at(0x28), speed_z);
    write_f32(at(0x2C), gravity);
    let stars = call1(0x8009_F630, other as u32);
    let speed_y = read_f32(at(0x24));
    let speed_x = read_f32(at(0x20));
    let speed_z = read_f32(at(0x28));
    let gravity = read_f32(at(0x2C));
    let word_30 = read_u32(at(0x30));
    let word_38 = read_u32(at(0x38));
    write_u32(at(0x34), stars);
    write_u8(at(0x3C), side as u8);
    write_u8(at(0x3D), number);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, speed_x);
    write_f32(this + 0x418, speed_y);
    write_f32(this + 0x41C, speed_z);
    write_f32(this + 0x420, gravity);
    write_u32(this + 0x424, word_30);
    write_u32(this + 0x428, stars);
    write_u32(this + 0x42C, word_38);
    write_u8(this + 0x430, side as u8);
    write_u8(this + 0x431, number);
    1
}

/// Allocates and constructs the launcher object.
unsafe fn construct_launcher() -> u32 {
    let object = call1(0x8016_28C0, 3656);
    if object == 0 {
        return object;
    }
    let this = object as usize;
    call1(0x8009_4E80, object);
    write_u32(this + 0x60, platform::rel(0x80B5_4118u32));
    call1(0x8006_9020, (this + 1320) as u32);
    write_u32(this + 0x544, 0);
    write_u32(this + 0x548, 0);
    write_u32(this + 0x54C, 0);
    for offset in (0x550..0x58C).step_by(4) {
        write_u32(this + offset, 0);
    }
    call1(0x8016_9CD0, (this + 1420) as u32);
    call1(0x8016_9CD0, (this + 1484) as u32);
    call5(0x802D_C9A0, (this + 1548) as u32, 0x8016_9CD0, 0x8016_9D20, 64, 16);
    let animation = this + 2572;
    call1(0x8016_8D10, animation as u32);
    write_u32(animation, platform::rel(0x80B3_30E0u32));
    call1(0x8007_F7A0, (this + 2656) as u32);
    let constructor = platform::rel(0x80A2_FC50u32);
    let destructor = platform::rel(0x80A0_0200u32);
    call5(0x802D_C9A0, (this + 3000) as u32, constructor, destructor, 12, 16);
    call5(0x802D_C9A0, (this + 3216) as u32, constructor, destructor, 12, 16);
    object
}

/// Class factory (first of two identical ones).
///
/// # Original (untabled)
/// - Address: `0x80AAB3C0` (`d_enemiesNP`), 428 bytes.
pub unsafe fn construct_80aab3c0() -> u32 {
    construct_launcher()
}

/// Class factory (second of two identical ones).
///
/// # Original (untabled)
/// - Address: `0x80AAB570` (`d_enemiesNP`), 428 bytes.
pub unsafe fn construct_80aab570() -> u32 {
    construct_launcher()
}

/// Creates the bill launcher from its settings: path, timing, joints, collision and state.
///
/// # Original (untabled)
/// - Address: `0x80AAB720` (`d_enemiesNP`), 1508 bytes.
pub unsafe fn create_80aab720(this: usize) -> u32 {
    let data = platform::rel(0x80B2_F880usize);
    let profile = read_u16(this + 8);
    let kind: u32 = if profile == 0x1D6 {
        1
    } else if profile == 0x22C {
        2
    } else {
        0
    };
    write_u32(this + 0xE18, kind);
    let kind = read_u32(this + 0xE18);
    let settings = read_u32(this + 4);
    if kind != 0 {
        let count = ((settings >> 16) & 0xF) as f32;
        let step = read_f32(data + 0x1C);
        let base = read_f32(data + if kind == 2 { 0x18 } else { 0x20 });
        write_f32(this + 0xB4, base - step * count);
    }
    let kind = read_u32(this + 0xE18);
    write_u32(this + 0xE0C, 192);
    write_u32(this + 0xE28, 32);
    if kind == 2 {
        let first = (settings & 0xF) as f32;
        let second = ((settings >> 4) & 0xF) as f32;
        write_u32(this + 0xE24, (settings >> 20) & 3);
        if first < second {
            let base = read_f32(data + 0x28);
            let unit = read_f32(data + 0x24);
            let start = base + first;
            write_u8(this + 0xE38, 2);
            let end = base + second;
            let start = unit * start;
            let end = unit * end;
            write_f32(this + 0xE00, start);
            write_f32(this + 0xDFC, end);
            write_f32(this + 0xE04, start);
        } else {
            let base = read_f32(data + 0x28);
            let unit = read_f32(data + 0x24);
            let start = base + second;
            write_u8(this + 0xE38, 0);
            let end = base + first;
            let start = unit * start;
            let end = unit * end;
            write_f32(this + 0xE00, start);
            write_f32(this + 0xDFC, end);
            write_f32(this + 0xE04, end);
        }
        let mode = (settings >> 12) & 3;
        write_u8(this + 0xE3F, mode as u8);
        if mode == 0 {
            write_u8(this + 0xE3F, 3);
        }
        let speed = (((settings >> 8) & 0xF) + 1) as f32;
        let unit = read_f32(data + 0x2C);
        write_u32(this + 0xE20, 1);
        write_f32(this + 0xE08, unit * speed);
    } else {
        let variant = settings & 1;
        write_u32(this + 0xE20, (settings >> 4) & 0xF);
        write_u32(this + 0xE10, variant);
        write_u32(this + 0xE14, (settings >> 12) & 0xF);
        write_u32(this + 0xE24, (settings >> 8) & 0xF);
        if kind == 0 {
            let delay = (settings >> 24) & 0xFF;
            if delay != 0 {
                write_u32(this + 0xE0C, delay * 20);
            }
        } else if variant == 1 {
            write_u32(this + 0xE28, ((settings >> 24) & 0xF) + 1);
        } else {
            write_u32(this + 0xE28, ((settings >> 24) & 0xF) + 32);
        }
    }

    call1(platform::rel(0x80AA_BEF0usize), this as u32);
    let kind = read_u32(this + 0xE18);
    if kind == 1 {
        let y = read_f32(this + 0xB0);
        let drop = read_f32(data + 0x24);
        write_u16(this + 0x100, 0);
        let lowered = y - drop;
        write_u16(this + 0x102, 16384);
        write_f32(this + 0xB0, lowered);
        write_u16(this + 0x104, 0);
    } else if kind == 2 {
        write_u16(this + 0x100, 0);
        write_u16(this + 0x102, 16384);
        write_u16(this + 0x104, 0);
    } else {
        let x = read_f32(this + 0xAC);
        let shift = read_f32(data + 0x30);
        write_u16(this + 0x100, 0);
        let moved = x - shift;
        write_u16(this + 0x102, 0);
        write_f32(this + 0xAC, moved);
        write_u16(this + 0x104, 0);
    }

    write_u16(this + 0xD52, 16384);
    let flag_value = read_f32(data + 0x38);
    write_u16(this + 0xD58, 16384);
    let one = read_f32(data + 0x3C);
    write_u16(this + 0xD50, 0);
    let small = read_f32(data + 0x34);
    write_u16(this + 0xD54, 0);
    write_u16(this + 0xD56, 0);
    write_u16(this + 0xD5A, 0);
    for base in [0usize, 48] {
        for offset in (0..48usize).step_by(2) {
            let value = if offset % 6 == 2 { 16384 } else { 0 };
            write_u16(this + base + 0xD5C + offset, value);
        }
    }
    for offset in (0xB44..0xB94).step_by(4) {
        write_u32(this + offset, 0);
    }

    let kind = read_u32(this + 0xE18);
    write_f32(this + 0xDF4, flag_value);
    write_f32(this + 0xDC, one);
    write_f32(this + 0xE0, one);
    write_f32(this + 0xE4, one);
    let mut width = small;
    if kind == 0 {
        let size = read_f32(data + 0x40);
        write_f32(this + 0xDF0, size * one);
    } else if kind == 2 {
        let size = read_f32(data + 0x44);
        write_f32(this + 0xDF0, size * one);
    } else {
        let tiles = read_u32(this + 0xE20);
        if tiles != 0 {
            let number = tiles as f32;
            let unit = read_f32(data + 0x24);
            width = unit * number;
        }
        let size = read_f32(data + 0x44);
        let scale = read_f32(this + 0xDC);
        write_f32(this + 0xDF0, size * scale);
    }

    let kind = read_u32(this + 0xE18);
    let zero = read_f32(data + 0x3C);
    write_f32(this + 0xDBC, zero);
    write_f32(this + 0xDC0, zero);
    write_f32(this + 0xDC4, zero);
    write_f32(this + 0xDEC, zero);
    if kind == 0 {
        let a = read_f32(data + 0x48);
        let b = read_f32(data + 0x4C);
        let c = read_f32(data + 0x1C);
        let d = read_f32(data + 0x34);
        write_f32(this + 0xA44, a);
        write_f32(this + 0xA48, b);
        write_f32(this + 0xA4C, c);
        write_f32(this + 0xA50, d);
    } else if kind == 2 {
        let a = read_f32(data + 0x50);
        let b = read_f32(this + 0xE04);
        let c = read_f32(data + 0x30);
        let d = read_f32(data + 0x34);
        write_f32(this + 0xA44, a);
        write_f32(this + 0xA48, b);
        write_f32(this + 0xA4C, c);
        write_f32(this + 0xA50, d);
    } else {
        let extra = read_f32(data + 0x54);
        let unit = read_f32(data + 0x24);
        let sum = extra + width;
        let left = read_f32(data + 0x30);
        let top = read_f32(data + 0x50);
        let inset = read_f32(data + 0x28);
        let sum = unit + sum;
        write_f32(this + 0xA4C, left);
        write_f32(this + 0xA44, top);
        let right = sum - inset;
        write_f32(this + 0xA50, unit);
        write_f32(this + 0xA48, right);
    }

    let scale_x = read_f32(this + 0xDC);
    let scale_y = read_f32(this + 0xE0);
    let scale_z = read_f32(this + 0xE4);
    write_u32(this + 0xA54, platform::rel(0x80AA_BED0u32));
    let layer = u32::from(read_u8(this + 0x38F));
    write_u32(this + 0xA58, 0);
    write_u32(this + 0xA5C, platform::rel(0x80AA_BEE0u32));
    write_f32(this + 0xB94, scale_x);
    write_f32(this + 0xB98, scale_y);
    write_f32(this + 0xB9C, scale_z);
    call6(
        0x8007_FB10,
        (this + 2656) as u32,
        this as u32,
        (this + 2628) as u32,
        3,
        layer,
        (this + 2964) as u32,
    );
    if read_u32(this + 0xE18) == 2 {
        write_u32(this + 0xB30, 1);
    }
    call1(0x8007_F900, (this + 2656) as u32);
    if read_u32(this + 0xE18) != 2 {
        change_state(this, platform::rel(0x80B7_4E90u32));
    } else {
        change_state(this, platform::rel(0x80B7_4ED0u32));
    }
    let low = read_f32(data + 0x34);
    let high = read_f32(data + 0x58);
    write_f32(this + 0x320, low);
    write_f32(this + 0x324, high);
    1
}

/// Turns the joint of the boss by one of its two angle fields.
unsafe fn set_opposed_rotation(owner: usize, field: usize, result: usize, stack: usize) {
    let parent = read_u32(owner + 4) as usize;
    let raw = read_s16(parent + field);
    let turn = (-raw).wrapping_mul(90) / 16384;
    let angle = turn as f32;
    call2(0x8024_1710, result as u32, stack as u32);
    write_f32(stack + 8, -angle);
    call2(0x8024_1AA0, result as u32, stack as u32);
}

/// Rotates one of two named joints by the owner's angles.
///
/// # Original (untabled)
/// - Address: `0x80AAEEE0` (`d_enemiesNP`), 360 bytes.
pub unsafe fn turn_joints_80aaeee0(this: usize, arg4: u32, result: usize, resource: u32) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let node = call2(0x8023_B300, resource, arg4) as usize;
    let offset = read_u32(node + 8) as usize;
    let name = if offset != 0 { node.wrapping_add(offset) } else { 0 };
    if call2(0x802E_1AB4, name as u32, platform::rel(0x80B5_44B4u32)) == 0 {
        set_opposed_rotation(this, 0x180C, result, stack);
    } else {
        let name = if offset != 0 { node.wrapping_add(offset) } else { 0 };
        if call2(0x802E_1AB4, name as u32, platform::rel(0x80B5_44C0u32)) == 0 {
            set_opposed_rotation(this, 0x180E, result, stack);
        }
    }
}

/// Creates the enemy from its spawn type and picks its first state.
///
/// # Original (untabled)
/// - Address: `0x80AB33D0` (`d_enemiesNP`), 852 bytes.
pub unsafe fn create_80ab33d0(this: usize) -> u32 {
    let constants = platform::rel(0x80B2_FB98usize);
    let states = platform::rel(0x80B7_5140u32);
    let scale = read_f32(constants + 0x40);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    call5(
        0x8006_D090,
        (this + 492) as u32,
        this as u32,
        (constants + 8) as u32,
        (constants + 24) as u32,
        (constants + 40) as u32,
    );
    let settings = read_u32(this + 4);
    let a = read_f32(constants + 0x44);
    let kind = settings & 0xF;
    let b = read_f32(constants + 0x48);
    let c = read_f32(constants + 0x4C);
    write_f32(this + 0xD0, a);
    write_f32(this + 0xD4, b);
    write_f32(this + 0xD8, a);
    write_f32(this + 0x320, a);
    write_f32(this + 0x324, b);
    write_f32(this + 0x318, c);
    write_f32(this + 0x31C, c);
    write_u8(this + 0x36D, 2);
    match kind {
        1 => {
            if read_u32(0x8042_9CA0) == 1 {
                write_u32(this + 0x85C, 0x8000_0000);
                write_u32(this + 0x860, 0);
                write_u32(this + 0x864, 0);
                call5(
                    0x8006_D090,
                    (this + 492) as u32,
                    this as u32,
                    (this + 2140) as u32,
                    0,
                    (constants + 40) as u32,
                );
            }
            let flags = read_u32(this + 0x4FC);
            let c = read_f32(constants + 0x4C);
            let a = read_f32(constants + 0x44);
            let b = read_f32(constants + 0x48);
            write_f32(this + 0x320, a);
            write_f32(this + 0x324, b);
            write_f32(this + 0x318, c);
            write_f32(this + 0x31C, c);
            write_u32(this + 0x4FC, flags | 0x1_0000);
            change_state(this, states + 208);
        }
        2 => {
            let bits = read_u32(this + 0x178);
            let contents = (settings >> 4) & 0xF;
            let status = read_u16(this + 0x858);
            let cleared = bits & !8;
            let flags = read_u32(this + 0x4FC);
            write_u16(this + 0x872, contents as u16);
            write_u32(this + 0x178, cleared);
            write_f32(this + 0x320, a);
            write_f32(this + 0x324, b);
            write_f32(this + 0x318, c);
            write_f32(this + 0x31C, c);
            write_u32(this + 0x4FC, flags | 0x1_0000);
            write_u16(this + 0x858, status | 8);
            change_state(this, states + 272);
        }
        _ => {
            let layer = read_u8(this + 0x391) as usize;
            let z = read_f32(0x8042_BB20 + layer * 4);
            write_f32(this + 0xB4, z);
            let state = match kind {
                3 => states + 144,
                4 => states + 16,
                5 => states + 80,
                6 => states + 400,
                _ => 0x8035_34EC,
            };
            change_state(this, state);
        }
    }
    if kind == 2 {
        let settings = read_u32(this + 4);
        let count = ((settings >> 24) & 0xF) as f32;
        let unit = read_f32(constants + 0x4C);
        write_f32(this + 0x5EC, unit * count);
    } else {
        let manager = read_u32(0x8042_9D40) as usize;
        let number = read_u32(manager + 0x28) as i32 as f32;
        let unit = read_f32(constants + 0x4C);
        write_f32(this + 0x5EC, unit * number);
        let manager = read_u32(0x8042_9D40) as usize;
        let number = read_u32(manager + 0x28);
        write_u32(manager + 0x28, number.wrapping_add(1) & 0xF);
    }
    let counter = read_u32(0x8042_9F10) as usize;
    let total = read_u32(counter + 0x150);
    write_u32(counter + 0x150, total.wrapping_add(1));
    total
}

/// Creates the swinging lift: size, position, colour and first model matrix.
///
/// # Original (untabled)
/// - Address: `0x80AB8430` (`d_enemiesNP`), 416 bytes.
pub unsafe fn create_80ab8430(this: usize) -> u32 {
    let constants = platform::rel(0x80B2_FE88usize);
    call1(platform::rel(0x80AB_85D0usize), this as u32);
    let tiles = (read_u32(this + 4) >> 12) & 0xF;
    if tiles == 0 {
        let size = read_f32(constants + 8);
        write_f32(this + 0xDC, size);
        write_f32(this + 0xE0, size);
        write_f32(this + 0xE4, size);
    } else {
        let unit = read_f32(constants + 0xC);
        let size = unit * (tiles as f32);
        write_f32(this + 0xDC, size);
        write_f32(this + 0xE0, size);
        write_f32(this + 0xE4, size);
    }
    let size_base = read_f32(constants + 0x10);
    let size_add = read_f32(0x8042_BB0C);
    let settings = read_u32(this + 4);
    let width = size_base + size_add;
    let height_add = read_f32(0x8042_BB08);
    let height_base = read_f32(constants + 0x14);
    let start = settings.rotate_left(10) & 0x3C00;
    let speed = settings.rotate_left(2) & 0x3C0;
    write_f32(this + 0x338, width);
    let height = height_base + height_add;
    write_f32(this + 0x33C, width);
    let offset = settings.rotate_left(4) & 0xF000;
    write_f32(this + 0x340, height);
    write_f32(this + 0x344, height);
    write_u32(this + 0x5B0, start);
    write_u16(this + 0x5B6, speed as u16);
    let frame = read_u32(0x8042_A200);
    let angle = offset.wrapping_add(speed.wrapping_mul(frame));
    write_u16(this + 0x5B4, angle as u16);
    let step = read_f32(constants + 0x18);
    let sine = sin_fidx(step * f32::from(angle as u16));
    let swing = read_u32(this + 0x5B0) as i32;
    let f3 = read_f32(constants + 0x20);
    let f4 = read_f32(constants + 0x24);
    let f5 = read_f32(constants + 0x28);
    let value = (swing as f32) * sine;
    let f1 = read_f32(constants + 0x1C);
    let roll = crate::rel_fill::fctiwz(value) as u16;
    write_u16(this + 0x104, roll);
    let light = read_u8(0x8042_9D28);
    write_u8(this + 0x59A, light);
    platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32))(
        (this + 1360) as u32,
        this as u32,
        roll as i16 as i32 as u32,
        1,
        (this + 220) as u32,
        f1,
        f1,
        f3,
        f4,
        f5,
    );
    call1(0x800D_AE80, (this + 1360) as u32);
    1
}

/// Swings the lift one step and updates its model.
///
/// # Original (untabled)
/// - Address: `0x80AB8680` (`d_enemiesNP`), 180 bytes.
pub unsafe fn execute_80ab8680(this: usize) -> u32 {
    let angle = read_u16(this + 0x5B4);
    let speed = read_u16(this + 0x5B6);
    let angle = angle.wrapping_add(speed);
    write_u16(this + 0x5B4, angle);
    let step = read_f32(platform::rel(0x80B2_FEA0usize));
    let sine = sin_fidx(step * f32::from(angle));
    let swing = read_u32(this + 0x5B0) as i32;
    let roll = crate::rel_fill::fctiwz((swing as f32) * sine) as u16;
    write_u16(this + 0x104, roll);
    write_u16(this + 0x590, roll);
    let method = virtual_method(this, 0x550, 0xC);
    call1(method, (this + 1360) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Per-frame update of the trampoline: first bounce animation and pushing the riders.
///
/// # Original (untabled)
/// - Address: `0x80AB9D80` (`d_enemiesNP`), 400 bytes.
pub unsafe fn execute_80ab9d80(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    if call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    if read_u8(this + 0x544) != 0 {
        let method = virtual_method(this, 0x42C, 0x14);
        call1(method, (this + 1068) as u32);
        let method = virtual_method(this, 0x3B4, 0x1C);
        call1(method, (this + 948) as u32);
    }
    let mut riders = call1(platform::rel(0x80AB_9FE0usize), this as u32);
    if riders != 0 {
        let manager = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 172) as u32);
        call4(0x8019_8C30, manager, 665, (stack + 8) as u32, 0);
        let resource = read_u32(this + 0x540);
        let animation = call2(0x8023_A0B0, (this + 944) as u32, resource);
        write_u32(stack + 4, animation);
        call4(0x8016_51F0, (this + 1012) as u32, (this + 948) as u32, (stack + 4) as u32, 1);
        let blend_address = platform::rel(0x80B2_FF50usize);
        let blend = read_f32(blend_address);
        platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
            (this + 948) as u32,
            (this + 1012) as u32,
            blend,
        );
        let rate_address = platform::rel(0x80B2_FF64usize);
        let rate = read_f32(rate_address);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 1012) as u32, rate);
        let pattern = call2(0x8023_A200, (this + 944) as u32, resource);
        write_u32(stack, pattern);
        call5(0x8016_6BD0, (this + 1068) as u32, (this + 948) as u32, stack as u32, 0, 1);
        let blend = read_f32(blend_address);
        platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))(
            (this + 948) as u32,
            (this + 1068) as u32,
            blend,
        );
        let rate = read_f32(rate_address);
        platform::guest_fn!(0x8016_6F10, fn(u32, f32, u32))((this + 1068) as u32, rate, 0);
        write_u8(this + 0x544, 1);
    }
    for player in 0..4u32 {
        if riders & 1 != 0 {
            let rider = call1(0x8005_F900, player);
            call2(platform::rel(0x80AB_A080usize), this as u32, rider);
        }
        riders >>= 1;
    }
    call1(0x8007_FDA0, (this + 1112) as u32);
    1
}

/// Creates the effect tile: reads its rectangle and registers it with the background.
///
/// # Original (untabled)
/// - Address: `0x80AC1100` (`d_enemiesNP`), 752 bytes.
pub unsafe fn create_80ac1100(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`, so `r1 + N` is `stack + N - 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let at = |offset: usize| stack + offset - 8;
    let constants = platform::rel(0x80B3_01E0usize);
    let settings = read_u32(this + 4);
    let course = read_u32(0x8042_A1C8) as usize;
    let area = usize::from(read_u8(course + 0x120E));
    let block = ((settings >> 4) & 0xF) as f32;
    let tile_size = read_f32(constants);
    let files = read_u32(0x8042_9E98) as usize;
    let scaled = tile_size * block;
    let file = files.wrapping_add(area * 944);
    let low = (settings & 0xF) as f32;
    let loaded = read_u32(file + 0x2C);
    let half = scaled + low;
    let file = if loaded != 0 { file } else { 0 };
    let id = u32::from(read_u8(this + 0x349));
    let range = call3(0x8008_E410, file as u32, id, 0) as usize;
    let top = read_u16(range + 2);
    let section = settings & 0xF000_0000;
    let factor = read_f32(constants + 4);
    write_f32(at(0x38), f32::from(top));
    let bottom = i32::from(read_u16(range + 2)) + i32::from(read_u16(range + 6));
    write_f32(at(0x3C), bottom as f32);
    let left = read_u16(range);
    write_f32(at(0x40), f32::from(left));
    let right = i32::from(read_u16(range)) + i32::from(read_u16(range + 4));
    write_f32(at(0x44), right as f32);
    let y = read_f32(this + 0xB0);
    let y_scaled = factor * y;
    write_f32(at(0x1C), y_scaled);
    if section != 0 {
        let tile_size = read_f32(constants);
        let low_edge = y_scaled - tile_size;
        write_f32(at(0x18), low_edge);
        write_f32(at(0x10), low_edge - half);
        let bottom = i32::from(read_u16(range + 2)) + i32::from(read_u16(range + 6));
        write_u16(at(0x48), 16);
        write_f32(at(0x1C), bottom as f32);
        write_f32(at(0x14), bottom as f32);
        if settings & 0x1000 == 0 {
            write_u16(at(0x48), 16 | 0x100);
        }
    } else {
        let top = f32::from(read_u16(range + 2));
        write_f32(at(0x14), y_scaled + half);
        write_u16(at(0x48), 32);
        write_f32(at(0x18), top);
        write_f32(at(0x10), top);
        if settings & 0x1000 == 0 {
            write_u16(at(0x48), 32 | 0x200);
        }
    }
    match (settings >> 24) & 0xF {
        0 => {
            let flags = read_u16(at(0x48));
            write_u16(at(0x48), flags | 0x1000);
        }
        1 => {
            let flags = read_u16(at(0x48));
            write_u16(at(0x48), flags | 0x2000);
        }
        2 => {
            let flags = read_u16(at(0x48));
            write_u16(at(0x48), flags | 0x4000);
        }
        _ => {}
    }
    let profile = read_u16(this + 8);
    if profile == 0xEC || profile == 0xEE {
        if profile == 0xEE {
            let flags = read_u16(at(0x48));
            write_u16(at(0x48), flags | 0x8);
        }
        let x = read_f32(this + 0xAC);
        let margin = read_f32(constants + 8);
        let height = read_f32(constants + 0xC);
        let layer = (settings >> 8) & 0xF;
        let edge = x - margin;
        write_f32(at(0xC), height);
        let manager = read_u32(0x8042_9DD0);
        write_f32(at(0x8), edge);
        let id = u32::from(read_u8(this + 0x349));
        call5(0x8007_D930, manager, at(0x8) as u32, id, 1, layer);
    }
    let profile = read_u16(this + 8);
    if profile == 0xED || profile == 0xEF {
        if profile == 0xEF {
            let flags = read_u16(at(0x48));
            write_u16(at(0x48), flags | 0x8);
        }
        let height = read_f32(constants + 0xC);
        write_f32(at(0x8), height);
        let margin = read_f32(constants + 8);
        let layer = (settings >> 8) & 0xF;
        let x = read_f32(this + 0xAC);
        let manager = read_u32(0x8042_9DD0);
        write_f32(at(0xC), margin + x);
        let id = u32::from(read_u8(this + 0x349));
        call5(0x8007_D930, manager, at(0x8) as u32, id, 2, layer);
    }
    let marker = read_u32(0x8042_9D14) as usize;
    if marker != 0 {
        let bits = read_u8(marker);
        write_u8(marker, bits | 1);
    }
    1
}

/// Contact with a player: stomp, scare or turn around, depending on state.
///
/// # Original (untabled)
/// - Address: `0x80AC23F0` (`d_enemiesNP`), 356 bytes.
pub unsafe fn player_contact_80ac23f0(this: usize, mine: usize, theirs: usize) {
    let states = platform::rel(0x80B7_5978u32);
    let other = read_u32(theirs + 4) as usize;
    if in_state(this, states + 228)
        && read_u32(theirs + 0x34) & 0x200 != 0
        && read_u16(other + 8) != 0xDD
    {
        let method = virtual_method(this, 0x60, 0x12C);
        if call3(method, this as u32, mine as u32, theirs as u32) != 0 {
            let bits = read_u8(theirs + 0xA1);
            write_u8(theirs + 0xA1, bits | 2);
            return;
        }
    }
    if in_state(this, states + 40) {
        let direction = read_u8(this + 0x348);
        let x = read_f32(mine + 0x5C);
        let limit = platform::rel(0x80B3_027Cusize);
        let turn = (direction == 1 && x > read_f32(limit))
            || (direction == 0 && x < read_f32(limit));
        if turn {
            change_state(this, states + 104);
        }
    } else {
        call3(0x8009_5C10, this as u32, mine as u32, theirs as u32);
    }
}

/// Faces the walker, rebuilds its matrix and effect and enters `state`.
unsafe fn turn_and_walk(this: usize, facing: u8, direction: i8, state: u32) {
    write_u8(this + 0x348, facing);
    call1(platform::rel(0x80AC_1920usize), this as u32);
    call1(platform::rel(0x80AC_1B00usize), this as u32);
    change_state(this, state);
    write_u8(this + 0x38D, direction as u8);
}

/// Contact with a player: carry, kick, stomp or damage, depending on state.
///
/// # Original (untabled)
/// - Address: `0x80AC2560` (`d_enemiesNP`), 788 bytes.
pub unsafe fn player_contact_80ac2560(this: usize, mine: usize, theirs: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let other = read_u32(theirs + 4) as usize;
    let states = platform::rel(0x80B7_5978u32);
    let constants = platform::rel(0x80B3_0200usize);
    let method = virtual_method(other, 0x60, 0x6C);
    let player = call1(method, other as u32) as usize;
    let number = read_u8(player) as i8;
    if (number as i32 as u32) >= 4 {
        return;
    }
    let carried = read_u32(other + 0x2A78);
    if call1(0x8016_2D00, carried) == this as u32 {
        return;
    }
    let x = read_f32(mine + 0x50);
    let limit = read_f32(constants + 0x7C);
    let facing: u8 = if x >= limit { 0 } else { 1 };
    if in_state(this, states + 168) {
        if call2(0x8009_6330, this as u32, other as u32) != 0 {
            let a = read_f32(constants + 0x7C);
            let b = read_f32(constants + 0xF0);
            let c = read_f32(constants + 0xF4);
            write_f32(this + 0x5EC, a);
            write_f32(this + 0x5F0, b);
            write_f32(this + 0x5F4, c);
            change_state(this, states + 228);
        } else {
            turn_and_walk(this, facing, number, states + 360);
        }
    } else if in_state(this, states + 296) || in_state(this, states + 360) {
        turn_and_walk(this, facing, number, states + 360);
    } else if in_state(this, states + 228) {
        let result = call4(0x8009_64A0, this as u32, mine as u32, theirs as u32, 0);
        if result == 1 || result == 3 {
            call2(platform::rel(0x80AC_1BF0usize), this as u32, other as u32);
        }
    } else {
        let result = call4(0x8009_64A0, this as u32, mine as u32, theirs as u32, 0);
        if result == 0 {
            call3(0x8009_5C20, this as u32, mine as u32, theirs as u32);
        } else if result == 1 || result == 3 {
            let manager = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, stack as u32, (this + 172) as u32);
            call4(0x8019_7F00, manager, 522, stack as u32, 0);
            call1(platform::rel(0x80AC_1920usize), this as u32);
            call1(platform::rel(0x80AC_1B00usize), this as u32);
            let zero = read_f32(constants + 0x7C);
            write_u8(this + 0x5FB, 25);
            write_f32(this + 0xE8, zero);
            write_f32(this + 0xEC, zero);
            write_f32(this + 0xF0, zero);
            call1(platform::rel(0x80AC_1D00usize), this as u32);
            change_state(this, states + 168);
        }
    }
}

/// Ice hit: in its wound-up state it restarts and drops whoever carries it.
///
/// # Original (untabled)
/// - Address: `0x80AC2C40` (`d_enemiesNP`), 384 bytes.
pub unsafe fn ice_contact_80ac2c40(this: usize, mine: usize, theirs: usize) -> u32 {
    if !in_state(this, platform::rel(0x80B7_5A5Cu32)) {
        return call3(0x800A_0A30, this as u32, mine as u32, theirs as u32);
    }
    if read_u32(this + 0x490) != 0 {
        return 1;
    }
    let holder = read_u8(this + 0x38D) as i8 as i32 as u32;
    if holder < 4 {
        let player = call1(0x8005_F900, holder) as usize;
        if player != 0 {
            let direction = read_u8(player + 0x348);
            write_u8(this + 0x348, direction);
        }
    }
    change_state(this, platform::rel(0x80B7_5A20u32));
    let other = read_u32(theirs + 4) as usize;
    let direction = read_u8(this + 0x348);
    write_u8(this + 0x480, direction);
    for slot in 0..4u32 {
        let player = call1(0x8005_F900, slot);
        if player != 0 {
            let carried = read_u32(player as usize + 0x2A78);
            if call1(0x8016_2D00, carried) == this as u32 {
                call2(0x8012_E510, player, this as u32);
                break;
            }
        }
    }
    let method = virtual_method(other, 0x60, 0x6C);
    let player = call1(method, other as u32) as usize;
    let number = read_u8(player) as i8 as i32 as u32;
    write_u32(this + 0x4B4, number);
    let method = virtual_method(this, 0x394, 0x30);
    call2(method, (this + 916) as u32, 0x8035_8004);
    write_u8(this + 0x38D, 0xFF);
    1
}
