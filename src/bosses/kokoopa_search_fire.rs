//! `daKokoopaSearchFire_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806b9420Entry, Rec806b9420Record, RecResultOf80162590KokoopaSearchFire, RecResultOf8023b200KokoopaSearchFire};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaKokoopaSearchFire};
use crate::game::bases::*;


/// Retires the actor when `+0x460` is set after refreshing the magic attack.
///
/// # Original
/// `FUN_806b98c0`, `0x806b98c0`, 112 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b98c0_FUN_806b98c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806B96F0` by address, then on `+0x460 != 0` selects state
/// `0x8082C680`, rebuilds the transform through [`rebuild_actor_matrix_806b92c0`], and calls
/// interface virtual `+0x1C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate and all three calls are explicit.
pub unsafe fn da_kokoopa_search_fire_execute_state_wait(actor: usize) {
    // observed: the C drops the `this` argument of 0x806B96F0; it stays in r3.
    crate::platform::call1(crate::platform::rel(0x806B_96F0usize), actor as u32);
    if DaKokoopaSearchFire::at(actor as usize).unk_460() != 0 {
        vmethod1(
            actor + DActorState::OFFSET_STATE_MGR,
            0x18,
            crate::platform::rel(0x8082_C680),
        );
        crate::platform::call1(crate::platform::rel(0x806B_92C0usize), actor as u32);
        vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}

/// Initialises the magic-attack countdown, direction and sound.
///
/// # Original
/// `FUN_806b9930`, `0x806b9930`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9930_FUN_806b9930.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; countdown `+0x470`, direction `+0x47C`,
///   current angle `+0x47E`, player `+0x484`, tick count `+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the animation state at `+0x148`, stores the random direction from
/// [`pick_random_player_slot_806b9740`] and the angle from `0x806B9800`, corrects the angle for the
/// local player's variant byte, stores the tick count from `0x80C3DFD0`, and
/// queues sound `0x51D`.
///
/// # Safety
/// `actor` must be live; the player and boss helpers must be initialised.
///
/// # Confidence
/// high - every store and both angle corrections are explicit. `0x806B9800`
/// is GQR-rejected and stays an address-only call.
pub unsafe fn da_kokoopa_search_fire_initialize_state_move(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;

    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    DBaseActor::at(actor as usize)
        .set_forward_speed(call_f32_1(crate::platform::rel(0x80C3_DFA0), player as u32));
    DaKokoopaSearchFire::at(actor as usize).set_unk_470(0x10);

    DaKokoopaSearchFire::at(actor as usize)
        .set_player_no(abi_call1!(platform::rel(0x806B_9740), actor));

    // unknown: 0x806B9800 is GQR-rejected; it returns a `s16` angle in r3.
    let angle = abi_call1!(crate::platform::rel(0x806B_9800), actor) as u16 as i16;
    DaKokoopaSearchFire::at(actor as usize).set_unk_47c(angle as u16);
    DaKokoopaSearchFire::at(actor as usize).set_unk_47e(angle as u16);

    let variant = DActor::at(player).facing();
    if variant == 0 {
        if (angle as u16).wrapping_add(0xD000) < 0x1001 {
            DaKokoopaSearchFire::at(actor as usize).set_unk_47e(0x3000);
        }
    } else if (angle as u16).wrapping_add(0xC000) < 0x1001 {
        DaKokoopaSearchFire::at(actor as usize).set_unk_47e(0x5000);
    }

    DaKokoopaSearchFire::at(actor as usize)
        .set_unk_480(abi_call1!(crate::platform::rel(0x80C3_DFD0), player as u32));

    let sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(
        0x8006_A4B0,
        sample.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_POS
    );
    abi_call4!(0x8019_8C30, sound, 0x51D, sample.as_mut_ptr() as u32, 0);
}

/// Queues sound `0x57F` at the actor position.
///
/// # Original
/// `FUN_806B9C60`, `0x806B9C60`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9c60_FUN_806b9c60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; the three-float position starts at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Samples the position through `0x8006A4B0` and queues sound `0x57F` through
/// `0x80198C30` with the sound-manager word at `0x80429D60`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// high - both calls and the sound id are explicit. The class is `// unknown:`.
pub unsafe fn queue_sound_0x57f_806b9c60(actor: usize) {
    let sound_manager = platform::read_u32(0x8042_9D60);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound_manager,
        0x57F,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Per-frame update of a rotating actor whose two angles drive `+0xE8`/`+0xEC`.
///
/// Ticks the `+0x434` sub-object, blends the `+0x47C` halfword with an imported
/// angle into `+0x47E`, stores `+0x10C * cos/sin(angle)`, then runs the shared
/// update chain and the `+0x480` retry counter. Two of the callees are import
/// relocations whose bodies are not in this REL.
///
/// # Original
/// - Ghidra: `FUN_806b9a30` at `0x806B9A30` (476 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9a30_FUN_806b9a30.c`
///
/// # Arguments
/// * `this` - object with the `+0x434` sub-object, the `+0x47C`/`+0x47E` angles,
///   `+0x10C` radius, `+0x470`/`+0x480` counters, `+0x484` selector and the
///   `+0x394` sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0x470`, `+0x47C`, `+0x47E`, `+0x480` and `+0x484`;
/// calls the two imports, `0x80162590`, `0x8015F4F0`, `0x8006CD40`,
/// `0x8005F900`, `0x80162510` and six bodies of this module.
///
/// # Safety
/// `this` must be a live actor; the imports at `0x80C3DFC0`/`0x80C3DFB0` must be
/// resolved by the loader.
///
/// # Confidence
/// medium - both `qr3` loads are u16 (GQR3 = 0x00050005) and every branch is
/// literal; the two imports and the `0x80429CA8` bitmask are named, not resolved.
pub unsafe fn da_kokoopa_search_fire_execute_state_move(this: usize) {
    // unknown: 0x80162590(this) returns `*(this[0x10] + 0x10)` or 0 - a manager
    // pointer derived from the actor; its result is only forwarded to the two
    // imports below.
    let global = abi_call1!(0x8016_2590, this) as usize;
    vmethod0(this + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM, 0x14);
    // unknown: 0x80C3DFC0 / 0x80C3DFB0 are import-relocation targets outside the
    // REL image; the first returns an angle, the second a repeat period.
    let target_angle = abi_call1!(crate::platform::rel(0x80C3_DFC0), global) as u16 as i16;
    abi_call3!(
        0x8015_F4F0,
        this + DaKokoopaSearchFire::OFFSET_UNK_47E,
        DaKokoopaSearchFire::at(this as usize).unk_47c() as i16 as i32,
        target_angle as i32
    );

    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_AC50));
    let angle = DaKokoopaSearchFire::at(this as usize).unk_47e();
    let radius = DBaseActor::at(this as usize).forward_speed();
    let cosine = f32_of_f32(0x8023_7C40, angle as f32 * inverse256);
    DBaseActor::at(this as usize).speed().set_x(radius * cosine);
    let sine = f32_of_f32(0x8023_7BD0, angle as f32 * inverse256);
    DBaseActor::at(this as usize).speed().set_y(radius * sine);

    abi_call1!(0x8006_CD40, this);
    if (DaKokoopaSearchFire::at(this as usize).unk_470() as i32) > 0 {
        DaKokoopaSearchFire::at(this as usize).set_unk_470(
            DaKokoopaSearchFire::at(this as usize)
                .unk_470()
                .wrapping_sub(1),
        );
        crate::platform::call1(crate::platform::rel(0x806B_96F0usize), this as u32);
    }
    crate::platform::call1(crate::platform::rel(0x806B_96C0usize), this as u32);

    if crate::platform::call1(crate::platform::rel(0x806B_94E0usize), this as u32) == 0 {
        let remaining = (DaKokoopaSearchFire::at(this as usize).unk_480() as i32) - 1;
        DaKokoopaSearchFire::at(this as usize).set_unk_480(remaining as u32);
        if remaining < 1 {
            actor_method0(this, 0xE4);
            vmethod1(
                this + DActorState::OFFSET_STATE_MGR,
                0x18,
                crate::platform::rel(0x8082_C700),
            );
        } else {
            let period = abi_call1!(crate::platform::rel(0x80C3_DFB0), global) as i32;
            // `divw` by zero leaves the dividend as the remainder (no trap).
            if remaining.checked_rem(period).unwrap_or(remaining) == 0 {
                let selector = DaKokoopaSearchFire::at(this as usize).player_no();
                // observed: `lbz` of the main.dol bitmask at 0x80429CA8.
                let mask = platform::read_u8(0x8042_9CA8) as u32;
                if abi_call1!(0x8005_F900, selector) == 0
                    || (mask & ((1u64 << ((selector & 0xFF) & 63)) as u32)) == 0
                {
                    DaKokoopaSearchFire::at(this as usize).set_player_no(crate::platform::call1(
                        crate::platform::rel(0x806B_9740usize),
                        this as u32,
                    ));
                }
                if DaKokoopaSearchFire::at(this as usize).player_no() < 4 {
                    // unknown: 0x806B9800 is the untranslated next-angle picker;
                    // its result is stored as a halfword.
                    DaKokoopaSearchFire::at(this as usize).set_unk_47c(abi_call1!(
                        crate::platform::rel(0x806B_9800),
                        this
                    )
                        as u16);
                }
            }
        }
        crate::platform::call1(crate::platform::rel(0x806B_92C0usize), this as u32);
    } else {
        actor_method0(this, 0xE0);
        abi_call1!(0x8016_2510, this);
    }
}

