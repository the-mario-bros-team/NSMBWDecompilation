//! `daWmAnchor_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `da2DPlayer_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x80814310`, initialises the model instance at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8`, and creates the
/// animation slot at `+0x1B4` with callbacks `0x806F0060`/`0x8064B270`.
///
/// # Original
/// `FUN_8075A6C0`, `0x8075A6C0`, 124 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a6c0_FUN_8075a6c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `da2DPlayer_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x8016A2F0`, `0x802DC9A0` and writes the
/// fields listed above.
///
/// # Safety
/// `actor` must provide the full object size and be aligned.
///
/// # Confidence
/// high - the vtable and all offsets are explicit; the base-constructor `this`
/// at `0x800F5FD0` is reconstructed from the call shape shared by all 52 call
/// sites in the export.
pub unsafe fn fn_8075a6c0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is a shared actor base constructor; all 52 call
    // sites in the export lose its `this`, so the actor is passed explicitly.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4310));
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B4,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    actor
}


/// Rebuilds the actor position and starts the model/animation update.
///
/// Copies the current position (`+0xAC..+0xB4`) into the previous-position
/// words at `+0x128..+0x134`, then calls the model loader, the colour/transform
/// setup and the spawn-position setup.
///
/// # Original
/// `FUN_8075A7F0`, `0x8075A7F0`, 100 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a7f0_FUN_8075a7f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls `0x8075A9A0`, `0x8075AA50`, `0x8075AB00` and writes four position
/// words. Ghidra loses the argument of the first call (`FUN_8075a9a0()`); the
/// Rust passes `actor`, as the callee body requires.
///
/// # Safety
/// `actor` must be live and the model/resource objects initialised.
///
/// # Confidence
/// high - the lost `this` is the only reconstruction.
pub unsafe fn fn_8075a7f0(actor: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x8075_A9A0), actor);
    let previous_w = platform::read_u32(crate::platform::rel(0x807C_EB70));
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, previous_w);
    abi_call1!(crate::platform::rel(0x8075_AA50), actor);
    abi_call1!(crate::platform::rel(0x8075_AB00), actor);
    1
}

/// Loads the `cobAnchor` BRRES model for the 2-D player.
///
/// Creates the model instance at `+0x188`, loads `g3d/model.brres` through
/// `0x800DF180`, binds the `cobAnchor` resource at `+0x1A4`, and builds the
/// animation object at `+0x1A8`.
///
/// # Original
/// `FUN_8075A9A0`, `0x8075A9A0`, 172 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a9a0_FUN_8075a9a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x8016A3A0`,
/// `0x800F2A20`, `0x800690E0`; writes `+0x1A4` and the model/animation objects.
///
/// # Safety
/// `actor` and the main.dol resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the two string addresses (`0x80814300`, `0x808142F0`) identify the
/// `cobAnchor` resource and `g3d/model.brres` container.
pub unsafe fn fn_8075a9a0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; its first argument is
    // the resource manager at 0x8042A038 + 4.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_4300u32),
        crate::platform::rel(0x8081_42F0u32)
    );
    platform::write_u32(actor + 0x1A4, resource);

    // observed: the C takes the address of the resource field, not its value.
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + 0x1A4, crate::platform::rel(0x8081_4300u32));
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1A8,
        binding.as_ptr() as u32,
        actor + 0x188,
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, actor + 0x1A8);
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Applies the model's halfword source angles and colour to the actor.
///
/// Builds three two-halfword vectors from `+0x100`, `+0x102`, `+0x104`, applies
/// them through `0x8016EF50`, then copies the matrix and colour to the
/// animation object.
///
/// # Original
/// `FUN_8075AA50`, `0x8075AA50`, 176 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075aa50_FUN_8075aa50.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150`, `0x8016A1A0`.
/// Ghidra prints only the matrix argument of `0x801C0BD0`; the three float
/// locals it keeps (`+0xAC`, `+0xB0`, `+0xB4`) are that call's lost position
/// arguments, as the other `0x801C0BD0` call sites in the export show.
///
/// # Safety
/// `actor` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// medium - the halfword vectors are explicit, but the exact engine API of
/// `0x8016EF50` is not named.
pub unsafe fn fn_8075aa50(actor: usize) {
    let source_x = platform::read_u16(actor + 0x100);
    let source_y = platform::read_u16(actor + 0x102);
    let source_z = platform::read_u16(actor + 0x104);

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra lost them and printed only the matrix.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );

    // observed: each local is a two-halfword slot; the C sets only element 0
    // and leaves the second halfword unspecified.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, actor + 0x1A8, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A8, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A8, 0);
}

/// Places the 2-D player at the `cobKoopaShip` spawn or at the fallback point.
///
/// Looks up the `cobKoopaShip` object through the current scene, copies its
/// position into `+0xAC..+0xB4` (or writes a fallback constant), updates the
/// scene range check, and finally sets the colour/scale words at `+0xDC..+0xE4`
/// before calling [`fn_8075abe0`].
///
/// # Original
/// `FUN_8075AB00`, `0x8075AB00`, 220 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075ab00_FUN_8075ab00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80100530`, `0x801006E0`, `0x800F17B0`, `0x8075ABE0`; writes the
/// position and colour fields.
///
/// # Safety
/// The main.dol scene pointer at `0x8042A18C` and the actor must be valid.
///
/// # Confidence
/// medium - the `cobKoopaShip` string names the lookup, but the meaning of the
/// scene offsets `+0x338C` and `0xBF8` stride is inferred.
pub unsafe fn fn_8075ab00(actor: usize) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    // observed 0x8075AB28: `lwz r4,0x42A8(0x8081)` - 0x808142A8 holds the pointer to the "cobKoopaShip" C string.
    let found = abi_call3!(0x8010_0530, scene as u32, platform::read_u32(crate::platform::rel(0x8081_42A8usize)), 0);

    if found == 0 {
        let fallback = platform::read_f32(crate::platform::rel(0x807C_EB80));
        platform::write_f32(actor + 0xAC, fallback);
        platform::write_f32(actor + 0xB0, fallback);
        platform::write_f32(actor + 0xB4, fallback);
    } else {
        let found = found as usize;
        let offset = platform::read_i32(found + 8);
        let position = if offset == 0 {
            0
        } else {
            (found as isize + offset as isize) as usize
        };
        abi_call3!(0x8010_06E0, scene as u32, position as u32, actor + 0xAC);
    }

    // unknown: 0x800F17B0 updates the scene range object at
    // scene + scene[+0x338C] * 0xBF8 + 0x1A0.
    let index = platform::read_i32(scene + 0x338C) as isize;
    let range = (scene as isize + index * 0xBF8 + 0x1A0) as usize;
    abi_call2!(0x800F_17B0, range as u32, 1);

    let colour = platform::read_f32(crate::platform::rel(0x807C_EB84));
    platform::write_f32(actor + 0xDC, colour);
    platform::write_f32(actor + 0xE0, colour);
    platform::write_f32(actor + 0xE4, colour);
    abi_call1!(crate::platform::rel(0x8075_ABE0), actor);
}

/// Clears the 2-D player reset word at `+0x1F0`.
///
/// # Original
/// `FUN_8075ABE0`, `0x8075ABE0`, 12 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075abe0_FUN_8075abe0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `da2DPlayer_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word.
///
/// # Safety
/// `actor + 0x1F0` must be writable.
///
/// # Confidence
/// high - one store.
pub unsafe fn fn_8075abe0(actor: usize) {
    platform::write_u32(actor + 0x1F0, 0);
}
