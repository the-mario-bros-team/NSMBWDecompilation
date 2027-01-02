//! `daJrClownC_c`: 32 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Rec8069ea30Interface, Rec806a13c0Current, RecJuniorClownCarCSlot2dc};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnJrClownBase, DaJrClownC};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Initialises a `0xEB0`-byte object in place for the `koopa_clown` model.
///
/// # Original
/// `FUN_8069DBC0`, `0x8069dbc0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/8069dbc0_FUN_8069dbc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_jr_clown_c_c_class_init`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the actor base constructor `0x800A2D20`; writes the class vtable
/// `0x807F1B38` at `+0x60`, the interface vtable `0x807F1EF0` at `+0xD70`,
/// and the self-pointer at `+0xD74`; then initialises the transform block at
/// `+0xD98` with `0x802D7AA0` and the shared vtable `0x807E2740`.
///
/// # Safety
/// `actor` must point to a whole writable object and the transform helper
/// must be initialised.
///
/// # Confidence
/// high - every store and both helper calls are explicit; the class name is
/// `// unknown:` (the adjacent loader names `koopa_clown`).
pub unsafe fn da_jr_clown_c_da_jr_clown_c_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800A2D20.
    abi_call1!(0x800A_2D20, actor);
    platform::write_u32(actor + DaJrClownC::OFFSET_VPTR, crate::platform::rel(0x807F_1B38));
    DaJrClownC::at(actor).set_unk_d70(crate::platform::rel(0x807F_1EF0));
    DaJrClownC::at(actor).set_unk_d74(actor as u32);
    abi_call1!(0x802D_7AA0, actor + DaJrClownC::OFFSET_EFFECT);
    DaJrClownC::at(actor).set_effect(crate::platform::rel(0x807E_2740));
    actor
}

/// Loads the `koopa_clown` BRRES and binds its `launch`, damage and clip
/// objects.
///
/// # Original
/// `FUN_8069DCE0`, `0x8069dce0`, 584 bytes,
/// `work/ghidra/rel-d_basesNP/export/8069dce0_FUN_8069dce0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x524`, the model
///   holder at `+0x544`, the animation blocks at `+0x584`/`+0x5BC`/`+0x5EC`,
///   and the interface block at `+0xD70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_koopa_clown_807f1ae0` from
/// `s_g3d_koopa_clown_brres_807f1ac8`, stores the container at `+0x540`,
/// binds the model with priority `0x16B`, attaches the interface at `+0xD70`,
/// creates the `launch` and damage clips, writes the damage animation to
/// `+0x5E8`, and releases the accessor.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager must be
/// initialised.
///
/// # Confidence
/// high - the resource strings, both panes, the priority and every binding
/// offset are explicit.
pub unsafe fn load_koopa_clown_model_8069dce0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DEnJrClownBase::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_1AE0u32),
        crate::platform::rel(0x807F_1AC8u32)
    );
    DEnJrClownBase::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1AE0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DEnJrClownBase::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DEnJrClownBase::OFFSET_ALLOCATOR,
        0x16B,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DEnJrClownBase::OFFSET_MODEL);
    abi_call2!(0x8016_A000, actor + DEnJrClownBase::OFFSET_MODEL, actor + DaJrClownC::OFFSET_UNK_D70);

    let launch = abi_call2!(0x8023_A0B0, actor + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1AECu32));
    let mut launch_binding = crate::platform::GuestLocal::new( [model]);
    let mut launch_source = crate::platform::GuestLocal::new( [launch]);
    abi_call5!(
        0x8016_50D0,
        actor + DEnJrClownBase::OFFSET_CHR_ANIM,
        launch_binding.as_mut_ptr() as u32,
        launch_source.as_mut_ptr() as u32,
        actor + DEnJrClownBase::OFFSET_ALLOCATOR,
        0
    );
    let mut launch_slot = crate::platform::GuestLocal::new( [launch]);
    abi_call4!(
        0x8016_51F0,
        actor + DEnJrClownBase::OFFSET_CHR_ANIM,
        actor + DEnJrClownBase::OFFSET_MODEL,
        launch_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_MODEL) as u32,
        (actor + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_CHR_ANIM) as u32,
    );

    let damage = abi_call2!(0x8023_A200, actor + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1AF4u32));
    DEnJrClownBase::at(actor).set_unk_5e8(damage);

    let mut damage_binding = crate::platform::GuestLocal::new( [model]);
    let mut damage_source = crate::platform::GuestLocal::new( [damage]);
    abi_call6!(
        0x8016_6830,
        actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM,
        damage_binding.as_mut_ptr() as u32,
        damage_source.as_mut_ptr() as u32,
        actor + DEnJrClownBase::OFFSET_ALLOCATOR,
        0,
        1
    );
    let mut damage_slot = crate::platform::GuestLocal::new( [DEnJrClownBase::at(actor).unk_5e8()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM,
        actor + DEnJrClownBase::OFFSET_MODEL,
        damage_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + DEnJrClownBase::OFFSET_MODEL, 0x18, (actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );

    let damage_clip = abi_call2!(0x8023_A190, actor + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1AFCu32));
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [damage_clip]);
    abi_call6!(
        0x8016_5C30,
        actor + DEnJrClownBase::OFFSET_MAT_CLR_ANIM,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DEnJrClownBase::OFFSET_ALLOCATOR,
        0,
        1
    );
    vmethod1(actor + DEnJrClownBase::OFFSET_MODEL, 0x18, (actor + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32);
    let mut clip_slot = crate::platform::GuestLocal::new( [damage_clip]);
    abi_call5!(
        0x8016_5FD0,
        actor + DEnJrClownBase::OFFSET_MAT_CLR_ANIM,
        actor + DEnJrClownBase::OFFSET_MODEL,
        clip_slot.as_mut_ptr() as u32,
        0,
        1
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_A1FC)),
        (actor + DEnJrClownBase::OFFSET_MAT_CLR_ANIM) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DEnJrClownBase::OFFSET_ALLOCATOR);
}

