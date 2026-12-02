//! `daWmSurrender_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// `cobSurrender` prop (0x807A13B0..0x807A1B30)
//
// The actor is visible only as the resource strings `cobSurrender`,
// `cobSurrenderAppear` and `cobSurrenderFlap` plus the `flag02` effect at
// `0x8081C170`. It owns one BRRES (`g3d/model.brres`), one animation object at
// `+0x1A8` and two 0x38-byte clip slots at `+0x1E8`/`+0x220`.
// ---------------------------------------------------------------------------

/// Constructs the `cobSurrender` prop actor in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_807a13b0` at `0x807a13b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a13b0_FUN_807a13b0.c`
///
/// # Arguments
/// * `actor` - writable actor storage; the C treats it as fully built after
///   this call.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, stores `-1` at `+0x184`,
/// installs vtable `0x8081C178`, initialises the resource block at `+0x188`,
/// clears `+0x1A4`, builds the animation object at `+0x1A8` and creates the
/// two-slot callback table at `+0x1E8`.
///
/// # Safety
/// `actor` must be aligned, writable, and large enough for the animation and
/// callback blocks (`+0x220` and beyond).
///
/// # Confidence
/// high - the vtable, every offset and the callback geometry are literal.
pub unsafe fn fn_807a13b0(actor: usize) -> usize {
    // observed: 0x800F5FD0 is the shared actor base constructor; the export
    // loses its `this`, which the r3 calling convention supplies.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_C178));
    // unknown: 0x80069020 constructs the resource/accessor block at +0x188.
    abi_call1!(0x8006_9020, actor + 0x188);
    platform::write_u32(actor + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1A8);
    // unknown: 0x802DC9A0 builds a two-slot callback table (`0x38`-byte nodes)
    // from the animation-start and animation-update callbacks.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        2
    );
    actor
}


/// Starts the `cobSurrender` prop: loads the model, snapshots the position and
/// seeds the respawn timer.
///
/// # Original
/// - Ghidra: `FUN_807a14e0` at `0x807a14e0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a14e0_FUN_807a14e0.c`
///
/// # Arguments
/// * `actor` - live `cobSurrender` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls the model loader [`fn_807a1610`], copies the three position words to
/// `+0x128..+0x130`, stores `100.0f` at `+0x134`, calls [`fn_807a17f0`] and
/// starts animation slot `+0x1A8` with `0x8016A2A0(..., -1, 0x81)`.
///
/// # Safety
/// `actor` must be the object built by [`fn_807a13b0`].
///
/// # Confidence
/// high - the timer constant at `0x807D02E0` is `0x42C80000` = 100.0f in the
/// REL bytes, and every offset is literal.
pub unsafe fn fn_807a14e0(actor: usize) -> u32 {
    // observed: the C calls `FUN_807a1610()` with no argument list; r3 still
    // holds the actor at that point.
    crate::platform::in_frame(crate::platform::rel(0x807A_1610u32), || fn_807a1610(actor));
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, 0x42C8_0000);
    crate::platform::in_frame(crate::platform::rel(0x807A_17F0u32), || fn_807a17f0(actor));
    abi_call3!(0x8016_A2A0, actor + 0x1A8, 0xFFFF_FFFF, 0x81);
    1
}

