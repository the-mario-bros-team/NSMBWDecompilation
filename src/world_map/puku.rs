//! `daWmPuku_c`: the Cheep Cheep of the world map (`puku` model), 12 functions.
//!
//! Start at [`da_wm_puku_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmPuku`] view of guest memory
//! (`layouts/worldmap/daWmPuku_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecStartPukuJumpWithTailEffectRow;
use crate::game::layouts::WmPukuUnk688;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmPuku, FBase, RetDWmEnPathGetNextPointInfo};
use super::engine::*;

/// `"fugu"`
const STR_FUGU: usize = 0x8081_BF90;
/// `"g3d/fugu.brres"`
const STR_G3D_FUGU_BRRES: usize = 0x8081_BF80;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_BF98;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_BFA8;
/// `"tail"`
const STR_TAIL: usize = 0x8081_BFC4;


/// Builds the `g3d/fugu.brres` actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8079fbd0` at `0x8079FBD0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079fbd0_FUN_8079fbd0.c`
///
/// # Arguments
/// * `this` - pre-allocated actor object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs `0x8031BF68` then `0x8081BFD0` at `+0x60`, initialises the
/// `+0x184` sub-object, the `+0x6E8` animation holder, the `+0x704` pane
/// holder and the single-element `0x38`-byte array at `+0x744`.
///
/// # Safety
/// `this` must point to writable storage of this class.
///
/// # Confidence
/// high - every store and call matches the sibling constructor
/// [`da_wm_jugem_ctor`], with only the class table changed.
pub unsafe fn da_wm_puku_ctor(this: usize) -> usize {
    let puku = DaWmPuku::at(this);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmPuku::OFFSET_VPTR, 0x8031_BF68);
    abi_call1!(0x800F_6F40, this + 0x184);
    platform::write_u32(this + DaWmPuku::OFFSET_VPTR, crate::platform::rel(0x8081_BFD0));
    abi_call1!(D_HEAP_ALLOCATOR_CT, puku.heap_allocator_addr());
    abi_call1!(MDL_CT, puku.model_addr());
    abi_call5!(CONSTRUCT_ARRAY, this + 0x744, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    this
}


/// Registers an unnamed class object with a large conditional default block.
///
/// # Original
/// `FUN_807A1170`, `0x807A1170`, 496 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a1170_FUN_807a1170.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x8081BE1C..0x8081BE30`, `0x80832EF4`, and when the guard byte
/// `0x80832EF8` is zero, `0x8081BEA4..0x8081BF70`; calls [`push_registry_node_80600160`]
/// with node `0x80832EE8`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn init_default_table_807a1170() {
    platform::write_u32(crate::platform::rel(0x8081_BE1C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_BE28), platform::read_u32(crate::platform::rel(0x807D_02AC)));
    platform::write_u32(crate::platform::rel(0x8081_BE2C), platform::read_u32(crate::platform::rel(0x807D_02B0)));
    platform::write_u32(crate::platform::rel(0x8081_BE30), platform::read_u32(crate::platform::rel(0x807D_02B4)));
    push_registry_node_80600160(0, crate::platform::rel(0x807A_1360), crate::platform::rel(0x8083_2EE8));
    platform::write_u32(crate::platform::rel(0x8083_2EF4), platform::read_u32(0x8042_CF84));
    if platform::read_u8(crate::platform::rel(0x8083_2EF8)) == 0 {
        // observed: the zero word at 0x807D02A0 fills most of the block.
        let filler = platform::read_u32(crate::platform::rel(0x807D_02A0));
        platform::write_u32(crate::platform::rel(0x8081_BEA4), filler);
        platform::write_u32(crate::platform::rel(0x8081_BEA8), platform::read_u32(crate::platform::rel(0x807D_02B8)));
        platform::write_u32(crate::platform::rel(0x8081_BEAC), filler);
        platform::write_u32(crate::platform::rel(0x8081_BEF0), platform::read_u32(crate::platform::rel(0x807D_02BC)));
        platform::write_u32(crate::platform::rel(0x8081_BEF4), filler);
        platform::write_u32(crate::platform::rel(0x8081_BEF8), platform::read_u32(crate::platform::rel(0x807D_02C0)));
        platform::write_u32(crate::platform::rel(0x8081_BEFC), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF00), platform::read_u32(crate::platform::rel(0x807D_02C4)));
        platform::write_u32(crate::platform::rel(0x8081_BF04), platform::read_u32(crate::platform::rel(0x807D_02C8)));
        platform::write_u32(crate::platform::rel(0x8081_BF08), platform::read_u32(crate::platform::rel(0x807D_02CC)));
        platform::write_u32(crate::platform::rel(0x8081_BF0C), platform::read_u32(crate::platform::rel(0x807D_02C4)));
        platform::write_u32(crate::platform::rel(0x8081_BF10), platform::read_u32(crate::platform::rel(0x807D_02D0)));
        platform::write_u32(crate::platform::rel(0x8081_BF14), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF18), platform::read_u32(crate::platform::rel(0x807D_02C4)));
        platform::write_u32(crate::platform::rel(0x8081_BF1C), platform::read_u32(crate::platform::rel(0x807D_02C8)));
        platform::write_u32(crate::platform::rel(0x8081_BF20), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF24), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF28), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF2C), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF30), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF34), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF38), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF3C), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF40), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF44), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF48), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF4C), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF50), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF54), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF58), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF5C), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF60), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF64), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF68), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF6C), filler);
        platform::write_u32(crate::platform::rel(0x8081_BF70), filler);
        platform::write_u8(crate::platform::rel(0x8083_2EF8), 1);
    }
}

