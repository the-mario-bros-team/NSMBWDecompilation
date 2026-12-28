//! `daWmBoard_c`: the signboard on the world map (`cobBoard` model), 7
//! functions.
//!
//! Start at [`da_wm_board_ctor`] (the constructor). The fields are typed by the
//! [`DaWmBoard`] view of guest memory (`layouts/worldmap/daWmBoard_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmBoardCreateModelNode;
use crate::game::layouts::RecUpdateBoardFrameDescriptor;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::Rec8075c550Target;
use crate::game::layouts::Rec8075c550Slots;
use crate::game::layouts::{DBaseActor, DCsSeqMng, DWmDemoActor, DaWmBoard, FBase, RecDaWmBoardCreateModelBoard, Ret80100530, WmBoardUnk1ac, WmBoardUnk1b8, WmBoardUnk1ec};
use super::engine::*;

/// `"cobBoard"`
const STR_COBBOARD: usize = 0x8081_4650;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_4640;
/// `"group%d"`
const STR_GROUPN: usize = 0x8081_4660;


/// Initialises the shared `0x8075C2xx` course-object base.
///
/// The same constructor skeleton as [`da_wm_kinoko_base_ctor`] with a different class
/// vtable and a shifted instance layout: the resource block sits at `+0x18C`,
/// the first managed array at `+0x1AC` and the second at `+0x1C4`, and the
/// interface word at `+0x1B8` is written twice (`0x803295D8` then
/// `0x80329578`) with the array field `+0x1BC`/`+0x1C0`/`+0x1E0` cleared
/// between the two constructor calls.
///
/// # Original
/// - Ghidra: `FUN_8075c320` at `0x8075C320` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c320_FUN_8075c320.c`
/// - Raw words: `bl 0x800F5FD0`; `li r0,-1` + `stw r0,0x184(r30)`;
///   `lis/addi 0x80814668` + `stw r4,0x60(r30)`; `bl 0x80069020(+0x18C)`;
///   `stw r31,0x1A8`; `bl 0x8016A2F0(+0x1AC)`; `stw 0,0x1BC`;
///   `lis/addi 0x803295D8` + `stw 0x1B8`; `stw 0,0x1C0`;
///   `bl 0x8016A5E0(+0x1C4)`; `stw 0,0x1E0`;
///   `lis/addi 0x80329578` + `stw 0x1B8`; `mr r3,r30`.
///
/// # Arguments
/// * `this` - writable storage for the new object.
///
/// # Returns
/// `this`, from the trailing `mr r3,r30`.
///
/// # Side effects
/// Runs the `0x800F5FD0` base constructor, installs vtable `0x8081_4668`,
/// initialises the resource block `+0x18C` and the two arrays `+0x1AC` /
/// `+0x1C4`, and writes the `+0x184` handle, the `+0x1A8` word and the
/// `+0x1B8` interface vtable.
///
/// # Safety
/// `this` must be writable storage for the whole object.
///
/// # Confidence
/// high - every constructor call, vtable word and displacement is literal, and
/// the shape is byte-for-byte the sibling [`da_wm_kinoko_base_ctor`] shifted by `+4`.
pub unsafe fn da_wm_board_ctor(this: usize) -> usize {
    let board = DaWmBoard::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    board.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(this + DaWmBoard::OFFSET_VPTR, crate::platform::rel(0x8081_4668));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x18C);
    board.set_unk_1a8(0);
    abi_call1!(SMDL_CT, this + 0x1AC);
    board.set_unk_1bc(0);
    board.set_unk_1b8(0x8032_95D8);
    board.set_unk_1c0(0);
    abi_call1!(M_ALLOCATOR_CT, this + 0x1C4);
    board.set_unk_1e0(0);
    board.set_unk_1b8(0x8032_9578);
    this
}


