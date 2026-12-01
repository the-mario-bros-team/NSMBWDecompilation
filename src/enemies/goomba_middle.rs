//! `daEnMiddleKuribo_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the split-container actor and posts its split effect.
///
/// On first use it seeds the two-record BSS offset table at
/// [`W102_SPLIT_TABLE`] from `0x80B304D0..0x80B304D8`. It then starts the
/// `split` clip on the `+0x584` animator, stores the four-bit variant's speed
/// pair into `+0xE8`/`+0xEC` and its height lift into `+0xB4`, picks the
/// `+-45` degree facing from the large per-side table, spawns
/// `Wm_en_kuribosplit` at the actor's position and enters state `1`.
///
/// # Original
/// - Ghidra: `FUN_80ac7790` at `0x80AC7790` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7790_FUN_80ac7790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x04` carries the four-bit variant field.
///
/// # Side effects
/// Seeds the BSS table once, writes `+0x114`, `+0xB4`, `+0xE8..+0xF4`,
/// `+0x11C`, `+0x348`, `+0x102` and `+0x360`, starts a clip and spawns one
/// effect.
///
/// # Safety
/// `this` must be a live actor and the effect manager must be initialised.
///
/// # Confidence
/// medium - the clip, the effect name and every store are literal; the
/// `+0x04` bit field is inferred to be the variant, and the table only holds
/// two records while the field is four bits wide.
pub unsafe fn fn_80ac7790(this: usize) {
    if platform::read_u8(crate::platform::rel(W102_SPLIT_READY)) == 0 {
        platform::write_u32(crate::platform::rel(W102_SPLIT_TABLE), platform::read_u32(crate::platform::rel(W102_DAT_80B304D0)));
        platform::write_u32(crate::platform::rel(W102_SPLIT_TABLE) + 4, platform::read_u32(crate::platform::rel(W102_DAT_80B304D4)));
        platform::write_u32(crate::platform::rel(W102_SPLIT_TABLE) + 8, platform::read_u32(crate::platform::rel(W102_DAT_80B304D8)));
        platform::write_u32(crate::platform::rel(W102_SPLIT_TABLE) + 0xC, platform::read_u32(crate::platform::rel(W102_DAT_80B304D4)));
        platform::write_u8(crate::platform::rel(W102_SPLIT_READY), 1);
    }

    call4_f64(
        W102_FN_80034260,
        read_f32(crate::platform::rel(W102_DAT_80B30470)) as f64,
        this as u32,
        crate::platform::rel(W102_STR_80B598BC) as u32,
        0,
    );

    let variant = platform::read_u32(this + 4) >> 0x18 & 0xF;
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(W102_DAT_80B304DC))));
    if variant != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(crate::game::layouts::DBaseActor::at(this as usize).pos().z() + read_f32(crate::platform::rel(W102_DAT_80B304E0)));
    }

    let zero = read_f32(crate::platform::rel(W102_DAT_80B30470));
    let offset = variant as usize * 8;
    let side_speed = read_f32(crate::platform::rel(W102_SPLIT_TABLE) + offset);
    let forward_speed = platform::read_u32(crate::platform::rel(W102_SPLIT_TABLE) + offset + 4);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(side_speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(forward_speed));
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(side_speed);
    crate::game::layouts::DActor::at(this as usize).set_facing((side_speed < zero) as u8);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(W102_SIDE_ANGLE_LARGE + (side ^ 1) * 2)) as i16);

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(W102_FN_8006CED0, position.as_mut_ptr() as u32, this as u32);
    call5(
        W102_FN_8016C890,
        crate::platform::rel(W102_STR_80B598A8) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, this as u32);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Per-frame step of the split-container actor.
///
/// Runs the three base steps, then the two controller predicates that flip
/// `+0xEC` and clear `+0xE8`. State `1` blends `0.8` and scales `+0xEC` by
/// `-0.5` once the actor has stopped and the stick is released, state `2`
/// blends `0.6`, sets `+0x178 |= 7` and a `10`-frame `+0x500` timer, and
/// state `3` stops the motion and switches to the `0x8035362C` state when
/// the timer expires.
///
/// # Original
/// - Ghidra: `FUN_80ac7900` at `0x80AC7900` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac7900_FUN_80ac7900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` holds the sub-state.
///
/// # Side effects
/// Advances the animator, may call `vtable + 0x9C`/`+ 0x2CC`/`+ 0xD4`, and
/// writes `+0xE8`, `+0xEC`, `+0x178`, `+0x500` and `+0x360`.
///
/// # Safety
/// `this` must be live with the `+0x544` animator and `+0x1EC` controller
/// already constructed.
///
/// # Confidence
/// medium - every call and store is literal; the sub-state roles are inferred
/// from the branch guards.
pub unsafe fn fn_80ac7900(this: usize) {
    let holder = this + 0x544;
    let holder_vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(holder_vtable + 0x1C) as usize, holder as u32);
    call1(W102_FN_8006CD90, this as u32);
    call1(W102_FN_8006CDE0, this as u32);
    call1(W102_FN_800955F0, this as u32);

    if call2(W102_FN_8006EF40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }
    if call2(W102_FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W102_DAT_80B30470)));
    }

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(W102_DAT_80B30470))
                && call1(W102_FN_80072BC0, (this + 0x1EC) as u32) != 0
            {
                let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call1(platform::read_u32(vtable + 0x9C) as usize, this as u32);
                call2_f64(
                    W102_FN_801680E0,
                    read_f32(crate::platform::rel(W102_DAT_80B304E4)) as f64,
                    (this + 0x584) as u32,
                );
                let scale = read_f32(crate::platform::rel(W102_DAT_80B304E8));
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(scale * crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            }
        }
        2 => {
            if call1(W102_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
                call2_f64(
                    W102_FN_801680E0,
                    read_f32(crate::platform::rel(W102_DAT_80B304A8)) as f64,
                    (this + 0x584) as u32,
                );
                let zero = read_f32(crate::platform::rel(W102_DAT_80B30470));
                crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 7);
                crate::game::layouts::DEn::at(this as usize).set_timer_0(10);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
                crate::game::layouts::DActor::at(this as usize).set_action_state(3);
            }
        }
        3 => {
            if call1(W102_FN_80072BC0, (this + 0x1EC) as u32) != 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W102_DAT_80B30470)));
            }
            if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
                let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call1(platform::read_u32(vtable + 0x2CC) as usize, this as u32);
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    this as u32,
                    W102_STATE_8035362C,
                );
            }
        }
        _ => {}
    }
}
