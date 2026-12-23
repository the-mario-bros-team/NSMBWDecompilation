//! `daEnIgaPuku_c`: 28 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Swim frame step: surface follow, dash and dive decision.
///
/// The model slot steps, the two base updates run, the position advances by the
/// elapsed-time delta and [`fn_80a828c0`] lifts the actor; a successful lift
/// clears `+0x5D4`, raises the water dash through [`fn_80a824c0`] and writes
/// `0.085` to `+0x11C`. The `+0x100` aim then steps by `0x180`. With `+0x5EC`
/// clear, mode byte `+0x5D5 == 0` tests the per-side speed gate and, when a
/// participant is within `112.0`, dives by switching to `0x80B735F8`; the other
/// mode switches to `0x80B735B8` once [`fn_80a82a90`] reports the boundary.
///
/// # Original
/// - Ghidra: `FUN_80a82d30` at `0x80A82D30` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82d30_FUN_80a82d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x100`, `+0x102`, `+0x11C`, `+0x5D4`; may switch
/// the state.
///
/// # Safety
/// Every holder, the participant query and the class vtable must be live.
///
/// # Confidence
/// medium - every constant and branch is literal; the per-side sign table
/// `0x8042C1A0` lives in `main.dol`, so its values are read at run time rather
/// than quoted.
pub unsafe fn da_en_iga_puku_execute_state_swim(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CD40, this as u32);

    let delta = platform::in_frame(crate::platform::rel(0x80A8_2880u32), || fn_80a82880(this)) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + delta);

    if platform::in_frame(crate::platform::rel(0x80A8_28C0u32), || fn_80a828c0(this)) != 0 {
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(0);
        platform::in_frame(crate::platform::rel(0x80A8_24C0u32), || fn_80a824c0(this));
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(0x80B2_E384))); // 0.085
    }

    platform::in_frame(crate::platform::rel(0x80A8_2A30u32), || fn_80a82a30(this, 0x180));

    if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5ec() == 0 {
        if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5d5() == 0 {
            let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            let gate = read_f32(crate::platform::rel(W108_SIDE_SPEEDS) + side * 4);
            let sign = platform::read_u8(W108_SIDE_SIGNS + side) as i8 as f32;
            if read_f32(crate::platform::rel(0x80B2_E3D0)) * gate.abs() < crate::game::layouts::DBaseActor::at(this as usize).speed().x() * sign { // 0.5
                let mut probe = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_E394)); 1]); // 0.0
                let participant = call2(FN_80064740, this as u32, probe.as_mut_ptr() as u32);
                if participant != 0 && probe[0].abs() < read_f32(crate::platform::rel(0x80B2_E3D4)) {
                    // 112.0
                    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y());
                    w108_switch_state(this, crate::platform::rel(W108_STATE_DIVE));
                }
            }
        } else if fn_80a82a90(this) != 0 {
            w108_switch_state(this, crate::platform::rel(W108_STATE_REVERSE));
        }
    }
}

/// Swim frame step that ends when the tilt limit is reached.
///
/// Same prefix as [`da_en_iga_puku_execute_state_swim`] - model step, two base updates, elapsed-time
/// advance, lift, dash, aim step `0x180` - but the tail only steps the tilt
/// through [`fn_80a82c20`] and switches to `0x80B73578` once the limit is
/// reached.
///
/// # Original
/// - Ghidra: `FUN_80a82f20` at `0x80A82F20` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82f20_FUN_80a82f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Same writes as [`da_en_iga_puku_execute_state_swim`] except the mode bytes; may switch the state.
///
/// # Safety
/// Every holder and the class vtable must be live.
///
/// # Confidence
/// high - the prefix is the literal call sequence and the tail is the single
/// tilt test.
pub unsafe fn da_en_iga_puku_execute_state_turn(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD90, this as u32);
    call1(FN_8006CD40, this as u32);

    let delta = platform::in_frame(crate::platform::rel(0x80A8_2880u32), || fn_80a82880(this)) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + delta);

    if platform::in_frame(crate::platform::rel(0x80A8_28C0u32), || fn_80a828c0(this)) != 0 {
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(0);
        platform::in_frame(crate::platform::rel(0x80A8_24C0u32), || fn_80a824c0(this));
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(0x80B2_E384))); // 0.085
    }

    platform::in_frame(crate::platform::rel(0x80A8_2A30u32), || fn_80a82a30(this, 0x180));

    if platform::in_frame(crate::platform::rel(0x80A8_2C20u32), || fn_80a82c20(this)) {
        w108_switch_state(this, crate::platform::rel(W108_STATE_SWIM));
    }
}

