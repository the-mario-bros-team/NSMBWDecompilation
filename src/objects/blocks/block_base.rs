//! `daEnBlockMain_c`: 34 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// Notifies the manager that a child record was added.
///
/// Two paths, selected by the child's state byte `+0x38C`:
///
/// - **State `3`.** Entered only while `0x800979B0` answers `0` and the
///   manager is neither started (`+0x689 == 0`) nor gated (`+0x67F != 0`).
///   The digit comes from the manager's virtual slot `+0x6C`, is written to
///   `+0x38D`, and the child's `+0x120` flag word is armed with bit `2`
///   (`| 4`) exactly once: the child counter `+0x134` is incremented, clamped
///   to `8`, and the new value plus the digit are handed to `0x8009F770` with
///   the child's animation record at `+0x510`. Then `+0x366` is set, the
///   `+0xAC`/`+0xD0` sums of both objects go to `0x80064A30` and its answer is
///   stored at `+0x458`. A child whose id (`+8`) is `0x3C` and whose animation
///   (`+0xDCA`) is `0xE`, `0xB` or `1` also sets the manager byte `+0x667`.
/// - **State `0x19B`.** For a non-started, non-gated manager: write the digit
///   of the manager's slot `+0x6C` to `+0x38D` and set `+0x366`. No counter
///   and no sort key.
///
/// # Original
/// - Ghidra: `FUN_80020910` at `0x80020910` (396 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020910_FUN_80020910.c`
///
/// # Arguments
/// - `this`: manager object (flags `+0x667`/`+0x67F`/`+0x689`, position
///   `+0xAC`/`+0xD0`, vtable at `+0x60`).
/// - `child`: added record (state `+0x38C`, digit `+0x38D`, flags `+0x120`,
///   counter `+0x134`, id `+8`, animation `+0xDCA`, `+0x366`, sort key
///   `+0x458`, slot player record at `+0x510`, vtable at `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to six child fields and one manager byte, invokes the `+0x6C`
/// virtual slot of both objects (the child's twice), and calls `0x8009F770`
/// and `0x80064A30`.
///
/// # Safety
/// Both objects must be live, both `+0x60` vtables must expose `+0x6C`, and
/// `child + 0x510` must be a record accepted by `0x8009F770`.
///
/// # Confidence
/// high - every guard, offset, clamp and store is literal in the raw words; the
/// only interpretation is the role of the two records, which follows
/// [`fn_80020bf0`] and the wave-101 panel bodies.
pub unsafe fn fn_80020910(this: usize, child: usize) {
    if platform::read_u8(child + 0x38C) == 3 {
        let idle = platform::call1(FN_800979B0, p32(child)) == 0;
        let not_started = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() == 0;
        let gated = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_67f() != 0;
        if idle && not_started && gated {
            let digit_slot = vtable_method(this, 0x60, 0x6C);
            let digit = platform::read_u8(platform::call1(digit_slot, p32(this)) as usize);
            platform::write_u8(child + 0x38D, digit);

            let flags = platform::read_u32(child + 0x120);
            if flags & 4 == 0 {
                platform::write_u32(child + 0x120, flags | 4);
                let next = platform::read_u32(child + 0x134).wrapping_add(1);
                platform::write_u32(child + 0x134, next);
                if next > 7 {
                    platform::write_u32(child + 0x134, 8);
                }
                let index = platform::read_u32(child + 0x134);
                let slot = vtable_method(child, 0x60, 0x6C);
                let played = platform::read_u8(platform::call1(slot, p32(child)) as usize);
                platform::call4(
                    FN_8009F770,
                    p32(child + 0x510),
                    p32(child),
                    index,
                    played as u32,
                );
            }

            platform::write_u8(child + 0x366, 1);
            // observed: the original promotes the two `fadds` sums to `double`
            // for the call; the integer argument registers are unused.
            let key = call_2f_2u(
                FN_80064A30,
                platform::read_f32(child + 0xAC) + platform::read_f32(child + 0xD0),
                crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
                0,
                0,
            );
            platform::write_u8(child + 0x458, key as u8);

            if platform::read_u16(child + 8) == 0x3C {
                let animation = platform::read_u16(child + 0xDCA);
                if animation == 0xE || animation == 0xB || animation == 1 {
                    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_667(1);
                }
            }
        }
    } else if platform::read_u16(child + 8) == 0x19B
        && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() == 0
        && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_67f() != 0
    {
        let slot = vtable_method(this, 0x60, 0x6C);
        let digit = platform::read_u8(platform::call1(slot, p32(this)) as usize);
        platform::write_u8(child + 0x38D, digit);
        platform::write_u8(child + 0x366, 1);
    }
}

/// Maps one controller input bit onto the manager's button state.
///
/// The body only runs for children whose `+0x38C` byte is `1` or `2`. The
/// manager's input word `+0x60C` is tested for bit `3` (`0x8`) and bit `5`
/// (`0x20`); if neither is set the call answers `0`.
///
/// - Bit `3` also stores `1` at `+0x64C`.
/// - A set count word `+0x660` together with the started byte `+0x689 == 1`
///   raises bit `1` of the manager mask `+0x68A`.
/// - The current digit comes from the child's virtual slot `+0x6C`. A digit of
///   `-1` (`0xFF`) returns the manager unchanged.
/// - Otherwise the digit is re-resolved through the child's virtual slot
///   `+0xE0` and, when that answers non-zero, through `0x8005F900(digit)` and
///   `0x8013AAA0()`; the last of those answers replaces the digit with the
///   current controller object's own slot `+0x6C` byte.
/// - The final digit is stored in the per-digit record `this + 0x66C + digit`,
///   `+0x680` is set to `1`, and `+0x38D` receives the digit.
///
/// # Original
/// - Ghidra: `FUN_80020aa0` at `0x80020AA0` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020aa0_FUN_80020aa0.c`
///
/// # Arguments
/// - `this`: manager object (input `+0x60C`, `+0x64C`, count `+0x660`,
///   started `+0x689`, mask `+0x68A`, digits `+0x66C`, button `+0x680`,
///   digit byte `+0x38D`).
/// - `child`: controller record (state `+0x38C`, vtable at `+0x60`).
///
/// # Returns
/// `this` when the input bit was consumed, `0` when the child state or the
/// input word does not match.
///
/// # Side effects
/// Stores into the manager and its per-digit record; up to four indirect
/// calls, one of them through the current controller object.
///
/// # Safety
/// `child + 0x60` must be a live vtable with slots `+0x6C` and `+0xE0`, and the
/// resolved `+0x66C + digit` address must be writable.
///
/// # Confidence
/// high - the two input bits, the digit fallback chain and every store are
/// literal; only the field roles are named.
pub unsafe fn fn_80020aa0(this: usize, child: usize) -> usize {
    let state = platform::read_u8(child + 0x38C);
    if state != 1 && state != 2 {
        return 0;
    }

    let input = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_60c();
    let primary = input & 8 != 0;
    let secondary = input & 0x20 != 0;
    if !primary && !secondary {
        return 0;
    }

    if primary {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_64c(1);
    }
    if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_660() != 0 && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() == 1 {
        let mask = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68a();
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68a(mask | 2);
    }

    let slot = vtable_method(child, 0x60, 0x6C);
    let mut digit = platform::read_u8(platform::call1(slot, p32(child)) as usize) as i8;
    if digit == -1 {
        return this;
    }

    if child != 0 {
        let owner_slot = vtable_method(child, 0x60, 0xE0);
        if platform::call1(owner_slot, p32(child)) != 0 {
            // observed: the digit is sign-extended into `r3` (`extsb`).
            let player = platform::call1(FN_8005F900, digit as i32 as u32);
            if player != 0 {
                // observed: the player is still in r3 for 0x8013AAA0.
                let controller = platform::call1(FN_8013AAA0, player) as usize;
                if controller != 0 {
                    let controller_slot = vtable_method(controller, 0x60, 0x6C);
                    digit =
                        platform::read_u8(platform::call1(controller_slot, p32(controller)) as usize)
                            as i8;
                }
            }
        }
    }

    // observed: `add` with the sign-extended digit, then the fixup stores.
    let record = this.wrapping_add(0x66C).wrapping_add(digit as i32 as isize as usize);
    platform::write_u8(record, digit as u8);
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_680(1);
    crate::game::layouts::DActor::at(this as usize).set_owner_player((digit as u8) as i8);
    this
}

