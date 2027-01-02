//! Hand-written `d_en_bossNP` and `d_enemiesNP` functions with loops, shared tails and other odd shapes.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8,
    write_f32, write_u16, write_u32, write_u8,
};

/// Reads slot `slot` of the vtable whose pointer is stored at `vptr`.
unsafe fn method(vptr: usize, slot: usize) -> usize {
    read_u32(read_u32(vptr).wrapping_add(slot as u32) as usize) as usize
}

/// Calls virtual slot `slot` of the actor's `+0x60` vtable.
unsafe fn actor_virtual(this: usize, slot: usize) -> u32 {
    call1(method(this + 0x60, slot), this as u32)
}

/// Single-precision multiply.
fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

/// Single-precision add.
fn add(a: f32, b: f32) -> f32 {
    fadds(f64::from(a), f64::from(b))
}

/// Single-precision subtract.
fn sub(a: f32, b: f32) -> f32 {
    fsubs(f64::from(a), f64::from(b))
}

/// Converts `value` as the original does: through the bias double it loads from `bias`.
unsafe fn int_to_f32(value: i32, bias: usize) -> f32 {
    let at = platform::rel(bias);
    let magic = f64::from_bits((u64::from(read_u32(at)) << 32) | u64::from(read_u32(at + 4)));
    let biased = f64::from_bits(0x4330_0000_0000_0000 | u64::from(value as u32 ^ 0x8000_0000));
    fsubs(biased, magic)
}

/// Plays `sound_id` through virtual slot `+0x30` of the `+0x544` object.
unsafe fn play_sound(this: usize, sound_id: u32) {
    let vtable = read_u32(this + 0x544) as usize;
    let channel = read_u16(this + 0x5F0) as i16 as i32 as u32;
    let sound = read_u32(vtable + 0x30) as usize;
    call4(sound, (this + 0x544) as u32, sound_id, channel, 0);
}

/// Static initializer: fills the constant tables and builds the 22 state descriptors.
///
/// # Original (untabled)
/// - Address: `0x80C41580` (`d_en_bossNP`), 4872 bytes.
pub unsafe fn static_init_80c41580() {
    let bss = platform::rel(0x80C6_FF70usize);
    let data = platform::rel(0x80C6_71B8usize);
    let constants = platform::rel(0x80C5_8748usize);

    let guard = read_u8(bss + 0x580);
    let base = read_f32(constants + 0xD8);
    let first = read_f32(constants + 0x1C4);
    let second = read_f32(constants + 0x14C);
    let third = read_f32(constants + 0x1C8);
    let fourth = read_f32(constants + 0x1CC);
    for (index, value) in [first, second, third, fourth].into_iter().enumerate() {
        write_f32(data + 0x48 + 0x14 + index * 8, base);
        write_f32(data + 0x48 + 0x18 + index * 8, value);
    }
    let ids: [u32; 15] = [
        1231, 1232, 1233, 1234, 1097, 1235, 1221, 1225, 1227, 1228, 1097, 1229, 1097, 1097, 1097,
    ];
    for (index, id) in ids.into_iter().enumerate() {
        write_u32(data + 0x320 + index * 8, id);
    }

    if guard == 0 {
        let zero = read_f32(constants + 0xE4);
        let start = read_f32(constants + 0xDC);
        let a = read_f32(constants + 0x1D0);
        let b = read_f32(constants + 0x1B4);
        let c = read_f32(constants + 0x1AC);
        let table = data + 920;
        write_f32(table + 0x5C, start);
        write_f32(table + 0x60, a);
        write_f32(table + 0x64, b);
        write_f32(table + 0x68, c);
        write_f32(table + 0x6C, start);
        write_f32(table + 0x70, zero);
        write_f32(table + 0x74, zero);
        write_f32(table + 0x78, zero);
        write_u8(bss + 0x580, 1);
    }

    // (name offset in data, getter of the descriptor's last word)
    let states: [(usize, usize); 22] = [
        (3976, 0x80C3_D620),
        (4012, 0x80C3_D630),
        (4048, 0x80C3_D640),
        (4088, 0x80C3_D650),
        (4124, 0x80C3_D660),
        (4160, 0x80C3_D670),
        (4192, 0x80C3_D680),
        (4228, 0x80C3_D690),
        (4264, 0x80C3_D6A0),
        (4300, 0x80C4_2990),
        (4336, 0x80C4_2980),
        (4372, 0x80C4_2970),
        (4412, 0x80C4_2960),
        (4448, 0x80C3_D6B0),
        (4488, 0x80C3_D6C0),
        (4528, 0x80C3_D6D0),
        (4564, 0x80C3_D6E0),
        (4608, 0x80C3_D6F0),
        (4648, 0x80C3_D700),
        (4692, 0x80C3_D710),
        (4736, 0x80C4_2950),
        (4772, 0x80C3_D720),
    ];
    for (index, (name, getter)) in states.into_iter().enumerate() {
        // Three member-function pointers of three words each.
        let source = data + 0xC70 + index * 0x24;
        let mut words = [0u32; 9];
        for (word, value) in words.iter_mut().enumerate() {
            *value = read_u32(source + word * 4);
        }
        let descriptor = bss + 12 + index * 64;
        let result = call1(platform::rel(getter), (source + 0x18) as u32);
        call2(0x8015_F7C0, descriptor as u32, (data + name) as u32);
        for (slot, word) in [6usize, 7, 8, 3, 4, 5, 0, 1, 2].into_iter().enumerate() {
            write_u32(descriptor + 0xC + slot * 4, words[word]);
        }
        write_u32(descriptor, platform::rel(0x80C6_8484u32));
        write_u32(descriptor + 0x30, result);
        let register = platform::guest_fn!(
            platform::rel(0x80C0_0160usize),
            fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        );
        register(
            descriptor as u32,
            platform::rel(0x80C4_28F0u32),
            (bss + index * 64) as u32,
            words[1],
            words[0],
            words[5],
            words[4],
            words[3],
        );
    }
}

/// Fills the eight floats at the start of `+0x14` of the object at `+0x754`, if there is one.
///
/// # Original (untabled)
/// - Address: `0x80C43500` (`d_en_bossNP`), 116 bytes.
pub unsafe fn fill_754_floats_80c43500(this: usize) -> u32 {
    let object = read_u32(this + 0x754) as usize;
    if object == 0 {
        return this as u32;
    }
    let constants = platform::rel(0x80C5_8A90usize);
    let value = read_f32(constants);
    write_f32(object + 0x14, value);
    let value = read_f32(constants + 4);
    let target = read_u32(this + 0x754) as usize;
    let next = read_f32(constants + 8);
    write_f32(target + 0x18, value);
    let value = read_f32(constants + 0xC);
    let target = read_u32(this + 0x754) as usize;
    let f3 = read_f32(constants + 0x10);
    write_f32(target + 0x1C, next);
    let f2 = read_f32(constants + 0x14);
    let target = read_u32(this + 0x754) as usize;
    let f1 = read_f32(constants + 0x18);
    write_f32(target + 0x20, value);
    let value = read_f32(constants + 0x1C);
    let target = read_u32(this + 0x754) as usize;
    write_f32(target + 0x24, f3);
    let target = read_u32(this + 0x754) as usize;
    write_f32(target + 0x28, f2);
    let target = read_u32(this + 0x754) as usize;
    write_f32(target + 0x2C, f1);
    let target = read_u32(this + 0x754) as usize;
    write_f32(target + 0x30, value);
    target as u32
}

/// Binds the clip `name` to the `+0x644` animation and starts it with the rates
/// at `constants + offset`.
unsafe fn start_height_clip(this: usize, name: u32, constants: usize, offset: usize) {
    let clip = call2(0x8023_A0B0, (this + 0x600) as u32, name);
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack, clip);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let blend = read_f32(constants + offset + 4);
    platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))((this + 0x604) as u32, (this + 0x644) as u32, blend);
    let rate = read_f32(constants + offset);
    platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 0x644) as u32, rate);
}

