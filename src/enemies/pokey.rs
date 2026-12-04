//! `daEnSanbo_c`: 31 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Initialises the parent's speeds, height offset and the `+0x58C` limit block
/// from the live-slot count.
///
/// The side speed comes from the `0x80B315E0` `(left, right)` pair table, the
/// `+0xD4` height is `8 * live`, and `+0x590` is `4096 * (12 + 16 * (live - 1))`
/// stored as an integer. The five-word block is then handed to `0x8006D090`.
///
/// # Original
/// - Ghidra: `FUN_80afbbe0` at `0x80AFBBE0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbbe0_FUN_80afbbe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0xD0..+0xD8`, `+0x58C..+0x598` and calls the
/// five-argument binder `0x8006D090`.
///
/// # Safety
/// `actor` must be writable and the binder callable.
///
/// # Confidence
/// medium - the arithmetic, the pair table and the binder are literal; the
/// speed-pair role is inferred from the two-sided table layout.
pub unsafe fn fn_80afbbe0(actor: usize) {
    let count = fn_80afa480(actor);
    let span = read_f32(crate::platform::rel(W103_DAT_80B31704))
        + read_f32(crate::platform::rel(W103_DAT_80B31634)) * (count.wrapping_sub(1) as i32 as f32);
    let side = platform::read_u8(actor + 0x348) as usize;
    let speed = read_f32(
        crate::platform::rel(W103_DAT_80B315E0) + side * 4 + count.wrapping_sub(1) as usize * 8,
    );

    let zero = read_f32(crate::platform::rel(W103_DAT_80B3163C));
    write_f32(actor + 0xE8, speed);
    write_f32(actor + 0xEC, zero);
    write_f32(actor + 0xF0, zero);
    write_f32(actor + 0xD0, zero);
    write_f32(actor + 0xD4, read_f32(crate::platform::rel(W103_DAT_80B31690)) * (count as i32 as f32));
    write_f32(actor + 0xD8, zero);

    platform::write_u32(actor + 0x58C, 0xC1);
    platform::write_i32(actor + 0x590, (read_f32(crate::platform::rel(W103_DAT_80B31700)) * span) as i32);
    platform::write_u32(actor + 0x594, 0x4000);
    platform::write_u32(actor + 0x598, 0x8000);
    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(W103_DAT_80B315D0) as u32,
        0,
        (actor + 0x58C) as u32,
    );
}

/// Frame step of the `Move` state.
///
/// The step first runs the two base updates. While the actor is neither on the
/// ground nor in base state `3` it turns around: the side byte flips, the
/// `+0xE8` speed is negated and `+0xB8` is copied into `+0xAC`; otherwise it
/// clears `+0xEC` and spawns `Wm_en_sanbosmoke`. It then arms the
/// `+0x534`/`+0x36D` "damaged" latch (raising the `+0x174` counter to `100`
/// when it is empty), refreshes the sand columns and flips once more if the
/// physics probe reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80afbd00` at `0x80AFBD00` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbd00_FUN_80afbd00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes the side byte, the three speed words, `+0xAC`, `+0x534`, `+0x36D`
/// and the shared `+0x174` counter; spawns one smoke effect and refreshes the
/// sand columns.
///
/// # Safety
/// The actor, its `+0x1EC` controller and the `+0x59C` effect holder must be
/// live.
///
/// # Confidence
/// medium - every branch, call and store is literal; the flag roles at
/// `+0x36D`/`+0x534` and the two base calls are inferred.
pub unsafe fn fn_80afbd00(actor: usize) {
    call1(FN_800955F0, actor as u32);
    call1(FN_8006CDE0, actor as u32);

    let mut turned = false;
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) == 0
        && (call1(FN_80070720, (actor + 0x1EC) as u32) as u16) != 3
    {
        turned = true;
        let side = platform::read_u8(actor + 0x348) ^ 1;
        platform::write_u8(actor + 0x348, side);
        write_f32(actor + 0xE8, -read_f32(actor + 0xE8));
        platform::write_u32(actor + 0xAC, platform::read_u32(actor + 0xB8));
    } else {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W103_DAT_80B3163C)));
        let mut position = crate::platform::GuestLocal::new( [
            read_f32(actor + 0xAC),
            read_f32(actor + 0xB0),
            read_f32(actor + 0xB4),
        ]);
        let holder = actor + 0x59C;
        let vtable = platform::read_u32(holder) as usize;
        call6(
            platform::read_u32(vtable + 0xA0) as usize,
            holder as u32,
            crate::platform::rel(W103_STR_WM_EN_SANBOSMOKE) as u32,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    if platform::read_u8(actor + 0x534) == 0 {
        platform::write_u8(actor + 0x36D, 2);
        if call1(FN_8006A200, 1) != 0 {
            let counters = platform::read_u32(W103_DAT_80429F10) as usize;
            if platform::read_i32(counters + 0x174) < 1 {
                platform::write_i32(counters + 0x174, 100);
            }
            platform::write_u8(actor + 0x534, 1);
            // observed: the export prints the live r3 as an argument.
            platform::in_frame(crate::platform::rel(0x80AF_B940u32), || fn_80afb940(actor));
            platform::write_u8(actor + 0x36D, 3);
        }
    } else {
        platform::write_u8(actor + 0x36D, 3);
    }

    platform::in_frame(crate::platform::rel(0x80AF_BAE0u32), || fn_80afbae0(actor));

    if !turned && call2(FN_8006FA40, (actor + 0x1EC) as u32, 0) != 0 {
        let side = platform::read_u8(actor + 0x348) ^ 1;
        platform::write_u8(actor + 0x348, side);
        write_f32(actor + 0xE8, -read_f32(actor + 0xE8));
    }
}

