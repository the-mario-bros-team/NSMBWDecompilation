//! `d_enemiesNP` functions with loops, shared tails and jump tables, written by hand
//! from the listings.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_i32, read_u16,
    read_u32, read_u8, write_f32, write_u16, write_u32, write_u8,
};
use crate::rel_fill::fctiwz;

// ---- shared shapes (no guest address of their own) ----

/// The address of the virtual method in `slot` of the table at `object + table`.
unsafe fn method(object: usize, table: usize, slot: usize) -> usize {
    let vtable = read_u32((object as u32).wrapping_add(table as u32) as usize) as usize;
    read_u32((vtable as u32).wrapping_add(slot as u32) as usize) as usize
}

/// Asks the state manager at `+0x394` whether its current state is `state`.
unsafe fn is_state(this: usize, state: u32) -> bool {
    let current = call1(method(this, 0x394, 0x28), (this + 0x394) as u32) as usize;
    call2(method(current, 0, 0x14), current as u32, state) != 0
}

/// Virtual `+0xD4` of the actor's table at `+0x60`: change state.
unsafe fn change_state(this: usize, state: u32) {
    call2(method(this, 0x60, 0xD4), this as u32, state);
}

/// When the heap at `this + held` is not the one at `0x80429DD0`, takes the node at
/// `this + node` out of the former and adds it to the latter.
unsafe fn move_to_current_heap(this: usize, held: usize, node: usize) {
    let current = read_u32(0x8042_9DD0);
    let previous = read_u32(this + held);
    if current != previous {
        if previous != 0 {
            let owner = if previous.wrapping_add(100) != 0 { previous } else { 0 };
            call3(0x8016_1800, previous.wrapping_add(100), (this + node) as u32, owner);
        }
        if current != 0 {
            let owner = if current.wrapping_add(100) != 0 { current } else { 0 };
            call3(0x8016_1750, current.wrapping_add(100), (this + node) as u32, owner);
        }
    }
}

unsafe fn read_f64(addr: usize) -> f64 {
    f64::from_bits((u64::from(read_u32(addr)) << 32) | u64::from(read_u32(addr + 4)))
}

/// The double with high word `0x43300000` that the compiler builds to convert an integer.
fn int_double(low: u32) -> f64 {
    f64::from_bits(0x4330_0000_0000_0000 | u64::from(low))
}

fn mul(a: f32, b: f32) -> f32 {
    (f64::from(a) * f64::from(b)) as f32
}

fn div(a: f32, b: f32) -> f32 {
    (f64::from(a) / f64::from(b)) as f32
}

fn add(a: f32, b: f32) -> f32 {
    fadds(f64::from(a), f64::from(b))
}

fn sub(a: f32, b: f32) -> f32 {
    fsubs(f64::from(a), f64::from(b))
}

// ---- functions ----

/// Runs `0x80A05F80`, tells each of the four slot objects, and sets the two done flags.
///
/// # Original (untabled)
/// - Address: `0x80A06300` (`d_enemiesNP`), 204 bytes.
pub unsafe fn finish_slots_80a06300(this: usize) {
    call3(platform::rel(0x80A0_5F80u32) as usize, (this + 1868) as u32, (this + 172) as u32, (this + 256) as u32);
    for _ in 0..4 {
        let object = call1(platform::rel(0x80A0_6220u32) as usize, (this + 1848) as u32) as usize;
        if read_u8(this + 0x72D) == 0 || is_state(this, platform::rel(0x80B7_20D0u32)) {
            call2(method(object, 0x60, 0xD4), object as u32, platform::rel(0x80B7_2450u32));
        }
    }
    write_u8(this + 0x1160, 1);
    write_u8(this + 0x1162, 1);
}

/// When the timer at `+0x115C` has run out, rearms it and fills free slots.
///
/// # Original (untabled)
/// - Address: `0x80A064B0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn spawn_on_timer_80a064b0(this: usize) {
    if (read_u16(this + 0x115C) as i16) >= 0 {
        return;
    }
    let roll = call1(0x800B_2EE0, 60);
    let done = read_u8(this + 0x1160);
    write_u16(this + 0x115C, roll.wrapping_add(240) as u16);
    if done != 0 {
        return;
    }
    call3(platform::rel(0x80A0_5F80u32) as usize, (this + 1868) as u32, (this + 172) as u32, (this + 256) as u32);
    for _ in 0..4 {
        let slot = call1(platform::rel(0x80A0_6190u32) as usize, (this + 1848) as u32);
        if slot.wrapping_add(1) == 0 {
            break;
        }
        call1(platform::rel(0x80A0_6220u32) as usize, (this + 1848) as u32);
    }
    write_u8(this + 0x1160, 1);
    write_u8(this + 0x1162, 1);
}

/// Calls virtual `slot` on every live child actor of the four at `+0x738`.
unsafe fn notify_children(this: usize, slot: usize) {
    for index in 0..4usize {
        let id = read_u32(this + index * 4 + 0x738);
        if id != 0 {
            let child = call1(0x8016_2D00, id) as usize;
            if child != 0 && read_u8(child + 0x5BC) != 0 {
                call1(method(child, 0x60, slot), child as u32);
            }
        }
    }
}

/// Runs `0x80066080`, then virtual `+0x98` on the four children.
///
/// # Original (untabled)
/// - Address: `0x80A069C0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn notify_children_98_80a069c0(this: usize) {
    call1(0x8006_6080, this as u32);
    notify_children(this, 0x98);
}

/// Runs `0x80066090`, then virtual `+0x9C` on the four children.
///
/// # Original (untabled)
/// - Address: `0x80A06A50` (`d_enemiesNP`), 140 bytes.
pub unsafe fn notify_children_9c_80a06a50(this: usize) {
    call1(0x8006_6090, this as u32);
    notify_children(this, 0x9C);
}

