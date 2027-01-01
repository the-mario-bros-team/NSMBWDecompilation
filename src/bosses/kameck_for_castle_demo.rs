//! `daKameckForCastleDemo_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806abbc0Interface, Rec806adf30Object};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaKameckForCastleDemo};
use crate::game::bases::*;


/// Initialises a `0x968`-byte object in place with three model holders, two
/// callback tables, a sound emitter and an animation controller.
///
/// # Original
/// `FUN_806AB6E0`, `0x806ab6e0`, 472 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ab6e0_FUN_806ab6e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_kameck_for_castle_demo_c_class_init`].
///
/// # Returns
/// Nothing. The C reads `this` through the `0x802DCD68` register-save thunk.
///
/// # Side effects
/// Calls the actor base constructor `0x80094E80`; writes the vtable
/// `0x807F3FF0` at `+0x60`; builds the accessor `+0x524`, model holders
/// `+0x544`/`+0x5BC`, transforms `+0x584`/`+0x5FC` (vtable `0x807E3E98`), two
/// interface blocks at `+0x644` and `+0x6C0` with `0x18`-stride callback
/// tables (`0x80685B50`/`0x80685BA0`, counts 3 and 7), `0x800E8130` at
/// `+0x6A8` and `+0x784`, the transform at `+0x79C`, and the sound/animation
/// object at `+0x8B4` with its `0x807F4308`/`0x807F42C8` vtables, constants
/// and `8`-stride callback table at `+0x928` (6 entries,
/// `0x806AB8C0`/`0x806AB8E0`).
///
/// # Safety
/// `actor` must point to a whole writable object and all base/NW4R helpers
/// must be initialised.
///
/// # Confidence
/// high - every table geometry, vtable and field offset is explicit; the
/// class name is `// unknown:`.
pub unsafe fn da_kameck_for_castle_demo_da_kameck_for_castle_demo_c(actor: usize) {
    // observed: 0x802DCD68 supplies `this`; omitted.
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaKameckForCastleDemo::OFFSET_VPTR, crate::platform::rel(0x807F_3FF0));
    abi_call1!(0x8006_9020, actor + DaKameckForCastleDemo::OFFSET_ALLOCATOR);
    DaKameckForCastleDemo::at(actor).set_unk_540(0);
    abi_call1!(0x8016_9CD0, actor + DaKameckForCastleDemo::OFFSET_MODEL_544);
    abi_call1!(0x8016_8D10, actor + DaKameckForCastleDemo::OFFSET_ANIM_584);
    DaKameckForCastleDemo::at(actor).set_anim_584(crate::platform::rel(0x807E_3E98));
    abi_call1!(0x8016_9CD0, actor + DaKameckForCastleDemo::OFFSET_MODEL_5BC);
    abi_call1!(0x8016_8D10, actor + DaKameckForCastleDemo::OFFSET_ANIM_5FC);
    DaKameckForCastleDemo::at(actor).set_anim_5fc(crate::platform::rel(0x807E_3E98));
    DaKameckForCastleDemo::at(actor).set_unk_650(0x8035_0068);
    DaKameckForCastleDemo::at(actor).set_unk_64c((actor + DaKameckForCastleDemo::OFFSET_UNK_650) as u32);
    DaKameckForCastleDemo::at(actor).set_unk_648(0);
    DaKameckForCastleDemo::at(actor).set_unk_654((actor + DaKameckForCastleDemo::OFFSET_UNK_644) as u32);
    DaKameckForCastleDemo::at(actor).set_unk_658(0);
    DaKameckForCastleDemo::at(actor).set_entry_count_a(0);
    DaKameckForCastleDemo::at(actor).set_unk_644(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKameckForCastleDemo::OFFSET_ENTRIES_A,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        3
    );
    abi_call1!(0x800E_8130, actor + DaKameckForCastleDemo::OFFSET_UNK_6A8);
    DaKameckForCastleDemo::at(actor).set_unk_6d0((actor + DaKameckForCastleDemo::OFFSET_UNK_6C0) as u32);
    DaKameckForCastleDemo::at(actor).set_unk_6cc(0x8035_0068);
    DaKameckForCastleDemo::at(actor).set_unk_6c8((actor + DaKameckForCastleDemo::OFFSET_UNK_6CC) as u32);
    DaKameckForCastleDemo::at(actor).set_unk_6c4(0);
    DaKameckForCastleDemo::at(actor).set_unk_6d4(0);
    DaKameckForCastleDemo::at(actor).set_entry_count_b(0);
    DaKameckForCastleDemo::at(actor).set_unk_6c0(crate::platform::rel(0x807E_DF98));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKameckForCastleDemo::OFFSET_ENTRIES_B,
        crate::platform::rel(0x8068_5B50u32),
        crate::platform::rel(0x8068_5BA0u32),
        0x18,
        7
    );
    abi_call1!(0x800E_8130, actor + DaKameckForCastleDemo::OFFSET_UNK_784);
    abi_call1!(0x802D_7AA0, actor + DaKameckForCastleDemo::OFFSET_EFFECT);
    DaKameckForCastleDemo::at(actor).set_effect(crate::platform::rel(0x807E_2740));
    abi_call3!(
        0x8019_7300,
        actor + DaKameckForCastleDemo::OFFSET_UNK_8B4,
        0,
        object_method(0x8042_A488, 0x5BC) as u32
    );
    DaKameckForCastleDemo::at(actor).set_unk_8b4(crate::platform::rel(0x807F_4308));
    DaKameckForCastleDemo::at(actor).set_unk_918(platform::read_u32(crate::platform::rel(0x807C_A59C)));
    DaKameckForCastleDemo::at(actor).set_unk_91c(0);
    DaKameckForCastleDemo::at(actor).set_unk_920(platform::read_u32(crate::platform::rel(0x807C_A59C)));
    DaKameckForCastleDemo::at(actor).set_unk_924(platform::read_u32(crate::platform::rel(0x807C_A5A0)));
    abi_call5!(
        0x802D_C9A0,
        actor + DaKameckForCastleDemo::OFFSET_UNK_928,
        crate::platform::rel(0x806A_B8C0u32),
        crate::platform::rel(0x806A_B8E0u32),
        8,
        6
    );
    abi_call3!(0x8027_5570, actor + DaKameckForCastleDemo::OFFSET_UNK_8B4, 0, 4);
    DaKameckForCastleDemo::at(actor).set_unk_908(6);
    DaKameckForCastleDemo::at(actor).set_unk_90c(1);
    DaKameckForCastleDemo::at(actor).set_unk_8b4(crate::platform::rel(0x807F_42C8));
    // observed: 0x802DCDB4 is the matching save/restore epilogue; omitted.
}


