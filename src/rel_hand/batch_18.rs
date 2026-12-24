//! Leftover REL functions with shared tails and jump tables, written by hand (batch 18).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, fadds, fsubs, read_f32, read_u16, read_u32, read_u8,
    write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

/// Reads an 8-byte double.
unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// Single-precision multiply.
fn fmuls(a: f64, b: f64) -> f32 {
    (a * b) as f32
}

/// Single-precision divide.
fn fdivs(a: f32, b: f32) -> f32 {
    (f64::from(a) / f64::from(b)) as f32
}

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Passes the hit on to the score manager, depending on the kill kind at `+0x431`.
///
/// # Original (untabled)
/// - Address: `0x806589C0` (`d_basesNP`), 148 bytes.
pub unsafe fn score_kill_806589c0(this: usize) {
    call1(platform::rel(0x8065_87B0usize), this as u32);
    let score = read_u32(this + 0x428);
    let kind = read_u8(this + 0x431) as i8 as i32 as u32;
    if (score as i32) < 0 {
        return;
    }
    if kind <= 3 {
        let manager = read_u32(0x8042_A050);
        let x = read_f32(0x8042_CC88);
        let y = read_f32(0x8042_CC8C);
        platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32))(
            manager,
            this as u32,
            score,
            kind,
            x,
            y,
        );
    } else if kind as i32 == 50 {
        let manager = read_u32(0x8042_A050);
        let x = read_f32(platform::rel(0x807C_8988usize));
        let y = read_f32(platform::rel(0x807C_89B0usize));
        platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, f32, f32))(
            manager,
            this as u32,
            score,
            x,
            y,
        );
    }
}

/// Whether the player at `index` takes part (`0x80663180`).
unsafe fn takes_part(this: usize, index: u32) -> bool {
    call2(platform::rel(0x8066_3180usize), this as u32, index) != 0
}

/// State 1 of the two demo steps: points every taking-part player, in the order given by
/// `0x800601E0`, at successive entries from `+0x3EC`. Returns whether all of them were ready.
unsafe fn gather_players(this: usize) -> bool {
    let data = platform::rel(0x807C_8B80usize);
    let mut target = this + 0x3EC;
    let mut all_ready = true;
    let mut index = 0u32;
    while (index as i32) < (read_u32(0x8042_9CA0) as i32) {
        let slot = call1(0x8006_01E0, index);
        let player = call1(0x8005_F900, slot);
        let slot = call1(0x8006_01E0, index);
        if takes_part(this, slot) {
            if (read_u32(player as usize + 0x10D4) & 1) != 0 {
                call3(0x8005_2080, player, target as u32, (data + 8) as u32);
            } else {
                all_ready = false;
            }
            target += 4;
        }
        index += 1;
    }
    all_ready
}

/// Turns a waiting player to the demo pose. Returns whether that player is still busy.
unsafe fn pose_player(player: u32) -> bool {
    let busy = call1(0x8005_2120, player) != 0;
    if call1(0x8005_2030, player) != 0 && (read_u32(player as usize + 0x10D4) & 1) != 0 {
        call2(0x8005_1F30, player, 0);
        call2(0x8005_2170, player, 147);
    }
    busy
}

/// Advances the step at `+0x360`.
unsafe fn next_step(this: usize) {
    let step = read_u32(this + 0x360);
    write_u32(this + 0x360, step.wrapping_add(1));
}

/// State 3: plays the message at `message` through the model at `+0x3D8`.
unsafe fn show_message(this: usize, message: usize) {
    let id = read_u32(this + 0x3D8);
    let actor = call1(0x8016_2D00, id);
    let method = method_at(actor as usize + 0x60, 0xD4);
    call2(method, actor, message as u32);
    next_step(this);
}

/// Whether the state of the actor returned by virtual `get_slot` of `actor` is named `name`.
unsafe fn player_state_is(actor: u32, get_slot: usize, name: usize) -> bool {
    let get = method_at(actor as usize + 0x60, get_slot);
    let part = call1(get, actor);
    let manager = part as usize + 0x394;
    let vtable = read_u32(manager) as usize;
    let current_of = read_u32(vtable + 0x28) as usize;
    let current = call1(current_of, manager as u32);
    let compare = method_at(current as usize, 0x14);
    call2(compare, current, name as u32) != 0
}

/// Starts the sequence on the state manager at `+0x394`.
unsafe fn leave_demo(this: usize) {
    let manager = this + 0x394;
    let vtable = read_u32(manager) as usize;
    let change = read_u32(vtable + 0x18) as usize;
    call2(change, manager as u32, 0x8035_26F0);
}

/// Runs one step of the demo at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x806633B0` (`d_basesNP`), 720 bytes.
pub unsafe fn demo_step_806633b0(this: usize) {
    let step = read_u32(this + 0x360);
    let sound = read_u32(0x8042_9C94);
    match step {
        1 => {
            if gather_players(this) {
                let data = platform::rel(0x807C_8B80usize);
                let step = read_u32(this + 0x360);
                let base = read_f32(this + 0x47C);
                let high = read_f32(data + 0x1C);
                let low = read_f32(data + 0x20);
                write_u32(this + 0x360, step.wrapping_add(1));
                let span = fsubs(f64::from(high), f64::from(low));
                write_f32(this + 0x464, fadds(f64::from(base), f64::from(span)));
            }
        }
        2 => {
            let mut idle = true;
            for index in 0..4u32 {
                let player = call1(0x8005_F900, index);
                if takes_part(this, index) && pose_player(player) {
                    idle = false;
                }
            }
            if idle && call1(0x8005_CDD0, sound) != 0 {
                next_step(this);
            }
        }
        3 => show_message(this, platform::rel(0x80C6_F338usize)),
        4 => {
            let id = read_u32(this + 0x3D8);
            let actor = call1(0x8016_2D00, id);
            if player_state_is(actor, 0x3F4, platform::rel(0x8082_B49Cusize)) {
                let speed = read_f32(platform::rel(0x807C_8B80usize) + 0x18);
                platform::guest_fn!(platform::rel(0x8066_3DF0usize), fn(u32, f32))(
                    this as u32,
                    speed,
                );
            } else if player_state_is(actor, 0x3F4, platform::rel(0x8082_B4DCusize)) {
                let sound = read_u32(0x8042_9C94);
                call2(0x8005_CA50, sound, 1);
                next_step(this);
            }
        }
        5 => leave_demo(this),
        _ => {}
    }
}

