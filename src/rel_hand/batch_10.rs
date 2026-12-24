//! `d_en_bossNP` functions written by hand from the listings (batch 10): static
//! initialisers and state functions with loops and shared tails.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, read_f32, read_u32, read_u8, write_f32, write_u16, write_u32,
    write_u8,
};
use crate::rel_fill::fctiwz;

/// Address of the virtual method in `slot` of the object whose vtable pointer is at `object`.
unsafe fn vmethod(object: usize, slot: usize) -> usize {
    let vtable = read_u32(object) as usize;
    read_u32(vtable + slot) as usize
}

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// `fctiwz` then `stfd` to the stack at `at`; the integer is the word at `at + 4`.
unsafe fn store_fctiwz(at: usize, value: f32) {
    write_u32(at, 0xFFF8_0000);
    write_u32(at + 4, fctiwz(value));
}

/// Calls virtual slot `+0x1C` of the sub-object at `this + 0x604`.
unsafe fn run_slot_1c(this: usize) {
    let method = vmethod(this + 0x604, 0x1C);
    call1(method, (this + 0x604) as u32);
}

/// Calls virtual slot `+0x24` of the sub-object at `this + 0x544` with `id`.
unsafe fn play_544(this: usize, id: u32) {
    let method = vmethod(this + 0x544, 0x24);
    call3(method, (this + 0x544) as u32, id, 0);
}

/// Stores `values` to the stack at `stack`, then to the table at `table`.
unsafe fn store_floats(stack: usize, table: usize, values: &[f32]) {
    for (i, value) in values.iter().enumerate() {
        write_f32(stack + i * 4, *value);
    }
    for (i, value) in values.iter().enumerate() {
        write_f32(table + i * 4, *value);
    }
}

/// Builds one state object from nine words at `src` (staged in the frame at `slot`)
/// and pushes it on the state list.
unsafe fn register_state(
    src: usize,
    slot: usize,
    getter: usize,
    object: usize,
    name: usize,
    vtable: usize,
    runner: usize,
    node: usize,
    before_staging: impl FnOnce(),
) {
    let mut words = [0u32; 9];
    for (i, word) in words.iter_mut().enumerate() {
        *word = read_u32(src + i * 4);
    }
    before_staging();
    for (i, word) in words.iter().enumerate() {
        write_u32(slot + i * 4, *word);
    }
    let method_call = platform::guest_fn!(getter, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(
        (src + 24) as u32,
        words[7],
        words[6],
        words[5],
        words[4],
        words[3],
        words[2],
        words[1],
    );
    call2(0x8015_F7C0, object as u32, name as u32);
    let w6 = read_u32(slot + 0x18);
    let w7 = read_u32(slot + 0x1C);
    let w8 = read_u32(slot + 0x20);
    let w3 = read_u32(slot + 0xC);
    let w4 = read_u32(slot + 0x10);
    let w5 = read_u32(slot + 0x14);
    let w0 = read_u32(slot);
    let w1 = read_u32(slot + 4);
    let w2 = read_u32(slot + 8);
    write_u32(object + 0xC, w6);
    write_u32(object + 0x10, w7);
    write_u32(object + 0x14, w8);
    write_u32(object + 0x18, w3);
    write_u32(object + 0x1C, w4);
    write_u32(object + 0x20, w5);
    write_u32(object + 0x24, w0);
    write_u32(object + 0x28, w1);
    write_u32(object + 0x2C, w2);
    write_u32(object, vtable as u32);
    write_u32(object + 0x30, result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(object as u32, runner as u32, node as u32, w1, w0, w5, w4, w3);
}

/// Stores the default words that `init_states_80c1fb30` writes while staging its first state.
unsafe fn store_default_ids() {
    let base = platform::rel(0x80C6_E500usize);
    write_u32(base, 1097);
    for offset in [0x8, 0x10, 0x18, 0x20, 0x28, 0x30, 0x38, 0x40] {
        write_u32(base + offset, 1097);
    }
    write_u32(base + 0x48, 1243);
    write_u32(base + 0x50, 1245);
    for offset in [0x58, 0x60, 0x68, 0x70] {
        write_u32(base + offset, 1097);
    }
}

/// Static initialiser: registers 24 states and fills a float table once.
///
/// # Original (untabled)
/// - Address: `0x80C1FB30` (`d_en_bossNP`), 5612 bytes.
pub unsafe fn init_states_80c1fb30() {
    // The original's frame of 0x4C0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 302]);
    let stack = locals.as_mut_ptr() as usize;

    // (value getter, state name)
    let states: [(usize, usize); 24] = [
        (0x80C2_12D0, 0x80C6_0CF0),
        (0x80C2_12C0, 0x80C6_0D14),
        (0x80C2_12B0, 0x80C6_0D38),
        (0x80C1_C6C0, 0x80C6_0D64),
        (0x80C1_C6D0, 0x80C6_0D8C),
        (0x80C1_C6E0, 0x80C6_0DB0),
        (0x80C1_C6F0, 0x80C6_0DD4),
        (0x80C2_12A0, 0x80C6_0DF8),
        (0x80C2_1290, 0x80C6_0E20),
        (0x80C2_1280, 0x80C6_0E44),
        (0x80C2_1270, 0x80C6_0E68),
        (0x80C2_1260, 0x80C6_0E8C),
        (0x80C2_1250, 0x80C6_0EB0),
        (0x80C2_1240, 0x80C6_0ED4),
        (0x80C2_1230, 0x80C6_0EF8),
        (0x80C2_1220, 0x80C6_0F1C),
        (0x80C2_1210, 0x80C6_0F40),
        (0x80C2_1200, 0x80C6_0F64),
        (0x80C2_11F0, 0x80C6_0F8C),
        (0x80C1_C700, 0x80C6_0FB0),
        (0x80C1_C710, 0x80C6_0FD4),
        (0x80C2_11E0, 0x80C6_1000),
        (0x80C1_C720, 0x80C6_1028),
        (0x80C1_C730, 0x80C6_1054),
    ];
    for (k, (getter, name)) in states.iter().enumerate() {
        register_state(
            platform::rel(0x80C6_0990usize) + k * 36,
            stack + 0x3C8 - k * 0x24,
            platform::rel(*getter),
            platform::rel(0x80C6_E584usize) + k * 64,
            platform::rel(*name),
            platform::rel(0x80C6_1080usize),
            platform::rel(0x80C2_1180usize),
            platform::rel(0x80C6_E578usize) + k * 64,
            || {
                if k == 0 {
                    store_default_ids();
                }
            },
        );
    }

    let guard = platform::rel(0x80C6_EB78usize);
    if read_u8(guard) == 0 {
        let source = platform::rel(0x80C5_7BA0usize);
        let f = |offset: usize| read_f32(source + offset);
        let f28 = f(0x4C);
        let f22 = f(0x8C);
        let f30 = f(0xA8);
        let f8 = f(0xC0);
        let f6 = f(0xC8);
        let f4 = f(0xD0);
        let f3 = f(0x5C);
        let f0 = f(0xD8);
        let f23 = f(0x90);
        let f24 = f(0x94);
        let f25 = f(0x98);
        let f26 = f(0x9C);
        let f27 = f(0xA0);
        let f29 = f(0xA4);
        let f31 = f(0x88);
        let f13 = f(0xAC);
        let f12 = f(0xB0);
        let f11 = f(0xB4);
        let f10 = f(0xB8);
        let f9 = f(0xBC);
        let f7 = f(0xC4);
        let f5 = f(0xCC);
        let f2 = f(0xD4);
        let f1 = f(0x54);
        let table = platform::rel(0x80C6_00C0usize);
        store_floats(stack + 0x80, table + 0x18, &[f22, f23, f22]);
        store_floats(stack + 0x60, table + 0x44, &[f24, f25]);
        store_floats(stack + 0x58, table + 0x4C, &[f26, f27]);
        store_floats(stack + 0x74, table + 0x60, &[f28, f29, f28]);
        store_floats(stack + 0x50, table + 0x80, &[f28, f30]);
        store_floats(stack + 0x48, table + 0x88, &[f31, f30]);
        store_floats(stack + 0x40, table + 0x90, &[f13, f12]);
        store_floats(stack + 0x38, table + 0x98, &[f11, f10]);
        store_floats(stack + 0x30, table + 0xA0, &[f9, f8]);
        store_floats(stack + 0x28, table + 0xA8, &[f7, f6]);
        store_floats(stack + 0x20, table + 0xB0, &[f5, f4]);
        store_floats(stack + 0x18, table + 0xB8, &[f3, f6]);
        store_floats(stack + 0x68, table + 0xC4, &[f28, f3, f28]);
        store_floats(stack + 0x10, table + 0xE8, &[f2, f1]);
        store_floats(stack + 0x8, table + 0xFC, &[f8, f0]);
        store_floats(stack, table + 0x104, &[f0, f4]);
        write_u8(guard, 1);
    }
}

/// In mode 2, calls `0x8008C2C0` on each part, then runs the base handler.
///
/// # Original (untabled)
/// - Address: `0x80C222E0` (`d_en_bossNP`), 124 bytes.
pub unsafe fn post_execute_parts_80c222e0(this: usize, mode: u32) -> u32 {
    if mode as i32 == 2 {
        let count = read_u32(platform::rel(0x80C6_13D8usize) + 0xA4) as i32;
        let mut i = 0i32;
        while i < count {
            let part = read_u32(this + 0xF94).wrapping_add((i as u32).wrapping_mul(164));
            call1(0x8008_C2C0, part);
            i += 1;
        }
    }
    call2(0x8009_8900, this as u32, mode)
}

/// Calls `0x8008C380` on each part and deletes the part array.
///
/// # Original (untabled)
/// - Address: `0x80C22710` (`d_en_bossNP`), 136 bytes.
pub unsafe fn delete_parts_80c22710(this: usize) -> u32 {
    let count = read_u32(platform::rel(0x80C6_13D8usize) + 0xA4) as i32;
    let mut i = 0i32;
    while i < count {
        let part = read_u32(this + 0xF94).wrapping_add((i as u32).wrapping_mul(164));
        call1(0x8008_C380, part);
        i += 1;
    }
    let parts = read_u32(this + 0xF94);
    call2(0x802D_CB10, parts, 0x8008_C260);
    1
}

/// Sets both animations, resets every part and clears flag `0x200` at `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C24490` (`d_en_bossNP`), 228 bytes.
pub unsafe fn start_anims_80c24490(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let name = platform::rel(0x80C6_1150u32);
    let clip = call2(0x8023_A0B0, (this + 0x600) as u32, name);
    let data = platform::rel(0x80C6_13D8usize);
    write_u32(stack + 4, clip);
    let f1 = read_f32(platform::rel(0x80C5_7CE8usize));
    let f2 = read_f32(data + 0x18);
    platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32)(
        (this + 0x604) as u32,
        (this + 0x644) as u32,
        (stack + 4) as u32,
        0,
        f1,
        f2,
    );
    let pattern = call2(0x8023_A200, (this + 0x600) as u32, name);
    write_u32(stack, pattern);
    let f1 = read_f32(platform::rel(0x80C5_7CE8usize));
    let f2 = read_f32(data + 0x18);
    platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32)(
        (this + 0x604) as u32,
        (this + 0x6A8) as u32,
        stack as u32,
        0,
        0,
        f1,
        f2,
    );
    let count = read_u32(data + 0xA4) as i32;
    let mut i = 0i32;
    while i < count {
        let part = read_u32(this + 0xF94).wrapping_add((i as u32).wrapping_mul(164));
        call1(0x8008_C380, part);
        i += 1;
    }
    let flags = read_u32(this + 0x120);
    write_u32(this + 0x120, flags & !0x200);
}

