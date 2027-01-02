//! `d_en_bossNP` functions with loops, shared tails and other odd shapes, written by hand (batch 09).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16,
    write_u32, write_u8,
};

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Virtual call on an object whose vtable pointer is at its start.
unsafe fn vcall(object: usize, slot: usize) -> u32 {
    let method = method_at(object, slot);
    call1(method, object as u32)
}

/// Virtual call on an actor (vtable pointer at `+0x60`).
unsafe fn actor_call(this: usize, slot: usize) -> u32 {
    let method = method_at(this + 0x60, slot);
    call1(method, this as u32)
}

/// Sets the actor's state through its `+0xD4` virtual.
unsafe fn set_actor_state(this: usize, state: u32) -> u32 {
    let method = method_at(this + 0x60, 0xD4);
    call2(method, this as u32, state)
}

/// Calls slot `slot` of the sound object at `+0x544` with `id`.
unsafe fn play_sound(this: usize, slot: usize, id: u32) -> u32 {
    let object = this + 0x544;
    let method = method_at(object, slot);
    call3(method, object as u32, id, 0)
}

/// Whether the current state of the manager at `+0x394` (read through `get_slot`) matches `state`.
unsafe fn state_is(this: usize, get_slot: usize, state: u32) -> bool {
    let current = vcall(this + 0x394, get_slot);
    let compare = method_at(current as usize, 0x14);
    call2(compare, current, state) != 0
}

/// Single-precision subtract.
fn sub(a: f32, b: f32) -> f32 {
    fsubs(f64::from(a), f64::from(b))
}

/// Single-precision add.
fn add(a: f32, b: f32) -> f32 {
    fadds(f64::from(a), f64::from(b))
}

/// Single-precision multiply.
fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

/// Single-precision divide.
fn div(a: f32, b: f32) -> f32 {
    (f64::from(a) / f64::from(b)) as f32
}

/// Speeds up the spin, to at most 6144, turns by it and runs two virtuals.
unsafe fn spin_up(this: usize) {
    let spin = read_u16(this + 0xAC0).wrapping_add(512);
    write_u16(this + 0xAC0, spin);
    if i32::from(spin as i16) > 6144 {
        write_u16(this + 0xAC0, 6144);
    }
    let angle = read_u16(this + 0x102);
    let step = read_u16(this + 0xAC0);
    write_u16(this + 0x102, angle.wrapping_add(step));
    actor_call(this, 0x570);
    actor_call(this, 0x544);
}

/// The counter at `+0xAA0` loses one; while positive, `speed_at` is set from `table`.
/// Returns whether the counter is still positive.
unsafe fn next_bounce(this: usize, table: usize, speed_at: usize) -> bool {
    let count = (read_u32(this + 0xAA0) as i32).wrapping_sub(1);
    write_u32(this + 0xAA0, count as u32);
    if count > 0 {
        let speed = read_f32(table.wrapping_add((count as u32 as usize) << 2));
        write_f32(speed_at, speed);
        return true;
    }
    false
}

/// Shared body of the two shell-bounce states.
unsafe fn bounce_shell(this: usize, state: u32, limit_at: usize) {
    vcall(this + 0x604, 0x1C);
    vcall(this + 0x6D8, 0x1C);
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 && read_u32(this + 0x794) != 2 {
        call1(0x800A_A480, this as u32);
        write_u32(this + 0x794, 2);
    }
    let in_state = state_is(this, 0x2C, state) || state_is(this, 0x2C, 0x8035_8484);
    let mut advance = true;
    if in_state {
        let speed = read_f32(this + 0xEC);
        let limit = read_f32(limit_at);
        advance = speed >= limit || read_u32(this + 0x794) == 2;
    }
    if advance {
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
    }
    if read_u32(this + 0x794) == 2 {
        spin_up(this);
    } else if state_is(this, 0x2C, state) {
        actor_call(this, 0x53C);
    }
}

/// Bouncing shell state: spins, lands and bounces until the bounce count runs out.
///
/// # Original (untabled)
/// - Address: `0x80C0F0D0` (`d_en_bossNP`), 664 bytes.
pub unsafe fn state_shell_bounce_80c0f0d0(this: usize) {
    let constant = platform::rel(0x80C5_7690usize);
    bounce_shell(this, platform::rel(0x80C6_D82Cu32), constant);
    write_u16(this + 0x104, 0);
    if call2(0x8006_EF40, (this + 0x1EC) as u32, 0) != 0 {
        let speed = read_f32(this + 0xEC);
        let limit = read_f32(constant);
        if speed > limit {
            write_f32(this + 0xEC, limit);
        }
    }
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        actor_call(this, 0x564);
        actor_call(this, 0x534);
        if !next_bounce(this, platform::rel(0x80C5_76C0usize), this + 0xEC) {
            let speed = read_f32(constant);
            write_f32(this + 0xEC, speed);
            set_actor_state(this, platform::rel(0x80C6_D770u32));
        }
    }
}

/// Three-step state at `+0x360`: waits to land, jumps, then finishes.
///
/// # Original (untabled)
/// - Address: `0x80C0F980` (`d_en_bossNP`), 360 bytes.
pub unsafe fn state_jump_out_80c0f980(this: usize) {
    let data = platform::rel(0x80C5_7580usize);
    vcall(this + 0x604, 0x1C);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    actor_call(this, 0x54C);
    match read_u32(this + 0x360) {
        1 => {
            if call2(0x8006_EF40, (this + 0x1EC) as u32, 0) != 0 {
                let speed = read_f32(data + 0x110);
                write_f32(this + 0xEC, speed);
            }
            let speed = read_f32(this + 0xEC);
            let limit = read_f32(data + 0x110);
            if speed <= limit {
                let manager = read_u32(0x8042_9D40) as usize;
                let object = read_u32(manager + 0x18) as usize;
                if object != 0 {
                    write_u32(object + 0x3D4, 1);
                    write_u32(object + 0x45C, 1);
                    let step = read_u32(this + 0x360);
                    write_u32(this + 0x360, step.wrapping_add(1));
                }
            }
        }
        2 => {
            if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                let vtable = read_u32(this + 0x60) as usize;
                let value = read_f32(data + 0x10C);
                let method = read_u32(vtable + 0x550) as usize;
                platform::guest_fn!(method, fn(u32, f32))(this as u32, value);
                play_sound(this, 0x24, 1399);
                let step = read_u32(this + 0x360);
                let speed = read_f32(data + 0x160);
                let gravity = read_f32(data + 0x164);
                write_f32(this + 0xEC, speed);
                write_f32(this + 0x114, gravity);
                write_u32(this + 0x360, step.wrapping_add(1));
            }
        }
        3 => {
            write_u32(this + 0x274, 0);
            call2(0x8006_4F50, this as u32, 0);
        }
        _ => {}
    }
}

