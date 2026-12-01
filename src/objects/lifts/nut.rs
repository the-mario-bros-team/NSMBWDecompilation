//! `daNut_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the height-follower state machine of the `0x80705xxx` actor.
///
/// While `+0x3FC` (a signed 16-bit vertical step) is positive the body only
/// forwards the interface event `0x8082F3A0` to virtual slot `+0x18` of the
/// object at `+0x394`. While the hold counter `+0x40C` is positive it counts
/// down and, when it reaches zero, snaps the floor `+0x3FE` to `-512`.
/// Otherwise it integrates `+0x3FC` by `+0x400`, clamps it against `+0x3FE`,
/// advances the rotation word `+0x100`, emits sound `0x2F7` with the wrapped
/// step as its parameter, re-arms the rate object at `+0x1EC` with `-1.0`, and
/// when flag bit `0x2A` of `+0x274` is set clears the step/floor and drops the
/// vertical node back to the body position `+0xB8`.
///
/// # Original
/// - Ghidra: `FUN_80706510` at `0x80706510` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706510_FUN_80706510.c`
///
/// # Arguments
/// * `this` - the lift actor; step `+0x3FC`, floor `+0x3FE`, rate `+0x400`,
///   hold counter `+0x40C`, angle `+0x100`, position `+0xAC`, node height
///   `+0xB8`, node scale/offset `+0xE8`, flags `+0x274`, interface `+0x394`,
///   rate object `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, `+0x3FE`, `+0x100`, `+0xAC`, `+0xE8`; calls `0x80706230`,
/// `0x8006CD40`, `0x802DE514`, `0x8006A4B0`, `0x801995A0`, `0x8006FA40` and
/// one interface virtual.
///
/// # Safety
/// `this` must be a live actor of this family and `+0x394` must hold a live
/// interface object.
///
/// # Confidence
/// high - every `lha`/`sth` displacement, the `0x2A` mask, the `0x2F7` sound id
/// and both float constants (`-1.0` at `0x807C_C6E8`, `0.0` at `0x807C_C6C4`)
/// are read from the raw words.
pub unsafe fn fn_80706510(this: usize) {
    if platform::read_u16(this + 0x3FC) as i16 <= 0 {
        if platform::read_i32(this + 0x40C) <= 0 {
            let mut delta = (platform::read_u16(this + 0x3FC) as i16 as i32)
                .wrapping_sub(platform::read_u16(this + 0x400) as i16 as i32);
            platform::write_u16(this + 0x3FC, delta as u16);
            // observed: the raw `extsh` re-sign-extends the truncated store.
            delta = delta as i16 as i32;
            let floor = platform::read_u16(this + 0x3FE) as i16 as i32;
            if delta < floor {
                platform::write_u16(this + 0x3FC, floor as u16);
            }

            abi_call1!(crate::platform::rel(0x8070_6230), this);
            abi_call1!(0x8006_CD40, this);

            // observed: reloaded after 0x80706230, exactly as the `lha` at
            // 0x807065AC does.
            let step = platform::read_u16(this + 0x3FC) as i16 as i32;
            let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16 as i32).wrapping_add(step);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

            if step != 0 {
                let wrapped = abi_call1!(0x802D_E514, step as u32) as u16 as i16;
                let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
                abi_call6!(
                    0x8019_95A0,
                    platform::read_u32(0x8042_9D60),
                    0x2F7,
                    platform::read_u32(this),
                    sample.as_ptr() as u32,
                    wrapped as i32 as u32,
                    0
                );
            }

            let mut rate = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807C_C6E8))]);
            abi_call2!(0x8006_FA40, this + 0x1EC, rate.as_mut_ptr() as u32);

            if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x2A != 0 {
                platform::write_u16(this + 0x3FE, 0);
                platform::write_u16(this + 0x3FC, 0);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6C4)));
                crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
            }
        } else {
            let countdown = platform::read_i32(this + 0x40C) - 1;
            platform::write_i32(this + 0x40C, countdown);
            if countdown == 0 {
                platform::write_u16(this + 0x3FE, 0xFE00);
            }
        }
    } else {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_F3A0u32)
        );
    }
}