/// Jump entry of the `fugu` actor.
///
/// Arms the `0x1E` jump timer, clears the splash timer, binds the `jump` clip
/// with a `4.0` blend and installs the two velocity rates `-0.2` and `-2.0`.
///
/// # Original
/// - Ghidra: `FUN_80a82ff0` at `0x80A82FF0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82ff0_FUN_80a82ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5C4`, `+0x5E8`, `+0x114` and `+0x118`, and rebinds a clip.
///
/// # Safety
/// The animation holders must be live.
///
/// # Confidence
/// high - every constant and the clip name are literal.
pub unsafe fn da_en_iga_puku_initialize_state_jump_ready(this: usize) {
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5c4(0x1E);
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5e8(0);
    platform::in_frame(crate::platform::rel(0x80A8_2BB0u32), || fn_80a82bb0(
        read_f32(crate::platform::rel(0x80B2_E3E0)) as f64, // 4.0
        this,
        crate::platform::rel(W108_STR_JUMP) as u32,
        0,
    ));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B2_E3E4))); // -0.2
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E3E8))); // -2.0
}

/// Jump frame step: timer, clip reset and rise.
///
/// The splash timer `+0x5E8` counts down and rebinds the `jump` clip on its
/// last frame. The model step and two base updates run, the `+0x5C4` timer
/// counts down and switches to `0x80B73638` when it expires; otherwise the
/// `+0x118` rate is refreshed to `4.875` whenever it has caught up with
/// `+0xEC`, and the aim steps by `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80a83080` at `0x80A83080` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83080_FUN_80a83080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5E8`, `+0x5C4`, `+0x118`, `+0x100`; may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// high - every timer step, constant and switch is literal.
pub unsafe fn da_en_iga_puku_execute_state_jump_ready(this: usize) {
    if crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e8() > 0 {
        let timer = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e8() - 1;
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5e8(timer);
        if timer == 0 {
            platform::in_frame(crate::platform::rel(0x80A8_2BB0u32), || fn_80a82bb0(
                read_f32(crate::platform::rel(0x80B2_E3E0)) as f64, // 4.0
                this,
                crate::platform::rel(W108_STR_JUMP) as u32,
                0,
            ));
        }
    }

    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD40, this as u32);
    call1(FN_8006CE70, this as u32);

    let timer = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5c4() - 1;
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5c4(timer);
    if timer < 1 {
        w108_switch_state(this, crate::platform::rel(W108_STATE_RISE));
    } else {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() == crate::game::layouts::DBaseActor::at(this as usize).fall_speed_limit() {
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E3EC))); // 4.875
        }
        platform::in_frame(crate::platform::rel(0x80A8_2A30u32), || fn_80a82a30(this, 0x400));
    }
}

/// Dive and land frame step.
///
/// The model step and two base updates run, and the aim step is `0x60` below
/// `1.5` of vertical speed and `0x200` above it. Sub-state `+0x360 == 1` turns
/// a downward move over the target into the dive: `+0x114` becomes `-0.253125`,
/// `+0xEC` is damped by `0.95`, `+0x118` is cleared and the sub-state becomes
/// `2`. Sub-state `2` ends the dive below `0.1` of speed by setting the mode
/// bytes `+0x5D4 = 1`, `+0x5D5 = 2`, binding the `swim` clip with a `6.0`
/// blend and switching to `0x80B73578`.
///
/// # Original
/// - Ghidra: `FUN_80a83200` at `0x80A83200` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83200_FUN_80a83200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x100`, `+0x114`, `+0x118`, `+0x360`, `+0x5D4`, `+0x5D5`;
/// rebinds a clip and may switch the state.
///
/// # Safety
/// The animation holder and the class vtable must be live.
///
/// # Confidence
/// medium - every branch and constant is literal; the sub-state numbering is
/// inferred from the two comparisons.
pub unsafe fn da_en_iga_puku_execute_state_jump(this: usize) {
    invoke_slot(this + 0x544, 0x1C);
    call1(FN_8006CD40, this as u32);
    call1(FN_8006CE70, this as u32);

    if !(crate::game::layouts::DBaseActor::at(this as usize).speed().y() > read_f32(crate::platform::rel(0x80B2_E3CC))) {
        // 1.5
        platform::in_frame(crate::platform::rel(0x80A8_2A30u32), || fn_80a82a30(this, 0x60));
    } else {
        platform::in_frame(crate::platform::rel(0x80A8_2A30u32), || fn_80a82a30(this, 0x200));
    }

    if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(0x80B2_E394))
            && crate::game::layouts::DBaseActor::at(this as usize).pos().y() < crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0()
        {
            let damped = crate::game::layouts::DBaseActor::at(this as usize).speed().y() * read_f32(crate::platform::rel(0x80B2_E400)); // 0.95
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(0x80B2_E3FC))); // -0.253125
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(damped);
            crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(read_f32(crate::platform::rel(0x80B2_E394))); // 0.0
            crate::game::layouts::DActor::at(this as usize).set_action_state((2) as u32);
        }
    } else if (crate::game::layouts::DActor::at(this as usize).action_state() as i32) == 2
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y().abs() < read_f32(crate::platform::rel(0x80B2_E404))
    {
        // 0.1
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d4(1);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B2_E394))); // 0.0
        crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_5d5(2);
        platform::in_frame(crate::platform::rel(0x80A8_2BB0u32), || fn_80a82bb0(
            read_f32(crate::platform::rel(0x80B2_E408)) as f64, // 6.0
            this,
            crate::platform::rel(W108_STR_SWIM) as u32,
            0,
        ));
        w108_switch_state(this, crate::platform::rel(W108_STATE_SWIM));
    }
}