/// Sorts how far up the `+0x840`..`+0x844` range the actor is into steps 0 to 3
/// and clears `+0xB4`.
unsafe fn height_step(this: usize, constants: usize, clamp: usize, limits: usize) -> usize {
    let sample = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let first = sample();
    let top = add(read_f32(this + 0x840), first);
    let second = sample();
    let bottom = read_f32(this + 0x844);
    let height = read_f32(this + 0xAC);
    let bottom = add(bottom, second);
    let limit = read_f32(constants + clamp);
    let mut ratio = sub(top, height).abs() / sub(top, bottom).abs();
    if ratio >= limit {
        ratio = limit;
    }
    let low = read_f32(constants + clamp + 4);
    let speed = read_f32(constants + limits);
    write_f32(this + 0xB4, speed);
    if ratio >= low && ratio < read_f32(constants + limits + 4) {
        0
    } else if ratio >= read_f32(constants + limits + 4) && ratio < read_f32(constants + limits + 8) {
        1
    } else if ratio >= read_f32(constants + limits + 8) && ratio < read_f32(constants + limits + 0xC) {
        2
    } else {
        3
    }
}

/// Calls virtual slots `+0x528` and `+0x588`, then loads the step's timer and speeds.
/// With `read_channel`, also returns the sound channel, read before the stores.
unsafe fn apply_height_step(
    this: usize,
    constants: usize,
    clamp: usize,
    table: usize,
    step: usize,
    read_channel: bool,
) -> u32 {
    actor_virtual(this, 0x528);
    actor_virtual(this, 0x588);
    let a = read_f32(constants + table + 0x20 + step * 4);
    let c = read_f32(constants + table + 0x10 + step * 4);
    let b = read_f32(constants + table + step * 4);
    let d = read_f32(constants + clamp + 4);
    write_u16(this + 0x500, 20);
    let channel = if read_channel { read_u16(this + 0x5F0) as i16 as i32 as u32 } else { 0 };
    write_f32(this + 0x114, a);
    write_f32(this + 0xE8, b);
    write_f32(this + 0xEC, c);
    write_f32(this + 0xF0, d);
    channel
}

/// Starts a jump chosen by the actor's height.
///
/// # Original (untabled)
/// - Address: `0x80C45480` (`d_en_bossNP`), 488 bytes.
pub unsafe fn start_height_jump_80c45480(this: usize) {
    let constants = platform::rel(0x80C5_89B0usize);
    let object = read_u32(this + 0x754) as usize;
    if read_u32(object) != 0 {
        let name = read_u32(object + 0xC);
        start_height_clip(this, name, constants, 0x14C);
    }
    let step = height_step(this, constants, 0x14C, 0x1E8);
    apply_height_step(this, constants, 0x14C, 0x1B8, step, false);
    call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1403, 0);
    write_u32(this + 0x360, 1);
}

/// Adds the `+4` object's heading to the yaw of the joint whose name is at `name`.
unsafe fn add_yaw_to_joint(owner: usize, index: u32, xf: usize, resource: usize, name: usize, bias: usize) {
    let entry = call2(0x8023_B300, resource as u32, index) as usize;
    let offset = read_u32(entry + 8) as usize;
    let joint_name = if offset == 0 { 0 } else { (entry as u32).wrapping_add(offset as u32) };
    if call2(0x802E_1AB4, joint_name, platform::rel(name) as u32) == 0 {
        let raw = read_u16(read_u32(owner + 4) as usize + 0x790) as i16 as i32;
        let degrees = int_to_f32((raw * 90) / 0x4000, bias);
        let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
        let stack = locals.as_mut_ptr() as usize;
        call2(0x8024_1710, xf as u32, stack as u32);
        let yaw = read_f32(stack + 8);
        write_f32(stack + 8, add(yaw, degrees));
        call2(0x8024_1AA0, xf as u32, stack as u32);
    }
}

/// Joint callback: turns one named joint by the actor's heading.
///
/// # Original (untabled)
/// - Address: `0x80C45740` (`d_en_bossNP`), 208 bytes.
pub unsafe fn add_joint_heading_80c45740(owner: usize, _arg4: u32, xf: usize, resource: usize) {
    add_yaw_to_joint(owner, _arg4, xf, resource, 0x80C6_898C, 0x80C5_8B20);
}

/// Per-frame update of a falling-and-bouncing state.
///
/// # Original (untabled)
/// - Address: `0x80C48700` (`d_en_bossNP`), 500 bytes.
pub unsafe fn update_bounce_state_80c48700(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let value = read_f32(platform::rel(0x80C5_8D34usize));
        write_f32(this + 0xEC, value);
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    let angle = read_u16(this + 0x102);
    let turn = read_u16(this + 0xAC0);
    write_u16(this + 0x102, angle.wrapping_add(turn));
    actor_virtual(this, 0x570);
    actor_virtual(this, 0x544);
    actor_virtual(this, 0x548);
    match read_u32(this + 0x360) {
        1 => {
            call3(0x8015_F4F0, (this + 0x104) as u32, 0, 128);
            if read_u8(this + 0x348) == 0 {
                let y = read_f32(this + 0xAC);
                if y >= read_f32(this + 0xE84) {
                    let value = read_f32(this + 0xE80);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, value);
                }
            } else {
                let y = read_f32(this + 0xAC);
                if y <= read_f32(this + 0xE88) {
                    let value = read_f32(this + 0xE7C);
                    write_u32(this + 0x360, 2);
                    write_f32(this + 0xF4, value);
                }
            }
            if read_u16(this + 0x500) == 0 {
                write_u32(this + 0x360, 3);
            }
        }
        2 => {
            let side = read_u8(this + 0x348) as usize;
            let angle = read_u16(platform::rel(0x80C5_8D90usize) + side * 2) as i16;
            call3(0x8015_F4F0, (this + 0x104) as u32, angle as i32 as u32, 128);
            let side = read_u8(this + 0x348);
            if side == 0 {
                let speed = read_f32(this + 0xE8);
                if speed < read_f32(platform::rel(0x80C5_8D34usize)) {
                    write_u8(this + 0x348, side ^ 1);
                    write_u32(this + 0x360, 1);
                }
            } else {
                let speed = read_f32(this + 0xE8);
                if speed > read_f32(platform::rel(0x80C5_8D34usize)) {
                    write_u8(this + 0x348, side ^ 1);
                    write_u32(this + 0x360, 1);
                }
            }
        }
        3 => {
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_0C84u32));
        }
        _ => {}
    }
}

/// Starts a jump chosen by the actor's height.
///
/// # Original (untabled)
/// - Address: `0x80C491B0` (`d_en_bossNP`), 492 bytes.
pub unsafe fn start_height_jump_80c491b0(this: usize) {
    let constants = platform::rel(0x80C5_8C68usize);
    let object = read_u32(this + 0x754) as usize;
    if read_u32(object) != 0 {
        start_height_clip(this, platform::rel(0x80C6_99ECu32), constants, 0xC8);
    }
    let step = height_step(this, constants, 0xC8, 0x178);
    apply_height_step(this, constants, 0xC8, 0x148, step, false);
    call3(method(this + 0x544, 0x24), (this + 0x544) as u32, 1330, 0);
    write_u32(this + 0x360, 1);
}

/// Joint callback: turns one named joint by the actor's heading.
///
/// # Original (untabled)
/// - Address: `0x80C49470` (`d_en_bossNP`), 208 bytes.
pub unsafe fn add_joint_heading_80c49470(owner: usize, _arg4: u32, xf: usize, resource: usize) {
    add_yaw_to_joint(owner, _arg4, xf, resource, 0x80C6_99F4, 0x80C5_8D88);
}

