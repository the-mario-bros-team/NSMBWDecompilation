//! `daBigShell_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};


/// Registers the `daBigShell` "Wait" state.
///
/// Creates the state object at `0x80828400` named
/// `daBigShell_c::StateID_Wait`, fills its nine data fields from the REL table
/// at `0x807E52A0..0x807E52C0`, and links it with callback `0x806511D0` and
/// key `0x808283F0`.
///
/// # Original
/// `FUN_806510C0`, `0x806510C0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806510c0_FUN_806510c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F7C0` and [`fn_80600160`], writing the BSS state object.
///
/// # Safety
/// Run once after [`fn_80600160`]'s list is initialised and the REL data is
/// available.
///
/// # Confidence
/// high - the state name string is present and the store sequence is
/// mechanical.
pub unsafe fn fn_806510c0() {
    // observed: 0x802DCD74 is a compiler save-register thunk; omitted.
    // observed: nine data words for the `StateID_Wait` object.
    let uvar1 = platform::read_u32(crate::platform::rel(0x807E_52A0));
    let uvar2 = platform::read_u32(crate::platform::rel(0x807E_52A4));
    let puvar3 = platform::read_u32(crate::platform::rel(0x807E_52A8));
    let uvar4 = platform::read_u32(crate::platform::rel(0x807E_52AC));
    let uvar5 = platform::read_u32(crate::platform::rel(0x807E_52B0));
    let puvar6 = platform::read_u32(crate::platform::rel(0x807E_52B4));
    let uvar7 = platform::read_u32(crate::platform::rel(0x807E_52B8));
    let uvar8 = platform::read_u32(crate::platform::rel(0x807E_52BC));
    let puvar9 = platform::read_u32(crate::platform::rel(0x807E_52C0));

    // unknown: 0x8015F7C0 constructs the state-name object from the string at
    // 0x807E52C4.
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_8400u32), crate::platform::rel(0x807E_52C4u32));

    platform::write_u32(crate::platform::rel(0x8082_8400), crate::platform::rel(0x807E_52E0));
    platform::write_u32(crate::platform::rel(0x8082_840C), uvar7);
    platform::write_u32(crate::platform::rel(0x8082_8410), uvar8);
    platform::write_u32(crate::platform::rel(0x8082_8414), puvar9);
    platform::write_u32(crate::platform::rel(0x8082_8418), uvar4);
    platform::write_u32(crate::platform::rel(0x8082_841C), uvar5);
    platform::write_u32(crate::platform::rel(0x8082_8420), puvar6);
    platform::write_u32(crate::platform::rel(0x8082_8424), uvar1);
    platform::write_u32(crate::platform::rel(0x8082_8428), uvar2);
    platform::write_u32(crate::platform::rel(0x8082_842C), puvar3);

    fn_80600160(crate::platform::rel(0x8082_8400), crate::platform::rel(0x8065_11D0), crate::platform::rel(0x8082_83F0));
}

// ---------------------------------------------------------------------------
// State/collision helpers around the 0x3E0-byte object (0x806511D0..0x80651910)
// ---------------------------------------------------------------------------

/// Destroys the state object registered by [`fn_806510c0`].
///
/// This is the callback linked to `daBigShell_c::StateID_Wait` at
/// `0x80828400`. It runs the generic state/name destructor `0x8015F800` and,
/// when the caller's free flag is positive, releases the object with
/// `0x802B9280`.
///
/// # Original
/// `FUN_806511D0`, `0x806511D0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806511d0_FUN_806511d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object pointer (context passed by [`fn_80600180`]).
/// * `free` - positive when the object storage must be released.
///
/// # Returns
/// `state` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the null/free guards and both calls are explicit.
pub unsafe fn fn_806511d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards a state-object destructor through the interface at `param_1 + 0x18`.
///
/// The body is four instructions before the dispatcher: `mr r5,r3` stashes the
/// interface base, `mr r3,r4` installs the receiver, and `addi r12,r5,0x18`
/// names the descriptor. `0x802DCBFC` then applies the descriptor's
/// `self_adjust` to `r3` and tail-calls `*(*(r3 + table) + index)`; the `index`
/// and `table` words come from the descriptor, not from this function.
///
/// # Original
/// - Ghidra: `FUN_806512f0` at `0x806512F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806512f0_FUN_806512f0.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x18` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x18` descriptor.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802DCBFC` are the
/// whole body, so both the descriptor base and the receiver are literal.
pub unsafe fn fn_806512f0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `param_1 + 0x24` state-destructor forwarder.
///
/// Byte-for-byte identical to [`fn_806512f0`] except for the descriptor
/// displacement: `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_80651320` at `0x80651320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651320_FUN_80651320.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x24` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x24` descriptor.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - same four-instruction shape as [`fn_806512f0`] with a literal `0x24`
/// displacement.

