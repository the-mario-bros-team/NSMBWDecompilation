//! `daWmBossBase_c`: the shared base of the map's Koopaling and Kameck actors,
//! with the broom they ride, 26 functions.
//!
//! Start at [`da_wm_boss_base_ctor`] (the constructor). The fields are typed by the
//! [`DaWmBossBase`] view of guest memory
//! (`layouts/worldmap/daWmBossBase_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecPlayEffectAtPositionPosition;
use crate::game::layouts::RecPublishRideAnchorPointPoint;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::RecDaWmBossBaseCreateModelNames;
use crate::game::layouts::{DBaseActor, DWCamera, DWmActor, DWmDemoActor, DaWmBossBase, FBase, Rec80789c60Record, RecDaWmBossBaseCreateModelPart, RecDaWmBossBaseCtorCursor, Ret802B9210, WmBossBaseUnk420};
use super::engine::*;

/// Data table at `0x807C_FA38`, indexed by `da_wm_boss_base_create_model`.
const TBL_807CFA38: usize = 0x807C_FA38;

/// Data table at `0x807C_FAA0`, indexed by `check_current_cut_in_table_80789d90`.
const TBL_807CFAA0: usize = 0x807C_FAA0;

/// `"?fff?"`
const STR_FFF: usize = 0x807C_FA64;
/// `"g3d/.brres"`
const STR_G3D_BRRES: usize = 0x8081_9208;
/// `"g3d/%s.brres"`
const STR_G3D_N_BRRES: usize = 0x8081_9214;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_9224;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_9238;
/// `"Koopa"`
const STR_KOOPA: usize = 0x8081_8C78;
/// `daWmBossBase_c`'s vtable.
const VTABLE: u32 = 0x8081_92F4;


/// Constructs a `daWmYoganPillar_c` actor in place.
///
/// Installs class vtable `0x808192F4` at `+0x60`, initialises the motion
/// holder at `+0x184`, clears `+0x1A0`, initialises `+0x1A4`, and builds a
/// 0x38-byte, six-element array at `+0x1E4`. It then initialises the
/// `0x803295D8` sub-object at `+0x3A8`, clears `+0x3EC`, installs interface
/// vtable `0x807FEF40` at `+0x39C`, copies the float at `0x807CFA08` into
/// `+0x3F0`/`+0x3F4`, zeroes the three-word records at `+0x3F8..+0x400`,
/// stores the self pointer at `+0x408`, and installs vtable `0x808193A8` at
/// `+0x404`.
///
/// # Original
/// `FUN_80787990`, `0x80787990`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80787990_FUN_80787990.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated actor object.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the object fields, builds one array, and calls the base constructor
/// `0x800F5FD0` (Ghidra drops its `this` argument).
///
/// # Safety
/// `actor` must point to the fields written here and the called constructors
/// must be initialised.
///
/// # Confidence
/// medium - the body and zero-fill loop are explicit; the class name is
/// `// inferred:` from the adjacent state table.
pub unsafe fn da_wm_boss_base_ctor(actor: usize) -> usize {
    let boss_base = DaWmBossBase::at(actor);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    platform::write_u32(actor + DaWmBossBase::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, boss_base.heap_allocator_addr());
    boss_base.set_unk_1a0(0);
    // unknown: 0x80169CD0 initialises an embedded motion sub-object.
    abi_call1!(MDL_CT, boss_base.model_addr());
    // unknown: 0x806F0060/0x8064B270 are the element constructor and
    // destructor passed to the array builder 0x802DC9A0.
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1E4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    boss_base.set_unk_3a0(0);
    boss_base.set_unk_39c(0x8032_95D8);
    boss_base.set_unk_3a4(0);
    abi_call1!(M_ALLOCATOR_CT, actor + 0x3A8);
    let speed = platform::read_u32(crate::platform::rel(0x807C_FA08));
    boss_base.set_unk_3ec((0) as i32);
    boss_base.set_unk_39c(crate::platform::rel(0x807F_EF40));
    boss_base.set_unk_3f0(f32::from_bits(speed));
    boss_base.set_unk_3f4(speed);

    let mut cursor = actor + 0x3F8;
    if cursor < actor + 0x404 {
        let mut count = ((actor + 0x40F) - cursor) / 0xC;
        while count != 0 {
            platform::write_u32(cursor, 0);
            RecDaWmBossBaseCtorCursor::at(cursor).set_unk_4(speed);
            RecDaWmBossBaseCtorCursor::at(cursor).set_unk_8(speed);
            cursor += 0xC;
            count -= 1;
        }
    }

    boss_base.set_unk_408(actor as u32);
    boss_base.set_unk_404(crate::platform::rel(0x8081_93A8));
    actor
}


/// Registers an unnamed class object and repeats one default word three times.
///
/// # Original
/// `FUN_8078A280`, `0x8078A280`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078a280_FUN_8078a280.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x808191E4..0x808191F8`, `0x80832D10..0x80832D18` and
/// `0x80832D0C`; calls [`push_registry_node_80600160`] with node `0x80832D00`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_8078a280() {
    platform::write_u32(crate::platform::rel(0x8081_91E4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_91F0), platform::read_u32(crate::platform::rel(0x807C_FAFC)));
    platform::write_u32(crate::platform::rel(0x8081_91F4), platform::read_u32(crate::platform::rel(0x807C_FB00)));
    platform::write_u32(crate::platform::rel(0x8081_91F8), platform::read_u32(crate::platform::rel(0x807C_FB04)));
    push_registry_node_80600160(0, crate::platform::rel(0x8078_A330), crate::platform::rel(0x8083_2D00));
    let shared = platform::read_u32(crate::platform::rel(0x807C_FB08));
    platform::write_u32(crate::platform::rel(0x8083_2D10), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D14), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D18), shared);
    platform::write_u32(crate::platform::rel(0x8083_2D0C), platform::read_u32(0x8042_CF84));
}

// ---------------------------------------------------------------------------
// Wave 89 - `0x8078` bucket
// ---------------------------------------------------------------------------