/// Frame step of the `Damage`/`Vacume` family.
///
/// While the actor is on the ground or in base state `3` the `+0xEC` speed is
/// cleared. The step then refreshes the sand columns; when
/// [`fn_80afb7f0`] reports that no child answered the name test, the parent and
/// every live child are switched to the `0x80B77DB8` / `0x80B77F88` states.
///
/// # Original
/// - Ghidra: `FUN_80afbeb0` at `0x80AFBEB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbeb0_FUN_80afbeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes `+0xEC`, may switch the parent state and one state per child.
///
/// # Safety
/// The actor, its controller and every child vtable must be live.
///
/// # Confidence
/// medium - the branch, the walk and both state descriptors are literal; the
/// descriptor names are `// unknown:`.
pub unsafe fn fn_80afbeb0(actor: usize) {
    call1(FN_800955F0, actor as u32);
    call1(FN_8006CDE0, actor as u32);

    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0
        || (call1(FN_80070720, (actor + 0x1EC) as u32) as u16) == 3
    {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(W103_DAT_80B3163C)));
    }

    platform::in_frame(crate::platform::rel(0x80AF_BAE0u32), || fn_80afbae0(actor));

    if platform::in_frame(crate::platform::rel(0x80AF_B7F0u32), || fn_80afb7f0(actor)) != 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W103_STATE_80B77DB8) as u32,
        );
        let mut node = call1(FN_801625B0, actor as u32) as usize;
        while node != 0 {
            if platform::read_u16(node + 8) == 0x93
                && platform::read_u32(node + 0x5D0) != 0
            {
                let vtable = platform::read_u32(node + 0x60) as usize;
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    node as u32,
                    crate::platform::rel(W103_STATE_80B77F88) as u32,
                );
            }
            node = call1(W103_FN_801625D0, node as u32) as usize;
        }
    }
}

