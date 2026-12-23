//! `daEnPataKuribo_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `walk` state and binds both winged models.
///
/// The `walk` clip is bound to `+0x584` over the `+0x544` model at weight `2.0`
/// and forced to `1.0`; the `wing_kuri` node is bound to `+0x8A0` over `+0x860`
/// at weight `0.0`. The `+0x5C0` clip is then linked to the main model at
/// weight `8.0`, restarted at frame `0`, and its frame is set to the `0xB4`
/// query result (`0x800B2EE0`, an unsigned-int to `f64` conversion). The body
/// finishes with `+0x500 = 0`, `+0x114 = -0.125`, the per-side speed into
/// `+0xE8`, the zeroed `+0xEC`/`+0xF0`, the `main.dol` gravity word at `+0xF8`
/// and the `0x40`/`0` timers.
///
/// # Original
/// - Ghidra: `FUN_80adf4b0` at `0x80ADF4B0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf4b0_FUN_80adf4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Binds three clips and writes the walk speed, pitch and timer words.
///
/// # Safety
/// Both models must be loaded and every holder bound.
///
/// # Confidence
/// medium - every call and store is literal; the `0x800B2EE0` result is only
/// known through the `0x43300000`/`2^52` conversion pair, which is an
/// unsigned-int to `f64` cast.
pub unsafe fn fn_80adf4b0(this: usize) {
    let walk_clip = crate::platform::GuestLocal::new( call2(
        FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(W111_WING_WALK_CLIP) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        ((walk_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_WING_WALK_WEIGHT))),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(FN_801680E0, f64::from(read_f32(crate::platform::rel(W111_WING_ONE))), (this + 0x584) as u32);

    let wing_clip = crate::platform::GuestLocal::new( call2(
        FN_8023A0B0,
        (this + 0x85C) as u32,
        crate::platform::rel(W111_WING_NODE) as u32,
    ));
    call4(
        FN_801651F0,
        (this + 0x8A0) as u32,
        (this + 0x860) as u32,
        ((wing_clip.as_ptr() as *const u32)) as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_WING_ONE))),
        (this + 0x860) as u32,
        (this + 0x8A0) as u32,
    );
    call3_f64(
        FN_80169F80,
        f64::from(read_f32(crate::platform::rel(W111_WING_ZERO))),
        (this + 0x544) as u32,
        (this + 0x5C0) as u32,
    );
    call3_f64(
        FN_80166F10,
        f64::from(read_f32(crate::platform::rel(W111_WING_ONE))),
        (this + 0x5C0) as u32,
        0,
    );
    call3(FN_80166F40, (this + 0x5C0) as u32, 0, 0);

    let frames = call1(FN_800B2EE0, 0xB4);
    call3_f64(FN_80166EF0, f64::from(frames), (this + 0x5C0) as u32, 0);

    crate::game::layouts::DEn::at(this as usize).set_timer_0(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W111_WING_PITCH)));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W111_WING_SPEED) + side * 4)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W111_WING_ZERO)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(W111_WING_GRAVITY)));
    platform::write_u32(this + 0x8DC, 0);
    platform::write_u16(this + 0x8D8, 0x40);
}

