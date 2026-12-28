//! `dGameOver_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DGameOver};
use crate::game::layouts::LytPane;
use crate::game::layouts::{UirGameOverManager};


/// Constructs a `dFileSelect_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D7AD8` at `+0x60`, builds the NW4R layout at `+0x70`, and then
/// builds the interface sub-object at `+0x208` with `0x802D7AA0`; `+0x208`
/// is then overwritten with the imported main.dol pointer `0x80329958`.
/// The words `+0x31C..+0x32C`, the bytes `+0x324`/`+0x325` and the words
/// `+0x328`/`+0x32C` are cleared. The interface group at `+0x330..+0x344`
/// uses context `0x80824B40`; the final interface vtable is `0x807D7B28`.
/// `+0x374` is cleared.
///
/// # Original
/// `FUN_8061aec0`, `0x8061AEC0`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061aec0_FUN_8061aec0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950`, `0x802D7AA0` and `0x8015FC90`; writes `+0x60`, `+0x208`, `+0x31C..+0x374`.
///
/// # Safety
/// `actor` must point to at least 0x378 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dFileSelect_c` table and vtable family.
pub unsafe fn game_over_construct(actor: usize) -> usize {
    let game_over = DGameOver::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DGameOver::OFFSET_VPTR, crate::platform::rel(0x807D_7AD8));
    abi_call1!(0x800C_8950, actor + DGameOver::OFFSET_LAYOUT);
    // unknown: 0x802D7AA0 builds a small interface sub-object.
    abi_call1!(0x802D_7AA0, actor + 0x208);
    // unknown: 0x80329958 is an imported main.dol pointer.
    game_over.set_unk_208(0x8032_9958);
    game_over.set_unk_31c(0);
    game_over.set_unk_320(0);
    game_over.set_unk_324(0);
    game_over.set_unk_325(0);
    game_over.set_unk_328(0);
    game_over.set_unk_32c(0);
    platform::write_u32(game_over.state_mgr_addr() as usize, crate::platform::rel(0x807D_7B58));
    UiStateMgr::at(actor + DGameOver::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DGameOver::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_7B88));
    UiStateMgr::at(actor + DGameOver::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_7BA0));
    UiStateMgr::at(actor + DGameOver::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DGameOver::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DGameOver::OFFSET_STATE_MGR + 0x18,
        actor + DGameOver::OFFSET_STATE_MGR + 0x4,
        actor + DGameOver::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_4B40u32)
    );
    game_over.set_unk_374(0);
    platform::write_u32(game_over.state_mgr_addr() as usize, crate::platform::rel(0x807D_7B28));
    actor
}

/// Shows the `+0x330` interface wrapper when the singleton reports one entry.
///
/// The same `count == 1` gate as [`event_opening_title_execute_state_wipe_out_end_wait`], with the wrapper at `+0x330`
/// and the block `0x80824B80`.
///
/// # Original
/// - Ghidra: `FUN_8061b630` at `0x8061B630` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b630_FUN_8061b630.c`
///
/// # Arguments
/// * `this` - screen object whose `+0x330` is the interface wrapper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual `+0x18` call on `this+0x330`.
///
/// # Safety
/// `[0x8042A440]` and `this+0x330` must hold live objects with the used slots.
///
/// # Confidence
/// medium - the `cntlzw` pair is `count == 1`; the block address and slot are
/// literal, their meaning stays `// unknown:`.
pub unsafe fn game_over_execute_state_fade_in_end_wait(this: usize) {
    let game_over = DGameOver::at(this);
    let singleton = platform::read_u32(0x8042_A440) as usize;
    let vtable = ptr_at(singleton);
    let count = abi_call1!(ptr_at(vtable + 0x10), singleton) as i32;
    if count == 1 {
        let wrapper = game_over.state_mgr_addr() as usize;
        let wrapper_vtable = ptr_at(wrapper);
        abi_call2!(ptr_at(wrapper_vtable + 0x18), wrapper, crate::platform::rel(0x8082_4B80u32));
    }
}

