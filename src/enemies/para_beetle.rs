//! `daEnPataMet_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Body-actor motion integrator and matrix commit.
///
/// The horizontal speed `+0xEC` is advanced by the acceleration `+0x114` and
/// clamped to the `+0xF8` limit in the direction the acceleration points.
/// The base actor step `0x8006CD40` runs, [`fn_80ae0d30`] updates contacts and
/// height, and the second matrix `+0x548` is stepped through its `+0x1C`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80ae1080` at `0x80AE1080` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1080_FUN_80ae1080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; speed `+0xEC`, limit `+0xF8`, acceleration
///   `+0x114`, holder `+0x548`.
///
/// # Side effects
/// Steps the speed, runs the base step and the contact handler, and commits the
/// matrix.
///
/// # Safety
/// `actor` must be live and the `+0x548` holder's slot `+0x1C` callable.
///
/// # Confidence
/// high - the clamp, the three calls and the slot dispatch are literal.
pub unsafe fn fn_80ae1080(actor: usize) {
    let acceleration = crate::game::layouts::DBaseActor::at(actor as usize).gravity();
    let mut speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + acceleration;
    if acceleration < read_f32(crate::platform::rel(W89_F32_ZERO_BODY)) {
        if speed < crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() {
            speed = crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y();
        }
    } else if crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y() < speed {
        speed = crate::game::layouts::DBaseActor::at(actor as usize).speed_target().y();
    }
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);

    call1(FN_8006CD40, actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80AE_0D30u32), || fn_80ae0d30(actor));
    invoke_slot(actor + 0x548, 0x1C);
}


/// Releases a world-map object and optionally returns it to the allocator.
///
/// `0x8015F800(actor, 0)` always runs for a non-null object; the free call
/// `0x802B9280` only runs when the second argument is positive, which is the
/// usual `delete this` flag.
///
/// # Original
/// - Ghidra: `FUN_80ae1430` at `0x80AE1430` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1430_FUN_80ae1430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - `this` pointer; may be null.
/// * `free` - non-zero to return the block to the allocator.
///
/// # Returns
/// The `object` pointer, as the C++ ABI expects.
///
/// # Side effects
/// Releases sub-objects and may free the block.
///
/// # Safety
/// `object` must be null or the live object built by [`fn_80ae15b0`].
///
/// # Confidence
/// high - both calls, the null guard and the return are literal.
pub unsafe fn fn_80ae1430(object: usize, free: i32) -> usize {
    if object != 0 {
        call2(0x8015_F800, object as u32, 0);
        if free > 0 {
            call1(0x802B_9280, object as u32);
        }
    }
    object
}

/// 48-byte deleting-destructor forwarder: `0x802DCBFC(free, free, this)`.
///
/// # Original
/// - Ghidra: `FUN_80ae1550` at `0x80AE1550` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1550_FUN_80ae1550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word, duplicated in both argument slots by the
///   original compiler output.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn fn_80ae1550(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second 48-byte deleting-destructor forwarder, identical to
/// [`fn_80ae1550`].
///
/// # Original
/// - Ghidra: `FUN_80ae1580` at `0x80AE1580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1580_FUN_80ae1580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE1550`.
pub unsafe fn fn_80ae1580(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}


