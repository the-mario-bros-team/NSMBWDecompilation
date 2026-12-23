//! daEnJimenBigPakkun_c: the large jimen (ground) pakkun enemy, unit src/enemies/jimen_big_pakkun.rs (segment d_enemiesNP).
//! Its base is dEn_c: the constructor calls the dEn_c base routine, and its own fields start at 0x524.
//! The Rust comment calls the allocated actor a jellyfish-family (kurage) layout; the listing shows only the holder setup below.
//! It owns a heap, a model, an animation holder, an allocator and two collision holders, like the sibling big fpakkun.
//! da_en_jimen_big_pakkun_c_class_init is the allocating constructor and the only place the holders are built.
//! jimen_big_pakkun_play_enemy_sound_80a8fbc0 requests one sound at the actor position.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnJimenBigPakkun};
use crate::platform::rel;
use super::common_ag::*;


/// Allocates and builds the large pakkun actor: it runs the base actor constructor, sets up the
/// heap, the model, the animation holder, the allocator and the two collision holders, and installs
/// the class identity last. Returns the new actor, or zero if the allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80a8f590` at `0x80A8F590` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8f590_FUN_80a8f590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x780` bytes and runs every embedded constructor.
///
/// # Safety
/// The allocator and the embedded constructors must be callable.
///
/// # Confidence
/// high - the size, both vtables and every sub-object call are explicit; the
/// base-constructor receiver is inferred as in the wave-27 constructor.
pub unsafe fn da_en_jimen_big_pakkun_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x780) as usize;
    let pakkun = DaEnJimenBigPakkun::at(actor);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + DActor::OFFSET_VPTR, VT_8030448C as u32);
        call1(D_HEAP_ALLOCATOR_CT, pakkun.heap_addr());
        pakkun.set_unk_540(0);
        call1(MDL_CT, pakkun.model_addr());
        call1(FANM_CT, pakkun.anim_addr());
        platform::write_u32(pakkun.anim_addr() as usize, rel(DAT_80B330E0) as u32);
        pakkun.set_unk_5bc(VT_803295D8 as u32);
        pakkun.set_unk_5c0(0);
        pakkun.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, pakkun.allocator().addr);
        pakkun.set_unk_5bc(VT_80329518 as u32);
        platform::write_u32(actor + 0x5E4, 0);
        call1(D_CC_CT, pakkun.cc_addr());
        call1(D_CC_CT, pakkun.cc_b_addr());
        platform::write_u32(actor + DActor::OFFSET_VPTR, rel(VT_80B4FDF0) as u32);
        pakkun.set_unk_778(3);
    }
    actor
}

/// Plays the enemy sound at the actor's position through the sound system.
///
/// # Original
/// - Ghidra: `FUN_80a8fbc0` at `0x80A8FBC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8fbc0_FUN_80a8fbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose position is the sound origin.
///
/// # Side effects
/// Submits one sound request.
///
/// # Safety
/// The sound manager and the position block must be valid.
///
/// # Confidence
/// high - identical to [`jimen_big_fpakkun_play_enemy_sound_80a8f470`].
pub unsafe fn jimen_big_pakkun_play_enemy_sound_80a8fbc0(actor: usize) {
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
