//! `d_enemiesNP` functions with loops, shared tails and other odd shapes, written by hand (batch 16).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8,
    write_f32, write_u16, write_u32, write_u8,
};

/// The method in slot `slot` of the vtable whose pointer is at `vtable_at`.
unsafe fn method_at(vtable_at: usize, slot: usize) -> usize {
    let vtable = read_u32(vtable_at) as usize;
    read_u32(vtable + slot) as usize
}

/// Calls the actor method in slot `slot` with only the actor.
unsafe fn actor_call(actor: usize, slot: usize) -> u32 {
    call1(method_at(actor + 0x60, slot), actor as u32)
}

/// Changes the actor's state (virtual slot `0xD4`).
unsafe fn change_state(actor: usize, state: u32) -> u32 {
    let change = method_at(actor + 0x60, 0xD4);
    call2(change, actor as u32, state)
}

/// Whether the state manager at `object + 0x394` reports `state` as its current state.
unsafe fn state_is(object: usize, state: u32) -> bool {
    let get = method_at(object + 0x394, 0x28);
    let current = call1(get, (object + 0x394) as u32);
    let compare = method_at(current as usize, 0x14);
    call2(compare, current, state) != 0
}

/// Hands `this` to the first of the four players whose held actor is `this`.
unsafe fn cancel_carry_of(this: usize) {
    for slot in 0..4u32 {
        let player = call1(0x8005_F900, slot) as usize;
        if player != 0 && call1(0x8016_2D00, read_u32(player + 0x2A78)) == this as u32 {
            call2(0x8012_E510, player as u32, this as u32);
            break;
        }
    }
}

/// Releases a carrying player, clears the carry bits and picks the facing angle.
///
/// # Original (untabled)
/// - Address: `0x80AC32E0` (`d_enemiesNP`), 212 bytes.
pub unsafe fn drop_from_carry_80ac32e0(this: usize) -> u32 {
    cancel_carry_of(this);
    let flags_178 = read_u32(this + 0x178);
    write_u8(this + 0x175, 0);
    write_u32(this + 0x178, flags_178 & !0x90);
    call2(0x800D_98F0, (this + 0x2DC) as u32, 0);
    let side = read_u8(this + 0x348) as usize;
    let field_12c = read_u32(this + 0x12C);
    let field_120 = read_u32(this + 0x120);
    let angle = read_u16(platform::rel(0x80B3_022Cusize) + side * 2);
    let new_120 = field_120 | 0x2;
    write_u32(this + 0x274, 0);
    write_u32(this + 0x12C, field_12c & 0xFFFF_FFFC);
    write_u32(this + 0x120, new_120);
    write_u16(this + 0x102, angle);
    new_120
}

/// Creates the shell actor: model, collision, state by spawn kind.
///
/// # Original (untabled)
/// - Address: `0x80AC4860` (`d_enemiesNP`), 740 bytes.
pub unsafe fn create_80ac4860(this: usize) -> u32 {
    call1(platform::rel(0x80AC_4B50usize), this as u32);
    let rate = read_f32(platform::rel(0x80B3_03F4usize));
    platform::guest_fn!(0x8003_81B0u32, fn(u32, u32, u32, u32, u32, f32))(
        this as u32,
        platform::rel(0x80B5_926Cu32),
        platform::rel(0x80B5_9270u32),
        platform::rel(0x80B5_9280u32),
        0,
        rate,
    );
    let scale = read_f32(platform::rel(0x80B3_03F8usize));
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let value_74 = read_f32(platform::rel(0x80B3_03F4usize));
    let value_7c = read_f32(platform::rel(0x80B3_03FCusize));
    write_u8(this + 0x348, side as u8);
    write_f32(this + 0xD0, value_74);
    write_f32(this + 0xD4, value_7c);
    write_f32(this + 0xD8, value_74);
    write_u32(this + 0x614, 0);
    write_u32(this + 0x618, 0);
    write_u32(this + 0x61C, 0xE000);
    write_u32(this + 0x620, 1);
    write_u32(this + 0x624, 0xFFFF_C000);
    write_u32(this + 0x628, 0x4000);
    write_u32(this + 0x62C, 0);
    write_u32(this + 0x630, 0);
    write_u32(this + 0x634, 0x6000);
    write_u32(this + 0x638, 0x9000);
    write_u32(this + 0x63C, 0x6000);
    call5(
        0x8006_D090,
        (this + 0x1EC) as u32,
        this as u32,
        (this + 0x620) as u32,
        (this + 0x614) as u32,
        (this + 0x630) as u32,
    );
    let radius = read_f32(this + 0xAC);
    let box_0 = read_f32(platform::rel(0x80B3_03B8usize));
    let box_4 = read_f32(platform::rel(0x80B3_03BCusize));
    let box_8 = read_f32(platform::rel(0x80B3_03C0usize));
    let box_c = read_f32(platform::rel(0x80B3_03C4usize));
    let word_20 = read_u32(platform::rel(0x80B3_03D8usize));
    write_f32(this + 0x238, radius);
    write_f32(this + 0x5F0, box_0);
    write_f32(this + 0x5F4, box_4);
    write_f32(this + 0x5F8, box_8);
    write_f32(this + 0x5FC, box_c);
    write_u8(this + 0x600, 3);
    write_u8(this + 0x601, 0);
    write_u32(this + 0x604, 79);
    write_u32(this + 0x608, 0xFFBA_FFFE);
    write_u16(this + 0x60C, 0);
    write_u32(this + 0x610, word_20);
    call3(
        0x8008_C3E0,
        (this + 0x148) as u32,
        this as u32,
        (this + 0x5F0) as u32,
    );
    call1(0x8008_C330, (this + 0x148) as u32);
    let kind = read_u32(this + 0x4);
    let speed_x = read_f32(platform::rel(0x80B3_03F4usize));
    let speed_y = read_f32(platform::rel(0x80B3_03FCusize));
    let value_114 = read_f32(platform::rel(0x80B3_0400usize));
    let value_f8 = read_f32(platform::rel(0x80B3_0404usize));
    write_f32(this + 0x320, speed_x);
    write_f32(this + 0x324, speed_y);
    write_f32(this + 0x114, value_114);
    write_f32(this + 0xF8, value_f8);
    match kind & 3 {
        0 => {
            let side = read_u8(this + 0x348) as usize;
            write_u8(this + 0x7C4, 0);
            let angle = read_u16(0x8042_C1A4 + side * 2);
            write_u32(this + 0x77C, 1);
            write_u16(this + 0x102, angle);
            change_state(this, platform::rel(0x80B7_5BB0u32));
        }
        1 => {
            let side = read_u8(this + 0x348) as usize;
            let pos_y = read_f32(this + 0xB0);
            let lift = read_f32(platform::rel(0x80B3_0408usize));
            let angle = read_u16(platform::rel(0x80B3_03DCusize) + side * 2);
            let new_y = fadds(f64::from(pos_y), f64::from(lift));
            write_u8(this + 0x7C4, 1);
            write_u32(this + 0x77C, 2);
            write_f32(this + 0xB0, new_y);
            write_u16(this + 0x100, 0x8000);
            write_u16(this + 0x102, angle);
            change_state(this, platform::rel(0x80B7_5BF0u32));
        }
        2 => {
            let side = read_u8(this + 0x348) as usize;
            write_u8(this + 0x7C4, 0);
            let angle = read_u16(0x8042_C1A4 + side * 2);
            write_u32(this + 0x77C, 0);
            write_u16(this + 0x102, angle);
            write_f32(this + 0xEC, speed_x);
            change_state(this, 0x8035_39E4);
        }
        _ => {
            let side = read_u8(this + 0x348) as usize;
            write_u8(this + 0x7C4, 1);
            let angle = read_u16(platform::rel(0x80B3_03DCusize) + side * 2);
            write_u32(this + 0x77C, 0);
            write_u16(this + 0x100, 0x8000);
            write_u16(this + 0x102, angle);
            write_f32(this + 0xEC, speed_x);
            change_state(this, 0x8035_39E4);
        }
    }
    1
}

/// Whether actor `a` should turn toward `b`, by its side and the two x positions.
unsafe fn is_behind(a: usize, b: usize) -> bool {
    let side = read_u8(a + 0x348);
    if side == 1 && read_f32(a + 0xAC) >= read_f32(b + 0xAC) {
        return true;
    }
    side == 0 && read_f32(a + 0xAC) < read_f32(b + 0xAC)
}

/// Collision between two chain members: decides which one follows the other.
///
/// # Original (untabled)
/// - Address: `0x80ACBC70` (`d_enemiesNP`), 1248 bytes.
pub unsafe fn chain_collide_80acbc70(this: usize, _arg4: u32, arg5: usize) {
    let other = read_u32(arg5 + 0x4) as usize;
    if read_u16(other + 0x8) != 0x88 {
        return;
    }
    let other_id = read_u32(other + 0x5C0);
    let own_id = read_u32(this + 0x5C0);
    if other_id == own_id {
        return;
    }
    let a = call1(platform::rel(0x80AC_B000usize), own_id) as usize;
    if a == 0 || read_u32(a + 0x5CC) != 0 {
        return;
    }
    let b = call1(platform::rel(0x80AC_B000usize), other_id) as usize;
    if b == 0 || read_u32(b + 0x5CC) != 0 {
        return;
    }
    let state_98 = platform::rel(0x80B7_6078u32);
    let state_d8 = platform::rel(0x80B7_60B8u32);
    let state_158 = platform::rel(0x80B7_6138u32);
    let state_198 = platform::rel(0x80B7_6178u32);
    if state_is(a, state_158) {
        if state_is(b, state_98) || state_is(b, state_d8) {
            write_u32(a + 0x5CC, other_id);
            write_u16(a + 0x5D4, 0);
            change_state(a, state_d8);
        } else if is_behind(a, b) {
            change_state(a, state_198);
        }
    } else if state_is(a, state_198) {
        if state_is(b, state_98) || state_is(b, state_d8) {
            write_u32(a + 0x5CC, other_id);
            let side = read_u8(a + 0x348);
            write_u8(a + 0x348, side ^ 1);
            write_u16(a + 0x5D4, 0);
            change_state(a, state_d8);
        }
    } else if state_is(a, state_98) || state_is(a, state_d8) {
        if state_is(b, state_98) || state_is(b, state_d8) {
            let own_count = read_u16(a + 0x5D4);
            let other_count = read_u16(b + 0x5D4);
            if own_count > other_count {
                write_u32(a + 0x5CC, other_id);
                if state_is(a, state_98) {
                    change_state(a, state_d8);
                }
            }
        } else if (state_is(b, state_158) || state_is(b, state_198))
            && state_is(a, state_98)
            && is_behind(a, b)
        {
            change_state(a, state_d8);
        }
    }
}

/// When the event's name matches, turns the joint matrix by the actor's angle.
///
/// # Original (untabled)
/// - Address: `0x80AD1C90` (`d_enemiesNP`), 156 bytes.
pub unsafe fn turn_joint_80ad1c90(this: usize, _arg4: u32, arg5: usize, arg6: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let entry = call2(0x8023_B300, arg6, _arg4);
    let offset = read_u32(entry as usize + 0x8);
    let name = if offset != 0 {
        entry.wrapping_add(offset)
    } else {
        0
    };
    if call2(0x802E_1AB4, name, platform::rel(0x80B5_B104u32)) == 0 {
        call2(0x801C_0500, read_u32(arg5), (stack + 8) as u32);
        let model = read_u32(this + 0x4) as usize;
        let angle = read_u16(model + 0x8A8);
        write_u16(stack, angle);
        call2(0x8016_ECB0, (stack + 8) as u32, stack as u32);
        call2(0x801C_0500, (stack + 8) as u32, read_u32(arg5));
    }
}

