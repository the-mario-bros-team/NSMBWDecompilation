//! daEnWaterStream_c: the Wm_ob_stream emitter (unit water_stream, file d_enemiesNP). It is a dEn_c-derived actor that owns a particle emitter and a Wm_ob_stream effect helper.
//! Its own fields start at the dEn_c boundary: the variant, the emitter flag, the tracked base id and the helper.
//! The emitter is started and stopped by water_stream_toggle_cc_by_global_flags_80b24ee0, water_stream_init_cc_and_fields_164_170_80b24f90 and water_stream_toggle_activity_by_tracked_base_80b25020; water_stream_toggle_activity_by_tracked_base_80b25020 is the per-frame update.
//! The per-player counters are driven by water_stream_set_player_uzu_speed_f_and_rumble_80b25280 (horizontal gap) and its vertical twin water_stream_set_player_uzu_speed_y_and_rumble_80b253d0.
//! The constructor is da_en_water_stream_c_class_init_80b24b60 (no parameter); start there, then water_stream_toggle_activity_by_tracked_base_80b25020.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B3_2A28`.
const F32_80B32A28: usize = 0x80B3_2A28;
/// Module data at `0x80B3_29D8`.
const F32_80B329D8: usize = 0x80B3_29D8;
/// Module data at `0x80B3_2A30`.
const DATA_80B32A30: usize = 0x80B3_2A30;
/// Module data at `0x80B3_2A40`.
const DATA_80B32A40: usize = 0x80B3_2A40;
/// Module data at `0x80B3_2A50`.
const DATA_80B32A50: usize = 0x80B3_2A50;
/// Module data at `0x80B3_2A60`.
const DATA_80B32A60: usize = 0x80B3_2A60;
/// Module data at `0x80B3_2A78`.
const F32_80B32A78: usize = 0x80B3_2A78;
/// Module data at `0x80B6_CF2C`.
const STR_WM_OB_STREAM_CF2C: usize = 0x80B6_CF2C;
/// Module data at `0x80B6_CF40`.
const VTABLE_80B6CF40: u32 = 0x80B6_CF40;
/// Module data at `0x802F_D328`.
const W_802FD328: usize = 0x802F_D328;
/// Module data at `0x80B7_97A8`.
const BSS_80B797A8: usize = 0x80B7_97A8;
/// Module data at `0x80B3_2A1C`.
const DATA_80B32A1C: usize = 0x80B3_2A1C;
/// Module data at `0x80B7_97B0`.
const BSS_80B797B0: usize = 0x80B7_97B0;
/// Module data at `0x80B7_97D0`.
const BSS_80B797D0: usize = 0x80B7_97D0;
/// Module data at `0x80B7_97D8`.
const BSS_80B797D8: usize = 0x80B7_97D8;
/// Module data at `0x80B7_97F8`.
const BSS_80B797F8: usize = 0x80B7_97F8;
/// Module data at `0x80B7_9800`.
const BSS_80B79800: usize = 0x80B7_9800;
/// Module data at `0x80B7_97B4`.
const BSS_80B797B4: usize = 0x80B7_97B4;
/// Module data at `0x80B7_97DC`.
const BSS_80B797DC: usize = 0x80B7_97DC;
/// Module data at `0x80B7_9804`.
const BSS_80B79804: usize = 0x80B7_9804;
/// Module data at `0x80B3_2948`.
const DATA_80B32948: usize = 0x80B3_2948;
/// Module data at `0x80B3_2A70`.
const DATA_80B32A70: usize = 0x80B3_2A70;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;
use crate::game::layouts::{DActor, DBaseActor, DaEnWaterStream, WaterStreamOther, WmObStreamEffect};

