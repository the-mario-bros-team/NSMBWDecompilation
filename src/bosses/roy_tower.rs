//! `daEnBossRoy_c`: 38 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c47340Base, Rec80c47340Slot, Rec80c473f0Slot, Rec80c4a670Current, RecDaEnBossRoyUnk760};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossRoy};
use crate::game::bosses::*;


/// Binds the `damage` clip for a Roy-family actor and arms `+0x114`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c47e20`, address `0x80C47E20`, size 272 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47e20_FUN_80c47e20.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604` and animation `+0x644`.
///
/// # Side effects
/// Binds `damage` (`0x80C699B4`), clears `+0x432`, writes the motion triple,
/// `+0x114`, the facing byte, the heading and the `+0x794` flag, then calls
/// slot `+0x598`.
///
/// # Safety
/// The model and animation objects must be valid.
///
/// # Confidence
/// high - clip name, stores and call order are literal.
pub unsafe fn da_en_boss_roy_initialize_state_die_fumi(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_99B4))]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossRoy::OFFSET_VPTR, 0x98, actor as u32);

    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D34))));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D6C))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D34))));
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D7C))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + DaEnBossRoy::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DaEnBossRoy::at(actor).set_unk_794(1);
    DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + DaEnBossRoy::OFFSET_VPTR, 0x598, actor as u32);
}

/// Conditionally rebinds the primary animation and runs class slot `+0x57C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c47fc0`, address `0x80C47FC0`, size 144 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47fc0_FUN_80c47fc0.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644` and class vtable `+0x60`.
///
/// # Side effects
/// When the second word of the effect table is non-zero, rebinds the current
/// clip with blend `0x80C58D34` and rate `0x80C58D30`. Always calls class slot
/// `+0x57C` with the actor.
///
/// # Safety
/// The effect table, animation and class vtable must be valid.
///
/// # Confidence
/// medium - the guard, bind and slot call are literal; the clip lookup has no
/// printed name argument.
pub unsafe fn da_en_boss_roy_initialize_state_demo_awake(actor: usize) {
    let table = DaEnBossRoy::at(actor).unk_760() as usize;
    if platform::read_u32(table + 4) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(table + 4))]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }
    vcall1(actor + DaEnBossRoy::OFFSET_VPTR, 0x57C, actor as u32);
}

/// Conditionally rebinds the primary animation and writes a negative vertical
/// acceleration.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c48390`, address `0x80C48390`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c48390_FUN_80c48390.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644` and acceleration `+0x114`.
///
/// # Side effects
/// When the word at `+0x10` of the effect table is non-zero, rebinds the
/// current clip with blend `0x80C58D34` and rate `0x80C58D30`. Always writes
/// `0x80C58D7C` (-0.1875) to `+0x114`.
///
/// # Safety
/// The effect table and animation objects must be valid.
///
/// # Confidence
/// medium - the guard and stores are exact; the clip lookup has no printed name
/// argument.
pub unsafe fn da_en_boss_roy_initialize_state_demo_ikaku_wait(actor: usize) {
    let table = DaEnBossRoy::at(actor).unk_760() as usize;
    if RecDaEnBossRoyUnk760::at(table).unk_10() != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, RecDaEnBossRoyUnk760::at(table).unk_10())]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D7C))));
}

/// Binds `demo_escapeA1` with a 30-frame blend taken from a halfword.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c48a50`, address `0x80C48A50`, size 172 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c48a50_FUN_80c48a50.c`.
///
/// # Arguments
/// * `actor` - actor with name source `+0x600`, model `+0x604` and primary
///   animation `+0x644`.
///
/// # Side effects
/// The blend is `int_to_double(halfword 0x80C6993C)` against the bias at
/// `0x80C58D88`; the clip is `demo_escapeA1` (`0x80C699BC`). Applies rate
/// `0x80C58D30`.
///
/// # Safety
/// The model, animation and name source must be valid.
///
/// # Confidence
/// high - the halfword blend (30 in this image), the clip and the rate are
/// literal.
pub unsafe fn da_en_boss_roy_initialize_state_demo_fall(actor: usize) {
    let blend = int_to_double(
        read_i16(crate::platform::rel(0x80C6_993C)) as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_8D88)),
    ) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_99BC), // observed: "demo_escapeA1"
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
        platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
}

