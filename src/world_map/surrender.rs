//! `daWmSurrender_c`: the white-flag actor of the world map, 7 functions.
//!
//! Start at [`da_wm_surrender_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmSurrender`] view of guest memory
//! (`layouts/worldmap/daWmSurrender_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmByteCell;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmActor, DWmDemoActor, DaWmSurrender};

/// Data table at `0x807D_02D8`, indexed by `da_wm_surrender_create_model`.
const TBL_807D02D8: usize = 0x807D_02D8;

/// Data table at `0x8081_C148`, indexed by `da_wm_surrender_create_model`.
const TBL_8081C148: usize = 0x8081_C148;

/// `"cobSurrender"`
const STR_COBSURRENDER: usize = 0x8081_C160;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_C150;
/// `"flag02"`
const STR_FLAG02: usize = 0x8081_C170;
/// `daWmSurrender_c`'s vtable.
const VTABLE: u32 = 0x8081_C178;


// ---------------------------------------------------------------------------
// `cobSurrender` prop (0x807A13B0..0x807A1B30)
//
// The actor is visible only as the resource strings `cobSurrender`,
// `cobSurrenderAppear` and `cobSurrenderFlap` plus the `flag02` effect at
// `0x8081C170`. It owns one BRRES (`g3d/model.brres`), one animation object at
// `+0x1A8` and two 0x38-byte clip slots at `+0x1E8`/`+0x220`.
// ---------------------------------------------------------------------------

/// Constructs the `cobSurrender` prop actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807a13b0` at `0x807a13b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a13b0_FUN_807a13b0.c`
///
/// # Arguments
/// * `actor` - writable actor storage; the C treats it as fully built after
///   this call.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x8081C178`, initialises the resource block at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8` and creates the
/// two-slot callback table at `+0x1E8`.
///
/// # Safety
/// `actor` must be aligned, writable, and large enough for the animation and
/// callback blocks (`+0x220` and beyond).
///
/// # Confidence
/// high - the vtable, every offset and the callback geometry are literal.
pub unsafe fn da_wm_surrender_ctor(actor: usize) -> usize {
    let surrender = DaWmSurrender::at(actor);
    // observed: 0x800F5FD0 is the shared actor base constructor; the export
    // loses its `this`, which the r3 calling convention supplies.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    surrender.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmSurrender::OFFSET_VPTR, crate::platform::rel(VTABLE));
    // unknown: 0x80069020 constructs the resource/accessor block at +0x188.
    abi_call1!(D_HEAP_ALLOCATOR_CT, surrender.heap_allocator_addr());
    surrender.set_unk_1a4(0);
    abi_call1!(MDL_CT, surrender.model_addr());
    // unknown: 0x802DC9A0 builds a two-slot callback table (`0x38`-byte nodes)
    // from the animation-start and animation-update callbacks.
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    actor
}


/// Starts the `cobSurrender` prop: loads the model, snapshots the position and
/// seeds the respawn timer.
///
/// # Original
/// - Ghidra: `FUN_807a14e0` at `0x807a14e0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a14e0_FUN_807a14e0.c`
///
/// # Arguments
/// * `actor` - live `cobSurrender` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls the model loader [`da_wm_surrender_create_model`], copies the three position words to
/// `+0x128..+0x130`, stores `100.0f` at `+0x134`, calls [`da_wm_surrender_calc_model`] and
/// starts animation slot `+0x1A8` with `0x8016A2A0(..., -1, 0x81)`.
///
/// # Safety
/// `actor` must be the object built by [`da_wm_surrender_ctor`].
///
/// # Confidence
/// high - the timer constant at `0x807D02E0` is `0x42C80000` = 100.0f in the
/// REL bytes, and every offset is literal.
pub unsafe fn start_surrender_prop_807a14e0(actor: usize) -> u32 {
    let surrender = DaWmSurrender::at(actor);
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    // observed: the C calls `FUN_807a1610()` with no argument list; r3 still
    // holds the actor at that point.
    crate::platform::in_frame(crate::platform::rel(0x807A_1610u32), || da_wm_surrender_create_model(actor));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(0x42C8_0000));
    crate::platform::in_frame(crate::platform::rel(0x807A_17F0u32), || da_wm_surrender_calc_model(actor));
    abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, surrender.model_addr(), 0xFFFF_FFFF, 0x81);
    1
}

