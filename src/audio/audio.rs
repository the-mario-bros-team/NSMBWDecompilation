//! `dAudio`: 37 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{GlobalDat80429d80D, GlobalW18Ui8042a488, GlobalW18Ui8042a488Unk0, GlobalW22Scene80429e00};
use crate::game::layouts::GlobW213aTable802ef3a8A;
use crate::game::layouts::GlobW213bTable803741d0;
use crate::game::layouts::RecDAudioCreateSndObjctCmnFirst;
use crate::game::layouts::RecDAudioCreateSndObjctCmnSecond;
use crate::game::layouts::RecDAudioCreateSndObjctCmnThird;
use crate::game::layouts::RecDAudioCvtSndObjctPosPoint;
use crate::game::layouts::RecDAudioInitBlockPtr;
use crate::game::layouts::RecDAudioInitSoundObject;
use crate::game::layouts::RecDAudioSetPauseMode;
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80069510 / 0x80069520 - clear and read the ownership latch byte
// ---------------------------------------------------------------------------

/// Clears the ownership latch byte at `0x80429D68`.
///
/// The mirror image is `0x80069500` (12 bytes, other lane), which stores `1`
/// and was Ghidra's "set" body; neither has a prologue.
///
/// # Original
/// - Ghidra: `FUN_80069510` at `0x80069510` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069510_FUN_80069510.c`
/// - observed: `li r0,0` / `stb r0,0xffffa6e8(r13)` / `bclr 20,0`, i.e. exactly
///   twelve bytes with no prologue, so the `functions.tsv` size is the real
///   extent. `0xffffa6e8(r13)` with `r13 = 0x8042F680` is `0x80429D68`.
/// - observed: the export's `unaff_r13` is the SDA base, not an argument.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One byte store in SDA.
///
/// # Safety
/// None; the address is a fixed SDA byte.
///
/// # Confidence
/// high - one store, resolved against the module's documented `r13` base.
pub unsafe fn d_audio_off_forbid_remote_se() {
    platform::write_u8(W213A_LATCH_80429D68_A, 0);
}

/// Reads the ownership latch byte at `0x80429D68`.
///
/// [`d_audio_get_remote_player`] is the only reader in this lane; it treats a clear byte as
/// "the slot table is valid".
///
/// # Original
/// - Ghidra: `FUN_80069520` at `0x80069520` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069520_FUN_80069520.c`
/// - observed: `lbz r3,0xffffa6e8(r13)` / `bclr 20,0`, i.e. eight bytes with
///   no prologue, so the `functions.tsv` size is the real extent.
///
/// # Arguments
/// None.
///
/// # Returns
/// The latch byte; the export types it `undefined1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a fixed SDA byte.
///
/// # Confidence
/// high - one load.
pub unsafe fn d_audio_is_forbid_remote_se() -> u8 {
    platform::read_u8(W213A_LATCH_80429D68_A)
}

// ---------------------------------------------------------------------------
// 0x80069530 - ownership mask of one slot, or 0 while the latch is set
// ---------------------------------------------------------------------------

/// Returns `0x802EF3A8[slot]` while the latch byte is clear, and `0` when it is
/// set.
///
/// The guard is a plain `beq` to the table load at `0x8006954C`, so a *clear*
/// latch selects the table; the export's `if (iVar1 == 0)` ordering is right and
/// the module's earlier note on `0x80069530` matches it.
///
/// # Original
/// - Ghidra: `FUN_80069530` at `0x80069530` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069530_FUN_80069530.c`
/// - observed: 16-byte prologue (`stwu`/`mfspr`/`stw`/`stw r31`) and
///   `bclr 20,0` at `0x80069578`; real extent `0x4C` = 76 bytes, so the
///   `functions.tsv` size is not a prologue artefact.
/// - observed: `bl 0x80069520` then `bc 12,2` to `0x80069558`, and the table
///   load is `lis r3,0x802F` + `rlwinm r0,r31,2,0,29` + `addi r3,r3,-3160`
///   (`0x802EF3A8`) + `lwzx r3,r3,r0`.
///
/// # Arguments
/// - `slot`: index into the mask table; the original scales it with
///   `rlwinm ...,2,0,29`, i.e. `slot * 4`.
///
/// # Returns
/// The mask word, or `0` while the latch is set.
///
/// # Side effects
/// One `0x80069520` call and one table read.
///
/// # Safety
/// None; the table is a fixed image block and `slot` is a plain index, exactly
/// as in the original (no bounds test).
///
/// # Confidence
/// high - the guard, the scale factor and the table base are literal.
pub unsafe fn d_audio_get_remote_player(slot: usize) -> u32 {
    if d_audio_is_forbid_remote_se() == 0 {
        GlobW213aTable802ef3a8A::at(W213A_TABLE_802EF3A8_A).unk_0(slot)
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80069580 / 0x80069590 / 0x800695F0 / 0x80069600 - sound-manager forwards
// ---------------------------------------------------------------------------

/// Tail-branches to `0x8019CE70` with the word from `0x8042A4A8`.
///
/// `0x8042A4A8` is the game-sound object this module already names
/// [`W74_SOUND_8042A4A8`]; the four bodies in this group differ only in the
/// callee, so they are the sound manager's four per-frame entry points reached
/// through the object.
///
/// # Original
/// - Ghidra: `FUN_80069580` at `0x80069580` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069580_FUN_80069580.c`
/// - observed: `lwz r3,0xffffae28(r13)` (`0x8042A4A8`) then `b 0x8019CE70`,
///   which is a tail branch, so the 8-byte `functions.tsv` size is the real
///   extent (`0x80069588..0x80069590` is padding). The export prints the callee
///   as `FUN_8019ce70(*(undefined4 *)(unaff_r13 + -0x51d8))`.
///
/// # Arguments
/// None; the object is always the SDA word.
///
/// # Returns
/// The word `0x8019CE70` leaves in `r3`, forwarded by the `b`; the export and
/// every sibling print `void`, so callers ignore it.
///
/// # Side effects
/// Whatever `0x8019CE70` does to the sound object.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// high - one load and one tail branch; only the object's role is named after
/// this module's existing `W74_SOUND_8042A4A8` note.
pub unsafe fn d_audio_enter_sys_err() -> u32 {
    let object = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call1(W213A_SOUND_8019CE70_A, object)
}

/// Tail-branches to `0x8019CEF0` with the game-sound object.
///
/// # Original
/// - Ghidra: `FUN_80069590` at `0x80069590` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069590_FUN_80069590.c`
/// - observed: `lwz r3,0xffffae28(r13)` (`0x8042A4A8`) then `b 0x8019CEF0`;
///   extent `0x80069590..0x80069598` = 8 bytes, the `functions.tsv` size.
///
/// # Arguments
/// None; the object is always the SDA word.
///
/// # Returns
/// Whatever `0x8019CEF0` leaves in `r3`.
///
/// # Side effects
/// Whatever `0x8019CEF0` does.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn d_audio_exit_sys_err() -> u32 {
    let object = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call1(W213A_SOUND_8019CEF0_A, object)
}

/// Tail-branches to `0x8019CFB0` with the game-sound object.
///
/// # Original
/// - Ghidra: `FUN_800695F0` at `0x800695F0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800695f0_FUN_800695f0.c`
/// - observed: `lwz r3,0xffffae28(r13)` (`0x8042A4A8`) then `b 0x8019CFB0`;
///   extent `0x800695F0..0x800695F8` = 8 bytes, the `functions.tsv` size.
///
/// # Arguments
/// None; the object is always the SDA word.
///
/// # Returns
/// Whatever `0x8019CFB0` leaves in `r3`.
///
/// # Side effects
/// Whatever `0x8019CFB0` does.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn d_audio_enter_sys_warn() -> u32 {
    let object = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call1(W213A_SOUND_8019CFB0_A, object)
}

/// Tail-branches to `0x8019D040` with the game-sound object.
///
/// # Original
/// - Ghidra: `FUN_80069600` at `0x80069600` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069600_FUN_80069600.c`
/// - observed: `lwz r3,0xffffae28(r13)` (`0x8042A4A8`) then `b 0x8019D040`;
///   extent `0x80069600..0x80069608` = 8 bytes, the `functions.tsv` size.
///
/// # Arguments
/// None; the object is always the SDA word.
///
/// # Returns
/// Whatever `0x8019D040` leaves in `r3`.
///
/// # Side effects
/// Whatever `0x8019D040` does.
///
/// # Safety
/// `0x8042A4A8` must hold a live sound object.
///
/// # Confidence
/// high - one load and one tail branch.
pub unsafe fn d_audio_exit_sys_warn() -> u32 {
    let object = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call1(W213A_SOUND_8019D040_A, object)
}

// ---------------------------------------------------------------------------
// 0x80069610 - kind id (and selector) to mask word
// ---------------------------------------------------------------------------