/// Unconditional twin of [`fn_80706510`]'s integration path.
///
/// Decrements `+0x3FC` by `+0x400` and clamps against `+0x3FE`, always (there is
/// no positive-step or hold-counter gate), advances the angle `+0x100`, stops
/// the rate object at `+0x1EC`, and while flag `0x15` of `+0x274` is set drops
/// the vertical node to `+0xB8` with a zero offset. It then always emits sound
/// `0x2F6`, and finally signals the `0x8082F360` event on interface slot `+0x18`
/// when flag `0x2A` is set or the clamped step reached zero.
///
/// # Original
/// - Ghidra: `FUN_80706690` at `0x80706690` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706690_FUN_80706690.c`
///
/// # Arguments
/// * `this` - same lift actor layout as [`fn_80706510`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3FC`, `+0x3FE`, `+0x100`, `+0xAC`, `+0xE8`; calls `0x80706230`,
/// `0x8006CD40`, `0x8006FA40`, `0x802DE514`, `0x8006A4B0`, `0x801995A0` and one
/// interface virtual.
///
/// # Safety
/// `this` must be a live actor of this family and `+0x394` must hold a live
/// interface object.
///
/// # Confidence
/// high - the two masks (`0x15`, `0x2A`), the `0x2F6` sound id and the
/// `+0x3FC == 0` reload are raw-byte verified.
pub unsafe fn fn_80706690(this: usize) {
    let mut delta = (platform::read_u16(this + 0x3FC) as i16 as i32)
        .wrapping_sub(platform::read_u16(this + 0x400) as i16 as i32);
    platform::write_u16(this + 0x3FC, delta as u16);
    // observed: `extsh` re-sign-extends the truncated store before the compare.
    delta = delta as i16 as i32;
    let floor = platform::read_u16(this + 0x3FE) as i16 as i32;
    if delta < floor {
        platform::write_u16(this + 0x3FC, floor as u16);
    }

    abi_call1!(crate::platform::rel(0x8070_6230), this);
    abi_call1!(0x8006_CD40, this);

    let step = platform::read_u16(this + 0x3FC) as i16 as i32;
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16 as i32).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

    abi_call2!(0x8006_FA40, this + 0x1EC, 0);

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x15 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6C4)));
    }

    let wrapped = abi_call1!(0x802D_E514, step as u32) as u16 as i16;
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call6!(
        0x8019_95A0,
        platform::read_u32(0x8042_9D60),
        0x2F6,
        platform::read_u32(this),
        sample.as_ptr() as u32,
        wrapped as i32 as u32,
        0
    );

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x2A != 0
        || platform::read_u16(this + 0x3FC) as i16 == 0
    {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_F360u32)
        );
    }
}


/// Rebinds one 12-byte lane record to another record's id word.
///
/// The record layout is the one walked by [`fn_80706410`]: `+0x0` id,
/// `+0x4` owner handle, `+0x8` angle. The angle is re-read from the resolved
/// owner's rotation word `+0x100`, then `0x80706850` re-seats the record.
///
/// # Original
/// - Ghidra: `FUN_807067f0` at `0x807067F0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807067f0_FUN_807067f0.c`
///
/// # Arguments
/// * `record` - the 12-byte lane record (first argument of the C).
/// * `source` - record whose `+0x0` id word is copied into `record`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record + 0x0` and `record + 0x8`, then calls `0x80706850(record)`.
///
/// # Safety
/// `record` must be a live record; the object resolved from `record + 0x4`
/// must be non-null (the raw `lhz 0x100(r3)` has no null guard).
///
/// # Confidence
/// high - both stores, the `0x80162D00` resolve of `record + 0x4`, the
/// `lhz 0x100` source and the tail call to `0x80706850` are explicit.
pub unsafe fn fn_807067f0(record: usize, source: usize) {
    let owner = abi_call1!(0x8016_2D00, platform::read_u32(record + 4)) as usize;
    platform::write_u32(record, platform::read_u32(source));
    platform::write_u16(record + 8, platform::read_u16(owner + 0x100));
    // 0x80706850 has no Rust body yet; it is reached as a plain address.
    abi_call1!(crate::platform::rel(0x8070_6850), record);
}

/// Deleting destructor: `0x8015F800(this, 0)`, then the allocator release.
///
/// Byte-identical to [`fn_806511d0`] and [`fn_8068b260`] except for the two `bl`
/// displacements; the class it belongs to is still `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80706bd0` at `0x80706BD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706bd0_FUN_80706bd0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `free` - caller delete flag; positive releases the storage.
///
/// # Returns
/// `this`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be `0` or a live object owned by the `0x802B9280` allocator.
///
/// # Confidence
/// high - the null gate, the constant second argument and the signed delete
/// branch are literal.
pub unsafe fn fn_80706bd0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Destroys the twelve-record table and the three embedded sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80706980` at `0x80706980` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706980_FUN_80706980.c`
///
/// # Arguments
/// * `this` - object to tear down; `+0x438` table, `+0x3F0`/`+0x3D0` members.
/// * `count` - positive values additionally free the object via `0x80162920`.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` over `+0x438`, then `0x8016A340`,
/// `0x80069060`, `0x800671B0` and, when `count > 0`, `0x80162920`.
///
/// # Safety
/// `this` may be null (checked) and must otherwise be a live object.
///
/// # Confidence
/// high - the null guard, the `-1` sentinels (`li r4,-1`) and the `count > 0`
/// test (`cmpwi`/`bc 4,1` = branch unless greater) are all explicit.
pub unsafe fn fn_80706980(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0x438, crate::platform::rel(0x8070_5C20u32), 0xC, 0xC);
        abi_call2!(0x8016_A340, this + 0x3F0, 0xFFFF_FFFFu32);
        abi_call2!(0x8006_9060, this + 0x3D0, 0xFFFF_FFFFu32);
        abi_call2!(0x8006_71B0, this, 0);
        if count > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Advances one floating "carried item" along its node ring.
