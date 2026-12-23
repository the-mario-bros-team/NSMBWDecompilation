//! `daEnLiftRemoconTrpln_c`: 7 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80ab9a30Record};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DActorMultiState, DEn};
use crate::game::layouts::{DaEnLiftRemoconTrpln, FBase};
use crate::game::layouts::{DaEnLiftRemoconTrplnNode, DaEnLiftRemoconTrplnRecord};


/// Allocates the `0x548`-byte `lift_trampoline` actor and installs class
/// vtable `0x80B56980`.
///
/// The body is the usual four-layer setup: allocation, base constructor, the
/// `+0x394` model block, the `+0x3B4` model holder, the `+0x3F4` animation
/// holder (vtable `0x80B330E0`), the `+0x42C`/`+0x438` owner interface and the
/// `+0x458` animator block.
///
/// # Original
/// - Ghidra: `FUN_80ab9a30` at `0x80AB9A30` (192 bytes)
/// - Symbol: `daEnLiftRemoconTrpln_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9a30_FUN_80ab9a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x548` bytes and initialises five embedded blocks.
///
/// # Safety
/// The allocator and every initialiser it calls must be callable.
///
/// # Confidence
/// high - the size, the vtable and all the stores are literal.
pub unsafe fn class_init_80ab9a30() -> usize {
    let object = call1(FN_801628C0, 0x548) as usize;
    if object != 0 {
        call1(FN_80064110, object as u32);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(W101_VT_80B56980));
        call1(FN_80069020, (object + 0x394) as u32);
        DaEnLiftRemoconTrpln::at(object).set_archive(0);
        call1(FN_80169CD0, (object + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32);
        call1(FN_80168D10, (object + DaEnLiftRemoconTrpln::OFFSET_UNK_3F4) as u32);
        DaEnLiftRemoconTrpln::at(object).set_unk_3f4(crate::platform::rel(W101_VT_80B330E0));
        DaEnLiftRemoconTrpln::at(object).set_unk_42c(W101_WORD_803295D8);
        DaEnLiftRemoconTrpln::at(object).set_unk_430(0);
        DaEnLiftRemoconTrpln::at(object).set_unk_434(0);
        call1(FN_8016A5E0, (object + 0x438) as u32);
        DaEnLiftRemoconTrpln::at(object).set_unk_42c(W101_WORD_80329548);
        DaEnLiftRemoconTrpln::at(object).set_unk_454(0);
        call1(FN_8007F7A0, (object + 0x458) as u32);
    }
    object
}

