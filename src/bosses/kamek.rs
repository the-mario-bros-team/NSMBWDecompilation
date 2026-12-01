//! `daEnBossKameck_c`: 15 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Binds the smaller `damage_s` animation of an actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c1ea60`, address `0x80C1EA60`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1ea60_FUN_80c1ea60.c`.
///
/// # Arguments
/// * `actor` - boss actor with the model at `+0x604` and the secondary
///   animation at `+0x67C`.
///
/// # Side effects
/// Looks up `damage_s` (`0x80C5FFF8`), binds it with `0x80165FD0`, applies the
/// model slot `+0x18`, sets the blend value through `0x801662F0`, and calls
/// the actor helper `0x800ACC20`.
///
/// # Safety
/// `actor`, `+0x604` and `+0x67C` must be valid.
///
/// # Confidence
/// high - clip name and call order are literal.
pub unsafe fn fn_80c1ea60(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 5]);
    clip[0] = platform::call2(0x8023_A190, (actor + 0x600) as u32, crate::platform::rel(0x80C5_FFF8));
    platform::call5(
        0x8016_5FD0,
        (actor + 0x67C) as u32,
        (actor + 0x604) as u32,
        clip.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall2(
        actor + 0x604,
        0x18,
        (actor + 0x604) as u32,
        (actor + 0x67C) as u32,
    );
    call_f64_2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x80C5_7BEC)) as f64,
        (actor + 0x67C) as u32,
        0,
    );
    platform::call1(0x800A_CC20, actor as u32);
}

