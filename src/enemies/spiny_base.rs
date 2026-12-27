//! daEnTogezoBase_c: the shared base of the togezo (Spiny) enemies in src/enemies/spiny_base.rs, built on dEn_c.
//! It loads the walk and paipo models, a part model and a second node, and keeps contact sensors for floor and walls.
//! States: walk (da_en_togezo_base_initialize_state_walk enters, da_en_togezo_base_execute_state_walk updates, da_en_togezo_base_initialize_state_turn turns around), idle or fall (da_en_togezo_base_execute_state_turn), spin (da_en_togezo_base_execute_state_change_pipo), spin-out (da_en_togezo_base_execute_state_change_togezo).
//! Start at da_en_togezo_base_create_model (asset setup) and da_en_togezo_base_execute_state_pipo (the walking update, which runs the shared physics).
//! Turn logic lives in da_en_togezo_base_pipo_rolling and da_en_togezo_base_pipo_wall_bound; the quicksand and landing effects are da_en_togezo_base_ryusa_effect and da_en_togezo_base_landon_effect.
//!
//! Moved from `src/game/player.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;
    use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaEnTogezoBase};
    use crate::platform::GuestLocal;
    use crate::enemies::common_ag::*;


// ---------------------------------------------------------------------------
// 0x800408F0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

use crate::game::layouts::{SpinyBaseObj};

/// Forwards a member-function call on the second argument, passing the first argument on. It is a
/// plain thunk with no game behaviour of its own.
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
    use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaEnTogezoBase, SpinyBaseObj};
    use crate::platform::GuestLocal;
    use crate::enemies::common_ag::*;


// ---------------------------------------------------------------------------
// Scene build
// ---------------------------------------------------------------------------

/// Sets up the spiny after construction: builds the togezo scene, sets the visible size, center,
/// speed target and scale, sets the 0x200 flag, picks the start angle from the facing, and runs the
/// class's init hook.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::in_frame(0x8003_DCD0u32, || da_en_togezo_base_create_model(this));

    platform::in_frame(0x8003_81B0u32, || da_en_shell_create_shell(
        this,
        p32(S_TOGEZO_ARCHIVE_C),
        p32(S_G3D_TOGEZO_BRRES_C),
        p32(S_TOGEZO_SHELL_C),
        0,
        read_f32(F32_SDA2_79C0_C),
    ));

    act.visible_offset().set_x(read_f32(F32_SDA2_79C0_C));
    act.visible_offset().set_y(read_f32(F32_SDA2_79BC_C));
    act.visible_size().set_x(read_f32(F32_SDA2_79B8_C));
    act.visible_size().set_y(read_f32(F32_SDA2_79B8_C));

    let flags = body.flags_120() | 0x200;
    body.set_flags_120(flags);

    body.center_offset().set_x(read_f32(F32_SDA2_79C0_C));
    body.center_offset().set_y(read_f32(F32_SDA2_79B4_C));
    body.center_offset().set_z(read_f32(F32_SDA2_79C0_C));
    body.speed_target().set_x(read_f32(F32_SDA2_79C0_C));
    body.speed_target().set_y(read_f32(F32_SDA2_79B0_C));
    body.speed_target().set_z(read_f32(F32_SDA2_79C0_C));
    body.scale().set_x(read_f32(F32_SDA2_79AC_C));
    body.scale().set_y(read_f32(F32_SDA2_79AC_C));
    body.scale().set_z(read_f32(F32_SDA2_79AC_C));

    // observed: `lhax` - the halfword is sign-extended into r5, but only its
    // low 16 bits are stored, so the `u16` read is bit-identical.
    let index = act.facing() as usize;
    body.angle().set_y((crate::game::layouts::AgTblTableSda279c4C::at(TABLE_SDA2_79C4_C).item_0_u16((index) as usize)) as i16);

    en.set_unk_518(8);
    tog.set_unk_894(2);

    platform::call1(vtable_method(this, 0x60, 0x300), p32(this));
    1
}

