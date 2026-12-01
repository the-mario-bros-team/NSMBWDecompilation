//! `daBossKoopaJrDemo_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Gathers the active players into the four slots and sorts them by `x`.
///
/// # Original
/// - Ghidra: `FUN_80662d30` at `0x80662D30` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662d30_FUN_80662d30.c`
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`) that
///   closed the body. It is the ordinary register-restore stub, not a GQR
///   bracket; the prologue `_savegpr_27` (`0x802DCD74`) was already unmodelled
///   and `r3` is the incoming `actor`.
///
/// # Arguments
/// * `actor` - live `0x490`-byte placement actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four actor pointers at `+0x408..+0x414` (zero for slots whose
/// mask bit is clear) and bubble-sorts them by the `x` coordinate at `+0xAC`
/// from largest to smallest.
///
/// # Safety
/// The main.dol player table and the four player actors must be live.
///
/// # Confidence
/// medium - the mask test, the four stores, the comparison and the swap are
/// literal; `0x8005F900` is the player fetch already modelled by
/// [`player_actor`].
pub unsafe fn fn_80662d30(actor: usize) {
    let mut packed = 0usize;
    for slot in 0..4usize {
        if fn_80663180(actor, slot as u32) == 0 {
            platform::write_u32(actor + 0x408 + slot * 4, 0);
        } else {
            let player = platform::call1(0x8005_F900, slot as u32) as usize;
            platform::write_u32(actor + 0x408 + packed * 4, player as u32);
            packed += 1;
        }
    }

    // observed: six comparisons in a bubble sort; the swap keeps the larger
    // `+0xAC` first, so the slots end up in descending x order.
    for start in 0..3usize {
        let mut cursor = actor + start * 4;
        for _ in 0..(3 - start) {
            let next = platform::read_u32(cursor + 0x40C) as usize;
            let current = platform::read_u32(cursor + 0x408) as usize;
            if next != 0
                && current != 0
                && platform::read_f32(next + 0xAC) < platform::read_f32(current + 0xAC)
            {
                platform::write_u32(cursor + 0x408, next as u32);
                platform::write_u32(cursor + 0x40C, current as u32);
            }
            cursor += 4;
        }
    }
}

/// Tests whether the chosen actor is close to the placement actor on `x`.
///
/// # Original
/// - Ghidra: `FUN_80663000` at `0x80663000` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663000_FUN_80663000.c`
///
/// # Arguments
/// * `actor` - placement actor; `+0x3EC` caches the approach coordinate and
///   `+0x470` holds the chosen actor.
///
/// # Returns
/// `true` when the absolute difference is below the threshold at `0x807C8BC4`.
///
/// # Safety
/// The chosen actor at `+0x470` must be live.
///
/// # Confidence
/// high - the subtraction, the compiler's `fabs` idiom and one comparison are
/// all literal.
pub unsafe fn fn_80663000(actor: usize) -> bool {
    let chosen = platform::read_u32(actor + 0x470) as usize;
    let delta = platform::read_f32(actor + 0x3EC) - platform::read_f32(chosen + 0xAC);
    // observed: `if (fVar1 <= 0.0) fVar1 = -fVar1;` is the fabs idiom.
    let distance = if delta <= platform::read_f32(crate::platform::rel(0x807C_8BEC)) {
        -delta
    } else {
        delta
    };
    distance < platform::read_f32(crate::platform::rel(0x807C_8BC4))
}

/// Reports whether a player slot is enabled in the global player mask.
///
/// # Original
/// - Ghidra: `FUN_80663180` at `0x80663180` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663180_FUN_80663180.c`
///
/// # Arguments
/// * `_actor` - unused by the C; the mask is global.
/// * `slot` - player index, `0..3` at every observed call site.
///
/// # Returns
/// `1` when bit `slot` of `0x80429CA8` is set, `0` otherwise. The C reaches
/// this by arithmetically shifting a negated masked word by 31.
///
/// # Safety
/// None; the global is always readable.
///
/// # Confidence
/// high - the shift/negate pair is the standard "nonzero to 1" idiom and the
/// mask global is explicit.
pub unsafe fn fn_80663180(_actor: usize, slot: u32) -> u32 {
    let mask = platform::read_u32(0x8042_9CA8);
    let bit = 1u32 << (slot & 0x1F);
    ((mask & bit) != 0) as u32
}