/// Maps a kind id to a mask word, with two id-specific table lookups.
///
/// The decision tree, in the order the compares appear:
///
/// | kind | result |
/// |---|---|
/// | `0` | `0` |
/// | `1`, `2` | self-branch, i.e. the body never returns |
/// | `3` | `0x802EF3B8[selector & 0xF]` |
/// | `4` | `2` |
/// | `5`, `7` | `3` when `0x80315B98` is `2` or `3`, else `0x11` |
/// | `6` | `3` when `0x80315B98 == 2`, else `2` |
/// | `8` | `0x802EF3E0[selector & 3]` |
/// | `9` | `0x14` when bit `4` of `0x80424D80` is set, else `0x12` |
/// | `0xA` | `5` |
/// | `0xB` | `6` |
/// | `0x2C7` | `0x13` |
/// | anything else | self-branch, i.e. the body never returns |
///
/// # Original
/// - Ghidra: `FUN_80069610` at `0x80069610` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069610_FUN_80069610.c`
/// - observed: no prologue; the last real instruction is `b 0x80069718` at
///   `0x80069718` (a self-branch) preceded by `bclr 20,0` at `0x8006971C` used
///   only by the `li`/`bclr` return pairs. Extent `0x80069610..0x8006971C` =
///   `0x10C` = 268 bytes, the `functions.tsv` size.
/// - observed: kinds `5` and `7` share the block at `0x800696D4`
///   (`addi r0,r4,-2` + `cmpli cr0,0,r0,1` + `bclr 12,1` = "`mode - 2 > 1`
///   unsigned returns `0x11`"), so `mode` in `{2,3}` yields `3`.
/// - observed: kind `6` uses `cmpi cr0,0,r0,2` + `bclr 4,2`, i.e. "return `2`
///   unless `mode == 2`".
/// - observed: kind `9` reads `0xffffa900(r13)` = `0x80424D80` and extracts bit
///   `4` with `rlwinm r0,r0,0,27,27` + `bclr 12,2`.
/// - observed: the two table lookups are `rlwinm r0,r4,2,26,29` (`& 0xF`) and
///   `rlwinm r0,r4,2,28,29` (`& 3`); the tables are `0x802EF3B8` and
///   `0x802EF3E0`.
/// - observed: the export's `do { } while (true)` is the `b 0x80069718`
///   self-branch, reached for kinds `1`, `2` and everything above `0x2C7`.
///
/// # Arguments
/// - `kind`: the kind id tested by the tree.
/// - `variant`: selector; only its low nibble (kind `3`) or low two bits
///   (kind `8`) are used.
///
/// # Returns
/// The mask word for a handled kind. Kinds `1`, `2` and the values above
/// `0x2C7` never return, exactly as in the original.
///
/// # Side effects
/// Two SDA word reads (`0x80315B98`, `0x80424D80`) and at most one table read.
///
/// # Safety
/// None beyond the fixed image tables; the hanging arms are the original's, not
/// an artefact of this translation.
///
/// # Confidence
/// high - every compare, constant and table scale is literal; the two hanging
/// arms are reproduced rather than "fixed" because `0x80069718` really does
/// branch to itself.
pub unsafe fn d_audio_cvt_snd_scene(kind: i32, variant: u32) -> u32 {
    // observed 0x800696D4: kinds 5 and 7 share one block that returns 3 when
    // the shared mode word is 2 or 3 (unsigned `mode - 2 < 2`) and 0x11
    // otherwise.
    if kind == 7 {
        let mode = platform::read_u32(W213A_MODE_80315B98_A);
        return if mode.wrapping_sub(2) < 2 { 3 } else { 0x11 };
    }
    if kind < 7 {
        if kind == 3 {
            return platform::read_u32(W213A_TABLE_802EF3B8_A + ((variant & 0xF) as usize) * 4);
        }
        if kind > 2 {
            if kind != 5 {
                if kind < 5 {
                    // kind == 4
                    return 2;
                }
                // kind == 6: 3 only when the mode word is exactly 2.
                return if platform::read_u32(W213A_MODE_80315B98_A) == 2 {
                    3
                } else {
                    2
                };
            }
            let mode = platform::read_u32(W213A_MODE_80315B98_A);
            return if mode.wrapping_sub(2) < 2 { 3 } else { 0x11 };
        }
        if kind == 0 {
            return 0;
        }
        // observed 0x80069718: `b 0x80069718` - kinds 1 and 2 spin forever.
        loop {
            core::hint::spin_loop();
        }
    }

    if kind == 0xB {
        return 6;
    }
    if kind < 0xB {
        if kind == 9 {
            return if platform::read_u32(W213A_FLAGS_80424D80_A) & 0x10 != 0 {
                0x14
            } else {
                0x12
            };
        }
        if kind > 8 {
            // kind == 0xA
            return 5;
        }
        // kind == 8
        return platform::read_u32(W213A_TABLE_802EF3E0_A + ((variant & 3) as usize) * 4);
    }
    if kind == 0x2C7 {
        return 0x13;
    }
    // observed 0x80069718 again: everything above 0x2C7 spins forever.
    loop {
        core::hint::spin_loop();
    }
}

// ---------------------------------------------------------------------------
// 0x80069720 - build the 0xD01000 record and install its hooks
// ---------------------------------------------------------------------------

/// Builds the `0xD01000`-flagged record, publishes it through the UI
/// dispatcher, and arms its five hooks.
///
/// Sequence (observed):
///
/// 1. `0x8016E630(0xD01000, params, 0x8030F044, 0x20, 0)`; the result is the
///    new object and is kept in `r30`.
/// 2. `0x802B9170()` with no argument, i.e. the "enter" half of a bracket pair;
///    the token is kept in `r29`.
/// 3. `0x80194950()`, then a 32-byte stack block cleared by `0x802D4830`.
/// 4. the block is filled: `+0x00 = object`, `+0x1C = 0xD00000`, and it is
///    posted through `0x8042A488`'s vtable slot `+8` as
///    `(dispatcher, &block)`.
/// 5. the three sound hooks `0x800695A0`/`0x800695B0`/`0x800695C0` are stored
///    at `+0x1E4`/`+0x1E8`/`+0x1EC` of `0x80109340()`'s result (called three
///    times), and `0x800695D0`/`0x800695E0` at `+0x34`/`+0x38` of
///    `0x80107F10()`'s result (called twice).
/// 6. the object's own vtable slot `+0x2C` runs with the object, then
///    `0x802B9170(token)` closes the bracket.
///
/// # Original
/// - Ghidra: `FUN_80069720` at `0x80069720` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069720_FUN_80069720.c`
/// - observed: `bclr 20,0` at `0x80069814`, so the 248-byte `functions.tsv`
///   size is the real extent (`0x80069818` is the next function's `stwu`).
/// - observed: the five `lis`/`addi` pairs at `0x80069794`, `0x800697A4`,
///   `0x800697B4`, `0x800697C4` and `0x800697D4` resolve to `0x800695A0`,
///   `0x800695B0`, `0x800695C0`, `0x800695D0` and `0x800695E0`; the export
///   prints them as `&DAT_*`/`&LAB_*` immediates.
/// - observed: the two block stores are `stw r30,0x8(r1)` (offset `+0x00`) and
///   `stw r31,0x24(r1)` (offset `+0x1C`), with `r31 = 0xD00000` from
///   `lis r31,0xD0` at `0x80069744`.
/// - observed: the post is `lwz r3,-0x51f8(r13)` (`0x8042A488`, this module's
///   [`W18_UI_8042A488`]) + slot `+8`, called as `(object, &block)`.
/// - observed: the final vtable call is `lwz r12,0x0(r30)` + slot `+0x2C`,
///   called with `r3 = r30`.
/// - observed: the export's `local_88[7]`/`local_6c` split is the 32-byte block
///   at `r1 + 8`, i.e. words `+0x00..+0x1C`.
///
/// # Arguments
/// - `params`: forwarded unchanged as the constructor's second argument.
///
/// # Returns
/// Nothing; the new object is only reachable through the dispatcher post.
///
/// # Side effects
/// One `0x8016E630` allocation, the `0x802B9170` bracket, one dispatcher post,
/// five hook stores on two singleton objects, one object vtable call and one
/// `0x802D4830` block clear.
///
/// # Safety
/// `0x8042A488` must hold the UI dispatcher with a live vtable, both hook
/// targets must be live objects, and the spawned object must have a live
/// `+0x00` vtable.
///
/// # Confidence
/// medium - every address, offset, store order and both bracket halves are
/// literal; the *roles* of the record (a `0xD01000`-flagged sound/effect
/// record) and of the two hook targets are inferred, because no other body in
/// this lane reads them.
pub unsafe fn d_audio_init(params: u32) {
    let object = platform::call5(
        W213A_FN_8016E630_A,
        W213A_RECORD_FLAGS_0D01000_A,
        params,
        W213A_DAT_8030F044_A as u32,
        0x20,
        0,
    ) as usize;
    // observed 0x80069758..0x8006975C: r3 is still the new heap
    // (`EGG::Heap::becomeCurrentHeap(this)`).
    let token = platform::call1(W213A_FN_802B9170_A, object as u32);
    platform::call0(W213A_FN_80194950_A);

    let mut block = crate::platform::GuestLocal::new( [0u32; 8]);
    let block_ptr = block.as_mut_ptr() as usize;
    platform::call1(W213A_FN_802D4830_A, block_ptr as u32);
    platform::write_u32(block_ptr, object as u32);
    RecDAudioInitBlockPtr::at(block_ptr).set_unk_1c(W213A_RECORD_TAG_0D00000_A);

    let dispatcher = platform::read_u32(W18_UI_8042A488) as usize;
    let post = platform::read_u32(GlobalW18Ui8042a488::at(dispatcher).unk_0() as usize + 8) as usize;
    platform::call2(post, dispatcher as u32, block_ptr as u32);

    let sound_object = call0_r_A(W213A_FN_80109340_A) as usize;
    RecDAudioInitSoundObject::at(sound_object).set_unk_1e4(W213A_HOOK_800695A0_A);
    platform::write_u32(
        call0_r_A(W213A_FN_80109340_A) as usize + 0x1E8,
        W213A_HOOK_800695B0_A,
    );
    platform::write_u32(
        call0_r_A(W213A_FN_80109340_A) as usize + 0x1EC,
        W213A_HOOK_800695C0_A,
    );

    platform::write_u32(
        call0_r_A(W213A_FN_80107F10_A) as usize + 0x34,
        W213A_HOOK_800695D0_A,
    );
    platform::write_u32(
        call0_r_A(W213A_FN_80107F10_A) as usize + 0x38,
        W213A_HOOK_800695E0_A,
    );

    let vtable = platform::read_u32(object) as usize;
    let commit = platform::read_u32(vtable + 0x2C) as usize;
    platform::call1(commit, object as u32);

    platform::call1(W213A_FN_802B9170_A, token);
}

