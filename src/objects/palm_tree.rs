//! `daPalmTree_c`: 27 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Registers the two `daPeachCastleBlock_c` states.
///
/// The `StateID_Wa...` descriptor at `0x80830144` uses vtable `0x80809EB4`,
/// destructor `0x80720290`, and receives a tenth word at `+0x30` from
/// `0x8071F940` (a constant getter returning `0x80377A04`). The `StateID_Hi...`
/// descriptor at `0x80830188` uses vtable `0x80809EE8` and destructor
/// `0x80720230`.
///
/// # Original
/// `FUN_80720050`, `0x80720050`, 476 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720050_FUN_80720050.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8071F940`, builds two state-name objects and links them. The
/// `0x802DCD70`/`0x802DCDBC` save/restore thunk is omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - both state tables and the extra `+0x30` word are explicit.
pub unsafe fn fn_80720050() {
    // observed: 0x8071F940 is a two-instruction constant getter returning
    // 0x80377A04; it is called to preserve the original call.
    let extra = call0_ret(crate::platform::rel(0x8071_F940));
    register_state_desc(
        crate::platform::rel(0x8083_0144),
        crate::platform::rel(0x8080_9E68),
        crate::platform::rel(0x8080_9EB4),
        crate::platform::rel(0x8080_9E20),
        crate::platform::rel(0x8072_0290),
        crate::platform::rel(0x8083_0138),
    );
    // observed: the C writes this tenth parameter word after the nine copied
    // parameters, at descriptor +0x30.
    platform::write_u32(crate::platform::rel(0x8083_0174), extra);
    register_state_desc(
        crate::platform::rel(0x8083_0188),
        crate::platform::rel(0x8080_9E8C),
        crate::platform::rel(0x8080_9EE8),
        crate::platform::rel(0x8080_9E44),
        crate::platform::rel(0x8072_0230),
        crate::platform::rel(0x8083_0178),
    );
}

/// Destroys one registered `daPeachCastleBlock_c` state object.
///
/// # Original
/// `FUN_80720290`, `0x80720290`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80720290_FUN_80720290.c`.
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
pub unsafe fn fn_80720290(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates `0x560` bytes and constructs the `obj_yashi` actor whose vtable
/// is `0x80809A04`.
///
/// # Original
/// `FUN_8071EC20`, `0x8071EC20`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071ec20_FUN_8071ec20.c`.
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
/// `0x80168D10` and `0x802DC9A0`; writes `+0x60`, `+0x394`, `+0x3B0`,
/// `+0x3B4`, `+0x3F4`, `+0x42C`, `+0x430` and `+0x434`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation and every store are explicit; the class name is
/// `// inferred:` from the adjacent `obj_yashi` loader.
pub unsafe fn fn_8071ec20() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x560) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x8080_9A04));
        abi_call1!(0x8006_9020, object + 0x394);
        platform::write_u32(object + 0x3B0, 0);
        abi_call1!(0x8016_9CD0, object + 0x3B4);
        abi_call1!(0x8016_8D10, object + 0x3F4);
        platform::write_u32(object + 0x3F4, crate::platform::rel(0x807E_3E98));
        platform::write_u32(object + 0x42C, crate::platform::rel(0x8080_9AD8));
        platform::write_u32(object + 0x430, object as u32);
        // unknown: 0x802DC9A0 builds a callback table (stride 0x60, 3 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x434,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            3
        );
    }
    object
}

/// Loads the `obj_yashi` BRRES, its model and its wait animation.
///
/// # Original
/// `FUN_8071EDB0`, `0x8071EDB0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071edb0_FUN_8071edb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_yashi_808099f8` from `s_g3d_obj_yashi_brres_808099e4`, binds
/// the `obj_yashi_wait` clip at `+0x3F4`, writes `+0x3B0` and `+0x3B4`, and
/// sets playback from `0x807CD050`/`0x807CD080`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - the strings, the pointer global at `0x807CD064` and both float
/// constants are explicit.
pub unsafe fn fn_8071edb0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_99F8u32),
        crate::platform::rel(0x8080_99E4u32)
    );
    platform::write_u32(actor + 0x3B0, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3B0, crate::platform::rel(0x8080_99F8u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);

    // observed: the C passes the pane-name pointer stored at 0x807CD064.
    let pane = platform::read_u32(crate::platform::rel(0x807C_D064));
    let animation = abi_call2!(0x8023_A0B0, actor + 0x3B0, pane);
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
    let mut clip = crate::platform::GuestLocal::new( [animation]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x3F4,
        actor + 0x3B4,
        clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D050)),
        (actor + 0x3B4) as u32,
        (actor + 0x3F4) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D080)),
        (actor + 0x3F4) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Loads `g3d/block_otehon.brres` and its single pane.
