//! `daEnBossIggy_c`: 38 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c1c490Object, RecDEnTorideKokoopaEffectNames, RecDaEnBossIggyClipTable};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossIggy};
use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Shared-shape phase runners (0x80C198B0, 0x80C44770)
// ---------------------------------------------------------------------------

/// Bounce/phase runner with a facing flip at `+0x348`.
///
/// Runs the field and physics helpers, applies the bounce constant
/// `0x80C57A1C` when the actor is airborne and the `+0x1EC` probe is clear,
/// and calls class slots `+0x564` and `+0x570`. When `0x8006FA40` reports a
/// contact, it plays id `0x561`, calls `0x800AAF80`, flips the facing byte,
/// negates the horizontal speeds at `+0xE8`/`+0xF4`, and forwards the contact
/// result to `0x80C18E40`. After another `+0x570` call the heading at `+0x102`
/// advances by `+0xAC0`. State 1 waits for `+0x500` to expire, state 2 sends
/// the action string at `0x80C6E17C`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c198b0`, address `0x80C198B0`, size 408 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c198b0_FUN_80c198b0.c`.
///
/// # Arguments
/// * `actor` - boss actor with the shared action layout.
///
/// # Side effects
/// Field/physics updates, a facing flip, two speed negations, a heading
/// increment and an action dispatch.
///
/// # Safety
/// `actor` must be a live actor; the `+0x1EC` field and `+0x60` vtable are
/// dereferenced by the callees.
///
/// # Confidence
/// medium - the stores and branches are exact; the callee roles and the
/// `0x80C18E40` argument are inferred.
pub unsafe fn da_en_boss_iggy_execute_state_shell_atk(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let probe_a = platform::call1(0x8007_0CB0, (actor + DActor::OFFSET_BC) as u32);
    let probe_b = platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32);
    if probe_b != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A1C))));
        if probe_a == 0 {
            vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x564, actor as u32);
        }
    }

    vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x570, actor as u32);

    let contact = platform::call2(0x8006_FA40, (actor + DActor::OFFSET_BC) as u32, 0);
    if contact != 0 {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x561, 0);
        platform::call1(0x800A_AF80, actor as u32);
        DActor::at(actor).set_facing(DActor::at(actor).facing() ^ 1);
        DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        DBaseActor::at(actor).speed_target().set_x(-DBaseActor::at(actor).speed_target().x());
    }

    vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x544, actor as u32);
    platform::call2(crate::platform::rel(0x80C1_8E40), actor as u32, u32::from(contact != 0));
    vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x570, actor as u32);

    DBaseActor::at(actor).angle().set_y(((DBaseActor::at(actor).angle().y() as u16).wrapping_add(DEnTorideKokoopa::at(actor).shell_spin() as u16)) as i16);

    match DActor::at(actor).action_state() as i32 {
        1 => {
            if DEn::at(actor).timer_0() == 0 {
                DActor::at(actor).set_action_state(2);
            }
        }
        2 => {
            vcall2(actor + DaEnBossIggy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_E17C));
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Damage and damage_s entries (0x80C19F50..0x80C47E20)
// ---------------------------------------------------------------------------
//
// These functions react to a hit: they look up either the `damage` or the
// `damage_s` clip on the model at `+0x604`, bind it to the animation at
// `+0x644` (and sometimes to the secondary animation at `+0x6AC`/`+0x67C`),
// reset the hit flag at `+0x432`, re-derive the facing byte and re-write the
// facing-dependent heading. The clip names are the evidence; the animation
// object roles are inferred from the shared call sequence.

/// Binds the `damage` clip to the primary animation of an Iggy-family actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c19f50`, address `0x80C19F50`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c19f50_FUN_80c19f50.c`.
///
/// # Arguments
/// * `actor` - boss actor with the model at `+0x604` and animation at `+0x644`.
///
/// # Side effects
/// Binds `damage` (`0x80C5F1D0`) through `0x8023A0B0`/`0x801651F0`, sets the
/// blend values at `0x80169F80`/`0x801680E0`, clears `+0x432`, calls class
/// slots `+0x98`/`+0x598`, writes the motion triple `+0xE8..+0xF0`, the
/// facing byte `+0x348`, the heading `+0x102` and the `+0x794` flag.
///
/// # Safety
/// `actor` and its model/animation objects must be valid.
///
/// # Confidence
/// high - clip name, call sequence and every store are literal.
pub unsafe fn da_en_boss_iggy_initialize_state_die_fumi(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_F1D0))]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x98, actor as u32);
    vcall1(actor + DaEnBossIggy::OFFSET_VPTR, 0x598, actor as u32);

    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A1C))));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A6C))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A1C))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(facing);
    DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + facing as usize * 2)) as i16);
    DaEnBossIggy::at(actor).set_unk_794(1);
}