/// Runs one step of the demo at `+0x360`, also scrolling the level during step 1.
///
/// # Original (untabled)
/// - Address: `0x80663690` (`d_basesNP`), 784 bytes.
pub unsafe fn demo_step_80663690(this: usize) {
    let step = read_u32(this + 0x360);
    let sound = read_u32(0x8042_9C94);
    match step {
        1 => {
            let ready = gather_players(this);
            let target = read_u32(this + 0x470) as usize;
            let data = platform::rel(0x807C_8B80usize);
            let height = read_f32(target + 0xB0);
            let top = read_f32(data + 0x1C);
            if height < top {
                let bottom = read_f32(data + 0x20);
                if bottom < height {
                    let below = fsubs(f64::from(top), f64::from(height));
                    let base = read_f32(this + 0x47C);
                    let scroll = fsubs(f64::from(base), f64::from(below));
                    write_f32(this + 0x480, scroll);
                    platform::guest_fn!(0x800E_80C0, fn(u32, f32))((this + 0x43C) as u32, scroll);
                    let scroll = read_f32(this + 0x480);
                    write_f32(this + 0x460, scroll);
                }
            }
            if ready {
                next_step(this);
            }
        }
        2 => {
            let mut idle = true;
            let mut index = 0u32;
            while (index as i32) < (read_u32(0x8042_9CA0) as i32) {
                let slot = call1(0x8006_01E0, index);
                let player = call1(0x8005_F900, slot);
                let slot = call1(0x8006_01E0, index);
                if takes_part(this, slot) && pose_player(player) {
                    idle = false;
                }
                index += 1;
            }
            if idle && call1(0x8005_CDD0, sound) != 0 {
                next_step(this);
            }
        }
        3 => show_message(this, platform::rel(0x80C6_F470usize)),
        4 => {
            let id = read_u32(this + 0x3D8);
            let actor = call1(0x8016_2D00, id);
            if player_state_is(actor, 0x3F0, platform::rel(0x8082_B56Cusize)) {
                let speed = read_f32(platform::rel(0x807C_8B80usize) + 0x18);
                platform::guest_fn!(platform::rel(0x8066_3DF0usize), fn(u32, f32))(
                    this as u32,
                    speed,
                );
            }
            if player_state_is(actor, 0x3F0, platform::rel(0x8082_B5ACusize)) {
                let sound = read_u32(0x8042_9C94);
                call2(0x8005_CA50, sound, 1);
                next_step(this);
            }
        }
        5 => leave_demo(this),
        _ => {}
    }
}

/// Moves the angle at `+0x104` and the per-segment angles from `+0xC6E` by the speed at `+0xC48`,
/// or hands over to `0x8068E990` while the link at `+0xC3C` is set.
///
/// # Original (untabled)
/// - Address: `0x8068EC50` (`d_basesNP`), 168 bytes.
pub unsafe fn turn_segments_8068ec50(this: usize) {
    if read_u32(this + 0xC3C) != 0 {
        call1(platform::rel(0x8068_E990usize), this as u32);
        return;
    }
    let mut segment = this + 2;
    let mut index = 1i32;
    if read_u8(this + 0x348) != 0 {
        let speed = read_u16(this + 0xC48);
        let angle = read_u16(this + 0x104);
        write_u16(this + 0x104, angle.wrapping_sub(speed));
        while index < (read_u32(this + 0xC68) as i32) {
            let speed = read_u16(this + 0xC48);
            index += 1;
            let angle = read_u16(segment + 0xC6C);
            write_u16(segment + 0xC6C, angle.wrapping_sub(speed));
            segment += 2;
        }
    } else {
        let angle = read_u16(this + 0x104);
        let speed = read_u16(this + 0xC48);
        write_u16(this + 0x104, angle.wrapping_add(speed));
        while index < (read_u32(this + 0xC68) as i32) {
            let angle = read_u16(segment + 0xC6C);
            index += 1;
            let speed = read_u16(this + 0xC48);
            write_u16(segment + 0xC6C, angle.wrapping_add(speed));
            segment += 2;
        }
    }
}

/// Sets the velocity from the angle for slot `+0x3D4` and the speed for kind `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x806BA460` (`d_basesNP`), 208 bytes.
pub unsafe fn set_velocity_806ba460(this: usize) {
    let data = platform::rel(0x807C_AC68usize);
    let slot = read_u32(this + 0x3D4);
    let angle = read_u16(data + 40 + (slot.wrapping_shl(1)) as usize);
    let unit = read_f32(data + 0x38);
    let cosine = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32)(fmuls(
        f64::from(unit),
        f64::from(f32::from(angle)),
    ));
    let kind = read_u8(this + 0x348);
    let bias = read_f64(data + 0x40);
    let speed = read_u32(data + 48 + usize::from(kind) * 4);
    let speed = fsubs(
        f64::from_bits(0x4330_0000_0000_0000 | u64::from(speed ^ 0x8000_0000)),
        bias,
    );
    let x = fmuls(f64::from(speed), f64::from(cosine));
    let unit = read_f32(data + 0x38);
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(fmuls(
        f64::from(unit),
        f64::from(f32::from(angle)),
    ));
    let y = fmuls(f64::from(speed), f64::from(sine));
    let z = read_f32(data + 0x3C);
    write_f32(this + 0xE8, x);
    write_f32(this + 0xEC, y);
    write_f32(this + 0xF0, z);
}