/// Controller-side button gate, ending in the shared child notification.
///
/// For children whose `+0x38C` byte is `1` or `2`:
///
/// - While the manager has not started (`+0x689 == 0`) and the count word
///   `+0x660` is set, `0x80056CF0(child, 0x1C)` is asked first and
///   `0x80056CF0(child, 0x1F)` only if the first answered `0`; a hit raises bit
///   `0` of the mask `+0x68A`.
/// - The current digit (child's slot `+0x6C`) is written to
///   `this + 0x668 + digit` and `this + 0x685 + digit` is set to `1`, unless
///   the digit is `-1`.
/// - The idle flag is `child[+0x1090] == 0 || child[+0x1090] == 3`. Input
///   `0x1F` sets `+0x680 = 2` unconditionally; afterwards the "held" branch
///   uses `0x1E` when `+0x68B == 1` and the child is not idle, and `0x1C`
///   otherwise, again setting `+0x680 = 2` on a hit.
///
/// The body always finishes with a tail call to [`fn_80020910`].
///
/// # Original
/// - Ghidra: `FUN_80020bf0` at `0x80020BF0` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020bf0_FUN_80020bf0.c`
///
/// # Arguments
/// - `this`: manager object (`+0x660`, `+0x668`, `+0x680`, `+0x685`, `+0x689`,
///   `+0x68A`, `+0x68B`).
/// - `child`: controller record (state `+0x38C`, `+0x1090`, vtable `+0x60`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two or three input tests, two stores per digit record, and the
/// [`fn_80020910`] call which writes the child and the manager.
///
/// # Safety
/// `child + 0x60` must expose slot `+0x6C`; the `+0x668`/`+0x685` records must
/// be writable for any digit the child reports.
///
/// # Confidence
/// high - the input ids, the branch order and the tail call are literal.
pub unsafe fn fn_80020bf0(this: usize, child: usize) {
    let state = platform::read_u8(child + 0x38C);
    if (state == 1 || state == 2) && child != 0 {
        if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() == 0 && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_660() != 0 {
            let pressed = if platform::call2(FN_80056CF0, p32(child), 0x1C) != 0 {
                true
            } else {
                platform::call2(FN_80056CF0, p32(child), 0x1F) != 0
            };
            if pressed {
                let mask = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68a();
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68a(mask | 1);
            }
        }

        let slot = vtable_method(child, 0x60, 0x6C);
        let digit = platform::read_u8(platform::call1(slot, p32(child)) as usize) as i8;
        if digit != -1 {
            // observed: one signed index shared by the two record fields.
            let record = this.wrapping_add(digit as i32 as isize as usize);
            platform::write_u8(record + 0x668, digit as u8);
            platform::write_u8(record + 0x685, 1);
        }

        let mode = platform::read_u32(child + 0x1090);
        let idle = mode == 0 || mode == 3;

        if platform::call2(FN_80056CF0, p32(child), 0x1F) != 0 {
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_680(2);
        }

        if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68b() != 1 || idle {
            if platform::call2(FN_80056CF0, p32(child), 0x1C) != 0 {
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_680(2);
            }
        } else if platform::call2(FN_80056CF0, p32(child), 0x1E) != 0 {
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_680(2);
        }
    }

    crate::platform::in_frame(0x8002_0910, || fn_80020910(this, child));
}

/// Sets the manager's notification gate when [`fn_80020aa0`] succeeds.
///
/// The two operand registers of this body are forwarded unchanged to
/// `0x80020AA0`, which is why Ghidra types the callee's arguments as absent:
/// the wrapper only tests the returned object and stores `1` at `+0x67F`.
///
/// # Original
/// - Ghidra: `FUN_80020e70` at `0x80020E70` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020e70_FUN_80020e70.c`
///
/// # Arguments
/// - `this`: manager object; forwarded to [`fn_80020aa0`].
/// - `child`: controller record; forwarded to [`fn_80020aa0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One indirect call and, on success, the store `this[+0x67F] = 1`.
///
/// # Safety
/// The pair must satisfy [`fn_80020aa0`]'s requirements.
///
/// # Confidence
/// high - the call, the null test and the store are literal; the pass-through
/// argument pair is proven by [`fn_80020bf0`], which reads the same two
/// objects' fields.
pub unsafe fn fn_80020e70(this: usize, child: usize) {
    let manager = platform::call2(FN_80020AA0, p32(this), p32(child)) as usize;
    if manager != 0 {
        platform::write_u8(manager + 0x67F, 1);
    }
}

/// Second copy of [`fn_80020e70`].
///
/// Byte-identical to `0x80020E70`: forward the two operands to `0x80020AA0`
/// and set `+0x67F = 1` on a non-null answer.
///
/// # Original
/// - Ghidra: `FUN_80020ea0` at `0x80020EA0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020ea0_FUN_80020ea0.c`
///
/// # Arguments
/// - `this`: manager object; forwarded to [`fn_80020aa0`].
/// - `child`: controller record; forwarded to [`fn_80020aa0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One indirect call and, on success, the store `this[+0x67F] = 1`.
///
/// # Safety
/// The pair must satisfy [`fn_80020aa0`]'s requirements.
///
/// # Confidence
/// high - byte-identical to [`fn_80020e70`]; both bodies are listed as separate
/// vtable entries by `crate::game::enemies`.
pub unsafe fn fn_80020ea0(this: usize, child: usize) {
    let manager = platform::call2(FN_80020AA0, p32(this), p32(child)) as usize;
    if manager != 0 {
        platform::write_u8(manager + 0x67F, 1);
    }
}

/// Hands one child's current digit to the active manager group.
///
/// The child's virtual slot `+0x6C` (vtable at `child + 0x60`) answers the
/// current digit byte. When that byte is not `0xFF`, it is stored into
/// `this + 0x670 + digit` and mirrored at `this + 0x674`. The button state
/// `+0x680` is forced to `3` first, and the caller's mode byte is written to
/// `+0x68D`.
///
/// # Original
/// - Ghidra: `FUN_80020ed0` at `0x80020ED0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020ed0_FUN_80020ed0.c`
///
/// # Arguments
/// - `this`: manager object (digit group `+0x670`, mirror `+0x674`, button
///   state `+0x680`, mode `+0x68D`).
/// - `child`: record whose `+0x60` vtable exposes the digit at `+0x6C`.
/// - `mode`: value copied to `+0x68D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x680 = 3`, one digit slot, `+0x674` and `+0x68D`.
///
/// # Safety
/// `child + 0x60` must be a live vtable; `this` must be writable through
/// `+0x68D` and the selected digit slot.
///
/// # Confidence
/// high - the virtual chain, the `0xFF` sentinel test and all three stores are
/// literal in the raw words and the export.
pub unsafe fn fn_80020ed0(this: usize, child: usize, mode: u8) {
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_680(3);

    let digit_slot = vtable_method(child, 0x60, 0x6C);
    let digit = platform::read_u8(platform::call1(digit_slot, p32(child)) as usize);
    if digit != 0xFF {
        platform::write_u8(this + 0x670 + digit as usize, digit);
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_674(digit);
    }

    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68d(mode);
}

/// Consumes a state-`3` child when the owner test accepts it.
///
/// Two guards are required: the child's state byte `+0x38C` equals `3`, and
/// bit `0` of the child's word `+0x4FC` is set. The child's owner object at
/// `+0x394` then answers through virtual slot `+0x28`; the returned object's
/// virtual slot `+0x14` is called with the descriptor `0x80353A64`. A non-zero
/// answer forwards to [`fn_80020ed0`].
///
/// # Original
/// - Ghidra: `FUN_80020f40` at `0x80020F40` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020f40_FUN_80020f40.c`
///
/// # Arguments
/// - `this`: manager object, forwarded to [`fn_80020ed0`].
/// - `child`: candidate record (state `+0x38C`, flags `+0x4FC`, owner
///   `+0x394`).
/// - `mode`: value forwarded to [`fn_80020ed0`].
///
/// # Returns
/// `1` when the child was consumed, `0` otherwise.
///
/// # Side effects
/// Two virtual calls; [`fn_80020ed0`] runs only on success.
///
/// # Safety
/// The `+0x394` owner chain must expose live vtables; `this` and `child` must
/// be readable/writable as used.
///
/// # Confidence
/// medium - the guards and both virtual offsets are literal, but the owner
/// object type and the `0x80353A64` descriptor are not identified.
pub unsafe fn fn_80020f40(this: usize, child: usize, mode: u8) -> u32 {
    if platform::read_u8(child + 0x38C) != 3 {
        return 0;
    }
    if (platform::read_u32(child + 0x4FC) & 1) == 0 {
        return 0;
    }

    let owner_slot = vtable_method(child + 0x394, 0, 0x28);
    let owner = platform::call1(owner_slot, p32(child + 0x394)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    if platform::call2(test_slot, p32(owner), p32(DAT_80353A64)) != 0 {
        crate::platform::in_frame(0x8002_0ED0, || fn_80020ed0(this, child, mode));
        return 1;
    }

    0
}

/// Latches the manager's button/flag markers from the input word.
///
/// Bit `1` of `+0x60C` sets the pending marker `+0x67D = 1` and stores `flag`
/// at `+0x67E`. Otherwise, when any of bits `3`/`5` (`0x28`) is set, the
/// general marker `+0x67F = 1` is set. A null `this` returns immediately.
///
/// # Original
/// - Ghidra: `FUN_80021100` at `0x80021100` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021100_FUN_80021100.c`
///
/// # Arguments
/// - `this`: manager object, or `0` to do nothing.
/// - `_arg2`: unused; the original overwrites `r4` with the `+0x60C` load.
/// - `flag`: byte stored at `+0x67E` on the bit-`1` path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x67D`/`+0x67E` or `+0x67F`.
///
/// # Safety
/// A non-null `this` must be writable through `+0x67F`.
///
/// # Confidence
/// high - the null test, the two bit masks and the three stores are literal.
pub unsafe fn fn_80021100(this: usize, _arg2: u32, flag: u8) {
    if this == 0 {
        return;
    }

    let input = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_60c();
    if (input & 2) != 0 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_67d(1);
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_67e(flag);
        return;
    }
    if (input & 0x28) == 0 {
        return;
    }
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_67f(1);
}

