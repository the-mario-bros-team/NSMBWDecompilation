//! `daWmCastle_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the `cobCastle` object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_8075ede0` at `0x8075ede0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ede0_FUN_8075ede0.c`
///
/// # Arguments
/// * `actor` - writable storage for the whole object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, stores `-1` at `+0x184`, installs
/// vtable `0x80814CA8` at `+0x60`, opens the render block at `+0x18C`, clears
/// the container word `+0x1A8`, resets the model `+0x1AC` with `0x8016A2F0`,
/// builds four 0x38-byte `cobCastleOpen` door slots at `+0x1B8` with
/// `0x802DC9A0` (callbacks `0x806F0060`/`0x8064B270`) and clears `+0x2B4`.
///
/// # Safety
/// `actor` must point to writable storage for the whole class and the render
/// globals must be initialised.
///
/// # Confidence
/// high - the vtable, the slot stride, the element count and every store are
/// literal; the two callbacks are recorded by address only.
pub unsafe fn fn_8075ede0(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_4CA8));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, actor + 0x1AC);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1B8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    platform::write_u32(actor + 0x2B4, 0);
    actor
}


/// Starts the `cobCastle` object: loads the castle model and runs its setup.
///
/// # Original
/// - Ghidra: `FUN_8075ef20` at `0x8075ef20` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075ef20_FUN_8075ef20.c`
///
/// # Arguments
/// * `actor` - the castle object.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Runs the model loader [`fn_8075f080`] (which fetches the same object through
/// `0x802DCD68`), copies the position into `+0x128..+0x130` with the word at
/// `0x807CECE8` at `+0x134`, rebuilds the transform through [`fn_8075f1c0`]
/// and then calls the 768-byte per-frame body `0x8075F270`.
///
/// # Safety
/// `actor` must be fully constructed and the resource manager initialised.
///
/// # Confidence
/// medium - every store and call is literal; `0x8075F270` is not translated in
/// this pass and is called by address only.
pub unsafe fn fn_8075ef20(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8075_F080u32), || fn_8075f080(actor));
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, platform::read_u32(crate::platform::rel(0x807C_ECE8)));
    crate::platform::in_frame(crate::platform::rel(0x8075_F1C0u32), || fn_8075f1c0(actor));
    // unknown: 0x8075F270 is the 768-byte per-frame body of the same object; it
    // is outside this pass and is called by address only.
    abi_call1!(crate::platform::rel(0x8075_F270), actor);
    1
}

/// Advances the `cobCastle` model animation.
///
/// # Original
/// - Ghidra: `FUN_8075f040` at `0x8075f040` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f040_FUN_8075f040.c`
///
/// # Arguments
/// * `actor` - the castle object; model at `+0x1AC`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls virtual slot `+0x14` on the model at `+0x1AC` with no extra argument.
///
/// # Safety
/// `+0x1AC` must hold a constructed model node.
///
/// # Confidence
/// high - the slot number and the constant return are literal.
pub unsafe fn fn_8075f040(actor: usize) -> u32 {
    vmethod0(actor + 0x1AC, 0x14);
    1
}