/// Runs the state at `+0x35C` of the boss sequence.
///
/// # Original (untabled)
/// - Address: `0x80789530` (`d_basesNP`), 608 bytes.
pub unsafe fn run_state_80789530(this: usize) {
    let data = platform::rel(0x807C_FA08usize);
    let state = read_u32(this + 0x35C);
    let course = read_u32(0x8042_A18C);
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let jump = |from: usize, frames: u32, flag: u32, f1: f32, f2: f32, f3: f32, f4: f32| {
        platform::guest_fn!(
            platform::rel(0x8078_8B50usize),
            fn(u32, u32, u32, u32, f32, f32, f32, f32)
        )(this as u32, from as u32, frames, flag, f1, f2, f3, f4);
    };
    match state {
        0 => {
            let rate = read_f32(data + 0x54);
            platform::guest_fn!(platform::rel(0x8078_9B80usize), fn(u32, u32, f32))(
                this as u32,
                2,
                rate,
            );
            write_u32(this + 0x35C, 1);
        }
        1 => {
            if call2(platform::rel(0x8078_9E60usize), this as u32, 2) != 0 {
                write_u32(this + 0x35C, 2);
            }
        }
        2 => {
            let sound = read_u32(0x8042_A27C);
            call4(0x8010_5240, sound, 81, (this + 0xAC) as u32, 1);
            call1(platform::rel(0x8078_5600usize), 1);
            let id = read_u32(this + 0x340);
            call3(0x8010_0200, (stack + 24) as u32, course, id);
            let x = read_f32(stack + 24);
            let y = read_f32(stack + 28);
            let z = read_f32(stack + 32);
            write_f32(stack + 12, x);
            let f2 = read_f32(data + 0x60);
            write_f32(stack + 16, y);
            let f3 = read_f32(data + 0x48);
            write_f32(stack + 20, z);
            let settings = read_u32(this + 0x420) as usize;
            write_f32(stack + 36, x);
            let time = read_f32(settings + 0x10);
            write_f32(stack + 40, y);
            let frames = fctiwz(time);
            let f1 = read_f32(settings + 0x14);
            write_f32(stack + 44, z);
            jump(stack + 12, frames, 0, f1, f2, f3, z);
            write_u32(this + 0x35C, 3);
        }
        3 => {
            if call1(platform::rel(0x8078_8CB0usize), this as u32) != 0 {
                let effects = read_u32(0x8042_A26C);
                call5(
                    0x8010_3390,
                    effects,
                    23,
                    (this + 0xAC) as u32,
                    (this + 0x100) as u32,
                    platform::rel(0x8083_2D10u32),
                );
                write_u32(this + 0x35C, 16);
            }
        }
        11 => {
            if call1(platform::rel(0x8078_9A60usize), this as u32) != 0 {
                write_u8(this + 0x139, 1);
            }
        }
        12 => {
            let sound = read_u32(0x8042_A27C);
            call4(0x8010_5240, sound, 83, (this + 0xAC) as u32, 1);
            let pos_z = read_f32(this + 0xB4);
            let drop = read_f32(data + 0x64);
            let x = read_f32(this + 0xAC);
            let z = fsubs(f64::from(pos_z), f64::from(drop));
            let y = read_f32(this + 0xB0);
            write_u8(this + 0x41C, 0);
            let scale = read_f32(data + 0x68);
            write_f32(stack, x);
            let f2 = read_f32(data + 0x48);
            write_f32(stack + 4, y);
            let f3 = read_f32(data + 0x60);
            write_f32(stack + 8, z);
            let settings = read_u32(this + 0x420) as usize;
            write_f32(stack + 36, x);
            let time = read_f32(settings + 0x10);
            write_f32(stack + 40, y);
            let time = fmuls(f64::from(scale), f64::from(time));
            let f1 = read_f32(settings + 0x14);
            write_f32(stack + 44, z);
            jump(stack, fctiwz(time), 1, f1, f2, f3, z);
            write_u32(this + 0x35C, 13);
        }
        13 => {
            if call1(platform::rel(0x8078_8CB0usize), this as u32) != 0 {
                write_u8(this + 0x124, 0);
                let effects = read_u32(0x8042_A26C);
                call5(0x8010_3390, effects, 24, (this + 0xAC) as u32, 0, 0);
                write_u32(this + 0x35C, 11);
            }
        }
        16 => {
            if call1(platform::rel(0x8078_9A60usize), this as u32) != 0 {
                write_u32(this + 0x35C, 12);
            }
        }
        _ => {}
    }
}

/// The constants the segment update reads once before its loop.
struct SegmentConstants {
    data: usize,
    course: usize,
    depth: f32,
    margin: f32,
    wave_scale: f32,
    k80: f32,
    k88: f32,
    k94: f32,
    k90: f32,
    k98: f32,
    k9c: f32,
    ka0: f32,
    k54: f32,
    ka4: f32,
    k64: f32,
    f19: f32,
    f15: f32,
    f16: f32,
    f17: f32,
    f18: f32,
    f20: f32,
    f21: f32,
    f22: f32,
    f28: f32,
    f23: f32,
    int_bias: f64,
    f25: f32,
    byte_bias: f64,
    f27: f32,
}

/// Writes four bytes in order.
unsafe fn write_color(addr: usize, color: [u8; 4]) {
    write_u8(addr, color[0]);
    write_u8(addr + 1, color[1]);
    write_u8(addr + 2, color[2]);
    write_u8(addr + 3, color[3]);
}