/// Binds the `met_pata` / `met_pataBig` model and its `wait` clip.
///
/// The variant index at `+0x818` selects one entry from each of the three
/// pointer tables at `0x80B5FAC0`, `0x80B5FAF8` and `0x80B5FB00`. The sequence
/// is the standard one for this REL: reset the `+0x528` loader with
/// `0x800690C0`, load the archive with `0x800DF180` into `+0x544`, look the
/// model up with `0x80239E30`, bind it to the `+0x548` matrix with
/// `0x80169D90` (size `0x20`, flag `1`), close the holder with `0x80064BD0`,
/// look up the `wait` clip with `0x8023A0B0`, bind the `(animation, clip)`
/// pair to `+0x588` with `0x801650D0`, attach it with `0x801651F0`, apply the
/// blend with `0x80169F80` and finally scale the second matrix by the
/// truncated `+0x5B0` factor through `0x80168FE0`.
///
/// # Original
/// - Ghidra: `FUN_80ae0560` at `0x80AE0560` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0560_FUN_80ae0560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - body actor; loader `+0x528`, model `+0x544`, matrices
///   `+0x548`/`+0x588`, variant `+0x818`, scale `+0x5B0`.
///
/// # Side effects
/// Loads an archive, writes `+0x544`, and binds three holder objects.
///
/// # Safety
/// `this` must be the live object whose constructor initialised `+0x528` and
/// `+0x818`; the archive must resolve on the target's file system.
///
/// # Confidence
/// high - the three pointer tables, the clip name and every call argument are
/// literal.
pub unsafe fn fn_80ae0560(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let variant = platform::read_u32(this + 0x818) as usize;
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        platform::read_u32(crate::platform::rel(W89_PTR_MET_PATA_NAMES) + 4 * variant),
        platform::read_u32(crate::platform::rel(W89_PTR_MET_PATA_ARCHIVES) + 4 * variant),
    );
    platform::write_u32(this + 0x544, model);

    let animation = crate::platform::GuestLocal::new( call2(
        FN_80239E30,
        (this + 0x544) as u32,
        platform::read_u32(crate::platform::rel(W89_PTR_MET_PATA_CLIPS) + 4 * variant),
    ));
    call6(
        FN_80169D90,
        (this + 0x548) as u32,
        ((animation.as_ptr() as *const u32)) as u32,
        (this + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (this + 0x548) as u32);

    let mut clip = call2(FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W89_STR_WAIT) as u32);
    // observed: 0x801650D0 takes the two words as two adjacent pointers, so the
    // pair is materialised in one array and passed as `&pair[0]`, `&pair[1]`.
    let pair = crate::platform::GuestLocal::new( [*animation, clip]);
    call5(
        FN_801650D0,
        (this + 0x588) as u32,
        pair.as_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        (this + 0x528) as u32,
        0,
    );
    let attach = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x588) as u32,
        (this + 0x548) as u32,
        attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W89_F32_ONE_BODY)) as f64,
        (this + 0x548) as u32,
        (this + 0x588) as u32,
    );

    // observed: the export also materialises `(longlong)(int)*(float *)(+0x5B0)`
    // into `local_28`, which is dead; the live path is the 2^52 integer-to-double
    // conversion that feeds the scale call, narrowed to `f32` first exactly as
    // the original `(double)(float)(...)` cast does.
    // observed: the `fctiwz` integer goes to `bl 0x800B2EE0` (a random value
    // below it); that result, not the integer, is the converted frame.
    // `fctiwz` gives 0x80000000 for NaN; the `as` cast would give 0.
    let frames = read_f32(this + 0x5B0);
    let limit = if frames.is_nan() { i32::MIN } else { frames as i32 };
    let scale = call1(0x800B_2EE0, limit as u32) as i32;
    call2_f64(
        FN_80168FE0,
        (scale as f64) as f32 as f64,
        (this + 0x588) as u32,
    );
    call1(FN_800690E0, (this + 0x528) as u32);
}