/// Sets the side heading and the two lean accumulators from the model slots.
///
/// The function asks `0x80096240` for the current side, samples the two model
/// angles through slots `+0x624`/`+0x620`, flips the side when the sampled
/// height falls behind the actor, then reduces both angles to their
/// `0.1`-step remainders.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c484c0`, address `0x80C484C0`, size 556 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c484c0_FUN_80c484c0.c`.
///
/// # Arguments
/// * `actor` - actor with the side byte `+0x348`, position `+0xAC` and the
///   angle block `+0xE7C..+0xE90`.
///
/// # Side effects
/// Writes the side byte, `+0xE7C/+0xE80/+0xE84/+0xE88/+0xE8C/+0xE90`, the
/// heading `+0xF4`, the scale `+0xE8`, the step `+0x11C`, `+0x500 = 200` and
/// `+0x360 = 1`.
///
/// # Safety
/// The actor and its `+0x60` class vtable must be live.
///
/// # Confidence
/// medium - the arithmetic and all stores are literal; the two virtual slots'
/// roles are inferred from their use as angle values.
pub unsafe fn da_en_boss_roy_initialize_state_shell_atk(actor: usize) {
    platform::call1(0x800A_D9D0, actor as u32);

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);

    let base = call_f32_0(0x800B_30C0) as f64;
    let angle = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x624, actor as u32) as f64;
    DaEnBossRoy::at(actor).set_unk_e7c(angle as f32);

    let second = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x620, actor as u32) as f64;
    DaEnBossRoy::at(actor).set_unk_e8c((base + second) as f32);

    let angle_again = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x624, actor as u32) as f64;
    DaEnBossRoy::at(actor).set_unk_e80(-angle_again as f32);

    let second_again = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x620, actor as u32) as f64;
    let side_signed = platform::read_u8(0x8042_C1A0 + side as usize) as i8 as i32;
    DaEnBossRoy::at(actor).set_unk_e90((base - second_again) as f32);

    let bias = read_f64(crate::platform::rel(0x80C5_8D88));
    let offset = int_to_double(side_signed as u32, bias) as f32;
    let sample = platform::read_f32(actor + DaEnBossRoy::OFFSET_UNK_E8C + side as usize * 4);
    if (offset * (sample - DBaseActor::at(actor as usize).pos().x())) as f64
        <= platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64
    {
        DActor::at(actor as usize).set_facing(side ^ 1);
    }

    let zero = platform::read_f32(crate::platform::rel(0x80C5_8D34)); // 0.0
    let step = platform::read_f32(crate::platform::rel(0x80C5_8D84)); // 0.1
    let new_side = DActor::at(actor as usize).facing();

    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(actor + DaEnBossRoy::OFFSET_UNK_E7C + new_side as usize * 4)));
    DBaseActor::at(actor as usize).speed().set_x(zero);
    DBaseActor::at(actor as usize).set_accel(step);
    DaEnBossRoy::at(actor).set_unk_e84(f32::from_bits(DaEnBossRoy::at(actor).unk_e8c().to_bits()));

    let mut value = DaEnBossRoy::at(actor).unk_e7c();
    'first: loop {
        loop {
            if !(DaEnBossRoy::at(actor).unk_e7c() <= zero) {
                break;
            }
            value += DBaseActor::at(actor as usize).accel();
            DaEnBossRoy::at(actor).set_unk_e84(DaEnBossRoy::at(actor).unk_e84() - value);
            if zero < value {
                break 'first;
            }
        }
        value -= DBaseActor::at(actor as usize).accel();
        DaEnBossRoy::at(actor).set_unk_e84(DaEnBossRoy::at(actor).unk_e84() - value);
        if !(zero <= value) {
            break;
        }
    }

    DaEnBossRoy::at(actor).set_unk_e88(f32::from_bits(DaEnBossRoy::at(actor).unk_e90().to_bits()));
    value = DaEnBossRoy::at(actor).unk_e80();
    'second: loop {
        loop {
            if !(DaEnBossRoy::at(actor).unk_e80() <= zero) {
                break;
            }
            value += DBaseActor::at(actor as usize).accel();
            DaEnBossRoy::at(actor).set_unk_e88(DaEnBossRoy::at(actor).unk_e88() - value);
            if zero < value {
                break 'second;
            }
        }
        value -= DBaseActor::at(actor as usize).accel();
        DaEnBossRoy::at(actor).set_unk_e88(DaEnBossRoy::at(actor).unk_e88() - value);
        if !(zero <= value) {
            break;
        }
    }

    DEn::at(actor).set_timer_0(200);
    DActor::at(actor as usize).set_action_state((1) as u32);
}