/// Reads the four bytes at `addr` in the order 3, 0, 1, 2.
unsafe fn read_color(addr: usize) -> [u8; 4] {
    let alpha = read_u8(addr + 3);
    let red = read_u8(addr);
    let green = read_u8(addr + 1);
    let blue = read_u8(addr + 2);
    [red, green, blue, alpha]
}

/// Copies three floats, reading all of them before writing.
unsafe fn copy_vec_last_first(from: usize, to: usize) {
    let z = read_f32(from + 8);
    let y = read_f32(from + 4);
    let x = read_f32(from);
    write_f32(to, x);
    write_f32(to + 4, y);
    write_f32(to + 8, z);
}

/// Stores the hit position and switches segment `seg` to `state`, unless it is already hit.
unsafe fn mark_hit(seg: usize, this_i: usize, hit: usize, state: u32) {
    let current = read_u32(seg + 0xB8C);
    if current == 10 || current == 20 {
        return;
    }
    let x = read_f32(hit);
    write_f32(this_i + 0x189C, x);
    let y = read_f32(hit + 4);
    write_f32(this_i + 0x18A0, y);
    let z = read_f32(hit + 8);
    write_f32(this_i + 0x18A4, z);
    write_u32(seg + 0xB8C, state);
}

/// Updates segment `i` of the chain.
unsafe fn update_segment(this: usize, i: usize, k: &SegmentConstants, stack: usize) {
    let seg = this + 4 * i; // words and colours
    let short = this + 2 * i; // angles
    let pair = this + 8 * i; // scales
    let vec = this + 12 * i; // vectors
    let origin = this + 0xF10 + 12 * i;
    let color_at = this + 0xA60 + 4 * i;
    let pos = stack + 80;
    let sin = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let cos = platform::guest_fn!(0x8023_7C40, fn(f32) -> f32);
    let random = platform::guest_fn!(0x800B_2F10, fn(f32) -> f32);

    let amplitude = read_f32(k.data + 0x58);
    let noise = platform::guest_fn!(0x800B_2F60, fn(f32) -> f32)(amplitude);
    let state = read_u32(seg + 0xB8C);
    let mut fade = read_f32(k.data + 0x58);
    let mut run_bounds = state.wrapping_sub(10) <= 1;
    if !run_bounds {
        if state == 0 {
            let spread = read_f32(k.data + 0x6C);
            let size = fadds(f64::from(k.f15), f64::from(random(spread)));
            let spread = read_f32(k.data + 0x74);
            let extra = random(spread);
            let turn = fctiwz(fmuls(f64::from(k.f17), f64::from(noise)));
            let scaled = fmuls(f64::from(k.f16), f64::from(size));
            let width = fmuls(f64::from(k.wave_scale), f64::from(extra));
            write_f32(seg + 0xCB8, scaled);
            write_f32(seg + 0xDE4, width);
            let s = sin(fmuls(f64::from(k.f18), f64::from(f32::from(turn as u16))));
            let half = read_f32(this + 0x174C);
            let turn = fctiwz(fmuls(f64::from(k.f17), f64::from(noise)));
            let left = read_f32(stack + 56);
            let reach = fmuls(f64::from(k.f16), f64::from(half));
            let offset = fmuls(f64::from(reach), f64::from(s));
            let offset = fmuls(f64::from(size), f64::from(offset));
            write_f32(pos, fadds(f64::from(left), f64::from(offset)));
            let c = cos(fmuls(f64::from(k.f18), f64::from(f32::from(turn as u16))));
            let height = read_f32(this + 0x1750);
            let rest = fsubs(f64::from(k.f19), f64::from(size));
            let reach = fmuls(f64::from(k.f16), f64::from(height));
            let low = read_f32(stack + 60);
            let thickness = fmuls(f64::from(k.k80), f64::from(k.depth));
            let x = read_f32(pos);
            let blend = fmuls(f64::from(k.f16), f64::from(rest));
            let rise = fmuls(f64::from(reach), f64::from(c));
            let blend = fadds(f64::from(k.f16), f64::from(blend));
            let rise = fmuls(f64::from(size), f64::from(rise));
            let mut scale = fmuls(f64::from(thickness), f64::from(blend));
            let y = fadds(f64::from(low), f64::from(rise));
            write_f32(pos + 4, y);
            write_f32(vec + 0xF10, x);
            write_f32(vec + 0xF14, y);
            write_f32(vec + 0xF18, size);
            if scale > k.f20 {
                scale = k.f20;
            }
            if scale < k.f21 {
                scale = k.f21;
            }
            write_f32(this + 0x1764, k.f19);
            write_color(seg + 0xA60, [0, 0, 0, 255]);
            let angle = platform::guest_fn!(0x800B_2EE0, fn(u32) -> u32)(0x1_0000);
            write_u16(short + 0x1618, angle as u16);
            let width = read_f32(seg + 0xDE4);
            let spin = fctiwz(fmuls(f64::from(k.k88), f64::from(width)));
            write_u16(short + 0x16AE, spin as u16);
            write_f32(pair + 0x5B0, scale);
            write_f32(pair + 0x5B4, k.f22);
            let next = read_u32(seg + 0xB8C);
            write_u32(seg + 0xB8C, next.wrapping_add(1));
        }
        if state == 0 || state == 1 {
            write_f32(vec + 0x1294, k.f22);
            write_f32(vec + 0x1298, k.f22);
            write_f32(vec + 0x129C, k.f22);
            write_u32(seg + 0x808, 0);
            let next = read_u32(seg + 0xB8C);
            write_u32(seg + 0xB8C, next.wrapping_add(1));
        }
        run_bounds = matches!(state, 0 | 1 | 2 | 20);
    }

    if run_bounds {
        let x = read_f32(origin);
        write_f32(pos, x);
        let y = read_f32(origin + 4);
        write_f32(pos + 4, y);
        let z = read_f32(origin + 8);
        write_f32(pos + 8, z);
        let centre = read_f32(k.course + 0x38);
        fade = read_f32(this + 0x1764);
        let outside = if x < fsubs(f64::from(centre), f64::from(k.margin)) {
            true
        } else {
            let width = read_f32(k.course + 0x40);
            let right = fadds(f64::from(centre), f64::from(width));
            if x > fadds(f64::from(k.margin), f64::from(right)) {
                true
            } else {
                let height = read_f32(k.course + 0x44);
                let top = read_f32(k.course + 0x3C);
                let bottom = fsubs(f64::from(top), f64::from(height));
                y < fsubs(f64::from(bottom), f64::from(k.margin))
                    || y > fadds(f64::from(k.margin), f64::from(top))
            }
        };
        if outside {
            fade = read_f32(k.data + 0x38);
        } else {
            update_visible_segment(this, i, k, stack, &mut fade);
        }
    }

    // Shared tail: the colours for this frame.
    let alpha = fctiwz(fmuls(f64::from(k.f27), f64::from(fade))) as u8;
    write_color(seg + 0x934, [250, 250, 255, alpha]);
    let kept = read_u8(color_at + 3);
    write_color(seg + 0xA60, [0, 100, 255, kept]);
}