/// Starts the effect slot's clip when the first effect name is present.
///
/// The name word is `*(int *)(+0x760) + 4`. `0x8023A0B0` is called with the
/// model context at `+0x600` only (the export prints one argument); the
/// result is bound to the animation at `+0x644`, and the two ground/speed
/// helpers receive the constants `0x80C57A1C`/`0x80C57A18`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c1a0d0`, address `0x80C1A0D0`, size 124 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a0d0_FUN_80c1a0d0.c`.
///
/// # Arguments
/// * `actor` - actor with the effect slot `+0x760`.
///
/// # Side effects
/// Binds one clip and calls `0x80169F80`, `0x801680E0`.
///
/// # Safety
/// The model and animation objects must be initialized.
///
/// # Confidence
/// medium - the branch and offsets are exact; the export prints a one-argument
/// `0x8023A0B0`, so the clip-name argument is missing from the evidence.
pub unsafe fn da_en_boss_iggy_initialize_state_demo_awake(actor: usize) {
    if platform::read_u32(DaEnBossIggy::at(actor).clip_table() as usize + 4) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(DaEnBossIggy::at(actor).clip_table() as usize + 4))]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }
}

/// Plays the demo-escape transition and clears the velocity.
///
/// When the table word at `+0x754` is non-null the clip at its first word is
/// bound exactly as in [`da_en_boss_iggy_initialize_state_demo_awake`], using `0x80C57A24`/`0x80C57A18`.
/// Afterwards `+0xE8/+0xEC/+0xF0` are all set to `0x80C57A1C` and the facing
/// byte `+0x348` is cleared.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c1ad50`, address `0x80C1AD50`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1ad50_FUN_80c1ad50.c`.
///
/// # Arguments
/// * `actor` - actor with the animation table `+0x754`.
///
/// # Side effects
/// One clip bind, three velocity writes and the facing-byte clear.
///
/// # Safety
/// The model and animation objects must be initialized.
///
/// # Confidence
/// medium - the final stores are literal; the first `0x8023A0B0` call is
/// printed with one argument, like [`da_en_boss_iggy_initialize_state_demo_awake`].
pub unsafe fn da_en_boss_iggy_initialize_state_demo_escape_ready(actor: usize) {
    let table = DEnTorideKokoopa::at(actor).unk_754() as usize;
    if platform::read_u32(table) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(table))]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A24)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }

    let zero_velocity = platform::read_u32(crate::platform::rel(0x80C5_7A1C));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(zero_velocity));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(zero_velocity));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(zero_velocity));
    DActor::at(actor).set_facing(0);
}

/// Binds the demo clip and starts effect-controller clip `0x567`.
///
/// When the effect table's third word is non-null, `0x8023A0B0` fetches a clip
/// word from the model context, `0x801651F0` binds it to the animation, and the
/// two blend helpers receive the constants at `0x80C57A1C` (0.0) and
/// `0x80C57A18` (1.0). The controller call is unconditional.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1a330`, address `0x80C1A330`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a330_FUN_80c1a330.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760` and controller `+0x544`.
///
/// # Side effects
/// One clip bind, two blend calls and one controller call (clip `0x567`).
///
/// # Safety
/// The model and animation objects must be initialized; the effect table must
/// be non-null when its gate word is read.
///
/// # Confidence
/// high - the gate, the clip word and `0x567` are literal; `0x8023A0B0` is
/// printed with one argument in this export, like [`da_en_boss_iggy_initialize_state_demo_awake`].
pub unsafe fn da_en_boss_iggy_initialize_state_demo_ikaku(actor: usize) {
    let table = DaEnBossIggy::at(actor).clip_table() as usize;
    if RecDaEnBossIggyClipTable::at(table).unk_c() != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, RecDaEnBossIggyClipTable::at(table).unk_c())]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }

    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x567, 0);
}

