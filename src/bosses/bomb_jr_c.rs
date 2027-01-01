//! `daBombJrC_c`: 31 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80659260Object};
use crate::game::layouts::{FBase};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaBombJrC};
use crate::game::bases::*;


/// Loads the `koopa_clown_bomb` model and its launch animation.
///
/// # Original
/// `FUN_806574D0`, `0x806574D0`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806574d0_FUN_806574d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_koopa_clown_bomb_807e60cc` from the BRRES path starting at
/// `0x807E60B0`, starts animation `0x12B`, and writes `+0x540` and the model
/// `+0x584`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn load_koopa_clown_bomb_model_806574d0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBombJrC::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // observed: the C prints `s_em_g3d_koopa_clown_bomb_brres_807e60ad + 3`,
    // so the final BRRES path starts at 0x807E60B0.
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_60CCu32),
        crate::platform::rel(0x807E_60B0u32)
    );
    DaBombJrC::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaBombJrC::OFFSET_RES_FILE, crate::platform::rel(0x807E_60CCu32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 5]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + DaBombJrC::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaBombJrC::OFFSET_ALLOCATOR,
        0x12B,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaBombJrC::OFFSET_MODEL);

    let clip = abi_call2!(0x8023_A0B0, actor + DaBombJrC::OFFSET_RES_FILE, crate::platform::rel(0x807E_60E0u32));
    let mut animation = crate::platform::GuestLocal::new( [model; 1]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip; 1]);
    abi_call5!(
        0x8016_50D0,
        actor + DaBombJrC::OFFSET_CHR_ANIM,
        animation.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        actor + DaBombJrC::OFFSET_ALLOCATOR,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaBombJrC::OFFSET_ALLOCATOR);
}

/// Builds the three-word header of a small object in place.
///
/// # Original
/// - Ghidra: `FUN_80657150` at `0x80657150` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657150_FUN_80657150.c`
///
/// # Arguments
/// * `object` - storage for the header and the `+0xC` member.
///
/// # Returns
/// `object`, as the C returns its own first argument.
///
/// # Side effects
/// Writes the vtable `0x807E63E8` at `+0x00`, zeros `+0x04`/`+0x08` and calls
/// `0x800E8320` on `+0x0C`.
///
/// # Safety
/// `object` must be writable for at least `0x10` bytes.
///
/// # Confidence
/// high - the vtable, the two zeros, the member call and the returned pointer
/// are literal.
pub unsafe fn init_object_header_80657150(object: usize) -> usize {
    platform::write_u32(object, crate::platform::rel(0x807E_63E8));
    platform::write_u32(object + 4, 0);
    platform::write_u32(object + 8, 0);
    abi_call1!(0x800E_8320, object + 0xC);
    object
}

/// Constructs the `0x7B0`-byte object in place: base constructor, class vtable,
/// five sub-objects, three inline arrays and the trailing scalar block.
///
/// # Original
/// - Ghidra: `FUN_80656f60` at `0x80656F60` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656f60_FUN_80656f60.c`
///
/// # Arguments
/// * `object` - zeroed storage of at least `0x7B0` bytes.
///
/// # Returns
/// `object`, matching the C's `return param_1`.
///
/// # Side effects
/// Writes the class vtable `0x807E6144` at `+0x60`, constructs the interface at
/// `+0x524`, the model holder at `+0x544`, the animation block at `+0x584` and
/// the transform at `+0x684`, and builds the two inline arrays at `+0x634` and
/// the `0x18`-byte list at `+0x618..+0x630`. The class name is `// unknown:`.
///
/// # Safety
/// `object` must be writable for `0x7B0` bytes; the constructors and the array
/// builder `0x802DC9A0` must be callable.
///
/// # Confidence
/// medium - every store, offset and array argument is literal; Ghidra drops the
/// `this` argument of `0x80094E80` and of `0x802D7AA0`, and the class identity
/// stays `// unknown:`.
pub unsafe fn da_bomb_jr_c_da_bomb_jr_c_c(object: usize) -> usize {
    // observed: `func_0x80094e80()` prints no argument; the sibling
    // constructors pass the new object in `r3`.
    abi_call1!(0x8009_4E80, object);
    platform::write_u32(object + DActor::OFFSET_VPTR, crate::platform::rel(0x807E_6144));
    abi_call1!(0x8006_9020, object + DaBombJrC::OFFSET_ALLOCATOR);
    DaBombJrC::at(object).set_res_file(0);
    abi_call1!(0x8016_9CD0, object + DaBombJrC::OFFSET_MODEL);
    abi_call1!(0x8016_8D10, object + DaBombJrC::OFFSET_CHR_ANIM);
    platform::write_u32(object + DaBombJrC::OFFSET_CHR_ANIM, crate::platform::rel(0x807E_3E98));

    // observed: the +0x618 block publishes its own vtable and two pointers to
    // the +0x624 / +0x618 heads, exactly as the C stores them.
    DaBombJrC::at(object).set_unk_624(0x8035_0068);
    DaBombJrC::at(object).set_unk_620((object + DaBombJrC::OFFSET_UNK_624) as u32);
    DaBombJrC::at(object).set_unk_61c(0);
    DaBombJrC::at(object).set_unk_628((object + DaBombJrC::OFFSET_UNK_618) as u32);
    DaBombJrC::at(object).set_unk_62c(0);
    DaBombJrC::at(object).set_unk_630(0);
    DaBombJrC::at(object).set_unk_618(crate::platform::rel(0x807E_63F4));

    // unknown: 0x802DC9A0 builds the inline array at +0x634 from the element
    // constructor 0x80657150, the element destructor release_object_806571a0, a 0x18 stride
    // and two elements.
    abi_call5!(
        0x802D_C9A0,
        object + DaBombJrC::OFFSET_UNK_634,
        crate::platform::rel(0x8065_7150u32),
        crate::platform::rel(0x8065_71A0u32),
        0x18,
        2
    );

    abi_call1!(0x800E_8130, object + DaBombJrC::OFFSET_UNK_664);
    // observed: `func_0x802d7aa0((undefined4 *)(param_1 + 0x684))` keeps its
    // pointer argument.
    abi_call1!(0x802D_7AA0, object + DaBombJrC::OFFSET_UNK_684);
    DaBombJrC::at(object).set_unk_798(0);
    DaBombJrC::at(object).set_unk_79c(0);
    DaBombJrC::at(object).set_unk_7a0(0);
    DaBombJrC::at(object).set_unk_7a1(0);
    DaBombJrC::at(object).set_unk_7a4(0);
    DaBombJrC::at(object).set_unk_7a8(0);
    platform::write_u32(object + DaBombJrC::OFFSET_UNK_684, 0x8031_0ED8);
    object
}

