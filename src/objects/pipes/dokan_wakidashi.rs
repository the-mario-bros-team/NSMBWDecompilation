//! `daDokanWakidashi_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaDokanWakidashi, FBase};
use crate::game::layouts::{DaDokanWakidashiProbe, Unk80429F10};


// ---------------------------------------------------------------------------
// 38b. `0x3C0`-byte actor (`0x80B18940..0x80B18D90`)
// ---------------------------------------------------------------------------
//
// The constructor is the only evidence for the layout: class vtable at
// `+0x60`, a `u16` timer at `+0x392`, a `u16` step counter at `+0x394`, a
// `u16` face flag at `+0x3AC`, an animation index at `+0x3A8` and a 12-byte
// vector copied to `+0x3B0`. Two effect spawners use the direction byte at
// `+0x348` to select an offset row.

/// Allocates and constructs one `0x3C0`-byte actor.
///
/// The export calls the allocator `0x801628C0`, the base constructor
/// `0x80064110`, installs vtable `0x80B6A63C`, seeds the timer at `+0x392`
/// with `0x3C` and zeroes the step counter at `+0x394`, then copies three
/// words from the constants at `0x802FD328..330` into `+0x3B0..+0x3B8`.
///
/// # Original
/// - Ghidra: `FUN_80b18940` at `0x80B18940` (124 bytes)
/// - Symbol: `daDokanWakidashi_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18940_FUN_80b18940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates memory and runs the base constructor.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - the allocation, vtable store and six field writes are literal.
pub unsafe fn class_init_80b18940() -> usize {
    let actor = call1(FN_801628C0, 0x3C0) as usize;
    if actor == 0 {
        return 0;
    }
    // inferred: Ghidra drops the receiver of 0x80064110; the only actor in
    // scope is the freshly allocated object.
    call1(FN_80064110, actor as u32);
    platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(VTABLE_80B6A63C) as u32);
    platform::write_u16(actor + DActor::OFFSET_UNK_392, 0x3C);
    DaDokanWakidashi::at(actor).set_unk_394(0);
    DaDokanWakidashi::at(actor).set_unk_3b0(platform::read_u32(0x802F_D328));
    DaDokanWakidashi::at(actor).set_unk_3b4(platform::read_u32(0x802F_D32C));
    DaDokanWakidashi::at(actor).set_unk_3b8(platform::read_u32(0x802F_D330));
    actor
}


