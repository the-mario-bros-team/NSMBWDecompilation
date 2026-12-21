//! `daEnBubble_c`: 26 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Main per-frame step of the `bubble` actor.
///
/// The `+0xB72` word selects the ramping or the arming phase. In the ramping
/// phase `+0xB74` counts down, the motion passes run, the `0x80A2EB40` height
/// probe picks a tail speed from `0x80B2BC90`, the `+0xB58` random range seeds
/// `+0xB72`, and `0x80A2EA60`/`0x80A2E970` update the eight tail slots. In the
/// arming phase `0x80A2EA60` alone runs and a `+0xB72 == 1` hit clears the
/// block, submits sound `0x1CF` and re-arms the actor flags.
///
/// # Original
/// - Ghidra: `FUN_80a2ef70` at `0x80A2EF70` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ef70_FUN_80a2ef70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the speed block, the `+0xB64..+0xB7A` ramp words, the actor flags and
/// may submit one positional sound.
///
/// # Safety
/// The probe, the sound manager and the actor must be live.
///
/// # Confidence
/// medium - all compares, stores and the sound id are literal; the four
/// `0x80A2EA60`/`EA60`/`E970`/`EC00` helpers are called by address because
/// their own exports are distorted, and the `+0xB58` random call is inferred to
/// be a bounded `0..=arg` draw.
pub unsafe fn fn_80a2ef70(actor: usize) {
    if platform::read_u16(actor + 0xB72) == 0 {
        if platform::read_u16(actor + 0xB74) != 0 {
            let timer = platform::read_u16(actor + 0xB74).wrapping_sub(1);
            platform::write_u16(actor + 0xB74, timer);
        }
        if platform::read_u16(actor + 0xB74) == 0 {
            call1(W123_FN_8006CDE0, actor as u32);
        }
        call1(W123_FN_8006CD40, actor as u32);

        if call2_f64(crate::platform::rel(W123_FN_80A2EB40), read_f32(crate::platform::rel(W123_FLOAT_80B2BCF4)) as f64, actor as u32) != 0 {
            // `fctiwz` + `lwz`: a signed 32-bit conversion (NaN and >= 2^31 differ
            // from a direct `as u32`).
            let delta = (read_f32(actor + 0xB5C) - crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).abs() as i32 as u32;
            let index = ((((delta >> 4) & 0xFFF) + 1) * 4) & 0x7C;
            let speed = read_f32(crate::platform::rel(W123_TBL_80B2BC90) + index as usize);
            // observed: the table stores f32 values; sub-8.0 entries are
            // truncated to a halfword timer as well as the 8.0 speed seed.
            // observed 0x80A2F024 `fctiwz` + `sth`: a signed int32 truncation.
            let truncated = (speed as i32) as u32;
            if read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) <= speed {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BC60))));
                platform::write_u16(actor + 0xB74, truncated as u16);
            }

            let mut random = 0u32;
            if platform::read_u32(actor + 0xB58) != 0 {
                random = call1(W123_FN_800B2EE0, platform::read_u32(actor + 0xB58) + 1);
            }
            let total = platform::read_u32(actor + 0xB54).wrapping_add(random);
            platform::write_u16(actor + 0xB72, total as u16);
            if (total & 0xFFFF) < 2 {
                platform::write_u16(actor + 0xB72, 2);
            }
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() & !8);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() & !0x47);
            platform::write_u16(actor + 0xB70, 1);
        }
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) {
            platform::write_u32(actor + 0xB64, 1);
        }
        call1(crate::platform::rel(W123_FN_80A2EA60), actor as u32);
        call1(crate::platform::rel(W123_FN_80A2E970), actor as u32);
    } else {
        // inferred: the export drops the receiver here; it is the same actor.
        call1(crate::platform::rel(W123_FN_80A2EA60), actor as u32);
        if platform::read_u16(actor + 0xB72) == 1 {
            platform::write_u32(actor + 0xB64, 0);
            platform::write_u16(actor + 0xB68, 0);
            platform::write_u16(actor + 0xB6A, 0);
            platform::write_u16(actor + 0xB78, 0xFF);
            platform::write_u16(actor + 0xB7A, 0);
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(W123_FN_8006A4B0, point.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(
                W123_FN_80197F00,
                platform::read_u32(W123_DAT_80429D5C),
                0x1CF,
                point.as_mut_ptr() as u32,
                0,
            );
            platform::write_u16(actor + 0xB70, 0);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_30(crate::game::layouts::DActor::at(actor as usize).cc().unk_30() | 0x47);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 8);
        }
    }
    fn_80a2ee70(actor);
    platform::in_frame(crate::platform::rel(0x80A2_EDE0u32), || fn_80a2ede0(actor));
    call1(crate::platform::rel(W123_FN_80A2EC00), actor as u32);
}

/// Selects the `-1.0` or `1.0` speed seed from the current `+0xE8` value.
///
/// # Original
/// - Ghidra: `FUN_80a2f170` at `0x80A2F170` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f170_FUN_80a2f170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the argument-less `0x800A16A0` step and writes `+0xE8`.
///
/// # Safety
/// `actor` must be live through `+0xE8`.
///
/// # Confidence
/// medium - the compare and both stores are literal; the leading call has no
/// visible argument or role in the export.
pub unsafe fn fn_80a2f170(actor: usize) {
    call1(W123_FN_800A16A0, actor as u32);
    if crate::game::layouts::DBaseActor::at(actor as usize).speed().x() <= read_f32(crate::platform::rel(W123_FLOAT_80B2BC58)) {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BCF8))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W123_FLOAT_80B2BC50))));
    }
}

/// Returns the deepest ancestor whose immediate child reports "busy".
///
/// # Original
/// - Ghidra: `FUN_80a2f830` at `0x80A2F830` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f830_FUN_80a2f830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the head of a `+0x30` child chain.
///
/// # Returns
/// The node whose immediate child returned non-zero, or the result of the
/// sixth-descent recursion.
///
/// # Side effects
/// Five vtable slot `+0xC` dispatches per call level; the receiver is always the
/// child, never the returned node.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are literal; the
/// unroll is kept straight-line so the returned object stays the parent.
pub unsafe fn fn_80a2f830(this: usize) -> usize {
    let mut node = this;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    if w133_vt0_ret(platform::read_u32(node + 0x30) as usize, 0xC) != 0 {
        return node;
    }
    node = platform::read_u32(node + 0x30) as usize;
    platform::in_frame(crate::platform::rel(0x80A2_F830u32), || fn_80a2f830(platform::read_u32(node + 0x30) as usize))
}

