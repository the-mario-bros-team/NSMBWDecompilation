//! `daEnBossKameck_c`: 45 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c1d430Slot, Rec80c1d550Slot, Rec80c213c0Current, RecDEnTorideKokoopaUnk6a4, RecResultOf80162d50Kamek};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEnBoss, DEnTorideKokoopa, DaEnBossKameck};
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
pub unsafe fn da_en_boss_kameck_initialize_state_fumi_hit(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 5]);
    clip[0] = platform::call2(0x8023_A190, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C5_FFF8));
    platform::call5(
        0x8016_5FD0,
        (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall2(
        actor + DEnTorideKokoopa::OFFSET_MODEL,
        0x18,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
    );
    call_f64_2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x80C5_7BEC)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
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
pub unsafe fn da_en_boss_kameck_da_en_boss_kameck_c(this: usize) -> usize {
    platform::call1(0x800A_88A0, this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x80C6_01CC));
    DaEnBossKameck::at(this).set_ramp_level(0);
    DaEnBossKameck::at(this).set_unk_e78(crate::platform::rel(0x80C6_0810));
    DaEnBossKameck::at(this).set_self_ptr(this as u32);
    platform::call1(0x8016_9CD0, (this + DaEnBossKameck::OFFSET_MODEL_1090) as u32);
    platform::call1(0x8016_8D10, (this + DaEnBossKameck::OFFSET_ANIM_10D0) as u32);
    DaEnBossKameck::at(this).set_anim_10d0(crate::platform::rel(0x80C6_0960));
    platform::call5(
        0x802D_C9A0,
        (this + DaEnBossKameck::OFFSET_UNK_1114) as u32,
        crate::platform::rel(0x80C0_4C80usize) as u32,
        crate::platform::rel(0x80C0_4CC0usize) as u32,
        0x114,
        1,
    );
    let tail = platform::read_u32(crate::platform::rel(0x80C5_7BEC));
    DaEnBossKameck::at(this).set_origin_x(f32::from_bits(DBaseActor::at(this as usize).pos().x().to_bits()));
    DaEnBossKameck::at(this).set_origin_y(f32::from_bits(DBaseActor::at(this as usize).pos().y().to_bits()));
    DaEnBossKameck::at(this).set_unk_1230(tail);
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
pub unsafe fn clear_base_and_release_80c1c840(this: usize, free_it: i32) -> usize {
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
pub unsafe fn step_controller_advance_phase_80c1cc80(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
    DaEnBossKameck::at(actor).set_phase(DaEnBossKameck::at(actor).phase() + 1);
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
pub unsafe fn call_target_slot_11c_80c1d0b0(actor: usize) {
    let mut target = 0usize;
    if DEnTorideKokoopa::at(actor).base_id() != 0 {
        target = platform::call1(0x8016_2D00, DEnTorideKokoopa::at(actor).base_id()) as usize;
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
pub unsafe fn select_halfword_by_query_80c1d130(actor: usize) -> i32 {
    let object = DEnBoss::at(actor).hit_points() as usize;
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
pub unsafe fn test_point_in_box_80c1d2d0(actor: usize, point: usize) -> u32 {
    let x = platform::read_f32(point);
    let y = platform::read_f32(point + 4);
    let origin_x = DaEnBossKameck::at(actor).origin_x();
    let origin_y = DaEnBossKameck::at(actor).origin_y();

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
/// None in the export; [`da_en_boss_kameck_execute_state_appear`] calls it with the actor even though the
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
pub unsafe fn random_count_above_low_80c1d6f0() -> i32 {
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
pub unsafe fn play_sound_4db_or_4dc_80c1d780(actor: usize) {
    let object = DEnBoss::at(actor).hit_points() as usize;
    let clip = if vcall1(object, 0x10, object as u32) != 0 {
        0x4DBu32
    } else if vcall1(object, 0x14, object as u32) != 0 {
        0x4DCu32
    } else {
        return;
    };
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, clip, 0);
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
pub unsafe fn da_en_boss_kameck_execute_state_disappear(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);

    let mut timer = DaEnBossKameck::at(actor).ramp_level() - platform::read_i32(crate::platform::rel(0x80C6_00F4));
    if timer < platform::read_i32(crate::platform::rel(0x80C6_00F8)) {
        timer = platform::read_i32(crate::platform::rel(0x80C6_00F8));
    }
    DaEnBossKameck::at(actor).set_ramp_level(timer);

    platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32);

    if DaEnBossKameck::at(actor).phase() == platform::read_i32(crate::platform::rel(0x80C6_0118)) {
        platform::call1(0x8008_C380, (actor + DActor::OFFSET_CC) as u32);
        DBaseActor::at(actor).set_flags_120(DBaseActor::at(actor).flags_120() & 0xFFFF_FFF7);
    }

    if DaEnBossKameck::at(actor).phase() == platform::read_i32(crate::platform::rel(0x80C6_011C)) {
        let table = DEnTorideKokoopa::at(actor).unk_6a4() as usize;
        if RecDEnTorideKokoopaUnk6a4::at(table).unk_4() != 0 {
            DEnBoss::at(actor).set_hit_timer(0);
            platform::call2(0x8016_6110, (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32, 0);
        }
        if RecDEnTorideKokoopaUnk6a4::at(table).unk_3c() != 0 {
            platform::call2(0x8016_6110, (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32, 1);
        }
    }

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        DBaseActor::at(actor).pos().z().to_bits(),
    ]);
    vcall4(
        actor + DaEnBossKameck::OFFSET_UNK_1114,
        0xB0,
        (actor + DaEnBossKameck::OFFSET_UNK_1114) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0 {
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
/// reseeded by [`random_count_above_low_80c1d6f0`], the class slot `+0x4B0` called and the state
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
pub unsafe fn da_en_boss_kameck_execute_state_appear(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);

    let mut timer = DaEnBossKameck::at(actor).ramp_level() + platform::read_i32(crate::platform::rel(0x80C6_00F0));
    if platform::read_i32(crate::platform::rel(0x80C6_00FC)) < timer {
        timer = platform::read_i32(crate::platform::rel(0x80C6_00FC));
    }
    DaEnBossKameck::at(actor).set_ramp_level(timer);

    platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        DBaseActor::at(actor).pos().z().to_bits(),
    ]);
    vcall4(
        actor + DaEnBossKameck::OFFSET_UNK_1114,
        0xB0,
        (actor + DaEnBossKameck::OFFSET_UNK_1114) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    if platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) == 0 {
        return;
    }

    let mut probe_point = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
    ]);
    let found = DaEnBossKameck::at(actor).cooldown() < 1
        && platform::call3(crate::platform::rel(0x80C1_D350), actor as u32, probe_point.as_mut_ptr() as u32, 0x85) != 0
        && platform::call3(crate::platform::rel(0x80C1_D350), actor as u32, probe_point.as_mut_ptr() as u32, 0x51) != 0
        && platform::in_frame(crate::platform::rel(0x80C1_D430u32), || scan_slots_for_class_x_range_80c1d430(actor, probe_point.as_mut_ptr() as usize)) != 0;

    if found {
        DaEnBossKameck::at(actor).set_cooldown((platform::in_frame(crate::platform::rel(0x80C1_D6F0u32), || random_count_above_low_80c1d6f0()) as u32) as i32);
        class_call1(actor, 0x4B0, actor as u32);
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_E744));
    } else {
        DaEnBossKameck::at(actor).set_cooldown(DaEnBossKameck::at(actor).cooldown() - 1);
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
pub unsafe fn check_no_nearby_actor_above_point_80c1d350(_unused: u32, point: usize, kind: u32) -> u32 {
    let radius = platform::read_f32(crate::platform::rel(0x80C6_01B0)) as f64; // 96.0
    let mut cursor = platform::call2(0x8016_2D50, kind, 0) as usize;

    loop {
        if cursor == 0 {
            return 1;
        }

        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        let mut reject = false;
        if ((RecResultOf80162d50Kamek::at(cursor).unk_ac() - platform::read_f32(point)) as f64).abs()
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
/// caller `da_en_boss_kameck_execute_state_appear` supplies the two arguments.
pub unsafe fn scan_slots_for_class_x_range_80c1d430(actor: usize, point: usize) -> u32 {
    let mut index = 0u32;
    let result;
    loop {
        let slot = platform::read_u32(actor + DaEnBossKameck::OFFSET_UNK_E80 + index as usize * 4) as usize;
        let list = vcall1(slot + Rec80c1d430Slot::OFFSET_UNK_394, 0x28, (slot + Rec80c1d430Slot::OFFSET_UNK_394) as u32) as usize;
        let tag = vcall2(list, 0x14, list as u32, crate::platform::rel(0x8082_F7C8));
        if tag != 0
            && Rec80c1d430Slot::at(slot).unk_ac() <= platform::read_f32(point)
            && platform::read_f32(point)
                <= Rec80c1d430Slot::at(slot).unk_ac()
                    + platform::read_f32(crate::platform::rel(0x80C5_7BFC))
                        * platform::call1(crate::platform::rel(0x8071_00C0), slot as u32) as i32 as f32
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
pub unsafe fn scan_slots_for_class_box_80c1d550(actor: usize, point: usize) -> u32 {
    let px = platform::read_f32(point);
    let py = platform::read_f32(point + 4);
    let low_y = py + platform::read_f32(crate::platform::rel(0x80C6_01C0));
    let high_y = py + platform::read_f32(crate::platform::rel(0x80C6_01C8));
    let low_x = px + platform::read_f32(crate::platform::rel(0x80C6_01BC));
    let high_x = px + platform::read_f32(crate::platform::rel(0x80C6_01C4));

    let mut index = 0u32;
    let result;
    loop {
        // observed 0x80C1D5D4, 0x80C1D60C, 0x80C1D654, 0x80C1D68C: the slot
        // word is loaded again before each of the four tests.
        let read_slot = || {
            platform::read_u32(actor + DaEnBossKameck::OFFSET_UNK_E80 + index as usize * 4) as usize
        };
        let slot = read_slot();
        let list = vcall1(slot + Rec80c1d550Slot::OFFSET_UNK_394, 0x28, (slot + Rec80c1d550Slot::OFFSET_UNK_394) as u32) as usize;
        let tag = vcall2(list, 0x14, list as u32, crate::platform::rel(0x8082_F788));
        let unit = platform::read_f32(crate::platform::rel(0x80C5_7BFC));
        // The size calls run before the position words are read (0x80C1D630,
        // 0x80C1D668).
        let right_of_low_x = |slot: usize| {
            let width = platform::call1(crate::platform::rel(0x8071_00C0), slot as u32) as i32 as f32;
            low_x < Rec80c1d550Slot::at(slot).unk_ac() + unit * width
        };
        let below_high_y = |slot: usize| {
            let height = platform::call1(crate::platform::rel(0x8071_00F0), slot as u32) as i32 as f32;
            Rec80c1d550Slot::at(slot).unk_b0() - unit * height < high_y
        };
        let in_box = tag != 0 && {
            let slot = read_slot();
            Rec80c1d550Slot::at(slot).unk_ac() < high_x && right_of_low_x(slot)
        } && below_high_y(read_slot())
            && low_y < Rec80c1d550Slot::at(read_slot()).unk_b0();
        if in_box {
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
pub unsafe fn swap_words_80c1df40(a: usize, b: usize) {
    let tmp = platform::read_u32(a);
    platform::write_u32(a, platform::read_u32(b));
    platform::write_u32(b, tmp);
}


/// Allocates `0x1238` bytes and constructs the actor.
///
/// `// observed:` the allocation result is tested for null and the constructor
/// [`da_en_boss_kameck_da_en_boss_kameck_c`] runs only on success. The export prints the constructor with
/// no argument, but the receiver is the freshly allocated object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c1c690`, address `0x80C1C690`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c1c690_FUN_80c1c690.c`.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Allocates `0x1238` bytes through `0x801628C0` and initializes the object.
///
/// # Safety
/// The runtime allocator must be ready.
///
/// # Confidence
/// medium - allocation and guard are literal; the dropped receiver of
/// `FUN_80c1c740` is reconstructed as the allocated object.
pub unsafe fn da_en_boss_kameck_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x1238) as usize;
    if this != 0 {
        platform::in_frame(crate::platform::rel(0x80C1_C740u32), || da_en_boss_kameck_da_en_boss_kameck_c(this));
    }
    this // r3: the new actor (the constructor returns it), or 0
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c213c0`, address `0x80C213C0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c213c0_FUN_80c213c0.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn resolve_chain_probe_80c213c0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c213c0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_13C0u32), || resolve_chain_probe_80c213c0(Rec80c213c0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c214a0`, address `0x80C214A0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c214a0_FUN_80c214a0.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c214a0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21180`, address `0x80C21180`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21180_FUN_80c21180.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c21180(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x15C8`-byte actor constructor [`da_en_boss_koopa_c_class_init`]; the second
/// half [`call_interface_slot_24_80c21590`] is `0x30` bytes further on.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21560`, address `0x80C21560`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21560_FUN_80c21560.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c21560(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0x15C8`-byte actor constructor [`da_en_boss_koopa_c_class_init`]; the first
/// half [`call_interface_slot_18_80c21560`] is `0x30` bytes earlier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21590`, address `0x80C21590`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21590_FUN_80c21590.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c21590(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x80358804`.
///
/// `// inferred:` first entry of the sixteen-body run at
/// `0x80C211E0..0x80C212D0`. No decompiled caller and no relocation in this
/// module names the slot, so the owning registrar stays unknown. See
/// [`return_data_80358804_80c211e0`] for the run's common shape.
///
/// # Original
/// - Ghidra: `FUN_80c211e0` at `0x80C211E0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c211e0_FUN_80c211e0.c`
///
/// # Returns
/// `0x80358804`, an opaque `main.dol`-range word the export never
/// dereferences.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the 12-byte size matches
/// `functions.tsv`.
pub unsafe fn return_data_80358804_80c211e0() -> u32 {
    0x8035_8804
}

/// Returns the opaque state word `0x803576F4`.
///
/// `// inferred:` second entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c211f0` at `0x80C211F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c211f0_FUN_80c211f0.c`
///
/// # Returns
/// `0x803576F4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c211f0() -> u32 {
    0x8035_76F4
}

/// Returns the opaque state word `0x80358604`.
///
/// `// inferred:` third entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21200` at `0x80C21200` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21200_FUN_80c21200.c`
///
/// # Returns
/// `0x80358604`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358604_80c21200() -> u32 {
    0x8035_8604
}

/// Returns the opaque state word `0x803577F4`.
///
/// `// inferred:` fourth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21210` at `0x80C21210` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21210_FUN_80c21210.c`
///
/// # Returns
/// `0x803577F4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803577f4_80c21210() -> u32 {
    0x8035_77F4
}

/// Returns the opaque state word `0x803577B4`.
///
/// `// inferred:` fifth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21220` at `0x80C21220` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21220_FUN_80c21220.c`
///
/// # Returns
/// `0x803577B4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803577b4_80c21220() -> u32 {
    0x8035_77B4
}

/// Returns the opaque state word `0x80357734`.
///
/// `// inferred:` sixth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21230` at `0x80C21230` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21230_FUN_80c21230.c`
///
/// # Returns
/// `0x80357734`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80357734_80c21230() -> u32 {
    0x8035_7734
}

/// Returns the opaque state word `0x80358504`.
///
/// `// inferred:` seventh entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21240` at `0x80C21240` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21240_FUN_80c21240.c`
///
/// # Returns
/// `0x80358504`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358504_80c21240() -> u32 {
    0x8035_8504
}

/// Returns the opaque state word `0x80358444`.
///
/// `// inferred:` eighth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21250` at `0x80C21250` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21250_FUN_80c21250.c`
///
/// # Returns
/// `0x80358444`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358444_80c21250() -> u32 {
    0x8035_8444
}

/// Returns the opaque state word `0x80358404`.
///
/// `// inferred:` ninth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21260` at `0x80C21260` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21260_FUN_80c21260.c`
///
/// # Returns
/// `0x80358404`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358404_80c21260() -> u32 {
    0x8035_8404
}

/// Returns the opaque state word `0x803583C4`.
///
/// `// inferred:` tenth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21270` at `0x80C21270` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21270_FUN_80c21270.c`
///
/// # Returns
/// `0x803583C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803583c4_80c21270() -> u32 {
    0x8035_83C4
}

/// Returns the opaque state word `0x80358384`.
///
/// `// inferred:` eleventh entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21280` at `0x80C21280` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21280_FUN_80c21280.c`
///
/// # Returns
/// `0x80358384`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358384_80c21280() -> u32 {
    0x8035_8384
}

