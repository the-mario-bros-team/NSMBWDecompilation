//! `daWmSubPlayer_c`: 62 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// `character_SV` player-model actor tail (0x80780510..0x80783CD0)
// ---------------------------------------------------------------------------
//
// The two clusters below share the `0x8078` bucket but not a class. The first
// is the tail of the actor that builds a `character_SV` / `g3d/model.brres`
// model for one player slot (`+0x200` is the player number, `+0x1CC` the
// player view, `+0x28C` a 21-entry animation-handle array). Ghidra has no
// symbol for it, so the roles are marked `// inferred:` where they come from
// call sites. The second cluster is `cobHatenaSwitch`: `fn_807826b0` (already
// translated in the neighbouring region) loads the `cobHatenaSwitch` strings
// and uses the sub-objects that `fn_80782280` constructs.

/// Applies the per-player scale preset selected by `+0x200`.
///
/// # Original
/// - Ghidra: `FUN_80780510` at `0x80780510` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780510_FUN_80780510.c`
///
/// # Arguments
/// - `actor`: player-model actor; `+0x200` holds the player number.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scale at `+0xEC` and the three words at `+0x10C`, `+0x114` and
/// `+0x118` that the renderer reads as an animation scale/colour record.
///
/// # Safety
/// `actor` must be live for at least `0x11C` bytes.
///
/// # Confidence
/// high - the range guard, all four stores and the two multipliers are literal;
/// only the role of the `0x8042D0B0` triple is inferred.
pub unsafe fn fn_80780510(actor: usize) {
    // unknown: 0x8042D0B0/0B4/0B8 are the shared model unit-scale triple;
    // 0x807CF7B0 (0.5f) and 0x807CF7B4 (-0.5f) are the two presets.
    let unit = platform::read_f32(0x8042_D0B0);
    let state = platform::read_i32(actor + 0x200);
    if (state.wrapping_sub(2) as u32) < 4 {
        platform::write_f32(actor + 0x10C, unit);
        platform::write_u32(actor + 0x114, platform::read_u32(0x8042_D0B4));
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_F698)));
        platform::write_u32(actor + 0x118, platform::read_u32(0x8042_D0B8));
        return;
    }
    if state != 0 {
        if state != 1 {
            return;
        }
        let scaled = platform::read_f32(crate::platform::rel(0x807C_F7B4)) * unit;
        platform::write_u32(actor + 0x10C, platform::read_u32(crate::platform::rel(0x807C_F698)));
        platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x807C_F698)));
        platform::write_f32(actor + 0xEC, scaled);
        platform::write_f32(actor + 0x118, scaled);
        return;
    }
    platform::write_u32(actor + 0x10C, platform::read_u32(crate::platform::rel(0x807C_F698)));
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x807C_F698)));
    platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_F7B0)) * unit);
    platform::write_u32(actor + 0x118, platform::read_u32(crate::platform::rel(0x807C_F698)));
}

/// Scales the preset written by [`fn_80780510`] by an animation factor.
///
/// # Original
/// - Ghidra: `FUN_807805C0` at `0x807805C0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807805c0_FUN_807805c0.c`
///
/// # Arguments
/// - `factor`: animation scale factor (Ghidra prints `double`; every caller
///   loads it with `lfs`, so it is a single-precision value).
/// - `actor`: player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x114`, `+0x118` and, in the `0`/`1` states, `+0xEC`.
///
/// # Safety
/// `actor` must be live for at least `0x2AC` bytes.
///
/// # Confidence
/// medium - control flow and stores are literal, but the `+0x2A8` mode match
/// and the float/double ABI are inferred from the call sites.
pub unsafe fn fn_807805c0(factor: f32, actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_F698));
    let state = platform::read_i32(actor + 0x200);
    if (state.wrapping_sub(2) as u32) < 4 {
        let unit = platform::read_f32(0x8042_D0B0);
        let mode = platform::read_i32(actor + 0x2A8);
        let keep = (mode == 2 && factor == platform::read_f32(crate::platform::rel(0x807C_F668)))
            || (mode == 1 && factor == platform::read_f32(crate::platform::rel(0x807C_F66C)));
        let scale = if keep {
            unit
        } else {
            (unit as f64 * factor as f64) as f32
        };
        platform::write_f32(actor + 0x10C, scale);
        platform::write_u32(actor + 0x114, platform::read_u32(0x8042_D0B4));
        platform::write_u32(actor + 0xEC, zero);
        platform::write_u32(actor + 0x118, platform::read_u32(0x8042_D0B8));
        return;
    }
    if state != 0 {
        if state != 1 {
            return;
        }
        let scaled = (factor as f64 * platform::read_f32(actor + 0xEC) as f64) as f32;
        platform::write_u32(actor + 0x10C, zero);
        platform::write_u32(actor + 0x114, zero);
        platform::write_f32(actor + 0xEC, scaled);
        platform::write_f32(actor + 0x118, scaled);
        return;
    }
    platform::write_u32(actor + 0x10C, zero);
    platform::write_u32(actor + 0x114, zero);
    platform::write_f32(
        actor + 0xEC,
        (factor as f64 * platform::read_f32(actor + 0xEC) as f64) as f32,
    );
    platform::write_u32(actor + 0x118, zero);
}

/// Hands the offset between two anchor points to the shared position writer.
///
/// # Original
/// - Ghidra: `FUN_807806B0` at `0x807806B0` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807806b0_FUN_807806b0.c`
///
/// # Arguments
/// - `actor`: player-model actor with anchor handles at `+0x1F4` and `+0x1F8`
///   and an animation id at `+0x2D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves both anchor points and calls `0x800F6410` with either a fixed
/// one-axis offset (animations `0x15` / `0x16`) or the second minus the first.
///
/// # Safety
/// `actor` must be live and the scene at `0x8042A18C` initialised.
///
/// # Confidence
/// medium - every read, branch and call is literal; the meaning of the
/// `0x80100200` out-record and of the two animation ids is inferred.
pub unsafe fn fn_807806b0(actor: usize) {
    let scene = platform::read_u32(0x8042_A18C);
    let mut first = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0.0f32; 3]);
    // 0x80100200 resolves a scene anchor handle into a world position.
    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as u32,
        scene,
        platform::read_u32(actor + 0x1F4)
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as u32,
        scene,
        platform::read_u32(actor + 0x1F8)
    );
    let animation = platform::read_i32(actor + 0x2D8);
    let offset = crate::platform::GuestLocal::new( if animation == 0x15 {
        // unknown: 0x807CF6C0 (-1.0f) as the x offset of this animation.
        [platform::read_f32(crate::platform::rel(0x807C_F6C0)), 0.0, 0.0]
    } else if animation == 0x16 {
        // unknown: 0x807CF69C (1.0f) as the x offset of this animation.
        [platform::read_f32(crate::platform::rel(0x807C_F69C)), 0.0, 0.0]
    } else {
        [
            second[0] - first[0],
            second[1] - first[1],
            second[2] - first[2],
        ]
    });
    abi_call2!(0x800F_6410, actor, offset.as_ptr() as u32);
}

/// Counts how many entries of the global actor chain are active.
///
/// # Original
/// - Ghidra: `FUN_80780A40` at `0x80780A40` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780a40_FUN_80780a40.c`
///
/// # Arguments
/// - `this`: object whose low nibble at `+4` is the number of links to scan.
///
/// # Returns
/// `1` plus the number of scanned nodes whose `+0x124` flag byte is set.
///
/// # Safety
/// The chain at `0x8042A1A0` `+0x184` must be a valid linked list.
///
/// # Confidence
/// high - the nibble mask, the loop count and the flag test are literal.
pub unsafe fn fn_80780a40(this: usize) -> i32 {
    let mut count = 1;
    let links = platform::read_u32(this + 4) & 0xF;
    if links < 2 {
        return count;
    }
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let mut node = platform::read_u32(manager + 0x184) as usize;
    let mut remaining = links - 1;
    loop {
        // inferred: `+0x124` is the "alive / visible" byte used by the chain
        // walkers in this region.
        if platform::read_u8(node + 0x124) != 0 {
            count += 1;
        }
        node = platform::read_u32(node + 0x184) as usize;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    count
}

/// Finds the first chain node whose `+0x124` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80780B80` at `0x80780B80` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780b80_FUN_80780b80.c`
///
/// # Arguments
/// - `this`: object whose `+0x188` word starts the chain.
///
/// # Returns
/// The matching node address, or `0` when the chain ends.
///
/// # Side effects
/// None; the walk is read-only.
///
/// # Safety
/// Every `+0x188` link must be `0` or a readable node.
///
/// # Confidence
/// medium - Ghidra declares the body `void`, but the caller `0x80780FA0`
/// immediately reads `+0x188` of `r3`, so the register return is real.
pub unsafe fn fn_80780b80(this: usize) -> usize {
    let mut node = platform::read_u32(this + 0x188) as usize;
    while node != 0 {
        if platform::read_u8(node + 0x124) != 0 {
            return node;
        }
        node = platform::read_u32(node + 0x188) as usize;
    }
    node
}

/// Builds a spawn record from the manager anchor at `0x8042A1A0 + 0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80780BB0` at `0x80780BB0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780bb0_FUN_80780bb0.c`
///
/// # Arguments
/// - `out`: 12-byte output record (position plus angle word).
/// - `actor`: player-model actor passed through to the writer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80780BD0` with the manager position and the manager angle.
///
/// # Safety
/// `out` must be writable for 12 bytes; the manager pointer must be live.
///
/// # Confidence
/// medium - the wrapper and its four arguments are literal, but `0x80780BD0`
/// itself is not reconstructed.
pub unsafe fn fn_80780bb0(out: usize, actor: usize) {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        out,
        actor,
        manager + 0xAC,
        platform::read_u16(manager + 0x102) as i16
    );
}

/// Writes two words into the next free slot of the `+0x214` ring.
///
/// # Original
/// - Ghidra: `FUN_80780F50` at `0x80780F50` (68 bytes)
/// - Extent: `0x80780F50..0x80780F94` (68 bytes), closing `blr` at `0x80780F90`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780f50_FUN_80780f50.c`
///
/// # Arguments
/// - `this`: owner of the ring at `+0x214`.
/// - `first`: first word of the record.
/// - `second`: second word of the record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the ring through [`fn_80782000`] and stores both words.
///
/// # Safety
/// The ring at `+0x214` must be initialised and not full.
///
/// # Confidence
/// high - the slot request and the two stores are literal.
pub unsafe fn fn_80780f50(this: usize, first: u32, second: u32) {
    let slot = fn_80782000(this + 0x214);
    // observed: the C stores unconditionally, even when the ring is full and
    // fn_80782000 returns 0.
    platform::write_u32(slot, first);
    platform::write_u32(slot + 4, second);
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_807811B0` at `0x807811B0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811b0_FUN_807811b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a single `return` and the size is 4 bytes.
pub unsafe fn fn_807811b0() {
    // observed: the whole body is the `blr` instruction.
}

/// Re-checks the player swap pair for the current and previous player number.
///
/// # Original
/// - Ghidra: `FUN_807811C0` at `0x807811C0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811c0_FUN_807811c0.c`
///
/// # Arguments
/// - `this`: actor with the current player at `+0x200` and the previous one
///   at `+0x204`.
///
/// # Returns
/// Nothing; the pair test result is discarded, as in the C.
///
/// # Side effects
/// None beyond the pure test in [`fn_80781880`].
///
/// # Safety
/// `this` must be readable.
///
/// # Confidence
/// high - the two field reads and the call are literal.
pub unsafe fn fn_807811c0(this: usize) {
    fn_80781880(
        this,
        platform::read_u32(this + 0x200),
        platform::read_u32(this + 0x204),
    );
}

/// Returns the animation-length entry selected for this actor.
///
/// # Original
/// - Ghidra: `FUN_807812E0` at `0x807812E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807812e0_FUN_807812e0.c`
///
/// # Arguments
/// - `this`: player-model actor.
///
/// # Returns
/// The `f32` at `0x807CF63C + index * 4`, where `index` comes from
/// [`fn_80781380`].
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; the table at `0x807CF63C` must have at least
/// `index + 1` entries.
///
/// # Confidence
/// medium - the table read is literal, but Ghidra drops the `this` argument of
/// `0x80780A40`, so that call is reconstructed with `this`.
pub unsafe fn fn_807812e0(this: usize) -> f32 {
    let level = fn_80780a40(this);
    let index = crate::platform::in_frame(crate::platform::rel(0x8078_1380u32), || fn_80781380(this, level));
    platform::read_f32(crate::platform::rel(0x807C_F63C) + index as usize * 4)
}

/// Returns the animation angle entry selected for this actor.
///
/// # Original
/// - Ghidra: `FUN_80781330` at `0x80781330` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781330_FUN_80781330.c`
///
/// # Arguments
/// - `this`: player-model actor.
///
/// # Returns
/// The sign-extended `i16` at `0x807CF628 + index * 2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; the table at `0x807CF628` must have at least
/// `index + 1` entries.
///
/// # Confidence
/// medium - same dropped-argument reconstruction as [`fn_807812e0`].
pub unsafe fn fn_80781330(this: usize) -> i32 {
    let level = fn_80780a40(this);
    let index = crate::platform::in_frame(crate::platform::rel(0x8078_1380u32), || fn_80781380(this, level));
    platform::read_u16(crate::platform::rel(0x807C_F628) + index as usize * 2) as i16 as i32
}

/// Adds the character-mode offset table entry to a base index.
///
/// # Original
/// - Ghidra: `FUN_80781380` at `0x80781380` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781380_FUN_80781380.c`
///
/// # Arguments
/// - `this`: unused by the body; kept to match the C prototype.
/// - `base`: starting index (`param_2` in the export).
///
/// # Returns
/// `0` when the mode getter returns `0`, otherwise `base` plus
/// `0x807CF7E4[mode - 1]`.
///
/// # Side effects
/// Calls the imported getter `0x80100940` (through the REL thunk at
/// `0x807812D0`).
///
/// # Safety
/// No pointer is dereferenced; `this` may be anything.
///
/// # Confidence
/// medium - the table and the three offsets are literal, but modes above 3
/// index past the table in the C and are mapped to `0` here.
pub unsafe fn fn_80781380(this: usize, base: i32) -> i32 {
    let _ = this;
    let mode = call0_ret(0x8010_0940) as i32;
    if mode == 0 {
        return 0;
    }
    let offsets = [crate::platform::rel(0x807C_F7E4), crate::platform::rel(0x807C_F7E8), crate::platform::rel(0x807C_F7EC)];
    // unknown: the C indexes `local_18[mode - 1]` without a bound check.
    let offset = if mode >= 1 && mode <= 3 {
        platform::read_i32(offsets[mode as usize - 1])
    } else {
        0
    };
    base + offset
}

/// Tests whether two player numbers form one of the three swap pairs.
///
/// # Original
/// - Ghidra: `FUN_80781880` at `0x80781880` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781880_FUN_80781880.c`
///
/// # Arguments
/// - `_this`: unused; kept to match the C prototype.
/// - `first`: first player number.
/// - `second`: second player number.
///
/// # Returns
/// `1` for `(0,1)`, `(1,0)`, `(4,5)`, `(5,4)`, `(2,3)` or `(3,2)`;
/// `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - all six comparisons are literal and the C has no other branch.
pub unsafe fn fn_80781880(_this: usize, first: u32, second: u32) -> u32 {
    let paired = matches!(
        (first, second),
        (0, 1) | (1, 0) | (4, 5) | (5, 4) | (2, 3) | (3, 2)
    );
    paired as u32
}

/// Probes the scene for the anchor at `+0x1F8` with mask `0x400`.
///
/// # Original
/// - Ghidra: `FUN_807818F0` at `0x807818F0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807818f0_FUN_807818f0.c`
///
/// # Arguments
/// - `this`: player-model actor with an anchor handle at `+0x1F8`.
///
/// # Returns
/// `1` when the probe result is non-zero, else `0` (the C's
/// `(-result | result) >> 31`).
///
/// # Side effects
/// Calls `0x800F57A0` on the current scene `0x8042A18C`.
///
/// # Safety
/// The scene at `0x8042A18C` and its per-course block must be initialised.
///
/// # Confidence
/// high - the scene arithmetic, the mask and the sign trick are literal.
pub unsafe fn fn_807818f0(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518 + 0x3394;
    let hit = abi_call3!(0x800F_57A0, course, platform::read_u32(this + 0x1F8), 0x400);
    (hit.wrapping_neg() | hit) >> 31
}

/// Probes the scene for the anchor at `+0x1F8` with mask `0x800`.
///
/// # Original
/// - Ghidra: `FUN_80781950` at `0x80781950` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781950_FUN_80781950.c`
///
/// # Arguments
/// - `this`: player-model actor with an anchor handle at `+0x1F8`.
///
/// # Returns
/// `1` when the probe result is non-zero, else `0`.
///
/// # Side effects
/// Calls `0x800F57A0` on the current scene.
///
/// # Safety
/// Same as [`fn_807818f0`].
///
/// # Confidence
/// high - identical to [`fn_807818f0`] except for the mask.
pub unsafe fn fn_80781950(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518 + 0x3394;
    let hit = abi_call3!(0x800F_57A0, course, platform::read_u32(this + 0x1F8), 0x800);
    (hit.wrapping_neg() | hit) >> 31
}

/// Tests whether the manager's `+0x27C` word equals `5`.
///
/// # Original
/// - Ghidra: `FUN_80781B40` at `0x80781B40` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781b40_FUN_80781b40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `*(0x8042A1A0) + 0x27C` is `5`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The manager pointer at `0x8042A1A0` must be live.
///
/// # Confidence
/// high - the load, the subtraction and the `cntlzw >> 5` idiom are literal.
pub unsafe fn fn_80781b40() -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let value = platform::read_u32(manager + 0x27C);
    value.wrapping_sub(5).leading_zeros() >> 5
}