/// Compares a node name with the actor's own node name after the last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a2f910` at `0x80A2F910` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f910_FUN_80a2f910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its own qualified name.
/// - `name`: candidate BRRES name such as `g3d/sanbo.brres:sanbo_body`.
///
/// # Returns
/// `1` when the suffixes after the last `:` are equal, `0` otherwise.
///
/// # Side effects
/// None; four helper calls.
///
/// # Safety
/// `name` must be a NUL-terminated string and the vtable slot must be live.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` skips and the `strcmp` are literal.
/// The second `strrchr` result is not null-checked, exactly as in the stream.
pub unsafe fn fn_80a2f910(this: usize, name: *const u8) -> u32 {
    let mut candidate = name as u32;
    let first = call2(W135_FN_802E1C40, candidate, 0x3A);
    if first != 0 {
        candidate = first.wrapping_add(1);
    }

    let vtable = platform::read_u32(this) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, this as u32);
    let last = call2(W135_FN_802E1C40, own, 0x3A);
    u32::from(call2(W135_FN_802E1AB4, last.wrapping_add(1), candidate) == 0)
}

/// Releases a state object and, for a positive mode, frees it.
///
/// # Original
/// - Ghidra: `FUN_80a2f670` at `0x80A2F670` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f670_FUN_80a2f670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object, possibly null.
/// - `free_count`: signed; only a positive value frees.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live state object.
///
/// # Confidence
/// high - the single null guard, the sign test and both calls are literal.
pub unsafe fn fn_80a2f670(this: usize, free_count: i32) -> usize {
    if this != 0 {
        let _ = call2(FN_8015F800, this as u32, 0);
        if free_count > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Releases a state object, with one duplicated (unreachable) null test.
///
/// # Original
/// - Ghidra: `FUN_80a2f6d0` at `0x80A2F6D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f6d0_FUN_80a2f6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object, possibly null.
/// - `free_count`: signed; only a positive value frees.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, for `free_count > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this`, when non-zero, must be a live state object.
///
/// # Confidence
/// high - the second `beq` at `0x80A2F6F4` re-tests the `CR0` of the first and
/// is never taken; the live path matches [`fn_80a2f670`].
pub unsafe fn fn_80a2f6d0(this: usize, free_count: i32) -> usize {
    if this != 0 {
        // observed: `0x80A2F6F4` is a second `beq` on the same compare as
        // `0x80A2F6F0`, so only the live path is modelled.
        let _ = call2(FN_8015F800, this as u32, 0);
        if free_count > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Returns the shared descriptor word `0x80357C34`.
///
/// # Original
/// - Ghidra: `FUN_80a2f730` at `0x80A2F730` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f730_FUN_80a2f730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - `lis`/`addi`/`blr` and the returned word are literal, and the Ghidra
/// export prints the same value.
pub unsafe fn fn_80a2f730() -> u32 {
    0x8035_7C34
}

/// Returns the shared descriptor word `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a2f740` at `0x80A2F740` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f740_FUN_80a2f740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the value is a constant.
///
/// # Confidence
/// high - `lis`/`addi`/`blr` and the returned word are literal; the same word
/// is also returned by [`fn_80a76150`].
pub unsafe fn fn_80a2f740() -> u32 {
    0x8035_7BF4
}

// --- 137e.2 `0x80A2F9D0` `daEnBubble_c` destructor thunk, `+0x18` ----------

/// `daEnBubble_c` this-adjust destructor with the descriptor at `object + 0x18`.
///
/// Installed by two vtable words: `0x80B3C74C` (slot `+0x1C` of the table at
/// `0x80B3C730`) and `0x80B3C780` (slot `0` of the second table). The class is
/// identified by the `daEnBubble_c` name pool at `0x80B3C7A4`.
///
/// # Original
/// - Ghidra: `FUN_80a2f9d0` at `0x80A2F9D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2f9d0_FUN_80a2f9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x18` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// medium - byte-identical to [`fn_80a25f00`] apart from the `+0x18` adjust;
/// `interface_call` models the hidden `r12` operand.
pub unsafe fn fn_80a2f9d0(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x18` at 0x80A2F9E4.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 137e.3 `0x80A2FA00` `daEnBubble_c` destructor thunk, `+0x24` ----------

/// `daEnBubble_c` this-adjust destructor with the descriptor at `object + 0x24`.
///
/// Installed by `0x80B3C750` (slot `+0x20` of `0x80B3C730`) and `0x80B3C784`
/// (slot `1` of the second table).
///
/// # Original
/// - Ghidra: `FUN_80a2fa00` at `0x80A2FA00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fa00_FUN_80a2fa00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x24` sub-object owns the descriptor.
/// - `param_2`: receiver.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// `param_1 + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// medium - the offset is literal and `interface_call` models the hidden `r12` operand.
pub unsafe fn fn_80a2fa00(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x24` at 0x80A2FA14.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Constructs the embedded model record at `+0x40`.
///
/// `0x80169CD0` builds the record, `+0x44`/`+0x48` are cleared, the
/// `0x8016A5E0` sub-object starts at `+0x4C`, `+0x68` is cleared, and the
/// record's vtable `+0x40` is rewritten from the temporary `0x803295D8` to
/// `0x80329578`.
///
/// # Original
/// - Ghidra: `FUN_80a2d940` at `0x80A2D940` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d940_FUN_80a2d940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: storage for the record; the export prints no argument for
///   `0x80169CD0`, `// inferred:` its receiver is this same object, as at every
///   other call site of that callee in this file.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs two vtables and clears three words.
///
/// # Safety
/// `this` must address at least `0x6C` writable bytes.
///
/// # Confidence
/// medium - every offset and vtable is literal; the record constructor's
/// receiver is inferred from the dropped argument.
pub unsafe fn fn_80a2d940(this: usize) -> usize {
    call1(FN_80169CD0, this as u32);
    platform::write_u32(this + 0x40, DAT_803295D8);
    platform::write_u32(this + 0x44, 0);
    platform::write_u32(this + 0x48, 0);
    call1(FN_8016A5E0, (this + 0x4C) as u32);
    platform::write_u32(this + 0x68, 0);
    platform::write_u32(this + 0x40, W92_VT_80329578);
    this
}

/// Deleting destructor of the embedded model record.
///
/// Releases the record with `0x801676A0(this + 0x40, -1)`, then the enclosing
/// holder with `0x80169D20(this, -1)`; a positive `mode` also frees the storage
/// through `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a2d9b0` at `0x80A2D9B0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d9b0_FUN_80a2d9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: record constructed by [`fn_80a2d940`]; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// `this` must be null or a live record of this class.
///
/// # Confidence
/// high - the guard, both releases and the free are literal.
pub unsafe fn fn_80a2d9b0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(FN_801676A0, (this + 0x40) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, this as u32, 0xFFFF_FFFF);
        if mode > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Forwards a `fire snake` impact to the child actor's `+0x3F4` slot.
///
/// The child lives at `param_3 + 4`; when it is non-null the class slot `+0x3F4`
/// is invoked with the child, `id` and `0`. The export warns that the same
/// address is also the target of an unrecovered jump table.
///
/// # Original
/// - Ghidra: `FUN_80a2dc00` at `0x80A2DC00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dc00_FUN_80a2dc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: impact id passed through unchanged.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the child.
///
/// # Safety
/// The child, when non-null, must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - the guard and the slot are literal; the slot's role is inferred.
pub unsafe fn fn_80a2dc00(id: u32, _context: u32, holder: usize) {
    let child = platform::read_u32(holder + 4) as usize;
    if child == 0 {
        return;
    }
    let vtable = platform::read_u32(child + 0x60) as usize;
    call3(
        platform::read_u32(vtable + 0x3F4) as usize,
        child as u32,
        id,
        0,
    );
}

/// Second copy of the `fire snake` impact forwarder.
///
/// The export is byte-identical to [`fn_80a2dc00`]; only the call site differs.
///
/// # Original
/// - Ghidra: `FUN_80a2dc30` at `0x80A2DC30` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dc30_FUN_80a2dc30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `id`: impact id passed through unchanged.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the child.
///
/// # Safety
/// The child, when non-null, must be a live actor with a valid vtable.
///
/// # Confidence
/// medium - same literal sequence as [`fn_80a2dc00`].
pub unsafe fn fn_80a2dc30(id: u32, _context: u32, holder: usize) {
    let child = platform::read_u32(holder + 4) as usize;
    if child == 0 {
        return;
    }
    let vtable = platform::read_u32(child + 0x60) as usize;
    call3(
        platform::read_u32(vtable + 0x3F4) as usize,
        child as u32,
        id,
        0,
    );
}

/// Raises the two ice-impact effects and the impact sound.
///
/// The `+0xAC` position is copied with `0x8006A4B0` and played through
/// `0x80197F00` with id `0x1D1`. Both `Wm_en_firesnk_icehit_h` and
/// `Wm_en_firesnk_icehitsmk_h` are raised at `+0xB44` with `0x8016C890`, then
/// the contact's child (slot `+0x6C` of `*(param_3 + 4)`) supplies the first
/// byte of the six-argument effect call `0x800E20A0` with the two `main.dol`
/// offsets `0x8042CC88`/`0x8042CC8C` and the effect id at `0x8042A050`. The
/// body ends with `0x80064D10(this, 1)` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80a2dcc0` at `0x80A2DCC0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dcc0_FUN_80a2dcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position `+0xAC` and the effect block `+0xB44`.
/// - `context`: the second exported parameter; `// observed:` the body never
///   reads it.
/// - `holder`: block whose `+4` word is the contact child.
///
/// # Returns
/// `1` (the export declares `undefined4`).
///
/// # Side effects
/// Plays a positional sound, raises two named effects and one id-based effect,
/// and calls `0x80064D10(this, 1)`.
///
/// # Safety
/// The sound/effect managers and the contact child must be valid.
///
/// # Confidence
/// medium - every call, string and store is literal; `0x80097EA0`'s dropped
/// argument and the slot `+0x6C`'s zero-argument shape are inferred.
pub unsafe fn fn_80a2dcc0(this: usize, _context: u32, holder: usize) -> u32 {
    // observed 0x80A2DCDC: r3 = this, r4 = context and r5 = holder are still
    // live at the `bl 0x80097EA0`, and that callee reads `0x4(r5)`.
    call3(W92_FN_80097EA0, this as u32, _context, holder as u32);

    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(W92_DAT_80429D5C),
        0x1D1,
        point.as_ptr() as u32,
        0,
    );

    call5(
        FN_8016C890,
        crate::platform::rel(W92_STR_WM_EN_FIRESNK_ICEHIT_H) as u32,
        0,
        (this + 0xB44) as u32,
        0,
        0,
    );
    call5(
        FN_8016C890,
        crate::platform::rel(W92_STR_WM_EN_FIRESNK_ICEHITSMK_H) as u32,
        0,
        (this + 0xB44) as u32,
        0,
        0,
    );

    // inferred: the +0x6C slot answers with a `char*`.
    // observed: r3 = child (`lwz r3,0x4(r30)`) at the `bctrl`.
    let child = platform::read_u32(holder + 4) as usize;
    let child_vtable = platform::read_u32(child + 0x60) as usize;
    let name = call1(platform::read_u32(child_vtable + 0x6C) as usize, child as u32) as usize;

    w90_call6_f64x2(
        FN_800E20A0,
        read_f32(DAT_8042CC88) as f64,
        read_f32(DAT_8042CC8C) as f64,
        platform::read_u32(DAT_8042A050),
        this as u32,
        1,
        platform::read_u8(name) as i8 as i32 as u32,
    );

    call2(FN_80064D10, this as u32, 1);
    1
}

/// Binds the whole model layer of the `bubble` actor: one model record, five
/// named node holders plus eight `bubble_tail` slots.
///
/// The recipe is the module's standard one repeated per node: a holder is
/// built with `0x80169D90`, an animation holder with `0x80167420`/`0x80167800`,
/// and both are blended at `1.0`. The node offsets are literal: the main
/// matrix at `+0x54C` with its attribute holder at `+0x610`, `bubble_fog` at
/// `+0x58C`/`+0x63C`, `bubble_fog2` at `+0x5CC`/`+0x668`, and the eight
/// `bubble_tail` pairs at `+0x704..+0x744` stepping by `0x88`.
///
/// # Original
/// - Ghidra: `FUN_80a2dfe0` at `0x80A2DFE0` (940 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2dfe0_FUN_80a2dfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD68` entry call and the `0x802DCDB4` exit
///   call; they are the `_savegpr_24`/`_restgpr_24` pair.
///
/// # Arguments
/// * `actor` - the live `bubble` actor (`r3`, `mr r31,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates one model record and thirteen holders, loads
/// `g3d/bubble.brres`, and writes `+0x548`, `+0x54C`, `+0x58C`, `+0x5CC`,
/// `+0x610`, `+0x63C`, `+0x668` and the eight `+0x704`/`+0x744` pairs.
///
/// # Safety
/// The resource manager behind `0x8042A038` must be initialised and the actor
/// must have room up to `+0xB44`.
///
/// # Confidence
/// high - every node name, holder offset, size and blend weight is literal.
pub unsafe fn fn_80a2dfe0(actor: usize) {
    call5(
        W123_FN_800690C0,
        (actor + 0x52C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W123_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        W123_FN_800DF180,
        (platform::read_u32(W123_DAT_8042A038) + 4) as u32,
        crate::platform::rel(W123_STR_BUBBLE) as u32,
        crate::platform::rel(W123_STR_G3D_BUBBLE) as u32,
    );
    platform::write_u32(actor + 0x548, model);

    // Main body: one holder at +0x54C, its attribute holder at +0x610.
    let body_animation = crate::platform::GuestLocal::new( call2(W123_FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE) as u32));
    call6(
        W123_FN_80169D90,
        (actor + 0x54C) as u32,
        ((body_animation.as_ptr() as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0x224,
        1,
        0,
    );
    call1(W123_FN_80064BD0, (actor + 0x54C) as u32);
    call2(W123_FN_8016A000, (actor + 0x54C) as u32, (actor + 0x524) as u32);

    let body_node = call2(W123_FN_8023A270, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE) as u32);
    platform::write_u32(actor + 0x60C, body_node);
    let mut pair = crate::platform::GuestLocal::new( [*body_animation, body_node]);
    call6(
        W123_FN_80167420,
        (actor + 0x610) as u32,
        ((pair.as_ptr().add(0) as *const u32)) as u32,
        ((pair.as_ptr().add(1) as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0,
        1,
    );
    let mut node_store = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x60C)]);
    call5(
        W123_FN_80167800,
        (actor + 0x610) as u32,
        (actor + 0x54C) as u32,
        node_store.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
        (actor + 0x54C) as u32,
        (actor + 0x610) as u32,
    );

    // bubble_fog: holder +0x58C, attribute holder +0x63C.
    let fog_animation = crate::platform::GuestLocal::new( call2(W123_FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG) as u32));
    call6(
        W123_FN_80169D90,
        (actor + 0x58C) as u32,
        ((fog_animation.as_ptr() as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0x124,
        1,
        0,
    );
    let fog_clip = call2(W123_FN_8023A0B0, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG) as u32);
    let mut fog_pair = crate::platform::GuestLocal::new( [*fog_animation, fog_clip]);
    call5(
        W123_FN_801650D0,
        (actor + 0x694) as u32,
        ((fog_pair.as_mut_ptr().add(0) as *mut u32)) as u32,
        ((fog_pair.as_mut_ptr().add(1) as *mut u32)) as u32,
        (actor + 0x52C) as u32,
        0,
    );
    let mut fog_clip_store = crate::platform::GuestLocal::new( [fog_clip]);
    call4(
        W123_FN_801651F0,
        (actor + 0x694) as u32,
        (actor + 0x58C) as u32,
        fog_clip_store.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
        (actor + 0x58C) as u32,
        (actor + 0x694) as u32,
    );

    let fog_node = call2(W123_FN_8023A270, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG) as u32);
    platform::write_u32(actor + 0x60C, fog_node);
    let mut fog_pair2 = crate::platform::GuestLocal::new( [*fog_animation, fog_node]);
    call6(
        W123_FN_80167420,
        (actor + 0x63C) as u32,
        ((fog_pair2.as_ptr().add(0) as *const u32)) as u32,
        ((fog_pair2.as_ptr().add(1) as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0,
        1,
    );
    let mut node_store2 = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x60C)]);
    call5(
        W123_FN_80167800,
        (actor + 0x63C) as u32,
        (actor + 0x58C) as u32,
        node_store2.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
        (actor + 0x58C) as u32,
        (actor + 0x63C) as u32,
    );

    // bubble_fog2: holder +0x5CC, attribute holder +0x668.
    let fog2_animation = crate::platform::GuestLocal::new(
        call2(W123_FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG2) as u32));
    call6(
        W123_FN_80169D90,
        (actor + 0x5CC) as u32,
        ((fog2_animation.as_ptr() as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0x124,
        1,
        0,
    );
    let fog2_clip = call2(W123_FN_8023A0B0, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG2) as u32);
    let mut fog2_pair = crate::platform::GuestLocal::new( [*fog2_animation, fog2_clip]);
    call5(
        W123_FN_801650D0,
        (actor + 0x6CC) as u32,
        ((fog2_pair.as_mut_ptr().add(0) as *mut u32)) as u32,
        ((fog2_pair.as_mut_ptr().add(1) as *mut u32)) as u32,
        (actor + 0x52C) as u32,
        0,
    );
    let mut fog2_clip_store = crate::platform::GuestLocal::new( [fog2_clip]);
    call4(
        W123_FN_801651F0,
        (actor + 0x6CC) as u32,
        (actor + 0x5CC) as u32,
        fog2_clip_store.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
        (actor + 0x5CC) as u32,
        (actor + 0x6CC) as u32,
    );

    let fog2_node = call2(W123_FN_8023A270, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_FOG2) as u32);
    platform::write_u32(actor + 0x60C, fog2_node);
    let mut fog2_pair2 = crate::platform::GuestLocal::new( [*fog2_animation, fog2_node]);
    call6(
        W123_FN_80167420,
        (actor + 0x668) as u32,
        ((fog2_pair2.as_ptr().add(0) as *const u32)) as u32,
        ((fog2_pair2.as_ptr().add(1) as *const u32)) as u32,
        (actor + 0x52C) as u32,
        0,
        1,
    );
    let mut node_store3 = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x60C)]);
    call5(
        W123_FN_80167800,
        (actor + 0x668) as u32,
        (actor + 0x5CC) as u32,
        node_store3.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        W123_FN_80169F80,
        read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
        (actor + 0x5CC) as u32,
        (actor + 0x668) as u32,
    );

    // Eight tail segments, each a holder plus its attribute holder.
    for i in 0..8usize {
        let matrix = actor + 0x704 + i * 0x88;
        let attribute = actor + 0x744 + i * 0x88;
        let tail_animation = crate::platform::GuestLocal::new(
            call2(W123_FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_TAIL) as u32));
        call6(
            W123_FN_80169D90,
            matrix as u32,
            ((tail_animation.as_ptr() as *const u32)) as u32,
            (actor + 0x52C) as u32,
            0x224,
            1,
            0,
        );
        let tail_node =
            call2(W123_FN_8023A270, (actor + 0x548) as u32, crate::platform::rel(W123_STR_BUBBLE_TAIL) as u32);
        let mut tail_pair = crate::platform::GuestLocal::new( [*tail_animation, tail_node]);
        call6(
            W123_FN_80167420,
            attribute as u32,
            ((tail_pair.as_ptr().add(0) as *const u32)) as u32,
            ((tail_pair.as_ptr().add(1) as *const u32)) as u32,
            (actor + 0x52C) as u32,
            0,
            1,
        );
        let mut tail_store = crate::platform::GuestLocal::new( [tail_node]);
        call5(
            W123_FN_80167800,
            attribute as u32,
            matrix as u32,
            tail_store.as_mut_ptr() as u32,
            0,
            0,
        );
        call3_f64(
            W123_FN_80169F80,
            read_f32(crate::platform::rel(W123_FLOAT_80B2BC50)) as f64,
            matrix as u32,
            attribute as u32,
        );
    }

    call1(W123_FN_800690E0, (actor + 0x52C) as u32);
}

