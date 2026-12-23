//! `daWmGhost_c`: the Ghost House actor (`cobGhost`) with its break panels, 7
//! functions.
//!
//! Start at [`run_ghost_state_entry_80763c20`] (it runs the state entry and cue). The fields are
//! typed by the [`DaWmGhost`] view of guest memory
//! (`layouts/worldmap/daWmGhost_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmByteCell;
use super::engine::*;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmGhost};

/// Data table at `0x807C_EE88`, indexed by `da_wm_ghost_create_model`.
const TBL_807CEE88: usize = 0x807C_EE88;

/// Data table at `0x8081_5738`, indexed by `da_wm_ghost_create_model`.
const TBL_80815738: usize = 0x8081_5738;

/// `"cobGhost"`
const STR_COBGHOST: usize = 0x8081_5760;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_5750;


/// Initialises the three-array course-object base at `0x80763740`.
///
/// The `0x8076D3B0` constructor template with a wider instance: the animation
/// object at `+0x1A8` is followed by a `0x38`-stride array of six elements at
/// `+0x1B4`, a `0xC`-stride array of three elements at `+0x304` whose
/// constructor/destructor pair is `0x8016A2F0`/`0x8016A340`, and a second
/// `0x38`-stride array of three elements at `+0x328`.
///
/// # Original
/// - Ghidra: `FUN_80763740` at `0x80763740` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763740_FUN_80763740.c`
/// - Raw words: `bl 0x800F5FD0`; `li r0,-1` + `stw r0,0x184(r29)`;
///   `lis/addi 0x80815778` + `stw r4,0x60(r29)`; `bl 0x80069020(+0x18C)`;
///   `bl 0x8016A2F0(+0x1A8)`; `bl 0x802DC9A0(+0x1B4, 0x806F0060,
///   0x8064B270, 0x38, 6)`; `bl 0x802DC9A0(+0x304, 0x8016A2F0,
///   0x8016A340, 0xC, 3)`; `bl 0x802DC9A0(+0x328, 0x806F0060, 0x8064B270,
///   0x38, 3)`; `mr r3,r29`.
///
/// # Arguments
/// * `this` - writable storage for the new object.
///
/// # Returns
/// `this`, from the trailing `mr r3,r29`.
///
/// # Side effects
/// Runs the `0x800F5FD0` base constructor, installs vtable `0x8081_5778`,
/// initialises `+0x18C`, `+0x1A8` and the three array descriptors, and writes
/// the `+0x184` handle.
///
/// # Safety
/// `this` must be writable storage for the whole object.
///
/// # Confidence
/// high - each `0x802DC9A0` call carries its element size and count as literal
/// immediates, and the strides match the array fields in [`da_wm_koopa_jr_ctor`].
pub unsafe fn da_wm_ghost_ctor(this: usize) -> usize {
    let ghost = DaWmGhost::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    ghost.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(this + DaWmGhost::OFFSET_VPTR, crate::platform::rel(0x8081_5778));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x18C);
    abi_call1!(SMDL_CT, this + 0x1A8);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x304,
        0x8016_A2F0,
        0x8016_A340,
        0xC,
        3
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x328,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        3
    );
    this
}


// ---------------------------------------------------------------------------
// Wave 17: descriptor-less class registrations (0x80764270..0x807A1170)
//
// Eight boot-time registrations push one registry node each. They have no
// class-name string and no state table, so the class identity is `// unknown:`;
// the bodies are the exact BSS/REL-data initialisation and the
// `push_registry_node_80600160` link. These were deferred by wave 16 for class attribution;
// this pass preserves the explicit words without inventing a name.
// ---------------------------------------------------------------------------

/// Registers an unnamed class object and copies its parameter block.
///
/// The first four words initialise the class parameter block at `0x80815684`;
/// the node at `0x808326C0` links callback `0x80764300` with no context, and
/// `0x808326CC` receives the shared `0x8042CF84` value.
///
/// # Original
/// `FUN_80764270`, `0x80764270`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80764270_FUN_80764270.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80815684..0x80815698` and `0x808326CC`; calls
/// [`push_registry_node_80600160`] with node `0x808326C0`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_80764270() {
    platform::write_u32(crate::platform::rel(0x8081_5684), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_5690), platform::read_u32(crate::platform::rel(0x807C_EEAC)));
    platform::write_u32(crate::platform::rel(0x8081_5694), platform::read_u32(crate::platform::rel(0x807C_EEB0)));
    platform::write_u32(crate::platform::rel(0x8081_5698), platform::read_u32(crate::platform::rel(0x807C_EEB4)));
    push_registry_node_80600160(0, crate::platform::rel(0x8076_4300), crate::platform::rel(0x8083_26C0));
    platform::write_u32(crate::platform::rel(0x8083_26CC), platform::read_u32(0x8042_CF84));
}

