//! Big Wiggler (file wiggler_big): a long segmented enemy whose head moves through the level and whose body follows it.
//! Class: daEnBigHanachan_c, derived from dEn_c, 0x938 bytes.
//! State: Dush (initializeState_Dush is da_en_big_hanachan_initialize_state_dush, executeState_Dush is da_en_big_hanachan_execute_state_dush); the other functions are helpers and setup.
//! Start at da_en_big_hanachan_c_class_init (constructor: allocates the actor and its holders) and da_en_big_hanachan_create_80a0f490 (spawn-time setup).
//! The body is a chain of 0x288-byte segments starting at the head, and the head's path is recorded in a 400-entry trail ring.
//! Per frame: da_en_big_hanachan_execute_state_dush runs the Dush update; wiggler_big_sample_trail_ring_80a10220 and wiggler_big_push_trail_record_80a10410 fill the ring.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B2_AD90`.
const FLOAT_80B2AD90: usize = 0x80B2_AD90;
/// Module data at `0x80B2_ADA0`.
const FLOAT_80B2ADA0: usize = 0x80B2_ADA0;
/// Module data at `0x80B2_ADA4`.
const FLOAT_80B2ADA4: usize = 0x80B2_ADA4;
/// Module data at `0x80B2_ADA8`.
const FLOAT_80B2ADA8: usize = 0x80B2_ADA8;
/// Module data at `0x80B2_ADAC`.
const FLOAT_80B2ADAC: usize = 0x80B2_ADAC;
/// Module data at `0x80B2_ADB0`.
const WORD_80B2ADB0: usize = 0x80B2_ADB0;
/// Module data at `0x80B3_5230`.
const F32_80B35230: usize = 0x80B3_5230;
/// Module data at `0x80B2_AE58`.
const F32_80B2AE58: usize = 0x80B2_AE58;
/// Module data at `0x80B2_AE5C`.
const F32_80B2AE5C: usize = 0x80B2_AE5C;
/// Module data at `0x80B2_AE60`.
const F32_80B2AE60: usize = 0x80B2_AE60;
/// Module data at `0x80B2_AE64`.
const F32_80B2AE64: usize = 0x80B2_AE64;
/// Module data at `0x80B2_AD9C`.
const F32_80B2AD9C: usize = 0x80B2_AD9C;
/// Module data at `0x80B3_5600`.
const STR_80B35600: usize = 0x80B3_5600;
/// Module data at `0x80B2_AD98`.
const DATA_80B2AD98: usize = 0x80B2_AD98;
/// Module data at `0x80B2_AD94`.
const DATA_80B2AD94: usize = 0x80B2_AD94;
/// Module data at `0x80B2_AE1C`.
const DATA_80B2AE1C: usize = 0x80B2_AE1C;
/// Module data at `0x80B2_AE20`.
const DATA_80B2AE20: usize = 0x80B2_AE20;
/// Module data at `0x80B2_AE2C`.
const DATA_80B2AE2C: usize = 0x80B2_AE2C;
/// Module data at `0x80B2_AE30`.
const DATA_80B2AE30: usize = 0x80B2_AE30;
/// Module data at `0x80B6_EF18`.
const TOKEN_80B6EF18: u32 = 0x80B6_EF18;
/// Module data at `0x80B2_AE34`.
const F32_80B2AE34: usize = 0x80B2_AE34;
/// Module data at `0x80B2_AE38`.
const F32_80B2AE38: usize = 0x80B2_AE38;
/// Module data at `0x80B2_ADB4`.
const F32_80B2ADB4: usize = 0x80B2_ADB4;
/// Module data at `0x8042_9EE8`.
const PTR_80429EE8: usize = 0x8042_9EE8;
/// Module data at `0x8042_9D60`.
const PTR_80429D60: usize = 0x8042_9D60;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;
/// Module data at `0x80B3_5238`.
const VTABLE_80B35238: u32 = 0x80B3_5238;
/// Module data at `0x8031_58D8`.
const VTABLE_803158D8: u32 = 0x8031_58D8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x80B2_AD90`.
const DATA_80B2AD90: usize = 0x80B2_AD90;
/// Module data at `0x8042_C5C8`.
const FLOAT_8042C5C8: usize = 0x8042_C5C8;
/// Module data at `0x8031_588C`.
const VTABLE_8031588C: u32 = 0x8031_588C;
/// Module data at `0x80B3_54B8`.
const VTABLE_80B354B8: u32 = 0x80B3_54B8;
/// Module data at `0x8032_9958`.
const VTABLE_80329958: u32 = 0x8032_9958;
/// Module data at `0x8031_57D8`.
const VTABLE_803157D8: u32 = 0x8031_57D8;
/// Module data at `0x8031_5828`.
const VTABLE_80315828: u32 = 0x8031_5828;
/// Module data at `0x80A1_01D0`.
const DATA_80A101D0: usize = 0x80A1_01D0;
/// Module data at `0x80B2_ADBC`.
const DATA_80B2ADBC: usize = 0x80B2_ADBC;
/// Module data at `0x80B2_ADC8`.
const DATA_80B2ADC8: usize = 0x80B2_ADC8;
/// Module data at `0x80B2_ADD4`.
const DATA_80B2ADD4: usize = 0x80B2_ADD4;
/// Module data at `0x80B2_ADF8`.
const DATA_80B2ADF8: usize = 0x80B2_ADF8;
/// Module data at `0x80B3_5230`.
const DATA_80B35230: usize = 0x80B3_5230;
/// Module data at `0x80B3_5234`.
const DATA_80B35234: usize = 0x80B3_5234;
/// Module data at `0x80B2_AD90`.
const DATA_80B2AD90_AD90: usize = 0x80B2_AD90;
/// Module data at `0x8042_BB0C`.
const DATA_8042BB0C: usize = 0x8042_BB0C;
/// Module data at `0x8042_BB08`.
const DATA_8042BB08: usize = 0x8042_BB08;
/// Module data at `0x80B6_EF08`.
const TABLE_80B6EF08: usize = 0x80B6_EF08;
/// Module data at `0x8031_58D8`.
const VTABLE_803158D8_58D8: u32 = 0x8031_58D8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0_30E0: u32 = 0x80B3_30E0;
/// Module data at `0x8042_C5C8`.
const PTR_8042C5C8: usize = 0x8042_C5C8;
/// Module data at `0x8031_5840`.
const VTABLE_80315840: u32 = 0x8031_5840;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
/// Module data at `0x8031_5770`.
const VTABLE_80315770: u32 = 0x8031_5770;
/// Module data at `0x8031_57C0`.
const VTABLE_803157C0: u32 = 0x8031_57C0;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DHanaBodyBase, DaEnBigHanachan, DaEnBigHanachanBody, FBase, HanaTrailRecord, WigglerBigNode, WigglerBigPage, WigglerBigTrail};

/// `dBc_c::getSakaUpDown( unsigned char )`.
const D_BC_GET_SAKA_UP_DOWN: usize = 0x8007_0820;
/// `dBc_c::checkWaterFace( float, float, unsigned char, float* )`.
const D_BC_CHECK_WATER_FACE: usize = 0x8007_5560;
/// `dBc_c::checkGround( const mVec3_c*, float*, unsigned char, unsigned char, signed char )`.
const D_BC_CHECK_GROUND: usize = 0x8007_57B0;
/// `dBg_c::setWaterInWave( float, float, unsigned char )`.
const D_BG_SET_WATER_IN_WAVE: usize = 0x8007_8410;
/// `dEffActorMng_c::createWaterSplashEff( mVec3_c&, unsigned long, signed char, mVec3_c )`.
const D_EFF_ACTOR_MNG_CREATE_WATER_SPLASH_EFF: usize = 0x8009_29F0;
/// `dHanaBodyBase_c::setPosAngle( const mVec3_c&, const mAng3_c&, float )`.
const D_HANA_BODY_BASE_SET_POS_ANGLE: usize = 0x800B_6830;
/// `m3d::fanm_c::setFrame( float )`.
const FANM_SET_FRAME: usize = 0x8016_8FE0;
/// `mHeapAllocator_c::createFrmHeapToCurrent( unsigned long, EGG::Heap*, const char*, unsigned long, mHeap::AllocOptBit_t )`.
const M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT: usize = 0x8016_A960;
/// `mHeapAllocator_c::adjustFrmHeapRestoreCurrent( void )`.
const M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT: usize = 0x8016_A9B0;
/// `PSVECMag`.
const PSVEC_MAG: usize = 0x801C_14C0;
/// `__nw( unsigned long )`.
const NW: usize = 0x802B_9210;
/// `__nwa( unsigned long )`.
const NWA: usize = 0x802B_9250;
/// `__construct_new_array`.
const CONSTRUCT_NEW_ARRAY: usize = 0x802D_C7E0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = FLOAT_80B2AD90;
const F_0_2: usize = FLOAT_80B2ADA0;
const F_0_3: usize = FLOAT_80B2ADA4;
const F_4: usize = FLOAT_80B2ADA8;
const F_8: usize = FLOAT_80B2ADAC;
const F_12: usize = WORD_80B2ADB0;
const F_1_5: usize = F32_80B35230;
const F_0_5: usize = F32_80B2AE58;
const F_20: usize = F32_80B2AE5C;
const F_6500: usize = F32_80B2AE60;
const F_1: usize = F32_80B2AE64;
const F_29: usize = F32_80B2AD9C;
const STR_WALK_NORMAL: usize = STR_80B35600;
const F_1_5_2: usize = DATA_80B2AD98;
const F_1_2: usize = DATA_80B2AD94;
const F_NEG_0_06562: usize = DATA_80B2AE1C;
const F_NEG_3_5: usize = DATA_80B2AE20;
const F_40: usize = DATA_80B2AE2C;
const F_224: usize = DATA_80B2AE30;
const STATE_DUSH: u32 = TOKEN_80B6EF18;
const F_0_4: usize = 0x80B2_AD90;
const F_1_5_3: usize = 0x80B3_5230;
const F_10: usize = F32_80B2AE34;
const F_NEG_1: usize = F32_80B2AE38;
const F_5: usize = F32_80B2ADB4;


/// Sets the actor's speed to zero, restarts the walk clip on every chain segment, and gives each
/// segment an angle from a five-entry table.
///
/// # Original
/// - Ghidra: `FUN_80a107b0` at `0x80A107B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a107b0_FUN_80a107b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, rebinds every segment's clip (through
/// [`wiggler_big_start_walk_clips_80a10730`]) and calls the per-segment angle setter `0x800B6A70`.
///
/// # Safety
/// Every `+0x238` link must be live; the segment count must not exceed the
/// five seeded angles (the export reads past its own local otherwise).
///
/// # Confidence
/// medium - the clears, the table reads and the loop are literal; the angle
/// table's per-segment meaning is inferred from its use.
pub unsafe fn da_en_big_hanachan_initialize_state_dush(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let body = DBaseActor::at(this);
    let zero = ro_u32(F_0);
    body.speed().set_x(f32::from_bits(zero));
    body.speed().set_y(f32::from_bits(zero));
    body.speed().set_z(f32::from_bits(zero));

    platform::in_frame(rel(0x80A1_0730u32), || wiggler_big_start_walk_clips_80a10730(this));

    let angles = [
        ro_f32(F_0_2),
        ro_f32(F_0_3),
        ro_f32(F_4),
        ro_f32(F_8),
        ro_f32(F_12),
    ];
    let count = ((wiggler.segment_count() as u32) as i32) + 1;
    let mut segment = this + 0x544;
    let mut index = 0i32;
    while index < count {
        // unknown: the export indexes a five-word local; a sixth segment
        // would read past it, so the model substitutes `0.0` there.
        let angle = angles.get(index as usize).copied().unwrap_or(0.0);
        call2_f64(EN85_FN_800B6A70, angle as f64, segment as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Runs one frame of the Dush state: moves the actor, flips facing at walls, copies the position
/// into head_pos, updates water_prev and water_now, plays the splash and sound when water is first
/// touched, records the head path in the trail ring, and emits one point per chain segment from
/// that ring.
///
/// # Original
/// - Ghidra: `FUN_80a10880` at `0x80A10880` (940 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10880_FUN_80a10880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail actor; `+0xAC/B0/B4` position, `+0xE8/EC` velocity pair,
///   `+0x348` facing byte, `+0x38F` ground layer, `+0x540` chain-node count,
///   `+0x544` animation/trail sub-object, `+0x77C` first chain node, `+0x928`
///   ring count, `+0x92C` ring base, `+0x934/935` previous/current ground flags.
///
/// # Side effects
/// Writes the position triple's history (`+0x5C4..+0x5CC`), both ground flags,
/// the ring through [`wiggler_big_push_trail_record_80a10410`], `+0xE8`/`+0xEC`, and up to `+0x540`
/// per-node records through each node's vtable slot `+0x2C`. Also emits one
/// motion block, one sound and one effect on a landing transition.
///
/// # Safety
/// `this` must be a live actor with the referenced sub-objects; `+0x928` must
/// bound the ring allocation and `+0x540` the `+0x238` chain.
///
/// # Confidence
/// medium - all 235 instructions decode; every offset, constant and callee is
/// literal, but the `+0x544` object and the chain-node classes behind `+0x77C`
/// are unnamed, so the two `+0x2C` vtable slots and the effect arguments are
/// described from their use only.
pub unsafe fn da_en_big_hanachan_execute_state_dush(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed: `lwz r12,0x544(r3)` / `lwz r12,0x2C(r12)` / `mtspr CTR` /
    // `bctrl` with r3 = this+0x544 and r4 = 0.
    let trail = wiggler.head() as usize;
    let trail_obj = WigglerBigTrail::at(trail as usize);
    let slot = trail_obj.unk_2c() as usize;
    let slot_result = call2(slot, (this + 0x544) as u32, 0);

    // observed: `lbz r0,0x348` / `lfsx f1,r4,r0` on 0x80B35230 / `stfs f1,0xE8`
    // then, on a zero slot result, `lfs f0,0xC8(r31)` (0.5) / `fmuls` / `stfs`.
    let side = act.facing() as usize;
    let speed = crate::game::layouts::AgTblF15::at(rel(F_1_5)).item_0_f32((side) as usize);
    body.speed().set_x(speed);
    if slot_result == 0 {
        body.speed().set_x(speed * ro_f32(F_0_5));
    }

    let _ = call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    let _ = call1(D_EN_POS_MOVE, this as u32);
    // observed: `bl 0x80072BC0` / `cmpwi r3,0` / `beq` skip.
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
        body.speed().set_y(ro_f32(F_0));
    }
    // observed: `bl 0x8006FA40` / `cmpwi r3,0` / `beq` skip; then
    // `xori r0,r0,1` / `stb`.
    if call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        let flipped = act.facing() ^ 1;
        act.set_facing(flipped);
    }

    // observed: three `lfs`/`stfs` pairs copying +0xAC/B0/B4 to +0x5C4/5C8/5CC.
    wiggler.head_pos().set_x(body.pos().x());
    wiggler.head_pos().set_y(body.pos().y());
    wiggler.head_pos().set_z(body.pos().z());
    let _ = call1(rel(W156_FN_80A10410), this as u32);

    // observed: `lwz r3,0x92C` then `lfs f3,0(r3)` / `lfs f2,0x1C(r3)` /
    // `lfs f1,4(r3)` / `lfs f0,0x20(r3)` / two `fsubs` / `bl 0x801611C0`.
    let ring = wiggler.trail_ring() as usize;
    let dy = HanaTrailRecord::at(ring).y() - HanaTrailRecord::at(ring).unk_20();
    let dx = HanaTrailRecord::at(ring).x() - HanaTrailRecord::at(ring).unk_1c();
    let mut angle = w156_call_ff(C_M_ATAN2S, dy, dx) as u16 as i16;
    // observed: `lbz r0,0x348` / `cmpli r0,1` / `bne` skip / `subfic r0,r4,-0x8000`
    // / `extsh r4,r0`.
    if act.facing() == 1 {
        angle = (angle as i32).wrapping_neg().wrapping_sub(0x8000) as i16;
    }
    let _ = call2(W156_FN_800B7510, (this + 0x544) as u32, angle as i32 as u32);

    // observed: `lbz r0,0x935` / `stb r0,0x934`; `lfs f1,0(r31)` = 0.0f stored
    // as the probe output seed.
    wiggler.set_water_prev(wiggler.water_now());
    let mut probe = GuestLocal::new(ro_f32(F_0));
    let x = body.pos().x();
    let y = body.pos().y() + ro_f32(F_20);
    let layer = act.layer() as u32;
    // observed: `bl 0x80075270` / `cmpwi r3,0` / `beq`.
    if w156_call_ffuu(D_BC_CHECK_WATER, x, y, layer, ((probe.as_mut_ptr() as *mut f32)) as u32) == 0 {
        wiggler.set_water_now(0);
        let _ = w156_call_ffuu(
            D_BC_CHECK_WATER_FACE,
            x,
            y,
            layer,
            ((probe.as_mut_ptr() as *mut f32)) as u32,
        );
    } else {
        wiggler.set_water_now(1);
    }

    // observed: `lbz r3,0x935` / `lbz r0,0x934` / `cmp` / `beq` skip, then
    // `lfs f2,8(r1)` / `fcmpo cr0,f2,f0` against 0.0f / `bge` skip.
    if wiggler.water_now() != wiggler.water_prev()
        && *probe < ro_f32(F_0)
    {
        let mut position = GuestLocal::new([0u32; 3]);
        position[0] = x.to_bits();
        position[1] = probe.to_bits();
        position[2] = ro_f32(F_6500).to_bits();
        let one = ro_f32(F_1).to_bits();
        let mut scale = GuestLocal::new([one; 3]);
        // observed: `lwz r3,-0x6118(r3=0x80430000)` / `addi r4,r1,0x3C` /
        // `rlwinm r0,r0,16,0,15` / `ori r5,r0,6` / `li r6,-1` / `addi r7,r1,0x30`.
        let scene = platform::read_u32(PTR_80429EE8);
        let packed = ((act.layer() as u32) << 16) | 6;
        let _ = call5(
            D_EFF_ACTOR_MNG_CREATE_WATER_SPLASH_EFF,
            scene,
            position.as_mut_ptr() as u32,
            packed,
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32,
        );
        // observed: `lwz r27,-0x62A0(r4=0x80430000)` / `addi r3,r1,0x10` /
        // `addi r4,r28,0xAC` / `bl 0x8006A4B0`.
        let sound = platform::read_u32(PTR_80429D60);
        let mut vector = GuestLocal::new([0u32; 3]);
        let _ = call2(D_AUDIO_CVT_SND_OBJCT_POS, vector.as_mut_ptr() as u32, body.pos().addr);
        let _ = call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            sound,
            0x283,
            vector.as_mut_ptr() as u32,
            0,
        );
        let _ = w156_call_ffuu(
            D_BG_SET_WATER_IN_WAVE,
            x,
            *probe,
            platform::read_u32(PTR_80429DD0),
            6,
        );
    }

    let _ = call1(PSVEC_MAG, body.speed().addr);

    // observed: `lwz r30,0x77C(r28)` / `li r29,0` / loop test
    // `cmp r29,*(0x540)` / `blt`.
    let per_node = ro_f32(F_29);
    let mut node = wiggler.first_node() as usize;
    let node_count = (wiggler.segment_count() as u32) as i32;
    let mut index = 0i32;
    while index < node_count {
        // observed: `lwz r3,0x928` / `addi r0,r29,1` / `xoris r0,r0,0x8000` /
        // `lfd f0,0x68` / `fsubs f0,f0,f30` / `fmuls f0,f31,f0`.
        let ring_count = wiggler.trail_count();
        let ring = wiggler.trail_ring() as usize;
        let target = per_node * ((index + 1) as f32);
        let mut accumulated = 0.0f32;
        let mut record = ring;
        let mut k = 0i32;
        while k < ring_count {
            // observed: `lfs f0,0x10(r4)` / `fadds f1,f1,f0`.
            let segment = accumulated + HanaTrailRecord::at(record).length();
            // observed: `fcmpo cr0,f0,f1` / `bge` skip.
            if target < segment {
                // observed: `addi r0,r7,-1` / `mulli r0,r0,0x1C` for `prev`.
                let previous = (record as isize - 0x1C) as usize;
                let t = (target - accumulated) / (segment - accumulated);
                let px = HanaTrailRecord::at(previous).x();
                let py = HanaTrailRecord::at(previous).y();
                let cx = HanaTrailRecord::at(record).x();
                let cy = HanaTrailRecord::at(record).y();
                let point_x = px + (cx - px) * t;
                let point_y = py + (cy - py) * t;
                let mut rec = GuestLocal::new([0u32; 8]);
                let rec_addr = rec.as_mut_ptr() as usize;
                HanaTrailRecord::at(rec_addr).set_x(point_x);
                HanaTrailRecord::at(rec_addr).set_y(point_y);
                HanaTrailRecord::at(rec_addr).set_angle_x(HanaTrailRecord::at(previous).angle_x());
                HanaTrailRecord::at(rec_addr).set_angle_y(HanaTrailRecord::at(previous).angle_y());
                HanaTrailRecord::at(rec_addr).set_angle_z(HanaTrailRecord::at(previous).angle_z());
                // observed: `lwz r0,-8(r5)` / `stw r0,0x5C(r1)` and
                // `lha r0,-4(r5)` / `sth r0,0x60(r1)`.
                HanaTrailRecord::at(rec_addr).set_unk_14(platform::read_u32(record - 8));
                HanaTrailRecord::at(rec_addr).set_unk_18(platform::read_u16(record - 4));
                // observed: `lwz r12,0(r30)` / `lwz r12,0x2C(r12)` / `bctrl`
                // with r3 = node, r4 = &rec.
                let vtable = platform::read_u32(node) as usize;
                let emit = platform::read_u32(vtable + 0x2C) as usize;
                let _ = call2(emit, node as u32, rec_addr as u32);
                break;
            }
            accumulated = segment;
            record += 0x1C;
            k += 1;
        }
        // observed: `lwz r30,0x238(r30)` / `addi r29,r29,1`.
        node = WigglerBigNode::at(node as usize).unk_238() as usize;
        index += 1;
    }
}


