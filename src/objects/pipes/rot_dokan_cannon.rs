//! `daRotDokanCannon_c`: 23 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaRotDokanCannon};


/// Runs the armed-arm countdown and releases the actor at its end.
///
/// # Original
/// - Ghidra: `FUN_80732010` at `0x80732010` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732010_FUN_80732010.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; timer `+0x9D0`, animator `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x9D0`, resets at the value `3`, and at zero calls the burst
/// body `0x807318F0` when [`fn_80731f30`] reports the actor is on screen, then
/// switches the animator to descriptor `0x80830CA0`.
///
/// # Safety
/// `actor` must be live; the untranslated bodies `0x80731FB0` and `0x80731780`
/// must match their exports.
///
/// # Confidence
/// high - both counters, the three calls and the descriptor are literal.
pub unsafe fn fn_80732010(actor: usize) {
    // 0x80731FB0 takes no argument in the export, but reads the actor in r3;
    // it is called by address.
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let timer = DaRotDokanCannon::at(actor).countdown();
        if timer != 0 {
            DaRotDokanCannon::at(actor).set_countdown(timer - 1);
        }
        if DaRotDokanCannon::at(actor).countdown() == 3 {
            fn_80731c60(actor);
        }
        if DaRotDokanCannon::at(actor).countdown() == 0 {
            if fn_80731f30(actor) != 0 {
                abi_call1!(crate::platform::rel(0x8073_18F0), actor);
            }
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0CA0));
        }
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}

/// Sweeps the arm angle upward while the countdown sits at zero.
///
/// # Original
/// - Ghidra: `FUN_807320F0` at `0x807320F0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807320f0_FUN_807320f0.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; timer `+0x9D0`, sweep `+0x9E2`, base angle
///   `+0x9D6`, arm angle `+0x9D4`, four arm offsets `+0x9DA..+0x9E0`,
///   direction byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to `+0x9E2` (capped at `0x2600`), rewrites the arm angle and
/// its four `0x4000`-spaced offsets, and switches to descriptor `0x80830CE0`
/// once the raw sweep exceeded `0x25FF`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp, the direction branch, the four negated offsets and the
/// descriptor are literal.
pub unsafe fn fn_807320f0(actor: usize) {
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let timer = DaRotDokanCannon::at(actor).countdown();
        if timer != 0 {
            DaRotDokanCannon::at(actor).set_countdown(timer - 1);
        }
        if DaRotDokanCannon::at(actor).countdown() == 0 {
            let raw = (DaRotDokanCannon::at(actor).arm_sweep() as u16).wrapping_add(0x200);
            DaRotDokanCannon::at(actor).set_arm_sweep((raw) as i16);
            if raw > 0x25FF {
                DaRotDokanCannon::at(actor).set_arm_sweep((0x2600) as i16);
            }
            let base = DaRotDokanCannon::at(actor).base_angle();
            let sweep = DaRotDokanCannon::at(actor).arm_sweep();
            let angle = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
                base.wrapping_add(sweep)
            } else {
                base.wrapping_sub(sweep)
            };
            DaRotDokanCannon::at(actor).set_yaw((angle as u16) as i16);
            DaRotDokanCannon::at(actor).set_arm_angle_1((0i16).wrapping_sub(angle) as u16);
            DaRotDokanCannon::at(actor).set_arm_angle_2((0i16).wrapping_sub(angle.wrapping_add(0x4000)) as u16);
            DaRotDokanCannon::at(actor).set_arm_angle_3((0i16).wrapping_sub(angle.wrapping_add(-0x8000)) as u16);
            DaRotDokanCannon::at(actor).set_arm_angle_4((0i16).wrapping_sub(angle.wrapping_add(-0x4000)) as u16);
            if raw > 0x25FF {
                vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0CE0));
            }
        }
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}

/// Sweeps the arm angle back toward `0x2000`.
///
/// # Original
/// - Ghidra: `FUN_80732230` at `0x80732230` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732230_FUN_80732230.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; sweep `+0x9E2`, base angle `+0x9D6`, arm
///   angle `+0x9D4`, four arm offsets `+0x9DA..+0x9E0`, direction byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x200` from `+0x9E2`; when the result falls under `0x2001` the
/// sweep is pinned to `0x2000` and the animator switches to `0x80830C60`.
/// The arm angle and its four offsets are then rebuilt as in
/// [`fn_807320f0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the clamp, the descriptor and the four offsets are literal.
pub unsafe fn fn_80732230(actor: usize) {
    if platform::call1(crate::platform::rel(0x8073_1FB0), actor as u32) == 0 {
        let raw = (DaRotDokanCannon::at(actor).arm_sweep() as u16).wrapping_sub(0x200);
        DaRotDokanCannon::at(actor).set_arm_sweep((raw) as i16);
        if raw < 0x2001 {
            DaRotDokanCannon::at(actor).set_arm_sweep((0x2000) as i16);
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0C60));
        }
        let base = DaRotDokanCannon::at(actor).base_angle();
        let sweep = DaRotDokanCannon::at(actor).arm_sweep();
        let angle = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            base.wrapping_add(sweep)
        } else {
            base.wrapping_sub(sweep)
        };
        DaRotDokanCannon::at(actor).set_yaw((angle as u16) as i16);
        DaRotDokanCannon::at(actor).set_arm_angle_1((0i16).wrapping_sub(angle) as u16);
        DaRotDokanCannon::at(actor).set_arm_angle_2((0i16).wrapping_sub(angle.wrapping_add(0x4000)) as u16);
        DaRotDokanCannon::at(actor).set_arm_angle_3((0i16).wrapping_sub(angle.wrapping_add(-0x8000)) as u16);
        DaRotDokanCannon::at(actor).set_arm_angle_4((0i16).wrapping_sub(angle.wrapping_add(-0x4000)) as u16);
        abi_call1!(crate::platform::rel(0x8073_1780), actor);
    }
}


/// Constructs a `daRotDokan_c` rotating pipe (`0xA08` bytes).
///
/// Besides the class vtable `0x8080D0F8` at `+0x60`, the object carries an
/// interface vtable `0x8080D1D8` at `+0x3D0` with a self pointer at `+0x3D4`,
/// three motion holders at `+0x418`/`+0x458`/`+0x498`, and a five-element
/// `0xE4`-byte array built by `0x802DC9A0` at `+0x4D8`.
///
/// # Original
/// `FUN_80730AF0`, `0x80730AF0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80730af0_FUN_80730af0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor and three sub-object
/// constructors, and builds one array.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daRotDokan_c` state table.
pub unsafe fn fn_80730af0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xA08) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_D0F8));
        DaRotDokanCannon::at(actor).set_iface_vtable(crate::platform::rel(0x8080_D1D8));
        DaRotDokanCannon::at(actor).set_iface_self(actor as u32);
        abi_call1!(0x8006_9020, actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_A);
        abi_call1!(0x8006_9020, actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_B);
        DaRotDokanCannon::at(actor).set_rot_large_brres(0);
        DaRotDokanCannon::at(actor).set_obj_dokan_brres(0);
        abi_call1!(0x8016_9CD0, actor + DaRotDokanCannon::OFFSET_ROT_LARGE_MODEL);
        abi_call1!(0x8016_9CD0, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_A);
        abi_call1!(0x8016_9CD0, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_B);
        // unknown: 0x8007F7A0/0x8007F810 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + DaRotDokanCannon::OFFSET_ARM_RECORDS,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            5
        );
    }
    actor
}

