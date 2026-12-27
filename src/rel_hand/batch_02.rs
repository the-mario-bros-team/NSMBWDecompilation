//! `d_basesNP` functions with loops, shared tails and other odd shapes (hand batch 02).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, call7, fadds, fmadds, fmuls, fsubs, read_f32, read_u16, read_u32,
    read_u8, write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

/// The function in `slot` of the vtable stored at `object + vtable_at`.
unsafe fn virtual_slot(object: usize, vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32((object as u32).wrapping_add(vtable_at as u32) as usize) as usize;
    read_u32((vtable as u32).wrapping_add(slot as u32) as usize) as usize
}

/// Calls the virtual method in `slot` of the actor vtable at `+0x60`.
unsafe fn actor_call(object: usize, slot: usize) -> u32 {
    let method = virtual_slot(object, 0x60, slot);
    call1(method, object as u32)
}

/// Calls the float virtual method in `slot` of the actor vtable at `+0x60`.
unsafe fn actor_call_f32(object: usize, slot: usize) -> f32 {
    let method = virtual_slot(object, 0x60, slot);
    platform::guest_fn!(method, fn(u32) -> f32)(object as u32)
}

/// Asks the state object at `object + 0x394` whether it is in `state`.
unsafe fn state_query(object: usize, state: u32) -> u32 {
    let get = virtual_slot(object, 0x394, 0x28);
    let current = call1(get, (object + 0x394) as u32) as usize;
    let matches = virtual_slot(current, 0, 0x14);
    call2(matches, current as u32, state)
}

/// Changes the actor's state through vtable slot `+0xD4`.
unsafe fn change_actor_state(object: usize, state: u32) {
    let method = virtual_slot(object, 0x60, 0xD4);
    call2(method, object as u32, state);
}

/// Scatters actors at the table positions for this object's variant.
///
/// # Original (untabled)
/// - Address: `0x80665F30` (`d_basesNP`), 608 bytes.
pub unsafe fn scatter_80665f30(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_8C50usize);
    call1(0x8006_CCB0, this as u32);
    for i in 0..12 {
        let word = read_u32(this + 0x7C + i * 4);
        write_u32(stack + 0x30 + i * 4, word);
    }
    let table = platform::rel(0x807E_7D38usize);
    let variant = (read_u32(this + 4) & 0xF) as usize;
    let count = read_u32(table + variant * 4 + 0x30) as i32;
    if count > 0 {
        let span = read_f32(data + 0x18);
        let scale = read_f32(data + 0x1C);
        let depth = read_f32(data + 0x24);
        let jitter = |random: u32, size: f32| {
            let shifted = fsubs(f64::from(random as f32), f64::from(fmuls(f64::from(span), f64::from(size))));
            fmuls(f64::from(scale), f64::from(fadds(f64::from(span), f64::from(shifted))))
        };
        let mut i = 0i32;
        while i < count {
            let entry = table + (read_u32(this + 4) & 0xF) as usize * 12;
            let size_z = read_f32(entry + 0x40);
            let size_y = read_f32(entry + 0x3C);
            let size_x = read_f32(entry + 0x38);
            let random_z = call1(0x800B_2ED0, fctiwz(size_z));
            let z = jitter(random_z, size_z);
            let random_y = call1(0x800B_2ED0, fctiwz(size_y));
            let y = jitter(random_y, size_y);
            let random_x = call1(0x800B_2ED0, fctiwz(size_x));
            write_f32(stack + 0x1C, y);
            write_f32(stack + 0x20, z);
            write_f32(stack + 0x18, jitter(random_x, size_x));
            call3(0x801C_1160, (stack + 0x30) as u32, (stack + 0x18) as u32, (stack + 0x0C) as u32);
            let out_y = read_f32(stack + 0x10);
            let out_x = read_f32(stack + 0x0C);
            write_f32(stack, out_x);
            let manager = read_u32(0x8042_9EE8);
            write_f32(stack + 4, out_y);
            write_f32(stack + 8, depth);
            call4(0x8009_25F0, manager, stack as u32, 2050, u32::MAX);
            i += 1;
        }
    }
    call1(0x8016_2510, this as u32)
}

/// Raises the height by one step and, when the count runs out, changes state.
///
/// # Original (untabled)
/// - Address: `0x8066A1E0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_up_8066a1e0(this: usize) -> u32 {
    let count = u32::from(read_u8(this + 0x767));
    let height = read_f32(this + 0x75C);
    let step = read_f32(platform::rel(0x807C_8E44usize));
    let left = count.wrapping_sub(1);
    write_u8(this + 0x767, left as u8);
    let next = fadds(f64::from(height), f64::from(step));
    write_f32(this + 0x75C, next);
    write_f32(this + 0x3FC, next);
    if left & 0xFF != 0 {
        return this as u32;
    }
    let method = virtual_slot(this, 0x454, 0x18);
    call2(method, (this + 0x454) as u32, platform::rel(0x8082_9588u32))
}

/// Lowers the height by one step and, when the count runs out, changes state.
///
/// # Original (untabled)
/// - Address: `0x8066A250` (`d_basesNP`), 72 bytes.
pub unsafe fn step_down_8066a250(this: usize) -> u32 {
    let count = u32::from(read_u8(this + 0x767));
    let height = read_f32(this + 0x75C);
    let step = read_f32(platform::rel(0x807C_8E44usize));
    let left = count.wrapping_sub(1);
    write_u8(this + 0x767, left as u8);
    let next = fsubs(f64::from(height), f64::from(step));
    write_f32(this + 0x75C, next);
    write_f32(this + 0x3FC, next);
    if left & 0xFF != 0 {
        return this as u32;
    }
    let method = virtual_slot(this, 0x454, 0x18);
    call2(method, (this + 0x454) as u32, platform::rel(0x8082_95C8u32))
}

/// Builds the model matrix, either from the current state's pose or from the position and angles.
///
/// # Original (untabled)
/// - Address: `0x8066C320` (`d_basesNP`), 848 bytes.
pub unsafe fn calc_model_8066c320(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_8EA8usize);
    let bss = platform::rel(0x8082_96F8usize);
    let matrix = this + 0x7C;
    let translate_scale = platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));

    if state_query(this, (bss + 336) as u32) != 0 {
        if read_u8(bss + 0x1C0) == 0 {
            let a = read_f32(data + 0x6C);
            let b = read_f32(data + 0x70);
            let c = read_f32(data + 0x74);
            let d = read_f32(data + 0x78);
            write_f32(bss + 0x1C8, a);
            write_f32(bss + 0x1CC, b);
            write_f32(bss + 0x1D0, c);
            write_f32(bss + 0x1D4, d);
            write_f32(bss + 0x1D8, b);
            write_f32(bss + 0x1DC, c);
            write_u8(bss + 0x1C0, 1);
        }
        if read_u8(bss + 0x1E0) == 0 {
            let z = read_f32(data + 0x7C);
            let unit = read_f32(0x8042_DCDC);
            let y = read_f32(data + 0x80);
            let x = read_f32(data + 0x68);
            let z = fmuls(f64::from(z), f64::from(unit));
            let y = fmuls(f64::from(y), f64::from(unit));
            write_u8(bss + 0x1E0, 1);
            let x = fmuls(f64::from(x), f64::from(unit));
            write_u16(bss + 0x1E4, fctiwz(x) as u16);
            write_u16(bss + 0x1E6, fctiwz(y) as u16);
            write_u16(bss + 0x1E8, fctiwz(z) as u16);
        }
        let owner = read_u32(this + 0x5AC) as usize;
        let z = read_f32(bss + 0x1D0);
        let kind = read_u32(owner + 0x14D4);
        let y = read_f32(bss + 0x1CC);
        let x = read_f32(bss + 0x1C8);
        write_f32(stack + 0x3C, x);
        write_f32(stack + 0x40, y);
        write_f32(stack + 0x44, z);
        if kind == 2 || kind == 3 {
            let x = read_f32(bss + 0x1D4);
            let y = read_f32(bss + 0x1D8);
            let z = read_f32(bss + 0x1DC);
            write_f32(stack + 0x3C, x);
            write_f32(stack + 0x40, y);
            write_f32(stack + 0x44, z);
        }
        for i in 0..12 {
            let value = read_f32(this + 0x5BC + i * 4);
            write_f32(matrix + i * 4, value);
        }
        // The three basis columns, normalised in place.
        for column in 0..3 {
            let at = stack + 0x30 - column * 12;
            for row in 0..3 {
                let value = read_f32(matrix + row * 16 + column * 4);
                write_f32(at + row * 4, value);
            }
        }
        call1(0x8017_0980, (stack + 0x30) as u32);
        call1(0x8017_0980, (stack + 0x24) as u32);
        call1(0x8017_0980, (stack + 0x18) as u32);
        let value = read_f32(stack + 0x30);
        write_f32(this + 0x7C, value);
        let scale_x = read_f32(stack + 0x3C);
        let value = read_f32(stack + 0x34);
        write_f32(this + 0x8C, value);
        let scale_y = read_f32(stack + 0x40);
        let value = read_f32(stack + 0x38);
        write_f32(this + 0x9C, value);
        let scale_z = read_f32(stack + 0x44);
        for (from, to) in [(0x24, 0x80), (0x28, 0x90), (0x2C, 0xA0), (0x18, 0x84), (0x1C, 0x94), (0x20, 0xA4)] {
            let value = read_f32(stack + from);
            write_f32(this + to, value);
        }
        translate_scale((stack + 0x48) as u32, scale_x, scale_y, scale_z);
        call3(0x801C_0540, matrix as u32, (stack + 0x48) as u32, matrix as u32);
        let rx = read_u16(bss + 0x1E4);
        let rz = read_u16(bss + 0x1E8);
        let ry = read_u16(bss + 0x1E6);
        write_u16(stack + 8, rz);
        write_u16(stack + 4, ry);
        write_u16(stack, rx);
        call4(0x8016_EFD0, matrix as u32, stack as u32, (stack + 4) as u32, (stack + 8) as u32);
    } else {
        let x = read_f32(this + 0xAC);
        let y = read_f32(this + 0xB0);
        let z = read_f32(this + 0xB4);
        translate_scale(matrix as u32, x, y, z);
        let angle = read_u16(this + 0x102);
        write_u16(stack + 0x14, angle);
        call2(0x8016_EDD0, matrix as u32, (stack + 0x14) as u32);
        let angle = read_u16(this + 0x100);
        write_u16(stack + 0x10, angle);
        call2(0x8016_ECB0, matrix as u32, (stack + 0x10) as u32);
        let angle = read_u16(this + 0x104);
        write_u16(stack + 0x0C, angle);
        call2(0x8016_EEF0, matrix as u32, (stack + 0x0C) as u32);
    }
    call2(0x8016_A170, (this + 0x544) as u32, matrix as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32)
}

