//! `dScGameSetup_c`: 35 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ScGameSetupScreenArray, ScGameSetupUnkE8Array};
use crate::game::bases::*;
use crate::game::layouts::{DScGameSetup, DScene};
use crate::game::layouts::{DInfo, GXRenderModeObj};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{ScGameSetupMessage};
use crate::game::layouts::{ScGameSetupPane};
use crate::game::layouts::{ScGameSetupState};
use crate::game::layouts::{ScSystemObject};
use crate::game::layouts::{ScGameSetupLink};
use crate::game::layouts::{ScGameSetupNode};
use crate::game::layouts::{ScGameSetupBlock};
use crate::game::layouts::{UirScGameSetupRecord};
use crate::game::layouts::{UirScGameSetupHolder};
use crate::game::layouts::{UirScGameSetupHolder2};
use crate::game::layouts::{UirScGameSetupWorld};
use crate::game::layouts::{ScGameSetupRow4};


/// Constructs the object whose class vtable is `0x8081DB40`.
///
/// # Original
/// `FUN_807AA9A0`, `0x807AA9A0`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/807aa9a0_FUN_807aa9a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x800E19B0`, `0x8015FC90`, `0x8015F600`, `0x802BF3D0` and
/// `0x802BFF30`; writes `+0x60`, `+0x70..+0x88`, `+0x16C..+0x1F0`,
/// `+0x154..+0x158`, and the global `0x808335D0`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn sc_game_setup_construct(actor: usize) -> usize {
    let game_setup = DScGameSetup::at(actor);
    let scene_base = DScene::at(actor);
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_DB40));
    game_setup.set_view_vtable(crate::platform::rel(0x8081_DBC0));
    game_setup.set_unk_78(crate::platform::rel(0x807D_1018));
    game_setup.set_unk_7c(crate::platform::rel(0x8081_DBF0));
    game_setup.set_unk_80(crate::platform::rel(0x8081_DC08));
    game_setup.set_unk_84(actor as u32);
    game_setup.set_unk_88(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_35E0u32)
    );
    game_setup.set_view_vtable(crate::platform::rel(0x8081_DB90));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_DAA0u32), 0xB);
    // unknown: 0x802BF3D0 constructs the sub-object at +0x10C.
    abi_call1!(0x802B_F3D0, actor + 0x10C);

    let third = platform::read_u32(crate::platform::rel(0x807D_0740));
    let second = platform::read_u32(crate::platform::rel(0x807D_073C));
    let first = platform::read_u32(crate::platform::rel(0x807D_0738));
    game_setup.set_unk_16c(0x8035_0078);
    game_setup.set_unk_1d0(f32::from_bits(first));
    game_setup.set_unk_1d4(f32::from_bits(second));
    game_setup.set_unk_1d8(f32::from_bits(first));
    game_setup.set_unk_1dc(f32::from_bits(first));
    game_setup.set_unk_1e0(f32::from_bits(first));
    game_setup.set_unk_1e4(f32::from_bits(first));
    game_setup.set_unk_1e8(f32::from_bits(first));
    game_setup.set_unk_1ec(f32::from_bits(third));
    game_setup.set_unk_1f0(f32::from_bits(first));
    // unknown: 0x802BFF30 constructs the sub-object at +0x1F4.
    abi_call1!(0x802B_FF30, actor + 0x1F4);
    let fourth = platform::read_u32(crate::platform::rel(0x807D_0748));
    game_setup.set_unk_154(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_0744))));
    game_setup.set_unk_158(f32::from_bits(fourth));
    scene_base.set_unk_70((actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_35D0), actor as u32);
    actor
}

