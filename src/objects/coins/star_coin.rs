//! `daEnStarCoin_c`: 24 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80b06a50Class, ActUnk80b06a50PlayerClass, ActUnk80b06a50SlotPtr, ActUnk80b06a50Source};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnStarCoin};
use crate::game::layouts::{DBgParameter, DaEnStarCoinCollectible, DaEnStarCoinFound, DaEnStarCoinTarget, DaPlBase, Unk8042A1C8};
use crate::game::layouts::{DaEnStarCoinBlock, DaEnStarCoinOther, DaEnStarCoinOwnPosition, DaEnStarCoinPair};


/// Binds the collectible to the first matching class object and enters the
/// collect state.
///
/// # Original
/// - Ghidra: `FUN_80b07ce0` at `0x80B07CE0` (100 bytes)
/// - Symbol: `daEnStarCoin_c::executeState_SearchID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07ce0_FUN_80b07ce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Stores the discovered object, re-places the actor and switches the class
/// `+0xD4` slot to `0x80B786C8`.
///
/// # Safety
/// `this` and the class object must be live.
///
/// # Confidence
/// high - the three calls and the state switch are literal.
pub unsafe fn execute_state_search_id_80b07ce0(this: usize) {
    let target = crate::platform::in_frame(crate::platform::rel(0x80B0_71E0u32), || find_star_partner_80b071e0(this));
    if target != 0 {
        copy_source_word_to_unk_6c8_80b07240(this, target);
        crate::platform::in_frame(crate::platform::rel(0x80B0_7250u32), || place_star_beside_target_80b07250(this));
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            DBaseActor::at(class).center_offset().y().to_bits() as usize,
            this as u32,
            crate::platform::rel(EN82_NAME_80B786C8),
        );
    }
}

/// Three-way frame step of the collectible.
///
/// The state word `+0x6C0` selects the branch. State `0` runs the base steps
/// and retires once the vertical speed falls below both `0x80B31B7C` and
/// `0x80B31BAC`. State `1` counts `+0x6BA` down and retires at zero. Every
/// other value either runs the base step or ramps `+0xEC` towards `+0xF8`, then
/// probes the floor with [`test_star_overlap_80b07c20`] and retires on contact.
///
/// The heading `+0x102` is advanced by `7000` on every path.
///
/// # Original
/// - Ghidra: `FUN_80b07ed0` at `0x80B07ED0` (328 bytes)
/// - Symbol: `daEnStarCoin_c::executeState_DemoDown()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07ed0_FUN_80b07ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Advances `+0x102`, may write `+0xEC`, clears `+0x6BE` and retires the actor.
///
/// # Safety
/// The `+0x1EC` controller and the stage object must be valid.
///
/// # Confidence
/// high - the three branches, every constant and both retire sites are
/// literal.
pub unsafe fn execute_state_demo_down(this: usize) {
    let heading = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16).wrapping_add(7000);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((heading) as i16);

    let state = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c0();
    if state == 0 {
        call1(EN82_FN_8006CDE0, this as u32);
        call1(EN82_FN_800955F0, this as u32);
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(EN82_DAT_80B31B7C))
            && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(EN82_DAT_80B31BAC))
        {
            call1(EN82_FN_80162510, this as u32);
        }
    } else if state == 1 {
        let timer = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6ba();
        if timer != 0 {
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6ba(timer.wrapping_sub(1));
        }
        if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6ba() == 0 {
            call1(EN82_FN_80162510, this as u32);
        }
    } else {
        if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c3() == 0 {
            call1(EN82_FN_8006CDE0, this as u32);
        } else {
            let limit = crate::game::layouts::DBaseActor::at(this as usize).speed_target().y();
            let mut speed =
                // observed: `lfd` (the double 0.4375 at 0x80B31BB0) / `fadd` / `frsp`.
                (read_f64(crate::platform::rel(EN82_DAT_80B31BB0)) + crate::game::layouts::DBaseActor::at(this as usize).speed().y() as f64) as f32;
            if limit < speed {
                speed = limit;
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(speed);
        }
        call1(EN82_FN_800955F0, this as u32);

        let mut block = crate::platform::GuestLocal::new( [0u32; 4]);
        block[0] = crate::game::layouts::DActor::at(this as usize).visible_offset().x().to_bits();
        block[1] = crate::game::layouts::DActor::at(this as usize).visible_offset().y().to_bits();
        block[2] = (read_f32(crate::platform::rel(EN82_DAT_80B31BB8)) * crate::game::layouts::DActor::at(this as usize).visible_size().x()).to_bits();
        block[3] = platform::read_u32(crate::platform::rel(EN82_DAT_80B31BBC));

        if test_star_overlap_80b07c20(this as u32, this + DBaseActor::OFFSET_POS, block.as_ptr() as usize) {
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6be(0);
            call1(EN82_FN_80162510, this as u32);
        }
    }
}