/// World-map event handler for ids `0x5F`/`0x15`/`0x16`/`0x17`/`0x18`/`0x19`:
/// starts (or polls) one layout animation per id and submits effect record
/// `39`/`40`/`41`.
///
/// The open phase runs only when `start != 0`, but the poll phase always runs,
/// so an open call also advances the same flags in the same frame. `0x5F`, `0x17`
/// and `0x18` submit effect `41`, `0x16` submits `40`, `0x15` submits `39`, and
/// `0x19` submits no effect (it only prints the `0x8081576C` packet).
///
/// # Original
/// - Ghidra: `FUN_80763e50` at `0x80763E50` (1,056 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763e50_FUN_80763e50.c`
///
/// # Arguments
/// * `this` - the event object: layout owner `+0x1A8`, animations
///   `+0x1B4`/`+0x1EC`/`+0x224`/`+0x25C`/`+0x294`/`+0x2CC`, world position
///   `+0xAC`, finished flag `+0x139`, busy flag `+0x3D0`, class vtable `+0x60`.
/// * `event` - the event id; `-1` returns immediately.
/// * `start` - `0` = poll only, non-zero = run the open phase first.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x139`/`+0x3D0`, calls the four `0x8016` layout setters, the
/// animation-finish query `0x80169020` and the effect submit `0x80105240`.
///
/// # Safety
/// `this` and `[0x8042A27C]` must be live; the two class vtables at `+0x60` and
/// `+0x1A8` are dispatched through `ptr_at`.
///
/// # Confidence
/// medium - all six arms, both phases and every effect id are literal. The four
/// unclaimed helpers `0x800F60E0` / `0x800FD800` / `0x800FD820` / `0x80169020`
/// are named by address only.
pub unsafe fn handle_world_map_event_80763e50(this: usize, event: i32, start: u32) {
    let ghost = DaWmGhost::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if event == -1 {
        return;
    }
    if abi_call1!(0x800F_60E0, this) == 0 {
        demo.set_unk_139(1);
        return;
    }

    let zero = platform::read_f32(crate::platform::rel(0x807C_EEA0)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_EEA4)); // 1.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_EEA8)); // 2.4

    if start != 0 {
        let animation = this + 0x1A8;
        match event {
            0x5F => {
                // observed: only when the prologue stage is 4 and the event is
                // in stage 4 or 7 does this arm own the object.
                if abi_call1!(0x800F_D800, this) == 4
                    && (abi_call1!(0x800F_D820, this) == 4
                        || abi_call1!(0x800F_D820, this) == 7)
                {
                    ghost.set_unk_3d0(0);
                    abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                    let vtable = platform::read_u32(animation) as usize;
                    abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x2CC);
                    call_f32_u32(FANM_SET_FRAME, zero, (this + 0x2CC) as u32);
                    call_f32_u32(BANM_SET_RATE, one, (this + 0x2CC) as u32);
                    abi_call4!(
                        D_WM_SE_MANAGER_PLAY_SOUND,
                        platform::read_u32(0x8042_A27C),
                        41u32,
                        body.pos().addr,
                        1u32
                    );
                } else {
                    let vtable = platform::read_u32(this + DaWmGhost::OFFSET_VPTR) as usize;
                    abi_call1!(ptr_at(vtable + 0x68), this);
                }
            }
            0x15 => {
                if ghost.unk_3d0() == 0 {
                    abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                    let vtable = platform::read_u32(animation) as usize;
                    abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x1B4);
                    // observed: this is the one arm that inverts the pair.
                    call_f32_u32(BANM_SET_RATE, scale, (this + 0x1B4) as u32);
                    call_f32_u32(FANM_SET_FRAME, zero, (this + 0x1B4) as u32);
                    abi_call4!(
                        D_WM_SE_MANAGER_PLAY_SOUND,
                        platform::read_u32(0x8042_A27C),
                        39u32,
                        body.pos().addr,
                        1u32
                    );
                }
            }
            0x17 => {
                abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                let vtable = platform::read_u32(animation) as usize;
                abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x1EC);
                call_f32_u32(FANM_SET_FRAME, zero, (this + 0x1EC) as u32);
                call_f32_u32(BANM_SET_RATE, one, (this + 0x1EC) as u32);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    41u32,
                    body.pos().addr,
                    1u32
                );
            }
            0x16 => {
                abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                let vtable = platform::read_u32(animation) as usize;
                abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x224);
                call_f32_u32(FANM_SET_FRAME, zero, (this + 0x224) as u32);
                call_f32_u32(BANM_SET_RATE, one, (this + 0x224) as u32);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    40u32,
                    body.pos().addr,
                    1u32
                );
            }
            0x18 => {
                abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                let vtable = platform::read_u32(animation) as usize;
                abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x25C);
                call_f32_u32(FANM_SET_FRAME, zero, (this + 0x25C) as u32);
                call_f32_u32(BANM_SET_RATE, one, (this + 0x25C) as u32);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    41u32,
                    body.pos().addr,
                    1u32
                );
            }
            0x19 => {
                abi_call1!(0x8015_F730, crate::platform::rel(0x8081_576Cu32));
                abi_call2!(BMDL_REMOVE_ANM, animation, 0u32);
                let vtable = platform::read_u32(animation) as usize;
                abi_call2!(ptr_at(vtable + 0x18), animation, this + 0x294);
                call_f32_u32(FANM_SET_FRAME, zero, (this + 0x294) as u32);
                call_f32_u32(BANM_SET_RATE, one, (this + 0x294) as u32);
            }
            _ => {}
        }
    }

    // Poll phase: runs for both calls, after the open phase on an open call.
    match event {
        0x5F => {
            if abi_call1!(FANM_IS_STOP, this + 0x2CC) != 0 {
                demo.set_unk_139(1);
            }
        }
        0x15 => {
            if abi_call1!(FANM_IS_STOP, this + 0x1B4) != 0
                || ghost.unk_3d0() != 0
            {
                ghost.set_unk_3d0(1);
                demo.set_unk_139(1);
            }
        }
        0x17 => {
            if abi_call1!(FANM_IS_STOP, this + 0x1EC) != 0 {
                ghost.set_unk_3d0(0);
                demo.set_unk_139(1);
            }
        }
        0x16 => {
            ghost.set_unk_3d0(1);
            demo.set_unk_139(1);
        }
        0x18 => {
            if abi_call1!(FANM_IS_STOP, this + 0x25C) != 0 {
                ghost.set_unk_3d0(0);
                demo.set_unk_139(1);
            }
        }
        0x19 => {
            if abi_call1!(FANM_IS_STOP, this + 0x294) != 0 {
                ghost.set_unk_3d0(1);
                demo.set_unk_139(1);
            }
        }
        _ => {
            demo.set_unk_139(1);
        }
    }
}