/// Plain release template for the shared screen object.
///
/// # Original
/// - Ghidra: `FUN_807AAB10` at `0x807AAB10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aab10_FUN_807aab10.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls the allocator release `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - the two guards and the release are literal.
pub unsafe fn free_object_when_flagged_807aab10(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Release template that also tears down the `+0x18` link object.
///
/// # Original
/// - Ghidra: `FUN_807AAB50` at `0x807AAB50` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aab50_FUN_807aab50.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the embedded link at `+0x18` through `0x8015F9F0` and optionally
/// frees the block through `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn destroy_member_then_free_when_flagged_807aab50(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Second copy of the `+0x18` release template.
///
/// # Original
/// - Ghidra: `FUN_807AABB0` at `0x807AABB0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aabb0_FUN_807aabb0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the embedded link at `+0x18` and optionally frees the block.
///
/// # Safety
/// `object` must be null or a live screen object.
///
/// # Confidence
/// high - this is the byte-identical twin of [`destroy_member_then_free_when_flagged_807aab50`].
pub unsafe fn destroy_member_then_free_when_flagged_807aabb0(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Copies three player screens' transform blocks into the active view.
///
/// # Original
/// - Ghidra: `FUN_807AADD0` at `0x807AADD0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aadd0_FUN_807aadd0.c`
///
/// # Arguments
/// * `actor` - screen owner; `+0xDC` holds the player blocks, `+0xE8` the
///   row pointers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the first three players (`li r0,3` / `mtctr` at `0x807AADD8`)
/// whose block byte `+0xE49` is set, copies five
/// words from the row at `+0xE8 + i*4 + 0x26C` into the destination at
/// `block + 0xDDC`; the plane word comes from `0x807D0738`.
///
/// # Safety
/// The three player blocks and rows must be live.
///
/// # Confidence
/// medium - every offset and store is literal; the field roles are inferred
/// from the copy pattern.
pub unsafe fn sc_game_setup_execute_date_file_anime_out(actor: usize) {
    let game_setup = DScGameSetup::at(actor);
    let plane = platform::read_u32(crate::platform::rel(0x807D_0738));
    for i in 0..3usize {
        let block = ScGameSetupRow4::at(actor + i * 4).unk_dc() as usize;
        let block_view = ScGameSetupBlock::at(block);
        if block_view.unk_e49() != 0 {
            let dest = block_view.unk_ddc() as usize;
            let dest_view = ScGameSetupPane::at(dest);
            let src = ScGameSetupUnkE8Array::at(game_setup.unk_e8() as usize).unk_26c(i as usize) as usize;
            dest_view.set_unk_2c(LytPane::at(src as usize).glb_mtx_03().to_bits());
            dest_view.set_unk_30(LytPane::at(src as usize).glb_mtx_13().to_bits());
            dest_view.set_unk_34(plane);
            dest_view.set_unk_44(LytPane::at(src as usize).glb_mtx_00().to_bits());
            dest_view.set_unk_48(LytPane::at(src as usize).glb_mtx_11().to_bits());
        }
    }
}

/// Rebuilds the nine-slot player mask used by the hint screen.
///
/// # Original
/// - Ghidra: `FUN_807AAE80` at `0x807AAE80` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aae80_FUN_807aae80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the eleven bytes at `screen + 0xAE0`, sets slot `i` of `+0xAE1` for
/// every player accepted by `0x800CE6A0(0x8042A040 + 0x20, i)`, then arms
/// `+0xAE0` and `+0xAEA`.
///
/// # Safety
/// The global screen object must be live and the player manager ready.
///
/// # Confidence
/// high - the clear range, the nine-iteration loop and both final stores are
/// literal.
pub unsafe fn rebuild_hint_flags_807aae80() {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    for offset in 0..0xBu32 {
        ScGameSetupScreenArray::at(screen).set_unk_ae0(offset as usize, 0);
    }

    let manager = platform::read_u32(0x8042_A040) + 0x20;
    for i in 0..9u32 {
        if abi_call2!(0x800C_E6A0, manager, i) != 0 {
            ScGameSetupScreenArray::at(screen).set_unk_ae1(i as usize, 1);
        }
    }

    DInfo::at(screen).set_unk_ae0(1);
    DInfo::at(screen).set_unk_aea(1);
}

/// Fills the four per-player scene words from the player factories.
///
/// # Original
/// - Ghidra: `FUN_807AAF40` at `0x807AAF40` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aaf40_FUN_807aaf40.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). Neither takes nor returns an
///   argument: the image never reads `r3` (the first use is `lis r4,0x8043`),
///   so this routine keeps its argument-free signature.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loops over players `1..3`; for each inactive slot `0x800B4710(i) == 0` the
/// actor returned by the manager factory is asked whether it is the object at
/// `0x80371870`, and `screen + 0x388 + (i-1)*4` is set to `0` or `1`.
///
/// # Safety
/// The player manager table and the factory chain must be initialised.
///
/// # Confidence
/// medium - the table stride, factory chain and comparison constant are
/// literal; the factory/vtable roles are inferred.
pub unsafe fn fill_player_scene_words_807aaf40() {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    let managers = platform::read_u32(0x8042_A028) as usize;

    for i in 1..4usize {
        if abi_call1!(0x800B_4710, i as u32) == 0 {
            let manager = ScGameSetupRow4::at(managers + i * 4).unk_4() as usize;
            let object = vmethod0(manager + 0x5C, 0x28) as usize;
            let matches = vmethod1(object, 0x10, 0x8037_1870);
            platform::write_u32(
                screen + 0x388 + (i - 1) * 4,
                if matches == 0 { 0 } else { 1 },
            );
        }
    }
}

/// Queues the hint screen's exit when the confirm button is pressed.
///
/// # Original
/// - Ghidra: `FUN_807AB010` at `0x807AB010` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab010_FUN_807ab010.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// (the `countLeadingZeros(result - 1) >> 5` test) it pushes descriptor
/// `0x80833620` through the `+0x74` vtable.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the virtual slots and descriptor are literal; their roles are
/// inferred from the surrounding screen.
pub unsafe fn sc_game_setup_execute_state_fade_in_end_wait(screen: usize) {
    let result = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3620));
    }
}

/// Starts the hint screen's exit animation.
///
/// # Original
/// - Ghidra: `FUN_807AB0A0` at `0x807AB0A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab0a0_FUN_807ab0a0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xE8` is the message object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016F640(10)`, sets message bytes `+0x2D9`/`+0x2DB` and releases
/// `0x8042A4A8` through `0x8019BA20`.
///
/// # Safety
/// `screen` and its message object must be live.
///
/// # Confidence
/// high - the three calls and three stores are literal.
pub unsafe fn sc_game_setup_initialize_state_file_select(screen: usize) {
    let game_setup = DScGameSetup::at(screen);
    abi_call1!(0x8016_F640, 10);
    let message = game_setup.unk_e8() as usize;
    let message_view = ScGameSetupMessage::at(message);
    message_view.set_unk_2d9(1);
    message_view.set_unk_2db(0);
    abi_call2!(0x8019_BA20, platform::read_u32(0x8042_A4A8), 0);
}