///
/// # Original
/// `FUN_8071FC40`, `0x8071FC40`, 332 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071fc40_FUN_8071fc40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - otehon block object; accessor `+0x698`, resource `+0x6B4`,
///   model `+0x6B8`, magic `+0x738`, binding `+0x73C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `block_otehon` with priority `0x23`, attaches the
/// magic pane, starts it at `0x807CD0D0` and `0x807CD0C0`, then releases the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn fn_8071fc40(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x698,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9B14u32),
        crate::platform::rel(0x8080_9AFCu32)
    );
    platform::write_u32(actor + 0x6B4, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x6B4, crate::platform::rel(0x8080_9B14u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x6B8,
        model_binding.as_mut_ptr() as u32,
        actor + 0x698,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + 0x6B8);

    let magic = abi_call2!(0x8023_A270, actor + 0x6B4, crate::platform::rel(0x8080_9B14u32));
    platform::write_u32(actor + 0x738, magic);
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + 0x73C,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + 0x698,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x738)]);
    abi_call5!(
        0x8016_7800,
        actor + 0x73C,
        actor + 0x6B8,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x6B8, 0x18, (actor + 0x73C) as u32);
    call_f32_u32x2(
        0x8016_7B20,
        platform::read_f32(crate::platform::rel(0x807C_D0D0)),
        (actor + 0x73C) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_D0C0)),
        (actor + 0x73C) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x698);
}

// ---------------------------------------------------------------------------
// Wave 54: `0x8072` bucket, helper tail of the Peach-castle block family
// (0x80720230..0x80721020)
// ---------------------------------------------------------------------------

