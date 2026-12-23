//! `daEnWrturn_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Refreshes the per-player short for each active `+0x8C4` slot.
///
/// # Original
/// - Ghidra: `FUN_80b28310` at `0x80B28310` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28310_FUN_80b28310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x8C4` starts a four-byte player mask and `+0x8B4`
///   is the signed short written for each active slot.
///
/// # Side effects
/// For each non-zero mask byte, resolves the player through `0x8005F900(i)`
/// and forwards `(player, +0x8B4)` to `0x801339E0`.
///
/// # Safety
/// The player manager behind `0x8005F900` must be live.
///
/// # Confidence
/// high - the four-iteration loop and both calls are literal.
pub unsafe fn fn_80b28310(this: usize) {
    let mut i: usize = 0;
    loop {
        if platform::read_u8(this + i + 0x8C4) != 0 {
            let value = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32;
            let player = call1(W129_FN_8005F900, i as u32);
            call2(W129_FN_801339E0, player, value);
        }
        i += 1;
        if i >= 4 {
            break;
        }
    }
}

/// `kanaami` model binder.
///
/// # Original
/// - Ghidra: `FUN_80b27c10` at `0x80B27C10` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27c10_FUN_80b27c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` is the archive chunk, `+0x540` the model,
///   `+0x544` the node holder.
///
/// # Side effects
/// Loads `g3d/kanaami.brres`, binds the `kanaami_small` node with size `0x20`,
/// commits the holder, and installs the `0x80B32BDC` controller table on
/// `+0x148` with three entries.
///
/// # Safety
/// The archive handle at `0x8042A038` and the model/controller managers must
/// be live.
///
/// # Confidence
/// high - all three names and the controller install are literal.
pub unsafe fn da_en_wrturn_init_s(this: usize) {
    call5(
        W129_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W129_PTR_80377C48),
        0,
        0x20,
    );
    let archive = platform::read_u32(W129_PTR_8042A038);
    let model = call3(
        W129_FN_800DF180,
        archive + 4,
        crate::platform::rel(W129_STR_KANAAMI),
        crate::platform::rel(W129_STR_KANAAMI_BRRES),
    );
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_540(model);
    let mut node = crate::platform::GuestLocal::new(call2(
        W129_FN_80239E30,
        (this + 0x540) as u32,
        crate::platform::rel(W129_STR_KANAAMI_SMALL),
    ));
    call6(
        W129_FN_80169D90,
        (this + 0x544) as u32,
        node.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(W129_FN_80064BF0, (this + 0x544) as u32);
    call1(W129_FN_800690E0, (this + 0x524) as u32);
    call4(
        W129_FN_8008C440,
        (this + 0x148) as u32,
        this as u32,
        crate::platform::rel(W129_TOKEN_80B32BDC),
        3,
    );
}

// --- The fourteen `0x80B20000` bucket rows ----------------------------------

/// Emits the variant's tile grid around `+0x72C`/`+0x730`.
///
/// # Original
/// - Ghidra: `FUN_80b27ce0` at `0x80B27CE0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27ce0_FUN_80b27ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8AC` selects the grid dimensions, `+0x72C`/`+0x730`
///   are the truncating start coordinates.
/// - `variation`: tile-id index, `0`/`1` at the two call sites.
///
/// # Side effects
/// Calls `0x80077860(scene, x & 0xFFFF, -(y & 0xFFFF) & 0xFFFF, 0, tile)` for
/// every cell; `x` advances by `0x10` per cell and `y` drops by `0x10` per row.
///
/// # Safety
/// `this` must be live and the scene manager at `0x80429DD0` initialised.
///
/// # Confidence
/// medium - the loop bounds and the tile read are literal; the callee's grid
/// semantics and the `+0x8AC` table roles are inferred from this cluster.
pub unsafe fn da_en_wrturn_bg_update(this: usize, variation: i32) {
    let start_x = crate::game::layouts::DaEnWrturn::at(this as usize).unk_72c() as i32;
    let mut y = crate::game::layouts::DaEnWrturn::at(this as usize).unk_730() as i32;
    let variant = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac() as usize;
    let rows = platform::read_u32(crate::platform::rel(W137_TABLE_80B32C48) + variant * 4) as i32;
    let cols = platform::read_u32(crate::platform::rel(W137_TABLE_80B32C50) + variant * 4) as i32;
    // observed: `rlwinm r22,r4,1,0,30` scales the variation into a byte offset.
    let tile_offset = (((variation as u32) << 1) & 0x7FFF_FFFE) as usize;
    // observed 0x80B27D58: `lhzx r7,r23,r22` - a zero-extended halfword tile id.
    let tile = platform::read_u16(crate::platform::rel(W137_TABLE_80B32C58) + tile_offset) as u32;
    let scene = platform::read_u32(W137_PTR_80429DD0);

    let mut row = 0;
    while row < rows {
        // observed 0x80B27D34/0x80B27D84: `mr r29,r31` once before the loop and
        // `mr r31,r29` after every row, so each row restarts at the same x.
        let mut x = start_x;
        // observed: the row start negates the low half of `y` once and reuses it
        // for every cell.
        let neg_y = ((y as u32) & 0xFFFF).wrapping_neg();
        let mut col = 0;
        while col < cols {
            let _ = call5(
                W137_FN_80077860,
                scene,
                (x as u32) & 0xFFFF,
                neg_y & 0xFFFF,
                0,
                tile,
            );
            x = x.wrapping_add(0x10);
            col += 1;
        }
        y = y.wrapping_sub(0x10);
        row += 1;
    }
}