/// Binds `demo_escapeA1` to both animation objects of the `0x1238` actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1a650`, address `0x80C1A650`, size 264 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1a650_FUN_80c1a650.c`.
///
/// # Arguments
/// * `actor` - the `0x1238`-byte actor: name source `+0x600`, model `+0x604`,
///   primary animation `+0x644`, secondary name handle `+0x6A8`, secondary
///   animation `+0x6AC` and vertical speed `+0xB4`.
///
/// # Side effects
/// Binds `demo_escapeA1` (`0x80C5F190`) to `+0x644` with a 30-frame blend
/// (`int_to_double(0x1E)` against the bias at `0x80C57A40`), then looks the
/// same name up again, stores the handle at `+0x6A8`, binds it to `+0x6AC`,
/// sets speed `0x80C57A80` (128.0) at `+0xB4`.
///
/// # Safety
/// Both animation objects and the name source must be valid.
///
/// # Confidence
/// high - the two bind chains, the integer-to-double blend and every store
/// are literal; the GQR/`ldexpf` preamble is decompiler bookkeeping and is not
/// translated.
pub unsafe fn da_en_boss_iggy_initialize_state_demo_fall(actor: usize) {
    let blend = int_to_double(0x1E, read_f64(crate::platform::rel(0x80C5_7A40))) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C5_F190), // observed: "demo_escapeA1"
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
        blend,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C5_F190),
    )]);
    DaEnBossIggy::at(actor).set_unk_6a8(secondary[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossIggy::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_7A1C)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossIggy::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_7A18)) as f64,
        (actor + DaEnBossIggy::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A80))));
}


// ---------------------------------------------------------------------------
// Per-boss actor constructors (0x80C18640..0x80C4A940)
// ---------------------------------------------------------------------------
//
// Each function receives an already-allocated actor and returns 1. The six
// bodies share one shape: link the model sub-object, write the motion
// constants, derive the facing byte, write the `jump_st`/`throw_st`/`damage`
// clip-pointer table, set up the ground probe, and store the family's
// `Wm_*_shelltail` effect name. The shared two-word tables at `0x8042BB08` and
// `0x8042BB0C` are copied verbatim; their values are not claimed.

/// Initializes an Iggy-family boss actor.
///
/// The model sub-object at `+0x604` is linked to `+0xE74`, the motion block at
/// `+0xD0..+0xE4` and the alternate block at `+0x318..+0x32C` receive the
/// constants at `0x80C57A18..0x80C57A28`, the facing byte is derived by
/// `0x80096240`, and the clip table at `+0x750..+0x760` points at the
/// `jump_st`/`throw_st`/`damage` entries at `0x80C5EDE8..0x80C5EF80`. The
/// effect name `Wm_ig_shelltail` (`0x80C57960`) is stored at `+0xAF0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c18640`, address `0x80C18640`, size 344 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18640_FUN_80c18640.c`.
///
/// # Arguments
/// * `actor` - allocated boss actor.
///
/// # Returns
/// `1`, the constructor-success value used by the actor factory.
///
/// # Side effects
/// Writes the motion, facing, clip-table, scale, physics-probe and effect
/// fields listed above; calls `0x8016A000`, `0x80096240`, `0x800B30C0`,
/// `0x8008C3E0`, `0x8008C330` and `0x8006D090`.
///
/// # Safety
/// `actor` must point to a writable object of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - every store, table address and call is exact; the individual field
/// roles and the `0x8042BB08/0C` values are inferred.
pub unsafe fn init_iggy_tower_actor_80c18640(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossIggy::OFFSET_MODEL_CALLBACK) as u32);

    let motion = platform::read_u32(crate::platform::rel(0x80C5_7A18));
    let light = platform::read_u32(crate::platform::rel(0x80C5_7A1C));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_7A20));
    let other = platform::read_u32(crate::platform::rel(0x80C5_7A24));
    let tail = platform::read_u32(crate::platform::rel(0x80C5_7A28));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(motion));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(motion));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(motion));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(mid));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(light));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(tail));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(light));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);
    // 0x8042C1A4 is the shared two-byte initial-heading table.
    DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A4 + facing as usize * 2) as i16);

    platform::call0(0x800B_30C0);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_7A2C)));
    DBaseActor::at(actor).set_unk_844(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7A30))));
    DaEnBossIggy::at(actor).set_unk_750(crate::platform::rel(0x80C5_EDE8)); // &PTR_DAT_80c5ede8
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C5_EE10)); // &PTR_s_jump_st_80c5ee10
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C5_EE84)); // &PTR_s_throw_st_80c5ee84
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C5_EEE8)); // &PTR_s_damage_80c5eee8
    DaEnBossIggy::at(actor).set_clip_table(crate::platform::rel(0x80C5_EF80)); // &PTR_DAT_80c5ef80

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_793C),
    );
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);
    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_78F4),
        crate::platform::rel(0x80C5_78E8),
        crate::platform::rel(0x80C5_7900),
    );

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_7960)); // s_Wm_ig_shelltail
    DaEnBossIggy::at(actor).set_unk_e6c(crate::platform::rel(0x80C5_F0F8));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);
    1
}

