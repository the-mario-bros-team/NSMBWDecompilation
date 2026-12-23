//! `daEnBossCastleMorton_c`: 36 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c0e4c0Cursor, Rec80c0e4c0First, Rec80c0e4c0Second, Rec80c0e4c0Third, Rec80c11a70Current, RecDEnTorideKokoopaUnk754, RecDaEnBossCastleMortonExecuteStateDemoAwakeEndObject};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossCastleMorton};
use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Action handlers at 0x80C10610 and 0x80C14390
// ---------------------------------------------------------------------------
//
// `// inferred:` both addresses sit in the 0x80C10xxx range between the Castle
// Morton registrar `0x80C10BD0` and the Castle Roy registrar `0x80C146B0`.
// The export contains no boss-name string for either function, so the docs
// describe the mechanics and do not assign a boss.

/// Six-state action runner in the `0x80C10xxx` range.
///
/// The scales at `+0x664` of the six objects at `+0xEA0..+0xEB4` are shrunk
/// every frame by `0x807CCD2C` (unsigned-byte conversion through the
/// `0x43300000` idiom, bias `0x80C576E8`).
///
/// State 1 plays the entry helper `0x80C0EBF0`, polls class slot `+0x4C4` and
/// `0x800AA620`, and advances to state 2 when both the clip and the poll
/// succeed. State 2 runs model/physics updates, class slot `+0x52C` and
/// `0x800AA150`/`0x800AA620(0x400)`, then advances when `+0xEC` crosses
/// `0x80C57690` downward. State 3 spins the heading at `+0x100` by `0x1990`
/// per frame and waits on `+0x500`. State 4 waits again, then state 5 falls
/// until the floor test at `+0x1EC`, applies `0x80C57690`, calls the two
/// `0x80C43E90/0x80C43EF0` helpers, plays id `0x50A`, and enters state 6,
/// which loops the entry helper.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c10610`, address `0x80C10610`, size 872 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c10610_FUN_80c10610.c`.
///
/// # Arguments
/// * `actor` - actor with the six phase objects at `+0xEA0..+0xEB4`.
///
/// # Side effects
/// Six byte scales per frame plus state-dependent model, animation and
/// heading writes.
///
/// # Safety
/// The six phase pointers and the actor's model/animation objects must be
/// initialized.
///
/// # Confidence
/// medium - all states, stores and branch conditions are exact; the GQR
/// preamble is decompiler noise and `0x80C0EBF0` remains untranslated (the two
/// impact effects `0x80C43E90`/`0x80C43EF0` are translated in wave 5).
pub unsafe fn da_en_boss_castle_morton_execute_state_demo_awake_end(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_CD2C));
    for offset in [0xEA0usize, 0xEA4, 0xEA8, 0xEAC, 0xEB0, 0xEB4] {
        let object = platform::read_u32(actor + offset) as usize;
        let current = RecDaEnBossCastleMortonExecuteStateDemoAwakeEndObject::at(object).unk_664();
        let converted = u32_to_f64(current as u32, crate::platform::rel(0x80C5_76E8));
        RecDaEnBossCastleMortonExecuteStateDemoAwakeEndObject::at(object).set_unk_664(((converted as f32) * scale) as i32 as u8);
    }

    match DActor::at(actor as usize).action_state() as i32 {
        1 => {
            platform::call1(crate::platform::rel(0x80C0_EBF0), actor as u32);

            let selector = vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x4C4, actor as u32) as u16 as i16;
            let contact = platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);
            let finished = platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
            if finished != 0 && contact != 0 {
                vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x3B4, actor as u32);
                DActor::at(actor as usize).set_action_state(2);
            }
        }
        2 => {
            vcall0(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C);
            let before = DBaseActor::at(actor as usize).speed().y();

            platform::call1(0x8006_CDE0, actor as u32);
            platform::call1(0x8009_55F0, actor as u32);
            vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x52C, actor as u32);
            platform::call1(0x800A_A150, actor as u32);
            platform::call2(0x800A_A620, actor as u32, 0x400);

            let threshold = platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64;
            if threshold < before as f64
                && (DBaseActor::at(actor as usize).speed().y() as f64) <= threshold
            {
                vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x5E4, actor as u32);
                DActor::at(actor as usize).set_action_state(3);
            }
        }
        3 => {
            DBaseActor::at(actor as usize).angle().set_x(((DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x1990)) as i16);
            if DEn::at(actor).timer_0() == 0 {
                DBaseActor::at(actor as usize).angle().set_x((0) as i16);
                vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x5F0, actor as u32);
                DActor::at(actor as usize).set_action_state(4);
            }
        }
        4 => {
            if DEn::at(actor).timer_0() == 0 {
                vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x5FC, actor as u32);
                DActor::at(actor as usize).set_action_state(5);
            }
        }
        5 => {
            vcall0(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C);
            platform::call1(0x8006_CDE0, actor as u32);
            platform::call1(0x8009_55F0, actor as u32);
            platform::call1(crate::platform::rel(0x80C4_3E90), actor as u32);

            if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7690)));
                platform::call1(crate::platform::rel(0x80C4_3EF0), actor as u32);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x50A, 0);
                vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x608, actor as u32);
                DActor::at(actor as usize).set_action_state(6);
            }
        }
        6 => {
            platform::call1(crate::platform::rel(0x80C0_EBF0), actor as u32);
        }
        _ => {}
    }
}