/// Registers Roy's 17 `daEnBossRoy_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c49540`, address `0x80C49540`, size 3,852 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c49540_FUN_80c49540.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words and fifteen state-id words, runs the guarded table
/// initialization keyed by `0x80C70CB8`, then registers seventeen 0x34-byte
/// states with vtable `0x80C6A684`, runner `0x80C4A4B0` and the
/// `0x80C468xx`/`0x80C4A5xx` factories.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - seventeen complete blocks plus exact table data.
pub unsafe fn register_roy_states_80c49540() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C6956C), platform::read_u32(crate::platform::rel(0x80C58D30usize)));
    platform::write_u32(crate::platform::rel(0x80C69570), platform::read_u32(crate::platform::rel(0x80C58E00usize)));
    platform::write_u32(crate::platform::rel(0x80C69574), platform::read_u32(crate::platform::rel(0x80C58D30usize)));
    platform::write_u32(crate::platform::rel(0x80C69578), platform::read_u32(crate::platform::rel(0x80C58D6Cusize)));
    platform::write_u32(crate::platform::rel(0x80C6957C), platform::read_u32(crate::platform::rel(0x80C58D30usize)));
    platform::write_u32(crate::platform::rel(0x80C69580), platform::read_u32(crate::platform::rel(0x80C58E04usize)));
    platform::write_u32(crate::platform::rel(0x80C69584), platform::read_u32(crate::platform::rel(0x80C58D30usize)));
    platform::write_u32(crate::platform::rel(0x80C69588), platform::read_u32(crate::platform::rel(0x80C58E08usize)));

    // observed: fifteen state-id words; 0x449 repeats as a separator value.
    platform::write_u32(crate::platform::rel(0x80C69840), 0x466);
    platform::write_u32(crate::platform::rel(0x80C69848), 0x467);
    platform::write_u32(crate::platform::rel(0x80C69850), 0x449);
    platform::write_u32(crate::platform::rel(0x80C69858), 0x468);
    platform::write_u32(crate::platform::rel(0x80C69860), 0x449);
    platform::write_u32(crate::platform::rel(0x80C69868), 0x469);
    platform::write_u32(crate::platform::rel(0x80C69870), 0x45A);
    platform::write_u32(crate::platform::rel(0x80C69878), 0x45C);
    platform::write_u32(crate::platform::rel(0x80C69880), 0x461);
    platform::write_u32(crate::platform::rel(0x80C69888), 0x462);
    platform::write_u32(crate::platform::rel(0x80C69890), 0x449);
    platform::write_u32(crate::platform::rel(0x80C69898), 0x463);
    platform::write_u32(crate::platform::rel(0x80C698A0), 0x464);
    platform::write_u32(crate::platform::rel(0x80C698A8), 0x449);
    platform::write_u32(crate::platform::rel(0x80C698B0), 0x449);

    // observed: one-time table initialization guarded by 0x80C70CB8.
    if platform::read_u8(crate::platform::rel(0x80C70CB8)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C6991C), platform::read_u32(crate::platform::rel(0x80C58D34usize)));
        platform::write_u32(crate::platform::rel(0x80C69920), platform::read_u32(crate::platform::rel(0x80C58E0Cusize)));
        platform::write_u32(crate::platform::rel(0x80C69924), platform::read_u32(crate::platform::rel(0x80C58DF0usize)));
        platform::write_u32(crate::platform::rel(0x80C69928), platform::read_u32(crate::platform::rel(0x80C58E10usize)));
        platform::write_u32(crate::platform::rel(0x80C6992C), platform::read_u32(crate::platform::rel(0x80C58D34usize)));
        platform::write_u32(crate::platform::rel(0x80C69930), platform::read_u32(crate::platform::rel(0x80C58E10usize)));
        platform::write_u32(crate::platform::rel(0x80C69934), platform::read_u32(crate::platform::rel(0x80C58E14usize)));
        platform::write_u32(crate::platform::rel(0x80C69938), platform::read_u32(crate::platform::rel(0x80C58E10usize)));
        platform::write_u8(crate::platform::rel(0x80C70CB8), 1);
    }

    // observed: s__daEnBossRoy_c__StateID_AirSpin_80c6a423 + 1
    register_state(crate::platform::rel(0x80C70884), crate::platform::rel(0x80C6A1C0), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C468E0), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70878), crate::platform::rel(0x80C6A424));
    // observed: s_daEnBossRoy_c__StateID_AirWait_80c6a444
    register_state(crate::platform::rel(0x80C708C4), crate::platform::rel(0x80C6A1E4), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C468F0), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C708B8), crate::platform::rel(0x80C6A444));
    // observed: s_daEnBossRoy_c__StateID_QuakeFall_80c6a464
    register_state(crate::platform::rel(0x80C70904), crate::platform::rel(0x80C6A208), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46900), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C708F8), crate::platform::rel(0x80C6A464));
    // observed: s_daEnBossRoy_c__StateID_Quake_80c6a488
    register_state(crate::platform::rel(0x80C70944), crate::platform::rel(0x80C6A22C), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46910), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70938), crate::platform::rel(0x80C6A488));
    // observed: s_daEnBossRoy_c__StateID_DieFumi_80c6a4a8
    register_state(crate::platform::rel(0x80C70984), crate::platform::rel(0x80C6A250), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A580), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70978), crate::platform::rel(0x80C6A4A8));
    // observed: s_daEnBossRoy_c__StateID_BigJump_80c6a4c8
    register_state(crate::platform::rel(0x80C709C4), crate::platform::rel(0x80C6A274), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A570), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C709B8), crate::platform::rel(0x80C6A4C8));
    // observed: s_daEnBossRoy_c__StateID_DemoAwake_80c6a4e8
    register_state(crate::platform::rel(0x80C70A04), crate::platform::rel(0x80C6A298), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A560), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C709F8), crate::platform::rel(0x80C6A4E8));
    // observed: s_daEnBossRoy_c__StateID_DemoAwake_80c6a50c
    register_state(crate::platform::rel(0x80C70A44), crate::platform::rel(0x80C6A2BC), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A550), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70A38), crate::platform::rel(0x80C6A50C));
    // observed: s_daEnBossRoy_c__StateID_DemoIkaku_80c6a534
    register_state(crate::platform::rel(0x80C70A84), crate::platform::rel(0x80C6A2E0), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A540), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70A78), crate::platform::rel(0x80C6A534));
    // observed: s_daEnBossRoy_c__StateID_DemoIkaku_80c6a558
    register_state(crate::platform::rel(0x80C70AC4), crate::platform::rel(0x80C6A304), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A530), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70AB8), crate::platform::rel(0x80C6A558));
    // observed: s_daEnBossRoy_c__StateID_DemoFall_80c6a580
    register_state(crate::platform::rel(0x80C70B04), crate::platform::rel(0x80C6A328), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46920), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70AF8), crate::platform::rel(0x80C6A580));
    // observed: s_daEnBossRoy_c__StateID_DemoFallE_80c6a5a0
    register_state(crate::platform::rel(0x80C70B44), crate::platform::rel(0x80C6A34C), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46930), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70B38), crate::platform::rel(0x80C6A5A0));
    // observed: s_daEnBossRoy_c__StateID_DemoEscap_80c6a5c4
    register_state(crate::platform::rel(0x80C70B84), crate::platform::rel(0x80C6A370), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A520), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70B78), crate::platform::rel(0x80C6A5C4));
    // observed: s_daEnBossRoy_c__StateID_DemoEscap_80c6a5f0
    register_state(crate::platform::rel(0x80C70BC4), crate::platform::rel(0x80C6A394), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46940), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70BB8), crate::platform::rel(0x80C6A5F0));
    // observed: s_daEnBossRoy_c__StateID_DemoEscap_80c6a618
    register_state(crate::platform::rel(0x80C70C04), crate::platform::rel(0x80C6A3B8), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46950), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70BF8), crate::platform::rel(0x80C6A618));
    // observed: s_daEnBossRoy_c__StateID_ShellAtk_80c6a640
    register_state(crate::platform::rel(0x80C70C44), crate::platform::rel(0x80C6A3DC), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C4A510), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70C38), crate::platform::rel(0x80C6A640));
    // observed: s_daEnBossRoy_c__StateID_ShellAtk__80c6a660
    register_state(crate::platform::rel(0x80C70C84), crate::platform::rel(0x80C6A400), crate::platform::rel(0x80C6A684), crate::platform::rel(0x80C46960), crate::platform::rel(0x80C4A4B0), crate::platform::rel(0x80C70C78), crate::platform::rel(0x80C6A660));
}