/// Emits the two-sided impact effects driven by the horizontal speed.
///
/// The x speed `+0xE8` selects between the two effect names at
/// `*(int *)(+0xAF0) + 0x2C` (below the threshold `0x80C57A1C`) and
/// `*(int *)(+0xAF0) + 0x28` (otherwise). A non-zero second argument enables
/// the landing effect at `+0x30`/`+0x34` chosen by the `+0xF4` switch, and
/// the third block at `+0x38` is spawned unconditionally through the
/// controller at `+0xD44`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c18e40`, address `0x80C18E40`, size 380 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18e40_FUN_80c18e40.c`.
///
/// # Arguments
/// * `actor` - actor with the effect slot `+0xAF0`.
/// * `landing` - non-zero enables the landing effect block.
///
/// # Side effects
/// Up to three effect spawns through `+0xC1C`, `0x8016C890` and `+0xD44`.
///
/// # Safety
/// The effect slot and both controllers must be valid.
///
/// # Confidence
/// high - every threshold, offset and argument order is literal.
pub unsafe fn emit_speed_based_effects_80c18e40(actor: usize, landing: i32) {
    let effects = DEnTorideKokoopa::at(actor).effect_names() as usize;
    let threshold = platform::read_f32(crate::platform::rel(0x80C5_7A1C));
    if DBaseActor::at(actor).speed().x() <= threshold {
        if DBaseActor::at(actor).speed().x() < threshold
            && (RecDEnTorideKokoopaEffectNames::at(effects).unk_28() as u32) != 0
        {
            vcall6(
                actor + DaEnBossIggy::OFFSET_UNK_C1C,
                0xA0,
                (actor + DaEnBossIggy::OFFSET_UNK_C1C) as u32,
                RecDEnTorideKokoopaEffectNames::at(effects).unk_2c(),
                0,
                (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                0,
                0,
            );
        }
    } else {
        let name = (RecDEnTorideKokoopaEffectNames::at(effects).unk_28() as u32);
        if name != 0 {
            vcall6(
                actor + DaEnBossIggy::OFFSET_UNK_C1C,
                0xA0,
                (actor + DaEnBossIggy::OFFSET_UNK_C1C) as u32,
                name,
                0,
                (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                0,
                0,
            );
        }
    }

    if landing != 0 {
        if DBaseActor::at(actor).speed_target().x() < threshold {
            if (RecDEnTorideKokoopaEffectNames::at(effects).unk_30() as u32) != 0 {
                platform::call5(
                    0x8016_C890,
                    RecDEnTorideKokoopaEffectNames::at(effects).unk_34(),
                    0,
                    (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                    0,
                    0,
                );
            }
        } else {
            let name = (RecDEnTorideKokoopaEffectNames::at(effects).unk_30() as u32);
            if name != 0 {
                platform::call5(0x8016_C890, name, 0, (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32, 0, 0);
            }
        }
    }

    let name = (RecDEnTorideKokoopaEffectNames::at(effects).unk_38() as u32);
    if name != 0 {
        vcall6(
            actor + DaEnBossIggy::OFFSET_UNK_D44,
            0xA0,
            (actor + DaEnBossIggy::OFFSET_UNK_D44) as u32,
            name,
            0,
            (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
            0,
            0,
        );
    }
}

/// Transfers a contact result to the object held at `+0x770`.
///
/// The collision query `0x8005F900` runs on the word at `+0x764`. When it
/// returns non-null, the target is either null (when `+0x770` is zero) or the
/// result of `0x80162D00` (printed without arguments). A non-null target
/// receives the collision buffer through class slot `+0x128`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c191a0`, address `0x80C191A0`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c191a0_FUN_80c191a0.c`.
///
/// # Arguments
/// * `actor` - actor with the collision word `+0x764` and slot `+0x770`.
///
/// # Side effects
/// One collision query, one optional constructor and one virtual call.
///
/// # Safety
/// `actor` must be live; the target object must accept the buffer.
///
/// # Confidence
/// medium - the `+0x764`/`+0x770` chain is exact; `0x80162D00` is printed
/// without arguments, so its inputs are unknown.
pub unsafe fn send_player_position_to_linked_actor_80c191a0(actor: usize) {
    let source = platform::call1(0x8005_F900, DEnTorideKokoopa::at(actor).look_player_no());
    if source != 0 {
        let target = if DEnTorideKokoopa::at(actor).base_id() == 0 {
            0
        } else {
            platform::call1(0x8016_2D00, DEnTorideKokoopa::at(actor).base_id())
        };
        if target != 0 {
            let mut buffer = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(0x8006_CED0, buffer.as_mut_ptr() as u32, source);
            vcall2(target as usize + 0x60, 0x128, target, buffer.as_mut_ptr() as u32);
        }
    }
}

/// Selects clip `0x496` or `0x497` from a class query.
///
/// `// observed:` the query is a virtual call with no printed argument on the
/// object at `+0x5F8`; the receiver is that object. A zero result selects
/// `0x496`, a non-zero result `0x497`. The chosen id goes to controller slot
/// `+0x24` at `+0x544`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c194e0`, address `0x80C194E0`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c194e0_FUN_80c194e0.c`.
///
/// # Arguments
/// * `actor` - actor with the query object `+0x5F8` and controller `+0x544`.
///
/// # Side effects
/// One query and one controller call.
///
/// # Safety
/// Both vtable objects must be valid.
///
/// # Confidence
/// high - the two clip ids and the branch are literal.
pub unsafe fn play_sound_496_or_497_80c194e0(actor: usize) {
    let object = DEnBoss::at(actor).hit_points() as usize;
    let value = vcall1(object, 0x14, object as u32);
    let clip = if value == 0 { 0x496u32 } else { 0x497u32 };
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, clip, 0);
}

/// Mirrors four motion words into the animation block.
///
/// The first word is the table entry at `0x80C57A60 + side * 4`, where `side`
/// is the facing byte at `+0x348`; the other three come from
/// `0x80C57A68/0x80C57A6C/0x80C57A68` and land at `+0x7BC/+0x7C0/+0x7C4`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c19560`, address `0x80C19560`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c19560_FUN_80c19560.c`.
///
/// # Arguments
/// * `actor` - actor with the facing byte `+0x348`.
///
/// # Side effects
/// Writes `+0x7B8..+0x7C4`.
///
/// # Safety
/// `actor` must be valid and `side` must index the four-entry table.
///
/// # Confidence
/// high - the table base, the index and the store order are literal.
pub unsafe fn set_collision_words_by_facing_80c19560(actor: usize) {
    let side = DActor::at(actor).facing() as usize;
    DEnTorideKokoopa::at(actor).set_unk_7b8_u32(platform::read_u32(crate::platform::rel(0x80C5_7A60) + side * 4));
    DEnTorideKokoopa::at(actor).set_unk_7bc_u32(platform::read_u32(crate::platform::rel(0x80C5_7A68)));
    DEnTorideKokoopa::at(actor).set_unk_7c0_u32(platform::read_u32(crate::platform::rel(0x80C5_7A6C)));
    DEnTorideKokoopa::at(actor).set_unk_7c4_u32(platform::read_u32(crate::platform::rel(0x80C5_7A68)));
}

/// Returns half of the signed class value from slot `+0x4A4`.
///
/// `// inferred:` the slot looks like a "current model scale" or "row height"
/// query; the division by two is all this wrapper does.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1b260`, address `0x80C1B260`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1b260_FUN_80c1b260.c`.
///
/// # Arguments
/// * `actor` - actor whose class slot `+0x4A4` returns a signed halfword.
///
/// # Returns
/// The sign-extended halfword shifted right arithmetically by one.
///
/// # Side effects
/// One virtual call; no stores.
///
/// # Safety
/// The class vtable at `+0x60` must be readable and the slot valid.
///
/// # Confidence
/// high - the sign extension and the arithmetic shift are literal.
pub unsafe fn get_half_of_class_slot_4a4_result_80c1b260(actor: usize) -> i32 {
    let value = class_call1(actor, 0x4A4, actor as u32) as u16 as i16;
    (value >> 1) as i32
}

/// Destroys the object's `0x8015F800` base and optionally releases it.
///
/// The base teardown is called whenever the object is non-null; the allocation
/// release runs only when `free_it` is positive. The object pointer is returned
/// unchanged, as in every sibling release wrapper in this file.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c280`, address `0x80C1C280`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c280_FUN_80c1c280.c`.
///
/// # Arguments
/// * `this` - object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or an object compatible with that teardown.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn clear_base_and_release_80c1c280(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Walks up to five `+0x30` links and returns the first owner whose slot
/// `+0x0C` reports "inactive".
///
/// `// observed:` the original is five unrolled checks followed by a recursive
/// call. Each check calls vtable slot `+0x0C` on the child at the current
/// object's `+0x30`; a zero result means the current object is returned, a
/// non-zero result moves to the child. After five zero results the function
/// recurses on the fifth child, so the walk continues until a check succeeds.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c490`, address `0x80C1C490`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c490_FUN_80c1c490.c`.
///
/// # Arguments
/// * `start` - first object of the `+0x30` chain.
///
/// # Returns
/// The object whose child check succeeded (or the recursion result).
///
/// # Side effects
/// Five virtual calls per level; no stores.
///
/// # Safety
/// Every chain object must have a readable vtable; the chain must be acyclic.
///
/// # Confidence
/// medium - the unrolled checks and the recursion are exact; the export prints
/// the virtual calls without arguments, so the child is reconstructed as the
/// receiver by the sibling convention.
pub unsafe fn find_ancestor_with_child_80c1c490(start: usize) -> usize {
    let mut object = start;
    for _ in 0..5 {
        let child = Rec80c1c490Object::at(object).unk_30() as usize;
        if vcall1(child, 0x0C, child as u32) != 0 {
            return object;
        }
        object = Rec80c1c490Object::at(object).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x80C1_C490u32), || find_ancestor_with_child_80c1c490(object))
}

/// Compares the object's `:`-suffix name with a candidate string.
///
/// `// observed:` both strings are split with `0x802E1C40`; when each contains
/// a `:` the comparison starts one byte after it. Slot `+0x20` supplies the
/// object's own name, `0x802E1AB4` compares the two suffixes, and the result is
/// inverted so the function returns 1 on equality.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c570`, address `0x80C1C570`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c570_FUN_80c1c570.c`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its name.
/// * `candidate` - pointer to the C string to compare with.
///
/// # Returns
/// `1` when the suffixes are equal, `0` otherwise.
///
/// # Side effects
/// One virtual call and two string-helper calls; no stores.
///
/// # Safety
/// `this` must hold a readable vtable and `candidate` must be a C string.
///
/// # Confidence
/// medium - the flow and the `:` split are exact; the helper roles
/// (`strchr`/`strcmp` shapes) are inferred from the arguments.
pub unsafe fn compare_name_suffix_80c1c570(this: usize, candidate: u32) -> u32 {
    let mut candidate = candidate;
    let colon = platform::call2(0x802E_1C40, candidate, 0x3A);
    if colon != 0 {
        candidate = colon + 1;
    }
    let name = vcall1(this, 0x20, this as u32);
    let colon = platform::call2(0x802E_1C40, name, 0x3A);
    let equal = platform::call2(0x802E_1AB4, colon + 1, candidate) as i32;
    (equal == 0) as u32
}

/// Constructs the `0xE80`-byte boss actor.
///
/// Allocates `0xE80` bytes with `0x801628C0`, runs the shared base constructor
/// `0x800A88A0` on the new block, then installs class vtable `0x80C5F218` at
/// `+0x60`, interface vtable `0x80C5F838` at `+0xE74` and the self pointer at
/// `+0xE78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18590`, address `0x80C18590`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18590_FUN_80c18590.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0xE80` bytes and writes three fields.
///
/// # Safety
/// The allocator and base constructor must be valid.
///
/// # Confidence
/// high - the size, both vtables and the self pointer are literal; the
/// disassembly at `0x80C185B4` shows the base constructor receiving the new
/// block in `r3`.
pub unsafe fn da_en_boss_iggy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xE80) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossIggy::OFFSET_VPTR, crate::platform::rel(0x80C5_F218));
        platform::write_u32(this + DaEnBossIggy::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C5_F838));
        DaEnBossIggy::at(this).set_self_ptr(this as u32);
    }
    this
}