/// Tests whether the character byte at `+0x151` equals `expected`.
///
/// # Original
/// - Ghidra: `FUN_80781C30` at `0x80781C30` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c30_FUN_80781c30.c`
///
/// # Arguments
/// - `this`: actor whose `+0x1CC` player view holds the character byte.
/// - `expected`: character id to compare against.
///
/// # Returns
/// `1` when the byte equals `expected`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player view pointer at `+0x1CC` must be live.
///
/// # Confidence
/// high - the two dereferences and the `cntlzw >> 5` idiom are literal.
pub unsafe fn fn_80781c30(this: usize, expected: u32) -> u32 {
    let view = platform::read_u32(this + 0x1CC) as usize;
    let object = platform::read_u32(view + 4) as usize;
    let character = platform::read_u8(object + 0x151) as u32;
    character.wrapping_sub(expected).leading_zeros() >> 5
}

/// Returns the `0x80354E80` attribute bit for the current character.
///
/// # Original
/// - Ghidra: `FUN_80781C50` at `0x80781C50` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c50_FUN_80781c50.c`
///
/// # Arguments
/// - `this`: actor whose `+0x1CC` player view holds the character byte.
///
/// # Returns
/// Bit `0` of the word at `0x80354E80 + character * 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player view pointer at `+0x1CC` must be live.
///
/// # Confidence
/// high - the table address, the stride and the mask are literal.
pub unsafe fn fn_80781c50(this: usize) -> u32 {
    let view = platform::read_u32(this + 0x1CC) as usize;
    let object = platform::read_u32(view + 4) as usize;
    let character = platform::read_u8(object + 0x151) as usize;
    platform::read_u32(0x8035_4E80 + character * 4) & 1
}

/// Switches the actor to a new anchor handle and copies its position.
///
/// # Original
/// - Ghidra: `FUN_80781CB0` at `0x80781CB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781cb0_FUN_80781cb0.c`
///
/// # Arguments
/// - `this`: player-model actor; `+0x1F4` is the current anchor handle and
///   `+0x1FC` the previous one.
/// - `handle`: new anchor handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rotates the handle words and writes the resolved position to
/// `+0xAC..+0xB4`.
///
/// # Safety
/// `this` must be live and the scene at `0x8042A18C` initialised.
///
/// # Confidence
/// high - the two stores, the resolve call and the three writes are literal.
pub unsafe fn fn_80781cb0(this: usize, handle: u32) {
    platform::write_u32(this + 0x1FC, platform::read_u32(this + 0x1F4));
    platform::write_u32(this + 0x1F4, handle);
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        point.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        handle
    );
    platform::write_u32(this + 0xAC, point[0].to_bits());
    platform::write_u32(this + 0xB0, point[1].to_bits());
    platform::write_u32(this + 0xB4, point[2].to_bits());
}

/// Reserves the next record of an 8-byte ring buffer.
///
/// # Original
/// - Ghidra: `FUN_80782000` at `0x80782000` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782000_FUN_80782000.c`
///
/// # Arguments
/// - `ring`: record ring with capacity `+4`, base `+8`, live count `+0xC` and
///   tail index `+0x10`.
///
/// # Returns
/// Address of the new 8-byte slot, or `0` when the ring is full.
///
/// # Side effects
/// Increments the live count and advances the tail index with wrap.
///
/// # Safety
/// `ring` must be initialised and the base pointer valid for `capacity`
/// records.
///
/// # Confidence
/// high - the capacity test, wrap and stride are literal.
pub unsafe fn fn_80782000(ring: usize) -> usize {
    let count = platform::read_u32(ring + 0xC);
    let capacity = platform::read_u32(ring + 4);
    if capacity <= count {
        return 0;
    }
    platform::write_u32(ring + 0xC, count + 1);
    let mut index = platform::read_i32(ring + 0x10).wrapping_add(count as i32);
    if capacity as i32 <= index {
        index -= capacity as i32;
    }
    platform::read_u32(ring + 8) as usize + index as usize * 8
}

/// Releases the oldest record of an 8-byte ring buffer.
///
/// # Original
/// - Ghidra: `FUN_80782050` at `0x80782050` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782050_FUN_80782050.c`
///
/// # Arguments
/// - `ring`: record ring with capacity `+4`, base `+8`, live count `+0xC` and
///   head index `+0x10`.
///
/// # Returns
/// Address of the released 8-byte slot, or `0` when the ring is empty.
///
/// # Side effects
/// Decrements the live count and advances the head index with wrap.
///
/// # Safety
/// `ring` must be initialised; the base pointer must be valid.
///
/// # Confidence
/// high - the empty test, the wrap and the stride are literal.
pub unsafe fn fn_80782050(ring: usize) -> usize {
    if platform::read_i32(ring + 0xC) == 0 {
        return 0;
    }
    let head = platform::read_i32(ring + 0x10);
    let next = head + 1;
    platform::write_i32(ring + 0x10, next);
    if platform::read_i32(ring + 4) <= next {
        platform::write_i32(ring + 0x10, 0);
    }
    platform::write_i32(ring + 0xC, platform::read_i32(ring + 0xC) - 1);
    platform::read_u32(ring + 8) as usize + head as usize * 8
}

/// Assigns the ring capacity and allocates its record storage.
///
/// # Original
/// - Ghidra: `FUN_80782100` at `0x80782100` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782100_FUN_80782100.c`
///
/// # Arguments
/// - `ring`: record ring whose vtable drives the call at slot `+0x14`.
/// - `capacity`: number of 8-byte records.
/// - `heap`: allocator handle, or `0` for the default at `0x8042AE10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the capacity at `+4`, allocates `capacity * 8` bytes through
/// `0x802B9270`, stores the base at `+8` and calls vtable slot `+0x14`.
///
/// # Safety
/// `ring` must point to a live object whose vtable has a valid slot `+0x14`.
///
/// # Confidence
/// medium - the stores and the allocator call are literal; the vtable slot and
/// the allocator's `(size, heap, align)` argument order are inferred.
pub unsafe fn fn_80782100(ring: usize, capacity: u32, heap: u32) {
    platform::write_u32(ring + 4, capacity);
    let arena = if heap == 0 {
        platform::read_u32(0x8042_AE10)
    } else {
        heap
    };
    let base = abi_call3!(0x802B_9270, capacity << 3, arena, 4);
    platform::write_u32(ring + 8, base);
    vmethod1(ring, 0x14, arena);
}

/// Heap constructor of the `character_SV` player-model actor.
///
/// # Original
/// - Ghidra: `FUN_8077e150` at `0x8077E150` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e150_FUN_8077e150.c`
///
/// # Arguments
/// * `actor` - freshly allocated actor; `+4` carries the player slot in its low
///   nibble and the base class reads it as a bit field.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the player view (`+0x1CC`) through `0x802B9210`/`0x800D6CC0` and
/// configures it with `0x800D6DF0`; allocates the 21-entry animation-handle
/// array at `+0x28C` (`0x290` = `0x15`); registers the model with
/// `0x800F6710(actor, "character_SV", "g3d/model.brres", "character_SV", 1)`.
///
/// # Safety
/// `actor` must be a live allocation of the class size; the main.dol slot
/// tables and both allocators must be initialised.
///
/// # Confidence
/// medium - the two resource strings, the count `0x15` and the allocation sizes
/// are literal; `0x80354E60`/`0x80354E70` and the four-word `0x807CF770` table
/// are `// unknown:` and described only by their use as indices.
pub unsafe fn fn_8077e150(actor: usize) {
    let flags = platform::read_u32(actor + 4);
    let slot = (flags & 0xF) as usize;
    // unknown: 0x80354E60 maps the slot to an index into 0x80354E70; the byte
    // taken from the second table selects the view variant.
    let table_index = platform::read_u32(0x8035_4E60 + slot * 4) as usize;
    let variant = platform::read_u32(0x8035_4E70 + table_index * 4) & 0xFF;

    let storage = abi_call1!(0x802B_9210, 0xC);
    let mut view = 0u32;
    if storage != 0 {
        // unknown: the table at 0x807CF770 holds {0, 1, 3, 2}; the slot picks
        // one word, which 0x800D6CC0 stores in the new view record.
        view = abi_call2!(
            0x800D_6CC0,
            storage,
            platform::read_u32(crate::platform::rel(0x807C_F770) + slot * 4)
        );
    }
    platform::write_u32(actor + 0x1CC, view);
    abi_call4!(0x800D_6DF0, view, flags & 0xF, variant, 1);

    platform::write_i32(actor + 0x290, 0x15);
    let array = abi_call1!(0x802B_9250, 0x54) as usize;
    platform::write_u32(actor + 0x28C, array as u32);
    let count = platform::read_i32(actor + 0x290);
    let mut index = 0i32;
    let mut offset = 0usize;
    while index < count {
        let handle = abi_call1!(0x802B_9210, 0xC);
        platform::write_u32(array + offset, handle);
        offset += 4;
        index += 1;
    }

    abi_call5!(0x800F_6710, actor, crate::platform::rel(0x8081_84A8u32), crate::platform::rel(0x8081_84B8u32), crate::platform::rel(0x8081_84A8u32), 1);
}

