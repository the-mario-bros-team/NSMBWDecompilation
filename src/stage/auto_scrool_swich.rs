//! `daAutoScroolSwich_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{DActor, DActorStageFieldsS, DBaseActor, DBg, DEn, DaAutoScroolSwich, FBase, SSceneColliderS};
use crate::game::bases::*;


/// Starts the `+0x704` motion and plays the `0x80827F90` animation once.
///
/// The body returns immediately when `+0x764` is non-zero; otherwise it feeds the
/// `0.0` pool word into `0x80166EF0(this + 0x704, 0)` and calls the class vtable
/// slot `+0xD4` with the `0x80827F90` animation name.
///
/// # Original
/// - Ghidra: `FUN_8064ac90` at `0x8064AC90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064ac90_FUN_8064ac90.c`
///
/// # Arguments
/// * `this` - actor; motion object `+0x704`, gate word `+0x764`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts the motion record and switches the animation.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable; `0x80827F90` is this REL's
/// BSS, so the name reads as zero in the shipped image and must be built before
/// the call.
///
/// # Confidence
/// medium - the gate, the two arguments of `0x80166EF0` and the vtable slot are
/// literal; the animation name is a runtime-built BSS string.
pub unsafe fn da_auto_scrool_swich_execute_state_hit_wait(this: usize) {
    if DaAutoScroolSwich::at(this).unk_764() != 0 {
        return;
    }
    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_8588)), // 0.0
        (this + DaAutoScroolSwich::OFFSET_UNK_704) as u32,
        0u32,
    );
    let vtable = platform::read_u32(this + DEn::OFFSET_VPTR) as usize;
    abi_call2!(ptr_at(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER), this, crate::platform::rel(0x8082_7F90u32));
}


// ---------------------------------------------------------------------------
// Wave 17: actor model loaders (0x8064A6D0..0x8066C130)
//
// Nine resource-loading methods. Each one constructs an NW4R resource accessor,
// loads a named BRRES, binds one or more animations, and releases the accessor.
// The BRRES/pane strings identify the actor family even where the class vtable
// is not visible from the body.
// ---------------------------------------------------------------------------

/// Loads the `block_arrow` model and its default animation.
///
/// # Original
/// `FUN_8064A6D0`, `0x8064A6D0`, 324 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064a6d0_FUN_8064a6d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x6A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_block_arrow_807e39a0` from `s_g3d_block_arrow_brres_807e3988`,
/// starts the `0x23` animation, and writes `+0x6BC`, `+0x700` and the model
/// objects at `+0x6C0`/`+0x704`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings and every call are explicit.
pub unsafe fn load_block_arrow_model_8064a6d0(actor: usize) {
    let auto_scrool_swich = DaAutoScroolSwich::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaAutoScroolSwich::OFFSET_UNK_6A0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_39A0u32),
        crate::platform::rel(0x807E_3988u32)
    );
    auto_scrool_swich.set_unk_6bc(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaAutoScroolSwich::OFFSET_UNK_6BC, crate::platform::rel(0x807E_39A0u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + DaAutoScroolSwich::OFFSET_UNK_6C0,
        binding.as_mut_ptr() as u32,
        actor + DaAutoScroolSwich::OFFSET_UNK_6A0,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaAutoScroolSwich::OFFSET_UNK_6C0);
    abi_call2!(0x8016_A000, actor + DaAutoScroolSwich::OFFSET_UNK_6C0, actor + DaAutoScroolSwich::OFFSET_UNK_698);

    let mut animation = crate::platform::GuestLocal::new( [0u32; 4]);
    animation[0] = abi_call2!(0x8023_A200, actor + DaAutoScroolSwich::OFFSET_UNK_6BC, crate::platform::rel(0x807E_39A0u32));
    auto_scrool_swich.set_unk_700(animation[0]);
    let mut second = crate::platform::GuestLocal::new( model);
    abi_call6!(
        0x8016_6830,
        actor + DaAutoScroolSwich::OFFSET_UNK_704,
        (second.as_mut_ptr() as *mut u32) as u32,
        (animation.as_mut_ptr().add(0) as *mut u32) as u32,
        actor + DaAutoScroolSwich::OFFSET_UNK_6A0,
        0,
        1
    );
    let mut first = crate::platform::GuestLocal::new( [0u32; 4]);
    first[0] = auto_scrool_swich.unk_700();
    abi_call5!(
        0x8016_6BD0,
        actor + DaAutoScroolSwich::OFFSET_UNK_704,
        actor + DaAutoScroolSwich::OFFSET_UNK_6C0,
        first.as_mut_ptr() as u32,
        0,
        1
    );
    // observed: the C calls the vtable slot at +0x18 with (model, animation).
    vmethod1(actor + DaAutoScroolSwich::OFFSET_UNK_6C0, 0x18, (actor + DaAutoScroolSwich::OFFSET_UNK_704) as u32);
    // unknown: 0x80166F10 sets the animation playback speed from 0x807C8588.
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_8588)),
        (actor + DaAutoScroolSwich::OFFSET_UNK_704) as u32,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaAutoScroolSwich::OFFSET_UNK_6A0);
}