/// Releases the `koopa_clown` actor's transform block and optionally frees it.
///
/// `0x802D7B20` shuts the transform block at `+0xD98` down, `0x800A2F40` runs
/// the actor base destructor, and a positive `free` argument calls the allocator
/// release `0x80162920`. The pointer is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_8069dc70` at `0x8069DC70` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069dc70_FUN_8069dc70.c`
///
/// # Arguments
/// * `object` - actor built by [`da_jr_clown_c_da_jr_clown_c_c`], or null.
/// * `free` - when positive the object storage is released.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Destroys the transform block and the base object; may free the storage.
///
/// # Safety
/// `object` must be null or a live `0xEB0`-byte object.
///
/// # Confidence
/// high - all three calls and the guard are literal; the extra
/// `object + 0xD98 != 0` test is always true and is noted in the body.
pub unsafe fn da_jr_clown_c_destruct(object: usize, free: i32) -> usize {
    if object != 0 {
        if (object as u32).wrapping_add(0xD98) != 0 {
            abi_call2!(0x802D_7B20, object + 0xD98, 0);
        }
        abi_call2!(0x800A_2F40, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

// ---------------------------------------------------------------------------
// Wave 119: `koopa_clown` guards and spawn helpers
// (0x8069E370..0x8069EAE0)
// ---------------------------------------------------------------------------

/// Counts the live `0x130` actors in the main.dol actor list.
///
/// `0x80162D50(kind, cursor)` walks the list; the loop starts with a null cursor
/// and stops on the first null answer.
///
/// # Original
/// - Ghidra: `FUN_8069e370` at `0x8069E370` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e370_FUN_8069e370.c`
///
/// # Arguments
/// None. Callers pass the owner in `r3`, but the body never reads it.
///
/// # Returns
/// The number of `0x130` actors.
///
/// # Side effects
/// Repeated list walks; no stores.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// medium - the loop is literal; `0x80162D50`'s identity comes from its argument
/// shape (kind plus previous entry) and is otherwise `// unknown:`.
pub unsafe fn count_live_0x130_actors_8069e370() -> u32 {
    let mut count = 0u32;
    let mut cursor = abi_call2!(0x8016_2D50, 0x130, 0);
    while cursor != 0 {
        count += 1;
        cursor = abi_call2!(0x8016_2D50, 0x130, cursor);
    }
    count
}

/// Decides whether another `0x130` actor may be spawned.
///
/// The guard fails when the player interface is idle and `+0xD94` is positive.
/// Otherwise it succeeds when the halfword `+0x500` is zero and fewer than
/// `+0xD7C` actors of kind `0x130` already exist ([`count_live_0x130_actors_8069e370`]).
///
/// # Original
/// - Ghidra: `FUN_8069e3d0` at `0x8069E3D0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e3d0_FUN_8069e3d0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, limits `+0xD94`/`+0xD7C`,
///   timer `+0x500`.
///
/// # Returns
/// `1` when the spawn gate opens, otherwise `0`.
///
/// # Side effects
/// Two virtual calls and one list count; no stores.
///
/// # Safety
/// The class vtable and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - every comparison is literal; the interface query and the two limits
/// are `// unknown:` role-wise (`+0xD7C` is clearly a cap).
pub unsafe fn check_can_spawn_0x130_8069e3d0(actor: usize) -> u32 {
    let holder = abi_call1!(actor_method(actor, 0x2DC), actor) as usize;
    let interface = RecJuniorClownCarCSlot2dc::at(holder).unk_5f8() as usize;
    let idle = abi_call1!(object_method(interface, 0x0C), interface);

    if idle == 0 && DaJrClownC::at(actor).unk_d94() > 0 {
        return 0;
    }
    if DEn::at(actor).timer_0() == 0
        && (platform::in_frame(crate::platform::rel(0x8069_E370u32), || count_live_0x130_actors_8069e370()) as i32) < DaJrClownC::at(actor).unk_d7c()
    {
        return 1;
    }
    0
}

/// Chooses between state `2` and state `3` from the player interface.
///
/// The class slot `+0x2DC` is probed twice: first for a non-null object, then
/// for its interface slot `+0x14`. A non-zero answer selects `3`, everything
/// else selects `2`.
///
/// # Original
/// - Ghidra: `FUN_8069e6c0` at `0x8069E6C0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e6c0_FUN_8069e6c0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`.
///
/// # Returns
/// The state tag `3` or `2`.
///
/// # Side effects
/// Up to three virtual calls; no stores.
///
/// # Safety
/// The class vtable and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the two returns and the guard are literal; the interface query is
/// `// unknown:`.
pub unsafe fn select_state_2_or_3_8069e6c0(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + DaJrClownC::OFFSET_VPTR) as usize;
    if abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) != 0 {
        let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
        let interface = RecJuniorClownCarCSlot2dc::at(holder).unk_5f8() as usize;
        if abi_call1!(object_method(interface, 0x14), interface) != 0 {
            return 3;
        }
    }
    2
}

/// Places the actor beside a nearby player and refreshes the facing flag.
///
/// `0x80064740` returns a nearby actor. When its X difference from the owner is
/// below `DAT_807CA1D4`, the owner's `+0x768` becomes the neighbour X plus the
/// signed character byte from `0x8042C1A0` times `DAT_807CA1D4`; otherwise the
/// neighbour X is copied. The owner's `+0x76C` is then its own `+0x754` plus
/// `DAT_807CA1A0`. Finally a threshold test on `+0x768 - +0xAC` picks
/// `DAT_807CA21C` or `DAT_807CA220`, and the resulting flag is written to both
/// the owner's and the player object's `+0x348` byte.
///
/// # Original
/// - Ghidra: `FUN_8069e880` at `0x8069E880` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e880_FUN_8069e880.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC`, reference `+0x754`,
///   outputs `+0x768`/`+0x76C`, character index `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One actor search, three float/word stores and two byte stores.
///
/// # Safety
/// The actor must be live; `+0x348` must be a valid character-table index.
///
/// # Confidence
/// medium - every offset and constant is literal; `0x80064740`'s result is
/// treated as an actor because its three quoted fields are world X/Y, and the
/// character table is inferred from `0x8042C1A0`.
pub unsafe fn set_target_near_nearby_actor_8069e880(actor: usize) {
    // observed: the C reserves eight bytes for the search output.
    let mut probe = crate::platform::GuestLocal::new( [0u32; 2]);
    let other = abi_call2!(0x8006_4740, actor, probe.as_mut_ptr() as u32) as usize;
    if other != 0 {
        let mut difference = DBaseActor::at(actor as usize).pos().x() - DBaseActor::at(other).pos().x();
        if difference <= platform::read_f32(crate::platform::rel(0x807C_A1FC)) {
            difference = -difference;
        }
        if difference <= platform::read_f32(crate::platform::rel(0x807C_A1D4)) {
            let character = platform::read_u8(
                0x8042_C1A0 + DActor::at(actor as usize).facing() as usize,
            ) as i8;
            DaJrClownC::at(actor).set_unk_768(DBaseActor::at(other).pos().x()
                    + (character as f32) * platform::read_f32(crate::platform::rel(0x807C_A1D4)));
        } else {
            DaJrClownC::at(actor).set_unk_768(f32::from_bits(DBaseActor::at(other).pos().x().to_bits()));
        }
        DEnJrClownBase::at(actor).set_target_y(DEnJrClownBase::at(actor).init_y() + platform::read_f32(crate::platform::rel(0x807C_A1A0)));
    }

    let mut value = platform::read_f32(crate::platform::rel(0x807C_A220));
    if platform::read_f32(crate::platform::rel(0x807C_A1FC))
        < DaJrClownC::at(actor).unk_768() - DBaseActor::at(actor as usize).pos().x()
    {
        value = platform::read_f32(crate::platform::rel(0x807C_A21C));
    }
    let flag = platform::read_f32(crate::platform::rel(0x807C_A21C)) != value;
    DActor::at(actor as usize).set_facing(flag as u8);

    let holder = abi_call1!(actor_method(actor, 0x2DC), actor) as usize;
    RecJuniorClownCarCSlot2dc::at(holder).set_unk_348(flag as u8);
}

/// Copies a three-point transform out of the model and spawns an `0x130` actor.
///
/// `0x80168230` fills a 20-byte buffer from the model block at `+0x544`; the
/// player interface then answers slot `+0x14`, whose value (shifted left once)
/// becomes the spawn id for `0x80064680(kind, owner, id, transform)`.
///
/// # Original
/// - Ghidra: `FUN_8069e9b0` at `0x8069E9B0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e9b0_FUN_8069e9b0.c`
///
/// # Arguments
/// * `actor` - live actor; model block `+0x544`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the model transform, makes two virtual calls and spawns one actor.
///
/// # Safety
/// The model block, the vtable and the player interface must be valid.
///
/// # Confidence
/// medium - the offsets, the shift and the spawn call are literal; the meaning of
/// the shift and the interface query are `// inferred:`.
pub unsafe fn spawn_0x130_actor_8069e9b0(actor: usize) {
    // `addi r5,r1,8` (filled by 0x80168230), then `addi r6,r1,8`: 0x80064680
    // keeps this slot's address in `0x80429D98`.
    let mut transform = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(
        0x8016_8230,
        actor + DEnJrClownBase::OFFSET_MODEL,
        3,
        transform.as_mut_ptr() as u32
    );

    let holder = abi_call1!(actor_method(actor, 0x2DC), actor) as usize;
    let interface = RecJuniorClownCarCSlot2dc::at(holder).unk_5f8() as usize;
    let flags = abi_call1!(object_method(interface, 0x14), interface);

    // unknown: 0x80064680 is the actor factory; 0x130 is the spawned kind.
    abi_call6!(
        0x8006_4680,
        0x130,
        actor,
        flags << 1,
        transform.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Switches to state `0x80357E9C` when the `+0x394` interface names `0x8082B8B4`.
///
/// The interface returns an object through its slot `+0x28`; that object's slot
/// `+0x18` compares itself with the name `0x8082B8B4`. On a match the class slot
/// `+0x3B4` result is handed to `0x80C33C60` together with `value`, and the
/// state `0x80357E9C` is entered.
///
/// # Original
/// - Ghidra: `FUN_8069ea30` at `0x8069EA30` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069ea30_FUN_8069ea30.c`
///
/// # Arguments
/// * `actor` - live actor; interface `+0x394`, class vtable `+0x60`.
/// * `value` - forwarded unchanged to `0x80C33C60`.
///
/// # Returns
/// `true` when the interface name matched.
///
/// # Side effects
/// Four virtual calls, one main.dol call and one state transition.
///
/// # Safety
/// Both vtables must be valid and the name argument must be a C string.
///
/// # Confidence
/// medium - the name pointer and the slots are literal; `0x80C33C60` is
/// unresolved and the compared name is `// unknown:`.
pub unsafe fn switch_state_on_name_match_8069ea30(actor: usize, value: u32) -> bool {
    let interface = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let holder = abi_call1!(
        Rec8069ea30Interface::at(interface).unk_28() as usize,
        actor + DActorMultiState::OFFSET_STATE_MGR
    ) as usize;
    let matches = abi_call2!(
        object_method(holder, 0x18),
        holder,
        crate::platform::rel(0x8082_B8B4u32)
    );

    if matches != 0 {
        let vtable = platform::read_u32(actor + DaJrClownC::OFFSET_VPTR) as usize;
        let target = abi_call1!(platform::read_u32(vtable + 0x3B4) as usize, actor);
        // unknown: 0x80C33C60 takes the actor-like object and `value`.
        abi_call2!(crate::platform::rel(0x80C3_3C60), target, value);
        abi_call2!(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor,
            0x8035_7E9C
        );
    }

    matches != 0
}

/// Slides the actor toward one of two `+0x778` targets unless the game is paused.
///
/// When `0x800A4E60` returns zero, the body picks `+0x778` or `+0x77C` depending
/// on whether the actor X at `+0xAC` is below `+0x750`, then eases `+0xAC`
/// toward that target with the step `DAT_807CA224`.
///
/// # Original
/// - Ghidra: `FUN_8069eae0` at `0x8069EAE0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069eae0_FUN_8069eae0.c`
///
/// # Arguments
/// * `actor` - live actor; X at `+0xAC`, targets `+0x778`/`+0x77C`, bound
///   `+0x750`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the interpolated X at `+0xAC`.
///
/// # Safety
/// The actor and the easing helper must be valid.
///
/// # Confidence
/// medium - the select and the target offsets are literal; the gate
/// `0x800A4E60` is identified only as a zero/non-zero predicate.
pub unsafe fn ease_x_toward_target_8069eae0(actor: usize) {
    if platform::call1(0x800A_4E60, actor as u32) == 0 {
        let far = DBaseActor::at(actor as usize).pos().x() < DEnJrClownBase::at(actor).init_x();
        let source = if far { actor + DaJrClownC::OFFSET_UNK_77C } else { actor + DaJrClownC::OFFSET_UNK_778 };
        call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(source),
            platform::read_f32(crate::platform::rel(0x807C_A224)),
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// Wave 119: `koopa_clown` spawn arming (0x8069F080..0x8069FEB0)
// ---------------------------------------------------------------------------

/// Arms the "alive" switch and the spawn cap, then resets the `+0x502` timer.
///
/// The class slot `+0x378` receives the player-interface answer, the interface
/// slot `+0x10` is pinged when slot `+0x0C` is zero, and the body finishes with
/// `+0xD7C = 1` and `+0x502 = 0x14`.
///
/// # Original
/// - Ghidra: `FUN_8069f080` at `0x8069F080` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069f080_FUN_8069f080.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, cap `+0xD7C`, timer `+0x502`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five virtual calls and two stores.
///
/// # Safety
/// The class vtable and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the slots, the constants and the stores are literal; the `+0x378`
/// switch and the pinged slot are `// unknown:` role-wise.
pub unsafe fn da_jr_clown_c_initialize_state_move(actor: usize) {
    let vtable = platform::read_u32(actor + DaJrClownC::OFFSET_VPTR) as usize;
    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarCSlot2dc::at(holder).unk_5f8() as usize;
    let alive = abi_call1!(object_method(interface, 0x14), interface);
    abi_call2!(
        platform::read_u32(vtable + 0x378) as usize,
        actor,
        (alive != 0) as u32
    );

    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarCSlot2dc::at(holder).unk_5f8() as usize;
    if abi_call1!(object_method(interface, 0x0C), interface) == 0 {
        abi_call1!(object_method(interface, 0x10), interface);
    }

    DaJrClownC::at(actor).set_unk_d7c(1);
    DEn::at(actor).set_timer_1(0x14);
}

/// Starts the "landed" state from the ground probe.
///
/// `0x80096240(actor, actor + 0xAC)` returns the byte stored at `+0x348`; the
/// halfword `+0x500` is set to `0x3C`; finally [`select_state_2_or_3_8069e6c0`] chooses the mode
/// written to `+0xD94`.
///
/// # Original
/// - Ghidra: `FUN_8069feb0` at `0x8069FEB0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069feb0_FUN_8069feb0.c`
///
/// # Arguments
/// * `actor` - live actor; probe position `+0xAC`, outputs `+0x348`, `+0x500`
///   and `+0xD94`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores, one probe call and one mode query.
///
/// # Safety
/// The actor must be live and its position readable.
///
/// # Confidence
/// medium - the stores and the call are literal; `0x80096240` is identified by
/// its result width only and its exact meaning is `// unknown:`.
pub unsafe fn da_jr_clown_c_finalize_state_bombard(actor: usize) {
    let landed = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS) as u8;
    DActor::at(actor as usize).set_facing(landed);
    DEn::at(actor).set_timer_0(0x3C);
    DaJrClownC::at(actor).set_unk_d94((platform::in_frame(crate::platform::rel(0x8069_E6C0u32), || select_state_2_or_3_8069e6c0(actor))) as i32);
}

/// Four-state "jr shot" launch actor.
///
/// # Original
/// - Ghidra: `FUN_8069F640` at `0x8069F640` (892 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069f640_FUN_8069f640.c`
///
/// # Arguments
/// * `this` - shot actor: state at `+0x360`, charge timer at `+0x500`, launch
///   string holder at `+0xD98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two `+0x544`/`+0x5EC` slots, the `+0x350`/`+0x344`/`+0x33C` slots,
/// four shared helpers, the two `0x8015F470` transform writes, the angle write
/// and the state transitions (message `0x4F0`, sound `0x5BA`, `"Wm_jr_shot"`,
/// cell `0x8082B878`).
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the state boundaries and every argument are literal; the
/// `(uVar2 & 1 & uVar3)` gate is the export's negative-comparison idiom for the
/// two slot results being odd.
pub unsafe fn da_jr_clown_c_execute_state_bombard_ready(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A1FC)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_A21C)); // 1.0
    let decay = platform::read_f32(crate::platform::rel(0x807C_A1CC)); // 0.9

    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);
    vmethod0(this + DEnJrClownBase::OFFSET_TEX_PAT_ANIM, 0x14);

    let speed = actor_method0_f32(this, 0x350);
    let gate_a = call_f32x2_u32(0x8015_F470, zero, speed, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    DBaseActor::at(this as usize).speed().set_y(DBaseActor::at(this as usize).speed().y() * decay);
    actor_method0(this, 0x344);

    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    // unknown: 0x8069EAE0 is a REL-local sibling helper.
    abi_call1!(crate::platform::rel(0x8069_EAE0), this);

    let gate_b = call_f32x2_u32(
        0x8015_F470,
        DEnJrClownBase::at(this).init_y() + platform::read_f32(crate::platform::rel(0x807C_A1C4)),
        platform::read_f32(crate::platform::rel(0x807C_A1C8)),
        (this + DBaseActor::OFFSET_POS + 0x4) as u32,
    );
    // observed: (char)0x8042C1A0[*(u8*)(this+0x348)] through the 2^52 ladder is
    // a signed byte conversion.
    let step = platform::read_u8(0x8042_C1A0 + DActor::at(this as usize).facing() as usize) as i8;
    let height = platform::read_f32(crate::platform::rel(0x807C_A23C)) * step as f32;
    call_f32x2_u32(
        0x8015_F470,
        height,
        platform::read_f32(crate::platform::rel(0x807C_A240)),
        (this + DEnJrClownBase::OFFSET_PROPELLER_SPEED) as u32,
    );
    actor_method0(this, 0x33C);

    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && zero < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    let angle = actor_method0(this, 0x374) as u16 as i16;
    abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE + 0x2, 0, angle as i32);

    let state = DActor::at(this as usize).action_state();
    if state == 1 {
        if (gate_a & 1 & gate_b) != 0 {
            let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1AECu32))]);
            abi_call4!(
                0x8016_51F0,
                this + DEnJrClownBase::OFFSET_CHR_ANIM,
                this + DEnJrClownBase::OFFSET_MODEL,
                binding.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, zero, (this + DEnJrClownBase::OFFSET_MODEL) as u32, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            call_f32_u32(0x8016_80E0, one, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x4F0,
                position.as_mut_ptr() as u32,
                0
            );
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x5BA,
                position.as_mut_ptr() as u32,
                0
            );
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 2 {
        if crate::platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32, platform::read_f32(crate::platform::rel(0x807C_A244))) != 0 {
            call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_A244)), (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            call_f32_u32(0x8016_80E0, zero, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            DEn::at(this as usize).set_timer_0(0x14);
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 3 {
        if DEn::at(this as usize).timer_0() == 0 {
            let holder = this + DaJrClownC::OFFSET_EFFECT;
            let show = ptr_at(ptr_at(holder) + 0xA4);
            abi_call4!(show, holder, crate::platform::rel(0x807F_1B1Cu32), 0, this + DBaseActor::OFFSET_MATRIX);
            let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x5BC,
                position.as_mut_ptr() as u32,
                0
            );
            call_f32_u32(0x8016_80E0, one, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 4 {
        abi_call1!(crate::platform::rel(0x8069_E5F0), this);
        if crate::platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32, platform::read_f32(crate::platform::rel(0x807C_A248))) != 0 {
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_B878));
        }
    }
}