/// Finalises an actor: resets its aim, runs the `+0xE0` virtual, then frees it.
///
/// # Original
/// - Ghidra: `FUN_806b9cb0` at `0x806B9CB0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9cb0_FUN_806b9cb0.c`
///
/// # Arguments
/// * `this` - actor being deleted; vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`forward_to_m_ef_create_effect_806b9720`]`(this)`, then virtual slot `+0xE0` of the `+0x60`
/// vtable with `this` as the receiver, then `0x8016_2510(this)` (the actor
/// allocator's release).
///
/// # Safety
/// `this` must be live and its `+0x60` vtable valid; after the release the
/// pointer is dangling.
///
/// # Confidence
/// high - Ghidra prints the first call without arguments, but the raw words are
/// `mr r3,r31` from the prologue then `bl 0x806b9720`, so the actor pointer is
/// passed; the `+0xE0` slot is loaded from `+0x60` and the release target is
/// the same one used by [`kazan_rock_create_big_block_frag_effect_by_variant_806b1be0`].
pub unsafe fn da_kokoopa_search_fire_initialize_state_hit(this: usize) {
    forward_to_m_ef_create_effect_806b9720(this);
    actor_method0(this, 0xE0);
    abi_call1!(0x8016_2510, this);
}


/// Allocates `0x6D8` bytes and builds the Ludwig magic-attack effect actor.
///
/// # Original
/// `FUN_806b8e70`, `0x806b8e70`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b8e70_FUN_806b8e70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned for the factory chain.
///
/// # Side effects
/// Runs `0x80066FC0`, writes vtable `0x807F61F0`, initialises the accessor at
/// `+0x3D0`, the model holder at `+0x3F0`, the animation binding at `+0x434`
/// (vtables `0x803295D8` then `0x80329578`), the transform blocks at `+0x488`
/// and `+0x5B0` (vtable `0x80329958`), and clears `+0x3EC`, `+0x430`,
/// `+0x438`, `+0x43C`, `+0x45C`, `+0x460`, `+0x59C..+0x5AC`, `+0x6C4..+0x6D4`.
///
/// # Safety
/// The allocator, base constructor and helper constructors must be ready.
///
/// # Confidence
/// high - every vtable, offset and store is explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_kokoopa_search_fire_c_class_init() -> usize {
    // observed: 0x802DCD74 is a compiler save/restore thunk; omitted.
    let actor = abi_call1!(0x8016_28C0, 0x6D8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaKokoopaSearchFire::OFFSET_VPTR, crate::platform::rel(0x807F_61F0));
        abi_call1!(0x8006_9020, actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_3D0);
        DaKokoopaSearchFire::at(actor).set_res_file(0);
        abi_call1!(0x8016_9CD0, actor + DaKokoopaSearchFire::OFFSET_MODEL);
        DaKokoopaSearchFire::at(actor).set_unk_430(0);
        platform::write_u32(actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaKokoopaSearchFire::at(actor).set_unk_438(0);
        DaKokoopaSearchFire::at(actor).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_440);
        platform::write_u32(actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM, 0x8032_9578);
        DaKokoopaSearchFire::at(actor).set_unk_45c(0);
        DaKokoopaSearchFire::at(actor).set_unk_460(0);
        abi_call1!(0x802D_7AA0, actor + DaKokoopaSearchFire::OFFSET_EFFECT_488);
        DaKokoopaSearchFire::at(actor).set_effect_488(0x8032_9958);
        DaKokoopaSearchFire::at(actor).set_unk_59c(0);
        DaKokoopaSearchFire::at(actor).set_unk_5a0(0);
        DaKokoopaSearchFire::at(actor).set_unk_5a4(0);
        DaKokoopaSearchFire::at(actor).set_unk_5a5(0);
        DaKokoopaSearchFire::at(actor).set_unk_5a8(0);
        DaKokoopaSearchFire::at(actor).set_unk_5ac(0);
        abi_call1!(0x802D_7AA0, actor + DaKokoopaSearchFire::OFFSET_EFFECT_5B0);
        DaKokoopaSearchFire::at(actor).set_effect_5b0(0x8032_9958);
        DaKokoopaSearchFire::at(actor).set_unk_6c4(0);
        DaKokoopaSearchFire::at(actor).set_unk_6c8(0);
        DaKokoopaSearchFire::at(actor).set_unk_6cc(0);
        DaKokoopaSearchFire::at(actor).set_unk_6cd(0);
        DaKokoopaSearchFire::at(actor).set_unk_6d0(0);
        DaKokoopaSearchFire::at(actor).set_unk_6d4(0);
    }
    // observed: 0x802DCDC0 is the matching save/restore epilogue; omitted.
    actor
}

