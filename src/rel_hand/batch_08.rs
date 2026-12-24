//! `d_basesNP` and `d_en_bossNP` functions with loops, shared tails and other odd shapes, written by hand
//! (batch 08).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call0, call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8,
    write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Calls the virtual method in slot `slot` of an object whose vtable pointer is at `+0x60`.
unsafe fn vcall(object: usize, slot: usize) -> u32 {
    call1(method_at(object + 0x60, slot), object as u32)
}

/// [`vcall`] for a method that returns a float.
unsafe fn vcall_f32(object: usize, slot: usize) -> f32 {
    let method = method_at(object + 0x60, slot);
    platform::guest_fn!(method, fn(u32) -> f32)(object as u32)
}

/// Changes the state of an actor (virtual slot `+0xD4`) to the state ID at `state`.
unsafe fn change_state(object: usize, state: u32) {
    let method = method_at(object + 0x60, 0xD4);
    call2(method, object as u32, state);
}

fn fmul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

fn fdiv(a: f32, b: f32) -> f32 {
    (f64::from(a) / f64::from(b)) as f32
}

fn fadd(a: f32, b: f32) -> f32 {
    fadds(f64::from(a), f64::from(b))
}

fn fsub(a: f32, b: f32) -> f32 {
    fsubs(f64::from(a), f64::from(b))
}

/// The signed-integer-to-float idiom: builds the double at `at` on the stack and subtracts `magic`.
/// The high word must already be there.
unsafe fn int_to_f32(at: usize, value: u32, magic: f64) -> f32 {
    write_u32(at + 4, value ^ 0x8000_0000);
    fsubs(read_f64(at), magic)
}

/// Advances the counter at `address` unless it is already past 500.
unsafe fn advance_index(address: usize) {
    let index = read_u32(address);
    if (index as i32) <= 500 {
        write_u32(address, index.wrapping_add(1));
    }
}

/// Runs one frame of the sequence: fires the timed script entries, then the current step.
///
/// # Original (untabled)
/// - Address: `0x807B5290` (`d_basesNP`), 2040 bytes.
pub unsafe fn run_sequence_807b5290(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let state = read_u32(this + 0x198);
    let message_source = read_u32(0x8042_A040);
    let constants = platform::rel(0x807D_07E8usize);
    let strings = platform::rel(0x8081_F6B8usize);
    let mut finish = false;
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x18, 0x4330_0000);
    write_u8(this + 0x19D, 0);

    if (state as i32) <= 1 {
        if read_u32(this + 0x14C) == 60 {
            call1(0x800B_5280, 1);
        }
        if read_u32(this + 0x14C) == 500 {
            call0(0x800B_52C0);
        }
    }
    if read_u32(this + 0x198) == 2 {
        if read_u32(this + 0x14C) == 3100 {
            let player = call2(0x800E_0380, read_u32(0x8042_A040), 0xFFFF_FFFF);
            if call3(0x800C_E350, player, 8, 1) & 0xFF != 0 {
                call1(0x800B_5280, 3);
            } else {
                call1(0x800B_5280, 2);
            }
        }
        if read_u32(this + 0x14C) == 3400 {
            call0(0x800B_52C0);
        }
    }
    call1(0x800D_8EA0, (this + 124) as u32);

    let step = read_u32(this + 0x164);
    match step {
        0 | 1 => {
            if step == 0 {
                let state = read_u32(this + 0x198);
                let (first_name, second_name) = if (state as i32) <= 1 {
                    (1128, 1152)
                } else if state == 2 {
                    (1180, 1208)
                } else {
                    (1236, 1268)
                };
                let manager = read_u32(0x8042_A038);
                let first = call3(
                    0x800D_F180,
                    manager.wrapping_add(4),
                    (strings + 1068) as u32,
                    (strings + first_name) as u32,
                );
                let manager = read_u32(0x8042_A038);
                let second = call3(
                    0x800D_F180,
                    manager.wrapping_add(4),
                    (strings + 1080) as u32,
                    (strings + second_name) as u32,
                );
                let next = read_u32(this + 0x164).wrapping_add(1);
                write_u32(this + 0xC0, first);
                write_u32(this + 0xC4, second);
                write_u32(this + 0x164, next);
            }

            // Script entries are 36 bytes: time, kind, arguments.
            let index = read_u32(this + 0x150);
            let table = read_u32(this + 0xC0) as usize;
            let offset = index.wrapping_mul(36) as usize;
            let frame = read_u32(this + 0x14C) as i32;
            if frame >= read_u32(table + offset) as i32 {
                let entry = table + offset;
                if read_u32(entry + 4) == 1 {
                    write_u32(this + 0x168, read_u32(entry + 8));
                }
                let index = read_u32(this + 0x150);
                let table = read_u32(this + 0xC0) as usize;
                let entry = table + index.wrapping_mul(36) as usize;
                if read_u32(entry + 4) == 5 {
                    if read_u32(this + 0x198) == 0 {
                        write_u32(this + 0x194, 0xFFFF_FFFF);
                    }
                    finish = true;
                }
                advance_index(this + 0x150);
            }

            let index = read_u32(this + 0x158);
            let table = read_u32(this + 0xC0) as usize;
            let offset = index.wrapping_mul(36) as usize;
            let frame = read_u32(this + 0x14C) as i32;
            let time = read_u32(table + offset) as i32;
            if frame >= time {
                let entry = table + offset;
                if read_u32(entry + 4) == 4 && frame == time {
                    let value = read_u32(entry + 0xC);
                    let names = strings + 968;
                    let magic = read_f64(constants + 0x10);
                    write_u32(stack + 0x14, value ^ 0x8000_0000);
                    write_f32(stack, fsubs(read_f64(stack + 0x10), magic));
                    let value = read_u32(entry + 0x10);
                    write_f32(stack + 4, int_to_f32(stack + 0x18, value, magic));
                    let value = read_u32(entry + 0x14);
                    write_f32(stack + 8, int_to_f32(stack + 0x10, value, magic));
                    let name = read_u32(names + (read_u32(entry + 8) << 2) as usize);
                    call5(0x8016_C890, name, 0, stack as u32, 0, 0);
                    write_u8(this + 0x19D, 1);
                }
                advance_index(this + 0x158);
            }

            let index = read_u32(this + 0x160);
            let table = read_u32(this + 0xC0) as usize;
            let offset = index.wrapping_mul(36) as usize;
            let frame = read_u32(this + 0x14C) as i32;
            let time = read_u32(table + offset) as i32;
            if frame >= time {
                let entry = table + offset;
                if read_u32(entry + 4) == 6 && frame == time {
                    let value = read_u32(entry + 8);
                    call4(0x800D_8E40, read_u32(0x8042_A008), 0xFFFF_FFFF, value, 0);
                }
                advance_index(this + 0x160);
            }

            let index = read_u32(this + 0x154);
            let table = read_u32(this + 0xC0) as usize;
            let offset = index.wrapping_mul(36) as usize;
            let frame = read_u32(this + 0x14C) as i32;
            if frame > read_u32(table + offset) as i32 {
                let entry = table + offset;
                if read_u32(entry + 4) == 2 {
                    let value = read_u32(entry + 8);
                    let magic = read_f64(constants + 0x10);
                    write_f32(this + 0x16C, int_to_f32(stack + 0x18, value, magic));
                    for i in 1..6usize {
                        let value = read_u32(entry + 8 + i * 4);
                        let at = if i % 2 == 1 { stack + 0x10 } else { stack + 0x18 };
                        write_f32(this + 0x16C + i * 4, int_to_f32(at, value, magic));
                    }
                    let value = read_u32(entry + 0x20);
                    write_u32(this + 0x190, value);
                    write_u32(this + 0x194, value);
                }
                advance_index(this + 0x154);
            }

            loop {
                let index = read_u32(this + 0x15C);
                let table = read_u32(this + 0xC4) as usize;
                let offset = index.wrapping_mul(36) as usize;
                let frame = read_u32(this + 0x14C);
                let entry = table + offset;
                if frame != read_u32(entry) {
                    break;
                }
                if read_u32(entry + 4) == 3 {
                    let value = read_u32(entry + 8);
                    call3(0x8019_9E90, (this + 204) as u32, value, 0);
                }
                let index = read_u32(this + 0x15C);
                if (index as i32) > 500 {
                    break;
                }
                write_u32(this + 0x15C, index.wrapping_add(1));
            }

            if (read_u32(this + 0x198) as i32) >= 2 {
                let player = call2(0x800E_0380, message_source, 0xFFFF_FFFF);
                if call3(0x800C_E350, player, 8, 1) & 0xFF != 0 {
                    let pad = read_u32(0x8042_9F50) as usize;
                    let pad_data = read_u32(pad + 4) as usize;
                    if read_u32(pad_data + 0x1C) & 0x10 != 0 {
                        finish = true;
                    }
                }
            }

            let mut count_frame = true;
            if finish {
                let state = read_u32(this + 0x198);
                write_u8(this + 0x19C, 1);
                if state == 0 {
                    write_u32(this + 0x164, 10);
                    count_frame = false;
                } else {
                    if state == 1 {
                        call2(0x8010_17D0, 0, 0);
                    } else if state == 2 {
                        call1(0x800B_B880, read_u32(0x8042_9F7C));
                    } else if state == 3 {
                        let player = call2(0x800E_0380, message_source, 0xFFFF_FFFF);
                        if call3(0x800C_E350, player, 8, 1) & 0xFF == 0 {
                            call1(0x800B_0DB0, 0);
                            call3(0x800E_1E60, 4, 0, 0);
                        } else {
                            call1(0x800B_0DB0, 0);
                            let handle = platform::guest_fn!(0x8010_2A40, fn() -> u32)();
                            call3(0x800E_1E60, 3, handle, 0);
                        }
                    }
                    let step = read_u32(this + 0x164);
                    write_u32(this + 0x164, step.wrapping_add(1));
                }
            }
            if count_frame && read_u8(this + 0x19C) == 0 {
                let frame = read_u32(this + 0x14C);
                write_u32(this + 0x14C, frame.wrapping_add(1));
            }
        }
        10 => {
            let player = call2(0x800E_0380, message_source, 0xFFFF_FFFF);
            call3(0x800C_E360, player, 0, 1);
            call1(0x800E_1690, message_source);
            call1(0x800E_04B0, message_source);
            call1(0x800E_0540, message_source);
            let step = read_u32(this + 0x164);
            write_u32(this + 0x164, step.wrapping_add(1));
        }
        11 => {
            if call1(0x800E_0430, message_source) == 0 {
                let game = read_u32(0x8042_9FB8) as usize;
                let value = read_u32(game + 0x78);
                if value != 0 {
                    let target = read_u32(0x8042_A2D8) as usize;
                    write_u8(target + 0xB8F, 1);
                    write_u32(target + 0xB50, value);
                    let step = read_u32(this + 0x164);
                    write_u32(this + 0x164, step.wrapping_add(1));
                } else {
                    write_u32(this + 0x164, 13);
                }
            }
        }
        12 => {
            if platform::guest_fn!(platform::rel(0x8060_0510usize), fn() -> u32)() == 0 {
                let step = read_u32(this + 0x164);
                write_u32(this + 0x164, step.wrapping_add(1));
            }
        }
        13 => {
            let player = call2(0x800E_0380, message_source, 0xFFFF_FFFF);
            call3(0x800C_E380, player, 0, 1);
            call1(0x800B_0DB0, 0);
            let handle = platform::guest_fn!(0x8010_2A40, fn() -> u32)();
            call3(0x800E_1E60, 3, handle, 0);
            let step = read_u32(this + 0x164);
            write_u32(this + 0x164, step.wrapping_add(1));
        }
        _ => {}
    }

    if read_u8(this + 0x19C) == 0 {
        let timer = read_u32(this + 0x194);
        if (timer as i32) >= 0 {
            let total = read_u32(this + 0x190);
            if (total as i32) <= 0 {
                write_f32(this + 0x1A0, read_f32(constants));
            } else {
                write_u32(stack + 0x1C, timer ^ 0x8000_0000);
                let magic = read_f64(constants + 0x10);
                write_u32(stack + 0x14, total ^ 0x8000_0000);
                let timer_bits = read_f64(stack + 0x18);
                let total_bits = read_f64(stack + 0x10);
                let timer_f = fsubs(timer_bits, magic);
                let one = read_f32(constants + 4);
                let total_f = fsubs(total_bits, magic);
                write_f32(this + 0x1A0, fsub(one, fdiv(timer_f, total_f)));
            }
            let end_x = read_f32(this + 0x180);
            let start_x = read_f32(this + 0x174);
            let paused = read_u8(this + 0x19C);
            let delta_x = fsub(end_x, start_x);
            let ratio = read_f32(this + 0x1A0);
            let divisor = read_f32(constants + 8);
            let to_y = read_f32(this + 0x178);
            let scaled_x = fmul(ratio, delta_x);
            let from_y = read_f32(this + 0x16C);
            let to_z = read_f32(this + 0x17C);
            let x = fadd(start_x, scaled_x);
            let from_z = read_f32(this + 0x170);
            let delta_y = fsub(to_y, from_y);
            let delta_z = fsub(to_z, from_z);
            write_f32(this + 0x18C, fdiv(x, divisor));
            let y = fadd(from_y, fmul(ratio, delta_y));
            let z = fadd(from_z, fmul(ratio, delta_z));
            write_f32(this + 0x184, y);
            write_f32(this + 0x188, z);
            if paused == 0 {
                let timer = read_u32(this + 0x194);
                if timer != 0 {
                    write_u32(this + 0x194, timer.wrapping_sub(1));
                }
            }
        }
        if (read_u32(this + 0x14C) as i32) > 20 && read_u32(this + 0x198) == 1 {
            let player = read_u32(0x8042_A464);
            let pads = read_u32(0x8042_9F50);
            let pad = read_u32(pads.wrapping_add(player << 2).wrapping_add(4) as usize) as usize;
            if read_u32(pad + 0x1C) & 0xF0F != 0 {
                call2(0x8010_17D0, 0, 0);
                write_u8(this + 0x19C, 1);
            }
        }
    }
    1
}