/// Rebuilds the three `bubble` segment matrices from the `+0x54C` node matrix
/// and patches `+0xB44..+0xB4C`.
///
/// Each of the three passes builds a matrix from a stored translation and the
/// three current angles, commits it, then hands it to [`fn_80a2e710`] with the
/// tail patch bytes at `+0xB78`/`+0xB7A`. The second and third passes drop the
/// z coordinate by `24.0`.
///
/// # Original
/// - Ghidra: `FUN_80a2e450` at `0x80A2E450` (704 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e450_FUN_80a2e450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB44`, `+0xB48`, `+0xB4C`, commits the three matrices and patches
/// the node colour/alpha of `+0x58C` and `+0x5CC`.
///
/// # Safety
/// The model at `+0x548` and its three holders must be live.
///
/// # Confidence
/// high - every matrix call, angle store and offset is literal; the node-matrix
/// words are read at the same indices the export uses.
pub unsafe fn fn_80a2e450(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [read_f32(actor + 0xAC), read_f32(actor + 0xB0), read_f32(actor + 0xB4)]);
    rebuild_bubble_matrix(actor, &mut position, 0x54C);

    let mut node_matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call1(W123_FN_80168400, (actor + 0x54C) as u32);
    call3(
        W123_FN_80168180,
        (actor + 0x54C) as u32,
        0,
        node_matrix.as_mut_ptr() as u32,
    );
    let x = node_matrix[3];
    let y = node_matrix[7];
    let z = node_matrix[11];
    platform::write_u32(actor + 0xB44, x);
    platform::write_u32(actor + 0xB48, y);
    platform::write_u32(actor + 0xB4C, z);

    let drop = read_f32(crate::platform::rel(W123_FLOAT_80B2BC68));
    let mut second = crate::platform::GuestLocal::new( [float_from_bits(x), float_from_bits(y), float_from_bits(z) - drop]);
    rebuild_bubble_matrix(actor, &mut second, 0x58C);
    let patch_a = (platform::read_u16(actor + 0xB78) & 0xFF) as u32;
    platform::in_frame(crate::platform::rel(0x80A2_E710u32), || fn_80a2e710(actor, actor + 0x58C, 2, patch_a));

    let mut third = crate::platform::GuestLocal::new( [float_from_bits(x), float_from_bits(y), float_from_bits(z) - drop]);
    rebuild_bubble_matrix(actor, &mut third, 0x5CC);
    let patch_b = (platform::read_u16(actor + 0xB7A) & 0xFF) as u32;
    platform::in_frame(crate::platform::rel(0x80A2_E710u32), || fn_80a2e710(actor, actor + 0x5CC, 2, patch_b));
}