/// Registers the three `daRotDokanCannon_c` states.
///
/// The names start `StateID_Rota...`, `StateID_Rota...` and `StateID_Retu...`;
/// all three share the state vtable `0x8080D2FC`, the destructor `0x80732650`,
/// and the parameter blocks at `0x8080D208`, `0x8080D22C`, `0x8080D250`.
///
/// # Original
/// `FUN_807323D0`, `0x807323D0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/807323d0_FUN_807323d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links three state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor and parameter address is explicit.
pub unsafe fn fn_807323d0() {
    register_state_desc(
        crate::platform::rel(0x8083_0C60),
        crate::platform::rel(0x8080_D274),
        crate::platform::rel(0x8080_D2FC),
        crate::platform::rel(0x8080_D208),
        crate::platform::rel(0x8073_2650),
        crate::platform::rel(0x8083_0C50),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0CA0),
        crate::platform::rel(0x8080_D2A0),
        crate::platform::rel(0x8080_D2FC),
        crate::platform::rel(0x8080_D22C),
        crate::platform::rel(0x8073_2650),
        crate::platform::rel(0x8083_0C90),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0CE0),
        crate::platform::rel(0x8080_D2CC),
        crate::platform::rel(0x8080_D2FC),
        crate::platform::rel(0x8080_D250),
        crate::platform::rel(0x8073_2650),
        crate::platform::rel(0x8083_0CD0),
    );
}

/// Destroys one registered `daRotDokanCannon_c` state object.
///
/// # Original
/// `FUN_80732650`, `0x80732650`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80732650_FUN_80732650.c`.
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
pub unsafe fn fn_80732650(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads `g3d/houdai_rot_large.brres` and parents the model to the actor.
///
/// # Original
/// `FUN_80731550`, `0x80731550`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80731550_FUN_80731550.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - large rotating-pedestal object; accessor `+0x3D8`, resource
///   `+0x410`, model `+0x418`, parent `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `houdai_rot_large` at priority `0x20`, parents the
/// model, then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and the parent call are explicit.
pub unsafe fn fn_80731550(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_A,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_D09Cu32),
        crate::platform::rel(0x8080_D080u32)
    );
    DaRotDokanCannon::at(actor).set_rot_large_brres(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaRotDokanCannon::OFFSET_ROT_LARGE_BRRES, crate::platform::rel(0x8080_D09Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotDokanCannon::OFFSET_ROT_LARGE_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_A,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotDokanCannon::OFFSET_ROT_LARGE_MODEL);
    abi_call2!(0x8016_A000, actor + DaRotDokanCannon::OFFSET_ROT_LARGE_MODEL, actor + DaRotDokanCannon::OFFSET_IFACE_VTABLE);
    abi_call1!(0x8006_90E0, actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_A);
}

/// Loads `g3d/obj_dokan.brres` into two side-by-side model holders.
///
/// # Original
/// `FUN_80731610`, `0x80731610`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/80731610_FUN_80731610.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - pipe object; accessor `+0x3F4`, resource `+0x414`, first
///   model `+0x458`, second model `+0x498`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `obj_dokan_A` to `+0x458` and `obj_dokan_B` to `+0x498`, both at
/// priority `0x20`, then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both pane names and both bindings are explicit.
pub unsafe fn fn_80731610(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_B,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_D0C4u32),
        crate::platform::rel(0x8080_D0B0u32)
    );
    DaRotDokanCannon::at(actor).set_obj_dokan_brres(resource);

    let first = abi_call2!(0x8023_9E30, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_BRRES, crate::platform::rel(0x8080_D0D0u32));
    let mut first_binding = crate::platform::GuestLocal::new( [first]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_A,
        first_binding.as_mut_ptr() as u32,
        actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_B,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_A);

    let second = abi_call2!(0x8023_9E30, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_BRRES, crate::platform::rel(0x8080_D0DCu32));
    let mut second_binding = crate::platform::GuestLocal::new( [second]);
    abi_call6!(
        0x8016_9D90,
        actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_B,
        second_binding.as_mut_ptr() as u32,
        actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_B,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_B);
    abi_call1!(0x8006_90E0, actor + DaRotDokanCannon::OFFSET_RES_ACCESSOR_B);
}

// ---------------------------------------------------------------------------
// Wave 128: the `0x8073` bucket - the rotating-cannon state handlers, the
// `0x468` board actor and the shared tile/lane helpers (0x80730BE0..0x8073FDD0)
// ---------------------------------------------------------------------------
//
// The first seven bodies are the state machine of the `0xA08` rotating-dokan
// actor built by [`fn_80730af0`]: the post-construction arm rebuild, the shared
// scale clamp, the camera-visibility test, the countdown handler that arms
// descriptor `0x80830CA0`, and the two `0x200`-step arm sweeps that end on
// `0x80830CE0` / `0x80830C60`. Those three descriptors are the ones
// [`fn_807323d0`] registers, so the state attribution is literal; the existing
// pass calls the same `0xA08` family `daRotDokan_c`, and neither name is
// asserted here beyond the descriptor addresses.
//
// `0x80733790..0x807347D0` are the release templates of the `+0x438`/`+0x51C`
// actor and the plain registered-state delete pair.
//
// `0x8073B5C0..0x8073C700` is the `0x468`-byte board actor: its constructor,
// start reset, transform build, rider gate, spawn reset, per-frame camera
// follow, position sound emit, vector setter and model release. Its `+0x394`
// animator and `+0x404` model holder match the block around it.
//
// `0x8073F7D0..0x8073FDD0` is the tile board of a separate actor: the four
// `0xC`-byte lane records at `+0x450`, the sixteen `0x20`-byte tiles at
// `+0x480` (through `+0x680`), and the allocate / invalidate / decay /
// occlusion helpers over them. [`fn_8073f8e0`] is the isolated
// `g3d/tarzantsuta.brres` loader that sits in the same address window.