/// Contact/bounce handler for the Morton-family action: ground reaction,
/// facing flip, per-frame heading advance and a boundary-triggered action
/// switch.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0f660`, address `0x80C0F660`, size 464 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f660_FUN_80c0f660.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the collision probe at
///   `+0x1EC`, the animation controller at `+0x544`, the facing byte at
///   `+0x348`, the heading at `+0x102` and the heading adder at `+0xAC0`.
///
/// # Side effects
/// Clears or arms `+0xED9` on ground contact; on a hit (`0x8006FA40`) it plays
/// clip `0x512`, flips `+0x348`, negates the horizontal speeds `+0xE8/+0xF4`,
/// then calls [`emit_speed_based_effects_80c43d10`] with `1`. It always advances `+0x102` and, when
/// the `+0x500` timer is zero and the actor's x lies between the two side
/// objects `+0xEA0`/`+0xEB4`, moves to state 2, which dispatches the action at
/// `0x80C70604`.
///
/// # Safety
/// The `+0x1EC` probe, class slots and the two side objects must be valid.
///
/// # Confidence
/// medium - control flow, offsets and constants are exact; several vtable
/// slots and the `0x80C70604` action are inferred from position.
pub unsafe fn da_en_boss_castle_morton_execute_state_shell_atk(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) == 0 {
        DaEnBossCastleMorton::at(actor).set_foot_contact(0);
    } else {
        if DaEnBossCastleMorton::at(actor).foot_contact() == 0 {
            vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x564, actor as u32);
            vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x534, actor as u32);
        }
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7690))));
        DaEnBossCastleMorton::at(actor).set_foot_contact(1);
    }

    let hit = platform::call2(0x8006_FA40, (actor + DActor::OFFSET_BC) as u32, 0);
    if hit != 0 {
        platform::call1(0x800A_AF80, actor as u32);
        // `li r4,0x512` / `li r5,0`: the slot takes the flag in r5 too.
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x512, 0);
        DActor::at(actor).set_facing(DActor::at(actor).facing() ^ 1);
        DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        DBaseActor::at(actor).speed_target().set_x(-DBaseActor::at(actor).speed_target().x());
    }
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x544, actor as u32);
    platform::in_frame(crate::platform::rel(0x80C4_3D10u32), || emit_speed_based_effects_80c43d10(actor, (hit != 0) as i32));
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x570, actor as u32);
    DBaseActor::at(actor).angle().set_y(((DBaseActor::at(actor).angle().y() as u16).wrapping_add(DEnTorideKokoopa::at(actor).shell_spin() as u16)) as i16);

    let state = DActor::at(actor).action_state() as i32;
    if state == 1 {
        if (DEn::at(actor).timer_0() as i16) == 0
            && platform::read_f32(DaEnBossCastleMorton::at(actor).left_bound_effect() as usize + 0xAC)
                < DBaseActor::at(actor).pos().x()
            && DBaseActor::at(actor).pos().x()
                < platform::read_f32(DaEnBossCastleMorton::at(actor).right_bound_effect() as usize + 0xAC)
        {
            DActor::at(actor).set_action_state(2);
        }
    } else if state == 2 {
        vcall2(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C7_0604));
    }
}

/// Binds the `damage` clip to both the main model and the damage animation
/// object, resets the speeds and heading, and enters state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0f830`, address `0x80C0F830`, size 276 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f830_FUN_80c0f830.c`.
///
/// # Arguments
/// * `actor` - actor with the animation name source at `+0x600`, the model at
///   `+0x604`, the animation at `+0x644` and the class vtable at `+0x60`.
///
/// # Side effects
/// Looks up and binds the clip named at `0x80C5C644` (`damage`), sets blend
/// and rate from `0x80C57690`/`0x80C5768C`, clears `+0x432`, zeros `+0xE8`,
/// `+0xF0` and `+0xB4` (from `0x80C57690`/`0x80C576DC`), stores the side from
/// `0x80096240` at `+0x348`, writes `+0x794 = 1`, and sets `+0x102` to the
/// product of `0x8042C1A0[side]` and the `+0x520` slot result. Ends in state 1.
///
/// # Safety
/// The model/animation objects and the class slots must be valid.
///
/// # Confidence
/// high - the clip name, call order and every store are literal; `0x8042C1A0`
/// is a signed-byte side table.
pub unsafe fn da_en_boss_castle_morton_initialize_state_die_fumi(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_C644));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_768C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x98, actor as u32);

    let speed = platform::read_u32(crate::platform::rel(0x80C5_7690));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_76D8))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_76DC))));

    let scale = vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x520, actor as u32) as i16;
    let direction = platform::read_u8(0x8042_C1A0 + side as usize) as i8;
    DaEnBossCastleMorton::at(actor).set_unk_794(1);
    DBaseActor::at(actor as usize).angle().set_y(((direction as i32 * scale as i32) as i16 as u16) as i16);
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x598, actor as u32);
    DActor::at(actor as usize).set_action_state(1);
}

/// State entry that copies a `f64` virtual result into the vertical
/// acceleration field and switches to state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c10570`, address `0x80C10570`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c10570_FUN_80c10570.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60` and the acceleration
///   field at `+0x114`.
///
/// # Side effects
/// Calls slot `+0x4B4` (the actor in `r3`, `f64` result), truncates it to `f32` at
/// `+0x114`, calls slot `+0x3A8` with the actor, and writes state 1.
///
/// # Safety
/// Both vtable slots must be valid code.
///
/// # Confidence
/// high - the slot offsets and the conversion are literal.
pub unsafe fn da_en_boss_castle_morton_initialize_state_demo_awake_end(actor: usize) {
    // observed: `mr r31,r3` keeps r3 = the actor for the slot `+0x4B4` call.
    let gravity = vcall_f64_arg1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x4B4, actor as u32);
    DBaseActor::at(actor).set_gravity(gravity as f32);
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x3A8, actor as u32);
    DActor::at(actor).set_action_state(1);
}