/// Allocates `0x968` bytes and forwards to [`da_kameck_for_castle_demo_da_kameck_for_castle_demo_c`].
///
/// # Original
/// `FUN_806AB680`, `0x806ab680`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ab680_FUN_806ab680.c`.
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
/// Calls [`da_kameck_for_castle_demo_da_kameck_for_castle_demo_c`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_kameck_for_castle_demo_da_kameck_for_castle_demo_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn da_kameck_for_castle_demo_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x968) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x806A_B6E0u32), || da_kameck_for_castle_demo_da_kameck_for_castle_demo_c(actor));
    }
    actor
}

/// Rebuilds the two inline animation tables of the `0x968` actor.
///
/// The first block starts at `+0x650` and holds three entries of `0x18` bytes,
/// with its live count at `+0x65C`, its frame pins at `+0x66C`, `+0x674`,
/// `+0x684`, `+0x68C`, `+0x69C` and `+0x6A4`, and its timing record at `+0x6A8`.
/// The second starts at `+0x6CC` and holds seven entries of `0x18` bytes, with
/// its count at `+0x6D8` and its pins at `+0x6E8..+0x780`, closed by the timing
/// record at `+0x784`. Every entry is registered through `0x802BE800` twice per
/// table and the counts are incremented as the entries are appended.
///
/// # Original
/// - Ghidra: `FUN_806ac260` at `0x806AC260` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ac260_FUN_806ac260.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the object, so `r3` is the incoming
///   argument rather than an accessor result.
///
/// # Arguments
/// - `this`: the `0x968` actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Thirty word stores, ten `0x802BE800` registrations and two `0x800E81A0`
/// timing builds.
///
/// # Safety
/// The object's `+0x650`/`+0x6CC` arrays must be writable.
///
/// # Confidence
/// high - every store offset, constant and loop bound is literal.
pub unsafe fn rebuild_inline_animation_tables_806ac260(this: usize) {
    let mut cursor = this + DaKameckForCastleDemo::OFFSET_ENTRIES_A;
    DaKameckForCastleDemo::at(this).set_unk_674(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A5A0))));
    DaKameckForCastleDemo::at(this).set_unk_68c(platform::read_u32(crate::platform::rel(0x807C_A5AC)));
    DaKameckForCastleDemo::at(this).set_unk_6a4(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A5B0))));
    DaKameckForCastleDemo::at(this).set_unk_66c(platform::read_u32(crate::platform::rel(0x807C_A5B4)));
    DaKameckForCastleDemo::at(this).set_unk_684(platform::read_u32(crate::platform::rel(0x807C_A5B8)));
    DaKameckForCastleDemo::at(this).set_unk_69c(platform::read_u32(crate::platform::rel(0x807C_A5B4)));
    for _ in 0..3 {
        abi_call2!(0x802B_E800, this + DaKameckForCastleDemo::OFFSET_UNK_650, cursor);
        cursor += 0x18;
        DaKameckForCastleDemo::at(this).set_entry_count_a(DaKameckForCastleDemo::at(this).entry_count_a() + 1);
    }
    call_f64x2_u32(
        0x800E_81A0,
        DaKameckForCastleDemo::at(this).unk_674() as f64,
        DaKameckForCastleDemo::at(this).unk_6a4() as f64,
        (this + DaKameckForCastleDemo::OFFSET_UNK_6A8) as u32,
    );

    let mut cursor = this + DaKameckForCastleDemo::OFFSET_ENTRIES_B;
    DaKameckForCastleDemo::at(this).set_unk_6f0(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A5A0))));
    DaKameckForCastleDemo::at(this).set_unk_708(platform::read_u32(crate::platform::rel(0x807C_A5BC)));
    DaKameckForCastleDemo::at(this).set_unk_720(platform::read_u32(crate::platform::rel(0x807C_A5C0)));
    DaKameckForCastleDemo::at(this).set_unk_738(platform::read_u32(crate::platform::rel(0x807C_A5C4)));
    DaKameckForCastleDemo::at(this).set_unk_750(platform::read_u32(crate::platform::rel(0x807C_A5C8)));
    DaKameckForCastleDemo::at(this).set_unk_768(platform::read_u32(crate::platform::rel(0x807C_A5A4)));
    DaKameckForCastleDemo::at(this).set_unk_780(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_A5CC))));
    DaKameckForCastleDemo::at(this).set_unk_6e8(platform::read_u32(crate::platform::rel(0x807C_A5A0)));
    DaKameckForCastleDemo::at(this).set_unk_700(platform::read_u32(crate::platform::rel(0x807C_A5A0)));
    DaKameckForCastleDemo::at(this).set_unk_718(platform::read_u32(crate::platform::rel(0x807C_A5D0)));
    DaKameckForCastleDemo::at(this).set_unk_730(platform::read_u32(crate::platform::rel(0x807C_A5D4)));
    DaKameckForCastleDemo::at(this).set_unk_748(platform::read_u32(crate::platform::rel(0x807C_A5D4)));
    DaKameckForCastleDemo::at(this).set_unk_760(platform::read_u32(crate::platform::rel(0x807C_A59C)));
    DaKameckForCastleDemo::at(this).set_unk_778(platform::read_u32(crate::platform::rel(0x807C_A5A0)));
    for _ in 0..7 {
        abi_call2!(0x802B_E800, this + DaKameckForCastleDemo::OFFSET_UNK_6CC, cursor);
        cursor += 0x18;
        DaKameckForCastleDemo::at(this).set_entry_count_b(DaKameckForCastleDemo::at(this).entry_count_b() + 1);
    }
    call_f64x2_u32(
        0x800E_81A0,
        DaKameckForCastleDemo::at(this).unk_6f0() as f64,
        DaKameckForCastleDemo::at(this).unk_780() as f64,
        (this + DaKameckForCastleDemo::OFFSET_UNK_784) as u32,
    );
}

