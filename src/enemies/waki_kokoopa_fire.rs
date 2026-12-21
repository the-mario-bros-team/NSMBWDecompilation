//! `daWakiKokoopaFire_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the selection timer and spawns the `0x118` actor at the chosen point.
///
/// When a masking byte at `+0x404` is set and no player is outside the cached
/// rectangle, the timer is reloaded and the frame ends. Otherwise the timer at
/// `+0x3D0` counts down; at zero the player list is sorted (`0x80749750`), a
/// mode is chosen (`0x807498C0`), [`fn_807499d0`] builds the position, the
/// `0x118` spawn runs (`0x807492B0`) and the chosen mode is pushed into the
/// five-word history before the timer reload [`fn_80749710`].
///
/// # Original
/// - Ghidra: `FUN_80749f60` at `0x80749F60` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749f60_FUN_80749f60.c`
///
/// # Arguments
/// * `actor` - the owning object; gate `+0x404`, timer `+0x3D0`, list `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the chosen position into the spawned object at `+0x460..+0x468`.
///
/// # Safety
/// `actor` must be live and the cached rectangle populated.
///
/// # Confidence
/// medium - every guard, store and call site is literal; `0x80749750` and
/// `0x807492B0` are left untranslated and are called by address, and
/// `0x807498C0` is declared `void` in its own export although this caller
/// consumes its `r3` result as the chosen mode.
pub unsafe fn fn_80749f60(actor: usize) {
    if platform::read_i32(actor + 0x404) > 0 && platform::in_frame(crate::platform::rel(0x8074_95B0u32), || fn_807495b0(actor)) == 0 {
        fn_807496e0(actor);
        return;
    }

    let timer = platform::read_i32(actor + 0x3D0) - 1;
    platform::write_i32(actor + 0x3D0, timer);
    if timer < 1 {
        // unknown: 0x80749750 sorts the four active players and stores their
        // order; its export is a mangled paired-single block.
        let count = abi_call1!(crate::platform::rel(0x8074_9750), actor);
        platform::write_u32(actor + 0x3D4, count);

        // observed: the callee is declared `void`, yet this caller uses its
        // `r3` as the selection mode, so the address call preserves that.
        let mode = abi_call1!(crate::platform::rel(0x8074_98C0), actor);
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::in_frame(crate::platform::rel(0x8074_99D0u32), || fn_807499d0(position.as_mut_ptr() as usize, actor, mode));

        // unknown: 0x807492B0 assembles the `0x118` spawn position; declared
        // `void`, but this caller uses `r3` as the spawned object.
        let spawned =
            abi_call2!(crate::platform::rel(0x8074_92B0), actor, position.as_mut_ptr() as u32) as usize;
        if spawned != 0 {
            platform::write_u32(spawned + 0x460, position[0].to_bits());
            platform::write_u32(spawned + 0x464, position[1].to_bits());
            platform::write_u32(spawned + 0x468, position[2].to_bits());
        }

        fn_807496b0(actor, mode);
        fn_80749710(actor);
    }
}


/// Refreshes the actor's screen-space rectangle from one player's view.
///
/// `0x8008E890` fills a four-float block (`x`, `y`, `width`, `height`); the
/// body writes `x` and `y` at `+0x408`/`+0x40C`, the right edge `x + width` at
/// `+0x410` and the bottom edge `y - height` at `+0x414`. The player index is
/// the low byte of the word at `+0x404`.
///
/// # Original
/// - Ghidra: `FUN_80749510` at `0x80749510` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749510_FUN_80749510.c`
///
/// # Arguments
/// * `actor` - the owning actor; player index word at `+0x404`, rectangle at
///   `+0x408..+0x414`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four floats; calls `0x8008E890` once.
///
/// # Safety
/// The view object and the stack rectangle must be valid; the actor must be
/// live.
///
/// # Confidence
/// high - the call, the four stores and their arithmetic are literal.
pub unsafe fn fn_80749510(actor: usize) {
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        platform::read_u32(actor + 0x404) & 0xFF,
        rect.as_mut_ptr() as u32
    );
    platform::write_f32(actor + 0x408, rect[0]);
    platform::write_f32(actor + 0x40C, rect[1]);
    platform::write_f32(actor + 0x410, rect[0] + rect[2]);
    platform::write_f32(actor + 0x414, rect[1] - rect[3]);
}