/// Flying update: finds the ground, bobs, turns, plays sounds and picks the next state.
///
/// # Original (untabled)
/// - Address: `0x80A08780` (`d_enemiesNP`), 1268 bytes.
pub unsafe fn update_flight_80a08780(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_AB48usize);

    write_f32(stack, read_f32(data + 4));
    let bias = read_f64(data + 0x38);
    let step = read_f32(data + 8);
    let probe = platform::guest_fn!(0x8007_5270usize, fn(u32, u32, f32, f32) -> u32);
    let mut tries = 0u32;
    loop {
        let base = read_f32(this + 0xB0);
        let x = read_f32(this + 0xAC);
        let count = fsubs(int_double(tries ^ 0x8000_0000), bias);
        let layer = u32::from(read_u8(this + 0x38F));
        let y = sub(base, mul(step, count));
        if probe(layer, stack as u32, x, y) != 0 {
            break;
        }
        tries += 1;
        if tries as i32 >= 10 {
            break;
        }
    }

    let none = read_f32(data + 4);
    let ground = read_f32(stack);
    if none == ground {
        call1(0x8016_2510, this as u32);
        return 1;
    }
    let offset = read_f32(data + 0x24);
    let height = read_f32(this + 0xB0);
    let floor = add(offset, ground);
    if height >= floor {
        let fall = read_f32(this + 0xEC);
        if fall > none {
            write_f32(this + 0xEC, read_f32(data + 0x28));
            write_f32(this + 0xB0, add(offset, read_f32(stack)));
        }
    }
    write_f32(this + 0x550, read_f32(stack));
    call1(method(this, 0x394, 0x10), (this + 916) as u32);

    let spin_timer = read_u16(this + 0x55E);
    let mut active = false;
    let mut turn = 0i32;
    if spin_timer != 0 {
        let next = u32::from(spin_timer).wrapping_sub(1);
        let angle = read_u16(this + 0x100) as i16;
        write_u16(this + 0x55E, next as u16);
        turn = 1024;
        write_u16(this + 0x100, (i32::from(angle) + 1024) as u16);
        active = true;
        if next & 0xFFFF == 0 {
            write_u16(this + 0x562, 1025);
            write_u32(this + 0x570, 0);
        }
    } else {
        let speed = i32::from(read_u16(this + 0x562) as i16);
        if speed != 0 {
            let angle = i32::from(read_u16(this + 0x100) as i16);
            turn = speed;
            active = true;
            write_u16(this + 0x100, (angle + speed) as u16);
            if speed >= 512 {
                write_u16(this + 0x562, (speed - 48) as u16);
            } else if read_u32(this + 0x570) == 0 {
                if speed >= -512 {
                    write_u16(this + 0x562, (speed - 32) as u16);
                } else if speed >= -1024 {
                    write_u16(this + 0x562, (speed - 16) as u16);
                } else {
                    write_u32(this + 0x570, 1);
                    write_u16(this + 0x562, (speed + 16) as u16);
                }
            } else {
                if speed >= -256 {
                    write_u16(this + 0x562, (speed + 4) as u16);
                } else {
                    write_u16(this + 0x562, (speed + 8) as u16);
                }
                if (read_u16(this + 0x562) as i16) >= 0 {
                    write_u16(this + 0x562, 0);
                }
            }
        }
    }

    let kick_timer = read_u16(this + 0x560);
    let mut kick = 0i32;
    if kick_timer != 0 {
        let spinning = read_u16(this + 0x55E);
        let angle = i32::from(read_u16(this + 0x100) as i16);
        kick = 512;
        write_u16(this + 0x560, kick_timer - 1);
        active = true;
        write_u16(this + 0x100, (angle + 512) as u16);
        if spinning == 0 {
            write_u16(this + 0x564, 769);
            write_u32(this + 0x574, 0);
        }
    } else {
        let speed = i32::from(read_u16(this + 0x564) as i16);
        if speed != 0 {
            let angle = i32::from(read_u16(this + 0x100) as i16);
            kick = speed;
            active = true;
            write_u16(this + 0x100, (angle + speed) as u16);
            if speed >= 512 {
                write_u16(this + 0x564, (speed - 48) as u16);
            } else if read_u32(this + 0x574) == 0 {
                if speed >= -256 {
                    write_u16(this + 0x564, (speed - 32) as u16);
                } else if speed >= -512 {
                    write_u16(this + 0x564, (speed - 16) as u16);
                } else {
                    write_u32(this + 0x574, 1);
                    write_u16(this + 0x564, (speed + 16) as u16);
                }
            } else {
                if speed >= -256 {
                    write_u16(this + 0x564, (speed + 4) as u16);
                } else {
                    write_u16(this + 0x564, (speed + 8) as u16);
                }
                if (read_u16(this + 0x564) as i16) >= 0 {
                    write_u16(this + 0x564, 0);
                }
            }
        }
    }

    if active {
        let first = call1(0x802D_E514, kick as u32) as i32;
        let second = call1(0x802D_E514, turn as u32) as i32;
        let amount = if second < first { first as i16 } else { second as i16 };
        let owner = read_u32(this);
        let manager = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 8) as u32, (this + 172) as u32);
        call6(0x8019_95A0, manager, 722, owner, (stack + 8) as u32, amount as i32 as u32, 0);
    }
    if (read_u16(this + 0x562) != 0 || read_u16(this + 0x564) != 0) && read_u32(0x8042_A200) & 0x1F == 0 {
        let x = read_f32(this + 0xAC);
        let camera = read_u32(0x8042_9DD0);
        let y = read_f32(this + 0x550);
        platform::guest_fn!(0x8007_8410usize, fn(u32, u32, f32, f32))(camera, 27, x, y);
    }

    call1(0x8006_CD90, this as u32);
    let old_height = read_f32(this + 0xB0);
    let old_flags = read_u32(this + 0x568);
    call1(platform::rel(0x80A0_8E40u32) as usize, this as u32);
    call1(0x8006_CD40, this as u32);
    call1(method(this, 0x578, 0xC), (this + 1400) as u32);

    let changed = read_u32(this + 0x568) ^ old_flags;
    let mut landed = false;
    if changed != 0 {
        let above = add(read_f32(data + 8), read_f32(this + 0xB0));
        let limit = read_f32(this + 0x550);
        if above >= limit {
            write_f32(stack + 28, read_f32(this + 0xAC));
            let z = read_f32(data + 0x2C);
            let strength = read_f32(data + 0x30);
            write_f32(stack + 32, limit);
            write_f32(stack + 36, z);
            let splash = method(this, 0x60, 0xC8);
            platform::guest_fn!(splash, fn(u32, u32, f32))(this as u32, (stack + 28) as u32, strength);
            landed = true;
        }
    }
    if !landed {
        let x = read_f32(this + 0xAC);
        let level = read_f32(stack);
        let z = read_f32(data + 0x2C);
        write_f32(stack + 16, x);
        let margin = read_f32(data + 0x24);
        write_f32(stack + 20, level);
        let zero = read_f32(data + 4);
        let line = sub(level, margin);
        write_f32(stack + 24, z);
        let fall = read_f32(this + 0xEC);
        let crossed = if fall > zero {
            read_f32(this + 0xB0) >= line && old_height < line
        } else if fall < zero {
            read_f32(this + 0xB0) <= line && old_height > line
        } else {
            false
        };
        if crossed {
            let strength = read_f32(data + 0x30);
            let splash = method(this, 0x60, 0xC8);
            platform::guest_fn!(splash, fn(u32, u32, f32))(this as u32, (stack + 16) as u32, strength);
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Sinks a little; every second call arms `+0x560` and changes state.
///
/// # Original (untabled)
/// - Address: `0x80A095E0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn sink_step_80a095e0(this: usize) {
    let count = u32::from(read_u16(this + 0x55C));
    let y = read_f32(this + 0xEC);
    let count = count.wrapping_add(1);
    let drop = read_f32(this + 0x554);
    write_u16(this + 0x55C, count as u16);
    write_f32(this + 0xEC, sub(y, drop));
    if count & 0xFFFF < 2 {
        return;
    }
    write_u16(this + 0x560, 20);
    change_state(this, platform::rel(0x80B6_EB98u32));
}

/// Accelerates downward and changes state on reaching the line at `+0x550`.
///
/// # Original (untabled)
/// - Address: `0x80A09790` (`d_enemiesNP`), 92 bytes.
pub unsafe fn fall_to_line_80a09790(this: usize) {
    let speed = read_f32(this + 0xEC);
    if speed < read_f32(platform::rel(0x80B2_ABB8usize)) {
        write_f32(this + 0xEC, sub(speed, read_f32(this + 0x554)));
    }
    let line = read_f32(this + 0x550);
    let margin = read_f32(platform::rel(0x80B2_AB50usize));
    let height = read_f32(this + 0xB0);
    if height >= sub(line, margin) {
        change_state(this, platform::rel(0x80B6_EB18u32));
    }
}

/// In mode 2 clears both colliders of every segment, then runs `0x80095480`.
///
/// # Original (untabled)
/// - Address: `0x80A0FA10` (`d_enemiesNP`), 140 bytes.
pub unsafe fn post_execute_80a0fa10(this: usize, mode: u32) -> u32 {
    if mode == 2 {
        let mut segment = this + 1348;
        let mut index = 0i32;
        while index < read_i32(this + 0x540).wrapping_add(1) {
            call1(0x8008_C2C0, (segment + 196) as u32);
            call1(0x8008_C2C0, (segment + 360) as u32);
            segment = read_u32(segment + 0x238) as usize;
            index += 1;
        }
    }
    call2(0x8009_5480, this as u32, mode)
}

/// Recalculates every segment's model at the scale stored at `+0x464`.
///
/// # Original (untabled)
/// - Address: `0x80A0FAA0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn calc_segments_80a0faa0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let mut segment = this + 1348;
    let z = read_f32(this + 0x46C);
    let y = read_f32(this + 0x468);
    let x = read_f32(this + 0x464);
    write_f32(stack, x);
    write_f32(stack + 4, y);
    write_f32(stack + 8, z);
    let mut index = 0i32;
    while index < read_i32(this + 0x540).wrapping_add(1) {
        call2(0x800B_6530, segment as u32, stack as u32);
        call1(0x800B_6520, segment as u32);
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
    1
}

/// Draws every segment when `+0x538` differs from the value `0x8016A5D0` returns.
///
/// # Original (untabled)
/// - Address: `0x80A0FB40` (`d_enemiesNP`), 188 bytes.
pub unsafe fn draw_segments_80a0fb40(this: usize) -> u32 {
    let value = call1(0x8016_A5D0, this as u32);
    if read_u32(this + 0x538) != value {
        let mut segment = this + 1348;
        let mut index = 0i32;
        while index < read_i32(this + 0x540).wrapping_add(1) {
            call1(method(segment, 0, 0x10), segment as u32);
            call1(method(segment, 0x48, 0x10), (segment + 72) as u32);
            call1(method(segment, 8, 0x10), (segment + 8) as u32);
            call1(0x8008_C380, (segment + 196) as u32);
            call1(0x8008_C380, (segment + 360) as u32);
            segment = read_u32(segment + 0x238) as usize;
            index += 1;
        }
    }
    1
}

/// Sets the per-player timer of `this` for the player that `actor` belongs to.
unsafe fn set_player_timer(this: usize, actor: usize, frames: u16) {
    let player = call1(method(actor, 0x60, 0x6C), actor as u32) as usize;
    let index = i32::from(read_u8(player) as i8);
    write_u16(this.wrapping_add((index << 1) as usize) + 0x504, frames);
}

/// The underside of the collision, when the collider's owner stands above it.
unsafe fn comes_from_above(cc: usize, owner: usize) -> Option<f32> {
    if read_u32(cc + 0x18) != 1 || call1(0x8007_0CB0, (owner + 492) as u32) != 0 {
        return None;
    }
    let under = platform::guest_fn!(0x8008_C4F0usize, fn(u32) -> f32)(cc as u32);
    (read_f32(owner + 0xB0) >= under).then_some(under)
}

/// The non-stomp response shared by the two contact handlers.
unsafe fn bump_player(this: usize, owner: usize) {
    if call1(method(owner, 0x60, 0x3D4), owner as u32) != 0 {
        call3(method(owner, 0x60, 0x3F8), owner as u32, this as u32, 3);
        set_player_timer(this, owner, 28);
    } else if call1(method(owner, 0x60, 0x3F0), owner as u32) == 0 {
        call3(method(owner, 0x60, 0x3F8), owner as u32, this as u32, 0);
    }
}

/// Contact with a player: knock back when the other collider is of kind 10, else stomp or bump.
///
/// # Original (untabled)
/// - Address: `0x80A0FC20` (`d_enemiesNP`), 504 bytes.
pub unsafe fn player_contact_80a0fc20(this: usize, cc_self: usize, cc_other: usize) {
    let kind = read_u8(cc_other + 0x2D);
    let flags = read_u8(cc_other + 0xA1);
    let owner = read_u32(cc_other + 4) as usize;
    write_u8(cc_other + 0xA1, flags | 2);
    if kind == 10 {
        call3(method(owner, 0x60, 0x3F8), owner as u32, this as u32, 3);
        set_player_timer(this, owner, 28);
    } else if let Some(under) = comes_from_above(cc_self, owner) {
        // The collider's height is still in f1 here.
        platform::guest_fn!(method(this, 0x60, 0x224), fn(u32, f32) -> u32)(this as u32, under);
        call2(method(this, 0x60, 0x24C), this as u32, owner as u32);
        call2(0x8009_6CA0, this as u32, owner as u32);
        set_player_timer(this, owner, 10);
    } else {
        bump_player(this, owner);
    }
}

/// Contact with a player: stomp or bump.
///
/// # Original (untabled)
/// - Address: `0x80A0FE30` (`d_enemiesNP`), 416 bytes.
pub unsafe fn player_contact_80a0fe30(this: usize, cc_self: usize, cc_other: usize) {
    let flags = read_u8(cc_other + 0xA1);
    let owner = read_u32(cc_other + 4) as usize;
    write_u8(cc_other + 0xA1, flags | 2);
    if let Some(under) = comes_from_above(cc_self, owner) {
        // The collider's height is still in f1 here.
        platform::guest_fn!(method(this, 0x60, 0x224), fn(u32, f32) -> u32)(this as u32, under);
        call2(method(this, 0x60, 0x258), this as u32, owner as u32);
        call2(0x8009_6D00, this as u32, owner as u32);
        set_player_timer(this, owner, 10);
    } else {
        bump_player(this, owner);
    }
}

/// Updates the body, then places each segment's part by its distance along the path.
///
/// # Original (untabled)
/// - Address: `0x80A10C50` (`d_enemiesNP`), 280 bytes.
pub unsafe fn update_segments_80a10c50(this: usize) {
    call2(method(this, 0x544, 0x2C), (this + 1348) as u32, 0);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x5C4, x);
    write_f32(this + 0x5C8, y);
    write_f32(this + 0x5CC, z);
    call1(platform::rel(0x80A1_0410u32) as usize, this as u32);
    let mut speed = platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)((this + 232) as u32);
    let minimum = read_f32(platform::rel(0x80B2_AD94usize));
    if speed < minimum {
        speed = minimum;
    }
    let mut segment = read_u32(this + 0x77C) as usize;
    let mut total = 0u32;
    let mut index = 0i32;
    while index < read_i32(this + 0x540) {
        let distance = platform::guest_fn!(0x800B_70D0usize, fn(u32) -> f32)(segment as u32);
        let ratio = div(distance, speed);
        let path = read_u32(this + 0x92C);
        let place = method(segment, 0, 0x2C);
        total = total.wrapping_add(fctiwz(ratio));
        call2(place, segment as u32, path.wrapping_add(total.wrapping_mul(28)));
        segment = read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Runs `0x8007F950` on the four 228-byte records while `+0x9A0` is set.
///
/// # Original (untabled)
/// - Address: `0x80A11C50` (`d_enemiesNP`), 92 bytes.
pub unsafe fn update_records_80a11c50(this: usize) -> u32 {
    if read_u32(this + 0x9A0) != 0 {
        for index in 0..4usize {
            call1(0x8007_F950, (this + 1416 + index * 228) as u32);
        }
    }
    1
}

/// Press-and-return movement driven by the state at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80A18AE0` (`d_enemiesNP`), 312 bytes.
pub unsafe fn move_step_80a18ae0(this: usize) {
    let data = platform::rel(0x80B2_B438usize);
    if call1(platform::rel(0x80A1_8880u32) as usize, this as u32) != 0 {
        change_state(this, platform::rel(0x80B6_F514u32));
        return;
    }
    match read_u32(this + 0x360) {
        1 => {
            call1(platform::rel(0x80A1_8730u32) as usize, this as u32);
            let y = read_f32(this + 0xB0);
            let step = read_f32(this + 0x10C);
            let home = read_f32(this + 0x5E8);
            let depth = read_f32(data + 0x7C);
            let next = sub(y, step);
            let bottom = sub(home, depth);
            write_f32(this + 0xB0, next);
            if next < bottom {
                let speed = read_f32(data + 0x60);
                write_u16(this + 0x500, 60);
                write_f32(this + 0x10C, speed);
                write_f32(this + 0xB0, bottom);
                write_u32(this + 0x360, 2);
            }
        }
        2 => {
            if read_u16(this + 0x500) == 0 {
                write_u32(this + 0x360, 3);
            }
        }
        3 => {
            call1(platform::rel(0x80A1_8730u32) as usize, this as u32);
            let y = read_f32(this + 0xB0);
            let step = read_f32(this + 0x10C);
            let home = read_f32(this + 0x5E8);
            let depth = read_f32(data + 0x80);
            let next = sub(y, step);
            let top = sub(home, depth);
            write_f32(this + 0xB0, next);
            if next <= top {
                write_f32(this + 0xB0, top);
                change_state(this, platform::rel(0x80B6_F494u32));
            }
        }
        _ => {}
    }
}

/// Rises and deletes itself once past the line at `+0x3C` of the object at `0x80429E00`.
///
/// # Original (untabled)
/// - Address: `0x80A18E90` (`d_enemiesNP`), 56 bytes.
pub unsafe fn rise_and_delete_80a18e90(this: usize) {
    let y = read_f32(this + 0xB0);
    let next = add(y, read_f32(platform::rel(0x80B2_B448usize)));
    write_f32(this + 0xB0, next);
    let bounds = read_u32(0x8042_9E00) as usize;
    if next >= read_f32(bounds + 0x3C) {
        call1(0x8016_2510, this as u32);
    }
}

/// Creation: decodes the settings word, sets up colliders and picks the first state.
///
/// # Original (untabled)
/// - Address: `0x80A1C160` (`d_enemiesNP`), 1124 bytes.
pub unsafe fn create_80a1c160(this: usize) -> u32 {
    let data = platform::rel(0x80B2_B5B0usize);
    move_to_current_heap(this, 0x6BC, 1724);
    let heap = call2(0x8007_8520, read_u32(this + 0x6BC), 0);
    call2(0x8001_4820, heap, (this + 1688) as u32);

    let param = read_u32(this + 4);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let f5 = read_f32(data + 0xC);
    let f6 = read_f32(data + 8);
    let f3 = read_f32(data + 0x14);
    let f4 = read_f32(data + 0x10);
    write_u16(this + 0x364, 8);
    write_f32(this + 0x7E0, x);
    write_f32(this + 0x7E4, y);
    write_f32(this + 0x7E8, z);
    write_u32(this + 0x800, param & 0x1F);
    write_u32(this + 0x804, (param >> 5) & 7);
    write_u32(this + 0x808, (param >> 8) & 3);
    write_u8(this + 0x348, ((param >> 31) & 1) as u8);
    write_u32(this + 0x7FC, param & 0x8000);
    write_u8(this + 0x824, ((param >> 18) & 3) as u8);
    write_u8(this + 0x666, ((param >> 24) & 3) as u8);
    write_f32(this + 0x320, f6);
    write_f32(this + 0x324, f5);
    write_f32(this + 0x318, f4);
    write_f32(this + 0x31C, f3);
    write_u32(this + 0x134, 1);
    let mode = call2(0x800D_87B0, read_u32(0x8042_A000), 0);
    write_u8(this + 0x820, mode as u8);
    let player = (param >> 16) & 3;
    write_u8(this + 0x823, player as u8);
    write_u8(this + 0x38D, player as u8);
    if (param >> 23) & 1 != 0 {
        write_u32(this + 0x804, 8);
    }

    let target = call1(0x8005_F900, u32::from(read_u8(this + 0x823))) as usize;
    let gap = sub(read_f32(target + 0xAC), read_f32(this + 0xAC));
    let range = read_f32(data + 0x64);
    write_u8(this + 0x81D, 1);
    if gap >= range {
        write_u8(this + 0x81D, 0);
    }
    call5(0x8006_D090, (this + 492) as u32, this as u32, 0, (data + 36) as u32, 0);

    let kind = read_u32(this + 0x804);
    let y = read_f32(this + 0xB0);
    let owner = read_u8(this + 0x823);
    let item = read_u16(data + 80 + (kind << 1) as usize);
    let x = read_f32(this + 0xAC);
    write_u8(this + 0x284, owner);
    write_u16(this + 0x6A0, item);
    write_f32(this + 0x6A4, x);
    write_f32(this + 0x6A8, -y);
    call2(0x8001_4660, (this + 1688) as u32, 0);

    let y = read_f32(this + 0xB0);
    let down = read_f32(data + 0x68);
    let x = read_f32(this + 0xAC);
    let y = sub(y, down);
    let right = read_f32(data + 0x64);
    write_u8(this + 0x81F, 2);
    let x = add(x, right);
    write_f32(this + 0xB0, y);
    write_f32(this + 0xAC, x);
    write_f32(this + 0x630, y);
    write_u16(this + 0x816, 0);
    write_u16(this + 0x80C, 0);
    write_u16(this + 0x812, 0);
    write_u8(this + 0x81C, 0);
    platform::guest_fn!(0x8002_1690usize, fn(u32, f32))(this as u32, y);

    let action = read_u32(this + 0x800);
    write_u8(this + 0x67F, 1);
    write_u8(this + 0x822, 0);
    write_u32(this + 0x648, 0);
    if action == 2 || action == 4 {
        call2(platform::rel(0x80A1_C8F0u32) as usize, this as u32, 0);
        let action = read_u32(this + 0x800);
        write_u8(this + 0x822, 1);
        if action != 2 {
            write_u16(this + 0x500, 8);
        }
    } else if action == 0x1A {
        write_u16(this + 0x80C, 5);
        write_u32(this + 0x800, 15);
    } else if action == 0x15 {
        let owner = read_u8(this + 0x823) as i8;
        if call2(0x8002_2180, this as u32, owner as i32 as u32) != 0 {
            call2(platform::rel(0x80A1_C8F0u32) as usize, this as u32, 0);
        } else {
            write_u32(this + 0x800, 8);
        }
    }

    let action = read_u32(this + 0x800);
    let solid = read_u8(data + 48 + action as usize) != 0 && read_u8(this + 0x824) == 3;
    if solid {
        call5(0x8006_D090, (this + 492) as u32, this as u32, (data + 24) as u32, 0, 0);
        change_state(this, 0x8035_2A74);
    } else if read_u32(this + 0x808) == 1 {
        change_state(this, platform::rel(0x80B6_F698u32));
    } else {
        change_state(this, 0x8035_2A34);
    }

    let layout = read_u8(this + 0x824);
    let scale = read_f32(data + 0x6C);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    if layout == 3 {
        write_u8(this + 0x689, 1);
        write_u8(this + 0x68A, 1);
    }
    let sx = read_f32(this + 0xDC);
    let sy = read_f32(this + 0xE0);
    let sz = read_f32(this + 0xE4);
    let top = read_f32(data + 0x70);
    let bottom = read_f32(data + 0x68);
    let left = read_f32(data + 0x64);
    let right = read_f32(data + 0x74);
    write_f32(this + 0x7D4, sx);
    let layer = read_u8(this + 0x38F);
    write_f32(this + 0x7D8, sy);
    write_f32(this + 0x7DC, sz);
    write_u32(this + 0x7B8, 0x8002_0D60);
    write_u32(this + 0x7BC, 0x8002_0EA0);
    write_u32(this + 0x7C0, 0);
    write_f32(this + 0x7A8, top);
    write_f32(this + 0x7AC, bottom);
    write_f32(this + 0x7B0, left);
    write_f32(this + 0x7B4, right);
    call6(0x8007_FB10, (this + 1732) as u32, this as u32, (this + 1960) as u32, 3, u32::from(layer), (this + 2004) as u32);
    write_u8(this + 0x7A1, 3);
    write_u32(this + 0x794, 608);
    write_u32(this + 0x710, 0x8002_1180);
    write_u32(this + 0x714, 0x8002_1170);
    write_u32(this + 0x718, 0x8002_11A0);
    call1(0x8007_F900, (this + 1732) as u32);
    1
}

/// Creation: reads the settings word, sets up sensors and chooses the landing or walking state.
///
/// # Original (untabled)
/// - Address: `0x80A1DBD0` (`d_enemiesNP`), 952 bytes.
pub unsafe fn create_80a1dbd0(this: usize) -> u32 {
    let data = platform::rel(0x80B2_B6C8usize);
    let states = platform::rel(0x80B6_F6C8u32);
    let profile = read_u16(this + 8);
    write_u32(this + 0x704, 0);
    if profile == 0x215 {
        write_u32(this + 0x704, 2);
    }
    let param = read_u32(this + 4);
    let zero = read_f32(data + 8);
    let variant = read_u32(this + 0x704);
    let low = (param >> 12) & 0xF;
    let high = (param >> 10) & 0x3C;
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    write_u32(this + 0x708, variant);
    write_f32(this + 0xB4, zero);
    write_f32(this + 0x6EC, x);
    write_f32(this + 0x6F0, y);
    write_f32(this + 0x6F4, zero);
    write_f32(this + 0x700, zero);
    write_u32(this + 0x71C, 0);
    write_u8(this + 0x728, param as u8);
    write_u32(this + 0x70C, (param >> 8) & 0xF);
    write_u16(this + 0x716, high.wrapping_sub(low) as u16);
    write_u8(this + 0x718, ((param >> 16) & 0xF) as u8);
    let game = read_u32(0x8042_A1C8) as usize;
    let table = read_u32(0x8042_9FC8);
    let area = u32::from(read_u8(game + 0x120E));
    let check = call3(0x800D_0520, table, (this + 1772) as u32, area);
    if check == 1 {
        write_u32(this + 0x704, 3);
    } else if check == 2 {
        write_u32(this + 0x70C, 1);
    } else if check.wrapping_sub(3) <= 2 {
        return 2;
    }

    let scale = read_f32(data + 0xC);
    let d0 = read_f32(data + 0x10);
    let d4 = read_f32(data + 0x14);
    write_f32(this + 0xDC, scale);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0xD0, d0);
    write_f32(this + 0xD4, d4);
    platform::guest_fn!(0x8002_1690usize, fn(u32, f32))(this as u32, y);
    call1(0x8002_1740, this as u32);

    let variant = read_u32(this + 0x704);
    let f4 = read_f32(data + 0xC);
    let f3 = read_f32(data + 0x18);
    let f2 = read_f32(data + 0x1C);
    let f1 = read_f32(data + 0x20);
    let f0 = read_f32(data + 0x10);
    write_f32(this + 0x6E0, f4);
    write_f32(this + 0x6E4, f4);
    write_f32(this + 0x6E8, f4);
    write_f32(this + 0x6C4, f3);
    write_f32(this + 0x6C8, f2);
    write_f32(this + 0x6CC, f1);
    write_f32(this + 0x6D0, f0);
    if variant == 3 {
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x6DC, 0x8002_1100);
    } else {
        write_u32(this + 0x6D4, 0x8002_0BF0);
        write_u32(this + 0x6D8, 0x8002_0E70);
        write_u32(this + 0x6DC, 0x8002_1010);
    }
    let layer = u32::from(read_u8(this + 0x38F));
    call6(0x8007_FB10, (this + 1332) as u32, this as u32, (this + 1732) as u32, 3, layer, (this + 1760) as u32);
    let variant = read_u32(this + 0x704);
    let flags: u32 = if variant == 2 && read_u32(this + 0x70C) == 0 {
        224
    } else if variant == 3 {
        96
    } else {
        608
    };
    write_u32(this + 0x604, flags | 1);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call1(0x8007_F900, (this + 1332) as u32);

    move_to_current_heap(this, 0x6BC, 1724);
    let heap = call2(0x8007_8520, read_u32(this + 0x6BC), 0);
    call2(0x8001_4820, heap, (this + 1688) as u32);

    let f2 = read_f32(data + 0x1C);
    let y = read_f32(this + 0xB0);
    let shadow = read_f32(data + 0x24);
    let up = add(f2, y);
    let variant = read_u32(this + 0x704);
    let turn = i32::from(read_u16(this + 0x716) as i16);
    let x = read_f32(this + 0xAC);
    let left = read_f32(data + 0x14);
    let item = read_u16(data + (variant << 1) as usize);
    let x = sub(x, left);
    let z = read_f32(this + 0xB4);
    write_u16(this + 0x6A0, item);
    write_f32(this + 0x6A4, x);
    write_f32(this + 0x6A8, -up);
    write_f32(this + 0x6AC, z);
    write_f32(this + 0x318, shadow);
    write_f32(this + 0x31C, shadow);
    if turn != 0 {
        let flip = read_u8(this + 0x718);
        let angle = turn.wrapping_mul(182);
        write_u16(this + 0x104, angle as u16);
        if flip == 0 {
            write_u16(this + 0x104, (-i32::from(angle as i16)) as u16);
        }
        call1(platform::rel(0x80A1_E100u32) as usize, this as u32);
        change_state(this, states.wrapping_add(144));
        return 1;
    }
    let target = call1(platform::rel(0x80A1_E7E0u32) as usize, this as u32);
    if target == 0 {
        change_state(this, states.wrapping_add(16));
    } else {
        call2(platform::rel(0x80A1_E880u32) as usize, this as u32, target);
        call1(platform::rel(0x80A1_E990u32) as usize, this as u32);
        call1(platform::rel(0x80A1_E100u32) as usize, this as u32);
        change_state(this, states.wrapping_add(80));
    }
    1
}

