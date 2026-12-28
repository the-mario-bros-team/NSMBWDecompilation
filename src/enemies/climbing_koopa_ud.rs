//! `daEnNetNokoUD_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DaEnNetNoko, DaEnNetNokoUD};

/// Module data at `0x80B7_62F0`.
const STATE_80B762F0: usize = 0x80B7_62F0;
/// Module data at `0x80B3_0784`.
const DATA_80B30784: usize = 0x80B3_0784;
/// Module data at `0x80B7_6250`.
const BSS_80B76250: u32 = 0x80B7_6250;
/// Module data at `0x80B7_62B0`.
const TOKEN_80B762B0: u32 = 0x80B7_62B0;
/// Module data at `0x80B7_6258`.
const BSS_80B76258: u32 = 0x80B7_6258;
/// Module data at `0x80B3_0780`.
const DATA_80B30780: usize = 0x80B3_0780;
/// Module data at `0x8035_418C`.
const TOKEN_8035418C: u32 = 0x8035_418C;
/// Module data at `0x80B7_632C`.
const TOKEN_80B7632C: u32 = 0x80B7_632C;
/// Module data at `0x80B7_6270`.
const TOKEN_80B76270: u32 = 0x80B7_6270;
/// Module data at `0x80B3_07A8`.
const DATA_80B307A8: usize = 0x80B3_07A8;
/// Module data at `0x80B5_ABA8`.
const STR_NET_TURN_ST: u32 = 0x80B5_ABA8;
/// Module data at `0x8042_BB18`.
const TABLE_8042BB18: usize = 0x8042_BB18;
/// Module data at `0x80B5_ABB4`.
const STR_NET_TURN_ED: u32 = 0x80B5_ABB4;
/// Module data at `0x80B3_0790`.
const DATA_80B30790: usize = 0x80B3_0790;
/// Module data at `0x80B6_AB9C`.
const PTR_80B5AB9C: u32 = 0x80B5_AB9C;
/// Module data at `0x8042_B538`.
const TABLE_8042B538: usize = 0x8042_B538;
/// Module data at `0x8042_B530`.
const TABLE_8042B530: usize = 0x8042_B530;
/// Module data at `0x8042_BB20`.
const TABLE_8042BB20: usize = 0x8042_BB20;
/// Module data at `0x8042_C1A8`.
const TABLE_8042C1A8: usize = 0x8042_C1A8;
/// Module data at `0x8042_C1A0`.
const TABLE_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x8042_B540`.
const TABLE_8042B540: usize = 0x8042_B540;
/// Module data at `0x80B3_078C`.
const F32_80B3078C: usize = 0x80B3_078C;
/// Module data at `0x80B3_0788`.
const F32_80B30788: usize = 0x80B3_0788;
/// Module data at `0x8035_41CC`.
const WORD_803541CC: u32 = 0x8035_41CC;
/// Module data at `0x80B3_078C`.
const F32_80B3078C_078C: usize = 0x80B3_078C;
/// Module data at `0x80B3_0788`.
const F32_80B30788_0788: usize = 0x80B3_0788;


/// Advances the `+0x548` holder and switches to the `0x80B762F0` state once the
/// animation at `+0x588` ended.
///
/// # Original
/// - Ghidra: `FUN_80acecb0` at `0x80ACECB0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acecb0_FUN_80acecb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Advances the model holder and may call the state switch `vtable[0xD4]`.
///
/// # Safety
/// `this` must be live with `+0x548` and `+0x588` bound.
///
/// # Confidence
/// high - both calls and the state pointer are literal.
pub unsafe fn da_en_net_noko_ud_execute_state_turn_st(this: usize) {
    let net_noko_u_d = DaEnNetNokoUD::at(this);
    let holder = net_noko_u_d.unk_548_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, holder as u32);
    if call1(FANM_IS_STOP, (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32) != 0 {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(STATE_80B762F0) as u32,
        );
    }
}

