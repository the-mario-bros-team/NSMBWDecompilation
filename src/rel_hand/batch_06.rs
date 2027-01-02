//! `d_basesNP` functions with loops, shared tails and other odd shapes, written by hand (batch 06).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, fadds, fmuls, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32,
    write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// The double the original builds to convert a signed word to a float.
fn signed_bits(value: i32) -> f64 {
    f64::from_bits(0x4330_0000_0000_0000 | u64::from(value as u32 ^ 0x8000_0000))
}

/// The double the original builds to convert an unsigned word to a float.
fn unsigned_bits(value: u32) -> f64 {
    f64::from_bits(0x4330_0000_0000_0000 | u64::from(value))
}

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Calls the virtual method in `slot` of an actor (vtable pointer at `+0x60`).
unsafe fn actor_virtual(this: usize, slot: usize) -> u32 {
    call1(method_at(this + 0x60, slot), this as u32)
}

/// Changes the state of the state manager at `object + 0x394`.
unsafe fn change_state(object: usize, state: u32) {
    let change = method_at(object + 0x394, 0x18);
    call2(change, (object + 0x394) as u32, state);
}

/// Plays sound `id` at `position`.
unsafe fn play_sound(id: u32, position: usize) {
    let manager = read_u32(0x8042_A27C);
    call4(0x8010_5240, manager, id, position as u32, 1);
}

/// Puts the tile that `table` lists for `this` at the position `(x, y)`.
unsafe fn put_tile(this: usize, table: usize, x: u32, y: u32) {
    let index = read_u32(this + 0x63C);
    let tile = read_u32(table + index.wrapping_shl(2) as usize);
    let manager = read_u32(0x8042_9DD0);
    call5(0x8007_7860, manager, x & 0xFFFF, y & 0xFFFF, 0, tile & 0xFFFF);
}

/// The kind of unit at `(x, y)`.
unsafe fn unit_kind(x: f32, y: f32) -> u32 {
    let get = platform::guest_fn!(0x8007_0BF0, fn(u32, f32, f32) -> u32);
    get(0, x, y) & 0xFF
}

/// Puts two rows of tiles along x, rightward.
///
/// # Original (untabled)
/// - Address: `0x80736330` (`d_basesNP`), 840 bytes.
pub unsafe fn put_tile_rows_80736330(this: usize) {
    let constants = platform::rel(0x807C_D998usize);
    let offset = read_f32(constants + 0x10);
    let kind_limit = read_f32(constants);
    let mut x = fadds(f64::from(offset), f64::from(read_f32(this + 0xAC)));
    let y = fadds(f64::from(offset), f64::from(read_f32(this + 0xB0)));
    let value = read_f32(this + 0x648);
    if kind_limit == value {
        put_tile(this, constants + 104, fctiwz(x), fctiwz(-y));
        let below = fadds(f64::from(read_f32(constants + 4)), f64::from(-y));
        put_tile(this, constants + 116, fctiwz(x), fctiwz(below));
    } else if read_f32(this + 0x644) == value {
        if unit_kind(x, y) == 0xC {
            put_tile(this, constants + 104, fctiwz(x), fctiwz(-y));
            let below = fadds(f64::from(read_f32(constants + 4)), f64::from(-y));
            put_tile(this, constants + 116, fctiwz(x), fctiwz(below));
        }
        return;
    } else {
        put_tile(this, constants + 128, fctiwz(x), fctiwz(-y));
        let below = fadds(f64::from(read_f32(constants + 4)), f64::from(-y));
        put_tile(this, constants + 140, fctiwz(x), fctiwz(below));
    }
    let step = read_f32(constants + 4);
    let top = fctiwz(-y);
    let bottom = fctiwz(fadds(f64::from(step), f64::from(-y)));
    loop {
        let width = read_f32(this + 0x54C);
        let start = read_f32(this + 0x644);
        let limit = fsubs(f64::from(fadds(f64::from(width), f64::from(start))), f64::from(step));
        if !(x < limit) {
            break;
        }
        x = fadds(f64::from(x), f64::from(step));
        put_tile(this, constants + 152, fctiwz(x), top);
        put_tile(this, constants + 164, fctiwz(x), bottom);
    }
}

/// Puts two rows of tiles along x, leftward, from the tables starting at `tables`.
unsafe fn put_tile_rows_left(this: usize, tables: [usize; 6]) {
    let constants = platform::rel(0x807C_DA48usize);
    let offset = read_f32(constants + 0x10);
    let kind_limit = read_f32(constants + 4);
    let mut x = fsubs(f64::from(read_f32(this + 0xAC)), f64::from(offset));
    let y = fadds(f64::from(offset), f64::from(read_f32(this + 0xB0)));
    let value = read_f32(this + 0x648);
    if kind_limit == value {
        put_tile(this, constants + tables[0], fctiwz(x), fctiwz(-y));
        let below = fadds(f64::from(read_f32(constants)), f64::from(-y));
        put_tile(this, constants + tables[1], fctiwz(x), fctiwz(below));
    } else if read_f32(this + 0x644) == value {
        if unit_kind(x, y) == 0xC {
            put_tile(this, constants + tables[0], fctiwz(x), fctiwz(-y));
            let below = fadds(f64::from(read_f32(constants)), f64::from(-y));
            put_tile(this, constants + tables[1], fctiwz(x), fctiwz(below));
        }
        return;
    } else {
        put_tile(this, constants + tables[2], fctiwz(x), fctiwz(-y));
        let below = fadds(f64::from(read_f32(constants)), f64::from(-y));
        put_tile(this, constants + tables[3], fctiwz(x), fctiwz(below));
    }
    let step = read_f32(constants);
    let top = fctiwz(-y);
    let bottom = fctiwz(fadds(f64::from(step), f64::from(-y)));
    loop {
        let width = read_f32(this + 0x54C);
        let start = read_f32(this + 0x644);
        let limit = fadds(f64::from(step), f64::from(fsubs(f64::from(width), f64::from(start))));
        if !(x > limit) {
            break;
        }
        x = fsubs(f64::from(x), f64::from(step));
        put_tile(this, constants + tables[4], fctiwz(x), top);
        put_tile(this, constants + tables[5], fctiwz(x), bottom);
    }
}

/// Puts two rows of tiles along x, leftward (first tile set).
///
/// # Original (untabled)
/// - Address: `0x807369B0` (`d_basesNP`), 840 bytes.
pub unsafe fn put_tile_rows_807369b0(this: usize) {
    put_tile_rows_left(this, [32, 44, 56, 68, 80, 92]);
}

/// Puts two rows of tiles along x, leftward (second tile set).
///
/// # Original (untabled)
/// - Address: `0x80736D00` (`d_basesNP`), 840 bytes.
pub unsafe fn put_tile_rows_80736d00(this: usize) {
    put_tile_rows_left(this, [104, 116, 128, 140, 152, 164]);
}

/// Puts two columns of tiles along y, downward.
///
/// # Original (untabled)
/// - Address: `0x80737700` (`d_basesNP`), 844 bytes.
pub unsafe fn put_tile_columns_80737700(this: usize) {
    let constants = platform::rel(0x807C_DAF8usize);
    let offset = read_f32(constants + 0x10);
    let kind_limit = read_f32(constants + 4);
    let x = fsubs(f64::from(read_f32(this + 0xAC)), f64::from(offset));
    let mut y = fsubs(f64::from(read_f32(this + 0xB0)), f64::from(offset));
    let value = read_f32(this + 0x648);
    if kind_limit == value {
        put_tile(this, constants + 104, fctiwz(x), fctiwz(-y));
        let right = fadds(f64::from(read_f32(constants + 8)), f64::from(x));
        put_tile(this, constants + 116, fctiwz(right), fctiwz(-y));
    } else if read_f32(this + 0x644) == value {
        if unit_kind(x, y) == 4 {
            put_tile(this, constants + 104, fctiwz(x), fctiwz(-y));
            let right = fadds(f64::from(read_f32(constants + 8)), f64::from(x));
            put_tile(this, constants + 116, fctiwz(right), fctiwz(-y));
        }
        return;
    } else {
        put_tile(this, constants + 128, fctiwz(x), fctiwz(-y));
        let right = fadds(f64::from(read_f32(constants + 8)), f64::from(x));
        put_tile(this, constants + 140, fctiwz(right), fctiwz(-y));
    }
    let step = read_f32(constants + 8);
    let left = fctiwz(x);
    let right = fctiwz(fadds(f64::from(step), f64::from(x)));
    loop {
        let height = read_f32(this + 0x550);
        let start = read_f32(this + 0x644);
        let limit = fadds(f64::from(step), f64::from(fsubs(f64::from(height), f64::from(start))));
        if !(y > limit) {
            break;
        }
        y = fsubs(f64::from(y), f64::from(step));
        put_tile(this, constants + 152, left, fctiwz(-y));
        put_tile(this, constants + 164, right, fctiwz(-y));
    }
}

/// Releases three members and detaches the players riding this actor.
///
/// # Original (untabled)
/// - Address: `0x80738100` (`d_basesNP`), 148 bytes.
pub unsafe fn release_and_detach_players_80738100(this: usize) -> u32 {
    call1(0x8008_C380, (this + 0x148) as u32);
    call1(0x8007_F950, (this + 0x4AC) as u32);
    call1(0x800B_81B0, (this + 0x590) as u32);
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index);
        if player != 0 {
            let id = read_u32(player as usize + 0x2A78);
            if call1(0x8016_2D00, id) == this as u32 {
                call2(0x8012_E510, player, this as u32);
            }
        }
    }
    1
}

/// Updates the position and the model matrix.
///
/// # Original (untabled)
/// - Address: `0x807381A0` (`d_basesNP`), 324 bytes.
pub unsafe fn update_model_807381a0(this: usize) {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let position = stack + 0x20;
    let angle = stack + 0xC;

    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(position, x);
    write_f32(position + 4, y);
    write_f32(position + 8, z);
    write_u16(angle, read_u16(this + 0x100));
    write_u16(angle + 2, read_u16(this + 0x102));
    write_u16(angle + 4, read_u16(this + 0x104));

    let get = method_at(this + 0x394, 0x28);
    let current = call1(get, (this + 0x394) as u32);
    let compare = method_at(current as usize, 0x14);
    if call2(compare, current, platform::rel(0x8083_0FA8u32)) != 0 {
        let result = stack + 0x14;
        call2(platform::rel(0x8073_8460usize), result as u32, this as u32);
        let result_y = read_f32(result + 4);
        let result_z = read_f32(result + 8);
        let result_x = read_f32(result);
        write_f32(position + 4, result_y);
        write_f32(position + 8, result_z);
        write_f32(position, result_x);
        write_f32(this + 0xAC, result_x);
        write_f32(this + 0xB0, read_f32(position + 4));
    }
    call3(0x8006_4AF0, position as u32, angle as u32, 1);

    let pz = read_f32(position + 8);
    let py = read_f32(position + 4);
    let px = read_f32(position);
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    translate((this + 0x7C) as u32, px, py, pz);
    write_u16(stack + 8, read_u16(angle + 2));
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    write_u16(stack + 4, read_u16(angle));
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    write_u16(stack, read_u16(angle + 4));
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
}