/// Relays the stored per-slot angle into the occupied `+0x6E8` slots.
///
/// # Original
/// - Ghidra: `FUN_80b28080` at `0x80B28080` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28080_FUN_80b28080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
/// - `angle`: signed angle forwarded unchanged to every slot.
///
/// # Side effects
/// For each of the `0x11` slots, stops at the first null `+0x6E8` word, else
/// calls `0x80B27ED0(this, angle, i)`.
///
/// # Safety
/// `this` must be live; the callee dereferences the slot table.
///
/// # Confidence
/// medium - the seventeen-iteration loop and the null test are literal; the
/// callee's own body is untranslated, so its slot contract is inferred.
pub unsafe fn fn_80b28080(this: usize, angle: i32) {
    let mut slot = this;
    let mut i: u32 = 0;
    while i < 0x11 {
        if platform::read_u32(slot + 0x6E8) == 0 {
            return;
        }
        let _ = call3(crate::platform::rel(W137_FN_80B27ED0), this as u32, angle as u32, i);
        i += 1;
        slot += 4;
    }
}

/// Rebinds the four active player slots from their stored transform records.
///
/// # Original
/// - Ghidra: `FUN_80b281c0` at `0x80B281C0` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b281c0_FUN_80b281c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8C4` is the four-player mask, `+0x8AC` the placement
///   variant, `+0x8B4` the shared angle.
///
/// # Side effects
/// For each occupied slot, projects the `+0x744`/`+0x754`/`+0x764` record
/// through `0x800BC070`, offsets it by `+0x738..+0x740` and forwards it through
/// `0x80133950` (variant 1) or `0x80133860` (variant 0) together with
/// `0x80B27DC0`'s ignored conversion.
///
/// # Safety
/// The player manager and the `+0x584` holder must be live.
///
/// # Confidence
/// medium - the loop, the mask test and every offset are literal; the two
/// `main.dol` setters are inferred from their argument shape.
pub unsafe fn fn_80b281c0(this: usize) {
    let variant = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac();
    let mut i: usize = 0;
    let mut slot = this;
    while i < 4 {
        if platform::read_u8(this + i + 0x8C4) != 0 {
            if variant == 1 {
                let mut source = crate::platform::GuestLocal::new( [
                    platform::read_u32(slot + 0x744),
                    platform::read_u32(slot + 0x754),
                    platform::read_u32(slot + 0x764),
                ]);
                let mut projected = crate::platform::GuestLocal::new( [0u32; 3]);
                let _ = call3(
                    W137_FN_800BC070,
                    (this + 0x584) as u32,
                    source.as_mut_ptr() as u32,
                    projected.as_mut_ptr() as u32,
                );
                let mut out = crate::platform::GuestLocal::new( [
                    (f32::from_bits(projected[0]) + crate::game::layouts::DaEnWrturn::at(this as usize).unk_738()).to_bits(),
                    (f32::from_bits(projected[1]) + crate::game::layouts::DaEnWrturn::at(this as usize).unk_73c()).to_bits(),
                    (f32::from_bits(projected[2]) + crate::game::layouts::DaEnWrturn::at(this as usize).unk_740()).to_bits(),
                ]);
                let player = call1(W137_FN_8005F900, i as u32);
                let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32 as u32;
                // observed: 0x80B27DC0's f1 result is still in f1 for the next call.
                let spin = crate::platform::guest_fn!(crate::platform::rel(W137_FN_80B27DC0), fn(f32, u32, u32) -> f32)(
                    read_f32(slot + 0x744),
                    this as u32,
                    angle,
                );
                let _ = crate::platform::guest_fn!(W137_FN_80133950, fn(u32, u32, u32, f32) -> u32)(
                    player,
                    crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32,
                    out.as_mut_ptr() as u32,
                    spin,
                );
            } else {
                let player = call1(W137_FN_8005F900, i as u32);
                let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32 as u32;
                // observed: 0x80B27DC0's f1 result is still in f1 for the next call.
                let spin = crate::platform::guest_fn!(crate::platform::rel(W137_FN_80B27DC0), fn(f32, u32, u32) -> f32)(
                    read_f32(slot + 0x744),
                    this as u32,
                    angle,
                );
                let _ = crate::platform::guest_fn!(W137_FN_80133860, fn(u32, u32, f32) -> u32)(
                    player,
                    crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32,
                    spin,
                );
            }
        }
        i += 1;
        slot += 4;
    }
}

