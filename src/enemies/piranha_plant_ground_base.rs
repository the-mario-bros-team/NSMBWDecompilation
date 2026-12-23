//! `daEnJimenPakkunBase_c`: 19 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


// ---------------------------------------------------------------------------
// Model load and per-frame body
// ---------------------------------------------------------------------------

/// Builds the `daEnJimenFPakkun_c` render state: one resource accessor at
/// `+0x524`, the `g3d/pakkun.brres` model at `+0x540`, the `+0x544` part
/// adapter with the `pakkun`/`attack`/`damage` clips, and the `+0x584` /
/// `+0x5BC` holders.
///
/// Sequence (observed, instruction by instruction):
/// 1. `0x800690C0(+0x524, -1, 0x80377C48, 0, 0x20)` builds the accessor;
/// 2. `0x800DF180(*(0x8042A038) + 4, "pakkun", "g3d/pakkun.brres")` loads the
///    archive and stores the result at `+0x540`;
/// 3. `0x80239E30(+0x540, "pakkun")` resolves the model; the handle is
///    remembered in `r30`;
/// 4. `0x80169D90(+0x544, &model, +0x524, 0x120, 1, 0)` builds the part
///    adapter, then `0x80064BD0(+0x544)` closes it;
/// 5. `0x8023A0B0(+0x540, "attack")` and `0x8023A190(+0x540, "damage")`
///    resolve the two clips; `0x801650D0(+0x584, &model, &attack, +0x524, 0)`
///    and `0x80165C30(+0x5BC, &model, &damage, +0x524, 0, 1)` build the two
///    holders;
/// 6. `0x80165FD0(+0x5BC, +0x544, &damage, 0, 1)` links them, the virtual
///    slot `+0x18` of `+0x544` receives `+0x5BC`, and both
///    `0x801662F0`/`0x80166310` apply the SDA2 `0.0f` rate;
/// 7. `0x8016A8E0(+0x524)` finalises the accessor.
///
/// # Original
/// - Ghidra: `FUN_8002f0e0` at `0x8002F0E0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f0e0_FUN_8002f0e0.c`
/// - observed: the prologue opens at `0x8002F0E0` and the only `blr` is at
///   `0x8002F240`, so the real extent is `0x160` (352 bytes); the
///   `functions.tsv` size is four bytes larger.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x524`, `+0x540`,
///   `+0x544`, `+0x584` and `+0x5BC` are written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, allocates the model and two clip holders, and
/// links them into the adapter. The resource system must already be up.
///
/// # Safety
/// `actor` must be a live actor and the archive/resource system initialised;
/// `+0x544` must be a valid object whose vtable holds slot `+0x18`.
///
/// # Confidence
/// high - every call, offset, name string and constant is literal; the
/// adapter/holder roles come from the identical big-shell body in
/// `crate::game::bases`.
pub unsafe fn da_en_jimen_pakkun_base_create_mdl(actor: usize) {
    call5(
        FN_800690C0_F,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48_F),
        0,
        0x20,
    );

    // +0x540: archive/model slot filled by the loader.
    let mut model = crate::platform::GuestLocal::new( platform::call3(
        FN_800DF180_F,
        platform::read_u32(G_SDA_5648_F) + 4,
        S_PAKKUN_F as u32,
        S_G3D_PAKKUN_BRRES_F as u32,
    ));
    platform::write_u32(actor + 0x540, *model);

    *model = platform::call2(FN_80239E30_F, (actor + 0x540) as u32, S_PAKKUN_F as u32);
    platform::call6(
        FN_80169D90_F,
        (actor + 0x544) as u32,
        p32((model.as_ptr() as *const u32) as usize),
        (actor + 0x524) as u32,
        0x120,
        1,
        0,
    );
    platform::call1(FN_80064BD0_F, (actor + 0x544) as u32);

    let attack = crate::platform::GuestLocal::new( platform::call2(FN_8023A0B0_F, (actor + 0x540) as u32, S_ATTACK_F as u32));
    platform::call5(
        FN_801650D0_F,
        (actor + 0x584) as u32,
        p32((model.as_ptr() as *const u32) as usize),
        p32((attack.as_ptr() as *const u32) as usize),
        (actor + 0x524) as u32,
        0,
    );

    let damage = crate::platform::GuestLocal::new( platform::call2(FN_8023A190_F, (actor + 0x540) as u32, S_DAMAGE_F as u32));
    platform::call6(
        FN_80165C30_F,
        (actor + 0x5BC) as u32,
        p32((model.as_ptr() as *const u32) as usize),
        p32((damage.as_ptr() as *const u32) as usize),
        (actor + 0x524) as u32,
        0,
        1,
    );

    platform::call5(
        FN_80165FD0_F,
        (actor + 0x5BC) as u32,
        (actor + 0x544) as u32,
        p32((damage.as_ptr() as *const u32) as usize),
        0,
        1,
    );

    // observed: `(**(code **)(*(int *)(actor + 0x544) + 0x18))(...)`
    // receives the part object and the `+0x5BC` holder.
    let attach = vtable_method(actor + 0x544, 0, 0x18);
    platform::call2(attach, (actor + 0x544) as u32, (actor + 0x5BC) as u32);

    w205f_call_f32_u32x2(
        FN_801662F0_F,
        read_f32(F32_SDA2_7C14_F),
        (actor + 0x5BC) as u32,
        0,
    );
    w205f_call_f32_u32x2(
        FN_80166310_F,
        read_f32(F32_SDA2_7C14_F),
        (actor + 0x5BC) as u32,
        0,
    );

    platform::call1(FN_8016A8E0_F, (actor + 0x524) as u32);
}

