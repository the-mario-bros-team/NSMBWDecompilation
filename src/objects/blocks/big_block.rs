//! `daEnBigBlock_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a15c20Controller, ActUnk80a15c20ControllerVtable, ActUnk80a15c20Slot, ActUnk80a15c20SlotVtable, ActUnk80a16820Child, ActUnk80a16820ChildVtable};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnBigBlock, DaEnBlockMain, FBase};
use crate::game::layouts::{DaEnBigBlockCurrent};


/// Emits the effect that belongs to the brick's current type.
///
/// The type byte `+0x814` indexes the effect-id table `0x80B2B178`; id `6`
/// means "no effect" and returns immediately. The position used for every
/// effect is `(+0xAC, +0xB0 + 0x80B2B1B8[type], +0xB4)`.
///
/// * type `9`: ask `0x800223C0(this, 0)`; while it reports "still breaking" the
///   function returns, and once it is done the type becomes `3`;
/// * type `0x0E`: call `0x80021910(this, 3)` and return;
/// * type `0x0A`: spawn five `0x191` effects, one per `0x10` stride, and
///   return;
/// * every other type: one `0x3C` effect whose mode word is
///   `(+0x818 << 5) | 0x80B2B178[type] | (+0x819 << 31) | 0x80000`.
///
/// # Original
/// - Ghidra: `FUN_80a16410` at `0x80A16410` (300 bytes)
/// - Symbol: `daEnBigBlock_c::FUN_809B90B0()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16410_FUN_80a16410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor whose type selects the effect.
///
/// # Side effects
/// Writes `+0x814` in the type-`9` path and spawns one or five effects.
///
/// # Safety
/// `this` must be a live actor; the effect manager behind `0x80064610` must be
/// initialised.
///
/// # Confidence
/// medium - the tables and the packed mode word are literal and their contents
/// were read from the REL image; what the `0x191`/`0x3C` effect ids draw is not
/// established by the export.
pub unsafe fn da_en_big_block_fun_809_b90_b0(this: usize) {
    let brick = DaEnBigBlock::at(this).brick_type();
    if crate::game::layouts::W68Table80b2b178Record::at(crate::platform::rel(W68_TABLE_80B2B178)).entry(brick as usize) == 6 {
        return;
    }

    // observed: three floats at `r1 + 8`, whose address 0x80064610 keeps in
    // `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    position[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y()
        + crate::game::layouts::W68Table80b2b1b8Record::at(crate::platform::rel(W68_TABLE_80B2B1B8)).entry(brick as usize))
    .to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();

    if brick == 9 {
        if call2(W68_FN_800223C0, this as u32, 0) != 0 {
            return;
        }
        DaEnBigBlock::at(this).set_brick_type(3);
    } else if brick == 0x0E {
        call2(W68_FN_80021910, this as u32, 3);
        return;
    } else if brick == 0x0A {
        let mut index = 0u32;
        let mut mode = 0u32;
        while index < 5 {
            call5(
                FN_80064610,
                0x191,
                mode | 0xC,
                position.as_mut_ptr() as u32,
                0,
                0,
            );
            index += 1;
            mode += 0x10;
        }
        return;
    }

    let effect_word = (DaEnBigBlock::at(this).selection_mode() as u32) << 5
        | platform::read_u32(crate::platform::rel(W68_TABLE_80B2B178) + DaEnBigBlock::at(this).brick_type() as usize * 4)
        | (DaEnBigBlock::at(this).unk_819() as u32) << 31
        | 0x8_0000;
    call5(
        FN_80064610,
        0x3C,
        effect_word,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Per-frame handler of the brick: watches the "armed" word and the scene gate.
///
/// When the latched scene byte `+0x81A` is set and neither player mask
/// (`0x8042A078[1]` against `+0x35C`, `0x8042A078` against `+0x358`) matches,
/// the animation is stopped (`0x8007F950`) and the actor switches to
/// `0x80B6F318`. Otherwise, when the armed word `+0x810` is non-zero, the
/// break path [`decide_brick_hit_80a161b0`] runs.
///
/// # Original
/// - Ghidra: `FUN_80a16760` at `0x80A16760` (152 bytes)
/// - Symbol: `daEnBigBlock_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16760_FUN_80a16760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor.
///
/// # Side effects
/// May stop the animation at `+0x534`, switch state and run the break path.
///
/// # Safety
/// `this` must be a live actor and the two player mask words must be mapped.
///
/// # Confidence
/// high - both gates, the mask operands and the two calls are literal.
pub unsafe fn execute_state_wait_80a16760(this: usize) {
    if DaEnBigBlock::at(this).scene_latch() != 0
        && (platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & DaEnBigBlock::at(this).unk_35c() == 0
            && platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358) == 0)
    {
        call1(FN_8007F950, (this + 0x534) as u32);
        switch_state(this, crate::platform::rel(W68_STATE_80B6F318));
        return;
    }

    if DaEnBigBlock::at(this).armed() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A1_61B0u32), || decide_brick_hit_80a161b0(this));
    }
}