/// Installs the `+0x1EC` controller and seeds the seven motion words.
///
/// # Original
/// - Ghidra: `FUN_80b08020` at `0x80B08020` (128 bytes)
/// - Symbol: `daEnStarCoin_c::initializeState_WaitDown()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08020_FUN_80b08020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Installs `+0x1EC` from `0x80B31AD8` and writes `+0xE8`, `+0xEC`, `+0xF0`,
/// `+0xF4`, `+0xF8`, `+0xFC` and `+0x114`.
///
/// # Safety
/// The controller block and the actor must be writable.
///
/// # Confidence
/// high - the install call and all seven stores are literal.
pub unsafe fn initialize_state_wait_down_80b08020(this: usize) {
    call5(
        EN82_FN_8006D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        crate::platform::rel(EN82_DAT_80B31AD8) as u32,
        0,
        0,
    );
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC0))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BA4))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B98))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC4))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
}

/// Frame step of the ladder state: the base pair, a four-frame speed ladder
/// and the heading restore.
///
/// Whenever `0x80096F60` reports a carrier, `+0xEC` is reset to the idle word
/// and the index at `+0x694` is advanced through the four-word table
/// `0x80B31BC8..0x80B31BD4`. The original only tests `+0x694 < 3`.
///
/// # Original
/// - Ghidra: `FUN_80b080b0` at `0x80B080B0` (176 bytes)
/// - Symbol: `daEnStarCoin_c::executeState_WaitDown()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b080b0_FUN_80b080b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Writes `+0xEC`, `+0x694` and `+0x102`, and runs the shared frame handler.
///
/// # Safety
/// The `+0x1EC` controller must be valid.
///
/// # Confidence
/// high - the table, the counter and every store are literal.
pub unsafe fn execute_state_wait_down_80b080b0(this: usize) {
    call1(EN82_FN_8006CDE0, this as u32);
    call1(EN82_FN_800955F0, this as u32);
    if call1(EN82_FN_80096F60, this as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN82_DAT_80B31B7C))));
        let index = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_694();
        if index < 3 {
            let next = index + 1;
            let table = crate::platform::GuestLocal::at_frame(8, [
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BC8)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BCC)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BD0)),
                platform::read_u32(crate::platform::rel(EN82_DAT_80B31BD4)),
            ]);
            let address = (table.as_ptr() as u32).wrapping_add((next as u32) << 2);
            let chosen = platform::read_u32(address as usize);
            crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_694(next);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(chosen));
        }
    }
    crate::platform::in_frame(crate::platform::rel(0x80B0_7880u32), || collect_star_if_claimed_80b07880(this));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(EN82_DAT_80429E82)) as i16);
}

