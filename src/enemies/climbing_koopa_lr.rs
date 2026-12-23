//! `daEnNetNokoLR_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DaEnNetNoko, DaEnNetNokoLR};

/// Module data at `0x8042_B540`.
const TABLE_8042B540: usize = 0x8042_B540;
/// Module data at `0x80B7_61E0`.
const TOKEN_80B761E0: u32 = 0x80B7_61E0;
/// Module data at `0x8042_C1A0`.
const TABLE_8042C1A0: usize = 0x8042_C1A0;
/// Module data at `0x8042_BB20`.
const TABLE_8042BB20: usize = 0x8042_BB20;
/// Module data at `0x8042_BB18`.
const TABLE_8042BB18: usize = 0x8042_BB18;
/// Module data at `0x80B7_61C0`.
const TABLE_80B761C0: usize = 0x80B7_61C0;
/// Module data at `0x80B7_6220`.
const MSG_80B76220: u32 = 0x80B7_6220;
/// Module data at `0x8035_418C`.
const TOKEN_8035418C: u32 = 0x8035_418C;
/// Module data at `0x8035_41CC`.
const TOKEN_803541CC: u32 = 0x8035_41CC;
/// Module data at `0x80B3_076C`.
const F32_80B3076C: usize = 0x80B3_076C;
/// Module data at `0x80B3_0770`.
const F32_80B30770: usize = 0x80B3_0770;
/// Module data at `0x8042_C1A0`.
const TABLE_8042C1A0_C1A0: usize = 0x8042_C1A0;
/// Module data at `0x8042_B538`.
const TABLE_8042B538: usize = 0x8042_B538;
/// Module data at `0x80B3_0744`.
const F32_80B30744: usize = 0x80B3_0744;
/// Module data at `0x8042_B530`.
const TABLE_8042B530: usize = 0x8042_B530;
/// Module data at `0x80B3_0740`.
const F32_80B30740: usize = 0x80B3_0740;
/// Module data at `0x80B3_0748`.
const F32_80B30748: usize = 0x80B3_0748;
/// Module data at `0x80B5_A7FC`.
const STR_80B5A7FC: usize = 0x80B5_A7FC;
/// Module data at `0x80B3_0750`.
const TABLE_80B30750: usize = 0x80B3_0750;
/// Module data at `0x80B3_0758`.
const F32_80B30758: usize = 0x80B3_0758;


/// Counts a turntable phase down and flips the actor at its midpoint.
///
/// # Original
/// - Ghidra: `FUN_80ace000` at `0x80ACE000` (272 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80ace000_FUN_80ace000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x600` is the countdown, `+0x604` the yaw step,
///   `+0x5FC >> 1` the midpoint, `+0x102` the yaw.
///
/// # Side effects
/// Decrements `+0x600` and adds `+0x604` to the yaw every call. At zero it
/// restores the per-side yaw and dispatches the `+0xD4` state slot; at the
/// midpoint it flips the two side bytes, negates `+0xE8`, writes
/// `sign << 14` to the yaw and the per-side `z`.
///
/// # Safety
/// The `+0x548` sub-object and the class dispatcher must be live.
///
/// # Confidence
/// medium - every store and both table indices are literal, but the two
/// `main.dol` tables (`0x8042C1A0` sign byte, `0x8042B540` `z` word, plus
/// `0x8042BB18` and `0x8042B540` above) are read at run time instead of being
/// transcribed, so a byte-exact comparison needs those tables.
pub unsafe fn da_en_net_noko_lr_execute_state_turn(this: usize) {
    let net_noko_l_r = DaEnNetNokoLR::at(this);
    w131_vt(net_noko_l_r.unk_548_addr() as usize, 0x1C);
    let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);

    let remaining = net_noko_l_r.unk_600().wrapping_sub(1);
    net_noko_l_r.set_unk_600(remaining);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(net_noko_l_r.unk_604())) as i16);

    if remaining == 0 {
        let side2 = platform::read_u8(this + DActor::OFFSET_UNK_391);
        let yaw = crate::game::layouts::AgTblTable8042b540::at(TABLE_8042B540).item_0_u16((side2) as usize);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw) as i16);
        let _ = w134_class_slot2(this, 0xD4, crate::platform::rel(TOKEN_80B761E0));
    } else if remaining == net_noko_l_r.unk_5fc() >> 1 {
        let side = crate::game::layouts::DActor::at(this as usize).facing();
        let other = platform::read_u8(this + DActor::OFFSET_UNK_391);
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        let sign = crate::game::layouts::AgTblTable8042c1a0::at(TABLE_8042C1A0).item_0_u8((side ^ 1) as usize) as i8;
        let yaw = (sign as i16 as u16) << 14;
        // observed: `lfsx f0,r4,r3` with `r4 = 0x8042BB20` and `r3 = 4 * side`.
        let z = crate::game::layouts::AgTblTable8042bb20::at(TABLE_8042BB20).item_0_f32(((other ^ 1)) as usize);

        crate::game::layouts::DActor::at(this as usize).set_facing(side ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((yaw) as i16);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
        platform::write_u8(this + DActor::OFFSET_UNK_391, other ^ 1);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(z);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(crate::game::layouts::AgTblTable8042bb18::at(TABLE_8042BB18).item_0_u8((other ^ 1) as usize));
        crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(crate::game::layouts::AgTblTable8042bb18::at(TABLE_8042BB18).item_0_u8((other ^ 1) as usize));
    }
}