/// `dQuake_c::shockMotor( signed char, dQuake_c::TYPE_SHOCK_e, int, bool )`.
const D_QUAKE_SHOCK_MOTOR: usize = 0x800D_8BB0;
/// `dAcPy_c::setUzuSpeedY(float)`.
const D_AC_PY_SET_UZU_SPEED_Y: usize = 0x8012_F810;
/// `dAcPy_c::setUzuSpeedF( float )`.
const D_AC_PY_SET_UZU_SPEED_F: usize = 0x8012_F8E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_48: usize = F32_80B32A28;
const F_23: usize = F32_80B329D8;
const F_0: usize = DATA_80B32A30;
const F_48_2: usize = DATA_80B32A40;
const F_14: usize = DATA_80B32A50;
const F_48_3: usize = DATA_80B32A60;
const F_5500: usize = F32_80B32A78;
const STR_WM_OB_STREAM: usize = STR_WM_OB_STREAM_CF2C;
const F_0_0625: usize = 0x80B3_2A80;
const F_1_3: usize = 0x80B3_29DC;


/// Allocates and constructs the Wm_ob_stream emitter actor and returns it, or 0 when allocation
/// fails. Construction initialises the base actor, sets the class vtable, copies three setup words,
/// creates the effect helper and clears the handles and flags.
///
/// # Original
/// - Ghidra: `FUN_80b24b60` at `0x80B24B60` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b60_FUN_80b24b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x678` bytes and initialises the fields listed above.
///
/// # Safety
/// The allocator, the base constructor and `0x802D7AA0` must be callable.
///
/// # Confidence
/// high - the size and every store are literal; only the three `0x802FD328`
/// words have unknown roles.
pub unsafe fn da_en_water_stream_c_class_init_80b24b60() -> usize {
    let actor = call1(F_BASE_NW, 0x678) as usize;
    let water_stream = DaEnWaterStream::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, rel(VTABLE_80B6CF40));
        water_stream.set_unk_528(platform::read_u32(W_802FD328));
        water_stream.set_unk_52c(crate::game::layouts::AgTblW802fd328::at(W_802FD328).word_4());
        water_stream.set_unk_530(crate::game::layouts::AgTblW802fd328::at(W_802FD328).word_8());
        water_stream.set_emitter_running(0);
        water_stream.set_tracked_base_id(0);
        call1(EFFECT_CT, water_stream.stream_spawner_addr());
        platform::write_u32(water_stream.stream_spawner_addr() as usize, DAT_80329958);
        water_stream.set_unk_650(0);
        water_stream.set_unk_654(0);
        water_stream.set_unk_658(0);
        water_stream.set_unk_659(0);
        water_stream.set_unk_65c(0);
        water_stream.set_unk_660(0);
    }
    actor
}


