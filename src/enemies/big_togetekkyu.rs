//! `daEnBigTogetekkyu_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, BigTogetekkyuOther, DActor, DBaseActor, DaEnBigTogetekkyu, FBase, TogetekkyuContact};


/// Main per-frame handler of the `Wm_en_iron` actor.
///
/// Runs the base hooks, refreshes the `+0x1EC` controller, then:
/// * when the `+0x564` latch is set, probes with `0x800957B0` and clears the
///   latch once `+0xEC` is no longer the baseline word;
/// * writes the wall byte at `+0x348` from `+0xAC - +0xB8` and the baseline;
/// * while the controller reports no pad input, clamps `+0x11C`; otherwise
///   plays the landing smoke, reflects `+0xE8` through [`big_togetekkyu_spawn_wm_en_iron_effect_80a151f0`], clears
///   `+0xEC` and updates [`big_togetekkyu_set_accel_and_speed_target_by_slope_80a15490`];
/// * dispatches the two `0x15 << dir` action bits to [`noop_80a151e0`] and
///   [`big_togetekkyu_reverse_facing_and_turn_sound_80a15310`] after [`big_togetekkyu_roll_angle_by_distance_moved_80a153e0`] has run the wobble;
/// * sends the `0x2D5` footstep request when `+0xE8` is not the baseline.
///
/// # Original
/// - Ghidra: `FUN_80a14e80` at `0x80A14E80` (572 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14e80_FUN_80a14e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Many field writes, up to two sound requests and the `+0x1EC` controller
/// updates.
///
/// # Safety
/// `this` and the controller at `+0x1EC` must be live; the sound manager at
/// `0x80429D60` must be valid. The effect helpers write through the local
/// position buffers.
///
/// # Confidence
/// medium - every branch, mask, table base and call is literal; the semantic
/// role of the `0x15` action mask and of the `0x800957B0` probe is inferred.
pub unsafe fn da_en_big_togetekkyu_execute_state_move(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    // observed: 0x8006CD90 prints no argument for the same r3 reason.
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let gathered = call1(D_BC_IS_FOOT, act.bc().addr);
    togetekkyu.set_unk_560(gathered);
    call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);

    if togetekkyu.latch() != 0 {
        let _ = call4_f64_f64_f64(
            D_EN_BOUND,
            read_f32(crate::platform::rel(DAT_80B2B104)) as f64,
            read_f32(crate::platform::rel(DAT_80B2B0E4)) as f64,
            read_f32(crate::platform::rel(DAT_80B2B108)) as f64,
            this as u32,
        );
        if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().y() {
            togetekkyu.set_latch(0);
        }
    }

    // The cror tests greater or equal, so unordered also selects side 1.
    let dx = body.pos().x() - body.prev_pos().x();
    let wall = !(dx >= read_f32(crate::platform::rel(DAT_80B2B0EC)));
    crate::game::layouts::DActor::at(this as usize).set_facing(wall as u8);

    if call1(D_BC_IS_FOOT, act.bc().addr) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(DAT_80B2B0EC)));
    } else {
        if togetekkyu.unk_560() == 0 {
            let volume = big_togetekkyu_scaled_max_abs_speed_80a14de0(this);
            let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 16]);
            let sound_object = platform::read_u32(DAT_80429D60);
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                position.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call5(
                FN_80198FC0,
                sound_object,
                0x2D6,
                position.as_mut_ptr() as u32,
                // observed: `extsh r6,r30` at 0x80A14F7C - the volume is a `s16` argument.
                (volume as i16) as i32 as u32,
                0,
            );
            platform::in_frame(crate::platform::rel(0x80A1_5260u32), || {
                big_togetekkyu_spawn_landing_smoke_80a15260(this)
            });
            togetekkyu.set_latch(1);
        }
        if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().x() {
            platform::in_frame(crate::platform::rel(0x80A1_51F0u32), || {
                big_togetekkyu_spawn_wm_en_iron_effect_80a151f0(this)
            });
        }
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2B0EC)));
        platform::in_frame(crate::platform::rel(0x80A1_5490u32), || {
            big_togetekkyu_set_accel_and_speed_target_by_slope_80a15490(this)
        });
    }

    if call2(
        D_BC_CHECK_HEAD,
        act.bc().addr,
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    ) != 0
    {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DAT_80B2B0EC)));
    }
    call2(D_BC_CHECK_WALL, act.bc().addr, 0);
    call2(D_BC_CHECK_WALL, togetekkyu.aux_object_addr(), 0);

    let direction = crate::game::layouts::DActor::at(this as usize).facing() as u32;
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x15u32.checked_shl(direction & 63).unwrap_or(0) != 0 {
        if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
            togetekkyu.set_latch(1);
        }
        noop_80a151e0();
        platform::in_frame(crate::platform::rel(0x80A1_5310u32), || {
            big_togetekkyu_reverse_facing_and_turn_sound_80a15310(this)
        });
    }

    platform::in_frame(crate::platform::rel(0x80A1_53E0u32), || {
        big_togetekkyu_roll_angle_by_distance_moved_80a153e0(this)
    });

    if read_f32(crate::platform::rel(DAT_80B2B0EC)) != crate::game::layouts::DBaseActor::at(this as usize).speed().x() {
        let volume = big_togetekkyu_scaled_max_abs_speed_80a14de0(this);
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
        let sound_object = platform::read_u32(DAT_80429D60);
        let sound_actor_id = platform::read_u32(this);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call6(
            FN_801995A0,
            sound_object,
            0x2D5,
            sound_actor_id,
            position.as_mut_ptr() as u32,
            // observed: `extsh r7,r30` at 0x80A1508C - the volume is a `s16` argument.
            (volume as i16) as i32 as u32,
            0,
        );
    }
}