// ---------------------------------------------------------------------------
// `block_arrow` actor bodies (0x8064A290..0x8064A5F0)
//
// [`load_block_arrow_model_8064a6d0`] loads `g3d/block_arrow.brres` into the model at `+0x6C0` for
// this actor; the two bodies below configure the same object: the packed `+4`
// word chooses the model variant, and `+0x7C` is the matrix rebuilt from the
// `+0xAC` position and the `+0x100` rotation pair.
// ---------------------------------------------------------------------------

/// Configures the `block_arrow` variant and its three callback records.
///
/// # Original
/// - Ghidra: `FUN_8064a290` at `0x8064A290` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a290_FUN_8064a290.c`
///
/// # Arguments
/// * `this` - the `block_arrow` actor; `+4` is the packed variant word.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Splits `+4` into the nibbles stored at `+0x348`, `+0x778` and `+0x77C`,
/// writes the `0x807C8568` table entry to `+0x758`, calls [`load_block_arrow_model_8064a6d0`] to
/// load the model, sets the three colour words at `+0xDC..+0xE4` and
/// `+0x74C..+0x754`, arms the callback table at `+0x730..+0x748`, builds the
/// frame driver at `+0x534` and sends `0x80827F90` to the `+0x60` vtable slot
/// `+0xD4`.
///
/// # Safety
/// `this` must be a live actor with the resource manager at `0x8042A038`.
///
/// # Confidence
/// medium - every store and call is literal; the nibble roles are `// inferred:`
/// from the table lookup, and `0x8064A6D0` is called with this actor because
/// that is the only receiver in scope.
pub unsafe fn init_block_arrow_variant_8064a290(this: usize) -> u32 {
    let actor_view = DActor::at(this);
    let auto_scrool_swich = DaAutoScroolSwich::at(this);
    let packed = FBase::at(this).params();
    actor_view.set_facing((packed & 0xF) as u8);
    auto_scrool_swich.set_unk_778((packed >> 4) & 0xF);
    auto_scrool_swich.set_unk_77c((packed >> 8) & 0xF);
    auto_scrool_swich.set_unk_758(crate::game::layouts::RecInitBlockArrowVariant8064a290Block::at(crate::platform::rel(0x807C_8568)).unk_0((packed & 0xF) as usize));
    crate::platform::in_frame(crate::platform::rel(0x8064_A6D0u32), || load_block_arrow_model_8064a6d0(this));
    let colour = platform::read_u32(crate::platform::rel(0x807C_8570));
    crate::game::layouts::RecInitBlockArrowVariant8064a290This::at(this as usize).set_scale( colour);
    crate::game::layouts::RecInitBlockArrowVariant8064a290This::at(this as usize).set_unk_e0( colour);
    crate::game::layouts::RecInitBlockArrowVariant8064a290This::at(this as usize).set_unk_e4( colour);
    // unknown: 0x80021690 applies a double height to the actor.
    call_f64_u32(0x8002_1690, DBaseActor::at(this).pos().y() as f64, this as u32);
    auto_scrool_swich.set_unk_74c(colour);
    auto_scrool_swich.set_unk_750(colour);
    auto_scrool_swich.set_unk_754(colour);
    let highlight = platform::read_u32(crate::platform::rel(0x807C_8574));
    let shadow = platform::read_u32(crate::platform::rel(0x807C_8578));
    auto_scrool_swich.set_unk_730(highlight);
    auto_scrool_swich.set_unk_734(shadow);
    auto_scrool_swich.set_unk_738(shadow);
    auto_scrool_swich.set_unk_73c(highlight);
    auto_scrool_swich.set_unk_740(0x8002_0BF0);
    auto_scrool_swich.set_unk_744(0x8002_0E70);
    auto_scrool_swich.set_unk_748(0x8002_1010);
    // unknown: 0x8007FB10 builds the three-callback frame driver.
    abi_call6!(
        0x8007_FB10,
        this + DaAutoScroolSwich::OFFSET_UNK_534,
        this,
        this + DaAutoScroolSwich::OFFSET_UNK_730,
        3,
        actor_view.layer(),
        this + DaAutoScroolSwich::OFFSET_UNK_74C
    );
    abi_call1!(0x8007_F900, this + DaAutoScroolSwich::OFFSET_UNK_534);
    let vtable = platform::read_u32(this + DEn::OFFSET_VPTR) as usize;
    let refresh = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
    abi_call2!(refresh, this, crate::platform::rel(0x8082_7F90u32));
    1
}