/// Rewrites one colour channel of every node of a model holder.
///
/// For each node the payload is resolved through `+0x3C`, offset by `0x20`,
/// its packed colour is read with `0x8023D300`, the high byte is replaced by
/// `patch` (`CONCAT31(colour[0..3], patch)`) and the result is written back
/// with `0x801685E0`. The same helper is called twice per frame by
/// [`fn_80a2e450`] with the two tail fade bytes.
///
/// # Original
/// - Ghidra: `FUN_80a2e710` at `0x80A2E710` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e710_FUN_80a2e710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose node list is patched; only used as the pass-through
///   first argument of the two helpers.
/// * `holder` - model/matrix holder (`+0x58C` or `+0x5CC`).
/// * `mode` - attribute id handed to both the colour reader and writer.
/// * `patch` - replacement for the high colour byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one packed colour word per node.
///
/// # Safety
/// `holder` must be initialised and the node payload chain must be valid.
///
/// # Confidence
/// medium - the loop, the payload resolution and both helpers are literal; the
/// role of the unused `this` argument is not established by the export.
pub unsafe fn fn_80a2e710(this: usize, holder: usize, mode: u32, patch: u32) {
    // observed: the export forwards `this` to neither helper; it is kept so the
    // signature matches the two call sites in [`fn_80a2e450`].
    let _ = this;
    let mut handle = crate::platform::GuestLocal::new( [call1(W123_FN_80168400, holder as u32)]);
    let mut index = 0u32;
    while index < call1(W123_FN_8023B8C0, handle.as_mut_ptr() as u32) {
        let node = call2(W123_FN_80168480, holder as u32, index) as usize;
        let payload = if platform::read_u32(node + 0x3C) == 0 {
            0
        } else {
            node + platform::read_u32(node + 0x3C) as usize
        } + 0x20;

        let mut node_ref = crate::platform::GuestLocal::new( [payload as u32]);
        let mut colour = crate::platform::GuestLocal::new( [0u32]);
        call3(
            W123_FN_8023D300,
            node_ref.as_mut_ptr() as u32,
            mode,
            colour.as_mut_ptr() as u32,
        );
        // `stb r30,0xf(r1)`: the patch replaces the word's last (low) byte.
        let value = (colour[0] & 0xFFFF_FF00) | (patch & 0xFF);
        let mut out = crate::platform::GuestLocal::new( [value]);
        call5(
            W123_FN_801685E0,
            holder as u32,
            index,
            mode,
            out.as_mut_ptr() as u32,
            0,
        );
        index += 1;
    }
}