// ---------------------------------------------------------------------------
// `bubble`/`character_SV` tail, `cobCannon` and `cobCastle`,
// `0x8075C930..0x8075F1C0`.
//
// Three related actor families share the base-actor layout used by this pass:
// `+0x04` is the packed flags word (low byte = player index, bits 16..31 = the
// variant or kind), `+0x60` the class vtable, `+0x7C` the NW4R transform
// matrix, `+0xAC`/`+0xB0`/`+0xB4` the position, `+0xDC`/`+0xE0`/`+0xE4` the
// scale, `+0x100`/`+0x102`/`+0x104` the three rotation angles and
// `+0x128`/`+0x12C`/`+0x130`/`+0x134` the previous position plus a fourth word.
//
// The first family is the `character_SV` model owner whose `bubble` /
// `bubble_tail` panes [`da_wm_bubble_create_model`] loads: three 0x40-byte surface blocks at
// `+0x1AC` (`0x224` render pass), three 0x38-byte material blocks at `+0x26C`,
// three 0x2C-byte animation blocks at `+0x314` and a ten-slot 0x7C-byte bubble
// ring at `+0x3B8` whose index lives at `+0x890`. `+0x398` is its state word,
// `+0x39C` a countdown, `+0x3A0..+0x3A8` the spawn anchor, `+0x3AC` the
// "inside the player box" byte and `+0x3B4` a 0x40-byte effect record
// (vtable `0x80814A34`).
//
// The `cobCannon` object (`0x8075E900..0x8075EBF0`, vtable `0x80814B58`) owns a
// single model node at `+0x1A4`. The `cobCastle` object
// (`0x8075EDE0..0x8075F1C0`, vtable `0x80814CA8`) owns the
// `g3d/model.brres` container at `+0x1A8`, its model at `+0x1AC` and four
// 0x38-byte `cobCastleOpen` door slots at `+0x1B8`.
//
// `FUN_8075D5C0`, the per-record draw body of the bubble ring, is not
// translated: its export is a quantised-load (GQR / paired-single) artefact.
// ---------------------------------------------------------------------------

/// Rebuilds the transform of the first bubble surface and re-binds its scale.
///
/// # Original
/// - Ghidra: `FUN_8075c930` at `0x8075c930` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c930_FUN_8075c930.c`
///
/// # Arguments
/// * `actor` - the bubble actor; position at `+0xAC`, angles at `+0x100`,
///   matrix at `+0x7C`, surface at `+0x1AC`, scale at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, applies the three u16 angles with
/// `0x8016EF50`, then binds the matrix and the scale onto node `+0x1AC`
/// (`0x8016A170`, `0x8016A150`, `0x8016A1A0`).
///
/// # Safety
/// `actor` must be live and its node at `+0x1AC` must have been constructed by
/// [`da_wm_bubble_ctor`].
///
/// # Confidence
/// high - the three position loads, the three angle loads and all four calls
/// are literal.
pub unsafe fn da_wm_board_calc_model(actor: usize) {
    let body = DBaseActor::at(actor);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
    let mut angle_x = crate::platform::GuestLocal::new( [(body.angle().x() as u16)]);
    let mut angle_y = crate::platform::GuestLocal::new( [(body.angle().y() as u16)]);
    let mut angle_z = crate::platform::GuestLocal::new( [(body.angle().z() as u16)]);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        angle_x.as_mut_ptr(),
        angle_y.as_mut_ptr(),
        angle_z.as_mut_ptr()
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, actor + 0x1AC, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, actor + 0x1AC, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, actor + 0x1AC, 0);
}

/// Resets the scale and the effect record for the bubble actor's player.
///
/// # Original
/// - Ghidra: `FUN_8075c9e0` at `0x8075c9e0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c9e0_FUN_8075c9e0.c`
///
/// # Arguments
/// * `actor` - the bubble actor; flags at `+0x04`, busy byte at `+0x124`,
///   scale at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800FC470(flags & 0xF)` reports a live player, clears `+0x124`;
/// copies the word at `0x807CEC34` into all three scale components; then calls
/// [`set_unk_1e8_8075ca40`].
///
/// # Safety
/// `actor` must be live; the player table consulted by `0x800FC470` must be
/// initialised.
///
/// # Confidence
/// high - the mask, the guard and the three identical stores are literal; only
/// the role of `0x800FC470` is inferred from the argument shape.
pub unsafe fn reset_board_scale_and_state_8075c9e0(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if abi_call1!(D_WM_LIB_IS_SPECIAL_WORLD_COURSE_OPEN, fbase.params() & 0xF) != 0 {
        body.set_draw_enabled(false);
    }
    // observed: the C reloads `DAT_807cec34` for the first store; the same word
    // is copied to all three components.
    let scale = platform::read_u32(crate::platform::rel(0x807C_EC34));
    body.scale().set_x(f32::from_bits(scale));
    body.scale().set_y(f32::from_bits(scale));
    body.scale().set_z(f32::from_bits(scale));
    set_unk_1e8_8075ca40(actor);
}

