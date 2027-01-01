//! `daKokoopaRing_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806b7340Entry, Rec806b7890Data, RecDaKokoopaRingExecuteStateMoveCursor, RecDaKokoopaRingExecuteStateMoveNode, RecGlobal80429e00};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaKokoopaRing};
use crate::game::bases::*;


/// Spawns the magic-attack effect and selects the default interface state when
/// `+0x530` is set.
///
/// # Original
/// `FUN_806b7a60`, `0x806b7a60`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b7a60_FUN_806b7a60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`spawn_magicattack_st_ring_806b79e0`] and, when `+0x530` is non-zero, virtual `+0x18` on the
/// interface with state `0x8082C5C0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and both calls are explicit.
pub unsafe fn da_kokoopa_ring_execute_state_wait(actor: usize) {
    // observed: the C drops the `this` argument of 0x806B79E0; it stays in r3.
    platform::in_frame(crate::platform::rel(0x806B_79E0u32), || spawn_magicattack_st_ring_806b79e0(actor));
    if DaKokoopaRing::at(actor as usize).unk_530() != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_C5C0));
    }
}

/// Refreshes the model and either retires the actor or runs the ring-burst
/// path.
///
/// # Original
/// `FUN_806b7ad0`, `0x806b7ad0`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b7ad0_FUN_806b7ad0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x60` virtual `+0x98`, queries the interface state, then either
/// calls `0x80162510(actor)` or `0x806B7690(actor)`.
///
/// # Safety
/// `actor` must be live; `0x806B7690` is GQR-rejected and stays an address.
///
/// # Confidence
/// high - the branch and both callees are explicit.
pub unsafe fn da_kokoopa_ring_initialize_state_vanish(actor: usize) {
    // observed: the C prints no `this` for slot +0x98; it remains in r3.
    actor_method0(actor, 0x98);

    let interface = vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x2C) as usize;
    if vmethod1(interface, 0x14, crate::platform::rel(0x8082_C5C0)) == 0 {
        abi_call1!(0x8016_2510, actor);
    } else {
        // unknown: 0x806B7690 ends in a paired-single reconstruction.
        abi_call1!(crate::platform::rel(0x806B_7690), actor);
    }
}

/// Casts a downward probe and raises the impact effect and sound when close.
///
/// The ray starts at `{+0xAC, value, 6500.0}` and its returned distance must be
/// within `32.0` of the input height. The close flag is packed into bit 0 of the
/// effect argument with the player byte in bits 16-31, and the sound slot is
/// `7` normally and `6` while `+0x1040` is set.
///
/// # Original
/// - Ghidra: `FUN_806b7b70` at `0x806B7B70` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7b70_FUN_806b7b70.c`
///
/// # Arguments
/// * `this` - actor: probe origin `+0xAC`, player byte `+0x38F`, flag
///   `+0x1040`.
/// * `value` - probe height (arrives in `f1`: `fmr f31,f1`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits one `0x800929F0` effect, one `0x80078410` sound and one `0x80198FC0`
/// line.
///
/// # Safety
/// `this` must be a live actor and the three singletons `[0x80429EE8]`,
/// `[0x80429DD0]`, `[0x80429D60]` loaded.
///
/// # Confidence
/// medium - every operand, branch and store is literal; the upper bits of the
/// packed effect argument are not used by this body but their meaning is not
/// visible here.
pub unsafe fn probe_down_emit_impact_806b7b70(this: usize, value: f32) {
    let mut distance = crate::platform::GuestLocal::new( [value.to_bits(), 0u32]);
    let origin = crate::platform::GuestLocal::new( [
        DBaseActor::at(this as usize).pos().x().to_bits(),
        value.to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_AB60)), // 6500.0
    ]);
    let hit = abi_call5!(
        0x8007_57B0,
        origin.as_ptr() as usize,
        distance.as_mut_ptr() as usize,
        DActor::at(this as usize).layer() as u32,
        1,
        0xFFFF_FFFFu32
    );
    let mut close = false;
    if hit != 0
        && value - platform::read_f32(distance.as_ptr() as usize)
            < platform::read_f32(crate::platform::rel(0x807C_AB64)) // 32.0
    {
        close = true;
    }
    let mut flag = 0u32;
    if DaKokoopaRing::at(this as usize).unk_1040() == 0 && close {
        flag = 1;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_AB54)); // 1.0
    let colour = crate::platform::GuestLocal::new( [one, one, one]);
    // observed: `rlwimi r5,r0,1,31,31` merges exactly bit 0, so the flag is not
    // shifted; bits 16-31 carry the player byte.
    let packed = ((DActor::at(this as usize).layer() as u32) << 16) | flag;
    abi_call5!(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        origin.as_ptr() as usize,
        packed,
        0xFFFF_FFFFu32,
        colour.as_ptr() as usize
    );

    let slot = if DaKokoopaRing::at(this as usize).unk_1040() != 0 {
        6
    } else {
        7
    };
    call_f32x2_u32x2(
        0x8007_8410,
        DBaseActor::at(this as usize).pos().x(),
        value,
        platform::read_u32(0x8042_9DD0),
        slot,
    );

    let mut line = crate::platform::GuestLocal::new( [0u32; 3]);
    // observed 0x806B7C78..0x806B7C7C: the flag byte and the sound object are
    // both loaded before the call to 0x8006A4B0.
    let flag_byte = DaKokoopaRing::at(this as usize).unk_1040() as u32;
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, line.as_mut_ptr() as usize, origin.as_ptr() as usize);
    abi_call5!(
        0x8019_8FC0,
        sound,
        0x282,
        line.as_ptr() as usize,
        // observed 0x806B7C78..0x806B7C94: `lbz` then `extsh r6,r30`, so the
        // byte reaches the callee zero-extended, not sign-extended as `i8`.
        flag_byte,
        0
    );
}