/// Four-state launch actor with the larger charge and the `launch_big` cue.
///
/// # Original
/// - Ghidra: `FUN_8069FAB0` at `0x8069FAB0` (996 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069fab0_FUN_8069fab0.c`
///
/// # Arguments
/// * `this` - shot actor: state at `+0x360`, charge timer at `+0x500`, gate
///   words at `+0x748`/`+0x76C`, launch string holder at `+0xD98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The same transform/angle writes as [`da_jr_clown_c_execute_state_bombard_ready`], plus the `+0x398`/
/// `+0x2E0` arming pair, the message `0x4F0`, sound `0x5BB`, `"launch_big"`,
/// `"Wm_jr_shot"` and the `0x8082B878` cell.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - state stores and call arguments are literal; the state-2/state-4
/// constants are the ones the export names (`0x807CA24C` = 40.0,
/// `0x807CA250` = 44.0), not the wave-128 prose values.
pub unsafe fn da_jr_clown_c_execute_state_large_bombard_ready(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A1FC)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_A21C)); // 1.0
    let decay = platform::read_f32(crate::platform::rel(0x807C_A1CC)); // 0.9

    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);
    abi_call2!(0x8016_6280, this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM, 0);

    if DBaseActor::at(this as usize).pos().y() < DEnJrClownBase::at(this).target_y()
        && DBaseActor::at(this as usize).speed().y() < platform::read_f32(crate::platform::rel(0x807C_A194))
        && DaJrClownC::at(this).unk_748() == 0
    {
        actor_method0(this, 0x398);
        actor_method0(this, 0x2E0);
        let charge = actor_method0(this, 0x39C) as u16 as i16;
        DaJrClownC::at(this).set_unk_748(charge as i32 as u32);
    }

    let speed = actor_method0_f32(this, 0x350);
    let gate_a = call_f32x2_u32(0x8015_F470, zero, speed, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    DBaseActor::at(this as usize).speed().set_y(DBaseActor::at(this as usize).speed().y() * decay);
    actor_method0(this, 0x344);

    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    abi_call1!(crate::platform::rel(0x8069_EAE0), this);

    let gate_b = call_f32x2_u32(
        0x8015_F470,
        DEnJrClownBase::at(this).init_y() + platform::read_f32(crate::platform::rel(0x807C_A1C4)),
        platform::read_f32(crate::platform::rel(0x807C_A1C8)),
        (this + DBaseActor::OFFSET_POS + 0x4) as u32,
    );
    let step = platform::read_u8(0x8042_C1A0 + DActor::at(this as usize).facing() as usize) as i8;
    let height = platform::read_f32(crate::platform::rel(0x807C_A23C)) * step as f32;
    call_f32x2_u32(
        0x8015_F470,
        height,
        platform::read_f32(crate::platform::rel(0x807C_A240)),
        (this + DEnJrClownBase::OFFSET_PROPELLER_SPEED) as u32,
    );
    actor_method0(this, 0x33C);

    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && zero < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    let angle = actor_method0(this, 0x374) as u16 as i16;
    abi_call2!(0x800A_4480, this, angle as i32);

    let state = DActor::at(this as usize).action_state();
    if state == 1 {
        if (gate_a & 1 & gate_b) != 0 {
            let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_1B28u32))]);
            abi_call4!(
                0x8016_51F0,
                this + DEnJrClownBase::OFFSET_CHR_ANIM,
                this + DEnJrClownBase::OFFSET_MODEL,
                binding.as_mut_ptr() as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, zero, (this + DEnJrClownBase::OFFSET_MODEL) as u32, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            call_f32_u32(0x8016_80E0, one, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x4F0,
                position.as_mut_ptr() as u32,
                0
            );
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x5BB,
                position.as_mut_ptr() as u32,
                0
            );
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 2 {
        if crate::platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32, platform::read_f32(crate::platform::rel(0x807C_A24C))) != 0 {
            call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_A24C)), (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            call_f32_u32(0x8016_80E0, zero, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            DEn::at(this as usize).set_timer_0(0x14);
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 3 {
        if DEn::at(this as usize).timer_0() == 0 {
            let holder = this + DaJrClownC::OFFSET_EFFECT;
            let show = ptr_at(ptr_at(holder) + 0xA4);
            abi_call4!(show, holder, crate::platform::rel(0x807F_1B1Cu32), 0, this + DBaseActor::OFFSET_MATRIX);
            let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x5BC,
                position.as_mut_ptr() as u32,
                0
            );
            call_f32_u32(0x8016_80E0, one, (this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32);
            DActor::at(this as usize).set_action_state(state + 1);
        }
    } else if state == 4 {
        abi_call1!(crate::platform::rel(0x8069_E5F0), this);
        if crate::platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32)((this + DEnJrClownBase::OFFSET_CHR_ANIM) as u32, platform::read_f32(crate::platform::rel(0x807C_A250))) != 0 {
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_B878));
        }
    }
}