/// Switches the body actor's clip phase and stores the new phase word.
///
/// Phase `0` binds `wait`, `1` binds `ridden` and `2` binds `rise` (the table
/// at `0x80B5FB28`), each with its own flag from `0x80B30CF8`. The frame value
/// stays in `f1` because the function's first argument is the promoted
/// `undefined8` the export prints. After the bind the phase is written to
/// `+0x81C`.
///
/// # Original
/// - Ghidra: `FUN_80ae06d0` at `0x80AE06D0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae06d0_FUN_80ae06d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - blend frame, printed as an `undefined8` (an `f64` in `f1`).
/// * `actor` - body actor; model `+0x544`, matrices `+0x548`/`+0x588`.
/// * `phase` - 0..2, an index into the clip and flag tables.
///
/// # Side effects
/// Rebinds `+0x588`, applies the blend and writes `+0x81C`.
///
/// # Safety
/// `actor` must hold the two live holders, and `phase` must be `0..2`.
///
/// # Confidence
/// medium - the table, the flag words and the calls are literal; the two
/// `GQR0`/`ldexpf` fragments in the export are quantiser fiction, and the
/// `0`/`1`/`0` flag words are reproduced as raw words rather than as a
/// named animation flag.
pub unsafe fn fn_80ae06d0(frame: f64, actor: usize, phase: u32) {
    let clip = crate::platform::GuestLocal::new( [call2(
        FN_8023A0B0,
        (actor + 0x544) as u32,
        platform::read_u32(crate::platform::rel(W89_PTR_PHASE_CLIPS) + 4 * phase as usize),
    )]);
    call4(
        FN_801651F0,
        (actor + 0x588) as u32,
        (actor + 0x548) as u32,
        clip.as_ptr() as u32,
        platform::read_u32(crate::platform::rel(W89_PHASE_FLAGS) + 4 * phase as usize),
    );
    call3_f64(
        FN_80169F80,
        frame,
        (actor + 0x548) as u32,
        (actor + 0x588) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(W89_F32_ONE_BODY)) as f64, (actor + 0x588) as u32);
    platform::write_u32(actor + 0x81C, phase);
}

/// Emits the per-player "sweat" sound for one body-actor contact.
///
/// The actor arrives in `r3` (`mr r30,r3`), the player in `r4` (only tested for
/// zero) and the contact slot in `r5` (`extsb`). For player slot `0..3` the
/// per-player counter at `0x80429F10 + 0x100` is advanced; on reaching eight it
/// wraps to zero, plays sound `0x22F` and calls the un-translated burst
/// [`W89_FN_80AE0780`]. Otherwise the slot's own sound id from the BSS table
/// [`W89_SOUND_TABLE`] is played. `slot == -1` disables the whole body.
///
/// # Original
/// - Ghidra: `FUN_80ae0880` at `0x80AE0880` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0880_FUN_80ae0880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`); the
///   `_restgpr_27` epilogue (`0x802DCDC0`) was never modelled. The pretended
///   64-bit return was the incoming `r3`/`r4`: the actor and the player pointer,
///   not a pair.
///
/// # Arguments
/// * `actor` - the body actor (`r3`).
/// * `player` - the player pointer; zero suppresses the body (`r4`).
/// * `slot` - contact slot `0..3`, or `-1` for "no contact" (`r5`).
///
/// # Side effects
/// Writes the BSS sound table on first use, steps the per-player counter and
/// requests a positional sound at `+0xAC`.
///
/// # Safety
/// `actor` must be the live actor and `slot` must be `0..3` (or `-1`).
///
/// # Confidence
/// medium - every store, id and call is literal.
pub unsafe fn fn_80ae0880(actor: usize, player: u32, slot: i8) {
    if player == 0 || slot == -1 {
        return;
    }

    if platform::read_u8(crate::platform::rel(W89_SOUND_TABLE_READY)) == 0 {
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE), 0x227);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 4, 0x227);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 8, 0x228);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 12, 0x229);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 16, 0x22A);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 20, 0x22B);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 24, 0x22C);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 28, 0x22D);
        platform::write_u32(crate::platform::rel(W89_SOUND_TABLE) + 32, 0x22E);
        platform::write_u8(crate::platform::rel(W89_SOUND_TABLE_READY), 1);
    }

    // `+0x820` is a four-word slot array; the export walks it by adding four
    // bytes per slot index.
    let base = actor + 4 * (slot as i32) as usize;
    let mut emit = false;
    if platform::read_u32(base + 0x820) == 0 {
        let counter = platform::read_u32(W89_PLAYER_COUNTERS) as usize + 4 * (slot as i32) as usize + 0x100;
        let next = platform::read_u32(counter) + 1;
        platform::write_u32(counter, next);
        platform::write_u32(base + 0x820, next);
        if next == 8 {
            platform::write_u32(counter, 0);
            let mut point = crate::platform::GuestLocal::new( [0u32; 8]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call5(
                FN_80198290,
                platform::read_u32(DAT_80429D5C),
                0x22F,
                point.as_ptr() as u32,
                platform::read_u32(actor + 0x818) as u16 as i16 as u32,
                0,
            );
            call1(crate::platform::rel(W89_FN_80AE0780), actor as u32);
        } else {
            emit = true;
        }
    } else {
        emit = true;
    }
    if emit {
        let id = platform::read_u32(
            crate::platform::rel(W89_SOUND_TABLE) + 4 * platform::read_u32(base + 0x820) as usize,
        );
        let mut point = crate::platform::GuestLocal::new( [0u32; 8]);
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call5(
            FN_80198290,
            platform::read_u32(DAT_80429D5C),
            id,
            point.as_ptr() as u32,
            platform::read_u32(actor + 0x818) as u16 as i16 as u32,
            0,
        );
    }
}