/// Commits the selected player or course choice and leaves the screen.
///
/// # Original
/// - Ghidra: `FUN_807AB100` at `0x807AB100` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab100_FUN_807ab100.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xE8` message object, `+0xD0` row view,
///   `+0x108` commit byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the player copy through [`sc_game_setup_execute_date_file_anime_out`]; when message byte
/// `+0x2DB` is set, either applies the selected player (`< 3`, through
/// `0x800E1940`/`0x800E1840`) or installs the four `0x80354E90` view words and
/// the `0x80060EF0` mode; the `+0x2DC` alternate path calls `0x801017D0`.
/// Both paths push a descriptor through the `+0x74` vtable.
///
/// # Safety
/// The screen, its message object and the player globals must be live.
///
/// # Confidence
/// medium - every branch, mask and descriptor is literal; the message and
/// row roles are inferred.
pub unsafe fn sc_game_setup_execute_state_file_select(screen: usize) {
    let game_setup = DScGameSetup::at(screen);
    sc_game_setup_execute_date_file_anime_out(screen);

    let message = game_setup.unk_e8() as usize;
    let message_view = ScGameSetupMessage::at(message);
    if message_view.unk_2db() == 0 {
        return;
    }

    if message_view.unk_2dc() == 0 {
        let choice = message_view.unk_2a4();
        // observed: the C sign-extends the low byte before the `< 3` test.
        let selected = choice as u8 as i8 as i32;
        platform::write_u32(game_setup.unk_d0() as usize + 0x26C, 0);
        game_setup.set_unk_108(1);

        if selected < 3 {
            platform::write_u32(
                0x8042_9F80,
                platform::read_u32(0x8042_9F80) & 0xFFFF_FF8F,
            );
            if platform::read_u8(game_setup.unk_e8() as usize + 0x2DD) != 0 {
                abi_call2!(
                    0x800E_1940,
                    platform::read_u32(0x8042_A040),
                    choice & 0xFF
                );
            }
            abi_call2!(0x800E_1840, platform::read_u32(0x8042_A040), selected);
        } else {
            platform::write_u32(0x8035_4E90, 5);
            platform::write_u32(0x8035_4E94, 5);
            platform::write_u32(0x8035_4E9C, 5);
            platform::write_u32(0x8035_4E98, 5);
            platform::call0(0x8006_0EF0);
            if platform::read_u32(game_setup.unk_e8() as usize + 0x2A4) == 3 {
                platform::write_u32(
                    0x8042_9F80,
                    (platform::read_u32(0x8042_9F80) & 0xFFFF_FFBF) | 0x30,
                );
            } else {
                platform::write_u32(
                    0x8042_9F80,
                    (platform::read_u32(0x8042_9F80) & 0xFFFF_FFDF) | 0x50,
                );
            }
        }
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3660));
    } else {
        abi_call2!(0x8010_17D0, 0, 0);
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3860));
    }
}

/// Clears the pause flag and restores the scene tempo.
///
/// # Original
/// - Ghidra: `FUN_807AB290` at `0x807AB290` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab290_FUN_807ab290.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `0x8042873C`, releases the scene through `0x800B0DB0(0)` and sets the
/// tempo `0x1E` through `0x800B0A90`.
///
/// # Safety
/// The scene manager must be initialised.
///
/// # Confidence
/// high - the global store and both calls are literal.
pub unsafe fn sc_game_setup_initialize_state_fade_out() {
    platform::write_u8(0x8042_873C, 0);
    abi_call1!(0x800B_0DB0, 0);
    abi_call1!(0x800B_0A90, 0x1E);
}

/// Queues the hint screen's next page when the advance button is idle.
///
/// # Original
/// - Ghidra: `FUN_807AB2D0` at `0x807AB2D0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab2d0_FUN_807ab2d0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is `0` (the
/// `countLeadingZeros(result) >> 5` test) it pushes descriptor `0x808336A0`.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the slot and descriptor are literal; their roles are inferred.
pub unsafe fn sc_game_setup_execute_state_fade_out(screen: usize) {
    let result = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
    // observed: clz(x) >> 5 is the compiler's test for x == 0.
    if (result.leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_36A0));
    }
}

/// Runs two global resets: `0x800B0DB0(0)` then `0x800B0A20(0x1E)`.
///
/// # Original
/// - Ghidra: `FUN_807ab370` at `0x807AB370` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab370_FUN_807ab370.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The two global calls, in order.
///
/// # Safety
/// Both callees must be initialised.
///
/// # Confidence
/// high - the two `li` arguments and the two branch targets are literal.
pub unsafe fn sc_game_setup_initialize_state_fade_in() {
    platform::call1(0x800B_0DB0, 0);
    platform::call1(0x800B_0A20, 0x1E);
}

/// Clears bit `0x20` on the `0x80109340` frame and reselects `0x80107F10` with
/// argument `0`.
///
/// # Original
/// - Ghidra: `FUN_807aba60` at `0x807ABA60` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aba60_FUN_807aba60.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `obj = 0x80109340(); obj->0x1D8 &= ~0x20;
/// 0x80108160(0x80107F10(), 0)`.
///
/// # Safety
/// Both frame getters must return live pointers.
///
/// # Confidence
/// high - the `rlwinm` mask clears exactly bit `0x20`; the two calls and the
/// zero argument are literal.
pub unsafe fn sc_game_setup_finalize_state_nand_access() {
    let object = call0_ret(0x8010_9340) as usize;
    let object_view = ScSystemObject::at(object);
    let flags = object_view.unk_1d8() & !0x20;
    object_view.set_unk_1d8(flags);
    let handle = call0_ret(0x8010_7F10);
    abi_call2!(0x8010_8160, handle, 0);
}

/// Turns the hint screen off and resets its player-select bookkeeping.
///
/// The byte at `screen + 0xAFD` is always cleared. When bit `0x10` of the
/// global flag word `0x8042_9F80` is set, the two slots `+0x3E4`/`+0x3E8` are
/// zeroed, the scene is released through `0x800B_0DB0(0)`, the nine-slot
/// player mask is rebuilt by [`rebuild_hint_flags_807aae80`] and sound `(0xB, 0, 0)` is
/// requested.
///
/// # Original
/// - Ghidra: `FUN_807ab900` at `0x807AB900` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab900_FUN_807ab900.c`
///
/// # Arguments
/// * `_this` - the incoming `r3` is only forwarded to `FUN_807AAE80`, whose
///   body never reads it (`void FUN_807aae80(void)`); it is therefore dropped.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `screen + 0xAFD`, and conditionally `screen + 0x3E4`,
/// `screen + 0x3E8`; calls `0x800B_0DB0(0)`, [`rebuild_hint_flags_807aae80`] and
/// `0x800E_1E60(0xB, 0, 0)`.
///
/// # Safety
/// The global screen pointer at `0x8042_9F7C` and the scene manager must be
/// live when the flag bit is set.
///
/// # Confidence
/// high - the masked test is `rlwinm ... 0,27,27` (bit `0x10`), and the stores,
/// the three calls and their arguments are literal.
pub unsafe fn sc_game_setup_finalize_state_low_battery_check(_this: usize) {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    DInfo::at(screen).set_unk_afd(0);
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        DInfo::at(screen).set_unk_3e4(0);
        DInfo::at(screen).set_unk_3e8(0);
        abi_call1!(0x800B_0DB0, 0);
        crate::platform::in_frame(crate::platform::rel(0x807A_AE80u32), || rebuild_hint_flags_807aae80());
        abi_call3!(0x800E_1E60, 0xB, 0, 0);
    }
}