/// Waits for a player above the line, then collects and sorts the players by height.
///
/// # Original (untabled)
/// - Address: `0x8066D630` (`d_basesNP`), 464 bytes.
pub unsafe fn watch_players_8066d630(this: usize) -> u32 {
    let is_active = platform::rel(0x8066_E2A0usize);
    match read_u32(this + 0x408) {
        1 => {
            let margin = read_f32(platform::rel(0x807C_8F88usize));
            for i in 0..4u32 {
                let height = read_f32(this + 0xAC);
                let line = fsubs(f64::from(height), f64::from(margin));
                let player = call1(0x8005_F900, i) as usize;
                if call2(is_active, this as u32, i) == 0 {
                    continue;
                }
                if read_f32(player + 0xAC) > line {
                    let manager = read_u32(0x8042_9C94);
                    call1(0x8005_C930, manager);
                    let flag = read_u32(0x8042_9E18) as usize;
                    write_u32(flag, 1);
                    let info = read_u32(0x8042_9F10) as usize;
                    write_u32(info + 0x15C, 1);
                    call1(platform::rel(0x8066_E2D0usize), this as u32);
                    let state = read_u32(this + 0x408);
                    write_u32(this + 0x408, state.wrapping_add(1));
                    break;
                }
            }
            0
        }
        2 => {
            let mut slot = this;
            for i in 0..4u32 {
                let player = call1(0x8005_F900, i);
                if call2(is_active, this as u32, i) != 0 {
                    write_u32(slot + 0x42C, player);
                    slot += 4;
                }
            }
            for pass in 0..3 {
                let mut at = this + 4;
                for _ in 1..(4 - pass) {
                    let next = read_u32(at + 0x42C);
                    if next != 0 {
                        let current = read_u32(at + 0x428);
                        if current != 0 {
                            let next_height = read_f32(next as usize + 0xAC);
                            let height = read_f32(current as usize + 0xAC);
                            if next_height < height {
                                write_u32(at + 0x428, next);
                                write_u32(at + 0x42C, current);
                            }
                        }
                    }
                    at += 4;
                }
            }
            call1(platform::rel(0x8066_E3A0usize), this as u32);
            let state = read_u32(this + 0x408);
            write_u32(this + 0x408, state.wrapping_add(1));
            0
        }
        3 => {
            call1(platform::rel(0x8066_E3A0usize), this as u32);
            call1(platform::rel(0x8066_DDC0usize), this as u32);
            1
        }
        _ => 0,
    }
}

