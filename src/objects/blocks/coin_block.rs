//! `daEnObjCoinBlock_c`: 22 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::layouts::{ActUnkRailSerchId, ActUnkWatermoveSerchId, DaEnObjCoinBlockC};
use crate::ui::hud::*;
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DaEnObjCoinBlock};
use crate::game::layouts::{DaEnObjCoinBlockCandidate, DaEnObjCoinBlockRecord, DaPlBase};


// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Bumps the counter at `+0x3E4` of the pool record whose `+0x3D0` matches the
/// actor's `+0x724`.
///
/// Two pool walks run in sequence: the first over pool `0x250`, the second over
/// pool `0x251`. Each walk restarts from `0` and feeds the previous record
/// pointer back into `0x80162D50` as its cursor (`r4`); a walk stops as soon as
/// `0x80162D50` returns null, and a matching record ends the whole body after
/// its counter is incremented.
///
/// # Original
/// - Ghidra: `FUN_80036930` at `0x8003_6930` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036930_FUN_80036930.c`
/// - observed: the entry `b 0x8003696C` jumps straight into the first cursor
///   load; the two walks are unrolled copies of the same eight instructions,
///   differing only in the `li r3,0x250` / `li r3,0x251` pool id.
///
/// # Arguments
/// - `this`: actor whose `+0x724` key is matched against each record's `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `+0x3E4 += 1` store in the matching pool record.
///
/// # Safety
/// `0x80162D50` must expose live `0x250`/`0x251` pools whose records are
/// readable at `+0x3D0`/`+0x3E4`, and `this + 0x724` must be readable.
///
/// # Confidence
/// high - the two walks, the cursor hand-off and the single store are literal.
pub unsafe fn nice_search(this: usize) {
    let mut previous = 0u32;
    loop {
        let record = platform::call2(FN_80162D50, 0x250, previous) as usize;
        previous = record as u32;
        if record == 0 {
            break;
        }
        if DaEnObjCoinBlock::at(this).unk_724() == DaEnObjCoinBlockRecord::at(record).unk_3d0() {
            let count = DaEnObjCoinBlockRecord::at(record).unk_3e4().wrapping_add(1);
            DaEnObjCoinBlockRecord::at(record).set_unk_3e4(count);
            return;
        }
    }

    let mut previous = 0u32;
    loop {
        let record = platform::call2(FN_80162D50, 0x251, previous) as usize;
        previous = record as u32;
        if record == 0 {
            return;
        }
        if DaEnObjCoinBlock::at(this).unk_724() == DaEnObjCoinBlockRecord::at(record).unk_3d0() {
            let count = DaEnObjCoinBlockRecord::at(record).unk_3e4().wrapping_add(1);
            DaEnObjCoinBlockRecord::at(record).set_unk_3e4(count);
            return;
        }
    }
}

/// Publishes the actor position pair at `+0x6E8`/`+0x6EC` to one of two
/// consumers, selected by `+0x710`.
///
/// When `+0x710 == 1` the pair is forwarded as a `vec3` (the third component is
/// whatever already sits at `+0x6F0`, which this body does not touch) to
/// `0x800D0470`, together with the manager `*(r13 - 0x56B8)`, the active player
/// byte `*(SDA_BASE - 0x54B8) + 0x120E`, the kind `3` and an unused `2`.
///
/// Otherwise the two floats are converted with `fctiwz`, the second one negated
/// first, both truncated to 16 bits, and handed to the 16-bit cell hook
/// `0x800777B0` with the selector byte `+0x38F`. When `+0x718` is `8` the
/// counters of [`nice_search`] are then updated.
///
/// # Original
/// - Ghidra: `FUN_800369d0` at `0x8003_69D0` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800369d0_FUN_800369d0.c`
/// - observed: `lfs r1,0x6E8` / `lfs r0,0x6EC` / `fneg f0,f0` / two `fctiwz`
///   into the `0x8`/`0x10` stack slots; the two `lwz` results are masked with
///   `rlwinm ...,0,16,31`. The export prints `unaff_r13` because the two
///   manager loads use `r13` but no other register names it.
///
/// # Arguments
/// - `this`: actor with the position pair at `+0x6E8`, the mode at `+0x710`,
///   the state byte at `+0x718` and the selector at `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either one `0x800D0470` state write or one `0x800777B0` cell dispatch, and
/// on the second path the [`nice_search`] counter update.
///
/// # Safety
/// `this + 0x6E8..+0x6F0` must be readable as `f32`; the two managers must be
/// initialised.
///
/// # Confidence
/// high - both paths and the `fctiwz`/mask sequence are literal; only the
/// "publish the position" reading of the pair is inferred.
pub unsafe fn get_info_save(this: usize) {
    if DaEnObjCoinBlock::at(this).mode() == 1 {
        platform::call5(
            FN_800D0470_B,
            platform::read_u32(G_SDA_56B8_B),
            p32(this + DaEnObjCoinBlock::OFFSET_PUBLISH_POS),
            platform::read_u8(platform::read_u32(G_SDA_54B8) as usize + 0x120E) as u32,
            3,
            2,
        );
    } else {
        let x = (DaEnObjCoinBlock::at(this).publish_pos().x() as i32 as u32) & 0xFFFF;
        let y = ((-DaEnObjCoinBlock::at(this).publish_pos().y()) as i32 as u32) & 0xFFFF;
        platform::call4(
            FN_800777B0_B,
            platform::read_u32(SDA_BASE - 0x58B0),
            x,
            y,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
        );
        if DaEnObjCoinBlock::at(this).unk_718() == 8 {
            crate::platform::in_frame(0x8003_6930, || nice_search(this));
        }
    }
}