/// Releases a Peach-castle block-family object when the caller asks for it.
///
/// # Original
/// - Ghidra: `FUN_80720230` at `0x80720230` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720230_FUN_80720230.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `free` - positive when the storage should go back to the allocator.
///
/// # Returns
/// `this`, so a delete chain can keep using the handle.
///
/// # Side effects
/// `0x8015F800(this, 0)` runs the destructor chain; `0x802B9280(this)` frees the
/// block when `free > 0`. This is the same shape as [`fn_80720290`], the state
/// cleanup registered beside it.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the null guard, both calls and the return value are literal.
pub unsafe fn fn_80720230(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Resets the four 0x60-byte animation records at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_8071f290` at `0x8071F290` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f290_FUN_8071f290.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAE80` on each record.
///
/// # Safety
/// `this+0x434..+0x554` must hold four live 0x60-byte records.
///
/// # Confidence
/// high - the loop head, stride and bound are literal.
pub unsafe fn fn_8071f290(this: usize) {
    let mut record = this + 0x434;
    while record < this + 0x554 {
        abi_call1!(0x800D_AE80, record);
        record += 0x60;
    }
}

/// Runs the `+0x0C` virtual of the four 0x60-byte records at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_8071f2e0` at `0x8071F2E0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f2e0_FUN_8071f2e0.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x0C` virtual of each record with the record as `this`.
///
/// # Safety
/// Each record must carry a live vtable.
///
/// # Confidence
/// high - the `lwz r12,0(r31)` / `lwz r12,12(r12)` / `bcctr` sequence repeats
/// for each of the four records.
pub unsafe fn fn_8071f2e0(this: usize) {
    let mut record = this + 0x434;
    while record < this + 0x554 {
        vmethod0(record, 0xC);
        record += 0x60;
    }
}

/// Tears down the four 0x60-byte records at `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_8071f340` at `0x8071F340` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f340_FUN_8071f340.c`
///
/// # Arguments
/// * `this` - object owning the record array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DAED0` on each record.
///
/// # Safety
/// `this+0x434..+0x554` must hold four live 0x60-byte records.
///
/// # Confidence
/// high - the loop head, stride and bound are literal.
pub unsafe fn fn_8071f340(this: usize) {
    let mut record = this + 0x434;
    while record < this + 0x554 {
        abi_call1!(0x800D_AED0, record);
        record += 0x60;
    }
}

/// Places the actor transform and binds the `+0x3B4` sub-object to it.
///
/// # Original
/// - Ghidra: `FUN_8071f050` at `0x8071F050` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f050_FUN_8071f050.c`
///
/// # Arguments
/// * `this` - actor with `+0x7C` transform, `+0xAC..+0xB4` position, `+0xDC`
///   scale vector and the `+0x3B4` sub-object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016A170`, `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `this` must be a live actor with a live sub-object at `+0x3B4`.
///
/// # Confidence
/// high - the four arguments of `0x801C0BD0` are the three position floats and
/// the `+0x7C` destination pointer; every other call is a literal pair.
pub unsafe fn fn_8071f050(this: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    abi_call2!(0x8016_A170, this + 0x3B4, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x3B4, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x3B4, 0);
}

/// Runs the four per-frame resets of the tall actor.
///
/// # Original
/// - Ghidra: `FUN_8071faa0` at `0x8071FAA0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071faa0_FUN_8071faa0.c`
///
/// # Arguments
/// * `this` - actor with the `+0x394`/`+0x73C` sub-objects and the `+0x534`
///   payload.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls the `+0x10` virtual of `this+0x394`, `0x8007FDA0(this+0x534)`,
/// `0x8071FB70(this)`, `0x800217B0(this)` and the `+0x14` virtual of
/// `this+0x73C`.
///
/// # Safety
/// `this` must be a live actor with both sub-objects.
///
/// # Confidence
/// high - all five call sites and their `r3` values are literal; the first
/// `0x8071FB70` target is still untranslated, so it is an `abi` call.
pub unsafe fn fn_8071faa0(this: usize) -> u32 {
    vmethod0(this + 0x394, 0x10);
    abi_call1!(0x8007_FDA0, this + 0x534);
    abi_call1!(crate::platform::rel(0x8071_FB70), this);
    abi_call1!(0x8002_17B0, this);
    vmethod0(this + 0x73C, 0x14);
    1
}

/// Tail-calls vtable slot `+0x14` on the `+0x6B8` sub-object.
///
/// # Original
/// - Ghidra: `FUN_8071fb10` at `0x8071FB10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb10_FUN_8071fb10.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x6B8`.
///
/// # Returns
/// The callee's return value; the export's `return 1` is the truncated tail
/// branch, not a literal store.
///
/// # Side effects
/// Whatever slot `+0x14` does.
///
/// # Safety
/// `+0x6B8` must be a live interface object.
///
/// # Confidence
/// high - `lwzu r12,0x6B8(r3)` then slot `+0x14` then `bctr`.
pub unsafe fn fn_8071fb10(this: usize) -> u32 {
    vmethod0(this + 0x6B8, 0x14)
}

/// Runs the `+0x534` reset and reports success.
///
/// # Original
/// - Ghidra: `FUN_8071fb40` at `0x8071FB40` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb40_FUN_8071fb40.c`
///
/// # Arguments
/// * `this` - object with the `+0x534` sub-object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x8007F950(this + 0x534)`.
///
/// # Safety
/// The `+0x534` object must be live.
///
/// # Confidence
/// high - one call and `li r3,1`.
pub unsafe fn fn_8071fb40(this: usize) -> u32 {
    abi_call1!(0x8007_F950, this + 0x534);
    1
}

/// Rebuilds the `+0x7C` transform from the `+0xAC` position and three signed
/// `i16` angles, then attaches it to the `+0x6B8` interface.
///
/// # Original
/// - Ghidra: `FUN_8071fb70` at `0x8071FB70` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071fb70_FUN_8071fb70.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC`, three `i16` angles
///   `+0x100..+0x104`, transform `+0x7C`, interface `+0x6B8`, alternate matrix
///   `+0xDC` and gate byte `+0x7A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064AF0` to build a vector, `0x801C0BD0` to write the transform,
/// `0x8016EDD0` to store the pitch, and when `+0x7A5` is clear the three
/// `0x8016A1xx` interface updates.
///
/// # Safety
/// The interface and transform storage must be live.
///
/// # Confidence
/// medium - all 51 words decode; the called vector/transform helpers are
/// identified by address only.
pub unsafe fn fn_8071fb70(this: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 0x20]);
    let base = scratch.as_mut_ptr() as usize;
    platform::write_f32(base + 0x14, platform::read_f32(this + 0xAC));
    platform::write_f32(base + 0x18, platform::read_f32(this + 0xB0));
    platform::write_f32(base + 0x1C, platform::read_f32(this + 0xB4));
    platform::write_u16(base + 0x0C, platform::read_u16(this + 0x100));
    platform::write_u16(base + 0x0E, platform::read_u16(this + 0x102));
    platform::write_u16(base + 0x10, platform::read_u16(this + 0x104));
    abi_call3!(0x8006_4AF0, base + 0x14, base + 0x0C, 1);
    let x = platform::read_f32(base + 0x14);
    // `fadds f2,f2,f0`: the constant is added, not multiplied.
    let y = platform::read_f32(crate::platform::rel(0x807C_D0CC)) + platform::read_f32(base + 0x18);
    let z = platform::read_f32(base + 0x1C);
    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + 0x7C) as u32);
    platform::write_u16(base + 0x08, platform::read_u16(base + 0x0E));
    abi_call2!(0x8016_EDD0, this + 0x7C, base + 0x08);
    if platform::read_u8(this + 0x7A5) == 0 {
        abi_call2!(0x8016_A170, this + 0x6B8, this + 0x7C);
        abi_call2!(0x8016_A150, this + 0x6B8, this + 0xDC);
        abi_call2!(0x8016_A1A0, this + 0x6B8, 0);
    }
}