// ---------------------------------------------------------------------------
// 0x80069820 - construct and publish the three sound-effect records
// ---------------------------------------------------------------------------

/// Allocates the three records that the sound-effect layer keeps in SDA and
/// publishes them through `0x80429D5C`, `0x80429D60` and `0x80429D64`.
///
/// Each record follows the same construction order: allocate, run
/// `0x80197300(record, 1, table)` (the record initialiser; `table` is
/// `*(*(r13 - 0x51F8) + 0x5BC)`), store the base-class vtable, register the
/// timer/initialiser pair with `0x802DC9A0`, call `0x80275570`, store the
/// two size words at `+0x54`/`+0x58`, and finally overwrite word 0 with the
/// derived vtable. The base-class vtable store at `0x0` is therefore dead in
/// the shipped image; it is kept here because the stores are literal.
///
/// The two large records differ only in the final vtable (`0x8030F120` vs
/// `0x8030F0B8`); the small record uses size `0x74`, `0x802DC9A0` with
/// `(..., 0x80069B60, 0x80069B70, 4, 4)`, `0x80275570(record, 0, 2)` and the
/// size words `4` / `1`.
///
/// # Original
/// - Ghidra: `FUN_80069820` at `0x80069820` (420 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069820_FUN_80069820.c`
/// - Prologue 36 bytes at `0x80069820`, `blr` at `0x800699C0`; real extent
///   `0x1A4` = 420 bytes, matching `functions.tsv`.
///
/// # Returns
/// Nothing; the records are only reachable through the three SDA slots.
///
/// # Side effects
/// Three heap allocations (`0x17C`, `0x17C`, `0x74` bytes), three vtable and
/// size-word stores per record, and three SDA word writes. `0x80197300` also
/// receives the table word `*(0x8042A488) + 0x5BC`.
///
/// # Safety
/// `0x8042A488` must hold a live UI dispatcher whose `+0x5BC` is the record
/// table; the three SDA slots must be writable. A failed allocation stores
/// `0` in the matching slot and skips that record's construction.
///
/// # Confidence
/// high - every immediate, field offset and call argument is literal. The
/// only judgement is reading `0x802DC9A0`'s four/five arguments as the
/// already-documented timer registration used by wave 92.
pub unsafe fn d_audio_create_snd_objct_cmn() {
    // Record 1: 0x17C bytes, final vtable 0x8030F120, slot 0x80429D5C.
    let first = platform::call1(ALLOC_802B9210_F, 0x17C) as usize;
    if first != 0 {
        let table = platform::read_u32(
            platform::read_u32(W18_UI_8042A488) as usize + 0x5BC,
        );
        platform::call3(W92_EFFECT_INIT_80197300, first as u32, 1, table);
        platform::write_u32(first, W213B_VTABLE_8030F154);
        platform::call5(
            W92_TIMER_REGISTER_802DC9A0,
            (first + 0x64) as u32,
            W213B_INIT_800699D0 as u32,
            W213B_FN_80069A00 as u32,
            0x14,
            0x0E,
        );
        platform::call3(W92_SUBRECORD_INIT_80275570, first as u32, 0, 0x0C);
        RecDAudioCreateSndObjctCmnFirst::at(first).set_unk_54(0x0E);
        RecDAudioCreateSndObjctCmnFirst::at(first).set_unk_58(1);
        platform::write_u32(first, W213B_VTABLE_8030F120);
    }
    platform::write_u32(SOUND_HANDLE_80429D5C_E, first as u32);

    // Record 2: same shape, final vtable 0x8030F0B8, slot 0x80429D60.
    let second = platform::call1(ALLOC_802B9210_F, 0x17C) as usize;
    if second != 0 {
        let table = platform::read_u32(
            platform::read_u32(W18_UI_8042A488) as usize + 0x5BC,
        );
        platform::call3(W92_EFFECT_INIT_80197300, second as u32, 1, table);
        platform::write_u32(second, W213B_VTABLE_8030F154);
        platform::call5(
            W92_TIMER_REGISTER_802DC9A0,
            (second + 0x64) as u32,
            W213B_INIT_800699D0 as u32,
            W213B_FN_80069A00 as u32,
            0x14,
            0x0E,
        );
        platform::call3(W92_SUBRECORD_INIT_80275570, second as u32, 0, 0x0C);
        RecDAudioCreateSndObjctCmnSecond::at(second).set_unk_54(0x0E);
        RecDAudioCreateSndObjctCmnSecond::at(second).set_unk_58(1);
        platform::write_u32(second, W213B_VTABLE_8030F0B8);
    }
    platform::write_u32(W97_EFFECT_OWNER_80429D60, second as u32);

    // Record 3: 0x74 bytes, final vtable 0x8030F058, slot 0x80429D64.
    let third = platform::call1(ALLOC_802B9210_F, 0x74) as usize;
    if third != 0 {
        let table = platform::read_u32(
            platform::read_u32(W18_UI_8042A488) as usize + 0x5BC,
        );
        platform::call3(W92_EFFECT_INIT_80197300, third as u32, 1, table);
        platform::write_u32(third, W213B_VTABLE_8030F0F0);
        platform::call5(
            W92_TIMER_REGISTER_802DC9A0,
            (third + 0x64) as u32,
            W213B_INIT_80069B60 as u32,
            W213B_FN_80069B70 as u32,
            0x04,
            0x04,
        );
        platform::call3(W92_SUBRECORD_INIT_80275570, third as u32, 0, 0x02);
        RecDAudioCreateSndObjctCmnThird::at(third).set_unk_54(0x04);
        RecDAudioCreateSndObjctCmnThird::at(third).set_unk_58(1);
        platform::write_u32(third, W213B_VTABLE_8030F058);
    }
    platform::write_u32(W213B_SLOT_80429D64, third as u32);
}

// ---------------------------------------------------------------------------
// 0x80069C50 - destroy and unpublish the three records
// ---------------------------------------------------------------------------