/// Allocates and constructs one `Wm_en_iron` actor (size `0x798`).
///
/// Installs class vtable `0x80B36040`, initialises the model holder at
/// `+0x524`, the animation holder at `+0x544`, the `8006CF40` object at
/// `+0x56C` and the polymorphic effect helper at `+0x65C` (temporary vtable
/// `0x8032989C`, then its `+0x98` slot). All spawn-state words at
/// `+0x770..+0x780` are cleared.
///
/// # Original
/// - Ghidra: `FUN_80a14700` at `0x80A14700` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14700_FUN_80a14700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x798` bytes and runs four sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - the size, vtable, sub-object offsets and cleared words are all
/// literal.
pub unsafe fn da_en_big_togetekkyu_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x798) as usize;
    let base_togetekkyu = DaEnBigTogetekkyu::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VT_80B36040) as u32);
        call1(D_HEAP_ALLOCATOR_CT, base_togetekkyu.model_loader_addr());
        base_togetekkyu.set_model(0);
        call1(SMDL_CT, base_togetekkyu.anim_holder_addr());
        call1(D_BC_CT, base_togetekkyu.aux_object_addr());

        let helper = base_togetekkyu.effect_helper_addr() as usize;
        call1(EFFECT_CT, helper as u32);
        base_togetekkyu.set_unk_770(0);
        base_togetekkyu.set_unk_774(0);
        base_togetekkyu.set_unk_778(0);
        base_togetekkyu.set_unk_779(0);
        base_togetekkyu.set_unk_77c(0);
        base_togetekkyu.set_unk_780(0);
        // observed: -0x7FCD6764 is the temporary effect-helper vtable.
        platform::write_u32(helper, VT_8032989C as u32);
        let vtable = platform::read_u32(helper) as usize;
        call1(platform::read_u32(vtable + vslot::EGG_EFFECT_RESET) as usize, helper as u32);
    }
    base
}