/// Initialises the `0x1048`-byte `wendy_ring` effect object.
///
/// # Original
/// - Ghidra: `FUN_806b7cd0` at `0x806B7CD0` (1704 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7cd0_FUN_806b7cd0.c`
///
/// # Arguments
/// * `this` - object to initialise; at least `0x1048` bytes, with the class
///   vtable at `+0x60` and the two NW4R effect handles at `+0x1274`/`+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the frame-rate cell `+0x100C`; five slot remainders at
/// `+0xCC0..+0xCD0`; 120 pose vectors at `+0x540` and their 120 weights at
/// `+0xAE0`; the ring direction at `+0xE8..+0xF0`; the flag byte `+0x348`; one
/// `0xA4`-byte record per `+0x53C` entry at `+0xCD4`; twelve counters at
/// `+0x1010..+0x103C`; `+0x1040` and `+0x1044`. Calls `0x806B7340`,
/// `0x806B7690`, `0x800E78E0` and the two `+0xA0` effect virtuals.
///
/// # Safety
/// `this` must be a live, writable `0x1048`-byte object carrying the vtable
/// groups named above.
///
/// # Confidence
/// medium - every guard, store, constant and call target is literal; the two
/// `psq_l ...,qr3,w1` conversions in block T depend on the main.dol GQR3 word
/// (no `mtspr GQRn` exists in `d_basesNP`). The `1/256` compensation multiplier
/// at `0x807CAB68` pins that descriptor to S16/scale 8, so both conversions are
/// written as `(s16)half / 256`.
pub unsafe fn da_kokoopa_ring_initialize_state_move(this: usize) {
    // Block Q - `+0x100C` ends up 1.0 on all three paths. The two 1.0 cells are
    // distinct (`0x807CAB54` and `0x807CABD4`) but hold the same value, and both
    // `bl` sites pass `this` (r3 is never rewritten before them).
    let rate = if crate::platform::call1(crate::platform::rel(0x806B_7830usize), this as u32) == 0 {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    } else if crate::platform::call1(crate::platform::rel(0x806B_7830usize), this as u32) == 1 {
        platform::read_f32(crate::platform::rel(0x807C_ABD4))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    };
    DaKokoopaRing::at(this as usize).set_weight(rate);

    // Block R - `(120 - period) % 120` for the five slot periods. The stream
    // uses the signed `% 120` idiom (`mulhw 0x88888889`, `srawi 6`, sign fix),
    // which is exact for these non-negative operands.
    let periods = [
        crate::platform::rel(0x807C_AB98usize),
        crate::platform::rel(0x807C_AB9C),
        crate::platform::rel(0x807C_ABA0),
        crate::platform::rel(0x807C_ABA4),
        crate::platform::rel(0x807C_ABA8),
    ];
    for (index, cell) in periods.iter().enumerate() {
        let period = platform::read_u32(*cell) as i32;
        platform::write_u32(
            this + DaKokoopaRing::OFFSET_CURSORS + index * 4,
            ((120 - period) % 120) as u32,
        );
    }

    // Block S - fifteen unrolled groups of eight slots, i.e. 120 pose vectors
    // at `+0x540` (stride 12) and 120 copies of `+0x100C` at `+0xAE0`.
    let position = [
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(this as usize).pos().z(),
    ];
    let weight = DaKokoopaRing::at(this as usize).weight();
    for slot in 0..120usize {
        let vector = this + DaKokoopaRing::OFFSET_POINTS + slot * 12;
        platform::write_f32(vector, position[0]);
        platform::write_f32(vector + 4, position[1]);
        platform::write_f32(vector + 8, position[2]);
        platform::write_f32(this + DaKokoopaRing::OFFSET_WEIGHTS + slot * 4, weight);
    }

    // Block T - the ring direction. `extract_second_nibble_806b7800` returns 0 or 1 and indexes the
    // two-entry 1.2 float pair at `0x807CAB7C`.
    let variant =
        crate::platform::call1(crate::platform::rel(0x806B_7800usize), this as u32) as usize;
    let radius = platform::read_f32(crate::platform::rel(0x807C_AB7C) + variant * 4);
    // observed: `rlwinm r0,r0,13,0,18` is `slwi r0,r0,13`, so only the low three
    // bits of `+0x1048` survive in the halfword that `sth`/`extsh` handle.
    let half = (DaKokoopaRing::at(this as usize).unk_1048() << 13) as u16;
    // observed: `sth` to r1+0xA, then `psq_l f1,0(r5),1,qr3`; GQR3 is
    // 0x00050005 (u16), so the halfword converts unsigned.
    let radians = half as f32 * platform::read_f32(crate::platform::rel(0x807C_AB68));
    // inferred: 0x80237C40 is the cosine helper and 0x80237BD0 the sine helper
    // (they feed the x/z pair here and the z/x pair in da_wm_island_calc_sway_offset).
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);
    DBaseActor::at(this as usize).speed().set_x(radius * cosine);
    DBaseActor::at(this as usize).speed().set_y(radius * sine);
    DBaseActor::at(this as usize)
        .speed()
        .set_z(platform::read_f32(crate::platform::rel(0x807C_AB48)));
    // observed: `addi -0x4000` + `clrlwi 16` + `cmplwi 0x7fff` + `cntlzw` is the
    // halfword test `(u16)(half - 0x4000) <= 0x7FFF`.
    DActor::at(this as usize).set_facing((half.wrapping_sub(0x4000) <= 0x7FFF) as u8);

    // Block U - one 0xA4-byte record per `+0x53C` entry, with the weight table at
    // `0x807CAB84` (0.75, 0.70, 0.42, 0.28, 0.20) scaled by 10.0.
    let mut record = 0usize;
    while (record as i32) < DaKokoopaRing::at(this).record_count() {
        let base = this + DaKokoopaRing::OFFSET_RECORDS + record * 0xA4;
        abi_call3!(
            0x8008_C3E0,
            base,
            this,
            crate::platform::rel(0x807F_5D94u32)
        );
        let table = platform::read_u32(this + DaKokoopaRing::OFFSET_CURSORS + record * 4);
        let scale = platform::read_f32(crate::platform::rel(0x807C_AB84) + record * 4)
            * platform::read_f32(crate::platform::rel(0x807C_ABCC));
        let offset = (DaKokoopaRing::OFFSET_WEIGHTS as u32).wrapping_add(table.wrapping_mul(4));
        let value = platform::read_f32((this as u32).wrapping_add(offset) as usize) * scale;
        platform::write_f32(this + DaKokoopaRing::OFFSET_OFFSET + record * 0xA4, value);
        platform::write_f32(this + DaKokoopaRing::OFFSET_UNK_CFC + record * 0xA4, value);
        crate::platform::guest_fn!(0x8008_C330, fn(u32, f32))(base as u32, scale);
        record += 1;
    }

    // Block V - twelve counters. Three are copied raw from the `0x807F5DB8..`
    // block; the other nine go through the 0x43300000 signed-int ladder.
    DaKokoopaRing::at(this as usize)
        .set_unk_1010(platform::read_u32(crate::platform::rel(0x807F_5DB8)));
    DaKokoopaRing::at(this as usize)
        .set_unk_1020(platform::read_u32(crate::platform::rel(0x807F_5DC8)));
    DaKokoopaRing::at(this as usize)
        .set_unk_1030(platform::read_u32(crate::platform::rel(0x807F_5DD8)));
    let ladder = platform::read_f32(crate::platform::rel(0x807C_AB6C)); // 4096.0
    let weight = platform::read_f32(crate::platform::rel(0x807C_AB84)); // 0.75
    let sources = [
        crate::platform::rel(0x807F_5DBCusize),
        crate::platform::rel(0x807F_5DC0),
        crate::platform::rel(0x807F_5DC4),
        crate::platform::rel(0x807F_5DCC),
        crate::platform::rel(0x807F_5DD0),
        crate::platform::rel(0x807F_5DD4),
        crate::platform::rel(0x807F_5DDC),
        crate::platform::rel(0x807F_5DE0),
        crate::platform::rel(0x807F_5DE4),
    ];
    let targets = [
        0x1014usize,
        0x1018,
        0x101C,
        0x1024,
        0x1028,
        0x102C,
        0x1034,
        0x1038,
        0x103C,
    ];
    for index in 0..9 {
        // observed: `xoris 0x8000` with the 2^52 magic double at `0x807CAB70`
        // reads each raw word as a signed 32-bit integer; `/4096.0 * 4096.0` is
        // the stream's own round trip and `fctiwz` truncates toward zero.
        let raw = platform::read_u32(sources[index]) as i32 as f32;
        let scaled = ladder * (raw / ladder * weight);
        platform::write_u32(this + targets[index], scaled as i32 as u32);
    }

    // Block W - collision registration, the mixed ground probe and the
    // per-entry emitter.
    abi_call5!(
        0x8006_D090,
        this + DActor::OFFSET_BC,
        this,
        this + DaKokoopaRing::OFFSET_UNK_1020,
        this + DaKokoopaRing::OFFSET_UNK_1010,
        this + DaKokoopaRing::OFFSET_UNK_1030
    );
    let hit = call_f32x2_u32x2(
        0x8007_5270,
        DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(this as usize).pos().y(),
        DActor::at(this as usize).layer() as u32,
        0,
    );
    DaKokoopaRing::at(this as usize).set_unk_1040((hit == 1) as u8);
    crate::platform::call1(crate::platform::rel(0x806B_7340usize), this as u32);

    // Block X - the two ring effects. Each is a `+0xA0` virtual of a distinct
    // NW4R handle (`+0x1274` and `+0x1388`) receiving the effect name,
    // two zeros, the record written by
    // `0x800E78E0` and (first call only) the `{+0xDC, +0xE0, +0xE4}` vector.
    let record = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 3]);
    abi_call4!(
        0x800E_78E0,
        record.as_mut_ptr() as usize,
        this + DaKokoopaRing::OFFSET_UNK_3F0,
        crate::platform::rel(0x807F_5E00u32),
        0x8037_7DC8
    );
    let position = crate::platform::GuestLocal::at_frame(
        0xC,
        [
            DBaseActor::at(this as usize).scale().x(),
            DBaseActor::at(this as usize).scale().y(),
            DBaseActor::at(this as usize).scale().z(),
        ],
    );
    let appear = ptr_at((DaKokoopaRing::at(this).unk_1274() as usize) + 0xA0);
    let show = platform::guest_fn!(appear, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> f64);
    let next_f1 = show(
        (this + DaKokoopaRing::OFFSET_UNK_1274) as u32,
        crate::platform::rel(0x807F_5E38),
        0,
        record.as_mut_ptr() as u32,
        0,
        position.as_mut_ptr() as u32,
        position[1],
        position[0],
    );
    let tail = ptr_at((DaKokoopaRing::at(this).unk_1388() as usize) + 0xA0);
    // No lfs between the two virtual calls. The second sees the returned f1.
    let show_tail = platform::guest_fn!(tail, fn(u32, u32, u32, u32, u32, u32, f64));
    show_tail(
        (this + DaKokoopaRing::OFFSET_UNK_1388) as u32,
        crate::platform::rel(0x807F_5E4C),
        0,
        record.as_mut_ptr() as u32,
        0,
        0,
        next_f1,
    );

    // Block Y - `emit_ringburst_effects_806b7690` runs when any probe is non-zero: `bc 4,2` after
    // the first two calls branches on `!= 0`, and `bc 12,2` after the third
    // skips the call on `== 0`. The intuitive `q1 == 0 && q2 == 0 && q3 != 0`
    // reading would invert the last test, so the branches are transcribed.
    let first = abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);
    if first != 0
        || abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        || abi_call1!(0x8006_DB30, this + DActor::OFFSET_BC) != 0
    {
        crate::platform::call1(crate::platform::rel(0x806B_7690usize), this as u32);
    }

    // Block Z.
    DaKokoopaRing::at(this as usize).set_unk_1044(0);
}