/// Arms and re-checks the brick when a player mask matches.
///
/// When either player mask word matches the actor's `+0x358`/`+0x35C` words the
/// actor sets `+0x810`, stops its animation, and repeats the `0x800B0FD0`
/// lookup on its spawn point: a miss switches to `0x80B6F2D8`, a hit retires the
/// actor through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a16820` at `0x80A16820` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16820_FUN_80a16820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor.
///
/// # Side effects
/// Writes `+0x810`, stops the animation at `+0x534`, then switches state or
/// retires the actor.
///
/// # Safety
/// `this` must be a live actor and the `main.dol` globals used by the lookup
/// must be mapped.
///
/// # Confidence
/// high - the masks, the two stores and the three calls are literal.
pub unsafe fn execute_state_off_disp(this: usize) {
    if platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & DaEnBigBlock::at(this).unk_35c() != 0
        || platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(this + DActor::OFFSET_UNK_358) != 0
    {
        DaEnBigBlock::at(this).set_armed(1);
        call1(FN_8007F900, (this + 0x534) as u32);
        let hit = call4_f64x2(
            W68_FN_800B0FD0,
            DaEnBigBlock::at(this).spawn_x() as f64,
            DaEnBigBlock::at(this).spawn_y() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
        ) as u16 as i16;
        if hit == 0 {
            switch_state(this, crate::platform::rel(W68_STATE_80B6F2D8));
        } else {
            call1(FN_80162510, this as u32);
        }
    }
}


/// Allocates and constructs one `big_renga_block` brick actor (size `0x820`).
///
/// Observed layout: temporary class vtable `0x80301EA8` at `+0x060`, animation
/// object at `+0x534`, final class vtable `0x80B36478`, a model block at
/// `+0x698`, a zero word at `+0x6B4` (the archive handle slot filled by
/// [`load_big_renga_model_80a160d0`]) and a five-slot container of `0x40`-byte elements at
/// `+0x6B8`.
///
/// # Original
/// - Ghidra: `FUN_80a15c20` at `0x80A15C20` (144 bytes)
/// - Symbol: `daEnBigBlock_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15c20_FUN_80a15c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates `0x820` bytes and runs four sub-object constructors, one of them a
/// five-element container (`0x802DC9A0`).
///
/// # Safety
/// The allocator, the base constructor and the container constructor must be
/// callable; the returned object must not be used before this function ends.
///
/// # Confidence
/// high - allocation size, both vtables, every offset and the container's
/// element size/count are literal.
pub unsafe fn class_init_80a15c20() -> usize {
    let base = call1(FN_801628C0, 0x820) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(W68_VT_80B36478) as u32);
        call1(FN_80069020, (base + 0x698) as u32);
        DaEnBigBlock::at(base).set_archive_handle(0);
        call5(
            FN_802DC9A0,
            (base + 0x6B8) as u32,
            FN_80169CD0 as u32,
            FN_80169D20 as u32,
            0x40,
            5,
        );
    }
    base
}

