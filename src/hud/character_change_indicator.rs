//! `dCharacterChangeIndicator_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{CharacterChangeIndicatorPlayerTableArray};
use crate::game::bases::*;
use crate::game::layouts::{DCharacterChangeIndicator};
use crate::game::layouts::{UirCharacterChangeIndicatorPlayer};


/// Constructs the `0x250`-byte character-change helper in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D0D78` at `+0x60`, builds the NW4R layout at `+0x70`, and clears the
/// byte at `+0x238`.
///
/// # Original
/// `FUN_80600230`, `0x80600230`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600230_FUN_80600230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420` and `0x800C8950`; writes `+0x60`, `+0x70`, and `+0x238`.
///
/// # Safety
/// `actor` must point to at least `0x239` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn character_change_indicator_construct(actor: usize) -> usize {
    let character_change_indicator = DCharacterChangeIndicator::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DCharacterChangeIndicator::OFFSET_VPTR, crate::platform::rel(0x807D_0D78));
    abi_call1!(0x800C_8950, actor + DCharacterChangeIndicator::OFFSET_LAYOUT);
    character_change_indicator.set_unk_238(0);
    actor
}

/// Loads the `characterChangeIndicator_00` layout and binds its widgets.
///
/// The load only happens when the word at `+0xF4` is non-zero. The routine asks
/// the layout vtable at `+0x78` (slot `+0x14`) for the `A00_button` animation,
/// stores the `P_lamp_08` and `T_buttonInfo_00` widget handles, and returns
/// whether the preconditions allowed the load.
///
/// # Original
/// `FUN_80600400`, `0x80600400`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600400_FUN_80600400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - character-change indicator object.
///
/// # Returns
/// `true` when `+0xF4` is non-zero and the layout binding ran.
///
/// # Side effects
/// Calls the layout vtable slot, `0x800C8FB0`, `0x800C90F0`, `0x80007220`,
/// `0x800C8E40` and `0x800C8EB0`; writes `+0x208`, `+0x20C` and `+0x224`.
///
/// # Safety
/// `actor`, its layout at `+0x70`, and the layout vtable at `+0x78` must be
/// valid. The referenced layout resource must be loaded.
///
/// # Confidence
/// high - every string, call and store is explicit.
pub unsafe fn load_character_change_indicator_layout_80600400(actor: usize) -> bool {
    let character_change_indicator = DCharacterChangeIndicator::at(actor);
    let ready = character_change_indicator.layout().resource_accessor() != 0;
    if ready {
        // observed: `+0x70` is the layout object and `+0x78` its vtable word;
        // slot `+0x14` loads a layout file.
        let layout_vtable = character_change_indicator.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(
            load_layout,
            actor + DCharacterChangeIndicator::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_0D50u32), // characterChangeIndicator_00.brlyt
            0
        );
        // observed: PTR_s_characterChangeIndicator_00_loop_807d0c70.
        abi_call3!(0x800C_8FB0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, crate::platform::rel(0x807D_0C70u32), 2);
        // observed: PTR_s_A00_button_807d0c77_1_807d0c90.
        abi_call4!(0x800C_90F0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, crate::platform::rel(0x807D_0C90u32), crate::platform::rel(0x807C_6608u32), 3);
        let lamp = abi_call1!(0x8000_7220, actor + DCharacterChangeIndicator::OFFSET_LAYOUT);
        character_change_indicator.set_unk_208(lamp);
        // observed: PTR_s_P_lamp_08_807d0cf0.
        abi_call4!(0x800C_8E40, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, crate::platform::rel(0x807D_0CF0u32), actor + 0x20C, 6);
        // observed: PTR_s_T_buttonInfo_00_807d0d40.
        abi_call4!(0x800C_8EB0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, crate::platform::rel(0x807D_0D40u32), actor + 0x224, 4);
    }
    ready
}

/// Tests whether the character-change UI is currently available.
///
/// Two main.dol mode bytes must both be non-zero: `0x8042A2DD` gates the
/// feature and `0x8042A2DC` gates the screen. The routine does not read the REL
/// object.
///
/// # Original
/// `FUN_80600510`, `0x80600510`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600510_FUN_80600510.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when both mode bytes are non-zero.
///
/// # Side effects
/// None; two main.dol byte reads.
///
/// # Safety
/// The imported main.dol bytes must be readable.
///
/// # Confidence
/// high - two byte tests and two early returns.
pub unsafe fn check_character_change_available_80600510() -> bool {
    if platform::read_u8(0x8042_A2DD) == 0 {
        return false;
    }
    if platform::read_u8(0x8042_A2DC) == 0 {
        return false;
    }
    true
}

