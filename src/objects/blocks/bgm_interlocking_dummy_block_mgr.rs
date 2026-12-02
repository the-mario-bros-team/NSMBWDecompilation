//! `daBgmInterlockingDummyBlockMgr_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Stage actors: `daBgmInterlockingDummyBlockMgr_c` and `daBigShell_c`
// (0x806501D0..0x806510C0)
// ---------------------------------------------------------------------------

/// Constructs the actor/manager shell whose class object is registered by
/// [`fn_80650870`].
///
/// # Original
/// `FUN_806501D0`, `0x806501D0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806501d0_FUN_806501d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - actor storage allocated by the class factory.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the base constructor `0x80064110`, writes the vtables at `+0x60` and
/// `+0x394`, builds the interface object at `+0x3AC`, and publishes `actor` to
/// the global at `0x808283E8`.
///
/// # Safety
/// `actor` must be writable for at least the class object size (`0x3E0` bytes
/// in the neighbouring factory) and zero-initialised enough for the helper
/// constructor.
///
/// # Confidence
/// medium - the body is explicit, but the class name is inferred from the
/// neighbouring registration string `s_daBgmInterlockingDummyBlockMgr_c_...`;
/// this constructor has no string of its own.
pub unsafe fn fn_806501d0(actor: usize) -> usize {
    platform::call1(0x8006_4110, actor as u32);

    // observed: class vtables in REL data; 0x807D1018 is a shared interface
    // vtable reused by the select-screen objects as well.
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_4EDC));
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FE0));
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807E_5010));
    platform::write_u32(actor + 0x3A0, crate::platform::rel(0x807E_5028));
    platform::write_u32(actor + 0x3A4, actor as u32);
    platform::write_u32(actor + 0x3A8, 0);

    // unknown: 0x8015FC90 constructs the interface object at +0x3AC from the
    // two vtables and the class context at 0x808283B8.
    abi_call4!(
        0x8015_FC90,
        actor + 0x3AC,
        actor + 0x398,
        actor + 0x39C,
        crate::platform::rel(0x8082_83B8u32),
    );

    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_4FB0));
    platform::write_u32(crate::platform::rel(0x8082_83E8), actor as u32);
    actor
}


/// Initialises the state/parameter block for the class registered by
/// [`fn_80650870`].
///
/// # Original
/// `FUN_806503D0`, `0x806503D0`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/806503d0_FUN_806503d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - constructed actor from [`fn_806501d0`].
///
/// # Returns
/// Always `1` (the C returns the constant).
///
/// # Side effects
/// Registers two actor resources with `0x80064680` (ids 2 and 3), then writes
/// the state id, timers, and five flag bytes.
///
/// # Safety
/// `actor` must be a live actor; `actor + 0xAC` must be a valid resource
/// descriptor.
///
/// # Confidence
/// high - two resource registrations and the constant stores are explicit.
pub unsafe fn fn_806503d0(actor: usize) -> u32 {
    // unknown: 0x80064680 registers an actor resource (type 0x178) for ids 2/3.
    abi_call6!(0x8006_4680, 0x178, actor as u32, 2, (actor + 0xAC) as u32, 0, 0);
    abi_call6!(0x8006_4680, 0x178, actor as u32, 3, (actor + 0xAC) as u32, 0, 0);

    // observed: shared timing constants in REL data.
    let first = platform::read_u32(crate::platform::rel(0x807C_8710));
    let second = platform::read_u32(crate::platform::rel(0x807C_8714));

    platform::write_u32(actor + 0x3E0, 1);
    platform::write_u32(actor + 0x3E4, first);
    platform::write_u32(actor + 0x3E8, second);
    platform::write_u32(actor + 0x3EC, first);
    platform::write_u32(actor + 0x3F0, first);
    platform::write_u8(actor + 0x3F4, 0);
    platform::write_u8(actor + 0x3F5, 0);
    platform::write_u8(actor + 0x3F6, 0);
    platform::write_u8(actor + 0x3F7, 0);
    platform::write_u8(actor + 0x3F8, 0);
    platform::write_u8(actor + 0x3F9, 0);
    1
}

