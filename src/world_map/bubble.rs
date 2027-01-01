//! `daWmBubble_c`: the floating bubble of the world map with its ring of small
//! bubbles, 17 functions.
//!
//! Start at [`start_bubble_actor_8075cef0`] (it starts the actor and loads its model). The
//! fields are typed by the [`DaWmBubble`] view of guest memory
//! (`layouts/worldmap/daWmBubble_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmBubbleCalcModelBase;
use crate::game::layouts::RecRebuildBubblePositionBase;
use crate::game::layouts::RecStartBubbleJumpLegRecord;
use crate::game::layouts::RecStartBubbleReleaseJumpBase;
use crate::game::layouts::RecDaWmBubbleCalcModelData;
use crate::game::layouts::RecTestActorInBoxBoxPtr;
use crate::game::layouts::WmBubbleUnk3b4;
use crate::game::layouts::Rec8075e530Base;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::{DBaseActor, DWmActor, DWmDemoActor, DaWmBubble, DaWmPlayer, FBase, Rec8075ccb0Slot, Rec8075cef0Record, Rec8075e430Record, Rec8075e430Slot, Ret802B9210};
use super::engine::*;

/// Data table at `0x8081_49BC`, indexed by `da_wm_bubble_create_model`.
const TBL_808149BC: usize = 0x8081_49BC;

/// Data table at `0x8081_49C8`, indexed by `da_wm_bubble_create_model`.
const TBL_808149C8: usize = 0x8081_49C8;

/// Data table at `0x8081_49D4`, indexed by `da_wm_bubble_create_model`.
const TBL_808149D4: usize = 0x8081_49D4;

/// `"bubble"`
const STR_BUBBLE: usize = 0x8081_49F4;
/// `"g3d/bubble.brres"`
const STR_G3D_BUBBLE_BRRES: usize = 0x8081_49E0;
/// `"bubble_tail"`
const STR_BUBBLE_TAIL: usize = 0x8081_49FC;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_4A08;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_4A18;
/// `"?fff"`
const STR_FFF: usize = 0x8081_47DC;
/// `daWmBubble_c`'s vtable.
const VTABLE: u32 = 0x8081_4A40;


/// Constructs the `character_SV` bubble actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, installs vtable `0x80814A40`
/// and the `+0x188` interface block (vtable `0x80814AB0`, self-pointer at
/// `+0x18C`), then creates four inline arrays with `0x802DC9A0`: three
/// 0x40-byte surface blocks at `+0x1AC`, three 0x38-byte material blocks at
/// `+0x26C`, three 0x2C-byte animation blocks at `+0x314` and ten 0x7C-byte
/// bubble records at `+0x3B8`.
///
/// # Original
/// - Ghidra: `FUN_8075cb90` at `0x8075cb90` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075cb90_FUN_8075cb90.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole actor.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Writes both vtables, runs `0x80069020` on the render block at `+0x190`, the
/// four array constructions and the state byte `+0x3AC = 0`.
///
/// # Safety
/// `actor` must point to at least `0x8A0` writable bytes and the render/scene
/// globals used by the base constructor must be initialised.
///
/// # Confidence
/// high - every vtable, stride and element count is literal; the `0x80169CD0`
/// / `0x806F0060` / `0x806F3010` callbacks are recorded by address only.
pub unsafe fn da_wm_bubble_ctor(actor: usize) -> usize {
    let bubble = DaWmBubble::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmBubble::OFFSET_VPTR, crate::platform::rel(VTABLE));
    bubble.set_unk_188(crate::platform::rel(0x8081_4AB0));
    bubble.set_unk_18c(actor as u32);
    abi_call1!(D_HEAP_ALLOCATOR_CT, bubble.heap_allocator_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1AC,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x26C,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x314,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        3
    );
    bubble.set_unk_3ac(0);
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x3B8,
        crate::platform::rel(0x8075_CCB0u32),
        crate::platform::rel(0x8075_CD20u32),
        0x7C,
        10
    );
    actor
}


/// Constructs one 0x7C-byte bubble-ring record.
///
/// # Original
/// - Ghidra: `FUN_8075ccb0` at `0x8075ccb0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ccb0_FUN_8075ccb0.c`
///
/// # Arguments
/// * `slot` - the record; sub-object at `+0x10`, vtable word at `+0x50`.
///
/// # Returns
/// `slot`, matching the C.
///
/// # Side effects
/// Runs `0x80169CD0(+0x10)`, installs `0x803295D8` at `+0x50`, clears
/// `+0x54`/`+0x58`/`+0x78`, runs `0x8016A5E0(+0x5C)` and finally overwrites
/// `+0x50` with `0x80329578`.
///
/// # Safety
/// `slot` must hold at least 0x7C writable bytes.
///
/// # Confidence
/// high - the two vtable words and the sub-object calls are literal.
pub unsafe fn construct_bubble_ring_record_8075ccb0(slot: usize) -> usize {
    abi_call1!(MDL_CT, slot + 0x10);
    Rec8075ccb0Slot::at(slot).set_unk_50(0x8032_95D8);
    Rec8075ccb0Slot::at(slot).set_unk_54(0);
    Rec8075ccb0Slot::at(slot).set_unk_58(0);
    abi_call1!(M_ALLOCATOR_CT, slot + 0x5C);
    Rec8075ccb0Slot::at(slot).set_unk_78(0);
    // observed: the C sets the vtable word a second time, so the final value is
    // 0x80329578 rather than 0x803295D8.
    Rec8075ccb0Slot::at(slot).set_unk_50(0x8032_9578);
    slot
}

