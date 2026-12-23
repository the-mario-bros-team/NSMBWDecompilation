//! `daEnShell_c`: 33 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


// ===========================================================================
// Base destructor
// ===========================================================================

/// Tears down the `togezo` base scene.
///
/// Sequence, in original order:
/// 1. install the class vtable `0x80305950` at `+0x60`;
/// 2. for `i` in `0..4`: `0x8005F900(i)` resolves the actor registered in the
///    four-slot table, and when it is live and
///    `0x80162D00(*(actor + 0x2A78)) == this`, `0x8012E510(actor, this)`
///    detaches the scene from it;
/// 3. the `+0x650` member is re-vtabled to the shared `0x80329958` destructor
///    vtable, unlinked with `0x8016D4B0`, then released with `0x802D7B20(rec, 0)`;
/// 4. `0x80166A70(+0x5C4, -1)`, `0x80168D80(+0x588, 0)`,
///    `0x80169D20(+0x548, -1)` and `0x80069060(+0x528, -1)` release the four
///    model-/animation-sized members (in that order: the second animation, the
///    first (`"revival_shell"`) animation, the model record and the buffer);
/// 5. `0x80095130(this, 0)` runs the base-scene release;
/// 6. when `flag > 0`, `0x80162920(this)` frees the object through the pool
///    handle `0x80377C48`.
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
    if this != 0 {
        platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, p32(VT_TOGEZO_80305950_D));

        // observed: do/while `i < 4`; the wrapper `0x8005F900` forwards to
        // `0x80162D00((&DAT_80354E10)[i])`, so its answer is the actor pointer
        // (or null) that this scene may be attached to.
        let mut index = 0u32;
        while index < 4 {
            let actor = platform::call1(FN_8005F900, index);
            if actor != 0 {
                let owner = platform::call1(
                    FN_80162D00_A,
                    platform::read_u32(actor as usize + 0x2A78),
                ) as usize;
                if owner == this {
                    platform::call2(FN_8012E510_D, actor, p32(this));
                }
            }
            index += 1;
        }

        if this + 0x650 != 0 {
            crate::game::layouts::DaEnShell::at(this as usize).set_unk_650(p32(DAT_80329958));
            platform::call1(FN_8016D4B0, p32(this + 0x650));
            if this + 0x650 != 0 {
                platform::call2(FN_802D7B20, p32(this + 0x650), 0);
            }
        }

        platform::call2(FN_80166A70_D, p32(this + 0x5C4), 0xFFFF_FFFF);
        if this + 0x588 != 0 {
            platform::call2(FN_80168D80, p32(this + 0x588), 0);
        }
        platform::call2(FN_80169D20, p32(this + 0x548), 0xFFFF_FFFF);
        platform::call2(FN_80069060, p32(this + 0x528), 0xFFFF_FFFF);
        if this != 0 {
            platform::call2(FN_80095130, p32(this), 0);
        }
        if flag > 0 {
            platform::call1(FN_80162920, p32(this));
        }
    }
    this
}

// ===========================================================================
// Model builder
// ===========================================================================

/// Builds the model, the conditional `"revival_shell"` clip and the optional
/// second animation of one `togezo` scene.
///
/// Sequence, in original order:
/// 1. `0x800690C0(+0x528, -1, *(0x80377C48), 0, 0x20)` clears the buffer;
/// 2. `0x800DF180(*(r13 - 0x5648) + 4, archive_name, archive_path)` loads the
///    BRRES archive into `+0x544` (the only known caller passes `"togezo"` and
///    `"g3d/togezo.brres"`);
/// 3. `0x80239E30(+0x544, model_name)` resolves the model (`"togezo_shell"`);
/// 4. `0x80169D90(+0x548, &model, +0x528, 0x23, 1, 0)` binds it into the
///    primary record and `0x80064BD0(+0x548)` applies it;
/// 5. only when the class id at `+0x08` is `0x36` or `0x37`:
///    `0x8023A0B0(+0x544, "revival_shell")` resolves the clip and
///    `0x801650D0(+0x588, &model, &clip, +0x528, 0)` binds it into the first
///    animation record;
/// 6. when `clip_name` is non-null: `0x8023A200(+0x544, clip_name)` resolves
///    the second animation into `+0x5C0`, `0x80166830(+0x5C4, &model,
///    &animation, +0x528, 0, 1)` binds it, `0x80166BD0(+0x5C4, +0x548,
///    &*(+0x5C0), 0, 1)` starts it, virtual `+0x18` of the `+0x548` record is
///    called with `+0x5C4` as its argument, `0x80166EF0(rate, +0x5C4, 0)`
///    writes the playback rate and `0x80166F10(0.0f, +0x5C4, 0)` resets the
///    second track;
/// 7. `0x800690E0(+0x528)` detaches the buffer.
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
    platform::call5(
        FN_800690C0,
        p32(this + 0x528),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );

    let archive = platform::call3(
        FN_800DF180,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        archive_name,
        archive_path,
    );
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_544(archive);

    let model = platform::call2(FN_80239E30, p32(this + 0x544), model_name);
    let mut model_word = crate::platform::GuestLocal::new([model]);
    platform::call6(
        FN_80169D90,
        p32(this + 0x548),
        p32(model_word.as_mut_ptr() as usize),
        p32(this + 0x528),
        0x23,
        1,
        0,
    );
    platform::call1(FN_80064BD0, p32(this + 0x548));

    if platform::read_u16(this + 8).wrapping_sub(0x36) < 2 {
        let mut clip = crate::platform::GuestLocal::new([platform::call2(
            FN_8023A0B0,
            p32(this + 0x544),
            p32(S_REVIVAL_SHELL_D),
        )]);
        platform::call5(
            FN_801650D0,
            p32(this + 0x588),
            p32(model_word.as_mut_ptr() as usize),
            p32(clip.as_mut_ptr() as usize),
            p32(this + 0x528),
            0,
        );
    }

    if clip_name != 0 {
        let animation = platform::call2(FN_8023A200, p32(this + 0x544), clip_name);
        crate::game::layouts::DaEnShell::at(this as usize).set_unk_5c0(animation);
        let mut animation_word = crate::platform::GuestLocal::new([animation]);
        platform::call6(
            FN_80166830,
            p32(this + 0x5C4),
            p32(model_word.as_mut_ptr() as usize),
            p32(animation_word.as_mut_ptr() as usize),
            p32(this + 0x528),
            0,
            1,
        );

        // observed: the start call re-reads the handle from `+0x5C0` instead of
        // reusing the local, exactly as in the neighbouring builders.
        let mut start_word = crate::platform::GuestLocal::new([crate::game::layouts::DaEnShell::at(this as usize).unk_5c0()]);
        platform::call5(
            FN_80166BD0,
            p32(this + 0x5C4),
            p32(this + 0x548),
            p32(start_word.as_mut_ptr() as usize),
            0,
            1,
        );

        let bind = vtable_method(this + 0x548, 0, 0x18);
        platform::call2(bind, p32(this + 0x548), p32(this + 0x5C4));

        call_f32_2u(FN_80166EF0, rate, p32(this + 0x5C4), 0);
        call_f32_2u(
            FN_80166F10_D,
            read_f32(F32_SDA2_ZERO_7AD0_D),
            p32(this + 0x5C4),
            0,
        );
    }

    platform::call1(FN_800690E0, p32(this + 0x528));
}

