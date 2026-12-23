//! `daEnBossKoopaDemoCage_c`: 12 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c2a190Current};
use crate::game::layouts::{DBaseActor, DaEnBossKoopaDemoCage};
use crate::game::bosses::*;


/// Registers the three `daEnBossKoopaDemoCage_c` demo states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c29cc0`, address `0x80C29CC0`, size 812 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29cc0_FUN_80c29cc0.c`.
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Registers three 0x34-byte states with vtable `0x80C62CA4`, runner
/// `0x80C2A050` and factories `0x80C29650/60/70`; then runs the guarded table
/// initialization keyed by `0x80C6F088`.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - only three blocks, all exact and named.
pub unsafe fn register_cage_demo_states_80c29cc0() {
    // observed: s__daEnBossKoopaDemoCage_c__StateI_80c62c2b + 1
    register_state(crate::platform::rel(0x80C6EFD4), crate::platform::rel(0x80C62BC0), crate::platform::rel(0x80C62CA4), crate::platform::rel(0x80C29650), crate::platform::rel(0x80C2A050), crate::platform::rel(0x80C6EFC8), crate::platform::rel(0x80C62C2C));
    // observed: s_daEnBossKoopaDemoCage_c__StateID_80c62c54
    register_state(crate::platform::rel(0x80C6F014), crate::platform::rel(0x80C62BE4), crate::platform::rel(0x80C62CA4), crate::platform::rel(0x80C29660), crate::platform::rel(0x80C2A050), crate::platform::rel(0x80C6F008), crate::platform::rel(0x80C62C54));
    // observed: s_daEnBossKoopaDemoCage_c__StateID_80c62c7c
    register_state(crate::platform::rel(0x80C6F054), crate::platform::rel(0x80C62C08), crate::platform::rel(0x80C62CA4), crate::platform::rel(0x80C29670), crate::platform::rel(0x80C2A050), crate::platform::rel(0x80C6F048), crate::platform::rel(0x80C62C7C));

    // observed: one-time table initialization guarded by 0x80C6F088.
    if platform::read_u8(crate::platform::rel(0x80C6F088)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C628DC), platform::read_u32(crate::platform::rel(0x80C57E4Cusize)));
        platform::write_u32(crate::platform::rel(0x80C628E0), platform::read_u32(crate::platform::rel(0x80C57E4Cusize)));
        platform::write_u32(crate::platform::rel(0x80C628E4), platform::read_u32(crate::platform::rel(0x80C57E4Cusize)));
        platform::write_u32(crate::platform::rel(0x80C628E8), platform::read_u32(crate::platform::rel(0x80C57E58usize)));
        platform::write_u32(crate::platform::rel(0x80C628EC), platform::read_u32(crate::platform::rel(0x80C57E5Cusize)));
        platform::write_u32(crate::platform::rel(0x80C628F0), platform::read_u32(crate::platform::rel(0x80C57E4Cusize)));
        platform::write_u32(crate::platform::rel(0x80C628F4), platform::read_u32(crate::platform::rel(0x80C57E60usize)));
        platform::write_u32(crate::platform::rel(0x80C628F8), platform::read_u32(crate::platform::rel(0x80C57E64usize)));
        platform::write_u32(crate::platform::rel(0x80C628FC), platform::read_u32(crate::platform::rel(0x80C57E68usize)));
        platform::write_u8(crate::platform::rel(0x80C6F088), 1);
    }
}

// ---------------------------------------------------------------------------
// Model/animation loaders and constructors
// ---------------------------------------------------------------------------

