//! `daNut_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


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
                abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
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
            abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, rate.as_mut_ptr() as u32);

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

    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x15 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x());
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6C4)));
    }

    let wrapped = abi_call1!(0x802D_E514, step as u32) as u16 as i16;
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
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
    let state = DActor::at(target).kind();
    if state != 1 && state != 2 {
        return;
    }
    if DBaseActor::at(target).speed().y() > platform::read_f32(crate::platform::rel(0x807C_C6C4)) {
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
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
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
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/obj_nut.brres` and its single pane.
///
/// # Original
/// `FUN_80705FB0`, `0x80705FB0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80705fb0_FUN_80705fb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - nut actor; accessor `+0x3D0`, resource `+0x3EC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `obj_nut` from `g3d/obj_nut.brres`, binds it with priority `0x20`
/// and finalises it.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn fn_80705fb0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_4678u32),
        crate::platform::rel(0x8080_4664u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x8080_4678u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Post-load initialiser of the `obj_nut` actor.
///
/// Runs the model loader [`fn_80705fb0`], sizes and centres the nut block from
/// the `+0x04` bitfield, installs the collision record at `+0x148` with callback
/// `0x80706280`, writes the pose at `+0x164..+0x170`, creates one motion record
/// (three words at `+0x41C` or four at `+0x428`), copies the class word into the
/// twelve records at `+0x43C`, starts the `0x8082F360` clip and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80705c60` at `0x80705C60` (840 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705c60_FUN_80705c60.c`
///
/// # Arguments
/// * `this` - `obj_nut` actor; bitfield `+0x04`, position `+0xAC..+0xB4`,
///   collision record `+0x148`, pose `+0x164..+0x170`, motion `+0x1EC`,
///   extents `+0x318..+0x344`, `+0x404..+0x418`, records `+0x41C`/`+0x428`.
///
/// # Returns
/// `1` on every path (`li r3,1` at `0x80705F90`).
///
/// # Side effects
/// Writes the whole layout above, registers the collision record and starts the
/// idle clip through the animator at `+0x394` (slot `+0x18`).
///
/// # Safety
/// `this` must be a freshly allocated `obj_nut` actor; `0x8042BB08`,
/// `0x8042BB0C` and the `0x807CC6xx` literal block must be mapped.
///
/// # Confidence
/// medium - every instruction, constant and call is literal; the meaning of the
/// motion records is not proven, and the `+0x420`/`+0x434` conversions are an
/// artefact of the shipped single-precision sequence (they evaluate to `0`, not
/// to a fixed-point constant).
pub unsafe fn fn_80705c60(this: usize) -> u32 {
    abi_call1!(crate::platform::rel(0x8070_5FB0), this);

    let bits = platform::read_u32(this + 0x04);
    // observed: `rlwinm r5,r0,0,29,31` = bits 0-2, `rlwinm r4,r0,28,31,31` =
    // bit 4.
    let width = 16.0 * ((bits & 7) as f32 + 4.0);
    let height = 16.0 * (((bits >> 4) & 1) as f32 + 1.0);
    let half_width = 0.5 * width;
    let half_height = 0.5 * height;
    let x = DBaseActor::at(this).pos().x() + half_width;
    let y = DBaseActor::at(this).pos().y() - half_height;
    let z = DBaseActor::at(this).pos().z();

    // observed: 0x80705CD4..0x80705D3C, store order preserved.
    platform::write_f32(this + 0x404, width);
    platform::write_f32(this + 0x408, height);
    DBaseActor::at(this).scale().set_x(1.0);
    DBaseActor::at(this).scale().set_y(1.0);
    DBaseActor::at(this).scale().set_z(1.0);
    DBaseActor::at(this).pos().set_x(x);
    DBaseActor::at(this).pos().set_y(y);
    platform::write_f32(this + 0x410, x);
    platform::write_f32(this + 0x414, y);
    platform::write_f32(this + 0x418, z);

    let world_a = platform::read_f32(0x8042_BB0C);
    let world_b = platform::read_f32(0x8042_BB08) + 160.0;
    DActor::at(this).set_unk_338(world_a);
    DActor::at(this).set_unk_33c(world_a);
    DActor::at(this).set_unk_340(world_b);
    DActor::at(this).set_unk_344(world_b);
    DActor::at(this).visible_offset().set_x(0.0);
    DActor::at(this).visible_offset().set_y(0.0);
    DActor::at(this).visible_size().set_x(half_width);
    DActor::at(this).visible_size().set_y(half_height);

    // observed: the template `0x807CC648` supplies the six-word collision
    // record and the `0x80706280` touch callback.
    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807C_C648u32));
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);

    // observed: pose block; `12.0 * [+0xE0]`, `0.5 * [+0x404]`.
    platform::write_f32(this + 0x164, 0.0);
    platform::write_f32(
        this + 0x168,
        12.0 * DBaseActor::at(this).scale().y(),
    );
    platform::write_f32(
        this + 0x16C,
        0.5 * platform::read_f32(this + 0x404),
    );
    platform::write_f32(this + 0x170, 2.0);

    // observed: the shipped sequence is `fsubs` of `(f32)(2^52 + 0x30000)` and
    // `(f32)2^52`, then `fmuls` by `[+0xDC]` and `fctiwz`. Both operands round
    // to 2^52 in single precision, so the product is 0.0 in both arms. The
    // expression is kept so the provenance is visible.
    // observed 0x80705DB8: `lis r0,0x3` builds 0x4330_0000_8003_0000, so the
    // addend is 0x30000 (the value rounds to 0 either way).
    let arm_value = (((1u64 << 52) + 0x30000) as f64 as f32
        - ((1u64 << 52) as f64) as f32)
        * DBaseActor::at(this).scale().x();

    // observed: `rlwinm. r0,r0,28,31,31` selects one bit, so the `== 2` and
    // `== 3` arms at 0x80705E84..0x80705F68 are dead in the shipped image.
    if ((bits >> 4) & 1) == 0 {
        platform::write_u32(this + 0x41C, 0);
        platform::write_u32(this + 0x424, 0);
        platform::write_i32(this + 0x420, arm_value as i32);
        abi_call5!(0x8006_D090, this + DActor::OFFSET_BC, this, 0u32, 0u32, this + 0x41C);
    } else {
        platform::write_u32(this + 0x428, 1);
        platform::write_u32(this + 0x42C, 0x0000_C000);
        platform::write_u32(this + 0x430, 0xFFFF_4000);
        platform::write_i32(this + 0x434, arm_value as i32);
        abi_call5!(0x8006_D090, this + DActor::OFFSET_BC, this, 0u32, 0u32, this + 0x428);
    }

    abi_call1!(crate::platform::rel(0x8070_61F0), this);
    // observed: animator slot `+0x18` starts the `0x8082F360` clip.
    vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_F360));
    1
}

/// A-type destructor: releases `this` through `0x802B9280` when both
/// `this` and `count` are non-zero, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80705c20` at `0x80705C20` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80705c20_FUN_80705c20.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - release count; the call is skipped when it is `0`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && count > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn fn_80705c20(this: usize, count: u32) -> usize {
    // `cmpwi r4,0; ble`: a signed test, so -1 skips the release.
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Releases the first empty slot among twelve 12-byte records at `+0x438`.
///
/// # Original
/// - Ghidra: `FUN_80706410` at `0x80706410` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706410_FUN_80706410.c`
///
/// # Arguments
/// * `this` - owner of the twelve-record lane table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x807067F0(slot)` on the first record whose first word is zero.
///
/// # Safety
/// `this + 0x438..+0x4C4` must be readable.
///
/// # Confidence
/// high - the `li r0,12` countdown, the `+0x0C` stride and the zero test are
/// literal.
pub unsafe fn fn_80706410(this: usize, other: usize) {
    for index in 0..12usize {
        let slot = this + 0x438 + index * 12;
        if platform::read_u32(slot) == 0 {
            // observed: a tail call (`b`) with `r4` (the other actor) passed through.
            abi_call2!(crate::platform::rel(0x8070_67F0), slot, other);
            return;
        }
    }
}

/// Seeds the twelve 12-byte records at `+0x43C` with the word at `this`.
///
/// # Original
/// - Ghidra: `FUN_807061f0` at `0x807061F0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807061f0_FUN_807061f0.c`
///
/// # Arguments
/// * `this` - object whose first word is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twelve stores at `+0x43C` through `+0x4C0`, stride `0x0C`.
///
/// # Safety
/// `this + 0x43C..+0x4C4` must be writable.
///
/// # Confidence
/// high - the shared source word and all twelve store offsets are literal.
pub unsafe fn fn_807061f0(this: usize) {
    let value = platform::read_u32(this);
    for index in 0..12usize {
        platform::write_u32(this + 0x43C + index * 12, value);
    }
}

/// Rebuilds the `+0xE8` vertical node vector from the signed step `+0x3FC`.
///
/// `+0xE8` receives `0.00067138671875 * (i16)+0x3FC`; `+0xEC` and `+0xF0` are
/// cleared. This is the helper both [`fn_80706510`] and `0x80706690` call at
/// the top of their integration path.
///
/// # Original
/// - Ghidra: `FUN_80706230` at `0x80706230` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706230_FUN_80706230.c`
///
/// # Arguments
/// * `this` - the height-follower actor; `+0x3FC` is its signed 16-bit step,
///   `+0xE8`/`+0xEC`/`+0xF0` the node scale/offset triple.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0xF0` and `+0xE8` in that order.
///
/// # Safety
/// `this` must be a live actor of this family.
///
/// # Confidence
/// high - `lha 0x3FC` proves the signed load; the `0x43300000`/`xoris 0x8000`
/// pair minus the double at `0x807C_C6D8` (`0x43300000_80000000` =
/// `2^52 + 2^31`) recovers that value exactly, `0x807C_C6E0` is
/// `0.00067138671875` and `0x807C_C6C4` is `0.0`. The two `stfs` land before
/// the `fmuls`, so `+0xE8` is written last, as in the raw words.
pub unsafe fn fn_80706230(this: usize) {
    // observed: the compiler's signed-int-to-double magic pair; the value is
    // the sign-extended halfword at +0x3FC.
    let step = platform::read_u16(this + 0x3FC) as i16 as f32;
    let zero = platform::read_f32(crate::platform::rel(0x807C_C6C4));
    DBaseActor::at(this).speed().set_y(zero);
    DBaseActor::at(this).speed().set_z(zero);
    DBaseActor::at(this).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C6E0)) * step);
}