/// Loads `cobCastle` from `g3d/model.brres` and binds its four doors.
///
/// # Original
/// - Ghidra: `FUN_8075f080` at `0x8075f080` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f080_FUN_8075f080.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `mr r24,r3` right after it is the actor, and the epilogue `bl`
///   passes nothing (`void` routine).
///
/// # Arguments
/// - `actor`: the castle actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the render block at `+0x18C`, loads `g3d/model.brres`, stores the
/// container at `+0x1A8`, binds the `cobCastle` pane into `+0x1AC` (pass
/// `0x20`), then for each of four door names in the table at `0x80814C70`
/// builds a 0x38-byte slot at `+0x1B8`, writes the per-door byte from
/// `0x807CECF8` at `+0x1EC + i*0x38` and starts both animations with
/// `0x801680E0`/`0x80168FE0` at the rate `0x807CED08`. Finishes with
/// `0x800F2A20` and `0x800690E0`.
///
/// # Safety
/// `actor` must be live, the resource manager must be initialised and the four
/// door names must be readable.
///
/// # Confidence
/// medium - the strides, the flags table and both string arguments are literal;
/// the `0x801680E0`/`0x80168FE0` pair is identified by argument shape only.
pub unsafe fn fn_8075f080(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let container = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_4C90u32), // observed: "cobCastle"
        crate::platform::rel(0x8081_4C80u32)  // observed: "g3d/model.brres"
    );
    platform::write_u32(actor + 0x1A8, container);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + 0x1A8, crate::platform::rel(0x8081_4C90u32))]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1AC,
        model.as_mut_ptr() as u32,
        actor + 0x18C,
        0x20,
        1,
        0
    );
    for index in 0..4usize {
        let name = platform::read_u32(crate::platform::rel(0x8081_4C70) + index * 4);
        let mut binding = crate::platform::GuestLocal::new( model[0]);
        let mut pane = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, actor + 0x1A8, name));
        let slot = actor + 0x1B8 + index * 0x38;
        abi_call5!(
            0x8016_50D0,
            slot,
            (binding.as_mut_ptr() as *mut u32) as u32,
            (pane.as_mut_ptr() as *mut u32) as u32,
            actor + 0x18C,
            0
        );
        platform::write_u8(
            actor + 0x1EC + index * 0x38,
            platform::read_u8(crate::platform::rel(0x807C_ECF8) + index),
        );
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_ED08)), slot as u32);
        call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_ED08)), slot as u32);
    }
    abi_call1!(0x800F_2A20, actor + 0x1AC);
    abi_call1!(0x8006_90E0, actor + 0x18C);
}

/// Rebuilds the `cobCastle` transform and binds its scale.
///
/// # Original
/// - Ghidra: `FUN_8075f1c0` at `0x8075f1c0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f1c0_FUN_8075f1c0.c`
///
/// # Arguments
/// * `actor` - the castle object; position at `+0xAC`, angles at `+0x100`,
///   matrix at `+0x7C`, model at `+0x1AC`, scale at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix with `0x801C0BD0`, applies the three u16 angles with
/// `0x8016EF50`, then binds the matrix and the scale onto model `+0x1AC`.
///
/// # Safety
/// `actor` must be live and model `+0x1AC` constructed by [`fn_8075f080`].
///
/// # Confidence
/// high - identical to [`fn_8075c930`] except for the node offset, which is
/// literal.
pub unsafe fn fn_8075f1c0(actor: usize) {
    let x = platform::read_f32(actor + 0xAC);
    let y = platform::read_f32(actor + 0xB0);
    let z = platform::read_f32(actor + 0xB4);
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    let mut angle_y = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102)]);
    let mut angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        angle_x.as_mut_ptr(),
        angle_y.as_mut_ptr(),
        angle_z.as_mut_ptr()
    );
    abi_call2!(0x8016_A170, actor + 0x1AC, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1AC, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1AC, 0);
}

/// Clears the `cobCastle` door timer at `+0x29C`.
///
/// # Original
/// - Ghidra: `FUN_8075F570` at `0x8075F570` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f570_FUN_8075f570.c`
///
/// # Arguments
/// * `actor` - live castle-door object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x29C`.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - single store.
pub unsafe fn fn_8075f570(actor: usize) {
    platform::write_u32(actor + 0x29C, 0);
}

/// Spawns the `0x29D` "open" effect once and latches the door.
///
/// # Original
/// - Ghidra: `FUN_8075F980` at `0x8075F980` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f980_FUN_8075f980.c`
///
/// # Arguments
/// * `actor` - live castle-door object; latch `+0x2B0`, record `+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the latch, fills the three-word record at `+0x2A4` through
/// [`fn_8075fb30`] and calls `0x800F2A00` with effect id `0x29D`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - same latch/record/effect pattern as [`fn_80791c60`] with a different
/// effect id.
pub unsafe fn fn_8075f980(actor: usize) {
    if platform::read_u8(actor + 0x2B0) == 0 {
        platform::write_u8(actor + 0x2B0, 1);
        crate::platform::in_frame(crate::platform::rel(0x8075_FB30u32), || fn_8075fb30(actor, actor + 0x2A4));
        abi_call5!(
            0x800F_2A00,
            0x29D,
            actor,
            platform::read_u32(actor + 4),
            actor + 0x2A4,
            0
        );
    }
}

