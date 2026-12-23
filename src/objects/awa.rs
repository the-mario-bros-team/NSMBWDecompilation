//! `daAwa_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8064b1c0Descriptor};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DaAwa};
use crate::game::layouts::{DaAwaDescriptor};


// ---------------------------------------------------------------------------
// Wave 19: actor constructors and their model loaders
//
// Fifteen heap-allocating actor constructors (`0x801628C0` + `0x80064110`) and
// the fifteen model loaders that publish the matching BRRES resources. Each
// constructor installs a class vtable at `+0x60` and initialises the resource
// block at `+0x394..`; each loader starts that resource accessor, loads one
// BRRES, binds one or more panes/animations, and releases the accessor.
//
// Selection: `functions.tsv` minus every address already present in
// `ledger/functions.csv` and in this file. The only remaining `StateID` table
// (`0x807BD110`, `dWorldSelect_c`) is still rejected for its paired-single
// decompilation failure, so this pass adds constructors and loaders instead.
// The constructors have no class string; their class attribution is
// `// inferred:` from the adjacent loader and its BRRES name.
// ---------------------------------------------------------------------------

/// Allocates `0x440` bytes and constructs the actor whose vtable is
/// `0x807E3DC0`; the adjacent loader names it `waterbubble`.
///
/// # Original
/// `FUN_8064B1C0`, `0x8064B1C0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064b1c0_FUN_8064b1c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0`,
/// `0x80168D10`; writes `+0x60`, `+0x394`, `+0x3B0`, `+0x3B4`, `+0x3F4`,
/// `+0x42C..+0x438`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// inferred:` from the adjacent `waterbubble` loader.
pub unsafe fn class_init_8064b1c0() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0x440) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110.
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807E_3DC0));
        abi_call1!(0x8006_9020, object + 0x394);
        DaAwa::at(object).set_unk_3b0(0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
        abi_call1!(0x8016_8D10, object + DaAwa::OFFSET_UNK_3F4);
        DaAwa::at(object).set_unk_3f4(crate::platform::rel(0x807E_3E98));
        // observed: the C copies three main.dol words and the constant 0x3C.
        DaAwa::at(object).set_unk_42c(platform::read_u32(0x802F_D328));
        DaAwa::at(object).set_unk_430(platform::read_u32(0x802F_D32C));
        DaAwa::at(object).set_unk_434(platform::read_u32(0x802F_D330));
        DaAwa::at(object).set_unk_438(0x3C);
    }
    object
}


/// Loads the `waterbubble` BRRES and binds its model and one animation.
///
/// # Original
/// `FUN_8064B370`, `0x8064B370`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064b370_FUN_8064b370.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_waterbubble_807e3db4` from `s_g3d_waterbubble_brres_807e3d9c` and
/// writes the model at `+0x3B0`, the model binding at `+0x3B4` and the
/// animation at `+0x3F4`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both resource strings, both getters and every call are explicit.
pub unsafe fn load_waterbubble_resources_8064b370(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0x0008_0000,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_3DB4u32),
        crate::platform::rel(0x807E_3D9Cu32)
    );
    DaAwa::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaAwa::OFFSET_UNK_3B0, crate::platform::rel(0x807E_3DB4u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);

    let animation = abi_call2!(0x8023_A0B0, actor + DaAwa::OFFSET_UNK_3B0, crate::platform::rel(0x807E_3DB4u32));
    // observed: the C passes two separate stack words (model then animation).
    let mut pair_model = crate::platform::GuestLocal::new( model);
    let mut pair_animation = crate::platform::GuestLocal::new( animation);
    abi_call5!(
        0x8016_50D0,
        actor + 0x3F4,
        (pair_model.as_mut_ptr() as *mut u32) as u32,
        (pair_animation.as_mut_ptr() as *mut u32) as u32,
        actor + 0x394,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x394);
}

// ---------------------------------------------------------------------------
// Water-bubble and `MG_kinopio` actors (0x8064B5E0..0x8064CC30)
//
// The two owners share the resource block at `+0x394/+0x3B0/+0x3B4` and the
// `+0x3F0` transform object. The water-bubble actor additionally uses
// `+0x3A0`/`+0x3A4` as its visible span and `+0x628` as a per-actor marker.
// ---------------------------------------------------------------------------