/// Roy state teardown runner (17 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4a4b0`, address `0x80C4A4B0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a4b0_FUN_80c4a4b0.c`.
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
/// high - identical body; the role comes from the Roy registrar.
pub unsafe fn forward_80c4a4b0(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Initializes a Roy-family boss actor.
///
/// Uses Roy's motion constants (`0x80C58D30..0x80C58D40`), the clip table at
/// `0x80C69528..0x80C696C8`, the four-word block at `+0x164..+0x170`, and the
/// effect name `Wm_ro_shelltail` (`0x80C58CE4`). Roy's body does not copy the
/// spawn position into an extra triple.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c46970`, address `0x80C46970`, size 408 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46970_FUN_80c46970.c`.
///
/// # Arguments
/// * `actor` - allocated boss actor.
///
/// # Returns
/// `1`, the constructor-success value.
///
/// # Side effects
/// Writes the full initial actor state, including the clip table and
/// `Wm_ro_shelltail`.
///
/// # Safety
/// `actor` must point to a writable object of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - stores and calls are exact; field roles are inferred.
pub unsafe fn init_roy_actor_80c46970(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossRoy::OFFSET_MODEL_CALLBACK) as u32);

    let light = platform::read_u32(crate::platform::rel(0x80C5_8D30));
    let base = platform::read_u32(crate::platform::rel(0x80C5_8D34));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_8D38));
    let other = platform::read_u32(crate::platform::rel(0x80C5_8D3C));
    let tail = platform::read_u32(crate::platform::rel(0x80C5_8D40));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(other));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(base));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(tail));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(base));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);

    let scale = vcall1(actor + DaEnBossRoy::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DBaseActor::at(actor).angle().set_y(((side * scale as i32) as u16) as i16);

    platform::call0(0x800B_30C0);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_8D44)));
    DBaseActor::at(actor).set_unk_844(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D48))));
    DaEnBossRoy::at(actor).set_unk_750(crate::platform::rel(0x80C6_9528)); // &PTR_DAT_80c69528
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_9558)); // &PTR_s_jump_st_80c69558
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_95CC)); // &PTR_s_throw_st_80c695cc
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_9630)); // &PTR_s_damage_80c69630
    DaEnBossRoy::at(actor).set_unk_760(crate::platform::rel(0x80C6_96C8)); // &PTR_DAT_80c696c8

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8CBC),
    );
    DBaseActor::at(actor).set_unk_164(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_991C))));
    DBaseActor::at(actor).set_unk_168(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_9920))));
    DBaseActor::at(actor).set_unk_16c(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_9924))));
    DActor::at(actor).set_unk_170_u32(platform::read_u32(crate::platform::rel(0x80C6_9928)));
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);

    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8C74),
        crate::platform::rel(0x80C5_8C68),
        crate::platform::rel(0x80C5_8C80),
    );

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_8CE4)); // s_Wm_ro_shelltail
    DaEnBossRoy::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_9840));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);
    1
}