/// Loads `g3d/model.brres` into the `cobSurrender` actor and binds the two
/// `cobSurrenderAppear` clips.
///
/// # Original
/// - Ghidra: `FUN_807a1610` at `0x807a1610` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1610_FUN_807a1610.c`
///
/// # Arguments
/// * `actor` - live actor; resource block `+0x188`, BRRES handle `+0x1A4`,
///   animation object `+0x1A8`, clip slots `+0x1E8`/`+0x220`, direction byte
///   `+0x258`, appearance byte `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the resource block, loads the BRRES through `0x800DF180`, resolves
/// the model with `0x80239E30`, creates the animation object, fills both
/// `0x38`-byte clip slots (each clip start callback at `+0x21C` of its slot is
/// initialised from `0x807D02D8`/`0x807D02DC`), then selects the appear or
/// flap slot by [`check_surrender_state_807a18a0`]. Clears `+0x124` when `0x800FD800` reports 4.
///
/// # Safety
/// `actor` must be live, the resource system must be initialised, and the
/// relocated pointer table at `0x8081C148` must be readable.
///
/// # Confidence
/// medium - every string, offset and constant is literal; the roles of
/// `0x800FD8A0`/`0x800FD800` (player-state and variant queries) are
/// `// inferred:` from their use as guards, and `0x802DCD68` is a compiler
/// save fragment that only supplies `r3`.
pub unsafe fn da_wm_surrender_create_model(actor: usize) {
    let surrender = DaWmSurrender::at(actor);
    let body = DBaseActor::at(actor);
    // observed: 0x802DCD68 is a compiler save fragment that hands back r3;
    // the actor is therefore taken from the Rust parameter instead of calling
    // it.
    // unknown: 0x800690C0 builds the BRRES accessor, G_GAME_HEAP the arena.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        surrender.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
    );
    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    surrender.set_unk_1a4(abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            crate::platform::rel(STR_COBSURRENDER), // "cobSurrender"
            crate::platform::rel(STR_G3D_MODEL_BRRES), // "g3d/model.brres"
        ));
    // unknown: 0x80239E30 resolves one named model inside the BRRES.
    let model = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_COBSURRENDER));
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80169D90 constructs one model-part adapter (`0x20` = part
    // size, 1 = initially visible).
    abi_call6!(
        MDL_CREATE,
        surrender.model_addr(),
        model_word.as_mut_ptr() as u32,
        surrender.heap_allocator_addr(),
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, surrender.model_addr());

    for slot in 0..2 {
        // The relocated table at 0x8081C148 holds the two clip-name pointers
        // ("cobSurrenderFlap" at `0x8081C14C`, then the appear clip).
        let clip = abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            actor + 0x1A4,
            platform::read_u32(crate::platform::rel(TBL_8081C148) + slot * 4)
        );
        let mut model_word = crate::platform::GuestLocal::new( [model]);
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        // unknown: 0x801650D0 binds one clip to one animation slot.
        abi_call5!(
            ANM_CHR_CREATE,
            actor + 0x1E8 + slot * 0x38,
            model_word.as_mut_ptr() as u32,
            clip_word.as_mut_ptr() as u32,
            surrender.heap_allocator_addr(),
            0
        );
        // observed: 0x807D02D8 = 1, 0x807D02DC = 0 - the first slot starts
        // enabled, the second disabled.
        WmByteCell::at(actor + DaWmSurrender::OFFSET_UNK_21C + slot * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807D02D8) + slot * 4) as u8,
        );
        call_f32_u32(
            BANM_SET_RATE,
            0.0,
            (actor + 0x1E8 + slot * 0x38) as u32,
        );
    }

    if abi_call1!(0x800F_D8A0, actor) != 0 {
        if crate::platform::in_frame(crate::platform::rel(0x807A_18A0u32), || check_surrender_state_807a18a0(actor)) == 0 {
            call_f32_u32(BANM_SET_RATE, 1.0, (actor + 0x220) as u32);
            call_f32_u32(FANM_SET_FRAME, 0.0, (actor + 0x220) as u32);
            vmethod1(actor + 0x1A8, 0x18, (actor + 0x220) as u32);
            surrender.set_unk_258(0);
        } else {
            call_f32_u32(BANM_SET_RATE, 0.0, (actor + 0x1E8) as u32);
            call_f32_u32(FANM_SET_FRAME, 0.0, (actor + 0x1E8) as u32);
            vmethod1(actor + 0x1A8, 0x18, (actor + 0x1E8) as u32);
            surrender.set_unk_258(1);
        }
    }
    if abi_call1!(0x800F_D800, actor) == 4 {
        body.set_draw_enabled(false);
    }
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, surrender.heap_allocator_addr());
}