/// Creates the platform actor from its spawn settings and picks its first state.
///
/// # Original (untabled)
/// - Address: `0x80AD3200` (`d_enemiesNP`), 1924 bytes.
pub unsafe fn create_80ad3200(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let profile = read_u16(this + 0x8);
    write_u32(this + 0x84C, 0);
    if profile == 0x201 {
        write_u32(this + 0x84C, 1);
    } else if profile == 0x202 || profile == 0x206 {
        write_u32(this + 0x84C, 2);
    } else if profile == 0x203 {
        write_u32(this + 0x84C, 4);
    }
    let kind = read_u32(this + 0x84C);
    write_u32(this + 0x850, kind);
    let param = read_u32(this + 0x4);
    if profile.wrapping_sub(0x205) <= 1 {
        write_u32(this + 0x848, 1);
    } else {
        write_u32(this + 0x848, (param >> 8) & 0xF);
    }
    let size = read_u32(this + 0x848);
    let value_50 = read_f32(platform::rel(0x80B3_0920usize));
    let variant = (param >> 20) & 0xF;
    write_u32(this + 0x854, param & 0xF);
    write_u32(this + 0x718, variant);
    write_u32(this + 0x71C, param >> 24);
    write_f32(this + 0x628, value_50);
    if size == 1 {
        let flip = (param >> 12) & 0xF;
        let index = (variant & 7) as usize;
        let speed = read_f32(platform::rel(0x80B3_0900usize) + index * 4);
        write_u32(this + 0x844, flip);
        write_f32(this + 0x840, speed);
        if flip != 0 {
            write_f32(this + 0x840, -speed);
        }
        write_u32(this + 0x718, 0);
        write_u32(this + 0x858, 0);
    } else if variant == 4 || variant == 7 {
        write_u32(this + 0x858, 1);
    }
    let style = (param >> 16) & 0xF;
    let value_54 = read_f32(platform::rel(0x80B3_0924usize));
    write_u32(this + 0x6BC, 0);
    write_u32(this + 0x710, 1);
    write_f32(this + 0xB4, value_54);
    if style == 1 || read_u8(this + 0x38F) != 0 {
        let value_58 = read_f32(platform::rel(0x80B3_0928usize));
        write_f32(this + 0xB4, value_58);
    }
    let value_5c = read_f32(platform::rel(0x80B3_092Cusize));
    let value_60 = read_f32(platform::rel(0x80B3_0930usize));
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    let z_again = read_f32(this + 0xB4);
    write_f32(this + 0x834, z_again);
    write_f32(this + 0x81C, x);
    write_f32(this + 0x820, y);
    write_f32(this + 0x824, z);
    write_f32(this + 0x6F4, x);
    write_f32(this + 0x6F8, y);
    write_f32(this + 0x6FC, z);
    write_f32(this + 0x618, value_5c);
    write_f32(this + 0x61C, value_5c);
    write_f32(this + 0x620, value_5c);
    write_f32(this + 0xDC, value_60);
    write_f32(this + 0xE0, value_60);
    write_f32(this + 0xE4, value_60);
    let course = read_u32(0x8042_A1C8) as usize;
    let manager = read_u32(0x8042_9FC8);
    let area = u32::from(read_u8(course + 0x120E));
    let found = platform::guest_fn!(0x800D_0520u32, fn(u32, u32, u32, f32, f32, f32, f32) -> u32)(
        manager,
        (this + 0x81C) as u32,
        area,
        value_5c,
        z,
        y,
        x,
    );
    if found == 1 {
        write_u32(this + 0x84C, 3);
    } else if found == 2 {
        write_u32(this + 0x854, 1);
    } else if found.wrapping_sub(3) <= 2 {
        return 2;
    }
    if read_u32(this + 0x858) != 0 {
        let value_64 = read_f32(platform::rel(0x80B3_0934usize));
        write_f32(this + 0x318, value_64);
        write_f32(this + 0x31C, value_64);
        // The original leaves this register unset for other variants; 0x858 is only set for 4 and 7.
        let direction = u32::from(variant == 7);
        call6(
            0x8006_4680,
            376,
            this as u32,
            direction,
            (this + 0xAC) as u32,
            0,
            0,
        );
        let mut node = call1(0x8016_25B0, this as u32);
        while node != 0 {
            call2(platform::rel(0x8064_F990usize), (stack + 12) as u32, node);
            let node_x = read_f32(stack + 12);
            write_f32(this + 0xAC, node_x);
            call2(platform::rel(0x8064_F990usize), stack as u32, node);
            let node_y = read_f32(stack + 4);
            let new_x = read_f32(this + 0xAC);
            let new_z = read_f32(this + 0xB4);
            write_f32(this + 0xB0, node_y);
            write_f32(this + 0x6F4, new_x);
            write_f32(this + 0x6F8, node_y);
            write_f32(this + 0x6FC, new_z);
            node = call1(0x8016_25D0, node);
        }
    }
    call1(0x8002_1740, this as u32);
    let mode = read_u32(this + 0x84C);
    let scale_x = read_f32(this + 0xDC);
    let scale_y = read_f32(this + 0xE0);
    let scale_z = read_f32(this + 0xE4);
    let value_68 = read_f32(platform::rel(0x80B3_0938usize));
    let value_6c = read_f32(platform::rel(0x80B3_093Cusize));
    let value_50 = read_f32(platform::rel(0x80B3_0920usize));
    let value_5c = read_f32(platform::rel(0x80B3_092Cusize));
    write_f32(this + 0x6DC, scale_x);
    write_f32(this + 0x6E0, scale_y);
    write_f32(this + 0x6E4, scale_z);
    write_f32(this + 0x6C0, value_68);
    write_f32(this + 0x6C4, value_6c);
    write_f32(this + 0x6C8, value_50);
    write_f32(this + 0x6CC, value_5c);
    if mode == 3 {
        write_u32(this + 0x6D0, 0x8002_1140);
        write_u32(this + 0x6D4, 0x8002_1150);
        write_u32(this + 0x6D8, 0x8002_1160);
    } else {
        write_u32(this + 0x6D0, 0x8002_0BF0);
        write_u32(this + 0x6D4, 0x8002_0E70);
        write_u32(this + 0x6D8, 0x8002_10F0);
    }
    write_u32(this + 0x690, 1);
    if style == 1 {
        write_u32(this + 0x690, 2);
    } else if style == 2 {
        write_u32(this + 0x690, 3);
    }
    let shape = read_u32(this + 0x690);
    let layer = u32::from(read_u8(this + 0x38F));
    call6(
        0x8007_FB10,
        (this + 0x534) as u32,
        this as u32,
        (this + 0x6C0) as u32,
        shape & 0xFF,
        layer,
        (this + 0x6DC) as u32,
    );
    let mode = read_u32(this + 0x84C);
    let collision_flags = if mode == 2 && read_u32(this + 0x854) == 0 {
        224
    } else if mode == 3 {
        96
    } else {
        608
    };
    let mode = read_u32(this + 0x84C);
    write_u32(this + 0x604, collision_flags);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    if mode != 4 {
        call1(0x8007_F900, (this + 0x534) as u32);
        let player = read_u32(this + 0x814);
        let manager = read_u32(0x8042_9DD0);
        if manager != player {
            if player != 0 {
                let tree = player.wrapping_add(100);
                let owner = if tree != 0 { tree.wrapping_sub(100) } else { 0 };
                call3(0x8016_1800, tree, (this + 0x814) as u32, owner);
            }
            if manager != 0 {
                let tree = manager.wrapping_add(100);
                let owner = if tree != 0 { tree.wrapping_sub(100) } else { 0 };
                call3(0x8016_1750, tree, (this + 0x814) as u32, owner);
            }
        }
        let holder = read_u32(this + 0x814);
        let record = call2(0x8007_8520, holder, 0);
        call2(0x8001_4820, record, (this + 0x698) as u32);
        let lift = read_f32(platform::rel(0x80B3_093Cusize));
        let pos_y = read_f32(this + 0xB0);
        let mode = read_u32(this + 0x84C) as usize;
        let offset_y = fadds(f64::from(lift), f64::from(pos_y));
        let pos_x = read_f32(this + 0xAC);
        let shift = read_f32(platform::rel(0x80B3_0920usize));
        let width = read_u16(platform::rel(0x80B3_08F8usize).wrapping_add(mode.wrapping_mul(2)));
        let offset_x = fsubs(f64::from(pos_x), f64::from(shift));
        let pos_z = read_f32(this + 0xB4);
        write_u16(this + 0x6A0, width);
        write_f32(this + 0x6A4, offset_x);
        write_f32(this + 0x6A8, -offset_y);
        write_f32(this + 0x6AC, pos_z);
    } else {
        call3(
            0x8008_C3E0,
            (this + 0x148) as u32,
            this as u32,
            platform::rel(0x80B3_08D0u32),
        );
        call1(0x8008_C330, (this + 0x148) as u32);
    }
    let mode = read_u32(this + 0x84C);
    let state = if mode == 3 {
        let variant = read_u32(this + 0x718);
        if variant == 0 {
            if read_u32(this + 0x848) == 1 {
                call1(platform::rel(0x80AD_3C10usize), this as u32);
                platform::rel(0x80B7_6670u32)
            } else if read_u32(this + 0x71C) != 0 {
                platform::rel(0x80B7_65B0u32)
            } else {
                platform::rel(0x80B7_6670u32)
            }
        } else if variant == 4 || variant == 7 {
            platform::rel(0x80B7_6670u32)
        } else {
            platform::rel(0x80B7_65F0u32)
        }
    } else if mode == 2 && read_u32(this + 0x854) == 0 {
        let variant = read_u32(this + 0x718);
        if variant == 0 {
            if read_u32(this + 0x848) == 1 {
                call1(platform::rel(0x80AD_3C10usize), this as u32);
                0x8035_3970
            } else if read_u32(this + 0x71C) != 0 {
                0x8035_37F0
            } else {
                0x8035_3970
            }
        } else if variant == 4 || variant == 7 {
            0x8035_3970
        } else {
            0x8035_3830
        }
    } else {
        let variant = read_u32(this + 0x718);
        if variant == 0 {
            if read_u32(this + 0x848) == 1 {
                call1(platform::rel(0x80AD_3C10usize), this as u32);
                platform::rel(0x80B7_6630u32)
            } else if read_u32(this + 0x71C) != 0 {
                platform::rel(0x80B7_65B0u32)
            } else {
                platform::rel(0x80B7_6630u32)
            }
        } else if variant == 4 || variant == 7 {
            platform::rel(0x80B7_6630u32)
        } else {
            platform::rel(0x80B7_65F0u32)
        }
    };
    change_state(this, state);
    let pos_y = read_f32(this + 0xB0);
    platform::guest_fn!(0x8002_1690u32, fn(u32, f32))(this as u32, pos_y);
    write_u8(this + 0x68B, 1);
    1
}

