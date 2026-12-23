//! `daEnJimenFPakkun_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnJimenFPakkun};

/// Two i16 aim-angle limits (+10012, -10012) indexed by side (fire_piranha_ground_step_angle_to_limit_80a90110).
const ANGLE_LIMIT_TABLE: usize = 0x80B2_E950;
/// Two i16 per-frame aim steps (+640, -640) indexed by side (fire_piranha_ground_step_angle_to_limit_80a90110).
const ANGLE_STEP_TABLE: usize = 0x80B2_E954;
/// daEnJimenFPakkun_c::Wait (states.txt).
const STATE_WAIT: usize = 0x80B7_3DF8;
/// daEnJimenFPakkun_c::AttackReady (states.txt).
const STATE_ATTACK_READY: usize = 0x80B7_3E38;
/// daEnJimenFPakkun_c::Attack (states.txt).
const STATE_ATTACK: usize = 0x80B7_3E78;


/// Per-frame step of the first attack (`Atta...`) state.
///
/// Releases the `+0x544` holder through its vtable slot `+0x1C`, runs the base
/// actor updates when the direction word is `0`, refreshes facing and angle,
/// decrements the countdown at `+0x770`, and switches to the first `Atta...`
/// descriptor when the countdown reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80a90250` at `0x80A90250` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90250_FUN_80a90250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Side effects
/// Runs one virtual release, base updates, and writes `+0x348`, `+0xEC` and
/// `+0x770`; may switch state.
///
/// # Safety
/// The actor, its `+0x544` holder and class vtable must be live.
///
/// # Confidence
/// high - all calls and stores are explicit.
pub unsafe fn da_en_jimen_f_pakkun_execute_state_wait(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fpakkun = DaEnJimenFPakkun::at(actor);
    let holder_vtable = platform::read_u32(fpakkun.model_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        fpakkun.model_addr(),
    );

    if fpakkun.direction() == 0 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        call1(D_EN_POS_MOVE, actor as u32);
        // observed: 0x80072BC0 is the ground/airborne query on +0x1EC.
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E974))));
        }
    }

    let facing = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    platform::in_frame(crate::platform::rel(0x80A9_0110u32), || fire_piranha_ground_step_angle_to_limit_80a90110(actor));

    let timer = fpakkun.countdown().wrapping_sub(1);
    fpakkun.set_countdown(timer);
    if (timer as i32) < 1 {
        switch_state(actor, crate::platform::rel(STATE_80B73E38));
    }
}

/// Per-frame step of the second attack (`Atta...`) state.
///
/// Same base updates as [`da_en_jimen_f_pakkun_execute_state_wait`], but the countdown is only decremented
/// while positive. The target query ([`fire_piranha_ground_check_target_in_reach_80a90030`]) then decides the attack
/// side: no target becomes `0`, the direction word inverts the stored side,
/// the chosen clip is `fire_attack_down` or `fire_attack_up`, and a non-zero
/// `+0x584` query finally switches to the second `Atta...` descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a90330` at `0x80A90330` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90330_FUN_80a90330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Side effects
/// Runs a virtual release and base updates, writes `+0x348`, `+0xEC`,
/// `+0x770` and `+0x774`, binds one clip and may switch state.
///
/// # Safety
/// The actor, its holders and class vtable must be live.
///
/// # Confidence
/// high - every branch, clip name and store is explicit; the dropped scratch
/// argument of the target query is supplied locally.
pub unsafe fn da_en_jimen_f_pakkun_execute_state_attack_ready(actor: usize) {
    let act = DActor::at(actor);
    let fpakkun = DaEnJimenFPakkun::at(actor);
    let holder_vtable = platform::read_u32(fpakkun.model_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        fpakkun.model_addr(),
    );

    if fpakkun.direction() == 0 {
        call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
        call1(D_EN_POS_MOVE, actor as u32);
        if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2E974)));
        }
    }

    let timer = fpakkun.countdown();
    if (timer as i32) > 0 {
        fpakkun.set_countdown(timer - 1);
    }

    // observed: the export passes an unused stack block as the query's second
    // argument; the definition itself takes the actor only.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let mut target = platform::in_frame(crate::platform::rel(0x80A9_0030u32), || fire_piranha_ground_check_target_in_reach_80a90030(actor, scratch.as_mut_ptr() as usize));
    platform::in_frame(crate::platform::rel(0x80A9_0110u32), || fire_piranha_ground_step_angle_to_limit_80a90110(actor));

    if call1(FANM_IS_STOP, fpakkun.anm_chr_addr()) != 0 {
        if target == 0xFFFF_FFFF {
            target = 0;
        }
        let mut side = target;
        if fpakkun.direction() == 1 {
            side = target ^ 1;
        }
        fpakkun.set_attack_side(side);

        if target == 0 {
            call4_f64(
                DA_EN_JIMEN_PAKKUN_BASE_SET_ANM,
                read_f32(crate::platform::rel(DAT_80B2E974)) as f64,
                actor as u32,
                crate::platform::rel(STR_80B500CC) as u32,
                1,
            );
        } else {
            call4_f64(
                DA_EN_JIMEN_PAKKUN_BASE_SET_ANM,
                read_f32(crate::platform::rel(DAT_80B2E974)) as f64,
                actor as u32,
                crate::platform::rel(STR_80B500E0) as u32,
                1,
            );
        }
        switch_state(actor, crate::platform::rel(STATE_80B73E78));
    }
}


