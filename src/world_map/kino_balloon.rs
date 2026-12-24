//! `daWmKinoBalloon_c`: the balloon-carried Toad of the map (`cobKinopio`), 17
//! functions.
//!
//! Start at [`da_wm_kino_balloon_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmKinoBalloon`] view of guest memory
//! (`layouts/worldmap/daWmKinoBalloon_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DInfo;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmKinoBalloon, FBase, Rec8076ae20Row, Rec8076ae80Candidate, RecDaWmKinoBalloonUndef808D8720Candidate};
use super::engine::*;

/// `"cobKinopio"`
const STR_COBKINOPIO: usize = 0x8081_6290;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_6280;
/// `daWmKinoBalloon_c`'s vtable.
const VTABLE: u32 = 0x8081_62A0;


/// Constructs the `cobKinopio` actor shell.
///
/// # Original
/// - Ghidra: `FUN_8076a270` at `0x8076A270` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a270_FUN_8076a270.c`
///
/// # Arguments
/// * `actor` - storage for the new actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls `0x800F5FD0`, installs vtable `0x808162A0`, initialises the manager at
/// `+0x188`, clears `+0x1A4`, initialises the animation object at `+0x1A8` and
/// the `0x38`-stride array at `+0x1B4` with the two callbacks
/// `0x806F0060`/`0x8064B270` and one element.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - the vtable, the constructors and the array parameters are literal.
pub unsafe fn da_wm_kino_balloon_ctor(actor: usize) -> usize {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    kino_balloon.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmKinoBalloon::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, kino_balloon.heap_allocator_addr());
    kino_balloon.set_unk_1a4(0);
    abi_call1!(SMDL_CT, kino_balloon.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}

/// Starts the `cobKinopio` actor and selects its variant animation.
///
/// # Original
/// - Ghidra: `FUN_8076a3a0` at `0x8076A3A0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a3a0_FUN_8076a3a0.c`
///
/// # Arguments
/// * `actor` - the actor; spawn copy at `+0x128`, effect handles `+0x1FC` and
///   `+0x200`, state byte `+0x204`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Loads the model through [`da_wm_kino_balloon_create_model`], copies the position into
/// `+0x128..+0x134`, binds the transform ([`da_wm_kino_balloon_calc_model`]), selects the variant
/// ([`select_kinopio_variant_8076a750`]), binds the animation object and clears `+0x204`.
///
/// # Safety
/// `actor` must be live and the model resources must be loadable.
///
/// # Confidence
/// high - the store chain, the two handle invalidations and the three calls are
/// literal.
pub unsafe fn start_kinopio_actor_8076a3a0(actor: usize) -> u32 {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8076_A560u32), || da_wm_kino_balloon_create_model(actor));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F050))));
    crate::platform::in_frame(crate::platform::rel(0x8076_A6A0u32), || da_wm_kino_balloon_calc_model(actor));
    kino_balloon.set_unk_1fc(-1);
    kino_balloon.set_unk_200(0xFFFF_FFFF);
    crate::platform::in_frame(crate::platform::rel(0x8076_A750u32), || select_kinopio_variant_8076a750(actor));
    abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, kino_balloon.model_addr(), 0xFFFF_FFFF, 0x81);
    kino_balloon.set_unk_204(0);
    1
}

/// Runs the `+0x1A8` animation object's release slot.
///
/// # Original
/// - Ghidra: `FUN_8076a530` at `0x8076A530` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a530_FUN_8076a530.c`
///
/// # Arguments
/// * `actor` - the actor; animation object at `+0x1A8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls vtable slot `+0x14` of the `+0x1A8` object with the object as `this`.
///
/// # Safety
/// The `+0x1A8` object must hold a live vtable.
///
/// # Confidence
/// high - the slot offset and the implicit receiver are literal.
pub unsafe fn call_member_1a8_slot_14_8076a530(actor: usize) -> u32 {
    vmethod0(actor + 0x1A8, 0x14);
    1
}

