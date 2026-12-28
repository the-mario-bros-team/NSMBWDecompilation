//! `daIceBall_c`: 22 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::layouts::{DActor, DBaseActor, DaIceBall};
use crate::game::worldmap::*;


/// Reports whether the iceball is clear of terrain at its current position.
///
/// # Original
/// - Ghidra: `FUN_80123740` at `0x80123740` (176 bytes)
/// - Symbol: `daIceBall_c::checkInitVanish()`
/// - Evidence: `work/ghidra/main-gb/export/80123740_FUN_80123740.c`
///
/// # Arguments
/// * `object` - iceball actor; `+0x38D` selects the player and `+0x38F` is the
///   layer byte handed to the probe.
///
/// # Returns
/// `1` when the height field is already busy, or when the probe reports a hit;
/// `0` otherwise.
///
/// # Side effects
/// One height-field query and one six-argument probe; no writes to the actor.
///
/// # Safety
/// `object` and the player returned by `0x8005F900` must be live.
///
/// # Confidence
/// medium - every load and call is literal; the export passes three overlapping
/// stack views, reproduced here as one four-word ring and one three-word sink.
pub unsafe fn da_ice_ball_check_init_vanish(object: usize) -> u32 {
    if platform::call2(FUN_8006FA40, (object + 0x1EC) as u32, 0) != 0 {
        return 1;
    }
    let player = platform::call1(
        FUN_8005F900,
        DActor::at(object).owner_player() as i32 as u32,
    ) as usize;
    // observed: ring[0] is 0.0f; ring[1..4] hold the actor position. The probe
    // receives `ring` as its 16-byte record and `ring + 4` as a 3-float point.
    let mut ring = crate::platform::GuestLocal::new( [0u32; 4]);
    ring[0] = platform::read_u32(R2_5A10_ZERO);
    ring[1] = DBaseActor::at(object).pos().x().to_bits();
    ring[2] = DBaseActor::at(object).pos().y().to_bits();
    ring[3] = DBaseActor::at(object).pos().z().to_bits();
    // observed: the sink triple is (player+0xAC, object+0xB0, object+0xB4).
    let mut sink = crate::platform::GuestLocal::new( [0u32; 3]);
    sink[0] = DBaseActor::at(player).pos().x().to_bits();
    sink[1] = DBaseActor::at(object).pos().y().to_bits();
    sink[2] = DBaseActor::at(object).pos().z().to_bits();
    let hit = platform::call6(
        FUN_80075FD0,
        sink.as_ptr() as u32,
        ring.as_ptr().add(1) as u32,
        ring.as_ptr() as u32,
        DActor::at(object).layer() as u32,
        1,
        0,
    );
    (hit != 0) as u32
}