/// Looks up a word id in the twelve-entry table at `+0x438`.
///
/// # Original
/// - Ghidra: `FUN_80706360` at `0x80706360` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706360_FUN_80706360.c`
///
/// # Arguments
/// * `this` - owner of the `12 * 0xC`-byte table at `+0x438`.
/// * `key` - pointer to the searched word.
///
/// # Returns
/// `0` when the word is present, `1` when the twelve entries are exhausted.
///
/// # Safety
/// `this + 0x438..+0x4C4` and `key` must be readable.
///
/// # Confidence
/// high - the two-pass `bdnz` loop only walks six words per pass at `0x48`
/// stride, i.e. the same twelve `0xC`-stride entries; every match returns the
/// literal `0` (`li r3,0`), which Ghidra mis-rendered as the dead `uVar2`
/// accumulator (`5` on the second pass).
pub unsafe fn fn_80706360(this: usize, key: usize) -> u32 {
    let wanted = platform::read_u32(key);
    let mut entry = this + 0x438;
    let mut index = 0;
    while index < 12 {
        if platform::read_u32(entry) == wanted {
            return 0;
        }
        entry += 0xC;
        index += 1;
    }
    1
}

/// Re-seats every occupied table slot and refreshes the descriptor words.
///
/// # Original
/// - Ghidra: `FUN_80706440` at `0x80706440` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706440_FUN_80706440.c`
///
/// # Arguments
/// * `this` - owner of the twelve `0xC`-stride records at `+0x438`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80706850` per non-zero record; when at least one was live, writes
/// `0x600` to `+0x3FC` and clears `+0x400`, otherwise writes `0x30` to `+0x400`.
///
/// # Safety
/// `this` must be live for the full table and the two halfword fields.
///
/// # Confidence
/// high - the `r3` flag is set to `1` after the call and tested once after the
/// loop; both `sth` immediates (`0x600`, `0x30`) are literal.
pub unsafe fn fn_80706440(this: usize) {
    let mut any = false;
    let mut entry = this + 0x438;
    for _ in 0..12 {
        if platform::read_u32(entry) != 0 {
            // observed: `0x80706850` has no Rust body yet; reached by address.
            abi_call1!(crate::platform::rel(0x8070_6850), entry);
            any = true;
        }
        entry += 0xC;
    }
    if any {
        platform::write_u16(this + 0x3FC, 0x600);
        platform::write_u16(this + 0x400, 0);
    } else {
        platform::write_u16(this + 0x400, 0x30);
    }
}

