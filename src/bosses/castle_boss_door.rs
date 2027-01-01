//! `daCastleBossDoor_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Rec8066b0f0Sub};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActorMultiState, DBaseActor, DaCastleBossDoor};
use crate::game::bases::*;


/// Constructs a `daCannonPipe_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x80094E80`, installs vtable `0x807E8E60`
/// at `+0x60`, initialises the model holder at `+0x524`, clears `+0x540`, and
/// builds the two sub-objects at `+0x544` and `+0x594`.
///
/// # Original
/// `FUN_8066B010`, `0x8066B010`, 92 bytes,
/// `work/ghidra/rel-d-basesNP/export/8066b010_FUN_8066b010.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `daCannonPipe_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x80094E80`, `0x80069020`, `0x80169CD0`, `0x8007F7A0` and writes the
/// fields listed above.
///
/// # Safety
/// `actor` must be at least `0x594 + model-holder size` bytes and aligned.
///
/// # Confidence
/// high - the vtable and every field offset are explicit; the base-constructor
/// `this` is reconstructed from `80094e80_FUN_80094e80.c` in the main.dol
/// export.
pub unsafe fn da_castle_boss_door_da_castle_boss_door_c(actor: usize) -> usize {
    // observed: 0x80094E80 is the actor base constructor; Ghidra loses its
    // `this` argument, so the actor is passed explicitly.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaCastleBossDoor::OFFSET_VPTR, crate::platform::rel(0x807E_8E60));
    abi_call1!(0x8006_9020, actor + DaCastleBossDoor::OFFSET_ALLOCATOR);
    DaCastleBossDoor::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaCastleBossDoor::OFFSET_MODEL);
    abi_call1!(0x8007_F7A0, actor + DaCastleBossDoor::OFFSET_BG_COLLISION);
    actor
}


/// Loads the `boss_shutter`/`boss_shutter_koopa` model selected by the low
/// nibble of the actor flags at `+0x4`.
///
/// # Original
/// `FUN_8066B170`, `0x8066B170`, 216 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066b170_FUN_8066b170.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Variant 0 loads the `boss_shutter` pair (`0x807E8DF4`/`0x807E8E2C`); any
/// other value loads the `boss_shutter_koopa` pair
/// (`0x807E8E0C`/`0x807E8E3C`). Writes `+0x540` and model `+0x544`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the two string pairs and the re-read of `+0x4` are explicit.
pub unsafe fn load_shutter_model_8066b170(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaCastleBossDoor::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let variant = platform::read_u32(actor + 4) & 0xF;
    let brres: u32 = if variant == 0 {
        crate::platform::rel(0x807E_8DF4)
    } else {
        crate::platform::rel(0x807E_8E0C)
    };
    let model: u32 = if variant == 0 {
        crate::platform::rel(0x807E_8E2C)
    } else {
        crate::platform::rel(0x807E_8E3C)
    };
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        model,
        brres
    );
    DaCastleBossDoor::at(actor).set_res_file(resource);

    let pane: u32 = if platform::read_u32(actor + 4) & 0xF == 0 {
        crate::platform::rel(0x807E_8E2C)
    } else {
        crate::platform::rel(0x807E_8E3C)
    };
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + DaCastleBossDoor::OFFSET_RES_FILE, pane);
    abi_call6!(
        0x8016_9D90,
        actor + DaCastleBossDoor::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaCastleBossDoor::OFFSET_ALLOCATOR,
        0x12B,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaCastleBossDoor::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaCastleBossDoor::OFFSET_ALLOCATOR);
}

// ---------------------------------------------------------------------------
// Wave 126: `0x8066` key actor, key-gate actor tail and two isolated helpers
// (0x8066BB30..0x8066E3A0)
// ---------------------------------------------------------------------------
//
// The `0x8066C670..0x8066CD70` run is the action half of a key actor: it emits
// the `Wm_ob_keyfall`, `Wm_ob_keywait`, `Wm_ob_keyget01` and `Wm_ob_keyget02`
// effects, plays sounds `0x2FE`, `0x2FF` and `0x300`, and drives the
// `+0x360` phase word. The `0x8066BB30..0x8066C2C0` run is the registration
// half of the same family (destructor, five-link child walk, `:`-suffix name
// compare, contact handler, in-place constructor and leave body). Class names
// are `// unknown:`; the effect strings are the only identity evidence.
//
// The `0x8066D410..0x8066E3A0` run is a `0x590`-byte actor that owns four
// spawned objects at `+0x448`/`+0x44C`/`+0x450`/`+0x444`, a 0x1C-stride
// 16-entry parameter table at `0x807E97D8` and four per-player state words at
// `+0x40C..+0x41C`. Its `+0x3E0` variant selects the table row.