/// Allocates and constructs the `0x848`-byte `fugu` actor.
///
/// `0x801628C0(0x848)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B4DD10` at `+0x60`, then the embedded holders: the model-holder
/// context at `+0x524` (`0x80069020`, `+0x540` cleared), the owner object at
/// `+0x544` (`0x80169CD0`), the animation holder at `+0x584` (`0x80168D10`,
/// vtable `0x80B330E0`), and two more `0x80329958` holders at `+0x5F0` and
/// `+0x718`, each followed by its `0x804`/`0x114`-byte payload block.
///
/// # Original
/// - Ghidra: `FUN_80a81d90` at `0x80A81D90` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a81d90_FUN_80a81d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r29` before the
///   epilogue is the return of the freshly allocated object.
///
/// # Returns
/// The constructed object (`r3` at the epilogue), or `0` when the allocation
/// fails.
///
/// # Side effects
/// Allocates `0x848` bytes and initialises three holders, two payload blocks
/// and eleven scalar fields.
///
/// # Safety
/// The allocator and every holder initialiser must be callable on fresh
/// memory.
///
/// # Confidence
/// high - every size, vtable, offset and store value is literal.
pub unsafe fn da_en_iga_puku_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x848) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W108_VT_80B4DD10));

        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(W77_VT_80B330E0));
        platform::write_u8(actor + 0x5D4, 0);
        platform::write_u8(actor + 0x5D5, 0);
        platform::write_u8(actor + 0x5D6, 0);
        platform::write_u32(actor + 0x5EC, 0);

        call1(FN_802D7AA0, (actor + 0x5F0) as u32);
        platform::write_u32(actor + 0x5F0, W106_VT_80329958);
        platform::write_u32(actor + 0x704, 0);
        platform::write_u32(actor + 0x708, 0);
        platform::write_u8(actor + 0x70C, 0);
        platform::write_u8(actor + 0x70D, 0);
        platform::write_u32(actor + 0x710, 0);
        platform::write_u32(actor + 0x714, 0);

        call1(FN_802D7AA0, (actor + 0x718) as u32);
        platform::write_u32(actor + 0x718, W106_VT_80329958);
        platform::write_u32(actor + 0x82C, 0);
        platform::write_u32(actor + 0x830, 0);
        platform::write_u8(actor + 0x834, 0);
        platform::write_u8(actor + 0x835, 0);
        platform::write_u32(actor + 0x838, 0);
        platform::write_u32(actor + 0x83C, 0);
    }
    actor
}