/// Samples the `wendy` ring trail once per frame.
///
/// Probes the stage surface under the boss, integrates the scaled velocity,
/// smooths the two spacing values, advances the five 120-entry cursors, exports
/// the five ring nodes and then runs the bounce, wall, contact and flush gates.
///
/// # Original
/// - Ghidra: `FUN_806b8380` at `0x806B8380` (1,500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8380_FUN_806b8380.c`
///
/// # Arguments
/// * `this` - `wendy` boss actor; position `+0xAC..+0xB4`, ring history
///   `+0x540`/`+0xAE0`, cursors `+0xCC0..+0xCD0`, nodes at `+0xCF0 + 164*i`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position history, the five node records, the `+0x348` reversal
/// flag, the `+0x1008`/`+0x100C` spacings and the `+0x1040` contact byte; spawns
/// `Wm_we_ringhit` twice and plays sound `1358` through `0x80198FC0`.
///
/// # Safety
/// `this` must be a live boss actor whose `+0x3F0` model object and `+0x1604`
/// effect object are constructed; `0x80429E00` must be a live ceiling object.
///
/// # Confidence
/// medium - all arithmetic, table values and both action names are literal;
/// `0x8006CD40`, `0x8006CED0` and `0x800E78E0` are unclaimed and are called with
/// the shapes shown. The C stores `+0x100C`, not `+0x1008`, in the scalar
/// history.
pub unsafe fn da_kokoopa_ring_execute_state_move(this: usize) {
    let mut height = crate::platform::GuestLocal::at_frame(
        0x10,
        platform::read_f32(crate::platform::rel(0x807C_AB48)),
    ); // observed: `float local_a0[0]`
       // The probe saves our r29 at -0x80+0x34. Its slot is later the
       // translation word of the temporary matrix in 0x800E7880 (-0x60+8+0xC).
    let preserve_probe_spill = || {
        #[cfg(feature = "guest-memory")]
        {
            let saved = platform::GuestLocal::at_frame(
                0u32.wrapping_sub(0x4C),
                platform::rel(0x807F_5D88u32),
            );
            let _ = saved.as_ptr();
        }
    };
    let probe = call_f32x2_u32x2(
        0x8007_5270,
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DActor::at(this).layer() as u32,
        (height.as_mut_ptr() as *mut f32) as u32,
    );

    preserve_probe_spill();
    let saved = crate::platform::GuestLocal::at_frame(
        0x70,
        [
            DBaseActor::at(this).speed().x().to_bits(),
            DBaseActor::at(this).speed().y().to_bits(),
            DBaseActor::at(this).speed().z().to_bits(),
        ],
    );
    let _ = saved.as_ptr();
    let scale = if probe == 1 {
        platform::read_f32(crate::platform::rel(0x807C_ABD0))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_AB54))
    };
    DBaseActor::at(this)
        .speed()
        .set_x(DBaseActor::at(this).speed().x() * scale);
    DBaseActor::at(this)
        .speed()
        .set_y(DBaseActor::at(this).speed().y() * scale);
    DBaseActor::at(this)
        .speed()
        .set_z(DBaseActor::at(this).speed().z() * scale);
    abi_call1!(0x8006_CD40, this);
    DBaseActor::at(this).speed().set_x(f32::from_bits(saved[0]));
    DBaseActor::at(this).speed().set_y(f32::from_bits(saved[1]));
    DBaseActor::at(this).speed().set_z(f32::from_bits(saved[2]));

    let mut target = crate::platform::GuestLocal::at_frame(
        0xc,
        (platform::read_f32(crate::platform::rel(0x807C_AB54)) - DaKokoopaRing::at(this).weight())
            * platform::read_f32(crate::platform::rel(0x807C_ABC4)),
    );
    if probe == 1 {
        *target *= platform::read_f32(crate::platform::rel(0x807C_ABD0));
    }
    let spacing = call_f32_u32x2_f32(
        crate::platform::rel(0x8065_C210),
        platform::read_f32(crate::platform::rel(0x807C_ABBC)),
        (this + DaKokoopaRing::OFFSET_SPACING) as u32,
        (target.as_mut_ptr() as *mut f32) as u32,
    );
    DaKokoopaRing::at(this).set_spacing(spacing);

    let mut blended =
        crate::platform::GuestLocal::at_frame(8, DaKokoopaRing::at(this).weight() + spacing);
    let normalised = call_f32_u32x2_f32(
        crate::platform::rel(0x8065_C210),
        platform::read_f32(crate::platform::rel(0x807C_ABC0)),
        (this + DaKokoopaRing::OFFSET_WEIGHT) as u32,
        (blended.as_mut_ptr() as *mut f32) as u32,
    );
    DaKokoopaRing::at(this).set_weight(normalised);
    for k in 0..5usize {
        let next = platform::read_u32(this + DaKokoopaRing::OFFSET_CURSORS + k * 4).wrapping_add(1);
        platform::write_u32(
            this + DaKokoopaRing::OFFSET_CURSORS + k * 4,
            (next as i32 % 120) as u32,
        );
    }

    let cursor0 = DaKokoopaRing::at(this).cursors() as i32 as isize;
    let sample = (this + DaKokoopaRing::OFFSET_POINTS).wrapping_add_signed(cursor0 * 12);
    platform::write_u32(sample, DBaseActor::at(this).pos().x().to_bits());
    platform::write_u32(sample + 4, DBaseActor::at(this).pos().y().to_bits());
    platform::write_u32(sample + 8, DBaseActor::at(this).pos().z().to_bits());
    platform::write_u32(
        (this + DaKokoopaRing::OFFSET_WEIGHTS).wrapping_add_signed(cursor0 * 4),
        DaKokoopaRing::at(this).weight().to_bits(),
    );

    let mut node = this;
    let mut cursor = this;
    let mut i = 0;
    while i < DaKokoopaRing::at(this).record_count() {
        let index = RecDaKokoopaRingExecuteStateMoveCursor::at(cursor).unk_cc0() as i32 as isize;
        let history = (this + DaKokoopaRing::OFFSET_POINTS).wrapping_add_signed(index * 12);
        let dx = platform::read_f32(history) - DBaseActor::at(this).pos().x();
        let dy = platform::read_f32(history + 4) - DBaseActor::at(this).pos().y();
        // observed: the z difference is computed into a stack slot but never
        // stored in the node record.
        let dz = platform::read_f32(history + 8) - DBaseActor::at(this).pos().z();
        RecDaKokoopaRingExecuteStateMoveNode::at(node).set_unk_cf0(dx);
        RecDaKokoopaRingExecuteStateMoveNode::at(node).set_unk_cf4(dy);
        let factor = platform::read_f32(crate::platform::rel(0x807C_ABCC))
            * platform::read_f32(crate::platform::rel(0x807C_AB84) + i as usize * 4);
        let index = RecDaKokoopaRingExecuteStateMoveCursor::at(cursor).unk_cc0() as i32 as isize;
        cursor += 4;
        let scaled = platform::read_f32(
            (this + DaKokoopaRing::OFFSET_WEIGHTS).wrapping_add_signed(index * 4),
        ) * factor;
        i += 1;
        RecDaKokoopaRingExecuteStateMoveNode::at(node).set_unk_cf8(scaled);
        RecDaKokoopaRingExecuteStateMoveNode::at(node).set_unk_cfc(scaled);
        node += 0xA4;
        let _ = dz;
    }

    let ceiling_object = platform::read_u32(0x8042_9E00) as usize;
    let ceiling = RecGlobal80429e00::at(ceiling_object).unk_3c();
    let bounced = (DBaseActor::at(this).speed().y()
        > platform::read_f32(crate::platform::rel(0x807C_AB48))
        && abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0)
        || (DBaseActor::at(this).speed().y()
            > platform::read_f32(crate::platform::rel(0x807C_AB48))
            && (ceiling - platform::read_f32(crate::platform::rel(0x807C_AB4C)))
                <= DBaseActor::at(this).pos().y())
        || (DBaseActor::at(this).speed().y()
            < platform::read_f32(crate::platform::rel(0x807C_AB48))
            && abi_call1!(0x8006_DB30, this + DActor::OFFSET_BC) != 0);
    if bounced {
        let negated = -DBaseActor::at(this).speed().y();
        let next = DaKokoopaRing::at(this).spacing()
            + platform::read_f32(crate::platform::rel(0x807C_ABB8));
        DBaseActor::at(this).speed().set_y(negated);
        DaKokoopaRing::at(this).set_spacing(next);
        let mut offset = DaKokoopaRing::at(this).offset();
        if platform::read_f32(crate::platform::rel(0x807C_AB48)) <= negated {
            offset = -offset;
        }
        let mut position = crate::platform::GuestLocal::at_frame(
            0x58,
            [
                DBaseActor::at(this).pos().x().to_bits(),
                (offset + DBaseActor::at(this).pos().y()).to_bits(),
                platform::read_u32(crate::platform::rel(0x807C_AB5C)),
            ],
        );
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_5E5Cu32),
            0,
            position.as_mut_ptr(),
            0,
            0
        );
        let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x34, [0u32; 3]);
        abi_call2!(0x8006_CED0, matrix.as_mut_ptr(), this);
        let sound = platform::read_u32(0x8042_9D60);
        let underwater = DaKokoopaRing::at(this).unk_1040();
        let mut snapshot = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u32; 2]);
        abi_call2!(0x8006_A4B0, snapshot.as_mut_ptr(), matrix.as_mut_ptr());
        abi_call5!(
            0x8019_8FC0,
            sound,
            0x54E,
            snapshot.as_mut_ptr(),
            underwater as u32,
            0
        );
    }

    let wall = abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);
    if wall != 0 {
        let old = DBaseActor::at(this).speed().x();
        let next = DaKokoopaRing::at(this).spacing()
            + platform::read_f32(crate::platform::rel(0x807C_ABB8));
        DActor::at(this).set_facing(DActor::at(this).facing() ^ 1);
        DBaseActor::at(this).speed().set_x(-old);
        DaKokoopaRing::at(this).set_spacing(next);
        let mut offset = DaKokoopaRing::at(this).offset();
        if platform::read_f32(crate::platform::rel(0x807C_AB48)) <= -old {
            offset = -offset;
        }
        let mut position = crate::platform::GuestLocal::at_frame(
            0x4c,
            [
                (offset + DBaseActor::at(this).pos().x()).to_bits(),
                DBaseActor::at(this).pos().y().to_bits(),
                platform::read_u32(crate::platform::rel(0x807C_AB5C)),
            ],
        );
        // observed: the C reuses `Wm_we_ringhit` here; the ringkira string is
        // only used by the virtual call below.
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_5E5Cu32),
            0,
            position.as_mut_ptr(),
            0,
            0
        );
        let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0u32; 3]);
        abi_call2!(0x8006_CED0, matrix.as_mut_ptr(), this);
        let sound = platform::read_u32(0x8042_9D60);
        let underwater = DaKokoopaRing::at(this).unk_1040();
        let mut snapshot = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 2]);
        abi_call2!(0x8006_A4B0, snapshot.as_mut_ptr(), matrix.as_mut_ptr());
        abi_call5!(
            0x8019_8FC0,
            sound,
            0x54E,
            snapshot.as_mut_ptr(),
            underwater as u32,
            0
        );
    }

    if DaKokoopaRing::at(this).unk_1040() == 0 && probe == 1 {
        DaKokoopaRing::at(this).set_unk_1040(1);
        crate::platform::guest_fn!(crate::platform::rel(0x806B_7B70usize), fn(usize, f32))(
            this, *height,
        );
    } else if DaKokoopaRing::at(this).unk_1040() != 0 && probe == 0 {
        DaKokoopaRing::at(this).set_unk_1040(0);
        let ceiling_object = platform::read_u32(0x8042_9E00) as usize;
        let surface = call_f32x2_u32x2(
            0x8007_5270,
            DBaseActor::at(this).pos().x(),
            ceiling - RecGlobal80429e00::at(ceiling_object).unk_44(),
            DActor::at(this).layer() as u32,
            (height.as_mut_ptr() as *mut f32) as u32,
        );
        preserve_probe_spill();
        if surface == 1 {
            crate::platform::guest_fn!(crate::platform::rel(0x806B_7B70usize), fn(usize, f32))(
                this, *height,
            );
        }
    }

    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x40, [0u32; 3]);
    abi_call4!(
        0x800E_78E0,
        matrix.as_mut_ptr(),
        this + DaKokoopaRing::OFFSET_UNK_3F0,
        crate::platform::rel(0x807F_5E00u32),
        0x8037_7DC8
    );
    let vtable = DaKokoopaRing::at(this).unk_1604() as usize;
    abi_call6!(
        platform::read_u32(vtable + 0xA0) as usize,
        this + DaKokoopaRing::OFFSET_UNK_1604,
        crate::platform::rel(0x807F_5E6Cu32),
        0,
        matrix.as_mut_ptr(),
        0,
        0
    );

    if DBaseActor::at(this).pos().x() < platform::read_f32(crate::platform::rel(0x807C_AB78))
        || (platform::call1(platform::rel(0x806B_7860usize), this as u32) == 0
            && (DaKokoopaRing::at(this).unk_1044() as i32) > 999)
    {
        crate::platform::call1(crate::platform::rel(0x806B_7690usize), this as u32);
    }
}