/// Side-flip step of the `net_walk1` actor.
///
/// # Original
/// - Ghidra: `FUN_80acea40` at `0x80ACEA40` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acea40_FUN_80acea40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348`/`+0x5F8` are the two side bytes, `+0x5BC` a
///   mode byte, `+0xEC` the lateral speed, `+0x1EC` the ground probe.
///
/// # Side effects
/// Always refreshes the `+0x548` sub-object and runs `0x8006CD40`. On a ground
/// hit it flips the side and negates `+0xEC`; otherwise it tests the built-in
/// name record and may dispatch the `+0xD4` state slot.
///
/// # Safety
/// The `+0x548` sub-object, the ground probe and the state dispatcher must be
/// live.
///
/// # Confidence
/// medium - every branch, store and call is literal; the two `0x80B76250`
/// records live in BSS and are filled elsewhere, and the `0x80035BB0` name test
/// is only known from its `-1` sentinel.
pub unsafe fn da_en_net_noko_ud_execute_state_move(this: usize) {
    let act = DActor::at(this);
    let net_noko_u_d = DaEnNetNokoUD::at(this);
    w131_vt(net_noko_u_d.unk_548_addr() as usize, 0x1C);
    let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
            // observed: `d008000`-style flip - the speed, the height and both
            // side bytes change together.
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
            crate::game::layouts::DActor::at(this as usize).set_facing(1);
            net_noko_u_d.set_unk_5f8(1);
            net_noko_u_d.set_unk_5bc(platform::read_u32(crate::platform::rel(DATA_80B30784)) as u8);
        } else if call2(W134_FN_80035BB0, this as u32, crate::platform::rel(BSS_80B76250)) == 0xFFFF_FFFF {
            let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(TOKEN_80B762B0));
        }
    } else if call2(W134_FN_80035BB0, this as u32, crate::platform::rel(BSS_80B76258)) == 0xFFFF_FFFF {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-crate::game::layouts::DBaseActor::at(this as usize).speed().y());
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
        crate::game::layouts::DActor::at(this as usize).set_facing(0);
        net_noko_u_d.set_unk_5f8(0);
        net_noko_u_d.set_unk_5bc(platform::read_u32(crate::platform::rel(DATA_80B30780)) as u8);
    }
}

/// Starts the `net_turn_st` phase of the learner actor.
///
/// # Original
/// - Ghidra: `FUN_80aceb70` at `0x80ACEB70` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aceb70_FUN_80aceb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` is the state sub-object (slot `+0x2C` returns
///   the record whose slot `+0x14` is the name test).
///
/// # Side effects
/// Only when the three record probes all fail: binds `net_turn_st`, zeroes
/// `+0xE8`, flips both side bytes, copies `y` into `+0x5F4` and writes the
/// per-side byte into `+0x1E7`/`+0x2D1`.
///
/// # Safety
/// The state sub-object and the record vtables must be live.
///
/// # Confidence
/// high - the three `+0x14` name probes, the `net_turn_st` bind, the two `xori`
/// flips and the byte-table copy are literal.
pub unsafe fn da_en_net_noko_ud_initialize_state_turn_st(this: usize) {
    let net_noko_u_d = DaEnNetNokoUD::at(this);
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(TOKEN_80B7632C)) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(TOKEN_80B76270)) == 0 {
        return;
    }

    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(DATA_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(STR_NET_TURN_ST),
        1,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let other = platform::read_u8(this + DActor::OFFSET_UNK_391);
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let flag = crate::game::layouts::AgTblTable8042bb18::at(TABLE_8042BB18).item_0_u8((other ^ 1) as usize);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(DATA_80B307A8)));
    crate::game::layouts::DActor::at(this as usize).set_facing(side ^ 1);
    platform::write_u8(this + DActor::OFFSET_UNK_391, other ^ 1);
    net_noko_u_d.set_unk_5f4(y);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(flag);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(flag);
}

/// Ends the turn with the `net_turn_ed` phase and restores the walk rate.
///
/// # Original
/// - Ghidra: `FUN_80aced20` at `0x80ACED20` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aced20_FUN_80aced20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` is the state sub-object, `+0x588` the clip
///   holder, `+0xEC` the lateral speed.
///
/// # Side effects
/// Only when the three record probes all fail: binds `net_turn_ed`, writes
/// `2.2` to `+0xEC` and sets the clip rate to `0.0`.
///
/// # Safety
/// The state sub-object and the clip holder must be live.
///
/// # Confidence
/// high - the three probes, the bind, the `2.2` store and the `0.0` rate are
/// literal.
pub unsafe fn da_en_net_noko_ud_initialize_state_turn_ed(this: usize) {
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(TOKEN_80B7632C)) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(TOKEN_80B762B0)) == 0 {
        return;
    }

    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(DATA_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(STR_NET_TURN_ED),
        1,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B30790)));
    let _ = call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B307A8)) as f64,
        (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32,
    );
}