/// Allocates `0x10E8` bytes and constructs the `0x10E8`-byte base phase object.
///
/// `// inferred:` the class vtable `0x80C69A00` is the base vtable that the
/// [`da_en_boss_castle_roy_c_class_init`] constructor installs before switching to `0x80C5D3B8`, so
/// this is the base-class allocator of that family.
/// The constructor installs the class vtable `0x80C69A00`, stores the profile
/// pointer `0x80C6A058` at `+0xE74`, points `+0xE78` back to the actor and
/// registers two controller objects: `+0xEA8` with the shared `0x114`-byte
/// callbacks and `+0xFBC` with `0x80C0A250`/`0x80C005B0` and element size
/// `0x128`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46840`, address `0x80C46840`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46840_FUN_80c46840.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocation, base-constructor call and two controller registrations.
///
/// # Safety
/// The runtime allocator and both controller helpers must be valid.
///
/// # Confidence
/// high - both registrations and every address are literal.
pub unsafe fn da_en_boss_roy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x10E8) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossRoy::OFFSET_VPTR, crate::platform::rel(0x80C6_9A00));
        platform::write_u32(this + DaEnBossRoy::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C6_A058));
        DaEnBossRoy::at(this).set_self_ptr(this as u32);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossRoy::OFFSET_UNK_EA8) as u32,
            crate::platform::rel(0x80C0_4C80usize) as u32,
            crate::platform::rel(0x80C0_4CC0usize) as u32,
            0x114,
            1,
        );
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossRoy::OFFSET_UNK_FBC) as u32,
            crate::platform::rel(0x80C0_A250usize) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            1,
        );
    }
    this
}

