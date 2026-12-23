//! `daLiftBalance_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Notifies the ride state machine when the player count reaches the target.
///
/// # Original
/// `FUN_806C7BA0`, `0x806C7BA0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c7ba0_FUN_806c7ba0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; target count at `+0x499`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the untranslated `0x806C7890` probe with three stack results, and when
/// the target count is reached switches the interface to `DAT_8082D0C8`.
///
/// # Safety
/// `actor` must be live and `0x806C7890` must be the probe described by the
/// export.
///
/// # Confidence
/// high - the compare and the interface switch are explicit.
/// `// unknown:` the three probe outputs at `sp+0x10`, `sp+0x0C`, `sp+0x08` are
/// only four and twelve bytes wide in the frame.
pub unsafe fn fn_806c7ba0(actor: usize) {
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 0x1C]);
    let base = scratch.as_mut_ptr();
    let count = abi_call4!(
        crate::platform::rel(0x806C_7890),
        actor,
        base.add(0x10) as u32,
        base.add(0x0C) as u32,
        base.add(0x08) as u32
    );
    if (crate::game::layouts::DaLiftBalance::at(actor as usize).unk_499() as i32) <= count as i32 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D0C8));
    }
}

/// Per-frame attack/charge tick: speed ramp, flash countdown and section limit.
///
/// Asks the child scanner `0x806C7890` for `(sum, hit, flags)`, advances the
/// speed accumulator `+0xAC` by a table-selected amount (or by `0.0` while
/// `flags & 2` is held), maintains the two-entry flash countdown, converts the
/// speed to a 16-bit angle for `0x806C7A20`, and finally clamps `+0xB0` to a
/// value derived from the current stage's section-4b entry, calling the
/// object's virtual `+0x18` slot when the clamp bites.
///
/// # Original
/// - Ghidra: `FUN_806c7c20` at `0x806C7C20` (668 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7c20_FUN_806c7c20.c`
///
/// # Arguments
/// * `this` - owner; speed `+0xAC`, clamp value `+0xB0`, section id `+0x349`,
///   interface object `+0x394`, countdown pair `+0x494`/`+0x496`, modes
///   `+0x498`/`+0x49A`/`+0x49B`, flash `+0x49E` and flags `+0x49F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, the countdown fields and the flash fields, and calls
/// `0x806C7890`, `0x806C7A20`, `0x8008E410` and one vtable slot.
///
/// # Safety
/// `this` must be a live object; the scanner writes through the three stack
/// locals handed to it, so nothing outside `this` is dereferenced here.
///
/// # Confidence
/// medium - every store, constant and comparison is literal, but the contract of
/// `0x806C7890` (its `(sum, hit, flags)` out-parameters) is taken from the
/// sibling spec analysis rather than from this body, and the limit conversion is
/// an arithmetic re-derivation (see below). `observed:` the raw words at
/// `0x806C7E40..0x806C7E74` compute `-(raw * 4096 + 0x80000) / 4096`, i.e.
/// exactly `-(raw + 128.0)`, not the `(raw - 0x80000) / 4096` the wave-151 spec
/// prose states: `neg r3,r0` runs before `addis r0,r3,-8`.
pub unsafe fn fn_806c7c20(this: usize) {
    let mut pos = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let mut hit = crate::platform::GuestLocal::<i32>::new( 0i32);
    let mut flags = crate::platform::GuestLocal::<u32>::new( 0u32);
    let count = abi_call4!(
        crate::platform::rel(0x806C_7890),
        this,
        (pos.as_mut_ptr() as *mut f32) as usize,
        (hit.as_mut_ptr() as *mut i32) as usize,
        (flags.as_mut_ptr() as *mut u32) as usize
    ) as i32;

    // observed: `addi r0,r4,-2` + `cmpli r0,1` is an unsigned range test, so both
    // mode 2 and mode 3 take the first arm.
    let mode2 = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49a();
    if mode2.wrapping_sub(2) <= 1 {
        if count < crate::game::layouts::DaLiftBalance::at(this as usize).unk_49b() as i32 {
            let v = crate::game::layouts::DaLiftBalance::at(this as usize).unk_496() as i16;
            crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(v.wrapping_sub(1) as u16);
        } else {
            crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(crate::game::layouts::DaLiftBalance::at(this as usize).unk_494());
        }
    } else if mode2 == 1 {
        let v = crate::game::layouts::DaLiftBalance::at(this as usize).unk_496() as i16;
        crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_496(v.wrapping_sub(1) as u16);
    }

    let mut speed = platform::read_f32(crate::platform::rel(0x807C_B104));
    if *flags & 2 == 0 {
        // observed: `lfsx` with `count * 4` and no bounds check; `count` indexes
        // the same array that holds the `+-4.0` clamps at index 7 and 8.
        let slot = crate::platform::rel(0x807C_B114usize).wrapping_add((count as u32).wrapping_mul(4) as usize);
        speed = *pos * platform::read_f32(slot);
        if speed < platform::read_f32(crate::platform::rel(0x807C_B130)) {
            speed = platform::read_f32(crate::platform::rel(0x807C_B130));
        } else if speed > platform::read_f32(crate::platform::rel(0x807C_B134)) {
            speed = platform::read_f32(crate::platform::rel(0x807C_B134));
        }
    }

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + speed);
    match crate::game::layouts::DaLiftBalance::at(this as usize).unk_498() {
        0 => {
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B138));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        1 => {
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B13C));
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        2 => {
            if *flags & 1 != 0 {
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(0x78);
                let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() | 0x80;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
            } else if *hit != 0 && crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x80 != 0 {
                let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x7F;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(0);
            }
            let t = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49e();
            if t != 0 {
                let t = t - 1;
                crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49e(t);
                if t == 0 {
                    let f = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x7F;
                    crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49f(f);
                }
            }
            // observed: `rlwinm r0,r0,27,29,29` extracts flag bit 7 into the
            // `+0.25` / `-0.25` slot pair at `0x807CB128`.
            let idx = if crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() & 0x80 != 0 {
                4
            } else {
                0
            };
            let v = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_B128) + idx);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(v);
        }
        _ => {}
    }

    if *flags & 2 == 0 {
        // observed: `fneg` then two `fmuls` (0.25 and 4096.0), then `fctiwz` and
        // `extsh`, i.e. truncation toward zero followed by a 16-bit wrap.
        let a = (-speed) * platform::read_f32(crate::platform::rel(0x807C_B138)) * platform::read_f32(crate::platform::rel(0x807C_B140));
        abi_call2!(crate::platform::rel(0x806C_7A20), this, (a as i32) as i16 as u32);
    }

    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage_base = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if platform::read_u32(stage_base + 0x2C) == 0 {
        0
    } else {
        stage_base
    };
    // unknown: 0x8008E410 returns the section-4b descriptor for `(stage, id)`;
    // only its `+2` u16 is read here.
    let entry = abi_call3!(0x8008_E410, stage, crate::game::layouts::DActor::at(this as usize).unk_349(), 0) as usize;
    let raw = platform::read_u16(entry + 2) as i32;
    let limit = -((raw as f32) + 128.0);
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() >= limit {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(limit);
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_D108));
    }
}