/// Applies the spawn word to a freshly constructed brick and binds its model.
///
/// The spawn word at `+0x04` is split into a type byte (bits `0..3`, stored at
/// `+0x814`; the same byte later indexes the effect table, so it is read as a
/// brick type) and a stack count (bits `4..7`, stored at `+0x815`, with a zero
/// count raised to one; the count minus one goes to `+0x816`). The start
/// position `+0xAC..+0xB4` is copied to `+0x804..+0x80C`, [`load_big_renga_model_80a160d0`]
/// binds the model, six words (`+0xDC`, `+0xE0`, `+0xE4`, `+0x7F8`, `+0x7FC`,
/// `+0x800`) are seeded with `1.0`, the collision registration `0x8007FB10`
/// runs, the word at `+0x604` becomes `0x260` and the height setter
/// `0x80021690` is called with the spawn `y`.
///
/// Four more words are cleared (`+0xD0`, `+0xD4`, `+0xD8`, `+0x320`) and `+0x324` gets
/// `12.0`. The scene byte `0x80429D19` is latched into `+0x81A`, and the
/// spawn gate decides the first state:
///
/// * gate closed (scene byte set, and neither mask test against
///   `0x80429D20`/`0x80429D24` passes): switch to `0x80B6F318`;
/// * gate open and the `0x800B0FD0` lookup returns 0: arm `+0x810`, stop the
///   animation and switch to `0x80B6F2D8`;
/// * gate open and the lookup hits: retire through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80a15cb0` at `0x80A15CB0` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a15cb0_FUN_80a15cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor created by [`class_init_80a15c20`].
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Writes roughly twenty words/bytes of the actor, binds the model, registers
/// the collision probe and may switch the actor's state or retire it.
///
/// # Safety
/// `this` must be a live brick actor; the `main.dol` globals
/// `0x80429D19`/`0x80429D20`/`0x80429D24`/`0x8042A078`/`0x8042A1C8`/`0x80429F30`
/// must be mapped.
///
/// # Confidence
/// medium - every store, mask and call is literal; the meaning of the two flag
/// words and of the `0x800B0FD0` result is inferred from the branch structure.
pub unsafe fn init_big_block_80a15cb0(this: usize) -> u32 {
    let spawn = FBase::at(this).params();
    let brick_type = (spawn & 0xF) as u8;
    let mut count = ((spawn >> 4) & 0xF) as u8;
    DaEnBigBlock::at(this).set_brick_type(brick_type);
    // observed: the nibble is stored, then a zero is overwritten with one.
    if count == 0 {
        count = 1;
    }
    DaEnBigBlock::at(this).set_stack_count(count);
    DaEnBigBlock::at(this).set_stack_remaining(count.wrapping_sub(1));

    DaEnBigBlock::at(this).set_spawn_x(DBaseActor::at(this).pos().x());
    DaEnBigBlock::at(this).set_spawn_y(DBaseActor::at(this).pos().y());
    DaEnBigBlock::at(this).set_spawn_z(DBaseActor::at(this).pos().z());
    DaEnBigBlock::at(this).set_unk_817(0);

    crate::platform::in_frame(crate::platform::rel(0x80A1_60D0u32), || load_big_renga_model_80a160d0(this));

    let one = platform::read_u32(crate::platform::rel(W68_DAT_80B2B164));
    for offset in [0xDCusize, 0xE0, 0xE4, 0x7F8, 0x7FC, 0x800] {
        platform::write_u32(this + offset, one);
    }

    call6(
        FN_8007FB10,
        (this + 0x534) as u32,
        this as u32,
        crate::platform::rel(W68_STR_80B363CC) as u32,
        3,
        DActor::at(this).layer() as u32,
        (this + 0x7F8) as u32,
    );

    DaEnBigBlock::at(this).set_unk_604(0x260);
    call2_f64(W68_FN_80021690, DBaseActor::at(this).pos().y() as f64, this as u32);

    let zero = platform::read_u32(crate::platform::rel(W68_DAT_80B2B168));
    for offset in [0xD0usize, 0xD4, 0xD8, 0x320] {
        platform::write_u32(this + offset, zero);
    }
    DActor::at(this).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W68_DAT_80B2B16C))));

    let scene = platform::read_u8(DAT_80429D19);
    DaEnBigBlock::at(this).set_scene_latch(scene);

    let gate_open = scene == 0
        || (platform::read_u32(platform::read_u32(DAT_8042A078) as usize + 4) & platform::read_u32(DAT_80429D24) != 0
            || platform::read_u32(platform::read_u32(DAT_8042A078) as usize) & platform::read_u32(DAT_80429D20) != 0);

    if gate_open {
        DaEnBigBlock::at(this).set_armed(1);
        call1(FN_8007F900, (this + 0x534) as u32);
        let hit = call4_f64x2(
            W68_FN_800B0FD0,
            DaEnBigBlock::at(this).spawn_x() as f64,
            DaEnBigBlock::at(this).spawn_y() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
        ) as u16 as i16;
        if hit == 0 {
            switch_state(this, crate::platform::rel(W68_STATE_80B6F2D8));
        } else {
            call1(FN_80162510, this as u32);
        }
    } else {
        switch_state(this, crate::platform::rel(W68_STATE_80B6F318));
    }
    1
}

