//! `daFloorJrB_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Loads the `boss_koopaJr_down_asiba` model.
///
/// # Original
/// `FUN_80683900`, `0x80683900`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80683900_FUN_80683900.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_koopaJr_down_asiba_807ed3b0` from
/// `s_g3d_boss_koopaJr_down_asiba_brre_807ed38c`, stores the container at
/// `+0x540`, binds the model at `+0x544` and finalises it.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn fn_80683900(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_D3B0u32),
        crate::platform::rel(0x807E_D38Cu32)
    );
    platform::write_u32(actor + 0x540, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x807E_D3B0u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        binding.as_mut_ptr() as u32,
        actor + 0x524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);
    abi_call1!(0x8006_90E0, actor + 0x524);
}

/// Resets the model scale and registers the actor's animation probe.
///
/// # Original
/// - Ghidra: `FUN_80683a60` at `0x80683A60` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683a60_FUN_80683a60.c`
///
/// # Arguments
/// * `actor` - live board actor; scale `+0xDC..+0xE4`, animation `+0x584`,
///   language/variant byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1.0` to the three scale words, passes a seven-word probe to
/// `0x8007FB10` for the animation block, and starts the animation through
/// `0x8007F900`.
///
/// # Safety
/// `actor` must be a fully constructed board actor.
///
/// # Confidence
/// medium - the scale stores and both calls are literal; the probe word layout
/// is `// inferred:` from the two other `0x8007FB10` call sites in this file.
pub unsafe fn fn_80683a60(actor: usize) {
    // observed: DAT_807c97c4 is 1.0f; it resets the model scale.
    let mut scale = crate::platform::GuestLocal::new( [1.0f32, 1.0f32, 1.0f32]);
    platform::write_f32(actor + 0xDC, scale[0]);
    platform::write_f32(actor + 0xE0, scale[0]);
    platform::write_f32(actor + 0xE4, scale[0]);

    // observed: the C copies -32, 8, 32, -8 and three zero words into the
    // block addressed by `local_2c`.
    let mut probe = crate::platform::GuestLocal::new( [
        (-32.0f32).to_bits(),
        8.0f32.to_bits(),
        32.0f32.to_bits(),
        (-8.0f32).to_bits(),
        0,
        0,
        0,
    ]);
    // unknown: 0x8007FB10 registers the probe; the export prints it as a call
    // with the animation block, the owner, the probe, a count of three, the
    // `+0x38F` byte and the scale triple.
    abi_call6!(
        0x8007_FB10,
        actor + 0x584,
        actor,
        probe.as_mut_ptr() as u32,
        3,
        platform::read_u8(actor + 0x38F) as u32,
        scale.as_mut_ptr() as u32
    );
    abi_call1!(0x8007_F900, actor + 0x584);
}

/// Starts the two `Wm_jr_crumble` effects owned by the actor.
///
/// # Original
/// - Ghidra: `FUN_80683b00` at `0x80683B00` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683b00_FUN_80683b00.c`
///
/// # Arguments
/// * `actor` - live board actor; effect objects at `+0x678` and `+0x78C`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls each effect's virtual `+0xA0` with
/// `(this, name, 0, position, 0, 0)`; the names are
/// `s_Wm_jr_crumble01_807ed3c8` and `s_Wm_jr_crumble02_807ed3d8`.
///
/// # Safety
/// Both `+0x678` and `+0x78C` must hold live effect objects with a valid
/// vtable.
///
/// # Confidence
/// high - both vtables, both slots, both strings and all six arguments are
/// explicit.
pub unsafe fn fn_80683b00(actor: usize) {
    let effect0 = actor + 0x678;
    let vtable0 = platform::read_u32(effect0) as usize;
    let start0 = platform::read_u32(vtable0 + 0xA0) as usize;
    abi_call6!(start0, effect0, crate::platform::rel(0x807E_D3C8u32), 0, actor + 0xAC, 0, 0);

    let effect1 = actor + 0x78C;
    let vtable1 = platform::read_u32(effect1) as usize;
    let start1 = platform::read_u32(vtable1 + 0xA0) as usize;
    abi_call6!(start1, effect1, crate::platform::rel(0x807E_D3D8u32), 0, actor + 0xAC, 0, 0);
}