/// Constructs the `0x1238`-byte actor.
///
/// The constructor installs the class vtable at `+0x60`, clears the profile
/// pointer `+0xE74`, stores the secondary vtable `0x80C60810` at `+0xE78`,
/// points `+0xE7C` back to the actor, initializes two sub-objects at `+0x1090`
/// and `+0x10D0`, installs the effect controller at `+0x1114`, and seeds the
/// box origin at `+0x1228/+0x122C` from the actor position with the constant at
/// `0x80C57BEC` at `+0x1230`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c740`, address `0x80C1C740`, size 184 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c740_FUN_80c1c740.c`.
///
/// # Arguments
/// * `this` - freshly allocated `0x1238`-byte object to initialize.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Base-constructor call, sub-object initialization, one controller
/// registration and seven stores.
///
/// # Safety
/// `this..this+0x1238` must be writable and zeroed only as the allocator
/// guarantees; the controller callbacks must be valid code.
///
/// # Confidence
/// high - every store, call and callback address is literal.
pub unsafe fn fn_80c1c740(this: usize) -> usize {
    platform::call1(0x800A_88A0, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80C6_01CC));
    platform::write_u32(this + 0xE74, 0);
    platform::write_u32(this + 0xE78, crate::platform::rel(0x80C6_0810));
    platform::write_u32(this + 0xE7C, this as u32);
    platform::call1(0x8016_9CD0, (this + 0x1090) as u32);
    platform::call1(0x8016_8D10, (this + 0x10D0) as u32);
    platform::write_u32(this + 0x10D0, crate::platform::rel(0x80C6_0960));
    platform::call5(
        0x802D_C9A0,
        (this + 0x1114) as u32,
        fn_80c04c80 as *const () as usize as u32,
        fn_80c04cc0 as *const () as usize as u32,
        0x114,
        1,
    );
    let tail = platform::read_u32(crate::platform::rel(0x80C5_7BEC));
    platform::write_u32(this + 0x1228, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    platform::write_u32(this + 0x122C, crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    platform::write_u32(this + 0x1230, tail);
    this
}

/// Destroys the object's `0x80168D80` base and optionally releases it.
///
/// The base teardown runs whenever the object is non-null; the allocation
/// release runs only when `free_it` is positive.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c840`, address `0x80C1C840`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c840_FUN_80c1c840.c`.
///
/// # Arguments
/// * `this` - object to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x80168D80(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or an object compatible with that teardown.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_80c1c840(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8016_8D80, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Steps the `+0x394` controller and advances the phase counter.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1cc80`, address `0x80C1CC80`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1cc80_FUN_80c1cc80.c`.
///
/// # Arguments
/// * `actor` - actor with the controller `+0x394` and phase counter `+0x1084`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call and a `+1` on the signed phase counter.
///
/// # Safety
/// The controller vtable at `+0x394` must be readable.
///
/// # Confidence
/// high - the slot, the increment and the return value are literal.
pub unsafe fn fn_80c1cc80(actor: usize) -> u32 {
    vcall1(actor + 0x394, 0x10, (actor + 0x394) as u32);
    platform::write_i32(actor + 0x1084, platform::read_i32(actor + 0x1084) + 1);
    1
}

/// Calls slot `+0x11C` on the object returned by `0x80162D00`.
///
/// The call is skipped when `+0x770` is zero or when `0x80162D00` returns null.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d0b0`, address `0x80C1D0B0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d0b0_FUN_80c1d0b0.c`.
///
/// # Arguments
/// * `actor` - actor with the target selector `+0x770`.
///
/// # Side effects
/// One constructor call and one class-slot call.
///
/// # Safety
/// The returned target must hold a class vtable at `+0x60`.
///
/// # Confidence
/// medium - the `+0x770` guard is exact; `0x80162D00` is printed without
/// arguments and the virtual call without them, so both inputs are
/// reconstructed by the sibling convention.
pub unsafe fn fn_80c1d0b0(actor: usize) {
    let mut target = 0usize;
    if platform::read_u32(actor + 0x770) != 0 {
        target = platform::call1(0x8016_2D00, platform::read_u32(actor + 0x770)) as usize;
    }
    if target != 0 {
        class_call1(target, 0x11C, target as u32);
    }
}

/// Returns `80` when either `+0x5F8` query succeeds, `40` otherwise.
///
/// Slot `+0x0C` is tested first; only when it returns zero is slot `+0x10`
/// tested. A true result selects the halfword at `0x80C600CA` (`0x50` = 80),
/// a false result the halfword at `0x80C600CC` (`0x28` = 40).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d130`, address `0x80C1D130`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d130_FUN_80c1d130.c`.
///
/// # Arguments
/// * `actor` - actor with the query object `+0x5F8`.
///
/// # Returns
/// `80` or `40`, sign-extended from the stored halfword.
///
/// # Side effects
/// Up to two virtual calls; no stores.
///
/// # Safety
/// The query object must hold a readable vtable.
///
/// # Confidence
/// high - both slots and both halfword addresses are literal.
pub unsafe fn fn_80c1d130(actor: usize) -> i32 {
    let object = platform::read_u32(actor + 0x5F8) as usize;
    let mut flagged = true;
    if vcall1(object, 0x0C, object as u32) == 0
        && vcall1(object, 0x10, object as u32) == 0
    {
        flagged = false;
    }
    let value = if flagged {
        read_i16(crate::platform::rel(0x80C6_00CA))
    } else {
        read_i16(crate::platform::rel(0x80C6_00CC))
    };
    value as i32
}

/// Tests a two-float point against the actor's zero-margin box.
///
/// The box is the origin at `+0x1228/+0x122C` plus the four margins at
/// `0x80C60104/08/0C/10`. All four margins are zero in this analysis image, so
/// the test degenerates to equality with the origin, but the margins are still
/// loaded from their original addresses.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d2d0`, address `0x80C1D2D0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d2d0_FUN_80c1d2d0.c`.
///
/// # Arguments
/// * `actor` - actor with the box origin `+0x1228/+0x122C`.
/// * `point` - pointer to the two `f32` coordinates to test.
///
/// # Returns
/// `1` when the point is inside both ranges, `0` otherwise.
///
/// # Side effects
/// None; four float loads from the data section.
///
/// # Safety
/// `point` must be readable for two floats.
///
/// # Confidence
/// high - the four comparisons and the return values are literal.
pub unsafe fn fn_80c1d2d0(actor: usize, point: usize) -> u32 {
    let x = platform::read_f32(point);
    let y = platform::read_f32(point + 4);
    let origin_x = platform::read_f32(actor + 0x1228);
    let origin_y = platform::read_f32(actor + 0x122C);

    if origin_x + platform::read_f32(crate::platform::rel(0x80C6_0104)) <= x
        && x <= origin_x + platform::read_f32(crate::platform::rel(0x80C6_010C))
        && origin_y + platform::read_f32(crate::platform::rel(0x80C6_0108)) <= y
        && y <= origin_y + platform::read_f32(crate::platform::rel(0x80C6_0110))
    {
        1
    } else {
        0
    }
}

/// Returns the low bound plus a bounded random count.
///
/// The two words at `0x80C60130`/`0x80C60134` are the low bound and the count
/// bound. When low < bound the helper `0x800B2ED0` is called with
/// `bound + 1 - low`, which yields a value in `[0, bound - low]`; that value is
/// added to the low bound. When low >= bound the low bound is returned.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d6f0`, address `0x80C1D6F0`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d6f0_FUN_80c1d6f0.c`.
///
/// # Arguments
/// None in the export; [`fn_80c1e420`] calls it with the actor even though the
/// body reads only the two globals (the dropped argument is harmless in EABI).
///
/// # Returns
/// A signed value in `[low, bound]` (the analysis image holds `0` and `2`).
///
/// # Side effects
/// One random helper call.
///
/// # Safety
/// None beyond the helper being callable.
///
/// # Confidence
/// medium - the arithmetic and the branch are exact; `0x800B2ED0` is an
/// unresolved DOL helper whose inclusive range is inferred from `bound + 1`.
pub unsafe fn fn_80c1d6f0() -> i32 {
    let low = platform::read_i32(crate::platform::rel(0x80C6_0130));
    let bound = platform::read_i32(crate::platform::rel(0x80C6_0134));
    if low < bound {
        low + platform::call1(0x800B_2ED0, (bound + 1 - low) as u32) as i32
    } else {
        low
    }
}

/// Selects clip `0x4DB` or `0x4DC` from the `+0x5F8` query.
///
/// Slot `+0x10` is tested first: non-zero selects `0x4DB`. Only when it returns
/// zero is slot `+0x14` tested; non-zero selects `0x4DC`, zero leaves the
/// controller untouched.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d780`, address `0x80C1D780`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d780_FUN_80c1d780.c`.
///
/// # Arguments
/// * `actor` - actor with the query object `+0x5F8` and controller `+0x544`.
///
/// # Side effects
/// Up to two query calls and one controller call.
///
/// # Safety
/// Both vtable objects must be valid.
///
/// # Confidence
/// high - the two clip ids and the branch order are literal.
pub unsafe fn fn_80c1d780(actor: usize) {
    let object = platform::read_u32(actor + 0x5F8) as usize;
    let clip = if vcall1(object, 0x10, object as u32) != 0 {
        0x4DBu32
    } else if vcall1(object, 0x14, object as u32) != 0 {
        0x4DCu32
    } else {
        return;
    };
    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, clip, 0);
}