/// Loads `g3d/big_renga_block.brres` and binds its five nodes.
///
/// The export opens the actor's model block at `+0x698` with `0x800690C0`, asks
/// the resource manager at `0x8042A038` for the archive (root node
/// `big_renga_block`, file `g3d/big_renga_block.brres`) and stores the handle at
/// `+0x6B4`. It then walks the five `char*` entries of `0x80B36438`
/// (`big_renga_block`, `block_break1..4`), resolves each through `0x80239E30`
/// and binds it into the `0x40`-stride element array at `+0x6B8` with
/// `0x80169D90`/`0x80064BF0`. `0x800690E0` closes the model block.
///
/// # Original
/// - Ghidra: `FUN_80a160d0` at `0x80A160D0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a160d0_FUN_80a160d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor whose model is bound.
///
/// # Side effects
/// Allocates/looks up the archive, writes `+0x6B4` and five `0x40`-byte
/// elements at `+0x6B8`.
///
/// # Safety
/// `this` must be a live actor; the model block at `+0x698` and the resource
/// manager must be valid.
///
/// # Confidence
/// high - both strings, the five-entry loop, the `0x40` stride and every call
/// are literal, and the node-name table was read from the REL image.
pub unsafe fn load_big_renga_model_80a160d0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let archive = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W68_STR_80B36468) as u32,
        crate::platform::rel(W68_STR_80B3644C) as u32,
    );
    DaEnBigBlock::at(this).set_archive_handle(archive);

    let mut holder = this + 0x6B8;
    let mut index = 0usize;
    while index < 5 {
        let mut node = crate::platform::GuestLocal::new( [0u32; 1]);
        node[0] = call2(
            FN_80239E30,
            (this + DaEnBigBlock::OFFSET_ARCHIVE_HANDLE) as u32,
            crate::game::layouts::W68Nodes80b36438Record::at(crate::platform::rel(W68_NODES_80B36438)).entry(index),
        );
        call6(
            FN_80169D90,
            holder as u32,
            node.as_mut_ptr() as u32,
            (this + 0x698) as u32,
            0x20,
            1,
            0,
        );
        call1(FN_80064BF0, holder as u32);
        holder += 0x40;
        index += 1;
    }

    call1(FN_800690E0, (this + 0x698) as u32);
}