/// Calls `0x8008C330` on each part.
///
/// # Original (untabled)
/// - Address: `0x80C245F0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn update_parts_80c245f0(this: usize) {
    let count = read_u32(platform::rel(0x80C6_13D8usize) + 0xA4) as i32;
    let mut i = 0i32;
    while i < count {
        let part = read_u32(this + 0xF94).wrapping_add((i as u32).wrapping_mul(164));
        call1(0x8008_C330, part);
        i += 1;
    }
}

/// Starts the animation, resets every part and lowers `+0xB0` to the joint height.
///
/// # Original (untabled)
/// - Address: `0x80C249A0` (`d_en_bossNP`), 260 bytes.
pub unsafe fn enter_80c249a0(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let clip = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_11BCu32));
    let data = platform::rel(0x80C6_13D8usize);
    write_u32(stack, clip);
    let f1 = read_f32(platform::rel(0x80C5_7CE8usize));
    let f2 = read_f32(data + 0x18);
    platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32)(
        (this + 0x604) as u32,
        (this + 0x644) as u32,
        stack as u32,
        0,
        f1,
        f2,
    );
    let direction = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, direction);
    write_u32(this + 0x780, direction);
    write_u8(this + 0x746, 0);
    let count = read_u32(data + 0xA4) as i32;
    let mut i = 0i32;
    while i < count {
        let part = read_u32(this + 0xF94).wrapping_add((i as u32).wrapping_mul(164));
        call1(0x8008_C380, part);
        i += 1;
    }
    call4(0x800E_7880, (stack + 4) as u32, (this + 0x604) as u32, 20, 0x8037_7DC8);
    let joint_y = read_f32(stack + 8);
    let offset = read_f32(this + 0xD4);
    let y = read_f32(this + 0xB0);
    let new_y = platform::fsubs(f64::from(joint_y), f64::from(offset));
    if new_y > y {
        write_f32(this + 0xB0, new_y);
    }
    write_u32(this + 0x710, -1i32 as u32);
    write_u32(this + 0x778, 0);
}