/// Loads the two togezo archives and binds the walk model to the part model and the paipo model to
/// the second node, using the heap for the work area.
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
    let tog = DaEnTogezoBase::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(tog.heap_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP as usize),
        0,
        0x20,
    );

    let first_archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_TOGEZO_ARCHIVE_C),
        p32(S_G3D_TOGEZO_BRRES_C),
    );
    platform::write_u32(tog.res_file_addr() as usize, first_archive);

    let mut model = GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(tog.res_file_addr() as usize), p32(S_TOGEZO_ARCHIVE_C)));
    platform::call6(
        MDL_CREATE,
        p32(tog.part_model_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(tog.heap_addr() as usize),
        0x20,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(tog.part_model_addr() as usize));

    let mut clip = GuestLocal::new(platform::call2(
        RES_FILE_GET_RES_ANM_CHR,
        p32(tog.res_file_addr() as usize),
        p32(S_TOGEZO_MODEL_WALK_C),
    ));
    platform::call5(
        ANM_CHR_CREATE,
        p32(tog.clip_anm_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(clip.as_mut_ptr() as usize),
        p32(tog.heap_addr() as usize),
        0,
    );

    let second_archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_TOGEZO_ARCHIVE_PAIPO_C),
        p32(S_G3D_PAIPO_BRRES_C),
    );
    platform::write_u32(tog.res_file_paipo_addr() as usize, second_archive);

    let mut second_model = GuestLocal::new(platform::call2(
        RES_FILE_GET_RES_MDL,
        p32(tog.res_file_paipo_addr() as usize),
        p32(S_TOGEZO_ARCHIVE_PAIPO_C),
    ));
    platform::call6(
        FN_8016A3A0_C,
        p32(tog.leaf_addr() as usize),
        p32(second_model.as_mut_ptr() as usize),
        p32(tog.heap_addr() as usize),
        0x20,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(tog.leaf_addr() as usize));

    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(tog.heap_addr() as usize));
}

// ===========================================================================
// Pose builders
// ===========================================================================

/// Updates the second node's transform from the actor's position, angles and boyo scale.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    // observed: `+0x102` first, then `+0x100`, then `+0x104`.
    let mut second = GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );
    let mut first = GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(body.matrix_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );
    let mut third = GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(body.matrix_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(tog.leaf_addr() as usize), p32(body.matrix_addr() as usize));
    let source = GuestLocal::new([
        en.boyo_scale().x(),
        en.boyo_scale().y(),
        en.boyo_scale().z(),
    ]);
    platform::call2(
        SCN_LEAF_SET_SCALE,
        p32(tog.leaf_addr() as usize),
        p32(source.as_ptr() as usize),
    );
    platform::call2(SCN_LEAF_CALC, p32(tog.leaf_addr() as usize), 0);
}

/// Updates the part model's transform from the actor's position and angles, with the lift and sink
/// offsets applied before the X rotation, and sets its scale.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    let mut second = GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );
    let mut third = GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(body.matrix_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );

    let mut lift = GuestLocal::new([0.0f32; 12]);
    call_3f_1u(
        PSMTX_TRANS,
        read_f32(F32_SDA2_79C0_D),
        read_f32(F32_SDA2_79B4_D),
        read_f32(F32_SDA2_79C0_D),
        p32(lift.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(body.matrix_addr() as usize),
        p32(lift.as_ptr() as usize),
        p32(body.matrix_addr() as usize),
    );

    let mut first = GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(body.matrix_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );

    let mut sink = GuestLocal::new([0.0f32; 12]);
    call_3f_1u(
        PSMTX_TRANS,
        read_f32(F32_SDA2_79C0_D),
        read_f32(F32_SDA2_79A8_D),
        read_f32(F32_SDA2_79C0_D),
        p32(sink.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(body.matrix_addr() as usize),
        p32(sink.as_ptr() as usize),
        p32(body.matrix_addr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(tog.part_model_addr() as usize), p32(body.matrix_addr() as usize));
    let source = GuestLocal::new([
        en.boyo_scale().x(),
        en.boyo_scale().y(),
        en.boyo_scale().z(),
    ]);
    platform::call2(
        SCN_LEAF_SET_SCALE,
        p32(tog.part_model_addr() as usize),
        p32(source.as_ptr() as usize),
    );
    platform::call2(SCN_LEAF_CALC, p32(tog.part_model_addr() as usize), 0);
}

// ===========================================================================
// Tail forwards
// ===========================================================================

/// Returns the result of the part model's state check (vtable slot +0x14).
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
    let tog = DaEnTogezoBase::at(this);
    let node = tog.part_model_addr() as usize;
    let method = vtable_method(node, 0, 0x14);
    platform::call1(method, p32(node))
}

/// Returns the result of the second node's state check (vtable slot +0x14).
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
    let tog = DaEnTogezoBase::at(this);
    let node = tog.leaf_addr() as usize;
    let method = vtable_method(node, 0, 0x14);
    platform::call1(method, p32(node))
}