/// Lifts the `test_lift` model when the animation phase is even.
///
/// # Original
/// `FUN_806C76A0`, `0x806C76A0`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c76a0_FUN_806c76a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live elevator actor; state byte `+0x49A`, timer `+0x496`,
///   position `+0xAC`, matrix `+0x7C`, model `+0x3F0`, root `+0xDC`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// When the state byte is `0`, the timer exceeds `0x7F`, or bit 2 of the timer
/// is clear, rebuilds the matrix, applies the yaw from `+0x104`, binds the
/// model and runs its virtual `+0x14`.
///
/// # Safety
/// `actor` must be live and the model at `+0x3F0` constructed.
///
/// # Confidence
/// high - the gate and the matrix/model sequence are explicit.
pub unsafe fn fn_806c76a0(actor: usize) -> u32 {
    let state = crate::game::layouts::DaLiftBalance::at(actor as usize).unk_49a();
    let timer = crate::game::layouts::DaLiftBalance::at(actor as usize).unk_496();
    if state == 0
        || timer as i16 > 0x7F
        || ((timer as i16 as i32 as u32) >> 2) & 1 == 0
    {
        let matrix = actor + DBaseActor::OFFSET_MATRIX;
        call_f32x3_u32(
            0x801C_0BD0,
            crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
            crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
            matrix as u32,
        );
        let mut yaw = crate::platform::GuestLocal::new( crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16);
        abi_call2!(0x8016_EEF0, matrix, (yaw.as_mut_ptr() as *mut u16) as u32);
        abi_call2!(0x8016_A170, actor + 0x3F0, matrix);
        abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
        abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
        vmethod0(actor + 0x3F0, 0x14);
    }
    1
}