/// Submits the screen's current save-slot index and restarts the manager.
///
/// The word at `this + 0xE8` is the sub-object holding the save-slot index at
/// `+0x2A4`; its low byte is sign-extended (`extsb`) and passed to
/// `0x800E_03B0(manager, index)`. The manager then runs its restart sequence
/// `0x800C_DED0()`, `0x800E_04B0(manager)` and `0x800E_11D0(manager)`.
///
/// # Original
/// - Ghidra: `FUN_807ab970` at `0x807AB970` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab970_FUN_807ab970.c`
///
/// # Arguments
/// * `this` - screen object whose `+0xE8` word points at the record with the
///   signed slot index at `+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E_03B0`, `0x800C_DED0`, `0x800E_04B0` and `0x800E_11D0`; no
/// memory is written by this body.
///
/// # Safety
/// `this` and its `+0xE8` sub-object must be live, and the manager at
/// `0x8042_A040` must be initialised.
///
/// # Confidence
/// high - `0x7C040774` decodes to `extsb r4,r0` (XO 954), which is exactly
/// Ghidra's `(int)(char)` narrowing; the remaining three calls and their
/// manager argument are literal.
pub unsafe fn sc_game_setup_initialize_state_nand_access(this: usize) {
    let game_setup = DScGameSetup::at(this);
    let record = game_setup.unk_e8() as usize;
    let message_view = ScGameSetupMessage::at(record);
    let manager = platform::read_u32(0x8042_A040);
    let index = message_view.unk_2a4() as u8 as i8 as i32 as u32;
    let slot = abi_call2!(0x800E_03B0, manager, index);
    platform::call1(0x800C_DED0, slot); // observed: r3 is 0x800E03B0's result
    abi_call1!(0x800E_04B0, manager);
    abi_call1!(0x800E_11D0, manager);
}

/// Pushes the "no remaining entries" descriptor when the sound query is empty.
///
/// `0x8019_6600([0x8042_A488], 0x323)` counts the remaining entries of the
/// sound object; only a zero result forwards descriptor `0x8083_3860` to the
/// interface view at `+0x74`.
///
/// # Original
/// - Ghidra: `FUN_807abab0` at `0x807ABAB0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807abab0_FUN_807abab0.c`
///
/// # Arguments
/// * `this` - screen object; `+0x74` is its NW4R interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8019_6600` and, on a zero result, virtual slot `+0x18` of
/// `+0x74`.
///
/// # Safety
/// The sound global `0x8042_A488` and the screen's view must be live.
///
/// # Confidence
/// high - the single branch and the descriptor pointer are literal; the slot
/// form matches the already-translated [`sc_game_setup_execute_state_fade_out`] tail.
pub unsafe fn sc_game_setup_execute_state_voice_end_wait(this: usize) {
    if abi_call2!(0x8019_6600, platform::read_u32(0x8042_A488), 0x323) == 0 {
        vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3860));
    }
}

/// Picks the exit sound from the save-file result record.
///
/// `0x800E_0380(manager, -1)` returns the result record; bit 0 of its `+2`
/// byte (read with `lbz` then `rlwinm 0,31,31`) decides the branch. A clear
/// bit requests sound `3` with the current sound handle from `0x8010_2A40`,
/// otherwise sound `8` with no extra arguments. The scene is released first
/// via `0x800B_0DB0(0)`.
///
/// # Original
/// - Ghidra: `FUN_807abb10` at `0x807ABB10` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807abb10_FUN_807abb10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E_0380`, `0x800B_0DB0(0)`, `0x8010_2A40` and
/// `0x800E_1E60(3, handle, 0)` or `0x800E_1E60(8, 0, 0)`.
///
/// # Safety
/// The save-file manager at `0x8042_A040` must return a readable record.
///
/// # Confidence
/// high - the byte load, the bit-0 extraction and both sound argument triples
/// are literal; the record's meaning is `// inferred:` from the save-file
/// callers of `0x800E_0380`.
pub unsafe fn sc_game_setup_finalize_state_voice_end_wait() {
    let record = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF) as usize;
    let record_fields = UirScGameSetupRecord::at(record);
    abi_call1!(0x800B_0DB0, 0);
    if record_fields.unk_2() & 1 == 0 {
        // inferred: 0x80102A40 returns the current sound handle, as used by
        // sc_game_over_execute_state_save_end_wait.
        let handle = call0_ret(0x8010_2A40);
        abi_call3!(0x800E_1E60, 3, handle, 0);
    } else {
        abi_call3!(0x800E_1E60, 8, 0, 0);
    }
}