/// Tears down the two interface wrappers and the inline `0x70` layout object.
///
/// Runs only when both `+0x374` and `+0x376` are set: it calls `+0x330`'s
/// `vtable[0x10]`, resets the `+0x70` layout with `0x800C9560`, then calls the
/// vtable at `+0x78` slot `0x10` with `this+0x70` as the receiver, and finally
/// runs [`spawn_game_over_effect_8061b530`].
///
/// # Original
/// - Ghidra: `FUN_8061b450` at `0x8061B450` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b450_FUN_8061b450.c`
///
/// # Arguments
/// * `this` - screen object; gates `+0x374`/`+0x376`, wrapper `+0x330`,
///   layout `+0x70` with its vtable pointer at `+0x78`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Two virtual calls, one layout reset and the [`spawn_game_over_effect_8061b530`] teardown.
///
/// # Safety
/// `this`, `this+0x330` and `this+0x70` must be live.
///
/// # Confidence
/// medium - both gate bytes, both receivers and every slot are literal;
/// `0x800C9560` and `0x8061B530` stay address-only.
pub unsafe fn execute_game_over_screen_8061b450(this: usize) -> u32 {
    let game_over = DGameOver::at(this);
    if game_over.unk_374() != 0 && game_over.unk_376() != 0 {
        let wrapper = game_over.state_mgr_addr() as usize;
        let vtable = ptr_at(wrapper);
        abi_call1!(ptr_at(vtable + 0x10), wrapper);
        abi_call1!(0x800C_9560, this + DGameOver::OFFSET_LAYOUT);
        // observed: the vtable pointer is read at +0x78 but the receiver is +0x70.
        let layout_vtable = ptr_at(this + DGameOver::OFFSET_LAYOUT + 0x8);
        abi_call1!(ptr_at(layout_vtable + 0x10), this + DGameOver::OFFSET_LAYOUT);
        abi_call1!(crate::platform::rel(0x8061_B530), this);
    }
    1
}

/// Resets the `+0x70` layout object and clears the `+0x378` word.
///
/// # Original
/// - Ghidra: `FUN_8061b790` at `0x8061B790` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b790_FUN_8061b790.c`
///
/// # Arguments
/// * `this` - screen object with the layout at `+0x70` and the word `+0x378`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800C9380(this+0x70, 1)` and `+0x378 = 0`.
///
/// # Safety
/// `this+0x70` must be a live layout object.
///
/// # Confidence
/// high - two calls and one store; `0x800C9380` stays address-only.
pub unsafe fn game_over_initialize_state_disp_end_wait(this: usize) {
    let game_over = DGameOver::at(this);
    abi_call2!(0x800C_9380, this + DGameOver::OFFSET_LAYOUT, 1u32);
    game_over.set_unk_378((0) as u32);
}

/// Hides the `+0x70` layout and shows the pane at `+0x36C`.
///
/// # Original
/// - Ghidra: `FUN_8061b6d0` at `0x8061B6D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b6d0_FUN_8061b6d0.c`
///
/// # Arguments
/// * `this` - screen object; layout `+0x70`, pane pointer `+0x36C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800C92F0(this+0x70, 0, 0)` and bit 0 of the pane's `+0xBB` byte set.
///
/// # Safety
/// `this+0x70` must be a layout object and `[this+0x36C]` a BRK pane.
///
/// # Confidence
/// high - one call, one load and the flag update are literal.
pub unsafe fn game_over_initialize_state_on_stage_anime_end_wait(this: usize) {
    let game_over = DGameOver::at(this);
    abi_call3!(0x800C_92F0, this + DGameOver::OFFSET_LAYOUT, 0u32, 0u32);
    let pane = game_over.pane() as usize;
    LytPane::at(pane).set_flags_bb((LytPane::at(pane).flags_bb() & 0xFE) | 1);
}