/// Reports whether the actor is still "held", retiring or re-arming itself.
///
/// Bit 0 of `+0x60C` selects the branch. While it is clear, the `+0x534` node
/// is passed to `0x8007F900`, which is the *insert* body, so
/// the body actually re-links (and therefore re-arms) the node; when the bit is
/// set, the scene is simply marked active through `0x80162510` and the node is
/// left alone. The return value is the inverted bit: `0` when the node was
/// re-linked, `1` when the scene was activated.
///
/// # Original
/// - Ghidra: `FUN_80036a70` at `0x8003_6A70` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036a70_FUN_80036a70.c`
/// - observed: `lwz r0,0x60C` / `rlwinm r0,r0,0,31,31` / `beq` to the
///   `addi r3,r3,0x534` + `bl 0x8007F900` arm; the other arm is a bare
///   `bl 0x80162510` with `r3` still holding `this`.
///
/// # Arguments
/// - `this`: actor with the flag word at `+0x60C` and the list node at `+0x534`.
///
/// # Returns
/// `1` when bit 0 was set (scene activated), `0` otherwise (node re-linked).
///
/// # Side effects
/// Either one linked-list relink of `+0x534` or one `0x80162510` activation.
///
/// # Safety
/// `+0x534` must be a live list node and `this` a live scene.
///
/// # Confidence
/// medium - the branch, the operands and the inverted return are literal, but
/// the export names the callee's role from `0x8007F900`'s insert body while the
/// body reads like a retire/re-arm pair; the "held" reading is inferred.
pub unsafe fn coin_collision_check(this: usize) -> u32 {
    if DaEnObjCoinBlock::at(this).flags() & 1 == 0 {
        platform::call1(FN_8007F900_B, p32(this + 0x534));
        0
    } else {
        platform::call1(FN_80162510, p32(this));
        1
    }
}

/// Runs the "carried" action of the actor when its `0x80353970` query is armed
/// and `0x800212C0` reports a live mode.
///
/// The gate is a two-level virtual query: slot `+0x28` of the object behind
/// `this + 0x394` yields the query object, and slot `+0x14` of *that* object is
/// called with `&0x80353970`. A non-zero answer enters the body, which then
/// reads the digit mode from `obj_bg_hit_check(this)`:
///
/// * mode `3` always commits.
/// * any other non-zero mode commits when the record returned by
///   `0x8005F900(+0x694)` has `+0x1090` (as a signed byte) equal to `1`, `2`,
///   `4`, `5` or `6`.
/// * mode `0` leaves the two `+0x68A`/`+0x689` bytes untouched.
///
/// Committing builds a 16-byte stack record - `x = (+0xAC - 8.0) + +0x624`,
/// `y = (8.0 + +0xB0) + +0x628`, the `+0x68D` mode byte, two constant `1`
/// bytes, the palette byte (`+0x694`, or `0xFF` while `+0x64C` is set and
/// `(i8)+0x674 == -1`), and a zero `u16` - dispatches it through
/// `0x80087F40`, republishes the position with [`get_info_save`], re-links
/// `+0x534` and arms the actor with `0x80064D10(this, 1)`.
///
/// The two non-committing arms are state requests: mode `1` asks virtual slot
/// `+0xD4` for `0x80352AF4` and writes `+0x68A = 2`, `+0x689 = 0`; every other
/// mode asks for `0x80352B34` and writes `+0x68A = 1`, `+0x689 = 1`.
///
/// # Original
/// - Ghidra: `FUN_80036ab0` at `0x8003_6AB0` (480 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036ab0_FUN_80036ab0.c`
/// - observed: the `subf`/`or`/`srwi 31` triple after the slot `+0x14` call is
///   the usual "non-zero" test, and `addi r0,r3,-4` / `rlwinm r0,r0,0,24,31` /
///   `cmpli r0,2` / `bc 12,1` is the `(v - 4) & 0xFF <= 2` window. The export
///   prints `unaff_r2` for the `8.0` loads (`SDA2_BASE - 0x7AF8`) and
///   `unaff_r13` for the `0x80087F40` manager (`SDA_BASE - 0x5868`).
///
/// # Arguments
/// - `this`: actor with the query at `+0x394`, the digit at `+0x694`, the mode
///   bytes at `+0x68A`/`+0x68D`/`+0x689`, the offset pair at `+0x624`/`+0x628`
///   and the position at `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two virtual calls, one `0x80087F40` dispatch, one effect node relink
/// and one `0x80064D10` activation; on the other arms two byte stores plus one
/// virtual call.
///
/// # Safety
/// `this` must be the live actor with readable `+0x394`/`+0x60` vtables; the
/// stack record is only read by `0x80087F40` during the call.
///
/// # Confidence
/// high - the gate, the mode window, the record layout and every operand are
/// literal; the meaning of the modes and of the palette byte is unknown.
pub unsafe fn block_collision_check(this: usize) {
    let query = platform::call1(
        vtable_method(this + DActorMultiState::OFFSET_STATE_MGR, 0, 0x28),
        p32(this + DActorMultiState::OFFSET_STATE_MGR),
    ) as usize;
    let armed = platform::call2(
        vtable_method(query, 0, 0x14),
        p32(query),
        p32(DAT_80353970_B),
    );
    if armed == 0 {
        return;
    }

    let mode = obj_bg_hit_check(this) & 0xFF;
    if mode == 0 {
        return;
    }

    let record = platform::call1(
        FN_8005F900,
        DaEnObjCoinBlock::at(this).palette() as i32 as u32,
    ) as usize;
    let mut commit = mode == 3;
    if !commit {
        let variant = DaPlBase::at(record).powerup() as i8 as i32;
        let window = (variant.wrapping_sub(4) as u32) & 0xFF;
        if variant == 1 || variant == 2 || window <= 2 {
            commit = true;
        }
    }

    if commit {
        let mut record_bytes = crate::platform::GuestLocal::new([0u8; 16]);
        let base = record_bytes.as_mut_ptr() as usize;
        let eight = platform::read_f32(F32_SDA2_7AF8_B);
        platform::write_f32(
            base,
            (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - eight) + DaEnObjCoinBlock::at(this).offset_x(),
        );
        platform::write_f32(
            base + 4,
            (eight + crate::game::layouts::DBaseActor::at(this as usize).pos().y()) + DaEnObjCoinBlock::at(this).offset_y(),
        );
        platform::write_u8(base + 8, DaEnObjCoinBlock::at(this).unk_68d());
        platform::write_u8(base + 9, 1);
        platform::write_u8(base + 10, 1);
        let palette = if DaEnObjCoinBlock::at(this).unk_64c() == 0
            || DaEnObjCoinBlock::at(this).unk_674() != -1
        {
            DaEnObjCoinBlock::at(this).palette() as u8
        } else {
            0xFF
        };
        platform::write_u8(base + 11, palette);
        platform::write_u16(base + 12, 0);

        platform::call2(
            FN_80087F40_B,
            platform::read_u32(W203_PLAYER_STATE),
            p32(base),
        );
        crate::platform::in_frame(0x8003_69D0, || get_info_save(this));
        platform::call1(FN_8007F950_B, p32(this + 0x534));
        platform::call2(FN_80064D10_B, p32(this), 1);
    } else if mode == 1 {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80352AF4_B),
        );
        DaEnObjCoinBlock::at(this).set_unk_68a(2);
        DaEnObjCoinBlock::at(this).set_unk_689(0);
    } else {
        platform::call2(
            vtable_method(this, 0x60, 0xD4),
            p32(this),
            p32(DAT_80352B34_B),
        );
        DaEnObjCoinBlock::at(this).set_unk_68a(1);
        DaEnObjCoinBlock::at(this).set_unk_689(1);
    }
}