/// Writes the world position of a named bone into a three-word record.
///
/// # Original
/// - Ghidra: `FUN_8075FB30` at `0x8075FB30` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075fb30_FUN_8075fb30.c`
///
/// # Arguments
/// * `actor` - live castle-door object; model at `+0x1AC`.
/// * `destination` - address of the three-word output record.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x800FC4F0(destination, actor + 0x1AC, "Koopa")` and copies the
/// three words into the caller's record.
///
/// # Safety
/// `destination` must have room for three words and the model bone must exist.
///
/// # Confidence
/// high - the name pointer, the call and the three copies are literal.
pub unsafe fn fn_8075fb30(actor: usize, destination: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call3!(
        0x800F_C4F0,
        position.as_mut_ptr() as u32,
        actor + 0x1AC,
        crate::platform::rel(0x8081_4C9Cu32) // observed: "Koopa"
    );
    platform::write_u32(destination, position[0]);
    platform::write_u32(destination + 4, position[1]);
    platform::write_u32(destination + 8, position[2]);
    1
}

/// Offsets the actor position by a constant vector into a caller record.
///
/// # Original
/// - Ghidra: `FUN_8075FB90` at `0x8075FB90` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075fb90_FUN_8075fb90.c`
///
/// # Arguments
/// * `destination` - address of the three-float output vector.
/// * `actor` - live actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three floats (`position + 0x80814C18/1C/20`).
///
/// # Safety
/// `destination` must have room for three floats.
///
/// # Confidence
/// high - three additions and three stores.
pub unsafe fn fn_8075fb90(destination: usize, actor: usize) {
    let x = platform::read_f32(actor + 0xAC) + platform::read_f32(crate::platform::rel(0x8081_4C18));
    let y = platform::read_f32(actor + 0xB0) + platform::read_f32(crate::platform::rel(0x8081_4C1C));
    let z = platform::read_f32(actor + 0xB4) + platform::read_f32(crate::platform::rel(0x8081_4C20));
    platform::write_f32(destination, x);
    platform::write_f32(destination + 4, y);
    platform::write_f32(destination + 8, z);
}