/// Releases the sequence's resources and the files for the current state.
///
/// # Original (untabled)
/// - Address: `0x807B5AB0` (`d_basesNP`), 292 bytes.
pub unsafe fn release_resources_807b5ab0(this: usize) -> u32 {
    let strings = platform::rel(0x8081_F6B8usize);
    let target = read_u32(0x8042_A2D8) as usize;
    write_u8(target + 0xB90, 0);
    call0(0x8009_3520);
    call1(0x8009_34D0, 13);
    call1(0x8009_3170, 13);
    call1(0x8009_31B0, 13);
    let manager = read_u32(0x8042_A038);
    call2(platform::rel(0x807B_5C50usize), this as u32, 0);
    call2(0x800D_F130, manager.wrapping_add(4), (strings + 1080) as u32);
    call2(0x800D_F130, manager.wrapping_add(4), (strings + 1068) as u32);
    let state = read_u32(this + 0x198);
    let (list, count) = if (state as i32) <= 1 {
        (strings + 284, 25)
    } else if state == 2 {
        (strings + 416, 7)
    } else {
        (strings + 480, 12)
    };
    for i in 0..count {
        let name = read_u32(list + i * 4);
        call2(0x800D_F130, manager.wrapping_add(4), name);
    }
    1
}

/// The first empty slot of the table at `+0x64` (count at `+0x54`), or 0.
unsafe fn empty_slot(this: usize, count: u32) -> usize {
    for i in 0..count as usize {
        if read_u32(this + i * 4 + 0x64) == 0 {
            return this + i * 4 + 0x64;
        }
    }
    0
}

/// The slot of the table at `+0x64` whose entry has key `key` at `+0x9C`, or 0.
unsafe fn slot_with_key(this: usize, count: u32, key: u32) -> usize {
    for i in 0..count as usize {
        let entry = read_u32(this + i * 4 + 0x64) as usize;
        if entry != 0 && key == read_u32(entry + 0x9C) {
            return this + i * 4 + 0x64;
        }
    }
    0
}

/// Sets the position of the sound handle held in `slot` when the cue is of kind 1.
unsafe fn apply_cue_pan(stack: usize, slot: usize, cue: u32, value: u32) {
    let archive = read_u32(0x8042_A488) as usize;
    let archive_data = read_u32(archive + 0x100);
    if call2(0x8027_5770, archive_data, cue) == 1 {
        call2(0x8027_2C40, stack as u32, slot as u32);
        let sound = read_u32(stack);
        if sound != 0 {
            call3(0x8027_2A10, sound, 0, value);
        }
        call1(0x8027_2D40, stack as u32);
    }
}

/// Starts a sound in the first free slot; returns the slot, or 0.
///
/// # Original (untabled)
/// - Address: `0x807B5E30` (`d_basesNP`), 220 bytes.
pub unsafe fn start_sound_807b5e30(this: usize, arg4: u32, arg5: u32) -> u32 {
    let slot = empty_slot(this, read_u32(this + 0x54));
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, arg4, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, arg4, arg5);
    slot as u32
}

/// [`start_sound_807b5e30`] that also applies a value to cues of kind 1.
///
/// # Original (untabled)
/// - Address: `0x807B5F10` (`d_basesNP`), 284 bytes.
pub unsafe fn start_sound_with_pan_807b5f10(this: usize, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let slot = empty_slot(this, read_u32(this + 0x54));
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B160, this as u32, slot as u32, arg4, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, arg4, arg6);
    apply_cue_pan(stack, slot, arg4, arg5);
    slot as u32
}

/// Holds a sound: reuses the slot already playing `arg4`, else takes a free one.
///
/// # Original (untabled)
/// - Address: `0x807B6030` (`d_basesNP`), 316 bytes.
pub unsafe fn hold_sound_807b6030(this: usize, arg4: u32, arg5: u32) -> u32 {
    let count = read_u32(this + 0x54);
    let mut slot = slot_with_key(this, count, arg4);
    if slot == 0 {
        slot = empty_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, arg4, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    call4(0x8019_7400, this as u32, slot as u32, arg4, arg5);
    slot as u32
}

/// [`hold_sound_807b6030`] that also applies a value to cues of kind 1.
///
/// # Original (untabled)
/// - Address: `0x807B6170` (`d_basesNP`), 380 bytes.
pub unsafe fn hold_sound_with_pan_807b6170(this: usize, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let count = read_u32(this + 0x54);
    let mut slot = slot_with_key(this, count, arg4);
    if slot == 0 {
        slot = empty_slot(this, count);
    }
    if slot == 0 {
        return 0;
    }
    call4(0x8027_B1C0, this as u32, slot as u32, arg4, 0);
    if read_u32(slot) == 0 {
        return 0;
    }
    apply_cue_pan(stack, slot, arg4, arg5);
    call4(0x8019_7400, this as u32, slot as u32, arg4, arg6);
    slot as u32
}

/// Whether every sound group this stage needs has finished loading.
///
/// # Original (untabled)
/// - Address: `0x807B6BE0` (`d_basesNP`), 384 bytes.
pub unsafe fn sound_groups_loaded_807b6be0(this: usize) -> u32 {
    unsafe fn all_loaded(ids: &[u32]) -> bool {
        ids.iter().all(|&id| call1(0x8008_F620, id) == 1)
    }
    if call1(0x800E_3660, this as u32) == 0 {
        return 0;
    }
    if read_u32(0x8042_A220) != 0 && !all_loaded(&[727, 728, 734]) {
        return 0;
    }
    if read_u8(0x8031_5B90 + 0xD) == 0x28 && !all_loaded(&[729, 730, 731, 732, 734]) {
        return 0;
    }
    if read_u32(0x8042_A204) == 4 && !all_loaded(&[733]) {
        return 0;
    }
    if read_u8(0x8042_A21F) != 0 && !all_loaded(&[743, 744]) {
        return 0;
    }
    1
}

/// Opens the named object archives of the current course's records, then the common ones.
///
/// # Original (untabled)
/// - Address: `0x807B6DC0` (`d_basesNP`), 484 bytes.
pub unsafe fn open_course_archives_807b6dc0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let area = u32::from(read_u8(this + 0x120E));
    let courses = read_u32(0x8042_9E98);
    let manager = read_u32(0x8042_A038);
    let strings = platform::rel(0x8081_FE20usize);
    let mut course = courses.wrapping_add(area.wrapping_mul(944)) as usize;
    if read_u32(course + 0x2C) == 0 {
        course = 0;
    }
    if course != 0 {
        // Two record lists of 24-byte entries, each naming up to three archives.
        for (list_at, count_at, format) in [(0x18, 0x88, strings + 80), (0x1C, 0x8C, strings + 92)] {
            let mut record = read_u32(course + list_at) as usize;
            let mut index = 0u32;
            while index < read_u32(course + count_at) {
                for field in [0xA, 0xC, 0xE] {
                    let number = u32::from(read_u16(record + field));
                    if number != 0 {
                        call3(0x802E_17DC, stack as u32, format as u32, number);
                        call1(platform::rel(0x807B_6D60usize), stack as u32);
                    }
                }
                record += 24;
                index = index.wrapping_add(1);
            }
        }
    }
    if read_u8(0x8031_5B90 + 0xC) == 0 && read_u8(0x8031_5B90 + 0xD) == 0 && read_u8(0x8031_5B90 + 6) == 0 {
        call1(platform::rel(0x807B_6D60usize), (strings + 104) as u32);
        call1(platform::rel(0x807B_6D60usize), (strings + 116) as u32);
    }
    let count = read_u32(0x8042_A214);
    call5(0x800D_F7D0, manager, (strings + 128) as u32, 0x8037_40E8, count, 0);
    1
}