/// Per-frame update: animation, turning points and the two hit states.
///
/// # Original (untabled)
/// - Address: `0x80C4BE40` (`d_en_bossNP`), 792 bytes.
pub unsafe fn update_attack_state_80c4be40(this: usize) {
    let constants = platform::rel(0x80C5_8EB0usize);
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call1(method(this + 0x6AC, 0x14), (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let value = read_f32(constants + 0xC8);
        write_f32(this + 0xEC, value);
    }
    let data = platform::rel(0x80C6_AAA8usize);
    {
        let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
        let stack = locals.as_mut_ptr() as usize;
        let joint = read_u32(data + 0x84);
        call4(0x800E_7880, stack as u32, (this + 0x604) as u32, joint, 0x8037_7DC8);
        let y = read_f32(stack + 4);
        let base = read_f32(this + 0xB0);
        let x_offset = read_f32(data + 0x58);
        let y_offset = sub(y, base);
        write_f32(this + 0x164, x_offset);
        let frame = read_f32(constants + 0x110);
        write_f32(this + 0x168, y_offset);
        let passed = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame);
        if passed != 0 {
            actor_virtual(this, 0x55C);
            actor_virtual(this, 0x528);
        }
    }
    let frame = read_f32(constants + 0x114);
    if platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame) != 0 {
        actor_virtual(this, 0x560);
        actor_virtual(this, 0x530);
    }
    let current = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let frame = current((this + 0x644) as u32);
    if frame > read_f32(constants + 0xC8) {
        let end = platform::guest_fn!(method(this + 0x60, 0x514), fn(u32) -> f32)(this as u32);
        let limit = sub(end, read_f32(constants + 0x118));
        if current((this + 0x644) as u32) <= limit {
            actor_virtual(this, 0x578);
        }
    }
    if call1(0x800A_B700, this as u32) != 0 {
        play_sound(this, 1357);
    }
    let held = read_u32(this + 0x770);
    let player = if held == 0 { 0 } else { call1(0x8016_2D00, held) as usize };
    if player == 0 {
        write_u32(this + 0x360, 2);
    }
    match read_u32(this + 0x360) {
        1 => {
            call2(0x800A_A6A0, this as u32, player as u32);
            if call1(0x800A_B700, this as u32) != 0 {
                let side = read_u8(this + 0x348) as usize;
                let value = read_u32(constants + 264 + side * 4);
                write_u32(player + 0x1048, value);
                actor_virtual(this, 0x4EC);
                actor_virtual(this, 0x4E8);
                actor_virtual(this, 0x58C);
                write_u32(this + 0x770, 0);
                let object = read_u32(this + 0x758) as usize;
                if read_u32(object + 0x10) != 0 {
                    let rate = read_f32(constants + 0xC8);
                    platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32))((this + 0x67C) as u32, 1, rate);
                }
                write_u32(this + 0x360, 2);
            }
        }
        2 => {
            if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
                let count = read_u32(this + 0x798).wrapping_sub(1);
                write_u32(this + 0x798, count);
                let slot = method(this + 0x60, 0xD4);
                if (count as i32) > 0 {
                    call2(slot, this as u32, 0x8035_82C4);
                } else {
                    call2(slot, this as u32, 0x8035_8384);
                }
            }
        }
        _ => {}
    }
}

/// Per-frame update: recovers, spins down and changes state on landing.
///
/// # Original (untabled)
/// - Address: `0x80C4C170` (`d_en_bossNP`), 640 bytes.
pub unsafe fn update_recover_state_80c4c170(this: usize) {
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call1(method(this + 0x6D8, 0x1C), (this + 0x6D8) as u32);
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 && read_u32(this + 0x794) != 2 {
        call1(0x800A_A480, this as u32);
        write_u32(this + 0x794, 2);
    }
    // Whether the object at `+0x394` answers for the state at `state`.
    let in_state = |state: u32| {
        let object = call1(method(this + 0x394, 0x2C), (this + 0x394) as u32);
        let query = method(object as usize, 0x14);
        call2(query, object, state) != 0
    };
    let mut move_actor = true;
    if in_state(0x8035_8404) || in_state(0x8035_8484) {
        let speed = read_f32(this + 0xEC);
        move_actor = speed >= read_f32(platform::rel(0x80C5_8F78usize)) || read_u32(this + 0x794) == 2;
    }
    if move_actor {
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
    }
    if read_u32(this + 0x794) == 2 {
        let turn = read_u16(this + 0xAC0).wrapping_add(512);
        write_u16(this + 0xAC0, turn);
        if turn as i16 > 6144 {
            write_u16(this + 0xAC0, 6144);
        }
        let angle = read_u16(this + 0x102);
        let turn = read_u16(this + 0xAC0);
        write_u16(this + 0x102, angle.wrapping_add(turn));
        actor_virtual(this, 0x570);
        actor_virtual(this, 0x544);
    } else if in_state(0x8035_8404) {
        actor_virtual(this, 0x53C);
    }
    write_u16(this + 0x104, 0);
    let ground = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    if read_f32(this + 0xB0) <= ground && call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        actor_virtual(this, 0x564);
        actor_virtual(this, 0x534);
        let count = read_u32(this + 0xAA0).wrapping_sub(1);
        write_u32(this + 0xAA0, count);
        if (count as i32) > 0 {
            let value = read_f32(platform::rel(0x80C5_8FD0usize) + (count as usize) * 4);
            write_f32(this + 0xEC, value);
        } else {
            let value = read_f32(platform::rel(0x80C5_8F78usize));
            write_f32(this + 0xEC, value);
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_108Cu32));
        }
    }
}

/// Per-frame update: aligns the `+0xE7C` object to the actor's matrix and plays step sounds.
///
/// # Original (untabled)
/// - Address: `0x80C4CEA0` (`d_en_bossNP`), 536 bytes.
pub unsafe fn update_follow_state_80c4cea0(this: usize) {
    let constants = platform::rel(0x80C5_8EB0usize);
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    actor_virtual(this, 0x5E0);
    actor_virtual(this, 0x558);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    {
        let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
        let stack = locals.as_mut_ptr() as usize;
        let model = call1(0x8016_8400, (this + 0x604) as u32);
        write_u32(stack, model);
        let node = call2(0x8023_B200, stack as u32, platform::rel(0x80C6_ABDCu32)) as usize;
        let joint = if node != 0 { read_u32(node + 0xC) } else { 0 };
        let matrix = stack + 32;
        call3(0x8016_8180, (this + 0x604) as u32, joint, matrix as u32);
        let axis = stack + 16;
        // Normalise the three axis columns of the matrix.
        for column in 0..3usize {
            let entry = matrix + column * 4;
            let x = read_f32(entry);
            let y = read_f32(entry + 0x10);
            let z = read_f32(entry + 0x20);
            write_f32(axis, x);
            write_f32(axis + 4, y);
            write_f32(axis + 8, z);
            call1(0x8017_0980, axis as u32);
            let x = read_f32(axis);
            write_f32(entry, x);
            let y = read_f32(axis + 4);
            write_f32(entry + 0x10, y);
            let z = read_f32(axis + 8);
            write_f32(entry + 0x20, z);
        }
        call2(method(this + 0xE7C, 0xB4), (this + 0xE7C) as u32, matrix as u32);
    }
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let value = read_f32(constants + 0xC8);
        write_f32(this + 0xEC, value);
    }
    actor_virtual(this, 0x580);
    let passed = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    for (frame_offset, sound_id) in [(0x13Cusize, 1367u32), (0xFC, 1366)] {
        let frame = read_f32(constants + frame_offset);
        if passed((this + 0x644) as u32, frame) != 0 {
            play_sound(this, sound_id);
        }
    }
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        call1(method(this + 0xE7C, 0x10), (this + 0xE7C) as u32);
        call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_0ECCu32));
    }
}