/// Initializes the second boss object and its phase effect.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e380`, address `0x80C0E380`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e380_FUN_80c0e380.c`.
///
/// # Arguments
/// * `actor` - already-allocated object.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Writes vtables `0x80C68FE8` and `0x80C5C650`, the back-pointer `+0xE78`,
/// initializes the sub-object at `+0xEE0` with `0x802D7AA0`, and zeroes
/// `+0xEA0..+0xEB4` and `+0xFF4..+0x1004`.
///
/// # Safety
/// `actor` must point to writable storage of at least `0x1008` bytes.
///
/// # Confidence
/// high - every store is literal; the vtable roles are inferred.
pub unsafe fn da_en_boss_castle_morton_da_en_boss_castle_morton_c(actor: usize) -> usize {
    platform::call1(0x800A_88A0, actor as u32);
    DaEnBossCastleMorton::at(actor).set_unk_e74(crate::platform::rel(0x80C6_8FE8));
    DaEnBossCastleMorton::at(actor).set_self_ptr(actor as u32);
    platform::write_u32(actor + DaEnBossCastleMorton::OFFSET_VPTR, crate::platform::rel(0x80C5_C650));
    platform::call1(0x802D_7AA0, (actor + DaEnBossCastleMorton::OFFSET_EFFECT) as u32);
    DaEnBossCastleMorton::at(actor).set_unk_ff4(0);
    DaEnBossCastleMorton::at(actor).set_unk_ff8(0);
    DaEnBossCastleMorton::at(actor).set_unk_ffc(0);
    DaEnBossCastleMorton::at(actor).set_unk_ffd(0);
    DaEnBossCastleMorton::at(actor).set_unk_1000(0);
    DaEnBossCastleMorton::at(actor).set_unk_1004(0);
    DaEnBossCastleMorton::at(actor).set_effect(0x8031_0ED8);
    DaEnBossCastleMorton::at(actor).set_left_bound_effect(0);
    DaEnBossCastleMorton::at(actor).set_unk_ea4(0);
    DaEnBossCastleMorton::at(actor).set_unk_ea8(0);
    DaEnBossCastleMorton::at(actor).set_unk_eac(0);
    DaEnBossCastleMorton::at(actor).set_unk_eb0(0);
    DaEnBossCastleMorton::at(actor).set_right_bound_effect(0);
    actor
}

/// Builds the six phase objects and links them into a forward/backward chain.
///
/// Six effects of id `0x10E` are placed along x starting at
/// `0x80C57654 + (+0xEC4 - 0x80C57650)`, spaced by `0x80C57660`, at y
/// `0x80C57658 + +0xEC8` and z `0x80C5765C`. The same start offset is stored
/// at `+0xED0`, and the six handles are written to `+0xEA0..+0xEB4`. The link
/// pass writes the previous pointer at `+0x66C` and the next pointer at
/// `+0x668` of each object. The function returns 1 when all six spawns
/// succeeded.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e4c0`, address `0x80C0E4C0`, size 388 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e4c0_FUN_80c0e4c0.c`.
///
/// # Arguments
/// * `actor` - owner of the phase array `+0xEA0..+0xEB4`.
///
/// # Returns
/// `1` when every effect factory call returned a non-null handle, otherwise 0.
///
/// # Side effects
/// Writes six handles, the spacing field `+0xED0`, and the `+0x668/+0x66C`
/// links of each phase object.
///
/// # Safety
/// `actor+0xEC4` must be live; the effect factory must accept the five-argument
/// form.
///
/// # Confidence
/// high - the spawn loop and both link passes are copied literally; the GQR
/// scaling preamble is decompiler noise and is documented, not translated.
pub unsafe fn spawn_and_link_six_actors_80c0e4c0(actor: usize) -> u32 {
    let z = platform::read_f32(crate::platform::rel(0x80C5_765C));
    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_f32(crate::platform::rel(0x80C5_7654))
            + (DaEnBossCastleMorton::at(actor).unk_ec4() - platform::read_f32(crate::platform::rel(0x80C5_7650))),
        platform::read_f32(crate::platform::rel(0x80C5_7658)) + DaEnBossCastleMorton::at(actor).unk_ec8(),
        z,
    ]);
    DaEnBossCastleMorton::at(actor).set_base_height(DaEnBossCastleMorton::at(actor).unk_ec4() - platform::read_f32(crate::platform::rel(0x80C5_7650)));

    let step = platform::read_f32(crate::platform::rel(0x80C5_7660)) as f64;
    let mut ok = 1u32;
    let mut index = 0usize;
    while index < 6 {
        let effect = platform::call5(0x8006_4610, 0x10E, 0, position.as_mut_ptr() as u32, 0, 0);
        platform::write_u32(actor + DaEnBossCastleMorton::OFFSET_LEFT_BOUND_EFFECT + index * 4, effect);
        if effect == 0 {
            ok = 0;
        }
        position[0] = (position[0] as f64 + step) as f32;
        index += 1;
    }

    let mut cursor = actor;
    let mut group = 0i32;
    while group < 6 {
        let first = Rec80c0e4c0Cursor::at(cursor).unk_ea0() as usize;
        let second = Rec80c0e4c0Cursor::at(cursor).unk_ea4() as usize;
        let third = Rec80c0e4c0Cursor::at(cursor).unk_ea8() as usize;
        if group > 0 {
            Rec80c0e4c0First::at(first).set_unk_66c(Rec80c0e4c0Cursor::at(cursor).unk_e9c());
        }
        if group + 1 < 6 {
            Rec80c0e4c0First::at(first).set_unk_668(Rec80c0e4c0Cursor::at(cursor).unk_ea4());
        }
        if group > -1 {
            Rec80c0e4c0Second::at(second).set_unk_66c(Rec80c0e4c0Cursor::at(cursor).unk_ea0());
        }
        if group + 2 < 6 {
            Rec80c0e4c0Second::at(second).set_unk_668(Rec80c0e4c0Cursor::at(cursor).unk_ea8());
        }
        if group + 1 > -1 {
            Rec80c0e4c0Third::at(third).set_unk_66c(Rec80c0e4c0Cursor::at(cursor).unk_ea4());
        }
        if group + 3 < 6 {
            Rec80c0e4c0Third::at(third).set_unk_668(Rec80c0e4c0Cursor::at(cursor).unk_eac());
        }
        cursor += 0xC;
        group += 3;
    }
    ok
}