/// Resets a state-name object and, for a positive mode, runs its follow-up call; returns the same
/// object.
///
/// # Original
/// - Ghidra: `FUN_80a111b0` at `0x80A111B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a111b0_FUN_80a111b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn s_f_state_id_da_en_big_hanachan_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Duplicate of s_f_state_id_da_en_big_hanachan_destruct with the same behaviour.
///
/// # Original
/// - Ghidra: `FUN_80a11210` at `0x80A11210` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11210_FUN_80a11210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`s_f_state_id_da_en_big_hanachan_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_big_hanachan_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns a fixed descriptor pointer in the main data section.
///
/// # Original
/// - Ghidra: `FUN_80a11270` at `0x80A11270` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11270_FUN_80a11270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bf4_80a11270() -> u32 {
    0x8035_7BF4
}

/// Walks a chain of child objects from a node and returns the last node whose child reports ready.
///
/// # Original
/// - Ghidra: `FUN_80a11360` at `0x80A11360` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11360_FUN_80a11360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the two dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_big_hanachan_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Returns true when the object's type name equals the given name, comparing only the text after
/// the last colon.
///
/// # Original
/// - Ghidra: `FUN_80a11440` at `0x80A11440` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11440_FUN_80a11440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_big_hanachan_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// Forwards a deleting-destructor call through one interface slot of the object.
///
/// # Original
/// - Ghidra: `FUN_80a11500` at `0x80A11500` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11500_FUN_80a11500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_big_hanachan_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a deleting-destructor call through a second interface slot of the object.
///
/// # Original
/// - Ghidra: `FUN_80a11530` at `0x80A11530` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11530_FUN_80a11530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_big_hanachan_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and builds the big Wiggler actor: base actor, heap, head segment, model and animation
/// holders, the two collision objects and the effect; copies the spawn position into head_pos and
/// returns the actor, or zero if allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a0f220` at `0x80A0F220` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f220_FUN_80a0f220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair and neither reads a
///   parameter.
///
/// # Returns
/// The new actor, or `0` when the allocation failed. `mr r3,r29` before
/// `_restgpr_27` publishes the allocation; the export prints that value as the
/// exit call's argument.
///
/// # Side effects
/// Allocates `0x938` bytes, initialises three holder sub-objects, copies the
/// spawn position, and performs the rig attachment call.
///
/// # Safety
/// The allocator, the base constructor, all holder initialisers and the rig
/// call must be callable, and the data words at `0x80B2AD90` and `0x8042C5C8`
/// must be readable.
///
/// # Confidence
/// medium - every store and call is literal, but the float argument is
/// reconstructed from its promoted form.
pub unsafe fn da_en_big_hanachan_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x938) as usize;
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(VTABLE_80B35238));
        call1(D_HEAP_ALLOCATOR_CT, DaEnBigHanachan::at(object).heap_addr());

        // observed: the spawn position is read before the holder overwrites it.
        let x = DBaseActor::at(object).pos().x().to_bits();
        let y = DBaseActor::at(object).pos().y().to_bits();
        let z = DBaseActor::at(object).pos().z().to_bits();
        let holder = object + 0x544;

        platform::write_u32(holder, VTABLE_803158D8);
        DaEnBigHanachan::at(object).set_unk_548(0);
        call1(MDL_CT, DaEnBigHanachan::at(object).model_addr());
        call1(FANM_CT, DaEnBigHanachan::at(object).anim_addr());
        platform::write_u32(DaEnBigHanachan::at(object).anim_addr() as usize, rel(VTABLE_80B330E0));
        DaEnBigHanachan::at(object).head_pos().set_x(f32::from_bits(x));
        DaEnBigHanachan::at(object).head_pos().set_y(f32::from_bits(y));
        DaEnBigHanachan::at(object).head_pos().set_z(f32::from_bits(z));
        DaEnBigHanachan::at(object).head_ang().set_x(0);
        DaEnBigHanachan::at(object).head_ang().set_y(0);
        DaEnBigHanachan::at(object).head_ang().set_z(0);

        call1(D_CC_CT, DaEnBigHanachan::at(object).cc_a_addr());
        call1(D_CC_CT, DaEnBigHanachan::at(object).cc_b_addr());
        DaEnBigHanachan::at(object).set_head_parent(object as u32);
        DaEnBigHanachan::at(object).set_unk_76c(1);

        DaEnBigHanachan::at(object).set_unk_774(0);
        let word = platform::read_u32(rel(DATA_80B2AD90));
        DaEnBigHanachan::at(object).set_unk_778(word);
        DaEnBigHanachan::at(object).set_first_node(0);
        // observed: Ghidra prints the first argument as a double because the
        // callee takes a promoted float; the value itself is a 32-bit float.
        let scale = platform::read_f32(FLOAT_8042C5C8) as f64;
        call4_f64(
            D_HANA_BODY_BASE_SET_POS_ANGLE,
            scale,
            holder as u32,
            DaEnBigHanachan::at(object).head_pos().addr,
            DaEnBigHanachan::at(object).head_ang().addr,
        );

        platform::write_u32(holder, VTABLE_8031588C);
        call1(FANM_CT, DaEnBigHanachan::at(object).anim_b_addr());
        platform::write_u32(DaEnBigHanachan::at(object).anim_b_addr() as usize, rel(VTABLE_80B354B8));
        call1(EFFECT_CT, DaEnBigHanachan::at(object).effect_addr());
        platform::write_u32(DaEnBigHanachan::at(object).effect_addr() as usize, VTABLE_80329958);

        DaEnBigHanachan::at(object).set_unk_908(0);
        DaEnBigHanachan::at(object).set_unk_90c(0);
        DaEnBigHanachan::at(object).set_unk_910(0);
        DaEnBigHanachan::at(object).set_unk_911(0);
        DaEnBigHanachan::at(object).set_unk_914(0);
        DaEnBigHanachan::at(object).set_unk_918(0);

        platform::write_u32(holder, VTABLE_803157D8);
        DaEnBigHanachan::at(object).set_unk_91c(VTABLE_80315828);
        DaEnBigHanachan::at(object).set_head_ref(holder as u32);
        DaEnBigHanachan::at(object).set_unk_924(0);
        DaEnBigHanachan::at(object).set_trail_ring(0);
        DaEnBigHanachan::at(object).set_unk_930(0);
        DaEnBigHanachan::at(object).set_water_prev(0);
        DaEnBigHanachan::at(object).set_water_now(0);
    }
    object
}

