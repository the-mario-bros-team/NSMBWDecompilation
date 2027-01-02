//! `d_enemiesNP` functions with loops, shared tails and other odd shapes, written by hand (batch 17).

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{
    call1, call2, call3, call4, call5, call6, fadds, read_f32, read_u16, read_u32, read_u8,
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

/// Creates the ghost from its settings: collision, scale, animations and first state.
///
/// # Original (untabled)
/// - Address: `0x80B0BBF0` (`d_enemiesNP`), 648 bytes.
pub unsafe fn create_80b0bbf0(this: usize) -> u32 {
    if read_u16(this + 0x8) == 0xB0 {
        write_u32(this + 0x9D0, 0);
    } else {
        write_u32(this + 0x9D0, 1);
        let manager = read_u32(0x8042_9F10);
        let depth = platform::guest_fn!(0x800A_76E0u32, fn(u32) -> f32)(manager);
        write_f32(this + 0xB4, depth);
    }
    call1(platform::rel(0x80B0_C900usize), this as u32);
    let param = read_u32(this + 0x4);
    let size = param & 0xF;
    write_u32(this + 0x9D8, (param >> 4) & 0xF);
    write_u32(this + 0x9D4, size);
    if size > 1 {
        write_u32(this + 0x9D4, 1);
    }
    call3(
        0x8008_C3E0,
        (this + 0x148) as u32,
        this as u32,
        platform::rel(0x80B3_1DE8u32),
    );
    let side = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let big = read_u32(this + 0x9D0);
    write_u8(this + 0x348, side as u8);
    write_u8(this + 0x36D, 0);
    if big == 1 {
        let scale = read_f32(platform::rel(0x80B3_1E30usize));
        let zero = read_f32(platform::rel(0x80B3_1E34usize));
        let centre_y = read_f32(platform::rel(0x80B3_1E38usize));
        let value_84 = read_f32(platform::rel(0x80B3_1E3Cusize));
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        write_f32(this + 0xD0, zero);
        write_f32(this + 0xD4, centre_y);
        write_f32(this + 0xD8, zero);
        write_f32(this + 0x978, zero);
        write_f32(this + 0x97C, value_84);
    } else {
        let scale = read_f32(platform::rel(0x80B3_1DD4usize));
        let manager = read_u32(0x8042_9F10) as usize;
        let zero = read_f32(platform::rel(0x80B3_1E34usize));
        let number = read_u16(manager + 0x13C);
        write_u8(this + 0x9E6, number as u8);
        let centre_y = read_f32(platform::rel(0x80B3_1E38usize));
        let manager = read_u32(0x8042_9F10) as usize;
        let number = read_u16(manager + 0x13C);
        write_u16(manager + 0x13C, number.wrapping_add(1) & 7);
        write_f32(this + 0xDC, scale);
        write_f32(this + 0xE0, scale);
        write_f32(this + 0xE4, scale);
        write_f32(this + 0xD0, zero);
        write_f32(this + 0xD4, centre_y);
        write_f32(this + 0xD8, zero);
        write_f32(this + 0x978, zero);
        write_f32(this + 0x97C, zero);
    }
    let side = read_u8(this + 0x348) as usize;
    let factor = read_f32(platform::rel(0x80B3_1E40usize));
    let scale_x = read_f32(this + 0xDC);
    let scale_y = read_f32(this + 0xE0);
    let angle = read_u16(0x8042_C1A4 + side * 2);
    let value_980 = (f64::from(factor) * f64::from(scale_x)) as f32;
    let value_984 = (f64::from(factor) * f64::from(scale_y)) as f32;
    write_u8(this + 0x1E6, 1);
    write_f32(this + 0x980, value_980);
    write_f32(this + 0x984, value_984);
    write_u16(this + 0x102, angle);
    call1(0x8008_C330, (this + 0x148) as u32);
    let value_978 = read_f32(this + 0x978);
    let value_97c = read_f32(this + 0x97C);
    let value_980 = read_f32(this + 0x980);
    let value_984 = read_f32(this + 0x984);
    write_f32(this + 0x164, value_978);
    write_f32(this + 0x168, value_97c);
    write_f32(this + 0x16C, value_980);
    write_f32(this + 0x170, value_984);
    call3(
        0x8008_C3E0,
        (this + 0x8D4) as u32,
        this as u32,
        platform::rel(0x80B3_1E0Cu32),
    );
    let flag = read_u8(0x8042_9D28);
    write_u8(this + 0x974, flag);
    call1(0x8008_C330, (this + 0x8D4) as u32);
    if read_u32(this + 0x9D8) != 0 {
        let top = read_f32(0x8042_BB08);
        let left = read_f32(platform::rel(0x80B3_1E44usize));
        let right = read_f32(0x8042_BB0C);
        write_f32(this + 0x338, left);
        write_f32(this + 0x33C, right);
        write_f32(this + 0x340, top);
        write_f32(this + 0x344, top);
    }
    let flags = read_u32(this + 0x120);
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let z = read_f32(this + 0xB4);
    write_f32(this + 0x994, x);
    write_f32(this + 0x998, y);
    write_f32(this + 0x99C, z);
    write_u32(this + 0x9B4, 0);
    write_u16(this + 0x9E2, 2);
    write_u32(this + 0x9C4, 4);
    write_u32(this + 0x9B0, 1);
    write_u32(this + 0x380, 0);
    write_u32(this + 0x120, flags | 0x8);
    change_state(this, platform::rel(0x80B7_8948u32));
    let speed = read_f32(platform::rel(0x80B3_1E34usize));
    write_f32(this + 0x320, speed);
    write_f32(this + 0x324, speed);
    1
}

/// Collision: when the other actor's kind byte is 3, pushes the pair apart.
///
/// The second and third functions of the listing are not part of this one.
///
/// # Original (untabled)
/// - Address: `0x80B0C100` (`d_enemiesNP`), 40 bytes.
pub unsafe fn hit_callback_80b0c100(this: usize, arg4: usize) {
    let other = read_u32(arg4 + 0x4) as usize;
    let owner = read_u32(this + 0x4);
    if read_u8(other + 0x38C) != 3 {
        return;
    }
    call3(
        platform::rel(0x80B0_C1A0usize),
        owner,
        this as u32,
        arg4 as u32,
    );
}

/// In one player state, does the normal hit check only when the hit is wide enough.
///
/// # Original (untabled)
/// - Address: `0x80B101F0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn hit_check_80b101f0(this: usize, arg4: usize, arg5: usize) {
    let other = read_u32(arg5 + 0x4) as usize;
    let first = read_f32(arg4 + 0x50);
    if read_u32(other + 0x1090) == 3 {
        let limit = read_f32(platform::rel(0x80B3_2004usize));
        if first.abs() < limit {
            return;
        }
        if read_f32(arg4 + 0x70).abs() < limit {
            return;
        }
    }
    call3(0x8009_5C20, this as u32, arg4 as u32, arg5 as u32);
}