/// Destroys one bubble-ring record.
///
/// # Original
/// - Ghidra: `FUN_8075cd20` at `0x8075cd20` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075cd20_FUN_8075cd20.c`
///
/// # Arguments
/// * `slot` - the record, or null.
/// * `free_flag` - when positive, the record itself is released with
///   `0x802B9280`.
///
/// # Returns
/// `slot`, matching the C.
///
/// # Side effects
/// Releases the sub-objects at `+0x50` and `+0x10` with `-1`, then optionally
/// frees the record.
///
/// # Safety
/// A non-null `slot` must be a record previously built by [`construct_bubble_ring_record_8075ccb0`].
///
/// # Confidence
/// high - the null guard, both releases and the flag test are literal.
pub unsafe fn destroy_bubble_ring_record_8075cd20(slot: usize, free_flag: i32) -> usize {
    if slot != 0 {
        abi_call2!(ANM_TEX_SRT_DT, slot + 0x50, 0xFFFF_FFFF);
        abi_call2!(MDL_DT, slot + 0x10, 0xFFFF_FFFF);
        if free_flag > 0 {
            abi_call1!(0x802B_9280, slot);
        }
    }
    slot
}

/// Starts the bubble actor: anchors it, loads its model and clears the ring.
///
/// # Original
/// - Ghidra: `FUN_8075cef0` at `0x8075cef0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075cef0_FUN_8075cef0.c`
///
/// # Arguments
/// * `actor` - the bubble actor built by [`da_wm_bubble_ctor`].
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Runs [`da_wm_bubble_create_model`] (the `bubble` model loader), copies the position into
/// the anchor at `+0x3A0` and the previous-position block at `+0x128`, runs
/// [`place_bubble_on_player_8075cff0`], allocates the 0x40-byte effect record at `+0x3B4`
/// (`0x802B9210`, vtable `0x80814A34`), attaches the interface to node
/// `+0x1AC`, runs `FUN_8075D5C0` by address and resets the three surface
/// blocks.
///
/// # Safety
/// `actor` must be fully constructed and the scene/effect manager
/// `G_RES_MNG` must be initialised.
///
/// # Confidence
/// medium - the allocation, the record fields and the loop are literal;
/// `FUN_8075D5C0` is a GQR-damaged export and is called by address only.
pub unsafe fn start_bubble_actor_8075cef0(actor: usize) -> u32 {
    let bubble = DaWmBubble::at(actor);
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8075_D300u32), || da_wm_bubble_create_model(actor));
    bubble.set_unk_3a0(body.pos().x());
    bubble.set_unk_3a4(body.pos().y());
    bubble.set_unk_3a8(body.pos().z());
    crate::platform::in_frame(crate::platform::rel(0x8075_CFF0u32), || place_bubble_on_player_8075cff0(actor));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EC48))));
    let record = abi_call1!(0x802B_9210, 0x40) as usize;
    let record_obj = Ret802B9210::at(record);
    if record != 0 {
        platform::write_u32(record, crate::platform::rel(0x8081_4A34));
        Rec8075cef0Record::at(record).set_unk_c(platform::read_u32(crate::platform::rel(0x807C_EC4C)));
        record_obj.set_unk_20(0);
        record_obj.set_unk_28(0);
    }
    bubble.set_unk_3b4(record as u32);
    // observed: the C publishes the interface word unconditionally, even when
    // the allocation above returned null.
    record_obj.set_unk_3c(crate::platform::rel(0x8081_47C4));
    abi_call2!(MDL_SET_CALLBACK, actor + 0x1AC, actor + 0x188);
    // unknown: 0x8075D5C0 is the draw body of the bubble ring; its export is a
    // quantised-load artefact, so it is called by address only.
    abi_call1!(crate::platform::rel(0x8075_D5C0), actor);
    for index in 0..3usize {
        abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, actor + 0x1AC + index * 0x40, 0, 0);
    }
    1
}

/// Places the bubble actor on its player and selects the spawn variant.
///
/// # Original
/// - Ghidra: `FUN_8075cff0` at `0x8075cff0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075cff0_FUN_8075cff0.c`
///
/// # Arguments
/// * `actor` - the bubble actor; flags at `+0x04`, scale at `+0xDC`,
///   position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x398` through [`set_unk_398_8075da00`], sets the scale from `0x8081479C`,
/// and for variants `1`/`2` republishes the flags word with the low byte from
/// `0x80832610`, copies the player position from `0x8042A1A0`, raises `+0xB0`
/// by `0x807CEC48` and, for variant `1`, shifts `+0xAC` by `0x807CEC50` in the
/// player's facing direction. Finishes with [`start_bubble_release_jump_8075da30`].
///
/// # Safety
/// `actor` must be live and `0x8042A1A0` must hold the current player actor.
///
/// # Confidence
/// high - the variant tests, the flag mask, both position writes and the facing
/// branch are literal.
pub unsafe fn place_bubble_on_player_8075cff0(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    set_unk_398_8075da00(actor);
    let scale = platform::read_u32(crate::platform::rel(0x8081_479C));
    body.scale().set_x(f32::from_bits(scale));
    body.scale().set_y(f32::from_bits(scale));
    body.scale().set_z(f32::from_bits(scale));
    let variant = fbase.params() >> 16;
    if variant == 2 || variant == 1 {
        let flags = platform::read_u32(crate::platform::rel(0x8083_2610)) | (variant << 16);
        fbase.set_params(flags);
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let demo = DWmDemoActor::at(player);
        let x = demo.unk_ac();
        let y = demo.unk_b0();
        body.pos().set_x(x);
        body.pos().set_y(y);
        body.pos().set_z(demo.unk_b4());
        body.pos().set_y(y + platform::read_f32(crate::platform::rel(0x807C_EC48)));
        if flags >> 16 == 1 {
            let side = platform::read_f32(crate::platform::rel(0x807C_EC50));
            if (demo.unk_102() as i16) < 1 {
                body.pos().set_x(x - side);
            } else {
                body.pos().set_x(x + side);
            }
        }
        crate::platform::in_frame(crate::platform::rel(0x8075_DA30u32), || start_bubble_release_jump_8075da30(actor));
    }
}