/// Releases the `g3d/fugu.brres` actor's members.
///
/// # Original
/// - Ghidra: `FUN_8079fc50` at `0x8079FC50` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079fc50_FUN_8079fc50.c`
///
/// # Arguments
/// * `this` - live actor object; may be null.
/// * `flags` - when positive, the object is freed through `0x80162920`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the `+0x744` array, the `+0x704` pane holder and the `+0x6E8`
/// animation holder, runs `0x800F74A0`, and optionally frees the object.
///
/// # Safety
/// `this` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, the four teardown calls and the free condition are
/// literal.
pub unsafe fn da_wm_puku_dtor(this: usize, flags: i32) -> usize {
    let puku = DaWmPuku::at(this);
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x744, crate::platform::rel(0x8064_B270u32), 0x38, 1);
        abi_call2!(MDL_DT, puku.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, puku.heap_allocator_addr(), 0xFFFF_FFFF);
        abi_call2!(0x800F_74A0, this, 0);
        if flags > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}

/// Loads `g3d/fugu.brres` and binds the fugu model.
///
/// # Original
/// - Ghidra: `FUN_8079fe20` at `0x8079FE20` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079fe20_FUN_8079fe20.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` and `addi r3,r3,0x6E8` use the incoming actor.
///
/// # Arguments
/// * `actor` - the fugu actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the animation holder at `+0x6E8`, loads the archive, binds the
/// `+0x704` pane holder and the `+0x744` single-element array, seeds the scale,
/// attaches the model, and finally binds the `character_SV` base table.
///
/// # Safety
/// The actor, its holders and the resource manager `G_RES_MNG` must be live.
///
/// # Confidence
/// medium - the loader shape matches [`da_wm_jugem_create_model`] exactly; the two-element
/// pair passed to `0x801650D0` is rebuilt from the two locals, which Ghidra
/// printed non-adjacently.
pub unsafe fn da_wm_puku_create_model(actor: usize) {
    let puku = DaWmPuku::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        puku.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_FUGU),
        crate::platform::rel(STR_G3D_FUGU_BRRES)
    )]);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr() as u32, crate::platform::rel(STR_FUGU)));
    abi_call6!(
        MDL_CREATE,
        puku.model_addr(),
        (model.as_mut_ptr() as *mut u32) as u32,
        puku.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    let mut animation = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_BF7C)) // observed: pane name pointer
    );
    let mut pair = crate::platform::GuestLocal::new( [*model, animation]);
    abi_call5!(
        ANM_CHR_CREATE,
        actor + 0x744,
        (pair.as_mut_ptr().add(0) as *mut u32) as u32,
        (pair.as_mut_ptr().add(1) as *mut u32) as u32,
        puku.heap_allocator_addr(),
        0
    );
    puku.set_unk_778(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807D_029C)),
        (actor + 0x744) as u32,
    );
    vmethod1(actor + 0x704, 0x18, (actor + 0x744) as u32);
    abi_call1!(0x800F_2A30, puku.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, puku.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        actor,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

// ---------------------------------------------------------------------------
// Wave 127: `0x807A` actor head, the shared screen prologue/epilogue and the
// course-setup scene tail (0x807A06B0..0x807AD8C0)
// ---------------------------------------------------------------------------
//
// The first six bodies are the deferred head of the ground actor whose `+0x60`
// vtable supplies the `+0x68`/`+0xAC`/`+0xB0` state slots: its event dispatch,
// start reset, effect spawn, landing probe, contact setup and model move.
//
// The `0x807AA310..0x807AB2D0` run is the shared screen prologue/epilogue used
// by the "Otasuke" hint screens: a display-list reset, the four destructor
// copies of the screen object, the per-player screen copy at `+0xE8`/`+0xDC`,
// the nine-slot message mask, the per-player choice probes and the two
// close-time handlers.
//
// The `0x807ACCA0..0x807AD8C0` run is the course-setup scene: its prologue,
// the four-key "is the course set complete" test, the `0x2CF` resource
// allocation, the plain and `+0x18` release templates, the 10x10 course-table
// capture and the two menu handlers reached through the `+0x74` vtable.

/// Handles one event code for the `0x807A` ground actor.
///
/// # Original
/// - Ghidra: `FUN_807A06B0` at `0x807A06B0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a06b0_FUN_807a06b0.c`
///
/// # Arguments
/// * `actor` - live actor; `+0x139` is the "handled" byte.
/// * `code` - event id; `-1` disables the handler, `0x5B` is the effect path.
/// * `flag` - non-zero when the event carries a payload.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x800F8230`; for `0x5B` with a payload calls the effect spawn
/// [`start_puku_jump_with_tail_effect_807a0bd0`], then on a successful [`probe_landing_state_807a0d30`] probe calls vtable
/// slot `+0x68`; every other code sets `+0x139`.
///
/// # Safety
/// `actor` must be live and its `+0x60` vtable valid.
///
/// # Confidence
/// high - the guard order, the two literals and the store are literal.
pub unsafe fn handle_event_code_807a06b0(actor: usize, code: i32, flag: i32) {
    let demo = DWmDemoActor::at(actor);
    if platform::call3(0x800F_8230, actor as u32, code as u32, flag as u32) == 0 && code != -1 {
        if flag != 0 && code == 0x5B {
            crate::platform::in_frame(crate::platform::rel(0x807A_0BD0u32), || start_puku_jump_with_tail_effect_807a0bd0(actor, 0));
        }
        if code == 0x5B {
            if crate::platform::in_frame(crate::platform::rel(0x807A_0D30u32), || probe_landing_state_807a0d30(actor)) != 0 {
                // observed: r3 = actor (`mr r3,r29`); r4 is left over.
                actor_method0(actor, 0x68);
            }
        } else {
            demo.set_unk_139(1);
        }
    }
}

/// Resets the two effect words used by the `0x807A` ground actor.
///
/// # Original
/// - Ghidra: `FUN_807A07A0` at `0x807A07A0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a07a0_FUN_807a07a0.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F84C0`, then stores `1` at `+0x6C8` and `+0x6CC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - one call and two stores are literal.
pub unsafe fn reset_enemy_state_counters_807a07a0(actor: usize) {
    let puku = DaWmPuku::at(actor);
    platform::call1(0x800F_84C0, actor as u32);
    puku.set_unk_6c8(1);
    puku.set_unk_6cc(1);
}

/// Spawns the `0x8081BEC4`/`0x8081BED8` effect and captures its handle.
///
/// The spawn position is the actor's current position shifted by the vtable
/// `+0xAC` offset plus the per-effect bias vector at `0x8081BEA4`. The
/// `0x8081BEC4` row is used for the normal effect and `0x8081BED8` for the
/// payload variant (`variant != 0`).
///
/// # Original
/// - Ghidra: `FUN_807A0BD0` at `0x807A0BD0` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a0bd0_FUN_807a0bd0.c`
///
/// # Arguments
/// * `actor` - live actor; `+0x60` vtable, `+0x688` argument block.
/// * `variant` - non-zero selects the second spawn row.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the actor transform, calls `0x800F69F0`, re-aims the actor through
/// `0x800F6410` and stores the new effect handle at `+0x780`.
///
/// # Safety
/// `actor` must be live and the spawn manager `0x8042A26C` ready.
///
/// # Confidence
/// medium - every offset and constant is literal; the `0x800F69F0` prototype
/// is reconstructed from its eight arguments and the effect row meaning is
/// inferred from the surrounding actor.
pub unsafe fn start_puku_jump_with_tail_effect_807a0bd0(actor: usize, variant: i32) {
    let puku = DaWmPuku::at(actor);
    let body = DBaseActor::at(actor);
    let mut origin = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x800F_8130, origin.as_mut_ptr() as u32, actor);

    let offset_fn = ptr_at(ptr_at(actor + DaWmPuku::OFFSET_VPTR) + 0xAC);
    let read_offset = crate::platform::guest_fn!(offset_fn, fn(u32, u32, u32) -> u32);
    let mut offset = crate::platform::GuestLocal::new( [0.0f32; 3]);
    // observed: the export keeps the output pointer in r3 and the actor in r4.
    read_offset(
        offset.as_mut_ptr() as u32,
        actor as u32,
        WmPukuUnk688::at(puku.unk_688() as usize).unk_4(),
    );

    origin[0] = (origin[0] - offset[0]) + platform::read_f32(crate::platform::rel(0x8081_BEA4));
    origin[1] = (origin[1] - offset[1]) + platform::read_f32(crate::platform::rel(0x8081_BEA8));
    origin[2] = (origin[2] - offset[2]) + platform::read_f32(crate::platform::rel(0x8081_BEAC));

    let row = if variant != 0 {
        crate::platform::rel(0x8081_BED8usize)
    } else {
        crate::platform::rel(0x8081_BEC4usize)
    };
    let scale = platform::read_f32(crate::platform::rel(0x8081_BE44));
    call_f32x3_u32x5(
        0x800F_69F0,
        RecStartPukuJumpWithTailEffectRow::at(row).unk_4(),
        RecStartPukuJumpWithTailEffectRow::at(row).unk_c() * scale,
        RecStartPukuJumpWithTailEffectRow::at(row).unk_10() * scale,
        actor as u32,
        origin.as_ptr() as u32,
        0,
        RecStartPukuJumpWithTailEffectRow::at(row).unk_8() as i16 as i32 as u32,
        0x8037_7DE0,
    );

    let mut aim = crate::platform::GuestLocal::new( [
        origin[0] - body.pos().x(),
        origin[1] - body.pos().y(),
        origin[2] - body.pos().z(),
    ]);
    // observed: the C passes local_38, i.e. the first of the three deltas.
    abi_call2!(0x800F_6410, actor, aim.as_mut_ptr() as u32);

    let handle = abi_call6!(
        0x8010_3410,
        platform::read_u32(0x8042_A26C),
        0x10,
        puku.model_addr(),
        crate::platform::rel(STR_TAIL),
        0,
        0
    );
    puku.set_unk_780(handle);
}