/// Loads the Koopa-demo cage model and its animation.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c297a0`, address `0x80C297A0`, size 228 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c297a0_FUN_80c297a0.c`.
///
/// # Arguments
/// * `this` - cage actor; `+0x524` is a model setup context, `+0x544` receives
///   the BRRES handle, `+0x548` the model, and `+0x588` the animation.
///
/// # Side effects
/// Opens `g3d/cage_boss_koopa.brres` through `0x800DF180`, binds the
/// `cage_boss_koopa` model, and passes animation handle `0x80C628C0` to the
/// animation binder.
///
/// # Safety
/// `this` must point to a live actor with the fields through `+0x588`.
///
/// # Confidence
/// medium - addresses, strings and BRRES names are exact; field roles are
/// inferred from the model-loading call pattern.
pub unsafe fn load_cage_model_80c297a0(this: usize) {
    let a = this as u32;
    platform::call5(
        0x8006_90C0,
        a + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let handle = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80C6_28B0),
        crate::platform::rel(0x80C6_2894),
    );
    DaEnBossKoopaDemoCage::at(this).set_unk_544(handle);

    let model = platform::call2(0x8023_9E30, a + 0x544, crate::platform::rel(0x80C6_28B0));
    let mut params = crate::platform::GuestLocal::new( [0u32; 5]);
    params[0] = model;
    platform::call6(
        0x8016_9D90,
        a + 0x548,
        params.as_mut_ptr() as u32,
        a + 0x524,
        0x20,
        1,
        0,
    );
    platform::call1(0x8006_4BF0, a + 0x548);

    let mut anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x544, crate::platform::rel(0x80C6_28C0)));
    let mut model_again = crate::platform::GuestLocal::new( model);
    platform::call5(
        0x8016_50D0,
        a + 0x588,
        (model_again.as_mut_ptr() as *mut u32) as u32,
        (anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    platform::call1(0x8006_90E0, a + 0x524);
}

/// Koopa demo-cage state teardown runner (3 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c2a050`, address `0x80C2A050`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a050_FUN_80c2a050.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown and release calls as [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the demo-cage registrar.
pub unsafe fn forward_80c2a050(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Allocates `0x6B0` bytes and constructs a small actor.
///
/// Installs the class vtable `0x80C62900`, initializes the model context at
/// `+0x524`, clears the animation pointer `+0x544`, initializes the animation
/// objects at `+0x548` and `+0x588`, and initializes the object at `+0x5C4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c295c0`, address `0x80C295C0`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c295c0_FUN_80c295c0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocation plus four sub-object initializers.
///
/// # Safety
/// The allocator and the four `main.dol` initializers must be valid.
///
/// # Confidence
/// high - every call and store is literal.
pub unsafe fn da_en_boss_koopa_demo_cage_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x6B0) as usize;
    if this != 0 {
        platform::call1(0x8009_4E80, this as u32);
        platform::write_u32(this + DaEnBossKoopaDemoCage::OFFSET_VPTR, crate::platform::rel(0x80C6_2900));
        platform::call1(0x8006_9020, (this + DaEnBossKoopaDemoCage::OFFSET_ALLOCATOR) as u32);
        DaEnBossKoopaDemoCage::at(this).set_unk_544(0);
        platform::call1(0x8016_9CD0, (this + DaEnBossKoopaDemoCage::OFFSET_MODEL) as u32);
        platform::call1(0x8016_8D10, (this + DaEnBossKoopaDemoCage::OFFSET_ANIM) as u32);
        DaEnBossKoopaDemoCage::at(this).set_anim(crate::platform::rel(0x80C6_0960));
        platform::call1(0x8007_F7A0, (this + DaEnBossKoopaDemoCage::OFFSET_BG_COLLISION) as u32);
    }
    this
}

