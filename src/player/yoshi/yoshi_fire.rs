//! `daYoshiFire_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk807a5230OtherName, ActUnk807a5230SelfName};
use crate::game::layouts::{DCc};
use crate::game::layouts::{DActor, DaPlBase, DaYoshiFire};
use crate::game::bases::*;

/// Constructs the main `daYoshiEgg_c` actor.
///
/// Allocates `0x500` bytes with `0x801628C0`, runs the base actor constructor
/// `0x80064110`, installs vtable `0x8081CC0C` at `+0x60`, constructs the
/// interface object at `+0x394` with `0x80069020`, stores the type descriptor
/// `0x80317860` at `+0x3B0`, copies the shared word at `0x807D04D0` to
/// `+0x3C0`, clears `+0x3C4`/`+0x3C8`, constructs the state/helper object at
/// `+0x3D4` and installs vtable `0x80329958`, then clears `+0x4E8..+0x4F8`
/// (including the two bytes at `+0x4F0`/`+0x4F1`).
///
/// # Original
/// `FUN_807A4F60`, `0x807A4F60`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a4f60_FUN_807a4f60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls `0x80064110`, `0x80069020`, `0x802D7AA0`.
///
/// # Safety
/// The allocator `0x801628C0` and the base constructors must be initialised.
///
/// # Confidence
/// high - the size, vtables and every field offset are explicit.
///
/// Symbol: `daYoshiFire_c_classInit()`
pub unsafe fn da_yoshi_fire_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x500) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80064110; the actor
        // is the incoming r3 and the sibling constructors pass it explicitly.
        abi_call1!(0x8006_4110, actor);
        platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x8081_CC0C));
        abi_call1!(0x8006_9020, actor + 0x394);
        DaYoshiFire::at(actor).set_unk_3b0(0x8031_7860);
        DaYoshiFire::at(actor).set_unk_3c0(platform::read_u32(crate::platform::rel(0x807D_04D0)));
        DaYoshiFire::at(actor).set_unk_3c4(0);
        DaYoshiFire::at(actor).set_unk_3c8(0);
        abi_call1!(0x802D_7AA0, actor + 0x3D4);
        DaYoshiFire::at(actor).set_unk_3d4(0x8032_9958);
        DaYoshiFire::at(actor).set_unk_4e8(0);
        DaYoshiFire::at(actor).set_unk_4ec(0);
        DaYoshiFire::at(actor).set_unk_4f0(0);
        DaYoshiFire::at(actor).set_unk_4f1(0);
        DaYoshiFire::at(actor).set_unk_4f4(0);
        DaYoshiFire::at(actor).set_unk_4f8(0);
    }
    actor
}

/// Handles a `daYoshiEgg_c` collision/contact event.
///
/// Sets bit 1 of the collision record's `+0xA1` byte. When the other actor's
/// `+0x38C` state byte is 1 or 2, it compares the first character of both
/// actors' virtual `+0x6C` name strings: equal names clear bit 0 of the
/// record's `+0x98` word. Different names clear the same bit when the other
/// actor's virtual `+0x3F0` returns non-zero; when it returns zero and the
/// other actor's `+0x1090` word is not 3, it runs [`egg_play_hit_effect_and_sound_807a5410`] on the
/// record owner.
///
/// # Original
/// `FUN_807A5230`, `0x807A5230`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5230_FUN_807a5230.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `record` - collision record; `+0x4` is the owning actor.
/// * `other_record` - other collision node; `+0x4` is the other actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record + 0xA1` and may write `record + 0x98`; may call
/// [`egg_play_hit_effect_and_sound_807a5410`].
///
/// # Safety
/// Both records, both actors and their vtables must be live.
///
/// # Confidence
/// medium - the flow and every virtual slot are explicit; the collision-record
/// field roles are inferred from this cluster.
pub unsafe fn egg_handle_contact_event_807a5230(record: usize, other_record: usize) {
    let other_actor = DCc::at(other_record).owner() as usize;
    let self_actor = DCc::at(record).owner() as usize;

    DCc::at(record).set_unk_a1(DCc::at(record).unk_a1() | 2);

    if DActor::at(other_actor).kind().wrapping_sub(1) < 2 {
        let other_name = actor_method0(other_actor, 0x6C) as usize;
        let other_first = ActUnk807a5230OtherName::at(other_name).unk_0();
        let self_name = actor_method0(self_actor, 0x6C) as usize;

        if ActUnk807a5230SelfName::at(self_name).unk_0() == other_first {
            DCc::at(record).set_unk_98(DCc::at(record).unk_98() & 0xFFFE);
        } else if actor_method0(other_actor, 0x3F0) == 0 {
            if (DaPlBase::at(other_actor).powerup()) as i32 != 3 {
                crate::platform::in_frame(crate::platform::rel(0x807A_5410u32), || egg_play_hit_effect_and_sound_807a5410(self_actor));
            }
        } else {
            DCc::at(record).set_unk_98(DCc::at(record).unk_98() & 0xFFFE);
        }
    }
}

/// Plays the `daYoshiEgg_c` hit effect and sound.
///
/// When the hit-kind word at `+0x3CC` is 0 it spawns
/// `Wm_mr_yoshifirehit` and queues sound `0x266` at the actor position. When
/// the word is 1 it spawns `Wm_mr_yoshiicehit` and queues sound `0x269`.
/// Both paths then call `0x8008C380(actor + 0x148)` and `0x80162510(actor)`.
///
/// # Original
/// `FUN_807A5410`, `0x807A5410`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a5410_FUN_807a5410.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daYoshiEgg_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns an effect, queues a sound through `0x80198C30`, and calls
/// `0x8008C380`/`0x80162510`. The two 8-byte stack buffers are filled by
/// `0x8006A4B0`; their initial contents are not read.
///
/// # Safety
/// `actor`, the effect/sound managers and the two callees must be live.
///
/// # Confidence
/// high - both strings, both sound ids and the branch structure are explicit.
pub unsafe fn egg_play_hit_effect_and_sound_807a5410(actor: usize) {
    let mut position_fire = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut position_ice = crate::platform::GuestLocal::new( [0u32; 2]);

    let hit_kind = DaYoshiFire::at(actor).unk_3cc();
    if hit_kind == 0 {
        abi_call5!(0x8016_C890, crate::platform::rel(0x8081_CBE4u32), 0, actor + 0xAC, 0, 0);
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            position_fire.as_mut_ptr() as u32,
            actor + 0xAC
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x266,
            position_fire.as_ptr() as u32,
            0
        );
    } else if hit_kind == 1 {
        abi_call5!(0x8016_C890, crate::platform::rel(0x8081_CBF8u32), 0, actor + 0xAC, 0, 0);
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A4B0,
            position_ice.as_mut_ptr() as u32,
            actor + 0xAC
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x269,
            position_ice.as_ptr() as u32,
            0
        );
    }

    abi_call1!(0x8008_C380, actor + 0x148);
    abi_call1!(0x8016_2510, actor);
}