/// Tears down the actor class whose in-place constructor is [`da_wm_boss_base_ctor`].
///
/// Restores class vtable `0x808192F4` at `+0x60` (the one written by the
/// constructor), destroys the object at `+0x428` through its virtual `+0x08`,
/// destroys the interface object at `+0x39C`, destroys the six-element `0x38`
/// array at `+0x1E4`, and then releases the five embedded sub-objects at
/// `+0x1A4`, `+0x184`, `+0x158` and `+0x13C` plus the base object. The final
/// free flag mirrors the standard one-argument release path.
///
/// # Original
/// - Ghidra: `FUN_80787ae0` at `0x80787AE0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787ae0_FUN_80787ae0.c`
///
/// # Arguments
/// * `object` - candidate actor; ignored when zero.
/// * `free` - positive when the storage should also be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Rewrites the vtable, runs four destructors and the base destructor
/// `0x800F2770`, and optionally calls the allocator free `0x80162920`.
///
/// # Safety
/// `object` must be null or a live actor built by [`da_wm_boss_base_ctor`], and no
/// aliasing reference may survive the call.
///
/// # Confidence
/// high - every store and call is literal, and the vtable, array shape and
/// offsets match the wave-88 constructor [`da_wm_boss_base_ctor`].
pub unsafe fn da_wm_boss_base_dtor(object: usize, free: i32) -> usize {
    let boss_base = DaWmBossBase::at(object);
    let demo = DWmDemoActor::at(object);
    if object != 0 {
        let embedded = boss_base.unk_428() as usize;
        platform::write_u32(object + DaWmBossBase::OFFSET_VPTR, crate::platform::rel(VTABLE));
        if embedded != 0 {
            // unknown: virtual +0x08 destroys the +0x428 sub-object.
            vmethod1(embedded, 0x08, 1);
        }
        // observed: the `object + 0x39C != 0` guard is tautological.
        abi_call2!(BANM_DT, object + 0x39C, 0);
        // unknown: 0x802DCA98 empties the embedded element array
        // (`0x38`-byte elements, six of them) using 0x8064B270.
        abi_call4!(0x802D_CA98, object + 0x1E4, crate::platform::rel(0x8064_B270u32), 0x38, 6);
        abi_call2!(MDL_DT, boss_base.model_addr(), 0xFFFF_FFFF);
        abi_call2!(D_HEAP_ALLOCATOR_DT, boss_base.heap_allocator_addr(), 0xFFFF_FFFF);
        if object != 0 {
            abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
            abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
            abi_call2!(D_WM_ACTOR_DT, object, 0);
        }
        if free > 0 {
            abi_call1!(F_BASE_DL, object);
        }
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 115, group 3: the `broom` ride object and its placement helpers
// (0x807883E0..0x8078A410)
//
// The strings `ride_wait_broom`/`broom` identify this actor. `+0x334` is its
// mode word, `+0x41C` the "active" byte, `+0x420` the ride model and `+0x438`
// the slot array read by [`check_boss_animation_stopped_80789e60`]. The `0x38`-stride part adapters at
// `+0x1E4` and the `+0x3EC`/`+0x3F8` indices are shared by the placement
// bodies. Constant tables live at `0x807CFA50..0x807CFB64`.
// ---------------------------------------------------------------------------

/// Sets the broom to mode `0` and marks it active.
///
/// # Original
/// - Ghidra: `FUN_807883E0` at `0x807883E0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807883e0_FUN_807883e0.c`
///
/// # Arguments
/// - `actor`: broom object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x334` and sets the byte `+0x41C`.
///
/// # Safety
/// `actor + 0x41C` must be writable.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn set_fields_334_41c_807883e0(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    boss_base.set_unk_334((0) as i32);
    boss_base.set_unk_41c(1);
}

/// Sets the broom mode to `1`.
///
/// # Original
/// - Ghidra: `FUN_807884D0` at `0x807884D0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807884d0_FUN_807884d0.c`
///
/// # Arguments
/// - `actor`: broom object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `1` at `+0x334`.
///
/// # Safety
/// `actor + 0x334` must be writable.
///
/// # Confidence
/// high - the single store is literal.
pub unsafe fn set_field_334_807884d0(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    boss_base.set_unk_334((1) as i32);
}

/// Sets the broom mode to `2` and runs the model's reset callback.
///
/// # Original
/// - Ghidra: `FUN_80788530` at `0x80788530` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788530_FUN_80788530.c`
///
/// # Arguments
/// - `actor`: broom object; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Vtable slot `+0xA0`, then clears `+0x418`, `+0x33C` and the active byte
/// `+0x41C`.
///
/// # Safety
/// `actor + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the slot and the three stores are literal.
pub unsafe fn set_boss_mode_two_80788530(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    boss_base.set_unk_334((2) as i32);
    abi_call1!(ptr_at(ptr_at(actor + DaWmBossBase::OFFSET_VPTR) + 0xA0), actor as u32);
    boss_base.set_unk_418(0);
    boss_base.set_unk_33c((0) as i32);
    boss_base.set_unk_41c(0);
}

/// Promotes the broom to mode `1` when the model reports it is grounded.
///
/// # Original
/// - Ghidra: `FUN_80788580` at `0x80788580` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788580_FUN_80788580.c`
///
/// # Arguments
/// - `actor`: broom object; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0xA4`; when it returns non-zero calls [`set_field_334_807884d0`]
/// and sets `+0x41C`.
///
/// # Safety
/// `actor + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the guard, call and two stores are literal.
pub unsafe fn set_boss_mode_one_when_ready_80788580(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    if abi_call1!(ptr_at(ptr_at(actor + DaWmBossBase::OFFSET_VPTR) + 0xA4), actor as u32) != 0 {
        set_field_334_807884d0(actor);
        boss_base.set_unk_41c(1);
    }
}

/// Places the broom on its ride model or resets it to mode `1`.
///
/// # Original
/// - Ghidra: `FUN_807885D0` at `0x807885D0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807885d0_FUN_807885d0.c`
///
/// # Arguments
/// - `actor`: broom object; position `+0xAC..+0xB4`, gate byte `+0x124`,
///   ride model `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x124` is clear it calls [`set_field_334_807884d0`]; otherwise it passes the
/// ride model's `+0x1C` value and the current position to `0x80788B50` with
/// the truncated count `(int)model[+0x18]`, then calls `0x80788CB0`.
///
/// # Safety
/// `actor` and the model at `+0x420` must be live.
///
/// # Confidence
/// medium - the guard, offsets and argument order are literal; the two callees
/// are identified only by address.
pub unsafe fn start_boss_jump_in_place_807885d0(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    let body = DBaseActor::at(actor);
    if !body.draw_enabled() {
        set_field_334_807884d0(actor);
        return;
    }
    let model = boss_base.unk_420() as usize;
    let boss_member = WmBossBaseUnk420::at(model);
    let mut point = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        body.pos().z().to_bits(),
    ]);
    let amount = boss_member.unk_18() as i32;
    call_f32x3_u32x4(
        crate::platform::rel(0x8078_8B50),
        boss_member.unk_1c(),
        platform::read_f32(crate::platform::rel(0x807C_FA50)),
        platform::read_f32(crate::platform::rel(0x807C_FA50)),
        actor as u32,
        point.as_mut_ptr() as u32,
        amount as u32,
        0,
    );
    abi_call1!(crate::platform::rel(0x8078_8CB0), actor);
}

/// Returns whether the current player's `+0x5F4` word is zero.
///
/// # Original
/// - Ghidra: `FUN_80789A60` at `0x80789A60` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789a60_FUN_80789a60.c`
///
/// # Arguments
/// None. The player manager is read from `0x8042A284`.
///
/// # Returns
/// `1` when the word is zero, otherwise `0` (the export returns
/// `countLeadingZeros(word) >> 5`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8042A284` must hold a live manager pointer.
///
/// # Confidence
/// high - the mask and the shift are literal.
pub unsafe fn is_global_8042a284_field_5f4_zero_80789a60() -> u32 {
    let manager = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(manager);
    (wm_camera.unk_5f4() as u32).leading_zeros() >> 5
}

/// Copies the nine placement-table words onto the stack and returns one.
///
/// # Original
/// - Ghidra: `FUN_80789B10` at `0x80789B10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789b10_FUN_80789b10.c`
///
/// # Arguments
/// - `index`: table index `0..8`; the export performs no bounds check.
///
/// # Returns
/// The selected word from `0x807CFA78..0x807CFA98`.
///
/// # Side effects
/// None beyond the stack copy.
///
/// # Safety
/// `index` must be in `0..9`.
///
/// # Confidence
/// high - the nine loads and the indexed return are literal.
pub unsafe fn read_placement_word_80789b10(index: i32) -> u32 {
    // observed: the nine words are copied to `r1+8` and `lwzx` reads
    // `r1 + 8 + index * 4` with no bounds check.
    let words = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(crate::platform::rel(0x807C_FA78)),
        platform::read_u32(crate::platform::rel(0x807C_FA7C)),
        platform::read_u32(crate::platform::rel(0x807C_FA80)),
        platform::read_u32(crate::platform::rel(0x807C_FA84)),
        platform::read_u32(crate::platform::rel(0x807C_FA88)),
        platform::read_u32(crate::platform::rel(0x807C_FA8C)),
        platform::read_u32(crate::platform::rel(0x807C_FA90)),
        platform::read_u32(crate::platform::rel(0x807C_FA94)),
        platform::read_u32(crate::platform::rel(0x807C_FA98)),
    ]);
    platform::read_u32((words.as_ptr() as u32).wrapping_add((index as u32) << 2) as usize)
}