/// Side-flip and jump state step of the `class 0x88` follower family.
///
/// The `+0x548` sub-object and the hit area `+0x1EC` are reset first. If the
/// `1 << side` bit (`0x15` mask, i.e. bits 0, 2 and 4) is set in `+0x274` the
/// side byte flips, the x velocity is negated, `+0x5F4`/`+0x5F8` are re-seeded
/// and the matrix rebuild `0x80ACDB00` runs. Otherwise the per-side action record
/// at `0x80B761C0 + 8*side` is queried and a `-1` result snaps x to `+0xB8` and
/// switches state through the `+0x60`/`+0xD4` slot with payload `0x80B76220`.
///
/// # Original
/// - Ghidra: `FUN_80acde00` at `0x80ACDE00` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acde00_FUN_80acde00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` is the side byte, `+0x274` the action flags,
///   `+0xE8` the x velocity, `+0x5F4`/`+0x5F8` the jump seeds, `+0xAC`/`+0xB8`
///   the x position and its snap source.
///
/// # Side effects
/// Writes `+0x348`, `+0xE8`, `+0x5F4`, `+0x5F8`, `+0xAC` and calls
/// `0x8006CD40`, `0x8006FA40`, `0x80168080`, `0x80035BB0` and `0x80ACDB00`.
///
/// # Safety
/// Both vtables (`+0x548`, `+0x60`) and the `0x80B761C0` BSS record table must be
/// valid.
///
/// # Confidence
/// medium - the mask `0x15 << side`, the `xori` flip, the `-1` comparison built
/// as `addis r0,r3,1` / `cmpli 0xFFFF` and the payloads are literal;
/// `0x80035BB0`'s action-record semantics are inferred from the table shape.
pub unsafe fn da_en_net_noko_lr_execute_state_move(this: usize) {
    let act = DActor::at(this);
    let net_noko_l_r = DaEnNetNokoLR::at(this);
    let _ = w141_vcall0(net_noko_l_r.unk_548_addr(), 0x1C);
    let _ = call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    let _ = call2(D_BC_CHECK_WALL, act.bc().addr, 0);

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    // observed: `li r0,0x15` / `slw r0,r0,side` / `and.` - bits 0, 2 and 4.
    // `slw` masks the shift count to five bits, which is `wrapping_shl` here.
    let mask = 0x15u32.wrapping_shl(side as u32);
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & mask != 0 {
        let flipped = side ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
        net_noko_l_r.set_unk_5f4(0.0);
        net_noko_l_r.set_unk_5f8(flipped);
        // observed: `bl 0x80168080` with r3 = this+0x588 leaves the live clip
        // frame in `f1`, and `bl 0x80ACDB00` consumes it unchanged. Wave 155
        // corrected this call site from `call1` (which dropped `f1`) to the
        // f32 ABI that `climbing_koopa_lr_bind_walk_clip_and_frame_80acdb00` now declares.
        let frame = call1_ret_f32(BANM_GET_FRAME, (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32);
        let _ = w155_call_fu(crate::platform::rel(W141_FN_80ACDB00), frame, this as u32);
    } else {
        let table = crate::platform::rel(TABLE_80B761C0) + side as usize * 8;
        let result = call2(W141_FN_80035BB0, this as u32, table as u32);
        // observed: `addis r0,r3,0x1` / `cmpli r0,0xFFFF` is the `r3 == -1` test.
        if result == 0xFFFF_FFFF {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
            crate::game::enemies::switch_state(this, crate::platform::rel(MSG_80B76220) as usize);
        }
    }
}

// --- 127b.7 `0x80ACDEF0` learner count step ---------------------------------

/// Recomputes the learner's frame divisor and per-frame angle step.
///
/// Only when both record-name probes (`0x8035418C`, `0x803541CC`) reject does
/// the body run. It divides `10.0` by `|0.8 * f32[+0xE8]|`, truncates the
/// quotient to `s16`, doubles it and stores the result to `+0x5FC` and `+0x600`
/// before writing `0x8000 / value * byte[0x8042C1A0 + u8[+0x5F8]]` as the
/// `s16` step at `+0x604`.
///
/// # Original
/// - Ghidra: `FUN_80acdef0` at `0x80ACDEF0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acdef0_FUN_80acdef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x394` the state sub-object, `+0xE8` the
///   count scale, `+0x5F8` the slot byte.
///
/// # Side effects
/// Writes `+0x5FC`, `+0x600` and `+0x604` only on the rejected-probe path.
///
/// # Safety
/// The state sub-object and its record vtables must be live.
///
/// # Confidence
/// medium - the arithmetic, the `extsh`/`<<1` pair and the two stores are
/// literal, but the `+0x14` token semantics and the `0x8042C1A0` byte table are
/// external. `divw` by zero traps on the target; the port keeps 0 there.
pub unsafe fn da_en_net_noko_lr_initialize_state_turn(this: usize) {
    let net_noko_l_r = DaEnNetNokoLR::at(this);
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_803541CC) != 0 {
        return;
    }

    let scale = read_f32(crate::platform::rel(F32_80B3076C)) * crate::game::layouts::DBaseActor::at(this as usize).speed().x();
    let count = read_f32(crate::platform::rel(F32_80B30770)) / scale.abs();
    let doubled = (((count as i32) as i16) as i32).wrapping_shl(1) as u32 & 0xFFFF_FFFE;
    net_noko_l_r.set_unk_5fc(doubled);
    net_noko_l_r.set_unk_600(doubled);

    let direction =
        platform::read_u8(TABLE_8042C1A0_C1A0 + net_noko_l_r.unk_5f8() as usize) as i8
            as i32;
    // unknown: the original divides with no zero guard; a zero divisor traps.
    let step = if doubled == 0 {
        0
    } else {
        0x8000i32 / doubled as i32
    };
    net_noko_l_r.set_unk_604(direction.wrapping_mul(step) as u16);
}