/// Builds the base boss, places its parts, spawns five actors and moves to the nearest one.
///
/// # Original (untabled)
/// - Address: `0x80C11E70` (`d_en_bossNP`), 512 bytes.
pub unsafe fn create_80c11e70(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80C5_7770usize);
    let zero = read_f32(data);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(this + 0x10E8, x);
    write_f32(this + 0x10EC, y);
    write_f32(this + 0x10F0, zero);
    call1(platform::rel(0x80C4_6970usize), this as u32);
    write_u32(this + 0x754, platform::rel(0x80C5_D270u32));
    let table = platform::rel(0x80C5_D318usize);
    let base_z = read_f32(this + 0x10F0);
    let offset_z = read_f32(table + 0x74);
    let base_y = read_f32(this + 0x10EC);
    let new_z = add(base_z, offset_z);
    let offset_y = read_f32(table + 0x70);
    let offset_x = read_f32(table + 0x6C);
    let new_y = add(base_y, offset_y);
    let base_x = read_f32(this + 0x10E8);
    let new_x = add(base_x, offset_x);
    write_f32(this + 0xB4, new_z);
    let scale_x = read_f32(data + 4);
    write_f32(this + 0xB0, new_y);
    let scale_y = read_f32(data + 8);
    write_f32(this + 0xAC, new_x);
    let size_a = read_f32(0x8042_BB08);
    let value = read_f32(table + 0x58);
    write_f32(this + 0xD0, value);
    let size_b = read_f32(0x8042_BB0C);
    let value = read_f32(table + 0x5C);
    write_f32(this + 0xD4, value);
    let value = read_f32(table + 0x60);
    write_f32(this + 0xD8, value);
    write_f32(this + 0x840, scale_x);
    write_f32(this + 0x844, scale_y);
    let box_3 = read_f32(table + 0x84);
    let box_2 = read_f32(table + 0x80);
    let box_1 = read_f32(table + 0x7C);
    let box_0 = read_f32(table + 0x78);
    write_f32(this + 0x320, box_0);
    write_f32(this + 0x324, box_1);
    write_f32(this + 0x318, box_2);
    write_f32(this + 0x31C, box_3);
    write_f32(this + 0x328, size_a);
    write_f32(this + 0x32C, size_b);
    write_f32(stack + 0x24, new_x);
    write_f32(stack + 0x28, new_y);
    write_f32(stack + 0x2C, new_z);
    let shared = platform::rel(0x8082_FF10usize);
    write_f32(shared, base_x);
    write_f32(shared + 4, base_y);
    write_f32(shared + 8, base_z);

    for index in 0..5u32 {
        let spawned = call5(0x8006_4610, 271, index & 0xF, 0, 0, 0);
        write_u32(this + 0x10F4 + index as usize * 4, spawned);
    }

    write_u32(this + 0x1108, 0);
    let first = read_u32(this + 0x10F4);
    call2(0x8006_CED0, (stack + 0x18) as u32, first);
    let other = read_f32(stack + 0x18);
    let own = read_f32(this + 0xAC);
    let mut best = sub(other, own).abs();
    for index in 1..5u32 {
        let actor = read_u32(this + 0x10F4 + index as usize * 4);
        call2(0x8006_CED0, (stack + 0xC) as u32, actor);
        let other = read_f32(stack + 0xC);
        let own = read_f32(this + 0xAC);
        let distance = sub(other, own).abs();
        if distance < best {
            write_u32(this + 0x1108, index);
            best = distance;
        }
    }
    let nearest = read_u32(this + 0x1108) as usize;
    let actor = read_u32(this + (nearest << 2) + 0x10F4);
    call2(0x8006_CED0, stack as u32, actor);
    let target = read_f32(stack);
    write_f32(this + 0xAC, target);
    write_u8(this + 0x1110, 0);
    1
}

/// Writes alternating bounds into the block at `+0x754`, if there is one.
///
/// # Original (untabled)
/// - Address: `0x80C12360` (`d_en_bossNP`), 104 bytes.
pub unsafe fn set_bounds_80c12360(this: usize) -> u32 {
    let block = read_u32(this + 0x754) as usize;
    if block == 0 {
        return this as u32;
    }
    let value = read_f32(platform::rel(0x80C5_7770usize));
    let other_at = platform::rel(0x80C5_D318usize);
    write_f32(block + 0x14, value);
    for pair in 0..3usize {
        let block = read_u32(this + 0x754) as usize;
        let other = read_f32(other_at);
        write_f32(block + 0x18 + pair * 8, other);
        let block = read_u32(this + 0x754) as usize;
        write_f32(block + 0x1C + pair * 8, value);
    }
    let block = read_u32(this + 0x754) as usize;
    let other = read_f32(other_at);
    write_f32(block + 0x30, other);
    block as u32
}

/// Gives each of the five linked actors a value no smaller than the common limit.
///
/// # Original (untabled)
/// - Address: `0x80C124A0` (`d_en_bossNP`), 160 bytes.
pub unsafe fn limit_linked_80c124a0(this: usize) {
    call1(0x800A_E510, this as u32);
    let found = call2(0x8016_2D50, 30, 0);
    let limit = if found != 0 {
        platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32)(found)
    } else {
        read_f32(platform::rel(0x80C5_7770usize))
    };
    for index in 0..5usize {
        let at = this + 0x10F4 + index * 4;
        let actor = read_u32(at);
        let current = platform::guest_fn!(platform::rel(0x8071_9420usize), fn(u32) -> f32)(actor);
        let value = if limit < current { current } else { limit };
        let actor = read_u32(at);
        platform::guest_fn!(platform::rel(0x8071_9410usize), fn(u32, f32))(actor, value);
    }
}

/// Changes the state of all five linked actors and marks itself.
///
/// # Original (untabled)
/// - Address: `0x80C12550` (`d_en_bossNP`), 144 bytes.
pub unsafe fn start_linked_80c12550(this: usize) -> u32 {
    for index in 0..5usize {
        let actor = read_u32(this + 0x10F4 + index * 4) as usize;
        set_actor_state(actor, platform::rel(0x8082_FF68u32));
    }
    let flags = read_u32(this + 0x120);
    write_u32(this + 0x380, 3);
    write_u32(this + 0x120, flags | 0x8);
    write_u8(this + 0x1110, 1);
    flags | 0x8
}

/// Waits to drop below the chosen actor (or for the animation), then picks a new delay and state.
///
/// # Original (untabled)
/// - Address: `0x80C12A50` (`d_en_bossNP`), 236 bytes.
pub unsafe fn state_fall_to_target_80c12a50(this: usize) {
    vcall(this + 0x604, 0x1C);
    call1(0x8009_55F0, this as u32);
    let frame = platform::guest_fn!(0x8016_8080, fn(u32) -> f32)((this + 0x644) as u32);
    if crate::rel_fill::fctiwz(frame) as i32 == 36 {
        play_sound(this, 0x24, 1324);
    }
    let index = read_u32(this + 0x1108) as usize;
    let y = read_f32(this + 0xB0);
    let actor = read_u32(this.wrapping_add(index << 2) + 0x10F4) as usize;
    let other = read_f32(actor + 0xB0);
    if y > other || call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        let data = platform::rel(0x80C5_D318usize);
        let low = read_u32(data + 0x20);
        let range = read_u32(data + 0x24);
        let random = call1(0x800B_2ED0, range);
        write_u32(this + 0x110C, low.wrapping_add(random));
        set_actor_state(this, platform::rel(0x80C6_DAECu32));
    }
}

/// Appears above one of the players (or a random linked actor) and takes its position.
///
/// # Original (untabled)
/// - Address: `0x80C12C00` (`d_en_bossNP`), 716 bytes.
pub unsafe fn appear_at_player_80c12c00(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80C5_7770usize);
    let anim = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_D2C0u32));
    write_u32(stack, anim);
    let rate = read_f32(data);
    let blend = read_f32(data + 0xC);
    platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32))(
        (this + 0x604) as u32,
        (this + 0x644) as u32,
        stack as u32,
        1,
        rate,
        blend,
    );
    let flags = read_u32(this + 0x794);
    write_u32(this + 0x794, flags | 0x1);

    let mut count = 0u32;
    for player in 0..4u32 {
        if u32::from(read_u8(0x8042_9CA8)) & (1u32 << player) != 0 {
            let found = call1(0x8005_FB90, player);
            write_u32(stack + 0x38 + count as usize * 4, found);
            count += 1;
        }
    }

    let data2 = platform::rel(0x80C5_D318usize);
    let timer = read_u32(this + 0x110C) as i32;
    let by_player = read_u8(data2 + 0x9D) != 0;
    if timer <= 0 && count > 0 && by_player {
        let pick = call1(0x800B_2ED0, count);
        let player = read_u32(stack.wrapping_add((pick as usize) << 2) + 0x38) as usize;
        let player_x = read_f32(player + 0xAC);
        write_u32(this + 0x1108, 0);
        let first = read_u32(this + 0x10F4);
        call2(0x8006_CED0, (stack + 0x1C) as u32, first);
        let other = read_f32(stack + 0x1C);
        let mut best = sub(other, player_x).abs();
        for index in 1..5u32 {
            let actor = read_u32(this + 0x10F4 + index as usize * 4);
            call2(0x8006_CED0, (stack + 0x10) as u32, actor);
            let other = read_f32(stack + 0x10);
            let distance = sub(other, player_x).abs();
            if distance < best {
                write_u32(this + 0x1108, index);
                best = distance;
            }
        }
    } else {
        let previous = read_u32(this + 0x1108);
        while read_u32(this + 0x1108) == previous {
            let pick = call1(0x800B_2ED0, 5);
            write_u32(this + 0x1108, pick);
        }
    }

    let index = read_u32(this + 0x1108) as usize;
    let height = read_f32(data2 + 0x98);
    let actor = read_u32(this.wrapping_add(index << 2) + 0x10F4);
    call2(0x8006_CED0, (stack + 4) as u32, actor);

    let index = read_u32(this + 0x1108) as usize;
    let factor = read_f32(data + 0x10);
    let size = read_f32(this + 0xD4);
    let new_x = read_f32(stack + 4);
    let actor = read_u32(this.wrapping_add(index << 2) + 0x10F4) as usize;
    let drop = mul(factor, size);
    let z = read_f32(actor + 0xB4);
    let y = read_f32(actor + 0xB0);
    let new_z = add(height, z);
    let new_y = sub(y, drop);
    write_f32(this + 0xAC, new_x);
    write_f32(this + 0xB0, new_y);
    write_f32(this + 0xB4, new_z);
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, side as u8);
    let angle = actor_call(this, 0x520);
    let facing = read_u8(this + 0x348) as usize;
    let sign = read_u8(0x8042_C1A0 + facing);
    write_u16(this + 0x104, 0x8000);
    let turned = (sign as i8 as i32 as u32).wrapping_mul(angle);
    write_u16(this + 0x102, turned as u16);
    call1(0x8008_C330, (this + 0x148) as u32);
    let index = read_u32(this + 0x1108) as usize;
    write_u8(this + 0x1110, 1);
    let actor = read_u32(this.wrapping_add(index << 2) + 0x10F4) as usize;
    let z = read_f32(actor + 0xB4);
    let y = read_f32(actor + 0xB0);
    let x = read_f32(actor + 0xAC);
    write_f32(stack + 0x28, x);
    write_f32(stack + 0x2C, y);
    write_f32(stack + 0x30, z);
    call5(0x8016_C890, platform::rel(0x80C5_D2B0u32), 0, (stack + 0x28) as u32, 0, 0);
    play_sound(this, 0x24, 1118);
}