/// Rebuilds the `+0x7C` matrix from the actor position and angles, applies
/// the two 16-unit offsets, hands the result to the `+0x544` part object and
/// copies the `+0x464` translation.
///
/// Sequence (observed):
/// 1. `(x, y, z) = (+0xAC, +0xB0 - 1.0f, +0xB4)` and
///    `angles = (+0x100, +0x102, +0x104)`; `0x80064AF0` packs them in place;
/// 2. `0x801C0BD0(x, y, z, +0x7C)` builds the base matrix;
/// 3. the Z (`+0x104`), then Y (`+0x102`) rotations are post-multiplied by
///    `0x8016EEF0`/`0x8016EDD0`;
/// 4. `0x801C0BD0(0.0f, 16.0f, 0.0f)` and its concatenation shift the matrix
///    up, then the X (`+0x100`) rotation goes in through `0x8016ECB0`;
/// 5. `0x801C0BD0(0.0f, -16.0f, 0.0f)` and its concatenation shift it back;
/// 6. `0x8016A170(+0x544, +0x7C)`, `0x8016A150(+0x544, +0x464)` and
///    `0x8016A1A0(+0x544, 0)` push the transform to the part object, then
///    [`da_en_jimen_pakkun_base_calc_jnt`] samples the two nodes.
///
/// # Original
/// - Ghidra: `FUN_8002f3f0` at `0x8002F3F0` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f3f0_FUN_8002f3f0.c`
/// - observed: the only `blr` is at `0x8002F53C`, so the real extent is
///   `0x150` (336 bytes), the same as the `functions.tsv` size.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; reads `+0xAC..+0xB4`,
///   `+0x100..+0x104` and `+0x464..+0x46C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 0x30-byte matrix at `+0x7C`, three halfword angles are
/// rewritten in place by `0x80064AF0`, and the `+0x544` part object is
/// updated twice by [`da_en_jimen_pakkun_base_calc_jnt`].
///
/// # Safety
/// `actor` must be live; `+0x7C` must address 0x30 writable bytes and
/// `+0x544` must be a constructed part object.
///
/// # Confidence
/// high - every constant, rotation slot and copy is literal; the
/// Z/Y/X attribution of `0x8016EEF0`/`0x8016EDD0`/`0x8016ECB0` follows the
/// already-translated call site in `crate::engine::display`.
pub unsafe fn da_en_jimen_pakkun_base_calc_mdl(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - read_f32(F32_SDA2_7C18_F),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16),
    ]);
    platform::call3(
        FN_80064AF0_F,
        p32(point.as_mut_ptr() as usize),
        p32(angles.as_mut_ptr() as usize),
        1,
    );

    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        point[0] as f64,
        point[1] as f64,
        point[2] as f64,
        (actor + 0x7C) as u32,
    );

    // observed: the Z angle (`+0x104`) is applied first, then Y (`+0x102`).
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    platform::call2(FN_8016EEF0_F, (actor + 0x7C) as u32, p32(angle_z.as_mut_ptr() as usize));
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    platform::call2(FN_8016EDD0_F, (actor + 0x7C) as u32, p32(angle_y.as_mut_ptr() as usize));

    let mut offset = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7C10_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        (actor + 0x7C) as u32,
        p32(offset.as_ptr() as usize),
        (actor + 0x7C) as u32,
    );

    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    platform::call2(FN_8016ECB0_F, (actor + 0x7C) as u32, p32(angle_x.as_mut_ptr() as usize));

    let mut back = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7C0C_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(back.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        (actor + 0x7C) as u32,
        p32(back.as_ptr() as usize),
        (actor + 0x7C) as u32,
    );

    platform::call2(FN_8016A170_F, (actor + 0x544) as u32, (actor + 0x7C) as u32);

    let mut translation = crate::platform::GuestLocal::new( [
        read_f32(actor + 0x464),
        read_f32(actor + 0x468),
        read_f32(actor + 0x46C),
    ]);
    platform::call2(
        FN_8016A150_F,
        (actor + 0x544) as u32,
        p32(translation.as_mut_ptr() as usize),
    );
    platform::call2(FN_8016A1A0_F, (actor + 0x544) as u32, 0);

    platform::in_frame(0x8002_F730u32, || da_en_jimen_pakkun_base_calc_jnt(actor));
}