/// Probes the ground ten units above the actor and returns the surface height.
///
/// # Original
/// - Ghidra: `FUN_801237f0` at `0x801237F0` (180 bytes)
/// - Symbol: `daIceBall_c::checkInitLine(float&)`
/// - Evidence: `work/ghidra/main-gb/export/801237f0_FUN_801237f0.c`
///
/// # Arguments
/// * `object` - iceball actor.
/// * `out` - address that receives the surface height on success.
///
/// # Returns
/// `1` when the probe hits and the surface lies in `(y - 3, y + 10]`;
/// `0` otherwise.
///
/// # Side effects
/// Writes the probed height to `out` only on success.
///
/// # Safety
/// `object` must be live and `out..out+4` writable.
///
/// # Confidence
/// high - the probe call, the band arithmetic and the single conditional store
/// are literal.
pub unsafe fn da_ice_ball_check_init_line(object: usize, out: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
    probe[0] = DBaseActor::at(object).pos().x().to_bits();
    probe[1] = (DBaseActor::at(object).pos().y() + read_f32(R2_5A04_TEN)).to_bits();
    probe[2] = DBaseActor::at(object).pos().z().to_bits();
    let mut surface = crate::platform::GuestLocal::<u32>::new( 0u32);
    let hit = platform::call5(
        FUN_800757B0,
        probe.as_ptr() as u32,
        ((surface.as_mut_ptr() as *mut u32)) as u32,
        DActor::at(object).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    let surface_f = f32::from_bits(*surface);
    if hit == 0
        || f32::from_bits(probe[1]) <= surface_f
        || surface_f < DBaseActor::at(object).pos().y() - read_f32(R2_5A00_THREE)
    {
        0
    } else {
        write_f32(out, surface_f);
        1
    }
}

/// Publishes the actor position and the `120.0` lifetime to the `+0x40C` child.
///
/// # Original
/// - Ghidra: `FUN_801238b0` at `0x801238B0` (96 bytes)
/// - Symbol: `daIceBall_c::lightProc()`
/// - Evidence: `work/ghidra/main-gb/export/801238b0_FUN_801238b0.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0xAC..+0xB4` to `+0x410..+0x418`, writes `120.0f` to `+0x41C`,
/// then calls virtual slot `0x0C` of the `+0x40C` object.
///
/// # Safety
/// `object` must be live and `+0x40C` must hold a valid vtable pointer.
///
/// # Confidence
/// high - the four stores and the virtual call are literal.
pub unsafe fn da_ice_ball_light_proc(object: usize) {
    DaIceBall::at(object).set_unk_410(DBaseActor::at(object).pos().x().to_bits());
    DaIceBall::at(object).set_unk_414(DBaseActor::at(object).pos().y().to_bits());
    DaIceBall::at(object).set_unk_418(DBaseActor::at(object).pos().z().to_bits());
    DaIceBall::at(object).set_unk_41c(platform::read_u32(G_802F4D0C));
    vcall0(object + 0x40C, 0x0C);
}

/// Runs the `+0x60` frame slot and posts event `0x80375B58`.
///
/// # Original
/// - Ghidra: `FUN_80123910` at `0x80123910` (84 bytes)
/// - Symbol: `daIceBall_c::setEatTongue(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80123910_FUN_80123910.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `0x98` of `+0x60`, then slot `0x18` of `+0x394` with the
/// event record `0x80375B58`.
///
/// # Safety
/// Both sub-objects must be live with readable vtables.
///
/// # Confidence
/// high - both virtual calls and the event address are literal.
pub unsafe fn da_ice_ball_set_eat_tongue(object: usize) {
    let vtable = crate::platform::read_u32(object + 0x60) as usize;
    crate::platform::call1(
        crate::platform::read_u32(vtable + 0x98) as usize,
        object as u32,
    );
    vcall1(object + 0x394, 0x18, WM_EVENT_80375B58 as u32);
}

/// Advances the `+0x2DC` collider and reports whether the `+0x274` flags are set.
///
/// # Original
/// - Ghidra: `FUN_80123970` at `0x80123970` (144 bytes)
/// - Symbol: `daIceBall_c::bgCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80123970_FUN_80123970.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// `true` when any bit of `+0x274 & 0x3C1FE03F` is set after the two
/// height-field resets.
///
/// # Side effects
/// Sets bit `0x8000` of `+0x274` when the collider test succeeds, then resets
/// the `+0x1EC` height state twice.
///
/// # Safety
/// `object` must be live and the `+0x1EC`/`+0x2DC` sub-objects readable.
///
/// # Confidence
/// high - the mask, the bit set and the two resets are literal.
pub unsafe fn da_ice_ball_bg_check(object: usize) -> bool {
    let value = platform::call1(FUN_8006DB30, (object + 0x1EC) as u32);
    if platform::call4(FUN_800D9940, (object + 0x2DC) as u32, value, 0, 0) != 0 {
        DActor::at(object).bc().set_unk_88(DActor::at(object).bc().unk_88() | 0x8000);
    }
    platform::call2(FUN_8006FA40, (object + 0x1EC) as u32, 0);
    platform::call2(FUN_8006EF40, (object + 0x1EC) as u32, 0);
    (DActor::at(object).bc().unk_88() & 0x3C1F_E03F) != 0
}

/// Spawns the iceball trail effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80123a00` at `0x80123A00` (8 bytes)
/// - Symbol: `daIceBall_c::setDeleteEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80123a00_FUN_80123a00.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x800943B0(object + 0xAC)`.
///
/// # Safety
/// `object` must be live; the effect spawner must accept the position.
///
/// # Confidence
/// high - the single call and its argument are literal.
pub unsafe fn da_ice_ball_set_delete_effect(object: usize) {
    platform::call1(FUN_800943B0, (object + 0xAC) as u32);
}

/// Clamps the actor's height field by its layer byte.
///
/// # Original
/// - Ghidra: `FUN_80123b70` at `0x80123B70` (144 bytes)
/// - Symbol: `daIceBall_c::chgZpos()`
/// - Evidence: `work/ghidra/main-gb/export/80123b70_FUN_80123b70.c`
///
/// # Arguments
/// * `object` - iceball actor; `+0x38F` is the layer, `+0x3EC` the cached height.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB4`:
/// * layer `0`: `2000.0f` when `0x800767F0` finds no ground, else the cached
///   `+0x3EC` when it is below `0.0f`, else `2000.0f`;
/// * layer `1`: `-1800.0f`.
///
/// # Safety
/// `object` must be live; `0x800767F0` takes `(f64, f64, u32)`.
///
/// # Confidence
/// high - the three height constants and the layer comparisons are literal.
pub unsafe fn da_ice_ball_chg_zpos(object: usize) {
    let layer = DActor::at(object).layer();
    if layer == 0 {
        // observed: Ghidra prints a void call; the caller consumes r3.
        let ground = crate::platform::guest_fn!(FUN_800767F0, fn(f64, f64, u32) -> u32);
        let hit = ground(
            DBaseActor::at(object).pos().x() as f64,
            DBaseActor::at(object).pos().y() as f64,
            0,
        );
        if hit == 0 {
            DBaseActor::at(object).pos().set_z(read_f32(R2_59FC_2000));
        } else if DaIceBall::at(object).unk_3ec() < read_f32(R2_5A10_ZERO) {
            DBaseActor::at(object).pos().set_z(DaIceBall::at(object).unk_3ec());
        } else {
            DBaseActor::at(object).pos().set_z(read_f32(R2_59FC_2000));
        }
    } else if layer == 1 {
        DBaseActor::at(object).pos().set_z(read_f32(R2_59F8_NEG1800));
    }
}

/// Tests the actor point against the static record `0x802F4D58`.
///
/// # Original
/// - Ghidra: `FUN_80123c00` at `0x80123C00` (88 bytes)
/// - Symbol: `daIceBall_c::cullCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80123c00_FUN_80123c00.c`
///
/// # Arguments
/// * `object` - iceball actor; `+0x349` is the query mode byte.
///
/// # Returns
/// `1` when `0x800B56E0` reports a hit, `0` otherwise.
///
/// # Side effects
/// None beyond the query call.
///
/// # Safety
/// `object` must be live and the record at `0x802F4D58` readable.
///
/// # Confidence
/// high - the 16-byte `(64, 64, 32, 32)` record and the call are literal.
pub unsafe fn da_ice_ball_cull_check(object: usize) -> u32 {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = platform::read_u32(R2_59F4_64);
    record[1] = record[0];
    record[2] = platform::read_u32(R2_59F0_32);
    record[3] = record[2];
    let hit = platform::call4(
        FUN_800B56E0,
        (object + 0xAC) as u32,
        G_802F4D58 as u32,
        record.as_ptr() as u32,
        DActor::at(object).unk_349() as u32,
    );
    (hit != 0) as u32
}

/// Gates the frame update on the `+0x274` flags, the `+0x2DC` collider and the
/// `+0x1EC` animation index.
///
/// # Original
/// - Ghidra: `FUN_80123ca0` at `0x80123CA0` (208 bytes)
/// - Symbol: `daIceBall_c::checkDeleteBg()`
/// - Evidence: `work/ghidra/main-gb/export/80123ca0_FUN_80123ca0.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// `1` when the update must be skipped: flags `0x3F`, flags `0x3C000000`, the
/// `0x8000` collider bit with a hit, animation index `3`, an index at or above
/// `0x2D16`, or a collider with bit `0x1000`. Returns `0` otherwise.
///
/// # Side effects
/// None - only queries.
///
/// # Safety
/// `object` must be live and its collider/height sub-objects readable.
///
/// # Confidence
/// high - the mask tests and the branch tree are literal; the index roles are
/// inferred from the getter names.
pub unsafe fn da_ice_ball_check_delete_bg(object: usize) -> u32 {
    let flags = DActor::at(object).bc().unk_88();
    if flags & 0x3F != 0 || flags & 0x3C00_0000 != 0 {
        return 1;
    }
    if flags & 0x8000 != 0 {
        let hit = platform::call2(FUN_800D9920, (object + 0x2DC) as u32, 0x200) as u16 as i16;
        if hit != 0 {
            return 1;
        }
    }
    let animation = platform::call1(FUN_80070720, (object + 0x1EC) as u32) as u16 as i16;
    if animation == 3 {
        return 1;
    }
    let index = platform::call2(
        FUN_800708C0,
        (object + 0x1EC) as u32,
        DActor::at(object).facing() as u32,
    ) as u16 as i16;
    if index >= 0x2D16 {
        return 1;
    }
    let collider = platform::call1(FUN_800D9900, (object + 0x2DC) as u32) as usize;
    if collider == 0 || (FBase::at(collider).manager().draw_node().owner() & 0x1000) == 0 {
        0
    } else {
        1
    }
}

/// Dispatches the ground-probe result to the four contact routines.
///
/// # Original
/// - Ghidra: `FUN_80123d70` at `0x80123D70` (228 bytes)
/// - Symbol: `daIceBall_c::waterlineCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80123d70_FUN_80123d70.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// `1` for ground results `3` and `4`, `0` for `1`, `2` and no hit.
///
/// # Side effects
/// Stores the probe result at `+0x3DC`; on the first transition into a result it
/// calls [`da_ice_ball_water_splash`] (results `1`/`2`), [`da_ice_ball_yogan_splash`] (result `3`) or
/// [`da_ice_ball_poison_splash`] (result `4`).
///
/// # Safety
/// `object` must be live and the probe must accept `(f64, f64, u32, u32)`.
///
/// # Confidence
/// high - the result ladder, the `+0x3DC` edge detection and the calls are
/// literal.
pub unsafe fn da_ice_ball_waterline_check(object: usize) -> u32 {
    let previous = DaIceBall::at(object).unk_3dc();
    let ground = call_f64_f64_u32_u32_ret(
        FUN_80075270,
        DBaseActor::at(object).pos().x() as f64,
        DBaseActor::at(object).pos().y() as f64,
        DActor::at(object).layer() as u32,
        (object + 0x3E0) as u32,
    );
    DaIceBall::at(object).set_unk_3dc(ground);
    if ground == 1 {
        if previous == 0 {
            crate::platform::in_frame(0x8012_3E60, || da_ice_ball_water_splash(DaIceBall::at(object).unk_3e0() as f64, object));
        }
        0
    } else if ground == 2 {
        if previous == 0 {
            crate::platform::in_frame(0x8012_3E60, || da_ice_ball_water_splash(DBaseActor::at(object).pos().y() as f64, object));
        }
        0
    } else if ground == 3 {
        if previous == 0 {
            crate::platform::in_frame(0x8012_3F30, || da_ice_ball_yogan_splash(DaIceBall::at(object).unk_3e0() as f64, object));
        }
        1
    } else if ground == 4 {
        if previous == 0 {
            crate::platform::in_frame(0x8012_3FF0, || da_ice_ball_poison_splash(DaIceBall::at(object).unk_3e0() as f64, object));
        }
        1
    } else {
        0
    }
}

/// Posts the iceball contact at a height and emits sound `0x265`.
///
/// # Original
/// - Ghidra: `FUN_80123e60` at `0x80123E60` (204 bytes)
/// - Symbol: `daIceBall_c::waterSplash(float)`
/// - Evidence: `work/ghidra/main-gb/export/80123e60_FUN_80123e60.c`
///
/// # Arguments
/// * `height` - contact height in world units; the export receives it as a
///   double converted from a single-precision field.
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x265`, keeps the `+0xB4` field when `height` equals `+0xB0`
/// (flag `1`) or sets flag `2` otherwise, submits a three-float `1.0` record to
/// `0x800929F0`, and advances the `+0x58B0` parameter to frame `8` of
/// `0x80078410`.
///
/// # Safety
/// `object` must be live and the SDA scene/sound words initialised.
///
/// # Confidence
/// medium - the calls and stores are literal; the meaning of the `1`/`2` flag
/// and of the `8` argument is inferred. The source vector's `z` is `6500.0f`.
pub unsafe fn da_ice_ball_water_splash(height: f64, object: usize) {
    let height_f = height as f32;
    // observed: the source is three floats, z = 6500.0 (`lfs f0,-0x59E8(r2)`);
    // 0x800929F0 reads all three.
    let mut source = crate::platform::GuestLocal::new( [0u32; 3]);
    source[0] = DBaseActor::at(object).pos().x().to_bits();
    source[1] = height_f.to_bits();
    source[2] = platform::read_u32(SDA2_BASE - 0x59E8);
    // observed: the sound object is loaded before the conversion.
    let sound = platform::read_u32(SDA_5920_WORD);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        source.as_ptr() as u32,
    );
    platform::call4(
        FUN_80198C30,
        sound,
        0x265,
        record.as_ptr() as u32,
        0,
    );
    let layer = DActor::at(object).layer() as u32;
    let mode = if height_f == DBaseActor::at(object).pos().y() {
        layer << 16 | 1
    } else {
        layer << 16 | 2
    };
    let one = platform::read_u32(R2_59E4_ONE);
    let mut tint = crate::platform::GuestLocal::new( [one; 3]);
    platform::call5(
        FUN_800929F0,
        platform::read_u32(SDA_5798_PTR),
        source.as_ptr() as u32,
        mode,
        0xFFFF_FFFF,
        tint.as_mut_ptr() as u32,
    );
    call_f64_f64_u32_u32(
        FUN_80078410,
        f32::from_bits(source[0]) as f64,
        height_f as f64,
        platform::read_u32(SDA_58B0_WORD),
        8,
    );
}

/// Posts the iceball contact with flag `4` and sound `0x284`.
///
/// # Original
/// - Ghidra: `FUN_80123f30` at `0x80123F30` (184 bytes)
/// - Symbol: `daIceBall_c::yoganSplash(float)`
/// - Evidence: `work/ghidra/main-gb/export/80123f30_FUN_80123f30.c`
///
/// # Arguments
/// * `height` - contact height; the export receives a double from a float.
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x284`, submits a six-word `1.0` record to `0x800929F0` with
/// mode `(layer << 16) | 4`, and calls `0x80078410` with frame `0x12`.
///
/// # Safety
/// `object` must be live and the SDA scene/sound words initialised.
///
/// # Confidence
/// medium - every call and store is literal; the flag and frame meanings are
/// inferred.
pub unsafe fn da_ice_ball_yogan_splash(height: f64, object: usize) {
    let height_f = height as f32;
    // observed: the source is three floats, z = 6500.0 (`lfs f0,-0x59E8(r2)`);
    // 0x800929F0 reads all three.
    // observed: the locals are the original's `r1+0x28` (source), `r1+8`
    // (record) and `r1+0x10` (tint).
    let mut source = crate::platform::GuestLocal::at_frame(0x28, [0u32; 3]);
    source[0] = DBaseActor::at(object).pos().x().to_bits();
    source[1] = height_f.to_bits();
    source[2] = platform::read_u32(SDA2_BASE - 0x59E8);
    // observed: the sound object is loaded before the conversion.
    let sound = platform::read_u32(SDA_5920_WORD);
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        source.as_ptr() as u32,
    );
    platform::call4(
        FUN_80198C30,
        sound,
        0x284,
        record.as_ptr() as u32,
        0,
    );
    // observed: `lfs f0,-0x59E0(r2)` (0.6), not the 1.0 at `-0x59E4`; the
    // export fills six words although `0x800929F0` reads three.
    let tint_value = platform::read_u32(SDA2_BASE - 0x59E0);
    let mut tint = crate::platform::GuestLocal::at_frame(0x10, [tint_value; 6]);
    platform::call5(
        FUN_800929F0,
        platform::read_u32(SDA_5798_PTR),
        source.as_ptr() as u32,
        (DActor::at(object).layer() as u32) << 16 | 4,
        0xFFFF_FFFF,
        tint.as_mut_ptr() as u32,
    );
    call_f64_f64_u32_u32(
        FUN_80078410,
        f32::from_bits(source[0]) as f64,
        height_f as f64,
        platform::read_u32(SDA_58B0_WORD),
        0x12,
    );
}