/// Turns on the replay players once the flag at `0x8042A21C` is set and they are ready.
///
/// # Original (untabled)
/// - Address: `0x807B6FF0` (`d_basesNP`), 144 bytes.
pub unsafe fn start_replays_807b6ff0() -> u32 {
    if read_u8(0x8042_A21C) == 0 {
        return 1;
    }
    if platform::guest_fn!(0x8010_21B0, fn() -> u32)() != 0 {
        for i in 0..4usize {
            let replay = read_u32(0x8037_41D0 + i * 4);
            if replay != 0 {
                call2(0x800D_DF80, replay, 1);
            }
        }
    }
    1
}

/// Waits for the sound groups to unload, then tears down the stage's resources.
///
/// # Original (untabled)
/// - Address: `0x807B80C0` (`d_basesNP`), 676 bytes.
pub unsafe fn unload_stage_807b80c0(this: usize) -> u32 {
    if platform::guest_fn!(0x800E_3710, fn() -> u32)() == 0 {
        return 0;
    }
    call0(0x800E_37C0);
    let groups: [(usize, &[u32]); 7] = [
        (0x11E8, &[727]),
        (0x11EC, &[728]),
        (0x11F0, &[732, 731, 730, 729]),
        (0x11F8, &[733]),
        (0x11F4, &[734]),
        (0x11FC, &[743]),
        (0x1200, &[744]),
    ];
    for (flag, ids) in groups {
        if read_u32(this + flag) != 0 {
            for &id in ids {
                if call1(0x8008_F610, id) == 0 {
                    return 0;
                }
            }
            write_u32(this + flag, 0);
        }
    }
    if read_u32(0x8042_A1F0) != 0 {
        write_u32(0x8042_A1F0, 0);
    }
    if read_u8(0x8042_A21D) != 0 && call1(platform::rel(0x807B_77E0usize), this as u32) == 0 {
        return 0;
    }
    for i in 0..4usize {
        let heaps = read_u32(0x8042_A028);
        let player = read_u32(heaps.wrapping_add((i * 4) as u32).wrapping_add(4) as usize) as usize;
        let kind = read_u32(player + 4);
        let name = read_u32(0x8037_7C88u32.wrapping_add(kind << 2) as usize);
        call1(0x802B_C9C0, name);
    }
    call1(0x8016_48B0, 0);
    call0(0x8009_3520);
    write_u8(0x8042_A21C, 0);
    write_u32(this + 0x11E4, 0);
    let manager = read_u32(0x8042_A038);
    let mut index = 0usize;
    while (index as i32) < read_u32(0x8042_A214) as i32 {
        let name = read_u32(0x8037_40E8 + index * 4);
        call2(0x800D_F130, manager.wrapping_add(4), name);
        index += 1;
    }
    call0(0x8010_1EA0);
    1
}

/// Requests every archive the stage needs from the resource manager.
///
/// # Original (untabled)
/// - Address: `0x807B9520` (`d_basesNP`), 484 bytes.
pub unsafe fn request_stage_archives_807b9520() -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let strings = platform::rel(0x8082_0618usize);
    let settings = read_u32(0x8042_A234) as usize;
    let manager = read_u32(0x8042_A038);
    let flags = read_u32(settings + 4);
    call2(0x8010_2670, flags & 0xF, 0x8042_A240);
    let object_dir = (strings + 1152) as u32;
    let layout_dir = (strings + 1164) as u32;
    call4(0x800D_F840, manager, object_dir, 0x8042_A240, 0);
    for i in 0..16usize {
        let name = read_u32(strings + 408 + i * 4);
        call4(0x800D_F840, manager, object_dir, name, 0);
    }
    for i in 0..7usize {
        let name = read_u32(strings + 208 + i * 4);
        call4(0x800D_F840, manager, layout_dir, name, 0);
    }
    write_u32(stack, 0);
    let mut entry = call1(platform::rel(0x807B_9390usize), stack as u32) as usize;
    let mut index = 0u32;
    while (index as i32) < read_u32(stack) as i32 {
        let name = read_u32(entry);
        if name == 0 {
            break;
        }
        call4(0x800D_F840, manager, object_dir, name, 0);
        entry += 4;
        index = index.wrapping_add(1);
    }
    let mut entry = call1(platform::rel(0x807B_92C0usize), stack as u32) as usize;
    let mut index = 0u32;
    while (index as i32) < read_u32(stack) as i32 {
        let name = read_u32(entry);
        if name == 0 {
            break;
        }
        call4(0x800D_F840, manager, layout_dir, name, 0);
        entry += 4;
        index = index.wrapping_add(1);
    }
    for i in 0..9u32 {
        call4(0x802E_16E8, (stack + 4) as u32, 6, (strings + 1172) as u32, i + 1);
        call4(0x800D_F840, manager, object_dir, (stack + 4) as u32, 0);
    }
    call4(0x800D_F840, manager, object_dir, (strings + 1180) as u32, 0);
    for i in 0..6usize {
        let name = read_u32(strings + 1056 + i * 4);
        call4(0x800D_F840, manager, object_dir, name, 0);
    }
    1
}

/// Spawns profile `profile` as a child of `parent`.
unsafe fn create_child(profile: u32, parent: usize, param: u32) -> u32 {
    call4(0x8016_2B00, profile, parent as u32, param, 0)
}

/// Creates the stage's manager actors and links them.
///
/// # Original (untabled)
/// - Address: `0x807B9790` (`d_basesNP`), 648 bytes.
pub unsafe fn create_stage_actors_807b9790(this: usize) -> u32 {
    let first = create_child(719, this, 0);
    write_u32(this + 0x7C, first);
    let root = create_child(705, this, 0) as usize;
    let child = create_child(689, this, 0);
    write_u32(root + 0xC0, child);
    let child = create_child(690, this, 0);
    write_u32(root + 0xC4, child);
    let linked = read_u32(root + 0xC0) as usize;
    write_u32(linked + 0x26C, child);
    let group = create_child(692, this, 0) as usize;
    write_u32(root + 0xBC, group as u32);
    for i in 0..2usize {
        let child = create_child(691, this, 0);
        write_u32(group + 0x74 + i * 4, child);
    }
    for i in 0..24usize {
        let child = create_child(740, this, 0);
        write_u32(group + 0x7C + i * 4, child);
    }
    let child = create_child(732, this, 0);
    write_u32(group + 0xDC, child);
    let child = create_child(693, this, 0);
    write_u32(root + 0xAC, child);
    let players = create_child(694, this, 0);
    write_u32(root + 0xB0, players);
    let players = players as usize;
    for i in 0..4u32 {
        let at = players + (i * 4) as usize;
        for (profile, offset) in [(735, 0x74), (736, 0x84), (737, 0x94), (738, 0xA4)] {
            let child = create_child(profile, this, i);
            write_u32(at + offset, child);
        }
    }
    let child = create_child(695, this, 0);
    write_u32(root + 0xB4, child);
    let child = create_child(696, this, 0);
    write_u32(root + 0xB8, child);
    let linked = read_u32(root + 0xB4) as usize;
    write_u32(linked + 0x310, child);
    for (profile, offset) in [(697, 0x528), (726, 0x52C), (704, 0x530), (734, 0x534), (746, 0x538)] {
        let child = create_child(profile, this, 0);
        write_u32(root + offset, child);
    }
    1
}

/// Creates the stage's models and links them into the manager actors.
///
/// # Original (untabled)
/// - Address: `0x807B9B40` (`d_basesNP`), 364 bytes.
pub unsafe fn create_stage_parts_807b9b40(this: usize) -> u32 {
    for profile in [623, 621, 660, 622] {
        call5(0x800F_2A00, profile, this as u32, 0, 0, 0);
    }
    let object = read_u32(0x8042_A18C);
    call1(platform::rel(0x8077_40D0usize), object);
    call1(platform::rel(0x8077_27D0usize), object);
    call0(platform::rel(0x8077_0B20usize));
    let root = read_u32(platform::rel(0x8083_4470usize)) as usize;
    let part_b4 = read_u32(root + 0xB4) as usize;
    let part_b0 = read_u32(root + 0xB0) as usize;
    for i in 0..4usize {
        let child = call5(0x8006_CBA0, 698, this as u32, i as u32, 0, 0);
        write_u32(root + 0x518 + i * 4, child);
        write_u32(part_b0 + 0x64C + i * 4, child);
        write_u32(part_b4 + 0x2E4 + i * 4, child);
    }
    for i in 0..7usize {
        let child = call5(0x8006_CBA0, 667, this as u32, i as u32, 0, 0);
        write_u32(part_b4 + 0x2F4 + i * 4, child);
    }
    let part_c0 = read_u32(root + 0xC0) as usize;
    for i in 0..9usize {
        let child = call5(0x8006_CBA0, 666, this as u32, i as u32, 0, 0);
        write_u32(part_c0 + 0x248 + i * 4, child);
    }
    1
}