/// Derives the actor's hit-box window at `+0x6A8..+0x6B4` from the current
/// position and the two sampled nodes.
///
/// In plain English: store the X/Y deltas to the `+0x730` node at
/// `+0x164`/`+0x168`, then build the four window words as
/// `0.5 * (node + position) - position`, with the half-height clamped to at
/// least `3.0` and the direction-dependent `-28.0`/`+28.0` folded into the
/// vertical centre when `+0x764 == 1` (down/left) versus `0` (up/right).
///
/// # Original
/// - Ghidra: `FUN_8002f540` at `0x8002F540` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f540_FUN_8002f540.c`
/// - observed: the only `blr` is at `0x8002F5E8`, so the real extent is
///   `0xA8` (168 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; reads `+0xAC..+0xB0`,
///   `+0x73C`, `+0x740` and `+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six floats at `+0x164`, `+0x168` and `+0x6A8..+0x6B4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the fsubs/fadds order, the `fabs`+`frsp` clamp and the
/// `-28.0`/`+28.0` select are all read directly from the instruction words.
pub unsafe fn da_en_jimen_pakkun_base_calc_cc_info(actor: usize) {
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(read_f32(actor + 0x730) - crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(read_f32(actor + 0x734) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y());

    // observed: `+0x764 == 1` selects -28.0f, every other value +28.0f.
    let direction = if platform::read_i32(actor + 0x764) == 1 {
        read_f32(F32_SDA2_7C08_F)
    } else {
        read_f32(F32_SDA2_7C04_F)
    };

    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y();
    let scale = read_f32(F32_SDA2_7C00_F);

    let mut half_height = (scale * (read_f32(actor + 0x73C) - x)).abs();
    if half_height < read_f32(F32_SDA2_7BFC_F) {
        half_height = read_f32(F32_SDA2_7BFC_F);
    }

    write_f32(actor + 0x6A8, scale * (read_f32(actor + 0x73C) + x) - x);
    write_f32(
        actor + 0x6AC,
        // observed: `fadds f2,+0x740,y` first, then `direction +`.
        scale * (direction + (read_f32(actor + 0x740) + y)) - y,
    );
    write_f32(actor + 0x6B0, half_height);
    write_f32(actor + 0x6B4, (scale * (read_f32(actor + 0x740) - y)).abs());
}

/// Samples node `6` and node `8` of the `+0x544` part object into the five
/// points `+0x730`, `+0x73C`, `+0x748` and `+0x754`.
///
/// Sequence (observed):
/// 1. `0x80168180(+0x544, 6, &matrix)` reads node 6;
/// 2. `+12.0` is concatenated, `0x8016F130` stores the result at `+0x730`;
/// 3. `-12.0` is concatenated, `+8.0` is concatenated, `0x8016F130` stores the
///    result at `+0x73C`;
/// 4. `-8.0` is concatenated, `+12.0` is concatenated, `0x8016F130` stores the
///    result at `+0x748`;
/// 5. `0x8016F150` resets the scratch block, node `8` is read and
///    `0x8016F130` stores the last point at `+0x754`.
///
/// # Original
/// - Ghidra: `FUN_8002f730` at `0x8002F730` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f730_FUN_8002f730.c`
/// - observed: the only `blr` is at `0x8002F860`, so the real extent is
///   `0x130` (304 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x544` is the part object
///   and `+0x730..+0x754` receive the five points.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five 3-float stores, plus whatever `0x80168180`/`0x8016F150` do to the
/// part object and the scratch matrix.
///
/// # Safety
/// `actor` must be live; nodes `6` and `8` of `+0x544` must exist.
///
/// # Confidence
/// high - the five offsets and their order are literal; the node indices and
/// the 0x30-byte matrix block are the ones the export shows.
pub unsafe fn da_en_jimen_pakkun_base_calc_jnt(actor: usize) {
    // The original's stack slots: the matrix at `r1 + 0xF8`, the offsets at
    // `0xC8`, `0x98`, `0x68`, `0x38` and `0x08`.
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0xF8, [0u8; 0x30]);

    platform::call3(
        FN_80168180_F,
        (actor + 0x544) as u32,
        6,
        p32(matrix.as_mut_ptr() as usize),
    );

    // observed: the five offsets sit in five distinct stack slots of the
    // original, so they stay five distinct blocks here.
    let mut offset_a = crate::platform::GuestLocal::at_frame_unwritten(0xC8, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF0_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_a.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_a.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x730) as u32,
    );

    let mut offset_b = crate::platform::GuestLocal::at_frame_unwritten(0x98, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BEC_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_b.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_b.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );

    let mut offset_c = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF8_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_c.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_c.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x73C) as u32,
    );

    let mut offset_d = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BE8_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_d.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_d.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );

    let mut offset_e = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF0_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_e.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_e.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x748) as u32,
    );
    platform::call1(FN_8016F150_F, p32(matrix.as_mut_ptr() as usize));

    platform::call3(
        FN_80168180_F,
        (actor + 0x544) as u32,
        8,
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x754) as u32,
    );
}

// ---------------------------------------------------------------------------
// Contact handlers and the clip blend
// ---------------------------------------------------------------------------

/// Forwards three words to `0x80095C80` unless the mode predicate
/// `0x800964A0` answers non-zero.
///
/// # Original
/// - Ghidra: `FUN_8002f910` at `0x8002F910` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f910_FUN_8002f910.c`
/// - observed: the only `blr` is at `0x8002F96C`, so the real extent is
///   `0x5C` (92 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `a`, `b`, `c`: the three words the C forwards unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the collision response only when the predicate is clear.
///
/// # Safety
/// The forwarded words must be valid for `0x80095C80`.
///
/// # Confidence
/// medium - guard and forwarding are literal, but both callees are
/// unprototyped, so the meaning of the three words stays `unknown:`; the
/// body is byte-identical to `0x80688860` in `crate::game::bases`.
pub unsafe fn da_en_jimen_pakkun_base_normal_vs_yoshi_hit_check(a: u32, b: u32, c: u32) {
    if crate::platform::call4(FN_800964A0_F, a, b, c, 1) == 0 {
        platform::call3(FN_80095C80_F, a, b, c);
    }
}