/// Tail-calls slot `+0x14` on the `+0x3B4` interface.
///
/// # Original
/// - Ghidra: `FUN_8071f780` at `0x8071F780` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f780_FUN_8071f780.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x3B4`.
///
/// # Returns
/// The callee's return value; the export's `return 1` is the truncated tail.
///
/// # Side effects
/// Whatever slot `+0x14` does.
///
/// # Safety
/// `+0x3B4` must be a live interface with a valid `+0x14` slot.
///
/// # Confidence
/// high - `lwzu r12,0x3B4(r3)` then slot `+0x14` then `bctr`.
pub unsafe fn fn_8071f780(this: usize) -> u32 {
    vmethod0(this + 0x3B4, 0x14)
}

/// Runs `0x8071F340` and reports success.
///
/// # Original
/// - Ghidra: `FUN_8071f7b0` at `0x8071F7B0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f7b0_FUN_8071f7b0.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls the `0x8071F340` body.
///
/// # Safety
/// `0x8071F340` must accept `this`.
///
/// # Confidence
/// high - one call, `li r3,1`, `blr`.
pub unsafe fn fn_8071f7b0(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x8071_F340), this);
    1
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8071f940` at `0x8071F940` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f940_FUN_8071f940.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn fn_8071f940() -> u32 {
    0x8037_7A04
}

/// Builds the three collision records of the object at `+0x434`, `+0x494` and
/// `+0x4F4`.
///
/// This is the initialiser that pairs with the four-record walkers
/// [`fn_8071f290`]/[`fn_8071f2e0`]/[`fn_8071f340`]. Each of the three records
/// is a `0x60`-byte collision/transform block built by `0x800DB180` from five
/// floats and five words; the fourth record at `+0x554` is not touched here.
/// After each build the record's `+0x47` byte is set to `10` and its `+0x3C`
/// word to a fixed id (`0x20D80`, `0x20900`, `0x20480`).
///
/// # Original
/// - Ghidra: `FUN_8071f120` at `0x8071F120` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f120_FUN_8071f120.c`
///
/// # Arguments
/// * `this` - live actor; records `+0x434..+0x554`.
/// * `value` - forwarded in `f1` of the first build only; the shipped body
///   saves the incoming `f1` in `f29` (`fmr f29,f1`) and passes it as the third
///   float of the `+0x434` record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `0x800DB180` builds, three byte stores and three word stores. The
/// `cos(0x2000 * 1/256)` computed at `0x8071F174`/`0x8071F178` gives
/// `4.0 + 16.0 / cos` (f30), used by the second and third builds.
///
/// # Safety
/// `this` must be a live actor with `0x554 + 0x60` writable bytes.
///
/// # Confidence
/// high - the prologue `psq_l` is a plain `GQR3` unsigned-16 sample of the
/// stack word `0x2000` (so `8192.0`), every float operand (`0.0`, `-96.0`,
/// `16.0`, `4.0`, `-96.0 + value`, `4.0 + 16.0 / cos` and the three `fneg`s)
/// and all six field stores were read from the raw words.
pub unsafe fn fn_8071f120(this: usize, value: f32) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_D050)); // 0.0
    let sixteen = platform::read_f32(crate::platform::rel(0x807C_D084)); // 16.0
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_D088)); // 0.00390625
    let four = platform::read_f32(crate::platform::rel(0x807C_D08C)); // 4.0
    let minus_96 = platform::read_f32(crate::platform::rel(0x807C_D090)); // -96.0

    // observed: the fixed 0x2000 sample times 1/256 = 32.0 is fed to the
    // 0x80237C40 cosine; `fdivs f5,f2,f1` / `fadds f30,f0,f5` keep
    // `4.0 + 16.0 / cos` in f30 for the other two builds.
    let cos = f32_of_f32(0x8023_7C40, inverse256 * 8192.0f32);
    let reach = four + sixteen / cos;

    let record = this + 0x434;
    call_f32x5_u32x5(
        0x800D_B180,
        zero,
        minus_96,
        value,
        sixteen,
        -sixteen,
        record as u32,
        this as u32,
        0,
        1,
        0,
    );
    platform::write_u8(record + 0x47, 10);
    platform::write_u32(record + 0x3C, 0x20D80);

    // observed: `fadds f2,f0,f29` is `-96.0 + value`; f3/f5 are `0.0` and f4
    // is the `4.0 + 16.0 / cos` kept in f30.
    call_f32x5_u32x5(
        0x800D_B180,
        sixteen,
        minus_96 + value,
        zero,
        reach,
        zero,
        (this + 0x494) as u32,
        this as u32,
        0xFFFF_E000,
        1,
        0,
    );
    platform::write_u8(record + 0xA7, 10);
    platform::write_u32(record + 0x9C, 0x20900);

    call_f32x5_u32x5(
        0x800D_B180,
        -sixteen,
        minus_96 + value,
        zero,
        zero,
        -reach,
        (this + 0x4F4) as u32,
        this as u32,
        0x2000,
        1,
        0,
    );
    platform::write_u8(record + 0x107, 10);
    platform::write_u32(record + 0xFC, 0x20480);
}