/// Loads `cobKinopio.brres` and binds the model, clip and material.
///
/// # Original
/// - Ghidra: `FUN_8076a560` at `0x8076A560` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a560_FUN_8076a560.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` immediately after it is the incoming actor.
///
/// # Arguments
/// * `actor` - the `cobKinopio` actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the `+0x188` manager, loads `cobKinopio.brres` into `+0x1A4`, binds
/// the model at `+0x1A8`, builds the clip in `+0x1B4`, writes the scale byte
/// `+0x1E8` and applies three float parameters through
/// `0x801680E0`/`0x80168FE0`.
///
/// # Safety
/// `actor` must be live and the BRRES resources must be present.
///
/// # Confidence
/// medium - the resource names, the binding calls and the stores are literal;
/// the missing `actor` argument is recovered from `0x802DCD74`.
pub unsafe fn da_wm_kino_balloon_create_model(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        kino_balloon.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBKINOPIO),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    kino_balloon.set_unk_1a4(resource);

    let model = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_COBKINOPIO));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 1]);
    binding[0] = model;
    abi_call6!(
        SMDL_CREATE,
        kino_balloon.model_addr(),
        binding.as_mut_ptr() as u32,
        kino_balloon.heap_allocator_addr(),
        0x20,
        1,
        0
    );

    let clip = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x1A4,
        platform::read_u32(crate::platform::rel(0x8081_627C))
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [0u32; 1]);
    clip_slot[0] = clip;
    let mut model_slot = crate::platform::GuestLocal::new( [0u32; 1]);
    model_slot[0] = model;
    abi_call5!(
        ANM_CHR_CREATE,
        actor + 0x1B4,
        model_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        kino_balloon.heap_allocator_addr(),
        0
    );

    kino_balloon.set_unk_1e8(platform::read_u8(crate::platform::rel(0x807C_F07C)));
    call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
    call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
    call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F084)), (actor + 0x1B4) as u32);
    vmethod1(actor + 0x1A8, 0x18, (actor + 0x1B4) as u32);
    abi_call1!(0x800F_2A20, kino_balloon.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, kino_balloon.heap_allocator_addr());
}

/// Builds the actor transform from its position, angle halfwords and colour.
///
/// # Original
/// - Ghidra: `FUN_8076a6a0` at `0x8076A6A0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a6a0_FUN_8076a6a0.c`
///
/// # Arguments
/// * `actor` - the actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, animation object `+0x1A8`, colour `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `+0x7C` through `0x801C0BD0`, applies the three angle pairs through
/// `0x8016EF50` and binds the matrix and colour to the animation object.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the local layout and the five calls match the sibling transform
/// writer [`da_wm_anchor_calc_model`] statement for statement.
pub unsafe fn da_wm_kino_balloon_calc_model(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    let body = DBaseActor::at(actor);
    let source_x = body.angle().x() as u16;
    let source_y = body.angle().y() as u16;
    let source_z = body.angle().z() as u16;

    // observed: the three position words the C loads are the lost arguments of
    // 0x801C0BD0; Ghidra printed only the matrix.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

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

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, kino_balloon.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, kino_balloon.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, kino_balloon.model_addr(), 0);
}

/// Selects the `cobKinopio` variant model and colour.
///
/// # Original
/// - Ghidra: `FUN_8076a750` at `0x8076A750` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a750_FUN_8076a750.c`
///
/// # Arguments
/// * `actor` - the actor; variant is `(+0x04 >> 16) & 0xFF`, colour at
///   `+0xDC..+0xE4`, scale object at `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Variant `0` clears the colour and creates the charge effect
/// ([`create_kinopio_balloon_effect_8076afe0`]); variant `1` resets the colour; variants `2`/`3` mirror
/// `0`/`1` and release the carried character ([`clear_rescued_toad_course_entry_8076ae20`]). Always ends with
/// [`set_unk_1f0_8076a890`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the four literal branches are explicit; the variant meanings are
/// inferred from the calls they make.
pub unsafe fn select_kinopio_variant_8076a750(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let variant = fbase.params() >> 16 & 0xFF;
    kino_balloon.set_unk_1f8(body.scale().x());
    let white = platform::read_u32(crate::platform::rel(0x807C_F088));

    if variant == 0 {
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F084)), (actor + 0x1B4) as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
        crate::platform::in_frame(crate::platform::rel(0x8076_AFE0u32), || create_kinopio_balloon_effect_8076afe0(actor));
    } else if variant == 1 {
        body.set_draw_enabled(false);
        body.scale().set_x(f32::from_bits(white));
        body.scale().set_y(f32::from_bits(white));
        body.scale().set_z(f32::from_bits(white));
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
    } else if variant == 2 {
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F084)), (actor + 0x1B4) as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
        clear_rescued_toad_course_entry_8076ae20(actor);
    } else if variant == 3 {
        body.set_draw_enabled(false);
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F084)), (actor + 0x1B4) as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F080)), (actor + 0x1B4) as u32);
        body.scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F088))));
        body.scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F088))));
        body.scale().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F088))));
    }
    set_unk_1f0_8076a890(actor);
}