// ---------------------------------------------------------------------------
// Wave 153: the 628-to-648-byte band (0x8061B890..0x80792570)
// ---------------------------------------------------------------------------

/// Snapshots the current save image, re-initialises the save manager, and
/// writes the image back.
///
/// The body is a global-state round trip with no `this`: it reads the four
/// palette bytes and the 10 x 42 ink body of the save-image record selected by
/// the manager, saves the four player-slot ids together with the object
/// pointers they select, re-initialises the manager, releases the seven player
/// slots, restores the pointers while clearing the three companion arrays,
/// writes palette and body back, and flushes.
///
/// # Original
/// - Ghidra: `FUN_8061b890` at `0x8061B890` (628 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b890_FUN_8061b890.c`
///
/// # Arguments
/// None. Every input is global: the save manager at `0x8042A040`, the player
/// table at `0x80429F7C`, the four id words at `0x80354E60..0x80354E6C` and the
/// four interleaved per-player arrays at `0x80354E70`, `0x80354E80`,
/// `0x80354E90` and `0x80354EA0`.
///
/// # Returns
/// Nothing; `r3` is left as the `0x800FBD30` result and is not read.
///
/// # Side effects
/// Rewrites the save-image record (`+0x1A` palette, `+0x7C4` ink body), the four
/// per-player arrays and `0x80429CC0`, and calls the seven `0x800BB3C0` release
/// slots. `0x800CE260` also sets bit `0x40` of `record+2` for high ink indices.
///
/// # Safety
/// The manager at `0x8042A040` must be live, the image pointer it returns must
/// cover `+0x1A..+0x968`, and the four id words must be valid array indices.
///
/// # Confidence
/// medium - every call site, loop bound and store is literal; the record layout
/// (`+0x1A` palette, `+0x7C4` 10 x 42 body) is inferred from the `main.dol`
/// accessors `0x800CE260..0x800CE320`, not provable from this body alone.
pub unsafe fn game_over_finalize_state_exit_anime_end_wait() {
    let manager = platform::read_u32(0x8042_A040);
    let manager_fields = UirGameOverManager::at(manager as usize);
    let players = platform::read_u32(0x8042_9F7C);
    // `0x800E0380(manager, -1)` returns the record of the current slot.
    let image = abi_call2!(0x800E_0380, manager, 0xFFFF_FFFF);
    let slot = (manager_fields.unk_26() as i8) as i32;

    // Four palette bytes: `0x800CE320(image, i)` reads the signed byte at +0x1A+i.
    let mut palette = [0u8; 4];
    for i in 0..4u32 {
        palette[i as usize] = abi_call2!(0x800C_E320, image, i) as u8;
    }

    // observed 0x8061B8FC: read before the body is copied.
    let saved_cc0 = platform::read_u32(0x8042_9CC0);

    // 10 rows x 42 columns of the ink body at +0x7C4.
    let mut body = [0u8; 10 * 42];
    for row in 0..10usize {
        for col in 0..42usize {
            body[row * 42 + col] =
                abi_call4!(0x800C_E2C0, image, row as u32, col as u32, 0) as u8;
        }
    }
    // observed: the (2,3) cell is re-read through the alternate accessor
    // (flag = 1) and written back with flag = 1 at 0x8061BACC.
    let special = abi_call4!(0x800C_E2C0, image, 2, 3, 1) as u8;

    let ids = [
        platform::read_u32(0x8035_4E60),
        platform::read_u32(0x8035_4E64),
        platform::read_u32(0x8035_4E68),
        platform::read_u32(0x8035_4E6C),
    ];
    // `rlwinm r0,rN,2,0,29` / `lwzx`: the index and the sum stay in 32 bits.
    let entry = |table: u32, id: u32| table.wrapping_add(id << 2) as usize;
    let mut ptrs = [0u32; 4];
    for k in 0..4usize {
        ptrs[k] = platform::read_u32(entry(0x8035_4E90, ids[k]));
    }

    // unknown: 0x800B2FB0 clears the stage family; its leftover r3 is dead.
    platform::call0(0x800B_2FB0);
    abi_call2!(0x800E_1840, manager, slot as u32);
    for i in 0..7u32 {
        abi_call2!(0x800B_B3C0, players, i);
    }

    for k in 0..4usize {
        platform::write_u32(entry(0x8035_4E90, ids[k]), ptrs[k]);
        platform::write_u32(entry(0x8035_4EA0, ids[k]), 0);
        platform::write_u32(entry(0x8035_4E70, ids[k]), 0);
        platform::write_u32(entry(0x8035_4E80, ids[k]), 0);
        // observed 0x8061BA3C..0x8061BA48: the four ids are written back too
        // (the three calls above reset them).
        platform::write_u32(0x8035_4E60 + k * 4, ids[k]);
    }
    platform::write_u32(0x8042_9CC0, saved_cc0);

    for i in 0..4u32 {
        abi_call3!(0x800C_E310, image, i, palette[i as usize] as i8 as i32 as u32);
    }
    for row in 0..10usize {
        for col in 0..42usize {
            abi_call5!(
                0x800C_E260,
                image,
                row as u32,
                col as u32,
                0,
                body[row * 42 + col] as u32,
            );
        }
    }
    abi_call5!(0x800C_E260, image, 2, 3, 1, special as u32);
    abi_call1!(0x800F_BD30, 1);
}