/// Rebuilds the four rotating-arm records of the `0xA08` cannon actor.
///
/// The object flags word `+0x04` selects the variant: bits 0..2 index the
/// eight-step halfword table at `0x807CD6F0` (written to `+0x9D4`), bit 3
/// selects `0x8000` or `0` for the pitch word `+0x104`, bit 4 selects the armed
/// record count (`+0x9EC` becomes `1` or `3`), bit 8 is copied to the direction
/// byte `+0x348`, and bits 12..15 are copied to `+0xA06`. The four `0xE4`-byte
/// arm records at `+0x5BC` are then bound through `0x8007FB10`, with the
/// callback `0x807316F0` and the `+0x688` frame budget installed only on the
/// record selected by `+0x9EC`.
///
/// # Original
/// - Ghidra: `FUN_80730BE0` at `0x80730BE0` (548 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730be0_FUN_80730be0.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; flags `+0x04`, arms `+0x5BC` stride `0xE4`,
///   binder state `+0x4D8`, height `+0xB0`, angle table `+0x9D4`.
///
/// # Returns
/// `1` (`li r3,1` at `0x80730DEC`, kept across the `0x802DCDAC` restore thunk).
///
/// # Side effects
/// Writes sixteen actor fields, calls the two translated model loaders
/// [`fn_80731550`]/[`fn_80731610`], binds five animation records and switches
/// the `+0x394` animator to descriptor `0x80830C60`.
///
/// # Safety
/// `actor` must be the freshly allocated `0xA08` block and the NW4R animation
/// binder must be initialised.
///
/// # Confidence
/// medium - every offset, table address and store is literal; the receive of
/// the `0x802DCD60` save thunk (this is `r3`) and the arm-record roles are
/// inferred from the `0xE4` stride and the `+0x688` store.
pub unsafe fn fn_80730be0(actor: usize) -> u32 {
    // observed: 0x802DCD60/0x802DCDAC are compiler save/restore thunks. The
    // thunk leaves r3 intact, so Ghidra prints the incoming actor as its
    // "return value"; the parameter is restored here.
    let unit = platform::read_u32(crate::platform::rel(0x807C_D710)); // 1.0f, the shared identity word
    let flags = platform::read_u32(actor + 4);

    // +32.0f or -48.0f at 0x807CD708/0x807CD70C, selected by bit 3 of flags.
    let lift = platform::read_f32(crate::platform::rel(0x807C_D708) + ((flags >> 2) & 4) as usize);
    // observed: the eight halfwords at 0x807CD6F0 are 0x2000 * n, an angle ramp.
    DaRotDokanCannon::at(actor).set_yaw((platform::read_u16(crate::platform::rel(0x807C_D6F0) + (flags & 7) as usize * 2)) as i16);
    let pitch = platform::read_u16(crate::platform::rel(0x807C_D700) + ((flags >> 3) & 2) as usize);
    DaRotDokanCannon::at(actor).set_armed((flags >> 4) & 1);
    DActor::at(actor).set_facing(((flags >> 8) & 1) as u8);
    DaRotDokanCannon::at(actor).set_style((flags >> 12) as u8);
    DaRotDokanCannon::at(actor).set_arm_scale_published(f32::from_bits(unit));
    DaRotDokanCannon::at(actor).set_arm_scale_previous(f32::from_bits(unit));
    DaRotDokanCannon::at(actor).set_unk_954(f32::from_bits(unit));
    DaRotDokanCannon::at(actor).set_unk_9fc(unit);
    DBaseActor::at(actor).angle().set_z((pitch) as i16);
    platform::write_f32(actor + DBaseActor::OFFSET_POS + 4, DBaseActor::at(actor).pos().y() + lift);

    // observed: the export prints `FUN_80731550()` with the receiver dropped;
    // both loaders take the actor in r3 (see their own exports).
    crate::platform::in_frame(crate::platform::rel(0x8073_1550u32), || fn_80731550(actor));
    crate::platform::in_frame(crate::platform::rel(0x8073_1610u32), || fn_80731610(actor));

    DaRotDokanCannon::at(actor).set_mode((0xFF as u8) as i8);
    let armed = DaRotDokanCannon::at(actor).armed();
    DaRotDokanCannon::at(actor).set_selected_arm((if armed == 0 { 1 } else { 3 }) as i32);

    // 0x8007FB10 takes a three-word range block and a seven-word descriptor
    // (four words plus an optional callback and two zeroes).
    let range = crate::platform::GuestLocal::new( [unit, unit, unit]);
    let mut anim = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x807C_D714)),
        platform::read_u32(crate::platform::rel(0x807C_D718)),
        platform::read_u32(crate::platform::rel(0x807C_D71C)),
        platform::read_u32(crate::platform::rel(0x807C_D720)),
        0,
        0,
        0,
    ]);
    abi_call6!(
        0x8007_FB10,
        actor + DaRotDokanCannon::OFFSET_ARM_RECORDS,
        actor,
        anim.as_ptr() as u32,
        1,
        DActor::at(actor).layer() as u32,
        range.as_ptr() as u32
    );
    abi_call1!(0x8007_F900, actor + DaRotDokanCannon::OFFSET_ARM_RECORDS);

    // The second descriptor re-uses +0x720 as its fourth word.
    anim[0] = platform::read_u32(crate::platform::rel(0x807C_D724));
    anim[1] = platform::read_u32(crate::platform::rel(0x807C_D728));
    anim[2] = platform::read_u32(crate::platform::rel(0x807C_D72C));

    let mut arm = actor + DaRotDokanCannon::OFFSET_ARM_RECORDS + 228;
    let mut angle_slot = actor + DaRotDokanCannon::OFFSET_ARM_ANGLE_1;
    let mut budget = actor;
    let mut source = actor;
    let mut phase = 0i16;
    let mut index = 1u32;
    loop {
        anim[4] = if index == DaRotDokanCannon::at(actor).selected_arm() as u32 {
            crate::platform::rel(0x8073_16F0)
        } else {
            0
        };
        abi_call6!(
            0x8007_FB10,
            arm,
            actor,
            anim.as_ptr() as u32,
            1,
            DActor::at(actor).layer() as u32,
            range.as_ptr() as u32
        );
        // observed: the arm angle is the negated base angle plus the 0x4000
        // phase step, in 16-bit wrapping arithmetic.
        let angle = (DaRotDokanCannon::at(actor).yaw()).wrapping_add(phase);
        platform::write_u16(source + 0x9DA, (0i16).wrapping_sub(angle) as u16);
        abi_call2!(0x8007_FD80, arm, angle_slot);
        if index == DaRotDokanCannon::at(actor).selected_arm() as u32 {
            platform::write_u32(budget + 0x688, 10);
        }
        abi_call1!(0x8007_F900, arm);
        index += 1;
        arm += 0xE4;
        angle_slot += 2;
        phase = phase.wrapping_add(0x4000);
        budget += 0xE4;
        source += 2;
        if index >= 5 {
            break;
        }
    }

    vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0C60));
    1
}

/// Resets the six scale words and the countdown of the `0xA08` actor.
///
/// # Original
/// - Ghidra: `FUN_80731C60` at `0x80731C60` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731c60_FUN_80731c60.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; scales `+0x9A8..+0x9C4`, latch `+0x9E4`,
///   timer `+0x9E8`, direction `+0x9F8`, flags `+0xA07`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `1.0f` into six words, `1` into `+0x9E4` and zero into the rest.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every offset and the `0x807CD710` (= `1.0f`) constant are literal.
pub unsafe fn fn_80731c60(actor: usize) {
    let unit = platform::read_u32(crate::platform::rel(0x807C_D710)); // observed: 0x3F800000, 1.0f
    DaRotDokanCannon::at(actor).set_phase((1) as i32);
    DaRotDokanCannon::at(actor).set_ring_index(0);
    DaRotDokanCannon::at(actor).set_level((0) as i32);
    DaRotDokanCannon::at(actor).set_direction(0);
    DaRotDokanCannon::at(actor).set_arm_scale_a(f32::from_bits(unit));
    DaRotDokanCannon::at(actor).set_arm_scale_b(f32::from_bits(unit));
    DaRotDokanCannon::at(actor).set_arm_a_done(0);
    DaRotDokanCannon::at(actor).set_arm_b_done(0);
    platform::write_u32(actor + DaRotDokanCannon::OFFSET_SCALE_RING, unit);
    platform::write_u32(actor + DaRotDokanCannon::OFFSET_SCALE_RING + 4, unit);
    platform::write_u32(actor + DaRotDokanCannon::OFFSET_SCALE_RING + 8, unit);
    platform::write_u32(actor + DaRotDokanCannon::OFFSET_SCALE_RING + 12, unit);
}