///
/// Resolves the record's `+4` handle with `0x80162D00`, subtracts the ring
/// offset `+8` from the target's `+0x100` count with 16-bit wrap, shifts the
/// difference right by the table value at `0x807CC6F0` selected by bit 4 of the
/// target's `+4` word, and treats the remainder as a `0..0x7C00` angle. When the
/// resolved actor behind `+0` is in state `1`/`2` and its `+0xEC` timer is
/// non-positive, the angle is fed through `0x80237C40` and the actor is snapped
/// with `0x80057D30` to `owner[+0xB0] + 0.5 * owner[+0x408] * cos(angle/256)`.
/// Every failure path clears the record's `+0` handle.
///
/// # Original
/// - Ghidra: `FUN_80706850` at `0x8070_6850` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80706850_FUN_80706850.c`
/// - Raw words: `bl 0x802DCD74` is `_savegpr_27` so `r3` (`this`) survives;
///   `subf r0,r5,r0` against `0xFFFF` and the `cmpl`/`bc 12,0` pair implement
///   the 16-bit borrow-aware subtraction; `rlwinm r0,r0,30,29,29` extracts bit
///   4 as index 0/4 into `0x807CC6F0` (read out as `{3, 2}`); `sraw`/`subf`
///   fold to `angle - (angle >> shift)`; `sth r27,0x8(r1)` + `psq_l ...,1,3`
///   (GQR3) is the unsigned 16-bit angle times `0x807CC6F8` (`0.00390625`).
///
/// # Arguments
/// * `this` - 12-byte record; `+0` tracked handle, `+4` owner handle, `+8` ring
///   offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0` (`0` on every rejection) and, on success, calls `0x80057D30`.
///
/// # Safety
/// `this` must be a live record and both `0x80162D00` handles must resolve to
/// readable actors.
///
/// # Confidence
/// high - the guard chain, the 16-bit subtraction, the `{3, 2}` shift table
/// indexed by bit 4, the `0x7C00` limit, the `0.5`/`1/256` constants and the
/// `+0xEC`/`+0x38C` gates are literal.
pub unsafe fn fn_80706850(this: usize) {
    let owner = abi_call1!(0x8016_2D00, platform::read_u32(this + 4)) as usize;
    let target_count = platform::read_u16(owner + 0x100);
    let offset = platform::read_u16(this + 8);

    // observed: `0xFFFF - offset` + `cmpl` selects the borrow-aware difference.
    let difference = if offset <= target_count {
        target_count.wrapping_sub(offset)
    } else {
        target_count.wrapping_sub(offset).wrapping_sub(1)
    };

    let shift_index = ((platform::read_u32(owner + 4) >> 4) & 1) as usize * 4;
    let shift = platform::read_u32(crate::platform::rel(0x807C_C6F0) + shift_index) & 0x3F;
    let dropped = (((difference as i32) >> shift) as u32) & 0xFFFF;
    let angle = (difference as u32).wrapping_sub(dropped);

    if angle & 0xFFFF > 0x7C00 {
        platform::write_u32(this, 0);
        return;
    }

    let target = abi_call1!(0x8016_2D00, platform::read_u32(this)) as usize;
    if target == 0 {
        return;
    }
    let state = platform::read_u8(target + 0x38C);
    if state != 1 && state != 2 {
        return;
    }
    if platform::read_f32(target + 0xEC) > platform::read_f32(crate::platform::rel(0x807C_C6C4)) {
        // observed: 0x807CC6C4 is 0.0 - a positive timer rejects the record.
        platform::write_u32(this, 0);
        return;
    }

    let lift = platform::read_f32(crate::platform::rel(0x807C_C6BC)) * platform::read_f32(owner + 0x408); // 0.5
    let phase = (angle & 0xFFFF) as f32 * platform::read_f32(crate::platform::rel(0x807C_C6F8)); // 1/256
    let wave = call_f32_f32(0x8023_7C40, phase);
    call_f32_u32(
        0x8005_7D30,
        platform::read_f32(owner + 0xB0) + lift * wave,
        target as u32,
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80706cf0` at `0x80706CF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706cf0_FUN_80706cf0.c`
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
/// - Ghidra: `FUN_80706cf0` at `0x80706CF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706cf0_FUN_80706cf0.c`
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
pub unsafe fn fn_80706cf0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80706d20` at `0x80706D20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706d20_FUN_80706d20.c`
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
/// - Ghidra: `FUN_80706d20` at `0x80706D20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706d20_FUN_80706d20.c`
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
pub unsafe fn fn_80706d20(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