/// Loads the `bubble` / `bubble_tail` panes and the `character_SV` model.
///
/// # Original
/// - Ghidra: `FUN_8075d300` at `0x8075d300` (704 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075d300_FUN_8075d300.c`
/// - Removed: the modelled `_savegpr_20` prologue call (`0x802DCD58`) and the
///   `_restgpr_20` epilogue call (`0x802DCDA4`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the bubble actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the render block at `+0x190`, loads `g3d/bubble.brres` through
/// `0x800DF180`, then for each of three slots binds the pane named by
/// `0x808149BC[i]` into the 0x40-byte surface block at `+0x1AC`, creates the
/// clip from `0x8023A270` when `0x808149C8[i]` is non-null, and builds the
/// material from `0x8023A0B0` when `0x808149D4[i]` is non-zero. Then binds
/// `bubble_tail` into the ten 0x7C-byte records at `+0x3C8`, and finally loads
/// the `character_SV` model with `0x800F6710`.
///
/// # Safety
/// `actor` must be live, the resource manager at `G_RES_MNG` must be
/// initialised and the three name tables must be readable.
///
/// # Confidence
/// medium - the strides, counts, both string tables and the flag tests are
/// literal; the `0x8023A270`/`0x8023A0B0` overloads carry one and two arguments
/// respectively and their roles are inferred from the argument shapes.
pub unsafe fn da_wm_bubble_create_model(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        bubble.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_BUBBLE),
        crate::platform::rel(STR_G3D_BUBBLE_BRRES)
    )]);
    for index in 0..3usize {
        let surface = actor + 0x1AC + index * 0x40;
        let animation = actor + 0x314 + index * 0x2C;
        let material = actor + 0x26C + index * 0x38;
        let name = platform::read_u32(crate::platform::rel(TBL_808149BC) + index * 4);
        // observed: each call gets its own stack copy of a handle; the handle stays in a saved register.
        let model = abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, name);
        let mut pane = crate::platform::GuestLocal::new( model);
        abi_call6!(
            MDL_CREATE,
            surface,
            (pane.as_mut_ptr() as *mut u32) as u32,
            bubble.heap_allocator_addr(),
            0x224,
            1,
            0
        );
        abi_call1!(0x800F_2A30, surface);
        if platform::read_u32(crate::platform::rel(TBL_808149C8) + index * 4) != 0 {
            let handle = abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, archive.as_mut_ptr() as u32, platform::read_u32(crate::platform::rel(TBL_808149C8) + index * 4));
            let mut clip = crate::platform::GuestLocal::new( handle);
            let mut pair = crate::platform::GuestLocal::new( [model, handle]);
            abi_call6!(
                ANM_TEX_SRT_CREATE,
                animation,
                (pair.as_mut_ptr().add(0) as *mut u32) as u32,
                (clip.as_mut_ptr() as *mut u32) as u32,
                bubble.heap_allocator_addr(),
                0,
                1
            );
            let mut bound = crate::platform::GuestLocal::new( handle);
            abi_call5!(
                ANM_TEX_SRT_SET_ANM,
                animation,
                surface,
                (bound.as_mut_ptr() as *mut u32) as u32,
                0,
                0
            );
            call_f32_u32x2(
                ANM_TEX_SRT_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_EC88)),
                animation as u32,
                0
            );
            vmethod1(surface, 0x18, animation as u32);
        }
        if platform::read_u32(crate::platform::rel(TBL_808149D4) + index * 4) != 0 {
            let handle = abi_call2!(RES_FILE_GET_RES_ANM_CHR, archive.as_mut_ptr() as u32, platform::read_u32(crate::platform::rel(TBL_808149D4) + index * 4));
            let mut second = crate::platform::GuestLocal::new( handle);
            let mut pair = crate::platform::GuestLocal::new( [model, handle]);
            abi_call5!(
                ANM_CHR_CREATE,
                material,
                (pair.as_mut_ptr().add(0) as *mut u32) as u32,
                (second.as_mut_ptr() as *mut u32) as u32,
                bubble.heap_allocator_addr(),
                0
            );
            let mut bound = crate::platform::GuestLocal::new( handle);
            abi_call4!(
                ANM_CHR_SET_ANM,
                material,
                surface,
                (bound.as_mut_ptr() as *mut u32) as u32,
                0
            );
            call_f32_u32x2(
                MDL_SET_ANM,
                platform::read_f32(crate::platform::rel(0x807C_EC88)),
                surface as u32,
                material as u32,
            );
        }
    }
    let tail_name = crate::platform::rel(STR_BUBBLE_TAIL);
    for index in 0..10usize {
        let surface = actor + 0x3C8 + index * 0x7C;
        let animation = actor + 0x408 + index * 0x7C;
        let model = abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, tail_name);
        let mut pane = crate::platform::GuestLocal::new( model);
        abi_call6!(
            MDL_CREATE,
            surface,
            (pane.as_mut_ptr() as *mut u32) as u32,
            bubble.heap_allocator_addr(),
            0x224,
            1,
            0
        );
        abi_call1!(0x800F_2A30, surface);
        let handle = abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, archive.as_mut_ptr() as u32, tail_name);
        let mut clip = crate::platform::GuestLocal::new( handle);
        let mut pair = crate::platform::GuestLocal::new( [model, handle]);
        abi_call6!(
            ANM_TEX_SRT_CREATE,
            animation,
            (pair.as_mut_ptr().add(0) as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            bubble.heap_allocator_addr(),
            0,
            1
        );
        let mut bound = crate::platform::GuestLocal::new( handle);
        abi_call5!(
            ANM_TEX_SRT_SET_ANM,
            animation,
            surface,
            (bound.as_mut_ptr() as *mut u32) as u32,
            0,
            0
        );
        call_f32_u32x2(
            ANM_TEX_SRT_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_EC88)),
            animation as u32,
            0
        );
        vmethod1(surface, 0x18, animation as u32);
    }
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, bubble.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        actor,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        0
    );
}