// ===========================================================================
// Terrain probes and effect spawns
// ===========================================================================

/// Reports whether the spiny is standing on a floor of the kind that counts as a platform for it:
/// the probe under its center must report the flag bit and the kind value 3 on its layer.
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
    let act = DActor::at(this);
    if platform::call1(FN_80070CB0_D, p32(act.bc().addr as usize)) == 0 {
        return false;
    }

    let mut probe = GuestLocal::new([0.0f32; 2]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(probe.as_mut_ptr() as usize),
        p32(this),
    );
    let selector = act.layer() as u32;
    let flag_word = call_2f_1u(D_BC_GET_UNIT_TYPE, probe[0], probe[1], selector);
    let cell_word = call_2f_1u(D_BC_GET_UNIT_KIND, probe[0], probe[1], selector);

    (flag_word & 0x8000) != 0 && ((cell_word >> 16) & 0xFF) == 3
}

/// Spawns the quicksand effect at the actor's center through the effect object's create slot.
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
    let tog = DaEnTogezoBase::at(this);
    // observed: 0x8006CED0 stores three floats (`stfs 0x8/0x4/0x0`), so the slot is
    // 12 bytes.
    let mut offset = GuestLocal::new([0.0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(offset.as_mut_ptr() as usize),
        p32(this),
    );
    let point = GuestLocal::new([offset[0], offset[1], read_f32(F32_SDA2_79A4_D)]);

    let object = tog.effect_addr() as usize;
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

/// Fills the shared wave tables once, then computes the wave record for the current wave index from
/// the position and hands it to a helper object of the actor, returning that helper's result.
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
    let tog = DaEnTogezoBase::at(this);
    let body = DBaseActor::at(this);
    if platform::read_u8(G_SDA_5A10_D) == 0 {
        let outer = read_f32(F32_SDA2_79A0_D);
        let inner = read_f32(F32_SDA2_79AC_D);
        for i in 0..6 {
            crate::game::layouts::AgTblDat80353ed8D::at(DAT_80353ED8_D).set_item_0_f32(i, outer);
        }
        for i in 0..3 {
            crate::game::layouts::AgTblDat80353ed8D::at(DAT_80353ED8_D).set_item_18_f32(i, inner);
        }
        platform::write_u8(G_SDA_5A10_D, 1);
    }

    let index = tog.wave_index() as usize;
    let stored = DAT_80353ED8_D + index * 12;

    let mut record = GuestLocal::new([0.0f32; 15]);
    record[0] = 0.0;
    record[1] = body.pos().x();
    record[2] = body.pos().y() - read_f32(DAT_802EE834_D + index * 4);
    record[3] = body.pos().z();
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
        DESTROY_ARR,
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

/// Advances the body's turn angle: the speed sets a step (capped at 0x400), the turn accumulator
/// grows by 0x20 until it reaches the step, and the step is added to the angle.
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
    let tog = DaEnTogezoBase::at(this);
    let body = DBaseActor::at(this);
    let scaled = read_f32(F32_SDA2_7998_D)
        * (read_f32(F32_SDA2_799C_D) * body.speed().x()).abs();
    // `fctiwz` gives i32::MIN for NaN.
    let mut step = if scaled.is_nan() { i32::MIN } else { scaled as i32 };
    if step > 0x400 {
        step = 0x400;
    }

    let old = tog.turn_accum();
    let limit = platform::call1(ABS, old as i32 as u32) as i32;

    let added = if step < limit {
        tog.set_turn_accum((old.wrapping_add(0x20)) as i16);
        old as i32
    } else {
        tog.set_turn_accum(0);
        step
    };

    let angle = body.angle().x() as u16;
    body.angle().set_x((angle.wrapping_add(added as i16 as u16)) as i16);
}