/// Probes the landing/collision state of the `0x807A` ground actor.
///
/// # Original
/// - Ghidra: `FUN_807A0D30` at `0x807A0D30` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a0d30_FUN_807a0d30.c`
///
/// # Arguments
/// * `actor` - live actor; `+0x780` is the effect handle.
///
/// # Returns
/// `1` when the probe `0x800F6AB0` succeeded, `0` otherwise.
///
/// # Side effects
/// On success releases the effect handle through `0x801034E0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the probe, the guarded release and the returned flag are literal.
pub unsafe fn probe_landing_state_807a0d30(actor: usize) -> u32 {
    let puku = DaWmPuku::at(actor);
    let hit = platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor as u32);
    if hit != 0 {
        abi_call2!(
            D_WM_EFFECT_MANAGER_END_EFFECT,
            platform::read_u32(0x8042_A26C),
            puku.unk_780()
        );
    }
    (hit != 0) as u32
}

/// Places the `0x807A` ground actor and latches its contact frame.
///
/// # Original
/// - Ghidra: `FUN_807A0D80` at `0x807A0D80` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a0d80_FUN_807a0d80.c`
///
/// # Arguments
/// * `actor` - live actor; `+0xAC` position, `+0x100`/`+0x104` frame words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns through `0x800F69F0`, stores the vtable `+0xB0` result at `+0x102`,
/// copies the two frame words into the `+0x6B0` block and sets `+0x790`.
///
/// # Safety
/// `actor` must be live and the spawn table `0x8081BE68` readable.
///
/// # Confidence
/// medium - every constant and store is literal; the `0x800F69F0` and vtable
/// slot meanings are inferred from shape.
pub unsafe fn start_puku_jump_in_place_807a0d80(actor: usize) {
    let puku = DaWmPuku::at(actor);
    let body = DBaseActor::at(actor);
    let scale = platform::read_f32(crate::platform::rel(0x8081_BE44));
    call_f32x3_u32x5(
        0x800F_69F0,
        platform::read_f32(crate::platform::rel(0x8081_BE68)),
        platform::read_f32(crate::platform::rel(0x8081_BE70)) * scale,
        platform::read_f32(crate::platform::rel(0x8081_BE74)) * scale,
        actor as u32,
        body.pos().addr,
        0,
        platform::read_u16(crate::platform::rel(0x8081_BE6C)) as i16 as i32 as u32,
        0x8037_7DE0,
    );

    // observed: r3 = actor (`mr r3,r31`); r4 is left over from `0x800F69F0`.
    let frame = actor_method0(actor, 0xB0);
    body.angle().set_y((frame) as i16);
    puku.set_unk_6b0(body.angle().x() as u16);
    puku.set_unk_6b2(frame as u16);
    puku.set_unk_6b4(body.angle().z() as u16);
    puku.set_unk_790(1);
}