/// First contact reply: arm the per-class cooldown slot and post sound
/// `0x161` at the actor position.
///
/// Sequence (observed): the second word of `contact` is the player object;
/// its name byte (virtual slot `+0x6C` of the `+0x60` vtable) indexes the
/// 16-bit cooldown array at `+0x504`. When that slot is still zero, store
/// `0x10`, call virtual slot `+0x258` of the actor's own `+0x60` vtable with
/// the player object, and post `0x161` with the `+0xAC` position.
///
/// # Original
/// - Ghidra: `FUN_8002f970` at `0x8002F970` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f970_FUN_8002f970.c`
/// - observed: the only `blr` is at `0x8002FA4C`, so the real extent is
///   `0xDC` (220 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x60` is the vtable slot
///   holder, `+0x504` the cooldown array and `+0xAC` the position.
/// - `_unused`: the export's second word (`r4`), never read.
/// - `contact`: contact record; `+0x04` is the player object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes one `u16` cooldown, calls one virtual method and posts one sound.
///
/// # Safety
/// `actor` and `contact` must be live; the player object must have the `+0x60`
/// vtable and the cooldown index must stay inside the `+0x504` array.
///
/// # Confidence
/// medium - the guard, the `0x10`, the two virtual slots and the `0x161` sound
/// are literal; the `+0x504` array's element type and the class byte's
/// meaning are inferred from their use.
pub unsafe fn da_en_jimen_pakkun_base_hit_callback_yoshi_hip_attk(actor: usize, _unused: u32, contact: usize) -> u32 {
    let other = platform::read_u32(contact + 4) as usize;

    let name = platform::call1(
        vtable_method(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    // observed: extsb + `<<1` gives the signed byte index times two.
    let index = (platform::read_u8(name) as i8 as i32) as u32;
    let slot = actor
        .wrapping_add(index.wrapping_mul(2) as usize)
        .wrapping_add(0x504);

    if platform::read_u16(slot) == 0 {
        // observed: the accessor is re-invoked, so the store recomputes the
        // index instead of reusing the compare's slot.
        let name = platform::call1(
            vtable_method(other, 0x60, 0x6C),
            other as u32,
        ) as usize;
        let index = (platform::read_u8(name) as i8 as i32) as u32;
        let store = actor
            .wrapping_add(index.wrapping_mul(2) as usize)
            .wrapping_add(0x504);
        platform::write_u16(store, 0x10);

        let answer = vtable_method(actor, 0x60, 0x258);
        platform::call2(answer, actor as u32, other as u32);

        let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(
            FN_8006A4B0_F,
            p32(record.as_mut_ptr() as usize),
            (actor + 0xAC) as u32,
        );
        platform::call4(
            FN_80197F00_F,
            platform::read_u32(G_SDA_5924_F),
            0x161,
            p32(record.as_mut_ptr() as usize),
            0,
        );
    }
    1
}

/// Damage contact reply: latch `+0x760`, run the `+0x224` start slot, request
/// the crush effect and sound `0x17B`, then answer through slot `+0x140`.
///
/// Sequence (observed):
/// 1. when `+0x760` is already non-zero, return `1`;
/// 2. store `1`, then call virtual slot `+0x224` of the actor's `+0x60`
///    vtable;
/// 3. `side = (player + 0xE8 < 0.0f) or 1 for NaN` - the export's
///    `clz(0.0 <= v) >> 5` is exact only for ordered `v`, so the Rust form is
///    `!(v >= 0.0f)` (see the note below);
/// 4. `0x8006CED0(&position, actor)` reads the position and
///    `0x80066630(*(0x80429D40), &position, side, 1, 0)` requests the effect;
/// 5. when the player's class byte is `0..3`, spawn
///    `0x800E20A0(0.0, 24.0, *(0x8042A050), actor, 0x8009F6D0(+0x510), class)`;
/// 6. post sound `0x17B` at `+0xAC`, then call the actor's `+0x140` slot with
///    the player object and return `1`.
///
/// # Original
/// - Ghidra: `FUN_8002fa50` at `0x8002FA50` (324 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002fa50_FUN_8002fa50.c`
/// - observed: the only `blr` is at `0x8002FB90`, so the real extent is
///   `0x140` (320 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x760` is the latch,
///   `+0x510` the attack word and `+0xAC` the position.
/// - `_unused`: the export's second word (`r4`), never read.
/// - `contact`: contact record; `+0x04` is the player object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Latches `+0x760`, requests one effect and one sound, calls two virtual
/// slots and may spawn one contact effect.
///
/// # Safety
/// `actor` and `contact` must be live; the two managers must be initialised
/// before the effect/sound requests.
///
/// # Confidence
/// medium - all calls, offsets, constants and both virtual slots are literal;
/// the effect manager identities are the ones already documented in
/// `crate::game::enemies` for the identical REL body `0x80AE6D70`, while the
/// two manager roles themselves stay inferred.
pub unsafe fn da_en_jimen_pakkun_base_hit_callback_fire(actor: usize, _unused: u32, contact: usize) -> u32 {
    if platform::read_u32(actor + 0x760) != 0 {
        return 1;
    }
    platform::write_u32(actor + 0x760, 1);

    // observed: slot +0x224 is entered with the actor in `r3`.
    let start = vtable_method(actor, 0x60, 0x224);
    platform::call1(start, actor as u32);

    let other = platform::read_u32(contact + 4) as usize;
    // observed: `fcmpo` + `cror 2,1,2` (GT|EQ) + `mfcr`/`rlwinm 3,31,31` +
    // `cntlzw` gives 1 exactly when the merged bit is clear, i.e. for
    // `v < 0.0` **and for unordered**.  `v < 0.0` alone would answer 0 for
    // NaN, so the exact form is `!(v >= 0.0)`.
    let side = (!(read_f32(other + 0xE8) >= read_f32(F32_SDA2_7C14_F))) as u32;

    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    platform::call2(
        FN_8006CED0_F,
        p32(position.as_mut_ptr() as usize),
        actor as u32,
    );
    platform::call5(
        FN_80066630_F,
        platform::read_u32(G_SDA_5940_F),
        p32(position.as_ptr() as usize),
        side,
        1,
        0,
    );

    let name = platform::call1(
        vtable_method(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let class_byte = platform::read_u8(name) as i8;
    if (class_byte as i32 as u32) < 4 {
        let attack = platform::call1(FN_8009F6D0_F, (actor + 0x510) as u32);
        w205f_call_f64x2_u32x4(
            FN_800E20A0_F,
            read_f32(F32_SDA2_63F8_F) as f64,
            read_f32(F32_SDA2_63F4_F) as f64,
            platform::read_u32(G_SDA_5630_F),
            actor as u32,
            attack,
            class_byte as i32 as u32,
        );
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        (actor + 0xAC) as u32,
    );
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x17B,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    let finish = vtable_method(actor, 0x60, 0x140);
    platform::call2(finish, actor as u32, other as u32);
    1
}

/// Binds one named clip to the `+0x584` holder and blends it onto `+0x544`.
///
/// Sequence (observed): `0x8023A0B0(+0x540, clip)` resolves the handle,
/// `0x801651F0(+0x584, +0x544, &handle, loop_flag)` binds it, and
/// `0x80169F80(blend, +0x544, +0x584)` applies the blend. The blend arrives
/// as an `f64` in `f1`, which is why the export prints the first parameter as
/// `undefined8`.
///
/// # Original
/// - Ghidra: `FUN_80030140` at `0x80030140` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030140_FUN_80030140.c`
/// - observed: the prologue saves `f31` with `stfd r31` and copies `f1` into
///   it (`fmr f31,f1`), which proves the double argument; the only `blr` is
///   at `0x800301AC`, so the real extent is `0x6C` (108 bytes), four bytes
///   short of the `functions.tsv` size.
///
/// # Arguments
/// - `blend`: the `f64` blend weight.
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x540` is the model bank,
///   `+0x544` the part object and `+0x584` the clip holder.
/// - `clip`: the clip-name string address.
/// - `loop_flag`: the fourth argument of `0x801651F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the holder's clip and starts the blend.
///
/// # Safety
/// `actor` must be live, `clip` must point to a NUL-terminated name and the
/// model bank must be initialised.
///
/// # Confidence
/// high - three calls and the `f64` receiver are literal; the call shape is
/// the one already documented for the identical REL body `0x80A8F330`'s
/// callees in `crate::game::enemies`.
pub unsafe fn da_en_jimen_pakkun_base_set_anm(blend: f64, actor: usize, clip: u32, loop_flag: u32) {
    let handle = crate::platform::GuestLocal::new( platform::call2(FN_8023A0B0_F, (actor + 0x540) as u32, clip));
    platform::call4(
        FN_801651F0_F,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        p32((handle.as_ptr() as *const u32) as usize),
        loop_flag,
    );
    w205f_call_f64_u32x2(FN_80169F80_F, blend, (actor + 0x544) as u32, (actor + 0x584) as u32);
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Freezes the actor: binds the `"freeze"` clip with blend `0.0` and loop flag
/// `1`, zeroes the `+0x584` holder scale, then latches the signed halfword at
/// `+0x102` into the owner-indexed angle limit table.
///
/// Sequence (observed):
/// 1. `0x80030140(0.0f (as `f64` in `f1`), this, "freeze", 1)`;
/// 2. `0x801680E0(0.0f, this + 0x584)`;
/// 3. `+0x348 = (i16)(+0x102) < 0 ? 1 : 0`;
/// 4. `+0x102 = (u16)0x8042C1A4[+0x348]` - the pair is `{0x2000, 0xE000}`,
///    i.e. `{8192, -8192}`, so the latch restores the sign that step 3 read.
///
/// # Original
/// - Ghidra: `FUN_800301b0` at `0x800301B0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800301b0_FUN_800301b0.c`
/// - observed: the only `blr` is at `0x80030228`, so the real extent is `0x7C`
///   (124 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x102` is the signed angle halfword, `+0x348` the
///   owner index and `+0x584` the clip holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `+0x584` clip, sets its scale to `0.0`, and rewrites `+0x348`
/// and `+0x102`.
///
/// # Safety
/// `this` must be a live actor record and the model bank behind `+0x540` must
/// be initialised.
///
/// # Confidence
/// high - two calls, the `lha`/`cmpi`/`sth` sequence and the `lhzx` into
/// `0x8042C1A4` are literal; the clip name `"freeze"` and the `{8192, -8192}`
/// table pair were read out of the ELF image.
///
/// Ghidra: 800301b0 800301b0_FUN_800301b0.c
pub unsafe fn da_en_jimen_pakkun_base_set_ice_anm(this: usize) {
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(read_f32(F32_SDA2_7C14_F) as f64, this, S_FREEZE_A as u32, 1));
    call_f32_u32(FN_801680E0, read_f32(F32_SDA2_7C14_F), p32(this + 0x584));

    let limit = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0;
    crate::game::layouts::DActor::at(this as usize).set_facing(limit as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_ANGLE_LIMITS + (limit as usize) * 2)) as i16);
}

/// Builds the death effect point, posts the per-tick death sound and stamps
/// the static parameter block onto the actor.
///
/// Sequence (observed):
/// 1. effect point = `(+0xAC + +0xD0, +0xB0 + +0xD4, 5500.0f)`;
/// 2. `mode` `0` or `1` additionally hands that point to `0x800943D0`;
/// 3. `manager = *(r13 - 0x5770)`; `0x800A7C60(manager, manager+0x154,
///    this + 0xAC)` posts the death-sound table entry for the current counter;
/// 4. `0x800A7C00(manager, 0)` advances (and caps) that counter;
/// 5. `0x8009F6F0(this + 0x510, manager+0x154)` is called and its result is
///    discarded;
/// 6. `+0x432 = 1`, then the block at `0x802EE5E8` is stamped (see below).
///
/// Stamped fields (observed, in this order): `+0x414 = block[0]`,
/// `+0x418 = block[1]` (both `0.0f`), `+0x41C = *(r2 - 0x6DA8)` (`-4.0f`),
/// `+0x420 = *(r2 - 0x6DB0)` (`-0.24375f`), `+0x424 = block[0x10]`
/// (`0x80357D74`), `+0x428 = block[0]` (`0`), `+0x42C = block[0x18]`
/// (`0xFFFFFFFF`), `+0x430 = (u8)+0x348`, `+0x431 = block[0x1C] >> 16`
/// (`0x32`), `+0x432 = 1`.
///
/// # Original
/// - Ghidra: `FUN_80030310` at `0x80030310` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030310_FUN_80030310.c`
/// - observed: the only `blr` is at `0x8003043C`, so the real extent is `0x130`
///   (304 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0xAC..+0xB4` is the position, `+0xD0`/`+0xD4` the
///   per-actor offset, `+0x348` the owner byte and `+0x510` the attack word.
/// - `mode`: `0` or `1` selects the extra `0x800943D0` effect request.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May post one effect, posts one sound and advances the sound counter, then
/// rewrites `+0x414..+0x432`.
///
/// # Safety
/// `this` must be writable through `+0x432` and the sound manager behind
/// `r13 - 0x5770` must be initialised.
///
/// # Confidence
/// high - every offset, the `fadds` pair, the two mode tests and the nine
/// stamped fields are literal. The one place Ghidra differs from the
/// disassembly is `+0x428`: the export stores the `0x8009F6F0` result there,
/// but `r3` is reloaded with `lfs r3,0x18(r1)` (the block's `+0x00` word) before
/// the `stw`, so the result is discarded and `+0x428` receives `0`. That
/// matches lane E's sibling block `0x802EE538`, whose `+0x14` word
/// (`0xFFFFFFFF`) `da_en_dpakkun_base_set_death_info_vanish` stores into the same field, so `+0x428` is a
/// signed index that this class initialises to `0` and that
/// [`da_en_jimen_pakkun_base_initialize_state_die_other`]/[`da_en_jimen_pakkun_base_initialize_state_die_ice_break`] guard with `>= 0`. The block, SDA2 and
/// table bytes were read out of `sys/main.dol`.
///
/// Ghidra: 80030310 80030310_FUN_80030310.c
pub unsafe fn da_en_jimen_pakkun_base_set_death_info_quake(this: usize, mode: u32) {
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        read_f32(F32_SDA2_7BE4_A),
    ]);
    if mode == 0 || mode == 1 {
        platform::call1(FN_800943D0_A, p32(point.as_mut_ptr() as usize));
    }

    let manager = platform::read_u32(W203_ACTOR_MANAGER) as usize;
    platform::call3(
        FN_800A7C60_A,
        manager as u32,
        platform::read_u32(manager + 0x154),
        (this + 0xAC) as u32,
    );
    platform::call2(FN_800A7C00_A, manager as u32, 0);

    // observed: the counter is re-read after 0x800A7C00 advanced it, and the
    // clamped result is not stored anywhere.
    // `stw r3,0x428`: the call's result is stored.
    let kind = platform::call2(
        FN_8009F6F0_A,
        (this + 0x510) as u32,
        platform::read_u32(manager + 0x154),
    );

    crate::game::layouts::DEn::at(this as usize).set_death_pending(1);
    crate::game::layouts::DEn::at(this as usize).set_death_speed_x(read_f32(BLOCK_802EE5E8_A));
    crate::game::layouts::DEn::at(this as usize).set_death_speed_y(read_f32(BLOCK_802EE5E8_A + 0x04));
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    crate::game::layouts::DEn::at(this as usize).set_death_accel(read_f32(F32_SDA2_6DB0));
    crate::game::layouts::DEn::at(this as usize).set_death_state(platform::read_u32(BLOCK_802EE5E8_A + 0x10));
    crate::game::layouts::DEn::at(this as usize).set_death_unk_428(kind);
    crate::game::layouts::DEn::at(this as usize).set_death_unk_42c(platform::read_u32(BLOCK_802EE5E8_A + 0x18));
    crate::game::layouts::DEn::at(this as usize).set_death_variant(crate::game::layouts::DActor::at(this as usize).facing());
    crate::game::layouts::DEn::at(this as usize).set_death_killer_slot((platform::read_u32(BLOCK_802EE5E8_A + 0x1C) >> 16) as u8);
}