/// Flap frame step of the winged actor.
///
/// Both holders and the `+0x5C0` clip are ticked, the two base steps run and
/// the `+0x8D8` timer counts down. While the `0x80096E60` mask has bit 0 set
/// and `+0x45C` is clear, the body either retires a facing mismatch (switching
/// to `0x80B76E28` when the side changed after the timer expired) or alternates
/// the `+0x8DA` flap phase: on phase `0` the `+0x8A0` blend is cleared, the
/// phase advances and `+0xEC` becomes `3.0` (phase 0) or `1.25`; phase 0 also
/// arms `+0x500 = 0x50`. While `+0x500` is set the vertical speed is zeroed and
/// the blend is cleared once the clip reaches frame `12.0`. Bit 1 mirrors
/// `+0xEC`, bit 2 switches to `0x80B76E28`, and the position is probed with a
/// `0.0` ground step.
///
/// # Original
/// - Ghidra: `FUN_80adf620` at `0x80ADF620` (468 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf620_FUN_80adf620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Ticks all holders, writes `+0x8D8`, `+0x8DA`, `+0xEC`, `+0x500`, the `+0x8A0`
/// blend and the position, and may change state.
///
/// # Safety
/// The holders, the clip and the physics body must be live.
///
/// # Confidence
/// high - every mask bit, constant and branch is literal.
pub unsafe fn fn_80adf620(this: usize) {
    let model_vtable = platform::read_u32(this + 0x544) as usize;
    call1(
        platform::read_u32(model_vtable + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    let wing_vtable = platform::read_u32(this + 0x860) as usize;
    call1(
        platform::read_u32(wing_vtable + 0x1C) as usize,
        (this + 0x860) as u32,
    );
    let clip_vtable = platform::read_u32(this + 0x5C0) as usize;
    call1(
        platform::read_u32(clip_vtable + 0x14) as usize,
        (this + 0x5C0) as u32,
    );

    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);

    if platform::read_u16(this + 0x8D8) != 0 {
        platform::write_u16(this + 0x8D8, platform::read_u16(this + 0x8D8) - 1);
    }

    let flags = call1(FN_80096E60, this as u32);
    if (flags & 1) != 0 && platform::read_u8(this + 0x45C) == 0 {
        if platform::read_u16(this + 0x8D8) == 0 {
            let side = call2(FN_80096240, this as u32, (this + 0xAC) as u32);
            if crate::game::layouts::DActor::at(this as usize).facing() as u32 != side {
                w111_switch_state(this, crate::platform::rel(W111_STATE_80B76E28));
                return;
            }
        }

        if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
            call1(W111_FN_80031FA0, this as u32);
            call2_f64(
                FN_801680E0,
                f64::from(read_f32(crate::platform::rel(0x80B3_0BA0))),
                (this + 0x8A0) as u32,
            );
            let phase = (platform::read_u16(this + 0x8DA) + 1) & 3;
            platform::write_u16(this + 0x8DA, phase);
            if phase == 0 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_FLAP_FAST)));
            } else {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_FLAP_SLOW)));
            }
            if platform::read_u16(this + 0x8DA) == 0 {
                crate::game::layouts::DEn::at(this as usize).set_timer_0(0x50);
            }
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W111_WING_ZERO)));
            if call2_f64(
                FN_801690E0,
                f64::from(read_f32(crate::platform::rel(W111_WING_FLAP_LEN))),
                (this + 0x8A0) as u32,
            ) != 0
            {
                call2_f64(
                    FN_801680E0,
                    f64::from(read_f32(crate::platform::rel(W111_WING_ZERO))),
                    (this + 0x8A0) as u32,
                );
            }
        }
    }

    if (flags & 2) != 0 {
        let speed = crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(-speed);
    }
    if (flags & 4) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76E28));
    }

    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(0x80B3_0BA0))), this as u32, (this + 0xAC) as u32);
}

/// Turns the winged actor back to its facing after a flight.
///
/// The base step, the `+0x5C0` clip tick, the input mask and a `0.0` ground
/// probe run first. `0x8015F4F0` then steps the `+0x102` yaw towards the
/// per-side value of `0x8042C1A4` by `4 * 0x8042B4C8`, and arrival switches the
/// actor to `0x80B76DE8`.
///
/// # Original
/// - Ghidra: `FUN_80adf850` at `0x80ADF850` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf850_FUN_80adf850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Steps `+0x102` and may change state.
///
/// # Safety
/// The clip holder and the `main.dol` tables must be readable.
///
/// # Confidence
/// high - the angle step, both tables and the state word are literal; the first
/// `0x8006CDE0` call is printed without arguments and receives the actor.
pub unsafe fn fn_80adf850(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    let clip_vtable = platform::read_u32(this + 0x5C0) as usize;
    call1(
        platform::read_u32(clip_vtable + 0x14) as usize,
        (this + 0x5C0) as u32,
    );
    call1(FN_80096E60, this as u32);
    call3_f64(FN_80097170, f64::from(read_f32(crate::platform::rel(0x80B3_0BA0))), this as u32, (this + 0xAC) as u32);

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target = platform::read_u16(W111_WING_YAW + side * 2) as i16 as i32 as u32;
    let step = ((platform::read_u16(W111_WING_TURN_STEP) as i16 as i32) << 2) as i16;
    if call3(FN_8015F4F0, (this + 0x102) as u32, target, step as i32 as u32) != 0 {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76DE8));
    }
}