// --- 127b.8 `0x80ACDCC0` learner walk-clip selector -------------------------

/// Selects the walk clip rate and copies the per-slot height and direction.
///
/// Only when both record-name probes reject does the body run. `+0x5F0 == 1`
/// selects the `+0xE8` entry of the `0x8042B538` table and the `2.0` rate,
/// otherwise the `0x8042B530` table and `1.5`. The slot byte `+0x391` then
/// indexes the direction table `0x8042BB18` into `+0x1E7`/`+0x2D1` and the
/// height table `0x8042BB20` into `+0xB4`; `+0x5F4` becomes `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80acdcc0` at `0x80ACDCC0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acdcc0_FUN_80acdcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the learner actor; `+0x348` the facing, `+0x391` the slot,
///   `+0x5F0` the variant word.
///
/// # Side effects
/// Writes `+0xE8`, the `+0x588` clip rate, `+0x1E7`, `+0x2D1`, `+0xB4` and
/// `+0x5F4`.
///
/// # Safety
/// The state sub-object, record vtables and clip holder must be live.
///
/// # Confidence
/// high - both arms, the two four-float tables and both byte/float tables are
/// literal in the stream.
pub unsafe fn da_en_net_noko_lr_initialize_state_move(this: usize) {
    let net_noko_l_r = DaEnNetNokoLR::at(this);
    let sup = DaEnNetNoko::at(this);
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_8035418C) != 0 {
        return;
    }
    let sub = w133_vt0_ret(this + STATE_MGR, 0x2C) as usize;
    if w133_vt1_ret(sub, 0x14, TOKEN_803541CC) != 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    if sup.unk_5f0() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::AgTblTable8042b538::at(TABLE_8042B538).item_0_f32((side) as usize));
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(F32_80B30744)) as f64,
            (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32,
        );
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::AgTblTable8042b530::at(TABLE_8042B530).item_0_f32((side) as usize));
        call2_f64(
            BANM_SET_RATE,
            read_f32(crate::platform::rel(F32_80B30740)) as f64,
            (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32,
        );
    }

    let other = platform::read_u8(this + DActor::OFFSET_UNK_391) as usize;
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(platform::read_u8(TABLE_8042BB18 + other));
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(platform::read_u8(TABLE_8042BB18 + other));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(TABLE_8042BB20 + other * 4));
    net_noko_l_r.set_unk_5f4(read_f32(crate::platform::rel(F32_80B30748)));
}


