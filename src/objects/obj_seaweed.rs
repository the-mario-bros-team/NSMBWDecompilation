//! `daObjSeaweed_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads `g3d/env_snow.brres` in one of its two six-pane layouts.
///
/// # Original
/// `FUN_8071A400`, `0x8071A400`, 340 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071a400_FUN_8071a400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - snow environment object; accessor `+0x524`, resource `+0x540`,
///   geometry `+0x544`, variant byte `+0x17B6`, timer `+0x17C0`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// For variant `1` binds `wmy_bgsnow_5/4/3`; otherwise binds
/// `wmy_bgsnow_2/0/1`. It then sets the variant byte, timer and timer word.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both branches and all six pane names are explicit.
pub unsafe fn fn_8071a400(actor: usize) -> u32 {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8B68u32),
        crate::platform::rel(0x8080_8B54u32)
    );
    platform::write_u32(actor + 0x540, resource);

    if (platform::read_u32(actor + 4) & 0xFF) == 1 {
        let pane5 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B74u32));
        let pane4 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B84u32));
        let pane3 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8B94u32));
        let mut p3 = crate::platform::GuestLocal::new( [pane3]);
        let mut p4 = crate::platform::GuestLocal::new( [pane4]);
        let mut p5 = crate::platform::GuestLocal::new( [pane5]);
        // observed: seven-argument geometry constructor at +0x544.
        platform::call7(
            0x8000_7BC0,
            (actor + 0x544) as u32,
            p3.as_mut_ptr() as u32,
            p4.as_mut_ptr() as u32,
            p5.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + 0x524) as u32,
        );
        platform::write_u8(actor + 0x17B6, 1);
    } else {
        let pane2 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BA4u32));
        let pane0 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BB4u32));
        let pane1 = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8BC4u32));
        let mut p1 = crate::platform::GuestLocal::new( [pane1]);
        let mut p0 = crate::platform::GuestLocal::new( [pane0]);
        let mut p2 = crate::platform::GuestLocal::new( [pane2]);
        platform::call7(
            0x8000_7BC0,
            (actor + 0x544) as u32,
            p1.as_mut_ptr() as u32,
            p0.as_mut_ptr() as u32,
            p2.as_mut_ptr() as u32,
            0xFFFF_FFFF,
            0x85,
            (actor + 0x524) as u32,
        );
        platform::write_u8(actor + 0x17B6, 0);
    }
    platform::write_u32(actor + 0x17C0, platform::read_u32(crate::platform::rel(0x807C_CE98)));
    platform::write_u16(actor + 0x17C4, 0);
    abi_call1!(0x8006_90E0, actor + 0x524);
    1
}

/// Loads `g3d/obj_magmadeco.brres` and its spark-fire effect.
///
/// # Original
/// `FUN_8071AFF0`, `0x8071AFF0`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/8071aff0_FUN_8071aff0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - magma decoration object; accessor `+0x524`, resource `+0x540`,
///   effect `+0x544`, variant `+0x12F8`, timer `+0x12FC`, two words
///   `+0x1300`/`+0x1304`.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Opens the BRRES, binds `wmy_sparkfire`, selects one of three timer/word
/// triples from the variant, then calls virtual slot `+0x20` on the class
/// vtable at `+0x60`.
///
/// # Safety
/// `actor` must be live, the resource manager initialised and the variant in
/// `0..=2` for the intended branch.
///
/// # Confidence
/// high - the three-way branch and all data reads are explicit.
pub unsafe fn fn_8071aff0(actor: usize) -> u32 {
    platform::write_u32(actor + 0x12F8, platform::read_u32(actor + 4) & 0xF);

    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0x244,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_8EE0u32),
        crate::platform::rel(0x8080_8EC8u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9F20, actor + 0x540, crate::platform::rel(0x8080_8EF0u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        0x8000_8440,
        actor + 0x544,
        model_binding.as_mut_ptr() as u32,
        0xFFFF_FFFF,
        0x7F,
        actor + 0x524
    );
    abi_call1!(0x8006_90E0, actor + 0x524);

    let third = platform::read_u32(crate::platform::rel(0x807C_CF00));
    let second = platform::read_u32(crate::platform::rel(0x807C_CF04));
    let first = platform::read_u32(crate::platform::rel(0x807C_CF08));
    let variant = platform::read_i32(actor + 0x12F8);
    if variant == 1 {
        platform::write_u16(actor + 0x12FC, 0x50);
        platform::write_u32(actor + 0x1300, second);
        platform::write_u32(actor + 0x1304, second);
    } else if variant == 2 {
        platform::write_u16(actor + 0x12FC, 0x14);
        platform::write_u32(actor + 0x1300, second);
        platform::write_u32(actor + 0x1304, first);
    } else {
        platform::write_u16(actor + 0x12FC, 0x96);
        platform::write_u32(actor + 0x1300, third);
        platform::write_u32(actor + 0x1304, second);
    }
    actor_method0(actor, 0x20);
    1
}