/// Switches the broom's active part and re-times its animation.
///
/// # Original
/// - Ghidra: `FUN_80789B80` at `0x80789B80` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789b80_FUN_80789b80.c`
///
/// # Arguments
/// - `duration`: clip duration in seconds; `0` is replaced by `1.0`.
/// - `actor`: broom object; slot array `+0x438`, part base `+0x1E4`.
/// - `slot`: requested part index; out-of-range slots fall back to `5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the slot name with `0x8023A0B0`, and when the index changes copies
/// the old index/ratio, stores the new part, sets the two `0x807CFA9C` /
/// `0x807CFA50` rates divided by `duration`, and re-arms the part's alpha with
/// `0x80168FE0`.
///
/// # Safety
/// `actor` must be live and the slot array at `+0x438` readable.
///
/// # Confidence
/// medium - the export drops the first argument of `0x80168FE0`; the value is
/// recovered from the otherwise unused `DAT_807CFA08` load.
pub unsafe fn switch_boss_animation_80789b80(duration: f32, actor: usize, slot: i32) {
    let boss_base = DaWmBossBase::at(actor);
    let name = platform::read_u32(
        boss_base.unk_438() as usize + (slot as usize) * 4,
    );
    let mut index = slot;
    if abi_call2!(RES_FILE_GET_RES_ANM_CHR, actor + 0x1A0, name) == 0 {
        index = 5;
    }
    if index != boss_base.unk_3ec() {
        let mut length = duration;
        if length == platform::read_f32(crate::platform::rel(0x807C_FA08)) {
            length = platform::read_f32(crate::platform::rel(0x807C_FA50));
        }
        boss_base.set_unk_3f8((boss_base.unk_3ec() as u32) as i32);
        boss_base.set_unk_3fc(platform::read_f32(crate::platform::rel(0x807C_FA50)));
        boss_base.set_unk_3ec(index);
        boss_base.set_unk_400((platform::read_f32(crate::platform::rel(0x807C_FA9C)) as f64 / length as f64) as f32);
        boss_base.set_unk_3f0(platform::read_f32(crate::platform::rel(0x807C_FA08)));
        boss_base.set_unk_3f4(((platform::read_f32(crate::platform::rel(0x807C_FA50)) as f64 / length as f64) as f32).to_bits());
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_FA08)),
            (actor + (index as usize) * 0x38 + 0x1E4) as u32,
        );
    }
}

/// Advances the broom's two animation parts and clamps their ratios.
///
/// # Original
/// - Ghidra: `FUN_80789C60` at `0x80789C60` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789c60_FUN_80789c60.c`
///
/// # Arguments
/// - `actor`: broom object; animation wrapper `+0x39C`, two `0x0C`-byte
///   records starting at `+0x3F0`, indices `+0x3EC`/`+0x3F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops two slots with `0x80165780`, runs the active part's `+0x14`
/// callback twice, advances and clamps each ratio to
/// `[0x807CFA08, 0x807CFA50]`, then pushes the two rates into
/// `0x801656C0`.
///
/// # Safety
/// `actor` must be live with both parts initialised.
///
/// # Confidence
/// medium - the loops and stores are literal; the callback is an indirect call
/// whose receiver is not printed by the export.
pub unsafe fn advance_boss_animation_blend_80789c60(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    for i in 0..2 {
        abi_call2!(0x8016_5780, actor + 0x39C, i);
    }
    let high = platform::read_f32(crate::platform::rel(0x807C_FA50));
    let low = platform::read_f32(crate::platform::rel(0x807C_FA08));
    let mut record = actor;
    for _ in 0..2 {
        let part = actor
            + Rec80789c60Record::at(record).unk_3ec() as usize * 0x38
            + 0x1E4;
        vmethod0(part, 0x14);
        let value = Rec80789c60Record::at(record).unk_3f0() + Rec80789c60Record::at(record).unk_3f4();
        Rec80789c60Record::at(record).set_unk_3f0(value);
        if value > high {
            Rec80789c60Record::at(record).set_unk_3f0(high);
        }
        if Rec80789c60Record::at(record).unk_3f0() < low {
            Rec80789c60Record::at(record).set_unk_3f0(low);
        }
        record += 0xC;
    }
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        boss_base.unk_3f0(),
        (actor + 0x39C) as u32,
        0,
        (actor + boss_base.unk_3ec() as usize * 0x38 + 0x1E4) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        boss_base.unk_3fc(),
        (actor + 0x39C) as u32,
        1,
        (actor + boss_base.unk_3f8() as usize * 0x38 + 0x1E4) as u32,
    );
}

/// Stops the slot selected by `+0x438` and releases its part.
///
/// # Original
/// - Ghidra: `FUN_80789E60` at `0x80789E60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789e60_FUN_80789e60.c`
///
/// # Arguments
/// - `actor`: broom object; name object `+0x1A0`, slot array `+0x438`.
/// - `slot`: requested slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the slot name with `0x8023A0B0`; when it is absent the slot becomes
/// `5`, then releases the `0x38`-stride part at `+0x1E4` with `0x80169020`.
///
/// # Safety
/// `actor` must be live and the slot array readable.
///
/// # Confidence
/// high - the fallback, stride and call are literal.
pub unsafe fn check_boss_animation_stopped_80789e60(actor: usize, slot: i32) -> u32 {
    let boss_base = DaWmBossBase::at(actor);
    let name = platform::read_u32(
        boss_base.unk_438() as usize + (slot as usize) * 4,
    );
    let mut index = slot;
    if abi_call2!(RES_FILE_GET_RES_ANM_CHR, actor + 0x1A0, name) == 0 {
        index = 5;
    }
    abi_call1!(FANM_IS_STOP, actor + (index as usize) * 0x38 + 0x1E4)
}

/// Recomputes the broom's lean angle from the stick and the slope.
///
/// # Original
/// - Ghidra: `FUN_8078A170` at `0x8078A170` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a170_FUN_8078a170.c`
///
/// # Arguments
/// - `actor`: broom object; input angle `+0x430`, smoothed lean `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the `0x801611C0` result from the folded `2^52` integer sequence,
/// scales it by `0x8042DCD8`, clamps it to `[0x807CFAEC, 0x807CFAC0]` when it
/// leaves the neutral band, then low-passes the lean with
/// `0x807CFA64`/`0x807CFA58`.
///
/// # Safety
/// `actor` must be live at `+0x430`/`+0x434`.
///
/// # Confidence
/// medium - the folded integer-to-float sequence is reproduced bit for bit;
/// the two clamp bounds are pool values.
pub unsafe fn compute_angle_to_player_8078a170(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    let body = DBaseActor::at(actor);
    let target = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(target);
    let dx = demo.unk_ac() - body.pos().x();
    let dz = demo.unk_b4() - body.pos().z();
    let raw = platform::guest_fn!(0x8016_11C0, fn(f32, f32) -> i16)(dx, dz);
    let bits = 0x4330_0000_0000_0000u64
        | ((raw as i32 as u32) ^ 0x8000_0000) as u64;
    let angle = ((f64::from_bits(bits) - read_f64(crate::platform::rel(0x807C_FAC8))) as f32)
        * platform::read_f32(0x8042_DCD8);
    boss_base.set_unk_430(angle);
    let neutral = platform::read_f32(crate::platform::rel(0x807C_FA08));
    if angle < neutral && angle < platform::read_f32(crate::platform::rel(0x807C_FAEC)) {
        boss_base.set_unk_430(platform::read_f32(crate::platform::rel(0x807C_FAEC)));
    }
    if neutral < boss_base.unk_430()
        && platform::read_f32(crate::platform::rel(0x807C_FAC0)) < boss_base.unk_430()
    {
        boss_base.set_unk_430(platform::read_f32(crate::platform::rel(0x807C_FAC0)));
    }
    boss_base.set_unk_434(platform::read_f32(crate::platform::rel(STR_FFF)) * boss_base.unk_434()
            + platform::read_f32(crate::platform::rel(0x807C_FA58)) * boss_base.unk_430());
}