/// Clears the body actor's four contact slots whose player is gone or acting.
///
/// The actor arrives in `r3` (`mr r29,r3`). For each non-zero slot word at
/// `+0x820..+0x82C` the player is fetched with `0x8005FB90`; the slot is
/// cleared when the player is missing, when either of the status flags `4`
/// and `0x3A` is set, when collision bits `0x2000`, `0x4000` (without
/// `0x8000`) or `0x10000` of `+0x274` are set, or when flag `0x53` is set.
/// The matching global counter at `0x80429F10 + 0x100` is cleared with it.
///
/// # Original
/// - Ghidra: `FUN_80ae0a20` at `0x80AE0A20` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0a20_FUN_80ae0a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the actor is the incoming `r3`.
///
/// # Arguments
/// - `actor`: the body actor, passed in `r3`.
///
/// # Side effects
/// Clears slot words and clears the shared counters.
///
/// # Safety
/// `actor` must be the live body actor and the player table behind
/// `0x8005FB90` must be valid.
///
/// # Confidence
/// high - the four-iteration loop, every mask and both stores are literal.
pub unsafe fn fn_80ae0a20(actor: usize) {
    let mut slot = 0usize;
    let mut base = actor;
    loop {
        if platform::read_u32(base + 0x820) != 0 {
            let player = call1(FN_8005FB90, slot as u32) as usize;
            let mut stale = player == 0;
            if player != 0 {
                let flag_a = call2(W89_FN_80056CF0, player as u32, 4);
                let flag_b = call2(W89_FN_80056CF0, player as u32, 0x3A);
                let mask = platform::read_u32(player + 0x274);
                stale = (mask & 0x2000) != 0 || flag_a != 0 || flag_b != 0;
                if (mask & 0x4000) != 0 && (mask & 0x8000) == 0 {
                    stale = true;
                }
                if (mask & 0x1_0000) != 0 {
                    stale = true;
                }
                if call2(W89_FN_80056CF0, player as u32, 0x53) != 0 {
                    stale = true;
                }
            }
            if stale {
                platform::write_u32(base + 0x820, 0);
                platform::write_u32(platform::read_u32(W89_PLAYER_COUNTERS) as usize + slot * 4 + 0x100, 0);
            }
        }
        slot += 1;
        base += 4;
        if slot >= 4 {
            break;
        }
    }
}