/// Rebuilds the actor's transform from its three position words and three
/// 16-bit angles, then hands it to the animation object.
///
/// # Original
/// - Ghidra: `FUN_807a17f0` at `0x807a17f0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a17f0_FUN_807a17f0.c`
///
/// # Arguments
/// * `actor` - live actor; angles `+0x100..+0x104`, matrix `+0x7C`, animation
///   object `+0x1A8`, sub-transform `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the matrix at `+0x7C` with `0x801C0BD0`, rebuilds it from the three
/// angle words, then applies it to the animation object (`0x8016A170`) and the
/// sub-transform (`0x8016A150`), and selects index `0` (`0x8016A1A0`).
///
/// # Safety
/// `actor` must be live for the `+0x7C..+0x1A8` block.
///
/// # Confidence
/// medium - the offsets and the three-angle call shape are literal; the role
/// of `0x8016A170`/`0x8016A150`/`0x8016A1A0` is `// inferred:` from the
/// matrix they receive. The three position words loaded into the C locals
/// `local_14`/`local_10`/`local_c` are never read and are omitted.
pub unsafe fn da_wm_surrender_calc_model(actor: usize) {
    let surrender = DaWmSurrender::at(actor);
    let body = DBaseActor::at(actor);
    // unknown: 0x801C0BD0 resets a transform, 0x8016EF50 builds one from three
    // 16-bit angles.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );
    let mut angle_x = crate::platform::GuestLocal::new( [(body.angle().x() as u16), 0]);
    let mut angle_y = crate::platform::GuestLocal::new( [(body.angle().y() as u16), 0]);
    let mut angle_z = crate::platform::GuestLocal::new( [(body.angle().z() as u16), 0]);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, surrender.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, surrender.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, surrender.model_addr(), 0);
}

/// Reports whether the actor is in one of the "surrendering" player states.
///
/// # Original
/// - Ghidra: `FUN_807a18a0` at `0x807a18a0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a18a0_FUN_807a18a0.c`
///
/// # Arguments
/// * `actor` - the actor to query.
///
/// # Returns
/// `1` when the actor is a live player in state `2` that is not in the special
/// sub-state, or when the second query pair matches; `0` otherwise.
///
/// # Side effects
/// Calls the six `0x800FD840`/`0x800FD820`/`0x800FD860`/
/// `0x800FD8E0`/`0x800FD960` queries; writes nothing.
///
/// # Safety
/// `actor` must be a live actor accepted by those queries.
///
/// # Confidence
/// medium - the control flow and constants are literal; the six callees are
/// only known by address, so their individual roles are `// unknown:`.
pub unsafe fn check_surrender_state_807a18a0(actor: usize) -> u32 {
    let mut result = 0;
    if abi_call1!(0x800F_D840, actor) != 0
        && abi_call1!(0x800F_D820, actor) == 2
        && abi_call1!(0x800F_D860, actor) == 0
    {
        result = 1;
    }
    if abi_call1!(0x800F_D8E0, actor) != 0 && abi_call1!(0x800F_D960, actor) == 0 {
        result = 1;
    }
    result
}