/// Stops the two `Wm_jr_crumble` effects owned by the actor.
///
/// # Original
/// - Ghidra: `FUN_80683b80` at `0x80683B80` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683b80_FUN_80683b80.c`
///
/// # Arguments
/// * `actor` - live board actor; effect objects at `+0x678` and `+0x78C`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls each effect's virtual `+0xB0` with `(this, position, 0, 0)`.
///
/// # Safety
/// Both effect objects must be live with a valid vtable.
///
/// # Confidence
/// high - both slots and all four arguments are literal.
pub unsafe fn fn_80683b80(actor: usize) {
    let effect0 = actor + 0x678;
    let vtable0 = platform::read_u32(effect0) as usize;
    let stop0 = platform::read_u32(vtable0 + 0xB0) as usize;
    abi_call4!(stop0, effect0, actor + 0xAC, 0, 0);

    let effect1 = actor + 0x78C;
    let vtable1 = platform::read_u32(effect1) as usize;
    let stop1 = platform::read_u32(vtable1 + 0xB0) as usize;
    abi_call4!(stop1, effect1, actor + 0xAC, 0, 0);
}

/// Stops the board actor's animation and reports success.
///
/// # Original
/// - Ghidra: `FUN_80683d70` at `0x80683D70` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683d70_FUN_80683d70.c`
///
/// # Arguments
/// * `actor` - live board actor; animation block `+0x584`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8007F950(actor + 0x584)`.
///
/// # Safety
/// `actor` must be a fully constructed board actor.
///
/// # Confidence
/// high - one call and the literal return value.
pub unsafe fn fn_80683d70(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + 0x584);
    1
}