/// Releases the key-gate actor through the shared base destructor.
///
/// # Original
/// - Ghidra: `FUN_8066BB30` at `0x8066BB30` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066bb30_FUN_8066bb30.c`
///
/// # Arguments
/// * `object` - actor allocated by `0x8066BE70`; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Runs the base destructor `0x8015F800(object, 0)` and, when `free > 0`, the
/// allocator release `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live key-gate actor.
///
/// # Confidence
/// high - the null guard, the free guard and both calls are literal.
pub unsafe fn destroy_and_free_object_8066bb30(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Walks the `+0x30` child chain of the key actor, five links at a time.
///
/// Each link is tested with virtual slot `+0x0C`; the first link whose test
/// returns non-zero makes the *parent* the result. When five links all test
/// zero the function recurses on the fifth, so a long chain is walked without
/// an explicit loop bound.
///
/// # Original
/// - Ghidra: `FUN_8066BC70` at `0x8066BC70` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066bc70_FUN_8066bc70.c`
///
/// # Arguments
/// * `object` - head of the chain; `+0x30` holds the next link.
///
/// # Returns
/// The object whose child reported "current", or the deepest chain node.
///
/// # Side effects
/// Calls virtual slot `+0x0C` on up to five children per recursion level.
///
/// # Safety
/// Every `+0x30` link must point at a live object with a valid vtable.
///
/// # Confidence
/// high - the five unrolled tests and the tail recursion are literal.
pub unsafe fn find_ancestor_with_child_8066bc70(object: usize) -> usize {
    let mut current = object;
    for _ in 0..5 {
        let child = ptr_at(current + 0x30);
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = ptr_at(current + 0x30);
    }
    platform::in_frame(crate::platform::rel(0x8066_BC70u32), || find_ancestor_with_child_8066bc70(current))
}

/// Compares the class name's `:`-suffix with the given name suffix.
///
/// # Original
/// - Ghidra: `FUN_8066BD50` at `0x8066BD50` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066bd50_FUN_8066bd50.c`
///
/// # Arguments
/// * `object` - object exposing a name string through virtual slot `+0x20`.
/// * `name` - candidate name, optionally already prefixed.
///
/// # Returns
/// `true` when both strings have the same text after their last `:`.
///
/// # Side effects
/// Calls the name getter virtual and the two string helpers `0x802E1C40`
/// (`strchr`-shaped) and `0x802E1AB4` (`strcmp`-shaped).
///
/// # Safety
/// Both strings must be NUL-terminated.
///
/// # Confidence
/// high - this is the same `:`-suffix compare shape as the other copies of the
/// class helper in this bucket, with every call literal.
pub unsafe fn compare_name_suffix_8066bd50(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let rhs = if colon != 0 { colon + 1 } else { name };
    let class_name = vmethod0(object, 0x20) as usize;
    let class_colon = abi_call2!(0x802E_1C40, class_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, class_colon + 1, rhs) == 0
}

/// Runs four fixed virtual methods of an actor and its `+0x394` sub-object.
///
/// Calls slots `0x2A4`, `0x2A8` and `0xD4` of the `+0x60` vtable (the third with
/// the word at `0x80829644`) and slot `0x1C` of the sub-object's own vtable at
/// `+0x394`. Always returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8066b0f0` at `0x8066B0F0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066b0f0_FUN_8066b0f0.c`
///
/// # Arguments
/// * `this` - actor: class vtable `+0x60`, sub-object `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Four virtual calls; the vtable words can change between calls, so each call
/// re-loads its slot.
///
/// # Safety
/// Both vtables must be live and every slot must hold a valid function.
///
/// # Confidence
/// medium - every slot, receiver and the `0x80829644` argument are literal; the
/// four contracts are not described by this REL.
pub unsafe fn run_fixed_virtual_methods_8066b0f0(this: usize) -> u32 {
    // observed: `lwz r12,96(r31)` is repeated before every call.
    abi_call1!(actor_method(this, 0x2A4), this);

    abi_call1!(actor_method(this, 0x2A8), this);

    let vtable = platform::read_u32(this + DaCastleBossDoor::OFFSET_VPTR) as usize;
    abi_call2!(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        this,
        crate::platform::rel(0x8082_9644u32)
    );

    // observed: the fourth call uses the sub-object's vtable, not `+0x60`.
    let sub = platform::read_u32(this + DActorMultiState::OFFSET_STATE_MGR) as usize;
    abi_call1!(Rec8066b0f0Sub::at(sub).unk_1c() as usize, this + DActorMultiState::OFFSET_STATE_MGR);
    1
}

/// Resets the `+0x594` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_8066b440` at `0x8066B440` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066b440_FUN_8066b440.c`
///
/// # Arguments
/// * `this` - object with the `+0x594` member.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x594)`.
///
/// # Safety
/// The `+0x594` member must be live.
///
/// # Confidence
/// high - one call, `li r3,1` and `blr`.
pub unsafe fn forward_to_d_bg_ctr_release_8066b440(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + DaCastleBossDoor::OFFSET_BG_COLLISION);
    1
}

