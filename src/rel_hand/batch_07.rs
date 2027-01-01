//! `d_basesNP` functions with loops, long shared tails and other odd shapes (batch 07),
//! written by hand from the listings.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call0, call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_i32, read_u16, read_u32,
    read_u8, write_f32, write_u16, write_u32, write_u8,
};

/// Address of the virtual method in `slot` of the table pointed to at `object + table_at`.
unsafe fn vmethod(object: usize, table_at: usize, slot: usize) -> usize {
    let vtable = read_u32(object + table_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Copies three floats, reading all of them (last first) before writing.
unsafe fn copy3(from: usize, to: usize) {
    let z = read_f32(from + 8);
    let y = read_f32(from + 4);
    let x = read_f32(from);
    write_f32(to, x);
    write_f32(to + 4, y);
    write_f32(to + 8, z);
}

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// Single-precision multiply.
fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

/// Builds the name `<base><letter>` until the lookup fails and returns the count.
///
/// # Original (untabled)
/// - Address: `0x80771410` (`d_basesNP`), 220 bytes.
pub unsafe fn count_named_parts_80771410() -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let format = platform::rel(0x8081_7074u32);
    let world = u32::from(read_u8(0x8042_A24D));
    call4(0x802E_16E8, (stack + 24) as u32, 16, format, world + 1);
    let world = u32::from(read_u8(0x8042_A24D));
    call4(0x802E_16E8, (stack + 8) as u32, 16, format, world + 1);
    let manager = read_u32(0x8042_A038);
    let resource = call3(0x800D_F180, manager.wrapping_add(4), (stack + 24) as u32, platform::rel(0x8081_7080u32));
    write_u32(stack, resource);
    if call2(0x8023_9E30, stack as u32, (stack + 8) as u32) != 0 {
        return 1;
    }
    let mut count: u32 = 0;
    loop {
        write_u8(stack + 13, count.wrapping_add(97) as u8);
        write_u8(stack + 14, 0);
        if call2(0x8023_9E30, stack as u32, (stack + 8) as u32) == 0 {
            return count;
        }
        count = count.wrapping_add(1);
    }
}

/// Sets up the world map: its models, routes and path tables.
///
/// # Original (untabled)
/// - Address: `0x80771A10` (`d_basesNP`), 776 bytes.
pub unsafe fn create_world_map_80771a10(this: usize) -> u32 {
    // stwu r1,-0x6060(r1) saves the incoming stack pointer at the frame base.
    let locals = platform::GuestLocal::at_frame_unwritten(0, [0u32; 6168]);
    let frame = locals.as_mut_ptr() as usize;
    write_u32(frame, (frame as u32).wrapping_add(0x6060));
    let stack = frame + 8;
    let constants = platform::rel(0x807C_F388usize);
    let high = this + 0x70000;
    let zero = read_f32(constants + 4);
    let scale = read_f32(constants + 8);
    write_f32(stack + 0x10, zero);
    write_f32(stack + 0x14, zero);
    write_f32(stack + 0x18, zero);
    write_f32(high - 0x3B10, zero);
    write_f32(high - 0x3B0C, zero);
    write_f32(high - 0x3B08, zero);
    write_f32(stack + 4, zero);
    write_f32(stack + 8, zero);
    write_f32(stack + 0xC, zero);
    write_f32(high - 0x3B04, zero);
    write_f32(high - 0x3B00, zero);
    write_f32(high - 0x3AFC, zero);
    write_f32(this + 0xAC, scale);
    write_f32(this + 0xB0, scale);
    write_f32(this + 0xB4, scale);
    let world = call1(platform::rel(0x8077_14F0usize), this as u32) & 0xFF;
    write_u32(this + 0x3388, world);
    let sub_world = u32::from(read_u8(0x8042_A24E));
    write_u32(this + 0x338C, sub_world);
    let count = platform::guest_fn!(platform::rel(0x8077_1410usize), fn() -> u32)();
    let first_record = this + 0x3394;
    write_u32(this + 0x3390, count);

    let mut record = first_record;
    let mut i: i32 = 0;
    while i < read_i32(this + 0x3390) {
        call3(0x800F_35A0, record as u32, read_u32(this + 0x3388), i as u32);
        record += 0x16518;
        i += 1;
    }
    let heap = read_u32(0x8037_7C48);
    call6(0x8016_A960, (this + 0x184) as u32, 0x20000, heap, 0, 32, 0);

    let models = this + 0x1A0;
    let mut record = first_record;
    let mut model = models;
    let mut i: i32 = 0;
    while i < read_i32(this + 0x3390) {
        call3(0x800E_E470, model as u32, read_u32(this + 0x3388), i as u32);
        call3(0x8000_46B4, (stack + 32) as u32, 0, 24576);
        let mut total: u32 = 0;
        let mut group: i32 = 0;
        loop {
            for side in [1u32, 0] {
                let mut out = stack + 32 + (total << 2) as usize;
                let mut k: i32 = 0;
                while k < call3(0x800F_5770, record as u32, side, group as u32) as i32 {
                    let value = call4(0x800F_5730, record as u32, side, group as u32, k as u32);
                    write_u32(out, value);
                    out += 4;
                    total += 1;
                    k += 1;
                }
            }
            group += 1;
            if group >= 192 {
                break;
            }
        }
        call5(
            0x800E_E4D0,
            model as u32,
            (this + 0x184) as u32,
            (stack + 32) as u32,
            total,
            (this + 0xAC) as u32,
        );
        call1(0x800E_FC70, model as u32);
        call1(0x800E_FB50, model as u32);
        record += 0x16518;
        i += 1;
        model += 3064;
    }

    let word = read_u32(constants);
    write_u32(stack, word);
    let node = call3(0x800F_2390, (this + 0x184) as u32, stack as u32, 0);
    write_u32(this + 0x70000 - 0x3BC0, node);
    call1(0x8016_A9B0, (this + 0x184) as u32);
    write_u32(0x8042_A18C, this as u32);

    let mut table = this + 0x60000 - 14348;
    let mut model = models;
    let mut record = first_record;
    let mut i: i32 = 0;
    while i < read_i32(this + 0x3390) {
        call2(0x800F_5420, record as u32, (model + 8) as u32);
        call2(0x800F_54D0, record as u32, (model + 8) as u32);
        call3(0x800F_2D40, table as u32, record as u32, (model + 8) as u32);
        call1(0x800E_E490, model as u32);
        record += 0x16518;
        table += 16136;
        i += 1;
        model += 3064;
    }
    call1(platform::rel(0x8077_5AE0usize), this as u32);
    call1(platform::rel(0x8077_3D70usize), this as u32);
    let mut model = models;
    let mut i: i32 = 0;
    while i < read_i32(this + 0x3390) {
        call1(0x800E_FC70, model as u32);
        call1(0x800E_FB50, model as u32);
        model += 3064;
        i += 1;
    }
    call1(platform::rel(0x8077_58D0usize), this as u32);
    call1(platform::rel(0x8077_1E00usize), this as u32);
    1
}

/// Reacts to the cutscene command, then runs its per-frame part.
///
/// # Original (untabled)
/// - Address: `0x80771E30` (`d_basesNP`), 836 bytes.
pub unsafe fn run_cutscene_command_80771e30(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let manager = read_u32(0x8042_A1AC);
    let first = read_u8(manager as usize + 0x164);
    let command = call1(0x8010_15E0, manager) as i32;
    let sequence = read_u32(0x8042_A284) as usize;
    if command < 0 {
        return;
    }
    let high = this + 0x70000;
    if first != 0 {
        if command == 2 {
            if call1(platform::rel(0x8077_2180usize), this as u32) != 0 {
                call1(platform::rel(0x8077_2EB0usize), this as u32);
                if call1(platform::rel(0x8077_30E0usize), this as u32) != 0 {
                    write_u32(this + 0x337C, 1);
                    call1(platform::rel(0x8077_3120usize), this as u32);
                    call1(platform::rel(0x8077_31E0usize), this as u32);
                    write_u8(this + 0x3384, 1);
                } else {
                    write_u8(this + 0x3384, 0);
                }
            }
        } else if command == 104 {
            let index = read_u32(this + 0x338C);
            let delay = read_u16(0x8031_C9B0 + 0x64) as i16 as u32;
            write_u32(high - 0x3BA4, delay);
            let model = this + index.wrapping_mul(3064) as usize + 416;
            call1(0x800E_F370, model as u32);
        } else if command == 107 {
            write_u32(sequence + 0x604, 7);
            write_u32(sequence + 0x5F4, (this + 0x70000 - 15280) as u32);
            write_u32(sequence + 0x5F0, 0);
            write_u8(sequence + 0x624, 0);
            write_u32(sequence + 0x608, 0);
            write_u32(sequence + 0x71C, 0x8031_C9B0 + 20);
        }
    }

    if command == 2 {
        if read_u8(this + 0x3384) != 0 {
            let step = read_u32(this + 0x337C);
            if step == 0 {
                if call1(platform::rel(0x8077_31A0usize), this as u32) != 0 {
                    write_u32(this + 0x337C, 1);
                }
            } else if step == 1 && call1(platform::rel(0x8077_3200usize), this as u32) != 0 {
                write_u8(this + 0x139, 1);
            }
        } else {
            write_u8(this + 0x139, 1);
        }
    } else if command == 104 {
        let delay = read_i32(high - 0x3BA4);
        if delay > 0 {
            write_u32(high - 0x3BA4, (delay - 1) as u32);
        } else if delay == 0 {
            let actor = call2(0x8016_2D50, 670, 0) as usize;
            let y = read_f32(actor + 0xB4);
            let dy = read_f32(actor + 0x274);
            let x = read_f32(actor + 0xB0);
            let z_sum = fadds(f64::from(y), f64::from(dy));
            let dx = read_f32(actor + 0x270);
            let w = read_f32(actor + 0xAC);
            let dw = read_f32(actor + 0x26C);
            let y_sum = fadds(f64::from(x), f64::from(dx));
            let x_sum = fadds(f64::from(w), f64::from(dw));
            write_f32(high - 0x3BAC, y_sum);
            write_f32(high - 0x3BB0, x_sum);
            write_f32(high - 0x3BA8, z_sum);
            write_u32(sequence + 0x604, 2);
            write_u32(sequence + 0x5F4, (this + 0x70000 - 15280) as u32);
            write_u32(sequence + 0x5F0, 0);
            write_u8(sequence + 0x624, 0);
            write_u32(sequence + 0x608, 0);
            write_u32(sequence + 0x71C, 0x8031_C9B0 + 8);
            write_f32(stack, x_sum);
            write_f32(stack + 4, y_sum);
            write_f32(stack + 8, z_sum);
            write_u32(high - 0x3BA4, 0xFFFF_FFFF);
        }
        let finished = call1(platform::rel(0x8077_5D00usize), this as u32);
        let index = read_u32(this + 0x338C);
        let model = this + index.wrapping_mul(3064) as usize + 416;
        if call1(0x800E_F430, model as u32) != 0 && read_u32(sequence + 0x5F4) == 0 && finished != 0 {
            call1(vmethod(this, 0x60, 0x68), this as u32);
        }
    } else if command == 106 {
        if call1(0x8010_1630, read_u32(0x8042_A1AC)) == 0 {
            let row = call2(0x8010_02C0, this as u32, platform::rel(0x8081_709Cu32));
            let speed = read_f32(platform::rel(0x807C_F38Cusize));
            platform::guest_fn!(platform::rel(0x8077_3EF0usize), fn(u32, u32, u32, u32, f32))(
                this as u32,
                0,
                row,
                1,
                speed,
            );
        }
        call1(vmethod(this, 0x60, 0x68), this as u32);
    } else if command == 107 {
        if read_u32(sequence + 0x5F4) == 0 {
            call1(vmethod(this, 0x60, 0x68), this as u32);
        }
    } else {
        write_u8(this + 0x139, 1);
    }
}

/// Starts the current world's map effects.
///
/// # Original (untabled)
/// - Address: `0x807758D0` (`d_basesNP`), 524 bytes.
pub unsafe fn start_world_effects_807758d0(this: usize) {
    let names = platform::rel(0x8081_7010usize);
    let world = read_u32(this + 0x3388);
    // Position of the current sub-world's model, re-read for every effect.
    let position = |index: u32| (this + index.wrapping_mul(3064) as usize + 424) as u32;
    if world == 2 {
        let index = read_u32(this + 0x338C);
        let (effect, name) = if index == 0 { (26, 584) } else { (27, 592) };
        let manager = read_u32(0x8042_A26C);
        call6(0x8010_3310, manager, effect, position(index), (names + name) as u32, 0, 0);
    } else if world == 4 {
        for (effect, name) in [(28, 600), (29, 608)] {
            let index = read_u32(this + 0x338C);
            let manager = read_u32(0x8042_A26C);
            call6(0x8010_3310, manager, effect, position(index), (names + name) as u32, 0, 0);
        }
    } else if world == 7 {
        for effect in [30, 31] {
            let index = read_u32(this + 0x338C);
            let manager = read_u32(0x8042_A26C);
            call6(0x8010_3310, manager, effect, position(index), (names + 616) as u32, 0, 0);
        }
        let out = (this + 0x70000 - 15120) as u32;
        let index = read_u32(this + 0x338C);
        let manager = read_u32(0x8042_A26C);
        let first = call6(0x8010_3410, manager, 42, position(index), (names + 624) as u32, 0, out);
        let index = read_u32(this + 0x338C);
        write_u32(this + 0x70000 - 0x3B18, first);
        let manager = read_u32(0x8042_A26C);
        let second = call6(0x8010_3410, manager, 42, position(index), (names + 636) as u32, 0, out);
        write_u32(this + 0x70000 - 0x3B14, second);
    } else if world == 8 {
        let index = read_u32(this + 0x338C);
        let manager = read_u32(0x8042_A26C);
        call6(0x8010_3310, manager, 32, position(index), (names + 648) as u32, 0, 0);
    }
}

/// Looks up the world's 30 map objects by name and stores their ids.
///
/// # Original (untabled)
/// - Address: `0x80775AE0` (`d_basesNP`), 208 bytes.
pub unsafe fn cache_map_object_ids_80775ae0(this: usize) {
    for i in 0..30u32 {
        let entry = read_u32(this + 0x3388).wrapping_mul(240).wrapping_add(i * 8);
        let name = read_u32(0x8031_C9B0usize.wrapping_add(entry as usize) + 0x6C);
        let slot = this + (i * 4) as usize + 0x70000 - 0x3B90;
        if call2(0x802E_1AB4, name, platform::rel(0x8081_72A0u32)) == 0 || read_u32(this + 0x338C) != 0 {
            write_u32(slot, 0xFFFF_FFFF);
        } else {
            let found = call3(0x8010_0530, this as u32, name, 0) as usize;
            if found != 0 {
                let id = read_u32(found + 0xC);
                write_u32(slot, id);
            }
        }
    }
}

/// Runs the map object's creation step and its three attached models.
///
/// # Original (untabled)
/// - Address: `0x80776FD0` (`d_basesNP`), 168 bytes.
pub unsafe fn execute_map_80776fd0(this: usize) -> u32 {
    let manager = read_u32(0x8042_A1AC);
    let command = call1(0x8010_15E0, manager);
    let vtable = read_u32(this + 0x60) as usize;
    let flag = u32::from(read_u8(manager as usize + 0x164));
    let method = read_u32(vtable + 0x60) as usize;
    call3(method, this as u32, command, flag);
    let node = read_u32(this + 0x184);
    let map = read_u32(0x8042_A18C);
    call3(0x8010_06C0, map, node, (this + 0xAC) as u32);
    call1(platform::rel(0x8077_72A0usize), this as u32);
    for i in 0..3 {
        let part = this + 488 + i * 56;
        call1(vmethod(part, 0, 0x14), part as u32);
    }
    1
}

/// Runs the start point: its effect, marker model and visibility.
///
/// # Original (untabled)
/// - Address: `0x8077A260` (`d_basesNP`), 588 bytes.
pub unsafe fn execute_start_point_8077a260(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8077_AA30usize), this as u32);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let w = read_f32(platform::rel(0x807C_F5E8usize));
    write_f32(this + 0x128, x);
    write_f32(this + 0x12C, y);
    write_f32(this + 0x130, z);
    write_f32(this + 0x134, w);
    call1(platform::rel(0x8077_AB80usize), this as u32);
    let map = read_u32(0x8042_A18C);
    let index = read_u32(map as usize + 0x338C);
    let model = map.wrapping_add(index.wrapping_mul(3064)).wrapping_add(416);
    call2(0x800F_1710, model, 0);
    if call1(0x800F_D8A0, this as u32) != 0
        && call1(0x800F_D920, this as u32) == 0
        && platform::guest_fn!(0x800F_B350, fn() -> u32)() & 0xFF != 0
    {
        call1(0x800F_B380, 0);
    }
    if (read_u32(this + 4) >> 8) & 0xF != 0 {
        if call1(0x800F_D8A0, this as u32) == 0 || call1(0x800F_D920, this as u32) != 0 {
            call1(platform::rel(0x8077_A4B0usize), this as u32);
        } else if call1(0x800F_D8C0, this as u32) != 0 {
            let settings = read_u32(this + 4);
            write_u32(this + 0x1E8, 0);
            let (name, slot) = if (settings >> 16) & 0xF != 0 {
                (platform::rel(0x8081_8090u32), stack + 4)
            } else {
                (platform::rel(0x8081_8094u32), stack)
            };
            let resource = call1(0x8016_8400, (this + 428) as u32);
            write_u32(slot, resource);
            let node = call2(0x8016_4F00, slot as u32, name);
            call3(0x8016_8230, (this + 428) as u32, node, (stack + 8) as u32);
            let effect = if platform::guest_fn!(0x800F_B3C0, fn() -> u32)() != 0 {
                Some(637)
            } else if platform::guest_fn!(0x800F_B460, fn() -> u32)() != 0 {
                Some(635)
            } else if platform::guest_fn!(0x800F_B410, fn() -> u32)() != 0 {
                Some(636)
            } else {
                None
            };
            if let Some(effect) = effect {
                let owner = read_u32(platform::rel(0x8083_2BD4usize));
                let spawned = call5(0x800F_2A00, effect, this as u32, owner, (stack + 8) as u32, 0);
                write_u32(this + 0x1E4, spawned);
            }
        } else {
            write_u32(this + 0x1E4, 0);
            write_u32(this + 0x1E8, 0);
        }
    } else {
        write_u32(this + 0x1E4, 0);
        write_u32(this + 0x1E8, 0);
        if call1(0x800F_D8A0, this as u32) == 0 {
            call1(platform::rel(0x8077_A850usize), this as u32);
        }
        write_u8(this + 0x124, 0);
    }
    write_u32(this + 0x1FC, 0);
    1
}

