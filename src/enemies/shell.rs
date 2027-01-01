//! Module doc for the togezo shell enemy (daEnShell_c), which is a dEn_c-based actor.
//! The class holds a frame heap, a BRRES archive, a model record, a clip animation and a texture-pattern animation.
//! States: run (da_en_shell_initialize_state_carry enter, da_en_shell_finalize_state_slide leave), hold (da_en_shell_block_hit_init), grab (da_en_shell_hit_callback_spin and da_en_shell_hit_callback_yoshi_hip_attk), padded-box test (da_en_shell_cull_check_shell), impact (da_en_shell_set_death_info_hasami), death info (da_en_shell_set_death_info_carry_bg_in).
//! Per-frame updates are da_en_shell_execute_state_wakeup, da_en_shell_execute_state_wakeup_turn and da_en_shell_execute_state_die_fall; the destructor is da_en_shell_destruct.
//! Start with da_en_shell_destruct and da_en_shell_create_shell to see how the model and animations are owned and built.

#![allow(unused_imports)]

use crate::game::layouts::{AgShellCullRecord, AgShellFound, AgShellHitArg, AgShellManager, DActor, DActorMultiState, DBaseActor, DEn, DaEnShell, DaPlBase, ShellBounds, ShellNode, ShellOther, ShellParam2, ShellSource};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{GAME_HEAP, D_ACTOR_CHANGE_POS_ANGLE, D_ACTOR_SET_SOFT_LIGHT_ENEMY, D_HEAP_ALLOCATOR_CREATE_FRM_HEAP, D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, D_AUDIO_CVT_SND_OBJCT_POS, D_RES_GET_RES, S_STATE_ID_DT, ANM_CHR_CREATE, MDL_CREATE, SCN_LEAF_SET_SCALE, SCN_LEAF_SET_LOCAL_MTX, SCN_LEAF_CALC, M_MTX_XROT_M, M_MTX_YROT_M, M_MTX_ZROT_M, RES_FILE_GET_RES_MDL, RES_FILE_GET_RES_ANM_CHR, D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN, D_BASE_ACTOR_GET_CENTER_POS, D_EN_POS_MOVE, ANM_TEX_PAT_CREATE, ANM_TEX_PAT_SET_ANM, ANM_TEX_PAT_SET_FRAME, PSMTX_CONCAT, PSMTX_TRANS, RES_FILE_GET_RES_ANM_TEX_PAT, DL, STRCMP, STRRCHR, D_BASE_ACTOR_CALC_SPEED_Y, D_BC_SET, DA_PY_MNG_GET_PLAYER, MDL_DT, LEVEL_EFFECT_CLEANUP, EFFECT_DT, FANM_DT, D_HEAP_ALLOCATOR_DT, D_EN_DT, F_BASE_DL};
use crate::ui::hud::*;
use super::common_ag::*;


// ===========================================================================
// Base destructor
// ===========================================================================

/// Tears down a shell scene: detaches it from any actor that owns it, releases the heap, the model
/// and the two animations, runs the base release, and frees the object when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80038080` at `0x80038080` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80038080_FUN_80038080.c`
///
/// # Arguments
/// - `this`: the scene; may be null.
/// - `flag`: signed free request forwarded to the base release; the object is
///   freed only when it is `> 0`.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Rewrites `+0x60` and `+0x650`, detaches the scene from up to four actors,
/// releases four model records and the base scene, and optionally frees.
///
/// # Safety
/// `this` must be null or a live `togezo` scene whose members are the ones the
/// constructor at `0x80037EF0` built.
///
/// # Confidence
/// high - every offset, the loop bound `4`, both re-vtables, the four release
/// calls with their flags (`-1`, `0`, `-1`, `-1`), the base release and the
/// signed `0 < flag` test are literal. The member roles come from the
/// constructor's stores and from the exports of the four release callees.
///
/// observed: the two `addic.` tests on `this + 0x650` and `this + 0x588` are
/// "pointer non-null" tests emitted as a record-form add of zero; both are
/// preserved literally even though the first is trivially true when `this` is
/// non-null.
pub unsafe fn da_en_shell_destruct(this: usize, flag: i32) -> usize {
    let shell = DaEnShell::at(this);
    if this != 0 {
        platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, p32(VT_TOGEZO_80305950_D));

        // observed: do/while `i < 4`; the wrapper `0x8005F900` forwards to
        // `0x80162D00((&DAT_80354E10)[i])`, so its answer is the actor pointer
        // (or null) that this scene may be attached to.
        let mut index = 0u32;
        while index < 4 {
            let actor = platform::call1(DA_PY_MNG_GET_PLAYER, index);
            let rec_actor = AgShellManager::at(actor as usize);
            if actor != 0 {
                let owner = platform::call1(
                    FN_80162D00_A,
                    rec_actor.unk_2a78(),
                ) as usize;
                if owner == this {
                    platform::call2(FN_8012E510_D, actor, p32(this));
                }
            }
            index += 1;
        }

        if this + 0x650 != 0 {
            shell.set_unk_650(p32(DAT_80329958));
            platform::call1(LEVEL_EFFECT_CLEANUP, p32(this + 0x650));
            if this + 0x650 != 0 {
                platform::call2(EFFECT_DT, p32(this + 0x650), 0);
            }
        }

        platform::call2(FN_80166A70_D, p32(shell.tex_pat_addr() as usize), 0xFFFF_FFFF);
        if shell.anim_addr() as usize != 0 {
            platform::call2(FANM_DT, p32(shell.anim_addr() as usize), 0);
        }
        platform::call2(MDL_DT, p32(shell.model_addr() as usize), 0xFFFF_FFFF);
        platform::call2(D_HEAP_ALLOCATOR_DT, p32(shell.heap_addr() as usize), 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(D_EN_DT, p32(this), 0);
        }
        if flag > 0 {
            platform::call1(F_BASE_DL, p32(this));
        }
    }
    this
}

// ===========================================================================
// Model builder
// ===========================================================================

/// Builds the shell model from its archive, applies the "revival_shell" animation for the two
/// revival classes, and optionally starts a second texture-pattern animation at the given rate.
///
/// # Original
/// - Ghidra: `FUN_800381b0` at `0x800381B0` (420 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800381b0_FUN_800381b0.c`
///
/// # Arguments
/// - `this`: the scene; buffer `+0x528`, archive `+0x544`, model record
///   `+0x548`, first animation `+0x588`, second animation `+0x5C0`/`+0x5C4`,
///   class id `+0x08`.
/// - `archive_name`: `r4`, the archive-local object name (`"togezo"`).
/// - `archive_path`: `r5`, the BRRES path (`"g3d/togezo.brres"`).
/// - `model_name`: `r6`, the model resolved inside the archive
///   (`"togezo_shell"`).
/// - `clip_name`: `r7`, the optional second animation name; `0` skips step 6.
/// - `rate`: `f1`, the playback rate written by `0x80166EF0` (`0.0f` at the
///   known call site).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, fills the four model/animation records and,
/// when requested, writes the second animation's rate/track.
///
/// # Safety
/// `+0x528` must be cleared writable storage, the archive root at
/// `SDA_BASE - 0x5648` must be loaded, `+0x548` must carry the record vtable
/// whose `+0x18` slot accepts a record pointer, and `archive_name`,
/// `archive_path` and `model_name` must point at NUL-terminated names.
///
/// # Confidence
/// medium - every load, offset, immediate, flag (`0x23`/`1`/`0`, `0`/`1`) and
/// call argument is literal, and the five arguments are confirmed from the
/// call site at `0x8003DBF0..0x8003DC08`; the roles of the archive/model/clip
/// lookups are inferred from their call shapes and from the `togezo` strings
/// the caller passes, not from recovered types.
///
/// observed: the class-id test is `(u16)(*(u16 *)(this + 8) - 0x36) < 2`,
/// emitted as `addis`/`addi -0x36`/`rlwinm`/`cmplwi 1`; it is written with a
/// wrapping subtraction so the `0x36`/`0x37` pair is exact.
pub unsafe fn da_en_shell_create_shell(
    this: usize,
    archive_name: u32,
    archive_path: u32,
    model_name: u32,
    clip_name: u32,
    rate: f32,
) {
    let shell = DaEnShell::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(shell.heap_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP as usize),
        0,
        0x20,
    );

    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        archive_name,
        archive_path,
    );
    shell.set_archive(archive);

    let model = platform::call2(RES_FILE_GET_RES_MDL, p32(this + 0x544), model_name);
    let mut model_word = GuestLocal::new([model]);
    platform::call6(
        MDL_CREATE,
        p32(shell.model_addr() as usize),
        p32(model_word.as_mut_ptr() as usize),
        p32(shell.heap_addr() as usize),
        0x23,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(shell.model_addr() as usize));

    if platform::read_u16(this + crate::game::layouts::FBase::OFFSET_PROFILE_NAME).wrapping_sub(0x36) < 2 {
        let mut clip = GuestLocal::new([platform::call2(
            RES_FILE_GET_RES_ANM_CHR,
            p32(this + 0x544),
            p32(S_REVIVAL_SHELL_D),
        )]);
        platform::call5(
            ANM_CHR_CREATE,
            p32(shell.anim_addr() as usize),
            p32(model_word.as_mut_ptr() as usize),
            p32(clip.as_mut_ptr() as usize),
            p32(shell.heap_addr() as usize),
            0,
        );
    }

    if clip_name != 0 {
        let animation = platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, p32(this + 0x544), clip_name);
        shell.set_tex_pat_res(animation);
        let mut animation_word = GuestLocal::new([animation]);
        platform::call6(
            ANM_TEX_PAT_CREATE,
            p32(shell.tex_pat_addr() as usize),
            p32(model_word.as_mut_ptr() as usize),
            p32(animation_word.as_mut_ptr() as usize),
            p32(shell.heap_addr() as usize),
            0,
            1,
        );

        // observed: the start call re-reads the handle from `+0x5C0` instead of
        // reusing the local, exactly as in the neighbouring builders.
        let mut start_word = GuestLocal::new([shell.tex_pat_res()]);
        platform::call5(
            ANM_TEX_PAT_SET_ANM,
            p32(shell.tex_pat_addr() as usize),
            p32(shell.model_addr() as usize),
            p32(start_word.as_mut_ptr() as usize),
            0,
            1,
        );

        let bind = vtable_method(shell.model_addr() as usize, 0, 0x18);
        platform::call2(bind, p32(shell.model_addr() as usize), p32(shell.tex_pat_addr() as usize));

        call_f32_2u(ANM_TEX_PAT_SET_FRAME, rate, p32(shell.tex_pat_addr() as usize), 0);
        call_f32_2u(
            FN_80166F10_D,
            read_f32(F32_SDA2_ZERO_7AD0_D),
            p32(shell.tex_pat_addr() as usize),
            0,
        );
    }

    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(shell.heap_addr() as usize));
}