/// Posts the iceball contact with flag `6` and sound `0x283`.
///
/// # Original
/// - Ghidra: `FUN_80123ff0` at `0x80123FF0` (184 bytes)
/// - Symbol: `daIceBall_c::poisonSplash(float)`
/// - Evidence: `work/ghidra/main-gb/export/80123ff0_FUN_80123ff0.c`
///
/// # Arguments
/// * `height` - contact height; the export receives a double from a float.
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts event `0x283`, submits a six-word `1.0` record to `0x800929F0` with
/// mode `(layer << 16) | 6`, and calls `0x80078410` with frame `0x19`.
///
/// # Safety
/// `object` must be live and the SDA scene/sound words initialised.
///
/// # Confidence
/// medium - every call and store is literal; the flag and frame meanings are
/// inferred.
pub unsafe fn da_ice_ball_poison_splash(height: f64, object: usize) {
    let height_f = height as f32;
    // observed: the source is three floats, z = 6500.0 (`lfs f0,-0x59E8(r2)`);
    // 0x800929F0 reads all three.
    let mut source = crate::platform::GuestLocal::new( [0u32; 3]);
    source[0] = DBaseActor::at(object).pos().x().to_bits();
    source[1] = height_f.to_bits();
    source[2] = platform::read_u32(SDA2_BASE - 0x59E8);
    // observed: the sound object is loaded before the conversion.
    let sound = platform::read_u32(SDA_5920_WORD);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        FUN_8006A4B0,
        record.as_mut_ptr() as u32,
        source.as_ptr() as u32,
    );
    platform::call4(
        FUN_80198C30,
        sound,
        0x283,
        record.as_ptr() as u32,
        0,
    );
    // observed: `lfs f0,-0x59E0(r2)` (0.6) here, not the 1.0 at `-0x59E4`.
    let tint_value = platform::read_u32(SDA2_BASE - 0x59E0);
    // observed: the export fills six words although `0x800929F0` reads three.
    let mut tint = crate::platform::GuestLocal::new( [tint_value; 6]);
    platform::call5(
        FUN_800929F0,
        platform::read_u32(SDA_5798_PTR),
        source.as_ptr() as u32,
        (DActor::at(object).layer() as u32) << 16 | 6,
        0xFFFF_FFFF,
        tint.as_mut_ptr() as u32,
    );
    call_f64_f64_u32_u32(
        FUN_80078410,
        f32::from_bits(source[0]) as f64,
        height_f as f64,
        platform::read_u32(SDA_58B0_WORD),
        0x19,
    );
}