/// Deletes the owned object and the array of allocations.
///
/// # Original (untabled)
/// - Address: `0x8077E0A0` (`d_basesNP`), 176 bytes.
pub unsafe fn delete_resources_8077e0a0(this: usize) -> u32 {
    let object = read_u32(this + 0x1CC);
    write_u32(this + 0x218, 0);
    write_u32(this + 0x21C, 0);
    if object != 0 {
        call2(vmethod(object as usize, 0, 8), object, 1);
    }
    write_u32(this + 0x1CC, 0);
    let mut i: i32 = 0;
    while i < read_i32(this + 0x290) {
        let array = read_u32(this + 0x28C) as usize;
        let item = read_u32(array + (i as usize) * 4);
        if item != 0 {
            call1(0x802B_9280, item);
        }
        i += 1;
    }
    call1(0x802B_9280, read_u32(this + 0x28C));
    1
}

/// Moves the map character along its path, one frame.
///
/// # Original (untabled)
/// - Address: `0x8077EA30` (`d_basesNP`), 932 bytes.
pub unsafe fn execute_sub_player_8077ea30(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_F608usize);
    let map = read_u32(0x8042_A18C);
    call1(platform::rel(0x8078_0FA0usize), this as u32);
    call1(0x8006_CC00, this as u32);
    call1(0x8006_CD40, this as u32);
    call1(platform::rel(0x8078_11B0usize), this as u32);
    let factor = read_f32(this + 0x310);
    let c = read_f32(this + 0xE4);
    let b = read_f32(this + 0xE0);
    let c = mul(c, factor);
    let a = read_f32(this + 0xDC);
    let b = mul(b, factor);
    let point = read_u32(this + 0x1F8);
    let a = mul(a, factor);
    write_f32(stack + 0x5C, c);
    write_f32(stack + 0x54, a);
    write_f32(stack + 0x58, b);
    write_f32(this + 0xDC, a);
    write_f32(this + 0xE0, b);
    write_f32(this + 0xE4, c);
    call3(0x8010_0200, (stack + 0x48) as u32, map, point);
    copy3(stack + 0x48, stack + 0x6C);
    let point = read_u32(this + 0x1F4);
    call3(0x8010_0200, (stack + 0x3C) as u32, map, point);
    let z = read_f32(stack + 0x44);
    let y = read_f32(stack + 0x40);
    let x = read_f32(stack + 0x3C);
    write_f32(stack + 0x60, x);
    let next_x = read_f32(stack + 0x6C);
    write_f32(stack + 0x64, y);
    write_f32(stack + 0x68, z);
    write_f32(this + 0x1D8, next_x);
    let mode = read_u32(this + 0x200);
    let next_y = read_f32(stack + 0x70);
    write_f32(this + 0x1DC, next_y);
    let next_z = read_f32(stack + 0x74);
    write_f32(this + 0x1E0, next_z);
    call4(0x800F_6CD0, this as u32, (stack + 0x60) as u32, (stack + 0x6C) as u32, mode);

    if call1(platform::rel(0x8078_18F0usize), this as u32) != 0 {
        call3(platform::rel(0x8077_F670usize), (stack + 0x30) as u32, this as u32, 1);
        let mode = read_u32(this + 0x200);
        if call3(0x800F_DB30, this as u32, (stack + 0x30) as u32, mode) != 0 {
            call1(platform::rel(0x8077_F0C0usize), this as u32);
            return;
        }
    }
    if call1(platform::rel(0x8078_11D0usize), this as u32) != 0 {
        let x = read_u16(this + 0x1E4);
        let y = read_u16(this + 0x1E6);
        let z = read_u16(this + 0x1E8);
        write_u16(this + 0x1EA, x);
        write_u16(this + 0x1EC, y);
        write_u16(this + 0x1EE, z);
        call1(platform::rel(0x8077_FD80usize), this as u32);
        return;
    }
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x2DC, x);
    let mode = read_u32(this + 0x200);
    write_f32(this + 0x2E0, y);
    write_f32(this + 0x2E4, z);
    if call3(0x800F_DB30, this as u32, (stack + 0x6C) as u32, mode) == 0 {
        if call1(platform::rel(0x8078_18F0usize), this as u32) == 0
            && call1(platform::rel(0x8078_19B0usize), this as u32) != 0
        {
            call1(platform::rel(0x8077_F910usize), this as u32);
        }
        return;
    }
    let previous = read_u32(this + 0x1F4);
    let current = read_u32(this + 0x1F8);
    write_u32(this + 0x1FC, previous);
    write_u32(this + 0x1F4, current);
    call1(0x800F_DC80, this as u32);
    if read_u32(this + 0x220) == 0 {
        if call1(platform::rel(0x8078_19B0usize), this as u32) != 0 {
            call1(platform::rel(0x8077_F910usize), this as u32);
        }
        return;
    }
    let index = read_u32(map as usize + 0x338C);
    let point = read_u32(this + 0x1F4);
    let record = map.wrapping_add(index.wrapping_mul(0x16518)).wrapping_add(13204);
    let speed = if call3(0x800F_57A0, record, point, 256) != 0 {
        read_f32(constants + 0x17C)
    } else {
        read_f32(constants + 0x94)
    };
    write_f32(this + 0x310, speed);
    let next = call1(platform::rel(0x8078_2050usize), (this + 532) as u32) as usize;
    let next_point = read_u32(next);
    write_u32(this + 0x1F8, next_point);
    let player = read_u32(0x8042_A1A0) as usize;
    let angle = read_u16(player + 0x102);
    write_u16(this + 0x1E6, angle);
    let cosine = platform::guest_fn!(platform::rel(0x8078_1DB0usize), fn(u32) -> f32)(this as u32).abs();
    let one = read_f32(constants + 0x94);
    let limit = read_f32(constants + 0x180);
    if fsubs(f64::from(cosine), f64::from(one)).abs() > limit {
        let point = read_u32(this + 0x1F4);
        let map_now = read_u32(0x8042_A18C);
        call3(0x8010_0200, (stack + 0x24) as u32, map_now, point);
        copy3(stack + 0x24, stack + 0x18);
        write_f32(this + 0xAC, read_f32(stack + 0x18));
        write_f32(this + 0xB0, read_f32(stack + 0x1C));
        write_f32(this + 0xB4, read_f32(stack + 0x20));
    } else {
        let x = read_f32(this + 0x2DC);
        let y = read_f32(this + 0x2E0);
        let z = read_f32(this + 0x2E4);
        write_f32(this + 0xAC, x);
        write_f32(this + 0xB0, y);
        write_f32(this + 0xB4, z);
    }
    let mode = read_u32(this + 0x200);
    write_u32(this + 0x204, mode);
    let from = read_u32(this + 0x1F4);
    let index = read_u32(map as usize + 0x338C);
    let to = read_u32(this + 0x1F8);
    let table = map
        .wrapping_add(0x60000)
        .wrapping_add(index.wrapping_mul(16136))
        .wrapping_sub(14348);
    let mode = call3(0x800F_3330, table, from, to);
    write_u32(this + 0x200, mode);
    call1(platform::rel(0x8078_07E0usize), this as u32);
    call1(platform::rel(0x8078_06B0usize), this as u32);
    call1(platform::rel(0x8078_0510usize), this as u32);
    if read_u32(next + 4) == 1 {
        let point = read_u32(this + 0x1F8);
        let map_now = read_u32(0x8042_A18C);
        call3(0x8010_0200, (stack + 0xC) as u32, map_now, point);
        copy3(stack + 0xC, stack);
        call2(platform::rel(0x8077_EDE0usize), this as u32, stack as u32);
    }
}