/// Releases an object when the caller asks for it.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e420`, address `0x80C0E420`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e420_FUN_80c0e420.c`.
///
/// # Arguments
/// * `this` - object to release, or null.
/// * `free_it` - positive means "release".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls the allocator release `0x802B9280` when both conditions hold.
///
/// # Safety
/// `this` must be null or an allocation from the matching allocator.
///
/// # Confidence
/// medium - the guard is literal; the export prints the release call without
/// its receiver, reconstructed as `this`.
pub unsafe fn free_when_flagged_80c0e420(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destroys an object: base teardown and optional release.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e460`, address `0x80C0E460`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e460_FUN_80c0e460.c`.
///
/// # Arguments
/// * `this` - object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A8B10(this, 0)` and optionally `0x80162920(this)`.
///
/// # Safety
/// `this` must be null or a live object with a compatible destructor.
///
/// # Confidence
/// high - both calls and the comma-operator order are literal.
pub unsafe fn destroy_object_80c0e460(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Spawns the `Wm_ob_witchcraft` effect through the `+0xEE0` controller.
///
/// The position is `(+0xEC4, +0xEC8 + 0x80C5762C, 0x80C57684)`. Controller
/// slot `+0xA0` receives the name, slot `+0x74` the three scale words
/// `0x80C57688/0x80C57680/0x80C5768C`, and slot `+0x2C` the blend value
/// `0x80C57630`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e7b0`, address `0x80C0E7B0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e7b0_FUN_80c0e7b0.c`.
///
/// # Arguments
/// * `actor` - owner of the effect controller at `+0xEE0`.
///
/// # Side effects
/// Spawns and configures the effect.
///
/// # Safety
/// `actor+0xEE0` must be a live effect controller.
///
/// # Confidence
/// high - mirrors [`spawn_witchcraftup_effect_80c0b520`] with the position and scale table printed
/// by the export.
pub unsafe fn spawn_witchcraft_effect_80c0e7b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DaEnBossCastleMorton::at(actor).unk_ec4().to_bits(),
        (DaEnBossCastleMorton::at(actor).unk_ec8() + platform::read_f32(crate::platform::rel(0x80C5_762C))).to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_7684)),
    ]);
    vcall6(
        actor + DaEnBossCastleMorton::OFFSET_EFFECT,
        0xA0,
        (actor + DaEnBossCastleMorton::OFFSET_EFFECT) as u32,
        crate::platform::rel(0x80C5_C614), // s_Wm_ob_witchcraft
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut scale = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x80C5_7688)),
        platform::read_u32(crate::platform::rel(0x80C5_7680)),
        platform::read_u32(crate::platform::rel(0x80C5_768C)),
    ]);
    vcall4(
        actor + DaEnBossCastleMorton::OFFSET_EFFECT,
        0x74,
        (actor + DaEnBossCastleMorton::OFFSET_EFFECT) as u32,
        scale.as_mut_ptr() as u32,
        0,
        3,
    );
    vcall_f64_2(
        actor + DaEnBossCastleMorton::OFFSET_EFFECT,
        0x2C,
        platform::read_f32(crate::platform::rel(0x80C5_7630)) as f64,
        (actor + DaEnBossCastleMorton::OFFSET_EFFECT) as u32,
        3,
    );
}

/// Per-frame controller step and countdown.
///
/// Slot `+0x10` of the sub-object at `+0x394` is called every frame. When the
/// signed counter at `+0xE7C` is positive it is decremented; reaching zero
/// calls `0x80C43900(actor)`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e890`, address `0x80C0E890`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e890_FUN_80c0e890.c`.
///
/// # Arguments
/// * `actor` - owner of the sub-object and counter.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// One virtual call and the `+0xE7C` counter write.
///
/// # Safety
/// `actor+0x394` must hold a valid vtable.
///
/// # Confidence
/// high - the call, the signed guard and the store order are literal.
pub unsafe fn step_countdown_80c0e890(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
    if DaEnBossCastleMorton::at(actor).countdown() > 0 {
        let left = DaEnBossCastleMorton::at(actor).countdown() - 1;
        DaEnBossCastleMorton::at(actor).set_countdown(left);
        if left == 0 {
            platform::call1(crate::platform::rel(0x80C4_3900), actor as u32);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// Wave 14 - clip-entry handlers, damage response and aim helpers
// ---------------------------------------------------------------------------
//
// This section continues the per-boss action library. Most entries are the
// "state entry" half of an actor state machine: they bind one named clip to
// the primary animation object (and sometimes a second clip to the secondary
// animation object), set the blend and rate, then write the speed, facing and
// state fields that the matching per-frame handler consumes. Two per-frame
// handlers, one collision/damage response, one four-slot aim/travel update and
// one four-slot damage relay are included.
//
// Every address is a synthetic analysis address under the canonical base
// `0x80C00000` (see the module header), not a runtime address. Data words in
// the `0x80C5xxxx`/`0x80C6xxxx` ranges are read at their original addresses;
// their numeric values are only quoted where the analysis image was inspected.

/// Per-frame handler that steps the model and lands the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0ebf0`, address `0x80C0EBF0`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ebf0_FUN_80c0ebf0.c`.
///
/// # Arguments
/// * `actor` - actor with the model object at `+0x604`, the ground-probe box
///   at `+0x1EC` and the vertical speed at `+0xEC`.
///
/// # Side effects
/// Steps the model through its own vtable slot `+0x1C`, runs `0x8006CDE0`
/// and `0x800955F0` on the actor, and, when `0x80072BC0(actor + 0x1EC)`
/// reports ground contact, copies the rest speed at `0x80C57690` (0.0 in this
/// image) into `+0xEC`.
///
/// # Safety
/// The model object must hold a valid vtable; the probe box must be readable.
///
/// # Confidence
/// high - the three calls, the probe guard and the single store are literal.
pub unsafe fn step_model_and_land_80c0ebf0(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7690))));
    }
}