/// Per-frame step of the platform actor: movement, collision and despawn test.
///
/// # Original (untabled)
/// - Address: `0x80AD3990` (`d_enemiesNP`), 532 bytes.
pub unsafe fn execute_80ad3990(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let execute = method_at(this + 0x394, 0x10);
    call1(execute, (this + 0x394) as u32);
    let variant = read_u32(this + 0x718);
    if variant == 0 {
        if read_u32(this + 0x848) == 1 {
            call1(platform::rel(0x80AD_3CE0usize), this as u32);
        } else if read_u32(this + 0x71C) != 0 {
            call1(platform::rel(0x80AD_45E0usize), this as u32);
        } else {
            let base_y = read_f32(this + 0x820);
            let bob = read_f32(this + 0x61C);
            let follow = read_u32(this + 0x858);
            write_f32(this + 0xB0, fadds(f64::from(base_y), f64::from(bob)));
            if follow != 0 {
                let x = read_f32(this + 0xAC);
                let step = read_f32(this + 0x85C);
                write_f32(this + 0xAC, fadds(f64::from(x), f64::from(step)));
            }
        }
    } else if variant == 4 || variant == 7 {
        let mut node = call1(0x8016_25B0, this as u32);
        if node != 0 {
            while node != 0 {
                call2(platform::rel(0x8064_F990usize), (stack + 12) as u32, node);
                let node_x = read_f32(stack + 12);
                write_f32(this + 0xAC, node_x);
                call2(platform::rel(0x8064_F990usize), stack as u32, node);
                let node_y = read_f32(stack + 4);
                write_f32(this + 0xB0, node_y);
                node = call1(0x8016_25D0, node);
            }
        }
        let y = read_f32(this + 0xB0);
        let bob = read_f32(this + 0x61C);
        write_f32(this + 0x6F8, y);
        write_f32(this + 0xB0, fadds(f64::from(y), f64::from(bob)));
    } else {
        call1(platform::rel(0x80AD_46C0usize), this as u32);
    }
    call1(0x8007_FDA0, (this + 0x534) as u32);
    call1(0x8002_17B0, this as u32);
    if read_u32(this + 0x84C) != 4 {
        let y = read_f32(this + 0xB0);
        let lift = read_f32(platform::rel(0x80B3_093Cusize));
        let x = read_f32(this + 0xAC);
        let height = fadds(f64::from(lift), f64::from(y));
        let shift = read_f32(platform::rel(0x80B3_0920usize));
        let z = read_f32(this + 0xB4);
        let left = fsubs(f64::from(x), f64::from(shift));
        platform::guest_fn!(0x8001_46B0u32, fn(u32, f32, f32, f32))(
            (this + 0x698) as u32,
            left,
            -height,
            z,
        );
        let scale = read_f32(this + 0xDC);
        platform::guest_fn!(0x8001_46D0u32, fn(u32, f32))((this + 0x698) as u32, scale);
    }
    if state_is(this, platform::rel(0x80B7_6630u32))
        || state_is(this, platform::rel(0x80B7_6670u32))
    {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Whether the flag at `+0x5D9` is set and the value at `+0x5C4` is above the limit.
///
/// # Original (untabled)
/// - Address: `0x80AD53C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn is_above_limit_80ad53c0(this: usize) -> u32 {
    if read_u8(this + 0x5D9) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x5C4);
    let limit = read_f32(platform::rel(0x80B3_0958usize));
    u32::from(value > limit)
}

/// Whether the flag at `+0x5D9` is set and the value at `+0x5C4` is below the limit.
///
/// # Original (untabled)
/// - Address: `0x80AD53F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn is_below_limit_80ad53f0(this: usize) -> u32 {
    if read_u8(this + 0x5D9) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x5C4);
    let limit = read_f32(platform::rel(0x80B3_0958usize));
    u32::from(value < limit)
}

/// Unless the flag at `+0x5D9` is one, tests `+0x5C4` above or below the limit, by `arg5`.
///
/// # Original (untabled)
/// - Address: `0x80AD5420` (`d_enemiesNP`), 92 bytes.
pub unsafe fn passes_limit_80ad5420(this: usize, _arg4: u32, arg5: u32) -> u32 {
    if read_u8(this + 0x5D9) == 1 {
        return 0;
    }
    let value = read_f32(this + 0x5C4);
    let limit = read_f32(platform::rel(0x80B3_0958usize));
    if arg5 != 0 {
        u32::from(value > limit)
    } else {
        u32::from(value < limit)
    }
}

/// Whether the flag at `+0x4B99` is set and the value at `+0x544` is above the limit.
///
/// # Original (untabled)
/// - Address: `0x80ADA4B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn is_above_limit_80ada4b0(this: usize) -> u32 {
    if read_u8(this + 0x4B99) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x544);
    let limit = read_f32(platform::rel(0x80B3_0A48usize));
    u32::from(value > limit)
}

/// Whether the flag at `+0x4B99` is set and the value at `+0x544` is below the limit.
///
/// # Original (untabled)
/// - Address: `0x80ADA4E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn is_below_limit_80ada4e0(this: usize) -> u32 {
    if read_u8(this + 0x4B99) == 0 {
        return 0;
    }
    let value = read_f32(this + 0x544);
    let limit = read_f32(platform::rel(0x80B3_0A48usize));
    u32::from(value < limit)
}

/// Unless the flag at `+0x4B99` is one, tests `+0x544` above or below the limit, by `arg5`.
///
/// # Original (untabled)
/// - Address: `0x80ADA510` (`d_enemiesNP`), 92 bytes.
pub unsafe fn passes_limit_80ada510(this: usize, _arg4: u32, arg5: u32) -> u32 {
    if read_u8(this + 0x4B99) == 1 {
        return 0;
    }
    let value = read_f32(this + 0x544);
    let limit = read_f32(platform::rel(0x80B3_0A48usize));
    if arg5 != 0 {
        u32::from(value > limit)
    } else {
        u32::from(value < limit)
    }
}

/// Wraps the value at `+0x524` into one period, unless a masked button test says not to.
///
/// # Original (untabled)
/// - Address: `0x80ADBA80` (`d_enemiesNP`), 136 bytes.
pub unsafe fn wrap_phase_80adba80(this: usize) {
    if (read_u32(this + 0x4) >> 21) & 1 != 0 {
        let global = read_u32(0x8042_A078) as usize;
        let high = read_u32(this + 0x358);
        let low = read_u32(this + 0x35C);
        let mask_high = read_u32(global);
        let mask_low = read_u32(global + 4);
        if (low & mask_low) | (high & mask_high) != 0 {
            return;
        }
    }
    let manager = read_u32(0x8042_9DD0) as usize;
    let value = read_f32(this + 0x524);
    let step = read_f32(this + 0x528);
    let mut phase = fadds(f64::from(value), f64::from(step));
    let period = read_f32(manager + 0x9_0000 - 0x160);
    let low_limit = read_f32(platform::rel(0x80B3_0A80usize));
    while phase < low_limit {
        phase = fadds(f64::from(phase), f64::from(period));
    }
    while phase >= period {
        phase = fsubs(f64::from(phase), f64::from(period));
    }
    write_f32(this + 0x524, phase);
}

/// Changes state once the value at `+0xEC` reaches the limit.
unsafe fn land_when_reached(this: usize) {
    let y = read_f32(this + 0xB0);
    let offset = read_f32(platform::rel(0x80B3_0B44usize));
    let speed = read_f32(this + 0xEC);
    let sum = fadds(f64::from(offset), f64::from(y));
    let limit = read_f32(0x8042_B290);
    write_f32(this + 0x770, -sum);
    if speed >= limit {
        change_state(this, platform::rel(0x80B7_6DA8u32));
    }
}

/// Stores the negated height and changes state once `+0xEC` reaches the limit.
///
/// # Original (untabled)
/// - Address: `0x80ADE1A0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn check_landing_80ade1a0(this: usize) {
    land_when_reached(this);
}

/// Same as [`check_landing_80ade1a0`].
///
/// # Original (untabled)
/// - Address: `0x80ADE1F0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn check_landing_80ade1f0(this: usize) {
    land_when_reached(this);
}

/// Unless scrolled out of range, rebuilds the model matrix and reads back its position.
///
/// # Original (untabled)
/// - Address: `0x80AE0380` (`d_enemiesNP`), 392 bytes.
pub unsafe fn update_model_80ae0380(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let manager = read_u32(0x8042_9DD0) as usize;
    let camera = read_u32(0x8042_9E00) as usize;
    if read_u8(manager + 0x9_0000 + 0xC6) != 0 {
        let left = read_f32(camera + 0x38);
        let margin = read_f32(platform::rel(0x80B3_0CB4usize));
        let x = read_f32(this + 0xAC);
        if x < fsubs(f64::from(left), f64::from(margin)) {
            return 1;
        }
        let width = read_f32(camera + 0x40);
        let right = fadds(f64::from(left), f64::from(width));
        let right = fadds(f64::from(margin), f64::from(right));
        if x > right {
            return 1;
        }
    }
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 20, x);
    write_f32(stack + 24, y);
    write_f32(stack + 28, z);
    write_u16(stack + 12, read_u16(this + 0x100));
    write_u16(stack + 14, read_u16(this + 0x102));
    write_u16(stack + 16, read_u16(this + 0x104));
    call3(0x8006_4AF0, (stack + 20) as u32, (stack + 12) as u32, 1);
    let pos_y = read_f32(stack + 24);
    let offset = read_f32(this + 0x80C);
    let pos_z = read_f32(stack + 28);
    let new_y = fadds(f64::from(pos_y), f64::from(offset));
    let pos_x = read_f32(stack + 20);
    platform::guest_fn!(0x801C_0BD0u32, fn(u32, f32, f32, f32))(
        (this + 0x7C) as u32,
        pos_x,
        new_y,
        pos_z,
    );
    write_u16(stack + 8, read_u16(stack + 14));
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    write_u16(stack + 4, read_u16(stack + 12));
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    write_u16(stack, read_u16(stack + 16));
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x548) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x548) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x548) as u32, 0);
    if read_u32(this + 0x818) == 1 {
        call3(0x8016_8180, (this + 0x548) as u32, 0, (stack + 32) as u32);
        let joint_z = read_f32(stack + 76);
        let joint_y = read_f32(stack + 60);
        let joint_x = read_f32(stack + 44);
        write_f32(this + 0x7FC, joint_x);
        write_f32(this + 0x800, joint_y);
        write_f32(this + 0x804, joint_z);
    }
    let update = method_at(this + 0x548, 0x14);
    call1(update, (this + 0x548) as u32);
    1
}

/// Sets the start side, angle and state from the spawn settings.
///
/// # Original (untabled)
/// - Address: `0x80AE1700` (`d_enemiesNP`), 484 bytes.
pub unsafe fn init_from_settings_80ae1700(this: usize) {
    let value_30 = read_f32(platform::rel(0x80B3_0D80usize));
    let param = read_u32(this + 0x4);
    write_f32(this + 0x16C, value_30);
    let delay = param >> 24;
    write_u32(this + 0x518, 1);
    if delay != 0 {
        let count = (delay - 1) as f32;
        let step = read_f32(platform::rel(0x80B3_0D84usize));
        write_f32(this + 0x8C4, (f64::from(step) * f64::from(count)) as f32);
    }
    let param = read_u32(this + 0x4);
    let kind = (param >> 4) & 3;
    let side = (param >> 12) & 3;
    match kind {
        0 => {
            if side != 0 {
                write_u8(this + 0x348, (side - 1) as u8);
            } else {
                let found = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
                write_u8(this + 0x348, found as u8);
            }
            let index = read_u8(this + 0x348) as usize;
            let angle = read_u16(platform::rel(0x80B3_081Cusize) + index * 2);
            write_u16(this + 0x102, angle);
            write_u32(this + 0x620, 1);
            write_u32(this + 0x624, 0xFFFF_E000);
            write_u32(this + 0x628, 0x2000);
            write_u32(this + 0x62C, 0);
            change_state(this, platform::rel(0x80B7_6F50u32));
        }
        1 => {
            if side != 0 {
                write_u8(this + 0x348, (side - 1) as u8);
            } else {
                let found = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
                write_u8(this + 0x348, found as u8);
            }
            let index = read_u8(this + 0x348);
            write_u8(this + 0xA94, index);
            let angle = read_u16(platform::rel(0x80B3_081Cusize) + index as usize * 2);
            write_u16(this + 0x102, angle);
            change_state(this, platform::rel(0x80B7_6F10u32));
        }
        2 => {
            if side != 0 {
                write_u8(this + 0xA94, (side - 1) as u8);
            } else {
                write_u8(this + 0xA94, 0);
            }
            let y = read_f32(this + 0xB0);
            let lift = read_f32(platform::rel(0x80B3_0D88usize));
            write_f32(this + 0xB0, fadds(f64::from(y), f64::from(lift)));
            let found = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
            let index = (found & 0xFF) as usize;
            write_u8(this + 0x348, found as u8);
            let angle = read_u16(platform::rel(0x80B3_081Cusize) + index * 2);
            write_u16(this + 0x102, angle);
            change_state(this, platform::rel(0x80B7_6ED0u32));
        }
        _ => {}
    }
}