/// Four-slot damage relay for the Morton-family phase object.
///
/// `// inferred:` the family placement comes from the neighbouring Morton
/// registrar `0x80C45810`; the body itself only names addresses.
///
/// Takes the shared player base in the incoming `r3`, clears the four slot flags
/// at `+0xE98`, and for each matching player (live `+0x1EC`, same `+0x349`
/// byte) calls `0x80137510(player, 1)`, writes the signed halfword `150` to
/// `+0xE94` and sets that slot flag.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c47340`, address `0x80C47340`, size 168 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47340_FUN_80c47340.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the image reads the player base
///   from the incoming `r3` (`mr r25,r3`) and has no return value.
///
/// # Arguments
/// * `base` - the shared player base; the incoming `r3`.
///
/// # Side effects
/// Four slot clears, up to four damage calls and the `+0xE94` timer write.
///
/// # Safety
/// The player manager and all four player slots must be in a valid state.
///
/// # Confidence
/// high - the loop, the `lha` constant (`0x80C698EC = 150`) and the lock pair
/// are literal. This is the wave-15 sibling of [`relay_stomp_to_players_80c43860`].
pub unsafe fn flag_grounded_players_80c47340(base: usize) {
    for index in 0..4u32 {
        let slot = base + index as usize * 4;
        Rec80c47340Slot::at(slot).set_unk_e98(0);
        let player = platform::call1(0x8005_F900, index) as usize;
        if player != 0
            && platform::call1(0x8007_0CB0, (player + DActor::OFFSET_BC) as u32) != 0
            && DActor::at(player).unk_349() == Rec80c47340Base::at(base).unk_349()
        {
            platform::call2(0x8013_7510, player as u32, 1);
            Rec80c47340Base::at(base).set_unk_e94(read_i16(crate::platform::rel(0x80C6_98EC)) as i32);
            Rec80c47340Slot::at(slot).set_unk_e98(1);
        }
    }
}

/// Releases the four damage relays set by [`flag_grounded_players_80c47340`].
///
/// Walks the same four slots and calls `0x80137650` for every live player whose
/// slot flag at `+0xE98` is non-zero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c473f0`, address `0x80C473F0`, size 100 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c473f0_FUN_80c473f0.c`.
///
/// # Arguments
/// * `base` - shared player base; the incoming `r3`.
///
/// # Side effects
/// Up to four `0x80137650` calls.
///
/// # Safety
/// `base + 0xE98 + index*4` must be readable for all four indices.
///
/// # Confidence
/// medium - the loop and the slot test are exact; the export drops the
/// argument to `0x80137650`, which is recovered as the player pointer from
/// the register state at the call.
pub unsafe fn release_flagged_players_80c473f0(base: usize) {
    for index in 0..4u32 {
        let slot = base + index as usize * 4;
        let player = platform::call1(0x8005_F900, index) as usize;
        if player != 0 && Rec80c473f0Slot::at(slot).unk_e98() != 0 {
            // The export drops the argument, but r3 still holds `player`.
            platform::call1(0x8013_7650, player as u32);
        }
    }
}

/// Branches to the damage/knockback state or the normal update.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c477b0`, address `0x80C477B0`, size 172 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c477b0_FUN_80c477b0.c`.
///
/// # Arguments
/// * `actor` - boss actor with the controller chain `+0x394`.
///
/// # Side effects
/// Queries the controller for `0x803585C4`. If present, copies class slot
/// `+0x4B4` into the acceleration `+0x114`, sets `+0x848 = 1`, and sends
/// state `0x80358204` through slot `+0xD4`; otherwise calls `0x800AB7C0`.
///
/// # Safety
/// The controller chain, class vtable and `+0x60` vtable must be valid.
///
/// # Confidence
/// high - the comparison and both branch bodies are literal.
pub unsafe fn branch_by_state_query_80c477b0(actor: usize) {
    let controller = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
    let found = vcall2(controller, 0x14, controller as u32, 0x8035_85C4);

    if found != 0 {
        // observed: slot +0x4B4 returns f32 and takes the actor by convention.
        let gravity = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x4B4, actor as u32);
        DBaseActor::at(actor).set_gravity(gravity);
        DaEnBossRoy::at(actor).set_unk_848(1);
        class_call2(actor, 0xD4, actor as u32, 0x8035_8204);
    } else {
        platform::call1(0x800A_B7C0, actor as u32);
    }
}

/// Plays clip `0x529` or `0x52A` on the `+0x544` animation controller.
///
/// `// observed:` the selector is virtual slot `+0x14` on the object at
/// `+0x5F8`; slot `+0x24` differs from the wave-16 sibling [`play_sound_496_or_497_80c194e0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c476d0`, address `0x80C476D0`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c476d0_FUN_80c476d0.c`.
///
/// # Arguments
/// * `actor` - actor with the selector object `+0x5F8` and the animation
///   controller `+0x544`.
///
/// # Side effects
/// One query and one controller call with the selected clip id.
///
/// # Safety
/// Both vtable objects must be valid.
///
/// # Confidence
/// high - the branch and both clip ids are literal.
pub unsafe fn play_sound_by_hit_points_80c476d0(actor: usize) {
    let object = DEnBoss::at(actor).hit_points() as usize;
    let value = vcall1(object, 0x14, object as u32);
    let clip = if value == 0 { 0x529u32 } else { 0x52Au32 };
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x28, (actor + DEnBoss::OFFSET_SOUND) as u32, clip, 0);
}