/// Releases one crumbling-board variant and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80684150` at `0x80684150` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684150_FUN_80684150.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be a live board actor or zero.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_80684150(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Handles the carried-object contact and the `0x130`/`0x135` spawn replies.
///
/// # Original
/// - Ghidra: `FUN_80684680` at `0x80684680` (936 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684680_FUN_80684680.c`
///
/// # Arguments
/// * `this` - the ridden actor: slot table `+0x668`, carried flags
///   `+0x686`, pose id `+0x38D`, body list `+0x69C`.
/// * `other` - the rider: actor id `+8`, mode byte `+0x38C`, view `+0x60`,
///   vertical speed `+0xEC`, class-token owner `+0x1464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Marks the carried slot, spawns the impact amount through `0x80685050`,
/// posts `0x80828A60` through virtual `+0xD4`, and halves the amount when a
/// second body is inside the `[0, 12]` height window.
///
/// # Safety
/// `this` and `other` must be live actors; `other+0x60`, `other+0x1464` and the
/// returned token object must hold valid vtables.
///
/// # Confidence
/// high - the export's `func_0x802dcd6c()` 64-bit return is the documented
/// `r25-r31` save helper, so `r3 = this`, `r4 = other` survive (the high word is
/// `this`, the low word `other`). The `char` id is `extsb`-signed, so negative
/// ids index before `+0x686`.
pub unsafe fn fn_80684680(this: usize, other: usize) {
    if platform::read_u8(other + 0x38C) != 1 {
        let id = platform::read_u16(other + 8);
        let slot = platform::read_u32(this + 0x668) as usize;
        if id == 0x130 {
            platform::write_u8(other + slot + 0x5FA, 1);
            if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
                let method = ptr_at(ptr_at(other + 0x60) + 0xD4);
                abi_call2!(method, other, crate::platform::rel(0x8082_8A60u32));
                platform::write_u8(
                    this + 0x38D,
                    platform::read_u8(actor_method0(other, 0x6C) as usize),
                );
            } else if platform::read_u8(other + slot + 0x5FA) != 0
                && platform::read_u8(other + slot + 0x608) == 0
                && platform::read_f32(other + 0xEC) <= platform::read_f32(crate::platform::rel(0x807C_9860))
            {
                call_f32_u32(
                    crate::platform::rel(0x8068_5050),
                    platform::read_f32(other + 0xEC) * platform::read_f32(crate::platform::rel(0x807C_9804)),
                    this as u32,
                );
            }
        } else if id == 0x135 {
            if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 && platform::read_u8(crate::platform::rel(0x807C_A498)) != 0 {
                platform::write_f32(other + 0xEC, platform::read_f32(crate::platform::rel(0x807C_A4A8)));
            }
        } else if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
            platform::write_f32(other + 0xEC, platform::read_f32(crate::platform::rel(0x807C_9870)));
        }
        return;
    }

    // observed: `lbz` + `extsb` - the carried id is a signed byte.
    let carried = platform::read_u8(actor_method0(other, 0x6C) as usize) as i8;
    let cell = (this as isize + carried as isize) as usize;
    platform::write_u8(cell + 0x686, 1);
    if abi_call2!(crate::platform::rel(0x8068_52C0), this, carried as i32 as u32) == 0 {
        if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
            let method = ptr_at(ptr_at(other + 0x60) + 0x3FC);
            call_f32x2_u32x4(
                method,
                platform::read_f32(crate::platform::rel(0x807C_981C)),
                platform::read_f32(other + 0xE8),
                other as u32,
                1,
                2,
                0,
            );
        }
        return;
    }

    if abi_call2!(0x8005_6CF0, other, 0x1C) != 0
        || abi_call2!(0x8005_6CF0, other, 0x1F) != 0
    {
        let zero = platform::read_f32(crate::platform::rel(0x807C_9860));
        let twelve = platform::read_f32(crate::platform::rel(0x807C_9820));
        let mut hit = 0usize;
        let mut index = 0usize;
        while index < 2 {
            if abi_call3!(crate::platform::rel(0x8068_43B0), other, this, index) == 0 {
                let entry = ptr_at(this + index * 4 + 0x69C);
                let delta = platform::read_f32(this + 0xB0) - platform::read_f32(entry + 0xB0);
                if zero <= delta && delta <= twelve {
                    hit = entry;
                    break;
                }
            }
            index += 1;
        }
        abi_call2!(crate::platform::rel(0x8068_4FA0), this, carried as i32 as u32);
        let mut amount = platform::read_f32(crate::platform::rel(0x807C_97FC));
        if hit != 0 {
            abi_call2!(crate::platform::rel(0x8068_4FA0), hit, carried as i32 as u32);
            amount *= platform::read_f32(crate::platform::rel(0x807C_985C));
            call_f32_u32(crate::platform::rel(0x8068_5050), amount, hit as u32);
        }
        call_f32_u32(crate::platform::rel(0x8068_5050), amount, this as u32);
        return;
    }

    // observed: three class tokens are tested in turn; the third shares the
    // second's `0.05` factor, and only `0.03`/`0.05`/`0.0` are reachable.
    let mut factor = platform::read_f32(other + 0xEC);
    let mut token = vmethod0(other + 0x1464, 0x28) as usize;
    if vmethod1(token, 0x10, 0x8035_425C) != 0 {
        factor *= platform::read_f32(crate::platform::rel(0x807C_9800));
    } else {
        token = vmethod0(other + 0x1464, 0x28) as usize;
        if vmethod1(token, 0x10, 0x8035_429C) != 0 {
            factor *= platform::read_f32(crate::platform::rel(0x807C_9808));
        } else {
            token = vmethod0(other + 0x1464, 0x28) as usize;
            if vmethod1(token, 0x10, 0x8035_431C) != 0 {
                factor *= platform::read_f32(crate::platform::rel(0x807C_9808));
            } else {
                factor *= platform::read_f32(crate::platform::rel(0x807C_9860));
            }
        }
    }
    call_f32_u32(crate::platform::rel(0x8068_5050), factor, this as u32);
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_80683d40` at `0x80683D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683d40_FUN_80683d40.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_80683d40(this: usize) -> u32 {
    vmethod0(this + 0x544, 0x14);
    1
}