/// Re-selects the idle animation and resets the model matrix.
///
/// # Original
/// - Ghidra: `FUN_8077e570` at `0x8077E570` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e570_FUN_8077e570.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animation selector `0x8077E410` with slot `0`, feeds the model
/// frame position through `0x800B2F10` and calls the model vtable slot `0x84`.
///
/// # Safety
/// `actor` must be live; `+0x1CC` must point to a valid player view.
///
/// # Confidence
/// medium - the three calls and the `- 1.0f` offset are literal; the role of
/// `+0x50` inside the model is `// inferred:` from its use as a frame index.
pub unsafe fn fn_8077e570(actor: usize) {
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 0, 0xFFFF_FFFF);
    let view = platform::read_u32(actor + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;
    f32_of_f32(
        0x800B_2F10,
        platform::read_f32(model + 0x50) - platform::read_f32(crate::platform::rel(0x807C_F69C)),
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    // observed: the export prints no argument, but the model is still in `r3`.
    abi_call1!(refresh, model);
}

/// Snaps the model to the per-player bone offset and clears the effect flag.
///
/// # Original
/// - Ghidra: `FUN_8077e5e0` at `0x8077E5E0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e5e0_FUN_8077e5e0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls model vtable slot `0x5C` with the three floats at `+0x29C..+0x2A4` of
/// the parameter block, refreshes the frame index through `0x800B2F10`, calls
/// vtable slot `0x84` and clears `+0x2F8`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - the three-float call and the flag store are literal; the meaning of
/// the `+0x298` fifth argument is `// inferred:` (a bone/motion index).
pub unsafe fn fn_8077e5e0(actor: usize) {
    let slot = platform::read_u32(actor + 0x294) as usize;
    let view = platform::read_u32(actor + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;
    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        platform::read_f32(slot + 0x29C),
        platform::read_f32(slot + 0x2A0),
        0.0,
        model as u32,
        platform::read_u32(slot + 0x298),
    );
    f32_of_f32(
        0x800B_2F10,
        platform::read_f32(model + 0x50) - platform::read_f32(crate::platform::rel(0x807C_F69C)),
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    abi_call1!(refresh, model);
    platform::write_u8(actor + 0x2F8, 0);
}

/// Drops the actor back to the idle state `0`.
///
/// # Original
/// - Ghidra: `FUN_8077e680` at `0x8077E680` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e680_FUN_8077e680.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x20C`, `+0x18C`, `+0x2A4` and the state word `+0x1D0`, and calls
/// [`fn_8077e570`] plus `0x800FDC80`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four stores, the state reset and both calls are literal.
pub unsafe fn fn_8077e680(actor: usize) {
    platform::write_u8(actor + 0x20C, 0);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || fn_8077e570(actor));
    abi_call1!(0x800F_DC80, actor);
    platform::write_u8(actor + 0x18C, 0);
    platform::write_u8(actor + 0x2A4, 0);
    platform::write_i32(actor + 0x1D0, 0);
}

/// Latches the spawn position and hands control to the next phase.
///
/// # Original
/// - Ghidra: `FUN_8077e6d0` at `0x8077E6D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e6d0_FUN_8077e6d0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x268` is clear it copies the manager-anchored position into
/// `+0xAC..+0xB4`; then, depending on `0x807811D0` and the `+0x220` word, calls
/// [`fn_8077e760`] or `0x80780010`.
///
/// # Safety
/// `actor` must be live and the manager global initialised.
///
/// # Confidence
/// medium - the latch, the guard and the two branches are literal; the
/// `+0x268` byte is `// inferred:` (a "position already latched" flag).
pub unsafe fn fn_8077e6d0(actor: usize) {
    if platform::read_u8(actor + 0x268) == 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        fn_80780bb0(position.as_mut_ptr() as usize, actor);
        platform::write_f32(actor + 0xAC, position[0]);
        platform::write_f32(actor + 0xB0, position[1]);
        platform::write_f32(actor + 0xB4, position[2]);
    }
    if abi_call1!(crate::platform::rel(0x8078_11D0), actor) == 0 {
        if platform::read_i32(actor + 0x220) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_E760u32), || fn_8077e760(actor));
        }
    } else {
        abi_call1!(crate::platform::rel(0x8078_0010), actor);
    }
}

/// Decides how the landing is resolved: rebound, respawn, or plain state `1`.
///
/// # Original
/// - Ghidra: `FUN_8077e760` at `0x8077E760` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e760_FUN_8077e760.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the ring through `0x80780E20`, writes the 8-byte-per-member offset
/// `+0x210`, and branches on the `+0x20C`/`+0x2A4` flags and the `+0x26C`
/// selector to [`fn_8077fb20`], [`fn_8077e9d0`], `0x8077EDE0` or a position
/// snap through [`fn_80780bb0`]; otherwise it sets state `1`.
///
/// # Safety
/// `actor` must be live; the ring at `+0x214` and the global manager must be
/// initialised.
///
/// # Confidence
/// medium - every store and branch is literal; `// observed:` `0x807811C0`
/// tail-calls `0x80781880`, so the value it leaves in `r3` is the predicate used
/// by the C and is called here as that pair directly.
pub unsafe fn fn_8077e760(actor: usize) {
    abi_call1!(crate::platform::rel(0x8078_0E20), actor);
    platform::write_u8(actor + 0x18C, 1);
    let members = fn_80780a40(actor);
    platform::write_i32(actor + 0x210, (members - 1) * 8);
    if platform::read_u8(actor + 0x2A4) != 0 {
        platform::write_i32(actor + 0x210, 0);
    }

    // observed: `bl 0x807811C0` (loads +0x200/+0x204, then `b 0x80781880`);
    // 0x80781180 is the tail of the previous function.
    let aligned = abi_call3!(
        crate::platform::rel(0x8078_11C0),
        actor,
        platform::read_u32(actor + 0x200),
        platform::read_u32(actor + 0x204)
    );
    let rebind = platform::read_i32(actor + 0x210) == 0
        && (platform::read_u8(actor + 0x20C) == 0 || aligned != 0);
    if rebind {
        crate::platform::in_frame(crate::platform::rel(0x8077_FB20u32), || fn_8077fb20(actor));
        return;
    }

    if platform::read_u8(actor + 0x20C) == 1 && aligned == 0 {
        let branch = platform::read_i32(actor + 0x26C);
        if branch == 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_E9D0u32), || fn_8077e9d0(actor));
        } else if branch == 1 {
            let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                target.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                platform::read_u32(actor + 0x1F8)
            );
            crate::platform::in_frame(crate::platform::rel(0x8077_EDE0u32), || fn_8077ede0(actor, target.as_ptr() as usize));
        } else if branch == 2 {
            platform::write_u32(actor + 0x1F4, platform::read_u32(actor + 0x1F8));
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            fn_80780bb0(position.as_mut_ptr() as usize, actor);
            platform::write_f32(actor + 0xAC, position[0]);
            platform::write_f32(actor + 0xB0, position[1]);
            platform::write_f32(actor + 0xB4, position[2]);
        }
        return;
    }

    platform::write_i32(actor + 0x1D0, 1);
}

/// Starts the respawn sequence at state `2`.
///
/// # Original
/// - Ghidra: `FUN_8077e9d0` at `0x8077E9D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e9d0_FUN_8077e9d0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x807807E0`, [`fn_807806b0`], [`fn_80780510`], sets `+0x2A4`, state
/// `2` and the `-1` sentinel at `+0x2D4`.
///
/// # Safety
/// `actor` must be live and the player tables initialised.
///
/// # Confidence
/// high - all three calls, the flag, the state and the sentinel are literal.
pub unsafe fn fn_8077e9d0(actor: usize) {
    platform::call1(crate::platform::rel(0x8078_07E0), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x8078_06B0u32), || fn_807806b0(actor));
    fn_80780510(actor);
    platform::write_u8(actor + 0x2A4, 1);
    platform::write_i32(actor + 0x1D0, 2);
    platform::write_i32(actor + 0x2D4, -1);
}

/// Places the actor at a spawned target and plays the two respawn sounds.
///
/// # Original
/// - Ghidra: `FUN_8077ede0` at `0x8077EDE0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ede0_FUN_8077ede0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `target` - 12-byte target vector copied to `+0x2AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the vector, calls `0x80780D00` with the parameter block scale and
/// angle, plays sound `0` (stop) and `1` through `0x80105060`, then clears
/// `+0x20C`, resets `+0x2D4` to `-1` and sets state `3`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - the vector copy, the four call argument lists and the state writes
/// are literal; the sound ids are `// observed:` only.
pub unsafe fn fn_8077ede0(actor: usize, target: usize) {
    platform::write_u32(actor + 0x2AC, platform::read_u32(target));
    platform::write_u32(actor + 0x2B0, platform::read_u32(target + 4));
    platform::write_u32(actor + 0x2B4, platform::read_u32(target + 8));

    let slot = platform::read_u32(actor + 0x294) as usize;
    call_f64_u32x4(
        crate::platform::rel(0x8078_0D00),
        platform::read_f32(slot + 0x14) as f64,
        actor as u32,
        0,
        (actor + 0x2AC) as u32,
        platform::read_u16(slot + 0x1E) as i16 as i32 as u32,
    );

    let view = platform::read_u32(actor + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;
    abi_call4!(
        0x8010_4FD0,
        platform::read_u32(0x8042_A27C),
        0,
        platform::read_u8(model + 0x151) as u32,
        platform::read_u8(model + 0x152) as u32
    );
    call_f32_u32x4(
        0x8010_5060,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        1,
        platform::read_u8(model + 0x151) as u32,
        platform::read_u8(model + 0x152) as u32,
    );
    platform::write_u8(actor + 0x20C, 0);
    platform::write_i32(actor + 0x2D4, -1);
    platform::write_i32(actor + 0x1D0, 3);
}

/// Rebuilds the ring record and enters the climb state `8`.
///
/// # Original
/// - Ghidra: `FUN_8077f0c0` at `0x8077F0C0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f0c0_FUN_8077f0c0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two 24-byte records through `0x8077F7E0` and `0x80780BD0`, stores the
/// resulting target at `+0x2AC..+0x2B4`, writes the chain-member count to
/// `+0x2BC`, runs `0x800FDC80` twice, sets `+0x18C`, calls [`fn_8077e570`] and
/// zeroes `+0xEC`/`+0x10C`.
///
/// # Safety
/// `actor` must be live; the manager global and the ring must be initialised.
///
/// # Confidence
/// medium - the stores and the two calls are literal; the `+0x2B8` countdown
/// value `10` and the `+0x2BC` role are `// inferred:` from the surrounding
/// states.
pub unsafe fn fn_8077f0c0(actor: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 6]);
    abi_call2!(crate::platform::rel(0x8077_F7E0), record.as_mut_ptr() as u32, actor);
    let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        target.as_mut_ptr() as u32,
        actor,
        record.as_ptr() as u32,
        platform::read_u16(platform::read_u32(0x8042_A1A0) as usize + 0x102) as i16 as i32 as u32
    );
    platform::write_u32(actor + 0x2AC, target[0]);
    platform::write_u32(actor + 0x2B0, target[1]);
    platform::write_u32(actor + 0x2B4, target[2]);
    platform::write_u32(actor + 0x2B8, 0);
    if fn_80780a40(actor) == 1 {
        platform::write_u32(actor + 0x2B8, 10);
    }
    abi_call1!(0x800F_DC80, actor);
    let members = fn_80780a40(actor);
    platform::write_u32(actor + 0x2BC, members as u32);
    platform::write_i32(actor + 0x1D0, 8);
    abi_call1!(0x800F_DC80, actor);
    platform::write_u8(actor + 0x18C, 1);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || fn_8077e570(actor));
    let zero = platform::read_u32(crate::platform::rel(0x807C_F698));
    platform::write_u32(actor + 0xEC, zero);
    platform::write_u32(actor + 0x10C, zero);
}

/// Snaps to the current player parameter block and enters the fall state `9`.
///
/// # Original
/// - Ghidra: `FUN_8077f270` at `0x8077F270` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f270_FUN_8077f270.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_8077e570`], stores the block angle `+0xB8` as the `+0x2B8`
/// countdown, copies the position into `+0x2AC..+0x2B4` with a main.dol height
/// offset, plays the animation and sound `7`, and sets state `9`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - all stores and calls are literal; `0x8042D0BC` is an unidentified
/// main.dol float (`// unknown:`).
pub unsafe fn fn_8077f270(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || fn_8077e570(actor));
    let slot = platform::read_u32(actor + 0x294) as usize;
    platform::write_i32(actor + 0x2B8, platform::read_u16(slot + 0xB8) as i16 as i32);
    platform::write_u32(actor + 0x2AC, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x2B4, platform::read_u32(actor + 0xB4));
    platform::write_f32(
        actor + 0x2B0,
        platform::read_f32(actor + 0xB0) - platform::read_f32(0x8042_D0BC),
    );

    let view = platform::read_u32(actor + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;
    abi_call4!(
        crate::platform::rel(0x8079_EE70),
        platform::read_u32(actor + 0x1F4),
        actor + 0xAC,
        platform::read_u8(model + 0x151) as u32,
        platform::read_u8(model + 0x152) as u32
    );
    call_f32_u32x4(
        0x8010_5060,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        7,
        platform::read_u8(model + 0x151) as u32,
        platform::read_u8(model + 0x152) as u32,
    );
    platform::write_i32(actor + 0x1D0, 9);
}

/// Swaps the animation pair and enters the throw state `10`.
///
/// # Original
/// - Ghidra: `FUN_8077f3c0` at `0x8077F3C0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f3c0_FUN_8077f3c0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `animation` - new animation id written to `+0x1F4`.
/// * `pending` - pending animation id written to `+0x1F8`.
/// * `branch` - selector written to `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Saves `+0x1F4` into `+0x1FC`, writes the three arguments, clears `+0x2B8`,
/// sets state `10` and raises `+0x18C`.
///
/// # Safety
/// `actor` must be live for at least `0x2B9` bytes.
///
/// # Confidence
/// high - four stores, the state write and the flag are literal.
pub unsafe fn fn_8077f3c0(actor: usize, animation: u32, pending: u32, branch: u32) {
    platform::write_u32(actor + 0x1FC, platform::read_u32(actor + 0x1F4));
    platform::write_u32(actor + 0x1F4, animation);
    platform::write_u32(actor + 0x1F8, pending);
    platform::write_u32(actor + 0x26C, branch);
    platform::write_u32(actor + 0x2B8, 0);
    platform::write_i32(actor + 0x1D0, 10);
    platform::write_u8(actor + 0x18C, 1);
}