/// Runs the `cobGhost` course object's state-entry and cue body.
///
/// The body runs once from the model-load callback `0x807638F0` after the model
/// is bound. It resolves the player state from the flag word at `+0x04` and
/// starts one of the two clip elements built by the constructor `0x80763740`
/// (element 0 at `+0x1B4`, element 2 at `+0x224`), then spawns effect `0x2B0`
/// and queues the resulting state as a cue.
///
/// # Original
/// - Ghidra: `FUN_80763c20` at `0x80763C20` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763c20_FUN_80763c20.c`
///
/// # Arguments
/// * `this` - live `cobGhost` object; `+0x04` flag word (low byte is the player
///   state key), position `+0xAC..+0xB4`, animator `+0x1A8`, the two used clip
///   elements `+0x1B4` (0) and `+0x224` (2) of the six built at stride `0x38`,
///   height `+0x1DC`, latch `+0x3D0` and state word `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3D4` and `+0x3D0`, starts a clip and zeroes its weight, spawns
/// effect `0x2B0` with the transition variant, and queues the cue state for
/// `200` frames (the fifth argument is accepted but not forwarded by
/// `0x801016B0`).
///
/// # Safety
/// `this` must be live with its animator and both clip elements initialised, and
/// `0x8042A1AC`/`0x8042A1A0` must hold the current context and player.
///
/// # Confidence
/// high - every branch, state value and constant is literal; the class name and
/// the six-element clip stride come from the constructor `0x80763740` and the
/// loader `0x80763A30` in the same window.
pub unsafe fn run_ghost_state_entry_80763c20(this: usize) {
    let ghost = DaWmGhost::at(this);
    let body = DBaseActor::at(this);
    // unknown: 0x8042A1AC is the current context record, 0x8042A1A0 the player
    // actor; 0x801016B0 only reads `r4..r6` of its five arguments.
    let context = platform::read_u32(0x8042_A1AC);
    let player = platform::read_u32(0x8042_A1A0);
    let mut variant = 0u32;

    ghost.set_unk_3d4(-1);
    ghost.set_unk_3d0(0);

    // unknown: 0x800FD8A0/0x800FD820/0x800FD880/0x800FD960/0x800FD980 are the
    // per-player state queries keyed by the low byte of `+0x04`.
    if abi_call1!(0x800F_D8A0, this) == 0 {
        if abi_call1!(0x800F_D820, this) == 1 {
            ghost.set_unk_3d4(14);
            abi_call2!(BMDL_REMOVE_ANM, this + 0x1A8, 0);
            vmethod1(this + 0x1A8, 0x18, (this + 0x224) as u32);
            call_f32_u32(FANM_SET_FRAME, 0.0, (this + 0x224) as u32);
            call_f32_u32(BANM_SET_RATE, 0.0, (this + 0x224) as u32);
            variant = 2;
        }
    } else {
        variant = 1;
        let mode = abi_call1!(0x800F_D820, this);
        if mode.wrapping_sub(2) < 4 || mode == 7 {
            // observed: modes 2..5 and 7 start clip element 0 and latch 13.
            vmethod1(this + 0x1A8, 0x18, (this + 0x1B4) as u32);
            call_f32_u32(FANM_SET_FRAME, 0.0, (this + 0x1B4) as u32);
            ghost.set_unk_3d4(13);
        } else if mode == 6 {
            // observed: the two weight calls are in the reverse order here.
            let state = if abi_call1!(0x800F_D880, this) != 0 {
                14
            } else {
                15
            };
            ghost.set_unk_3d4(state);
            vmethod1(this + 0x1A8, 0x18, (this + 0x224) as u32);
            call_f32_u32(BANM_SET_RATE, 0.0, (this + 0x224) as u32);
            call_f32_u32(FANM_SET_FRAME, 0.0, (this + 0x224) as u32);
        } else if (mode == 0 || mode == 8) && abi_call1!(0x800F_D880, this) == 0 {
            ghost.set_unk_3d0(1);
            vmethod1(this + 0x1A8, 0x18, (this + 0x1B4) as u32);
            let height = ghost.unk_1dc() - 1.0;
            call_f32_u32(FANM_SET_FRAME, height, (this + 0x1B4) as u32);
        }

        if abi_call1!(0x800F_D960, this) == 0 && abi_call1!(0x800F_D980, this) == 0 {
            variant = 0;
        }
    }

    abi_call5!(0x800F_2A00, 0x2B0, this, variant, body.pos().addr, 0);

    let state = ghost.unk_3d4();
    if state >= 0 {
        abi_call5!(0x8010_16B0, context, state as u32, this as u32, player, 200);
    }
}