/// Four-state "launch charge" actor.
///
/// # Original
/// - Ghidra: `FUN_806A0290` at `0x806A0290` (948 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a0290_FUN_806a0290.c`
///
/// # Arguments
/// * `this` - charge actor: state at `+0xD8`, `+0xD8C` countdown, `+0xD88`
///   release timer, angle at `+0x102`, pitch scale at `+0xE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the `+0x544` slot, the `0x80166280` pose reset, the height write into
/// `+0x740` and one of four state arms that emit the `0x5AC` sound context and
/// the `0x80357AB4`/`0x803579B4`/`0x803578F4`/`0x8082B734` cells.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the `_savegpr` "return value" the export shows is entry `r3`; every
/// offset and immediate is literal.
pub unsafe fn da_jr_clown_c_execute_state_damaged(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A1FC)); // 0.0

    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);
    abi_call2!(0x8016_6280, this + DEnJrClownBase::OFFSET_MAT_CLR_ANIM, 0);

    let step = platform::read_u8(0x8042_C1A0 + DActor::at(this as usize).facing() as usize) as i8;
    let height = platform::read_f32(crate::platform::rel(0x807C_A23C)) * step as f32;
    call_f32x2_u32(
        0x8015_F470,
        height,
        platform::read_f32(crate::platform::rel(0x807C_A240)),
        (this + DEnJrClownBase::OFFSET_PROPELLER_SPEED) as u32,
    );
    actor_method0(this, 0x33C);

    // observed 0x806A0328: the state word is `+0x360` (`lwz r0,0x360(r31)`).
    let state = DActor::at(this).action_state();
    if state == 1 {
        DaJrClownC::at(this).set_unk_d8c(DaJrClownC::at(this).unk_d8c() - 1);
        let owner = actor_method0(this, 0x2DC) as usize;
        let quiet = platform::read_i32(RecJuniorClownCarCSlot2dc::at(owner).unk_5f8() as usize + 4) < 1;
        if quiet {
            // 0x806A037C: only this arm turns the heading, and the result of 0x8015F4F0 is not read
            // (`lwz r0,0xd8c(r31)` follows the call at 0x806A0390).
            abi_call3!(0x8015_F4F0, this + DBaseActor::OFFSET_ANGLE + 0x2, 0, 0x1000);
            if DaJrClownC::at(this).unk_d8c() == 0 {
                let owner = actor_method0(this, 0x2DC) as usize;
                actor_method1(owner, 0xD4, 0x8035_7AB4);
                actor_method1(this, 0xD4, 0x8035_7F9C);
            }
        } else if DaJrClownC::at(this).unk_d8c() == 0 {
            // 0x806A03F4: the state word is loaded again.
            DActor::at(this).set_action_state(DActor::at(this).action_state() + 1);
        }
    } else if state == 2 {
        abi_call1!(0x8009_55F0, this);
        let context_id = platform::read_u32(this);
        // 0x806A0414 / 0x806A04A0: the manager word is loaded before 0x8006A4B0.
        let manager = platform::read_u32(0x8042_9D5C);
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_8660,
            manager,
            0x5AC,
            context_id,
            position.as_mut_ptr() as u32,
            0
        );
        if DaJrClownC::at(this).unk_d88() == 0x0F {
            let owner = actor_method0(this, 0x2DC) as usize;
            actor_method1(owner, 0xD4, 0x8035_79B4);
            // 0x806A0474: loaded again after the calls.
            DActor::at(this).set_action_state(DActor::at(this).action_state() + 1);
        } else {
            DaJrClownC::at(this).set_unk_d88(DaJrClownC::at(this).unk_d88() - 1);
        }
    } else if state == 3 {
        abi_call1!(0x8009_55F0, this);
        let context_id = platform::read_u32(this);
        // 0x806A0414 / 0x806A04A0: the manager word is loaded before 0x8006A4B0.
        let manager = platform::read_u32(0x8042_9D5C);
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
        abi_call5!(
            0x8019_8660,
            manager,
            0x5AC,
            context_id,
            position.as_mut_ptr() as u32,
            0
        );
        DBaseActor::at(this as usize).speed().set_x(DBaseActor::at(this as usize).speed().x() * platform::read_f32(crate::platform::rel(0x807C_A1A8)));
        let target = actor_method0(this, 0x370) as u16 as i16;
        // 0x806A04F0: `lha`, `extsh`, `subf`: a 32-bit difference of two sign-extended halves.
        let delta = (DBaseActor::at(this as usize).angle().y() as u16 as i16 as i32) - (target as i32);
        // observed: the export's `0x4330` ladder is a signed short -> float
        // conversion, and the receiver is `this` (not the vtable owner).
        let rotate = actor_method(this, 0x374);
        let rotate_method = crate::platform::guest_fn!(rotate, fn(f32, u32) -> u32);
        rotate_method(delta as f32, this as u32);
        if abi_call1!(0x8016_9020, this + DEnJrClownBase::OFFSET_CHR_ANIM) != 0 {
            DBaseActor::at(this as usize).speed().set_x(zero);
            DaJrClownC::at(this).set_unk_d86(0);
            DBaseActor::at(this as usize).angle().set_y((target as u16) as i16);
            actor_method0(this, 0x394);
            // 0x806A056C: loaded again after the calls.
            DActor::at(this).set_action_state(DActor::at(this).action_state() + 1);
        }
    } else if state == 4 {
        let owner = actor_method0(this, 0x2DC) as usize;
        // inferred: the export drops the receiver of the `+0x28` slot; the
        // natural receiver is the object whose vtable is read, `owner + 0x394`.
        let sub = owner + RecJuniorClownCarCSlot2dc::OFFSET_UNK_394;
        let factory = ptr_at(ptr_at(sub) + 0x28);
        let model = abi_call1!(factory, sub) as usize;
        let test = ptr_at(ptr_at(model) + 0x14);
        if abi_call2!(test, model, 0x8035_79F4) != 0 {
            let owner = actor_method0(this, 0x2DC) as usize;
            if abi_call1!(0x8016_9020, owner + RecJuniorClownCarCSlot2dc::OFFSET_UNK_644) != 0 {
                actor_method1(this, 0xD4, crate::platform::rel(0x8082_B734));
                let owner = actor_method0(this, 0x2DC) as usize;
                actor_method1(owner, 0xD4, 0x8035_78F4);
            }
        }
    }
}