/// Clears the actor's pickup flag.
///
/// # Original
/// - Ghidra: `FUN_8076a890` at `0x8076A890` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a890_FUN_8076a890.c`
///
/// # Arguments
/// * `actor` - the actor; flag at `+0x1F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x1F0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - one store.
pub unsafe fn set_unk_1f0_8076a890(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    kino_balloon.set_unk_1f0(0);
}

/// Toad balloon on the map: shows the crying Toad over the current world's rescue
/// course, or nothing when the world has none (`42`).
///
/// # Original
/// - Ghidra: `FUN_8076a8b0` at `0x8076A8B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076a8b0_FUN_8076a8b0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` neither reads
///   nor writes `r3`; the actor is the incoming `r3` (`mr r27,r3`).
///
/// # Arguments
/// * `actor` - the `cobKinopio` actor whose spawn state is updated, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Divides `+0x1F8` by `0x807CF08C` into `+0x1F4`, reads the current world's
/// rescue course from the `0x80429F7C` table, and either clears the actor
/// ([`set_unk_1f0_8076a890`]) for course `0x2A` (none) or places it over that course's
/// point, stores a `0x800F9370` handle in `+0x184` and sets `+0x1F0`.
///
/// # Safety
/// The save table must be initialised and `actor` must be live.
///
/// # Confidence
/// medium - the arithmetic, table reads and stores are literal; the spawn helper
/// pair `0x800F9370`/`0x80100200` has inferred roles.
pub unsafe fn spawn_at_player_position_8076a8b0(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    let body = DBaseActor::at(actor);
    kino_balloon.set_unk_1f4(kino_balloon.unk_1f8() / platform::read_f32(crate::platform::rel(0x807C_F08C)));

    let player_index = platform::read_u8(0x8042_A24D) as usize;
    let player_table = platform::read_u32(0x8042_9F7C) as usize;
    let character = WmByteCell::at(player_table + DInfo::OFFSET_UNK_395 + player_index).value();

    if character == 0x2A {
        set_unk_1f0_8076a890(actor);
    } else {
        body.set_draw_enabled(true);
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F084)), (actor + 0x1B4) as u32);

        let scene = platform::read_u32(0x8042_A18C);
        let mut scratch = crate::platform::GuestLocal::new( [0u8; 8]);
        let handle = abi_call3!(
            D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO,
            player_index as u32,
            character as u32,
            scratch.as_mut_ptr() as u32
        );
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(0x8010_0200, position.as_mut_ptr() as u32, scene, handle);
        body.pos().set_x(f32::from_bits(position[0]));
        body.pos().set_y(f32::from_bits(position[1]));
        body.pos().set_z(f32::from_bits(position[2]));

        let spawned = abi_call3!(0x8010_04B0, scene, scratch.as_mut_ptr() as u32, 0);
        kino_balloon.set_unk_184(spawned);
        kino_balloon.set_unk_1f0(1);
    }
}