/// Loads the `boss_ef_attack` BRRES and binds the `ludwig_attack` model and
/// animation.
///
/// # Original
/// `FUN_806b9040`, `0x806b9040`, 304 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9040_FUN_806b9040.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object from [`da_kokoopa_search_fire_c_class_init`]; accessor `+0x3D0`, resource
///   `+0x3EC`, model `+0x3F0`, animation `+0x430`, binding `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_ef_attack_807F6148` from the resource at
/// `0x807F612C` (the C's `+1` of `s__g3d_boss_ef_attack_brres_807f612b`),
/// stores the container at `+0x3EC`, binds `s_ludwig_attack_807F6158`, creates
/// the animation at `+0x430`, initialises `+0x434`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the helpers must accept these pointers.
///
/// # Confidence
/// high - all resource strings, offsets and call arguments are explicit. The
/// first `0x80169F80` argument is a single-precision constant (see
/// [`call_f32_u32x2`]).
pub unsafe fn load_ef_attack_ludwig_806b9040(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; the third string starts
    // one byte after `s__g3d_boss_ef_attack_brres_807f612b`.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_6148u32),
        crate::platform::rel(0x807F_612Cu32)
    );
    DaKokoopaSearchFire::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaKokoopaSearchFire::OFFSET_RES_FILE, crate::platform::rel(0x807F_6158u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaKokoopaSearchFire::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, actor + DaKokoopaSearchFire::OFFSET_MODEL);

    let animation = abi_call2!(0x8023_A270, actor + DaKokoopaSearchFire::OFFSET_RES_FILE, crate::platform::rel(0x807F_6158u32));
    DaKokoopaSearchFire::at(actor).set_unk_430(animation);

    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    let mut animation_arg = crate::platform::GuestLocal::new( [animation]);
    abi_call6!(
        0x8016_7420,
        actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM,
        model_arg.as_mut_ptr() as u32,
        animation_arg.as_mut_ptr() as u32,
        actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_3D0,
        0,
        1
    );
    let mut animation_source = crate::platform::GuestLocal::new( [DaKokoopaSearchFire::at(actor).unk_430()]);
    abi_call5!(
        0x8016_7800,
        actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM,
        actor + DaKokoopaSearchFire::OFFSET_MODEL,
        animation_source.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call3!(0x8016_7B60, actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM, 0, 0);

    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_AC30)),
        (actor + DaKokoopaSearchFire::OFFSET_MODEL) as u32,
        (actor + DaKokoopaSearchFire::OFFSET_TEX_SRT_ANIM) as u32,
    );

    abi_call1!(0x8006_90E0, actor + DaKokoopaSearchFire::OFFSET_ALLOCATOR_3D0);
}

