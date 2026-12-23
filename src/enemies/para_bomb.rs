//! `daEnParaBomhei_c`: 16 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `para_drop` state of the parachute.
///
/// The `para_drop` clip is bound to the `+0x7A4` holder over the `+0x764`
/// model, blended at weight `0.0` and then forced to `1.0`; the velocity block
/// is cleared and `+0xEC` starts at `-0.4`. The `+0x818` scale vector is set to
/// `1.0`, the lean state is reset to direction `0` with a `0x110` delta and the
/// yaw `+0x102` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80adc920` at `0x80ADC920` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc920_FUN_80adc920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes the velocity, scale and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded and the holders bound.
///
/// # Confidence
/// high - the clip name, every constant and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_fall(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_DROP_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x7A4) as u32,
        (this + 0x764) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        0.0,
        (this + 0x764) as u32,
        (this + 0x7A4) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x7A4) as u32);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_DOWN)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    write_f32(this + 0x818, read_f32(crate::platform::rel(W111_ONE)));
    write_f32(this + 0x81C, read_f32(crate::platform::rel(W111_ONE)));
    write_f32(this + 0x820, read_f32(crate::platform::rel(W111_ONE)));
    platform::write_u8(this + 0x7E0, 0);
    platform::write_u16(this + 0x7E2, 0x110);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Frame step of the deployed parachute.
///
/// The `+0x764` holder is ticked, the lean/yaw stepper [`fn_80adc5f0`] runs, the
/// new roll is pushed into the history ring, and `+0xAC` is rebuilt from the
/// base x `+0x824` plus `14.0 * roll / 4096.0`. [`fn_80adc720`] then springs the
/// height, the base physics step runs, and the yaw/pitch pair is copied to
/// `+0x7E8`/`+0x7EA` (the pitch is the negated quarter of the `+0x800` sway).
/// A contact on the `+0x1EC` body switches the actor to `0x80B76C68`.
///
/// # Original
/// - Ghidra: `FUN_80adca00` at `0x80ADCA00` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adca00_FUN_80adca00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Ticks the holder, rewrites `+0xAC`/`+0xEC`, copies two angles and may change
/// state.
///
/// # Safety
/// The holder at `+0x764` and the physics body at `+0x1EC` must be live.
///
/// # Confidence
/// medium - every store and the ground probe are literal; the `f64` argument of
/// [`fn_80adc720`] is the `+0xAC` value left in `f1` by the store above it, as
/// the export prints the call without an argument.
pub unsafe fn da_en_para_bomhei_execute_state_fall(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x764) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x764) as u32,
    );

    platform::in_frame(crate::platform::rel(0x80AD_C5F0u32), || fn_80adc5f0(this));
    fn_80adc790(this, crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16);

    let roll = f64::from(crate::game::layouts::DBaseActor::at(this as usize).angle().z());
    let ratio = (roll as f32) / read_f32(crate::platform::rel(W111_PARA_ROLL_SPAN));
    let x = read_f32(this + 0x824)
        + read_f32(crate::platform::rel(W111_PARA_ROLL_SWING)) * ratio;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);

    // observed: `f1` still holds the `fdivs` ratio, not the new x.
    fn_80adc720(f64::from(ratio), this);

    call1(FN_800955F0, this as u32);
    platform::write_u16(this + 0x7E8, crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16);
    platform::write_u16(
        this + 0x7EA,
        (read_i16(this + 0x800) >> 2).wrapping_neg() as u16,
    );
    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(W111_ONE))), this as u32, (this + 0xAC) as u32);

    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76C68));
    }
}