/// Decides what a brick does when it is hit: break, vanish, or stay put.
///
/// When the "already retiring" byte `+0x67D` is set the actor plays the
/// `0x80092830` position request, the `0x800B1100` effect at its spawn point
/// and retires through `0x80162510`. Otherwise the controller object at
/// `+0x394` supplies a slot through vtable `+0x28`, whose own `+0x14` method is
/// asked whether the `0x80B6F2D8` state applies; a zero answer returns 0
/// immediately.
///
/// On a hit the two selection byte groups `+0x668..+0x66B` are collapsed into
/// `+0x81B` (the last byte that is not `0xFF` wins) for whichever of
/// `+0x67F` (selection 1) or `+0x680 == 2` (selection 2) is set. Then:
///
/// * `+0x816 == 0` (single brick): request position, run [`da_en_big_block_fun_809_b90_b0`], play
///   the `0x800B1100` effect and retire;
/// * selection 1: switch to `0x80B6F354`;
/// * selection 2: switch to `0x80B6F394`.
///
/// # Original
/// - Ghidra: `FUN_80a161b0` at `0x80A161B0` (600 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a161b0_FUN_80a161b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: brick actor that was hit.
///
/// # Returns
/// 1 when a state was entered or the actor was retired, 0 when the controller
/// query declined.
///
/// # Side effects
/// Writes `+0x818`, `+0x81B`, may call the state switch through vtable `+0xD4`
/// and may spawn an effect or retire the actor.
///
/// # Safety
/// `this`, the controller at `+0x394` and its returned slot must be live; the
/// `main.dol` globals used by the effect call must be mapped.
///
/// # Confidence
/// medium - every compare, store and call is literal; the roles of the three
/// selection bytes and of the controller method are inferred from the branch
/// structure.
pub unsafe fn decide_brick_hit_80a161b0(this: usize) -> u32 {
    if DaEnBlockMain::at(this).wall_hit_pending() != 0 {
        call4(
            FN_80092830,
            platform::read_u32(DAT_80429EE8),
            (this + DBaseActor::OFFSET_POS) as u32,
            0,
            0xFFFF_FFFF,
        );
        call5_f64x2(
            FN_800B1100,
            DaEnBigBlock::at(this).spawn_x() as f64,
            DaEnBigBlock::at(this).spawn_y() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
        call1(FN_80162510, this as u32);
        return 1;
    }

    // inferred: `+0x394` is the controller object and `+0x28` its active slot.
    let controller = this + DActorMultiState::OFFSET_STATE_MGR;
    let controller_vtable = ActUnk80a15c20Controller::at(controller).unk_0() as usize;
    let slot = call1(ActUnk80a15c20ControllerVtable::at(controller_vtable).unk_28() as usize, controller as u32) as usize;
    let slot_vtable = ActUnk80a15c20Slot::at(slot).unk_0() as usize;
    let applies = call2(
        ActUnk80a15c20SlotVtable::at(slot_vtable).unk_14() as usize,
        slot as u32,
        crate::platform::rel(W68_STATE_80B6F2D8) as u32,
    );
    if applies == 0 {
        return 0;
    }

    let mut selection = 0u32;
    if DaEnBlockMain::at(this).head_hit() != 0 {
        // observed: the export clears `+0x81B` and then overwrites it with each
        // candidate byte that is not `0xFF`, so only the last one survives.
        DaEnBigBlock::at(this).set_selected_byte(0);
        for offset in [0x668usize, 0x669, 0x66A, 0x66B] {
            let candidate = platform::read_u8(this + offset);
            if candidate != 0xFF {
                DaEnBigBlock::at(this).set_selected_byte(candidate);
            }
        }
        DaEnBigBlock::at(this).set_selection_mode(2);
        selection = 1;
    }
    if DaEnBlockMain::at(this).hit_type() == 2 {
        DaEnBigBlock::at(this).set_selected_byte(0);
        for offset in [0x668usize, 0x669, 0x66A, 0x66B] {
            let candidate = platform::read_u8(this + offset);
            if candidate != 0xFF {
                DaEnBigBlock::at(this).set_selected_byte(candidate);
            }
        }
        DaEnBigBlock::at(this).set_selection_mode(3);
        selection = 2;
    }
    if selection == 0 {
        return 0;
    }

    if DaEnBigBlock::at(this).stack_remaining() == 0 {
        call4(
            FN_80092830,
            platform::read_u32(DAT_80429EE8),
            (this + DBaseActor::OFFSET_POS) as u32,
            0,
            0xFFFF_FFFF,
        );
        crate::platform::in_frame(crate::platform::rel(0x80A1_6410u32), || da_en_big_block_fun_809_b90_b0(this));
        call5_f64x2(
            FN_800B1100,
            DaEnBigBlock::at(this).spawn_x() as f64,
            DaEnBigBlock::at(this).spawn_y() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
        call1(FN_80162510, this as u32);
    } else if selection == 1 {
        switch_state(this, crate::platform::rel(W68_STATE_80B6F354));
    } else {
        switch_state(this, crate::platform::rel(W68_STATE_80B6F394));
    }
    1
}

/// Normalises a state/name descriptor for the `0x80A16D90` block family.
///
/// Byte-for-byte the same body as [`release_object_and_free_80a15870`]; this skeleton has *two*
/// constant producers and therefore needs its own pair of normalisers.
///
/// # Original
/// - Ghidra: `FUN_80a16d90` at `0x80A16D90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16d90_FUN_80a16d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn destruct_and_free_when_flagged_80a16d90(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`destruct_and_free_when_flagged_80a16d90`].
///
/// # Original
/// - Ghidra: `FUN_80a16df0` at `0x80A16DF0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16df0_FUN_80a16df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same two calls as [`destruct_and_free_when_flagged_80a16d90`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`destruct_and_free_when_flagged_80a16d90`].
pub unsafe fn destruct_and_free_when_flagged_80a16df0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// First constant producer of the block skeleton: returns `0x80352A74`.
///
/// # Original
/// - Ghidra: `FUN_80a16e50` at `0x80A16E50` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16e50_FUN_80a16e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352A74`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80352a74_80a16e50() -> u32 {
    0x8035_2A74
}

/// Second constant producer of the block skeleton: returns `0x80352A34`.
///
/// The two constants are `0x40` bytes apart (`0x80352A74` and `0x80352A34`),
/// which is why this skeleton carries two producers and two normalisers.
///
/// # Original
/// - Ghidra: `FUN_80a16e60` at `0x80A16E60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16e60_FUN_80a16e60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352A34`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80352a34_80a16e60() -> u32 {
    0x8035_2A34
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`icicle_big_find_chain_node_before_vslot_0c_hit_80a13750`].
///
/// # Original
/// - Ghidra: `FUN_80a16f50` at `0x80A16F50` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a16f50_FUN_80a16f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn find_chain_node_80a16f50(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = DaEnBigBlockCurrent::at(current as usize).unk_30() as usize;
        let child_vtable = ActUnk80a16820Child::at(child).unk_0() as usize;
        let probe = ActUnk80a16820ChildVtable::at(child_vtable).unk_c() as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = DaEnBigBlockCurrent::at(current as usize).unk_30() as usize;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a17030` at `0x80A17030` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17030_FUN_80a17030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn compare_object_name_suffix_80a17030(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// First deleting-destructor forwarder of the block family.
///
/// # Original
/// - Ghidra: `FUN_80a170f0` at `0x80A170F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a170f0_FUN_80a170f0.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn call_interface_slot_18_80a170f0(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`call_interface_slot_18_80a170f0`].
///
/// # Original
/// - Ghidra: `FUN_80a17120` at `0x80A17120` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a17120_FUN_80a17120.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn call_interface_slot_24_80a17120(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
