//! `daEnTogezoBase_c`: 21 functions.
//!
//! Moved from `src/game/player.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x800408F0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder: calls `0x802DCBFC` with `second` duplicated.
///
/// # Original
/// - Ghidra: `FUN_800408F0` at `0x800408F0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800408f0_FUN_800408f0.c`
///
/// # Arguments
/// - `first`: word handed to the callee third (`r5`), the value the member
///   function receives after the `r12` adjustment.
/// - `second`: object word, handed to the callee first and second (`r3`, `r4`).
///
/// # Returns
/// Nothing; the export declares the callee `void`.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`, which tail-calls the member
/// function resolved through the `r12` descriptor.
///
/// # Safety
/// `second` must be a live object and the caller's `r12` a valid 12-byte
/// member-pointer descriptor. That descriptor is not modelled here.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn s_f_state_id_da_en_togezo_base_finalize_state(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;


// ---------------------------------------------------------------------------
// Scene build
// ---------------------------------------------------------------------------

/// Builds the `togezo` scene after construction.
///
/// Sequence, in original order:
/// 1. [`da_en_togezo_base_create_model`] (archive/model setup);
/// 2. [`da_en_shell_create_shell`] with the literal operands `"togezo"`, `"g3d/togezo.brres"`
///    (`0x80306388`), `"togezo_shell"` (`0x8030639C`), `0` and the `0.0f` at
///    `r2 - 0x79C0`;
/// 3. the `u16` at `+0x102` receives `TABLE_SDA2_79C4[+0x348]` (`lhax`);
/// 4. the field block `+0x318..+0x324`, `+0xD0..+0xFC`, `+0x120`, `+0x518`
///    (`8`) and `+0x894` (`2`) is written;
/// 5. virtual slot `+0x300` of `+0x60` runs with `this` in `r3`.
///
/// # Original
/// - Ghidra: `FUN_8003dbd0` at `0x8003DBD0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003dbd0_FUN_8003dbd0.c`
/// - observed: the terminal `bclr` is at `0x8003DCB0` and ends at
///   `0x8003DCB4`, so the extent is `0xE4` (228 bytes) and matches
///   `functions.tsv` exactly. The `main-gb` decompile loses `r2`/`r13` and
///   prints them as `unaff_r2`/`unaff_r13`; every offset below was re-read from
///   the raw stream.
///
/// # Arguments
/// - `this`: the scene; kind byte `+0x348`, field block starting at `+0xD0`,
///   vtable `+0x60`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Loads a BRRES archive, fills the model records, writes sixteen fields, sets
/// bit `0x200` of `+0x120` and runs the `+0x300` virtual.
///
/// # Safety
/// `+0x60` must hold a live vtable with slot `+0x300`, `+0x348` must index the
/// four-entry halfword table, and the archive root must be loaded.
///
/// # Confidence
/// high - the `bl 0x8003DCD0`, the five literal operands of `0x800381B0`
/// (`r4 = r13-0x7DB0`, `r5 = 0x80306388`, `r6 = 0x8030639C`, `r7 = 0`, `f1` =
/// `0.0f`), the `lhax` from `r2-0x79C4 + idx*2`, all eighteen stores and the
/// `bcctr` through `+0x300` are explicit.
pub unsafe fn da_en_togezo_base_create(this: usize) -> u32 {
    platform::in_frame(0x8003_DCD0u32, || da_en_togezo_base_create_model(this));

    platform::in_frame(0x8003_81B0u32, || da_en_shell_create_shell(
        this,
        p32(S_TOGEZO_ARCHIVE_C),
        p32(S_G3D_TOGEZO_BRRES_C),
        p32(S_TOGEZO_SHELL_C),
        0,
        read_f32(F32_SDA2_79C0_C),
    ));

    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(F32_SDA2_79C0_C));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(F32_SDA2_79BC_C));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(F32_SDA2_79B8_C));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(F32_SDA2_79B8_C));

    let flags = crate::game::layouts::DBaseActor::at(this as usize).flags_120() | 0x200;
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(flags);

    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(read_f32(F32_SDA2_79C0_C));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(F32_SDA2_79B4_C));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(read_f32(F32_SDA2_79C0_C));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(F32_SDA2_79C0_C));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(F32_SDA2_79B0_C));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(F32_SDA2_79C0_C));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(read_f32(F32_SDA2_79AC_C));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(read_f32(F32_SDA2_79AC_C));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(read_f32(F32_SDA2_79AC_C));

    // observed: `lhax` - the halfword is sign-extended into r5, but only its
    // low 16 bits are stored, so the `u16` read is bit-identical.
    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_SDA2_79C4_C + index * 2)) as i16);

    platform::write_u32(this + 0x518, 8);
    platform::write_u16(this + 0x894, 2);

    platform::call1(vtable_method(this, 0x60, 0x300), p32(this));
    1
}