/// Releases one object through `0x802BE7C0`, the sibling of the
/// `0x8015F800` destructor used by the rest of the family.
///
/// # Original
/// - Ghidra: `FUN_806571a0` at `0x806571A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806571a0_FUN_806571a0.c`
///
/// # Arguments
/// * `object` - inline-array element; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// `0x802BE7C0(object, 0)` and, when `free > 0`, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live element built by `0x80657150`.
///
/// # Confidence
/// high - the comma expression, the guard and both calls are literal.
pub unsafe fn release_object_806571a0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x802B_E7C0, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Publishes the `0x80329958` vtable, runs the interface teardown and frees the
/// storage.
///
/// # Original
/// - Ghidra: `FUN_80657200` at `0x80657200` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657200_FUN_80657200.c`
///
/// # Arguments
/// * `object` - inline-array element; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Writes the vtable at `+0`, calls `0x8016D4B0`, calls `0x802D7B20(object, 0)`
/// and optionally `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live element whose vtable can be replaced.
///
/// # Confidence
/// medium - the stores and calls are literal; the second null test is always
/// true as emitted, and the identity of `0x8016D4B0` is `// unknown:`.
pub unsafe fn teardown_object_vtable_80657200(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::write_u32(object, 0x8032_9958);
        // observed: `func_0x8016d4b0()` prints no argument; the object is the
        // only receiver in scope.
        abi_call1!(0x8016_D4B0, object);
        // observed: the repeated null test is always true after the guard above;
        // it is kept because the compiler emitted it.
        if object != 0 {
            abi_call2!(0x802D_7B20, object, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Dispatches class slot `+0xD4` with the named descriptor `0x80828AA0`.
///
/// # Original
/// - Ghidra: `FUN_80657390` at `0x80657390` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657390_FUN_80657390.c`
///
/// # Arguments
/// * `actor` - live actor; the class vtable pointer is at `+0x60`.
///
/// # Returns
/// Nothing; the callee's result is discarded.
///
/// # Side effects
/// One virtual call `vtable[+0xD4](actor, 0x80828AA0)`.
///
/// # Safety
/// `actor` must be live and `+0x60` must hold a vtable with a function at
/// `+0xD4`.
///
/// # Confidence
/// medium - the slot, the argument address and the receiver are literal; the
/// descriptor's contents and the slot's role are `// unknown:`.
pub unsafe fn dispatch_actor_slot_d4_80657390(actor: usize) {
    abi_call2!(
        actor_method(actor, 0xD4),
        actor,
        crate::platform::rel(0x8082_8AA0u32)
    );
}

/// Reports whether the actor's interface knows the `0x80828AA0` or
/// `0x80828ADC` descriptor while its `+0x5F8` byte is still zero.
///
/// # Original
/// - Ghidra: `FUN_806573b0` at `0x806573B0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806573b0_FUN_806573b0.c`
///
/// # Arguments
/// * `actor` - live actor; interface at `+0x394`, byte `+0x5F8`.
///
/// # Returns
/// `1` when either name query succeeds and `+0x5F8` is zero, else `0`.
///
/// # Side effects
/// Two or three virtual calls; no writes.
///
/// # Safety
/// `actor` must be live and the `+0x394` interface must answer slots `+0x28`
/// and `+0x14`.
///
/// # Confidence
/// medium - the two query strings and the byte test are literal; the returned
/// interface object and the meaning of `+0x5F8` are `// unknown:`.
pub unsafe fn check_in_either_state_806573b0(actor: usize) -> u32 {
    let mut found = true;
    let interface = vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    if vmethod1(interface, 0x14, crate::platform::rel(0x8082_8AA0)) == 0 {
        // observed: the C re-fetches the interface pointer for the second query.
        let interface = vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
        if vmethod1(interface, 0x14, crate::platform::rel(0x8082_8ADC)) == 0 {
            found = false;
        }
    }

    if found && DaBombJrC::at(actor).unk_5f8() == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Wave 157: `0x8065` planner bucket (0x806566F0..0x806587B0)
// ---------------------------------------------------------------------------
//
// The eight bodies below are one class: the `Wm_jr_bomb` actor that pages
// `0x80657B30` emits `Wm_jr_bombfuse`, `0x80657BB0` emits `Wm_en_landsmoke`,
// `0x806587B0` emits the three `Wm_jr_bomb`/`Wm_ob_cmnbox*` effects, and
// `0x80658280`/`0x806584B0`/`0x80657EA0` are its per-frame halves. Sound ids
// `0x5BD`/`0x5BE`/`0x5BF`/`0x5C2` all go through `0x80198C30`; the fuse and the
// left/right wall bounce are driven by the `+0x680`/`+0x67C` bounds.

/// Returns the bomb's fuse radius, `24.0 * scale`.
///
/// # Original
/// - Ghidra: `FUN_80657fe0` at `0x80657FE0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657fe0_FUN_80657fe0.c`
///
/// # Arguments
/// * `actor` - the actor; scale x at `+0xDC`.
///
/// # Returns
/// `24.0f * *(f32 *)(actor + 0xDC)` as `f32` (the export's `double` is the
/// unprototyped-callee guess).
///
/// # Side effects
/// None; the body only reads `+0xDC`.
///
/// # Safety
/// `actor + 0xDC` must be readable.
///
/// # Confidence
/// high - the single load, the constant `0x807C89B0` = `24.0f` and the
/// multiply are literal.
pub unsafe fn global_807c89b0_times_scale_x_80657fe0(actor: usize) -> f32 {
    platform::read_f32(crate::platform::rel(0x807C_89B0)) * DBaseActor::at(actor as usize).scale().x()
}

/// Emits the `Wm_en_landsmoke` puff one fuse radius below the actor.
///
/// # Original
/// - Ghidra: `FUN_80657bb0` at `0x80657BB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657bb0_FUN_80657bb0.c`
///
/// # Arguments
/// * `actor` - the actor; position `+0xAC..+0xB4`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8016C890` effect emit at `(x, y - radius, z)` with a null scale
/// vector.
///
/// # Safety
/// `actor` must be live and the effect manager must accept the emit.
///
/// # Confidence
/// high - the three stack words, the radius call and the string address
/// `0x807E6100` are literal.
pub unsafe fn emit_landsmoke_puff_80657bb0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = (DBaseActor::at(actor as usize).pos().y() - global_807c89b0_times_scale_x_80657fe0(actor)).to_bits();
    position[2] = DBaseActor::at(actor as usize).pos().z().to_bits();
    // observed: `0x807E6100` is "Wm_en_landsmoke".
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_6100u32),
        0,
        position.as_ptr() as u32,
        0,
        0
    );
}

/// Re-arms the bomb's `+0x544` part and emits `Wm_jr_bombfuse` through `+0x684`.
///
/// # Original
/// - Ghidra: `FUN_80657b30` at `0x80657B30` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657b30_FUN_80657b30.c`
///
/// # Arguments
/// * `actor` - the actor; class vtable `+0x60`, part `+0x544`, fuse holder
///   `+0x684`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One class-vtable slot `+0x298`, the `+0x544` part re-arm through
/// `0x8016A1A0`/`0x80168230`, and one `Wm_jr_bombfuse` emit.
///
/// # Safety
/// `+0x60` and `+0x684` must expose live vtables and `+0x544` must be a bound
/// part.
///
/// # Confidence
/// medium - every store and the string are literal; the export prints the
/// `+0x298` slot with no arguments, so `this = actor` is inferred from the
/// surrounding calls.
pub unsafe fn restart_bomb_fuse_effect_80657b30(actor: usize) {
    abi_call1!(
        actor_method(actor, 0x298),
        actor as u32
    );
    abi_call2!(0x8016_A1A0, actor + DaBombJrC::OFFSET_MODEL, 0);
    let sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    // unknown: 0x80168230 samples the part into a 20-byte stack record.
    abi_call3!(
        0x8016_8230,
        actor + DaBombJrC::OFFSET_MODEL,
        1,
        sample.as_mut_ptr() as u32
    );
    // observed: `0x807E60EC` is "Wm_jr_bombfuse"; the element `+0xA0` slot
    // takes the name, zero, the sample, zero and the scale vector.
    vmethod5(
        actor + DaBombJrC::OFFSET_UNK_684,
        0xA0,
        crate::platform::rel(0x807E_60EC),
        0,
        sample.as_ptr() as u32,
        0,
        (actor + DBaseActor::OFFSET_SCALE) as u32,
    );
}

/// Bounces the bomb off the `+0x680`/`+0x67C` walls.
///
/// When the right bound plus one fuse radius is at or left of the actor the body
/// sounds `0x5BE`, moves `x` to the right bound and forces the x velocity
/// negative (`+0x348 = 1`). Otherwise it sounds `0x5BE`, moves `x` to the left
/// bound and forces the velocity positive (`+0x348 = 0`).
///
/// # Original
/// - Ghidra: `FUN_80657ea0` at `0x80657EA0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80657ea0_FUN_80657ea0.c`
///
/// # Arguments
/// * `actor` - the actor; position `+0xAC`, velocity x `+0xE8`, direction byte
///   `+0x348`, right bound `+0x67C`, left bound `+0x680`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `x`, the x velocity and `+0x348`, and emits sound `0x5BE` twice (once
/// per arm).
///
/// # Safety
/// `actor` must be live and the sound manager cell `0x80429D60` must be live.
///
/// # Confidence
/// high - both bounds, both velocity sign flips, both sound ids and the
/// direction byte are literal. The export prints the first `0x80657FE0` call
/// without arguments; `r3` still holds `actor` there.
pub unsafe fn bounce_bomb_off_walls_80657ea0(actor: usize) {
    let radius =
        platform::guest_fn!(crate::platform::rel(0x8065_7FE0usize), fn(usize) -> f32)(actor);
    // observed: 0.0f is `0x807C8988`.
    if !(DBaseActor::at(actor).pos().x() < DaBombJrC::at(actor).unk_680() + radius) {
        let radius =
            platform::guest_fn!(crate::platform::rel(0x8065_7FE0usize), fn(usize) -> f32)(actor);
        if DaBombJrC::at(actor).unk_67c() - radius < DBaseActor::at(actor as usize).pos().x() {
            let sound = platform::read_u32(0x8042_9D60);
            let position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            abi_call2!(
                0x8006_A4B0,
                position.as_mut_ptr() as u32,
                actor + DBaseActor::OFFSET_POS
            );
            platform::call4(0x8019_8C30, sound, 0x5BE, position.as_ptr() as u32, 0);
            let radius = platform::guest_fn!(
                crate::platform::rel(0x8065_7FE0usize),
                fn(usize) -> f32
            )(actor);
            let velocity = DBaseActor::at(actor as usize).speed().x();
            let flip = !(velocity > platform::read_f32(crate::platform::rel(0x807C_8988)));
            DBaseActor::at(actor as usize)
                .pos()
                .set_x(DaBombJrC::at(actor).unk_67c() - radius);
            let velocity = if flip { -velocity } else { velocity };
            DActor::at(actor as usize).set_facing(1);
            DBaseActor::at(actor as usize).speed().set_x(-velocity);
        }
    } else {
        let sound = platform::read_u32(0x8042_9D60);
        let position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            actor + DBaseActor::OFFSET_POS
        );
        platform::call4(0x8019_8C30, sound, 0x5BE, position.as_ptr() as u32, 0);
        let radius =
            platform::guest_fn!(crate::platform::rel(0x8065_7FE0usize), fn(usize) -> f32)(actor);
        let velocity = DBaseActor::at(actor as usize).speed().x();
        let flip = !(velocity > platform::read_f32(crate::platform::rel(0x807C_8988)));
        DBaseActor::at(actor as usize)
            .pos()
            .set_x(DaBombJrC::at(actor).unk_680() + radius);
        let velocity = if flip { -velocity } else { velocity };
        DBaseActor::at(actor as usize).speed().set_x(velocity);
        DActor::at(actor as usize).set_facing(0);
    }
}