/// Rebuilds the shell's pose matrix from its position and angles, takes the owner's hold state into
/// account, and hands the finished matrix to the model.
///
/// # Original
/// - Ghidra: `FUN_80038360` at `0x80038360` (764 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80038360_FUN_80038360.c`
/// - observed: prologue `stwu r1,-0x130(r1)` with `stfd f31`, `blr` at
///   `0x80038658`; the Ghidra export drops the unreachable block at
///   `0x80038640` (the epilogue after the `bcctr`) and prints the
///   `psq_st`/`lfd` register save/restore and the paired-single `GQR`
///   quantisation noise as `ldexpf` calls. Both are artefacts.
/// - observed: `0x80AD0440` in `d_enemiesNP` calls this body and then repeats
///   the same `0x801C0BD0`/`0x8016A170`/`0x8016A150`/`0x8016A1A0` tail on
///   `+0x7FC`, which is where the callee order below comes from.
///
/// # Arguments
/// - `this`: the actor; `+0x394` owner chain, `+0x60` vtable, `+0x7C` pose
///   matrix, `+0xAC..+0xB4` position, `+0x348` side byte, `+0x548` node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`/`+0xB0`, the whole `+0x7C` matrix and the `+0x548` node;
/// issues one virtual call each on the owner chain and on the `+0x60` vtable.
///
/// # Safety
/// The owner chain, the `+0x548` node and every callee below must be live; the
/// side byte must index the 12-entry table.
///
/// # Confidence
/// medium - every offset, constant and call argument is literal; the axis of
/// `0x8016EDD0` (second angle) and the meaning of `+0x78C`/`+0x798`/`+0x7C0`
/// are inferred from the neighbouring bodies. The five offset matrices are
/// built in four distinct stack blocks in the original; one scratch block is
/// reused here because each is consumed by `0x801C0540` before the next is
/// built.
pub unsafe fn da_en_shell_calc_shell_mdl(this: usize) {
    let shell = DaEnShell::at(this);
    let en = DEn::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body_view = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body_view.pos().x(),
        body_view.pos().y(),
        body_view.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body_view.angle().x() as u16),
        (body_view.angle().y() as u16),
        (body_view.angle().z() as u16),
    ]);

    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(multi.state_mgr_addr() as usize)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    let named = platform::call2(test_slot, p32(owner), p32(DAT_80352DB4));

    if named != 0 {
        let mut from_record = GuestLocal::new([0f32; 3]);
        platform::call3(
            FN_80097A20_E,
            p32(from_record.as_mut_ptr() as usize),
            p32(this),
            p32(this + 0x78C),
        );
        position[0] = from_record[0];
        position[1] = from_record[1];
        position[2] = from_record[2];
        body_view.pos().set_x(position[0]);
        body_view.pos().set_y(position[1]);
    } else if shell.unk_798() != 0 {
        position[2] = read_f32(F32_SDA2_7ACC_E);
    }

    platform::call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        p32(position.as_mut_ptr() as usize),
        p32(angles.as_mut_ptr() as usize),
        1,
    );

    let mut lift = read_f32(F32_SDA2_7AD0_E);
    let timer = shell.unk_7c0();
    if timer < 0x60
        && timer != 0
        && lift == body_view.speed().y()
        && shell.hold_flag() != 0
    {
        lift = read_f32(F32_SDA2_7AC8_E);
    }

    if shell.hold_flag() != 0 {
        angles[1] = 0x8000u16.wrapping_sub(angles[1]);
    }

    let pose = body_view.matrix_addr() as usize;
    w205f_call_f64x3_u32(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        p32(pose),
    );

    let mut side = GuestLocal::new([w207e_side_angle(act.facing())]);
    platform::call2(M_MTX_YROT_M, p32(pose), p32(side.as_ptr() as usize));

    let mut offset = GuestLocal::new([0u8; 0x30]);
    let scratch = offset.as_mut_ptr() as usize;

    w205f_call_f64x3_u32(
        PSMTX_TRANS,
        read_f32(F32_SDA2_7AD0_E) as f64,
        read_f32(F32_SDA2_7AC4_E) as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(PSMTX_CONCAT, p32(pose), p32(scratch), p32(pose));

    let mut body = GuestLocal::new([angles[0]]);
    platform::call2(M_MTX_XROT_M, p32(pose), p32(body.as_ptr() as usize));

    w205f_call_f64x3_u32(
        PSMTX_TRANS,
        read_f32(F32_SDA2_7AD0_E) as f64,
        read_f32(F32_SDA2_7AC0_E) as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(PSMTX_CONCAT, p32(pose), p32(scratch), p32(pose));

    w205f_call_f64x3_u32(
        PSMTX_TRANS,
        read_f32(F32_SDA2_7AD0_E) as f64,
        lift as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(PSMTX_CONCAT, p32(pose), p32(scratch), p32(pose));

    let mut extra_body = GuestLocal::new([shell.pitch_extra()]);
    platform::call2(M_MTX_XROT_M, p32(pose), p32(extra_body.as_ptr() as usize));

    let mut roll = GuestLocal::new([shell.roll_angle()]);
    platform::call2(M_MTX_ZROT_M, p32(pose), p32(roll.as_ptr() as usize));

    w205f_call_f64x3_u32(
        PSMTX_TRANS,
        read_f32(F32_SDA2_7AD0_E) as f64,
        -(lift as f64),
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(PSMTX_CONCAT, p32(pose), p32(scratch), p32(pose));

    let mut side_mirror = GuestLocal::new([w207e_side_angle(act.facing() ^ 1)]);
    platform::call2(
        M_MTX_YROT_M,
        p32(pose),
        p32(side_mirror.as_ptr() as usize),
    );

    let mut twist = GuestLocal::new([angles[1]]);
    platform::call2(M_MTX_YROT_M, p32(pose), p32(twist.as_ptr() as usize));

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(shell.model_addr() as usize), p32(pose));

    let source = GuestLocal::new([
        en.boyo_scale().x(),
        en.boyo_scale().y(),
        en.boyo_scale().z(),
    ]);
    platform::call2(
        SCN_LEAF_SET_SCALE,
        p32(shell.model_addr() as usize),
        p32(source.as_ptr() as usize),
    );
    platform::call2(SCN_LEAF_CALC, p32(shell.model_addr() as usize), 0);

    let finish = vtable_method(this, 0x60, 0x2F4);
    platform::call1(finish, p32(this));
}

/// Stops the shell's model animation and reports success.
///
/// # Original
/// - Ghidra: `FUN_800387d0` at `0x800387D0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800387d0_FUN_800387d0.c`
/// - observed: `lwzu r12,0x548(r3)`, `lwz r12,0x14(r12)`, `bcctr`, `li r3,1`,
///   `blr`; the real extent is `0x2C` bytes and the remaining four are a
///   `nop`-style alignment word.
/// - observed: `0x80AD0070` in `d_enemiesNP` calls this body both bare and
///   with the actor, and only after its own `0x80353AA4` state test.
///
/// # Arguments
/// - `this`: the actor whose `+0x548` node is stopped.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One virtual call on the `+0x548` node.
///
/// # Safety
/// `this + 0x548` must hold a live vtable pointer.
///
/// # Confidence
/// high - one virtual call, one literal `1`.
pub unsafe fn da_en_shell_draw_shell(this: usize) -> u32 {
    let shell = DaEnShell::at(this);
    let slot = vtable_method(this, 0x548, 0x14);
    platform::call1(slot, p32(shell.model_addr() as usize));
    1
}

/// Copies the partner's player digit, picks the facing side from the two actors' horizontal
/// positions, arms the run state for that digit, and publishes the aim point.
///
/// # Original
/// - Ghidra: `FUN_800396a0` at `0x800396A0` (236 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800396a0_FUN_800396a0.c`
/// - observed: the `stw`/`lwz` register saves and the `blr` at `0x80039788`;
///   four alignment bytes follow, so the real extent is 236 bytes.
/// - observed: the digit is sign-extended (`extsb`) before the `*2` index and
///   before being passed to slot `+0x2E8`.
///
/// # Arguments
/// - `this`: the actor; `+0x38D` digit, `+0x348` side, `+0x504` state slots.
/// - `param_2`: the record whose `+0x90`/`+0x94` pair becomes the aim point.
/// - `other`: the partner; `+0xAC`/`+0xD0` feed the side comparison and its
///   `+0x60` slot `+0x6C` supplies the digit.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38D`, `+0x348` and one `+0x504` slot; four virtual calls.
///
/// # Safety
/// Both actors must be live and both `+0x60` vtables must expose slot `+0x6C`
/// (a byte pointer) and `+0x2E8`/`+0x2EC`.
///
/// # Confidence
/// high - operand order, offsets and the state value are literal; only the
/// meaning of the `+0x504` slot value `4` is inferred.
pub unsafe fn da_en_shell_set_kick_slide(this: usize, param_2: usize, other: usize) {
    let other_body = DBaseActor::at(other);
    let param_2_obj = ShellParam2::at(param_2);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let digit_slot = vtable_method(other, 0x60, 0x6C);
    let digit = platform::call1(digit_slot, p32(other)) as usize;
    act.set_owner_player((platform::read_u8(digit)) as i8);

    // observed: `lfs f3,0xAC(r30)` / `lfs f2,0xD0(r30)` sum this,
    // `lfs f1,0xAC(r31)` / `lfs f0,0xD0(r31)` sum other, and
    // `fadds f1,f1,f0` / `fadds f2,f3,f2` leave f1 = this, f2 = other.
    // 0x80064A30 gets them in that order.
    let side = call_2f_2u(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        body.pos().x() + body.center_offset().x(),
        other_body.pos().x() + other_body.center_offset().x(),
        0,
        0,
    ) as u8;
    act.set_facing(side);

    let slot_index = (act.owner_player() as u8) as i8 as i32;
    platform::write_u16((this as isize + 0x504 + (slot_index as isize) * 2) as usize, 4);

    platform::call2(FN_8003A360_E, p32(this), p32(other));

    let select = vtable_method(this, 0x60, 0x2E8);
    platform::call2(select, p32(this), slot_index as u32);

    let aim = GuestLocal::new([
        param_2_obj.unk_90(),
        param_2_obj.unk_94(),
        read_f32(F32_SDA2_7A98_E),
    ]);
    let publish = vtable_method(this, 0x60, 0x2EC);
    platform::call2(publish, p32(this), p32(aim.as_ptr() as usize));
}

/// Moves the shell onto the partner's open side when the probes agree that the ground there is
/// clear, and snaps its x position to the edge.
///
/// # Original
/// - Ghidra: `FUN_80039880` at `0x80039880` (704 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80039880_FUN_80039880.c`
/// - observed: prologue `stwu r1,-0x60(r1)`, `blr` at `0x80039b3c`; the 704
///   bytes are the real extent, no padding.
/// - observed: the export prints the two `s8`-to-`f64` conversions as
///   `CONCAT44(0x43300000, ...) - *(double *)(r2 - 0x7AA8)`; they are the
///   standard signed-int conversion idiom and are written here as a plain
///   `f32` table load.
/// - observed: the vector at `r1+0x1C` (`base.x + 16*sign`, `base.y - 16`,
///   `base.z`) is built immediately before the `0x800709C0` call and never
///   read again; it is reproduced as a scratch buffer.
///
/// # Arguments
/// - `this`: the actor; `+0x04` flags, `+0x348` side, `+0x38F` mask,
///   `+0xAC`/`+0x7D4` x, `+0x7C4` untouched.
/// - `other`: the partner; `+0x10D4` state word, `+0xEC` height, `+0xAC..+0xB4`
///   position, `+0x1080` state byte.
///
/// # Returns
/// `1` when the actor was moved, `0` otherwise.
///
/// # Side effects
/// May write `+0xAC` and `+0x7D4`; three trace calls and one position read.
///
/// # Safety
/// Both actors must be live; the `+0x38F` mask must be a valid character index
/// for the trace helpers; the `0x8042C1B0` table must be readable.
///
/// # Confidence
/// medium - every offset, constant, comparison and call argument is literal;
/// the semantics of `0x800757B0`/`0x800709C0`/`0x80075FD0` (the trio also used
/// by `crate::game::bases`) and the role of `+0x1080` are inferred.
pub unsafe fn da_en_shell_check_mugen_combo(this: usize, other: usize) -> u32 {
    let other_act = DActor::at(other);
    let other_body = DBaseActor::at(other);
    let other_obj = ShellOther::at(other);
    let shell = DaEnShell::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if crate::game::layouts::FBase::at(this as usize).params() & 0x0010_0000 == 0 {
        return 0;
    }
    if other_obj.unk_10d4() & 1 != 0 {
        return 0;
    }
    if other_body.speed().y() > read_f32(F32_SDA2_7AD0_E) {
        return 0;
    }

    let side = act.facing();
    let widened = (platform::read_u8(0x8042_C1A0 + side as usize) as i8 as f32);
    let mut probe = GuestLocal::new([
        other_body.pos().x() + read_f32(F32_SDA2_7A84_E) * widened,
        other_body.pos().y(),
        other_body.pos().z(),
    ]);
    let mut height = GuestLocal::new(read_f32(F32_SDA2_7AD0_E));
    let traced = platform::call5(
        FN_800757B0_E,
        p32(probe.as_mut_ptr() as usize),
        p32((height.as_mut_ptr() as *mut f32) as usize),
        other_act.layer() as u32,
        1,
        0xFFFF_FFFF,
    );

    if traced != 0 && other_body.pos().y() < read_f32(F32_SDA2_7AC8_E) + *height {
        return 0;
    }

    let mut base = GuestLocal::new([0f32; 3]);
    platform::call2(
        FN_8006CED0_E,
        p32(base.as_mut_ptr() as usize),
        p32(this),
    );

    // observed: this triple is assembled but no visible callee consumes it.
    let flank_sign = (platform::read_u8(0x8042_C1A0 + (side ^ 1) as usize) as i8 as f32);
    let mut unused_flank = GuestLocal::new([
        base[0] + read_f32(F32_SDA2_7AC8_E) * flank_sign,
        base[1] - read_f32(F32_SDA2_7AC8_E),
        base[2],
    ]);
    let _ = unused_flank.as_mut_ptr();

    // observed: f1/f2 carry the flank point's x and y to 0x800709C0.
    let probe = crate::platform::guest_fn!(FN_800709C0_E, fn(u32, u32, u32, f32, f32) -> u32);
    if probe(
        act.layer() as u32,
        3,
        0x819,
        unused_flank[0],
        unused_flank[1],
    ) != 0
    {
        return 0;
    }

    let own_sign = (platform::read_u8(0x8042_C1A0 + side as usize) as i8 as f32);
    let start = GuestLocal::new(*base);
    let mut end = GuestLocal::new([
        base[0] + read_f32(F32_SDA2_7AC8_E) * own_sign,
        base[1],
        base[2],
    ]);
    let mut out = GuestLocal::new(read_f32(F32_SDA2_7AD0_E));
    if platform::call6(
        FN_80075FD0_E,
        p32(start.as_ptr() as usize),
        p32(end.as_mut_ptr() as usize),
        p32((out.as_mut_ptr() as *mut f32) as usize),
        act.layer() as u32,
        1,
        0,
    ) == 0
    {
        return 0;
    }

    let delta = (*out - start[0]).abs();
    // observed: `lbz` / `extsb` / `cmpwi 2`: a signed byte.
    let limit = if (other_obj.unk_1080() as i8) < 2 {
        read_f32(F32_SDA2_7A7C_E)
    } else {
        read_f32(F32_SDA2_7A80_E)
    };
    if delta < limit || read_f32(F32_SDA2_7AC8_E) < delta {
        return 0;
    }

    if side == 0 {
        shell.set_unk_7d4(*out - read_f32(F32_SDA2_7A78_E));
        body.pos().set_x(*out - read_f32(F32_SDA2_7A74_E));
    } else {
        shell.set_unk_7d4(read_f32(F32_SDA2_7A78_E) + *out);
        body.pos().set_x(read_f32(F32_SDA2_7A74_E) + *out);
    }
    1
}

/// Starts the grab transition with the partner when the gate is clear, and reports whether it did.
///
/// # Original
/// - Ghidra: `FUN_80039b40` at `0x80039B40` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80039b40_FUN_80039b40.c`
/// - observed: the export ends with `return iVar1 == 0;` but the disassembly
///   stores `li r3,1` on the taken path, so the success answer is `1`.
/// - observed: `blr` at `0x80039be0`; 164 bytes is the inventory size and the
///   tail padding up to `0x80039BF0` is not part of the body.
///
/// # Arguments
/// - `this`: the actor; `+0x60` vtable.
/// - `param_2`: unread by the body, kept for the original ABI.
/// - `param_3`: the event record; its `+0x04` word is the partner.
///
/// # Returns
/// `1` when the gate was clear, `0` otherwise.
///
/// # Side effects
/// Four virtual calls and two direct calls.
///
/// # Safety
/// `this` must be live and `param_3 + 4` must hold a live partner pointer.
///
/// # Confidence
/// high - the gate, the record indirection and all four slots are literal.
pub unsafe fn da_en_shell_hit_callback_spin(this: usize, _param_2: u32, param_3: usize) -> u32 {
    let rec_param_3 = AgShellHitArg::at(param_3);
    let gate = vtable_method(this, 0x60, 0x2DC);
    if platform::call1(gate, p32(this)) != 0 {
        return 0;
    }

    let partner = rec_param_3.unk_4() as usize;
    let reset = vtable_method(this, 0x60, 0x158);
    platform::call1(reset, p32(this));
    let bind = vtable_method(this, 0x60, 0x20C);
    platform::call2(bind, p32(this), p32(partner + 0xAC));
    platform::call2(FN_80096790_E, p32(this), p32(partner));
    platform::call3(FN_800A1190_E, p32(this), p32(partner), 1);
    1
}

/// Starts the grab transition with the partner when the gate is clear; otherwise it forwards the
/// event to the generic handler. The gated branch places the partner and arms the run state for the
/// partner's digit.
///
/// # Original
/// - Ghidra: `FUN_80039d70` at `0x80039D70` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80039d70_FUN_80039d70.c`
/// - observed: `blr` at `0x80039e48`; the inventory size 220 leaves four
///   padding bytes before `0x80039E50`.
/// - observed: the two `f64` operands go in `f1`/`f2` (`4.5` from
///   `r2 - 0x7A70`, `0.0` from `r2 - 0x7AD0`) and the three integers in
///   `r3..r5` after the receiver in `r3`, which is `w205f_call_f64x2_u32x4`.
///
/// # Arguments
/// - `this`: the actor; `+0x60` vtable, `+0x504` state slots.
/// - `param_2`: forwarded to `0x800A02D0`.
/// - `param_3`: the event record; its `+0x04` word is the partner.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// May write one `+0x504` slot; two virtual calls on the actor, one on the
/// partner, plus the two direct helpers.
///
/// # Safety
/// `this` must be live and `param_3 + 4` a live partner; the partner's `+0x60`
/// vtable must expose slots `+0x3FC` and `+0x6C`.
///
/// # Confidence
/// medium - the branch shape, the two constants and the state value are
/// literal; the meaning of the `+0x3FC` place arguments is not identified.
pub unsafe fn da_en_shell_hit_callback_yoshi_hip_attk(this: usize, param_2: usize, param_3: usize) -> u32 {
    let rec_param_3 = AgShellHitArg::at(param_3);
    let partner = rec_param_3.unk_4() as usize;
    let gate = vtable_method(this, 0x60, 0x2DC);
    if platform::call1(gate, p32(this)) == 0 {
        platform::call3(FN_800A02D0_E, p32(this), p32(param_2), p32(param_3));
    } else {
        let place = vtable_method(partner, 0x60, 0x3FC);
        w205f_call_f64x2_u32x4(
            place,
            read_f32(F32_SDA2_7A70_E) as f64,
            read_f32(F32_SDA2_7AD0_E) as f64,
            p32(partner),
            1,
            0,
            2,
        );
        platform::call2(FN_80096D00_E, p32(this), p32(partner));

        let digit_slot = vtable_method(partner, 0x60, 0x6C);
        let digit = platform::read_u8(platform::call1(digit_slot, p32(partner)) as usize) as i8
            as i32;
        platform::write_u16((this as isize + 0x504 + (digit as isize) * 2) as usize, 5);
    }
    1
}

/// Chooses each frame between the padded-box hold state and the fallback state, using the owner's
/// state test.
///
/// # Original
/// - Ghidra: `FUN_80039e50` at `0x80039E50` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80039e50_FUN_80039e50.c`
/// - observed: `blr` at `0x80039ee0`; the inventory size 148 leaves four
///   padding bytes before `0x80039EF0`.
/// - observed: the export prints the owner call as
///   `(**(code **)(*(int *)(param_1 + 0x394) + 0x28))(param_1 + 0x394)`, so
///   the receiver is `this + 0x394`, not `this`.
///
/// # Arguments
/// - `this`: the actor; `+0x394` owner chain, `+0x390` state byte.
///
/// # Returns
/// `1` after entering the state, otherwise the answer of `0x80064F50`.
///
/// # Side effects
/// Two virtual calls on the owner chain plus one state transition.
///
/// # Safety
/// The `+0x394` owner chain must be live and its slot `+0x14` must accept the
/// `0x80353A64` descriptor.
///
/// # Confidence
/// medium - the control flow and offsets are literal; the meaning of the
/// `0x80353A64` descriptor and of `+0x390` are inferred.
pub unsafe fn da_en_shell_cull_check(this: usize) -> u32 {
    let multi = DActorMultiState::at(this);
    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(multi.state_mgr_addr() as usize)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    let named = platform::call2(test_slot, p32(owner), p32(DAT_80353A64));

    if named != 0 && platform::in_frame(0x8003_9EF0u32, || da_en_shell_cull_check_shell(this)) {
        platform::call2(
            FN_80064D10_E,
            p32(this),
            platform::read_u8(this + DActor::OFFSET_UNK_390) as u32,
        );
        1
    } else {
        platform::call2(FN_80064F50_E, p32(this), 0)
    }
}

/// Tests whether the shell is clear of the padded bounding box and above the floor band, with a
/// smaller vertical padding when a special sub-object is present.
///
/// # Original
/// - Ghidra: `FUN_80039ef0` at `0x80039EF0` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80039ef0_FUN_80039ef0.c`
/// - observed: `blr` at `0x8003a004`; the 280 bytes are the real extent.
/// - observed: the export's four `ldexpf` blocks and three "unreachable
///   block" warnings are the paired-single `psq_st`/`psq_l` saves and the
///   straight-line epilogue; the three padding loads are `fsubs` in single
///   precision, not `f64`.
/// - observed: the box fields are `+0x38` x, `+0x3C` y, `+0x40` extent x and
///   `+0x44` extent y, because the third comparison adds `+0x38 + 0x40`.
///
/// # Arguments
/// - `this`: the actor; `+0x318` radius scale, `+0x31C` height offset,
///   `+0x274` flags, `+0x2DC` sub-object.
///
/// # Returns
/// `true` when the actor is outside the padded box / above the floor, `false`
/// when it is inside.
///
/// # Side effects
/// One call into the `+0x2DC` sub-object.
///
/// # Safety
/// The `0x80429E00` global must hold a readable box record and `+0x2DC` must
/// be a valid sub-object.
///
/// # Confidence
/// medium - every offset, constant and comparison is literal; the roles of the
/// box record and of the `0x261` id are inferred.
pub unsafe fn da_en_shell_cull_check_shell(this: usize) -> bool {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let bounds = platform::read_u32(G_SDA_5880_E) as usize;
    let bounds_obj = ShellBounds::at(bounds as usize);
    let radius = read_f32(F32_SDA2_7A6C_E) * act.visible_size().x();
    let margin = read_f32(F32_SDA2_7A68_E);
    let min_x = bounds_obj.unk_38();
    let min_y = bounds_obj.unk_3c();
    let width = bounds_obj.unk_40();
    let height = bounds_obj.unk_44();
    let x = body.pos().x();
    let y = body.pos().y() + act.visible_size().y();

    if min_x - margin > x + radius {
        return true;
    }
    if x - radius > margin + (min_x + width) {
        return true;
    }

    let mut padding = read_f32(F32_SDA2_7A64_E);
    if body.pos().y() > padding + min_y {
        return true;
    }

    if act.bc().unk_88() & 0x0000_8000 != 0 {
        let found = platform::call1(FN_800D9900_E, p32(act.rc().addr as usize)) as usize;
        let rec_found = AgShellFound::at(found as usize);
        if found != 0 {
            let record = rec_found.unk_4() as usize;
            let rec_record = AgShellCullRecord::at(record as usize);
            if record != 0 && rec_record.unk_8() == 0x261 {
                padding = read_f32(F32_SDA2_7A60_E);
            }
        }
    }

    y < (min_y - height) - padding
}

/// Arms the hold state: copies the pending facing, plays the hold sound, sets the hold flag and the
/// speed triple, and switches or resets the owner's state.
///
/// # Original
/// - Ghidra: `FUN_8003a0c0` at `0x8003A0C0` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a0c0_FUN_8003a0c0.c`
/// - observed: `blr` at `0x8003a20c`; the 336 bytes are the real extent.
/// - observed: the export prints the stores of `+0xE8..+0xF0` before the aim
///   and sound calls; the machine code writes them after both, which the body
///   follows.
/// - observed: the side table load is `lfsx` off `0x8042C1B0`, then
///   `fmuls` by `0.5`, so `+0xE8` is `+-0.75`.
/// - observed: the descriptor test's zero branch runs `+0x0C` on the `+0x394`
///   object itself; the non-zero branch runs `+0xD4` on the `+0x60` vtable.
/// - observed: the three aim words are stored twice (`r1+0x10` and
///   `r1+0x18`) and only the second copy is passed on; one copy is built here.
///
/// # Arguments
/// - `this`: the actor; `+0x458` pending side, `+0x60`/`+0x394` vtables,
///   `+0xAC..+0xB4` position, `+0xE8..+0xF0` speed triple, `+0x7C4` hold flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x7C4` and the speed triple; posts one sound; three
/// virtual calls.
///
/// # Safety
/// `this` must be live, the `0x80429D5C` sound manager must be initialised and
/// the side byte must index the `0x8042C1B0` table.
///
/// # Confidence
/// medium - every offset, constant and call is literal; the roles of `+0x7C4`
/// and of the `0x803539E4` descriptor are inferred.
pub unsafe fn da_en_shell_block_hit_init(this: usize) {
    let shell = DaEnShell::at(this);
    let en = DEn::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    act.set_facing(en.unk_458());

    let gate = vtable_method(this, 0x60, 0x2FC);
    if platform::call1(gate, p32(this)) != 0 {
        platform::call1(FN_80097F70_E, p32(this));
        return;
    }

    let aim = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        read_f32(F32_SDA2_7A98_E),
    ]);
    platform::call2(FN_800954D0_E, p32(this), p32(aim.as_ptr() as usize));

    let manager = platform::read_u32(G_SDA_5924_F) as usize;
    let mut point = GuestLocal::new([0f32; 2]);
    platform::call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        p32(point.as_mut_ptr() as usize),
        p32(body.pos().addr as usize),
    );
    platform::call4(
        FN_80197F00_F,
        p32(manager),
        0x17B,
        p32(point.as_ptr() as usize),
        0,
    );

    let side = act.facing();
    let widened = crate::game::layouts::AgTblTableSide8042c1b0D::at(TABLE_SIDE_8042C1B0_D).item_0_f32(side as usize);
    shell.set_hold_flag(1);
    body.speed().set_x(read_f32(F32_SDA2_7A6C_E) * widened);
    body.speed().set_y(read_f32(F32_SDA2_7A5C_E));
    body.speed().set_z(read_f32(F32_SDA2_7AD0_E));

    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(multi.state_mgr_addr() as usize)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    if platform::call2(test_slot, p32(owner), p32(DAT_803539E4_E)) != 0 {
        let reset = vtable_method(this, 0x394, 0x0C);
        platform::call1(reset, p32(multi.state_mgr_addr() as usize));
    } else {
        let attach = vtable_method(this, 0x60, 0xD4);
        platform::call2(attach, p32(this), p32(DAT_803539E4_E));
    }
}