/// Offers the hit to the actor's special handler, else reacts to being stomped.
///
/// # Original (untabled)
/// - Address: `0x80AE1AD0` (`d_enemiesNP`), 492 bytes.
pub unsafe fn hit_callback_80ae1ad0(this: usize, arg4: usize, arg5: usize) {
    let other = read_u32(arg5 + 0x4) as usize;
    if state_is(this, 0x8035_2DB4)
        && read_u32(arg5 + 0x34) & 0x200 != 0
        && read_u16(other + 0x8) != 0xDD
    {
        let handler = method_at(this + 0x60, 0x12C);
        if call3(handler, this as u32, arg4 as u32, arg5 as u32) != 0 {
            let flags = read_u8(arg5 + 0xA1);
            write_u8(arg5 + 0xA1, flags | 2);
            return;
        }
    }
    if state_is(this, 0x8035_3A64) && read_u16(arg5 + 0x38) & 0x100 != 0 {
        let handler = method_at(this + 0x60, 0x12C);
        if call3(handler, this as u32, arg4 as u32, arg5 as u32) != 0 {
            let flags = read_u8(arg4 + 0xA1);
            write_u8(arg4 + 0xA1, flags | 2);
            return;
        }
    }
    if read_u16(other + 0x8) == 0x1F5 {
        if (read_u32(this + 0x77C) as i32) < 2 {
            return;
        }
        if read_u32(this + 0x77C) != 2 {
            return;
        }
        let speed = read_f32(this + 0xEC);
        let limit = read_f32(platform::rel(0x80B3_0D9Cusize));
        if speed < limit {
            call1(platform::rel(0x80AD_1010usize), this as u32);
            let new_speed = read_f32(platform::rel(0x80B3_0DA0usize));
            write_f32(this + 0xEC, new_speed);
        }
        return;
    }
    let side = read_u8(this + 0x348);
    let value = read_f32(this + 0x1A4);
    let mut facing = side == 1 && value > read_f32(platform::rel(0x80B3_0D9Cusize));
    if !facing {
        facing = side == 0 && value < read_f32(platform::rel(0x80B3_0D9Cusize));
    }
    if facing {
        actor_call(this, 0x2D0);
    }
}

/// Releases a carrying player and starts the thrown reaction.
///
/// # Original (untabled)
/// - Address: `0x80AE2000` (`d_enemiesNP`), 364 bytes.
pub unsafe fn start_thrown_80ae2000(this: usize, _arg4: u32, arg5: usize) -> u32 {
    if read_u32(this + 0x490) != 0 {
        return 1;
    }
    let previous = read_u32(this + 0x77C);
    write_u32(this + 0xA9C, previous);
    let zero = read_f32(platform::rel(0x80B3_0D9Cusize));
    let source = read_u32(arg5 + 0x4) as usize;
    let speed = read_f32(source + 0xE8);
    if speed >= zero {
        write_u8(this + 0x480, 0);
    } else {
        write_u8(this + 0x480, 1);
    }
    cancel_carry_of(this);
    let mode = read_u32(this + 0x77C);
    if mode == 0 {
        change_state(this, 0x8035_8004);
        write_u8(this + 0x38D, 0xFF);
        return 1;
    }
    if (mode as i32) >= 2 {
        let side = read_u8(this + 0x348) as usize;
        write_u32(this + 0x77C, 1);
        let angle = read_u16(platform::rel(0x80B3_081Cusize) + side * 2);
        write_u16(this + 0x102, angle);
    }
    let get_layer = method_at(source + 0x60, 0x6C);
    let layer = call1(get_layer, source as u32) as usize;
    let value = read_u8(layer) as i8 as i32 as u32;
    write_u32(this + 0x4B4, value);
    let change = method_at(this + 0x394, 0x30);
    call2(change, (this + 0x394) as u32, 0x8035_8004);
    1
}

/// Creates the fish from its spawn settings: trail buffers, fins, speed and state.
///
/// # Original (untabled)
/// - Address: `0x80AE5C80` (`d_enemiesNP`), 1660 bytes.
pub unsafe fn create_80ae5c80(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let profile = read_u16(this + 0x8);
    let param = read_u32(this + 0x4);
    let kind = param & 0xF;
    write_u32(this + 0xE68, kind);
    write_u32(this + 0xE6C, (param >> 12) & 0xF);
    write_u32(this + 0xE7C, (param >> 28) & 1);
    write_u32(this + 0xE80, (param >> 29) & 1);
    write_u8(this + 0xE8C, ((param >> 24) & 0xF) as u8);
    write_u32(this + 0xE88, (param >> 30) & 1);
    write_u32(this + 0xE84, 0);
    if profile == 0xA1 {
        let value_128 = read_f32(platform::rel(0x80B3_0FD8usize));
        let value_12c = read_f32(platform::rel(0x80B3_0FDCusize));
        write_u32(this + 0xE84, 1);
        write_f32(this + 0xD0, value_128);
        write_f32(this + 0xD4, value_12c);
        write_f32(this + 0xD8, value_128);
    } else if profile == 0xA0 {
        let player = u32::from(read_u8(0x8042_9D19));
        if call2(platform::rel(0x80AE_7E90usize), this as u32, player) != 0 {
            return 2;
        }
        let value_128 = read_f32(platform::rel(0x80B3_0FD8usize));
        let value_130 = read_f32(platform::rel(0x80B3_0FE0usize));
        write_u32(this + 0xE84, 2);
        write_f32(this + 0xD0, value_128);
        write_f32(this + 0xD4, value_130);
        write_f32(this + 0xD8, value_128);
        if kind == 0 {
            write_u32(this + 0xE68, 1);
        } else {
            write_u32(this + 0xE68, 3);
        }
        call4(0x800B_86F0, (this + 0x484) as u32, 2, 0, 5);
    } else {
        let value_128 = read_f32(platform::rel(0x80B3_0FD8usize));
        let value_130 = read_f32(platform::rel(0x80B3_0FE0usize));
        write_f32(this + 0xD0, value_128);
        write_f32(this + 0xD4, value_130);
        write_f32(this + 0xD8, value_128);
        if profile != 0x9F {
            if kind != 0 {
                write_u32(this + 0xE68, 5);
            } else {
                write_u32(this + 0xE68, 4);
            }
        }
    }
    if read_u32(this + 0xE84) == 2 {
        call1(platform::rel(0x80AE_7470usize), this as u32);
    } else {
        call1(platform::rel(0x80AE_7320usize), this as u32);
    }
    if read_u32(this + 0xE84) == 1 {
        let scale = read_f32(platform::rel(0x80B3_0FE4usize));
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        call3(
            0x8008_C3E0,
            (this + 0x148) as u32,
            this as u32,
            platform::rel(0x80B3_0FA8u32),
        );
    } else {
        let scale = read_f32(platform::rel(0x80B3_0FE8usize));
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        call3(
            0x8008_C3E0,
            (this + 0x148) as u32,
            this as u32,
            platform::rel(0x80B3_0F84u32),
        );
    }
    call1(0x8008_C330, (this + 0x148) as u32);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0x624, y);
    for index in 0..256usize {
        let x = read_f32(this + 0xAC);
        write_f32(this + 0x62C + index * 4, x);
        let y = read_f32(this + 0xB0);
        write_f32(this + 0xA2C + index * 4, y);
    }
    let start = read_f32(platform::rel(0x80B3_0FD8usize));
    let even = read_f32(platform::rel(0x80B3_0FF0usize));
    let odd = read_f32(platform::rel(0x80B3_0FECusize));
    let mut parity = 0u8;
    for index in 0..5usize {
        write_u32(this + 0x5EC + index * 4, 0);
        let timer = read_u16(platform::rel(0x80B3_0FCCusize) + index * 2);
        write_u16(this + 0xE90 + index * 2, timer);
        write_f32(this + 0xE2C + index * 4, start);
        write_u8(this + 0xEA8 + index, parity);
        if parity != 0 {
            write_f32(this + 0xE40 + index * 4, odd);
        } else {
            write_f32(this + 0xE40 + index * 4, even);
        }
        parity ^= 1;
    }
    let table = if read_u32(this + 0xE7C) != 0 || read_u32(this + 0xE88) != 0 {
        platform::rel(0x80B3_0F68usize)
    } else {
        platform::rel(0x80B3_0F58usize)
    };
    let value_0 = read_f32(table);
    let value_4 = read_f32(table + 4);
    let value_c = read_f32(table + 0xC);
    let value_8 = read_f32(table + 8);
    write_f32(this + 0x320, value_0);
    write_f32(this + 0x324, value_4);
    write_f32(this + 0x318, value_8);
    write_f32(this + 0x31C, value_c);
    let kind = read_u32(this + 0xE68);
    write_u8(this + 0x45D, 1);
    let high = (param >> 31) as u8;
    if kind == 6 || kind == 7 || kind.wrapping_sub(3) <= 1 {
        write_u8(this + 0x348, high);
    } else if high != 0 {
        write_u8(this + 0x348, 1);
    } else {
        let found = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        write_u8(this + 0x348, found as u8);
    }
    let side = read_u8(this + 0x348);
    write_u8(this + 0xEB1, side);
    let angle = read_u16(platform::rel(0x80B3_0F10usize) + side as usize * 2);
    write_u16(this + 0x102, angle);
    call2(platform::rel(0x80AE_71A0usize), this as u32, 0);
    let kind = read_u32(this + 0xE68);
    if kind == 0 {
        change_state(this, platform::rel(0x80B7_71D0u32));
    } else if kind == 1 || kind == 8 {
        let kind = read_u32(this + 0xE68);
        write_u16(this + 0xE9E, 1);
        write_u32(this + 0xE6C, 0);
        if kind == 1 {
            let side = read_u8(this + 0x348) as usize;
            let zero = read_f32(platform::rel(0x80B3_0FD8usize));
            write_f32(this + 0xEC, zero);
            let speed = read_f32(platform::rel(0x80B3_0F18usize) + side * 4);
            write_f32(this + 0xE8, speed);
            write_f32(this + 0xF0, zero);
            change_state(this, platform::rel(0x80B7_7210u32));
        } else {
            let side = read_u8(this + 0x348) as usize;
            let zero = read_f32(platform::rel(0x80B3_0FD8usize));
            write_u16(this + 0xE9E, 2);
            let speed = read_f32(platform::rel(0x80B3_0F48usize) + side * 4);
            write_f32(this + 0xE8, speed);
            write_f32(this + 0xEC, zero);
            write_f32(this + 0xF0, zero);
            change_state(this, platform::rel(0x80B7_72D0u32));
        }
    } else if kind == 3 {
        let count = ((param >> 16) & 0xF) + 1;
        let x = read_f32(this + 0xAC);
        let factor = read_f32(platform::rel(0x80B3_0FF4usize));
        let count = count as f32;
        write_f32(this + 0x620, x);
        write_f32(this + 0x618, (f64::from(factor) * f64::from(-count)) as f32);
        write_f32(this + 0x61C, (f64::from(factor) * f64::from(count)) as f32);
        change_state(this, platform::rel(0x80B7_7390u32));
    } else if kind == 4 {
        let side = read_u8(this + 0x348) as usize;
        let zero = read_f32(platform::rel(0x80B3_0FD8usize));
        let speed = read_f32(platform::rel(0x80B3_0F18usize) + side * 4);
        write_u8(this + 0xEAD, 5);
        write_u8(this + 0xEA7, 1);
        write_f32(this + 0xE8, speed);
        write_f32(this + 0xEC, zero);
        write_f32(this + 0xF0, zero);
        change_state(this, platform::rel(0x80B7_71D0u32));
    } else if kind == 5 {
        write_u8(this + 0xEA7, 1);
        write_u8(this + 0xEAD, 5);
        change_state(this, platform::rel(0x80B7_7310u32));
    } else if kind == 7 {
        let side = read_u8(this + 0x348) as usize;
        let zero = read_f32(platform::rel(0x80B3_0FD8usize));
        let speed = read_f32(platform::rel(0x80B3_0F18usize) + side * 4);
        write_u16(this + 0xE9E, 1);
        write_u32(this + 0xE6C, 0);
        write_f32(this + 0xE8, speed);
        write_f32(this + 0xEC, zero);
        write_f32(this + 0xF0, zero);
        change_state(this, platform::rel(0x80B7_7210u32));
    } else {
        change_state(this, platform::rel(0x80B7_71D0u32));
    }
    if read_u32(this + 0xE84) != 2 {
        let resource = read_u32(this + 0x5BC);
        write_u32(stack, resource);
        call5(
            0x8016_6BD0,
            (this + 0x5C0) as u32,
            (this + 0x544) as u32,
            stack as u32,
            0,
            1,
        );
        let attach = method_at(this + 0x544, 0x18);
        call2(attach, (this + 0x544) as u32, (this + 0x5C0) as u32);
        let frame = read_u16(this + 0xE9E) as f32;
        platform::guest_fn!(0x8016_6EF0u32, fn(u32, u32, f32))((this + 0x5C0) as u32, 0, frame);
        let rate = read_f32(platform::rel(0x80B3_0FD8usize));
        platform::guest_fn!(0x8016_6F10u32, fn(u32, u32, f32))((this + 0x5C0) as u32, 0, rate);
    }
    1
}