/// Spawn initialiser of the `Wm_en_iron` actor.
///
/// Rejects the spawn through `0x80162510` unless [`big_togetekkyu_check_spawn_gate_80a14a60`] accepts it,
/// then builds the model ([`big_togetekkyu_bind_iron_ball_model_80a14940`]) and seeds every motion word:
/// zero spread at `+0xDC..+0xE4`, angle window `0 .. 0x2000`, the three
/// `0x318/0x31C` and `0x320/0x324` scale pairs, the `0x338/0x33C` and
/// `0x340/0x344` height pairs, and the `0xD0..0xD8` speed triple. It then
/// installs the `+0x148` and `+0x1EC` controller helpers and enters the
/// `0x80B6F258` state.
///
/// # Original
/// - Ghidra: `FUN_80a147c0` at `0x80A147C0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a147c0_FUN_80a147c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - freshly allocated `Wm_en_iron` actor.
///
/// # Returns
/// 1 when the spawn is accepted, 0 when it is rejected.
///
/// # Side effects
/// Many field writes plus the model bind; may retire the actor through
/// `0x80162510`.
///
/// # Safety
/// `this` must be a live actor, the model archive open and the named state
/// descriptor valid. `0x8006D090` writes through the three data pointers.
///
/// # Confidence
/// medium - every call, lane and table index is literal; the roles of the
/// duplicated scale/height pairs are inferred from the seed pattern.
pub unsafe fn da_en_big_togetekkyu_create(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    // observed: the export prints `FUN_80a149f0()` with no argument because
    // r3 still holds `this`; the Rust call passes it explicitly.
    platform::in_frame(crate::platform::rel(0x80A1_49F0u32), || big_togetekkyu_set_facing_from_spawn_flags_80a149f0(this));

    if platform::in_frame(crate::platform::rel(0x80A1_4A60u32), || big_togetekkyu_check_spawn_gate_80a14a60(this)) == 0 {
        call1(F_BASE_DELETE_REQUEST, this as u32);
        return 0;
    }

    platform::in_frame(crate::platform::rel(0x80A1_4940u32), || big_togetekkyu_bind_iron_ball_model_80a14940(this));

    // observed: these are single data words loaded once and fanned out. The
    // `0xE4` and `0xEC` words are also compared as floats elsewhere.
    let zero_seed = platform::read_u32(crate::platform::rel(DAT_80B2B0E4));
    let base_seed = platform::read_u32(crate::platform::rel(DAT_80B2B0EC));
    let left_seed = platform::read_u32(crate::platform::rel(DAT_80B2B0F0));
    let lateral_seed = platform::read_u32(crate::platform::rel(DAT_80B2B0F4));
    let height_seed = platform::read_u32(DAT_8042BB0C);
    let vertical = read_f32(crate::platform::rel(DAT_80B2B0E8)) + read_f32(DAT_8042BB08);

    body.angle().set_y(0);
    body.angle().set_z(0x2000);
    body.scale().set_x(f32::from_bits(zero_seed));
    body.scale().set_y(f32::from_bits(zero_seed));
    body.scale().set_z(f32::from_bits(zero_seed));
    // stfs f4,f4,f3,f3 also populates the local bounds at r1+8.
    let bounds = platform::GuestLocal::at_frame(8, [height_seed, height_seed, vertical.to_bits(), vertical.to_bits()]);
    let _ = bounds.as_ptr();
    act.visible_offset().set_x(f32::from_bits(base_seed));
    act.visible_offset().set_y(f32::from_bits(base_seed));
    act.visible_size().set_x(f32::from_bits(left_seed));
    act.visible_size().set_y(f32::from_bits(left_seed));
    act.set_unk_338(f32::from_bits(height_seed));
    act.set_unk_33c(f32::from_bits(height_seed));
    act.set_unk_340(vertical);
    act.set_unk_344(vertical);
    body.center_offset().set_x(f32::from_bits(base_seed));
    body.center_offset().set_y(f32::from_bits(lateral_seed));
    body.center_offset().set_z(f32::from_bits(base_seed));

    call3(
        D_CC_SET,
        act.cc().addr,
        this as u32,
        crate::platform::rel(0x80B2_B098),
    );
    act.cc().set_unk_9e(1);
    call1(D_CC_ENTRY, act.cc().addr);
    call5(
        D_BC_SET,
        act.bc().addr,
        this as u32,
        crate::platform::rel(0x80B2_B078),
        crate::platform::rel(0x80B2_B068),
        crate::platform::rel(0x80B2_B088),
    );
    call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);

    let gathered = call1(D_BC_IS_FOOT, act.bc().addr);
    togetekkyu.set_unk_560(gathered);
    let second = call1(D_BC_IS_FOOT, act.bc().addr);
    togetekkyu.set_latch((second == 0) as u8);

    call2(
        vmethod(this, VPTR, 0xD4),
        this as u32,
        crate::platform::rel(DESC_80B6F258) as u32,
    );
    1
}
/// Binds the `g3d/iron_ball.brres` model to the `Wm_en_iron` actor.
///
/// Opens the `0x20`-byte archive slot at `+0x524`, loads
/// `g3d/iron_ball.brres`, looks up the `iron_ball` and `iron_ballBig` nodes
/// and builds the `+0x544` animation holder with `0x8016A3A0`.
///
/// # Original
/// - Ghidra: `FUN_80a14940` at `0x80A14940` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14940_FUN_80a14940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor being bound.
///
/// # Side effects
/// Allocates the model, writes `+0x540`, runs the `+0x544` constructor and
/// closes the archive slot.
///
/// # Safety
/// The archive at `0x8042A038` must be open and the holders writable.
///
/// # Confidence
/// high - the archive name, both node names, the holder offset and the six
/// constructor arguments are literal.
pub unsafe fn big_togetekkyu_bind_iron_ball_model_80a14940(this: usize) {
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        togetekkyu.model_loader_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B35FF0) as u32,
        crate::platform::rel(STR_80B35FDC) as u32,
    );
    togetekkyu.set_model(model);

    let mut body = crate::platform::GuestLocal::at_frame(8, [call2(RES_FILE_GET_RES_MDL, (this + DaEnBigTogetekkyu::OFFSET_MODEL) as u32, crate::platform::rel(STR_80B35FFC) as u32)]);
    call6(
        SMDL_CREATE,
        togetekkyu.anim_holder_addr(),
        body.as_mut_ptr() as u32,
        togetekkyu.model_loader_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, togetekkyu.anim_holder_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, togetekkyu.model_loader_addr());
}