/// Computes the four orientation words of the emitter from its variant, using three direction
/// tables that are filled once on first use.
///
/// # Original
/// - Ghidra: `FUN_80b24d90` at `0x80B24D90` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24d90_FUN_80b24d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor; `+0x524` selects the variant.
///
/// # Side effects
/// Fills three BSS tables on first call and writes `+0x164`..`+0x170`.
///
/// # Safety
/// `actor` must be live, and the three BSS tables writable.
///
/// # Confidence
/// medium - the copies, strides and scales are literal; the meaning of the
/// resulting four words is `// unknown:`.
pub unsafe fn water_stream_set_fields_164_170_by_variant_80b24d90(actor: usize) {
    let stream = DaEnWaterStream::at(actor);
    // observed: the three tables live in BSS with one-byte init guards.
    if platform::read_u8(rel(BSS_80B797A8)) == 0 {
        let zero = platform::read_u32(rel(DATA_80B32A1C));
        let one = crate::game::layouts::AgTblData80b32a1c::at(rel(DATA_80B32A1C)).word_4();
        let minus_one = crate::game::layouts::AgTblData80b32a1c::at(rel(DATA_80B32A1C)).word_8();
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_0(zero);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_4(one);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_8(zero);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_c(minus_one);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_10(one);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_14(zero);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_18(minus_one);
        crate::game::layouts::AgTblBss80b797b0::at(rel(BSS_80B797B0)).set_word_1c(zero);
        platform::write_u8(rel(BSS_80B797A8), 1);
    }
    if platform::read_u8(rel(BSS_80B797D0)) == 0 {
        let zero = platform::read_u32(rel(DATA_80B32A1C));
        let one = crate::game::layouts::AgTblData80b32a1c::at(rel(DATA_80B32A1C)).word_4();
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_0(one);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_4(zero);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_8(one);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_c(zero);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_10(zero);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_14(one);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_18(zero);
        crate::game::layouts::AgTblBss80b797d8::at(rel(BSS_80B797D8)).set_word_1c(one);
        platform::write_u8(rel(BSS_80B797D0), 1);
    }
    if platform::read_u8(rel(BSS_80B797F8)) == 0 {
        let zero = platform::read_u32(rel(DATA_80B32A1C));
        let one = crate::game::layouts::AgTblData80b32a1c::at(rel(DATA_80B32A1C)).word_4();
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_0(zero);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_4(one);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_8(zero);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_c(one);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_10(one);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_14(zero);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_18(one);
        crate::game::layouts::AgTblBss80b79800::at(rel(BSS_80B79800)).set_word_1c(zero);
        platform::write_u8(rel(BSS_80B797F8), 1);
    }

    let offset = stream.variant() as usize * 8;
    let outer = ro_f32(F_48);
    let inner = ro_f32(F_23);

    let first = read_f32(rel(BSS_80B797B0) + offset);
    let first_peer = read_f32(rel(BSS_80B797B4) + offset);
    let second = read_f32(rel(BSS_80B797D8) + offset);
    let second_peer = read_f32(rel(BSS_80B797DC) + offset);
    let third = read_f32(rel(BSS_80B79800) + offset);
    let third_peer = read_f32(rel(BSS_80B79804) + offset);

    stream.set_unk_164(outer * first);
    stream.set_unk_168(outer * first_peer);
    stream.set_unk_16c(inner * second + outer * third);
    stream.set_unk_170(inner * second_peer + outer * third_peer);
}

/// Starts the emitter when either input flag word is set and passes the mask test, stops it when
/// the test fails, and returns 0 when it started the emitter and 1 otherwise.
///
/// # Original
/// - Ghidra: `FUN_80b24ee0` at `0x80B24EE0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24ee0_FUN_80b24ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Returns
/// `1` when nothing had to change, `0` when the emitter was started.
///
/// # Side effects
/// Starts or stops the emitter at `+0x148` and writes `+0x534`.
///
/// # Safety
/// `actor` must be live and the global mask pair mapped.
///
/// # Confidence
/// medium - the mask test and both emitter calls are literal; the two flag
/// words are identified only by the shared `0x8042A078` mask pair.
pub unsafe fn water_stream_toggle_cc_by_global_flags_80b24ee0(actor: usize) -> u32 {
    let stream = DaEnWaterStream::at(actor);
    let act = DActor::at(actor);
    let mut result = 1;
    let low_flags = platform::read_u32(act.unk_358_addr() as usize);
    let high_flags = stream.unk_35c();
    if high_flags != 0 || low_flags != 0 {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (high_flags & high_mask) == 0 && (low_flags & low_mask) == 0 {
            if stream.emitter_running() != 0 {
                call1(D_CC_ENTRY, act.cc().addr);
            }
            stream.set_emitter_running(0 as i32);
        } else {
            if stream.emitter_running() == 0 {
                call1(D_CC_RELEASE, act.cc().addr);
            }
            stream.set_emitter_running(1 as i32);
            result = 0;
        }
    }
    result
}