/// Per-frame update: waits until the actor lands, then changes state.
///
/// # Original (untabled)
/// - Address: `0x80C4D4B0` (`d_en_bossNP`), 192 bytes.
pub unsafe fn update_landing_state_80c4d4b0(this: usize) {
    call1(method(this + 0x604, 0x1C), (this + 0x604) as u32);
    call1(method(this + 0x6AC, 0x14), (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let limit = platform::rel(0x80C5_8F78usize);
    if read_f32(this + 0xEC) < read_f32(limit) {
        let ground = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
        if read_f32(this + 0xB0) < ground && call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
            let value = read_f32(limit);
            write_f32(this + 0xEC, value);
            call2(method(this + 0x60, 0xD4), this as u32, platform::rel(0x80C7_0F4Cu32));
        }
    }
}

/// Starts a jump chosen by the actor's height.
///
/// # Original (untabled)
/// - Address: `0x80C4DC80` (`d_en_bossNP`), 496 bytes.
pub unsafe fn start_height_jump_80c4dc80(this: usize) {
    let constants = platform::rel(0x80C5_8EB0usize);
    let object = read_u32(this + 0x754) as usize;
    if read_u32(object) != 0 {
        start_height_clip(this, platform::rel(0x80C6_ABB8u32), constants, 0xC4);
    }
    let step = height_step(this, constants, 0xC4, 0x190);
    let channel = apply_height_step(this, constants, 0xC4, 0x160, step, true);
    let sound = method(this + 0x544, 0x30);
    call4(sound, (this + 0x544) as u32, 1373, channel, 0);
    write_u32(this + 0x360, 1);
}

/// Joint callback: turns one named joint by the actor's heading.
///
/// # Original (untabled)
/// - Address: `0x80C4DF40` (`d_en_bossNP`), 208 bytes.
pub unsafe fn add_joint_heading_80c4df40(owner: usize, _arg4: u32, xf: usize, resource: usize) {
    add_yaw_to_joint(owner, _arg4, xf, resource, 0x80C6_AC2C, 0x80C5_8FB0);
}

/// Sets or clears bit 0 of the flag byte of the pane whose pointer is at `pane`.
unsafe fn set_pane_visible(pane: usize, visible: bool) {
    let object = read_u32(pane) as usize;
    let flags = read_u8(object + 0xBB) & 0xFE;
    write_u8(object + 0xBB, flags | visible as u8);
}

/// Loads the layout, binds its parts and sets the first visibility. Returns 1 when done.
///
/// # Original (untabled)
/// - Address: `0x80C4F720` (`d_en_bossNP`), 1100 bytes.
pub unsafe fn create_layout_80c4f720(this: usize) -> u32 {
    if read_u8(this + 0x2E0) != 0 {
        return 1;
    }
    let names = platform::rel(0x80C6_B918usize);
    if call3(0x800C_8CB0, this as u32, (names + 2036) as u32, 0) == 0 {
        return 0;
    }
    call3(method(this + 8, 0x14), this as u32, (names + 2056) as u32, 0);
    call3(0x800C_8FB0, this as u32, (names + 368) as u32, 8);
    call4(0x800C_90F0, this as u32, (names + 512) as u32, platform::rel(0x80C5_9138u32), 15);
    let resource = call1(0x8000_7220, this as u32);
    write_u32(this + 0x198, resource);
    call5(
        0x800C_8F20,
        this as u32,
        (names + 648) as u32,
        platform::rel(0x80C5_9178u32),
        200,
        6,
    );
    call4(0x800C_8EB0, this as u32, (names + 1056) as u32, (this + 412) as u32, 28);
    let messages = platform::guest_fn!(0x800C_DC60, fn() -> u32);
    let message = messages();
    for index in 13..=22usize {
        let pane = read_u32(this + 52 + (index - 13) * 4 + 0x19C);
        call5(0x800C_9A60, pane, message, 102, 42, 0);
    }
    call4(0x800C_8E40, this as u32, (names + 1560) as u32, (this + 524) as u32, 34);
    call4(0x800C_8D60, this as u32, (names + 1960) as u32, (this + 660) as u32, 19);
    call1(platform::rel(0x80C4_F3A0usize), this as u32);

    set_pane_visible(this + 0x198, true);
    let mode = read_u32(0x8031_5B98);
    set_pane_visible(this + 0x2DC, mode == 1);

    let pane_20c = read_u32(this + 0x20C) as usize;
    let info = read_u32(0x8042_9F7C) as usize;
    let flags = read_u8(pane_20c + 0xBB);
    write_u8(pane_20c + 0xBB, flags & 0xFE);
    for index in 0..10usize {
        set_pane_visible(this + 0x210 + index * 4, false);
    }
    let mut count = read_u32(info + 0x3E8) as i32;
    if count >= 10 {
        count = count.wrapping_sub(10);
    }
    for index in 0..5usize {
        set_pane_visible(this + 0x19C + index * 4, true);
    }
    if (read_u32(0x8042_9F80) & 0x40) != 0 && read_u32(info + 0x3E4) == 0 && count < 5 {
        set_pane_visible(this + 0x290, true);
        set_pane_visible(this + 0x200, false);
        set_pane_visible(this + 0x1A4, false);
        set_pane_visible(this + 0x1A8, false);
        let message = messages();
        let pane = read_u32(this + 0x1A0);
        call5(0x800C_9A60, pane, message, 102, 31, 0);
        write_u32(info + 0x3B8, count.wrapping_add(1) as u32);
        let pane = read_u32(this + 0x1AC);
        call5(0x800C_9A60, pane, message, 102, 33, 0);
        if (read_u32(0x8042_9F80) & 0x20) != 0 {
            set_pane_visible(this + 0x234, true);
        } else {
            set_pane_visible(this + 0x230, true);
        }
    } else {
        set_pane_visible(this + 0x290, false);
        set_pane_visible(this + 0x200, false);
        call1(platform::rel(0x80C4_F4B0usize), this as u32);
    }

    write_u8(this + 0x2E0, 1);
    write_u32(this + 0x2E4, 0);
    if read_u8(0x8042_A1B0) != 0 {
        let global = read_u32(0x8042_A2D8);
        call2(0x8010_E490, global, 1);
        write_u8(this + 0x2E2, 0);
    } else {
        write_u8(this + 0x2E2, 1);
    }
    write_u8(this + 0x2E3, 0);
    call1(0x800C_9500, this as u32);
    call3(0x800C_92F0, this as u32, 14, 0);
    write_u32(this + 0x304, 380);
    1
}

/// Once the layout is idle, starts the four animations that the table enables.
///
/// # Original (untabled)
/// - Address: `0x80C50670` (`d_en_bossNP`), 136 bytes.
pub unsafe fn start_enabled_anims_80c50670(this: usize) {
    if call2(0x800C_9610, this as u32, 0xFFFF_FFFF) != 0 {
        return;
    }
    for index in 0..4usize {
        if read_u32(0x8035_4E50 + index * 4) != 0 {
            call3(0x800C_92F0, this as u32, (index + 4) as u32, 0);
        }
    }
    write_u32(this + 0x2E4, 5);
}

/// Copies three floats, one at a time.
unsafe fn copy_vec(to: usize, from: usize) {
    for offset in [0usize, 4, 8] {
        let value = read_f32(from + offset);
        write_f32(to + offset, value);
    }
}

/// Sets up the world map camera from the player's node and position.
///
/// # Original (untabled)
/// - Address: `0x80C51F20` (`d_en_bossNP`), 996 bytes.
pub unsafe fn init_map_camera_80c51f20(this: usize) {
    let map = read_u32(0x8042_A18C) as usize;
    let course = read_u32(0x8042_9F7C) as usize;
    let area = || map.wrapping_add((read_u32(map + 0x338C) as usize).wrapping_mul(3064)).wrapping_add(416) as u32;
    let current = area();
    call2(0x800F_1040, current, (this + 0x3C) as u32);
    let current = area();
    call2(0x800F_1160, current, (this + 0x48) as u32);

    let constants = platform::rel(0x80C5_92C0usize);
    let y = read_f32(this + 0x40);
    let z = read_f32(this + 0x44);
    let x = read_f32(this + 0x3C);
    let x_offset = read_f32(constants);
    let x2 = read_f32(this + 0x48);
    let x_out = add(x, x_offset);
    let x2_offset = read_f32(constants + 4);
    let y2 = read_f32(this + 0x4C);
    let x2_out = add(x2, x2_offset);
    let z2 = read_f32(this + 0x50);
    write_f32(this + 0x54, x_out);
    let f1 = read_f32(constants + 8);
    write_f32(this + 0x64, y2);
    let f2 = read_f32(constants + 0xC);
    write_f32(this + 0x58, y);
    let f3 = read_f32(constants + 0x10);
    write_f32(this + 0x5C, z);
    let f4 = read_f32(constants + 0x14);
    write_f32(this + 0x68, z2);
    write_f32(this + 0x60, x2_out);
    write_f32(this + 0x24, x);
    write_f32(this + 0x28, y);
    write_f32(this + 0x2C, z);
    let player = read_u32(0x8042_A1A0) as usize;
    let node = read_u32(player + 0x22C);
    platform::guest_fn!(platform::rel(0x80C5_08F0usize), fn(u32, f32, f32, f32, f32))(
        (this + 0x7C) as u32,
        f1,
        f2,
        f3,
        f4,
    );

    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;

    if read_u32(course + 0x60) != 0 {
        call2(method(this + 4, 0x78), (stack + 12) as u32, this as u32);
        copy_vec(this + 0x24, stack + 12);
        write_u32(platform::rel(0x80C6_C81Cusize), 6);
        return;
    }

    let has = |mask: u32| {
        let record = map
            .wrapping_add((read_u32(map + 0x338C) as usize).wrapping_mul(0x1_6518))
            .wrapping_add(13204);
        call3(0x800F_57A0, record as u32, node, mask) != 0
    };
    let link = |index: u32| call2(0x800F_10B0, area(), index) != 0;
    let phase: u32 = if has(4) && (link(0) || link(1)) {
        0
    } else if has(8) && link(2) {
        2
    } else if has(16) && link(3) {
        3
    } else if has(32) && link(4) {
        4
    } else {
        5
    };
    let mut moved = false;
    if phase != 5 {
        let current = area();
        call3(0x800F_10D0, current, phase, (stack + 36) as u32);
        let value = read_f32(stack + 36);
        write_f32(this + 0x24, value);
        moved = true;
        let value = read_f32(stack + 40);
        write_f32(this + 0x28, value);
        let value = read_f32(stack + 44);
        write_f32(this + 0x2C, value);
        call1(method(this + 4, 0x6C), this as u32);
    }
    let player = read_u32(0x8042_A1A0);
    if call1(platform::rel(0x8079_A350usize), player) != 0 {
        let zero = read_f32(platform::rel(0x80C5_92B8usize));
        for vector in [0x80C7_1158usize, 0x80C7_1164, 0x80C7_1170] {
            for offset in [0usize, 4, 8] {
                write_f32(platform::rel(vector) + offset, zero);
            }
        }
        write_u32(platform::rel(0x80C6_C81Cusize), 1);
    } else if !moved {
        let player = read_u32(0x8042_A1A0);
        if call2(platform::rel(0x8079_A4B0usize), player, node) != 0 {
            let x = read_f32(this + 0x3C);
            let y = read_f32(this + 0x40);
            let z = read_f32(this + 0x44);
            write_f32(this + 0x24, x);
            write_f32(this + 0x28, y);
            write_f32(this + 0x2C, z);
        } else {
            call2(method(this + 4, 0x78), (stack + 24) as u32, this as u32);
            copy_vec(this + 0x24, stack + 24);
        }
        write_u32(platform::rel(0x80C6_C81Cusize), 4);
    }
}

/// Computes this frame's scroll velocity `+0xC4..+0xCC` from `+0xB8..+0xC0`.
/// Returns the `axis` input and zero, both read before the stores.
unsafe fn scroll_velocity(this: usize, step: f32, axis: usize) -> (f32, f32) {
    let step = step.abs();
    let duration = read_f32(this + 0x118);
    let total = read_f32(platform::rel(0x80C5_92BCusize));
    let z = read_f32(this + 0xC0);
    let scale = total / duration;
    let y = read_f32(this + 0xBC);
    let x = read_f32(this + 0xB8);
    let input = read_f32(this + axis);
    let none = read_f32(platform::rel(0x80C5_92B8usize));
    let z = mul(mul(z, step), scale);
    let y = mul(mul(y, step), scale);
    let x = mul(mul(x, step), scale);
    write_f32(this + 0xC4, x);
    write_f32(this + 0xC8, y);
    write_f32(this + 0xCC, z);
    (input, none)
}

/// Adds the velocity `+0xC4..+0xCC` to the offset `+0x10C..+0x114`.
unsafe fn add_scroll_velocity(this: usize) {
    let x = read_f32(this + 0x10C);
    let vx = read_f32(this + 0xC4);
    let y = read_f32(this + 0x110);
    let x = add(x, vx);
    let vy = read_f32(this + 0xC8);
    let z = read_f32(this + 0x114);
    let vz = read_f32(this + 0xCC);
    let y = add(y, vy);
    write_f32(this + 0x10C, x);
    let z = add(z, vz);
    write_f32(this + 0x110, y);
    write_f32(this + 0x114, z);
}

/// Tells the camera that the scroll has finished.
unsafe fn finish_scroll(this: usize) {
    call3(platform::rel(0x80C5_6240usize), this as u32, 8, 0);
    call3(platform::rel(0x80C5_6270usize), this as u32, 8, 0);
}

/// Scrolls the camera horizontally by one step and stops it at its limits.
///
/// # Original (untabled)
/// - Address: `0x80C52AA0` (`d_en_bossNP`), 628 bytes.
pub unsafe fn scroll_camera_x_80c52aa0(this: usize, step: f32) {
    if read_u8(this + 0x140) == 0 {
        return;
    }
    let zero = platform::rel(0x80C5_92B8usize);
    let duration = read_f32(this + 0x118);
    if read_f32(zero) == duration {
        return;
    }
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let high = stack + 48;
    let low = stack + 36;
    let position = stack + 24;
    call2(0x800F_9F10, high as u32, low as u32);
    call2(0x800F_9CD0, position as u32, (this + 308) as u32);
    let (speed, none) = scroll_velocity(this, step, 0xB8);

    let mut stopped = false;
    if (speed < none && read_f32(this + 0x24) <= read_f32(this + 0x3C))
        || (read_f32(this + 0xB8) > read_f32(zero) && read_f32(this + 0x24) >= read_f32(this + 0x48))
    {
        stopped = true;
        let value = read_f32(zero);
        write_f32(this + 0xC4, value);
    }
    if (read_f32(this + 0xB8) > read_f32(zero) && read_f32(position) < read_f32(low))
        || (read_f32(this + 0xB8) < read_f32(zero) && read_f32(position) > read_f32(high))
    {
        stopped = true;
        let value = read_f32(zero);
        write_f32(this + 0xC4, value);
    }
    if (read_u32(this + 0x78) & 8) == 0 {
        let value = read_f32(zero);
        write_f32(this + 0xCC, value);
        write_f32(this + 0xC8, value);
    }
    if (read_u32(this + 0x78) & 8) != 0 && stopped {
        let (vy, none) = (read_f32(this + 0xBC), read_f32(zero));
        let above = (vy > none || read_f32(this + 0xC0) < none)
            && read_f32(position + 4) > read_f32(high + 4);
        if above || {
            let (vy, none) = (read_f32(this + 0xBC), read_f32(zero));
            (vy < none || read_f32(this + 0xC0) > none) && read_f32(position + 4) < read_f32(low + 4)
        } {
            finish_scroll(this);
        }
    }
    add_scroll_velocity(this);
}

/// Whether the scroll may continue along X from `point`.
///
/// # Original (untabled)
/// - Address: `0x80C52E20` (`d_en_bossNP`), 220 bytes.
pub unsafe fn check_scroll_x_80c52e20(this: usize, point: usize, out: usize) -> u32 {
    if (read_u32(this + 0x78) & 8) != 0 {
        return 1;
    }
    if call1(0x800F_A150, point as u32) == 0 {
        let x = read_f32(point);
        if !(x < read_f32(this + 0x3C) || x > read_f32(this + 0x48)) {
            return 1;
        }
    }
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x800F_9F10, (stack + 24) as u32, (stack + 12) as u32);
    call2(0x800F_9CD0, stack as u32, out as u32);
    let target = read_f32(out);
    if target > read_f32(point) {
        if read_f32(stack) < read_f32(stack + 12) {
            return 0;
        }
    } else if read_f32(stack) > read_f32(stack + 24) {
        return 0;
    }
    1
}