/// Binds the `waterbubble` animation and applies the model transform.
///
/// # Original
/// - Ghidra: `FUN_8064b5e0` at `0x8064b5e0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b5e0_FUN_8064b5e0.c`
///
/// # Arguments
/// * `this` - water-bubble actor built by [`class_init_8064b1c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks the `waterbubble` pane up at `+0x3B0`, builds the animation at
/// `+0x3F4` from the model at `+0x3B4`, and applies the two float constants
/// `0x807C85D4`/`0x807C85D0`.
///
/// # Safety
/// `this` must be a live actor with a loaded model.
///
/// # Confidence
/// high - the pane name, both bindings and both constants are literal.
pub unsafe fn bind_waterbubble_animation_8064b5e0(this: usize) {
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaAwa::OFFSET_UNK_3B0, crate::platform::rel(0x807E_3DB4u32))]);
    abi_call4!(
        0x8016_51F0,
        this + 0x3F4,
        this + 0x3B4,
        pane.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_85D4)),
        (this + 0x3B4) as u32,
        (this + 0x3F4) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_85D0)),
        (this + 0x3F4) as u32,
    );
}

/// Destroys a resource owner through `0x80168D80`, then releases it.
///
/// Same shape as [`b_gpolygon_destroy_owner`] but the destructor is the animation-object
/// entry `0x80168D80` instead of `0x8015F800`.
///
/// # Original
/// - Ghidra: `FUN_8064b270` at `0x8064B270` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b270_FUN_8064b270.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x80168D80` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn destruct_and_free_when_flagged_8064b270(this: usize, amount: i32) -> usize {
    if this != 0 {
        // unknown: 0x80168D80 is the animation-object destructor entry.
        abi_call2!(0x8016_8D80, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Releases the `waterbubble` effect actor.
///
/// Advances the `+0x3B4` model object through its `+0x1C` slot, dispatches the
/// interface descriptor embedded at `+0x42C`, then runs the generic actor step
/// `0x8006CD40`.
///
/// # Original
/// - Ghidra: `FUN_8064b660` at `0x8064B660` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064b660_FUN_8064b660.c`
///
/// # Arguments
/// * `this` - actor built by `class_init_8064b1c0` (0x440 bytes); model object at
///   `+0x3B4`, descriptor record at `+0x42C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The model slot `+0x1C` runs, the descriptor target runs, and `0x8006CD40`
/// runs the shared actor step.
///
/// # Safety
/// `+0x3B4` must hold a live vtable and `+0x42C` must hold one of the
/// `0x807C_85A0` records.
///
/// # Confidence
/// high - `addi r12,r31,1068` is `this + 0x42C` (not `+0x438`), `mr r3,r31`
/// leaves `this` in `r3`, and the `+0x1C` slot plus the `0x8006CD40` call are
/// literal. `class_init_8064b1c0` copies `0x802F_D328..0x802F_D330` into the record and
/// the class initialiser overwrites it with
/// `0x807C_85A0 + (*(this + 4) & 3) * 12`, whose four records are
/// `{0, -1, 0x8064_B6C0}`, `{0, -1, 0x8064_B6F0}`, `{0, -1, 0x8064_B720}` and
/// `{0, -1, 0x8064_B750}`; the dispatch below reproduces `0x802D_CBFC`
/// (negative index = literal function address).
pub unsafe fn execute_water_bubble_8064b660(this: usize) {
    vmethod0(this + 0x3B4, 0x1C);
    // observed: `addi r12,r31,1068` builds the `{self_adjust, index, table}`
    // record at `this + 0x42C` and `mr r3,r31` passes `this`. The static records
    // reached from `0x807C_85A0` all use `index = -1`, the literal-address form.
    let descriptor = this + 0x42C;
    let target = this.wrapping_add(ActUnk8064b1c0Descriptor::at(descriptor).unk_0() as usize);
    let index = DaAwaDescriptor::at(descriptor as usize).unk_4();
    let table = DaAwaDescriptor::at(descriptor as usize).unk_8() as usize;
    let function = if index < 0 {
        table
    } else {
        let slots = platform::read_u32(target + table) as usize;
        platform::read_u32(slots + index as usize) as usize
    };
    abi_call1!(function, target as u32);
    // observed: the shared actor step, called with `this` in r3.
    abi_call1!(0x8006_CD40, this);
}