/// Turns the spiny around: flips facing, sets the body angle from the table for the new facing, and
/// negates the target and current X speed.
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
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let toggle = act.facing() ^ 1;
    let angle = crate::game::layouts::AgTblTableSda2AnglePairD::at(TABLE_SDA2_ANGLE_PAIR_D).item_0_u16(toggle as usize);

    act.set_facing(toggle);
    body.angle().set_y(angle as i16);
    body.speed_target().set_x(-body.speed_target().x());
    body.speed().set_x(-body.speed().x());
}

/// Spawns a landing puff at the actor's feet, using the sinking variant on a sinking floor or on
/// floor kind 0xC.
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
    let pos = DBaseActor::at(this).pos();
    let x = pos.x();
    let y = pos.y() + offset;
    let point = GuestLocal::new([x, y, read_f32(F32_SDA2_79A4_D)]);

    let probe_y = y - read_f32(F32_SDA2_79BC_D);
    let selector = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let flag_word = call_2f_1u(D_BC_GET_UNIT_TYPE, x, probe_y, selector);
    let cell_word = call_2f_1u(D_BC_GET_UNIT_KIND, x, probe_y, selector);

    let kind = platform::call1(D_BC_GET_FOOT_ATTR, p32(this + 0x1EC)) & 0xFFFF;
    let sinking =
        kind == 0xC || ((flag_word & 0x8000) != 0 && ((cell_word >> 16) & 0xFF) == 3);
    let name = if sinking {
        S_WM_EN_SNDLANDSMK_D
    } else {
        S_WM_EN_LANDSMOKE_D
    };

    platform::call5(
        M_EF_CREATE_EFFECT,
        p32(name),
        0,
        p32(point.as_ptr() as usize),
        0,
        0,
    );
}

/// Per-frame update for the walking spiny: runs the common physics, handles the contact flags,
/// turns around at walls and ledges, plays the one-shot sound on the first landing, and sets the
/// air timer to 12 while the spiny is not on the ground.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed 0x8003EDE8/0x8003F5F4: `bl 0x8006CD90` with r3 = this (it clamps
    // `+0xE8`/`+0xF4`/`+0x11C` through that pointer).
    platform::call1(FN_8006CD90_E, p32(this));
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
    platform::call1(FN_8003E850_E, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        D_BC_CHECK_HEAD,
        p32(act.bc().addr as usize),
        act.bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if tog.contact_a_flags() & 0x8000_0000 != 0 {
        if act.bc().unk_88() == 0 {
            for slot in [0x614usize, 0x620, 0x630] {
                let value = platform::read_u32(this + slot) & 0x7FFF_FFFF;
                platform::write_u32(this + slot, value);
            }
            platform::call5(
                D_BC_SET,
                p32(act.bc().addr as usize),
                p32(this),
                p32(this + 0x620),
                p32(this + 0x614),
                p32(this + 0x630),
            );
        } else {
            act.bc().set_unk_88(0);
        }
    }

    if act.bc().unk_88() & 0x3C00_0000 != 0 {
        body.speed().set_y(read_f32(F32_SDA2_79C0_E));
    }

    if act.bc().unk_88() & 0x15u32.checked_shl(act.facing() as u32 & 63).unwrap_or(0) != 0 {
        platform::call1(FN_8003E900_E, p32(this));
        if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) == 0 {
            act.set_facing(act.facing() ^ 1);
            body.speed()
                .set_x(body.speed().x() * read_f32(F32_SDA2_7978_E));
        }
    }

    if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) == 0 {
        en.set_timer_0(0x000C);
    } else {
        let _ = call_3f_1u(
            FN_800957B0_E,
            read_f32(F32_SDA2_7974_E),
            read_f32(F32_SDA2_7970_E),
            read_f32(F32_SDA2_799C_E),
            p32(this),
        );
        if body.speed().y() > read_f32(F32_SDA2_796C_E) {
            let _ = call_f32_u32(FN_8003EB50_E, read_f32(F32_SDA2_7968_E), p32(this));
            if platform::call1(D_BC_GET_FOOT_ATTR, p32(act.bc().addr as usize)) & 0xFFFF == 3 {
                body.speed().set_y(read_f32(F32_SDA2_79C0_E));
            }
        }
        if tog.sound_latch() == 0 {
            tog.set_sound_latch(1);

            let mut record = GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            platform::call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                p32(record.as_mut_ptr() as usize),
                p32(body.pos().addr as usize),
            );
            platform::call4(
                FN_80197F00_D,
                platform::read_u32(G_SDA_5924_F),
                0x1BA,
                p32(record.as_mut_ptr() as usize),
                0,
            );

            let index = act.facing() as usize;
            body.angle().set_y(
                (crate::game::layouts::AgTblTableS1679c4E::at(TABLE_S16_79C4_E)
                    .item_0_u16((index) as usize)) as i16,
            );
            tog.set_side_latch(platform::call2(
                FN_80096240_E,
                p32(this),
                p32(body.pos().addr as usize),
            ) as u8);
        } else if body.speed().y() == read_f32(F32_SDA2_79C0_E) && en.timer_0() == 0 {
            let index = act.facing() as usize;
            body.angle().set_y(
                (crate::game::layouts::AgTblTableS1679c4E::at(TABLE_S16_79C4_E)
                    .item_0_u16((index) as usize)) as i16,
            );
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353D68_E),
            );
        }
    }
}