/// Per-frame update for the `0x1238` actor.
///
/// The model object is stepped first. The signed timer at `+0xE74` decays by
/// the constant at `0x80C600F4` (7) and is clamped at `0x80C600F8` (0). At
/// phase `0x80C60118` (15) the object at `+0x148` is stepped and bit 3 of the
/// flag word at `+0x120` is cleared. At phase `0x80C6011C` (0) the two
/// `+0x6A4` triggers drive the model switch at `+0x67C`; the first also clears
/// `+0x540`. The effect controller then receives the actor position, and when
/// the animation at `+0x644` has finished the class slot `+0xD4` is called with
/// the BSS descriptor `0x80C6E6C4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1dbc0`, address `0x80C1DBC0`, size 340 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1dbc0_FUN_80c1dbc0.c`.
///
/// # Arguments
/// * `actor` - actor with the `0x1238` layout documented at the top of the
///   wave-13 section.
///
/// # Side effects
/// Timer and flag writes, one model step, one ground probe, two optional model
/// switches, one effect-controller call and one class call.
///
/// # Safety
/// Every sub-object whose vtable is used (`+0x604`, `+0x1114`, `+0x60`) must be
/// initialized; `0x80C6E6C4` must be a valid BSS descriptor.
///
/// # Confidence
/// high - every offset, constant and call is literal; the BSS descriptor is
/// passed through unchanged.
pub unsafe fn fn_80c1dbc0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);

    let mut timer = platform::read_i32(actor + 0xE74) - platform::read_i32(crate::platform::rel(0x80C6_00F4));
    if timer < platform::read_i32(crate::platform::rel(0x80C6_00F8)) {
        timer = platform::read_i32(crate::platform::rel(0x80C6_00F8));
    }
    platform::write_i32(actor + 0xE74, timer);

    platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32);

    if platform::read_i32(actor + 0x1084) == platform::read_i32(crate::platform::rel(0x80C6_0118)) {
        platform::call1(0x8008_C380, (actor + 0x148) as u32);
        platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) & 0xFFFF_FFF7);
    }

    if platform::read_i32(actor + 0x1084) == platform::read_i32(crate::platform::rel(0x80C6_011C)) {
        let table = platform::read_u32(actor + 0x6A4) as usize;
        if platform::read_u32(table + 0x04) != 0 {
            platform::write_u32(actor + 0x540, 0);
            platform::call2(0x8016_6110, (actor + 0x67C) as u32, 0);
        }
        if platform::read_u32(table + 0x3C) != 0 {
            platform::call2(0x8016_6110, (actor + 0x67C) as u32, 1);
        }
    }

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    vcall4(
        actor + 0x1114,
        0xB0,
        (actor + 0x1114) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if platform::call1(0x8016_9020, (actor + 0x644) as u32) != 0 {
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_E6C4));
    }
}