/// Binds one of the two `lift_trampoline` records to the `+0x394` model block.
///
/// `record` is a twelve-byte `{model name, node name, extent}` entry of the
/// table at `0x80B2FF20`: `lift_trampoline`/`ridden` (extent `64.0`) or
/// `lift_trampoline_long`/`ridden_long` (extent `128.0`). The archive
/// `g3d/lift_trampoline.brres` is opened, the named model is bound through
/// `0x80169D90` with holder id `0x23`, the node name is cached at `+0x540`,
/// and two animation/clip pairs are attached to the `+0x3F4` and `+0x42C`
/// holders.
///
/// # Original
/// - Ghidra: `FUN_80ab9c10` at `0x80AB9C10` (356 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9c10_FUN_80ab9c10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x548`-byte `lift_trampoline` actor.
/// - `record`: twelve-byte record of the `0x80B2FF20` table.
///
/// # Side effects
/// Allocates the archive, writes `+0x3B0`, `+0x540` and the two holder blocks.
///
/// # Safety
/// The four holders must be constructed and `record` readable for twelve bytes.
///
/// # Confidence
/// high - every call, holder id and store is explicit; only the record layout
/// is inferred from the three words the body consumes.
pub unsafe fn bind_trampoline_model_80ab9c10(actor: usize, record: usize) {
    call5(
        FN_800690C0,
        (actor + DActorMultiState::OFFSET_STATE_MGR) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );

    let archive = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W101_STR_80B56970) as u32,
        crate::platform::rel(W101_STR_80B56954) as u32,
    );
    DaEnLiftRemoconTrpln::at(actor).set_archive(archive);

    let mut model = crate::platform::GuestLocal::new( [call2(
        FN_80239E30,
        (actor + DaEnLiftRemoconTrpln::OFFSET_ARCHIVE) as u32,
        ActUnk80ab9a30Record::at(record).unk_0(),
    )]);
    call6(
        FN_80169D90,
        (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32,
        model.as_mut_ptr() as u32,
        (actor + DActorMultiState::OFFSET_STATE_MGR) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32);

    let node = DaEnLiftRemoconTrplnRecord::at(record).unk_4();
    DaEnLiftRemoconTrpln::at(actor).set_node_name(node);

    let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (actor + DaEnLiftRemoconTrpln::OFFSET_ARCHIVE) as u32, node)]);
    call5(
        FN_801650D0,
        (actor + 0x3F4) as u32,
        model.as_mut_ptr() as u32,
        clip.as_mut_ptr() as u32,
        (actor + DActorMultiState::OFFSET_STATE_MGR) as u32,
        0,
    );
    call4(
        FN_801651F0,
        (actor + 0x3F4) as u32,
        (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );

    let mut second = crate::platform::GuestLocal::new( [call2(FN_8023A200, (actor + DaEnLiftRemoconTrpln::OFFSET_ARCHIVE) as u32, node)]);
    let mut node_pair = crate::platform::GuestLocal::new( [model[0], second[0]]);
    call6(
        FN_80166830,
        (actor + DEn::OFFSET_DEATH_UNK_42C) as u32,
        node_pair.as_mut_ptr() as u32,
        second.as_mut_ptr() as u32,
        (actor + DActorMultiState::OFFSET_STATE_MGR) as u32,
        0,
        1,
    );
    call5(
        FN_80166BD0,
        (actor + DEn::OFFSET_DEATH_UNK_42C) as u32,
        (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32,
        second.as_mut_ptr() as u32,
        0,
        1,
    );
    call1(FN_800690E0, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
}

/// Rebuilds and commits the actor's render matrix from its position, then
/// updates the attached node pair.
///
/// `0x8006CED0` snapshots the world position into three floats, the three
/// halfwords at `+0x100..+0x104` are copied into a rotation triple, and
/// `0x80064AF0` folds both into the matrix at `+0x7C`. The matrix is copied
/// into the `+0x3B4` holder, the holder's `+0xDC` local matrix is refreshed and
/// its virtual slot `+0x14` is called.
///
/// # Original
/// - Ghidra: `FUN_80ab9f10` at `0x80AB9F10` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9f10_FUN_80ab9f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x548`-byte `lift_trampoline` actor.
///
/// # Returns
/// The literal `1`.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the holder state.
///
/// # Safety
/// The model holder at `+0x3B4` and its vtable must be valid.
///
/// # Confidence
/// high - all six calls and the three rotation reads are literal; only the
/// snapshot helper's output layout is inferred from the `float` array.
pub unsafe fn update_trampoline_matrix_80ab9f10(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(FN_8006CED0, position.as_mut_ptr() as u32, actor as u32);

    let rotation = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        read_f32(position.as_ptr() as usize) as f64,
        read_f32(position.as_ptr() as usize + 4) as f64,
        read_f32(position.as_ptr() as usize + 8) as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    call2(FN_8016A170, (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);

    // `lwz r12,0x3B4(r31)`: the holder is embedded; its first word is the
    // vtable.
    let vtable = DaEnLiftRemoconTrpln::at(actor).model_holder() as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + DaEnLiftRemoconTrpln::OFFSET_MODEL_HOLDER) as u32,
    );
    1
}

/// Single-call frame tail: advances the animator block at `+0x458`.
///
/// # Original
/// - Ghidra: `FUN_80ab9fb0` at `0x80AB9FB0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9fb0_FUN_80ab9fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x548`-byte `lift_trampoline` actor.
///
/// # Returns
/// The literal `1`.
///
/// # Side effects
/// Steps the `+0x458` animator.
///
/// # Safety
/// The animator block must be initialised.
///
/// # Confidence
/// high - the single call and the return value are literal.
pub unsafe fn forward_to_d_bg_ctr_release_80ab9fb0(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + DEn::OFFSET_UNK_458) as u32);
    1
}