/// Ticks the four per-player cooldowns and returns the mask of the actors that
/// currently hold a usable interface id.
///
/// # Original
/// - Ghidra: `FUN_8071f390` at `0x8071F390` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f390_FUN_8071f390.c`
///
/// # Arguments
/// * `this` - interface owner; cooldown bytes `+0x558..+0x55C`, three child
///   blocks of `0x60` bytes from `+0x434` to `+0x554`, each with a node list at
///   `+0x10` and the next link at `+0xC`.
/// * `out` - pointer that is set to `1` the first time an actor passes
///   `0x80056CF0(actor, 0x1C)` while its cooldown byte is clear.
///
/// # Returns
/// The accumulated player mask: bits `0..3` from the actors whose virtual
/// `+0x6C` id is below `4`, bit `0x10` when a kind-`2` actor reports an id of
/// `4` or more.
///
/// # Side effects
/// Decrements the non-zero cooldown bytes, writes `*out = 1` and arms the
/// cooldown byte to `4`.
///
/// # Safety
/// `this` must be live through `+0x55C`; every node in the three blocks must
/// reference a live actor with a valid vtable at `+0x60`, and `out` must be
/// writable.
///
/// # Confidence
/// high - the two loops, the `0x60` stride, the `0x558`/`0x554`/`0x434`
/// boundaries, the `0x6C` virtual slot of the `+0x60` vtable and the
/// `0x8013AAA0`/`0x8012DBE0`/`0x80056CF0` calls are literal. The ids are
/// `lbz` + `extsb`, so the `< 4` tests are unsigned compares and the mask shift
/// only runs for `0..3`. `0x802DCD5C`/`0x802DCDA8` are the `_savegpr`/
/// `_restgpr` helpers and are not emitted; the mask reaches `r3` through the
/// restore helper, which is why Ghidra prints it as an argument.
pub unsafe fn fn_8071f390(this: usize, out: usize) -> u32 {
    let mut cooldown = this + 0x558;
    while cooldown < this + 0x55C {
        let value = platform::read_u8(cooldown);
        if value != 0 {
            platform::write_u8(cooldown, value - 1);
        }
        cooldown += 1;
    }

    let mut mask = 0u32;
    let mut block = this + 0x434;
    while block < this + 0x554 {
        let mut node = platform::read_u32(block + 0x10) as usize;
        while node != 0 {
            let actor = platform::read_u32(node + 4) as usize;
            let mut index = 0i32;
            let mut selected = 0usize;
            let kind = platform::read_u8(actor + 0x38C);
            if kind == 1 {
                index = platform::read_u8(actor_method0(actor, 0x6C) as usize) as i8 as i32;
                if (index as u32) < 4 && abi_call1!(0x8013_AAA0, actor as u32) == 0 {
                    mask |= 1u32 << index;
                    selected = actor;
                    let other = abi_call1!(0x8012_DBE0, actor as u32) as usize;
                    if other != 0 {
                        let other_index =
                            platform::read_u8(actor_method0(other, 0x6C) as usize) as i8 as i32;
                        if (other_index as u32) < 4 {
                            mask |= 1u32 << other_index;
                        }
                    }
                }
            } else if kind == 2 {
                index = platform::read_u8(actor_method0(actor, 0x6C) as usize) as i8 as i32;
                if (index as u32) < 4 {
                    mask |= 1u32 << index;
                    selected = actor;
                } else {
                    mask |= 0x10;
                }
            }

            if selected != 0
                && platform::read_u8(this + index as usize + 0x558) == 0
                && abi_call2!(0x8005_6CF0, selected as u32, 0x1C) != 0
            {
                platform::write_u32(out, 1);
                platform::write_u8(this + index as usize + 0x558, 4);
            }

            node = platform::read_u32(node + 0xC) as usize;
        }
        block += 0x60;
    }

    mask
}