/// Bouncing shell state for the second boss: bounces only once below its height limit.
///
/// # Original (untabled)
/// - Address: `0x80C138D0` (`d_en_bossNP`), 640 bytes.
pub unsafe fn state_shell_bounce_80c138d0(this: usize) {
    let constant = platform::rel(0x80C5_7770usize);
    bounce_shell(this, platform::rel(0x80C6_DDECu32), constant);
    write_u16(this + 0x104, 0);
    let base = read_f32(this + 0x10EC);
    let offset = read_f32(platform::rel(0x80C5_D318usize) + 0x94);
    let y = read_f32(this + 0xB0);
    if y <= add(base, offset) {
        actor_call(this, 0x564);
        actor_call(this, 0x534);
        if !next_bounce(this, platform::rel(0x80C5_7790usize), this + 0xEC) {
            let speed = read_f32(constant);
            write_f32(this + 0xEC, speed);
            set_actor_state(this, platform::rel(0x80C6_DCECu32));
        }
    }
}

/// Moves and, when it lands among the linked actors' range, picks the one it hit.
///
/// # Original (untabled)
/// - Address: `0x80C13C70` (`d_en_bossNP`), 660 bytes.
pub unsafe fn state_shell_among_linked_80c13c70(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let spin = read_u16(this + 0xAC0);
    let angle = read_u16(this + 0x102);
    write_u16(this + 0x102, spin.wrapping_add(angle));
    actor_call(this, 0x544);
    actor_call(this, 0x548);
    actor_call(this, 0x570);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let speed = read_f32(platform::rel(0x80C5_7770usize));
        write_f32(this + 0xEC, speed);
    }
    let data = platform::rel(0x80C5_D318usize);
    if call2(0x8007_2CB0, (this + 0x1EC) as u32, 0) != 0 {
        call1(0x800A_AF80, this as u32);
        let facing = read_u8(this + 0x348);
        let speed = read_f32(this + 0xE8);
        let turned = u8::from(facing == 0);
        let sign = read_u8(0x8042_C1A0 + turned as usize) as i8 as i32 as f32;
        write_u8(this + 0x348, turned);
        write_f32(this + 0xE8, -speed);
        let factor = read_f32(data + 0x40);
        write_f32(this + 0xF4, mul(sign, factor));
        play_sound(this, 0x24, 1298);
    }
    if read_u16(this + 0x500) != 0 {
        return;
    }
    let by_flag = read_u8(data + 0x9C) != 0;
    let mut reach = read_f32(data + 0x50);
    if by_flag {
        reach = read_f32(platform::rel(0x80C5_7770usize));
    }
    let facing = read_u8(this + 0x348) as usize;
    let sign = read_u8(0x8042_C1A0 + facing) as i8 as i32 as f32;
    let speed = read_f32(this + 0xE8);
    let x = read_f32(this + 0xAC);
    let half = speed.abs();
    let centre = add(x, mul(reach, sign));
    let low = sub(centre, half);
    let high = add(centre, half);
    for index in 0..5u32 {
        let actor = read_u32(this + 0x10F4 + index as usize * 4) as usize;
        let other = read_f32(actor + 0xAC);
        if other >= low && other <= high {
            write_u32(this + 0x1108, index);
            if by_flag {
                let angle = actor_call(this, 0x520);
                let facing = read_u8(this + 0x348) as usize;
                let sign = read_u8(0x8042_C1A0 + facing) as i8 as i32 as u32;
                write_u16(this + 0x102, sign.wrapping_mul(angle) as u16);
                set_actor_state(this, platform::rel(0x80C6_DD6Cu32));
            } else {
                set_actor_state(this, platform::rel(0x80C6_DD2Cu32));
            }
        }
    }
}

/// Probes the floor under its platform, reacts to landing and runs the attack timers.
///
/// # Original (untabled)
/// - Address: `0x80C15FB0` (`d_en_bossNP`), 876 bytes.
pub unsafe fn update_floor_80c15fb0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let initial = read_f32(platform::rel(0x80C5_7838usize));
    let names = platform::rel(0x80C5_E218usize);
    let data = platform::rel(0x80C5_E2A8usize);
    write_f32(stack, initial);
    let floor = if read_u32(this + 0x794) == 1 {
        call4(
            0x800E_78E0,
            (stack + 0x10) as u32,
            (this + 0x604) as u32,
            (names + 20) as u32,
            0x8037_7DC8,
        );
        read_f32(stack + 0x14)
    } else {
        call4(0x800E_78E0, (stack + 4) as u32, (this + 0x6D8) as u32, (names + 32) as u32, 0x8037_7DC8);
        let y = read_f32(stack + 8);
        let offset = read_f32(data + 0x90);
        add(y, offset)
    };
    let x = read_f32(this + 0xAC);
    let layer = u32::from(read_u8(this + 0x38F));
    let ground = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let mut state = ground(layer, stack as u32, x, floor);
    let factor = if state == 1 {
        read_f32(data + 0x78)
    } else {
        read_f32(platform::rel(0x80C5_7844usize))
    };
    let handler = read_u32(this + 0x5F8) as usize;
    let other_scale = read_f32(data + 0x48);
    let mut busy = vcall(handler, 0xC) != 0;
    if !busy {
        let handler = read_u32(this + 0x5F8) as usize;
        busy = vcall(handler, 0x10) != 0;
    }
    let scale = if busy {
        read_f32(platform::rel(0x80C5_7844usize))
    } else {
        other_scale
    };
    let rate = mul(factor, scale);
    write_f32(this + 0xACC, rate);
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f32));
    set_rate((this + 0x644) as u32, rate);
    let rate = read_f32(this + 0xACC);
    set_rate((this + 0x718) as u32, rate);
    vcall(this + 0x394, 0x10);

    let display = read_u32(0x8042_9E00) as usize;
    let top = read_f32(display + 0x3C);
    let height = read_f32(display + 0x44);
    if floor > sub(top, height) {
        let landed = read_u8(this + 0xFB4);
        if landed == 0 && state == 1 {
            write_u8(this + 0xFB4, 1);
            let value = read_f32(stack);
            platform::guest_fn!(platform::rel(0x80C1_5E50usize), fn(u32, f32))(this as u32, value);
        } else if landed != 0 && state == 0 {
            write_u8(this + 0xFB4, 0);
            let x = read_f32(this + 0xAC);
            let display = read_u32(0x8042_9E00) as usize;
            let layer = u32::from(read_u8(this + 0x38F));
            let top = read_f32(display + 0x3C);
            let height = read_f32(display + 0x44);
            state = ground(layer, stack as u32, x, sub(top, height));
            if state == 1 {
                let value = read_f32(stack);
                platform::guest_fn!(platform::rel(0x80C1_5E50usize), fn(u32, f32))(this as u32, value);
            }
        }
    }

    if read_u32(this + 0x794) & 0x2 == 0 {
        let step = read_u32(this + 0xFBC);
        let entry = data.wrapping_add((step as usize) << 2);
        let period = read_u32(entry + 0xA0) as i32;
        let timer = read_u32(this + 0xFC0) as i32;
        let limit = crate::rel_fill::fctiwz(div(period as f32, other_scale)) as i32;
        if timer >= limit {
            write_u32(this + 0xFC0, -1i32 as u32);
            let next = call3(
                platform::rel(0x80C1_6320usize),
                step.wrapping_add(1),
                (names + 12) as u32,
                (names + 16) as u32,
            );
            write_u32(this + 0xFBC, next);
        }
        let step = read_u32(this + 0xFBC);
        let landed = read_u8(this + 0xFB4);
        let count = read_u32(data.wrapping_add((step as usize) << 2) + 0xAC) as i32;
        if landed != 0 && state == 1 && read_u32(this + 0xFC4) as i32 >= count {
            let z = read_f32(data + 0x9C);
            let y = read_f32(data + 0x98);
            let x = read_f32(data + 0x94);
            write_f32(stack + 0x28, x);
            write_f32(stack + 0x2C, y);
            write_f32(stack + 0x30, z);
            call4(
                0x800E_78E0,
                (stack + 0x1C) as u32,
                (this + 0x604) as u32,
                (names + 56) as u32,
                (stack + 0x28) as u32,
            );
            let manager = read_u32(0x8042_9DD0);
            let pos_x = read_f32(stack + 0x1C);
            let pos_y = read_f32(stack + 0x20);
            platform::guest_fn!(0x8007_8470, fn(u32, u32, u32, f32, f32))(manager, 2, 1, pos_x, pos_y);
            write_u32(this + 0xFC4, -1i32 as u32);
        }
    }

    let timer = read_u32(this + 0xFC0);
    let wait = read_u32(this + 0xFC4);
    let landed = read_u8(this + 0xFB4);
    write_u16(this + 0x5F0, u16::from(landed));
    write_u32(this + 0xFC0, timer.wrapping_add(1));
    write_u32(this + 0xFC4, wait.wrapping_add(1));
    1
}