/// Starts all five animations, resets size and motion, then plays the effects.
///
/// # Original (untabled)
/// - Address: `0x80C24EA0` (`d_en_bossNP`), 552 bytes.
pub unsafe fn enter_80c24ea0(this: usize) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(this + 0x76C, 1);
    write_u32(this + 0x770, 0);
    let res = (this + 0x600) as u32;
    let model = (this + 0x604) as u32;
    let name_a = platform::rel(0x80C6_11E8u32);
    let clip = call2(0x8023_A0B0, res, name_a);
    let data = platform::rel(0x80C6_13D8usize);
    let rate = platform::rel(0x80C5_7CE8usize);
    write_u32(stack + 0xC, clip);
    let (f1, f2) = (read_f32(rate), read_f32(data + 0x18));
    platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32)(
        model,
        (this + 0x644) as u32,
        (stack + 0xC) as u32,
        1,
        f1,
        f2,
    );
    let pattern = call2(0x8023_A200, res, name_a);
    write_u32(stack + 8, pattern);
    let (f1, f2) = (read_f32(rate), read_f32(data + 0x18));
    platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32)(
        model,
        (this + 0x6A8) as u32,
        (stack + 8) as u32,
        1,
        0,
        f1,
        f2,
    );
    let name_b = platform::rel(0x80C6_1164u32);
    let srt = call2(0x8023_A270, res, name_b);
    write_u32(stack + 4, srt);
    let (f1, f2) = (read_f32(rate), read_f32(data + 0x18));
    platform::guest_fn!(0x800E_7A80, fn(u32, u32, u32, u32, u32, f32, f32) -> u32)(
        model,
        (this + 0x6D4) as u32,
        (stack + 4) as u32,
        0,
        0,
        f1,
        f2,
    );
    let color = call2(0x8023_A190, res, name_b);
    write_u32(stack, color);
    let (f1, f2) = (read_f32(rate), read_f32(data + 0x18));
    platform::guest_fn!(0x800E_7B10, fn(u32, u32, u32, u32, u32, f32, f32) -> u32)(
        model,
        (this + 0x67C) as u32,
        stack as u32,
        0,
        1,
        f1,
        f2,
    );
    write_u32(this + 0x77C, 0);
    let flag = read_u8(0x8042_C1A0);
    write_u32(this + 0x780, 0);
    let zero = read_f32(rate);
    let sign = i32::from(flag as i8);
    write_u8(this + 0x746, 0);
    let scale = read_f32(data + 0x4);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let height = (f64::from(scale) * f64::from(read_f32(data + 0xC))) as f32;
    write_f32(this + 0xD0, zero);
    write_f32(this + 0xD4, height);
    write_f32(this + 0xD8, zero);
    write_u8(this + 0x348, 0);
    let angle = i32::from(platform::read_u16(data + 0x8) as i16);
    let angle = sign.wrapping_mul(angle);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x104, 0);
    write_u16(this + 0x102, angle as u16);
    let f1 = read_f32(data + 0x14);
    let f0 = read_f32(data + 0x10);
    let f1 = (f64::from(scale) * f64::from(f1)) as f32;
    let f0 = (f64::from(scale) * f64::from(f0)) as f32;
    write_f32(this + 0x320, zero);
    write_f32(this + 0x324, zero);
    write_f32(this + 0x318, f0);
    write_f32(this + 0x31C, f1);
    let value = read_u32(data + 0x48);
    write_u32(this + 0x70C, value);
    call1(0x800D_8A80, read_u32(0x8042_A008));
    call5(0x800D_8C60, read_u32(0x8042_A008), 19, 3, 0, 0);
    play_544(this, 1279);
    let y = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    let x = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
    write_f32(stack + 0x18, x);
    let sound = read_u32(0x8042_9D60);
    write_f32(stack + 0x1C, y);
    call2(0x8006_A3F0, (stack + 0x10) as u32, (stack + 0x18) as u32);
    call4(0x8019_8C30, sound, 1493, (stack + 0x10) as u32, 0);
    write_u32(this + 0x710, -1i32 as u32);
    write_u32(this + 0x778, 0);
}

/// Step 0 of the state: spawns the breath actors on their frames and ends with the animation.
///
/// # Original (untabled)
/// - Address: `0x80C250D0` (`d_en_bossNP`), 1228 bytes.
pub unsafe fn step_80c250d0(this: usize) {
    // The original's frame of 0xC0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    if read_u32(this + 0x778) != 0 {
        return;
    }
    let consts = platform::rel(0x80C5_7CE8usize);
    run_slot_1c(this);
    let method = vmethod(this + 0x6A8, 0x14);
    call1(method, (this + 0x6A8) as u32);

    let data = platform::rel(0x80C6_13D8usize);
    let timer = read_u32(this + 0x710) as i32;
    if timer < read_u32(data + 0x868) as i32 {
        let camera = read_u32(0x8042_9E00) as usize;
        let top = read_f32(camera + 0x3C);
        let height = read_f32(camera + 0x44);
        let edge = platform::fsubs(f64::from(top), f64::from(height));
        for i in 0..2u32 {
            let kind = call1(0x800B_2ED0, 2) as i32;
            let base_x = read_f32(data + 0x86C);
            let random = platform::guest_fn!(0x800B_2F50, fn() -> f32)();
            let spread = read_f32(data + 0x870);
            let x = read_f32(this + 0xAC);
            let spread = (f64::from(random) * f64::from(spread)) as f32;
            let base_y = read_f32(data + 0x874);
            let x = platform::fadds(f64::from(base_x), f64::from(x));
            let y = platform::fadds(f64::from(base_y), f64::from(edge));
            let x = platform::fadds(f64::from(spread), f64::from(x));
            write_f32(stack + 0x64, y);
            write_f32(stack + 0x60, x);
            let z = if kind == 0 {
                read_f32(consts + 0x70)
            } else if kind == 1 {
                read_f32(consts + 0x74)
            } else {
                read_f32(consts + 0x4)
            };
            let high_a = read_f32(data + 0x87C);
            let low_a = read_f32(data + 0x878);
            let high_b = read_f32(data + 0x884);
            let low_b = read_f32(data + 0x880);
            write_f32(stack + 0x68, z);
            write_f32(stack + 0x10, low_a);
            write_f32(stack + 0x14, high_a);
            write_f32(stack + 0x8, low_b);
            write_f32(stack + 0xC, high_b);
            let lerp = platform::guest_fn!(platform::rel(0x80C0_5CB0usize), fn(f32, u32, u32) -> f32);
            let t = platform::guest_fn!(0x800B_2EF0, fn() -> f32)();
            let speed_a = lerp(t, (stack + 0x14) as u32, (stack + 0xC) as u32);
            let t = platform::guest_fn!(0x800B_2EF0, fn() -> f32)();
            let speed_b = lerp(t, (stack + 0x10) as u32, (stack + 0x8) as u32);
            write_f32(stack, speed_b);
            write_f32(stack + 0x4, speed_a);
            store_fctiwz(stack + 0x78, speed_a);
            store_fctiwz(stack + 0x70, speed_b);
            let a = read_u32(stack + 0x7C) as u8 as i8 as i32 as u32;
            let b = read_u32(stack + 0x74) as u8 as i8 as i32 as u32;
            let flag = if i == 0 { 0 } else { u32::from(i == 1) };
            let param = (b << 16) | ((a << 8) | flag);
            let actor = call5(0x8006_4610, 275, param, (stack + 0x60) as u32, 0, 0) as usize;
            let method = vmethod(actor + 0x394, 0x18);
            call2(method, (actor + 0x394) as u32, platform::rel(0x8082_9074u32));
        }
    }

    let timer = read_u32(this + 0x710) as i32;
    let first = read_u32(data + 0x888) as i32;
    let last = read_u32(data + 0x88C) as i32;
    if timer >= first && timer <= last {
        call4(0x800E_7880, (stack + 0x54) as u32, (this + 0x604) as u32, 17, 0x8037_7DC8);
        let z = read_f32(consts + 0x6C);
        write_f32(stack + 0x5C, z);
        let method = vmethod(this + 0x9E0, 0xA0);
        call6(method, (this + 0x9E0) as u32, platform::rel(0x80C6_11F4u32), 0, (stack + 0x54) as u32, 0, 0);
        let vz = read_f32(data + 0x89C);
        let vy = read_f32(data + 0x898);
        let vx = read_f32(data + 0x894);
        write_f32(stack + 0x48, vx);
        write_f32(stack + 0x4C, vy);
        write_f32(stack + 0x50, vz);
        let method = vmethod(this + 0x9E0, 0x74);
        call4(method, (this + 0x9E0) as u32, (stack + 0x48) as u32, 0, 3);
        let vtable = read_u32(this + 0x9E0) as usize;
        let rate = read_f32(data + 0x890);
        let method = read_u32(vtable + 0x2C) as usize;
        platform::guest_fn!(method, fn(u32, u32, f32) -> u32)((this + 0x9E0) as u32, 3, rate);
        if read_u32(this + 0x710) as i32 == last {
            call5(0x800D_8C60, read_u32(0x8042_A008), 20, 3, 0, 0);
        }
    }

    if read_u32(this + 0x710) == read_u32(data + 0x8A0) {
        play_544(this, 1280);
    }

    let timer = read_u32(this + 0x710) as i32;
    let first = read_u32(data + 0x8A4) as i32;
    let last = read_u32(data + 0x8A8) as i32;
    if timer >= first && timer <= last {
        if timer == first {
            let effects = read_u32(0x8042_A008);
            if read_u8(effects as usize + 0x38) != 0 {
                call1(0x800D_8A80, effects);
            }
            call4(0x800D_8960, read_u32(0x8042_A008), 0, 3, 0);
            call5(0x8006_4610, 121, 0x1000_0001, 0, 0, 0);
            call4(0x800E_7880, (stack + 0x3C) as u32, (this + 0x604) as u32, 49, (data + 2424) as u32);
            let direction = read_u32(this + 0x76C);
            let entry = data.wrapping_add(direction.wrapping_mul(12) as usize);
            let vz = read_f32(entry + 0x968);
            let vy = read_f32(entry + 0x964);
            let vx = read_f32(entry + 0x960);
            write_f32(stack + 0x30, vx);
            write_f32(stack + 0x34, vy);
            write_f32(stack + 0x38, vz);
            let method = vmethod(this + 0xE80, 0xA0);
            call6(
                method,
                (this + 0xE80) as u32,
                platform::rel(0x80C6_1208u32),
                0,
                (stack + 0x3C) as u32,
                0,
                (stack + 0x30) as u32,
            );
        }
        call4(0x800E_7880, (stack + 0x24) as u32, (this + 0x604) as u32, 49, (data + 2424) as u32);
        let direction = read_u32(this + 0x76C);
        let entry = data.wrapping_add(direction.wrapping_mul(12) as usize);
        let vz = read_f32(entry + 0x968);
        let vy = read_f32(entry + 0x964);
        let vx = read_f32(entry + 0x960);
        write_f32(stack + 0x18, vx);
        write_f32(stack + 0x1C, vy);
        write_f32(stack + 0x20, vz);
        let method = vmethod(this + 0xE80, 0xB0);
        call4(method, (this + 0xE80) as u32, (stack + 0x24) as u32, 0, (stack + 0x18) as u32);
        if read_u32(this + 0x710) as i32 == last {
            call1(0x800D_8A80, read_u32(0x8042_A008));
            let result = call2(0x8016_2D50, 121, 0);
            call1(0x8016_2510, result);
        }
    }

    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        let zero = read_f32(consts);
        let scale = read_f32(data + 0x4);
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        let height = (f64::from(scale) * f64::from(read_f32(data + 0xC))) as f32;
        write_f32(this + 0xD0, zero);
        write_f32(this + 0xD4, height);
        write_f32(this + 0xD8, zero);
        call1(0x800D_8A80, read_u32(0x8042_A008));
        write_u32(this + 0x778, 1);
    }
}