/// Shrinks the scale toward its floor and counts `+0x7AC` down before `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80A1FC10` (`d_enemiesNP`), 100 bytes.
pub unsafe fn shrink_step_80a1fc10(this: usize) {
    let scale = read_f32(this + 0xDC);
    let step = read_f32(platform::rel(0x80B2_B718usize));
    let minimum = read_f32(platform::rel(0x80B2_B6FCusize));
    let next = sub(scale, step);
    write_f32(this + 0xDC, next);
    if next <= minimum {
        write_f32(this + 0xDC, minimum);
    }
    let timer = read_u32(this + 0x7AC);
    let scale = read_f32(this + 0xDC);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    if timer != 0 {
        write_u32(this + 0x7AC, timer.wrapping_sub(1));
    }
    if read_u32(this + 0x7AC) == 0 {
        call2(0x8006_4D10, this as u32, 1);
    }
}

/// Creation: sets up sensors, decides whether the content is available and picks the state.
///
/// # Original (untabled)
/// - Address: `0x80A20230` (`d_enemiesNP`), 1044 bytes.
pub unsafe fn create_80a20230(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_B720usize);
    let profile = read_u16(this + 8);
    write_u32(this + 0x6FC, 0);
    if profile == 0x234 {
        write_u32(this + 0x6FC, 2);
    }
    let f1 = read_f32(data + 0x2C);
    let f0 = read_f32(data + 0x30);
    let zero = read_f32(data + 0x28);
    let variant = read_u32(this + 0x6FC);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    write_u32(this + 0x700, variant);
    write_f32(this + 0xB4, zero);
    write_f32(this + 0x6EC, x);
    write_f32(this + 0x6F0, y);
    write_f32(this + 0x6F4, zero);
    write_f32(this + 0x618, f1);
    write_f32(this + 0x61C, f1);
    write_f32(this + 0x620, f1);
    write_f32(this + 0xDC, f0);
    write_f32(this + 0xE0, f0);
    write_f32(this + 0xE4, f0);
    let game = read_u32(0x8042_A1C8) as usize;
    let table = read_u32(0x8042_9FC8);
    let area = u32::from(read_u8(game + 0x120E));
    let check = call3(0x800D_0520, table, (this + 1772) as u32, area);
    if check.wrapping_sub(1) <= 1 {
        write_u32(this + 0x6FC, 3);
    } else if check.wrapping_sub(3) <= 2 {
        return 2;
    } else {
        let object = read_u32(0x8042_9F7C) as usize;
        if read_u8(object + 0x24) != 0 {
            write_u32(this + 0x6FC, 3);
        }
    }

    let y = read_f32(this + 0xB0);
    platform::guest_fn!(0x8002_1690usize, fn(u32, f32))(this as u32, y);
    let param = read_u32(this + 4);
    let content = read_u32(data + 24 + ((param << 2) & 4) as usize);
    write_u32(this + 0x6F8, content);
    let mut players = call1(0x8005_FFB0, (data + 24) as u32);
    if players == 0 {
        players = 1;
    }
    if players.wrapping_sub(1) != 0 {
        write_u32(this + 0x6F8, 0);
    }
    if read_u8(data + 4) == 0 {
        let game = read_u32(0x8042_A1C8) as usize;
        let world = u32::from(read_u8(game + 0x120C));
        let course = u32::from(read_u8(game + 0x120D));
        if world >= 10 || course >= 0x2A {
            write_u32(this + 0x6F8, 0);
        } else if call2(0x800F_D030, world, course) == 0 {
            write_u32(this + 0x6F8, 0);
        }
        if call1(platform::rel(0x80A2_0770u32) as usize, this as u32) != 0 {
            write_u32(this + 0x6F8, 0);
        }
        if read_u32(0x8031_5B98) != 0 {
            write_u32(this + 0x6F8, 0);
        }
    }

    let variant = read_u32(this + 0x6FC);
    let f6 = read_f32(this + 0xDC);
    let f5 = read_f32(this + 0xE0);
    let f4 = read_f32(this + 0xE4);
    let f3 = read_f32(data + 0x34);
    let f2 = read_f32(data + 0x38);
    let f1 = read_f32(data + 0x3C);
    let f0 = read_f32(data + 0x2C);
    write_f32(this + 0x6E0, f6);
    write_f32(this + 0x6E4, f5);
    write_f32(this + 0x6E8, f4);
    write_f32(this + 0x6C4, f3);
    write_f32(this + 0x6C8, f2);
    write_f32(this + 0x6CC, f1);
    write_f32(this + 0x6D0, f0);
    if variant == 3 {
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x6DC, 0);
    } else {
        write_u32(this + 0x6D4, 0x8002_0BF0);
        write_u32(this + 0x6D8, 0x8002_0E70);
        write_u32(this + 0x6DC, 0x8002_10F0);
    }
    write_u32(this + 0x690, 3);
    let layer = u32::from(read_u8(this + 0x38F));
    call6(0x8007_FB10, (this + 1332) as u32, this as u32, (this + 1732) as u32, 3, layer, (this + 1760) as u32);
    let variant = read_u32(this + 0x6FC);
    let flags: u32 = if variant == 2 && read_u32(this + 0x6F8) == 0 {
        224
    } else if variant == 3 {
        96
    } else {
        608
    };
    write_u32(this + 0x604, flags);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call1(0x8007_F900, (this + 1332) as u32);

    move_to_current_heap(this, 0x6BC, 1724);
    let heap = call2(0x8007_8520, read_u32(this + 0x6BC), 0);
    call2(0x8001_4820, heap, (this + 1688) as u32);

    let f1 = read_f32(data + 0x38);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    let up = add(f1, y);
    let f0 = read_f32(data + 0x3C);
    let variant = read_u32(this + 0x6FC);
    let x_left = sub(x, f0);
    let pad = read_f32(data + 0x40);
    let a = read_f32(0x8042_BB0C);
    let b = read_f32(0x8042_BB08);
    let low = add(pad, a);
    let item = read_u16(data + 32 + (variant << 1) as usize);
    let high = add(pad, b);
    let z = read_f32(this + 0xB4);
    let f7 = read_f32(data + 0xC);
    let f8 = read_f32(data + 8);
    let f5 = read_f32(data + 0x14);
    let f6 = read_f32(data + 0x10);
    write_u16(this + 0x6A0, item);
    write_f32(this + 0x6A4, x_left);
    write_f32(this + 0x6A8, -up);
    write_f32(this + 0x6AC, z);
    write_f32(this + 0x320, f8);
    write_f32(this + 0x324, f7);
    write_f32(this + 0x318, f6);
    write_f32(this + 0x31C, f5);
    write_f32(stack, low);
    write_f32(stack + 4, low);
    write_f32(stack + 8, high);
    write_f32(stack + 12, high);
    write_f32(this + 0x338, low);
    write_f32(this + 0x33C, low);
    write_f32(this + 0x340, high);
    write_f32(this + 0x344, high);
    if variant == 3 {
        change_state(this, platform::rel(0x80B6_F8A8u32));
    } else {
        change_state(this, platform::rel(0x80B6_F868u32));
    }
    1
}