/// Clears the castle-gate actor's local state and derives its gate state.
///
/// The body clears `+0x2B0`, `+0x298` and `+0x2A0`, derives `+0x298` from the
/// gate subsystem's mode (`0x800FD820`) and sub-queries, then publishes the
/// state through `0x801016B0`, posts scene messages `0x284`/`0x2A3` and ends in
/// the timer-clear tail `0x8075F570`.
///
/// # Original
/// - Ghidra: `FUN_8075f270` at `0x8075F270` (768 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f270_FUN_8075f270.c`
///
/// # Arguments
/// * `this` - gate actor; position `+0xAC..+0xB4`, model holder `+0x1AC`,
///   element `+0x1B8`, closed height `+0x1E0`, gate state `+0x298`, raised flag
///   `+0x2A0`, timer latch `+0x2B0` (owned by `0x8075F570`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three state words, re-syncs the model through its vtable slot
/// `+0x18`, seeds the element frame with `0x80168FE0`, posts state through
/// `0x801016B0` and cues `0x801016B0`/`0x800F2A00` messages, then runs
/// `0x8075F570`.
///
/// # Safety
/// `this` must be a live gate actor with a valid model at `+0x1AC`;
/// `0x8042A1AC`/`0x8042A1A0` must hold the two owner handles.
///
/// # Confidence
/// medium - every guard, immediate (`-1`, `9`, `10`, `0x1B`, `0x1C`, `200`) and
/// message id is literal, but `0x800FC0A0`/`0x800FBFB0` are called with the
/// previous call's return value in `r3` (Ghidra drops it) and `0x800FC370`'s
/// `r3` is the discarded return of the publish call, so its argument is
/// `// unknown:`.
pub unsafe fn fn_8075f270(this: usize) {
    // observed: `stb`/`stw`/`stb` clear the timer latch, the state and the
    // raised flag before any query runs.
    platform::write_u8(this + 0x2B0, 0);
    platform::write_i32(this + 0x298, -1);
    platform::write_u8(this + 0x2A0, 0);

    if abi_call1!(0x800F_D8A0, this) == 0 {
        if abi_call1!(0x800F_D820, this) == 1 {
            platform::write_i32(this + 0x298, 10);
        }
    } else {
        let mode = abi_call1!(0x800F_D820, this);
        if mode.wrapping_sub(2) <= 2 {
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_ED08)),
                (this + 0x1B8) as u32,
            );
            let handle = abi_call1!(0x800F_D920, this);
            if handle == 0 {
                platform::write_i32(this + 0x298, 9);
            } else {
                let inner = abi_call1!(0x800F_C0A0, handle);
                if inner == 0 {
                    platform::write_i32(this + 0x298, 0x1B);
                } else {
                    let leaf = abi_call1!(0x800F_BFB0, inner);
                    platform::write_i32(this + 0x298, if leaf == 0 { 9 } else { 0x1C });
                }
            }
            abi_call1!(crate::platform::rel(0x8075_F980), this);
        } else if mode == 6 {
            let sub = abi_call1!(0x800F_D880, this);
            platform::write_i32(this + 0x298, if sub == 0 { 0xB } else { 10 });
            abi_call1!(crate::platform::rel(0x8075_F980), this);
        } else if mode == 5 || mode == 7 {
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(crate::platform::rel(0x807C_ED08)),
                (this + 0x1B8) as u32,
            );
            platform::write_i32(this + 0x298, 9);
            abi_call1!(crate::platform::rel(0x8075_F980), this);
        } else if (mode == 0 || mode == 8) && abi_call1!(0x800F_D880, this) == 0 {
            platform::write_u8(this + 0x2A0, 1);
            vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
            call_f32_u32(
                0x8016_8FE0,
                platform::read_f32(this + 0x1E0) - platform::read_f32(crate::platform::rel(0x807C_ED10)),
                (this + 0x1B8) as u32,
            );
            abi_call1!(crate::platform::rel(0x8075_F980), this);
        }
    }

    if platform::read_i32(this + 0x298) >= 0 {
        abi_call5!(
            0x8010_16B0,
            platform::read_u32(0x8042_A1AC),
            platform::read_i32(this + 0x298) as u32,
            this,
            platform::read_u32(0x8042_A1A0),
            200u32
        );
    }

    // unknown: `0x800FC370` is entered with whatever `r3` the publish call left
    // behind; it takes no proven argument, so it is called as a zero-argument
    // predicate and its result is the handle the next query receives.
    let gate = call0_ret(0x800F_C370);
    if gate == 0 && abi_call1!(0x800F_BFB0, gate) != 0 {
        let state = platform::read_i32(this + 0x298);
        if (state as u32).wrapping_sub(0x1B) <= 1 {
            // observed: the destination of the first message is never read.
            // `addi r6,r1,0x14`, left unwritten: 0x800F2A00 keeps this slot's
            // address in `0x80429D98`.
            let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
            abi_call5!(
                0x800F_2A00,
                0x284u32,
                this,
                2u32,
                scratch.as_mut_ptr(),
                0u32
            );
            if platform::read_i32(this + 0x298) == 0x1C {
                // `addi r6,r1,8`: 0x800F2A00 keeps this slot's address in `0x80429D98`.
                let position = crate::platform::GuestLocal::at_frame(8, [
                    platform::read_f32(this + 0xAC),
                    platform::read_f32(this + 0xB0),
                    platform::read_f32(this + 0xB4) - platform::read_f32(crate::platform::rel(0x807C_ED10)),
                ]);
                abi_call5!(
                    0x800F_2A00,
                    0x2A3u32,
                    this,
                    0u32,
                    position.as_ptr(),
                    0u32
                );
            }
        }
        if abi_call1!(0x800F_D8A0, this) == 0 {
            // `addi r6,r1,0x14`: 0x800F2A00 keeps this slot's address in `0x80429D98`.
            let vector = crate::platform::GuestLocal::at_frame(0x14, [
                platform::read_f32(0x8037_7DC8),
                platform::read_f32(0x8037_7DCC),
                platform::read_f32(0x8037_7DD0),
            ]);
            abi_call5!(
                0x800F_2A00,
                0x284u32,
                this,
                1u32,
                vector.as_ptr(),
                0u32
            );
        }
    }

    abi_call1!(crate::platform::rel(0x8075_F570), this);
}