/// Step 3 of the state: the timed effects, sounds and debris, then on to step 4.
///
/// # Original (untabled)
/// - Address: `0x80C256A0` (`d_en_bossNP`), 1548 bytes.
pub unsafe fn step_80c256a0(this: usize) {
    // The original's frame of 0xB0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    if read_u32(this + 0x778) as i32 != 3 {
        return;
    }
    let consts = platform::rel(0x80C5_7CE8usize);
    let names = platform::rel(0x80C6_10E8usize);
    let data = platform::rel(0x80C6_13D8usize);
    run_slot_1c(this);
    let method = vmethod(this + 0x6A8, 0x14);
    call1(method, (this + 0x6A8) as u32);

    let timer = read_u32(this + 0x710) as i32;
    if timer < read_u32(data + 0x91C) as i32 {
        let x = read_f32(this + 0xAC);
        let camera = read_u32(0x8042_9E00) as usize;
        let z = read_f32(consts + 0x6C);
        let y = read_f32(camera + 0x3C);
        write_f32(stack + 0x60, y);
        write_f32(stack + 0x5C, x);
        write_f32(stack + 0x64, z);
        let method = vmethod(this + 0xC30, 0xA0);
        call6(method, (this + 0xC30) as u32, (names + 308) as u32, 0, (stack + 0x5C) as u32, 0, 0);
    }

    let timer = read_u32(this + 0x710) as i32;
    if timer < read_u32(data + 0x8C8) as i32 {
        let side = read_u32(this + 0x770);
        let offset = read_f32(data + 0x860);
        let x = read_f32(this + 0xAC);
        let entry = this.wrapping_add((side << 2) as usize);
        let z = read_f32(consts + 0x78);
        let y = read_f32(entry + 0x764);
        let y = platform::fadds(f64::from(y), f64::from(offset));
        write_f32(stack + 0x50, x);
        write_f32(stack + 0x54, y);
        write_f32(stack + 0x58, z);
        let method = vmethod(this + 0xD58, 0xA0);
        call6(method, (this + 0xD58) as u32, (names + 328) as u32, 0, (stack + 0x50) as u32, 0, 0);
    }

    if read_u32(this + 0x710) == read_u32(data + 0x8CC) {
        play_544(this, 1282);
    }
    if read_u32(this + 0x710) == read_u32(data + 0x8D0) {
        play_544(this, 1283);
    }

    let check_water = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    if read_u32(this + 0x710) == read_u32(data + 0x8D4) {
        let y = read_f32(this + 0xB0);
        write_f32(stack + 0xC, y);
        let x = read_f32(this + 0xAC);
        let layer = u32::from(read_u8(this + 0x38F));
        if check_water(layer, (stack + 0xC) as u32, x, y) == 3 {
            let x = read_f32(this + 0xAC);
            let y = read_f32(stack + 0xC);
            let z = read_f32(consts + 0x78);
            write_f32(stack + 0x44, x);
            write_f32(stack + 0x48, y);
            write_f32(stack + 0x4C, z);
            call5(0x8016_C890, (names + 344) as u32, 0, (stack + 0x44) as u32, 0, 0);
            call5(0x800D_8C60, read_u32(0x8042_A008), 18, 7, 0, 0);
            let sound = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, (stack + 0x18) as u32, (stack + 0x44) as u32);
            call4(0x8019_8C30, sound, 1495, (stack + 0x18) as u32, 0);
        }
    }

    let timer = read_u32(this + 0x710) as i32;
    let first = read_u32(data + 0x90C) as i32;
    let middle = read_u32(data + 0x910) as i32;
    let last = read_u32(data + 0x914) as i32;
    if timer >= first && timer <= last {
        if timer == first {
            call1(0x800D_8A80, read_u32(0x8042_A008));
            call4(0x800D_8960, read_u32(0x8042_A008), 1, 3, 0);
            call5(0x800D_8C60, read_u32(0x8042_A008), 17, 7, 0, 0);
            play_544(this, 1284);
        }
        if read_u32(this + 0x710) as i32 == middle {
            call1(0x800D_8A80, read_u32(0x8042_A008));
            call4(0x800D_8960, read_u32(0x8042_A008), 2, 3, 0);
        }
        if read_u32(this + 0x710) as i32 == last {
            call1(0x800D_8A80, read_u32(0x8042_A008));
            call5(0x800D_8C60, read_u32(0x8042_A008), 22, 3, 0, 0);
            play_544(this, 1491);
        }
    }

    if read_u32(this + 0x710) == read_u32(data + 0x8D8) {
        let y = read_f32(this + 0xB0);
        write_f32(stack + 0x8, y);
        let x = read_f32(this + 0xAC);
        let layer = u32::from(read_u8(this + 0x38F));
        if check_water(layer, (stack + 0x8) as u32, x, y) == 3 {
            let x = read_f32(this + 0xAC);
            let y = read_f32(stack + 0x8);
            let z = read_f32(consts + 0x78);
            write_f32(stack + 0x38, x);
            write_f32(stack + 0x3C, y);
            write_f32(stack + 0x40, z);
            call5(0x8016_C890, (names + 364) as u32, 0, (stack + 0x38) as u32, 0, 0);
            let sound = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, (stack + 0x10) as u32, (stack + 0x38) as u32);
            call4(0x8019_8C30, sound, 1496, (stack + 0x10) as u32, 0);
        }
    }

    if read_u32(this + 0x710) == read_u32(data + 0x918) {
        let x = read_f32(this + 0xAC);
        let camera = read_u32(0x8042_9E00) as usize;
        let z = read_f32(consts + 0x6C);
        let top = read_f32(camera + 0x3C);
        let bottom = read_f32(camera + 0x40);
        let y = platform::fsubs(f64::from(top), f64::from(bottom));
        write_f32(stack + 0x2C, x);
        write_f32(stack + 0x30, y);
        write_f32(stack + 0x34, z);
        call5(0x8016_C890, (names + 384) as u32, 0, (stack + 0x2C) as u32, 0, 0);
    }

    for i in 0..2u32 {
        let base = data + (i * 4) as usize;
        let timer = read_u32(this + 0x710) as i32;
        let start = read_u32(base + 0x8DC) as i32;
        let end = read_u32(base + 0x8FC) as i32;
        let step = read_u32(base + 0x8E4) as i32;
        if timer < start || timer >= end || timer.checked_rem(step).unwrap_or(timer) != 0 {
            continue;
        }
        let kind = call1(0x800B_2ED0, 3) as i32;
        let camera = read_u32(0x8042_9E00) as usize;
        let above = read_f32(base + 0x8F4);
        let top = read_f32(camera + 0x3C);
        let spread = read_f32(base + 0x8EC);
        let y = platform::fadds(f64::from(above), f64::from(top));
        let random = platform::guest_fn!(0x800B_2F50, fn() -> f32)();
        let spread = (f64::from(spread) * f64::from(random)) as f32;
        let x = read_f32(this + 0xAC);
        write_f32(stack + 0x24, y);
        let x = platform::fadds(f64::from(x), f64::from(spread));
        write_f32(stack + 0x20, x);
        let z = if kind == 0 {
            read_f32(consts + 0x70)
        } else if kind == 1 {
            read_f32(consts + 0x4)
        } else if kind == 2 {
            read_f32(consts + 0x74)
        } else {
            read_f32(consts + 0x4)
        };
        write_f32(stack + 0x28, z);
        let param = if i == 0 { 0 } else { u32::from(i == 1) };
        let actor = call5(0x8006_4610, 275, param, (stack + 0x20) as u32, 0, 0) as usize;
        let method = vmethod(actor + 0x394, 0x18);
        call2(method, (actor + 0x394) as u32, platform::rel(0x8082_90B4u32));
    }

    let low = read_u32(data + 0x904);
    let high = read_u32(data + 0x908);
    write_u32(stack + 0x4, low);
    write_u32(stack, high);
    if read_u32(this + 0x710) == low {
        let x = read_f32(this + 0xAC);
        let shake = read_u32(0x8042_9DD0);
        let y = read_f32(this + 0xB0);
        platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32) -> u32)(shake, 11, x, y);
    }
    let player = call2(0x8016_2D50, 23, 0) as usize;
    let volume = platform::guest_fn!(platform::rel(0x80C2_5CB0usize), fn(u32, u32, u32) -> f32)(
        (this + 0x710) as u32,
        stack as u32,
        (stack + 0x4) as u32,
    );
    write_f32(player + 0x9CC8, volume);
    let end = read_u32(data + 0x920) as i32;
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 && read_u32(this + 0x710) as i32 >= end {
        call1(0x800D_8A80, read_u32(0x8042_A008));
        let silent = read_f32(consts);
        write_f32(player + 0x9CC8, silent);
        write_u32(this + 0x774, 6);
        write_u32(this + 0x778, 4);
    }
}

