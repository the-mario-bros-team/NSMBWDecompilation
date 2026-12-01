//! `daNiceBoat_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Places both beams from the bone-3 position, with a half-turn yaw split.
///
/// # Original
/// - Ghidra: `FUN_80703b40` at `0x80703B40` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703b40_FUN_80703b40.c`
///
/// # Arguments
/// * `owner` - boat-light actor; beams at `+0x574`, yaw at `+0xE04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads bone 3 into a position, then for each of the two beams stores
/// `0.0` at `+0xE0`, `0x28` at `+0xE4`, calls [`fn_80702110`] and subtracts
/// `0x8000` from the yaw.
///
/// # Safety
/// `owner` must be live and the model must have a bone 3.
///
/// # Confidence
/// high - the stride, the two stores, the yaw decrement and the two calls are
/// literal; only the matrix helper is unnamed.
pub unsafe fn fn_80703b40(owner: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);

    abi_call3!(
        0x8016_8180,
        owner + 0x478,
        3,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );

    let mut yaw = platform::read_u16(owner + 0xE04) as i16;
    let zero = platform::read_f32(crate::platform::rel(0x807C_C594)); // 0.0f
    let mut beam = owner + 0x574;
    loop {
        platform::write_f32(beam + 0xE0, zero);
        platform::write_u8(beam + 0xE4, 0x28);
        fn_80702110(beam, position.as_ptr() as usize, yaw);
        beam += 0xE8;
        yaw = yaw.wrapping_sub(0x8000u16 as i16);
        if beam >= owner + 0x744 {
            break;
        }
    }
}

/// Releases the two beam objects.
///
/// # Original
/// - Ghidra: `FUN_80703c00` at `0x80703C00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703c00_FUN_80703c00.c`
///
/// # Arguments
/// * `owner` - boat-light actor; beams start at `+0x574`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_807022d0`] on each `0xE8`-byte beam object.
///
/// # Safety
/// Both beams must be live.
///
/// # Confidence
/// high - the stride, the bound and the callee are literal.
pub unsafe fn fn_80703c00(owner: usize) {
    let mut beam = owner + 0x574;
    loop {
        fn_807022d0(beam);
        beam += 0xE8;
        if beam >= owner + 0x744 {
            break;
        }
    }
}

/// Resets the four two-byte player sound records.
///
/// # Original
/// - Ghidra: `FUN_80703c50` at `0x80703C50` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703c50_FUN_80703c50.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xDAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls to [`fn_80702510`], one per record.
///
/// # Safety
/// The eight-byte record span must be writable.
///
/// # Confidence
/// high - the `2` stride, the `+0xDB4` bound and the callee are literal.
pub unsafe fn fn_80703c50(owner: usize) {
    let mut record = owner + 0xDAC;
    loop {
        fn_80702510(record);
        record += 2;
        if record >= owner + 0xDB4 {
            break;
        }
    }
}

/// Updates the four per-player switch sound records from the player mask.
///
/// # Original
/// - Ghidra: `FUN_80703ca0` at `0x80703CA0` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703ca0_FUN_80703ca0.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`). It
///   returns no value; `mr r26,r3` (and `lha r4,0xE04(r3)`) right after it
///   consume the incoming owner. The `_restgpr_26` epilogue was already
///   unmodelled.
///
/// # Arguments
/// - `owner`: the player-switch owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Detects a yaw jump larger than `0xFF` between `+0xE04` and `+0xE06`, sets
/// the `+0xE10` direction byte, feeds each bit of the `+0xE11` player mask to
/// [`fn_80702520`], and latches the current yaw.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - the jump test, the bit loop, the five arguments and the latch are
/// literal.
pub unsafe fn fn_80703ca0(owner: usize) {
    let mut mask = platform::read_u8(owner + 0xE11) as u32;
    let current = platform::read_u16(owner + 0xE04) as i16 as i32;
    let previous = platform::read_u16(owner + 0xE06) as i16 as i32;
    let delta = current - previous;

    let mut trigger = false;
    if delta < -0xFF {
        trigger = (platform::read_u8(owner + 0xE10) as i8) > 0;
        platform::write_u8(owner + 0xE10, 0xFF);
    } else if delta > 0xFF {
        trigger = (platform::read_u8(owner + 0xE10) as i8) < 0;
        platform::write_u8(owner + 0xE10, 1);
    }

    let selected = platform::read_u8(owner + 0x430) as i8 as i32;
    let mut record = owner + 0xDAC;
    for index in 0..4u32 {
        fn_80702520(record, index, selected, mask & 1, trigger as u32);
        mask >>= 1;
        record += 2;
    }
    platform::write_u16(owner + 0xE06, platform::read_u16(owner + 0xE04));
}