/// Per-frame update: effects, the `+0x3D0` timer, the ground ladder and the
/// `0x80162510` hand-off.
///
/// # Original
/// - Ghidra: `FUN_80124100` at `0x80124100` (328 bytes)
/// - Symbol: `daIceBall_c::executeState_FireMove()`
/// - Evidence: `work/ghidra/main-gb/export/80124100_FUN_80124100.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the two iceball effects, counts `+0x3D0` down and decrements the
/// per-player `0x80375AB8` counter when it reaches zero, clamps the height,
/// advances the collider, and either posts event `0x80375B18`, plays sound
/// `0x269`, or hands the actor to `0x80162510`.
///
/// # Safety
/// `object` must be live and all sub-objects and SDA words initialised.
///
/// # Confidence
/// high - the timer, the counter table, the mask `0x1FE000` and every call are
/// literal.
pub unsafe fn da_ice_ball_execute_state_fire_move(object: usize) {
    let da_ice_ball_set_delete_effect = crate::platform::guest_fn!(0x8012_3A00usize, fn(usize));
    platform::call1(FUN_80094560, (object + 0xAC) as u32);
    let timer = DaIceBall::at(object).unk_3d0();
    if timer != 0 {
        let left = timer - 1;
        DaIceBall::at(object).set_unk_3d0(left);
        if left == 0 {
            decrement_player_counter(object);
        }
    }
    platform::call1(FUN_8006CE70, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    crate::platform::guest_fn!(0x8012_3B70usize, fn(usize))(object);
    crate::platform::guest_fn!(0x8012_3970usize, fn(usize) -> bool)(object);
    if DActor::at(object).bc().unk_88() & 0x1F_E000 == 0 {
        if crate::platform::guest_fn!(0x8012_3D70usize, fn(usize) -> u32)(object) != 0 {
            da_ice_ball_set_delete_effect(object);
            platform::call1(FUN_80162510, object as u32);
        } else if crate::platform::guest_fn!(0x8012_3CA0usize, fn(usize) -> u32)(object) != 0 {
            post_contact_event(object, 0x269);
            da_ice_ball_set_delete_effect(object);
            platform::call1(FUN_80162510, object as u32);
        } else if crate::platform::guest_fn!(0x8012_3C00usize, fn(usize) -> u32)(object) != 0 {
            platform::call1(FUN_80162510, object as u32);
        }
    } else {
        vcall1(object + 0x394, 0x18, WM_EVENT_80375B18 as u32);
    }
}

/// Applies the `0x802F4D00` damping curve and the `+0x348` state table to the
/// actor's motion record.
///
/// # Original
/// - Ghidra: `FUN_80124250` at `0x80124250` (224 bytes)
/// - Symbol: `daIceBall_c::initializeState_Move()`
/// - Evidence: `work/ghidra/main-gb/export/80124250_FUN_80124250.c`
///
/// # Arguments
/// * `object` - iceball actor; `+0x38D` selects the player, `+0x348` the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `+0xE8` from the player's `+0xE8` through the flat/slope curve plus
/// the `0x8042D6C0` table, then stores `3.7`, `0.0`, `-0.15`, the
/// `0x8042D6C8` entry, `-3.0` and `0.04` into `+0xEC`, `+0xF0`, `+0x114`,
/// `+0xF4`, `+0x118` and `+0x11C`.
///
/// # Safety
/// `object` must be live and the player lookup must return a readable object.
///
/// # Confidence
/// high - the curve constants, the two tables and all seven stores are literal.
pub unsafe fn da_ice_ball_initialize_state_move(object: usize) {
    let player = platform::call1(
        FUN_8005F900,
        DActor::at(object).owner_player() as i32 as u32,
    ) as usize;
    let flat = read_f32(G_802F4D00);
    let inner = read_f32(G_802F4D04);
    let outer = read_f32(G_802F4D08);
    let mut value = DBaseActor::at(player).speed().x();
    if value <= flat {
        if -flat <= value {
            value = inner * value;
        } else {
            value = -inner * flat + (value + flat) * outer;
        }
    } else {
        value = inner * flat + (value - flat) * outer;
    }
    let index = (DActor::at(object).facing() as usize) * 4;
    DBaseActor::at(object).speed().set_x(value + read_f32(R2_59C0_TABLE + index));
    DBaseActor::at(object).speed().set_y(f32::from_bits(platform::read_u32(R2_59B0_3_7)));
    DBaseActor::at(object).speed().set_z(f32::from_bits(platform::read_u32(R2_5A10_ZERO)));
    DBaseActor::at(object).set_gravity(f32::from_bits(platform::read_u32(R2_59AC_NEG0_15)));
    DBaseActor::at(object).speed_target().set_x(f32::from_bits(platform::read_u32(R2_59B8_TABLE + index)));
    DBaseActor::at(object).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_59C8_NEG3)));
    DBaseActor::at(object).set_accel(f32::from_bits(platform::read_u32(R2_59A8_0_04)));
}