/// Rebuilds the actor's pose matrix and hands it to the `+0x548` node.
///
/// In plain English: read the body position and the three body angles, follow
/// the owner chain to see whether the actor currently owns a named state (in
/// which case the position comes from the `+0x78C` record and its `x`/`y` are
/// written back), normalise the angles, then compose the pose from the side
/// quarter-turn, two `7`-unit avatar pivots, the `+0x7C4` hold height, the
/// `+0x7BA` and `+0x7BE` angles, the mirrored side quarter-turn and the second
/// body angle. The finished matrix and the `+0x464..+0x46C` vector are then
/// bound to the `+0x548` node, whose slot `+0x2F4` is invoked last.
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
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);

    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(this + 0x394)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    let named = platform::call2(test_slot, p32(owner), p32(DAT_80352DB4));

    if named != 0 {
        let mut from_record = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call3(
            FN_80097A20_E,
            p32(from_record.as_mut_ptr() as usize),
            p32(this),
            p32(this + 0x78C),
        );
        position[0] = from_record[0];
        position[1] = from_record[1];
        position[2] = from_record[2];
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(position[0]);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(position[1]);
    } else if crate::game::layouts::DaEnShell::at(this as usize).unk_798() != 0 {
        position[2] = read_f32(F32_SDA2_7ACC_E);
    }

    platform::call3(
        FN_80064AF0,
        p32(position.as_mut_ptr() as usize),
        p32(angles.as_mut_ptr() as usize),
        1,
    );

    let mut lift = read_f32(F32_SDA2_7AD0_E);
    let timer = crate::game::layouts::DaEnShell::at(this as usize).unk_7c0();
    if timer < 0x60
        && timer != 0
        && lift == crate::game::layouts::DBaseActor::at(this as usize).speed().y()
        && crate::game::layouts::DaEnShell::at(this as usize).unk_7c4() != 0
    {
        lift = read_f32(F32_SDA2_7AC8_E);
    }

    if crate::game::layouts::DaEnShell::at(this as usize).unk_7c4() != 0 {
        angles[1] = 0x8000u16.wrapping_sub(angles[1]);
    }

    let pose = this + 0x7C;
    w205f_call_f64x3_u32(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        p32(pose),
    );

    let mut side = crate::platform::GuestLocal::new( [w207e_side_angle(crate::game::layouts::DActor::at(this as usize).facing())]);
    platform::call2(FN_8016EDD0, p32(pose), p32(side.as_ptr() as usize));

    let mut offset = crate::platform::GuestLocal::new( [0u8; 0x30]);
    let scratch = offset.as_mut_ptr() as usize;

    w205f_call_f64x3_u32(
        FN_801C0BD0,
        read_f32(F32_SDA2_7AD0_E) as f64,
        read_f32(F32_SDA2_7AC4_E) as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(FN_801C0540, p32(pose), p32(scratch), p32(pose));

    let mut body = crate::platform::GuestLocal::new( [angles[0]]);
    platform::call2(FN_8016ECB0, p32(pose), p32(body.as_ptr() as usize));

    w205f_call_f64x3_u32(
        FN_801C0BD0,
        read_f32(F32_SDA2_7AD0_E) as f64,
        read_f32(F32_SDA2_7AC0_E) as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(FN_801C0540, p32(pose), p32(scratch), p32(pose));

    w205f_call_f64x3_u32(
        FN_801C0BD0,
        read_f32(F32_SDA2_7AD0_E) as f64,
        lift as f64,
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(FN_801C0540, p32(pose), p32(scratch), p32(pose));

    let mut extra_body = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnShell::at(this as usize).unk_7ba()]);
    platform::call2(FN_8016ECB0, p32(pose), p32(extra_body.as_ptr() as usize));

    let mut roll = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnShell::at(this as usize).unk_7be()]);
    platform::call2(FN_8016EEF0, p32(pose), p32(roll.as_ptr() as usize));

    w205f_call_f64x3_u32(
        FN_801C0BD0,
        read_f32(F32_SDA2_7AD0_E) as f64,
        -(lift as f64),
        read_f32(F32_SDA2_7AD0_E) as f64,
        p32(scratch),
    );
    platform::call3(FN_801C0540, p32(pose), p32(scratch), p32(pose));

    let mut side_mirror = crate::platform::GuestLocal::new( [w207e_side_angle(crate::game::layouts::DActor::at(this as usize).facing() ^ 1)]);
    platform::call2(
        FN_8016EDD0,
        p32(pose),
        p32(side_mirror.as_ptr() as usize),
    );

    let mut twist = crate::platform::GuestLocal::new( [angles[1]]);
    platform::call2(FN_8016EDD0, p32(pose), p32(twist.as_ptr() as usize));

    platform::call2(FN_8016A170, p32(this + 0x548), p32(pose));

    let source = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z(),
    ]);
    platform::call2(
        FN_8016A150,
        p32(this + 0x548),
        p32(source.as_ptr() as usize),
    );
    platform::call2(FN_8016A1A0, p32(this + 0x548), 0);

    let finish = vtable_method(this, 0x60, 0x2F4);
    platform::call1(finish, p32(this));
}

/// Stops the `+0x548` node through its own slot `+0x14` and reports success.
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
    let slot = vtable_method(this, 0x548, 0x14);
    platform::call1(slot, p32(this + 0x548));
    1
}