/// Prepares the four two-byte player sound records.
///
/// # Original
/// - Ghidra: `FUN_80703d70` at `0x80703D70` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703d70_FUN_80703d70.c`
///
/// # Arguments
/// * `owner` - boat-light actor; records at `+0xDAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls to [`fn_807024c0`], one per two-byte record.
///
/// # Safety
/// The record span must be writable and the audio owner valid.
///
/// # Confidence
/// high - the `2` stride, the four iterations and the callee are literal.
pub unsafe fn fn_80703d70(owner: usize) {
    let mut record = owner + 0xDAC;
    for index in 0..4u32 {
        fn_807024c0(record, index);
        record += 2;
    }
}

/// Copies bone 3's translation into the `+0x55C` effect slot and applies it.
///
/// # Original
/// - Ghidra: `FUN_80704130` at `0x80704130` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704130_FUN_80704130.c`
///
/// # Arguments
/// * `owner` - boat-light actor; model at `+0x478`, slot at `+0x558`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three bone translation floats to `+0x55C..+0x564`, the constant
/// `80.0` to `+0x568`, then calls the `+0x558` vtable slot `+0x0C`.
///
/// # Safety
/// `owner` must be live and the model must have a bone 3.
///
/// # Confidence
/// medium - all offsets and stores are literal; `0x80168180`/`0x8016F130`
/// are NW4R matrix helpers identified by their argument shape.
pub unsafe fn fn_80704130(owner: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
    let mut translation = crate::platform::GuestLocal::new( [0f32; 3]);

    abi_call3!(
        0x8016_8180,
        owner + 0x478,
        3,
        matrix.as_mut_ptr() as u32
    );
    abi_call2!(
        0x8016_F130,
        matrix.as_mut_ptr() as u32,
        translation.as_mut_ptr() as u32
    );

    platform::write_f32(owner + 0x55C, translation[0]);
    platform::write_f32(owner + 0x560, translation[1]);
    platform::write_f32(owner + 0x564, translation[2]);
    platform::write_f32(owner + 0x568, platform::read_f32(crate::platform::rel(0x807C_C5B4))); // 80.0f
    vmethod0(owner + 0x558, 0x0C);
}

// ---------------------------------------------------------------------------
// Wave 121: the `0x8070` sled actor and its two neighbours (0x807045B0..0x8070E1B0)
// ---------------------------------------------------------------------------
//
// The `0x5C0`-byte actor allocated by [`fn_80708450`] owns a model archive at
// `+0x540`, the primary animation holder at `+0x544`, the primary clip at
// `+0x584` (cached model pointer `+0x5BC`) and, after the magic-body bind, a
// second holder at `+0x5F0` (cached pointer `+0x5EC`). Its state block lives at
// `+0x6DC`..`+0x798`: side index `+0x6DC`, six-way entry `+0x6E0`,
// `+0x6E4`/`+0x6E8` timers, the two ground heights `+0x6F0`/`+0x6F4`, the
// 0x48-by-0x0C per-side target table at `+0x6F8`, the cached limits
// `+0x788`/`+0x78C`, the frame timers `+0x790`/`+0x791` and the halfword
// countdown `+0x794`. The `0x8070C880..0x8070E1B0` handlers below are the
// animation-set binds and the state entry/step bodies of that actor; they all
// receive the actor in `r3`, which Ghidra drops on the internal calls.
//
// The two neighbouring objects are smaller: `0x807045B0..0x80704710` is a
// stage actor that resets `0x5C`-stride records at `+0xB84` and reports two
// interface events through `+0x394`, and `0x807078E0..0x80707E20` is the
// destructor/allocator/enter group of a third actor whose interface sits at
// `+0x394` and whose state halfwords sit at `+0x3E4`.