/// Constructs the `0x8E8`-byte winged-Kuribo actor.
///
/// The frame entry runs first, `0x8E8` bytes are allocated, and the base
/// constructor installs the interim vtable `0x80304938`. The body then builds
/// the `+0x524` contact record, the `+0x540` model/`+0x544` record pair, the
/// `+0x584` holder (bank `0x80B330E0`), the `+0x5C0`/`+0x5CC` clip pair whose
/// vtable is rewritten from `0x803295D8` to `0x80329548`, the `+0x5F8` helper
/// (`0x80329958`) and the `+0x720` sub-object (`0x8032989C`, followed by its
/// `+0x98` hook). The final vtable `0x80B5F6C0` is installed after that, and
/// the wing layer (`+0x85C` model, `+0x860` record, `+0x8A0` holder,
/// `+0x8D8`/`+0x8DA` timers, `+0x8E0 = 1`) closes the body. The frame exit
/// receives the new actor, which is why the export returns nothing.
///
/// # Original
/// - Ghidra: `FUN_80adeaf0` at `0x80ADEAF0` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adeaf0_FUN_80adeaf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r29` before the
///   epilogue is the return of the freshly allocated actor.
///
/// # Returns
/// The constructed `0x8E8`-byte actor (`r3` at the epilogue), or `0` when the
/// allocation fails.
///
/// # Side effects
/// Allocates `0x8E8` bytes and initialises two holder layers plus one
/// sub-object.
///
/// # Safety
/// The allocator, the base constructor and all six sub-object constructors must
/// be callable.
///
/// # Confidence
/// high - the size, all four vtables, the sub-object vtable and every store are
/// literal.
pub unsafe fn fn_80adeaf0() -> usize {
    let actor = call1(FN_801628C0, 0x8E8) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, W111_VT_INTERIM_80304938);
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        call1(FN_80168D10, (actor + 0x584) as u32);
        platform::write_u32(actor + 0x584, crate::platform::rel(W111_ANIM_BANK_80B330E0));
        platform::write_u32(actor + 0x5BC, 0);
        platform::write_u32(actor + 0x5C0, W111_VT_CLIP_803295D8);
        platform::write_u32(actor + 0x5C4, 0);
        platform::write_u32(actor + 0x5C8, 0);
        call1(FN_8016A5E0, (actor + 0x5CC) as u32);
        platform::write_u32(actor + 0x5C0, W111_VT_CLIP_80329548);
        platform::write_u32(actor + 0x5E8, 0);
        call1(FN_802D7AA0, (actor + 0x5F8) as u32);
        platform::write_u32(actor + 0x5F8, W111_VT_HELPER_80329958);

        let sub = actor + 0x720;
        platform::write_u32(actor + 0x70C, 0);
        platform::write_u32(actor + 0x710, 0);
        platform::write_u8(actor + 0x714, 0);
        platform::write_u8(actor + 0x715, 0);
        platform::write_u32(actor + 0x718, 0);
        platform::write_u32(actor + 0x71C, 0);
        call1(FN_802D7AA0, sub as u32);
        platform::write_u32(actor + 0x834, 0);
        platform::write_u32(actor + 0x838, 0);
        platform::write_u8(actor + 0x83C, 0);
        platform::write_u8(actor + 0x83D, 0);
        platform::write_u32(actor + 0x840, 0);
        platform::write_u32(actor + 0x844, 0);
        platform::write_u32(sub, W111_VT_SUB_8032989C);
        let sub_vtable = platform::read_u32(sub) as usize;
        call1(platform::read_u32(sub_vtable + 0x98) as usize, sub as u32);

        platform::write_u32(actor + 0x60, crate::platform::rel(W111_VT_80B5F6C0));
        platform::write_u32(actor + 0x85C, 0);
        call1(FN_80169CD0, (actor + 0x860) as u32);
        call1(FN_80168D10, (actor + 0x8A0) as u32);
        platform::write_u32(actor + 0x8A0, crate::platform::rel(W111_ANIM_BANK_80B330E0));
        platform::write_u16(actor + 0x8D8, 0);
        platform::write_u16(actor + 0x8DA, 0);
        platform::write_u32(actor + 0x8E0, 1);
    }
    actor
}