/// Selects the active manager digit group and returns its mode.
///
/// Three groups are read left to right, each with the same `0xFF` sentinel
/// rule, and the selected byte is mirrored to `+0x694` (and, for two groups,
/// to `+0x284`):
///
/// - **Pending/primary (`+0x67F != 0` or `+0x64C != 0`).** Copies
///   `+0x66C..+0x66F` to `+0x694`/`+0x284`, sets `+0x68D = 2`, and answers
///   `1`, or `3` when `+0x64C` is non-zero.
/// - **Button state `2`.** Copies `+0x668..+0x66B` to `+0x694` only, sets
///   `+0x68D = 3`, and answers `2`.
/// - **Button state `3`.** Copies `+0x670..+0x673` to `+0x694`/`+0x284`, sets
///   `+0x68D = 2`, and answers `1`, or `3` when `+0x64C` is non-zero.
///
/// # Original
/// - Ghidra: `FUN_800212c0` at `0x800212C0` (424 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800212c0_FUN_800212c0.c`
///
/// # Arguments
/// - `this`: manager object (groups `+0x668`/`+0x66C`/`+0x670`, markers
///   `+0x64C`/`+0x67F`, button state `+0x680`, outputs `+0x68D`/`+0x694`,
///   mirror `+0x284`).
///
/// # Returns
/// `0` when no group was selected, `1`/`3` for the first and third groups, or
/// `2` for the button-state-`2` group.
///
/// # Side effects
/// Writes the selected digit, its mirror and the mode byte.
///
/// # Safety
/// `this` must be readable and writable through `+0x694`.
///
/// # Confidence
/// high - the three groups, their sentinel tests, the mode rule and every
/// store order are literal; only the mode meanings are unnamed.
pub unsafe fn fn_800212c0(this: usize) -> u32 {
    let mut mode: u32 = 0;

    if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_67f() != 0 || crate::game::layouts::DaEnBlockMain::at(this as usize).unk_64c() != 0 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(0);
        for offset in [0x66Cusize, 0x66D, 0x66E, 0x66F] {
            let digit = platform::read_u8(this + offset);
            if digit != 0xFF {
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(digit);
                platform::write_u8(this + 0x284, digit);
            }
        }
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68d(2);
        mode = 1;
        if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_64c() != 0 {
            mode = 3;
        }
    }

    let button = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_680();
    if button == 2 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(0);
        for offset in [0x668usize, 0x669, 0x66A, 0x66B] {
            let digit = platform::read_u8(this + offset);
            if digit != 0xFF {
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(digit);
            }
        }
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68d(3);
        mode = 2;
    } else if button == 3 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(0);
        mode = 1;
        if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_64c() != 0 {
            mode = 3;
        }
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_68d(2);
        for offset in [0x670usize, 0x671, 0x672, 0x673] {
            let digit = platform::read_u8(this + offset);
            if digit != 0xFF {
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_694(digit);
                platform::write_u8(this + 0x284, digit);
            }
        }
    }

    mode
}

/// Scans the four pending slots once per frame.
///
/// The scan only runs while the frame/time float at `SDA2_BASE - 0x7DEC` is
/// strictly below `this + 0xEC` and `+0x689` is not `1`. For each of the four
/// slots, a clear done flag (`this + i + 0x675 == 0`) and a slot byte
/// (`this + i + 0x668`) other than `0xFF` invoke [`fn_80021470`] with that
/// slot byte.
///
/// # Original
/// - Ghidra: `FUN_800214f0` at `0x800214F0` (136 bytes)
/// - Extent: `0x800214F0..0x80021578` (136 bytes), closing `blr` at `0x80021574`.
/// - Evidence: `work/ghidra/main-gb/export/800214f0_FUN_800214f0.c`
///
/// # Arguments
/// - `this`: manager object (deadline `+0xEC`, gate `+0x689`, flags `+0x675`,
///   pending slots `+0x668`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four [`fn_80021470`] calls.
///
/// # Safety
/// Same requirements as [`fn_80021470`].
///
/// # Confidence
/// high - the strict float gate, the `1` sentinel and the four-iteration loop
/// are literal; the original passes the slot byte (not the loop index) in `r4`.
pub unsafe fn fn_800214f0(this: usize) {
    if read_f32(SDA2_BASE - 0x7DEC) < crate::game::layouts::DBaseActor::at(this as usize).speed().y()
        && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() != 1
    {
        for index in 0..4usize {
            if platform::read_u8(this + index + 0x675) == 0 {
                let player = platform::read_u8(this + index + 0x668);
                if player != 0xFF {
                    crate::platform::in_frame(0x8002_1470, || fn_80021470(this, player));
                }
            }
        }
    }
}

/// Scans the four pending slots through [`fn_80021580`].
///
/// Same guards, slot tests and loop as [`fn_800214f0`]; only the position
/// callee differs.
///
/// # Original
/// - Ghidra: `FUN_80021600` at `0x80021600` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021600_FUN_80021600.c`
///
/// # Arguments
/// Same as [`fn_800214f0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four [`fn_80021580`] calls.
///
/// # Safety
/// Same as [`fn_80021580`].
///
/// # Confidence
/// high - the body is the same as [`fn_800214f0`] with the alternate callee.
pub unsafe fn fn_80021600(this: usize) {
    if read_f32(SDA2_BASE - 0x7DEC) < crate::game::layouts::DBaseActor::at(this as usize).speed().y()
        && crate::game::layouts::DaEnBlockMain::at(this as usize).unk_689() != 1
    {
        for index in 0..4usize {
            if platform::read_u8(this + index + 0x675) == 0 {
                let player = platform::read_u8(this + index + 0x668);
                if player != 0xFF {
                    crate::platform::in_frame(0x8002_1580, || fn_80021580(this, player));
                }
            }
        }
    }
}

/// Installs the five-word physics descriptor at `+0x524`.
///
/// The descriptor is `{ 0x80020001, 0xFFFF9000, 0x00007000, 0x00010000 }` at
/// `+0x524..+0x530`. The body then tail-calls `0x8006D090` with
/// `(this + 0x1EC, this, 0, this + 0x524, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80021740` at `0x80021740` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021740_FUN_80021740.c`
///
/// # Arguments
/// - `this`: object whose `+0x1EC` physics block receives the descriptor.
///
/// # Returns
/// Nothing; the final `b` is a tail call.
///
/// # Side effects
/// Writes four words at `+0x524..+0x530` and runs `0x8006D090`.
///
/// # Safety
/// `+0x1EC` must be a physics block accepted by `0x8006D090` and `this` must
/// be writable through `+0x530`.
///
/// # Confidence
/// high - the four constants, the argument order and the tail branch are
/// literal.
pub unsafe fn fn_80021740(this: usize) {
    platform::write_u32(this + 0x524, 0x8002_0001);
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_528(0xFFFF_9000);
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_52c(0x0000_7000);
    crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_530(0x0001_0000);
    platform::call5(
        FN_8006D090,
        p32(this + 0x1EC),
        p32(this),
        0,
        p32(this + 0x524),
        0,
    );
}

/// Post-step validator: enables the `+0x1F8` contact flag when present.
///
/// A zero word at `+0x1F8` answers `0` without calling anything. Otherwise the
/// `+0x1EC` physics block is passed to `0x8006EF40` with mask `0`, and its
/// answer is returned.
///
/// # Original
/// - Ghidra: `FUN_80021780` at `0x80021780` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021780_FUN_80021780.c`
///
/// # Arguments
/// - `this`: actor object (flag word `+0x1F8`, physics block `+0x1EC`).
///
/// # Returns
/// `0` when `+0x1F8` is zero, otherwise the answer of `0x8006EF40`.
///
/// # Side effects
/// `0x8006EF40` mutates the physics block.
///
/// # Safety
/// A non-zero `+0x1F8` requires a live `+0x1EC` physics block.
///
/// # Confidence
/// high - the guard, the two operands and the tail return are literal.
pub unsafe fn fn_80021780(this: usize) -> u32 {
    if crate::game::layouts::DActor::at(this as usize).bc().unk_c() == 0 {
        return 0;
    }
    platform::call2(FN_8006EF40, p32(this + 0x1EC), 0)
}
/// `0x8016C890`: spawns a named effect `(name, 0, vector, 0, 0)`.