/// Adopts the speed of a source actor for the shell's lane direction and copies the source's state
/// into the shell's contact slot.
///
/// # Original
/// - Ghidra: `FUN_8003a240` at `0x8003A240` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a240_FUN_8003a240.c`
/// - observed: the only `blr` is at `0x8003A350`, so the real extent is
///   `0x110` (272 bytes); `functions.tsv` counts four trailing alignment bytes.
///   The wave-207 task list's `24` is stale.
///
/// # Arguments
/// - `this`: the adopting actor (`+0x348` direction, `+0xF4` speed limit,
///   `+0xE8..+0xF0` motion record, `+0x150` source slot).
/// - `source`: the actor to adopt from (`+0xE8` speed, `+0x38C` state,
///   `+0x27E0` flag, vtable `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x150` and `+0xE8..+0xF0`; may run one virtual method on `source`.
///
/// # Safety
/// Both actors must be live and `source + 0x60` a vtable with slot `+0x3D4`.
///
/// # Confidence
/// high - the table index, the `0.35f` gain, the three store values and both
/// `+0x150` guards are literal; only the field roles are named.
pub unsafe fn da_en_shell_set_slide_throw_speed(this: usize, source: usize) {
    let source_act = DActor::at(source);
    let source_body = DBaseActor::at(source);
    let source_obj = ShellSource::at(source);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = act.facing();
    let source_speed = source_body.speed().x();
    let mut speed = crate::game::layouts::AgTblTableSda2LaneSpeedF::at(TABLE_SDA2_LANE_SPEED_F).item_0_f32(direction as usize);
    if direction as u32 == (source_speed < read_f32(F32_SDA2_7AD0_F)) as u32 {
        speed += read_f32(F32_SDA2_7A58_F) * source_speed;
    }

    act.cc().set_unk_8(0);
    let state = source_act.kind();
    if state == 1 {
        if source_obj.unk_27e0() == 0 {
            act.cc().set_unk_8(p32(source));
        }
    } else if state == 2 {
        let query = vtable_method(source, 0x60, 0x3D4);
        if platform::call1(query, p32(source)) != 0 {
            act.cc().set_unk_8(p32(source));
        }
    }

    // observed: `fcmpo` / `bf` / `bng` / `fmr` pairs - the unreachable clamp.
    let limit = body.speed_target().x();
    if speed < limit && limit < speed {
        speed = limit;
    }

    body.speed().set_x(speed);
    body.speed().set_y(read_f32(F32_SDA2_7A54_F));
    body.speed().set_z(read_f32(F32_SDA2_7AD0_F));
}