/// Second per-frame update variant: same timer and contact ladder as
/// [`da_ice_ball_execute_state_fire_move`] with an extra transform step and a collider probe.
///
/// # Original
/// - Ghidra: `FUN_80124340` at `0x80124340` (356 bytes)
/// - Symbol: `daIceBall_c::executeState_Move()`
/// - Evidence: `work/ghidra/main-gb/export/80124340_FUN_80124340.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the iceball effects, counts `+0x3D0` down, runs the three transform
/// slots `0x8006CD90`/`0x8006CE70`/`0x8006CD40`, then dispatches on the ground
/// result, the `+0x274` flags and the `+0x2DC` collider.
///
/// # Safety
/// `object` must be live and all sub-objects and SDA words initialised.
///
/// # Confidence
/// high - the timer, the three transform calls and the branch tree are literal.
pub unsafe fn da_ice_ball_execute_state_move(object: usize) {
    let da_ice_ball_set_delete_effect = crate::platform::guest_fn!(0x8012_3A00usize, fn(usize));
    platform::call1(FUN_80094560, (object + 0xAC) as u32);
    let timer = DaIceBall::at(object).unk_3d0();
    if timer != 0 {
        let left = timer - 1;
        DaIceBall::at(object).set_unk_3d0(left);
        if left == 0 {
            decrement_player_counter(object);
        }
    }
    platform::call1(FUN_8006CD90, object as u32);
    platform::call1(FUN_8006CE70, object as u32);
    platform::call1(FUN_8006CD40, object as u32);
    crate::platform::guest_fn!(0x8012_3B70usize, fn(usize))(object);
    if crate::platform::guest_fn!(0x8012_3D70usize, fn(usize) -> u32)(object) != 0 {
        da_ice_ball_set_delete_effect(object);
        platform::call1(FUN_80162510, object as u32);
    } else if crate::platform::guest_fn!(0x8012_3970usize, fn(usize) -> bool)(object) {
        post_contact_event(object, 0x269);
        da_ice_ball_set_delete_effect(object);
        platform::call1(FUN_80162510, object as u32);
    } else if platform::call1(FUN_800D9900, (object + 0x2DC) as u32) != 0 {
        post_contact_event(object, 0x269);
        da_ice_ball_set_delete_effect(object);
        platform::call1(FUN_80162510, object as u32);
    } else if crate::platform::guest_fn!(0x8012_3C00usize, fn(usize) -> u32)(object) != 0 {
        platform::call1(FUN_80162510, object as u32);
    }
}