/// Pushes the hint-screen descriptor for the current mode when the mode is `1`.
///
/// # Original
/// - Ghidra: `FUN_807ab3a0` at `0x807AB3A0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab3a0_FUN_807ab3a0.c`
/// - Raw words: `lwz r3,-0x5BC0(0x8043)` + vtable `+0x10` indirect call;
///   `addi r0,r3,-1` + `cntlzw` + `rlwinm ...,27,5,31`; `lbz r0,0x108(r31)`;
///   `lwz r12,0x74(r31)` + `lwz r12,0x18(r12)` + `addi r3,r31,0x74` +
///   `lis/addi 0x80833620` / `0x808336e0` + `bctrl`.
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view, `+0x108` the mode.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// (`clz(result - 1) >> 5`) it pushes `0x80833620` (`+0x108 == 0`) or
/// `0x808336E0` through slot `+0x18` of the `+0x74` view.
///
/// # Safety
/// Both vtables must be valid and `screen` live.
///
/// # Confidence
/// high - byte-for-byte the [`sc_game_setup_execute_state_fade_in_end_wait`] shape with an extra `+0x108` mode
/// test selecting the second descriptor.
pub unsafe fn sc_game_setup_execute_state_fade_in(screen: usize) {
    let game_setup = DScGameSetup::at(screen);
    let result = vmethod0(platform::read_u32(0x8042_A440) as usize, 0x10);
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        if game_setup.unk_108() == 0 {
            vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3620));
        } else {
            vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_36E0));
        }
    }
}

/// Applies the pending voice/pointer choice or rejects the screen.
///
/// # Original
/// - Ghidra: `FUN_807ab9d0` at `0x807AB9D0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ab9d0_FUN_807ab9d0.c`
/// - Raw words: `lwz r3,-0x5FC0(0x8043)` + `bl 0x800E0450`; when zero,
///   `lwz r3,-0x6048(0x8043)` + `lwz r4,0x78(r3)`; if `r4==0` the `+0x74`
///   vtable slot `+0x18` with `0x80833820`; else `lwz r3,-0x5D28(0x8043)`,
///   `li r0,1`, `stb r0,0xB8F(r3)`, `stw r4,0xB50(r3)`.
///
/// # Arguments
/// * `screen` - live screen whose `+0x74` view receives the reject descriptor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Either stores the pending `+0x78` choice into the voice-state object at
/// `0x8042A2D8` (`+0xB8F = 1`, `+0xB50 = choice`) or pushes descriptor
/// `0x80833820`.
///
/// # Safety
/// The globals `0x8042A040`, `0x80429FB8`, `0x8042A2D8` and the screen must be
/// live.
///
/// # Confidence
/// high - the two globals, the `+0x78` load and both branches are literal.
pub unsafe fn sc_game_setup_execute_state_nand_access(screen: usize) {
    if abi_call1!(0x800E_0450, platform::read_u32(0x8042_A040)) != 0 {
        return;
    }
    let choice = platform::read_u32(platform::read_u32(0x8042_9FB8) as usize + 0x78);
    if choice == 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3820));
    } else {
        let state = platform::read_u32(0x8042_A2D8) as usize;
        let state_view = ScGameSetupState::at(state);
        state_view.set_unk_b8f(1);
        state_view.set_unk_b50(choice);
    }
}

/// Runs the per-player ghost release pass.
///
/// # Original
/// - Ghidra: `FUN_807ab590` at `0x807AB590` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ab590_FUN_807ab590.c`
/// - Raw words: `lwz r0,-0x6080(0x8043)` (`0x80429F80`) + `rlwinm rc r0,r0,0,27,27`
///   (`& 0x10`); the four-trip loop with `lwz r0,0(r29)` / `stwx r30,r31,r0`
///   and `rlwinm r0,r0,2,0,29`; `lwz 0xC0(r28)` + `lwz 0x128` + `lwz 4`;
///   `lwz 0x17C(r3)` with the `0x100`/`0x200` `rlwinm rc` guards and the
///   `lwz 0x44(vtbl)` / `lwz 0x4C(vtbl)` + `bcctr`; the `0x80354E80` bit-0
///   clear; `bl 0x8019BA20(*(0x8042A4A8), 2)`.
///
/// # Arguments
/// * `this` - owner whose four `+0xC0` entries hold the per-player link objects.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears four `0x80354E70` slots, dispatches vtable slots `+0x44`/`+0x4C` on
/// the flagged objects, clears bit 0 of the four `0x80354E80` words, and posts
/// event `2` to `0x8042A4A8`.
///
/// # Safety
/// `this`, its four `+0xC0` links and the three `0x80354E60` tables must be
/// readable/writable; every dispatched slot must be valid.
///
/// # Confidence
/// high - both flag masks, the four-trip loop, the two vtable slots and the
/// bit-0 clear were checked against the raw words; the `+0x128`/`+4` hop is
/// literal.
pub unsafe fn sc_game_setup_initialize_state_connection_check(this: usize) {
    if platform::read_u32(0x8042_9F80) & 0x10 != 0 {
        for i in 0..4usize {
            let slot = platform::read_u32(0x8035_4E60 + i * 4) as usize;
            platform::write_u32(0x8035_4E70 + slot * 4, 0);

            let link = ScGameSetupRow4::at(this + i * 4).unk_c0() as usize;
            let link_view = ScGameSetupLink::at(link);
            let holder = link_view.unk_128() as usize;
            let holder_fields = UirScGameSetupHolder::at(holder);
            let node = holder_fields.unk_4() as usize;
            let node_view = ScGameSetupNode::at(node);
            if node_view.unk_17c() & 0x100 != 0 {
                vmethod0(node, 0x44);
            }
            let link = ScGameSetupRow4::at(this + i * 4).unk_c0() as usize;
            let link_view_2 = ScGameSetupLink::at(link);
            let holder = link_view_2.unk_128() as usize;
            let holder_fields_2 = UirScGameSetupHolder2::at(holder);
            let node = holder_fields_2.unk_4() as usize;
            let node_view_2 = ScGameSetupNode::at(node);
            if node_view_2.unk_17c() & 0x200 != 0 {
                vmethod0(node, 0x4C);
            }

            let flags = platform::read_u32(0x8035_4E80 + slot * 4);
            if flags & 1 != 0 {
                platform::write_u32(0x8035_4E80 + slot * 4, flags & 0xFFFF_FFFE);
            }
        }
    }
    abi_call2!(0x8019_BA20, platform::read_u32(0x8042_A4A8), 2);
}


