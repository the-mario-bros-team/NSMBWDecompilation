//! `daStrongBox_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Waits for the scene to reach step `8`, then opens the box.
///
/// # Original
/// - Ghidra: `FUN_8073db80` at `0x8073DB80` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073db80_FUN_8073db80.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; scene manager `0x80429F10`, timer
///   `+0xEC`, landing byte `+0x902`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when the scene field `+0x134` equals `8`: stores `1.5`
/// (`DAT_807cde94`) in `+0xEC`, clears `+0x902`, queues sound `0x253` at the
/// actor position and switches the state object to descriptor `0x80831348`
/// (`daStrongBox_c::StateID_AppearWai...`).
///
/// # Safety
/// The scene manager and sound manager must be live.
///
/// # Confidence
/// high - the guard, the constant, the id and the descriptor are literal.
pub unsafe fn fn_8073db80(actor: usize) {
    if platform::read_i32(platform::read_u32(0x8042_9F10) as usize + 0x134) == 8 {
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_DE94)));
        platform::write_u8(actor + 0x902, 0);
        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x253,
            sample.as_ptr() as u32,
            0
        );
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1348));
    }
}

/// Per-frame coin-wait body: landing smoke, timer and the collect hand-off.
///
/// # Original
/// - Ghidra: `FUN_8073dc50` at `0x8073DC50` (528 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073dc50_FUN_8073dc50.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; ground probe `+0x1EC`, variant `+0x8E0`,
///   reader count `+0x8E8`, item index `+0x8DC`, player byte `+0x8FF`, flags
///   `+0x902`/`+0x905`.
///
/// # Returns
/// Nothing (the early `return` is the "player has no collect input" path).
///
/// # Side effects
/// Runs the per-frame prelude `0x8006CDE0`/`0x8006CD40`, emits
/// `Wm_en_landsmoke` once on the first grounded frame, stops the `+0x410`
/// animation and advances [`fn_8073da50`] when the variant is `1`; otherwise
/// clears `+0x905` unless the global at `0x80428730` is `0x2EE`. On a collect it
/// writes the player state (`0x80429C94`/`0x80429CA8`/`0x80429CD4`/
/// `0x80429F10`/`0x8042A070`/`0x80429D40`), plays cue `0xB8` or `0x255` and
/// switches to descriptor `0x80831388` (`StateID_Open`).
///
/// # Safety
/// The player/sound/scene managers and the effect factory must be live.
///
/// # Confidence
/// medium - every guard, id and store is literal, but the meaning of
/// `0x8006CDE0`/`0x8006CD40` and of the six main.dol globals written here is
/// `// inferred:` from the surrounding code.
pub unsafe fn fn_8073dc50(actor: usize) {
    // unknown: 0x8006CDE0/0x8006CD40 are the shared per-frame prelude pair
    // (matrix/camera scope plus the actor update).
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        if platform::read_u8(actor + 0x902) == 0 {
            let smoke = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_DEB4)); 3]);
            abi_call5!(
                0x8016_C890,
                crate::platform::rel(0x8080_EFC8u32),
                0,
                actor + 0x8C0,
                0,
                smoke.as_ptr() as u32
            );
        }
        platform::write_u8(actor + 0x902, 1);
    }

    if platform::read_i32(actor + 0x8E0) == 1 {
        if platform::read_u8(actor + 0x902) != 0 {
            vmethod0(actor + 0x410, 0x1C);
            fn_8073da50(actor);
        }
    } else if platform::read_u32(0x8042_8730) != 0x2EE {
        platform::write_u8(actor + 0x905, 0);
    }

    if platform::read_u8(actor + 0x905) != 0 && platform::read_u8(actor + 0x902) != 0 {
        let player_slot = platform::read_u8(actor + 0x8FF);
        if platform::read_i32(actor + 0x8E0) == 1 {
            if (platform::read_u32(0x8042_9CA8) & (1 << player_slot)) == 0 {
                return;
            }
            abi_call2!(
                0x8005_D6B0,
                platform::read_u32(0x8042_9C94),
                platform::read_u8(actor + 0x8FF) as i8 as i32 as u32
            );
            platform::write_u32(platform::read_u32(0x8042_9F10) as usize + 0x15C, 1);
            platform::write_u8(platform::read_u32(0x8042_A070) as usize + 0x0C, 1);
            platform::write_u32(platform::read_u32(0x8042_9D40) as usize + 0x38, 0);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0xB8,
                sample.as_ptr() as u32,
                0
            );
        } else {
            let item = platform::read_i32(actor + 0x8DC);
            if item < 7 {
                // unknown: 0x800BB2E0 plays a sound by index; the table at
                // 0x807CDE98 maps the item index to the cue.
                abi_call2!(
                    0x800B_B2E0,
                    platform::read_u32(0x8042_9F7C),
                    platform::read_u32(crate::platform::rel(0x807C_DE98) + item as usize * 4)
                );
            }
            let player = platform::read_u32(0x8042_9C94) as usize;
            platform::write_u32(player + 0x94, 1);
            platform::write_u32(player + 0x58, 1);
            platform::write_u32(0x8042_9CD4, 1);
        }

        let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x255,
            sample.as_ptr() as u32,
            0
        );
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1388));
    }
}