/// Allocates `0x1730` bytes and builds the `wendy` boss actor with its six
/// inline arrays.
///
/// # Original
/// `FUN_806b6de0`, `0x806b6de0`, 304 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b6de0_FUN_806b6de0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned because the factory chain consumes it.
///
/// # Side effects
/// Runs `0x80066FC0`, writes vtable `0x807F5E80`, initialises the accessor at
/// `+0x3D0`, clears `+0x3EC` and `+0x530`, and creates six arrays:
/// 5 x `0x40` at `+0x3F0`, 120 x `0xC` at `+0x540`, 5 x `0xA4` at `+0xCD4`,
/// 4 x `0x114` at `+0x104C`, 4 x `0xC` at `+0x14AC` and 2 x `0x128` at
/// `+0x14DC`.
///
/// # Safety
/// The allocator, base constructor and array builder must be ready.
///
/// # Confidence
/// high - every vtable, offset and array geometry is explicit.
pub unsafe fn da_kokoopa_ring_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1730) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaKokoopaRing::OFFSET_VPTR, crate::platform::rel(0x807F_5E80));
        abi_call1!(0x8006_9020, actor + DaKokoopaRing::OFFSET_ALLOCATOR);
        DaKokoopaRing::at(actor).set_res_file(0);

        // 5 model holders of 0x40 bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_UNK_3F0,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            5
        );
        DaKokoopaRing::at(actor).set_unk_530(0);

        // 120 position records of 0xC bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_POINTS,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x78
        );

        // 5 effect objects of 0xA4 bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_RECORDS,
            0x8008_C200,
            0x8008_C260,
            0xA4,
            5
        );

        // 4 objects of 0x114 bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_UNK_104C,
            crate::platform::rel(0x8064_1E10u32),
            crate::platform::rel(0x8064_1E50u32),
            0x114,
            4
        );

        // 4 periods of 0xC bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_UNK_14AC,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            4
        );

        // 2 spawners of 0x128 bytes.
        abi_call5!(
            0x802D_C9A0,
            actor + DaKokoopaRing::OFFSET_UNK_14DC,
            crate::platform::rel(0x8065_BF50u32),
            crate::platform::rel(0x8065_7200u32),
            0x128,
            2
        );
    }
    actor
}