/// Collision: hands an attack to fish it can hurt, else pushes the other actor away.
///
/// # Original (untabled)
/// - Address: `0x80AE66F0` (`d_enemiesNP`), 388 bytes.
pub unsafe fn hit_callback_80ae66f0(this: usize, arg4: usize, arg5: usize) {
    if state_is(this, 0x8035_8104) {
        let source = read_u32(arg5 + 0x4) as usize;
        let get_layer = method_at(source + 0x60, 0x6C);
        let layer = call1(get_layer, source as u32) as usize;
        let side = read_u8(this + 0x348);
        let class = read_u8(layer);
        let value_12c = read_f32(platform::rel(0x80B3_0FDCusize));
        let speed = read_f32(platform::rel(0x80B3_0F18usize) + side as usize * 4);
        let value_158 = read_f32(platform::rel(0x80B3_1008usize));
        let value_15c = read_f32(platform::rel(0x80B3_100Cusize));
        platform::guest_fn!(
            platform::rel(0x80AE_6880u32),
            fn(u32, u32, u32, f32, f32, f32, f32)
        )(
            this as u32,
            u32::from(class),
            u32::from(side),
            speed,
            value_12c,
            value_158,
            value_15c,
        );
    } else {
        let owner = read_u32(arg4 + 0x4) as usize;
        let other = read_u32(arg5 + 0x4) as usize;
        let own_profile = u32::from(read_u16(owner + 0x8));
        let other_profile = u32::from(read_u16(other + 0x8));
        let table = platform::rel(0x80B3_1000usize);
        let mut found = false;
        'outer: for first in 0..4usize {
            for second in 0..4usize {
                let a = u32::from(read_u16(table + first * 2));
                let b = u32::from(read_u16(table + second * 2));
                let same = call5(
                    platform::rel(0x80AE_6600usize),
                    this as u32,
                    own_profile,
                    other_profile,
                    a,
                    b,
                );
                if same != 0 {
                    found = true;
                    break 'outer;
                }
            }
        }
        if found {
            let dx = read_f32(arg4 + 0x5C);
            let dy = read_f32(arg4 + 0x7C);
            if dx.abs() < dy.abs() {
                let factor = read_f32(platform::rel(0x80B3_1010usize));
                let x = read_f32(owner + 0xAC);
                let push = (f64::from(factor) * f64::from(dx)) as f32;
                write_f32(owner + 0xAC, fadds(f64::from(x), f64::from(push)));
            } else {
                let factor = read_f32(platform::rel(0x80B3_1010usize));
                let y = read_f32(owner + 0xB0);
                let push = (f64::from(factor) * f64::from(dy)) as f32;
                write_f32(owner + 0xB0, fadds(f64::from(y), f64::from(push)));
            }
        }
    }
}

/// Spinning fall after a hit; re-enters a swim state when it ends.
///
/// # Original (untabled)
/// - Address: `0x80AE9430` (`d_enemiesNP`), 680 bytes.
pub unsafe fn execute_damaged_80ae9430(this: usize) {
    let in_water = call2(
        platform::rel(0x80AE_7160usize),
        this as u32,
        (this + 0xAC) as u32,
    ) != 0;
    let timer = read_u32(this + 0xE58);
    if timer != 0 {
        write_u32(this + 0xE58, timer - 1);
    }
    if !in_water {
        call1(0x8006_CDE0, this as u32);
        let index = read_u8(this + 0x462) as usize;
        let angle = read_u16(this + 0x100);
        let step = read_u16(platform::rel(0x80B3_1140usize) + index * 2);
        write_u16(this + 0x100, angle.wrapping_add(step));
    } else {
        let index = read_u8(this + 0x462) as usize;
        let angle = read_u16(this + 0x100);
        let step = read_u16(platform::rel(0x80B3_1144usize) + index * 2);
        write_u16(this + 0x100, angle.wrapping_add(step));
    }
    call1(0x8009_55F0, this as u32);
    if !in_water {
        if call1(0x8007_2BC0, (this + 0x1EC) as u32) == 0 {
            return;
        }
        call1(platform::rel(0x80AE_6F00usize), this as u32);
        let side = read_u8(this + 0x348);
        let value_12c = read_f32(platform::rel(0x80B3_0FDCusize));
        let value_158 = read_f32(platform::rel(0x80B3_1008usize));
        let speed = read_f32(platform::rel(0x80B3_0F18usize) + side as usize * 4);
        let value_15c = read_f32(platform::rel(0x80B3_100Cusize));
        let class = read_u8(this + 0x38D);
        platform::guest_fn!(
            platform::rel(0x80AE_6880u32),
            fn(u32, u32, u32, f32, f32, f32, f32)
        )(
            this as u32,
            u32::from(class),
            u32::from(side),
            speed,
            value_12c,
            value_158,
            value_15c,
        );
        return;
    }
    if read_u32(this + 0xE58) != 0 {
        return;
    }
    call1(platform::rel(0x80AE_6F00usize), this as u32);
    write_u16(this + 0x100, 0);
    call2(platform::rel(0x80AE_71A0usize), this as u32, 0);
    let kind = read_u32(this + 0xE68);
    if kind == 0 {
        change_state(this, platform::rel(0x80B7_71D0u32));
    } else if kind == 3 {
        let x = read_f32(this + 0xAC);
        write_f32(this + 0x620, x);
        change_state(this, platform::rel(0x80B7_7390u32));
    } else if kind == 5 {
        change_state(this, platform::rel(0x80B7_7310u32));
    } else if kind == 1 || kind == 8 || kind == 4 || kind == 7 {
        let side = read_u8(this + 0x348) as usize;
        let zero = read_f32(platform::rel(0x80B3_0FD8usize));
        write_f32(this + 0xEC, zero);
        let speed = read_f32(platform::rel(0x80B3_0F18usize) + side * 4);
        write_f32(this + 0xE8, speed);
        write_f32(this + 0xF0, zero);
        if kind == 4 {
            change_state(this, platform::rel(0x80B7_71D0u32));
        } else {
            change_state(this, platform::rel(0x80B7_7210u32));
        }
    } else {
        change_state(this, platform::rel(0x80B7_71D0u32));
    }
}

/// Runs the ice block: breaks it, or releases the fish inside.
///
/// # Original (untabled)
/// - Address: `0x80AE9730` (`d_enemiesNP`), 460 bytes.
pub unsafe fn execute_ice_80ae9730(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_8EE0, (this + 0x484) as u32);
    if result == 3 {
        actor_call(this, 0x234);
        if read_u32(this + 0xE84) == 2 {
            actor_call(this, 0x238);
            change_state(this, platform::rel(0x80B7_7250u32));
        } else {
            actor_call(this, 0x9C);
            actor_call(this, 0x238);
        }
    } else if result == 1 {
        if read_u32(this + 0xE84) == 2 {
            write_u32(this + 0xEB4, 1);
            actor_call(this, 0x9C);
        }
    } else if result == 0 {
        let kind = read_u32(this + 0x49C);
        if kind != 0 {
            call1(0x800B_8BB0, (this + 0x484) as u32);
            let sound = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            call4(0x8019_8C30, sound, 620, stack as u32, 0);
            if kind == 1 {
                actor_call(this, 0x148);
            } else if kind == 3 {
                actor_call(this, 0x14C);
            }
        }
    }
    if read_u32(this + 0xE84) == 2
        && (read_u32(this + 0x488) as i32) < 3
        && read_u32(this + 0xEB8) == 0
    {
        let rate = read_f32(platform::rel(0x80B3_0FE8usize));
        write_u32(this + 0xEB4, 1);
        platform::guest_fn!(0x8016_6EF0u32, fn(u32, u32, f32))((this + 0x5C0) as u32, 0, rate);
    }
    call1(platform::rel(0x80AE_7B00usize), this as u32)
}

/// Creates the school: clears its member table and spawns by formation.
///
/// # Original (untabled)
/// - Address: `0x80AEA960` (`d_enemiesNP`), 424 bytes.
pub unsafe fn create_80aea960(this: usize) -> u32 {
    for index in 0..256usize {
        write_u32(this + 0x3D0 + index * 4, 0);
    }
    let param = read_u32(this + 0x4);
    let formation = param & 0xF;
    write_u32(this + 0x810, formation);
    write_u32(this + 0x814, (param >> 4) & 0xF);
    write_u32(this + 0x818, (param >> 8) & 0xF);
    write_u32(this + 0x81C, (param >> 12) & 0xF);
    write_u32(this + 0x820, (param >> 16) & 0xF);
    write_u32(this + 0x824, (param >> 20) & 0xF);
    if formation != 2 {
        let near = call1(platform::rel(0x80AE_B3D0usize), this as u32);
        if read_u32(this + 0x81C) != near {
            write_u32(this + 0x82C, 1);
            return 1;
        }
    } else {
        let near = call1(platform::rel(0x80AE_B3D0usize), this as u32);
        write_u32(this + 0x81C, near);
    }
    let formation = read_u32(this + 0x810);
    let spawn = if formation == 1 {
        0x80AE_AED0u32
    } else if formation == 2 {
        0x80AE_AFF0
    } else if formation == 3 {
        0x80AE_B0D0
    } else if formation == 4 {
        0x80AE_B200
    } else {
        0x80AE_ADB0
    };
    call1(platform::rel(spawn as usize), this as u32);
    let change = method_at(this + 0x394, 0x18);
    call2(change, (this + 0x394) as u32, platform::rel(0x80B7_7590u32));
    1
}

/// Per-frame step of the rail platform: saves movement deltas and pushes riders.
///
/// # Original (untabled)
/// - Address: `0x80AEC1C0` (`d_enemiesNP`), 232 bytes.
pub unsafe fn execute_80aec1c0(this: usize) -> u32 {
    let execute = method_at(this + 0x524, 0x10);
    call1(execute, (this + 0x524) as u32);
    let z = read_f32(this + 0xB4);
    let last_z = read_f32(this + 0xC0);
    let y = read_f32(this + 0xB0);
    let delta_z = fsubs(f64::from(z), f64::from(last_z));
    let last_y = read_f32(this + 0xBC);
    let x = read_f32(this + 0xAC);
    let delta_y = fsubs(f64::from(y), f64::from(last_y));
    let last_x = read_f32(this + 0xB8);
    let delta_x = fsubs(f64::from(x), f64::from(last_x));
    write_f32(this + 0x6E8, delta_x);
    write_f32(this + 0x6EC, delta_y);
    write_f32(this + 0x6F0, delta_z);
    call1(platform::rel(0x80AE_C610usize), this as u32);
    call1(0x8007_FDA0, (this + 0x604) as u32);
    if read_u8(this + 0x721) != 0 {
        let zero = read_f32(platform::rel(0x80B3_11D8usize));
        for index in 0..4u32 {
            let slot = this + index as usize * 4;
            if zero != read_f32(slot + 0x70C) {
                let player = call1(0x8005_F900, index);
                let push = read_f32(slot + 0x70C);
                platform::guest_fn!(0x8005_7820u32, fn(u32, f32))(player, push);
            }
        }
    }
    1
}