/// Resets the rotation accumulators and plays the break-in effect.
///
/// # Original
/// - Ghidra: `FUN_80b283b0` at `0x80B283B0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b283b0_FUN_80b283b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor.
///
/// # Side effects
/// Clears `+0x8B4`, `+0x8B0` and the four `+0x8BC..+0x8BF` flags, calls
/// [`da_en_wrturn_bg_update`]`(this, 1)`, then emits effect `0x2F2` (variant 1) or
/// `0x2F1` (variant 0) from the copied position.
///
/// # Safety
/// The effect manager and the `+0x584` holder must be live.
///
/// # Confidence
/// medium - every store, both effect ids and the variant test are literal; the
/// effect ids' semantics are inferred from the surrounding block.
pub unsafe fn da_en_wrturn_initialize_state_move(this: usize) {
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b4(0);
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b0(0);
    platform::in_frame(crate::platform::rel(0x80B2_7CE0u32), || da_en_wrturn_bg_update(this, 1));
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bc(0);
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bd(0);
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8be(0);
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bf(0);

    let manager = platform::read_u32(W137_PTR_80429D60);
    let mut copy = crate::platform::GuestLocal::new( [0u32; 2]);
    let _ = call2(
        W137_FN_8006A4B0,
        copy.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    if crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac() == 1 {
        let _ = call4(
            W137_FN_80198C30,
            manager,
            0x2F2,
            copy.as_mut_ptr() as u32,
            0,
        );
    } else {
        let _ = call4(
            W137_FN_80198C30,
            manager,
            0x2F1,
            copy.as_mut_ptr() as u32,
            0,
        );
    }
}

/// Per-frame relay of the rotating `+0x8B4`/`+0x8B0` accumulator.
///
/// # Original
/// - Ghidra: `FUN_80b28480` at `0x80B28480` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28480_FUN_80b28480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x8AC` selects the placement variant, `+0x8B8` the spin
///   direction, `+0x8B4`/`+0x8B0` the raw and accumulated angles.
///
/// # Side effects
/// Advances the angle by `+/-512` from `0x80B32C7C`/`0x80B32C80`, accumulates
/// `|delta|`, sets the per-player hit byte `+0x1035`, relays
/// [`fn_80b281c0`]/[`fn_80b28080`], and on a full turn resets the angle, emits
/// `0x2F3` and dispatches the `+0xD4` class slot with `0x80B79930`.
///
/// # Safety
/// The actor, its class vtable and the player manager must be live.
///
/// # Confidence
/// medium - every offset, both delta tables and the reset path are literal; the
/// `0x800212C0` mode values and the effect ids are inferred from this cluster.
pub unsafe fn da_en_wrturn_execute_state_move(this: usize) {
    // observed: the listing starts with the `+0x8AC` test; there is no
    // `+0x734`/`+0x73E`/0x800212C0 attach gate here (that gate is
    // 0x80B29450's, in `objects/blocks/wood_box.rs`).
    // observed: `+0x8AC` selects between the two signed delta tables.
    let variant = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac();
    let direction = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b8() as usize;
    let delta = if variant == 1 {
        platform::read_u16(crate::platform::rel(W137_TABLE_80B32C7C) + direction * 2) as i16 as i32
    } else {
        platform::read_u16(crate::platform::rel(W137_TABLE_80B32C80) + direction * 2) as i16 as i32
    };

    let raw_angle = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16;
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b4(raw_angle.wrapping_add(delta as i16) as u16);
    let heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((heading.wrapping_add(delta as i16) as u16) as i16);
    let magnitude = call1(W137_FN_802DE514, delta as u32);
    crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b0(crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b0().wrapping_add(magnitude));
    if variant == 1 {
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_6a0(crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4());
    }

    let mut level: u32 = 0;
    if variant == 1 {
        let total = (call1(
            W137_FN_802DE514,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32,
        ) as u16) as u32;
        if total >= 0x071C {
            level = 1;
        }
        if total >= 0x2000 {
            level = 2;
        }
    } else {
        let total = crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b0();
        if total >= 0x071C {
            level = 1;
        }
        if total >= 0x2000 {
            level = 2;
        }
    }

    if level != 0 {
        let mut i: usize = 0;
        while i < 4 {
            if platform::read_u8(this + i + 0x8C4) != 0
                && platform::read_u8(this + i + 0x8BC) == 0
            {
                let player = call1(W137_FN_8005F900, i as u32) as usize;
                if platform::read_u8(this + i + 0x8C0) == 1 {
                    platform::write_u8(player + 0x1035, 2);
                    platform::write_u8(this + i + 0x8BC, 1);
                } else if level == 2 {
                    platform::write_u8(player + 0x1035, 1);
                    platform::write_u8(this + i + 0x8BC, 1);
                }
            }
            i += 1;
        }
    }

    platform::in_frame(crate::platform::rel(0x80B2_81C0u32), || fn_80b281c0(this));
    platform::in_frame(crate::platform::rel(0x80B2_8080u32), || fn_80b28080(this, crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32));

    let finished = if variant == 1 {
        (call1(
            W137_FN_802DE514,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32,
        ) as u16) as u32
            >= 0x8000
    } else {
        crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b0() >= 0x8000
    };

    if finished {
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b4(0x8000);
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8b0(0);
        platform::in_frame(crate::platform::rel(0x80B2_7CE0u32), || da_en_wrturn_bg_update(this, 0));
        let _ = call1(crate::platform::rel(W137_FN_80B28310), this as u32);
        let _ = call2(
            crate::platform::rel(W137_FN_80B28100),
            this as u32,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b4() as i16 as i32 as u32,
        );
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bc(0);
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bd(0);
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8be(0);
        crate::game::layouts::DaEnWrturn::at(this as usize).set_unk_8bf(0);
        let heading_abs = call1(
            W137_FN_802DE514,
            (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32 as u32,
        );
        if heading_abs < 0x4000 {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8000 as u16) as i16);
        }

        if crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac() == 1 {
            let manager = platform::read_u32(W137_PTR_80429D60);
            let mut copy = crate::platform::GuestLocal::new( [0u32; 2]);
            let _ = call2(
                W137_FN_8006A4B0,
                copy.as_mut_ptr() as u32,
                (this + 0xAC) as u32,
            );
            let _ = call4(
                W137_FN_80198C30,
                manager,
                0x2F3,
                copy.as_mut_ptr() as u32,
                0,
            );
        }

        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            crate::platform::rel(W137_TOKEN_80B79930),
        );
    }
}