/// Plays one of the two `Wm_mr_palm` sound records at the actor position.
///
/// # Original
/// - Ghidra: `FUN_8071f0b0` at `0x8071_F0B0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071f0b0_FUN_8071f0b0.c`
///
/// # Arguments
/// * `this` - live actor; sample source `+0x3B4`.
/// * `index` - table index; the shipped table `0x807C_D070` holds two entries,
///   `0x8080_99C8` = `"Wm_mr_palm_s"` and `0x8080_99D8` = `"Wm_mr_palm"`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8016_8180(this + 0x3B4, 4, scratch52)` fills a 52-byte transform block
/// from the sample source, `0x8016_F130(scratch52, out16)` extracts a 16-byte
/// record, and `0x8016_C890(name, 0, out16, 0, 0)` queues the sound.
///
/// # Safety
/// `this + 0x3B4` must be an initialised sample source and `index` must be 0
/// or 1 (the shipped table has no other pointer entries).
///
/// # Confidence
/// high - the three call targets, the `r4 = 4` mode, the `rlwinm` `<<2`
/// scaling and the `lwzx` from `0x807C_D070` are literal; the two table
/// strings were read out of the REL. Ghidra's `(&PTR_s_Wm_mr_palm_s)[param_2]`
/// is that `lwzx`.
pub unsafe fn fn_8071f0b0(this: usize, index: u32) {
    let mut transform = crate::platform::GuestLocal::new( [0u8; 52]);
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call3!(
        0x8016_8180,
        this + 0x3B4,
        4,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        transform.as_mut_ptr() as u32,
        record.as_mut_ptr() as u32
    );
    let name = platform::read_u32(crate::platform::rel(0x807C_D070) + index as usize * 4);
    abi_call5!(0x8016_C890, name, 0, record.as_ptr() as u32, 0, 0);
}