/// Releases a non-null `this` through `0x802B9280` for a positive signed count.
///
/// # Original
/// - Ghidra: `FUN_8061aff0` at `0x8061AFF0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061aff0_FUN_8061aff0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count passed in `r4`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_8061aff0(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Loads the `gameOver` layout for the screen object at the same layout offsets.
///
/// Byte-for-byte the same body as [`load_course_clear_layout_8060c400`] with the `corseClear_`
/// prefix replaced by `gameOver_`, the `A00_inText` animation replaced by
/// `A00_Text`, and the animation data table at `0x807C_6948` replaced by
/// `0x807C_6C4C`; only the five region pointer slots differ.
///
/// # Original
/// - Ghidra: `FUN_8061b260` at `0x8061B260` (496 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b260_FUN_8061b260.c`
///
/// # Arguments
/// * `this` - constructed game-over screen; layout object `+0x70`, vtable word
///   `+0x78`.
///
/// # Returns
/// `true` when `gameOver/gameOver.arc` loaded, `false` otherwise.
///
/// # Side effects
/// Loads the archive, layout and animations; writes the animation id at
/// `+0x36C` and the `N_marioClear_00` pane handle array at `+0x370`.
///
/// # Safety
/// `this`, its layout object at `+0x70`, and the NW4R layout API must be valid.
///
/// # Confidence
/// high - the body is the same instruction sequence as `0x8060C400`; the
/// archive, prefix, suffix, animation and pane strings are all explicit, and
/// the pointer slots `0x807D_7860/78D0/7940/79B0/7A20` resolve to the five
/// `gameOver_<region>_inText.brlan` names in the REL.
pub unsafe fn load_game_over_layout_8061b260(this: usize) -> bool {
    let game_over = DGameOver::at(this);
    let loaded = abi_call3!(0x800C_8CB0, this + DGameOver::OFFSET_LAYOUT, crate::platform::rel(0x807D_7A5Cu32), 1);
    if loaded == 0 {
        return false;
    }

    let mut name = crate::platform::GuestLocal::new( [0u8; 100]);
    abi_call3!(0x8000_46B4, name.as_mut_ptr() as u32, 0, 100);
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, crate::platform::rel(0x807D_7A74u32), 99);

    let region = call0_ret(0x800B_4600) as u8;
    let region_name: u32 = match region {
        3 => crate::platform::rel(0x807D_7A8C),
        2 => crate::platform::rel(0x807D_7A98),
        5 => crate::platform::rel(0x807D_7AA4),
        4 => crate::platform::rel(0x807D_7AB0),
        _ => crate::platform::rel(0x807D_7A80),
    };
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, region_name, 99);
    abi_call3!(0x802E_1A68, name.as_mut_ptr() as u32, crate::platform::rel(0x807D_7ABCu32), 99);

    let vtable = game_over.layout().sub_vtable() as usize;
    let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(load_layout, this + DGameOver::OFFSET_LAYOUT, name.as_mut_ptr() as u32, 0);

    let region = call0_ret(0x800B_4600) as u8;
    let animation: u32 = match region {
        3 => crate::platform::rel(0x807D_78D0),
        2 => crate::platform::rel(0x807D_7940),
        5 => crate::platform::rel(0x807D_79B0),
        4 => crate::platform::rel(0x807D_7A20),
        _ => crate::platform::rel(0x807D_7860),
    };
    abi_call3!(0x800C_8FB0, this + DGameOver::OFFSET_LAYOUT, animation, 3);
    abi_call4!(0x800C_90F0, this + DGameOver::OFFSET_LAYOUT, crate::platform::rel(0x807D_7A38u32), crate::platform::rel(0x807C_6C4Cu32), 3);

    let handle = abi_call1!(0x8000_7220, this + DGameOver::OFFSET_LAYOUT);
    game_over.set_pane(handle);
    abi_call4!(
        0x800C_8D60,
        this + DGameOver::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_7A58u32),
        this + 0x370,
        1
    );

    true
}

