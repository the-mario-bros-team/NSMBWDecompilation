//! `daLiftNormalModelDraw_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{DActor, DBase, DBaseActor};
use crate::game::layouts::{DaLiftNormalModelDraw};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaLiftNormalModelDrawPoint};


// ---------------------------------------------------------------------------
// 0x800C0540
// ---------------------------------------------------------------------------

/// Advances the lift actor's damping offsets by one frame.
///
/// Copies `+0xE4`/`+0xE8` to `+0xF0`/`+0xF4` and integrates `+0xEC` from
/// `+0xE0` with half of the `+0x128` speed.
///
/// # Original
/// - Ghidra: `FUN_800c0540` at `0x800C0540` (44 bytes)
/// - Symbol: `daLiftNormalModelDraw_c::center_pos_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/800c0540_FUN_800c0540.c`
/// - observed: `*(float *)(param_1 + 0xec) = *(float *)(param_1 + 0xe0) +
///   fVar1 * *(float *)(param_1 + 0x128);` with `fVar1 = *(r2 - 0x687c)`.
///
/// # Arguments
/// - `actor`: lift actor; `+0xE0..+0x128` must be readable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0xF0` and `+0xF4`.
///
/// # Safety
/// `actor+0xE0..actor+0x12C` must be readable and `+0xEC..+0xF8` writable.
///
/// # Confidence
/// high - three copies, one multiply-add and the `0.5f` are literal.
pub unsafe fn center_pos_set(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).scale().z().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).scale().y() + read_f32(W71_F_687C) * f32::from_bits((DActor::at(actor).unk_128()) as u32));
}

// ---------------------------------------------------------------------------
// 0x800C0310
// ---------------------------------------------------------------------------

/// Loads the lift model selected by `+0x130` and binds its three part models.
///
/// The kind byte indexes three parallel tables: the model name, the BRRES path
/// and a group of four part names. The model resource is created at `+0x1C`,
/// then the L/M/R parts are bound at `+0x20`, `+0x60` and `+0xA0` with tags
/// `0x20`, `0x25` and `0x20`.
///
/// # Original
/// - Ghidra: `FUN_800c0310` at `0x800C0310` (292 bytes)
/// - Symbol: `daLiftNormalModelDraw_c::modelset( void )`
/// - Evidence: `work/ghidra/main-gb/export/800c0310_FUN_800c0310.c`
/// - observed: `uVar2 = FUN_800df180(*(int *)(unaff_r13 + -0x5648) + 4,
///   (&PTR_s_lift_han_wood_80316708)[*(int *)(param_1 + 0x130)],
///   (&PTR_s_g3d_lift_han_wood_brres_803167c8)[...]);`, the three
///   `FUN_80239e30(param_1 + 0x1c, ...)` calls and the `& 0x20`/`& 0x25` tags.
///
/// # Arguments
/// - `this`: lift actor; `+0x130` is the lift kind (0..=5).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one archive member, creates four J3D models and writes `+0x1C`,
/// `+0x20`, `+0x60` and `+0xA0`.
///
/// # Safety
/// The archive manager must be mounted, `+0x130` must be in `0..=5`, and
/// `this + 0x1C..this + 0xE0` must be writable.
///
/// # Confidence
/// high - the three table bases, the strides and all eight calls are literal.
pub unsafe fn modelset(this: usize) {
    let kind = read_i32(this + DActor::OFFSET_UNK_130) as usize;
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    let resource = platform::call3(
        W85_ARC_LOAD,
        archive as u32,
        crate::game::layouts::W85LiftNamesRecord::at(W85_LIFT_NAMES).entry(kind),
        crate::game::layouts::W85LiftBrresRecord::at(W85_LIFT_BRRES).entry(kind),
    );
    FBase::at(this).manager().connect_node().set_next(resource);
    let mut model = crate::platform::GuestLocal::new( [0u32;
 1]);
    model[0] = platform::call2(
        W85_MODEL_CREATE,
        (this + FBase::OFFSET_MANAGER + 12) as u32,
        crate::game::layouts::W85LiftPartsRecord::at(W85_LIFT_PARTS).entry(kind),
    );
    platform::call6(
        W85_MODEL_BIND,
        (this + FBase::OFFSET_MANAGER + 16) as u32,
        model.as_ptr() as u32,
        this as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W85_MODEL_FINISH, (this + FBase::OFFSET_MANAGER + 16) as u32);
    model[0] = platform::call2(
        W85_MODEL_CREATE,
        (this + FBase::OFFSET_MANAGER + 12) as u32,
        crate::game::layouts::W85LiftPartsRecord::at(W85_LIFT_PARTS).arr_4(kind),
    );
    platform::call6(
        W85_MODEL_BIND,
        (this + DBase::OFFSET_VPTR) as u32,
        model.as_ptr() as u32,
        this as u32,
        0x25,
        1,
        0,
    );
    platform::call1(W85_MODEL_FINISH, (this + DBase::OFFSET_VPTR) as u32);
    model[0] = platform::call2(
        W85_MODEL_CREATE,
        (this + FBase::OFFSET_MANAGER + 12) as u32,
        crate::game::layouts::W85LiftPartsRecord::at(W85_LIFT_PARTS).arr_8(kind),
    );
    platform::call6(
        W85_MODEL_BIND,
        (this + DBaseActor::OFFSET_MATRIX + 36) as u32,
        model.as_ptr() as u32,
        this as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W85_MODEL_FINISH, (this + DBaseActor::OFFSET_MATRIX + 36) as u32);
}

