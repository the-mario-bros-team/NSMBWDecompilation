//! `daKokoopaBall_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the unnamed actor's palette, scale, variant and state.
///
/// # Original
/// `FUN_806b5ce0`, `0x806b5ce0`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b5ce0_FUN_806b5ce0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; vtable at `+0x60`, variant byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF8`, `+0x114`, `+0x360`, `+0x6C8`, `+0x6D4`
/// and `+0x6D8`; calls [`fn_806b5a80`], `0x8007F900` and the sound helper
/// `0x80197F00` with sound id `0x536`.
///
/// # Safety
/// `actor` must be live; the `+0x60` vtable must provide slots `+0x2A4` and
/// `+0x28C`.
///
/// # Confidence
/// high - every store, table read, virtual call and sound id is explicit.
pub unsafe fn fn_806b5ce0(actor: usize) {
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_AA78)));
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(0x807C_AB08)));
    platform::write_f32(actor + 0x114, -platform::read_f32(crate::platform::rel(0x807C_AA88)));

    let index = platform::read_u8(actor + 0x348) as usize;
    let table_char = platform::read_u8(0x8042_C1A0 + index) as i8;
    // observed: signed-byte conversion through the 2^52+2^31 constant at
    // 0x807CAB00 (see [`fn_806b5a80`]).
    platform::write_f32(
        actor + 0xE8,
        (table_char as f32) * platform::read_f32(crate::platform::rel(0x807C_AA74)),
    );

    platform::write_u16(actor + 0x6D4, actor_method0(actor, 0x2A4) as u16);
    platform::write_u32(actor + 0x360, 1);
    fn_806b5a80(actor);
    platform::write_u32(actor + 0x6C8, platform::read_u32(crate::platform::rel(0x807C_AA64)));
    platform::write_f32(actor + 0x6D8, actor_method0_f32(actor, 0x28C));

    abi_call1!(0x8007_F900, actor + 0x5E0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x536,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Two-state stomp/landing actor.
///
/// # Original
/// - Ghidra: `FUN_806B5E00` at `0x806B5E00` (892 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b5e00_FUN_806b5e00.c`
///
/// # Arguments
/// * `this` - stomping actor: state at `+0x360`, angle at `+0x104`, angle step
///   at `+0x6D4`, impact height at `+0x6D8`, threshold at `+0x6DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x6D4` through `0x8015F340`, adds it to the angle, writes the
/// ground point through `0x800757B0`, switches between states 1 and 2, emits
/// sound `0x537`/`0x538` and the `0x8082C4FC` cell.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - all five virtual slots and the two `0x8015F340` calls are literal; the
/// `unaff_GQR0` noise at the head and tail is the prologue/epilogue spill pair
/// described in `docs/REL_ELF_MAPPING.md` and is omitted.
pub unsafe fn fn_806b5e00(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_AA64)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_AA68)); // 1.0
    let back = platform::read_f32(crate::platform::rel(0x807C_AB10)); // -1.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_AB14)); // 256.0

    call_f32x2_u32(
        0x8015_F470,
        one,
        platform::read_f32(crate::platform::rel(0x807C_AB0C)),
        (this + 0x6C8) as u32,
    );
    let probe = abi_call2!(0x8006_FA40, this + 0x1EC, 0);

    if probe == 0 {
        let state = crate::game::layouts::DActor::at(this as usize).action_state();
        if state == 1 {
            abi_call1!(0x8006_CDE0, this);
            abi_call1!(0x8009_55F0, this);
            let current = actor_method0(this, 0x2A4) as u16 as i16;
            let delta = current.wrapping_sub(platform::read_u16(this + 0x6D4) as i16);
            let mut direction = back;
            if zero < delta as f32 {
                direction = one;
            }
            let step = (scale * direction) as i32 as i16;
            abi_call3!(
                0x8015_F340,
                this + 0x6D4,
                current as i32,
                step as i32
            );
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(platform::read_u16(this + 0x6D4))) as i16);

            if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0
                && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= zero
            {
                let lift = actor_method0_f32(this, 0x288);
                let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
                point[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
                point[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - lift).to_bits();
                point[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
                abi_call5!(
                    0x8007_57B0,
                    point.as_mut_ptr() as u32,
                    this + 0x6C4,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    1,
                    0xFFFF_FFFF
                );
                abi_call2!(crate::platform::rel(0x806B_4ED0), this, 1);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
                abi_call4!(
                    0x8019_8C30,
                    platform::read_u32(0x8042_9D60),
                    0x537,
                    position.as_mut_ptr() as u32,
                    0
                );
                abi_call1!(crate::platform::rel(0x806B_4F90), this);
                if platform::read_f32(this + 0x6D8) < actor_method0_f32(this, 0x2A8) {
                    actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
                }
            }
        } else if state == 2 {
            abi_call1!(0x8009_55F0, this);
            let travel = platform::read_u16(this + 0x6D4) as i16;
            let mut direction = back;
            if zero < travel as f32 {
                direction = one;
            }
            let step = (scale * -direction) as i32 as i16;
            abi_call3!(0x8015_F340, this + 0x6D4, 0, step as i32);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(platform::read_u16(this + 0x6D4))) as i16);

            let ratio = actor_method0_f32(this, 0x284);
            let span = actor_method0_f32(this, 0x288);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(this + 0x6C4) + crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (span / ratio));
            if platform::read_f32(crate::platform::rel(0x8082_C38C)) <= platform::read_f32(this + 0x6DC) {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(this + 0x6D8));
                crate::game::layouts::DActor::at(this as usize).set_action_state(1);
                platform::write_f32(
                    this + 0x6D8,
                    platform::read_f32(this + 0x6D8) * actor_method0_f32(this, 0x290),
                );
            }
        }
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D5C),
            0x538,
            position.as_mut_ptr() as u32,
            0
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
    }
}