/// Stores the camera target `(x, y, z)` and returns its distance from `+0x88`.
/// `at` is the offset of the original's vector slot from `r1`.
unsafe fn measure_target(this: usize, x: f32, y: f32, z: f32, at: u32) -> f32 {
    let from_z = read_f32(this + 0x90);
    let from_y = read_f32(this + 0x8C);
    let from_x = read_f32(this + 0x88);
    let dz = sub(z, from_z);
    write_f32(this + 0x7C, x);
    let dy = sub(y, from_y);
    write_f32(this + 0x80, y);
    let dx = sub(x, from_x);
    write_f32(this + 0x84, z);
    write_u8(this + 0xA4, 1);
    let offset = platform::GuestLocal::at_frame(at, [dx, dy, dz]);
    let vector = offset.as_mut_ptr() as u32;
    platform::guest_fn!(0x801C_14C0, fn(u32) -> f32)(vector)
}

/// Starts the camera moving back inside the horizontal limits.
///
/// # Original (untabled)
/// - Address: `0x80C530C0` (`d_en_bossNP`), 668 bytes.
pub unsafe fn start_return_x_80c530c0(this: usize, kind: u32) {
    let player = read_u32(0x8042_A1A0) as usize;
    let left = read_f32(this + 0x54);
    let x = read_f32(player + 0xAC);
    let _z = read_f32(player + 0xB4);
    let _y = read_f32(player + 0xB0);
    let inside = left <= x && x <= read_f32(this + 0x60);
    if (read_u32(this + 0x78) & 1) == 0 {
        return;
    }
    let zero = platform::rel(0x80C5_92B8usize);
    let global = platform::rel(0x80C7_1164usize);
    match kind {
        0 => {
            let margin = read_f32(platform::rel(0x80C5_92C0usize));
            let mut target = read_f32(this + 0x3C);
            let wanted = sub(x, margin.abs());
            if !(wanted < target) {
                target = wanted;
            }
            let delta = sub(target, read_f32(this + 0x24));
            let c = read_f32(zero);
            let length = measure_target(this, delta, c, c, 0x14);
            let c = read_f32(zero);
            write_f32(this + 0xA0, length);
            write_f32(this + 0x88, c);
            write_f32(this + 0x8C, c);
            write_f32(this + 0x90, c);
            write_f32(global, delta);
            write_f32(global + 4, c);
            write_f32(global + 8, c);
            if !inside {
                write_f32(this + 0x88, delta);
                let value = read_f32(global + 4);
                write_f32(this + 0x8C, value);
                let value = read_f32(global + 8);
                write_f32(this + 0x90, value);
            }
            write_u32(platform::rel(0x80C6_C81Cusize), 0);
        }
        1 => {
            let constants = platform::rel(0x80C5_92C0usize);
            let mut target = read_f32(this + 0x48);
            let margin = read_f32(constants + 4);
            let wanted = add(x, margin.abs());
            if !(wanted > target) {
                target = wanted;
            }
            let delta = sub(target, read_f32(this + 0x24));
            let c = read_f32(zero);
            let length = measure_target(this, delta, c, c, 8);
            write_f32(this + 0xA0, length);
            let c = read_f32(zero);
            write_f32(global, delta);
            write_f32(global + 4, c);
            write_f32(global + 8, c);
            write_f32(this + 0x88, c);
            write_f32(this + 0x8C, c);
            write_f32(this + 0x90, c);
            if !inside {
                let value = read_f32(global);
                write_f32(this + 0x88, value);
                let value = read_f32(global + 4);
                write_f32(this + 0x8C, value);
                let value = read_f32(global + 8);
                write_f32(this + 0x90, value);
            }
            write_u32(platform::rel(0x80C6_C81Cusize), 1);
        }
        _ => {}
    }
}