/// Plays the appear clip and its pickup effect once the actor is flagged.
///
/// # Original
/// - Ghidra: `FUN_807a1a90` at `0x807a1a90` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1a90_FUN_807a1a90.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x258`, model handle `+0x1A4`,
///   animation object `+0x1A8`, clip slot `+0x1E8`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns immediately when `+0x258` is zero. Otherwise binds the
/// `cobSurrenderAppear` clip, plays it at `5.0f` / `1.0f`, and asks
/// `0x80105240` to spawn effect `0x23` at the actor position.
///
/// # Safety
/// `actor` must be the object built by [`da_wm_surrender_ctor`].
///
/// # Confidence
/// medium - the constants and offsets are literal; the clip-name table at
/// `0x8081C148` is relocated at load time and `0x8042A27C` is an unnamed
/// main.dol effect manager (`// unknown:`).
pub unsafe fn play_appear_clip_807a1a90(actor: usize) {
    let surrender = DaWmSurrender::at(actor);
    let body = DBaseActor::at(actor);
    if surrender.unk_258() == 0 {
        return;
    }
    let clip = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x1A4,
        platform::read_u32(crate::platform::rel(0x8081_C148))
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        ANM_CHR_SET_ANM,
        actor + 0x1E8,
        surrender.model_addr(),
        clip_word.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        5.0,
        surrender.model_addr(),
        (actor + 0x1E8) as u32,
    );
    call_f32_u32(BANM_SET_RATE, 1.0, (actor + 0x1E8) as u32);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        0x23,
        body.pos().addr,
        1
    );
}

/// Plays the flap clip and the `flag02` effect, then clears the appear flag.
///
/// # Original
/// - Ghidra: `FUN_807a1b30` at `0x807a1b30` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1b30_FUN_807a1b30.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x258`, model handle `+0x1A4`,
///   animation object `+0x1A8`, clip slots `+0x1E8`/`+0x220`, flag `+0x139`.
/// * `variant` - the attack id compared with `0xD`.
///
/// # Returns
/// `1` when the actor is not flagged, or when the flap clip was played;
/// `0` when `0x80169020` reports the animation slot is still busy.
///
/// # Side effects
/// Binds and plays the `cobSurrenderFlap` clip at `5.0f` / `1.0f`, sets
/// `+0x139`, clears `+0x258`, and spawns sound `0x27` (`variant == 0xD`) or
/// `0x28` otherwise with the `flag02` argument string.
///
/// # Safety
/// `actor` must be the object built by [`da_wm_surrender_ctor`].
///
/// # Confidence
/// high - every offset, sound id and branch is literal; only the sound
/// manager at `0x8042A26C` is left `// unknown:`.
pub unsafe fn play_flap_clip_807a1b30(actor: usize, variant: u32) -> u32 {
    let surrender = DaWmSurrender::at(actor);
    let demo = DWmDemoActor::at(actor);
    if surrender.unk_258() == 0 {
        return 1;
    }
    if abi_call1!(FANM_IS_STOP, actor + 0x1E8) == 0 {
        return 0;
    }
    let clip = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x1A4,
        platform::read_u32(crate::platform::rel(0x8081_C14C))
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        ANM_CHR_SET_ANM,
        actor + 0x220,
        surrender.model_addr(),
        clip_word.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        5.0,
        surrender.model_addr(),
        (actor + 0x220) as u32,
    );
    call_f32_u32(BANM_SET_RATE, 1.0, (actor + 0x220) as u32);
    demo.set_unk_139(1);
    surrender.set_unk_258(0);
    // unknown: 0x80103310 posts one sound event through 0x8042A26C.
    let sound = if variant == 0xD { 0x27 } else { 0x28 };
    abi_call6!(
        0x8010_3310,
        platform::read_u32(0x8042_A26C),
        sound,
        surrender.model_addr(),
        crate::platform::rel(STR_FLAG02), // "flag02"
        0,
        0
    );
    1
}