/// Rises from the block scale to the player scale and enters state `11`.
///
/// # Original
/// - Ghidra: `FUN_8077f4a0` at `0x8077F4A0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f4a0_FUN_8077f4a0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8077e570`], plays sound `7`, saves `+0x200` into `+0x204`, selects
/// a new `+0x200` through `0x800F3330`, spawns/reads the `0x282` object, sets
/// the three scale words to `0.01f`, offsets the target by `60.0f` in `y`, sets
/// state `11` and stores the per-frame growth `(block - 0.01) / 30` at `+0x30C`.
///
/// # Safety
/// `actor` must be live; the scene manager at `0x8042A18C` must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the `0x3F08`-strided scene base
/// and the meaning of `0x282` are `// unknown:`.
pub unsafe fn fn_8077f4a0(actor: usize) {
    platform::write_u8(actor + 0x18C, 1);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || fn_8077e570(actor));
    let slot = platform::read_u32(actor + 0x294) as usize;
    platform::write_i32(actor + 0x2B8, platform::read_u16(slot + 0xB8) as i16 as i32);

    let view = platform::read_u32(actor + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;
    call_f32_u32x4(
        0x8010_5060,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        7,
        platform::read_u8(model + 0x151) as u32,
        platform::read_u8(model + 0x152) as u32,
    );
    platform::write_u32(actor + 0x204, platform::read_u32(actor + 0x200));

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = scene + platform::read_i32(scene + 0x338C) as usize * 0x3F08 + 0x5C7F4;
    let kind = abi_call3!(
        0x800F_3330,
        course,
        platform::read_u32(actor + 0x1F4),
        platform::read_u32(actor + 0x1F8)
    );
    platform::write_u32(actor + 0x200, kind);

    let spawned =
        abi_call2!(0x800F_9BE0, 0x282, platform::read_u32(actor + 0x1F4)) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_F6B0));
    let x = platform::read_u32(spawned + 0xAC);
    let z = platform::read_u32(spawned + 0xB4);
    let mut y = platform::read_f32(spawned + 0xB0);
    platform::write_f32(actor + 0xDC, scale);
    platform::write_f32(actor + 0xE0, scale);
    platform::write_f32(actor + 0xE4, scale);
    let factor = platform::read_f32(crate::platform::rel(0x807C_F790));
    let block_scale = platform::read_f32(slot + 0x18);
    y += platform::read_f32(crate::platform::rel(0x807C_F78C));
    platform::write_u32(actor + 0x2AC, x);
    platform::write_f32(actor + 0x2B0, y);
    platform::write_u32(actor + 0x2B4, z);
    platform::write_i32(actor + 0x1D0, 0xB);
    platform::write_f32(actor + 0x30C, (block_scale - scale) / factor);
}

/// Grows the model each frame until it reaches the target anchor.
///
/// # Original
/// - Ghidra: `FUN_8077f5b0` at `0x8077F5B0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f5b0_FUN_8077f5b0.c`
///
/// # Arguments
/// * `actor` - player-model actor; `+0x30C` is the per-frame scale step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the step to all three scale words; once `0x80160D10` reports the actor
/// inside the block, copies the manager scale into `+0xDC..+0xE4`, decrements
/// `+0x2B8`, and at `-1` pops the `+0x214` ring, rebuilds the vector through
/// [`fn_8077f830`] and re-enters [`fn_8077ede0`].
///
/// # Safety
/// `actor` must be live; `+0x294` and the ring must be valid.
///
/// # Confidence
/// medium - the three adds, the guard and the pop sequence are literal; the
/// `+0xC0` radius is `// inferred:` from its use as a distance limit.
pub unsafe fn fn_8077f5b0(actor: usize) {
    let step = platform::read_f32(actor + 0x30C);
    platform::write_f32(actor + 0xE4, platform::read_f32(actor + 0xE4) + step);
    platform::write_f32(actor + 0xDC, platform::read_f32(actor + 0xDC) + step);
    platform::write_f32(actor + 0xE0, platform::read_f32(actor + 0xE0) + step);

    let slot = platform::read_u32(actor + 0x294) as usize;
    if call_f32_u32x2(
        0x8016_0D10,
        platform::read_f32(slot + 0xC0),
        (actor + 0xAC) as u32,
        (actor + 0x2AC) as u32,
    ) != 0
    {
        let manager = platform::read_u32(0x8042_A1A0) as usize;
        let count = platform::read_i32(actor + 0x2B8) - 1;
        platform::write_u32(actor + 0xDC, platform::read_u32(manager + 0xDC));
        platform::write_u32(actor + 0xE0, platform::read_u32(manager + 0xE0));
        platform::write_u32(actor + 0xE4, platform::read_u32(manager + 0xE4));
        platform::write_i32(actor + 0x2B8, count);
        if count < 0 {
            fn_80782050(actor + 0x214);
            let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
            crate::platform::in_frame(crate::platform::rel(0x8077_F830u32), || fn_8077f830(record.as_mut_ptr() as usize, actor));
            crate::platform::in_frame(crate::platform::rel(0x8077_EDE0u32), || fn_8077ede0(actor, record.as_ptr() as usize));
        }
    }
}

/// Builds a proxy position from the pending anchor, offset per direction.
///
/// # Original
/// - Ghidra: `FUN_8077f670` at `0x8077F670` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f670_FUN_8077f670.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor; `+0x1F8` is the pending animation id and
///   `+0x200` the direction selector.
/// * `count` - chain-member count; each member adds `50.0f` of offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills `out` with the `0x80100200` anchor and shifts `z` (selectors `2`/`3`)
/// or `x` (selectors `4`/`5`) by `count * 50.0f`.
///
/// # Safety
/// `actor` must be live and the scene manager initialised; `out` must be
/// writable for 12 bytes.
///
/// # Confidence
/// medium - the four branches are literal; `// observed:` the
/// `0x43300000`/`2^52` pair is the integer-to-double conversion, so the exported
/// expression reduces to `count as f32 * 50.0f`, which is what is written here.
pub unsafe fn fn_8077f670(out: usize, actor: usize, count: i32) {
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        platform::read_u32(actor + 0x1F8)
    );
    platform::write_f32(out, anchor[0]);
    platform::write_f32(out + 4, anchor[1]);
    platform::write_f32(out + 8, anchor[2]);

    let offset = count as f32 * platform::read_f32(crate::platform::rel(0x807C_F670));
    match platform::read_i32(actor + 0x200) {
        2 => platform::write_f32(out + 8, anchor[2] - offset),
        3 => platform::write_f32(out + 8, anchor[2] + offset),
        4 => platform::write_f32(out, anchor[0] + offset),
        5 => platform::write_f32(out, anchor[0] - offset),
        _ => {}
    }
}

/// [`fn_8077f670`] with the chain-member count read from the actor.
///
/// # Original
/// - Ghidra: `FUN_8077f7e0` at `0x8077F7E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f7e0_FUN_8077f7e0.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80780a40`] and then [`fn_8077f670`].
///
/// # Safety
/// Same as [`fn_8077f670`].
///
/// # Confidence
/// high - the two calls are literal and the argument order is explicit.
pub unsafe fn fn_8077f7e0(out: usize, actor: usize) {
    let members = fn_80780a40(actor);
    crate::platform::in_frame(crate::platform::rel(0x8077_F670u32), || fn_8077f670(out, actor, members));
}

/// Builds the respawn vector from the current anchor and block reach.
///
/// # Original
/// - Ghidra: `FUN_8077f830` at `0x8077F830` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f830_FUN_8077f830.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor; `+0x200` is the direction selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills `out` with the `0x80100200` anchor for `+0x1F4` and shifts one axis by
/// the block reach `+0xBC` of the parameter block.
///
/// # Safety
/// `actor` must be live; `out` must be writable for 12 bytes.
///
/// # Confidence
/// high - the anchor call, the four branches and the reach reads are literal.
pub unsafe fn fn_8077f830(out: usize, actor: usize) {
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        platform::read_u32(actor + 0x1F4)
    );
    platform::write_f32(out, anchor[0]);
    platform::write_f32(out + 4, anchor[1]);
    platform::write_f32(out + 8, anchor[2]);

    let slot = platform::read_u32(actor + 0x294) as usize;
    let reach = platform::read_f32(slot + 0xBC);
    match platform::read_i32(actor + 0x200) {
        2 => platform::write_f32(out + 8, anchor[2] + reach),
        3 => platform::write_f32(out + 8, anchor[2] - reach),
        4 => platform::write_f32(out, anchor[0] - reach),
        5 => platform::write_f32(out, anchor[0] + reach),
        _ => {}
    }
}

/// Records the respawn anchor and enters state `4`.
///
/// # Original
/// - Ghidra: `FUN_8077f910` at `0x8077F910` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f910_FUN_8077f910.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Picks the manager's `+0x230` slot when `0x800F57A0` accepts it, otherwise
/// `+0x22C`; converts that index through `0x80100200`, rotates it with
/// `0x80780BD0` and stores the result at `+0x298..+0x2A0`; clears `+0x2A4` and
/// `+0x20C`.
///
/// # Safety
/// `actor` must be live; the scene manager and its `0x16518`-strided table must
/// be initialised.
///
/// # Confidence
/// medium - the slot selection, the conversion and the three stores are
/// literal; the `0x16518`/`0x3394` scene base is `// unknown:`.
pub unsafe fn fn_8077f910(actor: usize) {
    platform::write_i32(actor + 0x1D0, 4);
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let candidate = platform::read_i32(manager + 0x230);
    let mut chosen = platform::read_i32(manager + 0x22C);
    if candidate >= 0 {
        let scene = platform::read_u32(0x8042_A18C) as usize;
        let table = scene + platform::read_i32(scene + 0x338C) as usize * 0x16518 + 0x3394;
        if abi_call3!(0x800F_57A0, table, candidate as u32, 0x800) != 0 {
            chosen = candidate;
        }
    }

    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        chosen as u32
    );
    let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        target.as_mut_ptr() as u32,
        actor,
        anchor.as_ptr() as u32,
        platform::read_u16(manager + 0x102) as i16 as i32 as u32
    );
    platform::write_u32(actor + 0x298, target[0]);
    platform::write_u32(actor + 0x29C, target[1]);
    platform::write_u32(actor + 0x2A0, target[2]);
    platform::write_u8(actor + 0x2A4, 0);
    platform::write_u8(actor + 0x20C, 0);
}

/// Drives the state-`4` anchor: snap when aligned, else finish the respawn.
///
/// # Original
/// - Ghidra: `FUN_8077fa10` at `0x8077FA10` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fa10_FUN_8077fa10.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `0x807811D0` reports alignment it copies `+0x298..+0x2A0` into the
/// target, then either measures the distance with `0x80160AE0` and returns to
/// idle through [`fn_8077e680`] (within `FLT_EPSILON`), or hands over to
/// [`fn_8077e760`] / `0x80780010`. Each path first shifts `+0x1F4` to `+0x1FC`.
///
/// # Safety
/// `actor` must be live; `+0x294` and the ring must be valid.
///
/// # Confidence
/// medium - the guard, the shifts and the three exits are literal; the
/// `0x80160AE0` argument list is `// observed:` (0.1f, 10.0f, 1.0f, actor,
/// vector).
pub unsafe fn fn_8077fa10(actor: usize) {
    let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
    target[0] = platform::read_f32(actor + 0x298);
    target[1] = platform::read_f32(actor + 0x29C);
    target[2] = platform::read_f32(actor + 0x2A0);

    if abi_call1!(crate::platform::rel(0x8078_11D0), actor) == 0 {
        platform::write_f32(actor + 0x1D8, target[0]);
        platform::write_f32(actor + 0x1DC, target[1]);
        platform::write_f32(actor + 0x1E0, target[2]);
        if platform::read_i32(actor + 0x220) == 0 {
            let distance = call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x807C_F7A0)),
                platform::read_f32(crate::platform::rel(0x807C_F7A4)),
                platform::read_f32(crate::platform::rel(0x807C_F69C)),
                actor as u32,
                target.as_mut_ptr() as u32,
            );
            if (distance.abs() as f32) <= platform::read_f32(crate::platform::rel(0x807C_F7A8)) {
                platform::write_u32(actor + 0x1FC, platform::read_u32(actor + 0x1F4));
                platform::write_u32(actor + 0x1F4, platform::read_u32(actor + 0x1F8));
                crate::platform::in_frame(crate::platform::rel(0x8077_E680u32), || fn_8077e680(actor));
            }
        } else {
            platform::write_u32(actor + 0x1FC, platform::read_u32(actor + 0x1F4));
            platform::write_u32(actor + 0x1F4, platform::read_u32(actor + 0x1F8));
            crate::platform::in_frame(crate::platform::rel(0x8077_E760u32), || fn_8077e760(actor));
        }
    } else {
        platform::write_u32(actor + 0x1FC, platform::read_u32(actor + 0x1F4));
        platform::write_u32(actor + 0x1F4, platform::read_u32(actor + 0x1F8));
        abi_call1!(crate::platform::rel(0x8078_0010), actor);
    }
}

/// Opens the rebound window and enters state `5`.
///
/// # Original
/// - Ghidra: `FUN_8077fb20` at `0x8077FB20` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fb20_FUN_8077fb20.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x20C`, calls `0x807807E0` and writes state `5`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the flag, the call and the state store are literal.
pub unsafe fn fn_8077fb20(actor: usize) {
    platform::write_u8(actor + 0x20C, 1);
    platform::call1(crate::platform::rel(0x8078_07E0), actor as u32);
    platform::write_i32(actor + 0x1D0, 5);
}

/// Enters the dead state `12` and hides the model.
///
/// # Original
/// - Ghidra: `FUN_8077fd50` at `0x8077FD50` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fd50_FUN_8077fd50.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes state `12` and clears `+0x18C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two stores are literal.
pub unsafe fn fn_8077fd50(actor: usize) {
    platform::write_i32(actor + 0x1D0, 0xC);
    platform::write_u8(actor + 0x18C, 0);
}