/// Copies the partner's digit, re-picks the side and arms state `4`.
///
/// In plain English: take the partner's current digit byte, store it as this
/// actor's `+0x38D`, pick the side by comparing the two `x + side-offset`
/// sums, arm state `4` in the slot of the *copied* digit, run the shared
/// post-selection body, tell the `+0x60` vtable which digit was selected, and
/// finally publish the aim point as `(param_2.x, param_2.y, 5500)`.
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
    let digit_slot = vtable_method(other, 0x60, 0x6C);
    let digit = platform::call1(digit_slot, p32(other)) as usize;
    crate::game::layouts::DActor::at(this as usize).set_owner_player((platform::read_u8(digit)) as i8);

    // observed: `lfs f3,0xAC(r30)` / `lfs f2,0xD0(r30)` sum this,
    // `lfs f1,0xAC(r31)` / `lfs f0,0xD0(r31)` sum other, and
    // `fadds f1,f1,f0` / `fadds f2,f3,f2` leave f1 = other, f2 = this.
    // 0x80064A30 answers `f1 > f2`, so `side` is 1 when other > this.
    let side = call_2f_2u(
        FN_80064A30,
        read_f32(other + 0xAC) + read_f32(other + 0xD0),
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        0,
        0,
    ) as u8;
    crate::game::layouts::DActor::at(this as usize).set_facing(side);

    let slot_index = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32;
    platform::write_u16((this as isize + 0x504 + (slot_index as isize) * 2) as usize, 4);

    platform::call2(FN_8003A360_E, p32(this), p32(other));

    let select = vtable_method(this, 0x60, 0x2E8);
    platform::call2(select, p32(this), slot_index as u32);

    let aim = crate::platform::GuestLocal::new( [
        read_f32(param_2 + 0x90),
        read_f32(param_2 + 0x94),
        read_f32(F32_SDA2_7A98_E),
    ]);
    let publish = vtable_method(this, 0x60, 0x2EC);
    platform::call2(publish, p32(this), p32(aim.as_ptr() as usize));
}

/// Moves the actor onto the partner's open side when the three traces agree.
///
/// In plain English: bail out unless bit `20` of `+0x04` is set, the partner
/// is not in the `+0x10D4` bit-`0` state and the partner's `+0xEC` height is
/// not positive. Then widen a probe point by `1.5 * side`, trace it with
/// `0x800757B0` under the partner's `+0x38F` mask, reject the trace when the
/// partner stands more than `16` above the returned height, read this actor's
/// own position, trace the two `16`-unit wide flanks with `0x800709C0` and
/// `0x80075FD0` (both under this actor's mask), require the resulting `x`
/// delta to sit inside the `8`/`10` window and finally snap `+0x7D4` and
/// `+0xAC` to `14`/`15` units from the delta.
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
    if crate::game::layouts::FBase::at(this as usize).params() & 0x0010_0000 == 0 {
        return 0;
    }
    if platform::read_u32(other + 0x10D4) & 1 != 0 {
        return 0;
    }
    if read_f32(other + 0xEC) > read_f32(F32_SDA2_7AD0_E) {
        return 0;
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let widened = (platform::read_u8(0x8042_C1A0 + side as usize) as i8 as f32);
    let mut probe = crate::platform::GuestLocal::new( [
        read_f32(other + 0xAC) + read_f32(F32_SDA2_7A84_E) * widened,
        read_f32(other + 0xB0),
        read_f32(other + 0xB4),
    ]);
    let mut height = crate::platform::GuestLocal::new( read_f32(F32_SDA2_7AD0_E));
    let traced = platform::call5(
        FN_800757B0_E,
        p32(probe.as_mut_ptr() as usize),
        p32((height.as_mut_ptr() as *mut f32) as usize),
        platform::read_u8(other + 0x38F) as u32,
        1,
        0xFFFF_FFFF,
    );

    if traced != 0 && read_f32(other + 0xB0) < read_f32(F32_SDA2_7AC8_E) + *height {
        return 0;
    }

    let mut base = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        FN_8006CED0_E,
        p32(base.as_mut_ptr() as usize),
        p32(this),
    );

    // observed: this triple is assembled but no visible callee consumes it.
    let flank_sign = (platform::read_u8(0x8042_C1A0 + (side ^ 1) as usize) as i8 as f32);
    let mut unused_flank = crate::platform::GuestLocal::new( [
        base[0] + read_f32(F32_SDA2_7AC8_E) * flank_sign,
        base[1] - read_f32(F32_SDA2_7AC8_E),
        base[2],
    ]);
    let _ = unused_flank.as_mut_ptr();

    // observed: f1/f2 carry the flank point's x and y to 0x800709C0.
    let probe = crate::platform::guest_fn!(FN_800709C0_E, fn(u32, u32, u32, f32, f32) -> u32);
    if probe(
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        3,
        0x819,
        unused_flank[0],
        unused_flank[1],
    ) == 0
    {
        return 0;
    }

    let own_sign = (platform::read_u8(0x8042_C1A0 + side as usize) as i8 as f32);
    let start = crate::platform::GuestLocal::new( *base);
    let mut end = crate::platform::GuestLocal::new( [
        base[0] + read_f32(F32_SDA2_7AC8_E) * own_sign,
        base[1],
        base[2],
    ]);
    let mut out = crate::platform::GuestLocal::new( read_f32(F32_SDA2_7AD0_E));
    if platform::call6(
        FN_80075FD0_E,
        p32(start.as_ptr() as usize),
        p32(end.as_mut_ptr() as usize),
        p32((out.as_mut_ptr() as *mut f32) as usize),
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        1,
        0,
    ) == 0
    {
        return 0;
    }

    let delta = (*out - start[0]).abs();
    // observed: `lbz` / `extsb` / `cmpwi 2`: a signed byte.
    let limit = if (platform::read_u8(other + 0x1080) as i8) < 2 {
        read_f32(F32_SDA2_7A7C_E)
    } else {
        read_f32(F32_SDA2_7A80_E)
    };
    if delta < limit || read_f32(F32_SDA2_7AC8_E) < delta {
        return 0;
    }

    if side == 0 {
        crate::game::layouts::DaEnShell::at(this as usize).set_unk_7d4(*out - read_f32(F32_SDA2_7A78_E));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(*out - read_f32(F32_SDA2_7A74_E));
    } else {
        crate::game::layouts::DaEnShell::at(this as usize).set_unk_7d4(read_f32(F32_SDA2_7A78_E) + *out);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(F32_SDA2_7A74_E) + *out);
    }
    1
}