/// Glides the actor onto the ground surface and levels its pitch.
///
/// The frame prelude `0x80B07880` runs first (plus the state-2 step when
/// `+0x690 == 2`). With the glide flag `+0x6B4` set and the actor at or below
/// the surface minus `8.0`, the body drifts x by the camera word at
/// `*0x8042A100 + 0x8C0`, advances the phase `+0x6B8` by `0x400` and sets y to
/// `(surface - 4.0) + 4.0 * sin(phase)`, where the surface is the reference
/// height minus `8.0`. The pitch `+0x102` is then forced to the global
/// `0x80429E82`.
///
/// # Original
/// - Ghidra: `FUN_80b07d70` at `0x80B07D70` (252 bytes)
/// - Symbol: `daEnStarCoin_c::executeState_GetWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07d70_FUN_80b07d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x690` the state, `+0x6B4` the glide flag,
///   `+0x6B8` the `s16` phase, `+0x0AC/0x0B0/0x0B4` the position and `+0x102`
///   the `s16` pitch.
///
/// # Side effects
/// Writes x, y, `+0x6B8` and `+0x102`; calls `0x80B07880`, `0x80B07250` and
/// `0x80237BD0`.
///
/// # Safety
/// The `0x80429DD0`/`0x8042A100` globals must be mapped.
///
/// # Confidence
/// medium - the gate, the `0x400` step, the `4.0` amplitude and the `1/256`
/// pre-scale are literal; the two untranslated preludes are called by analysis
/// address and their internal behaviour is unknown.
pub unsafe fn execute_state_get_wait(this: usize) {
    let _ = call1(crate::platform::rel(W142_FN_80B07880), this as u32);
    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_690() == 2 {
        let _ = call1(crate::platform::rel(W142_FN_80B07250), this as u32);
    }

    let surface = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FE_C4)
        - read_f32(crate::platform::rel(W142_F32_80B31B68));
    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6b4() != 0 && crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= surface {
        let target = surface - read_f32(crate::platform::rel(W142_F32_80B31B98));
        let phase = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6b8() as i16;
        let drift = read_f32(platform::read_u32(W142_PTR_8042A100) as usize + 0x8C0);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + drift);
        // observed: the sine consumes the *old* phase, then `+0x6B8` advances.
        let lift = read_f32(crate::platform::rel(W142_F32_80B31B98))
            * w141_sin16((phase as u16) as f32 * read_f32(crate::platform::rel(W142_F32_80B31B9C)));
        let phase = crate::game::layouts::DaEnStarCoin::at(this).unk_6b8();
        crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6b8(phase.wrapping_add(0x400) as u16);        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(target + lift);
    }

    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(W142_DAT_80429E82)) as i16);
}


/// Allocates the `0x6E0`-byte star-coin actor: zeroed allocation, base
/// constructor, then the three embedded holders, one zeroed handle and class
/// vtable `0x80B669D0`.
///
/// # Original
/// - Ghidra: `FUN_80b06a50` at `0x80B06A50` (108 bytes)
/// - Symbol: `daEnStarCoin_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b06a50_FUN_80b06a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6E0` bytes, initialises `+0x528` (transform object), `+0x614`
/// (model block) and `+0x634` (clip holder), zeroes `+0x630` and writes the
/// vtable word at `+0x60`.
///
/// # Safety
/// The allocator, the base constructor and the three holder initialisers must
/// be callable.
///
/// # Confidence
/// high - the allocation size, the vtable and all four initialiser offsets are
/// literal.
pub unsafe fn class_init_80b06a50() -> usize {
    let object = call1(EN82_FN_801628C0, 0x6E0) as usize;
    if object != 0 {
        call1(EN82_FN_80094E80, object as u32);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(EN82_VT_80B669D0));
        call1(EN82_FN_800C0D70, (object + 0x528) as u32);
        call1(EN82_FN_80069020, (object + 0x614) as u32);
        DaEnStarCoin::at(object).set_unk_630(0);
        call1(EN82_FN_80169CD0, (object + 0x634) as u32);
    }
    object
}

/// Finds the class-chain object whose `+0x438` byte matches this actor's
/// `+0x6D8` byte.
///
/// The walk starts at `0x80162D50(0x23C, 0)` and continues with the previous
/// object as the second argument, so it is the same iterator shape used by the
/// other chain queries in this file.
///
/// # Original
/// - Ghidra: `FUN_80b071e0` at `0x80B071E0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b071e0_FUN_80b071e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor whose `+0x6D8` byte is the wanted key.
///
/// # Returns
/// The first object of class `0x23C` with a matching key byte, or `0`.
///
/// # Side effects
/// None beyond the iterator calls.
///
/// # Safety
/// `this` must be live, and `0x80162D50` must be the actor iterator for the
/// running scene.
///
/// # Confidence
/// medium - the loop and both byte reads are literal; the role of the iterator
/// and of the key byte are inferred from the call shape.
pub unsafe fn find_star_partner_80b071e0(this: usize) -> usize {
    let wanted = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6d8();
    let mut found = 0u32;
    loop {
        found = call2(EN82_FN_80162D50, 0x23C, found);
        if found == 0 {
            return 0;
        }
        if DaEnStarCoinFound::at(found as usize).unk_438() == wanted {
            return found as usize;
        }
    }
}

/// Stores the raw word of a resolved object at `+0x6C8`.
///
/// # Original
/// - Ghidra: `FUN_80b07240` at `0x80B07240` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07240_FUN_80b07240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
/// - `source` - pointer to the word to copy (only its first word is read).
///
/// # Side effects
/// Writes `+0x6C8`.
///
/// # Safety
/// `this` and `source` must both be readable.
///
/// # Confidence
/// high - the single load and store are literal.
pub unsafe fn copy_source_word_to_unk_6c8_80b07240(this: usize, source: usize) {
    crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6c8(ActUnk80b06a50Source::at(source).unk_0());
}