/// Applies the class animation frame reported by vtable slot `+0x2B8`.
///
/// Same shape as [`step_angle_y_to_slot_2c0_806aa190`], with the `+0x2B8` slot instead of `+0x2C0`.
///
/// # Original
/// - Ghidra: `FUN_806ac430` at `0x806AC430` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ac430_FUN_806ac430.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, animation block `+0x102`.
/// * `rate` - second argument of `0x8015F4F0`, forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and one animation-block update.
///
/// # Safety
/// The class vtable must be valid and `+0x102` must be a live animation block.
///
/// # Confidence
/// medium - the slot, the store and the sign extension are literal; the virtual
/// call prints no arguments, so the receiver is taken as `r3` (the actor).
pub unsafe fn step_angle_y_to_slot_2b8_806ac430(actor: usize, rate: u32) {
    let frame = abi_call1!(actor_method(actor, 0x2B8), actor) as i16;
    abi_call3!(0x8015_F4F0, actor + DBaseActor::OFFSET_ANGLE + 0x2, frame as i32 as u32, rate);
}

/// Destroys one registered `0x6E0`-class state object.
///
/// # Original
/// - Ghidra: `FUN_806addf0` at `0x806ADDF0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806addf0_FUN_806addf0.c`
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
/// high - the guard, both calls and the returned pointer are literal.
pub unsafe fn destroy_state_object_806addf0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806ab6b0` at `0x806AB6B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab6b0_FUN_806ab6b0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806ab6b0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806ab6c0` at `0x806AB6C0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab6c0_FUN_806ab6c0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806ab6c0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806ab6d0` at `0x806AB6D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab6d0_FUN_806ab6d0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806ab6d0() -> u32 {
    0x8037_7A04
}