/// Loads the `wendy` BRRES and binds one `wendy_ring` model per ring.
///
/// # Original
/// `FUN_806b7170`, `0x806b7170`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b7170_FUN_806b7170.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `wendy` object from [`da_kokoopa_ring_c_class_init`]; accessor `+0x3D0`,
///   resource `+0x3EC`, ring count `+0x53C`, holders from `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_wendy_807F5DF8` from `s_g3d_wendy_brres_807F5DE8`, stores the
/// container at `+0x3EC`, binds `s_wendy_ring_807F5E00` into one `0x40`-byte
/// holder per ring at stride `0x40`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and `+0x53C` must not exceed the five holders created
/// at `+0x3F0`.
///
/// # Confidence
/// high - all three resource strings, the loop bound and the stride are
/// explicit.
pub unsafe fn load_wendy_models_806b7170(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaKokoopaRing::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_5DF8u32),
        crate::platform::rel(0x807F_5DE8u32)
    );
    DaKokoopaRing::at(actor).set_res_file(resource);

    let mut holder = actor + DaKokoopaRing::OFFSET_UNK_3F0;
    let mut index = 0;
    while (index as i32) < (DaKokoopaRing::at(actor).record_count()) {
        let model = abi_call2!(0x8023_9E30, actor + DaKokoopaRing::OFFSET_RES_FILE, crate::platform::rel(0x807F_5E00u32));
        let mut model_binding = crate::platform::GuestLocal::new( [model]);
        abi_call6!(
            0x8016_9D90,
            holder,
            model_binding.as_mut_ptr() as u32,
            actor + DaKokoopaRing::OFFSET_ALLOCATOR,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, holder);
        holder += 0x40;
        index += 1;
    }

    abi_call1!(0x8006_90E0, actor + DaKokoopaRing::OFFSET_ALLOCATOR);
}