/// Registers the `+0x534` transform with a constant descriptor and two trailing
/// zero operands, then resets the two animation cursors.
///
/// The descriptor depends only on `+0x710`: `0x803539BC` when it is `1`,
/// else `0x803539A0`. The two byte arguments are copied verbatim into `+0x611`
/// and `+0x612` (they are stored with `stb`, so only the low byte is kept), and
/// the cursors become `+0x600 = 5`, `+0x604 = 0`.
///
/// # Original
/// - Ghidra: `FUN_80036c90` at `0x8003_6C90` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036c90_FUN_80036c90.c`
/// - observed: both arms are the six-operand `0x8007FB10(holder, this, desc, 1,
///   0, 0)` call; `stb r30,0x611` / `stb r31,0x612` prove that `r4`/`r5` are
///   byte-valued even though Ghidra types the first one `undefined4`.
///
/// # Arguments
/// - `this`: actor with the layout holder at `+0x534`.
/// - `param_2`: value stored at `+0x611` (only the low byte matters).
/// - `param_3`: value stored at `+0x612` (only the low byte matters).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8007FB10` registration and four field stores.
///
/// # Safety
/// `this + 0x534` must be a live holder that `0x8007FB10` accepts.
///
/// # Confidence
/// high - two literal arms, four stores, byte semantics proven by `stb`.
pub unsafe fn coin_objbg_set(this: usize, param_2: u32, param_3: u32) {
    let descriptor = if DaEnObjCoinBlock::at(this).mode() == 1 {
        DAT_803539BC_B
    } else {
        DAT_803539A0_B
    };
    platform::call6(
        FN_8007FB10_B,
        p32(this + 0x534),
        p32(this),
        p32(descriptor),
        1,
        0,
        0,
    );
    DaEnObjCoinBlock::at(this).set_unk_611(param_2 as u8);
    DaEnObjCoinBlock::at(this).set_unk_612(param_3 as u8);
    DaEnObjCoinBlock::at(this).set_unk_600(5);
    DaEnObjCoinBlock::at(this).set_unk_604(0);
}

/// Registers the `+0x534` transform with the `+0x6C0` float quad, the
/// `+0x6D0..+0x6D8` callback triple and the `+0x6DC` vector, then sets the two
/// animation cursors to `0`/`0xE0`.
///
/// The `+0x6DC..+0x6E4` triple is always `1.0`. The `+0x6C0` quad is
/// `{-8.0, 16.0, 8.0, 0.0}` when `+0x710 == 1` and `{16.0, 8.0, 8.0, -7.0}`
/// otherwise. The three callbacks are `0x80020BF0`, `0x80020E70` and
/// `0x800210F0`.
///
/// # Original
/// - Ghidra: `FUN_80036d40` at `0x8003_6D40` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036d40_FUN_80036d40.c`
/// - observed: four `lfs` pairs from `r2 - 0x7AF4`/`0x7AF0`/`0x7AEC`/`0x7AE8`/
///   `0x7AE4` (values `1.0`, `-8.0`, `16.0`, `8.0`, `0.0`, `-7.0`), three
///   `lis`/`addi` callback builds, then one six-operand `bl 0x8007FB10` with
///   `r6 = r8 & 0xFF` (`rlwinm r6,r8,0,24,31`). The export prints `unaff_r2`
///   for every float.
///
/// # Arguments
/// - `this`: actor with the transform holder at `+0x534` and the mode at
///   `+0x710`.
/// - `param_2`: value forwarded as the `r6` operand (`& 0xFF`).
/// - `param_3`: value forwarded as the `r7` operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven `f32` stores, three callback installs, one `0x8007FB10` registration
/// and two cursor stores.
///
/// # Safety
/// `this + 0x534` must be a live holder and `this + 0x6C0` writable.
///
/// # Confidence
/// high - every float, store and operand is literal; only the roles of the
/// callbacks are unknown.
pub unsafe fn block_objbg_set(this: usize, param_2: u32, param_3: u32) {
    let one = platform::read_f32(F32_SDA2_7AF4_B);
    DaEnObjCoinBlock::at(this).extra_vec().set_x(one);
    DaEnObjCoinBlock::at(this).extra_vec().set_y(one);
    DaEnObjCoinBlock::at(this).extra_vec().set_z(one);

    if DaEnObjCoinBlock::at(this).mode() == 1 {
        DaEnObjCoinBlock::at(this).set_transform_quad(platform::read_f32(F32_SDA2_7AF0_B));
        DaEnObjCoinBlock::at(this).set_unk_6c4(platform::read_f32(F32_SDA2_7AEC_B));
        DaEnObjCoinBlock::at(this).set_unk_6c8(platform::read_f32(F32_SDA2_7AF8_B));
        DaEnObjCoinBlock::at(this).set_unk_6cc(platform::read_f32(F32_SDA2_7AE8_B));
    } else {
        DaEnObjCoinBlock::at(this).set_transform_quad(platform::read_f32(F32_SDA2_7AEC_B));
        DaEnObjCoinBlock::at(this).set_unk_6c4(platform::read_f32(F32_SDA2_7AF8_B));
        DaEnObjCoinBlock::at(this).set_unk_6c8(platform::read_f32(F32_SDA2_7AF8_B));
        DaEnObjCoinBlock::at(this).set_unk_6cc(platform::read_f32(F32_SDA2_7AE4_B));
    }

    DaEnObjCoinBlock::at(this).set_unk_6d0(p32(FN_80020BF0_B));
    DaEnObjCoinBlock::at(this).set_unk_6d4(p32(FN_80020E70_B));
    DaEnObjCoinBlock::at(this).set_unk_6d8(p32(FN_800210F0_B));

    platform::call6(
        FN_8007FB10_B,
        p32(this + 0x534),
        p32(this),
        p32(this + DaEnObjCoinBlock::OFFSET_TRANSFORM_QUAD),
        param_2 & 0xFF,
        param_3,
        p32(this + DaEnObjCoinBlock::OFFSET_EXTRA_VEC),
    );

    DaEnObjCoinBlock::at(this).set_unk_600(0);
    DaEnObjCoinBlock::at(this).set_unk_604(0xE0);
}