/// Second copy of the `param_1 + 0x24` state-destructor forwarder.
///
/// Byte-for-byte identical to [`fn_806512f0`] except for the descriptor
/// displacement: `addi r12,r5,0x24`.
///
/// # Original
/// - Ghidra: `FUN_80651320` at `0x80651320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651320_FUN_80651320.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x24` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x24` descriptor.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - same four-instruction shape as [`fn_806512f0`] with a literal `0x24`
/// displacement.
pub unsafe fn fn_80651320(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Forwards an object destructor through the interface at `param_1 + 0x18`.
///
/// Same literal sequence as [`fn_806512f0`]: `mr r5,r3`, `mr r3,r4`,
/// `addi r12,r5,0x18`, `bl 0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80714430` at `0x80714430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714430_FUN_80714430.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x18` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x18` descriptor.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - the four setup instructions before the dispatch are literal, and the
/// displacement `0x18` matches the raw `addi r12,r5,24`.

pub unsafe fn fn_80651350(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        // observed: the argument is missing in the C after the prologue thunk.
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Destroys one render-helper object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80650B00` at `0x80650B00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650b00_FUN_80650b00.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x800DAE00` (helper teardown) and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - both calls, their arguments and the signed test are literal.
pub unsafe fn fn_80650b00(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x800D_AE00, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Sets one of the five `daBigShell` model-part transforms.
///
/// # Original
/// `FUN_80650D40`, `0x80650D40`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650d40_FUN_80650d40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daBigShell` actor.
/// * `position` - three `f32` values (stored as raw `u32` words) passed to
///   `0x801C0BD0` as the transform position.
/// * `angles` - three `u16` values installed with `0x8016ECB0`,
///   `0x8016EDD0`, and `0x8016EEF0`.
/// * `part` - model-part index 0..4; selects `actor + 0x3F4 + part * 0x40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the transform at `+0x7C` from `position`, copies it to the part
/// object, installs the parent transform from `+0xDC`, sets the draw mode, and
/// calls the part's virtual update `+0x14`.
///
/// # Safety
/// `actor` must be live; `position`/`angles` must point to at least 3 elements;
/// `part` must be 0..4.
///
/// # Confidence
/// high - all math and calls are explicit. Ghidra prints only the matrix
/// argument of `0x801C0BD0`; the three position words it keeps in stack
/// temporaries are that call's lost `f32` arguments (the same prototype is
/// visible in `8064c620_FUN_8064c620.c`).
pub unsafe fn fn_80650d40(
    actor: usize,
    position: *const u32,
    angles: *const u16,
    part: i32,
) {
    // observed: the three position words are the x/y/z arguments of
    // 0x801C0BD0; Ghidra loses them and prints only the matrix pointer.
    // observed 0x80650D64: r4/r5 are guest addresses (`lfs`/`lha` through them).
    let position_x = f32::from_bits(platform::read_u32(position as usize));
    let position_y = f32::from_bits(platform::read_u32(position as usize + 4));
    let position_z = f32::from_bits(platform::read_u32(position as usize + 8));
    let angle_x = platform::read_u16(angles as usize);
    let angle_y = platform::read_u16(angles as usize + 2);
    let angle_z = platform::read_u16(angles as usize + 4);

    // unknown: 0x801C0BD0 builds an NW4R transform from the position and
    // matrix pointer. The list of position words above is the lost argument
    // list, not a dead copy.
    call_f32x3_u32(
        0x801C_0BD0,
        position_x,
        position_y,
        position_z,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut local = crate::platform::GuestLocal::new( angle_x);
    // unknown: 0x8016ECB0/0x8016EDD0/0x8016EEF0 set one Euler angle each.
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_y;
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_z;
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, (local.as_mut_ptr() as *mut u16) as u32);

    let part_object = actor + part as usize * 0x40 + 0x3F4;
    // unknown: 0x8016A170/0x8016A150/0x8016A1A0 copy transforms and enable a
    // draw adapter.
    abi_call2!(0x8016_A170, part_object as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_A150, part_object as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    abi_call2!(0x8016_A1A0, part_object as u32, 0);

    if platform::read_u32(actor + 0x5DC) != 0 && (part == 0 || part == 3) {
        // unknown: 0x8000D660 sets a render callback/mode 2.
        abi_call3!(0x8000_D660, part_object as u32, 2, 0);
    }

    vmethod0(part_object, 0x14);
}

/// Loads the five `big_shell` BRRES model parts and their transform adapters.
///
/// # Original
/// `FUN_80650E60`, `0x80650E60`, 404 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650e60_FUN_80650e60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - `daBigShell` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the resource accessor at `+0x3D4`, loads `g3d/big_shell.brres`
/// (strings `0x807E5154`/`0x807E5168`), builds the five parts from the
/// `big_shell_A_*` models, and installs draw modes 2 and 7 on the first two.
///
/// # Safety
/// `actor` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - model names, part offsets, and call sequence are explicit.
pub unsafe fn fn_80650e60(actor: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is a
    // main.dol allocator/arena handle, 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let model_holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_5168u32),
        crate::platform::rel(0x807E_5154u32),
    );
    platform::write_u32(actor + 0x3F0, model_holder);

    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5174u32)));
    // unknown: 0x80169D90 constructs one model-part adapter (0x60 = animation
    // slot, 1 = initial visible).
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x60,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);
    abi_call3!(0x8016_A2A0, actor + 0x3F4, 2, 0xFFFF_FFFF);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5174u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x4B4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x60,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x4B4);
    abi_call3!(0x8016_A2A0, actor + 0x4B4, 7, 0xFFFF_FFFF);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5188u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x434,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x434);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_5198u32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x4F4,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, actor + 0x4F4);

    *model = abi_call2!(0x8023_9E30, actor + 0x3F0, crate::platform::rel(0x807E_51ACu32));
    abi_call6!(
        0x8016_9D90,
        actor + 0x474,
        (model.as_mut_ptr() as *mut u32) as u32,
        actor + 0x3D4,
        0x20,
        1,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}
