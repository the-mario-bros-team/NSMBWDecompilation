//! `daEnBossKoopaDemoPeach_c`: 16 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c2e290Current};
use crate::game::layouts::{DaEnBossKoopaDemoPeach};
use crate::game::bosses::*;


/// Per-frame handler that steps two embedded controllers and fires a state
/// notification when the `+0x588` clip has finished.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2cc60`, address `0x80C2CC60`, size 152 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2cc60_FUN_80c2cc60.c`.
///
/// # Arguments
/// * `actor` - actor with the animation pair `+0x548`/`+0x5C0` and the clip
///   object `+0x588`.
///
/// # Side effects
/// Steps both controllers, tests `0x80169020(+0x588)` and
/// `0x80166F20(+0x5C0, 0)`, writes the "done" byte `+0x634 = 1`, and sends
/// the state descriptor `0x80C6F1B0` through class slot `+0xD4`.
///
/// # Safety
/// Both controller objects and the class vtable must be initialized.
///
/// # Confidence
/// high - every slot, offset and store is literal.
pub unsafe fn da_en_boss_koopa_demo_peach_execute_state_call(actor: usize) {
    vcall1(actor + DaEnBossKoopaDemoPeach::OFFSET_MODEL, 0x1C, (actor + DaEnBossKoopaDemoPeach::OFFSET_MODEL) as u32);
    vcall1(actor + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM, 0x14, (actor + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM) as u32);

    if platform::call1(0x8016_9020, (actor + DaEnBossKoopaDemoPeach::OFFSET_CHR_ANIM) as u32) != 0
        && platform::call2(0x8016_6F20, (actor + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM) as u32, 0) != 0
    {
        DaEnBossKoopaDemoPeach::at(actor).set_unk_634(1);
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_F1B0));
    }
}


/// Loads the `peach` body model and binds the `cage_wait` clip.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c5d0`, address `0x80C2C5D0`, size 276 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c5d0_FUN_80c2c5d0.c`.
///
/// # Arguments
/// * `actor` - actor with the model context at `+0x524`, model at `+0x544`,
///   animation at `+0x548`, and the two animation tracks at `+0x588`/`+0x5C0`.
///
/// # Side effects
/// Creates the `0x524` context, loads `g3d/peach.brres` (`0x80C633F0`) from
/// archive `peach` (`0x80C63400`), creates the model and animation objects and
/// binds the clip `cage_wait` (`0x80C63408`) to both `+0x588` and `+0x5C0`.
///
/// # Safety
/// The archive manager at `0x8042A038` and every created object must be valid.
///
/// # Confidence
/// high - the archive/model/clip strings and every object call are literal.
pub unsafe fn load_peach_model_80c2c5d0(actor: usize) {
    platform::call5(
        0x8006_90C0,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let model = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80C6_3400), // observed: "peach"
        crate::platform::rel(0x80C6_33F0), // observed: "g3d/peach.brres"
    );
    DaEnBossKoopaDemoPeach::at(actor).set_res_file(model);

    let handle = platform::call2(0x8023_9E30, (actor + DaEnBossKoopaDemoPeach::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_3400));
    let mut anim_word = crate::platform::GuestLocal::new( [handle]);
    platform::call6(
        0x8016_9D90,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_MODEL) as u32,
        anim_word.as_mut_ptr() as u32,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32,
        0x23,
        1,
        0,
    );
    platform::call1(0x8006_4BD0, (actor + DaEnBossKoopaDemoPeach::OFFSET_MODEL) as u32);

    let clip = platform::call2(
        0x8023_A0B0,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_3408), // observed: "cage_wait"
    );
    let mut model_word = crate::platform::GuestLocal::new( handle);
    let mut clip_word = crate::platform::GuestLocal::new( clip);
    platform::call5(
        0x8016_50D0,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_CHR_ANIM) as u32,
        (model_word.as_mut_ptr() as *mut u32) as u32,
        (clip_word.as_mut_ptr() as *mut u32) as u32,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32,
        0,
    );

    let clip2 = platform::call2(
        0x8023_A200,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_3408),
    );
    let mut model_word2 = crate::platform::GuestLocal::new( handle);
    let mut clip_word2 = crate::platform::GuestLocal::new( clip2);
    platform::call6(
        0x8016_6830,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM) as u32,
        (model_word2.as_mut_ptr() as *mut u32) as u32,
        (clip_word2.as_mut_ptr() as *mut u32) as u32,
        (actor + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32,
        0,
        1,
    );
    platform::call1(0x8006_90E0, (actor + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32);
}