/// Handles one command of the point-result date-file screen.
///
/// The first phase (when `run_first` is non-zero) dispatches `0x2A`, `0x2D`,
/// `0x3A`, `0x3B` and `0x76`: it copies the model position out of `0x80788AE0`,
/// lifts it by the `vtable[0x88]` height, submits `wm_effect_record_submit`
/// records `0x4E`/`0x4F`/`0x50`, spawns the door object and arms the `+0x424`
/// ten-frame countdown. The second phase always runs and finishes the screen by
/// setting `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_807886e0` at `0x807886E0` (1,004 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807886e0_FUN_807886e0.c`
///
/// # Arguments
/// * `this` - screen object; vtable `+0x60`, state `+0x4`, countdown `+0x424`,
///   record `+0x420`, finished flag `+0x139`.
/// * `command` - `0x2A`, `0x2D`, `0x3A`, `0x3B`, `0x76`, `0x88`; `-1` returns.
/// * `run_first` - non-zero runs the submit phase before the state phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Submits effect records, spawns `0x80785600`, ticks the countdown and writes
/// the visibility/finished bytes.
///
/// # Safety
/// `this`, `[0x8042A27C]` and `[this+0x420]` must be live; the vtable slots
/// must be callable.
///
/// # Confidence
/// medium - all six command arms, the four vtable slots and the five effect ids
/// are literal; `0x80788AE0`/`0x80788B50`/`0x80788CB0` stay address-only.
pub unsafe fn handle_boss_cut_command_807886e0(this: usize, command: i32, run_first: i32) {
    let boss_base = DaWmBossBase::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    if command == -1 {
        return;
    }
    let state = (fbase.params() & 0xFF) as i32;

    if run_first != 0 {
        if command == 0x2A {
            body.set_draw_enabled(true);
            let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
            let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
            // 0x80788760..0x8078877C: f2 = position.x (0x50) and f1 =
            // position.y (0x54); `position.z` is only copied to 0x58, never
            // loaded into f3, so the slot takes two floats plus `this` in r3.
            let height = platform::guest_fn!(ptr_at(vtable + 0x88), fn(f32, f32, u32) -> f32)(
                position[1],
                position[0],
                this as u32,
            );
            position[1] += height;
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x4Eu32,
                body.pos().addr,
                1u32
            );
            call_f32x3_u32x4(
                crate::platform::rel(0x8078_8B50),
                platform::read_f32(crate::platform::rel(0x807C_FA54)), // observed: 13.0
                platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                this as u32,
                position.as_ptr() as u32,
                0x2Du32,
                0u32,
            );
        } else if command == 0x2D {
            let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
            abi_call1!(ptr_at(vtable + 0x98), this);
        } else if command == 0x3A {
            if state == 3 || state == 4 {
                let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
                abi_call1!(ptr_at(vtable + 0x68), this);
            } else {
                let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
                position[1] -= platform::read_f32(crate::platform::rel(0x807C_FA0C)); // observed: 100.0
                call_f32x3_u32x4(
                    crate::platform::rel(0x8078_8B50),
                    platform::read_f32(crate::platform::rel(0x807C_FA5C)), // observed: 5.0
                    platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                    platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                    this as u32,
                    position.as_ptr() as u32,
                    0x0Fu32,
                    1u32,
                );
                boss_base.set_unk_424(10);
            }
        } else if command == 0x3B {
            if state == 2 {
                let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(crate::platform::rel(0x8078_8AE0), position.as_mut_ptr(), this);
                let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
                // 0x807888B0..0x807888D0: same f2 = x / f1 = y / r3 = this
                // contract; no f3 is loaded.
                position[1] += platform::guest_fn!(ptr_at(vtable + 0x88), fn(f32, f32, u32) -> f32)(
                    position[1],
                    position[0],
                    this as u32,
                );
                let variant = abi_call1!(ptr_at(vtable + 0x8C), this);
                call_f32x3_u32x4(
                    crate::platform::rel(0x8078_8B50),
                    platform::read_f32(crate::platform::rel(0x807C_FA60)), // observed: 10.0
                    platform::read_f32(crate::platform::rel(0x807C_FA58)), // observed: 0.1
                    platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                    this as u32,
                    position.as_ptr() as u32,
                    variant,
                    0u32,
                );
                abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    0x50u32,
                    body.pos().addr,
                    1u32
                );
            }
        } else if command == 0x76 {
            if state != 3 && state != 4 {
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_SOUND,
                    platform::read_u32(0x8042_A27C),
                    0x4Fu32,
                    body.pos().addr,
                    1u32
                );
            }
        }
    }

    if command == 0x2A {
        if abi_call1!(crate::platform::rel(0x8078_9A60), this) != 0 && abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            let record = boss_base.unk_420() as usize;
    let boss_member = WmBossBaseUnk420::at(record);
            abi_call5!(
                S_LIB_ADD_CALC_ANGLE,
                (this + 0x102) as u32,
                0u32,
                boss_member.unk_20() as i16 as i32 as u32,
                boss_member.unk_22() as i16 as i32 as u32,
                boss_member.unk_24() as i16 as i32 as u32
            );
            // observed: the angle mirror is written before the zero test.
            let angle = body.angle().y() as u16;
            body.move_angle().set_y((angle) as i16);
            if angle == 0 {
                demo.set_unk_139(1);
            }
        }
    } else if command == 0x2D {
        let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
        abi_call1!(ptr_at(vtable + 0x9C), this);
    } else if command == 0x3A {
        if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            demo.set_unk_139(1);
        }
        if boss_base.unk_424() == 0 && state != 3 {
            abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
        }
        let countdown = boss_base.unk_424() - 1;
        boss_base.set_unk_424(countdown);
    } else if command == 0x3B {
        if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 {
            demo.set_unk_139(1);
        }
    } else if command == 0x88 {
        if boss_base.unk_334() == 1 {
            let vtable = ptr_at(this + DaWmBossBase::OFFSET_VPTR);
            abi_call1!(ptr_at(vtable + 0x68), this);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Runs the four-state body of the `broom` ride object after placement.
///
/// State 0 and state 1 lerp the broom's roll/pitch accumulator `+0x3C4` from
/// its rate `+0x3C8` and drive the three model scales at `+0xDC`; state 1 also
/// spawns the `0x272`-class helper `0x8075F9E0` once the ride is within ten
/// units of the dismount point, then runs the dismount arm (door spawn
/// `0x80785600`, part switch `0x80789B80`, world-map effect `0x80103390`) when
/// the reset flag `0x800F6390` fired this frame. State 2 releases the part and
/// advances to state 3, which returns 1.
///
/// # Original
/// - Ghidra: `FUN_80788cb0` at `0x80788CB0` (788 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788cb0_FUN_80788cb0.c`
///
/// # Arguments
/// * `this` - broom ride object; state `+0x338`, mode `+0x3CC`, dismount flag
///   `+0x33C`, part `+0x35C`, roll `+0x3C4`/`+0x3C8`, rider byte `+0x41C`,
///   parameter block `+0x420`.
///
/// # Returns
/// `1` when state 3 (finished) is reached, `0` for every other state.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x3C4`, `+0x338`, the four attitude caches and the
/// default-scene flag via `0x80785600`; spawns the dismount helper and posts
/// effect `0x17` through `0x80103390`.
///
/// # Safety
/// `this` must be a live broom object; `+0x420` must point at a parameter block
/// with a readable scale word at `+4` whenever a lerp runs.
///
/// # Confidence
/// high - both distance thresholds (100.0, 10.0), the `0.9`/`0.1` blend, the
/// four state words and every call argument are literal; the `0x2 - v` slot
/// idiom at `0x80788EE4` is `v == 2 ? 0 : 1`.
pub unsafe fn run_boss_jump_states_80788cb0(this: usize) -> u32 {
    let boss_base = DaWmBossBase::at(this);
    let body = DBaseActor::at(this);
    let mut reset = false;
    if abi_call1!(D_WM_DEMO_ACTOR_PROC_JUMP_BASE, this) != 0 {
        body.set_forward_speed(0.0);
        body.set_gravity(0.0);
        body.speed().set_y(0.0);
        body.set_fall_speed_limit(0.0);
        reset = true;
    }

    match boss_base.unk_338() {
        0 => {
            if boss_base.unk_3cc() == 0 {
                let do_lerp = if boss_base.unk_33c() == 0 {
                    true
                } else {
                    // observed: 0x801C1650 returns the squared distance in f1, and
                    // 0x802BE470 (a square root) takes it straight from f1.
                    let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, body.pos().addr);
                    f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C10))
                };
                if do_lerp {
                    let value = platform::read_f32(crate::platform::rel(STR_FFF))
                        * boss_base.unk_3c4()
                        + platform::read_f32(crate::platform::rel(0x807C_FA58)) * boss_base.unk_3c8();
                    boss_base.set_unk_3c4(value);
                    let parameters = boss_base.unk_420() as usize;
                    let parameters_obj = WmBossBaseUnk420::at(parameters);
                    let scale = parameters_obj.unk_4() * value;
                    body.scale().set_x(scale);
                    body.scale().set_y(scale);
                    body.scale().set_z(scale);
                }
            }
            if body.pos().y() < body.prev_pos().y() {
                boss_base.set_unk_338(1);
            }
        }
        1 => {
            if boss_base.unk_3cc() == 1 {
                let do_lerp = if boss_base.unk_33c() == 0 {
                    true
                } else {
                    // observed: 0x801C1650 returns the squared distance in f1, and
                    // 0x802BE470 (a square root) takes it straight from f1.
                    let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, body.pos().addr);
                    f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C10))
                };
                if do_lerp {
                    let value = platform::read_f32(crate::platform::rel(STR_FFF))
                        * boss_base.unk_3c4()
                        + platform::read_f32(crate::platform::rel(0x807C_FA58)) * boss_base.unk_3c8();
                    boss_base.set_unk_3c4(value);
                    let parameters = boss_base.unk_420() as usize;
                    let parameters_obj2 = WmBossBaseUnk420::at(parameters);
                    let scale = parameters_obj2.unk_4() * value;
                    body.scale().set_x(scale);
                    body.scale().set_y(scale);
                    body.scale().set_z(scale);
                }
            }
            if boss_base.unk_33c() != 0 && boss_base.unk_35c() == 9 {
                // observed: 0x801C1650 returns the squared distance in f1, and
                // 0x802BE470 (a square root) takes it straight from f1.
                let squared = call_u32x2_f32(0x801C_1650, (this + 0x40C) as u32, body.pos().addr);
                if f32_of_f32(0x802B_E470, squared) < platform::read_f32(crate::platform::rel(0x8081_4C24)) {
                    // observed: two single-precision arguments in f1/f2.
                    call_f32x2(
                        crate::platform::rel(0x8075_F9E0),
                        platform::read_f32(crate::platform::rel(0x807C_FA50)),
                        platform::read_f32(crate::platform::rel(0x807C_FA08)),
                    );
                }
            }
            if reset {
                if abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, platform::read_u32(0x8042_A1AC)) == 0x2A {
                    abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
                }
                if boss_base.unk_41c() == 0 {
                    let open = if boss_base.unk_334() == 2 {
                        0u32
                    } else {
                        1u32
                    };
                    abi_call1!(crate::platform::rel(0x8078_5600), open);
                } else {
                    if boss_base.unk_334() == 2 {
                        abi_call1!(crate::platform::rel(0x8078_5600), 0u32);
                    }
                    call_f32_u32x2(
                        crate::platform::rel(0x8078_9B80),
                        platform::read_f32(crate::platform::rel(0x807C_FA5C)),
                        this as u32,
                        4u32,
                    );
                }
                boss_base.set_unk_338(2);
                if (boss_base.unk_33c() == 0
                    || boss_base.unk_35c() != 9)
                    && platform::read_u8(0x8042_A24D) != 7
                {
                    abi_call5!(
                        D_WM_EFFECT_MANAGER_PLAY_EFFECT,
                        platform::read_u32(0x8042_A26C),
                        0x17u32,
                        body.pos().addr,
                        body.angle().addr,
                        crate::platform::rel(0x8083_2D10u32)
                    );
                }
            }
        }
        2 => {
            let present = boss_base.unk_41c();
            if (present != 0 && abi_call2!(crate::platform::rel(0x8078_9E60), this, 4u32) != 0) || present == 0 {
                call_f32_u32x2(crate::platform::rel(0x8078_9B80), platform::read_f32(crate::platform::rel(0x807C_FA5C)), this as u32, 0u32);
                boss_base.set_unk_338(3);
            }
        }
        3 => return 1,
        _ => return 0,
    }

    0
}