/// Clears the node handle at `+0x1E8`.
///
/// # Original
/// - Ghidra: `FUN_8075ca40` at `0x8075ca40` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ca40_FUN_8075ca40.c`
///
/// # Arguments
/// * `actor` - the bubble actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x1E8`.
///
/// # Safety
/// `actor` must be a valid, writable object.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn set_unk_1e8_8075ca40(actor: usize) {
    let board = DaWmBoard::at(actor);
    board.set_unk_1e8(0);
}

/// Loads the `cobBoard` model and attaches its eight `group1..group8` nodes.
///
/// Creates the per-actor allocator, loads `g3d/model.brres` member `cobBoard`,
/// casts the model to `nw4r::g3d::ScnMdl` against the RTTI record `0x802F8FF0`,
/// applies the model option `(0x30001, 0)`, binds the `cobBoard` texture-SRT
/// animation and then walks the eight nodes, marking `group<params & 0xF + 1>`
/// as the active one.
///
/// # Original
/// - Ghidra: `FUN_8075c6f0` at `0x8075C6F0` (576 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c6f0_FUN_8075c6f0.c`
///
/// # Arguments
/// * `board` - the board object; allocator `+0x18C`, model data `+0x1A8`,
///   model holder `+0x1AC`, `ScnMdl` pointer `+0x1B0`, animation `+0x1B8`,
///   parameter word `+0x04` (low nibble selects the active group).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates and destroys the allocator, loads one archive member, writes the
/// model data word and the animation holder, and calls `0x8000D660` eight times.
///
/// # Safety
/// `+0x1B0` may be null; the shipped model always casts to `ScnMdl`, but the
/// binary still calls slot `+0x20` through the null result when it does not.
/// `G_RES_MNG` must hold a live archive table.
///
/// # Confidence
/// medium - all 144 words decode and every string/float/type record is read;
/// medium because `0x8000D660`'s selector consumer stays opaque and the
/// null-cast path is a documented quirk.
pub unsafe fn da_wm_board_create_model(board: usize) {
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        board + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = platform::read_u32(G_RES_MNG);
    RecDaWmBoardCreateModelBoard::at(board).set_unk_1a8(abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_COBBOARD), crate::platform::rel(STR_G3D_MODEL_BRRES)));

    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, board + 0x1A8, crate::platform::rel(STR_COBBOARD)));
    // observed 0x8075C75C/0x8075C76C: the call gets its own copy (`r1+0xC`).
    let mut create_model = crate::platform::GuestLocal::new( *model);
    abi_call6!(
        SMDL_CREATE,
        board + 0x1AC,
        (create_model.as_mut_ptr() as *mut u32) as u32,
        board + 0x18C,
        0x40,
        1,
        0
    );

    // Dynamic cast to `nw4r::g3d::ScnMdl`: a non-zero vtable `+8` result means
    // "this object is a ScnMdl". `0x802F8FF0` is its RTTI record.
    let candidate = RecDaWmBoardCreateModelBoard::at(board).unk_1b0() as usize;
    let mut scn = 0usize;
    if candidate != 0 {
        let mut type_info = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0u32);
        if vmethod1(candidate, 8, (type_info.as_mut_ptr() as *mut u32) as u32) != 0 {
            scn = candidate;
        }
    }
    // observed: the binary does not test `scn` here; a failed cast calls
    // through the null pointer at `0x8075C82C`. The shipped model is a ScnMdl.
    vmethod2(scn, 0x20, 0x30001, 0);

    let mut tex = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        board + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_4638))
    ));
    let mut model_copy = crate::platform::GuestLocal::new( *model);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        board + 0x1B8,
        (model_copy.as_mut_ptr() as *mut u32) as u32,
        (tex.as_mut_ptr() as *mut u32) as u32,
        board + 0x18C,
        0,
        1
    );
    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, board + 0x1B8, 0, 0);
    call_f32_u32x2(
        ANM_TEX_SRT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EC30)),
        (board + 0x1B8) as u32,
        0,
    );
    call_f32_u32x2(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EC30)),
        (board + 0x1B8) as u32,
        0,
    );
    vmethod1(board + 0x1AC, 0x18, (board + 0x1B8) as u32);

    let mut name = crate::platform::GuestLocal::new( [0u8; 10]);
    for i in 0..8usize {
        abi_call4!(
            SNPRINTF,
            name.as_mut_ptr() as u32,
            10,
            crate::platform::rel(STR_GROUPN),
            (i + 1) as u32
        );
        let node = abi_call2!(RES_MDL_GET_RES_NODE, (model.as_mut_ptr() as *mut u32) as u32, name.as_ptr() as u32);
        if node != 0 {
            let value = RecDaWmBoardCreateModelNode::at(node as usize).unk_c();
            // observed 0x8075C8A8: the parameter word is loaded again each pass.
            let active = RecDaWmBoardCreateModelBoard::at(board).unk_4() & 0xF;
            if i as u32 == active {
                abi_call3!(D3D_SET_NODE_VISIBILITY, board + 0x1AC, value, 1);
            } else {
                abi_call3!(D3D_SET_NODE_VISIBILITY, board + 0x1AC, value, 0);
            }
        }
    }

    abi_call1!(0x800F_2A20, board + 0x1AC);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, board + 0x18C);
}