/// Runs the goal sequence, one step of the state at `+0x360` per call.
///
/// # Original (untabled)
/// - Address: `0x8066E4A0` (`d_basesNP`), 900 bytes.
pub unsafe fn run_sequence_8066e4a0(this: usize) {
    let state = read_u32(this + 0x360);
    let stage = read_u32(0x8042_9C94);
    let is_active = platform::rel(0x8066_E2A0usize);
    match state {
        1 => {
            call1(platform::rel(0x8066_E3A0usize), this as u32);
            let mut ready = true;
            for i in 0..4u32 {
                let player = call1(0x8005_F900, i);
                if call2(is_active, this as u32, i) == 0 {
                    continue;
                }
                if call1(0x8005_2120, player) != 0 {
                    ready = false;
                }
                if call1(0x8005_2030, player) != 0 && read_u32(player as usize + 0x10D4) & 1 != 0 {
                    call2(0x8005_1F30, player, 0);
                    call2(0x8005_2170, player, 145);
                }
            }
            if ready && call1(0x8005_CDD0, stage) != 0 {
                let object = read_u32(this + 0x448) as usize;
                change_actor_state(object, platform::rel(0x8082_9684u32));
                let state = read_u32(this + 0x360);
                write_u8(this + 0x404, 1);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            let object = read_u32(this + 0x448) as usize;
            if state_query(object, platform::rel(0x8082_9644u32)) != 0 {
                for i in 0..4u32 {
                    let player = call1(0x8005_F900, i);
                    if call2(is_active, this as u32, i) != 0 {
                        call2(0x8005_2170, player, 147);
                    }
                }
                let state = read_u32(this + 0x360);
                write_u32(this + 0x3D0, 30);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => {
            let timer = read_u32(this + 0x3D0).wrapping_sub(1);
            write_u32(this + 0x3D0, timer);
            if timer != 0 {
                return;
            }
            let value = read_u32(this + 0x3E0);
            let next = if call1(0x800F_FF50, value) != 0 {
                platform::rel(0x8082_BD84u32)
            } else {
                platform::rel(0x8082_BD44u32)
            };
            let object = read_u32(this + 0x444) as usize;
            change_actor_state(object, next);
            let state = read_u32(this + 0x360);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
        4 => {
            let object = read_u32(this + 0x444);
            if call1(platform::rel(0x806A_BBC0usize), object) == 0 {
                return;
            }
            let id = read_u32(this + 0x3D8);
            let found = call1(0x8016_2D00, id) as usize;
            if found != 0 {
                change_actor_state(found, 0x8035_8704);
            }
            let state = read_u32(this + 0x360);
            let shift = read_u32(this + 0x3E0);
            write_u32(this + 0x360, state.wrapping_add(1));
            let bit = 1u32.checked_shl(shift & 0x3F).unwrap_or(0) & 0xFF;
            let flags = u32::from(read_u8(0x8042_A178));
            write_u8(0x8042_A178, (flags | bit) as u8);
            let object = read_u32(this + 0x444);
            call1(0x8016_2510, object);
        }
        5 => {
            let id = read_u32(this + 0x3D8);
            let found = call1(0x8016_2D00, id) as usize;
            if found != 0 && state_query(found, 0x8035_8704) == 0 {
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        6 => {
            actor_call(this, 0x118);
            let state = read_u32(this + 0x360);
            write_u32(this + 0x3D0, 170);
            write_u32(this + 0x360, state.wrapping_add(1));
        }
        7 => {
            let timer = read_u32(this + 0x3D0).wrapping_sub(1);
            write_u32(this + 0x3D0, timer);
            if (timer as i32) > 0 {
                return;
            }
            call2(0x8005_CA50, stage, 1);
            let flag = read_u32(0x8042_9E18) as usize;
            write_u32(flag, 0);
            let info = read_u32(0x8042_9F10) as usize;
            write_u32(info + 0x15C, 0);
            let method = virtual_slot(this, 0x394, 0x18);
            call2(method, (this + 0x394) as u32, 0x8035_26F0);
        }
        _ => {}
    }
}

/// Writes the six points of a shared table and registers each.
unsafe fn register_points(guard: usize, points: usize, z: f32, v: [f32; 14]) {
    let [a, b, c, d, e, f, g, h, i, j, k, l, m, n] = v;
    let stores: [(usize, f32); 24] = [
        (0x24, a),
        (0x4C, b),
        (0x74, c),
        (0x9C, d),
        (0xC4, e),
        (0xEC, f),
        (0x0C, z),
        (0x10, z),
        (0x14, z),
        (0x34, g),
        (0x38, h),
        (0x3C, z),
        (0x5C, i),
        (0x60, j),
        (0x64, z),
        (0x84, k),
        (0x88, l),
        (0x8C, z),
        (0xAC, m),
        (0xB0, n),
        (0xB4, z),
        (0xD4, z),
        (0xD8, z),
        (0xDC, z),
    ];
    for (offset, value) in stores {
        write_f32(points + offset, value);
    }
    let list = guard + 12;
    for index in 0..6 {
        call2(0x802B_E800, list as u32, (points + index * 40) as u32);
        let count = read_u32(guard + 0x18);
        write_u32(guard + 0x18, count.wrapping_add(1));
    }
}

/// Sets up the fields and the shared point table.
///
/// # Original (untabled)
/// - Address: `0x80670A10` (`d_basesNP`), 416 bytes.
pub unsafe fn create_80670a10(this: usize) -> u32 {
    let data = platform::rel(0x807C_9080usize);
    let result = call1(platform::rel(0x806C_3990usize), this as u32);
    let a = read_f32(data + 0x38);
    let b = read_f32(data + 0x3C);
    write_u8(this + 0x89D, 0);
    write_f32(this + 0x8A4, a);
    write_f32(this + 0x8A0, b);
    write_f32(this + 0x8AC, a);
    write_f32(this + 0x8B0, a);
    write_u8(this + 0x8B4, 0);
    let found = call1(0x8016_2590, this as u32) as usize;
    let angle = read_u16(found + 0x102);
    write_u16(this + 0x8A8, angle);
    write_u32(this + 0x824, platform::rel(0x807E_9DE0u32));
    actor_call(this, 0x304);
    let guard = platform::rel(0x8082_9A04usize);
    if read_u32(guard + 0x18) == 0 {
        let z = read_f32(data + 0x38);
        let mut values = [0.0f32; 14];
        for (index, value) in values.iter_mut().enumerate() {
            *value = read_f32(data + 0x3C + index * 4);
        }
        register_points(guard, platform::rel(0x8082_9A30usize), z, values);
    }
    let low = read_f32(data + 0x3C);
    let high = read_f32(data + 0x50);
    platform::guest_fn!(0x800E_81A0usize, fn(u32, f32, f32))((this + 0x6DC) as u32, low, high);
    result
}

/// Sets the scale at `+0xDC` from the point table and the size methods.
///
/// # Original (untabled)
/// - Address: `0x80670C80` (`d_basesNP`), 276 bytes.
pub unsafe fn update_scale_80670c80(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800E_81E0, (this + 0x6DC) as u32);
    let time = read_f32(this + 0x6DC);
    platform::guest_fn!(0x800E_8770usize, fn(u32, u32, f32))(stack as u32, platform::rel(0x8082_9A04u32), time);
    let swapped = read_u16(this + 0x6D6) == 0;
    let (first, second) = if swapped { (4, 0) } else { (0, 4) };

    let size = actor_call_f32(this, 0x284);
    let point = read_f32(stack + first);
    let factor = read_f32(this + 0x8AC);
    let scaled = fmuls(f64::from(point), f64::from(size));
    write_f32(this + 0xDC, fmuls(f64::from(factor), f64::from(scaled)));

    let size = actor_call_f32(this, 0x284);
    let point = read_f32(stack + second);
    let factor = read_f32(this + 0x8B0);
    let scaled = fmuls(f64::from(point), f64::from(size));
    write_f32(this + 0xE0, fmuls(f64::from(factor), f64::from(scaled)));

    let size = actor_call_f32(this, 0x284);
    let point = read_f32(stack + 8);
    write_f32(this + 0xE4, fmuls(f64::from(point), f64::from(size)));
}

/// Counts the steps it takes to get from the top of the range down to `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80671240` (`d_basesNP`), 64 bytes.
pub unsafe fn count_steps_80671240(this: usize) -> u32 {
    let data = platform::rel(0x807C_9080usize);
    let limit = read_f32(this + 0xB0);
    let mut count = 1u32;
    let start = read_f32(data + 0x10);
    let step = read_f32(data + 0x18);
    let mut offset = fsubs(f64::from(start), f64::from(step));
    let mut height = fadds(f64::from(limit), f64::from(offset));
    while height > limit {
        offset = fsubs(f64::from(offset), f64::from(step));
        count = count.wrapping_add(1);
        height = fadds(f64::from(height), f64::from(offset));
    }
    count
}

/// The height plus the scaled ratio of the two size methods.
///
/// # Original (untabled)
/// - Address: `0x806712C0` (`d_basesNP`), 116 bytes.
pub unsafe fn scaled_height_806712c0(this: usize) -> f32 {
    let divisor = actor_call_f32(this, 0x284);
    let value = actor_call_f32(this, 0x288);
    let ratio = (f64::from(value) / f64::from(divisor)) as f32;
    let scale = read_f32(this + 0xE0);
    let base = read_f32(this + 0xB0);
    fadds(f64::from(base), f64::from(fmuls(f64::from(scale), f64::from(ratio))))
}

/// Sets up the shared point table.
///
/// # Original (untabled)
/// - Address: `0x806732B0` (`d_basesNP`), 332 bytes.
pub unsafe fn create_806732b0(this: usize) -> u32 {
    let data = platform::rel(0x807C_9160usize);
    let result = call1(platform::rel(0x806B_5180usize), this as u32);
    let guard = platform::rel(0x8082_9CECusize);
    if read_u32(guard + 0x18) == 0 {
        let z = read_f32(data + 0x44);
        let offsets = [0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40, 0x48, 0x4C, 0x50, 0x54, 0x58, 0x5C, 0x60, 0x64];
        let mut values = [0.0f32; 14];
        for (value, offset) in values.iter_mut().zip(offsets) {
            *value = read_f32(data + offset);
        }
        register_points(guard, platform::rel(0x8082_9D18usize), z, values);
    }
    let low = read_f32(data + 0x2C);
    let high = read_f32(data + 0x40);
    platform::guest_fn!(0x800E_81A0usize, fn(u32, f32, f32))((this + 0x6DC) as u32, low, high);
    result
}

/// Sets the scale at `+0xDC` from the point table and the size method.
///
/// # Original (untabled)
/// - Address: `0x80673400` (`d_basesNP`), 244 bytes.
pub unsafe fn update_scale_80673400(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800E_81E0, (this + 0x6DC) as u32);
    let time = read_f32(this + 0x6DC);
    platform::guest_fn!(0x800E_8770usize, fn(u32, u32, f32))(stack as u32, platform::rel(0x8082_9CECu32), time);
    let swapped = read_u16(this + 0x6D6) == 0;
    let (first, second) = if swapped { (4, 0) } else { (0, 4) };
    for (from, to) in [(first, 0xDC), (second, 0xE0), (8, 0xE4)] {
        let size = actor_call_f32(this, 0x284);
        let point = read_f32(stack + from);
        write_f32(this + to, fmuls(f64::from(point), f64::from(size)));
    }
}

/// Advances the height, changing state once it reaches the limit at `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x80679BB0` (`d_basesNP`), 76 bytes.
pub unsafe fn advance_80679bb0(this: usize) -> u32 {
    let height = read_f32(this + 0x3D4);
    let step = read_f32(platform::rel(0x807C_9404usize));
    let limit = read_f32(this + 0x3D0);
    let next = fadds(f64::from(height), f64::from(step));
    if next >= limit {
        let method = virtual_slot(this, 0x394, 0x18);
        return call2(method, (this + 0x394) as u32, platform::rel(0x8082_A258u32));
    }
    let count = read_u16(this + 0x3DA);
    write_f32(this + 0x3D4, next);
    write_u16(this + 0x3DA, count.wrapping_add(1));
    this as u32
}

/// Counts a call and says whether the count is still at most 6.
///
/// # Original (untabled)
/// - Address: `0x8067BB70` (`d_basesNP`), 40 bytes.
pub unsafe fn count_to_6_8067bb70() -> u32 {
    let at = platform::rel(0x8082_A448usize);
    let next = read_u32(at).wrapping_add(1);
    write_u32(at, next);
    u32::from((next as i32) <= 6)
}

/// Plays the sound at this actor's position and removes it.
unsafe fn sound_and_remove(this: usize, position_out: usize) {
    let audio = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, position_out as u32, (this + 0xAC) as u32);
    call4(0x8019_8C30, audio, 616, position_out as u32, 0);
    call1(0x8004_0EC0, this as u32);
}

/// Checks what touched the actor and reacts: removes it or hands off the hit.
///
/// # Original (untabled)
/// - Address: `0x8067BFA0` (`d_basesNP`), 300 bytes.
pub unsafe fn check_hit_8067bfa0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CE70, this as u32);
    call1(0x8006_CD40, this as u32);
    call1(platform::rel(0x8067_BC30usize), this as u32);
    let flags = read_u32(this + 0x274);
    if flags & 0x3C1F_E03F == 0 {
        return;
    }
    if flags & 0x3C00_003F != 0 {
        sound_and_remove(this, stack + 8);
        return;
    }
    let sensor = (this + 0x1EC) as u32;
    if call1(0x8007_0CB0, sensor) == 0 {
        return;
    }
    if call1(0x8007_0720, sensor) & 0xFFFF == 3 {
        return;
    }
    let side = u32::from(read_u8(this + 0x348));
    let angle = call2(0x8007_08C0, sensor, side) as i16;
    if angle >= 11542 {
        sound_and_remove(this, stack);
        return;
    }
    let first = call1(0x8007_07E0, sensor) & 0xFF;
    let second = call1(0x8007_0760, sensor) & 0xFF;
    call3(platform::rel(0x8067_BD00usize), this as u32, second, first);
}

/// Counts a call and says whether the count is still at most 12.
///
/// # Original (untabled)
/// - Address: `0x8067C790` (`d_basesNP`), 40 bytes.
pub unsafe fn count_to_12_8067c790() -> u32 {
    let at = platform::rel(0x8082_A490usize);
    let next = read_u32(at).wrapping_add(1);
    write_u32(at, next);
    u32::from((next as i32) <= 12)
}

/// Unpacks the spawn parameter and sets the starting speed.
///
/// # Original (untabled)
/// - Address: `0x8067C7C0` (`d_basesNP`), 512 bytes.
pub unsafe fn create_8067c7c0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let speeds = platform::rel(0x8082_A490usize);
    let data = platform::rel(0x807C_9570usize);
    let param = read_u32(this + 4);
    let aimed = (param >> 12) & 1;
    let kind = param & 7;
    let side = (param >> 8) & 1;
    let size = (param >> 4) & 3;
    write_u32(this + 0x558, kind);
    write_u8(this + 0x348, side as u8);
    write_u32(this + 0x55C, size);
    if aimed != 0 {
        let index = (param >> 16) & 3;
        let player = call1(0x8005_F900, index);
        if player != 0 && u32::from(read_u8(0x8042_9CA8)) & (1 << index) != 0 {
            call2(0x8006_CED0, (stack + 0x14) as u32, player);
            let x = read_f32(stack + 0x14);
            let own_x = read_f32(this + 0xAC);
            write_f32(stack, fsubs(f64::from(x), f64::from(own_x)));
            call2(0x8006_CED0, (stack + 8) as u32, player);
            let y = read_f32(stack + 0x0C);
            let own_y = read_f32(this + 0xB0);
            write_f32(stack + 4, fsubs(f64::from(y), f64::from(own_y)));
            call1(0x802B_E640, stack as u32);
            let speed = read_f32(data + 0x58);
            let x = read_f32(stack);
            write_f32(this + 0xE8, fmuls(f64::from(speed), f64::from(x)));
            let y = read_f32(stack + 4);
            write_f32(this + 0xEC, fmuls(f64::from(speed), f64::from(y)));
        }
    } else {
        let row = size as usize * 8;
        match kind {
            2 => {
                let table = speeds + 72 + row;
                let x = read_f32(table);
                write_f32(this + 0xE8, x);
                let sign = read_f32(data + 8 + (side ^ 1) as usize * 4);
                let y = read_f32(table + 4);
                write_f32(this + 0xEC, fmuls(f64::from(sign), f64::from(y)));
            }
            3 => {
                let table = speeds + 104 + row;
                let x = read_f32(table);
                write_f32(this + 0xE8, x);
                let sign = read_f32(data + 8 + side as usize * 4);
                let y = read_f32(table + 4);
                write_f32(this + 0xEC, fmuls(f64::from(sign), f64::from(y)));
            }
            1 => {
                let table = speeds + 40 + row;
                let sign = read_f32(data + 8 + (side ^ 1) as usize * 4);
                let x = read_f32(table);
                write_f32(this + 0xE8, fmuls(f64::from(sign), f64::from(x)));
                let y = read_f32(table + 4);
                write_f32(this + 0xEC, y);
            }
            _ => {
                let table = speeds + 8 + row;
                let sign = read_f32(data + 8 + side as usize * 4);
                let x = read_f32(table);
                write_f32(this + 0xE8, fmuls(f64::from(sign), f64::from(x)));
                let y = read_f32(table + 4);
                write_f32(this + 0xEC, y);
            }
        }
    }
    let zero = read_f32(data);
    write_f32(this + 0xF0, zero);
    write_f32(this + 0x114, zero);
    write_f32(this + 0x118, zero);
    write_u32(this + 0x554, 14);
    1
}

/// ORs `1 << bit` into the 64-bit mask at `+0x3D0`/`+0x3D4`.
unsafe fn add_mask_bit(this: usize, bit: u32) {
    let shift = platform::guest_fn!(0x802D_D1ECusize, fn(u32, u32, u32) -> u64);
    let value = shift(0, 1, bit);
    let high = read_u32(this + 0x3D0);
    let low = read_u32(this + 0x3D4);
    write_u32(this + 0x3D0, high | (value >> 32) as u32);
    write_u32(this + 0x3D4, low | value as u32);
}

/// Adds the bit for the player count byte and for each nonzero byte of `+0x3E0`.
unsafe fn add_mask_bits(this: usize) {
    let first = u32::from(read_u8(0x8042_9D18));
    if first != 0 {
        add_mask_bit(this, first - 1);
    }
    for amount in [24, 16, 8] {
        let number = (read_u32(this + 0x3E0) >> amount) & 0xFF;
        if number != 0 {
            add_mask_bit(this, number - 1);
        }
    }
}

/// Changes the state object at `+0x394` to `state`.
unsafe fn change_sub_state(this: usize, state: u32) {
    let method = virtual_slot(this, 0x394, 0x18);
    call2(method, (this + 0x394) as u32, state);
}