/// State entry that binds the `jump_quake_ed` clip, wakes the neighbouring
/// slot actors and spawns the quake sound/effect.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0ee40`, address `0x80C0EE40`, size 372 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0ee40_FUN_80c0ee40.c`.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x604`, the primary animation at
///   `+0x644`, the six-entry partner array at `+0xEA0`, the slot origin at
///   `+0xED0` and the timer at `+0x500`.
///
/// # Side effects
/// Binds `jump_quake_ed` (`0x80C5C634`), zeroes the three speed fields, sends
/// the sound event `0x574` through `0x80198C30`, writes timer `0xD2`, and uses
/// `0x80C0EB30` to pick a slot index from the x position. The selected slot
/// gets class notification `0x8082FCE0`; its immediate neighbours get
/// `0x8082FC20`.
///
/// # Safety
/// The model, animation, partner array and audio object must be valid.
///
/// # Confidence
/// high - every clip, constant, index calculation and notification is literal.
pub unsafe fn da_en_boss_castle_morton_initialize_state_quake(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C5_C634), // observed: "jump_quake_ed"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7690)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_768C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let rest = platform::read_u32(crate::platform::rel(0x80C5_7690));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(rest));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(rest));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(rest));

    platform::call5(
        0x800D_8C60,
        platform::read_u32(0x8042_A008),
        0,
        1,
        0,
        0,
    );
    DEn::at(actor).set_timer_0(0xD2);

    // `0x80C0EB30` returns the clamped slot index (an `int` in the export,
    // stored in a signed byte here by the original code).
    let slot = call_f64_1(
        crate::platform::rel(0x80C0_EB30),
        DBaseActor::at(actor as usize).pos().x() as f64,
        actor as u32,
    ) as u8 as i8 as i32;

    let partner = platform::read_u32((actor as isize + slot as isize * 4 + 0xEA0) as usize) as usize;
    class_call2(partner, 0xD4, partner as u32, crate::platform::rel(0x8082_FCE0));
    if slot - 1 >= 0 {
        let previous = platform::read_u32(
            (actor as isize + (slot - 1) as isize * 4 + 0xEA0) as usize,
        ) as usize;
        class_call2(previous, 0xD4, previous as u32, crate::platform::rel(0x8082_FC20));
    }
    if slot + 1 < 6 {
        let next = platform::read_u32(
            (actor as isize + (slot + 1) as isize * 4 + 0xEA0) as usize,
        ) as usize;
        class_call2(next, 0xD4, next as u32, crate::platform::rel(0x8082_FC20));
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    platform::call4(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x574,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Per-frame handler that advances the partner selector and bounces the actor
/// when it lands.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0f3d0`, address `0x80C0F3D0`, size 488 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0f3d0_FUN_80c0f3d0.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60`, the 16-bit selector at
///   `+0x102`, its per-frame delta at `+0xAC0`, the partner array at `+0xEA0`
///   and the ground-probe box at `+0x1EC`.
///
/// # Side effects
/// Clears `+0x104`, adds `+0xAC0` to `+0x102`, runs class slots `+0x570` and
/// `+0x544`, then `0x8006CDE0` and `0x800955F0`. It selects partner
/// `[slot + 1]` (wrapping 6 back to 4) and asks that partner's `+0x394`
/// controller object (slot `+0x28`) whether its animation name is one of
/// `0x8082FC20`, `0x8082FC60` or `0x8082FCA0`. On ground contact it runs
/// class slots `+0x564`/`+0x534`; if the vertical speed is below the rest
/// speed it rewrites `+0xEC` to `0x80C576D0` (1.5) or sends class
/// notification `0x80C6D7AC`.
///
/// # Safety
/// Every selected partner and controller object must be valid.
///
/// # Confidence
/// high - all three name tests, the wrap rule and the landing branch are
/// literal; the clip-name addresses are DOL data, not reconstructed names.
pub unsafe fn da_en_boss_castle_morton_execute_state_shell_atk_wait(actor: usize) {
    DBaseActor::at(actor).angle().set_z(0);
    DBaseActor::at(actor).angle().set_y(((DBaseActor::at(actor).angle().y() as u16).wrapping_add(DEnTorideKokoopa::at(actor).shell_spin() as u16)) as i16);

    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x570, actor as u32);
    vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x544, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let slot = call_f64_1(
        crate::platform::rel(0x80C0_EB30),
        DBaseActor::at(actor).pos().x() as f64,
        actor as u32,
    ) as u8 as i8 as i32;
    let mut index = slot + 1;
    if index == 6 {
        index = 4;
    }
    let entry =
        platform::read_u32((actor as isize + index as isize * 4 + 0xEA0) as usize) as usize;

    let mut probe = vcall0(entry + 0x394, 0x28) as usize;
    let mut first_pair = true;
    if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FC20)) == 0 {
        probe = vcall0(entry + 0x394, 0x28) as usize;
        if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FC60)) == 0 {
            first_pair = false;
        }
    }
    let mut second_pair = true;
    if !first_pair {
        probe = vcall0(entry + 0x394, 0x28) as usize;
        if vcall2(probe, 0x14, probe as u32, crate::platform::rel(0x8082_FCA0)) == 0 {
            second_pair = false;
        }
    }

    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x564, actor as u32);
        vcall1(actor + DaEnBossCastleMorton::OFFSET_VPTR, 0x534, actor as u32);
        if DBaseActor::at(actor).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_7690)) {
            if second_pair {
                DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_76D0))));
            } else {
                class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_D7AC));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Wave 17 - state hooks, flag helpers, probes and phase selectors
// (0x80C0EB30..0x80C56B20)
// ---------------------------------------------------------------------------