/// Completes the spawn of a World-7 Koopa actor.
///
/// Runs the model/binding pass and the pre-create hooks, snapshots the pose,
/// chooses the per-player visibility (players 1 and 3 place the actor on the
/// `"Koopa"` node and aim it at the target object cell `0x8042A1A0`; player 2
/// drops it 100 units; player 0 hides it), then publishes the state word `6` and
/// allocates the 28-byte point record.
///
/// # Original
/// - Ghidra: `FUN_80787bd0` at `0x80787BD0` (620 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787bd0_FUN_80787bd0.c`
///
/// # Arguments
/// * `this` - the actor; player index in the low byte of `+0x004`, position
///   `+0x0AC`, scale `+0x0DC`, parameter record `+0x420`.
///
/// # Returns
/// `1` - the create callback always reports success.
///
/// # Side effects
/// Writes the pose, scale, state `+0x3E8`, the delta `+0x3DC..+0x3E4` and the new
/// record pointer `+0x428`, and allocates `0x1C` bytes at `0x802B9210`.
///
/// # Safety
/// `this` must be live, `+0x60` a valid class vtable and `+0x420` a readable
/// parameter block covering `+0x28`.
///
/// # Confidence
/// medium - every store, branch and constant is literal; the seven virtual slots
/// are fixed by their use but named only by offset.
pub unsafe fn finish_koopa_spawn_80787bd0(this: usize) -> u32 {
    let boss_base = DaWmBossBase::at(this);
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    actor_method0(this, 0x94);
    abi_call1!(crate::platform::rel(0x8078_8090), this);
    actor_method0(this, 0x78);
    abi_call1!(crate::platform::rel(0x8078_82E0), this);

    // Previous position snapshot.
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    // observed: vtable `+0xAC` returns f32; Ghidra prints a widening `(double)`.
    let speed = actor_method0_f32(this, 0xAC);
    wm.set_unk_134(speed);
    actor_method0(this, 0x90);

    let kind = fbase.params() & 0xFF;
    let param = boss_base.unk_420() as usize;
    let boss_member = WmBossBaseUnk420::at(param);
    let one = boss_member.unk_4();
    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);

    // 0x807CFA0C is 100.0f, 0x807CFA10 is 0.01f.
    let drop = platform::read_f32(crate::platform::rel(0x807C_FA0C));
    let small = platform::read_f32(crate::platform::rel(0x807C_FA10));

    if kind == 1 || kind == 3 {
        let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // 0x80788AE0 fills the buffer with the world position of node "Koopa".
        abi_call2!(crate::platform::rel(0x8078_8AE0), pos.as_mut_ptr() as u32, this);
        body.pos().set_x(pos[0]);
        body.pos().set_y(pos[1]);
        body.pos().set_z(pos[2]);
        let offset = actor_method0_f32(this, 0x88);
        let y = pos[1] + offset;
        body.pos().set_y(y);
        let target = platform::read_u32(0x8042_A1A0) as usize;
        let demo = DWmDemoActor::at(target);
        boss_base.set_unk_3dc(demo.unk_ac() - pos[0]);
        boss_base.set_unk_3e0(demo.unk_b0() - y);
        boss_base.set_unk_3e4(demo.unk_b4() - pos[2]);
    } else if kind == 2 {
        let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(crate::platform::rel(0x8078_8AE0), pos.as_mut_ptr() as u32, this);
        body.pos().set_x(pos[0]);
        body.pos().set_y(pos[1]);
        body.pos().set_z(pos[2]);
        body.pos().set_y(pos[1] - drop);
        body.scale().set_x(small);
        body.scale().set_y(small);
        body.scale().set_z(small);
    } else if kind == 0 {
        body.scale().set_x(small);
        body.scale().set_y(small);
        body.scale().set_z(small);
    }

    actor_method0(this, 0xA8);
    abi_call1!(crate::platform::rel(0x8078_83E0), this);
    actor_method0(this, 0x74);

    // 0x807CFA08 is 0.0f.
    boss_base.set_unk_3c4(0.0);
    boss_base.set_unk_434(0.0);
    boss_base.set_unk_3e8(6);

    let record = abi_call1!(0x802B_9210, 0x1C) as usize;
    let record_obj = Ret802B9210::at(record);
    if record != 0 {
        platform::write_u32(record, 0x8032_14B0);
        record_obj.set_unk_4(0);
        record_obj.set_unk_8(0);
        record_obj.set_unk_c(0);
        record_obj.set_unk_d(0);
        record_obj.set_unk_e(0);
        record_obj.set_unk_18(0);
    }
    let src = boss_base.unk_420() as usize;
    let src_obj = WmBossBaseUnk420::at(src);
    boss_base.set_unk_428(record as u32);
    // 0x80787DFC rejoins before these stores, even for guest address zero.
    if record != 0 || cfg!(feature = "guest-memory") {
        record_obj.set_unk_18((src + 0x26) as u32);
        let count = src_obj.unk_26() as i16 as i32 - 1;
        record_obj.set_unk_4(count as u32);
        let other = src_obj.unk_28() as i16 as i32;
        record_obj.set_unk_8(other as u32);
    }
    1
}