// ---------------------------------------------------------------------------
// 0x800C0440
// ---------------------------------------------------------------------------

/// Places and scales the lift shadow draw object.
///
/// The object at `+0x64` is accepted only when its virtual `+8` test against
/// the `0x802F8FF0` record passes; otherwise the iterator is opened with a null
/// object. The accepted object's first word becomes a draw object, which is
/// selected, given a scale matrix built from the `+0x124` float and `1.0f`, and
/// submitted.
///
/// # Original
/// - Ghidra: `FUN_800c0440` at `0x800C0440` (244 bytes)
/// - Symbol: `daLiftNormalModelDraw_c::repeat_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/800c0440_FUN_800c0440.c`
/// - observed: `local_88 = &DAT_802f8ff0;` then
///   `iVar2 = (**(code **)(*piVar4 + 8))(piVar4,&local_88);`, the
///   `FUN_8025c660(auStack_48,piVar4,0)`, `FUN_8025c420`, `FUN_8023cc90`,
///   `FUN_801c7100(uVar3,1,1)`, `FUN_801c0c60(...)` and
///   `FUN_8023cfa0(&local_84,0,auStack_78);` sequence.
///
/// # Arguments
/// - `this`: lift actor; `+0x64` holds the candidate draw object and `+0x124`
///   the scale float.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens one draw iterator, selects/submits one draw object and builds one
/// matrix in the caller's stack frame.
///
/// # Safety
/// `this + 0x64` must hold `0` or a live object with a callable `+8` slot; the
/// locals are sized from the Ghidra frame (`0x3C` iterator, `0x30` matrix).
///
/// # Confidence
/// medium - every call and offset is literal; the scratch-block layout is
/// reconstructed from the stack frame and the roles of the four draw helpers are
/// inferred from their use.
pub unsafe fn repeat_set(this: usize) {
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x88]);
    let base = block.as_mut_ptr() as usize;
    // observed: only the type-record word of the argument struct is stored.
    write_u32(base, W85_TYPE_802F8FF0 as u32);
    let candidate = read_u32(this + DBase::OFFSET_OWNER_SET);
    let mut matched = false;
    if candidate != 0 {
        let vtable = read_u32(candidate as usize) as usize;
        let method = crate::platform::guest_fn!(read_u32(vtable + 8) as usize, fn(u32, u32) -> u32);
        matched = method(candidate, base as u32) != 0;
    }
    let object = if matched { candidate } else { 0 };
    platform::call3(W85_ITER_OPEN, (base + 0x40) as u32, object, 0);
    write_u32(base + 8, platform::call2(W85_ITER_WORD_A, (base + 0x40) as u32, 0));
    let draw = platform::call2(W85_DRAW_OBJECT, (base + 8) as u32, 0);
    platform::call3(W85_DRAW_SELECT, draw, 1, 1);
    write_u32(base + 4, platform::call2(W85_ITER_WORD_B, (base + 0x40) as u32, 0));
    let build = crate::platform::guest_fn!(W85_MTX_SCALE, fn(f32, f32, f32, *mut u8));
    build(
        read_f32(this + DBaseActor::OFFSET_DRAW_ENABLED),
        read_f32(W85_F_6880),
        read_f32(W85_F_6880),
        block.as_mut_ptr().add(0x10),
    );
    platform::call3(W85_DRAW_SUBMIT, (base + 4) as u32, 0, (base + 0x10) as u32);
}

// ---------------------------------------------------------------------------
// 0x800C0570
// ---------------------------------------------------------------------------