/// Advances the `characterChangeIndicator` lamp animation.
///
/// The routine compares the applied state at `+0x248` with the requested state
/// at `+0x24C`. When they match it only re-checks the player object and, if the
/// indicator is idle, stops the animation and clears `+0x23A`/`+0x23C`.
/// Otherwise it starts the requested animation on the two handles at `+0x224`
/// and `+0x228`, updates the layout, and selects the `0x0A`/`0x0D` animation
/// based on whether the state is `1`.
///
/// # Original
/// `FUN_80600600`, `0x80600600`, 600 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600600_FUN_80600600.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - character-change indicator object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the main.dol player table at `0x8042A028`, calls the player vtable
/// slots, `0x800CDC60`, `0x800C9A60`, `0x800C9500`, `0x800C93D0`,
/// `0x800C9380`, `0x801637D0` and `0x801644D0`, and writes `+0x23A`,
/// `+0x23C`, `+0x248` and the animation handles.
///
/// # Safety
/// `actor`, the player table, the player object and its vtables must be valid.
///
/// # Confidence
/// high - every branch and call is explicit; the vtable roles are inferred from
/// the call shape.
pub unsafe fn character_change_indicator_undef_8076_dc80(actor: usize) {
    let character_change_indicator = DCharacterChangeIndicator::at(actor);
    let player_table = platform::read_u32(0x8042_A028) as usize;
    let current = character_change_indicator.unk_248() as i32;
    let requested = character_change_indicator.unk_24c() as i32;

    if current == requested {
        if current != 0 {
            return;
        }
        let slot = character_change_indicator.unk_23c() as usize;
        let player = CharacterChangeIndicatorPlayerTableArray::at(player_table).unk_4(slot as usize) as usize;
        let player_fields = UirCharacterChangeIndicatorPlayer::at(player);
        let player_vtable = player_fields.unk_5c() as usize;
        let get_object = platform::read_u32(player_vtable + 0x28) as usize;
        let object = abi_call1!(get_object, (player + 0x5C) as u32) as usize;
        let object_vtable = platform::read_u32(object) as usize;
        let has_tag = platform::read_u32(object_vtable + 0x10) as usize;
        if abi_call2!(has_tag, object, 0x8037_1870) != 0 {
            return;
        }
        if character_change_indicator.unk_23a() == 0 {
            return;
        }
        abi_call3!(0x800C_93D0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 0, 0);
        character_change_indicator.set_unk_23a(0);
        character_change_indicator.set_unk_23c(0);
        return;
    }

    if requested == 3 {
        return;
    }

    // unknown: 0x800CDC60 returns the current animation handle/frame base.
    let animation = call0_ret(0x800C_DC60);
    character_change_indicator.set_unk_248(requested as u32);
    abi_call5!(
        0x800C_9A60,
        character_change_indicator.unk_224(),
        animation,
        2,
        platform::read_u32(crate::platform::rel(0x807C_6614) + requested as usize * 4),
        0
    );
    abi_call5!(
        0x800C_9A60,
        character_change_indicator.unk_228(),
        animation,
        2,
        platform::read_u32(crate::platform::rel(0x807C_6614) + requested as usize * 4),
        0
    );
    abi_call1!(0x800C_9500, actor + DCharacterChangeIndicator::OFFSET_LAYOUT);

    let next_animation;
    if requested == 1 {
        abi_call3!(0x800C_93D0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 0, 0);
        abi_call2!(0x800C_9380, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 2);
        character_change_indicator.set_unk_23a(0);
        next_animation = 0x0D;
    } else {
        abi_call3!(0x800C_93D0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 1, 0);
        let mut clear_only = character_change_indicator.unk_23c() == 0;
        if !clear_only && requested != 2 {
            let slot = character_change_indicator.unk_23c() as usize;
            let player = CharacterChangeIndicatorPlayerTableArray::at(player_table).unk_4(slot as usize) as usize;
            let player_fields_2 = UirCharacterChangeIndicatorPlayer::at(player);
            let player_vtable = player_fields_2.unk_5c() as usize;
            let get_object = platform::read_u32(player_vtable + 0x28) as usize;
            let object = abi_call1!(get_object, (player + 0x5C) as u32) as usize;
            let object_vtable = platform::read_u32(object) as usize;
            let has_tag = platform::read_u32(object_vtable + 0x10) as usize;
            if abi_call2!(has_tag, object, 0x8037_1870) == 0 {
                clear_only = true;
            }
        }
        if clear_only {
            abi_call3!(0x800C_93D0, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 0, 0);
            character_change_indicator.set_unk_23a(0);
        } else {
            abi_call2!(0x800C_9380, actor + DCharacterChangeIndicator::OFFSET_LAYOUT, 0);
            let holder = character_change_indicator.layout().groups() as usize;
            // unknown: 0x801637D0 copies one float into the holder object.
            let set_float = crate::platform::guest_fn!(0x8016_37D0usize, fn(f32, u32));
            set_float(character_change_indicator.unk_234(), platform::read_u32(holder));
            abi_call1!(0x8016_44D0, holder);
            character_change_indicator.set_unk_23a(1);
        }
        next_animation = 0x0A;
    }

    abi_call5!(
        0x800C_9A60,
        character_change_indicator.unk_22c(),
        animation,
        2,
        next_animation,
        0
    );
    abi_call5!(
        0x800C_9A60,
        character_change_indicator.unk_230(),
        animation,
        2,
        next_animation,
        0
    );
}


// ---------------------------------------------------------------------------
// Wave 16: character-change indicator helpers (0x80600200..0x80600890)
// ---------------------------------------------------------------------------

/// Allocates and constructs the `0x250`-byte character-change helper.
///
/// The helper is created by the allocator `0x801628C0` and then initialised by
/// [`character_change_indicator_construct`]. The allocator returns zero on failure, in which case no
/// constructor runs.
///
/// # Original
/// `FUN_80600200`, `0x80600200`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/80600200_FUN_80600200.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned to the caller.
///
/// # Side effects
/// Requests `0x250` bytes from `0x801628C0` and calls [`character_change_indicator_construct`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - the allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn d_character_change_indicator_c_class_init() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x250) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x8060_0230u32), || character_change_indicator_construct(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