/// Re-applies the player scale and enters the land state `6`.
///
/// # Original
/// - Ghidra: `FUN_8077fd80` at `0x8077FD80` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fd80_FUN_8077fd80.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_807806b0`] and [`fn_80780510`], writes state `6` and resets the
/// `-1` sentinel at `+0x2D4`.
///
/// # Safety
/// `actor` must be live and the player tables initialised.
///
/// # Confidence
/// high - both calls and both stores are literal.
pub unsafe fn fn_8077fd80(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8078_06B0u32), || fn_807806b0(actor));
    fn_80780510(actor);
    platform::write_i32(actor + 0x1D0, 6);
    platform::write_i32(actor + 0x2D4, -1);
}

/// Initialises the player-position record and the height scale.
///
/// # Original
/// - Ghidra: `FUN_8077E250` at `0x8077E250` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e250_FUN_8077e250.c`
///
/// # Arguments
/// * `this` - owner: follow flag at `+0x124`, position at `+0xAC`, scale at
///   `+0xDC`, message id at `+0x2D8`, `+0x18C` byte and `+0x2F8` byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the `0x80780BB0` position into `+0xAC`, mirrors the master fields at
/// `[0x8042A1A0]+0x102/0x240` and `+0xDC/E0/E4`, selects the scale from the
/// `[0x8042A1A0]+0x27C` mode, resolves the message id through `0x80775080`,
/// clears `+0x2F8` and calls `0x8077E680`.
///
/// # Safety
/// `this` must be a live owner and `[0x8042A1A0]` initialised.
///
/// # Confidence
/// high - the nine switch arms, the three scale constants and the two
/// indirections through `[0x8042A1A0]` are literal; the `unaff_GQR0` head/tail
/// is the documented spill noise.
pub unsafe fn fn_8077e250(this: usize) {
    if platform::read_u8(this + 0x124) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(crate::platform::rel(0x8078_0BB0), position.as_mut_ptr() as u32, this);
        platform::write_u32(this + 0xAC, position[0]);
        platform::write_u32(this + 0xB0, position[1]);
        platform::write_u32(this + 0xB4, position[2]);
    }

    let master = platform::read_u32(0x8042_A1A0) as usize;
    platform::write_u32(this + 0x200, platform::read_u32(master + 0x240));
    platform::write_u16(this + 0x1E6, platform::read_u16(master + 0x102));

    let mut scale = platform::read_f32(crate::platform::rel(0x807C_F69C));
    match platform::read_u32(master + 0x27C) {
        2 => {
            platform::write_u32(this + 0xAC, platform::read_u32(master + 0xAC));
            platform::write_u32(this + 0xB0, platform::read_u32(master + 0xB0));
            platform::write_u32(this + 0xB4, platform::read_u32(master + 0xB4));
            platform::write_u8(this + 0x18C, 1);
        }
        3 | 4 => {
            platform::write_u32(this + 0xAC, platform::read_u32(master + 0xAC));
            scale = platform::read_f32(crate::platform::rel(0x807C_F780));
            platform::write_u32(this + 0xB0, platform::read_u32(master + 0xB0));
            platform::write_u32(this + 0xB4, platform::read_u32(master + 0xB4));
        }
        5 | 6 | 7 | 9 => {
            platform::write_u32(this + 0xAC, platform::read_u32(master + 0xAC));
            platform::write_u32(this + 0xB0, platform::read_u32(master + 0xB0));
            platform::write_u32(this + 0xB4, platform::read_u32(master + 0xB4));
        }
        8 => {
            platform::write_u32(this + 0x200, platform::read_u32(master + 0x23C));
        }
        10 => {
            platform::write_u32(this + 0xAC, platform::read_u32(master + 0xAC));
            scale = platform::read_f32(crate::platform::rel(0x807C_F6B0));
            platform::write_u32(this + 0xB0, platform::read_u32(master + 0xB0));
            platform::write_u32(this + 0xB4, platform::read_u32(master + 0xB4));
        }
        0x0B | 0x0C => {
            platform::write_u32(this + 0xAC, platform::read_u32(master + 0xAC));
            platform::write_u32(this + 0xB0, platform::read_u32(master + 0xB0));
            platform::write_u32(this + 0xB4, platform::read_u32(master + 0xB4));
        }
        _ => {}
    }

    // unknown: 0x80775080 resolves the message id for the volume singleton.
    let message = abi_call2!(
        crate::platform::rel(0x8077_5080),
        platform::read_u32(0x8042_A18C),
        platform::read_u32(this + 0x1F4)
    );
    platform::write_u32(this + 0x2D8, message);

    let model = platform::read_u32(this + 0x294) as usize;
    let value = platform::read_f32(model + 0x18) * scale;
    platform::write_f32(this + 0xDC, value);
    platform::write_f32(this + 0xE0, value);
    platform::write_f32(this + 0xE4, value);
    // observed: the export re-reads the master pointer after the 0x80775080 call.
    let master = platform::read_u32(0x8042_A1A0) as usize;
    platform::write_u32(this + 0xDC, platform::read_u32(master + 0xDC));
    platform::write_u32(this + 0xE0, platform::read_u32(master + 0xE0));
    platform::write_u32(this + 0xE4, platform::read_u32(master + 0xE4));

    platform::write_u8(this + 0x2F8, 0);
    abi_call1!(crate::platform::rel(0x8077_E680), this);
}

/// Fits a sphere/arc through three points and writes the resulting positions.
///
/// # Original
/// - Ghidra: `FUN_807813f0` at `0x807813F0` (696 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807813f0_FUN_807813f0.c`
///
/// # Arguments
/// * `this` - owner: instance count `+0x290`, result pointer table `+0x28C`.
/// * `a`, `b`, `c` - three live three-`f32` vectors; `b` is the apex, `a` and
///   `c` the ends.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one three-float position per instance through
/// `0x807816B0` into `*(*(this+0x28C) + i*4)`.
///
/// # Safety
/// `a`, `b`, `c` must be readable three-float vectors; `this+0x28C` must hold a
/// pointer table with `this+0x290` entries.
///
/// # Confidence
/// high - the arc-cosine clamp to `[-1, 1]`, the `180/pi` conversion and the
/// `|angle - 180| >= 10` sign fix are literal. Two notes: only the
/// `u.z*v.x - u.x*v.z` cross component is tested (`0x8078155C`), and the
/// `0x807816B0` call site sets `r7 = i` with no eighth argument (the third
/// vector is dead by then - the counter overwrote `r28` at `0x807815F4`).
pub unsafe fn fn_807813f0(this: usize, a: usize, b: usize, c: usize) {
    let mut u = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut v = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut lane = 0usize;
    while lane < 3 {
        u[lane] = platform::read_f32(a + lane * 4) - platform::read_f32(b + lane * 4);
        v[lane] = platform::read_f32(c + lane * 4) - platform::read_f32(b + lane * 4);
        lane += 1;
    }

    let len_u = call_f32_1(0x801C_14C0, u.as_ptr() as u32);
    let dot = u[2] * v[2] + u[0] * v[0] + u[1] * v[1];
    let len_v = call_f32_1(0x801C_14C0, v.as_ptr() as u32);

    let mut cosine = (dot / len_u) / len_v;
    let one = platform::read_f32(crate::platform::rel(0x807C_F69C));
    let minus_one = platform::read_f32(crate::platform::rel(0x807C_F6C0));
    if cosine > one {
        cosine = one;
    } else if cosine < minus_one {
        cosine = minus_one;
    }
    let angle = f32_of_f32(0x802E_8608, cosine);
    let mut degrees = (platform::read_f32(crate::platform::rel(0x807C_F7F0)) * angle) / platform::read_f32(crate::platform::rel(0x807C_F7F4));

    // observed: `fcmpo` + `cror 2,1,2` + `bne` - the sign fix runs unless the
    // angle is already within ten degrees of 180.
    let straight = (degrees.abs() - platform::read_f32(crate::platform::rel(0x807C_F7F0))).abs();
    if platform::read_f32(crate::platform::rel(0x807C_F7A4)) <= straight {
        let cross_x = u[2] * v[0] - u[0] * v[2];
        if cross_x < platform::read_f32(crate::platform::rel(0x807C_F698)) {
            degrees = -degrees;
        }
    }

    // observed: the two edges are rebuilt and re-measured, then their length
    // difference becomes the integer `delta` handed to 0x807816B0.
    let mut near = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut far = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut lane = 0usize;
    while lane < 3 {
        near[lane] = platform::read_f32(a + lane * 4) - platform::read_f32(b + lane * 4);
        far[lane] = platform::read_f32(c + lane * 4) - platform::read_f32(b + lane * 4);
        lane += 1;
    }
    let near_length = call_f32_1(0x801C_14C0, near.as_ptr() as u32);
    let far_length = call_f32_1(0x801C_14C0, far.as_ptr() as u32);
    let delta = (far_length - near_length) as i32;

    let count = platform::read_i32(this + 0x290);
    let mut index: i32 = 0;
    while index < count {
        let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
        // observed: `xoris 0x8000` + `lfd 0x807CF798` (2^52 + 2^31) - the
        // signed-int conversion of `delta`.
        let delta_value = f64::from_bits(
            0x4330_0000_0000_0000u64 | ((delta as u32 ^ 0x8000_0000) as u64),
        ) - read_f64(crate::platform::rel(0x807C_F798));
        call_f32x2_u32x5(
            crate::platform::rel(0x8078_16B0),
            delta_value as f32,
            degrees,
            result.as_mut_ptr() as u32,
            this as u32,
            a as u32,
            b as u32,
            index as u32,
        );
        let position = ptr_at(ptr_at(this + 0x28C) + index as usize * 4);
        platform::write_u32(position, result[0]);
        platform::write_u32(position + 4, result[1]);
        platform::write_u32(position + 8, result[2]);
        index += 1;
    }
}

/// Selects the rider pose and rebuilds the hand attachment.
///
/// # Original
/// - Ghidra: `FUN_807807e0` at `0x807807E0` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807807e0_FUN_807807e0.c`
///
/// # Arguments
/// * `this` - rider: pose table `+0x294`, model source `+0x1CC`, character
///   `+0x1F4`, variant `+0x1F8`, cached pose `+0x2D8`, attachment `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the pose index through `0x80775030`, compares the two candidate
/// heights, switches the model through `0x8077E410`, then attaches
/// `wrist_l1`/`wrist_r1` (index 6) or the generated attachment name through
/// `0x80103410`.
///
/// # Safety
/// `this` must be a live rider; `[0x8042A18C]`, `[0x8042A26C]`,
/// `[0x80429F7C]` and the `+0x294`/`+0x1CC` tables must be valid.
///
/// # Confidence
/// high - the two `0x80103410` argument shapes (index 6 versus the shifted
/// `0x80100970`/`0x80100A50` form) and the `0x16`/`0x8B` fallback are literal.
pub unsafe fn fn_807807e0(this: usize) {
    let manager = platform::read_u32(0x8042_A18C);
    let index = abi_call3!(
        crate::platform::rel(0x8077_5030),
        manager,
        platform::read_u32(this + 0x1F4),
        platform::read_u32(this + 0x200)
    ) as i32;
    let table = platform::read_u32(this + 0x294) as usize;
    let mut value = platform::read_u32(table + index as usize * 12 + 0x298);

    if platform::call1(0x8010_0F70, index as u32) != 0 {
        let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call3!(
            0x8010_0200,
            first.as_mut_ptr() as u32,
            manager,
            platform::read_u32(this + 0x1F4)
        );
        let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call3!(
            0x8010_0200,
            second.as_mut_ptr() as u32,
            manager,
            platform::read_u32(this + 0x1F8)
        );
        // observed: the stream tests the second vector's Y against the first's.
        if second[1] < first[1] {
            let model = ptr_at(ptr_at(this + 0x1CC) + 4);
            value = if platform::read_u8(model + 0x152) == 5 {
                0x8B
            } else {
                0x16
            };
        }
    } else if index == 0x0E {
        let mut slot = 4usize;
        if platform::read_u8(ptr_at(0x8042_9F7C) + 0x380) != 0 {
            slot = 2;
        }
        value = platform::read_u32(table + slot * 12 + 0x298);
    }

    let model = ptr_at(ptr_at(this + 0x1CC) + 4);
    let current = platform::read_u32(model + 0x154);
    let height = platform::read_f32(table + current as usize * 12 + 0x29C);
    if value != current || call_f32_1(0x8016_80C0, (model + 0x28) as u32) != height {
        call_f32_u32x3(
            crate::platform::rel(0x8077_E410),
            platform::read_f32(crate::platform::rel(0x807C_F698)),
            this as u32,
            index as u32,
            value,
        );
    }

    abi_call1!(0x800F_DC80, this);

    let model = ptr_at(ptr_at(this + 0x1CC) + 4);
    if index == 6 {
        let pose = vmethod0(model, 0x28);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            10,
            pose,
            crate::platform::rel(0x8081_84FCu32), // observed: "wrist_l1"
            (this + 0x100) as u32,
            0
        );
        platform::write_u32(this + 0x1AC, attachment);

        let pose = vmethod0(model, 0x28);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            10,
            pose,
            crate::platform::rel(0x8081_8508u32), // observed: "wrist_r1"
            (this + 0x100) as u32,
            0
        );
        platform::write_u32(this + 0x1B0, attachment);
    } else {
        let kind = platform::read_u8(model + 0x151);
        let pose = vmethod0(model, 0x28);
        let name = abi_call1!(0x8010_0A50, kind as u32);
        let selector = abi_call1!(0x8010_0970, index as u32);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            selector,
            pose,
            name,
            0,
            (this + 0x2EC) as u32
        );
        platform::write_u32(this + 0x1AC, attachment);
    }

    platform::write_u32(this + 0x2D8, index as u32);
}

