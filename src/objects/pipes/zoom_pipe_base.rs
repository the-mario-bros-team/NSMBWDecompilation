//! `daZoomPipeBase_c`: 2 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;
use crate::game::layouts::{DaZoomPipeBase};


// ---------------------------------------------------------------------------
// 0x80063F80 - unpack the packed key word into the ping-pong fields
// ---------------------------------------------------------------------------

/// Unpacks the four nibbles and the two-bit selector packed into the word at
/// `+0x04` and primes the key fields of the actor.
///
/// The word is read once and used as four independent small integers:
///
/// | field | expression | stored at |
/// |---|---|---|
/// | `bits >> 8 & 0xF` | `0.5 * n + 0.5` (step) | `+0x5D4` |
/// | `bits & 0xF` | `16 * n + 16` | `+0x5D0` |
/// | `bits >> 4 & 0xF` | `16 * n + 16` | `+0x5CC` and `+0x5D8` |
/// | `bits >> 16 & 3` | the raw value | second `f32` argument |
///
/// `+0x5D0` is also the first `f32` argument of [`hash_efa42_b69_2145_e248`].
///
/// # Original
/// - Ghidra: `FUN_80063F80` at `0x80063F80` (176 bytes)
/// - Symbol: `daZoomPipeBase_c::init( unsigned int )`
/// - Evidence: `work/ghidra/main-gb/export/80063f80_FUN_80063f80.c`
///
/// # Arguments
/// - `this`: actor object. `+0x04` is the packed word; `+0x5CC`, `+0x5D0`,
///   `+0x5D4` and `+0x5D8` are the endpoints, the step and the current
///   endpoint of the key animation.
/// - `index`: forwarded unchanged as `0x80045A10`'s record selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `stfs` stores and one `0x80045A10(step-value, bits >> 16 & 3, this,
/// index, 1, 0, 0)` call.
///
/// # Safety
/// `this` must be a live actor with the `+0x5CC..+0x5D8` float block, and the
/// `0x802EE948` record table behind `0x80045A10` must be readable for
/// `index * 12 + 10` bytes.
///
/// # Confidence
/// high - every `rlwinm`, the `lis 0x4330`/`lfd` integer-to-single conversion
/// pair, both `lfs` scales and all four stores are literal. The two scales are
/// `0.5f` at `0x8042BAF8` and `16.0f` at `0x8042BAFC`; the `lfd` operand is the
/// `0x4330000000000000` (`2^52` + n) conversion constant at `0x8042BB00`, so
/// the `(double)` explicit in the export is only the compiler's
/// `int -> float` idiom and the arithmetic is single precision. Prologue
/// 32 bytes, `blr` at `0x8006402C` (real body 172 bytes; 176 in
/// `functions.tsv` with the pad).
pub unsafe fn init_80063f80(this: usize, index: u32) {
    // observed 0x80063F98: `lwz r5,4(r3)` - one read of the packed word.
    let bits = crate::game::layouts::FBase::at(this as usize).params();
    let half = read_f32(F32_HALF_8042BAF8_B);
    let sixteen = read_f32(F32_SIXTEEN_8042BAFC_B);

    // 0x80063F98..0x80063FD4: `rlwinm` extracts 8/0/4/16 and each is widened
    // with the `lis 0x4330` + `lfd` pair before the single-precision maths.
    let step = (((bits >> 8) & 0xF) as f32) * half + half;
    let high = ((bits & 0xF) as f32) * sixteen + sixteen;
    let low = (((bits >> 4) & 0xF) as f32) * sixteen + sixteen;
    let selector = (((bits >> 16) & 3) as f32) as f64;

    DaZoomPipeBase::at(this).set_unk_5d4(step);
    DaZoomPipeBase::at(this).set_unk_5d0(high);
    DaZoomPipeBase::at(this).set_unk_5cc(low);
    DaZoomPipeBase::at(this).set_unk_5d8(low);

    // observed 0x8006401C: `r5 = 1`, `r6 = 0`, `r7 = 0`, `r3 = this`,
    // `r4 = index`; `f1` carries the `+0x5D0` value, `f2` the two-bit field.
    crate::platform::in_frame(0x8004_5A10, || hash_efa42_b69_2145_e248(high as f64, selector, this, index, 1, 0, 0));
}

// ---------------------------------------------------------------------------
// 0x80064030 - advance the ping-pong key by one step
// ---------------------------------------------------------------------------