/// Enters the walk state: checks the owner, loads the walk clip when all checks pass, sets the wave
/// index, gravity, body angle and X speed from the table, and clears the sound latch.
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
    let tog = DaEnTogezoBase::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(multi.state_mgr_addr() as usize)) as usize;
    if platform::call2(
        vtable_method(owner, 0, 0x18),
        p32(owner),
        p32(DAT_80353DA8_E),
    ) != 0
    {
        let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(multi.state_mgr_addr() as usize)) as usize;
        if platform::call2(
            vtable_method(owner, 0, 0x18),
            p32(owner),
            p32(DAT_80353B24_E),
        ) != 0
        {
            let owner =
                platform::call1(vtable_method(this, 0x394, 0x2C), p32(multi.state_mgr_addr() as usize)) as usize;
            if platform::call2(
                vtable_method(owner, 0, 0x18),
                p32(owner),
                p32(DAT_80353AE4_E),
            ) != 0
            {
                let mut clip = GuestLocal::new(platform::call2(
                    RES_FILE_GET_RES_ANM_CHR,
                    p32(tog.res_file_addr() as usize),
                    p32(S_WALK_7DA8_E),
                ));
                platform::call4(
                    FN_801651F0_A,
                    p32(tog.clip_anm_addr() as usize),
                    p32(tog.part_model_addr() as usize),
                    p32(clip.as_mut_ptr() as usize),
                    0,
                );
                w205f_call_f64_u32x2(
                    MDL_SET_ANM,
                    read_f32(F32_SDA2_7964_E) as f64,
                    p32(tog.part_model_addr() as usize),
                    p32(tog.clip_anm_addr() as usize),
                );
                let _ = call_f64_u32(
                    BANM_SET_RATE,
                    read_f32(F32_SDA2_79AC_E) as f64,
                    p32(tog.clip_anm_addr() as usize),
                );
            }
        }
    }

    let index = act.facing() as usize;
    tog.set_wave_index(1);
    body.set_gravity(read_f32(F32_SDA2_797C_E));
    body.angle().set_y((crate::game::layouts::AgTblTableS1679c4E::at(TABLE_S16_79C4_E).item_0_u16((index) as usize)) as i16);
    body.speed().set_x(crate::game::layouts::AgTblTableF3279d0E::at(TABLE_F32_79D0_E).item_0_f32((index) as usize));
    body.speed().set_z(read_f32(F32_SDA2_79C0_E));
    body.speed_target().set_y(read_f32(F32_SDA2_79B0_E));
    tog.set_sound_latch(0);
    tog.set_unk_894(2);
}