/// Refreshes the eight `bubble_tail` matrices from their per-slot positions and
/// zero angles.
///
/// # Original
/// - Ghidra: `FUN_80a2e7e0` at `0x80A2E7E0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e7e0_FUN_80a2e7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `actor` - the live `bubble` actor (`r3`, `mr r30,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Commits the matrix and angle block of every live slot (`+0x788 == 1`).
///
/// # Safety
/// Every live slot and its holders must be initialised.
///
/// # Confidence
/// high - the loop bound, the live test and all six matrix calls are literal;
/// the three angles are explicitly zeroed in the export.
pub unsafe fn fn_80a2e7e0(actor: usize) {
    for i in 0..8usize {
        let slot = actor + i * 0x88;
        let matrix = actor + 0x704 + i * 0x88;
        let angles_holder = actor + 0x77C + i * 0x88;
        if platform::read_u16(slot + 0x788) == 1 {
            let mut position = crate::platform::GuestLocal::new( [
                read_f32(slot + 0x770),
                read_f32(slot + 0x774),
                read_f32(slot + 0x778),
            ]);
            let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
            call3(
                W123_FN_80064AF0,
                position.as_mut_ptr() as u32,
                angles.as_mut_ptr() as u32,
                1,
            );
            let mut matrix_out = crate::platform::GuestLocal::new( [0u32; 12]);
            call4_f64x3(
                W123_FN_801C0BD0,
                position[0] as f64,
                position[1] as f64,
                position[2] as f64,
                matrix_out.as_mut_ptr() as u32,
            );
            let mut yaw = crate::platform::GuestLocal::new( [angles[1]]);
            call2(W123_FN_8016EDD0, matrix_out.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
            let mut roll = crate::platform::GuestLocal::new( [angles[0]]);
            call2(W123_FN_8016ECB0, matrix_out.as_mut_ptr() as u32, roll.as_mut_ptr() as u32);
            let mut pitch = crate::platform::GuestLocal::new( [angles[2]]);
            call2(W123_FN_8016EEF0, matrix_out.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
            call2(W123_FN_8016A170, matrix as u32, matrix_out.as_mut_ptr() as u32);
            call2(W123_FN_8016A150, matrix as u32, angles_holder as u32);
            call2(W123_FN_8016A1A0, matrix as u32, 0);
        }
    }
}

/// Releases the matrix holder of every live `bubble_tail` slot.
///
/// # Original
/// - Ghidra: `FUN_80a2e8f0` at `0x80A2E8F0` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e8f0_FUN_80a2e8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual slot `+0x14` of each live `+0x704` holder.
///
/// # Safety
/// Every live holder and its vtable must be valid.
///
/// # Confidence
/// high - the loop, the live test and the slot are literal.
pub unsafe fn fn_80a2e8f0(actor: usize) {
    for i in 0..8usize {
        let slot = actor + i * 0x88;
        if platform::read_u16(slot + 0x788) == 1 {
            let holder = slot + 0x704;
            let vtable = platform::read_u32(holder) as usize;
            call1(platform::read_u32(vtable + 0x14) as usize, holder as u32);
        }
    }
}

/// Releases the five `bubble` holders: `+0x610`, `+0x58C`, `+0x5CC`, `+0x63C`
/// and `+0x668`.
///
/// # Original
/// - Ghidra: `FUN_80a2ede0` at `0x80A2EDE0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ede0_FUN_80a2ede0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Invokes `+0x14` on `+0x610`, `+0x63C`, `+0x668` and `+0x1C` on `+0x58C`,
/// `+0x5CC`.
///
/// # Safety
/// All five holders and their vtables must be valid.
///
/// # Confidence
/// high - the five slots and their offsets are literal.
pub unsafe fn fn_80a2ede0(actor: usize) {
    let first = platform::read_u32(actor + 0x610) as usize;
    call1(platform::read_u32(first + 0x14) as usize, (actor + 0x610) as u32);
    let fog = platform::read_u32(actor + 0x58C) as usize;
    call1(platform::read_u32(fog + 0x1C) as usize, (actor + 0x58C) as u32);
    let fog2 = platform::read_u32(actor + 0x5CC) as usize;
    call1(platform::read_u32(fog2 + 0x1C) as usize, (actor + 0x5CC) as u32);
    let third = platform::read_u32(actor + 0x63C) as usize;
    call1(platform::read_u32(third + 0x14) as usize, (actor + 0x63C) as u32);
    let fourth = platform::read_u32(actor + 0x668) as usize;
    call1(platform::read_u32(fourth + 0x14) as usize, (actor + 0x668) as u32);
}

/// Advances the `+0xB64..+0xB7A` fade ramp of the `bubble` tail.
///
/// While `+0xB64` is set the ramp adds `0x1000` to `+0xB6A`; above `0x7FFF` it
/// clamps to `0x8000` and clears the ramp. Below `0x4001` the alpha byte
/// `+0xB7A` is forced to zero and `+0xB78` walks down by `0x40` (minimum 0);
/// above it `+0xB78` is forced to zero and `+0xB7A` walks up by `0x40`
/// (maximum `0xFF`).
///
/// # Original
/// - Ghidra: `FUN_80a2ee70` at `0x80A2EE70` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ee70_FUN_80a2ee70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bubble` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB64`, `+0xB68`, `+0xB6A`, `+0xB78` and `+0xB7A`.
///
/// # Safety
/// `actor` must be live through `+0xB7A`.
///
/// # Confidence
/// high - every bound and store is literal; the signed / unsigned compares are
/// preserved exactly.
pub unsafe fn fn_80a2ee70(actor: usize) {
    if platform::read_u32(actor + 0xB64) == 0 {
        return;
    }

    let ramp = platform::read_u16(actor + 0xB6A).wrapping_add(0x1000);
    platform::write_u16(actor + 0xB6A, ramp);
    if ramp > 0x7FFF {
        platform::write_u16(actor + 0xB6A, 0x8000);
        platform::write_u32(actor + 0xB64, 0);
        platform::write_u16(actor + 0xB78, 0);
        platform::write_u16(actor + 0xB7A, 0xFF);
    }
    platform::write_u16(actor + 0xB68, platform::read_u16(actor + 0xB6A));

    if platform::read_u16(actor + 0xB6A) < 0x4001 {
        platform::write_u16(actor + 0xB7A, 0);
        let next = platform::read_u16(actor + 0xB78) as i16 - 0x40;
        platform::write_u16(actor + 0xB78, next as u16);
        if next >= 0 {
            return;
        }
        platform::write_u16(actor + 0xB78, 0);
        return;
    }

    platform::write_u16(actor + 0xB78, 0);
    let up = platform::read_u16(actor + 0xB7A).wrapping_add(0x40);
    platform::write_u16(actor + 0xB7A, up);
    if up < 0xFF {
        return;
    }
    platform::write_u16(actor + 0xB7A, 0xFF);
}

/// Allocates the first free of eight respawn slots and seeds its position and
/// scale.
///
/// # Original
/// - Ghidra: `FUN_80a2e970` at `0x80A2E970` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2e970_FUN_80a2e970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spawner; `+0xB50` is a three-frame cooldown, the eight slots
///   start at `+0x770` with a `0x88` stride and their flag sits at `+0x788`.
///
/// # Side effects
/// Counts the cooldown down, or takes the first free slot: sets its flag, writes
/// `x - 4.0 + rand(8)` and the raw `y`/`z` words of the spawner, then the
/// uniform `1.2` scale.
///
/// # Safety
/// The eight slots must be inside the actor allocation.
///
/// # Confidence
/// high - the cooldown, the eight-iteration loop, the stride, the raw `y`/`z`
/// word copies and the `2^52` unsigned conversion are literal; `0x800B2EE0` is
/// treated as a `0..n-1` PRNG because only its range is provable.
pub unsafe fn fn_80a2e970(this: usize) {
    let cooldown = platform::read_u32(this + 0xB50);
    if cooldown != 0 {
        platform::write_u32(this + 0xB50, cooldown - 1);
        return;
    }
    platform::write_u32(this + 0xB50, 3);

    let inset = read_f32(crate::platform::rel(W133_DAT_80B2BC5C));
    let scale = read_f32(crate::platform::rel(W133_DAT_80B2BC78));
    for slot in 0..8usize {
        let base = this + slot * 0x88;
        if platform::read_u16(base + 0x788) != 0 {
            continue;
        }
        platform::write_u16(base + 0x788, 1);

        // observed: `0x800B2EE0(8)` feeds the `2^52` unsigned conversion.
        let jitter = call1(W132_FN_800B2EE0, 8);
        write_f32(base + 0x770, (read_f32(this + 0xAC) - inset) + jitter as f32);
        platform::write_u32(base + 0x774, platform::read_u32(this + 0xB0));
        platform::write_u32(base + 0x778, platform::read_u32(this + 0xB4));
        write_f32(base + 0x77C, scale);
        write_f32(base + 0x780, scale);
        write_f32(base + 0x784, scale);
        return;
    }
}

/// Ticks one eight-slot countdown array and calls each live slot's `+0x14`
/// handler.
///
/// # Original
/// - Ghidra: `FUN_80a2ea60` at `0x80A2EA60` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ea60_FUN_80a2ea60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the owner; slot `i` starts at `+0x744 + 0x88 * i` and its state
///   word at `+0x788 + 0x88 * i`.
///
/// # Side effects
/// Per live slot: dispatches vtable slot `+0x14`, subtracts `0.06` from the
/// `+0x77C` countdown, mirrors it into `+0x780`/`+0x784` while positive and
/// clears the `u16` state otherwise.
///
/// # Safety
/// Each live slot's vtable word must be valid; the receiver of the dispatch is
/// the slot itself.
///
/// # Confidence
/// high - the literal `8` bound, the `0x88` stride, the `0x14` slot, the `0.06`
/// step and the `0.0` test are literal; the two `psq_st` words are `f30`/`f31`
/// saves. The mirrored stores re-read `+0x77C` in the stream, which is the same
/// word that was just written.
pub unsafe fn fn_80a2ea60(this: usize) {
    let floor = read_f32(crate::platform::rel(W134_DAT_80B2BC58));
    let step = read_f32(crate::platform::rel(W134_DAT_80B2BC88));

    let mut i: usize = 0;
    while i != 8 {
        let slot = this + 0x744 + 0x88 * i;
        let base = this + 0x88 * i;
        if platform::read_u16(base + 0x788) == 1 {
            w131_vt(slot, 0x14);
            let t = read_f32(base + 0x77C) - step;
            write_f32(base + 0x77C, t);
            // observed: `fcmpo` + `cror 2,0,2` + `bne` is `floor < t`.
            if floor < t {
                write_f32(base + 0x780, t);
                write_f32(base + 0x784, t);
            } else {
                platform::write_u16(base + 0x788, 0);
            }
        }
        i += 1;
    }
}

// --- 133b.10 `0x80A2EC00` `Wm_en_magmawave` contact band ---------------------

/// Raises the `Wm_en_magmawave` effect when the tracked height enters a band.
///
/// The band is bounded by the two floats at `+0xB0` and `+0xBC` in either
/// order. `0x800EB930` classifies the record under `(x, min(+0xB0,+0xBC))`;
/// a kind byte of `1` sets flag bit 0, and the course manager's `+0x9002C`
/// mode byte `3` supplies a height from `+0x8FEC4` and sets bit 1. With both
/// bits the height wins; with only bit 0 the record height stands unless the
/// `max` arm replaces it. When the winner lies inside the band the named effect
/// is spawned at `(x, height, 6500.0)`, and then either sound `17` is requested
/// at the actor's own height or sound `16` at the winner plus the `0x1D0`
/// player sound effect.
///
/// # Original
/// - Ghidra: `FUN_80a2ec00` at `0x80A2EC00` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ec00_FUN_80a2ec00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the band owner; `+0xAC` x, `+0xB0`/`+0xBC` the two band heights,
///   `+0x38F` the record kind byte.
///
/// # Side effects
/// Spawns effect `0x80B3C378` (`"Wm_en_magmawave"`), issues one of two stage
/// sound ids and, on the low arm, one player sound at `0x1D0`.
///
/// # Safety
/// `0x8042A100`, `0x80429DD0` and `0x80429D5C` are `main.dol` globals; the
/// record table and the player-SE manager must be initialised.
///
/// # Confidence
/// medium - the min/max selection, both band arms and the two sound ids are
/// literal in the export; the two manager field roles (`+0x9002C`,
/// `+0x8FEC4`) live in `main.dol` and are `// inferred:`.
pub unsafe fn fn_80a2ec00(this: usize) {
    let upper = read_f32(this + 0xB0);
    let lower = read_f32(this + 0xBC);
    let band_low = if lower < upper { lower } else { upper };

    let mut position = crate::platform::GuestLocal::new( [platform::read_u32(this + 0xAC), band_low.to_bits()]);
    let mut scratch_a = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut scratch_b = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut candidate = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let kind = call6(
        W151_FN_800EB930,
        platform::read_u32(0x8042_A100),
        position.as_mut_ptr() as u32,
        scratch_a.as_mut_ptr() as u32,
        ((candidate.as_mut_ptr() as *mut f32)) as u32,
        scratch_b.as_mut_ptr() as u32,
        platform::read_u8(this + 0x38F) as u32,
    ) as u8;

    let mut flags = if kind == 1 { 1u32 } else { 0 };

    // inferred: `0x80429DD0 + 0x9002C` is a mode byte and `+0x8FEC4` a height.
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let mut mode_height = 0.0f32;
    if platform::read_u8(stage + 0x9002C) == 3 {
        mode_height = read_f32(stage + 0x8FEC4);
        flags |= 2;
    }

    if flags == 2 {
        *candidate = mode_height;
    } else if flags == 3 && *candidate <= mode_height {
        *candidate = mode_height;
    }
    if flags == 0 {
        return;
    }

    let inside = (lower <= *candidate && *candidate < upper)
        || (upper <= *candidate && *candidate < lower);
    if !inside {
        return;
    }

    let mut effect = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0xAC),
        candidate.to_bits(),
        read_f32(crate::platform::rel(0x80B2_BC8C)).to_bits(),
    ]);
    call5(
        FN_8016C890,
        crate::platform::rel(0x80B3_C378),
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );

    if lower <= *candidate && *candidate < upper {
        // observed: the `bc <= cand < b0` arm is the higher sound id.
        let _ = w151_effect_xy(read_f32(this + 0xAC), read_f32(this + 0xB0), stage as u32, 17);
    } else {
        // observed 0x80A2ED88: `lfs f2,0xb0(r30)` - the sound sits at the
        // actor's own height in both arms, not at the candidate.
        let _ = w151_effect_xy(read_f32(this + 0xAC), read_f32(this + 0xB0), stage as u32, 16);
        let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(
            FN_80197F00,
            platform::read_u32(0x8042_9D5C),
            0x1D0,
            point.as_ptr() as u32,
            0,
        );
    }
}