/// Pushes a point along its own heading by a distance derived from the block.
///
/// The `x` term starts at `point.x + r2-0x687C * [+0x128]` and the distance is
/// `base + (r2-0x687C * [+0x128] - r2-0x6870)`, where `base` is `r2-0x6878`
/// when `[+0x12C]` (Ghidra `+300`) is `1` and `r2-0x6874` otherwise. The
/// heading `angle` is scaled by `r2-0x686C` and evaluated through the sine and
/// cosine helpers; `flag == 0` subtracts both terms, every other value adds
/// them.
///
/// # Original
/// - Ghidra: `FUN_800c0570` at `0x800C0570` (328 bytes)
/// - Symbol: `daLiftNormalModelDraw_c::side_pos_set( mVec3_c&, int, short )`
/// - Evidence: `work/ghidra/main-gb/export/800c0570_FUN_800c0570.c`
/// - observed: `fVar7 = *param_2 + *(float *)(unaff_r2 + -0x687c) *
///   *(float *)(param_1 + 0x128);`, the `*(int *)(param_1 + 300) == 1` choice
///   between `-0x6878` and `-0x6874`, the
///   `dVar9 = (double)(fVar2 + (... - *(float *)(unaff_r2 + -0x6870)))`
///   distance, the four `FUN_80237c40`/`FUN_80237bd0` calls on
///   `(double)*(float *)(unaff_r2 + -0x686c) * dVar8` and the two
///   `*param_2`/`param_2[1]` store pairs.
/// - observed: the `GQR3` default-mode blocks around `param_4` are the
///   fixed-point-to-single idiom; they are reproduced as `param_4 as f32`,
///   the same reading as [`d_game_com_calc_xy`].
///
/// # Arguments
/// - `this`: stage block; `+0x128` is the raw distance and `+0x12C` the arm
///   selector.
/// - `point`: address of the `[x, y]` float pair rewritten in place.
/// - `flag`: `0` subtracts the rotation, non-zero adds it.
/// - `angle`: the `s16` heading, `+0x120` of the caller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `point[0]` and `point[1]`.
///
/// # Safety
/// `point` must be writable for eight bytes; `this + 0x128` and `this + 0x12C`
/// must be readable.
///
/// # Confidence
/// medium - every offset, constant and sign is literal; the two `GQR3`
/// dequantisation blocks are reproduced as a plain `i16` to `f32` cast.
pub unsafe fn side_pos_set(this: usize, point: usize, flag: u32, angle: i16) {
    let raw = read_f32(W106_F_687C) * f32::from_bits((DActor::at(this).unk_128()) as u32);
    let y = DaLiftNormalModelDrawPoint::at(point).unk_4();
    let x = f32::from_bits(FBase::at(point).id()) + raw;
    let base = if DaLiftNormalModelDraw::at(this).unk_12c() == 1 {
        read_f32(W106_F_6878)
    } else {
        read_f32(W106_F_6874)
    };
    let distance = (base + (raw - read_f32(W106_F_6870))) as f64;
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = (read_f32(W106_F_686C) * angle as u16 as f32) as f64;
    if flag == 0 {
        // observed: `fmuls f1,f31,f1` then `fsubs`/`fadds`: two single roundings.
        let cosine = call1_f64(W100_TRIG_COS, radians);
        FBase::at(point).set_id((crate::platform::fsubs(x as f64, crate::platform::fmuls(distance, cosine) as f64)).to_bits());
        let sine = call1_f64(W102_TRIG_SIN, radians);
        DaLiftNormalModelDrawPoint::at(point).set_unk_4(crate::platform::fsubs(y as f64, crate::platform::fmuls(distance, sine) as f64));
    } else {
        let cosine = call1_f64(W100_TRIG_COS, radians);
        FBase::at(point).set_id((crate::platform::fadds(x as f64, crate::platform::fmuls(distance, cosine) as f64)).to_bits());
        let sine = call1_f64(W102_TRIG_SIN, radians);
        DaLiftNormalModelDrawPoint::at(point).set_unk_4(crate::platform::fadds(y as f64, crate::platform::fmuls(distance, sine) as f64));
    }
}

// ---------------------------------------------------------------------------
// 0x800C07B0
// ---------------------------------------------------------------------------