/// Loads the World-7 Koopa's BRRES and binds its six `0x38`-byte parts.
///
/// Builds the `g3d/<name>.brres` path from `+0x43C`, opens it through the NW4R
/// resource manager, binds the model holder `+0x1A4`, walks the five named part
/// slots at `+0x1E4` (names from the `+0x438` array), repeats name `0` in the
/// sixth slot at `+0x2FC`, sets each part byte from the `0x807CFA38` table,
/// re-arms each part at rate `1.0`, then runs [`switch_boss_animation_80789b80`] twice,
/// [`advance_boss_animation_blend_80789c60`], the `+0x39C` animation wrapper and the state hand-off.
///
/// # Original
/// - Ghidra: `FUN_80788090` at `0x80788090` (568 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788090_FUN_80788090.c`
///
/// # Arguments
/// * `actor` - the World-7 Koopa actor; resource holder `+0x184`, BRRES
///   `+0x1A0`, model holder `+0x1A4`, parts `+0x1E4`, part bytes `+0x218`,
///   sixth part `+0x2FC`/`+0x330`, wrapper `+0x39C`, class vtable `+0x60`,
///   state interface `+0x394`, name array `+0x438` and name `+0x43C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource holder, opens the BRRES, binds the six parts, constructs
/// the `+0x39C` wrapper and posts the animation/class slots.
///
/// # Safety
/// `actor` must be a fresh actor whose `+0x43C` points at a NUL-terminated name
/// and whose `+0x438` array holds six readable name pointers; the NW4R resource
/// manager cell `G_RES_MNG` must be live.
///
/// # Confidence
/// medium - every call, stride, flag and rate is literal; only the roles of the
/// part slots and of the `+0x218` byte (visibility/animation flag) are inferred.
pub unsafe fn da_wm_boss_base_create_model(actor: usize) {
    let boss_base = DaWmBossBase::at(actor);
    // unknown: 0x800690C0 creates the 0x20-byte resource holder (mode -1).
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        boss_base.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    let name = boss_base.unk_43c();
    // observed: `0x80819208` is the literal "g3d/.brres" used only for its
    // length; `0x80819214` is the format "g3d/%s.brres".
    let suffix_length = abi_call1!(0x802D_C69C, crate::platform::rel(STR_G3D_BRRES));
    let name_length = abi_call1!(0x802D_C69C, name);
    let mut path = crate::platform::GuestLocal::new( [0u8; 0x100]);
    abi_call4!(
        SNPRINTF,
        path.as_mut_ptr() as u32,
        name_length + suffix_length + 1,
        crate::platform::rel(STR_G3D_N_BRRES),
        name
    );

    let brres = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        boss_base.unk_43c(),
        path.as_ptr() as u32
    );
    boss_base.set_unk_1a0(brres);

    let model = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A0, boss_base.unk_43c());
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80169D90 constructs the model-part adapter.
    abi_call6!(
        MDL_CREATE,
        boss_base.model_addr(),
        model_binding.as_mut_ptr() as u32,
        boss_base.heap_allocator_addr(),
        0x20,
        1,
        0
    );

    let names = boss_base.unk_438() as usize;
    for i in 0..5usize {
        let anim = abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            actor + 0x1A0,
            WmWordCell::at(names + RecDaWmBossBaseCreateModelNames::OFFSET_UNK_0 + i * 4).value()
        );
        if anim != 0 {
            let part = actor + 0x1E4 + i * 0x38;
            let mut model_arg = crate::platform::GuestLocal::new( [model]);
            let mut anim_arg = crate::platform::GuestLocal::new( [anim]);
            abi_call5!(
                ANM_CHR_CREATE,
                part as u32,
                model_arg.as_mut_ptr() as u32,
                anim_arg.as_mut_ptr() as u32,
                boss_base.heap_allocator_addr(),
                0
            );
            // observed: `0x807CFA38` holds five words {0,0,1,1,1}; the body
            // stores the low byte of each.
            RecDaWmBossBaseCreateModelPart::at(part).set_unk_34(platform::read_u32(crate::platform::rel(TBL_807CFA38) + i * 4) as u8);
            call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_FA50)), part as u32);
        }
    }

    // The sixth part repeats name 0.
    let anim = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x1A0,
        platform::read_u32(names)
    );
    if anim != 0 {
        let mut model_arg = crate::platform::GuestLocal::new( [model]);
        let mut anim_arg = crate::platform::GuestLocal::new( [anim]);
        abi_call5!(
            ANM_CHR_CREATE,
            (actor + 0x2FC) as u32,
            model_arg.as_mut_ptr() as u32,
            anim_arg.as_mut_ptr() as u32,
            boss_base.heap_allocator_addr(),
            0
        );
        boss_base.set_unk_330(1);
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_FA50)), (actor + 0x2FC) as u32);
    }

    let mut wrapper_arg = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80165520 constructs the 8-byte animation wrapper (mode 8).
    abi_call5!(
        ANM_CHR_BLEND_CREATE,
        actor + 0x39C,
        wrapper_arg.as_mut_ptr() as u32,
        8,
        boss_base.heap_allocator_addr(),
        0
    );

    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || switch_boss_animation_80789b80(1.0, actor, 3));
    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || switch_boss_animation_80789b80(1.0, actor, 0));
    crate::platform::in_frame(crate::platform::rel(0x8078_9C60u32), || advance_boss_animation_blend_80789c60(actor));
    abi_call2!(MDL_SET_CALLBACK, boss_base.model_addr(), actor + 0x404);
    // observed: the class vtable is at `+0x60`, but `this` is `actor`.
    let class_vtable = platform::read_u32(actor + DaWmBossBase::OFFSET_VPTR) as usize;
    abi_call1!(
        platform::read_u32(class_vtable + 0x7C) as usize,
        actor as u32
    );
    vmethod1(actor + 0x1A4, 0x18, (actor + 0x39C) as u32);
    // unknown: 0x800F2A40 is a thin tail call into 0x800B4050(handle, 0).
    abi_call1!(0x800F_2A40, boss_base.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, boss_base.heap_allocator_addr());
}

/// Tail-calls the name table `0x807CFAF0` with count `3`.
///
/// # Original
/// - Ghidra: `FUN_8078a270` at `0x8078A270` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a270_FUN_8078a270.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x800F6D60`.
///
/// # Confidence
/// high - `r4 = 0x807CFAF0`, `r5 = 3` and the tail `b` are literal.
pub unsafe fn forward_to_hash_0bba0d02_e2db304b_8078a270(this: usize) -> u32 {
    abi_call3!(0x800F_6D60, this, crate::platform::rel(0x807C_FAF0u32), 3)
}

/// Tail-calls `0x800F6710` with two table pairs and flag `1`.
///
/// # Original
/// - Ghidra: `FUN_807882e0` at `0x807882E0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807882e0_FUN_807882e0.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x800F6710(this, 0x80819224, 0x80819238, 0x80819224, 1)`.
///
/// # Safety
/// `this` must be valid for `0x800F6710`.
///
/// # Confidence
/// high - both recomputed `-0x6DDC`/`-0x6DC8` table addresses, `r7 = 1` and
/// the tail branch are literal.
pub unsafe fn load_model_resources_807882e0(this: usize) -> u32 {
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    )
}

