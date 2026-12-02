//! `daEnBubble_c`: 19 functions.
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
            let truncated = speed as u32;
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


/// Releases the actor's `+0x544` holder through its `+0x14` slot and reports
/// success.
///
/// # Original
/// - Ghidra: `FUN_80a30cb0` at `0x80A30CB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30cb0_FUN_80a30cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the holder lives at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls holder vtable slot `+0x14`.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x14` slot.
///
/// # Confidence
/// medium - the slot load and the constant return are literal. Ghidra prints
/// the indirect call without arguments, so the holder address is supplied as
/// the receiver here, as its sibling [`fn_80a3ca30`] does for slot `+0x10`.
pub unsafe fn fn_80a30cb0(this: usize) -> u32 {
    let vtable = platform::read_u32(this + 0x544) as usize;
    let slot = platform::read_u32(vtable + 0x14) as usize;
    call1(slot, (this + 0x544) as u32);
    1
}

/// Releases the `+0x544` holder when the scene handle at `+0x538` changed.
///
/// # Original
/// - Ghidra: `FUN_80a30ce0` at `0x80A30CE0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a30ce0_FUN_80a30ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; owner word at `+0x538`, holder at `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// May run holder slot `+0x10` on the holder.
///
/// # Safety
/// `+0x544` must hold an object with a callable `+0x10` slot.
///
/// # Confidence
/// medium - the compare, the slot and the argument are literal; the global
/// `0x8016A5D0` is used identically by [`fn_80a3ca30`], which names it a scene
/// handle.
pub unsafe fn fn_80a30ce0(this: usize) -> u32 {
    let owner = call0_ret_u32(0x8016_A5D0);
    if platform::read_u32(this + 0x538) != owner {
        let vtable = platform::read_u32(this + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x10) as usize,
            (this + 0x544) as u32,
        );
    }
    1
}