/// Chooses the actor's facing byte from the spawn flags.
///
/// Spawn bits `[4..6)` (mask 3) select: 0 means facing right (`+0x348 = 1`),
/// 1 means facing left (`+0x348 = 0`), anything else asks the `0x80096240`
/// direction helper using the actor position at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80a149f0` at `0x80A149F0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a149f0_FUN_80a149f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose facing byte at `+0x348` is set.
///
/// # Side effects
/// Writes one byte at `+0x348`.
///
/// # Safety
/// `this` must be a live actor with a readable position at `+0xAC`.
///
/// # Confidence
/// high - the mask, both constants and the helper branch are literal.
pub unsafe fn big_togetekkyu_set_facing_from_spawn_flags_80a149f0(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let mode = (fbase.params() >> 4) & 3;
    let facing = match mode {
        0 => 1,
        1 => 0,
        _ => call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr) as u8,
    };
    act.set_facing(facing);
}

/// Gate that decides whether the `Wm_en_iron` spawn may proceed.
///
/// The top-level scene gate (`0x80429D19`) and the two flag words at
/// `0x8042A078/0x80429D24` and `0x80429D20` suppress the spawn. Otherwise the
/// actor's spawn bit 8 disables the ground test, or `0x80064740` is asked for
/// a contact position whose first component is compared with the `0x80B2B0EC`
/// baseline and with the actor's facing byte.
///
/// # Original
/// - Ghidra: `FUN_80a14a60` at `0x80A14A60` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14a60_FUN_80a14a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - candidate `Wm_en_iron` actor.
///
/// # Returns
/// 1 when the spawn is allowed, 0 otherwise.
///
/// # Side effects
/// None; `0x80064740` only fills the local contact vector.
///
/// # Safety
/// `this` must be readable at `+0x04`; the global flag words must be mapped.
///
/// # Confidence
/// medium - the gate words, mask and comparison are literal; what the flag
/// words at `0x8042A078` mean is not established.
pub unsafe fn big_togetekkyu_check_spawn_gate_80a14a60(this: usize) -> u32 {
    let act = DActor::at(this);
    let fbase = FBase::at(this);
    let allowed = platform::read_u8(DAT_80429D19) == 0
        || (platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & platform::read_u32(DAT_80429D24) == 0
            && platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(DAT_80429D20) == 0);
    if !allowed {
        return 0;
    }

    if (fbase.params() >> 8) & 1 == 0 {
        return 1;
    }

    let mut contact = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 4]);
    let probe = call2(D_ACTOR_SEARCH_NEAR_PLAYER, this as u32, contact.as_mut_ptr() as u32);
    let below = (probe == 0 || contact[0] < read_f32(crate::platform::rel(DAT_80B2B0EC))) as u8;
    if below == act.facing() {
        1
    } else {
        0
    }
}

