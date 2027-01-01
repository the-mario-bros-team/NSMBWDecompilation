//! `daFireBall_Player_c`: 14 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8011aa50EventArr, ActUnk8011aa50ObjectArr};
use crate::game::layouts::{RecTbl80375540, RecTbl80375550};
use crate::game::layouts::{ActUnk8011b1b0Current};
use crate::game::layouts::{DActor, DBaseActor, FBase};
use crate::game::worldmap::*;


/// Updates the fireball-hit reaction and its sound.
///
/// Copies two 2-bit fields from the actor's `+4` flags into the variant bytes,
/// stores the facing bit at `+0x348`, and calls `0x8011A8B0(actor, point)`. A
/// hit adds `4.0` to the point height. `0x8011A800(actor)` then selects between
/// the neutral reaction stores and spawning `Wm_mr_fireball_hit` plus sound
/// `0x266`.
///
/// # Original
/// - Ghidra: `FUN_8011A680` at `0x8011A680` (300 bytes)
/// - Symbol: `daFireBall_Player_c::initialize()`
/// - Evidence: `work/ghidra/main-gb/export/8011a680_FUN_8011a680.c`
///
/// # Arguments
/// * `actor` - WorldMap actor receiving the hit.
///
/// # Returns
/// `true` when `0x8011A800` returned zero.
///
/// # Side effects
/// Six variant-byte stores, one facing store, five field stores, and possibly
/// one effect plus one sound event.
///
/// # Safety
/// `actor` must be live and `point` must be writable by `0x8011A8B0`.
///
/// # Confidence
/// high - every branch and field offset is explicit; the variant meaning is
/// inferred from the repeated WorldMap byte layout.
pub unsafe fn wm_fireball_hit_update(actor: usize) -> bool {
    let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
    point[0] = read_f32(R2_5BA0_ZERO);
    let flags = FBase::at(actor).params();
    let variant = ((flags >> 8) & 3) as u8;
    let mode = ((flags >> 12) & 3) as u8;
    DActor::at(actor).set_layer(variant);
    DActor::at(actor).cc().set_unk_a0(variant);
    DActor::at(actor).bc().set_unk_ec(variant);
    DActor::at(actor).cc().set_unk_9f(mode);
    DActor::at(actor).bc().set_unk_e5(mode);
    DActor::at(actor).rc().set_unk_2e(mode);
    DActor::at(actor).set_facing(((flags >> 4) & 1) as u8);
    if platform::call2(FUN_8011A8B0, actor as u32, point.as_mut_ptr() as u32) != 0 {
        DBaseActor::at(actor).pos().set_y(read_f32(R2_5B88_FOUR) + point[0]);
    }
    let alive = platform::call1(FUN_8011A800, actor as u32);
    if alive == 0 {
        let side = DActor::at(actor).facing() as usize;
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(R2_7954_NEG0_4375)));
        DBaseActor::at(actor).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_7958_NEG4)));
        DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(R2_5B90_SIDE_TABLE + side * 4)));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(R2_5B80_NEG3)));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(R2_5BA0_ZERO)));
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        position[0..4].copy_from_slice(&(DBaseActor::at(actor).pos().x().to_bits()).to_be_bytes());
        position[4..8].copy_from_slice(&(DBaseActor::at(actor).pos().y().to_bits()).to_be_bytes());
        position[8..12].copy_from_slice(&platform::read_u32(R2_5B84_5500).to_be_bytes());
        platform::call5(
            FUN_8008F9F0,
            WM_NAME_FIREBALL_HIT as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
        platform::call2(
            FUN_8006A4B0,
            record.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        platform::call4(
            FUN_80198C30,
            platform::read_u32(SDA_5920_WORD),
            0x266,
            record.as_ptr() as u32,
            0,
        );
    }
    alive == 0
}