/// Sets up all 9 x 42 entries.
///
/// # Original (untabled)
/// - Address: `0x807B9D20` (`d_basesNP`), 116 bytes.
pub unsafe fn init_entries_807b9d20(this: usize) -> u32 {
    call1(platform::rel(0x807B_A860usize), this as u32);
    for row in 0..9u32 {
        for column in 0..42u32 {
            call4(platform::rel(0x807B_AA30usize), this as u32, row, column, 1);
        }
    }
    1
}

/// Releases the stage's archives and deletes its objects.
///
/// # Original (untabled)
/// - Address: `0x807BA1F0` (`d_basesNP`), 584 bytes.
pub unsafe fn release_stage_807ba1f0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let manager = read_u32(0x8042_A038);
    let strings = platform::rel(0x8082_0618usize);
    let files = manager.wrapping_add(4);
    if platform::guest_fn!(0x800F_E110, fn() -> u32)() == 0 {
        return 0;
    }
    call0(0x8009_3520);
    call1(0x8009_34D0, 1);
    call1(0x8009_3170, 1);
    call1(0x8009_31B0, 1);
    call0(0x800F_E1C0);
    call2(platform::rel(0x807B_A740usize), this as u32, 0);
    call2(platform::rel(0x807B_A740usize), this as u32, 1);
    call2(0x800D_F130, files, 0x8042_A240);
    for i in 0..16usize {
        let name = read_u32(strings + 408 + i * 4);
        call2(0x800D_F130, files, name);
    }
    for i in 0..7usize {
        let name = read_u32(strings + 208 + i * 4);
        call2(0x800D_F130, files, name);
    }
    write_u32(stack, 0);
    let mut entry = call1(platform::rel(0x807B_9390usize), stack as u32) as usize;
    let mut index = 0u32;
    while (index as i32) < read_u32(stack) as i32 {
        let name = read_u32(entry);
        if name == 0 {
            break;
        }
        call2(0x800D_F130, files, name);
        entry += 4;
        index = index.wrapping_add(1);
    }
    let mut entry = call1(platform::rel(0x807B_92C0usize), stack as u32) as usize;
    let mut index = 0u32;
    while (index as i32) < read_u32(stack) as i32 {
        let name = read_u32(entry);
        if name == 0 {
            break;
        }
        call2(0x800D_F130, files, name);
        entry += 4;
        index = index.wrapping_add(1);
    }
    for group in 0..9usize {
        let base = this + group * 12;
        let mut index = 0u32;
        while (index as i32) < read_u32(0x8037_48A8 + group * 4) as i32 {
            let at = base + index as usize * 4 + 0x80;
            let object = read_u32(at);
            if object != 0 {
                let method = method_at(object as usize, 8);
                call2(method, object, 1);
                write_u32(at, 0);
            }
            index = index.wrapping_add(1);
        }
    }
    for i in 0..9u32 {
        call4(0x802E_16E8, (stack + 4) as u32, 6, (strings + 1172) as u32, i + 1);
        call2(0x800D_F130, files, (stack + 4) as u32);
    }
    call2(0x800D_F130, files, (strings + 1180) as u32);
    for i in 0..6usize {
        let name = read_u32(strings + 1056 + i * 4);
        call2(0x800D_F130, files, name);
    }
    call0(0x8010_3090);
    call0(0x8010_3F10);
    call0(0x8009_3520);
    1
}

/// Resets the panes of the first `+0x294 + 1` entries and returns the object at `+0x26C`.
///
/// # Original (untabled)
/// - Address: `0x807BC740` (`d_basesNP`), 116 bytes.
pub unsafe fn update_entry_panes_807bc740(this: usize) -> u32 {
    let mut index = 0u32;
    while (index as i32) < read_u32(this + 0x294).wrapping_add(1) as i32 {
        let entry_at = this + index as usize * 4 + 0x248;
        let entry = read_u32(entry_at) as usize;
        write_u32(entry + 0x26C, 0);
        if read_u8(this + index as usize + 0x2A8) != 0 {
            let entry = read_u32(entry_at) as usize;
            write_u32(entry + 0x284, 3);
        } else {
            let entry = read_u32(entry_at) as usize;
            write_u32(entry + 0x284, 2);
        }
        index = index.wrapping_add(1);
    }
    let flag = read_u8(this + 0x2B0);
    let object = read_u32(this + 0x26C);
    write_u8(object as usize + 0x22A, 1);
    write_u8(object as usize + 0x22B, flag);
    object
}

/// Clears the selection of the active entries and the flag of all nine.
///
/// # Original (untabled)
/// - Address: `0x807BCB80` (`d_basesNP`), 128 bytes.
pub unsafe fn clear_entry_flags_807bcb80(this: usize) {
    let mut index = 0u32;
    while (index as i32) < read_u32(this + 0x294).wrapping_add(1) as i32 {
        let entry = read_u32(this + index as usize * 4 + 0x248) as usize;
        write_u32(entry + 0x26C, 0);
        index = index.wrapping_add(1);
    }
    for i in 0..9usize {
        let entry = read_u32(this + 0x248 + i * 4) as usize;
        write_u8(entry + 0x277, 0);
    }
}

/// Handles message `arg4`.
///
/// # Original (untabled)
/// - Address: `0x807BF3B0` (`d_basesNP`), 424 bytes.
pub unsafe fn handle_message_807bf3b0(this: usize, arg4: u32, arg5: u32) {
    if arg4 == 0xFFFF_FFFF {
        return;
    }
    if arg5 != 0 {
        match arg4 {
            56 => {
                call1(platform::rel(0x807B_FFA0usize), this as u32);
            }
            102 => {
                call1(platform::rel(0x807C_1200usize), this as u32);
                let handle = call6(0x8010_5440, read_u32(0x8042_A27C), 58, 0, 0, 1, 1);
                write_u32(this + 0x740, handle);
                vcall(this, 0x68);
            }
            103 => {
                call1(platform::rel(0x807C_1330usize), this as u32);
            }
            _ => {}
        }
    }
    match arg4 {
        81 => {
            if read_u32(this + 0x5F4) == 0 {
                vcall(this, 0x68);
            }
        }
        56 => {
            if call1(platform::rel(0x807C_0400usize), this as u32) != 0 {
                write_u8(this + 0x139, 1);
            }
        }
        103 => {
            if call1(platform::rel(0x807C_1380usize), this as u32) != 0 {
                let handle = read_u32(this + 0x740);
                call2(0x8010_55D0, read_u32(0x8042_A27C), handle);
                vcall(this, 0x68);
            }
        }
        126 => {
            let arrived = read_f32(this + 0x4EC) == read_f32(this + 0x4E0)
                && read_f32(this + 0x4F0) == read_f32(this + 0x4E4)
                && read_f32(this + 0x4F4) == read_f32(this + 0x4E8);
            if arrived {
                vcall(this, 0x68);
            }
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Calls the state change at `+0x70` for the first of four table entries that is 0, else a default one.
///
/// # Original (untabled)
/// - Address: `0x807C20F0` (`d_basesNP`), 124 bytes.
pub unsafe fn select_state_807c20f0(this: usize) -> u32 {
    for i in 0..4usize {
        let first = read_u32(0x8035_4E60 + i * 4);
        let second = read_u32(0x8035_4E60u32.wrapping_add(first << 2) as usize);
        if read_u32(0x8035_4E90u32.wrapping_add(second << 2) as usize) == 0 {
            let method = method_at(this + 0x70, 0x18);
            return call2(method, (this + 0x70) as u32, platform::rel(0x8083_4500u32));
        }
    }
    write_u8(this + 0x541, 0);
    let method = method_at(this + 0x70, 0x18);
    call2(method, (this + 0x70) as u32, platform::rel(0x8083_4540u32))
}

/// Builds the table of five vectors at `0x80834D30`, once.
///
/// # Original (untabled)
/// - Address: `0x807C5CC0` (`d_basesNP`), 220 bytes.
pub unsafe fn init_vector_table_807c5cc0() {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let done = platform::rel(0x8083_4D80usize);
    let constants = platform::rel(0x807D_0BB8usize);
    if read_u8(done) != 0 {
        return;
    }
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let table = platform::rel(0x8083_4D30usize);
    let c = read_f32(constants + 0xC);
    let b = read_f32(constants + 8);
    let d = read_f32(constants + 0x10);
    let e = read_f32(constants + 0x14);
    let f = read_f32(constants + 0x18);
    let g = read_f32(constants + 0x1C);
    // Each vector is built on the stack, then copied into the table.
    let vectors = [
        (0x3C, 0x04, [b, b, b]),
        (0x30, 0x10, [c, c, d]),
        (0x24, 0x20, [e, f, c]),
        (0x18, 0x2C, [d, f, c]),
        (0x0C, 0x38, [e, g, c]),
        (0x00, 0x44, [d, g, c]),
    ];
    for (local, entry, vector) in vectors {
        for (i, value) in vector.into_iter().enumerate() {
            write_f32(stack + local + i * 4, value);
        }
        for (i, value) in vector.into_iter().enumerate() {
            write_f32(table + entry + i * 4, value);
        }
    }
    write_u8(done, 1);
}

/// Sets up the boss: its spawn area, collision, animation links and parameters.
///
/// # Original (untabled)
/// - Address: `0x80C006B0` (`d_en_bossNP`), 548 bytes.
pub unsafe fn create_boss_80c006b0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let constants = platform::rel(0x80C5_7198usize);
    let data = platform::rel(0x80C5_9388usize);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let half_width = read_f32(constants + 0x58);
    let height = read_f32(constants + 0x5C);
    let right = fadd(half_width, x);
    let z = read_f32(this + 0xB4);
    let bottom = fsub(y, height);
    let zero = read_f32(constants + 0x60);
    write_f32(this + 0xE88, x);
    write_f32(this + 0xE8C, y);
    write_f32(this + 0xE90, z);
    write_f32(this + 0xE94, right);
    write_f32(this + 0xE98, bottom);
    write_f32(this + 0xE9C, zero);
    call1(platform::rel(0x80C1_8640usize), this as u32);
    call5(
        0x8006_D090,
        (this + 492) as u32,
        this as u32,
        (constants + 12) as u32,
        constants as u32,
        (constants + 24) as u32,
    );
    call1(platform::rel(0x80C0_0980usize), this as u32);
    call1(platform::rel(0x80C0_0900usize), this as u32);
    let source = read_u32(this + 0xE80) as usize;
    let target = read_u32(this + 0xE84) as usize;
    write_f32(target + 0x62C, read_f32(source + 0x6E4));
    write_f32(target + 0x630, read_f32(source + 0x6E8));
    write_f32(target + 0x634, read_f32(source + 0x6EC));
    let source = read_u32(this + 0xE80);
    let target = read_u32(this + 0xE84);
    call2(platform::rel(0x8070_A730usize), source, target);
    let callback = call1(0x802B_9210, 20);
    if callback != 0 {
        let member = data + 312;
        let first = read_u32(data + 0x138);
        let second = read_u32(member + 4);
        let vtable = platform::rel(0x80C5_9560u32);
        let third = read_u32(member + 8);
        let owner = read_u32(this + 0xE80);
        let object = callback as usize;
        write_u32(stack, first);
        write_u32(object, vtable);
        write_u32(object + 4, owner);
        write_u32(object + 8, first);
        write_u32(object + 0xC, second);
        write_u32(stack + 4, second);
        write_u32(stack + 8, third);
        write_u32(object + 0x10, third);
    }
    let target = read_u32(this + 0xE84) as usize;
    write_u32(this + 0xF74, callback);
    write_u32(target + 0xB10, callback);
    call1(platform::rel(0x80C0_0D50usize), this as u32);

    let params = constants + 36;
    let f8 = read_f32(constants + 0x60);
    let angle = read_f32(params + 0xC);
    let id_750 = (data + 32) as u32;
    let f1 = read_f32(constants + 0x7C);
    let id_758 = (data + 120) as u32;
    let angle = fctiwz(angle);
    let id_760 = (data + 280) as u32;
    let f7 = read_f32(constants + 0x64);
    write_u32(stack + 0x10, 0xFFF8_0000);
    write_u32(stack + 0x14, angle);
    let f6 = read_f32(constants + 0x68);
    let angle = read_u32(stack + 0x14);
    let f5 = read_f32(constants + 0x6C);
    let f4 = read_f32(constants + 0x70);
    let f3 = read_f32(constants + 0x74);
    let f2 = read_f32(constants + 0x78);
    let f0 = read_f32(constants + 0x80);
    write_f32(this + 0xEA0, f8);
    write_f32(this + 0xEA4, f8);
    write_f32(this + 0xEA8, f8);
    write_u32(this + 0x750, id_750);
    write_u32(this + 0x758, id_758);
    write_u32(this + 0x760, id_760);
    write_u16(this + 0xEAC, angle as u16);
    write_u16(this + 0xEAE, 0);
    write_u32(this + 0x518, 6);
    write_f32(this + 0xEE0, f8);
    write_f32(this + 0xEF8, f7);
    write_f32(this + 0xF10, f6);
    write_f32(this + 0xF28, f5);
    write_f32(this + 0xF40, f4);
    write_f32(this + 0xF58, f3);
    write_f32(this + 0xED8, f8);
    write_f32(this + 0xEF0, f2);
    write_f32(this + 0xF08, f1);
    write_f32(this + 0xF20, f1);
    write_f32(this + 0xF38, f0);
    write_f32(this + 0xF50, f8);
    for i in 0..6usize {
        call2(0x802B_E800, (this + 3772) as u32, (this + 3788 + i * 24) as u32);
        let count = read_u32(this + 0xEC8);
        write_u32(this + 0xEC8, count.wrapping_add(1));
    }
    let a = read_f32(constants + 0x60);
    let b = read_f32(constants + 0x74);
    platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32))((this + 3932) as u32, a, b);
    let flags = read_u32(this + 0x120);
    write_u32(this + 0x120, flags & !0x8);
    1
}