/// Loads the two `togezo` BRRES archives and binds four model/animation
/// records.
///
/// Sequence, in original order:
/// 1. `0x800690C0(+0x7DC, -1, *(0x80377C48), 0, 0x20)` clears the name buffer;
/// 2. `0x800DF180(*(r13 - 0x5648) + 4, "togezo", "g3d/togezo.brres")` stores the
///    archive handle at `+0x7F8`;
/// 3. `0x80239E30(+0x7F8, "walk")` resolves the model,
///    `0x80169D90(+0x7FC, &model, +0x7DC, 0x20, 1, 0)` binds it and
///    `0x80064BD0(+0x7FC)` applies it;
/// 4. `0x8023A0B0(+0x7F8, "paipo")` resolves the clip and
///    `0x801650D0(+0x83C, &model, &clip, +0x7DC, 0)` binds it;
/// 5. `0x800DF180(*(r13 - 0x5648) + 4, "paipo", "g3d/paipo.brres")` stores the
///    second archive handle at `+0x874`;
/// 6. `0x80239E30(+0x874, "paipo")`, `0x8016A3A0(+0x878, &model, +0x7DC,
///    0x20, 1, 0)` and `0x80064BD0(+0x878)`;
/// 7. `0x800690E0(+0x7DC)` detaches the buffer.
///
/// # Original
/// - Ghidra: `FUN_8003dcd0` at `0x8003DCD0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003dcd0_FUN_8003dcd0.c`
/// - observed: the terminal `bclr` is at `0x8003DDF0` and ends at
///   `0x8003DDF4`, so the extent is `0x124` (292 bytes) and matches
///   `functions.tsv` exactly. Ghidra prints the final `bl 0x800690E0` as
///   `thunk_FUN_8016a8e0`; `0x800690E0` is the thunk that reaches
///   `0x8016A8E0`, and the raw stream carries the `0x800690E0` displacement.
///
/// # Arguments
/// - `this`: the scene; name buffer `+0x7DC`, first archive `+0x7F8`, model
///   record `+0x7FC`, clip record `+0x83C`, second archive `+0x874`, second
///   model record `+0x878`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two archive loads, four record bindings, two `0x80064BD0` applies and one
/// buffer detach.
///
/// # Safety
/// The archive root `*(SDA_BASE - 0x5648)` must be loaded, `+0x7DC` must be a
/// writable `0x20`-byte buffer and the records must accept the given shapes.
///
/// # Confidence
/// high - all six calls and their operands (`addi r3,r30,2012` = `+0x7DC`,
/// `+2040` = `+0x7F8`, `+2044` = `+0x7FC`, `+2108` = `+0x83C`, `+2164` =
/// `+0x874`, `+2168` = `+0x878`, the `0x20`/`1`/`0` immediates and the three
/// string addresses) are literal; the record roles are `// inferred:` from the
/// `0x80037D20..0x800381B0` band in wave 207.
pub unsafe fn da_en_togezo_base_create_model(this: usize) {
    platform::call5(
        FN_800690C0,
        p32(this + 0x7DC),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );

    let first_archive = platform::call3(
        FN_800DF180,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_TOGEZO_ARCHIVE_C),
        p32(S_G3D_TOGEZO_BRRES_C),
    );
    platform::write_u32(this + 0x7F8, first_archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(FN_80239E30, p32(this + 0x7F8), p32(S_TOGEZO_MODEL_WALK_C)));
    platform::call6(
        FN_80169D90,
        p32(this + 0x7FC),
        p32(model.as_mut_ptr() as usize),
        p32(this + 0x7DC),
        0x20,
        1,
        0,
    );
    platform::call1(FN_80064BD0, p32(this + 0x7FC));

    let mut clip = crate::platform::GuestLocal::new(platform::call2(
        FN_8023A0B0,
        p32(this + 0x7F8),
        p32(S_TOGEZO_ARCHIVE_PAIPO_C),
    ));
    platform::call5(
        FN_801650D0,
        p32(this + 0x83C),
        p32(model.as_mut_ptr() as usize),
        p32(clip.as_mut_ptr() as usize),
        p32(this + 0x7DC),
        0,
    );

    let second_archive = platform::call3(
        FN_800DF180,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_TOGEZO_ARCHIVE_PAIPO_C),
        p32(S_G3D_PAIPO_BRRES_C),
    );
    platform::write_u32(this + 0x874, second_archive);

    let mut second_model = crate::platform::GuestLocal::new(platform::call2(
        FN_80239E30,
        p32(this + 0x874),
        p32(S_TOGEZO_ARCHIVE_PAIPO_C),
    ));
    platform::call6(
        FN_8016A3A0_C,
        p32(this + 0x878),
        p32(second_model.as_mut_ptr() as usize),
        p32(this + 0x7DC),
        0x20,
        1,
        0,
    );
    platform::call1(FN_80064BD0, p32(this + 0x878));

    platform::call1(FN_800690E0, p32(this + 0x7DC));
}

// ===========================================================================
// Pose builders
// ===========================================================================

/// Copies the scene position and angle triple into the `+0x878` sprite pose.
///
/// Sequence (observed):
/// 1. read `position = (+0xAC, +0xB0, +0xB4)` and `angles = (+0x100, +0x102,
///    +0x104)`;
/// 2. `0x80064AF0(position, angles, 1)` normalises the angle triple in place;
/// 3. `0x801C0BD0(x, y, z, this + 0x7C)` writes the base matrix;
/// 4. the normalised angles are written back through the three single-angle
///    helpers, in the order `+0x102` (Y), `+0x100` (Z), `+0x104` (X);
/// 5. the pose is bound to the `+0x878` node together with the
///    `+0x464..+0x46C` source vector, and `0x8016A1A0(node, 0)` closes it.
///
/// # Original
/// - Ghidra: `FUN_8003dfd0` at `0x8003DFD0` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003dfd0_FUN_8003dfd0.c`
///
/// # Arguments
/// - `this`: scene with the position, angles and `+0x878` node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x7C` pose matrix and rebinds the `+0x878` node.
///
/// # Safety
/// `this` must be a live scene; `+0x878` must be an initialised sprite node.
///
/// # Confidence
/// high - every load, store, call and ordering is literal. The only inferred
/// part is the role of the three single-angle helpers, taken from their own
/// exports (`0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0` each multiply a rotation
/// matrix from one angle).
pub unsafe fn da_en_togezo_base_calc_paipo_mdl(this: usize) {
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
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    platform::call3(FN_80064AF0, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        FN_801C0BD0,
        position[0],
        position[1],
        position[2],
        p32(this + 0x7C),
    );

    // observed: `+0x102` first, then `+0x100`, then `+0x104`.
    let mut second = crate::platform::GuestLocal::new( [angles[1]]);
    platform::call2(
        FN_8016EDD0,
        p32(this + 0x7C),
        p32(second.as_mut_ptr() as usize),
    );
    let mut first = crate::platform::GuestLocal::new( [angles[0]]);
    platform::call2(
        FN_8016ECB0,
        p32(this + 0x7C),
        p32(first.as_mut_ptr() as usize),
    );
    let mut third = crate::platform::GuestLocal::new( [angles[2]]);
    platform::call2(
        FN_8016EEF0,
        p32(this + 0x7C),
        p32(third.as_mut_ptr() as usize),
    );

    platform::call2(FN_8016A170, p32(this + 0x878), p32(this + 0x7C));
    let source = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z(),
    ]);
    platform::call2(
        FN_8016A150,
        p32(this + 0x878),
        p32(source.as_ptr() as usize),
    );
    platform::call2(FN_8016A1A0, p32(this + 0x878), 0);
}