/// Destroys the actor built by [`fn_806501d0`] and optionally frees storage.
///
/// # Original
/// `FUN_80650600`, `0x80650600`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650600_FUN_80650600.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - actor pointer, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Destroys the interface at `+0x3AC` (`0x8015F9F0`), calls the base
/// destructor `0x800642B0`, and optionally `0x80162920` (free).
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the allocator
/// that owns it.
///
/// # Confidence
/// high - the null checks and destructor calls are explicit.
pub unsafe fn fn_80650600(actor: usize, free: i32) -> usize {
    if actor != 0 {
        // observed: the first check is the compiler's `actor + 0x394 != 0`
        // null guard, folded by Ghidra into `actor != -0x394`.
        if actor != 0xFFFF_FC6C && actor + 0x3AC != 0 {
            abi_call2!(0x8015_F9F0, actor + 0x3AC, 0);
        }
        abi_call2!(0x8006_42B0, actor as u32, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor as u32);
        }
    }
    actor
}

/// Registers the `daBgmInterlockingDummyBlockMgr_c` class-name object.
///
/// Builds the class/state object at `0x808283B8` from the data words at
/// `0x807E50C0..0x807E50E0` and string `0x807E50E4`, then links it with
/// destructor `0x80650980` at `0x808283A8`.
///
/// # Original
/// `FUN_80650870`, `0x80650870`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650870_FUN_80650870.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8015F7C0` (C++ string/name constructor), writes the object, and
/// calls [`fn_80600160`].
///
/// # Safety
/// The BSS object and REL data must be writable/readable. Run once.
///
/// # Confidence
/// high - the class name string `s_daBgmInterlockingDummyBlockMgr_c_...` is
/// present, and the store sequence is mechanical.
pub unsafe fn fn_80650870() {
    // observed: 0x802DCD74 is a compiler save-register thunk; omitted.
    // observed: nine data words for the class object, read before the name
    // constructor can overwrite the object at 0x808283B8.
    let uvar1 = platform::read_u32(crate::platform::rel(0x807E_50C0));
    let uvar2 = platform::read_u32(crate::platform::rel(0x807E_50C4));
    let puvar3 = platform::read_u32(crate::platform::rel(0x807E_50C8));
    let uvar4 = platform::read_u32(crate::platform::rel(0x807E_50CC));
    let uvar5 = platform::read_u32(crate::platform::rel(0x807E_50D0));
    let puvar6 = platform::read_u32(crate::platform::rel(0x807E_50D4));
    let uvar7 = platform::read_u32(crate::platform::rel(0x807E_50D8));
    let uvar8 = platform::read_u32(crate::platform::rel(0x807E_50DC));
    let puvar9 = platform::read_u32(crate::platform::rel(0x807E_50E0));

    // unknown: 0x8015F7C0 constructs the class/state name object from the
    // string at 0x807E50E4.
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_83B8u32), crate::platform::rel(0x807E_50E4u32));

    platform::write_u32(crate::platform::rel(0x8082_83B8), crate::platform::rel(0x807E_5114));
    platform::write_u32(crate::platform::rel(0x8082_83C4), uvar7);
    platform::write_u32(crate::platform::rel(0x8082_83C8), uvar8);
    platform::write_u32(crate::platform::rel(0x8082_83CC), puvar9);
    platform::write_u32(crate::platform::rel(0x8082_83D0), uvar4);
    platform::write_u32(crate::platform::rel(0x8082_83D4), uvar5);
    platform::write_u32(crate::platform::rel(0x8082_83D8), puvar6);
    platform::write_u32(crate::platform::rel(0x8082_83DC), uvar1);
    platform::write_u32(crate::platform::rel(0x8082_83E0), uvar2);
    platform::write_u32(crate::platform::rel(0x8082_83E4), puvar3);

    fn_80600160(crate::platform::rel(0x8082_83B8), crate::platform::rel(0x8065_0980), crate::platform::rel(0x8082_83A8));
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
        (actor + 0x7C) as u32,
    );

    let mut local = crate::platform::GuestLocal::new( angle_x);
    // unknown: 0x8016ECB0/0x8016EDD0/0x8016EEF0 set one Euler angle each.
    abi_call2!(0x8016_ECB0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_y;
    abi_call2!(0x8016_EDD0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);
    *local = angle_z;
    abi_call2!(0x8016_EEF0, actor + 0x7C, (local.as_mut_ptr() as *mut u16) as u32);

    let part_object = actor + part as usize * 0x40 + 0x3F4;
    // unknown: 0x8016A170/0x8016A150/0x8016A1A0 copy transforms and enable a
    // draw adapter.
    abi_call2!(0x8016_A170, part_object as u32, (actor + 0x7C) as u32);
    abi_call2!(0x8016_A150, part_object as u32, (actor + 0xDC) as u32);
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
    interface_call(param_1 as usize, param_2, 0x18);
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
    interface_call(param_1 as usize, param_2, 0x24);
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

// ---------------------------------------------------------------------------
// Registered stage-actor destructor (0x80650980)
// ---------------------------------------------------------------------------

/// Destroys a `daBgmInterlockingDummyBlockMgr_c` actor and optionally frees it.
///
/// This is the callback passed to [`fn_80600160`] by [`fn_80650870`]. It runs
/// the generic destructor `0x8015F800` on the actor and, when `free` is
/// positive, releases the storage with `0x802B9280`.
///
/// # Original
/// `FUN_80650980`, `0x80650980`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80650980_FUN_80650980.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - constructed `daBgmInterlockingDummyBlockMgr_c` object.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged, matching the C.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and optionally `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - the callback is named by the adjacent registration and the body is
/// fully explicit.
pub unsafe fn fn_80650980(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Allocates `0x400` bytes and runs the neighbouring manager constructor.
///
/// # Original
/// - Ghidra: `FUN_806501A0` at `0x806501A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806501a0_FUN_806501a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor's result is discarded, matching the C.
///
/// # Side effects
/// Allocates through `0x801628C0` and, on success, calls [`fn_806501d0`].
///
/// # Safety
/// Must run on the target allocator.
///
/// # Confidence
/// medium - the size and call are literal, but Ghidra drops the constructor's
/// `this`; it is restored from the allocation, as in [`fn_80601d50`].
pub unsafe fn fn_806501a0() {
    let object = abi_call1!(0x8016_28C0, 0x400) as usize;
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8065_01D0u32), || fn_806501d0(object));
    }
}