/// Spawns the iceball effects and posts the exit event in state `2`.
///
/// # Original
/// - Ghidra: `FUN_801244d0` at `0x801244D0` (88 bytes)
/// - Symbol: `daIceBall_c::executeState_EatIn()`
/// - Evidence: `work/ghidra/main-gb/export/801244d0_FUN_801244d0.c`
///
/// # Arguments
/// * `object` - iceball actor; `+0x36C` is the state byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80094560(object + 0xAC)`; when `+0x36C == 2` also posts event
/// `0x80375B98` through the `+0x394` component.
///
/// # Safety
/// `object` must be live and the `+0x394` component readable.
///
/// # Confidence
/// high - the state compare, the effect call and the event are literal.
pub unsafe fn da_ice_ball_execute_state_eat_in(object: usize) {
    platform::call1(FUN_80094560, (object + 0xAC) as u32);
    if DActor::at(object).unk_36c() == 2 {
        vcall1(object + 0x394, 0x18, WM_EVENT_80375B98 as u32);
    }
}

/// Runs the `+0x60` frame slot and hands the actor to `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80124560` at `0x80124560` (64 bytes)
/// - Symbol: `daIceBall_c::initializeState_Kill()`
/// - Evidence: `work/ghidra/main-gb/export/80124560_FUN_80124560.c`
///
/// # Arguments
/// * `object` - iceball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `0x98` of `+0x60`, then `0x80162510(object)`.
///
/// # Safety
/// `object` must be live with a readable `+0x60` vtable.
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn da_ice_ball_initialize_state_kill(object: usize) {
    // The vtable is at +0x60; `this` stays the object.
    vcall60_0(object, 0x98);
    platform::call1(FUN_80162510, object as u32);
}