// --- 127b.9 `0x80ACE900` learner walk-start selector ------------------------

/// Binds the `net_walk1` pointer table and seeds the walk height and facing.
///
/// The two probes must first reject `0x8035418C` and `0x80B7632C`; then the
/// body calls `0x80ACE690` with rate `0.0`, the `0x80B6AB9C` pointer table and
/// the word from `0x80B30780 + side*4`. `+0x5F0 == 1` selects the `0x8042B538`
/// entry into `+0xEC`, otherwise `0x8042B530`. The slot byte `+0x391` indexes
/// the direction table into `+0x1E7` and the height table into `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80ace900` at `0x80ACE900` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace900_FUN_80ace900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x391` the slot,
///   `+0x5F0` the variant word.
///
/// # Side effects
/// Binds the clip through `0x80ACE690`, writes `+0xEC`, `+0x1E7` and `+0xB4`.
///
/// # Safety
/// The state sub-object, record vtables and clip holder must be live.
///
/// # Confidence
/// high - the two probes, the pointer-table call, both facing arms and the two
/// tables are literal; the export's `s_net_walk1_80b5ab9c` name is stale, the
/// staged pointer is `0x80B6AB9C`.
pub unsafe fn da_en_net_noko_ud_initialize_state_move(this: usize) {
    let sup = DaEnNetNoko::at(this);
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, crate::platform::rel(TOKEN_80B7632C)) != 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let table_word = crate::game::layouts::AgTblData80b30780::at(crate::platform::rel(DATA_80B30780)).item_0((side) as usize);
    let _ = call4_f64(
        crate::platform::rel(W134_FN_80ACE690),
        read_f32(crate::platform::rel(DATA_80B307A8)) as f64,
        this as u32,
        crate::platform::rel(PTR_80B5AB9C),
        table_word,
    );

    if sup.unk_5f0() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::AgTblTable8042b538::at(TABLE_8042B538).item_0_f32((side) as usize));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::AgTblTable8042b530::at(TABLE_8042B530).item_0_f32((side) as usize));
    }

    let other = platform::read_u8(this + DActor::OFFSET_UNK_391) as usize;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(platform::read_u8(TABLE_8042BB18 + other));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(TABLE_8042BB20 + other * 4));
}

// --- 127b.11 `0x80ACEE40` learner turn/landing step -------------------------