/// Clears the bubble actor's state word at `+0x398`.
///
/// # Original
/// - Ghidra: `FUN_8075da00` at `0x8075da00` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075da00_FUN_8075da00.c`
///
/// # Arguments
/// * `actor` - the bubble actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to `+0x398`.
///
/// # Safety
/// `actor` must be a valid, writable object.
///
/// # Confidence
/// high - a single literal store. The C never shows the argument at the call
/// sites inside [`place_bubble_on_player_8075cff0`]; the callee reads `r3`, which still holds the
/// caller's `this`.
pub unsafe fn set_unk_398_8075da00(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    bubble.set_unk_398(0);
}

/// Switches the bubble actor to its pop state and spawns the pop effect.
///
/// # Original
/// - Ghidra: `FUN_8075da30` at `0x8075da30` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075da30_FUN_8075da30.c`
///
/// # Arguments
/// * `actor` - the bubble actor; flags at `+0x04`, position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For variant `2` only, builds the offset position from the per-variant table
/// at `0x808147F4` (0x2C-byte stride, index is the low flag byte) and calls the
/// spawner `0x800F69F0` with the constants at `0x808147D0`, `0x808147D8`,
/// `0x808147DC`, `0x808147D4` and the descriptor `0x80377DE0`. Then stores
/// `+0x39C = 15` and `+0x398 = 2` for every variant.
///
/// # Safety
/// `actor` must be live and the effect table at `0x80377DE0` must be mounted.
///
/// # Confidence
/// medium - the variant guard, the table stride and the two state stores are
/// literal; the eight-argument spawn prototype and the meaning of the first
/// three floats are inferred from the call shape.
pub unsafe fn start_bubble_release_jump_8075da30(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if fbase.params() >> 16 == 2 {
        let base = crate::platform::rel(0x8081_47F4) + (fbase.params() & 0xFF) as usize * 0x2C;
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        position[0] = body.pos().x() - platform::read_f32(base);
        // observed: the middle component is the shared constant, not the actor's
        // own Y.
        position[1] = platform::read_f32(crate::platform::rel(0x807C_EC4C));
        position[2] = body.pos().z() - RecStartBubbleReleaseJumpBase::at(base).unk_8();
        let scale = platform::read_f32(crate::platform::rel(0x8081_479C));
        call_f32x3_u32x5(
            0x800F_69F0,
            platform::read_f32(crate::platform::rel(0x8081_47D0)),
            platform::read_f32(crate::platform::rel(0x8081_47D8)) * scale,
            platform::read_f32(crate::platform::rel(STR_FFF)) * scale,
            actor as u32,
            position.as_mut_ptr() as u32,
            0,
            platform::read_u16(crate::platform::rel(0x8081_47D4)) as i16 as i32 as u32,
            0x8037_7DE0,
        );
    }
    bubble.set_unk_39c((0xF) as i32);
    bubble.set_unk_398(2);
}

/// Enters the bubble actor's "attached" state and spawns it under the actor.
///
/// # Original
/// - Ghidra: `FUN_8075dc40` at `0x8075dc40` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075dc40_FUN_8075dc40.c`
///
/// # Arguments
/// * `actor` - the bubble actor; flags at `+0x04`, position at `+0xAC`,
///   anchor at `+0x3A0`, state at `+0x398`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x398 = 1`, clears `+0x3AC`, re-derives the position with
/// [`rebuild_bubble_position_8075df70`], then spawns through `0x800F69F0` using the per-variant
/// record at `0x808147E0` (0x2C-byte stride: two s16 counts, four floats). The
/// second and third float are swapped when the actor sits below its own
/// reference height. Ends by clearing `+0x3B0` and reloading `+0x39C` from
/// `0x808147BE`.
///
/// # Safety
/// `actor` must be live and the effect table at `0x80377DE0` must be mounted.
///
/// # Confidence
/// medium - the record layout, the swap branch and both stores are literal; the
/// spawn prototype is inferred from the call shape.
pub unsafe fn start_bubble_jump_leg_8075dc40(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    bubble.set_unk_398(1);
    bubble.set_unk_3ac(0);
    rebuild_bubble_position_8075df70(actor);
    let record = crate::platform::rel(0x8081_47E0) + (fbase.params() & 0xFF) as usize * 0x2C;
    let scale = platform::read_f32(crate::platform::rel(0x8081_479C));
    let mut position = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    position[0] = body.pos().x() - RecStartBubbleJumpLegRecord::at(record).unk_14();
    position[1] = body.pos().y() - RecStartBubbleJumpLegRecord::at(record).unk_18();
    position[2] = body.pos().z() - RecStartBubbleJumpLegRecord::at(record).unk_1c();
    // observed 0x8075DCC8: `lfs f1,0x4(r3)` with r3 = 0x80814798 is the 2.5
    // constant used to scale [r8+0x54]/[r8+0x58]; 0x8075DCF0 then reloads f1
    // from [r8+0x4C] (18.0) as the third spawn float.
    let first = RecStartBubbleJumpLegRecord::at(record).unk_4();
    let horizontal = RecStartBubbleJumpLegRecord::at(record).unk_10() * scale;
    let vertical = RecStartBubbleJumpLegRecord::at(record).unk_c() * scale;
    let low_count = platform::read_u16(record) as i16 as u32;
    let high_count = RecStartBubbleJumpLegRecord::at(record).unk_8() as i16 as u32;
    if position[2] < body.pos().z() {
        // observed 0x8075DCD0/DCE8: this arm multiplies [r8+0x54] into f2 and
        // [r8+0x58] into f3, i.e. `vertical` then `horizontal` (r8 =
        // record - 0x48).
        call_f32x3_u32x5(
            0x800F_69F0,
            first,
            vertical,
            horizontal,
            actor as u32,
            position.as_mut_ptr() as u32,
            low_count,
            high_count,
            0x8037_7DE0,
        );
    } else {
        // observed 0x8075DD08/DD20: this arm multiplies [r8+0x58] into f2 and
        // [r8+0x54] into f3, i.e. `horizontal` then `vertical`.
        call_f32x3_u32x5(
            0x800F_69F0,
            first,
            horizontal,
            vertical,
            actor as u32,
            position.as_mut_ptr() as u32,
            low_count,
            high_count,
            0x8037_7DE0,
        );
    }
    bubble.set_unk_3b0((0) as i32);
    bubble.set_unk_39c(platform::read_u16(crate::platform::rel(0x8081_47BE)) as i16 as i32);
}