/// Decides whether the object may act, from its collision/state flags.
///
/// # Original
/// - Ghidra: `FUN_8011AD90` at `0x8011AD90` (144 bytes)
/// - Symbol: `daFireBall_Player_c::killcheck_Bg()`
/// - Evidence: `work/ghidra/main-gb/export/8011ad90_FUN_8011ad90.c`
///
/// # Arguments
/// * `object` - record with `+0x274` flags, a `+0x2DC` collision handle and a
///   `+0x1EC` state object.
///
/// # Returns
/// `1` when the `0x8000` flag is set and its collision probe is non-zero, or
/// when the state is `3`, or when the `0x800708C0` result is out of range;
/// otherwise `0`. The sign term keeps Ghidra's `(int)s >> 31` summation.
///
/// # Side effects
/// None beyond the queried sub-objects.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// medium - the control flow is literal, but the collision/state field roles
/// are inferred from the callee names and the nearby `0x8011AE20` probe.
pub unsafe fn da_fire_ball_player_killcheck_bg(object: usize) -> i32 {
    if (DActor::at(object).bc().unk_88() & 0x8000) != 0 {
        let probe =
            platform::call2(FUN_800D9920, (object + 0x2DC) as u32, 0x200) as u16 as i16;
        if probe != 0 {
            return 1;
        }
    }
    let state = platform::call1(FUN_80070720, (object + 0x1EC) as u32) as u16 as i16;
    if state == 3 {
        return 1;
    }
    let value = platform::call2(
        FUN_800708C0,
        (object + 0x1EC) as u32,
        DActor::at(object).facing() as u32,
    ) as u16 as i16;
    let wide = value as i32;
    (wide >> 31) + i32::from((wide as u32) > 0x2D15)
}

/// Reports whether the collision object carries status bit `0x1000`.
///
/// # Original
/// - Ghidra: `FUN_8011AE20` at `0x8011AE20` (88 bytes)
/// - Symbol: `daFireBall_Player_c::killcheck_Ride()`
/// - Evidence: `work/ghidra/main-gb/export/8011ae20_FUN_8011ae20.c`
///
/// # Arguments
/// * `object` - record with a `+0x2DC` collision handle.
///
/// # Returns
/// `true` only when the handle resolves and its `+0x3C` word has bit `0x1000`.
///
/// # Side effects
/// None; the getter is called twice, exactly as in the export.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - the double getter call and the bit test are literal.
pub unsafe fn da_fire_ball_player_killcheck_ride(object: usize) -> bool {
    let handle = platform::call1(FUN_800D9900, (object + 0x2DC) as u32);
    if handle == 0 {
        return false;
    }
    let handle = platform::call1(FUN_800D9900, (object + 0x2DC) as u32) as usize;
    (FBase::at(handle as usize).manager().draw_node().owner() & 0x1000) != 0
}

/// Returns the object's `0x1FE000` flag field.
///
/// # Original
/// - Ghidra: `FUN_8011AE80` at `0x8011AE80` (12 bytes)
/// - Symbol: `daFireBall_Player_c::boundCheck()`
/// - Evidence: `work/ghidra/main-gb/export/8011ae80_FUN_8011ae80.c`
///
/// # Arguments
/// * `object` - record with the flag word at `+0x274`.
///
/// # Returns
/// `*(object + 0x274) & 0x1FE000`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object..object+0x278` must be readable.
///
/// # Confidence
/// high - a single masked load.
pub unsafe fn da_fire_ball_player_bound_check(object: usize) -> u32 {
    DActor::at(object).bc().unk_88() & 0x1F_E000
}

/// Tests the global four-entry difficulty/progress tables.
///
/// # Original
/// - Ghidra: `FUN_8011AF20` at `0x8011AF20` (76 bytes)
/// - Symbol: `daFireBall_Player_c::isFireBallEnable(int, daFireBall_Player_c::CreateKind_e)`
/// - Evidence: `work/ghidra/main-gb/export/8011af20_FUN_8011af20.c`
///
/// # Arguments
/// * `index` - table index; the export uses `param_1`, not `param_2`.
/// * `mode` - when `1`, the second table is not consulted.
///
/// # Returns
/// `true` when `0x80375540[index] < 6` and either `mode == 1` or
/// `0x80375550[index] < 2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both tables must cover `index`.
///
/// # Confidence
/// medium - the comparisons are literal; what the two tables mean is unknown.
pub unsafe fn da_fire_ball_player_is_fire_ball_enable(index: usize, mode: i32) -> bool {
    if RecTbl80375540::at(TBL_80375540).arr_0_x4(index) < 6 {
        if mode == 1 {
            return true;
        }
        if RecTbl80375550::at(TBL_80375550).arr_0_x4(index) < 2 {
            return true;
        }
    }
    false
}