/// Builds the `+0x7FC` sprite pose and post-multiplies two `+/-6` translations.
///
/// This is the larger sibling of [`da_en_togezo_base_calc_paipo_mdl`]; on top of the base matrix
/// and the angle writes it emits two translation matrices with
/// `0x801C0BD0` and concatenates each into the pose with
/// `0x801C0540(pose, scratch, pose)`:
///
/// - `(0.0, 6.0, 0.0)` between the Y and Z angle writes,
/// - `(0.0, -6.0, 0.0)` after the Z angle write.
///
/// The angle order here is `+0x102`, `+0x104`, then `+0x100`, and the pose is
/// bound to `+0x7FC` instead of `+0x878`.
///
/// # Original
/// - Ghidra: `FUN_8003e0d0` at `0x8003E0D0` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e0d0_FUN_8003e0d0.c`
///
/// # Arguments
/// - `this`: scene with the position, angles and `+0x7FC` node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes and twice concatenates the `+0x7C` pose matrix, then rebinds the
/// `+0x7FC` node.
///
/// # Safety
/// `this` must be a live scene; `+0x7FC` must be an initialised sprite node
/// and the stack matrices must be large enough for the 12-word writer
/// `0x801C0BD0`.
///
/// # Confidence
/// high - the two constants, the two concatenations and the angle order are
/// literal; `0x801C0BD0` is documented by its own export as a 12-word matrix
/// writer.
pub unsafe fn da_en_togezo_base_calc_togezo_mdl(this: usize) {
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
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    platform::call3(FN_80064AF0, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        FN_801C0BD0,
        position[0],
        position[1],
        position[2],
        p32(this + 0x7C),
    );

    let mut second = crate::platform::GuestLocal::new( [angles[1]]);
    platform::call2(
        FN_8016EDD0,
        p32(this + 0x7C),
        p32(second.as_mut_ptr() as usize),
    );
    let mut third = crate::platform::GuestLocal::new( [angles[2]]);
    platform::call2(
        FN_8016EEF0,
        p32(this + 0x7C),
        p32(third.as_mut_ptr() as usize),
    );

    let mut lift = crate::platform::GuestLocal::new( [0.0f32; 12]);
    call_3f_1u(
        FN_801C0BD0,
        read_f32(F32_SDA2_79C0_D),
        read_f32(F32_SDA2_79B4_D),
        read_f32(F32_SDA2_79C0_D),
        p32(lift.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540,
        p32(this + 0x7C),
        p32(lift.as_ptr() as usize),
        p32(this + 0x7C),
    );

    let mut first = crate::platform::GuestLocal::new( [angles[0]]);
    platform::call2(
        FN_8016ECB0,
        p32(this + 0x7C),
        p32(first.as_mut_ptr() as usize),
    );

    let mut sink = crate::platform::GuestLocal::new( [0.0f32; 12]);
    call_3f_1u(
        FN_801C0BD0,
        read_f32(F32_SDA2_79C0_D),
        read_f32(F32_SDA2_79A8_D),
        read_f32(F32_SDA2_79C0_D),
        p32(sink.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540,
        p32(this + 0x7C),
        p32(sink.as_ptr() as usize),
        p32(this + 0x7C),
    );

    platform::call2(FN_8016A170, p32(this + 0x7FC), p32(this + 0x7C));
    let source = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z(),
    ]);
    platform::call2(
        FN_8016A150,
        p32(this + 0x7FC),
        p32(source.as_ptr() as usize),
    );
    platform::call2(FN_8016A1A0, p32(this + 0x7FC), 0);
}

// ===========================================================================
// Tail forwards
// ===========================================================================

/// Tail-forwards `this + 0x7FC` to virtual slot `+0x14`.
///
/// The original is four instructions: `lwzu r12,0x7FC(r3)` (which also updates
/// `r3` to `this + 0x7FC`), `lwz r12,0x14(r12)`, `mtspr ctr,r12`,
/// `bcctr`. It therefore *returns* whatever the slot returns; the export types
/// it `void` only because Ghidra treats the indirect jump as a call.
///
/// # Original
/// - Ghidra: `FUN_8003e210` at `0x8003E210` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e210_FUN_8003e210.c`
///
/// # Arguments
/// - `this`: object owning the `+0x7FC` node.
///
/// # Returns
/// The `u32` left in `r3` by slot `+0x14` of the node.
///
/// # Side effects
/// Those of the forwarded slot.
///
/// # Safety
/// `this + 0x7FC` must hold a readable vtable whose `+0x14` entry is a
/// function taking the node pointer.
///
/// # Confidence
/// medium - the four instructions and the receiver update are literal, and the
/// `u32` return is required by the `bcctr`; the meaning of slot `+0x14` and the
/// choice to keep the forwarded result are inferred.
pub unsafe fn da_en_togezo_base_draw_togezo(this: usize) -> u32 {
    let node = this + 0x7FC;
    let method = vtable_method(node, 0, 0x14);
    platform::call1(method, p32(node))
}

/// Tail-forwards `this + 0x878` to virtual slot `+0x14`; the twin of
/// [`da_en_togezo_base_draw_togezo`] for the other sprite node.
///
/// # Original
/// - Ghidra: `FUN_8003e220` at `0x8003E220` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e220_FUN_8003e220.c`
///
/// # Arguments
/// - `this`: object owning the `+0x878` node.
///
/// # Returns
/// The `u32` left in `r3` by slot `+0x14` of the node.
///
/// # Side effects
/// Those of the forwarded slot.
///
/// # Safety
/// `this + 0x878` must hold a readable vtable whose `+0x14` entry is a
/// function taking the node pointer.
///
/// # Confidence
/// medium - byte-for-byte the same shape as [`da_en_togezo_base_draw_togezo`] with the other
/// offset; the same slot-role and tail-return inference applies.
pub unsafe fn da_en_togezo_base_draw_paipo(this: usize) -> u32 {
    let node = this + 0x878;
    let method = vtable_method(node, 0, 0x14);
    platform::call1(method, p32(node))
}

// ===========================================================================
// Terrain probes and effect spawns
// ===========================================================================

/// Reports whether the terrain under the actor is sinking sand.
///
/// `0x80070CB0(+0x1EC)` first gates the probe: while the collision/terrain
/// record reports none of mask `0x1FE000`, the answer is `0`. Otherwise the
/// body resolves the offset position with `0x8006CED0` and performs the same
/// two cell lookups as the quicksand body at `0x800275F0`:
/// `0x80070BA0(x, y, +0x38F)` and `0x80070BF0(x, y, +0x38F)`. The answer is
/// `1` only when the first word has bit 15 set **and** bits 16..23 of the
/// second word are `3`.
///
/// # Original
/// - Ghidra: `FUN_8003e350` at `0x8003E350` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e350_FUN_8003e350.c`
///
/// # Arguments
/// - `this`: scene with the terrain record at `+0x1EC`, the offset triple at
///   `+0xD0` and the selector byte at `+0x38F`.
///
/// # Returns
/// `1` on a sinking-sand cell, otherwise `0`.
///
/// # Side effects
/// Three reads plus the two lookup calls; no writes.
///
/// # Safety
/// `this + 0x1EC` must be a live terrain record and both lookup tables must be
/// initialised.
///
/// # Confidence
/// high - the gate, the two lookups and both bit tests are literal; the
/// "sinking sand" wording comes from the caller's effect names, not from this
/// body.
pub unsafe fn da_en_togezo_base_check_ryusa(this: usize) -> bool {
    if platform::call1(FN_80070CB0_D, p32(this + 0x1EC)) == 0 {
        return false;
    }

    let mut probe = crate::platform::GuestLocal::new( [0.0f32; 2]);
    platform::call2(
        FN_8006CED0,
        p32(probe.as_mut_ptr() as usize),
        p32(this),
    );
    let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let flag_word = call_2f_1u(FN_80070BA0, probe[0], probe[1], selector);
    let cell_word = call_2f_1u(FN_80070BF0, probe[0], probe[1], selector);

    (flag_word & 0x8000) != 0 && ((cell_word >> 16) & 0xFF) == 3
}