/// Dispatches virtual slot `0x14` on the `0x1A8` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_807639f0` at `0x807639F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807639f0_FUN_807639f0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x1A8`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x1A8) + 0x14)(this + 0x1A8)`.
///
/// # Safety
/// `this + 0x1A8` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn call_member_1a8_slot_14_807639f0(this: usize) -> u32 {
    vmethod0(this + 0x1A8, 0x14);
    1
}

/// Rebuilds the model matrix from the live position and the stored angles.
///
/// The three `s16` fields at `+0x100`, `+0x102` and `+0x104` become the three
/// halfword axis slots, `0x801C0BD0` builds the matrix at `+0x7C` from the live
/// position `+0xAC..+0xB4`, and the matrix is then copied into the animation
/// object; the `+0xDC` transform and the zero selector follow.
///
/// # Original
/// - Ghidra: `FUN_80763b70` at `0x80763B70` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763b70_FUN_80763b70.c`
/// - Raw words: `lfs` of `0xB4`/`0xB0`/`0xAC` into `f3`/`f2`/`f1`;
///   `lha r5,0x100(r3)`, `lha r4,0x102(r3)`, `lha r0,0x104(r3)` stored as
///   halfwords; `addi r3,r3,0x7C` + `bl 0x801C0BD0` with those floats still in
///   `f1..f3`; `bl 0x8016EF50(+0x7C, &x, &y, &z)`; `bl 0x8016A170(+0x1A8,
///   +0x7C)`; `bl 0x8016A150(+0x1A8, +0xDC)`; `bl 0x8016A1A0(+0x1A8, 0)`.
///
/// # Arguments
/// * `this` - the actor: position at `+0xAC`, matrix at `+0x7C`, angles at
///   `+0x100`, colour/scale at `+0xDC`, animation object at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and the animation object at `+0x1A8`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// high - the exact twin of the already-translated [`da_wm_anchor_calc_model`]: same 176
/// bytes, same five calls, same halfword fields; only the `lfs` spill slots
/// (`+0x1C..+0x24`, dead in the C body) are not reproduced.
pub unsafe fn da_wm_ghost_calc_model(this: usize) {
    let body = DBaseActor::at(this);
    // observed: the three `lfs` loads feed `0x801C0BD0` as f1..f3, with the
    // matrix address in r3; the stack spills at r1+0x1C..0x24 are dead.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // Each axis slot is a two-halfword local; the C sets element 0 only.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = body.angle().x() as u16;
    y[0] = body.angle().y() as u16;
    z[0] = body.angle().z() as u16;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1A8, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1A8, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, this + 0x1A8, 0);
}