/// Looks up the two map points of path segment `index` and returns their positions.
/// `first_at`/`second_at` are the caller's two position buffers, from `r1 + 8`.
unsafe fn segment_points(
    map: u32,
    path: usize,
    index: i32,
    first_at: usize,
    second_at: usize,
) -> ([f32; 3], [f32; 3]) {
    let start = read_u32(path + 0xC).wrapping_add((index as u32).wrapping_mul(5));
    let first = call2(0x8010_02C0, map, start);
    let next = (index as u32).wrapping_add(1).wrapping_mul(5);
    let end = read_u32(path + 0xC).wrapping_add(next);
    let second = call2(0x8010_02C0, map, end);
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    call3(0x8010_0200, (stack + first_at) as u32, map, first);
    let az = read_f32(stack + first_at + 8);
    let ay = read_f32(stack + first_at + 4);
    let ax = read_f32(stack + first_at);
    call3(0x8010_0200, (stack + second_at) as u32, map, second);
    let bx = read_f32(stack + second_at);
    let bz = read_f32(stack + second_at + 8);
    let by = read_f32(stack + second_at + 4);
    ([ax, ay, az], [bx, by, bz])
}

/// Turns the player's rotation towards the camera when the path's last node is of kind 0x4000.
unsafe fn face_last_node(this: usize, map: usize, path: usize, last: u32) {
    let index = read_u32(path + 0xC).wrapping_add(last.wrapping_mul(5));
    let node = call2(0x8010_02C0, map as u32, index);
    let record = map
        .wrapping_add((read_u32(map + 0x338C) as usize).wrapping_mul(0x1_6518))
        .wrapping_add(13204);
    if call3(0x800F_57A0, record as u32, node, 0x4000) == 0 {
        return;
    }
    let zero = platform::rel(0x80C5_92B8usize);
    let angle_at = platform::rel(0x80C5_9350usize);
    let c = read_f32(zero);
    let angle = read_f32(angle_at);
    let from_z = read_f32(this + 0x168);
    let from_y = read_f32(this + 0x164);
    let from_x = read_f32(this + 0x160);
    let dz = sub(angle, from_z);
    write_f32(this + 0x154, c);
    let dy = sub(c, from_y);
    let dx = sub(c, from_x);
    write_f32(this + 0x158, c);
    write_f32(this + 0x15C, angle);
    write_u8(this + 0x17C, 1);
    let offset = platform::GuestLocal::at_frame(8, [dx, dy, dz]);
    let vector = offset.as_mut_ptr() as u32;
    let length = platform::guest_fn!(0x801C_14C0, fn(u32) -> f32)(vector);
    let c = read_f32(zero);
    let angle = read_f32(angle_at);
    write_f32(this + 0x178, length);
    write_f32(this + 0x160, c);
    write_f32(this + 0x164, c);
    write_f32(this + 0x168, angle);
    call3(platform::rel(0x80C5_61E0usize), this as u32, 2, 1);
}

/// Asks `0x80C56EC0` whether segment `index` of the path has the `flag`.
unsafe fn segment_has(this: usize, path: usize, index: i32, flag: u32) -> bool {
    call4(platform::rel(0x80C5_6EC0usize), this as u32, path as u32, index as u32, flag) != 0
}

/// Walks the path and computes the camera's horizontal limit into `out`.
///
/// # Original (untabled)
/// - Address: `0x80C53360` (`d_en_bossNP`), 764 bytes.
pub unsafe fn path_limit_x_80c53360(out: usize, this: usize, path: usize) {
    let map = read_u32(0x8042_A18C) as usize;
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let start = stack + 96;
    let end = stack + 84;
    let area = || map.wrapping_add((read_u32(map + 0x338C) as usize).wrapping_mul(3064)).wrapping_add(416) as u32;
    let current = area();
    call2(0x800F_1040, current, start as u32);
    let current = area();
    call2(0x800F_1160, current, end as u32);
    copy_vec(out, start);

    let mut index = 0i32;
    let last = loop {
        let last = (read_u32(path + 0x10) as i32).wrapping_sub(1);
        if index >= last {
            break last;
        }
        let (a, b) = segment_points(map as u32, path, index, 48, 36);
        let x = read_f32(out);
        write_f32(out, add(x, sub(b[0], a[0])));
        if segment_has(this, path, index, 128) {
            let z = read_f32(out + 8);
            let y = read_f32(out + 4);
            write_f32(out + 8, add(z, sub(b[2], a[2])));
            write_f32(out + 4, add(y, sub(b[1], a[1])));
        }
        if segment_has(this, path, index, 0x40_0000) {
            let y = read_f32(out + 4);
            write_f32(out + 4, add(y, sub(b[1], a[1])));
        }
        if segment_has(this, path, index, 0x8000_0000) {
            let z = read_f32(out + 8);
            write_f32(out + 8, add(z, sub(b[2], a[2])));
        }
        index += 1;
    };
    face_last_node(this, map, path, last as u32);

    let constants = platform::rel(0x80C5_92C0usize);
    let left = read_f32(start);
    let x = read_f32(out);
    let margin = read_f32(constants + 4);
    let value = sub(x, sub(left, margin));
    write_f32(out, value);
    let limit = read_f32(end);
    if value > limit {
        write_f32(out, limit);
    }
}