/// Spawns the `"Wm_en_quicksand"` effect at the offset position.
///
/// `0x8006CED0(+0xD0..+0xD8 offset, this)` produces the `(x, y)` pair, the
/// third component is the `SDA2 - 0x79A4` (`5500.0f`) plane, and the resulting
/// vector is offered to virtual slot `+0xA0` of the `+0x89C` dispatcher as
/// `(dispatcher, "Wm_en_quicksand", 0, vector, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_8003e3e0` at `0x8003E3E0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e3e0_FUN_8003e3e0.c`
///
/// # Arguments
/// - `this`: scene with the offset triple at `+0xD0..+0xD8` and the
///   dispatcher at `+0x89C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0xA0` dispatch; the effect itself is created by the callee.
///
/// # Safety
/// `+0x89C` must be a live object whose vtable `+0xA0` entry accepts the six
/// operands, and the offset triple must be readable.
///
/// # Confidence
/// medium - the name pointer, the three coordinates and all six operands are
/// literal; `// inferred:` the dispatch role is taken from the string and from
/// the identical `0x8016C890` spawns in this band, and the meaning of the
/// three zero operands is unknown.
pub unsafe fn da_en_togezo_base_ryusa_effect(this: usize) {
    // observed: 0x8006CED0 stores three floats (`stfs 0x8/0x4/0x0`), so the slot is
    // 12 bytes.
    let mut offset = crate::platform::GuestLocal::new( [0.0f32; 3]);
    platform::call2(
        FN_8006CED0,
        p32(offset.as_mut_ptr() as usize),
        p32(this),
    );
    let point = crate::platform::GuestLocal::new( [offset[0], offset[1], read_f32(F32_SDA2_79A4_D)]);

    let object = this + 0x89C;
    let method = vtable_method(object, 0, 0xA0);
    platform::call6(
        method,
        p32(object),
        p32(S_WM_EN_QUICKSAND_D),
        0,
        p32(point.as_ptr() as usize),
        0,
        0,
    );
}

/// Lazily fills the three `12`-byte spawn records and emits one of them.
///
/// Initialisation (once, behind the `r13 - 0x5A10` byte):
/// `0x80353ED8[0x00..0x14] = 1.15f` (six words, records 0 and 1) and
/// `0x80353ED8[0x18..0x20] = 1.0f` (record 2).
///
/// Per call, with `i = +0x77C`:
/// - `record[0] = 0.0f`;
/// - `record[1..3] = (+0xAC, +0xB0 - 0x802EE834[i], +0xB4)`;
/// - `record[4..6] = 0x80353ED8[i]` (three floats);
/// - `record[7..14] = 0.0f`.
///
/// `0x800B8700(+0x484, record, 1)` consumes the 60-byte record, its answer is
/// returned, and `0x802DCA98(record, 0x80024C20, 0x3C, 1)` then runs the
/// element destructor once over it.
///
/// # Original
/// - Ghidra: `FUN_8003e6e0` at `0x8003E6E0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e6e0_FUN_8003e6e0.c`
///
/// # Arguments
/// - `this`: scene with the index at `+0x77C` and the emitter at `+0x484`.
///
/// # Returns
/// The `u32` result of `0x800B8700`.
///
/// # Side effects
/// Writes the BSS record table on the first call, then the stack record, one
/// emitter call and one destructor call.
///
/// # Safety
/// `+0x484` must be a live emitter, `+0x77C` must index the three stored
/// records, and the nine stored floats must have been initialised.
///
/// # Confidence
/// high - the lazy guard, the nine store values, the index scaling, all fifteen
/// record words and both calls are literal. `0x80024C20` is the same
/// "destroy if count > 0" element callback already translated as
/// [`d_ice_info_destruct`].
pub unsafe fn da_en_togezo_base_create_ice_actor(this: usize) -> u32 {
    if platform::read_u8(G_SDA_5A10_D) == 0 {
        let outer = read_f32(F32_SDA2_79A0_D);
        let inner = read_f32(F32_SDA2_79AC_D);
        for i in 0..6 {
            write_f32(DAT_80353ED8_D + i * 4, outer);
        }
        for i in 0..3 {
            write_f32(DAT_80353ED8_D + 0x18 + i * 4, inner);
        }
        platform::write_u8(G_SDA_5A10_D, 1);
    }

    let index = platform::read_u32(this + 0x77C) as usize;
    let stored = DAT_80353ED8_D + index * 12;

    let mut record = crate::platform::GuestLocal::new( [0.0f32; 15]);
    record[0] = 0.0;
    record[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    record[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(DAT_802EE834_D + index * 4);
    record[3] = crate::game::layouts::DBaseActor::at(this as usize).pos().z();
    record[4] = read_f32(stored);
    record[5] = read_f32(stored + 4);
    record[6] = read_f32(stored + 8);

    let result = platform::call3(
        FN_800B8700_D,
        p32(this + 0x484),
        p32(record.as_mut_ptr() as usize),
        1,
    );
    call4(
        FN_802DCA98,
        p32(record.as_ptr() as usize),
        p32(FN_80024C20_D),
        0x3C,
        1,
    );
    result
}

// ===========================================================================
// Per-frame angle, facing and landing smoke
// ===========================================================================

/// Advances the `+0x88C` accumulator and adds the previous step to `+0x100`.
///
/// The step is `trunc(4096.0 * |0.5 * +0xE8|)`, clamped above at `0x400`.
/// `old = (i16)+0x88C` and `limit = |old|` (`0x802DE514`). While
/// `step < limit` the accumulator grows by `0x20` and the **old** value is the
/// step actually added; otherwise the accumulator is cleared and `step`
/// itself is added. The chosen value is added to the `+0x100` angle word.
///
/// # Original
/// - Ghidra: `FUN_8003e850` at `0x8003E850` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e850_FUN_8003e850.c`
///
/// # Arguments
/// - `this`: scene with the scale at `+0xE8`, the accumulator at `+0x88C` and
///   the angle at `+0x100`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two or three `u16` writes.
///
/// # Safety
/// `this` must be writable at `+0x88C` and `+0x100`.
///
/// # Confidence
/// high - the two constants, the clamp, the signed compare and the two paths
/// are literal. `// inferred:` the `f32 -> i32` host cast is Rust's
/// truncation, matching `fctiwz` for the in-range values this actor produces.
pub unsafe fn da_en_togezo_base_pipo_rolling(this: usize) {
    let scaled = read_f32(F32_SDA2_7998_D)
        * (read_f32(F32_SDA2_799C_D) * crate::game::layouts::DBaseActor::at(this as usize).speed().x()).abs();
    let mut step = scaled as i32;
    if step > 0x400 {
        step = 0x400;
    }

    let old = platform::read_u16(this + 0x88C) as i16;
    let limit = platform::call1(FN_802DE514, old as i32 as u32) as i32;

    let added = if step < limit {
        platform::write_u16(this + 0x88C, old.wrapping_add(0x20) as u16);
        old as i32
    } else {
        platform::write_u16(this + 0x88C, 0);
        step
    };

    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle.wrapping_add(added as i16 as u16)) as i16);
}