/// Allocates `0x768` bytes and constructs a medium actor.
///
/// Installs the class vtable `0x80C634E8`, initializes the model context at
/// `+0x524`, clears `+0x544`, initializes the animation objects at `+0x548` and
/// `+0x588`, initializes the `0x803295D8`/`0x80329548` object at `+0x5C0`, and
/// registers a single `0x128`-element controller at `+0x638`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c350`, address `0x80C2C350`, size 216 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c350_FUN_80c2c350.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocation, five sub-object initializers and one controller registration.
///
/// # Safety
/// The allocator and the `main.dol` initializers must be valid.
///
/// # Confidence
/// high - every call argument, vtable and offset is literal.
pub unsafe fn da_en_boss_koopa_demo_peach_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x768) as usize;
    if this != 0 {
        platform::call1(0x8009_4E80, this as u32);
        platform::write_u32(this + DaEnBossKoopaDemoPeach::OFFSET_VPTR, crate::platform::rel(0x80C6_34E8));
        platform::call1(0x8006_9020, (this + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_524) as u32);
        DaEnBossKoopaDemoPeach::at(this).set_res_file(0);
        platform::call1(0x8016_9CD0, (this + DaEnBossKoopaDemoPeach::OFFSET_MODEL) as u32);
        platform::call1(0x8016_8D10, (this + DaEnBossKoopaDemoPeach::OFFSET_CHR_ANIM) as u32);
        platform::write_u32(this + DaEnBossKoopaDemoPeach::OFFSET_CHR_ANIM, crate::platform::rel(0x80C6_0960));
        platform::write_u32(this + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM, 0x8032_95D8);
        DaEnBossKoopaDemoPeach::at(this).set_unk_5c4(0);
        DaEnBossKoopaDemoPeach::at(this).set_unk_5c8(0);
        platform::call1(0x8016_A5E0, (this + DaEnBossKoopaDemoPeach::OFFSET_ALLOCATOR_5CC) as u32);
        platform::write_u32(this + DaEnBossKoopaDemoPeach::OFFSET_TEX_PAT_ANIM, 0x8032_9548);
        DaEnBossKoopaDemoPeach::at(this).set_unk_5e8(0);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossKoopaDemoPeach::OFFSET_UNK_638) as u32,
            crate::platform::rel(0x80C0_A250usize) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            1,
        );
    }
    this
}