/// Emits the small burst of one defeated map enemy at a slot-dependent offset.
///
/// The body builds two vectors around the scene position `+0xAC`/`+0xB0`/
/// `+0xB4`. The spawn vector is `{+0xAC, +0xB0 + TABLE_BURST_SPAWN_LIFT[b],
/// F32_SDA2_BURST_SPAWN_Z}` and goes to `0x8016C890` with the name
/// `"Wm_en_burst_s"`; the record vector is `{+0xAC, +0xB0 +
/// TABLE_BURST_RECORD_LIFT[b], z}` and is projected by `0x8006A4B0`, played by
/// `0x80198C30` (id `0x296`) and used as the position of effect `0x1F1` with the
/// flag word `0x10000000` and the scene's `+0x38F` selector. `z` is
/// `F32_SDA2_BURST_Z`, or `F32_SDA2_BURST_Z_ALT` when `+0x690 == 2` or `+0x38F`
/// is non-zero.
///
/// # Original
/// - Ghidra: `FUN_800217f0` at `0x800217F0` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800217f0_FUN_800217f0.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`, the slot byte at
///   `+0x68D`, the mode at `+0x690` and the selector byte at `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8016C890` spawn, one `0x8006A4B0` projection, one `0x80198C30` sound
/// and one `0x80064610` effect trigger.
///
/// # Safety
/// `this` must be readable/writable at the listed offsets and the effect
/// manager at `SDA_BASE - 0x5920` must be initialised.
///
/// # Confidence
/// medium - every load, store, immediate and table index is literal; the two
/// lift tables and the three `z` constants are read from the shipped `.sdata2`
/// (`24/-8/16/-16`, `1500/-2500/5500/0`, `1500/-2500/5500`) but their meaning is
/// unknown.
pub unsafe fn fn_800217f0(this: usize) {
    // observed: `b = (+0x68D - 2) & 0xFF`, sign-extended; a negative value is
    // replaced by `1`, and `b * 4` indexes both lift tables.
    let mut bias = crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68d().wrapping_sub(2) as i8;
    if bias < 0 {
        bias = 1;
    }
    let row = bias as usize;

    // observed: the third component is chosen before the vectors are built.
    let z = if (crate::game::layouts::DaEnBlockMain::at(this as usize).unk_690() as i32) == 2 || crate::game::layouts::DActor::at(this as usize).layer() != 0 {
        platform::read_f32(F32_SDA2_BURST_Z_ALT)
    } else {
        platform::read_f32(F32_SDA2_BURST_Z)
    };

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    // observed: the spawn vector is a fresh read of `+0xAC`/`+0xB0`, so it does
    // not see the record vector's lift.
    let mut spawn = crate::platform::GuestLocal::new([
        x,
        y + platform::read_f32(TABLE_BURST_SPAWN_LIFT + row * 4),
        platform::read_f32(F32_SDA2_BURST_SPAWN_Z),
    ]);
    let spawn_ptr = spawn.as_mut_ptr() as usize;
    platform::call5(
        FN_8016C890,
        p32(S_WM_EN_BURST_S),
        0,
        p32(spawn_ptr),
        0,
        0,
    );

    // observed: the position is `r1 + 0x1C`; 0x80064610 keeps its address in
    // a global (`0x80429D98`), so it must be the same slot.
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        x,
        y + platform::read_f32(TABLE_BURST_RECORD_LIFT + row * 4),
        z,
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    let record_ptr = record.as_mut_ptr() as usize;
    platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
    platform::call4(
        FN_80198C30,
        platform::read_u32(SDA_BASE - 0x5920),
        0x296,
        p32(record_ptr),
        0,
    );
    // observed: the effect trigger receives the un-projected vector, not the
    // eight-byte record.
    platform::call5(
        FN_80064610,
        0x1F1,
        0x1000_0000,
        p32(position_ptr),
        0,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
}

/// Emits effect `0x237` for one slot with a byte-packed argument pair.
///
/// The position is `{+0xAC, +0xB0, +0xB4}`, lifted by `F32_SDA2_MODE_LIFT`
/// when the second argument is `2`. The third component becomes
/// `F32_SDA2_TRIGGER_Z` when the first argument is `0`, and `+0xB4 -
/// F32_SDA2_TRIGGER_DELTA` otherwise. The packed argument is
/// `((first & 0xFF) << 8) | ((second & 0xFF) << 4)`.
///
/// # Original
/// - Ghidra: `FUN_80021a20` at `0x80021A20` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021a20_FUN_80021a20.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4` and `+0x38F`.
/// - `first`: outer index of the packed argument, kept in bits 8..15.
/// - `second`: inner index of the packed argument, kept in bits 4..11.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80064610` effect trigger.
///
/// # Safety
/// `this` must be readable at the listed offsets.
///
/// # Confidence
/// high - the six field reads, the two `rlwinm` byte extracts and the two
/// conditional third components are literal, and the call passes the scene's
/// `+0x38F` byte as the selector.
pub unsafe fn fn_80021a20(this: usize, first: u32, second: u32) {
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    if second == 2 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    if first == 0 {
        position[2] = platform::read_f32(F32_SDA2_TRIGGER_Z);
    } else {
        position[2] -= platform::read_f32(F32_SDA2_TRIGGER_DELTA);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call5(
        FN_80064610,
        0x237,
        ((first & 0xFF) << 8) | ((second & 0xFF) << 4),
        p32(position_ptr),
        0,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    );
}

/// Reports whether the id of slot `slot` is still owned by a live player.
///
/// The wanted id is `TABLE_SLOT_IDS[slot & 0xFFFF]`. Every index `0..3` is
/// resolved through `0x8005FB70`; a non-null player is followed through
/// `0x80056E30` to its link record, and the word at `+0x24C` of that record is
/// compared against the wanted id.
///
/// # Original
/// - Ghidra: `FUN_80021ab0` at `0x80021AB0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021ab0_FUN_80021ab0.c`
///
/// # Arguments
/// - `this`: unused by the body; it survives because callers pass the scene
///   pointer in `r3`.
/// - `slot`: slot number `0..3`; only its low halfword is used.
///
/// # Returns
/// `true` when one live player still owns the id.
///
/// # Side effects
/// Up to four lookups and four link reads.
///
/// # Safety
/// The id table, the four-entry slot table and every resolved link must be
/// readable.
///
/// # Confidence
/// high - the `rlwinm` halfword mask, the four-iteration bound and the `+0x24C`
/// compare are literal; only the meaning of the id tables is inferred from the
/// neighbouring allocator.
pub unsafe fn fn_80021ab0(this: usize, slot: u32) -> bool {
    let _ = this;
    let wanted = platform::read_u32(TABLE_SLOT_IDS + (slot & 0xFFFF) as usize * 4);
    let mut index = 0usize;
    while index < 4 {
        let player = platform::call1(FN_8005FB70, index as u32) as usize;
        if player != 0 {
            let link = platform::call1(FN_80056E30, p32(player)) as usize;
            if wanted == platform::read_u32(link + 0x24C) {
                return true;
            }
        }
        index += 1;
    }
    false
}

/// Allocates the next free slot from the round-robin cursor at
/// `[SDA_BASE - 0x5938] + 0xBC8`.
///
/// The cursor starts at the stored halfword; up to four candidates
/// `cursor, cursor + 1, ...` (modulo `4`) are tested with [`fn_80021ab0`]. On
/// success the cursor is written back as the winning slot and then advanced to
/// `(slot + 1) & 3`, and the winning slot is returned.
///
/// # Original
/// - Ghidra: `FUN_80021b30` at `0x80021B30` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021b30_FUN_80021b30.c`
///
/// # Arguments
/// - `this`: scene pointer forwarded to [`fn_80021ab0`].
///
/// # Returns
/// The slot number `0..3`, or `0xFFFF` when all four slots are in use.
///
/// # Side effects
/// Up to two halfword writes to the cursor and up to four ownership probes.
///
/// # Safety
/// `SDA_BASE - 0x5938` must hold a live object with a readable `+0xBC8`
/// halfword.
///
/// # Confidence
/// high - the cursor read/write pair, the `& 3` wrap and the `0xFFFF` failure
/// value are literal. The two successive stores on the success path are
/// reproduced verbatim: the cursor is first set to the slot, then re-read and
/// advanced.
pub unsafe fn fn_80021b30(this: usize) -> u32 {
    let mut index = 0usize;
    let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
    let mut slot = platform::read_u16(owner + 0xBC8) as u32;
    loop {
        if !crate::platform::in_frame(0x8002_1AB0, || fn_80021ab0(this, slot)) {
            let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
            platform::write_u16(owner + 0xBC8, slot as u16);
            let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
            let advanced = (platform::read_u16(owner + 0xBC8) + 1) & 3;
            platform::write_u16(owner + 0xBC8, advanced);
            return slot;
        }
        index += 1;
        slot = (slot + 1) & 3;
        if index >= 4 {
            return 0xFFFF;
        }
    }
}

/// Emits effect `0x14A` for one freshly allocated slot.
///
/// The slot comes from [`fn_80021b30`]; the position is `{+0xAC, +0xB0,
/// +0xB4}` lifted by `F32_SDA2_MODE_LIFT` when the mode is `2`. The packed
/// argument is `(slot & 0xFFFF) | ((mode << 4) & 0x0FFFFFFF)`.
///
/// # Original
/// - Ghidra: `FUN_80021bd0` at `0x80021BD0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021bd0_FUN_80021bd0.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`.
/// - `mode`: effect variant, kept in bits 4..27 of the packed argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One slot allocation, one `0x8006A4B0` projection, one `0x80198C30` sound
/// (id `0x25C`) and one `0x80064610` effect trigger.
///
/// # Safety
/// Same as [`fn_80021b30`]; the effect manager must be initialised.
///
/// # Confidence
/// high - the call order, the projection operand and both `rlwinm` masks are
/// literal.
pub unsafe fn fn_80021bd0(this: usize, mode: u32) {
    let slot = crate::platform::in_frame(0x8002_1B30, || fn_80021b30(this));
    // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    if mode == 2 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    let record_ptr = record.as_mut_ptr() as usize;
    platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
    platform::call4(
        FN_80198C30,
        platform::read_u32(SDA_BASE - 0x5920),
        0x25C,
        p32(record_ptr),
        0,
    );
    platform::call5(
        FN_80064610,
        0x14A,
        (slot & 0xFFFF) | ((mode << 4) & 0x0FFF_FFFF),
        p32(position_ptr),
        0,
        0,
    );
}

/// Emits effect `0x14A` for `(last player index + 1 - live actors)` slots, then
/// for the remaining live actors with the `0x2000` bit set.
///
/// The first loop allocates a slot per iteration through [`fn_80021b30`] and
/// stops early (without emitting) when the allocator reports `0xFFFF`. The
/// second loop reuses the allocator cursor without probing it, walking the two
/// bit tables from the index after the first loop's last entry. The packed
/// argument is `TABLE_BURST_BIT_31[i] << 31 | (TABLE_BURST_BIT_28[i] << 28) |
/// slot | ((mode << 4) & 0x0FFFFFFF) | 0x01000000`, with `0x2000` added in the
/// second loop.
///
/// # Original
/// - Ghidra: `FUN_80021c80` at `0x80021C80` (544 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021c80_FUN_80021c80.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`.
/// - `mode`: effect variant, kept in bits 4..27 of the packed argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8005FB00` is called three times, `0x80022390` once, and one
/// `0x80064610` trigger plus one `0x80198C30` sound and one `0x8006A4B0`
/// projection are issued per emitted slot.
///
/// # Safety
/// Same as [`fn_80021bd0`]; the two bit tables must be readable past their
/// fourth entry because the second loop indexes them from the first loop's
/// last index.
///
/// # Confidence
/// medium - the loop bounds, the early exits and both packed words are literal,
/// and the `GQR0`/`ldexpf` block Ghidra prints in the prologue was checked
/// against the shipped words: it is the `stfd f31` / `psq_st f31` register save,
/// not arithmetic. The roles of the two bit tables are inferred.
pub unsafe fn fn_80021c80(this: usize, mode: u32) {
    let players = platform::call1(FN_80022390, p32(this)) as i32 + 1;
    let live_first = platform::call1(FN_8005FB00, 0) as i32;
    let missing = players - live_first;
    if missing <= 0 {
        return;
    }
    // observed: the count is recomputed instead of reusing `live_first`.
    let live = platform::call1(FN_8005FB00, 0) as i32;
    let lift = platform::read_f32(F32_SDA2_MODE_LIFT);
    let mut index = 0usize;
    let mut last = 0usize;
    let mut slot = 0u32;
    while (index as i32) < missing {
        slot = crate::platform::in_frame(0x8002_1B30, || fn_80021b30(this));
        if slot & 0xFFFF == 0xFFFF {
            return;
        }
        // observed: `r1 + 0x24`, whose address 0x80064610 keeps in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x24, [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        // observed: `bit 31 = TABLE_BURST_BIT_31[i]`, `bit 28 = remark column`.
        let packed = (platform::read_u32(TABLE_BURST_BIT_31 + index * 4) << 31)
            | ((platform::read_u32(TABLE_BURST_BIT_28 + index * 4) << 28) & 0xF000_0000)
            | (slot & 0xFFFF)
            | ((mode << 4) & 0x0FFF_FFFF)
            | 0x0100_0000;
        let mut record = crate::platform::GuestLocal::new([0u32; 2]);
        let record_ptr = record.as_mut_ptr() as usize;
        platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
        platform::call4(
            FN_80198C30,
            platform::read_u32(SDA_BASE - 0x5920),
            0x25C,
            p32(record_ptr),
            0,
        );
        platform::call5(FN_80064610, 0x14A, packed, p32(position_ptr), 0, 0);
        last = index;
        index += 1;
    }

    if platform::call1(FN_8005FB00, 0) == 0 {
        return;
    }
    if live <= 0 {
        return;
    }
    // observed: the second loop continues the bit tables at `last + 1` and the
    // slot cursor at the last allocated slot.
    let base = last + 1;
    let mut index = 0usize;
    while (index as i32) < live {
        slot = (slot + 1) & 3;
        // observed: `r1 + 0x18`, whose address 0x80064610 keeps in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x18, [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        let packed = (platform::read_u32(TABLE_BURST_BIT_31 + (base + index) * 4) << 31)
            | ((platform::read_u32(TABLE_BURST_BIT_28 + (base + index) * 4) << 28)
                & 0xF000_0000)
            | slot
            | ((mode << 4) & 0x0FFF_FFFF)
            | 0x0100_2000;
        let mut record = crate::platform::GuestLocal::new([0u32; 2]);
        let record_ptr = record.as_mut_ptr() as usize;
        platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
        platform::call4(
            FN_80198C30,
            platform::read_u32(SDA_BASE - 0x5920),
            0x25C,
            p32(record_ptr),
            0,
        );
        platform::call5(FN_80064610, 0x14A, packed, p32(position_ptr), 0, 0);
        index += 1;
    }
}

/// Emits effect `0x14A` for one freshly allocated slot with the `0x2000` bit.
///
/// Same shape as [`fn_80021bd0`] but the packed argument also carries `0x2000`:
/// `(slot & 0xFFFF) | ((mode << 4) & 0x0FFFFFFF) | 0x2000`.
///
/// # Original
/// - Ghidra: `FUN_80021ea0` at `0x80021EA0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021ea0_FUN_80021ea0.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`.
/// - `mode`: effect variant, kept in bits 4..27 of the packed argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One slot allocation, one `0x8006A4B0` projection, one `0x80198C30` sound
/// (id `0x25C`) and one `0x80064610` effect trigger.
///
/// # Safety
/// Same as [`fn_80021bd0`].
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_80021bd0`] with `ori r0,r0,0x2000`
/// inserted and the two `rlwinm` masks exchanged; the operand order is
/// unchanged.
pub unsafe fn fn_80021ea0(this: usize, mode: u32) {
    let slot = crate::platform::in_frame(0x8002_1B30, || fn_80021b30(this));
    // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    if mode == 2 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    let record_ptr = record.as_mut_ptr() as usize;
    platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
    platform::call4(
        FN_80198C30,
        platform::read_u32(SDA_BASE - 0x5920),
        0x25C,
        p32(record_ptr),
        0,
    );
    platform::call5(
        FN_80064610,
        0x14A,
        (slot & 0xFFFF) | ((mode << 4) & 0x0FFF_FFFF) | 0x2000,
        p32(position_ptr),
        0,
        0,
    );
}

/// Emits effect `0x14A` with the `0x2000` bit for every player index.
///
/// The slot cursor is allocated once through [`fn_80021b30`] and then advanced
/// with `& 3` before each of the `0x80022390() + 1` emissions; this loop never
/// probes the cursor, so it cannot fail. The packed argument is
/// `TABLE_BURST_BIT_31[i] << 31 | (TABLE_BURST_BIT_28[i] << 28) | slot |
/// ((mode << 4) & 0x0FFFFFFF) | 0x01002000`.
///
/// # Original
/// - Ghidra: `FUN_80021f50` at `0x80021F50` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021f50_FUN_80021f50.c`
///
/// # Arguments
/// - `this`: scene with the position at `+0xAC..+0xB4`.
/// - `mode`: effect variant, kept in bits 4..27 of the packed argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One slot allocation, then one `0x8006A4B0` projection, one `0x80198C30`
/// sound (id `0x25C`) and one `0x80064610` effect trigger per player index.
///
/// # Safety
/// Same as [`fn_80021bd0`].
///
/// # Confidence
/// medium - the loop bound, the pre-loop allocation and both packed words are
/// literal, and the `GQR0`/`ldexpf` prologue block was verified to be the
/// `stfd f31` / `psq_st f31` register save. The bit tables' roles are inferred.
pub unsafe fn fn_80021f50(this: usize, mode: u32) {
    let players = platform::call1(FN_80022390, p32(this)) as i32 + 1;
    let mut slot = crate::platform::in_frame(0x8002_1B30, || fn_80021b30(this));
    if players <= 0 {
        return;
    }
    let lift = platform::read_f32(F32_SDA2_MODE_LIFT);
    let mut index = 0usize;
    while (index as i32) < players {
        slot = (slot + 1) & 3;
        // observed: `r1 + 0x10`, whose address 0x80064610 keeps in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(0x10, [
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
        ]);
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        let packed = (platform::read_u32(TABLE_BURST_BIT_31 + index * 4) << 31)
            | ((platform::read_u32(TABLE_BURST_BIT_28 + index * 4) << 28) & 0xF000_0000)
            | slot
            | ((mode << 4) & 0x0FFF_FFFF)
            | 0x0100_2000;
        let mut record = crate::platform::GuestLocal::new([0u32; 2]);
        let record_ptr = record.as_mut_ptr() as usize;
        platform::call2(FN_8006A4B0, p32(record_ptr), p32(position_ptr));
        platform::call4(
            FN_80198C30,
            platform::read_u32(SDA_BASE - 0x5920),
            0x25C,
            p32(record_ptr),
            0,
        );
        platform::call5(FN_80064610, 0x14A, packed, p32(position_ptr), 0, 0);
        index += 1;
    }
}