/// Converts the virtual `+0x4A4` count of frames into ticks of the speed at `+0xACC`.
unsafe fn ticks_for(this: usize, stack: usize, constant: usize) -> u32 {
    let frames = vcall(this, 0x4A4) as i16 as i32 as u32;
    write_u32(stack + 4, frames ^ 0x8000_0000);
    let speed = read_f32(this + 0xACC);
    write_u32(stack, 0x4330_0000);
    let magic = read_f64(platform::rel(constant));
    let frames = fsubs(read_f64(stack), magic);
    let ticks = fctiwz(fdiv(frames, speed));
    write_u32(stack + 8, 0xFFF8_0000);
    write_u32(stack + 12, ticks);
    read_u32(stack + 12)
}

/// One frame of the boss's two-state attack.
///
/// # Original (untabled)
/// - Address: `0x80C01BD0` (`d_en_bossNP`), 516 bytes.
pub unsafe fn run_attack_80c01bd0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    let model = read_u32(this + 0x758) as usize;
    if read_u32(model + 0x10) != 0 {
        call2(0x8016_6280, (this + 1660) as u32, 1);
    }
    let count = call1(0x800A_A2A0, this as u32);
    write_u32(this + 0x764, count);
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let owner = read_u32(this + 0xE80) as usize;
    if read_u8(owner + 0x6F8) != 0 {
        call1(platform::rel(0x80C0_0EA0usize), this as u32);
    }
    if read_u8(this + 0xF6C) != 0 {
        let side = call2(0x8009_6240, this as u32, (this + 172) as u32);
        write_u8(this + 0x348, side as u8);
    }
    vcall(this, 0x480);
    call1(0x800A_A400, this as u32);
    vcall(this, 0x578);
    let state = read_u32(this + 0x360);
    if state == 1 {
        if call1(0x800A_B650, this as u32) != 0 {
            let target = vcall(this, 0x4CC);
            write_u32(this + 0x770, target);
            let object = read_u32(this + 0x5F8);
            let method = method_at(object as usize, 0x14);
            if call1(method, object) != 0 && read_u32(this + 0x798) == 1 {
                let frames = vcall(this, 0x4A8);
                write_u32(this + 0x768, frames as i16 as i32 as u32);
            } else {
                let ticks = ticks_for(this, stack, 0x80C5_7248);
                write_u32(this + 0x768, ticks);
            }
            write_u32(this + 0x360, 2);
        }
    } else if state == 2 {
        let target = read_u32(this + 0x770);
        let actor = if target == 0 { 0 } else { call1(0x8016_2D00, target) };
        call2(0x800A_A6A0, this as u32, actor);
        let remaining = read_u32(this + 0x768).wrapping_sub(1);
        write_u32(this + 0x768, remaining);
        if (remaining as i32) <= 0 {
            change_state(this, platform::rel(0x80C6_CB14u32));
        }
    }
}

/// One frame of the boss's jump: sets up the speeds, then moves until the height is reached.
///
/// # Original (untabled)
/// - Address: `0x80C02190` (`d_en_bossNP`), 432 bytes.
pub unsafe fn run_jump_80c02190(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    let limit = vcall_f32(this, 0x4B8);
    let state = read_u32(this + 0x360);
    if state == 1 {
        let frames = vcall(this, 0x4C8);
        if read_u16(this + 0x500) == 0 {
            let from_x = read_f32(this + 0xAA4);
            let frames = frames ^ 0x8000_0000;
            let from_y = read_f32(this + 0xAA8);
            let delta_x = fsub(limit, from_x);
            write_u32(stack + 4, frames);
            let from_z = read_f32(this + 0xAAC);
            write_u32(stack, 0x4330_0000);
            let delta_y = fsub(limit, from_y);
            write_u32(stack + 12, frames);
            let delta_z = fsub(limit, from_z);
            let magic = read_f64(platform::rel(0x80C5_7248usize));
            write_u32(stack + 8, 0x4330_0000);
            let first = read_f64(stack);
            let second = read_f64(stack + 8);
            let first = fsubs(first, magic);
            write_u32(stack + 20, frames);
            let second = fsubs(second, magic);
            write_u32(stack + 16, 0x4330_0000);
            let speed_x = fdiv(delta_x, first);
            let third = read_f64(stack + 16);
            write_u32(this + 0x360, 2);
            write_f32(this + 0xAB0, speed_x);
            let third = fsubs(third, magic);
            write_f32(this + 0xAB4, fdiv(delta_y, second));
            write_f32(this + 0xAB8, fdiv(delta_z, third));
        }
    } else if state == 2 {
        let y = read_f32(this + 0xE0);
        let speed_y = read_f32(this + 0xAB4);
        let x = read_f32(this + 0xDC);
        let y = fadd(y, speed_y);
        let speed_x = read_f32(this + 0xAB0);
        let z = read_f32(this + 0xE4);
        let speed_z = read_f32(this + 0xAB8);
        let x = fadd(x, speed_x);
        let z = fadd(z, speed_z);
        write_f32(this + 0xDC, x);
        write_f32(this + 0xE0, y);
        write_f32(this + 0xE4, z);
        if y >= limit {
            write_f32(this + 0xDC, limit);
            let next = platform::rel(0x80C6_CA18u32);
            write_f32(this + 0xE0, limit);
            write_f32(this + 0xE4, limit);
            change_state(this, next);
            call1(method_at(this + 0x394, 0x1C), (this + 916) as u32);
        }
    }
    call1(platform::rel(0x80C0_0D50usize), this as u32);
    let owner = read_u32(this + 0xE80) as usize;
    if read_u8(owner + 0x6F8) != 0 {
        call1(platform::rel(0x80C0_0EA0usize), this as u32);
    }
}