/// Runs one frame of the bomb: part step, fuse integration and contact handling.
///
/// Steps the `+0x544` part, subtracts `direction * +0x5F4` from the fuse word
/// `+0x104` (direction `+1` while the x velocity is positive, `-1` otherwise),
/// calls the two generic actor steps, re-arms the fuse, and when the `+0x1EC`
/// probe answers non-zero resets `+0xEC`, updates the `+0x348` direction from
/// `0x80096240`, emits `Wm_en_landsmoke` and pushes the two BSS state records.
///
/// # Original
/// - Ghidra: `FUN_80658280` at `0x80658280` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80658280_FUN_80658280.c`
///
/// # Arguments
/// * `actor` - the actor; class vtable `+0x60`, fuse `+0x104`, part `+0x544`,
///   timer `+0xEC`, velocity `+0xE8`, fuse step `+0x5F4`, direction `+0x348`,
///   pending byte `+0x5F9`, state word `+0x500`, probe `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The part step, the fuse decrement, two generic steps, one sound `0x5BD`, one
/// `Wm_en_landsmoke` emit and one or two class-vtable `+0xD4` dispatches.
///
/// # Safety
/// `actor` must be live; `+0x60`/`+0x544` must expose live vtables and
/// `0x80429D60` must be live.
///
/// # Confidence
/// high - the direction test, the fuse arithmetic, the probe, the sound id and
/// both descriptor addresses are literal.
pub unsafe fn da_bomb_jr_c_execute_state_fall(actor: usize) {
    vmethod0(actor + DaBombJrC::OFFSET_MODEL, 0x1C);

    // observed: -1.0f is `0x807C899C`, 1.0f `0x807C8998`, 0.0f `0x807C8988`.
    let direction = if platform::read_f32(crate::platform::rel(0x807C_8988))
        < DBaseActor::at(actor as usize).speed().x()
    {
        1.0f32
    } else {
        -1.0f32
    };
    // The export keeps `(longlong)(int)fVar1` but only the `(short)(int)` form
    // reaches the fuse word.
    let step = direction as i32 as i16;
    let fuse = ((DBaseActor::at(actor as usize).angle().z() as u16) as i16)
        .wrapping_sub((DaBombJrC::at(actor as usize).unk_5f4() as i16).wrapping_mul(step));
    DBaseActor::at(actor as usize)
        .angle()
        .set_z((fuse as u16) as i16);

    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);
    crate::platform::call1(crate::platform::rel(0x8065_7B30usize), actor as u32);

    if DEn::at(actor as usize).timer_0() == 0 {
        abi_call2!(
            actor_method(actor, 0xD4),
            actor as u32,
            crate::platform::rel(0x8082_8AA0u32)
        );
    }

    let contact = abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC);
    if contact != 0 {
        // observed: 0.0f is `0x807C895C`.
        DBaseActor::at(actor as usize)
            .speed()
            .set_y(platform::read_f32(crate::platform::rel(0x807C_895C)));
        if DaBombJrC::at(actor as usize).unk_5f9() != 0 {
            let hit = abi_call2!(0x8009_6240, actor, actor + DBaseActor::OFFSET_POS);
            DActor::at(actor as usize).set_facing((hit as u8) ^ 1);
            DaBombJrC::at(actor as usize).set_unk_5f9(0);
        }
        platform::in_frame(crate::platform::rel(0x8065_7BB0u32), || {
            emit_landsmoke_puff_80657bb0(actor)
        });
        let mut position = crate::platform::GuestLocal::new([0u32; 2]);
        let sound_object = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            actor + DBaseActor::OFFSET_POS
        );
        abi_call4!(
            0x8019_8C30,
            sound_object,
            0x5BD,
            position.as_ptr() as u32,
            0
        );
        abi_call2!(
            actor_method(actor, 0xD4),
            actor as u32,
            crate::platform::rel(0x8082_8A20u32)
        );
    }
}

