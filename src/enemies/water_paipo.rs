//! `daEnWaterPaipo_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgBgStage, DaEnWaterPaipo};

/// Module data at `0x8042_9DD0`.
const DATA_80429DD0: usize = 0x8042_9DD0;
/// Module data at `0x80B7_95F8`.
const STATE_80B795F8: usize = 0x80B7_95F8;
/// Module data at `0x80B6_C6A8`.
const VTABLE_80B6C6A8: usize = 0x80B6_C6A8;
/// Module data at `0x8037_7C48`.
const DATA_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const DATA_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_C6A0`.
const STR_PAIPO: u32 = 0x80B6_C6A0;
/// Module data at `0x80B6_C690`.
const STR_G3D_PAIPO_BRRES: u32 = 0x80B6_C690;
/// Module data at `0x80B3_285C`.
const F32_80B3285C: usize = 0x80B3_285C;


/// Clamps the actor's height to the scene floor and enters `0x80B795F8`.
///
/// `0x8006CDE0()` and `0x800955F0(actor)` run first. The floor is read from the
/// scene global `0x80429DD0` at `+0x8FEC4`; when the actor's `+0xB0` is below
/// it, `+0xB0` is snapped to the floor and the state switches.
///
/// # Original
/// - Ghidra: `FUN_80b22680` at `0x80B22680` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22680_FUN_80b22680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Side effects
/// May write `actor + 0xB0` and switch the class state.
///
/// # Safety
/// The scene global must hold a live pointer and `actor` must be live.
///
/// # Confidence
/// medium - the clamp and the state switch are literal; the `+0x8FEC4` field's
/// role is `// inferred:` from its use as a floor.
pub unsafe fn da_en_water_paipo_execute_state_waki(actor: usize) {
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    let scene = platform::read_u32(DATA_80429DD0) as usize;
    let rec_scene = AgBgStage::at(scene as usize);
    let floor = rec_scene.unk_8fec4();
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < floor {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(floor);
        switch_state(actor, crate::platform::rel(STATE_80B795F8));
    }
}

// --- 132b.14 `0x80B22750` halfword-angle ground clamp with `qr3` ------------

/// Advances the `+0x550` halfword angle and clamps `+0xB0` to the stage surface.
///
/// The base steps `0x8006CD90`/`0x800955F0` run first, the `s16` angle at
/// `+0x550` advances by `0x300`, and the **same halfword** is then read as one
/// unsigned 16-bit value through a `psq_l ...,qr3` load (`GQR3 = 0x00050005`,
/// `W = 1`, `I = 3`, so `(f32)(u16)`), scaled by `1/256` and passed through the
/// sine helper `0x80237BD0`. The result lifts `+0xB0` by `2.0 * sin` above the
/// stage surface height at `0x80429DD0 + 0x8FEC4`.
///
/// # Original
/// - Ghidra: `FUN_80b22750` at `0x80B22750` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22750_FUN_80b22750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x550` the `s16` angle, `+0xB0` the height to clamp.
///
/// # Side effects
/// Writes `+0x550` and `+0xB0` and calls one `main.dol` sine helper.
///
/// # Safety
/// The stage object and the sine tables behind `0x80237BD0` must be mapped.
///
/// # Confidence
/// medium - the `qr3` widen, the `0x300` step, the `1/256` scale and the surface
/// offset are literal; the angle's role beyond "phase of a vertical bob" is
/// `// inferred:` from the single call site.
pub unsafe fn da_en_water_paipo_execute_state_move(this: usize) {
    call1(D_BASE_ACTOR_CALC_SPEED_X, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    let angle = crate::game::layouts::DaEnWaterPaipo::at(this as usize).unk_550().wrapping_add(0x300);
    crate::game::layouts::DaEnWaterPaipo::at(this as usize).set_unk_550(angle);

    // observed: `psq_l f1,0(r1+0xA),qr3,W=1` re-reads the halfword just stored;
    // `GQR3 = 0x00050005` makes it `(f32)(u16)` with scale 1.
    let widened = crate::game::layouts::DaEnWaterPaipo::at(this as usize).unk_550() as f32;
    let warped = call1_f64_ret_f64(MATH_SIN_F_IDX, (read_f32(crate::platform::rel(0x80B3_2874)) * widened) as f64);

    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let rec_stage = AgBgStage::at(stage as usize);
    let lift = (read_f32(crate::platform::rel(0x80B3_2878)) as f64 * warped) as f32;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(rec_stage.unk_8fec4() + lift);
}


/// Allocates the `0x558`-byte `paipo` actor.
///
/// `0x801628C0(0x558)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B6C6A8` at `+0x60`, the `+0x524` model block, the cleared `+0x540` and
/// the `+0x544` holder built by `0x8016A2F0`.
///
/// # Original
/// - Ghidra: `FUN_80b221d0` at `0x80B221D0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b221d0_FUN_80b221d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x558` bytes, initialises the model block and the holder.
///
/// # Safety
/// The allocator, the base constructor and the holder constructor must be
/// callable.
///
/// # Confidence
/// high - the size, the vtable and every store are literal.
pub unsafe fn da_en_water_paipo_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x558) as usize;
    let water_paipo = DaEnWaterPaipo::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B6C6A8) as u32);
        call1(D_HEAP_ALLOCATOR_CT, water_paipo.unk_524_addr());
        water_paipo.set_unk_540(0);
        call1(SMDL_CT, water_paipo.unk_544_addr());
    }
    actor
}

