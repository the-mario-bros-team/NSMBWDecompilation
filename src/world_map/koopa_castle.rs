//! `daWmKoopaCastle_c`: Bowser's Castle on the world map (`cobKoopaCastle`), 8
//! functions.
//!
//! Start at [`da_wm_koopa_castle_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmKoopaCastle`] view of guest memory
//! (`layouts/worldmap/daWmKoopaCastle_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmKoopaCastle, FBase, Rec80791ce0Actor, RecDaWmKoopaCastleCtorObject};
use super::engine::*;

/// Data table at `0x807C_FE70`, indexed by `da_wm_koopa_castle_create_model`.
const TBL_807CFE70: usize = 0x807C_FE70;

/// Data table at `0x8081_AF3C`, indexed by `da_wm_koopa_castle_create_model`.
const TBL_8081AF3C: usize = 0x8081_AF3C;

/// `"cobKoopaCastle"`
const STR_COBKOOPACASTLE: usize = 0x8081_AF58;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_AF48;
/// `"Koopa0"`
const STR_KOOPA0: usize = 0x8081_AF68;


/// Builds the Koopa-castle door actor in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` at `+0x60`, initialises the `+0x184`
/// sub-object, replaces the vtable with `0x8081AF70`, initialises the `+0x18C`
/// render block, clears `+0x1A8`, initialises the `+0x1AC` animation, builds
/// three 0x38-byte elements at `+0x1B8` and clears the byte at `+0x284`.
///
/// # Original
/// - Ghidra: `FUN_807911f0` at `0x807911F0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807911f0_FUN_807911f0.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the vtable/field layout and runs four embedded constructors.
///
/// # Safety
/// `object` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store is literal; `0x800F5FD0` is printed without its `this`
/// argument and the element constructor `0x802DC9A0` is unnamed.
pub unsafe fn da_wm_koopa_castle_ctor(object: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, object);
    RecDaWmKoopaCastleCtorObject::at(object).set_unk_184(0xFFFF_FFFF);
    RecDaWmKoopaCastleCtorObject::at(object).set_unk_60(crate::platform::rel(0x8081_AF70));
    // unknown: 0x80069020 initialises the +0x18C animation holder.
    abi_call1!(D_HEAP_ALLOCATOR_CT, object + 0x18C);
    RecDaWmKoopaCastleCtorObject::at(object).set_unk_1a8(0);
    // unknown: 0x8016A2F0 initialises the +0x1AC animation object.
    abi_call1!(SMDL_CT, object + 0x1AC);
    abi_call5!(CONSTRUCT_ARRAY, object + 0x1B8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    RecDaWmKoopaCastleCtorObject::at(object).set_unk_284(0);
    object
}


/// Starts the door actor: loads the model, copies the position and runs the
/// first state pass.
///
/// `0x807914D0` loads `cobKoopaCastle` and its animations, then the position
/// `+0xAC..+0xB4` is mirrored into `+0x128..+0x130` with `0x807CFE60` written
/// to `+0x134`, and finally the transform writer `0x80791610` and the state
/// selector `0x807916C0` run.
///
/// # Original
/// - Ghidra: `FUN_80791330` at `0x80791330` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791330_FUN_80791330.c`
///
/// # Arguments
/// * `this` - live door actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Loads the model on every call, writes `+0x128..+0x134` and runs both
/// subordinate state bodies.
///
/// # Safety
/// `this` must be a constructed actor.
///
/// # Confidence
/// high - the position copy, the constant and the three calls are literal.
pub unsafe fn start_door_actor_80791330(this: usize) -> u32 {
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    // observed: the loader's `this` argument is dropped; it is re-supplied.
    crate::platform::in_frame(crate::platform::rel(0x8079_14D0u32), || da_wm_koopa_castle_create_model(this));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_FE60))));
    crate::platform::in_frame(crate::platform::rel(0x8079_1610u32), || da_wm_koopa_castle_calc_model(this));
    crate::platform::in_frame(crate::platform::rel(0x8079_16C0u32), || select_door_state_807916c0(this));
    1
}