/// Reports whether player `index` is in one of the "ready" states.
///
/// The player is resolved through `0x8005F900`; a null result is false. The
/// state byte is the sign-extended word at `+0x1090`, reduced to `u8`. The body
/// answers true for the values `4, 5, 6` and `1, 2`.
///
/// # Original
/// - Ghidra: `FUN_80022180` at `0x80022180` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022180_FUN_80022180.c`
///
/// # Arguments
/// - `this`: unused by the body; callers pass the scene pointer in `r3`.
/// - `index`: player index, truncated to a signed byte before the lookup.
///
/// # Returns
/// `true` for the five accepted state values.
///
/// # Side effects
/// One player lookup.
///
/// # Safety
/// The player table at `0x80354E10` and the resolved player must be readable.
///
/// # Confidence
/// high - both `rlwinm` byte masks, the two `cmpli` bounds and the `extsb` of
/// `+0x1090` are literal; the state names are unknown.
pub unsafe fn fn_80022180(this: usize, index: i8) -> bool {
    let _ = this;
    let player = platform::call1(FN_8005F900, index as i32 as u32) as usize;
    if player == 0 {
        return false;
    }
    let state = platform::read_i32(player + 0x1090) as i8 as u8;
    state.wrapping_sub(4) <= 2 || state.wrapping_sub(1) <= 1
}