/// Releases an entry through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8011B1B0` at `0x8011B1B0` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daFireBall_Player_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8011b1b0_FUN_8011b1b0.c`
///
/// # Arguments
/// * `entry` - record to release; `0` is allowed.
/// * `free` - when positive, `0x802B9280(entry)` runs.
///
/// # Returns
/// `entry`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(entry, 0)` and possibly `0x802B9280(entry)`.
///
/// # Safety
/// `entry` must be null or a live record.
///
/// # Confidence
/// high - identical structure to [`state_id_destroy_80114940`], which is byte-for-byte the
/// same sequence.
pub unsafe fn s_f_state_virtual_id_da_fire_ball_player_dtor(entry: usize, free: i32) -> usize {
    if entry != 0 {
        platform::call2(FUN_8015F800, entry as u32, 0);
        if free > 0 {
            platform::call1(FUN_802B9280, entry as u32);
        }
    }
    entry
}

/// Compares the name suffix after the last `:` of two strings.
///
/// # Original
/// - Ghidra: `FUN_8011B3E0` at `0x8011B3E0` (136 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Player_c>::isSameName(const char*) const`
/// - Evidence: `work/ghidra/main-gb/export/8011b3e0_FUN_8011b3e0.c`
///
/// # Arguments
/// * `object` - object whose virtual slot `+0x20` returns its own name string.
/// * `name` - string to compare; the last `:` separator is honoured.
///
/// # Returns
/// `true` when both suffixes compare equal (`0x802E1AB4` returns `0`).
///
/// # Side effects
/// Calls `0x802E1C40` twice, virtual slot `+0x20` once and `0x802E1AB4` once.
///
/// # Safety
/// `object` must have a live vtable and both strings must be NUL-terminated.
///
/// # Confidence
/// high - the two separator scans and the final compare are literal.
pub unsafe fn s_f_state_id_da_fire_ball_player_is_same_name(object: usize, name: u32) -> bool {
    let mut rhs = name;
    let sep = platform::call2(FUN_802E1C40, rhs, 0x3A);
    if sep != 0 {
        rhs = sep + 1;
    }
    let own = vcall0(object, 0x20);
    let own_sep = platform::call2(FUN_802E1C40, own, 0x3A);
    platform::call2(FUN_802E1AB4, own_sep + 1, rhs) == 0
}

/// Forwards two words to `0x802DCBFC` (second copy).
///
/// # Original
/// - Ghidra: `FUN_8011B4A0` at `0x8011B4A0` (48 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Player_c>::executeState(daFireBall_Player_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/8011b4a0_FUN_8011b4a0.c`
///
/// # Arguments
/// * `a` - first argument stored by the callee.
/// * `b` - second argument, duplicated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(b, b, a)`.
///
/// # Safety
/// `0x802DCBFC` must accept these three integer words.
///
/// # Confidence
/// high - same body as [`state_id_execute_state_80114a60`].
pub unsafe fn s_f_state_id_da_fire_ball_player_execute_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x18, b, a);
}

/// Forwards two words to `0x802DCBFC` (third copy).
///
/// # Original
/// - Ghidra: `FUN_8011B4D0` at `0x8011B4D0` (48 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Player_c>::finalizeState(daFireBall_Player_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/8011b4d0_FUN_8011b4d0.c`
///
/// # Arguments
/// * `a` - first argument stored by the callee.
/// * `b` - second argument, duplicated.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(b, b, a)`.
///
/// # Safety
/// `0x802DCBFC` must accept these three integer words.
///
/// # Confidence
/// high - same body as [`state_id_execute_state_80114a60`].
pub unsafe fn s_f_state_id_da_fire_ball_player_finalize_state(a: u32, b: u32) {
    interface_call3::<u32>(a as usize, b, 0x24, b, a);
}

/// Walks up to five child links and returns the first node whose test passes.
///
/// # Original
/// - Ghidra: `FUN_8011B300` at `0x8011B300` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daFireBall_Player_c>::superID() const`
/// - Evidence: `work/ghidra/main-gb/export/8011b300_FUN_8011b300.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The current node on the first non-zero vtable `+0xC` result, otherwise the
/// recursion into the fifth child.
///
/// # Side effects
/// Up to five indirect vtable calls and one recursive call.
///
/// # Safety
/// Every node in the chain and its vtable must be live.
///
/// # Confidence
/// medium - the chain arithmetic and recursion are literal; the vtable
/// receiver's `this` argument is inferred from the call shape.
pub unsafe fn s_f_state_virtual_id_da_fire_ball_player_super_id(object: usize) -> usize {
    let mut current = object;
    for _ in 0..5 {
        let child = ActUnk8011b1b0Current::at(current as usize).unk_30() as usize;
        if vcall0(child, 0xC) != 0 {
            return current;
        }
        current = ActUnk8011b1b0Current::at(current as usize).unk_30() as usize;
    }
    s_f_state_virtual_id_da_fire_ball_player_super_id(current)
}