/// Registers the three `daEnJimenFPakkun_c` states.
///
/// Visible name prefixes: `Wai...` and two `Atta...` entries. The two attack
/// names share the same 16-character truncation, so they cannot be
/// distinguished from the symbol list; they remain distinct registrations.
/// All three share vtable `0x80B504AC` and callback [`CB_JIMEN_FPAKKUN`].
///
/// # Original
/// - Ghidra: `FUN_80a90740` at `0x80A90740` (636 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90740_FUN_80a90740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates three `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; all three parameter blocks must be readable.
///
/// # Confidence
/// high - three explicit registrations; two names are truncated.
pub unsafe fn register_jimen_fpakkun_states() {
    register_state(
        crate::platform::rel(0x80B7_3DE8),
        crate::platform::rel(STATE_WAIT),
        crate::platform::rel(0x80B5_043C),
        crate::platform::rel(0x80B5_04AC),
        crate::platform::rel(0x80B5_03D0),
        crate::platform::rel(CB_JIMEN_FPAKKUN),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3E28),
        crate::platform::rel(STATE_ATTACK_READY),
        crate::platform::rel(0x80B5_0460),
        crate::platform::rel(0x80B5_04AC),
        crate::platform::rel(0x80B5_03F4),
        crate::platform::rel(CB_JIMEN_FPAKKUN),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_3E68),
        crate::platform::rel(STATE_ATTACK),
        crate::platform::rel(0x80B5_0488),
        crate::platform::rel(0x80B5_04AC),
        crate::platform::rel(0x80B5_0418),
        crate::platform::rel(CB_JIMEN_FPAKKUN),
        None,
    );
}

/// Allocates and constructs the second `0x780`-byte jellyfish variant.
///
/// Same body as [`da_en_jimen_big_pakkun_c_class_init`] except that the class vtable is `0x80B500F0`
/// and no variant word is written.
///
/// # Original
/// - Ghidra: `FUN_80a8fcd0` at `0x80A8FCD0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8fcd0_FUN_80a8fcd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x780` bytes and runs every embedded constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, both vtables and every call are explicit.
pub unsafe fn da_en_jimen_f_pakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x780) as usize;
    let fpakkun = DaEnJimenFPakkun::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, VT_8030448C as u32);
        call1(D_HEAP_ALLOCATOR_CT, fpakkun.heap_allocator_addr());
        fpakkun.set_model_resource(0);
        call1(MDL_CT, fpakkun.model_addr());
        call1(FANM_CT, fpakkun.anm_chr_addr());
        platform::write_u32(fpakkun.anm_chr_addr() as usize, crate::platform::rel(DAT_80B330E0) as u32);
        fpakkun.set_unk_5bc(VT_803295D8 as u32);
        fpakkun.set_unk_5c0(0);
        fpakkun.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, fpakkun.anm_allocator_addr());
        fpakkun.set_unk_5bc(VT_80329518 as u32);
        fpakkun.set_unk_5e4(0);
        call1(D_CC_CT, fpakkun.unk_5e8_addr());
        call1(D_CC_CT, fpakkun.unk_68c_addr());
        platform::write_u32(actor + VPTR, crate::platform::rel(VT_80B500F0) as u32);
    }
    actor
}

/// Tests whether the current participant is a valid fireball target.
///
/// Resolves a participant through `0x80064740` into a five-word scratch block.
/// When none exists the result is `0xFFFFFFFF`. Otherwise the test requires:
///
/// * `|participant.x - actor.x| < 224.0`, and
/// * with direction `0`, `actor.y + 1.5 * actor.vy <= participant.y`;
/// * with any other direction, `participant.y <= actor.y + 1.5 * actor.vy`.
///
/// A match returns `1` and everything else returns `0`.
///
/// The export drops the scratch argument of the query and of this function;
/// the caller at `0x80A90330` still passes a 16-byte stack block, so the
/// second parameter is `// inferred:` from that call site.
///
/// # Original
/// - Ghidra: `FUN_80a90030` at `0x80A90030` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90030_FUN_80a90030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor running the attack.
/// * `scratch` - 20-byte query scratch buffer.
///
/// # Returns
/// `0xFFFFFFFF` when no participant exists, `1` on a target hit, else `0`.
///
/// # Side effects
/// Writes the scratch block only.
///
/// # Safety
/// The actor and the returned participant must be live.
///
/// # Confidence
/// high - every comparison and constant is explicit; only the dropped query
/// argument is inferred.
pub unsafe fn fire_piranha_ground_check_target_in_reach_80a90030(actor: usize, scratch: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let fpakkun = DaEnJimenFPakkun::at(actor);
    let other = call2(D_ACTOR_SEARCH_NEAR_PLAYER, actor as u32, scratch as u32) as usize;
    let other_body = DBaseActor::at(other as usize);
    if other == 0 {
        return 0xFFFF_FFFF;
    }
    if (other_body.pos().x() - body.pos().x()).abs() < read_f32(crate::platform::rel(DAT_80B2E988)) {
        let predicted = body.pos().y() + read_f32(crate::platform::rel(DAT_80B2E98C)) * body.center_offset().y();
        if fpakkun.direction() == 0 {
            if predicted <= other_body.pos().y() {
                return 1;
            }
        } else if other_body.pos().y() <= predicted {
            return 1;
        }
    }
    0
}