/// Rebuilds the actor's matrix from its position and rotation.
///
/// # Original
/// - Ghidra: `FUN_8064a5f0` at `0x8064A5F0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a5f0_FUN_8064a5f0.c`
///
/// # Arguments
/// * `this` - the `block_arrow` actor; `+0xAC/+0xB0/+0xB4` is the position and
///   `+0x100/+0x102/+0x104` the rotation pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80064AF0` over the position/rotation pair, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, applies the three rotation components with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and rebinds the model at `+0x6C0`
/// with its colour at `+0xDC`.
///
/// # Safety
/// `this` must be a live actor with an initialised model at `+0x6C0`.
///
/// # Confidence
/// medium - every call and stack object is literal; the roles of the three
/// rotation components follow the slot order of the three `0x8016Exx` setters.
pub unsafe fn update_block_arrow_matrix_8064a5f0(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 snaps the position to the stage floor.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut component = crate::platform::GuestLocal::new( [rotation[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, component.as_mut_ptr() as u32);
    component[0] = rotation[0];
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, component.as_mut_ptr() as u32);
    component[0] = rotation[2];
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, component.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, this + DaAutoScroolSwich::OFFSET_UNK_6C0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaAutoScroolSwich::OFFSET_UNK_6C0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaAutoScroolSwich::OFFSET_UNK_6C0, 0);
}