/// Tests the object against the player position with one mixed vector.
///
/// When the `+0x1EC` collision query is clear, builds the player's
/// `+0xAC`-word vector against the object's `+0xB0`/`+0xB4` pair and runs the
/// `0x80075FD0` probe with `+0x38F` as the ground kind. The probe result is
/// normalised to `0`/`1`.
///
/// # Original
/// - Ghidra: `FUN_8011A800` at `0x8011A800` (176 bytes)
/// - Symbol: `daFireBall_Player_c::checkInitVanish()`
/// - Evidence: `work/ghidra/main-gb/export/8011a800_FUN_8011a800.c`
///
/// # Arguments
/// * `object` - ice/contact object.
///
/// # Returns
/// `1` when the probe reports a hit or the collision query is non-zero.
///
/// # Side effects
/// Calls `0x8006FA40`, `0x8005F900` and `0x80075FD0`.
///
/// # Safety
/// `object` must be live and `+0x1EC` must be a valid collision query record.
///
/// # Confidence
/// medium - the calls and the `(-x | x) >> 31` normalisation are literal; the
/// first probe vector mixes the player's `x` with the object's `y`/`z` exactly
/// as the export prints it.
pub unsafe fn da_fire_ball_player_check_init_vanish(object: usize) -> u32 {
    if platform::call2(FUN_8006FA40, (object + 0x1EC) as u32, 0) != 0 {
        return 1;
    }
    let player = platform::call1(FUN_8005F900, DActor::at(object).owner_player() as i8 as i32 as u32) as usize;
    let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
    first[0] = DBaseActor::at(player).pos().x();
    first[1] = DBaseActor::at(object).pos().y();
    first[2] = DBaseActor::at(object).pos().z();
    let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
    second[0] = DBaseActor::at(object).pos().x();
    second[1] = DBaseActor::at(object).pos().y();
    second[2] = DBaseActor::at(object).pos().z();
    let mut ground = crate::platform::GuestLocal::new( read_f32(R2_5BA0_ZERO));
    let hit = platform::call6(
        FUN_80075FD0,
        first.as_ptr() as u32,
        second.as_ptr() as u32,
        ((ground.as_mut_ptr() as *mut f32)) as u32,
        DActor::at(object).layer() as u32,
        1,
        0,
    );
    (hit != 0) as u32
}