/// Reports whether any active player is outside the cached rectangle.
///
/// Walks indices `0..3`, skipping absent players and players whose bit is clear
/// in `0x80429CA8`. The loop returns `0` as soon as an active player's position
/// (at `+0xAC`) fails the rectangle test [`fn_80749650`], and `1` when all four
/// indices were exhausted.
///
/// # Original
/// - Ghidra: `FUN_807495b0` at `0x807495B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807495b0_FUN_807495b0.c`
///
/// # Arguments
/// * `actor` - the owning actor whose rectangle is tested.
///
/// # Returns
/// `0` when an active player is outside the rectangle, `1` otherwise.
///
/// # Side effects
/// Calls `0x8005F900` at most four times and [`fn_80749650`] per active player.
///
/// # Safety
/// The player table behind `0x8005F900` and the actor must be valid.
///
/// # Confidence
/// medium - the mask test and the loop are literal; `0x8005F900` is typed
/// `void` by its own export but its result is used as a pointer here.
pub unsafe fn fn_807495b0(actor: usize) -> u32 {
    let mut index = 0u32;
    loop {
        // unknown: 0x8005F900 resolves a player index to an actor pointer; the
        // export loses the return type, the callers use r3.
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0
            && ((platform::read_u8(0x8042_9CA8) as u32) & ((1u64 << ((index & 0xFF) & 63)) as u32)) != 0
            && fn_80749650(actor, player + 0xAC) == 0
        {
            return 0;
        }

        index += 1;
        if index > 3 {
            return 1;
        }
    }
}

/// Tests a world position against the rectangle cached at `+0x408..+0x414`.
///
/// The test is `left <= x <= right` and `bottom <= y <= top`. The last
/// comparison is written in the C as `countLeadingZeros(y < bottom) >> 5`,
/// which is `1` exactly when `y >= bottom`.
///
/// # Original
/// - Ghidra: `FUN_80749650` at `0x80749650` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749650_FUN_80749650.c`
///
/// # Arguments
/// * `actor` - the owning actor; rectangle at `+0x408..+0x414`.
/// * `point` - pointer to two floats (`x`, `y`).
///
/// # Returns
/// `1` when the point is inside the closed rectangle, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `point..point+8` must be readable and the actor live.
///
/// # Confidence
/// high - the four comparisons and the `countLeadingZeros` shape are literal.
pub unsafe fn fn_80749650(actor: usize, point: usize) -> u32 {
    let x = platform::read_f32(point);
    let y = platform::read_f32(point + 4);
    if x < platform::read_f32(actor + 0x408) {
        return 0;
    }
    if platform::read_f32(actor + 0x410) < x {
        return 0;
    }
    if platform::read_f32(actor + 0x40C) < y {
        return 0;
    }

    // observed: `countLeadingZeros(y < bottom) >> 5` is 1 when `y >= bottom`.
    if y >= platform::read_f32(actor + 0x414) {
        1
    } else {
        0
    }
}

/// Shifts the five-entry slot history at `+0x3EC..+0x3FC` and pushes a value.
///
/// The copy runs from the newest (`+0x3F8` into `+0x3FC`) down to the oldest
/// (`+0x3EC` into `+0x3F0`); the incoming `value` then becomes the new
/// `+0x3EC`.
///
/// # Original
/// - Ghidra: `FUN_807496b0` at `0x807496B0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807496b0_FUN_807496b0.c`
///
/// # Arguments
/// * `actor` - the owning actor.
/// * `value` - the slot index to record as the newest entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every copy and the final store are literal.
pub unsafe fn fn_807496b0(actor: usize, value: u32) {
    let second = platform::read_u32(actor + 0x3F8);
    let third = platform::read_u32(actor + 0x3F4);
    let fourth = platform::read_u32(actor + 0x3F0);
    let fifth = platform::read_u32(actor + 0x3EC);
    platform::write_u32(actor + 0x3FC, second);
    platform::write_u32(actor + 0x3F8, third);
    platform::write_u32(actor + 0x3F4, fourth);
    platform::write_u32(actor + 0x3F0, fifth);
    platform::write_u32(actor + 0x3EC, value);
}