/// Destroys a resource owner, then releases it when the count is positive.
///
/// Same 22-instruction shape as [`b_gpolygon_destroy_owner`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8064b040` at `0x8064B040` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b040_FUN_8064b040.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn auto_scrool_swich_destroy_owner(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Resets the `+0x534` member and reports success.
///
/// # Original
/// - Ghidra: `FUN_8064a4f0` at `0x8064A4F0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a4f0_FUN_8064a4f0.c`
///
/// # Arguments
/// * `this` - object with the `+0x534` member.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x534)`.
///
/// # Safety
/// The member must be live.
///
/// # Confidence
/// high - one call, `li r3,1` and the frame restore are literal.
pub unsafe fn auto_scrool_swich_reset_member(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + DaAutoScroolSwich::OFFSET_UNK_534);
    1
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8064a210` at `0x8064A210` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a210_FUN_8064a210.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count carried in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn auto_scrool_swich_destructor_a(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8064a250` at `0x8064A250` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a250_FUN_8064a250.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count carried in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn auto_scrool_swich_destructor_a_2(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Allocates `0x780` bytes and constructs the `block_arrow` actor whose vtable
/// is `0x807E39AC`.
///
/// # Original
/// - Ghidra: `FUN_8064a150` at `0x8064A150` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064a150_FUN_8064a150.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x80094E80`, `0x8007F7A0`, `0x80069020`, `0x80169CD0`, `0x8016A5E0`;
/// writes `+0x60`, `+0x698`, `+0x69C`, `+0x6BC`, `+0x700`, `+0x704..+0x70C` and
/// `+0x72C`.
///
/// # Safety
/// The allocator and the main.dol/NW4R constructors must be initialised.
///
/// # Confidence
/// high - the `0x780` allocation, the two-stage vtable install
/// (`0x80301EA8` then `0x807E39AC`) and every store are literal; the class is
/// `// inferred:` from the adjacent `block_arrow` loader `load_block_arrow_model_8064a6d0`, which
/// binds `+0x6A0`/`+0x6BC`/`+0x6C0`/`+0x698` and loads `0x807E3988`.
pub unsafe fn da_auto_scrool_swich_c_class_init() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0x780) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DEn::OFFSET_VPTR, 0x8030_1EA8);
        abi_call1!(0x8007_F7A0, object + DaAutoScroolSwich::OFFSET_UNK_534);
        platform::write_u32(object + DEn::OFFSET_VPTR, crate::platform::rel(0x807E_39AC));
        DaAutoScroolSwich::at(object as usize).set_unk_698(crate::platform::rel(0x807E_3C98));
        // observed: `+0x69C` is a self-pointer handed to `0x8016A000` later.
        DaAutoScroolSwich::at(object as usize).set_unk_69c(object as u32);
        abi_call1!(0x8006_9020, object + DaAutoScroolSwich::OFFSET_UNK_6A0);
        DaAutoScroolSwich::at(object as usize).set_unk_6bc(0);
        abi_call1!(0x8016_9CD0, object + DaAutoScroolSwich::OFFSET_UNK_6C0);
        DaAutoScroolSwich::at(object as usize).set_unk_700(0);
        DaAutoScroolSwich::at(object as usize).set_unk_704(0x8032_95D8);
        DaAutoScroolSwich::at(object as usize).set_unk_708(0);
        DaAutoScroolSwich::at(object as usize).set_unk_70c(0);
        abi_call1!(0x8016_A5E0, object + DaAutoScroolSwich::OFFSET_UNK_710);
        DaAutoScroolSwich::at(object as usize).set_unk_704(0x8032_9548);
        DaAutoScroolSwich::at(object as usize).set_unk_72c(0);
    }
    object
}

/// Claims the shared `[0x80429D40] + 0x20` slot for this object when it is free
/// or still held by an idle owner.
///
/// The slot word is read through the holder. Zero means free. A match against
/// this object is accepted only while its `+0x764` gate is clear. Any other
/// owner is resolved through `0x80162D00`; a live result whose `+0x764` gate is
/// set refuses the claim and returns `false` without touching the slot.
///
/// # Original
/// - Ghidra: `FUN_8064a820` at `0x8064A820` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064a820_FUN_8064a820.c`
///
/// # Arguments
/// * `this` - the claiming object; gate word `+0x764`.
///
/// # Returns
/// `true` when the slot holds (or was given) this object, `false` when another
/// busy owner keeps it.
///
/// # Side effects
/// Writes `[0x80429D40] + 0x20` when the claim succeeds.
///
/// # Safety
/// `0x80429D40` must hold a live object and `this` must be readable at `+0x764`.
///
/// # Confidence
/// high - Ghidra's `param_1[0x1d9]` is the raw `lwz 0x764(r3)`, the three-way
/// split is the `cmpi`/`cmp`/`bc 12,2` chain at `0x8064a844..0x8064a860`, and
/// the early `li r3,0` exit is the only `return false`.
pub unsafe fn auto_scrool_swich_claim_shared_slot(this: usize) -> bool {
    let holder = platform::read_u32(0x8042_9D40) as usize;
    let current = SSceneColliderS::at(holder as usize).unk_20() as usize;

    // The slot holds this actor's first word, not its address (0x8064A854).
    let id = platform::read_u32(this) as usize;

    let mut claim = false;
    if current == 0 {
        claim = true;
    } else if current == id {
        if DaAutoScroolSwich::at(this).unk_764() == 0 {
            claim = true;
        }
    } else {
        let other = abi_call1!(0x8016_2D00, current as u32) as usize;
        if other != 0 && DActorStageFieldsS::at(other).unk_764() != 0 {
            return false;
        }
        claim = true;
    }

    if claim {
        // observed: 0x8064A8A8 and 0x8064A8AC load both words again, after the call.
        let holder = platform::read_u32(0x8042_9D40) as usize;
        let id = platform::read_u32(this);
        SSceneColliderS::at(holder as usize).set_unk_20(id as u32);
    }
    claim
}