/// Gives the linked actor a value no smaller than the common limit, noting when it first matches.
///
/// # Original (untabled)
/// - Address: `0x80C168B0` (`d_en_bossNP`), 200 bytes.
pub unsafe fn limit_linked_80c168b0(this: usize) {
    call1(0x800A_E510, this as u32);
    let found = call2(0x8016_2D50, 30, 0);
    let limit = if found != 0 {
        platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32)(found)
    } else {
        read_f32(platform::rel(0x80C5_7838usize))
    };
    let get = platform::guest_fn!(platform::rel(0x8071_D440usize), fn(u32) -> f32);
    let zero_at = platform::rel(0x80C5_7838usize);
    if limit > read_f32(zero_at) {
        let actor = read_u32(this + 0xFA0);
        let current = get(actor);
        if read_f32(zero_at) == current {
            let seen = platform::rel(0x8082_FFECusize);
            if read_u32(seen) == 0 {
                write_u32(seen, 1);
            }
        }
    }
    let actor = read_u32(this + 0xFA0);
    let current = get(actor);
    let value = if limit < current { current } else { limit };
    let actor = read_u32(this + 0xFA0);
    platform::guest_fn!(platform::rel(0x8071_D430usize), fn(u32, f32))(actor, value);
}

/// Rescales the three speeds kept at `+0xFA4` by `scale` and applies them.
unsafe fn apply_scaled_speed(this: usize, scale: f32, out: usize) {
    let gravity = read_f32(this + 0x114);
    let base_z = read_f32(this + 0xFAC);
    let step = mul(gravity, scale);
    let base_y = read_f32(this + 0xFA8);
    let z = mul(base_z, scale);
    let base_x = read_f32(this + 0xFA4);
    let new_base_y = add(base_y, step);
    write_f32(out + 8, z);
    let x = mul(base_x, scale);
    write_f32(this + 0xFA8, new_base_y);
    let y = mul(new_base_y, scale);
    write_f32(out, x);
    write_f32(out + 4, y);
    write_f32(this + 0xE8, x);
    write_f32(this + 0xEC, y);
    write_f32(this + 0xF0, z);
    call1(0x8009_55F0, this as u32);
}

/// Bouncing shell state with speeds scaled by whether it stands on the floor.
///
/// # Original (untabled)
/// - Address: `0x80C16EE0` (`d_en_bossNP`), 804 bytes.
pub unsafe fn state_shell_bounce_80c16ee0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let constant = platform::rel(0x80C5_7838usize);
    vcall(this + 0x604, 0x1C);
    vcall(this + 0x6D8, 0x1C);
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 && read_u32(this + 0x794) != 2 {
        call1(0x800A_A480, this as u32);
        write_u32(this + 0x794, 2);
    }
    let landed = read_u8(this + 0xFB4);
    let mut scale = read_f32(platform::rel(0x80C5_E2A8usize) + 0x78);
    if landed == 0 {
        scale = read_f32(constant + 0xC);
    }
    if state_is(this, 0x2C, 0x8035_8404) || state_is(this, 0x2C, 0x8035_8484) {
        let speed = read_f32(this + 0xEC);
        let limit = read_f32(constant);
        if speed >= limit || read_u32(this + 0x794) == 2 {
            apply_scaled_speed(this, scale, stack + 0xC);
        }
    } else {
        apply_scaled_speed(this, scale, stack);
    }
    if read_u32(this + 0x794) == 2 {
        spin_up(this);
    } else if state_is(this, 0x2C, 0x8035_8404) {
        actor_call(this, 0x53C);
    }
    write_u16(this + 0x104, 0);
    let surface = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    let y = read_f32(this + 0xB0);
    if y <= surface && call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        actor_call(this, 0x564);
        actor_call(this, 0x534);
        if !next_bounce(this, constant + 32, this + 0xFA8) {
            let speed = read_f32(constant);
            write_f32(this + 0xFA8, speed);
            set_actor_state(this, platform::rel(0x80C6_DF74u32));
        }
    }
}

/// Falls into the water, sinks, waits for the demo and then leaves.
///
/// # Original (untabled)
/// - Address: `0x80C175F0` (`d_en_bossNP`), 548 bytes.
pub unsafe fn state_sink_80c175f0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    vcall(this + 0x604, 0x1C);
    vcall(this + 0x6AC, 0x14);
    let landed = read_u8(this + 0xFB4);
    let mut scale = read_f32(platform::rel(0x80C5_E2A8usize) + 0x78);
    if landed == 0 {
        scale = read_f32(platform::rel(0x80C5_7844usize));
    }
    let done = call2(0x8006_4F50, this as u32, 2) != 0;
    if !done {
        let gravity = read_f32(this + 0x114);
        let base_y = read_f32(this + 0xFA8);
        let step = mul(scale, gravity);
        let lowest = read_f32(this + 0xF8);
        let fallen = add(base_y, step);
        write_f32(this + 0xFA8, fallen);
        let new_base_y = if fallen < lowest { lowest } else { fallen };
        let base_z = read_f32(this + 0xFAC);
        let base_x = read_f32(this + 0xFA4);
        let z = mul(base_z, scale);
        write_f32(this + 0xFA8, new_base_y);
        let y = mul(new_base_y, scale);
        write_f32(stack + 8, z);
        let x = mul(base_x, scale);
        write_f32(stack + 4, y);
        write_f32(stack, x);
        write_f32(this + 0xE8, x);
        write_f32(this + 0xEC, y);
        write_f32(this + 0xF0, z);
        call1(0x8009_55F0, this as u32);
        actor_call(this, 0x54C);
    }
    match read_u32(this + 0x360) {
        1 => {
            let surface = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
            let y = read_f32(this + 0xB0);
            if y < surface {
                let speed = read_f32(this + 0xEC);
                let limit = read_f32(platform::rel(0x80C5_7838usize));
                if speed < limit && call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
                    let base_y = read_f32(this + 0xFA8);
                    let data = platform::rel(0x80C5_E2A8usize);
                    let flipped = -base_y;
                    let factor = read_f32(data + 0x84);
                    let value = read_f32(platform::rel(0x80C5_7844usize));
                    let bounced = mul(flipped, factor);
                    write_f32(this + 0xFA8, bounced);
                    let new_gravity = read_f32(data + 0x88);
                    write_f32(this + 0x114, new_gravity);
                    write_u32(this + 0x274, 0);
                    let method = method_at(this + 0x60, 0x550);
                    platform::guest_fn!(method, fn(u32, f32))(this as u32, value);
                    play_sound(this, 0x24, 1368);
                    write_u32(this + 0x360, 2);
                }
            }
        }
        2 => {
            if read_u32(platform::rel(0x8082_FFECusize)) == 0 {
                let manager = read_u32(0x8042_9D40) as usize;
                let object = read_u32(manager + 0x18) as usize;
                write_u32(object + 0x45C, 1);
                write_u32(this + 0x360, 3);
            }
        }
        3 => {
            if done {
                call1(0x8016_2510, this as u32);
            }
        }
        _ => {}
    }
}