/// Reads the placement's settings and starts the matching state.
///
/// # Original (untabled)
/// - Address: `0x8067D720` (`d_basesNP`), 1240 bytes.
pub unsafe fn create_8067d720(this: usize) -> u32 {
    let states = platform::rel(0x8082_A558u32);
    let param = read_u32(this + 4);
    write_u32(this + 0x3E0, param);
    let kind = read_u16(this + 8);
    write_u32(this + 0x3D4, 0);
    write_u32(this + 0x3D0, 0);
    write_u32(this + 0x3DC, 0);
    write_u32(this + 0x3D8, 0);
    let owner = u32::from(read_u8(0x8042_9D19)).wrapping_sub(1);
    write_u8(this + 0x3EC, owner as u8);
    match kind {
        0x41 => {
            add_mask_bits(this);
            change_sub_state(this, states + 80);
        }
        0x42 => {
            add_mask_bits(this);
            change_sub_state(this, states + 144);
        }
        0x43 => {
            write_u8(this + 0x3F0, 255);
            write_u8(this + 0x3EF, 255);
            write_u8(this + 0x3EE, 255);
            write_u8(this + 0x3ED, 255);
            let first = read_u8(0x8042_9D18);
            if first != 0 {
                write_u8(this + 0x3ED, first - 1);
            }
            for (amount, to) in [(24, 0x3EE), (16, 0x3EF), (8, 0x3F0)] {
                let number = (read_u32(this + 0x3E0) >> amount) & 0xFF;
                if number != 0 {
                    write_u8(this + to, (number - 1) as u8);
                }
            }
            let bit = u32::from(read_u8(this + 0x3EC));
            add_mask_bit(this, bit);
            change_sub_state(this, states + 208);
        }
        0x44 => {
            write_u16(this + 0x3E4, (param >> 24) as u16);
            write_u8(this + 0x3EF, ((param >> 16) & 0xF) as u8);
            write_u8(this + 0x3EE, ((param >> 20) & 0xF) as u8);
            let bit = u32::from(read_u8(0x8042_9D18)).wrapping_sub(1);
            write_u8(this + 0x3ED, bit as u8);
            add_mask_bit(this, bit & 0xFF);
            change_sub_state(this, states + 272);
        }
        0x45 => {
            let first = read_u8(0x8042_9D18);
            write_u8(this + 0x3F1, first);
            write_u8(this + 0x3ED, (param >> 24) as u8);
            write_u8(this + 0x3EE, (param >> 16) as u8);
            write_u8(this + 0x3EF, ((param >> 12) & 0xF) as u8);
            write_u8(this + 0x3F0, ((param >> 8) & 0xF) as u8);
            add_mask_bit(this, owner & 0xFF);
            change_sub_state(this, states + 336);
        }
        0x46 => {
            let number = param >> 24;
            let last = u32::from(read_u8(0x8042_9D18)).wrapping_sub(1);
            write_u8(this + 0x3F1, last as u8);
            write_u8(this + 0x3ED, number as u8);
            write_u8(this + 0x3EB, last as u8);
            write_u8(this + 0x3EE, ((param >> 4) & 0xF) as u8);
            write_u16(this + 0x3E6, number.wrapping_mul(10) as u16);
            change_sub_state(this, states + 400);
        }
        _ => {
            if param & 1 == 0 {
                let mut amount = 0u32;
                let mut give = 0u32;
                if (param >> 4) & 1 != 0 {
                    give = 1;
                    amount = param >> 24;
                }
                for at in [0x8042_9D19usize, 0x8042_9D18] {
                    let number = u32::from(read_u8(at));
                    if number != 0 {
                        let manager = read_u32(0x8042_A078);
                        call7(0x800E_41C0, manager, (number - 1) & 0xFF, amount, give, 0, 0, 0);
                    }
                }
            }
            call1(0x8016_2510, this as u32);
        }
    }
    1
}

/// Sets the model matrix and places the eight parts around the ring.
///
/// # Original (untabled)
/// - Address: `0x80680370` (`d_basesNP`), 308 bytes.
pub unsafe fn update_model_80680370(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let offset = read_f32(platform::rel(0x807C_9660usize));
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let x = read_f32(this + 0xAC);
    let lowered = fsubs(f64::from(y), f64::from(offset));
    let rx = read_u16(this + 0x100);
    let ry = read_u16(this + 0x102);
    let rz = read_u16(this + 0x104);
    let matrix = (this + 0x7C) as u32;
    write_f32(stack + 0x14, x);
    write_f32(stack + 0x18, y);
    write_f32(stack + 0x1C, z);
    write_u16(stack + 0x0C, rx);
    write_u16(stack + 0x0E, ry);
    write_u16(stack + 0x10, rz);
    platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(matrix, x, lowered, z);
    let angle = read_u16(stack + 0x0E);
    write_u16(stack + 8, angle);
    call2(0x8016_EDD0, matrix, (stack + 8) as u32);
    let angle = read_u16(stack + 0x0C);
    write_u16(stack + 4, angle);
    call2(0x8016_ECB0, matrix, (stack + 4) as u32);
    let angle = read_u16(stack + 0x10);
    write_u16(stack, angle);
    call2(0x8016_EEF0, matrix, stack as u32);
    let model = (this + 0x7B4) as u32;
    call2(0x8016_A170, model, matrix);
    call2(0x8016_A150, model, (this + 0xDC) as u32);
    call2(0x8016_A1A0, model, 0);
    let method = virtual_slot(this, 0x7B4, 0x14);
    call1(method, model);
    let spin = read_u16(this + 0x3730) as i16;
    let mut part = this + 0x7F4;
    let end = this + 0xC34;
    let mut turn = i32::from((-16384i32 - i32::from(spin)) as i16);
    while part < end {
        call3(platform::rel(0x8068_0720usize), this as u32, part as u32, turn as i16 as u32);
        turn = turn.wrapping_add(8192);
        part += 136;
    }
    1
}

/// Releases the eight parts and the twenty-four pairs of effects.
///
/// # Original (untabled)
/// - Address: `0x806804B0` (`d_basesNP`), 172 bytes.
pub unsafe fn delete_806804b0(this: usize) -> u32 {
    for i in 0..8 {
        call1(0x800D_AED0, (this + 0x3D4 + i * 116) as u32);
    }
    for i in 0..24 {
        call1(0x8007_F950, (this + 0xC34 + i * 228) as u32);
        call1(0x8007_F950, (this + 0x2194 + i * 228) as u32);
    }
    let handle = read_u32(this + 0x3728);
    if handle as i32 != -1 {
        let manager = read_u32(0x8042_9D40);
        call2(0x8006_6860, manager, handle);
    }
    1
}

/// Turns the wheel, moves its collision and pushes the players standing on it.
///
/// # Original (untabled)
/// - Address: `0x806818A0` (`d_basesNP`), 316 bytes.
pub unsafe fn execute_806818a0(this: usize) -> u32 {
    let method = virtual_slot(this, 0x394, 0x10);
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8068_1C50usize), this as u32);
    if read_u8(this + 0x348) != 0 {
        let speed = read_u16(this + 0x4D0);
        let angle = read_u16(this + 0x104);
        write_u16(this + 0x104, angle.wrapping_sub(speed));
    } else {
        let angle = read_u16(this + 0x104);
        let speed = read_u16(this + 0x4D0);
        write_u16(this + 0x104, angle.wrapping_add(speed));
    }
    let width = read_f32(this + 0x4D4);
    let constant = platform::rel(0x807C_96FCusize);
    let height = read_f32(constant);
    let collision = (this + 0x3E4) as u32;
    let negated = -width;
    let angle = i32::from(read_u16(this + 0x104) as i16);
    platform::guest_fn!(0x800D_B7D0usize, fn(u32, i32, f32, f32, f32, f32, f32))(
        collision, angle, width, height, negated, height, negated,
    );
    let method = virtual_slot(this, 0x3E4, 0x0C);
    call1(method, collision);
    let method = virtual_slot(this, 0x3E4, 0x10);
    call1(method, collision);
    if read_u32(this + 0x4CC) != 0 {
        let none = read_f32(constant);
        for i in 0..4u32 {
            let at = this + 0x4DC + i as usize * 4;
            if none != read_f32(at) {
                let player = call1(0x8005_F900, i);
                if player != 0 {
                    let push = read_f32(at);
                    platform::guest_fn!(0x8005_7820usize, fn(u32, f32))(player, push);
                }
            }
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Releases the effects and the sound handle.
///
/// # Original (untabled)
/// - Address: `0x80682860` (`d_basesNP`), 148 bytes.
pub unsafe fn delete_80682860(this: usize) -> u32 {
    call1(0x800D_AED0, (this + 0x92C) as u32);
    for i in 0..3 {
        call1(0x8007_F950, (this + 0x3D4 + i * 228) as u32);
        call1(0x8007_F950, (this + 0x680 + i * 228) as u32);
    }
    let handle = read_u32(this + 0xAA4);
    if handle as i32 != -1 {
        let manager = read_u32(0x8042_9D40);
        call2(0x8006_6860, manager, handle);
    }
    1
}

/// Creates the chain of fourteen segments and links them.
///
/// # Original (untabled)
/// - Address: `0x80685EC0` (`d_basesNP`), 488 bytes.
pub unsafe fn create_chain_80685ec0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_9890usize);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let reach = read_f32(data + 0x28);
    let z = read_f32(this + 0xB4);
    let left = fsubs(f64::from(x), f64::from(reach));
    write_f32(this + 0x41C, z);
    let right = fadds(f64::from(reach), f64::from(x));
    write_f32(this + 0x4F4, left);
    write_f32(this + 0x414, x);
    let rise = read_f32(data + 0x2C);
    write_f32(this + 0x418, y);
    let factor = read_f32(data + 8);
    write_f32(this + 0x4F0, right);
    let lift = fmuls(f64::from(rise), f64::from(factor));
    let spacing = read_f32(data + 0x34);
    write_u32(this + 0x420, 0);
    let half = read_f32(data + 0x38);
    write_u32(this + 0x424, 0);
    let base = fmuls(f64::from(spacing), f64::from(half));
    let depth = read_f32(data + 0x30);
    write_u32(this + 0x428, 0);
    let top = fadds(f64::from(y), f64::from(lift));
    let origin = read_f32(data + 0x3C);
    for at in (0x42C..=0x454).step_by(4) {
        write_u32(this + at, 0);
    }
    write_f32(stack, x);
    write_f32(stack + 4, top);
    write_f32(stack + 8, depth);
    let mut previous = 0u32;
    for i in 0..14u32 {
        let centre = read_f32(this + 0x414);
        let start = fsubs(f64::from(centre), f64::from(origin));
        let along = fmuls(f64::from(spacing), f64::from(i as f32));
        let along = fadds(f64::from(start), f64::from(along));
        write_f32(stack, fadds(f64::from(base), f64::from(along)));
        let segment = call5(0x8006_4610, 302, i, stack as u32, 0, 0);
        write_u32(segment as usize + 0x6A0, previous);
        if previous != 0 {
            write_u32(previous as usize + 0x69C, segment);
        }
        write_u32(this + 0x420 + i as usize * 4, segment);
        previous = segment;
    }
    write_u32(previous as usize + 0x69C, 0);
    call1(platform::rel(0x8068_60E0usize), this as u32);
    let method = virtual_slot(this, 0x4D4, 0x0C);
    call3(method, (this + 0x4D4) as u32, 32, 0);
    change_actor_state(this, platform::rel(0x8082_A930u32));
    1
}

/// Asserts that `index` is inside the pool at `this`.
unsafe fn check_item_index(this: usize, index: i32) {
    if !(index >= 0 && index < read_u32(this + 4) as i32) {
        let method = virtual_slot(this, 0, 0x18);
        call1(method, this as u32);
    }
}