/// Reloads the wait timer from the parameter nibble, halved.
///
/// The nibble is `(word at +4 >> 12) & 0xF`; a zero nibble means the default
/// `0x8C` ticks, otherwise `nibble * 0x3C`. The stored value is that count
/// shifted right by one (an arithmetic shift, as in the C).
///
/// # Original
/// - Ghidra: `FUN_807496e0` at `0x807496E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807496e0_FUN_807496e0.c`
///
/// # Arguments
/// * `actor` - the owning actor; spawn parameter word at `+4`, timer at
///   `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer word.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the nibble extraction, both constants and the shift are literal.
pub unsafe fn fn_807496e0(actor: usize) {
    let nibble = (platform::read_u32(actor + 4) >> 12) & 0xF;
    let ticks = if nibble == 0 { 0x8C } else { nibble * 0x3C };
    platform::write_i32(actor + 0x3D0, (ticks as i32) >> 1);
}

/// Reloads the wait timer from the parameter nibble, with jitter.
///
/// A non-zero nibble selects `nibble * 0x3C`; a zero nibble falls back to
/// `0x8C` plus a random `0..0x7F` jitter from `0x8042A200`. The C performs two
/// stores in the fallback branch; both are kept here.
///
/// # Original
/// - Ghidra: `FUN_80749710` at `0x80749710` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749710_FUN_80749710.c`
///
/// # Arguments
/// * `actor` - the owning actor; parameter word at `+4`, timer at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer word; reads the RNG state.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch, the mask and both stores are literal.
pub unsafe fn fn_80749710(actor: usize) {
    let nibble = (platform::read_u32(actor + 4) >> 12) & 0xF;
    if nibble != 0 {
        platform::write_u32(actor + 0x3D0, nibble * 0x3C);
        return;
    }

    platform::write_u32(actor + 0x3D0, 0x8C);
    // observed: the first store is overwritten immediately; both are kept
    // because the C emits both.
    platform::write_u32(
        actor + 0x3D0,
        (platform::read_u32(0x8042_A200) & 0x7F) + 0x8C,
    );
}

/// Counts how often each of the eight slot indices appears in the history.
///
/// The five history words `+0x3EC..+0x3FC` are compared against every index
/// `0..7`; the counts are then sampled with `0x800B2EE0(0x10)` through the
/// table at `0x807CE540` until an entry with fewer than three uses is found,
/// or 30 attempts have been made.
///
/// # Original
/// - Ghidra: `FUN_807498c0` at `0x807498C0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807498c0_FUN_807498c0.c`
///
/// # Arguments
/// * `actor` - the owning actor; history at `+0x3EC..+0x3FC`.
///
/// # Returns
/// Nothing (the C declares `void`; no result is consumed here).
///
/// # Side effects
/// Calls `0x800B2EE0` up to 30 times.
///
/// # Safety
/// `actor` must be live and the RNG table readable.
///
/// # Confidence
/// medium - the counting loop and the 30-attempt bound are literal; the
/// shuffle table's contents are `// unknown:`, so the index is bounds-checked
/// instead of reading stack garbage as the C would.
pub unsafe fn fn_807498c0(actor: usize) -> u32 {
    let mut counts = [0i32; 11];
    for slot in 0..8i32 {
        let mut count = 0i32;
        for offset in [0x3ECusize, 0x3F0, 0x3F4, 0x3F8, 0x3FC] {
            if slot == platform::read_i32(actor + offset) {
                count += 1;
            }
        }
        counts[slot as usize] = count;
    }

    let mut attempt = 0;
    loop {
        let roll = abi_call1!(0x800B_2EE0, 0x10) as usize;
        let entry = platform::read_i32(crate::platform::rel(0x807C_E540) + roll * 4);
        // observed: `lwzx r3,r30,r0` leaves the drawn entry in `r3` at both
        // exits; the caller (0x80749F60) uses it as the mode.
        if (entry as usize) < counts.len() && counts[entry as usize] < 3 {
            return entry as u32;
        }

        attempt += 1;
        if attempt >= 0x1E {
            return entry as u32;
        }
    }
}