/// Copies eight constant bounds into the block at `+0x754`, if there is one.
///
/// # Original (untabled)
/// - Address: `0x80C18D50` (`d_en_bossNP`), 116 bytes.
pub unsafe fn set_bounds_80c18d50(this: usize) -> u32 {
    let mut block = read_u32(this + 0x754) as usize;
    if block == 0 {
        return this as u32;
    }
    let data = platform::rel(0x80C5_79ACusize);
    let first = read_f32(data);
    write_f32(block + 0x14, first);
    let mut value = read_f32(data + 4);
    block = read_u32(this + 0x754) as usize;
    let mut next = read_f32(data + 8);
    write_f32(block + 0x18, value);
    value = read_f32(data + 0xC);
    block = read_u32(this + 0x754) as usize;
    let third = read_f32(data + 0x10);
    write_f32(block + 0x1C, next);
    let fourth = read_f32(data + 0x14);
    block = read_u32(this + 0x754) as usize;
    next = read_f32(data + 0x18);
    write_f32(block + 0x20, value);
    value = read_f32(data + 0x1C);
    block = read_u32(this + 0x754) as usize;
    write_f32(block + 0x24, third);
    block = read_u32(this + 0x754) as usize;
    write_f32(block + 0x28, fourth);
    block = read_u32(this + 0x754) as usize;
    write_f32(block + 0x2C, next);
    block = read_u32(this + 0x754) as usize;
    write_f32(block + 0x30, value);
    block as u32
}

/// Flying state: lands with an effect, then changes state when the animation ends.
///
/// # Original (untabled)
/// - Address: `0x80C1A3E0` (`d_en_bossNP`), 344 bytes.
pub unsafe fn state_land_80c1a3e0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80C5_78E8usize);
    vcall(this + 0x604, 0x1C);
    actor_call(this, 0x5E0);
    actor_call(this, 0x558);
    actor_call(this, 0x580);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let speed = read_f32(data + 0x134);
        write_f32(this + 0xEC, speed);
    }
    let frame = read_f32(data + 0x168);
    let passed = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + 0x644) as u32, frame);
    if passed != 0 {
        actor_call(this, 0x484);
        call3(0x8016_8230, (this + 0x604) as u32, 15, stack as u32);
        let z = read_f32(data + 0x160);
        write_f32(stack + 8, z);
        call5(0x8016_C890, platform::rel(0x80C5_F1D8u32), 0, stack as u32, 0, 0);
    }
    if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
        set_actor_state(this, platform::rel(0x80C6_E37Cu32));
    } else {
        let current = platform::guest_fn!(0x8016_8080, fn(u32) -> f32)((this + 0x644) as u32);
        if current > read_f32(data + 0x190) {
            call1(0x800A_A400, this as u32);
        }
    }
}

/// Starts a jump whose speed depends on where it stands between the two walls.
///
/// # Original (untabled)
/// - Address: `0x80C1AED0` (`d_en_bossNP`), 492 bytes.
pub unsafe fn start_jump_80c1aed0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80C5_78E8usize);
    let block = read_u32(this + 0x754) as usize;
    if read_u32(block) != 0 {
        let anim = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_F204u32));
        write_u32(stack, anim);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
        let blend = read_f32(data + 0x134);
        platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32))((this + 0x604) as u32, (this + 0x644) as u32, blend);
        let rate = read_f32(data + 0x130);
        platform::guest_fn!(0x8016_80E0, fn(u32, f32))((this + 0x644) as u32, rate);
    }
    let wall = platform::guest_fn!(0x800B_30C0, fn() -> f32);
    let value = wall();
    let left = add(read_f32(this + 0x840), value);
    let value = wall();
    let offset = read_f32(this + 0x844);
    let x = read_f32(this + 0xAC);
    let right = add(offset, value);
    let one = read_f32(data + 0x130);
    let from_x = sub(left, x).abs();
    let width = sub(left, right).abs();
    let mut ratio = div(from_x, width);
    if ratio >= one {
        ratio = one;
    }
    let low = read_f32(data + 0x134);
    let z = read_f32(data + 0x1E0);
    write_f32(this + 0xB4, z);
    let kind: usize = if ratio >= low && ratio < read_f32(data + 0x1E4) {
        0
    } else if ratio >= read_f32(data + 0x1E4) && ratio < read_f32(data + 0x1E8) {
        1
    } else if ratio >= read_f32(data + 0x1E8) && ratio < read_f32(data + 0x1EC) {
        2
    } else {
        3
    };
    actor_call(this, 0x528);
    let gravity = read_f32(data + 464 + kind * 4);
    let speed_y = read_f32(data + 448 + kind * 4);
    let speed_x = read_f32(data + 432 + kind * 4);
    let speed_z = read_f32(data + 0x134);
    write_u16(this + 0x500, 20);
    write_f32(this + 0x114, gravity);
    write_f32(this + 0xE8, speed_x);
    write_f32(this + 0xEC, speed_y);
    write_f32(this + 0xF0, speed_z);
    play_sound(this, 0x24, 1389);
    actor_call(this, 0x588);
    write_u32(this + 0x360, 1);
}

/// Adds the owner's turn to the rotation of joint `model`.
unsafe fn turn_joint(this: usize, model: u32, stack: usize) {
    let owner = read_u32(this + 4) as usize;
    let angle = i32::from(read_u16(owner + 0x790) as i16);
    let degrees = (angle.wrapping_mul(90) / 16384) as f32;
    call2(0x8024_1710, model, stack as u32);
    let z = read_f32(stack + 8);
    write_f32(stack + 8, add(z, degrees));
    call2(0x8024_1AA0, model, stack as u32);
}

/// The name of the resource node `resource`, or null.
unsafe fn node_name(node: u32, offset: u32) -> u32 {
    if offset != 0 {
        node.wrapping_add(offset)
    } else {
        0
    }
}

/// Model callback: turns the matching joint with the owner.
///
/// # Original (untabled)
/// - Address: `0x80C1B190` (`d_en_bossNP`), 208 bytes.
pub unsafe fn joint_callback_80c1b190(this: usize, _arg4: u32, model: u32, resource: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let node = call2(0x8023_B300, resource, _arg4);
    let offset = read_u32(node as usize + 8);
    let name = node_name(node, offset);
    if call2(0x802E_1AB4, name, platform::rel(0x80C5_F20Cu32)) != 0 {
        return;
    }
    turn_joint(this, model, stack);
}