/// Steps one arm scale toward its limit.
///
/// This is the twin of [`fn_8072e800`] on the neighbouring pedestal: the same
/// two-sided clamp, the same "reached" return, a different direction byte and a
/// floor of `1.0f` instead of zero.
///
/// # Original
/// - Ghidra: `FUN_80731CB0` at `0x80731CB0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731cb0_FUN_80731cb0.c`
///
/// # Arguments
/// * `limit` - the upper limit used while the arm opens.
/// * `step` - per-frame increment (`0.08`/`0.04` at the sibling call sites).
/// * `actor` - the `0xA08` actor; direction byte `+0x9F8`.
/// * `value` - address of the `f32` slot being stepped.
///
/// # Returns
/// `1` when the limit was reached (the value is clamped), else `0`.
///
/// # Side effects
/// Writes the stepped value back to `value`.
///
/// # Safety
/// `value` must be a writable `f32` slot.
///
/// # Confidence
/// medium - the C prints both scalars as `double`; the callers load
/// single-precision constants, so the body is reconstructed with `f32`.
pub unsafe fn fn_80731cb0(limit: f32, step: f32, actor: usize, value: usize) -> u32 {
    let mut reached = 0u32;
    let mut next;
    if DaRotDokanCannon::at(actor).direction() == 0 {
        next = platform::read_f32(value) + step;
        if limit <= next {
            reached = 1;
            next = limit;
        }
    } else {
        next = platform::read_f32(value) - step;
        let floor = platform::read_f32(crate::platform::rel(0x807C_D710)); // observed: 1.0f
        if next <= floor {
            reached = 1;
            next = floor;
        }
    }
    platform::write_f32(value, next);
    reached
}

/// Tests whether the actor stands inside the visible camera rectangle.
///
/// # Original
/// - Ghidra: `FUN_80731F30` at `0x80731F30` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731f30_FUN_80731f30.c`
///
/// # Arguments
/// * `actor` - the `0xA08` actor; position `+0xAC` (x) and `+0xB0` (y).
///
/// # Returns
/// `1` when `+0xAC`/`+0xB0` lie inside the camera rectangle grown by
/// `0x807CD71C`, else `0`.
///
/// # Side effects
/// None; the routine only reads the actor and the scene camera.
///
/// # Safety
/// `actor` must be live and the scene pointer at `0x80429E00` must be loaded.
///
/// # Confidence
/// high - the four `fsubs`/`fadds` bounds and the `>> 31` normalisation are
/// literal; `0x80429E00` is a pointer (the export prints `lwz` before `+0x38`).
pub unsafe fn fn_80731f30(actor: usize) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let margin = platform::read_f32(crate::platform::rel(0x807C_D71C));
    let camera_x = platform::read_f32(scene + 0x38);
    let camera_width = platform::read_f32(scene + 0x40);
    let camera_y = platform::read_f32(scene + 0x3C);
    let camera_height = platform::read_f32(scene + 0x44);

    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let inside = camera_x - margin <= x
        && x <= camera_x + camera_width + margin
        && y <= camera_y
        && camera_y - camera_height <= y;
    inside as u32
}