/// Spawns effect `0x33` in front of the actor when fewer than eight entries
/// have already been spawned by the effect manager.
///
/// The position is the actor's x/y plus the per-direction offset row selected
/// by `+0x348`; the third component is the shared constant at `0x80B32380`.
/// The argument word packs the animation index (`+0x3A8`, shifted left 24),
/// the direction byte (shifted left 4) and the constant `2`.
///
/// # Original
/// - Ghidra: `FUN_80b189c0` at `0x80B189C0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b189c0_FUN_80b189c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `0x3C0` block.
///
/// # Side effects
/// May enqueue one effect through `0x80064610`.
///
/// # Safety
/// `this` must be a live actor; the effect manager global must be valid.
///
/// # Confidence
/// medium - the guard, the table indexes and the packed word are explicit, but
/// the meaning of the `0x150` counter and of the `2` flag is inferred.
pub unsafe fn spawn_dokan_wakidashi_actor_80b189c0(this: usize) {
    let manager = platform::read_u32(DAT_80429F10) as usize;
    if Unk80429F10::at(manager).unk_150() >= 8 {
        return;
    }

    let direction = DActor::at(this).facing() as usize;
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = (DBaseActor::at(this).pos().x() + crate::game::layouts::Dat80b32360Record::at(crate::platform::rel(DAT_80B32360)).entry(direction)).to_bits();
    position[1] = (DBaseActor::at(this).pos().y() + crate::game::layouts::Dat80b32370Record::at(crate::platform::rel(DAT_80B32370)).entry(direction)).to_bits();
    position[2] = platform::read_u32(crate::platform::rel(DAT_80B32380));

    let flags = (DaDokanWakidashi::at(this).unk_3a8() << 24)
        | ((DActor::at(this).facing() as u32) << 4)
        | 2;
    call5(
        FN_80064610,
        0x33,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Spawns effect `0x85` beside the actor when fewer than eight entries have
/// already been spawned by the effect manager.
///
/// This is the second copy of [`spawn_dokan_wakidashi_actor_80b189c0`]'s shape: a different offset row
/// (`0x80B32388`/`0x80B32398`), a different guard field (`+0x14C`) and a
/// different packed word (direction byte at bits `0..7` plus `0x10000000`).
///
/// # Original
/// - Ghidra: `FUN_80b18a60` at `0x80B18A60` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18a60_FUN_80b18a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `0x3C0` block.
///
/// # Side effects
/// May enqueue one effect through `0x80064610`.
///
/// # Safety
/// `this` must be a live actor; the effect manager global must be valid.
///
/// # Confidence
/// medium - the guard, the table indexes and the packed word are explicit, but
/// the meaning of the `0x14C` counter and of the `0x10000000` bit is inferred.
pub unsafe fn spawn_dokan_wakidashi_actor_80b18a60(this: usize) {
    let manager = platform::read_u32(DAT_80429F10) as usize;
    if Unk80429F10::at(manager).unk_14c() >= 8 {
        return;
    }

    let direction = DActor::at(this).facing() as usize;
    // `addi r5,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = (DBaseActor::at(this).pos().x() + crate::game::layouts::Dat80b32388Record::at(crate::platform::rel(DAT_80B32388)).entry(direction)).to_bits();
    position[1] = (DBaseActor::at(this).pos().y() + crate::game::layouts::Dat80b32398Record::at(crate::platform::rel(DAT_80B32398)).entry(direction)).to_bits();
    position[2] = platform::read_u32(crate::platform::rel(DAT_80B32380));

    let flags = (DaDokanWakidashi::at(this).unk_3a8() << 24)
        | DActor::at(this).facing() as u32
        | 0x1000_0000;
    call5(
        FN_80064610,
        0x85,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// One step of the block's two-state timer.
///
/// The `u16` at `+0x392` counts down. When it reaches zero, flag bit 4 of the
/// spawn word at `+0x04` selects either the alternate delay `0x153` plus the
/// `0x85` effect, or advances the `+0x394` counter modulo three and reloads the
/// delay from the six-entry table at `0x80B323A8` selected by `+0x3AC & 1`.
/// The animation index at `+0x3A8` advances modulo sixteen in both paths.
///
/// # Original
/// - Ghidra: `FUN_80b18b00` at `0x80B18B00` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18b00_FUN_80b18b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `0x3C0` block.
///
/// # Side effects
/// Writes `+0x392`, `+0x394`, `+0x3A8`; may call [`spawn_dokan_wakidashi_actor_80b18a60`] or
/// [`spawn_dokan_wakidashi_actor_80b189c0`].
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// medium - the countdown and the table indexes are literal; the bit roles are
/// inferred from their use as mode/variant selectors.
pub unsafe fn step_dokan_wakidashi_timer_80b18b00(this: usize) {
    let mut timer = read_i16(this + DActor::OFFSET_UNK_392) - 1;
    platform::write_u16(this + DActor::OFFSET_UNK_392, timer as u16);
    if timer != 0 {
        return;
    }

    if (FBase::at(this).params() >> 4) & 1 == 1 {
        platform::write_u16(this + DActor::OFFSET_UNK_392, 0x153);
        platform::in_frame(crate::platform::rel(0x80B1_8A60u32), || spawn_dokan_wakidashi_actor_80b18a60(this));
    } else {
        let step = (DaDokanWakidashi::at(this).unk_394().wrapping_add(1)) % 3;
        DaDokanWakidashi::at(this).set_unk_394(step);
        let row = step as usize * 2 + (DaDokanWakidashi::at(this).unk_3ac() & 1) as usize * 6;
        timer = platform::read_u16(crate::platform::rel(DAT_80B323A8) + row) as i16;
        platform::write_u16(this + DActor::OFFSET_UNK_392, timer as u16);
        platform::in_frame(crate::platform::rel(0x80B1_89C0u32), || spawn_dokan_wakidashi_actor_80b189c0(this));
    }

    DaDokanWakidashi::at(this).set_unk_3a8(DaDokanWakidashi::at(this).unk_3a8().wrapping_add(1) & 0xF);
}

/// Queries the player side through `0x80064740` and resolves it with the
/// collision helper `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80b18cc0` at `0x80B18CC0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18cc0_FUN_80b18cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor passed to both probes.
///
/// # Returns
/// The collision helper's result, or `0` when the side query fails.
///
/// # Side effects
/// Fills a 20-byte stack record.
///
/// # Safety
/// `this` must be a live actor; both callees must be callable.
///
/// # Confidence
/// high - the branch is literal and the dispatched call now resolves
/// `this + 0x3B0` and forwards the 20-byte stack record in `r4`; the two
/// callees' roles are inferred from their use in the wave-47 contact path.
pub unsafe fn query_dokan_wakidashi_side_80b18cc0(this: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::new( [0u8; 20]);
    let side = call2(FN_80064740, this as u32, probe.as_mut_ptr() as u32);
    if side == 0 {
        0
    } else {
        // observed: `addi r4,r1,8` / `addi r12,r31,0x3B0`.
        interface_call2::<u32>(this, this as u32, 0x3B0, probe.as_ptr() as u32)
    }
}

/// Loads the block's overlap window and reports whether no player is inside it.
///
/// Four `f32` values are copied from the constants at `0x80B323EC/B323F0/
/// B323FC/B32400` into `+0x39C`, `+0x398`, `+0x3A0` and `+0x3A4`. The
/// overlapping-object search [`FN_80B18F20`] then runs with a zero seed.
/// `countLeadingZeros(result) >> 5` is the compiler's `result == 0` test, so
/// the function returns `1` when the search found nothing.
///
/// # Original
/// - Ghidra: `FUN_80b18d90` at `0x80B18D90` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18d90_FUN_80b18d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `0x3C0` block.
///
/// # Returns
/// `1` when the overlap search reports nothing, else `0`.
///
/// # Side effects
/// Writes the four window floats at `+0x398..+0x3A4`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// medium - the stores and the inverted test are literal; `0x80B18F20` is not
/// translated in this pass, so its return convention is inferred.
pub unsafe fn check_dokan_wakidashi_overlap_80b18d90(this: usize) -> u32 {
    DaDokanWakidashi::at(this).set_unk_398(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B323F0))));
    DaDokanWakidashi::at(this).set_unk_39c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B323EC))));
    DaDokanWakidashi::at(this).set_unk_3a0(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B323FC))));
    DaDokanWakidashi::at(this).set_unk_3a4(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B32400))));

    if call2(crate::platform::rel(FN_80B18F20), this as u32, 0) == 0 {
        1
    } else {
        0
    }
}