/// Sends the rider event that matches which side it is on and how the platform moves.
///
/// # Original (untabled)
/// - Address: `0x80AEC450` (`d_enemiesNP`), 144 bytes.
pub unsafe fn rider_event_80aec450(this: usize, arg4: usize) {
    if read_u8(arg4 + 0x38C) != 1 {
        return;
    }
    let other_x = read_f32(arg4 + 0xAC);
    let x = read_f32(this + 0xAC);
    let event = if other_x < x {
        let delta = read_f32(this + 0x6E8);
        if delta < read_f32(platform::rel(0x80B3_11D8usize)) {
            5
        } else {
            11
        }
    } else if other_x > x {
        let delta = read_f32(this + 0x6E8);
        if delta > read_f32(platform::rel(0x80B3_11D8usize)) {
            6
        } else {
            12
        }
    } else {
        return;
    };
    call3(0x8005_6370, arg4 as u32, this as u32, event);
}

/// Creates the red ring and its four coin holders, unless already collected.
///
/// # Original (untabled)
/// - Address: `0x80AEFB80` (`d_enemiesNP`), 356 bytes.
pub unsafe fn create_80aefb80(this: usize) -> u32 {
    if read_u32(this + 0x4) & 1 != 0 {
        let x = read_f32(this + 0xAC);
        let shift = read_f32(platform::rel(0x80B3_1298usize));
        write_f32(this + 0xAC, fadds(f64::from(x), f64::from(shift)));
    }
    let course = read_u32(0x8042_A1C8) as usize;
    let manager = read_u32(0x8042_9F30);
    let area = u32::from(read_u8(course + 0x120E));
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let taken =
        platform::guest_fn!(0x800B_0FD0u32, fn(u32, u32, f32, f32) -> u32)(manager, area, x, y);
    if taken & 0xFFFF != 0 {
        call1(0x8016_2510, this as u32);
        return 0;
    }
    call1(platform::rel(0x80AE_FCF0usize), this as u32);
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let zero = read_f32(platform::rel(0x80B3_12A0usize));
    let scale = read_f32(platform::rel(0x80B3_129Cusize));
    let z = read_f32(platform::rel(0x80B3_12A4usize));
    let angle = read_u16(0x8042_C1A4 + (side & 0xFF) as usize * 2);
    write_u8(this + 0x348, side as u8);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0xD0, zero);
    write_f32(this + 0xD4, zero);
    write_f32(this + 0xD8, zero);
    write_f32(this + 0x320, zero);
    write_f32(this + 0x324, zero);
    write_u16(this + 0x102, angle);
    write_f32(this + 0xB4, z);
    for index in 0..4u32 {
        let holder = this + index as usize * 8;
        call2(platform::rel(0x80AF_02C0usize), this as u32, index);
        let first = read_f32(holder + 0x688);
        write_f32(holder + 0x6A8, first);
        let second = read_f32(holder + 0x68C);
        write_f32(holder + 0x6AC, second);
    }
    let frame = read_f32(platform::rel(0x80B3_12A0usize));
    platform::guest_fn!(0x8016_7B20u32, fn(u32, u32, f32))((this + 0x5C0) as u32, 0, frame);
    call1(platform::rel(0x80AF_0010usize), this as u32);
    change_state(this, platform::rel(0x80B7_7810u32));
    1
}

/// While active, rebuilds the model matrix from the position and angles.
///
/// # Original (untabled)
/// - Address: `0x80AF0F60` (`d_enemiesNP`), 328 bytes.
pub unsafe fn update_model_80af0f60(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    if read_u16(this + 0x674) == 0 {
        return 1;
    }
    if read_u16(this + 0x670) == 2 {
        return 1;
    }
    let z = read_f32(this + 0xB4);
    let y = read_f32(this + 0xB0);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 32, x);
    let turn = read_u16(0x8042_9E82);
    write_f32(stack + 36, y);
    write_f32(stack + 40, z);
    write_u16(stack + 12, read_u16(this + 0x100));
    write_u16(stack + 14, read_u16(this + 0x102));
    write_u16(stack + 16, read_u16(this + 0x104));
    write_u16(stack + 14, turn);
    call3(0x8006_4AF0, (stack + 32) as u32, (stack + 12) as u32, 1);
    let pos_y = read_f32(stack + 36);
    let lift = read_f32(platform::rel(0x80B3_12FCusize));
    let pos_z = read_f32(stack + 40);
    let new_y = fadds(f64::from(lift), f64::from(pos_y));
    let pos_x = read_f32(stack + 32);
    platform::guest_fn!(0x801C_0BD0u32, fn(u32, f32, f32, f32))(
        (this + 0x7C) as u32,
        pos_x,
        new_y,
        pos_z,
    );
    write_u16(stack + 8, read_u16(stack + 14));
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    write_u16(stack + 4, read_u16(stack + 12));
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    write_u16(stack, read_u16(stack + 16));
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let scale_z = read_f32(this + 0x46C);
    let scale_y = read_f32(this + 0x468);
    let scale_x = read_f32(this + 0x464);
    write_f32(stack + 20, scale_x);
    write_f32(stack + 24, scale_y);
    write_f32(stack + 28, scale_z);
    call2(0x8016_A150, (this + 0x544) as u32, (stack + 20) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let update = method_at(this + 0x544, 0x14);
    call1(update, (this + 0x544) as u32);
    1
}

/// Turns the model's own rotation by an angle field (in quarter-degrees of 90) about z.
unsafe fn add_joint_roll(model_angle: usize, joint: u32, stack: usize) {
    let degrees = i32::from(read_u16(model_angle) as i16) * 90 / 16384;
    let degrees = degrees as f32;
    call2(0x8024_1710, joint, stack as u32);
    let roll = read_f32(stack + 8);
    write_f32(stack + 8, fadds(f64::from(roll), f64::from(degrees)));
    call2(0x8024_1AA0, joint, stack as u32);
}

/// Joint callback: adds the stored angles to the two named joints.
///
/// # Original (untabled)
/// - Address: `0x80AF4440` (`d_enemiesNP`), 360 bytes.
pub unsafe fn joint_callback_80af4440(this: usize, _arg4: u32, arg5: u32, arg6: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let entry = call2(0x8023_B300, arg6, _arg4);
    let offset = read_u32(entry as usize + 0x8);
    let name = if offset != 0 {
        entry.wrapping_add(offset)
    } else {
        0
    };
    if call2(0x802E_1AB4, name, platform::rel(0x80B6_2C9Cu32)) == 0 {
        let model = read_u32(this + 0x4) as usize;
        add_joint_roll(model + 0x7A4, arg5, stack);
    } else {
        let name = if offset != 0 {
            entry.wrapping_add(offset)
        } else {
            0
        };
        if call2(0x802E_1AB4, name, platform::rel(0x80B6_2CA4u32)) == 0 {
            let model = read_u32(this + 0x4) as usize;
            add_joint_roll(model + 0x7AA, arg5, stack);
        }
    }
}

/// Creates the tile actor: builds its rectangle and flags from the settings.
///
/// # Original (untabled)
/// - Address: `0x80AF5430` (`d_enemiesNP`), 704 bytes.
pub unsafe fn create_80af5430(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let param = read_u32(this + 0x4);
    let course = read_u32(0x8042_A1C8) as usize;
    let area = u32::from(read_u8(course + 0x120E));
    let high = ((param >> 4) & 0xF) as f32;
    let factor = read_f32(platform::rel(0x80B3_1418usize));
    let stage = read_u32(0x8042_9E98);
    let area_data = stage.wrapping_add(area.wrapping_mul(944));
    let scaled = (f64::from(factor) * f64::from(high)) as f32;
    let present = read_u32(area_data as usize + 0x2C);
    let offset_x = fadds(f64::from(scaled), f64::from((param & 0xF) as f32));
    let lookup = if present != 0 { area_data } else { 0 };
    let index = u32::from(read_u8(this + 0x349));
    let rect = call3(0x8008_E410, lookup, index, 0) as usize;
    let top = read_u16(rect + 2);
    let tall = param & 0xF000_0000 != 0;
    write_f32(stack + 0x30, u32::from(top) as f32);
    let sum = u32::from(read_u16(rect + 2)) + u32::from(read_u16(rect + 6));
    write_f32(stack + 0x34, sum as i32 as f32);
    write_f32(stack + 0x38, u32::from(read_u16(rect)) as f32);
    let sum = u32::from(read_u16(rect)) + u32::from(read_u16(rect + 4));
    write_f32(stack + 0x3C, sum as i32 as f32);
    let x = read_f32(this + 0xAC);
    write_f32(stack + 0x2C, x);
    if tall {
        let left = fsubs(f64::from(x), f64::from(offset_x));
        write_f32(stack + 0x28, x);
        write_f32(stack + 0x20, left);
        let sum = u32::from(read_u16(rect)) + u32::from(read_u16(rect + 4));
        write_u16(stack + 0x40, 64);
        let right = sum as i32 as f32;
        write_f32(stack + 0x2C, right);
        write_f32(stack + 0x24, right);
        if param & 0x1000 == 0 {
            write_u16(stack + 0x40, 64 | 0x100);
        }
    } else {
        let left = read_u16(rect);
        let width = read_f32(platform::rel(0x80B3_1418usize));
        let edge = fadds(f64::from(width), f64::from(x));
        write_u16(stack + 0x40, 128);
        let left = u32::from(left) as f32;
        let edge = fadds(f64::from(edge), f64::from(offset_x));
        write_f32(stack + 0x28, left);
        write_f32(stack + 0x20, left);
        write_f32(stack + 0x24, edge);
        if param & 0x1000 == 0 {
            write_u16(stack + 0x40, 128 | 0x200);
        }
    }
    let speed = (param >> 24) & 0xF;
    let bit = if speed == 0 {
        0x1000
    } else if speed == 1 {
        0x2000
    } else if speed == 2 {
        0x4000
    } else {
        0
    };
    if bit != 0 {
        let flags = read_u16(stack + 0x40);
        write_u16(stack + 0x40, flags | bit);
    }
    if read_u16(this + 0x8) == 0x14F {
        let rise = read_f32(platform::rel(0x80B3_141Cusize));
        let y = read_f32(this + 0xB0);
        let drop = read_f32(platform::rel(0x80B3_1420usize));
        let kind = (param >> 8) & 0xF;
        let upper = fadds(f64::from(rise), f64::from(y));
        write_f32(stack + 0x1C, drop);
        let manager = read_u32(0x8042_9DD0);
        write_f32(stack + 0x18, upper);
        let layer = u32::from(read_u8(this + 0x349));
        call5(0x8007_D930, manager, stack as u32, layer, 4, kind);
    }
    if read_u16(this + 0x8) == 0x150 {
        let drop = read_f32(platform::rel(0x80B3_1420usize));
        write_f32(stack + 0x18, drop);
        let rise = read_f32(platform::rel(0x80B3_141Cusize));
        let kind = (param >> 8) & 0xF;
        let y = read_f32(this + 0xB0);
        let manager = read_u32(0x8042_9DD0);
        write_f32(stack + 0x1C, fsubs(f64::from(y), f64::from(rise)));
        let layer = u32::from(read_u8(this + 0x349));
        call5(0x8007_D930, manager, stack as u32, layer, 5, kind);
    }
    let dirty = read_u32(0x8042_9D14) as usize;
    if dirty != 0 {
        let flags = read_u8(dirty);
        write_u8(dirty, flags | 1);
    }
    1
}