/// Emits the world-map enemy's four-direction burst pattern.
///
/// Probes four compass directions at radius `24.0` around the actor's feet,
/// skips the actor's own facing index, spawns `Wm_en_burst_s`-family bursts at up
/// to three of the four points, records a direction bitmask at `+0xA05`, then
/// spawns up to three more bursts at three fixed offsets selected by that mask.
///
/// # Original
/// - Ghidra: `FUN_807318f0` at `0x807318F0` (876 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807318f0_FUN_807318f0.c`
///
/// # Arguments
/// * `this` - world-map enemy; probe centre `+0x978`/`+0x97C`, extra burst
///   coordinates `+0x984..+0x9A0`, mode `+0x9CC`, angle `+0x9D4` (`i16`).
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr_20` artefact; `r3` survives.
///
/// # Side effects
/// Writes `+0xA05` and submits effect records through `0x80064610`,
/// `0x8006A4B0`, `0x80198C30` and `0x8016C890`.
///
/// # Safety
/// `this` must be live through `+0xA05`; the effect manager at `0x80429D60` must
/// be mapped.
///
/// # Confidence
/// high - `qr3` is pinned to `0x00050005`, the five tables are read out of the
/// image, and every call argument register is written before its `bl`. The
/// first `0x80064610` argument is the literal `0x15B` (the spec's
/// `id + 0x15B` does not appear in the stream).
pub unsafe fn fn_807318f0(this: usize) {
    // observed: 0x807CD750 = [5, 4, 6, 7] (diagonal), 0x807CD760 = [3, 1, 2, 0].
    const IDS_DIAGONAL: [u32; 4] = [5, 4, 6, 7];
    const IDS_PLAIN: [u32; 4] = [3, 1, 2, 0];
    // observed: 0x807CD770 = 07 01 0D 09 0F 0A 0E 02.
    const MASK_BYTES: [u8; 8] = [0x07, 0x01, 0x0D, 0x09, 0x0F, 0x0A, 0x0E, 0x02];

    let radius = platform::read_f32(crate::platform::rel(0x807C_D73C)); // 24.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_D740)); // 1/256
    let angle = DaRotDokanCannon::at(this).yaw();
    let mut bump = 0u32;
    let mut diagonal = false;
    if matches!(angle, 0x2000 | 0x6000 | -0x6000 | -0x2000) {
        bump = 0x2000;
        diagonal = true;
    }

    let mode = DaRotDokanCannon::at(this).armed();
    let skip: u32 = if mode == 0 {
        match angle {
            i16::MIN | 0x6000 => 3,
            -0x4000 | -0x6000 => 2,
            0 | -0x2000 => 1,
            _ => 0,
        }
    } else {
        match angle {
            i16::MIN | 0x6000 => 1,
            0x2000 | 0x4000 => 2,
            0 | -0x2000 => 3,
            _ => 0,
        }
    };

    for i in 0..4usize {
        if skip == i as u32 {
            bump = bump.wrapping_add(0x4000);
            continue;
        }
        // observed: two `psq_l ...,qr3,W=1` loads of the low half of `bump`,
        // i.e. plain `(f32)(u16)` under GQR3 = 0x00050005.
        let theta = (bump as u16) as f32 * scale;
        let cos = f32_of_f32(0x8023_7C40, theta);
        let sin = f32_of_f32(0x8023_7BD0, theta);
        // observed: `r1 + 0x24`, whose address 0x80064610 keeps in `0x80429D98`.
        let point = crate::platform::GuestLocal::at_frame(0x24, [
            DaRotDokanCannon::at(this).anchor_x() + radius * cos,
            DaRotDokanCannon::at(this).anchor_y() + radius * sin,
            platform::read_f32(crate::platform::rel(0x807C_D778)), // -50.0
        ]);

        let suppress = if diagonal {
            if mode == 0 {
                i >= 2
            } else {
                i < 2
            }
        } else if mode == 0 {
            i == 3
        } else {
            i == 1
        };
        let id = if diagonal {
            IDS_DIAGONAL[i]
        } else {
            IDS_PLAIN[i]
        };
        if !suppress {
            let base = platform::read_u32(this + 4);
            let attr = (id << 4) | 0x301 | (base & 0x300000);
            abi_call5!(
                0x8006_4610,
                0x15Bu32,
                attr,
                point.as_ptr() as u32,
                0u32,
                0u32
            );
            let mut screen = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(
                0x8006_A4B0,
                screen.as_mut_ptr() as u32,
                point.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2A5u32,
                screen.as_ptr() as u32,
                0u32
            );
        }
        bump = bump.wrapping_add(0x4000);
    }

    let index = ((DaRotDokanCannon::at(this).yaw() as u16 >> 13) & 7) as usize;
    let mask = MASK_BYTES[index];
    DaRotDokanCannon::at(this).set_part_mask(mask);

    // observed: three fixed extra bursts at z = 5500.0, gated by mask bits 8/2/1.
    let z = platform::read_f32(crate::platform::rel(0x807C_D77C));
    if (mask & 8) != 0 {
        let point = crate::platform::GuestLocal::new( [
            DaRotDokanCannon::at(this).burst_a_x(),
            DaRotDokanCannon::at(this).burst_a_y(),
            z,
        ]);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x8080_D0E8u32), // "Wm_en_burst_s"
            0u32,
            point.as_ptr() as u32,
            0u32,
            0u32
        );
    }
    if (mask & 2) != 0 {
        let point = crate::platform::GuestLocal::new( [
            DaRotDokanCannon::at(this).burst_b_x(),
            DaRotDokanCannon::at(this).burst_b_y(),
            z,
        ]);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x8080_D0E8u32),
            0u32,
            point.as_ptr() as u32,
            0u32,
            0u32
        );
    }
    if (mask & 1) != 0 {
        let point = crate::platform::GuestLocal::new( [
            DaRotDokanCannon::at(this).burst_c_x(),
            DaRotDokanCannon::at(this).burst_c_y(),
            z,
        ]);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x8080_D0E8u32),
            0u32,
            point.as_ptr() as u32,
            0u32,
            0u32
        );
    }
}

// ---------------------------------------------------------------------------
// Wave 154: the 624-to-604-byte band (0x80637A40..0x807B2050)
// ---------------------------------------------------------------------------

/// Poses the two end anchors of a `daRotDokan_c` rotating pipe.
///
/// Folds the actor yaw at `+0x9D4` into `0x4000 - yaw` (1/65536 turn) and
/// evaluates the shared sine/cosine tables at `1/256` of that value. For each of
/// the two motion holders (`+0x458` with radius `24.0`, `+0x498` with radius
/// `16.0 = 24.0 - 8.0`) it builds the translation matrix at `+0x7C` from
/// `(x + cos*r, y + sin*r, z)`, concatenates the two zero rotation components
/// and the `-yaw` yaw component, binds the matrix into the holder, sets the
/// holder's `(1,1,1)` scale, finalises it and fires its virtual `+0x14` commit.
///
/// # Original
/// - Ghidra: `FUN_807310c0` at `0x807310C0` (624 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807310c0_FUN_807310c0.c`
///
/// # Arguments
/// * `this` - the `0xA08`-byte actor; yaw `+0x9D4`, anchor origin `+0x978`,
///   holders `+0x458`/`+0x498`, matrix scratch `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites the `+0x7C` matrix twice and commits both holders through their
/// virtual `+0x14` slot.
///
/// # Safety
/// Both holders must have been constructed by `0x80169CD0`; the NW4R layout
/// binder `0x802574E0` must be live.
///
/// # Confidence
/// high - the yaw fold, both radii, the three rotation setters and the holder
/// calls are literal; the only quantiser use is the pinned
/// `GQR3 = 0x00050005` (unsigned 16-bit, scale 0) for the four single-element
/// `psq_l` loads.
pub unsafe fn fn_807310c0(this: usize) {
    // observed: 0x807CD740 is 1/256, the trig-table domain scale.
    let scale = platform::read_f32(crate::platform::rel(0x807C_D740));
    let yaw = DaRotDokanCannon::at(this).yaw();
    let quarter = 0x4000u16.wrapping_sub(yaw as u16);
    let theta = quarter as f32 * scale;

    let x0 = DaRotDokanCannon::at(this).anchor_x();
    let y0 = DaRotDokanCannon::at(this).anchor_y();
    let z0 = DaRotDokanCannon::at(this).anchor_z();

    // 0x807CD710 is 1.0f; 0x807CD73C is 24.0f; 0x807CD720 is 8.0f.
    let one = platform::read_f32(crate::platform::rel(0x807C_D710));
    let radius_a = platform::read_f32(crate::platform::rel(0x807C_D73C));
    let radius_b = radius_a - platform::read_f32(crate::platform::rel(0x807C_D720));
    let scale3 = crate::platform::GuestLocal::new( [one, one, one]);

    let zero = crate::platform::GuestLocal::<u16>::new( 0u16);
    let neg_yaw = crate::platform::GuestLocal::new( (yaw as i32).wrapping_neg() as u16);
    let matrix = this + DBaseActor::OFFSET_MATRIX;

    for (holder, radius) in [(this + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_A, radius_a), (this + DaRotDokanCannon::OFFSET_OBJ_DOKAN_MODEL_B, radius_b)] {
        // 0x80237C40 is the cosine table, 0x80237BD0 the sine table.
        let cosine = f32_of_f32(0x8023_7C40, theta);
        let sine = f32_of_f32(0x8023_7BD0, theta);
        let cx = x0 + cosine * radius;
        let cy = y0 + sine * radius;

        // 0x801C0BD0 builds the translation matrix (f1,f2,f3 = x,y,z; r3 = out).
        call_f32x3_u32(0x801C_0BD0, cx, cy, z0, matrix as u32);
        abi_call2!(0x8016_EDD0, matrix, (zero.as_ptr() as *const u16) as u32);
        abi_call2!(0x8016_ECB0, matrix, (zero.as_ptr() as *const u16) as u32);
        abi_call2!(0x8016_EEF0, matrix, (neg_yaw.as_ptr() as *const u16) as u32);
        abi_call2!(0x8016_A170, holder, matrix);
        abi_call2!(0x8016_A150, holder, scale3.as_ptr() as u32);
        abi_call2!(0x8016_A1A0, holder, 0);
        vmethod0(holder, 0x14);
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80730ba0` at `0x80730BA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80730ba0_FUN_80730ba0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_80730ba0(this: usize, count: u32) -> usize {
    if this != 0 && count > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Returns `1` and runs `0x80731780(this)` when the global flag is set.
///
/// # Original
/// - Ghidra: `FUN_80731fb0` at `0x80731FB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731fb0_FUN_80731fb0.c`
///
/// # Arguments
/// * `this` - forwarded to `0x80731780`.
///
/// # Returns
/// `1` when `*(*(0x80429FC0) + 0x18) != 0`, otherwise `0`.
///
/// # Side effects
/// The conditional call.
///
/// # Safety
/// `0x80429FC0` must hold a live record.
///
/// # Confidence
/// high - the recomputed `-0x6040` global, the byte test, the two `li`
/// results and the direct call are literal.
pub unsafe fn fn_80731fb0(this: usize) -> u32 {
    let record = platform::read_u32(0x8042_9FC0) as usize;
    if platform::read_u8(record + 0x18) == 0 {
        return 0;
    }
    abi_call1!(crate::platform::rel(0x8073_1780), this);
    1
}

/// Moves the selected rotating arm to its socket and refreshes the arm binder.
///
/// The arm angle halfword stored by [`fn_80730be0`] at `+0x9D8 + index*2` is
/// advanced by a quarter turn (`0x4000`), scaled by `1/256` and fed to the
/// cosine helper for the x axis and the sine helper for the y axis, each
/// multiplied by `40.0`. The resulting point is handed to `0x80050D40` together
/// with the arm record `+0x4D8 + index*0xE4` and the `+0xA06` byte.
///
/// # Original
/// - Ghidra: `FUN_80731780` at `0x80731780` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731780_FUN_80731780.c`
///
/// # Arguments
/// * `this` - the `0xA08` rotating-dokan actor; mode byte `+0xA04`, armed word
///   `+0x9CC`, selected record `+0x9EC`, arm angles `+0x9D8`, position
///   `+0x978`/`+0x97C`/`+0x980`, style byte `+0xA06`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two moved position words and calls `0x8005F900` (player lookup)
/// and `0x80050D40` (arm binder update).
///
/// # Safety
/// `this` must be live and, when the mode byte names a player, that player must
/// be resolvable through `0x8005F900`.
///
/// # Confidence
/// high - `0x807CD740` is `1/256` and `0x807CD728` is `40.0`, the two trig
/// calls are the same cosine/sine pair [`fn_807318f0`] already uses on GQR3
/// (`(u16) as f32`), and both arm gates are literal.
pub unsafe fn fn_80731780(this: usize) {
    // observed: 0xA04 is the mode byte; 0xFF means "not armed".
    let mode = DaRotDokanCannon::at(this).mode();
    if mode == -1 {
        return;
    }
    // observed: the arm angle lives at +0x9D8 + selected*2 and is compared as a
    // raw halfword against 0 when unarmed (`+0x9CC == 0`) or 0x8000 when armed.
    let selected = DaRotDokanCannon::at(this).selected_arm() as u32 as usize;
    let angle = platform::read_u16(this + 0x9D8 + selected * 2);
    let ready = if DaRotDokanCannon::at(this).armed() == 0 {
        angle == 0
    } else {
        angle == 0x8000
    };
    if !ready {
        return;
    }

    let scale = platform::read_f32(crate::platform::rel(0x807C_D740)); // observed: 0.00390625, 1/256
    let radius = platform::read_f32(crate::platform::rel(0x807C_D728)); // observed: 40.0

    // observed: both trig arguments are `(angle + 0x4000)` truncated to 16 bits
    // and loaded through GQR3, i.e. `(u16) as f32`.
    let theta = angle.wrapping_add(0x4000) as f32 * scale;
    let mut point = crate::platform::GuestLocal::new( [
        DaRotDokanCannon::at(this).anchor_x(),
        DaRotDokanCannon::at(this).anchor_y(),
        DaRotDokanCannon::at(this).anchor_z(),
    ]);
    // inferred: 0x80237C40 is the cosine helper and 0x80237BD0 the sine helper;
    // the x/cosine and y/sine pairing matches fn_807318f0.
    let cosine = f32_of_f32(0x8023_7C40, theta);
    point[0] += radius * cosine;
    let sine = f32_of_f32(0x8023_7BD0, theta);
    point[1] += radius * sine;

    // observed: the byte is sign-extended before the player lookup.
    let player = abi_call1!(0x8005_F900, mode as u32);
    if player != 0 {
        abi_call4!(
            0x8005_0D40,
            player,
            this + selected * 0xE4 + 0x4D8,
            point.as_mut_ptr() as u32,
            DaRotDokanCannon::at(this).style() as u32
        );
    }
}

/// Positions one named part of the `houdai` cannon: the rotating gun gets the
/// truncated aim angle in its third rotation component, the three fixed gun
/// parts get stored offsets.
///
/// The model blob is resolved through `0x8023B300` + `+8` and compared with
/// `0x802E1AB4` against `houdai_rot_large_gun` (`0x8080D044`), `gun_upper`
/// (`0x8080D05C`), `gun_left` (`0x8080D068`) and `gun_right` (`0x8080D074`).
///
/// # Original
/// - Ghidra: `FUN_80731380` at `0x80731380` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80731380_FUN_80731380.c`
///
/// # Arguments
/// * `this` - cannon object; the per-variant record is at `this + 4` (signed
///   angle `+0x9D4`, offsets `+0x958`/`+0x95C`/`+0x968`/`+0x96C`/`+0x970`).
/// * `_unused` - `r4`; never read by the body.
/// * `node` - transform node that receives the rotation/translation.
/// * `resource` - BRRES resource whose root name is probed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decomposes and recomposes `node`'s transform through `0x80241710` /
/// `0x80241AA0` (rotation) or writes a three-float vector through
/// `0x80241A00` (translation).
///
/// # Safety
/// `node` and `resource` must be live, `this + 4` must be a readable record and
/// `0x80241710` writes three floats to the supplied buffer.
///
/// # Confidence
/// high - all four name probes, the five record offsets, the `1.0` third
/// component (`0x807CD710`) and the `neg`/`mulli 90`/`srawi 14`/`addze`
/// truncation are read from the raw words; `0x802DCD74`/`0x802DCDC0` are the
/// `_savegpr_27`/`_restgpr_27` helpers and are not emitted. Only the
/// decompose/recompose/translate split of the three `0x8024` `1xxx` callees is
/// inherited from the merged siblings [`fn_80722180`]/[`fn_807268c0`].
pub unsafe fn fn_80731380(this: usize, _unused: u32, node: usize, resource: usize) {
    // unknown: 0x8023B300(resource) resolves the resource's root object.
    let object = abi_call1!(0x8023_B300, resource) as usize;
    let name_offset = platform::read_u32(object + 8);
    let name = if name_offset == 0 {
        0
    } else {
        object + name_offset as usize
    };

    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D044u32)) == 0 {
        let state = platform::read_u32(this + 4) as usize;
        // observed: `lha` of the signed halfword at `+0x9D4`.
        let angle = platform::read_u16(state + 0x9D4) as i16 as i32;
        // observed: `neg`, `mulli 90`, `srawi 14`, `addze` -> truncation toward
        // zero of `(-angle * 90) / 16384`.
        let scaled = angle.wrapping_neg().wrapping_mul(90);
        let mut degrees = scaled >> 14;
        if scaled < 0 && (scaled & 0x3FFF) != 0 {
            degrees += 1;
        }
        // unknown: 0x80241710(node, &mut [f32; 3]) decomposes the rotation.
        let mut components = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x8024_1710, node, components.as_mut_ptr());
        components[2] = degrees as f32;
        // unknown: 0x80241AA0(node, &[f32; 3]) recomposes the rotation.
        abi_call2!(0x8024_1AA0, node, components.as_ptr());
    } else if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D05Cu32)) == 0 {
        let state = platform::read_u32(this + 4) as usize;
        let offset = crate::platform::GuestLocal::new( [
            platform::read_f32(state + 0x958),
            platform::read_f32(state + 0x95C),
            platform::read_f32(crate::platform::rel(0x807C_D710)),
        ]);
        // unknown: 0x80241A00(node, &[f32; 3]) writes the translation vector.
        abi_call2!(0x8024_1A00, node, offset.as_ptr());
    } else if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D068u32)) == 0 {
        let state = platform::read_u32(this + 4) as usize;
        let offset = crate::platform::GuestLocal::new( [
            platform::read_f32(state + 0x968),
            platform::read_f32(state + 0x96C),
            platform::read_f32(crate::platform::rel(0x807C_D710)),
        ]);
        abi_call2!(0x8024_1A00, node, offset.as_ptr());
    } else if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D074u32)) == 0 {
        let state = platform::read_u32(this + 4) as usize;
        let offset = crate::platform::GuestLocal::new( [
            platform::read_f32(state + 0x970),
            platform::read_f32(state + 0x974),
            platform::read_f32(crate::platform::rel(0x807C_D710)),
        ]);
        abi_call2!(0x8024_1A00, node, offset.as_ptr());
    }
}