/// Copies class slot `+0x4B4` into the vertical acceleration and switches to
/// the `0x80358204` state.
///
/// This is the second half of the wave-16 [`branch_by_state_query_80c477b0`] damage response,
/// split out for callers that do not need the `0x803585C4` test.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c47750`, address `0x80C47750`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47750_FUN_80c47750.c`.
///
/// # Arguments
/// * `actor` - actor with the class vtable at `+0x60` and acceleration
///   `+0x114`.
///
/// # Side effects
/// Writes the truncated slot result to `+0x114`, sets `+0x848 = 1`, and sends
/// `0x80358204` through class slot `+0xD4`.
///
/// # Safety
/// The class vtable must be valid.
///
/// # Confidence
/// high - the slot, the float conversion and both stores are literal.
pub unsafe fn apply_gravity_and_switch_state_80c47750(actor: usize) {
    let gravity = vcall_f32_arg1(actor + DaEnBossRoy::OFFSET_VPTR, 0x4B4, actor as u32);
    DBaseActor::at(actor).set_gravity(gravity);
    DaEnBossRoy::at(actor).set_unk_848(1);
    class_call2(actor, 0xD4, actor as u32, 0x8035_8204);
}

/// Binds the shared `damage_s` clip for the Wendy-family damage animation.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c475c0`, address `0x80C475C0`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c475c0_FUN_80c475c0.c`.
///
/// # Arguments
/// * `actor` - actor with resource `+0x600`, model `+0x604` and damage
///   animation `+0x67C`.
///
/// # Side effects
/// Looks up `damage_s` at the second string instance, installs it on `+0x67C`,
/// then calls animation slot `+0x18`.
///
/// # Safety
/// The three objects must be live.
///
/// # Confidence
/// high - identical shape to [`bind_damage_clip_80c3e560`] with a different string instance.
pub unsafe fn bind_damage_clip_80c475c0(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A190, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_9980));
    platform::call5(
        0x8016_5FD0,
        (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        handle.as_ptr() as u32,
        0,
        0,
    );
    vcall2(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x18, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32);
}

/// Compares the object name after its first `:` with a candidate name.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a750`, address `0x80C4A750`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a750_FUN_80c4a750.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns a C string.
/// * `name` - candidate string.
///
/// # Returns
/// `true` when the two suffixes match.
///
/// # Safety
/// `object` and `name` must be readable C strings.
///
/// # Confidence
/// medium - identical to [`compare_name_suffix_80c04a10`]; the string helper names are inferred.
pub unsafe fn compare_object_name_80c4a750(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Forwards the current collision handle to the selected partner object.
///
/// `0x8005F900(*(this + 0x764))` resolves the collision handle. When the
/// `+0x770` gate is set, `0x80162D00` selects the partner. The partner receives
/// a sixteen-byte block filled by `0x8006CED0` through class slot `+0x128`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c47210`, address `0x80C47210`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47210_FUN_80c47210.c`.
///
/// # Arguments
/// * `this` - actor with the collision word `+0x764` and gate `+0x770`.
///
/// # Side effects
/// One collision query, one optional selection and one virtual call.
///
/// # Safety
/// `this` must be live; the partner must accept the buffer.
///
/// # Confidence
/// high - byte-identical to the translated [`send_player_position_to_linked_actor_80c43670`]; the dispatch reads
/// the partner vtable at `target + 0x60`, as the C expression requires.
pub unsafe fn send_player_position_to_partner_80c47210(this: usize) {
    let source = platform::call1(0x8005_F900, DEnTorideKokoopa::at(this).look_player_no());
    if source != 0 {
        let target = if DEnTorideKokoopa::at(this).base_id() == 0 {
            0
        } else {
            platform::call1(0x8016_2D00, DEnTorideKokoopa::at(this).base_id())
        };
        if target != 0 {
            let mut buffer = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(0x8006_CED0, buffer.as_mut_ptr() as u32, source);
            vcall2(
                target as usize + 0x60,
                0x128,
                target,
                buffer.as_mut_ptr() as u32,
            );
        }
    }
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a670`, address `0x80C4A670`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a670_FUN_80c4a670.c`.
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
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn find_pending_chain_node_80c4a670(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c4a670Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C4_A670u32), || find_pending_chain_node_80c4a670(Rec80c4a670Current::at(current).unk_30() as usize))
    }
}