/// Runs the sibling frame of the bomb with the `0x80199390` sound form.
///
/// Same shape as [`da_bomb_jr_c_execute_state_fall`] but stores `*actor` as the sound emitter, uses
/// sound id `0x5BF` through `0x80199390`, decrements the fuse by
/// `+0x5F4 * direction`, clamps the `+0xEC` timer to `0.0` when it falls below
/// zero, then re-arms the fuse and the `+0x7B` probe.
///
/// # Original
/// - Ghidra: `FUN_806584b0` at `0x806584B0` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806584b0_FUN_806584b0.c`
///
/// # Arguments
/// * `actor` - the actor; first word `+0x0` (sound emitter), class vtable
///   `+0x60`, fuse `+0x104`, timer `+0xEC`, velocity `+0xE8`, fuse step
///   `+0x5F4`/`+0x5F6`, part `+0x544`, probe `+0x1EC`, state word `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The part step, the `0x8015F4F0` part reset, two generic steps, sound `0x5BF`,
/// the fuse re-arm, the timer clamp and one `+0xD4` dispatch.
///
/// # Safety
/// `actor` must be live; `+0x60`/`+0x544` must expose live vtables and
/// `0x80429D60` must be live.
///
/// # Confidence
/// medium - every offset, call and constant is literal; the export spells the
/// receiver as a word array, so several offsets are `index * 4`.
pub unsafe fn da_bomb_jr_c_execute_state_roll_over(actor: usize) {
    vmethod0(actor + DaBombJrC::OFFSET_MODEL, 0x1C);

    // unknown: 0x8015F4F0 resets the `+0x5F4` part with the halfword at
    // `+0x5F6` and the mode 0x30.
    abi_call3!(
        0x8015_F4F0,
        actor + DaBombJrC::OFFSET_UNK_5F4,
        (DaBombJrC::at(actor as usize).unk_5f6() as i16) as i32 as u32,
        0x30
    );

    let direction = if platform::read_f32(crate::platform::rel(0x807C_8988))
        < DBaseActor::at(actor as usize).speed().x()
    {
        platform::read_f32(crate::platform::rel(0x807C_8998))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_899C))
    };
    let step = direction as i32 as i16;
    let fuse = ((DBaseActor::at(actor as usize).angle().z() as u16) as i16)
        .wrapping_sub((DaBombJrC::at(actor as usize).unk_5f4() as i16).wrapping_mul(step));
    DBaseActor::at(actor as usize)
        .angle()
        .set_z((fuse as u16) as i16);

    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8009_55F0, actor);

    let emitter = platform::read_u32(actor);
    let sound = platform::read_u32(0x8042_9D60);
    let position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        position.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_POS
    );
    // observed: the emitter is `*actor`; sound id 0x5BF.
    abi_call5!(
        0x8019_9390,
        sound,
        0x5BF,
        emitter,
        position.as_ptr() as u32,
        0
    );
    crate::platform::call1(crate::platform::rel(0x8065_7B30usize), actor as u32);

    let contact = abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC);
    if contact != 0
        && (DBaseActor::at(actor).speed().y() as f64) < read_f64(crate::platform::rel(0x807C_89C0))
    {
        DBaseActor::at(actor as usize)
            .speed()
            .set_y(platform::read_f32(crate::platform::rel(0x807C_8988)));
    }
    abi_call2!(0x8006_EF40, actor + DActor::OFFSET_BC, 0);
    crate::platform::call1(crate::platform::rel(0x8065_7EA0usize), actor as u32);

    if DEn::at(actor as usize).timer_0() == 0 {
        abi_call2!(
            actor_method(actor, 0xD4),
            actor as u32,
            crate::platform::rel(0x8082_8AA0u32)
        );
    }
}