/// One frame of the boss's death: fall, burst, then removal.
///
/// # Original (untabled)
/// - Address: `0x80C02620` (`d_en_bossNP`), 332 bytes.
pub unsafe fn run_death_80c02620(this: usize) {
    let constants = platform::rel(0x80C5_7198usize);
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    vcall(this, 0x54C);
    match read_u32(this + 0x360) {
        1 => {
            if read_f32(this + 0xEC) <= read_f32(constants + 0x60) {
                let game = read_u32(0x8042_9D40) as usize;
                let object = read_u32(game + 0x18) as usize;
                if object != 0 {
                    write_u32(object + 0x3D4, 1);
                    write_u32(object + 0x45C, 1);
                    let state = read_u32(this + 0x360);
                    write_u32(this + 0x360, state.wrapping_add(1));
                }
            }
        }
        2 => {
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                let value = read_f32(constants + 0x94);
                let method = method_at(this + 0x60, 0x550);
                platform::guest_fn!(method, fn(u32, f32))(this as u32, value);
                call3(method_at(this + 0x544, 0x24), (this + 1348) as u32, 1385, 0);
                let state = read_u32(this + 0x360);
                let speed = read_f32(constants + 0x80);
                let gravity = read_f32(constants + 0xC8);
                write_f32(this + 0xEC, speed);
                write_f32(this + 0x114, gravity);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => {
            write_u32(this + 0x274, 0);
            call2(0x8006_4F50, this as u32, 0);
        }
        _ => {}
    }
}

/// Rounds the count at `+4` up to the next multiple of 6, once `arg4` is at least 6.
///
/// # Original (untabled)
/// - Address: `0x80C036C0` (`d_en_bossNP`), 60 bytes.
pub unsafe fn round_up_to_cycle_80c036c0(this: usize, arg4: i32) {
    let count = read_u32(this + 4) as i32;
    if count % 6 == 0 || arg4 < 6 {
        return;
    }
    write_u32(this + 4, (count / 6).wrapping_add(1).wrapping_mul(6) as u32);
}

/// Whether the count at `+4` is a multiple of 6.
///
/// # Original (untabled)
/// - Address: `0x80C03700` (`d_en_bossNP`), 44 bytes.
pub unsafe fn is_cycle_start_80c03700(this: usize) -> u32 {
    u32::from(read_u32(this + 4) as i32 % 6 == 0)
}

/// The cycle of the count at `+4`.
unsafe fn cycle(this: usize) -> i32 {
    (read_u32(this + 4).wrapping_sub(1) as i32) / 6
}

/// Whether the count at `+4` is in the first cycle.
///
/// # Original (untabled)
/// - Address: `0x80C03730` (`d_en_bossNP`), 44 bytes.
pub unsafe fn is_first_cycle_80c03730(this: usize) -> u32 {
    u32::from(cycle(this) <= 0)
}

/// Whether the count at `+4` is in the second cycle.
///
/// # Original (untabled)
/// - Address: `0x80C03760` (`d_en_bossNP`), 48 bytes.
pub unsafe fn is_second_cycle_80c03760(this: usize) -> u32 {
    u32::from(cycle(this) == 1)
}

/// Whether the count at `+4` is past the second cycle.
///
/// # Original (untabled)
/// - Address: `0x80C03790` (`d_en_bossNP`), 52 bytes.
pub unsafe fn is_late_cycle_80c03790(this: usize) -> u32 {
    u32::from(cycle(this) > 1)
}

/// Creates the five pipes and picks the one the boss starts in.
///
/// # Original (untabled)
/// - Address: `0x80C04D20` (`d_en_bossNP`), 464 bytes.
pub unsafe fn create_pipes_80c04d20(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let constants = platform::rel(0x80C5_72D8usize);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    let z = read_f32(constants);
    write_f32(this + 0xEB0, x);
    write_f32(this + 0xEB4, y);
    write_f32(this + 0xEB8, z);
    call1(platform::rel(0x80C3_4D90usize), this as u32);
    let second = read_f32(constants + 8);
    let first = read_f32(constants + 4);
    let home = platform::rel(0x8082_F8C0usize);
    write_f32(this + 0x840, first);
    let x = read_f32(this + 0xEB0);
    write_f32(this + 0x844, second);
    write_f32(home, x);
    write_f32(home + 4, read_f32(this + 0xEB4));
    write_f32(home + 8, read_f32(this + 0xEB8));
    write_u32(platform::rel(0x8082_F8CCusize), 0);
    for i in 0..5u32 {
        let pipe = call5(0x8006_4610, 272, i & 0xF, 0, 0, 0);
        write_u32(this + 0xE98 + i as usize * 4, pipe);
    }
    let offsets = platform::rel(0x80C5_A244usize);
    let y = read_f32(this + 0xEB4);
    let z = read_f32(this + 0xEB8);
    let offset_y = read_f32(offsets + 0x20);
    let offset_z = read_f32(offsets + 0x24);
    let y = fadd(y, offset_y);
    let offset_x = read_f32(offsets + 0x1C);
    let x = read_f32(this + 0xEB0);
    let z = fadd(z, offset_z);
    write_f32(stack + 0x10, y);
    let x = fadd(x, offset_x);
    write_f32(stack + 0x14, z);
    let magic = read_f64(constants + 0x18);
    write_f32(stack + 0xC, x);
    let scale = read_f32(constants + 0xC);
    write_f32(this + 0xAC, x);
    let factor = read_f32(constants + 0x10);
    write_f32(this + 0xB0, y);
    write_f32(this + 0xB4, z);
    write_u32(this + 0xEAC, 0);
    for i in 0..5u32 {
        let at = this + 0xE98 + i as usize * 4;
        call2(0x8006_CED0, stack as u32, read_u32(at));
        let pipe = read_u32(at) as usize;
        write_u32(stack + 0x18, 0x4330_0000);
        let shape = read_u32(pipe + 0x6D0) as usize;
        let x = read_f32(this + 0xAC);
        let width = read_u32(shape);
        let pipe_x = read_f32(stack);
        let width = int_to_f32(stack + 0x18, width, magic);
        let half = fmul(factor, fmul(scale, width));
        if pipe_x >= fsub(x, half) && pipe_x <= fadd(half, x) {
            write_u32(this + 0xEAC, i);
            break;
        }
    }
    1
}

/// Sets the height of the five pipes.
///
/// # Original (untabled)
/// - Address: `0x80C053C0` (`d_en_bossNP`), 160 bytes.
pub unsafe fn set_pipe_heights_80c053c0(this: usize) {
    call1(0x800A_E510, this as u32);
    let actor = call2(0x8016_2D50, 30, 0);
    let height = if actor != 0 {
        platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32)(actor)
    } else {
        read_f32(platform::rel(0x80C5_72D8usize))
    };
    for i in 0..5usize {
        let at = this + 0xE98 + i * 4;
        let current =
            platform::guest_fn!(platform::rel(0x8071_31B0usize), fn(u32) -> f32)(read_u32(at));
        let value = if height < current { current } else { height };
        platform::guest_fn!(platform::rel(0x8071_31A0usize), fn(u32, f32))(read_u32(at), value);
    }
}

/// One frame of the boss in its clown car: turns around and reacts to the pipes below.
///
/// # Original (untabled)
/// - Address: `0x80C05770` (`d_en_bossNP`), 664 bytes.
pub unsafe fn run_clown_car_80c05770(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
        write_f32(this + 0xEC, read_f32(platform::rel(0x80C5_72D8usize)));
    }
    if call2(0x8006_FA40, (this + 492) as u32, 0) != 0 {
        call1(0x800A_AF80, this as u32);
        let direction = read_u8(this + 0x348);
        let speed = read_f32(this + 0xE8);
        let turned = u8::from(direction == 0);
        let sign = read_u8(0x8042_C1A0 + usize::from(turned));
        let negated = -speed;
        write_u32(stack + 0x10, 0x4330_0000);
        let magic = read_f64(platform::rel(0x80C5_72F0usize));
        write_u32(stack + 0x14, (sign as i8 as i32 as u32) ^ 0x8000_0000);
        let sign = read_f64(stack + 0x10);
        write_u8(this + 0x348, turned);
        let sign = fsubs(sign, magic);
        write_f32(this + 0xE8, negated);
        let step = read_f32(platform::rel(0x80C5_A244usize));
        write_f32(this + 0xF4, fmul(sign, step));
        call3(method_at(this + 0x544, 0x24), (this + 1348) as u32, 1297, 0);
    }
    let add = read_u16(this + 0xAC0);
    let angle = read_u16(this + 0x102);
    write_u16(this + 0x102, add.wrapping_add(angle));
    vcall(this, 0x544);
    vcall(this, 0x548);
    vcall(this, 0x570);
    if read_u16(this + 0x500) != 0 {
        return;
    }
    let data = platform::rel(0x80C5_A244usize);
    let fast = read_u8(data + 0x38) != 0;
    let mut reach = read_f32(data + 8);
    if fast {
        reach = read_f32(platform::rel(0x80C5_72D8usize));
    }
    let direction = read_u8(this + 0x348);
    let sign = read_u8(0x8042_C1A0 + usize::from(direction));
    let speed = read_f32(this + 0xE8);
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x14, (sign as i8 as i32 as u32) ^ 0x8000_0000);
    let margin = speed.abs();
    let magic = read_f64(platform::rel(0x80C5_72F0usize));
    let sign = read_f64(stack + 0x10);
    let x = read_f32(this + 0xAC);
    let sign = fsubs(sign, magic);
    let centre = fadd(x, fmul(sign, reach));
    let low = fsub(centre, margin);
    let high = fadd(centre, margin);
    for i in 0..5u32 {
        call2(0x8006_CED0, stack as u32, read_u32(this + 0xE98 + i as usize * 4));
        let pipe_x = read_f32(stack);
        if pipe_x >= low && pipe_x <= high {
            write_u32(this + 0xEAC, i);
            if fast {
                let turn = vcall(this, 0x520);
                let direction = read_u8(this + 0x348);
                let sign = read_u8(0x8042_C1A0 + usize::from(direction)) as i8 as i32 as u32;
                write_u16(this + 0x102, sign.wrapping_mul(turn) as u16);
                change_state(this, 0x8035_85C4);
            } else {
                change_state(this, platform::rel(0x80C6_CF14u32));
            }
        }
    }
}

