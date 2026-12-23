//! `daItemKey_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};


/// Runs the class update tail and, when the impact probe hit, emits the
/// two-dimensional effect and applies the `0x8082B3A0` parameter block.
///
/// # Original
/// - Ghidra: `FUN_80696ea0` at `0x80696EA0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696ea0_FUN_80696ea0.c`
///
/// # Arguments
/// * `this` - actor; position `+0x430`/`+0x434`, flag bytes `+0x443`/`+0x442`,
///   effect byte `+0x38F` and interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0`/`0x8006CD40` and [`fn_80696e00`]; when `+0x443` is set and
/// `+0x442` is not `0xFF` it truncates `+0x430` and `-+0x434` to 16-bit
/// screen coordinates, emits through `0x800777B0` and dispatches the `+0x394`
/// vtable slot `+0x18` with `0x8082B3A0`.
///
/// # Safety
/// `this` must be live and both probe blocks behind [`fn_80696e00`] valid.
///
/// # Confidence
/// high - the two guards, the `fctiwz`/`& 0xFFFF` coordinate conversion, the
/// `0x800777B0` argument list and the vtable slot are literal; the export
/// drops the `this` argument of `0x8006CDE0`, restored here from the raw
/// `bl` at `0x80696EB4` where `r3` still holds `param_1`.
pub unsafe fn fn_80696ea0(this: usize) {
    // observed: Ghidra prints 0x8006CDE0 without an argument; r3 = this at
    // the bl.
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);
    crate::platform::in_frame(crate::platform::rel(0x8069_6E00u32), || fn_80696e00(this));

    if crate::game::layouts::DaItemKey::at(this as usize).unk_443() != 0 && crate::game::layouts::DaItemKey::at(this as usize).unk_442() != 0xFF {
        abi_call4!(
            0x8007_77B0,
            platform::read_u32(0x8042_9DD0),
            (crate::game::layouts::DaItemKey::at(this as usize).unk_430() as i32 as u32) & 0xFFFF,
            ((-crate::game::layouts::DaItemKey::at(this as usize).unk_434()) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(this as usize).layer() as u32
        );
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_B3A0));
    }
}

/// Spins the facing halfword and, once the `+0xEC` timer reaches zero, snaps
/// the position and re-applies the `0x8082B3E0` parameter block.
///
/// # Original
/// - Ghidra: `FUN_80696f70` at `0x80696F70` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696f70_FUN_80696f70.c`
///
/// # Arguments
/// * `this` - actor; facing `+0x102`, timer `+0xEC`, height `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CDE0`/`0x8006CD40`, adds `0x2000` to `+0x102`, and when
/// `+0xEC <= 0.0` writes `9000.0` to `+0xB4`, `0.0` to `+0xEC` and dispatches
/// the `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `this` must be live with a constructed `+0x394` object.
///
/// # Confidence
/// high - `0x807C9F90 = 0.0` and `0x807C9FA4 = 9000.0` were read from the REL;
/// the raw words show `stfs` at `0x80696FC4`/`0x80696FCC` where Ghidra printed
/// `undefined4` stores, and `lha`/`sth` for the sign-extended `0x2000` step.
pub unsafe fn fn_80696f70(this: usize) {
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(0x2000)) as i16);

    let limit = platform::read_f32(crate::platform::rel(0x807C_9F90));
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9FA4)));
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(limit);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_B3E0));
    }
}


/// Loads the `I_ship_key` model.
///
/// # Original
/// `FUN_80696D50`, `0x80696d50`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80696d50_FUN_80696d50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_I_ship_key_807f0aac` from `s_g3d_I_ship_key_brres_807f0a94`,
/// stores the container at `+0x3EC`, binds the model at `+0x3F0`, and
/// finalises it through `0x80064C10`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn fn_80696d50(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_0AACu32),
        crate::platform::rel(0x807F_0A94u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_0AACu32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4C10, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

// ---------------------------------------------------------------------------
// Wave 21: stage-actor constructors and model loaders (0x806969B0..0x806B1730)
//
// Continuation of the wave-20 address sweep. The batch covers the `I_ship_key`
// constructor/loader pair, two simple `0x3D0`/`0xDE8` factories, the
// `koopa_clown` loader, and the constructor/loader families at
// `0x806A60E0..0x806B1730` (`boss_ef_attack`, `kanban_yajirushi`,
// `lift_katamukiyuka` and `kazan_rock`). The lifecycle bodies are the
// `0x806A6230` destructor, the `0x806A74A0` actor start and the
// `0x806A6980` model-frame update.
// ---------------------------------------------------------------------------

/// Allocates `0x448` bytes and constructs the actor that owns the
/// `I_ship_key` model block.
///
/// # Original
/// `FUN_806969B0`, `0x806969b0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806969b0_FUN_806969b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes the class vtable
/// `0x807F0AB8` at `+0x60`, initialises the resource accessor at `+0x3D0`,
/// clears the resource word at `+0x3EC`, and builds the model holder at
/// `+0x3F0` with `0x80169CD0`.
///
/// # Safety
/// The allocator and the base/model constructors must be initialised.
///
/// # Confidence
/// high - the allocation size, vtable and all three helper offsets are
/// explicit; the class name is `// unknown:` (the adjacent loader names only
/// the `I_ship_key` resource).
pub unsafe fn fn_806969b0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x448) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_0AB8));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
    }
    actor
}

/// Releases a destroyed object of the `0x80697550` class.
///
/// # Original
/// - Ghidra: `FUN_80697550` at `0x80697550` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697550_FUN_80697550.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - same two-call wrapper as [`fn_80696830`].
pub unsafe fn fn_80697550(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Probe-and-flag hook: marks the actor as grounded when the query hits.
///
/// # Original
/// - Ghidra: `FUN_80696e00` at `0x80696E00` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696e00_FUN_80696e00.c`
///
/// # Arguments
/// * `this` - actor; collision block `+0x1EC`, probe object `+0x2DC`, flags
///   `+0x274` and flag byte `+0x443`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8006DB30(+0x1EC)` feeds `0x800D9940(+0x2DC, probe, 0, 0)`; a non-zero
/// answer writes byte `1` to `+0x443` and ORs `0x8000` into `+0x274`. A
/// non-zero probe alone also writes byte `1` to `+0x443`.
///
/// # Safety
/// Both probe blocks must be initialised and `+0x443`/`+0x274` writable.
///
/// # Confidence
/// high - same four-argument probe as the already translated `fn_80667d00`,
/// with the extra `+0x443` flag store; the independent `probe != 0` arm and the
/// `0x8000` mask are literal.
pub unsafe fn fn_80696e00(this: usize) {
    let probe = abi_call1!(0x8006_DB30, this + DActor::OFFSET_BC);
    let hit = abi_call4!(0x800D_9940, this + DActor::OFFSET_RC, probe, 0, 0);

    if hit != 0 {
        crate::game::layouts::DaItemKey::at(this as usize).set_unk_443(1);
        let flags = crate::game::layouts::DActor::at(this as usize).bc().unk_88();
        crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(flags | 0x8000);
    }
    if probe != 0 {
        crate::game::layouts::DaItemKey::at(this as usize).set_unk_443(1);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80697670` at `0x80697670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697670_FUN_80697670.c`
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
/// - Ghidra: `FUN_80697670` at `0x80697670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697670_FUN_80697670.c`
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
pub unsafe fn fn_80697670(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806976a0` at `0x806976A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806976a0_FUN_806976a0.c`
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
/// - Ghidra: `FUN_806976a0` at `0x806976A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806976a0_FUN_806976a0.c`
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
pub unsafe fn fn_806976a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