/// Per-frame update for the walk state: animates the part model, runs physics and contact, and when
/// grounded it either turns the spiny around or leaves the walk state.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::call1(vtable_method(this, 0x7FC, 0x1C), p32(tog.part_model_addr() as usize));

    if !en.in_water() {
        body.set_gravity(read_f32(F32_SDA2_797C_E));
        body.speed_target().set_x(read_f32(F32_SDA2_79C0_E));
        body.speed_target().set_y(read_f32(F32_SDA2_79B0_E));
        body.speed_target().set_z(read_f32(F32_SDA2_79C0_E));
    }

    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
    let was_airborne = platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        D_BC_CHECK_HEAD,
        p32(act.bc().addr as usize),
        act.bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) == 0 {
        if was_airborne != 0
            && !en.in_water()
            && body.speed().y() <= read_f32(F32_SDA2_79C0_E)
        {
            en.unk_44c().set_x(en.unk_44c().x() + act.unk_310().x());
        }
    } else {
        body.speed().set_y(read_f32(F32_SDA2_79C0_E));

        let owner =
            platform::call1(vtable_method(this, 0x394, 0x2C), p32(multi.state_mgr_addr() as usize)) as usize;
        if platform::call2(
            vtable_method(owner, 0, 0x14),
            p32(owner),
            p32(DAT_80353D68_E),
        ) != 0
        {
            if tog.sound_latch() == 0 {
                let _ = call_f32_u32(FN_8003EB50_E, read_f32(F32_SDA2_79C0_E), p32(this));
            }
            if act.facing() != tog.side_latch() {
                platform::call2(
                    vtable_method(this, 0x60, 0xD4),
                    p32(this),
                    p32(DAT_80353DA8_E),
                );
                return;
            }
            let index = act.facing() as usize;
            body.speed().set_x(crate::game::layouts::AgTblTableF3279d0E::at(TABLE_F32_79D0_E).item_0_f32((index) as usize));
        }

        if platform::call1(FN_8006A200_E, 1) != 0 {
            body.speed().set_y(read_f32(F32_SDA2_7960_E));
        }
        tog.set_sound_latch(1);
    }

    if act.bc().unk_88() & 0x15u32.checked_shl(u32::from(act.facing()) & 63).unwrap_or(0) != 0 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353DA8_E),
        );
    }
}

/// Turn-around step: when the owner check passes, loads the walk clip and sets its rate, then
/// zeroes X and Z speed and flips facing.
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
    let tog = DaEnTogezoBase::at(this);
    let multi = DActorMultiState::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let owner = platform::call1(vtable_method(this, 0x394, 0x2C), p32(multi.state_mgr_addr() as usize)) as usize;
    if platform::call2(
        vtable_method(owner, 0, 0x14),
        p32(owner),
        p32(DAT_80353E24_E),
    ) != 0
    {
        let mut clip = GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(tog.res_file_addr() as usize), p32(S_WALK_7DA8_E)));
        platform::call4(
            FN_801651F0_A,
            p32(tog.clip_anm_addr() as usize),
            p32(tog.part_model_addr() as usize),
            p32(clip.as_mut_ptr() as usize),
            0,
        );
        w205f_call_f64_u32x2(
            MDL_SET_ANM,
            read_f32(F32_SDA2_7964_E) as f64,
            p32(tog.part_model_addr() as usize),
            p32(tog.clip_anm_addr() as usize),
        );
        let _ = call_f64_u32(
            BANM_SET_RATE,
            read_f32(F32_SDA2_79AC_E) as f64,
            p32(tog.clip_anm_addr() as usize),
        );
    }

    body.speed().set_x(read_f32(F32_SDA2_79C0_E));
    body.speed().set_z(read_f32(F32_SDA2_79C0_E));
    act.set_facing(act.facing() ^ 1);
}

/// Per-frame update for the idle or falling state: animates the part model, runs physics, sets the
/// vertical speed from the floor, and leaves the state when the state check passes.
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
    let tog = DaEnTogezoBase::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::call1(vtable_method(this, 0x7FC, 0x1C), p32(tog.part_model_addr() as usize));

    if !en.in_water() {
        body.set_gravity(read_f32(F32_SDA2_797C_E));
        body.speed_target().set_x(read_f32(F32_SDA2_79C0_E));
        body.speed_target().set_y(read_f32(F32_SDA2_79B0_E));
        body.speed_target().set_z(read_f32(F32_SDA2_79C0_E));
    }

    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        D_BC_CHECK_HEAD,
        p32(act.bc().addr as usize),
        act.bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) != 0 {
        if platform::call1(FN_8006A200_E, 1) != 0 {
            body.speed().set_y(read_f32(F32_SDA2_7960_E));
        } else {
            body.speed().set_y(read_f32(F32_SDA2_79C0_E));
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

/// Per-frame update for the spin state: runs physics, lowers the spin counter and body angle by
/// 0x800 each frame, and changes state when the spin ends.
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
    let tog = DaEnTogezoBase::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    // observed 0x8003EDE8/0x8003F5F4: `bl 0x8006CD90` with r3 = this (it clamps
    // `+0xE8`/`+0xF4`/`+0x11C` through that pointer).
    platform::call1(FN_8006CD90_E, p32(this));
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        D_BC_CHECK_HEAD,
        p32(act.bc().addr as usize),
        act.bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    let _ = call_3f_1u(
        FN_800957B0_E,
        read_f32(F32_SDA2_7974_E),
        read_f32(F32_SDA2_79AC_E),
        read_f32(F32_SDA2_799C_E),
        p32(this),
    );

    if act.bc().unk_88() & 0x3C00_0000 != 0 {
        body.speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if act.bc().unk_88() & 0x3F != 0 {
        platform::call1(FN_8003E900_E, p32(this));
    }

    let spin = tog.spin().wrapping_sub(0x800);
    tog.set_spin(spin);
    let angle = (body.angle().x() as u16).wrapping_sub(0x800);
    body.angle().set_x(angle as i16);

    if spin == 0 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353CE8_E),
        );
    }
}