/// Places the actor beside the object stored at `+0x6C8`.
///
/// The resolved object's `+0x434` half-extent is scaled by `+0x6CC` and added
/// to, or subtracted from, the stored origin `+0x6D0`. The selector at `+0x6D4`
/// picks the axis and the sign: `0` and `1` write x, `2` and every other value
/// write z.
///
/// # Original
/// - Ghidra: `FUN_80b07250` at `0x80B07250` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07250_FUN_80b07250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Writes `+0xAC` or `+0xB0` when the handle resolves.
///
/// # Safety
/// The handle at `+0x6C8` must resolve to a live object.
///
/// # Confidence
/// high - the resolve call, the scale and all four stores are literal.
pub unsafe fn place_star_beside_target_80b07250(this: usize) {
    let target = call1(EN82_FN_80162D00, crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c8()) as usize;
    if target != 0 {
        let spread = DaEnStarCoinTarget::at(target).unk_434() * crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6cc();
        let origin = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6d0();
        match crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6d4() {
            0 => crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(origin + spread),
            1 => crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(origin - spread),
            2 => crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(origin + spread),
            _ => crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(origin - spread),
        }
    }
}

/// Places the `+0x528` transform object at the actor position with the height
/// offset `+0x69C`, then commits it.
///
/// # Original
/// - Ghidra: `FUN_80b072f0` at `0x80B072F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b072f0_FUN_80b072f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Calls `0x800C10F0` and `0x800C1580` on `+0x528`.
///
/// # Safety
/// The transform object at `+0x528` must be initialised.
///
/// # Confidence
/// high - both calls and both position words are explicit.
pub unsafe fn place_star_transform_80b072f0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
    call5_f64(
        EN82_FN_800C10F0,
        crate::game::layouts::DaEnStarCoin::at(this as usize).unk_69c() as f64,
        (this + 0x528) as u32,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    call1(EN82_FN_800C1580, (this + 0x528) as u32);
}

/// Reads the `+0x528` transform position back into `+0xAC`/`+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80b07350` at `0x80B07350` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07350_FUN_80b07350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Writes the two position words.
///
/// # Safety
/// The transform object at `+0x528` must be initialised.
///
/// # Confidence
/// high - the three calls and both stores are literal.
pub unsafe fn read_star_transform_80b07350(this: usize) {
    call1(EN82_FN_800C1230, (this + 0x528) as u32);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        EN82_FN_800C12B0,
        position.as_mut_ptr() as u32,
        (this + 0x528) as u32,
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(position[0]));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(position[1]));
}

/// Reports whether one player slot holds a record.
///
/// The word read from the three-slot table at `0x803741B0` is `4` when the slot
/// is empty. The original computes `(4 - slot) | (slot - 4)` and keeps bit 31,
/// which is exactly that inequality test.
///
/// # Original
/// - Ghidra: `FUN_80b073a0` at `0x80B073A0` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b073a0_FUN_80b073a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `slot` - index into the three-word table.
///
/// # Returns
/// `1` when the slot is occupied, `0` when it holds `4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `slot` must be `0..3`; the original indexes without a bound test.
///
/// # Confidence
/// high - the mask arithmetic is literal and the bound comes from the sibling
/// three-word walks.
pub unsafe fn check_star_slot_occupied_80b073a0(slot: usize) -> u32 {
    let value = crate::game::layouts::En82Dat803741b0Record::at(EN82_DAT_803741B0).entry(slot) as i32;
    let below = 4u32.wrapping_sub(value as u32);
    let above = (value as u32).wrapping_sub(4);
    (below | above) >> 0x1F
}