/// Enters the damage state of the winged actor.
///
/// The `+0xDC` scale vector is set to `1.0`, the five-argument contact record
/// binder `0x8006D090` is armed with the three static blocks and `this`, and
/// the `+0xD0..+0xD8` extent vector takes `0.0`/`8.0`/`0.0` while `+0xB4` takes
/// the per-variant height from `0x8042BB20[+0x391]`. The `+0x318..+0x324` pair
/// is filled from `16.0`/`8.0`, `+0x36D` becomes `2` and the actor switches to
/// `0x80B76DE8`.
///
/// # Original
/// - Ghidra: `FUN_80adec50` at `0x80ADEC50` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adec50_FUN_80adec50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Arms the contact record, writes the extent/height words and changes state.
///
/// # Safety
/// The static blocks and the `main.dol` height table must be readable.
///
/// # Confidence
/// high - every constant, the table index and the state word are literal.
pub unsafe fn fn_80adec50(this: usize) {
    write_f32(this + 0xDC, read_f32(crate::platform::rel(W111_WING_ONE)));
    write_f32(this + 0xE0, read_f32(crate::platform::rel(W111_WING_ONE)));
    write_f32(this + 0xE4, read_f32(crate::platform::rel(W111_WING_ONE)));

    call5(
        FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        crate::platform::rel(W111_WING_BOX) as u32,
        crate::platform::rel(W111_WING_BOX_FLAG) as u32,
        crate::platform::rel(W111_WING_BOX_RESPONSE) as u32,
    );

    write_f32(this + 0xD0, read_f32(crate::platform::rel(W111_WING_ZERO)));
    write_f32(this + 0xD4, read_f32(crate::platform::rel(W111_WING_HALF)));
    write_f32(this + 0xD8, read_f32(crate::platform::rel(W111_WING_ZERO)));
    let variant = platform::read_u8(this + 0x391) as usize;
    platform::write_u32(this + 0xB4, platform::read_u32(W111_WING_HEIGHT + variant * 4));
    write_f32(this + 0x320, read_f32(crate::platform::rel(W111_WING_ZERO)));
    write_f32(this + 0x324, read_f32(crate::platform::rel(W111_WING_HALF)));
    write_f32(this + 0x318, read_f32(crate::platform::rel(W111_WING_SPAN)));
    write_f32(this + 0x31C, read_f32(crate::platform::rel(W111_WING_SPAN)));
    platform::write_u8(this + 0x36D, 2);

    w111_switch_state(this, crate::platform::rel(W111_STATE_80B76DE8));
}

/// Places the wing model from the `jnt_wing` joint.
///
/// While `+0x8E0` is set the `jnt_wing` matrix is read into a scratch buffer,
/// committed to the `+0x860` wing holder, given the `1.0` scale vector and
/// flushed with the zero commit word.
///
/// # Original
/// - Ghidra: `FUN_80adede0` at `0x80ADEDE0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adede0_FUN_80adede0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// Writes the `+0x860` holder matrix, scale and commit flag.
///
/// # Safety
/// The wing model at `+0x85C` must be bound.
///
/// # Confidence
/// high - the latch and all four holder calls are literal; the leading
/// `0x800315F0` call is shown without arguments and is passed none here.
pub unsafe fn fn_80adede0(this: usize) {
    call1(W111_FN_800315F0, this as u32);
    if platform::read_u32(this + 0x8E0) == 0 {
        return;
    }

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 52]);
    platform::in_frame(crate::platform::rel(0x80AD_EE60u32), || fn_80adee60(this, matrix.as_mut_ptr() as usize));
    call2(
        FN_8016A170,
        (this + 0x860) as u32,
        matrix.as_mut_ptr() as u32,
    );
    let scale = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(W111_WING_ONE)).to_bits(),
        read_f32(crate::platform::rel(W111_WING_ONE)).to_bits(),
        read_f32(crate::platform::rel(W111_WING_ONE)).to_bits(),
    ]);
    call2(
        FN_8016A150,
        (this + 0x860) as u32,
        scale.as_ptr() as u32,
    );
    call2(FN_8016A1A0, (this + 0x860) as u32, 0);
}