/// Loads `cobKoopaCastle` and its three `cobKoopaCastleOpen` animations.
///
/// Opens the `+0x18C` render block, stores the archive handle at `+0x1A8`,
/// binds the `cobKoopaCastle` model into `+0x1AC`, then for each of three
/// entries binds the pane named by `0x8081AF3C[i]` into the 0x38-byte array at
/// `+0x1B8`, writes the byte from `0x807CFE70` into `+0x1EC + i * 0x38`, and
/// applies two float setters.
///
/// # Original
/// - Ghidra: `FUN_807914d0` at `0x807914D0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807914d0_FUN_807914d0.c`
///
/// # Arguments
/// * `this` - live door actor; Ghidra prints no parameters and recovers the
///   object through the `0x802DCD68` register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates the archive and four NW4R sub-objects and writes `+0x18C`,
/// `+0x1A8`, `+0x1AC`, the three `+0x1B8` elements and their `+0x1EC` bytes.
///
/// # Safety
/// `this` must be a constructed actor and the resource manager at `G_RES_MNG`
/// must be initialised.
///
/// # Confidence
/// medium - the stride, count, name table and float table are literal; the
/// callees are unnamed NW4R helpers and `0x807CFE7C` is a single-precision
/// constant that Ghidra prints as `(double)`.
pub unsafe fn da_wm_koopa_castle_create_model(this: usize) {
    let koopa_castle = DaWmKoopaCastle::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBKOOPACASTLE),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    koopa_castle.set_unk_1a8(archive);
    let model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A8, crate::platform::rel(STR_COBKOOPACASTLE)));
    abi_call6!(
        SMDL_CREATE,
        this + 0x1AC,
        (model.as_ptr() as *const u32) as u32,
        this + 0x18C,
        0x20,
        1,
        0
    );
    for index in 0..3usize {
        let animation = this + 0x1B8 + index * 0x38;
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x1A8,
            platform::read_u32(crate::platform::rel(TBL_8081AF3C) + index * 4) // observed: pane names
        ));
        let mut pair = crate::platform::GuestLocal::new( [*model, *clip]);
        abi_call5!(
            ANM_CHR_CREATE,
            animation,
            (pair.as_mut_ptr().add(0) as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            this + 0x18C,
            0
        );
        WmByteCell::at(this + DaWmKoopaCastle::OFFSET_UNK_1EC + index * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807CFE70) + index * 4) as u8,
        );
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_FE7C)),
            animation as u32,
        );
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_FE7C)),
            animation as u32,
        );
    }
    abi_call1!(0x800F_2A20, this + 0x1AC);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x18C);
}

/// Writes the actor's NW4R transform and hands it to the `+0x1AC` animation.
///
/// Builds the transform at `+0x7C` from the position at `+0xAC..+0xB4`, applies
/// the three halfword rotation components at `+0x100..+0x104`, then binds the
/// matrix and the scale block `+0xDC` into the animation object.
///
/// # Original
/// - Ghidra: `FUN_80791610` at `0x80791610` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791610_FUN_80791610.c`
///
/// # Arguments
/// * `this` - live door actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0x7C` and pushes it into `+0x1AC`.
///
/// # Safety
/// `this` must be a live actor with an initialised animation object.
///
/// # Confidence
/// medium - the halfword vectors are explicit, but Ghidra prints only the
/// matrix argument of `0x801C0BD0`; the three position floats it keeps in stack
/// locals are that call's lost arguments, as every other `0x801C0BD0` call site
/// in this export shows.
pub unsafe fn da_wm_koopa_castle_calc_model(this: usize) {
    let body = DBaseActor::at(this);
    let source_x = body.angle().x() as u16;
    let source_y = body.angle().y() as u16;
    let source_z = body.angle().z() as u16;

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra lost them and printed only the matrix.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each local is a two-halfword slot; the C sets only element 0.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1AC, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1AC, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, this + 0x1AC, 0);
}