/// Copies one float to the `+0x588` and `+0xB0` fields.
///
/// # Original
/// - Ghidra: `FUN_8066b470` at `0x8066B470` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066b470_FUN_8066b470.c`
///
/// # Arguments
/// * `this` - object with the two float fields.
/// * `value` - `f1`, the single-precision value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `stfs` stores of the same value.
///
/// # Safety
/// `this` must point to the live object.
///
/// # Confidence
/// high - both stores are `stfs f1`; the export's `(double)` is the missing
/// prototype, not a double argument.
pub unsafe fn set_float_fields_8066b470(this: usize, value: f32) {
    DaCastleBossDoor::at(this).set_unk_588(value);
    DBaseActor::at(this).pos().set_y(value);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8066be10` at `0x8066BE10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066be10_FUN_8066be10.c`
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
/// - Ghidra: `FUN_8066be10` at `0x8066BE10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066be10_FUN_8066be10.c`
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
pub unsafe fn call_interface_slot_18_8066be10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8066be40` at `0x8066BE40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066be40_FUN_8066be40.c`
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
/// - Ghidra: `FUN_8066be40` at `0x8066BE40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066be40_FUN_8066be40.c`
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
pub unsafe fn call_interface_slot_24_8066be40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Returns the constant `0x80377A04`.
///
/// The same value is returned by `0x8066AFF0` and `0x8066B000`, which suggests
/// three vtable slots that publish one main.dol descriptor. The concrete type
/// or class-name pointer is not named by the REL.
///
/// # Original
/// `FUN_8066AFE0`, `0x8066AFE0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066afe0_FUN_8066afe0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant address `0x80377A04`.
///
/// # Confidence
/// high - one constant materialisation; the role is `// unknown:`.
pub unsafe fn return_data_80377a04_8066afe0() -> u32 {
    0x8037_7A04
}

/// Returns the constant `0x80377A04`; see [`return_data_80377a04_8066afe0`].
///
/// # Original
/// `FUN_8066AFF0`, `0x8066AFF0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066aff0_FUN_8066aff0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Returns
/// The constant address `0x80377A04`.
///
/// # Confidence
/// high - one constant materialisation; the role is `// unknown:`.
pub unsafe fn return_data_80377a04_8066aff0() -> u32 {
    0x8037_7A04
}

/// Returns the constant `0x80377A04`; see [`return_data_80377a04_8066afe0`].
///
/// # Original
/// `FUN_8066B000`, `0x8066B000`, 12 bytes,
/// `work/ghidra/rel-d-basesNP/export/8066b000_FUN_8066b000.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Returns
/// The constant address `0x80377A04`.
///
/// # Confidence
/// high - one constant materialisation; the role is `// unknown:`.
pub unsafe fn return_data_80377a04_8066b000() -> u32 {
    0x8037_7A04
}
