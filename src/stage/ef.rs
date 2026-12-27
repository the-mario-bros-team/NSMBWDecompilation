//! `dEf`: 12 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DEfFollowEffect};
pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::layouts::{SVtableObjectS};
    use crate::game::layouts::{DEfFollowEffect};
    use crate::game::stage::*;


/// Builds an effect name for several players: with 2, 3 or 4 players the `Wm_xx`
/// name gets the prefix `Wm_01_`, `Wm_02_` or `Wm_03_` in place of `Wm_`; with one
/// player it is copied unchanged.
///
/// The destination is first filled with `strncpy(dst, src, 0x1E)`. In game
/// modes 2, 3 and 4 the first six bytes are replaced by `"Wm_01_"`, `"Wm_02_"`
/// or `"Wm_03_"` (at `0x80427A10`/`18`/`20`) and the remaining 0x18 bytes are
/// copied from `src+3`.
///
/// # Original
/// - Ghidra: `FUN_8008f920` at `0x8008F920` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f920_FUN_8008f920.c`
/// - observed: `0x802E19F8(dst, src, 0x1E)`; `0x8005FFB0()` selects the
///   prefix; `0x80004364` copies six prefix bytes and then the 0x18-byte
///   tail.
///
/// # Arguments
/// - `src`: source path-name string (`r3`).
/// - `dst`: destination buffer, at least 0x1E bytes (`r4`).
///
/// # Side effects
/// Writes `dst`; no global state changes.
///
/// # Safety
/// `dst` must be 0x1E writable bytes and `src` a NUL-terminated string.
///
/// # Confidence
/// high - the copy sizes are explicit and the three prefixes are readable
/// ASCII in the shipped image.
pub unsafe fn ddyl_path_build(src: usize, dst: usize) {
    // observed 0x8008F93C..0x8008F94C: `r3` is the name (`r29`), `r4` the
    // buffer (`r30`); `strncpy(r30, r29, 30)`.
    platform::call3(STRNCPY_PAD, dst as u32, src as u32, 0x1e);
    let mode = call0_ret(GAME_MODE_CODE);
    let mut prefixed = false;
    if mode == 2 {
        platform::call3(MEMMOVE_BYTES, dst as u32, DDYL_PATH_PREFIX_2 as u32, 6);
        prefixed = true;
    } else if mode == 3 {
        platform::call3(MEMMOVE_BYTES, dst as u32, DDYL_PATH_PREFIX_3 as u32, 6);
        prefixed = true;
    } else if mode == 4 {
        platform::call3(MEMMOVE_BYTES, dst as u32, DDYL_PATH_PREFIX_4 as u32, 6);
        prefixed = true;
    }
    if prefixed {
        platform::call3(
            MEMMOVE_BYTES,
            (dst + 6) as u32,
            (src + 3) as u32,
            0x18,
        );
    }
}

/// Creates an effect under its multiplayer name: builds the name, then calls the
/// effect creation at `0x8016C890` with the four options.
///
/// # Original
/// - Ghidra: `FUN_8008f9f0` at `0x8008F9F0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008f9f0_FUN_8008f9f0.c`
/// - observed: `0x8008F920(name, stack[40]); 0x8016C890(stack, a2, a3, a4,
///   a5);`
///
/// # Arguments
/// - `name`: source path name.
/// - `a2..a5`: loader options.
///
/// # Safety
/// The stack buffer is local; the loader must accept this argument count.
///
/// # Confidence
/// high - the five-argument call and the buffer size are explicit.
pub unsafe fn ddyl_path_invoke(name: u32, a2: u32, a3: u32, a4: u32, a5: u32) {
    let mut path = crate::platform::GuestLocal::new( [0u8;
 40]);
    ddyl_path_build(name as usize, path.as_mut_ptr() as usize);
    platform::call5(
        DDYL_LOAD_PATH,
        path.as_ptr() as u32,
        a2,
        a3,
        a4,
        a5,
    );
}

/// Builds a path and invokes the object's `+0xA0` virtual method.
///
/// # Original
/// - Ghidra: `FUN_8008fa60` at `0x8008FA60` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fa60_FUN_8008fa60.c`
/// - observed: `__savegprlr_27` prologue; `r3` is the owner (`mr r27,r3`)
///   and `r4` the path name (`mr r3,r4` before `bl 0x8008F920`); the owner's
///   `[owner]+0xA0` is called as `(owner, path, a3, a4, a5, a6)`.
///
/// # Arguments
/// - `owner`: object receiving the call (`r3`).
/// - `name`: source path name (`r4`).
/// - `a3..a6`: forwarded arguments.
///
/// # Safety
/// `owner` and its vtable must be valid; the `+0xA0` entry takes six words.
///
/// # Confidence
/// medium - the register split is recovered from the unchanged `r3`/`r4`; the
/// virtual slot's argument count is observed.
pub unsafe fn ddyl_path_vtable_call(
    owner: u32,
    name: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,) {
    let mut path = crate::platform::GuestLocal::new( [0u8;
 56]);
    ddyl_path_build(name as usize, path.as_mut_ptr() as usize);
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let function = read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    platform::call6(
        function,
        owner,
        path.as_ptr() as u32,
        a3,
        a4,
        a5,
        a6,
    );
}