/// Death reply: binds the `"dead"` clip at blend `1.0` with loop flag `1`,
/// runs two virtual slots of the `+0x60` core, optionally spawns one effect and
/// latches `+0x360`.
///
/// Sequence (observed):
/// 1. `0x80030140(1.0f (as `f64`), this, "dead", 1)`;
/// 2. slot `+0x98` and then slot `+0x2B0` of `*(this + 0x60)`, both with `this`
///    in `r3`;
/// 3. `kind = (i32)+0x428`, `type = (i8)+0x431`; when `kind >= 0`:
///    - `(u32)type <= 3` -> `0x800E20A0(0.0, 24.0, manager, this, kind, type)`;
///    - else `type == 50` -> `0x800E23C0(0.0, 24.0, manager, this)`;
/// 4. `+0x360 = 1`.
///
/// # Original
/// - Ghidra: `FUN_80030440` at `0x80030440` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030440_FUN_80030440.c`
/// - observed: the only `blr` is at `0x800304F4`, so the real extent is `0xB8`
///   (184 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x428` is the effect/kind index, `+0x431` the
///   controller-type byte and `+0x360` the latched reply flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the clip, calls two virtual slots, may spawn one effect and writes
/// `+0x360`.
///
/// # Safety
/// `this` must be a live actor record whose `+0x60` vtable has valid `+0x98`
/// and `+0x2B0` slots.
///
/// # Confidence
/// high - the two `bcctr` sites, the `extsb` on the type byte, the unsigned
/// `cmpli ... ,3`, the `cmpi ... ,50` and the final `li r0,1`/`stw r0,0x360`
/// are literal; the SDA2 floats are `0.0`/`24.0` in the image.
///
/// Ghidra: 80030440 80030440_FUN_80030440.c
pub unsafe fn da_en_jimen_pakkun_base_initialize_state_die_other(this: usize) {
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(read_f32(F32_SDA2_7C18_F) as f64, this, S_DEAD_A as u32, 1));

    let slot_98 = vtable_method(this, 0x60, 0x98);
    platform::call1(slot_98, p32(this));
    let slot_2b0 = vtable_method(this, 0x60, 0x2B0);
    platform::call1(slot_2b0, p32(this));

    let kind = crate::game::layouts::DEn::at(this as usize).death_unk_428() as i32;
    // observed: `lbz` + `extsb`, so the byte is sign-extended before the
    // (unsigned) three-way bound and the signed equality test.
    let controller = crate::game::layouts::DEn::at(this as usize).death_killer_slot() as i8 as i32;
    if kind >= 0 {
        if (controller as u32) <= 3 {
            w205f_call_f64x2_u32x4(
                FN_800E20A0_F,
                read_f32(F32_SDA2_63F8_F) as f64,
                read_f32(F32_SDA2_63F4_F) as f64,
                platform::read_u32(G_SDA_A9D0_A),
                this as u32,
                kind as u32,
                controller as u32,
            );
        } else if controller == 0x32 {
            // observed: r5 (kind) and r6 (controller) are still set here.
            w205f_call_f64x2_u32x4(
                FN_800E23C0_A,
                read_f32(F32_SDA2_7C14_F) as f64,
                read_f32(F32_SDA2_7BC8_A) as f64,
                platform::read_u32(G_SDA_A9D0_A),
                this as u32,
                kind as u32,
                controller as u32,
            );
        }
    }

    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Posts sound `0x1A8` at the actor position.