/// Flips the facing toggle, selects the matching angle and negates two scales.
///
/// `toggle = +0x348 ^ 1` is stored back; `+0x102` receives
/// `TABLE_SDA2_ANGLE_PAIR_D[toggle]` (`+12000` for `0`, `-12000` for `1`); and
/// both `+0xF4` and `+0xE8` are sign-flipped in place. The driver at
/// `0x8003EDD0` calls this when a direction bit changes, which is where the
/// "facing flip" reading comes from.
///
/// # Original
/// - Ghidra: `FUN_8003e900` at `0x8003E900` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003e900_FUN_8003e900.c`
///
/// # Arguments
/// - `this`: scene with the toggle at `+0x348`, the angle at `+0x102` and the
///   two scales at `+0xE8`/`+0xF4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One byte, one half-word and two float writes.
///
/// # Safety
/// `this` must be writable at all four offsets.
///
/// # Confidence
/// high - the `xori`, the half-word table load, the store order and both
/// `fneg`s are literal.
pub unsafe fn da_en_togezo_base_pipo_wall_bound(this: usize) {
    let toggle = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
    let angle = platform::read_u16(TABLE_SDA2_ANGLE_PAIR_D + toggle as usize * 2);

    crate::game::layouts::DActor::at(this as usize).set_facing(toggle);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed_target().x());
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
}

/// Probes the landing cell and spawns the sink or normal landing smoke.
///
/// `offset` is added to `+0xB0`; the probe point is `(+0xAC, y + offset -
/// 8.0f, 5500.0f)`. The first two components (with the same `-8.0f`) are
/// offered to `0x80070BA0` and `0x80070BF0` with the selector byte `+0x38F`.
/// The sinking-smoke name is chosen when the `+0x1EC` record's animation id
/// (`0x80070720`, low 16 bits) is `0xC`, or when the first lookup has bit 15
/// set and bits 16..23 of the second are `3`; otherwise the normal
/// `"Wm_en_landsmoke_s"` is used. `0x8016C890(name, 0, point, 0, 0)` spawns it.
///
/// # Original
/// - Ghidra: `FUN_8003eb50` at `0x8003EB50` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003eb50_FUN_8003eb50.c`
///
/// # Arguments
/// - `offset`: vertical probe offset in `f1` (Ghidra types it `double`; the
///   original is `fadds` on a single-precision value).
/// - `this`: scene with the position at `+0xAC`, the record at `+0x1EC` and
///   the selector at `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two cell lookups, one animation query and one `0x8016C890` spawn.
///
/// # Safety
/// `+0x1EC` must be a live record and both lookup tables initialised.
///
/// # Confidence
/// high - both names, the `0xC` / bit-15 / type-3 condition, the `-8.0f`
/// adjustment and the five spawn operands are literal. `0x80024DE0` is the
/// same effect pair without the probe, already translated as [`da_en_bros_base_landon_effect`].
pub unsafe fn da_en_togezo_base_landon_effect(offset: f32, this: usize) {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + offset;
    let point = crate::platform::GuestLocal::new( [x, y, read_f32(F32_SDA2_79A4_D)]);

    let probe_y = y - read_f32(F32_SDA2_79BC_D);
    let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let flag_word = call_2f_1u(FN_80070BA0, x, probe_y, selector);
    let cell_word = call_2f_1u(FN_80070BF0, x, probe_y, selector);

    let kind = platform::call1(FN_80070720, p32(this + 0x1EC)) & 0xFFFF;
    let sinking =
        kind == 0xC || ((flag_word & 0x8000) != 0 && ((cell_word >> 16) & 0xFF) == 3);
    let name = if sinking {
        S_WM_EN_SNDLANDSMK_D
    } else {
        S_WM_EN_LANDSMOKE_D
    };

    platform::call5(
        FN_8016C890,
        p32(name),
        0,
        p32(point.as_ptr() as usize),
        0,
        0,
    );
}

/// Base-class frame: base update chain, contact-flag release, lift reset, the
/// side-mask speed flip, the airborne timer and the one-shot sound/idle reset.
///
/// # Original
/// - Ghidra: `FUN_8003edd0` at `0x8003EDD0` (568 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003edd0_FUN_8003edd0.c`
/// - observed: prologue `stwu r1,-0x20(r1)`, terminal `bclr` at
///   `0x8003F004`; `568` (`0x238`) is the exact code extent.
///
/// # Arguments
/// - `this`: the actor. `+0x1EC` physics record, `+0x274` flag word,
///   `+0x348` side byte, `+0x44C`/`+0x310` scroll accumulator, `+0x500`
///   `u16` timer, `+0x60` vtable, `+0x614/+0x620/+0x630` contact words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven base calls, a conditional five-argument contact install, up to two
/// virtual `+0xD4` notifications, the `0x1BA` sound, and writes to
/// `+0x274`, `+0x614..+0x63C`, `+0xEC`, `+0xE8`, `+0x348`, `+0x500`, `+0x102`,
/// `+0x898` and `+0x88A`.
///
/// # Safety
/// The `+0x1EC` record, the `+0x60` vtable and every callee must be live; the
/// side byte must be `0`/`1` for the `0x15 << side` mask.
///
/// # Confidence
/// medium - the control flow, every offset and every constant are literal. The
/// meaning of the `+0x274` bits, of `+0x898` and of the two descriptors is not
/// identified, and the `+0x102` store is reproduced from the `lhzx` on the
/// `{12000, -12000}` table.
pub unsafe fn da_en_togezo_base_execute_state_pipo(this: usize) {
    // observed 0x8003EDE8/0x8003F5F4: `bl 0x8006CD90` with r3 = this (it clamps
    // `+0xE8`/`+0xF4`/`+0x11C` through that pointer).
    platform::call1(FN_8006CD90_E, p32(this));
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(FN_800955F0, p32(this));
    platform::call1(FN_8003E850_E, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        FN_8006EF40,
        p32(this + 0x1EC),
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if platform::read_u32(this + 0x614) & 0x8000_0000 != 0 {
        if crate::game::layouts::DActor::at(this as usize).bc().unk_88() == 0 {
            for slot in [0x614usize, 0x620, 0x630] {
                let value = platform::read_u32(this + slot) & 0x7FFF_FFFF;
                platform::write_u32(this + slot, value);
            }
            platform::call5(
                FN_8006D090,
                p32(this + 0x1EC),
                p32(this),
                p32(this + 0x620),
                p32(this + 0x614),
                p32(this + 0x630),
            );
        } else {
            crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0);
        }
    }

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
    }

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << crate::game::layouts::DActor::at(this as usize).facing()) != 0 {
        platform::call1(FN_8003E900_E, p32(this));
        if platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) == 0 {
            crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x() * read_f32(F32_SDA2_7978_E));
        }
    }

    if platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) == 0 {
        crate::game::layouts::DEn::at(this as usize).set_timer_0(0x000C);
    } else {
        let _ = call_3f_1u(
            FN_800957B0_E,
            read_f32(F32_SDA2_7974_E),
            read_f32(F32_SDA2_7970_E),
            read_f32(F32_SDA2_799C_E),
            p32(this),
        );
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() > read_f32(F32_SDA2_796C_E) {
            let _ = call_f32_u32(FN_8003EB50_E, read_f32(F32_SDA2_7968_E), p32(this));
            if platform::call1(FN_80070720, p32(this + 0x1EC)) & 0xFFFF == 3 {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
            }
        }
        if platform::read_u32(this + 0x898) == 0 {
            platform::write_u32(this + 0x898, 1);

            let mut record = crate::platform::GuestLocal::new([0u32; 2]);
            platform::call2(
                FN_8006A4B0,
                p32(record.as_mut_ptr() as usize),
                p32(this + 0xAC),
            );
            platform::call4(
                FN_80197F00_D,
                platform::read_u32(G_SDA_5924_F),
                0x1BA,
                p32(record.as_mut_ptr() as usize),
                0,
            );

            let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_S16_79C4_E + index * 2)) as i16);
            platform::write_u8(
                this + 0x88A,
                platform::call2(FN_80096240_E, p32(this), p32(this + 0xAC)) as u8,
            );
        } else if crate::game::layouts::DBaseActor::at(this as usize).speed().y() == read_f32(F32_SDA2_79C0_E)
            && crate::game::layouts::DEn::at(this as usize).timer_0() == 0
        {
            let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_S16_79C4_E + index * 2)) as i16);
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353D68_E),
            );
        }
    }
}