/// Allocates the 400-record trail ring, registers it as a record array, and stores the ring and
/// trail_count on the actor.
///
/// # Original
/// - Ghidra: `FUN_80a10170` at `0x80A10170` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10170_FUN_80a10170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes `+0x928` and `+0x92C`, allocates `0x2BD0` bytes and registers the
/// record array. Leaks the block when `0x802DC7E0` fails.
///
/// # Safety
/// `this` must be a live actor and the allocator pair must be usable.
///
/// # Confidence
/// medium - the count, element size, allocator pair and both stores are
/// literal; the record layout itself is only known from its consumers
/// (`wiggler_big_push_trail_record_80a10410`, `wiggler_big_sample_trail_ring_80a10220`).
pub unsafe fn wiggler_big_create_trail_ring_80a10170(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    wiggler.set_trail_count(400 as i32);
    let block = call1(NWA, 0x2BD0);
    let registered = call5(
        CONSTRUCT_NEW_ARRAY,
        block,
        rel(DATA_80A101D0) as u32,
        rel(EN85_FN_80A101E0) as u32,
        0x1C,
        400,
    );
    wiggler.set_trail_ring(registered);
}

/// Frees a trail ring block when it is non-null and the count is positive; returns the block.
///
/// # Original
/// - Ghidra: `FUN_80a101e0` at `0x80A101E0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a101e0_FUN_80a101e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `block`: the trail block; zero is accepted.
/// - `count`: only a positive count releases the block.
///
/// # Returns
/// The same `block` pointer, so the caller can chain the release.
///
/// # Side effects
/// Calls the heap release `0x802B9280` when both guards pass.
///
/// # Safety
/// `block` must be a live allocation of the module's heap.
///
/// # Confidence
/// high - the two guards, the release call and the returned argument are
/// literal in the export.
pub unsafe fn wiggler_big_delete_trail_record_if_positive_mode_80a101e0(block: usize, count: i32) -> u32 {
    if block != 0 && count > 0 {
        // observed: the export drops the argument; `r3` still holds `block`.
        call1(DL, block as u32);
    }
    block as u32
}