/// Loads the `test_lift` BRRES and binds its pane.
///
/// # Original
/// `FUN_806C77E0`, `0x806C77E0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c77e0_FUN_806c77e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live elevator actor; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/test_lift.brres`, resolves the `test_lift` pane, builds the
/// model with `0x80239E30`, binds it with `0x80169D90` (node count `0x20`),
/// calls `0x80064BF0`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - all three strings and the call sequence are explicit.
pub unsafe fn fn_806c77e0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_9178u32),
        crate::platform::rel(0x807F_9164u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_9178u32))]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Steps a 16-bit angle toward its target by at most `0x100`.
///
/// # Original
/// `FUN_806C7A20`, `0x806C7A20`, 68 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c7a20_FUN_806c7a20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object with the current angle at `+0x104`.
/// * `target` - target angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the clamped angle to `+0x104`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches and the `0x100` step are explicit.
pub unsafe fn fn_806c7a20(actor: usize, target: i16) {
    let current = DBaseActor::at(actor).angle().z();
    let next = if target.wrapping_sub(current) < 0 {
        let lower = current.wrapping_sub(0x100);
        if target.wrapping_sub(lower) > 0 {
            target
        } else {
            lower
        }
    } else {
        let upper = current.wrapping_add(0x100);
        if target.wrapping_sub(upper) < 0 {
            target
        } else {
            upper
        }
    };
    DBaseActor::at(actor).angle().set_z((next as u16) as i16);
}

/// Attaches a player object to the `test_lift` platform.
///
/// # Original
/// `FUN_806C7A70`, `0x806C7A70`, 272 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c7a70_FUN_806c7a70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `_actor` - the receiver printed as `param_1`; the body never reads it.
/// * `lift` - the lift actor to attach the players to.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the "attached" byte at `+0x390`, walks the four player slots through
/// `0x8005F900`, and reparents every player whose owner at `+0x2A78` is this
/// platform. Then marks the platform active and queues the camera/effect call
/// `0x800E23C0`.
///
/// # Safety
/// `platform` must be live and the player table initialised.
///
/// # Confidence
/// high - the four-slot loop and every call are explicit. The first argument is
/// unused by the body (`// observed:`).
pub unsafe fn fn_806c7a70(_actor: usize, lift: usize) {
    platform::write_u8(lift + 0x390, 1);
    for slot in 0..4 {
        let player = abi_call1!(0x8005_F900, slot) as usize;
        if player != 0 {
            let owner = abi_call1!(0x8016_2D00, platform::read_u32(player + 0x2A78)) as usize;
            if owner == lift {
                abi_call2!(0x8012_E510, player, lift);
            }
        }
    }
    abi_call2!(0x8006_4D10, lift, 1);
    call_f32x2_u32x3(
        0x800E_23C0,
        platform::read_f32(0x8042_CC88),
        platform::read_f32(0x8042_CC8C),
        platform::read_u32(0x8042_A050),
        lift as u32,
        1,
    );
}

/// Allocates and constructs the `0x4A0`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_806c7360` at `0x806C7360` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c7360_FUN_806c7360.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation fails.
///
/// # Side effects
/// One `0x4A0`-byte allocation and five constructor calls.
///
/// # Safety
/// The heap allocator must be initialised; the returned pointer must be
/// released through the matching destructor.
///
/// # Confidence
/// medium - the size, vtable, field offsets and call targets are literal; the
/// class identity and the callees' contracts are `// unknown:`.
pub unsafe fn fn_806c7360() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A0u32) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_9188));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, object + 0x3F0);
        abi_call1!(0x800D_B130, object + 0x430);
    }
    object
}