///
/// Sequence (observed): `0x8006A4B0(&record, this + 0xAC)` projects the
/// position, then `0x80197F00(*(r13 - 0x5924), 0x1A8, &record, 0)` posts it.
///
/// # Original
/// - Ghidra: `FUN_80030540` at `0x80030540` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030540_FUN_80030540.c`
/// - observed: the only `blr` is at `0x80030588`, so the real extent is `0x4C`
///   (76 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0xAC..+0xB4` is the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sound event at the actor position.
///
/// # Safety
/// The sound manager behind `r13 - 0x5924` must be initialised and `this + 0xAC`
/// must be a readable three-float vector.
///
/// # Confidence
/// high - the two calls, the `0x1A8` identifier and the zeroed fourth argument
/// are literal; the frame reserves the same 20-byte record the export prints.
///
/// Ghidra: 80030540 80030540_FUN_80030540.c
pub unsafe fn da_en_jimen_pakkun_base_down_se(this: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
    platform::call2(FN_8006A4B0_F, p32(record.as_mut_ptr() as usize), (this + 0xAC) as u32);
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x1A8,
        p32(record.as_mut_ptr() as usize),
        0,
    );
}

/// Ice-death reply: binds the `"dead_ice"` clip, runs virtual slot `+0x98`,
/// rebuilds the stamped motion fields from `+0x414..+0x420`, re-latches the
/// `+0x102` angle limit, spawns the contact effect and sets the `+0xB4` height.
///
/// Sequence (observed):
/// 1. `0x80030140(0.0f (as `f64`), this, "dead_ice", 0)`;
/// 2. slot `+0x98` of `*(this + 0x60)` with `this` in `r3`;
/// 3. `+0x274 = word(+0x41C)` (`0xC0800000`), `+0xE8 = +0x414`,
///    `+0xEC = +0x418`, `+0xF0 = +0xF4 = 0.0f`, `+0xF8 = +0x41C`,
///    `+0xFC = 0.0f`, `+0x459 = (u8)+0x430`;
/// 4. `+0x348 = (i16)(+0x102) < 0 ? 1 : 0`, `+0x102 = 0x8042C1A4[+0x348]`;
/// 5. `+0x11C = 0.0f`, `+0x114 = +0x420`;
/// 6. when `+0x428 >= 0` and `(u32)(i8)+0x431 <= 3`:
///    `0x800E20A0(0.0, 24.0, manager, this, +0x428, type)`;
/// 7. `+0xB4 = (+0x391 == 1) ? -384.0f : 4500.0f`.
///
/// # Original
/// - Ghidra: `FUN_80030680` at `0x80030680` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030680_FUN_80030680.c`
/// - observed: the only `blr` is at `0x80030798`, so the real extent is `0x11C`
///   (284 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x102` the signed angle halfword, `+0x348` the
///   owner byte, `+0x391` the height selector, `+0x414..+0x432` the stamped
///   block and `+0x459` its copy of the owner byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the clip, calls one virtual slot, rewrites `+0xE8..+0xFC`,
/// `+0x114..+0x11C`, `+0x274`, `+0x348`, `+0x102`, `+0x459` and `+0xB4`, and may
/// spawn one effect.
///
/// # Safety
/// `this` must be a live actor record whose `+0x60` vtable has a valid `+0x98`
/// slot.
///
/// # Confidence
/// high - the `lfs` sources (`+0x414`, `+0x418`, `+0x41C`, `+0x420`, `0.0f`),
/// the three `stfs` groups, the `lha`/`sth` angle pair and the two height
/// constants are literal. Ghidra prints `+0x274 = 0`; the disassembly shows
/// `lfs f3,0x41C(r31)` followed by `stw r3,0x274(r31)`, i.e. the word form of
/// `+0x41C`, which is what is reconstructed.
///
/// Ghidra: 80030680 80030680_FUN_80030680.c
pub unsafe fn da_en_jimen_pakkun_base_initialize_state_die_ice_break(this: usize) {
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(
        read_f32(F32_SDA2_7C14_F) as f64,
        this,
        S_DEAD_ICE_A as u32,
        0,
    ));

    let slot_98 = vtable_method(this, 0x60, 0x98);
    platform::call1(slot_98, p32(this));

    // observed: the four loads below all read the stamped block, then f0 is
    // reused for the two `0.0f` stores.
    let f414 = crate::game::layouts::DEn::at(this as usize).death_speed_x();
    let f418 = crate::game::layouts::DEn::at(this as usize).death_speed_y();
    let f41c = crate::game::layouts::DEn::at(this as usize).death_fall_limit();
    let zero = read_f32(F32_SDA2_7C14_F);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0); // `li r3,0` at 0x800306C0
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f414);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f418);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f41c);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
    crate::game::layouts::DEn::at(this as usize).set_unk_459(crate::game::layouts::DEn::at(this as usize).death_variant());

    let limit = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0;
    crate::game::layouts::DActor::at(this as usize).set_facing(limit as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_ANGLE_LIMITS + (limit as usize) * 2)) as i16);

    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(crate::game::layouts::DEn::at(this as usize).death_accel());

    let kind = crate::game::layouts::DEn::at(this as usize).death_unk_428() as i32;
    let controller = crate::game::layouts::DEn::at(this as usize).death_killer_slot() as i8 as i32;
    if kind >= 0 && (controller as u32) <= 3 {
        w205f_call_f64x2_u32x4(
            FN_800E20A0_F,
            read_f32(F32_SDA2_63F8_F) as f64,
            read_f32(F32_SDA2_63F4_F) as f64,
            platform::read_u32(G_SDA_A9D0_A),
            this as u32,
            kind as u32,
            controller as u32,
        );
    }

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(if platform::read_u8(this + 0x391) == 1 {
            read_f32(F32_SDA2_7BC4_A)
        } else {
            read_f32(F32_SDA2_7BC0_A)
        });
}