/// Copies a player's world position (three words) to an output buffer.
///
/// The player object comes from `0x8005F900`; its `+0xAC`, `+0xB0` and `+0xB4`
/// words are copied verbatim, so the floats keep their exact bit patterns.
///
/// # Original
/// - Ghidra: `FUN_80749c00` at `0x80749C00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749c00_FUN_80749c00.c`
///
/// # Arguments
/// * `out` - destination for three words.
/// * `_unused` - the C's second argument, never read by the body.
/// * `player_index` - forwarded to `0x8005F900`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words.
///
/// # Safety
/// `out..out+12` must be writable; the resolved player must be non-null.
///
/// # Confidence
/// high - the three copies are literal; the second argument is provably dead.
pub unsafe fn fn_80749c00(out: usize, _unused: u32, player_index: u32) {
    let player = abi_call1!(0x8005_F900, player_index) as usize;
    platform::write_u32(out, platform::read_u32(player + 0xAC));
    platform::write_u32(out + 4, platform::read_u32(player + 0xB0));
    platform::write_u32(out + 8, platform::read_u32(player + 0xB4));
}

/// Destroys a state object and optionally releases its storage.
///
/// Runs the generic state/name destructor `0x8015F800` and, when `free` is
/// positive, `0x802B9280`. The receiver is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_8074a1b0` at `0x8074A1B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a1b0_FUN_8074a1b0.c`
///
/// # Arguments
/// * `state` - state object pointer, possibly null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_8074a1b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates and initialises the `0x420`-byte owner with vtable `0x80811358`.
///
/// # Original
/// - Ghidra: `FUN_80749180` at `0x80749180` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749180_FUN_80749180.c`
///
/// # Arguments
/// None; the allocation size `0x420` is a literal in the export.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Takes `0x420` bytes from the game heap, runs the base constructor
/// `0x80066FC0` and writes the vtable pointer at `+0x60`.
///
/// # Safety
/// The heap allocator must be initialised.
///
/// # Confidence
/// high - the size, the vtable store and the allocation call are literal.
pub unsafe fn fn_80749180() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x420) as usize;
    if object != 0 {
        // unknown: 0x80066FC0 is the class base constructor; Ghidra drops the
        // receiver, which is the freshly allocated object.
        platform::call1(0x8006_6FC0, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(0x8081_1358));
    }
    object
}

/// Runs the virtual at `+0x10` of the sub-object at `+0x394` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80749250` at `0x80749250` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749250_FUN_80749250.c`
///
/// # Arguments
/// * `actor` - the owning object; sub-object pointer at `+0x394`.
///
/// # Returns
/// The constant `1`, not the virtual's result.
///
/// # Side effects
/// Calls one indirect function pointer.
///
/// # Safety
/// The sub-object and its slot `+0x10` must hold a valid code pointer.
///
/// # Confidence
/// medium - the load, the double indirection and the constant result are
/// literal; the export prints no arguments for the virtual, so no receiver is
/// assumed here.
pub unsafe fn fn_80749250(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    1
}

// ---------------------------------------------------------------------------
// Eight-way player-selection switch (0x807499D0..0x80749F60)
// ---------------------------------------------------------------------------