/// Runs the `wendy` state initialiser.
///
/// Resets the ring count from the table at `0x807CABAC`, reloads the model
/// (through [`load_wendy_models_806b7170`]), fills the scale/speed words, fills the 15
/// position blocks and 120 speed entries, rebuilds the layout, and selects one
/// of two interface states.
///
/// # Original
/// `FUN_806b6f10`, `0x806b6f10`, 604 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b6f10_FUN_806b6f10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `wendy` object from [`da_kokoopa_ring_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x120`, `+0x318..+0x32C`, `+0x534`, `+0x53C`,
/// `+0x540..+0xADF`, `+0xAE0..+0xCBF` (15 blocks), `+0xCC0..+0xCD0`,
/// `+0x1048`; calls `0x806B7800`, [`load_wendy_models_806b7170`], `0x806B77D0`, `0x806B7340`
/// and `0x806B7830`, then the interface virtual `+0x18`.
///
/// # Safety
/// `actor` must be live and fully constructed; the called helpers must accept
/// the actor in `r3`.
///
/// # Confidence
/// high - every constant, loop count and store is explicit. `0x806B7340` is
/// GQR-rejected but is called by address, as the C does.
pub unsafe fn run_wendy_state_init_806b6f10(actor: usize) -> u32 {
    let variant = abi_call1!(crate::platform::rel(0x806B_7800), actor);
    DaKokoopaRing::at(actor as usize).set_record_count(
        (platform::read_u32(crate::platform::rel(0x807C_ABAC) + variant as usize * 4)) as i32,
    );
    crate::platform::call1(crate::platform::rel(0x806B_7170usize), actor as u32);

    let shared_scale = platform::read_u32(crate::platform::rel(0x807C_AB84));
    let speed_a = platform::read_u32(crate::platform::rel(0x807C_AB4C));
    let speed_b = platform::read_u32(crate::platform::rel(0x807C_AB48));
    let speed_c = platform::read_u32(crate::platform::rel(0x807C_AB50));
    let block_speed = platform::read_u32(crate::platform::rel(0x807C_AB54));

    DBaseActor::at(actor as usize)
        .scale()
        .set_x(f32::from_bits(shared_scale));
    DBaseActor::at(actor as usize)
        .scale()
        .set_y(f32::from_bits(shared_scale));
    DBaseActor::at(actor as usize)
        .scale()
        .set_z(f32::from_bits(shared_scale));
    DActor::at(actor as usize)
        .visible_offset()
        .set_x(f32::from_bits(speed_b));
    DActor::at(actor as usize)
        .visible_offset()
        .set_y(f32::from_bits(speed_b));
    DActor::at(actor as usize)
        .visible_size()
        .set_x(f32::from_bits(speed_a));
    DActor::at(actor as usize)
        .visible_size()
        .set_y(f32::from_bits(speed_a));
    DActor::at(actor as usize)
        .unk_328()
        .set_x(f32::from_bits(speed_c));
    DActor::at(actor as usize)
        .unk_328()
        .set_y(f32::from_bits(speed_c));

    DBaseActor::at(actor as usize).set_flags_120(DBaseActor::at(actor as usize).flags_120() | 0x80);
    DaKokoopaRing::at(actor as usize).set_unk_534(platform::read_u32(0x8042_A200));

    DaKokoopaRing::at(actor as usize).set_cursors(0);
    DaKokoopaRing::at(actor as usize).set_unk_cc4(0);
    DaKokoopaRing::at(actor as usize).set_unk_cc8(0);
    DaKokoopaRing::at(actor as usize).set_unk_ccc(0);
    DaKokoopaRing::at(actor as usize).set_unk_cd0(0);

    // observed: 15 outer blocks; each writes eight 3-float positions
    // (stride 0xC) and eight float slots (stride 4) taken from +0xAC..+0xB4.
    let position_x = DBaseActor::at(actor as usize).pos().x().to_bits();
    let position_y = DBaseActor::at(actor as usize).pos().y().to_bits();
    let position_z = DBaseActor::at(actor as usize).pos().z().to_bits();
    let mut block = 0;
    while block < 15 {
        let positions = actor + DaKokoopaRing::OFFSET_POINTS + block * 0x60;
        let speeds = actor + DaKokoopaRing::OFFSET_WEIGHTS + block * 0x20;
        let mut entry = 0;
        while entry < 8 {
            platform::write_u32(positions + entry * 0xC, position_x);
            platform::write_u32(positions + entry * 0xC + 4, position_y);
            platform::write_u32(positions + entry * 0xC + 8, position_z);
            platform::write_u32(speeds + entry * 4, block_speed);
            entry += 1;
        }
        block += 1;
    }

    DaKokoopaRing::at(actor as usize)
        .set_unk_1048(abi_call1!(crate::platform::rel(0x806B_77D0), actor));
    abi_call1!(crate::platform::rel(0x806B_7340), actor);

    // observed: the C calls 0x806B7830 twice; the second result decides between
    // the two interface states and the fallback.
    let state = abi_call1!(crate::platform::rel(0x806B_7830), actor);
    if state == 0 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_C5C0),
        );
    } else if abi_call1!(crate::platform::rel(0x806B_7830), actor) == 1 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_C580),
        );
    } else {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_C5C0),
        );
    }

    1
}

/// Tests whether the interface at `+0x394` is in the `0x8082C580` state and
/// updates every ring holder.
///
/// # Original
/// `FUN_806b74b0`, `0x806b74b0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b74b0_FUN_806b74b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object; ring count `+0x53C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Queries the interface object at `+0x394` (virtuals `+0x28` and `+0x14`) and,
/// on a non-negative result, calls virtual `+0x14` on each `0x40`-byte holder
/// from `+0x3F0`.
///
/// # Safety
/// `actor` must be live and both embedded vtables must contain the slots used
/// here.
///
/// # Confidence
/// high - the sign test and both loops are explicit.
pub unsafe fn update_ring_holders_806b74b0(actor: usize) -> u32 {
    let interface = vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x28) as usize;
    let result = vmethod1(interface, 0x14, crate::platform::rel(0x8082_C580));
    if result == 0 {
        let mut holder = actor + DaKokoopaRing::OFFSET_UNK_3F0;
        let mut index = 0;
        while (index as i32) < (DaKokoopaRing::at(actor as usize).record_count()) {
            vmethod0(holder, 0x14);
            holder += 0x40;
            index += 1;
        }
    }
    1
}