// --- 136b.9 `0x80A2EB40` `daEnBubble_c` water probe --------------------------

/// Reports whether the point `(x, y + dy)` is in water.
///
/// The two-word position is passed to the collision scan `0x800EB930` together
/// with the actor's `+0x38F` ground kind; a scan answer of `1` returns `1`. It
/// then requires the stage object's mode byte at `+0x9002C` to be `3` and
/// returns `1` only when the water surface at `+0x8FEC4` is strictly above
/// `y + dy`.
///
/// # Original
/// - Ghidra: `FUN_80a2eb40` at `0x80A2EB40` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2eb40_FUN_80a2eb40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBubble_c` actor; `+0xAC`/`+0xB0` the probe origin and
///   `+0x38F` the ground kind byte.
/// - `dy`: the y offset added to `+0xB0` (its only caller passes `20.0`).
///
/// # Returns
/// `1` when the probe hits water, `0` otherwise.
///
/// # Side effects
/// One collision scan; no writes.
///
/// # Safety
/// `0x8042A100` and `0x80429DD0` are `main.dol` globals; the record manager and
/// the stage object must be initialised.
///
/// # Confidence
/// medium - the two stores, both gates and the strict `<` are literal; the
/// manager record layout and the two stage fields are `// inferred:` from the
/// neighbouring [`fn_80a2ec00`].
pub unsafe fn fn_80a2eb40(this: usize, dy: f32) -> u32 {
    let y = read_f32(this + 0xB0) + dy;
    let mut position = crate::platform::GuestLocal::new( [platform::read_u32(this + 0xAC), y.to_bits()]);

    let mut scratch_a = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut scratch_b = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut candidate = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let kind = call6(
        W154_FN_800EB930,
        platform::read_u32(0x8042_A100),
        position.as_mut_ptr() as u32,
        scratch_a.as_mut_ptr() as u32,
        ((candidate.as_mut_ptr() as *mut f32)) as u32,
        scratch_b.as_mut_ptr() as u32,
        platform::read_u8(this + 0x38F) as u32,
    ) as u8;

    if kind == 1 {
        return 1;
    }

    // inferred: `+0x9002C` is the stage water mode and `+0x8FEC4` the surface.
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    if platform::read_u8(stage + 0x9002C) != 3 {
        return 0;
    }
    // `fcmpo surface, y; ble -> 0`: 1 while the surface is above the probe.
    if read_f32(stage + 0x8FEC4) > read_f32(this + 0xB0) + dy {
        1
    } else {
        0
    }
}