/// Scans the type-`0x19B` actor list for one whose box does not reject `this`.
///
/// # Original
/// - Ghidra: `FUN_80b18f20` at `0x80B18F20` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b18f20_FUN_80b18f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the queried actor; `+0x398`/`+0x3A0` are its `x` extents and
///   `+0x39C`/`+0x3A4` its `y` extents around `+0xAC`/`+0xB0`.
/// - `cursor`: the list-probe cursor handed to `0x80162D50`.
///
/// # Returns
/// `1` when a candidate passes, `0` when the list is exhausted.
///
/// # Side effects
/// Advances the global cursor of `0x80162D50`; recursive self-call per candidate.
///
/// # Safety
/// The candidate objects and `this` must be live.
///
/// # Confidence
/// high - the six probe fields, the four comparisons and their order are
/// literal. **Corrected against the specification:** `0x80B18F58` is
/// `or r4,r3,r3`, so the recursive call passes the freshly read candidate as
/// the cursor; the `lis r4,0x80B3` at `0x80B18F4C` is dead.
pub unsafe fn scan_dokan_wakidashi_boxes_80b18f20(this: usize, cursor: u32) -> u32 {
    let probe = call2(W134_FN_80162D50, 0x19B, cursor) as usize;
    if probe == 0 {
        return 0;
    }

    let half = read_f32(crate::platform::rel(W134_DAT_80B32418)) * DaDokanWakidashiProbe::at(probe).unk_5b4();
    let pmaxx = DaDokanWakidashiProbe::at(probe).unk_ac() + half;
    let pminx = DaDokanWakidashiProbe::at(probe).unk_ac() - half;
    let pmaxy = DaDokanWakidashiProbe::at(probe).unk_b0() + DaDokanWakidashiProbe::at(probe).unk_5b8();
    let pcy = DaDokanWakidashiProbe::at(probe).unk_b0();

    let tminx = DBaseActor::at(this).pos().x() + DaDokanWakidashi::at(this).unk_398();
    let tmaxx = DBaseActor::at(this).pos().x() + DaDokanWakidashi::at(this).unk_3a0();
    let tmaxy = DBaseActor::at(this).pos().y() + DaDokanWakidashi::at(this).unk_3a4();
    let tminy = DBaseActor::at(this).pos().y() + DaDokanWakidashi::at(this).unk_39c();

    if pmaxx < tminx || tmaxx < pminx || pmaxy < tmaxy || tminy < pcy {
        return platform::in_frame(crate::platform::rel(0x80B1_8F20u32), || scan_dokan_wakidashi_boxes_80b18f20(this, probe as u32));
    }
    1
}
