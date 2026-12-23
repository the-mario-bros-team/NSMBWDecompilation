//! `daEnBossKoopaDemoKameck_c`: 12 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c2c150Current};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DaEnBossKoopaDemoKameck};
use crate::game::bosses::*;


/// Loads the Kameck princess and Kameck models, their animations, damage
/// animation and broom.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c2a600`, address `0x80C2A600`, size 556 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a600_FUN_80c2a600.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r27,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Opens `g3d/kameck_princess.brres`,
/// `g3d/kameck.brres` and the broom sub-model, then sets up three animation
/// bindings. Also passes `0x30001` and `0` to vtable slot `+0x20` when the
/// `+0x590` object passes the `+0x08` test; the slot's meaning is unknown.
///
/// # Safety
/// `actor` must have the fields through `+0x67C`;
/// the object at `+0x590` must be valid when the predicate succeeds.
///
/// # Confidence
/// medium - strings and call sequence are exact; object fields are inferred.
pub unsafe fn load_kameck_models_80c2a600(actor: usize) {
    let a = actor as u32;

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
        crate::platform::rel(0x80C6_2D38),
        crate::platform::rel(0x80C6_2D1C),
    );
    DaEnBossKoopaDemoKameck::at(actor).set_unk_544(handle);

    let model = platform::call2(0x8023_9E30, a + 0x544, crate::platform::rel(0x80C6_2D38));
    let mut params = crate::platform::GuestLocal::new( [0u32; 9]);
    params[0] = model;
    platform::call6(
        0x8016_9D90,
        a + 0x54C,
        params.as_mut_ptr() as u32,
        a + 0x524,
        0x20,
        1,
        0,
    );
    platform::call1(0x8006_4C00, a + 0x54C);

    let mut anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x544, crate::platform::rel(0x80C6_2D48)));
    let mut model_again = crate::platform::GuestLocal::new( model);
    platform::call5(
        0x8016_50D0,
        a + 0x60C,
        (model_again.as_mut_ptr() as *mut u32) as u32,
        (anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    let mount_handle = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80C6_2D60),
        crate::platform::rel(0x80C6_2D4C),
    );
    DaEnBossKoopaDemoKameck::at(actor).set_unk_548(mount_handle);

    let mount_model = platform::call2(0x8023_9E30, a + 0x548, crate::platform::rel(0x80C6_2D60));
    let mut mount_params = crate::platform::GuestLocal::new( [0u32; 1]);
    mount_params[0] = mount_model;
    platform::call6(
        0x8016_9D90,
        a + 0x58C,
        mount_params.as_mut_ptr() as u32,
        a + 0x524,
        0x60,
        1,
        0,
    );
    platform::call1(0x8006_4C00, a + 0x58C);

    let mut rider = DaEnBossKoopaDemoKameck::at(actor).unk_590() as usize;
    let mut has_rider = false;
    if rider != 0 {
        let mut tag = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0u32);
        let slot = object_method(rider, 0x08);
        let matched = platform::call2(slot, rider as u32, (tag.as_mut_ptr() as *mut u32) as u32);
        if matched != 0 {
            has_rider = true;
        }
    }
    if !has_rider {
        rider = 0;
    }
    let rider_slot = object_method(rider, 0x20);
    platform::call3(rider_slot, rider as u32, 0x0003_0001, 0);

    let mut damage_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x548, crate::platform::rel(0x80C6_2D68)));
    let mut mount_model_again = crate::platform::GuestLocal::new( mount_model);
    platform::call5(
        0x8016_50D0,
        a + 0x644,
        (mount_model_again.as_mut_ptr() as *mut u32) as u32,
        (damage_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    let broom = platform::call2(0x8023_9E30, a + 0x548, crate::platform::rel(0x80C6_2D70));
    let mut broom_params = crate::platform::GuestLocal::new( [0u32; 1]);
    broom_params[0] = broom;
    platform::call6(
        0x8016_9D90,
        a + 0x5CC,
        broom_params.as_mut_ptr() as u32,
        a + 0x524,
        0x20,
        1,
        0,
    );
    platform::call1(0x8006_4C00, a + 0x5CC);

    let mut broom_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x548, crate::platform::rel(0x80C6_2D80)));
    let mut broom_model = crate::platform::GuestLocal::new( broom);
    platform::call5(
        0x8016_50D0,
        a + 0x67C,
        (broom_model.as_mut_ptr() as *mut u32) as u32,
        (broom_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    platform::call1(0x8006_90E0, a + 0x524);
}

/// Constructs the `0x780`-byte actor and registers its two
/// embedded arrays.
///
/// The object receives vtable `0x80C62F70` at `+0x60`, the model holder at
/// `+0x524`, a cleared `+0x544`/`+0x548`, a `0x40`-stride array at `+0x54C`
/// with `0x80169CD0`/`0x80169D20`, and a `0x38`-stride array at `+0x60C` with
/// [`init_kameck_element_80c2a460`]/`0x80C1C840`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a390`, address `0x80C2A390`, size 204 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a390_FUN_80c2a390.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0(0x780)` fails.
///
/// # Side effects
/// Allocates `0x780` bytes and writes the vtable, model holder and two array
/// descriptors.
///
/// # Safety
/// The allocator and the array constructor pointers must be valid.
///
/// # Confidence
/// medium - the size, vtable, field offsets and array parameters are literal;
/// the base constructor `0x80094E80` loses its `this` in the export.
pub unsafe fn da_en_boss_koopa_demo_kameck_c_class_init() -> usize {
    let object = platform::call1(0x8016_28C0, 0x780) as usize;
    if object != 0 {
        // observed: the export prints `func_0x80094e80();`; the sibling
        // constructor 0x8066B010 passes the actor in r3.
        platform::call1(0x8009_4E80, object as u32);
        platform::write_u32(object + DaEnBossKoopaDemoKameck::OFFSET_VPTR, crate::platform::rel(0x80C6_2F70));
        platform::call1(0x8006_9020, (object + DaEnBossKoopaDemoKameck::OFFSET_ALLOCATOR) as u32);
        DaEnBossKoopaDemoKameck::at(object).set_unk_544(0);
        // observed: the export zeroes the single word at +0x548.
        let mut cursor = object + DaEnBossKoopaDemoKameck::OFFSET_UNK_548;
        while cursor < object + DaEnBossKoopaDemoKameck::OFFSET_UNK_54C {
            platform::write_u32(cursor, 0);
            cursor += 4;
        }
        platform::call5(
            0x802D_C9A0,
            (object + DaEnBossKoopaDemoKameck::OFFSET_UNK_54C) as u32,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            3,
        );
        platform::call5(
            0x802D_C9A0,
            (object + DaEnBossKoopaDemoKameck::OFFSET_UNK_60C) as u32,
            crate::platform::rel(0x80C2_A460),
            crate::platform::rel(0x80C1_C840),
            0x38,
            3,
        );
    }
    object
}

/// Element constructor for the `0x38`-stride array of [`da_en_boss_koopa_demo_kameck_c_class_init`].
///
/// Initialises the base object and installs vtable `0x80C60960` at `+0`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2a460`, address `0x80C2A460`, size 60 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2a460_FUN_80c2a460.c`.
///
/// # Arguments
/// * `element` - storage for one array element.
///
/// # Returns
/// `element`, matching the C.
///
/// # Side effects
/// Calls `0x80168D10` and writes the vtable at `+0`.
///
/// # Safety
/// `element` must be writable and aligned.
///
/// # Confidence
/// medium - the vtable and the returned pointer are literal; the export drops
/// the base-constructor receiver.
pub unsafe fn init_kameck_element_80c2a460(element: usize) -> usize {
    platform::call1(0x8016_8D10, element as u32);
    platform::write_u32(element, crate::platform::rel(0x80C6_0960));
    element
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c150`, address `0x80C2C150`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c150_FUN_80c2c150.c`.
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
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn resolve_chain_probe_80c2c150(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c2c150Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_C150u32), || resolve_chain_probe_80c2c150(Rec80c2c150Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c230`, address `0x80C2C230`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c230_FUN_80c2c230.c`.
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
/// medium - `0x802E1C40`/`0x802E1AB4` are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c2c230(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c010`, address `0x80C2C010`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c010_FUN_80c2c010.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c2c010(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits immediately
/// before the actor constructor [`da_en_boss_koopa_demo_peach_c_class_init`] (allocation size `0x768`). The sibling
/// [`call_interface_slot_24_80c2c320`] differs only in the hidden `r12` adjustment (`+0x24` there,
/// `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c2f0`, address `0x80C2C2F0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c2f0_FUN_80c2c2f0.c`.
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
pub unsafe fn call_interface_slot_18_80c2c2f0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits immediately
/// before the actor constructor [`da_en_boss_koopa_demo_peach_c_class_init`] (allocation size `0x768`). The sibling
/// [`call_interface_slot_18_80c2c2f0`] differs only in the hidden `r12` adjustment (`+0x18` there,
/// `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c320`, address `0x80C2C320`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c320_FUN_80c2c320.c`.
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
pub unsafe fn call_interface_slot_24_80c2c320(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first entry of the four-body run at
/// `0x80C2A4A0..0x80C2A4D0`; the byte shape is the same as [`return_data_80377a04_80c218d0`].
/// No decompiled caller or module relocation names the run.
///
/// # Original
/// - Ghidra: `FUN_80c2a4a0` at `0x80C2A4A0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2a4a0_FUN_80c2a4a0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word the export never
/// dereferences.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the 12-byte size matches
/// `functions.tsv`.
pub unsafe fn return_data_80377a04_80c2a4a0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` second entry of the four-body `0x80C2A4A0` run (see
/// [`return_data_80377a04_80c2a4a0`]).
///
/// # Original
/// - Ghidra: `FUN_80c2a4b0` at `0x80C2A4B0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2a4b0_FUN_80c2a4b0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c2a4b0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` third entry of the four-body `0x80C2A4A0` run (see
/// [`return_data_80377a04_80c2a4a0`]).
///
/// # Original
/// - Ghidra: `FUN_80c2a4c0` at `0x80C2A4C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2a4c0_FUN_80c2a4c0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c2a4c0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fourth and last entry of the run at
/// `0x80C2A4A0..0x80C2A4D0`. The next function is [`load_kameck_models_80c2a600`], `0x130`
/// bytes later, which fixes the run's upper boundary.
///
/// # Original
/// - Ghidra: `FUN_80c2a4d0` at `0x80C2A4D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2a4d0_FUN_80c2a4d0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c2a4d0() -> u32 {
    0x8037_7A04
}