/// Frame step that reacts to the contact kind recorded in the attack block.
///
/// When `+0x428` is non-negative the step emits a damage effect: kinds below
/// `4` use `0x800E20A0`, kind `0x32` uses `0x800E23C0`, both with the offsets
/// `0.0`/`24.0`. The step then walks every live child and rewrites its
/// `+0x608` slot count through `0x80AFD590`.
///
/// # Original
/// - Ghidra: `FUN_80afbff0` at `0x80AFBFF0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbff0_FUN_80afbff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Emits one damage effect and calls the untranslated slot writer once per
/// live child.
///
/// # Safety
/// The actor, the effect manager word at `0x8042A050` and every child must be
/// live.
///
/// # Confidence
/// medium - the two branches and the count loop are literal; the kind values
/// are `// inferred:` from the `+0x431` byte written by [`fn_80afb3d0`].
pub unsafe fn fn_80afbff0(actor: usize) {
    if platform::read_i32(actor + 0x428) >= 0 {
        let kind = platform::read_u8(actor + 0x431);
        let manager = platform::read_u32(W103_DAT_8042A050);
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // the callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        if kind < 4 {
            call6_f64x2(
                FN_800E20A0,
                read_f32(W103_DAT_8042CC88) as f64,
                read_f32(W103_DAT_8042CC8C) as f64,
                manager,
                actor as u32,
                platform::read_u32(actor + 0x428),
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call5_f64x2(
                FN_800E23C0,
                read_f32(crate::platform::rel(W103_DAT_80B3163C)) as f64,
                read_f32(crate::platform::rel(W103_DAT_80B31708)) as f64,
                manager,
                actor as u32,
                platform::read_u32(actor + 0x428),
            );
        }
    }

    let mask = platform::read_u32(actor + 0x528);
    let mut node = call1(FN_801625B0, actor as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93
            && platform::read_u32(node + 0x5D0) != 0
        {
            let slot = platform::read_i32(node + 0x604);
            let mut live = 0i32;
            let mut bit = 1u32;
            let mut remaining = slot;
            while remaining > 0 {
                if mask & bit != 0 {
                    live += 1;
                }
                bit <<= 1;
                remaining -= 1;
            }
            call2(crate::platform::rel(W103_FN_80AFD590), node as u32, live as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Retires the parent once its last child is gone.
///
/// # Original
/// - Ghidra: `FUN_80afc110` at `0x80AFC110` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc110_FUN_80afc110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Calls `0x80064D10(actor, 1)` when no child of kind `0x93` is alive.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// medium - the guard and the retire call are literal; the call's role is
/// inferred from its use in [`fn_80afc190`].
pub unsafe fn fn_80afc110(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80AF_B8A0u32), || fn_80afb8a0(actor)) != 0 {
        call2(FN_80064D10, actor as u32, 1);
    }
}

/// Snaps the parent onto the slot-`0` child, then retires it when that child is
/// gone.
///
/// # Original
/// - Ghidra: `FUN_80afc190` at `0x80AFC190` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc190_FUN_80afc190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Copies `+0xAC..+0xB4` from the child whose slot index is `0`, then calls
/// `0x80064D10(actor, 1)` when no child of kind `0x93` is alive.
///
/// # Safety
/// The actor list must be well formed and `actor` writable.
///
/// # Confidence
/// medium - the copy, the slot test and the retire call are literal; the
/// position role of `+0xAC..+0xB4` is the file-wide convention.
pub unsafe fn fn_80afc190(actor: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, actor as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 && platform::read_i32(node + 0x604) == 0 {
            platform::write_u32(actor + 0xAC, platform::read_u32(node + 0xAC));
            platform::write_u32(actor + 0xB0, platform::read_u32(node + 0xB0));
            platform::write_u32(actor + 0xB4, platform::read_u32(node + 0xB4));
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    if platform::in_frame(crate::platform::rel(0x80AF_B8A0u32), || fn_80afb8a0(actor)) != 0 {
        call2(FN_80064D10, actor as u32, 1);
    }
}


/// Allocating constructor of the `0x800`-byte sibling actor.
///
/// The constructor installs the class vtable `0x80B64CB8`, two embedded
/// helpers at `+0x59C` (vtable `0x8032989C`, armed through slot `+0x98`) and
/// `+0x6D4` (vtable `0x80329958`), and clears the `+0x6B0..+0x6C0` and
/// `+0x7E8..+0x7F8` state words.
///
/// # Original
/// - Ghidra: `FUN_80af9ef0` at `0x80AF9EF0` (212 bytes)
/// - Extent: `stwu` prologue at `0x80AF9EF0` to the final `blr` at
///   `0x80AF9FC0`, 212 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ef0_FUN_80af9ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - none.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x800` bytes and initialises both embedded helpers.
///
/// # Safety
/// Must run with the allocator (`0x801628C0`) available.
///
/// # Confidence
/// high - the allocation size, every offset and both helper vtables are
/// literal.
pub unsafe fn fn_80af9ef0() -> usize {
    let this = call1(FN_801628C0, 0x800) as usize;
    if this != 0 {
        call1(FN_80094E80, this as u32);
        platform::write_u32(this + 0x60, crate::platform::rel(EN88_VT_80B64CB8) as u32);
        call1(FN_802D7AA0, (this + 0x59C) as u32);
        platform::write_u32(this + 0x6B0, 0);
        platform::write_u32(this + 0x6B4, 0);
        platform::write_u8(this + 0x6B8, 0);
        platform::write_u8(this + 0x6B9, 0);
        platform::write_u32(this + 0x6BC, 0);
        platform::write_u32(this + 0x6C0, 0);
        platform::write_u32(this + 0x59C, EN88_WORD_8032989C as u32);
        let helper_vtable = platform::read_u32(this + 0x59C) as usize;
        let helper_init = platform::read_u32(helper_vtable + 0x98) as usize;
        call1(helper_init, (this + 0x59C) as u32);
        call1(FN_802D7AA0, (this + 0x6D4) as u32);
        platform::write_u32(this + 0x6D4, EN88_WORD_80329958 as u32);
        platform::write_u32(this + 0x7E8, 0);
        platform::write_u32(this + 0x7EC, 0);
        platform::write_u8(this + 0x7F0, 0);
        platform::write_u8(this + 0x7F1, 0);
        platform::write_u32(this + 0x7F4, 0);
        platform::write_u32(this + 0x7F8, 0);
    }
    this
}

/// Spawns the whole `daEnSanboEl_c` ladder for a parent entering its move
/// state.
///
/// The child count is `+0x524`. The first child is placed at
/// `(x, y + 16 * (count - 1), z + 16 * count)`; every later child steps `16.0`
/// down on both `y` and `z`. Each spawn is tagged `(side << 4) | index` with
/// the `+0x348` side byte, which is how the child later recovers its slot.
///
/// # Original
/// - Ghidra: `FUN_80afa2e0` at `0x80AFA2E0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa2e0_FUN_80afa2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnSanbo_c` parent with the slot table at `+0x524`/`+0x528`.
///
/// # Returns
/// `1` when all slots were spawned, `0` as soon as one spawn fails.
///
/// # Side effects
/// Creates `+0x524` actors and advances the engine actor list.
///
/// # Safety
/// `actor` must be writable and the spawner `0x80064680` must be usable.
///
/// # Confidence
/// medium - the loop, the tag and the `16.0` ladder are literal; the first
/// spawner argument `0x93` is only `// inferred:` to be the child kind.
pub unsafe fn fn_80afa2e0(actor: usize) -> u32 {
    let step = read_f32(crate::platform::rel(W103_DAT_80B31634));
    let count = platform::read_i32(actor + 0x524);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0) + (step * count as f32 - step),
        read_f32(actor + 0xB4) + step * count as f32,
    ]);
    let side = platform::read_u8(actor + 0x348) as u32;
    let mut index = 0u32;
    while (index as i32) < count {
        let tag = (side << 4) | index;
        // inferred: 0x93 is the daEnSanboEl_c kind; the same spawner is called
        // with an effect kind elsewhere in this file.
        let spawned = call6(
            FN_80064680,
            0x93,
            actor as u32,
            tag,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
        if spawned == 0 {
            return 0;
        }
        index += 1;
        position[1] -= step;
        position[2] -= step;
    }
    1
}

/// Refreshes the parent's `+0x528` live-slot bitmask from the child list.
///
/// Every actor of kind `0x93` reports its slot through `+0x604` and its alive
/// flag through `+0x5D0`; the bit is set while the child is alive and cleared
/// as soon as it retires.
///
/// # Original
/// - Ghidra: `FUN_80afa3f0` at `0x80AFA3F0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa3f0_FUN_80afa3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
///
/// # Side effects
/// Writes `+0x528` once per matching child.
///
/// # Safety
/// The actor list must be well formed and `actor` writable.
///
/// # Confidence
/// medium - the walk and the bit update are literal; `0x93` is `// inferred:`
/// to be the `daEnSanboEl_c` kind.
pub unsafe fn fn_80afa3f0(actor: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut child = call1(FN_801625B0, actor as u32) as usize;
    while child != 0 {
        if platform::read_u16(child + 8) == 0x93 {
            let bit = 1u32.wrapping_shl(platform::read_i32(child + 0x604) as u32);
            let mask = platform::read_u32(actor + 0x528);
            if platform::read_u32(child + 0x5D0) == 0 {
                platform::write_u32(actor + 0x528, mask & !bit);
            } else {
                platform::write_u32(actor + 0x528, mask | bit);
            }
        }
        child = call1(W103_FN_801625D0, child as u32) as usize;
    }
}

/// Counts the live slots of the parent.
///
/// Only the low `+0x524` bits of `+0x528` are inspected, so a stale high bit
/// cannot inflate the count.
///
/// # Original
/// - Ghidra: `FUN_80afa480` at `0x80AFA480` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa480_FUN_80afa480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
///
/// # Returns
/// The number of set slot bits, `0` when `+0x524` is not positive.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the count, the mask and the loop bound are literal.
pub unsafe fn fn_80afa480(actor: usize) -> u32 {
    let count = platform::read_i32(actor + 0x524);
    let mask = platform::read_u32(actor + 0x528);
    let mut live = 0u32;
    let mut bit = 1u32;
    for _ in 0..count {
        if mask & bit != 0 {
            live += 1;
        }
        bit <<= 1;
    }
    live
}

/// Recomputes every live child's `+0x608` "live slots above me" count.
///
/// The count starts at slot `+0x604 + 1` and runs to `+0x524 - 1`, so the
/// last child always gets `0`.
///
/// # Original
/// - Ghidra: `FUN_80afa4c0` at `0x80AFA4C0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa4c0_FUN_80afa4c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns the mask.
///
/// # Side effects
/// Writes `+0x608` on every live `0x93` actor.
///
/// # Safety
/// The actor list must be well formed.
///
/// # Confidence
/// medium - the two bounds and the store are literal; the kind is `// inferred:`.
pub unsafe fn fn_80afa4c0(actor: usize) {
    let count = platform::read_i32(actor + 0x524);
    let mask = platform::read_u32(actor + 0x528);
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut child = call1(FN_801625B0, actor as u32) as usize;
    while child != 0 {
        if platform::read_u16(child + 8) == 0x93
            && platform::read_u32(child + 0x5D0) != 0
        {
            let mut slot = platform::read_i32(child + 0x604) + 1;
            let mut above = 0i32;
            while slot < count {
                if mask & 1u32.wrapping_shl(slot as u32) != 0 {
                    above += 1;
                }
                slot += 1;
            }
            platform::write_i32(child + 0x608, above);
        }
        child = call1(W103_FN_801625D0, child as u32) as usize;
    }
}

/// Writes the three `i16` words of one sanbo slot record.
///
/// The triple `(-0x800, 0, -0x400)` is the slot's yaw/roll pair plus its
/// zero middle word; the meaning of the two negative angles is `// unknown:`
/// beyond them being the only values the export ever stores here.
///
/// # Original
/// - Ghidra: `FUN_80afa570` at `0x80AFA570` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa570_FUN_80afa570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: three writable `i16` slots.
///
/// # Side effects
/// Writes six bytes at `out`.
///
/// # Safety
/// `out` must be writable for six bytes.
///
/// # Confidence
/// high - the three literal stores are the whole body.
pub unsafe fn fn_80afa570(out: usize) {
    platform::write_u16(out, 0xF800);
    platform::write_u16(out + 2, 0);
    platform::write_u16(out + 4, 0xFC00);
}

/// Contact callback: copies the pair position and builds a sanbo contact
/// record from the pair element.
///
/// The three-word position comes from the other actor's `+0x90`/`+0x94` plus
/// the fixed third word `5500.0`. The contacted child is `contact + 4`; its
/// class slot `+0x3E8` supplies a signed code that is applied with `0x80065B80`
/// before the record is written by [`fn_80afb560`].
///
/// # Original
/// - Ghidra: `FUN_80afa680` at `0x80AFA680` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa680_FUN_80afa680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `other`: the actor whose `+0x90`/`+0x94` position is copied.
/// - `contact`: contact record; its `+4` word is the child.
///
/// # Returns
/// Always `1`, the "handled" contact result.
///
/// # Side effects
/// Moves `actor`, applies the child code and writes the `+0x414` record.
///
/// # Safety
/// All three objects must be live and the child vtable slot `+0x3E8` callable.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x90` triple and the
/// signed code are only inferred to be position and animation from their use.
pub unsafe fn fn_80afa680(actor: usize, other: usize, contact: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(other + 0x90),
        read_f32(other + 0x94),
        read_f32(crate::platform::rel(W103_DAT_80B31658)),
    ]);
    call2(FN_800954D0, actor as u32, position.as_mut_ptr() as u32);

    let child = platform::read_u32(contact + 4) as usize;
    let vtable = platform::read_u32(child + 0x60) as usize;
    let code = call1(platform::read_u32(vtable + 0x3E8) as usize, child as u32) as u8;
    call3(W103_FN_80065B80, child as u32, code as i8 as u32, 0);
    let handle = call1(W103_FN_8009F630, child as u32);
    platform::in_frame(crate::platform::rel(0x80AF_B560u32), || fn_80afb560(actor, child, handle));
    1
}