/// Initialises the spiny for the spin launch: resets the angle, speed and spin counter, plays sound
/// 0x1BB, sets the three contact sensors and two more floats.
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
    let obj_obj = SpinyBaseObj::at(obj as usize);

    obj_obj.set_unk_7c4(0);
    obj_obj.set_unk_ec(read_f32(F32_SDA2_7964_E));
    obj_obj.set_unk_100(0x8000);
    obj_obj.set_unk_884(0x8000);
    obj_obj.set_unk_f4(read_f32(F32_SDA2_79C0_E));
    obj_obj.set_unk_118(read_f32(F32_SDA2_79B0_E));
    obj_obj.set_unk_77c(1);

    let mut record = GuestLocal::new([0u32; 2]);
    platform::call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        p32(record.as_mut_ptr() as usize),
        p32(obj_obj.unk_ac_addr() as usize),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_F),
        0x1BB,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    obj_obj.set_unk_61c(0x0000_C000);
    obj_obj.set_unk_614(0);
    obj_obj.set_unk_618(0);
    obj_obj.set_unk_620(1);
    obj_obj.set_unk_624(0xFFFF_C000);
    obj_obj.set_unk_628(0x0000_4000);
    obj_obj.set_unk_62c(0);
    obj_obj.set_unk_630(1);
    obj_obj.set_unk_634(0x0000_7000);
    obj_obj.set_unk_638(0x0000_5000);
    obj_obj.set_unk_63c(0x0000_8000);

    platform::call5(
        D_BC_SET,
        p32(obj_obj.unk_1ec_addr() as usize),
        p32(obj),
        p32(obj + SpinyBaseObj::OFFSET_UNK_620),
        p32(obj + SpinyBaseObj::OFFSET_UNK_614),
        p32(obj + SpinyBaseObj::OFFSET_UNK_630),
    );

    obj_obj.set_unk_168(read_f32(F32_SDA2_79B4_E));
    obj_obj.set_unk_16c(read_f32(F32_SDA2_79BC_E));
}

/// Per-frame update for the spin-out state: runs physics and raises the body angle by 0xC00 each
/// frame, changing state once the spin counter passes 0x8000.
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
    let tog = DaEnTogezoBase::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    platform::call1(FN_8006CE70_E, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));
    platform::call1(FN_80096F60_E, p32(this));
    platform::call2(
        D_BC_CHECK_HEAD,
        p32(act.bc().addr as usize),
        act.bc().unk_88(),
    );
    platform::call1(FN_80097050_E, p32(this));

    let _ = call_3f_1u(
        FN_800957B0_E,
        read_f32(F32_SDA2_7974_E),
        read_f32(F32_SDA2_79AC_E),
        read_f32(F32_SDA2_799C_E),
        p32(this),
    );

    if act.bc().unk_88() & 0x3C00_0000 != 0 {
        body.speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if platform::call1(FN_80070CB0_B, p32(act.bc().addr as usize)) != 0 {
        body.speed().set_y(read_f32(F32_SDA2_79C0_E));
    }
    if act.bc().unk_88() & 0x3F != 0 {
        platform::call1(FN_8003E900_E, p32(this));
    }

    let spin = tog.spin().wrapping_sub(0xC00);
    tog.set_spin(spin);
    let angle = (body.angle().x() as u16).wrapping_add(0xC00);
    body.angle().set_x(angle as i16);

    if spin > 0x8000 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80353CA8_E),
        );
    }
}
}