/// Per-frame update of the bubble actor: attach, respawn and rise.
///
/// # Original
/// - Ghidra: `FUN_8075dd60` at `0x8075dd60` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075dd60_FUN_8075dd60.c`
///
/// # Arguments
/// * `actor` - the bubble actor; attached byte at `+0x3AD`, scale at `+0xEC`,
///   position at `+0xAC`, rise amount at `+0x3B0`, countdown at `+0x39C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800F6AB0` reports the spawn finished, toggles `+0x3AD` (the C stores
/// `countLeadingZeros(byte) >> 5`, i.e. `byte == 0`) and re-enters the attached
/// state through [`start_bubble_jump_leg_8075dc40`]. Then, depending on whether the actor is
/// already scaled up, emits the `0x11`/`0x5E` or the `0x11`/`0x5F` effect pair
/// through `0x80103390` / `0x80105240`, grows `+0x3B0` by `0x808147BA` clamped
/// to `0x8000`, decrements `+0x39C` (re-bubbling through [`push_bubble_ring_position_8075e430`] when
/// it reaches zero) and finally runs [`detect_player_in_bubble_box_8075e010`].
///
/// # Safety
/// `actor` must be live and both effect managers `0x8042A26C`/`0x8042A27C`
/// must be initialised.
///
/// # Confidence
/// medium - every guard, constant and store is literal; the effect ids and the
/// two manager pointers are recorded by address only.
pub unsafe fn update_bubble_frame_8075dd60(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    if platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor as u32) != 0 {
        let attached = bubble.unk_3ad();
        // observed: the C stores `countLeadingZeros(byte) >> 5`, which is 1 for
        // a zero byte and 0 otherwise.
        bubble.set_unk_3ad(if attached == 0 { 1 } else { 0 });
        crate::platform::in_frame(crate::platform::rel(0x8075_DC40u32), || start_bubble_jump_leg_8075dc40(actor));
    }
    let rise = platform::read_f32(crate::platform::rel(0x8081_4798));
    if !(body.speed().y() < platform::read_f32(crate::platform::rel(0x807C_EC4C))) {
        let below = body.prev_pos().y();
        let above = body.pos().y();
        if below < rise && rise <= above {
            abi_call5!(
                D_WM_EFFECT_MANAGER_PLAY_EFFECT,
                platform::read_u32(0x8042_A26C),
                0x11,
                body.pos().addr,
                0,
                0
            );
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x5E,
                body.pos().addr,
                1
            );
        }
    } else {
        let grown = bubble
            .unk_3b0()
            .wrapping_add(platform::read_u16(crate::platform::rel(0x8081_47BA)) as i16 as i32);
        bubble.set_unk_3b0(if grown < 0x8000 { grown } else { 0x8000 });
        if rise < body.prev_pos().y() && body.pos().y() <= rise {
            abi_call5!(
                D_WM_EFFECT_MANAGER_PLAY_EFFECT,
                platform::read_u32(0x8042_A26C),
                0x11,
                body.pos().addr,
                0,
                0
            );
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x5F,
                body.pos().addr,
                1
            );
        }
    }
    if bubble.unk_39c() < 1 {
        crate::platform::in_frame(crate::platform::rel(0x8075_E430u32), || push_bubble_ring_position_8075e430(actor));
        bubble.set_unk_39c(platform::read_u16(crate::platform::rel(0x8081_47BE)) as i16 as i32);
    } else {
        bubble.set_unk_39c(bubble.unk_39c() - 1);
    }
    crate::platform::in_frame(crate::platform::rel(0x8075_E010u32), || detect_player_in_bubble_box_8075e010(actor));
}

/// Enters the bubble actor's "popped" state and emits both pop effects.
///
/// # Original
/// - Ghidra: `FUN_8075def0` at `0x8075def0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075def0_FUN_8075def0.c`
///
/// # Arguments
/// * `actor` - the bubble actor; position at `+0xAC`, scale at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x398 = 3` and calls `0x80103390(0x8042A26C, 0x15/0x16, position, 0,
/// scale)` twice.
///
/// # Safety
/// `actor` must be live and the effect manager `0x8042A26C` initialised.
///
/// # Confidence
/// high - both ids, the manager pointer and the final state store are literal.
pub unsafe fn enter_bubble_popped_state_8075def0(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    bubble.set_unk_398(3);
    abi_call5!(
        D_WM_EFFECT_MANAGER_PLAY_EFFECT,
        platform::read_u32(0x8042_A26C),
        0x15,
        body.pos().addr,
        0,
        body.scale().addr
    );
    abi_call5!(
        D_WM_EFFECT_MANAGER_PLAY_EFFECT,
        platform::read_u32(0x8042_A26C),
        0x16,
        body.pos().addr,
        0,
        body.scale().addr
    );
}