/// Copies one of eight candidate positions to `out`.
///
/// The switch selects the slot: `0`/`1` take the first two entries of the
/// player list at `+0x3DC`; `2`/`3` take the last and second-to-last entries
/// of the list clipped at zero; `4`/`5`/`6` take the nearest, highest and
/// lowest entry by [`fn_80749d00`]/[`fn_80749de0`]/[`fn_80749e90`]; `7`
/// blends the first two entries through `0x80749C50`. A list shorter than two
/// entries forces mode `0`. The final statement adds the constant at
/// `0x807CE580` to the `y` word.
///
/// # Original
/// - Ghidra: `FUN_807499d0` at `0x807499D0` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807499d0_FUN_807499d0.c`
///
/// # Arguments
/// * `out` - destination for three words (`x`, `y`, `z`).
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`.
/// * `mode` - selection index `0..7`; other values do nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words and may call `0x80749C00`, `0x80749C50`,
/// [`fn_80749d00`], [`fn_80749de0`] or [`fn_80749e90`].
///
/// # Safety
/// `out..out+12` must be writable; the player list must be readable.
///
/// # Confidence
/// high - the switch, the clipping and the literal offsets are explicit; mode
/// `7` calls the untranslated `0x80749C50` by address, which is exactly what
/// the export shows.
pub unsafe fn fn_807499d0(out: usize, actor: usize, mode: u32) {
    let count = platform::read_i32(actor + 0x3D4);
    let mode = if count < 2 { 0 } else { mode };

    match mode {
        0 => platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(actor + 0x3DC))),
        1 => platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(actor + 0x3E0))),
        2 => {
            let mut index = count - 2;
            if index < 0 {
                index = 0;
            }
            let slot = (actor as i32 + index * 4 + 0x3DC) as usize;
            platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(slot)));
        }
        3 => {
            let mut index = count - 1;
            if index < 0 {
                index = 0;
            }
            let slot = (actor as i32 + index * 4 + 0x3DC) as usize;
            platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(slot)));
        }
        4 => {
            let index = platform::in_frame(crate::platform::rel(0x8074_9D00u32), || fn_80749d00(actor));
            let slot = (actor as i32 + index * 4 + 0x3DC) as usize;
            platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(slot)));
        }
        5 => {
            let index = platform::in_frame(crate::platform::rel(0x8074_9DE0u32), || fn_80749de0(actor));
            let slot = (actor as i32 + index * 4 + 0x3DC) as usize;
            platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(slot)));
        }
        6 => {
            let index = platform::in_frame(crate::platform::rel(0x8074_9E90u32), || fn_80749e90(actor));
            let slot = (actor as i32 + index * 4 + 0x3DC) as usize;
            platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(out, actor as u32, platform::read_u32(slot)));
        }
        7 => {
            // unknown: 0x80749C50 blends the first two entries; it has no
            // body because its first `0x80749C00` call loses both arguments.
            abi_call4!(
                crate::platform::rel(0x8074_9C50),
                out,
                actor,
                platform::read_u32(actor + 0x3DC),
                platform::read_u32(actor + 0x3E0)
            );
        }
        _ => {}
    }

    platform::write_f32(
        out + 4,
        platform::read_f32(out + 4) + platform::read_f32(crate::platform::rel(0x807C_E580)),
    );
}

/// Returns the list index whose player is closest to one camera axis.
///
/// The axis is chosen by the word at `+0x400`: `1` compares the players' `y`
/// (`+0xB0`) with the second probe, anything else compares `x` (`+0xAC`) with
/// the first. Both probes are `0x800B30C0`/`0x800B30E0`. The initial best
/// distance is the float at `0x807CE58C`, so a list with no closer entry
/// returns `-1`.
///
/// # Original
/// - Ghidra: `FUN_80749d00` at `0x80749D00` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749d00_FUN_80749d00.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The closest list index, or `-1` when every distance is larger than the
/// initial bound.
///
/// # Side effects
/// Calls `0x800B30C0`, `0x800B30E0` and one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// medium - the loop, the axis branch and the `ABS` comparisons are literal;
/// the two probes' float results are modelled with [`call_f32_0`].
pub unsafe fn fn_80749d00(actor: usize) -> i32 {
    let camera_x = call_f32_0(0x800B_30C0);
    let camera_y = call_f32_0(0x800B_30E0);
    let mut best = platform::read_f32(crate::platform::rel(0x807C_E58C)) as f64;
    let mut best_index = -1i32;

    for index in 0..platform::read_i32(actor + 0x3D4) {
        let player = abi_call1!(
            0x8005_F900,
            platform::read_u32(actor + index as usize * 4 + 0x3DC)
        ) as usize;
        let axis = if platform::read_i32(actor + 0x400) == 1 {
            platform::read_f32(player + 0xB0) - camera_y
        } else {
            platform::read_f32(player + 0xAC) - camera_x
        };
        if (axis.abs() as f64) < best {
            best_index = index;
            best = axis.abs() as f64;
        }
    }

    best_index
}

/// Returns the list index whose player is highest on the selected axis.
///
/// The axis branch is the same as [`fn_80749d00`]; the body keeps the largest
/// coordinate, starting from the float at `0x807CE590`.
///
/// # Original
/// - Ghidra: `FUN_80749de0` at `0x80749DE0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749de0_FUN_80749de0.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The index of the largest coordinate, or `-1` when no entry exceeds the
/// initial bound.
///
/// # Side effects
/// Calls one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// high - the maximum loop and both constants are literal.
pub unsafe fn fn_80749de0(actor: usize) -> i32 {
    let mut best = platform::read_f32(crate::platform::rel(0x807C_E590)) as f64;
    let mut best_index = -1i32;

    for index in 0..platform::read_i32(actor + 0x3D4) {
        let player = abi_call1!(
            0x8005_F900,
            platform::read_u32(actor + index as usize * 4 + 0x3DC)
        ) as usize;
        let axis = if platform::read_i32(actor + 0x400) == 1 {
            platform::read_f32(player + 0xB0)
        } else {
            platform::read_f32(player + 0xAC)
        };
        if best < axis as f64 {
            best_index = index;
            best = axis as f64;
        }
    }

    best_index
}