/// Runs the two per-frame helpers: the matrix/angle rebuild
/// [`da_en_jimen_pakkun_base_calc_mdl`] and the hit-box window [`da_en_jimen_pakkun_base_calc_cc_info`].
///
/// # Original
/// - Ghidra: `FUN_80030910` at `0x80030910` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030910_FUN_80030910.c`
/// - observed: the only `blr` is at `0x80030940`, so the real extent is `0x34`
///   (52 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; forwarded to both helpers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Exactly the side effects of [`da_en_jimen_pakkun_base_calc_mdl`] and [`da_en_jimen_pakkun_base_calc_cc_info`].
///
/// # Safety
/// `this` must be a live actor record of the family those two helpers expect.
///
/// # Confidence
/// high - `mr r31,r3` / `bl 0x8002f3f0` / `mr r3,r31` / `bl 0x8002f540` is the
/// whole body, and both callees are already translated in this file.
///
/// Ghidra: 80030910 80030910_FUN_80030910.c
pub unsafe fn da_en_jimen_pakkun_base_final_update(this: usize) {
    platform::in_frame(0x8002_F3F0u32, || da_en_jimen_pakkun_base_calc_mdl(this));
    da_en_jimen_pakkun_base_calc_cc_info(this);
}

/// Releases a record: the embedded destructor `0x8015F800(this, 0)` runs for a
/// non-null pointer, and the storage is freed through `0x802B9280` only when
/// the caller's flag is strictly positive.
///
/// # Original
/// - Ghidra: `FUN_80030e90` at `0x80030E90` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030e90_FUN_80030e90.c`
/// - observed: the only `blr` is at `0x80030EE8`, so the real extent is `0x5C`
///   (92 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: record to release; `0` is accepted and skipped.
/// - `free`: when greater than zero the storage is deallocated.
///
/// # Returns
/// `this`, so the caller can keep using the pointer value.
///
/// # Side effects
/// One `0x8015F800` destruction for a non-null record and at most one
/// `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body, and the same shape is already documented for [`s_f_state_fct_dt_80015e80`].
///
/// Ghidra: 80030e90 80030e90_FUN_80030e90.c
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_base_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if free > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Walks up to five levels of the `+0x30` child chain through virtual slot
/// `+0x0C`, then recurses on the next child.
///
/// The tested object at each level is `*(node + 0x30)`, and slot `+0x0C` of its
/// own vtable (pointer at `+0x00`) is called with the object in `r3`. The first
/// call whose result is non-zero ends the walk and the *parent* node is
/// returned. When all five calls return `0`, the body tail-calls itself on the
/// fifth tested child's own `+0x30` child and returns that result, which is how
/// the chain is walked to its end without a loop counter.
///
/// # Original
/// - Ghidra: `FUN_80030fe0` at `0x80030FE0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030fe0_FUN_80030fe0.c`
/// - observed: the only `blr` is at `0x800310BC`, so the real extent is `0xE0`
///   (224 bytes) and matches `functions.tsv`. The recursive call is the
///   `bl 0x80030fe0` at `0x80031098`; both `return` paths (`0x800310A0` and
///   `0x800310A8`) load `r31`.
///
/// # Arguments
/// - `this`: the node whose children are tested.
///
/// # Returns
/// The deepest node whose child test reported non-zero, or the result of the
/// recursive call.
///
/// # Side effects
/// Up to five virtual calls through slot `+0x0C`.
///
/// # Safety
/// Every `+0x30` link must point to a readable object with a readable vtable and
/// a valid `+0x0C` slot.
///
/// # Confidence
/// high - the five `lwz r3,0x30(...)` / `lwz r12,0x0(r3)` / `lwz r12,0xc(r12)` /
/// `bcctr` groups, the four `lwz r31,0x30(r31)` advances and the `bl` at
/// `0x80031098` map one-to-one onto the loop below, which keeps `node` at the
/// parent of the child being tested so the failure return is exact.
///
/// Ghidra: 80030fe0 80030fe0_FUN_80030fe0.c
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_base_super_id(this: usize) -> usize {
    let mut node = this;
    let mut level = 0u32;
    loop {
        let child = platform::read_u32(node + 0x30) as usize;
        let matched = platform::call1(vtable_method(child, 0x00, 0x0C), p32(child));
        if matched != 0 {
            return node;
        }
        if level == 4 {
            // observed: the fifth successful test recurses on the child it
            // just accepted rather than advancing the parent again.
            return platform::in_frame(0x8003_0FE0u32, || s_f_state_virtual_id_da_en_jimen_pakkun_base_super_id(child));
        }
        node = child;
        level += 1;
    }
}