/// The "grab" transition taken while the `+0x2DC` gate is clear.
///
/// In plain English: when the gate answers zero, reset through slot `+0x158`,
/// bind the partner's `+0xAC` position through slot `+0x20C`, run the two
/// notification helpers and report `1`. When the gate answers non-zero the
/// body does nothing and reports `0`.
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
    let gate = vtable_method(this, 0x60, 0x2DC);
    if platform::call1(gate, p32(this)) != 0 {
        return 0;
    }

    let partner = platform::read_u32(param_3 + 0x04) as usize;
    let reset = vtable_method(this, 0x60, 0x158);
    platform::call1(reset, p32(this));
    let bind = vtable_method(this, 0x60, 0x20C);
    platform::call2(bind, p32(this), p32(partner + 0xAC));
    platform::call2(FN_80096790_E, p32(this), p32(partner));
    platform::call3(FN_800A1190_E, p32(this), p32(partner), 1);
    1
}

/// The gated variant of the "grab" transition, arming state `5`.
///
/// In plain English: when the `+0x2DC` gate answers zero, forward the whole
/// three-operand event to `0x800A02D0`. Otherwise place the partner through
/// its `+0x3FC` slot with `(4.5, 0.0)` and the flags `(1, 0, 2)`, run the
/// event helper, and arm state `5` in this actor's `+0x504` slot selected by
/// the partner's digit.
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
    let partner = platform::read_u32(param_3 + 0x04) as usize;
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

/// Chooses between the gated hold and the fallback state each frame.
///
/// In plain English: resolve the owner object and ask whether it currently
/// names `0x80353A64`; when it does and [`da_en_shell_cull_check_shell`] reports the partner
/// inside the padded box, enter the `+0x390` state and report `1`. Otherwise
/// hand over to `0x80064F50(this, 0)` and return its answer.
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
    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(this + 0x394)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    let named = platform::call2(test_slot, p32(owner), p32(DAT_80353A64));

    if named != 0 && platform::in_frame(0x8003_9EF0u32, || da_en_shell_cull_check_shell(this)) {
        platform::call2(
            FN_80064D10_E,
            p32(this),
            platform::read_u8(this + 0x390) as u32,
        );
        1
    } else {
        platform::call2(FN_80064F50_E, p32(this), 0)
    }
}

/// Box test with the band's padding constants.
///
/// In plain English: take the `0x80429E00` box record, widen the actor's x by
/// `0.5 * +0x318`, and reject when the actor sits left of `min_x - 160`, right
/// of `max_x + 160`, or above `min_y + 256`. Then, when bit `15` of `+0x274`
/// is set and the `+0x2DC` sub-object resolves to a record whose `+0x08` word
/// is the id `0x261`, shrink the vertical padding to `64`. The test succeeds
/// when the actor's `y + 0x31C` is below `min_y - height - padding`.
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
    let bounds = platform::read_u32(G_SDA_5880_E) as usize;
    let radius = read_f32(F32_SDA2_7A6C_E) * crate::game::layouts::DActor::at(this as usize).visible_size().x();
    let margin = read_f32(F32_SDA2_7A68_E);
    let min_x = read_f32(bounds + 0x38);
    let min_y = read_f32(bounds + 0x3C);
    let width = read_f32(bounds + 0x40);
    let height = read_f32(bounds + 0x44);
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DActor::at(this as usize).visible_size().y();

    if min_x - margin > x + radius {
        return true;
    }
    if x - radius > margin + min_x + width {
        return true;
    }

    let mut padding = read_f32(F32_SDA2_7A64_E);
    if y > padding + min_y {
        return true;
    }

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x0000_8000 != 0 {
        let found = platform::call1(FN_800D9900_E, p32(this + 0x2DC)) as usize;
        if found != 0 {
            let record = platform::read_u32(found + 0x04) as usize;
            if record != 0 && platform::read_u16(record + 0x08) == 0x261 {
                padding = read_f32(F32_SDA2_7A60_E);
            }
        }
    }

    y < (min_y - height) - padding
}

/// Arms the hold state: side copy, aim point, sound, speed triple, descriptor.
///
/// In plain English: copy the pending side byte `+0x458` into `+0x348`, then
/// either fall back to `0x80097F70` when the `+0x2FC` gate answers zero, or
/// publish the aim point `(x, y, 5500)`, post positional sound `0x17B`, set
/// the `+0x7C4` hold flag together with the `+0xE8..+0xF0` speed triple
/// (`0.5 * side table`, `3.5`, `0.0`) and finally reset or attach through the
/// `0x803539E4` descriptor.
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
    crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DEn::at(this as usize).unk_458());

    let gate = vtable_method(this, 0x60, 0x2FC);
    if platform::call1(gate, p32(this)) == 0 {
        platform::call1(FN_80097F70_E, p32(this));
        return;
    }

    let aim = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        read_f32(F32_SDA2_7A98_E),
    ]);
    platform::call2(FN_800954D0_E, p32(this), p32(aim.as_ptr() as usize));

    let manager = platform::read_u32(G_SDA_5924_F) as usize;
    let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
    platform::call2(
        FN_8006A4B0,
        p32(point.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_F,
        p32(manager),
        0x17B,
        p32(point.as_ptr() as usize),
        0,
    );

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    let widened = read_f32(TABLE_SIDE_8042C1B0_D + side as usize * 4);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7c4(1);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_7A6C_E) * widened);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7A5C_E));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(F32_SDA2_7AD0_E));

    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(this + 0x394)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    if platform::call2(test_slot, p32(owner), p32(DAT_803539E4_E)) != 0 {
        let reset = vtable_method(this, 0x394, 0x0C);
        platform::call1(reset, p32(this + 0x394));
    } else {
        let attach = vtable_method(this, 0x60, 0xD4);
        platform::call2(attach, p32(this), p32(DAT_803539E4_E));
    }
}