/// Retires the actor unless a higher player is present.
///
/// # Original
/// `FUN_806b9170`, `0x806b9170`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9170_FUN_806b9170.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; interface `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Reads the current player through `0x80162590`; when there is no player or
/// its `+0x5F8` record has no entries, selects state `0x8082C700`; then refreshes
/// the interface through virtual `+0x10`.
///
/// # Safety
/// `actor` must be live and the player table readable.
///
/// # Confidence
/// high - the two conditions and both virtual slots are explicit.
pub unsafe fn execute_state_checking_parent_806b9170(actor: usize) -> u32 {
    let player = abi_call1!(0x8016_2590, actor) as usize;
    let player_count = if player == 0 {
        0
    } else {
        platform::read_i32(RecResultOf80162590KokoopaSearchFire::at(player).unk_5f8() as usize + 4)
    };
    if player_count < 1 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_C700));
    }
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    1
}

/// Rebuilds the actor matrix and applies the animation transform.
///
/// # Original
/// `FUN_806b92c0`, `0x806b92c0`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b92c0_FUN_806b92c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x6D8`-byte effect actor; position `+0xAC`, angles
///   `+0x100..+0x104`, target angle `+0x47E`, matrix `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0`, builds the matrix through `0x801C0BD0`, applies the
/// three rotations, binds it to the model holder `+0x3F0`, and snapshots the
/// result through [`snapshot_model_transform_806b93b0`].
///
/// # Safety
/// `actor` must be live and the model holder initialised.
///
/// # Confidence
/// high - every call and offset mirrors the `kazan_rock` transform; the only
/// difference is the `+0x47E - 0x4000` angle.
pub unsafe fn rebuild_actor_matrix_806b92c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DaKokoopaSearchFire::at(actor).unk_47e() as i16).wrapping_sub(0x4000) as u16,
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaKokoopaSearchFire::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaKokoopaSearchFire::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaKokoopaSearchFire::OFFSET_MODEL, 0);
    platform::in_frame(crate::platform::rel(0x806B_93B0u32), || snapshot_model_transform_806b93b0(actor));
}