/// Compares the tail of `this`'s name after the first `:` with the tail of
/// `key` after its first `:`.
///
/// The name comes from virtual slot `+0x20` of `this`'s own vtable. Both tails
/// are located with `0x802E1C40` (search for `':'`), advanced by one and then
/// compared with the string comparison `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_800310c0` at `0x800310C0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800310c0_FUN_800310c0.c`
/// - observed: the only `blr` is at `0x80031144`, so the real extent is `0x88`
///   (136 bytes) and matches `functions.tsv`. The body is a byte-for-byte
///   duplicate of [`s_f_state_id_da_en_dpakkun_base_is_same_name`] at `0x8002EE30`.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key` must
/// be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `cmpi` / `li r3,1` / `li r3,0` map one-to-one.
///
/// # Note
/// When the first search finds no separator the key pointer stays at `key`
/// (`addi r31,r3,1` is skipped by the `beq`), while the name tail is advanced
/// unconditionally (`addi r3,r3,1` is not guarded); the reconstruction keeps
/// both behaviours rather than guarding them.
///
/// Ghidra: 800310c0 800310c0_FUN_800310c0.c
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(FN_802E1C40, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, name, 0x3A);

    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key_tail) == 0
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Forwards two operands to the unresolved dispatch stub `0x802DCBFC` with the
/// interface descriptor at `a + 0x18`.
///
/// The body is the same five-instruction forwarder as
/// [`s_f_state_id_da_en_door_execute_state`]/[`s_f_state_id_execute_state_800182d0`]: `r5` receives `a`, `r3` and `r4` both
/// receive `b`, and `r12` - the register `0x802DCBFC` dereferences for its
/// `{offset, index, slot}` triple - receives `a + 0x18`. The stub then adds the
/// offset to `r3`, resolves the slot through `r4`'s side of the dispatch and
/// tail-calls the result, which still sees `r5 = a`.
///
/// # Original
/// - Ghidra: `FUN_80031180` at `0x8003_1180` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031180_FUN_80031180.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802dcbfc`;
///   the export prints `FUN_802dcbfc(b, b, a)` because it drops `r12`.
///
/// # Arguments
/// - `a`: object whose interface descriptor lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches to; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word descriptor and the resolved
/// method must accept `r3 = r4 = b`, `r5 = a`.
///
/// # Confidence
/// high - five literal instructions; the `r12` selector is the one documented
/// at `0x802DCBFC` (`lwz r0,0(r12)` / `lwz r11,4(r12)` / `lwz r12,8(r12)`).
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Twin of [`s_f_state_id_da_en_jimen_pakkun_base_execute_state`] with the interface descriptor at `a + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_800311b0` at `0x8003_11B0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800311b0_FUN_800311b0.c`
/// - observed: byte-identical apart from `addi r12,r5,0x24`.
///
/// # Arguments
/// - `a`: object whose interface descriptor lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches to.
///
/// # Safety
/// `a + 0x24` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_jimen_pakkun_base_execute_state`] modulo the `r12` immediate.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