/// Toggles between the two transform registrations while the `0x800D87B0`
/// probe follows a gate.
///
/// The `+0x714` latch selects the direction: with the latch clear, a non-zero
/// probe arms the `0x80353970` branch (or `0x80353930` when `+0x710 != 1`) and
/// sets the latch; with the latch set, a zero probe runs the opposite branch
/// and clears it. Every branch ends with one virtual `+0xD4` call on the
/// `+0x60` vtable carrying the *other* descriptor, and with a `+0x690`/
/// `+0x38F` argument pair forwarded to [`coin_objbg_set`] or [`block_objbg_set`].
///
/// # Original
/// - Ghidra: `FUN_80036e20` at `0x8003_6E20` (564 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036e20_FUN_80036e20.c`
/// - observed: `lwz r3,0xffffa980(r13)` (`SDA_BASE - 0x5680`) feeds
///   `bl 0x800D87B0`; the four arms are two mirrored query/commit pairs, each
///   with `stw r0,0x714` before the registration call. The export prints
///   `unaff_r13`.
///
/// # Arguments
/// - `this`: actor with the latch at `+0x714`, the mode at `+0x710`, the query
///   at `+0x394` and the registration arguments at `+0x690`/`+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One probe, at most one virtual query and one virtual `+0xD4` call, one
/// latch store, one registration through [`coin_objbg_set`]/[`block_objbg_set`].
///
/// # Safety
/// `this` must expose both vtables and a live `+0x690` value.
///
/// # Confidence
/// high - the four arms and their operand tables are literal; the state names
/// behind the two descriptors are unknown.
pub unsafe fn swich_on_check(this: usize) {
    let probe = platform::call2(FN_800D87B0_B, platform::read_u32(G_SDA_5680_B), 0);

    if DaEnObjCoinBlock::at(this).latch() == 0 {
        if probe == 0 {
            return;
        }
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let query = platform::call1(
                vtable_method(this + DActorMultiState::OFFSET_STATE_MGR, 0, 0x28),
                p32(this + DActorMultiState::OFFSET_STATE_MGR),
            ) as usize;
            if platform::call2(vtable_method(query, 0, 0x14), p32(query), p32(DAT_80353970_B))
                == 0
            {
                return;
            }
            DaEnObjCoinBlock::at(this).set_latch(1);
            crate::platform::in_frame(0x8003_6C90, || coin_objbg_set(
                this,
                DaEnObjCoinBlock::at(this).unk_690(),
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
            ));
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353930_B),
            );
        } else {
            let query = platform::call1(
                vtable_method(this + DActorMultiState::OFFSET_STATE_MGR, 0, 0x28),
                p32(this + DActorMultiState::OFFSET_STATE_MGR),
            ) as usize;
            if platform::call2(vtable_method(query, 0, 0x14), p32(query), p32(DAT_80353930_B))
                == 0
            {
                return;
            }
            DaEnObjCoinBlock::at(this).set_latch(1);
            crate::platform::in_frame(0x8003_6D40, || block_objbg_set(
                this,
                DaEnObjCoinBlock::at(this).unk_690(),
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
            ));
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353970_B),
            );
        }
    } else if probe == 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let query = platform::call1(
                vtable_method(this + DActorMultiState::OFFSET_STATE_MGR, 0, 0x28),
                p32(this + DActorMultiState::OFFSET_STATE_MGR),
            ) as usize;
            if platform::call2(vtable_method(query, 0, 0x14), p32(query), p32(DAT_80353930_B))
                == 0
            {
                return;
            }
            DaEnObjCoinBlock::at(this).set_latch(0);
            crate::platform::in_frame(0x8003_6D40, || block_objbg_set(
                this,
                DaEnObjCoinBlock::at(this).unk_690(),
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
            ));
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353970_B),
            );
        } else {
            let query = platform::call1(
                vtable_method(this + DActorMultiState::OFFSET_STATE_MGR, 0, 0x28),
                p32(this + DActorMultiState::OFFSET_STATE_MGR),
            ) as usize;
            if platform::call2(vtable_method(query, 0, 0x14), p32(query), p32(DAT_80353970_B))
                == 0
            {
                return;
            }
            DaEnObjCoinBlock::at(this).set_latch(0);
            crate::platform::in_frame(0x8003_6C90, || coin_objbg_set(
                this,
                DaEnObjCoinBlock::at(this).unk_690(),
                crate::game::layouts::DActor::at(this as usize).layer() as u32,
            ));
            platform::call2(
                vtable_method(this, 0x60, 0xD4),
                p32(this),
                p32(DAT_80353930_B),
            );
        }
    }
}

