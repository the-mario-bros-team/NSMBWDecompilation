//! `d_basesNP` functions with loops, shared tails and other odd shapes, written by hand (batch 01).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32,
    write_u16, write_u32, write_u8,
};

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Whether the state manager at `object + 0x394` reports `state` as its current state.
unsafe fn state_is(object: usize, state: u32) -> bool {
    let get = method_at(object + 0x394, 0x28);
    let current = call1(get, (object + 0x394) as u32);
    let compare = method_at(current as usize, 0x14);
    call2(compare, current, state) != 0
}

/// Changes the state of the state manager at `object + 0x394`.
unsafe fn change_state(object: usize, state: u32) -> u32 {
    let change = method_at(object + 0x394, 0x18);
    call2(change, (object + 0x394) as u32, state)
}

/// Whether the player in slot `index` is active (bit set in `0x80429CA8`).
unsafe fn player_active(index: u32) -> bool {
    u32::from(read_u8(0x8042_9CA8)) & (1u32 << index) != 0
}

/// Waits for its models and resources, then binds them and finishes setup.
///
/// # Original (untabled)
/// - Address: `0x80606C00` (`d_basesNP`), 704 bytes.
pub unsafe fn setup_models_80606c00(this: usize) -> u32 {
    if read_u8(this + 0xB4C) != 0 {
        return 1;
    }
    if read_u32(this + 0x74) == 0 {
        return 0;
    }
    if read_u32(this + 0x78) == 0 {
        return 0;
    }
    for group in 0..3usize {
        for index in 0..8usize {
            if read_u32(this + 0x7C + group * 32 + index * 4) == 0 {
                return 0;
            }
        }
    }
    if read_u8(this + 0xB4F) == 0 {
        if call2(0x8000_6BE0, (this + 0x278) as u32, platform::rel(0x807D_2198u32)) == 0 {
            return 0;
        }
        let object = read_u32(this + 0x74) as usize;
        write_u32(object + 0x124, (this + 0x278) as u32);
        let object = read_u32(this + 0x78) as usize;
        write_u32(object + 0x124, (this + 0x278) as u32);
        write_u8(this + 0xB4F, 1);
    }
    if read_u8(this + 0xB50) == 0 {
        if call2(0x8000_6BE0, (this + 0x34C) as u32, platform::rel(0x807D_21D4u32)) == 0 {
            return 0;
        }
        for offset in (0x7Cusize..=0xD8).step_by(4) {
            let object = read_u32(this + offset) as usize;
            write_u32(object + 0xF4, (this + 0x34C) as u32);
        }
        write_u8(this + 0xB50, 1);
    }
    let object_dc = read_u32(this + 0xDC) as usize;
    if read_u8(object_dc + 0x254) == 0 {
        return 0;
    }
    if call1(platform::rel(0x8060_6EC0usize), this as u32) == 0 {
        return 0;
    }
    let node = read_u32(this + 0x45C) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, flags & 0xFE);
    write_u8(this + 0xEC, 4);
    write_u8(this + 0xB4C, 1);
    write_u8(this + 0xB4D, 1);
    write_u32(this + 0xB40, 0);
    1
}

/// Unless any of the twelve parts is busy, sends a state change to the manager at `+0x420`.
///
/// # Original (untabled)
/// - Address: `0x80607F80` (`d_basesNP`), 168 bytes.
pub unsafe fn change_when_idle_80607f80(this: usize) -> u32 {
    let object_dc = read_u32(this + 0xDC) as usize;
    if read_u8(object_dc + 0x256) != 0 {
        return this as u32;
    }
    for group in 0..2usize {
        for index in 0..6usize {
            let part = read_u32(this + 0x30 + group * 24 + 0x7C + index * 4) as usize;
            if read_u8(part + 0x289) != 0 {
                return this as u32;
            }
        }
    }
    let method = method_at(this + 0x420, 0x18);
    call2(method, (this + 0x420) as u32, platform::rel(0x8082_30F0u32))
}

/// Creates its parts once resources are ready, reading four course values.
///
/// # Original (untabled)
/// - Address: `0x8060A220` (`d_basesNP`), 296 bytes.
pub unsafe fn create_8060a220(this: usize) -> u32 {
    if read_u8(this + 0x2D4) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8060_A350usize), this as u32) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A040);
    let source = call2(0x800E_0380, manager, -1i32 as u32);
    for index in 0..4u32 {
        call2(0x800C_E320, source, index);
        let value = call2(0x800C_E320, source, index);
        write_u32(this + 0x2A8 + index as usize * 4, value as u8 as i8 as i32 as u32);
    }
    call1(platform::rel(0x8060_A840usize), this as u32);
    call1(platform::rel(0x8060_A720usize), this as u32);
    write_u8(this + 0x7C, 145);
    call1(0x800C_9500, (this + 0x70) as u32);
    call3(0x800C_93D0, (this + 0x70) as u32, 3, 0);
    call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
    call1(0x800C_9560, (this + 0x70) as u32);
    let method = method_at(this + 0x78, 0x10);
    call1(method, (this + 0x70) as u32);
    write_u8(this + 0x2D5, 0);
    write_u8(this + 0x2D4, 1);
    write_u8(this + 0x2E0, 0);
    1
}

/// Creates its parts once resources are ready and picks which of two is shown.
///
/// # Original (untabled)
/// - Address: `0x8060D390` (`d_basesNP`), 344 bytes.
pub unsafe fn create_8060d390(this: usize) -> u32 {
    if read_u8(this + 0x270) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8060_D4F0usize), this as u32) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A040);
    let course = call2(0x800E_0380, manager, -1i32 as u32);
    let sound = call1(0x800C_DC60, course);
    let flags = read_u8(course as usize + 2);
    let mut frame = 7u32;
    if flags & 2 != 0 {
        frame = 4;
    }
    let which = call1(0x800B_54B0, sound);
    if which & 0xFF == 1 {
        let node = read_u32(this + 0x258) as usize;
        let bits = read_u8(node + 0xBB);
        write_u8(node + 0xBB, (bits & 0xFE) | 1);
        let node = read_u32(this + 0x25C) as usize;
        let bits = read_u8(node + 0xBB);
        write_u8(node + 0xBB, bits & 0xFE);
    } else {
        let node = read_u32(this + 0x258) as usize;
        let bits = read_u8(node + 0xBB);
        write_u8(node + 0xBB, bits & 0xFE);
        let node = read_u32(this + 0x25C) as usize;
        let bits = read_u8(node + 0xBB);
        write_u8(node + 0xBB, (bits & 0xFE) | 1);
    }
    let part = read_u32(this + 0x260);
    call5(0x800C_9A60, part, sound, 2, frame, 0);
    let part = read_u32(this + 0x264);
    call5(0x800C_9A60, part, sound, 2, frame, 0);
    let node = read_u32(this + 0x244) as usize;
    let bits = read_u8(node + 0xBB);
    write_u8(node + 0xBB, bits & 0xFE);
    write_u8(this + 0x7C, 3);
    write_u8(this + 0x270, 1);
    write_u8(this + 0x271, 0);
    write_u8(this + 0x272, 0);
    write_u8(this + 0x273, 0);
    1
}

/// Hides three parts, then picks the part indexed by `+0x2B4` and sets its mode to 3.
///
/// # Original (untabled)
/// - Address: `0x806172D0` (`d_basesNP`), 132 bytes.
pub unsafe fn select_part_806172d0(this: usize) -> u32 {
    for offset in [0x24Cusize, 0x250, 0x254] {
        let object = read_u32(this + offset) as usize;
        let node = read_u32(object + 0xDF4) as usize;
        let flags = read_u8(node + 0xBB);
        write_u8(node + 0xBB, flags & 0xFE);
    }
    write_u32(this + 0x2B8, 0);
    let chosen = loop {
        let index = read_u32(this + 0x2B8);
        let skipped = read_u32(this + 0x2B4);
        if index != skipped {
            break skipped;
        }
        let index = read_u32(this + 0x2B8);
        write_u32(this + 0x2B8, index.wrapping_add(1));
    };
    write_u32(this + 0x2BC, -1i32 as u32);
    let slot = (this as u32).wrapping_add(chosen << 2) as usize;
    let object = read_u32(slot + 0x24C);
    write_u32(object as usize + 0xDD8, 3);
    object
}

/// Creates its parts once resources are ready and starts their animation.
///
/// # Original (untabled)
/// - Address: `0x80620670` (`d_basesNP`), 296 bytes.
pub unsafe fn create_80620670(this: usize) -> u32 {
    if read_u8(this + 0x378) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8062_07A0usize), this as u32) == 0 {
        return 0;
    }
    call1(0x800C_9500, (this + 0x70) as u32);
    call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
    call1(0x800C_9560, (this + 0x70) as u32);
    let method = method_at(this + 0x78, 0x10);
    call1(method, (this + 0x70) as u32);
    let node = read_u32(this + 0x244);
    let flags = read_u8(node as usize + 0xBB);
    write_u8(node as usize + 0xBB, flags & 0xFE);
    let sound = call1(0x800C_DC60, node);
    let value = read_u32(0x8042_9CA0);
    let part = read_u32(this + 0x304);
    // 0 when the global is 1, else 5.
    let sign = !(value.wrapping_sub(1) | 1u32.wrapping_sub(value));
    let frame = 5u32 & !(((sign as i32) >> 31) as u32);
    call5(0x800C_9A60, part, sound, 301, frame, 0);
    let part = read_u32(this + 0x308);
    call5(0x800C_9A60, part, sound, 301, frame, 0);
    write_u8(this + 0x378, 1);
    write_u32(this + 0x354, 0);
    write_u32(this + 0x358, 0);
    write_u32(this + 0x35C, 0);
    write_u32(this + 0x360, 0);
    write_u32(this + 0x364, 0);
    1
}

/// Copies the current row of the table into the five item objects, then makes a sound.
///
/// # Original (untabled)
/// - Address: `0x80628DD0` (`d_basesNP`), 196 bytes.
pub unsafe fn show_row_80628dd0(this: usize) -> u32 {
    let object = read_u32(this + 0xB0) as usize;
    write_u8(object + 0x27D, 1);
    let row = read_u32(this + 0xA88);
    let offset = row.wrapping_mul(5) << 5;
    let mut entry = (this as u32).wrapping_add(offset) as usize;
    for index in 0..5usize {
        let item = read_u32(this + index * 4 + 0xB4) as usize;
        write_u8(item + 0x279, 1);
        let item = read_u32(this + index * 4 + 0xB4) as usize;
        let value_1c0 = read_u32(entry + 0x1C0);
        let value_1d4 = read_u32(entry + 0x1D4);
        let value_1bc = read_u32(entry + 0x1BC);
        let value_1b8 = read_u32(entry + 0x1B8);
        let value_1d0 = read_u32(entry + 0x1D0);
        entry += 32;
        write_u8(item + 0x27A, 1);
        write_u32(item + 0x284, value_1d0);
        write_u32(item + 0x288, value_1b8);
        write_u32(item + 0x28C, value_1bc);
        write_u32(item + 0x294, value_1d4);
        write_u32(item + 0x298, value_1c0);
    }
    let row = read_u32(this + 0xA88) as i32;
    let has_previous = u8::from(row > 0);
    let count = read_u32(this + 0xAB0);
    let has_next = u8::from(row < count.wrapping_sub(1) as i32);
    let window = read_u32(this + 0xDC) as usize;
    write_u8(window + 0x255, 1);
    write_u32(window + 0x25C, 1);
    write_u8(window + 0x258, has_previous);
    write_u8(window + 0x25A, has_next);
    let sound_manager = read_u32(0x8042_A4A8);
    call2(0x8019_CA00, sound_manager, 8)
}