// --- 132b.16 `0x80B28100` seventeen-slot child placement --------------------

/// Places all seventeen `+0x6E8` children from the actor's per-slot records.
///
/// For each occupied handle, `0x80162D00` resolves the child; its `+0x102`
/// heading becomes the incoming base angle plus the `s16` entry at
/// `+0x884 + i*2`, its height `+0xB0` is copied from `+0x840 + i*4`, its `+0x524`
/// word is cleared, its three `+0xDC..+0xE4` scale words are set to `1.0` and its
/// `+0x184` callback becomes `0x80095950`. The queued transforms are committed
/// by `0x80044AC0(0)` afterwards.
///
/// # Original
/// - Ghidra: `FUN_80b28100` at `0x80B28100` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28100_FUN_80b28100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the parent; `+0x6E8` the seventeen handles, `+0x884` the seventeen
///   `s16` angles, `+0x840` the seventeen heights.
/// - `angle`: base heading added to every per-slot angle (`r4`; the export
///   prints `void` because `_savegpr_24` is modelled as a 64-bit return).
///
/// # Side effects
/// Writes six fields per occupied child and commits the scene.
///
/// # Safety
/// Every resolved child must be a live actor with a valid `+0x184` callback
/// slot.
///
/// # Confidence
/// high - the `0x11` iteration count, both strides and every store are literal;
/// the incoming `r4` is recovered from `mr r26,r4` in the prologue.
pub unsafe fn fn_80b28100(this: usize, angle: i32) {
    for slot in 0..0x11usize {
        let handle = platform::read_u32(this + slot * 4 + 0x6E8);
        if handle == 0 {
            continue;
        }
        let child = call1(FN_80162D00, handle) as usize;
        if child == 0 {
            continue;
        }
        let local = platform::read_u16(this + slot * 2 + 0x884) as i16 as i32;
        platform::write_u16(child + 0x102, angle.wrapping_add(local) as u16);
        platform::write_u32(child + 0xB0, platform::read_u32(this + slot * 4 + 0x840));
        platform::write_u32(child + 0x524, 0);
        write_f32(child + 0xDC, read_f32(crate::platform::rel(0x80B3_2C34)));
        write_f32(child + 0xE0, read_f32(crate::platform::rel(0x80B3_2C34)));
        write_f32(child + 0xE4, read_f32(crate::platform::rel(0x80B3_2C34)));
        platform::write_u32(child + 0x184, 0x8009_5950);
    }
    call1(W150_FN_80044AC0, 0);
}