/// Reacts to one body-actor contact and, later, steps the reaction state.
///
/// First half: when the player's mask bit is not already in `+0x830`, the
/// actor chooses its knock-back speeds from `+0x818` and whether the player is
/// invulnerable (flags `0x1C`/`0x1F`), sets the `+0x114` acceleration to
/// `0.0625`, emits the per-player sound with [`fn_80ae0880`] and switches to
/// clip phase `1` if it is still in phase `0`.
/// Second half: in phase `1`, once the `+0x588` clip has finished
/// (`0x80169020`), the sign of the horizontal speed against `0.0` selects
/// clip phase `2`. The function always clears player flags `0x89`/`0x83` and
/// rearms the `+0x814` timer to `0x3C` frames.
///
/// # Original
/// - Ghidra: `FUN_80ae0b30` at `0x80AE0B30` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0b30_FUN_80ae0b30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; variant `+0x818`, speeds `+0xEC`/`+0xF8`,
///   acceleration `+0x114`, hit mask `+0x830`, timer `+0x814`.
/// * `player` - the contacting player object; type byte `+0x38C`, flags
///   `+0x1C`/`+0x1F`.
///
/// # Side effects
/// Writes five motion fields, the contact mask, two player flags and the timer,
/// and may rebind the clip.
///
/// # Safety
/// Both objects must be live and the class vtable of the player callable.
///
/// # Confidence
/// high - every constant, mask and call is literal; only the meaning of the
/// `0x89`/`0x83` player flags is inferred from their use as clears.
pub unsafe fn fn_80ae0b30(actor: usize, player: usize) {
    let mut mask = 0x80u8;
    if platform::read_u8(player + 0x38C) == 1 {
        let index = platform::read_u8(w89_player_kind(player)) as i8 as isize as usize; // extsb
        mask = platform::read_u8(crate::platform::rel(W89_PLAYER_MASKS).wrapping_add(index));
    }

    if (platform::read_u8(actor + 0x830) & mask) == 0 {
        // observed: the export guards the second probe inside the `&&` chain,
        // so it is only evaluated when the first one is clear.
        let mut invulnerable = call2(W89_FN_80056CF0, player as u32, 0x1C) != 0;
        if !invulnerable {
            invulnerable = call2(W89_FN_80056CF0, player as u32, 0x1F) != 0;
        }
        let variant = platform::read_u32(actor + 0x818);
        if !invulnerable {
            if variant == 0 {
                write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B3_0D18))); // -1.25
                write_f32(actor + 0xF8, read_f32(crate::platform::rel(W89_F32_ONE_BODY))); // 1.0
            } else {
                write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B3_0D1C))); // -1.0
                write_f32(actor + 0xF8, read_f32(crate::platform::rel(0x80B3_0D14))); // -0.5
            }
        } else if variant == 0 {
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B3_0D0C))); // -1.875
            write_f32(actor + 0xF8, read_f32(crate::platform::rel(W89_F32_ONE_BODY))); // 1.0
        } else {
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B3_0D10))); // -1.5
            write_f32(actor + 0xF8, read_f32(crate::platform::rel(0x80B3_0D14))); // -0.5
        }
        write_f32(actor + 0x114, read_f32(crate::platform::rel(0x80B3_0D20))); // 0.0625

        let index = platform::read_u8(w89_player_kind(player));
        platform::in_frame(crate::platform::rel(0x80AE_0880u32), || fn_80ae0880(actor, player as u32, index as i8));
        if platform::read_u32(actor + 0x81C) == 0 {
            platform::in_frame(crate::platform::rel(0x80AE_06D0u32), || fn_80ae06d0(read_f32(crate::platform::rel(0x80B3_0C34)) as f64, actor, 1)); // 8.0
        }
    }

    if platform::read_u32(actor + 0x81C) == 1
        && call1(FN_80169020, (actor + 0x588) as u32) != 0
    {
        let speed = read_f32(actor + 0xEC);
        if platform::read_u32(actor + 0x818) == 0 {
            if read_f32(crate::platform::rel(W89_F32_ZERO_BODY)) <= speed {
                platform::in_frame(crate::platform::rel(0x80AE_06D0u32), || fn_80ae06d0(read_f32(crate::platform::rel(W89_F32_ONE_BODY)) as f64, actor, 2));
            }
        } else if speed <= read_f32(crate::platform::rel(W89_F32_ZERO_BODY)) {
            platform::in_frame(crate::platform::rel(0x80AE_06D0u32), || fn_80ae06d0(read_f32(crate::platform::rel(W89_F32_ONE_BODY)) as f64, actor, 2));
        }
    }

    call2(W89_FN_80056C70, player as u32, 0x89);
    call2(W89_FN_80056C70, player as u32, 0x83);
    platform::write_u32(actor + 0x814, 0x3C);
}