/// Keeps the character inside its target and handles arriving there.
///
/// # Original (untabled)
/// - Address: `0x8077EEA0` (`d_basesNP`), 540 bytes.
pub unsafe fn update_jump_arrival_8077eea0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let landed = call1(0x800F_6AB0, this as u32);
    let set_pose = platform::guest_fn!(platform::rel(0x8077_E410usize), fn(u32, u32, u32, f32));
    if read_u32(this + 0x1F0) == 5 {
        let frame = read_f32(this + 0xEC);
        let rate = read_f32(platform::rel(0x807C_F698usize));
        if frame < rate {
            set_pose(this as u32, 5, 0xFFFF_FFFF, rate);
        }
    }
    let mode = read_u32(this + 0x200);
    let target_z = read_f32(this + 0x2B4);
    let target_y = read_f32(this + 0x2B0);
    let target_x = read_f32(this + 0x2AC);
    write_f32(stack + 0x18, target_x);
    write_f32(stack + 0x1C, target_y);
    write_f32(stack + 0x20, target_z);
    match mode {
        4 => {
            if read_f32(this + 0xAC) < target_x {
                write_f32(this + 0xAC, target_x);
            }
        }
        5 => {
            if read_f32(this + 0xAC) > target_x {
                write_f32(this + 0xAC, target_x);
            }
        }
        2 => {
            if read_f32(this + 0xB4) > target_z {
                write_f32(this + 0xB4, target_z);
            }
        }
        3 => {
            if read_f32(this + 0xB4) < target_z {
                write_f32(this + 0xB4, target_z);
            }
        }
        _ => {}
    }
    let x = read_f32(stack + 0x18);
    let y = read_f32(stack + 0x1C);
    let z = read_f32(stack + 0x20);
    write_f32(this + 0x1D8, x);
    write_f32(this + 0x1DC, y);
    write_f32(this + 0x1E0, z);
    if landed == 0 {
        return;
    }
    let height = read_f32(stack + 0x1C);
    let rate = read_f32(platform::rel(0x807C_F698usize));
    write_f32(this + 0xB0, height);
    set_pose(this as u32, 2, 0xFFFF_FFFF, rate);
    let point = read_u32(this + 0x1F8);
    let map = read_u32(0x8042_A18C);
    call3(0x8010_0200, stack as u32, map, point);
    let point_x = read_f32(stack);
    let goal_x = read_f32(this + 0x2AC);
    let point_z = read_f32(stack + 8);
    let point_y = read_f32(stack + 4);
    write_f32(stack + 0xC, point_x);
    write_f32(stack + 0x10, point_y);
    write_f32(stack + 0x14, point_z);
    if goal_x != point_x || read_f32(this + 0x2B4) != point_z {
        let object = read_u32(this + 0x1CC) as usize;
        let node = read_u32(this + 0x1F4);
        let data = read_u32(object + 4) as usize;
        let first = u32::from(read_u8(data + 0x151));
        let second = u32::from(read_u8(data + 0x152));
        call4(platform::rel(0x8079_EE70usize), node, (this + 0xAC) as u32, first, second);
        let x = read_u16(this + 0x1E4);
        let y = read_u16(this + 0x1E6);
        let z = read_u16(this + 0x1E8);
        write_u16(this + 0x1EA, x);
        write_u16(this + 0x1EC, y);
        write_u16(this + 0x1EE, z);
        call1(platform::rel(0x8077_FD80usize), this as u32);
        return;
    }
    let previous = read_u32(this + 0x1F4);
    let current = read_u32(this + 0x1F8);
    write_u32(this + 0x1FC, previous);
    write_u32(this + 0x1F4, current);
    if call1(platform::rel(0x8078_18F0usize), this as u32) != 0 {
        call1(platform::rel(0x8077_F270usize), this as u32);
    } else if read_u32(this + 0x220) == 0 {
        call1(platform::rel(0x8077_F910usize), this as u32);
    } else {
        if call1(platform::rel(0x8078_11D0usize), this as u32) != 0 {
            write_u8(this + 0x2A4, 1);
        }
        call1(platform::rel(0x8077_E760usize), this as u32);
    }
}

/// Follows the `+0x188` chain to the first member with `+0x124` set (or the end)
/// and returns its `+0x1D0` state.
unsafe fn chain_state(this: usize) -> u32 {
    let mut member = read_u32(this + 0x188) as usize;
    while member != 0 && read_u8(member + 0x124) == 0 {
        member = read_u32(member + 0x188) as usize;
    }
    read_u32(member + 0x1D0)
}

/// Counts the wait down and, when it runs out, jumps above the target actor.
///
/// # Original (untabled)
/// - Address: `0x8077F190` (`d_basesNP`), 216 bytes.
pub unsafe fn count_down_jump_8077f190(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let counting = if call1(platform::rel(0x8078_0A40usize), this as u32) == 1 {
        true
    } else {
        let state = chain_state(this);
        state == 9 || state == 12
    };
    if counting {
        let wait = read_u32(this + 0x2B8);
        write_u32(this + 0x2B8, wait.wrapping_sub(1));
    }
    if read_i32(this + 0x2B8) < 0 {
        let point = read_u32(this + 0x1F8);
        let actor = call2(0x800F_9BE0, 642, point) as usize;
        let x = read_f32(actor + 0xAC);
        write_f32(stack, x);
        let lift = read_f32(platform::rel(0x807C_F78Cusize));
        let y = read_f32(actor + 0xB0);
        write_f32(stack + 4, y);
        let raised = fadds(f64::from(y), f64::from(lift));
        let z = read_f32(actor + 0xB4);
        write_f32(stack + 8, z);
        write_f32(stack + 4, raised);
        call2(platform::rel(0x8077_EDE0usize), this as u32, stack as u32);
    }
}

/// Counts the wait down and, when it runs out, enters the rise state.
///
/// # Original (untabled)
/// - Address: `0x8077F400` (`d_basesNP`), 148 bytes.
pub unsafe fn count_down_rise_8077f400(this: usize) {
    let counting = if call1(platform::rel(0x8078_0A40usize), this as u32) == 1 {
        true
    } else {
        chain_state(this) == 3
    };
    if counting {
        let wait = read_u32(this + 0x2B8);
        write_u32(this + 0x2B8, wait.wrapping_sub(1));
    }
    if read_i32(this + 0x2B8) < 0 {
        call1(platform::rel(0x8077_F4A0usize), this as u32);
    }
}

