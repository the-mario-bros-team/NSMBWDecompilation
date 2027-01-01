//! `daEnEatJugem_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DBaseActor, DaEnEatJugem, JugemModelRecord};

/// Vtable of daEnEatJugem_c, stored at +0x60 by the constructor.
const CLASS_VTABLE: usize = 0x80B4_5B20;
/// Vtable written into the +0x584 animation holder by the constructor.
const BLEND_HOLDER_VTABLE: usize = 0x80B3_30E0;
/// The float 1.0 used as the blend weight of the throw clip (eat_jugem_bind_model_and_throw_clip_80a55220).
const ONE: usize = 0x80B2_CE60;
/// Fixed state descriptor returned by get_fixed_state_descriptor_80a555b0; not listed in states.txt.
const FIXED_STATE_DESCRIPTOR: usize = 0x8035_8104;
/// Module data at `0x80B4_5B10`.
const STR_JUGEM: usize = 0x80B4_5B10;
/// Module data at `0x80B4_5B00`.
const STR_G3D_JUGEM_BRRES: usize = 0x80B4_5B00;
/// Module data at `0x80B4_5B18`.
const STR_THROW: usize = 0x80B4_5B18;


/// Allocates and constructs the `0x5F0`-byte `jugem` actor.
///
/// The shortest constructor of this family: `0x801628C0(0x5F0)`, the base
/// constructor `0x80094E80`, the class vtable `0x80B45B20`, the model-holder
/// context at `+0x524` (`0x80069020`), the cleared word at `+0x540`, the model
/// record at `+0x544` (`0x80169CD0`) and the animation holder at `+0x584`
/// (`0x80168D10`, vtable replaced by `0x80B330E0`). The model and clip are
/// bound later by [`eat_jugem_bind_model_and_throw_clip_80a55220`].
///
/// # Original
/// - Ghidra: `FUN_80a54fc0` at `0x80A54FC0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54fc0_FUN_80a54fc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x5F0` bytes and installs two vtables.
///
/// # Safety
/// The allocator and every holder constructor must be callable.
///
/// # Confidence
/// medium - the size, every store and the call order are literal; the base
/// constructor's receiver is only implicit in `r3`.
pub unsafe fn da_en_eat_jugem_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x5F0) as usize;
    let jugem = DaEnEatJugem::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(CLASS_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, jugem.model_holder_addr());
        jugem.set_resource(0);
        call1(MDL_CT, jugem.model_record_addr());
        call1(FANM_CT, jugem.anim_holder_addr());
        platform::write_u32(jugem.anim_holder_addr() as usize, crate::platform::rel(BLEND_HOLDER_VTABLE as u32));
    }
    actor
}

/// Commits the `jugem` transform: matrix build, three rotation setters, scale
/// and model commit.
///
/// The position `+0xAC..+0xB4` and the three halfword angles `+0x100..+0x104`
/// are read first (the angles are copied out as halfwords). `0x801C0BD0`
/// rebuilds the `+0x5BC` matrix from the position, then `0x8016EDD0`,
/// `0x8016ECB0` and `0x8016EEF0` write the `+0x102`, `+0x100` and `+0x104`
/// angles into it. `0x8016A170` binds the matrix to the `+0x544` model record,
/// `0x8016A150` supplies the `+0xDC` scale vector, `0x8016A1A0` clears the last
/// slot and the record is committed through its own vtable `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a550f0` at `0x80A550F0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a550f0_FUN_80a550f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `jugem` actor with position `+0xAC`, angles `+0x100`, scale
///   `+0xDC`, matrix `+0x5BC` and model record `+0x544`.
///
/// # Returns
/// `1` on every call (the export declares `undefined4`).
///
/// # Side effects
/// Rewrites the `+0x5BC` matrix and commits the model record.
///
/// # Safety
/// The actor, its matrix scratch space and the model record must be live.
///
/// # Confidence
/// high - the matrix build, the three rotation writes, the scale bind and the
/// commit are literal; the position arguments reach `0x801C0BD0` in `f1`-`f3`,
/// as in [`bullet_bill_commit_transform_and_cache_model_offset_80aa6fc0`].
pub unsafe fn da_en_eat_jugem_draw(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let jugem = DaEnEatJugem::at(actor);
    let position = [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ];
    let mut scale = crate::platform::GuestLocal::new( [
        body.scale().x().to_bits(),
        body.scale().y().to_bits(),
        body.scale().z().to_bits(),
    ]);
    let angle_x = body.angle().x() as u16;
    let angle_y = body.angle().y() as u16;
    let angle_z = body.angle().z() as u16;

    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        jugem.scratch_matrix_addr(),
    );

    let mut value = crate::platform::GuestLocal::new( [angle_y]);
    call2(M_MTX_YROT_M, jugem.scratch_matrix_addr(), value.as_mut_ptr() as u32);
    value[0] = angle_x;
    call2(M_MTX_XROT_M, jugem.scratch_matrix_addr(), value.as_mut_ptr() as u32);
    value[0] = angle_z;
    call2(M_MTX_ZROT_M, jugem.scratch_matrix_addr(), value.as_mut_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, jugem.model_record_addr(), jugem.scratch_matrix_addr());
    call2(
        SCN_LEAF_SET_SCALE,
        jugem.model_record_addr(),
        scale.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, jugem.model_record_addr(), 0);

    let record = platform::read_u32(jugem.model_record_addr() as usize) as usize;
    let rec = JugemModelRecord::at(record as usize);
    call1(rec.unk_14() as usize, jugem.model_record_addr());
    1
}