/// Selects the door's state code from the scene's door-mode query.
///
/// Clears the `+0x269` latch, resets `+0x260` to `-1` and `+0x268` to zero,
/// then branches on `0x800FD8A0`/`0x800FD820`/`0x800FD880`: modes 2..4, 6, 5/7
/// and 0/8 arm states 11, 10, 9 or 9 and arm the `Koopa0` sound through
/// `0x80791C60`. When a state is armed, `0x801016B0` schedules it.
///
/// # Original
/// - Ghidra: `FUN_807916c0` at `0x807916C0` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807916c0_FUN_807916c0.c`
///
/// # Arguments
/// * `this` - live door actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x260`, `+0x268`, `+0x269`, may bind the `+0x1B8` animation and
/// schedule a timer.
///
/// # Safety
/// `this` must be a live actor and the three scene queries must be callable.
///
/// # Confidence
/// medium - every constant, branch and store is literal; the meanings of the
/// `0x800FD8xx` predicates and of the `0x801016B0` schedule table are inferred
/// from their argument shapes.
pub unsafe fn select_door_state_807916c0(this: usize) {
    let koopa_castle = DaWmKoopaCastle::at(this);
    koopa_castle.set_unk_269(0);
    let scheduler = platform::read_u32(0x8042_A1AC);
    let actor_zero = platform::read_u32(0x8042_A1A0);
    koopa_castle.set_unk_260(-1);
    koopa_castle.set_unk_268(0);
    if platform::call1(0x800F_D8A0, this as u32) == 0 {
        if platform::call1(0x800F_D820, this as u32) == 1 {
            koopa_castle.set_unk_260((10) as i32);
        }
    } else {
        let mode = platform::call1(0x800F_D820, this as u32) as i32;
        if ((mode - 2) as u32) < 3 {
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_FE7C)),
                (this + 0x1B8) as u32,
            );
            koopa_castle.set_unk_260((9) as i32);
            crate::platform::in_frame(crate::platform::rel(0x8079_1C60u32), || play_attack_sound_spawn_sprite_80791c60(this));
        } else if mode == 6 {
            if platform::call1(0x800F_D880, this as u32) == 0 {
                koopa_castle.set_unk_260((0xB) as i32);
            } else {
                koopa_castle.set_unk_260((10) as i32);
            }
            crate::platform::in_frame(crate::platform::rel(0x8079_1C60u32), || play_attack_sound_spawn_sprite_80791c60(this));
        } else if mode == 5 || mode == 7 {
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_FE7C)),
                (this + 0x1B8) as u32,
            );
            koopa_castle.set_unk_260((9) as i32);
            crate::platform::in_frame(crate::platform::rel(0x8079_1C60u32), || play_attack_sound_spawn_sprite_80791c60(this));
        } else if (mode == 0 || mode == 8) && platform::call1(0x800F_D880, this as u32) == 0 {
            koopa_castle.set_unk_268(1);
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                FANM_SET_FRAME,
                koopa_castle.unk_1e0() - platform::read_f32(crate::platform::rel(0x807C_FE80)),
                (this + 0x1B8) as u32,
            );
            crate::platform::in_frame(crate::platform::rel(0x8079_1C60u32), || play_attack_sound_spawn_sprite_80791c60(this));
        }
    }
    if koopa_castle.unk_260() >= 0 {
        // unknown: 0x801016B0 schedules state +0x260 for this actor.
        abi_call5!(
            0x8010_16B0,
            scheduler,
            (koopa_castle.unk_260() as u32),
            this,
            actor_zero,
            200
        );
    }
    set_unk_264_807918b0(this);
}

/// Clears the door actor's state word.
///
/// # Original
/// - Ghidra: `FUN_807918b0` at `0x807918B0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807918b0_FUN_807918b0.c`
///
/// # Arguments
/// * `this` - live door actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x264`.
///
/// # Safety
/// `this + 0x264` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn set_unk_264_807918b0(this: usize) {
    let koopa_castle = DaWmKoopaCastle::at(this);
    koopa_castle.set_unk_264(0);
}

/// Plays the `Koopa0` sound once per attack and spawns its sprite.
///
/// When the `+0x269` latch is clear, it is set, the `Koopa0` bone position is
/// read into a three-word vector through `0x800FC4F0`, and `0x800F2A00` is
/// called with id `0x29D`, the actor, its type word and the vector.
///
/// # Original
/// - Ghidra: `FUN_80791c60` at `0x80791C60` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791c60_FUN_80791c60.c`
///
/// # Arguments
/// * `this` - live door actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x269` and spawns one effect/sound record.
///
/// # Safety
/// `this` must be a live actor with an initialised `+0x1AC` animation.
///
/// # Confidence
/// medium - the latch, id and argument list are literal; the roles of
/// `0x800FC4F0` (bone position) and `0x800F2A00` (effect spawn) are inferred
/// from their argument shapes.
pub unsafe fn play_attack_sound_spawn_sprite_80791c60(this: usize) {
    let koopa_castle = DaWmKoopaCastle::at(this);
    let fbase = FBase::at(this);
    if koopa_castle.unk_269() == 0 {
        koopa_castle.set_unk_269(1);
        // observed: `addi r3,r1,8`, filled by 0x800FC4F0.
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
        abi_call3!(
            D_WM_LIB_GET_MODEL_NODE_POS,
            position.as_mut_ptr() as u32,
            this + 0x1AC,
            crate::platform::rel(STR_KOOPA0)
        );
        // observed: the C copies the three words into a second stack slot
        // (`addi r6,r1,0x14`) before passing the pointer; 0x800F2A00 keeps
        // that slot's address in `0x80429D98`.
        let copy = crate::platform::GuestLocal::at_frame(0x14, [position[0], position[1], position[2]]);
        abi_call5!(
            0x800F_2A00,
            0x29D,
            this,
            fbase.params(),
            copy.as_ptr() as u32,
            0
        );
    }
}

/// Returns the `+0x284` byte of the live `0x29E` actor.
///
/// # Original
/// - Ghidra: `FUN_80791ce0` at `0x80791CE0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80791ce0_FUN_80791ce0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The actor's `+0x284` byte, or `0` when no actor of type `0x29E` exists.
///
/// # Safety
/// The actor registry must be initialised.
///
/// # Confidence
/// high - the null guard, type id and byte load are literal.
pub unsafe fn read_live_actor_byte_80791ce0() -> u8 {
    let actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x29E, 0);
    if actor == 0 {
        0
    } else {
        Rec80791ce0Actor::at(actor as usize).unk_284()
    }
}
