//! daEnJimenBigFpakkun_c: the large jimen (ground) fpakkun enemy, unit src/enemies/jimen_big_fpakkun.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine, and its own fields start at 0x524.
//! The Rust comment calls the allocated actor the kurage (jellyfish-family) actor; the listing shows only the holder setup and the calls below.
//! It owns a heap, a model, an animation holder, an allocator and two collision holders.
//! da_en_jimen_big_fpakkun_c_class_init is the allocating constructor and the only function that builds the actor.
//! jimen_big_fpakkun_release_three_collisions_80a8f2f0 is the teardown that releases the collision holders, da_en_jimen_big_fpakkun_final_update calls the two shared jimen pakkun base routines, and jimen_big_fpakkun_play_enemy_sound_80a8f470 requests one sound.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnJimenBigFpakkun};
use super::common_ag::*;
use crate::platform::rel;

/// `daEnJimenPakkunBase_c::calcMdl( void )`.
const DA_EN_JIMEN_PAKKUN_BASE_CALC_MDL: usize = 0x8002_F3F0;
/// `daEnJimenPakkunBase_c::calcCcInfo( void )`.
const DA_EN_JIMEN_PAKKUN_BASE_CALC_CC_INFO: usize = 0x8002_F540;


/// Allocates and builds the large fpakkun actor: it runs the base actor constructor, sets up the
/// heap, the model, the animation holder, the allocator and the two collision holders, and installs
/// the class identity last. Returns the new actor, or zero if the allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80a8ebd0` at `0x80A8EBD0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8ebd0_FUN_80a8ebd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x780` bytes and runs every holder constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the allocation size, both vtables and every sub-object call are
/// explicit; only the base-constructor receiver is inferred.
pub unsafe fn da_en_jimen_big_fpakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x780) as usize;
    let fpakkun = DaEnJimenBigFpakkun::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, VT_8030448C as u32);
        call1(D_HEAP_ALLOCATOR_CT, fpakkun.heap_addr());
        fpakkun.set_unk_540(0);
        call1(MDL_CT, fpakkun.model_addr());
        call1(FANM_CT, fpakkun.anim_addr());
        platform::write_u32(fpakkun.anim_addr() as usize, rel(DAT_80B330E0) as u32);
        fpakkun.set_unk_5bc(VT_803295D8 as u32);
        fpakkun.set_unk_5c0(0);
        fpakkun.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, fpakkun.allocator().addr);
        fpakkun.set_unk_5bc(VT_80329518 as u32);
        platform::write_u32(actor + 0x5E4, 0);
        call1(D_CC_CT, fpakkun.cc_addr());
        call1(D_CC_CT, fpakkun.cc_b_addr());
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B4FB18) as u32);
        fpakkun.set_unk_77a(3);
    }
    actor
}

/// Releases the base collision holder and the two collision holders of the actor during its
/// teardown.
///
/// # Original
/// - Ghidra: `FUN_80a8f2f0` at `0x80A8F2F0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f2f0_FUN_80a8f2f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `0x780`-byte jellyfish-family actor being torn down.
///
/// # Side effects
/// Three list unlinks; the nodes are detached from the global list.
///
/// # Safety
/// All three sub-objects must be live and linked.
///
/// # Confidence
/// high - the three receivers and the unlink helper are explicit.
pub unsafe fn jimen_big_fpakkun_release_three_collisions_80a8f2f0(actor: usize) {
    let fpakkun = DaEnJimenBigFpakkun::at(actor);
    // observed: three absolute calls on +0x148, +0x5E8 and +0x68C.
    call1(D_CC_RELEASE, (actor + 0x148) as u32);
    call1(D_CC_RELEASE, fpakkun.cc_addr());
    call1(D_CC_RELEASE, fpakkun.cc_b_addr());
}

/// Runs the two shared jimen pakkun base routines on the actor, one that rebuilds the model
/// transform and one that steps the calculation of the collision information.
///
/// # Original
/// - Ghidra: `FUN_80a8f330` at `0x80A8F330` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f330_FUN_80a8f330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - jellyfish-family actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the holder transform and `+0x164/+0x168`.
///
/// # Safety
/// The actor, its holder and the two `main.dol` helpers must be valid.
///
/// # Confidence
/// medium - the first receiver is inferred from the callee body, not printed.
pub unsafe fn da_en_jimen_big_fpakkun_final_update(actor: usize) {
    call1(DA_EN_JIMEN_PAKKUN_BASE_CALC_MDL, actor as u32);
    call1(DA_EN_JIMEN_PAKKUN_BASE_CALC_CC_INFO, actor as u32);
}

/// Plays the enemy sound at the actor's position through the sound system.
///
/// # Original
/// - Ghidra: `FUN_80a8f470` at `0x80A8F470` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f470_FUN_80a8f470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position is the sound origin.
///
/// # Side effects
/// Submits one sound request; fills a stack scratch buffer.
///
/// # Safety
/// The sound manager at `0x80429D5C` and the position block must be valid.
///
/// # Confidence
/// high - the whole call chain and the id are explicit.
pub unsafe fn jimen_big_fpakkun_play_enemy_sound_80a8f470(actor: usize) {
    let mut position = GuestLocal::new([0u8; 20]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        position.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x1AC,
        position.as_ptr() as u32,
        0,
    );
}