/// Snapshots the current model transform into `+0x464`.
///
/// # Original
/// `FUN_806b93b0`, `0x806b93b0`, 112 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b93b0_FUN_806b93b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; model `+0x3F0`, snapshot `+0x464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the model through `0x80168400`, looks up `s_ludwig_attack_807F6158`
/// with `0x8023B200`, copies the node's `+0xC` word through `0x80168180` into a
/// 60-byte block, and stores the transform with `0x8016F130`.
///
/// # Safety
/// `actor` must be live and the model holder initialised.
///
/// # Confidence
/// high - the lookup, the conditional word and the 60-byte buffer are explicit.
pub unsafe fn snapshot_model_transform_806b93b0(actor: usize) {
    let model = abi_call1!(0x8016_8400, actor + DaKokoopaSearchFire::OFFSET_MODEL);
    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    let node = abi_call2!(0x8023_B200, model_arg.as_mut_ptr() as u32, crate::platform::rel(0x807F_6158u32));
    let value = if node == 0 {
        0
    } else {
        RecResultOf8023b200KokoopaSearchFire::at(node as usize).unk_c()
    };

    // 60-byte transform scratch block.
    let mut transform = crate::platform::GuestLocal::new( [0u32; 15]);
    abi_call3!(
        0x8016_8180,
        actor + DaKokoopaSearchFire::OFFSET_MODEL,
        value,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, transform.as_mut_ptr() as u32, actor + DaKokoopaSearchFire::OFFSET_UNK_464);
}