/// Spawn gate: puts the scene query in motion and answers whether the player is
/// still in the early part of the story.
///
/// The gate needs the story flag `0x80315B98` to be zero, the player's
/// `+0x120C` byte below `10`, its `+0x120D` byte below `0x2A`, and the
/// predicate `0x800CE210` to be true.
///
/// # Original
/// - Ghidra: `FUN_80b073d0` at `0x80B073D0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b073d0_FUN_80b073d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` when every condition holds, else `0`.
///
/// # Side effects
/// Calls the scene query `0x800E0380(0x8042A040 value, -1)`; the predicate
/// `0x800CE210` is only reached when the three cheap tests pass.
///
/// # Safety
/// The `main.dol` player array and scene manager must be live.
///
/// # Confidence
/// medium - all four conditions are literal; the meaning of the two player
/// bytes and of `0x800CE210` is inferred.
pub unsafe fn check_star_coin_scene_gate_80b073d0(this: usize) -> u32 {
    let player = platform::read_u32(EN82_DAT_8042A1C8) as usize;
    let first = call2(
        EN82_FN_800E0380,
        platform::read_u32(EN82_DAT_8042A040),
        0xFFFF_FFFF,
    );
    let mut result = 0;
    let world = Unk8042A1C8::at(player).unk_120c();
    let level = Unk8042A1C8::at(player).unk_120d();
    // observed: 0x800CE210 gets `r3` = 0x800E0380's result (still live),
    // `r4`/`r5` = the two bytes just compared and `r6` = this (`mr r6,r29`).
    if platform::read_u32(EN82_DAT_80315B98) == 0
        && world < 10
        && level < 0x2A
        && call4(EN82_FN_800CE210, first, world as u32, level as u32, this as u32) as u8 != 0
    {
        result = 1;
    }
    result
}

/// Binds `g3d/star_coin.brres` and one per-variant clip to the actor.
///
/// The variant at `+0x6A8` indexes the pointer array `0x80B66990`; the model
/// name is `star_coin` and the archive path `g3d/star_coin.brres`.
///
/// # Original
/// - Ghidra: `FUN_80b07470` at `0x80B07470` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07470_FUN_80b07470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor whose `+0x6A8` word is the clip variant.
///
/// # Side effects
/// Resets `+0x614`, loads the archive, stores the model handle at `+0x630`,
/// looks the clip up and binds it into `+0x634`.
///
/// # Safety
/// The model archive manager and the `+0x614` block must be valid, and
/// `+0x6A8` must be `0..3`.
///
/// # Confidence
/// high - both strings, the array index and every holder offset are literal.
pub unsafe fn bind_star_coin_model_80b07470(this: usize) {
    call5(
        EN82_FN_800690C0,
        (this + 0x614) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN82_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        EN82_FN_800DF180,
        platform::read_u32(EN82_DAT_8042A038) + 4,
        crate::platform::rel(EN82_STR_80B669AC),
        crate::platform::rel(EN82_STR_80B66998),
    );
    crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_630(model);

    let variant = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6a8() as usize;
    let mut clip = crate::platform::GuestLocal::new( [call2(
        EN82_FN_80239E30,
        (this + DaEnStarCoin::OFFSET_UNK_630) as u32,
        crate::game::layouts::En82Ptr80b66990Record::at(crate::platform::rel(EN82_PTR_80B66990)).entry(variant),
    )]);
    call6(
        EN82_FN_80169D90,
        (this + 0x634) as u32,
        clip.as_mut_ptr() as u32,
        (this + 0x614) as u32,
        0x20,
        1,
        0,
    );
    call1(EN82_FN_80064BF0, (this + 0x634) as u32);
    call1(EN82_FN_800690E0, (this + 0x614) as u32);
}

/// Reports whether all three player slots are in use.
///
/// The export declares no parameters, but both call sites pass the actor; the
/// body never reads it.
///
/// # Original
/// - Ghidra: `FUN_80b07530` at `0x80B07530` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07530_FUN_80b07530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_this` - the actor passed by both callers (unused).
///
/// # Returns
/// `1` when none of the three words equals `4`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `main.dol` table at `0x803741B0` must be readable.
///
/// # Confidence
/// high - the three comparisons and the `clz(count - 3)` test are literal.
pub unsafe fn check_star_slots_full_80b07530(_this: usize) -> u32 {
    let mut occupied = u32::from(platform::read_u32(EN82_DAT_803741B0) != 4);
    if crate::game::layouts::En82Dat803741b0Record::at(EN82_DAT_803741B0).unk_4() != 4 {
        occupied += 1;
    }
    if crate::game::layouts::En82Dat803741b0Record::at(EN82_DAT_803741B0).unk_8() != 4 {
        occupied += 1;
    }
    occupied.wrapping_sub(3).leading_zeros() >> 5
}