/// Creation: decodes the settings word, picks the content and sets up sensors.
///
/// # Original (untabled)
/// - Address: `0x80A22200` (`d_enemiesNP`), 496 bytes.
pub unsafe fn create_80a22200(this: usize) -> u32 {
    let data = platform::rel(0x80B2_B7A8usize);
    let param = read_u32(this + 4);
    let x = read_f32(this + 0xAC);
    let choice = param & 0xF;
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x7CC, x);
    write_f32(this + 0x7D0, y);
    write_f32(this + 0x7D4, z);
    write_f32(this + 0x7C0, x);
    write_f32(this + 0x7C4, y);
    write_f32(this + 0x7C8, z);
    write_u32(this + 0x7FC, (param >> 4) & 0x00FF_FFFF);
    write_u32(this + 0x7EC, param >> 28);
    if choice == 1 {
        write_u32(this + 0x7F8, 10);
    } else if choice == 2 {
        write_u32(this + 0x7F8, 0);
    } else if choice == 0 {
        let roll = call1(0x800B_2EE0, 101) as i32;
        if roll <= 2 {
            write_u32(this + 0x7F8, 10);
        } else if roll <= 22 {
            write_u32(this + 0x7F8, 1);
        } else {
            write_u32(this + 0x7F8, 0);
        }
    } else {
        write_u32(this + 0x7F8, 0);
        write_u32(this + 0x800, 1);
    }
    call1(platform::rel(0x80A2_2820u32) as usize, this as u32);
    let scale = read_f32(data + 8);
    write_f32(this + 0xDC, scale);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    platform::guest_fn!(0x8002_1690usize, fn(u32, f32))(this as u32, y);
    if read_u32(this + 0x7F8) == 10 {
        write_u8(this + 0x68B, 1);
    }

    let f2 = read_f32(data + 8);
    let f3 = read_f32(data + 0xC);
    let f1 = read_f32(data + 0x10);
    let f0 = read_f32(data + 0x14);
    write_f32(this + 0x318, f3);
    let layer = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0x31C, f3);
    write_f32(this + 0x7B4, f2);
    write_f32(this + 0x7B8, f2);
    write_f32(this + 0x7BC, f2);
    write_f32(this + 0x798, f1);
    write_f32(this + 0x79C, f0);
    write_f32(this + 0x7A0, f0);
    write_f32(this + 0x7A4, f1);
    write_u32(this + 0x7A8, 0x8002_0BF0);
    write_u32(this + 0x7AC, 0x8002_0E70);
    write_u32(this + 0x7B0, 0x8002_1010);
    call6(0x8007_FB10, (this + 1332) as u32, this as u32, (this + 1944) as u32, 3, layer, (this + 1972) as u32);
    write_u32(this + 0x604, 608);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call1(0x8007_F900, (this + 1332) as u32);
    change_state(this, platform::rel(0x80B6_F928u32));
    1
}

/// Creation: decodes the settings word, honours the collected flag and picks the first state.
///
/// # Original (untabled)
/// - Address: `0x80A25240` (`d_enemiesNP`), 644 bytes.
pub unsafe fn create_80a25240(this: usize) -> u32 {
    let data = platform::rel(0x80B2_B848usize);
    let half = read_f32(data + 4);
    let x = read_f32(this + 0xAC);
    let param = read_u32(this + 4);
    let y = read_f32(this + 0xB0);
    let right = add(x, half);
    let old_x = read_f32(this + 0xAC);
    let kind = (param >> 16) & 0xF;
    let old_y = read_f32(this + 0xB0);
    let down = sub(y, half);
    let old_z = read_f32(this + 0xB4);
    let special = (param >> 8) & 1;
    write_f32(this + 0x6E8, old_x);
    write_f32(this + 0x6EC, old_y);
    write_f32(this + 0x6F0, old_z);
    write_f32(this + 0xAC, right);
    write_f32(this + 0xB0, down);
    write_u32(this + 0x938, param & 0xF);
    write_u8(this + 0x93E, ((param >> 12) & 0xF) as u8);
    if kind == 0 {
        let flag = u32::from(read_u8(0x8042_9D28));
        let tile_x = fctiwz(old_x);
        let camera = read_u32(0x8042_9DD0);
        let tile_y = fctiwz(-old_y);
        if call4(0x8007_7810, camera, tile_x & 0xFFFF, tile_y & 0xFFFF, flag) != 0 {
            let bits = read_u32(0x8042_9D14) as usize;
            write_u8(bits, read_u8(bits) | 1);
            return 2;
        }
    }
    if read_u8(0x8042_9D28) != 0 {
        write_f32(this + 0xB4, read_f32(data + 8));
    } else {
        write_f32(this + 0xB4, read_f32(data + 0xC));
    }
    if special != 0 {
        let z = read_f32(data + 8);
        write_f32(this + 0xB4, z);
        write_f32(this + 0x6F0, z);
    }
    let scale = read_f32(data + 0x10);
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    if kind == 0 {
        move_to_current_heap(this, 0x930, 2352);
        let heap = call2(0x8007_8520, read_u32(this + 0x930), 0);
        call2(0x8001_4820, heap, (this + 1688) as u32);
        let y = read_f32(this + 0x6EC);
        write_u16(this + 0x6A0, 0);
        let x = read_f32(this + 0x6E8);
        let z = read_f32(this + 0xB4);
        platform::guest_fn!(0x8001_46B0usize, fn(u32, f32, f32, f32))((this + 1688) as u32, x, -y, z);
        let item = if special != 0 { u32::from(read_u8(0x8042_BB18 + special as usize)) } else { 1 };
        call2(0x8002_7310, this as u32, item);
        let f0 = read_f32(data + 0x18);
        let f2 = read_f32(data + 0x14);
        let f1 = read_f32(data + 4);
        write_u32(this + 0x6D0, 0);
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x574, 0);
        write_u32(this + 0x578, 0);
        write_u32(this + 0x57C, 0);
        write_u32(this + 0x600, 7);
        write_f32(this + 0x320, f2);
        write_f32(this + 0x324, f1);
        write_f32(this + 0x318, f0);
        write_f32(this + 0x31C, f0);
        change_state(this, platform::rel(0x80B6_FAA8u32));
    } else {
        call1(platform::rel(0x80A2_5730u32) as usize, this as u32);
        change_state(this, platform::rel(0x80B6_FAE8u32));
    }
    1
}