/// The part of the segment update run while it is inside the course bounds.
unsafe fn update_visible_segment(
    this: usize,
    i: usize,
    k: &SegmentConstants,
    stack: usize,
    fade: &mut f32,
) {
    let seg = this + 4 * i;
    let short = this + 2 * i;
    let pair = this + 8 * i;
    let vec = this + 12 * i;
    let hit_at = this + 0x189C + 12 * i;
    let base_at = this + 0x1294 + 12 * i;
    let color_at = this + 0xA60 + 4 * i;
    let hit = stack + 68;
    let pos = stack + 80;
    let out = stack + 44;
    let sin = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32);
    let distance = platform::guest_fn!(0x801C_1650, fn(u32, u32) -> f32);
    let sqrt = platform::guest_fn!(0x802B_E470, fn(f32) -> f32);
    let int_400 = f64::from_bits(0x4330_0000_8000_0190);

    let global = read_u32(0x8042_A200);
    let chosen = (global & 3) as usize;
    let limit = read_f32(this + 0x1754 + chosen * 4);
    let outer = fadds(
        f64::from(k.f28),
        f64::from(fmuls(f64::from(limit), f64::from(k.f23))),
    );
    let player = call1(0x8005_F900, chosen as u32);
    if player != 0 && call2(0x8005_6CF0, player, 83) == 0 {
        let player = player as usize;
        let x = read_f32(player + 0xAC);
        write_f32(hit, x);
        let y = read_f32(player + 0xB0);
        let z = read_f32(pos + 8);
        let y = fadds(f64::from(y), f64::from(k.k90));
        write_f32(hit + 8, z);
        write_f32(hit + 4, y);
        let d = sqrt(distance(hit as u32, pos as u32));
        if d < k.f28 {
            if read_u32(seg + 0xB8C) != 10 {
                let range = fsubs(int_400, k.int_bias);
                let timer = fctiwz(fmuls(f64::from(k.k94), f64::from(range)));
                write_u32(seg + 0x808, timer);
            }
            mark_hit(seg, vec, hit, 20);
        } else {
            let d = sqrt(distance(hit as u32, pos as u32));
            if d < outer {
                let d = sqrt(distance(hit as u32, pos as u32));
                let ratio = fdivs(d, k.f23);
                let near = fsubs(f64::from(k.f19), f64::from(ratio));
                let range = fsubs(int_400, k.int_bias);
                let weight = fadds(f64::from(k.f19), f64::from(near));
                let timer = fctiwz(fmuls(f64::from(weight), f64::from(range)));
                write_u32(seg + 0x808, timer as u16 as i16 as i32 as u32);
                mark_hit(seg, vec, hit, 10);
            }
        }
    }

    let angle = read_u16(short + 0x1618);
    let s = sin(fmuls(f64::from(k.f18), f64::from(f32::from(angle))));
    let width = read_f32(seg + 0xDE4);
    let wobble = fctiwz(fmuls(f64::from(k.k9c), f64::from(s)));
    let turn = fctiwz(fmuls(f64::from(k.k98), f64::from(width)));
    write_u16(short + 0x1618, angle.wrapping_add(turn as u16));
    write_u16(short + 0x16AE, wobble as u16);
    let scale = read_f32(pair + 0x5B0);
    let stretch = fmuls(f64::from(k.ka0), f64::from(scale));
    write_f32(pair + 0x5B4, fmuls(f64::from(stretch), f64::from(s)));

    let state = read_u32(seg + 0xB8C);
    if state == 10 || state == 20 {
        let z = read_f32(pos + 8);
        write_f32(vec + 0x18A4, z);
        let d = sqrt(distance(pos as u32, hit_at as u32));
        let mut t = fdivs(d, k.k54);
        if t > k.f19 {
            t = k.f19;
        }
        let left = fsubs(f64::from(k.f19), f64::from(t));
        let state = read_u32(seg + 0xB8C);
        let pull = fadds(
            f64::from(k.k64),
            f64::from(fmuls(f64::from(k.ka4), f64::from(left))),
        );
        if state == 10 {
            call3(
                platform::rel(0x80A3_CE70usize),
                pos as u32,
                hit_at as u32,
                out as u32,
            );
            let dx = read_f32(out);
            let dy = read_f32(out + 4);
            let dx = fmuls(f64::from(k.f25), f64::from(dx));
            let base_z = read_f32(base_at + 8);
            let dy = fmuls(f64::from(k.f25), f64::from(dy));
            let base_x = read_f32(base_at);
            let base_y = read_f32(base_at + 4);
            let dx = fmuls(f64::from(dx), f64::from(pull));
            let dy = fmuls(f64::from(dy), f64::from(pull));
            let vx = fsubs(f64::from(base_x), f64::from(dx));
            let vy = fsubs(f64::from(base_y), f64::from(dy));
            write_f32(vec + 0x1294, vx);
            write_f32(vec + 0x1298, vy);
            write_f32(vec + 0x129C, base_z);
        }
        let [red, green, blue, alpha] = read_color(color_at);
        let alpha = if alpha > 0x11 { alpha - 17 } else { 0 };
        write_color(seg + 0xA60, [red, green, blue, alpha]);
        *fade = fdivs(
            fsubs(
                f64::from_bits(0x4330_0000_0000_0000 | u64::from(alpha)),
                k.byte_bias,
            ),
            k.f27,
        );
        let timer = read_u32(seg + 0x808);
        if timer != 0 {
            write_u32(seg + 0x808, timer.wrapping_sub(1));
        } else {
            write_f32(vec + 0x1294, k.f22);
            write_f32(vec + 0x1298, k.f22);
            write_f32(vec + 0x129C, k.f22);
            write_u32(seg + 0xB8C, 11);
        }
    }

    if read_u32(seg + 0xB8C) == 11 {
        let [red, green, blue, alpha] = read_color(color_at);
        let alpha = if alpha < 0xFD {
            alpha + 2
        } else {
            write_u32(seg + 0xB8C, 1);
            255
        };
        write_color(seg + 0xA60, [red, green, blue, alpha]);
        *fade = fdivs(
            fsubs(
                f64::from_bits(0x4330_0000_0000_0000 | u64::from(alpha)),
                k.byte_bias,
            ),
            k.f27,
        );
    }

    let z = read_f32(pos + 8);
    let y = read_f32(pos + 4);
    let x = read_f32(pos);
    write_f32(vec + 0xF10, x);
    write_f32(vec + 0xF14, y);
    write_f32(vec + 0xF18, z);
}