/// Emits the three explosion effects and re-arms the bomb actor.
///
/// Emits `Wm_jr_bomb` and `Wm_ob_cmnboxsmoke` at the actor position with the
/// `+0xDC` scale, scales the three components by `0.8` and emits
/// `Wm_ob_cmnboxgrain`, then resets the effect/flags block `+0x164..+0x184`,
/// sounds `0x5C2`, stores the callback `0x80656EB0`, sets the `0x10` state word
/// and re-arms the `+0x544` part. The four-player loop at the end calls
/// `0x800D8B00` for every slot bit set in `0x80429CA8`.
///
/// # Original
/// - Ghidra: `FUN_806587b0` at `0x806587B0` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806587b0_FUN_806587b0.c`
///
/// # Arguments
/// * `actor` - the actor; position `+0xAC`, scale `+0xDC`, effect block
///   `+0x164..+0x184`, state word `+0x500`, part `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three effect emits, one sound `0x5C2`, the `+0x164..+0x184` block rewrite and
/// up to four `0x800D8B00` calls.
///
/// # Safety
/// `actor` must be live, the effect/sound managers must be initialised and the
/// `0x8016A0F0` call requires the `+0x544` part adapter.
///
/// # Confidence
/// high - all three strings, the `0.8` factor, the flag words, the callback
/// address and the four-slot loop are literal.
pub unsafe fn da_bomb_jr_c_initialize_state_explode(actor: usize) {
    // observed: 1.0f is `0x807C8964`, 0.8f `0x807C89C8`, 24.0f `0x807C89B0`
    // and 2.2f `0x807C894C`.
    let scale = DBaseActor::at(actor as usize).scale().x() * platform::read_f32(crate::platform::rel(0x807C_8964));
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = DBaseActor::at(actor as usize).pos().x().to_bits();
    position[1] = DBaseActor::at(actor as usize).pos().y().to_bits();
    position[2] = DBaseActor::at(actor as usize).pos().z().to_bits();
    let mut size = crate::platform::GuestLocal::new( [scale, scale, scale]);

    // observed: the three strings are "Wm_jr_bomb", "Wm_ob_cmnboxsmoke" and
    // "Wm_ob_cmnboxgrain" at `0x807E6110`/`0x807E611C`/`0x807E6130`.
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_6110u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        size.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_611Cu32),
        0,
        position.as_mut_ptr() as u32,
        0,
        size.as_mut_ptr() as u32
    );

    let shrink = platform::read_f32(crate::platform::rel(0x807C_89C8));
    size[0] *= shrink;
    size[1] *= shrink;
    size[2] *= shrink;
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_6130u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        size.as_mut_ptr() as u32
    );

    let mut sound_position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        sound_position.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_POS
    );
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x5C2,
        sound_position.as_ptr() as u32,
        0
    );

    // observed: `0x807C8988` read as a word is 0.
    let zero = platform::read_u32(crate::platform::rel(0x807C_8988));
    let reach = platform::read_f32(crate::platform::rel(0x807C_89B0)) * platform::read_f32(crate::platform::rel(0x807C_894C));
    DActor::at(actor as usize).cc().set_unk_1c(f32::from_bits(zero));
    DActor::at(actor as usize).cc().set_unk_20(f32::from_bits(zero));
    DActor::at(actor as usize).cc().set_unk_24(reach);
    DActor::at(actor as usize).cc().set_unk_28(reach);
    DActor::at(actor as usize).cc().set_unk_2d(0x14);
    DActor::at(actor as usize).cc().set_unk_30(DActor::at(actor as usize).cc().unk_30() | 0xCF);
    DActor::at(actor as usize).cc().set_unk_34(0);
    DActor::at(actor as usize).cc().set_unk_38(DActor::at(actor as usize).cc().unk_38() | 1);
    // observed: 0x80656EB0 is the class's per-frame callback.
    DActor::at(actor as usize).cc().set_unk_3c(crate::platform::rel(0x8065_6EB0));
    DEn::at(actor).set_timer_0(0x10);
    abi_call3!(0x8016_A0F0, actor + DaBombJrC::OFFSET_MODEL, 1, 1);

    // observed: `0x80429CA8` is the four-player present mask.
    for slot in 0..4u32 {
        if platform::read_u8(0x8042_9CA8) as u32 & (1 << slot) != 0 {
            abi_call6!(
                0x800D_8B00,
                platform::read_u32(0x8042_A008),
                (slot as i8) as i32 as u32,
                2,
                1,
                0,
                0
            );
        }
    }
}

/// Launches the bomb: positional sound `0x5C1` plus a `7.5` vertical velocity.
///
/// # Original
/// - Ghidra: `FUN_80658610` at `0x80658610` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80658610_FUN_80658610.c`
///
/// # Arguments
/// * `actor` - the `Wm_jr_bomb` actor; position `+0xAC`, velocity y `+0xEC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position triple through `0x8006A4B0`, queues sound `0x5C1`
/// through `0x80198C30` on `[0x80429D60]`, then stores `7.5` at `+0xEC`.
///
/// # Safety
/// The actor and the sound manager cell must be live; the 16-byte stack
/// buffer matches the frame's `auStack_18[16]`.
///
/// # Confidence
/// high - the sound call shape, the id `0x5C1`, the `stfs` target `+0xEC` and
/// the constant `0x807C8954` = `7.5` are literal. `// inferred:` `+0xEC` is the
/// vertical velocity, the same triple `+0xE8`/`+0xEC`/`+0xF0` used by
/// [`bounce_bomb_off_walls_80657ea0`].
pub unsafe fn da_bomb_jr_c_initialize_state_rise(actor: usize) {
    let sound = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x5C1,
        position.as_ptr() as u32,
        0
    );
    DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_8954)));
}

/// Binds the `launch_bomb` clip and resets the actor's velocity stores.
///
/// Looks the clip `0x807E60E0` up on the `+0x540` model, hands the one-element
/// handle array to `0x801651F0(this + 0x584, this + 0x544, ...)`, sets the
/// `0x80169F80` speed from `0x807C8988` (`0.0`) and the `0x801680E0` rate from
/// `0x807C8998` (`1.0`). Then `+0xE8`, `+0xEC`, `+0xF0` become `0.0`, `+0x114`
/// becomes `-0.15` (`0x807C8928`), `+0x5F4` is cleared and `+0x500` set to `800`.
///
/// # Original
/// - Ghidra: `FUN_80658080` at `0x80658080` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80658080_FUN_80658080.c`
///
/// # Arguments
/// * `this` - the actor; model `+0x540`, animation `+0x544`, animation slot
///   `+0x584`, velocity `+0xE8..+0xF0`, `+0x114`, `+0x5F4`, `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls (`0x8023A0B0`, `0x801651F0`, `0x80169F80`, `0x801680E0`) and six
/// stores.
///
/// # Safety
/// `this` must be live and `+0x540` must already hold the loaded model.
///
/// # Confidence
/// high - byte-for-byte the same call sequence as `load_koopa_clown_bomb_model_806574d0`'s clip block
/// (`abi_call2!(0x8023A0B0, actor + 0x540, ...)` + `0x801651F0` +
/// `0x80169F80` + `0x801680E0`), the clip string is the exported
/// `s_launch_bomb_807e60e0`, and `0x807C8988 = 0.0`, `0x807C8998 = 1.0`,
/// `0x807C8928 = 0.15` were read out of the image (`fneg` for `+0x114`).
pub unsafe fn da_bomb_jr_c_initialize_state_appear(this: usize) {
    let clip = abi_call2!(0x8023_A0B0, this + DaBombJrC::OFFSET_RES_FILE, crate::platform::rel(0x807E_60E0u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + DaBombJrC::OFFSET_CHR_ANIM,
        this + DaBombJrC::OFFSET_MODEL,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8988)), // 0.0
        (this + DaBombJrC::OFFSET_MODEL) as u32,
        (this + DaBombJrC::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_8998)), // 1.0
        (this + DaBombJrC::OFFSET_CHR_ANIM) as u32,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807C_8988)); // 0.0
    DBaseActor::at(this as usize).speed().set_x(zero);
    DBaseActor::at(this as usize).speed().set_y(zero);
    DBaseActor::at(this as usize).speed().set_z(zero);
    DBaseActor::at(this as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_8928))); // -0.15
    DaBombJrC::at(this as usize).set_unk_5f4(0);
    DEn::at(this as usize).set_timer_0(800);
}