/// Steps the `+0x394` controller, clears the actor, and reports success.
///
/// Slot `+0x10` of the controller at `+0x394` receives the controller; then
/// `0x80064F50(this, 0)` clears the actor. The return value is always `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18970`, address `0x80C18970`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18970_FUN_80c18970.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x394` controller.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call and one ordinary call.
///
/// # Safety
/// The controller at `+0x394` must be live.
///
/// # Confidence
/// high - byte-identical to the translated [`update_state_and_check_offscreen_80c3dab0`].
pub unsafe fn update_state_and_check_offscreen_80c18970(this: usize) -> u32 {
    vcall1(this + DActorMultiState::OFFSET_STATE_MGR, 0x10, (this + DActorMultiState::OFFSET_STATE_MGR) as u32);
    platform::call2(0x8006_4F50, this as u32, 0);
    1
}

/// Reports success without touching any state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c189d0`, address `0x80C189D0`, size 8 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c189d0_FUN_80c189d0.c`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - one `li r3, 1; blr`.
pub unsafe fn return_1_80c189d0() -> i32 {
    1
}

// --- Six remaining 0x802DCBFC destructor-adapter pairs ---------------------
//
// Each pair is two 48-byte forwarders immediately before a factory/constructor
// site that earlier waves translated. All twelve bodies have the same raw
// shape:
//
//   stwu r1,-0x10(r1) / mflr r0 / mr r5,r3 / mr r3,r4 / stw r0,0x14(r1)
//   addi r12,r5,0x18 (or 0x24) / bl 0x802DCBFC / nop / epilogue
//
// Because `r5` receives the first C argument (`param_1`), the hidden `r12`
// operand is `param_1 + 0x18` in the first body of each pair and
// `param_1 + 0x24` in the second. `platform::call3` cannot set `r12`, so every
// body here is `partial` even though the visible call is exact.

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits immediately
/// before the factory [`da_en_boss_kameck_c_class_init`] for the 0x1238-byte actor and its constructor
/// [`da_en_boss_kameck_da_en_boss_kameck_c`]. The sibling [`call_interface_slot_24_80c1c660`] differs only in the hidden
/// `r12` adjustment (`+0x24` there, `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c630`, address `0x80C1C630`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c630_FUN_80c1c630.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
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
pub unsafe fn call_interface_slot_18_80c1c630(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits immediately
/// before the factory [`da_en_boss_kameck_c_class_init`] for the 0x1238-byte actor and its constructor
/// [`da_en_boss_kameck_da_en_boss_kameck_c`]. The sibling [`call_interface_slot_18_80c1c630`] differs only in the hidden
/// `r12` adjustment (`+0x18` there, `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c660`, address `0x80C1C660`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c660_FUN_80c1c660.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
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
pub unsafe fn call_interface_slot_24_80c1c660(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Wave 31, cluster 1: the 0x80C1C2E0 factory run ------------------------
//
// Thirteen 12-byte bodies at 0x80C1C2E0..0x80C1C3A0, one contiguous run
// between the release wrapper clear_base_and_release_80c1c280 and the chain resolver find_ancestor_with_child_80c1c490.
// Every body is the same three instructions (`lis r3,0` / `addi r3,r3,0` /
// `blr`); the immediates are filled by REL relocations, which Ghidra has
// already applied, so the export shows one constant return each.
//
// The values are 32-bit words in the main.dol range (0x8035....). Their shape
// matches the state-id factories of waves 26..30: the owning registrar stores
// the word in a state's +0x30 field instead of calling it. Neither a
// decompiled caller nor a relocation from this module's data section names
// this run, so the owning class stays unknown here.

/// Returns the opaque state word `0x80358804`.
///
/// `// inferred:` state-id factory, the same body shape as the Wendy entries of
/// wave 30. Its owner is not visible from this module; see the section note
/// above.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c2e0`, address `0x80C1C2E0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c2e0_FUN_80c1c2e0.c`.
///
/// # Returns
/// `0x80358804`, an opaque `main.dol`-range word that the exports never
/// dereference.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358804_80c1c2e0() -> u32 {
    0x8035_8804
}

/// Returns the opaque state word `0x803587C4`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c2f0`, address `0x80C1C2F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c2f0_FUN_80c1c2f0.c`.
///
/// # Returns
/// `0x803587C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803587c4_80c1c2f0() -> u32 {
    0x8035_87C4
}