/// Resets the actor's four frame counters and its `0x5C`-stride records.
///
/// # Original
/// - Ghidra: `FUN_807045b0` at `0x807045B0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807045b0_FUN_807045b0.c`
///
/// # Arguments
/// * `owner` - live actor; four 2-byte counters at `+0xDAC`, record array
///   `+0xB84..+0xDAC`.
///
/// # Returns
/// `1`, matching the C's constant return.
///
/// # Side effects
/// Rewrites both record blocks through the two helpers.
///
/// # Safety
/// `owner` must be live and the record array initialised.
///
/// # Confidence
/// medium - the two calls and the constant return are literal; the role of the
/// two record blocks is `// inferred:` from their sizes.
pub unsafe fn fn_807045b0(owner: usize) -> u32 {
    // observed: `FUN_80703d70()` prints no argument; it walks the four byte
    // pairs at `+0xDAC` of the same actor.
    fn_80703d70(owner);
    fn_80703290(owner);
    1
}

/// Reports the `0x8082F220` interface event while the global counter has reached
/// the actor's own count.
///
/// # Original
/// - Ghidra: `FUN_80704630` at `0x80704630` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704630_FUN_80704630.c`
///
/// # Arguments
/// * `owner` - live actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface's `+0x18` slot with `0x8082F220` when
/// `0x80429CA0 <= 0x80703DC0()`.
///
/// # Safety
/// `owner` must be live and the interface initialised.
///
/// # Confidence
/// medium - the compare and the virtual dispatch are literal;
/// `0x80703DC0` is printed `void` by Ghidra but used for its result, and the
/// meaning of `0x80429CA0` is `// unknown:`.
pub unsafe fn fn_80704630(owner: usize) {
    let limit = platform::read_i32(0x8042_9CA0);
    if limit <= platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32) as i32 {
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F220));
    }
}

/// Steps the same counter and raises the actor's `+0xE8` value.
///
/// # Original
/// - Ghidra: `FUN_807046b0` at `0x807046B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807046b0_FUN_807046b0.c`
///
/// # Arguments
/// * `owner` - live actor; `+0xE8` receives `0x807CC588` verbatim.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80703DC0`, writes `+0xE8` and calls `0x8006CD40`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// medium - the store and the two calls are literal; the role of `+0xE8` is
/// `// unknown:`.
pub unsafe fn fn_807046b0(owner: usize) {
    platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32);
    platform::write_u32(owner + 0xE8, platform::read_u32(crate::platform::rel(0x807C_C588)));
    abi_call1!(0x8006_CD40, owner);
}

/// Reports the `0x8082F2A0` interface event under the same counter gate as
/// [`fn_80704630`].
///
/// # Original
/// - Ghidra: `FUN_80704710` at `0x80704710` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704710_FUN_80704710.c`
///
/// # Arguments
/// * `owner` - live actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface's `+0x18` slot with `0x8082F2A0`.
///
/// # Safety
/// `owner` must be live and the interface initialised.
///
/// # Confidence
/// medium - identical shape to [`fn_80704630`]; only the event name differs.
pub unsafe fn fn_80704710(owner: usize) {
    let limit = platform::read_i32(0x8042_9CA0);
    if limit <= platform::call1(crate::platform::rel(0x8070_3DC0), owner as u32) as i32 {
        vmethod1(owner + 0x394, 0x18, crate::platform::rel(0x8082_F2A0));
    }
}

/// Same phase-to-sine quantiser as [`fn_806d65a0`], on the `+0xE02` phase.
///
/// # Original
/// - Ghidra: `FUN_807040c0` at `0x807040C0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807040c0_FUN_807040c0.c`
///
/// # Arguments
/// * `this` - object with phase `+0xE02` and output `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x200` to the phase halfword and writes
/// `(u16)(i32)(sin(phase/256) * 128.0)` into `+0x104`.
///
/// # Safety
/// `this` must be writable over `+0xE02..+0x106`.
///
/// # Confidence
/// high - straight-line arithmetic with one sin call; only the phase slot and
/// the two float cells differ from [`fn_806d65a0`].
pub unsafe fn fn_807040c0(this: usize) {
    let phase = platform::read_u16(this + 0xE02).wrapping_add(0x200);
    platform::write_u16(this + 0xE02, phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_C5E8)),
    );
    platform::write_u16(
        this + 0x104,
        (sine * platform::read_f32(crate::platform::rel(0x807C_C590))) as i32 as u16,
    );
}