/// Adopts the motion record of `source` and optionally references it.
///
/// Sequence (observed):
/// 1. the per-direction lane speed comes from the four-entry table
///    `0x8042B5A0` (`+0x348` is the index);
/// 2. when `+0x348` equals `(source + 0xE8) < 0.0f` the source's speed adds
///    `0.35f * (source + 0xE8)`;
/// 3. `+0x150` is cleared, then set to `source` when `source + 0x38C` is `1`
///    and `source + 0x27E0` is zero, or when it is `2` and the virtual slot
///    `+0x60 -> +0x3D4` answers non-zero;
/// 4. the speed is clamped against `+0xF4` and the three motion words are
///    stored (`+0xE8` speed, `+0xEC` `0.2f`, `+0xF0` `0.0f`).
///
/// The clamp is Ghidra's `(v < lim) && (lim < v)`: it is the NaN-guarded form
/// of a plain clamp and can never fire, so the speed passes through unchanged.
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
    let direction = crate::game::layouts::DActor::at(this as usize).facing();
    let source_speed = read_f32(source + 0xE8);
    let mut speed = read_f32(TABLE_SDA2_LANE_SPEED_F + direction as usize * 4);
    if direction as u32 == (source_speed < read_f32(F32_SDA2_7AD0_F)) as u32 {
        speed += read_f32(F32_SDA2_7A58_F) * source_speed;
    }

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_8(0);
    let state = platform::read_u8(source + 0x38C);
    if state == 1 {
        if platform::read_u32(source + 0x27E0) == 0 {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_8(p32(source));
        }
    } else if state == 2 {
        let query = vtable_method(source, 0x60, 0x3D4);
        if platform::call1(query, p32(source)) != 0 {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_8(p32(source));
        }
    }

    // observed: `fcmpo` / `bf` / `bng` / `fmr` pairs - the unreachable clamp.
    let limit = crate::game::layouts::DBaseActor::at(this as usize).speed_target().x();
    if speed < limit && limit < speed {
        speed = limit;
    }

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7A54_F));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(F32_SDA2_7AD0_F));
}

/// Recomputes only the lane speed, with the `0.5f` gain.
///
/// Same first half as [`da_en_shell_set_slide_throw_speed`]: the lane speed for `+0x348` plus
/// `0.5f * (source + 0xE8)` when `+0x348` equals `(source + 0xE8) < 0.0f`,
/// stored in `+0xE8`. No `+0x150` or `+0xEC`/`+0xF0` write.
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
    let direction = crate::game::layouts::DActor::at(this as usize).facing();
    let source_speed = read_f32(source + 0xE8);
    let mut speed = read_f32(TABLE_SDA2_LANE_SPEED_F + direction as usize * 4);
    if direction as u32 == (source_speed < read_f32(F32_SDA2_7AD0_F)) as u32 {
        speed += read_f32(F32_SDA2_7A6C_F) * source_speed;
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
}

/// Integrates the facing angle at `+0x102` from the current speed.
///
/// `|+0xE8| / 2.5f * 3072` is truncated to an integer (`fctiwz`), negated when
/// the direction byte `+0x348` is `1`, and added to the signed halfword at
/// `+0x102`. The `3072` factor is built from the integer `0xC00` through the
/// `2^52` bias, i.e. it is exactly `3072.0f`.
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
    let step = ((crate::game::layouts::DBaseActor::at(this as usize).speed().x().abs() / read_f32(F32_SDA2_7A50_F)) * 3072.0) as i32;
    let step = if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        -step
    } else {
        step
    };
    let current = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_add(step as i16) as u16) as i16);
}

/// Plays sound/effect `0x195` at the actor position for kinds below `4`.
///
/// Sequence (observed): the position is read through `0x8006CED0`, the player
/// record through `0x80069530((int8)(+0x38D))`, the position is projected into
/// the eight-byte record by `0x8006A4B0`, and `0x80197F00` posts `0x195` with
/// the sound manager (`r13 - 0x5924`) and the resolved player as its fourth
/// argument.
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
    if kind < 4 {
        let mut position = crate::platform::GuestLocal::new([0f32; 3]);
        platform::call2(
            FN_8006CED0,
            p32(position.as_mut_ptr() as usize),
            p32(this),
        );
        let player = platform::call1(
            W203_FN_80069530,
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        );
        let mut record = crate::platform::GuestLocal::new([0u32; 2]);
        platform::call2(
            FN_8006A4B0,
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

/// Installs the `0x802EE750` hit template into the record at `+0x414`.
///
/// The seven words of the template (`0.0f`, `3.0f`, `-4.0f`, `-0.1875f`,
/// `0x80357BF4`, `-1`, `-1`) are copied to `+0x414..+0x42C`, `+0x430` receives
/// the actor's direction byte `+0x348`, `+0x431` the first byte of `source`'s
/// virtual `+0x60 -> +0x6C` record, and `+0x432` is latched to `1`.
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
    let direction = crate::game::layouts::DActor::at(this as usize).facing();
    let slot = vtable_method(source, 0x60, 0x6C);
    let source_byte = platform::read_u8(platform::call1(slot, p32(source)) as usize);

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(f32::from_bits(platform::read_u32(DAT_802EE750_F)));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(f32::from_bits(platform::read_u32(DAT_802EE750_F + 0x04)));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(platform::read_u32(DAT_802EE750_F + 0x08)));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(f32::from_bits(platform::read_u32(DAT_802EE750_F + 0x0C)));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(DAT_802EE750_F + 0x10));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(platform::read_u32(DAT_802EE750_F + 0x14));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(DAT_802EE750_F + 0x18));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(direction);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot(source_byte);
}

/// Runs the class state helper and re-reads the player/digit byte.
///
/// `0x80097C40(this)` (virtual `+0x98`, `+0xDC..+0xE4` copy, state
/// `0x80358084`) runs first, then the first byte of `source`'s virtual
/// `+0x60 -> +0x6C` record is stored in `+0x38D`.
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
    platform::call1(FN_80097C40_F, p32(this));
    let slot = vtable_method(source, 0x60, 0x6C);
    let digit = platform::read_u8(platform::call1(slot, p32(source)) as usize);
    crate::game::layouts::DActor::at(this as usize).set_owner_player((digit) as i8);
}