/// Shifts the trail ring one record toward the tail, then writes the head's position, its three
/// angles, the segment length and two angle values into the new head record, negating the stored
/// angle when facing is zero.
///
/// # Original
/// - Ghidra: `FUN_80a10410` at `0x80A10410` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10410_FUN_80a10410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor (`+0x928` count, `+0x92C` block).
///
/// # Side effects
/// Writes the whole record ring and refreshes the head record's angle fields.
///
/// # Safety
/// `+0x92C` must point at a block of at least `count * 0x1C` bytes and the
/// animation holder at `+0x1EC` must be live.
///
/// # Confidence
/// medium - every field copy, the `sqrt`, the two angle queries and the
/// negation are literal; the record field roles are inferred from the two
/// functions that consume them (`wiggler_big_sample_trail_ring_80a10220`, `da_en_big_hanachan_execute_state_dush`).
pub unsafe fn wiggler_big_push_trail_record_80a10410(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    let count = wiggler.trail_count();
    let ring = wiggler.trail_ring() as usize;
    let stride = 0x1Cisize;

    // observed: the two pointers are seeded from `count - 1` and `count - 2`
    // even when the loop body never runs, so the signed arithmetic is kept.
    let mut dst = (ring as isize + (count as isize - 1) * stride) as usize;
    let mut src = (ring as isize + (count as isize - 2) * stride) as usize;
    let mut index = 0i32;
    while index < count - 1 {
        HanaTrailRecord::at(dst).set_x(HanaTrailRecord::at(src).x());
        HanaTrailRecord::at(dst).set_y(HanaTrailRecord::at(src).y());
        HanaTrailRecord::at(dst).set_angle_x(HanaTrailRecord::at(src).angle_x());
        HanaTrailRecord::at(dst).set_angle_y(HanaTrailRecord::at(src).angle_y());
        HanaTrailRecord::at(dst).set_angle_z(HanaTrailRecord::at(src).angle_z());
        HanaTrailRecord::at(dst).set_length(HanaTrailRecord::at(src).length());
        HanaTrailRecord::at(dst).set_unk_14(HanaTrailRecord::at(src).unk_14());
        HanaTrailRecord::at(dst).set_unk_18(HanaTrailRecord::at(src).unk_18());
        dst = (dst as isize - stride) as usize;
        src = (src as isize - stride) as usize;
        index += 1;
    }

    let record = ring;
    let y = wiggler.head_pos().y();
    // observed: the export subtracts `+0x5CC` from itself, so this term is
    // always zero and is kept only to mirror the distance expression.
    let cancelled = wiggler.head_pos().z() - wiggler.head_pos().z();
    let previous_x = HanaTrailRecord::at(record).unk_1c();
    let previous_y = HanaTrailRecord::at(record).unk_20();
    let dx = wiggler.head_pos().x() - previous_x;
    let dy = y - previous_y;

    HanaTrailRecord::at(record).set_x(wiggler.head_pos().x());
    HanaTrailRecord::at(record).set_y(y);
    HanaTrailRecord::at(record).set_angle_x((wiggler.head_ang().x() as u16));
    HanaTrailRecord::at(record).set_angle_y((wiggler.head_ang().y() as u16));
    HanaTrailRecord::at(record).set_angle_z((wiggler.head_ang().z() as u16));

    let length = call1_f64_ret_f32(
        MATH_SQRT,
        (cancelled * cancelled + dx * dx + dy * dy) as f64,
    );
    HanaTrailRecord::at(record).set_length(length);

    let angle = call2(
        D_BC_GET_SAKA_ANGLE,
        act.bc().addr,
        0,
    ) as u16;
    HanaTrailRecord::at(record).set_unk_18(angle);
    // observed 0x80A10550: `getSakaUpDown` returns in r3, stored with `stw`.
    let rate = call2(
        D_BC_GET_SAKA_UP_DOWN,
        act.bc().addr,
        act.facing() as u32,
    );
    HanaTrailRecord::at(record).set_unk_14(rate);

    // observed: the head record's halfword angle is stored negated on side 0.
    if act.facing() == 0 {
        let stored = HanaTrailRecord::at(record).unk_18();
        HanaTrailRecord::at(record).set_unk_18(0u16.wrapping_sub(stored));
    }
}