/// Handles a collision against another actor.
///
/// # Original
/// `FUN_806b9420`, `0x806b9420`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9420_FUN_806b9420.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `record` - collision record; `+0x04` owner actor, `+0xA1` result flags.
/// * `entry` - collision entry; `+0x04` other actor, `+0x2D` hit type.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For an other-actor state byte `+0x38C == 1`, calls its `+0x60` virtual
/// `+0x3F4` with `(other, owner, 0)`, selects state `0x8082C6C0`, and sets bit 1
/// of `record + 0xA1`. Otherwise, when the state is not 3 and `entry + 0x2D`
/// is 2, sets the bit and calls [`play_burst_and_retire_806b9580`].
///
/// # Safety
/// Both actors must be live and `record` must be the collision record of the
/// owner.
///
/// # Confidence
/// high - both branches and the bit mask are explicit.
pub unsafe fn handle_collision_806b9420(record: usize, entry: usize) {
    let other = Rec806b9420Entry::at(entry).unk_4() as usize;
    let owner = Rec806b9420Record::at(record).unk_4() as usize;

    if DActor::at(other).kind() == 1 {
        let function = actor_method(other, 0x3F4);
        abi_call3!(function, other, owner, 0);
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_C6C0));
        Rec806b9420Record::at(record).set_unk_a1(Rec806b9420Record::at(record).unk_a1() | 2);
    } else if DActor::at(other).kind() != 3 && Rec806b9420Entry::at(entry).unk_2d() == 2 {
        Rec806b9420Record::at(record).set_unk_a1(Rec806b9420Record::at(record).unk_a1() | 2);
        platform::in_frame(crate::platform::rel(0x806B_9580u32), || play_burst_and_retire_806b9580(owner));
    }
}

/// Detects the first active collision state and spawns the matching wall hit.
///
/// # Original
/// `FUN_806b94e0`, `0x806b94e0`, 160 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b94e0_FUN_806b94e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; collision block `+0x1EC`.
///
/// # Returns
/// `1` when any of the three queries fired, `0` otherwise.
///
/// # Side effects
/// Queries `0x8006DB30`, `0x8006EF40(..., 0)` and `0x8006FA40(..., 0)`; on a
/// hit calls [`spawn_wall_hit_806b9620`] with `0`, `1` or `2`.
///
/// # Safety
/// `actor` must be live and its collision block initialised.
///
/// # Confidence
/// high - the three probes and their index mapping are explicit.
pub unsafe fn detect_collision_state_806b94e0(actor: usize) -> u32 {
    if abi_call1!(0x8006_DB30, actor + DActor::OFFSET_BC) != 0 {
        platform::in_frame(crate::platform::rel(0x806B_9620u32), || spawn_wall_hit_806b9620(actor, 0));
        1
    } else if abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0) != 0 {
        platform::in_frame(crate::platform::rel(0x806B_9620u32), || spawn_wall_hit_806b9620(actor, 1));
        1
    } else if abi_call2!(0x8006_FA40, actor + DActor::OFFSET_BC, 0) != 0 {
        platform::in_frame(crate::platform::rel(0x806B_9620u32), || spawn_wall_hit_806b9620(actor, 2));
        1
    } else {
        0
    }
}

/// Plays the two burst effects, the `0x51F` sound, and retires the actor.
///
/// # Original
/// `FUN_806b9580`, `0x806b9580`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9580_FUN_806b9580.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; position `+0xAC`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns `s_Wm_en_burst_m_807F6168` and
/// `s_Wm_en_firesnk_icehitsmk_h_807F6178`, queues sound `0x51F` through
/// `0x80198C30`, and calls `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both effect names, the sound id and the retire call are explicit.
pub unsafe fn play_burst_and_retire_806b9580(actor: usize) {
    abi_call5!(0x8016_C890, crate::platform::rel(0x807F_6168u32), 0, actor + DBaseActor::OFFSET_POS, 0, actor + DBaseActor::OFFSET_SCALE);
    abi_call5!(0x8016_C890, crate::platform::rel(0x807F_6178u32), 0, actor + DBaseActor::OFFSET_POS, 0, actor + DBaseActor::OFFSET_SCALE);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    // 0x806B95D8: the sound object is loaded before the conversion.
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x51F,
        sample.as_mut_ptr() as u32,
        0
    );

    abi_call1!(0x8016_2510, actor);
}