/// Second contact callback: re-seats the actor on the pair element, emits the
/// collision record and hands the contact to [`fn_80afb670`] when the other
/// actor carries a non-zero `+0x18`.
///
/// The `+0x18` word of the other actor decides the branch: `0` writes the
/// single contact record through [`fn_80afb560`], otherwise the child's
/// `+0x6C` name byte is passed to the `0x800E20A0` effect, the slot ladder is
/// redistributed and the parent switches to the `0x80B77DF8` state.
///
/// # Original
/// - Ghidra: `FUN_80afa720` at `0x80AFA720` (376 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80afa720_FUN_80afa720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `other`: the actor that landed on it; its `+0x90`/`+0x94` is the pair
///   position and `+0x18` the contact count.
/// - `contact`: contact record; its `+4` word is the child and `+0x94` the
///   height used by the collision binder.
///
/// # Side effects
/// Moves `actor`, calls the class slot `+0x15C`, binds a collision, spawns
/// effect `0x800E20A0`, redistributes the slots and may switch state.
///
/// # Safety
/// All three objects must be live; the two class slots `+0x15C`/`+0xD4` and the
/// child slot `+0x6C` must be callable.
///
/// # Confidence
/// medium - the branch and every call are literal; the effect arguments and
/// the `+0x18` counter are inferred from their use.
pub unsafe fn fn_80afa720(actor: usize, other: usize, contact: usize) {
    let child = platform::read_u32(contact + 4) as usize;
    let count = platform::read_i32(other + 0x18);
    // observed: `clz(0.0 <= speed) >> 5` is 1 only when the test fails.
    let side = if read_f32(crate::platform::rel(W103_DAT_80B3163C)) <= read_f32(child + 0xE8) {
        0
    } else {
        1
    };

    let mut pair_position = crate::platform::GuestLocal::new( [
        read_f32(other + 0x90),
        read_f32(other + 0x94),
        read_f32(crate::platform::rel(W103_DAT_80B31658)),
    ]);
    call2(
        FN_800954D0,
        actor as u32,
        pair_position.as_mut_ptr() as u32,
    );

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x15C) as usize, actor as u32);

    let mut hit_position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(contact + 0x94),
        read_f32(actor + 0xB4),
    ]);
    call5(
        W103_FN_80066630,
        platform::read_u32(W103_DAT_80429D40),
        hit_position.as_mut_ptr() as u32,
        side,
        1,
        0,
    );

    let manager = platform::read_u32(W103_DAT_8042A050);
    if count == 0 {
        let handle = call1(W103_FN_8009F6D0, (actor + 0x510) as u32);
        platform::in_frame(crate::platform::rel(0x80AF_B560u32), || fn_80afb560(actor, child, handle));
    } else {
        let child_vtable = platform::read_u32(child + 0x60) as usize;
        let name = call1(platform::read_u32(child_vtable + 0x6C) as usize, child as u32) as usize;
        // `extsb r31,r0`, then `mr r6,r31`: the byte goes sign-extended.
        let kind = platform::read_u8(name) as i8 as i32 as u32;
        let handle = call1(W103_FN_8009F6D0, (actor + 0x510) as u32);
        call6_f64x2(
            FN_800E20A0,
            read_f32(W103_DAT_8042CC88) as f64,
            read_f32(W103_DAT_8042CC8C) as f64,
            manager,
            actor as u32,
            handle,
            kind,
        );
        platform::in_frame(crate::platform::rel(0x80AF_B670u32), || fn_80afb670(actor, child, count));
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(W103_STATE_80B77DF8) as u32,
        );
    }
}