/// Reports whether a player still has room for another iceball.
///
/// # Original
/// - Ghidra: `FUN_801245c0` at `0x801245C0` (76 bytes)
/// - Symbol: `daIceBall_c::isIceBallEnable(int, daIceBall_c::CreateKind_e)`
/// - Evidence: `work/ghidra/main-gb/export/801245c0_FUN_801245c0.c`
///
/// # Arguments
/// * `player` - player slot index used to index the two counter tables.
/// * `kind` - spawn kind; kind `1` bypasses the second counter test.
///
/// # Returns
/// `1` when the first counter is below `6` and either `kind == 1` or the second
/// counter is below `2`; `0` otherwise.
///
/// # Side effects
/// None - only reads `0x80375AA8[player]` and `0x80375AB8[player]`.
///
/// # Safety
/// `player` must be a valid slot index `0..3`.
///
/// # Confidence
/// high - the two thresholds and the kind short-circuit are literal.
pub unsafe fn da_ice_ball_is_ice_ball_enable(player: i32, kind: i32) -> u32 {
    let first = platform::read_u32((G_80375AA8 as isize + (player * 4) as isize) as usize) as i32;
    if first < 6 {
        if kind == 1 {
            return 1;
        }
        let second =
            platform::read_u32((G_80375AB8 as isize + (player * 4) as isize) as usize) as i32;
        if second < 2 {
            return 1;
        }
    }
    0
}