/// Recomputes only the shell's horizontal speed from its lane direction and the source's speed.
///
/// # Original
/// - Ghidra: `FUN_8003a360` at `0x8003A360` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a360_FUN_8003a360.c`
/// - observed: the `blr` is at `0x8003A39C`, so the real extent is `0x3C`
///   (60 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: the adopting actor (`+0x348`, `+0xE8`).
/// - `source`: the actor whose `+0xE8` speed is read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this + 0xE8`.
///
/// # Safety
/// Both actors must be readable and writable at the cited offsets.
///
/// # Confidence
/// high - the table index, the `0.5f` constant and the store are literal.
pub unsafe fn da_en_shell_set_slide_kick_speed(this: usize, source: usize) {
    let source_body = DBaseActor::at(source);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = act.facing();
    let source_speed = source_body.speed().x();
    let mut speed = crate::game::layouts::AgTblTableSda2LaneSpeedF::at(TABLE_SDA2_LANE_SPEED_F).item_0_f32(direction as usize);
    if direction as u32 == (source_speed < read_f32(F32_SDA2_7AD0_F)) as u32 {
        speed += read_f32(F32_SDA2_7A6C_F) * source_speed;
    }
    body.speed().set_x(speed);
}

/// Integrates the shell's facing angle from its horizontal speed.
///
/// # Original
/// - Ghidra: `FUN_8003a3a0` at `0x8003A3A0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a3a0_FUN_8003a3a0.c`
/// - observed: the `blr` is at `0x8003A40C`, so the real extent is `0x6C`
///   (108 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: actor; `+0xE8` speed, `+0x348` direction, `+0x102` angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds one signed step to the halfword at `+0x102` (`sth`, so it wraps).
///
/// # Safety
/// `this + 0xE8` and `this + 0x102` must be readable/writable.
///
/// # Confidence
/// high - the scale, the truncation, the `+0x348 == 1` negation and the
/// wrapping halfword add are all literal.
pub unsafe fn da_en_shell_slide_spin(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let step = ((body.speed().x().abs() / read_f32(F32_SDA2_7A50_F)) * 3072.0) as i32;
    let step = if act.facing() == 1 {
        -step
    } else {
        step
    };
    let current = (body.angle().y() as u16) as i16;
    body.angle().set_y((current.wrapping_add(step as i16) as u16) as i16);
}