/// Rebuilds the actor matrix from the `+0xAC` position and the three `+0x100`
/// halfword angles.
///
/// The function seeds `+0x548` from `+0xDC`, copies the position and the angle
/// halfwords into a stack block, lets `0x80064AF0` adjust the position, builds
/// the matrix at `+0x7C` with `0x801C0BD0`, writes the three angles through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and publishes it to `+0x548`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c298f0`, address `0x80C298F0`, size 220 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c298f0_FUN_80c298f0.c`.
///
/// # Arguments
/// * `actor` - actor with the position, angle and matrix fields above.
///
/// # Side effects
/// Writes `+0x7C..` (matrix), `+0x548`, and the published transform.
///
/// # Safety
/// All actor fields and both transform objects must be live.
///
/// # Confidence
/// medium - the field copies, the angle order and the call order are literal;
/// the helper roles are inferred from the matrix/transform names.
pub unsafe fn rebuild_actor_matrix_80c298f0(actor: usize) {
    platform::call2(0x8016_A150, (actor + DaEnBossKoopaDemoCage::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [0u16; 4]);
    angles[0] = DBaseActor::at(actor).angle().x() as u16;
    angles[1] = DBaseActor::at(actor).angle().y() as u16;
    angles[2] = DBaseActor::at(actor).angle().z() as u16;

    platform::call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    call_fff_u(
        0x801C_0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_b = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_b[0] = angles[1];
    platform::call2(0x8016_EDD0, (actor + DBaseActor::OFFSET_MATRIX) as u32, angle_b.as_ptr() as u32);

    let mut angle_a = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_a[0] = angles[0];
    platform::call2(0x8016_ECB0, (actor + DBaseActor::OFFSET_MATRIX) as u32, angle_a.as_ptr() as u32);

    let mut angle_c = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_c[0] = angles[2];
    platform::call2(0x8016_EEF0, (actor + DBaseActor::OFFSET_MATRIX) as u32, angle_c.as_ptr() as u32);

    platform::call2(0x8016_A170, (actor + DaEnBossKoopaDemoCage::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(0x8016_A1A0, (actor + DaEnBossKoopaDemoCage::OFFSET_MODEL) as u32, 0);
}

/// Resolves five `+0x30` links and recurses on the next one.
///
/// Identical control flow to [`find_pending_chain_node_80c09ed0`]; this body is byte-identical to
/// `0x80C09ED0` in the analysis image.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a190`, address `0x80C2A190`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a190_FUN_80c2a190.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the five probes and the recursive tail are literal.
pub unsafe fn resolve_chain_probe_80c2a190(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c2a190Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_A190u32), || resolve_chain_probe_80c2a190(Rec80c2a190Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Identical control flow to [`compare_name_suffix_80c09fb0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a270`, address `0x80C2A270`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a270_FUN_80c2a270.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - the byte flow is literal; the string callees are inferred from
/// the same calling shape as [`compare_name_suffix_80c06a60`].
pub unsafe fn compare_name_suffix_80c2a270(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// --- Koopa demo cage: the three state-id factories (0x80C29650..0x80C29670) -

/// Returns the opaque Koopa demo-cage state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_cage_demo_states_80c29cc0`] calls it once while
/// registering `daEnBossKoopaDemoCage_c::StateID_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29650`, address `0x80C29650`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29650_FUN_80c29650.c`.
///
/// # Returns
/// `0x80377A04`, the word shared by all three cage entries.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c29650() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Koopa demo-cage state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_cage_demo_states_80c29cc0`] calls it once while
/// registering `daEnBossKoopaDemoCage_c::StateID_Magic` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29660`, address `0x80C29660`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29660_FUN_80c29660.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other two cage entries.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c29660() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Koopa demo-cage state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_cage_demo_states_80c29cc0`] calls it once while
/// registering `daEnBossKoopaDemoCage_c::StateID_Open` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29670`, address `0x80C29670`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29670_FUN_80c29670.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other two cage entries.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c29670() -> u32 {
    0x8037_7A04
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x780`-byte actor constructor [`da_en_boss_koopa_demo_kameck_c_class_init`]; the second
/// half [`call_interface_slot_24_80c2a360`] is `0x30` bytes further on.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a330`, address `0x80C2A330`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a330_FUN_80c2a330.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c2a330(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x780`-byte actor constructor [`da_en_boss_koopa_demo_kameck_c_class_init`]; the first
/// half [`call_interface_slot_18_80c2a330`] is `0x30` bytes earlier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a360`, address `0x80C2A360`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a360_FUN_80c2a360.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c2a360(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