/// Resets the five `0xE4`-byte sub-slots that start at `+0x4D8`.
///
/// Walks the slot array in declaration order and calls the same slot reset
/// helper `0x8007F950` used by [`fn_80746100`], then reports success.
///
/// # Original
/// - Ghidra: `FUN_80731330` at `0x80731330` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80731330_FUN_80731330.c`
///
/// # Arguments
/// * `this` - actor owning the five-slot array at `+0x4D8`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950` five times on successive `+0xE4` stride addresses.
///
/// # Safety
/// `this` must be live and all five slots initialised; the last slot begins at
/// `this + 0x868`.
///
/// # Confidence
/// high - `addi r31,r3,0x4D8`, `addi r30,r30,1`, `addi r31,r31,0xE4` and
/// `cmpwi cr0,30,r30,5` / `bge` fix the range, stride and count; `li r3,1` is
/// the return value.
pub unsafe fn fn_80731330(this: usize) -> u32 {
    let mut slot = this + DaRotDokanCannon::OFFSET_ARM_RECORDS;
    let mut index = 0;
    loop {
        abi_call1!(0x8007_F950, slot);
        index += 1;
        slot += 0xE4;
        if index >= 5 {
            break;
        }
    }
    1
}

/// Latches the character byte of a rider standing on the pipe orbit.
///
/// The rider must be in state `1` or `2` at `+0x38C`, the pipe's per-row flag
/// word (row `+0x9EC`, stride `0xE4`, field `+0x5B0`) must carry bit `0x10`,
/// and the anti-repeat query `0x80056CF0(rider, 0xA4)` must be nonzero. In that
/// case the rider's character byte, returned through vtable slot `+0x6C`, is
/// copied to the pipe's `+0xA04`.
///
/// # Original
/// - Ghidra: `FUN_807316f0` at `0x807316F0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807316f0_FUN_807316f0.c`
///
/// # Arguments
/// * `this` - pipe object; row index `+0x9EC`, latched byte `+0xA04`.
/// * `rider` - player actor; state `+0x38C`, vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the row flag word, calls `0x80056CF0` and vtable slot `+0x6C`, and
/// writes `+0xA04`.
///
/// # Safety
/// `this` must be live with an in-range `+0x9EC`, and `rider` must be a live
/// actor whose vtable slot `+0x6C` returns a readable byte pointer.
///
/// # Confidence
/// high - all three guards, the `0xE4` row stride, the `0x10` bit and both
/// calls are explicit; the character-getter pattern matches [`fn_806eae50`].
pub unsafe fn fn_807316f0(this: usize, rider: usize) {
    let state = DActor::at(rider).kind();
    let row = DaRotDokanCannon::at(this).selected_arm() as isize;
    let flags = platform::read_u32((this as isize + row * 0xE4 + 0x5B0) as usize);

    if (state == 1 || state == 2)
        && (flags & 0x10) != 0
        && abi_call2!(0x8005_6CF0, rider, 0xA4) != 0
    {
        let character = actor_method0(rider, 0x6C);
        DaRotDokanCannon::at(this).set_mode((platform::read_u8(character as usize)) as i8);
    }
}