/// Converts a world-space height into a clamped slot index.
///
/// `// inferred:` the `61.3333` divisor at `0x80C57660` and the integer result
/// match the slot lookup described at the call site in [`da_en_boss_castle_morton_initialize_state_quake`], where
/// the index selects one entry of the six-slot partner array at `+0xEA0`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0eb30`, address `0x80C0EB30`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0eb30_FUN_80c0eb30.c`.
///
/// # Arguments
/// * `height` - world-space height; the original receives it in `f1` as `f64`.
/// * `actor` - actor whose slot origin is the `f32` at `+0xED0`.
///
/// # Returns
/// The truncated value in `0..5`, or `0` below the origin.
///
/// # Side effects
/// None; the function only reads memory.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the double subtraction, the single-precision division and both clamp
/// bounds are literal.
pub unsafe fn convert_height_to_slot_80c0eb30(height: f64, actor: usize) -> i32 {
    let step = platform::read_f32(crate::platform::rel(0x80C5_7660)); // 61.333332
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7690)); // 0.0
    let limit = platform::read_f32(crate::platform::rel(0x80C5_769C)); // 5.0

    let scaled = ((height - DaEnBossCastleMorton::at(actor).base_height() as f64) as f32) / step;
    let clamped = if zero <= scaled {
        if limit < scaled {
            limit
        } else {
            scaled
        }
    } else {
        zero
    };
    clamped as i32
}

/// Counts acceleration steps until a running value crosses zero.
///
/// The start value is the `f32` at `+0x20` of the table at `+0x754`; each
/// iteration adds the actor acceleration `+0x114`. The loop is a `do/while`, so
/// the result is always at least one.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0eba0`, address `0x80C0EBA0`, size 80 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0eba0_FUN_80c0eba0.c`.
///
/// # Arguments
/// * `actor` - actor with the table pointer at `+0x754` and acceleration
///   `+0x114`.
///
/// # Returns
/// The number of additions performed.
///
/// # Side effects
/// None.
///
/// # Safety
/// The table at `+0x754` must be readable up to `+0x20`.
///
/// # Confidence
/// high - the accumulator, the step and the loop condition are literal.
pub unsafe fn count_accel_steps_80c0eba0(actor: usize) -> i32 {
    let zero = platform::read_f32(crate::platform::rel(0x80C5_7690)); // 0.0
    let table = DEnTorideKokoopa::at(actor).unk_754() as usize;
    let mut value = RecDEnTorideKokoopaUnk754::at(table).unk_20();
    let acceleration = DBaseActor::at(actor).gravity();
    let mut steps = 0i32;

    loop {
        steps += 1;
        value += acceleration;
        if !(zero < value) {
            break;
        }
    }
    steps
}

/// Derives an edge flag from the `+0xED9` latch and then arms it.
///
/// `countLeadingZeros(*(byte *)(this + 0xED9)) >> 5` is `1` only when the
/// latch is zero, so `+0xED8` receives a one-shot "first edge" marker. The
/// helper `0x800AC0B0` runs between the store and the latch write.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0feb0`, address `0x80C0FEB0`, size 68 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0feb0_FUN_80c0feb0.c`.
///
/// # Arguments
/// * `this` - actor with the `+0xED8`/`+0xED9` edge pair.
///
/// # Side effects
/// Writes `+0xED8`, calls `0x800AC0B0`, writes `+0xED9 = 1`.
///
/// # Safety
/// `this + 0xED9` must be readable and writable.
///
/// # Confidence
/// medium - the bit expression and stores are exact; the export prints
/// `0x800AC0B0` without arguments, so its inputs are unknown.
pub unsafe fn da_en_boss_castle_morton_execute_state_land_on(this: usize) {
    let latch = DaEnBossCastleMorton::at(this).foot_contact() as u32;
    DaEnBossCastleMorton::at(this).set_landed_this_frame((latch.leading_zeros() >> 5) as u8);
    platform::call1(0x800A_C0B0, this as u32);
    DaEnBossCastleMorton::at(this).set_foot_contact(1);
}

/// Runs the base effect teardown and releases the sub-object at `+0x148`.
///
/// This is the second variant of [`da_en_boss_castle_larry_initialize_state_demo_wait`]: it uses the alternate
/// teardown `0x800AE500` and the alternate release `0x8008C330`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c102a0`, address `0x80C102A0`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c102a0_FUN_80c102a0.c`.
///
/// # Arguments
/// * `this` - owner of the embedded object at `+0x148`.
///
/// # Side effects
/// Two calls; the second releases the sub-object.
///
/// # Safety
/// `this + 0x148` must be a live embedded object.
///
/// # Confidence
/// high - both call targets and the offset are literal.
pub unsafe fn da_en_boss_castle_morton_finalize_state_demo_wait(this: usize) {
    platform::call0(0x800A_E500);
    platform::call1(0x8008_C330, (this + DActor::OFFSET_CC) as u32);
}

/// Runs a per-frame helper and dispatches the `+0x494` phase entry.
///
/// [`step_model_and_land_80c0ebf0`] always runs first. Only when the `+0x500` halfword is zero
/// does the actor vtable slot `+0x494` receive the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c109a0`, address `0x80C109A0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c109a0_FUN_80c109a0.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x500` halfword and the vtable at `+0x60`.
///
/// # Side effects
/// One ordinary call and possibly one virtual call.
///
/// # Safety
/// The vtable at `+0x60` must be valid when `+0x500` is zero.
///
/// # Confidence
/// medium - the guard and slot are literal; the export drops the argument of
/// `0x80C0EBF0`, whose translated signature requires the actor.
pub unsafe fn da_en_boss_castle_morton_execute_state_start_wait(this: usize) {
    platform::in_frame(crate::platform::rel(0x80C0_EBF0u32), || step_model_and_land_80c0ebf0(this));
    if DEn::at(this as usize).timer_0() == 0 {
        vcall1(this + DaEnBossCastleMorton::OFFSET_VPTR, 0x494, this as u32);
    }
}