/// Rebuilds the 3x3 basis at `this+0x544` and normalises its three columns.
///
/// Clears the two scalar fields (`+0x744`, `+0x11C`), asks `0x80168180` to fill
/// a 3x4 float matrix, normalises each of the three columns with `0x80170980`
/// and writes the results back, then sets the done flag `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_8069f560` at `0x8069F560` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069f560_FUN_8069f560.c`
///
/// # Arguments
/// * `this` - actor: cast object `+0x544`, resets `+0x744`/`+0x11C`, done flag
///   `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls and the three-column write-back.
///
/// # Safety
/// `this` must be live and `+0x544` must be a castable object.
///
/// # Confidence
/// high - all 52 words decode, the save/restore pair is a straight `_savegpr`
/// helper, and the three columns plus both resets are literal.
pub unsafe fn da_jr_clown_c_initialize_state_bombard_ready(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A1FC)); // observed: 0.0
    DEnJrClownBase::at(this).set_unk_744(0);
    DBaseActor::at(this as usize).set_accel(zero);

    // unknown: 0x80168180(this+0x544, 2, out) fills a 3x4 float matrix.
    let mut matrix = crate::platform::GuestLocal::new( [0.0f32; 12]);
    abi_call3!(0x8016_8180, this + DEnJrClownBase::OFFSET_MODEL, 2, matrix.as_mut_ptr());

    for i in 0..3usize {
        // observed: column `i` is `matrix[i]`, `matrix[4+i]`, `matrix[8+i]`.
        let mut column = crate::platform::GuestLocal::new( [matrix[i], matrix[4 + i], matrix[8 + i]]);
        // unknown: 0x80170980 normalises a three-float vector in place.
        abi_call1!(0x8017_0980, column.as_mut_ptr());
        matrix[i] = column[0];
        matrix[4 + i] = column[1];
        matrix[8 + i] = column[2];
    }

    DActor::at(this as usize).set_action_state(1);
}