/// Turns toward the target angle and plays the step effects on their frames.
///
/// # Original (untabled)
/// - Address: `0x80C25FC0` (`d_en_bossNP`), 420 bytes.
pub unsafe fn step_80c25fc0(this: usize) {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x80C6_10E8usize);
    run_slot_1c(this);
    let facing = usize::from(read_u8(this + 0x348));
    let sign = read_u8(0x8042_C1A0 + facing);
    let data = platform::rel(0x80C6_13D8usize);
    let target = i32::from(platform::read_u16(data + 0x8) as i16);
    let sign = i32::from(sign as i8);
    let step = i32::from(platform::read_u16(data + 0xA) as i16);
    let target = target.wrapping_mul(sign);
    write_u16(stack, target as u16);
    let step = step.wrapping_mul(sign) as i16;
    let angle = call3(platform::rel(0x80C1_2790usize), (this + 0x102) as u32, stack as u32, step as i32 as u32);
    write_u16(this + 0x102, angle as u16);

    let magic = read_f64(platform::rel(0x80C5_7CF8usize));
    let count = read_u32(data + 0x7AC) as i32;
    let mut i = 0i32;
    while i < count {
        let length = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32)((this + 0x644) as u32);
        let frame = read_u32(data + 0x7B0 + i as usize * 4);
        write_u32(stack + 0x10, 0x4330_0000);
        let timer = read_u32(this + 0x710);
        write_u32(stack + 0x14, frame ^ 0x8000_0000);
        let frame = platform::fsubs(read_f64(stack + 0x10), magic);
        store_fctiwz(stack + 0x18, (f64::from(frame) / f64::from(length)) as f32);
        if timer == read_u32(stack + 0x1C) {
            let effects = read_u32(0x8042_A008);
            let preset = read_u32(data + 0x7B8);
            call5(0x800D_8C60, effects, preset, 1, 0, 0);
            let node = if i == 0 {
                names + 416
            } else if i == 1 {
                names + 424
            } else {
                names + 432
            };
            call4(0x800E_78E0, (stack + 4) as u32, (this + 0x604) as u32, node as u32, 0x8037_7DC8);
            call5(0x8016_C890, (names + 440) as u32, 0, (stack + 4) as u32, 0, 0);
            play_544(this, 1476);
        }
        i += 1;
    }
    if platform::read_u16(stack) as i16 == platform::read_u16(this + 0x102) as i16 {
        call1(platform::rel(0x80C2_3FD0usize), this as u32);
    }
}

/// Walks: plays the footstep effects on their frames and ends with the animation.
///
/// # Original (untabled)
/// - Address: `0x80C26290` (`d_en_bossNP`), 600 bytes.
pub unsafe fn step_80c26290(this: usize) {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x80C6_10E8usize);
    run_slot_1c(this);
    let direction = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, direction);
    write_u32(this + 0x780, direction);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call2(0x8007_2CB0, (this + 0x1EC) as u32, 0) != 0 {
        let zero = read_f32(platform::rel(0x80C5_7CE8usize));
        write_f32(this + 0xE8, zero);
    }
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let zero = read_f32(platform::rel(0x80C5_7CE8usize));
        write_f32(this + 0xEC, zero);
    }

    let data = platform::rel(0x80C6_13D8usize);
    let magic = read_f64(platform::rel(0x80C5_7CF8usize));
    let count = read_u32(data + 0x7AC) as i32;
    let mut i = 0i32;
    while i < count {
        let length = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32)((this + 0x644) as u32);
        let frame = read_u32(data + 0x7B0 + i as usize * 4);
        write_u32(stack + 0x10, 0x4330_0000);
        let timer = read_u32(this + 0x710);
        write_u32(stack + 0x14, frame ^ 0x8000_0000);
        let frame = platform::fsubs(read_f64(stack + 0x10), magic);
        store_fctiwz(stack + 0x18, (f64::from(frame) / f64::from(length)) as f32);
        if timer == read_u32(stack + 0x1C) {
            let effects = read_u32(0x8042_A008);
            let preset = read_u32(data + 0x7B8);
            call5(0x800D_8C60, effects, preset, 1, 0, 0);
            let side = read_u8(this + 0x78C);
            let facing = read_u8(this + 0x348);
            let same = i32::from(side as i8) == i32::from(facing);
            let node = if same && i == 0 {
                names + 416
            } else if same && i == 1 {
                names + 424
            } else if !same && i == 0 {
                names + 424
            } else if !same && i == 1 {
                names + 416
            } else {
                names + 432
            };
            call4(0x800E_78E0, stack as u32, (this + 0x604) as u32, node as u32, (data + 1980) as u32);
            call5(0x8016_C890, (names + 440) as u32, 0, stack as u32, 0, 0);
            play_544(this, 1476);
        }
        i += 1;
    }
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        call1(platform::rel(0x80C2_3FD0usize), this as u32);
    }
}