/// Scans the `+0x440` object list and reports the lift-probe totals.
///
/// Objects of kind `1`/`2` add `node[+0x24] - 60.0` to the caller's float,
/// raise the flash timer to `30` and set flag bit `0` when `+0x10D4 & 2` is
/// live under a non-negative `+0x49F`, set flag bit `1` for `+0x10D4 & 0x60`,
/// and adopt the probe (`out_adopted = 1`) when `0x80056CF0(object, 0x1C)`
/// accepts an idle object. Objects of kind `3` whose `+0x1EC` check passes get
/// `+0x459 = (node[+0x24] - 60.0 < 0.0)` and a [`fn_806c7a70`] attach call.
///
/// # Original
/// - Ghidra: `FUN_806c7890` at `0x806C7890` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c7890_FUN_806c7890.c`
///
/// # Arguments
/// * `this` - the lift probe owner; list head `+0x440`, timer `+0x49C`,
///   signed gate byte `+0x49F`. Recovered from the `0x802DCD64` thunk.
/// * `total` - receives the accumulated float, pre-set to `0.0`.
/// * `adopted` - receives `1` when a probe object is adopted, pre-set to `0`.
/// * `flags` - receives bit `0` (live contact) and bit `1` (latched contact).
///
/// # Returns
/// The number of kind `1`/`2` objects seen; the caller compares it against
/// `+0x49B` (`fn_806c7ba0`, `fn_806c7c20` read it the same way).
///
/// # Side effects
/// Writes the three out-parameters, `object + 0x459`, and decrements the
/// `+0x49C` timer when it is non-zero.
///
/// # Safety
/// The list threaded through `+0x440` must be valid; the out pointers must be
/// writable for their stated widths.
///
/// # Confidence
/// high - the argument order is confirmed by [`fn_806c7ba0`]/`fn_806c7c20`
/// (`r4` float sum, `r5` adopted word, `r6` flag word), the `0x49F` test is the
/// `rlwinm` sign-bit extract Ghidra prints as `-1 < (char)`, and the constants
/// `0x807CB100 = -60.0` / `0x807CB104 = 0.0` were read from the REL.
pub unsafe fn fn_806c7890(
    this: usize,
    total: *mut f32,
    adopted: *mut u32,
    flags: *mut u32,
) -> u32 {
    let mut count = 0u32;
    // observed: `stw`/`stfs` through r4..r6: the three out-parameters are guest
    // addresses, written through guest memory, not host pointers.
    platform::write_u32(adopted as usize, 0);
    platform::write_f32(total as usize, platform::read_f32(crate::platform::rel(0x807C_B104))); // 0.0
    platform::write_u32(flags as usize, 0);

    let mut timer = crate::game::layouts::DaLiftBalance::at(this as usize).unk_49c();
    let bias = platform::read_f32(crate::platform::rel(0x807C_B100)); // -60.0
    let mut node = crate::game::layouts::DaLiftBalance::at(this as usize).unk_440() as usize;

    while node != 0 {
        let object = platform::read_u32(node + 4) as usize;
        let kind = platform::read_u8(object + 0x38C);

        if kind == 1 || kind == 2 {
            count += 1;
            let distance = platform::read_f32(node + 0x24) + bias;
            platform::write_f32(total as usize, platform::read_f32(total as usize) + distance);

            let state = platform::read_u32(object + 0x10D4);
            if (crate::game::layouts::DaLiftBalance::at(this as usize).unk_49f() as i8) >= 0 && (state & 2) != 0 {
                timer = 30;
                platform::write_u32(flags as usize, platform::read_u32(flags as usize) | 1);
            }
            if (state & 0x60) != 0 {
                platform::write_u32(flags as usize, platform::read_u32(flags as usize) | 2);
            }
            if timer == 0 && platform::call2(0x8005_6CF0, object as u32, 0x1C) != 0 {
                platform::write_u32(adopted as usize, 1);
                timer = 30;
            }
        } else if kind == 3
            && platform::call2(0x8006_EF40, (object + 0x1EC) as u32, 0) != 0
        {
            let distance = platform::read_f32(node + 0x24) + bias;
            platform::write_u8(
                object + 0x459,
                (distance < platform::read_f32(crate::platform::rel(0x807C_B104))) as u8,
            );
            crate::platform::in_frame(crate::platform::rel(0x806C_7A70u32), || fn_806c7a70(this, object));
        }

        node = platform::read_u32(node + 0xC) as usize;
    }

    if timer != 0 {
        crate::game::layouts::DaLiftBalance::at(this as usize).set_unk_49c(timer - 1);
    }
    count
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Byte-identical sibling of [`fn_806c6e40`]; the next function in the window,
/// `0x806C8260`, is the unrelated `Position_*` bone copier.
///
/// # Original
/// - Ghidra: `FUN_806C8200` at `0x806C8200` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c8200_FUN_806c8200.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - byte-for-byte the same instruction sequence as [`fn_806bf4b0`].
pub unsafe fn fn_806c8200(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c8320` at `0x806C8320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8320_FUN_806c8320.c`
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
/// - Ghidra: `FUN_806c8320` at `0x806C8320` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8320_FUN_806c8320.c`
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
pub unsafe fn fn_806c8320(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c8350` at `0x806C8350` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8350_FUN_806c8350.c`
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
/// - Ghidra: `FUN_806c8350` at `0x806C8350` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8350_FUN_806c8350.c`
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
pub unsafe fn fn_806c8350(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