/// Plays the release sound and enters state `2`.
///
/// # Original
/// - Ghidra: `FUN_8076aa40` at `0x8076AA40` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076aa40_FUN_8076aa40.c`
///
/// # Arguments
/// * `actor` - the actor; pickup flag `+0x1F0`, speed `+0x1F4`, scale
///   `+0x1F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x1F0 = 2`, writes the negated/split speed and plays sound `0x70`
/// through `0x80105240`, then stops the charge effect ([`stop_kinopio_balloon_effect_8076b040`]).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two stores, the division and the two calls are literal.
pub unsafe fn play_release_sound_enter_state_8076aa40(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    let body = DBaseActor::at(actor);
    kino_balloon.set_unk_1f0(2);
    kino_balloon.set_unk_1f4(-kino_balloon.unk_1f8() / platform::read_f32(crate::platform::rel(0x807C_F08C)));
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        0x70,
        body.pos().addr,
        1
    );
    crate::platform::in_frame(crate::platform::rel(0x8076_B040u32), || stop_kinopio_balloon_effect_8076b040(actor));
}

/// Sets the world's rescue course back to `42` (none) when it matches the old
/// balloon's course.
///
/// # Original
/// - Ghidra: `FUN_8076ae20` at `0x8076AE20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ae20_FUN_8076ae20.c`
///
/// # Arguments
/// * `actor` - the actor; variant `(+0x04 >> 16) & 0xFF` and course number
///   `+0x04 & 0xFF`.
///
/// # Returns
/// Nothing, unless the variant is `2`.
///
/// # Side effects
/// When the course matches `+0x395` or `+0x39F` of the current world it
/// is overwritten with `0x2A` (no course).
///
/// # Safety
/// The save table at `0x80429F7C` must be initialised.
///
/// # Confidence
/// medium - the guards and stores are literal; `0x2A` (42) means "no
/// course" from its reuse in [`spawn_at_player_position_8076a8b0`].
pub unsafe fn clear_rescued_toad_course_entry_8076ae20(actor: usize) {
    let fbase = FBase::at(actor);
    if fbase.params() >> 16 & 0xFF != 2 {
        return;
    }
    let character = fbase.params() & 0xFF;
    let row = platform::read_u32(0x8042_9F7C) as usize
        + platform::read_u8(0x8042_A24D) as usize;

    if Rec8076ae20Row::at(row).unk_395() as u32 == character {
        Rec8076ae20Row::at(row).set_unk_395(0x2A);
        return;
    }
    if Rec8076ae20Row::at(row).unk_39f() as u32 == character {
        Rec8076ae20Row::at(row).set_unk_39f(0x2A);
    }
}

/// Finds the first live actor of a given type.
///
/// # Original
/// - Ghidra: `FUN_8076ae80` at `0x8076AE80` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076ae80_FUN_8076ae80.c`
///
/// # Arguments
/// * `kind` - value matched against `(+0x04 >> 16) & 0xFF`.
///
/// # Returns
/// The first actor of type `0x2A7` with that kind, or `0`.
///
/// # Side effects
/// Walks the `0x2A7` actor list through `0x80162D50`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the walk is literal; the C prints `void` but every call site uses
/// the result, so the return type is recovered from the callers.
pub unsafe fn find_actor_by_kind_8076ae80(kind: u32) -> usize {
    let mut actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, 0);
    while actor != 0 {
        let candidate = actor as usize;
        if kind == Rec8076ae80Candidate::at(candidate).unk_4() >> 16 & 0xFF {
            return candidate;
        }
        actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, actor);
    }
    0
}

/// Removes the rescue balloon (looks at three kinds).
///
/// # Original
/// - Ghidra: `FUN_8076aee0` at `0x8076AEE0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076aee0_FUN_8076aee0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the kinds `0x807CF090`, `0x807CF094`, `0x807CF098`, finds the
/// first actor through [`find_actor_by_kind_8076ae80`] and releases it with [`play_release_sound_enter_state_8076aa40`].
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the loop and the three kind words are literal; the call to
/// [`play_release_sound_enter_state_8076aa40`] loses its argument in the C and is recovered as the found
/// actor (`r3` at the call).
pub unsafe fn da_wm_kino_balloon_balloon_remove() {
    let kinds = [
        platform::read_u32(crate::platform::rel(0x807C_F090)),
        platform::read_u32(crate::platform::rel(0x807C_F094)),
        platform::read_u32(crate::platform::rel(0x807C_F098)),
    ];
    for kind in kinds {
        let found = crate::platform::in_frame(crate::platform::rel(0x8076_AE80u32), || find_actor_by_kind_8076ae80(kind));
        if found != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8076_AA40u32), || play_release_sound_enter_state_8076aa40(found));
        }
    }
}