/// Rebuilds the `+0x03F0` model transform from the actor position and rotation.
///
/// # Original
/// - Ghidra: `FUN_80706110` at `0x8070_6110` (220 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706110_FUN_80706110.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model holder `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x7C` matrix, the three rotation components and the model
/// holder transform at `+0x3F0`.
///
/// # Safety
/// `this` must be live and the holder at `+0x3F0` initialised.
///
/// # Confidence
/// high - byte-for-byte the same shape as the already translated `fn_806b1970`
/// minus its snapshot call, with the holder at `+0x3F0`.
pub unsafe fn fn_80706110(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + 0x3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x3F0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x3F0, 0);
}

/// Snaps two objects' x separation when the second is a state-1/2 tile.
///
/// # Original
/// - Ghidra: `FUN_80706280` at `0x8070_6280` (224 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80706280_FUN_80706280.c`
///
/// # Arguments
/// * `this` - owner whose `+4` word points at the first state object.
/// * `other` - visitor whose `+4` word points at the second state object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`fn_80706410`] on the first object, which releases a table slot.
///
/// # Safety
/// Both `+4` words must resolve to live objects with the `+0x38C` state byte
/// and the `+0xAC`/`+0xB0`/`+0x404`/`+0x408` fields.
///
/// # Confidence
/// high - the state window `(byte)(v - 1) < 2`, the `0.5`/`0.2` constants and
/// both folded compare windows are literal; the `cror 2,0,2`/`cror 2,1,2`
/// pairs make the two tests `<=` and `>=`.
pub unsafe fn fn_80706280(this: usize, other: usize) {
    let first = platform::read_u32(this + 4) as usize;
    let second = platform::read_u32(other + 4) as usize;

    if platform::read_u8(second + 0x38C).wrapping_sub(1) < 2
        && (platform::read_f32(second + 0xAC) - platform::read_f32(first + 0xAC)).abs()
            <= platform::read_f32(crate::platform::rel(0x807C_C6BC)) * platform::read_f32(first + 0x404)
        && platform::read_f32(first + 0xB0)
            + platform::read_f32(crate::platform::rel(0x807C_C6E4)) * platform::read_f32(first + 0x408)
            <= platform::read_f32(second + 0xB0)
    {
        if fn_80706360(first, second) != 0 {
            // observed: `mr r4,r31` (the second actor) before the call.
            fn_80706410(first, second);
        }
    }
}