/// Asserts that `index` is inside the flag array at `this + 0xC`.
unsafe fn check_flag_index(this: usize, index: i32) {
    if !(index >= 0 && index < read_u32(this + 0x10) as i32) {
        let method = virtual_slot(this, 0x0C, 0x18);
        call1(method, (this + 0x0C) as u32);
    }
}

/// Takes the first free 20-byte entry of the pool, or returns null.
///
/// # Original (untabled)
/// - Address: `0x806863E0` (`d_basesNP`), 304 bytes.
pub unsafe fn pool_take_806863e0(this: usize) -> u32 {
    let mut i = 0i32;
    while i < read_u32(this + 4) as i32 {
        check_flag_index(this, i);
        let flags = read_u32(this + 0x14) as usize;
        if read_u8(flags + i as usize) & 1 == 0 {
            check_flag_index(this, i);
            let flags = read_u32(this + 0x14) as usize;
            let flag = read_u8(flags + i as usize);
            write_u8(flags + i as usize, flag | 1);
            let used = read_u32(this + 0x18);
            write_u32(this + 0x18, used.wrapping_add(1));
            check_item_index(this, i);
            let items = read_u32(this + 8);
            return items.wrapping_add((i as u32).wrapping_mul(20));
        }
        i += 1;
    }
    0
}

/// Frees the pool entry at `item`, whose entries are `stride` bytes.
unsafe fn pool_release(this: usize, item: u32, stride: u32) -> u32 {
    let mut i = 0i32;
    let mut offset = 0u32;
    loop {
        let count = read_u32(this + 4) as i32;
        if i >= count {
            return 0;
        }
        if !(i >= 0 && i < count) {
            let method = virtual_slot(this, 0, 0x18);
            call1(method, this as u32);
        }
        if item == read_u32(this + 8).wrapping_add(offset) {
            break;
        }
        offset = offset.wrapping_add(stride);
        i += 1;
    }
    check_flag_index(this, i);
    let flags = read_u32(this + 0x14) as usize;
    if read_u8(flags + i as usize) & 1 == 0 {
        return 0;
    }
    let used = read_u32(this + 0x18);
    write_u32(this + 0x18, used.wrapping_sub(1));
    check_flag_index(this, i);
    let flags = read_u32(this + 0x14) as usize;
    let flag = read_u8(flags + i as usize);
    write_u8(flags + i as usize, flag & 0xFE);
    1
}

/// Returns a 20-byte entry to the pool.
///
/// # Original (untabled)
/// - Address: `0x80686CB0` (`d_basesNP`), 344 bytes.
pub unsafe fn pool_release_80686cb0(this: usize, item: u32) -> u32 {
    pool_release(this, item, 20)
}

/// Resizes the flag array to the pool's size and marks every entry free.
///
/// # Original (untabled)
/// - Address: `0x80687110` (`d_basesNP`), 184 bytes.
pub unsafe fn pool_reset_80687110(this: usize, heap: u32) {
    let vtable = read_u32(this + 0x0C) as usize;
    let count = read_u32(this + 4);
    let method = read_u32(vtable + 0x10) as usize;
    call4(method, (this + 0x0C) as u32, count, heap, 0);
    write_u32(this + 0x18, 0);
    let mut i = 0i32;
    while i < read_u32(this + 4) as i32 {
        check_flag_index(this, i);
        let flags = read_u32(this + 0x14) as usize;
        let flag = read_u8(flags + i as usize);
        write_u8(flags + i as usize, flag & 0xFE);
        i += 1;
    }
}

/// Takes the pool entry at `item` if it is free.
///
/// # Original (untabled)
/// - Address: `0x806871D0` (`d_basesNP`), 340 bytes.
pub unsafe fn pool_claim_806871d0(this: usize, item: u32) -> u32 {
    let mut i = 0i32;
    let mut offset = 0u32;
    while i < read_u32(this + 4) as i32 {
        check_flag_index(this, i);
        let flags = read_u32(this + 0x14) as usize;
        if read_u8(flags + i as usize) & 1 == 0 {
            check_item_index(this, i);
            if item == read_u32(this + 8).wrapping_add(offset) {
                check_flag_index(this, i);
                let flags = read_u32(this + 0x14) as usize;
                let flag = read_u8(flags + i as usize);
                write_u8(flags + i as usize, flag | 1);
                let used = read_u32(this + 0x18);
                write_u32(this + 0x18, used.wrapping_add(1));
                return 1;
            }
        }
        offset = offset.wrapping_add(20);
        i += 1;
    }
    0
}

/// Places the object from its settings and picks its direction toward the player.
///
/// # Original (untabled)
/// - Address: `0x80687AF0` (`d_basesNP`), 376 bytes.
pub unsafe fn create_80687af0(this: usize) -> u32 {
    let data = platform::rel(0x807C_9900usize);
    let param = read_u32(this + 4);
    let depth = read_f32(data + 4);
    let tiles = ((param >> 16) & 0xFF) as f32;
    let unit = read_f32(data);
    let x = read_f32(this + 0xAC);
    let gravity = read_f32(data + 8);
    let fall = read_f32(data + 0x0C);
    write_u16(this + 0x104, 16384);
    let shift = fmuls(f64::from(unit), f64::from(tiles));
    let accel = read_f32(data + 0x10);
    write_f32(this + 0x114, depth);
    let x = fadds(f64::from(x), f64::from(shift));
    write_f32(this + 0xF4, gravity);
    write_f32(this + 0xAC, x);
    write_f32(this + 0xF8, fall);
    write_f32(this + 0xFC, accel);
    let index = read_u8(this + 0x38D) as i8;
    let player = call1(0x8005_F900, index as u32) as usize;
    let odd = read_u32(this + 4) & 1 != 0;
    let kind = read_u32(this + 0x558);
    let speed_y = read_f32(data + if odd { 0x10 } else { 0x14 });
    write_f32(this + 0xEC, speed_y);
    let mut backwards = false;
    if kind == 2 {
        let player_x = read_f32(player + 0xAC);
        let own_x = read_f32(this + 0xAC);
        backwards = if odd { player_x > own_x } else { player_x < own_x };
    }
    if backwards {
        let speed = read_f32(data + 0x18);
        let angle = read_u16(0x8042_B750);
        write_u8(this + 0x348, 0);
        write_f32(this + 0xE8, speed);
        write_u16(this + 0x550, angle.wrapping_neg());
        0
    } else {
        let speed = read_f32(data + 0x1C);
        let angle = read_u16(0x8042_B750);
        write_u8(this + 0x348, 1);
        write_f32(this + 0xE8, speed);
        write_u16(this + 0x550, angle);
        1
    }
}

/// Picks the state from what the state object reports, draws and moves.
///
/// # Original (untabled)
/// - Address: `0x80688340` (`d_basesNP`), 668 bytes.
pub unsafe fn execute_80688340(this: usize) -> u32 {
    let idle = 0x8035_7BF4u32;
    let other = platform::rel(0x8082_AAF0u32);
    let fallen = platform::rel(0x8082_AAB0u32);

    let resting = state_query(this, idle) != 0 || state_query(this, other) != 0;
    let held = resting || state_query(this, fallen) != 0;
    if !held {
        let owner = call1(0x8016_2590, this as u32) as usize;
        if owner != 0 && (read_u8(owner + 0x390) != 0 || state_query(owner, 0x8035_8004) != 0) {
            change_actor_state(this, fallen);
        }
    }
    let method = virtual_slot(this, 0x394, 0x10);
    call1(method, (this + 0x394) as u32);
    let resting = state_query(this, idle) != 0 || state_query(this, other) != 0;
    let held = resting || state_query(this, fallen) != 0;
    if !held {
        let method = virtual_slot(this, 0x580, 0xA0);
        call6(
            method,
            (this + 0x580) as u32,
            platform::rel(0x807E_E5E0u32),
            0,
            (this + 0xAC) as u32,
            0,
            0,
        );
    }
    call1(platform::rel(0x8068_8610usize), this as u32);
    1
}

/// Counts down and applies the offsets to the scale; removes the object when done.
///
/// # Original (untabled)
/// - Address: `0x8068AC40` (`d_basesNP`), 88 bytes.
pub unsafe fn shrink_8068ac40(this: usize) -> u32 {
    let timer = read_u32(this + 0x550);
    let left = timer.wrapping_sub(1);
    write_u32(this + 0x550, left);
    if (left as i32) <= 0 {
        return call1(0x8016_2510, this as u32);
    }
    let x = read_f32(this + 0xDC);
    let step_x = read_f32(this + 0x544);
    let y = read_f32(this + 0xE0);
    let x = fsubs(f64::from(x), f64::from(step_x));
    let step_y = read_f32(this + 0x548);
    let kind = read_u32(this + 0x558);
    let y = fsubs(f64::from(y), f64::from(step_y));
    let z = read_f32(this + 0xE4);
    let step_z = read_f32(this + 0x54C);
    write_f32(this + 0xDC, x);
    let z = fsubs(f64::from(z), f64::from(step_z));
    write_f32(this + 0xE0, y);
    write_f32(this + 0xE4, z);
    if kind != 1 {
        return this as u32;
    }
    call1(platform::rel(0x8068_AAD0usize), this as u32)
}

/// Plays `sound` at the actor's position.
unsafe fn play_at(actor: usize, position_out: usize, sound: u32) {
    let audio = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, position_out as u32, (actor + 0xAC) as u32);
    call4(0x8019_8C30, audio, sound, position_out as u32, 0);
}

/// Hits `actor` with the thrown object.
unsafe fn hit_actor(actor: usize, direction: u32) {
    call2(platform::rel(0x8068_C140usize), actor as u32, direction);
}

/// Collision response: reacts to what this object ran into.
///
/// # Original (untabled)
/// - Address: `0x8068BD70` (`d_basesNP`), 700 bytes.
pub unsafe fn on_collision_8068bd70(cc: usize, other_cc: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let other = read_u32(other_cc + 4) as usize;
    let actor = read_u32(cc + 4) as usize;
    let other_x = read_f32(other + 0xAC);
    let own_x = read_f32(actor + 0xAC);
    let category = read_u8(other + 0x38C);
    let direction = u32::from(!(own_x >= other_x));
    if category == 1 || category == 2 {
        if category == 2 {
            let info = actor_call(other, 0x6C) as usize;
            if read_u8(info) >= 4 {
                return;
            }
        }
        if read_u8(other_cc + 0x2C) == 1 {
            return;
        }
        if read_u8(other_cc + 0x2D) == 3 {
            call2(platform::rel(0x8068_BC40usize), actor as u32, other as u32);
            if read_u32(actor + 4) & 1 == 1 {
                hit_actor(actor, direction);
            } else {
                call2(platform::rel(0x8068_C210usize), actor as u32, direction);
            }
        } else if actor_call(other, 0x3F0) == 0 {
            let method = virtual_slot(other, 0x60, 0x3F4);
            call3(method, other as u32, actor as u32, 0);
        }
        let flags = read_u8(cc + 0xA1);
        write_u8(cc + 0xA1, flags | 2);
        return;
    }
    let other_id = read_u32(other);
    if other_id == read_u32(actor + 0x468) {
        return;
    }
    if read_u8(other_cc + 0x2D) == 9 {
        let flags = read_u8(cc + 0xA1);
        write_u8(cc + 0xA1, flags | 2);
        if read_u16(other + 8) == 0x176 {
            hit_actor(actor, direction);
        }
        return;
    }
    let profile = read_u16(other + 8);
    if profile == 0x69 {
        play_at(actor, stack + 8, 614);
        let flags = read_u8(cc + 0xA1);
        write_u8(cc + 0xA1, flags | 2);
    } else if profile == 0x68 {
        play_at(actor, stack, 617);
        let y = read_f32(other + 0xB0);
        let x = read_f32(other + 0xAC);
        let z = read_f32(platform::rel(0x807C_9B14usize));
        write_f32(stack + 0x10, x);
        write_f32(stack + 0x14, y);
        write_f32(stack + 0x18, z);
        call1(0x8009_43B0, (stack + 0x10) as u32);
    }
}