/// Rebuilds the three child models of a stage block.
///
/// The three `u16` angles at `+0x11C..+0x120` rotate everything. Model `+0x20`
/// uses the `+0xE0..+0xE8` plus `+0xF8..+0x100` position after
/// [`side_pos_set`] with flag `0` and a zero translation; model `+0x60` (only
/// when `+0x124` is set) uses the `+0xEC..+0xF4` position with the same sums
/// and passes `+0x124` as the first word of the `0x8016A150` vector; model `+0xA0` reuses the first
/// position, pushes it forward with flag `1`, drops it by `r2-0x6878` when
/// `+0x12C == 1`, and binds a zero translation.
///
/// # Original
/// - Ghidra: `FUN_800c07b0` at `0x800C07B0` (812 bytes)
/// - Symbol: `daLiftNormalModelDraw_c::draw( void )`
/// - Evidence: `work/ghidra/main-gb/export/800c07b0_FUN_800c07b0.c`
/// - observed: the three `local_54 = *(float *)(param_1 + 0xe0) +
///   *(float *)(param_1 + 0xf8)` style triples, `FUN_800c0570(param_1,
///   &local_54,0)` / `FUN_800c0570(param_1,&local_54,1,(int)local_70)`, the
///   `if (*(float *)(param_1 + 0x124) != *(float *)(unaff_r2 + -0x6868))`
///   guard, the three `FUN_801c0bd0` matrix builds, and the
///   `FUN_8016a170`/`FUN_8016a150`/`FUN_8016a1a0` plus
///   `(**(code **)(*(int *)(param_1 + 0x20) + 0x14))` triples for `+0x20`,
///   `+0x60` and `+0xa0`.
/// - unknown: the first `FUN_800c0570` call prints only three arguments; the
///   fourth (heading) register is dropped by the export, so the body passes the
///   same `+0x120` angle the second call prints.
///
/// # Arguments
/// - `this`: stage block; `+0xE0..+0x100` are the two position triples,
///   `+0x11C..+0x120` the three angles, `+0x124` the second model's z offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites three model matrices and calls the `+0x14` virtual of each.
///
/// # Safety
/// `this + 0xE0 .. this + 0x124` must be readable and the three model records
/// at `+0x20`/`+0x60`/`+0xA0` must be live with a `+0x14` vtable slot.
///
/// # Confidence
/// medium - every offset, call and store is literal; the dropped heading
/// argument of the first call is the only inference.
pub unsafe fn draw_800c07b0(this: usize) {
    // observed: one angle triple at r1+0x2C, handed by address to 0x80064AF0 at
    // 0x800C0834, 0x800C0928 and 0x800C0A3C. The backends in the table
    // 0x802F4A18 only move the position.
    let mut angles = crate::platform::GuestLocal::new( [
        read_u16(this + DBaseActor::OFFSET_ACCEL),
        DaLiftNormalModelDraw::at(this).unk_11e(),
        read_u16(this + DBaseActor::OFFSET_FLAGS_120),
    ]);
    let heading = angles[2] as i16;
    let zero = read_f32(W106_F_6880);
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).scale().y() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().y(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().z() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().z(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().x() + read_f32(this + DBaseActor::OFFSET_ANGLE),
    ]);
    crate::platform::in_frame(0x800C_0570, || side_pos_set(this, point.as_mut_ptr() as usize, 0, heading));
    let translate = [zero, zero, zero];
    w106_bind_model(this, 0x20, &mut point, &mut angles, &translate);

    if read_f32(this + DBaseActor::OFFSET_DRAW_ENABLED) != read_f32(W106_F_6868) {
        let mut second = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(this as usize).speed().y() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().y(),
            crate::game::layouts::DBaseActor::at(this as usize).speed().z() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().z(),
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().x() + read_f32(this + DBaseActor::OFFSET_ANGLE),
        ]);
        // `stfs f4,0x58(r1)`: `+0x124` is the vector's first word (x).
        let offset = [read_f32(this + DBaseActor::OFFSET_DRAW_ENABLED), zero, zero];
        w106_bind_model(this, 0x60, &mut second, &mut angles, &offset);
    }

    let mut third = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).scale().y() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().y(),
        crate::game::layouts::DBaseActor::at(this as usize).scale().z() + crate::game::layouts::DBaseActor::at(this as usize).speed_target().z(),
        crate::game::layouts::DBaseActor::at(this as usize).speed().x() + read_f32(this + DBaseActor::OFFSET_ANGLE),
    ]);
    // observed: 0x800C09E8 `lha r6,0x30(r1)`, read from the triple again.
    let heading = angles[2] as i16;
    crate::platform::in_frame(0x800C_0570, || side_pos_set(this, third.as_mut_ptr() as usize, 1, heading));
    if DaLiftNormalModelDraw::at(this).unk_12c() == 1 {
        third[2] -= read_f32(W106_F_6878);
    }
    let translate = [zero, zero, zero];
    w106_bind_model(this, 0xA0, &mut third, &mut angles, &translate);
}