/// Enters the `para_receive` state of the parachute.
///
/// The `para_receive` clip is bound with the "loop once" flag `1`, blended at
/// `0.0` and then forced to `1.0`. The velocity block, both angles and the
/// pitch/roll pair are cleared, and `+0x7DC` is set so that
/// [`fn_80adc440`] starts refreshing the holder matrix.
///
/// # Original
/// - Ghidra: `FUN_80adcb00` at `0x80ADCB00` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcb00_FUN_80adcb00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip and clears the velocity, angle and lean words.
///
/// # Safety
/// The model at `+0x760` must be loaded.
///
/// # Confidence
/// high - the clip name, the flag and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_para_end(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_RECEIVE_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x7A4) as u32,
        (this + 0x764) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        0.0,
        (this + 0x764) as u32,
        (this + 0x7A4) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x7A4) as u32);

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    platform::write_u16(this + 0x7E8, 0);
    platform::write_u16(this + 0x7EA, 0);
    platform::write_u32(this + 0x7DC, 1);
}

/// Frame step while the parachute is still attached.
///
/// The `+0x764` holder is ticked, the three base steps run, and a non-zero
/// `0x80070CB0` answer on the `+0x1EC` body clears the vertical speed. The
/// position is then snapped with a `1.0` ground probe, and a finished
/// `para_receive` clip (`0x80169020` on `+0x7A4`) clears `+0x7DC` and switches
/// the actor to `0x80B76CA8`.
///
/// # Original
/// - Ghidra: `FUN_80adcbc0` at `0x80ADCBC0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adcbc0_FUN_80adcbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// May clear `+0xEC`, writes the position and may change state.
///
/// # Safety
/// The holders and the physics body must be live.
///
/// # Confidence
/// high - the four calls, the `+0xEC` store and both branches are literal.
pub unsafe fn da_en_para_bomhei_execute_state_para_end(this: usize) {
    let holder_vtable = platform::read_u32(this + 0x764) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (this + 0x764) as u32,
    );

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    call1(FN_80096F60, this as u32);

    if call1(FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    }

    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(W111_ONE))), this as u32, (this + 0xAC) as u32);

    if call1(FN_80169020, (this + 0x7A4) as u32) != 0 {
        platform::write_u32(this + 0x7DC, 0);
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76CA8));
    }
}

/// Enters the `walk` state of the parachute.
///
/// The `walk` clip is bound to the `+0x588` holder over the `+0x548` model and
/// blended at `2.0`, then forced to `1.0`. The deploy latch is cleared, the
/// side byte is refreshed with the base direction query `0x80096240` and the
/// roll and velocity block are cleared.
///
/// # Original
/// - Ghidra: `FUN_80adcc80` at `0x80ADCC80` (176 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80adcc80_FUN_80adcc80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Binds one clip, writes `+0x7DC`, `+0x348`, `+0x104` and the velocity block.
///
/// # Safety
/// The model at `+0x760` and the `+0x548` record must be bound.
///
/// # Confidence
/// high - the clip name, the weight and every store are literal.
pub unsafe fn da_en_para_bomhei_initialize_state_land_on(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( call2(FN_8023A0B0,
        (this + 0x760) as u32,
        crate::platform::rel(W111_PARA_WALK_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        ((clip.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_PARA_WALK_WEIGHT))),
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_ONE))), (this + 0x588) as u32);

    platform::write_u32(this + 0x7DC, 0);
    let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32);
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_PARA_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_PARA_ZERO)));
}