/// Moves the actor model and stops its effect when the frame runs out.
///
/// # Original
/// - Ghidra: `FUN_807A10B0` at `0x807A10B0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a10b0_FUN_807a10b0.c`
///
/// # Arguments
/// * `actor` - live actor; `+0x76C` amount, `+0x6D0` effect id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80102DB0` with the amount, then `0x801680E0` with its result on
/// the model at `+0x744`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two calls and both arguments are literal.
pub unsafe fn set_model_anim_rate_807a10b0(actor: usize) {
    let puku = DaWmPuku::at(actor);
    // observed: the rate comes back in `f1` and stays there for the setter.
    let rate = call_f64_u32(
        D_WM_BGM_SYNC_GET_ANM_RATE,
        puku.unk_76c() as f64,
        puku.unk_6d0(),
    );
    call_f32_u32(BANM_SET_RATE, rate as f32, (actor + 0x744) as u32);
}

/// Recomputes the world-map rail vehicle's position and the aim point it steers
/// at.
///
/// The body rebinds the rail name array selected by the low nibble of `+0x04`,
/// rewrites the position from the `+0x688` scene node through the `+0x60` slot
/// `+0xAC`, rebuilds the aim point `+0x784..+0x78C` from the `+0x184` motion
/// sub-object, hands the new aim vector to `0x800F6410` and clears `+0x6C4`.
///
/// # Original
/// - Ghidra: `FUN_807a0090` at `0x807A0090` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a0090_FUN_807a0090.c`
///
/// # Arguments
/// * `this` - the rail vehicle; flag word `+0x04` (low nibble is the rail
///   variant), class vtable `+0x60`, position `+0xAC..+0xB4`, motion sub-object
///   `+0x184` (element table `+0x504`, latch `+0x508`), scene binding `+0x688`,
///   aim point `+0x784..+0x78C` and scratch word `+0x6C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the rail name array, rewrites the position and the aim point, and
/// hands the new aim vector to `0x800F6410`.
///
/// # Safety
/// `this` must be live with both sub-objects initialised, and the world-mode
/// byte `0x8042A24D` must be initialised.
///
/// # Confidence
/// medium - every store, both rail arrays, the two `+0x60` slots and all six
/// zero constants are literal; the semantic role of the `0x8081BE40` block
/// passed to slot `+0xC0` is `// inferred:` because its callee is unclaimed.
pub unsafe fn recompute_rail_position_807a0090(this: usize) {
    let puku = DaWmPuku::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    // observed: 0x8031BEFC points at the "Fa00".."Fa08" tags and 0x8031BF20 at
    // the "Fb00" family; the low nibble of `+0x04` picks the rail group.
    let rail = fbase.params() & 0xF;
    if rail == 0 {
        abi_call4!(0x800F_7560, this, 0x8031_BEFC, 0xFFFF_FFFF, 0);
    } else if rail == 1 {
        abi_call4!(0x800F_7560, this, 0x8031_BF20, 0xFFFF_FFFF, 0);
    }

    // unknown: 0x800FC140 is the world-mode predicate; 0x8042A24D is its byte.
    let world_mode = platform::read_u8(0x8042_A24D);
    if abi_call2!(D_WM_LIB_GET_ENEMY_REVIVAL_COUNT, world_mode as u32, 0) != 0 {
        // unknown: 0x800F8130 writes the `+0x688` scene-node world position.
        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x800F_8130, position.as_mut_ptr() as u32, this as u32);
        body.pos().set_x(position[0]);
        body.pos().set_y(position[1]);
        body.pos().set_z(position[2]);

        // observed: the `+0xAC` slot takes (out, owner, node word).
        let mut offset = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let vtable = platform::read_u32(this + DaWmPuku::OFFSET_VPTR) as usize;
        let function = platform::read_u32(vtable + 0xAC) as usize;
        let node_word = WmPukuUnk688::at(puku.unk_688() as usize).unk_4();
        platform::call3(function, offset.as_mut_ptr() as u32, this as u32, node_word);
        body.pos().set_x(body.pos().x() - offset[0]);
        body.pos().set_y(body.pos().y() - offset[1]);
        body.pos().set_z(body.pos().z() - offset[2]);
        // observed: 0x8081BEA4/A8/AC are 0, 20, 0.
        body.pos().set_x(body.pos().x() + platform::read_f32(crate::platform::rel(0x8081_BEA4)));
        body.pos().set_y(body.pos().y() + platform::read_f32(crate::platform::rel(0x8081_BEA8)));
        body.pos().set_z(body.pos().z() + platform::read_f32(crate::platform::rel(0x8081_BEAC)));
    }

    // observed: 0x800F71A0 selects one 20-byte element of the `+0x184` table.
    abi_call2!(D_WM_EN_PATH_SET_START_POINT, this + 0x184, 0);
    // unknown: 0x800F8050 writes that element's scene-node world position.
    let mut node = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(D_WM_ENEMY_GET_NEXT_POINT_INFO, node.as_mut_ptr() as u32, this as u32);
    let element = abi_call2!(D_WM_EN_PATH_GET_NEXT_POINT_INFO, this + 0x184, 0) as usize;
    let element_obj = RetDWmEnPathGetNextPointInfo::at(element);
    let mut element_offset = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let vtable = platform::read_u32(this + DaWmPuku::OFFSET_VPTR) as usize;
    let function = platform::read_u32(vtable + 0xAC) as usize;
    let element_word = element_obj.unk_4();
    platform::call3(
        function,
        element_offset.as_mut_ptr() as u32,
        this as u32,
        element_word,
    );

    // observed: 0x8081BEF0/F4/F8 are -50, 0, 200; the C also writes the same
    // triple into a dead inlined temporary on the stack.
    let aim_x = (node[0] - element_offset[0]) + platform::read_f32(crate::platform::rel(0x8081_BEF0));
    let aim_y = (node[1] - element_offset[1]) + platform::read_f32(crate::platform::rel(0x8081_BEF4));
    let aim_z = (node[2] - element_offset[2]) + platform::read_f32(crate::platform::rel(0x8081_BEF8));
    puku.set_unk_784(aim_x);
    puku.set_unk_788(aim_y);
    puku.set_unk_78c(aim_z);

    // observed: slot `+0xC0` takes (owner, 0x8081BE40) and returns the element
    // index the motion table should select.
    let index = actor_method1(this, 0xC0, crate::platform::rel(0x8081_BE40));
    abi_call2!(D_WM_EN_PATH_SET_START_POINT, this + 0x184, index);

    let mut delta = crate::platform::GuestLocal::new( [0.0f32; 3]);
    delta[0] = puku.unk_784() - body.pos().x();
    delta[1] = puku.unk_788() - body.pos().y();
    delta[2] = puku.unk_78c() - body.pos().z();
    abi_call2!(0x800F_6410, this, delta.as_ptr() as u32);
    // unknown: 0x800F78E0 clears the `+0x6C4` motion word.
    abi_call1!(D_WM_ENEMY_INIT_EXEC, this);
}