/// Copies, translates and writes back the caller's matrix for event `1`.
///
/// The matrix held by the word at `*out` is copied to a scratch block, a
/// translation matrix built from `model[+0x554]` on X with `0.0`/`0.0` is
/// concatenated into the scratch (`scratch = translation * scratch`), and the
/// scratch is copied back to `*out`.
///
/// # Original
/// - Ghidra: `FUN_8071ed20` at `0x8071ED20` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ed20_FUN_8071ed20.c`
///
/// # Arguments
/// * `this` - callback owner; `+0x4` holds the object whose `+0x554` float is
///   the X translation.
/// * `event` - event id; anything but `1` returns immediately.
/// * `out` - pointer to the word holding the destination 4x3 matrix address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0x801C0500` matrix copies, one `0x801C0BD0` translation build and one
/// `0x801C0540` concatenation.
///
/// # Safety
/// `this + 4` and the object it names must be readable; `out` must point at a
/// word naming a writable `0x30`-byte matrix.
///
/// # Confidence
/// high - the `event == 1` guard, `+0x4`/`+0x554` and the four calls are
/// literal; `observed:` the `addic. r4,r1,0x38` at `0x8071ED44` only tests the
/// stack address the callee receives, and `f3` is a copy of `f2` (`0.0`).
pub unsafe fn fn_8071ed20(this: usize, event: u32, out: usize) {
    if event != 1 {
        return;
    }

    let target = platform::read_u32(out) as usize;
    let mut scratch = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut translation = crate::platform::GuestLocal::new( [0f32; 12]);

    abi_call2!(0x801C_0500, target, scratch.as_mut_ptr() as u32);

    let source = platform::read_u32(this + 4) as usize;
    // observed: `f3` is `fmr f3,f2`, i.e. the same `0.0` from 0x807CD050.
    let zero = platform::read_f32(crate::platform::rel(0x807C_D050));
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(source + 0x554),
        zero,
        zero,
        translation.as_mut_ptr() as u32,
    );

    abi_call3!(
        0x801C_0540,
        scratch.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32,
        scratch.as_mut_ptr() as u32
    );
    abi_call2!(0x801C_0500, scratch.as_mut_ptr() as u32, target);
}

/// Binds one of the `obj_yashi_wait` animations and starts it.
///
/// # Original
/// - Ghidra: `FUN_8071efb0` at `0x8071EFB0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071efb0_FUN_8071efb0.c`
///
/// # Arguments
/// * `this` - animation owner; model `+0x3B0`, adapter `+0x3B4`, clip `+0x3F4`.
/// * `pane_index` - index into the `0x807CD064` name table
///   (`obj_yashi_wait`, `yashi_wait`, `i_wait`).
/// * `loop_flag` - forwarded to `0x801651F0` as its fourth word.
/// * `start_frame` - first float of `0x80169F80`.
/// * `rate` - float given to `0x801680E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the clip with `0x8023A0B0`, binds it with `0x801651F0`, plays it
/// with `0x80169F80` and sets its rate with `0x801680E0`.
///
/// # Safety
/// `this` and the NW4R animation manager must be live.
///
/// # Confidence
/// high - the table lookup (`index * 4`), all five field offsets and the four
/// calls are read from the raw words; the export's two anonymous first
/// parameters are `f1` and `f2`.
pub unsafe fn fn_8071efb0(
    this: usize,
    pane_index: u32,
    loop_flag: u32,
    start_frame: f32,
    rate: f32,
) {
    let pane = platform::read_u32(crate::platform::rel(0x807C_D064) + (pane_index as usize) * 4);
    let animation = abi_call2!(0x8023_A0B0, this + 0x3B0, pane);
    let mut clip = crate::platform::GuestLocal::new( [animation]);

    abi_call4!(
        0x8016_51F0,
        this + 0x3F4,
        this + 0x3B4,
        clip.as_mut_ptr() as u32,
        loop_flag
    );
    call_f32_u32x2(
        0x8016_9F80,
        start_frame,
        (this + 0x3B4) as u32,
        (this + 0x3F4) as u32,
    );
    call_f32_u32(0x8016_80E0, rate, (this + 0x3F4) as u32);
}