/// Registers Castle Morton's 15 `daEnBossCastleMorton_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c10bd0`, address `0x80C10BD0`, size 3,160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c10bd0_FUN_80c10bd0.c`.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight static table words (`0x80C5C5F4..0x80C5C610`), then registers
/// five 0x30-byte states with vtable `0x80C5D208` / runner `0x80C11830` and ten
/// 0x34-byte action states with vtable `0x80C5D1D4` / runner `0x80C11890`.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - 15 complete blocks plus exact table writes.
pub unsafe fn register_morton_states_80c10bd0() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C5C5F4), platform::read_u32(crate::platform::rel(0x80C5768Cusize)));
    platform::write_u32(crate::platform::rel(0x80C5C5F8), platform::read_u32(crate::platform::rel(0x80C5769Cusize)));
    platform::write_u32(crate::platform::rel(0x80C5C5FC), platform::read_u32(crate::platform::rel(0x80C5768Cusize)));
    platform::write_u32(crate::platform::rel(0x80C5C600), platform::read_u32(crate::platform::rel(0x80C576D8usize)));
    platform::write_u32(crate::platform::rel(0x80C5C604), platform::read_u32(crate::platform::rel(0x80C5768Cusize)));
    platform::write_u32(crate::platform::rel(0x80C5C608), platform::read_u32(crate::platform::rel(0x80C57704usize)));
    platform::write_u32(crate::platform::rel(0x80C5C60C), platform::read_u32(crate::platform::rel(0x80C5768Cusize)));
    platform::write_u32(crate::platform::rel(0x80C5C610), platform::read_u32(crate::platform::rel(0x80C57708usize)));

    // observed: s_daEnBossCastleMorton_c__StateID__80c5cf54
    register_state(crate::platform::rel(0x80C6D5B0), crate::platform::rel(0x80C5CD38), crate::platform::rel(0x80C5D208), 0, crate::platform::rel(0x80C11830), crate::platform::rel(0x80C6D5A0), crate::platform::rel(0x80C5CF54));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5cf80
    register_state(crate::platform::rel(0x80C6D5F0), crate::platform::rel(0x80C5CD5C), crate::platform::rel(0x80C5D208), 0, crate::platform::rel(0x80C11830), crate::platform::rel(0x80C6D5E0), crate::platform::rel(0x80C5CF80));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5cfa8
    register_state(crate::platform::rel(0x80C6D62C), crate::platform::rel(0x80C5CD80), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11980), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D620), crate::platform::rel(0x80C5CFA8));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5cfd0
    register_state(crate::platform::rel(0x80C6D66C), crate::platform::rel(0x80C5CDA4), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11970), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D660), crate::platform::rel(0x80C5CFD0));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5cff8
    register_state(crate::platform::rel(0x80C6D6AC), crate::platform::rel(0x80C5CDC8), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11960), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D6A0), crate::platform::rel(0x80C5CFF8));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d020
    register_state(crate::platform::rel(0x80C6D6EC), crate::platform::rel(0x80C5CDEC), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11950), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D6E0), crate::platform::rel(0x80C5D020));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d048
    register_state(crate::platform::rel(0x80C6D72C), crate::platform::rel(0x80C5CE10), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11940), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D720), crate::platform::rel(0x80C5D048));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d074
    register_state(crate::platform::rel(0x80C6D770), crate::platform::rel(0x80C5CE34), crate::platform::rel(0x80C5D208), 0, crate::platform::rel(0x80C11830), crate::platform::rel(0x80C6D760), crate::platform::rel(0x80C5D074));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d0a4
    register_state(crate::platform::rel(0x80C6D7AC), crate::platform::rel(0x80C5CE58), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11930), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D7A0), crate::platform::rel(0x80C5D0A4));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d0d0
    register_state(crate::platform::rel(0x80C6D7EC), crate::platform::rel(0x80C5CE7C), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11920), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D7E0), crate::platform::rel(0x80C5D0D0));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d0f8
    register_state(crate::platform::rel(0x80C6D82C), crate::platform::rel(0x80C5CEA0), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11910), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D820), crate::platform::rel(0x80C5D0F8));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d120
    register_state(crate::platform::rel(0x80C6D86C), crate::platform::rel(0x80C5CEC4), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C11900), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D860), crate::platform::rel(0x80C5D120));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d14c
    register_state(crate::platform::rel(0x80C6D8AC), crate::platform::rel(0x80C5CEE8), crate::platform::rel(0x80C5D1D4), crate::platform::rel(0x80C118F0), crate::platform::rel(0x80C11890), crate::platform::rel(0x80C6D8A0), crate::platform::rel(0x80C5D14C));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d178
    register_state(crate::platform::rel(0x80C6D8F0), crate::platform::rel(0x80C5CF0C), crate::platform::rel(0x80C5D208), 0, crate::platform::rel(0x80C11830), crate::platform::rel(0x80C6D8E0), crate::platform::rel(0x80C5D178));
    // observed: s_daEnBossCastleMorton_c__StateID__80c5d1a8
    register_state(crate::platform::rel(0x80C6D930), crate::platform::rel(0x80C5CF30), crate::platform::rel(0x80C5D208), 0, crate::platform::rel(0x80C11830), crate::platform::rel(0x80C6D920), crate::platform::rel(0x80C5D1A8));
}