/// Plays the shell's bump sound at its position for the three lower kinds.
///
/// # Original
/// - Ghidra: `FUN_8003a410` at `0x8003A410` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a410_FUN_8003a410.c`
/// - observed: the `blr` is at `0x8003A484`, so the real extent is `0x74`
///   (116 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: actor; `+0x38D` the signed player/digit byte.
/// - `kind`: only values `0..=3` reach the sound path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts one positional sound/effect.
///
/// # Safety
/// `this` must be a live actor and the sound manager must be initialised.
///
/// # Confidence
/// medium - the id, the branch bound, the `extsb` of `+0x38D` and all four
/// call shapes are literal; the eight-byte record is modelled as two words,
/// the width documented for `0x8006A4B0` elsewhere in this module.
pub unsafe fn da_en_shell_kick_se(this: usize, kind: u32) {
    let act = DActor::at(this);
    if kind < 4 {
        let mut position = GuestLocal::new([0f32; 3]);
        platform::call2(
            D_BASE_ACTOR_GET_CENTER_POS,
            p32(position.as_mut_ptr() as usize),
            p32(this),
        );
        let player = platform::call1(
            D_AUDIO_GET_REMOTE_PLAYER,
            (act.owner_player() as u8) as i8 as i32 as u32,
        );
        let mut record = GuestLocal::new([0u32; 2]);
        platform::call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            p32(record.as_mut_ptr() as usize),
            p32(position.as_mut_ptr() as usize),
        );
        platform::call4(
            FN_80197F00_D,
            platform::read_u32(G_SDA_5924_F),
            0x195,
            p32(record.as_mut_ptr() as usize),
            player,
        );
    }
}

/// Installs the standard hit record into the shell's death-info block, taking the facing side and
/// the source's killer slot.
///
/// # Original
/// - Ghidra: `FUN_8003a490` at `0x8003A490` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a490_FUN_8003a490.c`
/// - observed: the `blr` is at `0x8003A56C`, so the real extent is `0xDC`
///   (220 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the template byte at `+0x1C` is overwritten on the stack before
///   the copy-out and the late `stb ... 0x25(r1)` is never read; both are
///   dead stores and are omitted here.
///
/// # Arguments
/// - `this`: actor; `+0x348` direction, `+0x414` the hit record.
/// - `source`: actor whose `+0x6C` record supplies the `+0x431` byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes ten fields of `+0x414..+0x432`; runs one virtual method on `source`.
///
/// # Safety
/// `source + 0x60` must be a vtable with slot `+0x6C` and `this` writable.
///
/// # Confidence
/// high - the template address, the eleven stores and the virtual slot are
/// literal; the record roles follow the shared `+0x414` layout documented at
/// `da_en_lkuribo_base_set_death_info_hasami` in this module.
pub unsafe fn da_en_shell_set_death_info_carry_bg_in(this: usize, source: usize) {
    let en = DEn::at(this);
    let act = DActor::at(this);
    let direction = act.facing();
    let slot = vtable_method(source, 0x60, 0x6C);
    let source_byte = platform::read_u8(platform::call1(slot, p32(source)) as usize);

    en.set_death_pending(1);
    en.set_death_speed_x(f32::from_bits(platform::read_u32(DAT_802EE750_F)));
    en.set_death_speed_y(f32::from_bits(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_4()));
    en.set_death_fall_limit(f32::from_bits(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_8()));
    en.set_death_accel(f32::from_bits(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_c()));
    en.set_death_state(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_10());
    en.set_death_unk_428(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_14());
    en.set_death_unk_42c(crate::game::layouts::AgTblDat802ee750F::at(DAT_802EE750_F).word_18());
    en.set_death_variant(direction);
    en.set_death_killer_slot(source_byte);
}

/// Refreshes the shell's digit from the source actor after running the class state helper.
///
/// # Original
/// - Ghidra: `FUN_8003a570` at `0x8003A570` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a570_FUN_8003a570.c`
/// - observed: the `blr` is at `0x8003A5C0`, so the real extent is `0x50`
///   (80 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the `bl 0x80097C40` is emitted with the entry `r3`, i.e. the
///   helper takes `this` and nothing else.
///
/// # Arguments
/// - `this`: actor whose `+0x38D` digit byte is refreshed.
/// - `source`: actor whose `+0x6C` record byte is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Everything `0x80097C40` does, plus one byte write to `+0x38D`.
///
/// # Safety
/// Both actors must be live; `source + 0x60` needs slot `+0x6C`.
///
/// # Confidence
/// high - both calls and the copied byte are literal.
pub unsafe fn da_en_shell_set_eat_tongue(this: usize, source: usize) {
    let act = DActor::at(this);
    platform::call1(FN_80097C40_F, p32(this));
    let slot = vtable_method(source, 0x60, 0x6C);
    let digit = platform::read_u8(platform::call1(slot, p32(source)) as usize);
    act.set_owner_player((digit) as i8);
}