/// Sets up the boss's copy: position, its partner actor and hit box.
///
/// # Original (untabled)
/// - Address: `0x80C06D30` (`d_en_bossNP`), 384 bytes.
pub unsafe fn create_partner_80c06d30(this: usize) -> u32 {
    let constants = platform::rel(0x80C5_7388usize);
    call1(platform::rel(0x80C3_7DF0usize), this as u32);
    let zero = read_f32(constants + 8);
    let unit = read_f32(platform::rel(0x80C5_8590usize));
    let a = read_f32(constants + 4);
    let b = read_f32(constants);
    let a_scaled = fmul(a, unit);
    let c = read_f32(constants + 0xC);
    let base_y = read_f32(this + 0xE7C);
    let b_scaled = fmul(b, unit);
    let d = read_f32(constants + 0x10);
    let c_scaled = fmul(c, unit);
    let y = fsub(base_y, a_scaled);
    let base_x = read_f32(this + 0xE78);
    let d_scaled = fmul(d, unit);
    write_f32(this + 0xE8C, zero);
    let right = fadd(base_x, b_scaled);
    let start_x = fadd(base_x, c_scaled);
    let bottom = fsub(y, d_scaled);
    write_f32(this + 0xE88, y);
    write_f32(this + 0xE84, right);
    write_f32(this + 0xAC, start_x);
    write_f32(this + 0xE90, bottom);
    let partner = vcall(this, 0x658) as usize;
    if partner != 0 {
        let height = vcall_f32(partner, 0x288);
        let bottom = read_f32(this + 0xE90);
        let x = read_f32(this + 0xAC);
        write_f32(this + 0xB0, fadd(bottom, height));
        write_f32(partner + 0xAC, x);
        write_f32(partner + 0xB0, read_f32(this + 0xB0));
        write_f32(partner + 0xB4, read_f32(this + 0xB4));
        let height = vcall_f32(partner, 0x288);
        let y = read_f32(this + 0xB0);
        let bottom = read_f32(this + 0xE90);
        write_f32(this + 0xB0, fadd(y, height));
        write_f32(partner + 0x6C4, bottom);
    }
    vcall(this, 0x670);
    let boxes = platform::rel(0x80C5_ACF0usize);
    let flags = read_u32(this + 0x120);
    let value = read_f32(constants + 8);
    let second = read_f32(boxes + 0x44);
    let first = read_f32(boxes + 0x40);
    write_f32(this + 0x164, first);
    write_f32(this + 0x168, second);
    let fourth = read_f32(boxes + 0x4C);
    let third = read_f32(boxes + 0x48);
    write_f32(this + 0x16C, third);
    write_f32(this + 0x170, fourth);
    write_u32(this + 0x120, flags & !0x8);
    write_u8(this + 0xFF8, 0);
    write_u32(this + 0xFFC, 0);
    write_u16(this + 0x1004, 0);
    write_u8(this + 0x1130, 0);
    write_f32(this + 0x1000, value);
    1
}

/// Changes the state of every actor of profile 267 that is in one particular state.
///
/// # Original (untabled)
/// - Address: `0x80C07470` (`d_en_bossNP`), 180 bytes.
pub unsafe fn defeat_minions_80c07470(this: usize) {
    call1(0x800A_9F70, this as u32);
    let mut actor = call2(0x8016_2D50, 267, 0) as usize;
    while actor != 0 {
        let current = call1(method_at(actor + 0x394, 0x28), (actor + 916) as u32);
        let compare = method_at(current as usize, 0x18);
        if call2(compare, current, platform::rel(0x8082_C4FCu32)) != 0 {
            change_state(actor, platform::rel(0x8082_C4BCu32));
        }
        actor = call2(0x8016_2D50, 267, actor as u32) as usize;
    }
}

/// Whether the model animation at `+0x644` is at `frame`.
unsafe fn at_frame(this: usize, frame: f32) -> u32 {
    platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 1604) as u32, frame)
}

/// Sets the frame of the animation at `animation`.
unsafe fn set_frame(animation: usize, frame: f32) {
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))(animation as u32, frame);
}

/// Raises the speed at `+0xEC` to `floor` when it is below it.
unsafe fn clamp_fall_speed(this: usize, floor_at: usize) -> bool {
    let speed = read_f32(this + 0xEC);
    let floor = read_f32(floor_at);
    if speed < floor {
        write_f32(this + 0xEC, floor);
        true
    } else {
        false
    }
}

/// One frame of the boss's four-state attack.
///
/// # Original (untabled)
/// - Address: `0x80C086C0` (`d_en_bossNP`), 868 bytes.
pub unsafe fn run_stomp_80c086c0(this: usize) {
    let constants = platform::rel(0x80C5_7388usize);
    if at_frame(this, read_f32(constants + 0x44)) != 0 {
        let speed = vcall_f32(this, 0x668);
        write_f32(this + 0xEC, speed);
    }
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    call1(method_at(this + 0x6D8, 0x1C), (this + 1752) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if read_u32(this + 0x794) & 0x1 == 0 {
                let frame = vcall_f32(this, 0x504);
                if at_frame(this, frame) != 0 {
                    let flags = read_u32(this + 0x794);
                    write_u32(this + 0x794, flags | 0x1);
                }
            }
            if read_u32(this + 0x794) & 0x2 != 0 {
                let frame = vcall_f32(this, 0x508);
                if at_frame(this, frame) != 0 {
                    let flags = read_u32(this + 0x794);
                    write_u32(this + 0x794, flags & !0x2);
                }
            }
            if read_u32(this + 0x794) == 1 {
                call1(0x800A_A4F0, this as u32);
                write_u32(this + 0x360, 2);
            }
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                clamp_fall_speed(this, constants + 8);
            }
        }
        2 => {
            if at_frame(this, read_f32(constants + 0x48)) != 0 {
                set_frame(this + 1604, read_f32(constants + 8));
                let partner = vcall(this, 0x658) as usize;
                set_frame(partner + 1412, read_f32(constants + 8));
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                clamp_fall_speed(this, constants + 8);
            }
        }
        3 => {
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 && clamp_fall_speed(this, constants + 8) {
                set_frame(this + 1604, read_f32(constants + 0x34));
                let partner = vcall(this, 0x658) as usize;
                set_frame(partner + 1412, read_f32(constants + 0x34));
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        4 => {
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                clamp_fall_speed(this, constants + 8);
            }
            if call1(0x8016_9020, (this + 1604) as u32) != 0 {
                vcall(this, 0x4B0);
                let object = read_u32(this + 0x5F8);
                let mut busy = true;
                if call1(method_at(object as usize, 0xC), object) == 0 {
                    let object = read_u32(this + 0x5F8);
                    if call1(method_at(object as usize, 0x10), object) == 0 {
                        busy = false;
                    }
                }
                if busy {
                    change_state(this, platform::rel(0x80C6_FAF4u32));
                } else {
                    change_state(this, platform::rel(0x80C6_CFA0u32));
                }
            }
        }
        _ => {}
    }
    if vcall(this, 0x50C) != 0 {
        vcall(this, 0x574);
    }
    vcall(this, 0x590);
}

/// Sets the two corners of the arena from the actor's position, then finishes setup.
///
/// # Original (untabled)
/// - Address: `0x80C0A420` (`d_en_bossNP`), 72 bytes.
pub unsafe fn set_arena_80c0a420(this: usize) -> u32 {
    let constants = platform::rel(0x80C5_7460usize);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let width = read_f64(constants + 8);
    let z = read_f32(this + 0xB4);
    let right = width + f64::from(x);
    let height = read_f32(constants + 0x10);
    write_f32(this + 0xE98, x);
    let bottom = fsub(y, height);
    let depth = read_f32(constants + 0x14);
    let right = right as f32;
    write_f32(this + 0xE9C, y);
    write_f32(this + 0xEA0, z);
    write_f32(this + 0x1118, right);
    write_f32(this + 0x111C, bottom);
    write_f32(this + 0x1120, depth);
    call1(0x8009_8660, this as u32)
}

/// One frame of the boss's two-state throw.
///
/// # Original (untabled)
/// - Address: `0x80C0C080` (`d_en_bossNP`), 548 bytes.
pub unsafe fn run_throw_80c0c080(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    call2(0x8016_6280, (this + 1660) as u32, 1);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
        write_f32(this + 0xEC, read_f32(platform::rel(0x80C5_7474usize)));
    }
    let may_leave = vcall(this, 0x480);
    call1(0x800A_A400, this as u32);
    vcall(this, 0x578);
    let state = read_u32(this + 0x360);
    if state == 1 {
        let count = call1(0x800A_A2A0, this as u32);
        write_u32(this + 0x764, count);
        if call1(0x800A_B650, this as u32) != 0 {
            vcall(this, 0x4CC);
            let object = read_u32(this + 0x5F8);
            let method = method_at(object as usize, 0x14);
            if call1(method, object) != 0 && read_u32(this + 0x798) == 1 {
                let frames = vcall(this, 0x4A8);
                write_u32(this + 0x768, frames as i16 as i32 as u32);
            } else {
                let ticks = ticks_for(this, stack + 0x10, 0x80C5_7490);
                write_u32(this + 0x768, ticks);
            }
            write_u32(this + 0x360, 2);
        }
    } else if state == 2 {
        vcall(this, 0x484);
        call2(method_at(this + 0x60, 0x4E4), stack as u32, this as u32);
        write_f32(this + 0x774, read_f32(stack));
        write_f32(this + 0x778, read_f32(stack + 4));
        write_f32(this + 0x77C, read_f32(stack + 8));
        let object = call1(platform::rel(0x80C0_B510usize), this as u32);
        call2(platform::rel(0x806E_EE20usize), object, (this + 1908) as u32);
        let remaining = read_u32(this + 0x768).wrapping_sub(1);
        write_u32(this + 0x768, remaining);
        if (remaining as i32) <= 0 && may_leave != 0 {
            change_state(this, platform::rel(0x80C6_D564u32));
        }
    }
}