/// Steps the learner's turn angle and snaps it to the landing height.
///
/// The `+0x548` holder's `+0x1C` slot advances first. The per-facing step
/// `s16[0x8042C1A8 + facing*2] * byte[0x8042C1A0 + slot]` is added to `+0x102`
/// only while it differs from `s16[0x8042B540 + slot*2]`; for variant `+0x5F0
/// == 1` the step doubles, and reaching `0x4000`/`-0x4000` writes the slot
/// height from `0x8042BB20`. After the two base steps, a y below `+0x5F4`
/// restores the height, the angle and the clip rate (`2.0` or `1.5`) and
/// switches to the `0x80B76270` token when the animation reports a change.
///
/// # Original
/// - Ghidra: `FUN_80acee40` at `0x80ACEE40` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acee40_FUN_80acee40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x102` the `s16` turn angle, `+0x348` the
///   facing, `+0x391` the slot, `+0x5F0` the variant word.
///
/// # Side effects
/// Writes `+0x102`, `+0xB4`, `+0xB0`, the `+0x588` clip rate and the state
/// through vtable `+0xD4`.
///
/// # Safety
/// The `+0x548` holder, the `+0x588` clip holder and the vtable must be live.
///
/// # Confidence
/// high - both `lhax` tables, the doubled-step arm, the `0x4000` boundary pair
/// and the landing block are literal in the raw stream.
pub unsafe fn da_en_net_noko_ud_execute_state_turn_ed(this: usize) {
    let net_noko_u_d = DaEnNetNokoUD::at(this);
    let sup = DaEnNetNoko::at(this);
    let holder = net_noko_u_d.unk_548_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize, holder as u32);

    let facing = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let slot = platform::read_u8(this + DActor::OFFSET_UNK_391) as usize;
    let mut step = read_i16(TABLE_8042C1A8 + facing * 2) as i32
        * platform::read_u8(TABLE_8042C1A0 + slot) as i8 as i32;

    let limit = read_i16(TABLE_8042B540 + slot * 2) as i32;
    if crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32 != limit {
        if sup.unk_5f0() == 1 {
            step = ((step as u32).wrapping_shl(1) as u16 as i16) as i32;
        }
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as i32).wrapping_add(step);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
        let angle = angle as i16 as i32;
        if angle == 0x4000 || angle == -0x4000 {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(TABLE_8042BB20 + slot * 4));
        }
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() < net_noko_u_d.unk_5f4() {
        if sup.unk_5f0() == 1 {
            call2_f64(
                BANM_SET_RATE,
                read_f32(crate::platform::rel(F32_80B3078C)) as f64,
                (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32,
            );
        } else {
            call2_f64(
                BANM_SET_RATE,
                read_f32(crate::platform::rel(F32_80B30788)) as f64,
                (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32,
            );
        }
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(net_noko_u_d.unk_5f4());
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((read_i16(TABLE_8042B540 + slot * 2) as u16) as i16);
        if call1(FANM_IS_STOP, (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32) != 0 {
            let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(TOKEN_80B76270));
        }
    }
}


/// Allocates and constructs one `daEnRailPolyChild_c` actor (size `0x600`).
///
/// Observed layout: temporary class vtable `0x8030533C` at `+0x060`, a model
/// block at `+0x528`, a model holder at `+0x548`, an animation holder at
/// `+0x588` (`0x80B330E0`), a `0x803295D8`/`0x80329548` pair at `+0x5C4`, and
/// the final vtable `0x80B5ABC0`.
///
/// # Original
/// - Ghidra: `FUN_80ace540` at `0x80ACE540` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace540_FUN_80ace540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnRailPolyChild_c` state table.
pub unsafe fn alloc_rail_poly_child_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x600) as usize;
    let sup = DaEnNetNoko::at(actor as usize);
    let net_noko_u_d = DaEnNetNokoUD::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        net_noko_u_d.set_unk_524(0);
        platform::write_u32(actor + VPTR, 0x8030_533C);
        call1(D_HEAP_ALLOCATOR_CT, net_noko_u_d.unk_528_addr());
        sup.set_unk_544(0);
        call1(MDL_CT, net_noko_u_d.unk_548_addr());
        call1(FANM_CT, (actor + DaEnNetNokoUD::OFFSET_UNK_588) as u32);
        net_noko_u_d.set_unk_588(crate::platform::rel(0x80B3_30E0));
        sup.set_unk_5c0(0);
        net_noko_u_d.set_unk_5c4(0x8032_95D8);
        net_noko_u_d.set_unk_5c8(0);
        net_noko_u_d.set_unk_5cc(0);
        call1(M_ALLOCATOR_CT, net_noko_u_d.unk_5d0_addr());
        net_noko_u_d.set_unk_5c4(0x8032_9548);
        net_noko_u_d.set_unk_5ec(0);
        platform::write_u32(actor + VPTR, crate::platform::rel(0x80B5_ABC0));
    }
    actor
}