/// Whether a camera move of `kind` may start along X.
///
/// # Original (untabled)
/// - Address: `0x80C53660` (`d_en_bossNP`), 144 bytes.
pub unsafe fn can_move_x_80c53660(this: usize, kind: u32) -> u32 {
    let state = platform::rel(0x80C6_C81Cusize);
    if kind == 5 && read_u32(state) == 1 {
        return 1;
    }
    if kind == 4 && read_u32(state) == 0 {
        return 1;
    }
    if kind <= 3 {
        return 1;
    }
    if kind == 4 {
        if read_f32(this + 0x24) <= read_f32(this + 0x3C) {
            return 1;
        }
    } else if kind == 5 && read_f32(this + 0x24) >= read_f32(this + 0x48) {
        return 1;
    }
    0
}

/// Scrolls the camera vertically by one step and stops it at its limits.
///
/// # Original (untabled)
/// - Address: `0x80C544B0` (`d_en_bossNP`), 780 bytes.
pub unsafe fn scroll_camera_z_80c544b0(this: usize, step: f32) {
    if read_u8(this + 0x140) == 0 {
        return;
    }
    let zero = platform::rel(0x80C5_92B8usize);
    let duration = read_f32(this + 0x118);
    if read_f32(zero) == duration {
        return;
    }
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let high = stack + 48;
    let low = stack + 36;
    let position = stack + 24;
    call2(0x800F_9F10, high as u32, low as u32);
    call2(0x800F_9CD0, position as u32, (this + 308) as u32);
    let (speed, none) = scroll_velocity(this, step, 0xC0);

    let mut stopped = false;
    if (speed < none && read_f32(this + 0x2C) <= read_f32(this + 0x50))
        || (read_f32(this + 0xC0) > read_f32(zero) && read_f32(this + 0x2C) >= read_f32(this + 0x44))
    {
        stopped = true;
        let value = read_f32(zero);
        write_f32(this + 0xCC, value);
    }
    if (read_f32(this + 0xC0) < read_f32(zero) && read_f32(position + 4) > read_f32(high + 4))
        || (read_f32(this + 0xC0) > read_f32(zero) && read_f32(position + 4) < read_f32(low + 4))
    {
        stopped = true;
        let value = read_f32(zero);
        write_f32(this + 0xCC, value);
    }
    if (read_u32(this + 0x78) & 8) == 0 {
        let value = read_f32(zero);
        write_f32(this + 0xC4, value);
        write_f32(this + 0xC8, value);
    }
    if (read_u32(this + 0x78) & 8) != 0 && stopped {
        if read_u8(this + 0x285) == 0
            && ((read_f32(this + 0xB8) > read_f32(zero) && read_f32(position) < read_f32(low))
                || (read_f32(this + 0xB8) < read_f32(zero) && read_f32(position) > read_f32(high))
                || read_f32(this + 0xB8) == read_f32(zero))
        {
            write_u8(this + 0x285, 1);
        }
        if read_u8(this + 0x286) == 0
            && ((read_f32(this + 0xBC) > read_f32(zero) && read_f32(position + 4) > read_f32(high + 4))
                || (read_f32(this + 0xBC) < read_f32(zero) && read_f32(position + 4) > read_f32(high + 4))
                || read_f32(this + 0xBC) == read_f32(zero))
        {
            write_u8(this + 0x286, 1);
        }
        if read_u8(this + 0x285) != 0 && read_u8(this + 0x286) != 0 {
            finish_scroll(this);
        }
    }
    add_scroll_velocity(this);
}

/// Whether the scroll may continue along Z from `point`.
///
/// # Original (untabled)
/// - Address: `0x80C549D0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn check_scroll_z_80c549d0(this: usize, point: usize, out: usize) -> u32 {
    if (read_u32(this + 0x78) & 8) != 0 {
        return 1;
    }
    if call1(0x800F_A1D0, point as u32) == 0 {
        let z = read_f32(point + 8);
        if !(z > read_f32(this + 0x44) || z < read_f32(this + 0x50)) {
            return 1;
        }
    }
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x800F_9F10, (stack + 24) as u32, (stack + 12) as u32);
    call2(0x800F_9CD0, stack as u32, out as u32);
    let target = read_f32(out + 8);
    if target > read_f32(point + 8) {
        if read_f32(stack + 4) < read_f32(stack + 16) {
            return 0;
        }
    } else if read_f32(stack + 4) > read_f32(stack + 28) {
        return 0;
    }
    1
}

/// Starts the camera moving back inside the vertical limits.
///
/// # Original (untabled)
/// - Address: `0x80C54BC0` (`d_en_bossNP`), 664 bytes.
pub unsafe fn start_return_z_80c54bc0(this: usize, kind: u32) {
    let player = read_u32(0x8042_A1A0) as usize;
    let top = read_f32(this + 0x5C);
    let z = read_f32(player + 0xB4);
    let _y = read_f32(player + 0xB0);
    let _x = read_f32(player + 0xAC);
    let inside = top >= z && z >= read_f32(this + 0x68);
    if (read_u32(this + 0x78) & 1) == 0 {
        return;
    }
    let zero = platform::rel(0x80C5_92B8usize);
    let global = platform::rel(0x80C7_1164usize);
    let (target, state, at) = match kind {
        4 => {
            let constants = platform::rel(0x80C5_92D8usize);
            let mut target = read_f32(this + 0x44);
            let margin = read_f32(constants + 4);
            let wanted = add(z, margin.abs());
            if !(wanted > target) {
                target = wanted;
            }
            (target, 4, 0x14)
        }
        5 => {
            let margin = read_f32(platform::rel(0x80C5_92D8usize));
            let mut target = read_f32(this + 0x50);
            let wanted = sub(z, margin.abs());
            if !(wanted < target) {
                target = wanted;
            }
            (target, 5, 8)
        }
        _ => return,
    };
    let delta = sub(target, read_f32(this + 0x2C));
    let c = read_f32(zero);
    let length = measure_target(this, c, c, delta, at);
    let c = read_f32(zero);
    write_f32(this + 0xA0, length);
    write_f32(this + 0x88, c);
    write_f32(this + 0x8C, c);
    write_f32(this + 0x90, c);
    write_f32(global, c);
    write_f32(global + 4, c);
    write_f32(global + 8, delta);
    if !inside {
        write_f32(this + 0x88, c);
        let value = read_f32(global + 4);
        write_f32(this + 0x8C, value);
        let value = read_f32(global + 8);
        write_f32(this + 0x90, value);
    }
    write_u32(platform::rel(0x80C6_C81Cusize), state);
}

/// Walks the path and computes the camera's vertical limit into `out`.
///
/// # Original (untabled)
/// - Address: `0x80C54E60` (`d_en_bossNP`), 796 bytes.
pub unsafe fn path_limit_z_80c54e60(out: usize, this: usize, path: usize) {
    let map = read_u32(0x8042_A18C) as usize;
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let start = stack + 96;
    let end = stack + 84;
    let area = || map.wrapping_add((read_u32(map + 0x338C) as usize).wrapping_mul(3064)).wrapping_add(416) as u32;
    let current = area();
    call2(0x800F_1040, current, start as u32);
    let current = area();
    call2(0x800F_1160, current, end as u32);
    copy_vec(out, start);

    let mut index = 0i32;
    let last = loop {
        let last = (read_u32(path + 0x10) as i32).wrapping_sub(1);
        if index >= last {
            break last;
        }
        let (a, b) = segment_points(map as u32, path, index, 48, 36);
        let z = read_f32(out + 8);
        write_f32(out + 8, add(z, sub(b[2], a[2])));
        if read_u32(this + 8) == 4 {
            let y = read_f32(out + 4);
            write_f32(out + 4, add(y, sub(b[1], a[1])));
        }
        if segment_has(this, path, index, 128) {
            let x = read_f32(out);
            let y = read_f32(out + 4);
            write_f32(out, add(x, sub(b[0], a[0])));
            write_f32(out + 4, add(y, sub(b[1], a[1])));
        }
        if segment_has(this, path, index, 0x40_0000) {
            let y = read_f32(out + 4);
            write_f32(out + 4, add(y, sub(b[1], a[1])));
        }
        if segment_has(this, path, index, 0x8000_0000) {
            let x = read_f32(out);
            write_f32(out, add(x, sub(b[0], a[0])));
        }
        index += 1;
    };
    face_last_node(this, map, path, last as u32);

    let constants = platform::rel(0x80C5_92D8usize);
    let top = read_f32(this + 0x44);
    let z = read_f32(out + 8);
    let margin = read_f32(constants + 4);
    let value = sub(z, sub(top, margin));
    write_f32(out + 8, value);
    let limit = read_f32(end + 8);
    if value < limit {
        write_f32(out + 8, limit);
    }
}