/// Constructs the `0x840`-byte actor with two identical holder layers.
///
/// The base constructor runs and the interim vtable `0x80B3AEF8` is installed.
/// The body then builds the `+0x528` model block, the `+0x548` owner holder,
/// the `+0x588` animation holder (bank `0x80B330E0`) and the `+0x5C0`/`+0x5CC`
/// sub-object pair whose vtable is rewritten from `0x803295D8` to
/// `0x80329518`. The `+0x638` helper is initialised to `0x80329958`, the
/// `+0x74C..+0x760` words and both `+0x754`/`+0x755` bytes are cleared, and the
/// second layer (`+0x764` owner holder, `+0x7A4` animation holder, `+0x7DC = 1`)
/// is built before the final vtable `0x80B5EE08` is installed.
///
/// # Original
/// - Ghidra: `FUN_80adc0f0` at `0x80ADC0F0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc0f0_FUN_80adc0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x840` bytes and initialises two five-member holder layers.
///
/// # Safety
/// The allocator, the base constructor and all eight sub-object constructors
/// must be callable.
///
/// # Confidence
/// high - the size, both vtables, both sub-object vtables and every store are
/// literal.
pub unsafe fn da_en_para_bomhei_c_class_init() -> usize {
    let actor = call1(W95_FN_801628C0, 0x840) as usize;
    if actor != 0 {
        call1(W95_FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W95_VT_80B3AEF8));
        call1(W95_FN_80069020, (actor + 0x528) as u32);
        platform::write_u32(actor + 0x544, 0);
        call1(W95_FN_80169CD0, (actor + 0x548) as u32);
        call1(W95_FN_80168D10, (actor + 0x588) as u32);
        platform::write_u32(actor + 0x588, crate::platform::rel(W95_DATA_80B330E0));
        platform::write_u32(actor + 0x5C0, W95_VT_803295D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(W95_FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, W95_VT_80329518);
        platform::write_u32(actor + 0x5E8, 0);
        platform::write_u32(actor + 0x5EC, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x5F0, 0xFFFF_FFFF);
        platform::write_u32(actor + 0x620, 3);
        call1(W95_FN_802D7AA0, (actor + 0x638) as u32);
        platform::write_u32(actor + 0x638, W95_VT_80329958);
        platform::write_u32(actor + 0x74C, 0);
        platform::write_u32(actor + 0x750, 0);
        platform::write_u8(actor + 0x754, 0);
        platform::write_u8(actor + 0x755, 0);
        platform::write_u32(actor + 0x758, 0);
        platform::write_u32(actor + 0x75C, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(W95_VT_80B5EE08));
        platform::write_u32(actor + 0x760, 0);
        call1(W95_FN_80169CD0, (actor + 0x764) as u32);
        call1(W95_FN_80168D10, (actor + 0x7A4) as u32);
        platform::write_u32(actor + 0x7A4, crate::platform::rel(W95_DATA_80B330E0));
        platform::write_u32(actor + 0x7DC, 1);
    }
    actor
}

/// Rebuilds both animation holders of the parachute actor.
///
/// The body first runs the shared player-anchored probe [`fn_80a26770`], then -
/// only while `+0x7DC` is set, i.e. while the parachute is deployed - asks
/// [`fn_80adc570`] for the holder position, lifts it by `+0x814`, builds a
/// matrix at `0x801C0BD0`, writes the three angles `+0x7EA`/`+0x7E8`/`+0x7E6`
/// into it and commits it to the `+0x764` holder together with the `+0x818`
/// scale vector.
///
/// # Original
/// - Ghidra: `FUN_80adc440` at `0x80ADC440` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc440_FUN_80adc440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x840`-byte parachute actor.
///
/// # Side effects
/// Writes the `+0x764` holder matrix, scale and commit flag when deployed.
///
/// # Safety
/// The holder at `+0x764` and the scratch matrices must be addressable.
///
/// # Confidence
/// high - the latch, the three angle reads and all six holder calls are literal;
/// the only unnamed part is the callee [`fn_80a26770`], which is translated in
/// this module.
pub unsafe fn fn_80adc440(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A2_6770u32), || fn_80a26770(this));
    if platform::read_u32(this + 0x7DC) == 0 {
        return;
    }

    // observed: the original's slots: position `r1+0x14`, matrix `r1+0x20`,
    // the three angle halves `r1+0x10`, `+0xC` and `+0x8`.
    let position = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::in_frame(crate::platform::rel(0x80AD_C570u32), || fn_80adc570(position_ptr, this));

    let matrix = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 0x30]);
    call4_f64x3(
        FN_801C0BD0,
        f64::from(position[0]),
        f64::from(position[1] - read_f32(this + 0x814)),
        f64::from(position[2]),
        matrix.as_mut_ptr() as u32,
    );

    let roll = crate::platform::GuestLocal::at_frame(0x10, platform::read_u16(this + 0x7EA));
    call2(
        FN_8016EEF0,
        matrix.as_mut_ptr() as u32,
        ((roll.as_ptr() as *const u16)) as u32,
    );
    let pitch = crate::platform::GuestLocal::at_frame(0xC, platform::read_u16(this + 0x7E8));
    call2(
        FN_8016EDD0,
        matrix.as_mut_ptr() as u32,
        ((pitch.as_ptr() as *const u16)) as u32,
    );
    let yaw = crate::platform::GuestLocal::at_frame(0x8, platform::read_u16(this + 0x7E6));
    call2(
        FN_8016ECB0,
        matrix.as_mut_ptr() as u32,
        ((yaw.as_ptr() as *const u16)) as u32,
    );

    call2(
        FN_8016A170,
        (this + 0x764) as u32,
        matrix.as_mut_ptr() as u32,
    );
    call2(FN_8016A150, (this + 0x764) as u32, (this + 0x818) as u32);
    call2(FN_8016A1A0, (this + 0x764) as u32, 0);
}