/// Reports success without touching any state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46d10`, address `0x80C46D10`, size 8 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46d10_FUN_80c46d10.c`.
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
pub unsafe fn return_1_80c46d10() -> i32 {
    1
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Wendy teardown pair; the sibling
/// [`call_interface_slot_24_80c4a840`] differs only in the hidden `r12` adjustment (`+0x18` here,
/// `+0x24` there). The pair sits immediately before the Wendy base constructor
/// [`da_en_boss_wendy_c_class_init`] and the `0x80C4A8F0` factory block.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a810`, address `0x80C4A810`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a810_FUN_80c4a810.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80c4a810(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the Wendy teardown pair; byte-identical to
/// [`call_interface_slot_18_80c4a810`] except for the hidden `r12` adjustment, which is `+0x24`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a840`, address `0x80C4A840`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a840_FUN_80c4a840.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80c4a840(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Roy: the seventeen remaining state-id factories ----------------------
//
// 0x80C49540 registers seventeen Roy states and calls one factory per state.
// These seventeen addresses are the complete set of calls that registrar makes,
// so this block closes the Roy table. Nine entries return 0x80377A04; the eight
// at 0x80C4A510..0x80C4A580 return distinct words.

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_AirSpin` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c468e0`, address `0x80C468E0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c468e0_FUN_80c468e0.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c468e0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_AirWait` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c468f0`, address `0x80C468F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c468f0_FUN_80c468f0.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c468f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_QuakeFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46900`, address `0x80C46900`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46900_FUN_80c46900.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46900() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_Quake` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46910`, address `0x80C46910`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46910_FUN_80c46910.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46910() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46920`, address `0x80C46920`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46920_FUN_80c46920.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46920() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoFallEd` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46930`, address `0x80C46930`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46930_FUN_80c46930.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46930() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoEscape_St` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46940`, address `0x80C46940`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46940_FUN_80c46940.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46940() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoEscape_Ready` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46950`, address `0x80C46950`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46950_FUN_80c46950.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46950() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoEscape_Jump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46960`, address `0x80C46960`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46960_FUN_80c46960.c`.
///
/// # Returns
/// `0x80377A04`. Nine of the seventeen Roy entries share this word; the
/// eight at `0x80C4A510..0x80C4A580` return distinct ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c46960() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Roy state id `0x80358584`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_ShellAtk` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a510`, address `0x80C4A510`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a510_FUN_80c4a510.c`.
///
/// # Returns
/// `0x80358584`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c4a510() -> u32 {
    0x8035_8584
}

/// Returns the opaque Roy state id `0x80358804`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_ShellAtk_Ed` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a520`, address `0x80C4A520`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a520_FUN_80c4a520.c`.
///
/// # Returns
/// `0x80358804`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358804_80c4a520() -> u32 {
    0x8035_8804
}

/// Returns the opaque Roy state id `0x803587C4`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoIkaku_Wait` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a530`, address `0x80C4A530`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a530_FUN_80c4a530.c`.
///
/// # Returns
/// `0x803587C4`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803587c4_80c4a530() -> u32 {
    0x8035_87C4
}

/// Returns the opaque Roy state id `0x80358784`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoIkaku` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a540`, address `0x80C4A540`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a540_FUN_80c4a540.c`.
///
/// # Returns
/// `0x80358784`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358784_80c4a540() -> u32 {
    0x8035_8784
}

/// Returns the opaque Roy state id `0x80358744`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoAwake_Wait` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a550`, address `0x80C4A550`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a550_FUN_80c4a550.c`.
///
/// # Returns
/// `0x80358744`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c4a550() -> u32 {
    0x8035_8744
}

/// Returns the opaque Roy state id `0x80358704`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DemoAwake` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a560`, address `0x80C4A560`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a560_FUN_80c4a560.c`.
///
/// # Returns
/// `0x80358704`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c4a560() -> u32 {
    0x8035_8704
}

/// Returns the opaque Roy state id `0x80358204`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_BigJump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a570`, address `0x80C4A570`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a570_FUN_80c4a570.c`.
///
/// # Returns
/// `0x80358204`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358204_80c4a570() -> u32 {
    0x8035_8204
}

/// Returns the opaque Roy state id `0x803576F4`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c49540`] calls it once while
/// registering `daEnBossRoy_c::StateID_DieFumi` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a580`, address `0x80C4A580`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a580_FUN_80c4a580.c`.
///
/// # Returns
/// `0x803576F4`, one of the eight distinct Roy ids.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c4a580() -> u32 {
    0x8035_76F4
}