/// Returns the opaque state word `0x80358784`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c300`, address `0x80C1C300`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c300_FUN_80c1c300.c`.
///
/// # Returns
/// `0x80358784`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358784_80c1c300() -> u32 {
    0x8035_8784
}

/// Returns the opaque state word `0x80358744`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c310`, address `0x80C1C310`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c310_FUN_80c1c310.c`.
///
/// # Returns
/// `0x80358744`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c1c310() -> u32 {
    0x8035_8744
}

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c320`, address `0x80C1C320`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c320_FUN_80c1c320.c`.
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c1c320() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x80358204`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c330`, address `0x80C1C330`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c330_FUN_80c1c330.c`.
///
/// # Returns
/// `0x80358204`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358204_80c1c330() -> u32 {
    0x8035_8204
}

/// Returns the opaque state word `0x803581C4`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. This word is not among the twelve Wendy entries of
/// wave 30.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c340`, address `0x80C1C340`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c340_FUN_80c1c340.c`.
///
/// # Returns
/// `0x803581C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803581c4_80c1c340() -> u32 {
    0x8035_81C4
}

/// Returns the opaque state word `0x80358184`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. The same word is returned by the Wendy
/// `StateID_Jump` factory [`return_data_80358184_80c4f080`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c350`, address `0x80C1C350`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c350_FUN_80c1c350.c`.
///
/// # Returns
/// `0x80358184`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358184_80c1c350() -> u32 {
    0x8035_8184
}