/// Destroys an object whose teardown routine is `0x8027A200`.
///
/// Same shape as [`destroy_sc_movie_screen_807b4ee0`]: the guard, the argument-less teardown call
/// and the positive-free test. Unlike the state-destructor group above, the
/// inner call is `0x8027A200` rather than `0x8015F800`, and no `r4 = 0` is
/// set up, so the teardown receives no established arguments.
///
/// # Original
/// - Ghidra: `FUN_806ab8e0` at `0x806AB8E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ab8e0_FUN_806ab8e0.c`
///
/// # Arguments
/// * `obj` - object to destroy, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// Calls `0x8027A200()` and, when `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live object of the owning class.
///
/// # Confidence
/// high - the code is word-for-word the body of [`destroy_sc_movie_screen_807b4ee0`] at
/// `0x806AB8FC..0x806AB91C` (only the duplicated `bc 12,2` null re-test at
/// `0x806AB904` differs, and it is dead). No vtable word in this REL points at
/// `0x806AB8E0`, so the class is not named.
pub unsafe fn destroy_object_via_8027a200_806ab8e0(obj: usize, free: i32) -> usize {
    if obj != 0 {
        platform::call1(0x8027_A200, obj as u32);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

/// Resets the sub-object reached through the `+0x394` interface.
///
/// Loads the interface at `this + 0x394` (`lwzu r12,0x394(r3)` also advances
/// the `this` argument), calls its virtual slot `+0x28` with `this + 0x394`,
/// then calls the returned object's virtual slot `+0x14` with the shared
/// descriptor `0x8082BD04`.
///
/// # Original
/// - Ghidra: `FUN_806abbc0` at `0x806ABBC0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806abbc0_FUN_806abbc0.c`
///
/// # Arguments
/// * `this` - owner object; must carry a live interface pointer at `+0x394`.
///
/// # Returns
/// None.
///
/// # Side effects
/// Two virtual calls; the first may allocate/return a sub-object, the second
/// resets that sub-object with descriptor `0x8082BD04`.
///
/// # Safety
/// `this` and the `+0x394` interface must be live and their vtables valid for
/// slots `+0x28` and `+0x14`.
///
/// # Confidence
/// high - both vtable loads, the `this + 0x394` argument and the
/// `0x8082BD04` literal are read out of the raw words at
/// `0x806ABBC8..0x806ABBF0`. The neighbouring object destructor
/// `0x806ABCD0` passes the same `0x8082BD04` to slot `+0xD4` of the
/// `Wm_bs_kameckmagic` vtable at `0x807F3FF8`, which is why the class is
/// described only loosely.
pub unsafe fn compare_state_id_806abbc0(this: usize) -> u32 {
    let interface = platform::read_u32(this + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let target = abi_call1!(
        Rec806abbc0Interface::at(interface).unk_28() as usize,
        this + DActorMultiState::OFFSET_STATE_MGR
    ) as usize;
    vmethod1(target, 0x14, crate::platform::rel(0x8082_BD04))
}

/// Stops the motion, swaps the callback and enters the `1` state.
///
/// # Original
/// - Ghidra: `FUN_806abcd0` at `0x806ABCD0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806abcd0_FUN_806abcd0.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable, the `+0x394` interface and the
///   `+0x360` state word.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Dispatches the `+0x60` vtable slots `+0x2A4` (stop) and `+0x2A8` (reset),
/// sets the `+0xD4` callback to `0x8082BD04`, runs the `+0x394` slot `+0x1C`
/// and writes `1` to `+0x360`.
///
/// # Safety
/// `this` must be live and all three sub-objects constructed.
///
/// # Confidence
/// medium - every slot, the `0x8082BD04` descriptor and the state word are
/// literal; the export prints the first two slots without arguments, but `r3`
/// is `this` at both `bcctr`s, and the last slot takes only `this + 0x394`
/// (the stale `r4` is call-clobbered, so no argument is intended).
pub unsafe fn change_state_set_action_1_806abcd0(this: usize) -> u32 {
    actor_method0(this, 0x2A4);
    actor_method0(this, 0x2A8);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_BD04));
    vmethod0(this + DActorMultiState::OFFSET_STATE_MGR, 0x1C);
    DActor::at(this).set_action_state(1);
    1
}

/// Compares the actor's name with `name` after trimming both at the first `:`.
///
/// The argument is advanced past its `:`; the actor name is fetched through the
/// vtable slot `+0x20` and trimmed the same way before `0x802E1AB4` compares
/// the two strings.
///
/// # Original
/// - Ghidra: `FUN_806ae010` at 0x806AE010 (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae010_FUN_806ae010.c`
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
/// [`compare_name_suffix_80672f00`]); the export also adds one to a null `strchr` result, which
/// is kept literally.
pub unsafe fn compare_name_suffix_806ae010(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Sibling of [`find_ancestor_with_child_806990b0`]; identical raw words with this address as the
/// recursive tail.
///
/// # Original
/// - Ghidra: `FUN_806adf30` at `0x806A_DF30` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806adf30_FUN_806adf30.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, otherwise the recursive result for
/// the remainder of the chain.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`.
///
/// # Confidence
/// high - same five unrolled levels, slot `+0xC` and child receiver as
/// [`find_ancestor_with_child_806990b0`]; only the `bl` target differs.
pub unsafe fn find_ancestor_with_child_806adf30(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec806adf30Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec806adf30Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x806A_DF30u32), || find_ancestor_with_child_806adf30(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ae0d0` at `0x806AE0D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae0d0_FUN_806ae0d0.c`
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
/// - Ghidra: `FUN_806ae0d0` at `0x806AE0D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae0d0_FUN_806ae0d0.c`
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
pub unsafe fn call_interface_slot_18_806ae0d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ae100` at `0x806AE100` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae100_FUN_806ae100.c`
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
/// - Ghidra: `FUN_806ae100` at `0x806AE100` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ae100_FUN_806ae100.c`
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
pub unsafe fn call_interface_slot_24_806ae100(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