/// Reads the `jnt_wing` node of the wing model into a caller buffer.
///
/// The model word of the `+0x544` record is searched for `jnt_wing`; the node's
/// `+0x0C` index is then handed to `0x80168180`, which copies the node matrix
/// into `out`.
///
/// # Original
/// - Ghidra: `FUN_80adee60` at `0x80ADEE60` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adee60_FUN_80adee60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `out`: the 12-word matrix buffer.
///
/// # Side effects
/// Writes `out`.
///
/// # Safety
/// `out` must hold at least 48 bytes.
///
/// # Confidence
/// medium - the call shape is literal; the node's `+0x0C` word is assumed to be
/// the node index, as in [`fn_80adc500`].
pub unsafe fn fn_80adee60(this: usize, out: usize) {
    let model = crate::platform::GuestLocal::new( call1(FN_80168400, (this + 0x544) as u32));
    let node = call2(
        BURST_FN_8023B200,
        ((model.as_ptr() as *const u32)) as u32,
        crate::platform::rel(W111_WING_JOINT) as u32,
    ) as usize;
    let index = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    call3(FN_80168180, (this + 0x544) as u32, index, out as u32);
}

/// Re-checks the airborne/idle state of the winged actor.
///
/// With `+0x8E0` clear the actor switches to `0x8035352C` as soon as the
/// `+0x394` probe no longer matches it. With `+0x8E0` set the body advances
/// `+0xAC` by the `+0x1A4` delta and switches to `0x80B76E28` while the probe
/// does not match that state either.
///
/// # Original
/// - Ghidra: `FUN_80adeed0` at `0x80ADEED0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adeed0_FUN_80adeed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// May write `+0xAC` and changes state.
///
/// # Safety
/// The class vtable and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - both probes, the comparison polarity and the delta are literal; the
/// probe's meaning is not established.
pub unsafe fn fn_80adeed0(this: usize) {
    if platform::read_u32(this + 0x8E0) == 0 {
        if !w111_has_state(this, W111_STATE_8035352C) {
            w111_switch_state(this, W111_STATE_8035352C);
        }
        return;
    }

    write_f32(this + 0xAC, read_f32(this + 0xAC) + read_f32(this + 0x1A4));
    if !w111_has_state(this, crate::platform::rel(W111_STATE_80B76E28)) {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76E28));
    }
}

/// Releases the wing rig once the actor leaves the armed state.
///
/// With `+0x8E0` clear the wing-joint refresh runs. Otherwise the armed word is
/// cleared, the class vtable's `+0x2D4` hook runs and the actor switches to
/// `0x803534EC`.
///
/// # Original
/// - Ghidra: `FUN_80adefc0` at `0x80ADEFC0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adefc0_FUN_80adefc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
///
/// # Side effects
/// May clear `+0x8E0` and changes state.
///
/// # Safety
/// The class vtable must be live.
///
/// # Confidence
/// high - both branches and the state word are literal; the `+0x2D4` slot is
/// printed without arguments and receives the actor in `r3`.
pub unsafe fn fn_80adefc0(this: usize, r4: u32) {
    if platform::read_u32(this + 0x8E0) == 0 {
        // r3 and the caller's r4 reach 0x80031950 unchanged.
        platform::call2(W111_FN_80031950, this as u32, r4);
        return;
    }

    platform::write_u32(this + 0x8E0, 0);
    let vtable = platform::read_u32(this + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x2D4) as usize, this as u32);
    w111_switch_state(this, W111_STATE_803534EC);
}

/// Chooses the facing, speed and state from the partner's x position.
///
/// `0x80064A30` compares the two `+0xAC + 0xD0` x terms and returns the side
/// code; that code indexes the speed table `0x80B30B90`, the yaw table
/// `0x8042C1A4` and becomes the `+0x348` side byte. The actor then switches to
/// `0x803534EC` while the airborne state no longer matches (or to `0x80B76DE8`
/// while the flap state no longer matches when `+0x8E0` is set).
///
/// # Original
/// - Ghidra: `FUN_80adf030` at `0x80ADF030` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf030_FUN_80adf030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `other`: the partner whose forward x is compared.
///
/// # Side effects
/// Writes `+0x348`, `+0xE8`, `+0x102` and may change state.
///
/// # Safety
/// Both actors and the `+0x394` sub-object must be live.
///
/// # Confidence
/// medium - the two tables, the three stores and both probes are literal; the
/// side helper's exact meaning is inferred from its documented role.
pub unsafe fn fn_80adf030(this: usize, other: usize) {
    let own_x = read_f32(this + 0xAC) + read_f32(this + 0xD0);
    let other_x = read_f32(other + 0xAC) + read_f32(other + 0xD0);
    let side = call2_f64_f64(FN_80064A30, f64::from(other_x), f64::from(own_x)) & 0xFF;
    let side = side as usize;

    platform::write_u8(this + 0x348, side as u8);
    platform::write_u32(this + 0xE8, platform::read_u32(crate::platform::rel(W111_WING_SPEED) + side * 4));
    platform::write_u16(this + 0x102, platform::read_u16(W111_WING_YAW + side * 2));

    if platform::read_u32(this + 0x8E0) == 0 {
        if w111_has_state(this, W111_STATE_8035352C) {
            w111_switch_state(this, W111_STATE_803534EC);
        }
    } else if w111_has_state(this, crate::platform::rel(W111_STATE_80B76E28)) {
        w111_switch_state(this, crate::platform::rel(W111_STATE_80B76DE8));
    }
}