/// Resolves the `0x1E9` pool record whose bits `4..7` of `+0x04` equal `+0x71C` and
/// copies its `+0x3EC..+0x3F4` triple, relative to the actor's own
/// `+0x6F4..+0x6FC` triple, into `+0x700..+0x708`.
///
/// The walk starts at cursor `0` and feeds each record back into `0x80162D50`
/// until the id matches; hitting a null record returns `0` without writing
/// anything. On a match `+0x6BC` receives the record's first word and the three
/// differences are stored as `this - record`.
///
/// # Original
/// - Ghidra: `FUN_80037060` at `0x8003_7060` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80037060_FUN_80037060.c`
/// - observed: `lwz r0,0x4(r3)` + `rlwinm r0,r0,28,28,31` is
///   `(*+0x04 >> 4) & 0xF`; the three `lfs`/`fsubs` pairs are
///   `0x6F4 - 0x3EC`, `0x6F8 - 0x3F0`, `0x6FC - 0x3F4`.
///
/// # Arguments
/// - `this`: actor with the selector at `+0x71C`, the source triple at
///   `+0x6F4` and the destination at `+0x700`.
///
/// # Returns
/// `1` on a match, `0` when the pool is exhausted.
///
/// # Side effects
/// One `+0x6BC` word and three `f32` stores on a match only.
///
/// # Safety
/// The `0x1E9` pool records must be readable at `+0x04` and `+0x3EC..+0x3F4`.
///
/// # Confidence
/// high - the cursor walk, the bit field and the three subtractions are literal.
pub unsafe fn rail_serch_id(this: usize) -> u32 {
    let mut previous = 0u32;
    let record;
    loop {
        let candidate = platform::call2(FN_80162D50, 0x1E9, previous) as usize;
        previous = candidate as u32;
        if candidate == 0 {
            return 0;
        }
        if DaEnObjCoinBlock::at(this).record_id() == (DaEnObjCoinBlockCandidate::at(candidate).unk_4() >> 4) & 0xF {
            record = candidate;
            break;
        }
    }

    platform::write_u32(this + DaEnObjCoinBlock::OFFSET_RECORD_HANDLE, DaEnObjCoinBlockRecord::at(record as usize).unk_0());
    let x = DaEnObjCoinBlockRecord::at(record as usize).unk_3ec();
    let y = DaEnObjCoinBlockRecord::at(record as usize).unk_3f0();
    let z = DaEnObjCoinBlockRecord::at(record as usize).unk_3f4();
    platform::write_f32(this + DaEnObjCoinBlock::OFFSET_RECORD_OFFSET, DaEnObjCoinBlock::at(this).anchor_pos().x() - x);
    ActUnkRailSerchId::at(this).set_unk_704(DaEnObjCoinBlock::at(this).anchor_pos().y() - y);
    ActUnkRailSerchId::at(this).set_unk_708(DaEnObjCoinBlock::at(this).anchor_pos().z() - z);
    1
}

/// Resolves the `0x1C0` pool record selected by the top byte of its `+0x04`
/// word and copies three fields of it into the actor.
///
/// The id test is `+0x71C == (*@+0x04 >> 24) & 0xFF`. On a match `+0x6BC`
/// receives the record's first word, `+0x70C` its `+0x524` `f32`, and `+0x720`
/// its `+0x5A1` byte (zero-extended into the word). A null record returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80037110` at `0x8003_7110` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80037110_FUN_80037110.c`
/// - observed: `rlwinm r0,r0,8,24,31` is the `>> 24` byte extract; the three
///   destinations are `stw 0x6BC`, `lfs 0x524` -> `0x70C`, `lbz 0x5A1` ->
///   `0x720`.
///
/// # Arguments
/// - `this`: actor with the id at `+0x71C` and the three destination fields.
///
/// # Returns
/// `1` on a match, `0` when the pool is exhausted.
///
/// # Side effects
/// Three stores on a match only.
///
/// # Safety
/// The `0x1C0` pool records must be readable at `+0x04`, `+0x524` and `+0x5A1`.
///
/// # Confidence
/// high - the walk and all three loads/stores are literal.
pub unsafe fn objpol_serch_id(this: usize) -> u32 {
    let mut previous = 0u32;
    let record;
    loop {
        let candidate = platform::call2(FN_80162D50, 0x1C0, previous) as usize;
        previous = candidate as u32;
        if candidate == 0 {
            return 0;
        }
        if DaEnObjCoinBlock::at(this).record_id() == DaEnObjCoinBlockCandidate::at(candidate).unk_4() >> 24 {
            record = candidate;
            break;
        }
    }

    platform::write_u32(this + DaEnObjCoinBlock::OFFSET_RECORD_HANDLE, DaEnObjCoinBlockRecord::at(record as usize).unk_0());
    platform::write_f32(this + DaEnObjCoinBlock::OFFSET_UNK_70C, DaEnObjCoinBlockRecord::at(record as usize).unk_524());
    platform::write_u32(this + DaEnObjCoinBlock::OFFSET_UNK_720, DaEnObjCoinBlockRecord::at(record as usize).unk_5a1() as u32);
    1
}

/// Resolves the `0x25E` pool record whose `+0x4AC` word equals `+0x71C` and
/// copies that record's `+0x470..+0x478` triple into `+0x700..+0x708`.
///
/// Unlike the two other resolvers, the selector is matched against a full word
/// at `+0x4AC` (`299 * 4`) rather than an extracted byte. `+0x6BC` receives the
/// record's first word; a null record returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80037190` at `0x8003_7190` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80037190_FUN_80037190.c`
/// - observed: `lwz r0,0x4AC(r3)` / `cmpl` against `+0x71C`; three
///   `lfs`/`stfs` pairs at `0x470`, `0x474`, `0x478`.
///
/// # Arguments
/// - `this`: actor with the id at `+0x71C` and the destination triple at
///   `+0x700`.
///
/// # Returns
/// `1` on a match, `0` when the pool is exhausted.
///
/// # Side effects
/// One word and three `f32` stores on a match only.
///
/// # Safety
/// The `0x25E` pool records must be readable at `+0x4AC` and
/// `+0x470..+0x478`.
///
/// # Confidence
/// high - the walk and the four loads are literal.
pub unsafe fn watermove_serch_id(this: usize) -> u32 {
    let mut previous = 0u32;
    let record;
    loop {
        let candidate = platform::call2(FN_80162D50, 0x25E, previous) as usize;
        previous = candidate as u32;
        if candidate == 0 {
            return 0;
        }
        if DaEnObjCoinBlock::at(this).record_id() == DaEnObjCoinBlockCandidate::at(candidate).unk_4ac() {
            record = candidate;
            break;
        }
    }

    platform::write_u32(this + DaEnObjCoinBlock::OFFSET_RECORD_HANDLE, DaEnObjCoinBlockRecord::at(record as usize).unk_0());
    platform::write_f32(this + DaEnObjCoinBlock::OFFSET_RECORD_OFFSET, DaEnObjCoinBlockRecord::at(record as usize).unk_470());
    ActUnkWatermoveSerchId::at(this).set_unk_704(DaEnObjCoinBlockRecord::at(record as usize).unk_474());
    ActUnkWatermoveSerchId::at(this).set_unk_708(DaEnObjCoinBlockRecord::at(record as usize).unk_478());
    1
}