/// Whether a camera move of `kind` may start along Z.
///
/// # Original (untabled)
/// - Address: `0x80C55180` (`d_en_bossNP`), 160 bytes.
pub unsafe fn can_move_z_80c55180(this: usize, kind: u32) -> u32 {
    let state = platform::rel(0x80C6_C81Cusize);
    if kind == 2 && read_u32(state) == 4 {
        return 1;
    }
    if kind == 3 && read_u32(state) == 5 {
        return 1;
    }
    if kind == 4 || kind == 5 || kind <= 1 {
        return 1;
    }
    if kind == 2 {
        if read_f32(this + 0x2C) >= read_f32(this + 0x44) {
            return 1;
        }
    } else if kind == 3 && read_f32(this + 0x2C) <= read_f32(this + 0x50) {
        return 1;
    }
    0
}

/// Updates the camera and takes its height from the player's node.
///
/// # Original (untabled)
/// - Address: `0x80C558E0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn update_camera_height_80c558e0(this: usize) {
    let player = read_u32(0x8042_A1A0) as usize;
    let _z = read_f32(player + 0xB4);
    let _y = read_f32(player + 0xB0);
    let _x = read_f32(player + 0xAC);
    call1(platform::rel(0x80C5_3C60usize), this as u32);
    let offset = platform::guest_fn!(platform::rel(0x80C5_6390usize), fn(u32) -> f32)(this as u32);
    let height = read_f32(this + 0x28);
    write_f32(this + 0x28, add(height, offset));
    if platform::guest_fn!(0x8010_0900, fn() -> u32)() == 0 {
        let player = read_u32(0x8042_A1A0) as usize;
        let map = read_u32(0x8042_A18C);
        let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
        let stack = locals.as_mut_ptr() as usize;
        let node = read_u32(player + 0x22C);
        call3(0x8010_0200, (stack + 24) as u32, map, node);
        let value = read_f32(stack + 28);
        write_f32(this + 0x28, value);
    }
}

/// Stores the result of virtual slot `+0x60` of the `+4` vtable at `+0x190`.
///
/// # Original (untabled)
/// - Address: `0x80C56A90` (`d_en_bossNP`), 60 bytes.
pub unsafe fn cache_190_80c56a90(this: usize) {
    let value = platform::guest_fn!(method(this + 4, 0x60), fn(u32) -> f32)(this as u32);
    write_f32(this + 0x190, value);
}

/// Sums the height changes of the flagged path segments, negated when `reverse` is set.
///
/// # Original (untabled)
/// - Address: `0x80C56C90` (`d_en_bossNP`), 356 bytes.
pub unsafe fn path_height_80c56c90(this: usize, path: usize, reverse: u32) -> f32 {
    let map = read_u32(0x8042_A18C);
    call1(platform::rel(0x80C5_6E00usize), this as u32);
    let initial = read_f32(platform::rel(0x80C5_932Cusize));
    write_f32(this + 0x190, initial);
    let mut index = 0i32;
    loop {
        let last = (read_u32(path + 0x10) as i32).wrapping_sub(1);
        if index >= last {
            break;
        }
        let (a, b) = segment_points(map, path, index, 12, 0);
        if segment_has(this, path, index, 0x40_0000) {
            let sum = read_f32(this + 0x190);
            write_f32(this + 0x190, add(sum, sub(b[1], a[1])));
        }
        index += 1;
    }
    let sign = int_to_f32(if reverse != 0 { -1 } else { 1 }, 0x80C5_9348);
    mul(read_f32(this + 0x190), sign)
}

/// On the first frames of the level, starts the intro or lets the player skip it.
///
/// # Original (untabled)
/// - Address: `0x80A033B0` (`d_enemiesNP`), 264 bytes.
pub unsafe fn update_intro_80a033b0(this: usize) -> u32 {
    let game = read_u32(0x8042_9DD0) as usize;
    let extra = game.wrapping_add(0x9_0000);
    if read_u8(extra + 0xC4) >= 3 {
        if read_u8(this + 0x524) == 0 {
            call1(0x8007_A6A0, game as u32);
            write_u8(this + 0x524, 1);
        }
        return 1;
    }
    let started = read_u8(this + 0x524);
    if started == 0 {
        let count = u32::from(read_u8(this + 0x355)).wrapping_sub(1);
        let mask = platform::guest_fn!(0x802D_D1EC, fn(u32, u32, u32) -> u64)(0, 1, count);
        let masks = read_u32(0x8042_A078) as usize;
        let high_word = read_u32(masks);
        let low_word = read_u32(masks + 4);
        if ((high_word & (mask >> 32) as u32) | (low_word & mask as u32)) != 0 {
            call1(0x8007_A6A0, game as u32);
            write_u8(this + 0x524, 1);
        }
    } else if started == 1 && read_u8(extra + 0xC6) == 0 {
        let player = read_u8(this + 0x354);
        if player != 0 {
            let global = read_u32(0x8042_A078);
            call7(0x800E_41C0, global, u32::from(player - 1), 0, 1, 0, 0, 0);
        }
    }
    1
}

/// Releases the four held players, then records a hit on the actor in `source`.
///
/// # Original (untabled)
/// - Address: `0x80A04360` (`d_enemiesNP`), 480 bytes.
pub unsafe fn defeat_80a04360(this: usize, _arg4: u32, source: usize) -> u32 {
    for index in 0..4usize {
        let slot = this + index * 2;
        if read_u16(slot + 0x6B4) != 0 {
            let value = read_u8(this + index + 0x6C4) as i8 as i32 as u32;
            call2(platform::rel(0x80A0_3EA0usize), this as u32, value);
            write_u16(slot + 0x6B4, 0);
        } else if read_u16(slot + 0x6BC) != 0 {
            let entry = this + index;
            let player = read_u8(entry + 0x6CC) as i8 as i32 as u32;
            let object = call1(0x8005_F900, player);
            call1(0x8013_E5C0, object);
            write_u16(slot + 0x6BC, 0);
            write_u8(entry + 0x6D4, 0);
            write_u8(entry + 0x6CC, 0xFF);
        }
    }
    call1(0x8008_C380, (this + 1468) as u32);
    call1(platform::rel(0x80A0_4640usize), this as u32);
    let attacker = read_u32(source + 4) as usize;
    let threshold = read_f32(platform::rel(0x80B2_A994usize));
    let speed = read_f32(attacker + 0xE8);
    let direction = u8::from(!(speed >= threshold));
    let info = call1(method(attacker + 0x60, 0x6C), attacker as u32) as usize;
    let kind = read_u8(info);
    call1(method(this + 0x60, 0x15C), this as u32);

    let template = platform::rel(0x80B2_A9C8usize);
    let mut words = [0u32; 8];
    for (index, word) in words.iter_mut().enumerate() {
        *word = read_u32(template + index * 4);
    }
    let x = read_f32(0x8042_C1B0 + usize::from(direction) * 4);
    let y = read_f32(0x8042_C2D4);
    let z = read_f32(0x8042_C2D8);
    let w = read_f32(0x8042_C2D0);
    let result = call1(0x8009_F6D0, (this + 0x510) as u32);
    write_u32(this + 0x428, result);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, x);
    write_f32(this + 0x418, y);
    write_f32(this + 0x41C, z);
    write_f32(this + 0x420, w);
    write_u32(this + 0x424, words[4]);
    write_u32(this + 0x42C, words[6]);
    write_u8(this + 0x430, direction);
    write_u8(this + 0x431, kind);
    1
}