/// Approaches the path point and, once close, starts the next step.
///
/// # Original (untabled)
/// - Address: `0x8077FB60` (`d_basesNP`), 488 bytes.
pub unsafe fn approach_point_8077fb60(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807C_F608usize);
    let map = read_u32(0x8042_A18C);
    let point = read_u32(this + 0x1F4);
    call3(0x8010_0200, (stack + 0x30) as u32, map, point);
    let z = read_f32(stack + 0x38);
    let y = read_f32(stack + 0x34);
    let x = read_f32(stack + 0x30);
    write_f32(stack + 0x58, y);
    let ratio = read_f32(constants + 0x1A4);
    write_f32(stack + 0x5C, z);
    let max_step = read_f32(constants + 0x160);
    write_f32(stack + 0x54, x);
    let min_step = read_f32(constants + 0x9C);
    write_f32(this + 0x1D8, x);
    let old_z = read_f32(this + 0xB4);
    let next_y = read_f32(stack + 0x58);
    write_f32(this + 0x1DC, next_y);
    let old_y = read_f32(this + 0xB0);
    let next_z = read_f32(stack + 0x5C);
    let old_x = read_f32(this + 0xAC);
    write_f32(this + 0x1E0, next_z);
    write_f32(stack + 0x48, old_x);
    write_f32(stack + 0x4C, old_y);
    write_f32(stack + 0x50, old_z);
    platform::guest_fn!(0x8016_0AE0, fn(u32, u32, f32, f32, f32) -> f32)(
        (this + 0xAC) as u32,
        (stack + 0x54) as u32,
        ratio,
        max_step,
        min_step,
    );
    let new_z = read_f32(this + 0xB4);
    let from_z = read_f32(stack + 0x50);
    let new_y = read_f32(this + 0xB0);
    let dz = fsubs(f64::from(new_z), f64::from(from_z));
    let from_y = read_f32(stack + 0x4C);
    let new_x = read_f32(this + 0xAC);
    let from_x = read_f32(stack + 0x48);
    let dy = fsubs(f64::from(new_y), f64::from(from_y));
    write_f32(stack + 0x2C, dz);
    let dx = fsubs(f64::from(new_x), f64::from(from_x));
    write_f32(stack + 0x28, dy);
    write_f32(stack + 0x24, dx);
    call2(0x800F_6410, this as u32, (stack + 0x24) as u32);
    let z = read_f32(this + 0xB4);
    let x = read_f32(this + 0xAC);
    let level = read_f32(constants + 0x90);
    write_f32(stack + 0x3C, x);
    write_f32(stack + 0x44, z);
    write_f32(stack + 0x40, level);
    write_f32(stack + 0x58, level);
    let squared = platform::guest_fn!(0x801C_1650, fn(u32, u32) -> f32)((stack + 0x3C) as u32, (stack + 0x54) as u32);
    let distance = platform::guest_fn!(0x802B_E470, fn(f32) -> f32)(squared);
    let near = distance < read_f32(constants + 0x198) || {
        let limit = read_f32(constants + 0x1A0);
        distance.abs() <= limit
    };
    if !near {
        return;
    }
    match read_u32(this + 0x26C) {
        0 => {
            call1(platform::rel(0x8077_E9D0usize), this as u32);
        }
        1 => {
            let point = read_u32(this + 0x1F8);
            call3(0x8010_0200, (stack + 0x18) as u32, map, point);
            copy3(stack + 0x18, stack + 0xC);
            call2(platform::rel(0x8077_EDE0usize), this as u32, (stack + 0xC) as u32);
        }
        2 => {
            let previous = read_u32(this + 0x1F4);
            let current = read_u32(this + 0x1F8);
            write_u32(this + 0x1FC, previous);
            write_u32(this + 0x1F4, current);
            call2(platform::rel(0x8078_0BB0usize), stack as u32, this as u32);
            write_f32(this + 0xAC, read_f32(stack));
            write_f32(this + 0xB0, read_f32(stack + 4));
            write_f32(this + 0xB4, read_f32(stack + 8));
        }
        _ => {}
    }
    write_u32(this + 0x26C, 3);
}

/// Steps the character toward the next node, or toward the player at the end.
///
/// # Original (untabled)
/// - Address: `0x80780190` (`d_basesNP`), 896 bytes.
pub unsafe fn follow_node_path_80780190(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 66]);
    let stack = locals.as_mut_ptr() as usize;
    let player = read_u32(0x8042_A1A0) as usize;
    let constants = platform::rel(0x807C_F608usize);
    if call1(platform::rel(0x8078_11D0usize), this as u32) != 0 {
        call1(platform::rel(0x8078_0010usize), this as u32);
        return;
    }
    if read_u32(this + 0x220) != 0 {
        call1(platform::rel(0x8077_E760usize), this as u32);
        return;
    }
    let step = read_u8(this + 0x284);
    let count = read_i32(this + 0x290);
    let z = read_f32(this + 0xB4);
    let next_step = u32::from(step) + 1;
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 0xCC, x);
    write_f32(stack + 0x1C, y);
    write_f32(stack + 0x2C, z);
    write_u8(this + 0x284, next_step as u8);
    let wrapped = (next_step & 0xFF) as i32;
    let node_index = if wrapped < count { wrapped } else { count.wrapping_sub(1) };

    let nodes = read_u32(this + 0x28C) as usize;
    let weight = read_f32(constants + 32 + 0x64);
    let node = read_u32(nodes.wrapping_add((node_index as u32).wrapping_mul(4) as usize)) as usize;
    let one = read_f32(constants + 0x94);
    let node_z = read_f32(node + 8);
    let node_y = read_f32(node + 4);
    let keep = fsubs(f64::from(one), f64::from(weight));
    let z = read_f32(this + 0xB4);
    let weighted_z = mul(node_z, weight);
    let y = read_f32(this + 0xB0);
    let weighted_y = mul(node_y, weight);
    let node_x = read_f32(node);
    let kept_z = mul(z, keep);
    let x = read_f32(this + 0xAC);
    let kept_y = mul(y, keep);
    let step = read_u8(this + 0x284);
    let kept_x = mul(x, keep);
    let count = read_i32(this + 0x290);
    let weighted_x = mul(node_x, weight);
    let past_end = i32::from(step) >= count;
    let new_z = fadds(f64::from(kept_z), f64::from(weighted_z));
    write_f32(stack + 0xC0, node_x);
    let new_y = fadds(f64::from(kept_y), f64::from(weighted_y));
    let new_x = fadds(f64::from(kept_x), f64::from(weighted_x));
    write_f32(stack + 0xC4, node_y);
    write_f32(stack + 0xC8, node_z);
    write_f32(stack + 0xB4, x);
    write_f32(stack + 4, y);
    write_f32(stack + 0x14, z);
    write_f32(stack + 0x90, kept_x);
    write_f32(stack + 0x94, kept_y);
    write_f32(stack + 0x98, kept_z);
    write_f32(stack + 0x84, weighted_x);
    write_f32(stack + 0x88, weighted_y);
    write_f32(stack + 0x8C, weighted_z);
    write_f32(stack + 0x78, new_x);
    write_f32(stack + 0x7C, new_y);
    write_f32(stack + 0x80, new_z);
    write_f32(this + 0xAC, new_x);
    write_f32(this + 0xB0, new_y);
    write_f32(this + 0xB4, new_z);

    if past_end {
        let target_z = read_f32(player + 0xB4);
        let target_y = read_f32(player + 0xB0);
        let target_x = read_f32(player + 0xAC);
        write_f32(stack + 0xA8, target_x);
        write_f32(stack + 0xAC, target_y);
        write_f32(stack + 0xB0, target_z);
        match call1(platform::rel(0x8079_A3E0usize), player as u32) {
            4 => {
                let value = read_f32(stack + 0xA8);
                let offset = read_f32(constants + 0x94);
                write_f32(stack + 0xA8, fsubs(f64::from(value), f64::from(offset)));
            }
            5 => {
                let value = read_f32(stack + 0xA8);
                let offset = read_f32(constants + 0x94);
                write_f32(stack + 0xA8, fadds(f64::from(value), f64::from(offset)));
            }
            2 => {
                let value = read_f32(stack + 0xB0);
                let offset = read_f32(constants + 0x94);
                write_f32(stack + 0xB0, fadds(f64::from(value), f64::from(offset)));
            }
            3 => {
                let value = read_f32(stack + 0xB0);
                let offset = read_f32(constants + 0xB8);
                write_f32(stack + 0xB0, fsubs(f64::from(value), f64::from(offset)));
            }
            _ => {}
        }
        let step = read_u8(this + 0x284);
        write_u32(stack + 0xD8, 0x4330_0000);
        let remaining = i32::from(step).wrapping_sub(node_index);
        let z = read_f32(this + 0xB4);
        let target_z = read_f32(stack + 0xB0);
        write_u32(stack + 0xDC, (remaining as u32) ^ 0x8000_0000);
        let dz = fsubs(f64::from(target_z), f64::from(z));
        let y = read_f32(this + 0xB0);
        let target_y = read_f32(stack + 0xAC);
        let x = read_f32(this + 0xAC);
        let dy = fsubs(f64::from(target_y), f64::from(y));
        let target_x = read_f32(stack + 0xA8);
        let dx = fsubs(f64::from(target_x), f64::from(x));
        let bias = read_f64(constants + 0x190);
        let frames = fsubs(read_f64(stack + 0xD8), bias);
        let rate = read_f32(constants + 0x198);
        write_f32(stack + 0x70, dy);
        write_f32(stack + 0x74, dz);
        let scaled_z = mul(dz, frames);
        let scaled_y = mul(dy, frames);
        write_f32(stack + 0x6C, dx);
        let scaled_x = mul(dx, frames);
        let step_z = mul(scaled_z, rate);
        write_f32(stack + 0x64, scaled_y);
        let step_y = mul(scaled_y, rate);
        let step_x = mul(scaled_x, rate);
        write_f32(stack + 0x60, scaled_x);
        let aim_z = fadds(f64::from(z), f64::from(step_z));
        let aim_y = fadds(f64::from(y), f64::from(step_y));
        write_f32(stack + 0x68, scaled_z);
        let aim_x = fadds(f64::from(x), f64::from(step_x));
        let delta_z = fsubs(f64::from(aim_z), f64::from(z));
        write_f32(stack + 0x54, step_x);
        let delta_y = fsubs(f64::from(aim_y), f64::from(y));
        let delta_x = fsubs(f64::from(aim_x), f64::from(x));
        write_f32(stack + 0x58, step_y);
        write_f32(stack + 0x5C, step_z);
        write_f32(stack + 0x9C, aim_x);
        write_f32(stack + 0xA0, aim_y);
        write_f32(stack + 0xA4, aim_z);
        write_f32(stack + 0x48, delta_x);
        write_f32(stack + 0x4C, delta_y);
        write_f32(stack + 0x50, delta_z);
        call2(0x800F_6410, this as u32, (stack + 0x48) as u32);
    } else {
        let dz = fsubs(f64::from(node_z), f64::from(new_z));
        let dy = fsubs(f64::from(node_y), f64::from(new_y));
        let dx = fsubs(f64::from(node_x), f64::from(new_x));
        write_f32(stack + 0x44, dz);
        write_f32(stack + 0x3C, dx);
        write_f32(stack + 0x40, dy);
        call2(0x800F_6410, this as u32, (stack + 0x3C) as u32);
    }
    let z = read_f32(this + 0xB4);
    let node_z = read_f32(stack + 0xC8);
    let y = read_f32(this + 0xB0);
    let dz = fsubs(f64::from(z), f64::from(node_z));
    let node_y = read_f32(stack + 0xC4);
    let x = read_f32(this + 0xAC);
    let node_x = read_f32(stack + 0xC0);
    let dy = fsubs(f64::from(y), f64::from(node_y));
    write_f32(stack + 0x38, dz);
    let dx = fsubs(f64::from(x), f64::from(node_x));
    write_f32(stack + 0x34, dy);
    write_f32(stack + 0x30, dx);
    let distance = platform::guest_fn!(0x801C_14C0, fn(u32) -> f32)((stack + 0x30) as u32);
    let limit = read_f32(constants + 32 + 0x5C);
    let arrived = distance < limit && i32::from(read_u8(this + 0x284)) >= read_i32(this + 0x290);
    if arrived {
        let x = read_f32(stack + 0xC0);
        let y = read_f32(stack + 0xC4);
        let z = read_f32(stack + 0xC8);
        write_f32(this + 0xAC, x);
        write_f32(this + 0xB0, y);
        write_f32(this + 0xB4, z);
        call1(platform::rel(0x8077_E680usize), this as u32);
    }
}