/// Binds the `g3d/fugu.brres` model and its `swim` clip.
///
/// The holder context at `+0x524` is reset with a length of `0x20`, the model
/// is loaded into `+0x540`, the `fugu` node is bound to the model record at
/// `+0x544`, and the `swim` clip is bound to the animation holder at `+0x584`
/// with the node/clip pair as the contiguous `local_24`/`local_28` argument.
///
/// # Original
/// - Ghidra: `FUN_80a82010` at `0x80A82010` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82010_FUN_80a82010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Loads assets, fills `+0x540`/`+0x544` and binds `+0x584`.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the role of the
/// `0x80377C48` word is not established and the node/clip pair is passed as the
/// export prints it.
pub unsafe fn fn_80a82010(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W108_DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(W108_DAT_8042A038) + 4,
        crate::platform::rel(W108_STR_MODEL) as u32,
        crate::platform::rel(W108_STR_ARCHIVE) as u32,
    );
    crate::game::layouts::DaEnIgaPuku::at(this as usize).set_unk_540(model);

    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(W108_STR_MODEL) as u32);
    let mut node_slot = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        node_slot.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x544) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W108_STR_SWIM) as u32);
    // observed: clip at r1+8, node at r1+0xC; r4 = &node, r5 = &clip,
    // r6 = this+0x524, r7 = 0.
    let mut pair = crate::platform::GuestLocal::at_frame(8, [clip, node]);
    let at = pair.as_mut_ptr() as u32;
    call5(
        FN_801650D0,
        (this + 0x584) as u32,
        at + 4,
        at,
        (this + 0x524) as u32,
        0,
    );
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Spawn gate of the `fugu` actor.
///
/// When the collision-type query `0x800964A0` reports no type, the three
/// caller words are handed to the base collision response `0x80095C80`.
///
/// # Original
/// - Ghidra: `FUN_80a82300` at `0x80A82300` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82300_FUN_80a82300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first`, `second`, `third` - the three words forwarded unchanged.
///
/// # Side effects
/// Possibly one collision-response call; no local writes.
///
/// # Safety
/// The three words must be valid for `0x80095C80`.
///
/// # Confidence
/// high - the guard and the forwarded call are literal.
pub unsafe fn fn_80a82300(first: u32, second: u32, third: u32) {
    if crate::platform::call4(FN_800964A0, first, second, third, 1) == 0 {
        call3(FN_80095C80, first, second, third);
    }
}

/// Copies node 6 of the model record into the 28-byte transform at `+0x5C8`.
///
/// # Original
/// - Ghidra: `FUN_80a82470` at `0x80A82470` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82470_FUN_80a82470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Writes `+0x5C8..+0x5E4`, the node position reused by
/// [`fn_80a824c0`] and [`fn_80a825f0`].
///
/// # Safety
/// The model record at `+0x544` must be live.
///
/// # Confidence
/// high - the node index, the 13-word buffer and both calls are literal.
pub unsafe fn fn_80a82470(this: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        FN_80168180,
        (this + 0x544) as u32,
        6,
        matrix.as_mut_ptr() as u32,
    );
    call2(FN_8016F130, matrix.as_mut_ptr() as u32, (this + 0x5C8) as u32);
}

/// Raises the water-dash effect pair and its sound.
///
/// Both effect emitters (`+0x5F0` and `+0x718`) receive the point
/// `(+0x5C8, +0x5E0, 6500.0)` and their `Wm_en_cmnwaterdash` /
/// `Wm_en_cmnwater02` names. Sound `0x1DF` is requested at the actor position
/// with volume `10.0 * |+0xE8|`, and every sixteenth global frame the stage
/// effect kind `0x1B` is requested at the same point.
///
/// # Original
/// - Ghidra: `FUN_80a824c0` at `0x80A824C0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a824c0_FUN_80a824c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Side effects
/// Two effect emissions, one sound request, one conditional stage effect.
///
/// # Safety
/// Both emitters and the sound manager must be live.
///
/// # Confidence
/// medium - every offset, name and constant is literal; the third sound
/// argument is the actor's own first word as printed, and the gate word
/// `0x8042A200` is only known to be a global.
pub unsafe fn fn_80a824c0(this: usize) {
    let x = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5c8();
    let y = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0();
    let mut point = crate::platform::GuestLocal::new( [
        x.to_bits(),
        y.to_bits(),
        read_f32(crate::platform::rel(0x80B2_E3A8)).to_bits(), // 6500.0
    ]);

    let emitter_a = (this + 0x5F0) as u32;
    let slot_a = platform::read_u32(crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5f0() as usize + 0xA0) as usize;
    call6(
        slot_a,
        emitter_a,
        crate::platform::rel(W108_STR_WATERDASH) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );
    let emitter_b = (this + 0x718) as u32;
    let slot_b = platform::read_u32(crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_718() as usize + 0xA0) as usize;
    call6(
        slot_b,
        emitter_b,
        crate::platform::rel(W108_STR_WATER) as u32,
        0,
        point.as_mut_ptr() as u32,
        0,
        0,
    );

    let volume = (read_f32(crate::platform::rel(0x80B2_E3AC)) * crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs()) as i32; // 10.0
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call6(
        W108_FN_80198870,
        platform::read_u32(0x8042_9D5C),
        0x1DF,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        volume as i16 as u32,
        0,
    );

    if platform::read_u32(W108_DAT_8042A200) & 0xF == 0 {
        call4_f64x2(
            W108_FN_80078410,
            x as f64,
            y as f64,
            platform::read_u32(W108_DAT_80429DD0),
            0x1B,
        );
    }
}