/// Picks the new column of the current row, refreshes the items and marks the chosen one.
///
/// # Original (untabled)
/// - Address: `0x80629BF0` (`d_basesNP`), 396 bytes.
pub unsafe fn refresh_row_80629bf0(this: usize) -> u32 {
    if read_u32(this + 0xA78) == 1 {
        let object = read_u32(this + 0xB0) as usize;
        write_u32(object + 0x284, 1);
        let window = read_u32(this + 0xDC) as usize;
        write_u32(window + 0x25C, 3);
    } else {
        let object = read_u32(this + 0xB0) as usize;
        write_u32(object + 0x284, 2);
        let window = read_u32(this + 0xDC) as usize;
        write_u32(window + 0x25C, 2);
    }
    let row = read_u32(this + 0xA8C);
    let column = read_u32(this + 0xA90);
    let first = row.wrapping_mul(5);
    let offset = first.wrapping_add(column) << 5;
    let entry = (this as u32).wrapping_add(offset) as usize;
    if read_u32(entry + 0x1D4) == 0 {
        let row_entry = (this as u32).wrapping_add(first << 5) as usize;
        if read_u32(row_entry + 0x254) != 0 {
            write_u32(this + 0xA90, 4);
        } else if read_u32(row_entry + 0x234) != 0 {
            write_u32(this + 0xA90, 3);
        } else if read_u32(row_entry + 0x214) != 0 {
            write_u32(this + 0xA90, 2);
        } else if read_u32(row_entry + 0x1F4) != 0 {
            write_u32(this + 0xA90, 1);
        } else if read_u32(row_entry + 0x1D4) != 0 {
            write_u32(this + 0xA90, 0);
        }
    }
    let mut source = (this as u32).wrapping_add(first << 5) as usize;
    for index in 0..5usize {
        let item_at = this + 20 + index * 4 + 0xB4;
        let item = read_u32(item_at) as usize;
        write_u8(item + 0x279, 1);
        let value_1c0 = read_u32(source + 0x1C0);
        let value_1d4 = read_u32(source + 0x1D4);
        let value_1bc = read_u32(source + 0x1BC);
        let value_1b8 = read_u32(source + 0x1B8);
        let value_1d0 = read_u32(source + 0x1D0);
        source += 32;
        let item = read_u32(item_at) as usize;
        write_u8(item + 0x27A, 1);
        write_u32(item + 0x284, value_1d0);
        write_u32(item + 0x288, value_1b8);
        write_u32(item + 0x28C, value_1bc);
        write_u32(item + 0x294, value_1d4);
        write_u32(item + 0x298, value_1c0);
        let item = read_u32(item_at) as usize;
        write_u32(item + 0x280, 6);
    }
    let row = read_u32(this + 0xA8C);
    let column = read_u32(this + 0xA90);
    let offset = row.wrapping_mul(5).wrapping_add(column) << 5;
    let entry = (this as u32).wrapping_add(offset) as usize;
    if read_u32(entry + 0x1D4) == 1 {
        return this as u32;
    }
    let slot = (this as u32).wrapping_add(column.wrapping_add(5) << 2) as usize;
    let item = read_u32(slot + 0xB4);
    write_u32(item as usize + 0x280, 7);
    item
}

/// Refreshes the items for the new row and updates the page arrows.
///
/// # Original (untabled)
/// - Address: `0x80629DC0` (`d_basesNP`), 356 bytes.
pub unsafe fn change_row_80629dc0(this: usize) -> u32 {
    let row = read_u32(this + 0xA8C);
    let offset = row.wrapping_mul(5) << 5;
    let mut source = (this as u32).wrapping_add(offset) as usize;
    for index in 0..5usize {
        let item = read_u32(this + index * 4 + 0xC8) as usize;
        write_u8(item + 0x279, 0);
        let value_1c0 = read_u32(source + 0x1C0);
        let value_1d4 = read_u32(source + 0x1D4);
        let value_1bc = read_u32(source + 0x1BC);
        let value_1b8 = read_u32(source + 0x1B8);
        let value_1d0 = read_u32(source + 0x1D0);
        source += 32;
        let item = read_u32(this + index * 4 + 0xB4) as usize;
        write_u8(item + 0x27A, 1);
        write_u32(item + 0x284, value_1d0);
        write_u32(item + 0x288, value_1b8);
        write_u32(item + 0x28C, value_1bc);
        write_u32(item + 0x294, value_1d4);
        write_u32(item + 0x298, value_1c0);
        let item = read_u32(this + index * 4 + 0xB4) as usize;
        write_u32(item + 0x280, 6);
    }
    let row = read_u32(this + 0xA8C);
    let column = read_u32(this + 0xA90);
    let offset = row.wrapping_mul(5).wrapping_add(column) << 5;
    let entry = (this as u32).wrapping_add(offset) as usize;
    if read_u32(entry + 0x1D4) != 1 {
        let slot = (this as u32).wrapping_add(column << 2) as usize;
        let item = read_u32(slot + 0xB4) as usize;
        write_u32(item + 0x280, 7);
    }
    let row = read_u32(this + 0xA8C);
    write_u32(this + 0xA78, 0);
    write_u32(this + 0xA88, row);
    if (row as i32) <= 0 {
        let window = read_u32(this + 0xDC);
        if read_u8(window as usize + 0x259) != 0 {
            write_u32(window as usize + 0x25C, 4);
        } else {
            write_u32(window as usize + 0x25C, 4);
            write_u8(window as usize + 0x25A, 1);
        }
        return window;
    }
    let count = read_u32(this + 0xAB0);
    if (row as i32) < count.wrapping_sub(1) as i32 {
        let window = read_u32(this + 0xDC);
        write_u32(window as usize + 0x25C, 1);
        write_u8(window as usize + 0x258, 1);
        write_u8(window as usize + 0x25A, 1);
        return window;
    }
    let window = read_u32(this + 0xDC);
    if read_u8(window as usize + 0x257) != 0 {
        write_u32(window as usize + 0x25C, 5);
    } else {
        write_u32(window as usize + 0x25C, 5);
        write_u8(window as usize + 0x258, 1);
    }
    window
}

/// Creates its models once resources are ready and sets their starting animation.
///
/// # Original (untabled)
/// - Address: `0x80630190` (`d_basesNP`), 464 bytes.
pub unsafe fn create_80630190(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_7B80usize);
    if read_u8(this + 0x290) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8063_0360usize), this as u32) == 0 {
        return 0;
    }
    if read_u32(0x8042_9F80) & 0x40 != 0 {
        let node = read_u32(this + 0x25C) as usize;
        let flags = read_u8(node + 0xBB);
        write_u8(node + 0xBB, flags & 0xFE);
    }
    let node = read_u32(this + 0x244) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, (flags & 0xFE) | 1);
    write_u8(this + 0x7C, 12);
    write_u8(this + 0x290, 1);
    write_u8(this + 0x291, 0);
    write_u32(this + 0x29C, 11);
    write_u32(this + 0x2A0, 0);
    write_u32(this + 0x2AC, 0);
    write_u32(this + 0x2B0, 0);
    write_u32(this + 0x2A4, 0);
    let sound = call1(0x800C_DC60, 0);
    let mut number = read_u32(this + 0x298) as i32;
    let one = read_f32(constants + 4);
    let node = read_u32(this + 0x244) as usize;
    let zero = read_f32(constants);
    write_f32(node + 0x2C, one);
    let depth = read_f32(constants + 8);
    write_f32(node + 0x30, one);
    write_f32(node + 0x34, depth);
    let node = read_u32(this + 0x244) as usize;
    write_f32(stack, zero);
    write_f32(node + 0x44, zero);
    write_f32(stack + 4, zero);
    write_f32(stack + 8, one);
    write_f32(stack + 12, one);
    write_f32(stack + 16, depth);
    write_f32(node + 0x48, zero);
    if number >= 10 {
        number = number.wrapping_sub(10);
    }
    let part = read_u32(this + 0x264);
    call4(platform::rel(0x8063_0560usize), this as u32, number.wrapping_add(1) as u32, 42, part);
    let part = read_u32(this + 0x270);
    call5(0x800C_9A60, part, sound, 50, 41, 0);
    let part = read_u32(this + 0x27C);
    call5(0x800C_9A60, part, sound, 50, 50, 0);
    let part = read_u32(this + 0x280);
    call5(0x800C_9A60, part, sound, 50, 51, 0);
    if read_u32(0x8042_9F80) & 0x40 != 0 {
        let node = read_u32(this + 0x27C) as usize;
        let flags = read_u8(node + 0xBB);
        write_u8(node + 0xBB, flags & 0xFE);
        let node = read_u32(this + 0x280) as usize;
        let flags = read_u8(node + 0xBB);
        write_u8(node + 0xBB, flags & 0xFE);
    }
    let method = method_at(this + 0x78, 0x10);
    call1(method, (this + 0x70) as u32);
    1
}

/// Counts up the current record's value and copies it to every record with the same key.
///
/// # Original (untabled)
/// - Address: `0x806315B0` (`d_basesNP`), 460 bytes.
pub unsafe fn mark_record_806315b0(this: usize) {
    let mut number = read_u32(this + 0x298) as i32;
    let save = read_u32(0x8042_9F7C) as usize;
    if number >= 10 {
        number = number.wrapping_sub(10);
    }
    let group = read_u32(this + 0x29C);
    let mode = read_u32(0x8042_9F80);
    let index = (number as u32).wrapping_add(group.wrapping_mul(10));
    let offset = (index << 3) as usize;
    let mut record = save;
    if mode & 0x40 != 0 {
        let current = (save as u32).wrapping_add(offset as u32) as usize;
        write_u32(current + 0x404, 4);
        let key_0 = read_u8(current + 0x400);
        let key_1 = read_u8(current + 0x401);
        for _ in 0..22 {
            for slot in 0..5usize {
                let base = record + slot * 8;
                if key_0 == read_u8(base + 0x400) && key_1 == read_u8(base + 0x401) {
                    write_u32(base + 0x404, 4);
                }
            }
            record += 40;
        }
    } else {
        let current = (save as u32).wrapping_add(offset as u32) as usize;
        let value = read_u32(current + 0x774).wrapping_add(1);
        write_u32(current + 0x774, value);
        let key_0 = read_u8(current + 0x770);
        let key_1 = read_u8(current + 0x771);
        for _ in 0..22 {
            for slot in 0..5usize {
                let base = record + slot * 8;
                if key_0 == read_u8(base + 0x770) && key_1 == read_u8(base + 0x771) {
                    write_u32(base + 0x774, value);
                }
            }
            record += 40;
        }
    }
    write_u8(this + 0x293, 0);
    write_u8(this + 0x7C, 12);
}