/// Rebuilds and normalises the 3x3 basis - the relocated copy of `0x8069F560`.
///
/// A word-for-word comparison of the two 208-byte bodies shows exactly four
/// differing words, all `bl` displacements shifted by the `0x470` relocation
/// delta. The dataflow is identical, so the body delegates to the twin.
///
/// # Original
/// - Ghidra: `FUN_8069f9d0` at `0x8069F9D0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069f9d0_FUN_8069f9d0.c`
///
/// # Arguments
/// * `this` - actor, exactly as [`da_jr_clown_c_initialize_state_bombard_ready`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical to [`da_jr_clown_c_initialize_state_bombard_ready`].
///
/// # Safety
/// Identical to [`da_jr_clown_c_initialize_state_bombard_ready`].
///
/// # Confidence
/// high - byte-identical dataflow modulo relocation; no new constant or callee.
pub unsafe fn da_jr_clown_c_initialize_state_large_bombard_ready(this: usize) {
    da_jr_clown_c_initialize_state_bombard_ready(this);
}

/// Rebuilds and normalises the 3x3 basis and forwards it through `+0xD98`.
///
/// The same rebuild as [`da_jr_clown_c_initialize_state_bombard_ready`] without the two prologue clears; instead
/// of setting the `+0x360` flag, virtual slot `+0xB4` on the embedded object at
/// `this+0xD98` receives the finished 3x4 matrix.
///
/// # Original
/// - Ghidra: `FUN_8069e5f0` at `0x8069E5F0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069e5f0_FUN_8069e5f0.c`
///
/// # Arguments
/// * `this` - actor: cast object `+0x544`, dispatch object `+0xD98`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls and one virtual dispatch with the matrix pointer.
///
/// # Safety
/// `this` must be live and `+0x544` must be a castable object.
///
/// # Confidence
/// high - the body is the `0x8069F560` loop with the resets removed and the
/// `+0x360` store replaced by the `0xD98`/`0xB4` dispatch.
pub unsafe fn rebuild_normalise_basis_8069e5f0(this: usize) {
    // unknown: 0x80168180(this+0x544, 2, out) fills a 3x4 float matrix.
    let mut matrix = crate::platform::GuestLocal::new( [0.0f32; 12]);
    abi_call3!(0x8016_8180, this + DEnJrClownBase::OFFSET_MODEL, 2, matrix.as_mut_ptr());

    for i in 0..3usize {
        let mut column = crate::platform::GuestLocal::new( [matrix[i], matrix[4 + i], matrix[8 + i]]);
        // unknown: 0x80170980 normalises a three-float vector in place.
        abi_call1!(0x8017_0980, column.as_mut_ptr());
        matrix[i] = column[0];
        matrix[4 + i] = column[1];
        matrix[8 + i] = column[2];
    }

    // unknown: vmethod(this+0xD98, 0xB4)(this+0xD98, &matrix) receives the block.
    let submit = ptr_at((DaJrClownC::at(this).effect() as usize) + 0xB4);
    abi_call2!(submit, this + DaJrClownC::OFFSET_EFFECT, matrix.as_ptr());
}