/// Creates the column: sizes it from the segment count and spawns the segments.
///
/// # Original (untabled)
/// - Address: `0x80AF9FD0` (`d_enemiesNP`), 436 bytes.
pub unsafe fn create_80af9fd0(this: usize) -> u32 {
    let param = read_u32(this + 0x4);
    let zero = read_f32(platform::rel(0x80B3_163Cusize));
    let count = (param & 7) + 2;
    let factor = read_f32(platform::rel(0x80B3_1638usize));
    let height = read_f32(platform::rel(0x80B3_1634usize));
    let count_f = count as i32 as f32;
    let tall = (f64::from(height) * f64::from(count_f)) as f32;
    write_u32(this + 0x524, count);
    let scale = read_f32(platform::rel(0x80B3_1640usize));
    let half = (f64::from(tall) * f64::from(factor)) as f32;
    write_f32(this + 0xD0, zero);
    let tall = (f64::from(height) * f64::from(count_f)) as f32;
    let value_84 = read_f32(platform::rel(0x80B3_1644usize));
    let value_88 = read_f32(platform::rel(0x80B3_1648usize));
    write_f32(this + 0xD4, half);
    let speed_y = (f64::from(tall) * f64::from(factor)) as f32;
    write_f32(this + 0xD8, zero);
    write_f32(this + 0x320, zero);
    write_f32(this + 0x324, speed_y);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    write_f32(this + 0x114, value_84);
    write_f32(this + 0xF4, zero);
    write_f32(this + 0xF8, value_88);
    write_f32(this + 0xFC, zero);
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let value_8c = read_f32(platform::rel(0x80B3_164Cusize));
    let base = read_f32(0x8042_BB08);
    let origin = read_f32(0x8042_BB0C);
    let top = fadds(f64::from(value_8c), f64::from(base));
    write_u8(this + 0x348, side as u8);
    write_f32(this + 0x338, origin);
    write_f32(this + 0x33C, origin);
    write_f32(this + 0x340, top);
    write_f32(this + 0x344, top);
    if call1(platform::rel(0x80AF_A2E0usize), this as u32) == 0 {
        call1(0x8016_2510, this as u32);
        return 0;
    }
    write_u32(this + 0x528, 0);
    let mut bit = 1u32;
    let mut index = 0i32;
    while index < read_u32(this + 0x524) as i32 {
        let mask = read_u32(this + 0x528);
        index += 1;
        write_u32(this + 0x528, mask | bit);
        bit <<= 1;
    }
    write_u8(this + 0x534, 0);
    let global = read_u32(0x8042_9F10) as usize;
    if read_u32(global + 0x174) as i32 > 0 {
        call1(platform::rel(0x80AF_B8F0usize), this as u32);
        write_u8(this + 0x534, 1);
    }
    change_state(this, platform::rel(0x80B7_7DB8u32));
    1
}

/// Tells each child segment which way the hit came from, then collapses.
///
/// # Original (untabled)
/// - Address: `0x80AFAC80` (`d_enemiesNP`), 256 bytes.
pub unsafe fn start_collapse_80afac80(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let source = read_u32(arg5 + 0x4) as usize;
    let x = read_f32(this + 0xAC);
    let source_x = read_f32(source + 0xAC);
    let from_left = u32::from(!(x >= source_x));
    call1(platform::rel(0x80AF_A480usize), this as u32);
    let mut node = call1(0x8016_25B0, this as u32) as usize;
    while node != 0 {
        if read_u16(node + 0x8) == 0x93 && read_u32(node + 0x5D0) != 0 {
            call2(platform::rel(0x80AF_D280usize), node as u32, from_left);
            let get_layer = method_at(source + 0x60, 0x6C);
            let layer = call1(get_layer, source as u32) as usize;
            let value = read_u8(layer);
            write_u8(node + 0x38D, value);
        }
        node = call1(0x8016_25D0, node as u32) as usize;
    }
    let flags = read_u32(this + 0x120);
    write_u8(this + 0x390, 1);
    write_u32(this + 0x120, flags & !0x10);
    change_state(this, platform::rel(0x80B7_7EB8u32));
    1
}

/// In one state, clears the scale of every child segment.
///
/// # Original (untabled)
/// - Address: `0x80AFAF20` (`d_enemiesNP`), 192 bytes.
pub unsafe fn hide_segments_80afaf20(this: usize) {
    if state_is(this, platform::rel(0x80B7_7E38u32)) {
        let mut node = call1(0x8016_25B0, this as u32) as usize;
        let zero = read_f32(platform::rel(0x80B3_1668usize));
        while node != 0 {
            if read_u16(node + 0x8) == 0x93 && node != 0 {
                write_f32(node + 0xDC, zero);
                write_f32(node + 0xE0, zero);
                write_f32(node + 0xE4, zero);
            }
            node = call1(0x8016_25D0, node as u32) as usize;
        }
    }
}

/// Moves all the snake block's segments to the shake offset.
///
/// # Original (untabled)
/// - Address: `0x80B04900` (`d_enemiesNP`), 184 bytes.
pub unsafe fn update_matrices_80b04900(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let zero = read_f32(platform::rel(0x80B3_1A58usize));
    write_f32(stack, zero);
    write_f32(stack + 4, zero);
    write_f32(stack + 8, zero);
    let shake = read_u16(this + 0x2B24) as i16;
    if shake > 0 {
        let offset = ((shake as u32) << 1) & 4;
        let amount = read_f32(platform::rel(0x80B3_1A90usize) + offset as usize);
        write_f32(stack, fadds(f64::from(zero), f64::from(amount)));
    }
    call2(
        platform::rel(0x80B0_41A0usize),
        (this + 0x540) as u32,
        stack as u32,
    );
    call2(
        platform::rel(0x80B0_41A0usize),
        (this + 0x6FC) as u32,
        stack as u32,
    );
    let mut segment = this + 0x8B8;
    let mut index = 0i32;
    while index < read_u32(this + 0x2B18) as i32 {
        call2(
            platform::rel(0x80B0_41A0usize),
            segment as u32,
            stack as u32,
        );
        segment += 440;
        index += 1;
    }
    1
}

/// Puts the head, tail and segments of the snake block back at their start positions.
///
/// # Original (untabled)
/// - Address: `0x80B05C50` (`d_enemiesNP`), 392 bytes.
pub unsafe fn reset_positions_80b05c50(this: usize) {
    let table = platform::rel(0x80B7_8650usize);
    if read_u8(platform::rel(0x80B7_8648usize)) == 0 {
        let zero = read_f32(platform::rel(0x80B3_1A58usize));
        let step = read_f32(platform::rel(0x80B3_1A5Cusize));
        let back = read_f32(platform::rel(0x80B3_1AB0usize));
        let down = read_f32(platform::rel(0x80B3_1AB4usize));
        write_f32(table, zero);
        write_f32(table + 0x4, zero);
        write_f32(table + 0x8, step);
        write_f32(table + 0xC, back);
        write_f32(table + 0x10, zero);
        write_f32(table + 0x14, down);
        write_f32(table + 0x18, zero);
        write_f32(table + 0x1C, zero);
        write_f32(table + 0x20, zero);
        write_f32(table + 0x24, zero);
        write_u8(platform::rel(0x80B7_8648usize), 1);
    }
    let head_x = read_f32(this + 0x5E4);
    let head_y = read_f32(this + 0x5E8);
    let head_z = read_f32(this + 0x5EC);
    let tail_x = read_f32(this + 0x7A0);
    let tail_y = read_f32(this + 0x7A4);
    let tail_z = read_f32(this + 0x7A8);
    write_f32(this + 0x5FC, head_x);
    write_f32(this + 0x600, head_y);
    write_f32(this + 0x604, head_z);
    write_f32(this + 0x7B8, tail_x);
    write_f32(this + 0x7BC, tail_y);
    write_f32(this + 0x7C0, tail_z);
    let mut segment = this + 0x8B8;
    let mut index = 0i32;
    while index < read_u32(this + 0x2B18) as i32 {
        let x = read_f32(segment + 0xA4);
        index += 1;
        write_f32(segment + 0xBC, x);
        let y = read_f32(segment + 0xA8);
        write_f32(segment + 0xC0, y);
        let z = read_f32(segment + 0xAC);
        write_f32(segment + 0xC4, z);
        segment += 440;
    }
    let mut order = read_u32(this + 0x6EC);
    let mut segment = this + 0x8B8;
    let mut index = 0i32;
    while index < read_u32(this + 0x2B18) as i32 {
        write_u32(segment + 0x1AC, order);
        order = order.wrapping_sub(1);
        segment += 440;
        index += 1;
    }
    write_u32(this + 0x8A8, order);
    let path = read_u32(this + 0x2B1C) as usize;
    let step = read_u32(this + 0x2B20) as usize;
    let mut segment = this + 0x8B8;
    let zero = read_f32(platform::rel(0x80B3_1A58usize));
    // observed 0x80B05D6C: `lbzx`, so the sum wraps at 32 bits.
    let direction = read_u8((path as u32).wrapping_add(step as u32) as usize) as i8 as i32 as u32;
    write_f32(this + 0x5F8, zero);
    let entry = (table as u32).wrapping_add(direction << 3) as usize;
    let x = read_f32(entry);
    let y = read_f32(entry + 4);
    write_f32(this + 0x5F0, x);
    write_f32(this + 0x5F4, y);
    write_f32(this + 0x7AC, x);
    write_f32(this + 0x7B0, y);
    write_f32(this + 0x7B4, zero);
    let mut index = 0i32;
    while index < read_u32(this + 0x2B18) as i32 {
        write_f32(segment + 0xB0, x);
        index += 1;
        write_f32(segment + 0xB4, y);
        write_f32(segment + 0xB8, zero);
        segment += 440;
    }
}

/// Zeroes the speed of the head, tail and every segment.
unsafe fn stop_segments(this: usize, zero: f32) {
    write_f32(this + 0x5F0, zero);
    write_f32(this + 0x5F4, zero);
    write_f32(this + 0x5F8, zero);
    write_f32(this + 0x7AC, zero);
    write_f32(this + 0x7B0, zero);
    write_f32(this + 0x7B4, zero);
    let mut segment = this + 0x8B8;
    let mut index = 0i32;
    while index < read_u32(this + 0x2B18) as i32 {
        write_f32(segment + 0xB0, zero);
        index += 1;
        write_f32(segment + 0xB4, zero);
        write_f32(segment + 0xB8, zero);
        segment += 440;
    }
}

/// Clears `+0x2B30` and stops all the snake block's parts.
///
/// # Original (untabled)
/// - Address: `0x80B05E90` (`d_enemiesNP`), 92 bytes.
pub unsafe fn stop_and_clear_80b05e90(this: usize) {
    let zero = read_f32(platform::rel(0x80B3_1A58usize));
    write_u32(this + 0x2B30, 0);
    stop_segments(this, zero);
}

/// Stops all the snake block's parts.
///
/// # Original (untabled)
/// - Address: `0x80B060B0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn stop_80b060b0(this: usize) {
    let zero = read_f32(platform::rel(0x80B3_1A58usize));
    stop_segments(this, zero);
}