/// Returns the list index whose player is lowest on the selected axis.
///
/// The axis branch is the same as [`fn_80749d00`]; the body keeps the
/// smallest coordinate, starting from the float at `0x807CE58C`.
///
/// # Original
/// - Ghidra: `FUN_80749e90` at `0x80749E90` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749e90_FUN_80749e90.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The index of the smallest coordinate, or `-1` when no entry is below the
/// initial bound.
///
/// # Side effects
/// Calls one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// high - the minimum loop and both constants are literal.
pub unsafe fn fn_80749e90(actor: usize) -> i32 {
    let mut best = platform::read_f32(crate::platform::rel(0x807C_E58C)) as f64;
    let mut best_index = -1i32;

    for index in 0..platform::read_i32(actor + 0x3D4) {
        let player = abi_call1!(
            0x8005_F900,
            platform::read_u32(actor + index as usize * 4 + 0x3DC)
        ) as usize;
        let axis = if platform::read_i32(actor + 0x400) == 1 {
            platform::read_f32(player + 0xB0)
        } else {
            platform::read_f32(player + 0xAC)
        };
        if (axis as f64) < best {
            best_index = index;
            best = axis as f64;
        }
    }

    best_index
}

/// Builds and publishes the four-entry per-player height ranking.
///
/// Every slot starts at the `-500000.0` "absent" sentinel; live slots whose
/// active-player mask bit is set read the player's `+0xAC` or `+0xB0` lane
/// depending on the mode word at `+0x400`. A descending selection sort over the
/// four pairs then publishes the ids at `+0x3DC..+0x3E8`.
///
/// # Original
/// - Ghidra: `FUN_80749750` at `0x80749750` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749750_FUN_80749750.c`
///
/// # Arguments
/// * `this` - actor: mode `+0x400`, published ids `+0x3DC..+0x3E8`.
///
/// # Returns
/// Nothing (the count is left in `r3` but not consumed).
///
/// # Side effects
/// Calls `0x8005F900` four times and writes the four id words.
///
/// # Safety
/// `this` must be a live actor and `[0x8005F900]`'s player slots valid.
///
/// # Confidence
/// high - both loops are fixed-bound, the sentinel and the mask are literal, and
/// every stack array is fully written before the sort reads it.
pub unsafe fn fn_80749750(this: usize) -> u32 {
    let sentinel = platform::read_f32(crate::platform::rel(0x807C_E53C)); // -500000.0
    let mut values = [sentinel; 4];
    let mut ids = [0u32; 4];
    let mode = platform::read_i32(this + 0x400);
    // observed: `r31` counts the active players and is `mr r3,r31` at the
    // exit; the caller (0x80749F60) stores it at `+0x3D4`.
    let mut count = 0u32;
    let mut slot = 0usize;
    while slot < 4 {
        let player = abi_call1!(0x8005_F900, slot) as usize;
        values[slot] = sentinel;
        ids[slot] = slot as u32;
        if player != 0 && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << slot)) != 0 {
            count += 1;
            values[slot] = if mode == 1 {
                platform::read_f32(player + 0xAC)
            } else {
                platform::read_f32(player + 0xB0)
            };
        }
        slot += 1;
    }

    let mut first = 0usize;
    while first < 3 {
        let mut second = first + 1;
        while second < 4 {
            if values[first] < values[second] {
                values.swap(first, second);
                ids.swap(first, second);
            }
            second += 1;
        }
        first += 1;
    }

    platform::write_u32(this + 0x3DC, ids[0]);
    platform::write_u32(this + 0x3E0, ids[1]);
    platform::write_u32(this + 0x3E4, ids[2]);
    platform::write_u32(this + 0x3E8, ids[3]);
    count
}