/// Dispatches slot `+0x14` of the `+0x548` sub-object and reports success.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c8a0`, address `0x80C2C8A0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c8a0_FUN_80c2c8a0.c`.
///
/// # Arguments
/// * `this` - owner of the sub-object at `+0x548`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call on the `+0x548` sub-object.
///
/// # Safety
/// The sub-object at `+0x548` must hold a valid vtable.
///
/// # Confidence
/// medium - the slot and return value are literal; the export drops the
/// receiver, which is supplied as `this + 0x548` from the dispatch shape.
pub unsafe fn forward_to_vcall1_80c2c8a0(this: usize) -> u32 {
    vcall1(this + DaEnBossKoopaDemoPeach::OFFSET_MODEL, 0x14, (this + DaEnBossKoopaDemoPeach::OFFSET_MODEL) as u32);
    1
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e290`, address `0x80C2E290`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e290_FUN_80c2e290.c`.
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
pub unsafe fn resolve_chain_probe_80c2e290(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c2e290Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_E290u32), || resolve_chain_probe_80c2e290(Rec80c2e290Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e370`, address `0x80C2E370`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e370_FUN_80c2e370.c`.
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
pub unsafe fn compare_name_suffix_80c2e370(object: usize, name: usize) -> bool {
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
/// `FUN_80c2e150`, address `0x80C2E150`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e150_FUN_80c2e150.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c2e150(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Runs `0x80161E30` and reports success.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2c8d0`, address `0x80C2C8D0`, size 36 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2c8d0_FUN_80c2c8d0.c`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One call to `0x80161E30` with no modelled arguments. Its role is unknown;
/// the export prints it without inputs, so the argument registers are
/// inherited from the caller.
///
/// # Safety
/// The caller must supply whatever `0x80161E30` expects.
///
/// # Confidence
/// medium - the call and the constant result are literal; the callee's
/// inputs are not modelled.
pub unsafe fn forward_to_return_1_80c2c8d0() -> i32 {
    platform::call0(0x8016_1E30);
    1
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the W4 flying-boss destructor pair; it sits
/// immediately before the `0xD98`-allocation factory [`da_en_boss_koopa_jr_a_c_class_init`] and the W4
/// constructor [`da_en_boss_koopa_jr_a_da_en_boss_koopa_jr_a_c`]. The sibling [`call_interface_slot_24_80c2e460`] differs only in
/// the hidden `r12` adjustment (`+0x24` there, `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e430`, address `0x80C2E430`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e430_FUN_80c2e430.c`.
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
pub unsafe fn call_interface_slot_18_80c2e430(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the W4 flying-boss destructor pair; it sits
/// immediately before the `0xD98`-allocation factory [`da_en_boss_koopa_jr_a_c_class_init`] and the W4
/// constructor [`da_en_boss_koopa_jr_a_da_en_boss_koopa_jr_a_c`]. The sibling [`call_interface_slot_18_80c2e430`] differs only in
/// the hidden `r12` adjustment (`+0x18` there, `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e460`, address `0x80C2E460`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e460_FUN_80c2e460.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80c2e460(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first entry of the six-body run at
/// `0x80C2C430..0x80C2C480`; the byte shape is the same as [`return_data_80377a04_80c218d0`].
/// No decompiled caller or module relocation names the run.
///
/// # Original
/// - Ghidra: `FUN_80c2c430` at `0x80C2C430` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c430_FUN_80c2c430.c`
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
pub unsafe fn return_data_80377a04_80c2c430() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` second entry of the six-body `0x80C2C430` run (see
/// [`return_data_80377a04_80c2c430`]).
///
/// # Original
/// - Ghidra: `FUN_80c2c440` at `0x80C2C440` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c440_FUN_80c2c440.c`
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
pub unsafe fn return_data_80377a04_80c2c440() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` third entry of the six-body `0x80C2C430` run (see
/// [`return_data_80377a04_80c2c430`]).
///
/// # Original
/// - Ghidra: `FUN_80c2c450` at `0x80C2C450` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c450_FUN_80c2c450.c`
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
pub unsafe fn return_data_80377a04_80c2c450() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fourth entry of the six-body `0x80C2C430` run (see
/// [`return_data_80377a04_80c2c430`]).
///
/// # Original
/// - Ghidra: `FUN_80c2c460` at `0x80C2C460` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c460_FUN_80c2c460.c`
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
pub unsafe fn return_data_80377a04_80c2c460() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fifth entry of the six-body `0x80C2C430` run (see
/// [`return_data_80377a04_80c2c430`]).
///
/// # Original
/// - Ghidra: `FUN_80c2c470` at `0x80C2C470` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c470_FUN_80c2c470.c`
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
pub unsafe fn return_data_80377a04_80c2c470() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` sixth and last entry of the run at
/// `0x80C2C430..0x80C2C480`. The next function is [`load_peach_model_80c2c5d0`], `0x150`
/// bytes later, which fixes the run's upper boundary.
///
/// # Original
/// - Ghidra: `FUN_80c2c480` at `0x80C2C480` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2c480_FUN_80c2c480.c`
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
pub unsafe fn return_data_80377a04_80c2c480() -> u32 {
    0x8037_7A04
}