/// Advances the key value at `+0x5C8` by one step and flips the endpoint when
/// the step reaches it.
///
/// The instruction stream merges the two `fcmpo` results with different
/// `cror` forms:
///
/// ```text
/// r3 = 0x80064F50(this, 0);            if (r3 != 0) return 1;
/// value = (target > current) ? target - step : target + step;
/// if (value >= current) {
///     idx = (+0x5DC + 1) & 1;  +0x5DC = idx;
///     +0x5D8 = word at (this + idx*4 + 0x5CC);   value = current;
/// }
/// 0x80045D00(value, this);  return 0x80045B10(this);
/// ```
///
/// The first site is `fc001040` `fcmpo cr0,f0,f2` (`f0` = `+0x5C8` target,
/// `f2` = `+0x5D8` current) + `4c401382` `cror 2,0,2` (`CR0[EQ] := LT | EQ`,
/// i.e. `target <= current`) + `4082003c` `bc 4,2`, whose target is the
/// `fadds` arm: the `fsubs` arm therefore runs only when `target > current`
/// (the `bne` is taken for a strictly greater target and for an unordered
/// one). The second site is `fc011040` `fcmpo cr0,f1,f2` (the candidate
/// value against the current endpoint) + `4c411382` `cror 2,1,2`
/// (`CR0[EQ] := GT | EQ`, i.e. `value >= current`) + `bc 4,2`, which skips
/// the endpoint block when `value < current`. Ghidra prints the first test
/// with the operands swapped (`current < target`), which is the same
/// predicate.
///
/// # Original
/// - Ghidra: `FUN_80064030` at `0x80064030` (212 bytes)
/// - Symbol: `daZoomPipeBase_c::execute( void )`
/// - Evidence: `work/ghidra/main-gb/export/80064030_FUN_80064030.c`
///
/// # Arguments
/// - `this`: actor object. `+0x5C8` target, `+0x5CC`/`+0x5D0` endpoints,
///   `+0x5D4` step, `+0x5D8` current endpoint, `+0x5DC` endpoint index.
///
/// # Returns
/// `1` when `0x80064F50(this, 0)` is non-zero, otherwise the `u32` returned by
/// `0x80045B10(this)` (which is always `1` in its own export).
///
/// # Side effects
/// One or two endpoint stores, then `0x80045D00(value, this)` (writes `+0x5C8`
/// and drives the `+0x4E4` track) and `0x80045B10(this)`.
///
/// # Safety
/// `this` must be a live actor with the `+0x5C8..+0x5DC` block; the track at
/// `+0x4E4` must be initialised.
///
/// # Confidence
/// high - the probe, the two `fadds`/`fsubs` candidates, the byte increment
/// with its `& 1`, the masked `lfsx`-style endpoint read and the two tail calls
/// are literal. The only judgement is the `fcmpo`/`cror` polarity, which the
/// raw encodings settle. Prologue 16 bytes, `blr` at `0x80064100` (real body
/// 208 bytes; 212 in `functions.tsv` with the pad).
pub unsafe fn execute_80064030(this: usize) -> u32 {
    if platform::call2(FN_80064F50_B, this as u32, 0) != 0 {
        return 1;
    }

    let target = DaZoomPipeBase::at(this).unk_5c8();
    let step = DaZoomPipeBase::at(this).unk_5d4();
    let current = DaZoomPipeBase::at(this).unk_5d8();

    // Two paths, each with its own overshoot test (0x80064068 and 0x800640b0):
    // * target <= current: value = target + step, flip when `value >= current`
    //   (`cror 2,1,2`);
    // * target > current: value = target - step, flip when `value <= current`
    //   (`cror 2,0,2`).
    // `bc 4,2` is `bne` (BO=4 = branch when the bit is clear), so it jumps to
    // the tail (`0x800640e0`) when the overshoot test is false.
    let (mut value, flip) = if target <= current {
        let next = target + step;
        (next, next >= current)
    } else {
        let next = target - step;
        (next, next <= current)
    };

    if flip {
        let next = DaZoomPipeBase::at(this).unk_5dc().wrapping_add(1) & 1;
        DaZoomPipeBase::at(this).set_unk_5dc(next);
        let endpoint = platform::read_u32(this + next as usize * 4 + 0x5CC);
        DaZoomPipeBase::at(this).set_unk_5d8(f32::from_bits(endpoint));
        value = current;
    }

    calc_down_length(value as f64, this);
    crate::platform::in_frame(0x8004_5B10, || execute_80045b10(this))
}