/// Returns the opaque state word `0x80358144`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. This word is not among the twelve Wendy entries of
/// wave 30.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c360`, address `0x80C1C360`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c360_FUN_80c1c360.c`.
///
/// # Returns
/// `0x80358144`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358144_80c1c360() -> u32 {
    0x8035_8144
}

/// Returns the opaque state word `0x80358584`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. The same word is returned by the Wendy
/// `StateID_ShellAtk` factory [`return_data_80358584_80c4f000`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c370`, address `0x80C1C370`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c370_FUN_80c1c370.c`.
///
/// # Returns
/// `0x80358584`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c1c370() -> u32 {
    0x8035_8584
}

/// Returns the opaque state word `0x80358304`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. This word is not among the twelve Wendy entries of
/// wave 30.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c380`, address `0x80C1C380`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c380_FUN_80c1c380.c`.
///
/// # Returns
/// `0x80358304`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358304_80c1c380() -> u32 {
    0x8035_8304
}

/// Returns the opaque state word `0x80358344`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. The same word is returned by the Wendy
/// `StateID_Attack` factory [`return_data_80358344_80c4f090`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c390`, address `0x80C1C390`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c390_FUN_80c1c390.c`.
///
/// # Returns
/// `0x80358344`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358344_80c1c390() -> u32 {
    0x8035_8344
}