/// Rebuilds the collision extents `+0x164..+0x170` from a two-point probe.
///
/// Sequence (observed):
/// 1. three position reads through `0x8006CED0`; only the first `x`, the second
///    `y` and the third `z` are used;
/// 2. the lane offset comes from `{-8.0f, 8.0f}` selected by the sign of the
///    `+0x102` angle, the span is `16.0f * (int8)0x8042C1A0[sign]` (`+-16`);
/// 3. `near = {x + lane, y, z}`, `far = {x + lane + span, y, z}`;
/// 4. the extents are reset to `+0x7A0..+0x7AC` and the fraction to `0.0f`,
///    then `0x80075FD0(near, far, &fraction, +0x38F, 1, 0)` runs;
/// 5. on a hit `+0x168`/`+0x170` become `8.0f`, `+0x164` becomes
///    `0.5f * (near.x + fraction) - (+0xAC)` and `+0x16C` the absolute value of
///    `0.5f * (near.x - fraction)`.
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
/// high - this body is the `main.dol` twin of `game::enemies::fn_80a26b30`
/// (same constants, same call order, different source record `+0x7A0` instead
/// of `+0x610`), so every value is corroborated twice.
pub unsafe fn da_en_shell_adjust_carry_cc(this: usize) {
    let index = if ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0 {
        1usize
    } else {
        0usize
    };

    let mut first = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(first.as_mut_ptr() as usize),
        p32(this),
    );
    let mut second = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(second.as_mut_ptr() as usize),
        p32(this),
    );
    let mut third = crate::platform::GuestLocal::new([0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(third.as_mut_ptr() as usize),
        p32(this),
    );

    let lane = read_f32(TABLE_SDA2_SIDE_OFFSET_F + index * 4);
    let span = read_f32(F32_SDA2_7AC8_F)
        * (platform::read_u8(BYTE_SDA_8042C1A0_F + index) as i8 as f32);
    let near = crate::platform::GuestLocal::new( [first[0] + lane, second[1], third[2]]);
    let far = crate::platform::GuestLocal::new( [first[0] + lane + span, second[1], third[2]]);

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(f32::from_bits(crate::game::layouts::DaEnShell::at(this as usize).unk_7a0().to_bits()));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(f32::from_bits(crate::game::layouts::DaEnShell::at(this as usize).unk_7a4().to_bits()));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(crate::game::layouts::DaEnShell::at(this as usize).unk_7a8().to_bits()));
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(f32::from_bits(crate::game::layouts::DaEnShell::at(this as usize).unk_7ac().to_bits()));

    let mut fraction = crate::platform::GuestLocal::new(read_f32(F32_SDA2_7AD0_F));
    let hit = platform::call6(
        FN_80075FD0_F,
        p32(near.as_ptr() as usize),
        p32(far.as_ptr() as usize),
        p32(fraction.as_mut_ptr() as usize),
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        1,
        0,
    );
    if hit != 0 {
        let half = read_f32(F32_SDA2_7A6C_F);
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(read_f32(F32_SDA2_7A80_F));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(read_f32(F32_SDA2_7A80_F));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(half * (near[0] + *fraction) - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24((half * (near[0] - *fraction)).abs());
    }
}

/// Adopts the source's player/digit byte and resets the three offsets.
///
/// `+0x7C8` receives the sign-extended byte of `source`'s virtual
/// `+0x60 -> +0x6C` record, `+0x38D` the same byte, `+0x78C`/`+0x790`/`+0x794`
/// become `0.0f`, and the class state changes to `0x80353A24` through
/// `+0x60 -> +0xD4`.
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
    let slot = vtable_method(source, 0x60, 0x6C);
    let digit = platform::read_u8(platform::call1(slot, p32(source)) as usize);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7c8(digit as i8 as i32 as u32);
    crate::game::layouts::DActor::at(this as usize).set_owner_player((digit) as i8);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_78c(read_f32(F32_SDA2_7AD0_F));
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_790(read_f32(F32_SDA2_7AD0_F));
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_794(read_f32(F32_SDA2_7AD0_F));

    let switch = vtable_method(this, 0x60, 0xD4);
    platform::call2(switch, p32(this), p32(DAT_80353A24_F));
}

/// Reports whether one of the configured contacts is active.
///
/// The mask byte `+0x34A` selects four tests against the word `+0x274`:
/// - bit `0`: any of `0x15`, and `0x100` clear, answers `1`;
/// - bit `1`: any of `0x2A`, and `0x100` clear, answers `1`;
/// - bit `3`: `0x80070CB0(+0x1EC)` non-zero answers `1`;
/// - bit `2`: any of `0x3C000000`, and `0x40000000` clear, answers `1`.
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
    let flags = crate::game::layouts::DActor::at(this as usize).unk_34a();
    if flags == 0 {
        return 0;
    }

    let word = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
    if flags & 1 != 0 && word & 0x15 != 0 && word & 0x100 == 0 {
        return 1;
    }
    if flags & 2 != 0 && word & 0x2A != 0 && word & 0x100 == 0 {
        return 1;
    }
    if flags & 8 != 0 && platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) != 0 {
        return 1;
    }
    if flags & 4 != 0 && word & 0x3C00_0000 != 0 && word & 0x4000_0000 == 0 {
        return 1;
    }
    0
}