/// Counts the live slots strictly below `index`.
///
/// # Original
/// - Ghidra: `FUN_80afad80` at `0x80AFAD80` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afad80_FUN_80afad80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
/// - `index`: slot to stop at; the test starts at `index - 1`.
///
/// # Returns
/// The number of set bits in `+0x528` at slots `0..index - 1`.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the descending bit test and the bound are literal.
pub unsafe fn fn_80afad80(actor: usize, index: i32) -> u32 {
    if index <= 0 {
        return 0;
    }
    let mask = platform::read_u32(actor + 0x528);
    let mut live = 0u32;
    let mut bit = 1u32.wrapping_shl((index - 1) as u32);
    let mut remaining = index;
    while remaining != 0 {
        if mask & bit != 0 {
            live += 1;
        }
        bit = (bit as i32 >> 1) as u32;
        remaining -= 1;
    }
    live
}

/// Counts the live slots strictly above `index`.
///
/// The guard is `index >= +0x524 - 1`, so the last slot always reports `0`.
///
/// # Original
/// - Ghidra: `FUN_80afadd0` at `0x80AFADD0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afadd0_FUN_80afadd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
/// - `index`: slot to start above.
///
/// # Returns
/// The number of set bits at slots `index + 1..+0x524 - 1`.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the guard, the ascending bit test and the bound are literal.
pub unsafe fn fn_80afadd0(actor: usize, index: i32) -> u32 {
    let count = platform::read_i32(actor + 0x524);
    if count - 1 <= index {
        return 0;
    }
    let mask = platform::read_u32(actor + 0x528);
    let start = index + 1;
    let mut live = 0u32;
    let mut bit = 1u32.wrapping_shl(start as u32);
    let mut remaining = count - start;
    while remaining != 0 {
        if mask & bit != 0 {
            live += 1;
        }
        bit <<= 1;
        remaining -= 1;
    }
    live
}