/// Allocates and constructs the `0x608`-byte sibling of
/// [`alloc_rail_poly_child_actor`].
///
/// The store sequence is that constructor's, one word at a time: base
/// constructor `0x80094E80`, temporary vtable `0x8030533C`, a model block at
/// `+0x528`, a model holder at `+0x548`, an animation holder at `+0x588`
/// (`0x80B330E0`), a `0x803295D8`/`0x80329548` pair at `+0x5C4`, and the final
/// vtable `0x80B5A808` (the `0x600` copy uses `0x80B5ABC0`).
///
/// The neighbouring handlers bind the `net_walk`/`net_turn` clips
/// (`0x80ACDB00` binds `net_walk2` at `+0x544`), the same family as the
/// `0x80ACE540` constructor's actor, which is why this is read as a second copy
/// of that class rather than a new one.
///
/// # Original
/// - Ghidra: `FUN_80acd9a0` at `0x80ACD9A0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acd9a0_FUN_80acd9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 when the allocator failed.
///
/// # Side effects
/// Allocates `0x608` bytes and runs the base constructor plus five holder
/// initialisers; the `+0x60` and `+0x5C4` vtable words are written twice.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size, offset and store is literal; the base constructor's
/// receiver is inferred, and the class identity comes from the duplicated
/// layout and the neighbouring `net_walk` binders, not from this export.
pub unsafe fn da_en_net_noko_lr_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x608) as usize;
    let base_sup = DaEnNetNoko::at(base as usize);
    let net_noko_l_r = DaEnNetNokoLR::at(base as usize);
    if base != 0 {
        // inferred: base-actor constructor, receiver in r3 (no visible args).
        call1(D_EN_CT, base as u32);
        net_noko_l_r.set_unk_524(0);
        platform::write_u32(base + VPTR, 0x8030_533C);
        call1(D_HEAP_ALLOCATOR_CT, net_noko_l_r.unk_528_addr());
        base_sup.set_unk_544(0);
        call1(MDL_CT, net_noko_l_r.unk_548_addr());
        call1(FANM_CT, (base + DaEnNetNokoLR::OFFSET_UNK_588) as u32);
        net_noko_l_r.set_unk_588(crate::platform::rel(0x80B3_30E0));
        base_sup.set_unk_5c0(0);
        net_noko_l_r.set_unk_5c4(0x8032_95D8);
        net_noko_l_r.set_unk_5c8(0);
        net_noko_l_r.set_unk_5cc(0);
        call1(M_ALLOCATOR_CT, net_noko_l_r.unk_5d0_addr());
        net_noko_l_r.set_unk_5c4(0x8032_9548);
        net_noko_l_r.set_unk_5ec(0);
        platform::write_u32(base + VPTR, crate::platform::rel(0x80B5_A808));
    }
    base
}