/// Impact responder: moves the actor onto the hit position, posts `0x17B` and
/// installs the hit record at `+0x414`.
///
/// Sequence (observed): the effect position is `{+0xAC, +0xB0 + +0xD4,
/// 5500.0f}` and is written back by `0x800954D0`; the virtual slot
/// `+0x60 -> +0x98` runs; the position is projected by `0x8006A4B0` and
/// `0x80197F00` posts `0x17B`; then `+0x414` receives the `0x8042C1B0` side
/// word (`1.5f` or `-1.5f`), `+0x418..+0x420` the SDA2 floats `3.9f`, `-4.0f`
/// and `-0.24375f`, `+0x424..+0x42C` the three words of the `0x802EE770`
/// descriptor, `+0x430` the side, `+0x431` its `+0x1D` byte (`0xFF`) and
/// `+0x432` is latched to `1`.
///
/// The side is built by `fcmpo` + `cror cr0.EQ,cr0.GT,cr0.EQ` + `mfcr` +
/// `rlwinm` (the merged `GT|EQ` bit) + `cntlzw` + `rlwinm` (rotate right five),
/// so it is `0` exactly when `(+0xAC - +0xB8) >= 0.0f` and `1` for both the
/// negative and the unordered case.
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
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let side = if (x - crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x()) >= read_f32(F32_SDA2_7AD0_F) {
        0u32
    } else {
        1u32
    };

    let mut effect_position = crate::platform::GuestLocal::new([
        x,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        read_f32(F32_SDA2_7A98_F),
    ]);
    platform::call2(
        FN_800954D0_E,
        p32(this),
        p32(effect_position.as_mut_ptr() as usize),
    );

    let flush = vtable_method(this, 0x60, 0x98);
    platform::call1(flush, p32(this));

    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x17B,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(read_f32(TABLE_HIT_COLOURS + side as usize * 4));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(F32_SDA2_6DAC));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(F32_SDA2_6DB0));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(DAT_802EE770_F + 0x10));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(platform::read_u32(DAT_802EE770_F + 0x14));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(DAT_802EE770_F + 0x18));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(side as u8);
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(DAT_802EE770_F + 0x1C) >> 16) as u8);
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Enters the shell's run state: adopts the player digit, selects the contact
/// layer, caches the extents and resets the controller.
///
/// Sequence (observed):
/// 1. `digit = (u8)*(u32 *)(+0x7C8)` is stored to `+0x38D` and the sign-extended
///    digit is resolved to a player record through `0x8005F900`;
/// 2. `+0x391` becomes `0` when `player[0x1035] == 1`, otherwise `1`;
///    `TABLE_8042BB18[+0x391]` (`1` or `2`) is stored to `+0x1E7` and `+0x2D1`;
/// 3. the four extents `+0x164..+0x170` are copied to `+0x7A0..+0x7AC`;
/// 4. when `player[0x1090]` is neither `3` nor `0`, the extents are replaced by
///    `0.0f`, `5.0f`, `7.0f`, `9.0f`;
/// 5. `+0x175 = 9`, `+0x178 |= 0x80`, `0x800D98F0(+0x2DC, 0)`;
/// 6. when `+0x7C0 > 0x60` its value is latched into `+0x7C2`;
/// 7. `+0x77C`, `+0x7B8..+0x7BE` and `+0x45C` are cleared.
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
    let digit = crate::game::layouts::DaEnShell::at(this as usize).unk_7c8() as u8;
    crate::game::layouts::DActor::at(this as usize).set_owner_player((digit) as i8);

    let player = platform::call1(FN_8005F900, digit as i8 as i32 as u32) as usize;
    let layer = if platform::read_u8(player + 0x1035) == 1 {
        0u8
    } else {
        1u8
    };
    platform::write_u8(this + 0x391, layer);
    let contact = platform::read_u8(TABLE_8042BB18_A + layer as usize);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_9f(contact);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_e5(contact);

    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7a0(crate::game::layouts::DActor::at(this as usize).cc().unk_1c());
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7a4(crate::game::layouts::DActor::at(this as usize).cc().unk_20());
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7a8(crate::game::layouts::DActor::at(this as usize).cc().unk_24());
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7ac(crate::game::layouts::DActor::at(this as usize).cc().unk_28());

    let mode = platform::read_u32(player + 0x1090);
    if mode != 3 && mode != 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(read_f32(F32_SDA2_7AD0_F));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(read_f32(F32_SDA2_7A14_A));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(read_f32(F32_SDA2_7AC4_E));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(read_f32(F32_SDA2_7A10_A));
    }

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() | 0x80);
    platform::call2(FN_800D98F0_A, p32(this + 0x2DC), 0);

    let height = crate::game::layouts::DaEnShell::at(this as usize).unk_7c0();
    if height > 0x60 {
        crate::game::layouts::DaEnShell::at(this as usize).set_unk_7c2(height);
    }

    crate::game::layouts::DaEnShell::at(this as usize).set_unk_77c(0);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7b8(0);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7ba(0);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7bc(0);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7be(0);
    crate::game::layouts::DEn::at(this as usize).set_unk_45c(false);
}

/// Leaves the shell's run state: releases the `+0x51C` holder, clears the flag
/// words and rebuilds the controller.
///
/// Sequence (observed):
/// 1. `+0x7CC == 0` runs `0x80065CB0(this)` (clears `+0x134`);
///    otherwise `+0xE8 = TABLE_SDA2_7A08[+0x348]`, a fresh 4-byte holder is
///    allocated by `0x802B9210` and stamped with `0x80305C50`, the previous
///    holder is released through its virtual `+0x08(holder, 1)`, and `+0x51C`
///    receives the new holder (null included);
/// 2. `+0x178 &= 0xFFFFFF4F`, `+0x7CC = 0`, `+0x175 = 0`;
/// 3. `+0x11C`, `+0xF4` and `+0xFC` become `0.0f`, `+0xF8` becomes `-4.0f`;
/// 4. four flag words are masked: `+0x614 &= ~0x049B0400`,
///    `+0x620 &= ~0x000C0000`, `+0x630 &= ~0x009C0400`,
///    `+0x640 &= ~0x000C0000`;
/// 5. `0x8006D090(+0x1EC, this, +0x620, +0x614, +0x630)` re-binds the
///    controller's four flag sources;
/// 6. `+0x284` and `+0x38D` become `0xFF`.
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
    if crate::game::layouts::DaEnShell::at(this as usize).unk_7cc() == 0 {
        platform::call1(FN_80065CB0_A, p32(this));
    } else {
        let lane = crate::game::layouts::DActor::at(this as usize).facing();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_7A08_A + lane as usize * 4));

        let holder = platform::call1(FN_802B9210_A, 4);
        if holder != 0 {
            platform::write_u32(holder as usize, DAT_80305C50_A as u32);
        }
        let previous = platform::read_u32(this + 0x51C);
        if previous != 0 {
            let release = vtable_method(previous as usize, 0, 8);
            platform::call2(release, previous, 1);
        }
        platform::write_u32(this + 0x51C, holder);
    }

    crate::game::layouts::DActor::at(this as usize).cc().set_unk_30(crate::game::layouts::DActor::at(this as usize).cc().unk_30() & 0xFFFF_FF4F);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_7cc(0);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(F32_SDA2_7AD0_F));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(F32_SDA2_7AD0_F));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(F32_SDA2_7A20_A));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(F32_SDA2_7AD0_F));

    crate::game::layouts::DaEnShell::at(this as usize).set_unk_614(crate::game::layouts::DaEnShell::at(this as usize).unk_614() & 0xFB64_FBFF);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_620(crate::game::layouts::DaEnShell::at(this as usize).unk_620() & 0xFFF3_FFFF);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_630(crate::game::layouts::DaEnShell::at(this as usize).unk_630() & 0xFF64_FBFF);
    crate::game::layouts::DaEnShell::at(this as usize).set_unk_640(crate::game::layouts::DaEnShell::at(this as usize).unk_640() & 0xFFF3_FFFF);

    platform::call5(
        FN_8006D090,
        p32(this + 0x1EC),
        p32(this),
        p32(this + 0x620),
        p32(this + 0x614),
        p32(this + 0x630),
    );

    platform::write_u8(this + 0x284, 0xFF);
    crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);
}