/// Runs the castle effect for profile `0x272` when such an object exists.
///
/// # Original
/// - Ghidra: `FUN_8075f9e0` at `0x8075F9E0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075f9e0_FUN_8075f9e0.c`
///
/// # Arguments
/// * `a` - first float argument, forwarded in `f1`.
/// * `b` - second float argument, forwarded in `f2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up profile `0x272` with `0x8016_2D50(0x272, 0)`; when the lookup
/// returns a non-null object, calls `0x8075_FA40` with that object in `r3` and
/// the two floats in `f1`/`f2`.
///
/// # Safety
/// The two floats must be acceptable to `0x8075_FA40`, which builds its `+0x260`
/// effect block from them.
///
/// # Confidence
/// high - Ghidra's `undefined8` parameters are the two `fmr f30,f1`/`fmr f31,f2`
/// saves; the raw `bl 0x8075fa40` leaves `r3` untouched after the
/// `0x80162d50` lookup, so the first callee argument is that lookup result.
/// The lookup itself keeps `0x80162d50(id, 0)`'s two literal arguments.
pub unsafe fn fn_8075f9e0(a: f32, b: f32) {
    let owner = abi_call2!(0x8016_2D50, 0x272, 0);
    if owner != 0 {
        // observed: the guest prototype keeps the owner in `r3` and the pair in
        // `f1`/`f2`; the host wrapper takes the floats first.
        crate::platform::in_frame(crate::platform::rel(0x8075_FA40u32), || fn_8075fa40(owner as usize, a, b));
    }
}

/// Rebuilds the `+0x1AC`/`+0x260` pair and fires the castle-attach event when
/// either probe reports the object as attached.
///
/// # Original
/// - Ghidra: `FUN_8075fa40` at `0x8075FA40` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075fa40_FUN_8075fa40.c`
///
/// # Arguments
/// * `this` - object allocated by `0x802DCD74`'s caller and filled by
///   `fn_8075f9e0`: transform at `+0x260`, sub-object at `+0x1AC`, model
///   selector at `+0xAC`.
/// * `f1` - first float argument (`f1` on entry), forwarded to `0x801680E0`.
/// * `f2` - second float argument (`f2` on entry), forwarded to `0x80168FE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80169020`/`0x801680C0` probes, resets the sub-object with
/// `0x80168520`, dispatches its vtable slot `+0x18`, stores the two floats,
/// then calls `0x80105240(manager, 0x4A, this+0xAC, 1)` and
/// `0x80103310(manager, 0x29, this+0x1AC, "cobCastle", 0, 0)`.
///
/// # Safety
/// `this` must be a live object of at least `0x264` bytes and the word at
/// `+0x1AC`  must be a valid vtable pointer.
///
/// # Confidence
/// high - every probe, the `0x807CED08` zero constant, the vtable slot `+0x18`
/// and all four call arguments are literal in the instruction stream.
pub unsafe fn fn_8075fa40(this: usize, f1: f32, f2: f32) {
    let probe = abi_call1!(0x8016_9020, this + 0x260);
    if probe != 0
        || platform::read_f32(crate::platform::rel(0x807C_ED08)) == f32_of_obj(0x8016_80C0, this + 0x260)
    {
        abi_call2!(0x8016_8520, this + 0x1AC, 0);
        let vtable = platform::read_u32(this + 0x1AC) as usize;
        let slot = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(slot, this + 0x1AC, this + 0x260);
        call_f32_u32(0x8016_80E0, f1, (this + 0x260) as u32);
        call_f32_u32(0x8016_8FE0, f2, (this + 0x260) as u32);
        abi_call4!(
            0x8010_5240,
            platform::read_u32(0x8043_A27C),
            0x4A,
            this + 0xAC,
            1
        );
        abi_call6!(
            0x8010_3310,
            platform::read_u32(0x8043_A26C),
            0x29,
            this + 0x1AC,
            crate::platform::rel(0x8081_4C90u32),
            0,
            0
        );
    }
}