/// Binds `g3d/jugem.brres`, the `jugem` model and the `throw` clip.
///
/// The model holder `+0x524` is reset with `0x800690C0`, the archive is loaded
/// with `0x800DF180` into `+0x540`, the model is looked up by name and bound to
/// `+0x544` with id `0x20`, and the `throw` animation is bound through
/// `0x801650D0`/`0x801651F0`. The blend weight is `0x80B2CE60` (`1.0f`).
///
/// # Original
/// - Ghidra: `FUN_80a55220` at `0x80A55220` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55220_FUN_80a55220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `jugem` actor whose holders are initialised here.
///
/// # Side effects
/// Loads an archive and initialises `+0x540`, `+0x544` and `+0x584`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and every holder must be
/// valid.
///
/// # Confidence
/// high - the three names, the two holder calls and every store are literal.
pub unsafe fn eat_jugem_bind_model_and_throw_clip_80a55220(actor: usize) {
    let jugem = DaEnEatJugem::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        jugem.model_holder_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_JUGEM) as u32,
        crate::platform::rel(STR_G3D_JUGEM_BRRES) as u32,
    );
    jugem.set_resource(resource);

    let model = crate::platform::GuestLocal::new( call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnEatJugem::OFFSET_RESOURCE) as u32,
        crate::platform::rel(STR_JUGEM) as u32,
    ));
    call6(
        MDL_CREATE,
        jugem.model_record_addr(),
        ((model.as_ptr() as *const u32)) as u32,
        jugem.model_holder_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, jugem.model_record_addr());

    let anim = call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnEatJugem::OFFSET_RESOURCE) as u32,
        crate::platform::rel(STR_THROW) as u32,
    );

    let mut pair = crate::platform::GuestLocal::new( [anim, *model]);
    call5(
        ANM_CHR_CREATE,
        jugem.anim_holder_addr(),
        pair.as_mut_ptr().add(1) as u32,
        pair.as_mut_ptr() as u32,
        jugem.model_holder_addr(),
        0,
    );

    let mut clip = crate::platform::GuestLocal::new( [anim]);
    call4(
        ANM_CHR_SET_ANM,
        jugem.anim_holder_addr(),
        jugem.model_record_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );

    w91_call_f64_2(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ONE)) as f64,
        jugem.model_record_addr(),
        jugem.anim_holder_addr(),
    );
}

/// Deleting destructor of the seventh `0x548`-byte descriptor shell.
///
/// Same guard/teardown shape as [`s_f_state_virtual_id_da_en_dokan_pakkun_down_destruct`]: the object is cleared through
/// `0x8015F800(object, 0)` and, when the mode is positive, its storage is
/// released through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a55550` at `0x80A55550` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55550_FUN_80a55550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, both calls and the mode test are literal.
pub unsafe fn s_f_state_virtual_id_da_en_eat_jugem_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Returns the fixed state descriptor `0x80358104`.
///
/// The neighbouring shells return `0x80358084` ([`get_state_80a50490`]); this one
/// returns a different record. `0x80358104` is also the constant produced by
/// the `wanwan` block (header item 77), so it is a shared record and does not
/// identify this class by itself.
///
/// # Original
/// - Ghidra: `FUN_80a555b0` at `0x80A555B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a555b0_FUN_80a555b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358104`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_fixed_state_descriptor_80a555b0() -> u32 {
    FIXED_STATE_DESCRIPTOR as u32
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Five unrolled steps, each invoking the `+0xC` slot of the owner found at
/// `object + 0x30`, then a recursive call on the fifth owner. Same algorithm
/// as [`s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a556a0` at `0x80A556A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a556a0_FUN_80a556a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the `+0xC` slot's
/// receiver is inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_eat_jugem_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A5_56A0u32), || s_f_state_virtual_id_da_en_eat_jugem_super_id(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_dokan_pakkun_down_is_same_name`]: `0x802E1C40` searches for
/// `0x3A` (`:`) in each string and the two suffixes are compared with
/// `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80a55780` at `0x80A55780` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55780_FUN_80a55780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the callee roles are inferred.
pub unsafe fn s_f_state_id_da_en_eat_jugem_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the seventh shell.
///
/// # Original
/// - Ghidra: `FUN_80a55840` at `0x80A55840` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55840_FUN_80a55840.c`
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
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn s_f_state_id_da_en_eat_jugem_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`s_f_state_id_da_en_eat_jugem_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a55870` at `0x80A55870` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a55870_FUN_80a55870.c`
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
/// low - same literal reshuffle as [`s_f_state_id_da_en_eat_jugem_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_eat_jugem_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