/// Re-initialises the emitter with its zeroed parameter block and loads the four orientation words
/// from the per-variant tables.
///
/// # Original
/// - Ghidra: `FUN_80b24f90` at `0x80B24F90` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24f90_FUN_80b24f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor; `+0x524` selects the table entry.
///
/// # Side effects
/// Re-initialises the `+0x148` emitter and writes four floats.
///
/// # Safety
/// `actor` must be live and `+0x524` must be in `0..3`.
///
/// # Confidence
/// medium - the calls and the four table reads are literal; the meaning of the
/// four words is `// unknown:`.
pub unsafe fn water_stream_init_cc_and_fields_164_170_80b24f90(actor: usize) {
    let stream = DaEnWaterStream::at(actor);
    let act = DActor::at(actor);
    call3(D_CC_SET, act.cc().addr, actor as u32, rel(DATA_80B32948) as u32);
    call1(D_CC_ENTRY, act.cc().addr);

    let index = stream.variant() as usize * 4;
    stream.set_unk_164(read_f32(rel(F_0) + index));
    stream.set_unk_168(read_f32(rel(F_48_2) + index));
    stream.set_unk_16c(read_f32(rel(F_14) + index));
    stream.set_unk_170(read_f32(rel(F_48_3) + index));
}

/// Validates the tracked base: while it still names a live object that passes the ground test the
/// emitter is only restarted; otherwise the id is forgotten, the emitter is stopped, and a fixed
/// effect is spawned at the actor's position together with the Wm_ob_stream spawn and the gated
/// effect.
///
/// # Original
/// - Ghidra: `FUN_80b25020` at `0x80B25020` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25020_FUN_80b25020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// Spawns effect `0x304`, touches the `+0x148` emitter and may clear
/// `+0x538`.
///
/// # Safety
/// `actor` must be live; `0x80B250F0`'s export is truncated but the call is
/// kept by address.
///
/// # Confidence
/// medium - the guard, the spawn and the two emitter calls are literal;
/// `0x80B250F0` is called by address because its export stops on bad
/// instruction data.
pub unsafe fn water_stream_toggle_activity_by_tracked_base_80b25020(actor: usize) {
    let stream = DaEnWaterStream::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    if stream.tracked_base_id() != 0 {
        let handle = call1(F_MANAGER_SEARCH_BASE_BY_ID, stream.tracked_base_id()) as usize;
        if handle == 0 || call1(D_BC_IS_FOOT, (handle + 0x1EC) as u32) == 0 {
            stream.set_tracked_base_id(0);
        }
    }

    if stream.tracked_base_id() == 0 {
        call1(D_CC_ENTRY, act.cc().addr);
        let mut position = GuestLocal::new([0u8; 12]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call5(
            SND_OBJCT_CMN_MAP_HOLD_SOUND,
            platform::read_u32(MAP_SOUND),
            0x304,
            platform::read_u32(actor),
            position.as_mut_ptr() as u32,
            0,
        );
        platform::in_frame(rel(0x80B2_5130u32), || water_stream_spawn_wm_ob_stream_effect_80b25130(actor));
        // unknown: 0x80B250F0 is a 56-byte function whose export is
        // truncated on bad instruction data; called by address.
        call1(rel(0x80B2_50F0), actor as u32);
    } else {
        call1(D_CC_RELEASE, act.cc().addr);
    }
}

/// Spawns the Wm_ob_stream effect through its helper at the actor's x and y, a fixed height, and an
/// angle taken from the variant's table.
///
/// # Original
/// - Ghidra: `FUN_80b25130` at `0x80B25130` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25130_FUN_80b25130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// One six-argument virtual spawn call; no local writes.
///
/// # Safety
/// The helper at `+0x53C` and its vtable must be valid.
///
/// # Confidence
/// medium - the six arguments and the fixed height are literal; the last
/// `s16` block's role is `// inferred:` from its position in the argument
/// list.
pub unsafe fn water_stream_spawn_wm_ob_stream_effect_80b25130(actor: usize) {
    let stream = DaEnWaterStream::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::new([0u8; 12]);
    platform::write_u32(position.as_mut_ptr() as usize, body.pos().x().to_bits());
    platform::write_u32(position.as_mut_ptr() as usize + 4, body.pos().y().to_bits());
    platform::write_u32(position.as_mut_ptr() as usize + 8, ro_u32(F_5500));

    let mut angles = GuestLocal::new([0u8; 6]);
    let angle = platform::read_u16(rel(DATA_80B32A70) + stream.variant() as usize * 2);
    platform::write_u16(angles.as_mut_ptr() as usize + 4, angle);

    let helper = stream.stream_spawner_addr() as usize;
    call6(
        platform::read_u32(WmObStreamEffect::at(helper).vtable() as usize + 0xA0) as usize,
        helper as u32,
        rel(STR_WM_OB_STREAM) as u32,
        0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        0,
    );
}

/// Spawns a small effect at the actor's position on its layer, unless the global frame flag bit is
/// set.
///
/// # Original
/// - Ghidra: `FUN_80b250f0` at `0x80B250F0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b250f0_FUN_80b250f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter actor; `+0x524` is the layer base, `+0xAC`/`+0xB0` the
///   effect position.
///
/// # Side effects
/// Tail-branches to `0x80078470` with `r3 = *(u32*)0x80429DD0`, `r5 = 2` and
/// `r4 = (u8)(*(u32*)(this+0x524) + 10)`.
///
/// # Safety
/// The actor, the global frame word and the effect manager must be mapped.
///
/// # Confidence
/// high - the `rlwinm.` + `bnelr` gate, the `mr r6,r3` and the `+10`/byte-mask
/// sequence are literal in the ELF; the export truncates after the gate.
pub unsafe fn water_stream_call_80078470_every_other_frame_80b250f0(this: usize) {
    let stream = DaEnWaterStream::at(this);
    let body = DBaseActor::at(this);
    // observed: `rlwinm. r0,r0,0,31,31` isolates bit 0 and `bnelr` returns when
    // that bit is *set*, so the effect runs only while the bit is clear.
    if platform::read_u32(FRAME_COUNTER) & 1 != 0 {
        return;
    }

    let layer = stream.variant().wrapping_add(10) & 0xFF;
    let x = body.pos().x();
    let y = body.pos().y();
    let manager = platform::read_u32(PTR_80429DD0);
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, layer, 2);
}