/// Updates the 75 segments around the actor while it is near the course, and returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A3D0A0` (`d_enemiesNP`), 2728 bytes.
pub unsafe fn update_segments_80a3d0a0(this: usize) -> u32 {
    let data = platform::rel(0x80B2_C428usize);
    let course = read_u32(0x8042_9E00) as usize;
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 146]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8005_F900, 0);

    let zero = read_f32(data + 0x38);
    write_f32(stack + 68, zero);
    let margin = read_f32(data + 0x48);
    write_f32(stack + 72, zero);
    write_f32(stack + 76, zero);
    let pos_x = read_f32(this + 0x1744);
    let width = read_f32(course + 0x40);
    let left = read_f32(course + 0x38);
    let low = fsubs(f64::from(pos_x), f64::from(margin));
    let right = fadds(f64::from(left), f64::from(width));
    if right < low {
        return 1;
    }
    let span_x = read_f32(this + 0x174C);
    let high = fadds(
        f64::from(margin),
        f64::from(fadds(f64::from(pos_x), f64::from(span_x))),
    );
    if high < left {
        return 1;
    }

    let divisor = read_f32(data + 0x54);
    let span_y = read_f32(this + 0x1750);
    let mut depth = fdivs(span_x, divisor);
    let ratio = read_f32(data + 0x50);
    let pos_y = read_f32(this + 0x1748);
    write_f32(stack + 64, zero);
    let depth_y = fdivs(span_y, divisor);
    write_u32(this + 0x54C, 75);
    let half_x = fmuls(f64::from(ratio), f64::from(span_x));
    let half_y = fmuls(f64::from(ratio), f64::from(span_y));
    depth = fadds(f64::from(depth), f64::from(depth_y));
    let centre_x = fadds(f64::from(pos_x), f64::from(half_x));
    let centre_y = fsubs(f64::from(pos_y), f64::from(half_y));
    write_f32(stack + 56, centre_x);
    write_f32(stack + 60, centre_y);

    for index in 0..4usize {
        let radius_at = this + 0x1754 + 4 * index;
        let player = call1(0x8005_F900, index as u32);
        if player == 0 || call2(0x8005_6CF0, player, 83) != 0 {
            continue;
        }
        let grow = platform::guest_fn!(0x8015_F140, fn(u32, f32, f32, f32, f32));
        if call2(0x8005_6CF0, player, 43) != 0 || call2(0x8005_6CF0, player, 12) != 0 {
            let f1 = read_f32(data + 0x58);
            let f2 = read_f32(data + 0x5C);
            let f3 = read_f32(data);
            let f4 = read_f32(data + 0x60);
            grow(radius_at as u32, f1, f2, f3, f4);
        } else if call2(0x8005_6CF0, player, 46) != 0 || call2(0x8005_6CF0, player, 41) != 0 {
            let f1 = read_f32(data + 0x64);
            let f2 = read_f32(data + 0x5C);
            let f3 = read_f32(data);
            let f4 = read_f32(data + 0x60);
            grow(radius_at as u32, f1, f2, f3, f4);
        } else {
            write_f32(radius_at, zero);
        }
    }

    // The original reads these in this order before its loop.
    let wave_scale = read_f32(data + 0x70);
    let k80 = read_f32(data + 0x80);
    let k88 = read_f32(data + 0x88);
    let k94 = read_f32(data + 0x94);
    let k90 = read_f32(data + 0x90);
    let k98 = read_f32(data + 0x98);
    let k9c = read_f32(data + 0x9C);
    let ka0 = read_f32(data + 0xA0);
    let k54 = read_f32(data + 0x54);
    let ka4 = read_f32(data + 0xA4);
    let k64 = read_f32(data + 0x64);
    let f19 = read_f32(data + 0x58);
    let f15 = read_f32(data + 0x68);
    let f16 = read_f32(data + 0x50);
    let f17 = read_f32(data + 0x78);
    let f18 = read_f32(data + 0x7C);
    let f20 = read_f32(data + 0x84);
    let f21 = read_f32(data + 0x4C);
    let f22 = read_f32(data + 0x38);
    let f28 = read_f32(data + 0x8C);
    let f23 = read_f32(data + 0xC);
    let int_bias = read_f64(data + 0xB8);
    let f25 = read_f32(data + 0xA8);
    let byte_bias = read_f64(data + 0x40);
    let f27 = read_f32(data + 0xAC);
    let constants = SegmentConstants {
        data,
        course,
        depth,
        margin,
        wave_scale,
        k80,
        k88,
        k94,
        k90,
        k98,
        k9c,
        ka0,
        k54,
        ka4,
        k64,
        f19,
        f15,
        f16,
        f17,
        f18,
        f20,
        f21,
        f22,
        f28,
        f23,
        int_bias,
        f25,
        byte_bias,
        f27,
    };
    for index in 0..75usize {
        update_segment(this, index, &constants, stack);
    }

    let z = read_f32(data + 0x38);
    write_f32(this + 0xAC, z);
    let y = read_f32(this + 0x1C28);
    let x = read_f32(course + 0x7C);
    write_f32(this + 0xB0, x);
    write_f32(this + 0xB4, y);
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))((this + 0x7C) as u32, z, x, y);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let f1 = read_f32(data + 0x58);
    let f2 = read_f32(data + 0x68);
    let f3 = read_f32(data + 0xB0);
    let f4 = read_f32(data + 0xB4);
    platform::guest_fn!(0x8015_F140, fn(u32, f32, f32, f32, f32))(
        (this + 0x1764) as u32,
        f1,
        f2,
        f3,
        f4,
    );
    1
}