/// Re-arms the fuse: derives the fuse step from the actor radius and stores the
/// x velocity from the direction byte.
///
/// # Original
/// - Ghidra: `FUN_806583e0` at `0x806583E0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806583e0_FUN_806583e0.c`
///
/// # Arguments
/// * `this` - fuse actor; direction byte `+0x348`, x velocity `+0xE8`, fuse step
///   `+0x5F6`, scale `+0xDC` (read by [`global_807c89b0_times_scale_x_80657fe0`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the x velocity `+0xE8` and the halfword fuse step `+0x5F6`.
///
/// # Safety
/// `this` must be a live actor and the signed-byte table at `0x8042C1A0` must be
/// readable.
///
/// # Confidence
/// high - the radius chain (`2.0 * (32768.0 * (0.7 / (pi * (2.0 * radius)))) *
/// 1.5`), the `fctiwz`/`sth` ladder into `+0x5F6` and the table-driven velocity
/// are literal. The `(double)CONCAT44(0x43300000, x ^ 0x80000000)` block minus
/// `0x807C89A0` (`2^52 + 2^31`) is the compiler's signed-byte-to-double
/// conversion, so `+0xE8` is `table[+0x348] as f32 * 0.7`.
pub unsafe fn da_bomb_jr_c_initialize_state_roll_over(this: usize) {
    let radius = global_807c89b0_times_scale_x_80657fe0(this);

    // observed: 0x807C8978 = 2.0, 0x807C89B8 = 32768.0, 0x807C8930 = 0.7,
    // 0x807C89B4 = pi, 0x807C8938 = 1.5.
    let two = platform::read_f32(crate::platform::rel(0x807C_8978));
    let turn = two
        * (platform::read_f32(crate::platform::rel(0x807C_89B8))
            * (platform::read_f32(crate::platform::rel(0x807C_8930))
                / (platform::read_f32(crate::platform::rel(0x807C_89B4)) * (two * radius))));
    let step = turn * platform::read_f32(crate::platform::rel(0x807C_8938));

    let index = DActor::at(this as usize).facing() as usize;
    let facing = platform::read_u8(0x8042_C1A0 + index) as i8;

    DBaseActor::at(this as usize).speed().set_x(facing as f32 * platform::read_f32(crate::platform::rel(0x807C_8930)));
    DaBombJrC::at(this as usize).set_unk_5f6((step as i32 as i16) as u16);
}

/// Runs the model's `+0x298` slot and retires the 14 deferred bytes on state 2.
///
/// The copy is a straight shift: `+0x5FA..+0x607` are moved to
/// `+0x608..+0x615` and the source bytes cleared. The mode is then forwarded to
/// the shared state-change routine `0x80095480`.
///
/// # Original
/// - Ghidra: `FUN_80657c10` at `0x80657C10` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80657c10_FUN_80657c10.c`
///
/// # Arguments
/// * `this` - live actor; source bytes `+0x5FA..+0x607`, destination
///   `+0x608..+0x615`, vtable `+0x60`.
/// * `mode` - state id; `2` triggers the copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x60` slot `+0x298` and `0x80095480(this, mode)`, and rewrites
/// the 28 bytes above on state `2`.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x60` vtable.
///
/// # Confidence
/// high - the `cmpwi` on `2`, the 14 byte pairs and the tail call are literal.
pub unsafe fn da_bomb_jr_c_post_execute(this: usize, mode: i32) {
    if mode == 2 {
        actor_method0(this, 0x298);
        for offset in 0..14usize {
            platform::write_u8(
                this + DaBombJrC::OFFSET_UNK_608 + offset,
                platform::read_u8(this + DaBombJrC::OFFSET_UNK_5FA + offset),
            );
            platform::write_u8(this + DaBombJrC::OFFSET_UNK_5FA + offset, 0);
        }
    }
    abi_call2!(0x8009_5480, this, mode);
}

/// Updates the model and trips when the player is inside the contact bubble.
///
/// Runs the `+0x544` model tick (`+0x1C` slot), the shared `0x8006CDE0` and
/// `0x800955F0` steps, and [`restart_bomb_fuse_effect_80657b30`], then measures the 3D distance to
/// the player returned by `0x80162590`. When that distance exceeds `1.5` times
/// the actor's own radius ([`global_807c89b0_times_scale_x_80657fe0`]) plus the player's `+0x314` query,
/// the `+0xD4` slot fires with the `0x808289E0` argument.
///
/// # Original
/// - Ghidra: `FUN_80658140` at `0x80658140` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80658140_FUN_80658140.c`
///
/// # Arguments
/// * `this` - live actor; model `+0x544`, position `+0xAC..+0xB4`, vtable
///   `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CDE0`, `0x800955F0`, `0x80657B30`, `0x80162590`,
/// `0x801C14C0`, `0x80657FE0` and possibly the `+0xD4` slot.
///
/// # Safety
/// `this` must be live and `0x80162590` must return a live player object.
///
/// # Confidence
/// high - the delta triples, the `fabs`-free vector probe `0x801C14C0`, the
/// `1.5` constant at `0x807C8980` and the `fadds`/`fmuls`/`fcmpo` ladder are
/// literal. The export's `ldexpf` guards are GQR0 noise (the prologue only
/// saves `f30`/`f31`).
pub unsafe fn da_bomb_jr_c_execute_state_appear(this: usize) {
    let update = ptr_at((DaBombJrC::at(this).model() as usize) + 0x1C);
    abi_call1!(update, this + DaBombJrC::OFFSET_MODEL);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    crate::platform::call1(crate::platform::rel(0x8065_7B30usize), this as u32);

    let player = abi_call1!(0x8016_2590, this) as usize;
    let delta = crate::platform::GuestLocal::new([
        DBaseActor::at(player).pos().x() - DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(player).pos().y() - DBaseActor::at(this as usize).pos().y(),
        DBaseActor::at(player).pos().z() - DBaseActor::at(this as usize).pos().z(),
    ]);
    let distance = call_f32_1(0x801C_14C0, delta.as_ptr() as u32);

    let radius = global_807c89b0_times_scale_x_80657fe0(this);
    let reach = actor_method0_f32(player, 0x314) + radius;
    if platform::read_f32(crate::platform::rel(0x807C_8980)) * reach < distance {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_89E0));
    }
}