/// Body-actor per-frame handler: sweeps contacts, then snaps to the target
/// height.
///
/// Every player in the three contact lists is masked and reacted to by
/// [`fn_80ae0b30`]. When no player is touching the actor, the `+0x831` flag
/// decides whether the height `+0xB0` should be snapped onto the `+0x808`
/// target and the vertical speed `+0xEC` and acceleration `+0x114` zeroed;
/// the comparison direction depends on the `+0x818` variant, i.e. on whether
/// the actor hangs below or above its target. `+0x830` being non-zero means a
/// hit was already resolved this frame: it restores the zero-speed state, and
/// in variant `1` raises the `Wm_en_patametsweat` effect. Finally the freshly
/// accumulated mask is stored back to `+0x830`.
///
/// # Original
/// - Ghidra: `FUN_80ae0d30` at `0x80AE0D30` (800 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0d30_FUN_80ae0d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The image reads the actor from
///   the incoming `r3` (`lwz r26,0x5D0(r3)`, `mr r29,r3`), so it is now an
///   explicit parameter.
///
/// # Arguments
/// * `actor` - live body actor; the incoming `r3`.
///
/// # Side effects
/// Writes height, speeds, acceleration, the snap flag and the contact mask,
/// and may raise an effect.
///
/// # Safety
/// `actor` must be live; the contact lists, the `+0x6D4` effect holder and
/// every player object must be valid.
///
/// # Confidence
/// medium - the loops, the masks and every store are literal; the roles of
/// `+0x808` (target height) and `+0x831` (snap latch) are inferred from the
/// comparisons, and the `0x80AE0780` burst is not translated.
pub unsafe fn fn_80ae0d30(actor: usize) {
    let mut mask = w89_sweep_contacts(actor, actor + 0x5D0);
    if platform::read_u32(actor + 0x818) == 1 {
        mask |= w89_sweep_contacts(actor, actor + 0x62C);
        mask |= w89_sweep_contacts(actor, actor + 0x688);
    }

    if mask == 0 {
        if platform::read_u8(actor + 0x830) == 0 {
            if platform::read_u8(actor + 0x831) != 0 {
                if platform::read_u32(actor + 0x818) == 0 {
                    if platform::read_u32(actor + 0x814) == 1 {
                        write_f32(actor + 0xF8, read_f32(crate::platform::rel(0x80B3_0D14))); // -0.5
                        write_f32(actor + 0x114, read_f32(crate::platform::rel(0x80B3_0D24))); // -0.0625
                    }
                    if read_f32(actor + 0xB0) <= read_f32(actor + 0x808) {
                        write_f32(actor + 0xB0, read_f32(actor + 0x808));
                        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
                        write_f32(actor + 0x114, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
                    }
                } else {
                    if platform::read_u32(actor + 0x814) == 1 {
                        write_f32(actor + 0xF8, read_f32(crate::platform::rel(0x80B3_0D28))); // 0.5
                        write_f32(actor + 0x114, read_f32(crate::platform::rel(0x80B3_0D20))); // 0.0625
                    }
                    if read_f32(actor + 0x808) <= read_f32(actor + 0xB0) {
                        write_f32(actor + 0xB0, read_f32(actor + 0x808));
                        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
                        write_f32(actor + 0x114, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
                    }
                }
            }
        } else {
            platform::write_u8(actor + 0x831, 0);
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
            write_f32(actor + 0x114, read_f32(crate::platform::rel(W89_F32_ZERO_BODY)));
            if platform::read_u32(actor + 0x81C) != 0 {
                platform::in_frame(crate::platform::rel(0x80AE_06D0u32), || fn_80ae06d0(read_f32(crate::platform::rel(0x80B3_0C38)) as f64, actor, 0)); // 8.0
            }
            if platform::read_u32(actor + 0x818) == 0 {
                if read_f32(actor + 0x808) <= read_f32(actor + 0xB0) {
                    platform::write_u8(actor + 0x831, 1);
                }
            } else if read_f32(actor + 0xB0) <= read_f32(actor + 0x808) {
                platform::write_u8(actor + 0x831, 1);
            }
        }
    } else if platform::read_u32(actor + 0x818) == 1 {
        w89_effect_slot(actor + 0x6D4, crate::platform::rel(W89_STR_PATAMETSWEAT), actor + 0x7FC);
    }

    platform::write_u8(actor + 0x830, mask);
}

// --- 135b.11 `0x80AE0780` per-player effect burst ----------------------------

/// Emits the `0x3C`/`0x87` effect at every eligible player.
///
/// The loop walks the four player slots. A slot is skipped when the player is
/// absent, when its bit in the per-slot mask at `0x80429CA8` is clear, or when
/// `0x80056CF0(player, 0x53)` reports that it cannot receive the effect. The
/// six-float record is `(x, 2 + manager[+0x3C], 0)` followed by the player
/// position, and is handed to `0x80064610(0x3C, 0x87, &record, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80ae0780` at `0x80AE0780` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0780_FUN_80ae0780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One effect request per eligible slot.
///
/// # Safety
/// Both `main.dol` globals must be initialised and `0x80064610` must be
/// callable.
///
/// # Confidence
/// medium - the mask test, the flag test and the exact six-float record are
/// literal; `0x80064610` is outside this module and its record is only known
/// from its five-argument call shape.
pub unsafe fn fn_80ae0780() {
    let lift = read_f32(crate::platform::rel(W153_F32_80B30D04));
    let zero = read_f32(crate::platform::rel(W153_F32_80B30CC0));

    for slot in 0..4u32 {
        let player = call1(FN_8005F900, slot) as usize;
        if player == 0 {
            continue;
        }
        // observed: `slw r0,r30,r0` then `and.` against the mask byte.
        if (platform::read_u8(DAT_80429CA8) as u32) & ((1u64 << ((slot & 0xFF) & 63)) as u32) == 0 {
            continue;
        }
        if call2(FN_80056CF0, player as u32, 0x53) != 0 {
            continue;
        }

        let manager = platform::read_u32(DAT_80429E00) as usize;
        let x = read_f32(player + 0xAC);
        let record = crate::platform::GuestLocal::at_frame(8, [
            x,
            lift + read_f32(manager + 0x3C),
            zero,
            x,
            read_f32(player + 0xB0),
            read_f32(player + 0xB4),
        ]);
        call5(
            FN_80064610,
            0x3C,
            0x87,
            record.as_ptr() as u32,
            0,
            0,
        );
    }
}


/// Allocates and constructs one `daEnPataKuribo_c` actor (size `0x838`).
///
/// Observed layout: class vtable `0x80B5FB48` at `+0x060`, a model at
/// `+0x528`, an owner at `+0x548`, a `0x80B330E0` holder at `+0x588`, three
/// `0x800DB450` animation holders at `+0x5C0`, `+0x61C`, `+0x678`, and a
/// `0x80329958` helper at `+0x6D4`.
///
/// # Original
/// - Ghidra: `FUN_80adfdd0` at `0x80ADFDD0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfdd0_FUN_80adfdd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and every field are explicit.
pub unsafe fn alloc_pata_kuribo_actor() -> usize {
    let base = call1(FN_801628C0, 0x838) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_FB48));
        call1(FN_80069020, (base + 0x528) as u32);
        platform::write_u32(base + 0x544, 0);
        call1(FN_80169CD0, (base + 0x548) as u32);
        call1(FN_80168D10, (base + 0x588) as u32);
        platform::write_u32(base + 0x588, crate::platform::rel(0x80B3_30E0));
        call1(FN_800DB450, (base + 0x5C0) as u32);
        call1(FN_800DB450, (base + 0x61C) as u32);
        call1(FN_800DB450, (base + 0x678) as u32);
        call1(FN_802D7AA0, (base + 0x6D4) as u32);
        platform::write_u32(base + 0x6D4, 0x8032_9958);
        platform::write_u32(base + 0x7E8, 0);
        platform::write_u32(base + 0x7EC, 0);
        platform::write_u8(base + 0x7F0, 0);
        platform::write_u8(base + 0x7F1, 0);
        platform::write_u32(base + 0x7F4, 0);
        platform::write_u32(base + 0x7F8, 0);
    }
    base
}