/// Steps the fireball aim angle one table entry toward the selected limit.
///
/// The facing byte `+0x348` is inverted when the direction word `+0x764` is
/// `1`. It indexes the two `i16` tables at `0x80B2E950` (limit) and
/// `0x80B2E954` (step): both are `+10012/-10012` and `+640/-640`. The step is
/// added to `+0x102`, then the angle is clamped to the limit once
/// `|limit| <= |angle|`.
///
/// `0x802DE514` is the integer absolute value.
///
/// # Original
/// - Ghidra: `FUN_80a90110` at `0x80A90110` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90110_FUN_80a90110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Returns
/// `true` when the angle reached (or passed) its limit this frame.
///
/// # Side effects
/// Writes the pitch angle at `+0x102`.
///
/// # Safety
/// The two module tables must be readable.
///
/// # Confidence
/// high - the table reads, index inversion, clamp and `abs` helper are
/// explicit.
pub unsafe fn fire_piranha_ground_step_angle_to_limit_80a90110(actor: usize) -> bool {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fpakkun = DaEnJimenFPakkun::at(actor);
    let mut index = act.facing() as usize;
    if fpakkun.direction() == 1 {
        index ^= 1;
    }
    let limit = read_i16(crate::platform::rel(ANGLE_LIMIT_TABLE) + index * 2);
    let step = read_i16(crate::platform::rel(ANGLE_STEP_TABLE) + index * 2);
    let stepped = body.angle().y().wrapping_add(step);
    body.angle().set_y((stepped) as i16);

    // observed: 0x802DE514 is the integer absolute value.
    let limit_abs = call1(ABS, limit as i32 as u32) as i32;
    let angle_abs = call1(ABS, body.angle().y() as i32 as u32) as i32;
    if limit_abs <= angle_abs {
        body.angle().set_y((limit) as i16);
    }
    limit_abs <= angle_abs
}

/// Enters the `daEnJimenFPakkun_c` wait state.
///
/// Stores the facing byte, arms the countdown at `+0x770` with `0x78` frames,
/// plays `fire_wait_up` with an `8.0` blend and switches to the `Wai...` state
/// descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a901b0` at `0x80A901B0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a901b0_FUN_80a901b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnJimenFPakkun_c` actor.
///
/// # Side effects
/// Writes `+0x348` and `+0x770`; binds one clip; switches state.
///
/// # Safety
/// The actor's holders and class vtable must be live.
///
/// # Confidence
/// high - the clip name, blend, timer and state descriptor are explicit.
pub unsafe fn fire_piranha_ground_enter_wait_state_80a901b0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let fpakkun = DaEnJimenFPakkun::at(actor);
    let facing = call2(D_EN_GET_PL_L_RFLAG, actor as u32, body.pos().addr) as u8;
    act.set_facing(facing);
    fpakkun.set_countdown(0x78);
    call4_f64(
        DA_EN_JIMEN_PAKKUN_BASE_SET_ANM,
        read_f32(crate::platform::rel(DAT_80B2E978)) as f64,
        actor as u32,
        crate::platform::rel(STR_80B500BC) as u32,
        0,
    );
    switch_state(actor, crate::platform::rel(STATE_80B73DF8));
}

/// Common state callback: forward to the engine and return the state object.
///
/// When the state is non-null it calls `0x8015F800(state, 0)` and, for a
/// positive mode, the optional `0x802B9280(state)`. This is the callback
/// registered by [`register_jimen_fpakkun_states`] and the same three-way
/// shape as the other state callbacks in this file.
///
/// # Original
/// - Ghidra: `FUN_80a909c0` at `0x80A909C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a909c0_FUN_80a909c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - `fState` record being entered or left.
/// * `mode` - positive values request the second engine callback.
///
/// # Returns
/// The same state pointer.
///
/// # Side effects
/// Two engine callbacks at most.
///
/// # Safety
/// `state` must be a live `fState` record when non-zero.
///
/// # Confidence
/// high - the guard, both calls and the return are explicit.
pub unsafe fn s_f_state_id_da_en_jimen_f_pakkun_destruct(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(S_STATE_ID_DT, state, 0);
        if mode > 0 {
            call1(DL, state);
        }
    }
    state
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a90ae0` at `0x80A90AE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90ae0_FUN_80a90ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_f_pakkun_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a90b10` at `0x80A90B10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a90b10_FUN_80a90b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_jimen_f_pakkun_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