// --- 133b.17 `0x80B27ED0` per-slot relay -------------------------------------

/// Re-heads one per-slot scene object and re-places it from the parent.
///
/// `0x80162D00` resolves the scene handle at `+0x6E8 + 4*slot`; a null result
/// ends the body. The target's `+0x102` becomes the incoming angle plus the
/// per-slot bias at `+0x884 + 2*slot`. With `+0x8AC == 1` the per-slot offset
/// `(x, y, z)` at `+0x774`/`+0x7B8`/`+0x7FC` is rotated through
/// `0x800BC070(this+0x584, ...)` and added to the base at `+0x738..0x740`;
/// otherwise the incoming angle drives a table sine/cosine pair that rotates
/// only the `x`/`z` radii into the base. Both arms finish with
/// `0x80B27DC0(radius x, s16[this+0x102])` stored into `+0xDC`/`+0xE0`/`+0xE4`.
///
/// # Original
/// - Ghidra: `FUN_80b27ed0` at `0x80B27ED0` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27ed0_FUN_80b27ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the relay parent; `+0x6E8` the scene-handle table, `+0x738` the
///   base position, `+0x884` the per-slot angle bias, `+0x8AC` the transform
///   selector.
/// - `angle`: heading to write (incoming `r4`, a signed halfword).
/// - `slot`: slot index (incoming `r5`).
///
/// # Side effects
/// Writes the target's `+0x102`, `+0xAC`/`+0xB0`/`+0xB4` and `+0xDC`/`+0xE0`/
/// `+0xE4`.
///
/// # Safety
/// The scene handle must resolve, and each of the three tables must cover the
/// requested `slot`.
///
/// # Confidence
/// medium - the two position arms, the three speed stores and the two `qr3`
/// loads are literal in the raw stream. The `qr3` loads widen the **incoming**
/// `r4` angle (`sth r28` before `psq_l`), not the `+0x102` heading the
/// specification assumed; the rotate arm does write y as well. Field roles other
/// than the position are `// inferred:`.
pub unsafe fn fn_80b27ed0(this: usize, angle: i16, slot: u32) {
    let handle = platform::read_u32(this + 0x6E8 + slot as usize * 4);
    let target = call1(FN_80162D00, handle) as usize;
    if target == 0 {
        return;
    }

    let bias = platform::read_u16(this + 0x884 + slot as usize * 2) as i16;
    platform::write_u16(target + 0x102, angle.wrapping_add(bias) as u16);

    let offset = this + slot as usize * 4;
    if crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac() == 1 {
        let mut local = crate::platform::GuestLocal::new( [
            platform::read_u32(offset + 0x774),
            platform::read_u32(offset + 0x7B8),
            platform::read_u32(offset + 0x7FC),
        ]);
        let mut rotated = crate::platform::GuestLocal::new( [0u32; 3]);
        call3(
            W137_FN_800BC070,
            (this + 0x584) as u32,
            local.as_mut_ptr() as u32,
            rotated.as_mut_ptr() as u32,
        );
        write_f32(
            target + 0xAC,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_738() + f32::from_bits(rotated[0]),
        );
        write_f32(
            target + 0xB0,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_73c() + f32::from_bits(rotated[1]),
        );
        write_f32(
            target + 0xB4,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_740() + f32::from_bits(rotated[2]),
        );
    } else {
        let radius_x = read_f32(offset + 0x774);
        let radius_z = read_f32(offset + 0x7FC);
        // observed: both `qr3` loads widen the incoming `angle` (the `sth r28`
        // copies), not the `+0x102` heading the body has just written.
        let phase = angle as u16 as f32 * read_f32(crate::platform::rel(0x80B3_2C78));
        let cosine = w141_cos16(phase);
        let sine = w141_sin16(phase);
        write_f32(
            target + 0xAC,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_738() + (cosine * radius_x + sine * radius_z),
        );
        write_f32(
            target + 0xB4,
            crate::game::layouts::DaEnWrturn::at(this as usize).unk_740() + (cosine * radius_z - sine * radius_x),
        );
    }

    // observed: r3 is `this` (`mr r3,r27`) and r4 the yaw at the call.
    let speed = w151_radius_speed(
        read_f32(offset + 0x774),
        this as u32,
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32,
    );
    write_f32(target + 0xDC, speed);
    write_f32(target + 0xE0, speed);
    write_f32(target + 0xE4, speed);
}