/// Re-aims the actor at its scene node and re-derives the facing halfword.
///
/// Reads the scene-node world position with `0x800F8050` and spawns effect `60`
/// (`0x800F69F0`, scale `1.5x`) on that node. When the node moved relative to
/// the actor position `+0xAC..+0xB4` the aim record is `node - position`,
/// otherwise it is the stored aim point `+0x784..+0x78C` minus `position`;
/// either way the record is handed to `0x800F6410` and the `(dx, dz)` pair is
/// turned into the facing halfword `+0x6B2` by `0x801611C0`. The body ends by
/// clearing `+0x77C` and copying `+0x100` into `+0x6B0`.
///
/// # Original
/// - Ghidra: `FUN_807a02c0` at `0x807A02C0` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a02c0_FUN_807a02c0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, cached aim `+0x784`, facing
///   `+0x6B2`, angle copy `+0x6B0`, flag word `+0x77C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One effect spawn through `0x800F69F0`, one `0x800F6410` direction write, one
/// `0x801611C0` angle query, and the three field writes above.
///
/// # Safety
/// `this` must be live and the effect/scene-node managers initialised.
///
/// # Confidence
/// medium - the branch structure, the record orders and the `1.5`/`10.0`/`60`
/// constants were re-read from the raw words; dropping the compiler's dead
/// second delta triple and reading `0x801611C0` as `(dx, dz)` follow the
/// translated siblings [`sand_pillar_retire_target`] and [`place_spawned_actor_from_record_80762ce0`] rather than a proof.
pub unsafe fn start_jump_to_next_point_807a02c0(this: usize) {
    let puku = DaWmPuku::at(this);
    let body = DBaseActor::at(this);
    // observed: 0x800F8050 writes the scene-node world position into the
    // three-float destination, with `this` as the second argument.
    let mut node = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(D_WM_ENEMY_GET_NEXT_POINT_INFO, node.as_mut_ptr() as u32, this as u32);

    // observed: 0x8081BE40 is the effect table; +0x4 is the shared scale
    // (1.5), +0x74/+0x7C/+0x80 the three factors, +0x78 the effect id (60).
    let scale = platform::read_f32(crate::platform::rel(0x8081_BE44));
    call_f32x3_u32x5(
        0x800F_69F0,
        platform::read_f32(crate::platform::rel(0x8081_BEB4)), // 10.0
        platform::read_f32(crate::platform::rel(0x8081_BEBC)) * scale,
        platform::read_f32(crate::platform::rel(0x8081_BEC0)) * scale,
        this as u32,
        node.as_mut_ptr() as u32,
        0,
        platform::read_u16(crate::platform::rel(0x8081_BEB8)) as i16 as i32 as u32, // 60
        0x8037_7DE0,
    );

    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let moved = node[0] != x || node[1] != y || node[2] != z;

    let (delta_x, delta_z);
    if moved {
        delta_x = node[0] - x;
        let delta_y = node[1] - y;
        delta_z = node[2] - z;
        let mut record = crate::platform::GuestLocal::new( [delta_x, delta_y, delta_z]);
        abi_call2!(0x800F_6410, this, record.as_mut_ptr() as u32);
    } else {
        delta_x = puku.unk_784() - x;
        let delta_y = puku.unk_788() - y;
        delta_z = puku.unk_78c() - z;
        let mut record = crate::platform::GuestLocal::new( [delta_x, delta_y, delta_z]);
        abi_call2!(0x800F_6410, this, record.as_mut_ptr() as u32);
    }

    // observed: 0x801611C0 takes only the x/z pair; the y delta is spilled and
    // never read by it.
    let facing = call_f32x2(C_M_ATAN2S, delta_x, delta_z) as u16;
    puku.set_unk_6b2(facing);
    puku.set_unk_77c(0);
    // observed: `lha`/`sth` make this a plain 16-bit copy.
    puku.set_unk_6b0(body.angle().x() as u16);
}