/// Binds the actor's body collision descriptors, then binds the two collision callbacks on every
/// chain segment.
///
/// # Original
/// - Ghidra: `FUN_80a10590` at `0x80A10590` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10590_FUN_80a10590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Calls the descriptor binder `0x8006D090` once on `+0x1EC`, then
/// `0x800B66F0`/`0x800B6790` on every segment.
///
/// # Safety
/// Every `+0x238` link must point at a live segment.
///
/// # Confidence
/// medium - the loop, the two descriptors and both binder calls are literal;
/// what the two descriptors select is not printed in the export.
pub unsafe fn wiggler_big_bind_collision_80a10590(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        rel(DATA_80B2ADBC) as u32,
        0,
        rel(DATA_80B2ADC8) as u32,
    );

    let count = ((wiggler.segment_count() as u32) as i32) + 1;
    let mut segment = this + DaEnBigHanachan::OFFSET_HEAD;
    let mut index = 0i32;
    while index < count {
        call2(FN_800B66F0, segment as u32, rel(DATA_80B2ADD4) as u32);
        call2(FN_800B6790, segment as u32, rel(DATA_80B2ADF8) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// For each chain segment, recomputes two pairs of offsets from the segment's base position and its
/// target's position.
///
/// # Original
/// - Ghidra: `FUN_80a10630` at `0x80A10630` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10630_FUN_80a10630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes four `f32` pairs across the segment chain.
///
/// # Safety
/// Every `+0x238` link and every `+0x224` target must be live.
///
/// # Confidence
/// medium - both pairs and all eight offsets are literal; the pair roles
/// (segment-local versus world offsets) are inferred from the two consumers.
pub unsafe fn wiggler_big_recompute_segment_offsets_80a10630(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let count = ((wiggler.segment_count() as u32) as i32) + 1;
    let mut segment = this + DaEnBigHanachan::OFFSET_HEAD;
    let mut index = 0i32;
    while index < count {
        let target = DHanaBodyBase::at(segment).owner() as usize;
        DHanaBodyBase::at(segment).set_unk_e0((DHanaBodyBase::at(segment).pos().x() + DHanaBodyBase::at(segment).unk_214()) - DBaseActor::at(target).pos().x());
        DHanaBodyBase::at(segment).set_unk_e4((DHanaBodyBase::at(segment).pos().y() + DHanaBodyBase::at(segment).unk_218()) - DBaseActor::at(target).pos().y());
        // observed: the export reloads the target height here; it cannot
        // change between the two pairs because nothing in between writes it.
        DHanaBodyBase::at(segment).set_unk_184((DHanaBodyBase::at(segment).pos().x() + DHanaBodyBase::at(segment).unk_21c()) - DBaseActor::at(target).pos().x());
        DHanaBodyBase::at(segment).set_unk_188((DHanaBodyBase::at(segment).pos().y() + DHanaBodyBase::at(segment).unk_220()) - DBaseActor::at(target).pos().y());
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Releases the two collision objects of every chain segment.
///
/// # Original
/// - Ghidra: `FUN_80a106c0` at `0x80A106C0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a106c0_FUN_80a106c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Calls `0x8008C380` twice per segment (`+0xC4` and `+0x168`).
///
/// # Safety
/// Every `+0x238` link must point at a live segment.
///
/// # Confidence
/// high - the loop bound, both offsets and the callee are literal.
pub unsafe fn wiggler_big_release_collision_80a106c0(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let count = ((wiggler.segment_count() as u32) as i32) + 1;
    let mut segment = this + DaEnBigHanachan::OFFSET_HEAD;
    let mut index = 0i32;
    while index < count {
        call1(D_CC_RELEASE, (segment + 0xC4) as u32);
        call1(D_CC_RELEASE, (segment + 0x168) as u32);
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Starts the walk clip and a zero-frame animation on every chain segment.
///
/// # Original
/// - Ghidra: `FUN_80a10730` at `0x80A10730` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10730_FUN_80a10730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls; they are the
///   `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `this` - the live trail actor.
///
/// # Side effects
/// Binds one clip per segment through `0x800B69F0` and one animation through
/// `0x80168FE0`, then closes the frame.
///
/// # Safety
/// `this` must be the live trail actor.
///
/// # Confidence
/// medium - the frame pair, the loop and both callees are literal; the
/// `walk_normal` string is named by the export.
pub unsafe fn wiggler_big_start_walk_clips_80a10730(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let count = ((wiggler.segment_count() as u32) as i32) + 1;
    let mut segment = this as usize + DaEnBigHanachan::OFFSET_HEAD;
    let mut index = 0i32;
    while index < count {
        call3_f64(
            EN85_FN_800B69F0,
            ro_f32(F_0) as f64,
            segment as u32,
            rel(STR_WALK_NORMAL) as u32,
        );
        call2_f64(
            FANM_SET_FRAME,
            ro_f32(F_0) as f64,
            (segment + 0x48) as u32,
        );
        segment = DHanaBodyBase::at(segment).next() as usize;
        index += 1;
    }
}

/// Calls the per-segment update on every chain segment, in chain order.
///
/// # Original
/// - Ghidra: `FUN_80a0ffd0` at `0x80A0FFD0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ffd0_FUN_80a0ffd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x540` is the last holder index and `+0x544`
///   the first holder. Each holder links the next at `+0x238`.
///
/// # Side effects
/// Calls slot `+0x24` once per holder; nothing local is written.
///
/// # Safety
/// Every linked holder and its vtable must be live.
///
/// # Confidence
/// medium - the loop bound `+0x540 + 1`, the link word and the slot are
/// literal; the slot's role is inferred.
pub unsafe fn wiggler_big_update_segments_80a0ffd0(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let count = (wiggler.segment_count() as u32) as i32 + 1;
    let mut holder = this + DaEnBigHanachan::OFFSET_HEAD;
    for _ in 0..count {
        call1(vmethod(holder, 0, 0x24), holder as u32);
        holder = DHanaBodyBase::at(holder).next() as usize;
    }
}

/// Sets each chain segment's scale from a five-entry table and then runs its per-segment update.
///
/// # Original
/// - Ghidra: `FUN_80a0f8b0` at `0x80A0F8B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f8b0_FUN_80a0f8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x540` is the last holder index, `+0x544` the
///   first holder and `+0x524` the shared model owner.
///
/// # Side effects
/// Calls slot `+0x0C` and the scale setter `0x800B6A70` once per holder.
///
/// # Safety
/// Every linked holder and its vtable must be live.
///
/// # Confidence
/// medium - the five constant scales, the slot call, the `f1` scale store and
/// the `+0x238` link are literal; the chain slot roles are inferred.
pub unsafe fn wiggler_big_call_segment_vslot0c_and_800b6a70_80a0f8b0(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    // observed: five stack floats; the loop indexes past them when the chain is
    // longer, exactly as the original does.
    let scales = [
        ro_f32(F_0_2),
        ro_f32(F_0_3),
        ro_f32(F_4),
        ro_f32(F_8),
        ro_f32(F_12),
    ];
    // observed 0x80A0F8F0..0x80A0F938: the five seeds live at `r1+8` and `r31`
    // walks that slot by four bytes per holder, so a longer chain reads the
    // guest stack. Model the slot with `at_frame` and index guest memory rather
    // than a Rust slice, which would panic past five.
    let mut scales = crate::platform::GuestLocal::at_frame(8, scales);
    let scales_base = scales.as_mut_ptr() as usize;
    let count = (wiggler.segment_count() as u32) as i32 + 1;
    let mut holder = this + DaEnBigHanachan::OFFSET_HEAD;
    for index in 0..count {
        call2(
            vmethod(holder, 0, 0x0C),
            holder as u32,
            wiggler.heap_addr(),
        );
        let scale = read_f32(scales_base + index as usize * 4);
        w132_call_fu(W132_FN_800B6A70, scale, holder as u32);
        holder = DHanaBodyBase::at(holder).next() as usize;
    }
}

/// Selects a speed of plus or minus 1.5 from the low bit of its parameter word, notifies the
/// attached object, rebuilds the segment offsets and runs the scroll-out check; returns 1.
///
/// # Original
/// - Ghidra: `FUN_80a0f970` at `0x80A0F970` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f970_FUN_80a0f970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; bit 0 of the word at `+4` selects `1.5` over `1.0`, and
///   `+0x394` is the owner object dispatched through slot `+0x10`.
///
/// # Side effects
/// Writes `0x80B35230` and its negation to `0x80B35234`, dispatches the owner's
/// slot `+0x10`, calls `0x80A10630` and `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x394` object and its vtable must be live.
///
/// # Confidence
/// medium - the selector, both constants, both global stores and all three
/// calls are literal; the globals' consumers are outside this body.
pub unsafe fn da_en_big_hanachan_execute(this: usize) -> u32 {
    let multi = DActorMultiState::at(this);
    let fbase = FBase::at(this);
    let selected = if fbase.params() & 1 != 0 {
        ro_f32(F_1_5_2)
    } else {
        ro_f32(F_1_2)
    };
    write_f32(rel(DATA_80B35230), selected);
    write_f32(rel(DATA_80B35234), -selected);

    w131_vt(multi.state_mgr_addr() as usize, 0x10);
    call1(rel(W132_FN_80A10630), this as u32);
    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0);
    1
}

/// Resets the heap, builds the chain segments, sets their scales, creates the trail ring, and
/// finishes the heap.
///
/// # Original
/// - Ghidra: `FUN_80a0f5a0` at `0x80A0F5A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f5a0_FUN_80a0f5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` is the holder reset and finished here.
///
/// # Side effects
/// Calls `0x8016A960(this+0x524, -1, *(0x80377C48), 0, 0x20, 0)`, then
/// `0x80A0F610`, `0x80A0F8B0`, `0x80A10170` and `0x8016A9B0`.
///
/// # Safety
/// The holder and all four callees must be live.
///
/// # Confidence
/// high - the six push registers, the three binder calls and the holder finish
/// are literal.
pub unsafe fn wiggler_big_init_heap_and_segments_80a0f5a0(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    call6(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        wiggler.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
        0,
    );
    call1(rel(W132_FN_80A0F610), this as u32);
    call1(rel(W132_FN_80A0F8B0), this as u32);
    call1(rel(W132_FN_80A10170), this as u32);
    call1(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT, wiggler.heap_addr());
}

/// Spawn-time setup: sets facing, segment_count, gravity, speed target, visible and collision
/// extents, and the head's offsets, then runs the three setup calls and sets the Dush state.
///
/// # Original
/// - Ghidra: `FUN_80a0f490` at `0x80A0F490` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f490_FUN_80a0f490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x4FC` the flag word, `+0x114`/`+0xF8` the two scalar
///   fields, `+0x318..+0x324` and `+0x338..+0x344` the two four-float blocks,
///   `+0xD0..+0xD8` the extent triple and `+0x348`/`+0x540` the two state words.
///
/// # Side effects
/// Writes the whole block, ORs `0x01000000` into `+0x4FC`, runs `0x80A0F5A0`,
/// `0x80A10590` and `0x80A10220`, and dispatches the `+0xD4` class slot with
/// `0x80B6EF18`.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - every constant, addend and store order is literal; the two `main.dol`
/// float addends are read at run time.
pub unsafe fn da_en_big_hanachan_create_80a0f490(this: usize) -> u32 {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let page = rel(DATA_80B2AD90_AD90);
    let page_obj = WigglerBigPage::at(page as usize);
    let first_z = page_obj.unk_94() + read_f32(DATA_8042BB0C);
    let second_z = page_obj.unk_98() + read_f32(DATA_8042BB08);

    act.set_facing(1);
    wiggler.set_segment_count(4 as i32);
    body.set_gravity(ro_f32(F_NEG_0_06562));
    body.speed_target().set_y(ro_f32(F_NEG_3_5));
    // 0x80A0F4EC `oris r0,r0,0x100` -> bit 24.
    wiggler.set_unk_4fc(wiggler.unk_4fc() | 0x0100_0000);
    act.visible_offset().set_x(read_f32(page));
    act.visible_offset().set_y(ro_f32(F_40));
    act.visible_size().set_x(ro_f32(F_224));
    act.visible_size().set_y(ro_f32(F_224));
    act.set_unk_338(first_z);
    act.set_unk_33c(first_z);
    act.set_unk_340(second_z);
    act.set_unk_344(second_z);

    call1(rel(W132_FN_80A0F5A0), this as u32);
    call1(rel(W132_FN_80A10590), this as u32);
    call1(rel(W132_FN_80A10220), this as u32);

    body.center_offset().set_x(read_f32(page));
    body.center_offset().set_y(ro_f32(F_40));
    body.center_offset().set_z(read_f32(page));
    w130_state_call(this, rel(STATE_DUSH));
    1
}

// --- 133b.3 `0x80A10220` trail-record step -----------------------------------

/// Samples the head into the trail ring: sets the side speed, probes the ground under the head,
/// then fills every ring record with the current position, angles and distance, advancing the
/// animation at each sample, and restores the position at the end.
///
/// # Original
/// - Ghidra: `FUN_80a10220` at `0x80A10220` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10220_FUN_80a10220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0x92C` the record base, `+0x928` the record
///   count, `+0x1EC` the animation interface, `+0x348` the side byte and
///   `+0x38F` the ground kind byte.
///
/// # Side effects
/// Overwrites up to `+0x928` records of `0x1C` bytes, writes `+0xE8`/`+0xEC`,
/// and temporarily writes `+0xB0`; the three position words are restored before
/// the return.
///
/// # Safety
/// `+0x92C` must point at `+0x928` writable `0x1C`-byte records and the caller
/// must provide the 8-byte stack scratch for the ground probe.
///
/// # Confidence
/// medium - the loop, the `xori 1` lane select, the field offsets and both
/// animation calls are literal in the export; the record layout is `//
/// inferred:` from the stride and the three writes.
pub unsafe fn wiggler_big_sample_trail_ring_80a10220(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let zero = ro_f32(F_0_4);
    body.speed().set_x(zero);
    body.speed().set_y(zero);

    // observed: `lha` of `+0x5D0/+0x5D2/+0x5D4` into `sp+0x20..0x24` before
    // `0x800757B0`; the loop stores those copies (`lha r29..r31,0x20(r1)`).
    let angles = [
        (wiggler.head_ang().x() as u16),
        (wiggler.head_ang().y() as u16),
        (wiggler.head_ang().z() as u16),
    ];

    let mut ground = GuestLocal::at_frame_unwritten(8, [zero.to_bits(), 0u32]);
    let hit = call5(
        D_BC_CHECK_GROUND,
        body.pos().addr,
        ground.as_mut_ptr() as u32,
        act.layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit != 0 {
        body.pos().set_y(f32::from_bits(ground[0]));
    }

    // observed: the snapshot restores the position after the loop.
    let saved_x = body.pos().x();
    let saved_y = body.pos().y();
    let saved_z = body.pos().z();

    let side = act.facing();
    // observed: `xori 1` selects the opposite lane of the 1.5 / -1.5 pair.
    body.speed().set_x(read_f32(rel(F_1_5_3) + ((side ^ 1) as usize) * 4));
    body.speed().set_y(zero);

    let mut record = wiggler.trail_ring() as usize;
    let mut previous_x = saved_x;
    let mut previous_y = saved_y;
    let mut index = 0i32;
    while index < wiggler.trail_count() as i32 {
        let x = body.pos().x();
        let y = body.pos().y();
        HanaTrailRecord::at(record).set_x(x);
        HanaTrailRecord::at(record).set_y(y);
        HanaTrailRecord::at(record).set_angle_x(angles[0]);
        HanaTrailRecord::at(record).set_angle_y(angles[1]);
        HanaTrailRecord::at(record).set_angle_z(angles[2]);

        let dx = previous_x - x;
        let dy = previous_y - y;
        HanaTrailRecord::at(record).set_length(w141_sqrtf(dx * dx + dy * dy));
        previous_x = HanaTrailRecord::at(record).x();
        previous_y = HanaTrailRecord::at(record).y();

        call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
        call1(D_EN_POS_MOVE, this as u32);
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            body.speed().set_y(zero);
        }
        HanaTrailRecord::at(record).set_unk_18(call2(D_BC_GET_SAKA_ANGLE, act.bc().addr, side as u32) as u16);
        // observed 0x80A103B0: `getSakaUpDown` returns in r3, stored with `stw`.
        HanaTrailRecord::at(record).set_unk_14(call2(D_BC_GET_SAKA_UP_DOWN, act.bc().addr, side as u32));

        record += 0x1C;
        index += 1;
    }

    body.pos().set_x(saved_x);
    body.pos().set_y(saved_y);
    body.pos().set_z(saved_z);
}

// --- 137h.1 `0x80A0F610` `0x288`-byte chain-segment builder -------------------

/// Builds the chain: allocates one segment per segment_count step, links them, places each one
/// lower than the last with its own angle, and gives each its collision objects.
///
/// # Original
/// - Ghidra: `FUN_80a0f610` at `0x80A0F610` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f610_FUN_80a0f610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x348` side byte, `+0x540` slot count,
///   `+0x544` first link slot and `+0x5C4..+0x5CC` the segment cursor.
///
/// # Side effects
/// Allocates up to `+0x540` segment objects, writes the actor's `+0x5D0..+0x5D4`
/// triple and rewrites each link's `+0x238`.
///
/// # Safety
/// `+0x540` must bound the allocation; `this + 0x544` must be a live link slot.
///
/// # Confidence
/// medium - every instruction is decoded; the `0x80B6EF08` side table is BSS
/// state filled elsewhere, the `0x8042C5C8` angle is a runtime word, and the
/// `0x8008C200`/`0x8016A5E0` sub-object layouts are only shaped by this stream.
pub unsafe fn wiggler_big_build_segments_80a0f610(this: usize) {
    let wiggler = DaEnBigHanachan::at(this);
    let act = DActor::at(this);
    // observed: `lbz r0,0x348(r3)` / `rlwinm r0,r0,1,0,30` /
    // `lhax r5,r4,r0` with r4 = 0x80B6EF08.
    let side = act.facing() as usize;
    let angle = crate::game::layouts::AgTblTable80b6ef08::at(rel(TABLE_80B6EF08)).item_0_u16((side) as usize) as i16;
    // observed: `rlwinm r0,r5,1,0,30` and `sth r5,0x5D2(r3)`.
    let doubled = angle.wrapping_mul(2);
    wiggler.head_ang().set_x(0);
    wiggler.head_ang().set_y((angle as u16) as i16);
    wiggler.head_ang().set_z(0);

    let x = wiggler.head_pos().x();
    let y = wiggler.head_pos().y();
    let mut z = wiggler.head_pos().z();
    let step = ro_f32(F_10);
    let count = (wiggler.segment_count() as u32) as i32;
    let mut link = this + DaEnBigHanachan::OFFSET_HEAD;

    for index in 0..count {
        // observed: `lfs f0,84(r1)` / `fsubs f0,f0,f29` / `stfs f0,84(r1)`.
        z -= step;
        let object = call1(NW, 0x288) as usize;
        if object != 0 {
            DHanaBodyBase::at(object).set_vtable(VTABLE_803158D8_58D8);
            DHanaBodyBase::at(object).set_unk_4(0);
            call1(MDL_CT, (object + 8) as u32);
            call1(FANM_CT, (object + 0x48) as u32);
            DHanaBodyBase::at(object).set_anim_vtable(rel(VTABLE_80B330E0_30E0));
            DHanaBodyBase::at(object).pos().set_x(x);
            DHanaBodyBase::at(object).pos().set_y(y);
            DHanaBodyBase::at(object).pos().set_z(z);
            // observed: `sth r0,0x8C` (zero), `sth r5,0x8E` (doubled) and
            // `sth r0,0x90` (zero) from the three staged halfwords.
            DHanaBodyBase::at(object).angle().set_x(0);
            DHanaBodyBase::at(object).angle().set_y(doubled as i16);
            DHanaBodyBase::at(object).angle().set_z(0);
            call1(D_CC_CT, (object + 0xC4) as u32);
            call1(D_CC_CT, (object + 0x168) as u32);
            DHanaBodyBase::at(object).set_owner(this as u32);
            DHanaBodyBase::at(object).set_unk_228(1);
            DHanaBodyBase::at(object).set_unk_230(0);
            DHanaBodyBase::at(object).set_unk_234(ro_f32(F_0));
            DHanaBodyBase::at(object).set_next(0);
            // observed: `lfs f1,-14904(r19)` is a **single**; the sibling
            // wiggler_build_extra_segments_80a707e0 loads a double at the same call.
            let _ = w155_call_fuuu(
                D_HANA_BODY_BASE_SET_POS_ANGLE,
                read_f32(PTR_8042C5C8),
                object as u32,
                DHanaBodyBase::at(object).pos().addr,
                DHanaBodyBase::at(object).angle().addr,
            );
            DHanaBodyBase::at(object).set_vtable(VTABLE_80315840);
            DHanaBodyBase::at(object).set_unk_23c(0);
            DHanaBodyBase::at(object).set_unk_240(VTABLE_803295D8);
            DHanaBodyBase::at(object).set_unk_244(0);
            DHanaBodyBase::at(object).set_unk_248(0);
            call1(M_ALLOCATOR_CT, (object + 0x24C) as u32);
            DHanaBodyBase::at(object).set_unk_240(VTABLE_80329548);
            DHanaBodyBase::at(object).set_unk_268(0);
            DHanaBodyBase::at(object).set_unk_26c(ro_f32(F_NEG_1));
            DHanaBodyBase::at(object).set_unk_270(index as u32);
            DHanaBodyBase::at(object).set_unk_274(0);
            DHanaBodyBase::at(object).set_unk_275(0);
            DHanaBodyBase::at(object).set_unk_276(0);
            DHanaBodyBase::at(object).set_vtable(VTABLE_80315770);
            DaEnBigHanachanBody::at(object).set_unk_278(VTABLE_803157C0);
            DaEnBigHanachanBody::at(object).set_unk_27c(object as u32);
            DaEnBigHanachanBody::at(object).set_unk_280(0);
            DaEnBigHanachanBody::at(object).set_unk_284(0);
        }
        // observed: `stfs f28,0x234(r28)` sits *outside* the null guard, so the
        // shipped code writes address 0x234 when the allocator fails. Preserved.
        DHanaBodyBase::at(object).set_unk_234(ro_f32(F_5));
        DHanaBodyBase::at(link).set_next(object as u32);
        link = object;
    }
}