// ---------------------------------------------------------------------------
// Wave 16: final StateID tables (dScGameSetup_c, dCourseSelectManager_c)
// ---------------------------------------------------------------------------

/// Registers the eleven `dScGameSetup_c` state descriptors.
///
/// The setup scene owns the fade-in/out, file select, member start, connection
/// check, easy-pairing, low-battery, NAND-access, voice-end and next-scene
/// steps. All eleven states use the shared state vtable `0x8081DFCC`, the same
/// nine-word parameter block at `0x8081DE08`, and the destructor
/// [`destroy_sc_game_setup_state_807acb80`]. The first registry node sits at `descriptor - 0x0C`; the
/// other ten sit at `descriptor - 0x10`.
///
/// # Original
/// `FUN_807AC320`, `0x807AC320`, 2,140 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ac320_FUN_807ac320.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 11 0x30-byte descriptors from `0x808335E0` through `0x80833860`
/// (stride 0x40) and pushes each registry node with [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block, vtable and callback are
/// explicit.
pub unsafe fn register_sc_game_setup_states_807ac320() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8083_35E0),
        crate::platform::rel(0x8081_DE2C), // dScGameSetup_c::StateID_FadeInEndWait
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_35D4),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3620),
        crate::platform::rel(0x8081_DE54), // dScGameSetup_c::StateID_FileSelect
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3610),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3660),
        crate::platform::rel(0x8081_DE78), // dScGameSetup_c::StateID_FadeOut
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3650),
    );
    register_state_desc(
        crate::platform::rel(0x8083_36A0),
        crate::platform::rel(0x8081_DE98), // dScGameSetup_c::StateID_FadeIn
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3690),
    );
    register_state_desc(
        crate::platform::rel(0x8083_36E0),
        crate::platform::rel(0x8081_DEB8), // dScGameSetup_c::StateID_StartMember
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_36D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3720),
        crate::platform::rel(0x8081_DEE0), // dScGameSetup_c::StateID_ConnectionCheck
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3710),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3760),
        crate::platform::rel(0x8081_DF08), // dScGameSetup_c::StateID_EasyPairingWait
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3750),
    );
    register_state_desc(
        crate::platform::rel(0x8083_37A0),
        crate::platform::rel(0x8081_DF30), // dScGameSetup_c::StateID_LowBatteryCheck
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3790),
    );
    register_state_desc(
        crate::platform::rel(0x8083_37E0),
        crate::platform::rel(0x8081_DF58), // dScGameSetup_c::StateID_NandAccess
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_37D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3820),
        crate::platform::rel(0x8081_DF7C), // dScGameSetup_c::StateID_VoiceEndWait
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3810),
    );
    register_state_desc(
        crate::platform::rel(0x8083_3860),
        crate::platform::rel(0x8081_DFA4), // dScGameSetup_c::StateID_NextSceneWait
        crate::platform::rel(0x8081_DFCC),
        crate::platform::rel(0x8081_DE08),
        crate::platform::rel(0x807A_CB80),
        crate::platform::rel(0x8083_3850),
    );
}