/// Dispatches the `0x80824B80` block through the `+0x330` wrapper once the
/// `+0x70` layout reports its last frame.
///
/// When `0x800C9610(this + 0x70, -1)` returns zero (no animation left to run),
/// it reads the vtable pointer stored at `this + 0x330` and calls the method in
/// slot `+0x18` with the wrapper address and the block as arguments, then sets
/// the state bytes `+0x375 = 1` and `+0x376 = 0`.
///
/// # Original
/// - Ghidra: `FUN_8061b820` at `0x8061B820` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b820_FUN_8061b820.c`
///
/// # Arguments
/// * `this` - screen object; inline layout at `+0x70`, interface wrapper at
///   `+0x330` whose vtable pointer is stored at that same address.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One animation query, one virtual call on `this+0x330` and two byte stores.
///
/// # Safety
/// `this` must be a live screen with a constructed `+0x70` layout and a live
/// wrapper object at `+0x330`.
///
/// # Confidence
/// high - the query arguments, the vtable slot `+0x18`, the block address
/// `0x8082_4B80` and both byte stores are literal in the raw words. Same
/// wrapper/block pair as [`game_over_execute_state_fade_in_end_wait`], gated differently.
pub unsafe fn game_over_execute_state_exit_anime_end_wait(this: usize) {
    let game_over = DGameOver::at(this);
    if abi_call2!(0x800C_9610, this + DGameOver::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        let wrapper = game_over.state_mgr_addr() as usize;
        let vtable = ptr_at(wrapper);
        abi_call2!(ptr_at(vtable + 0x18), wrapper, crate::platform::rel(0x8082_4B80u32));
        game_over.set_unk_375(1);
        game_over.set_unk_376(0);
    }
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_80614470`] from the file-select family.
///
/// # Original
/// - Ghidra: `FUN_8061b030` at `0x8061B030` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b030_FUN_8061b030.c`
///
/// # Arguments
/// * `this` - object with a destructible sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Confidence
/// high - the raw words are the same instruction sequence as
/// `0x80614470` (`41820024` guard skip, single `addic. r3,r3,24`); both call
/// targets are literal.
pub unsafe fn destroy_member_then_free_when_flagged_8061b030(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_80614470`] from the file-select family.
///
/// # Original
/// - Ghidra: `FUN_8061b090` at `0x8061B090` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b090_FUN_8061b090.c`
///
/// # Arguments
/// * `this` - object with a destructible sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_80614470`].
///
/// # Confidence
/// high - carries the same redundant second null test as [`destroy_member_then_free_when_flagged_806144d0`]
/// (`41820014 bc 12,2,0x8061b0c8`); both call targets are literal.
pub unsafe fn destroy_member_then_free_when_flagged_8061b090(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Waits for animation `0xFFFFFFFF` and then transitions the file-select screen.
///
/// # Original
/// - Ghidra: `FUN_8061b720` at `0x8061B720` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061b720_FUN_8061b720.c`
///
/// # Arguments
/// * `screen` - screen object; layout at `+0x70`, interface object at `+0x330`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C_9610(screen + 0x70, 0xFFFFFFFF)`; when it reports `0` it
/// dispatches virtual slot `+0x18` of the object at `+0x330` with descriptor
/// `0x8082_4BC0`.
///
/// # Safety
/// `screen`, its layout and the interface object at `+0x330` must be live.
///
/// # Confidence
/// high - same shape as the translated [`file_select_execute_state_copy_decision_window_exit`]; the guard branch
/// (`40820020 bc 4,2,0x8061b764`), the `0x18` vtable slot load
/// (`lwz r12,0x18(r12)`) and the descriptor `addi r4,r4,19392` with
/// `r4 = 0x80820000` are literal.
pub unsafe fn game_over_execute_state_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DGameOver::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DGameOver::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_4BC0));
    }
}