/// Runs the object's per-frame step and its four attached models.
///
/// # Original (untabled)
/// - Address: `0x80784B60` (`d_basesNP`), 196 bytes.
pub unsafe fn execute_toride_80784b60(this: usize) -> u32 {
    let manager = read_u32(0x8042_A1AC);
    let command = call1(0x8010_15E0, manager);
    let vtable = read_u32(this + 0x60) as usize;
    let flag = u32::from(read_u8(manager as usize + 0x164));
    let method = read_u32(vtable + 0x60) as usize;
    call3(method, this as u32, command, flag);
    let node = read_u32(this + 0x184);
    let map = read_u32(0x8042_A18C);
    call3(0x8010_06C0, map, node, (this + 0xAC) as u32);
    call1(vmethod(this, 0x1A8, 0x1C), (this + 424) as u32);
    for i in 0..4 {
        let part = this + 436 + i * 56;
        call1(vmethod(part, 0, 0x14), part as u32);
    }
    call1(platform::rel(0x8078_4E50usize), this as u32);
    1
}

/// Binds the animation at `anm` to the model and plays the sound `sound`.
/// `rate_first` picks the order of the two animation setters.
unsafe fn play_door_animation(
    this: usize,
    anm: usize,
    frame_at: usize,
    rate_at: usize,
    rate_first: bool,
    sound: u32,
) {
    let constants = platform::rel(0x807C_F8F0usize);
    call2(0x8016_5780, (this + 660) as u32, 1);
    let weight = read_f32(constants + 0x1C);
    platform::guest_fn!(0x8016_56C0, fn(u32, u32, u32, f32))((this + 660) as u32, 1, (this + anm) as u32, weight);
    let set_frame = platform::guest_fn!(0x8016_8FE0, fn(u32, f32));
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    if rate_first {
        let rate = read_f32(constants + rate_at);
        set_rate((this + anm) as u32, rate);
        let frame = read_f32(constants + frame_at);
        set_frame((this + anm) as u32, frame);
    } else {
        let frame = read_f32(constants + frame_at);
        set_frame((this + anm) as u32, frame);
        let rate = read_f32(constants + rate_at);
        set_rate((this + anm) as u32, rate);
    }
    let audio = read_u32(0x8042_A27C);
    call4(0x8010_5240, audio, sound, (this + 0xAC) as u32, 1);
}

/// Handles a cutscene command for the fortress door.
///
/// # Original (untabled)
/// - Address: `0x80785130` (`d_basesNP`), 1104 bytes.
pub unsafe fn process_door_command_80785130(this: usize, arg4: u32, arg5: u32) {
    let id = arg4 as i32;
    if id == -1 {
        return;
    }
    if call1(0x800F_60E0, this as u32) == 0 && id != 119 && id != 120 {
        write_u8(this + 0x139, 1);
        return;
    }
    if arg5 != 0 {
        match id {
            44 => {
                if call1(platform::rel(0x8078_56E0usize), this as u32) != 0 {
                    let world = u32::from(read_u8(0x8042_A24D));
                    let kind = call1(platform::rel(0x8078_9B10usize), world);
                    call3(platform::rel(0x8078_9A80usize), kind, this as u32, 3);
                }
            }
            119 | 120 => {
                let sequence = read_u32(0x8042_A284) as usize;
                write_u32(sequence + 0x604, if id == 119 { 2 } else { 7 });
                write_u32(sequence + 0x5F4, (this + 172) as u32);
                write_u32(sequence + 0x5F0, 0);
                write_u8(sequence + 0x624, 0);
                write_u32(sequence + 0x608, 0);
            }
            95 => {
                let mut animate = false;
                if call1(0x800F_D800, this as u32) == 4 {
                    animate = call1(0x800F_D820, this as u32) == 4 || call1(0x800F_D820, this as u32) == 7;
                }
                if animate {
                    write_u8(this + 0x2C0, 0);
                    play_door_animation(this, 492, 0x18, 0x1C, false, 34);
                } else {
                    call1(vmethod(this, 0x60, 0x68), this as u32);
                }
            }
            13 | 15 => {
                if read_u8(this + 0x2C0) == 0 {
                    play_door_animation(this, 436, 0x18, 0x20, true, 32);
                }
            }
            16 => play_door_animation(this, 492, 0x18, 0x1C, false, 34),
            14 => play_door_animation(this, 548, 0x18, 0x1C, false, 33),
            _ => {}
        }
    }
    match id {
        119 | 120 => {
            let sequence = read_u32(0x8042_A284) as usize;
            if read_u32(sequence + 0x5F4) == 0 {
                call1(vmethod(this, 0x60, 0x68), this as u32);
            }
        }
        13 | 15 => {
            if call1(0x8016_9020, (this + 436) as u32) != 0 || read_u8(this + 0x2C0) != 0 {
                write_u8(this + 0x2C0, 1);
                write_u8(this + 0x139, 1);
            }
        }
        95 | 16 => {
            if call1(0x8016_9020, (this + 492) as u32) != 0 {
                write_u8(this + 0x2C0, 0);
                write_u8(this + 0x139, 1);
            }
        }
        14 => {
            write_u8(this + 0x2C0, 1);
            write_u8(this + 0x139, 1);
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Fetches the model resource and its seven named entries.
///
/// # Original (untabled)
/// - Address: `0x8078A090` (`d_basesNP`), 168 bytes.
pub unsafe fn load_boss_entries_8078a090(this: usize) {
    let map = read_u32(0x8042_A18C);
    let resource = call2(0x8016_2D50, 626, 0);
    write_u32(this + 0x33C, resource);
    let values = platform::rel(0x807C_FAD0usize);
    for i in 0..7 {
        let value = read_u32(values + i * 4);
        let slot = call2(0x8010_0390, map, value);
        write_u32(this + 0x340 + i * 4, slot);
    }
    if read_i32(this + 0x340) < 0 {
        write_u32(this + 0x35C, 8);
    } else {
        write_u32(this + 0x35C, 0);
    }
    write_u32(this + 0x42C, 0);
    write_u32(this + 0x370, 0);
}

/// Returns which of nine prefixes the indexed name starts with, or -1.
///
/// # Original (untabled)
/// - Address: `0x8078C8E0` (`d_basesNP`), 152 bytes.
pub unsafe fn find_name_prefix_8078c8e0(_this: usize, arg4: u32) -> i32 {
    let table = platform::rel(0x8081_A1E8usize);
    let name = read_u32(table.wrapping_add(arg4.wrapping_mul(4) as usize));
    for i in 0..9 {
        let prefix = read_u32(0x8031_BEFC + i * 4);
        let length = call1(0x802D_C69C, prefix);
        if call3(0x802E_1BD0, name, prefix, length) == 0 {
            return i as i32;
        }
    }
    -1
}

/// Arrival effect of `0x8078CA70` in `demo_enemy_step`.
unsafe fn arrive_with_named_effect(this: usize) {
    let effects = read_u32(0x8042_A26C);
    call5(0x8010_3390, effects, 12, (this + 0xAC) as u32, 0, 0);
}

/// The arrival effect of `0x807A07E0`.
unsafe fn arrive_with_spawned_effect(this: usize) {
    let effects = read_u32(0x8042_A26C);
    call6(0x8010_3310, effects, 13, (this + 1796) as u32, platform::rel(0x8081_BFB8u32), 0, 0);
}

/// The demo sequence shared by the four map enemies: turn-around animation,
/// jump toward the player, wait to land, then close in until near enough.
/// `jump_kind` of `None` reads it from the table.
unsafe fn demo_enemy_step(
    this: usize,
    table: usize,
    animation: usize,
    jump_kind: Option<u32>,
    arrived: Option<unsafe fn(usize)>,
) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let mut done = 0;
    if call1(0x800F_8540, this as u32) == 0 {
        return done;
    }
    match read_u32(this + 0x6CC) {
        1 => {
            let frame = platform::guest_fn!(0x8016_80C0, fn(u32) -> f32)((this + animation) as u32);
            let constants = platform::rel(table);
            let rate = fadds(f64::from(frame), f64::from(read_f32(constants + 0x1C)));
            platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + animation) as u32, rate);
            if rate > read_f32(constants + 0x18) {
                write_u32(this + 0x6CC, 2);
            }
        }
        2 => {
            if read_i32(this + 0x6DC) < 0 {
                let audio = read_u32(0x8042_A27C);
                call4(0x8010_5240, audio, 100, (this + 0xAC) as u32, 1);
                let played = read_u32(this + 0x6DC);
                write_u32(this + 0x6DC, played.wrapping_add(1));
            }
            let constants = platform::rel(table);
            let first = read_f32(constants + 0x30);
            let factor = read_f32(constants + 4);
            let second = read_f32(constants + 0x34);
            let f2 = mul(first, factor);
            let kind = match jump_kind {
                Some(kind) => kind,
                None => read_u16(constants + 0x2C) as i16 as u32,
            };
            let f3 = mul(second, factor);
            let f1 = read_f32(constants + 0x28);
            platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32))(
                this as u32,
                (this + 0xAC) as u32,
                0,
                kind,
                0x8037_7DE0,
                f1,
                f2,
                f3,
            );
            let player = read_u32(0x8042_A1A0) as usize;
            let z = read_f32(this + 0xB4);
            let y = read_f32(this + 0xB0);
            let player_z = read_f32(player + 0xB4);
            let player_y = read_f32(player + 0xB0);
            let dz = fsubs(f64::from(player_z), f64::from(z));
            let player_x = read_f32(player + 0xAC);
            let x = read_f32(this + 0xAC);
            let dy = fsubs(f64::from(player_y), f64::from(y));
            let dx = fsubs(f64::from(player_x), f64::from(x));
            write_f32(stack + 4, dy);
            write_f32(stack, dx);
            write_f32(stack + 8, dz);
            call2(0x800F_6410, this as u32, stack as u32);
            write_u32(this + 0x6CC, 3);
        }
        3 => {
            if call1(0x800F_6AB0, this as u32) != 0 {
                if let Some(arrived) = arrived {
                    arrived(this);
                }
                let jumps = read_i32(this + 0x6C8);
                if jumps > 0 {
                    write_u32(this + 0x6CC, 2);
                    write_u32(this + 0x6C8, (jumps - 1) as u32);
                } else {
                    call1(0x800F_6CB0, this as u32);
                    write_u32(this + 0x6CC, 5);
                }
            }
        }
        4 => {
            let speed = read_f32(platform::rel(table));
            write_f32(this + 0x10C, speed);
            call1(0x8006_CC00, this as u32);
            call1(0x8006_CD40, this as u32);
            let player = read_u32(0x8042_A1A0) as usize;
            copy3(player + 0xAC, stack + 0xC);
            call4(0x800F_6CD0, this as u32, (this + 0xAC) as u32, (stack + 0xC) as u32, 0xFFFF_FFFF);
            let squared = platform::guest_fn!(0x801C_1650, fn(u32, u32) -> f32)(
                (stack + 0xC) as u32,
                (this + 0xAC) as u32,
            );
            let distance = platform::guest_fn!(0x802B_E470, fn(f32) -> f32)(squared);
            if distance < read_f32(platform::rel(table) + 0x20) {
                call1(0x800F_6CB0, this as u32);
                write_u32(this + 0x6CC, 5);
            }
        }
        5 => {
            call1(0x800F_7AB0, this as u32);
            done = 1;
        }
        _ => {}
    }
    done
}