/// Waits for its resources, binds them to the parts and sets the screen up.
///
/// # Original (untabled)
/// - Address: `0x80632310` (`d_basesNP`), 832 bytes.
pub unsafe fn create_80632310(this: usize) -> u32 {
    let names = platform::rel(0x807D_DA60usize);
    if read_u8(this + 0x67C) != 0 {
        return 1;
    }
    for index in 0..4usize {
        let base = this + index * 4;
        for offset in [0xA4usize, 0x74, 0x84, 0x94] {
            if read_u32(base + offset) == 0 {
                return 0;
            }
        }
    }
    // (done flag, resource, name, first part, field in the part)
    let bindings: [(usize, usize, usize, usize, usize); 4] = [
        (0x685, 0x330, 32, 0xA4, 0xF4),
        (0x681, 0xB4, 96, 0x74, 0x114),
        (0x682, 0x188, 152, 0x84, 0xF4),
        (0x683, 0x25C, 216, 0x94, 0xF4),
    ];
    for (flag, resource, name, first, field) in bindings {
        if read_u8(this + flag) == 0 {
            if call2(0x8000_6BE0, (this + resource) as u32, (names + name) as u32) == 0 {
                return 0;
            }
            for index in 0..4usize {
                let part = read_u32(this + first + index * 4) as usize;
                write_u32(part + field, (this + resource) as u32);
            }
            write_u8(this + flag, 1);
        }
    }
    let ready = call1(platform::rel(0x8063_2650usize), this as u32);
    if ready == 0 {
        return 0;
    }
    let sound = call1(0x800C_DC60, ready);
    write_u32(this + 0x6A4, 10);
    let node = read_u32(this + 0x638) as usize;
    write_u32(this + 0x6B4, 10);
    write_u32(this + 0x6A8, 10);
    write_u32(this + 0x6B8, 10);
    write_u32(this + 0x6AC, 10);
    write_u32(this + 0x6BC, 10);
    write_u32(this + 0x6B0, 10);
    write_u32(this + 0x6C0, 10);
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, (flags & 0xFE) | 1);
    let node = read_u32(this + 0x63C) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, (flags & 0xFE) | 1);
    let node = read_u32(this + 0x640) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, flags & 0xFE);
    if read_u16(0x8042_8732) == 3 {
        let part = read_u32(this + 0x610);
        let result = call5(0x800C_9A60, part, sound, 2, 14, 0);
        if call1(0x800B_54B0, result) & 0xFF == 0 {
            let node = read_u32(this + 0x638) as usize;
            let flags = read_u8(node + 0xBB);
            write_u8(node + 0xBB, flags & 0xFE);
            let node = read_u32(this + 0x63C) as usize;
            let flags = read_u8(node + 0xBB);
            write_u8(node + 0xBB, flags & 0xFE);
            let node = read_u32(this + 0x640) as usize;
            let flags = read_u8(node + 0xBB);
            write_u8(node + 0xBB, (flags & 0xFE) | 1);
        }
    } else {
        let part = read_u32(this + 0x610);
        call5(0x800C_9A60, part, sound, 2, 29, 0);
    }
    write_u32(this + 0x68C, 0);
    let node = read_u32(this + 0x5D8) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, flags & 0xFE);
    write_u8(this + 0x67C, 1);
    write_u8(this + 0x67E, 0);
    write_u8(this + 0x67F, 0);
    write_u8(this + 0x680, 0);
    write_u32(this + 0x6C4, 4);
    call1(0x800C_9500, (this + 0x404) as u32);
    1
}

/// Sets `+0x299` on each of the other entries, then continues at `0x806333D0`.
///
/// # Original (untabled)
/// - Address: `0x80633E50` (`d_basesNP`), 56 bytes.
pub unsafe fn flag_entries_80633e50(this: usize) -> u32 {
    write_u8(this + 0x680, 1);
    let mut index = 1u32;
    while (index as i32) < read_u32(this + 0x6C4) as i32 {
        let entry = read_u32(this + 0x74 + index as usize * 4) as usize;
        index = index.wrapping_add(1);
        write_u8(entry + 0x299, 1);
    }
    call1(platform::rel(0x8063_33D0usize), this as u32)
}

/// Sets `+0x295` and `+0x299` on each of the other entries.
///
/// # Original (untabled)
/// - Address: `0x80634050` (`d_basesNP`), 64 bytes.
pub unsafe fn flag_entries_80634050(this: usize) {
    write_u8(this + 0x680, 1);
    let mut index = 1u32;
    while (index as i32) < read_u32(this + 0x6C4) as i32 {
        let slot = this + 0x74 + index as usize * 4;
        let entry = read_u32(slot) as usize;
        index = index.wrapping_add(1);
        write_u8(entry + 0x295, 1);
        let entry = read_u32(slot) as usize;
        write_u8(entry + 0x299, 1);
    }
}

/// Creates its model and animations once resources are ready.
///
/// # Original (untabled)
/// - Address: `0x80640060` (`d_basesNP`), 288 bytes.
pub unsafe fn create_80640060(this: usize) -> u32 {
    if read_u8(this + 0x27C) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8064_0180usize), this as u32) == 0 {
        return 0;
    }
    call1(platform::rel(0x8064_0240usize), this as u32);
    call3(0x800C_93D0, (this + 0x74) as u32, 8, 0);
    call1(0x800C_9560, (this + 0x74) as u32);
    let method = method_at(this + 0x7C, 0x10);
    call1(method, (this + 0x74) as u32);
    call1(0x800C_9500, (this + 0x74) as u32);
    write_u8(this + 0x80, 1);
    let node = read_u32(this + 0x20C) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, (flags & 0xFE) | 1);
    for animation in 1..=7u32 {
        call2(0x800C_9380, (this + 0x74) as u32, animation);
    }
    let values = platform::rel(0x807C_8164usize);
    for index in 0..7usize {
        let table = read_u32(this + 0x1F8);
        let value = read_f32(values + index * 4);
        let object = read_u32(table.wrapping_add(index as u32 * 40) as usize + 0x28);
        let set = platform::guest_fn!(0x8016_37E0, fn(u32, f32));
        set(object, value);
    }
    write_u8(this + 0x27C, 1);
    1
}

/// Fills the seven floats at `0x80827690` the first time it runs.
///
/// # Original (untabled)
/// - Address: `0x806403E0` (`d_basesNP`), 100 bytes.
pub unsafe fn init_floats_806403e0() {
    let source = platform::rel(0x807C_8148usize);
    if read_u8(platform::rel(0x8082_76ACusize)) as i8 != 0 {
        return;
    }
    let value_0 = read_f32(source);
    let value_1 = read_f32(source + 0x4);
    let value_2 = read_f32(source + 0x8);
    let value_3 = read_f32(source + 0xC);
    let value_4 = read_f32(source + 0x10);
    let value_5 = read_f32(source + 0x14);
    let value_6 = read_f32(source + 0x18);
    let target = platform::rel(0x8082_7690usize);
    write_f32(target, value_0);
    write_f32(target + 0x4, value_1);
    write_f32(target + 0x8, value_2);
    write_f32(target + 0xC, value_3);
    write_f32(target + 0x10, value_4);
    write_f32(target + 0x14, value_5);
    write_f32(target + 0x18, value_6);
    write_u8(platform::rel(0x8082_76ACusize), 1);
}

/// Creates its layout once resources are ready and sets the number shown.
///
/// # Original (untabled)
/// - Address: `0x80640710` (`d_basesNP`), 380 bytes.
pub unsafe fn create_80640710(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    if read_u8(this + 0x278) != 0 {
        return 1;
    }
    if call1(platform::rel(0x8064_0890usize), this as u32) == 0 {
        return 0;
    }
    let manager = read_u32(0x8042_A040);
    let course = call2(0x800E_0380, manager, -1i32 as u32);
    let count = call1(0x800C_E140, course) & 0xFFFF;
    write_u32(this + 0x2A8, count);
    let part = read_u32(this + 0x258);
    let result = call4(0x800B_3B60, (this + 0x2A8) as u32, platform::rel(0x807E_1A60u32), part, 1);
    let which = call1(0x800B_54B0, result);
    let scale = if which & 0xFF == 1 {
        read_f32(platform::rel(0x807C_8210usize))
    } else {
        read_f32(platform::rel(0x807C_8214usize))
    };
    write_f32(stack, scale);
    write_f32(stack + 4, scale);
    let node = read_u32(this + 0x270) as usize;
    let scale_x = read_f32(stack);
    write_f32(node + 0x44, scale_x);
    let scale_y = read_f32(stack + 4);
    write_f32(node + 0x48, scale_y);
    let node = read_u32(this + 0x274) as usize;
    write_f32(node + 0x44, scale_x);
    write_f32(node + 0x48, scale_y);
    write_u8(this + 0x278, 1);
    write_u8(this + 0x279, 0);
    write_u8(this + 0x27E, 0);
    write_u8(this + 0x27F, 0);
    write_u8(this + 0x280, 0);
    write_u8(this + 0x285, 0);
    write_u8(this + 0x286, 0);
    let total = call1(0x800C_E140, course) & 0xFFFF;
    write_u32(this + 0x2AC, total);
    write_u32(this + 0x2B0, 0);
    write_u8(this + 0x7C, 129);
    for index in 0..4u32 {
        call3(0x800C_93D0, (this + 0x70) as u32, index + 9, 0);
    }
    call1(0x800C_9560, (this + 0x70) as u32);
    let method = method_at(this + 0x78, 0x10);
    call1(method, (this + 0x70) as u32);
    let node = read_u32(this + 0x244) as usize;
    let flags = read_u8(node + 0xBB);
    write_u8(node + 0xBB, flags & 0xFE);
    1
}