/// Compares the part of a name after its `:` separator with this object's own
/// class name.
///
/// The object's name comes from its virtual `+0x20` getter. Both names are
/// narrowed to the text after their first `:` (the given name only when a
/// separator exists) and compared with `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_807204b0` at `0x807204B0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807204b0_FUN_807204b0.c`
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` returns its class name.
/// * `name` - candidate name, optionally prefixed with `class:`.
///
/// # Returns
/// `true` when the two tails compare equal.
///
/// # Safety
/// `this` must be live with a valid `+0x20` slot; `name` must be a readable
/// C string. `observed:` the second separator lookup is not null-checked, so a
/// class name without `:` compares from `1` exactly as the binary does.
///
/// # Confidence
/// high - the `0x3A` separator, both lookups and the equality test are literal;
/// the helper identities (`strchr`/`strcmp`) are the same ones used by the
/// sibling `fn_80700ed0`.
pub unsafe fn fn_807204b0(this: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }

    let own = vmethod0(this, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, (own_separator + 1) as u32, wanted as u32) == 0
}

/// Places the `+0x3B8` model node at a caller-supplied point.
///
/// The model word at `+0x3B8` is type-tested against `0x802F8FF0` through its
/// virtual `+0x08`; a reject falls back to a null model. The scoped NW4R scene
/// adapter built by `0x8025C660(adapter, model, 1)` is then queried for its
/// pane word `0x8025C470(adapter, 0)`, a `0x801C0C60(x, y, z, transform)`
/// transform is built from the three floats passed through `position`, and
/// `0x8023CFA0(pane, 0, transform)` applies it. Unlike the translated
/// [`fn_806d9870`] this body never resolves the draw node, so nothing is made
/// visible here.
///
/// # Original
/// - Ghidra: `FUN_8071eee0` at `0x8071_EEE0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071eee0_FUN_8071eee0.c`
///
/// # Arguments
/// * `this` - actor whose model holder is `+0x3B8`.
/// * `position` - address of three consecutive `f32` (`x`, `y`, `z`); the C
///   signature is `float *param_2` and it reads `param_2[0..3]`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual type test on the model, then one scene-adapter build and one
/// pane placement. No actor fields are read or written besides `+0x3B8`.
///
/// # Safety
/// `position` must address three readable floats and the model, if non-null,
/// must accept the `0x802F8FF0` tag on virtual `+0x08`.
///
/// # Confidence
/// medium - the tag test, the null fallback, the `1` third argument and the
/// three float loads are literal; the roles of `0x8025C660`/`0x8025C470` and
/// `0x801C0C60`/`0x8023CFA0` are `// inferred:` from the same call shape in the
/// translated [`fn_806d9870`], and the overlapping C locals are reconstructed
/// as separate buffers (`adapter` is Ghidra's 68-byte `auStack_50`).
pub unsafe fn fn_8071eee0(this: usize, position: usize) {
    let mut model = platform::read_u32(this + 0x3B8) as usize;

    let mut accepted = false;
    if model != 0 {
        let type_tag = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0);
        if vmethod1(model, 0x08, (type_tag.as_ptr() as *const u32) as u32) != 0 {
            accepted = true;
        }
    }
    if !accepted {
        model = 0;
    }

    let mut adapter = crate::platform::GuestLocal::new( [0u32; 17]);
    abi_call3!(0x8025_C660, adapter.as_mut_ptr() as u32, model, 1);
    let mut pane = crate::platform::GuestLocal::new( [abi_call2!(0x8025_C470, adapter.as_mut_ptr() as u32, 0)]);
    let mut transform = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0C60,
        platform::read_f32(position),
        platform::read_f32(position + 4),
        platform::read_f32(position + 8),
        transform.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        pane.as_mut_ptr() as u32,
        0,
        transform.as_mut_ptr() as u32
    );
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// Five unrolled levels of `child = object->+0x30`, stopping when the child's
/// virtual `+0xC` returns non-zero and returning the *parent*, followed by a
/// self-recursive tail on the advanced node. Byte-identical to the translated
/// [`fn_806990b0`], [`fn_80659260`] and [`fn_806535e0`] walks; the raw words of
/// `0x807203D0`, `0x80722700` and `0x80723A30` are identical, so this is one
/// routine duplicated per class.
///
/// # Original
/// - Ghidra: `FUN_807203d0` at `0x8072_03D0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807203d0_FUN_807203d0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain; every node carries a vtable at
///   `+0x00`.
///
/// # Returns
/// The node whose child answered non-zero, or the last node when the recursive
/// remainder of the chain keeps answering zero.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`, and the chain
/// must terminate.
///
/// # Confidence
/// high - every `bcctr` is preceded by `lwz r3,0x30(r31)` + `lwz r12,0(r3)` +
/// `lwz r12,0xc(r12)`, so the receiver and the slot are explicit, and the tail
/// `bl 0x807203d0` after the fifth level is the same unrolled walk as
/// [`fn_806990b0`].
pub unsafe fn fn_807203d0(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = platform::read_u32(object + 0x30) as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = child;
        level += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x8072_03D0u32), || fn_807203d0(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80720570` at `0x80720570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720570_FUN_80720570.c`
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
/// - Ghidra: `FUN_80720570` at `0x80720570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80720570_FUN_80720570.c`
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
pub unsafe fn fn_80720570(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807205a0` at `0x807205A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807205a0_FUN_807205a0.c`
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
/// - Ghidra: `FUN_807205a0` at `0x807205A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807205a0_FUN_807205a0.c`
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
pub unsafe fn fn_807205a0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