/// Sets up the drawing parameters from the table selected by `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x8073B9F0` (`d_basesNP`), 164 bytes.
pub unsafe fn set_up_params_8073b9f0(this: usize, source: usize) {
    let constants = platform::rel(0x807C_DCB8usize);
    let scale = read_f32(constants + 0x50);
    let v_5c = read_f32(constants + 0x5C);
    let v_e8 = read_f32(source + 0xE8);
    let kind = u32::from(read_u8(this + 0x348));
    let scaled = fmuls(f64::from(scale), f64::from(v_e8));
    let v_54 = read_f32(constants + 0x54);
    let index = kind.wrapping_shl(2) as usize;
    let v_30 = read_f32(constants + 0x30);
    let first = read_f32(constants + 56 + index);
    let sum = fadds(f64::from(scaled), f64::from(first));
    let v_58 = read_f32(constants + 0x58);
    let second = read_f32(constants + 64 + index);
    let v_60 = read_f32(constants + 0x60);
    write_f32(this + 0xE8, sum);
    write_f32(this + 0xEC, v_54);
    write_f32(this + 0xF0, v_30);
    write_u32(this + 0x3EC, 0);
    write_f32(this + 0x114, v_58);
    write_f32(this + 0xF4, second);
    write_f32(this + 0x118, v_5c);
    write_f32(this + 0xF8, v_5c);
    write_f32(this + 0x11C, v_60);
    let manager = read_u32(0x8042_9D48);
    let add_z = platform::guest_fn!(0x8006_8BC0, fn(u32) -> f32);
    let z = add_z(manager);
    write_f32(this + 0xB4, z);
}

/// Initialises the collision, the model and the four player slots.
///
/// # Original (untabled)
/// - Address: `0x80741CB0` (`d_basesNP`), 476 bytes.
pub unsafe fn initialise_80741cb0(this: usize) -> u32 {
    actor_virtual(this, 0xD4);
    let constants = platform::rel(0x807C_DFF0usize);
    let flags = read_u32(this + 4);
    let scale = read_f32(constants + 0xA0);
    let depth = read_f32(constants + 0xF0);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0xB4, depth);
    if flags & 1 != 0 {
        let y = read_f32(this + 0xB0);
        let shift = read_f32(constants + 0xEC);
        write_f32(this + 0xB0, fsubs(f64::from(y), f64::from(shift)));
    }
    let v_9c = read_f32(constants + 0x9C);
    let v_f4 = read_f32(constants + 0xF4);
    let v_f8 = read_f32(constants + 0xF8);
    let v_fc = read_f32(constants + 0xFC);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0x320, v_9c);
    write_f32(this + 0x324, v_f4);
    write_f32(this + 0x318, v_f8);
    write_f32(this + 0x31C, v_fc);
    let create = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32));
    create((this + 0x4D0) as u32, 0, 512, 1, 512, 0, 0, 8, 32);
    write_f32(this + 0x7DC, read_f32(constants + 0x9C));
    call1(platform::rel(0x8074_0C70usize), (this + 0x4E4) as u32);
    call1(platform::rel(0x8074_0E20usize), this as u32);
    let bit = read_u32(this + 4) & 1;
    let set = platform::guest_fn!(0x800D_2610, fn(u32, u32, u32, u32, u32, u32, u32, u32, u32));
    set(
        (this + 0x490) as u32,
        this as u32,
        16,
        (this + 0x754) as u32,
        (constants + 72) as u32,
        (this + 0x7E0) as u32,
        bit,
        1,
        0,
    );
    call1(0x800D_23B0, (this + 0x490) as u32);
    call2(0x8016_A000, (this + 0x450) as u32, (this + 0x3F0) as u32);
    let initial = read_f32(constants + 0x9C);
    let mut slot = this;
    for index in 0..4u32 {
        if call1(0x8005_F900, index) != 0 {
            write_u32(slot + 0x394, index);
        } else {
            write_u32(slot + 0x394, 0xFFFF_FFFF);
        }
        write_u8(slot + 0x398, 0);
        write_u8(slot + 0x399, 0);
        write_f32(slot + 0x39C, initial);
        write_f32(slot + 0x3A0, initial);
        slot += 16;
    }
    let magic = read_f64(constants + 0xD0);
    write_f32(this + 0x3D4, fsubs(signed_bits(512), magic));
    write_u8(this + 0x3D8, 0);
    write_u8(this + 0x3D9, 0);
    write_f32(this + 0x3E0, fsubs(signed_bits(1), magic));
    1
}

/// Per-frame update: steps the queued work and the model animations.
///
/// # Original (untabled)
/// - Address: `0x80741E90` (`d_basesNP`), 324 bytes.
pub unsafe fn update_80741e90(this: usize) -> u32 {
    if read_u32(this + 0x4A0) == 0 && call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    call2(platform::rel(0x8074_0C90usize), this as u32, (this + 0x4E4) as u32);
    call1(platform::rel(0x8074_19C0usize), this as u32);
    let mut index = 0u32;
    while (index as i32) < (read_u32(this + 0x3DC) as i32) {
        call1(platform::rel(0x8074_1510usize), this as u32);
        call1(platform::rel(0x8074_1CA0usize), this as u32);
        let last = read_u32(this + 0x3DC).wrapping_sub(1);
        if index == last {
            write_u32(this + 0x3DC, last);
        }
        index = index.wrapping_add(1);
    }
    if read_u8(this + 0x3D8) == 0 {
        call1(method_at(this + 0x450, 0x1C), (this + 0x450) as u32);
    }
    let speed = platform::guest_fn!(0x8016_8FE0, fn(u32, f32));
    let rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    let mode = read_u8(this + 0x3D9);
    if mode == 0 && read_u8(this + 0x3D8) != 0 {
        speed((this + 0x418) as u32, read_f32(platform::rel(0x807C_E08Cusize)));
        rate((this + 0x418) as u32, read_f32(platform::rel(0x807C_E08Cusize)));
    } else if mode != 0 && read_u8(this + 0x3D8) == 0 {
        speed((this + 0x418) as u32, read_f32(platform::rel(0x807C_E08Cusize)));
        rate((this + 0x418) as u32, read_f32(platform::rel(0x807C_E090usize)));
    }
    call1(platform::rel(0x8074_1CA0usize), this as u32);
    call1(0x800D_2690, (this + 0x490) as u32);
    1
}

/// Sets up the four background sensors and the four joined collision parts.
///
/// # Original (untabled)
/// - Address: `0x80742C40` (`d_basesNP`), 640 bytes.
pub unsafe fn set_up_sensors_80742c40(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_E290usize);
    let zero_offset = stack;
    let table = stack + 0x10;
    let bounds = stack + 0x30;

    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let scale = read_f32(constants + 0x28);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0xA84, x);
    let v_2c = read_f32(constants + 0x2C);
    write_f32(this + 0xA90, x);
    let v_30 = read_f32(constants + 0x30);
    write_f32(this + 0xA88, y);
    let v_34 = read_f32(constants + 0x34);
    write_f32(this + 0xA8C, z);
    let v_38 = read_f32(constants + 0x38);
    write_f32(this + 0xA94, y);
    write_f32(this + 0xA98, z);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(zero_offset, scale);
    write_f32(zero_offset + 4, scale);
    write_f32(zero_offset + 8, scale);
    write_f32(bounds, v_2c);
    write_f32(bounds + 4, v_30);
    write_f32(bounds + 8, v_34);
    write_f32(bounds + 12, v_38);
    write_u32(bounds + 16, 0);
    write_u32(bounds + 20, 0);
    write_u32(bounds + 24, 0);
    let layer = u32::from(read_u8(this + 0x38F));
    let set_first = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32));
    set_first(
        (this + 0x6F4) as u32,
        this as u32,
        bounds as u32,
        3,
        layer,
        zero_offset as u32,
        v_34,
        v_30,
        v_2c,
        scale,
    );
    call1(0x8007_F900, (this + 0x6F4) as u32);

    let set = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32));
    // Offsets of the four bounds within the constants, and of each sensor in the actor.
    let sensors: [([usize; 4], usize); 3] = [
        ([0x3C, 0x30, 0x40, 0x44], 0x7D8),
        ([0x3C, 0x48, 0x40, 0x38], 0x8BC),
        ([0x2C, 0x4C, 0x40, 0x30], 0x9A0),
    ];
    for (offsets, sensor) in sensors {
        let a = read_f32(constants + offsets[0]);
        let b = read_f32(constants + offsets[1]);
        let c = read_f32(constants + offsets[2]);
        let d = read_f32(constants + offsets[3]);
        write_f32(bounds, a);
        write_f32(bounds + 4, b);
        write_f32(bounds + 8, c);
        write_f32(bounds + 12, d);
        write_u32(bounds + 16, 0);
        write_u32(bounds + 20, 0);
        write_u32(bounds + 24, 0);
        let layer = u32::from(read_u8(this + 0x38F));
        set((this + sensor) as u32, this as u32, bounds as u32, 3, layer, zero_offset as u32, c, b, a);
        call1(0x8007_F900, (this + sensor) as u32);
    }

    let mut words = [0u32; 8];
    for (index, word) in words.iter_mut().enumerate() {
        *word = read_u32(constants + 8 + index * 4);
    }
    write_u32(table, words[0]);
    let size = read_f32(constants + 0x44);
    for index in 1..8 {
        write_u32(table + index * 4, words[index]);
    }
    let attach = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32));
    for index in 0..4 {
        let part = this + 0x584 + index * 92;
        let flag_at = this + index * 92;
        let pair = table + index * 8;
        let kind = read_u8(0x8042_9D28);
        let width = read_f32(pair);
        let extent = read_f32(constants + 0x48);
        let height = read_f32(pair + 4);
        let width = fmuls(f64::from(size), f64::from(width));
        write_u8(flag_at + 0x5CE, kind);
        let height = fmuls(f64::from(size), f64::from(height));
        write_u8(flag_at + 0x5C9, 3);
        attach(part as u32, this as u32, width, extent, height, extent);
        call1(0x800D_AE80, part as u32);
    }
    1
}