/// Runs the `+0x544` tick and the trailing angle/impact tests.
///
/// Besides the model tick (`+0x1C` slot), the shared `0x8006CDE0` and
/// `0x800955F0` steps and [`restart_bomb_fuse_effect_80657b30`]/[`bounce_bomb_off_walls_80657ea0`], it rolls the facing
/// halfword `+0x104` by `+0x5F4 * sign(+0xE8)` after `0x8015F4F0` has rewritten
/// `+0x5F4`, and fires the `+0xD4` slot when `+0xEC` is negative or `+0x500`
/// is zero.
///
/// # Original
/// - Ghidra: `FUN_80658690` at `0x80658690` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80658690_FUN_80658690.c`
///
/// # Arguments
/// * `this` - live actor; model `+0x544`, angle step `+0x5F4`, phase `+0x5F6`,
///   facing `+0x104`, speed `+0xE8`, timer `+0xEC`, word `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x544` `+0x1C` slot, `0x8015F4F0`, `0x8006CDE0`, `0x800955F0`,
/// `0x80657B30`, `0x80657EA0` and up to two `+0xD4` slot hits.
///
/// # Safety
/// `this` must be live; `0x8015F4F0` must accept the `+0x5F4` scratch block.
///
/// # Confidence
/// high - `0x807C8988`/`0x807C8998`/`0x807C899C` are `0.0`/`1.0`/`-1.0` and
/// `0x807C89C0` is the `0.0` double used by the `fcmpo`; the `lha`/`mullw`/
/// `extsh` ladder and the `lhz +0x500` guard are literal.
pub unsafe fn da_bomb_jr_c_execute_state_rise(this: usize) {
    let update = ptr_at((DaBombJrC::at(this).model() as usize) + 0x1C);
    abi_call1!(update, this + DaBombJrC::OFFSET_MODEL);

    abi_call3!(
        0x8015_F4F0,
        this + DaBombJrC::OFFSET_UNK_5F4,
        DaBombJrC::at(this as usize).unk_5f6() as i16,
        0x30
    );

    let rate = if DBaseActor::at(this as usize).speed().x()
        > platform::read_f32(crate::platform::rel(0x807C_8988))
    {
        platform::read_f32(crate::platform::rel(0x807C_8998)) // 1.0
    } else {
        platform::read_f32(crate::platform::rel(0x807C_899C)) // -1.0
    };
    let amount =
        (rate as i32 as i16 as i32) * (DaBombJrC::at(this as usize).unk_5f4() as i16 as i32);
    let current = (DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32;
    DBaseActor::at(this as usize)
        .angle()
        .set_z(((current - (amount as i16 as i32)) as i16 as u16) as i16);

    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    crate::platform::call1(crate::platform::rel(0x8065_7B30usize), this as u32);
    crate::platform::call1(crate::platform::rel(0x8065_7EA0usize), this as u32);

    if (DBaseActor::at(this as usize).speed().y() as f64)
        < read_f64(crate::platform::rel(0x807C_89C0))
    {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_89E0));
    }
    if DEn::at(this as usize).timer_0() == 0 {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_8AA0));
    }
}


/// Releases one object through the generic teardown pair.
///
/// # Original
/// - Ghidra: `FUN_806590B0` at `0x806590B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806590b0_FUN_806590b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `count` - reference count; when positive the heap free also runs.
///
/// # Returns
/// `object`, so the caller can keep the pointer that C++ `delete` returns.
///
/// # Side effects
/// Calls `0x8015F800` (destructor) and, for `count > 0`, `0x802B9280`
/// (operator delete).
///
/// # Safety
/// A non-null `object` must be a live instance of the class owning this
/// destructor instantiation.
///
/// # Confidence
/// high - the guard, both calls and the returned pointer are literal; the
/// callee identities are `// inferred:` from the `count > 0` free pattern
/// shared by every release instantiation.
pub unsafe fn release_object_806590b0(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Releases one object through the generic teardown pair (second copy).
///
/// # Original
/// - Ghidra: `FUN_80659110` at `0x80659110` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659110_FUN_80659110.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `count` - reference count; when positive the heap free also runs.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` and, for `count > 0`, `0x802B9280`.
///
/// # Safety
/// A non-null `object` must be a live instance of its class.
///
/// # Confidence
/// high - the C body is identical to [`release_object_806590b0`]; only the address and the
/// 92-byte extent (alignment padding) differ.
pub unsafe fn release_object_80659110(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns the main.dol data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80659170` at `0x80659170` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659170_FUN_80659170.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant word `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a compile-time constant.
///
/// # Confidence
/// high - the single `lis/ori` pair is literal.
pub unsafe fn return_data_80357bf4_80659170() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` child links and returns the last node whose child
/// answers non-zero on vtable slot `+0xC`.
///
/// # Original
/// - Ghidra: `FUN_80659260` at `0x80659260` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659260_FUN_80659260.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, or the recursion result of the
/// remainder of the chain after five levels.
///
/// # Side effects
/// Calls vtable slot `+0xC` on each child and recurses once.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`.
///
/// # Confidence
/// medium - the five unrolled levels, the recursion and the slot are literal;
/// the receiver of the slot call is dropped by Ghidra, so the child is passed
/// as `this` (`// inferred:`).
pub unsafe fn follow_links_until_slot_c_80659260(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec80659260Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec80659260Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8065_9260u32), || follow_links_until_slot_c_80659260(object))
}

/// Compares the object's name after the first `:` with the given suffix.
///
/// # Original
/// - Ghidra: `FUN_80659340` at `0x80659340` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659340_FUN_80659340.c`
///
/// # Arguments
/// * `object` - object with a vtable at `+0x00`.
/// * `name` - comparison string, with an optional `class:` prefix.
///
/// # Returns
/// `true` when the two tails are equal.
///
/// # Side effects
/// Calls `0x802E1C40` (find `':'`), virtual slot `+0x20` (name) and
/// `0x802E1AB4` (compare).
///
/// # Safety
/// `object` must be live and both strings NUL-terminated.
///
/// # Confidence
/// medium - the calls and the `0x3A` separator are literal; the export does
/// not null-check the second `':'` search, and the vtable slot roles are
/// `// inferred:`.
pub unsafe fn compare_name_suffix_80659340(object: usize, name: usize) -> bool {
    let first = abi_call2!(0x802E_1C40, name as u32, 0x3A) as usize;
    let tail = if first != 0 { first + 1 } else { name };

    let full = vmethod0(object, 0x20) as usize;
    let found = abi_call2!(0x802E_1C40, full as u32, 0x3A) as usize;
    // observed: the C uses `iVar1 + 1` even when the search returned null.
    abi_call2!(0x802E_1AB4, (found + 1) as u32, tail as u32) == 0
}