/// Runs the two-phase halfword rotation used by a rotating prop.
///
/// While `+0x768` is non-zero and `+0x76C` is zero, adds `0x400` to the
/// `+0x75C` angle and `+/-0x400` to `+0x758` (minus when `+0x77C == 1`). Once
/// `+0x75C >= 0x4000` it latches `+0x76C = 1`, copies `+0x75A` into `+0x758`
/// and clears `+0x774`/`+0x770`. In the second phase, after `+0x770` clears it
/// bumps `+0x774`; on the first bump it applies one final `+/-0x400` and sets
/// `+0x770 = 4`, otherwise it restores `+0x758` from `+0x75A` and clears
/// `+0x768`.
///
/// # Original
/// - Ghidra: `FUN_8064a9e0` at `0x8064A9E0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064a9e0_FUN_8064a9e0.c`
///
/// # Arguments
/// * `this` - rotating prop; enable `+0x768`, phase `+0x76C`, direction
///   `+0x77C`, angles `+0x758`/`+0x75C`, saved angle `+0x75A`, and counters
///   `+0x770`/`+0x774`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates the three halfwords and the three counters listed above.
///
/// # Safety
/// `this` must be live; every listed field must be readable and writable.
///
/// # Confidence
/// high - the `lha`/`addi +/-0x400`/`sth` triples, the `cmpi 0x4000` bound,
/// the `cmpi 1` direction tests, and the `+4` second-phase counter are literal.
/// The halfwords are signed on load and truncated on store, so the arithmetic
/// is modelled as `i16` with a wrapping `u16` store.
pub unsafe fn auto_scrool_swich_rotate_two_phase(this: usize) {
    let auto_scrool_swich = DaAutoScroolSwich::at(this);
    if auto_scrool_swich.unk_768() == 0 {
        return;
    }
    if auto_scrool_swich.unk_76c() == 0 {
        let angle = auto_scrool_swich.unk_75c() as i16 as i32 + 0x400;
        auto_scrool_swich.set_unk_75c(angle as u16);
        let delta = if auto_scrool_swich.unk_77c() == 1 {
            -0x400
        } else {
            0x400
        };
        let tilt = auto_scrool_swich.unk_758() as i16 as i32 + delta;
        auto_scrool_swich.set_unk_758(tilt as u16);
        if (auto_scrool_swich.unk_75c() as i16) < 0x4000 {
            return;
        }
        auto_scrool_swich.set_unk_76c(1);
        auto_scrool_swich.set_unk_758(auto_scrool_swich.unk_75a());
        auto_scrool_swich.set_unk_774(0);
        auto_scrool_swich.set_unk_770(0);
        return;
    }
    if auto_scrool_swich.unk_770() != 0 {
        return;
    }
    let step = crate::game::layouts::RecAutoScroolSwichRotateTwoPhaseThis::at(this as usize).unk_774() + 1;
    auto_scrool_swich.set_unk_774(step as u32);
    if step == 1 {
        let delta = if auto_scrool_swich.unk_77c() == 1 {
            0x400
        } else {
            -0x400
        };
        let tilt = auto_scrool_swich.unk_758() as i16 as i32 + delta;
        auto_scrool_swich.set_unk_758(tilt as u16);
        auto_scrool_swich.set_unk_770(4);
        return;
    }
    auto_scrool_swich.set_unk_758(auto_scrool_swich.unk_75a());
    auto_scrool_swich.set_unk_768(0);
}