// --- 135b.4 `0x80B27DC0` per-slot angle -> speed factor ----------------------

/// Converts a signed angle into a multiplier around `1.0`.
///
/// `0x802DE514` returns the branchless absolute value, truncated to `s16`;
/// values above `0x4000` fold to `0x8000 - a`. The magnitude is widened as an
/// unsigned word (`0x43300000` bias at `0x80B32C70`) and scaled by one of two
/// curves: `scale * (0.4 * u / 16384) / 96` when `+0x8AC == 1`, otherwise
/// `scale * (0.1 * u / 16384) * 0.0625`. A zero at `+0x8B8` returns `1 - f`,
/// any other value `1 + f`.
///
/// # Original
/// - Ghidra: `FUN_80b27dc0` at `0x80B27DC0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27dc0_FUN_80b27dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the per-slot record; `+0x8AC` the mode word, `+0x8B8` the sign
///   halfword. Both are only read.
/// - `angle`: signed angle in `1/65536` turn units.
/// - `scale`: radius multiplier applied before the curve denominators.
///
/// # Returns
/// The multiplier, in `f1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; no other pointer is dereferenced.
///
/// # Confidence
/// high - the clamp triple, both constant sets, the mode compare and the sign
/// halfword are literal in the raw stream, and the `u32 -> f32` bias is the
/// documented `0x4330000080000000` pair.
pub unsafe fn fn_80b27dc0(this: usize, angle: i32, scale: f32) -> f32 {
    let mut magnitude = call1(FN_802DE514, angle as u32) as i32;
    // observed: `extsh r4,r3` - the absolute value is kept as an `s16`.
    magnitude = (magnitude as i16) as i32;
    if magnitude > 0x4000 {
        // observed: `li 0x10000`, `li 0x8000`, `subf`, `extsh`.
        magnitude = ((0x8000i32 - magnitude) as i16) as i32;
    }

    // observed: `xoris r3,r4,0x8000`, `lis 0x4330`, `stfd`/`lfd`, `fsub` against
    // the `0x4330000080000000` bias at `0x80B32C70`.
    let biased = (0x4330_0000u64 << 32) | ((magnitude as u32 ^ 0x8000_0000) as u64);
    let widened = (f64::from_bits(biased) - read_f64(crate::platform::rel(W153_F64_80B32C70))) as f32;
    let factor = if crate::game::layouts::DaEnWrturn::at(this as usize).unk_8ac() == 1 {
        let curve = (read_f32(crate::platform::rel(W153_F32_80B32C5C)) * widened) / read_f32(crate::platform::rel(W153_F32_80B32C60));
        (scale * curve) / read_f32(crate::platform::rel(W153_F32_80B32C24))
    } else {
        let curve = (read_f32(crate::platform::rel(W153_F32_80B32C64)) * widened) / read_f32(crate::platform::rel(W153_F32_80B32C60));
        (scale * curve) * read_f32(crate::platform::rel(W153_F32_80B32C68))
    };

    let one = read_f32(crate::platform::rel(W153_F32_80B32C34));
    if crate::game::layouts::DaEnWrturn::at(this as usize).unk_8b8() == 0 {
        one - factor
    } else {
        one + factor
    }
}