/// Second all-slots check: the same count, but taken after probing the scene
/// for each of the three name words at `0x80B31B88`.
///
/// For every slot the scene query result decides whether the slot counts: when
/// the probe returns `0` the slot is only counted if its table word is not `4`,
/// and when the probe returns non-zero the slot always counts. The resulting
/// flag is the function's return value.
///
/// # Original
/// - Ghidra: `FUN_80b07580` at `0x80B07580` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07580_FUN_80b07580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the image reads the actor from
///   the incoming `r3` (`lwz r0,0x6A8(r3)`) and returns the computed flag
///   directly.
///
/// # Arguments
/// * `actor` - the actor whose `+0x6A8` word gates the scan; the incoming `r3`.
///
/// # Returns
/// The computed flag (`1` when all three slots count, else `0`).
///
/// # Side effects
/// Runs the scene query and the three `0x800CE3C0` probes.
///
/// # Safety
/// The `main.dol` tables must be readable.
///
/// # Confidence
/// medium - the loop is literal; the roles of the three name words are inferred
/// from the sibling sites.
pub unsafe fn check_star_slots_scene_80b07580(actor: usize) -> u32 {
    let low = platform::read_u8(EN82_DAT_80315B9C) as u32;
    let high = platform::read_u8(EN82_DAT_80315B9D) as u32;
    let mut result = 0;
    if DaEnStarCoin::at(actor).unk_6a8() == 0 {
        let scene = call2(
            EN82_FN_800E0380,
            platform::read_u32(EN82_DAT_8042A040),
            0xFFFF_FFFF,
        );
        let mut count = 0u32;
        let mut index = 0usize;
        while index < 3 {
            let name = crate::game::layouts::En82Dat80b31b88Record::at(crate::platform::rel(EN82_DAT_80B31B88)).entry(index);
            let hit = call4(EN82_FN_800CE3C0, scene, low, high, name);
            let slot = crate::game::layouts::En82Dat803741b0Record::at(EN82_DAT_803741B0).entry(index);
            if hit != 0 || slot != 4 {
                count += 1;
            }
            index += 1;
        }
        result = count.wrapping_sub(3).leading_zeros() >> 5;
    }
    result
}