/// Contact response of the `Wm_en_iron` actor.
///
/// Reads the other actor from `param_3 + 4` and compares the two `x + 0xD0`
/// sums with `0x80064A30`. Only when the other actor's id word (`+8`) is
/// `0x5A` does it test whether the comparison byte matches the sign of its own
/// `+0xE8` speed: on a match it reflects `+0xE8`, flips the facing byte at
/// `+0x348` and, once per actor pair (guarded by `+0x568`), spawns sound
/// `0x2D6` and marks both actors.
///
/// # Original
/// - Ghidra: `FUN_80a14b30` at `0x80A14B30` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14b30_FUN_80a14b30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
/// * `_param_2` - unused by the export; kept for call-site parity.
/// * `info` - contact record whose `+4` word points at the other actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// May write `+0xE8`, `+0x348`, `+0x568` of both actors and request a sound.
///
/// # Safety
/// The contact record, both actors and the sound manager at `0x80429D60` must
/// be valid.
///
/// # Confidence
/// medium - every comparison, negation and store is literal; the `0x5A` id and
/// the meaning of the `0x80064A30` comparison byte are inferred from the
/// `countLeadingZeros` form.
pub unsafe fn da_en_big_togetekkyu_hit_callback_shell(this: usize, _param_2: u32, info: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let contact = TogetekkyuContact::at(info);
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    let other = contact.other() as usize;
    let other_obj = BigTogetekkyuOther::at(other as usize);
    let other_fbase = FBase::at(other as usize);
    let other_body = DBaseActor::at(other as usize);
    let comparison = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (other_body.pos().x() + other_body.center_offset().x()) as f64,
        (body.pos().x() + body.center_offset().x()) as f64,
    );

    if other_fbase.profile_name() == 0x5A {
        // observed: countLeadingZeros((uint)(0x80B2B0EC <= speed)) selects the
        // expected comparison byte; 1 is "negative", 0 is "positive".
        let rising = (body.speed().x() >= read_f32(crate::platform::rel(DAT_80B2B0EC))) as u32;
        let expected = (rising.leading_zeros() >> 5) & 0xFF;
        if comparison & 0xFF == expected {
            body.speed().set_x(-body.speed().x());
            act.set_facing(act.facing() ^ 1);
            if togetekkyu.pair_guard() == 0 {
                let volume = big_togetekkyu_scaled_max_abs_speed_80a14de0(this);
                let mut position = crate::platform::GuestLocal::new( [0u8; 8]);
                call2(
                    D_AUDIO_CVT_SND_OBJCT_POS,
                    position.as_mut_ptr() as u32,
                    body.pos().addr,
                );
                call5(
                    FN_80198FC0,
                    platform::read_u32(DAT_80429D60),
                    0x2D6,
                    position.as_mut_ptr() as u32,
                    // observed: `extsh r6,r31` at 0x80A14BF4 - the volume is a `s16` argument.
                    (volume as i16) as i32 as u32,
                    0,
                );
                togetekkyu.set_pair_guard(1);
                other_obj.set_unk_568(1);
            }
        }
    }
    1
}