/// Spawns `Wm_lu_mgcwallhit` with one of three angle variants.
///
/// # Original
/// `FUN_806b9620`, `0x806b9620`, 156 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9620_FUN_806b9620.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; position `+0xAC`, horizontal speed `+0xE8`.
/// * `variant` - `0`, `1` or `2`; values `>= 3` do nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For admissible variants, spawns `s_Wm_lu_mgcwallhit_807F6194` at the actor
/// position with a zero angle, except variant `2`, which chooses `0xC000` or
/// `0x4000` depending on whether `+0xE8` is below `0x807CAC34`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the bound test, position block and angle choice are explicit.
pub unsafe fn spawn_wall_hit_806b9620(actor: usize, variant: u32) {
    if variant < 3 {
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x().to_bits(),
            DBaseActor::at(actor).pos().y().to_bits(),
            DBaseActor::at(actor).pos().z().to_bits(),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        if variant == 2 {
            angles[2] = if DBaseActor::at(actor).speed().x() < platform::read_f32(crate::platform::rel(0x807C_AC34)) {
                0xC000
            } else {
                0x4000
            };
        }
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_6194u32),
            0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            0
        );
    }
}

/// Spawns `Wm_lu_magicattack` on the animation binding at `+0x5B0`.
///
/// # Original
/// `FUN_806b96c0`, `0x806b96c0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b96c0_FUN_806b96c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; binding `+0x5B0`, transform `+0x464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual `+0xA0` on `+0x5B0` with
/// `s_Wm_lu_magicattack_807F61A8` and the transform at `+0x464`.
///
/// # Safety
/// `actor` must be live and `+0x5B0` initialised.
///
/// # Confidence
/// high - the effect name, slot and argument block are explicit. Ghidra notes
/// an unrecovered callee jump table, which does not affect this call site.
pub unsafe fn spawn_magicattack_806b96c0(actor: usize) {
    let vtable = DaKokoopaSearchFire::at(actor).effect_5b0() as usize;
    let function = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        function,
        actor + DaKokoopaSearchFire::OFFSET_EFFECT_5B0,
        crate::platform::rel(0x807F_61A8u32),
        0,
        actor + DaKokoopaSearchFire::OFFSET_UNK_464,
        0,
        0
    );
}

/// Spawns `Wm_lu_magicattack_st` on the transform block at `+0x488`.
///
/// # Original
/// `FUN_806b96f0`, `0x806b96f0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b96f0_FUN_806b96f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor; binding `+0x488`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual `+0xA0` on `+0x488` with
/// `s_Wm_lu_magicattack_st_807F61BC` and the position at `+0xAC`.
///
/// # Safety
/// `actor` must be live and `+0x488` initialised.
///
/// # Confidence
/// high - the effect name, slot and argument block are explicit.
pub unsafe fn spawn_magicattack_st_806b96f0(actor: usize) {
    let vtable = DaKokoopaSearchFire::at(actor).effect_488() as usize;
    let function = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        function,
        actor + DaKokoopaSearchFire::OFFSET_EFFECT_488,
        crate::platform::rel(0x807F_61BCu32),
        0,
        actor + DBaseActor::OFFSET_POS,
        0,
        0
    );
}

/// Picks one active player slot at random.
///
/// # Original
/// `FUN_806b9740`, `0x806b9740`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b9740_FUN_806b9740.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live effect actor (the C prototype drops it, but the caller
///   passes it in `r3`).
///
/// # Returns
/// The selected player index (or the untouched seed `0x807CAC40` when no slot
/// is active). The C prototype is `void`; the value leaves in `r3`.
///
/// # Side effects
/// Scans slots `0..4` with `0x8005F900` and the active mask at `0x80429CA8`,
/// picks an index through `0x800B2EE0`, and returns the chosen word.
///
/// # Safety
/// The player manager and seed table must be readable, and `0x800B2EE0` must
/// return an index below the ten-word candidate buffer.
///
/// # Confidence
/// high - the scan, mask test and random index are explicit; the helper
/// identities are `// inferred:` from their use.
pub unsafe fn pick_random_player_slot_806b9740(_actor: usize) -> u32 {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    // The C sizes this buffer as ten words; only the first four are seeded.
    let mut candidates = [0u32; 4];
    candidates[0] = platform::read_u32(crate::platform::rel(0x807C_AC40));
    candidates[1] = platform::read_u32(crate::platform::rel(0x807C_AC44));
    candidates[2] = platform::read_u32(crate::platform::rel(0x807C_AC48));
    candidates[3] = platform::read_u32(crate::platform::rel(0x807C_AC4C));
    let slots = crate::platform::GuestLocal::at_frame(8, candidates);
    let base = slots.as_mut_ptr() as u32;
    let mut count = 0u32;

    let mut index = 0u32;
    while (index as i32) < 4 {
        let player = abi_call1!(0x8005_F900, index);
        if player != 0 && (platform::read_u8(0x8042_9CA8) as u32 & ((1u64 << ((index & 0xFF) & 63)) as u32)) != 0 {
            platform::write_u32(base.wrapping_add(count * 4) as usize, index);
            count += 1;
        }
        index += 1;
    }

    let pick = abi_call1!(0x800B_2EE0, count);
    platform::read_u32(base.wrapping_add(pick << 2) as usize)
}