/// Destroys one object and optionally frees it, without the interface teardown.
///
/// # Original
/// - Ghidra: `FUN_80650350` at `0x80650350` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650350_FUN_80650350.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x802B9280` when `free > 0`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// medium - the guard and the signed test are literal, but Ghidra drops the
/// free call's argument; it is restored as `object` as in [`fn_806511d0`].
pub unsafe fn fn_80650350(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Second copy of the [`fn_80650350`] destructor.
///
/// # Original
/// - Ghidra: `FUN_80650390` at `0x80650390` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650390_FUN_80650390.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x802B9280` when `free > 0`.
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// medium - identical to [`fn_80650350`]; Ghidra drops the free argument.
pub unsafe fn fn_80650390(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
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

/// Returns `3600.0` divided by a fresh unsigned 16-bit timer sample.
///
/// Calls `0x8006A230` twice, discards the first result, masks the second to its
/// low halfword, widens it through the `0x43300000`/`2^52` ladder and divides
/// `0x807C8718` (`3600.0`) by it.
///
/// # Original
/// - Ghidra: `FUN_806505b0` at `0x806505B0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806505b0_FUN_806505b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `3600.0 / (sample as f32)`, where `sample` is the low halfword of the second
/// `0x8006A230` result.
///
/// # Side effects
/// Calls `0x8006A230` twice; the first result is discarded.
///
/// # Safety
/// `0x8006A230` must be safe to call twice and `0x807C8718` readable. A sample
/// of zero divides by zero exactly as the shipped `fdivs` does.
///
/// # Confidence
/// medium - the two calls, the `rlwinm r4,r3,0,16,31` mask and both constants
/// (`0x807C8718 = 3600.0`, `0x807C8720 = 2^52`) are literal. The ladder is
/// written as the plain `u16 as f32` widening the rest of the module uses for
/// this `lis 0x4330`/`lfd`/`fsubs` sequence; a strict single-precision reading
/// of the `fsubs` pair would subtract `2^31` from `2^31`.
pub unsafe fn fn_806505b0() -> f32 {
    // observed: the first probe result is discarded (`bl` with no consumer).
    let _ = call0_ret(0x8006_A230);
    let sample = (call0_ret(0x8006_A230) & 0xFFFF) as f32;
    platform::read_f32(crate::platform::rel(0x807C_8718)) / sample
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80650810` at `0x80650810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650810_FUN_80650810.c`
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
/// - Ghidra: `FUN_80650810` at `0x80650810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650810_FUN_80650810.c`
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
pub unsafe fn fn_80650810(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80650840` at `0x80650840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650840_FUN_80650840.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80650840` at `0x80650840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650840_FUN_80650840.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80650840(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0xC)
}