/// Oscillates the base height around `+0xDFC` with amplitude `2.0`.
///
/// # Original
/// - Ghidra: `FUN_80704050` at `0x80704050` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704050_FUN_80704050.c`
///
/// # Arguments
/// * `this` - object with phase `+0xE00`, centre height `+0xDFC` and height
///   output `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Subtracts `0x100` from the phase halfword and writes
/// `+0xDFC + 2.0 * sin(phase/256)` into `+0xB0`.
///
/// # Safety
/// `this` must be writable over `+0xE00..+0xB4`.
///
/// # Confidence
/// high - straight-line arithmetic with one sin call.
pub unsafe fn fn_80704050(this: usize) {
    let phase = platform::read_u16(this + 0xE00).wrapping_sub(0x100);
    platform::write_u16(this + 0xE00, phase);

    let sine = f32_of_f32(
        0x8023_7BD0,
        phase as f32 * platform::read_f32(crate::platform::rel(0x807C_C5E8)),
    );
    platform::write_f32(
        this + 0xB0,
        platform::read_f32(this + 0xDFC) + platform::read_f32(crate::platform::rel(0x807C_C58C)) * sine,
    );
}

/// One frame of the boat-light actor: band histogram and colour-record claim.
///
/// Ages the four per-kind claim timers, walks the six `0x5C`-byte player-switch
/// records at `+0xB84`, buckets every state-1/state-2 actor into one of five
/// distance bands around the boat's own `+0xAC` coordinate, claims one of the
/// sixteen 3-byte colour records for each close state-1 actor, copies the five
/// band counts into the five `0x90`-byte light objects at `+0x744`, stores the
/// four-bit player mask at `+0xE11`, and returns the number of set mask bits.
///
/// # Original
/// - Ghidra: `FUN_80703dc0` at `0x80703DC0` (648 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703dc0_FUN_80703dc0.c`
///
/// # Arguments
/// * `this` - the `0xE18`-byte boat-light actor (the object whose five light
///   objects start at `+0x744`).
///
/// # Returns
/// `popcount(mask & 0xF)` in `r3`. The caller `0x80704630` compares it with the
/// player count at `[0x80429CA0]`; Ghidra prototypes the body `void`.
///
/// # Side effects
/// Decrements `+0xE0A..+0xE0D`, writes the five band counts at
/// `+0x744 + i*0x90 + 0x3A`, the mask byte `+0xE11`, and may claim a colour
/// record through `0x80702EA0`.
///
/// # Safety
/// `this` must be live and every list node at `+0xB84..+0xDAC` must reach a live
/// actor with readable `+0x38C`, `+0x60` and `+0xAC`.
///
/// # Confidence
/// high - every guard, band threshold, store and call argument is literal; the
/// only `psq` words are the scalar `f31` spill pair through `qr0`.
pub unsafe fn fn_80703dc0(this: usize) -> u32 {
    // 1. Age the four per-kind claim timers at +0xE0A..+0xE0D.
    for k in 0..4usize {
        let p = this + 0xE0A + k;
        let b = platform::read_u8(p);
        if b != 0 {
            platform::write_u8(p, b.wrapping_sub(1));
        }
    }

    // 2. Five-byte distance histogram on the stack; 0x80160AD0 is the memset
    // thunk onto main.dol's memset at 0x800046B4.
    let mut hist = crate::platform::GuestLocal::new( [0u8; 5]);
    abi_call3!(0x8016_0AD0, hist.as_mut_ptr() as u32, 0, 5);

    // 3. Constants: band width 42.0 (0x807CC5E4), first threshold -105.0
    // (0x807CC5E0), so the four thresholds are -63, -21, 21 and 63.
    let band_width = 42.0f32;
    let mut slot = this + 0xB84;
    let end = this + 0xDAC;
    let mut mask = 0u32;

    // 4. The six player-switch records, each a list head at +0x10.
    while slot < end {
        let mut node = platform::read_u32(slot + 0x10) as usize;
        while node != 0 {
            let actor = platform::read_u32(node + 4) as usize;
            let mut best = 0usize;
            let state = platform::read_u8(actor + 0x38C);
            if state == 1 {
                let kind = actor_kind_byte(actor);
                if (kind as u32) < 4 {
                    mask |= 1 << (kind as u32);
                    best = actor;
                    // unknown: 0x8012DBE0 is the ledger's wm_find_actor_state_one.
                    let other = abi_call1!(0x8012_DBE0, actor) as usize;
                    if other != 0 {
                        let other_kind = actor_kind_byte(other);
                        if (other_kind as u32) < 4 {
                            mask |= 1 << (other_kind as u32);
                        }
                    }
                }
            } else if state == 2 {
                let kind = actor_kind_byte(actor);
                if (kind as u32) < 4 {
                    mask |= 1 << (kind as u32);
                    best = actor;
                }
            }

            if best != 0 {
                let d = platform::read_f32(best + 0xAC) - platform::read_f32(this + 0xAC);
                let mut band = 0usize;
                let mut threshold = -105.0f32;
                loop {
                    threshold += band_width;
                    if d < threshold {
                        hist[band] = hist[band].wrapping_add(1);
                        break;
                    }
                    band += 1;
                    if band == 4 {
                        hist[4] = hist[4].wrapping_add(1);
                        break;
                    }
                }

                // A state-1 actor claims a colour record when its own kind timer
                // has run out and it carries flag bit 0x1C.
                if state == 1 {
                    let kind = actor_kind_byte(best);
                    if (kind as u32) < 4
                        && platform::read_u8(this + 0xE0A + kind as usize) == 0
                        && abi_call2!(0x8005_6CF0, best, 0x1C) != 0
                    {
                        abi_call2!(crate::platform::rel(0x8070_2EA0), this, band as u32);
                        platform::write_u8(this + 0xE0A + kind as usize, 4);
                    }
                }
            }

            node = platform::read_u32(node + 0x0C) as usize;
        }
        slot += 0x5C;
    }

    // 5. Copy the histogram into the five light objects at +0x744 + i*0x90.
    let mut light = this + 0x744;
    for i in 0..5usize {
        platform::write_u8(light + 0x3A, hist[i]);
        light += 0x90;
    }

    // 6. Publish the mask and count its four low bits.
    platform::write_u8(this + 0xE11, mask as u8);
    let mut count = 0u32;
    let mut m = mask;
    for _ in 0..4 {
        count += m & 1;
        m >>= 1;
    }
    count
}