/// Releases the effects and the sound handle.
///
/// # Original (untabled)
/// - Address: `0x8068E620` (`d_basesNP`), 124 bytes.
pub unsafe fn delete_8068e620(this: usize) -> u32 {
    let mut effect = this + 0x3D0;
    let mut i = 0i32;
    while i < read_u32(this + 0xC68) as i32 {
        call1(0x8007_F950, effect as u32);
        effect += 228;
        i += 1;
    }
    let handle = read_u32(this + 0xC40);
    if handle as i32 != -1 {
        let manager = read_u32(0x8042_9D40);
        call2(0x8006_6860, manager, handle);
    }
    1
}

/// Walks the course rail named in the settings and adds each of its points.
///
/// # Original (untabled)
/// - Address: `0x8068F120` (`d_basesNP`), 188 bytes.
pub unsafe fn create_rail_8068f120(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let param = read_u32(this + 4);
    let rail = param >> 24;
    write_u32(this + 0x394, rail);
    let scene = read_u32(0x8042_A1C8) as usize;
    let manager = read_u32(0x8042_9D30);
    let area = u32::from(read_u8(scene + 0x120E));
    call3(0x8006_6220, manager, rail, area);
    for i in 0..32u32 {
        let manager = read_u32(0x8042_9D30);
        let point = call3(0x8006_6330, manager, i, stack as u32);
        if point == 0 {
            break;
        }
        let tile = read_u32(stack);
        let table = read_u32(0x8042_9D48);
        let shifted = tile << 1;
        call4(
            platform::rel(0x8068_F220usize),
            this as u32,
            point,
            table.wrapping_add(tile).wrapping_add(2016),
            table.wrapping_add(shifted).wrapping_add(16),
        );
    }
    1
}

/// Reads a double as its two words.
unsafe fn read_f64(at: usize) -> f64 {
    let high = read_u32(at);
    let low = read_u32(at + 4);
    f64::from_bits((u64::from(high) << 32) | u64::from(low))
}

/// The speed scaled by `+0xDDC` while the owner is in water, else the default.
///
/// # Original (untabled)
/// - Address: `0x8069A5F0` (`d_basesNP`), 132 bytes.
pub unsafe fn get_speed_8069a5f0(this: usize) -> f32 {
    let data = platform::rel(0x807C_A078usize);
    let owner = actor_call(this, 0x3B4) as usize;
    let object = read_u32(owner + 0x5F8) as usize;
    let method = virtual_slot(object, 0, 0x14);
    if call1(method, object as u32) != 0 {
        let scale = read_f32(this + 0xDDC);
        let factor = read_f64(data + 0x68);
        let base = read_f64(data + 0x60);
        (base + factor * f64::from(scale)) as f32
    } else {
        read_f32(data + 0x20)
    }
}

/// Whether the owner's object at `+0x5F8` answers either of its two queries.
unsafe fn owner_in_either(owner: usize) -> bool {
    let object = read_u32(owner + 0x5F8) as usize;
    let method = virtual_slot(object, 0, 0x0C);
    if call1(method, object as u32) != 0 {
        return true;
    }
    let object = read_u32(owner + 0x5F8) as usize;
    let method = virtual_slot(object, 0, 0x10);
    call1(method, object as u32) != 0
}

/// Applies the two float methods pairs to gravity and acceleration.
unsafe fn update_limits(this: usize) {
    let set = platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32));
    let second = actor_call_f32(this, 0x350);
    let first = actor_call_f32(this, 0x34C);
    set((this + 0x114) as u32, first, second);
    let second = actor_call_f32(this, 0x358);
    let first = actor_call_f32(this, 0x354);
    set((this + 0x11C) as u32, first, second);
    actor_call(this, 0x344);
    let value = actor_call(this, 0x374) as i16;
    call2(0x800A_4480, this as u32, value as u32);
}

/// Per-frame update: physics, facing, collisions and the fall check.
///
/// # Original (untabled)
/// - Address: `0x8069B320` (`d_basesNP`), 808 bytes.
pub unsafe fn execute_8069b320(this: usize) {
    let data = platform::rel(0x807C_A078usize);
    let method = virtual_slot(this, 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    let owner = actor_call(this, 0x2DC) as usize;
    if owner_in_either(owner) {
        actor_call(this, 0x380);
    }
    let y = read_f32(this + 0xB0);
    let floor = read_f32(this + 0x754);
    let mut low = y < floor;
    if !low {
        let speed = read_f32(this + 0xEC);
        low = speed < read_f32(data + 0x84);
    }
    if low {
        write_u8(this + 0xD33, 1);
    }
    let x = read_f32(this + 0xAC);
    let right = read_f32(this + 0xDA0);
    if x < right {
        write_u8(this + 0x348, 0);
    } else {
        let left = read_f32(this + 0xD9C);
        if left < x {
            write_u8(this + 0x348, 1);
        }
    }
    if read_u8(this + 0x348) == 1 {
        write_u8(this + 0xD31, 1);
    } else {
        write_u8(this + 0xD32, 1);
    }
    let angle = i32::from(read_u16(this + 0x744) as i16);
    let factor = read_f32(data + 0x88);
    let speed = read_f32(this + 0xE8);
    let angle = angle as f32;
    let speed = fmuls(f64::from(speed), f64::from(factor));
    let angle = fmuls(f64::from(angle), f64::from(factor));
    write_f32(this + 0xE8, speed);
    write_u16(this + 0x744, fctiwz(angle) as u16);
    call1(0x800A_4E90, this as u32);
    actor_call(this, 0x33C);
    actor_call(this, 0x340);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    update_limits(this);
    let sensor = (this + 0x1EC) as u32;
    if call1(0x8007_2BC0, sensor) != 0 {
        rest_on_ground(this, data + 0x14);
    }
    if call2(0x8006_EF40, sensor, 0) != 0 {
        let speed = read_f32(this + 0xEC);
        let rest = read_f32(data + 0x14);
        if speed > rest {
            write_f32(this + 0xEC, rest);
        }
    }
    call2(0x8006_FA40, sensor, 0);
    call1(platform::rel(0x8069_9E30usize), this as u32);
    if call1(platform::rel(0x8069_A230usize), this as u32) == 0
        && call1(platform::rel(0x8069_9B60usize), this as u32) != 0
    {
        change_actor_state(this, platform::rel(0x8082_B630u32));
    }
}

/// Plays the roar (sound 1452) from this actor's position.
unsafe fn play_roar(this: usize, position_out: usize) {
    let id = read_u32(this);
    let audio = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, position_out as u32, (this + 0xAC) as u32);
    call5(0x8019_8660, audio, 1452, id, position_out as u32, 0);
}

/// Adds the turn speed at `+0xD78` to the facing angle.
unsafe fn apply_turn(this: usize) {
    let turn = read_u16(this + 0xD78);
    let angle = read_u16(this + 0x102);
    write_u16(this + 0x102, angle.wrapping_add(turn));
    call1(0x8009_55F0, this as u32);
}