/// Arms the walking state: three owner-chain descriptor tests gate the
/// `"walk"` clip bind, then the movement fields are initialised from the two
/// side tables.
///
/// # Original
/// - Ghidra: `FUN_8003f010` at `0x8003F010` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f010_FUN_8003f010.c`
/// - observed: prologue `stwu r1,-0x20(r1)`, terminal `bclr` at
///   `0x8003F164`; `344` (`0x158`) is the exact code extent. The export
///   prints `lfs f3, r2-0x797C` and the following `li r3,0` as one variable,
///   which swaps the `+0x114` and `+0x898` sources; the body follows the
///   machine code (`+0x114 = -0.1875`, `+0x898 = 0`).
///
/// # Arguments
/// - `this`: the actor. `+0x394` owner chain, `+0x7F8` animation bank,
///   `+0x7FC` part object, `+0x83C` clip holder, `+0x348` side byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine indirect calls, the clip bind plus two blend calls, then writes to
/// `+0x77C`, `+0x114`, `+0x102`, `+0xE8`, `+0xF0`, `+0xF8`, `+0x898` and
/// `+0x894`.
///
/// # Safety
/// The owner chain, the animation bank and the two clip records must be live;
/// the side byte must index the two-entry tables.
///
/// # Confidence
/// medium - every offset, call target and constant is literal. The three
/// descriptors and the meaning of `+0x894 = 2` are not identified, and the
/// `0x801651F0`/`0x80169F80` argument order is taken from the `r3`/`r4` loads
/// (the export prints it in the same order).
pub unsafe fn da_en_togezo_base_initialize_state_walk(this: usize) {
    let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(this + 0x394)) as usize;
    if platform::call2(
        vtable_method(owner, 0, 0x18),
        p32(owner),
        p32(DAT_80353DA8_E),
    ) != 0
    {
        let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(this + 0x394)) as usize;
        if platform::call2(
            vtable_method(owner, 0, 0x18),
            p32(owner),
            p32(DAT_80353B24_E),
        ) != 0
        {
            let owner =
                platform::call1(vtable_method(this, 0x394, 0x2C), p32(this + 0x394)) as usize;
            if platform::call2(
                vtable_method(owner, 0, 0x18),
                p32(owner),
                p32(DAT_80353AE4_E),
            ) != 0
            {
                let mut clip = crate::platform::GuestLocal::new(platform::call2(
                    FN_8023A0B0,
                    p32(this + 0x7F8),
                    p32(S_WALK_7DA8_E),
                ));
                platform::call4(
                    FN_801651F0_A,
                    p32(this + 0x83C),
                    p32(this + 0x7FC),
                    p32(clip.as_mut_ptr() as usize),
                    0,
                );
                w205f_call_f64_u32x2(
                    FN_80169F80,
                    read_f32(F32_SDA2_7964_E) as f64,
                    p32(this + 0x7FC),
                    p32(this + 0x83C),
                );
                let _ = call_f64_u32(
                    FN_801680E0,
                    read_f32(F32_SDA2_79AC_E) as f64,
                    p32(this + 0x83C),
                );
            }
        }
    }

    let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    platform::write_u32(this + 0x77C, 1);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(F32_SDA2_797C_E));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_S16_79C4_E + index * 2)) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(TABLE_F32_79D0_E + index * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(F32_SDA2_79C0_E));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(F32_SDA2_79B0_E));
    platform::write_u32(this + 0x898, 0);
    platform::write_u16(this + 0x894, 2);
}