/// Steps the `+0x544` animation holder and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a14c90` at `0x80A14C90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14c90_FUN_80a14c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls vtable slot `+0x14` of the holder at `+0x544`.
///
/// # Safety
/// The holder must be live with a readable vtable.
///
/// # Confidence
/// medium - the slot is literal; the export omits the argument because `r3`
/// already holds the holder address.
pub unsafe fn da_en_big_togetekkyu_draw(this: usize) -> u32 {
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    let holder = togetekkyu.anim_holder_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    // observed: the export prints no argument; r3 still holds `holder`.
    call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
    1
}

/// Converts the actor's larger absolute speed into the sound-volume argument
/// used by the `0x2D6` requests.
///
/// # Original
/// - Ghidra: `FUN_80a14de0` at `0x80A14DE0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a14de0_FUN_80a14de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor with the two speeds at `+0xE8` and `+0xEC`.
///
/// # Returns
/// `(int)(0x80B2B0FC * max(|+0xEC|, |+0xE8|))`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable at `+0xE8` and `+0xEC`.
///
/// # Confidence
/// high - both absolute values, the maximum and the scale are literal.
pub unsafe fn big_togetekkyu_scaled_max_abs_speed_80a14de0(this: usize) -> i32 {
    let body = DBaseActor::at(this);
    let mut magnitude = body.speed().y().abs();
    let vertical = body.speed().x().abs();
    if magnitude <= vertical {
        magnitude = vertical;
    }
    (read_f32(crate::platform::rel(DAT_80B2B0FC)) * magnitude) as i32
}

/// Empty hook of the `Wm_en_iron` state machine.
///
/// The export is a four-byte `blr`: no reads, no writes, no calls. It exists
/// only because one of the action-bit branches names it.
///
/// # Original
/// - Ghidra: `FUN_80a151e0` at `0x80A151E0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a151e0_FUN_80a151e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the export body is a bare `return`.
pub unsafe fn noop_80a151e0() {}

/// Spawns the `Wm_en_iron` effect at the actor's position.
///
/// Builds the position from `+0xAC`, `+0xB0 - 0x80B2B120` and `0x80B2B124`,
/// then calls the `+0x65C` helper's `+0xA0` slot with the `Wm_en_iron` effect
/// name and no owner.
///
/// # Original
/// - Ghidra: `FUN_80a151f0` at `0x80A151F0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a151f0_FUN_80a151f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Requests one effect through the helper at `+0x65C`.
///
/// # Safety
/// The helper and its vtable must be valid; the position fields readable.
///
/// # Confidence
/// high - the three position words, the slot offset and the effect name are
/// literal.
pub unsafe fn big_togetekkyu_spawn_wm_en_iron_effect_80a151f0(this: usize) {
    let body = DBaseActor::at(this);
    let togetekkyu = DaEnBigTogetekkyu::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        (body.pos().y() - read_f32(crate::platform::rel(DAT_80B2B120))).to_bits(),
        platform::read_u32(crate::platform::rel(DAT_80B2B124)),
    ]);
    let helper = togetekkyu.effect_helper_addr() as usize;
    let vtable = platform::read_u32(helper) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        helper as u32,
        crate::platform::rel(STR_80B3600C) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Spawns the landing smoke of the `Wm_en_iron` actor.