/// Probes the ground under the shell's two extents and caches the collision extents when the probe
/// finds a surface.
///
/// # Original
/// - Ghidra: `FUN_8003a900` at `0x8003A900` (340 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003a900_FUN_8003a900.c`
/// - observed: the `blr` is at `0x8003AA50`, so the real extent is `0x150`
///   (336 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: actor; `+0x102` angle, `+0x7A0..+0x7AC` source extents,
///   `+0x164..+0x170` destination extents, `+0x38F` probe mode, `+0xAC` pivot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies four words, may write two more, and runs the probe.
///
/// # Safety
/// The probe callback and the cited fields must be valid.
///
/// # Confidence
/// high - this body is the `main.dol` twin of `game::enemies::bomhei_reset_cc_and_clip_it_at_wall_80a26b30`
/// (same constants, same call order, different source record `+0x7A0` instead
/// of `+0x610`), so every value is corroborated twice.
pub unsafe fn da_en_shell_adjust_carry_cc(this: usize) {
    let shell = DaEnShell::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let index = if ((body.angle().y() as u16) as i16) < 0 {
        1usize
    } else {
        0usize
    };

    let mut first = GuestLocal::new([0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(first.as_mut_ptr() as usize),
        p32(this),
    );
    let mut second = GuestLocal::new([0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(second.as_mut_ptr() as usize),
        p32(this),
    );
    let mut third = GuestLocal::new([0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(third.as_mut_ptr() as usize),
        p32(this),
    );

    let lane = read_f32(TABLE_SDA2_SIDE_OFFSET_F + index * 4);
    let span = read_f32(F32_SDA2_7AC8_F)
        * (platform::read_u8(BYTE_SDA_8042C1A0_F + index) as i8 as f32);
    let near = GuestLocal::new([first[0] + lane, second[1], third[2]]);
    let far = GuestLocal::new([first[0] + lane + span, second[1], third[2]]);

    act.cc().set_unk_1c(shell.unk_7a0());
    act.cc().set_unk_20(shell.unk_7a4());
    act.cc().set_unk_24(shell.unk_7a8());
    act.cc().set_unk_28(shell.unk_7ac());

    let mut fraction = GuestLocal::new(read_f32(F32_SDA2_7AD0_F));
    let hit = platform::call6(
        FN_80075FD0_F,
        p32(near.as_ptr() as usize),
        p32(far.as_ptr() as usize),
        p32(fraction.as_mut_ptr() as usize),
        act.layer() as u32,
        1,
        0,
    );
    if hit != 0 {
        let half = read_f32(F32_SDA2_7A6C_F);
        act.cc().set_unk_20(read_f32(F32_SDA2_7A80_F));
        act.cc().set_unk_28(read_f32(F32_SDA2_7A80_F));
        act.cc().set_unk_1c(half * (near[0] + *fraction) - body.pos().x());
        act.cc().set_unk_24((half * (near[0] - *fraction)).abs());
    }
}

/// Adopts the source actor's digit and clears the three offset values, then switches the shell to
/// its next state.
///
/// # Original
/// - Ghidra: `FUN_8003ab80` at `0x8003AB80` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003ab80_FUN_8003ab80.c`
/// - observed: the `blr` is at `0x8003ABF4`, so the real extent is `0x74`
///   (116 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: actor (`+0x7C8` digit word, `+0x38D` digit byte, `+0x78C..+0x794`
///   offsets, vtable `+0x60`).
/// - `source`: actor whose `+0x6C` record byte is adopted.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five stores plus one state change.
///
/// # Safety
/// `source + 0x60` needs slot `+0x6C`; `this + 0x60` needs slot `+0xD4`.
///
/// # Confidence
/// high - the three `0.0f` stores, the `extsb` pair and the descriptor address
/// are literal.
pub unsafe fn da_en_shell_set_spin_lift_up_actor(this: usize, source: usize) {
    let shell = DaEnShell::at(this);
    let act = DActor::at(this);
    let slot = vtable_method(source, 0x60, 0x6C);
    let digit = platform::read_u8(platform::call1(slot, p32(source)) as usize);
    shell.set_digit_word((digit as i8 as i32 as u32) as i32);
    act.set_owner_player((digit) as i8);
    shell.set_unk_78c(read_f32(F32_SDA2_7AD0_F));
    shell.set_unk_790(read_f32(F32_SDA2_7AD0_F));
    shell.set_unk_794(read_f32(F32_SDA2_7AD0_F));

    let switch = vtable_method(this, 0x60, 0xD4);
    platform::call2(switch, p32(this), p32(DAT_80353A24_F));
}

/// Reports whether one of the shell's configured contact sources is currently active.
///
/// # Original
/// - Ghidra: `FUN_8003ac00` at `0x8003AC00` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003ac00_FUN_8003ac00.c`
/// - observed: the `blr` is at `0x8003ACC8`, so the real extent is `0xC8`
///   (200 bytes) and `functions.tsv` counts four alignment bytes.
///
/// # Arguments
/// - `this`: actor; `+0x34A` test mask, `+0x274` contact word, `+0x1EC` probe.
///
/// # Returns
/// `1` when one test fires, `0` otherwise (`r3` is loaded on both paths).
///
/// # Side effects
/// None beyond the `0x80070CB0` probe.
///
/// # Safety
/// `this` must be readable at the cited offsets.
///
/// # Confidence
/// high - every mask, every early return and the probe call are literal.
pub unsafe fn da_en_shell_hasami_check(this: usize) -> u32 {
    let act = DActor::at(this);
    let flags = act.unk_34a();
    if flags == 0 {
        return 0;
    }

    let word = act.bc().unk_88();
    if flags & 1 != 0 && word & 0x15 != 0 && word & 0x100 == 0 {
        return 1;
    }
    if flags & 2 != 0 && word & 0x2A != 0 && word & 0x100 == 0 {
        return 1;
    }
    if flags & 8 != 0 && platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) != 0 {
        return 1;
    }
    if flags & 4 != 0 && word & 0x3C00_0000 != 0 && word & 0x4000_0000 == 0 {
        return 1;
    }
    0
}

/// Handles an impact: moves the shell to the hit position, plays the impact sound and fills the
/// death-info block with the hit parameters.
///
/// # Original
/// - Ghidra: `FUN_8003acd0` at `0x8003ACD0` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003acd0_FUN_8003acd0.c`
/// - observed: the `blr` is at `0x8003AE38`, so the real extent is `0x168`
///   (360 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the words copied at `0x8003ae14..0x8003ae2c` (stack `0x28..0x40`)
///   are dead - the same block re-stores already-live values into slots that
///   are never read - and are omitted here.
///
/// # Arguments
/// - `this`: actor; `+0xAC`/`+0xB0` position, `+0xB8` x extent, `+0xD4` height
///   offset, `+0x414` hit record, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves the actor, posts one positional sound, may run one virtual method and
/// writes ten fields.
///
/// # Safety
/// The vtable, the sound manager `0x80429D5C` and the constant tables must be
/// valid.
///
/// # Confidence
/// medium - every store, index and constant is literal; the near-twin
/// `da_en_lkuribo_base_set_death_info_hasami` in this module differs only in the `y` term (it uses plain
/// `+0xB0`) and in the descriptor block (`0x802EE6A8`), and its doc records the
/// same side expression with the opposite polarity - this body follows the
/// `cror` fields (`BT=2`, `BA=1`, `BB=2`), which merge `GT|EQ` and therefore
/// yield `0` on the non-negative branch.
pub unsafe fn da_en_shell_set_death_info_hasami(this: usize) {
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let side = if (x - body.prev_pos().x()) >= read_f32(F32_SDA2_7AD0_F) {
        0u32
    } else {
        1u32
    };

    let mut effect_position = GuestLocal::new([
        x,
        body.pos().y() + body.center_offset().y(),
        read_f32(F32_SDA2_7A98_F),
    ]);
    platform::call2(
        FN_800954D0_E,
        p32(this),
        p32(effect_position.as_mut_ptr() as usize),
    );

    let flush = vtable_method(this, 0x60, 0x98);
    platform::call1(flush, p32(this));

    let mut record = GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        p32(body.pos().addr as usize),
    );
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x17B,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    en.set_death_pending(1);
    en.set_death_speed_x(read_f32(TABLE_HIT_COLOURS + side as usize * 4));
    en.set_death_speed_y(read_f32(F32_SDA2_6DAC));
    en.set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    en.set_death_accel(read_f32(F32_SDA2_6DB0));
    en.set_death_state(crate::game::layouts::AgTblDat802ee770F::at(DAT_802EE770_F).word_10());
    en.set_death_unk_428(crate::game::layouts::AgTblDat802ee770F::at(DAT_802EE770_F).word_14());
    en.set_death_unk_42c(crate::game::layouts::AgTblDat802ee770F::at(DAT_802EE770_F).word_18());
    en.set_death_variant(side as u8);
    en.set_death_killer_slot((crate::game::layouts::AgTblDat802ee770F::at(DAT_802EE770_F).word_1c() >> 16) as u8);
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Enters the shell's run state: adopts the player digit, selects the contact layer, caches the
/// collision extents and resets the controller.
///
/// # Original
/// - Ghidra: `FUN_8003b020` at `0x8003B020` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003b020_FUN_8003b020.c`
/// - observed: the `blr` is at `0x8003B130`, so the real extent is `0x110`
///   (272 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the export's `lfs`/`stfs` pairs are `0x164..0x170 ->
///   +0x7A0..+0x7AC`; the second block reloads the same four slots only after
///   that copy, so the `+0x7A0` cache keeps the pre-reset extents.
///
/// # Arguments
/// - `this`: the shell actor; `+0x7C8` digit word, `+0x38D` digit byte,
///   `+0x391` layer flag, `+0x164..+0x170`/`+0x7A0..+0x7AC` extents.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eleven scalar stores plus the four-float copy, and one `0x800D98F0` call.
///
/// # Safety
/// `this` must be a live shell actor and `0x8005F900`'s player table must be
/// initialised.
///
/// # Confidence
/// high - every offset, mask and table entry is literal, and the two SDA2
/// floats that are not already named in this module were read out of the ELF
/// (`5.0f` at `0x8042B66C`, `9.0f` at `0x8042B670`).
pub unsafe fn da_en_shell_initialize_state_carry(this: usize) {
    let shell = DaEnShell::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let digit = (shell.digit_word() as u32) as u8;
    act.set_owner_player((digit) as i8);

    let player = platform::call1(DA_PY_MNG_GET_PLAYER, digit as i8 as i32 as u32) as usize;
    let player_obj = DaPlBase::at(player as usize);
    let layer = if player_obj.unk_1035() == 1 {
        0u8
    } else {
        1u8
    };
    platform::write_u8(this + DActor::OFFSET_UNK_391, layer);
    let contact = platform::read_u8(TABLE_8042BB18_A + layer as usize);
    act.cc().set_unk_9f(contact);
    act.bc().set_unk_e5(contact);

    shell.set_unk_7a0(act.cc().unk_1c());
    shell.set_unk_7a4(act.cc().unk_20());
    shell.set_unk_7a8(act.cc().unk_24());
    shell.set_unk_7ac(act.cc().unk_28());

    let mode = (player_obj.powerup() as u32);
    if mode != 3 && mode != 0 {
        act.cc().set_unk_1c(read_f32(F32_SDA2_7AD0_F));
        act.cc().set_unk_20(read_f32(F32_SDA2_7A14_A));
        act.cc().set_unk_24(read_f32(F32_SDA2_7AC4_E));
        act.cc().set_unk_28(read_f32(F32_SDA2_7A10_A));
    }

    act.cc().set_unk_2d(9);
    act.cc().set_unk_30(act.cc().unk_30() | 0x80);
    platform::call2(FN_800D98F0_A, p32(act.rc().addr as usize), 0);

    let height = shell.unk_7c0();
    if height > 0x60 {
        shell.set_unk_7c2(height);
    }

    shell.set_unk_77c(0);
    shell.set_unk_7b8(0);
    shell.set_pitch_extra(0);
    shell.set_unk_7bc(0);
    shell.set_roll_angle(0);
    en.set_unk_45c(false);
}

/// Leaves the run state: releases or replaces the holder, clears the flag words, resets the speed
/// targets and rebinds the collision controller.
///
/// # Original
/// - Ghidra: `FUN_8003b6f0` at `0x8003B6F0` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003b6f0_FUN_8003b6f0.c`
/// - observed: the `blr` is at `0x8003B820`, so the real extent is `0x130`
///   (304 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the `lis/addi` pair at `0x8003B780`/`0x8003B798` builds
///   `0xFB64FBFF` and the one at `0x8003B788`/`0x8003B7B8` builds
///   `0xFF64FBFF`. The export instead reports `0xFB63FBFF` / `0xFF63FBFF`
///   (bit `0x10000` cleared) and the `stw` at `0x8003B7EC` stores `r10`,
///   which this function never loads. That block's register allocation in the
///   shipped image is inconsistent; the body below keeps the export's
///   read-modify-write form, which is the only coherent reading, and uses the
///   instruction-stream masks for the two affected words.
///
/// # Arguments
/// - `this`: the shell actor; `+0x7CC` holder flag, `+0x51C` holder pointer,
///   `+0xE8..+0xFC` animation block, `+0x614..+0x640` flag words, `+0x1EC`
///   controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One allocation and possibly one virtual release, six float stores, four
/// masked words and one controller re-bind.
///
/// # Safety
/// `this` must be a live shell actor; a non-null `+0x51C` needs a readable
/// vtable whose `+0x08` accepts `(holder, 1)`.
///
/// # Confidence
/// medium - all offsets, the allocation size `4`, the `0x80305C50` word and
/// the controller call are literal, but the `+0x614`/`+0x630` masks are only
/// coherent at the dataflow level (see the observed note).
pub unsafe fn da_en_shell_finalize_state_slide(this: usize) {
    let shell = DaEnShell::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    if shell.holder_flag() == 0 {
        platform::call1(FN_80065CB0_A, p32(this));
    } else {
        let lane = act.facing();
        body.speed().set_x(crate::game::layouts::AgTblF32Sda27a08A::at(F32_SDA2_7A08_A).item_0_f32(lane as usize));

        let holder = platform::call1(FN_802B9210_A, 4);
        if holder != 0 {
            platform::write_u32(holder as usize, DAT_80305C50_A as u32);
        }
        let previous = en.unk_51c();
        if previous != 0 {
            let release = vtable_method(previous as usize, 0, 8);
            platform::call2(release, previous, 1);
        }
        en.set_unk_51c(holder);
    }

    act.cc().set_unk_30(act.cc().unk_30() & 0xFFFF_FF4F);
    shell.set_holder_flag(0);
    act.cc().set_unk_2d(0);
    body.set_accel(read_f32(F32_SDA2_7AD0_F));
    body.speed_target().set_x(read_f32(F32_SDA2_7AD0_F));
    body.speed_target().set_y(read_f32(F32_SDA2_7A20_A));
    body.speed_target().set_z(read_f32(F32_SDA2_7AD0_F));

    shell.set_unk_614(shell.unk_614() & 0xFB63_FBFF);
    shell.set_unk_620(shell.unk_620() & 0xFFF3_FFFF);
    shell.set_unk_630(shell.unk_630() & 0xFF63_FBFF);
    shell.set_unk_640(shell.unk_640() & 0xFFF3_FFFF);

    platform::call5(
        D_BC_SET,
        p32(act.bc().addr as usize),
        p32(this),
        p32(this + 0x620),
        p32(this + 0x614),
        p32(this + 0x630),
    );

    act.bc().set_unk_98(0xFF);
    act.set_owner_player((0xFF as u8) as i8);
}

/// Per-frame shell update for the wakeup path: runs the class and position ticks, clears the speed
/// components flagged by the collision result, then switches to the wakeup-turn state.
///
/// # Original
/// - Ghidra: `FUN_8003bbb0` at `0x8003BBB0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003bbb0_FUN_8003bbb0.c`
/// - observed: the virtual call is a tail `bcctr` at `0x8003BC10` followed by
///   the real epilogue, and the final `blr` is at `0x8003BC24`, so the extent
///   is `0x74` (116 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: `r3` still holds `this` at the first `bl`, so `0x8006CDE0` is
///   called with the actor even though the export prints no operands.
///
/// # Arguments
/// - `this`: the shell actor; `+0xEC`/`+0xE8` animation block, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Everything the three helpers do, plus the state switch.
///
/// # Safety
/// `this + 0x60` needs slot `+0xD4`; the helpers need a live actor.
///
/// # Confidence
/// high - both masks (`0x1`, `0x4`), the `0.0f` store and the descriptor
/// `0x80353B24` are literal.
pub unsafe fn da_en_shell_execute_state_wakeup(this: usize) {
    let body = DBaseActor::at(this);
    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));

    let flags = platform::call1(FN_80096E60_A, p32(this));
    if flags & 1 != 0 {
        body.speed().set_y(read_f32(F32_SDA2_7AD0_F));
    }
    if flags & 4 != 0 {
        body.speed().set_x(read_f32(F32_SDA2_7AD0_F));
    }

    let switch = vtable_method(this, 0x60, 0xD4);
    platform::call2(switch, p32(this), p32(STATE_WAKEUP_TURN_A));
}