/// Second, byte-identical copy of [`s_f_state_id_c_da_ice_c_dt`].
///
/// # Original
/// - Ghidra: `FUN_80124a80` at `0x80124A80` (88 bytes)
/// - Symbol: `sFStateID_c<daIceBall_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80124a80_FUN_80124a80.c`
///
/// # Arguments
/// * `actor` - iceball actor; may be null.
/// * `count` - delete flag; the free call runs only when it is positive.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` teardown and, when `count > 0`, frees the actor with
/// `0x802B9280`.
///
/// # Safety
/// A non-null `actor` must be a live iceball object.
///
/// # Confidence
/// high - the body is identical to `0x80123130` and every call is literal.
pub unsafe fn s_f_state_id_da_ice_ball_dtor(actor: usize, count: i32) -> usize {
    if actor != 0 {
        platform::call2(FUN_8015F800, actor as u32, 0);
        if count > 0 {
            platform::call1(FUN_802B9280, actor as u32);
        }
    }
    actor
}

/// Forwards two words to the dispenser destructor `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80124ba0` at `0x80124BA0` (48 bytes)
/// - Symbol: `sFStateID_c<daIceBall_c>::executeState(daIceBall_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80124ba0_FUN_80124ba0.c`
///
/// # Arguments
/// * `first` - original first argument, forwarded as the third word.
/// * `second` - original second argument, forwarded as the first two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// `second` must be a dispenser object and `first` a word it accepts.
///
/// # Confidence
/// high - the argument permutation is literal.
pub unsafe fn s_f_state_id_da_ice_ball_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Third, byte-identical copy of [`s_f_state_id_da_ice_ball_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80124bd0` at `0x80124BD0` (48 bytes)
/// - Symbol: `sFStateID_c<daIceBall_c>::finalizeState(daIceBall_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80124bd0_FUN_80124bd0.c`
///
/// # Arguments
/// * `first` - original first argument, forwarded as the third word.
/// * `second` - original second argument, forwarded as the first two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// `second` must be a dispenser object and `first` a word it accepts.
///
/// # Confidence
/// high - the argument permutation is literal.
pub unsafe fn s_f_state_id_da_ice_ball_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