/// Demo sequence of one map enemy; returns 1 when it has finished.
///
/// # Original (untabled)
/// - Address: `0x8078CA70` (`d_basesNP`), 628 bytes.
pub unsafe fn run_enemy_demo_8078ca70(this: usize) -> u32 {
    demo_enemy_step(this, 0x807C_FCC0, 1904, Some(20), Some(arrive_with_named_effect))
}

/// True when every other actor of profile 658 has a non-zero `0x800F8B80` result,
/// as does this one.
///
/// # Original (untabled)
/// - Address: `0x8078CDD0` (`d_basesNP`), 148 bytes.
pub unsafe fn check_all_peers_ready_8078cdd0(this: usize) -> u32 {
    let mut actor = call2(0x8006_C500, 658, 0);
    let mut all = call1(0x800F_8B80, this as u32);
    while actor != 0 {
        if actor != this as u32 {
            let ready = call1(0x800F_8B80, actor);
            all = u32::from((all & ready) != 0);
        }
        actor = call2(0x8006_C500, 658, actor);
    }
    all
}

/// In state 4, reports whether this actor may act for its group.
///
/// # Original (untabled)
/// - Address: `0x8078CE70` (`d_basesNP`), 220 bytes.
pub unsafe fn check_group_turn_8078ce70(this: usize) -> u32 {
    let mut turn: u32 = 0;
    let claimed = platform::rel(0x8083_2DF0usize);
    if read_u8(claimed) == 0 {
        write_u8(claimed, 1);
        let value = call1(vmethod(this, 0x60, 0xE0), this as u32) as i16 as i32;
        let roll = call1(0x800B_2EE0, 100);
        // Unsigned `roll <= value` (0x8078CEC0..0x8078CED0): a negative value always passes.
        turn = u32::from(roll <= value as u32);
    } else {
        let mut actor = call2(0x8006_C500, 658, 0);
        while actor != 0 {
            if actor != this as u32 {
                let mine = read_u32(this + 0x68C);
                if mine != read_u32(actor as usize + 0x68C) {
                    turn = 1;
                }
            }
            actor = call2(0x8006_C500, 658, actor);
        }
    }
    u32::from(read_u32(this + 0x6C4) == 4 && turn != 0)
}

/// Demo sequence of one map enemy; returns 1 when it has finished.
///
/// # Original (untabled)
/// - Address: `0x80790CF0` (`d_basesNP`), 600 bytes.
pub unsafe fn run_enemy_demo_80790cf0(this: usize) -> u32 {
    demo_enemy_step(this, 0x807C_FDC0, 1796, Some(25), None)
}

/// Sets up the landing animation `slot` with the given sound.
unsafe fn start_landing_animation(this: usize, slot: usize, sound: u32) {
    call2(0x8016_8520, (this + 428) as u32, 0);
    call2(vmethod(this, 0x1AC, 0x18), (this + 428) as u32, (this + slot) as u32);
    let frame = read_f32(platform::rel(0x807C_FE7Cusize));
    platform::guest_fn!(0x8016_8FE0, fn(u32, f32))((this + slot) as u32, frame);
    let rate = read_f32(platform::rel(0x807C_FE80usize));
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + slot) as u32, rate);
    let audio = read_u32(0x8042_A27C);
    call4(0x8010_5240, audio, sound, (this + 0xAC) as u32, 1);
}

/// Handles a cutscene command for this map actor.
///
/// # Original (untabled)
/// - Address: `0x807918D0` (`d_basesNP`), 904 bytes.
pub unsafe fn process_actor_command_807918d0(this: usize, arg4: u32, arg5: u32) {
    let id = arg4 as i32;
    if id == -1 {
        return;
    }
    if arg5 != 0 {
        match id {
            131 => write_u8(this + 0x284, 1),
            95 => {
                let mut animate = false;
                if call1(0x800F_60E0, this as u32) != 0 && call1(0x800F_D800, this as u32) == 4 {
                    animate = call1(0x800F_D820, this as u32) == 4 || call1(0x800F_D820, this as u32) == 7;
                }
                if animate {
                    write_u8(this + 0x268, 0);
                    start_landing_animation(this, 496, 48);
                } else {
                    call1(vmethod(this, 0x60, 0x68), this as u32);
                }
            }
            17 | 19 => {
                if read_u8(this + 0x268) == 0 {
                    start_landing_animation(this, 440, 46);
                }
            }
            20 => start_landing_animation(this, 496, 48),
            18 => start_landing_animation(this, 552, 47),
            _ => {}
        }
    }
    match id {
        17 | 19 => {
            if call1(0x8016_9020, (this + 440) as u32) != 0 || read_u8(this + 0x268) != 0 {
                write_u8(this + 0x268, 1);
                write_u8(this + 0x139, 1);
            }
        }
        20 => {
            if call1(0x8016_9020, (this + 496) as u32) != 0 {
                write_u8(this + 0x268, 0);
                write_u8(this + 0x139, 1);
            }
        }
        18 => {
            if call1(0x8016_9020, (this + 552) as u32) != 0 {
                write_u8(this + 0x268, 1);
                write_u8(this + 0x139, 1);
            }
        }
        _ => write_u8(this + 0x139, 1),
    }
}

/// Demo sequence of one map enemy; returns 1 when it has finished.
///
/// # Original (untabled)
/// - Address: `0x80793670` (`d_basesNP`), 600 bytes.
pub unsafe fn run_enemy_demo_80793670(this: usize) -> u32 {
    demo_enemy_step(this, 0x807C_FFA8, 1868, Some(20), None)
}

/// Runs one frame of the map player's walk.
///
/// # Original (untabled)
/// - Address: `0x80797960` (`d_basesNP`), 976 bytes.
pub unsafe fn execute_map_player_80797960(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let constants = platform::rel(0x807D_0080usize);
    let set_animation = |index: u32| {
        call3(platform::rel(0x8079_9960usize), this as u32, index, 0xFFFF_FFFF);
    };
    call1(0x8006_CC00, this as u32);
    call1(0x8006_CD40, this as u32);
    if read_u32(this + 0x250) == 5 {
        let frame = read_f32(this + 0xEC);
        if frame < read_f32(constants + 0xE0) {
            set_animation(5);
        }
    }
    let map = read_u32(0x8042_A18C);
    let game = read_u32(0x8042_9F7C) as usize;
    let node = read_u32(this + 0x230);
    call3(platform::rel(0x8079_BB60usize), (stack + 0x54) as u32, this as u32, node);
    let point = read_u32(this + 0x22C);
    call3(0x8010_0200, (stack + 0x24) as u32, map, point);
    let z = read_f32(stack + 0x2C);
    let y = read_f32(stack + 0x28);
    let x = read_f32(stack + 0x24);
    write_f32(stack + 0x48, x);
    let mut distance = read_f32(constants + 0xE0);
    write_f32(stack + 0x4C, y);
    write_f32(stack + 0x50, z);
    if call1(platform::rel(0x8079_9C90usize), this as u32) != 0 {
        let direction = read_u32(this + 0x23C);
        if direction == 2 || direction == 3 {
            let goal = read_f32(stack + 0x5C);
            let at = read_f32(this + 0xB4);
            distance = fsubs(f64::from(goal), f64::from(at)).abs();
        } else if (direction as i32) >= 4 && (direction as i32) <= 5 {
            let goal = read_f32(stack + 0x54);
            let at = read_f32(this + 0xAC);
            distance = fsubs(f64::from(goal), f64::from(at)).abs();
        }
        if distance < read_f32(constants + 0x10C) && read_u8(this + 0x280) == 0 {
            set_animation(4);
            let params = 0x8031_D39Cusize;
            let speed = read_f32(constants + 0x108);
            let kind = read_u16(params + 0x1E) as i16 as u32;
            let height = read_f32(params + 0x14);
            platform::guest_fn!(0x800F_6110, fn(u32, u32, u32, u32, f32, f32))(
                this as u32,
                (this + 0xAC) as u32,
                (stack + 0x54) as u32,
                kind,
                height,
                speed,
            );
            write_u8(this + 0x280, 1);
        }
        if read_u32(this + 0x250) == 6 && read_u8(this + 0x281) == 0 {
            let margin = read_f32(constants + 0x110);
            let goal = read_f32(stack + 0x58);
            let at = read_f32(this + 0xB0);
            if at < fadds(f64::from(margin), f64::from(goal)) {
                let node = read_u32(this + 0x230);
                if call2(platform::rel(0x8079_9C20usize), this as u32, node) != 0 {
                    write_u8(this + 0x281, 1);
                }
            }
        }
    }
    if call1(platform::rel(0x8079_9D70usize), this as u32) != 0 {
        call1(platform::rel(0x8079_8510usize), this as u32);
        return;
    }
    if read_u8(this + 0x2A4) != 0 {
        let at = read_f32(this + 0xB0);
        let goal = read_f32(stack + 0x4C);
        if at <= goal && read_u32(this + 0x250) == 6 {
            let data = read_u32(this + 0x1D0) as usize;
            let node = read_u32(this + 0x230);
            let first = u32::from(read_u8(data + 0x151));
            let second = u32::from(read_u8(data + 0x152));
            call4(platform::rel(0x8079_EE70usize), node, (this + 0xAC) as u32, first, second);
            let direction = read_u32(this + 0x23C);
            call3(platform::rel(0x8079_9200usize), this as u32, direction, 0);
            write_u8(this + 0x2A4, 0);
        }
    }
    call3(platform::rel(0x8079_AFB0usize), this as u32, (stack + 0x54) as u32, 6);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x2C4, x);
    write_f32(this + 0x2C8, y);
    write_f32(this + 0x2CC, z);
    if call2(platform::rel(0x8079_F320usize), this as u32, (stack + 0x54) as u32) != 0 {
        let point = read_u32(this + 0x22C);
        call3(0x8010_0200, (stack + 0x18) as u32, map, point);
        let old = read_u32(this + 0x22C);
        write_u32(platform::rel(0x8083_2EB0usize), old);
        let z = read_f32(stack + 0x20);
        let y = read_f32(stack + 0x1C);
        let x = read_f32(stack + 0x18);
        let node = read_u32(this + 0x230);
        write_u32(this + 0x22C, node);
        write_u32(game + 0x44, node);
        let state = read_u32(this + 0x250);
        write_f32(stack + 0x3C, x);
        write_f32(stack + 4, y);
        write_f32(stack + 0x14, z);
        if state == 6 {
            let z = read_f32(this + 0xB4);
            let y = read_f32(this + 0xB0);
            let x = read_f32(this + 0xAC);
            write_f32(stack + 0x30, x);
            write_f32(stack + 0x34, y);
            write_f32(stack + 0x38, z);
            let index = read_u32(map as usize + 0x338C);
            let point = read_u32(this + 0x22C);
            let record = map.wrapping_add(index.wrapping_mul(0x16518)).wrapping_add(13204);
            if call3(0x800F_57A0, record, point, 2048) != 0 {
                let y = read_f32(stack + 0x34);
                let lift = read_f32(constants + 0x114);
                write_f32(stack + 0x34, fadds(f64::from(y), f64::from(lift)));
            }
            let data = read_u32(this + 0x1D0) as usize;
            let node = read_u32(this + 0x22C);
            let first = u32::from(read_u8(data + 0x151));
            let second = u32::from(read_u8(data + 0x152));
            call4(platform::rel(0x8079_EE70usize), node, (stack + 0x30) as u32, first, second);
        }
        call1(platform::rel(0x8079_7D30usize), this as u32);
    }
    let node = read_u32(this + 0x25C);
    let kind = read_u32(this + 0x260);
    call3(platform::rel(0x8079_BF00usize), this as u32, node, kind);
    let manager = read_u32(0x8042_A1AC);
    if call1(0x8010_15E0, manager) != 91 {
        let target = call1(platform::rel(0x8079_BA00usize), this as u32) as usize;
        if target != 0 {
            if platform::guest_fn!(0x8010_1090, fn() -> u32)() != 0 {
                call2(0x8010_1170, this as u32, target as u32);
            } else if read_u8(target + 0x6B6) != 0 {
                let manager = read_u32(0x8042_A1AC);
                write_u8(target + 0x6E4, 1);
                call5(0x8010_16B0, manager, 41, target as u32, 0, 128);
            }
        }
    }
}