/// On deletion: makes any player carrying it let go and returns its place in the count.
///
/// # Original (untabled)
/// - Address: `0x80A26970` (`d_enemiesNP`), 184 bytes.
pub unsafe fn pre_delete_80a26970(this: usize) -> u32 {
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index) as usize;
        if player != 0 && call1(0x8016_2D00, read_u32(player + 0x2A78)) == this as u32 {
            call2(0x8012_E510, player as u32, this as u32);
        }
    }
    let param = read_u32(this + 4);
    if (param >> 28) & 3 != 2 {
        let counter = read_u32(0x8042_9F10) as usize;
        write_u32(counter + 0x14C, read_u32(counter + 0x14C).wrapping_sub(1));
        let counter = read_u32(0x8042_9F10) as usize;
        if read_i32(counter + 0x14C) < 0 {
            write_u32(counter + 0x14C, 0);
        }
    }
    1
}

/// Takes the hit: marks the player's timer, spawns the sound at the actor and changes state.
unsafe fn take_hit(this: usize, player: u32, side: u32, position: usize, screen: usize) {
    write_u8(this + 0x348, side as u8);
    write_u16(this + ((player << 1) & 0x1FE) as usize + 0x504, 32);
    call2(0x8006_CED0, position as u32, this as u32);
    let voice = call1(0x8006_9530, player);
    let manager = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, screen as u32, position as u32);
    call4(0x8019_7F00, manager, 405, screen as u32, voice);
    write_u8(this + 0x38D, player as u8);
    write_u8(this + 0x284, player as u8);
    change_state(this, platform::rel(0x80B6_FC28u32));
}

/// Contact with a player, by the current state.
///
/// # Original (untabled)
/// - Address: `0x80A26D20` (`d_enemiesNP`), 1016 bytes.
pub unsafe fn player_contact_80a26d20(this: usize, cc_self: usize, cc_other: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_B868usize);
    let actor = read_u32(cc_other + 4) as usize;
    if call1(0x8016_2D00, read_u32(actor + 0x2A78)) == this as u32 {
        return;
    }
    let from_side = read_f32(cc_self + 0x50);
    let edge = read_f32(data + 0xD4);
    let side: u32 = if from_side >= edge { 0 } else { 1 };
    let number = call1(method(actor, 0x60, 0x6C), actor as u32) as usize;
    let current = method(this, 0x394, 0x28);
    let player = u32::from(read_u8(number));
    let object = call1(current, (this + 916) as u32) as usize;
    if call2(method(object, 0, 0x14), object as u32, platform::rel(0x80B6_FB68u32)) != 0 {
        if call2(0x8009_6330, this as u32, actor as u32) != 0 {
            let f2 = read_f32(data + 0xD4);
            let f1 = read_f32(data + 0x108);
            let f0 = read_f32(data + 0x10C);
            write_u32(this + 0x624, player);
            write_f32(this + 0x604, f2);
            write_f32(this + 0x608, f1);
            write_f32(this + 0x60C, f0);
            change_state(this, platform::rel(0x80B6_FBA4u32));
        } else {
            take_hit(this, player, side, stack + 28, stack + 8);
        }
    } else if is_state(this, platform::rel(0x80B6_FBE8u32)) || is_state(this, platform::rel(0x80B6_FC28u32)) {
        take_hit(this, player, side, stack + 16, stack);
    } else {
        let result = call4(0x8009_64A0, this as u32, cc_self as u32, cc_other as u32, 0);
        if result == 0 {
            if !is_state(this, platform::rel(0x80B6_FCA8u32)) && !is_state(this, platform::rel(0x80B6_FBA4u32)) {
                call3(0x8009_5C20, this as u32, cc_self as u32, cc_other as u32);
            }
        } else if result == 1 {
            write_u8(this + 0x38D, player as u8);
            write_u8(this + 0x284, player as u8);
            if is_state(this, platform::rel(0x80B6_FBA4u32)) {
                change_state(this, platform::rel(0x80B6_FC28u32));
            } else {
                call1(method(this, 0x60, 0x28C), this as u32);
            }
        } else if result == 3 {
            let timer = read_i32(this + 0x5EC);
            write_u8(this + 0x348, side as u8);
            write_u8(this + 0x38D, player as u8);
            write_u8(this + 0x284, player as u8);
            if timer < 0 {
                write_u32(this + 0x5EC, 240);
                let strength = read_f32(data + 0xD4);
                platform::guest_fn!(0x8016_62F0usize, fn(u32, u32, f32))((this + 1472) as u32, 0, strength);
            }
            call1(method(this, 0x60, 0x29C), this as u32);
            change_state(this, platform::rel(0x80B6_FBE8u32));
        }
    }
}

/// Contact with an enemy, by the other collider's attack bits and the current state.
///
/// # Original (untabled)
/// - Address: `0x80A27350` (`d_enemiesNP`), 532 bytes.
pub unsafe fn enemy_contact_80a27350(this: usize, cc_self: usize, cc_other: usize) {
    let attack = read_u16(cc_other + 0x38);
    let other = read_u32(cc_other + 4) as usize;
    if attack & 0x200 != 0 {
        write_u8(cc_self + 0xA1, read_u8(cc_self + 0xA1) | 2);
        if !is_state(this, platform::rel(0x80B6_FCE8u32)) {
            change_state(this, platform::rel(0x80B6_FCE8u32));
        }
        return;
    }
    if read_u8(cc_self + 0x2D) == 9 && attack & 0x100 != 0 {
        if call3(method(this, 0x60, 0x12C), this as u32, cc_self as u32, cc_other as u32) != 0 {
            write_u8(cc_other + 0xA1, read_u8(cc_other + 0xA1) | 2);
            write_u8(cc_self + 0xA1, read_u8(cc_self + 0xA1) | 2);
            return;
        }
    }
    if is_state(this, platform::rel(0x80B6_FBA4u32))
        && read_u32(cc_other + 0x34) & 0x200 != 0
        && read_u16(other + 8) != 0xDD
        && call3(method(this, 0x60, 0x12C), this as u32, cc_self as u32, cc_other as u32) != 0
    {
        write_u8(cc_other + 0xA1, read_u8(cc_other + 0xA1) | 2);
        return;
    }
    if is_state(this, platform::rel(0x80B6_FB28u32)) {
        let side = read_u8(this + 0x348);
        let position = read_f32(cc_self + 0x5C);
        let limit = platform::rel(0x80B2_B93Cusize);
        let turn = (side == 1 && position > read_f32(limit)) || (side == 0 && position < read_f32(limit));
        if turn {
            change_state(this, platform::rel(0x80B6_FD28u32));
        }
    } else {
        call3(0x8009_5C10, this as u32, cc_self as u32, cc_other as u32);
    }
}

/// Builds the carried-object record below or above the actor, by the current state.
///
/// # Original (untabled)
/// - Address: `0x80A27E50` (`d_enemiesNP`), 480 bytes.
pub unsafe fn create_carry_record_80a27e50(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_B868usize);
    if is_state(this, platform::rel(0x80B6_FB28u32)) || is_state(this, platform::rel(0x80B6_FD28u32)) {
        let y = read_f32(this + 0xB0);
        let drop = read_f32(data + 0x13C);
        let speed = read_f32(data + 0x140);
        let y = sub(y, drop);
        let z = read_f32(this + 0xB4);
        let x = read_f32(this + 0xAC);
        write_f32(stack + 12, x);
        write_f32(stack + 16, y);
        write_f32(stack + 20, z);
        write_f32(stack, speed);
        write_f32(stack + 4, speed);
        write_f32(stack + 8, speed);
    } else {
        let offset = read_f32(data + 0x13C);
        let z = read_f32(this + 0xB4);
        let y = read_f32(this + 0xB0);
        let z = add(offset, z);
        let a = read_f32(data + 0x140);
        let y = sub(y, offset);
        let x = read_f32(this + 0xAC);
        let b = read_f32(data + 0x138);
        write_f32(stack + 12, x);
        write_f32(stack + 16, y);
        write_f32(stack + 20, z);
        write_f32(stack, a);
        write_f32(stack + 4, a);
        write_f32(stack + 8, b);
    }
    for offset in (28..=80).step_by(4) {
        write_u32(stack + offset, 0);
    }
    write_u32(stack + 24, 0);
    let px = read_f32(stack + 12);
    let py = read_f32(stack + 16);
    let pz = read_f32(stack + 20);
    let sx = read_f32(stack);
    let sy = read_f32(stack + 4);
    let sz = read_f32(stack + 8);
    let zero = read_f32(data + 0xD4);
    write_f32(stack + 28, px);
    write_f32(stack + 32, py);
    write_f32(stack + 36, pz);
    write_f32(stack + 40, sx);
    write_f32(stack + 44, sy);
    write_f32(stack + 48, sz);
    for offset in (52..=80).step_by(4) {
        write_f32(stack + offset, zero);
    }
    let create = platform::guest_fn!(0x800B_8700usize, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let created = create((this + 1156) as u32, (stack + 24) as u32, 1, pz, py, px, sz, sy, sx);
    call4(0x802D_CA98, (stack + 24) as u32, platform::rel(0x80A0_B5A0u32), 60, 1);
    created
}

/// Creation on top of `0x806B5180`: builds the shared six-entry list once and resets fields.
///
/// # Original (untabled)
/// - Address: `0x80A2BE40` (`d_enemiesNP`), 380 bytes.
pub unsafe fn create_80a2be40(this: usize) -> u32 {
    let data = platform::rel(0x80B2_BB40usize);
    let result = call1(platform::rel(0x806B_5180u32) as usize, this as u32);
    let list = platform::rel(0x80B6_FEA4usize);
    if read_u32(list + 0x18) == 0 {
        let mut entry = platform::rel(0x80B6_FED0usize);
        let c = read_f32(data + 0x38);
        let e = read_f32(data + 0x3C);
        let v = [
            (0x24, c),
            (0x4C, read_f32(data + 0x40)),
            (0x74, read_f32(data + 0x44)),
            (0x9C, read_f32(data + 0x48)),
            (0xC4, read_f32(data + 0x4C)),
            (0xEC, read_f32(data + 0x50)),
            (0xC, e),
            (0x10, e),
            (0x14, c),
            (0x34, read_f32(data + 0x54)),
            (0x38, read_f32(data + 0x58)),
            (0x3C, c),
            (0x5C, read_f32(data + 0x5C)),
            (0x60, read_f32(data + 0x60)),
            (0x64, c),
            (0x84, read_f32(data + 0x64)),
            (0x88, read_f32(data + 0x68)),
            (0x8C, c),
            (0xAC, read_f32(data + 0x6C)),
            (0xB0, read_f32(data + 0x70)),
            (0xB4, c),
            (0xD4, e),
            (0xD8, e),
            (0xDC, c),
        ];
        for (offset, value) in v {
            write_f32(entry + offset, value);
        }
        for _ in 0..6 {
            call2(0x802B_E800, (list + 12) as u32, entry as u32);
            let count = read_u32(list + 0x18);
            entry += 40;
            write_u32(list + 0x18, count.wrapping_add(1));
        }
    }
    let f1 = read_f32(data + 0x38);
    let f2 = read_f32(data + 0x50);
    platform::guest_fn!(0x800E_81A0usize, fn(u32, f32, f32))((this + 1756) as u32, f1, f2);
    call1(method(this, 0x60, 0x280), this as u32);
    let value = read_f32(data + 0x38);
    write_u8(this + 0x6F7, 0);
    write_u32(this + 0x6F8, 1);
    write_f32(this + 0x6FC, value);
    write_u32(this + 0x700, 0);
    result
}