/// Runs the shared release path for the `0x3D8`-byte actor.
///
/// # Original
/// `FUN_806BA180`, `0x806ba180`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba180_FUN_806ba180.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - object to release, or zero.
/// * `free` - when positive, the object is freed after the release call.
///
/// # Returns
/// The input `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` for every non-null object and `0x802B9280`
/// when `free` is positive.
///
/// # Safety
/// `object` must be a released-but-still-mapped block when `free > 0`.
///
/// # Confidence
/// high - the comma expression and both branches are explicit.
pub unsafe fn destroy_and_free_object_806ba180(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Tail-calls `0x8016C890` with the `0x807F61D4` table and the actor position.
///
/// # Original
/// - Ghidra: `FUN_806b9720` at `0x806B9720` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9720_FUN_806b9720.c`
///
/// # Arguments
/// * `actor` - live actor whose position starts at `+0xAC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x8016C890(0x807F61D4, 0, actor + 0xAC, 0, 0)`.
///
/// # Safety
/// `actor` must be live and the table valid.
///
/// # Confidence
/// high - the table constant, the three zero literals and the tail branch are
/// literal.
pub unsafe fn forward_to_m_ef_create_effect_806b9720(actor: usize) -> u32 {
    abi_call5!(0x8016_C890, crate::platform::rel(0x807F_61D4u32), 0, actor + DBaseActor::OFFSET_POS, 0, 0)
}

/// Aims the object at the player named by `+0x484`.
///
/// Reads the player object from the selector at `+0x484`, asks `0x8005F900` for
/// it, copies its position twice through `0x8006CED0`, and feeds the X/Y
/// differences against the actor's `+0xAC`/`+0xB0` fields to the facing helper
/// `0x801611C0`. The return value of the facing helper is discarded.
///
/// # Original
/// - Ghidra: `FUN_806b9800` at 0x806B9800 (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b9800_FUN_806b9800.c`
///
/// # Arguments
/// * `this` - actor; player selector `+0x484`, own X/Y at `+0xAC`/`+0xB0`.
///
/// # Returns
/// The angle `0x801611C0` returns in `r3` (`s16`, kept as the raw word): both
/// callers store it (`sth r3,0x47C(r30)`), so the callee's result is live.
///
/// # Side effects
/// Two position reads and one `0x801611C0` call.
///
/// # Safety
/// `this` must be live and the selector must resolve to a live player.
///
/// # Confidence
/// medium - the two `0x8006CED0` reads, the offsets and the `0x801611C0`
/// argument order (`f1` = second vector's `[1]`, `f2` = first vector's `[0]`)
/// are literal; the position-vector roles follow the established
/// `0x8006CED0` usage in [`place_lift_down_on_model_806c9b70`].
pub unsafe fn compute_angle_to_player_806b9800(this: usize) -> u32 {
    let target = abi_call1!(0x8005_F900, DaKokoopaSearchFire::at(this as usize).player_no());
    let mut first = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0.0f32; 3]);
    let mut second = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 3]);
    abi_call2!(0x8006_CED0, first.as_mut_ptr(), target);
    let dx = first[0] - DBaseActor::at(this as usize).pos().x();
    abi_call2!(0x8006_CED0, second.as_mut_ptr(), target);
    let dy = second[1] - DBaseActor::at(this as usize).pos().y();
    call_f32x2(0x8016_11C0, dy, dx)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ba2a0` at `0x806BA2A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba2a0_FUN_806ba2a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ba2a0` at `0x806BA2A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba2a0_FUN_806ba2a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806ba2a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ba2d0` at `0x806BA2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba2d0_FUN_806ba2d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ba2d0` at `0x806BA2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ba2d0_FUN_806ba2d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806ba2d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