/// Per-frame body of the `cobKoopaShip` actor built around the `cob` base.
///
/// Ticks the node at `+0x1EC` through virtual `+0xC`; when that node reports
/// "finished" at `+0xC` it detaches `+0x1B8`, releases the node and rebinds
/// `+0x1B8`. It then asks the player manager `0x8042A1AC` whether the current
/// player is `-1` (`0x807A7F80`): if so the interface descriptor
/// `0x807C_EC20 + *(this + 0x1E8) * 12` is dispatched, otherwise the class
/// callback `+0x60` slot `0x60` runs with the player and its character byte.
/// The scene object named `cobKoopaShip` (pointer at `0x808145E8`) then receives
/// the actor position through `0x801006E0`; the two subsystems at `+0x1AC` and
/// `+0x1B8` are ticked (slots `+0x1C` and `+0x14`), and the transform rebuild
/// [`da_wm_board_calc_model`] finishes the frame.
///
/// # Original
/// - Ghidra: `FUN_8075c550` at `0x8075C550` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c550_FUN_8075c550.c`
///
/// # Arguments
/// * `this` - the ship actor; node `+0x1EC`, surface `+0x1AC`, effect node
///   `+0x1B8`, class vtable `+0x60`, descriptor index `+0x1E8`, position
///   `+0xAC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// The node tick and teardown, one player query and class dispatch, the scene
/// position write, two subsystem ticks and the transform rebuild.
///
/// # Safety
/// `this` must be live, `+0x1EC`/`+0x1AC`/`+0x1B8` must hold live objects and
/// the player manager plus scene pointer must be initialised.
///
/// # Confidence
/// high - every call, slot, mask and offset is literal. At `0x8075C5F8..0x8075C604`
/// `lis r4,0x807D` / `addi r4,r4,-0x13E0` gives `0x807C_EC20`, `mulli r0,r0,12`
/// on `*(this + 0x1E8)` and `add r12,r4,r0` build the descriptor address, and
/// `mr r3,r30` leaves `this` in `r3`; the dispatch below reproduces the shipped
/// `0x802D_CBFC` word for word (see the note in
/// `docs/COVERAGE_WAVE201_LANEF.md`).
pub unsafe fn update_board_frame_8075c550(this: usize) -> u32 {
    let board = DaWmBoard::at(this);
    let body = DBaseActor::at(this);
    let node = board.unk_1ec() as usize;
    let node_obj = WmBoardUnk1ec::at(node);
    abi_call1!(
        WmWordCell::at(platform::read_u32(node) as usize + 0xC).value() as usize,
        node
    );
    if node_obj.unk_c() != 0 {
        // observed: each call's f1 result is the next call's f1 (frame count,
        // then the scaled frame the holder is set to).
        let count = crate::platform::guest_fn!(0x8016_7B80usize, fn(u32, u32) -> f32)((this + 0x1B8) as u32, 0);
        let frame = crate::platform::guest_fn!(0x8010_2DB0usize, fn(u32, f32) -> f32)(node as u32, count);
        crate::platform::guest_fn!(0x8016_7B40usize, fn(u32, u32, f32))((this + 0x1B8) as u32, 0, frame);
    }

    let players = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(players);
    if abi_call1!(crate::platform::rel(0x807A_7F80), players) == 0 {
        // observed: `r12 = 0x807C_EC20 + *(this + 0x1E8) * 12`, `r3 = this`.
        // Each record is `{self_adjust, index, table}`; the shipped dispatcher
        // adds `self_adjust` to `r3`, then for a non-negative index loads the
        // vtable pointer at `target + table` and the slot at `slot + index`.
        // A negative index is used verbatim as a literal function address
        // (record 0 is `{0, -1, 0x8075_CA50}`, a `blr` stub).
        let descriptor = crate::platform::rel(0x807C_EC20) + board.unk_1e8() as usize * 12;
        let target = this.wrapping_add(platform::read_u32(descriptor) as usize);
        let index = RecUpdateBoardFrameDescriptor::at(descriptor).unk_4() as i32;
        let table = RecUpdateBoardFrameDescriptor::at(descriptor).unk_8() as usize;
        let function = if index < 0 {
            table
        } else {
            let slots = WmWordCell::at(target + Rec8075c550Target::OFFSET_UNK_0 + table).value() as usize;
            WmWordCell::at(slots + Rec8075c550Slots::OFFSET_UNK_0 + index as usize).value() as usize
        };
        abi_call1!(function, target as u32);
    } else {
        let current = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, players);
        let dispatch = platform::read_u32(
            platform::read_u32(this + DaWmBoard::OFFSET_VPTR) as usize + 0x60,
        ) as usize;
        abi_call3!(
            dispatch,
            this,
            current,
            seq_mng.unk_164() as u32
        );
    }

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let found = abi_call3!(
        0x8010_0530,
        scene as u32,
        platform::read_u32(crate::platform::rel(0x8081_45E8)),
        0
    ) as usize;
    let found_obj = Ret80100530::at(found);
    if found != 0 {
        let offset = found_obj.unk_8();
        let position = if offset == 0 {
            0
        } else {
            (found as isize + offset as isize) as usize
        };
        abi_call3!(DA_WM_MAP_GET_NODE_POS, scene as u32, position as u32, body.pos().addr);
    }

    let surface = board.unk_1ac() as usize;
    let surface_obj = WmBoardUnk1ac::at(surface);
    abi_call1!(surface_obj.unk_1c() as usize, this + 0x1AC);
    let effect = board.unk_1b8() as usize;
    let effect_obj = WmBoardUnk1b8::at(effect);
    abi_call1!(effect_obj.unk_14() as usize, this + 0x1B8);

    crate::platform::in_frame(crate::platform::rel(0x8075_C930u32), || da_wm_board_calc_model(this));
    1
}