/// Rebuilds the `+0x7C` matrix from the actor position and rotation, then
/// hands it to the `+0x544` holder.
///
/// # Original
/// - Ghidra: `FUN_80a31190` at `0x80A31190` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31190_FUN_80a31190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; position `+0xAC..+0xB4`, rotation `+0x100..+0x104`,
///   matrix at `+0x7C`, holder at `+0x544`.
///
/// # Side effects
/// Builds a 3-float position and 3-halfword rotation block, calls the
/// `0x80064AF0` transform builder and `0x801C0BD0`, feeds the three angles
/// through `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, then applies the matrix and
/// the `+0xDC` offset to the holder.
///
/// # Safety
/// `this` and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - the six loads, the transform call, the three angle setters and the
/// three holder calls are literal; the `+0x7C` block is named a matrix from
/// its address shape and the `0x801C0BD0` use.
pub unsafe fn fn_80a31190(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(this + 0xAC),
        read_f32(this + 0xB0),
        read_f32(this + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    // observed: the three angles are copied to separate stack slots before
    // `0x80064AF0` runs, so the builder cannot clobber them here.
    let heading = rotation[0];
    let pitch = rotation[1];
    let roll = rotation[2];
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    let mut pitch_block = crate::platform::GuestLocal::new( [pitch]);
    call2(
        FN_8016EDD0,
        (this + 0x7C) as u32,
        pitch_block.as_mut_ptr() as u32,
    );
    let mut heading_block = crate::platform::GuestLocal::new( [heading]);
    call2(
        FN_8016ECB0,
        (this + 0x7C) as u32,
        heading_block.as_mut_ptr() as u32,
    );
    let mut roll_block = crate::platform::GuestLocal::new( [roll]);
    call2(
        FN_8016EEF0,
        (this + 0x7C) as u32,
        roll_block.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, (this + 0x544) as u32, 0);
}

/// Binds the `houdai_ball` model and clip to the actor's holder chain.
///
/// # Original
/// - Ghidra: `FUN_80a313c0` at `0x80A313C0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a313c0_FUN_80a313c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model holder `+0x524`, resource `+0x540`, animation
///   holder `+0x544`.
///
/// # Side effects
/// Resets the model holder, loads `g3d/houdai_ball.brres` under the name
/// `houdai_ball`, installs the model, binds its `0x20`-byte record and
/// finishes both holder setups.
///
/// # Safety
/// `this` and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - every string, size and call argument is literal; the class that owns
/// the binder is not printed, so it is named by its model only.
pub unsafe fn fn_80a313c0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(EN87_STR_80B3CB3C) as u32,
        crate::platform::rel(EN87_STR_80B3CB24) as u32,
    );
    platform::write_u32(this + 0x540, resource);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(EN87_STR_80B3CB3C) as u32);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        record.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x544) as u32);
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Normaliser of the `obj_door_shiroboss` state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a31800` at `0x80A31800` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31800_FUN_80a31800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value runs the second callback.
///
/// # Returns
/// The same `descriptor`, as a word.
///
/// # Side effects
/// Resets the name fields through `0x8015F800` and may free through
/// `0x802B9280`.
///
/// # Safety
/// `descriptor` must be writable when non-zero.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal; the
/// body is the same skeleton as [`fn_80a35b10`].
pub unsafe fn fn_80a31800(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Deleting-destructor forwarder; the first of this block's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80a31920` at `0x80A31920` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31920_FUN_80a31920.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a31920(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80a31920`].
///
/// # Original
/// - Ghidra: `FUN_80a31950` at `0x80A31950` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31950_FUN_80a31950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// medium - byte-identical to [`fn_80a31920`]; the hidden operand is not
/// modelled.
pub unsafe fn fn_80a31950(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x24);
}

/// Binds the `env_underwater` / `wmy_ef_bubble` model pair and seeds the
/// emitter state block.
///
/// # Original
/// - Ghidra: `FUN_80a2fd40` at `0x80A2FD40` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fd40_FUN_80a2fd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` the model holder, `+0x540` the loaded model,
///   `+0x544` the model record, `+0x6910` the twelve-word emitter block and
///   `+0x6940`/`+0x6944` the two node slots.
///
/// # Returns
/// `1` on the normal path.
///
/// # Side effects
/// Resets and fills the model holder, writes the 12 `-999999.0` sentinels,
/// releases the holder and dispatches the `+0x60` slot `+0x20`.
///
/// # Safety
/// The archive manager at `0x8042A038` and the actor's class vtable must be
/// live.
///
/// # Confidence
/// high - every string, offset, argument and the `off != 0` self-relative arm
/// are literal in the export.
pub unsafe fn fn_80a2fd40(this: usize) -> u32 {
    call1(W132_FN_8005F900, 0);

    call5(
        W132_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W132_WORD_80377C48),
        0,
        0x20,
    );

    let model = call3(
        W132_FN_800DF180,
        platform::read_u32(W132_PTR_8042A038) + 4,
        crate::platform::rel(W132_STR_ENV_UNDERWATER),
        crate::platform::rel(W132_STR_G3D_ENV_UNDERWATER),
    );
    platform::write_u32(this + 0x540, model);

    let handle = crate::platform::GuestLocal::new( call2(W132_FN_80239F20, (this + 0x540) as u32, crate::platform::rel(W132_STR_WMY_EF_BUBBLE)));
    call5(
        W132_FN_800099D0,
        (this + 0x544) as u32,
        ((handle.as_ptr() as *const u32)) as u32,
        0xFFFF_FFFF,
        0x84,
        (this + 0x524) as u32,
    );

    let mut node = crate::platform::GuestLocal::new( call2(W132_FN_80239E30, (this + 0x540) as u32, crate::platform::rel(W132_STR_EF_BUBBLE)));
    let accessor = call2(
        W132_FN_8023B800,
        ((node.as_mut_ptr() as *mut u32)) as u32,
        0,
    );
    // 0x80A2FDF0: the `+0x3C` word is a self-relative offset, not a null test.
    let offset = platform::read_u32(accessor as usize + 0x3C);
    let base = if offset != 0 {
        accessor.wrapping_add(offset)
    } else {
        0
    };
    let mut slot = crate::platform::GuestLocal::new( base + 0x20);
    call3(
        W132_FN_8023D300,
        ((slot.as_ptr() as *const u32)) as u32,
        1,
        (this + 0x6940) as u32,
    );
    call3(
        W132_FN_8023D300,
        ((slot.as_ptr() as *const u32)) as u32,
        2,
        (this + 0x6944) as u32,
    );

    let sentinel = read_f32(crate::platform::rel(W132_DAT_80B2BD54));
    for index in 0..12 {
        write_f32(this + 0x6910 + index * 4, sentinel);
    }

    call1(W132_FN_800690E0, (this + 0x524) as u32);
    let _ = w144_actor_vcall(this as u32, 0x20);
    1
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

// --- 132b.11 `0x80A2FA30` 0x6950-byte actor constructor ---------------------

/// Allocates and constructs the `0x6950`-byte actor with five count-500 arrays.
///
/// The allocation is `fn_801628c0(0x6950)`; the base constructor `0x80094E80`
/// runs, vtable `0x80B3C838` is installed at `+0x60`, the `+0x524` sub-object is
/// initialised by `0x80069020`, `+0x540` is cleared, the `+0x544` owner is
/// initialised by `0x8016A010` and then carries vtable `0x80B3CAB8`. Six
/// `__construct_array` calls tile the rest of the allocation: two `stride 8`
/// arrays of 500, two `stride 4` arrays of 500, one `stride 12` array of 500 and
/// one `stride 12` array of 4.
///
/// # Original
/// - Ghidra: `FUN_80a2fa30` at `0x80A2FA30` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2fa30_FUN_80a2fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constructed actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates `0x6950` bytes, writes three vtable/owner words and constructs six
/// element arrays (four destructors and two element constructors are invoked).
///
/// # Safety
/// The allocator, the base constructor and all six descriptors must be valid.
///
/// # Confidence
/// high - the size, both vtable words and every descriptor (stride, count,
/// constructor, destructor) are literal; the class identity beyond the two
/// vtable words is not recorded in this repo.
pub unsafe fn fn_80a2fa30() -> usize {
    let base = call1(FN_801628C0, 0x6950) as usize;
    if base == 0 {
        return 0;
    }
    // observed: r3 still holds `base` at the call site; the export prints the
    // base constructor as argument-less.
    call1(FN_80094E80, base as u32);
    platform::write_u32(base + 0x60, crate::platform::rel(0x80B3_C838));
    call1(FN_80069020, (base + 0x524) as u32);
    platform::write_u32(base + 0x540, 0);
    call1(FN_8016A010, (base + 0x544) as u32);
    platform::write_u32(base + 0x544, crate::platform::rel(0x80B3_CAB8));

    call5(FN_802DC9A0, (base + 0x56C) as u32, crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(FN_802DC9A0, (base + 0x150C) as u32, crate::platform::rel(0x80A2_FC30), crate::platform::rel(0x80A0_0240), 8, 500);
    call5(FN_802DC9A0, (base + 0x2C7C) as u32, crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(FN_802DC9A0, (base + 0x344C) as u32, crate::platform::rel(0x80A2_FC40), crate::platform::rel(0x80A2_2AE0), 4, 500);
    call5(FN_802DC9A0, (base + 0x4BBC) as u32, crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 500);
    call5(FN_802DC9A0, (base + 0x6910) as u32, crate::platform::rel(0x80A2_FC50), crate::platform::rel(0x80A0_0200), 12, 4);
    base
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
    interface_call(param_1 as usize, param_2, 0x18);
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
    interface_call(param_1 as usize, param_2, 0x24);
}