/// Contact callback that retires the wing rig on a slow impact.
///
/// While the `+0x490` guard is clear, `+0x480` records whether the record
/// owner's `+0xE8` speed has fallen below `0.0`, `+0x8E0` is cleared and the
/// `+0x394` object releases the `0x80358004` player record through its `+0x30`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80adf160` at `0x80ADF160` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adf160_FUN_80adf160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x8E8`-byte winged actor.
/// - `_contact`: unused by the body; the export keeps the slot.
/// - `record`: the contact record; its owner is at `+0x04`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Writes `+0x480`, clears `+0x8E0` and releases one player record.
///
/// # Safety
/// The record and its owner must be live.
///
/// # Confidence
/// medium - the guard, the sign test, the store and the release are literal;
/// the `+0x30` slot's argument order follows the export.
pub unsafe fn fn_80adf160(this: usize, _contact: u32, record: usize) -> u32 {
    if platform::read_u32(this + 0x490) == 0 {
        let owner = platform::read_u32(record + 4) as usize;
        let slow = !(read_f32(owner + 0xE8) >= read_f32(crate::platform::rel(W111_WING_ZERO)));
        platform::write_u8(this + 0x480, if slow { 1 } else { 0 });
        platform::write_u32(this + 0x8E0, 0);

        let vtable = platform::read_u32(this + 0x394) as usize;
        call2(
            platform::read_u32(vtable + 0x30) as usize,
            (this + 0x394) as u32,
            W111_PLAYER_80358004 as u32,
        );
    }
    1
}


/// Registers the two `daEnPataKuribo_c` states: `Pata_W` (walk) and `Pata_T`
/// (turn). Both use vtable `0x80B5FA58` and callback `0x80ADFC50`.
///
/// # Original
/// - Ghidra: `FUN_80adfa90` at `0x80ADFA90` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfa90_FUN_80adfa90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - two distinct `daEnPataKuribo_c::StateID_*` strings.
pub unsafe fn register_pata_kuribo_states() {
    register_state(
        crate::platform::rel(0x80B7_6DD8),
        crate::platform::rel(0x80B7_6DE8),
        crate::platform::rel(0x80B5_FA10), // StateID_Pata_W
        crate::platform::rel(0x80B5_FA58),
        crate::platform::rel(0x80B5_F9C8),
        crate::platform::rel(0x80AD_FC50),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_6E18),
        crate::platform::rel(0x80B7_6E28),
        crate::platform::rel(0x80B5_FA34), // StateID_Pata_T
        crate::platform::rel(0x80B5_FA58),
        crate::platform::rel(0x80B5_F9EC),
        crate::platform::rel(0x80AD_FC50),
        None,
    );
}

/// Fifth deleting destructor of the bucket, identical to [`fn_80adbf70`].
///
/// # Original
/// - Ghidra: `FUN_80adfc50` at `0x80ADFC50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfc50_FUN_80adfc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the object being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed object of this class.
///
/// # Confidence
/// high - the body is byte-identical to [`fn_80adbf70`].
pub unsafe fn fn_80adfc50(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder in front of a deleting destructor.
///
/// # Original
/// - Ghidra: `FUN_80adfd70` at `0x80ADFD70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfd70_FUN_80adfd70.c`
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
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn fn_80adfd70(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80adfda0` at `0x80ADFDA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfda0_FUN_80adfda0.c`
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
/// low - same literal reshuffle as [`fn_80adfd70`].
pub unsafe fn fn_80adfda0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
