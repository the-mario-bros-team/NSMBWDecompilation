//! daEnLargeKuribo_c: the large Kuribo enemy actor, one 0x770-byte object.
//! Built by da_en_large_kuribo_c_class_init on top of dEn_c; it owns a heap, a model, an animation holder, an allocator and an effect object.
//! Its helpers spawn break effects (id 0x33), the named effect Wm_en_kuribobigsplit, and sound 0x200.
//! Its walk helper starts the "walk" animation through the daEnLkuriboBase_c animation setters.
//! Start with da_en_large_kuribo_c_class_init, then large_kuribo_start_walk_anims_80ab8290 for the walk clip.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaEnLargeKuribo};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_8: usize = 0x80B2_FE4C;
const F_16: usize = 0x80B2_FE48;
const STR_WM_EN_KURIBOBIGSPLIT: u32 = 0x80B5_5E80;
const F_0: usize = 0x80B2_FE10;
const STR_WALK: u32 = 0x80B5_6190;
const STR_WALK_2: u32 = 0x80B5_6188;

/// `daEnLkuriboBase_c::setTexAnm( char*, m3d::playMode_e )`.
const DA_EN_LKURIBO_BASE_SET_TEX_ANM: usize = 0x8003_42F0;


/// Allocates one large Kuribo actor, runs the base constructor, builds its embedded heap, model,
/// animation, allocator and effect members, then sets the actor vtable and clears its flag words.
/// Returns the new actor, or zero when allocation fails, in which case nothing else is done.
///
/// # Original
/// - Ghidra: `FUN_80ab7930` at `0x80AB7930` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7930_FUN_80ab7930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates heap memory, runs the base actor constructor and four holder
/// constructors, and writes the vtables and zeroed flag words listed above.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, both vtable stores and every field offset are
/// literal in the export.
pub unsafe fn da_en_large_kuribo_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x770) as usize;
    let kuribo = DaEnLargeKuribo::at(object);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, 0x8030_4E10);
        call1(D_HEAP_ALLOCATOR_CT, kuribo.heap_addr());
        kuribo.set_unk_540(0);
        call1(MDL_CT, kuribo.model_addr());
        call1(FANM_CT, kuribo.anim_addr());
        platform::write_u32(kuribo.anim_addr() as usize, rel(0x80B3_30E0));
        kuribo.set_unk_5bc(0);
        kuribo.set_unk_5c0(0x8032_95D8);
        kuribo.set_unk_5c4(0);
        kuribo.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, kuribo.alloc_addr());
        kuribo.set_unk_5c0(0x8032_9548);
        kuribo.set_unk_5e8(0);
        call1(EFFECT_CT, kuribo.effect_addr());
        platform::write_u32(kuribo.effect_addr() as usize, 0x8032_9958);
        kuribo.set_unk_704(0);
        kuribo.set_unk_708(0);
        kuribo.set_unk_70c(0);
        kuribo.set_unk_70d(0);
        kuribo.set_unk_710(0);
        kuribo.set_unk_714(0);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(0x80B5_5E98));
    }
    object
}

/// Spawns four effects of id 0x33 at points offset from the actor position by plus or minus 8 in x
/// and by 0 or plus 16 in y. Each effect carries the actor group byte and its corner index in its
/// flag word.
///
/// # Original
/// - Ghidra: `FUN_80ab7e50` at `0x80AB7E50` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7e50_FUN_80ab7e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with position at `+0xAC..+0xB4` and group byte at `+0x391`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x80064610` effect spawns, each from a stack vector.
///
/// # Safety
/// `actor` must be readable through `+0x391`; the effect spawner must be
/// callable.
///
/// # Confidence
/// high - the four vectors, the four flag words and both constants are literal
/// (the constants were read from the REL data section).
pub unsafe fn large_kuribo_spawn_four_actor_33_at_corners_80ab7e50(actor: usize) {
    let dx = ro_f32(F_8); // 8.0
    let dy = ro_f32(F_16); // 16.0
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let z = DBaseActor::at(actor).pos().z();
    let group = (platform::read_u8(actor + 0x391) as u32) << 0x10;

    let corners = [
        [x + dx, y + dy, z],
        [x - dx, y + dy, z],
        [x + dx, y, z],
        [x - dx, y, z],
    ];
    for (index, corner) in corners.iter().enumerate() {
        // observed: the corners are the original's `r1 + 0x2C/0x20/0x14/0x8`;
        // 0x80064610 keeps the address in a global (`0x80429D98`).
        let corner = crate::platform::GuestLocal::at_frame([0x2C, 0x20, 0x14, 0x8][index], *corner);
        call5(
            D_ACTOR_CONSTRUCT,
            0x33,
            // observed 0x80AB7ED8: `oris r4,r31,0x100` - the corner index lives
            // in bits 24..31, not 20..23.
            group | 5 | ((index as u32) << 0x18),
            corner.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Reads the actor centre position and spawns the named effect "Wm_en_kuribobigsplit" at that
/// position.
///
/// # Original
/// - Ghidra: `FUN_80ab7f40` at `0x80AB7F40` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7f40_FUN_80ab7f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor passed to the world-position query.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One named-effect spawn (`0x8016C890`) with the resolved position.
///
/// # Safety
/// `actor` must be a valid actor and the effect spawner must be callable.
///
/// # Confidence
/// high - the effect name at `0x80B55E80` and the five-argument call are
/// literal (the string was read from the REL data section).
pub unsafe fn large_kuribo_spawn_bigsplit_effect_at_center_80ab7f40(actor: usize) {
    let mut position = GuestLocal::new([0f32; 3]);
    call2(D_BASE_ACTOR_GET_CENTER_POS, position.as_mut_ptr() as u32, actor as u32);
    call5(
        M_EF_CREATE_EFFECT,
        rel(STR_WM_EN_KURIBOBIGSPLIT), // "Wm_en_kuribobigsplit"
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Converts the actor position into a sound-source position and requests sound 0x200 from the sound
/// object manager at that position.
///
/// # Original
/// - Ghidra: `FUN_80ab8240` at `0x80AB8240` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8240_FUN_80ab8240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80197F00` sound request on the manager read from `0x80429D5C`.
///
/// # Safety
/// The sound manager must be initialised and `actor` readable at `+0xAC`.
///
/// # Confidence
/// high - the manager load, the id and the four-argument call are literal.
pub unsafe fn large_kuribo_play_sound_200_at_pos_80ab8240(actor: usize) {
    let mut position = GuestLocal::new([0u32; 5]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(ENEMY_SOUND),
        0x200,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Starts the walk animation on the actor: once through the model animation setter with rate 0.0
/// and play mode 0, and once through the texture animation setter, both using the name "walk".
///
/// # Original
/// - Ghidra: `FUN_80ab8290` at `0x80AB8290` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8290_FUN_80ab8290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the `+0x584` and `+0x5C0` holders.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts one clip on `+0x584` and one on `+0x5C0`.
///
/// # Safety
/// Both holders and the animation bank must be initialised.
///
/// # Confidence
/// high - both name addresses and the rate constant are literal.
pub unsafe fn large_kuribo_start_walk_anims_80ab8290(actor: usize) {
    call4_f64(
        DA_EN_LKURIBO_BASE_SET_ANM,
        ro_f32(F_0) as f64,
        actor as u32,
        rel(STR_WALK), // "walk"
        0,
    );
    call3(
        DA_EN_LKURIBO_BASE_SET_TEX_ANM,
        actor as u32,
        rel(STR_WALK_2), // "walk"
        0,
    );
}