/// Releases the four sensors and the four collision parts.
///
/// # Original (untabled)
/// - Address: `0x80742FD0` (`d_basesNP`), 124 bytes.
pub unsafe fn release_sensors_80742fd0(this: usize) -> u32 {
    for index in 0..4 {
        call1(0x8007_F950, (this + 0x6F4 + index * 228) as u32);
    }
    for index in 0..4 {
        call1(0x800D_AED0, (this + 0x584 + index * 92) as u32);
    }
    1
}

/// The height less a constant.
///
/// # Original (untabled)
/// - Address: `0x80743080` (`d_basesNP`), 24 bytes.
pub unsafe fn height_less_offset_80743080(this: usize) -> f32 {
    let y = read_f32(this + 0xB0);
    let offset = read_f64(platform::rel(0x807C_E2E0usize));
    fsubs(f64::from(y), offset)
}

/// Runs the demo step held at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80744090` (`d_basesNP`), 532 bytes.
pub unsafe fn run_demo_step_80744090(this: usize) {
    let step = read_u32(this + 0x360);
    let manager = read_u32(0x8042_9C94);
    match step {
        1 => {
            if call2(0x8005_CCD0, manager, 0) != 0 {
                write_u32(this + 0x360, read_u32(this + 0x360).wrapping_add(1));
            }
        }
        2 => {
            if call1(0x8005_CDD0, manager) != 0 {
                let actor = call1(0x8016_2D00, read_u32(this + 0x3D8)) as usize;
                if actor != 0 {
                    call2(method_at(actor + 0x60, 0xD4), actor as u32, 0x8035_8704);
                }
                let timer = call1(platform::rel(0x8074_4010usize), this as u32);
                let step = read_u32(this + 0x360);
                write_u32(this + 0x3D0, timer);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        3 => {
            let actor = call1(0x8016_2D00, read_u32(this + 0x3D8)) as usize;
            if actor != 0 {
                let timer = read_u32(this + 0x3D0).wrapping_sub(1);
                write_u32(this + 0x3D0, timer);
                if (timer as i32) <= 0 {
                    let get = method_at(actor + 0x394, 0x28);
                    let current = call1(get, (actor + 0x394) as u32);
                    let compare = method_at(current as usize, 0x14);
                    if call2(compare, current, 0x8035_8704) == 0 {
                        write_u32(this + 0x360, read_u32(this + 0x360).wrapping_add(1));
                    }
                }
            }
        }
        4 => {
            let actor = call1(0x8016_2D00, read_u32(this + 0x3D8)) as usize;
            if actor != 0 && call2(0x8005_CCD0, manager, 1) != 0 {
                call2(method_at(actor + 0x60, 0xD4), actor as u32, 0x8035_8784);
                actor_virtual(this, 0x118);
                let step = read_u32(this + 0x360);
                write_u32(this + 0x3D0, 140);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        5 => {
            let timer = read_u32(this + 0x3D0).wrapping_sub(1);
            write_u32(this + 0x3D0, timer);
            if (timer as i32) <= 0 {
                if read_u32(this + 0x3E0) == 5 {
                    let object = read_u32(0x8042_9F10) as usize;
                    write_u32(object + 0x160, 1);
                }
                let object = read_u32(0x8042_9F10) as usize;
                write_u32(object + 0x15C, 0);
                change_state(this, 0x8035_26F0);
            }
        }
        _ => {}
    }
}

/// One-time set-up of a pair of floats.
///
/// # Original (untabled)
/// - Address: `0x80744FB0` (`d_basesNP`), 60 bytes.
pub unsafe fn init_static_pair_80744fb0() {
    let guard = platform::rel(0x8083_1604usize);
    if read_u8(guard) != 0 {
        return;
    }
    let second = read_f32(0x8042_AE8C);
    let first = read_f32(0x8042_AE88);
    let target = platform::rel(0x8083_15F8usize);
    write_f32(target + 4, first);
    write_f32(target + 8, second);
    write_u8(guard, 1);
}

/// One-time set-up of the colour and vector tables.
///
/// # Original (untabled)
/// - Address: `0x80745690` (`d_basesNP`), 1008 bytes.
pub unsafe fn init_static_tables_80745690() {
    let guard = platform::rel(0x8083_1608usize);
    if read_u8(guard) != 0 {
        return;
    }
    let constants = platform::rel(0x807C_E330usize);
    let tables = platform::rel(0x8081_07C4usize);
    let colours: [u32; 10] = [
        0x0000_0000,
        0xC896_6496,
        0xA078_78AA,
        0xFAC8_6482,
        0xF0AA_AAFF,
        0x0000_0000,
        0xFFFF_FF32,
        0xFFFF_FF37,
        0xFFFF_FF32,
        0xFFFF_FF28,
    ];
    for (index, colour) in colours.into_iter().enumerate() {
        write_u32(tables + 4 + index * 4, colour);
    }

    let k20 = read_f32(constants + 0x20);
    let k1c = read_f32(constants + 0x1C);
    let k00 = read_f32(constants);
    let k24 = read_f32(constants + 0x24);
    let k28 = read_f32(constants + 0x28);
    let k04 = read_f32(constants + 4);
    let k08 = read_f32(constants + 8);
    let k0c = read_f32(constants + 0xC);
    let k10 = read_f32(constants + 0x10);
    let k14 = read_f32(constants + 0x14);
    let k18 = read_f32(constants + 0x18);
    let first: [f32; 32] = [
        k00, k00, k04, k00, k08, k0c, k00, k00, k10, k14, k18, k1c, k20, k1c, k20, k1c, k20, k24, k20, k24, k20, k1c,
        k20, k1c, k28, k1c, k28, k1c, k20, k20, k28, k24,
    ];
    for (index, value) in first.into_iter().enumerate() {
        write_f32(tables + 0x2C + index * 4, value);
    }

    let k34 = read_f32(constants + 0x34);
    let zero_x = read_f32(0x8042_AE88);
    let zero_y = read_f32(0x8042_AE8C);
    let k2c = read_f32(constants + 0x2C);
    let k30 = read_f32(constants + 0x30);
    let k3c = read_f32(constants + 0x3C);
    let k38 = read_f32(constants + 0x38);
    let k40 = read_f32(constants + 0x40);
    let second: [f32; 30] = [
        k28, k24, k28, k24, k28, k24, k20, k1c, k20, k1c, k20, k1c, k20, k1c, k2c, k30, k00, k34, k00, k2c, k34, k30,
        k38, k34, k3c, k18, k1c, k1c, k40, k3c,
    ];
    for (index, value) in second.into_iter().enumerate() {
        write_f32(tables + 0xAC + index * 4, value);
    }
    for index in 0..6 {
        write_f32(tables + 0x124 + index * 8, zero_x);
        write_f32(tables + 0x128 + index * 8, zero_y);
    }
    write_u8(guard, 1);
}

/// Steps the four models at `+0x474` unless the actor is to be skipped.
///
/// # Original (untabled)
/// - Address: `0x80746000` (`d_basesNP`), 104 bytes.
pub unsafe fn step_models_80746000(this: usize) -> u32 {
    if call2(0x8006_4F50, this as u32, 0) != 0 {
        return 1;
    }
    let mut model = this + 0x474;
    let end = this + 0x63C;
    loop {
        call1(0x8007_FDA0, model as u32);
        model += 228;
        if model >= end {
            break;
        }
    }
    1
}

/// Calculates and updates the models at `+0x3B4` and `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x80746070` (`d_basesNP`), 144 bytes.
pub unsafe fn update_models_80746070(this: usize) -> u32 {
    call3(0x8016_A0F0, (this + 0x3B4) as u32, 2, 1);
    call1(method_at(this + 0x3B4, 0x14), (this + 0x3B4) as u32);
    let mut model = this + 0x3F4;
    let end = this + 0x474;
    loop {
        call3(0x8016_A0F0, model as u32, 2, 1);
        call1(method_at(model, 0x14), model as u32);
        model += 64;
        if model >= end {
            break;
        }
    }
    1
}

/// The player object chosen by the byte at `+0x120E` of the save data, or 0.
unsafe fn selected_record() -> u32 {
    let save = read_u32(0x8042_A1C8) as usize;
    let base = read_u32(0x8042_9E98);
    let index = u32::from(read_u8(save + 0x120E));
    let record = base.wrapping_add(index.wrapping_mul(944));
    if read_u32(record as usize + 0x2C) != 0 {
        record
    } else {
        0
    }
}

/// Picks one of the `count` entries collected in `choices` and clears it from `flags`.
unsafe fn take_choice(choices: usize, count: u32, flags: usize, out: usize, y: f32, constants: usize) -> u32 {
    let pick = call1(0x800B_2EE0, count);
    let chosen = read_u32(choices + pick.wrapping_shl(2) as usize);
    let magic = read_f64(constants + 0xC8);
    let height = read_f32(constants + 0x18);
    let steps = fsubs(signed_bits(chosen as i32), magic);
    let base = read_f32(constants + 0x24);
    write_u32(flags + chosen.wrapping_shl(2) as usize, 0);
    let drop = fmuls(f64::from(height), f64::from(steps));
    let value = fsubs(f64::from(y), f64::from(drop));
    write_f32(out, fsubs(f64::from(value), f64::from(base)));
    1
}

/// Collects the indices of the set words among `flags[first..first + count]`.
unsafe fn collect_set(flags: usize, first: u32, count: u32, choices: usize) -> u32 {
    let mut entry = flags + first.wrapping_shl(2) as usize;
    let mut slot = choices;
    let mut found = 0u32;
    if (count as i32) > 0 {
        for offset in 0..count {
            if read_u32(entry) != 0 {
                write_u32(slot, first.wrapping_add(offset));
                slot += 4;
                found += 1;
            }
            entry += 4;
        }
    }
    found
}

/// Chooses a free line near the target height, else falls back to `0x80746F90`.
///
/// # Original (untabled)
/// - Address: `0x80746A70` (`d_basesNP`), 432 bytes.
pub unsafe fn choose_line_80746a70(this: usize, out: usize, flags: usize, arg6: u32) -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let record = selected_record();
    let constants = platform::rel(0x807C_E3A8usize);
    let id = read_u32(this + 0x3D0) & 0xFF;
    call3(0x8008_E890, record, id, stack as u32);
    let base = read_f32(constants + 0x24);
    let camera = read_u32(0x8042_9E00) as usize;
    let choices = stack + 0x10;
    let y = read_f32(stack + 4);
    let bottom = read_f32(camera + 0x3C);
    let height = read_f32(camera + 0x44);
    let origin = fsubs(f64::from(bottom), f64::from(base));
    let ratio = read_f32(constants + 0xC0);
    let per_line = read_f32(constants + 0xBC);
    let lines = fmuls(f64::from(ratio), f64::from(height));
    let distance = fsubs(f64::from(y), f64::from(origin));
    let lines = fmuls(f64::from(lines), f64::from(per_line));
    let count = fctiwz(lines);
    let first = fctiwz(fmuls(f64::from(distance.abs()), f64::from(per_line)));
    let found = collect_set(flags, first, count, choices);
    if (found as i32) > 0 {
        return take_choice(choices, found, flags, out, y, constants);
    }
    let result = call4(platform::rel(0x8074_6F90usize), this as u32, out as u32, flags as u32, arg6);
    u32::from(result != 0)
}

/// Like [`choose_line_80746a70`], with the range based on the camera height.
///
/// # Original (untabled)
/// - Address: `0x80746DD0` (`d_basesNP`), 440 bytes.
pub unsafe fn choose_line_80746dd0(this: usize, out: usize, flags: usize, arg6: u32) -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let record = selected_record();
    let constants = platform::rel(0x807C_E3A8usize);
    let id = read_u32(this + 0x3D0) & 0xFF;
    call3(0x8008_E890, record, id, stack as u32);
    let part = read_f32(constants + 0xD0);
    let camera = read_u32(0x8042_9E00) as usize;
    let choices = stack + 0x10;
    let ratio = read_f32(constants + 0xC0);
    let height = read_f32(camera + 0x44);
    let bottom = read_f32(camera + 0x3C);
    let margin = fmuls(f64::from(part), f64::from(height));
    let y = read_f32(stack + 4);
    let lines = fmuls(f64::from(ratio), f64::from(height));
    let per_line = read_f32(constants + 0xBC);
    let origin = fsubs(f64::from(bottom), f64::from(margin));
    let lines = fmuls(f64::from(lines), f64::from(per_line));
    let distance = fsubs(f64::from(y), f64::from(origin));
    let count = fctiwz(lines).wrapping_add(1);
    let first = fctiwz(fmuls(f64::from(distance.abs()), f64::from(per_line)));
    let found = collect_set(flags, first, count, choices);
    if (found as i32) > 0 {
        return take_choice(choices, found, flags, out, y, constants);
    }
    let result = call4(platform::rel(0x8074_6F90usize), this as u32, out as u32, flags as u32, arg6);
    u32::from(result != 0)
}

/// Checks the surroundings and changes state when the wait is over.
///
/// # Original (untabled)
/// - Address: `0x8074A600` (`d_basesNP`), 644 bytes.
pub unsafe fn check_and_advance_8074a600(this: usize) {
    let mut count = (read_u32(this + 4) >> 8) & 0xF;
    if count == 0 {
        count = 5;
    }
    let mut clear = true;
    let mut index = 0u32;
    while (index as i32) < (count as i32) {
        let id = read_u32(this + 0x45C + index as usize * 4);
        if id != 0 && call1(0x8016_2D00, id) != 0 {
            clear = false;
            write_u32(this + 0x3D0, 0);
            break;
        }
        index += 1;
    }

    let flags = read_u32(this + 4);
    let camera = read_u32(0x8042_9E00) as usize;
    let y = read_f32(this + 0xB0);
    // +0x3C and +0x44 are read and kept in the frame, but not used.
    read_f32(camera + 0x3C);
    let left = read_f32(camera + 0x38);
    let constants = platform::rel(0x807C_E5B0usize);
    read_f32(camera + 0x44);
    let width = read_f32(camera + 0x40);
    let x = read_f32(this + 0xAC);
    write_f32(this + 0x49C, x);
    write_f32(this + 0x4A0, y);
    if flags & 0xF == 1 {
        let right = fadds(f64::from(left), f64::from(width));
        let margin = read_f32(constants + 0x28);
        write_f32(this + 0x49C, fadds(f64::from(margin), f64::from(right)));
    }

    let flags = read_u32(this + 4);
    let mut rows = (flags >> 4) & 0xF;
    if rows == 0 {
        rows = 3;
    }
    let spacing = read_f32(constants + 4);
    let row_height = read_f32(constants + 0x18);
    let mut top_free = false;
    let mut all_free = false;
    let column_spacing = fctiwz(spacing);
    if flags & 0xF == 1 {
        let probe = platform::guest_fn!(platform::rel(0x8074_A4F0usize), fn(u32, f32, f32) -> u32);
        let current_y = read_f32(this + 0x4A0);
        if probe(this as u32, fadds(f64::from(left), f64::from(width)), current_y) != 0 {
            let magic = read_f64(platform::rel(0x807C_E5A0usize));
            let rows_f = fsubs(signed_bits(rows as i32), magic);
            let base_y = read_f32(this + 0x4A0);
            let edge = fadds(f64::from(left), f64::from(width));
            let drop = fmuls(f64::from(rows_f), f64::from(row_height));
            if probe(this as u32, edge, fsubs(f64::from(base_y), f64::from(drop))) != 0 {
                let span = count.wrapping_mul(column_spacing);
                let magic = read_f64(platform::rel(0x807C_E5A0usize));
                let base_x = read_f32(this + 0x49C);
                let base_y = read_f32(this + 0x4A0);
                let span = fsubs(signed_bits(span as i32), magic);
                if probe(this as u32, fadds(f64::from(base_x), f64::from(span)), base_y) != 0 {
                    all_free = true;
                }
            }
        }
    }
    if all_free {
        let span = count.wrapping_mul(column_spacing);
        let magic = read_f64(platform::rel(0x807C_E5A0usize));
        let rows_f = fsubs(signed_bits(rows as i32), magic);
        let base_x = read_f32(this + 0x49C);
        let base_y = read_f32(this + 0x4A0);
        let span = fsubs(signed_bits(span as i32), magic);
        let drop = fmuls(f64::from(rows_f), f64::from(row_height));
        let probe = platform::guest_fn!(platform::rel(0x8074_A4F0usize), fn(u32, f32, f32) -> u32);
        if probe(
            this as u32,
            fadds(f64::from(base_x), f64::from(span)),
            fsubs(f64::from(base_y), f64::from(drop)),
        ) != 0
        {
            top_free = true;
        }
    }

    let mut wait = (((read_u32(this + 4) >> 16) & 0xFF) * 60) as i32;
    if wait <= 0 {
        wait = 0;
    }
    let timer = read_u32(this + 0x3D0) as i32;
    if timer < wait || !clear || !top_free {
        return;
    }
    change_state(this, platform::rel(0x8083_184Cu32));
}

/// Assigns a shuffled value to each slot and lays out the delays.
///
/// # Original (untabled)
/// - Address: `0x8074A8A0` (`d_basesNP`), 1108 bytes.
pub unsafe fn shuffle_slots_8074a8a0(this: usize) -> u32 {
    let flags = read_u32(this + 4);
    let mut count = (flags >> 8) & 0xF;
    if count == 0 {
        count = 5;
    }
    let mut kinds = (flags >> 4) & 0xF;
    if kinds == 0 {
        kinds = 3;
    }
    // A random kind per slot, never the same as its neighbour.
    for index in 0..count as usize {
        let slot = this + 0x420 + index * 4;
        loop {
            let value = call1(0x800B_2ED0, kinds);
            write_u32(slot, value);
            if !(index > 0 && read_u32(slot - 4) == read_u32(slot)) {
                break;
            }
        }
    }

    let low = read_u32(this + 4) & 0xF;
    let target = if low == 1 { kinds.wrapping_sub(1) } else { 0 };
    let mut matching = 0u32;
    for index in 0..count as usize {
        if read_u32(this + 0x420 + index * 4) == target {
            matching += 1;
        }
    }
    let missing = 1u32.wrapping_sub(matching) as i32;
    let mut placed = 0i32;
    while placed < missing && placed < count as i32 {
        let slot = loop {
            let pick = call1(0x800B_2ED0, count);
            let slot = this + pick.wrapping_shl(2) as usize;
            if read_u32(slot + 0x420) != target {
                break slot;
            }
        };
        write_u32(slot + 0x420, target);
        placed += 1;
    }

    let constants = platform::rel(0x807C_E5B0usize);
    let spacing = fctiwz(read_f32(constants + 4));
    if (count as i32) > 0 {
        let magic = read_f64(platform::rel(0x807C_E5A0usize));
        for index in 0..count {
            let delay = index.wrapping_mul(spacing);
            write_f32(this + 0x3E4 + index as usize * 4, fsubs(signed_bits(delay as i32), magic));
        }
    }
    // The original has a second swapping loop here whose count is 0, so it never runs.
    write_u32(this + 0x498, 0);
    write_u32(this + 0x3D0, 30);
    0
}

/// Sets the target position and speed from the table entry picked by bit 29 of `+4`.
///
/// # Original (untabled)
/// - Address: `0x8074D6F0` (`d_basesNP`), 124 bytes.
pub unsafe fn set_target_8074d6f0(this: usize) -> u32 {
    let guard = platform::rel(0x8083_1A00usize);
    let flags = read_u32(this + 4);
    let table = platform::rel(0x8081_1BE0usize);
    if read_u8(guard) == 0 {
        write_u32(table + 4, 0x1000_0001);
        write_u32(table + 0xC, 0x1000_0002);
        write_u8(guard, 1);
    }
    let entry = table + (flags.rotate_left(3) & 8) as usize;
    let offset = read_f32(entry);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let x = fadds(f64::from(x), f64::from(offset));
    let z = read_f32(this + 0xB4);
    let speed = read_u32(entry + 4);
    write_f32(this + 0x398, y);
    write_f32(this + 0x39C, z);
    write_f32(this + 0x394, x);
    write_u32(this + 0x3A0, speed);
    write_u8(this + 0x3A4, 1);
    1
}

/// Advances the timer at `+0x69C` and changes state when it reaches the limit.
///
/// # Original (untabled)
/// - Address: `0x8074FBD0` (`d_basesNP`), 72 bytes.
pub unsafe fn advance_timer_8074fbd0(this: usize) {
    let timer = read_f32(this + 0x69C);
    let step = read_f32(platform::rel(0x807C_E700usize));
    let limit = read_f32(platform::rel(0x807C_E6C8usize));
    let timer = fadds(f64::from(timer), f64::from(step));
    write_f32(this + 0x69C, timer);
    if timer >= limit {
        write_f32(this + 0x69C, limit);
        change_state(this, platform::rel(0x8083_1B78u32));
    }
}

/// Initialises the actor from its spawn flags.
///
/// # Original (untabled)
/// - Address: `0x80752240` (`d_basesNP`), 580 bytes.
pub unsafe fn initialise_80752240(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let states = platform::rel(0x8083_1EC0u32);
    let constants = platform::rel(0x807C_E7C8usize);
    let depth = read_f32(constants + 0x44);
    let flags = read_u32(this + 4);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let start = read_f32(constants + 0x48);
    let kind = (flags >> 12) & 3;
    let range = (flags >> 4) & 0xF;
    write_f32(this + 0xB4, depth);
    write_f32(this + 0x464, x);
    write_f32(this + 0x468, y);
    write_f32(this + 0x46C, depth);
    write_u8(this + 0x348, ((flags >> 8) & 0xF) as u8);
    write_u32(this + 0x4B0, flags & 0xF);
    write_u32(this + 0x4AC, flags >> 24);
    write_f32(this + 0x4A0, start);
    write_u32(this + 0x4B4, kind);
    if kind == 3 {
        write_u32(this + 0x4B4, 0);
    }
    let random = platform::guest_fn!(0x800B_2F10, fn(f32) -> f32);
    for index in 0..4 {
        let value = random(read_f32(constants + 0x4C));
        write_f32(this + 0x488 + index * 4, value);
    }
    call1(platform::rel(0x8075_25E0usize), this as u32);

    let axis = if read_u32(this + 0x4B0) == 0 { 0xB0 } else { 0xAC };
    let centre = read_f32(this + axis);
    let magic = read_f64(constants + 0x58);
    let cells = fsubs(unsigned_bits(range), magic);
    let size = read_f32(constants + 0x50);
    write_f32(this + 0x484, centre);
    let extent = fmuls(f64::from(size), f64::from(cells));
    write_f32(this + 0x480, fsubs(f64::from(centre), f64::from(extent)));
    write_f32(this + 0x47C, fadds(f64::from(centre), f64::from(extent)));

    write_f32(stack, read_f32(this + 0xAC));
    let manager = read_u32(0x8042_A100);
    write_f32(stack + 4, read_f32(this + 0xB0));
    write_f32(stack + 8, read_f32(this + 0xB4));
    let colour = read_u32(this + 0x4B4);
    let radius = read_f32(constants + 56 + colour.wrapping_shl(2) as usize);
    write_f32(stack + 0xC, radius);
    write_f32(stack + 0x10, radius);
    write_u8(stack + 0x19, 0);
    write_u8(stack + 0x18, colour.wrapping_add(3) as u8);
    let light = call2(0x800E_B5C0, manager, stack as u32);
    write_u32(this + 0x4A4, light);

    if range == 0 {
        write_u32(this + 0x4B0, 2);
        change_state(this, states.wrapping_add(16));
    } else if read_u32(this + 0x4B0) == 0 {
        change_state(this, states.wrapping_add(80));
    } else {
        change_state(this, states.wrapping_add(144));
    }
    1
}

/// Initialises the beam: its position, limits, light and first state.
///
/// # Original (untabled)
/// - Address: `0x80753380` (`d_basesNP`), 760 bytes.
pub unsafe fn initialise_80753380(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let states = platform::rel(0x8083_1F80u32);
    let flags = read_u32(this + 4);
    let camera = read_u32(0x8042_9DD0);
    let constants = platform::rel(0x807C_E858usize);
    let get = platform::guest_fn!(0x8007_89A0, fn(u32) -> f32);
    let x = get(camera);
    let depth = read_f32(constants + 0x30);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0xAC, x);
    write_f32(this + 0xB4, depth);
    write_f32(this + 0x1A484, x);
    write_f32(this + 0x1A488, y);
    write_f32(this + 0x1A48C, depth);
    let camera = read_u32(0x8042_9DD0);
    let left = get(camera);
    let get_right = platform::guest_fn!(0x8007_8B40, fn(u32) -> f32);
    let right = get_right(camera);
    let width = (flags & 0xF).wrapping_add(1);
    let height = ((flags >> 4) & 0xF).wrapping_add(1);
    let span = fsubs(f64::from(right), f64::from(left));
    let magic = read_f64(constants + 0x40);
    let width = fsubs(unsigned_bits(width), magic);
    let unit = read_f32(constants + 0x38);
    let height = fsubs(unsigned_bits(height), magic);
    let scale = read_f32(constants + 0x34);
    write_f32(this + 0x1A4BC, span);
    let width = fmuls(f64::from(unit), f64::from(width));
    let height = fmuls(f64::from(unit), f64::from(height));
    let width = fmuls(f64::from(scale), f64::from(width));
    let height = fmuls(f64::from(scale), f64::from(height));
    write_f32(this + 0x1A4C0, width);
    let to_unsigned = platform::guest_fn!(0x802D_CC4C, fn(f32) -> u32);
    let duration = to_unsigned(height);

    let on_time = (flags >> 8) & 0xF;
    let off_time = ((flags >> 12) & 0xF) * 30;
    let start_off = (flags >> 19) & 1;
    let colour = (flags >> 16) & 7;
    write_u32(this + 0x1A4A0, duration);
    let on_time = on_time * 30;
    write_u32(this + 0x1A490, off_time);
    write_u32(this + 0x1A494, on_time);
    let width = read_f32(constants + 16 + colour as usize * 4);
    write_u32(this + 0x1A49C, colour);
    write_u32(this + 0x1A4A4, start_off);
    let switched = read_u8(0x8042_9D19);
    write_u8(this + 0x1A4B4, switched);
    write_f32(this + 0x1A4B0, width);
    if start_off == 0 {
        let y = read_f32(this + 0x1A488);
        let magic = read_f64(constants + 0x40);
        write_f32(this + 0x1A4AC, y);
        let length = fsubs(unsigned_bits(duration), magic);
        write_f32(this + 0x1A4A8, fadds(f64::from(y), f64::from(length)));
    } else {
        let y = read_f32(this + 0x1A488);
        let magic = read_f64(constants + 0x40);
        write_f32(this + 0x1A4A8, y);
        let length = fsubs(unsigned_bits(duration), magic);
        write_f32(this + 0x1A4AC, fsubs(f64::from(y), f64::from(length)));
    }

    let light = stack + 0xC;
    write_f32(light, read_f32(this + 0xAC));
    let scale = read_f32(constants + 0x34);
    write_f32(light + 4, read_f32(this + 0xB0));
    let manager = read_u32(0x8042_A100);
    write_f32(light + 8, read_f32(this + 0xB4));
    write_f32(light + 0xC, read_f32(this + 0x1A4BC));
    let height = read_f32(this + 0x1A4C0);
    let height = fadds(f64::from(scale), f64::from(height));
    write_u8(stack + 0x25, 0);
    write_f32(light + 0x10, height);
    write_u8(stack + 0x24, 0);
    let handle = call2(0x800E_B5C0, manager, light as u32);
    write_u32(this + 0x1A4B8, handle);

    write_f32(stack, read_f32(this + 0xAC));
    let margin = read_f32(constants + 0x3C);
    write_f32(stack + 4, read_f32(this + 0xB0));
    write_f32(stack + 8, read_f32(this + 0xB4));
    let height = read_f32(this + 0x1A4C0);
    write_f32(this + 0x1A4C0, fsubs(f64::from(height), f64::from(margin)));
    let y = read_f32(stack + 4);
    write_f32(stack + 4, fsubs(f64::from(y), f64::from(margin)));
    let setup = platform::guest_fn!(0x800E_BBE0, fn(u32, u32, u32, u32, f32));
    setup((this + 0x514) as u32, (this + 0xAC) as u32, 1, 0, read_f32(this + 0x1A4BC));
    let beam_width = read_f32(this + 0x1A4BC);
    let beam_height = read_f32(this + 0x1A4C0);
    let setup = platform::guest_fn!(0x800E_AA00, fn(u32, u32, u32, u32, f32, f32));
    setup((this + 0x3D0) as u32, stack as u32, 90, 1, beam_width, beam_height);

    if read_u8(this + 0x1A4B4) != 0 {
        let switches = read_u32(0x8042_A078) as usize;
        let mask_low = read_u32(0x8042_9D20);
        let high = read_u32(switches);
        let low = read_u32(switches + 4);
        let mask_high = read_u32(0x8042_9D24);
        if (high & mask_low) == 0 && (low & mask_high) == 0 {
            change_state(this, states.wrapping_add(16));
        } else {
            change_state(this, states.wrapping_add(80));
        }
    } else {
        let start_off = read_u32(this + 0x1A4A4);
        write_u8(this + 0x348, start_off as u8);
        change_state(this, states.wrapping_add(144));
    }
    1
}

/// The address of the name of a resource entry, or 0.
unsafe fn resource_name(entry: usize) -> u32 {
    let offset = read_u32(entry + 8);
    if offset != 0 {
        (entry as u32).wrapping_add(offset)
    } else {
        0
    }
}

/// Model callback: turns two named joints with the actor's angles.
///
/// # Original (untabled)
/// - Address: `0x80756AF0` (`d_basesNP`), 376 bytes.
pub unsafe fn turn_joints_80756af0(this: usize, _arg4: u32, joint: u32, resource: u32) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let rotation = stack + 8;
    let entry = call2(0x8023_B300, resource, _arg4) as usize;
    if call2(0x802E_1AB4, resource_name(entry), platform::rel(0x8081_39C4u32)) == 0 {
        let owner = read_u32(this + 4) as usize;
        let roll = read_u16(owner + 0x104) as i16;
        let pitch = read_u16(owner + 0x100);
        let yaw = read_u16(owner + 0x102);
        let degrees = (-i32::from(roll)).wrapping_mul(90) / 16384;
        let magic = read_f64(platform::rel(0x807C_E9C0usize));
        write_u16(stack, pitch);
        write_u16(stack + 2, yaw);
        write_u16(stack + 4, roll as u16);
        let turn = fsubs(signed_bits(degrees), magic);
        call2(0x8024_1710, joint, rotation as u32);
        let value = read_f32(rotation);
        write_f32(rotation, fsubs(f64::from(value), f64::from(turn)));
        call2(0x8024_1AA0, joint, rotation as u32);
    }
    if call2(0x802E_1AB4, resource_name(entry), platform::rel(0x8081_39CCu32)) == 0 {
        call2(0x8024_1710, joint, rotation as u32);
        let owner = read_u32(this + 4) as usize;
        let angle = i32::from(read_u16(owner + 0x62A) as i16);
        let magic = read_f64(platform::rel(0x807C_E9C0usize));
        let value = read_f32(rotation);
        let degrees = angle.wrapping_mul(90) / 16384;
        let turn = fsubs(signed_bits(degrees), magic);
        write_f32(rotation, fadds(f64::from(value), f64::from(turn)));
        call2(0x8024_1AA0, joint, rotation as u32);
    }
}