/// Returns the cosine between two horizontal position differences.
///
/// Both vectors are built from `0x80100200`'s output for the three position ids
/// at `+0x1F4`/`+0x1F8`/`+0x1FC`, with the middle lane zeroed by two explicit
/// stores, then normalised through `0x801C14C0`. Any zero vector or repeated id
/// returns 0.0.
///
/// # Original
/// - Ghidra: `FUN_80781db0` at `0x80781DB0` (564 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781db0_FUN_80781db0.c`
///
/// # Arguments
/// * `this` - owner: ids `+0x1F4`, `+0x1F8`, `+0x1FC`.
///
/// # Returns
/// The normalised dot product, or 0.0 when a guard rejects the pair.
///
/// # Side effects
/// None; `0x80100200` only writes its output vector.
///
/// # Safety
/// `this` must hold three valid position ids and `0x8042A18C` a live database.
///
/// # Confidence
/// high - the paired-single block is fully field-encoded (`qr0`, `W=0`/`W=1`),
/// and the `(x, 0, z)` shape comes from two literal zero stores.
pub unsafe fn fn_80781db0(this: usize) -> f32 {
    let zero = platform::read_f32(crate::platform::rel(0x807C_F698));
    let database = platform::read_u32(0x8042_A18C);
    let near = platform::read_u32(this + 0x1F4);
    if platform::read_u32(this + 0x1FC) == near
        || platform::read_u32(this + 0x1F8) == near
    {
        return zero;
    }

    let mut first = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as usize,
        database,
        near
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as usize,
        database,
        platform::read_u32(this + 0x1FC)
    );
    let mut v1 = crate::platform::GuestLocal::new( [
        second[0] - first[0],
        0.0,
        second[2] - first[2],
    ]);

    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as usize,
        database,
        near
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as usize,
        database,
        platform::read_u32(this + 0x1F8)
    );
    let mut v2 = crate::platform::GuestLocal::new( [
        second[0] - first[0],
        0.0,
        second[2] - first[2],
    ]);

    let zx = platform::read_f32(0x8037_7DC8);
    let zy = platform::read_f32(0x8037_7DCC);
    let zz = platform::read_f32(0x8037_7DD0);
    if (v1[0] == zx && 0.0 == zy && v1[2] == zz)
        || (v2[0] == zx && 0.0 == zy && v2[2] == zz)
    {
        return zero;
    }

    let length1 = call_f32_1(0x801C_14C0, v1.as_mut_ptr() as u32);
    let dot = (v1[0] * v2[0] + v1[1] * v2[1]) + v1[2] * v2[2];
    let length2 = call_f32_1(0x801C_14C0, v2.as_mut_ptr() as u32);
    // observed: `f30 / f31` then `/ f1` - two separate single-precision divides.
    (dot / length1) / length2
}

/// Blends the enemy-distance estimate and feeds the animation denominator.
///
/// `0x80780A90` supplies the distance, `0x80781880` gates the update, and the
/// `0x807818F0` branch selects between a `1.0 - 0.25*(f32)n` blend and a
/// four-level `0.1/0.75/1.0/1.2` ladder before the `0.9*x + 0.1*x` smoothing.
///
/// # Original
/// - Ghidra: `FUN_80780fa0` at `0x80780FA0` (520 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780fa0_FUN_80780fa0.c`
///
/// # Arguments
/// * `this` - enemy: smoothed value `+0x10C`, mode `+0x200`, state `+0x2A8`,
///   positions `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80780A90`, `0x8079A3E0`, `0x80781880`, `0x807818F0`, `0x80780A40`,
/// `0x807805C0` (at most twice), `0x80780B80`, `0x801C1650` and `0x802BE470`.
///
/// # Safety
/// `this` must be a live enemy and the `0x8042A1A0` manager initialised.
///
/// # Confidence
/// high - the four blend constants are literal and the `psq` words are only the
/// `f31`/`f30` prologue spill; the twice-written `+0x10C` is genuine.
pub unsafe fn fn_80780fa0(this: usize) {
    let distance = call_f32_1(crate::platform::rel(0x8078_0A90), this as u32);
    let previous = platform::read_f32(this + 0x10C);
    let slot = abi_call1!(crate::platform::rel(0x8079_A3E0), platform::read_u32(0x8042_A1A0));
    if abi_call3!(
        crate::platform::rel(0x8078_1880),
        this,
        platform::read_u32(this + 0x200),
        slot
    ) != 0
    {
        return;
    }

    if abi_call1!(crate::platform::rel(0x8078_18F0), this) != 0 {
        // observed: the callee's `f1` is `1.0 - 0.75`, not the 1.0 the export
        // prints for its unprototyped call.
        let factor = platform::read_f32(crate::platform::rel(0x807C_F69C)) - platform::read_f32(crate::platform::rel(0x807C_F66C));
        let count = call_f32_u32(crate::platform::rel(0x8078_0A40), factor, this as u32);
        call_f32_u32(
            crate::platform::rel(0x8078_05C0),
            // observed: `xoris r3,r3,0x8000`: the count converts signed.
            platform::read_f32(crate::platform::rel(0x807C_F69C)) - factor * count as i32 as f32,
            this as u32,
        );
    } else if platform::read_i32(this + 0x200) != 0
        && platform::read_i32(this + 0x200) != 1
    {
        let first = abi_call1!(crate::platform::rel(0x8078_0B80), this);
        let second = if platform::read_i32(first as usize + 0x188) == 0 {
            0
        } else {
            abi_call1!(crate::platform::rel(0x8078_0B80), first)
        };
        if second != 0 {
            // observed: each `0x801C1650` leaves the squared distance in `f1`
            // and `0x802BE470` consumes it there; the result is discarded.
            let squared = call_u32x2_f32(
                0x801C_1650,
                (second + 0xAC) as u32,
                (this + 0xAC) as u32,
            );
            let _ = call_f32_f32(0x802B_E470, squared);
            let squared = call_u32x2_f32(
                0x801C_1650,
                (second + 0xAC) as u32,
                (first + 0xAC) as u32,
            );
            let _ = call_f32_f32(0x802B_E470, squared);
        }
        let near = call_f32_1(crate::platform::rel(0x8078_12E0), this as u32);
        let seventy = platform::read_f32(crate::platform::rel(0x807C_F674)) * platform::read_f32(crate::platform::rel(0x807C_F664));
        if near > distance {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F7A0)), this as u32); // 0.1
            platform::write_i32(this + 0x2A8, 2);
        } else if distance < seventy {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F66C)), this as u32); // 0.75
            platform::write_i32(this + 0x2A8, 2);
        } else if distance <= platform::read_f32(crate::platform::rel(0x807C_F674))
            * platform::read_f32(crate::platform::rel(0x807C_F660))
        {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F69C)), this as u32); // 1.0
        } else {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F668)), this as u32); // 1.2
            platform::write_i32(this + 0x2A8, 1);
        }
    }

    platform::write_f32(
        this + 0x10C,
        platform::read_f32(crate::platform::rel(0x807C_F7D8)) * previous       // 0.9
            + platform::read_f32(crate::platform::rel(0x807C_F7A0)) * platform::read_f32(this + 0x10C), // 0.1
    );
}

/// Re-initialises an actor at the manager's position for a respawn.
///
/// Snapshots the previous handle, allocates a new one through `0x8079A3E0`,
/// copies the manager's angle halfword, runs the two placement helpers with
/// three position snapshots, probes the course ground at `+0x1F4`, and clears
/// the two "active" bytes.
///
/// # Original
/// - Ghidra: `FUN_80780010` at `0x80780010` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780010_FUN_80780010.c`
///
/// # Arguments
/// * `this` - actor: handles `+0x200`/`+0x204`, angle `+0x1E6`, position
///   `+0xAC`, spawn record `+0x1F4`, mode `+0x1D0`, bytes `+0x18C`/`+0x20C`/
///   `+0x284`/`+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8079A3E0`, `0x80780510`, `0x8077E410`, `0x800F57A0`,
/// `0x80780BD0` and `0x807813F0`, and may zero the position height.
///
/// # Safety
/// `this` must be a live actor and the manager `[0x8042A1A0]` plus scene root
/// `[0x8042A18C]` loaded.
///
/// # Confidence
/// medium - every operand is explicit and the course arithmetic matches
/// `fn_80781950`; the three `[f32; 3]` snapshots are consumed by two callees
/// whose vector roles are not visible in this REL.
pub unsafe fn fn_80780010(this: usize) {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let zero = platform::read_f32(crate::platform::rel(0x807C_F698)); // 0.0

    platform::write_u8(this + 0x18C, 1);
    platform::write_u32(this + 0x204, platform::read_u32(this + 0x200));
    platform::write_u32(this + 0x200, fn_8079a3e0(manager));
    platform::write_u8(this + 0x20C, 0);
    platform::write_u8(this + 0x2A4, 0);
    platform::write_u16(this + 0x1E6, platform::read_u16(manager + 0x102));

    fn_80780510(this);
    call_f32_u32x3(crate::platform::rel(0x8077_E410), zero, this as u32, 2, 0xFFFF_FFFFu32);
    platform::write_u32(this + 0x1D0, 7);

    // observed: A and C are the same three manager loads emitted twice.
    let mut first = crate::platform::GuestLocal::new( [
        platform::read_f32(manager + 0xAC),
        platform::read_f32(manager + 0xB0),
        platform::read_f32(manager + 0xB4),
    ]);
    let mut second = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
    ]);
    let mut third = crate::platform::GuestLocal::new( [
        platform::read_f32(manager + 0xAC),
        platform::read_f32(manager + 0xB0),
        platform::read_f32(manager + 0xB4),
    ]);

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = scene
        + platform::read_i32(scene + 0x338C) as usize * 0x16518
        + 0x3394;
    if abi_call3!(0x800F_57A0, course, platform::read_u32(this + 0x1F4), 0x800) != 0 {
        platform::write_f32(this + 0xB0, zero);
        second[1] = zero;
        first[1] = zero;
    }

    // unknown: 0x80780BD0 / 0x807813F0 vector roles; the argument order is the
    // export's own (`&first`, `&second`, `&third`).
    let mut out = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        out.as_mut_ptr() as usize,
        this,
        third.as_mut_ptr() as usize,
        (platform::read_u16(manager + 0x102) as i16) as i32 as u32
    );
    crate::platform::in_frame(crate::platform::rel(0x8078_13F0u32), || fn_807813f0(
        this,
        second.as_mut_ptr() as usize,
        first.as_mut_ptr() as usize,
        out.as_mut_ptr() as usize,
    ));

    platform::write_u8(this + 0x284, 0);
    platform::write_f32(this + 0x2C4, zero);
}

/// Evaluates one sample of a rotated spread along a line.
///
/// Quantises `angle_rate * index / (count - 1) * 32767 / 180` to a 16-bit angle,
/// builds a basis from it, rotates the `from - base` delta, normalises it, scales
/// it by `delta * index / (count - 1) + length` and adds `base`.
///
/// # Original
/// - Ghidra: `FUN_807816b0` at `0x807816B0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807816b0_FUN_807816b0.c`
///
/// # Arguments
/// * `out` - three-float destination (`r3`).
/// * `ctx` - context with the sample count at `+0x290` (`r4`).
/// * `from` - three-float source (`r5`).
/// * `base` - three-float origin (`r6`).
/// * `index` - sample index (`r7`).
/// * `delta` - per-sample spread (`f1`).
/// * `angle_rate` - total angle in degrees (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016ED10`, `0x801C1160`, `0x80170980` and `0x801C14C0`.
///
/// # Safety
/// `out`, `from` and `base` must each be readable/writable for twelve bytes and
/// `ctx + 0x290` readable.
///
/// # Confidence
/// medium - all seven arguments and both conversion ladders are verified from the
/// registers; the 48-byte basis produced only by `0x8016ED10` is emitted as an
/// opaque word block because its layout is not visible in this REL.
pub unsafe fn fn_807816b0(
    out: *mut f32,
    ctx: usize,
    from: *const f32,
    base: *const f32,
    index: i32,
    delta: f32,
    angle_rate: f32,
) {
    let count = platform::read_u32(ctx + 0x290) as i32;

    // observed: 32767.0 * (angle_rate * index) / (count - 1) / 180.0, truncated
    // by `fctiwz` and stored as a 16-bit value.
    let angle = (32767.0
        * (angle_rate * index as f32)
        / (count - 1) as f32)
        / 180.0;
    let angle_word = crate::platform::GuestLocal::new( (angle as i32) as u16);

    let mut basis = crate::platform::GuestLocal::new( [0u32; 12]); // unknown: 48-byte basis produced by 0x8016ED10
    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_f32(from as usize) - platform::read_f32(base as usize),
        platform::read_f32(from as usize + 4) - platform::read_f32(base as usize + 4),
        platform::read_f32(from as usize + 8) - platform::read_f32(base as usize + 8),
    ]);
    abi_call2!(
        0x8016_ED10,
        basis.as_mut_ptr() as usize,
        ((angle_word.as_ptr() as *const u16)) as usize
    );
    // observed: the same pointer is passed as source and destination.
    abi_call3!(
        0x801C_1160,
        basis.as_mut_ptr() as usize,
        vector.as_mut_ptr() as usize,
        vector.as_mut_ptr() as usize
    );
    abi_call1!(0x8017_0980, vector.as_mut_ptr() as usize);

    let mut difference = crate::platform::GuestLocal::new( [
        platform::read_f32(from as usize) - platform::read_f32(base as usize),
        platform::read_f32(from as usize + 4) - platform::read_f32(base as usize + 4),
        platform::read_f32(from as usize + 8) - platform::read_f32(base as usize + 8),
    ]);
    let length = call_f32_1(0x801C_14C0, difference.as_mut_ptr() as u32);
    let scale = (delta * index as f32) / (count - 1) as f32 + length;

    platform::write_f32(out as usize, vector[0] * scale + platform::read_f32(base as usize));
    platform::write_f32(
        out as usize + 4,
        vector[1] * scale + platform::read_f32(base as usize + 4),
    );
    platform::write_f32(
        out as usize + 8,
        vector[2] * scale + platform::read_f32(base as usize + 8),
    );
}