/// Registers the boss's eighteen states (static initialiser).
///
/// # Original (untabled)
/// - Address: `0x80C1B2A0` (`d_en_bossNP`), 3964 bytes.
pub unsafe fn register_states_80c1b2a0() {
    const NAMES: [usize; 18] = [
        3496, 3528, 3560, 3600, 3636, 3672, 3704, 3736, 3776, 3808, 3844, 3884, 3920, 3960, 3996, 4032, 4072, 4120,
    ];
    const FACTORIES: [usize; 18] = [
        0x80C1_C3A0, 0x80C1_C390, 0x80C1_C380, 0x80C1_C370, 0x80C1_85F0, 0x80C1_C360, 0x80C1_C350, 0x80C1_C340,
        0x80C1_C330, 0x80C1_C320, 0x80C1_C310, 0x80C1_C300, 0x80C1_C2F0, 0x80C1_8600, 0x80C1_8610, 0x80C1_C2E0,
        0x80C1_8620, 0x80C1_8630,
    ];
    const IDS: [u32; 15] = [1190, 1191, 1097, 1193, 1194, 1195, 1176, 1178, 1182, 1183, 1184, 1185, 1186, 1187, 1188];
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 190]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80C5_EDC8usize);
    let objects = platform::rel(0x80C6_E070usize);
    let constants = platform::rel(0x80C5_78E8usize);

    for block in 0..18usize {
        let source = data + 0xB20 + block * 36;
        let mut words = [0u32; 9];
        words[0] = read_u32(source);
        if block == 0 {
            let zero = read_f32(constants + 0x130);
            let value_a = read_f32(constants + 0x200);
            let value_b = read_f32(constants + 0x184);
            let value_c = read_f32(constants + 0x204);
            let value_d = read_f32(constants + 0x208);
            for (index, word) in words.iter_mut().enumerate().skip(1) {
                *word = read_u32(source + index * 4);
            }
            let ranges = data + 72;
            let values = [value_a, value_b, value_c, value_d];
            for (index, value) in values.iter().enumerate() {
                let at = 0x18 - index * 8;
                write_f32(stack + at, zero);
                write_f32(stack + at + 4, *value);
                write_f32(ranges + 0x14 + index * 8, zero);
                write_f32(ranges + 0x18 + index * 8, *value);
            }
            for (index, id) in IDS.iter().enumerate() {
                write_u32(data + 816 + index * 8, *id);
            }
        } else {
            for (index, word) in words.iter_mut().enumerate().skip(1) {
                *word = read_u32(source + index * 4);
            }
        }
        let saved = stack + 0x284 - block * 36;
        for (index, word) in words.iter().enumerate() {
            write_u32(saved + index * 4, *word);
        }
        let factory = platform::guest_fn!(platform::rel(FACTORIES[block]), fn() -> u32)();
        let object = objects + 12 + block * 64;
        call2(0x8015_F7C0, object as u32, (data + NAMES[block]) as u32);
        let mut loaded = [0u32; 9];
        for (slot, index) in [6usize, 7, 8, 3, 4, 5, 0, 1, 2].iter().enumerate() {
            loaded[slot] = read_u32(saved + index * 4);
        }
        for (slot, word) in loaded.iter().enumerate() {
            write_u32(object + 0xC + slot * 4, *word);
        }
        write_u32(object, platform::rel(0x80C5_FE08u32));
        write_u32(object + 0x30, factory);
        call3(
            platform::rel(0x80C0_0160usize),
            object as u32,
            platform::rel(0x80C1_C280u32),
            (objects + block * 64) as u32,
        );
    }
}

/// Creates the boss: model callback, size, collision, sixty-four bubbles and its tables.
///
/// # Original (untabled)
/// - Address: `0x80C1CA20` (`d_en_bossNP`), 500 bytes.
pub unsafe fn create_80c1ca20(this: usize) -> u32 {
    let data = platform::rel(0x80C5_7BA0usize);
    let tables = platform::rel(0x80C5_FE70usize);
    call2(0x8016_A000, (this + 0x604) as u32, (this + 0xE78) as u32);
    let sizes = platform::rel(0x80C6_00C0usize);
    let size = read_f32(sizes);
    write_f32(this + 0xDC, size);
    write_f32(this + 0xE0, size);
    write_f32(this + 0xE4, size);
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, side as u8);
    let angle = actor_call(this, 0x520);
    let facing = read_u8(this + 0x348) as usize;
    let sign = read_u8(0x8042_C1A0 + facing);
    let z = read_f32(data + 0x50);
    write_u16(this + 0x100, 0);
    let turned = (sign as i8 as i32 as u32).wrapping_mul(angle);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xB4, z);
    write_u16(this + 0x102, turned as u16);
    let value = read_f32(sizes + 0xC4);
    write_f32(this + 0xD0, value);
    let value = read_f32(sizes + 0xC8);
    write_f32(this + 0xD4, value);
    let value = read_f32(sizes + 0xCC);
    write_f32(this + 0xD8, value);
    write_u32(this + 0x758, (tables + 64) as u32);
    write_u32(this + 0x75C, (tables + 96) as u32);
    write_u32(this + 0x760, (tables + 152) as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, (tables + 196) as u32);
    let second = read_f32(sizes + 0x84);
    let first = read_f32(sizes + 0x80);
    write_f32(this + 0x164, first);
    write_f32(this + 0x168, second);
    let fourth = read_f32(sizes + 0x8C);
    let third = read_f32(sizes + 0x88);
    write_f32(this + 0x16C, third);
    write_f32(this + 0x170, fourth);
    call5(
        0x8006_D090,
        (this + 0x1EC) as u32,
        this as u32,
        platform::rel(0x80C6_E4F0u32),
        (tables + 184) as u32,
        0,
    );
    let flags = read_u32(this + 0x794);
    let scale = read_f32(data + 0x54);
    let shared = platform::rel(0x8082_F760usize);
    let height = read_f32(this + 0xD4);
    let width = read_f32(this + 0xD0);
    write_f32(this + 0x320, width);
    let pos = read_f32(this + 0x1228);
    write_f32(this + 0x324, height);
    let zero = read_f32(data + 0x4C);
    write_f32(this + 0x318, scale);
    write_f32(this + 0x31C, scale);
    write_u32(this + 0x794, flags & !0x3);
    write_u8(this + 0x1108, 0);
    write_u8(this + 0x36D, 0);
    write_f32(shared, pos);
    let pos = read_f32(this + 0x122C);
    write_f32(shared + 4, pos);
    let pos = read_f32(this + 0x1230);
    write_f32(shared + 8, pos);
    write_f32(platform::rel(0x8082_F774usize), zero);

    for index in 0..64u32 {
        let spawned = call5(0x8006_4610, 502, index & 0xFF, 0, 0, 0);
        write_u32(this + 0xE80 + index as usize * 4, spawned);
    }

    let delay = call1(platform::rel(0x80C1_D6F0usize), this as u32);
    write_u32(this + 0x1080, delay);
    write_u16(this + 0x1234, 0);
    write_u32(this + 0xAF0, data as u32);
    write_u32(this + 0xE6C, platform::rel(0x80C6_E500u32));
    write_u32(this + 0xAD0, 0);
    1
}

/// Moves the model (bobbing by a sine), its matrix and its second model.
///
/// # Original (untabled)
/// - Address: `0x80C1CCE0` (`d_en_bossNP`), 500 bytes.
pub unsafe fn update_model_80c1cce0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 0x20, x);
    write_f32(stack + 0x24, y);
    write_f32(stack + 0x28, z);
    let angle = read_u16(this + 0x100);
    write_u16(stack + 0x18, angle);
    let angle = read_u16(this + 0x102);
    write_u16(stack + 0x1A, angle);
    let angle = read_u16(this + 0x104);
    write_u16(stack + 0x1C, angle);
    let phase = read_u16(this + 0x1234);
    write_u16(stack, phase);
    let phase = f32::from(read_u16(stack));
    let rate = read_f32(platform::rel(0x80C5_7BF8usize));
    let sine = platform::guest_fn!(0x8023_7BD0, fn(f32) -> f32)(mul(rate, phase));
    let sizes = platform::rel(0x80C6_00C0usize);
    let y = read_f32(stack + 0x24);
    let height = read_f32(sizes + 0xF8);
    let bob = mul(sine, height);
    write_f32(stack + 0x24, add(y, bob));
    call3(0x8006_4AF0, (stack + 0x20) as u32, (stack + 0x18) as u32, 1);
    let z = read_f32(stack + 0x28);
    let y = read_f32(stack + 0x24);
    let x = read_f32(stack + 0x20);
    platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32))((this + 0x7C) as u32, x, y, z);
    let angle = read_u16(stack + 0x1A);
    write_u16(stack + 0xC, angle);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0xC) as u32);
    let angle = read_u16(stack + 0x18);
    write_u16(stack + 8, angle);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 8) as u32);
    let angle = read_u16(stack + 0x1C);
    write_u16(stack + 4, angle);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 4) as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    if state_is(this, 0x28, platform::rel(0x80C6_E684u32)) || state_is(this, 0x28, platform::rel(0x80C6_E704u32)) {
        let alpha = read_u32(this + 0xE74);
        write_u8(stack + 0x10, 0);
        write_u8(stack + 0x11, 0);
        write_u8(stack + 0x12, 0);
        write_u8(stack + 0x13, alpha as u8);
        let colour = read_u32(stack + 0x10);
        write_u32(stack + 0x14, colour);
        call4(0x8016_89B0, (this + 0x604) as u32, 0, (stack + 0x14) as u32, 0);
    }
    if read_u8(this + 0x1108) != 0 {
        call2(0x8016_A170, (this + 0x1090) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x1090) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x1090) as u32, 0);
    }
}