/// Drives the two-arm scale sequence and its ring-buffer flag tail.
///
/// This is the per-frame stepper for the `0xA08` acting object's arm/scale
/// machine. Phase `+0x9E4` selects the work: phase `1` steps both arm slots
/// through [`fn_80731cb0`] (`1.5`/`0.08` for `+0x9AC`, `0.75`/`0.04` for
/// `+0x9A8`), counts the gates that already finished, and when both are done
/// clears the two latch words, toggles `+0x9F8` and - if the toggle produced
/// `0` - arms phase `2`. Phase `2` either seeds both slots with the `1.15` /
/// `1.075` pair (first visit) or steps the level counter `+0x9E8` with `1.0`
/// and toggles `+0x9F8`; once the counter passes `2` the machine shuts down by
/// zeroing `+0x9E4`, `+0xA05` and the six `0x94C..0x974` scale words.
/// Every other phase falls through to the shared tail, which publishes
/// `+0x9A8` into `+0x94C`, stores `+0x9AC` into the four-entry ring at
/// `+0x9B8`, republishes the oldest ring entry into `+0x950` (the ring index
/// `+0xA07` is pre-incremented modulo `4`) and then copies the live pair into
/// the three flag-selected output pairs `+0x958`, `+0x968` and `+0x970`.
///
/// # Original
/// - Ghidra: `FUN_80731d10` at `0x8073_1D10` (540 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80731d10_FUN_80731d10.c`
///
/// # Arguments
/// * `this` - the `0xA08` actor; scale slots `+0x94C..+0x974`, arms `+0x9A8`
///   and `+0x9AC`, ring `+0x9B8..+0x9C4`, phase `+0x9E4`, counter `+0x9E8`,
///   latches `+0x9F0`/`+0x9F4`, direction `+0x9F8`, flags `+0xA05`, ring index
///   `+0xA07`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the phase/counter/latch words, the nine scale words and the ring.
/// Calls the two steppers at `0x80731CB0` in phase `1`.
///
/// # Safety
/// `this` must be a live actor with the `0xA08` block mapped.
///
/// # Confidence
/// high - the phase gates, every store offset, the ring mask `& 3`, the
/// `(index - 2) * 4 & 0xC` ring read-back and the flag masks `0x8`/`0x2`/`0x1`
/// are literal. The floats come from the `r30 = 0x807CD6C8` table:
/// `+0xB8 = 1.5`, `+0xBC = 0.08`, `+0xC0 = 0.75`, `+0xC4 = 0.04`,
/// `+0xC8 = 1.15`, `+0xCC = 1.075`, `+0x48 = 1.0`; `0x807CD710` is the `1.0`
/// used by the sibling [`fn_80731c60`].
pub unsafe fn fn_80731d10(this: usize) {
    let phase = DaRotDokanCannon::at(this).phase();
    if phase == 0 {
        return;
    }
    if phase == 1 {
        let mut finished = 0i32;
        if DaRotDokanCannon::at(this).arm_b_done() == 0 {
            // observed: `lfs f1,0xb8(r30)` / `lfs f2,0xbc(r30)` with
            // `r30 = 0x807CD6C8`, i.e. 1.5 / 0.08.
            if fn_80731cb0(
                platform::read_f32(crate::platform::rel(0x807C_D780)), // 1.5
                platform::read_f32(crate::platform::rel(0x807C_D784)), // 0.08
                this,
                this + DaRotDokanCannon::OFFSET_ARM_SCALE_B,
            ) != 0
            {
                DaRotDokanCannon::at(this).set_arm_b_done(1);
                finished = 1;
            }
        } else {
            finished = 1;
        }
        if DaRotDokanCannon::at(this).arm_a_done() == 0 {
            // observed: `lfs f1,0xc0(r30)` / `lfs f2,0xc4(r30)`, 0.75 / 0.04.
            if fn_80731cb0(
                platform::read_f32(crate::platform::rel(0x807C_D788)), // 0.75
                platform::read_f32(crate::platform::rel(0x807C_D78C)), // 0.04
                this,
                this + DaRotDokanCannon::OFFSET_ARM_SCALE_A,
            ) != 0
            {
                DaRotDokanCannon::at(this).set_arm_a_done(1);
                finished += 1;
            }
        } else {
            finished += 1;
        }
        if finished == 2 {
            DaRotDokanCannon::at(this).set_arm_a_done(0);
            DaRotDokanCannon::at(this).set_arm_b_done(0);
            let direction = DaRotDokanCannon::at(this).direction() ^ 1;
            DaRotDokanCannon::at(this).set_direction(direction);
            if direction == 0 {
                DaRotDokanCannon::at(this).set_phase((2) as i32);
            }
        }
    } else if phase == 2 {
        if DaRotDokanCannon::at(this).direction() == 0 {
            // observed: `lfs f1,0xc8(r30)` / `lfs f0,0xcc(r30)`, 1.15 / 1.075.
            DaRotDokanCannon::at(this).set_arm_scale_b(platform::read_f32(crate::platform::rel(0x807C_D790)));
            DaRotDokanCannon::at(this).set_arm_scale_a(platform::read_f32(crate::platform::rel(0x807C_D794)));
            DaRotDokanCannon::at(this).set_direction(1);
        } else {
            let level = DaRotDokanCannon::at(this).level() + 1;
            let unit = platform::read_f32(crate::platform::rel(0x807C_D710)); // 1.0
            DaRotDokanCannon::at(this).set_arm_scale_b(unit);
            DaRotDokanCannon::at(this).set_arm_scale_a(unit);
            platform::write_u8(this + DaRotDokanCannon::OFFSET_DIRECTION, DaRotDokanCannon::at(this).direction() ^ 1);
            DaRotDokanCannon::at(this).set_level(level);
            if level > 2 {
                DaRotDokanCannon::at(this).set_phase((0) as i32);
                DaRotDokanCannon::at(this).set_part_mask(0);
                DaRotDokanCannon::at(this).set_arm_scale_published(unit);
                DaRotDokanCannon::at(this).set_arm_scale_previous(unit);
                DaRotDokanCannon::at(this).set_unk_954(unit);
                DaRotDokanCannon::at(this).set_gun_upper_x(unit);
                DaRotDokanCannon::at(this).set_gun_upper_y(unit);
                DaRotDokanCannon::at(this).set_gun_left_x(unit);
                DaRotDokanCannon::at(this).set_gun_left_y(unit);
                DaRotDokanCannon::at(this).set_gun_right_x(unit);
                DaRotDokanCannon::at(this).set_gun_right_y(unit);
                return;
            }
        }
    }

    // Shared tail: publish the arms and shift the four-entry ring.
    platform::write_f32(this + DaRotDokanCannon::OFFSET_ARM_SCALE_PUBLISHED, DaRotDokanCannon::at(this).arm_scale_a());
    let index = DaRotDokanCannon::at(this).ring_index();
    platform::write_f32(
        this + index as usize * 4 + 0x9B8,
        DaRotDokanCannon::at(this).arm_scale_b(),
    );
    let previous = platform::read_f32(
        this + (((index as u32).wrapping_sub(2)) & 3) as usize * 4 + 0x9B8,
    );
    DaRotDokanCannon::at(this).set_arm_scale_previous(previous);
    DaRotDokanCannon::at(this).set_ring_index(index.wrapping_add(1) & 3);
    let flags = DaRotDokanCannon::at(this).part_mask();
    if flags & 8 != 0 {
        platform::write_f32(this + DaRotDokanCannon::OFFSET_GUN_UPPER_X, DaRotDokanCannon::at(this).arm_scale_published());
        DaRotDokanCannon::at(this).set_gun_upper_y(previous);
    }
    if flags & 2 != 0 {
        platform::write_f32(this + DaRotDokanCannon::OFFSET_GUN_LEFT_X, DaRotDokanCannon::at(this).arm_scale_published());
        platform::write_f32(this + DaRotDokanCannon::OFFSET_GUN_LEFT_Y, DaRotDokanCannon::at(this).arm_scale_previous());
    }
    if flags & 1 != 0 {
        platform::write_f32(this + DaRotDokanCannon::OFFSET_GUN_RIGHT_X, DaRotDokanCannon::at(this).arm_scale_published());
        platform::write_f32(this + DaRotDokanCannon::OFFSET_GUN_RIGHT_Y, DaRotDokanCannon::at(this).arm_scale_previous());
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80732770` at `0x80732770` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732770_FUN_80732770.c`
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
/// - Ghidra: `FUN_80732770` at `0x80732770` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80732770_FUN_80732770.c`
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
pub unsafe fn fn_80732770(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807327a0` at `0x807327A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807327a0_FUN_807327a0.c`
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
/// - Ghidra: `FUN_807327a0` at `0x807327A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807327a0_FUN_807327a0.c`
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
pub unsafe fn fn_807327a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