/// Grows the actor in place and, when done, hands over to the next step.
///
/// # Original (untabled)
/// - Address: `0x80798960` (`d_basesNP`), 424 bytes.
pub unsafe fn finish_warp_in_80798960(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let z = read_f32(this + 0xE4);
    let grow = read_f32(this + 0x304);
    let y = read_f32(this + 0xE0);
    let x = read_f32(this + 0xDC);
    let z = fadds(f64::from(z), f64::from(grow));
    let map = read_u32(0x8042_A18C);
    let y = fadds(f64::from(y), f64::from(grow));
    let x = fadds(f64::from(x), f64::from(grow));
    write_f32(this + 0xE0, y);
    write_f32(this + 0xDC, x);
    write_f32(this + 0xE4, z);
    let ability = read_u32(this + 0x29C);
    call3(platform::rel(0x80C5_61E0usize), ability, 16, 0);
    let params = 0x8031_D39Cusize;
    let step = read_f32(params + 0xC0);
    if platform::guest_fn!(0x8016_0D10, fn(u32, u32, f32) -> u32)((this + 0xAC) as u32, (this + 508) as u32, step) == 0 {
        return;
    }
    let size = read_f32(params + 0x18);
    write_f32(this + 0xDC, size);
    let wait = read_u32(this + 0x2B4);
    write_f32(this + 0xE0, size);
    write_f32(this + 0xE4, size);
    if wait as i32 == i32::from(read_u16(params + 0xB8) as i16) {
        let mut follower = read_u32(this + 0x184);
        while follower != 0 {
            let from = read_u32(this + 0x22C);
            let to = read_u32(this + 0x230);
            call4(platform::rel(0x8077_F3C0usize), follower, from, to, 0);
            follower = read_u32(follower as usize + 0x184);
        }
    }
    let left = read_u32(this + 0x2B4).wrapping_sub(1);
    write_u32(this + 0x2B4, left);
    if (left as i32) >= 0 {
        return;
    }
    let route = || {
        let index = read_u32(map as usize + 0x338C);
        let from = read_u32(this + 0x22C);
        let to = read_u32(this + 0x230);
        let table = map
            .wrapping_add(0x60000)
            .wrapping_add(index.wrapping_mul(16136))
            .wrapping_sub(14348);
        call3(0x800F_3330, table, from, to)
    };
    let direction = route();
    call2(platform::rel(0x8079_8C30usize), this as u32, direction);
    let direction = route();
    call3(platform::rel(0x8079_9200usize), this as u32, direction, 1);
    let point = read_u32(this + 0x230);
    let map_now = read_u32(0x8042_A18C);
    call3(0x8010_0200, (stack + 0xC) as u32, map_now, point);
    let x = read_f32(stack + 0xC);
    write_f32(this + 0x1FC, x);
    let point = read_u32(this + 0x22C);
    write_f32(this + 0x200, read_f32(stack + 0x10));
    write_f32(this + 0x204, read_f32(stack + 0x14));
    let map_now = read_u32(0x8042_A18C);
    call3(0x8010_0200, stack as u32, map_now, point);
    write_f32(this + 0x264, read_f32(stack));
    write_f32(this + 0x268, read_f32(stack + 4));
    write_f32(this + 0x26C, read_f32(stack + 8));
    call1(platform::rel(0x8079_70A0usize), this as u32);
}

/// Starts the map player's jump to the node named by the game record.
///
/// # Original (untabled)
/// - Address: `0x8079E7B0` (`d_basesNP`), 808 bytes.
pub unsafe fn start_node_jump_8079e7b0(this: usize, arg4: u32, arg5: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let world = read_u8(0x8042_A24D);
    if world == 1 || world == 5 || world == 7 {
        let ability = read_u32(this + 0x29C);
        call3(platform::rel(0x80C5_61E0usize), ability, 16, 1);
        let point = read_u32(this + 0x22C);
        let map = read_u32(0x8042_A18C);
        call3(0x8010_0200, (stack + 0x20) as u32, map, point);
        copy3(stack + 0x20, stack + 0x14);
        let ability = read_u32(this + 0x29C);
        let layer = call2(platform::rel(0x80C5_6B90usize), ability, 0x0040_0000);
        let ability = read_u32(this + 0x29C);
        call3(platform::rel(0x80C5_65A0usize), ability, layer, (stack + 0x14) as u32);
    }
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x264, x);
    write_f32(this + 0x268, y);
    write_f32(this + 0x26C, z);
    let game = read_u32(0x8042_9F7C) as usize;
    if arg4.wrapping_sub(2) <= 1 {
        call1(platform::rel(0x8077_0AA0usize), 1);
    }
    if arg5 == 0 {
        let sound = if arg4 == 4 {
            10
        } else if arg4 == 3 {
            0
        } else {
            2
        };
        let data = read_u32(this + 0x1D0) as usize;
        let audio = read_u32(0x8042_A27C);
        let first = u32::from(read_u8(data + 0x151));
        let second = u32::from(read_u8(data + 0x152));
        call4(0x8010_4FD0, audio, sound, first, second);
    }
    call1(0x800F_DC80, this as u32);
    let node = read_u32(game + 0x48);
    write_u32(this + 0x230, node);
    let map = read_u32(0x8042_A18C);
    let index = read_u32(map as usize + 0x338C);
    let record = map.wrapping_add(index.wrapping_mul(0x16518)).wrapping_add(13204);
    let name = call2(0x800F_56B0, record, node);
    call3(0x802E_19F8, stack as u32, name, 5);
    let map = read_u32(0x8042_A18C);
    call3(0x8010_0270, (stack + 8) as u32, map, stack as u32);
    write_f32(this + 0x1FC, read_f32(stack + 8));
    write_f32(this + 0x200, read_f32(stack + 0xC));
    write_f32(this + 0x204, read_f32(stack + 0x10));

    let ready = platform::rel(0x8083_2EE4usize);
    let jumps = platform::rel(0x8083_2EC8usize);
    if read_u8(ready) == 0 {
        let params = 0x8031_D39Cu32;
        write_u32(jumps, params + 244);
        write_u32(jumps + 4, params + 224);
        write_u32(jumps + 8, params + 264);
        write_u32(jumps + 0xC, params + 264);
        write_u32(jumps + 0x10, params + 284);
        write_u32(jumps + 0x14, params + 304);
        write_u32(jumps + 0x18, params + 324);
        write_u8(ready, 1);
    }
    let mut jump = read_u32(jumps.wrapping_add(arg4.wrapping_mul(4) as usize)) as usize;
    if call1(platform::rel(0x8079_B260usize), this as u32) != 0 {
        jump = 0x8031_D39C + 504;
    }
    let first = read_f32(jump + 0xC);
    let factor = read_f32(0x8031_D39C + 0x18);
    let second = read_f32(jump + 0x10);
    let f2 = mul(first, factor);
    let kind = read_u16(jump + 8) as i16 as u32;
    let f3 = mul(second, factor);
    let f1 = read_f32(jump + 4);
    platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32))(
        this as u32,
        (this + 508) as u32,
        0,
        kind,
        0x8037_7DE0,
        f1,
        f2,
        f3,
    );
    let set_animation = |index: u32| {
        call3(platform::rel(0x8079_9960usize), this as u32, index, 0xFFFF_FFFF);
    };
    if arg4 == 3 {
        set_animation(4);
    } else if call2(vmethod(this, 0x60, 0x84), this as u32, arg4) != 0 {
        set_animation(9);
    } else {
        set_animation(12);
    }
    write_u32(this + 0x22C, node);
    write_u32(game + 0x44, node);
    write_u8(this + 0x294, 2);
    if arg5 == 0 {
        let mut follower = read_u32(this + 0x184);
        while follower != 0 {
            let point = read_u32(this + 0x22C);
            call3(platform::rel(0x8078_0F50usize), follower, point, 1);
            follower = read_u32(follower as usize + 0x184);
        }
    }
}

/// Turns, drops, opens the goal and turns back; returns 1 when done.
///
/// # Original (untabled)
/// - Address: `0x807A0470` (`d_basesNP`), 576 bytes.
pub unsafe fn run_goal_demo_807a0470(this: usize) -> u32 {
    call1(0x800F_6AB0, this as u32);
    let step = read_u32(this + 0x77C);
    let mut done: u32 = 0;
    let turn = |angle: usize, target: u32| {
        call5(0x8015_F200, (this + angle) as u32, target, 10, 8192, 1024);
    };
    let signed = |offset: usize| read_u16(this + offset) as i16 as u32;
    match step {
        0 => {
            let target = signed(0x6B2);
            if target != signed(0x108) {
                turn(264, target);
                let x = read_u16(this + 0x106);
                let y = read_u16(this + 0x108);
                let z = read_u16(this + 0x10A);
                write_u16(this + 0x100, x);
                write_u16(this + 0x102, y);
                write_u16(this + 0x104, z);
            } else {
                write_u32(this + 0x77C, 1);
            }
        }
        1 => {
            if call1(0x800F_6AB0, this as u32) != 0 {
                let effects = read_u32(0x8042_A26C);
                call6(0x8010_3310, effects, 13, (this + 1796) as u32, platform::rel(0x8081_BFB8u32), 0, 0);
                let audio = read_u32(0x8042_A27C);
                call4(0x8010_5240, audio, 90, (this + 0xAC) as u32, 1);
                write_u32(this + 0x77C, 2);
            }
            let y = read_f32(this + 0xB0);
            if y > read_f32(this + 0xBC) {
                let angle = read_u16(this + 0x100);
                let spin = read_u16(platform::rel(0x8081_BEECusize));
                write_u16(this + 0x100, angle.wrapping_add(spin));
            }
        }
        2 => {
            let target = signed(0x6B0);
            turn(256, target);
            if signed(0x6B0) == signed(0x100) {
                call2(0x800F_8980, this as u32, 1);
                if call1(vmethod(this, 0x60, 0xBC), this as u32) != 0 {
                    write_u8(this + 0x6E4, 1);
                    if platform::guest_fn!(0x8010_1090, fn() -> u32)() != 0 {
                        let player = read_u32(0x8042_A1A0);
                        call2(0x8010_1170, player, this as u32);
                    } else {
                        let player = read_u32(0x8042_A1A0) as usize;
                        write_u8(player + 0x2FC, 1);
                        let manager = read_u32(0x8042_A1AC);
                        call5(0x8010_16B0, manager, 41, this as u32, 0, 128);
                    }
                    return 1;
                }
                let angle = call1(vmethod(this, 0x60, 0xB0), this as u32);
                write_u16(this + 0x6B2, angle as u16);
                write_u32(this + 0x77C, 3);
            }
        }
        3 => {
            let target = signed(0x6B2);
            turn(264, target);
            let now = signed(0x6B2);
            let goal = signed(0x108);
            let x = read_u16(this + 0x106);
            let y = read_u16(this + 0x108);
            let z = read_u16(this + 0x10A);
            write_u16(this + 0x100, x);
            write_u16(this + 0x102, y);
            write_u16(this + 0x104, z);
            if now == goal {
                done = 1;
            }
        }
        _ => {}
    }
    done
}