/// Releases the three SDA records through vtable slot `+0x08` (called with
/// `(record, 1)`) and clears the matching slot afterwards.
///
/// Three identical blocks, one per slot (`0x80429D5C`, `0x80429D60`,
/// `0x80429D64`). A cleared slot is skipped entirely. The second `beq` in
/// each block (`0x80069C68`, `0x80069C94`, `0x80069CC0`) is dead code: it
/// re-tests the value just proven non-zero and skips only the slot clear.
///
/// # Original
/// - Ghidra: `FUN_80069C50` at `0x80069C50` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069c50_FUN_80069c50.c`
/// - Prologue 16 bytes, `blr` at `0x80069CEC`; real extent `0xA0` = 160 bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `vtable[+0x08](record, 1)` calls (deleting destructors) and three
/// SDA word clears.
///
/// # Safety
/// Each non-null slot must point to a live record of the matching class and
/// `0x80429D5C`/`0x80429D60`/`0x80429D64` must be writable.
///
/// # Confidence
/// high - the three blocks are literal and identical apart from the slot.
pub unsafe fn d_audio_delete_snd_objct_cmn() {
    let first = platform::read_u32(SOUND_HANDLE_80429D5C_E) as usize;
    if first != 0 {
        call_interface_slot(first, 0x08, 1);
        platform::write_u32(SOUND_HANDLE_80429D5C_E, 0);
    }
    let second = platform::read_u32(W97_EFFECT_OWNER_80429D60) as usize;
    if second != 0 {
        call_interface_slot(second, 0x08, 1);
        platform::write_u32(W97_EFFECT_OWNER_80429D60, 0);
    }
    let third = platform::read_u32(W213B_SLOT_80429D64) as usize;
    if third != 0 {
        call_interface_slot(third, 0x08, 1);
        platform::write_u32(W213B_SLOT_80429D64, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80069CF0 - destructor: unregister the timer, then optionally free
// ---------------------------------------------------------------------------

/// Unregisters the record's `+0x64` timer pair, frees the effect record, and
/// then frees the block itself when `flag` is positive.
///
/// The two redundant `beq`s at `0x80069D14` / `0x80069D18` target
/// `0x80069D40`, past both calls, but re-test the `object != 0` condition, so
/// they never fire; the body is therefore "if non-null, unregister then
/// free". The final `flag > 0` test at `0x80069D40` is outside the null gate,
/// so a call with `object == 0` and `flag > 0` still reaches
/// `0x802B9280(0)`; this is preserved literally.
///
/// # Original
/// - Ghidra: `FUN_80069CF0` at `0x80069CF0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069cf0_FUN_80069cf0.c`
/// - Prologue 32 bytes, `blr` at `0x80069D68`; real extent `0x7C` = 124 bytes.
///
/// # Arguments
/// - `object`: the record to tear down, or `0`.
/// - `flag`: signed; the block free runs only when it is `> 0`.
///
/// # Returns
/// `object`, unchanged (`mr r3,r30` before the epilogue).
///
/// # Side effects
/// `0x802DC9A0(object + 0x64, 0x80069A00, 0x14, 0x0E)` and
/// `0x80197380(object, 0)` on the non-null path; `0x802B9280(object)` when
/// `flag > 0`.
///
/// # Safety
/// A non-null `object` must be a live record whose `+0x64` timer pair was
/// registered by `0x80069820`.
///
/// # Confidence
/// high - the argument list, the timer pair and the unconditional-in-null-case
/// free test are literal; the dead branches are noted in prose.
pub unsafe fn d_audio_snd_objct_cmn_emy_c_dtor(object: usize, flag: i32) -> usize {
    if object != 0 {
        // observed 0x80069D30: `bl 0x802DCA98` (__destroy_arr), not the constructor.
        platform::call4(
            0x802D_CA98,
            (object + 0x64) as u32,
            W213B_FN_80069A00 as u32,
            0x14,
            0x0E,
        );
        platform::call2(W92_EFFECT_FREE_80197380, object as u32, 0);
    }
    if flag > 0 {
        platform::call1(DEALLOC_802B9280, object as u32);
    }
    object
}

// ---------------------------------------------------------------------------
// 0x8006A110 - reset the configuration block to its defaults
// ---------------------------------------------------------------------------

/// Resets the halfword to `0x78` and clears the three configuration bytes.
///
/// # Original
/// - Ghidra: `FUN_8006A110` at `0x8006A110` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a110_FUN_8006a110.c`
/// - No prologue; `blr` at `0x8006A128`; real extent `0x1C` = 28 bytes,
///   matching `functions.tsv`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `sth 0x78` to `0x8042792E`, then three `stb 0` to `0x80429D69`,
/// `0x80429D6A`, `0x80429D6B`.
///
/// # Safety
/// The four SDA bytes/words must be writable.
///
/// # Confidence
/// high - five literal stores, nothing else.
pub unsafe fn d_audio_clear_bgm_info() {
    platform::write_u16(W213B_CFG_U16_8042792E, 0x78);
    platform::write_u8(W213B_CFG_BYTE_80429D69, 0);
    platform::write_u8(W213B_CFG_BYTE_80429D6A, 0);
    platform::write_u8(W213B_CFG_BYTE_80429D6B, 0);
}

// ---------------------------------------------------------------------------
// 0x8006A130 - refresh the configuration block
// ---------------------------------------------------------------------------

/// Refreshes the halfword and the three bytes from the UI dispatcher, then
/// applies the packed override word when `0x801021B0` reports one.
///
/// The halfword store is unconditional and is re-written to `0x78` when its
/// low 16 bits are zero (`rlwinm. r0,r3,0,16,31` sets `cr0` on exactly the
/// stored value). Each byte comes from its own accessor, each called with a
/// freshly loaded `*(r13 - 0x51F8)`.
///
/// On the override path the word at `0x803741D0 + 0xA0` is unpacked as
/// `byte1 = w & 0xFF`, `halfword = (w >> 16) & 0xFFFF`,
/// `byte0 = (w >> 8) & 0xFF`; byte 2 keeps its accessor value.
///
/// # Original
/// - Ghidra: `FUN_8006A130` at `0x8006A130` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a130_FUN_8006a130.c`
/// - Prologue 16 bytes, `blr` at `0x8006A1B4`; real extent `0x88` = 136 bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four accessor calls and up to four SDA stores; `0x801021B0()` and a read
/// of `*(0x803741D0) + 0xA0`.
///
/// # Safety
/// `0x8042A488` must hold a live UI dispatcher and `0x803741D0` a live table
/// when `0x801021B0` returns non-zero.
///
/// # Confidence
/// high - the shift/mask triple matches the printed `(short)(w >> 16)`,
/// `(char)(w >> 8)` and `(char)w` exactly.
pub unsafe fn d_audio_update_bgm_info() {
    let value = platform::call1(
        W213B_FN_80196690,
        platform::read_u32(W18_UI_8042A488),
    ) as u16;
    platform::write_u16(W213B_CFG_U16_8042792E, value);
    if value == 0 {
        platform::write_u16(W213B_CFG_U16_8042792E, 0x78);
    }

    platform::write_u8(
        W213B_CFG_BYTE_80429D69,
        platform::call1(
            W213B_FN_80196820,
            platform::read_u32(W18_UI_8042A488),
        ) as u8,
    );
    platform::write_u8(
        W213B_CFG_BYTE_80429D6A,
        platform::call1(
            W213B_FN_80196830,
            platform::read_u32(W18_UI_8042A488),
        ) as u8,
    );
    platform::write_u8(
        W213B_CFG_BYTE_80429D6B,
        platform::call1(
            W213B_FN_801969B0,
            platform::read_u32(W18_UI_8042A488),
        ) as u8,
    );

    if call0_u32(W213B_FN_801021B0) != 0 {
        let packed = GlobW213bTable803741d0::at(W213B_TABLE_803741D0).unk_a0();
        platform::write_u8(W213B_CFG_BYTE_80429D6A, packed as u8);
        platform::write_u16(W213B_CFG_U16_8042792E, (packed >> 16) as u16);
        platform::write_u8(W213B_CFG_BYTE_80429D69, (packed >> 8) as u8);
    }
}

// ---------------------------------------------------------------------------
// 0x8006A1C0 / 0x8006A1F0 - configuration byte readers
// ---------------------------------------------------------------------------

/// Returns configuration byte 0 (`lbz` from `0x80429D69`).
///
/// # Original
/// - Ghidra: `FUN_8006A1C0` at `0x8006A1C0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a1c0_FUN_8006a1c0.c`
/// - No prologue; `blr` at `0x8006A1C4`; real extent 8 bytes.
///
/// # Returns
/// `*(u8 *)0x80429D69`.
///
/// # Safety
/// The SDA byte must be mapped.
///
/// # Confidence
/// high - a single zero-extending byte load.
pub unsafe fn d_audio_get_bgm_beat_trg() -> u8 {
    platform::read_u8(W213B_CFG_BYTE_80429D69)
}

/// Returns configuration byte 1 (`lbz` from `0x80429D6A`).
///
/// # Original
/// - Ghidra: `FUN_8006A1F0` at `0x8006A1F0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a1f0_FUN_8006a1f0.c`
/// - No prologue; `blr` at `0x8006A1F4`; real extent 8 bytes.
///
/// # Returns
/// `*(u8 *)0x80429D6A`.
///
/// # Safety
/// The SDA byte must be mapped.
///
/// # Confidence
/// high - a single zero-extending byte load.
pub unsafe fn d_audio_get_bgm_accent_sign() -> u8 {
    platform::read_u8(W213B_CFG_BYTE_80429D6A)
}

// ---------------------------------------------------------------------------
// 0x8006A200 - "the flag byte overlaps this mask"
// ---------------------------------------------------------------------------

/// Reports whether any bit of `mask` is set in the music flag byte.
///
/// The original is exactly six instructions: `lbz r0,0xffffa6ea(r13)`,
/// `and r3,r0,r3`, then the compiler's canonical `int != 0` expansion
/// (`neg`/`or`/`rlwinm r3,r0,1,31,31`), which leaves `0` or `1` in `r3`.
///
/// # Original
/// - Ghidra: `FUN_8006A200` at `0x8006A200` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a200_FUN_8006a200.c`
/// - `blr` at `0x8006A214`; real extent `0x18` = 24 bytes, matching
///   `functions.tsv`. The export prints the result as
///   `-(flag & param) >> 0x1f`, which is the same sign-bit test.
///
/// # Arguments
/// - `mask`: bit set tested against the flag byte, as an unsigned word.
///
/// # Returns
/// `true` (Rust `bool`, i.e. `0`/`1` in `r3`) when `0x80429D6A & mask != 0`.
///
/// # Side effects
/// None; one byte read.
///
/// # Safety
/// The SDA byte at `0x80429D6A` must be readable (it always is; the controller
/// keeps it in BSS/SDA).
///
/// # Confidence
/// high - the `lbz`, the `and` and the `rlwinm` boolean idiom are literal.
pub unsafe fn d_audio_is_bgm_accent_sign(mask: u32) -> bool {
    // observed 0x8006A200: `lbz r0,0xffffa6ea(r13)` = the `0x80429D6A` flag
    // byte; 0x8006A204: `and r3,r0,r3`; 0x8006A210: `rlwinm r3,r0,1,31,31`.
    (platform::read_u8(W213C_MUSIC_FLAG_80429D6A_C) as u32 & mask) != 0
}

// ---------------------------------------------------------------------------
// 0x8006A230 / 0x8006A240 / 0x8006A250 / 0x8006A260 / 0x8006A270 - accessors
// ---------------------------------------------------------------------------

/// Returns the `u16` music/sequence id.
///
/// # Original
/// - Ghidra: `FUN_8006A230` at `0x8006A230` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a230_FUN_8006a230.c`
/// - `lhz r3,0xffff82ae(r13)` at `0x8006A230`, `blr` at `0x8006A234`; real
///   extent 8 bytes, matching `functions.tsv`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `*(u16 *)0x8042792E` zero-extended into `r3`.
///
/// # Side effects
/// None; one halfword read.
///
/// # Safety
/// `0x8042792E` must be readable.
///
/// # Confidence
/// high - one `lhz` plus `blr`.
pub unsafe fn d_audio_get_bgm_tempo() -> u16 {
    platform::read_u16(W213C_MUSIC_ID_8042792E_C)
}

/// Stores the `u32` companion word.
///
/// # Original
/// - Ghidra: `FUN_8006A240` at `0x8006A240` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a240_FUN_8006a240.c`
/// - `stw r3,0xffff82b0(r13)` at `0x8006A240`, `blr` at `0x8006A244`; real
///   extent 8 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `value`: word stored verbatim at `0x80427930`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word write to `0x80427930`.
///
/// # Safety
/// `0x80427930` must be writable.
///
/// # Confidence
/// high - one `stw` plus `blr`.
pub unsafe fn d_audio_set_main_bgm_no(value: u32) {
    platform::write_u32(W213C_MUSIC_AUX_80427930_C, value)
}

/// Returns the `u32` companion word.
///
/// # Original
/// - Ghidra: `FUN_8006A250` at `0x8006A250` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a250_FUN_8006a250.c`
/// - `lwz r3,0xffff82b0(r13)` at `0x8006A250`, `blr` at `0x8006A254`; real
///   extent 8 bytes, matching `functions.tsv`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `*(u32 *)0x80427930`.
///
/// # Side effects
/// None; one word read.
///
/// # Safety
/// `0x80427930` must be readable.
///
/// # Confidence
/// high - one `lwz` plus `blr`.
pub unsafe fn d_audio_get_main_bgm_no() -> u32 {
    platform::read_u32(W213C_MUSIC_AUX_80427930_C)
}

/// Stores the third state word.
///
/// # Original
/// - Ghidra: `FUN_8006A260` at `0x8006A260` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a260_FUN_8006a260.c`
/// - `stw r3,0xffffa6ec(r13)` at `0x8006A260`, `blr` at `0x8006A264`; real
///   extent 8 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `value`: word stored verbatim at `0x80429D6C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word write to `0x80429D6C`.
///
/// # Safety
/// `0x80429D6C` must be writable.
///
/// # Confidence
/// high - one `stw` plus `blr`. `// inferred:` the role ("third state word") is
/// only an accessor-pair convention; no exported body documents a meaning.
pub unsafe fn d_audio_set_bgm_mode(value: u32) {
    platform::write_u32(W213C_MUSIC_WORD_80429D6C_C, value)
}

/// Returns the third state word.
///
/// # Original
/// - Ghidra: `FUN_8006A270` at `0x8006A270` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a270_FUN_8006a270.c`
/// - `lwz r3,0xffffa6ec(r13)` at `0x8006A270`, `blr` at `0x8006A274`; real
///   extent 8 bytes, matching `functions.tsv`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `*(u32 *)0x80429D6C`.
///
/// # Side effects
/// None; one word read.
///
/// # Safety
/// `0x80429D6C` must be readable.
///
/// # Confidence
/// high - one `lwz` plus `blr`; the only caller,
/// [`d_audio_execute`], tests it against zero.
pub unsafe fn d_audio_get_bgm_mode() -> u32 {
    platform::read_u32(W213C_MUSIC_WORD_80429D6C_C)
}

// ---------------------------------------------------------------------------
// 0x8006A280 - reset the driver, then latch "controller enabled"
// ---------------------------------------------------------------------------

/// Drives the music mode `0` and marks the controller enabled.
///
/// # Original
/// - Ghidra: `FUN_8006A280` at `0x8006A280` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a280_FUN_8006a280.c`
/// - Prologue `stwu r1,-16` + `mfspr r0,LR` + `stw r0,0x14(r1)` (16 bytes),
///   `blr` at `0x8006A2A8`; real extent `0x2C` = 44 bytes, matching
///   `functions.tsv`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the `call1` result (`r3` from `0x8006A6A0`) is unused.
///
/// # Side effects
/// `0x8006A6A0(0)` runs `0x8019B660(sound, 0)` on the `0x8042A4A8` object and
/// stores `0` at `0x80427938`; then `1` is written to `0x80429D7C`.
///
/// # Safety
/// The game-sound object at `0x8042A4A8` must be live (`0x8019B660` uses it).
///
/// # Confidence
/// high - `li r3,0`, the `bl 0x8006A6A0`, `li r0,1` and `stb r0,0xffffa6fc(r13)`
///   are literal.
pub unsafe fn d_audio_boot() {
    // observed 0x8006A288: `li r3,0`; 0x8006A290: `bl 0x8006A6A0`;
    // 0x8006A294/0x8006A298: `li r0,1` + `stb r0,0xffffa6fc(r13)`.
    platform::call1(W213C_SET_MODE_8006A6A0_C, 0);
    platform::write_u8(W213C_CONTROLLER_ON_80429D7C_C, 1);
}

// ---------------------------------------------------------------------------
// 0x8006A2B0 - filter an incoming music request and latch it
// ---------------------------------------------------------------------------

/// Resets the music controller and latches `request` unless the filter rejects
/// it.
///
/// The three tests are unsigned (`cmpli`):
///
/// * `request - 8 <= 3` (i.e. `8..=11`) is accepted immediately;
/// * otherwise `request - 3 <= 1` (i.e. `3..=4`) is accepted immediately;
/// * otherwise `request == 5` is accepted only when the stage mode word
///   `0x80315B98` is *not* `3` (the accepted case falls through to the store,
///   the rejected one returns);
/// * otherwise `request == 0x2C7` is accepted, and every other value returns.
///
/// # Original
/// - Ghidra: `FUN_8006A2B0` at `0x8006A2B0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a2b0_FUN_8006a2b0.c`
/// - Prologue 20 bytes (`stwu`, `mfspr`, `stw r0`, `stw r31`, `mr r31,r3`),
///   `blr` at `0x8006A31C`; real extent `0x70` = 112 bytes, matching
///   `functions.tsv`.
///
/// # Arguments
/// - `request`: incoming request id in `r3`, compared unsigned and stored as a
///   halfword (`sth r31,0xffff82bc(r13)`).
///
/// # Returns
/// Nothing (`r3` is never reloaded before the epilogue).
///
/// # Side effects
/// Always `0x8006A110()` (resets id to `120` and clears the three flag bytes),
/// then conditionally writes the request to `0x8042793C`.
///
/// # Safety
/// The two SDA words and `0x80315B98` must be readable/writable.
///
/// # Confidence
/// high - the two `cmpli`/`bc 4,1` gates, the `5`/`0x2C7` tests and the
/// `0x80315B98 == 3` reject are literal. `// observed:` `0x8006A110` is the reset
/// body (it writes `120` and three zero bytes), which is why the filter runs
/// before every latch.
pub unsafe fn d_audio_request_start_scene(request: u32) {
    platform::call0(W213C_RESET_8006A110_C);
    // observed 0x8006A2C8: `addi r0,r31,-8` + `cmpli cr0,0,r0,3` + `bc 4,1`;
    // 0x8006A2D4: `addi r0,r31,-3` + `cmpli cr0,0,r0,1` + `bc 4,1`.
    if request.wrapping_sub(8) > 3 && request.wrapping_sub(3) > 1 {
        if request == 5 {
            // 0x8006A2FC: `lwz r0,8(0x80315B90)` = `0x80315B98`; `cmpi 3`.
            if platform::read_u32(W98_BONUS_MODE_80315B98) == 3 {
                return;
            }
        } else if request != 0x2C7 {
            return;
        }
    }
    platform::write_u16(W213C_MUSIC_REQUEST_8042793C_C, request as u16);
}

// ---------------------------------------------------------------------------
// 0x8006A320 - per-frame music/driver update
// ---------------------------------------------------------------------------

/// Advances the music state machine: tears down a finished request, follows the
/// probe object's busy byte, and dispatches the UI table's `+0x0C` slot.
///
/// Flow, in order:
///
/// 1. Return at once while the "controller enabled" byte is `0`.
/// 2. When the latched request is not the idle value `0x2EE`
///    (`0x8006A338`: `lhz` + `cmpli cr0,0,r0,0x2EE` + `beq`), tear the sound
///    object down with `0x8019B560(sound)`, and if the *committed* request is
///    `5` **and** the third state word is `0`, call `0x8019BC50(sound, 1)` and
///    then `0x80060700()`. In every case the latched request becomes `0x2EE`.
/// 3. Probe `0x80107850(0x8042A298)` (the byte at `+4`): zero clears the
///    "driver started" latch through `0x80069590`, non-zero sets it through
///    `0x80069580`; each edge fires only once.
/// 4. Tail-dispatch `(*(*(u32 *)0x8042A488)[3])(0x8042A488)` - the third vtable
///    slot of the UI/event table.
///
/// # Original
/// - Ghidra: `FUN_8006A320` at `0x8006A320` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a320_FUN_8006a320.c`
/// - Prologue 16 bytes, `blr` at `0x8006A3E0`; real extent `0xC4` = 196 bytes,
///   matching `functions.tsv`. `0x800E4820` is a bare thunk to this address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing (the indirect call's result is discarded; the original reaches the
/// epilogue through the `0x8006A3D4` tail).
///
/// # Side effects
/// Up to `0x8019B560`, `0x8019BC50`, [`da_py_mng_set_course_in_star_bgm`], `0x80069580` or
/// `0x80069590`, the UI vtable slot `+0x0C`, and writes to `0x8042793C` and
/// `0x80429D70`.
///
/// # Safety
/// The sound object at `0x8042A4A8`, the probe word at `0x8042A298`, the UI
/// table at `0x8042A488` (and its vtable, slot `+0x0C`) must all be live.
///
/// # Confidence
/// high - every branch, both latches and the indirect `lwz`/`lwz`/`mtspr`/
/// `bcctr` chain are literal. `// inferred:` the vtable slot is described only
/// as "the `+0x0C` method of the `0x8042A488` table" - the table is already
/// documented in this file as the UI/event dispatcher.
pub unsafe fn d_audio_execute() {
    // observed 0x8006A32C: `lbz r0,0xffffa6fc(r13)` + `cmpi 0` + `beq` to the
    // epilogue.
    if platform::read_u8(W213C_CONTROLLER_ON_80429D7C_C) == 0 {
        return;
    }
    // observed 0x8006A338: `lhz r0,0xffff82bc(r13)` + `cmpli 0x2EE` + `beq`.
    if platform::read_u16(W213C_MUSIC_REQUEST_8042793C_C) != 0x2EE {
        platform::call1(
            W213C_SOUND_TEARDOWN_8019B560_C,
            platform::read_u32(W74_SOUND_8042A4A8),
        );
        if platform::read_u16(W213C_MUSIC_COMMITTED_80427934_C) == 5 && d_audio_get_bgm_mode() == 0 {
            platform::call2(
                W210_SOUND_SET_8019BC50_A,
                platform::read_u32(W74_SOUND_8042A4A8),
                1,
            );
            da_py_mng_set_course_in_star_bgm();
        }
        platform::write_u16(W213C_MUSIC_REQUEST_8042793C_C, 0x2EE);
    }
    // observed 0x8006A37C: `lwz r3,0xffffac18(r13)` + `bl 0x80107850`;
    // 0x8006A384: `cmpi cr0,3,r3,0`.
    if platform::call1(
        W213C_PROBE_CALL_80107850_C,
        platform::read_u32(W213C_PROBE_8042A298_C),
    ) == 0
    {
        if platform::read_u8(W213C_DRIVER_STARTED_80429D70_C) != 0 {
            platform::write_u8(W213C_DRIVER_STARTED_80429D70_C, 0);
            platform::call0(W213C_DRIVER_STOP_80069590_C);
        }
    } else if platform::read_u8(W213C_DRIVER_STARTED_80429D70_C) == 0 {
        platform::write_u8(W213C_DRIVER_STARTED_80429D70_C, 1);
        platform::call0(W213C_DRIVER_START_80069580_C);
    }
    // observed 0x8006A3C0: `lwz r3,0xffffae08(r13)`; `lwz r12,0(r3)`;
    // `lwz r12,0xc(r12)`; `mtspr 288,r12`; `bcctr 20,0`. `r3` is untouched, so
    // the table pointer is the callee's first (and only) argument.
    let table = platform::read_u32(W18_UI_8042A488) as usize;
    let vtable = GlobalW18Ui8042a488::at(table).unk_0() as usize;
    let method = GlobalW18Ui8042a488Unk0::at(vtable).unk_c() as usize;
    let dispatch = crate::platform::guest_fn!(method, fn(u32));
    dispatch(table as u32);
}

// ---------------------------------------------------------------------------
// 0x8006A3F0 - world point -> normalised scene-rectangle coordinates
// ---------------------------------------------------------------------------

/// Projects one world point into the scene rectangle's normalised space.
///
/// With `scene` = `*(u32 *)0x80429E00` and `edge = 0x80082240(x, scene)` (the
/// left edge, including the callee's wrap adjustment):
///
/// ```text
/// cx = edge + 0.5f * scene[0x40]                       // horizontal centre
/// cy = 0x800B30E0() = scene[0x3C] - 0.5f * scene[0x44] // vertical centre
/// out[0] = 2.0f * (x - cx) / scene[0x40]
/// out[1] = 2.0f * (y - cy) / scene[0x44]
/// ```
///
/// so `out` spans `-1..=1` across the rectangle; the constant scales are `0.5f`
/// (`0x8042BBFC`) and `2.0f` (`0x8042BC00`).
///
/// # Original
/// - Ghidra: `FUN_8006A3F0` at `0x8006A3F0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a3f0_FUN_8006a3f0.c`
/// - Prologue `stwu r1,-64` + `mfspr`/`stw` + `stfd`/`psq_st` pairs (64 bytes),
///   `blr` at `0x8006A4A0`; real extent `0xB4` = 180 bytes, matching
///   `functions.tsv`. The export's `ldexpf`/`unaff_GQR0` noise is the
///   decompiler failing on the paired-single spill `psq_st f31,0x38(r1),0,0`.
///
/// # Arguments
/// - `out`: two-float destination (written `+0x0` then `+0x4`).
/// - `point`: two-float source read from `+0x0` and `+0x4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two float stores through `out` plus the two callees; no global writes.
///
/// # Safety
/// `out` must be a writable two-float block, `point` readable, the scene object
/// at `0x80429E00` live through `+0x44`, and both callees must accept the
/// `f32`/`u32` shapes above.
///
/// # Confidence
/// high - the operand order (`fsubs`, `fmuls`, `fdivs`) and both constants are
/// literal; `// observed:` `0x80082240` uses `fmr f29,f1`/`fadds` and returns
/// `f30` in `f1`, and `0x800B30E0` is
/// `scene[0x3C] - scene[0x44] * 0.5f`, which pins the "centre" reading of the
/// two subtractions.
pub unsafe fn d_audio_cvt_snd_objct_pos(out: usize, point: usize) {
    // observed 0x8006A424: `lwz r31,0xffffa780(r13)` = the `0x80429E00` scene;
    // 0x8006A428/0x8006A438: `lfs` of `scene+0x40` (width) and `scene+0x44`.
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let width = GlobalW22Scene80429e00::at(scene).unk_40();
    let height = GlobalW22Scene80429e00::at(scene).unk_44();
    // observed 0x8006A3F8: `lfs f1,0(r4)`; 0x8006A42C: `mr r3,r31`;
    // 0x8006A430: `bl 0x80082240`.
    let x = read_f32(point);
    let y = RecDAudioCvtSndObjctPosPoint::at(point).unk_4();
    let edge = w213c_call_f32_owner(W213C_EDGE_QUERY_80082240_C, x, scene as u32);
    // observed 0x8006A434/0x8006A43C/0x8006A440: `f0 = 0.5f * scene[0x40]`,
    // `f31 = edge + f0`.
    let centre_x = edge + W213C_HALF_C * width;
    // observed 0x8006A444: `bl 0x800B30E0`; the result arrives in `f1`.
    let centre_y = w213c_call0_f32(W213C_VERTICAL_CENTRE_800B30E0_C);
    // observed 0x8006A45C..0x8006A474: `f0 = 2.0f * (x - centre_x) / scene[0x40]`
    // stored at `out+0`, then `f1 = 2.0f * (y - centre_y) / scene[0x44]` at
    // `out+4`. The compiler keeps both divisions until the very end.
    write_f32(out, W213C_TWO_C * (x - centre_x) / width);
    crate::game::layouts::RecDAudioCvtSndObjctPosOut::at(out as usize).set_unk_4( W213C_TWO_C * (y - centre_y) / height);
}

// ---------------------------------------------------------------------------
// 0x8006A4B0 - project a world point to the scene's normalised screen space
// ---------------------------------------------------------------------------

/// Projects the two-float point at `src` through the current scene and writes
/// the two-float result at `dst`.
///
/// Callers keep a two-word stack record for `dst` and pass the actor's world
/// position at `+0xAC`, which is why the rest of the crate describes this body
/// as a "two-word record builder". The arithmetic is:
///
/// ```text
/// scene = *(0x80429E00)
/// sx    = scene->0x40
/// sy    = scene->0x44
/// xoff  = 0x80082240(x, scene) + *(0x8042BBFC) * sx
/// yctr  = scene->0x3C - sy * *(0x8042C578)
/// k     = *(0x8042BC00)
/// dst[0] = k * (x - xoff) / sx
/// dst[1] = k * (y - yctr) / sy
/// ```
///
/// # Original
/// - Ghidra: `FUN_8006A4B0` at `0x8006_A4B0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a4b0_FUN_8006a4b0.c`
///
/// # Arguments
/// - `dst`: writable two-`f32` record.
/// - `src`: readable two-`f32` world point.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `f32` stores at `dst`, plus whatever `0x80082240` /
/// `0x800B30E0` do.
///
/// # Safety
/// `dst` must be writable for eight bytes, `src` readable for eight bytes,
/// and the scene pointer at [`W22_SCENE_80429E00`] must be live.
///
/// # Confidence
/// medium - the instruction stream is literal, but the meanings of the four
/// SDA floats and of the `0x80082240`/`0x800B30E0` queries are inferred from
/// their use here (`// unknown:` values).
pub unsafe fn d_audio_cvt_snd_objct_pos_8006a4b0(dst: usize, src: usize) {
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let x = read_f32(src);
    let sx = GlobalW22Scene80429e00::at(scene).unk_40();

    let projected = w213d_call_f32_owner(FN_80082240_D, x, scene as u32);
    let sy = GlobalW22Scene80429e00::at(scene).unk_44();
    let xoff = projected + read_f32(F32_8042BBFC_D) * sx;
    let yctr = w213d_call0_f32(FN_800B30E0_D);

    let y = crate::game::layouts::RecDAudioCvtSndObjctPos8006a4b0Src::at(src as usize).unk_4();
    let k = read_f32(F32_8042BC00_D);
    crate::game::layouts::RecDAudioCvtSndObjctPos8006a4b0Dst::at(dst as usize).set_unk_4( k * (y - yctr) / sy);
    write_f32(dst, k * (x - xoff) / sx);
}

// ---------------------------------------------------------------------------
// 0x8006A5E0 - build the swapped two-float pair and install it
// ---------------------------------------------------------------------------

/// Builds `(a, b)` and its swap `(b, a)` from the two SDA floats at
/// `0x8042BC10` and `0x8042BBF8`, then passes both records to `0x800F9EA0`.
///
/// # Original
/// - Ghidra: `FUN_8006A5E0` at `0x8006_A5E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a5e0_FUN_8006a5e0.c`
///
/// # Arguments
/// - `a`, `b`: forwarded unchanged as the first two arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x800F9EA0` with two stack records; it also stores the two
/// constants in those records.
///
/// # Safety
/// The four SDA words must be readable and `0x800F9EA0` must be callable.
///
/// # Confidence
/// medium - every store and argument register is literal; what `0x800F9EA0`
/// does with the two vectors is outside this lane.
pub unsafe fn d_audio_cvt_snd_objct_pos_cs(a: u32, b: u32) {
    let p = read_f32(F32_8042BC10_D);
    let q = read_f32(F32_8042BBF8_D);
    let first = crate::platform::GuestLocal::new( [p, q]);
    let second = crate::platform::GuestLocal::new( [q, p]);
    platform::call4(
        FN_800F9EA0_D,
        a,
        b,
        first.as_ptr() as u32,
        second.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8006A620 - publish a state and re-trigger a `5 -> 5` transition
// ---------------------------------------------------------------------------

/// Publishes a new player state, except for the sentinel `0x2EE`.
///
/// When the state changes it first asks `0x80069610` for an id and, if that id
/// is non-zero, forwards it to [`d_audio_fun_8006a6a0`]. A move from state `5` to state
/// `5` is a re-trigger: it reads the pair produced by `0x8006A250` /
/// `0x8006A270` and calls [`d_audio_prepare_game_bgm`] with the second argument reduced to
/// "`0x8006A270` returned non-zero".
///
/// # Original
/// - Ghidra: `FUN_8006A620` at `0x8006_A620` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a620_FUN_8006a620.c`
///
/// # Arguments
/// - `state`: new state; the low halfword is what gets published.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - [`d_audio_fun_8006a6a0`] when `0x80069610` returns non-zero,
/// - [`d_audio_prepare_game_bgm`] on the `5 -> 5` edge,
/// - writes the halfword at [`DAT_80427934_D`].
///
/// # Safety
/// The sound globals used by the callees must be live.
///
/// # Confidence
/// medium - the branch and the `(b != 0)` reduction are literal; `0x2EE` and
/// state `5` are unnamed magic states.
pub unsafe fn d_audio_set_next_scene(state: u32, mode: u32) {
    if state == 0x2EE {
        return;
    }

    // observed: `r3` (the scene) and `r4` pass straight through to 0x80069610.
    let id = crate::platform::call2(FN_80069610_D, state, mode);
    if id != 0 {
        crate::platform::in_frame(0x8006_A6A0, || d_audio_fun_8006a6a0(id));
    }

    if platform::read_u16(DAT_80427934_D) == 5 && state == 5 {
        let a = call0_u32(FN_8006A250_D);
        let b = call0_u32(FN_8006A270_D);
        d_audio_prepare_game_bgm(a, (b != 0) as u32);
    }

    platform::write_u16(DAT_80427934_D, state as u16);
}

// ---------------------------------------------------------------------------
// 0x8006A6A0 - publish the current sound id
// ---------------------------------------------------------------------------

/// Stores `id` as the current sound id and forwards it to the sound object's
/// selection entry `0x8019B660`.
///
/// # Original
/// - Ghidra: `FUN_8006A6A0` at `0x8006_A6A0` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a6a0_FUN_8006a6a0.c`
///
/// # Arguments
/// - `id`: sound id to publish.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8019B660(*(0x8042A4A8), id)` and a store at [`DAT_80427938_D`].
///
/// # Safety
/// [`W74_SOUND_8042A4A8`] must hold a live sound object.
///
/// # Confidence
/// high - two explicit operations, no hidden branch.
pub unsafe fn d_audio_fun_8006a6a0(id: u32) {
    let sound = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call2(FN_8019B660_D, sound, id);
    platform::write_u32(DAT_80427938_D, id);
}

// ---------------------------------------------------------------------------
// 0x8006A6F0 - open the sound descriptor and keep its handle
// ---------------------------------------------------------------------------

/// Opens the eight-byte descriptor at `0x8006A6E0` against the current sound
/// id and stores the returned handle, then reports success.
///
/// # Original
/// - Ghidra: `FUN_8006A6F0` at `0x8006_A6F0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a6f0_FUN_8006a6f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// `0x8016B950(0x8006A6E0, &0x80427938)` and a store at
/// [`DAT_80429D80_D`].
///
/// # Safety
/// The descriptor at [`DAT_8006A6E0_D`] must be valid.
///
/// # Confidence
/// medium - the call and stores are literal, but both the descriptor's content
/// and the handle's type are unknown; the caller's `1` is explicit in the
/// instruction stream.
pub unsafe fn d_audio_load_scene_snd() -> u32 {
    let handle = platform::call2(FN_8016B950_D, DAT_8006A6E0_D as u32, DAT_80427938_D as u32);
    platform::write_u32(DAT_80429D80_D, handle);
    1
}

// ---------------------------------------------------------------------------
// 0x8006A730 - two-argument sound command forwarder
// ---------------------------------------------------------------------------

/// Tail-forwards `(a, b)` to the sound object's command entry `0x8019B880`.
///
/// # Original
/// - Ghidra: `FUN_8006A730` at `0x8006_A730` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a730_FUN_8006a730.c`
///
/// # Arguments
/// - `a`, `b`: forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8019B880(*(0x8042A4A8), a, b)`.
///
/// # Safety
/// [`W74_SOUND_8042A4A8`] must hold a live sound object.
///
/// # Confidence
/// high - the four register moves and the tail branch are the whole body.
pub unsafe fn d_audio_prepare_game_bgm(a: u32, b: u32) {
    let sound = platform::read_u32(W74_SOUND_8042A4A8);
    platform::call3(FN_8019B880_D, sound, a, b);
}

// ---------------------------------------------------------------------------
// 0x8006A760 - release a finished handle and report the idle state
// ---------------------------------------------------------------------------

/// Releases the open descriptor when its `+0x08` byte is set, then reports
/// whether the sound object still has an active source.
///
/// # Original
/// - Ghidra: `FUN_8006A760` at `0x8006_A760` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a760_FUN_8006a760.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when there is no open handle and `0x8019B9F0(sound)` is non-zero,
/// else `0`.
///
/// # Side effects
/// May call `0x8016B7E0(handle)` and zero [`DAT_80429D80_D`].
///
/// # Safety
/// A non-null handle must be readable at `+0x08`.
///
/// # Confidence
/// high - the two tests and the returned `0`/`1` are literal. Note that
/// `0x8019B9F0` is a constant `li r3,1; blr`, so the second test always
/// succeeds today; the call is still reproduced.
pub unsafe fn d_audio_is_loaded_scene_snd() -> u32 {
    let handle = platform::read_u32(DAT_80429D80_D) as usize;
    if handle != 0 && GlobalDat80429d80D::at(handle).unk_8() != 0 {
        platform::call1(FN_8016B7E0_D, handle as u32);
        platform::write_u32(DAT_80429D80_D, 0);
    }

    let mut result = 0;
    if platform::read_u32(DAT_80429D80_D) == 0 {
        let sound = platform::read_u32(W74_SOUND_8042A4A8);
        if platform::call1(FN_8019B9F0_D, sound) != 0 {
            result = 1;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8006A7D0 - set one request bit
// ---------------------------------------------------------------------------

/// Sets bit `index` of the request-mask byte.
///
/// # Original
/// - Ghidra: `FUN_8006A7D0` at `0x8006_A7D0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a7d0_FUN_8006a7d0.c`
///
/// # Arguments
/// - `index`: bit number. The PowerPC `slw` uses the low six bits of the
///   count and yields zero for counts `>= 32`, which the body reproduces; the
///   result is then masked to eight bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-write of [`DAT_80429D84_D`].
///
/// # Safety
/// The mask byte must be writable.
///
/// # Confidence
/// high - `1 << index`, masked to a byte, ORed into the global.
pub unsafe fn d_audio_pause_move(index: u32) {
    let mask = platform::read_u8(DAT_80429D84_D);
    let shift = index & 0x3F;
    let bit = if shift < 32 { (1u32 << shift) as u8 } else { 0 };
    platform::write_u8(DAT_80429D84_D, mask | bit);
}

// ---------------------------------------------------------------------------
// 0x8006A7F0 - clear one request bit
// ---------------------------------------------------------------------------

/// Clears bit `index` of the request-mask byte.
///
/// # Original
/// - Ghidra: `FUN_8006A7F0` at `0x8006_A7F0` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a7f0_FUN_8006a7f0.c`
///
/// # Arguments
/// - `index`: bit number, same `slw` low-six-bit shift as [`d_audio_pause_move`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-write of [`DAT_80429D84_D`].
///
/// # Safety
/// The mask byte must be writable.
///
/// # Confidence
/// high - the `nor`/`and` pair is exactly `mask & !(1 << index)`.
pub unsafe fn d_audio_pause_off_move(index: u32) {
    let mask = platform::read_u8(DAT_80429D84_D);
    let shift = index & 0x3F;
    let bit = if shift < 32 { (1u32 << shift) as u8 } else { 0 };
    platform::write_u8(DAT_80429D84_D, mask & !bit);
}

// ---------------------------------------------------------------------------
// 0x8006A830 - the per-frame request/pause state machine
// ---------------------------------------------------------------------------

/// One frame of the sound request machine: tracks the two-frame edge history,
/// accepts a new non-empty request when idle, enters the paused state on bit
/// `2`, and drops the request (or leaves the pause) when the transition
/// predicate reports completion.
///
/// The mask halves are:
///
/// * bit `1` (`0x2`) = pause request,
/// * bits `0`, `1` and `3` (`0xB`) = the request payload.
///
/// # Original
/// - Ghidra: `FUN_8006A830` at `0x8006_A830` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a830_FUN_8006a830.c`
///
/// # Arguments
/// - `flags`: incoming request word. Bit `2` is forced on when the game-mode
///   object's `+0x1D0` equals `2`, and the whole word is reduced to `0xB`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - may call `0x8019C670` / `0x8019C730` on the enable edge,
/// - may call `0x8019C7F0` / `0x8019C880` with the request mask,
/// - may call `0x800695F0` / `0x80069600` for the pause state,
/// - one `0x80195380(object, 0x7F, 1)` on entering the pause,
/// - updates the three mask bytes and the request words.
///
/// # Safety
/// The sound object, the mode object and the SDA bytes must be live.
///
/// # Confidence
/// medium - every branch is literal, but the flag semantics (request bit
/// layout and what `0x8006A9A0` checks) are inferred from this body.
pub unsafe fn d_audio_set_pause(mut flags: u32) {
    if platform::read_u8(DAT_80429D86_D) == 0 {
        if platform::read_u8(DAT_80429D85_D) != 0 {
            platform::call1(FN_8019C670_D, platform::read_u32(W74_SOUND_8042A4A8));
        }
    } else if platform::read_u8(DAT_80429D85_D) == 0 {
        platform::call1(FN_8019C730_D, platform::read_u32(W74_SOUND_8042A4A8));
    }

    platform::write_u8(DAT_80429D86_D, platform::read_u8(DAT_80429D85_D));
    platform::write_u8(DAT_80429D85_D, platform::read_u8(DAT_80429D84_D));

    let mode = call0_u32(FN_80109340_D) as usize;
    if RecDAudioSetPauseMode::at(mode).unk_1d0() == 2 {
        flags |= 8;
    }

    let request = flags & 0xB;
    if (flags & 2) == 0 {
        if platform::read_u32(DAT_80429D74_D) == 0 {
            platform::write_u32(DAT_80429D78_D, 0);
            if request != 0 {
                platform::write_u32(DAT_80429D74_D, request);
                platform::call1(FN_8019C7F0_D, platform::read_u32(W74_SOUND_8042A4A8));
            }
        }
    } else if platform::read_u8(DAT_80429D71_D) == 0 {
        platform::write_u8(DAT_80429D71_D, 1);
        platform::call0(FN_800695F0_D);
        platform::call3(
            FN_80195380_D,
            platform::read_u32(W92_EFFECT_TABLE_8042A488),
            0x7F,
            1,
        );
    }

    if platform::read_u8(DAT_80429D71_D) == 0 {
        if platform::read_u32(DAT_80429D74_D) != 0
            && call0_u32(FN_8006A9A0_D) != 0
            && request == 0
        {
            platform::write_u32(DAT_80429D74_D, 0);
            if platform::read_u32(DAT_80429D78_D) == 0 {
                platform::call1(FN_8019C880_D, platform::read_u32(W74_SOUND_8042A4A8));
            }
        }
    } else if call0_u32(FN_8006A9A0_D) != 0 && (flags & 2) == 0 {
        platform::write_u8(DAT_80429D71_D, 0);
        platform::call0(FN_80069600_D);
    }
}

// ---------------------------------------------------------------------------
// 0x8006A9A0 - "the game sound has nothing queued"
// ---------------------------------------------------------------------------

/// Reports whether the game-sound object is idle.
///
/// The whole body is `lwz r3,-0x51D8(r13)` followed by `b 0x8019D420`: the
/// sound pointer is loaded from SDA and the callee's `r3` becomes this
/// function's result, so there is no `blr` here at all.
///
/// # Original
/// - Ghidra: `FUN_8006A9A0` at `0x8006A9A0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006a9a0_FUN_8006a9a0.c`
/// - observed: `0x8006A9A0: 806DAE28 lwz r3,-0x51D8(r13)` and
///   `0x8006A9A4: 48132A7C b 0x8019D420`; the next entry starts at
///   `0x8006A9A8`, so the 8-byte table size is the real extent.
///
/// # Arguments
/// None. The argument is the SDA pointer [`W74_SOUND_8042A4A8`]
/// (`r13 - 0x51D8` with `r13 = 0x8042F680`, i.e. `0x8042A4A8`).
///
/// # Returns
/// `1` when the sound object reports no pending work, `0` otherwise; see
/// [`crate::audio::ax::snd_scene_mgr_is_prepare_pause_snd`], which returns `1` for
/// `(*(u8 *)(sound + 0x30) & 0xFE) == 0` and otherwise inverts the
/// `0x801963B0(r13 - 0x51F8)` probe.
///
/// # Side effects
/// Whatever the callee does; the caller `0x8006A830` uses the result as one of
/// the conditions before it stops an animation.
///
/// # Safety
/// `0x8042A4A8` must hold a live game-sound object.
///
/// # Confidence
/// high - both words are literal and the entry's extent is exactly 8 bytes,
/// so the missing `blr` is the expected tail-call shape.
pub unsafe fn d_audio_is_prepare_pause_snd() -> u32 {
    crate::audio::ax::snd_scene_mgr_is_prepare_pause_snd(platform::read_u32(W74_SOUND_8042A4A8))
}