/// Landing frame: the `+0x45D`-gated attribute reset, the `+0x44C` scroll
/// accumulator, the airborne re-arm and the final side-mask notify.
///
/// # Original
/// - Ghidra: `FUN_8003f180` at `0x8003F180` (476 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f180_FUN_8003f180.c`
/// - observed: prologue `stwu r1,-0x10(r1)`, terminal `bclr` at
///   `0x8003F358`; `476` (`0x1DC`) is the exact code extent.
/// - observed: the `+0xEC <= 0.0` test is `fcmpo` + `cror 2,0,2` + `bne`, not
///   the strict `<` the export prints; it is emitted as `<=`.
///
/// # Arguments
/// - `this`: the actor. `+0x7FC` part object, `+0x45D` attribute gate,
///   `+0x44C`/`+0x310` scroll accumulator, `+0x898` re-arm flag, `+0x88A`
///   cached side byte.
///
/// # Returns
/// Nothing; the side-mismatch path notifies and returns early.
///
/// # Side effects
/// Two `+0x1EC` queries bracketing the frame chain, one `+0x3EB50` height
/// call, up to two `+0xD4` notifications and the attribute stores.
///
/// # Safety
/// `+0x7FC` and the `+0x60`/`+0x394` vtables must be live.
///
/// # Confidence
/// medium - the branch structure was re-read from the disassembly because the
/// export reorders the two arms; every offset and constant is literal. The
/// descriptors and the `+0x898` flag semantics are not identified.
pub unsafe fn da_en_togezo_base_execute_state_walk(this: usize) {
    platform::call1(vtable_method(this, 0x7FC, 0x1C), p32(this + 0x7FC));

    if platform::read_u8(this + 0x45D) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(F32_SDA2_797C_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(F32_SDA2_79C0_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(F32_SDA2_79B0_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(F32_SDA2_79C0_E));
    }

    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));
    let was_airborne = platform::call1(FN_80070CB0_B, p32(this + 0x1EC));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        FN_8006EF40,
        p32(this + 0x1EC),
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) == 0 {
        if was_airborne != 0
            && platform::read_u8(this + 0x45D) == 0
            && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= read_f32(F32_SDA2_79C0_E)
        {
            crate::game::layouts::DEn::at(this as usize).unk_44c().set_x(crate::game::layouts::DEn::at(this as usize).unk_44c().x() + crate::game::layouts::DActor::at(this as usize).unk_310().x());
        }
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));

        let owner =
            platform::call1(vtable_method(this, 0x394, 0x2C), p32(this + 0x394)) as usize;
        if platform::call2(
            vtable_method(owner, 0, 0x14),
            p32(owner),
            p32(DAT_80353D68_E),
        ) != 0
        {
            if platform::read_u32(this + 0x898) == 0 {
                let _ = call_f32_u32(FN_8003EB50_E, read_f32(F32_SDA2_79C0_E), p32(this));
            }
            if crate::game::layouts::DActor::at(this as usize).facing() != platform::read_u8(this + 0x88A) {
                platform::call2(
                    vtable_method(this, 0x60, 0xD4),
                    p32(this),
                    p32(DAT_80353DA8_E),
                );
                return;
            }
            let index = crate::game::layouts::DActor::at(this as usize).facing() as usize;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(TABLE_F32_79D0_E + index * 4));
        }

        if platform::call1(FN_8006A200_E, 1) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7960_E));
        }
        platform::write_u32(this + 0x898, 1);
    }

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & (0x15u32 << crate::game::layouts::DActor::at(this as usize).facing()) != 0 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353DA8_E),
        );
    }
}

/// Stop-and-turn: rebind `"walk"` when the owner answers the `0x80353E24`
/// descriptor, then zero both speeds and flip the side byte.
///
/// # Original
/// - Ghidra: `FUN_8003f360` at `0x8003F360` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f360_FUN_8003f360.c`
/// - observed: prologue `stwu r1,-0x20(r1)`, terminal `bclr` at
///   `0x8003F410`; `180` (`0xB4`) is the exact code extent. The export folds
///   the two `lfs f0, 0.0` stores into one variable; the machine code stores
///   `0.0` to both `+0xE8` and `+0xF0` and then flips `+0x348`.
///
/// # Arguments
/// - `this`: the actor. `+0x394` owner chain, `+0x7F8` animation bank,
///   `+0x7FC` part object, `+0x83C` clip holder, `+0x348` side byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The owner query, optionally the clip bind plus two blend calls, then three
/// field writes.
///
/// # Safety
/// The owner chain and the animation records must be live.
///
/// # Confidence
/// medium - every offset, call and constant is literal; only the meaning of
/// `0x80353E24` and the `+0xE8`/`+0xF0` speed pair is inferred.
pub unsafe fn da_en_togezo_base_initialize_state_turn(this: usize) {
    let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(this + 0x394)) as usize;
    if platform::call2(
        vtable_method(owner, 0, 0x14),
        p32(owner),
        p32(DAT_80353E24_E),
    ) != 0
    {
        let mut clip = crate::platform::GuestLocal::new(platform::call2(FN_8023A0B0, p32(this + 0x7F8), p32(S_WALK_7DA8_E)));
        platform::call4(
            FN_801651F0_A,
            p32(this + 0x83C),
            p32(this + 0x7FC),
            p32(clip.as_mut_ptr() as usize),
            0,
        );
        w205f_call_f64_u32x2(
            FN_80169F80,
            read_f32(F32_SDA2_7964_E) as f64,
            p32(this + 0x7FC),
            p32(this + 0x83C),
        );
        let _ = call_f64_u32(
            FN_801680E0,
            read_f32(F32_SDA2_79AC_E) as f64,
            p32(this + 0x83C),
        );
    }

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(F32_SDA2_79C0_E));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(F32_SDA2_79C0_E));
    crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
}

/// Airborne frame: the `+0x45D`-gated attribute reset, the `1.85`/`0.0` replay
/// rate choice and the `+0x2E4` completion notify.
///
/// # Original
/// - Ghidra: `FUN_8003f430` at `0x8003F430` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f430_FUN_8003f430.c`
/// - observed: prologue `stwu r1,-0x10(r1)`, terminal `bclr` at
///   `0x8003F528`; `252` (`0xFC`) is the exact code extent.
///
/// # Arguments
/// - `this`: the actor. `+0x7FC` part object, `+0x45D` attribute gate,
///   `+0x60` vtable, `+0x1EC` physics record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six base calls, the `0x8006A200` gate, then the `+0xD4` notify with
/// `0x80353CA8`.
///
/// # Safety
/// `+0x7FC`, the `+0x60` vtable and the `+0x1EC` record must be live.
///
/// # Confidence
/// medium - the `0x6A200` gate is inverted once by the export's arm order and
/// was re-read (`!= 0` selects `1.85`); everything else is literal.
pub unsafe fn da_en_togezo_base_execute_state_turn(this: usize) {
    platform::call1(vtable_method(this, 0x7FC, 0x1C), p32(this + 0x7FC));

    if platform::read_u8(this + 0x45D) == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(F32_SDA2_797C_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(F32_SDA2_79C0_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(F32_SDA2_79B0_E));
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(F32_SDA2_79C0_E));
    }

    platform::call1(FN_8006CDE0, p32(this));
    platform::call1(FN_800955F0, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        FN_8006EF40,
        p32(this + 0x1EC),
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) != 0 {
        if platform::call1(FN_8006A200_E, 1) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_7960_E));
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
        }
    }

    if platform::call1(vtable_method(this, 0x60, 0x2E4), p32(this)) != 0 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353CA8_E),
        );
    }
}