/// Gives each of the sixty-four bubbles a value no smaller than the common limit.
///
/// # Original (untabled)
/// - Address: `0x80C1D860` (`d_en_bossNP`), 156 bytes.
pub unsafe fn limit_bubbles_80c1d860(this: usize) {
    let found = call2(0x8016_2D50, 30, 0);
    let limit = if found != 0 {
        platform::guest_fn!(platform::rel(0x806A_BC30usize), fn(u32) -> f32)(found)
    } else {
        read_f32(platform::rel(0x80C5_7BECusize))
    };
    for index in 0..64usize {
        let at = this + 0xE80 + index * 4;
        let actor = read_u32(at);
        let current = platform::guest_fn!(platform::rel(0x8071_0510usize), fn(u32) -> f32)(actor);
        let value = if limit < current { current } else { limit };
        let actor = read_u32(at);
        platform::guest_fn!(platform::rel(0x8071_0500usize), fn(u32, f32))(actor, value);
    }
}

/// Resets the bubble order, shuffles it and picks the next timers.
///
/// # Original (untabled)
/// - Address: `0x80C1DD30` (`d_en_bossNP`), 524 bytes.
pub unsafe fn shuffle_bubbles_80c1dd30(this: usize) -> u32 {
    let sizes = platform::rel(0x80C6_00C0usize);
    let flags = read_u32(this + 0x794);
    write_u16(this + 0x100, 0);
    write_u32(this + 0x794, flags & !0x1);
    let alpha = read_u32(sizes + 0x38);
    write_u32(this + 0xE74, alpha);
    for index in 0..64u32 {
        write_u32(this + 0xF80 + index as usize * 4, index);
    }
    for index in 0..64usize {
        let pick = call1(0x800B_2ED0, 64);
        call2(
            platform::rel(0x80C1_DF40usize),
            (this + 0xF80 + index * 4) as u32,
            (this.wrapping_add((pick as usize) << 2) + 0xF80) as u32,
        );
    }
    call1(0x8008_C380, (this + 0x148) as u32);
    let physics = read_u32(this + 0x120);
    write_u32(this + 0x1084, -1i32 as u32);
    write_u32(this + 0x120, physics & !0x8);
    let low = read_u32(sizes + 0x78);
    let high = read_u32(sizes + 0x7C);
    let random = if (high as i32) > (low as i32) {
        call1(0x800B_2ED0, high.wrapping_sub(low))
    } else {
        0
    };
    let next = low.wrapping_add(random);
    write_u32(this + 0x1088, next);
    let extra = read_u32(sizes + 0xD0);
    write_u32(this + 0x108C, next.wrapping_add(extra));
    sizes as u32
}

/// Looks for a free bubble to reappear in, weighing which height bands the players are in.
///
/// # Original (untabled)
/// - Address: `0x80C1DF60` (`d_en_bossNP`), 816 bytes.
pub unsafe fn choose_bubble_80c1df60(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let elapsed = read_u32(this + 0x1084) as i32;
    let wait = read_u32(this + 0x1088) as i32;
    if elapsed < wait {
        return;
    }
    let rise = read_f32(platform::rel(0x80C5_7BFCusize));
    for slot in 0..64usize {
        let index = read_u32(this + 0xF80 + slot * 4) as usize;
        let entry = this.wrapping_add(index << 2) + 0xE80;
        let bubble = read_u32(entry) as usize;
        if state_is(bubble, 0x28, platform::rel(0x8082_F848u32)) {
            continue;
        }
        let bubble = read_u32(entry) as usize;
        if state_is(bubble, 0x28, platform::rel(0x8082_F7C8u32)) {
            continue;
        }
        let bubble = read_u32(entry);
        let count = call1(platform::rel(0x8071_00C0usize), bubble);
        let pick = call1(0x800B_2ED0, count.wrapping_sub(1)).wrapping_add(1);
        let bubble = read_u32(entry) as usize;
        let x = read_f32(bubble + 0xAC);
        let y = read_f32(bubble + 0xB0);
        write_f32(stack + 0x1C, y);
        write_u32(stack + 0x20, 0);
        write_u32(stack + 0x24, 0);
        write_u32(stack + 0x28, 0);
        let lift = mul(rise, pick as i32 as f32);
        write_f32(stack + 0x18, add(lift, x));

        for player in 0..4u32 {
            let found = call1(0x8005_F900, player) as usize;
            if found == 0 {
                continue;
            }
            let own_y = read_f32(stack + 0x1C);
            let sizes = platform::rel(0x80C6_00C0usize);
            let player_y = read_f32(found + 0xB0);
            let own_x = read_f32(stack + 0x18);
            let player_x = read_f32(found + 0xAC);
            let dy = sub(own_y, player_y);
            let dx = sub(own_x, player_x);
            write_f32(stack + 0x14, dy);
            write_f32(stack + 0x10, dx);
            let mut band = 0i32;
            for step in 0..3usize {
                let row = sizes + step * 8;
                let min_x = read_f32(row + 0x90);
                let min_y = read_f32(row + 0x94);
                let max_y = read_f32(row + 0xAC);
                let max_x = read_f32(row + 0xA8);
                write_f32(stack + 8, min_x);
                write_f32(stack + 0xC, min_y);
                write_f32(stack, max_x);
                write_f32(stack + 4, max_y);
                if min_x <= dx && dx <= max_x && min_y <= dy && dy <= max_y {
                    band += 1;
                }
            }
            let kind = if band > 3 { 3 } else { band };
            if kind >= 1 {
                let at = stack + 0x20 + (kind as usize - 1) * 4;
                let total = read_u32(at);
                write_u32(at, total.wrapping_add(1));
            }
        }

        if read_u32(stack + 0x28) as i32 > 0 {
            continue;
        }
        let limit = read_u32(this + 0x108C) as i32;
        let elapsed = read_u32(this + 0x1084) as i32;
        if elapsed < limit && read_u32(stack + 0x24) as i32 > 0 {
            continue;
        }
        if elapsed < limit && read_u32(this + 0x1080) as i32 <= 0 && read_u32(stack + 0x20) as i32 > 0 {
            continue;
        }
        let point = (stack + 0x18) as u32;
        if call2(platform::rel(0x80C1_D2D0usize), this as u32, point) == 0 {
            continue;
        }
        if call3(platform::rel(0x80C1_D350usize), this as u32, point, 133) == 0 {
            continue;
        }
        if call3(platform::rel(0x80C1_D350usize), this as u32, point, 81) == 0 {
            continue;
        }
        if call2(platform::rel(0x80C1_D430usize), this as u32, point) == 0 {
            continue;
        }
        if call2(platform::rel(0x80C1_D550usize), this as u32, point) == 0 {
            continue;
        }
        let x = read_f32(stack + 0x18);
        write_f32(this + 0xAC, x);
        let y = read_f32(stack + 0x1C);
        write_f32(this + 0xB0, y);
        set_actor_state(this, platform::rel(0x80C6_E704u32));
        break;
    }
}