/// Calls the float-returning virtual method in `slot` of the table at `+0x60`.
unsafe fn virtual_f32(this: usize, slot: usize) -> f32 {
    let target = method(this, 0x60, slot);
    platform::guest_fn!(target, fn(u32) -> f32)(this as u32)
}

/// Movement by the state at `+0x360`: flying, rising and falling.
///
/// # Original (untabled)
/// - Address: `0x80A2C400` (`d_enemiesNP`), 1352 bytes.
pub unsafe fn move_80a2c400(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_BB40usize);

    let side = read_u8(this + 0x348);
    let entry = i32::from(read_u8(0x8042_C1A0 + side as usize) as i8);
    let target = (-(entry << 12)) as i16;
    call3(0x8015_F4F0, (this + 258) as u32, target as i32 as u32, 256);

    match read_u32(this + 0x360) {
        0 => {
            call1(0x8006_CDE0, this as u32);
            call1(0x8009_55F0, this as u32);
            let angle = call1(method(this, 0x60, 0x2A4), this as u32);
            let turned = i32::from(read_u16(this + 0x6D4) as i16);
            let diff = i32::from(angle as i16).wrapping_sub(turned);
            let bias = read_f64(data + 0x78);
            let zero = read_f32(data + 0x38);
            let value = fsubs(int_double(diff as u32 ^ 0x8000_0000), bias);
            let sign = if value > zero { read_f32(data + 0x3C) } else { read_f32(data + 0x90) };
            let angle = call1(method(this, 0x60, 0x2A4), this as u32);
            let step = fctiwz(mul(read_f32(data + 0x94), sign)) as i16;
            call3(0x8015_F340, (this + 1748) as u32, angle as i16 as i32 as u32, step as i32 as u32);
            let yaw = read_u16(this + 0x104);
            let turned = read_u16(this + 0x6D4);
            write_u16(this + 0x104, yaw.wrapping_add(turned));

            let mut wall = false;
            if call1(0x8007_2BC0, (this + 492) as u32) != 0 {
                let speed = read_f32(this + 0xEC);
                wall = speed <= read_f32(data + 0x38);
            }
            if wall || (read_u8(this + 0x6F7) != 0 && read_u32(this + 0x6F8) == 1) {
                write_u8(this + 0x6F7, 0);
                let z = read_f32(this + 0xB4);
                let y = read_f32(this + 0xB0);
                let x = read_f32(this + 0xAC);
                write_f32(stack + 36, x);
                write_f32(stack + 40, y);
                write_f32(stack + 44, z);
                let height = virtual_f32(this, 0x288);
                let top = read_f32(stack + 40);
                write_f32(stack + 40, sub(top, height));
                let layer = u32::from(read_u8(this + 0x38F));
                call5(0x8007_57B0, (stack + 36) as u32, (this + 1732) as u32, layer, 1, 0xFFFF_FFFF);
                call2(platform::rel(0x806B_4ED0u32) as usize, this as u32, 1);
                if read_u32(this + 0x700) == 0 {
                    call1(platform::rel(0x80A2_C100u32) as usize, this as u32);
                    call1(platform::rel(0x806B_4F90u32) as usize, this as u32);
                    write_u32(this + 0x700, 4);
                }
                write_u32(this + 0x360, 1);
            }

            let hit = call2(0x8006_FA40, (this + 492) as u32, (this + 232) as u32) != 0;
            if hit || (read_u8(this + 0x6F7) != 0 && read_u32(this + 0x6F8) == 0) {
                write_u8(this + 0x6F7, 0);
                let z = read_f32(this + 0xB4);
                let y = read_f32(this + 0xB0);
                let x = read_f32(this + 0xAC);
                write_f32(stack + 24, x);
                let zero = read_f32(data + 0x38);
                write_f32(stack + 28, y);
                write_f32(stack + 32, z);
                let vz = read_f32(this + 0xF0);
                let vy = read_f32(this + 0xEC);
                let vx = read_f32(this + 0xE8);
                let next_z = add(z, vz);
                let next_y = add(y, vy);
                let next_x = add(x, vx);
                write_f32(stack + 20, next_z);
                write_f32(stack + 12, next_x);
                write_f32(stack + 16, next_y);
                let vx = read_f32(this + 0xE8);
                let sign = if vx > zero { read_f32(data + 0x3C) } else { read_f32(data + 0x90) };
                let width = virtual_f32(this, 0x288);
                let shift = mul(sign, width);
                let start = read_f32(stack + 24);
                write_f32(stack + 24, add(start, shift));
                let layer = u32::from(read_u8(this + 0x38F));
                call6(0x8007_5FD0, (stack + 24) as u32, (stack + 12) as u32, (this + 1788) as u32, layer, 1, 0);
                call1(platform::rel(0x80A2_C150u32) as usize, this as u32);
                let vx = read_f32(this + 0xE8);
                let side = read_u8(this + 0x348);
                write_u16(this + 0x6D4, 0);
                write_u8(this + 0x348, side ^ 1);
                write_f32(this + 0xE8, -vx);
                call2(platform::rel(0x806B_4ED0u32) as usize, this as u32, 0);
            }

            let mut floor = false;
            if call2(0x8006_EF40, (this + 492) as u32, 0) != 0 {
                let speed = read_f32(this + 0xEC);
                floor = speed >= read_f32(data + 0x38);
            }
            if floor || (read_u8(this + 0x6F7) != 0 && read_u32(this + 0x6F8) == 1) {
                write_u8(this + 0x6F7, 0);
                let z = read_f32(this + 0xB4);
                let y = read_f32(this + 0xB0);
                let x = read_f32(this + 0xAC);
                write_f32(stack, x);
                write_f32(stack + 4, y);
                write_f32(stack + 8, z);
                let height = virtual_f32(this, 0x288);
                let bottom = read_f32(stack + 4);
                write_f32(stack + 4, add(bottom, height));
                let layer = u32::from(read_u8(this + 0x38F));
                call4(0x8007_5CA0, stack as u32, (this + 1732) as u32, layer, 1);
                call2(platform::rel(0x806B_4ED0u32) as usize, this as u32, 1);
                call1(platform::rel(0x80A2_C1A0u32) as usize, this as u32);
                write_u32(this + 0x360, 3);
            }
        }
        1 => {
            call1(0x8009_55F0, this as u32);
            let turned = i32::from(read_u16(this + 0x6D4) as i16);
            let bias = read_f64(data + 0x78);
            let zero = read_f32(data + 0x38);
            let value = fsubs(int_double(turned as u32 ^ 0x8000_0000), bias);
            let sign = if value > zero { read_f32(data + 0x3C) } else { read_f32(data + 0x90) };
            let step = fctiwz(mul(read_f32(data + 0x94), -sign)) as i16;
            call3(0x8015_F340, (this + 1748) as u32, 0, step as i32 as u32);
            let yaw = read_u16(this + 0x104);
            let turned = read_u16(this + 0x6D4);
            write_u16(this + 0x104, yaw.wrapping_add(turned));
            let full = virtual_f32(this, 0x284);
            let height = virtual_f32(this, 0x288);
            let ratio = div(height, full);
            let amplitude = read_f32(this + 0xE0);
            let home = read_f32(this + 0x6C4);
            let progress = read_f32(this + 0x6DC);
            write_f32(this + 0xB0, add(home, mul(amplitude, ratio)));
            if progress >= read_f32(platform::rel(0x8082_C38Cusize)) {
                let speed = virtual_f32(this, 0x28C);
                write_f32(this + 0xEC, speed);
                write_u32(this + 0x360, 0);
            }
        }
        3 => {
            call1(0x8009_55F0, this as u32);
            let yaw = read_u16(this + 0x104);
            let turned = read_u16(this + 0x6D4);
            write_u16(this + 0x104, yaw.wrapping_add(turned));
            let full = virtual_f32(this, 0x284);
            let height = virtual_f32(this, 0x288);
            let ratio = div(height, full);
            let amplitude = read_f32(this + 0xE0);
            let home = read_f32(this + 0x6C4);
            let progress = read_f32(this + 0x6DC);
            write_f32(this + 0xB0, sub(home, mul(amplitude, ratio)));
            if progress >= read_f32(platform::rel(0x8082_C38Cusize)) {
                write_f32(this + 0xEC, read_f32(data + 0x38));
                write_u32(this + 0x360, 0);
            }
        }
        _ => {}
    }
}

/// Node callback: on the node of the matching name, sets the X rotation from the owner's angle.
///
/// # Original (untabled)
/// - Address: `0x80A2E390` (`d_enemiesNP`), 184 bytes.
pub unsafe fn node_callback_80a2e390(this: usize, node: u32, result: u32, model: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let data = call2(0x8023_B300, model, node) as usize;
    let offset = read_u32(data + 8);
    let name = if offset != 0 { (data as u32).wrapping_add(offset) } else { 0 };
    if call2(0x802E_1AB4, name, platform::rel(0x80B3_C368u32)) == 0 {
        call2(0x8024_1710, result, stack as u32);
        let owner = read_u32(this + 4) as usize;
        let angle = i32::from(read_u16(owner + 0xB68) as i16);
        let bias = read_f64(platform::rel(0x80B2_BC70usize));
        let degrees = angle.wrapping_mul(90) / 16384;
        write_f32(stack, fsubs(int_double(degrees as u32 ^ 0x8000_0000), bias));
        call2(0x8024_1AA0, result, stack as u32);
    }
}