///
/// Selects `Wm_en_sndlandsmk_s` when the controller's `0x80070720` value is
/// `0xC`, otherwise `Wm_en_landsmoke_s`, and submits it with a 12-byte
/// position and a 12-byte filler vector built from `0x80B2B128`.
///
/// # Original
/// - Ghidra: `FUN_80a15260` at `0x80A15260` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15260_FUN_80a15260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Requests one effect through `0x8016C890`.
///
/// # Safety
/// `this` and its controller at `+0x1EC` must be readable.
///
/// # Confidence
/// medium - both names, the `0xC` selector and the payload words are literal;
/// the meaning of `0x80070720`'s value is inferred.
pub unsafe fn big_togetekkyu_spawn_landing_smoke_80a15260(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        (body.pos().y() - read_f32(crate::platform::rel(DAT_80B2B120))).to_bits(),
        platform::read_u32(crate::platform::rel(DAT_80B2B124)),
    ]);
    let mut filler = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(DAT_80B2B128)); 3]);
    let effect = if call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16 == 0xC {
        crate::platform::rel(STR_80B36018)
    } else {
        crate::platform::rel(STR_80B3602C)
    };
    call5(
        M_EF_CREATE_EFFECT,
        effect as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        filler.as_mut_ptr() as u32,
    );
}

/// Reverses the actor's horizontal motion and spawns its turn sound.
///
/// Flips the facing byte at `+0x348`, scales `+0xE8` by the table entry at
/// `0x80B2B130 + (spawn >> 10 & 4)` and mirrors `+0xF4`, then requests sound
/// `0x2D6` through [`big_togetekkyu_scaled_max_abs_speed_80a14de0`]'s volume.
///
/// # Original
/// - Ghidra: `FUN_80a15310` at `0x80A15310` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15310_FUN_80a15310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0xF4`, `+0x348` and requests one sound.
///
/// # Safety
/// `this` must be live; the sound manager at `0x80429D60` must be valid.
///
/// # Confidence
/// high - the index mask, the sign split and the scale are literal.
pub unsafe fn big_togetekkyu_reverse_facing_and_turn_sound_80a15310(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let offset = ((fbase.params() >> 10) & 4) as usize;
    let scale = read_f32(crate::platform::rel(DAT_80B2B130) + offset);
    let facing = act.facing() ^ 1;
    act.set_facing(facing);

    let magnitude = (body.speed().x() * scale).abs();
    if facing == 0 {
        body.speed().set_x(magnitude);
        body.speed_target().set_x(body.speed_target().x().abs());
    } else {
        body.speed().set_x(-magnitude);
        body.speed_target().set_x(-body.speed_target().x().abs());
    }

    let volume = big_togetekkyu_scaled_max_abs_speed_80a14de0(this);
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    let sound_object = platform::read_u32(DAT_80429D60);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        body.pos().addr,
    );
    call5(
        FN_80198FC0,
        sound_object,
        0x2D6,
        position.as_mut_ptr() as u32,
        volume as u32,
        0,
    );
}

/// Adds a random wobble to the actor's roll angle at `+0x104`.
///
/// Updates `+0xAC/+0xB8` with `0x801C1650`, scales `0x802BE470`'s absolute
/// result by `0x80B2B138 * 0x80B2B108`, and adds or subtracts that angle
/// depending on whether `+0xAC - +0xB8` is below the baseline word.
///
/// # Original
/// - Ghidra: `FUN_80a153e0` at `0x80A153E0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a153e0_FUN_80a153e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Writes `+0xB8` (through `0x801C1650`) and the roll word at `+0x104`.
///
/// # Safety
/// `this` must be live; the math library routines must be callable.
///
/// # Confidence
/// medium - the arithmetic and both data words are literal; the identity of
/// `0x802BE470` is inferred from the absolute-value use.
pub unsafe fn big_togetekkyu_roll_angle_by_distance_moved_80a153e0(this: usize) {
    let body = DBaseActor::at(this);
    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call2_ret_f32(PSVEC_SQUARE_DISTANCE, body.pos().addr, body.prev_pos().addr);
    let sqrt = crate::platform::guest_fn!(MATH_SQRT, fn(f32) -> f32);

    // observed: `fmuls f2,|root|,[0x80B2B108]` then `fmuls f0,[0x80B2B138],f2`.
    let wobble = (read_f32(crate::platform::rel(DAT_80B2B138))
        * (sqrt(squared).abs() * read_f32(crate::platform::rel(DAT_80B2B108)))) as i32 as i16;
    let current = body.angle().z() as u16;
    if body.pos().x() - body.prev_pos().x() >= read_f32(crate::platform::rel(DAT_80B2B0EC)) {
        body.angle().set_z((current.wrapping_sub(wobble as u16)) as i16);
    } else {
        body.angle().set_z((current.wrapping_add(wobble as u16)) as i16);
    }
}