/// Finds the ground under the object when it is within ten units above it.
///
/// Probes at `object + 0xB0 + 10.0f` with `0x800757B0`. The probe succeeds when
/// the returned height is below the probe point and no more than `3.0f` under
/// the object.
///
/// # Original
/// - Ghidra: `FUN_8011A8B0` at `0x8011A8B0` (180 bytes)
/// - Symbol: `daFireBall_Player_c::checkInitLine(float&)`
/// - Evidence: `work/ghidra/main-gb/export/8011a8b0_FUN_8011a8b0.c`
///
/// # Arguments
/// * `object` - contact object.
/// * `out` - receives the ground height.
///
/// # Returns
/// `1` when a valid ground was found, otherwise `0`.
///
/// # Side effects
/// Calls `0x800757B0`; writes `out` on success.
///
/// # Safety
/// `object` must be live and `out` writable.
///
/// # Confidence
/// high - the probe offsets, the two limits and the band test are literal.
pub unsafe fn da_fire_ball_player_check_init_line(object: usize, out: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::at_frame(0xc, [0f32; 3]);
    probe[0] = DBaseActor::at(object).pos().x();
    probe[1] = read_f32(W94_R2_5B7C_TEN) + DBaseActor::at(object).pos().y();
    probe[2] = DBaseActor::at(object).pos().z();
    let ground = crate::platform::GuestLocal::at_frame(8, read_f32(R2_5BA0_ZERO));
    let hit = platform::call5(
        FUN_800757B0,
        probe.as_ptr() as u32,
        (ground.as_mut_ptr() as *mut f32) as u32,
        DActor::at(object).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit == 0
        || !(*ground < probe[1])
        || !(*ground >= DBaseActor::at(object).pos().y() - read_f32(W94_R2_5B78_THREE))
    {
        return 0;
    }
    write_f32(out, *ground);
    1
}

/// Responds to a `+0x34` bit-1 contact event.
///
/// Mirrors status bit `2` on `+0xA1`, then switches on the source actor's
/// `+0x38C` state: state `3` either restarts the `+0xEC` timer for id `0x1F5`
/// or dispatches vtable slot `+0x224`; other states either post sound `0x268`
/// for a `+0x2D == 6` event or drop the `0x80040EC0` response.
///
/// # Original
/// - Ghidra: `FUN_8011AA50` at `0x8011AA50` (248 bytes)
/// - Symbol: `daFireBall_Player_c::fireball_collcheck(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8011aa50_FUN_8011aa50.c`
///
/// # Arguments
/// * `object` - contact object.
/// * `event` - contact record with the flag word at `+0x34` and actor at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls a `+0x224` vtable slot, `0x80040EC0`, `0x8006A4B0` and `0x80198C30`;
/// writes `+0xA1` and `+0xEC`.
///
/// # Safety
/// Both records and the `+0x60` vtable of the event actor must be live.
///
/// # Confidence
/// medium - every branch and call is literal; the sound id `0x268` and the
/// `r13 - 0x5920` bank are named from the call site.
pub unsafe fn da_fire_ball_player_fireball_collcheck(object: usize, event: usize) {
    if FBase::at(event).manager().draw_node().prev() & 2 == 0 {
        return;
    }
    let source = FBase::at(event).params() as usize;
    let target = FBase::at(object).params() as usize;
    ActUnk8011aa50ObjectArr::at(object).set_unk_a1(ActUnk8011aa50ObjectArr::at(object).unk_a1() | 2);
    if DActor::at(source).kind() as i8 == 3 {
        if FBase::at(source).profile_name() == 0x1F5 {
            if DBaseActor::at(target).speed().y() < read_f32(R2_5BA0_ZERO) {
                DBaseActor::at(target).speed().set_y(f32::from_bits(platform::read_u32(R2_5B88_FOUR)));
            }
        } else {
            let _ = vcall60_0(source, 0x224);
            platform::call1(W94_FUN_80040EC0, target as u32);
        }
    } else if DActor::at(source).kind() as i8 != 1 {
        if ActUnk8011aa50EventArr::at(event).unk_2d() == 6 {
            let bank = platform::read_u32(SDA_5920_WORD);
            let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
            platform::call2(
                FUN_8006A4B0,
                record.as_mut_ptr() as u32,
                (target + 0xAC) as u32,
            );
            platform::call4(
                FUN_80198C30,
                bank,
                0x268,
                record.as_ptr() as u32,
                0,
            );
            platform::call1(W94_FUN_80040EC0, target as u32);
        } else if ActUnk8011aa50EventArr::at(event).unk_2c() == 3 {
            platform::call1(W94_FUN_80040EC0, target as u32);
        }
    }
}

/// Seeds the `+0xE8..+0xF0` timer from the per-player table pair.
///
/// Reads the byte at `+0x348` through the `0x8042C1A0` table and indexes the
/// `0x802F4C30` float half and `0x802F4C58` word half by
/// `(param_2 & 0xFF) * 8 + (object_byte == param_3) * 4`.
///
/// # Original
/// - Ghidra: `FUN_8011AE90` at `0x8011AE90` (132 bytes)
/// - Symbol: `daFireBall_Player_c::setSakaSpeed(unsigned char, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8011ae90_FUN_8011ae90.c`
///
/// # Arguments
/// * `object` - actor record with the byte selector at `+0x348`.
/// * `param_2` - low byte indexes the pair table.
/// * `param_3` - when it equals the `+0x348` byte the second pair entry is used.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// The table addresses and `object + 0x348` must be readable.
///
/// # Confidence
/// medium - the index expression and stores are literal; the table entries are
/// `main.elf` bytes and their semantic role is unknown.
pub unsafe fn da_fire_ball_player_set_saka_speed(object: usize, param_2: u32, param_3: u32) {
    let selector = DActor::at(object).facing();
    // observed 0x8011AEC8: `extsb` before the `xoris` idiom, so the table byte is signed.
    let value = unsigned_to_double(platform::read_u8(W94_TBL_8042C1A0 + selector as usize) as i8 as i32 as u32)
        - read_f64(W94_R2_5B70_BIAS);
    let stride = if selector as u32 == param_3 { 4 } else { 0 } + (param_2 & 0xFF) as usize * 8;
    let word = platform::read_u32(W94_TBL_802F4C58 + stride);
    let scale = read_f32(W94_TBL_802F4C30 + stride);
    DBaseActor::at(object).speed().set_z(f32::from_bits(platform::read_u32(R2_5BA0_ZERO)));
    DBaseActor::at(object).speed().set_y(f32::from_bits(word));
    DBaseActor::at(object).speed().set_x(value as f32 * scale);
}