/// Loads `g3d/model.brres` into the `cobSurrender` actor and binds the two
/// `cobSurrenderAppear` clips.
///
/// # Original
/// - Ghidra: `FUN_807a1610` at `0x807a1610` (468 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1610_FUN_807a1610.c`
///
/// # Arguments
/// * `actor` - live actor; resource block `+0x188`, BRRES handle `+0x1A4`,
///   animation object `+0x1A8`, clip slots `+0x1E8`/`+0x220`, direction byte
///   `+0x258`, appearance byte `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the resource block, loads the BRRES through `0x800DF180`, resolves
/// the model with `0x80239E30`, creates the animation object, fills both
/// `0x38`-byte clip slots (each clip start callback at `+0x21C` of its slot is
/// initialised from `0x807D02D8`/`0x807D02DC`), then selects the appear or
/// flap slot by [`fn_807a18a0`]. Clears `+0x124` when `0x800FD800` reports 4.
///
/// # Safety
/// `actor` must be live, the resource system must be initialised, and the
/// relocated pointer table at `0x8081C148` must be readable.
///
/// # Confidence
/// medium - every string, offset and constant is literal; the roles of
/// `0x800FD8A0`/`0x800FD800` (player-state and variant queries) are
/// `// inferred:` from their use as guards, and `0x802DCD68` is a compiler
/// save fragment that only supplies `r3`.
pub unsafe fn fn_807a1610(actor: usize) {
    // observed: 0x802DCD68 is a compiler save fragment that hands back r3;
    // the actor is therefore taken from the Rust parameter instead of calling
    // it.
    // unknown: 0x800690C0 builds the BRRES accessor, 0x80377C48 the arena.
    abi_call5!(
        0x8006_90C0,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    platform::write_u32(
        actor + 0x1A4,
        abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x8081_C160u32), // "cobSurrender"
            crate::platform::rel(0x8081_C150u32), // "g3d/model.brres"
        ),
    );
    // unknown: 0x80239E30 resolves one named model inside the BRRES.
    let model = abi_call2!(0x8023_9E30, actor + 0x1A4, crate::platform::rel(0x8081_C160u32));
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    // unknown: 0x80169D90 constructs one model-part adapter (`0x20` = part
    // size, 1 = initially visible).
    abi_call6!(
        0x8016_9D90,
        actor + 0x1A8,
        model_word.as_mut_ptr() as u32,
        actor + 0x188,
        0x20,
        1,
        0,
    );
    abi_call1!(0x800F_2A20, actor + 0x1A8);

    for slot in 0..2 {
        // The relocated table at 0x8081C148 holds the two clip-name pointers
        // ("cobSurrenderFlap" at `0x8081C14C`, then the appear clip).
        let clip = abi_call2!(
            0x8023_A0B0,
            actor + 0x1A4,
            platform::read_u32(crate::platform::rel(0x8081_C148) + slot * 4)
        );
        let mut model_word = crate::platform::GuestLocal::new( [model]);
        let mut clip_word = crate::platform::GuestLocal::new( [clip]);
        // unknown: 0x801650D0 binds one clip to one animation slot.
        abi_call5!(
            0x8016_50D0,
            actor + 0x1E8 + slot * 0x38,
            model_word.as_mut_ptr() as u32,
            clip_word.as_mut_ptr() as u32,
            actor + 0x188,
            0
        );
        // observed: 0x807D02D8 = 1, 0x807D02DC = 0 - the first slot starts
        // enabled, the second disabled.
        platform::write_u8(
            actor + 0x21C + slot * 0x38,
            platform::read_u32(crate::platform::rel(0x807D_02D8) + slot * 4) as u8,
        );
        call_f32_u32(
            0x8016_80E0,
            0.0,
            (actor + 0x1E8 + slot * 0x38) as u32,
        );
    }

    if abi_call1!(0x800F_D8A0, actor) != 0 {
        if crate::platform::in_frame(crate::platform::rel(0x807A_18A0u32), || fn_807a18a0(actor)) == 0 {
            call_f32_u32(0x8016_80E0, 1.0, (actor + 0x220) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (actor + 0x220) as u32);
            vmethod1(actor + 0x1A8, 0x18, (actor + 0x220) as u32);
            platform::write_u8(actor + 0x258, 0);
        } else {
            call_f32_u32(0x8016_80E0, 0.0, (actor + 0x1E8) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (actor + 0x1E8) as u32);
            vmethod1(actor + 0x1A8, 0x18, (actor + 0x1E8) as u32);
            platform::write_u8(actor + 0x258, 1);
        }
    }
    if abi_call1!(0x800F_D800, actor) == 4 {
        platform::write_u8(actor + 0x124, 0);
    }
    abi_call1!(0x8006_90E0, actor + 0x188);
}

/// Rebuilds the actor's transform from its three position words and three
/// 16-bit angles, then hands it to the animation object.
///
/// # Original
/// - Ghidra: `FUN_807a17f0` at `0x807a17f0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a17f0_FUN_807a17f0.c`
///
/// # Arguments
/// * `actor` - live actor; angles `+0x100..+0x104`, matrix `+0x7C`, animation
///   object `+0x1A8`, sub-transform `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the matrix at `+0x7C` with `0x801C0BD0`, rebuilds it from the three
/// angle words, then applies it to the animation object (`0x8016A170`) and the
/// sub-transform (`0x8016A150`), and selects index `0` (`0x8016A1A0`).
///
/// # Safety
/// `actor` must be live for the `+0x7C..+0x1A8` block.
///
/// # Confidence
/// medium - the offsets and the three-angle call shape are literal; the role
/// of `0x8016A170`/`0x8016A150`/`0x8016A1A0` is `// inferred:` from the
/// matrix they receive. The three position words loaded into the C locals
/// `local_14`/`local_10`/`local_c` are never read and are omitted.
pub unsafe fn fn_807a17f0(actor: usize) {
    // unknown: 0x801C0BD0 resets a transform, 0x8016EF50 builds one from three
    // 16-bit angles.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    let mut angle_x = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100), 0]);
    let mut angle_y = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102), 0]);
    let mut angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104), 0]);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x1A8, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A8, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A8, 0);
}