/// Stores the mode word into the per-player slots at `+0x650`.
///
/// Four words `+0x650..+0x65C` are filled with `mode` when the mode is `1`,
/// `0x1B` or `7` (the body then returns), and with the literal `8` otherwise. A
/// single-player session overwrites `+0x650` with the mode and returns.
/// Otherwise every index `0..players` is tested with [`fn_80022180`]; a zero
/// mode becomes `9`, and the `+0x650` array is then either given the mode word
/// once (no ready player) or filled for the number of ready players.
///
/// # Original
/// - Ghidra: `FUN_800221e0` at `0x800221E0` (392 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800221e0_FUN_800221e0.c`
///
/// # Arguments
/// - `this`: scene whose `+0x650` array is written.
/// - `mode`: mode word, also used as the fill value after the zero-to-nine
///   replacement.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to `players` writes to the `+0x650` array, one `0x80022390` call and one
/// [`fn_80022180`] call per player index.
///
/// # Safety
/// `this` must be writable at `+0x650..+0x65C + players * 4`.
///
/// # Confidence
/// medium - every store and bound is literal, including the `8` default and the
/// `9` replacement; Ghidra prints the `8`-at-a-time fill loop as `memset`-like
/// unrolled stores, but the shipped words at `0x80022300..0x8002234C` are eight
/// `stw` per iteration plus a `bdnz` tail loop, which is a plain
/// `for k in 0..count` fill with stride `4` from `+0x650`.
pub unsafe fn fn_800221e0(this: usize, mode: i32) {
    let special = mode == 1 || mode == 0x1B || mode == 7;
    let default_word = if special { mode } else { 8 };
    let mut offset = 0usize;
    while offset < 4 {
        platform::write_i32(this + 0x650 + offset * 4, default_word);
        offset += 1;
    }
    if special {
        return;
    }

    let players = platform::call1(FN_80022390, p32(this)) as i32 + 1;
    if players == 1 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_650(mode);
        return;
    }

    let mut ready = 0usize;
    let mut index = 0i32;
    while index < players {
        if crate::platform::in_frame(0x8002_2180, || fn_80022180(this, index as i8)) {
            ready += 1;
        }
        index += 1;
    }

    // observed: the zero mode becomes `9` only after the ready-player scan.
    let mode = if mode == 0 { 9 } else { mode };
    if ready == 0 {
        crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_650(mode);
        return;
    }
    let mut written = 0usize;
    while written < ready {
        platform::write_i32(this + 0x650 + written * 4, mode);
        written += 1;
    }
}

/// Forwards to the owner filter only for sound kind `4`.
///
/// The body compares the kind word with `4`; for any other value it returns
/// zero without calling anything. For kind `4` it sign-extends the record's
/// `+0x0C` byte into `r4` (`extsb r4,r5` at `0x80022378`) and tail-branches to
/// `0x80022180`, so the result is that filter's result unchanged.
///
/// # Original
/// - Ghidra: `FUN_80022370` at `0x80022370` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022370_FUN_80022370.c`
///
/// # Arguments
/// * `this` - actor/scene passed through to `0x80022180`.
/// * `kind` - sound kind; only `4` is accepted.
/// * `owner` - signed player index from `info + 0x0C`.
///
/// # Returns
/// `0x80022180(this, owner)` for kind `4`, otherwise `0`.
///
/// # Side effects
/// Only those of `0x80022180` (read-only table walk).
///
/// # Safety
/// `this` must be a live actor object for kind `4`.
///
/// # Confidence
/// high - the single compare, the `extsb` and the tail branch are literal.
pub unsafe fn fn_80022370(this: usize, kind: i32, owner: u8) -> u32 {
    if kind == 4 {
        return platform::call2(W203_FN_80022180, p32(this), owner as i8 as u32);
    }
    0
}

/// Returns the highest active player index, never below zero.
///
/// `0x8005FEF0` counts the active slots of the player table; the original
/// substitutes `1` when that count is zero and then subtracts one, so the
/// result is `count - 1` clamped at `0`.
///
/// # Original
/// - Ghidra: `FUN_80022390` at `0x80022390` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022390_FUN_80022390.c`
///
/// # Arguments
/// None (the incoming `r3` is ignored by the body).
///
/// # Returns
/// `max(active_players, 1) - 1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player table read by `0x8005FEF0` must be initialised.
///
/// # Confidence
/// high - three instructions of arithmetic around one call.
pub unsafe fn fn_80022390() -> i32 {
    let mut count = call0_r(W203_FN_8005FEF0) as i32;
    if count == 0 {
        count = 1;
    }
    count - 1
}