/// Resolves the `0x1F7` list record selected by `+0x71C` and copies its
/// handle and three floats into this actor.
///
/// # Original
/// - Ghidra: `FUN_80037220` at `0x80037220` (132 bytes)
/// - Symbol: `daEnObjCoinBlock_c::spinlift_serchID( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037220_FUN_80037220.c`
///
/// # Arguments
/// - `this`: coin-block actor; reads `+0x71C`, writes `+0x6BC` and
///   `+0x700..+0x708`.
///
/// # Returns
/// `1` when a record matched, `0` when the `0x1F7` walk is exhausted.
///
/// # Side effects
/// One `0x80162D50` probe per candidate; on a hit four words of `this` are
/// written.
///
/// # Safety
/// Each returned record must be a live `0x1F7` record readable at `+0x6F8`
/// and `+0x62C..+0x634`.
///
/// # Confidence
/// high - the loop is `li r3,0x1f7` / `bl 0x80162d50` / `cmpi` /
/// `lwz r4,0x71c(r31)` / `lwz r0,0x6f8(r3)` / `cmpl` / three `lfs`+`stfs`
/// pairs; the `li r3,1` and `li r3,0` returns are literal.
///
/// # Note
/// Ghidra renders the three `stfs`/`lfs` pairs as `undefined4` copies; the
/// shipped instructions are single-precision, so the body uses `f32`. The
/// record word copied to `+0x6BC` is a plain handle (`lwz`/`stw`).
pub unsafe fn spinlift_serch_id(this: usize) -> u32 {
    let mut previous = 0usize;
    loop {
        let record = platform::call2(FN_80162D50, 0x1F7, previous as u32) as usize;
        if record != 0
            && DaEnObjCoinBlock::at(this).record_id() == DaEnObjCoinBlockRecord::at(record).unk_6f8()
        {
            DaEnObjCoinBlock::at(this).set_record_handle(FBase::at(record).id());
            write_f32(this + DaEnObjCoinBlock::OFFSET_RECORD_OFFSET, DaEnObjCoinBlockRecord::at(record).unk_62c());
            DaEnObjCoinBlockC::at(this).set_unk_704(DaEnObjCoinBlockRecord::at(record).unk_630());
            DaEnObjCoinBlockC::at(this).set_unk_708(DaEnObjCoinBlockRecord::at(record).unk_634());
            return 1;
        }
        if record == 0 {
            return 0;
        }
        previous = record;
    }
}

/// Resolves the `0x1F8` list record selected by `+0x71C` and copies its
/// handle and three floats into this actor.
///
/// # Original
/// - Ghidra: `FUN_800372b0` at `0x800372B0` (132 bytes)
/// - Symbol: `daEnObjCoinBlock_c::spinlift_child_serchID( void )`
/// - Evidence: `work/ghidra/main-gb/export/800372b0_FUN_800372b0.c`
///
/// # Arguments
/// - `this`: coin-block actor; reads `+0x71C`, writes `+0x6BC` and
///   `+0x700..+0x708`.
///
/// # Returns
/// `1` when a record matched, `0` when the `0x1F8` walk is exhausted.
///
/// # Side effects
/// One `0x80162D50` probe per candidate; on a hit four words of `this` are
/// written.
///
/// # Safety
/// Each returned record must be a live `0x1F8` record readable at `+0x6FC`
/// and `+0x62C..+0x634`.
///
/// # Confidence
/// high - byte-identical to [`spinlift_serch_id`] except `li r3,504` (`0x1F8`) and
/// `lwz r0,0x6fc(r3)`; both were taken from the raw stream.
pub unsafe fn spinlift_child_serch_id(this: usize) -> u32 {
    let mut previous = 0usize;
    loop {
        let record = platform::call2(FN_80162D50, 0x1F8, previous as u32) as usize;
        if record != 0
            && DaEnObjCoinBlock::at(this).record_id() == DaEnObjCoinBlockRecord::at(record).unk_6fc()
        {
            DaEnObjCoinBlock::at(this).set_record_handle(FBase::at(record).id());
            write_f32(this + DaEnObjCoinBlock::OFFSET_RECORD_OFFSET, DaEnObjCoinBlockRecord::at(record).unk_62c());
            DaEnObjCoinBlockC::at(this).set_unk_704(DaEnObjCoinBlockRecord::at(record).unk_630());
            DaEnObjCoinBlockC::at(this).set_unk_708(DaEnObjCoinBlockRecord::at(record).unk_634());
            return 1;
        }
        if record == 0 {
            return 0;
        }
        previous = record;
    }
}