/// Reads the `root_parachute` node into a caller buffer.
///
/// `0x80168400` returns the model word attached to the `+0x548` record; the
/// model is then searched for the joint name and the node's `+0x0C` word (its
/// index) is passed to `0x80168180`, which copies that node's matrix into
/// `out`.
///
/// # Original
/// - Ghidra: `FUN_80adc500` at `0x80ADC500` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc500_FUN_80adc500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the 12-word matrix buffer.
/// - `actor`: the parachute actor; its model record is at `+0x548`.
///
/// # Side effects
/// Writes `out`.
///
/// # Safety
/// `out` must hold at least 48 bytes and the model record must be bound.
///
/// # Confidence
/// medium - the call shape is literal, but the role of the node's `+0x0C` word
/// (node index) is inferred from `0x80168180`'s use.
pub unsafe fn fn_80adc500(out: usize, actor: usize) {
    // observed: `stw r3,0x8(r1)`: the model word sits in the original's slot.
    let model = crate::platform::GuestLocal::at_frame(0x8, call1(FN_80168400, (actor + 0x548) as u32));
    let node = call2(
        BURST_FN_8023B200,
        ((model.as_ptr() as *const u32)) as u32,
        crate::platform::rel(W111_PARA_ROOT) as u32,
    ) as usize;
    let index = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    call3(FN_80168180, (actor + 0x548) as u32, index, out as u32);
}

/// Converts the `root_parachute` node matrix into a three-float position.
///
/// The export prints the call to [`fn_80adc500`] without its second argument
/// and then hands the scratch buffer to `0x8016F130`, which copies the
/// translation of that matrix into `out`.
///
/// # Original
/// - Ghidra: `FUN_80adc570` at `0x80ADC570` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc570_FUN_80adc570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: the `f32[3]` position buffer.
/// - `actor`: the parachute actor.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// `out` must be a writable three-float buffer.
///
/// # Confidence
/// medium - the `actor` argument is recovered from the single caller
/// [`fn_80adc440`]; the export's prototype omits it.
pub unsafe fn fn_80adc570(out: usize, actor: usize) {
    // observed: `addi r3,r1,8`: the 0x34-byte scratch is the original's slot.
    let scratch = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u8; 52]);
    let scratch_ptr = scratch.as_mut_ptr() as usize;
    platform::in_frame(crate::platform::rel(0x80AD_C500u32), || fn_80adc500(scratch_ptr, actor));
    call2(FN_8016F130, scratch.as_mut_ptr() as u32, out as u32);
}