/// Registers the two `daEnWrturn_c` states: `Wait` and `Move`.
/// Both use vtable `0x80B6DA00` and callback `0x80B289A0`.
///
/// # Original
/// - Ghidra: `FUN_80b287e0` at `0x80B287E0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b287e0_FUN_80b287e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - two distinct `daEnWrturn_c::StateID_*` strings.
pub unsafe fn register_wrturn_states() {
    register_state(
        crate::platform::rel(0x80B7_9920),
        crate::platform::rel(0x80B7_9930),
        crate::platform::rel(0x80B6_D9C8), // StateID_Wait
        crate::platform::rel(0x80B6_DA00),
        crate::platform::rel(0x80B6_D980),
        crate::platform::rel(0x80B2_89A0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_9960),
        crate::platform::rel(0x80B7_9970),
        crate::platform::rel(0x80B6_D9E4), // StateID_Move
        crate::platform::rel(0x80B6_DA00),
        crate::platform::rel(0x80B6_D9A4),
        crate::platform::rel(0x80B2_89A0),
        None,
    );
}

/// Allocates and constructs the `0x8D0`-byte actor of the bucket.
///
/// `0x801628C0(0x8D0)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B6D6E8` at `+0x60`, then two model/animation holder pairs: the model
/// block at `+0x524` (`0x80069020`) with its cleared word `+0x540`, the owner
/// object at `+0x544` (`0x80169CD0`), the `+0x584` node rewritten to the
/// `0x80315BF8` vtable with its `+0x588` back-pointer, a second model block at
/// `+0x58C` with the cleared `+0x5A8` and the second owner object at `+0x5AC`.
/// Two `0x802DC9A0` fixed-capacity pools close the body: `+0x5F8` with `8`
/// elements and `+0x658` with `6`, both of `0x0C` bytes from the `0x80A2FC50`
/// allocator and the `0x80A00200` element constructor.
///
/// # Original
/// - Ghidra: `FUN_80b27290` at `0x80B27290` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27290_FUN_80b27290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x8D0` bytes, initialises two holder pairs and two pools, and
/// installs the class vtable.
///
/// # Safety
/// The allocator, the base constructor, both holder initialisers and
/// `0x802DC9A0` must be callable.
///
/// # Confidence
/// high - the size, the two pool descriptors and every store are literal.
pub unsafe fn da_en_wrturn_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x8D0) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W79_VT_80B6D6E8));
        call1(FN_80069020, (actor + 0x524) as u32);
        platform::write_u32(actor + 0x540, 0);
        call1(FN_80169CD0, (actor + 0x544) as u32);
        platform::write_u32(actor + 0x584, W79_VT_80315BF8);
        platform::write_u32(actor + 0x588, (actor + 0x584) as u32);
        call1(FN_80069020, (actor + 0x58C) as u32);
        platform::write_u32(actor + 0x5A8, 0);
        call1(FN_80169CD0, (actor + 0x5AC) as u32);
        call5(
            FN_802DC9A0,
            (actor + 0x5F8) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
        call5(
            FN_802DC9A0,
            (actor + 0x658) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            6,
        );
    }
    actor
}