/// Builds the four-bit "occupied player" mask from the `+0x464` actor list.
///
/// Walks the `+0x6C` chain, ignores entries without an owner or with a
/// `+0x38C` byte other than `1`, and asks each remaining owner for its player
/// index through the class vtable slot `+0x6C`. The returned byte is used as
/// the bit position when it is below `4`.
///
/// # Original
/// - Ghidra: `FUN_80ab9fe0` at `0x80AB9FE0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9fe0_FUN_80ab9fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x548`-byte `lift_trampoline` actor.
///
/// # Returns
/// Bit *n* set when player *n* is recorded by the list.
///
/// # Side effects
/// Virtual calls only.
///
/// # Safety
/// Every list node and owner vtable must be readable.
///
/// # Confidence
/// medium - the list walk and the mask are literal; the meaning of the
/// virtual `+0x6C` byte is inferred from its `0..4` range.
pub unsafe fn compute_trampoline_occupied_mask_80ab9fe0(actor: usize) -> u32 {
    let mut mask = 0u32;
    let mut node = DEn::at(actor).boyo_scale().x().to_bits() as usize;
    while node != 0 {
        let owner = DaEnLiftRemoconTrplnNode::at(node).unk_4() as usize;
        if owner != 0 && DActor::at(owner).kind() == 1 {
            let vtable = platform::read_u32(owner + DBase::OFFSET_VPTR) as usize;
            let get_index = platform::read_u32(vtable + 0x6C) as usize;
            // observed: r3 = owner at the `bctrl`.
            let slot = platform::read_u8(call1(get_index, owner as u32) as usize);
            if (slot as u32) < 4 {
                mask |= 1 << slot;
            }
        }
        node = DaEnLiftRemoconTrplnNode::at(node).unk_6c() as usize;
    }
    mask
}

/// Initialises the short or long `lift_trampoline` variant and installs its
/// layer animator.
///
/// # Original
/// - Ghidra: `FUN_80ab9af0` at `0x80AB9AF0` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9af0_FUN_80ab9af0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the lift actor; bit 12 of the flag word at `+4` selects the
///   `lift_trampoline` or `lift_trampoline_long` record, the nibble at bits
///   8-11 seeds the `+0x53C` reciprocal.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Clears `+0xB4`, binds the 12-byte record through `0x80AB9C10`, writes the
/// `+0x318..+0x324` quad, the six `+0xD0..+0xE4` extent words and `+0x53C`,
/// then installs and releases the `+0x458` layer block.
///
/// # Safety
/// The actor, its `+0x458` layer slot and the record selected by `+4` must be
/// live; `0x80AB9C10` dereferences the record strings.
///
/// # Confidence
/// high - every store, the bit-12/bit-8 extraction, the `1/240`-style
/// reciprocal and all three calls are literal in the export and in the raw
/// words (the four `0x8007FA40` floats are `lfs` loads).
pub unsafe fn init_trampoline_variant_80ab9af0(this: usize) -> u32 {
    DBaseActor::at(this).pos().set_z(read_f32(crate::platform::rel(W133_DAT_80B2FF50)));

    // observed: `rlwinm r0,r0,20,31,31` extracts bit 12 of the flag word.
    let entry = crate::platform::rel(W133_TABLE_80B2FF20) + ((FBase::at(this).params() >> 12) & 1) as usize * 0x0C;
    call2(crate::platform::rel(W133_FN_80AB9C10), this as u32, entry as u32);

    let scale = read_f32(entry + 8); // 64.0 or 128.0
    let zero = read_f32(crate::platform::rel(W133_DAT_80B2FF50));
    let one = read_f32(crate::platform::rel(W133_DAT_80B2FF64));

    // observed: the store order is +0x320, +0x324, +0x318, +0x31C.
    DActor::at(this).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2FF58))));
    DActor::at(this).visible_offset().set_y(zero);
    DActor::at(this).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2FF5C))));
    DActor::at(this).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2FF60))));
    DBaseActor::at(this).center_offset().set_x(read_f32(crate::platform::rel(W133_DAT_80B2FF54)) * scale);
    DBaseActor::at(this).center_offset().set_y(zero);
    DBaseActor::at(this).center_offset().set_z(zero);
    DBaseActor::at(this).scale().set_x(one);
    DBaseActor::at(this).scale().set_y(one);
    DBaseActor::at(this).scale().set_z(one);

    // observed: `rlwinm. r3,r0,24,28,31` is `(flag >> 8) & 0xF`.
    let nibble = (FBase::at(this).params() >> 8) & 0xF;
    if nibble == 0 {
        DaEnLiftRemoconTrpln::at(this).set_impulse_scale(read_f32(crate::platform::rel(W133_DAT_80B2FF54)));
    } else {
        DaEnLiftRemoconTrpln::at(this).set_impulse_scale(one / (nibble as f32));
    }

    call12_f64x4(
        W133_FN_8007FA40,
        read_f32(crate::platform::rel(W133_DAT_80B2FF50)) as f64,
        read_f32(crate::platform::rel(W133_DAT_80B2FF68)) as f64,
        scale as f64,
        read_f32(crate::platform::rel(W133_DAT_80B2FF6C)) as f64,
        (this + DEn::OFFSET_UNK_458) as u32,
        this as u32,
        0,
        0,
        0,
        3,
        0,
        0,
    );
    call1(W132_FN_8007F900, (this + DEn::OFFSET_UNK_458) as u32);
    1
}