/// Decides whether the placement actor may start its selection sequence.
///
/// # Original
/// - Ghidra: `FUN_80663210` at `0x80663210` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663210_FUN_80663210.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when the current character is unavailable or the debug bit `0x10`
/// is set; `false` when a live character exists and the bit is clear.
///
/// # Side effects
/// Calls the player query `0x800FBFB0` and the character test `0x800FAE40`.
///
/// # Safety
/// The main.dol player manager at `0x8042A1C8` must be initialised.
///
/// # Confidence
/// medium - the three-way guard is literal; the meaning of the character code
/// `0x25` and of the flag word `0x80429F80` is `// inferred:`.
pub unsafe fn fn_80663210() -> bool {
    let manager = platform::read_u32(0x8042_A1C8) as usize;
    let character = platform::read_u8(manager + 0x120C);
    if call0_ret(0x800F_BFB0) != 0
        && abi_call2!(0x800F_AE40, character as u32, 0x25) == 0
        && (platform::read_u32(0x8042_9F80) & 0x10) == 0
    {
        return false;
    }
    true
}

/// Returns the pending flag word when a global handle is still null.
///
/// # Original
/// - Ghidra: `FUN_80663290` at `0x80663290` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663290_FUN_80663290.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x8042A180` while `0x80315B98` is zero, otherwise `0`.
///
/// # Safety
/// Both globals must be readable.
///
/// # Confidence
/// medium - `countLeadingZeros(v) >> 5 & 1` is exactly "`v == 0`"; the roles of
/// the two globals are `// unknown:`.
pub unsafe fn fn_80663290() -> u32 {
    // observed: countLeadingZeros(0) is 32, so the shifted mask is 1 only for
    // a zero value.
    if platform::read_u32(0x8031_5B98) == 0 {
        platform::read_u32(0x8042_A180)
    } else {
        0
    }
}

/// Republishes each player slot's approach coordinate as a 32-unit spread.
///
/// # Original
/// - Ghidra: `FUN_80662f40` at `0x80662F40` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662f40_FUN_80662f40.c`
///
/// # Arguments
/// * `this` - placement actor; per-slot approach coordinates `+0x3EC + 4i` and
///   per-slot actor pointers `+0x408 + 4k`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x80052080(actor, &spread, 2.0)` publishes, one per enabled slot.
///
/// # Safety
/// `this` must be live, `[0x80429CA0]` must hold the player count, and every
/// non-null `+0x408` entry must be a live object.
///
/// # Confidence
/// high - the loop bound of four, the signed `i < count` guard, the reversed
/// `+0x408` index (`count - (i + 1)`) and the `32.0`/`2.0` constants are
/// literal. The export's opening `0x43300000`/`xoris` block and the
/// `0x802DCD74`/`0x802DCDC0` calls are the `_savegpr`/`_restgpr` frame around a
/// removed unreachable block, not arithmetic.
pub unsafe fn fn_80662f40(this: usize) {
    let count = platform::read_u32(0x8042_9CA0);
    let lift = platform::read_f32(crate::platform::rel(0x807C_8C08)); // 32.0

    let mut slot = 0usize;
    while slot < 4 {
        if (slot as i32) < count as i32 {
            let value = crate::platform::GuestLocal::new( lift + platform::read_f32(this + 0x3EC + slot * 4));
            let index = count.wrapping_sub(slot as u32 + 1).wrapping_mul(4) as usize;
            let entry = platform::read_u32(this + 0x408 + index);

            // observed: 0x80052080(actor, &spread, &2.0) publishes one ordered
            // entry; its contract is not visible in this REL.
            abi_call3!(
                0x8005_2080,
                entry,
                (value.as_ptr() as *const f32) as u32,
                crate::platform::rel(0x807C_8BD8u32)
            );
        }
        slot += 1;
    }
}