/// Height-band state predicate of the `fugu` actor.
///
/// While the `+0x390` flag is clear, the current state is compared with
/// `0x80B735F8` and `0x80B73638` through the owner's `+0x14` slot; a state that
/// matches neither returns `0` immediately. Otherwise the band
/// `+0x5E0..+0x5E4` decides: the actor returns `2` when it is below the band and
/// `1` when it is above it.
///
/// # Original
/// - Ghidra: `FUN_80a825f0` at `0x80A825F0` (252 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a825f0_FUN_80a825f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `2` below the band, `1` above it, `0` inside it or in an unrelated state.
///
/// # Side effects
/// Two state comparisons; no writes.
///
/// # Safety
/// The owner at `+0x394` and its state object must be live.
///
/// # Confidence
/// medium - the comparisons and the band are literal; the two BSS descriptors
/// are only known from the switches that install them.
pub unsafe fn fn_80a825f0(this: usize) -> u32 {
    if platform::read_u8(this + 0x390) == 0 {
        let state = invoke_slot(this + 0x394, 0x28) as usize;
        let slot = platform::read_u32(platform::read_u32(state) as usize + 0x14) as usize;
        // observed 0x80A82644: `bc 4,2` skips the RISE query when DIVE matched;
        // 0x80A82680 `bc 12,2` returns 0 only when RISE did not match either.
        if call2(slot, state as u32, crate::platform::rel(W108_STATE_DIVE) as u32) == 0 {
            let other = invoke_slot(this + 0x394, 0x28) as usize;
            let slot = platform::read_u32(platform::read_u32(other) as usize + 0x14) as usize;
            if call2(slot, other as u32, crate::platform::rel(W108_STATE_RISE) as u32) == 0 {
                return 0;
            }
        }
    }

    if crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y() <= crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e4()
        && crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0() < crate::game::layouts::DBaseActor::at(this as usize).pos().y()
    {
        return 2;
    }
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() < crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0()
        && crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e4() <= crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y()
    {
        return 1;
    }
    0
}