/// Appears state: gives up if the spot is taken, else floats and hands over to its copy.
///
/// # Original (untabled)
/// - Address: `0x80C1E6E0` (`d_en_bossNP`), 656 bytes.
pub unsafe fn state_appear_80c1e6e0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack, x);
    write_f32(stack + 4, y);
    let clear = call1(0x8006_DB30, (this + 0x1EC) as u32) != 0
        && call3(platform::rel(0x80C1_D350usize), this as u32, stack as u32, 81) != 0
        && call2(platform::rel(0x80C1_D430usize), this as u32, stack as u32) != 0;
    if !clear {
        let mut child = read_u32(this + 0x770);
        if child != 0 {
            child = call1(0x8016_2D00, child);
        }
        if child != 0 {
            call1(0x8016_2510, child);
        }
        set_actor_state(this, platform::rel(0x80C6_E684u32));
        return;
    }
    vcall(this + 0x604, 0x1C);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
        let speed = read_f32(platform::rel(0x80C5_7BECusize));
        write_f32(this + 0xEC, speed);
    }
    let method = method_at(this + 0x60, 0x514);
    let length = platform::guest_fn!(method, fn(u32) -> f32)(this as u32);
    let margin = read_f32(platform::rel(0x80C5_7C0Cusize));
    let trigger = sub(length, margin);
    let frame = platform::guest_fn!(0x8016_8080, fn(u32) -> f32)((this + 0x644) as u32);
    if frame <= trigger {
        actor_call(this, 0x578);
    }
    let mut child = read_u32(this + 0x770);
    if child != 0 {
        child = call1(0x8016_2D00, child);
    }
    if child == 0 {
        write_u32(this + 0x360, 2);
    }
    match read_u32(this + 0x360) {
        1 => {
            call2(0x800A_A6A0, this as u32, child);
            if call1(0x800A_B700, this as u32) != 0 {
                let facing = read_u8(this + 0x348);
                write_u8(child as usize + 0x348, facing);
                actor_call(this, 0x4EC);
                actor_call(this, 0x4E8);
                actor_call(this, 0x58C);
                write_u32(this + 0x770, 0);
                let block = read_u32(this + 0x758) as usize;
                if read_u32(block + 0x10) != 0 {
                    let frame = read_f32(platform::rel(0x80C5_7BECusize));
                    platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32))((this + 0x67C) as u32, 1, frame);
                }
                write_u32(this + 0x360, 2);
            }
        }
        2 => {
            if call1(0x8016_9020, (this + 0x644) as u32) != 0 {
                let count = (read_u32(this + 0x798) as i32).wrapping_sub(1);
                write_u32(this + 0x798, count as u32);
                if count > 0 {
                    set_actor_state(this, 0x8035_82C4);
                } else {
                    set_actor_state(this, 0x8035_8384);
                }
            }
        }
        _ => {}
    }
}

/// Grows or shrinks the scale at `+0xDC` to the size asked for, then changes to `state`.
unsafe fn scale_to_target(this: usize, stack: usize, state: u32) {
    vcall(this + 0x604, 0x1C);
    call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let method = method_at(this + 0x60, 0x4B8);
    let target = platform::guest_fn!(method, fn(u32) -> f32)(this as u32);
    match read_u32(this + 0x360) {
        1 => {
            if read_u16(this + 0x500) != 0 {
                return;
            }
            let from_z = read_f32(this + 0xAAC);
            let from_y = read_f32(this + 0xAA8);
            let from_x = read_f32(this + 0xAA4);
            let z = sub(target, from_z);
            let vtable = read_u32(this + 0x60) as usize;
            let y = sub(target, from_y);
            let x = sub(target, from_x);
            write_f32(stack + 0x14, z);
            let method = read_u32(vtable + 0x4C8) as usize;
            write_f32(stack + 0xC, x);
            write_f32(stack + 0x10, y);
            let frames = call1(method, this as u32) as i32;
            if frames <= 0 {
                let x = read_f32(stack + 0xC);
                let y = read_f32(stack + 0x10);
                let z = read_f32(stack + 0x14);
                write_f32(this + 0xAB0, x);
                write_f32(this + 0xAB4, y);
                write_f32(this + 0xAB8, z);
            } else {
                let one = read_f32(platform::rel(0x80C5_7C08usize));
                let z = read_f32(stack + 0x14);
                let y = read_f32(stack + 0x10);
                let x = read_f32(stack + 0xC);
                let part = div(one, frames as f32);
                let z = mul(z, part);
                let y = mul(y, part);
                let x = mul(x, part);
                write_f32(stack + 8, z);
                write_f32(stack, x);
                write_f32(stack + 4, y);
                write_f32(this + 0xAB0, x);
                write_f32(this + 0xAB4, y);
                write_f32(this + 0xAB8, z);
            }
            write_u32(this + 0x360, 2);
        }
        2 => {
            let scale_y = read_f32(this + 0xE0);
            let step_y = read_f32(this + 0xAB4);
            let scale_x = read_f32(this + 0xDC);
            let new_y = add(scale_y, step_y);
            let step_x = read_f32(this + 0xAB0);
            let scale_z = read_f32(this + 0xE4);
            let step_z = read_f32(this + 0xAB8);
            let new_x = add(scale_x, step_x);
            let new_z = add(scale_z, step_z);
            write_f32(this + 0xDC, new_x);
            write_f32(this + 0xE0, new_y);
            write_f32(this + 0xE4, new_z);
            if new_y >= target {
                write_f32(this + 0xDC, target);
                write_f32(this + 0xE0, target);
                write_f32(this + 0xE4, target);
                set_actor_state(this, state);
                vcall(this + 0x394, 0x1C);
            }
        }
        _ => {}
    }
}

/// Scales to its target size, then returns to hiding.
///
/// # Original (untabled)
/// - Address: `0x80C1EAF0` (`d_en_bossNP`), 440 bytes.
pub unsafe fn state_scale_80c1eaf0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    scale_to_target(this, stack, platform::rel(0x80C6_E684u32));
}

/// Scales to its target size, then moves on to the next state.
///
/// # Original (untabled)
/// - Address: `0x80C1EEB0` (`d_en_bossNP`), 440 bytes.
pub unsafe fn state_scale_80c1eeb0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    scale_to_target(this, stack, platform::rel(0x80C6_EA84u32));
}

/// Flies sideways on a curve, with both models' animation rate set from its speed.
///
/// # Original (untabled)
/// - Address: `0x80C1F740` (`d_en_bossNP`), 336 bytes.
pub unsafe fn state_fly_curve_80c1f740(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    vcall(this + 0x604, 0x1C);
    vcall(this + 0x1090, 0x1C);
    call1(0x8006_CD90, this as u32);
    let x = read_f32(this + 0xAC);
    let speed = read_f32(this + 0xE8);
    write_f32(this + 0xAC, add(x, speed));
    let surface = platform::guest_fn!(0x800B_30E0, fn() -> f32)();
    let wall = platform::guest_fn!(0x800B_30C0, fn() -> f32)();
    let sizes = platform::rel(0x80C6_00C0usize);
    let offset_surface = read_f32(sizes + 0xEC);
    let offset_wall = read_f32(sizes + 0xE8);
    let limit = read_f32(this + 0x110C);
    let end_y = add(offset_surface, surface);
    let end_x = add(offset_wall, wall);
    write_f32(stack + 0x18, wall);
    let origin = if wall < limit { limit } else { wall };
    write_f32(stack + 0x1C, surface);
    write_f32(stack + 0x10, end_x);
    write_f32(stack + 0x14, end_y);
    let start_y = read_f32(this + 0x1110);
    let start_x = read_f32(this + 0x110C);
    let second_y = read_f32(stack + 0x14);
    let second_x = read_f32(stack + 0x10);
    write_f32(stack + 8, start_x);
    write_f32(stack + 0xC, start_y);
    write_f32(stack, second_x);
    write_f32(stack + 4, second_y);
    let x = read_f32(this + 0xAC);
    let y = platform::guest_fn!(0x800E_7810, fn(f32, f32, u32, u32) -> f32)(x, origin, (stack + 8) as u32, stack as u32);
    write_f32(this + 0xB0, y);
    let rate = platform::guest_fn!(platform::rel(0x80C1_3560usize), fn(u32, u32, u32) -> f64)(
        (this + 0xE8) as u32,
        platform::rel(0x80C6_00ACu32),
        (this + 0xF4) as u32,
    );
    let set_rate = platform::guest_fn!(0x8016_80E0, fn(u32, f64));
    set_rate((this + 0x644) as u32, rate);
    set_rate((this + 0x10D0) as u32, rate);
    play_sound(this, 0x28, 1428);
    call2(0x8006_4F50, this as u32, 0);
}

/// Model callback: turns the second joint name (but not the first) with the owner.
///
/// # Original (untabled)
/// - Address: `0x80C1F8A0` (`d_en_bossNP`), 268 bytes.
pub unsafe fn joint_callback_80c1f8a0(this: usize, _arg4: u32, model: u32, resource: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let node = call2(0x8023_B300, resource, _arg4);
    let offset = read_u32(node as usize + 8);
    if call2(0x802E_1AB4, node_name(node, offset), platform::rel(0x80C6_00B0u32)) == 0 {
        return;
    }
    if call2(0x802E_1AB4, node_name(node, offset), platform::rel(0x80C6_00B8u32)) != 0 {
        return;
    }
    turn_joint(this, model, stack);
}