/// Reports whether the actor is in one of the "surrendering" player states.
///
/// # Original
/// - Ghidra: `FUN_807a18a0` at `0x807a18a0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a18a0_FUN_807a18a0.c`
///
/// # Arguments
/// * `actor` - the actor to query.
///
/// # Returns
/// `1` when the actor is a live player in state `2` that is not in the special
/// sub-state, or when the second query pair matches; `0` otherwise.
///
/// # Side effects
/// Calls the six `0x800FD840`/`0x800FD820`/`0x800FD860`/
/// `0x800FD8E0`/`0x800FD960` queries; writes nothing.
///
/// # Safety
/// `actor` must be a live actor accepted by those queries.
///
/// # Confidence
/// medium - the control flow and constants are literal; the six callees are
/// only known by address, so their individual roles are `// unknown:`.
pub unsafe fn fn_807a18a0(actor: usize) -> u32 {
    let mut result = 0;
    if abi_call1!(0x800F_D840, actor) != 0
        && abi_call1!(0x800F_D820, actor) == 2
        && abi_call1!(0x800F_D860, actor) == 0
    {
        result = 1;
    }
    if abi_call1!(0x800F_D8E0, actor) != 0 && abi_call1!(0x800F_D960, actor) == 0 {
        result = 1;
    }
    result
}

/// Plays the appear clip and its pickup effect once the actor is flagged.
///
/// # Original
/// - Ghidra: `FUN_807a1a90` at `0x807a1a90` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1a90_FUN_807a1a90.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x258`, model handle `+0x1A4`,
///   animation object `+0x1A8`, clip slot `+0x1E8`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns immediately when `+0x258` is zero. Otherwise binds the
/// `cobSurrenderAppear` clip, plays it at `5.0f` / `1.0f`, and asks
/// `0x80105240` to spawn effect `0x23` at the actor position.
///
/// # Safety
/// `actor` must be the object built by [`fn_807a13b0`].
///
/// # Confidence
/// medium - the constants and offsets are literal; the clip-name table at
/// `0x8081C148` is relocated at load time and `0x8042A27C` is an unnamed
/// main.dol effect manager (`// unknown:`).
pub unsafe fn fn_807a1a90(actor: usize) {
    if platform::read_u8(actor + 0x258) == 0 {
        return;
    }
    let clip = abi_call2!(
        0x8023_A0B0,
        actor + 0x1A4,
        platform::read_u32(crate::platform::rel(0x8081_C148))
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x1E8,
        actor + 0x1A8,
        clip_word.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        5.0,
        (actor + 0x1A8) as u32,
        (actor + 0x1E8) as u32,
    );
    call_f32_u32(0x8016_80E0, 1.0, (actor + 0x1E8) as u32);
    abi_call4!(
        0x8010_5240,
        platform::read_u32(0x8042_A27C),
        0x23,
        actor + 0xAC,
        1
    );
}

/// Plays the flap clip and the `flag02` effect, then clears the appear flag.
///
/// # Original
/// - Ghidra: `FUN_807a1b30` at `0x807a1b30` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a1b30_FUN_807a1b30.c`
///
/// # Arguments
/// * `actor` - live actor; direction byte `+0x258`, model handle `+0x1A4`,
///   animation object `+0x1A8`, clip slots `+0x1E8`/`+0x220`, flag `+0x139`.
/// * `variant` - the attack id compared with `0xD`.
///
/// # Returns
/// `1` when the actor is not flagged, or when the flap clip was played;
/// `0` when `0x80169020` reports the animation slot is still busy.
///
/// # Side effects
/// Binds and plays the `cobSurrenderFlap` clip at `5.0f` / `1.0f`, sets
/// `+0x139`, clears `+0x258`, and spawns sound `0x27` (`variant == 0xD`) or
/// `0x28` otherwise with the `flag02` argument string.
///
/// # Safety
/// `actor` must be the object built by [`fn_807a13b0`].
///
/// # Confidence
/// high - every offset, sound id and branch is literal; only the sound
/// manager at `0x8042A26C` is left `// unknown:`.
pub unsafe fn fn_807a1b30(actor: usize, variant: u32) -> u32 {
    if platform::read_u8(actor + 0x258) == 0 {
        return 1;
    }
    if abi_call1!(0x8016_9020, actor + 0x1E8) == 0 {
        return 0;
    }
    let clip = abi_call2!(
        0x8023_A0B0,
        actor + 0x1A4,
        platform::read_u32(crate::platform::rel(0x8081_C14C))
    );
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x220,
        actor + 0x1A8,
        clip_word.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        5.0,
        (actor + 0x1A8) as u32,
        (actor + 0x220) as u32,
    );
    call_f32_u32(0x8016_80E0, 1.0, (actor + 0x220) as u32);
    platform::write_u8(actor + 0x139, 1);
    platform::write_u8(actor + 0x258, 0);
    // unknown: 0x80103310 posts one sound event through 0x8042A26C.
    let sound = if variant == 0xD { 0x27 } else { 0x28 };
    abi_call6!(
        0x8010_3310,
        platform::read_u32(0x8042_A26C),
        sound,
        actor + 0x1A8,
        crate::platform::rel(0x8081_C170u32), // "flag02"
        0,
        0
    );
    1
}