/// Detaches one chain link and, for a positive count, re-arms it (second
/// copy).
///
/// Byte-for-byte the body of [`s_f_state_virtual_id_da_en_mist_man_destruct`]; the two differ only in position,
/// so the same five-entry skeleton owns both.
///
/// # Original
/// - Ghidra: `FUN_80ace3c0` at `0x80ACE3C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace3c0_FUN_80ace3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the link to detach; may be null.
/// - `count`: only a positive value re-arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - identical to the literal body of [`s_f_state_virtual_id_da_en_mist_man_destruct`].
pub unsafe fn climbing_koopa_lr_release_node_80ace3c0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the closing block.
///
/// # Original
/// - Ghidra: `FUN_80ace4e0` at `0x80ACE4E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace4e0_FUN_80ace4e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_net_noko_lr_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the closing block.
///
/// # Original
/// - Ghidra: `FUN_80ace510` at `0x80ACE510` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ace510_FUN_80ace510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_mist_man_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_net_noko_lr_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 137d.1 `0x80ACDB00` `daEnNetNokoLR_c` `net_walk2` binder ---------------

/// Binds the `"net_walk2"` clip over `+0x548` into the animation element at
/// `+0x588` and sets its frame.
///
/// The clip is looked up on the `+0x544` resource and stored in a stack word
/// whose address is the third call argument. The attach mode is selected by the
/// side byte `+0x348` from the `{0, 2}` table at `0x80B30750`, the descriptor
/// blend is `1.0f` at `0x80B30758`, and the frame reaches `0x80168FE0` with no
/// conversion at all: the stream moves `f31` with `fmr`, so the ABI here is
/// `f32`, not the `f64` the older `call2_f64` sites use.
///
/// # Original
/// - Ghidra: `FUN_80acdb00` at `0x80ACDB00` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80acdb00_FUN_80acdb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the net-Noko actor; `+0x544` resource, `+0x548` node, `+0x588`
///   animation element, `+0x348` side byte.
/// - `frame`: the clip frame, forwarded unchanged. The spawn-site caller at
///   `0x80ACDA94` supplies `0.0f`; [`da_en_net_noko_lr_execute_state_move`] forwards the live frame it
///   reads from `0x80168080`.
///
/// # Side effects
/// Calls `0x8023A0B0`, `0x801651F0`, `0x80169F80` and `0x80168FE0`; the last
/// two write the element's blend and frame.
///
/// # Safety
/// The resource handle, both holders and the clip returned by `0x8023A0B0`
/// must be live.
///
/// # Confidence
/// high - all 37 instructions decode; the only judgement call is the `f32`
/// width, which the `lfs`/`stfd`/`fmr` sequence settles.
pub unsafe fn climbing_koopa_lr_bind_walk_clip_and_frame_80acdb00(this: usize, frame: f32) {
    let act = DActor::at(this);
    let net_noko_l_r = DaEnNetNokoLR::at(this);
    // observed: `addi r3,r3,0x544` / `bl 0x8023A0B0` / `stw r3,8(r1)`.
    let clip = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnNetNoko::OFFSET_UNK_544) as u32, crate::platform::rel(STR_80B5A7FC) as u32));
    // observed: `lbz r0,0x348(r31)` / `slwi` / `lwzx` on `0x80B30750`.
    let side = act.facing() as usize;
    let mode = crate::game::layouts::AgTblTable80b30750::at(crate::platform::rel(TABLE_80B30750)).item_0((side) as usize);
    // observed: r3 = +0x588, r4 = +0x548, r5 = &clip, r6 = mode.
    let _ = call4(
        ANM_CHR_SET_ANM,
        (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32,
        net_noko_l_r.unk_548_addr(),
        ((clip.as_ptr() as *const u32)) as u32,
        mode,
    );
    // observed: `lfs f1,0x758(r4)` with r4 = 0x80B3, then r3 = +0x548,
    // r4 = +0x588.
    let _ = w155_call_fuu(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(F32_80B30758)),
        net_noko_l_r.unk_548_addr(),
        (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32,
    );
    // observed: `fmr f1,f31` / `addi r3,r31,0x588` / `bl 0x80168FE0`.
    let _ = w155_call_fu(FANM_SET_FRAME, frame, (this + DaEnNetNokoLR::OFFSET_UNK_588) as u32);
}
