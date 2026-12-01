//! `daEnSanbo_c`: 6 functions.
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
            fn_80afb940();
            platform::write_u8(actor + 0x36D, 3);
        }
    } else {
        platform::write_u8(actor + 0x36D, 3);
    }

    fn_80afbae0(actor);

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

    fn_80afbae0(actor);

    if fn_80afb7f0() != 0 {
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
        if kind < 4 {
            call4_f64x2(
                FN_800E20A0,
                read_f32(W103_DAT_8042CC88) as f64,
                read_f32(W103_DAT_8042CC8C) as f64,
                manager,
                actor as u32,
            );
        } else if kind == 0x32 {
            call4_f64x2(
                FN_800E23C0,
                read_f32(crate::platform::rel(W103_DAT_80B3163C)) as f64,
                read_f32(crate::platform::rel(W103_DAT_80B31708)) as f64,
                manager,
                actor as u32,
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
    if fn_80afb8a0() != 0 {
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
    let mut node = call0_ret_u32(FN_801625B0) as usize;
    while node != 0 {
        if platform::read_u16(node + 8) == 0x93 && platform::read_i32(node + 0x604) == 0 {
            platform::write_u32(actor + 0xAC, platform::read_u32(node + 0xAC));
            platform::write_u32(actor + 0xB0, platform::read_u32(node + 0xB0));
            platform::write_u32(actor + 0xB4, platform::read_u32(node + 0xB4));
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    if fn_80afb8a0() != 0 {
        call2(FN_80064D10, actor as u32, 1);
    }
}