/// Probes `0x80037060` and, on success, dispatches the wait state selected by
/// the `+0x710` mode word.
///
/// # Original
/// - Ghidra: `FUN_80037360` at `0x80037360` (124 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_SerchRailID( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037360_FUN_80037360.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x60` owner vtable, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a non-zero probe, one virtual call through slot `+0xD4` of the owner at
/// `+0x60` with this actor and the selected state descriptor.
///
/// # Safety
/// A non-zero probe requires the owner vtable at `+0x60` to be live, and the
/// selected descriptor (`0x80353970` / `0x80353930`) to be initialised (see
/// [`sinit_d_a_en_obj_coinblock_cpp`]).
///
/// # Confidence
/// high - `bl 0x80037060` / `cmpi` / `lwz r0,0x710(r31)` / `cmpi cr0,0,r0,1`
/// / `lwz r12,0x60(r31)` / `lwz r12,0xd4(r12)` / `bcctr` with the two
/// `addi r4,r4,14704` (`0x3970`) and `addi r4,r4,14640` (`0x3930`) operands.
///
/// # Note
/// Ghidra prints `FUN_80037060()` without operands; `r3` is still the
/// incoming `this` at the `bl`, so the probe is modelled with `this`.
pub unsafe fn execute_state_serch_rail_id_80037360(this: usize) {
    if platform::call1(FN_80037060_C, p32(this)) != 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(
                dispatch,
                p32(this),
                p32(STATE_COINBLOCK_BLOCK_WAIT_C),
            );
        } else {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(dispatch, p32(this), p32(STATE_COINBLOCK_COIN_WAIT_C));
        }
    }
}

/// Probes `0x80037110` and, on success, dispatches the wait state selected by
/// the `+0x710` mode word.
///
/// # Original
/// - Ghidra: `FUN_80037400` at `0x80037400` (124 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_SerchObjPolID( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037400_FUN_80037400.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x60` owner vtable, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a non-zero probe, one virtual call through slot `+0xD4` of the owner at
/// `+0x60`.
///
/// # Safety
/// As [`execute_state_serch_rail_id_80037360`].
///
/// # Confidence
/// high - identical to [`execute_state_serch_rail_id_80037360`] with `bl 0x80037110` as the only
/// changed instruction (`bl` displacement `4bfffced` -> `4bfffd11`).
pub unsafe fn execute_state_serch_obj_pol_id_80037400(this: usize) {
    if platform::call1(FN_80037110_C, p32(this)) != 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(
                dispatch,
                p32(this),
                p32(STATE_COINBLOCK_BLOCK_WAIT_C),
            );
        } else {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(dispatch, p32(this), p32(STATE_COINBLOCK_COIN_WAIT_C));
        }
    }
}

/// Probes `0x80037190` and, on success, dispatches the wait state selected by
/// the `+0x710` mode word.
///
/// # Original
/// - Ghidra: `FUN_800374a0` at `0x800374A0` (124 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_SerchWaterMoveID( void )`
/// - Evidence: `work/ghidra/main-gb/export/800374a0_FUN_800374a0.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x60` owner vtable, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a non-zero probe, one virtual call through slot `+0xD4` of the owner at
/// `+0x60`.
///
/// # Safety
/// As [`execute_state_serch_rail_id_80037360`].
///
/// # Confidence
/// high - identical to [`execute_state_serch_rail_id_80037360`] with `bl 0x80037190`.
pub unsafe fn execute_state_serch_water_move_id(this: usize) {
    if platform::call1(FN_80037190_C, p32(this)) != 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(
                dispatch,
                p32(this),
                p32(STATE_COINBLOCK_BLOCK_WAIT_C),
            );
        } else {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(dispatch, p32(this), p32(STATE_COINBLOCK_COIN_WAIT_C));
        }
    }
}

/// Probes [`spinlift_serch_id`] and, on success, dispatches the wait state selected
/// by the `+0x710` mode word.
///
/// # Original
/// - Ghidra: `FUN_80037540` at `0x80037540` (124 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_SerchSpinLiftID( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037540_FUN_80037540.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x60` owner vtable, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x1F7` list walk plus, on success, one virtual call through slot
/// `+0xD4` of the owner at `+0x60`.
///
/// # Safety
/// As [`execute_state_serch_rail_id_80037360`]; the probe also requires readable `0x1F7` records.
///
/// # Confidence
/// high - identical to [`execute_state_serch_rail_id_80037360`] with `bl 0x80037220`; `r3` still holds
/// `this` at that `bl`, so the probe receives it.
pub unsafe fn execute_state_serch_spin_lift_id(this: usize) {
    if crate::platform::in_frame(0x8003_7220, || spinlift_serch_id(this)) != 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(
                dispatch,
                p32(this),
                p32(STATE_COINBLOCK_BLOCK_WAIT_C),
            );
        } else {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(dispatch, p32(this), p32(STATE_COINBLOCK_COIN_WAIT_C));
        }
    }
}

/// Probes [`spinlift_child_serch_id`] and, on success, dispatches the wait state selected
/// by the `+0x710` mode word.
///
/// # Original
/// - Ghidra: `FUN_800375e0` at `0x800375E0` (124 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_SerchSpinLiftChildID( void )`
/// - Evidence: `work/ghidra/main-gb/export/800375e0_FUN_800375e0.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x60` owner vtable, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x1F8` list walk plus, on success, one virtual call through slot
/// `+0xD4` of the owner at `+0x60`.
///
/// # Safety
/// As [`execute_state_serch_rail_id_80037360`]; the probe also requires readable `0x1F8` records.
///
/// # Confidence
/// high - identical to [`execute_state_serch_rail_id_80037360`] with `bl 0x800372b0`.
pub unsafe fn execute_state_serch_spin_lift_child_id(this: usize) {
    if crate::platform::in_frame(0x8003_72B0, || spinlift_child_serch_id(this)) != 0 {
        if DaEnObjCoinBlock::at(this).mode() == 1 {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(
                dispatch,
                p32(this),
                p32(STATE_COINBLOCK_BLOCK_WAIT_C),
            );
        } else {
            let dispatch = vtable_method(this, 0x60, 0xD4);
            platform::call2(dispatch, p32(this), p32(STATE_COINBLOCK_COIN_WAIT_C));
        }
    }
}