/// Places an effect at a world position and starts its animation.
///
/// # Original
/// - Ghidra: `FUN_80788b50` at `0x80788B50` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788b50_FUN_80788b50.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: `fmr f31,f3` and
///   `fmr f30,f2` save the second and third float arguments; `r6` is saved in
///   `r31` and stored to `+0x3CC`; `f1` and `r5` pass through to `0x800F6320`.
///
/// # Arguments
/// * `first` - jump speed handed to `0x800F6320` (f1).
/// * `speed_a` - stored to `+0x3C4`.
/// * `speed_b` - stored to `+0x3C8`.
/// * `this` - live effect actor (r3); position `+0xAC..+0xB4`, `+0x334`,
///   vtable-independent block `+0x338..+0x414`.
/// * `position` - pointer to three `f32`; the spawn position (r4).
/// * `param5` - frame count handed to `0x800F6320` (r5).
/// * `mode` - stored to `+0x3CC` (r6).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the target position, hands it to `0x800F6320`, starts animation slot
/// `3` through `0x80789B80` (rate `5.0`), then either passes the main.dol
/// pointer `0x80377DEC` (position already equal) or the position minus the
/// actor origin to `0x800F6410`, runs `0x80105240` with id `0x48` unless
/// `+0x334` is `2`, and caches the two speeds, the target position and a zero
/// at `+0x338`.
///
/// # Safety
/// `this` must be live, `position` must point at three readable floats, and the
/// main.dol tables `0x8042A27C`/`0x80377DEC` must be valid.
///
/// # Confidence
/// high - both float immediates are verified (`0x807CFA5C`=5.0) and the branch
/// pair is `fcmpu` + `bne` on `*position == +0xAC` and `position[2] == +0xB4`;
/// `0x80789B80` is a `(f32, object in r3, slot in r4)` call, confirmed against
/// its own raw words (`rlwinm r0,r4,2,0,29`, `lwz r5,0x438(r3)`).
pub unsafe fn start_boss_jump_to_position_80788b50(
    first: f32,
    speed_a: f32,
    speed_b: f32,
    this: usize,
    position: usize,
    param5: u32,
    mode: u32,
) {
    let boss_base = DaWmBossBase::at(this);
    let body = DBaseActor::at(this);
    let mut target = crate::platform::GuestLocal::new( [
        platform::read_f32(position),
        RecPlayEffectAtPositionPosition::at(position).unk_4(),
        RecPlayEffectAtPositionPosition::at(position).unk_8(),
    ]);
    // observed: `f1` and `r5` reach the call at 0x80788BA8 untouched.
    call_f32_u32x3(
        D_WM_DEMO_ACTOR_INIT_JUMP_BASE,
        first,
        this as u32,
        target.as_mut_ptr() as u32,
        param5,
    );
    let _ = call_f32_u32x2(
        crate::platform::rel(0x8078_9B80),
        platform::read_f32(crate::platform::rel(0x807C_FA5C)),
        this as u32,
        3,
    );

    // observed: the comparisons re-read `position` (`lfs f1,0x0(r30)`), not the
    // stack copy handed to 0x800F6320.
    if platform::read_f32(position) == body.pos().x()
        && RecPlayEffectAtPositionPosition::at(position).unk_8() == body.pos().z()
    {
        abi_call2!(0x800F_6410, this, 0x8037_7DEC);
    } else {
        let mut delta = crate::platform::GuestLocal::new( [
            platform::read_f32(position) - body.pos().x(),
            RecPlayEffectAtPositionPosition::at(position).unk_4() - body.pos().y(),
            RecPlayEffectAtPositionPosition::at(position).unk_8() - body.pos().z(),
        ]);
        abi_call2!(0x800F_6410, this, delta.as_mut_ptr() as u32);
    }

    boss_base.set_unk_3cc((mode) as i32);
    if (boss_base.unk_334() as u32) != 2 {
        abi_call4!(
            D_WM_SE_MANAGER_PLAY_SOUND,
            platform::read_u32(0x8042_A27C),
            0x48,
            body.pos().addr,
            1
        );
    }
    boss_base.set_unk_3c4(speed_a);
    boss_base.set_unk_3c8(speed_b);
    // observed: the three target words are re-read from `position`, not from the
    // stack copy that the two calls above received.
    boss_base.set_unk_40c(platform::read_f32(position));
    boss_base.set_unk_410(RecPlayEffectAtPositionPosition::at(position).unk_4());
    boss_base.set_unk_414(RecPlayEffectAtPositionPosition::at(position).unk_8());
    boss_base.set_unk_338((0) as i32);
}

/// Appears the `Wm_ro_pipeappear` object and drives it to the finished state.
///
/// The `+0x35C` word is a seven-arm state machine. State `0` starts part `2`
/// with the `5.0` rate; state `1` waits for [`check_boss_animation_stopped_80789e60`] to release that
/// part; state `2` transforms the anchor at `+0x340` through the scene matrix,
/// spawns the `Wm_ro_pipeappear` effect with the truncated `+0x10` count of the
/// model at `+0x420`, and hands the same point to `0x80789990` in mode `0`;
/// state `3` waits for the ride update `0x80788CB0` and [`is_global_8042a284_field_5f4_zero_80789a60`]; state
/// `0xE` caches the lowered position `+0xAC/+0xB0-150.0/+0xB4` into
/// `+0x374/+0x378/+0x37C`; state `0xF` advances that cached point with
/// `0x80160D10` and, when it arrives, clears `+0x124` and re-publishes through
/// `0x80789990` in mode `1`; state `0xB` sets the finished byte `+0x139`.
///
/// # Original
/// - Ghidra: `FUN_80789790` at `0x80789790` (508 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789790_FUN_80789790.c`
///
/// # Arguments
/// * `this` - ride object; state `+0x35C`, anchor `+0x340`, model `+0x420`,
///   position `+0xAC..+0xB4`, cached target `+0x374..+0x37C`, gate byte
///   `+0x124`, finished byte `+0x139`, angle pair `+0x102`/`+0x108`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state word, the two angle halfwords, the four cached target words,
/// the gate/finished bytes, and runs the effect spawn plus the two
/// `0x80789990` publications.
///
/// # Safety
/// `this` must be a live object; `+0x340` must point into the scene graph,
/// `+0x420` at a model record with readable floats at `+0x10`/`+0x14`, and
/// `0x8042A18C` must hold the live scene object.
///
/// # Confidence
/// high - all seven arms, every constant and the two stack vectors were
/// re-read from the raw words. `0x807CFA5C`=5.0, `0x807CFA68`=0.5,
/// `0x807CFA50`=1.0, `0x807CFA74`=150.0. Ghidra's `local_20`/`(longlong)iVar3`
/// is the `fctiwz` scratch double whose low word is reloaded as `r5`; it is not
/// a live local. `0x80100200` is the same `(dst, scene, node)` transform helper
/// already used by [`start_sub_player_exit_to_anchor_8077cfe0`] and [`run_course_entry_handover_8079f5f0`].
pub unsafe fn drive_pipe_appear_sequence_80789790(this: usize) {
    let boss_base = DaWmBossBase::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    match boss_base.unk_35c() {
        0 => {
            crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || switch_boss_animation_80789b80(platform::read_f32(crate::platform::rel(0x807C_FA5C)), this, 2)); // observed: 5.0
            boss_base.set_unk_35c((1) as i32);
        }
        1 => {
            // observed: the callee's `void` prototype drops the result the
            // caller tests (`cmpi cr0,3,r3,0` + `beq`).
            if abi_call2!(crate::platform::rel(0x8078_9E60), this, 2u32) != 0 {
                boss_base.set_unk_35c((2) as i32);
            }
        }
        2 => {
            // observed: the scene word is loaded at entry and kept in r30
            // across this call; the anchor `+0x340` is loaded after it.
            let scene = platform::read_u32(0x8042_A18C);
            abi_call1!(crate::platform::rel(0x8078_5600), 1u32);
            let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                scene,
                boss_base.unk_340()
            );
            // observed: the body copies the transformed point to both stack
            // slots before the call (`stfs` to `r1+0x20..0x28` then `r1+8..0x10`).
            let mut feedback = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
            let mut target = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
            let model = boss_base.unk_420() as usize;
    let boss_member = WmBossBaseUnk420::at(model);
            call_f32x3_u32x4(
                crate::platform::rel(0x8078_8B50),
                boss_member.unk_14(),
                platform::read_f32(crate::platform::rel(0x807C_FA68)), // observed: 0.5
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                this as u32,
                target.as_mut_ptr() as u32,
                // observed: `fctiwz` of the float at model+0x10 (NaN gives
                // `0x80000000`).
                (if boss_member.unk_10().is_nan() { i32::MIN } else { boss_member.unk_10() as i32 }) as u32,
                0,
            );
            set_camera_focus_point_80789990(this, 0, feedback.as_mut_ptr() as usize, 0);
            boss_base.set_unk_35c((3) as i32);
        }
        3 => {
            if abi_call1!(crate::platform::rel(0x8078_8CB0), this) != 0 && is_global_8042a284_field_5f4_zero_80789a60() != 0 {
                boss_base.set_unk_35c((0x0E) as i32);
            }
        }
        0x0E => {
            let lowered = body.pos().y() - platform::read_f32(crate::platform::rel(0x807C_FA74));
            body.angle().set_y(0);
            body.move_angle().set_y(0);
            boss_base.set_unk_374(body.pos().x().to_bits());
            boss_base.set_unk_37c(body.pos().z().to_bits());
            boss_base.set_unk_378(lowered);
            boss_base.set_unk_35c((0x0F) as i32);
        }
        0x0F => {
            if call_f32_u32x2(
                C_LIB_CHASE_POS,
                platform::read_f32(crate::platform::rel(0x807C_FA50)), // observed: 1.0
                body.pos().addr,
                (this + 0x374) as u32,
            ) != 0
            {
                body.set_draw_enabled(false);
                // observed: this arm passes `r1+0x20` without writing it; mode 1
                // of `0x80789990` never reads the vector, so a zero buffer is
                // equivalent and avoids claiming a stale value.
                let mut scratch = crate::platform::GuestLocal::new( [0f32; 3]);
                set_camera_focus_point_80789990(this, 1, scratch.as_mut_ptr() as usize, 0);
                boss_base.set_unk_35c((0x0B) as i32);
            }
        }
        0x0B => {
            if is_global_8042a284_field_5f4_zero_80789a60() != 0 {
                demo.set_unk_139(1);
            }
        }
        _ => {}
    }
}