/// Moves within the room limits, with timed effects, sounds and water splashes.
///
/// # Original (untabled)
/// - Address: `0x80C26610` (`d_en_bossNP`), 868 bytes.
pub unsafe fn step_80c26610(this: usize) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    run_slot_1c(this);
    write_u32(this + 0x77C, 0);
    let direction = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x780, direction);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);

    let side = read_u32(this + 0x770);
    let y = read_f32(this + 0xB0);
    let floor = read_f32(this.wrapping_add((side << 2) as usize) + 0x764);
    if y < floor {
        write_f32(this + 0xB0, floor);
    }
    let side = read_u32(this + 0x770);
    let x = read_f32(this + 0xAC);
    let wall = read_f32(this.wrapping_add((side << 2) as usize) + 0x758);
    if x >= wall {
        write_f32(this + 0xAC, wall);
    }

    let data = platform::rel(0x80C6_13D8usize);
    if read_u32(this + 0x774) as i32 == 5 {
        let side = read_u32(this + 0x770);
        let x = read_f32(this + 0xAC);
        let margin = read_f32(data + 0x8BC);
        let wall = read_f32(this.wrapping_add((side << 2) as usize) + 0x758);
        if platform::fadds(f64::from(margin), f64::from(wall)) < x {
            call1(platform::rel(0x80C2_3FD0usize), this as u32);
            return;
        }
    }

    let count = read_u32(data + 0x7D0) as i32;
    let mut i = 0i32;
    while i < count {
        if read_u32(this + 0x710) == read_u32(data + i as usize * 4 + 0x7D4) {
            call5(0x800D_8C60, read_u32(0x8042_A008), 6, 1, 0, 0);
            let side = read_u32(this + 0x770) as i32;
            if side == 0 {
                play_544(this, 1477);
            } else if side == 1 {
                play_544(this, 1478);
            }
        }
        i += 1;
    }

    let count = read_u32(data + 0x7E0) as i32;
    let mut i = 0i32;
    while i < count {
        let entry = data + i as usize * 4;
        if read_u32(this + 0x710) == read_u32(entry + 0x7E4) {
            let method_object = (this + 0x544) as u32;
            let vtable = read_u32(this + 0x544) as usize;
            let sound = read_u32(entry + 0x7F4);
            let method = read_u32(vtable + 0x24) as usize;
            call3(method, method_object, sound, 0);
        }
        i += 1;
    }

    let shake = platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32) -> u32);
    if read_u32(this + 0x770) as i32 == 1 && read_u32(this + 0x710) == read_u32(data + 0x804) {
        let offset = read_f32(data + 0x808);
        let x = read_f32(this + 0xAC);
        let manager = read_u32(0x8042_9DD0);
        let x = platform::fadds(f64::from(offset), f64::from(x));
        let y = read_f32(this + 0xB0);
        shake(manager, 10, x, y);
    }

    let check_water = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    if read_u32(this + 0x770) as i32 == 1 {
        let y = read_f32(this + 0xB0);
        write_f32(stack + 0x4, y);
        let x = read_f32(this + 0xAC);
        let layer = u32::from(read_u8(this + 0x38F));
        if check_water(layer, (stack + 0x4) as u32, x, y) == 3 {
            let x = read_f32(this + 0xAC);
            let z = read_f32(platform::rel(0x80C5_7D60usize));
            let y = read_f32(stack + 0x4);
            write_f32(stack + 0x14, x);
            write_f32(stack + 0x18, y);
            write_f32(stack + 0x1C, z);
            let method = vmethod(this + 0xB08, 0xA0);
            call6(method, (this + 0xB08) as u32, platform::rel(0x80C6_12B8u32), 0, (stack + 0x14) as u32, 0, 0);
        }
    }

    let side = read_u32(this + 0x770) as i32;
    let interval = read_u32(data + 0x810) as i32;
    if side == 1 {
        let timer = read_u32(this + 0x710) as i32;
        if timer.checked_rem(interval).unwrap_or(timer) == 0 {
            let random = platform::guest_fn!(0x800B_2F50, fn() -> f32)();
            let range = read_f32(data + 0x80C);
            let y = read_f32(this + 0xB0);
            let spread = (f64::from(random) * f64::from(range)) as f32;
            let x = read_f32(this + 0xAC);
            write_f32(stack, y);
            let x = platform::fadds(f64::from(x), f64::from(spread));
            let layer = u32::from(read_u8(this + 0x38F));
            if check_water(layer, stack as u32, x, y) == 3 {
                let y = read_f32(stack);
                let z = read_f32(platform::rel(0x80C5_7D60usize));
                write_f32(stack + 0x8, x);
                write_f32(stack + 0xC, y);
                write_f32(stack + 0x10, z);
                let method = vmethod(this + 0xB08, 0xA0);
                call6(method, (this + 0xB08) as u32, platform::rel(0x80C6_12C8u32), 0, (stack + 0x8) as u32, 0, 0);
            }
        }
    }

    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        call1(platform::rel(0x80C2_3FD0usize), this as u32);
    }
}