/// Spawns the `Wm_2d_gameover` effect at the game-over screen's model.
///
/// # Original
/// - Ghidra: `FUN_8061b530` at `0x8061B530` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8061b530_FUN_8061b530.c`
///
/// # Arguments
/// * `this` - `dGameOver_c`; actor at `+0x370`, interface at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the 16-word transform record from `actor+0x84..+0xB0`, runs
/// `0x800B37E0(record, 0)` and calls interface virtual `+0xA0` with the
/// `Wm_2d_gameover` name (`0x807D7AC4`).
///
/// # Safety
/// `this`, `+0x370` and `+0x208` must be live.
///
/// # Confidence
/// high - identical shape to [`spawn_course_clear_effect_8060c6d0`] with the `0x807C6C58` constant
/// and the game-over name; record index 3 stays unwritten (`// unknown:`).
pub unsafe fn spawn_game_over_effect_8061b530(this: usize) {
    let game_over = DGameOver::at(this);
    let actor = game_over.unk_370() as usize;

    // observed: 3x4 matrix record at r1+0x08; word 3 is never written.
    let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
    record[0] = LytPane::at(actor as usize).glb_mtx_03().to_bits();
    record[1] = LytPane::at(actor as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_6C58));
    record[4] = LytPane::at(actor as usize).glb_mtx_00().to_bits();
    record[5] = LytPane::at(actor as usize).glb_mtx_01().to_bits();
    record[6] = LytPane::at(actor as usize).glb_mtx_02().to_bits();
    record[7] = record[0];
    record[8] = LytPane::at(actor as usize).glb_mtx_10().to_bits();
    record[9] = LytPane::at(actor as usize).glb_mtx_11().to_bits();
    record[10] = LytPane::at(actor as usize).glb_mtx_12().to_bits();
    record[11] = record[1];
    record[12] = LytPane::at(actor as usize).glb_mtx_20().to_bits();
    record[13] = LytPane::at(actor as usize).glb_mtx_21().to_bits();
    record[14] = LytPane::at(actor as usize).glb_mtx_22().to_bits();
    record[15] = LytPane::at(actor as usize).glb_mtx_23().to_bits();

    // unknown: 0x800B37E0 post-processes the transform record.
    abi_call2!(0x800B_37E0, record.as_mut_ptr(), 0);
    let vtable = game_over.unk_208() as usize;
    let spawn = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        spawn,
        this + 0x208,
        crate::platform::rel(0x807D_7AC4u32), // "Wm_2d_gameover"
        0,
        record.as_mut_ptr(),
        0,
        0
    );
}