/// Per-frame update of the turning state machine.
///
/// # Original (untabled)
/// - Address: `0x8069CB60` (`d_basesNP`), 1264 bytes.
pub unsafe fn execute_8069cb60(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_A078usize);
    let method = virtual_slot(this, 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    call2(0x8016_6280, (this + 0x5BC) as u32, 0);
    actor_call(this, 0x33C);
    actor_call(this, 0x340);
    let sensor = (this + 0x1EC) as u32;
    call1(0x8007_2BC0, sensor);
    call2(0x8006_EF40, sensor, 0);
    call2(0x8006_FA40, sensor, 0);
    let table = platform::rel(0x807F_1340usize);
    match read_u32(this + 0x360) {
        1 => {
            call3(0x8015_F4F0, (this + 0x102) as u32, 0, 4096);
            let timer = read_u32(this + 0xD80).wrapping_sub(1);
            write_u32(this + 0xD80, timer);
            if timer != 0 {
                return;
            }
            let state = read_u32(this + 0x360);
            write_u32(this + 0x360, state.wrapping_add(1));
            let owner = actor_call(this, 0x2DC) as usize;
            let object = read_u32(owner + 0x5F8) as usize;
            if (read_u32(object + 4) as i32) > 0 {
                return;
            }
            let owner = actor_call(this, 0x2DC) as usize;
            change_actor_state(owner, 0x8035_7AB4);
            change_actor_state(this, 0x8035_7F9C);
        }
        2 => {
            apply_turn(this);
            play_roar(this, stack + 8);
            let count = read_u32(this + 0xD7C);
            let wanted = i32::from(read_u16(table + 0x1C) as i16);
            if count as i32 == wanted {
                let angle = read_u16(this + 0x102) as i16;
                if angle < -24576 || angle > 24576 {
                    return;
                }
                let owner = actor_call(this, 0x3B4) as usize;
                change_actor_state(owner, platform::rel(0x80C6_F5B0u32));
                let side = usize::from(read_u8(this + 0x348));
                let state = read_u32(this + 0x360);
                let speed = read_u8(0x8042_C1A0 + side) as i8;
                write_u32(this + 0x360, state.wrapping_add(1));
                write_u16(this + 0xD78, ((i32::from(speed) as u32) << 11) as u16);
            } else {
                write_u32(this + 0xD7C, count.wrapping_sub(1));
            }
        }
        3 => {
            apply_turn(this);
            play_roar(this, stack);
            let turn = i32::from(read_u16(this + 0xD78) as i16);
            let damping = read_f32(data + 0x24);
            let turn = fmuls(f64::from(turn as f32), f64::from(damping));
            let zero = read_f32(data + 0x14);
            let turn = fctiwz(turn) as u16;
            write_u16(this + 0xD78, turn);
            let signed = f32::from(turn as i16);
            let size = if signed > zero { signed } else { -signed };
            let minimum = read_f32(data + 0x90);
            let step = if minimum < size { size } else { minimum };
            let zero = read_f32(data + 0x14);
            let pull = read_f32(data + if signed > zero { 0x20 } else { 0x84 });
            let angle = i32::from(read_u16(this + 0x102) as i16);
            let next_turn = fctiwz(fmuls(f64::from(pull), f64::from(step)));
            let speed = read_f32(this + 0xE8);
            let angle = angle as f32;
            let damping = read_f32(data + 0x24);
            let zero = read_f32(data + 0x14);
            let speed = fmuls(f64::from(speed), f64::from(damping));
            write_u16(this + 0xD78, next_turn as u16);
            write_f32(this + 0xE8, speed);
            let away = if angle > zero { angle } else { -angle };
            let limit = actor_call(this, 0x374) as i16;
            let within = away <= f32::from(limit);
            let speed = read_f32(this + 0xE8);
            let zero = read_f32(data + 0x14);
            let speed = if speed > zero { speed } else { -speed };
            if speed < read_f32(table + 0x18) && within {
                let zero = read_f32(data + 0x14);
                write_f32(this + 0xE8, zero);
                write_u16(this + 0xD78, 0);
                write_u16(this + 0x102, 0);
                actor_call(this, 0x394);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        4 => {
            let owner = actor_call(this, 0x2DC) as usize;
            if state_query(owner, platform::rel(0x80C6_F5F0u32)) == 0 {
                return;
            }
            let owner = actor_call(this, 0x2DC);
            if call1(0x8016_9020, owner.wrapping_add(1604)) == 0 {
                return;
            }
            change_actor_state(this, platform::rel(0x8082_B5ACu32));
            let owner = actor_call(this, 0x2DC) as usize;
            change_actor_state(owner, 0x8035_78F4);
        }
        _ => {}
    }
}

/// A random whole number of frames: a base plus a random part of a range.
///
/// # Original (untabled)
/// - Address: `0x8069E470` (`d_basesNP`), 276 bytes.
pub unsafe fn random_time_8069e470(this: usize) -> u32 {
    let owner = actor_call(this, 0x2DC) as usize;
    let busy = owner_in_either(owner);
    let data = platform::rel(0x807C_A160usize);
    let (range_at, base_at) = if busy { (0x80, 0x7C) } else { (0x88, 0x84) };
    let range = read_f32(data + range_at);
    let limit = platform::guest_fn!(0x802D_CC4Cusize, fn(f32) -> u32)(range);
    let random = call1(0x800B_2EE0, limit);
    let base = read_f32(data + base_at);
    fctiwz(fadds(f64::from(base), f64::from(random as f32)))
}

/// Keeps a resting actor on the ground.
unsafe fn rest_on_ground(this: usize, rest_at: usize) {
    let speed = read_f32(this + 0xEC);
    let rest = read_f32(rest_at);
    if speed < rest {
        write_f32(this + 0xEC, rest);
    }
}

/// Per-frame update of the jumping state machine, then the light effect.
///
/// # Original (untabled)
/// - Address: `0x806A1A20` (`d_basesNP`), 756 bytes.
pub unsafe fn execute_806a1a20(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_A280usize);
    let method = virtual_slot(this, 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    call2(0x8016_6280, (this + 0x5BC) as u32, 0);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let sensor = (this + 0x1EC) as u32;
    // The sound at the actor's position, then the method that goes with it.
    let play = |position_out: usize, sound: u32| {
        let audio = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, position_out as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, audio, sound, position_out as u32, 0);
        call1(platform::rel(0x806A_1850usize), this as u32);
    };
    match read_u32(this + 0x360) {
        1 => {
            if call1(0x8007_2BC0, sensor) != 0 {
                rest_on_ground(this, data + 0x14);
            }
            let speed = read_f32(this + 0xEC);
            let rest = read_f32(data + 0x14);
            if speed > rest {
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            let angle = read_u16(this + 0x104);
            write_u16(this + 0x104, angle.wrapping_add(768));
            if call1(0x8007_2BC0, sensor) != 0 {
                play(stack + 8, 1445);
                let speed = read_f32(this + 0xEC);
                let rest = read_f32(data + 0x14);
                if speed < rest {
                    let negated = -speed;
                    let bounce = read_f32(data + 0x20);
                    let stop = read_f32(data + 0x24);
                    let bounce = fmuls(f64::from(bounce), f64::from(negated));
                    write_f32(this + 0xEC, bounce);
                    if bounce < stop {
                        let state = read_u32(this + 0x360);
                        write_u32(this + 0x360, state.wrapping_add(1));
                    }
                }
            }
        }
        3 => {
            call3(0x8015_F560, (this + 0x104) as u32, 0, 256);
            if call1(0x8007_2BC0, sensor) != 0 {
                let speed = read_f32(this + 0xEC);
                let rest = read_f32(data + 0x14);
                if speed < rest {
                    play(stack, 1446);
                    let state = read_u32(this + 0x360);
                    let rest = read_f32(data + 0x14);
                    write_f32(this + 0xEC, rest);
                    write_u32(this + 0x360, state.wrapping_add(1));
                }
            }
        }
        4 => {
            if call1(0x8007_2BC0, sensor) != 0 {
                rest_on_ground(this, data + 0x14);
            }
        }
        _ => {}
    }
    if read_u8(this + 0xDE1) == 0 {
        return;
    }
    call3(0x8016_8180, (this + 0x544) as u32, 0, (stack + 0x40) as u32);
    let ax = read_f32(stack + 0x44);
    let ay = read_f32(stack + 0x54);
    let az = read_f32(stack + 0x64);
    write_f32(stack + 0x1C, ax);
    write_f32(stack + 0x20, ay);
    write_f32(stack + 0x24, az);
    write_f32(stack + 0x34, ax);
    write_f32(stack + 0x38, ay);
    write_f32(stack + 0x3C, az);
    call1(0x8017_0980, (stack + 0x34) as u32);
    let size = actor_call_f32(this, 0x314);
    let factor = read_f32(data + 0x10);
    let vz = read_f32(stack + 0x3C);
    let length = fmuls(f64::from(factor), f64::from(size));
    let vy = read_f32(stack + 0x38);
    let vx = read_f32(stack + 0x34);
    let z = read_f32(this + 0xB4);
    let vz = fmuls(f64::from(vz), f64::from(length));
    let y = read_f32(this + 0xB0);
    let vy = fmuls(f64::from(vy), f64::from(length));
    let x = read_f32(this + 0xAC);
    let vx = fmuls(f64::from(vx), f64::from(length));
    write_f32(stack + 0x18, vz);
    write_f32(stack + 0x10, vx);
    write_f32(stack + 0x30, fsubs(f64::from(z), f64::from(vz)));
    write_f32(stack + 0x28, fsubs(f64::from(x), f64::from(vx)));
    write_f32(stack + 0x2C, fsubs(f64::from(y), f64::from(vy)));
    let vtable = read_u32(this + 0xBE8) as usize;
    write_f32(stack + 0x14, vy);
    let method = read_u32(vtable + 0xA0) as usize;
    let effect = (this + 0xBE8) as u32;
    call6(method, effect, platform::rel(0x807F_22C8u32), 0, (stack + 0x28) as u32, 0, 0);
    let vtable = read_u32(this + 0xBE8) as usize;
    let scale = read_f32(data + 0x28);
    let method = read_u32(vtable + 0x2C) as usize;
    platform::guest_fn!(method, fn(u32, u32, f32))(effect, 3, scale);
}

/// Stores the twelve-float bounds that `0x800A42B0` returns at `+0xE5C`.
unsafe fn update_bounds(this: usize, out: usize) {
    call2(0x800A_42B0, out as u32, this as u32);
    for i in 0..12 {
        let value = read_f32(out + i * 4);
        write_f32(this + 0xE5C + i * 4, value);
    }
}

/// Per-frame update while carried by the owner at `+0x738`.
///
/// # Original (untabled)
/// - Address: `0x806A47F0` (`d_basesNP`), 1064 bytes.
pub unsafe fn execute_806a47f0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_A2D8usize);
    let method = virtual_slot(this, 0x544, 0x1C);
    call1(method, (this + 0x544) as u32);
    actor_call(this, 0x3A4);
    call1(0x800A_4E90, this as u32);
    if read_u8(this + 0xD33) != 0 || read_u8(this + 0xD34) != 0 || read_u8(this + 0xD29) != 0 {
        write_u8(this + 0xE95, 1);
    }
    if read_u8(this + 0xD29) != 0 {
        let count = read_u32(this + 0xEA0);
        write_u8(this + 0xE9C, 1);
        write_u32(this + 0xEA0, count.wrapping_add(1));
    }
    if read_u8(this + 0xD29) != 0 {
        let owner = read_u32(this + 0x738) as usize;
        let name = platform::rel(0x807F_283Cu32);
        let info = actor_call(owner, 0x6C) as usize;
        let player = read_u8(info) as i8;
        let players = read_u32(0x8042_A028);
        let entry = read_u32(players.wrapping_add((i32::from(player) as u32) << 2).wrapping_add(4) as usize) as usize;
        if read_u8(entry + 0x55) != 0 {
            let kind = read_u32(entry + 4);
            let value = read_u32(0x8037_7C88u32.wrapping_add(kind << 2) as usize);
            call4(0x802B_C980, value, name, 0, 0);
        }
    }
    let held = read_u32(this + 0x788) != 0;
    let owner = read_u32(this + 0x738);
    call2(if held { 0x8005_6C70 } else { 0x8005_6CB0 }, owner, 148);
    if call1(0x8016_9020, (this + 0x584) as u32) != 0 {
        let z = read_f32(data + 0x11C);
        write_f32(this + 0xB4, z);
    }
    actor_call(this, 0x33C);
    actor_call(this, 0x340);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    update_limits(this);
    let sensor = (this + 0x1EC) as u32;
    if call2(0x8006_EF40, sensor, 0) != 0 {
        let speed = read_f32(this + 0xEC);
        let rest = read_f32(data + 0xB8);
        if speed > rest {
            write_f32(this + 0xEC, rest);
        }
    }
    if call1(0x8007_2BC0, sensor) != 0 {
        rest_on_ground(this, data + 0xB8);
    }
    call1(platform::rel(0x806A_3BE0usize), this as u32);
    update_bounds(this, stack + 8);
    let turn = (this + 0xD4A) as u32;
    if read_u32(this + 0x788) == 0 {
        let angle = i32::from(read_u16(this + 0x102) as i16);
        let factor = read_f32(data + 0x34);
        let value = fctiwz(fmuls(f64::from(angle as f32), f64::from(factor)));
        call3(0x8015_F340, turn, value as i16 as u32, 768);
    } else {
        call3(0x8015_F340, turn, 0, 768);
    }
    let value = read_u16(this + 0xD4A);
    write_u16(stack, value);
    call2(0x8016_EDD0, (this + 0xE5C) as u32, stack as u32);
    let owner = read_u32(this + 0x738) as usize;
    let method = virtual_slot(owner, 0x60, 0x3B8);
    call2(method, owner as u32, (this + 0xE5C) as u32);
    if call1(platform::rel(0x806A_4110usize), this as u32) != 0 {
        call1(platform::rel(0x806A_4410usize), this as u32);
        write_u32(this + 0xE90, 20);
    } else {
        let timer = read_u32(this + 0xE90).wrapping_sub(1);
        write_u32(this + 0xE90, timer);
        if (timer as i32) < 0 {
            call1(platform::rel(0x806A_44A0usize), this as u32);
        }
    }
    let owner = read_u32(this + 0x738);
    if call2(0x8005_6CF0, owner, 4) != 0 {
        change_actor_state(this, platform::rel(0x8082_BA08u32));
    }
}