/// Chooses the actor's animation phase word from the controller.
///
/// `0x80070760` selects one of the `0x80B2B13C` words for `+0x11C`. With
/// spawn mode 0, a non-zero phase also takes the `0x80B2B0D8` entry for
/// `+0xF4`; with any other spawn mode the word comes from the
/// `[direction][mode]` table at `0x80B2B0C0`.
///
/// # Original
/// - Ghidra: `FUN_80a15490` at `0x80A15490` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15490_FUN_80a15490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `Wm_en_iron` actor.
///
/// # Side effects
/// Writes `+0x11C` and possibly `+0xF4`; advances the controller twice.
///
/// # Safety
/// `this` and the controller at `+0x1EC` must be live; both tables must be
/// readable.
///
/// # Confidence
/// medium - both table bases and the index expressions are literal; the roles
/// of the phase and the mode are inferred from their use.
pub unsafe fn big_togetekkyu_set_accel_and_speed_target_by_slope_80a15490(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let phase = call1(D_BC_GET_SAKA_TYPE, act.bc().addr) as u8;
    let _ = call1(D_BC_GET_SAKA_DIR, act.bc().addr);
    let mode = fbase.params() & 3;

    body.set_accel(f32::from_bits(crate::game::layouts::AgTblDat80b2b13c::at(crate::platform::rel(DAT_80B2B13C)).item_0(phase as usize)));

    if mode == 0 {
        if phase != 0 {
            let index = call1(D_BC_GET_SAKA_DIR, act.bc().addr) as usize;
            body.speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2B0D8) + index * 4)));
        }
    } else {
        let direction = act.facing() as usize;
        body.speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(TBL_80B2B0C0) + direction * 4 + mode as usize * 8)));
    }
}

/// Normalises a state/name descriptor: builds its name object and, for a
/// positive mode, hands it to the engine's second callback.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_big_icicle_destruct`]; this is the first entry of
/// the `big_renga_block` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a15870` at `0x80A15870` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15870_FUN_80a15870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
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
pub unsafe fn release_object_and_free_80a15870(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`release_object_and_free_80a15870`].
///
/// # Original
/// - Ghidra: `FUN_80a158d0` at `0x80A158D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a158d0_FUN_80a158d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same two calls as [`release_object_and_free_80a15870`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`release_object_and_free_80a15870`].
pub unsafe fn s_f_state_virtual_id_da_en_big_togetekkyu_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80357BF4` in the `main.dol` data
/// section.
///
/// # Original
/// - Ghidra: `FUN_80a15930` at `0x80A15930` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15930_FUN_80a15930.c`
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
pub unsafe fn return_data_80357bf4_80a15930() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`icicle_big_find_chain_node_before_vslot_0c_hit_80a13750`].
///
/// # Original
/// - Ghidra: `FUN_80a15a20` at `0x80A15A20` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15a20_FUN_80a15a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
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
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_big_togetekkyu_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a15b00` at `0x80A15B00` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15b00_FUN_80a15b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_big_togetekkyu_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder; the first of the block's two 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80a15bc0` at `0x80A15BC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15bc0_FUN_80a15bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_togetekkyu_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_big_togetekkyu_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a15bf0` at `0x80A15BF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15bf0_FUN_80a15bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_big_togetekkyu_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