/// One frame of the second boss's death: fall, burst, then the next state.
///
/// # Original (untabled)
/// - Address: `0x80C0C500` (`d_en_bossNP`), 328 bytes.
pub unsafe fn run_death_80c0c500(this: usize) {
    let constants = platform::rel(0x80C5_7460usize);
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    vcall(this, 0x54C);
    match read_u32(this + 0x360) {
        1 => {
            if read_f32(this + 0xEC) <= read_f32(constants + 0x14) {
                let game = read_u32(0x8042_9D40) as usize;
                let object = read_u32(game + 0x18) as usize;
                write_u32(object + 0x3D4, 1);
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                let value = read_f32(constants + 0x50);
                let method = method_at(this + 0x60, 0x550);
                platform::guest_fn!(method, fn(u32, f32))(this as u32, value);
                call3(method_at(this + 0x544, 0x24), (this + 1348) as u32, 1411, 0);
                let state = read_u32(this + 0x360);
                let speed = read_f32(constants + 0x70);
                let gravity = read_f32(constants + 0x74);
                write_f32(this + 0xEC, speed);
                write_f32(this + 0x114, gravity);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => change_state(this, platform::rel(0x80C6_D2E8u32)),
        _ => {}
    }
}

/// Whether player `index` is active (bit set in `0x80429CA8`).
unsafe fn player_active(index: u32) -> bool {
    u32::from(read_u8(0x8042_9CA8)) & (1u32 << index) != 0
}

/// Starts the falling-floor sequence: flags, rumble and sound.
///
/// # Original (untabled)
/// - Address: `0x80C0CBC0` (`d_en_bossNP`), 196 bytes.
pub unsafe fn start_floor_fall_80c0cbc0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let flags = read_u32(this + 0x120);
    let data = platform::rel(0x80C5_B838usize);
    write_u32(this + 0x120, flags | 0x8);
    write_u16(this + 0x500, read_u16(data + 0x90));
    for player in 0..4u32 {
        if player_active(player) {
            call5(0x800D_8850, read_u32(0x8042_A008), player as i8 as i32 as u32, 0, 3, 0);
        }
    }
    call2(0x8006_A4B0, stack as u32, (this + 4376) as u32);
    call4(0x8019_7BF0, (this + 1348) as u32, 1417, stack as u32, 0);
    let height = read_f32(this + 0x11B0);
    write_f32(this + 0x11AC, height);
    write_u32(this + 0x360, 1);
}

/// Changes the state of the three floor pieces at `+0x1140`.
unsafe fn change_floor_state(this: usize, state: u32) {
    for offset in [0x1140, 0x1144, 0x1148] {
        let piece = read_u32(this + offset) as usize;
        change_state(piece, state);
    }
}

/// One frame of the falling floor.
///
/// # Original (untabled)
/// - Address: `0x80C0CCA0` (`d_en_bossNP`), 652 bytes.
pub unsafe fn run_floor_fall_80c0cca0(this: usize) {
    call1(method_at(this + 0x604, 0x1C), (this + 1540) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
        write_f32(this + 0xEC, read_f32(platform::rel(0x80C5_7474usize)));
    }
    let selector = vcall(this, 0x4C4);
    call2(0x800A_A620, this as u32, selector as i16 as i32 as u32);
    let value = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    write_f32(this + 0x113C, value);
    call1(platform::rel(0x80C0_B520usize), this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if read_u16(this + 0x500) == 0 {
                change_floor_state(this, platform::rel(0x8082_FA20u32));
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        2 => {
            let data = platform::rel(0x80C5_B838usize);
            let height = read_f32(this + 0x1128);
            let offset = read_f32(data + 0x38);
            let top = fadd(height, offset);
            call1(platform::rel(0x80C0_AB10usize), this as u32);
            let piece = read_u32(this + 0x1144) as usize;
            if top < read_f32(piece + 0xB0) {
                change_floor_state(this, platform::rel(0x8082_FA60u32));
                let piece = read_u32(this + 0x1144) as usize;
                let height = read_f32(this + 0x1128);
                write_f32(this + 0x112C, read_f32(piece + 0xEC));
                let first = read_u32(this + 0x1140) as usize;
                let piece_y = read_f32(piece + 0xB0);
                let height = fadd(height, fsub(piece_y, top));
                write_f32(this + 0x1128, height);
                write_f32(first + 0x758, fadd(height, read_f32(data + 0x38)));
                for offset in [0x1144, 0x1148] {
                    let height = read_f32(this + 0x1128);
                    let lift = read_f32(data + 0x38);
                    let piece = read_u32(this + offset) as usize;
                    write_f32(piece + 0x758, fadd(height, lift));
                }
                call1(0x800D_8A80, read_u32(0x8042_A008));
                for player in 0..4u32 {
                    if player_active(player) {
                        call6(0x800D_8B00, read_u32(0x8042_A008), player as i8 as i32 as u32, 11, 3, 0, 0);
                    }
                }
                let state = read_u32(this + 0x360);
                write_u32(this + 0x360, state.wrapping_add(1));
            }
        }
        3 => change_state(this, platform::rel(0x80C6_D4E8u32)),
        _ => {}
    }
}

/// Static initialiser: builds the constant vectors and the 14 state IDs of this unit.
///
/// # Original (untabled)
/// - Address: `0x80C0D380` (`d_en_bossNP`), 2976 bytes.
pub unsafe fn init_state_ids_80c0d380() {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 146]);
    let stack = locals.as_mut_ptr() as usize; // r1 + 8
    let states = platform::rel(0x80C6_D218usize);
    let data = platform::rel(0x80C5_B828usize);
    let constants = platform::rel(0x80C5_7460usize);

    if read_u8(states + 0x380) == 0 {
        let f0 = read_f32(constants + 0xAC);
        let table = data + 16;
        let f4 = read_f32(constants + 0x14);
        let f3 = read_f32(constants + 0xA4);
        let f2 = read_f32(constants + 0xA8);
        let f1 = read_f32(constants + 0x90);
        // Each pair is built on the stack, then copied into the table.
        let pairs = [
            (0x18, 0xA0, [f4, f3]),
            (0x10, 0xA8, [f2, f1]),
            (0x08, 0xB0, [f4, f0]),
            (0x00, 0xB8, [f0, f0]),
        ];
        for (local, entry, pair) in pairs {
            write_f32(stack + local, pair[0]);
            write_f32(stack + local + 4, pair[1]);
            write_f32(table + entry, pair[0]);
            write_f32(table + entry + 4, pair[1]);
        }
        write_u8(states + 0x380, 1);
    }

    // (member pointers in `data`, name in `data`, stack slot, state ID, destructor node,
    // base state getter for a virtual state ID)
    let entries: [(usize, usize, usize, usize, usize, Option<usize>); 14] = [
        (0x8B4, 2736, 0x1F4, 12, 0, Some(0x80C0_E060)),
        (0x8D8, 2776, 0x1D0, 80, 64, None),
        (0x8FC, 2820, 0x1AC, 140, 128, Some(0x80C0_E050)),
        (0x920, 2864, 0x188, 208, 192, None),
        (0x944, 2912, 0x164, 272, 256, None),
        (0x968, 2960, 0x140, 332, 320, Some(0x80C0_E040)),
        (0x98C, 3000, 0x11C, 396, 384, Some(0x80C0_E030)),
        (0x9B0, 3044, 0x0F8, 464, 448, None),
        (0x9D4, 3088, 0x0D4, 524, 512, Some(0x80C0_E020)),
        (0x9F8, 3128, 0x0B0, 588, 576, Some(0x80C0_E010)),
        (0xA1C, 3172, 0x08C, 652, 640, Some(0x80C0_E000)),
        (0xA40, 3216, 0x068, 720, 704, None),
        (0xA64, 3264, 0x044, 780, 768, Some(0x80C0_DFF0)),
        (0xA88, 3312, 0x020, 844, 832, Some(0x80C0_DFE0)),
    ];
    for (source, name, slot, object, node, base_getter) in entries {
        // Three 12-byte pointers to members: initialize, execute, finalize.
        let mut words = [0u32; 9];
        for (i, word) in words.iter_mut().enumerate() {
            *word = read_u32(data + source + i * 4);
        }
        let local = stack + slot;
        for (i, word) in words.into_iter().enumerate() {
            write_u32(local + i * 4, word);
        }
        let base = base_getter.map(|getter| platform::guest_fn!(platform::rel(getter), fn() -> u32)());
        let id = states + object;
        call2(0x8015_F7C0, id as u32, (data + name) as u32);
        let mut reordered = [0u32; 9];
        for (word, from) in reordered.iter_mut().zip([6, 7, 8, 3, 4, 5, 0, 1, 2]) {
            *word = read_u32(local + from * 4);
        }
        if base.is_none() {
            write_u32(id, platform::rel(0x80C5_C574u32));
        }
        for (i, word) in reordered.into_iter().enumerate() {
            write_u32(id + 0xC + i * 4, word);
        }
        let destructor = match base {
            Some(base) => {
                write_u32(id, platform::rel(0x80C5_C540u32));
                write_u32(id + 0x30, base);
                platform::rel(0x80C0_DF80u32)
            }
            None => platform::rel(0x80C0_DF20u32),
        };
        call3(platform::rel(0x80C0_0160usize), id as u32, destructor, (states + node) as u32);
    }
}

/// Writes the light's parameters into the object at `+0x754`, if there is one.
///
/// # Original (untabled)
/// - Address: `0x80C0E9A0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn set_light_params_80c0e9a0(this: usize) -> u32 {
    if read_u32(this + 0x754) == 0 {
        return this as u32;
    }
    let constants = platform::rel(0x80C5_75F0usize);
    let first_light = read_u32(this + 0x754) as usize;
    write_f32(first_light + 0x14, read_f32(constants));
    // The order of loads and stores is the original's; the light is re-read before each store.
    let light = || read_u32(this + 0x754) as usize;
    let value = |offset: usize| read_f32(constants + offset);
    let v4 = value(0x4);
    let target = light();
    let v8 = value(0x8);
    write_f32(target + 0x18, v4);
    let vc = value(0xC);
    let target = light();
    let v10 = value(0x10);
    write_f32(target + 0x1C, v8);
    let v14 = value(0x14);
    let target = light();
    let v18 = value(0x18);
    write_f32(target + 0x20, vc);
    let v1c = value(0x1C);
    let target = light();
    write_f32(target + 0x24, v10);
    let target = light();
    write_f32(target + 0x28, v14);
    let target = light();
    write_f32(target + 0x2C, v18);
    let target = light();
    write_f32(target + 0x30, v1c);
    target as u32
}

/// Sets `+0x114` from the virtual method in slot `+0x4B4`.
///
/// # Original (untabled)
/// - Address: `0x80C0ED50` (`d_en_bossNP`), 60 bytes.
pub unsafe fn set_gravity_80c0ed50(this: usize) {
    let value = vcall_f32(this, 0x4B4);
    write_f32(this + 0x114, value);
}