/// Updates the shower of up to 500 particles: spawns from the players and the stage list,
/// then moves each one by its state.
///
/// # Original (untabled)
/// - Address: `0x80A2FEA0` (`d_enemiesNP`), 3600 bytes.
pub unsafe fn update_particles_80a2fea0(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 162]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_BD10usize);

    let translate = platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32));
    let distance_squared = platform::guest_fn!(0x801C_1650usize, fn(u32, u32) -> f32);
    let square_root = platform::guest_fn!(0x802B_E470usize, fn(f32) -> f32);
    let random_up_to = platform::guest_fn!(0x800B_2F10usize, fn(f32) -> f32);
    let random_around = platform::guest_fn!(0x800B_2F60usize, fn(f32) -> f32);
    let sin_index = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32);
    let cos_index = platform::guest_fn!(0x8023_7C40usize, fn(f32) -> f32);
    let ground_check = platform::guest_fn!(0x8007_5270usize, fn(u32, u32, f32, f32) -> u32);
    let smooth = platform::guest_fn!(0x8015_F140usize, fn(u32, f32, f32, f32, f32));

    let first_player = call1(0x8005_F900, 0);
    let initial = read_f32(data + 0x48);
    let game = read_u32(0x8042_A1C8) as usize;
    write_f32(stack + 0x28, initial);
    let bounds = read_u32(0x8042_9E00) as usize;
    if first_player == 0 {
        return 1;
    }

    // Each player leaves new particles behind while moving.
    let one = read_f32(data + 0x60);
    let count_scale = read_f32(data + 0x68);
    let reach = read_f32(data + 0x5C);
    let interval_scale = read_f32(data + 0x64);
    let minimum_x = read_f32(data + 0x44);
    let matrix = stack + 0xC0;
    let position = stack + 0x44;
    for index in 0..4u32 {
        let player = call1(0x8005_F900, index) as usize;
        if player == 0 {
            continue;
        }
        let slot = index as usize;
        let previous = this + slot * 12 + 0x6910;
        if call2(0x8005_6CF0, player as u32, 58) != 0
            && call2(0x8004_DB40, player as u32, 3) == 0
            && read_f32(previous) > minimum_x
        {
            let model = call1(0x8005_6E30, player as u32) as usize;
            let joint = call1(method(model, 0, 0xC), model as u32);
            let model = call1(0x8005_6E30, player as u32) as usize;
            call3(method(model, 0, 0x50), model as u32, matrix as u32, joint);
            let form = read_u32(player + 0x14D4);
            let (offset_matrix, x_offset, y_offset) = if form == 1 || form == 2 || form == 3 {
                (stack + 0x90, 0x4C, 0x50)
            } else {
                (stack + 0x60, 0x54, 0x58)
            };
            let f1 = read_f32(data + x_offset);
            let f2 = read_f32(data + y_offset);
            let f3 = read_f32(data + 0x48);
            translate(offset_matrix as u32, f1, f2, f3);
            call3(0x801C_0540, matrix as u32, offset_matrix as u32, matrix as u32);
            call2(0x8016_F130, matrix as u32, position as u32);

            let moved = square_root(distance_squared(previous as u32, (player + 172) as u32));
            let mut ratio = div(moved, reach);
            if ratio > one {
                ratio = one;
            }
            let calm = sub(one, mul(ratio, ratio));
            let mut interval = fctiwz(mul(interval_scale, calm)) as i32;
            if interval < 1 {
                interval = 1;
            }
            let mut interval = interval as u32;
            let frames = read_u32(0x8042_A200);
            if frames & 0x18 != 0 {
                interval <<= 1;
            }
            if frames & 0x7F != 0 {
                interval = ((interval as i32) >> 1) as u32;
            }
            let frames = read_u32(0x8042_A200);
            let phase = (index * 7).wrapping_add(frames);
            let quotient = frames.checked_div(interval).unwrap_or(0);
            let mut remainder = frames.wrapping_sub(quotient.wrapping_mul(interval));
            if phase & 0x20 != 0 {
                remainder = 999;
            }
            let allowed = fctiwz(mul(count_scale, sub(one, calm))) as i32;
            let mut particle = slot * 20;
            for _ in 0..20 {
                if (remainder as i32) <= allowed && read_u8(this + particle + 0x6714) == 0 {
                    let record = this + particle * 12;
                    let z = read_f32(position + 8);
                    let y = read_f32(position + 4);
                    let x = read_f32(position);
                    let mut size = read_f32(data + 0x6C);
                    write_f32(record + 0x4BBC, x);
                    write_f32(record + 0x4BC0, y);
                    write_f32(record + 0x4BC4, z);
                    let power = read_u32(player + 0x1090);
                    if power == 0 || power == 3 {
                        let z = read_f32(position + 8);
                        let y = read_f32(position + 4);
                        let x = read_f32(position);
                        write_f32(record + 0x4BBC, x);
                        size = read_f32(data + if power == 0 { 0x70 } else { 0x74 });
                        write_f32(record + 0x4BC0, y);
                        write_f32(record + 0x4BC4, z);
                    }
                    write_f32(this + particle * 8 + 0x56C, size);
                    write_f32(this + particle * 8 + 0x570, size);
                    write_u8(this + particle + 0x6714, 1);
                    break;
                }
                particle += 1;
            }
        }
        write_f32(previous, read_f32(player + 0xAC));
        write_f32(previous + 4, read_f32(player + 0xB0));
        write_f32(previous + 8, read_f32(player + 0xB4));
    }

    // Particles requested by the stage's list of 200 sources.
    let spread = read_f32(data + 0x60);
    let zero = read_f32(data + 0x48);
    let shift = read_f64(data + 0x80);
    for source in 0..200usize {
        let stage = read_u32(0x8042_9DD0) as usize;
        if read_u8(stage + source + 0x90838) == 0 {
            continue;
        }
        let mut done = false;
        let mut emitted = 0i32;
        loop {
            let stage = read_u32(0x8042_9DD0) as usize;
            if emitted >= i32::from(read_u8(stage + source + 0x90900)) {
                break;
            }
            for particle in 0..500usize {
                if read_u8(this + particle + 0x6714) != 0 {
                    continue;
                }
                let place = stage + source * 4 + 0x90000;
                let y = read_f32(place + 0x518);
                let x = read_f32(place + 0x1F8);
                let record = this + particle * 12;
                write_f32(record + 0x4BBC, x);
                write_f32(record + 0x4BC0, y);
                write_f32(record + 0x4BC4, zero);
                let stage = read_u32(0x8042_9DD0) as usize;
                let kind = read_u8(stage + source + 0x90838);
                let state = this + particle * 4 + 0x3C1C;
                let size = match kind {
                    1 => read_f32(data + 0x74),
                    2 => read_f32(data + 0x70),
                    10 | 11 => {
                        let place = stage + source * 4 + 0x90000;
                        let range = read_f32(data + 0x78);
                        let y = read_f32(place + 0x518);
                        let x = read_f32(place + 0x1F8);
                        let y = if kind == 10 { add(spread, y) } else { sub(y, spread) };
                        let x = add(x, random_around(range));
                        let size = read_f32(data + 0x7C);
                        write_f32(record + 0x4BBC, x);
                        write_f32(record + 0x4BC0, y);
                        write_f32(record + 0x4BC4, zero);
                        write_u32(state, if kind == 10 { 10 } else { 13 });
                        size
                    }
                    12 | 13 => {
                        let range = read_f32(data + 0x78);
                        let y = read_f32(stage + source * 4 + 0x90518);
                        let y = add(y, random_around(range));
                        let stage = read_u32(0x8042_9DD0) as usize;
                        let size = read_f32(data + 0x7C);
                        let x = read_f32(stage + source * 4 + 0x901F8);
                        let x = if kind == 12 { add(spread, x) } else { (f64::from(x) - shift) as f32 };
                        write_f32(record + 0x4BBC, x);
                        write_f32(record + 0x4BC0, y);
                        write_f32(record + 0x4BC4, zero);
                        write_u32(state, if kind == 12 { 16 } else { 19 });
                        size
                    }
                    _ => read_f32(data + 0x6C),
                };
                write_f32(this + particle * 8 + 0x56C, size);
                write_f32(this + particle * 8 + 0x570, size);
                write_u8(this + particle + 0x6714, 1);
                let stage = read_u32(0x8042_9DD0) as usize;
                let entry = stage + source + 0x90000;
                if emitted >= i32::from(read_u8(entry + 0x900)) - 1 {
                    write_u8(entry + 0x838, 0);
                    done = true;
                }
                break;
            }
            if done {
                break;
            }
            emitted += 1;
        }
    }

    // Move every particle by its state.
    let fade_base = read_f32(data + 0xB0);
    let sway_base = read_f32(data + 0xB4);
    let turn_base = read_f32(data + 0xB8);
    let proximity = read_f32(data + 0x68);
    let full = read_f32(data + 0x60);
    let fall_a = read_f32(data + 0x8C);
    let index_scale = read_f32(data + 0x94);
    let drift_scale = read_f32(data + 0x98);
    let turn_scale = read_f32(data + 0x9C);
    let sink_scale = read_f32(data + 0xA4);
    let sink_base = read_f32(data + 0xA0);
    let ground_margin = read_f32(data + 0xA8);
    let stretch = read_f32(data + 0x88);
    let fall_b = read_f32(data + 0xAC);
    let byte_bias = read_f64(data + 0xD0);
    let push_scale = read_f32(data + 0xC4);
    let lift_scale = read_f32(data + 0xC8);
    let below = read_f32(data + 0x6C);

    let ground = stack + 0x28;
    let point = stack + 0x50;
    for particle in 0..500usize {
        let size_at = this + particle * 8;
        let state_at = this + particle * 4 + 0x3C1C;
        let speed_at = this + particle * 4 + 0x43EC;
        let angle_at = this + particle * 2 + 0x632C;
        let record = this + particle * 12;
        let delay_at = this + particle * 4 + 0x24AC;
        let colour = this + particle * 4 + 0x2C7C;

        let width = read_f32(size_at + 0x56C);
        let state = read_u32(state_at);
        let swing = mul(width, stretch);
        let mut visibility = read_f32(data + 0x60);
        match state {
            0 | 1 => {
                if state == 0 {
                    if read_u8(this + particle + 0x6714) == 0 {
                        continue;
                    }
                    let range = read_f32(data + 0x90);
                    write_f32(speed_at, add(fall_a, random_up_to(range)));
                    let angle = call1(0x800B_2EE0, 0x10000);
                    write_u16(angle_at, angle as u16);
                    let first = read_u32(this + 0x6940).to_be_bytes();
                    for (offset, byte) in first.iter().enumerate() {
                        write_u8(colour + offset, *byte);
                    }
                    let second = read_u32(this + 0x6944).to_be_bytes();
                    for (offset, byte) in second.iter().enumerate() {
                        write_u8(this + particle * 4 + 0x344C + offset, *byte);
                    }
                    write_u32(state_at, read_u32(state_at).wrapping_add(1));
                }
                write_f32(point, read_f32(record + 0x4BBC));
                write_f32(point + 4, read_f32(record + 0x4BC0));
                write_f32(point + 8, read_f32(record + 0x4BC4));
                let angle = read_u16(angle_at) as i16 as i32;
                let sine = sin_index(mul(index_scale, f32::from(angle as u16)));
                let speed = read_f32(speed_at);
                let drift = mul(swing, mul(drift_scale, sine));
                let angle = (angle as u32).wrapping_add(fctiwz(mul(turn_scale, speed)));
                write_u16(angle_at, angle as u16);
                let speed = read_f32(speed_at);
                let y = read_f32(point + 4);
                let sway = mul(swing, speed);
                let x = read_f32(point);
                let dx = mul(drift, speed);
                let z = read_f32(point + 8);
                let x = add(x, dx);
                let dy = add(sink_base, mul(sink_scale, sway));
                write_f32(point, x);
                let y = add(y, dy);
                write_f32(point + 4, y);
                write_f32(record + 0x4BBC, x);
                write_f32(record + 0x4BC0, y);
                write_f32(record + 0x4BC4, z);

                if read_u8(game + 0x120C) == 6 && read_u8(game + 0x120D) == 1 && read_u8(game + 0x120E) == 0 {
                    let x = read_f32(point);
                    let y = read_f32(point + 4);
                    if ground_check(0, ground as u32, x, y) & 0xFF == 2 {
                        call1(0x8007_5750, (stack + 0x30) as u32);
                        let cx = read_f32(stack + 0x30);
                        let cy = read_f32(stack + 0x34);
                        let cz = read_f32(point + 8);
                        write_f32(stack + 0x38, cx);
                        write_f32(stack + 0x3C, cy);
                        write_f32(stack + 0x40, cz);
                        let gap = square_root(distance_squared((stack + 0x38) as u32, point as u32));
                        let mut near = div(proximity, gap);
                        if near > full {
                            near = full;
                        }
                        visibility = sub(full, mul(near, mul(near, near)));
                    } else {
                        write_f32(ground, read_f32(point + 4));
                    }
                } else {
                    let y = read_f32(point + 4);
                    let low = read_f32(bounds + 0x44);
                    let high = read_f32(bounds + 0x3C);
                    let above = sub(y, ground_margin);
                    let probe_y = if above > sub(high, low) { above } else { y };
                    let x = read_f32(point);
                    ground_check(0, ground as u32, x, probe_y);
                }

                let spin = (i32::from(angle as u16 as i16) << 2) as u32;
                let sine = sin_index(mul(index_scale, f32::from(spin as u16)));
                let cosine = cos_index(mul(index_scale, f32::from(spin as u16)));
                let width = read_f32(size_at + 0x56C);
                let height = read_f32(size_at + 0x570);
                let wobble_x = mul(stretch, width);
                let speed = read_f32(speed_at);
                let wobble_y = mul(stretch, height);
                let wobble_x = mul(speed, wobble_x);
                let wobble_y = mul(speed, wobble_y);
                let out_x = add(width, mul(sine, wobble_x));
                let out_y = add(height, mul(cosine, wobble_y));
                write_f32(size_at + 0x150C, mul(visibility, out_x));
                write_f32(size_at + 0x1510, mul(visibility, out_y));

                let top = read_f32(bounds + 0x3C);
                let y = read_f32(point + 4);
                if y > top || y > sub(read_f32(ground), below) {
                    write_u32(state_at, read_u32(state_at).wrapping_add(1));
                }
            }
            10 | 11 | 13 | 14 | 16 | 17 | 19 | 20 => {
                if state == 10 || state == 13 || state == 16 || state == 19 {
                    let range = read_f32(data + 0xA0);
                    write_f32(speed_at, add(fall_b, random_up_to(range)));
                    let angle = call1(0x800B_2EE0, 0x10000);
                    write_u16(angle_at, angle as u16);
                    write_u32(delay_at, 28);
                    let first = read_u32(this + 0x6940).to_be_bytes();
                    for (offset, byte) in first.iter().enumerate() {
                        write_u8(colour + offset, *byte);
                    }
                    let second = read_u32(this + 0x6944).to_be_bytes();
                    for (offset, byte) in second.iter().enumerate() {
                        write_u8(this + particle * 4 + 0x344C + offset, *byte);
                    }
                    write_u32(state_at, read_u32(state_at).wrapping_add(1));
                }
                let alpha = read_u8(colour + 3);
                let red = read_u8(colour);
                let green = read_u8(colour + 1);
                let blue = read_u8(colour + 2);
                let opacity = fsubs(int_double(u32::from(alpha)), byte_bias);
                let delay = read_i32(delay_at);
                write_f32(point, read_f32(record + 0x4BBC));
                let fade = div(opacity, fade_base);
                write_f32(point + 4, read_f32(record + 0x4BC0));
                write_f32(point + 8, read_f32(record + 0x4BC4));
                let angle = read_u16(angle_at) as i16 as i32;
                let mut faded = [red, green, blue, alpha];
                let sine = sin_index(mul(index_scale, f32::from(angle as u16)));
                let speed = read_f32(speed_at);
                let sway = mul(swing, mul(sway_base, sine));
                let turn = fctiwz(mul(turn_base, speed));
                let drift = mul(sway, speed);
                let angle = (angle as u32).wrapping_add(turn);
                write_u16(angle_at, angle as u16);
                write_f32(stack + 0x20, read_f32(speed_at));
                if delay <= 0 {
                    let f1 = read_f32(data + 0x48);
                    let f2 = read_f32(data + 0x88);
                    let f3 = read_f32(data + 0xBC);
                    let f4 = read_f32(data + 0xC0);
                    smooth((stack + 0x20) as u32, f1, f2, f3, f4);
                }
                write_f32(speed_at, read_f32(stack + 0x20));

                let state = read_u32(state_at);
                if state == 11 || state == 14 {
                    let speed = read_f32(speed_at);
                    let x = read_f32(point);
                    let push = mul(swing, speed);
                    let y = read_f32(point + 4);
                    let dx = mul(drift, speed);
                    let push = mul(push_scale, push);
                    let x = add(x, dx);
                    let y = if state == 11 { add(y, push) } else { sub(y, push) };
                    write_f32(point, x);
                    write_f32(point + 4, y);
                } else if state == 17 || state == 20 {
                    let speed = read_f32(speed_at);
                    let current = read_f32(stack + 0x20);
                    let push = mul(swing, speed);
                    let y = read_f32(point + 4);
                    let dx = mul(drift, speed);
                    let x = read_f32(point);
                    let lift = sub(full, current);
                    let push = mul(push_scale, push);
                    let y = add(y, dx);
                    let lift = mul(lift_scale, lift);
                    let x = if state == 17 { add(x, push) } else { sub(x, push) };
                    let y = add(y, lift);
                    write_f32(point, x);
                    write_f32(point + 4, y);
                }

                let z = read_f32(point + 8);
                let spin = (i32::from(angle as u16 as i16) << 2) as u32;
                let y = read_f32(point + 4);
                let x = read_f32(point);
                write_f32(record + 0x4BBC, x);
                write_f32(record + 0x4BC0, y);
                write_f32(record + 0x4BC4, z);
                let sine = sin_index(mul(index_scale, f32::from(spin as u16)));
                let cosine = cos_index(mul(index_scale, f32::from(spin as u16)));
                let width = read_f32(size_at + 0x56C);
                let height = read_f32(size_at + 0x570);
                let wobble_x = mul(sink_base, width);
                let speed = read_f32(speed_at);
                let wobble_y = mul(sink_base, height);
                let wobble_x = mul(speed, wobble_x);
                let wobble_y = mul(speed, wobble_y);
                let out_x = add(width, mul(sine, wobble_x));
                let out_y = add(height, mul(cosine, wobble_y));
                write_f32(size_at + 0x150C, mul(fade, out_x));
                write_f32(size_at + 0x1510, mul(fade, out_y));

                let y = read_f32(point + 4);
                let low = read_f32(bounds + 0x44);
                let high = read_f32(bounds + 0x3C);
                let above = sub(y, ground_margin);
                let probe_y = if above > sub(high, low) { above } else { y };
                let x = read_f32(point);
                ground_check(0, ground as u32, x, probe_y);

                let top = read_f32(bounds + 0x3C);
                let y = read_f32(point + 4);
                if y > top || y > sub(read_f32(ground), below) {
                    write_u32(state_at, read_u32(state_at).wrapping_add(1));
                } else if delay == 0 {
                    faded[3] = if faded[3] > 25 { faded[3] - 25 } else { 0 };
                    for (offset, byte) in faded.iter().enumerate() {
                        write_u8(colour + offset, *byte);
                    }
                    if faded[3] == 0 {
                        write_u32(state_at, read_u32(state_at).wrapping_add(1));
                    }
                    write_u32(delay_at, delay as u32);
                } else {
                    write_u32(delay_at, delay.wrapping_sub(1) as u32);
                }
            }
            2 | 12 | 15 | 18 | 21 => {
                write_u8(this + particle + 0x6714, 0);
                write_u32(state_at, 0);
            }
            _ => {}
        }
    }

    let f1 = read_f32(data + 0x48);
    let f3 = read_f32(data + 0xCC);
    translate((this + 124) as u32, f1, f1, f3);
    call2(0x8016_A170, (this + 1348) as u32, (this + 124) as u32);
    1
}