/// Makes the rescue balloon appear (looks at three kinds).
///
/// # Original
/// - Ghidra: `FUN_8076af60` at `0x8076AF60` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076af60_FUN_8076af60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the kinds `0x807CF09C`, `0x807CF0A0`, `0x807CF0A4` through
/// [`find_actor_by_kind_8076ae80`]; the first hit is passed to [`spawn_at_player_position_8076a8b0`] and the search
/// stops.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the loop and the three kind words are literal; the found pointer is
/// returned by [`find_actor_by_kind_8076ae80`] in `r3` and passed straight on to
/// [`spawn_at_player_position_8076a8b0`].
pub unsafe fn da_wm_kino_balloon_balloon_appear() {
    let kinds = [
        platform::read_u32(crate::platform::rel(0x807C_F09C)),
        platform::read_u32(crate::platform::rel(0x807C_F0A0)),
        platform::read_u32(crate::platform::rel(0x807C_F0A4)),
    ];
    for kind in kinds {
        let found = crate::platform::in_frame(crate::platform::rel(0x8076_AE80u32), || find_actor_by_kind_8076ae80(kind));
        if found != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8076_A8B0u32), || spawn_at_player_position_8076a8b0(found));
            return;
        }
    }
}

/// Starts the crying Toad's sweat effect if it is not already running.
///
/// # Original
/// - Ghidra: `FUN_8076afe0` at `0x8076AFE0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076afe0_FUN_8076afe0.c`
///
/// # Arguments
/// * `actor` - the actor; effect handle `+0x1FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1FC` is negative, creates effect `0x22` on the `+0x1A8` object with
/// the `cobKinopio` name and stores the handle.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the negative-handle guard, the six call arguments and the store are
/// literal.
pub unsafe fn create_kinopio_balloon_effect_8076afe0(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    if kino_balloon.unk_1fc() < 0 {
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            0x22,
            kino_balloon.model_addr(),
            crate::platform::rel(STR_COBKINOPIO),
            0,
            0
        );
        kino_balloon.set_unk_1fc((handle) as i32);
    }
}

/// Ends the crying Toad's sweat effect.
///
/// # Original
/// - Ghidra: `FUN_8076b040` at `0x8076B040` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b040_FUN_8076b040.c`
///
/// # Arguments
/// * `actor` - the actor; effect handle `+0x1FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x1FC` is non-negative, stops it through `0x801034E0` and writes
/// `-1`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard and the two stores are literal.
pub unsafe fn stop_kinopio_balloon_effect_8076b040(actor: usize) {
    let kino_balloon = DaWmKinoBalloon::at(actor);
    if kino_balloon.unk_1fc() >= 0 {
        abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, platform::read_u32(0x8042_A26C), (kino_balloon.unk_1fc() as u32));
        kino_balloon.set_unk_1fc(-1);
    }
}

/// Stops both charge sound cues for every carrier and clears its handle.
///
/// # Original
/// - Ghidra: `FUN_8076b0a0` at `0x8076B0A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b0a0_FUN_8076b0a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks every `0x2A7` actor, plays cues `0x36` and `0x37` through `0x80105370`
/// and writes `-1` to its `+0x200`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the walk, the two cue ids and the store are literal; the cue
/// meanings are unknown.
pub unsafe fn da_wm_kino_balloon_undef_808_d8720() {
    let mut actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, 0);
    while actor != 0 {
        let candidate = actor as usize;
        abi_call2!(0x8010_5370, platform::read_u32(0x8042_A27C), 0x36);
        abi_call2!(0x8010_5370, platform::read_u32(0x8042_A27C), 0x37);
        RecDaWmKinoBalloonUndef808D8720Candidate::at(candidate).set_unk_200(0xFFFF_FFFF);
        actor = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x2A7, actor);
    }
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8076b090` at `0x8076B090` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076b090_FUN_8076b090.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn noop_8076b090() {}