/// Scene destructor for the `0x80814668` class: releases the `+0x1EC` member,
/// tears down the four interface blocks and optionally frees the object.
///
/// # Original
/// - Ghidra: `FUN_8075c3b0` at `0x8075C3B0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c3b0_FUN_8075c3b0.c`
///
/// # Arguments
/// * `this` - object to destroy (`0` is accepted and returned).
/// * `free` - when positive, the object is released with `0x80162920`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Stores vtable `0x80814668` at `+0x60`, calls slot `+0x08` of the `+0x1EC`
/// member's vtable with `1`, then `0x801676A0(+0x1B8)`, `0x8016A340(+0x1AC)`,
/// `0x80069060(+0x18C)`, `0x8016A340(+0x158)`, `0x8016A780(+0x13C)` and
/// `0x800F2770(this, 0)`, all with `-1` where the export shows it.
///
/// # Safety
/// `this` must be a constructed member of the class when non-zero.
///
/// # Confidence
/// high - the vtable word, the `+0x1EC` indirect call and every offset are
/// literal. The nested `if (param_1 != 0)` around the last three calls is a
/// duplicated null test of the already-checked `this`, so it is not repeated.
pub unsafe fn da_wm_board_dtor(this: usize, free: i32) -> usize {
    let board = DaWmBoard::at(this);
    let demo = DWmDemoActor::at(this);
    if this != 0 {
        let member = board.unk_1ec() as usize;
        platform::write_u32(this + DaWmBoard::OFFSET_VPTR, crate::platform::rel(0x8081_4668));
        if member != 0 {
            let vtable = platform::read_u32(member) as usize;
            abi_call2!(platform::read_u32(vtable + 8) as usize, member, 1);
        }
        abi_call2!(ANM_TEX_SRT_DT, this + 0x1B8, 0xFFFF_FFFF);
        abi_call2!(SMDL_DT, this + 0x1AC, 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, this + 0x18C, 0xFFFF_FFFF);
        abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
        abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
        abi_call2!(D_WM_ACTOR_DT, this, 0);
        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}