/// Collision response: on the matching state turns the actor back and changes state.
///
/// # Original (untabled)
/// - Address: `0x80A36450` (`d_enemiesNP`), 352 bytes.
pub unsafe fn wall_response_80a36450(this: usize, cc: usize) {
    let states = platform::rel(0x80B7_0388u32);
    if is_state(this, states.wrapping_add(272)) {
        let side = read_u8(this + 0x348);
        let position = read_f32(cc + 0x5C);
        let limit = platform::rel(0x80B2_C160usize);
        let turn = (side == 0 && position < read_f32(limit)) || (side == 1 && position > read_f32(limit));
        if turn {
            let speed = read_f32(this + 0xE8);
            if speed.abs() < read_f32(platform::rel(0x80B2_C158usize)) {
                let value = i32::from(read_u8(0x8042_C1A0 + side as usize) as i8);
                let bias = read_f64(platform::rel(0x80B2_C178usize));
                write_f32(this + 0xE8, fsubs(int_double(value as u32 ^ 0x8000_0000), bias));
            }
            change_state(this, states.wrapping_add(336));
        }
    } else if is_state(this, states.wrapping_add(464)) {
        write_u8(this + 0x864, 1);
    }
}

/// Remembers the current state object, then passes the contact to `0x800A0A30`.
///
/// # Original (untabled)
/// - Address: `0x80A38240` (`d_enemiesNP`), 152 bytes.
pub unsafe fn contact_80a38240(this: usize, cc_self: u32, cc_other: u32) -> u32 {
    let current = call1(method(this, 0x394, 0x28), (this + 916) as u32) as usize;
    write_u32(this + 0x870, current as u32);
    if call2(method(current, 0, 0x14), current as u32, platform::rel(0x80B7_0418u32)) != 0 {
        let frame = platform::guest_fn!(0x8016_80C0usize, fn(u32) -> f32)((this + 1412) as u32);
        write_f32(this + 0x874, frame);
    }
    call3(0x800A_0A30, this as u32, cc_self, cc_other);
    1
}

/// Creation: loads the model and animations for the variant and places the actor.
///
/// # Original (untabled)
/// - Address: `0x80A3A100` (`d_enemiesNP`), 928 bytes.
pub unsafe fn create_80a3a100(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let data = platform::rel(0x80B2_C2A8usize);
    let names = platform::rel(0x80B3_E7B8u32);

    let heap = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 1316) as u32, 244, heap, 0, 32);
    let param = read_u32(this + 4);
    let first = read_f32(data + 0x6C);
    write_u8(this + 0x7B08, (param & 0xF) as u8);
    write_u8(this + 0x7B09, ((param >> 4) & 0xF) as u8);
    write_f32(this + 0x9A50, first);
    write_u32(this + 0x7B04, 0);
    let resources = read_u32(0x8042_A038);
    let archive = call3(0x800D_F180, resources.wrapping_add(4), names.wrapping_add(32), names.wrapping_add(12));
    let variant = read_u8(this + 0x7B09);
    write_u32(this + 0x540, archive);

    let offset: u32 = if variant == 5 {
        44
    } else if variant == 0 || variant == 2 || variant == 4 {
        80
    } else if variant.wrapping_add(249) <= 1 {
        116
    } else {
        152
    };
    let animation = (this + 1344) as u32;
    let first = call2(0x8023_9F20, animation, names.wrapping_add(offset));
    let second = call2(0x8023_9F20, animation, names.wrapping_add(offset + 12));
    let third = call2(0x8023_9F20, animation, names.wrapping_add(offset + 24));
    if read_u8(this + 0x7B09) == 8 {
        write_u32(stack + 12, third);
        write_u32(stack + 16, second);
        write_u32(stack + 20, first);
        call7(0x8000_8A70, (this + 1348) as u32, (stack + 20) as u32, (stack + 16) as u32, (stack + 12) as u32, 22, 0xFFFF_FFFF, (this + 1316) as u32);
    } else {
        write_u32(stack, third);
        write_u32(stack + 4, second);
        write_u32(stack + 8, first);
        call7(0x8000_8A70, (this + 1348) as u32, (stack + 8) as u32, (stack + 4) as u32, stack as u32, 0xFFFF_FFFF, 133, (this + 1316) as u32);
    }
    call1(0x8006_90E0, (this + 1316) as u32);

    let variant = read_u8(this + 0x7B09);
    if variant == 0 || variant == 2 || variant == 4 || variant == 7 {
        let game = read_u32(0x8042_A1C8) as usize;
        let areas = read_u32(0x8042_9E98);
        let area = areas.wrapping_add(u32::from(read_u8(game + 0x120E)) * 944);
        let area = if read_u32(area as usize + 0x2C) != 0 { area } else { 0 };
        let id = u32::from(read_u8(this + 0x7B08));
        call3(0x8008_E890, area, id, (this + 31456) as u32);
        let left = read_f32(this + 0x7AE0);
        let width = read_f32(this + 0x7AE8);
        let top = read_f32(this + 0x7AE4);
        let height = read_f32(this + 0x7AEC);
        write_f32(this + 0xAC, add(left, width));
        write_f32(this + 0xB0, sub(top, height));
    } else if variant == 5 {
        let game = read_u32(0x8042_A1C8) as usize;
        let areas = read_u32(0x8042_9E98);
        let area = areas.wrapping_add(u32::from(read_u8(game + 0x120E)) * 944);
        let area = if read_u32(area as usize + 0x2C) != 0 { area } else { 0 };
        let bounds = read_u32(0x8042_9E00) as usize;
        let id = u32::from(read_u8(this + 0x7B08));
        call3(0x8008_E890, area, id, (this + 31456) as u32);
        let camera = read_u32(0x8042_9DD0);
        let span = read_f32(bounds + 0x40);
        let edge = platform::guest_fn!(0x8007_89A0usize, fn(u32) -> f32)(camera);
        let half = read_f32(data + 0x70);
        let zero = read_f32(data + 0x6C);
        let shift = mul(half, span);
        let factor = read_f32(data + 0x74);
        let width = read_f32(this + 0x7AE8);
        write_f32(this + 0xAC, zero);
        let left = sub(edge, shift);
        let width = mul(factor, width);
        write_f32(this + 0xB0, zero);
        write_f32(this + 0x7AE0, left);
        write_f32(this + 0x7AE8, width);
    }

    let counter = platform::rel(0x80B7_06C8usize);
    let zero = read_f32(data + 0x6C);
    let count = u32::from(read_u16(counter));
    let next = count.wrapping_add(10);
    let bias = read_f64(data + 0x80);
    let base = read_f32(data + 0x78);
    let value = fsubs(int_double(count), bias);
    write_f32(this + 0x7AF0, zero);
    write_f32(this + 0x7AF4, zero);
    let depth = add(base, value);
    write_f32(this + 0x7AF8, zero);
    write_f32(this + 0x7AFC, zero);
    write_f32(this + 0x9A54, depth);
    write_u16(counter, next as u16);
    if next & 0xFFFF > 200 {
        write_u16(counter, 0);
    }
    if read_u8(this + 0x7B09) == 5 {
        call1(method(this, 0x60, 0x20), this as u32);
    }
    1
}