/// Third argument-swapping `0x802DCBFC` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b28ac0` at `0x80B28AC0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28ac0_FUN_80b28ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`fn_80b22b40`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`fn_80b22b40`].
pub unsafe fn fn_80b28ac0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Fourth argument-swapping `0x802DCBFC` forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b28af0` at `0x80B28AF0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b28af0_FUN_80b28af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`, `second`: as [`fn_80b22b40`].
///
/// # Side effects
/// Everything `0x802DCBFC` does.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - identical to [`fn_80b22b40`].
pub unsafe fn fn_80b28af0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Record-dispose forwarder used by the `0x80B28xxx` descriptor skeletons.
///
/// # Original
/// - Ghidra: `FUN_80b289a0` at `0x80B289A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b289a0_FUN_80b289a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record`: the state record, possibly null.
/// - `mode`: positive values also free the record.
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// Clears the record through `0x8015F800(record, 0)` and, when `mode > 0`,
/// frees it through `0x802B9280`.
///
/// # Safety
/// `record`, when non-zero, must be a live state record.
///
/// # Confidence
/// high - the null guard, the sign test and the two calls are literal.
pub unsafe fn fn_80b289a0(record: u32, mode: i32) -> u32 {
    if record != 0 {
        call2(W129_FN_8015F800, record, 0);
        if mode > 0 {
            call1(W129_FN_802B9280, record);
        }
    }
    record
}

/// Deleting destructor of the actor with two registered `+0x584` callbacks.
///
/// # Original
/// - Ghidra: `FUN_80b28710` at `0x80B28710` (208 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b28710_FUN_80b28710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x584` is the registered sub-object with the members
///   at `+0x5F8` and `+0x658`.
/// - `flag`: the deleting flag; only `flag > 0` frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Registers the `0x80A00200` thunk on both members (payloads `0x0C` with counts
/// `8` and `6`), releases the four holders, then the base object and optionally
/// the storage.
///
/// # Safety
/// A non-null `this` must be a live instance; the `addic.`/`beq` guard is the
/// inlined `if (&member)` and is never false at run time.
///
/// # Confidence
/// high - both registrations, the swapped counts, the four releases and the
/// flag test are literal; `0x80A00200` is passed as a pointer, never called.
pub unsafe fn fn_80b28710(this: usize, flag: i32) -> usize {
    if this == 0 {
        return this;
    }

    // observed: `addic. r30,r3,0x584` / `beq`.
    if this + 0x584 != 0 {
        let _ = call4(
            W134_FN_802DCA98,
            (this + 0x658) as u32,
            crate::platform::rel(W134_THUNK_80A00200),
            0x0C,
            6,
        );
        let _ = call4(
            W134_FN_802DCA98,
            (this + 0x5F8) as u32,
            crate::platform::rel(W134_THUNK_80A00200),
            0x0C,
            8,
        );
        let _ = call2(W134_FN_80169D20, (this + 0x5AC) as u32, 0xFFFF_FFFF);
        let _ = call2(W134_FN_80069060, (this + 0x58C) as u32, 0xFFFF_FFFF);
    }
    let _ = call2(W134_FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
    let _ = call2(W134_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
    let _ = call2(W134_FN_80095130, this as u32, 0);
    if flag > 0 {
        let _ = call1(W134_FN_80162920, this as u32);
    }
    this
}

/// Records the contact deltas of one player.
///
/// # Original
/// - Ghidra: `FUN_80b27980` at `0x80B27980` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27980_FUN_80b27980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x744`/`+0x754`/`+0x764` are three `f32` per-player
///   arrays, `+0x8C0`/`+0x8C4` two `u8` arrays.
/// - `player`: sign-extended slot index.
///
/// # Side effects
/// Writes the three deltas, the player's `+0x1035` byte and a `1` flag.
///
/// # Safety
/// The player object must be live; an index outside `0..3` writes outside the
/// arrays exactly as the shipped sign-extended index does.
///
/// # Confidence
/// high - the two sign extensions, the `*4` stride, the three subtractions and
/// the two byte stores are literal.
pub unsafe fn fn_80b27980(this: usize, player: u8) {
    let index = player as i8;
    let object = call1(W135_FN_8005F900, index as i32 as u32) as usize;
    if call2(W135_FN_801336E0, object as u32, (this + 0xAC) as u32) == 0 {
        return;
    }

    let slot = index as i32 as isize;
    write_f32(
        (this as isize + 0x744 + 4 * slot) as usize,
        read_f32(object + 0xAC) - crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
    );
    write_f32(
        (this as isize + 0x754 + 4 * slot) as usize,
        read_f32(object + 0xB0) - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
    );
    write_f32(
        (this as isize + 0x764 + 4 * slot) as usize,
        read_f32(object + 0xB4) - crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    );
    platform::write_u8(
        (this as isize + 0x8C0 + slot) as usize,
        platform::read_u8(object + 0x1035),
    );
    platform::write_u8((this as isize + 0x8C4 + slot) as usize, 1);
}