/// Main per-frame handler of the star-coin actor: effect, two sounds, rumble,
/// effect name, then either a state switch or the retire walk.
///
/// The body follows the export line by line. `+0x6A8` selects the two halves:
/// zero means the collectible is still in play and ends with the class `+0xD4`
/// switch to `0x80B78708`; non-zero means it is being removed and ends with
/// `0x80162510(this)`.
///
/// # Original
/// - Ghidra: `FUN_80b07650` at `0x80B07650` (556 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07650_FUN_80b07650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor.
///
/// # Side effects
/// Writes `+0x6BE`, spawns one effect, issues two sound requests and one rumble
/// request, ticks the `+0x148` helper, and either switches state or retires.
///
/// # Safety
/// The player array, sound manager and model holders must be live. The call to
/// `0x80B07C90` is kept as an address because that callee is `halt_baddata()`
/// in the export.
///
/// # Confidence
/// medium - every call and store is literal, but the callee `0x80B07C90`
/// cannot be decoded, so its effect is unknown.
pub unsafe fn collect_star_coin_80b07650(this: usize) {
    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6a8() == 0 {
        crate::game::layouts::DaEnStarCoin::at(this as usize).set_unk_6be(1);
    }

    call6_f64x2(
        EN82_FN_800E20A0,
        read_f32(EN82_DAT_8042CC88) as f64,
        read_f32(EN82_DAT_8042CC8C) as f64,
        platform::read_u32(EN82_DAT_8042A050),
        this as u32,
        6,
        crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c2() as i8 as i32 as u32,
    );

    let slot = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c2() as i8 as i32 as u32;
    let player = call1(EN82_FN_8005F900, slot) as usize;
    call2(
        EN82_FN_80101FD0,
        crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6ac(),
        DaPlBase::at(player).unk_14d4(),
    );
    call5_f64x2(
        EN82_FN_800B1100,
        crate::game::layouts::DaEnStarCoin::at(this as usize).unk_680() as f64,
        crate::game::layouts::DaEnStarCoin::at(this as usize).unk_684() as f64,
        platform::read_u32(EN82_DAT_80429F30),
        platform::read_u8(platform::read_u32(EN82_DAT_8042A1C8) as usize + 0x120E) as u32,
        1,
    );

    if platform::read_u32(EN82_DAT_80315B98) == 0 {
        if check_star_slots_full_80b07530(this) != 0 {
            call1(EN82_FN_800CE8C0, platform::read_u32(EN82_DAT_80429FB0));
        }
        if crate::platform::in_frame(crate::platform::rel(0x80B0_7580u32), || check_star_slots_scene_80b07580(this)) != 0 {
            call1(EN82_FN_80058170, player as u32);
            let owner = call1(EN82_FN_80069530, slot);
            let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
            let sound_object = platform::read_u32(EN82_DAT_80429D60);
            call2(
                EN82_FN_8006A4B0,
                point.as_mut_ptr() as u32,
                (this + DBaseActor::OFFSET_POS) as u32,
            );
            call4(
                EN82_FN_80198C30,
                sound_object,
                0x24E,
                point.as_ptr() as u32,
                owner,
            );
        }
    }

    let owner = call1(EN82_FN_80069530, slot);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    let sound_object = platform::read_u32(EN82_DAT_80429D60);
    call2(
        EN82_FN_8006A4B0,
        point.as_mut_ptr() as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
    );
    call4(
        EN82_FN_80198C30,
        sound_object,
        0x24D,
        point.as_ptr() as u32,
        owner,
    );

    // unknown: `0x80B07C90` is a `halt_baddata()` body; only the call is known.
    call1(crate::platform::rel(0x80B0_7C90), this as u32);

    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6bc() != 0 {
        platform::call7(
            EN82_FN_800E41C0,
            platform::read_u32(EN82_DAT_8042A078),
            (crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6bc().wrapping_sub(1) & 0xFF) as u32,
            crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c4() as u32,
            1,
            0,
            u32::from(crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6a4() == 0),
            0,
        );
    }

    let mut effect_position = crate::platform::GuestLocal::new( [0u32; 4]);
    effect_position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    effect_position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
    effect_position[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
    call5(
        EN82_FN_8016C890,
        crate::platform::rel(EN82_STR_80B669B8),
        0,
        effect_position.as_ptr() as u32,
        0,
        0,
    );
    call1(EN82_FN_8008C380, (this + DActor::OFFSET_CC) as u32);

    if crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6a8() == 0 {
        let class = platform::read_u32(this + crate::game::layouts::DaEnStarCoin::OFFSET_VPTR) as usize;
        call2(
            ActUnk80b06a50Class::at(class).unk_d4() as usize,
            this as u32,
            crate::platform::rel(EN82_NAME_80B78708),
        );
    } else {
        call1(EN82_FN_80162510, this as u32);
    }
}

/// Runs the frame handler when the actor is attached to a player slot.
///
/// # Original
/// - Ghidra: `FUN_80b07880` at `0x80B07880` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07880_FUN_80b07880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - star-coin actor whose `+0x6C2` slot byte is tested.
///
/// # Returns
/// `true` when `+0x6C2` is not `-1`.
///
/// # Side effects
/// Calls [`collect_star_coin_80b07650`] when the slot is set.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the byte test, the branch and the forwarded call are literal; the
/// export prints the callee without arguments and the caller's actor is passed
/// here instead.
pub unsafe fn collect_star_if_claimed_80b07880(this: usize) -> bool {
    let attached = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c2() as i8 != -1;
    if attached {
        crate::platform::in_frame(crate::platform::rel(0x80B0_7650u32), || collect_star_coin_80b07650(this));
    }
    attached
}

/// Contact callback that copies the touching player's slot byte into the
/// collectible.
///
/// The other actor must be in player mode 1 or 2. Its virtual `+0x6C` returns
/// the slot byte pointer, `0x8005FB90` resolves that slot to a player, and when
/// the player's `+0x107C` word is zero the player's virtual `+0xE0` decides
/// between the slot byte and `0`.
///
/// # Original
/// - Ghidra: `FUN_80b078c0` at `0x80B078C0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b078c0_FUN_80b078c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_callback` - unused first argument.
/// - `pair` - the collectible's two-word event record; `+4` is the actor.
/// - `other` - the touching actor's two-word event record; `+4` is the actor.
///
/// # Side effects
/// May write `+0x6C2` on the collectible.
///
/// # Safety
/// Both records, both actors and the player array must be live.
///
/// # Confidence
/// medium - the mode test, the two virtual slots and the store are literal; the
/// `+0x107C` word and the two event records are inferred from their shape.
pub unsafe fn assign_star_slot_80b078c0(_callback: u32, pair: usize, other: usize) {
    let other_actor = DaEnStarCoinOther::at(other).unk_4() as usize;
    let mode = DActor::at(other_actor).kind().wrapping_sub(1);
    if mode < 2 {
        let class = platform::read_u32(other_actor + DBase::OFFSET_VPTR) as usize;
        let slot_ptr = call1(
            ActUnk80b06a50Class::at(class).unk_6c() as usize,
            other_actor as u32,
        ) as usize;
        let index = ActUnk80b06a50SlotPtr::at(slot_ptr).unk_0() as i8 as i32;
        let player = call1(EN82_FN_8005FB90, index as u32) as usize;
        if DaPlBase::at(player).unk_107c() as i32 == 0 {
            let collectible = DaEnStarCoinPair::at(pair).unk_4() as usize;
            let player_class = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
            let refused = call1(
                ActUnk80b06a50PlayerClass::at(player_class).unk_e0() as usize,
                player as u32,
            );
            if refused == 0 {
                DaEnStarCoinCollectible::at(collectible).set_unk_6c2(ActUnk80b06a50SlotPtr::at(slot_ptr).unk_0());
            } else {
                DaEnStarCoinCollectible::at(collectible).set_unk_6c2(0);
            }
        }
    }
}

/// Vertical overlap test used by the fall handler.
///
/// The candidate block is compared against the actor's y and the stage's z
/// origin and vertical extent. The export types the block as four mixed words,
/// so the field roles are cited by offset only.
///
/// # Original
/// - Ghidra: `FUN_80b07c20` at `0x80B07C20` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07c20_FUN_80b07c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `_callback` - unused first argument.
/// - `own_position` - the actor's `+0xAC` position; `+4` is its y word.
/// - `block` - four-word probe block built by the caller.
///
/// # Returns
/// `true` when the probe is below the stage floor.
///
/// # Safety
/// Both pointers must be readable and the stage object at `0x80429E00` live.
///
/// # Confidence
/// medium - the expression is literal; the meaning of `block + 4` and
/// `block + 0xC` is not established.
pub unsafe fn test_star_overlap_80b07c20(_callback: u32, own_position: usize, block: usize) -> bool {
    let margin = DaEnStarCoinBlock::at(block).unk_c() * read_f32(crate::platform::rel(EN82_DAT_80B31B94));
    let stage = platform::read_u32(EN82_DAT_80429E00) as usize;
    margin + DBgParameter::at(stage).height()
        < (-(DaEnStarCoinOwnPosition::at(own_position).unk_4() + DaEnStarCoinBlock::at(block).unk_4()) - DaEnStarCoinBlock::at(block).unk_c())
            - DBgParameter::at(stage).y()
            + margin
}

/// Frees a `0x6A8`-byte sibling object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80b085b0` at `0x80B085B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b085b0_FUN_80b085b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and, for a positive `mode`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - identical to [`s_f_state_virtual_id_da_en_snake_block_destruct`]; only the address differs.
pub unsafe fn destroy_state_id_80b085b0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN82_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN82_FN_802B9280, this as u32);
        }
    }
    this
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC` (third copy).
///
/// # Original
/// - Ghidra: `FUN_80b086d0` at `0x80B086D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b086d0_FUN_80b086d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn call_interface_slot_18_80b086d0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC` (fourth copy).
///
/// # Original
/// - Ghidra: `FUN_80b08700` at `0x80B08700` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b08700_FUN_80b08700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`call_interface_slot_18_80b086d0`]; only the address differs.
pub unsafe fn call_interface_slot_24_80b08700(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Second effect-band thunk; identical to [`mini_goomba_start_quake_shock_80a0e160`] but reads `+0x6C2`.
///
/// # Original
/// - Ghidra: `FUN_80b07c90` at `0x80B07C90` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b07c90_FUN_80b07c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6C2` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8B00` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0x6C2)`, `r5 = 7`, `r6 = 2`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// high - instruction-for-instruction identical to [`mini_goomba_start_quake_shock_80a0e160`] except the
/// byte offset, and both are decoded from the ELF.
pub unsafe fn start_shock_for_player_6c2_80b07c90(this: usize) {
    let player = crate::game::layouts::DaEnStarCoin::at(this as usize).unk_6c2() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    let _ = call6(W139_FN_800D8B00, object, player, 7, 2, 0, 0);
}