/// Steps the parachute's lean and yaw sway one frame.
///
/// The lean delta `+0x7E2` moves by `Ã‚±27` (table `0x80B30AA4`, selected by the
/// lean direction `+0x7E0`) and is clamped to `Ã‚±272` (table `0x80B30AA8`) using
/// the integer absolute-value helper. The delta is then accumulated into the
/// roll `+0x104`; once the accumulated lean reaches the `+0x7E4` limit the
/// direction flips. The yaw `+0x102` finally steps `Ã‚±0xC0` towards
/// `Ã‚±0xAAA` (`0xF556` is `-0xAAA`).
///
/// # Original
/// - Ghidra: `FUN_80adc5f0` at `0x80ADC5F0` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc5f0_FUN_80adc5f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Writes `+0x7E0`, `+0x7E2`, `+0x104` and `+0x102`.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// high - every constant, clamp and the direction flip are literal.
pub unsafe fn fn_80adc5f0(this: usize) {
    // observed: the export reads the direction as a signed byte; it only ever
    // holds 0 or 1.
    // observed: `lbz` / `extsb` / `slwi 1`: the index is sign-extended.
    let side = (platform::read_u8(this + 0x7E0) as i8 as i32) * 2;
    let limit = read_i16(crate::platform::rel(W111_PARA_ROLL_LIMIT).wrapping_add(side as usize));
    let mut delta = read_i16(this + 0x7E2)
        .wrapping_add(read_i16(crate::platform::rel(W111_PARA_ROLL_STEP).wrapping_add(side as usize)));
    if call1(FN_802DE514, limit as i32 as u32) <= call1(FN_802DE514, delta as i32 as u32) {
        delta = limit;
    }
    platform::write_u16(this + 0x7E2, delta as u16);

    let roll = read_i16(this + 0x104).wrapping_add(delta);
    platform::write_u16(this + 0x104, roll as u16);

    let mut direction = platform::read_u8(this + 0x7E0);
    let limit_reached = read_i16(this + 0x7E4);
    if direction == 0 {
        if limit_reached <= roll {
            direction = 1;
        }
    } else if (roll as i32) <= -(limit_reached as i32) {
        direction ^= 1;
    }
    platform::write_u8(this + 0x7E0, direction);

    if direction == 0 {
        let yaw = read_i16(this + 0x102).wrapping_add(0xC0);
        let yaw = if yaw > 0xAA9 { 0xAAA } else { yaw };
        platform::write_u16(this + 0x102, yaw as u16);
    } else {
        let yaw = read_i16(this + 0x102).wrapping_sub(0xC0);
        let yaw = if yaw < -0xAA9 { -0xAAA } else { yaw };
        platform::write_u16(this + 0x102, yaw as u16);
    }
}

/// Springs the `+0xEC` vertical offset between `-0.4` and `-0.32`.
///
/// While the argument's magnitude stays within `1.0` the offset falls by
/// `0.04` per frame and is clamped at `-0.4`; above that band it rises by
/// `0.005` per frame and is clamped at `-0.32`.
///
/// # Original
/// - Ghidra: `FUN_80adc720` at `0x80ADC720` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc720_FUN_80adc720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `angle`: the value compared against the `1.0` band. At the only call site
///   ([`da_en_para_bomhei_execute_state_fall`]) the export prints the call without it, so it is the
///   `f64` left in `f1` by the preceding `+0xAC` store.
/// - `this`: the parachute actor.
///
/// # Side effects
/// Writes `+0xEC`.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// medium - the two rates, both clamps and the `1.0` band are literal; the
/// angle argument's producer is read from the calling register, not from an
/// explicit argument list.
pub unsafe fn fn_80adc720(angle: f64, this: usize) {
    let lower = read_f32(crate::platform::rel(W111_PARA_DOWN));
    let upper = read_f32(crate::platform::rel(W111_PARA_UP));
    let offset = read_f32(this + 0xEC);

    // `bc 4,1` (not greater): NaN takes this branch too.
    if !(angle.abs() > f64::from(read_f32(crate::platform::rel(W111_ONE)))) {
        let next = offset + read_f32(crate::platform::rel(W111_PARA_DROP));
        write_f32(this + 0xEC, if next < lower { lower } else { next });
    } else {
        let next = offset - read_f32(crate::platform::rel(W111_PARA_RISE));
        write_f32(this + 0xEC, if next > upper { upper } else { next });
    }
}