/// Per-frame shot update: gates on the shot-owner's two virtual queries, steps
/// the `+0x740` transform and clamps `+0xEC`.
///
/// This is the un-specialised body that the already-translated `da_jr_clown_c_execute_state_bombard_ready`
/// tail repeats almost verbatim (`da_jr_clown_c_execute_state_bombard_ready` inlines the same `0x544` slot,
/// the same `0x8015F470` transform write and the same `0x8006EF40`/`0x8006FA40`
/// pair).
///
/// # Original
/// - Ghidra: `FUN_8069ff00` at `0x8069FF00` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069ff00_FUN_8069ff00.c`
///
/// # Arguments
/// * `this` - live shot actor; owner vtable at `+0x60`, sub-object at `+0x544`,
///   character/mirror byte at `+0x348`, transform at `+0x740`, transform helper
///   block at `+0x1EC`, timer `+0xEC`, path element at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the `+0x544` slot, the owner's `+0x2DC`/`+0x380`/`+0x33C`/`+0xD4`
/// slots, the inner object's `+0x0C`/`+0x10` slots, `0x8006EF40`/`0x8006FA40`,
/// `0x80169020` and the `0x8015F470` transform write. May clear `+0xEC`.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`; the
/// `+0x5F8` word of the `+0x2DC` result must be a live object.
///
/// # Confidence
/// high - every displacement, slot and call target was re-read from the raw
/// words `0x8069FF00..0x806A006C`. The export's `CONCAT44(0x4330,..) - double`
/// shape is the compiler's signed-byte→float ladder (see the same correction in
/// `da_jr_clown_c_execute_state_bombard_ready` / `check_lane_x_gap_806843b0`): `lbzx` into `0x8042C1A0`, `extsb`, and the
/// `0x807CA208` subtrahend is the `2^52 + 2^31` magic. The gate uses the two
/// virtual results only through `== 0`, so the boolean is kept.
pub unsafe fn da_jr_clown_c_execute_state_bombard(this: usize) {
    abi_call1!(crate::platform::rel(0x8069_E5F0), this);
    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);

    let owner = actor_method0(this, 0x2DC) as usize;
    let inner = RecJuniorClownCarCSlot2dc::at(owner).unk_5f8() as usize;
    let mut flag = true;
    if vmethod0(inner, 0x0C) == 0 && vmethod0(inner, 0x10) == 0 {
        flag = false;
    }
    if flag {
        actor_method0(this, 0x380);
    }

    // observed: (char)0x8042C1A0[*(u8*)(this+0x348)] through the 2^52 ladder is
    // a signed byte conversion (same idiom as da_jr_clown_c_execute_state_bombard_ready and check_lane_x_gap_806843b0).
    let step = platform::read_u8(0x8042_C1A0 + DActor::at(this as usize).facing() as usize) as i8;
    let height = platform::read_f32(crate::platform::rel(0x807C_A23C)) * step as f32; // 30.0
    call_f32x2_u32(
        0x8015_F470,
        height,
        platform::read_f32(crate::platform::rel(0x807C_A240)), // 5.0
        (this + DEnJrClownBase::OFFSET_PROPELLER_SPEED) as u32,
    );
    actor_method0(this, 0x33C);

    let zero = platform::read_f32(crate::platform::rel(0x807C_A1FC)); // 0.0
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && zero < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    if abi_call1!(0x8016_9020, this + DEnJrClownBase::OFFSET_CHR_ANIM) != 0 {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_B734));
    }
}


/// Registers the eight `daJrClownC_c` states.
///
/// The states are `Move`, `DemoWait`, `DemoAwake`, `BombardRea`,
/// `LargeBomba`, `Bombard`, `Damaged` and `Fire`. All descriptors use the
/// state vtable `0x807F2204` (the three bombardment states use the alternate
/// vtable `0x807F2238`) and one of the two registered destructors. Five states
/// carry an extra handler word from the constant getters translated below.
///
/// # Original
/// `FUN_806a0b30`, `0x806A0B30`, 1,688 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a0b30_FUN_806a0b30.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies two configuration words, builds eight state descriptors at
/// `0x8082B734..0x8082B8F4`, installs five handler words, and pushes eight
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the class string, all eight state names, parameter blocks, both
/// vtables and both destructors are explicit.
pub unsafe fn register_eight_states_806a0b30() {
    platform::write_u32(crate::platform::rel(0x807F_1AAC), platform::read_u32(0x8042_C330));
    platform::write_u32(crate::platform::rel(0x807F_1AB0), platform::read_u32(0x8042_C330));

    let handler0 = return_data_80357e5c_806a12d0();
    register_state_desc(
        crate::platform::rel(0x8082_B734),
        crate::platform::rel(0x807F_20F8),
        crate::platform::rel(0x807F_2204),
        crate::platform::rel(0x807F_1FD8),
        crate::platform::rel(0x806A_1230),
        crate::platform::rel(0x8082_B728),
    );
    platform::write_u32(crate::platform::rel(0x8082_B734) + 0x30, handler0);

    let handler1 = return_data_80357ddc_806a12c0();
    register_state_desc(
        crate::platform::rel(0x8082_B774),
        crate::platform::rel(0x807F_2114),
        crate::platform::rel(0x807F_2204),
        crate::platform::rel(0x807F_1FFC),
        crate::platform::rel(0x806A_1230),
        crate::platform::rel(0x8082_B768),
    );
    platform::write_u32(crate::platform::rel(0x8082_B774) + 0x30, handler1);

    let handler2 = return_data_80357e1c_806a12b0();
    register_state_desc(
        crate::platform::rel(0x8082_B7B4),
        crate::platform::rel(0x807F_2138),
        crate::platform::rel(0x807F_2204),
        crate::platform::rel(0x807F_2020),
        crate::platform::rel(0x806A_1230),
        crate::platform::rel(0x8082_B7A8),
    );
    platform::write_u32(crate::platform::rel(0x8082_B7B4) + 0x30, handler2);

    register_state_desc(
        crate::platform::rel(0x8082_B7F8),
        crate::platform::rel(0x807F_2158),
        crate::platform::rel(0x807F_2238),
        crate::platform::rel(0x807F_2044),
        crate::platform::rel(0x806A_11D0),
        crate::platform::rel(0x8082_B7E8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_B838),
        crate::platform::rel(0x807F_2180),
        crate::platform::rel(0x807F_2238),
        crate::platform::rel(0x807F_2068),
        crate::platform::rel(0x806A_11D0),
        crate::platform::rel(0x8082_B828),
    );
    register_state_desc(
        crate::platform::rel(0x8082_B878),
        crate::platform::rel(0x807F_21A8),
        crate::platform::rel(0x807F_2238),
        crate::platform::rel(0x807F_208C),
        crate::platform::rel(0x806A_11D0),
        crate::platform::rel(0x8082_B868),
    );

    let handler6 = return_data_80357e9c_806a12a0();
    register_state_desc(
        crate::platform::rel(0x8082_B8B4),
        crate::platform::rel(0x807F_21C8),
        crate::platform::rel(0x807F_2204),
        crate::platform::rel(0x807F_20B0),
        crate::platform::rel(0x806A_1230),
        crate::platform::rel(0x8082_B8A8),
    );
    platform::write_u32(crate::platform::rel(0x8082_B8B4) + 0x30, handler6);

    let handler7 = return_data_80357f5c_806a1290();
    register_state_desc(
        crate::platform::rel(0x8082_B8F4),
        crate::platform::rel(0x807F_21E8),
        crate::platform::rel(0x807F_2204),
        crate::platform::rel(0x807F_20D4),
        crate::platform::rel(0x806A_1230),
        crate::platform::rel(0x8082_B8E8),
    );
    platform::write_u32(crate::platform::rel(0x8082_B8F4) + 0x30, handler7);
}