/// Sets up the background for the course's type, or changes state if there is none.
///
/// # Original (untabled)
/// - Address: `0x80647690` (`d_basesNP`), 1216 bytes.
pub unsafe fn create_80647690(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let kind = read_u16(this + 8);
    let constants = platform::rel(0x807C_8448usize);
    let param = read_u32(this + 4);
    write_u32(this + 0x1A4D8, (param >> 11) & 1);
    write_u8(this + 0x38E, 0);
    let arg;
    match kind {
        596 => {
            write_u8(this + 0x1A4F9, 0);
            arg = 15u32;
            write_u8(this + 0x1A4FA, 1);
        }
        597 => {
            write_u8(this + 0x1A4F9, 1);
            arg = 255;
            write_u8(this + 0x1A4FA, 2);
        }
        598 => {
            write_u8(this + 0x1A4F9, 2);
            arg = 255;
            write_u8(this + 0x1A4FA, 3);
        }
        599 => {
            write_u8(this + 0x1A4F9, 4);
            arg = 255;
            write_u8(this + 0x1A4FA, 4);
            write_u32(this + 0x1A4E4, 1);
        }
        600 => {
            write_u8(this + 0x1A4F9, 0);
            arg = 50;
            write_u8(this + 0x1A4FA, 5);
            write_u32(this + 0x1A4D8, 1);
            write_u32(this + 0x1A4E4, 1);
        }
        601 => {
            write_u8(this + 0x1A4F9, 0);
            arg = 45;
            write_u8(this + 0x1A4FA, 6);
            write_u32(this + 0x1A4D8, 1);
            write_u32(this + 0x1A4E4, 1);
        }
        _ => {
            write_u8(this + 0x1A4F9, 0);
            arg = 15;
            write_u8(this + 0x1A4FA, 1);
        }
    }
    let world = param & 0x7F;
    write_u16(this + 0x1A4F4, ((param >> 7) & 1) as u16);
    if world != 0 {
        let date = read_u32(0x8042_A1C8) as usize;
        let table = read_u32(0x8042_9E98);
        let player = u32::from(read_u8(date + 0x120E));
        let mut entry = table.wrapping_add(player.wrapping_mul(944));
        if read_u32(entry as usize + 0x2C) == 0 {
            entry = 0;
        }
        if call3(0x8008_E890, entry, world, (stack + 16) as u32) == 0 {
            return 0;
        }
        write_u32(this + 0x1A4D0, 1);
        if !(read_u8(date + 0x120C) == 1 && read_u8(date + 0x120D) == 0x17 && read_u8(date + 0x120E) == 0) {
            let flags = read_u32(this + 0x120);
            write_u32(this + 0x120, flags | 2);
        }
        let x = read_f32(stack + 16);
        let mode = u32::from(read_u8(this + 0x1A4FA));
        write_f32(this + 0xAC, x);
        let y = read_f32(stack + 20);
        write_f32(this + 0xB0, y);
        let depth = if mode.wrapping_add(251) & 0xFF <= 1 {
            read_f32(constants + 0x28)
        } else if mode <= 1 {
            if (param >> 10) & 1 != 0 {
                read_f32(constants + 0x20)
            } else {
                read_f32(constants + 0x30)
            }
        } else if mode == 2 {
            if read_u8(date + 0x120C) == 7 && read_u8(date + 0x120D) == 5 && read_u8(date + 0x120E) == 0 {
                read_f32(constants + 0x20)
            } else {
                read_f32(constants + 0x24)
            }
        } else if mode == 4 {
            read_f32(constants + 0x2C)
        } else {
            read_f32(constants + 0x30)
        };
        write_f32(this + 0xB4, depth);
        let value_20 = read_f32(stack + 24);
        write_f32(this + 0x1A4C0, value_20);
        let special = read_u32(this + 0x1A4E4);
        let value_24 = read_f32(stack + 28);
        let pos_x = read_f32(this + 0xAC);
        let pos_y = read_f32(this + 0xB0);
        let pos_z = read_f32(this + 0xB4);
        let pos_y_again = read_f32(this + 0xB0);
        let base_height = read_f32(constants + 0x30);
        write_f32(this + 0x1A4C4, value_24);
        write_f32(this + 0x1A4A4, pos_x);
        write_f32(this + 0x1A4A8, pos_y);
        write_f32(this + 0x1A4AC, pos_z);
        write_f32(this + 0x1A49C, pos_y_again);
        write_f32(this + 0x1A4A0, base_height);
        if special == 0 {
            write_f32(stack + 32, pos_x);
            write_f32(stack + 36, pos_y);
            write_f32(stack + 40, pos_z);
            write_f32(stack + 44, value_20);
            write_f32(stack + 48, value_24);
            write_u8(stack + 57, 0);
            let layer = read_u8(this + 0x1A4F9);
            if layer == 0 {
                write_u8(stack + 56, 0);
            } else if layer == 1 {
                write_u8(stack + 56, 1);
            } else {
                write_u8(stack + 56, 2);
            }
            let manager = read_u32(0x8042_A100);
            let result = call2(0x800E_B5C0, manager, (stack + 32) as u32);
            write_u32(this + 0x1A4D4, result);
        }
        let value = read_f32(this + 0xAC);
        write_f32(stack, value);
        let value = read_f32(this + 0xB0);
        write_f32(stack + 4, value);
        let value = read_f32(this + 0xB4);
        write_f32(stack + 8, value);
        if read_u32(this + 0x1A4D8) == 0 {
            let height = read_f32(this + 0x1A4C4);
            let step = read_f32(constants + 0x34);
            write_f32(this + 0x1A4C4, fsubs(f64::from(height), f64::from(step)));
            let stack_y = read_f32(stack + 4);
            write_f32(stack + 4, fsubs(f64::from(stack_y), f64::from(step)));
            let width = read_f32(this + 0x1A4C0);
            let flag = read_u32(this + 0x1A4D0);
            let layer = u32::from(read_u8(this + 0x1A4F9));
            let setup = platform::guest_fn!(0x800E_BBE0, fn(u32, u32, u32, u32, f32));
            setup((this + 0x514) as u32, (this + 0xAC) as u32, flag, layer, width);
        }
        let width = read_f32(this + 0x1A4C0);
        let height = read_f32(this + 0x1A4C4);
        let mode = u32::from(read_u8(this + 0x1A4FA));
        let setup = platform::guest_fn!(0x800E_AA00, fn(u32, u32, u32, u32, f32, f32));
        setup((this + 0x3D0) as u32, stack as u32, arg, mode, width, height);
        if read_u8(this + 0x1A4F9) == 1 {
            let height = read_f32(this + 0x1A4C4);
            let half = read_f32(constants + 0x3C);
            let width = read_f32(this + 0x1A4C0);
            let half_height = (f64::from(half) * f64::from(height)) as f32;
            let offset = read_f32(constants + 0x38);
            let half_width = (f64::from(half) * f64::from(width)) as f32;
            write_f32(this + 0x318, width);
            let shifted = fadds(f64::from(offset), f64::from(height));
            write_f32(this + 0x320, half_width);
            write_f32(this + 0x324, -half_height);
            write_f32(this + 0x31C, shifted);
        } else {
            let height = read_f32(this + 0x1A4C4);
            let half = read_f32(constants + 0x3C);
            let width = read_f32(this + 0x1A4C0);
            let half_height = (f64::from(half) * f64::from(height)) as f32;
            write_f32(this + 0x318, width);
            let half_width = (f64::from(half) * f64::from(width)) as f32;
            write_f32(this + 0x31C, height);
            write_f32(this + 0x320, half_width);
            write_f32(this + 0x324, -half_height);
        }
    } else {
        let pos_x = read_f32(this + 0xAC);
        let pos_y = read_f32(this + 0xB0);
        let pos_z = read_f32(this + 0xB4);
        write_f32(this + 0x1A4A4, pos_x);
        write_f32(this + 0x1A4A8, pos_y);
        write_f32(this + 0x1A4AC, pos_z);
        write_u32(this + 0x1A4D0, 0);
        call1(platform::rel(0x8064_8060usize), this as u32);
    }
    match read_u8(this + 0x1A4F9) {
        0 => {
            call2(platform::rel(0x8064_8260usize), this as u32, param);
        }
        1 => {
            call2(platform::rel(0x8064_8300usize), this as u32, param);
        }
        2 => {
            call2(platform::rel(0x8064_83B0usize), this as u32, param);
        }
        _ => {
            let change = method_at(this + 0x394, 0x18);
            call2(change, (this + 0x394) as u32, platform::rel(0x8082_7D10u32));
        }
    }
    1
}

/// Per-frame update: runs the state, keeps the scroll height and updates the parts.
///
/// # Original (untabled)
/// - Address: `0x80647BC0` (`d_basesNP`), 172 bytes.
pub unsafe fn execute_80647bc0(this: usize) -> u32 {
    if read_u8(0x8042_9CFA) & 1 == 0 {
        let execute = method_at(this + 0x394, 0x10);
        call1(execute, (this + 0x394) as u32);
        if read_u32(this + 0x1A4D0) == 0 {
            let camera = read_u32(0x8042_9E00) as usize;
            let height = read_f32(this + 0x1A49C);
            let camera_height = read_f32(camera + 0x3C);
            let limit = read_f32(platform::rel(0x807C_8488usize));
            if fsubs(f64::from(height), f64::from(camera_height)) >= limit {
                write_f32(this + 0x1A49C, fsubs(f64::from(camera_height), f64::from(limit)));
            }
        }
        call1(0x800E_AA70, (this + 0x3D0) as u32);
    }
    if read_u32(this + 0x1A4D8) == 0 {
        call1(0x800E_CAE0, (this + 0x514) as u32);
    }
    1
}

/// Draws the background, unless the special course hides it at this scroll position.
///
/// # Original (untabled)
/// - Address: `0x80647C70` (`d_basesNP`), 376 bytes.
pub unsafe fn draw_80647c70(this: usize) -> u32 {
    let date = read_u32(0x8042_A1C8) as usize;
    let stage = read_u32(0x8042_9DD0);
    if read_u8(date + 0x120C) == 1 && read_u8(date + 0x120D) == 0x17 && read_u8(date + 0x120E) == 0 {
        let area = read_u16(stage.wrapping_add(0x9_0000) as usize + 0x9C8) as i16;
        if area == 1 {
            let x = read_f32(this + 0xAC);
            if x > read_f32(platform::rel(0x807C_848Cusize)) {
                return 1;
            }
        } else if area == 2 {
            let x = read_f32(this + 0xAC);
            if x < read_f32(platform::rel(0x807C_848Cusize)) {
                return 1;
            }
            if x > read_f32(platform::rel(0x807C_8490usize)) {
                return 1;
            }
        } else if area == 3 {
            let x = read_f32(this + 0xAC);
            if x < read_f32(platform::rel(0x807C_8490usize)) {
                return 1;
            }
        }
    }
    if read_u32(this + 0x1A4D8) == 0 {
        call1(0x800E_DE10, (this + 0x514) as u32);
    }
    // For a mode above 6 the original passes on the caller's r30; 15 stands in.
    let priority = match read_u8(this + 0x1A4FA) {
        2..=4 => 255u32,
        5 => 50,
        6 => 45,
        _ => 15,
    };
    call2(0x800E_AB20, (this + 0x3D0) as u32, priority);
    1
}

/// Callback that turns the node named at `0x807E397C` by an angle taken from the owner.
///
/// # Original (untabled)
/// - Address: `0x8064A520` (`d_basesNP`), 196 bytes.
pub unsafe fn rotate_node_8064a520(this: usize, _arg4: u32, node: u32, resource: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, resource, _arg4);
    let name_offset = read_u32(data as usize + 8);
    let name = if name_offset != 0 { data.wrapping_add(name_offset) } else { 0 };
    let compared = call2(0x802E_1AB4, name, platform::rel(0x807E_397Cu32));
    if compared != 0 {
        return compared;
    }
    call2(0x8024_1710, node, stack as u32);
    let owner = read_u32(this + 4) as usize;
    write_u32(stack + 16, 0x4330_0000);
    let angle = read_u16(owner + 0x758) as i16;
    let bias = read_f64(platform::rel(0x807C_8580usize));
    let rotation = read_f32(stack + 8);
    let turned = (-i32::from(angle)).wrapping_mul(90) / 16384;
    write_u32(stack + 20, turned as u32 ^ 0x8000_0000);
    let turned = fsubs(read_f64(stack + 16), bias);
    write_f32(stack + 8, fadds(f64::from(rotation), f64::from(turned)));
    call2(0x8024_1AA0, node, stack as u32)
}

/// Changes the sub state when the item count differs from the stored one.
///
/// # Original (untabled)
/// - Address: `0x8064D9B0` (`d_basesNP`), 96 bytes.
pub unsafe fn check_count_8064d9b0(this: usize) -> u32 {
    let array = read_u32(this + 0x410);
    let result = call2(0x802D_CB10, array, platform::rel(0x8060_1D10u32));
    let count = call1(0x8016_A5D0, result);
    if read_u32(this + 0x3E4) != count {
        let method = method_at(this + 0x3F0, 0x10);
        call1(method, (this + 0x3F0) as u32);
    }
    1
}

/// Collision callback: reacts to whatever touched the block.
///
/// # Original (untabled)
/// - Address: `0x80653EA0` (`d_basesNP`), 924 bytes.
pub unsafe fn hit_callback_80653ea0(this: usize, other: usize) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let actor = read_u32(other + 4) as usize;
    let owner = read_u32(this + 4) as usize;
    let constants = platform::rel(0x807C_87E8usize);
    if read_u8(actor + 0x38C) == 1 {
        let method = method_at(actor + 0x60, 0x6C);
        let player = call1(method, actor as u32);
        let attack = read_u8(other + 0x2D);
        let player_no = i32::from(read_u8(player as usize) as i8);
        let owner_no = i32::from(read_u8(owner + 0x38D) as i8);
        if attack == 7 && call1(0x8005_6BD0, actor as u32) == 0 {
            call1(platform::rel(0x8065_4700usize), owner as u32);
            let flags = read_u8(this + 0xA1);
            write_u8(this + 0xA1, flags | 2);
            return;
        }
        if (player_no as u32) >= 4 {
            return;
        }
        let slot = (owner as u32).wrapping_add(player_no as u32) as usize;
        if read_u8(slot + 0x6A4) != 0 {
            return;
        }
        write_u8(slot + 0x6A4, 5);
        let mut kind = 0;
        let method = method_at(actor + 0x60, 0xE0);
        if call1(method, actor as u32) != 0 {
            if read_u8(owner + 0x6A8) != 0 {
                kind = 1;
            }
        } else if read_u32(actor + 0x1090) == 3 {
            if call2(0x8005_6CF0, actor as u32, 28) != 0 {
                kind = 1;
            } else if call2(platform::rel(0x8065_3CE0usize), this as u32, other as u32) != 0 {
                if call1(0x8005_6BD0, actor as u32) != 0 {
                    kind = 2;
                } else {
                    kind = 1;
                }
            }
        } else if call2(platform::rel(0x8065_3CE0usize), this as u32, other as u32) != 0 {
            kind = 1;
        }
        if kind != 0 {
            let speed;
            if kind == 2 {
                call1(platform::rel(0x8065_3BC0usize), owner as u32);
                let base = read_f32(constants + 0x70);
                let global = read_f32(0x8042_A310);
                let factor = read_f32(constants + 0x74);
                let sum = fadds(f64::from(base), f64::from(global));
                speed = (f64::from(sum) * f64::from(factor)) as f32;
            } else {
                call1(platform::rel(0x8065_3B60usize), owner as u32);
                let base = read_f32(constants + 0x70);
                let global = read_f32(0x8042_A310);
                speed = fadds(f64::from(base), f64::from(global));
            }
            let vtable = read_u32(actor + 0x60) as usize;
            let other_speed = read_f32(actor + 0x10C);
            let method = read_u32(vtable + 0x3FC) as usize;
            let bounce = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32));
            bounce(actor as u32, 1, 0, 2, speed, other_speed);
            return;
        }
        if (owner_no as u32) < 4 && owner_no == player_no {
            let side = read_u8(owner + 0x348);
            let x = read_f32(this + 0x50);
            let pushed = if side != 0 {
                x <= read_f32(constants + 0x68)
            } else {
                x >= read_f32(constants + 0x68)
            };
            if pushed {
                let method = method_at(actor + 0x60, 0x3F4);
                call3(method, actor as u32, owner as u32, 5);
                return;
            }
        }
        let method = method_at(actor + 0x60, 0x3F4);
        call3(method, actor as u32, owner as u32, 0);
        call1(platform::rel(0x8065_4700usize), owner as u32);
        return;
    }
    let profile = read_u16(actor + 8);
    if profile == 0x1A2 {
        let get = method_at(actor + 0x394, 0x28);
        let current = call1(get, (actor + 0x394) as u32);
        let compare = method_at(current as usize, 0x14);
        if call2(compare, current, platform::rel(0x8082_8780u32)) == 0 {
            call1(platform::rel(0x8065_4700usize), owner as u32);
        }
    } else if profile == 0x176 {
        if read_u32(actor + 4) & 1 == 1 {
            call1(platform::rel(0x8065_4700usize), owner as u32);
        }
    } else {
        let attack = read_u8(other + 0x2D);
        if attack == 1 {
            let sound_manager = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, (stack + 8) as u32, (owner + 172) as u32);
            call4(0x8019_8C30, sound_manager, 614, (stack + 8) as u32, 0);
            let flags = read_u8(this + 0xA1);
            write_u8(this + 0xA1, flags | 2);
        } else if attack == 2 {
            let sound_manager = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (owner + 172) as u32);
            call4(0x8019_8C30, sound_manager, 617, stack as u32, 0);
            let y = read_f32(actor + 0xB0);
            let x = read_f32(actor + 0xAC);
            let z = read_f32(constants + 0x78);
            write_f32(stack + 16, x);
            write_f32(stack + 20, y);
            write_f32(stack + 24, z);
            call1(0x8009_43B0, (stack + 16) as u32);
            let flags = read_u8(this + 0xA1);
            write_u8(this + 0xA1, flags | 2);
        }
    }
}