/// Compares a lane offset against the height gap towards a second actor.
///
/// The `lane` index selects a signed byte from the `0x8042C1A0` table, which is
/// turned into a world-space offset (`byte * 32.0 * 0.5`), added to the second
/// actor's `+0xAC` height, and handed to `0x80072DB0` together with the
/// transform block at `+0x1EC`. The two floats that routine returns are used as
/// a lane-dependent X/Z correction of this actor's own `+0xAC` height.
///
/// # Original
/// - Ghidra: `FUN_806843b0` at `0x806843B0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806843b0_FUN_806843b0.c`
///
/// # Arguments
/// * `this` - live actor; height `+0xAC`, mirror byte `+0x348`, transform
///   `+0x1EC`.
/// * `other` - live actor whose height at `+0xAC` is the reference point.
/// * `lane` - small non-negative index into the byte table at `0x8042C1A0`.
///
/// # Returns
/// `true` when `lane * (this_height - (other_height + lane * 16.0))` is below
/// zero, i.e. when the two heights straddle the lane-offset plane.
///
/// # Side effects
/// Calls `0x80072DB0` (unknown, two-float out buffer); no memory writes.
///
/// # Safety
/// `this` and `other` must be live and `lane` must index the byte table.
///
/// # Confidence
/// high - the raw words `0x806843B0..0x806844E4` decode to the sequence below.
/// Two corrections against the export: (a) the `0x4330` word at `0x80684414`
/// pairs with `xoris r4,r4,0x8000` (`0x80684418`) and subtracts the signed magic
/// `0x807C9868 = 4503601774854144.0 (2^52 + 2^31)`, so the table byte is
/// sign-extended by the `extsb` at `0x80684410`; (b) the multipliers really are
/// single precision (`fmuls f1,f2,f1` at `0x80684408` with `f2 = 32.0` at
/// `0x807C9874` and `f1 = 0.5` at `0x807C985C`, then `fmuls` by the lane value),
/// so `byte as f32` is modelled directly instead of the `ldexpf` noise.
pub unsafe fn fn_806843b0(this: usize, other: usize, lane: i32) -> bool {
    // observed: lbzx into the 0x8042C1A0 table followed by extsb.
    let lane_value = platform::read_u8(0x8042_C1A0 + lane as usize) as i8 as f32;
    // observed: f2 = 32.0 (0x807C9874), f1 = 0.5 (0x807C985C); the compiler
    // folds the pair into 16.0 before multiplying by the lane byte.
    let step = platform::read_f32(crate::platform::rel(0x807C_9874)) * platform::read_f32(crate::platform::rel(0x807C_985C));
    let offset = lane_value * step;

    // unknown: 0x80072DB0 fills two floats from the transform at `this + 0x1EC`
    // and the lane offset angle.
    let mut local = crate::platform::GuestLocal::new( [0.0f32; 2]);
    call_u32x2_f32_arg(
        0x8007_2DB0,
        (this + 0x1EC) as u32,
        local.as_mut_ptr() as u32,
        offset,
    );

    let other_height = platform::read_f32(other + 0xAC);
    let target = offset + other_height;
    let mut height = platform::read_f32(this + 0xAC);
    if lane == 0 {
        if platform::read_u8(this + 0x348) == 0 {
            height += local[1];
        } else {
            // observed: `fneg` of the first output then `fadds`.
            height -= local[0];
        }
    } else if platform::read_u8(this + 0x348) == 0 {
        height -= local[1];
    } else {
        height += local[0];
    }

    // observed: `fsubs f1,f30,f31`, `fmuls f1,f2,f1` by the lane value, then
    // `fcmpo` against 0.0 (0x807C9860) and `rlwinm` of the CR0 LT bit.
    lane_value * (height - target) < 0.0f32
}