/// Creates the star coin from its settings, unless already collected.
///
/// # Original (untabled)
/// - Address: `0x80B06BA0` (`d_enemiesNP`), 1092 bytes.
pub unsafe fn create_80b06ba0(this: usize) -> u32 {
    let profile = read_u16(this + 0x8);
    write_u32(this + 0x690, 0);
    if profile == 0x3E {
        write_u32(this + 0x690, 1);
    } else if profile == 0x3F {
        write_u32(this + 0x690, 2);
    }
    let y = read_f32(this + 0xB0);
    let mut hidden = 0u32;
    let drop = read_f32(platform::rel(0x80B3_1B60usize));
    let mode = read_u32(this + 0x690);
    let home_y = read_f32(this + 0xB0);
    let low_y = fsubs(f64::from(y), f64::from(drop));
    let home_x = read_f32(this + 0xAC);
    let home_z = read_f32(this + 0xB4);
    write_f32(this + 0x680, home_x);
    let param = read_u32(this + 0x4);
    write_f32(this + 0x684, home_y);
    write_f32(this + 0x688, home_z);
    write_f32(this + 0xB0, low_y);
    write_u32(this + 0x6B4, 0);
    if mode == 0 {
        write_u32(this + 0x6A0, (param >> 4) & 0xF);
        hidden = (param >> 28) & 1;
        write_u32(this + 0x6B4, (param >> 29) & 1);
    } else if mode == 1 {
        let flip = param & 0xF;
        let index = ((param >> 4) & 7) as usize;
        let speed = read_f32(platform::rel(0x80B3_1B30usize) + index * 4);
        write_u32(this + 0x698, flip);
        write_f32(this + 0x69C, speed);
        if flip != 0 {
            write_f32(this + 0x69C, -speed);
        }
    } else if mode == 2 {
        let count = (param >> 4) & 7;
        write_u32(this + 0x6D4, param & 0xF);
        write_u8(this + 0x6D8, (param >> 28) as u8);
        write_f32(this + 0x6CC, count as f32);
    }
    let course = read_u32(0x8042_A1C8) as usize;
    let manager = read_u32(0x8042_9F30);
    let area = u32::from(read_u8(course + 0x120E));
    let x = read_f32(this + 0x680);
    let y = read_f32(this + 0x684);
    let taken =
        platform::guest_fn!(0x800B_0FD0u32, fn(u32, u32, f32, f32) -> u32)(manager, area, x, y);
    if taken & 0xFFFF != 0 {
        if hidden == 0 {
            let dirty = read_u32(0x8042_9D14) as usize;
            let flags = read_u8(dirty);
            write_u8(dirty, flags | 1);
        }
        return 2;
    }
    let slot = (param >> 8) & 0xF;
    write_u32(this + 0x6AC, slot);
    write_u32(this + 0x6A8, 0);
    if call1(platform::rel(0x80B0_73D0usize), slot) != 0 {
        write_u32(this + 0x6A8, 1);
    }
    let slot = read_u32(this + 0x6AC);
    if call1(platform::rel(0x80B0_73A0usize), slot) != 0 {
        return 2;
    }
    call1(platform::rel(0x80B0_7470usize), this as u32);
    let x = read_f32(this + 0xAC);
    let half = read_f32(platform::rel(0x80B3_1B64usize));
    let mode = read_u32(this + 0x690);
    let new_x = fadds(f64::from(x), f64::from(half));
    write_u32(this + 0x6A4, (param >> 20) & 0xF);
    write_f32(this + 0xAC, new_x);
    if mode == 1 {
        let y = read_f32(this + 0xB0);
        let other = read_f32(platform::rel(0x80B3_1B68usize));
        write_f32(this + 0xB0, fsubs(f64::from(y), f64::from(other)));
    } else {
        let y = read_f32(this + 0xB0);
        write_f32(this + 0xB0, fsubs(f64::from(y), f64::from(half)));
    }
    let depth = if read_u8(0x8042_9D28) != 0 {
        0x80B3_1B6Cusize
    } else if read_u32(this + 0x690) == 0 && param & 0xF != 0 {
        0x80B3_1B70
    } else {
        0x80B3_1B74
    };
    let z = read_f32(platform::rel(depth));
    write_f32(this + 0xB4, z);
    write_u32(this + 0x6B0, (param >> 12) & 0xF);
    let large = (param >> 16) & 0xF;
    let x = read_f32(this + 0xAC);
    let angle = read_u16(0x8042_9E82);
    let scale = read_f32(platform::rel(0x80B3_1B78usize));
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_u16(this + 0x102, angle);
    write_u16(this + 0x6BE, 0);
    write_u8(this + 0x6C2, 0xFF);
    write_u8(this + 0x6C5, 0);
    write_u8(this + 0x6C6, 0);
    write_u32(this + 0x6C8, 0);
    write_u32(this + 0x510, 0);
    write_f32(this + 0x674, x);
    write_f32(this + 0x678, y);
    write_f32(this + 0x67C, z);
    write_f32(this + 0xDC, scale);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    let record = if large != 0 {
        0x80B3_1B08u32
    } else {
        0x80B3_1AE4
    };
    call3(
        0x8008_C3E0,
        (this + 0x148) as u32,
        this as u32,
        platform::rel(record),
    );
    call1(0x8008_C330, (this + 0x148) as u32);
    let style = read_u32(this + 0x6B0);
    if style != 0 {
        if style == 2 {
            let z = read_f32(platform::rel(0x80B3_1B74usize));
            write_f32(this + 0xB4, z);
        } else {
            let z = read_f32(platform::rel(0x80B3_1B6Cusize));
            write_f32(this + 0xB4, z);
            let priority = read_u8(0x8042_BB18usize.wrapping_add(style as usize));
            write_u8(this + 0x1E7, priority);
        }
    }
    let flag = read_u8(0x8042_9D18);
    write_u16(this + 0x6BC, u16::from(flag));
    if flag != 0 && read_u32(this + 0x6A4) == 0 {
        write_u8(this + 0x6C4, 54);
    } else {
        write_u8(this + 0x6C4, 0);
    }
    let mode = read_u32(this + 0x690);
    let speed_x = read_f32(platform::rel(0x80B3_1B7Cusize));
    let speed_y = read_f32(platform::rel(0x80B3_1B64usize));
    write_f32(this + 0x320, speed_x);
    write_f32(this + 0x324, speed_y);
    if mode == 1 {
        call1(platform::rel(0x80B0_72F0usize), this as u32);
    } else if mode == 2 {
        if read_u32(this + 0x6D4) <= 1 {
            let x = read_f32(this + 0xAC);
            write_f32(this + 0x6D0, x);
        } else {
            let y = read_f32(this + 0xB0);
            write_f32(this + 0x6D0, y);
        }
        let speed_x = read_f32(platform::rel(0x80B3_1B50usize));
        let speed_y = read_f32(platform::rel(0x80B3_1B54usize));
        let max_y = read_f32(platform::rel(0x80B3_1B5Cusize));
        let max_x = read_f32(platform::rel(0x80B3_1B58usize));
        write_f32(this + 0x320, speed_x);
        write_f32(this + 0x324, speed_y);
        write_f32(this + 0x318, max_x);
        write_f32(this + 0x31C, max_y);
        let partner = call1(platform::rel(0x80B0_71E0usize), this as u32);
        if partner != 0 {
            call2(platform::rel(0x80B0_7240usize), this as u32, partner);
            call1(platform::rel(0x80B0_7250usize), this as u32);
        } else {
            change_state(this, platform::rel(0x80B7_8688u32));
            return 1;
        }
    }
    change_state(this, platform::rel(0x80B7_86C8u32));
    1
}

/// Plays `sound` at the screen centre, with the volume the actor's `+0x2B0` method gives.
unsafe fn play_centre_sound(this: usize, sound: u32, absolute: bool, stack: usize) {
    let centre_x = platform::guest_fn!(0x800B_30C0u32, fn() -> f32)();
    write_f32(stack + 8, centre_x);
    let centre_y = platform::guest_fn!(0x800B_30E0u32, fn() -> f32)();
    write_f32(stack + 12, centre_y);
    let z = read_f32(this + 0xB4);
    write_f32(stack + 16, z);
    let method = method_at(this + 0x60, 0x2B0);
    let mut volume = platform::guest_fn!(method, fn(u32) -> f32)(this as u32);
    if absolute {
        volume = volume.abs();
    }
    let manager = read_u32(0x8042_9D60);
    let volume = crate::rel_fill::fctiwz(volume) as i16 as i32 as u32;
    call2(0x8006_A4B0, stack as u32, (stack + 8) as u32);
    call5(0x8019_8FC0, manager, sound, stack as u32, volume, 0);
}

/// Plays sound 747 with the magnitude of the actor's speed as volume.
///
/// # Original (untabled)
/// - Address: `0x80B08AA0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn play_move_sound_80b08aa0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    play_centre_sound(this, 747, true, locals.as_mut_ptr() as usize);
}

/// Plays sound 749 with the actor's speed as volume.
///
/// # Original (untabled)
/// - Address: `0x80B08BF0` (`d_enemiesNP`), 148 bytes.
pub unsafe fn play_stop_sound_80b08bf0(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    play_centre_sound(this, 749, false, locals.as_mut_ptr() as usize);
}

/// Moves the pile left to its stop, waits, then moves it on.
///
/// # Original (untabled)
/// - Address: `0x80B08D20` (`d_enemiesNP`), 308 bytes.
pub unsafe fn move_left_80b08d20(this: usize) {
    let phase = read_u32(this + 0x360);
    if phase == 1 {
        actor_call(this, 0x2B4);
        let x = read_f32(this + 0xAC);
        let speed = read_f32(this + 0x10C);
        let home = read_f32(this + 0x5E4);
        let distance = read_f32(platform::rel(0x80B3_1C50usize));
        let new_x = fsubs(f64::from(x), f64::from(speed));
        let stop = fsubs(f64::from(home), f64::from(distance));
        write_f32(this + 0xAC, new_x);
        if new_x <= stop {
            let zero = read_f32(platform::rel(0x80B3_1C3Cusize));
            write_u16(this + 0x500, 60);
            write_f32(this + 0x10C, zero);
            write_f32(this + 0xAC, stop);
            write_u32(this + 0x360, 2);
        }
    } else if phase == 2 {
        if read_u16(this + 0x500) == 0 {
            write_u32(this + 0x360, 3);
        }
    } else if phase == 3 {
        actor_call(this, 0x2B4);
        let x = read_f32(this + 0xAC);
        let speed = read_f32(this + 0x10C);
        write_f32(this + 0xAC, fsubs(f64::from(x), f64::from(speed)));
        call1(platform::rel(0x80B0_89F0usize), this as u32);
        let home = read_f32(this + 0x5E4);
        let distance = read_f32(platform::rel(0x80B3_1C54usize));
        let x = read_f32(this + 0xAC);
        let stop = fsubs(f64::from(home), f64::from(distance));
        if x <= stop {
            let wait = read_u32(this + 0x698);
            write_f32(this + 0xAC, stop);
            write_u16(this + 0x500, wait as u16);
            change_state(this, 0x8035_3C24);
        }
    }
}

/// Same as [`play_move_sound_80b08aa0`].
///
/// # Original (untabled)
/// - Address: `0x80B09920` (`d_enemiesNP`), 156 bytes.
pub unsafe fn play_move_sound_80b09920(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    play_centre_sound(this, 747, true, locals.as_mut_ptr() as usize);
}

/// Same as [`play_stop_sound_80b08bf0`].
///
/// # Original (untabled)
/// - Address: `0x80B09A70` (`d_enemiesNP`), 148 bytes.
pub unsafe fn play_stop_sound_80b09a70(this: usize) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    play_centre_sound(this, 749, false, locals.as_mut_ptr() as usize);
}

/// Moves the pile right to its stop, waits, then moves it on.
///
/// # Original (untabled)
/// - Address: `0x80B09BA0` (`d_enemiesNP`), 308 bytes.
pub unsafe fn move_right_80b09ba0(this: usize) {
    let phase = read_u32(this + 0x360);
    if phase == 1 {
        actor_call(this, 0x2B4);
        let x = read_f32(this + 0xAC);
        let speed = read_f32(this + 0x10C);
        let distance = read_f32(platform::rel(0x80B3_1CE0usize));
        let home = read_f32(this + 0x5E4);
        let new_x = fadds(f64::from(x), f64::from(speed));
        let stop = fadds(f64::from(distance), f64::from(home));
        write_f32(this + 0xAC, new_x);
        if new_x >= stop {
            let zero = read_f32(platform::rel(0x80B3_1CCCusize));
            write_u16(this + 0x500, 60);
            write_f32(this + 0x10C, zero);
            write_f32(this + 0xAC, stop);
            write_u32(this + 0x360, 2);
        }
    } else if phase == 2 {
        if read_u16(this + 0x500) == 0 {
            write_u32(this + 0x360, 3);
        }
    } else if phase == 3 {
        actor_call(this, 0x2B4);
        let x = read_f32(this + 0xAC);
        let speed = read_f32(this + 0x10C);
        write_f32(this + 0xAC, fadds(f64::from(x), f64::from(speed)));
        call1(platform::rel(0x80B0_9870usize), this as u32);
        let distance = read_f32(platform::rel(0x80B3_1CE4usize));
        let home = read_f32(this + 0x5E4);
        let x = read_f32(this + 0xAC);
        let stop = fadds(f64::from(distance), f64::from(home));
        if x >= stop {
            let wait = read_u32(this + 0x698);
            write_f32(this + 0xAC, stop);
            write_u16(this + 0x500, wait as u16);
            change_state(this, 0x8035_3C24);
        }
    }
}