// --- 124j. hit-response splash --------------------------------------------

/// Pushes a directional hit-response impulse at `other`.
///
/// With a non-null `other`, the impulse magnitude `5.2` and the x argument
/// `other.range_scale * this.scale` give an `atan2_16` direction; the cosine and
/// sine of that direction scale the magnitude. The position is copied to a
/// vector, cue `0x706` plays, and `other`'s vtable slot `0x3FC` receives
/// `f1 = s + 0.5*(5.2 - s)` (the half-way point between the impulse and its
/// mirror) and `f2 = c`, plus the three words `1, 1, 0`.
///
/// # Original
/// - Ghidra: `FUN_80aba080` at `0x80ABA080` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aba080_FUN_80aba080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the responding actor; `+0x0AC/0x0B0/0x0B4` the position and
///   `+0x53C` the source scale.
/// - `other`: the actor receiving the impulse; `+0xE8` is its range scale and
///   `+0x60` its vtable. `0` returns immediately.
///
/// # Side effects
/// Plays cue `0x706` at the actor position and calls `other`'s vtable.
///
/// # Safety
/// `other`'s vtable slot `0x3FC` must be a valid five-argument handler and the
/// `0x80429D60` system pointer must be live.
///
/// # Confidence
/// high - the `5.2`/`0.5`/`1/256` constants, the atan2 argument order and the
/// blend arithmetic are literal.
pub unsafe fn push_trampoline_impulse_80aba080(this: usize, other: usize) {
    if other == 0 {
        return;
    }
    let mag = read_f32(crate::platform::rel(W142_TABLE_80B2FF20) + 0x28);
    let x = DaEnLiftRemoconTrpln::at(this).impulse_scale() * DBaseActor::at(other).speed().x();
    let ang = w141_angle16(
        mag as f64,
        (read_f32(crate::platform::rel(W142_TABLE_80B2FF20) + 0x30) + x) as f64,
    );
    let theta = (ang as u16) as f32 * read_f32(crate::platform::rel(W142_TABLE_80B2FF20) + 0x58);
    let c = mag * w141_cos16(theta);
    let s = mag * w141_sin16(theta);

    let mut pos = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(FN_8006A4B0, pos.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
    let _ = call4(FN_80198C30, platform::read_u32(W142_PTR_80429D60), 0x706, pos.as_mut_ptr() as u32, 0);

    let blend = s + read_f32(crate::platform::rel(W142_TABLE_80B2FF20) + 0x34) * (mag - s);
    let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
    let entry = platform::read_u32(vtable + 0x3FC) as usize;
    let f = crate::platform::guest_fn!(entry, fn(u32, u32, u32, u32, f32, f32));
    f(other as u32, 1, 1, 0, blend, c);
}