/// Shared "shell" tick: class tick, position tick, the two bit-driven resets and
/// the transition into the `WakeupTurn` state.
///
/// Sequence (observed): `0x8006CDE0(this)`, `0x800955F0(this)`, then
/// `flags = 0x80096E60(this)`; bit `0` clears `+0xEC`, bit `2` clears `+0xE8`
/// (both to `0.0f`), and virtual `+0x60 -> +0xD4` is called as
/// `(this, &0x80353B24)`.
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
    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));

    let flags = platform::call1(FN_80096E60_A, p32(this));
    if flags & 1 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7AD0_F));
    }
    if flags & 4 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_7AD0_F));
    }

    let switch = vtable_method(this, 0x60, 0xD4);
    platform::call2(switch, p32(this), p32(STATE_WAKEUP_TURN_A));
}

/// Refreshes the direction byte `+0x348` from the `+0xAC` position probe.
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
    let direction = platform::call2(FN_80096240_A, p32(this), p32(this + 0xAC));
    crate::game::layouts::DActor::at(this as usize).set_facing(direction as u8);
}

/// Shared "carry" tick: class tick, position tick, the two bit-driven resets,
/// then the `+0x2E4` query and its `+0x2E0` release.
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
    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));

    let flags = platform::call1(FN_80096E60_A, p32(this));
    if flags & 1 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7AD0_F));
    }
    if flags & 4 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_7AD0_F));
    }

    let query = vtable_method(this, 0x60, 0x2E4);
    if platform::call1(query, p32(this)) != 0 {
        let release = vtable_method(this, 0x60, 0x2E0);
        platform::call1(release, p32(this));
    }
}

/// Pre-release hook: asks virtual `+0x2F0`, clears the `+0x77C` countdown when
/// it answers, clears `+0x45C` and runs `0x800A16A0(this)`.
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
    let query = vtable_method(this, 0x60, 0x2F0);
    if platform::call1(query, p32(this)) != 0 {
        crate::game::layouts::DaEnShell::at(this as usize).set_unk_77c(0);
    }
    crate::game::layouts::DEn::at(this as usize).set_unk_45c(false);
    platform::call1(FN_800A16A0_A, p32(this));
}

/// Per-frame shell walk: adds the two 16-bit steps to `+0x100`/`+0x102`, then
/// runs the class and position ticks.
///
/// The step pair depends on whether the actor's direction `+0x348` equals the
/// latch `+0x459`:
/// - equal: `+0x100 += 3072`, `+0x102 -= 1024` (for `+0x459 == 0`), i.e. the
///   table entry `{-1024, +1024}` is negated;
/// - different: `+0x100 -= 3072`, `+0x102 += table[+0x459]`.
/// When `+0x45D` is set both steps are multiplied by `0.5` and truncated.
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
    let direction = crate::game::layouts::DEn::at(this as usize).unk_459();
    let table = platform::read_u16(HALF_SDA2_79EC_A + direction as usize * 2) as i16;

    let (mut step_x, mut step_y) = if crate::game::layouts::DActor::at(this as usize).facing() == direction {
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

    if platform::read_u8(this + 0x45D) != 0 {
        let scale = read_f32(F32_SDA2_6EBC_A);
        step_x = ((step_x as f32) * scale) as i32 as i16;
        step_y = ((step_y as f32) * scale) as i32 as i16;
    }

    let x = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16).wrapping_add(step_x);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((x as u16) as i16);
    let y = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16).wrapping_add(step_y);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((y as u16) as i16);

    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));
}

/// Releases `ptr` with the two-step wrapper used as the state destructor.
///
/// `0x8015F800(ptr, 0)` runs first (which never frees, because `0 == 0` is not
/// `> 0`), then `0x802B9280(ptr)` runs when `size > 0`. `ptr` is returned.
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
        platform::call2(FN_8015F800, p32(ptr), 0);
        if size > 0 {
            platform::call1(FN_802B9280, p32(ptr));
        }
    }
    ptr
}

// ---------------------------------------------------------------------------
// Chain walk
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` child links and returns the first node whose child
/// answers non-zero to virtual slot `+0x0C`.
///
/// Each in-frame step loads `child = *(node + 0x30)`, resolves `child`'s vtable
/// (`lwz r12,0x0(child)`), loads slot `+0x0C` and calls it with `child` in `r3`.
/// A non-zero answer returns the *parent* node (`r31` at that point); a zero
/// answer advances `node = child`. After five in-frame steps the body recurses
/// on the sixth child (`bl 0x8003C7F0` at `0x8003C8A8`), so the chain is walked
/// to its end without a loop counter.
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
        let child = platform::read_u32(node + 0x30) as usize;
        let method = vtable_method(child, 0x00, 0x0C);
        if platform::call1(method, p32(child)) != 0 {
            return node;
        }
        node = child;
    }
    platform::in_frame(0x8003_C7F0u32, || s_f_state_virtual_id_da_en_shell_super_id(node))
}

// ---------------------------------------------------------------------------
// Name-tail comparison
// ---------------------------------------------------------------------------

/// Compares the `':'`-tail of a name with the `':'`-tail of the object's own
/// current name.
///
/// Both strings are searched for the separator `0x3A` (`':'`) by `0x802E1C40`;
/// when a separator is found the compared pointer advances past it. The object's
/// name comes from virtual slot `+0x20` (called with the object itself in `r3`).
/// Note that the *object* side always advances by one byte
/// (`addi r3,r3,1` at `0x8003C924`), even when the search returned null, which
/// is how the original behaves and is reproduced literally. The compare itself
/// is `0x802E1AB4`.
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
    let hit = platform::call2(FN_802E1C40, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, current, 0x3A);
    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key as u32) == 0
}

// ---------------------------------------------------------------------------
// `0x802DCBFC` forwarding thunks
// ---------------------------------------------------------------------------

/// Forwards `(b, b, a)` to the unresolved indirect-jump stub `0x802DCBFC`.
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

/// Second `0x802DCBFC` forwarding thunk (`+0x24` sub-object variant).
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