/// Castle Morton demo-state teardown runner (5 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c11830`, address `0x80C11830`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11830_FUN_80c11830.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown (`0x8015F800`) and release (`0x802B9280`) as
/// [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the Morton registrar.
pub unsafe fn forward_80c11830(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Castle Morton action-state teardown runner (10 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c11890`, address `0x80C11890`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11890_FUN_80c11890.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown and release calls as [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the Morton registrar.
pub unsafe fn forward_80c11890(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Allocates the `0x1010`-byte phase object and initializes it.
///
/// `// observed:` the allocation result is tested for null and the initializer
/// [`da_en_boss_castle_morton_da_en_boss_castle_morton_c`] runs only on success. The export prints the initializer
/// call with no argument, but the receiver is the freshly allocated object.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0e350`, address `0x80C0E350`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0e350_FUN_80c0e350.c`.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Allocates `0x1010` bytes through `0x801628C0` and initializes the object.
///
/// # Safety
/// The runtime allocator must be ready.
///
/// # Confidence
/// medium - allocation and guard are literal; the dropped receiver of
/// `FUN_80c0e380` is reconstructed as the allocated object.
pub unsafe fn da_en_boss_castle_morton_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x1010) as usize;
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C0_E380u32), || da_en_boss_castle_morton_da_en_boss_castle_morton_c(this));
    }
    this // r3: the new actor (the constructor returns it), or 0
}

/// Resolves five `+0x30` links and recurses on the next one.
///
/// Identical control flow to [`find_pending_chain_node_80c09ed0`]; the export differs only in the
/// relocated link addresses.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11a70`, address `0x80C11A70`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11a70_FUN_80c11a70.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body is byte-identical to `0x80C0E150` and matches
/// [`find_pending_chain_node_80c09ed0`] instruction for instruction after relocation.
pub unsafe fn find_pending_chain_node_80c11a70(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c11a70Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C1_1A70u32), || find_pending_chain_node_80c11a70(Rec80c11a70Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Identical control flow to [`compare_name_suffix_80c09fb0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11b50`, address `0x80C11B50`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11b50_FUN_80c11b50.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - the byte flow is literal; the string callees are inferred from
/// the same calling shape as [`compare_name_suffix_80c06a60`].
pub unsafe fn compare_name_suffix_80c11b50(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11c10`, address `0x80C11C10`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11c10_FUN_80c11c10.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c11c10(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// Same shape as [`call_interface_slot_18_80c04ad0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11c40`, address `0x80C11C40`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11c40_FUN_80c11c40.c`.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c11c40(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Wave 34: the 0x80C10000 bucket factory runs (31 bodies, 0x80C118F0..0x80C1C730) ---
//
// Every body below is a 12-byte `lis`/`addi`/`blr` factory: the export is
// one literal return, either an opaque state word or the fixed address of a
// module-image data word. Runs are grouped by adjacent inventory entries;
// the per-body notes give the run extent and the neighbouring entries, so
// each block can be checked against `functions.tsv` without guessing.
// The owner registrar of each run is not named by any decompiled caller or
// data-section relocation in this module, so the entries are reported
// body-for-body only.

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` first of the 10-entry 12-byte constant-return run at
/// `0x80C118F0..0x80C11980`; the previous inventory entry is `FUN_80c11890`
/// at `0x80C11890` (92 bytes); the next is `FUN_80c11900` at `0x80C11900` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c118f0` at `0x80C118F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c118f0_FUN_80c118f0.c`
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 10 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358704_80c118f0() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` entry 2 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11900` at `0x80C11900` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11900_FUN_80c11900.c`
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 8 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803586c4_80c11900() -> u32 {
    0x8035_86C4
}

/// Returns the opaque state word `0x80358404`.
///
/// `// inferred:` entry 3 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11910` at `0x80C11910` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11910_FUN_80c11910.c`
///
/// # Returns
/// `0x80358404`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 4 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358404_80c11910() -> u32 {
    0x8035_8404
}

/// Returns the opaque state word `0x803583C4`.
///
/// `// inferred:` entry 4 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11920` at `0x80C11920` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11920_FUN_80c11920.c`
///
/// # Returns
/// `0x803583C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 5 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803583c4_80c11920() -> u32 {
    0x8035_83C4
}

/// Returns the fixed address of the module-image word `DAT_80c70704`.
///
/// `// inferred:` entry 5 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11930` at `0x80C11930` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11930_FUN_80c11930.c`
///
/// # Returns
/// `0x80C70704`, the address of `DAT_80c70704`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70704_80c11930() -> usize {
    crate::platform::rel(0x80C7_0704)
}

/// Returns the opaque state word `0x80358544`.
///
/// `// inferred:` entry 6 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11940` at `0x80C11940` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11940_FUN_80c11940.c`
///
/// # Returns
/// `0x80358544`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 3 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358544_80c11940() -> u32 {
    0x8035_8544
}

/// Returns the opaque state word `0x80358244`.
///
/// `// inferred:` entry 7 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11950` at `0x80C11950` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11950_FUN_80c11950.c`
///
/// # Returns
/// `0x80358244`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 3 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80358244_80c11950() -> u32 {
    0x8035_8244
}

/// Returns the fixed address of the module-image word `DAT_80c706c4`.
///
/// `// inferred:` entry 8 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11960` at `0x80C11960` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11960_FUN_80c11960.c`
///
/// # Returns
/// `0x80C706C4`, the address of `DAT_80c706c4`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c706c4_80c11960() -> usize {
    crate::platform::rel(0x80C7_06C4)
}

/// Returns the opaque state word `0x803576F4`.
///
/// `// inferred:` entry 9 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11970` at `0x80C11970` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11970_FUN_80c11970.c`
///
/// # Returns
/// `0x803576F4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 10 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803576f4_80c11970() -> u32 {
    0x8035_76F4
}

/// Returns the fixed address of the module-image word `DAT_80c70544`.
///
/// `// inferred:` entry 10 of 10 in the 12-byte constant-return run at
/// `0x80C118F0..0x80C11980` (head: [`return_data_80358704_80c118f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c11980` at `0x80C11980` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c11980_FUN_80c11980.c`
///
/// # Returns
/// `0x80C70544`, the address of `DAT_80c70544`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70544_80c11980() -> usize {
    crate::platform::rel(0x80C7_0544)
}