/// Runs the open animation and the `open` cue once the variant matches.
///
/// # Original
/// - Ghidra: `FUN_8073de60` at `0x8073DE60` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073de60_FUN_8073de60.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; variant `+0x8E0`, countdown `+0x8F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the variant is `1`: seeds the countdown with `0x1B`, calls
/// `0x8019C150(0x8042A4A8, 1)` and re-binds the `open` clip through
/// [`fn_8073d6b0`].
///
/// # Safety
/// `actor` must be live and the `0x8042A4A8` manager initialised.
///
/// # Confidence
/// high - the guard and all three actions are literal.
pub unsafe fn fn_8073de60(actor: usize) {
    if platform::read_i32(actor + 0x8E0) == 1 {
        platform::write_u32(actor + 0x8F4, 0x1B);
        abi_call2!(0x8019_C150, platform::read_u32(0x8042_A4A8), 1);
        fn_8073d6b0(actor);
    }
}

/// Ends the open animation by scale, or switches state on the wait side.
///
/// # Original
/// - Ghidra: `FUN_8073ded0` at `0x8073DED0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ded0_FUN_8073ded0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; animation block `+0x490`, variant
///   `+0x8E0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the `+0x490` animation scale through `0x80168080`. At or above `4.0`
/// (`DAT_807cde40`) it plays cue `0x256` and switches to `0x80831448` for the
/// open variant or cue `0x43D` and `0x808313C8` for the wait variant, then runs
/// [`fn_8073da10`] by address, [`fn_8073d730`] and stops `+0x410`.
///
/// # Safety
/// The animation block and sound manager must be live.
///
/// # Confidence
/// medium - the constants and descriptors are literal; the shared tail
/// `0x8073DA10` was recovered from its raw words in wave 167.
pub unsafe fn fn_8073ded0(actor: usize) {
    let scale = call_f32_1(0x8016_8080, (actor + 0x490) as u32) as f64;
    let sound = platform::read_u32(0x8042_9D60);
    if platform::read_f32(crate::platform::rel(0x807C_DE40)) as f64 <= scale {
        if platform::read_i32(actor + 0x8E0) == 0 {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(0x8019_8C30, sound, 0x256, sample.as_ptr() as u32, 0);
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1448));
        } else {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(0x8019_8C30, sound, 0x43D, sample.as_ptr() as u32, 0);
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_13C8));
        }
    }
    // partial: 0x8073DA10 only recovers its two guards before `halt_baddata`.
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    fn_8073d730(actor);
    vmethod0(actor + 0x410, 0x1C);
}

/// Arms the box's opening rise and searches for the ground below it.
///
/// # Original
/// - Ghidra: `FUN_8073dfe0` at `0x8073DFE0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073dfe0_FUN_8073dfe0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; rise word `+0x380`, flags `+0x120`,
///   position `+0xAC..+0xB4`, ground offset `+0x8D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x380`, sets bit `8` in `+0x120`, probes effect/actor id `0x24` at
/// the lowered position and, when a record comes back, stores its first word in
/// `+0x8D4`.
///
/// # Safety
/// The probe callee `0x80064610` must be live.
///
/// # Confidence
/// high - the flag bit, the id, the position record and the conditional store
/// are literal.
pub unsafe fn fn_8073dfe0(actor: usize) {
    platform::write_u32(actor + 0x380, 0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[2] = platform::read_u32(actor + 0xB4);
    platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) | 8);
    position[0] = platform::read_u32(actor + 0xAC);
    position[1] = (platform::read_f32(actor + 0xB0) - platform::read_f32(actor + 0x8D8)).to_bits();

    let record = abi_call5!(
        0x8006_4610,
        0x24,
        0,
        position.as_ptr() as u32,
        0,
        0
    );
    if record != 0 {
        platform::write_u32(actor + 0x8D4, platform::read_u32(record as usize));
    }
}

/// Waits for the spawned `0x24` record to reach state `2`.
///
/// # Original
/// - Ghidra: `FUN_8073e080` at `0x8073E080` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e080_FUN_8073e080.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; spawned handle `+0x8D4`, state object
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `+0x8D4` with `0x80162D00`; when that object's `+0x498` is `2` it
/// switches to descriptor `0x80831408`. Always stops the `+0x410` animation,
/// then runs [`fn_8073da10`] by address and [`fn_8073d730`].
///
/// # Safety
/// `+0x8D4` must be zero or a live handle.
///
/// # Confidence
/// medium - the two-field test and the descriptor are literal; the tail
/// `0x8073DA10` is translated in wave 167.
pub unsafe fn fn_8073e080(actor: usize) {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x8D4));
    if target != 0 && platform::read_i32(target as usize + 0x498) == 2 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1408));
    }
    vmethod0(actor + 0x410, 0x1C);
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    fn_8073d730(actor);
}