/// Counts the live slots between two slot indices, inclusive.
///
/// `0x802DE514` is the integer absolute value, so the span is symmetric. The
/// two bound guards are printed with `&&` by the decompiler; the two tests can
/// never both hold, so the export is translated literally and the real guard is
/// most likely `||`.
///
/// # Original
/// - Ghidra: `FUN_80afae30` at `0x80AFAE30` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afae30_FUN_80afae30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
/// - `from`: first slot of the window.
/// - `to`: second slot of the window.
///
/// # Returns
/// The number of set bits in the window, or `-1` for an out-of-range index.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// medium - the span, the two sweeps and the `-1` result are literal; the
/// printed `&&` guard is a decompiler artefact that is flagged above.
pub unsafe fn fn_80afae30(actor: usize, from: i32, to: i32) -> i32 {
    let count = platform::read_i32(actor + 0x524);
    if from < 0 && count <= from {
        return -1;
    }
    if to < 0 && count <= to {
        return -1;
    }

    let mask = platform::read_u32(actor + 0x528);
    let mut bit = 1u32.wrapping_shl(to as u32);
    let span = call1(FN_802DE514, from.wrapping_sub(to) as u32) as i32;
    let mut live = 0i32;
    let mut remaining = span + 1;
    if from < to {
        while remaining > 0 {
            if mask & bit != 0 {
                live += 1;
            }
            bit = (bit as i32 >> 1) as u32;
            remaining -= 1;
        }
    } else {
        while remaining > 0 {
            if mask & bit != 0 {
                live += 1;
            }
            bit <<= 1;
            remaining -= 1;
        }
    }
    live
}

/// Builds the default sanbo contact record for the state that just started.
///
/// The record's two position words are `0.0`; its two direction words are the
/// `main.dol` constants `-0.24375` and `-4.0`; `+0x424` is the `0x80B77E78`
/// pointer, `+0x428` the handle returned by `0x8009F6F0`, `+0x42C` the
/// `0xFFFFFFFF` trailer, `+0x430` the side byte and `+0x431` the literal `0x32`.
///
/// # Original
/// - Ghidra: `FUN_80afb3d0` at `0x80AFB3D0` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb3d0_FUN_80afb3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `mode`: `0`/`1` also snap the built position through `0x800943D0`.
///
/// # Side effects
/// Reads the live-slot count, binds the manager, writes `+0x414..+0x432`.
///
/// # Safety
/// The actor, the manager pointer at `0x80429F10` and its `+0x154` field must
/// be valid.
///
/// # Confidence
/// medium - every store and call is literal; the export prints
/// `FUN_80afa480()` without its argument, so `actor` is passed back in
/// explicitly, and the two manager calls are untranslated.
pub unsafe fn fn_80afb3d0(actor: usize, mode: i32) {
    let count = fn_80afa480(actor);
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0) + read_f32(crate::platform::rel(W103_DAT_80B31690)) * count as f32,
        read_f32(crate::platform::rel(W103_DAT_80B31658)),
    ]);
    if mode == 0 || mode == 1 {
        call1(W103_FN_800943D0, position.as_mut_ptr() as u32);
    }

    let engine = platform::read_u32(W103_DAT_80429F10) as usize;
    let field = platform::read_u32(engine + 0x154);
    call3(
        W103_FN_800A7C60,
        engine as u32,
        field,
        (actor + 0xAC) as u32,
    );
    call2(W103_FN_800A7C00, engine as u32, 0);
    let handle = call2(W103_FN_8009F6F0, (actor + 0x510) as u32, field);

    platform::write_u8(actor + 0x432, 1);
    // observed 0x80AFB5C0..0x80AFB5E0: `lwzu r3,0x1698(r9)` then `lwz +4/+8/+C(r9)` -
    // four distinct words from the template at 0x80B31698.
    platform::write_u32(actor + 0x414, platform::read_u32(crate::platform::rel(0x80B3_1698)));
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(0x80B3_169C)));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(0x80B3_16A0)));
    platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(0x80B3_16A4)));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(W103_DAT_80B31680)));
    platform::write_u32(actor + 0x428, handle);
    platform::write_u32(actor + 0x42C, 0xFFFF_FFFF);
    platform::write_u8(actor + 0x430, platform::read_u8(actor + 0x348));
    platform::write_u8(
        actor + 0x431,
        (platform::read_u32(crate::platform::rel(W103_DAT_80B3168C)) >> 16) as u8,
    );
}

/// Contact record builder shared by both sanbo contact callbacks.
///
/// The side byte comes from `0x80064A30` on the two actors' `+0xAC + +0xD0`
/// horizontal positions; the record's second byte is the first byte of the
/// contacted actor's `+0x6C` name block. Both `+0x414..+0x420` words are zero
/// and the trailer at `+0x42C` is `0xFFFFFFFF`.
///
/// # Original
/// - Ghidra: `FUN_80afb560` at `0x80AFB560` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb560_FUN_80afb560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the record owner.
/// - `target`: the contacted actor; its class slot `+0x6C` names the record.
/// - `handle`: value stored at `+0x428`, taken from the caller's `+0x510`.
///
/// # Side effects
/// Writes `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live and the `target` vtable slot `+0x6C` callable.
///
/// # Confidence
/// medium - the call and all stores are literal; the `+0xD0` offsets and the
/// `+0x6C` byte are only inferred to be horizontal extent and name kind.
pub unsafe fn fn_80afb560(actor: usize, target: usize, handle: u32) {
    let side = call2_f64_f64(
        FN_80064A30,
        (read_f32(actor + 0xAC) + read_f32(actor + 0xD0)) as f64,
        (read_f32(target + 0xAC) + read_f32(target + 0xD0)) as f64,
    ) as u8;
    let vtable = platform::read_u32(target + 0x60) as usize;
    let name = call1(platform::read_u32(vtable + 0x6C) as usize, target as u32) as usize;

    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, platform::read_u32(crate::platform::rel(W103_DAT_80B3163C)));
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(W103_DAT_80B3163C)));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(W103_DAT_80B3163C)));
    platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(W103_DAT_80B3163C)));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(W103_DAT_80B316A8)));
    platform::write_u32(actor + 0x428, handle);
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(W103_DAT_80B316B0)));
    platform::write_u8(actor + 0x430, side);
    platform::write_u8(actor + 0x431, platform::read_u8(name));
}