/// Refreshes the shell's facing from its position probe.
///
/// # Original
/// - Ghidra: `FUN_8003bc30` at `0x8003BC30` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003bc30_FUN_8003bc30.c`
/// - observed: the `blr` is at `0x8003BC60`, so the real extent is `0x30`
///   (48 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: `0x80096240` is declared `bool` by the export but its `r3`
///   result (a byte) is stored directly, so a byte-returning call is used.
///
/// # Arguments
/// - `this`: the shell actor; `+0xAC` position pair, `+0x348` direction byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One probe call and one byte store.
///
/// # Safety
/// `this` must be live and the probe helpers initialised.
///
/// # Confidence
/// high - the two operands and the store offset are literal.
pub unsafe fn da_en_shell_initialize_state_wakeup_turn(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = platform::call2(FN_80096240_A, p32(this), p32(body.pos().addr as usize));
    act.set_facing(direction as u8);
}

/// Per-frame shell update for the carry path: runs the class and position ticks, clears the flagged
/// speed components, then runs the query and release pair.
///
/// # Original
/// - Ghidra: `FUN_8003bc80` at `0x8003BC80` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003bc80_FUN_8003bc80.c`
/// - observed: the virtual `+0x2E4` tail call sits at `0x8003BCD8`, the
///   conditional `+0x2E0` call at `0x8003BCF4`, and the final `blr` at
///   `0x8003BD08`, so the extent is `0x88` (136 bytes) and `functions.tsv`
///   counts four alignment bytes.
/// - observed: both virtual calls receive `this` in `r3` and nothing else.
///
/// # Arguments
/// - `this`: the shell actor; vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`da_en_shell_execute_state_wakeup`] minus the state switch, plus the release pair.
///
/// # Safety
/// `this + 0x60` must provide slots `+0x2E4` and `+0x2E0`.
///
/// # Confidence
/// high - the masks, the branch and both slots are literal.
pub unsafe fn da_en_shell_execute_state_wakeup_turn(this: usize) {
    let body = DBaseActor::at(this);
    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));

    let flags = platform::call1(FN_80096E60_A, p32(this));
    if flags & 1 != 0 {
        body.speed().set_y(read_f32(F32_SDA2_7AD0_F));
    }
    if flags & 4 != 0 {
        body.speed().set_x(read_f32(F32_SDA2_7AD0_F));
    }

    let query = vtable_method(this, 0x60, 0x2E4);
    if platform::call1(query, p32(this)) != 0 {
        let release = vtable_method(this, 0x60, 0x2E0);
        platform::call1(release, p32(this));
    }
}