/// Draws the chain segments linked from the model at `+0x544` at the actor's position.
///
/// # Original (untabled)
/// - Address: `0x80A70DA0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn place_segments_80a70da0(this: usize) {
    let mut segment = this + 0x544;
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let z = read_f32(this + 0x46C);
    let y = read_f32(this + 0x468);
    let x = read_f32(this + 0x464);
    write_f32(stack, x);
    write_f32(stack + 4, y);
    write_f32(stack + 8, z);
    let mut index = 0i32;
    while index < (read_u32(this + 0x540).wrapping_add(1) as i32) {
        call2(0x800B_6530, segment as u32, stack as u32);
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Whether `child` is a segment actor (profile `0x93`).
unsafe fn is_segment(child: usize) -> bool {
    read_u16(child + 8) == 0x93
}

/// Finds the segment hit, then sends every segment its jump according to its place.
///
/// # Original (untabled)
/// - Address: `0x80AFB000` (`d_enemiesNP`), 440 bytes.
pub unsafe fn scatter_segments_80afb000(this: usize, source: usize) {
    write_u32(this + 0x540, 0xFFFF_FFFF);
    let mut child = call1(0x8016_25B0, this as u32) as usize;
    while child != 0 {
        if is_segment(child)
            && read_u32(child + 0x5D0) != 0
            && (call2(0x8008_C4C0, (child + 328) as u32, 0x8000) & 0xFFFF) != 0
        {
            let place = read_u32(child + 0x604);
            write_u32(this + 0x540, place);
            break;
        }
        child = call1(0x8016_25D0, child as u32) as usize;
    }
    let place = read_u32(this + 0x540);
    write_u32(this + 0x368, 0);
    write_u8(this + 0x36C, 0);
    if (place as i32) < 0 {
        return;
    }
    let live = call1(platform::rel(0x80AF_A480usize), this as u32);
    let place = read_u32(this + 0x540);
    let below = call2(platform::rel(0x80AF_AD80usize), this as u32, place) as i32;
    let place = read_u32(this + 0x540);
    let above = call2(platform::rel(0x80AF_ADD0usize), this as u32, place) as i32;
    let longest = if below < above { above } else { below };
    let penalty = if longest >= 6 {
        (longest - 5).wrapping_mul(3)
    } else {
        0
    };
    let step = 12i32.wrapping_sub(penalty);
    for slot in 0..9u32 {
        let mut child = call1(0x8016_25B0, this as u32) as usize;
        while child != 0 {
            if is_segment(child) && slot == read_u32(child + 0x604) && read_u32(child + 0x5D0) != 0
            {
                let hit = read_u32(this + 0x540);
                let between = call3(platform::rel(0x80AF_AE30usize), this as u32, slot, hit) as i32;
                let delay = step.wrapping_mul(between).wrapping_add(1);
                call3(
                    platform::rel(0x80AF_D670usize),
                    child as u32,
                    source as u32,
                    delay as u32,
                );
            }
            child = call1(0x8016_25D0, child as u32) as usize;
        }
    }
    write_u32(this + 0x53C, live);
    if (live as i32) >= 1 {
        write_u32(source + 0x1568, live);
    }
    write_u32(this + 0x37C, 1);
    let method = method_at(this + 0x60, 0xD4);
    call2(method, this as u32, platform::rel(0x80B7_7E38u32));
}

/// Finds the segment hit, then knocks it off and makes the segments above and below react.
///
/// # Original (untabled)
/// - Address: `0x80AFB1C0` (`d_enemiesNP`), 528 bytes.
pub unsafe fn knock_out_segment_80afb1c0(this: usize, source: usize) {
    let mut place = -1i32;
    let data = platform::rel(0x80B3_15C0usize);
    let mut child = call1(0x8016_25B0, this as u32) as usize;
    while child != 0 {
        if is_segment(child)
            && read_u32(child + 0x5D0) != 0
            && (call2(0x8008_C4C0, (child + 328) as u32, 0x8000) & 0xFFFF) != 0
        {
            let vtable = read_u32(child + 0x60) as usize;
            place = read_u32(child + 0x604) as i32;
            let method = read_u32(vtable + 0x80) as usize;
            call2(method, child as u32, source as u32);
            call2(0x8014_ED90, source as u32, child as u32);
            break;
        }
        child = call1(0x8016_25D0, child as u32) as usize;
    }
    write_u32(this + 0x368, 0);
    write_u8(this + 0x36C, 0);
    if place < 0 {
        return;
    }
    if place == 0 {
        call3(
            platform::rel(0x80AF_B560usize),
            this as u32,
            source as u32,
            0xFFFF_FFFF,
        );
        return;
    }
    let jump = platform::guest_fn!(platform::rel(0x80AF_D500usize), fn(u32, f32, u32));
    let mut child = call1(0x8016_25B0, this as u32) as usize;
    let bias = read_f64(data + 0x90);
    let per_step = read_f32(data + 0xAC);
    let base = read_f32(data + 0x9C);
    while child != 0 {
        if is_segment(child) && read_u32(child + 0x5D0) != 0 {
            let other = read_u32(child + 0x604) as i32;
            if place > other {
                let mut mask = 1u32;
                let mut live_below = -1i32;
                let mut slot = 0i32;
                for _ in 0..place {
                    if slot > other {
                        break;
                    }
                    if (read_u32(this + 0x528) & mask) != 0 {
                        live_below += 1;
                    }
                    mask = mask.wrapping_shl(1);
                    slot += 1;
                }
                let gap = place.wrapping_sub(other).wrapping_sub(1);
                let gap = fsubs(
                    f64::from_bits(0x4330_0000_0000_0000 | u64::from(gap as u32 ^ 0x8000_0000)),
                    bias,
                );
                let rate = fadds(
                    f64::from(base),
                    f64::from(fmuls(f64::from(per_step), f64::from(gap))),
                );
                jump(child as u32, rate, live_below as u32);
            } else if place < other {
                let rate = read_f32(data + 0x7C);
                jump(child as u32, rate, 0xFFFF_FFFF);
            }
        }
        child = call1(0x8016_25D0, child as u32) as usize;
    }
    let method = method_at(this + 0x60, 0xD4);
    call2(method, this as u32, platform::rel(0x80B7_7DF8u32));
}

/// Rebuilds the three model matrices from the actor's position and angle.
///
/// # Original (untabled)
/// - Address: `0x80C2A890` (`d_en_bossNP`), 420 bytes.
pub unsafe fn place_models_80c2a890(this: usize) {
    let data = platform::rel(0x80C6_2EDCusize);
    let mut model = this + 0x54C;
    let mut matrix = this + 0x6CC;
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let translate = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32));
    for _ in 0..3 {
        let scale = read_f32(data + 0x20);
        platform::guest_fn!(0x8016_A130, fn(u32, f32, f32, f32))(model as u32, scale, scale, scale);
        let z = read_f32(this + 0x774);
        let y = read_f32(this + 0x770);
        let x = read_f32(this + 0x76C);
        write_f32(stack + 44, x);
        write_f32(stack + 48, y);
        write_f32(stack + 52, z);
        let lift = read_f32(this + 0x764);
        write_f32(stack + 48, fadds(f64::from(y), f64::from(lift)));
        let angle_x = read_u16(this + 0x100);
        write_u16(stack + 12, angle_x);
        let angle_y = read_u16(this + 0x102);
        write_u16(stack + 14, angle_y);
        let angle_z = read_u16(this + 0x104);
        write_u16(stack + 16, angle_z);
        call3(0x8006_4AF0, (stack + 44) as u32, (stack + 12) as u32, 1);
        let pivot_z = read_f32(data + 0x2C);
        let pivot_y = read_f32(data + 0x28);
        let pivot_x = read_f32(data + 0x24);
        write_f32(stack + 32, pivot_x);
        let x = read_f32(stack + 44);
        write_f32(stack + 36, pivot_y);
        let y = read_f32(stack + 48);
        write_f32(stack + 40, pivot_z);
        let z = read_f32(stack + 52);
        translate(matrix as u32, x, y, z);
        let x = read_f32(stack + 32);
        let y = read_f32(stack + 36);
        let z = read_f32(stack + 40);
        translate((stack + 104) as u32, x, y, z);
        call3(
            0x801C_0540,
            matrix as u32,
            (stack + 104) as u32,
            matrix as u32,
        );
        let angle = read_u16(stack + 14);
        write_u16(stack + 8, angle);
        call2(0x8016_EDD0, matrix as u32, (stack + 8) as u32);
        let angle = read_u16(stack + 12);
        write_u16(stack + 4, angle);
        call2(0x8016_ECB0, matrix as u32, (stack + 4) as u32);
        let angle = read_u16(stack + 16);
        write_u16(stack, angle);
        call2(0x8016_EEF0, matrix as u32, stack as u32);
        let z = read_f32(stack + 40);
        let y = read_f32(stack + 36);
        let back_z = -z;
        let x = read_f32(stack + 32);
        let back_y = -y;
        let back_x = -x;
        write_f32(stack + 28, back_z);
        write_f32(stack + 20, back_x);
        write_f32(stack + 24, back_y);
        translate((stack + 56) as u32, back_x, back_y, back_z);
        call3(
            0x801C_0540,
            matrix as u32,
            (stack + 56) as u32,
            matrix as u32,
        );
        call2(0x8016_A170, model as u32, matrix as u32);
        call2(0x8016_A1A0, model as u32, 0);
        matrix += 48;
        model += 64;
    }
}