/// Creates the `boat_light_wood` light actor.
///
/// Resets the actor's position/scale bands, runs the model loader
/// [`fn_80702750`], optionally re-places the actor from the spawn flags through
/// the `0x800D9130` placement record, clears the `+0xA14` palette, draws the two
/// `0x80161460` values, runs the five `0x8070` setup bodies and pushes one of
/// two state descriptors. The return code discriminates "keep" (`1`) from
/// "discard" (`2`) using the world/mode gates at the end.
///
/// # Original
/// - Ghidra: `FUN_807041b0` at `0x807041B0` (572 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807041b0_FUN_807041b0.c`
///
/// # Arguments
/// * `actor` - the actor; spawn flags `+0x004`, position `+0x0AC`, scale
///   `+0x0DC`, velocity `+0x0E8`, tilt `+0x318..+0x324`, state interface
///   `+0x394`, model handle `+0x474`, animation block `+0x478`/`+0x53C`/`+0x558`,
///   palette `+0xA14`, placement record `+0xDBC` and the `+0xDF0..+0xE08`
///   spawn block.
///
/// # Returns
/// `1` when the actor stays, `2` when the mode gates ask the caller to discard
/// it.
///
/// # Side effects
/// The model load, the placement record, the palette clear, the five `0x8070`
/// setup bodies and one state push.
///
/// # Safety
/// `actor` must be a fresh actor; `+0x394`/`+0x558` must expose their virtual
/// slots and the `main.dol` cells `0x80315B98`, `0x80429F7C`, `0x8042A1C8`
/// must be live.
///
/// # Confidence
/// medium - every store, mask, call and gate is literal; the identification of
/// the actor as the `boat_light_wood` light and the tilt/emitter roles come from
/// the neighbouring `0x8070` bodies.
pub unsafe fn fn_807041b0(actor: usize) -> u32 {
    // observed: 1000.0f is `0x807CC5EC`, 0.0f `0x807CC530`, 1.0f `0x807CC550`,
    // -84.0f `0x807CC5F0`, 80.0f `0x807CC5F4`, 1024.0f `0x807CC5F8`.
    let flags = platform::read_u32(actor + 4);

    platform::write_f32(actor + 0xB4, 1000.0);
    platform::write_f32(actor + 0xE8, 0.0);
    platform::write_f32(actor + 0xEC, 0.0);
    platform::write_f32(actor + 0xF0, 0.0);
    platform::write_f32(actor + 0xDC, 1.0);
    platform::write_f32(actor + 0xE0, 1.0);
    platform::write_f32(actor + 0xE4, 1.0);
    platform::write_f32(actor + 0x320, -84.0);
    platform::write_f32(actor + 0x324, 80.0);
    platform::write_f32(actor + 0x318, 1024.0);
    platform::write_f32(actor + 0x31C, 1024.0);

    // unknown: 0x80043CA0 invalidates the byte range `+0x442..+0x449`.
    abi_call1!(0x8004_3CA0, actor);
    fn_80702750(actor);
    vmethod2(actor + 0x558, 0x08, (actor + 0x53C) as u32, 2);

    if flags & 1 != 0 {
        platform::write_u32(actor + 0xDF0, platform::read_u32(actor + 0xAC));
        platform::write_u32(actor + 0xDF4, platform::read_u32(actor + 0xB0));
        platform::write_u32(actor + 0xDF8, platform::read_u32(actor + 0xB4));
        // observed: `rlwinm r4,r31,12,28,31` = `(flags >> 20) & 0xF`;
        // `rlwinm r8,r31,8,24,31` = `(flags >> 24) & 0xFF`;
        // `rlwinm r9,r31,16,31,31` = `(flags >> 16) & 1`.
        call_u32x7(
            0x800D_9130,
            (actor + 0xDBC) as u32,
            (flags >> 20) & 0xF,
            (actor + 0xDF0) as u32,
            (actor + 0xE8) as u32,
            (actor + 0x10C) as u32,
            (flags >> 24) & 0xFF,
            (flags >> 16) & 1,
        );
        platform::write_u32(actor + 0xAC, platform::read_u32(actor + 0xDF0));
        platform::write_u32(actor + 0xB0, platform::read_u32(actor + 0xDF4));
        platform::write_u32(actor + 0xB4, platform::read_u32(actor + 0xDF8));
    }

    fn_80701cd0(actor + 0xA14);
    platform::write_u32(actor + 0xDFC, platform::read_u32(actor + 0xB0));
    // unknown: 0x800B2EE0 advances the r13 scale record and returns the draw;
    // the return value is live even though its own body declares `()`.
    platform::write_u16(actor + 0xE00, abi_call1!(0x800B_2EE0, 0x10000) as u16);
    platform::write_u16(actor + 0xE02, abi_call1!(0x800B_2EE0, 0x10000) as u16);

    fn_80702aa0(actor);
    fn_80702df0(actor);
    // observed: `rlwinm r4,r31,20,30,31` = `(flags >> 12) & 3`.
    fn_80703750(actor, (flags >> 12) & 3);
    fn_80703c50(actor);
    abi_call2!(0x8016_A000, actor + 0x478, actor + 0xDB4);

    if flags & 1 == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_F1E0));
    } else {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_F260));
    }

    fn_80702970(actor);
    // observed: the translated `fn_80702f40` drops its receiver, but this call
    // site passes `actor` in r3, so the address is called directly.
    abi_call1!(crate::platform::rel(0x8070_2F40), actor);
    // unknown: 0x80702FD0 is the 516-byte sibling setup body (no ledger row).
    abi_call1!(crate::platform::rel(0x8070_2FD0), actor);
    fn_807031e0(actor);
    fn_80702ce0(actor);

    let side = (flags >> 4) & 1;
    if platform::read_u32(0x8031_5B98) == 4
        && platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120C) == 5
        && platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120D) == 5
    {
        if side == 0 {
            return 2;
        }
    } else {
        let word = platform::read_u32(platform::read_u32(0x8042_9F7C) as usize + 0xAF4);
        if side != ((word >> 31) ^ 1) {
            return 2;
        }
    }
    1
}