/// Destroys one registered `dScGameSetup_c` state object.
///
/// If the object pointer is non-null, the routine releases it through
/// `0x8015F800`; when the teardown argument is positive it also frees the
/// storage through `0x802B9280`. The object pointer is returned.
///
/// # Original
/// `FUN_807ACB80`, `0x807ACB80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807acb80_FUN_807acb80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - registered state object, or zero.
/// * `teardown` - positive when the backing storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and, when `teardown > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be a valid state object or zero.
///
/// # Confidence
/// high - both calls, the null check and the sign test are explicit.
pub unsafe fn destroy_sc_game_setup_state_807acb80(object: usize, teardown: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if teardown > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Tail-calls vtable slot `+0x08`.
///
/// # Original
/// - Ghidra: `FUN_807ac260` at `0x807AC260` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac260_FUN_807ac260.c`
///
/// # Arguments
/// * `this` - object whose first word is the vtable.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Whatever slot `+0x08` does.
///
/// # Safety
/// `this` must be a live object with a valid slot `+0x08`.
///
/// # Confidence
/// high - `lwz`/`lwz`/`mtctr`/`bctr`, four instructions.
pub unsafe fn call_slot_8_807ac260(this: usize) -> u32 {
    vmethod0(this, 0x8)
}

/// Tail-calls vtable slot `+0x08` (second copy).
///
/// # Original
/// - Ghidra: `FUN_807ac270` at `0x807AC270` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac270_FUN_807ac270.c`
///
/// # Arguments
/// * `this` - object whose first word is the vtable.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Whatever slot `+0x08` does.
///
/// # Safety
/// `this` must be a live object with a valid slot `+0x08`.
///
/// # Confidence
/// high - byte-identical to `0x807AC260`.
pub unsafe fn call_slot_8_807ac270(this: usize) -> u32 {
    vmethod0(this, 0x8)
}

/// Tail-calls vtable slot `+0x08` (third copy).
///
/// # Original
/// - Ghidra: `FUN_807ac280` at `0x807AC280` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac280_FUN_807ac280.c`
///
/// # Arguments
/// * `this` - object whose first word is the vtable.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Whatever slot `+0x08` does.
///
/// # Safety
/// `this` must be a live object with a valid slot `+0x08`.
///
/// # Confidence
/// high - byte-identical to `0x807AC260`.
pub unsafe fn call_slot_8_807ac280(this: usize) -> u32 {
    vmethod0(this, 0x8)
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807abf40` at `0x807ABF40` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807abf40_FUN_807abf40.c`
///
/// # Arguments
/// * `_this` - ignored first argument.
/// * `value` - copied into `r3` by `mr r3,r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `value` must be valid for `0x801648B0`.
///
/// # Confidence
/// high - `mr r3,r4` and the tail `b` are literal; this is one of seven
/// identical forwarders.
pub unsafe fn forward_to_release_table_entry_807abf40(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Initialises one pane's two rectangles and the `+0x1D0` scale block.
///
/// Reads the screen width/height from `[0x8042A480]` (`+6`/`+4`), builds the
/// rect at `+0x10C` and the second rect at `+0x1F4` through `0x802BF420` /
/// `0x802BFFF0`, publishes the `6000.0`/`1.0` block at `+0x1D0..+0x1F0` and
/// binds the record returned by `0x80164B20(1)`.
///
/// # Original
/// - Ghidra: `FUN_807abf50` at `0x807A_BF50` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807abf50_FUN_807abf50.c`
///
/// # Arguments
/// * `this` - pane object; rect A `+0x10C`, nine-float block `+0x1D0`, rect B
///   `+0x1F4`, second sub-object `+0x16C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both rectangles and the nine-word block, and calls the two virtual
/// slots `+0x10C[0x28]` and `+0x16C[0x14]` plus `0x802BE880` on `+0x16C`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; `0x802DCC4C` is the compiler's
/// float-to-int helper used by the height branch.
///
/// # Confidence
/// high - this is word-for-word the translated sibling [`init_world9_screen_view_807b08b0`] with
/// every member offset shifted by `+0x38` (`0xD4 -> 0x10C`, `0x134 -> 0x16C`,
/// `0x198 -> 0x1D0`, `0x1BC -> 0x1F4`); the constants are read out of the REL
/// (`0x807D0738 = 0.0`, `0x807D0740 = 1.0`, `0x807D074C = 6000.0`). The screen
/// pointer in `r3` for `0x800B54B0` is explicit here, unlike the sibling.
pub unsafe fn init_game_setup_pane_rects_807abf50(this: usize) {
    let game_setup = DScGameSetup::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]); // observed: `undefined4 local_48[2]`
    record[0] = abi_call1!(0x8016_4B20, 1);

    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let efb_height = GXRenderModeObj::at(screen).efb_height() as f32;
    let fb_width = GXRenderModeObj::at(screen).fb_width() as f32;
    let mut view_width = fb_width;
    if abi_call1!(0x800B_54B0, screen) as u8 != 0 {
        // observed: `0x802DCC4C` is the compiler's float-to-int helper and the
        // result is converted back through the `0x43300000` pair.
        view_width = call_f32_i32(
            0x802D_CC4C,
            fb_width * platform::read_f32(0x8042_8750),
        ) as u32 as f32;
    }

    call_f32x4_u32(0x802B_F420, efb_height, 0.0, 0.0, view_width, (this + 0x10C) as u32);
    call_f32x4_u32(
        0x802B_FFF0,
        0.0,
        0.0,
        fb_width,
        efb_height,
        (this + 0x1F4) as u32,
    );

    let zero = platform::read_f32(crate::platform::rel(0x807D_0738));
    game_setup.set_unk_1d0(zero);
    game_setup.set_unk_1d4(zero);
    game_setup.set_unk_1d8(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_074C))));
    game_setup.set_unk_1dc(zero);
    game_setup.set_unk_1e0(zero);
    game_setup.set_unk_1e4(zero);
    game_setup.set_unk_1e8(zero);
    game_setup.set_unk_1ec(platform::read_f32(crate::platform::rel(0x807D_0740)));
    game_setup.set_unk_1f0(zero);

    abi_call2!(0x802C_0150, this + 0x1F4, record.as_mut_ptr() as u32);
    let vtable = game_setup.unk_10c() as usize;
    abi_call2!(ptr_at(vtable + 0x28), this + 0x10C, record.as_mut_ptr() as u32);
    let vtable = game_setup.unk_16c() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x16C);
    abi_call2!(0x802B_E880, this + 0x16C, record.as_mut_ptr() as u32);
}

/// Binds the hint screen's material and runs its 188-byte continuation.
///
/// # Original
/// - Ghidra: `FUN_807abee0` at `0x807ABEE0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807abee0_FUN_807abee0.c`
///
/// # Arguments
/// * `this` - hint screen object, forwarded as `r3` to `0x807A_BE20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the material key `(0x24, 8, 2, 1, 1)` through `0x8000_7610` on the
/// render resource at `0x8042_AE10`, then tail-calls `0x807A_BE20(this, 1)`.
///
/// # Safety
/// The render resource and `this` must be live.
///
/// # Confidence
/// high - the six key words and the `(this, 1)` continuation are literal and
/// mirror the already-translated [`call_80007610_then_807b5c60_807b5bf0`] pair; the key semantics are
/// `// inferred:`.
pub unsafe fn game_setup_load_scene(this: usize) {
    abi_call6!(0x8000_7610, platform::read_u32(0x8042_AE10), 0x24, 8, 2, 1, 1);
    abi_call2!(crate::platform::rel(0x807A_BE20), this, 1);
}