/// Rebuilds the bubble actor's position from the spawn anchor and variant table.
///
/// # Original
/// - Ghidra: `FUN_8075df70` at `0x8075df70` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075df70_FUN_8075df70.c`
///
/// # Arguments
/// * `actor` - the bubble actor; scale at `+0xDC`, anchor at `+0x3A0`,
///   position at `+0xAC`, variant in the low flag byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `0x807CECA0` into all three scale components and writes the position
/// as anchor plus two offsets taken from the 0x2C-byte per-variant table at
/// `0x808147F4` (`+0x00`/`+0x0C` for X, `+0x04`/`+0x10` for Y,
/// `+0x08`/`+0x14` for Z).
///
/// # Safety
/// `actor` must be live and the variant table readable.
///
/// # Confidence
/// high - the six table offsets and the three sums are literal. The C never
/// shows the argument at the call site inside [`start_bubble_jump_leg_8075dc40`]; the callee reads
/// `r3`, which still holds the caller's `this`.
pub unsafe fn rebuild_bubble_position_8075df70(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let scale = platform::read_u32(crate::platform::rel(0x807C_ECA0));
    body.scale().set_x(f32::from_bits(scale));
    body.scale().set_y(f32::from_bits(scale));
    body.scale().set_z(f32::from_bits(scale));
    let base = crate::platform::rel(0x8081_47F4) + (fbase.params() & 0xFF) as usize * 0x2C;
    body.pos().set_x(bubble.unk_3a0()
            + RecRebuildBubblePositionBase::at(base).unk_c()
            + platform::read_f32(base));
    body.pos().set_y(bubble.unk_3a4()
            + RecRebuildBubblePositionBase::at(base).unk_10()
            + RecRebuildBubblePositionBase::at(base).unk_4());
    body.pos().set_z(bubble.unk_3a8()
            + RecRebuildBubblePositionBase::at(base).unk_14()
            + RecRebuildBubblePositionBase::at(base).unk_8());
}

/// Detects the player entering the bubble's box and fires the pickup.
///
/// # Original
/// - Ghidra: `FUN_8075e010` at `0x8075e010` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e010_FUN_8075e010.c`
///
/// # Arguments
/// * `actor` - the bubble actor; latch at `+0x3AC`, position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs at most once per latch. When [`test_actor_in_box_8075e170`] reports the actor inside
/// the box at `0x80832618`, the player's `+0x18C` byte is set and the player is
/// strictly above the bubble, sets `+0x3AC`. Then, if `0x80101090` reports "no
/// current player", spawns effect `0xF` at the midpoint of both positions
/// scaled by `0x807CECA4`, publishes the low flag byte into `0x80832610` and
/// calls `0x801016B0(0x8042A1AC, 0x28, 0, 0, 0x80)`; otherwise it flags the
/// player with `0x80101230(player, 1)` and re-enters the attached state through
/// [`enter_bubble_popped_state_8075def0`].
///
/// # Safety
/// `actor` must be live, `0x8042A1A0` must hold the current player and the
/// effect managers must be initialised.
///
/// # Confidence
/// medium - every guard and store is literal; the roles of `0x80101090` and
/// `0x80101230` are inferred from their surrounding conditions.
pub unsafe fn detect_player_in_bubble_box_8075e010(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    if bubble.unk_3ac() != 0 {
        return;
    }
    let mut inside = false;
    if crate::platform::in_frame(crate::platform::rel(0x8075_E170u32), || test_actor_in_box_8075e170(actor, crate::platform::rel(0x8083_2618))) != 0 {
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let player_obj = DaWmPlayer::at(player);
        let player_demo = DWmDemoActor::at(player);
        if player_obj.unk_18c() != 0
            && platform::read_f32(crate::platform::rel(0x807C_EC50)) + player_demo.unk_b0()
                < body.pos().y()
        {
            inside = true;
        }
    }
    bubble.set_unk_3ac(inside as u8);
    if !inside {
        return;
    }
    if call0_ret(0x8010_1090) == 0 {
        let player = platform::read_u32(0x8042_A1A0) as usize;
        let player_obj2 = DaWmPlayer::at(player);
        let player_demo2 = DWmDemoActor::at(player);
        let scale = platform::read_f32(crate::platform::rel(0x807C_ECA4));
        let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
        point[0] = (body.pos().x() + player_demo2.unk_ac()) * scale;
        point[1] = (body.pos().y() + player_demo2.unk_b0()) * scale;
        point[2] = (body.pos().z() + player_demo2.unk_b4()) * scale;
        abi_call5!(
            D_WM_EFFECT_MANAGER_PLAY_EFFECT,
            platform::read_u32(0x8042_A26C),
            0xF,
            point.as_mut_ptr(),
            0,
            0
        );
        platform::write_u32(crate::platform::rel(0x8083_2610), fbase.params() & 0xFF);
        abi_call5!(
            0x8010_16B0,
            platform::read_u32(0x8042_A1AC),
            0x28,
            0,
            0,
            0x80
        );
    } else {
        abi_call2!(DA_WM_PLAYER_ATTACK_MAP_ENEMY, platform::read_u32(0x8042_A1A0), 1);
        crate::platform::in_frame(crate::platform::rel(0x8075_DEF0u32), || enter_bubble_popped_state_8075def0(actor));
    }
}

/// Tests whether the actor is inside the horizontal box described by `box`.
///
/// # Original
/// - Ghidra: `FUN_8075e170` at `0x8075e170` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e170_FUN_8075e170.c`
///
/// # Arguments
/// * `actor` - the bubble actor.
/// * `box_ptr` - six floats: the low corner at `+0x00`/`+0x08`, the high
///   corner at `+0x0C`/`+0x14`.
///
/// # Returns
/// `1` when the actor is inside the box (with the margins at `0x808147A0` and
/// `0x808147A4`, scaled by `0x807CECA4`), `0` otherwise.
///
/// # Side effects
/// None; the function only reads.
///
/// # Safety
/// `box_ptr` must hold six readable floats.
///
/// # Confidence
/// high - both abs-difference comparisons and all four box fields are literal.
pub unsafe fn test_actor_in_box_8075e170(actor: usize, box_ptr: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let scale = platform::read_f32(crate::platform::rel(0x807C_ECA4));
    let centre_x = (platform::read_f32(box_ptr) + RecTestActorInBoxBoxPtr::at(box_ptr).unk_c()) * scale;
    let centre_z = (RecTestActorInBoxBoxPtr::at(box_ptr).unk_8() + RecTestActorInBoxBoxPtr::at(box_ptr).unk_14()) * scale;
    let mut result = 0;
    if (body.pos().x() - centre_x).abs()
        < platform::read_f32(crate::platform::rel(0x8081_47A0)) * scale + (centre_x - platform::read_f32(box_ptr)).abs()
        && (body.pos().z() - centre_z).abs()
            < platform::read_f32(crate::platform::rel(0x8081_47A4)) * scale
                + (centre_z - RecTestActorInBoxBoxPtr::at(box_ptr).unk_8()).abs()
    {
        result = 1;
    }
    result
}