/// Rebuilds the four-entry player distance ladder under the actor.
///
/// The step is `(16.0 * 6.0) / (1 + count)` and entry `i` is
/// `+0x3E8 - step * i`, pushed to the player slot `+0x408[count - i - 1]`
/// through `0x80052080` with the `2.4` constant. Slots past the live count
/// reuse `+0x3E4`, and `+0x470` remembers the last player's word.
///
/// # Original
/// - Ghidra: `FUN_80662e10` at `0x80662E10` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80662e10_FUN_80662e10.c`
///
/// # Arguments
/// * `this` - live ladder object; span `+0x3E8`, floor `+0x3E4`, four levels
///   `+0x3EC`, four player words `+0x408`, latch `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four levels and `+0x470`, and calls `0x80052080` per live slot.
///
/// # Safety
/// `this` must be live; the four `+0x408` words must be players or null.
///
/// # Confidence
/// high - `count` is the main.dol word `0x80429CA0`, `0x807C8BE4`/`8B84`/`8BF0`
/// are `16.0`/`6.0`/`1.0`, and `0x807C8B88` is `2.4`. The prologue's
/// `_savegpr` at `0x802DCD6C` is the compiler helper named in the brief, so the
/// missing `this` argument comes back from `r3`.
pub unsafe fn fn_80662e10(this: usize) {
    let count = platform::read_i32(0x8042_9CA0);
    let step = (platform::read_f32(crate::platform::rel(0x807C_8BE4)) * platform::read_f32(crate::platform::rel(0x807C_8B84)))
        / (platform::read_f32(crate::platform::rel(0x807C_8BF0)) + count as f32);

    for index in 0..4i32 {
        if index < count {
            let level = crate::game::layouts::DaBossKoopaJrDemo::at(this as usize).unk_3e8() - step * index as f32;
            platform::write_f32(this + 0x3EC + index as usize * 4, level);
            let slot = this + 0x408 + ((count - (index + 1)) as u32).wrapping_mul(4) as usize;
            let player = platform::read_u32(slot) as usize;
            abi_call3!(
                0x8005_2080,
                player,
                this + 0x3EC + index as usize * 4,
                crate::platform::rel(0x807C_8B88u32)
            );
        } else {
            platform::write_f32(
                this + 0x3EC + index as usize * 4,
                crate::game::layouts::DaBossKoopaJrDemo::at(this as usize).unk_3e4(),
            );
        }
    }

    let last = this + 0x408 + ((count - 1) as u32).wrapping_mul(4) as usize;
    crate::game::layouts::DaBossKoopaJrDemo::at(this as usize).set_unk_470(platform::read_u32(last));
}

/// Scores each player's x offset against the ladder and reports the verdict.
///
/// For every live player slot it takes the level `+0x3EC` minus the player's
/// `+0xAC`, folds the delta to its absolute value, scales it by `2.4 / 64.0`,
/// clamps it up to `1.0`, and hands it to `0x80052080` alongside the level.
/// The routine returns `1` only when every published value stayed `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80663050` at `0x80663050` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80663050_FUN_80663050.c`
///
/// # Arguments
/// * `this` - live ladder object; levels `+0x3EC`, player words `+0x408`.
///
/// # Returns
/// `1` when no published ratio differed from `1.0`, `0` otherwise. The export
/// prints `void`; the raw `mr r3,r28` before `_restgpr` at `0x80663140` carries
/// the `r28` verdict out.
///
/// # Side effects
/// Calls `0x80052080` once per live slot, which may rewrite the ratio.
///
/// # Safety
/// `this` must be live and the four `+0x408` words must be players or null.
///
/// # Confidence
/// high - `0x807C8B88`/`8B90`/`8BC4`/`8BEC` are `2.4`/`1.0`/`64.0`/`0.0`, the
/// `fcmpo`/`fneg` absolute-value fold and the post-call re-read of the stack
/// ratio are literal, and the loop bound is the same `0x80429CA0` count as
/// [`fn_80662e10`].
pub unsafe fn fn_80663050(this: usize) -> u32 {
    let count = platform::read_i32(0x8042_9CA0);
    let mut result = 1u32;

    for index in 0..4i32 {
        if index < count {
            let level = this + 0x3EC + index as usize * 4;
            let slot = this + 0x408 + ((count - (index + 1)) as u32).wrapping_mul(4) as usize;
            let player = platform::read_u32(slot) as usize;

            let mut value = crate::platform::GuestLocal::new( platform::read_f32(level) - platform::read_f32(player + 0xAC));
            if *value <= 0.0 {
                *value = -*value;
            }
            *value = platform::read_f32(crate::platform::rel(0x807C_8B88)) * (*value / platform::read_f32(crate::platform::rel(0x807C_8BC4)));
            if *value < platform::read_f32(crate::platform::rel(0x807C_8B90)) {
                *value = platform::read_f32(crate::platform::rel(0x807C_8B90));
            }

            abi_call3!(
                0x8005_2080,
                player,
                level,
                (value.as_mut_ptr() as *mut f32) as u32
            );
            if *value != platform::read_f32(crate::platform::rel(0x807C_8B90)) {
                result = 0;
            }
        }
    }

    result
}