/// Refreshes the `+0x544` sub-object when the cached frame id is stale.
///
/// # Original
/// - Ghidra: `FUN_8071b730` at `0x8071B730` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b730_FUN_8071b730.c`
///
/// # Arguments
/// * `this` - actor with the cached id at `+0x538` and the sub-object at
///   `+0x544`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Calls `0x8016A5D0` and, when the id differs, the `+0x10` virtual of
/// `this+0x544`.
///
/// # Safety
/// `this+0x544` must hold a live object with a live vtable.
///
/// # Confidence
/// high - the compare, the `bcctr` dispatch and the constant return are literal.
pub unsafe fn fn_8071b730(this: usize) -> u32 {
    // observed: 0x8016A5D0 takes no arguments; it reads a main.dol cell through
    // r13 and returns the current frame id.
    let current = call0_ret(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != current {
        vmethod0(this + 0x544, 0x10);
    }
    1
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_8071b700` at `0x8071B700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b700_FUN_8071b700.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_8071b700(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Copies the four floats at `0x807CCF68..0x807CCF78` into `this`.
///
/// # Original
/// - Ghidra: `FUN_8071b990` at `0x8071B990` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b990_FUN_8071b990.c`
///
/// # Arguments
/// * `this` - object receiving the record at `+0x318..+0x324`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x320`, `+0x324`, `+0x318` and `+0x31C` from the table words at
/// `+0x14`, `+0x18`, `+0x1C` and `+0x20`.
///
/// # Safety
/// `this + 0x318..+0x327` must be writable.
///
/// # Confidence
/// high - every `lfs`/`stfs` offset and the recomputed `0x807CCF50` base are
/// literal.
pub unsafe fn fn_8071b990(this: usize) {
    let base = crate::platform::rel(0x807C_CF50);
    platform::write_f32(this + 0x320, platform::read_f32(base + 0x14));
    platform::write_f32(this + 0x324, platform::read_f32(base + 0x18));
    platform::write_f32(this + 0x318, platform::read_f32(base + 0x1C));
    platform::write_f32(this + 0x31C, platform::read_f32(base + 0x20));
}

/// Re-synchronises an actor's `+0x544` interface when the frame token changes.
///
/// # Original
/// - Ghidra: `FUN_8071ad90` at `0x8071_AD90` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ad90_FUN_8071ad90.c`
///
/// # Arguments
/// * `this` - live actor; cached token `+0x538`, interface object `+0x544`.
///
/// # Returns
/// Always `1`, matching the `li r3,1` in the epilogue.
///
/// # Side effects
/// Reads the global frame token via `0x8016_A5D0()`; when it differs from
/// `+0x538`, dispatches interface slot `0x10` with `r3 = this + 0x544`.
///
/// # Safety
/// `this` must be live and `+0x544` must hold a valid interface object.
///
/// # Confidence
/// high - the `cmpl` of `+0x538` against the `call0` result, the slot `0x10`
/// load at the `+0x544` vtable and the constant `1` return are explicit.
pub unsafe fn fn_8071ad90(this: usize) -> u32 {
    let current = call0_ret(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != current {
        let interface = platform::read_u32(this + 0x544) as usize;
        abi_call1!(platform::read_u32(interface + 0x10) as usize, this + 0x544);
    }
    1
}

/// Allocates and constructs the `0x5C8`-byte actor with the `0x808088B0`
/// vtable.
///
/// # Original
/// - Ghidra: `FUN_80719d00` at `0x80719D00` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719d00_FUN_80719d00.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Runs the `0x80094E80` base constructor, installs the vtable, constructs the
/// accessor at `+0x524`, clears `+0x540`, constructs the motion block at
/// `+0x544`, and re-runs the `+0x584` sub-object through `0x80168D10` before
/// publishing its `0x807E3E98` vtable.
///
/// # Safety
/// The heap allocator, `0x80094E80` and the NW4R constructors must be usable.
///
/// # Confidence
/// high - the allocation size, vtable and every field offset are explicit;
/// `observed:` the export prints `func_0x80094e80()` without its `this`, which
/// is still the newly allocated object in `r3`, as in the sibling constructors.
pub unsafe fn fn_80719d00() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5C8) as usize;
    if object == 0 {
        return 0;
    }

    abi_call1!(0x8009_4E80, object);
    platform::write_u32(object + 0x60, crate::platform::rel(0x8080_88B0));
    abi_call1!(0x8006_9020, object + 0x524);
    platform::write_u32(object + 0x540, 0);
    abi_call1!(0x8016_9CD0, object + 0x544);
    abi_call1!(0x8016_8D10, object + 0x584);
    platform::write_u32(object + 0x584, crate::platform::rel(0x807E_3E98));

    object
}

/// Destroys the `0x5C8`-byte actor and optionally frees it.
///
/// Releases the animation sub-object at `+0x584`, the motion block at
/// `+0x544`, the accessor at `+0x524` and the base object, then frees `this`
/// when `free_flag > 0`.
///
/// # Original
/// - Ghidra: `FUN_8071a230` at `0x8071A230` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071a230_FUN_8071a230.c`
///
/// # Arguments
/// * `this` - object returned by [`fn_80719d00`], or `0`.
/// * `free_flag` - when positive, `0x80162920` releases the storage.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live object of this class and not already freed.
///
/// # Confidence
/// high - every offset, release call and the free gate are literal;
/// `observed:` the `addic. r3,r3,0x584` guard tests an address that is always
/// non-zero after the outer null test, so it is folded into the outer guard.
pub unsafe fn fn_8071a230(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8016_8D80, this + 0x584, 0);
        abi_call2!(0x8016_9D20, this + 0x544, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free_flag > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Loads `g3d/lift_turi_ashiba.brres` and binds its three cable panes.
///
/// # Original
/// - Ghidra: `FUN_8071b8e0` at `0x8071B8E0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b8e0_FUN_8071b8e0.c`
///
/// # Arguments
/// * `this` - cable actor; accessor `+0x4C4`, model holder `+0x4E0`, binding
///   `+0x4E4`.
/// * `rate` - forwarded as the first float of the binder call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES through `0x800DF180` (storing the resource at `+0x4E0`),
/// binds `lift_turi_ashiba_L/M/R` at `0x807CCF50` through `0x800BC5D0` with
/// `1.0` (`0x807CCF60`) as its second float, then releases the accessor.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the pane table, the `1.0` constant and all four calls
/// are explicit; `observed:` Ghidra's two parameters are really the `f1` value
/// and the object, the raw `r4` is never read. The `GQR0` guards in the export
/// are compiler noise.
pub unsafe fn fn_8071b8e0(this: usize, rate: f32) {
    abi_call5!(
        0x8006_90C0,
        this + 0x4C4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; r4 is the model name
    // and r5 the archive path.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9244u32),
        crate::platform::rel(0x8080_9228u32)
    );
    platform::write_u32(this + 0x4E0, resource);

    call_f32x2_u32x4(
        0x800B_C5D0,
        rate,
        platform::read_f32(crate::platform::rel(0x807C_CF60)),
        (this + 0x4E4) as u32,
        (this + 0x4C4) as u32,
        (this + 0x4E0) as u32,
        crate::platform::rel(0x807C_CF50),
    );
    abi_call1!(0x8006_90E0, this + 0x4C4);
}

/// Initialises the four `+0xB4`/`+0xD0..+0xD8` shaping fields from the `+4`
/// player nibbles.
///
/// # Original
/// - Ghidra: `FUN_8071ba20` at `0x8071_BA20` (236 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ba20_FUN_8071ba20.c`
///
/// # Arguments
/// * `this` - actor: id word `+4`, output words `+0xB4`/`+0xD0..+0xD8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0xB4`, `+0xD0`, `+0xD4`, `+0xD8`, calls [`fn_8071b8e0`] and
/// [`fn_8071b990`], then applies two stack vectors through `0x8004_5F40`.
///
/// # Safety
/// `this` must be live and `0x8004_5F40` must take `(this, f32*, f32*)`.
///
/// # Confidence
/// high - the `&0xF` mask with the `<<3`/`<<4` shifts, `420.0`/`-8.0`/`0.0`
/// fields and the two `0x43300000` magic-double conversions are literal; the
/// `*16` vector element is written through `stw` of a GPR, not the `lfd`
/// destination.
pub unsafe fn fn_8071ba20(this: usize) -> u32 {
    let id = platform::read_u32(this + 4);
    let low = id & 0xF;

    platform::write_f32(this + 0xB4, platform::read_f32(crate::platform::rel(0x807C_CF78))); // 420.0
    crate::platform::in_frame(crate::platform::rel(0x8071_B8E0u32), || fn_8071b8e0(this, (low * 8) as f32));
    fn_8071b990(this);

    platform::write_f32(this + 0xD0, ((low + 2) * 8) as f32);
    platform::write_f32(this + 0xD4, platform::read_f32(crate::platform::rel(0x807C_CF68))); // -8.0
    platform::write_f32(this + 0xD8, platform::read_f32(crate::platform::rel(0x807C_CF74))); // 0.0

    let mut zeros = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let mut vector = crate::platform::GuestLocal::new( [((low + 2) * 16) as f32, platform::read_f32(crate::platform::rel(0x807C_CF7C))]);
    abi_call3!(
        0x8004_5F40,
        this,
        zeros.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );
    1
}