/// Proximity / pending test for the `0x8042A1A0` manager.
///
/// Projects the manager's `+0x2D0` direction against its `+0xAC` position,
/// takes the length of the result, and - only when that is below FLT_EPSILON -
/// ticks the countdown at `+0x2D4`. A secondary test then compares the actor's
/// distance from the manager against twice `0x807812E0`'s answer and the actor's
/// height against the manager's.
///
/// # Original
/// - Ghidra: `FUN_807819b0` at `0x807819B0` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807819b0_FUN_807819b0.c`
///
/// # Arguments
/// * `this` - actor: countdown `+0x2D4`, gate word `+0x220`, position `+0xAC`.
///
/// # Returns
/// `1` when the actor is beyond twice its radius or below the manager, else `0`.
///
/// # Side effects
/// May write the countdown word at `+0x2D4`.
///
/// # Safety
/// `this` must be a live actor and the manager `[0x8042A1A0]` loaded.
///
/// # Confidence
/// high - every operand is a literal offset and two of the five callees are
/// already translated; the distance comparison follows the shipped `CR0.GT`
/// extraction, which is the opposite of the polarity Ghidra prints.
pub unsafe fn fn_807819b0(this: usize) -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let mut direction = crate::platform::GuestLocal::new( [
        platform::read_u32(manager + 0x2D0),
        platform::read_u32(manager + 0x2D4),
        platform::read_u32(manager + 0x2D8),
    ]);
    let dot = call_u32x2_f32(
        0x801C_1650,
        (manager + 0xAC) as u32,
        direction.as_mut_ptr() as u32,
    );
    // observed: `0x802BE470` takes its argument in `f1` and returns `f1`.
    let projected = f32_of_f32(0x802B_E470, dot).abs();

    let mut hit = false;
    if projected <= platform::read_f32(crate::platform::rel(0x807C_F7A8)) {
        let countdown = platform::read_i32(this + 0x2D4);
        if countdown < 0 {
            platform::write_u32(this + 0x2D4, 2);
        } else if countdown == 0 {
            hit = true;
        } else {
            platform::write_u32(this + 0x2D4, (countdown - 1) as u32);
        }
    }

    let armed = if hit {
        (platform::read_u32(this + 0x220) == 0) as u32
    } else {
        0
    };

    let mut distant = 0u32;
    if armed != 0 {
        let mut delta = crate::platform::GuestLocal::new( [
            platform::read_f32(this + 0xAC) - platform::read_f32(manager + 0xAC),
            platform::read_f32(this + 0xB0) - platform::read_f32(manager + 0xB0),
            platform::read_f32(this + 0xB4) - platform::read_f32(manager + 0xB4),
        ]);
        let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);
        let radius = crate::platform::in_frame(crate::platform::rel(0x8078_12E0u32), || fn_807812e0(this));
        // observed: `fcmpo` + `mfcr` + `rlwinm ...,1,31,31` extracts `CR0.GT`.
        distant = (length > platform::read_f32(crate::platform::rel(0x807C_F7FC)) * radius) as u32;
    }

    let mut below = 0u32;
    if crate::platform::in_frame(crate::platform::rel(0x8078_1950u32), || fn_80781950(this)) != 0
        && platform::read_f32(this + 0xB0) < platform::read_f32(manager + 0xB0)
    {
        below = 1;
    }

    ((distant | below) != 0) as u32
}

/// Adds a rotated offset to a caller vector, or passes the vector through.
///
/// `0x80775800(manager, *(this+0x1F8))` selects the two arms: non-zero copies
/// `src` to `out`, zero builds an offset from the height at `0x807812E0` and
/// the angle `0x80781330(this) + extra`, rotates it through the 48-byte basis
/// produced by `0x8016ED10`, and adds it to `src`.
///
/// # Original
/// - Ghidra: `FUN_80780bd0` at `0x80780BD0` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780bd0_FUN_80780bd0.c`
///
/// # Arguments
/// * `out` - three-float destination.
/// * `this` - actor: key word `+0x1F8`.
/// * `src` - three-float source.
/// * `extra` - angle added to the actor's own angle before truncation to 16
///   bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..2]` and populates a 48-byte stack basis.
///
/// # Safety
/// `out` and `src` must be valid for three floats; `this` must be live.
///
/// # Confidence
/// medium - both arms, the four call sites and the three stores are literal;
/// the 48-byte basis is produced only by `0x8016ED10`, so its layout stays
/// opaque.
pub unsafe fn fn_80780bd0(out: *mut f32, this: usize, src: *const f32, extra: i16) {
    // observed: the manager pointer is loaded from main.dol cell 0x8042A18C.
    let manager = platform::read_u32(0x8042_A18C);
    if abi_call2!(crate::platform::rel(0x8077_5800), manager, platform::read_u32(this + 0x1F8)) != 0 {
        platform::write_f32(out as usize, platform::read_f32(src as usize));
        platform::write_f32(out as usize + 4, platform::read_f32(src as usize + 4));
        platform::write_f32(out as usize + 8, platform::read_f32(src as usize + 8));
        return;
    }

    let height = call_f32_1(crate::platform::rel(0x8078_12E0), this as u32);
    let angle = abi_call1!(crate::platform::rel(0x8078_1330), this) as u16;
    let mut angle_slot = crate::platform::GuestLocal::new( [0u16; 8]);
    // observed: `sth` truncates the 32-bit sum to 16 bits.
    angle_slot[0] = angle.wrapping_add(extra as u16);

    let mut vector = crate::platform::GuestLocal::new( [0u32; 4]);
    platform::write_f32(
        vector.as_mut_ptr() as usize,
        platform::read_f32(crate::platform::rel(0x807C_F698)), // 0.0
    );
    platform::write_f32(
        vector.as_mut_ptr() as usize + 4,
        platform::read_f32(crate::platform::rel(0x807C_F698)), // 0.0
    );
    platform::write_f32(vector.as_mut_ptr() as usize + 8, height);

    // unknown: 0x8016ED10(&basis48, &angle) and 0x801C1160(&basis48, &v, &v)
    // are the rotation pair; the basis is never read as anything else here.
    let mut basis = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call2!(
        0x8016_ED10,
        basis.as_mut_ptr() as u32,
        angle_slot.as_ptr() as u32
    );
    abi_call3!(
        0x801C_1160,
        basis.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );

    platform::write_f32(
        out as usize,
        platform::read_f32(vector.as_ptr() as usize) + platform::read_f32(src as usize),
    );
    platform::write_f32(
        out as usize + 4,
        platform::read_f32(vector.as_ptr() as usize + 4) + platform::read_f32(src as usize + 4),
    );
    platform::write_f32(
        out as usize + 8,
        platform::read_f32(vector.as_ptr() as usize + 8) + platform::read_f32(src as usize + 8),
    );
}

/// Re-resolves one pane's level/scale record and inherits the facing angle.
///
/// Copies the two-word lookup at `0x80782050(this+0x214)` to `+0x1F8`/`+0x26C`,
/// asks `0x800F57A0` for the level record and stores `1.0` when it is absent or
/// `0.95` when present, then samples the three floats at `m+0x2D0..0x2D8`
/// through `0x801C1650` and reduces the implicit `f1` with `0x802BE470`. A
/// non-zero reduction copies `m+0x102` into the signed halfword at `+0x1E6`;
/// finally `+0x200` moves to `+0x204` and the pane record is re-resolved.
///
/// # Original
/// - Ghidra: `FUN_80780e20` at `0x80780E20` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780e20_FUN_80780e20.c`
///
/// # Arguments
/// * `this` - pane: level key `+0x1F4`, lookup base `+0x214`, facing `+0x1E6`,
///   record `+0x200`/`+0x204`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls and seven field writes.
///
/// # Safety
/// `this` must be a live pane and both manager tables reachable.
///
/// # Confidence
/// medium - both strides, the two scale constants and every store are literal;
/// the two-word lookup, the implicit float return and `0x802BE470`'s role are
/// inferred.
pub unsafe fn fn_80780e20(this: usize) {
    // observed: main.dol cell 0x8042A18C holds the manager pointer; the
    // wave-132 prose printed 0x8043A18C.
    let manager = platform::read_u32(0x8042_A18C) as usize;
    let lookup = abi_call1!(crate::platform::rel(0x8078_2050), this + 0x214) as usize;
    platform::write_u32(this + 0x1F8, platform::read_u32(lookup));
    platform::write_u32(this + 0x26C, platform::read_u32(lookup + 4));

    let index = platform::read_u32(manager + 0x338C) as usize;
    let level = abi_call3!(
        0x800F_57A0,
        manager + index * 0x16518 + 0x3394,
        platform::read_u32(this + 0x1F4),
        0x100
    );
    platform::write_f32(
        this + 0x310,
        if level == 0 {
            platform::read_f32(crate::platform::rel(0x807C_F69C)) // 1.0
        } else {
            platform::read_f32(crate::platform::rel(0x807C_F7D0)) // 0.95
        },
    );

    // observed: 0x8042A1A0 is the main.dol actor cell.
    let actor = platform::read_u32(0x8042_A1A0) as usize;
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    sample[0] = platform::read_u32(actor + 0x2D0);
    sample[1] = platform::read_u32(actor + 0x2D4);
    sample[2] = platform::read_u32(actor + 0x2D8);
    // observed: 0x801C1650 leaves its length in `f1`, which 0x802BE470
    // consumes without any register setup between the two calls.
    let length = call_u32x2_f32(
        0x801C_1650,
        (actor + 0xAC) as u32,
        sample.as_mut_ptr() as u32,
    );
    let reduced = f32_of_f32(0x802B_E470, length);
    if reduced != platform::read_f32(crate::platform::rel(0x807C_F698)) {
        platform::write_u16(this + 0x1E6, platform::read_u16(actor + 0x102));
    }

    platform::write_u32(this + 0x204, platform::read_u32(this + 0x200));
    let index = platform::read_u32(manager + 0x338C) as usize;
    let record = abi_call3!(
        0x800F_3330,
        manager + 0x5C7F4 + index * 0x3F08,
        platform::read_u32(this + 0x1F4),
        platform::read_u32(this + 0x1F8)
    );
    platform::write_u32(this + 0x200, record);
}

/// Places the actor along a path with a distance bucket.
///
/// Stores `kind` at `+0x270`, requests the path type from the `{4, 9, 10}` table
/// at `0x807CF7C4`, copies the caller position to `+0x1D8..+0x1E0`, and picks
/// bucket `15` when `0x80780A90(this)` is below `70.0 * 0.5`. The delta
/// `pos - this position` and the source record's `+0x18` float go to
/// `0x800F69F0` together with the caller's `extra` and `scale`.
///
/// # Original
/// - Ghidra: `FUN_80780d00` at `0x80780D00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780d00_FUN_80780d00.c`
///
/// # Arguments
/// * `this` - actor: path kind `+0x270`, position `+0xAC..+0xB4`, source
///   record `+0x294`.
/// * `kind` - table index; the shipped caller passes `0`.
/// * `pos` - three input floats.
/// * `extra` - forwarded distance argument.
/// * `scale` - the `f1` argument of `0x800F69F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One path request, three position stores and one placement call.
///
/// # Safety
/// `this` and `pos` must be live and `kind` must be 0..2 for the table read.
///
/// # Confidence
/// medium - the threshold, the table and every argument are literal; the
/// placement callee's contract is not visible here.
pub unsafe fn fn_80780d00(
    this: usize,
    kind: u32,
    pos: *const f32,
    extra: i32,
    scale: f32,
) {
    platform::write_u32(this + 0x270, kind);
    // observed: the {4, 9, 10} path-type table at 0x807CF7C4, indexed by kind.
    let type_id = platform::read_u32(crate::platform::rel(0x807C_F7C4) + kind as usize * 4);
    call_f32_u32x3(
        crate::platform::rel(0x8077_E410),
        platform::read_f32(crate::platform::rel(0x807C_F698)), // 0.0
        this as u32,
        type_id,
        u32::MAX,
    );

    platform::write_f32(this + 0x1D8, platform::read_f32(pos as usize));
    platform::write_f32(this + 0x1DC, platform::read_f32(pos as usize + 4));
    platform::write_f32(this + 0x1E0, platform::read_f32(pos as usize + 8));

    let reached = call_f32_1(crate::platform::rel(0x8078_0A90), this as u32);
    // observed: 70.0 * 0.5 = 35.0, the shipped two-load product.
    let threshold = platform::read_f32(crate::platform::rel(0x807C_F674)) * platform::read_f32(crate::platform::rel(0x807C_F7B0));
    let bucket = if reached < threshold { 15 } else { 0 };

    let delta = crate::platform::GuestLocal::new( [
        platform::read_f32(pos as usize) - platform::read_f32(this + 0xAC),
        platform::read_f32(pos as usize + 4) - platform::read_f32(this + 0xB0),
        platform::read_f32(pos as usize + 8) - platform::read_f32(this + 0xB4),
    ]);
    let source = platform::read_u32(this + 0x294) as usize;
    let f2 = platform::read_f32(source + 0x18);
    // unknown: 0x800F69F0(scale, f2, f3, this, pos, bucket, extra, &delta).
    call_f32x3_u32x5(
        0x800F_69F0,
        scale,
        f2,
        f2,
        this as u32,
        pos as u32,
        bucket,
        extra as u32,
        delta.as_ptr() as u32,
    );
}