/// Returns the constant analysis address `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80656f50` at `0x80656F50` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656f50_FUN_80656f50.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80377A04`, a `main.dol` address published by every class-registration
/// stub in this window.
///
/// # Side effects
/// None.
///
/// # Safety
/// No preconditions; the value is a constant.
///
/// # Confidence
/// high - the body is the literal `return 0x80377a04`.
pub unsafe fn return_data_80377a04_80656f50() -> u32 {
    0x8037_7A04
}

/// Pushes two actors apart along the line joining them for event `0x12A`.
///
/// The handler validates the event id, asks the actor's `+0x394` interface for a
/// collider, re-checks a request key, normalises the actor-minus-other vector,
/// clamps the separation from `0x801C14C0` into `[2.0, 6.0]`, and issues the
/// paired two-lane and four-lane push callbacks on `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80656d20` at `0x80656D20` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656d20_FUN_80656d20.c`
///
/// # Arguments
/// * `this` - event receiver: actor pointer `+4`.
/// * `event` - event record: other actor `+4`, id `+8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Normalises a stack vector, may call `0x80657390` or `0x80095950`, and calls
/// the two `+0x2F0`/`+0x28C` virtuals of the two actors.
///
/// # Safety
/// `this`/`event` must be live event records and both actors must expose valid
/// `+0x60` class vtables.
///
/// # Confidence
/// medium - control flow, clamps and every store are literal; the two callback
/// payloads are raw pointers because `0x2F0` takes two floats and `0x28C` four,
/// which is visible from `r4` but not typed in this REL.
pub unsafe fn push_actors_apart_80656d20(this: usize, event: usize) {
    let other = platform::read_u32(event + 4) as usize;
    if platform::read_u16(other + 8) != 0x012A {
        platform::call2(0x8009_5950, this as u32, event as u32);
        return;
    }
    let actor = platform::read_u32(this + 4) as usize;
    if DBaseActor::at(actor).unk_5f9() == 0 {
        dispatch_actor_slot_d4_80657390(actor);
        return;
    }
    let collider = vmethod0(actor + DBaseActor::OFFSET_UNK_394, 0x28) as usize;
    if vmethod1(collider, 0x18, crate::platform::rel(0x8082_89A0)) == 0 {
        return;
    }

    let mut delta = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() - DBaseActor::at(other).pos().x(),
        DBaseActor::at(actor).pos().y() - DBaseActor::at(other).pos().y(),
    ]);
    abi_call1!(0x802B_E640, delta.as_mut_ptr() as usize);

    // observed: the export calls 0x801C14C0 twice on the same argument and
    // discards the first result.
    let _ = call_f32_1(0x801C_14C0, (other + DBaseActor::OFFSET_SPEED) as u32);
    let mut separation = call_f32_1(0x801C_14C0, (other + DBaseActor::OFFSET_SPEED) as u32);
    if separation < platform::read_f32(crate::platform::rel(0x807C_8978)) {
        separation = platform::read_f32(crate::platform::rel(0x807C_8978)); // 2.0
    }
    if separation > platform::read_f32(crate::platform::rel(0x807C_897C)) {
        separation = platform::read_f32(crate::platform::rel(0x807C_897C)); // 6.0
    }

    let scale_x = platform::read_f32(crate::platform::rel(0x807C_8968)); // 1.5
    let scale_y = platform::read_f32(crate::platform::rel(0x807C_896C)); // 0.5
    let positive = crate::platform::GuestLocal::new( [
        (delta[0] * separation) * scale_x,
        (delta[1] * separation) * scale_y,
        (delta[0] * -separation) * scale_x,
        (delta[1] * -separation) * scale_y,
    ]);
    // unknown: the collider receives only the two "negative" lanes and the
    // actor receives all four; the callee prototypes are not in this REL.
    abi_call2!(
        actor_method(other, 0x2F0) as usize,
        other,
        positive.as_ptr().add(2) as usize
    );
    abi_call2!(
        actor_method(actor, 0x28C) as usize,
        actor,
        positive.as_ptr() as usize
    );
}

/// Allocates `0x7B0` bytes and runs the constructor at `0x80656F60`.
///
/// # Original
/// - Ghidra: `FUN_80656cf0` at `0x80656CF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80656cf0_FUN_80656cf0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x7B0)` and, when the result is non-null, calls
/// `0x80656F60` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80656F60` must accept the
/// `0x7B0`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da_bomb_jr_c_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x7B0) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8065_6F60), object) as usize
}

/// Forwards the contact to the other actor's `+0x3F4` receiver and its `0x12A`
/// payload.
///
/// Both objects are reached through their own `+4` slot. When the other actor's
/// `+0x38C` state byte is `1` or `2` (the `(u8)(state - 1) < 2` fold) its `+0x60`
/// vtable slot `+0x3F4` is called with `(other, owner, 0)`. When the other
/// actor's `+8` kind is `0x12A`, the owner's `+0x60` slot `+0x6C` is asked for a
/// name and its first byte, sign-extended, is passed to `0x8069EA30(other, b)`.
///
/// # Original
/// - Ghidra: `FUN_80656eb0` at `0x80656EB0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80656eb0_FUN_80656eb0.c`
///
/// # Arguments
/// * `record` - this contact record; `+4` is the owner actor.
/// * `entry` - the other contact record; `+4` is the other actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the other actor's receiver, the owner's `+0x6C` name getter and
/// `0x8069EA30`.
///
/// # Safety
/// Both `+4` slots must hold live actors with valid `+0x60` vtables.
///
/// # Confidence
/// high - identical idiom to the already-translated collision handler
/// `handle_collision_806b9420` (same `+0x60`/`+0x3F4` receiver call with `(other, owner, 0)`);
/// the `0x7C040774` at `0x80656F24` is `extsb r4,r0`, and `0x12A` is the
/// `cmpli` immediate.
pub unsafe fn forward_contact_to_other_actor_80656eb0(record: usize, entry: usize) {
    let other = platform::read_u32(entry + 4) as usize;
    let owner = platform::read_u32(record + 4) as usize;

    if DActor::at(other).kind().wrapping_sub(1) < 2 {
        let function = actor_method(other, 0x3F4);
        abi_call3!(function, other, owner, 0);
    }
    if FBase::at(other).profile_name() == 0x12A {
        let name = actor_method0(owner, 0x6C) as usize;
        let first = platform::read_u8(name) as i8 as i32;
        abi_call2!(crate::platform::rel(0x8069_EA30), other as u32, first as u32);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80659400` at `0x80659400` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659400_FUN_80659400.c`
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
/// - Ghidra: `FUN_80659400` at `0x80659400` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659400_FUN_80659400.c`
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
pub unsafe fn call_interface_slot_18_80659400(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80659430` at `0x80659430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659430_FUN_80659430.c`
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
/// - Ghidra: `FUN_80659430` at `0x80659430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80659430_FUN_80659430.c`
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
pub unsafe fn call_interface_slot_24_80659430(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