/// Redistributes the sanbo slot order after a child landed on the parent.
///
/// Every live kind-`0x93` child is compared with `count` (the other actor's
/// `+0x18`): a slot below it is given the blend rate
/// `1.25 + 0.25 * (count - slot - 1)` and its "live slots at or below me"
/// index, a slot above it is given rate `0.0` and index `-1`, and the exact
/// match keeps the plain side byte.
///
/// # Original
/// - Ghidra: `FUN_80afb670` at `0x80AFB670` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb670_FUN_80afb670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
/// - `child`: the actor whose `+0xAC + +0xD0` supplies the second side test.
/// - `count`: the target slot number from the other actor's `+0x18`.
///
/// # Side effects
/// Calls the untranslated slot writers `0x80AFD500`/`0x80AFD550` on every live
/// child of kind `0x93`.
///
/// # Safety
/// The actor list must be well formed and both slot writers callable.
///
/// # Confidence
/// medium - the loop and the rate are literal; the export re-reads its first
/// two pointers through the `0x802DCD70` prologue thunk, which is modelled as
/// the two parameters, and the slot writers are untranslated.
pub unsafe fn fn_80afb670(actor: usize, child: usize, count: i32) {
    let side = call2_f64_f64(
        FN_80064A30,
        (read_f32(actor + 0xAC) + read_f32(actor + 0xD0)) as f64,
        (read_f32(child + 0xAC) + read_f32(child + 0xD0)) as f64,
    ) as u8;

    let mask = platform::read_u32(actor + 0x528);
    let mut node = call1(FN_801625B0, actor as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93
            && platform::read_u32(node + 0x5D0) != 0
        {
            let slot = platform::read_i32(node + 0x604);
            if slot < count {
                let mut bit = 1u32;
                let mut live_before = -1i32;
                let mut index = 0i32;
                let mut remaining = count;
                while remaining > 0 {
                    if slot < index {
                        break;
                    }
                    if mask & bit != 0 {
                        live_before += 1;
                    }
                    bit <<= 1;
                    index += 1;
                    remaining -= 1;
                }
                let rate = read_f32(crate::platform::rel(W103_DAT_80B3165C))
                    + read_f32(crate::platform::rel(W103_DAT_80B3166C)) * ((count - slot) - 1) as f32;
                call3_f64(
                    crate::platform::rel(W103_FN_80AFD500),
                    rate as f64,
                    node as u32,
                    live_before as u32,
                );
            } else if count < slot {
                call3_f64(
                    crate::platform::rel(W103_FN_80AFD500),
                    read_f32(crate::platform::rel(W103_DAT_80B3163C)) as f64,
                    node as u32,
                    0xFFFF_FFFF,
                );
            } else {
                call2(crate::platform::rel(W103_FN_80AFD550), node as u32, side as u32);
            }
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Reports whether the contacted child answers the `0x80B78048` name test.
///
/// Every live kind-`0x93` child is asked through its `+0x394` sub-object: the
/// sub-object's class slot `+0x28` returns a filter object and that object's
/// `+0x14` slot compares against the BSS name object. The first child that
/// returns `0` ends the walk.
///
/// # Original
/// - Ghidra: `FUN_80afb7f0` at `0x80AFB7F0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb7f0_FUN_80afb7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` when a child answered the name test, `1` when none did.
///
/// # Safety
/// The actor list and the two class slots must be valid.
///
/// # Confidence
/// medium - the walk and both virtual calls are literal; the identity of the
/// `0x80B78048` BSS object is `// unknown:`.
pub unsafe fn fn_80afb7f0(this: usize) -> u32 {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93
            && platform::read_u32(node + 0x5D0) != 0
        {
            let holder = (node + 0x394) as u32;
            let vtable = platform::read_u32(node + 0x394) as usize;
            let object = call1(platform::read_u32(vtable + 0x28) as usize, holder) as usize;
            let object_vtable = platform::read_u32(object) as usize;
            let result = call2(
                platform::read_u32(object_vtable + 0x14) as usize,
                object as u32,
                crate::platform::rel(W103_NAME_TEST_80B78048) as u32,
            );
            if result == 0 {
                return 0;
            }
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    1
}

/// Reports whether any actor of kind `0x93` exists.
///
/// # Original
/// - Ghidra: `FUN_80afb8a0` at `0x80AFB8A0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb8a0_FUN_80afb8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` when at least one `0x93` actor is alive, `1` otherwise.
///
/// # Safety
/// The actor list must be well formed.
///
/// # Confidence
/// medium - the walk and the kind test are literal; the kind is `// inferred:`
/// to be `daEnSanboEl_c`.
pub unsafe fn fn_80afb8a0(this: usize) -> u32 {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 {
            return 0;
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    1
}

/// Arms the `+0x5C4` flag on every actor of kind `0x93`.
///
/// # Original
/// - Ghidra: `FUN_80afb8f0` at `0x80AFB8F0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb8f0_FUN_80afb8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes `+0x5C4 = 1` on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - the walk and the store are literal; the flag role is
/// `// unknown:`.
pub unsafe fn fn_80afb8f0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 {
            platform::write_u32(node + 0x5C4, 1);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Reloads the three-word child timer block on every actor of kind `0x93`.
///
/// The block is `+0x60C = 0x18`, `+0x610 = 0x18`, `+0x614 = 0`.
///
/// # Original
/// - Ghidra: `FUN_80afb940` at `0x80AFB940` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb940_FUN_80afb940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the three words on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - the three literals are explicit; the timer role is `// inferred:`
/// from the matching update in [`fn_80afbff0`].
pub unsafe fn fn_80afb940(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 {
            platform::write_u32(node + 0x60C, 0x18);
            platform::write_u32(node + 0x610, 0x18);
            platform::write_u32(node + 0x614, 0);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Second, byte-identical copy of [`fn_80afb940`].
///
/// # Original
/// - Ghidra: `FUN_80afb9a0` at `0x80AFB9A0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb9a0_FUN_80afb9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the three timer words on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - identical to [`fn_80afb940`]; the duplicate exists in the export.
pub unsafe fn fn_80afb9a0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 {
            platform::write_u32(node + 0x60C, 0x18);
            platform::write_u32(node + 0x610, 0x18);
            platform::write_u32(node + 0x614, 0);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Runs the child class slot `+0x98` on every live actor of kind `0x93`.
///
/// # Original
/// - Ghidra: `FUN_80afba00` at `0x80AFBA00` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afba00_FUN_80afba00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One virtual call per matching actor.
///
/// # Safety
/// The actor list and the `+0x60` vtable of every child must be valid.
///
/// # Confidence
/// medium - the walk and the slot offset are literal; the slot role is
/// `// unknown:`.
pub unsafe fn fn_80afba00(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93
            && platform::read_u32(node + 0x5D0) != 0
        {
            let vtable = platform::read_u32(node + 0x60) as usize;
            call1(platform::read_u32(vtable + 0x98) as usize, node as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Runs the child class slot `+0x9C` on every live actor of kind `0x93`.
///
/// # Original
/// - Ghidra: `FUN_80afba70` at `0x80AFBA70` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afba70_FUN_80afba70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One virtual call per matching actor.
///
/// # Safety
/// The actor list and the `+0x60` vtable of every child must be valid.
///
/// # Confidence
/// medium - the walk and the slot offset are literal; the slot role is
/// `// unknown:`.
pub unsafe fn fn_80afba70(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(FN_801625B0, this as u32) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93
            && platform::read_u32(node + 0x5D0) != 0
        {
            let vtable = platform::read_u32(node + 0x60) as usize;
            call1(platform::read_u32(vtable + 0x9C) as usize, node as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Spawns the per-slot sand columns while more than one slot is alive.
///
/// The column is raised at `(x, y + 8 * live, 5500.0)` through the `+0x6D4`
/// holder's `+0xA0` slot and scaled by the `0x80B316D8` table entry selected by
/// the live-slot count; the `+0x74` slot then takes the three-word scale.
///
/// # Original
/// - Ghidra: `FUN_80afbae0` at `0x80AFBAE0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbae0_FUN_80afbae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Spawns `Wm_en_sanbospillsand` and writes the holder's scale.
///
/// # Safety
/// The `+0x6D4` holder and its two virtual slots must be valid; the count must
/// index inside the eleven-entry `0x80B316D8` table for a meaningful scale.
///
/// # Confidence
/// medium - every call, offset and table index is literal; the export prints
/// `FUN_80afa480()` without its argument, so `actor` is passed back in.
pub unsafe fn fn_80afbae0(actor: usize) {
    let count = fn_80afa480(actor);
    if (count as i32) <= 1 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0) + read_f32(crate::platform::rel(W103_DAT_80B31690)) * count as f32,
        read_f32(crate::platform::rel(W103_DAT_80B31658)),
    ]);
    let holder = actor + 0x6D4;
    let vtable = platform::read_u32(holder) as usize;
    call6(
        platform::read_u32(vtable + 0xA0) as usize,
        holder as u32,
        crate::platform::rel(W103_STR_WM_EN_SANBOSPILLSAND) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut scale = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(W103_DAT_80B31640)),
        read_f32(crate::platform::rel(W103_DAT_80B316D8) + count as usize * 4),
        read_f32(crate::platform::rel(W103_DAT_80B31640)),
    ]);
    call4(
        platform::read_u32(vtable + 0x74) as usize,
        holder as u32,
        scale.as_mut_ptr() as u32,
        0,
        3,
    );
}

/// Detaches the actor and frees its asset pair when `count` is positive.
///
/// # Original
/// - Ghidra: `FUN_80afc810` at `0x80AFC810` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc810_FUN_80afc810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: object to detach, or `0` for a no-op.
/// - `count`: only a positive value triggers the free.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// `actor` must be a live object when non-zero.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal.
pub unsafe fn fn_80afc810(actor: usize, count: u32) -> usize {
    if actor != 0 {
        call2(W119_FN_8015F800, actor as u32, 0);
        if (count as i32) > 0 {
            call1(W119_FN_802B9280, actor as u32);
        }
    }
    actor
}

/// 48-byte argument-swapping forwarder to the hidden-`r12` helper.
///
/// # Original
/// - Ghidra: `FUN_80afc930` at `0x80AFC930` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc930_FUN_80afc930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: duplicated into the first two visible slots.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The callee adjusts `r12`; `interface_call` models the embedded descriptor.
///
/// # Confidence
/// medium - the three-argument call is literal and `interface_call` models the hidden `r12` value.
pub unsafe fn fn_80afc930(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte hidden-`r12` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80afc960` at `0x80AFC960` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc960_FUN_80afc960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: duplicated into the first two visible slots.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The callee adjusts `r12`; `interface_call` models the embedded descriptor.
///
/// # Confidence
/// medium - identical to [`fn_80afc930`]; `interface_call` models the hidden `r12` value.
pub unsafe fn fn_80afc960(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