/// Updates the boat-light player mask and the matching light animation.
///
/// # Original
/// - Ghidra: `FUN_80703a40` at `0x8070_3A40` (252 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80703a40_FUN_80703a40.c`
///
/// # Arguments
/// * `this` - boat-light actor; mode `+0x430`, timer `+0xE0F`, flags `+0xE08`,
///   animation `+0xE04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Depending on the live player count, arms the timer, rebuilds the mask
/// through [`fn_80703940`], then selects the pad entry
/// `[0x80429F50][mode + 1]`, reads it through `0x800B_5C50` and applies the
/// signed halfword to `+0xE04`; the fallback clears the animation with
/// `0x8015_F200`.
///
/// # Safety
/// `this` must be live and the pad table at `0x8042_9F50` readable.
///
/// # Confidence
/// high - the `cntlzw(count-1)` idiom at `0x8070_3A64` selects the
/// `count == 1` path; the C's `uVar1 >> 5 == 0` is the same test. Every store,
/// table index and pad call is literal.
pub unsafe fn fn_80703a40(this: usize) {
    let player = fn_80703840(this);
    let count = call0_ret(0x8005_FFB0) as i32;

    if count != 1 {
        if (player as u32) < 4 {
            platform::write_u8(this + 0xE0F, 0x10);
        }
        let mut selected = crate::platform::GuestLocal::<i32>::new( 0i32);
        fn_80703940(this, (selected.as_mut_ptr() as *mut i32) as usize, player as u32);
        if platform::read_u8(this + 0xE08) != 0 {
            platform::write_u8(this + 0x430, *selected as u8);
        }
        let timer = platform::read_u8(this + 0xE0F);
        if timer != 0 {
            platform::write_u8(this + 0xE0F, timer - 1);
        }
    } else if (player as u32) < 4 {
        platform::write_u8(this + 0x430, player as u8);
    }

    let mode = platform::read_u8(this + 0x430) as i8 as i32;
    if (mode as u32) < 4 {
        let table = platform::read_u32(0x8042_9F50) as usize;
        let pad = platform::read_u32(table + mode as usize * 4 + 4);
        // unknown: 0x800B5C50 is a halfword query on the pad record.
        let value = abi_call1!(0x800B_5C50, pad) as i32 as i16;
        abi_call3!(0x8015_F4F0, this + 0xE04, value as i32 as u32, 0x800);
    } else {
        abi_call5!(0x8015_F200, this + 0xE04, 0, 8, 0x800, 8);
    }
}