/// Pre-release hook: when the owner query answers, clears the countdown, clears the hold flag and
/// runs the release body.
///
/// # Original
/// - Ghidra: `FUN_8003be00` at `0x8003BE00` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003be00_FUN_8003be00.c`
/// - observed: the virtual tail call is at `0x8003BE20`, the guard test at
///   `0x8003BE28`, the `0x800A16A0` call at `0x8003BE40` and the `blr` at
///   `0x8003BE54`, so the extent is `0x54` (84 bytes) and `functions.tsv`
///   counts four alignment bytes.
///
/// # Arguments
/// - `this`: the shell actor; `+0x77C` countdown, `+0x45C` flag, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual query, two stores and the whole `0x800A16A0` body.
///
/// # Safety
/// `this + 0x60` needs slot `+0x2F0`; the release body needs a live actor.
///
/// # Confidence
/// high - the slot, the guard and both stores are literal.
pub unsafe fn da_en_shell_initialize_state_die_fall(this: usize) {
    let shell = DaEnShell::at(this);
    let en = DEn::at(this);
    let query = vtable_method(this, 0x60, 0x2F0);
    if platform::call1(query, p32(this)) != 0 {
        shell.set_unk_77c(0);
    }
    en.set_unk_45c(false);
    platform::call1(FN_800A16A0_A, p32(this));
}

/// Per-frame walk: advances the shell's two angles by the step pair for its facing, halved when the
/// half-step flag is set, then runs the class and position ticks.
///
/// # Original
/// - Ghidra: `FUN_8003be80` at `0x8003BE80` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003be80_FUN_8003be80.c`
/// - observed: the `blr` is at `0x8003BF74`, so the real extent is `0xF4`
///   (244 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the export prints the two `s16` scalings as
///   `CONCAT44(0x43300000, ...) - *(double *)(r2 - 0x7AA8)` (the standard
///   `2^52` signed-integer conversion) followed by `fctiwz`; they are written
///   here as a plain `f32` multiply plus a truncating cast.
/// - observed: the step halves are added with `lha`/`add`/`sth`, so the sum
///   wraps at 16 bits; `wrapping_add` reproduces that.
///
/// # Arguments
/// - `this`: the shell actor; `+0x459` latch, `+0x348` direction, `+0x45D`
///   half-step flag, `+0x100`/`+0x102` the two angle accumulators.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two halfword writes plus the two ticks.
///
/// # Safety
/// `this` must be a live shell actor.
///
/// # Confidence
/// medium - every offset, the `3072` constant, the `{-1024, 1024}` table and
/// the `0.5` scale are literal; the meaning of `+0x459` (direction latch) and
/// `+0x45D` (half-step) is inferred from this body alone.
pub unsafe fn da_en_shell_execute_state_die_fall(this: usize) {
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let direction = en.unk_459();
    let table = platform::read_u16(HALF_SDA2_79EC_A + direction as usize * 2) as i16;

    let (mut step_x, mut step_y) = if act.facing() == direction {
        (
            platform::read_u16(HALF_SDA2_6DA4_A) as i16,
            table.wrapping_neg(),
        )
    } else {
        (
            (platform::read_u16(HALF_SDA2_6DA4_A) as i16).wrapping_neg(),
            table,
        )
    };

    if en.in_water() {
        let scale = read_f32(F32_SDA2_6EBC_A);
        step_x = ((step_x as f32) * scale) as i32 as i16;
        step_y = ((step_y as f32) * scale) as i32 as i16;
    }

    let x = ((body.angle().x() as u16) as i16).wrapping_add(step_x);
    body.angle().set_x((x as u16) as i16);
    let y = ((body.angle().y() as u16) as i16).wrapping_add(step_y);
    body.angle().set_y((y as u16) as i16);

    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
}

/// Releases a state record and frees it when a positive size is passed.
///
/// # Original
/// - Ghidra: `FUN_8003c690` at `0x8003C690` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c690_FUN_8003c690.c`
/// - observed: the `blr` is at `0x8003C6E8`, so the real extent is `0x58`
///   (88 bytes) and `functions.tsv` counts four alignment bytes.
/// - observed: the second null test at `0x8003C6B4` (`4182000C`) re-uses the
///   `cr0` of the first `cmpi`, so it can never be taken; the same dead
///   duplicate appears in `s_f_state_virtual_id_da_en_net_noko_destruct`. It is not reproduced.
///
/// # Arguments
/// - `ptr`: the state record to release; returned unchanged.
/// - `size`: only a positive size reaches the free.
///
/// # Returns
/// `ptr`, always.
///
/// # Side effects
/// Two release calls at most.
///
/// # Safety
/// `ptr` must be null or a live block from the matching allocator.
///
/// # Confidence
/// high - the guards, the `(ptr, 0)` operand and the free are literal.
pub unsafe fn s_f_state_virtual_id_da_en_shell_destruct(ptr: usize, size: i32) -> usize {
    if ptr != 0 {
        platform::call2(S_STATE_ID_DT, p32(ptr), 0);
        if size > 0 {
            platform::call1(DL, p32(ptr));
        }
    }
    ptr
}

// ---------------------------------------------------------------------------
// Chain walk
// ---------------------------------------------------------------------------

/// Walks up to five child links from a node and returns the first node whose child answers
/// non-zero, recursing on the sixth.
///
/// # Original
/// - Ghidra: `FUN_8003c7f0` at `0x8003C7F0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c7f0_FUN_8003c7f0.c`
/// - observed: the only `bclr` is at `0x8003C8CC`, so the real extent is `0xE0`
///   (224 bytes) and matches `functions.tsv`. The two return arms are
///   `0x8003C8B0` (post-walk, `mr r3,r31` then `b 0x8003C8BC`) and `0x8003C8B8`
///   (early exit, `mr r3,r31`); both fall into the epilogue, so - unlike the
///   neighbouring `0x8003C710` - this body has **no** trailing accessor call.
///
/// # Arguments
/// - `this`: root node; the child pointer lives at `+0x30`.
///
/// # Returns
/// The deepest node whose child predicate answered non-zero, or the recursive
/// result when every inspected child answered zero.
///
/// # Side effects
/// Five virtual calls through slot `+0x0C` per frame; none may mutate the chain.
///
/// # Safety
/// Every `+0x30` link must be a readable node with a readable vtable and a
/// valid `+0x0C` slot.
///
/// # Confidence
/// high - the five unrolled `lwz r3,0x30(...)` / `lwz r12,0x0(r3)` /
/// `lwz r12,0xc(r12)` / `bcctr` groups, the four `lwz r31,0x30(r31)` advances
/// and the `bl 0x8003C7F0` map one-to-one onto the loop below; the sequence is
/// instruction-for-instruction the same as [`super_id`]. The meaning of the
/// `+0x0C` predicate is *not* proven and stays unnamed.
pub unsafe fn s_f_state_virtual_id_da_en_shell_super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = ShellNode::at(node as usize).unk_30() as usize;
        let method = vtable_method(child, 0x00, 0x0C);
        if platform::call1(method, p32(child)) != 0 {
            return node;
        }
        // 0x8003C820: `+0x30` is loaded again after the probe.
        node = ShellNode::at(node as usize).unk_30() as usize;
    }
    platform::in_frame(0x8003_C7F0u32, || s_f_state_virtual_id_da_en_shell_super_id(node))
}

// ---------------------------------------------------------------------------
// Name-tail comparison
// ---------------------------------------------------------------------------

/// Compares the colon-separated tail of a name with the tail of an object's current name.
///
/// # Original
/// - Ghidra: `FUN_8003c8d0` at `0x8003C8D0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c8d0_FUN_8003c8d0.c`
/// - observed: the only `bclr` is at `0x8003C954`, so the extent is `0x88`
///   (136 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns its current name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call; no writes.
///
/// # Safety
/// `name` and the name returned by slot `+0x20` must be readable strings.
///
/// # Confidence
/// high for the instruction sequence (byte-identical to [`s_f_state_id_da_boss_demo_is_same_name`]);
/// medium for the role of `0x802E1C40`/`0x802E1AB4`, which are identified as
/// string search/compare only from this call shape.
pub unsafe fn s_f_state_id_da_en_shell_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(STRRCHR, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, current, 0x3A);
    platform::call2(STRCMP, tail.wrapping_add(1), key as u32) == 0
}

// ---------------------------------------------------------------------------
// `0x802DCBFC` forwarding thunks
// ---------------------------------------------------------------------------

/// Forwards the object and its receiver to the indirect dispatch stub through the descriptor at the
/// first offset.
///
/// # Original
/// - Ghidra: `FUN_8003c990` at `0x8003C990` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c990_FUN_8003c990.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
///   `bl 0x802DCBFC` / epilogue; the only `bclr` is at `0x8003C9BC`, so the
///   extent is `0x30` (48 bytes) and matches `functions.tsv`. `r12` is computed
///   but never read by the callee, so the `+0x18` sub-object pointer is dead in
///   this build and is not reproduced.
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded in `r3` (the original `r5` copy is gone now).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - the operand permutation is literal, the callee is unresolved. The
/// body is byte-identical to [`s_f_state_id_da_boss_demo_execute_state`], whose `r12` also carries `+0x18`.
pub unsafe fn s_f_state_id_da_en_shell_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards the object and its receiver to the indirect dispatch stub through the descriptor at the
/// second offset.
///
/// # Original
/// - Ghidra: `FUN_8003c9c0` at `0x8003C9C0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003c9c0_FUN_8003c9c0.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` /
///   `bl 0x802DCBFC` / epilogue; `bclr` at `0x8003C9EC`, extent `0x30`
///   (48 bytes), matching `functions.tsv`. As in [`s_f_state_id_da_en_shell_execute_state`] the `r12`
///   sub-object pointer is dead and is not reproduced.
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_boss_demo_finalize_state`], whose `r12` carries `+0x24`;
/// the callee is unresolved.
pub unsafe fn s_f_state_id_da_en_shell_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