/// Spawns `Wm_we_magicattack_st` at the actor position.
///
/// # Original
/// `FUN_806b79e0`, `0x806b79e0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b79e0_FUN_806b79e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `wendy` object; position `+0xAC` and spawner `+0x14DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual `+0xA0` on the spawner at `+0x14DC` with the position and the
/// `s_Wm_we_magicattack_st_807F5E20` effect name.
///
/// # Safety
/// `actor` must be live and the `+0x14DC` spawner initialised.
///
/// # Confidence
/// high - the effect name, slot and position block are explicit.
pub unsafe fn spawn_magicattack_st_ring_806b79e0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor as usize).pos().x().to_bits(),
        DBaseActor::at(actor as usize).pos().y().to_bits(),
        DBaseActor::at(actor as usize).pos().z().to_bits(),
    ]);
    let vtable = DaKokoopaRing::at(actor as usize).unk_14dc() as usize;
    let function = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        function,
        actor + DaKokoopaRing::OFFSET_UNK_14DC,
        crate::platform::rel(0x807F_5E20u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

// ---------------------------------------------------------------------------
// Wave 118: packed-nibble queries (0x806B77D0..0x806B7860)
// ---------------------------------------------------------------------------

/// Extracts the low nibble of the actor's flags and accepts it below eight.
///
/// The C computes `(word & 0xF) & -(value < 8)`, i.e. the nibble itself when it
/// is `0..7` and zero otherwise.
///
/// # Original
/// - Ghidra: `FUN_806b77d0` at `0x806B77D0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b77d0_FUN_806b77d0.c`
///
/// # Arguments
/// * `actor` - owner; flags at `+4`.
///
/// # Returns
/// The low nibble (`0..7`) or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 4` must be readable.
///
/// # Confidence
/// high - the mask, the shift and the clamp are literal.
pub unsafe fn extract_low_nibble_806b77d0(actor: usize) -> u32 {
    let value = platform::read_u32(actor + 4) & 0xF;
    if value < 8 {
        value
    } else {
        0
    }
}

/// Extracts the second nibble of the actor's flags and accepts it below two.
///
/// # Original
/// - Ghidra: `FUN_806b7800` at `0x806B7800` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7800_FUN_806b7800.c`
///
/// # Arguments
/// * `actor` - owner; flags at `+4`.
///
/// # Returns
/// The nibble at bits `4..7` (`0` or `1`) or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 4` must be readable.
///
/// # Confidence
/// high - the mask, the shift and the clamp are literal.
pub unsafe fn extract_second_nibble_806b7800(actor: usize) -> u32 {
    let value = (platform::read_u32(actor + 4) >> 4) & 0xF;
    if value < 2 {
        value
    } else {
        0
    }
}

/// Extracts the third nibble of the actor's flags and accepts it below two.
///
/// # Original
/// - Ghidra: `FUN_806b7830` at `0x806B7830` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7830_FUN_806b7830.c`
///
/// # Arguments
/// * `actor` - owner; flags at `+4`.
///
/// # Returns
/// The nibble at bits `8..11` (`0` or `1`) or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 4` must be readable.
///
/// # Confidence
/// high - the mask, the shift and the clamp are literal.
pub unsafe fn extract_third_nibble_806b7830(actor: usize) -> u32 {
    let value = (platform::read_u32(actor + 4) >> 8) & 0xF;
    if value < 2 {
        value
    } else {
        0
    }
}

/// Extracts the fourth nibble of the actor's flags and accepts it below two.
///
/// # Original
/// - Ghidra: `FUN_806b7860` at `0x806B7860` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7860_FUN_806b7860.c`
///
/// # Arguments
/// * `actor` - owner; flags at `+4`.
///
/// # Returns
/// The nibble at bits `12..15` (`0` or `1`) or `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 4` must be readable.
///
/// # Confidence
/// high - the mask, the shift and the clamp are literal.
pub unsafe fn extract_fourth_nibble_806b7860(actor: usize) -> u32 {
    let value = (platform::read_u32(actor + 4) >> 12) & 0xF;
    if value < 2 {
        value
    } else {
        0
    }
}

/// Re-orients and scales one display object per live list entry.
///
/// For every index below `+0x53C` the body reads the selection at `+0xCC0`,
/// skips entries whose `+0xAE0` weight is not above `0.1`, transforms the
/// twelve-byte `+0x540` record by the actor angles through `0x80064AF0`, and
/// then drives the `+0x7C` transform pair plus the `+0x3F0` display object with
/// three angle setters and a per-entry scale from the `0.75 / 0.7 / 0.42` table.
///
/// # Original
/// - Ghidra: `FUN_806b7340` at `0x806B7340` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7340_FUN_806b7340.c`
///
/// # Arguments
/// * `this` - emitter: count `+0x53C`, selections `+0xCC0`, weights `+0xAE0`,
///   positions `+0x540`, angles `+0x100`, objects `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x7C` transform and the `+0x3F0 + 0x40*i` display objects.
///
/// # Safety
/// `this` must be a live actor whose list length and selections index the
/// `+0x540`/`+0xAE0` arrays.
///
/// # Confidence
/// medium - control flow, the angle triple and all nine call sites are literal;
/// the third argument of `0x80064AF0` has no visible meaning.
pub unsafe fn reorient_display_objects_806b7340(this: usize) {
    let threshold = platform::read_f32(crate::platform::rel(0x807C_AB58)); // 0.1
    let count = DaKokoopaRing::at(this as usize).record_count();
    let mut index = 0i32;
    while index < count {
        let sel = platform::read_i32(this + DaKokoopaRing::OFFSET_CURSORS + index as usize * 4) as usize;
        let weight = platform::read_f32(this + DaKokoopaRing::OFFSET_WEIGHTS + sel * 4);
        if threshold < weight {
            let entry = this + 12 * sel;
            let mut value = crate::platform::GuestLocal::new( [
                Rec806b7340Entry::at(entry).unk_540(),
                Rec806b7340Entry::at(entry).unk_544(),
                Rec806b7340Entry::at(entry).unk_548(),
            ]);
            let angles = crate::platform::GuestLocal::new( [
                (DBaseActor::at(this as usize).angle().x() as u16),
                (DBaseActor::at(this as usize).angle().y() as u16),
                (DBaseActor::at(this as usize).angle().z() as u16),
            ]);
            // unknown: 0x80064AF0(v, angles_s16x3, 1) transforms `v` in place;
            // the meaning of the third argument is not visible in this REL.
            abi_call3!(
                0x8006_4AF0,
                value.as_mut_ptr() as usize,
                angles.as_ptr() as usize,
                1
            );
            call_f32x3_u32(0x801C_0BD0, value[0], value[1], value[2], (this + DBaseActor::OFFSET_MATRIX) as u32);
            abi_call2!(
                0x8016_EDD0,
                this + DBaseActor::OFFSET_MATRIX,
                angles.as_ptr().add(1) as usize
            );
            abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angles.as_ptr() as usize);
            abi_call2!(
                0x8016_EEF0,
                this + DBaseActor::OFFSET_MATRIX,
                angles.as_ptr().add(2) as usize
            );
            let display = this + DaKokoopaRing::OFFSET_UNK_3F0 + index as usize * 0x40;
            abi_call2!(0x8016_A170, display, this + DBaseActor::OFFSET_MATRIX);
            let scale = weight * platform::read_f32(crate::platform::rel(0x807C_AB84) + index as usize * 4);
            call_f32x3_u32(0x8016_A130, scale, scale, scale, display as u32);
            abi_call2!(0x8016_A1A0, display, 0);
        }
        index += 1;
    }
}