/// Rebuilds the six `cobGhost` break panels of the ghost-house actor.
///
/// # Original
/// - Ghidra: `FUN_80763a30` at `0x80763A30` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763a30_FUN_80763a30.c`
/// - Raw words: `bl 0x802dcd68` (`_savegpr`), then `0x800690C0(this+0x18C,
///   -1, *(G_GAME_HEAP), 0, 0x20)`; `0x800DF180(*(G_RES_MNG) + 4,
///   "cobGhost", "g3d/model.brres")`; `0x80239E30(&holder, "cobGhost")`;
///   `0x8016A3A0(this+0x1A8, &model, this+0x18C, 0x20, 1, 0)`; a six-trip loop
///   with `0x8023A0B0(&holder, name[i])` and `0x801650D0(this+0x1B4+i*0x38,
///   &model, &part, this+0x18C, 0)`; `0x800F2A20`, `0x800690E0`.
///
/// # Arguments
/// * `this` - ghost-house actor; resource accessor `+0x18C`, model binding
///   `+0x1A8`, six `0x38`-byte panel slots from `+0x1B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the `cobGhost` BRRES, builds the model binding, constructs the six
/// named sub-objects plus their `+0x1E8` flag byte, sets both animation speeds
/// to `0.0`, and releases the temporary accessor.
///
/// # Safety
/// `this` must own the whole `+0x18C..+0x2E0` region and the main.dol resource
/// manager at `G_RES_MNG` must be initialised.
///
/// # Confidence
/// high - the six names (`cobGhostOpen`, `cobGhostClose`, `cobGhostOut`,
/// `cobGhostCloseAll`, `cobGhostCloseWindow`, `cobGhostCloseDoor`), the `0x38`
/// stride and both string arguments are literal; the three loaders keep the
/// same shape as [`da_wm_anchor_create_model`].
pub unsafe fn da_wm_ghost_create_model(this: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; G_GAME_HEAP is the
    // main.dol arena handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // unknown: 0x800DF180 loads one BRRES out of the current stage archive.
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBGHOST),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    )]);
    // observed: 0x80239E30 takes the address of the holder local.
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        RES_FILE_GET_RES_MDL,
        holder.as_mut_ptr() as u32,
        crate::platform::rel(STR_COBGHOST)
    )]);
    abi_call6!(
        SMDL_CREATE,
        this + 0x1A8,
        model.as_mut_ptr() as u32,
        this + 0x18C,
        0x20,
        1,
        0
    );

    for i in 0..6usize {
        let slot = this + 0x1B4 + i * 0x38;
        let mut part = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            holder.as_mut_ptr() as u32,
            platform::read_u32(crate::platform::rel(TBL_80815738) + i * 4)
        ));
        let mut model_value = crate::platform::GuestLocal::new( model[0]);
        abi_call5!(
            ANM_CHR_CREATE,
            slot,
            (model_value.as_mut_ptr() as *mut u32) as u32,
            (part.as_mut_ptr() as *mut u32) as u32,
            this + 0x18C,
            0
        );
        WmByteCell::at(this + DaWmGhost::OFFSET_UNK_1E8 + i * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807CEE88) + i * 4) as u8,
        );
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_EEA0)), slot as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_EEA0)), slot as u32);
    }

    abi_call1!(0x800F_2A20, this + 0x1A8);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x18C);
}