/// Rebinds the `Koopa` pane of actor kind `0x280`.
///
/// # Original
/// - Ghidra: `FUN_80788ae0` at `0x80788AE0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80788ae0_FUN_80788ae0.c`
///
/// # Arguments
/// * `target` - value forwarded as the third argument of `0x80168230`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up actor kind `0x280` through `0x80162D50`, resolves its `+0x1A8` model
/// tree, finds the pane named `Koopa` (`0x8081_8C78`) with `0x80164F00` and
/// binds it with `0x80168230(object + 0x1A8, pane, target)`.
///
/// # Safety
/// The actor list must be initialised; a null lookup would fault at `+0x1A8`.
///
/// # Confidence
/// medium - identical to [`spawn_actor_at_koopa_node_80785580`]'s four-call binding sequence; the pane
/// name is the same string, but the lookup kind and `target` meaning are only
/// identified by argument shape.
pub unsafe fn write_koopa_node_position_80788ae0(target: u32) {
    // unknown: 0x80162D50 is the actor-list lookup (`kind`, `previous`); 0x280
    // is the requested kind and 0 the list head.
    let object = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x280, 0);
    let tree = abi_call1!(BMDL_GET_RES_MDL, object + 0x1A8);
    let mut holder = crate::platform::GuestLocal::new( [tree]);
    let pane = abi_call2!(M3D_GET_NODE_ID, holder.as_mut_ptr() as u32, crate::platform::rel(STR_KOOPA));
    abi_call3!(BMDL_GET_NODE_WORLD_MTX_MULT_VEC_ZERO, object + 0x1A8, pane, target);
}

/// Dispatches the eight per-kind handlers through the `0x808192BC` jump table.
///
/// # Original
/// - Ghidra: `FUN_80789a80` at `0x80789A80` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80789a80_FUN_80789a80.c`
///
/// # Arguments
/// * `kind` - handler index `0..=7`.
/// * `first` - forwarded as the first argument of the selected handler.
/// * `second` - forwarded as the second argument of the selected handler.
///
/// # Returns
/// The selected handler's result, or `0` for an out-of-range index.
///
/// # Side effects
/// Tail-calls one of `0x8078B5B0`, `0x8078BE30`, `0x8078C060`, `0x8078A3A0`,
/// `0x8078B7D0`, `0x8078BC10`, `0x8078B9F0` or `0x8078A740`.
///
/// # Safety
/// `first`/`second` must satisfy the selected handler's contract.
///
/// # Confidence
/// high - the table entries at `0x808192BC` are read from the REL and match the
/// eight `b 0x...` stubs in the raw words; `cmpli ...,7` with `bc 12,1` is the
/// unsigned default test.
pub unsafe fn dispatch_kind_handler_80789a80(kind: u32, first: u32, second: u32) -> u32 {
    match kind {
        0 => abi_call2!(crate::platform::rel(0x8078_B5B0), first, second),
        1 => abi_call2!(crate::platform::rel(0x8078_BE30), first, second),
        2 => abi_call2!(crate::platform::rel(0x8078_C060), first, second),
        3 => abi_call2!(crate::platform::rel(0x8078_A3A0), first, second),
        4 => abi_call2!(crate::platform::rel(0x8078_B7D0), first, second),
        5 => abi_call2!(crate::platform::rel(0x8078_BC10), first, second),
        6 => abi_call2!(crate::platform::rel(0x8078_B9F0), first, second),
        7 => abi_call2!(crate::platform::rel(0x8078_A740), first, second),
        _ => 0,
    }
}

/// Publishes a ride anchor point to the collision/director manager.
///
/// Mode `2` stores the point and reports handle `2` with the caller's extra word
/// at `+0x71C`; mode `0` stores the same point and reports handle `6`; mode `1`
/// stores nothing but reports handle `7` with a zeroed object/`+0x71C`. Any other
/// mode is a no-op.
///
/// # Original
/// - Ghidra: `FUN_80789990` at `0x80789990` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80789990_FUN_80789990.c`
///
/// # Arguments
/// * `this` - ride object; anchor vector at `+0x360..+0x368`, word at `+0`.
/// * `mode` - `0`, `1` or `2`.
/// * `point` - pointer to three `f32`; read only by modes `0` and `2`.
/// * `extra` - stored at manager `+0x71C` by mode `2` (mode `1` clears it).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0x360..+0x368`, and the manager words `+0x604`, `+0x5F0`,
/// `+0x5F4`, `+0x608`, `+0x624`, `+0x71C`.
///
/// # Safety
/// `0x8042A284` must hold the live manager and, in modes `0`/`2`, `point` must
/// be readable for three floats.
///
/// # Confidence
/// high - the three dispatch arms, the two vector copies and the differing
/// `+0x71C` writes were re-read from the raw words. Exact signature used by the
/// existing caller [`drive_pipe_appear_sequence_80789790`] at `0x8078_9990`:
/// `set_camera_focus_point_80789990(this: usize, mode: i32, point: usize, extra: u32)`.
pub unsafe fn set_camera_focus_point_80789990(this: usize, mode: i32, point: usize, extra: u32) {
    let boss_base = DaWmBossBase::at(this);
    if mode != 0 && mode != 1 && mode != 2 {
        return;
    }

    let manager = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(manager);
    if mode == 0 || mode == 2 {
        boss_base.set_unk_360(platform::read_f32(point));
        boss_base.set_unk_364(RecPublishRideAnchorPointPoint::at(point).unk_4());
        boss_base.set_unk_368(RecPublishRideAnchorPointPoint::at(point).unk_8());
        wm_camera.set_unk_5f4(((this + 0x360) as u32) as i32);
        wm_camera.set_unk_5f0((platform::read_u32(this)) as i32);
        wm_camera.set_unk_624(0);
        wm_camera.set_unk_608((0) as i32);
        if mode == 2 {
            wm_camera.set_unk_604((2) as i32);
            wm_camera.set_unk_71c(extra);
        } else {
            wm_camera.set_unk_604((6) as i32);
        }
    } else {
        wm_camera.set_unk_604((7) as i32);
        wm_camera.set_unk_5f4(((this + 0x360) as u32) as i32);
        wm_camera.set_unk_5f0((0) as i32);
        wm_camera.set_unk_624(0);
        wm_camera.set_unk_608((0) as i32);
        wm_camera.set_unk_71c(0);
    }
}

/// Tests whether the current director id is one of eight table values.
///
/// The id comes from `0x801015E0(0x8042A1AC)`; the table at `0x807CFAA0` holds
/// `42, 45, 58, 59, 43, 119, 120, 121`. The counter-obfuscated `cntlzw` chain
/// is the compiler's OR of the eight `id == table[i]` comparisons.
///
/// # Original
/// - Ghidra: `FUN_80789d90` at `0x80789D90` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80789d90_FUN_80789d90.c`
///
/// # Arguments
/// None; the manager comes from `0x8042A1AC`.
///
/// # Returns
/// `1` when the id matches any table entry, otherwise `0`.
///
/// # Side effects
/// One accessor call; no writes.
///
/// # Safety
/// `0x8042A1AC` must hold a live manager object.
///
/// # Confidence
/// high - the loop counter is 2 with four comparisons per pass (eight entries),
/// and the raw `or`/`neg`/`rlwinm` sequence at `0x80789DDC..E40` is the
/// boolean-OR idiom, not a bit mask. Table words read from the REL image.
pub unsafe fn check_current_cut_in_table_80789d90() -> u32 {
    let id = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, platform::read_u32(0x8042_A1AC));
    let mut matched = 0u32;
    for index in 0..8usize {
        if platform::read_u32(crate::platform::rel(TBL_807CFAA0) + index * 4) == id {
            matched = 1;
        }
    }
    matched
}