/// Splash selector of the `fugu` actor.
///
/// The water-dash sound entry `0x800929F0` is asked for the point
/// `(+0xAC, +0x5E0, 6016.0)` with volume `+0x38F << 16` and a `1.3` parameter
/// triple. Then, when `+0x390` is clear, mode `1` raises sound `0x1DE` and
/// stage effect `4`, mode `2` sound `0x1DD` and effect `5`; a set `+0x390`
/// raises sound `0x282` instead.
///
/// # Original
/// - Ghidra: `FUN_80a826f0` at `0x80A826F0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a826f0_FUN_80a826f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
/// * `mode` - `1` or `2` for the two splash kinds.
///
/// # Side effects
/// One sound entry, one sound request and one stage effect.
///
/// # Safety
/// The sound manager and the stage effect manager must be live.
///
/// # Confidence
/// medium - every id, point and constant is literal; the two callees have no
/// export row, so their roles are inferred from the argument shapes.
pub unsafe fn fn_80a826f0(this: usize, mode: i32) {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0();
    let mut point = crate::platform::GuestLocal::new( [x, y, read_f32(crate::platform::rel(0x80B2_E3B0))]); // 6016.0
    let mut params = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_E3B4)); 3]); // 1.3
    call5(
        W108_FN_800929F0,
        platform::read_u32(W108_DAT_80429EE8),
        point.as_mut_ptr() as u32,
        (crate::game::layouts::DActor::at(this as usize).layer() as u32) << 16,
        0xFFFF_FFFF,
        params.as_mut_ptr() as u32,
    );

    if platform::read_u8(this + 0x390) == 0 {
        let sound = match mode {
            1 => 0x1DE,
            2 => 0x1DD,
            _ => return,
        };
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(
            FN_80197F00,
            platform::read_u32(0x8042_9D5C),
            sound,
            position.as_mut_ptr() as u32,
            0,
        );
        let effect = if mode == 1 { 4 } else { 5 };
        call4_f64x2(
            W108_FN_80078410,
            x as f64,
            y as f64,
            platform::read_u32(W108_DAT_80429DD0),
            effect,
        );
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(
            FN_80197F00,
            platform::read_u32(0x8042_9D5C),
            0x282,
            position.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Tests the actor x against the world-map reference window.
///
/// The window is `[+0x38, +0x38 + +0x40]` of the object at `0x80429E00`.
///
/// # Original
/// - Ghidra: `FUN_80a82840` at `0x80A82840` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82840_FUN_80a82840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `1` inside the window, `0` outside.
///
/// # Side effects
/// None.
///
/// # Safety
/// The reference object must be live.
///
/// # Confidence
/// high - both comparisons and the window offsets are literal.
pub unsafe fn fn_80a82840(this: usize) -> u32 {
    let reference = platform::read_u32(W108_SCENE_REFERENCE) as usize;
    let left = read_f32(reference + 0x38);
    let right = left + read_f32(reference + 0x40);
    if left <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() && crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= right {
        1
    } else {
        0
    }
}

/// Elapsed time since the `+0x5DC` reference stamp.
///
/// # Original
/// - Ghidra: `FUN_80a82880` at `0x80A82880` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82880_FUN_80a82880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The current time (`0x800B30C0`) minus `+0x5DC`, rounded through `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x800B30C0` must be callable.
///
/// # Confidence
/// high - the subtraction and the `f32` rounding are literal.
pub unsafe fn fn_80a82880(this: usize) -> f64 {
    let now = call0_ret_f64(FN_800B30C0);
    ((now - crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5dc() as f64) as f32) as f64
}

/// Advances the rise scalars that lift the actor out of the water.
///
/// `0x8015F470(1.0, 0.05, +0x5D8)` steps the scalar, then
/// `0x8015F470(+0x5E0 - 3.0, +0x5D8, +0xB0)` pulls the actor towards the
/// target height. The second call's result is returned even though the export
/// types the function `void`: both callers branch on it.
///
/// # Original
/// - Ghidra: `FUN_80a828c0` at `0x80A828C0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a828c0_FUN_80a828c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The arrival flag of the second `0x8015F470` call.
///
/// # Side effects
/// Writes `+0x5D8` and `+0xB0`.
///
/// # Safety
/// Both slots must be valid.
///
/// # Confidence
/// medium - the two calls and the constants are literal; the return type is
/// inferred from [`da_en_iga_puku_execute_state_swim`], which tests the result.
pub unsafe fn fn_80a828c0(this: usize) -> u32 {
    call3_f64_f64(
        FN_8015F470,
        read_f32(crate::platform::rel(0x80B2_E390)) as f64, // 1.0
        read_f32(crate::platform::rel(0x80B2_E3B8)) as f64, // 0.05
        (this + 0x5D8) as u32,
    );
    call3_f64_f64(
        FN_8015F470,
        (crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5e0() - read_f32(crate::platform::rel(0x80B2_E3A0))) as f64, // 3.0
        crate::game::layouts::DaEnIgaPuku::at(this as usize).unk_5d8() as f64,
        (this + 0xB0) as u32,
    )
}

/// Builds the `0x11103` effect record at the actor position.
///
/// The 15-word block starts with the packed id `0x00011103`, then the position
/// with `28.0` subtracted from y, the `0.9` triple and eight zero words. It is
/// spawned through `0x800B8700` on the `+0x484` container and registered with
/// the callback `0x80A0B5A0` for `0x3C` frames.
///
/// # Original
/// - Ghidra: `FUN_80a82920` at `0x80A82920` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82920_FUN_80a82920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The spawned object word from `0x800B8700`.
///
/// # Side effects
/// Allocates one effect record and registers its scrolling callback.
///
/// # Safety
/// The effect container at `+0x484` must be live.
///
/// # Confidence
/// medium - the block layout and the constants are literal; the packed id and
/// the two callees are named only by their call shape.
pub unsafe fn fn_80a82920(this: usize) -> u32 {
    let mut block = crate::platform::GuestLocal::new( [0u32; 15]);
    block[0] = 0x0001_1103;
    block[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    block[2] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(crate::platform::rel(0x80B2_E3BC))).to_bits(); // 28.0
    block[3] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    block[4] = read_f32(crate::platform::rel(0x80B2_E3C0)).to_bits(); // 0.9
    block[5] = block[4];
    block[6] = block[4];

    let spawned = call3(
        FN_800B8700,
        (this + 0x484) as u32,
        block.as_mut_ptr() as u32,
        1,
    );
    call4(
        FN_802DCA98,
        block.as_mut_ptr() as u32,
        crate::platform::rel(FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    spawned
}

/// Aims the `+0x100` angle at the current velocity.
///
/// `0x801611C0(-+0xEC, |+0xE8|)` gives the angle of the horizontal velocity in
/// 1/65536 turns; `0x8015F4F0` then steps `+0x100` towards it by `step`.
///
/// # Original
/// - Ghidra: `FUN_80a82a30` at `0x80A82A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82a30_FUN_80a82a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
/// * `step` - the per-frame angle step in 1/65536 turns.
///
/// # Side effects
/// May write `+0x100`.
///
/// # Safety
/// Both velocity slots must be readable.
///
/// # Confidence
/// high - the two calls, the negation and the step are literal.
pub unsafe fn fn_80a82a30(this: usize, step: u32) {
    let angle = call2_f64_f64(
        FN_801611C0,
        -(crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64),
        crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() as f64,
    ) as u16 as i16;
    call3(
        FN_8015F4F0,
        (this + 0x100) as u32,
        (angle as i32) as u32,
        step,
    );
}

/// Tests whether the actor has left the reference window on its side.
///
/// Side `0` (facing right) tests `right edge - 96.0 <= x`; side `1` tests
/// `x <= left edge + 96.0`.
///
/// # Original
/// - Ghidra: `FUN_80a82a90` at `0x80A82A90` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82a90_FUN_80a82a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `1` when the actor is outside the window, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The reference object must be live.
///
/// # Confidence
/// high - both branches and the `96.0` margin are literal.
pub unsafe fn fn_80a82a90(this: usize) -> u32 {
    let reference = platform::read_u32(W108_SCENE_REFERENCE) as usize;
    let left = read_f32(reference + 0x38);
    let right = left + read_f32(reference + 0x40);
    let margin = read_f32(crate::platform::rel(0x80B2_E380)); // 96.0
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        if right - margin <= crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
            return 1;
        }
    } else if crate::game::layouts::DBaseActor::at(this as usize).pos().x() <= left + margin {
        return 1;
    }
    0
}

/// Probes down for ground in up to 100 steps of `16.0`.
///
/// The probe `0x80075270(x, y, +0x38F, out)` is retried from successively
/// lower y values until it reports a hit or the 100-step budget is spent; the
/// first output value is returned. The export keeps discarded `GQR` blocks
/// around the loop, but they lie outside the control flow.
///
/// # Original
/// - Ghidra: `FUN_80a82b00` at `0x80A82B00` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82b00_FUN_80a82b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// The probe output at the hit height, or the last sampled value.
///
/// # Side effects
/// Up to 100 probe calls; writes only the local output slot.
///
/// # Safety
/// The probe must accept the actor's position.
///
/// # Confidence
/// medium - the loop, the step and the limit are literal; the removed
/// unreachable blocks in the export are `GQR` conversion noise.
pub unsafe fn fn_80a82b00(this: usize) -> f64 {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() as f64;
    let mut y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let mut out = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(0x80B2_E394)); 1]); // 0.0
    let step = read_f32(crate::platform::rel(0x80B2_E3C4)); // 16.0
    let mut attempt = 0;
    loop {
        let probe_y = y as f64;
        if call4_f64x2(
            FN_80075270,
            x,
            probe_y,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            out.as_mut_ptr() as u32,
        ) != 0
        {
            break;
        }
        attempt += 1;
        y = (probe_y - step as f64) as f32;
        if attempt >= 100 {
            break;
        }
    }
    out[0] as f64
}