/// Spin-down frame: advance through `0x800957B0`, subtract `0x800` from both
/// the spin counter and the angle, and notify `0x80353CE8` at zero.
///
/// # Original
/// - Ghidra: `FUN_8003f5e0` at `0x8003F5E0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f5e0_FUN_8003f5e0.c`
/// - observed: prologue `stwu r1,-0x10(r1)`, terminal `bclr` at
///   `0x8003F6A8`; `204` (`0xCC`) is the exact code extent. The counter update
///   is `addic. r0,r0,-0x800` on `+0x884` with the flag taken from that
///   subtract, and the `+0x100` halfword is updated unconditionally.
///
/// # Arguments
/// - `this`: the actor. `+0x884` spin counter (`s32`), `+0x100` first body
///   angle (`s16`), `+0x274` flag word, `+0x60` vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six base/blend calls, two field updates and the `+0xD4` notify.
///
/// # Safety
/// The `+0x60` vtable and `+0x1EC` record must be live.
///
/// # Confidence
/// high - the whole body is literal arithmetic and direct calls; only the
/// `+0x884`/`+0x100` pairing (counter and angle) is named by inference.
pub unsafe fn da_en_togezo_base_execute_state_change_pipo(this: usize) {
    // observed 0x8003EDE8/0x8003F5F4: `bl 0x8006CD90` with r3 = this (it clamps
    // `+0xE8`/`+0xF4`/`+0x11C` through that pointer).
    platform::call1(FN_8006CD90_E, p32(this));
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(FN_800955F0, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        FN_8006EF40,
        p32(this + 0x1EC),
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    let _ = call_3f_1u(
        FN_800957B0_E,
        read_f32(F32_SDA2_7974_E),
        read_f32(F32_SDA2_79AC_E),
        read_f32(F32_SDA2_799C_E),
        p32(this),
    );

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3F != 0 {
        platform::call1(FN_8003E900_E, p32(this));
    }

    let spin = platform::read_u32(this + 0x884).wrapping_sub(0x800);
    platform::write_u32(this + 0x884, spin);
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16).wrapping_sub(0x800);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle) as i16);

    if spin == 0 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353CE8_E),
        );
    }
}

/// Static factory for the spin state: fetches the actor record, resets its
/// movement fields, posts sound `0x1BB` and installs the six-word contact
/// descriptor around it.
///
/// # Original
/// - Ghidra: `FUN_8003f6b0` at `0x8003F6B0` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f6b0_FUN_8003f6b0.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only); the actor record is the incoming `r3`.
/// - observed: prologue `stwu r1,-0x30(r1)`, terminal `bclr` at
///   `0x8003F7A8`; `252` (`0xFC`) is the exact code extent.
///
/// # Arguments
/// - `param_1`: actor record (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x7C4`, `+0xEC`, `+0x100`, `+0x884`, `+0xF4`, `+0x118`, `+0x77C`,
/// `+0x614..+0x63C`, `+0x168` and `+0x16C`, posts sound `0x1BB` through the
/// `r13 - 0x5924` manager and installs the contact descriptor.
///
/// # Safety
/// `param_1` must be a live, initialised actor record.
///
/// # Confidence
/// medium - all eleven descriptor words are literal (the `0xFFFFC000` one is
/// the signed `-0x4000` the export prints); the field meanings are only named
/// by position.
pub unsafe fn da_en_togezo_base_initialize_state_change_togezo(param_1: usize) {
    let obj = param_1;

    platform::write_u8(obj + 0x7C4, 0);
    write_f32(obj + 0xEC, read_f32(F32_SDA2_7964_E));
    platform::write_u16(obj + 0x100, 0x8000);
    platform::write_u32(obj + 0x884, 0x8000);
    write_f32(obj + 0xF4, read_f32(F32_SDA2_79C0_E));
    write_f32(obj + 0x118, read_f32(F32_SDA2_79B0_E));
    platform::write_u32(obj + 0x77C, 1);

    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0,
        p32(record.as_mut_ptr() as usize),
        p32(obj + 0xAC),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_F),
        0x1BB,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    platform::write_u32(obj + 0x61C, 0x0000_C000);
    platform::write_u32(obj + 0x614, 0);
    platform::write_u32(obj + 0x618, 0);
    platform::write_u32(obj + 0x620, 1);
    platform::write_u32(obj + 0x624, 0xFFFF_C000);
    platform::write_u32(obj + 0x628, 0x0000_4000);
    platform::write_u32(obj + 0x62C, 0);
    platform::write_u32(obj + 0x630, 1);
    platform::write_u32(obj + 0x634, 0x0000_7000);
    platform::write_u32(obj + 0x638, 0x0000_5000);
    platform::write_u32(obj + 0x63C, 0x0000_8000);

    platform::call5(
        FN_8006D090,
        p32(obj + 0x1EC),
        p32(obj),
        p32(obj + 0x620),
        p32(obj + 0x614),
        p32(obj + 0x630),
    );

    write_f32(obj + 0x168, read_f32(F32_SDA2_79B4_E));
    write_f32(obj + 0x16C, read_f32(F32_SDA2_79BC_E));
}

/// Spin-up frame: advance through `0x800957B0`, add `0xC00` to both the spin
/// counter and the angle, and notify `0x80353CA8` once the counter passes
/// `0x8000`.
///
/// # Original
/// - Ghidra: `FUN_8003f7d0` at `0x8003F7D0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8003f7d0_FUN_8003f7d0.c`
/// - observed: prologue `stwu r1,-0x10(r1)`, terminal `bclr` at
///   `0x8003F8AC`; `224` (`0xE0`) is the exact code extent. The test is
///   `cmpli cr0,0,r0,0x8000` + `ble`, so the notify runs for `> 0x8000`
///   unsigned, and the `+0x100` halfword is updated unconditionally.
///
/// # Arguments
/// - `this`: the actor. `+0x884` spin counter, `+0x100` first body angle,
///   `+0x274` flag word, `+0x60` vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six base/blend calls, the `+0x1EC` query, two field updates and the `+0xD4`
/// notify.
///
/// # Safety
/// The `+0x60` vtable and `+0x1EC` record must be live.
///
/// # Confidence
/// high - every instruction is a literal load/store, compare or direct call;
/// only the counter/angle naming is inferred.
pub unsafe fn da_en_togezo_base_execute_state_change_togezo(this: usize) {
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(FN_800955F0, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        FN_8006EF40,
        p32(this + 0x1EC),
        crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    let _ = call_3f_1u(
        FN_800957B0_E,
        read_f32(F32_SDA2_7974_E),
        read_f32(F32_SDA2_79AC_E),
        read_f32(F32_SDA2_799C_E),
        p32(this),
    );

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if platform::call1(FN_80070CB0_B, p32(this + 0x1EC)) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3F != 0 {
        platform::call1(FN_8003E900_E, p32(this));
    }

    let spin = platform::read_u32(this + 0x884).wrapping_sub(0xC00);
    platform::write_u32(this + 0x884, spin);
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16).wrapping_add(0xC00);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle) as i16);

    if spin > 0x8000 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353CA8_E),
        );
    }
}
}