/// Returns the opaque state word `0x803576F4`.
///
/// `// inferred:` state-id factory; see [`return_data_80358804_80c1c2e0`] for the shared shape
/// and the unknown owner. The same word is returned by the Wendy `DieFumi`
/// factory [`return_data_803576f4_80c4f0b0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c3a0`, address `0x80C1C3A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c3a0_FUN_80c1c3a0.c`.
///
/// # Returns
/// `0x803576F4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c1c3a0() -> u32 {
    0x8035_76F4
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first of the 5-entry 12-byte constant-return run at
/// `0x80C185F0..0x80C18630`; the previous inventory entry is `FUN_80c18590`
/// at `0x80C18590` (92 bytes); the next is `FUN_80c18600` at `0x80C18600` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c185f0` at `0x80C185F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c185f0_FUN_80c185f0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c185f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 2 of 5 in the 12-byte constant-return run at
/// `0x80C185F0..0x80C18630` (head: [`return_data_80377a04_80c185f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c18600` at `0x80C18600` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18600_FUN_80c18600.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c18600() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 3 of 5 in the 12-byte constant-return run at
/// `0x80C185F0..0x80C18630` (head: [`return_data_80377a04_80c185f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c18610` at `0x80C18610` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18610_FUN_80c18610.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c18610() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 4 of 5 in the 12-byte constant-return run at
/// `0x80C185F0..0x80C18630` (head: [`return_data_80377a04_80c185f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c18620` at `0x80C18620` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18620_FUN_80c18620.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c18620() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 5 of 5 in the 12-byte constant-return run at
/// `0x80C185F0..0x80C18630` (head: [`return_data_80377a04_80c185f0`]).
///
/// # Original
/// - Ghidra: `FUN_80c18630` at `0x80C18630` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18630_FUN_80c18630.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c18630() -> u32 {
    0x8037_7A04
}