/// Splits a `-0.5` height step over the two `+0x69C` sub-actors of a `0x130`
/// actor and re-arms both of them.
///
/// # Original
/// - Ghidra: `FUN_80684500` at `0x80684500` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684500_FUN_80684500.c`
///
/// # Arguments
/// * `owner` - container whose `+4` word is the stepped actor (its `+0x69C`
///   array holds the two candidates and its `+0xB0` height is the reference).
/// * `trigger` - container whose `+4` word is the `0x130`-type actor that is
///   flagged at `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `trigger[+0x5F8] = 1`, calls [`fn_80684fa0`] with `0xFF` on the stepped
/// actor and on each accepted candidate, and advances each candidate's
/// `+0x678` accumulator through [`fn_80685050`].
///
/// # Safety
/// Both containers, the two actors and their `+0x69C` entries must be live.
///
/// # Confidence
/// medium - the export loses both parameters through the `0x802DCD6C`
/// save thunk, which stores `r3`/`r4`; `r3 + 4` and `r4 + 4` are then read
/// directly at `0x80684524`/`0x80684528`, so the two receivers are recovered
/// literally. The `0x130` type word, the `0.0 ..= 12.0` window and the `-0.5`
/// step are literal. The last occupant divides the already-divided value
/// (`fdivs f30,f30,f0` at `0x80684630` loops over the same `f30`), and a run
/// with no occupant passes the raw `-0.5`; both are reproduced.
pub unsafe fn fn_80684500(owner: usize, trigger: usize) {
    let actor = platform::read_u32(trigger + 4) as usize;
    let mover = platform::read_u32(owner + 4) as usize;
    if platform::read_u16(actor + 8) != 0x130 {
        return;
    }
    if platform::in_frame(crate::platform::rel(0x8065_73B0u32), || fn_806573b0(actor)) == 0 {
        return;
    }
    platform::write_u8(actor + 0x5F8, 1);

    let mut slots = [0usize; 2];
    let mut count = 0u32;
    for lane in 0..2usize {
        // observed: `FUN_806843B0(actor, mover, lane) == 0` is the hit test.
        if !platform::in_frame(crate::platform::rel(0x8068_43B0u32), || fn_806843b0(actor, mover, lane as i32)) {
            let candidate = platform::read_u32(mover + lane * 4 + 0x69C) as usize;
            let delta = platform::read_f32(mover + 0xB0) - platform::read_f32(candidate + 0xB0);
            if 0.0 <= delta && delta <= platform::read_f32(crate::platform::rel(0x807C_9820)) {
                slots[lane] = candidate;
                count += 1;
            }
        }
    }

    fn_80684fa0(mover, 0xFF);

    let mut amount = platform::read_f32(crate::platform::rel(0x807C_97FC)); // -0.5
    for lane in 0..2usize {
        if slots[lane] != 0 {
            fn_80684fa0(slots[lane], 0xFF);
            amount /= count as f32;
            fn_80685050(amount, slots[lane]);
        }
    }
    fn_80685050(amount, mover);
}

/// Allocates and constructs the `0x8A8`-byte derived board actor.
///
/// The base builder [`fn_80683750`] runs first (vtable `0x807ED3E8`), then the
/// derived vtable `0x807ED83C` is stored at `+0x60`. This is the heap twin of
/// the in-place constructor [`fn_80684a30`], which uses `0x807EDB10` instead.
///
/// # Original
/// - Ghidra: `FUN_806842D0` at `0x806842D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806842d0_FUN_806842d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x8A8` bytes, builds the base object with [`fn_80683750`], and
/// overwrites `+0x60` with `0x807ED83C`.
///
/// # Safety
/// The allocator and [`fn_80683750`] must be initialised.
///
/// # Confidence
/// high - the size `0x8A8`, the callee `0x80683750` (`0x806842F4 - 0xBA4`), the
/// vtable `0x807F0000 - 0x27C4` and the null test are literal.
pub unsafe fn fn_806842d0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x8A8) as usize;
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x8068_3750u32), || fn_80683750(object));
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_D83C));
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80684270` at `0x80684270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684270_FUN_80684270.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80684270` at `0x80684270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684270_FUN_80684270.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80684270(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806842a0` at `0x806842A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806842a0_FUN_806842a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806842a0` at `0x806842A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806842a0_FUN_806842a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806842a0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