/// Calls the `r12`-descriptor dispatcher at `0x802DCC24`.
///
/// The caller builds the descriptor as
/// `0x807CE508 + *(param_2 + 0x400) * 12`; the dispatcher reads that descriptor
/// from `r12` and indexes its two-level table with `r4 + descriptor[0]`.
///
/// # Original
/// - Ghidra: `FUN_80749310` at `0x80749310` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749310_FUN_80749310.c`
///
/// # Arguments
/// * `param_1` - forwarded in `r3` to the selected slot.
/// * `param_2` - object whose `+0x400` word selects the 12-byte descriptor.
/// * `param_3` - the caller's `r5`, passed through to the selected slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The indirect dispatcher call.
///
/// # Safety
/// `param_2 + 0x400` must be a valid index into `0x807CE508`, and the selected
/// slot must accept `param_1`.
///
/// # Confidence
/// high - Rust cannot load `r12`, so the dispatcher's own steps are done here:
/// `r4 += descriptor[0]`; a negative `descriptor[4]` means `descriptor[8]` is the
/// function, else `*(*(r4 + descriptor[8]) + descriptor[4])`. The `bctr` leaves
/// `r3`, the adjusted `r4`, the caller's `r5` (both targets `0x80749350` and
/// `0x80749430` read it) and `r6` (the table base) set.
pub unsafe fn fn_80749310(param_1: u32, param_2: u32, param_3: u32) {
    // observed: `lis r6,0x807d` / `addi r6,r6,-6904`, `lwz r0,0x400(r4)`,
    // `mulli r0,r0,12`, `add r12,r6,r0`, `bl 0x802DCC24`.
    let table = crate::platform::rel(0x807C_E508u32);
    let desc = table.wrapping_add(platform::read_u32(param_2 as usize + 0x400).wrapping_mul(12)) as usize;
    let delta = platform::read_u32(desc);
    let index = platform::read_i32(desc + 4);
    let mut target = platform::read_u32(desc + 8);
    let object = param_2.wrapping_add(delta);
    if index >= 0 {
        let vtable = platform::read_u32(object.wrapping_add(target) as usize);
        target = platform::read_u32(vtable.wrapping_add(index as u32) as usize);
    }
    platform::call4(target as usize, param_1, object, param_3, table);
}