/// First normaliser of the sixth descriptor skeleton: tears the descriptor down
/// through `0x8015F800` and releases it when the deleting flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80acf450` at `0x80ACF450` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf450_FUN_80acf450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is returned unchanged.
/// * `mode` - only a positive value frees the object.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Calls `0x8015F800` and, for `mode > 0`, `0x802B9280`.
///
/// # Safety
/// `descriptor` must point at a live state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn climbing_koopa_ud_release_state_descriptor_80acf450(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`climbing_koopa_ud_release_state_descriptor_80acf450`].
///
/// # Original
/// - Ghidra: `FUN_80acf4b0` at `0x80ACF4B0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf4b0_FUN_80acf4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is returned unchanged.
/// * `mode` - only a positive value frees the object.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`climbing_koopa_ud_release_state_descriptor_80acf450`].
///
/// # Safety
/// `descriptor` must point at a live state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`climbing_koopa_ud_release_state_descriptor_80acf450`].
pub unsafe fn s_f_state_virtual_id_da_en_net_noko_ud_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x803541CC`.
///
/// # Original
/// - Ghidra: `FUN_80acf510` at `0x80ACF510` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf510_FUN_80acf510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x803541CC`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn get_word_80acf510() -> u32 {
    WORD_803541CC
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`monty_mole_manhole_find_node_before_child_with_true_vfunc_0c_80ac0460`].
///
/// # Original
/// - Ghidra: `FUN_80acf600` at `0x80ACF600` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf600_FUN_80acf600.c`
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
/// Every `+0x30` link must point at an object with a readable vtable whose slot
/// `+0xC` accepts the same object as `this`.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the export prints the
/// `+0xC` call without a receiver, which is modelled as the child object (the
/// same shape as [`monty_mole_manhole_find_node_before_child_with_true_vfunc_0c_80ac0460`]).
pub unsafe fn s_f_state_virtual_id_da_en_net_noko_ud_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        // observed 0x80ACF630: the owner link is loaded again after the call.
        current = AgOwnerChainNode::at(current).owner() as usize;
    }
}

/// Tests whether this object's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80acf6e0` at `0x80ACF6E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf6e0_FUN_80acf6e0.c`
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
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_net_noko_ud_is_same_name(name_object: usize, other: usize) -> bool {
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

/// 48-byte deleting-destructor forwarder; the first of the skeleton's two.
///
/// # Original
/// - Ghidra: `FUN_80acf7a0` at `0x80ACF7A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf7a0_FUN_80acf7a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_net_noko_ud_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the skeleton's 48-byte forwarder.
///
/// # Original
/// - Ghidra: `FUN_80acf7d0` at `0x80ACF7D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acf7d0_FUN_80acf7d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_net_noko_ud_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_net_noko_ud_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 136b.12 `0x80ACE690` net-Noko clip blend commit ------------------------

/// Binds one named net-Noko clip and sets its blend rate.
///
/// `0x8023A0B0` resolves `name` on the `+0x544` animation bank, `0x801651F0`
/// binds it into `+0x588` over the shared `+0x548` holder with `mode`, and
/// `0x80169F80` applies `blend` to the `(+0x548, +0x588)` pair. The frame rate
/// is `0x801680E0` with `2.0` when `+0x5F0 == 1` and `1.5` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80ace690` at `0x80ACE690` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace690_FUN_80ace690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the net Koopa actor; `+0x544` the animation bank, `+0x548` the
///   shared holder, `+0x588` the clip element, `+0x5F0` the rate selector.
/// - `name`: clip-name pointer.
/// - `mode`: loop/mode word forwarded to the binder (its only analysed caller
///   reads it from the `0x80B30780` word table).
/// - `blend`: blend time in `f1`.
///
/// # Side effects
/// Rebinds `+0x588` and writes its blend and frame rate.
///
/// # Safety
/// The animation bank and the two holders must be constructed.
///
/// # Confidence
/// high - the three calls, both rates and the `== 1` selector are literal; the
/// repo's `m3d_mdl_set_anm` argument model (`f1` blend plus `+0x548`/`+0x588`)
/// matches this call site.
pub unsafe fn climbing_koopa_ud_bind_clip_and_rate_80ace690(this: usize, name: u32, mode: u32, blend: f32) {
    let net_noko_u_d = DaEnNetNokoUD::at(this);
    let sup = DaEnNetNoko::at(this);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnNetNoko::OFFSET_UNK_544) as u32, name);
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32,
        net_noko_u_d.unk_548_addr(),
        clip_ref.as_mut_ptr() as u32,
        mode,
    );
    call3_f64(
        MDL_SET_ANM,
        blend as f64,
        net_noko_u_d.unk_548_addr(),
        (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32,
    );

    let rate = if sup.unk_5f0() == 1 {
        read_f32(crate::platform::rel(F32_80B3078C_078C))
    } else {
        read_f32(crate::platform::rel(F32_80B30788_0788))
    };
    call2_f64(BANM_SET_RATE, rate as f64, (this + DaEnNetNokoUD::OFFSET_UNK_588) as u32);
}