/// Jumps: works out the airtime, flies across, then lands.
///
/// # Original (untabled)
/// - Address: `0x80C26DC0` (`d_en_bossNP`), 964 bytes.
pub unsafe fn step_80c26dc0(this: usize) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x80C6_10E8usize);
    let data = platform::rel(0x80C6_13D8usize);
    let zero_at = platform::rel(0x80C5_7CE8usize);
    let set_anim = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let step = read_u32(this + 0x778) as i32;
    if step == 0 {
        run_slot_1c(this);
        if call1(0x8016_9020, (this + 0x644) as u32) == 0 {
            return;
        }
        let clip = call2(0x8023_A0B0, (this + 0x600) as u32, (names + 560) as u32);
        write_u32(stack + 0x4, clip);
        let f1 = read_f32(zero_at);
        let f2 = read_f32(data + 0x18);
        set_anim((this + 0x604) as u32, (this + 0x644) as u32, (stack + 0x4) as u32, 1, f1, f2);
        let speed_start = read_f32(data + 0x84C);
        let mut y = read_f32(this + 0xB0);
        let mut speed = speed_start;
        write_u32(this + 0x720, 0);
        loop {
            let side = read_u32(this + 0x770);
            let floor = read_f32(this.wrapping_add((side << 2) as usize) + 0x764);
            if !(y >= floor) {
                break;
            }
            let gravity = read_f32(this + 0x114);
            let frames = read_u32(this + 0x720);
            speed = platform::fadds(f64::from(speed), f64::from(gravity));
            write_u32(this + 0x720, frames.wrapping_add(1));
            y = platform::fadds(f64::from(y), f64::from(speed));
        }
        let frames = read_u32(this + 0x720) as i32;
        let frames = if frames < 1 { 1 } else { frames };
        write_u32(stack + 0x1C, frames as u32 ^ 0x8000_0000);
        let magic = read_f64(platform::rel(0x80C5_7CF8usize));
        write_u32(stack + 0x18, 0x4330_0000);
        let target = read_f32(this + 0x71C);
        let x = read_f32(this + 0xAC);
        let count = read_f64(stack + 0x18);
        let distance = platform::fsubs(f64::from(target), f64::from(x));
        write_u32(this + 0x720, frames as u32);
        let count = platform::fsubs(count, magic);
        write_f32(this + 0xEC, speed_start);
        write_f32(this + 0xE8, (f64::from(distance) / f64::from(count)) as f32);
        let gravity = read_f32(data + 0x834);
        write_f32(this + 0xF8, gravity);
        play_544(this, 1276);
        write_u32(this + 0x710, -1i32 as u32);
        write_u32(this + 0x778, 1);
    } else if step == 1 {
        run_slot_1c(this);
        let frames = read_u32(this + 0x720);
        let timer = read_u32(this + 0x710);
        if (timer as i32) < frames as i32 {
            write_u32(stack + 0x1C, frames.wrapping_sub(timer) ^ 0x8000_0000);
            let target = read_f32(this + 0x71C);
            write_u32(stack + 0x18, 0x4330_0000);
            let x = read_f32(this + 0xAC);
            let magic = read_f64(platform::rel(0x80C5_7CF8usize));
            let left = platform::fsubs(read_f64(stack + 0x18), magic);
            let distance = platform::fsubs(f64::from(target), f64::from(x));
            write_f32(this + 0xE8, (f64::from(distance) / f64::from(left)) as f32);
        }
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let side = read_u32(this + 0x770);
        let y = read_f32(this + 0xB0);
        let entry = this.wrapping_add((side << 2) as usize);
        let floor = read_f32(entry + 0x764);
        if !(y < floor) {
            return;
        }
        let zero = read_f32(zero_at);
        write_f32(this + 0xEC, zero);
        let floor = read_f32(entry + 0x764);
        write_f32(this + 0xB0, floor);
        let clip = call2(0x8023_A0B0, (this + 0x600) as u32, (names + 568) as u32);
        write_u32(stack, clip);
        let f1 = read_f32(zero_at);
        let f2 = read_f32(data + 0x18);
        set_anim((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, f1, f2);

        let shake = platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32) -> u32);
        if read_u32(this + 0x770) as i32 == 1 {
            for _ in 0..2 {
                let manager = read_u32(0x8042_9DD0);
                let x = read_f32(this + 0xAC);
                let y = read_f32(this + 0xB0);
                shake(manager, 10, x, y);
            }
        }
        let side = read_u32(this + 0x770);
        if side as i32 == 1 {
            let entry = this.wrapping_add((side << 2) as usize);
            let y = read_f32(entry + 0x764);
            let offset = read_f32(data + 0x860);
            let x = read_f32(this + 0xAC);
            let y = platform::fadds(f64::from(y), f64::from(offset));
            let z = read_f32(platform::rel(0x80C5_7D60usize));
            write_f32(stack + 0x8, x);
            write_f32(stack + 0xC, y);
            write_f32(stack + 0x10, z);
            call5(0x8016_C890, (names + 576) as u32, 0, (stack + 0x8) as u32, 0, 0);
        }
        let side = read_u32(this + 0x770) as i32;
        if side == 0 {
            play_544(this, 1480);
        } else if side == 1 {
            play_544(this, 1481);
        }
        write_u32(this + 0x710, -1i32 as u32);
        write_u32(this + 0x778, 2);
    } else if step == 2 {
        run_slot_1c(this);
        let frame = read_u32(data + 0x838);
        let current = platform::guest_fn!(0x8016_8080, fn(u32) -> f32)((this + 0x644) as u32);
        store_fctiwz(stack + 0x18, current);
        if frame == read_u32(stack + 0x1C) {
            call5(0x800D_8C60, read_u32(0x8042_A008), 20, 3, 0, 0);
        }
        if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
            write_u8(this + 0x718, 0);
            call1(platform::rel(0x80C2_3FD0usize), this as u32);
        }
    }
}

/// Throws: aims at the target, spawns the projectile and recovers.
///
/// # Original (untabled)
/// - Address: `0x80C274D0` (`d_en_bossNP`), 764 bytes.
pub unsafe fn step_80c274d0(this: usize) {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x80C6_10E8usize);
    let data = platform::rel(0x80C6_13D8usize);
    run_slot_1c(this);

    let timer = read_u32(this + 0x710) as i32;
    let ready = read_u32(data + 0x84) as i32;
    if timer == ready {
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 0x34, x);
        write_f32(stack + 0x38, y);
        write_f32(stack + 0x3C, z);
        call5(0x8016_C890, (names + 520) as u32, 0, (stack + 0x34) as u32, 0, 0);
        play_544(this, 1268);
    }

    let timer = read_u32(this + 0x710) as i32;
    let release = read_u32(data + 0x88) as i32;
    if timer <= release {
        let direction = call1(platform::rel(0x80C2_3B60usize), this as u32);
        write_u32(this + 0x77C, direction);
        write_u32(this + 0x780, direction);
        write_u8(this + 0x746, 0);
    }

    if read_u32(this + 0x710) as i32 == release {
        let joint = read_u32(data + 0x50);
        call4(0x800E_7880, (stack + 0x28) as u32, (this + 0x604) as u32, joint, (data + 84) as u32);
        let facing = read_u8(this + 0x348);
        write_u16(stack, if facing == 0 { 0 } else { 0x8000 });
        let target = read_u32(this + 0x77C);
        if target != 0 {
            call2(0x8006_CED0, (stack + 0x1C) as u32, target);
            let ty = read_f32(stack + 0x20);
            let sy = read_f32(stack + 0x2C);
            let tx = read_f32(stack + 0x1C);
            let sx = read_f32(stack + 0x28);
            let dy = platform::fsubs(f64::from(ty), f64::from(sy));
            let dx = platform::fsubs(f64::from(tx), f64::from(sx));
            let heading = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32)(dy, dx);
            write_u16(stack, heading as u16);
        }
        let limits: [usize; 2] = if read_u8(this + 0x348) == 0 { [642, 646] } else { [650, 654] };
        for offset in limits {
            let bounded = call3(
                platform::rel(0x80C2_7400usize),
                stack as u32,
                (names + offset) as u32,
                (names + offset + 2) as u32,
            );
            write_u16(stack, bounded as u16);
        }
        let actor = call2(platform::rel(0x80C2_28A0usize), this as u32, (stack + 0x28) as u32);
        let heading = platform::read_u16(stack) as i16;
        call2(platform::rel(0x806B_AEB0usize), actor, heading as i32 as u32);
        let target = read_u32(this + 0x77C);
        if target != 0 {
            write_u8(this + 0x746, 1);
            call2(0x8006_CED0, (stack + 0x4) as u32, target);
            let x = read_f32(stack + 0x4);
            write_f32(this + 0x748, x);
            let y = read_f32(stack + 0x8);
            write_f32(this + 0x74C, y);
            let z = read_f32(stack + 0xC);
            write_f32(this + 0x750, z);
        }
    }

    if read_u32(this + 0x710) == read_u32(data + 0x90) {
        let rate = read_f32(data + 0x98);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32)((this + 0x644) as u32, rate);
    }

    let timer = read_u32(this + 0x710) as i32;
    let finish = read_u32(data + 0x8C) as i32;
    if timer == finish {
        call5(0x800D_8C60, read_u32(0x8042_A008), 6, 1, 0, 0);
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 0x10, x);
        write_f32(stack + 0x14, y);
        write_f32(stack + 0x18, z);
        call5(0x8016_C890, (names + 520) as u32, 0, (stack + 0x10) as u32, 0, 0);
        play_544(this, 1479);
    }

    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let timer = read_u32(this + 0x710) as i32;
    if timer > ready && timer < finish {
        write_u32(this + 0x274, 0);
    }
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        write_u8(this + 0x746, 0);
        call1(platform::rel(0x80C2_3FD0usize), this as u32);
    }
}