/// Refreshes the four ring-burst slots and submits each through virtual `+0xB0`.
///
/// Slots 0 and 1 probe a ground/height value with up to three attempts, each
/// retry lowering the query by `16.0`, then submit the 12-byte record at
/// `this+0x14AC+12i`. Slots 2 and 3 build a `wendy_ring` record on the stack and
/// submit that instead. The receiver of every submission is the embedded object
/// at `this+0x104C+276i`, not a pointer loaded from it.
///
/// # Original
/// - Ghidra: `FUN_806b7890` at `0x806B7890` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7890_FUN_806b7890.c`
///
/// # Arguments
/// * `this` - actor: slot object array `+0x104C` (stride `276`), record array
///   `+0x14AC` (stride `12`), probe byte `+0x38F`, effect owner `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the accepted probe value back to `+0x14B0+12i` and performs four
/// virtual submissions.
///
/// # Safety
/// `this` must be a live actor; the four `+0xB0` slots must be valid and the
/// stack record must be accepted by the callee.
///
/// # Confidence
/// medium - all four arms, the retry loop and the vtable slot are literal. The
/// `0x80377DC8` record argument is a `main.dol` zero-fill cell whose value is
/// not shipped, so it is passed by address.
pub unsafe fn follow_four_effects_806b7890(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_AB48));
    let step = platform::read_f32(crate::platform::rel(0x807C_AB50)); // 16.0
    let mut slot = 0u32;
    let mut records = this + DaKokoopaRing::OFFSET_UNK_14AC;
    let mut objects = this + DaKokoopaRing::OFFSET_UNK_104C;
    let mut data = this;

    while slot < 4 {
        if slot <= 1 {
            let mut probe = Rec806b7890Data::at(data).unk_14b0();
            let mut attempt = 0u32;
            loop {
                let mut value = crate::platform::GuestLocal::new( zero);
                // unknown: 0x80075270(actor_byte, start, probe, &out) -> accept.
                let accepted = call_f32x2_u32x2(
                    0x8007_5270,
                    Rec806b7890Data::at(data).unk_14ac(),
                    probe,
                    DActor::at(this as usize).layer() as u32,
                    (value.as_mut_ptr() as *mut f32) as u32,
                );
                if accepted != 0 {
                    Rec806b7890Data::at(data).set_unk_14b0(*value);
                    break;
                }
                attempt += 1;
                probe -= step;
                if attempt >= 3 {
                    break;
                }
            }
            abi_call4!(
                object_method(objects, 0xB0),
                objects as u32,
                records as u32,
                0,
                0
            );
        } else if slot.wrapping_sub(2) <= 1 {
            // The record is 12 bytes for slots 0/1; this arm uses a 60-byte
            // stack area (`r1+0xC..r1+0x48`) that only 0x800E78E0 writes.
            let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
            // unknown: 0x800E78E0(out, owner+0x3F0, "wendy_ring", 0x80377DC8).
            abi_call4!(
                0x800E_78E0,
                record.as_mut_ptr() as u32,
                (this + DaKokoopaRing::OFFSET_UNK_3F0) as u32,
                crate::platform::rel(0x807F_5E00u32),
                0x8037_7DC8
            );
            abi_call4!(
                object_method(objects, 0xB0),
                objects as u32,
                record.as_ptr() as u32,
                0,
                0
            );
        }
        slot += 1;
        records += 12;
        objects += 276;
        data += 12;
    }
}

/// Emits one `Wm_we_ringburst` effect per active slot and then retires or
/// advances the actor.
///
/// Each of the `+0x53C` slots indexes a 12-byte record at `+0x540`; its first
/// two floats become the position and `5500.0` the third, while the 5-entry
/// scale table at `0x807CAB84` fills the second vector. After the emissions the
/// embedded object at `+0x1388` is refreshed through virtual `+0x10`, message
/// `1359` is posted with the byte at `+0x1040`, and `0x806B7830` chooses between
/// the dispose and advance paths.
///
/// # Original
/// - Ghidra: `FUN_806b7690` at `0x806B7690` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b7690_FUN_806b7690.c`
///
/// # Arguments
/// * `this` - actor: slot count `+0x53C`, index array `+0xCC0`, record array
///   `+0x540`, UI byte `+0x1040`, effect owner `+0x1388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five `0x8016C890` emissions, one virtual refresh, one
/// `0x80198FC0` message and one of `0x80064D10`/`0x80162510`.
///
/// # Safety
/// `this` must be a live actor and every index in `+0xCC0..+0xCC0+4*count` must
/// be inside the record array.
///
/// # Confidence
/// medium - offsets, the five-entry table and the message id are literal; the
/// five-argument effect contract and the role of the index array are inferred.
pub unsafe fn emit_ringburst_effects_806b7690(this: usize) {
    let lifetime = platform::read_f32(crate::platform::rel(0x807C_AB5C)); // 5500.0
    let mut slot = 0i32;
    while slot < DaKokoopaRing::at(this).record_count() as i32 {
        let index = DaKokoopaRing::at(this).unk_cc0_list(slot as usize) as usize;
        let record = this + index * 12 + 0x540;
        let position = crate::platform::GuestLocal::at_frame(0x28, [
            platform::read_u32(record),
            platform::read_u32(record + 4),
            lifetime.to_bits(),
        ]);
        let scale = platform::read_u32(crate::platform::rel(0x807C_AB84) + slot as usize * 4);
        let scales = crate::platform::GuestLocal::at_frame(0x1C, [scale, scale, scale]);
        // unknown: 0x8016C890(name, 0, &position, 0, &scale).
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_5E10u32),
            0,
            position.as_ptr() as u32,
            0,
            scales.as_ptr() as u32
        );
        slot += 1;
    }

    let pane_vtable = DaKokoopaRing::at(this as usize).unk_1388() as usize;
    abi_call1!(
        platform::read_u32(pane_vtable + 0x10) as usize,
        (this + DaKokoopaRing::OFFSET_UNK_1388) as u32
    );

    // observed: the message singleton cell is 0x80429D60; the wave-132 prose
    // printed 0x80439D60, but the shipped pair is `lis r3,0x8043` followed by
    // `lwz r31,-25248(r3)`, i.e. 0x80430000 - 0x62A0.
    let mut text = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 3]);
    let mut payload = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    abi_call2!(0x8006_CED0, text.as_mut_ptr() as u32, this);
    let byte = DaKokoopaRing::at(this).unk_1040();
    let message = platform::read_u32(0x8042_9D60);
    abi_call2!(
        0x8006_A4B0,
        payload.as_mut_ptr() as u32,
        text.as_ptr() as u32
    );
    abi_call5!(
        0x8019_8FC0,
        message,
        1359,
        payload.as_ptr() as u32,
        // observed: `lbz` + `extsh` leaves the byte in `0..255`; the sign
        // extension applies to the zero-extended halfword, not the byte.
        byte as u32,
        0
    );

    if abi_call1!(crate::platform::rel(0x806B_7830), this) == 0 {
        abi_call2!(0x8006_4D10, this, 0);
    } else {
        abi_call1!(0x8016_2510, this);
    }
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806b8cf0` at `0x806B8CF0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8cf0_FUN_806b8cf0.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - identical word sequence to [`s_f_state_virtual_id_da_kazan_mgr_destruct`]; a separate body because
/// each class registers its own destructor.
pub unsafe fn delete_destructor_806b8cf0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b8e10` at `0x806B8E10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8e10_FUN_806b8e10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b8e10` at `0x806B8E10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8e10_FUN_806b8e10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806b8e10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b8e40` at `0x806B8E40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8e40_FUN_806b8e40.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b8e40` at `0x806B8E40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b8e40_FUN_806b8e40.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806b8e40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