/// Builds the 12-byte record for this object and submits it to `0x80064610`.
///
/// Fills a 20-byte scratch block with `0x80749310(block, this, param)` (which
/// selects a 12-byte table entry via `this[+0x400]`), then calls
/// `0x80064610(0x118, (this[+4] >> 12) & 0x30, block, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_807492b0` at `0x8074_92B0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807492b0_FUN_807492b0.c`
///
/// # Arguments
/// * `this` - object; selector word `+0x400`, flags word `+4`.
/// * `param` - forwarded to `0x80749310` unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uses a 20-byte stack block, writes it through `0x80749310`, and calls
/// `0x80064610` with the derived flags.
///
/// # Safety
/// `this` must be live and its `+0x400` selector must index the
/// `0x807DE508` table.
///
/// # Confidence
/// high - `rlwinm r4,r0,20,26,27` folds to `(x >> 12) & 0x30`; the `0x118` id and
/// the zero arguments are literal.
pub unsafe fn fn_807492b0(this: usize, param: u32) {
    // observed: Ghidra sizes the block as 20 bytes (`auStack_18[20]`).
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(
        crate::platform::rel(0x8074_9310),
        record.as_mut_ptr() as u32,
        this as u32,
        param,
    );
    let flags = (platform::read_u32(this + 4) >> 12) & 0x30;
    abi_call5!(
        0x8006_4610,
        0x118u32,
        flags,
        record.as_mut_ptr() as u32,
        0u32,
        0u32,
    );
}

/// Blends two player positions between the two ids and stores the result.
///
/// Samples the world position of both player indices through [`fn_80749c00`]
/// and writes `(1.0 - t) * first + t * second` for x and y with `t = 0.5`
/// (`0x807CE584`/`0x807CE588`), plus the actor's `+0xB4` height for z.
///
/// # Original
/// - Ghidra: `FUN_80749c50` at `0x80749C50` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749c50_FUN_80749c50.c`
///
/// # Arguments
/// * `out` - destination for three `f32`.
/// * `actor` - actor passed as the dead second argument of `0x80749C00`; its
///   `+0xB4` word becomes the z coordinate.
/// * `first_index` - player index of the first sample (the C's `param_3`).
/// * `second_index` - player index of the second sample (`param_4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 12 bytes at `out`; calls [`fn_80749c00`] twice.
///
/// # Safety
/// `out..out+12` must be writable and both indices must resolve to players.
///
/// # Confidence
/// high - Ghidra prints only one argument for each `0x80749C00` call, but the
/// raw words show `r4` still holding `param_2` and `r5` holding `param_3` /
/// `param_4`; the multiply/add order is the `fmuls` chain at `0x80749CA0`.
pub unsafe fn fn_80749c50(out: usize, actor: usize, first_index: u32, second_index: u32) {
    let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(first.as_mut_ptr() as usize, actor as u32, first_index));
    let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::in_frame(crate::platform::rel(0x8074_9C00u32), || fn_80749c00(second.as_mut_ptr() as usize, actor as u32, second_index));

    let low = platform::read_f32(crate::platform::rel(0x807C_E584));
    let high = platform::read_f32(crate::platform::rel(0x807C_E588));
    let span = high - low;

    platform::write_f32(
        out,
        span * f32::from_bits(first[0]) + low * f32::from_bits(second[0]),
    );
    platform::write_f32(
        out + 4,
        span * f32::from_bits(first[1]) + low * f32::from_bits(second[1]),
    );
    platform::write_f32(out + 8, platform::read_f32(actor + 0xB4));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074a2d0` at `0x8074A2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a2d0_FUN_8074a2d0.c`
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
/// - Ghidra: `FUN_8074a2d0` at `0x8074A2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a2d0_FUN_8074a2d0.c`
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
pub unsafe fn fn_8074a2d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074a300` at `0x8074A300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a300_FUN_8074a300.c`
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
/// - Ghidra: `FUN_8074a300` at `0x8074A300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a300_FUN_8074a300.c`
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
pub unsafe fn fn_8074a300(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