/// Pushes the actor's current position into the next bubble-ring record.
///
/// # Original
/// - Ghidra: `FUN_8075e430` at `0x8075e430` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e430_FUN_8075e430.c`
///
/// # Arguments
/// * `actor` - the bubble actor; ring at `+0x3B8` (ten 0x7C-byte records),
///   index at `+0x890`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position into the record at `+0x3B8 + index * 0x7C`, then
/// overwrites the X word with the position minus `0x807CECA8` plus a jitter
/// from `0x800B2EE0(8)`, stores the lifetime `0x808147C0` at record `+0x0C`,
/// and advances the index modulo ten.
///
/// # Safety
/// `actor` must be live and `0x800B2EE0` must be callable.
///
/// # Confidence
/// medium - the record stride, the wrap and the two stores are literal; the two
/// magic-number conversions are reproduced as plain integer-to-float casts and
/// the role of `0x800B2EE0` is unknown.
pub unsafe fn push_bubble_ring_position_8075e430(actor: usize) {
    let bubble = DaWmBubble::at(actor);
    let body = DBaseActor::at(actor);
    let index = bubble.unk_890() as usize;
    let record = actor + 0x3B8 + index * 0x7C;
    platform::write_u32(record, body.pos().x().to_bits());
    Rec8075e430Record::at(record).set_unk_4(body.pos().y().to_bits());
    Rec8075e430Record::at(record).set_unk_8(body.pos().z().to_bits());
    // unknown: 0x800B2EE0(8) is a scratch/random source; its result is widened
    // through the 0x43300000 magic sequence, i.e. a plain `u32 as f32`.
    let jitter = abi_call1!(D_GAME_COM_RND_INT, 8) as f32;
    let slot = actor + 0x3B8 + bubble.unk_890() as usize * 0x7C;
    platform::write_f32(
        slot,
        (body.pos().x() - platform::read_f32(crate::platform::rel(0x807C_ECA8))) + jitter,
    );
    // observed: the second conversion uses the signed magic sequence, so the
    // stored lifetime is `(i32)0x808147C0 as f32`.
    Rec8075e430Slot::at(slot).set_unk_c(platform::read_u16(crate::platform::rel(0x8081_47C0)) as i16 as f32);
    let next = bubble.unk_890() + 1;
    // observed: the C computes the signed remainder of `next / 10`; the index is
    // always non-negative here, so the plain remainder is equivalent.
    bubble.set_unk_890(next % 10);
}

/// Ages out the ten bubble-ring records.
///
/// # Original
/// - Ghidra: `FUN_8075e530` at `0x8075e530` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075e530_FUN_8075e530.c`
///
/// # Arguments
/// * `actor` - the bubble actor; the records start at `+0x3B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x807CEC88` from the lifetime word `+0x0C` of each of the ten
/// 0x7C-byte records, clamping at `0x807CECB8`. The C walks them as two passes
/// of five with the outer pointer advanced by `0x26C`.
///
/// # Safety
/// `actor` must be live with ten records allocated after `+0x3B8`.
///
/// # Confidence
/// high - the two-pass walk, the five offsets and the clamp are literal.
pub unsafe fn age_bubble_ring_records_8075e530(actor: usize) {
    let step = platform::read_f32(crate::platform::rel(0x807C_EC88));
    let floor = platform::read_f32(crate::platform::rel(0x807C_ECB8));
    let mut base = actor;
    for _ in 0..2usize {
        for offset in [0x3C4usize, 0x440, 0x4BC, 0x538, 0x5B4] {
            let aged = WmFloatCell::at(base + Rec8075e530Base::OFFSET_UNK_0 + offset).value() - step;
            WmFloatCell::at(base + Rec8075e530Base::OFFSET_UNK_0 + offset).set_value(if aged < floor { floor } else { aged });
        }
        base += 0x26C;
    }
}