/// Collects the spawned item once its rise animation reaches `1.0`.
///
/// # Original
/// - Ghidra: `FUN_8073e130` at `0x8073E130` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e130_FUN_8073e130.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; spawned handle `+0x8D4`, reader count
///   `+0x8E8`, collected counter `+0x8FA`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the spawned object's `+0x434` value equals `1.0` (`DAT_807cde1c`), runs
/// [`fn_8073d8d0`], increments the `+0x8FA` counter and, once it reaches the
/// `+0x8E8` reader count, plays `0x8019C150(0x8042A4A8, 3)` and switches to
/// descriptor `0x80831488`. Always stops `+0x410`, then runs [`fn_8073da10`]
/// by address and [`fn_8073d730`].
///
/// # Safety
/// `+0x8D4` must be zero or a live handle and the counter must stay in range.
///
/// # Confidence
/// medium - the comparison, the counter and the descriptor are literal; the
/// tail `0x8073DA10` is translated in wave 167.
pub unsafe fn fn_8073e130(actor: usize) {
    let target = abi_call1!(0x8016_2D00, platform::read_u32(actor + 0x8D4));
    let mut arrived = false;
    if target != 0 {
        let value = call_f32_1(0x8016_8080, (target as usize + 0x434) as u32);
        arrived = platform::read_f32(crate::platform::rel(0x807C_DE1C)) == value;
    }

    if arrived {
        fn_8073d8d0(actor);
        let next = platform::read_u16(actor + 0x8FA).wrapping_add(1);
        platform::write_u16(actor + 0x8FA, next);
        if platform::read_i32(actor + 0x8E8) <= next as i32 {
            abi_call2!(0x8019_C150, platform::read_u32(0x8042_A4A8), 3);
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1488));
        }
    }

    vmethod0(actor + 0x410, 0x1C);
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    fn_8073d730(actor);
}

/// Advances the item's rise animation until the speed reaches zero.
///
/// # Original
/// - Ghidra: `FUN_8073e280` at `0x8073E280` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e280_FUN_8073e280.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; item height `+0x8AC`, speed `+0x8B8`,
///   item index `+0x8DC`, animations `+0x410`/`+0x450`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8073d880`] (which decays the speed), adds the new speed to `+0x8AC`
/// and, when the speed had already reached `0.0` (`DAT_807cde10`), switches to
/// descriptor `0x80831488`. Always stops `+0x410`; for item indices below `7` it
/// also stops `+0x450` and re-emits the `Wm_ob_itemteil` and
/// `Wm_ob_treasureboxwait` effects through [`fn_8073d760`]/[`fn_8073d7f0`],
/// then runs [`fn_8073d730`].
///
/// # Safety
/// All three animation/effect owners and the state object must be live.
///
/// # Confidence
/// high - the order of the stores and the index guard are literal; the C prints
/// `FUN_8073d880()` with its argument dropped and the actor is passed here.
pub unsafe fn fn_8073e280(actor: usize) {
    fn_8073d880(actor);
    let stopped = platform::read_f32(crate::platform::rel(0x807C_DE10)) == platform::read_f32(actor + 0x8B8);
    platform::write_f32(
        actor + 0x8AC,
        platform::read_f32(actor + 0x8AC) + platform::read_f32(actor + 0x8B8),
    );
    if stopped {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1488));
    }

    vmethod0(actor + 0x410, 0x1C);
    if platform::read_i32(actor + 0x8DC) < 7 {
        vmethod0(actor + 0x450, 0x1C);
        fn_8073d760(actor);
        fn_8073d7f0(actor);
    }
    fn_8073d730(actor);
}

/// Runs the close countdown and its two effect/animation tails.
///
/// # Original
/// - Ghidra: `FUN_8073e360` at `0x8073E360` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e360_FUN_8073e360.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; halfword countdown `+0x8F8`, variant
///   `+0x8E0`, item index `+0x8DC`, animations `+0x410`/`+0x450`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts `+0x8F8` down; at exactly `1` calls `0x80102260(3, 0, 0, 4)`. Always
/// runs [`fn_8073d730`] and stops `+0x410`; when the variant is not `1` and the
/// item index is below `7` it also stops `+0x450` and re-emits the
/// `Wm_ob_treasureboxwait` effect through [`fn_8073d7f0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the countdown, the `1` test and both index guards are literal.
pub unsafe fn fn_8073e360(actor: usize) {
    if platform::read_u16(actor + 0x8F8) != 0 {
        platform::write_u16(actor + 0x8F8, platform::read_u16(actor + 0x8F8) - 1);
    }
    if platform::read_u16(actor + 0x8F8) == 1 {
        abi_call4!(0x8010_2260, 3, 0, 0, 4);
    }

    fn_8073d730(actor);
    vmethod0(actor + 0x410, 0x1C);
    if platform::read_i32(actor + 0x8E0) != 1 && platform::read_i32(actor + 0x8DC) < 7 {
        vmethod0(actor + 0x450, 0x1C);
        fn_8073d7f0(actor);
    }
}