/// Starts or stops the owner's sound loop and reports which happened.
///
/// The `player == 0` case gates on `0x80060AB0()`; every other index compares
/// the active player count with `0x80088270(*(r13 - 0x5868))` and treats
/// `engaged >= players` as the stop condition. On stop the body calls the
/// `0x80021EA0`/`0x80021F50` pair (owner 0 / non-zero) and returns `0`; on
/// start it calls `0x80021BD0`/`0x80021C80` and returns `1`. Both branches pass
/// the literal `2` in `r4`.
///
/// # Original
/// - Ghidra: `FUN_800223c0` at `0x800223C0` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800223c0_FUN_800223c0.c`
///
/// # Arguments
/// * `this` - actor whose sound loop is switched.
/// * `player` - owner index; `0` selects the single-player variants.
///
/// # Returns
/// `0` when the loop was stopped, `1` when it was started.
///
/// # Side effects
/// Calls one of four sound-loop helpers and reads the global player count.
///
/// # Safety
/// `this` must be a live actor and the player table initialised.
///
/// # Confidence
/// medium - the branch structure and the returned `0`/`1` are exact; the roles
/// of `0x80060AB0`/`0x80088270` (per-player predicates) are inferred from
/// their bodies, not from a symbol.
pub unsafe fn fn_800223c0(this: usize, player: u32) -> u32 {
    let mut stop = false;
    if player == 0 {
        if call0_r(W203_FN_80060AB0) == 0 {
            stop = true;
        }
    } else {
        let state = platform::read_u32(W203_PLAYER_STATE);
        let players = call0_r(W203_FN_8005FEF0) as i32;
        let engaged = platform::call1(W203_FN_80088270, state) as i32;
        if engaged >= players {
            stop = true;
        }
    }

    if stop {
        if player == 0 {
            platform::call2(W203_FN_80021EA0, p32(this), 2);
        } else {
            platform::call2(W203_FN_80021F50, p32(this), 2);
        }
        0
    } else {
        if player == 0 {
            platform::call2(W203_FN_80021BD0, p32(this), 2);
        } else {
            platform::call2(W203_FN_80021C80, p32(this), 2);
        }
        1
    }
}

/// Posts the sound event for one `(kind, owner)` pair at a record position.
///
/// Kinds `2` and `4` take the early path: with a valid owner the body resolves
/// the controller through `0x80069530`, copies the record's x/y through
/// `0x8006A4B0` and posts sound `0x237`. Every other kind first checks the
/// input gate: `gate == 0` or `0x80066570(*(r13 - 0x5940)) == 0` opens it,
/// otherwise sound `600` is posted and the body ends. Inside the open gate,
/// kind `0x15` posts sound `0x25A` when either the `forced` word is non-zero
/// or `0x80022180(this, owner)` accepts the owner, and sound `599` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80022490` at `0x80022490` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022490_FUN_80022490.c`
///
/// # Arguments
/// * `this` - actor passed to the owner filter.
/// * `info` - two-float position record (`x`, `y`).
/// * `kind` - sound kind (state id from the table at `0x802EE320`).
/// * `owner` - signed player index from `info + 0x0C`.
/// * `forced` - non-zero short-circuits the kind-`0x15` owner filter.
/// * `gate` - non-zero enables the `0x80066570` input check.
///
/// # Returns
/// Nothing; the caller ignores `r3`.
///
/// # Side effects
/// Posts one sound event through `0x80198C30` with the sound manager at
/// `0x80429D60`.
///
/// # Safety
/// `info` must be readable for `8` bytes; the sound system must be up.
///
/// # Confidence
/// high - every id (`0x237`, `0x257`, `0x258`, `0x25A`) and every comparison is
/// literal; the original reaches the `0x25A` call through two `b` gotos, which
/// collapse into the condition used here.
pub unsafe fn fn_80022490(
    this: usize,
    info: usize,
    kind: u32,
    owner: u8,
    forced: u32,
    gate: u32,
) {
    let mut vector = crate::platform::GuestLocal::new([0u32; 2]);
    let vector_ptr = vector.as_mut_ptr() as usize;

    if kind == 2 || kind == 4 {
        if owner != 0xFF {
            let handle = platform::call1(W203_FN_80069530, owner as i8 as i32 as u32);
            let manager = platform::read_u32(W203_SOUND_MANAGER);
            platform::call2(W203_FN_8006A4B0, p32(vector_ptr), p32(info));
            call4(W203_FN_80198C30, manager, 0x237, p32(vector_ptr), handle);
        }
        return;
    }

    if gate != 0 && platform::call1(W203_FN_80066570, platform::read_u32(W203_SFX_INPUT)) != 0 {
        let manager = platform::read_u32(W203_SOUND_MANAGER);
        platform::call2(W203_FN_8006A4B0, p32(vector_ptr), p32(info));
        call4(W203_FN_80198C30, manager, 600, p32(vector_ptr), 0);
        return;
    }

    // observed: kind `0x15` reaches `0x25A` from two different `b` targets; the
    // condition below is the merge of both.
    let sound = if kind == 0x15
        && (forced != 0
            || platform::call2(W203_FN_80022180, p32(this), owner as i8 as u32) != 0)
    {
        0x25A
    } else {
        599
    };

    let manager = platform::read_u32(W203_SOUND_MANAGER);
    platform::call2(W203_FN_8006A4B0, p32(vector_ptr), p32(info));
    call4(W203_FN_80198C30, manager, sound, p32(vector_ptr), 0);
}

/// Emits the single-owner sound event described by `info`.
///
/// The `+0x648` latch is consumed once per frame. The state comes from
/// `0x802EE320` indexed by `info + 0x10`, or from `0x802EE368` when
/// `info + 0x14 != 0` (which also sets the `0x1000` mask bit). States `6` and
/// `0xF` return immediately. Record index `0xE` additionally requires a valid
/// owner and, when [`fn_80022390`] reports zero players, a passing
/// `0x80022180` filter, which rewrites the state to `2`.
///
/// * `0xC` - [`fn_800223c0`] with owner `0`, then latch.
/// * `0xD` - `0x800217F0(this)`, then latch.
/// * `5` - copies `this+0xAC..+0xB4`, raises `y` by `16.0` (mode byte
///   `+0x68D == 2`) and posts `0x80066740`/sound `0x238`, or lowers `y` by
///   `8.0` and posts `0x800667B0`; then latch.
/// * `0xA` - `0x80021A20(this, 1, +0x68D)`, then latch.
/// * default - builds a three-float position (x/y from `info`, depth `0.0` or
///   `-3580.0`), packs the spawn mask, calls the actor factory `0x80064610`
///   with type `0x3C`, optionally stamps `created + 0xBD0 = *this`, then calls
///   [`fn_80022490`] with `forced = 0`, `gate = 0`. The latch is written unless
///   the state is `4`.
///
/// The mask layout is `(this[0x68D] << 18) | (info[0xC] << 16) | state |
/// high | 0x80000 | (info[0x16] << 20)` for a zero role byte, and
/// `(info[0xC] << 16) | state | high | 0xA000000` otherwise; `0x800` is added
/// at the call site.
///
/// # Original
/// - Ghidra: `FUN_80022810` at `0x80022810` (764 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022810_FUN_80022810.c`
///
/// # Arguments
/// * `this` - actor; `+0x648` latch, `+0x68D` mode, `+0x690` variant,
///   `+0x38F` flag, position at `+0xAC`.
/// * `info` - sound-event record.
/// * `flag` - caller flag used by the index-`0xE` path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x648`, call the factory, stamp `created + 0xBD0`, post sounds
/// `0x238`, and emit through [`fn_80022490`].
///
/// # Safety
/// `this` and `info` must be live; the state tables must be readable.
///
/// # Confidence
/// medium - the control flow, offsets, constants and mask shifts are literal;
/// the meaning of the state ids and of `+0x68D`/`+0x690` is inferred from the
/// surrounding sound block, and the pair of `0x80066740`/`0x800667B0` calls is
/// reproduced without knowing whether they drive rumble or a camera shake.
pub unsafe fn fn_80022810(this: usize, info: usize, flag: u32) {
    if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_648() != 0 {
        return;
    }

    let mut high = 0u32;
    let index = platform::read_u32(info + 0x10) as usize;
    let mut state = if platform::read_u8(info + 0x14) == 0 {
        platform::read_u32(W203_TABLE_STATE + index * 4)
    } else {
        high = 0x1000;
        platform::read_u32(W203_TABLE_STATE_ALT + index * 4)
    };

    if state == 0xF || state == 6 {
        return;
    }

    let sound_index = platform::read_u32(info + 0x10);
    if sound_index == 0xE {
        if platform::read_u8(info + 0xC) == 0xFF {
            return;
        }
        let players = crate::platform::in_frame(0x8002_2390, || fn_80022390());
        if players == 0 {
            if flag == 0 {
                if platform::call2(
                    W203_FN_80022180,
                    p32(this),
                    platform::read_u8(info + 0xC) as i8 as u32,
                ) == 0
                {
                    return;
                }
                state = 2;
            }
        } else if flag == 0 {
            return;
        }
    }

    match state {
        0xC => {
            platform::in_frame(0x8002_23C0, || fn_800223c0(this, 0));
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_648(1);
        }
        0xD => {
            platform::call1(W203_FN_800217F0, p32(this));
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_648(1);
        }
        5 => {
            // observed: the position is `r1 + 0x1C`, the vector `r1 + 8`.
            let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
            ]);
            let position_ptr = position.as_mut_ptr() as usize;
            let mut vector = crate::platform::GuestLocal::at_frame(8, [0u32; 2]);
            let vector_ptr = vector.as_mut_ptr() as usize;

            if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68d() == 2 {
                // observed: `lfs`/`fadds`/`stfs` on the y word at `+0xB0`.
                platform::write_f32(
                    position_ptr + 4,
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(W203_F32_RAISE),
                );
                call4(
                    W203_FN_80066740,
                    platform::read_u32(W203_SFX_INPUT),
                    p32(position_ptr),
                    5,
                    0,
                );
                let manager = platform::read_u32(W203_SOUND_MANAGER);
                platform::call2(W203_FN_8006A4B0, p32(vector_ptr), p32(info));
                call4(W203_FN_80198C30, manager, 0x238, p32(vector_ptr), 0);
            } else {
                platform::write_f32(
                    position_ptr + 4,
                    crate::game::layouts::DBaseActor::at(this as usize).pos().y() - platform::read_f32(W203_F32_LOWER),
                );
                call4(
                    W203_FN_800667B0,
                    platform::read_u32(W203_SFX_INPUT),
                    p32(position_ptr),
                    5,
                    0,
                );
            }
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_648(1);
        }
        0xA => {
            platform::call3(
                W203_FN_80021A20,
                p32(this),
                1,
                crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68d() as u32,
            );
            crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_648(1);
        }
        _ => {
            let mut role = platform::read_u8(info + 0x15);
            if state == 2 || state == 4 {
                role = 0;
            }
            // observed: the position is `r1 + 0x10`; 0x80064610 keeps its
            // address in a global (`0x80429D98`), so it must be the same slot.
            let mut position = crate::platform::GuestLocal::at_frame(0x10, [
                platform::read_f32(info),
                platform::read_f32(info + 4),
                platform::read_f32(W203_F32_ZERO),
            ]);
            let position_ptr = position.as_mut_ptr() as usize;
            if crate::game::layouts::DaEnBlockMain::at(this as usize).unk_690() == 2
                || crate::game::layouts::DActor::at(this as usize).layer() != 0
            {
                platform::write_f32(position_ptr + 8, platform::read_f32(W203_F32_DEPTH));
            }

            let owner = platform::read_u8(info + 0xC) as i8;
            if owner == -1 {
                return;
            }

            // `extsb` then `rlwinm 16,0,15`: the owner is sign-extended.
            let owner_bits = (owner as i32 as u32) << 16;
            let mut mask = if role == 0 {
                ((crate::game::layouts::DaEnBlockMain::at(this as usize).unk_68d() as u32) << 18)
                    | owner_bits
                    | state
                    | high
                    | 0x8_0000
            } else {
                owner_bits | state | high | 0xA00_0000
            };
            let extra = platform::read_u8(info + 0x16) as u32;
            if role == 0 && extra != 0 {
                mask |= extra << 20;
            }

            let created = platform::call5(
                W203_FN_80064610,
                0x3C,
                mask | 0x800,
                p32(position_ptr),
                0,
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
            );
            if created != 0 && extra != 0 {
                platform::write_u32(created as usize + 0xBD0, platform::read_u32(this));
            }

            let owner_byte = platform::read_u8(info + 0xC);
            platform::in_frame(0x8002_2490, || {
                fn_80022490(this, position_ptr, state, owner_byte, 0, 0)
            });

            if state != 4 {
                crate::game::layouts::DaEnBlockMain::at(this as usize).set_unk_648(1);
            }
        }
    }
}