// --- 132b.5 `0x80B25280` x-distance effect row and lateral tilt -------------

/// Counts down the tracked player's row counter and re-arms it when it expires, spawning a shock
/// row picked by the horizontal gap between the actor and the tracked object, then applies a tilt
/// to the tracked player with a sign set by the variant.
///
/// # Original
/// - Ghidra: `FUN_80b25280` at `0x80B25280` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25280_FUN_80b25280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_ob_stream` emitter; `+0xAC` x origin, `+0x664` per-player
///   counters, `+0x524` variant word.
/// - `other`: the tracked object; `+0x60` vtable, `+0x1090` mode word.
///
/// # Side effects
/// Decrements (and re-arms) one `+0x664` counter, may spawn effect rows 13..16
/// and applies the lateral rotation setter `0x8012F8E0`.
///
/// # Safety
/// Both actors and their vtables must be live. The bucket index is **not**
/// clamped by the original, so a separation above `8 * 16` reads past the
/// tables; the translation keeps that behaviour.
///
/// # Confidence
/// high - the tables, both row sets, the `8` re-arm and the sign constant are
/// literal; the counter lives on `this` while the player byte and the mode word
/// live on `other`.
pub unsafe fn water_stream_set_player_uzu_speed_f_and_rumble_80b25280(this: usize, other: usize) {
    let other_obj = WaterStreamOther::at(other);
    let stream = DaEnWaterStream::at(this);
    let body = DBaseActor::at(this);
    let mut predicted = GuestLocal::new([0f32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, predicted.as_mut_ptr() as u32, other as u32);

    let separation = (predicted[0] - body.pos().x()) as f64;
    let index = (separation.abs() * ro_f32(F_0_0625) as f64) as i32;
    let bucket = (index as isize * 4) as usize;
    let amount = ro_f32(F_1_3) * read_f32(rel(0x80B3_2970usize).wrapping_add(bucket));

    let player_ptr = call1(
        vmethod(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr) as i8 as i32;

    let slot = this
        .wrapping_add(0x664)
        .wrapping_add((player as isize * 4) as usize);
    let count = platform::read_i32(slot) - 1;
    platform::write_i32(slot, count);
    if count < 1 {
        let rows = if other_obj.unk_1090() == 5 {
            rel(0x80B3_29B0usize)
        } else {
            rel(0x80B3_2990usize)
        };
        let row = platform::read_i32(rows.wrapping_add(bucket));
        call5(
            D_QUAKE_SHOCK_MOTOR,
            platform::read_u32(0x8042_A008),
            player as u32,
            row as u32,
            0,
            0,
        );
        platform::write_i32(slot, 8);
    }

    let mut tilt = amount as f64;
    if (stream.variant() as i32) == 3 {
        tilt = -tilt;
    }
    call2_f64(D_AC_PY_SET_UZU_SPEED_F, tilt, other as u32);
}

// --- 132b.6 `0x80B253D0` y-distance twin with the pitch tilt ----------------

/// Vertical twin of water_stream_set_player_uzu_speed_f_and_rumble_80b25280: the same counter and row logic keyed on the vertical gap, applying
/// the tilt through the other player setter with the sign chosen by the variant.
///
/// # Original
/// - Ghidra: `FUN_80b253d0` at `0x80B253D0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b253d0_FUN_80b253d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_ob_stream` emitter; `+0xB0` y origin, `+0x664` counters,
///   `+0x524` variant word.
/// - `other`: the tracked object; `+0x60` vtable, `+0x1090` mode word.
///
/// # Side effects
/// Decrements (and re-arms) one `+0x664` counter, may spawn effect rows 13..16
/// and applies the pitch rotation setter `0x8012F810`.
///
/// # Safety
/// Both actors and their vtables must be live; like the x twin the bucket index
/// is unclamped in the original and stays unclamped here.
///
/// # Confidence
/// high - instruction-for-word identical to the x twin apart from the three
/// documented differences.
pub unsafe fn water_stream_set_player_uzu_speed_y_and_rumble_80b253d0(this: usize, other: usize) {
    let other_obj = WaterStreamOther::at(other);
    let stream = DaEnWaterStream::at(this);
    let body = DBaseActor::at(this);
    let mut predicted = GuestLocal::new([0f32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, predicted.as_mut_ptr() as u32, other as u32);

    let separation = (predicted[1] - body.pos().y()) as f64;
    let index = (separation.abs() * ro_f32(F_0_0625) as f64) as i32;
    let bucket = (index as isize * 4) as usize;
    let amount = ro_f32(F_1_3) * read_f32(rel(0x80B3_2970usize).wrapping_add(bucket));

    let player_ptr = call1(
        vmethod(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr) as i8 as i32;

    let slot = this
        .wrapping_add(0x664)
        .wrapping_add((player as isize * 4) as usize);
    let count = platform::read_i32(slot) - 1;
    platform::write_i32(slot, count);
    if count < 1 {
        let rows = if other_obj.unk_1090() == 5 {
            rel(0x80B3_29B0usize)
        } else {
            rel(0x80B3_2990usize)
        };
        let row = platform::read_i32(rows.wrapping_add(bucket));
        call5(
            D_QUAKE_SHOCK_MOTOR,
            platform::read_u32(0x8042_A008),
            player as u32,
            row as u32,
            0,
            0,
        );
        platform::write_i32(slot, 8);
    }

    let mut tilt = amount as f64;
    if (stream.variant() as i32) == 1 {
        tilt = -tilt;
    }
    call2_f64(D_AC_PY_SET_UZU_SPEED_Y, tilt, other as u32);
}