/// Rebinds one clip on the `+0x584` animation holder.
///
/// The clip is looked up on the model at `+0x540`, attached to the model
/// record at `+0x544` with `mode`, and the blend `blend` is applied.
///
/// # Original
/// - Ghidra: `FUN_80a82bb0` at `0x80A82BB0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82bb0_FUN_80a82bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `blend` - the `f64` blend passed to `0x80169F80`.
/// * `this` - the `fugu` actor.
/// * `name` - the clip string (`swim` or `jump`). `// inferred:` the export
///   prints the lookup `0x8023A0B0` with one argument here, but the same
///   callee takes the clip name in [`fn_80a82010`] and this parameter has no
///   other use, so it is restored as the lookup name.
/// * `mode` - the fourth argument of `0x801651F0`.
///
/// # Side effects
/// Rebinds `+0x584` and `+0x544`.
///
/// # Safety
/// The model holders must be live and `name` a NUL-terminated string.
///
/// # Confidence
/// medium - the three calls and the attach order are literal; only the dropped
/// lookup argument is inferred from the sibling call site.
pub unsafe fn fn_80a82bb0(blend: f64, this: usize, name: u32, mode: u32) {
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, name);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip_slot.as_mut_ptr() as u32,
        mode,
    );
    call3_f64(
        FN_80169F80,
        blend,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
}