/// Per-frame attack update for the `0x1238` actor.
///
/// The model object is stepped, the signed timer at `+0xE74` rises by the
/// constant at `0x80C600F0` (7) and is clamped at `0x80C600FC` (255). The
/// ground probe and the effect-controller position call follow. When the
/// animation at `+0x644` has finished, the code builds a two-float point from
/// `+0xAC/+0xB0` and, when the retry counter `+0x1080` is below 1, probes the
/// lists `0x85` and `0x51` (`0x80C1D350`) and the third list with
/// `0x80C1D430`. Only when all three probes return non-zero is the retry counter
/// reseeded by [`fn_80c1d6f0`], the class slot `+0x4B0` called and the state
/// descriptor `0x80C6E744` set. Otherwise the counter is decremented and
/// `0x80C6E684` is set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1e420`, address `0x80C1E420`, size 380 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1e420_FUN_80c1e420.c`.
///
/// # Arguments
/// * `actor` - actor with the `0x1238` layout documented at the top of the
///   wave-13 section.
///
/// # Side effects
/// Timer write, one model step, one ground probe, up to three collision probes,
/// the effect-controller call, the retry-counter write and one class call.
///
/// # Safety
/// Every probed list and every vtable object must be valid.
///
/// # Confidence
/// medium - the branch order, constants and stores are literal; the export
/// prints `FUN_80c1d6f0` with a dropped actor argument.
pub unsafe fn fn_80c1e420(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);

    let mut timer = platform::read_i32(actor + 0xE74) + platform::read_i32(crate::platform::rel(0x80C6_00F0));
    if platform::read_i32(crate::platform::rel(0x80C6_00FC)) < timer {
        timer = platform::read_i32(crate::platform::rel(0x80C6_00FC));
    }
    platform::write_i32(actor + 0xE74, timer);

    platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    vcall4(
        actor + 0x1114,
        0xB0,
        (actor + 0x1114) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if platform::call1(0x8016_9020, (actor + 0x644) as u32) == 0 {
        return;
    }

    let mut probe_point = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
    ]);
    let found = platform::read_i32(actor + 0x1080) < 1
        && platform::call3(crate::platform::rel(0x80C1_D350), actor as u32, probe_point.as_mut_ptr() as u32, 0x85) != 0
        && platform::call3(crate::platform::rel(0x80C1_D350), actor as u32, probe_point.as_mut_ptr() as u32, 0x51) != 0
        && fn_80c1d430(actor, probe_point.as_mut_ptr() as usize) != 0;

    if found {
        platform::write_u32(actor + 0x1080, fn_80c1d6f0() as u32);
        class_call1(actor, 0x4B0, actor as u32);
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_E744));
    } else {
        platform::write_i32(actor + 0x1080, platform::read_i32(actor + 0x1080) - 1);
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_E684));
    }
}