/// Runs the ten-pane layout pass: ticks the three hinges and ten panes, rebuilds
/// four shared matrices from the actor position and the three rotation angles,
/// then re-binds every pane and hands the object to `0x800F6910`.
///
/// The two ten-element walks use different bases: `+0x408` for the update loop
/// and `+0x3C8` for the transform loop, while pane `i`'s data lives at `+0x3B8`
/// and its scale at `+0x3C4`. That asymmetry is in the shipped code and is
/// reproduced verbatim. Every `0x801C0BD0` call takes its translation in
/// `f1..f3` (`r3` = the matrix); the `+0x70` f6 copy is staged but unused.
///
/// # Original
/// - Ghidra: `FUN_8075d5c0` at `0x8075D5C0` (1,080 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075d5c0_FUN_8075d5c0.c`
///
/// # Arguments
/// * `this` - the layout owner: shared matrix `+0x7C`, actor position
///   `+0xDC..+0xE4`, angles `+0x100..+0x104`, hinges `+0x314` (stride `0x2C`),
///   pane data `+0x3B8`, scale `+0x3C4`, transform panes `+0x3C8`, update panes
///   `+0x408` (stride `0x7C`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ticks 3 + 10 virtual slots, rebuilds `+0x7C`, binds the three groups
/// `+0x1AC`/`+0x1EC`/`+0x22C` plus every pane, and calls `0x800F6910`.
///
/// # Safety
/// `this` and `[this+0x3B4]` must be live; the `0x8016` binders write through
/// the matrix and pane pointers.
///
/// # Confidence
/// medium - all four matrix sites, the ten-pane loop and every stride are
/// literal. The wave-143 prose listed `0x80814798` as an argument of
/// `0x800F6910`; the raw call has `r3 = this`, `f1`/`f2` from that block's
/// `+0x1C`/`+0x18`, and `r4` still holding the block address, so both are
/// passed here.
pub unsafe fn da_wm_bubble_calc_model(this: usize) {
    let bubble = DaWmBubble::at(this);
    let body = DBaseActor::at(this);
    let one = platform::read_f32(crate::platform::rel(0x807C_EC88)); // 1.0
    let f6 = one * WmBubbleUnk3b4::at(bubble.unk_3b4() as usize).unk_c();
    let offset = crate::platform::GuestLocal::new( [
        body.scale().x() + f6,
        body.scale().y() + f6,
        body.scale().z() + f6,
    ]);
    let matrix = this + 0x7C;
    let angles = crate::platform::GuestLocal::new( [
        body.angle().x(),
        body.angle().y(),
        body.angle().z(),
    ]);
    let angle_y = angles.as_ptr() as usize + 2;
    let angle_z = angles.as_ptr() as usize + 4;

    // observed: three hinges at +0x314 (stride 0x2C), then ten panes at +0x408.
    for index in 0..3usize {
        let object = this + 0x314 + index * 0x2C;
        let vtable = platform::read_u32(object) as usize;
        abi_call1!(ptr_at(vtable + 0x14), object);
    }
    for index in 0..10usize {
        let object = this + 0x408 + index * 0x7C;
        let vtable = platform::read_u32(object) as usize;
        abi_call1!(ptr_at(vtable + 0x14), object);
    }

    // Group 1: +0x1AC, bound to the offset triple, then a 0x30-byte read-back.
    // observed: 0x801C0BD0 takes f1..f3 (the translation) with r3 = matrix;
    // here they are this+0xAC..+0xB4.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        matrix as u32,
    );
    abi_call4!(
        M_MTX_ZX_YROT_M,
        matrix,
        angles.as_ptr(),
        angle_y,
        angle_z
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1AC, matrix);
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1AC, offset.as_ptr());
    abi_call2!(SCN_LEAF_CALC, this + 0x1AC, 0u32);
    abi_call1!(BMDL_GET_RES_MDL, this + 0x1AC);
    let mut readback = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call3!(BMDL_GET_NODE_WORLD_MTX, this + 0x1AC, 0u32, readback.as_mut_ptr());
    let base = readback.as_ptr() as usize;
    let translation = [
        RecDaWmBubbleCalcModelBase::at(base).unk_c(),
        RecDaWmBubbleCalcModelBase::at(base).unk_1c(),
        RecDaWmBubbleCalcModelBase::at(base).unk_2c(),
    ];

    // Group 2: +0x1EC, bound to 1.2x the offset triple (the stack copy at
    // r1+0xAC, not the read-back) from the same matrix, translated by the
    // read-back.
    call_f32x3_u32(PSMTX_TRANS, translation[0], translation[1], translation[2], matrix as u32);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        matrix,
        angles.as_ptr(),
        angle_y,
        angle_z
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1EC, matrix);
    let scaled = crate::platform::GuestLocal::new( [
        offset[0] * platform::read_f32(crate::platform::rel(0x807C_EC8C)), // 1.2
        offset[1] * platform::read_f32(crate::platform::rel(0x807C_EC8C)),
        offset[2] * platform::read_f32(crate::platform::rel(0x807C_EC8C)),
    ]);
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1EC, scaled.as_ptr());
    abi_call2!(SCN_LEAF_CALC, this + 0x1EC, 0u32);

    // Group 3: +0x22C. The matrix is translated by (x, y, z - 24.0) of the
    // read-back; the bind still receives the plain offset triple.
    let lowered_z = translation[2] - platform::read_f32(crate::platform::rel(0x807C_EC90)); // 24.0
    call_f32x3_u32(PSMTX_TRANS, translation[0], translation[1], lowered_z, matrix as u32);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        matrix,
        angles.as_ptr(),
        angle_y,
        angle_z
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x22C, matrix);
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x22C, offset.as_ptr());
    abi_call2!(SCN_LEAF_CALC, this + 0x22C, 0u32);

    // Ten-pane transform loop.
    let divisor = platform::read_u16(crate::platform::rel(0x8081_47C0)) as i16 as f32; // 20
    for index in 0..10usize {
        // observed: pane data +0x3B8+i*0x7C is the matrix translation (f1..f3).
        let scale = WmFloatCell::at(this + DaWmBubble::OFFSET_UNK_3C4 + index * 0x7C).value() / divisor;
        let position = crate::platform::GuestLocal::new( [
            (body.scale().x() + f6) * scale,
            (body.scale().y() + f6) * scale,
            (body.scale().z() + f6) * scale,
        ]);
        let data = this + 0x3B8 + index * 0x7C;
        call_f32x3_u32(
            PSMTX_TRANS,
            platform::read_f32(data),
            RecDaWmBubbleCalcModelData::at(data).unk_4(),
            RecDaWmBubbleCalcModelData::at(data).unk_8(),
            matrix as u32,
        );
        abi_call4!(
            M_MTX_ZX_YROT_M,
            matrix,
            angles.as_ptr(),
            angle_y,
            angle_z
        );
        let pane = this + 0x3C8 + index * 0x7C;
        abi_call2!(SCN_LEAF_SET_LOCAL_MTX, pane, matrix);
        abi_call2!(SCN_LEAF_SET_SCALE, pane, position.as_ptr());
        abi_call2!(SCN_LEAF_CALC, pane, 0u32);
    }

    // observed: r4 keeps the 0x80814798 block address while f1/f2 are its +0x1C
    // (-40.0) and +0x18 (0.8) entries.
    call_f32x2_u32x2(
        D_WM_DEMO_ACTOR_CALC_SHADOW,
        platform::read_f32(crate::platform::rel(0x8081_47B4)),
        platform::read_f32(crate::platform::rel(0x8081_47B0)),
        this as u32,
        crate::platform::rel(0x8081_4798u32),
    );
}