/// Watches the carried spiked ball and breaks the ice around the one that reached its state.
///
/// # Original (untabled)
/// - Address: `0x80B120D0` (`d_enemiesNP`), 284 bytes.
pub unsafe fn execute_80b120d0(this: usize) -> u32 {
    let mut found = 0usize;
    if read_u32(this + 0x5E8) != 0 {
        let mut node = call1(0x8016_25B0, this as u32) as usize;
        while node != 0 {
            if read_u16(node + 0x8) == 0x19B {
                found = node;
                if state_is(node, 0x8037_59B8) {
                    write_u32(this + 0x5E8, 0);
                }
            }
            node = call1(0x8016_25D0, node as u32) as usize;
        }
    }
    if found != 0
        && read_u32(this + 0x5E8) != 0
        && call1(platform::rel(0x80B1_0BE0usize), this as u32) != 0
    {
        let first = read_f32(platform::rel(0x80B3_2008usize));
        let second = read_f32(platform::rel(0x80B3_201Cusize));
        let manager = read_u32(0x8042_A050);
        platform::guest_fn!(0x800E_23C0u32, fn(u32, u32, u32, f32, f32))(
            manager,
            this as u32,
            1,
            first,
            second,
        );
        let pick = call1(0x800B_2EE0, 2);
        call3(0x8011_EB00, found as u32, pick, 0xFFFF_FFFF);
    }
    call1(0x800A_7F40, this as u32)
}