/// Gates the shared body step on `0x80036A70`.
///
/// # Original
/// - Ghidra: `FUN_80037690` at `0x80037690` (72 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_CoinWait( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037690_FUN_80037690.c`
///
/// # Arguments
/// - `this`: coin-block actor, forwarded unchanged to the selected step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Exactly one of `0x80036E20` (predicate zero) or `0x800369D0` (non-zero).
///
/// # Safety
/// `this` must be accepted by whichever step is selected.
///
/// # Confidence
/// high - `bl 0x80036a70` / `cmpi cr0,3,r3,0` / `beq` / `mr r3,r31` /
/// `bl 0x800369d0` / `b` / `bl 0x80036e20` map one-to-one.
///
/// # Note
/// Ghidra prints both callees without operands; the function keeps its
/// incoming argument in `r31` and re-materialises it in `r3`, so every call
/// receives `this`.
pub unsafe fn execute_state_coin_wait(this: u32) {
    if platform::call1(FN_80036A70_C, this) == 0 {
        platform::call1(FN_80036E20_C, this);
    } else {
        platform::call1(FN_800369D0_C, this);
    }
}

/// Advances the actor, runs the body step, drops the `+0x534` layout in coin
/// mode and finishes with the post-step validator.
///
/// # Original
/// - Ghidra: `FUN_80037700` at `0x80037700` (80 bytes)
/// - Symbol: `daEnObjCoinBlock_c::executeState_BlockWait( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037700_FUN_80037700.c`
///
/// # Arguments
/// - `this`: coin-block actor; `+0x534` layout record, `+0x710` mode word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three calls plus, when `+0x710 == 0`, the `0x8007F900` teardown of
/// `this + 0x534`; the result of [`hop_coin_bgcheck`] is discarded.
///
/// # Safety
/// `this` must be a live actor; in coin mode `+0x534` must be a layout record
/// accepted by `0x8007F900`, and the tail call requires a live `+0x1EC`
/// physics block when `+0x1F8` is non-zero.
///
/// # Confidence
/// high - the five calls and the `lwz r0,0x710(r31)` / `cmpi` / `beq` gate
/// are literal, including `addi r3,r31,1332` (`0x534`).
pub unsafe fn execute_state_block_wait(this: usize) {
    platform::call1(FN_80036AB0_C, p32(this));
    platform::call1(FN_80036E20_C, p32(this));
    if DaEnObjCoinBlock::at(this).mode() == 0 {
        platform::call1(FN_8007F900_C, p32(this + 0x534));
    }
    hop_coin_bgcheck(this);
}

// ===========================================================================
// Release wrapper
// ===========================================================================

/// Releases one record and frees it when the flag asks for it.
///
/// `0x8015F800(this, 0)` runs the release (it is itself a
/// "release, then free when `flags > 0`" wrapper, and receives `0` here so it
/// only releases), then `0x802B9280(this)` performs the actual free when
/// `flag > 0`. The record pointer is returned unchanged in every path.
///
/// # Original
/// - Ghidra: `FUN_80037d20` at `0x80037D20` (88 bytes)
/// - Symbol: `sFStateID_c<daEnObjCoinBlock_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/80037d20_FUN_80037d20.c`
///
/// # Arguments
/// - `this`: the record to release; may be null.
/// - `flag`: signed free request; the free runs only when it is `> 0`.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// One release call, plus one free call when `flag > 0` and `this` is non-null.
///
/// # Safety
/// `this` must be null or a live record whose vtable is the one `0x8015F800`
/// expects.
///
/// # Confidence
/// high - the null test, the release call with a literal `0`, the signed
/// `0 < flag` test and the returned pointer are all literal. The only inferred
/// part is the role of the two callees, taken from their own exports
/// (`0x8015F800` has the identical "release, free if `flags > 0`" shape and
/// `0x802B9280` forwards to `0x802B8F70(this, 0)`).
pub unsafe fn state_id_destroy_80037d20(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

// ===========================================================================
// Adjustor thunks
// ===========================================================================

/// Forwards two operands to the unresolved indirect-jump stub `0x802DCBFC`.
///
/// Sequence (observed): `r5 = r3`, `r3 = r4` (so `r4` survives as the second
/// argument), `r12 = r3 + 0x18`, then the call. The stub reads its descriptor
/// from `r12`, so the four operands are `(b, b, a)` with the descriptor
/// `a + 0x18`. This is a compiler-generated base-class adjustor thunk: the
/// sibling at `0x80037E10` uses `a + 0x0C`, this one `a + 0x18`, and
/// `0x80037E70` `a + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80037e40` at `0x80037E40` (48 bytes)
/// - Symbol: `sFStateID_c<daEnObjCoinBlock_c>::executeState( daEnObjCoinBlock_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80037e40_FUN_80037e40.c`
///
/// # Arguments
/// - `a`: the first operand; its `+0x18` sub-object is the descriptor.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must be a readable descriptor whose words `+0x04`/`+0x08` are
/// the slot/fallback fields the stub consumes.
///
/// # Confidence
/// medium - the operand shuffling, the duplicated second operand and the
/// `+0x18` descriptor offset are literal, but the callee has no recovered
/// control flow and [`crate::platform`] has no helper that models the `r12`
/// receiver; the body uses `interface_call` like the already
/// translated `s_f_state_id_execute_state_80016a20`/`s_f_state_id_initialize_state_80016a50`, which are the `+0x18`/`+0x0C`
/// instances of this exact thunk shape.
pub unsafe fn state_id_execute_state_80037e40(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards two operands to the unresolved indirect-jump stub `0x802DCBFC`.
///
/// Byte-identical to [`state_id_execute_state_80037e40`] except that the descriptor is
/// `a + 0x24` (the `addi r12,r5,36` at `0x80037E84`).
///
/// # Original
/// - Ghidra: `FUN_80037e70` at `0x80037E70` (48 bytes)
/// - Symbol: `sFStateID_c<daEnObjCoinBlock_c>::finalizeState( daEnObjCoinBlock_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80037e70_FUN_80037e70.c`
///
/// # Arguments
/// - `a`: the first operand; its `+0x24` sub-object is the descriptor.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must be a readable descriptor of the shape the stub consumes.
///
/// # Confidence
/// medium - same shape as [`state_id_execute_state_80037e40`]; only the descriptor offset differs.
pub unsafe fn state_id_finalize_state_80037e70(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