/// Runs one boat-light frame: light histogram, parity snap and landed cue.
///
/// # Original
/// - Ghidra: `FUN_80704790` at `0x8070_4790` (208 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80704790_FUN_80704790.c`
///
/// # Arguments
/// * `this` - boat-light actor; target `+0xDF0..+0xDF8`, previous `+0xDFC`,
///   mode halfword `+0xDDA`, flags `+0xDE2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80703dc0`], snaps `+0xAC..+0xB4` from `+0xDF0..+0xDF8`, writes
/// `+0xDFC`, and when `0x800D_9560(this + 0xDBC) != 0` scans the eight-byte
/// table at `0x807C_C600` for `+0xDDA` and raises sound `0x2AA` through
/// `0x8019_8C30` at the actor position. Clears `+0xDE2` bit `8` by calling
/// [`fn_80702a30`].
///
/// # Safety
/// `this` must be live and the sound manager `0x8042_9D60` initialised.
///
/// # Confidence
/// high - the `rlwinm` bit-3 test, the eight-entry table bounds and the `0x2AA`
/// cue are literal; the table bytes are `[5,7,0x0D,0x16,0x1A,0x20,0x25,0x2A]`.
pub unsafe fn fn_80704790(this: usize) {
    fn_80703dc0(this);
    let index = abi_call1!(0x800D_9560, this + 0xDBC) as i32;

    platform::write_f32(this + 0xAC, platform::read_f32(this + 0xDF0));
    platform::write_f32(this + 0xB0, platform::read_f32(this + 0xDF4));
    platform::write_f32(this + 0xB4, platform::read_f32(this + 0xDF8));
    platform::write_f32(this + 0xDFC, platform::read_f32(this + 0xDF4));

    if index != 0 {
        let mut byte = crate::platform::rel(0x807C_C600usize);
        let end = crate::platform::rel(0x807C_C608usize);
        while byte < end {
            if platform::read_u16(this + 0xDDA) == platform::read_u8(byte) as u16 {
                let sound = platform::read_u32(0x8042_9D60);
                let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
                abi_call4!(
                    0x8019_8C30,
                    sound,
                    0x2AA,
                    position.as_ptr() as u32,
                    0
                );
                break;
            }
            byte += 1;
        }
    }

    if platform::read_u16(this + 0xDE2) & 8 == 0 {
        fn_80702a30(this);
    }
}