/// Binds the `Env_world` light, lightmap and fog resources of one layout.
///
/// # Original
/// - Ghidra: `FUN_807abd60` at `0x807ABD60` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807abd60_FUN_807abd60.c`
/// - Raw words: `bl 0x802DCD6C`/`0x802DCDB8` (save/restore helpers, dropped);
///   `mr r25,r4`; `lwz r30,-0x5FC8(0x8043)`; `mr r3,r25` + `bl 0x80164B70`;
///   three `bl 0x800DF180(r30+4, "Env_world", name)` with names at
///   `0x8081DACC` / `0x8081DAE4` / `0x8081DAFC`; `lwz r29,0x14(r26)`; and
///   `bl 0x807AC270` / `0x807AC260` / `0x807AC280`.
///
/// # Arguments
/// * `_unused` - incoming `r3`; never read before `r3` is reloaded.
/// * `course` - handed to the light (`0x80164B70`) and fog (`0x80164B80`)
///   managers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the three BRRES sub-resources from `*(0x8042A038) + 4` and passes each
/// to slot `+0x08` of the world (`0x807AC270`), of its `+0x14` lightmap child
/// (`0x807AC260`) and of the fog manager (`0x807AC280`).
///
/// # Safety
/// The archive, the `Env_world` group and all three virtual objects must be
/// live.
///
/// # Confidence
/// high - the three resource names, the manager calls and the `+0x14` child
/// load are literal. The `0x807AC2x0` helpers tail-call `*(*(obj) + 8)` with
/// `r4` still holding the resource, which is exactly
/// [`vmethod1`]`(obj, 8, resource)`.
pub unsafe fn bind_setup_env_world_resources_807abd60(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let world_fields = UirScGameSetupWorld::at(world);
    let light = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_DB10u32), crate::platform::rel(0x8081_DACCu32));
    vmethod1(world, 0x08, light);
    let map = world_fields.unk_14() as usize;
    let lightmap = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_DB10u32), crate::platform::rel(0x8081_DAE4u32));
    vmethod1(map, 0x08, lightmap);
    let fog = abi_call1!(0x8016_4B80, course) as usize;
    let fog_res = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_DB10u32), crate::platform::rel(0x8081_DAFCu32));
    vmethod1(fog, 0x08, fog_res);
}

/// Loads `MainSelect` from `scene/scene.brres` and starts the world.
///
/// # Original
/// - Ghidra: `FUN_807abe20` at `0x807ABE20` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807abe20_FUN_807abe20.c`
/// - Raw words: `bl 0x802DCD74`/`0x802DCDC0` (dropped); `mr r27,r3` (dead),
///   `mr r28,r4`;
///   `bl 0x800DF180(r30+4,"Env_world","scene/scene.brres")`;
///   `bl 0x8023A2E0(&file,"MainSelect")`; `bl 0x802426D0(&a,&b)`;
///   `lfs f1,0x738(0x807D)` + `mr r3,r29` + `addi r4,r1,8` + `li r5,-1` +
///   `li r6,3` + `bl 0x802C8840`; `cmpi r28,1` + `bl 0x807ABD60`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, dead in this body.
/// * `course` - handed to `0x80164B70` and tested against `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `MainSelect` resource into a local pair, starts the world
/// animation through `0x802C8840(0.0, world, &entry, -1, 3)`, and when
/// `course == 1` also runs [`bind_setup_env_world_resources_807abd60`].
///
/// # Safety
/// The `Env_world` archive group must be present and the world live.
///
/// # Confidence
/// high - every string, the two-way pair call and the `1` test are literal;
/// `0x807D0738` is `0.0f32` in the shipped REL.
pub unsafe fn start_main_select_world_807abe20(_unused: u32, course: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let world = abi_call1!(0x8016_4B70, course) as usize;
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_DB10u32),
        crate::platform::rel(0x8081_DB1Cu32)
    )]);
    let handle = abi_call2!(0x8023_A2E0, file.as_mut_ptr() as u32, crate::platform::rel(0x8081_DB30u32));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    call_f32_u32x4(
        0x802C_8840,
        platform::read_f32(crate::platform::rel(0x807D_0738)),
        world as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );
    if course == 1 {
        crate::platform::in_frame(crate::platform::rel(0x807A_BD60u32), || bind_setup_env_world_resources_807abd60(_unused, course));
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807ac290` at `0x807AC290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac290_FUN_807ac290.c`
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
/// - Ghidra: `FUN_807ac290` at `0x807AC290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac290_FUN_807ac290.c`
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
pub unsafe fn call_interface_slot_24_807ac290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807ac2c0` at `0x807AC2C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac2c0_FUN_807ac2c0.c`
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
/// - Ghidra: `FUN_807ac2c0` at `0x807AC2C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac2c0_FUN_807ac2c0.c`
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
pub unsafe fn call_interface_slot_18_807ac2c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807ac2f0` at `0x807AC2F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac2f0_FUN_807ac2f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_807ac2f0` at `0x807AC2F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ac2f0_FUN_807ac2f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_807ac2f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}


/// Rebuilds the shared screen display list.
///
/// # Original
/// - Ghidra: `FUN_807AA310` at `0x807AA310` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807aa310_FUN_807aa310.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the `0x8016xxxx` display-list prologue, resets the eight font slots
/// `0xB..0xE`/`0x7..0xA` when the byte at `0x80429F7C + 0xAFC` is set, clears
/// font slot `2`, and runs the matching epilogue.
///
/// # Safety
/// The NW4R display list and the global screen object must be initialised.
///
/// # Confidence
/// high - the call order, both loops and the global byte are literal.
pub unsafe fn game_setup_draw_func() {
    platform::call0(0x8016_3220);
    platform::call0(0x8000_67B0);
    platform::call0(0x801C_4EA0);
    platform::call0(0x8016_4E70);
    platform::call0(0x8016_4EC0);
    abi_call1!(0x8016_4B50, 1);
    platform::call0(0x8006_CAE0);
    abi_call1!(0x8016_4C10, 1);
    abi_call1!(0x8016_4CD0, 1);
    abi_call1!(0x8016_4D60, 1);
    platform::call0(0x8016_4D50);
    platform::call0(0x8016_4E30);
    platform::call0(0x8016_4E40);

    let screen = platform::read_u32(0x8042_9F7C) as usize;
    if DInfo::at(screen).unk_afc() != 0 {
        for i in 0..4u32 {
            abi_call2!(0x8009_3F10, 0, i + 0xB);
        }
        for i in 0..4u32 {
            abi_call2!(0x8009_3F10, 0, i + 7);
        }
    }
    abi_call2!(0x8009_3F10, 0, 2);

    platform::call0(0x8000_67C0);
    platform::call0(0x8016_3170);
    abi_call1!(0x8016_4B90, 1);
    abi_call1!(0x8016_4B50, 0);
}