/// Rejects a point when any actor of the given type is close and lower.
///
/// Walks the `0x80162D50(type, cursor)` list. An actor rejects the point when
/// the horizontal distance to `point[0]` is below `96.0` and `point[1]` is
/// below the actor's `+0x6CED0` position height.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d350`, address `0x80C1D350`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d350_FUN_80c1d350.c`.
///
/// # Arguments
/// * `_unused` - printed but never read.
/// * `point` - pointer to the two-float point (`x`, `y`).
/// * `kind` - actor type passed to `0x80162D50`.
///
/// # Returns
/// `0` when an actor rejects the point, `1` when the list is exhausted.
///
/// # Safety
/// `point + 8` must be readable and every listed actor must be live.
///
/// # Confidence
/// high - the loop, the radius and the two comparisons are literal.
pub unsafe fn fn_80c1d350(_unused: u32, point: usize, kind: u32) -> u32 {
    let radius = platform::read_f32(crate::platform::rel(0x80C6_01B0)) as f64; // 96.0
    let mut cursor = platform::call2(0x8016_2D50, kind, 0) as usize;

    loop {
        if cursor == 0 {
            return 1;
        }

        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        let mut reject = false;
        if ((platform::read_f32(cursor + 0xAC) - platform::read_f32(point)) as f64).abs()
            < radius
        {
            platform::call2(
                0x8006_CED0,
                position.as_mut_ptr() as u32,
                cursor as u32,
            );
            if platform::read_f32(point + 4) < f32::from_bits(position[1]) {
                reject = true;
            }
        }

        if reject {
            return 0;
        }
        cursor = platform::call2(0x8016_2D50, kind, cursor as u32) as usize;
    }
}

/// Scans 64 slots for an actor of class `0x8082F7C8` whose X range contains
/// the probe point.
///
/// The point is supplied by the caller and the slot array starts at
/// `actor + 0xE80`. An actor matches when
/// `actor.x <= point.x <= actor.x + 16.0 * width(actor)`. The function returns
/// `0` on a match and `1` after all 64 slots.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d430`, address `0x80C1D430`, size 276 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d430_FUN_80c1d430.c`.
/// - Removed: the `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads
///   the two arguments from the incoming `r3`/`r4` (`mr r29,r3`, `mr r26,r4`)
///   and returns the `li r3,0`/`li r3,1` word the old call carried as its
///   argument.
///
/// # Arguments
/// * `actor` - actor with the `+0xE80` slot array and the `+0x394` controller.
/// * `point` - pointer to the two-float probe point.
///
/// # Returns
/// `0` when a listed actor contains the point, `1` when the scan is exhausted.
///
/// # Side effects
/// 64 list probes and one `0x807100C0` width query per slot.
///
/// # Safety
/// The slot array must hold 64 readable pointers (null slots are not filtered)
/// and the probe point must be readable.
///
/// # Confidence
/// medium - the loop bound, the `16.0` band and the class tag are literal; the
/// caller `fn_80c1e420` supplies the two arguments.
pub unsafe fn fn_80c1d430(actor: usize, point: usize) -> u32 {
    let mut index = 0u32;
    let result;
    loop {
        let slot = platform::read_u32(actor + 0xE80 + index as usize * 4) as usize;
        let list = vcall1(slot + 0x394, 0x28, (slot + 0x394) as u32) as usize;
        let tag = vcall2(list, 0x14, list as u32, crate::platform::rel(0x8082_F7C8));
        if tag != 0
            && platform::read_f32(slot + 0xAC) <= platform::read_f32(point)
            && platform::read_f32(point)
                <= platform::read_f32(slot + 0xAC)
                    + platform::read_f32(crate::platform::rel(0x80C5_7BFC))
                        * platform::call1(crate::platform::rel(0x8071_00C0), slot as u32) as f32
        {
            result = 0;
            break;
        }
        index += 1;
        if index > 0x3F {
            result = 1;
            break;
        }
    }
    result
}