/// Per-frame update of the throw: wind up, wait, then spin down.
///
/// # Original (untabled)
/// - Address: `0x806A4F60` (`d_basesNP`), 992 bytes.
pub unsafe fn execute_806a4f60(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x807C_A2D8usize);
    let owner = read_u32(this + 0x738);
    if call2(0x8005_6CF0, owner, 80) == 0 {
        let turn = read_u16(this + 0xD4C);
        let angle = read_u16(this + 0x102);
        write_u16(this + 0x102, angle.wrapping_add(turn));
        actor_call(this, 0x33C);
        actor_call(this, 0x340);
        call1(0x8009_55F0, this as u32);
        let sensor = (this + 0x1EC) as u32;
        call2(0x8006_EF40, sensor, 0);
        call1(0x8007_2BC0, sensor);
        call1(platform::rel(0x806A_3BE0usize), this as u32);
        update_bounds(this, stack + 8);
        let turn = read_u16(this + 0xD4C);
        let roll = read_u16(this + 0xD4A).wrapping_add(turn);
        write_u16(this + 0xD4A, roll);
        write_u16(stack, roll);
        call2(0x8016_EDD0, (this + 0xE5C) as u32, stack as u32);
        let owner = read_u32(this + 0x738) as usize;
        let method = virtual_slot(owner, 0x60, 0x3B8);
        call2(method, owner as u32, (this + 0xE5C) as u32);
    } else {
        call1(platform::rel(0x806A_3A50usize), this as u32);
    }
    let state = read_u32(this + 0x360);
    match state {
        1 => {
            let owner = read_u32(this + 0x738);
            if call2(0x8005_6CF0, owner, 80) == 0 {
                let owner = read_u32(this + 0x738) as usize;
                let method = virtual_slot(owner, 0x60, 0x3BC);
                call2(method, owner as u32, 159);
                let method = virtual_slot(this, 0xEAC, 0xA0);
                call6(
                    method,
                    (this + 0xEAC) as u32,
                    platform::rel(0x807F_2854u32),
                    0,
                    (this + 0xAC) as u32,
                    0,
                    0,
                );
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            let timer = read_u32(this + 0xD50).wrapping_sub(1);
            write_u32(this + 0xD50, timer);
            if (timer as i32) < 0 {
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => {
            let turn = i32::from(read_u16(this + 0xD4C) as i16);
            let damping = read_f32(data + 0x2C);
            let zero = read_f32(data + 0xB8);
            let turn = fctiwz(fmuls(f64::from(turn as f32), f64::from(damping))) as u16;
            write_u16(this + 0xD4C, turn);
            let signed = f32::from(turn as i16);
            let size = if signed > zero { signed } else { -signed };
            let limit = actor_call(this, 0x374) as i16;
            let mut step = f32::from(limit);
            if step < size {
                step = size;
            }
            let signed = f32::from(read_u16(this + 0xD4C) as i16);
            let zero = read_f32(data + 0xB8);
            let pull = read_f32(data + if signed > zero { 0xC0 } else { 0xC4 });
            let next_turn = fmuls(f64::from(pull), f64::from(step));
            let speed = read_f32(this + 0xE8);
            let damping = read_f32(data + 0x2C);
            let speed = fmuls(f64::from(speed), f64::from(damping));
            write_u16(this + 0xD4C, fctiwz(next_turn) as u16);
            write_f32(this + 0xE8, speed);
            actor_call(this, 0x370);
            let speed = read_f32(this + 0xE8);
            let zero = read_f32(data + 0xB8);
            let turn = read_u16(this + 0xD4C) as i16;
            let within = turn <= 2816;
            let speed = if speed > zero { speed } else { -speed };
            if speed < read_f32(data + 0x30) && within {
                let zero = read_f32(data + 0xB8);
                write_f32(this + 0xE8, zero);
                let owner = read_u32(this + 0x738);
                let next = if call2(0x8005_6CF0, owner, 4) != 0 {
                    platform::rel(0x8082_BA08u32)
                } else {
                    platform::rel(0x8082_B9C4u32)
                };
                change_actor_state(this, next);
            }
        }
        _ => {}
    }
    let method = virtual_slot(this, 0xEAC, 0xB0);
    call4(method, (this + 0xEAC) as u32, (this + 0xAC) as u32, 0, 0);
}

/// Returns a 4-byte entry to the pool.
///
/// # Original (untabled)
/// - Address: `0x806A6F60` (`d_basesNP`), 344 bytes.
pub unsafe fn pool_release_806a6f60(this: usize, item: u32) -> u32 {
    pool_release(this, item, 4)
}

/// Stores the x velocity along `angle` scaled by the speed at `+0x700`, and returns the y
/// velocity for the caller to store.
unsafe fn velocity(this: usize, angle: impl Fn() -> u16) -> f32 {
    let data = platform::rel(0x807C_A45Cusize);
    let cos = platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32);
    let sin = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    let first = angle();
    let unit = read_f32(data);
    let c = cos(fmuls(f64::from(unit), f64::from(f32::from(first))));
    let speed = read_f32(this + 0x700);
    let second = angle();
    write_f32(this + 0xE8, fmuls(f64::from(speed), f64::from(c)));
    let unit = read_f32(data);
    let s = sin(fmuls(f64::from(unit), f64::from(f32::from(second))));
    let speed = read_f32(this + 0x700);
    fmuls(f64::from(speed), f64::from(s))
}

/// Aims at the target at `+0x6FC`, limited to the arc on its side, and sets the velocity.
///
/// # Original (untabled)
/// - Address: `0x806A7180` (`d_basesNP`), 352 bytes.
pub unsafe fn launch_806a7180(this: usize) {
    let zero_at = platform::rel(0x807C_A454usize);
    let zero = read_f32(zero_at);
    let target = read_u32(this + 0x6FC) as usize;
    let x = read_f32(this + 0xAC);
    let target_x = read_f32(target);
    let behind = !(fsubs(f64::from(target_x), f64::from(x)) > zero);
    write_u8(this + 0x348, u8::from(behind));
    let target = read_u32(this + 0x6FC) as usize;
    let x = read_f32(this + 0xAC);
    let target_x = read_f32(target);
    let target_y = read_f32(target + 4);
    let _target_z = read_f32(target + 8);
    let dx = fsubs(f64::from(target_x), f64::from(x));
    let y = read_f32(this + 0xB0);
    let dy = fsubs(f64::from(target_y), f64::from(y));
    let aim = platform::guest_fn!(0x8016_11C0usize, fn(f32, f32) -> u32)(dy, dx);
    let mut angle = i32::from(aim as i16);
    if read_u8(this + 0x348) == 0 {
        if (angle.wrapping_sub(12289) as u32) & 0xFFFF <= 0x4FFF {
            angle = 12288;
        } else {
            let unsigned = angle as u32 & 0xFFFF;
            if unsigned > 0x8000 && unsigned < 0xD000 {
                angle = -12288;
            }
        }
    } else {
        let unsigned = angle as u32 & 0xFFFF;
        if unsigned <= 0x4FFF {
            angle = 20480;
        } else if unsigned > 0xB000 {
            angle = -20480;
        }
    }
    write_u16(this + 0x104, (angle as u32).wrapping_add(0x1_0000).wrapping_sub(16384) as u16);
    let speed_y = velocity(this, || angle as u16);
    let zero = read_f32(zero_at);
    write_f32(this + 0xF0, zero);
    write_f32(this + 0xEC, speed_y);
}

/// Runs the homing state machine and removes the object when it is off screen.
///
/// # Original (untabled)
/// - Address: `0x806A77D0` (`d_basesNP`), 752 bytes.
pub unsafe fn execute_806a77d0(this: usize) {
    if read_u32(this + 0x6D8) & 0xFFFF == 0 {
        call1(0x8008_C330, (this + 328) as u32);
    }
    let delay = read_u16(this + 0x70E);
    if delay != 0 {
        write_u16(this + 0x70E, delay.wrapping_sub(1));
    }
    let state = read_u32(this + 0x360);
    let angle = || read_u16(this + 0x70A);
    match state {
        1 => {
            if read_u32(this + 0x6DC) == 0 {
                let wait = read_u16(this + 0x704) as i16;
                write_u32(this + 0x360, 2);
                write_u32(this + 0x6DC, wait as u32);
            }
        }
        2 => 'homing: {
            if read_u32(this + 0x6DC) == 0 {
                let target = read_u32(this + 0x6FC) as usize;
                if target != 0 {
                    let y = read_f32(this + 0xB0);
                    let target_y = read_f32(target + 4);
                    let x = read_f32(this + 0xAC);
                    let dy = fsubs(f64::from(y), f64::from(target_y));
                    let target_x = read_f32(target);
                    let z = read_f32(platform::rel(0x807C_A454usize));
                    let dx = fsubs(f64::from(x), f64::from(target_x));
                    let radius = read_f32(this + 0x710);
                    let limit = fmuls(f64::from(radius), f64::from(radius));
                    let xx = fmuls(f64::from(dx), f64::from(dx));
                    let yy = fmuls(f64::from(dy), f64::from(dy));
                    let distance = fadds(f64::from(fmadds(f64::from(z), f64::from(z), f64::from(xx))), f64::from(yy));
                    if distance < limit || read_u16(this + 0x70E) == 0 {
                        write_u32(this + 0x360, state.wrapping_add(1));
                        break 'homing;
                    }
                    let aim = call1(platform::rel(0x806A_6A80usize), this as u32);
                    let wait = read_u16(this + 0x704) as i16;
                    write_u16(this + 0x708, aim as u16);
                    write_u32(this + 0x6DC, wait as u32);
                }
            }
            let turn = read_u16(this + 0x708) as i16;
            if turn < 0 {
                let turn = turn.clamp(-28672, -4096);
                write_u16(this + 0x708, turn as u16);
                call3(0x8015_F4F0, (this + 0x70A) as u32, turn as u32, 128);
            }
            let speed_y = velocity(this, angle);
            write_f32(this + 0xEC, speed_y);
        }
        3 => {
            let speed_y = velocity(this, angle);
            write_f32(this + 0xEC, speed_y);
        }
        _ => {}
    }
    let method = virtual_slot(this, 0x434, 0x14);
    call1(method, (this + 0x434) as u32);
    call1(0x8006_CD40, this as u32);
    actor_call(this, 0x13C);
    if actor_call(this, 0x154) != 0 {
        actor_call(this, 0x164);
        call1(0x8016_2510, this as u32);
    }
}