/// Shifts one value into the twenty-sample roll history.
///
/// The ring occupies `+0x7EC..+0x812` as twenty `s16` samples; the body moves
/// every sample one slot up and stores `value` at `+0x7EC`.
///
/// # Original
/// - Ghidra: `FUN_80adc790` at `0x80ADC790` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc790_FUN_80adc790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
/// - `value`: the newest sample (the current `+0x104` roll).
///
/// # Side effects
/// Writes the whole `+0x7EC..+0x812` ring.
///
/// # Safety
/// None beyond a live actor.
///
/// # Confidence
/// high - the export spells out all twenty stores; the loop is the same shift.
pub unsafe fn fn_80adc790(this: usize, value: u16) {
    let mut addr = 0x812usize;
    while addr > 0x7EC {
        platform::write_u16(this + addr, platform::read_u16(this + addr - 2));
        addr -= 2;
    }
    platform::write_u16(this + 0x7EC, value);
}

/// Reacts to the deployed-state probe and the retry countdown.
///
/// When the `+0x394` sub-object reports state `0x80B76C28`, the character byte
/// `+0x38D` and the `+0x284` byte are set to `0xFF` and the actor switches to
/// `0x80B76CA8`. Otherwise a negative `+0x5EC` is re-armed with `240` frames,
/// the `+0x5C0` clip is restarted and the actor switches to `0x80B6FB68`.
///
/// # Original
/// - Ghidra: `FUN_80adc830` at `0x80ADC830` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adc830_FUN_80adc830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parachute actor.
///
/// # Side effects
/// Clears `+0x7DC`, may write `+0x38D`/`+0x284`/`+0x5EC`, and changes state.
///
/// # Safety
/// The class vtable and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - the branch, both bytes, the constant `240` and both state words are
/// literal; the meaning of the probe result is not established.
pub unsafe fn fn_80adc830(this: usize) {
    platform::write_u32(this + 0x7DC, 0);

    if w111_has_state(this, crate::platform::rel(W111_STATE_80B76C28)) {
        platform::write_u8(this + 0x38D, 0xFF);
        platform::write_u8(this + 0x284, 0xFF);
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76CA8));
    } else if (platform::read_u32(this + 0x5EC) as i32) < 0 {
        platform::write_u32(this + 0x5EC, platform::read_u32(crate::platform::rel(W111_PARA_RETRY)));
        call3_f64(FN_801662F0, 0.0, (this + 0x5C0) as u32, 0);
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B6FB68));
    }
}

/// First `0x802DCBFC` argument-swapping forwarder of this bucket.
///
/// # Original
/// - Ghidra: `FUN_80add200` at `0x80ADD200` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add200_FUN_80add200.c`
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
/// medium - the body is the literal three-register shuffle and `interface_call`
/// models the hidden `r12` this-adjust pointer, exactly like [`fn_80b22b40`].
pub unsafe fn fn_80add200(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second `0x802DCBFC` argument-swapping forwarder, byte-identical to
/// [`fn_80add200`].
///
/// # Original
/// - Ghidra: `FUN_80add230` at `0x80ADD230` (48 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add230_FUN_80add230.c`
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
/// medium - same shape and same limitation as [`fn_80add200`].
pub unsafe fn fn_80add230(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Holder release of this bucket.
///
/// # Original
/// - Ghidra: `FUN_80add0e0` at `0x80ADD0E0` (88 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80add0e0_FUN_80add0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `holder`: the holder pointer; may be null.
/// - `count`: when positive, the holder is torn down after the release.
///
/// # Returns
/// `holder`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(holder, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// A non-null `holder` must be a live holder object.
///
/// # Confidence
/// high - the null guard, the `> 0` test and the unchanged return are literal.
pub unsafe fn fn_80add0e0(holder: usize, count: i32) -> usize {
    if holder != 0 {
        call2(W130_FN_8015F800, holder as u32, 0);
        if count > 0 {
            call1(W130_FN_802B9280, holder as u32);
        }
    }
    holder
}