/// Demo sequence of one map enemy; returns 1 when it has finished.
///
/// # Original (untabled)
/// - Address: `0x807A07E0` (`d_basesNP`), 636 bytes.
pub unsafe fn run_enemy_demo_807a07e0(this: usize) -> u32 {
    demo_enemy_step(this, 0x8081_BE40, 1860, None, Some(arrive_with_spawned_effect))
}

/// Hops a counted number of times, turning between hops; returns 1 when done.
///
/// # Original (untabled)
/// - Address: `0x807A0E20` (`d_basesNP`), 356 bytes.
pub unsafe fn run_hop_demo_807a0e20(this: usize) -> u32 {
    if read_i32(this + 0x6D4) <= 0 {
        return 0;
    }
    if call1(0x800F_6AB0, this as u32) == 0 {
        let y = read_f32(this + 0xB0);
        if y > read_f32(this + 0xBC) {
            let angle = read_u16(this + 0x100);
            let spin = read_u16(platform::rel(0x8081_BEECusize));
            write_u16(this + 0x100, angle.wrapping_add(spin));
        }
        return 0;
    }
    if read_u8(this + 0x790) != 0 {
        let effects = read_u32(0x8042_A26C);
        call6(0x8010_3310, effects, 13, (this + 1796) as u32, platform::rel(0x8081_BFB8u32), 0, 0);
        let audio = read_u32(0x8042_A27C);
        call4(0x8010_5240, audio, 90, (this + 0xAC) as u32, 1);
        write_u8(this + 0x790, 0);
    }
    let target = read_u16(this + 0x6B0) as i16 as u32;
    call5(0x8015_F200, (this + 256) as u32, target, 10, 8192, 1024);
    let now = read_u16(this + 0x6B0);
    let goal = read_u16(this + 0x100);
    if now != goal {
        return 0;
    }
    let left = read_u32(this + 0x6D4).wrapping_sub(1);
    write_u32(this + 0x6D4, left);
    if (left as i32) <= 0 {
        write_u8(this + 0x790, 1);
        return 1;
    }
    let constants = platform::rel(0x8081_BE40usize);
    let first = read_f32(constants + 0x30);
    let factor = read_f32(constants + 4);
    let second = read_f32(constants + 0x34);
    let f2 = mul(first, factor);
    let kind = read_u16(constants + 0x2C) as i16 as u32;
    let f3 = mul(second, factor);
    let f1 = read_f32(constants + 0x28);
    platform::guest_fn!(0x800F_69F0, fn(u32, u32, u32, u32, u32, f32, f32, f32))(
        this as u32,
        (this + 0xAC) as u32,
        0,
        kind,
        0x8037_7DE0,
        f1,
        f2,
        f3,
    );
    let angle = call1(vmethod(this, 0x60, 0xB0), this as u32);
    write_u16(this + 0x102, angle as u16);
    write_u8(this + 0x790, 1);
    0
}

/// Draws a random count of numbers below 100 and compares the last with the
/// object's threshold.
///
/// # Original (untabled)
/// - Address: `0x807A1010` (`d_basesNP`), 140 bytes.
pub unsafe fn roll_chance_807a1010(this: usize) -> u32 {
    let mut count = call1(0x800B_2EE0, 100) as i32;
    let mut last: i32 = 0;
    while count >= 0 {
        last = call1(0x800B_2EE0, 100) as i32;
        count -= 1;
    }
    let threshold = call1(vmethod(this, 0x60, 0xE4), this as u32) as i16 as i32;
    u32::from(last <= threshold)
}

/// Collects the player's ability flags and records finished slots.
///
/// # Original (untabled)
/// - Address: `0x807A78D0` (`d_basesNP`), 336 bytes.
pub unsafe fn collect_sequence_flags_807a78d0(this: usize) {
    let index = read_u32(0x8042_A464);
    let table = read_u32(0x8042_9F50);
    let object = read_u32(0x8042_A1A0) as usize;
    let flags = |index: u32| {
        let entry = read_u32(table.wrapping_add(index.wrapping_mul(4)).wrapping_add(4) as usize) as usize;
        read_u32(entry + 0x14)
    };
    let set = |bit: u8| {
        let value = read_u8(object + 0x258);
        write_u8(object + 0x258, value | bit);
    };
    if flags(index) & 0x2 != 0 {
        set(1);
    }
    if flags(read_u32(0x8042_A464)) & 0x1 != 0 {
        set(2);
    }
    if flags(read_u32(0x8042_A464)) & 0x8 != 0 {
        set(4);
    }
    if flags(read_u32(0x8042_A464)) & 0x4 != 0 {
        set(8);
    }
    if call1(0x8010_0900, object as u32) == 0 {
        call1(platform::rel(0x807A_7550usize), this as u32);
    }
    for i in 0..4 {
        if read_i32(this + 0x168 + i * 16) >= 0 {
            call1(platform::rel(0x807A_7550usize), this as u32);
        }
    }
}

/// Sets `+0x154` to 3 and forwards the `+0x1CC` object to `0x8078E680`.
///
/// # Original (untabled)
/// - Address: `0x807A7A10` (`d_basesNP`), 16 bytes.
pub unsafe fn set_state_and_forward_807a7a10(this: usize) -> u32 {
    write_u32(this + 0x154, 3);
    let object = read_u32(this + 0x1CC);
    call1(platform::rel(0x8078_E680usize), object)
}

/// Loads the map actor's models and keeps them in the object.
///
/// # Original (untabled)
/// - Address: `0x807AA600` (`d_basesNP`), 384 bytes.
pub unsafe fn load_ending_models_807aa600(this: usize) -> u32 {
    let load = |id: u32, variant: u32| call4(0x8016_2B00, id, this as u32, variant, 0);
    let first = load(694, 0);
    write_u32(this + 0xB8, first);
    let mut part = first as usize;
    for i in 0..4 {
        for (id, offset) in [(735, 0x74), (736, 0x84), (737, 0x94), (738, 0xA4)] {
            let model = load(id, i);
            write_u32(part + offset, model);
        }
        part += 4;
    }
    for (id, offset) in [(700, 0xD0), (697, 0xD4), (721, 0xD8)] {
        let model = load(id, 0);
        write_u32(this + offset, model);
    }
    let variant = read_u32(this + 4);
    let group = load(725, variant);
    write_u32(this + 0xE8, group);
    let group = group as usize;
    for i in 0..3 {
        let model = load(724, i);
        write_u32(this + 0xDC + i as usize * 4, model);
        write_u32(group + 0x24C + i as usize * 4, model);
    }
    let last = load(718, 0);
    write_u32(this + 0xEC, last);
    write_u32(group + 0x258, last);
    1
}

/// Loads a model and its twenty copies.
///
/// # Original (untabled)
/// - Address: `0x807ACE60` (`d_basesNP`), 156 bytes.
pub unsafe fn load_ending_models_807ace60(this: usize) -> u32 {
    let first = call4(0x8016_2B00, 701, this as u32, 0, 0);
    write_u32(this + 0xBC, first);
    for i in 0..20u32 {
        let model = call4(0x8016_2B00, 739, this as u32, i, 0);
        write_u32(first as usize + 0x2DC + i as usize * 4, model);
    }
    let last = call4(0x8016_2B00, 704, this as u32, 0, 0);
    write_u32(this + 0xC0, last);
    1
}

/// Mounts the nine numbered resources and the common one.
///
/// # Original (untabled)
/// - Address: `0x807AF730` (`d_basesNP`), 152 bytes.
pub unsafe fn mount_ending_resources_807af730() -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let names = platform::rel(0x8081_E658usize);
    let manager = read_u32(0x8042_A038);
    for i in 0..=8u32 {
        call4(0x802E_16E8, stack as u32, 6, (names + 8) as u32, i + 1);
        call4(0x800D_F840, manager, (names + 16) as u32, stack as u32, 0);
    }
    call4(0x800D_F840, manager, (names + 16) as u32, (names + 28) as u32, 0);
    1
}

/// Loads the actor's models and creates its nine children.
///
/// # Original (untabled)
/// - Address: `0x807AF820` (`d_basesNP`), 212 bytes.
pub unsafe fn load_ending_models_807af820(this: usize) -> u32 {
    let first = call4(0x8016_2B00, 689, this as u32, 0, 0);
    let second = call4(0x8016_2B00, 690, this as u32, 0, 0);
    write_u32(this + 0xB8, first);
    write_u32(this + 0xBC, second);
    write_u32(first as usize + 0x26C, second);
    for i in 0..=8u32 {
        let child = call5(0x8006_CBA0, 666, this as u32, i, 0, 0);
        write_u32(first as usize + 0x248 + i as usize * 4, child);
    }
    let third = call4(0x8016_2B00, 704, this as u32, 0, 0);
    write_u32(this + 0xC0, third);
    let fourth = call4(0x8016_2B00, 719, this as u32, 0, 0);
    write_u32(this + 0xC4, fourth);
    1
}

/// Once the resources are resident, sets up effects and releases the names.
///
/// # Original (untabled)
/// - Address: `0x807B05B0` (`d_basesNP`), 272 bytes.
pub unsafe fn finish_ending_load_807b05b0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let manager = read_u32(0x8042_A038);
    call2(platform::rel(0x807B_08A0usize), this as u32, 1);
    for id in [666, 689, 690, 704] {
        if call1(0x8008_F610, id) == 0 {
            return 0;
        }
    }
    call0(0x8009_3520);
    call1(0x8009_34D0, 1);
    call1(0x8009_3170, 1);
    call1(0x8009_31B0, 1);
    for i in 0..=8u32 {
        let format = platform::rel(0x8081_E660u32);
        call4(0x802E_16E8, stack as u32, 6, format, i + 1);
        call2(0x800D_F130, manager.wrapping_add(4), stack as u32);
    }
    call2(0x800D_F130, manager.wrapping_add(4), platform::rel(0x8081_E674u32));
    call0(0x8010_3090);
    1
}

/// Mounts the resources listed for this scene's kind, then the two common ones.
///
/// # Original (untabled)
/// - Address: `0x807B4A90` (`d_basesNP`), 284 bytes.
pub unsafe fn mount_scene_resources_807b4a90(this: usize) -> u32 {
    let data = platform::rel(0x8081_F6B8usize);
    let settings = read_u32(this + 4);
    let manager = read_u32(0x8042_A038);
    let kind = settings & 3;
    let (first, count) = if kind <= 1 {
        (284, 25)
    } else if kind == 2 {
        (416, 7)
    } else {
        (480, 12)
    };
    for i in 0..count {
        let name = read_u32(data + first + i * 4);
        call4(0x800D_F840, manager, (data + 1056) as u32, name, 0);
    }
    call4(0x800D_F840, manager, (data + 1056) as u32, (data + 1068) as u32, 0);
    call4(0x800D_F840, manager, (data + 1056) as u32, (data + 1080) as u32, 0);
    1
}