/// Collision with another spiked ball (bounce and sound) or with a shell.
///
/// # Original (untabled)
/// - Address: `0x80B13AD0` (`d_enemiesNP`), 296 bytes.
pub unsafe fn hit_callback_80b13ad0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let other = read_u32(arg5 + 0x4) as usize;
    let x = read_f32(this + 0xAC);
    let offset = read_f32(this + 0xD0);
    let other_x = read_f32(other + 0xAC);
    let other_offset = read_f32(other + 0xD0);
    let centre = fadds(f64::from(x), f64::from(offset));
    let other_centre = fadds(f64::from(other_x), f64::from(other_offset));
    let direction = platform::guest_fn!(0x8006_4A30u32, fn(u32, f32, f32) -> u32)(
        this as u32,
        other_centre,
        centre,
    ) & 0xFF;
    let profile = read_u16(other + 0x8);
    if profile == 0x59 {
        let speed = read_f32(this + 0xE8);
        let zero = read_f32(platform::rel(0x80B3_2120usize));
        let moving_left = u32::from(!(speed >= zero));
        if direction == moving_left {
            let bounced = read_u32(this + 0x558);
            let side = read_u8(this + 0x348);
            write_f32(this + 0xE8, -speed);
            write_u8(this + 0x348, side ^ 1);
            if bounced == 0 {
                let volume = call1(platform::rel(0x80B1_3A10usize), this as u32);
                let manager = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
                call5(
                    0x8019_8FC0,
                    manager,
                    724,
                    stack as u32,
                    volume as i16 as i32 as u32,
                    0,
                );
                write_u32(this + 0x558, 1);
                write_u32(other + 0x558, 1);
            }
        }
    } else if profile == 0x5A {
        call3(0x800A_0700, this as u32, arg4, arg5 as u32);
    }
    1
}

/// Handles the ice block around the actor, then runs the common step.
///
/// # Original (untabled)
/// - Address: `0x80B17E30` (`d_enemiesNP`), 456 bytes.
pub unsafe fn execute_ice_80b17e30(this: usize) -> u32 {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_8EE0, (this + 0x484) as u32);
    if result == 3 {
        actor_call(this, 0x234);
        if read_u32(this + 0x628) == 0 {
            change_state(this, platform::rel(0x80B7_8F78u32));
        } else {
            actor_call(this, 0x9C);
            actor_call(this, 0x238);
        }
    } else if result == 1 {
        if read_u32(this + 0x628) == 0 {
            write_u32(this + 0x638, 1);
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
                call2(0x8006_CED0, (stack + 8) as u32, this as u32);
                let effects = read_u32(0x8042_9D40);
                call4(0x8006_6740, effects, (stack + 8) as u32, 5, 0);
                actor_call(this, 0x14C);
            }
        }
    }
    if read_u32(this + 0x628) == 0
        && (read_u32(this + 0x488) as i32) < 3
        && read_u32(this + 0x63C) == 0
    {
        write_u32(this + 0x638, 1);
    }
    call1(platform::rel(0x80B1_74F0usize), this as u32)
}

/// Reads the side and one of the speed triples from the settings.
///
/// # Original (untabled)
/// - Address: `0x80B18BC0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn init_from_settings_80b18bc0(this: usize) -> u32 {
    let param = read_u32(this + 0x4);
    let side = param & 3;
    let value_88 = read_f32(platform::rel(0x80B3_23E8usize));
    let value_8c = read_f32(platform::rel(0x80B3_23ECusize));
    let value_90 = read_f32(platform::rel(0x80B3_23F0usize));
    let flag = (param >> 16) & 1;
    write_u8(this + 0x348, side as u8);
    let entry = platform::rel(0x80B3_23B8usize) + side as usize * 12;
    let first = read_u32(entry);
    write_u32(this + 0x3A8, 0);
    let second = read_u32(entry + 4);
    let third = read_u32(entry + 8);
    write_u32(this + 0x3B0, first);
    write_u32(this + 0x3B4, second);
    write_u32(this + 0x3B8, third);
    write_u32(this + 0x3AC, flag);
    write_f32(this + 0xD0, value_88);
    write_f32(this + 0xD4, value_8c);
    write_f32(this + 0xD8, value_90);
    1
}

/// Joint callback: adds the stored angle to the named joint.
///
/// # Original (untabled)
/// - Address: `0x80B1BCB0` (`d_enemiesNP`), 208 bytes.
pub unsafe fn joint_callback_80b1bcb0(this: usize, _arg4: u32, arg5: u32, arg6: u32) {
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let entry = call2(0x8023_B300, arg6, _arg4);
    let offset = read_u32(entry as usize + 0x8);
    let name = if offset != 0 {
        entry.wrapping_add(offset)
    } else {
        0
    };
    if call2(0x802E_1AB4, name, platform::rel(0x80B6_AE20u32)) == 0 {
        let model = read_u32(this + 0x4) as usize;
        let degrees = i32::from(read_u16(model + 0x5D2) as i16) * 90 / 16384;
        let degrees = degrees as f32;
        call2(0x8024_1710, arg5, stack as u32);
        let angle = read_f32(stack);
        write_f32(stack, fadds(f64::from(angle), f64::from(degrees)));
        call2(0x8024_1AA0, arg5, stack as u32);
    }
}