/// Registers the four `dGameOver_c` states.
///
/// The names are `FadeInEndWait`, `OnStageAnimeEndWait`, `DispEndWait` and
/// `ExitAnimeEndWait`. The prelude copies configuration words from main.dol and
/// REL data, then links the class-name node whose callback `0x8061C080` has no
/// exported body.
///
/// # Original
/// `FUN_8061bce0`, `0x8061BCE0`, 916 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061bce0_FUN_8061bce0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807D77D4`, `0x807D77E0..0x807D77E8`, `0x80824B2C`, four
/// descriptors at `0x80824B40..0x80824C2C`, and five registry nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - state strings and shared vtable `0x807D7D64` are explicit; the
/// class-name callback is kept as `// unknown:`.
pub unsafe fn register_game_over_states_8061bce0() {
    platform::write_u32(crate::platform::rel(0x807D_77D4), platform::read_u32(0x8042_CF6C));
    // observed: three configuration words copied from REL data.
    platform::write_u32(crate::platform::rel(0x807D_77E0), platform::read_u32(crate::platform::rel(0x807C_6C5C)));
    platform::write_u32(crate::platform::rel(0x807D_77E4), platform::read_u32(crate::platform::rel(0x807C_6C60)));
    platform::write_u32(crate::platform::rel(0x807D_77E8), platform::read_u32(crate::platform::rel(0x807C_6C64)));

    // unknown: 0x8061C080 has no exported body; it is the class-name node
    // callback and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8061_C080), crate::platform::rel(0x8082_4B20));
    platform::write_u32(crate::platform::rel(0x8082_4B2C), platform::read_u32(0x8042_CF84));

    register_state_desc(
        crate::platform::rel(0x8082_4B40),
        crate::platform::rel(0x807D_7CC8), // dGameOver_c::StateID_FadeInEndWait
        crate::platform::rel(0x807D_7D64),
        crate::platform::rel(0x807D_7C38),
        crate::platform::rel(0x8061_C0A0),
        crate::platform::rel(0x8082_4B30),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4B80),
        crate::platform::rel(0x807D_7CEC), // dGameOver_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_7D64),
        crate::platform::rel(0x807D_7C5C),
        crate::platform::rel(0x8061_C0A0),
        crate::platform::rel(0x8082_4B70),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4BC0),
        crate::platform::rel(0x807D_7D18), // dGameOver_c::StateID_DispEndWait
        crate::platform::rel(0x807D_7D64),
        crate::platform::rel(0x807D_7C80),
        crate::platform::rel(0x8061_C0A0),
        crate::platform::rel(0x8082_4BB0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_4C00),
        crate::platform::rel(0x807D_7D3C), // dGameOver_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_7D64),
        crate::platform::rel(0x807D_7CA4),
        crate::platform::rel(0x8061_C0A0),
        crate::platform::rel(0x8082_4BF0),
    );
}

/// Destroys one registered `dGameOver_c` state object.
///
/// # Original
/// `FUN_8061c0a0`, `0x8061C0A0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8061c0a0_FUN_8061c0a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_game_over_state_8061c0a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8061bc80` at `0x8061BC80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061bc80_FUN_8061bc80.c`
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
/// - Ghidra: `FUN_8061bc80` at `0x8061BC80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061bc80_FUN_8061bc80.c`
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
pub unsafe fn call_interface_slot_18_8061bc80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8061bcb0` at `0x8061BCB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061bcb0_FUN_8061bcb0.c`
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
/// - Ghidra: `FUN_8061bcb0` at `0x8061BCB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8061bcb0_FUN_8061bcb0.c`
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
pub unsafe fn call_interface_slot_c_8061bcb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