/// Binds `g3d/paipo.brres` and the `paipo` clip.
///
/// The `+0x524` model block is configured, `g3d/paipo.brres` loads into
/// `+0x540`, the model goes to the `+0x544` holder with element size `0x20`,
/// and `0x80064BD0` finishes the holder.
///
/// # Original
/// - Ghidra: `FUN_80b222e0` at `0x80B222E0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b222e0_FUN_80b222e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x558`-byte `paipo` actor.
///
/// # Side effects
/// Loads a BRRES archive and creates the holder.
///
/// # Safety
/// The archive manager, the model block and the holder must be valid.
///
/// # Confidence
/// high - both resource names, the element size and every call are literal.
pub unsafe fn water_paipo_load_model_80b222e0(actor: usize) {
    let water_paipo = DaEnWaterPaipo::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        water_paipo.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DATA_80377C48),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(DATA_8042A038) + 4,
        crate::platform::rel(STR_PAIPO),
        crate::platform::rel(STR_G3D_PAIPO_BRRES),
    );
    water_paipo.set_unk_540(model);

    let clip = call2(RES_FILE_GET_RES_MDL, (actor + DaEnWaterPaipo::OFFSET_UNK_540) as u32, crate::platform::rel(STR_PAIPO));
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call6(
        SMDL_CREATE,
        water_paipo.unk_544_addr(),
        clip_ref.as_mut_ptr() as u32,
        water_paipo.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, water_paipo.unk_544_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, water_paipo.unk_524_addr());
}

/// Spawns the fifteen-word effect block below the actor.
///
/// The record is `{ 0, x, y - 10.0, z, 1.0, 1.0, 1.0, 0.0 x 8 }`, built from
/// the actor position at `+0xAC`..`+0xB4`. `0x800B8700(actor + 0x484, record,
/// 1)` consumes it and `0x802DCA98(record, 0x80A0B5A0, 0x3C, 1)` starts the
/// emitter with the actor's callback.
///
/// # Original
/// - Ghidra: `FUN_80b22540` at `0x80B22540` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22540_FUN_80b22540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x600`-byte `waterbubble` actor.
///
/// # Returns
/// Whatever `0x800B8700` returns.
///
/// # Side effects
/// Allocates/initialises one emitter and one effect block.
///
/// # Safety
/// The `+0x484` owner block and the two callees must be valid.
///
/// # Confidence
/// medium - the record contents and both calls are literal; the exact record
/// layout expected by `0x800B8700` is `// inferred:` from the printed field
/// writes.
pub unsafe fn water_paipo_create_ice_80b22540(actor: usize) -> u32 {
    let water_paipo = DaEnWaterPaipo::at(actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[1] = crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits();
    record[2] = (crate::game::layouts::DBaseActor::at(actor as usize).pos().y() - 10.0f32).to_bits();
    record[3] = crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits();
    record[4] = read_f32(crate::platform::rel(F32_80B3285C)).to_bits();
    record[5] = read_f32(crate::platform::rel(F32_80B3285C)).to_bits();
    record[6] = read_f32(crate::platform::rel(F32_80B3285C)).to_bits();

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        water_paipo.unk_484_addr(),
        record.as_mut_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        record.as_mut_ptr() as u32,
        crate::platform::rel(W94_FN_80A0B5A0) as u32,
        0x3C,
        1,
    );
    result
}

/// Releases a `Wm_en_pakkun` object: runs the shared teardown, then the second
/// release callback when a positive reference count is passed.
///
/// # Original
/// - Ghidra: `FUN_80b22a20` at `0x80B22A20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22a20_FUN_80b22a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - actor to release; may be null.
/// - `mode` - positive values request the second release callback.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Two engine callbacks, the second only for a positive `mode`.
///
/// # Safety
/// `this` must be null or a live `Wm_en_pakkun` actor.
///
/// # Confidence
/// high - the null guard, call order and `> 0` test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_water_paipo_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// First of the five argument-swapping `0x802DCBFC` forwarders.
///
/// # Original
/// - Ghidra: `FUN_80b22b40` at `0x80B22B40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22b40_FUN_80b22b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - the body is the literal three-register shuffle and `interface_call`
/// models the hidden `r12` this-adjust pointer, exactly like [`s_f_state_id_da_en_iga_puku_execute_state`].
pub unsafe fn s_f_state_id_da_en_water_paipo_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping `0x802DCBFC` forwarder, byte-identical to
/// [`s_f_state_id_da_en_water_paipo_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b22b70` at `0x80B22B70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b22b70_FUN_80b22b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`s_f_state_id_da_en_water_paipo_execute_state`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_water_paipo_execute_state`].
pub unsafe fn s_f_state_id_da_en_water_paipo_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