/// Twin of [`ddyl_path_vtable_call`] with a separate entry address.
///
/// # Original
/// - Ghidra: `FUN_8008fae0` at `0x8008FAE0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fae0_FUN_8008fae0.c`
/// - observed: identical body to `0x8008FA60`.
///
/// # Arguments
/// - `owner`, `name`, `a3..a6`: see [`ddyl_path_vtable_call`].
///
/// # Safety
/// Same requirements as [`ddyl_path_vtable_call`].
///
/// # Confidence
/// medium - same reasoning as the sibling.
pub unsafe fn ddyl_path_vtable_call_b(
    owner: u32,
    name: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,) {
    let mut path = crate::platform::GuestLocal::new( [0u8;
 56]);
    ddyl_path_build(name as usize, path.as_mut_ptr() as usize);
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let function = read_u32(vtable + crate::game::vslot::D_EF_FOLLOW_EFFECT_CREATE_EFFECT) as usize;
    platform::call6(
        function,
        owner,
        path.as_ptr() as u32,
        a3,
        a4,
        a5,
        a6,
    );
}

/// Creates an effect for a player: keeps the player number at `r13-0x83B8` for the
/// length of the call to `0x8016C890`, then sets it back to `-1`.
///
/// # Original
/// - Ghidra: `FUN_8008fb60` at `0x8008FB60` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fb60_FUN_8008fb60.c`
/// - observed: `*(r13-0x7C48) = path_id; 0x8016C890(a2..a6);
///   *(r13-0x7C48) = -1;`
///
/// # Arguments
/// - `path_id`: value stored in the current-path global.
/// - `a2..a6`: loader path and options.
///
/// # Side effects
/// Writes the global at `0x80427A38` around the call.
///
/// # Safety
/// The loader must accept the five-word argument list.
///
/// # Confidence
/// high - two stores and one five-argument call.
pub unsafe fn ddyl_loader_call(path_id: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    platform::call5(DDYL_LOAD_PATH, a2, a3, a4, a5, a6);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

/// Starts or keeps a player's held effect: keeps the player number set while
/// calling virtual slot `+0xA0` of the effect object.
///
/// # Original
/// - Ghidra: `FUN_8008fba0` at `0x8008FBA0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fba0_FUN_8008fba0.c`
/// - observed: `*(r13-0x7C48) = path_id; (**(code**)(*owner+0xA0))(owner,
///   a3..a7); *(r13-0x7C48) = -1;`
///
/// # Arguments
/// - `path_id`: value stored in the current-path global.
/// - `owner`: object whose virtual slot is called.
/// - `a3..a7`: forwarded arguments.
///
/// # Safety
/// `owner` and its vtable must be valid.
///
/// # Confidence
/// high - the virtual dispatch and both global stores are explicit.
pub unsafe fn ddyl_loader_vtable_call(
    path_id: u32,
    owner: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let function = read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    platform::call6(function, owner, a3, a4, a5, a6, a7);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

/// Starts an effect that follows a player: like [`ddyl_loader_vtable_call`], at a
/// separate entry address.
///
/// # Original
/// - Ghidra: `FUN_8008fbf0` at `0x8008FBF0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fbf0_FUN_8008fbf0.c`
/// - observed: identical body to `0x8008FBA0`.
///
/// # Arguments
/// - `path_id`, `owner`, `a3..a7`: see [`ddyl_loader_vtable_call`].
///
/// # Safety
/// Same requirements as [`ddyl_loader_vtable_call`].
///
/// # Confidence
/// high - same body as the sibling.
pub unsafe fn ddyl_loader_vtable_call_b(
    path_id: u32,
    owner: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    let vtable = SVtableObjectS::at(owner as usize).vtable() as usize;
    let function = read_u32(vtable + crate::game::vslot::D_EF_FOLLOW_EFFECT_CREATE_EFFECT) as usize;
    platform::call6(function, owner, a3, a4, a5, a6, a7);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

/// Creates an effect for a player under its multiplayer name (`0x8008F9F0`), with
/// the player number set during the call.
///
/// # Original
/// - Ghidra: `FUN_8008fc40` at `0x8008FC40` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fc40_FUN_8008fc40.c`
/// - observed: `*(r13-0x7C48) = path_id; 0x8008F9F0(a2..a6);
///   *(r13-0x7C48) = -1;`
///
/// # Arguments
/// - `path_id`: value stored in the current-path global.
/// - `a2..a6`: forwarded to [`ddyl_path_invoke`].
///
/// # Safety
/// Same requirements as [`ddyl_path_invoke`].
///
/// # Confidence
/// high - two stores and one call.
pub unsafe fn ddyl_loader_path_call(path_id: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    // `bl 0x8008F9F0`, called by address as the listing does.
    platform::call5(0x8008_F9F0, a2, a3, a4, a5, a6);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

/// Held effect of a player under its multiplayer name: runs
/// [`ddyl_path_vtable_call`] with the player number set.
///
/// # Original
/// - Ghidra: `FUN_8008fc80` at `0x8008FC80` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fc80_FUN_8008fc80.c`
/// - observed: `*(r13-0x7C48) = path_id; 0x8008FA60(a2..a7);
///   *(r13-0x7C48) = -1;`
///
/// # Arguments
/// - `path_id`: value stored in the current-path global.
/// - `a2..a7`: forwarded to [`ddyl_path_vtable_call`].
///
/// # Safety
/// Same requirements as [`ddyl_path_vtable_call`].
///
/// # Confidence
/// high - two stores and one call.
pub unsafe fn ddyl_loader_path_vtable_call(
    path_id: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    ddyl_path_vtable_call(a2, a3, a4, a5, a6, a7);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

/// Following effect of a player under its multiplayer name: runs
/// [`ddyl_path_vtable_call_b`] with the player number set.
///
/// # Original
/// - Ghidra: `FUN_8008fcd0` at `0x8008FCD0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8008fcd0_FUN_8008fcd0.c`
/// - observed: `*(r13-0x7C48) = path_id; 0x8008FAE0(a2..a7);
///   *(r13-0x7C48) = -1;`
///
/// # Arguments
/// - `path_id`: value stored in the current-path global.
/// - `a2..a7`: forwarded to [`ddyl_path_vtable_call_b`].
///
/// # Safety
/// Same requirements as [`ddyl_path_vtable_call_b`].
///
/// # Confidence
/// high - two stores and one call.
pub unsafe fn ddyl_loader_path_vtable_call_b(
    path_id: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,) {
    write_u32(G_DDYL_CURRENT_PATH, path_id);
    ddyl_path_vtable_call_b(a2, a3, a4, a5, a6, a7);
    write_u32(G_DDYL_CURRENT_PATH, 0xffff_ffff);
}

// ---------------------------------------------------------------------------
// 0x8009AEC0
// ---------------------------------------------------------------------------

/// Constructs the thin wrapper object and installs `&DAT_80308A80`.
///
/// `0x802D7AA0` builds the base sub-object with `this` already in `r3`, then the
/// vtable word is written at `+0`. This is the same sub-object pair wave 29
/// builds at `+0x68` of the motion block variant.
///
/// # Original
/// - Ghidra: `FUN_8009aec0` at `0x8009AEC0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009aec0_FUN_8009aec0.c`
/// - observed: `FUN_802d7aa0();`, `*param_1 = &DAT_80308a80;` and
///   `return param_1;`.
///
/// # Arguments
/// - `this`: storage of the wrapper (at least four bytes).
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs the `0x80308A80` vtable through the base constructor.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - both the base call and the store are literal.
pub unsafe fn d_ef_follow_effect_construct(this: usize) -> usize {
    platform::call1(W29_SUBOBJECT_CTOR, this as u32);
    DEfFollowEffect::at(this).set_unk_0(W29_VTABLE_SUBOBJECT as u32);
    this
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80046410 - reset the member through 0x802D7B20, then free
// ---------------------------------------------------------------------------

/// Resets the object's member state through `0x802D7B20` and then, when
/// `destroy` is positive, frees `this` through `0x802B9280`.
///
/// Sixth copy of the [`state_virtual_id_destroy_800418c0`] shape.
///
/// # Original
/// - Ghidra: `FUN_80046410` at `0x80046410` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80046410_FUN_80046410.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802D7B20(this, 0)` whenever `this` is non-null, then may call
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the guard, the comma expression and both call targets are literal.
pub unsafe fn d_ef_follow_effect_destruct(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W87_MEMBER_RESET_802D7B20, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}
}