/// Returns the opaque state word `0x80358344`.
///
/// `// inferred:` twelfth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21290` at `0x80C21290` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21290_FUN_80c21290.c`
///
/// # Returns
/// `0x80358344`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358344_80c21290() -> u32 {
    0x8035_8344
}

/// Returns the opaque state word `0x80358304`.
///
/// `// inferred:` thirteenth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c212a0` at `0x80C212A0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c212a0_FUN_80c212a0.c`
///
/// # Returns
/// `0x80358304`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358304_80c212a0() -> u32 {
    0x8035_8304
}

/// Returns the opaque state word `0x80358744`.
///
/// `// inferred:` fourteenth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c212b0` at `0x80C212B0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c212b0_FUN_80c212b0.c`
///
/// # Returns
/// `0x80358744`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c212b0() -> u32 {
    0x8035_8744
}

/// Returns the opaque state word `0x80358704`.
///
/// `// inferred:` fifteenth entry of the sixteen-body `0x80C211E0` run (see
/// [`return_data_80358804_80c211e0`]).
///
/// # Original
/// - Ghidra: `FUN_80c212c0` at `0x80C212C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c212c0_FUN_80c212c0.c`
///
/// # Returns
/// `0x80358704`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c212c0() -> u32 {
    0x8035_8704
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` sixteenth and last entry of the run at
/// `0x80C211E0..0x80C212D0`. The next function is [`resolve_chain_probe_80c213c0`],
/// `0xF0` bytes later, which fixes the run's upper boundary.
///
/// # Original
/// - Ghidra: `FUN_80c212d0` at `0x80C212D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c212d0_FUN_80c212d0.c`
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803586c4_80c212d0() -> u32 {
    0x8035_86C4
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first of the 8-entry 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730`; the previous inventory entry is `FUN_80c1c690`
/// at `0x80C1C690` (48 bytes); the next is `FUN_80c1c6d0` at `0x80C1C6D0` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c1c6c0` at `0x80C1C6C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c6c0_FUN_80c1c6c0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c6c0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 2 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c6d0` at `0x80C1C6D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c6d0_FUN_80c1c6d0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c6d0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 3 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c6e0` at `0x80C1C6E0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c6e0_FUN_80c1c6e0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c6e0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 4 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c6f0` at `0x80C1C6F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c6f0_FUN_80c1c6f0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c6f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 5 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c700` at `0x80C1C700` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c700_FUN_80c1c700.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c700() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 6 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c710` at `0x80C1C710` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c710_FUN_80c1c710.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c710() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 7 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c720` at `0x80C1C720` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c720_FUN_80c1c720.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c720() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 8 of 8 in the 12-byte constant-return run at
/// `0x80C1C6C0..0x80C1C730` (head: [`return_data_80377a04_80c1c6c0`]).
///
/// # Original
/// - Ghidra: `FUN_80c1c730` at `0x80C1C730` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c1c730_FUN_80c1c730.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80377a04_80c1c730() -> u32 {
    0x8037_7A04
}