/// Answers whether the opponent is more than 45 degrees away.
///
/// Converts the opponent's `+0x102` angle and the actor's `+0x1E6`/`+0x1EC`
/// angles from 16-bit units to degrees (`* 360/65536`), wraps each negative
/// value by `+360.0`, and returns `1` when `|opponent - ownA| > 45.0`. When the
/// first test fails and the state word at `+0x1D0` is `6`, it repeats the test
/// with `ownB`; otherwise it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807811d0` at `0x807811D0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811d0_FUN_807811d0.c`
///
/// # Arguments
/// * `this` - actor: angles `+0x1E6`/`+0x1EC`, state word `+0x1D0`.
///
/// # Returns
/// `1` when the angular difference exceeds `45.0`, else `0`.
///
/// # Side effects
/// None: a leaf with no call and no store.
///
/// # Safety
/// `this` must be live and `[0x8042A1A0]` must hold the opponent object.
///
/// # Confidence
/// high - all 64 words decode, there is no indirection, and the constants were
/// read from the shipped images. The specification printed the opponent cell as
/// `0x80429EA0`; the shipped instruction is `lwz r5,-24160(r4)` with
/// `lis r4,0x8043`, i.e. `0x8042A1A0` (Ghidra's `_DAT_8042a1a0`).
pub unsafe fn fn_807811d0(this: usize) -> u32 {
    let opponent = platform::read_u32(0x8042_A1A0) as usize;
    let scale = platform::read_f32(0x8042_DCD8); // observed: 360/65536
    let mut theirs =
        (platform::read_u16(opponent + 0x102) as i16) as f32 * scale;
    let mut own_a = (platform::read_u16(this + 0x1E6) as i16) as f32 * scale;
    let mut own_b = (platform::read_u16(this + 0x1EC) as i16) as f32 * scale;

    if theirs < 0.0 {
        theirs += 360.0; // observed: 0x807CF7DC
    }
    if own_a < 0.0 {
        own_a += 360.0;
    }
    if own_b < 0.0 {
        own_b += 360.0;
    }

    // observed: `fabs` + `frsp` then `bgt` against 45.0 (0x807CF7E0)
    if (theirs - own_a).abs() > 45.0 {
        return 1;
    }
    if platform::read_u32(this + 0x1D0) != 6 {
        return 0;
    }
    if (theirs - own_b).abs() > 45.0 {
        1
    } else {
        0
    }
}

/// Returns the distance to the first live actor on `this`'s chain.
///
/// Computes three lengths: `this+0xAC` to the chain head, the chain head to
/// `this+0x1D8`, and `this+0x1D8` to `this+0xAC`. With one live actor it keeps
/// the direct distance only when `this+0x200` equals the manager's `+0x23C` id;
/// otherwise it keeps the direct distance only when the ids agree or the state
/// word `+0x1D0` is `3`, and returns the two-leg path length otherwise.
///
/// # Original
/// - Ghidra: `FUN_80780a90` at `0x80780A90` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780a90_FUN_80780a90.c`
///
/// # Arguments
/// * `this` - actor: positions `+0xAC` and `+0x1D8`, id `+0x200`, state `+0x1D0`.
///
/// # Returns
/// The selected `f32` length in `f1`.
///
/// # Side effects
/// Four calls on already-translated helpers plus `0x801C1650`.
///
/// # Safety
/// The `+0x188` chain and the `0x8042A1A0` manager pointer must be live.
///
/// # Confidence
/// medium - every instruction is literal and all four callees exist; only the
/// meaning of the `+0x1D8` second position and of state `3` is inferred.
pub unsafe fn fn_80780a90(this: usize) -> f32 {
    let other = fn_80780b80(this);

    // unknown: 0x801C1650 returns the *squared* distance between two positions.
    let d1 = call_f32_f32(
        0x802B_E470,
        call_u32x2_f32(0x801C_1650, (this + 0xAC) as u32, (other + 0xAC) as u32),
    );
    let d2 = call_f32_f32(
        0x802B_E470,
        call_u32x2_f32(0x801C_1650, (this + 0x1D8) as u32, (other + 0xAC) as u32),
    );
    let d3 = call_f32_f32(
        0x802B_E470,
        call_u32x2_f32(0x801C_1650, (this + 0xAC) as u32, (this + 0x1D8) as u32),
    );
    let two_leg = d2 + d3;

    let count = fn_80780a40(this);
    if count == 1 {
        if platform::read_u32(this + 0x200)
            == platform::read_u32(ptr_at(0x8042_A1A0) + 0x23C)
        {
            d1
        } else {
            two_leg
        }
    } else if platform::read_u32(this + 0x200) == platform::read_u32(other + 0x200)
        || platform::read_u32(this + 0x1D0) == 3
    {
        d1
    } else {
        two_leg
    }
}

/// Writes a mode-selected transformed actor position.
///
/// Asks `0x800FC040` for a control mode: mode `0` uses angle bias `0x7FFF`,
/// mode `1` uses `0x3FFF`, and any other mode writes nothing. Each arm obtains
/// the manager position through `0x80775860` and combines it with the actor
/// through [`fn_80780bd0`].
///
/// # Original
/// - Ghidra: `FUN_80781b60` at `0x80781B60` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781b60_FUN_80781b60.c`
///
/// # Arguments
/// * `out` - destination triple, written only for modes 0 and 1.
/// * `actor` - actor passed to the position combiner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls per selected arm and three float stores.
///
/// # Safety
/// `out` must be writable for three floats; the `0x8042A18C` manager must exist.
///
/// # Confidence
/// medium - both arms, both angle biases and the copies are literal; only the
/// meaning of `0x800FC040`'s modes (control-character selection) is inferred.
pub unsafe fn fn_80781b60(out: *mut f32, actor: usize) {
    // unknown: 0x8042A18C is a manager singleton.
    let manager = platform::read_u32(0x8042_A18C);
    // unknown: 0x800FC040 selects a control mode: 0 and 1 are the two arms,
    // anything else means "write nothing".
    let mode = call0_ret(0x800F_C040);

    let mut source = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut dst = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let extra = match mode {
        0 => 0x7FFFi16, // observed: `li r6,32767`
        1 => 0x3FFFi16, // observed: `li r6,16383`
        _ => return,
    };

    // unknown: 0x80775860 writes the manager's three-float position.
    abi_call2!(crate::platform::rel(0x8077_5860), source.as_mut_ptr(), manager);
    crate::platform::in_frame(crate::platform::rel(0x8078_0BD0u32), || fn_80780bd0(dst.as_mut_ptr(), actor, source.as_ptr(), extra));

    platform::write_f32(out as usize, dst[0]);
    platform::write_f32(out as usize + (1) * 4, dst[1]);
    platform::write_f32(out as usize + (2) * 4, dst[2]);
}

/// Enters the spawn state: copies a global transform, orients and starts an effect.
///
/// Copies the three signed halfwords at `+0x100..+0x106` of the global transform
/// into `this+0x1E4..+0x1E8`, orients the actor from the direction cell at
/// `0x80377DEC`, starts the spawn helper with `0.0` and `-1`, then pushes a
/// twelve-entry camera parameter pair from the entity at `+0x1CC`.
///
/// # Original
/// - Ghidra: `FUN_80781d10` at `0x80781D10` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781d10_FUN_80781d10.c`
///
/// # Arguments
/// * `this` - actor: rotation shorts `+0x1E4`, entity `+0x1CC`.
/// * `arg` - second argument of the spawn-state helper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three halfwords and calls four external helpers.
///
/// # Safety
/// `this` must be a live actor; the BSS cells `0x8042A1A0` and `0x8042A27C` must
/// hold live objects.
///
/// # Confidence
/// medium - steps 1, 3, 4 and 5 are literal; `0x800F6410` has no export row and
/// is carried as an unknown call that consumes the vector at `0x80377DEC`.
pub unsafe fn fn_80781d10(this: usize, arg: usize) {
    // unknown: 0x8042A1A0 is a BSS pointer to the global transform record.
    let transform = ptr_at(0x8042_A1A0);
    // observed: three `lha`/`sth` pairs - the bits are copied unchanged.
    for i in 0..3usize {
        platform::write_u16(
            this + 0x1E4 + 2 * i,
            platform::read_u16(transform + 0x100 + 2 * i),
        );
    }

    // unknown: 0x800F6410(this, &vec3) normalises the direction cell at
    // 0x80377DEC and picks an orientation arm; no Ghidra export exists for it.
    abi_call2!(0x800F_6410, this, 0x8037_7DEC);

    // unknown: 0x8077E410(0.0, this, arg, -1) is the spawn-state entry helper.
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, arg as u32, 0xFFFF_FFFF);

    let entity = platform::read_u32(this + 0x1CC) as usize;
    let sub = platform::read_u32(entity + 4) as usize;
    // unknown: 0x80104FD0(camera_owner, 12, sub[0x151], sub[0x152]).
    abi_call4!(
        0x8010_4FD0,
        ptr_at(0x8042_A27C),
        12,
        platform::read_u8(sub + 0x151),
        platform::read_u8(sub + 0x152)
    );
}

/// Tail-calls `0x800F6D60` with the name table `0x807CF608` and count `6`.
///
/// # Original
/// - Ghidra: `FUN_80781c80` at `0x80781C80` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c80_FUN_80781c80.c`
///
/// # Arguments
/// * `this` - first argument forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects; the body itself only builds `r4`/`r5`.
///
/// # Safety
/// The `this` value must be valid for `0x800F6D60`.
///
/// # Confidence
/// medium - the four words decode exactly (`r4 = 0x807CF608`, `r5 = 6`, tail
/// `b`), but the export truncates at `halt_baddata`, so the first argument is
/// address-only.
pub unsafe fn fn_80781c80(this: usize) -> u32 {
    abi_call3!(0x800F_6D60, this, crate::platform::rel(0x807C_F608u32), 6)
}

/// Plays a record's effect through `0x80104FD0`.
///
/// # Original
/// - Ghidra: `FUN_80781c90` at `0x80781C90` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c90_FUN_80781c90.c`
///
/// # Arguments
/// * `this` - object with the record pointer at `+0x1CC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Reads the two effect bytes `+0x151`/`+0x152` of the record and tail-calls
/// `0x80104FD0(pool, 9, byte151, byte152)` where `pool` is the `main.dol` word
/// at `0x8043A27C`.
///
/// # Safety
/// `+0x1CC` must hold a live record, and `0x8043A27C` must hold the effect pool.
///
/// # Confidence
/// high - the two dependent loads, both bytes, the literal `9` and the tail
/// branch are literal; `0x80104FD0` is the effect dispatcher documented in
/// `worldmap.rs`.
pub unsafe fn fn_80781c90(this: usize) -> u32 {
    let record = platform::read_u32(this + 0x1CC) as usize;
    let entry = platform::read_u32(record + 4) as usize;
    abi_call4!(
        0x8010_4FD0,
        platform::read_u32(0x8042_A27C),
        9,
        platform::read_u8(entry + 0x151),
        platform::read_u8(entry + 0x152)
    )
}

/// Tail-branches to `0x80100940` and forwards all arguments.
///
/// # Original
/// - Ghidra: `FUN_807812d0` at `0x807812D0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807812d0_thunk_EXT_FUN_80100940.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80100940`.
///
/// # Confidence
/// medium - the only raw word is the tail branch; `0x80100940` is outside this
/// REL, so the one-argument shape is inferred from the surrounding family.
pub unsafe fn fn_807812d0(this: usize) -> u32 {
    abi_call1!(0x8010_0940, this)
}

/// Re-applies the per-slot pose/motion record when the cached mode changed.
///
/// # Original
/// - Ghidra: `FUN_8077e410` at `0x8077E410` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e410_FUN_8077e410.c`
///
/// # Arguments
/// * `value` - `f1`, forwarded untouched to the model's `+0x84` refresh
///   unless `index` is `0` (see below). Callers load it with `lfs` from
///   `0x807CF698` (`0.0`), so it is a single-precision argument, not a double.
/// * `this` - player-model actor; `+0x294` holds the record table pointer,
///   `+0x1CC` the player view and `+0x1F0` the cached mode word.
/// * `index` - record index, multiplied by the `0xC`-byte record stride.
/// * `mode` - `0xFFFFFFFF` selects the record's own id at `+0x298`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the resolved mode to `+0x1F0` and, when the body runs, calls the
/// model's virtual `+0x5C` with the two record floats plus `0.0` and the mode,
/// then virtual `+0x84` with the frame value. For `index == 0` it also clears
/// the mode to `0` when `+0x2F8` is set and re-derives the frame value through
/// `0x800B2F10` from `model[+0x50] - 1.0f`.
///
/// # Safety
/// `this` must be live with a valid `+0x294` table and `+0x1CC` view.
///
/// # Confidence
/// high - the early-out is the short-circuited `mode == +0x1F0` /
/// `record[+0x29C] == 0x801680C0(model + 0x28)` pair, every field offset and
/// both virtual slots come from the raw words; the meaning of the mode word is
/// `// inferred:` from the `0x298/0x29C/0x2A0` record shape.
pub unsafe fn fn_8077e410(value: f32, this: usize, index: u32, mode: u32) {
    let record = platform::read_u32(this + 0x294) as usize + index as usize * 0xC;
    let first = platform::read_f32(record + 0x29C);
    let second = platform::read_f32(record + 0x2A0);
    let mut mode = mode;
    if mode == 0xFFFF_FFFF {
        mode = platform::read_u32(record + 0x298);
    }
    // observed: the `cmpwi r5,2` at 0x8077E474 has no consumer - the next
    // instruction overwrites both the register and cr0.
    let view = platform::read_u32(this + 0x1CC) as usize;
    let model = platform::read_u32(view + 4) as usize;

    // observed: `fcmpu` + `beq` keeps the `==` sense; an unordered pair falls
    // through into the body, exactly like the raw words.
    if mode == platform::read_u32(this + 0x1F0)
        && first == call_f32_1(0x8016_80C0, (model + 0x28) as u32)
    {
        return;
    }

    let mut frame = value;
    if index == 0 {
        if platform::read_u8(this + 0x2F8) != 0 {
            mode = 0;
        }
        frame = f32_of_f32(
            0x800B_2F10,
            platform::read_f32(model + 0x50) - platform::read_f32(crate::platform::rel(0x807C_F69C)),
        );
    }
    platform::write_u32(this + 0x1F0, mode);

    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        first,
        second,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        model as u32,
        mode,
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    // observed: `fmr f1,f29` passes the frame value in f1; the export lost it.
    call_f32_u32(refresh, frame, model as u32);
}