/// Scans 64 slots for a class `0x8082F788` actor whose box contains the probe
/// point.
///
/// The point is supplied by the caller; the box offsets are read from
/// `0x80C601BC..0x80C601C8` (all zero in this image). An actor matches when the
/// point lies in
/// `[actor.x, actor.x + 16.0 * width]` on X and
/// `[actor.y - 16.0 * height, actor.y]` on Y. Returns `0` on a match and `1`
/// after all 64 slots.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1d550`, address `0x80C1D550`, size 404 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1d550_FUN_80c1d550.c`.
/// - Removed: the `_restgpr_27` epilogue call (`0x802DCDC0`); the matching
///   `_savegpr_27` prologue (`0x802DCD74`) was never modelled. `actor`/`point`
///   are already the incoming `r3`/`r4` (`mr r29,r3`) and `result` is already
///   the `li r3,0`/`li r3,1` return word.
///
/// # Arguments
/// * `actor` - actor with the `+0xE80` slot array and the `+0x394` controller.
/// * `point` - pointer to the two-float probe point.
///
/// # Returns
/// `0` when a listed actor contains the point, `1` when the scan is exhausted.
///
/// # Side effects
/// 64 list probes plus `0x807100C0`/`0x807100F0` per slot.
///
/// # Safety
/// The slot array, the point and both width/height sources must be readable.
///
/// # Confidence
/// medium - the box comparisons are literal; the two width/height helpers and
/// the four `0x80C601BC..0x80C601C8` offsets have unproven meanings.
pub unsafe fn fn_80c1d550(actor: usize, point: usize) -> u32 {
    let px = platform::read_f32(point);
    let py = platform::read_f32(point + 4);
    let low_y = py + platform::read_f32(crate::platform::rel(0x80C6_01C0));
    let high_y = py + platform::read_f32(crate::platform::rel(0x80C6_01C8));
    let low_x = px + platform::read_f32(crate::platform::rel(0x80C6_01BC));
    let high_x = px + platform::read_f32(crate::platform::rel(0x80C6_01C4));

    let mut index = 0u32;
    let result;
    loop {
        let slot = platform::read_u32(actor + 0xE80 + index as usize * 4) as usize;
        let list = vcall1(slot + 0x394, 0x28, (slot + 0x394) as u32) as usize;
        let tag = vcall2(list, 0x14, list as u32, crate::platform::rel(0x8082_F788));
        if tag != 0
            && platform::read_f32(slot + 0xAC) < high_x
            && low_x
                < platform::read_f32(slot + 0xAC)
                    + platform::read_f32(crate::platform::rel(0x80C5_7BFC))
                        * platform::call1(crate::platform::rel(0x8071_00C0), slot as u32) as f32
            && platform::read_f32(slot + 0xB0)
                - (platform::read_f32(crate::platform::rel(0x80C5_7BFC))
                    * platform::call1(crate::platform::rel(0x8071_00F0), slot as u32) as f32)
                < high_y
            && low_y < platform::read_f32(slot + 0xB0)
        {
            result = 0;
            break;
        }
        index += 1;
        if index > 0x3F {
            result = 1;
            break;
        }
    }
    result
}

/// Swaps the two 32-bit words addressed by the arguments.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1df40`, address `0x80C1DF40`, size 20 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1df40_FUN_80c1df40.c`.
///
/// # Arguments
/// * `a` - first word.
/// * `b` - second word.
///
/// # Side effects
/// Writes both words.
///
/// # Safety
/// Both addresses must be readable and writable 32-bit words.
///
/// # Confidence
/// high - the three moves are literal.
pub unsafe fn fn_80c1df40(a: usize, b: usize) {
    let tmp = platform::read_u32(a);
    platform::write_u32(a, platform::read_u32(b));
    platform::write_u32(b, tmp);
}