/// Creates the actor when the level and player count allow it.
///
/// # Original (untabled)
/// - Address: `0x80B20AC0` (`d_enemiesNP`), 500 bytes.
pub unsafe fn create_80b20ac0(this: usize) -> u32 {
    let manager = read_u32(0x8042_A040);
    let course_data = call2(0x800E_0380, manager, 0xFFFF_FFFF);
    let course = read_u32(0x8042_A1C8) as usize;
    let players = platform::guest_fn!(0x8005_FFB0u32, fn() -> u32)();
    if players as i32 > 1 {
        return 2;
    }
    if read_u32(0x8031_5B98) != 0 {
        return 2;
    }
    let world = u32::from(read_u8(course + 0x120C));
    let player = read_u32(0x8042_9F7C) as usize;
    let level = u32::from(read_u8(course + 0x120D));
    let area = u32::from(read_u8(player + 0x380));
    if call4(0x800C_E2C0, course_data, world, level, area) & 0xFF < 8 {
        return 2;
    }
    let kind = read_u32(this + 0x4) & 0xF;
    write_u32(this + 0x74C, kind);
    let player = read_u32(0x8042_9F7C) as usize;
    if read_u32(player + 0xAF4) as i32 >= 0 {
        if kind == 0 {
            return 2;
        }
    } else if kind == 1 {
        return 2;
    }
    call1(platform::rel(0x80B2_0F80usize), this as u32);
    let bind = method_at(this + 0x774, 0x8);
    call3(bind, (this + 0x774) as u32, (this + 0x758) as u32, 2);
    let scale = read_f32(platform::rel(0x80B3_2784usize));
    write_f32(this + 0xDC, scale);
    let y = read_f32(this + 0xB0);
    write_f32(this + 0xE0, scale);
    write_f32(this + 0xE4, scale);
    platform::guest_fn!(0x8002_1690u32, fn(u32, f32))(this as u32, y);
    let zero = read_f32(platform::rel(0x80B3_2784usize));
    let low = read_f32(platform::rel(0x80B3_2788usize));
    let high = read_f32(platform::rel(0x80B3_278Cusize));
    write_f32(this + 0x740, zero);
    let layer = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0x744, zero);
    write_f32(this + 0x748, zero);
    write_f32(this + 0x724, low);
    write_f32(this + 0x728, high);
    write_f32(this + 0x72C, high);
    write_f32(this + 0x730, low);
    write_u32(this + 0x734, platform::rel(0x80B2_10B0u32));
    write_u32(this + 0x738, 0x8002_0E70);
    write_u32(this + 0x73C, 0x8002_1010);
    call6(
        0x8007_FB10,
        (this + 0x534) as u32,
        this as u32,
        (this + 0x724) as u32,
        3,
        layer,
        (this + 0x740) as u32,
    );
    write_u32(this + 0x604, 608);
    write_u32(this + 0x580, 0x8002_1180);
    write_u32(this + 0x584, 0x8002_1170);
    write_u32(this + 0x588, 0x8002_11A0);
    call1(0x8007_F900, (this + 0x534) as u32);
    change_state(this, platform::rel(0x80B7_9538u32));
    1
}

/// Sends event 5 or 6 to the other actor when `+0x440` points the matching way.
///
/// # Original (untabled)
/// - Address: `0x80B291C0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn rider_event_80b291c0(this: usize, arg4: usize, arg5: u32) {
    if read_u8(arg4 + 0x38C) != 1 {
        return;
    }
    let value = read_f32(this + 0x440);
    let zero = read_f32(platform::rel(0x80B3_2CE0usize));
    let event = if arg5 == 0 {
        if value < zero {
            5
        } else {
            return;
        }
    } else if value > zero {
        6
    } else {
        return;
    };
    call3(0x8005_6370, arg4 as u32, this as u32, event);
}

/// Sends event 2 to the other actor while `+0xEC` is negative.
///
/// # Original (untabled)
/// - Address: `0x80B29280` (`d_enemiesNP`), 56 bytes.
pub unsafe fn rider_event_80b29280(this: usize, arg4: usize) {
    if read_u8(arg4 + 0x38C) != 1 {
        return;
    }
    let value = read_f32(this + 0xEC);
    let zero = read_f32(platform::rel(0x80B3_2CE0usize));
    if value < zero {
        call3(0x8005_6370, arg4 as u32, this as u32, 2);
    }
}