/// State machine of the sequence at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x8065A9C0` (`d_basesNP`), 672 bytes.
pub unsafe fn run_sequence_8065a9c0(this: usize) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    match read_u32(this + 0x360) {
        1 => {
            let manager = read_u32(0x8042_9C94);
            if call2(0x8005_CCD0, manager, 0) != 0 {
                let step = read_u32(this + 0x360);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        2 => {
            let manager = read_u32(0x8042_9C94);
            if call1(0x8005_CDD0, manager) != 0 {
                let step = read_u32(this + 0x360);
                write_u32(this + 0x3D0, 0);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        3 => {
            if (read_u32(this + 0x3D0) as i32) < 30 {
                return;
            }
            let first = platform::guest_fn!(0x800B_30E0, fn() -> f32);
            let x = first();
            let second = platform::guest_fn!(0x800B_30C0, fn() -> f32);
            let y = second();
            write_f32(stack, y);
            let z = read_f32(platform::rel(0x807C_8AC8usize));
            write_f32(stack + 4, x);
            write_f32(stack + 8, z);
            let actor = call5(0x8006_4610, 30, 0, stack as u32, 0, 0);
            let method = method_at(actor as usize + 0x60, 0xD4);
            call2(method, actor, platform::rel(0x8082_BD44u32));
            for index in 0..4u32 {
                if player_active(index) {
                    let player = call1(0x8005_F900, index);
                    call2(0x8005_2170, player, 147);
                }
            }
            let flags = read_u32(actor as usize + 0x120);
            write_u32(actor as usize + 0x120, flags | 8);
            write_u32(actor as usize + 0x380, 3);
            let step = read_u32(this + 0x360);
            write_u32(this + 0x360, step.wrapping_add(1));
        }
        4 => {
            let actor = call2(0x8016_2D50, 30, 0);
            if call1(platform::rel(0x806A_BBC0usize), actor) != 0 {
                let flags = read_u32(actor as usize + 0x120);
                write_u32(actor as usize + 0x120, flags & !8);
                call1(0x8016_2510, actor);
                let id = read_u32(this + 0x3D8);
                let target = call1(0x8016_2D00, id);
                let method = method_at(target as usize + 0x60, 0xD4);
                call2(method, target, 0x8035_8704);
                let step = read_u32(this + 0x360);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        5 => {
            let id = read_u32(this + 0x3D8);
            let target = call1(0x8016_2D00, id);
            if !state_is(target as usize, 0x8035_8704) {
                let method = method_at(this + 0x60, 0x118);
                call1(method, this as u32);
                let step = read_u32(this + 0x360);
                write_u32(this + 0x3D0, 0);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        6 => {
            if (read_u32(this + 0x3D0) as i32) < 0 {
                return;
            }
            let manager = read_u32(0x8042_9C94);
            call2(0x8005_CA50, manager, 1);
            let global = read_u32(0x8042_9F10) as usize;
            write_u32(global + 0x15C, 0);
            change_state(this, 0x8035_26F0);
        }
        _ => {}
    }
}

/// Resets the players and sends the message actor its closing state.
///
/// # Original (untabled)
/// - Address: `0x8065E5B0` (`d_basesNP`), 180 bytes.
pub unsafe fn finish_demo_8065e5b0(this: usize) {
    for index in 0..4u32 {
        if player_active(index) {
            let player = call1(0x8005_F900, index);
            call2(0x8005_1F30, player, 0);
            call1(0x8005_1FD0, player);
        }
    }
    let actor = call2(0x8016_2D50, 33, 0);
    let method = method_at(actor as usize + 0x60, 0xD4);
    call2(method, actor, platform::rel(0x8082_9684u32));
    let sound_manager = read_u32(0x8042_A4A8);
    call2(0x8019_BD20, sound_manager, 1);
    write_u32(this + 0x3E0, 0);
}

/// Update of a demo with three steps, kept in `+0x3E0`.
///
/// # Original (untabled)
/// - Address: `0x8065E670` (`d_basesNP`), 576 bytes.
pub unsafe fn run_demo_8065e670(this: usize) {
    let work = platform::rel(0x807E_6EC0usize);
    let skip = read_u8(work + 0x420) != 0;
    call1(platform::rel(0x8065_C100usize), this as u32);
    call1(platform::rel(0x8065_C260usize), this as u32);
    let step = read_u32(this + 0x3E0);
    if step == 0 {
        let actor = call2(0x8016_2D50, 33, 0);
        if !state_is(actor as usize, platform::rel(0x8082_9644u32)) && !skip {
            return;
        }
        let mut found = call2(0x8016_2DB0, 2, 0);
        while found != 0 {
            if read_u16(found as usize + 8) == 0x114 {
                call1(0x8016_2510, found);
            }
            found = call2(0x8016_2DB0, 2, found);
        }
        write_u32(this + 0x3D0, -1i32 as u32);
        write_u32(this + 0x3E0, 1);
    } else if step == 1 {
        let timer = read_u32(this + 0x3D0) as i32;
        let wait = read_u32(work + 0x41C) as i32;
        if timer < wait {
            return;
        }
        let actor = call2(0x8016_2D50, 257, 0);
        let method = method_at(actor as usize + 0x60, 0xD4);
        call2(method, actor, platform::rel(0x80C6_EC0Cu32));
        let flags = read_u32(actor as usize + 0x120);
        write_u32(actor as usize + 0x120, flags | 8);
        write_u32(actor as usize + 0x380, 2);
        for index in 0..4u32 {
            if player_active(index) {
                let player = call1(0x8005_F900, index);
                call2(0x8005_2170, player, 147);
            }
        }
        let sound_manager = read_u32(0x8042_A4A8);
        call2(0x8019_BC50, sound_manager, 1);
        write_u32(this + 0x3E0, 2);
    } else if step == 2 {
        let actor = call2(0x8016_2D50, 257, 0) as usize;
        let ready = state_is(actor, platform::rel(0x80C6_EC0Cu32)) && (read_u32(actor + 0x778) as i32) < 1;
        if !ready || skip {
            change_state(this, platform::rel(0x8082_8D9Cu32));
        }
    }
}

/// Second step of a demo: moves the players along and ends it once the boss is far enough.
///
/// # Original (untabled)
/// - Address: `0x8065E920` (`d_basesNP`), 1064 bytes.
pub unsafe fn run_demo_8065e920(this: usize) {
    let work = platform::rel(0x807E_6EC0usize);
    let follow = read_u8(work + 0x421) != 0;
    call1(platform::rel(0x8065_C100usize), this as u32);
    call1(platform::rel(0x8065_C260usize), this as u32);
    if read_u32(this + 0x3E0) != 1 {
        return;
    }
    let boss = call2(0x8016_2D50, 75, 0) as usize;
    if boss == 0 {
        return;
    }
    if follow {
        for index in 0..4u32 {
            if player_active(index) {
                let player = call1(0x8005_F900, index) as usize;
                let x = read_f32(boss + 0xAC);
                write_f32(player + 0xAC, x);
            }
        }
    }
    if !(state_is(boss, platform::rel(0x80B7_2EA8u32))
        || state_is(boss, platform::rel(0x80B7_2EE8u32))
        || state_is(boss, platform::rel(0x80B7_2FE8u32)))
    {
        return;
    }
    let player_no = read_u8(boss + 0x8A8) as i8 as i32 as u32;
    if player_no <= 3 {
        let player = call1(0x8005_F900, player_no);
        call1(0x8005_1E70, player);
        call2(0x8005_6C70, player, 115);
        let other = call2(0x8016_2D50, 257, 0) as usize;
        let state_a = platform::rel(0x80C6_EE0Cu32);
        let state_b = platform::rel(0x80C6_EF4Cu32);
        let state_c = platform::rel(0x80C6_EF8Cu32);
        let count = || read_u32(other + 0x778) as i32;
        if !((state_is(other, state_a) && count() < 4)
            || (state_is(other, state_b) && count() < 3)
            || (state_is(other, state_c) && count() < 3))
            && !((state_is(other, state_a) && count() >= 4)
                || (state_is(other, state_b) && count() >= 3)
                || (state_is(other, state_c) && count() >= 3))
        {
            let manager = read_u32(0x8042_9FB0);
            call2(0x800C_EA20, manager, player_no);
        }
    }
    change_state(this, platform::rel(0x8082_8DDCu32));
}

/// Ends the demo: plays the closing sound and resets the demo steps.
///
/// # Original (untabled)
/// - Address: `0x8065ED60` (`d_basesNP`), 816 bytes.
pub unsafe fn end_demo_8065ed60(this: usize) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let sound_manager = read_u32(0x8042_A4A8);
    call2(0x8019_BD20, sound_manager, 1);
    let other = call2(0x8016_2D50, 257, 0) as usize;
    let state_a = platform::rel(0x80C6_EE0Cu32);
    let state_b = platform::rel(0x80C6_EF4Cu32);
    let state_c = platform::rel(0x80C6_EF8Cu32);
    let count = || read_u32(other + 0x778) as i32;
    if !((state_is(other, state_a) && count() < 4)
        || (state_is(other, state_b) && count() < 3)
        || (state_is(other, state_c) && count() < 3))
        && !((state_is(other, state_a) && count() >= 4)
            || (state_is(other, state_b) && count() >= 3)
            || (state_is(other, state_c) && count() >= 3))
    {
        let method = method_at(other + 0x60, 0xD4);
        call2(method, other as u32, platform::rel(0x80C6_EDCCu32));
    }
    let first = platform::guest_fn!(0x800B_30E0, fn() -> f32);
    let x = first();
    let second = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let y = second();
    write_f32(stack + 8, y);
    let manager = read_u32(0x8042_9D60);
    write_f32(stack + 12, x);
    call2(0x8006_A3F0, stack as u32, (stack + 8) as u32);
    call4(0x8019_8C30, manager, 1488, stack as u32, 0);
    let global = read_u32(0x8042_9D40);
    call2(0x8006_6A40, global, 0);
    let global = read_u32(0x8042_A070) as usize;
    write_u8(global + 0xC, 1);
    write_u32(this + 0x3D0, -1i32 as u32);
    write_u32(this + 0x3E0, 0);
}

/// Starts the demo: releases the boss and poses the players.
///
/// # Original (untabled)
/// - Address: `0x8065F790` (`d_basesNP`), 384 bytes.
pub unsafe fn start_demo_8065f790(this: usize) {
    let actor = call2(0x8016_2D50, 257, 0) as usize;
    let flags = read_u32(actor + 0x120);
    write_u32(actor + 0x120, flags & !8);
    let manager = read_u32(0x8042_9C94);
    call1(0x8005_C930, manager);
    let global = read_u32(0x8042_9F10) as usize;
    write_u32(global + 0x15C, 1);
    for index in 0..4u32 {
        if player_active(index) {
            let player = call1(0x8005_F900, index);
            call2(0x8005_6CB0, player, 95);
        }
    }
    let work = platform::rel(0x807E_6EC0usize);
    if read_u8(work + 0x431) != 0 {
        let mut players = 0i32;
        let active = u32::from(read_u8(0x8042_9CA8));
        for index in 0..4u32 {
            if active & (1 << index) != 0 {
                players += 1;
            }
        }
        if players > 1 {
            for index in 0..4u32 {
                if player_active(index) {
                    let player = call1(0x8005_F900, index);
                    call2(0x8005_2170, player, 0);
                    call2(0x8005_6C70, player, 36);
                }
            }
        }
    }
    let sound_manager = read_u32(0x8042_A4A8);
    call2(0x8019_C250, sound_manager, 3);
    write_u32(this + 0x3D0, -1i32 as u32);
    write_u32(this + 0x3E0, 0);
}

/// The auto-scrolling demo: four steps kept in `+0x3E0`, driving the camera and water height.
///
/// # Original (untabled)
/// - Address: `0x80660350` (`d_basesNP`), 2724 bytes.
pub unsafe fn run_demo_80660350(this: usize) {
    // The original's frame of 0xF0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 58]);
    let stack = locals.as_mut_ptr() as usize;
    let work = platform::rel(0x807E_6EC0usize);
    let names = platform::rel(0x807E_6E28usize);
    let constants = platform::rel(0x807C_8AE8usize);
    let skip = read_u8(work + 0x4F4) != 0;
    call1(platform::rel(0x8065_C100usize), this as u32);
    call1(platform::rel(0x8065_C260usize), this as u32);
    let step = read_u32(this + 0x3E0);
    let scroll = this + 0x9C20;
    let scroll_arg = scroll as u32;

    let get_7f80 = platform::guest_fn!(0x800E_7F80, fn(u32) -> f32);
    let get_7ee0 = platform::guest_fn!(0x800E_7EE0, fn(u32) -> f32);
    let get_7e30 = platform::guest_fn!(0x800E_7E30, fn(u32) -> f32);
    let get_7e40 = platform::guest_fn!(0x800E_7E40, fn(u32) -> f32);
    let get_80d0 = platform::guest_fn!(0x800E_80D0, fn(u32) -> f32);
    let set_7ed0 = platform::guest_fn!(0x800E_7ED0, fn(u32, f32));
    let set_8010 = platform::guest_fn!(0x800E_8010, fn(u32, f32));
    let set_80c0 = platform::guest_fn!(0x800E_80C0, fn(u32, f32));
    let set_7e50 = platform::guest_fn!(0x800E_7E50, fn(u32, f32, f32));
    let set_7f90 = platform::guest_fn!(0x800E_7F90, fn(u32, f32, f32));
    let set_8030 = platform::guest_fn!(0x800E_8030, fn(u32, f32, f32));
    let approach = platform::guest_fn!(platform::rel(0x8066_0E00usize), fn(u32, u32, f32) -> f32);
    let sound_value = platform::guest_fn!(platform::rel(0x8065_E460usize), fn(u32, u32, f32) -> u32);

    if step == 0 {
        let floor = read_f32(constants);
        let other = call2(0x8016_2D50, 257, 0) as usize;
        let x = read_f32(other + 0xAC);
        let offset = read_f32(work + 0x4D0);
        let mut target = fadds(f64::from(x), f64::from(offset));
        if !(floor < target) {
            target = floor;
        }
        let margin = read_f32(work + 0x49C);
        let rate = read_f32(work + 0x4C8);
        let value = get_7f80(scroll_arg);
        if !(value < target) {
            target = value;
        }
        set_7e50(scroll_arg, fadds(f64::from(target), f64::from(margin)), rate);
        let value = get_7f80(scroll_arg);
        let goal = fadds(f64::from(margin), f64::from(value));
        if get_7ee0(scroll_arg) >= goal {
            call1(0x800E_7F20, scroll_arg);
            set_8010(scroll_arg, margin);
            write_u32(this + 0x3E0, 1);
        }
    } else if step == 1 {
        let floor = read_f32(constants);
        let other = call2(0x8016_2D50, 257, 0) as usize;
        let x = read_f32(other + 0xAC);
        let offset = read_f32(work + 0x4D0);
        let mut target = fadds(f64::from(x), f64::from(offset));
        if !(floor < target) {
            target = floor;
        }
        let value = get_7f80(scroll_arg);
        if !(value < target) {
            target = value;
        }
        set_7ed0(scroll_arg, target);
        let boss = call2(0x8016_2D50, 484, 0) as usize;
        let own_x = read_f32(this + 0xAC);
        let reach = read_f32(work + 0x4AC);
        let line = fadds(f64::from(own_x), f64::from(reach));
        for index in 0..4u32 {
            if player_active(index) {
                let player = call1(0x8005_F900, index) as usize;
                if read_f32(player + 0xAC) >= line {
                    if boss != 0 && !state_is(boss, platform::rel(0x8082_D9A8u32)) {
                        change_state(boss, platform::rel(0x8082_D9A8u32));
                    }
                    break;
                }
            }
        }
        if skip {
            let lift = read_f32(constants + 0x40);
            let edge = read_f32(constants + 0x44);
            let inset = read_f32(constants + 0x48);
            for index in 0..4u32 {
                if player_active(index) {
                    let player = call1(0x8005_F900, index) as usize;
                    let own_y = read_f32(this + 0xB0);
                    let from_edge = fsubs(f64::from(line), f64::from(edge));
                    let player_z = read_f32(player + 0xB4);
                    let height = fadds(f64::from(lift), f64::from(own_y));
                    let speed = read_f32(constants + 0xC);
                    write_f32(stack + 12, from_edge);
                    let x = approach((player + 172) as u32, (stack + 12) as u32, speed);
                    write_f32(stack + 80, x);
                    write_f32(stack + 84, height);
                    write_f32(stack + 88, player_z);
                    let left = get_7e30(scroll_arg);
                    let width = get_7e40(scroll_arg);
                    let right = fadds(f64::from(width), f64::from(left));
                    let x = read_f32(stack + 80);
                    let limit = fsubs(f64::from(right), f64::from(edge));
                    if x < limit {
                        let x = read_f32(player + 0xAC);
                        write_f32(stack + 80, fadds(f64::from(inset), f64::from(x)));
                    }
                    let value = read_f32(stack + 80);
                    write_f32(player + 0xAC, value);
                    let value = read_f32(stack + 84);
                    write_f32(player + 0xB0, value);
                    let value = read_f32(stack + 88);
                    write_f32(player + 0xB4, value);
                }
            }
        }
        if boss != 0 && state_is(boss, platform::rel(0x8082_D9A8u32)) {
            let other = call2(0x8016_2D50, 257, 0);
            call1(platform::rel(0x80C2_3DA0usize), other);
            write_u8(this + 0x9CE4, 1);
            write_u32(this + 0x3D0, -1i32 as u32);
            write_u32(this + 0x3E0, 2);
        }
    } else if step == 2 {
        let frames = read_u32(work + 0x3DC);
        write_u32(stack + 96, 0x4330_0000);
        let bias = read_f64(constants + 0x10);
        write_u32(stack + 100, frames ^ 0x8000_0000);
        let speed = read_f32(constants + 0xC);
        let frames = fsubs(read_f64(stack + 96), bias);
        let ratio = (f64::from(speed) / f64::from(frames)) as f32;
        let volume = approach((this + 0x9CC4) as u32, (names + 56) as u32, ratio);
        write_f32(this + 0x9CC4, volume);
        let value = sound_value((names + 60) as u32, (names + 62) as u32, volume);
        let sound_manager = read_u32(0x8042_A4A8);
        call2(0x8019_C510, sound_manager, value as u16 as i16 as i32 as u32);
        let floor = read_f32(constants);
        let other = call2(0x8016_2D50, 257, 0) as usize;
        let x = read_f32(other + 0xAC);
        let offset = read_f32(work + 0x4D0);
        let mut target = fadds(f64::from(x), f64::from(offset));
        if !(floor < target) {
            target = floor;
        }
        let boss = call2(0x8016_2D50, 484, 0) as usize;
        if boss != 0 {
            let boss_x = read_f32(boss + 0xAC);
            let reach = read_f32(work + 0x4D8);
            write_f32(stack + 28, fadds(f64::from(boss_x), f64::from(reach)));
            let position = get_7ee0(scroll_arg);
            write_f32(stack + 8, position);
            let rate = read_f32(work + 0x4C8);
            let next = approach((stack + 8) as u32, (stack + 28) as u32, rate);
            write_f32(stack + 28, next);
            if target < next {
                target = next;
            }
        }
        let value = get_7f80(scroll_arg);
        if !(value < target) {
            target = value;
        }
        set_7ed0(scroll_arg, target);
        let rise = read_f32(work + 0x4F0);
        let rate = read_f32(work + 0x4C8);
        set_7f90(scroll_arg, rise, rate);
        let zero = read_f32(constants);
        let mut players = 0i32;
        let mut upper = zero;
        let mut lower = zero;
        for index in 0..4u32 {
            if player_active(index) {
                let player = call1(0x8005_F900, index);
                if players <= 0 {
                    call2(0x8006_CED0, (stack + 68) as u32, player);
                    lower = read_f32(stack + 72);
                    call2(0x8006_CED0, (stack + 56) as u32, player);
                    upper = read_f32(stack + 60);
                } else {
                    call2(0x8006_CED0, (stack + 44) as u32, player);
                    let value = read_f32(stack + 48);
                    if upper < value {
                        upper = value;
                    }
                    call2(0x8006_CED0, (stack + 32) as u32, player);
                    let value = read_f32(stack + 36);
                    if lower > value {
                        lower = value;
                    }
                }
                players += 1;
            }
        }
        let own_y = read_f32(this + 0xB0);
        let bottom_offset = read_f32(work + 0x4A8);
        let top_offset = read_f32(work + 0x490);
        let mut bottom = fadds(f64::from(own_y), f64::from(bottom_offset));
        let top = fadds(f64::from(own_y), f64::from(top_offset));
        write_f32(stack + 20, bottom);
        write_f32(stack + 24, top);
        if boss != 0 {
            let boss_y = read_f32(boss + 0xB0);
            let offset = read_f32(work + 0x4DC);
            bottom = fadds(f64::from(boss_y), f64::from(offset));
        }
        let mut goal = bottom;
        if players > 0 {
            let sum = fadds(f64::from(upper), f64::from(lower));
            let half = read_f32(constants + 4);
            let headroom = read_f32(work + 0x4B0);
            let middle = (f64::from(half) * f64::from(sum)) as f32;
            let mut view = fadds(f64::from(lower), f64::from(headroom));
            if !(middle > view) {
                view = middle;
            }
            let offset = read_f32(work + 0x4E0);
            goal = fadds(f64::from(view), f64::from(offset));
        }
        if goal > bottom && read_u8(this + 0x9CE4) != 0 {
            let rate = read_f32(work + 0x4B4);
            set_8030(scroll_arg, bottom, rate);
        } else {
            write_u8(this + 0x9CE4, 0);
            let limit = get_80d0(scroll_arg);
            let mut water = read_f32(stack + 20);
            if goal > limit {
                water = limit;
            } else if !(goal < water) {
                water = goal;
            }
            let value = get_80d0(scroll_arg);
            if !(value > bottom) {
                bottom = value;
            }
            let distance = fsubs(f64::from(bottom), f64::from(water));
            let factor = read_f32(work + 0x4EC);
            let maximum = read_f32(work + 0x4E8);
            let scaled = (f64::from(factor) * f64::from(distance)) as f32;
            let minimum = read_f32(work + 0x4E4);
            let speed = if scaled > maximum {
                maximum
            } else if scaled < minimum {
                minimum
            } else {
                scaled
            };
            set_8030(scroll_arg, water, speed);
        }
        let value = get_80d0(scroll_arg);
        write_f32(stack + 4, value);
        let clamp = platform::guest_fn!(platform::rel(0x8065_E4E0usize), fn(u32, u32, u32, f32) -> f32);
        let clamped = clamp((stack + 4) as u32, (stack + 24) as u32, (stack + 20) as u32, value);
        write_f32(this + 0x9CC8, clamped);
        let value = get_80d0(scroll_arg);
        let end = read_f32(stack + 20);
        if value <= end {
            let speed = read_f32(constants + 0xC);
            write_f32(this + 0x9CC8, speed);
            let end = read_f32(stack + 20);
            set_80c0(scroll_arg, end);
            write_u32(this + 0x3D0, -1i32 as u32);
            write_u32(this + 0x3E0, 3);
        }
    } else if step == 3 {
        let frames = read_u32(work + 0x3DC);
        write_u32(stack + 96, 0x4330_0000);
        let bias = read_f64(constants + 0x10);
        write_u32(stack + 100, frames ^ 0x8000_0000);
        let speed = read_f32(constants + 0xC);
        let frames = fsubs(read_f64(stack + 96), bias);
        let ratio = (f64::from(speed) / f64::from(frames)) as f32;
        let volume = approach((this + 0x9CC4) as u32, (names + 64) as u32, ratio);
        write_f32(this + 0x9CC4, volume);
        let value = sound_value((names + 68) as u32, (names + 70) as u32, volume);
        let sound_manager = read_u32(0x8042_A4A8);
        call2(0x8019_C510, sound_manager, value as u16 as i16 as i32 as u32);
        let floor = read_f32(constants);
        let other = call2(0x8016_2D50, 257, 0) as usize;
        let x = read_f32(other + 0xAC);
        let offset = read_f32(work + 0x4D0);
        let mut target = fadds(f64::from(x), f64::from(offset));
        if !(floor < target) {
            target = floor;
        }
        let boss = call2(0x8016_2D50, 484, 0) as usize;
        if boss != 0 {
            let boss_x = read_f32(boss + 0xAC);
            let reach = read_f32(work + 0x4D8);
            write_f32(stack + 16, fadds(f64::from(boss_x), f64::from(reach)));
            let position = get_7ee0(scroll_arg);
            write_f32(stack, position);
            let rate = read_f32(work + 0x4C8);
            let next = approach(stack as u32, (stack + 16) as u32, rate);
            write_f32(stack + 16, next);
            if target < next {
                target = next;
            }
        }
        let left = get_7e30(scroll_arg);
        let own_x = read_f32(this + 0xAC);
        let behind = fsubs(f64::from(own_x), f64::from(left));
        let offset = read_f32(work + 0x4D4);
        let mut wanted = fadds(f64::from(offset), f64::from(behind));
        let value = get_7f80(scroll_arg);
        if !(value < target) {
            target = value;
        }
        if !(target > wanted) {
            wanted = target;
        }
        set_7ed0(scroll_arg, wanted);
        let own_x = read_f32(this + 0xAC);
        let reach = read_f32(work + 0x4CC);
        let rate = read_f32(work + 0x4C8);
        let line = fadds(f64::from(own_x), f64::from(reach));
        let mut advance = read_f32(work + 0x49C);
        for index in 0..4u32 {
            if player_active(index) {
                let player = call1(0x8005_F900, index) as usize;
                if read_f32(player + 0xAC) > line {
                    advance = read_f32(constants);
                    break;
                }
            }
        }
        set_7f90(scroll_arg, advance, rate);
        let boss = call2(0x8016_2D50, 76, 0) as usize;
        if boss == 0 {
            return;
        }
        if !state_is(boss, platform::rel(0x80B7_2EA8u32))
            && !state_is(boss, platform::rel(0x80B7_2EE8u32))
            && !(read_u8(boss + 0x432) != 0 || read_u8(boss + 0x390) != 0)
        {
            return;
        }
        let player_no = read_u8(boss + 0x8A8) as i8 as i32 as u32;
        if player_no <= 3 {
            let player = call1(0x8005_F900, player_no);
            call1(0x8005_1E70, player);
            call2(0x8005_6C70, player, 115);
            let manager = read_u32(0x8042_9FB0);
            call2(0x800C_EA20, manager, player_no);
        }
        change_state(this, platform::rel(0x8082_8E9Cu32));
    }
}

/// Ends the scrolling demo: changes the state of the related actors and releases the scroll.
///
/// # Original (untabled)
/// - Address: `0x80660EB0` (`d_basesNP`), 448 bytes.
pub unsafe fn end_demo_80660eb0(this: usize) {
    let global = read_u32(0x8042_A008);
    call4(0x800D_8960, global, 3, 3, 0);
    let global = read_u32(0x8042_9D40);
    call2(0x8006_6A40, global, 0);
    let mut actor = call2(0x8016_2DB0, 2, 0);
    while actor != 0 {
        let object = actor as usize;
        let profile = read_u16(object + 8);
        if profile == 0x1C9 {
            if !state_is(object, platform::rel(0x8082_D8E8u32)) {
                change_state(object, platform::rel(0x8082_D8E8u32));
            }
        } else if profile == 0x1B0 && !state_is(object, platform::rel(0x8082_D710u32)) {
            change_state(object, platform::rel(0x8082_D710u32));
        }
        actor = call2(0x8016_2DB0, 2, actor);
    }
    let other = call2(0x8016_2D50, 257, 0);
    call1(platform::rel(0x80C2_3DB0usize), other);
    let global = read_u32(0x8042_9D88) as usize;
    write_u32(global + 0x20, 1);
    let flags = read_u32(other as usize + 0x120);
    write_u32(other as usize + 0x120, flags | 8);
    write_u32(other as usize + 0x380, 3);
    let sound_manager = read_u32(0x8042_A4A8);
    call2(0x8019_BD20, sound_manager, 1);
    let global = read_u32(0x8042_A070) as usize;
    write_u8(global + 0xC, 1);
    call1(0x8001_CD20, this as u32);
    write_u32(this + 0x3D0, -1i32 as u32);
    write_u32(this + 0x3E0, 0);
}

/// Sets up the positions of the falling objects and creates their effects.
///
/// # Original (untabled)
/// - Address: `0x80662A50` (`d_basesNP`), 736 bytes.
pub unsafe fn setup_80662a50(this: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let table = platform::rel(0x807E_78E8usize);
    let constants = platform::rel(0x807C_8B80usize);
    let spread = read_f32(constants + 0x68);
    let param = read_u32(this + 4);
    let scale = read_f32(constants + 0x64);
    let kind = param & 0xF;
    let step_base = read_f32(constants + 4);
    write_u32(this + 0x3E0, kind);
    let step = (f64::from(scale) * f64::from(step_base)) as f32;
    let x = read_f32(this + 0xAC);
    let row = kind as usize * 12;
    let width = read_f32(table + row);
    let entry = table + row;
    let height = read_f32(constants + 0x6C);
    let width = (f64::from(width) * f64::from(spread)) as f32;
    let y = read_f32(this + 0xB0);
    write_u32(stack + 16, 0x4330_0000);
    let bias = read_f64(constants + 0x80);
    let scaled_width = (f64::from(scale) * f64::from(width)) as f32;
    let span_base = read_f32(constants + 0x70);
    let left = fadds(f64::from(x), f64::from(scaled_width));
    let step_spread = (f64::from(step) * f64::from(spread)) as f32;
    write_f32(this + 0x3E4, left);
    write_f32(this + 0x3FC, left);
    let drop = read_f32(entry + 4);
    let drop = (f64::from(drop) * f64::from(spread)) as f32;
    write_f32(this + 0x404, height);
    let drop = (f64::from(scale) * f64::from(drop)) as f32;
    write_f32(this + 0x400, fsubs(f64::from(y), f64::from(drop)));
    let count = read_u32(0x8042_9CA0);
    let extent = read_f32(entry + 8);
    write_u32(stack + 20, count ^ 0x8000_0000);
    let extent = (f64::from(scale) * f64::from(extent)) as f32;
    let count = read_u32(0x8042_9CA0) as i32;
    let players = fsubs(read_f64(stack + 16), bias);
    let right = fadds(f64::from(left), f64::from(extent));
    let span = fadds(f64::from(span_base), f64::from(players));
    write_f32(this + 0x3E8, right);
    let share = (f64::from(step) / f64::from(span)) as f32;
    for index in 0..4i32 {
        let target = this + 0x3EC + index as usize * 4;
        if index < count {
            let end = read_f32(this + 0x3E8);
            write_u32(stack + 20, (index + 1) as u32 ^ 0x8000_0000);
            let shifted = fadds(f64::from(end), f64::from(step_spread));
            write_u32(stack + 16, 0x4330_0000);
            let number = fsubs(read_f64(stack + 16), bias);
            let back = (f64::from(share) * f64::from(number)) as f32;
            write_f32(target, fsubs(f64::from(shifted), f64::from(back)));
        } else {
            let value = read_f32(this + 0x3E4);
            write_f32(target, value);
        }
    }
    let height = read_f32(constants + 0x6C);
    write_u32(this + 0x408, 0);
    let position_y = read_f32(this + 0x400);
    write_u32(this + 0x40C, 0);
    let position_x = read_f32(this + 0x3FC);
    write_u32(this + 0x410, 0);
    let depth = read_f32(constants + 0x74);
    write_u32(this + 0x414, 0);
    write_f32(this + 0x418, height);
    write_f32(this + 0x41C, height);
    write_u32(this + 0x420, 0);
    write_u32(this + 0x424, 0);
    write_f32(stack, position_x);
    write_f32(stack + 4, position_y);
    write_f32(stack + 8, depth);
    let effect = call6(0x8006_4680, 312, this as u32, 0, stack as u32, 0, 0);
    let kind = read_u32(this + 0x3E0);
    write_u32(this + 0x420, effect);
    if kind == 3 {
        let stage = read_u32(0x8042_9DD0);
        let offset_scale = read_f32(constants + 0x38);
        let scale = read_f32(constants + 0x64);
        write_u8(stage.wrapping_add(0x9_0000) as usize + 0x114, 18);
        let offset = (f64::from(scale) * f64::from(offset_scale)) as f32;
        let stage = read_u32(0x8042_9DD0);
        let value = read_f32(this + 0x418);
        write_f32(stage.wrapping_add(0x9_0000) as usize + 0x110, value);
        let position = read_f32(stack);
        write_f32(stack, fadds(f64::from(position), f64::from(offset)));
        let effect = call6(0x8006_4680, 313, this as u32, 0, stack as u32, 0, 0);
        write_u32(this + 0x424, effect);
        let first = read_u32(this + 0x420) as usize;
        let x = read_f32(effect as usize + 0xAC);
        write_f32(first + 0x858, x);
        let depth = read_f32(constants + 0x6C);
        write_f32(stack + 8, depth);
        let lower = read_f32(constants + 0x78);
        let position_y = read_f32(this + 0x400);
        write_f32(stack + 4, fsubs(f64::from(position_y), f64::from(lower)));
        call6(0x8006_4680, 314, this as u32, 0, stack as u32, 0, 0);
    }
    let zero = read_f32(constants + 0x6C);
    let initial = read_f32(constants + 0x7C);
    write_f32(this + 0x428, initial);
    write_u8(this + 0x438, 0);
    write_f32(this + 0x42C, initial);
    write_u8(this + 0x439, 0);
    write_f32(this + 0x430, initial);
    write_u8(this + 0x43A, 0);
    write_f32(this + 0x434, initial);
    write_u8(this + 0x43B, 0);
    write_u32(this + 0x470, 0);
    write_f32(this + 0x474, zero);
    write_f32(this + 0x478, zero);
    write_f32(this + 0x47C, zero);
    write_f32(this + 0x480, zero);
    write_f32(this + 0x484, zero);
}

/// Starts the scroll for this stage and picks the first step.
///
/// # Original (untabled)
/// - Address: `0x80663EF0` (`d_basesNP`), 276 bytes.
pub unsafe fn start_scroll_80663ef0(this: usize) {
    let constants = platform::rel(0x807C_8B80usize);
    let number = call1(0x8006_01E0, 0);
    let player = call1(0x8005_F900, number);
    write_u32(this + 0x470, player);
    let kind = read_u32(this + 0x3E0);
    let camera = read_u32(0x8042_9E00) as usize;
    let height = read_f32(camera + 0x3C);
    write_f32(this + 0x480, height);
    write_f32(this + 0x47C, height);
    let is_multiplayer = platform::guest_fn!(platform::rel(0x8066_3290usize), fn() -> u32);
    let speed;
    if kind == 2 {
        if is_multiplayer() != 0 {
            speed = read_f32(constants + 0x98);
        } else {
            let value = read_f32(constants + 0xA0);
            write_f32(this + 0x478, value);
            speed = read_f32(constants + 0x9C);
            write_f32(this + 0x474, value);
        }
        write_u32(this + 0x360, 0);
    } else {
        write_u32(this + 0x360, 1);
        speed = read_f32(constants + 0x98);
    }
    let scroll = (this + 0x43C) as u32;
    let height = read_f32(this + 0x480);
    let set_80c0 = platform::guest_fn!(0x800E_80C0, fn(u32, f32));
    set_80c0(scroll, height);
    let previous = read_f32(this + 0x47C);
    let current = read_f32(this + 0x480);
    write_f32(this + 0x464, previous);
    write_f32(this + 0x460, current);
    let set_7de0 = platform::guest_fn!(0x800E_7DE0, fn(u32, f32, f32));
    set_7de0(scroll, speed, current);
    let kind = read_u32(this + 0x3E0);
    let rate = read_f32(constants + 0x94);
    write_f32(this + 0x448, speed);
    write_f32(this + 0x44C, rate);
    if kind == 2 && is_multiplayer() == 0 {
        let value = read_f32(this + 0x478);
        let set_7ed0 = platform::guest_fn!(0x800E_7ED0, fn(u32, f32));
        set_7ed0(scroll, value);
        let value = read_f32(this + 0x478);
        write_f32(this + 0x450, value);
    }
}

/// Stops the scroll and, for kind 1, changes the state of every actor of profile 299.
///
/// # Original (untabled)
/// - Address: `0x806640C0` (`d_basesNP`), 196 bytes.
pub unsafe fn stop_scroll_806640c0(this: usize) {
    call1(0x8001_CD20, this as u32);
    let global = read_u32(0x8042_A070) as usize;
    write_u8(global + 0xC, 1);
    let global = read_u32(0x8042_9F10) as usize;
    write_u32(global + 0x15C, 1);
    let manager = read_u32(0x8042_9C94);
    call1(0x8005_CB70, manager);
    let kind = read_u32(this + 0x3E0);
    write_u32(this + 0x360, 1);
    if kind == 1 {
        let manager = read_u32(0x8042_9C94);
        call1(0x8005_C930, manager);
        let mut actor = call2(0x8016_2D50, 299, 0);
        while actor != 0 {
            let method = method_at(actor as usize + 0x60, 0xD4);
            call2(method, actor, platform::rel(0x8082_BA88u32));
            actor = call2(0x8016_2D50, 299, actor);
        }
    }
}

/// The step machine at `+0x360` for the end-of-course sequence.
///
/// # Original (untabled)
/// - Address: `0x806641A0` (`d_basesNP`), 984 bytes.
pub unsafe fn run_sequence_806641a0(this: usize) {
    let timer = read_u32(this + 0x3D0);
    if (timer as i32) > 0 {
        write_u32(this + 0x3D0, timer.wrapping_sub(1));
    }
    let takes_part = platform::rel(0x8066_3180usize);
    for index in 0..4u32 {
        if call2(takes_part, this as u32, index) != 0 {
            let player = call1(0x8005_F900, index);
            call2(0x8005_6C70, player, 141);
        }
    }
    let step = read_u32(this + 0x360);
    if step > 0x15 {
        return;
    }
    // The original's jump table entry.
    read_u32(platform::rel(0x807E_7918usize) + step as usize * 4);
    let advance = || {
        let current = read_u32(this + 0x360);
        write_u32(this + 0x360, current.wrapping_add(1));
    };
    match step {
        1 => {
            let manager = read_u32(0x8042_9C94);
            let done = call1(0x8005_CC00, manager);
            if done != 0 {
                call1(0x8010_2220, done);
                write_u32(this + 0x3D0, 70);
                let global = read_u32(0x8042_9F10) as usize;
                write_u32(global + 0x15C, 1);
                advance();
            }
        }
        2 => {
            if read_u32(this + 0x3D0) != 0 {
                return;
            }
            let sound_manager = read_u32(0x8042_A4A8);
            call2(0x8019_C250, sound_manager, 2);
            for index in 0..4u32 {
                let player = call1(0x8005_F900, index);
                if call2(takes_part, this as u32, index) != 0 {
                    call2(0x8005_2290, player, 2);
                    let y = read_f32(player as usize + 0xB0);
                    write_f32(this + 0x428 + index as usize * 4, y);
                }
            }
            let current = read_u32(this + 0x360);
            write_u32(this + 0x3D0, 260);
            write_u32(this + 0x360, current.wrapping_add(1));
        }
        3 => {
            for index in 0..4u32 {
                let player = call1(0x8005_F900, index) as usize;
                if call2(takes_part, this as u32, index) != 0 {
                    let model = read_u32(player + 0xDE8) as usize;
                    let inner = read_u32(model + 4) as usize;
                    if read_u32(inner + 0x154) == 0 {
                        advance();
                        break;
                    }
                }
            }
        }
        4 => {
            if read_u32(this + 0x3D0) != 0 {
                return;
            }
            let first = read_u32(0x8042_9D48) as usize;
            let second = read_u32(0x8042_A328) as usize;
            write_u8(first + 0xBCA, 1);
            write_u8(second + 0x44C, 1);
            call1(0x8001_CDB0, this as u32);
            let current = read_u32(this + 0x360);
            write_u32(this + 0x3D0, 40);
            write_u32(this + 0x360, current.wrapping_add(1));
        }
        5 => {
            if read_u32(this + 0x3D0) != 0 {
                return;
            }
            let global = read_u32(0x8042_A328) as usize;
            if read_u32(global + 0x444) != 0 {
                return;
            }
            let result = call1(platform::rel(0x8066_3210usize), this as u32);
            let started = call2(0x8001_CE60, this as u32, u32::from(result == 0));
            let wait = if started != 0 { 60 } else { 0 };
            let current = read_u32(this + 0x360);
            write_u32(this + 0x360, current.wrapping_add(1));
            write_u32(this + 0x3D0, wait);
        }
        6 => {
            if read_u32(this + 0x3D0) != 0 {
                return;
            }
            if call1(platform::rel(0x8066_3210usize), this as u32) != 0 {
                write_u32(this + 0x3D0, 30);
                write_u32(this + 0x360, 20);
            } else if read_u32(this + 0x3E0) == 2 {
                for index in 0..4u32 {
                    let player = call1(0x8005_F900, index);
                    if player != 0 {
                        call2(0x8005_6C70, player, 85);
                    }
                }
                let global = read_u32(0x8042_9FC0);
                call3(0x800D_0010, global, 8, 0);
                write_u32(0x8042_9010, 0);
            } else {
                let effect = read_u32(this + 0x420);
                call1(platform::rel(0x806A_9990usize), effect);
                advance();
            }
        }
        7 => {
            for index in 0..4u32 {
                let player = call1(0x8005_F900, index) as usize;
                if call2(takes_part, this as u32, index) != 0 {
                    let y = read_f32(player + 0xB0);
                    let line = read_f32(this + 0x428 + index as usize * 4);
                    if y < line {
                        let flag = this + index as usize;
                        if read_u8(flag + 0x438) == 0 {
                            let method = method_at(player + 0x60, 0x434);
                            call3(method, player as u32, 66, 0);
                            write_u8(flag + 0x438, 1);
                        }
                    }
                }
            }
            let effect = read_u32(this + 0x420);
            if call1(platform::rel(0x806A_99F0usize), effect) != 0 {
                advance();
            }
        }
        8 | 20 => {
            write_u32(this + 0x360, step.wrapping_add(1));
        }
        9 => {
            call4(0x8010_2260, 3, 0, 0, 5);
        }
        21 => {
            call4(0x8010_2260, 3, 0, 0, 4);
        }
        _ => {}
    }
}

/// Initialises the sound object: its three volumes, position and random index.
///
/// # Original (untabled)
/// - Address: `0x80665BA0` (`d_basesNP`), 388 bytes.
pub unsafe fn init_80665ba0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let table = platform::rel(0x807E_7D38usize);
    let value_0 = read_u16(table + 0x18);
    let value_1 = read_u16(table + 0x1A);
    let value_2 = read_u16(table + 0x1C);
    write_u16(stack, value_0);
    write_u16(stack + 2, value_1);
    write_u16(stack + 4, value_2);
    let mode = call1(0x800B_2ED0, 3);
    // (mode that skips it, source, conversion slot, result slot, target)
    let channels: [(u32, usize, usize, usize, usize); 3] =
        [(0, 0, 8, 16, 0x106), (1, 2, 16, 8, 0x108), (2, 4, 16, 8, 0x10A)];
    let get_volume = platform::guest_fn!(0x800B_2F50, fn() -> f32);
    for (skipped, source, convert, result, target) in channels {
        if mode == skipped {
            continue;
        }
        let volume = get_volume();
        let value = read_u16(stack + source) as i16;
        write_u32(stack + convert, 0x4330_0000);
        let bias = read_f64(platform::rel(0x807C_8C60usize));
        write_u32(stack + convert + 4, i32::from(value) as u32 ^ 0x8000_0000);
        let number = fsubs(read_f64(stack + convert), bias);
        let scaled = (f64::from(volume) * f64::from(number)) as f32;
        write_u32(stack + result, 0xFFF8_0000);
        write_u32(stack + result + 4, crate::rel_fill::fctiwz(scaled));
        let integer = read_u32(stack + result + 4);
        write_u16(this + target, integer as u16);
    }
    let zero = read_f32(platform::rel(0x807C_8C58usize));
    write_u16(this + 0x100, 0);
    let number = read_u32(this) as i32;
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xE8, zero);
    write_f32(this + 0xEC, zero);
    write_f32(this + 0xF0, zero);
    let value = read_f32(table + 0x20);
    write_f32(this + 0xF8, value);
    write_f32(this + 0xF4, zero);
    write_f32(this + 0xFC, zero);
    let value = read_f32(table + 0x24);
    write_f32(this + 0x114, value);
    let divisor = read_u32(table + 0x50) as i32;
    let quotient = number.checked_div(divisor).unwrap_or(0);
    write_u32(this + 0x400, number.wrapping_sub(quotient.wrapping_mul(divisor)) as u32);
    divisor as u32
}