/// Steps the `+0x102` tilt towards its per-side limit.
///
/// The per-side step from `0x80B2E3C8` (`+768`/`-768`) is added to the tilt and
/// the absolute values of the tilt and of the per-side limit from
/// `0x80B2E370` (`9102`/`-9102`) are compared. Once the tilt has reached the
/// limit it is clamped and `true` is returned.
///
/// # Original
/// - Ghidra: `FUN_80a82c20` at `0x80A82C20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a82c20_FUN_80a82c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `fugu` actor.
///
/// # Returns
/// `true` when the tilt has reached the limit.
///
/// # Side effects
/// Writes `+0x102`.
///
/// # Safety
/// The side byte `+0x348` must be `0` or `1`.
///
/// # Confidence
/// high - both tables, the clamp and the integer absolute value are literal.
pub unsafe fn fn_80a82c20(this: usize) -> bool {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize * 2;
    let limit = read_i16(crate::platform::rel(W108_TILT_LIMITS) + side);
    let step = read_i16(crate::platform::rel(W108_TILT_STEPS) + side);
    let tilt = crate::game::layouts::DBaseActor::at(this as usize).angle().y().wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((tilt as u16) as i16);

    let reached = call1(FN_802DE514, limit as i32 as u32) <= call1(FN_802DE514, tilt as i32 as u32);
    if reached {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((limit as u16) as i16);
    }
    reached
}

/// First state-descriptor callback: clears the record and, for a positive mode,
/// releases it.
///
/// # Original
/// - Ghidra: `FUN_80a83a30` at `0x80A83A30` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83a30_FUN_80a83a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state object, may be zero.
/// - `mode`: `-1` on registration, positive when the state is removed.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `mode > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be a constructed state object or zero.
///
/// # Confidence
/// high - the guard, both calls and the return are literal; the shape is the
/// same as [`state_init_or_teardown`].
pub unsafe fn s_f_state_virtual_id_da_en_iga_puku_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second state-descriptor callback, byte-for-byte the shape of
/// [`s_f_state_virtual_id_da_en_iga_puku_destruct`] with one extra guard word.
///
/// # Original
/// - Ghidra: `FUN_80a83a90` at `0x80A83A90` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83a90_FUN_80a83a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the state object, may be zero.
/// - `mode`: `-1` on registration, positive when the state is removed.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `mode > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be a constructed state object or zero.
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_en_iga_puku_destruct`] apart from the duplicated mode test.
pub unsafe fn fn_80a83a90(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Producer of the class's `DieFumi` descriptor word `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a83af0` at `0x80A83AF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83af0_FUN_80a83af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the two `lis`/`addi` instructions are the whole body.
pub unsafe fn fn_80a83af0() -> u32 {
    W128_DAT_80357BF4
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the sixth owner. This is the same
/// algorithm as [`s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id`]; the raw code shows the slot is entered with
/// `r3 = *(object + 0x30)`.
///
/// # Original
/// - Ghidra: `FUN_80a83be0` at `0x80A83BE0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83be0_FUN_80a83be0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the result of the
/// recursive walk.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; what the `+0xC` slot
/// means is not printed by the export.
pub unsafe fn fn_80a83be0(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A8_3BE0u32), || fn_80a83be0(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_crasher_is_same_name`]: `0x802E1C40` searches for
/// `0x3A` (`:`) in each string, and the two suffixes are then compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a83cc0` at `0x80A83CC0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83cc0_FUN_80a83cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// high - the two `strchr` calls, the `+1` adjustment and the `strcmp` are
/// literal.
pub unsafe fn s_f_state_id_da_en_iga_puku_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(FN_802E1C40, own as u32, 0x3A);

    call2(FN_802E1AB4, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the `0xE68`-byte actor's skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a83d80` at `0x80A83D80` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83d80_FUN_80a83d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - the reshuffle is literal; the target and the words' roles are not
/// established. `interface_call` models the hidden `r12` this-adjust pointer.
pub unsafe fn s_f_state_id_da_en_iga_puku_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, byte-identical to [`s_f_state_id_da_en_iga_puku_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a83db0` at `0x80A83DB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83db0_FUN_80a83db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_iga_puku_execute_state`].
pub unsafe fn s_f_state_id_da_en_iga_puku_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