/// Static initialiser: registers 17 states and fills a float table once.
///
/// # Original (untabled)
/// - Address: `0x80C28250` (`d_en_bossNP`), 4024 bytes.
pub unsafe fn init_states_80c28250() {
    // The original's frame of 0x370 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 218]);
    let stack = locals.as_mut_ptr() as usize;

    // (value getter, state name)
    let states: [(usize, usize); 17] = [
        (0x80C2_92D0, 0x80C6_25EC),
        (0x80C2_18D0, 0x80C6_2610),
        (0x80C2_18E0, 0x80C6_2630),
        (0x80C2_18F0, 0x80C6_2650),
        (0x80C2_1900, 0x80C6_2670),
        (0x80C2_1910, 0x80C6_2690),
        (0x80C2_1920, 0x80C6_26B0),
        (0x80C2_1930, 0x80C6_26D4),
        (0x80C2_1940, 0x80C6_26F4),
        (0x80C2_1950, 0x80C6_2714),
        (0x80C2_1960, 0x80C6_2738),
        (0x80C2_1970, 0x80C6_2758),
        (0x80C2_1980, 0x80C6_2778),
        (0x80C2_1990, 0x80C6_2798),
        (0x80C2_19A0, 0x80C6_27BC),
        (0x80C2_19B0, 0x80C6_27DC),
        (0x80C2_19C0, 0x80C6_2800),
    ];
    for (k, (getter, name)) in states.iter().enumerate() {
        register_state(
            platform::rel(0x80C6_2388usize) + k * 36,
            stack + 0x2CC - k * 0x24,
            platform::rel(*getter),
            platform::rel(0x80C6_EB8Cusize) + k * 64,
            platform::rel(*name),
            platform::rel(0x80C6_2820usize),
            platform::rel(0x80C2_9270usize),
            platform::rel(0x80C6_EB80usize) + k * 64,
            || {},
        );
    }

    let guard = platform::rel(0x80C6_EFC0usize);
    if read_u8(guard) == 0 {
        let source = platform::rel(0x80C5_7CE8usize);
        let f = |offset: usize| read_f32(source + offset);
        let f30 = f(0x0);
        let table = platform::rel(0x80C6_13D8usize);
        let f9 = f(0xA4);
        let f5 = f(0x18);
        let f27 = f(0x88);
        let f28 = f(0x68);
        let f29 = f(0x8C);
        let f31 = f(0x90);
        let f13 = f(0x94);
        let f12 = f(0x98);
        let f11 = f(0x9C);
        let f10 = f(0xA0);
        let f8 = f(0xA8);
        let f7 = f(0xAC);
        let f6 = f(0xB0);
        let f4 = f(0xB4);
        let f3 = f(0xB8);
        let f2 = f(0xBC);
        let f1 = f(0xC0);
        let f0 = f(0xC4);
        store_floats(stack + 0x18, table + 0x10, &[f27, f27]);
        store_floats(stack + 0x80, table + 0x54, &[f28, f29, f30]);
        store_floats(stack + 0x74, table + 0x7BC, &[f31, f13, f30]);
        write_u32(table + 0x7F4, 1277);
        write_u32(table + 0x7F8, 1278);
        store_floats(stack + 0x10, table + 0x828, &[f12, f11]);
        store_floats(stack + 0x8, table + 0x878, &[f10, f9]);
        store_floats(stack, table + 0x880, &[f8, f7]);
        store_floats(stack + 0x68, table + 0x894, &[f27, f6, f5]);
        store_floats(stack + 0x5C, table + 0x8B0, &[f30, f30, f30]);
        store_floats(stack + 0x50, table + 0x960, &[f5, f5, f5]);
        store_floats(stack + 0x44, table + 0x96C, &[f9, f9, f9]);
        store_floats(stack + 0x38, table + 0x978, &[f28, f4, f30]);
        store_floats(stack + 0x2C, table + 0x988, &[f30, f3, f30]);
        store_floats(stack + 0x20, table + 0x9B4, &[f2, f1, f0]);
        write_u8(guard, 1);
    }
}

/// Calls virtual slot `+0x14` of each of three effects whose flag is set.
///
/// # Original (untabled)
/// - Address: `0x80C2AA40` (`d_en_bossNP`), 120 bytes.
pub unsafe fn update_effects_80c2aa40(this: usize) -> u32 {
    let mut effect = this + 0x54C;
    for i in 0..3 {
        if read_u8(this + i + 0x6B4) != 0 {
            let method = vmethod(effect, 0x14);
            call1(method, effect as u32);
        }
        effect += 64;
    }
    1
}

/// Remembers the position, then prepares the players for the scene or the fight.
///
/// # Original (untabled)
/// - Address: `0x80C2AC60` (`d_en_bossNP`), 428 bytes.
pub unsafe fn enter_80c2ac60(this: usize) {
    let manager = call2(0x8016_2D50, 23, 0);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let w = read_f32(platform::rel(0x80C5_7E74usize));
    write_f32(this + 0x76C, x);
    write_f32(this + 0x770, y);
    write_f32(this + 0x774, z);
    write_f32(this + 0x778, w);
    if call1(platform::rel(0x8065_DCA0usize), manager) != 0 {
        write_u8(this + 0x6B4, 0);
        write_u8(this + 0x6B5, 0);
        write_u8(this + 0x6B6, 0);
        for i in 0..4u32 {
            if u32::from(read_u8(0x8042_9CA8)) & (1 << i) == 0 {
                continue;
            }
            let player = call1(0x8005_F900, i);
            if call2(0x8005_6CF0, player, 36) != 0 {
                call2(0x8005_6CB0, player, 36);
            }
            if read_u8(player as usize + 0x348) != 1 {
                call2(0x8005_1F30, player, 1);
            }
            if call2(0x8005_2220, player, 146) == 0 {
                call2(0x8005_2170, player, 146);
            }
        }
        write_u32(this + 0x75C, -1i32 as u32);
        write_u32(this + 0x540, 9);
    } else {
        write_u8(this + 0x6B4, 1);
        write_u8(this + 0x6B5, 0);
        write_u8(this + 0x6B6, 0);
        for i in 0..4u32 {
            if u32::from(read_u8(0x8042_9CA8)) & (1 << i) == 0 {
                continue;
            }
            let player = call1(0x8005_F900, i);
            let player_x = read_f32(player as usize + 0xAC);
            let own_x = read_f32(this + 0xAC);
            if player_x > own_x {
                call2(0x8005_1F30, player, 1);
            } else if player_x < own_x {
                call2(0x8005_1F30, player, 0);
            }
        }
        let flags = read_u32(this + 0x120);
        write_u32(this + 0x120, flags | 0x8);
        write_u32(this + 0x380, 3);
        write_u32(this + 0x75C, -1i32 as u32);
        write_u32(this + 0x540, 0);
    }
}

/// Starts the animation and plays the sound for the lowest player value.
///
/// # Original (untabled)
/// - Address: `0x80C2CAF0` (`d_en_bossNP`), 368 bytes.
pub unsafe fn enter_80c2caf0(this: usize) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let name = platform::rel(0x80C6_341Cu32);
    let clip = call2(0x8023_A0B0, (this + 0x544) as u32, name);
    let rate_a = platform::rel(0x80C5_7EC0usize);
    let rate_b = platform::rel(0x80C5_7EC4usize);
    write_u32(stack + 0x4, clip);
    let (f1, f2) = (read_f32(rate_a), read_f32(rate_b));
    platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32)(
        (this + 0x548) as u32,
        (this + 0x588) as u32,
        (stack + 0x4) as u32,
        1,
        f1,
        f2,
    );
    let pattern = call2(0x8023_A200, (this + 0x544) as u32, name);
    write_u32(stack, pattern);
    let (f1, f2) = (read_f32(rate_a), read_f32(rate_b));
    platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32)(
        (this + 0x548) as u32,
        (this + 0x5C0) as u32,
        stack as u32,
        1,
        0,
        f1,
        f2,
    );
    let mut lowest = 4i32;
    for i in 0..4u32 {
        if u32::from(read_u8(0x8042_9CA8)) & (1 << i) == 0 {
            continue;
        }
        let player = call1(0x8005_F900, i) as usize;
        let value = read_u32(player + 0x14D4) as i32;
        if lowest > value {
            lowest = value;
        }
    }
    let (offset, id) = if lowest == 0 {
        (0x18, 1094)
    } else if lowest == 1 {
        (0x10, 1095)
    } else {
        (0x8, 1096)
    };
    let sound = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + offset) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, sound, id, (stack + offset) as u32, 0);
}