/// Handles message `id` for the message window actor.
///
/// # Original (untabled)
/// - Address: `0x8075B920` (`d_basesNP`), 576 bytes.
pub unsafe fn handle_message_8075b920(this: usize, id: i32, flag: u32) {
    if id == -1 {
        return;
    }
    if flag != 0 {
        match id {
            74 => write_u32(this + 0x1A4, 1),
            72 => {
                call1(platform::rel(0x8075_BD20usize), this as u32);
            }
            89 => write_u32(this + 0x1AC, 20),
            142 => {
                let manager = read_u32(0x8042_A1A0);
                if call1(platform::rel(0x8079_B260usize), manager) != 0 {
                    write_u32(this + 0x1A4, 0);
                    write_u32(this + 0x1AC, 20);
                }
            }
            144 => {
                let manager = read_u32(0x8042_A1A0);
                if call1(platform::rel(0x8079_B260usize), manager) != 0 {
                    call1(platform::rel(0x8075_BF70usize), this as u32);
                }
            }
            _ => {}
        }
    }
    match id {
        74 => {
            let manager = read_u32(0x8042_A1A0);
            let found = call1(platform::rel(0x8079_B260usize), manager);
            if found != 0 && call1(0x8010_1090, found) != 0 {
                actor_virtual(this, 0x68);
            } else if call1(platform::rel(0x8075_C070usize), this as u32) != 0 {
                actor_virtual(this, 0x68);
            }
        }
        72 => {
            actor_virtual(this, 0x68);
        }
        89 => {
            let timer = read_u32(this + 0x1AC);
            if (timer as i32) > 0 {
                write_u32(this + 0x1AC, timer.wrapping_sub(1));
            } else {
                call3(platform::rel(0x8075_BE90usize), this as u32, 0, 1);
                call1(platform::rel(0x8075_BF70usize), this as u32);
                actor_virtual(this, 0x68);
            }
        }
        142 => {
            let manager = read_u32(0x8042_A1A0);
            if call1(platform::rel(0x8079_B260usize), manager) == 0 {
                actor_virtual(this, 0x68);
            } else if (read_u32(this + 0x1A4) as i32) < 1 {
                let timer = read_u32(this + 0x1AC);
                if (timer as i32) > 0 {
                    write_u32(this + 0x1AC, timer.wrapping_sub(1));
                    write_u32(this + 0x1A4, 1);
                }
            } else if call1(platform::rel(0x8075_C070usize), this as u32) != 0 {
                actor_virtual(this, 0x68);
            }
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Calculates the models at `+0x1AC` and `+0x3C8`.
///
/// # Original (untabled)
/// - Address: `0x8075D240` (`d_basesNP`), 164 bytes.
pub unsafe fn update_models_8075d240(this: usize) -> u32 {
    call2(0x800F_6920, this as u32, 1);
    for index in 0..3u32 {
        let model = this + 0x1AC + index as usize * 64;
        if index <= 1 {
            call1(method_at(model, 0x14), model as u32);
        }
    }
    for index in 0..10 {
        let model = this + 0x3C8 + index * 124;
        call1(method_at(model, 0x14), model as u32);
    }
    1
}

/// Model callback: sets the angle of one named joint.
///
/// # Original (untabled)
/// - Address: `0x8075E250` (`d_basesNP`), 184 bytes.
pub unsafe fn set_joint_angle_8075e250(this: usize, _arg4: u32, joint: u32, resource: u32) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let rotation = locals.as_mut_ptr() as usize;
    let entry = call2(0x8023_B300, resource, _arg4) as usize;
    if call2(0x802E_1AB4, resource_name(entry), platform::rel(0x8081_4A28u32)) == 0 {
        call2(0x8024_1710, joint, rotation as u32);
        let owner = read_u32(this + 4) as usize;
        let angle = read_u32(owner + 0x3B0) as i32;
        let magic = read_f64(platform::rel(0x807C_EC98usize));
        let degrees = angle.wrapping_mul(90) / 16384;
        write_f32(rotation, fsubs(signed_bits(degrees), magic));
        call2(0x8024_1AA0, joint, rotation as u32);
    }
}

/// Restarts the animation at `+anim` of the model at `+0x1AC` and plays `sound`.
unsafe fn play_animation_8075f590(this: usize, anim: usize, rate_offset: usize, sound: u32) {
    let constants = platform::rel(0x807C_ECE8usize);
    call2(0x8016_8520, (this + 0x1AC) as u32, 0);
    let set = method_at(this + 0x1AC, 0x18);
    call2(set, (this + 0x1AC) as u32, (this + anim) as u32);
    let speed = platform::guest_fn!(0x8016_8FE0, fn(u32, f32));
    speed((this + anim) as u32, read_f32(constants + 0x20));
    let rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    rate((this + anim) as u32, read_f32(constants + rate_offset));
    play_sound(sound, this + 0xAC);
}

/// Handles message `id` for this actor's animations.
///
/// # Original (untabled)
/// - Address: `0x8075F590` (`d_basesNP`), 1000 bytes.
pub unsafe fn handle_message_8075f590(this: usize, id: i32, flag: u32) {
    if id == -1 {
        return;
    }
    if call1(0x800F_60E0, this as u32) == 0 {
        write_u8(this + 0x139, 1);
        return;
    }
    if flag != 0 {
        match id {
            95 => {
                let mut start = false;
                if call1(0x800F_D800, this as u32) == 4 {
                    start = call1(0x800F_D820, this as u32) == 4 || call1(0x800F_D820, this as u32) == 7;
                }
                if start {
                    write_u8(this + 0x2A0, 0);
                    play_animation_8075f590(this, 0x1F0, 0x24, 34);
                } else {
                    actor_virtual(this, 0x68);
                }
            }
            17 => {
                if call2(0x8016_2D50, 644, 0) == 0 {
                    write_u32(this + 0x2B4, 60);
                } else {
                    write_u32(this + 0x2B4, 1);
                }
            }
            19 => {
                if read_u8(this + 0x2A0) == 0 {
                    play_animation_8075f590(this, 0x1B8, 0x2C, 32);
                }
            }
            20 => play_animation_8075f590(this, 0x1F0, 0x24, 34),
            18 => play_animation_8075f590(this, 0x228, 0x24, 33),
            _ => {}
        }
    }
    match id {
        17 => {
            let timer = read_u32(this + 0x2B4);
            if timer == 1 {
                if read_u8(this + 0x2A0) == 0 {
                    play_animation_8075f590(this, 0x1B8, 0x2C, 32);
                }
                write_u32(this + 0x2B4, read_u32(this + 0x2B4).wrapping_sub(1));
            } else if (timer as i32) > 0 {
                write_u32(this + 0x2B4, timer.wrapping_sub(1));
            } else if call1(0x8016_9020, (this + 0x1B8) as u32) != 0 || read_u8(this + 0x2A0) != 0 {
                write_u8(this + 0x2A0, 1);
                write_u8(this + 0x139, 1);
            }
        }
        19 => {
            if call1(0x8016_9020, (this + 0x1B8) as u32) != 0 || read_u8(this + 0x2A0) != 0 {
                write_u8(this + 0x2A0, 1);
                write_u8(this + 0x139, 1);
            }
        }
        20 => {
            if call1(0x8016_9020, (this + 0x1F0) as u32) != 0 {
                write_u8(this + 0x2A0, 0);
                write_u8(this + 0x139, 1);
            }
        }
        18 => {
            write_u8(this + 0x2A0, 1);
            write_u8(this + 0x139, 1);
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Follows the actor's path while it is on screen and turns back at its ends.
///
/// # Original (untabled)
/// - Address: `0x80764FA0` (`d_basesNP`), 468 bytes.
pub unsafe fn move_along_path_80764fa0(this: usize) {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let delay = read_u32(this + 0x480);
    if delay != 0 {
        if (delay as i32) > 0 {
            write_u32(this + 0x480, delay.wrapping_sub(1));
        }
        return;
    }
    call1(0x8006_CC00, this as u32);
    call1(0x8006_CD40, this as u32);
    let passed = {
        let limit = read_f32(this + 0x460);
        (limit > read_f32(this + 0x454) && read_f32(this + 0xAC) >= limit && read_f32(this + 0xB8) < limit) || {
            let limit = read_f32(this + 0x460);
            limit <= read_f32(this + 0x454) && read_f32(this + 0xAC) <= limit && read_f32(this + 0xB8) > limit
        }
    };
    if passed {
        let first = stack + 0x30;
        let second = stack + 0x24;
        let third = stack + 0x18;
        let fourth = stack + 0xC;
        let difference = stack;
        let get_position = platform::rel(0x8076_57F0usize);
        call2(get_position, first as u32, this as u32);
        write_f32(this + 0xAC, read_f32(first));
        write_f32(this + 0xB0, read_f32(first + 4));
        write_f32(this + 0xB4, read_f32(first + 8));
        call2(get_position, second as u32, this as u32);
        write_f32(this + 0xB8, read_f32(second));
        write_f32(this + 0xBC, read_f32(second + 4));
        write_f32(this + 0xC0, read_f32(second + 8));
        call2(platform::rel(0x8076_5860usize), third as u32, this as u32);
        call2(get_position, fourth as u32, this as u32);
        let z = read_f32(third + 8);
        let z_from = read_f32(fourth + 8);
        let y = read_f32(third + 4);
        let dz = fsubs(f64::from(z), f64::from(z_from));
        let y_from = read_f32(fourth + 4);
        let x = read_f32(third);
        let x_from = read_f32(fourth);
        let dy = fsubs(f64::from(y), f64::from(y_from));
        write_f32(difference + 8, dz);
        let dx = fsubs(f64::from(x), f64::from(x_from));
        write_f32(difference + 4, dy);
        write_f32(difference, dx);
        call2(0x800F_6410, this as u32, difference as u32);
        let wait = read_u16(platform::rel(0x8081_5998usize)) as i16;
        write_u32(this + 0x480, i32::from(wait) as u32);
    }

    let manager = read_u32(0x8042_A1A0);
    if call1(platform::rel(0x8079_95A0usize), manager) == 1 {
        return;
    }
    if read_u8(manager as usize + 0x18C) != 0 && call1(platform::rel(0x8079_95C0usize), manager) == 1 {
        return;
    }
    let behind = {
        let start = read_f32(this + 0x454);
        (start > read_f32(this + 0x46C) && read_f32(this + 0xAC) < start) || {
            let start = read_f32(this + 0x454);
            start < read_f32(this + 0x46C) && read_f32(this + 0xAC) > start
        }
    };
    if behind {
        call1(platform::rel(0x8076_5200usize), this as u32);
    }
}

/// PowerPC `divw`: no trap on a zero divisor or on overflow.
fn divw(a: i32, b: i32) -> i32 {
    a.checked_div(b).unwrap_or(if a < 0 { -1 } else { 0 })
}

/// Steps the five swinging parts, 56 bytes apart from `+0xDE8`.
///
/// # Original (untabled)
/// - Address: `0x807652A0` (`d_basesNP`), 1028 bytes.
pub unsafe fn step_swings_807652a0(this: usize) {
    let magic = read_f64(platform::rel(0x807C_EF10usize));
    let constants = platform::rel(0x8081_5960usize);
    let low_at = platform::rel(0x807C_EF08usize);
    let high_at = platform::rel(0x807C_EF20usize);
    let atan2 = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> u32);
    for index in 0..5usize {
        let part = this + index * 56;
        match read_u32(part + 0xDE8) {
            0 => {
                let source = if read_u8(part + 0xE04) != 0 { 0x460 } else { 0x454 };
                write_f32(part + 0xDEC, read_f32(this + source));
                write_f32(part + 0xDF0, read_f32(this + source + 4));
                write_f32(part + 0xDF4, read_f32(this + source + 8));
                let angle = read_f32(part + 0xE00);
                write_f32(part + 0xDF4, angle);
                let direction: i32 = if read_u8(part + 0xE04) != 0 { -1 } else { 1 };
                let step = read_f32(constants + 0x30);
                let direction = fsubs(signed_bits(direction), magic);
                write_f32(part + 0xE14, fmuls(f64::from(direction), f64::from(step)));

                let a = read_f32(part + 0xDF4);
                let b = read_f32(part + 0xE00);
                let c = read_f32(part + 0xDEC);
                let dy = fsubs(f64::from(a), f64::from(b));
                let d = read_f32(part + 0xDF8);
                let dx = fsubs(f64::from(c), f64::from(d));
                let result = atan2(dx, dy);
                write_u32(part + 0xE08, result as i16 as i32 as u32);

                let a = read_f32(part + 0xE00);
                let b = read_f32(part + 0xDF4);
                let c = read_f32(part + 0xDF8);
                let dy = fsubs(f64::from(a), f64::from(b));
                let d = read_f32(part + 0xDEC);
                let dx = fsubs(f64::from(c), f64::from(d));
                let result = atan2(dx, dy);
                write_u32(part + 0xE0C, result as i16 as i32 as u32);

                if index == 0 {
                    let factor = read_f32(if read_u8(part + 0xE04) != 0 { low_at } else { high_at });
                    let swing = i32::from(read_u16(constants + 0x3A) as i16);
                    let angle = read_u32(part + 0xE08) as i32;
                    let offset = fmuls(f64::from(factor), f64::from(fsubs(signed_bits(swing), magic)));
                    let value = fadds(f64::from(fsubs(signed_bits(angle), magic)), f64::from(offset));
                    write_u32(part + 0xE08, fctiwz(value));
                    let factor = read_f32(if read_u8(part + 0xE04) != 0 { high_at } else { low_at });
                    let swing = i32::from(read_u16(constants + 0x3A) as i16);
                    let angle = read_u32(part + 0xE0C) as i32;
                    let offset = fmuls(f64::from(factor), f64::from(fsubs(signed_bits(swing), magic)));
                    let value = fadds(f64::from(fsubs(signed_bits(angle), magic)), f64::from(offset));
                    write_u32(part + 0xE0C, fctiwz(value));
                }
                let length = read_f32(part + 0xDF8);
                let speed = read_f32(part + 0xE14);
                write_f32(part + 0xDF8, fadds(f64::from(length), f64::from(speed)));
                write_u32(part + 0xDE8, 1);
            }
            1 => {
                let length = read_f32(part + 0xDF8);
                let speed = read_f32(part + 0xE14);
                write_f32(part + 0xDF8, fadds(f64::from(length), f64::from(speed)));
                let reverse = read_u8(part + 0xE04);
                let reached = (reverse != 0 && read_f32(part + 0xDF8) < read_f32(part + 0xDEC))
                    || (reverse == 0 && read_f32(part + 0xDF8) > read_f32(part + 0xDEC));
                if reached {
                    write_f32(part + 0xDF8, read_f32(part + 0xDEC));
                    write_u32(part + 0xDE8, 2);
                }
            }
            2 => {
                if read_u8(part + 0xE04) != 0 {
                    let step = i32::from(read_u16(constants + 0x48) as i16);
                    write_u16(part + 0xE1C, step as u16);
                    let from = read_u32(part + 0xE08) as i32;
                    let to = read_u32(part + 0xE0C) as i32;
                    write_u32(part + 0xE10, divw(to.wrapping_sub(from), step) as u32);
                } else {
                    let step = i32::from(read_u16(constants + 0x48) as i16);
                    let factor = read_f32(constants + 0x50);
                    let step = fsubs(signed_bits(step), magic);
                    let step = fctiwz(fmuls(f64::from(step), f64::from(factor))) as u16;
                    write_u16(part + 0xE1C, step);
                    let to = read_u32(part + 0xE0C) as i32;
                    let from = read_u32(part + 0xE08) as i32;
                    let distance = to.wrapping_add(0xFFFF).wrapping_sub(from);
                    write_u32(part + 0xE10, divw(distance, i32::from(step as i16)) as u32);
                }
                write_u32(part + 0xDE8, 3);
                let factor = read_f32(if read_u8(part + 0xE04) != 0 { low_at } else { high_at });
                let steps = i32::from(read_u16(part + 0xE1C) as i16);
                let range = read_f32(constants + 0x4C);
                let total = fmuls(f64::from(factor), f64::from(range));
                let steps = fsubs(signed_bits(steps), magic);
                write_f32(part + 0xE18, (f64::from(total) / f64::from(steps)) as f32);
            }
            3 => {
                let angle = read_u32(part + 0xE08);
                let step = read_u32(part + 0xE10);
                write_u32(part + 0xE08, angle.wrapping_add(step));
                let value = read_f32(part + 0xE00);
                let speed = read_f32(part + 0xE18);
                write_f32(part + 0xE00, fadds(f64::from(value), f64::from(speed)));
                let reverse = read_u8(part + 0xE04);
                let finished = if reverse != 0 {
                    (read_u32(part + 0xE0C) as i32) <= (read_u32(part + 0xE08) as i32)
                } else {
                    let to = read_u32(part + 0xE0C) as i32;
                    let angle = read_u32(part + 0xE08) as i32;
                    to.wrapping_add(0xFFFF) <= angle
                };
                if finished {
                    if reverse == 0 {
                        write_f32(part + 0xE00, read_f32(this + 0x45C));
                    }
                    let flipped = u8::from(read_u8(part + 0xE04) == 0);
                    write_u8(part + 0xE04, flipped);
                    write_u32(part + 0xDE8, 0);
                }
            }
            _ => {}
        }
    }
}

/// One-time set-up of a four-float vector.
///
/// # Original (untabled)
/// - Address: `0x807679E0` (`d_basesNP`), 76 bytes.
pub unsafe fn init_static_vector_807679e0() {
    let guard = platform::rel(0x8083_26F8usize);
    let constants = platform::rel(0x807C_EF88usize);
    if read_u8(guard) != 0 {
        return;
    }
    let target = platform::rel(0x8081_5C3Cusize);
    let a = read_f32(constants);
    let b = read_f32(constants + 4);
    let c = read_f32(constants + 8);
    let d = read_f32(constants + 0xC);
    write_f32(target, a);
    write_f32(target + 4, b);
    write_f32(target + 8, c);
    write_f32(target + 0xC, d);
    write_u8(guard, 1);
}

/// Moves all three scale components by the speed at `+0x1F4`.
unsafe fn grow_scale_8076ab30(this: usize, scale_x: f32) {
    let speed = read_f32(this + 0x1F4);
    let scale_z = read_f32(this + 0xE4);
    let x = fadds(f64::from(scale_x), f64::from(speed));
    let scale_y = read_f32(this + 0xE0);
    let z = fadds(f64::from(scale_z), f64::from(speed));
    let y = fadds(f64::from(scale_y), f64::from(speed));
    write_f32(this + 0xDC, x);
    write_f32(this + 0xE0, y);
    write_f32(this + 0xE4, z);
}

/// Handles message `id` for the growing and shrinking object.
///
/// # Original (untabled)
/// - Address: `0x8076AB30` (`d_basesNP`), 740 bytes.
pub unsafe fn handle_message_8076ab30(this: usize, id: i32, flag: u32) {
    let constants = platform::rel(0x807C_F050usize);
    if id == -1 {
        return;
    }
    if flag != 0 && id == 113 {
        match (read_u32(this + 4) >> 16) & 0xFF {
            1 => {
                if read_u8(this + 0x124) != 0 && read_f32(this + 0xDC) >= read_f32(this + 0x1F8) {
                    actor_virtual(this, 0x68);
                } else {
                    write_u8(this + 0x124, 1);
                    let rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
                    rate((this + 0x1B4) as u32, read_f32(constants + 0x34));
                    let speed = platform::guest_fn!(0x8016_8FE0, fn(u32, f32));
                    speed((this + 0x1B4) as u32, read_f32(constants + 0x30));
                    let size = read_f32(this + 0x1F8);
                    let frames = read_f32(constants + 0x3C);
                    write_f32(this + 0x1F4, (f64::from(size) / f64::from(frames)) as f32);
                    let start = platform::guest_fn!(platform::rel(0x8076_AFE0usize), fn(u32, f32));
                    start(this as u32, size);
                    play_sound(113, this + 0xAC);
                    play_sound(111, this + 0xAC);
                    write_u32(this + 0x204, 30);
                }
            }
            2 => {
                if read_u8(this + 0x124) == 0 {
                    actor_virtual(this, 0x68);
                } else {
                    play_sound(112, this + 0xAC);
                    let size = read_f32(this + 0x1F8);
                    let frames = read_f32(constants + 0x3C);
                    let size = -size;
                    write_f32(this + 0x1F4, (f64::from(size) / f64::from(frames)) as f32);
                    let start = platform::guest_fn!(platform::rel(0x8076_B040usize), fn(u32, f32));
                    start(this as u32, size);
                }
            }
            3 => {}
            _ => write_f32(this + 0x1F4, read_f32(constants + 0x30)),
        }
    }
    match id {
        113 => match (read_u32(this + 4) >> 16) & 0xFF {
            1 => {
                let scale = read_f32(this + 0xDC);
                if scale >= read_f32(this + 0x1F8) {
                    actor_virtual(this, 0x68);
                } else {
                    grow_scale_8076ab30(this, scale);
                }
            }
            2 => {
                let scale = read_f32(this + 0xDC);
                if scale <= read_f32(constants + 0x38) {
                    write_u8(this + 0x124, 0);
                    actor_virtual(this, 0x68);
                } else {
                    grow_scale_8076ab30(this, scale);
                }
            }
            _ => {
                actor_virtual(this, 0x68);
            }
        },
        155 => {
            let manager = read_u32(0x8042_A27C);
            if call2(0x8010_5EE0, manager, 113) != 0 {
                let timer = read_u32(this + 0x204);
                if (timer as i32) > 0 {
                    write_u32(this + 0x204, timer.wrapping_sub(1));
                } else {
                    actor_virtual(this, 0x68);
                }
            }
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Asks the effect manager to start effect 38 for this actor.
unsafe fn start_effect_8076ba70(this: usize) {
    let method = method_at(this + 0x60, 0x84);
    let manager = read_u32(0x8042_A26C);
    let value = call1(method, this as u32);
    call6(0x8010_3310, manager, 38, (this + 0x1A8) as u32, value, 0, 0);
}

/// Handles message `id` for the two-model object.
///
/// # Original (untabled)
/// - Address: `0x8076BA70` (`d_basesNP`), 836 bytes.
pub unsafe fn handle_message_8076ba70(this: usize, id: i32, flag: u32) {
    let constants = platform::rel(0x807C_F0C8usize);
    if id == -1 {
        return;
    }
    let rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    let speed = platform::guest_fn!(0x8016_8FE0, fn(u32, f32));
    let active = platform::rel(0x8083_278Cusize);
    if flag != 0 && id == 60 {
        let matches = call1(0x800F_D2E0, this as u32) == 0 || {
            let low = read_u32(this + 4) & 0xFF;
            read_u32(active) == low
        };
        if matches && call1(0x800F_D920, this as u32) != 0 {
            write_u8(this + 0x21C, 1);
            rate((this + 0x1E8) as u32, read_f32(constants + 0x18));
            let frame = read_f32(this + 0x210);
            let back = read_f32(constants + 0x14);
            speed((this + 0x1E8) as u32, fsubs(f64::from(frame), f64::from(back)));
            let low = read_u32(this + 4) & 0xFF;
            if read_u32(active) == low {
                write_u8(this + 0x254, 1);
                rate((this + 0x220) as u32, read_f32(constants + 0x18));
                let frame = read_f32(this + 0x248);
                let back = read_f32(constants + 0x14);
                speed((this + 0x220) as u32, fsubs(f64::from(frame), f64::from(back)));
            }
            start_effect_8076ba70(this);
            play_sound(38, this + 0xAC);
        }
    } else if flag != 0 && id == 97 {
        let low = read_u32(this + 4) & 0xFF;
        if read_u32(active) == low
            && call1(0x800F_D8A0, this as u32) == 0
            && (read_u32(this + 4) >> 16) != 0
        {
            rate((this + 0x1E8) as u32, read_f32(constants + 0x14));
            speed((this + 0x1E8) as u32, read_f32(constants + 0x10));
            write_u8(this + 0x21C, 1);
            rate((this + 0x220) as u32, read_f32(constants + 0x14));
            speed((this + 0x220) as u32, read_f32(constants + 0x10));
            write_u8(this + 0x254, 1);
            write_u8(this + 0x124, 1);
            start_effect_8076ba70(this);
            play_sound(37, this + 0xAC);
            play_sound(31, this + 0xAC);
            write_u32(this + 0x284, 60);
        } else {
            actor_virtual(this, 0x68);
        }
    }
    match id {
        3 => {
            actor_virtual(this, 0x68);
        }
        97 => {
            if call1(0x8016_9020, (this + 0x1E8) as u32) != 0 {
                let timer = read_u32(this + 0x284);
                if (timer as i32) > 0 {
                    write_u32(this + 0x284, timer.wrapping_sub(1));
                } else {
                    actor_virtual(this, 0x68);
                }
            }
        }
        60 => {
            if call1(0x800F_D920, this as u32) == 0 {
                write_u8(this + 0x139, 1);
            } else if call1(0x8016_9020, (this + 0x1E8) as u32) != 0 {
                let low = read_u32(this + 4) & 0xFF;
                if read_u32(active) == low {
                    write_u8(this + 0x124, 0);
                    platform::call0(0x800F_B340);
                    let get_kind = platform::guest_fn!(0x800F_B350, fn() -> u32);
                    let kind = get_kind() & 0xFF;
                    let object = read_u32(0x8042_9F7C) as usize;
                    write_u32(object + 0x5C, kind);
                    call1(0x800F_B380, 0);
                }
                write_u8(this + 0x139, 1);
            }
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Reads a resource vector (`name`) scaled by `scale`.
unsafe fn scaled_vector_8076c6d0(source: usize, name: u32, scale_at: usize) -> [f32; 3] {
    let scale = read_f32(scale_at);
    let model = read_u32(0x8042_A18C);
    call3(0x8010_0270, source as u32, model, name);
    [
        fmuls(f64::from(read_f32(source)), f64::from(scale)),
        fmuls(f64::from(read_f32(source + 4)), f64::from(scale)),
        fmuls(f64::from(read_f32(source + 8)), f64::from(scale)),
    ]
}

/// Handles message `id`: on 112, sets the start position and begins the move.
///
/// # Original (untabled)
/// - Address: `0x8076C6D0` (`d_basesNP`), 560 bytes.
pub unsafe fn handle_message_8076c6d0(this: usize, id: i32, flag: u32) {
    // The original's frame of 0xD0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 50]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_F110usize);
    if id == -1 {
        return;
    }
    if flag != 0 && id == 112 {
        let angle = read_f32(constants + 0x44);
        let offset = stack + 0x78;
        write_f32(this + 0x10C, angle);
        let y = read_f32(constants + 0x40);
        let x = read_f32(constants + 0x48);
        write_f32(offset, x);
        write_f32(offset + 4, y);
        write_f32(offset + 8, y);
        call2(0x800F_6410, this as u32, offset as u32);
        let other = call1(platform::rel(0x8076_D280usize), this as u32) != 0;
        let (first_at, first_source, second_at, second_source) = if other {
            (0x50, stack + 0x18, 0x54, stack)
        } else {
            (0x34, stack + 0x54, 0x4C, stack + 0x3C)
        };
        let first = scaled_vector_8076c6d0(first_source, platform::rel(0x8081_68F0u32), constants + first_at);
        let second = scaled_vector_8076c6d0(second_source, platform::rel(0x8081_68F8u32), constants + second_at);
        write_f32(this + 0x19C, fadds(f64::from(first[0]), f64::from(second[0])));
        write_f32(this + 0x1A0, fadds(f64::from(first[1]), f64::from(second[1])));
        write_f32(this + 0x1A4, fadds(f64::from(first[2]), f64::from(second[2])));
        write_u32(this + 0x1A8, 0);
        write_u32(this + 0x198, 15);
    }
    if id == 112 {
        call1(platform::rel(0x8076_C900usize), this as u32);
    } else {
        write_u8(this + 0x139, 1);
    }
}

/// Initialises the object according to the low nibble of its spawn flags.
///
/// # Original (untabled)
/// - Address: `0x8076E860` (`d_basesNP`), 576 bytes.
pub unsafe fn initialise_8076e860(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8076_ECF0usize), this as u32);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let w = read_f32(platform::rel(0x807C_F2A0usize));
    write_f32(this + 0x128, x);
    write_f32(this + 0x12C, y);
    write_f32(this + 0x130, z);
    write_f32(this + 0x134, w);
    let sound = call2(0x8006_C500, 626, 0);
    write_u32(this + 0x1E0, sound);
    call1(platform::rel(0x8076_E660usize), 0);

    let constants = platform::rel(0x8081_6BE8usize);
    let set_mode = platform::rel(0x8076_FBA0usize);
    match read_u32(this + 4) & 0xF {
        1 => {
            write_u8(this + 0x3A0, 1);
            let value = fctiwz(read_f32(constants + 4));
            call2(set_mode, this as u32, value as i16 as i32 as u32);
        }
        0 => {
            let path_at = platform::rel(0x8083_27E4usize);
            let position = stack + 0x24;
            let path = read_u32(path_at);
            call2(0x8010_3C90, position as u32, path);
            write_f32(this + 0xAC, read_f32(position));
            write_f32(this + 0xB0, read_f32(position + 4));
            write_f32(this + 0xB4, read_f32(position + 8));
            let angle = stack + 0x18;
            let path = read_u32(path_at);
            call2(0x8010_3CA0, angle as u32, path);
            call2(0x800F_6410, this as u32, angle as u32);
        }
        2 => {
            let value = read_u16(constants + 0x74) as i16;
            call2(set_mode, this as u32, i32::from(value) as u32);
        }
        3 => {
            let z = read_f32(this + 0x488);
            let y = read_f32(this + 0x484);
            let x = read_f32(this + 0x480);
            let angle_x = read_u16(this + 0x100);
            let angle_z = read_u16(this + 0x104);
            write_f32(this + 0xAC, x);
            write_f32(this + 0xB0, y);
            write_f32(this + 0xB4, z);
            write_u16(this + 0x102, 16383);
            write_u16(this + 0x106, angle_x);
            write_u16(this + 0x108, 16383);
            write_u16(this + 0x10A, angle_z);
        }
        4 => {
            let z = read_f32(this + 0x488);
            let y = read_f32(this + 0x484);
            let x = read_f32(this + 0x480);
            write_f32(this + 0xAC, x);
            let angle_x = read_u16(this + 0x100);
            write_f32(this + 0xB0, y);
            let angle_z = read_u16(this + 0x104);
            write_f32(this + 0xB4, z);
            let lift = read_f32(constants + 0x20);
            write_f32(this + 0xB0, fadds(f64::from(y), f64::from(lift)));
            write_u16(this + 0x102, 16383);
            write_u16(this + 0x106, angle_x);
            write_u16(this + 0x108, 16383);
            write_u16(this + 0x10A, angle_z);
        }
        _ => {}
    }

    let object = call1(0x802B_9210, 64) as usize;
    if object != 0 {
        write_u32(object, platform::rel(0x8081_4A34u32));
        let value = read_f32(platform::rel(0x807C_F2A4usize));
        write_f32(object + 0xC, value);
        write_u32(object + 0x20, 0);
        write_u8(object + 0x28, 0);
    }
    // The original stores through the pointer even when the allocation failed.
    write_u32(this + 0x4B4, object as u32);
    write_u32(object + 0x3C, (constants + 176) as u32);
    call1(platform::rel(0x8077_01C0usize), this as u32);
    let value = read_f32(platform::rel(0x807C_F2A4usize));
    write_f32(this + 0x4BC, value);
    call1(platform::rel(0x8076_EE60usize), this as u32);
    write_u8(this + 0x4C0, 1);
    write_u32(this + 0x478, 0);
    1
}