/// Destroys one registered `daJrClownC_c` bombardment state object.
///
/// # Original
/// `FUN_806a11d0`, `0x806A11D0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a11d0_FUN_806a11d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn release_state_object_806a11d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered `daJrClownC_c` movement/fire state object.
///
/// # Original
/// `FUN_806a1230`, `0x806A1230`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a1230_FUN_806a1230.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn release_state_object_806a1230(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the `Fire` handler constant `0x80357F5C`.
///
/// # Original
/// `FUN_806a1290`, `0x806A1290`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a1290_FUN_806a1290.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357F5C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80357f5c_806a1290() -> u32 {
    0x8035_7F5C
}

/// Returns the `Damaged` handler constant `0x80357E9C`.
///
/// # Original
/// `FUN_806a12a0`, `0x806A12A0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a12a0_FUN_806a12a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357E9C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80357e9c_806a12a0() -> u32 {
    0x8035_7E9C
}

/// Returns the `DemoAwake` handler constant `0x80357E1C`.
///
/// # Original
/// `FUN_806a12b0`, `0x806A12B0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a12b0_FUN_806a12b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357E1C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80357e1c_806a12b0() -> u32 {
    0x8035_7E1C
}

/// Returns the `DemoWait` handler constant `0x80357DDC`.
///
/// # Original
/// `FUN_806a12c0`, `0x806A12C0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a12c0_FUN_806a12c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357DDC`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80357ddc_806a12c0() -> u32 {
    0x8035_7DDC
}

/// Returns the `Move` handler constant `0x80357E5C`.
///
/// # Original
/// `FUN_806a12d0`, `0x806A12D0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a12d0_FUN_806a12d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357E5C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80357e5c_806a12d0() -> u32 {
    0x8035_7E5C
}

/// Allocates `0xEB0` bytes and forwards to the in-place constructor
/// [`da_jr_clown_c_da_jr_clown_c_c`].
///
/// # Original
/// `FUN_8069DB90`, `0x8069db90`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/8069db90_FUN_8069db90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls [`da_jr_clown_c_da_jr_clown_c_c`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_jr_clown_c_da_jr_clown_c_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn da_jr_clown_c_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xEB0) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x8069_DBC0u32), || da_jr_clown_c_da_jr_clown_c_c(actor));
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 124: `0x806A` bucket helpers (0x806A13C0..0x806AE9D0)
// ---------------------------------------------------------------------------
//
// The bucket repeats the helper set that every registered stage actor carries:
// a five-link `+0x30` child-chain walk, a `:`-suffix name compare, a
// `0x802DCBFC` forwarder and a registered-state destructor. This pass takes the
// copies of that set listed in the module header plus the effect, container and
// model-actor bodies. `DAT_` names below are kept by address; their roles are
// only claimed where a neighbour in this file proves them.

/// Walks at most five `+0x30` child links and returns the last node that failed
/// the child probe.
///
/// Each level asks the *child* (`*(node + 0x30)`) through its vtable slot
/// `+0xC`; a non-zero answer stops the walk and the parent node is returned.
/// After five successful failures the walk recurses on the fifth child, so the
/// whole chain is eventually visited. Identical in shape to [`find_ancestor_with_child_80672e20`] and
/// [`find_chain_node_806be930`].
///
/// # Original
/// - Ghidra: `FUN_806a13c0` at `0x806A13C0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a13c0_FUN_806a13c0.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, the deepest node when the probe never
/// fires, or whatever the recursive call returns.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be a live object whose first word is a valid vtable.
///
/// # Confidence
/// medium - the unrolling and the recursion are literal; the export drops the
/// `this` argument of the `+0xC` call (it is `r3`, i.e. the child), and the
/// meaning of the probe is unknown.
pub unsafe fn find_ancestor_with_child_806a13c0(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec806a13c0Current::at(current).unk_30() as usize;
        // observed: Ghidra prints `(**(code **)(*child + 0xc))()` with no
        // arguments; the receiver is the child itself.
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec806a13c0Current::at(current).unk_30() as usize;
        level += 1;
    }
    // observed 0x806A1474/0x806A1478: the recursion receives the last probed
    // node (`r31`), already one link past `current`.
    platform::in_frame(crate::platform::rel(0x806A_13C0u32), || find_ancestor_with_child_806a13c0(current))
}

/// Compares the object's name with `name` after trimming both at the first `:`.
///
/// The argument is advanced past its `:`; the object name is fetched through the
/// vtable slot `+0x20` and trimmed the same way before `0x802E1AB4` compares the
/// two strings. Identical to [`compare_actor_name_806bea10`] apart from its address.
///
/// # Original
/// - Ghidra: `FUN_806a14a0` at `0x806A14A0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a14a0_FUN_806a14a0.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - both library helpers are identified only by argument shape
/// (`0x802E1C40` scans for `:`; `0x802E1AB4` is the name compare used by
/// [`compare_name_suffix_80672f00`]); the export also adds one to a null `strchr` result, which is
/// kept literally.
pub unsafe fn compare_name_suffix_806a14a0(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a1560` at `0x806A1560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1560_FUN_806a1560.c`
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
/// - Ghidra: `FUN_806a1560` at `0x806A1560` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1560_FUN_806a1560.c`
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
pub unsafe fn call_interface_slot_18_806a1560(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a1590` at `0x806A1590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1590_FUN_806a1590.c`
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
/// - Ghidra: `FUN_806a1590` at `0x806A1590` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a1590_FUN_806a1590.c`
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
pub unsafe fn call_interface_slot_24_806a1590(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `Bombard`, entry: tail call of `0x8069E9B0`.
///
/// # Original
/// - Address: `0x8069FEA0` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_jr_clown_c_initialize_state_bombard(this: usize) {
    spawn_0x130_actor_8069e9b0(this);
}