/// Deleting-destructor wrapper: destroy then conditionally free.
///
/// With a non-null object the body calls the generic destructor
/// `0x8015F800(object, 0)` and, when the caller's flag is strictly positive,
/// releases the object through `0x802B9280`. The object pointer is returned
/// unchanged in all cases, including the null case.
///
/// # Original
/// - Ghidra: `FUN_800238c0` at `0x800238C0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800238c0_FUN_800238c0.c`
///
/// # Arguments
/// * `object` - object to tear down.
/// * `free` - strictly positive releases the allocation.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// May free `object` through `0x802B9280`. Note that `0x8015F800` with a zero
/// flag performs no free itself, so the literal `(object, 0)` call is a no-op
/// in the current image.
///
/// # Safety
/// A non-null `object` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the null test, the sign test and both calls are literal.
pub unsafe fn fn_800238c0(object: usize, free: i32) -> usize {
    if object != 0 {
        let _ = platform::call2(W203_FN_8015F800, p32(object), 0);
        if free > 0 {
            platform::call1(W203_FN_802B9280, p32(object));
        }
    }
    object
}

/// Second deleting-destructor wrapper, byte-identical in effect to
/// [`fn_800238c0`].
///
/// The body contains one extra, dead `cmpi cr0,3,r3,0` / `beq` pair at
/// `0x80023944`: both tests read the same `cr0` bits, so the second branch can
/// never be taken when the first falls through. The observable behaviour is
/// therefore the same destroy-then-free sequence as `0x800238C0`.
///
/// # Original
/// - Ghidra: `FUN_80023920` at `0x80023920` (92 bytes; the last four bytes are
///   padding)
/// - Evidence: `work/ghidra/main-gb/export/80023920_FUN_80023920.c`
///
/// # Arguments
/// * `object` - object to tear down.
/// * `free` - strictly positive releases the allocation.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// May free `object` through `0x802B9280`.
///
/// # Safety
/// A non-null `object` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the duplicated null test is visible in the raw stream and cannot
/// change behaviour, because no instruction writes `cr0` between the two
/// branches.
pub unsafe fn fn_80023920(object: usize, free: i32) -> usize {
    if object != 0 {
        let _ = platform::call2(W203_FN_8015F800, p32(object), 0);
        if free > 0 {
            platform::call1(W203_FN_802B9280, p32(object));
        }
    }
    object
}

/// Walks up to five `+0x30` child links and returns the first node whose child
/// answers non-zero to virtual slot `+0xC`.
///
/// Each step loads `child = *(node + 0x30)`, resolves `child`'s vtable and
/// calls method `+0xC` with `child` in `r3`. A non-zero answer returns the
/// *parent* node; a zero answer descends into the child. After five in-frame
/// steps the body recurses on the sixth child, so the walk continues without a
/// per-frame limit but each frame consumes at most five links.
///
/// # Original
/// - Ghidra: `FUN_80023a60` at `0x80023A60` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023a60_FUN_80023a60.c`
///
/// # Arguments
/// * `this` - root node; the child pointer lives at `+0x30`.
///
/// # Returns
/// The deepest node whose child predicate is non-zero, or the recursive
/// result when every inspected child answers zero.
///
/// # Side effects
/// Five virtual calls per frame; none of them may mutate the chain.
///
/// # Safety
/// Every `+0x30` link must be a readable node with a readable vtable and a
/// valid `+0xC` slot.
///
/// # Confidence
/// medium - the five unrolled steps and the tail recursion are literal; the
/// virtual slot's meaning ("has a live child"?) is inferred from the return
/// convention only.
pub unsafe fn fn_80023a60(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let child = platform::read_u32(node + 0x30) as usize;
        let method = vtable_method(child, 0, 0xC);
        if platform::call1(method, p32(child)) != 0 {
            return node;
        }
        node = child;
    }
    crate::platform::in_frame(0x8002_3A60, || fn_80023a60(platform::read_u32(node + 0x30) as usize))
}

/// Compares a name against the current animation name.
///
/// Both strings are searched for `':'` (`0x3A`); the tail after the separator is
/// kept, with an empty tail replaced by the byte after the separator. The two
/// tails are then compared through `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_80023b40` at `0x80023B40` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023b40_FUN_80023b40.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the current name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when the two tails compare equal.
///
/// # Side effects
/// One virtual call through `+0x20`; no writes.
///
/// # Safety
/// `name` and the returned name must be readable strings.
///
/// # Confidence
/// high - the 34 words are identical to [`fn_8001d930`] apart from the two
/// `bl` displacements: `li r4,58` / `cmpi` / virtual `+0x20` /
/// `addi r3,r3,1` / `bl 0x802e1ab4` all map one-to-one.
pub unsafe fn fn_80023b40(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(FN_802E1C40, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, current, 0x3A);
    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key as u32) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_80023c00` at `0x80023C00` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023c00_FUN_80023c00.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be an object with a live descriptor at `+0x18`.
///
/// # Confidence
/// high - the twelve instructions are identical to [`fn_80016a20`], including
/// the `addi r12,r5,0x18` interface selector.
pub unsafe fn fn_80023c00(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x24` in `r12`.
///
/// # Original
/// - Ghidra: `FUN_80023c30` at `0x80023C30` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023c30_FUN_80023c30.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be an object with a live descriptor at `+0x24`.
///
/// # Confidence
/// high - same shape as [`fn_80023c00`]; only the `addi r12,r5,0x24`
/// interface selector differs, and the decompiled argument list is identical.
pub unsafe fn fn_80023c30(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