/// Resets the lift/cart motion state and re-enters the action descriptor.
///
/// # Original
/// - Ghidra: `FUN_8064aac0` at `0x8064AAC0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8064aac0_FUN_8064aac0.c`
/// - Raw words: `lfs 0x630` -> `stfs 0xB0`; `lfs f1,0x18(r31)` with
///   `r31 = 0x807C8558` (so `0x807C8570 = 1.0`) -> `0xDC/0xE0/0xE4`;
///   `bl 0x80166EF0(this+0x704, 0)`; six zero words; `lwz -0x62230(0x8043)` +
///   `addis 9` (`+0x90000`) + `stb 0xC4`; `cmpi 1` gate on `+0x778`;
///   `lwz 0x77C` selecting `0x807C858C` / `0x807C8590`; `sth 0x75A` from
///   `0x807C8568`; `lwz r12,0x60` + `0xd4`.
///
/// # Arguments
/// * `this` - actor; current motion word `+0x630`, animation state bytes at
///   `+0x348`, mode words `+0x778`/`+0x77C` and the object vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0x630` into `+0xB0`, writes `1.0` into `+0xDC/+0xE0/+0xE4`,
/// clears `+0x704`'s sub-object, `+0x740/+0x744/+0x748` and
/// `+0x574/+0x578/+0x57C`, bumps a global counter byte at
/// `[[0x80429DD0] + 0x900C4]`, and in mode `1` remaps `+0x348` through one of
/// two byte tables and writes `+0x768`, `+0x76C`, `+0x75A`, `+0x75C`. Finally
/// dispatches `0x80827FD0` through the `+0x60` vtable slot `+0xD4`.
///
/// # Safety
/// `this` must be live, the global at `0x80429DD0` must be a valid pointer and
/// the `+0x60` vtable must have a valid `+0xD4` entry.
///
/// # Confidence
/// high - every constant was read out of the REL (`+0x807C8570 = 1.0`,
/// `+0x807C858C = {3,2,0,1}`, `+0x807C8590 = {2,3,1,0}`,
/// `+0x807C8568 = {49152,16384,32768,0,...}`) and the `addis 9` relocation of
/// the global byte is literal.
pub unsafe fn auto_scrool_swich_reset_motion_state(this: usize) {
    let auto_scrool_swich = DaAutoScroolSwich::at(this);
    let actor = DActor::at(this);
    let base_actor = DBaseActor::at(this);
    base_actor.pos().set_y(auto_scrool_swich.unk_630());
    let one = platform::read_f32(crate::platform::rel(0x807C_8570));
    base_actor.scale().set_x(one);
    base_actor.scale().set_y(one);
    base_actor.scale().set_z(one);
    crate::platform::guest_fn!(0x8016_6EF0usize, fn(u32, u32, f32))((this + DaAutoScroolSwich::OFFSET_UNK_704) as u32, 0, one);
    auto_scrool_swich.set_unk_740(0);
    auto_scrool_swich.set_unk_744(0);
    auto_scrool_swich.set_unk_748(0);
    auto_scrool_swich.set_unk_574(0);
    auto_scrool_swich.set_unk_578(0);
    auto_scrool_swich.set_unk_57c(0);

    let global = platform::read_u32(0x8042_9DD0) as usize;
    DBg::at(global as usize).set_auto_scroll_axis_mask(actor.facing().wrapping_add(3));

    if crate::game::layouts::RecAutoScroolSwichResetMotionStateThis::at(this as usize).unk_778() == 1 {
        auto_scrool_swich.set_unk_768(1);
        let index = actor.facing() as usize;
        let mapped = if crate::game::layouts::RecAutoScroolSwichResetMotionStateThis::at(this as usize).unk_77c() == 0 {
            crate::game::layouts::RecAutoScroolSwichResetMotionStateBlock::at(crate::platform::rel(0x807C_858C)).unk_0(index)
        } else {
            crate::game::layouts::RecAutoScroolSwichResetMotionStateBlock::at(crate::platform::rel(0x807C_8590)).unk_0(index)
        };
        actor.set_facing(mapped);
        auto_scrool_swich.set_unk_76c(0);
        auto_scrool_swich.set_unk_75a(crate::game::layouts::RecAutoScroolSwichResetMotionStateBlock::at(crate::platform::rel(0x807C_8568)).unk_0_u16(mapped as usize));
        auto_scrool_swich.set_unk_75c(0);
    }

    let action = ptr_at(ptr_at(this + DEn::OFFSET_VPTR) + vslot::D_ACTOR_HAND_OFF_TO_MEMBER);
    abi_call2!(action, this, crate::platform::rel(0x8082_7FD0u32));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064b160` at `0x8064B160` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b160_FUN_8064b160.c`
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
/// - Ghidra: `FUN_8064b160` at `0x8064B160` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b160_FUN_8064b160.c`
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
pub unsafe fn call_interface_slot_18_8064b160(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064b190` at `0x8064B190` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b190_FUN_8064b190.c`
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
/// - Ghidra: `FUN_8064b190` at `0x8064B190` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b190_FUN_8064b190.c`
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
pub unsafe fn call_interface_slot_24_8064b190(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
