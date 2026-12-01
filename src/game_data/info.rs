//! `dInfo_c`: 23 functions.
//!
//! Moved from `src/game/bases.rs`, `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::bases::*;


/// Clears the given bits of the global flag word `0x80429F80`.
///
/// # Original
/// - Ghidra: `FUN_80614d40` at `0x80614d40` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614d40_FUN_80614d40.c`
///
/// # Arguments
/// * `mask` - bits to clear.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80429F80 &= !mask`.
///
/// # Safety
/// None; the word is writable BSS.
///
/// # Confidence
/// high - a single masked read-modify-write.
pub unsafe fn fn_80614d40(mask: u32) {
    platform::write_u32(0x8042_9F80, platform::read_u32(0x8042_9F80) & !mask);
}

/// Registers the five `dEventOpeningTitle_c` state descriptors.
///
/// The states are `WipeOutEndWait`, `OpenAnimeEndWait`,
/// `PressButtonDispWait`, `PressButtonExitWait` and
/// `PressButtonExitAnimeEndWait`. All use the shared state vtable `0x807D5F58`
/// and the destructor [`fn_80615340`].
///
/// # Original
/// `FUN_80614f40`, `0x80614F40`, 1,012 bytes,
/// `work/ghidra/rel-d_basesNP/export/80614f40_FUN_80614f40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds five 0x30-byte descriptors from `0x80823EF0` through `0x80823FF0`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn fn_80614f40() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_3EF0),
        crate::platform::rel(0x807D_5E54), // dEventOpeningTitle_c::StateID_WipeOutEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DA0),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3EE0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3F30),
        crate::platform::rel(0x807D_5E84), // dEventOpeningTitle_c::StateID_OpenAnimeEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DC4),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3F20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3F70),
        crate::platform::rel(0x807D_5EB4), // dEventOpeningTitle_c::StateID_PressButtonDispWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5DE8),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3F60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3FB0),
        crate::platform::rel(0x807D_5EE8), // dEventOpeningTitle_c::StateID_PressButtonExitWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5E0C),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3FA0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3FF0),
        crate::platform::rel(0x807D_5F1C), // dEventOpeningTitle_c::StateID_PressButtonExitAnimeEndWait
        crate::platform::rel(0x807D_5F58),
        crate::platform::rel(0x807D_5E30),
        crate::platform::rel(0x8061_5340),
        crate::platform::rel(0x8082_3FE0),
    );
}

/// Destroys one registered `dEventOpeningTitle_c` state object.
///
/// # Original
/// `FUN_80615340`, `0x80615340`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80615340_FUN_80615340.c`.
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
pub unsafe fn fn_80615340(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80614ee0` at `0x80614EE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ee0_FUN_80614ee0.c`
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
/// - Ghidra: `FUN_80614ee0` at `0x80614EE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614ee0_FUN_80614ee0.c`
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
pub unsafe fn fn_80614ee0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80614f10` at `0x80614F10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614f10_FUN_80614f10.c`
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
/// - Ghidra: `FUN_80614f10` at `0x80614F10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80614f10_FUN_80614f10.c`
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
pub unsafe fn fn_80614f10(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0xC)
}
}

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::stage::*;


/// Constructs the course manager in place.
///
/// # Original
/// - Ghidra: `FUN_800bb090` at `0x800BB090` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb090_FUN_800bb090.c`
/// - observed: `*this = &DAT_80315ba0; FUN_8008ed70(this+8);
///   *(r13-0x5704) = this; FUN_800bb130(this); return this;`
///
/// # Arguments
/// - `this`: address of the course-manager block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Installs the vtable, constructs the embedded stage slot and registers the
/// object in `*(r13-0x5704)`.
///
/// # Safety
/// `this..this+0xB5C` must be writable.
///
/// # Confidence
/// high - the vtable, the embedded slot and the global store are explicit. The
/// `0xB5C` size is inferred from the highest byte written by
/// [`course_manager_reset`].
pub unsafe fn course_manager_construct(this: usize) -> usize {
    write_u32(this, COURSE_MANAGER_VTABLE as u32);
    stage_slot_construct(this + 8);
    write_u32(G_STAGE_SLOT_OWNER, this as u32);
    course_manager_set_defaults(this);
    this
}

/// Sets the default object order and layer words of the course manager.
///
/// # Original
/// - Ghidra: `FUN_800bb130` at `0x800BB130` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb130_FUN_800bb130.c`
/// - observed: writes `0x80354E64=1`, `0x80354E60=0`, `0x80354E68=3`,
///   `0x80354E6C=2` and `this+0x388/+0x38C/+0x390=0`, `this+0x384=3`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Initialises the object-order table used by
/// [`course_manager_load_course`] and four manager words.
///
/// # Safety
/// `this+0x384..this+0x393` must be writable.
///
/// # Confidence
/// high - every store is explicit; the word roles are inferred from the later
/// index loops.
pub unsafe fn course_manager_set_defaults(this: usize) {
    write_u32(COURSE_ORDER_B + 4, 1);
    write_u32(COURSE_ORDER_B, 0);
    write_u32(this + 0x388, 0);
    write_u32(COURSE_ORDER_B + 8, 3);
    write_u32(this + 0x38c, 0);
    write_u32(COURSE_ORDER_B + 0xc, 2);
    write_u32(this + 0x390, 0);
    write_u32(this + 0x384, 3);
}

/// Clears the six 8-entry object groups of the course manager.
///
/// # Original
/// - Ghidra: `FUN_800bb170` at `0x800BB170` (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb170_FUN_800bb170.c`
/// - observed: 20 scalar fields are cleared first; the loop runs six times
///   with `base = this + i*0x80` and writes eight
///   `{0, 0xFFFFFFFF, 2, 0}` groups at `base+0xA0`, then the per-stage words,
///   bytes and `-1` slots.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Overwrites `+0x040..+0x3FC` of the manager.
///
/// # Safety
/// `this..this+0x3FD` must be writable.
///
/// # Confidence
/// high - the loop bounds and every offset are explicit. The
/// `i*2+1 == 4` test never fires because `i*2` is even; it is reproduced so the
/// original branch structure stays visible.
pub unsafe fn course_manager_clear_entries(this: usize) {
    write_u32(this + 0x40, 0);
    write_u32(this + 0x44, 0);
    write_u32(this + 0x9c, 0);
    write_u32(this + 0x48, 0xffff_ffff);
    write_u32(this + 0x374, 0);
    write_u32(this + 0x378, 0);
    write_u32(this + 0x37c, 0);
    write_u32(this + 0x4c, 0);
    write_u32(this + 0x370, 0);
    write_u8(this + 0x394, 0);
    write_u8(this + 0x380, 0);
    write_u32(this + 0x50, 0xff);
    write_u32(this + 0x54, 0xff);
    write_u32(this + 0x58, 0xff);
    write_u32(this + 0x60, 0);
    write_u32(this + 0x64, 0);
    write_u32(this + 0x68, 0);
    write_u8(this + 0x3b3, 0);
    write_u8(this + 0x98, 0);
    write_u32(this + 0x5c, 0);
    for i in 0..6usize {
        let base = this + i * 0x80;
        for group in 0..4usize {
            let field = base + 0xa0 + group * 0x10;
            write_u32(field, 0);
            write_u32(field + 4, 0xffff_ffff);
            write_u32(field + 8, 2);
            write_u8(field + 0xc, 0);
        }
        let first = i * 2;
        let first_hit = first == 4;
        write_u32(this + i * 8 + 0x348, if first_hit { 1 } else { 0 });
        write_u32(this + i * 8 + 0x320, if first_hit { 2 } else { 0 });
        write_u8(this + first + 0x395, 0x2a);
        write_u8(this + first + 0x3a9, 0);
        write_u32(this + i * 8 + 0x70, 0xffff_ffff);
        for group in 4..8usize {
            let field = base + 0xa0 + group * 0x10;
            write_u32(field, 0);
            write_u32(field + 4, 0xffff_ffff);
            write_u32(field + 8, 2);
            write_u8(field + 0xc, 0);
        }
        let second = first + 1;
        let second_hit = second == 4;
        write_u32(this + i * 8 + 0x34c, if second_hit { 1 } else { 0 });
        write_u32(this + i * 8 + 0x324, if second_hit { 2 } else { 0 });
        write_u8(this + second + 0x395, 0x2a);
        write_u8(this + second + 0x3a9, 0);
        write_u32(this + i * 8 + 0x74, 0xffff_ffff);
    }
}

/// Resets the course manager before a course change.
///
/// # Original
/// - Ghidra: `FUN_800bb400` at `0x800BB400` (352 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb400_FUN_800bb400.c`
/// - observed: sets the mode word to `2`, clears `0x80315B98`, stores `-1` in
///   `+0xAF4`, calls `FUN_800bb170`, resets the embedded stage slot, clears two
///   44-byte blocks (twice), clears `+0xAEC/+0xAF0`, calls `FUN_800bb560` and
///   clears `+0xB5B`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Resets the manager, its stage slot and its tile/object lists.
///
/// # Safety
/// `this..this+0xB5C` must be writable.
///
/// # Confidence
/// high - the two 0x2C-byte blocks are the only compressed part; their literal
/// byte ranges are 0xAFE..0xB29 and 0xB2A..0xB55 plus the two byte pairs.
pub unsafe fn course_manager_reset(this: usize) {
    write_u32(G_COURSE_MODE, 2);
    write_u32(STAGE_SLOT_ACTIVE, 0);
    write_u32(this + 0xaf4, 0xffff_ffff);
    course_manager_clear_entries(this);
    stage_slot_reset(this + 8);
    write_u32(this + 0xaf8, 0);
    write_u8(this + 0xafc, 0);
    for i in 0..2usize {
        for byte in 0..44usize {
            write_u8(this + i * 0x2c + 0xafe + byte, 0);
        }
        write_u8(this + i * 2 + 0xb56, 0);
        write_u8(this + i * 2 + 0xb57, 0);
    }
    write_u32(this + 0xaec, 0);
    write_u32(this + 0xaf0, 0);
    course_manager_clear_tile_lists(this);
    write_u8(this + 0xb5b, 0);
}

/// Clears the two per-stage tile/object pointer tables.
///
/// # Original
/// - Ghidra: `FUN_800bb560` at `0x800BB560` (536 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb560_FUN_800bb560.c`
/// - observed: four 0xC0-byte groups clear 24 words at `+0x404+8*j` and 24 at
///   `+0x774+8*j`; a fifth partial group starts at `+0x704`; finally ten
///   8-byte records at `+0x720` and ten at `+0xA90` get `{10, 0x2A, 0}`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Clears `+0x3EC..+0x3F8`, the strided words at `+0x404..+0xADC` and the
/// twenty 8-byte records.
///
/// # Safety
/// `this..this+0xAE0` must be writable.
///
/// # Confidence
/// high - the unrolled clears are reproduced by the same stride/limits; the
/// record meaning is unknown.
pub unsafe fn course_manager_clear_tile_lists(this: usize) {
    write_u32(this + 0x3ec, 0);
    write_u32(this + 0x3f0, 0);
    write_u32(this + 0x3f4, 0);
    write_u32(this + 0x3f8, 0);
    for i in 0..4usize {
        let base = this + i * 0xc0;
        for j in 0..24usize {
            write_u32(base + 0x404 + j * 8, 0);
            write_u32(base + 0x774 + j * 8, 0);
        }
    }
    let tail = this + 0x300;
    for j in 0..4usize {
        write_u32(tail + 0x404 + j * 8, 0);
        write_u32(tail + 0x774 + j * 8, 0);
    }
    for i in 0..10usize {
        write_u8(this + 0x720 + i * 8, 10);
        write_u8(this + 0x721 + i * 8, 0x2a);
        write_u32(this + 0x724 + i * 8, 0);
        write_u8(this + 0xa90 + i * 8, 10);
        write_u8(this + 0xa91 + i * 8, 0x2a);
        write_u32(this + 0xa94 + i * 8, 0);
    }
}

/// Applies one 0x10-byte course descriptor to the manager and asks the scene
/// to switch to stage scene `7`.
///
/// # Original
/// - Ghidra: `FUN_800bb780` at `0x800BB780` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb780_FUN_800bb780.c`
/// - observed: copies `record[0]`, byte `+4..+7`, word `+8` and word `+0xC`
///   into `0x80315B90..0x80315B9F`; for mode `0x26` remaps the low id byte
///   through `0x800CE250`/`0x802F0D28`; then calls
///   `FUN_800bb8f0(this)` and `FUN_800e1e60(7, (byte6 & 0xF) << 8 | byte5, 0)`.
///
/// # Arguments
/// - `this`: course manager.
/// - `record`: 0x10-byte course descriptor.
///
/// # Side effects
/// Rewrites the shared course info bytes and reloads the course tables.
///
/// # Safety
/// `record..record+0x10` must be readable; `*(r13-0x5640)` must be a live
/// world-map object when the mode byte is `0x26`.
///
/// # Confidence
/// medium - the field copies are observed. The mode byte is byte 1 of the
/// `+0xC` word, and the mode-`0x26` branch writes only bytes `+2`/`+3`; this
/// was confirmed against the shipped `stw`/`lbz`/`stb` sequence because
/// Ghidra's overlapping `_DAT_` symbol prints the store as a shifted byte
/// assignment and a `CONCAT`. The meaning of bytes `+2`/`+3` is unknown.
pub unsafe fn course_manager_set_course(this: usize, record: usize) {
    if read_u32(G_COURSE_MODE) & 0x10 != 0 {
        let owner = read_u32(G_STAGE_SLOT_OWNER) as usize;
        write_u8(owner + 0x380, 1);
    }
    // observed in the shipped instructions at `0x800BB7C0..0x800BB834`:
    // `stw r0,0xC(r30)` stores the whole word at `0x80315B9C`; `lbz
    // r0,0xD(r30)` then reads its byte 1 as the mode, and the `0x26` branch
    // only stores bytes `+2`/`+3` of that word. Ghidra's overlapping `_DAT_`
    // symbol prints this as a shifted byte assignment and a `CONCAT` word.
    write_u32(COURSE_INFO_B90, read_u32(record));
    let word = read_u32(record + 0xc);
    write_u32(STAGE_SLOT_ID, word);
    let is_star_course = read_u8(STAGE_SLOT_MODE) == 0x26;
    write_u8(COURSE_INFO_B94, read_u8(record + 4));
    write_u8(COURSE_INFO_B95, read_u8(record + 5));
    write_u8(COURSE_INFO_B96, read_u8(record + 6));
    write_u8(COURSE_INFO_B97, read_u8(record + 7));
    write_u32(STAGE_SLOT_ACTIVE, read_u32(record + 8));
    if is_star_course {
        let owner = platform::call2(WORLD_MAP_OWNER, read_u32(G_WORLD_STATE), 0xffff_ffff);
        let id_byte = read_u8(STAGE_SLOT_ID);
        let layer = platform::call2(COURSE_LAYER_LOOKUP, owner, id_byte as u32);
        // observed: `(u32)((layer & 0xFF) - 1) * 4`, with 32-bit wrap.
        let map_offset = (layer & 0xff).wrapping_sub(1).wrapping_mul(4);
        let mapped = read_u32(COURSE_LAYER_MAP + map_offset as usize) as u8;
        write_u8(STAGE_SLOT_ID + 2, id_byte);
        write_u8(STAGE_SLOT_ID + 3, mapped);
    }
    course_manager_load_course(this);
    let scene_arg = ((read_u8(COURSE_INFO_B96) & 0xf) as u32) << 8
        | read_u8(COURSE_INFO_B95) as u32;
    platform::call3(SCENE_REQUEST, 7, scene_arg, 0);
}

/// Copies the manager fields into the shared course-state block and rebuilds
/// the id-indexed tables.
///
/// # Original
/// - Ghidra: `FUN_800bb8f0` at `0x800BB8F0` (632 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb8f0_FUN_800bb8f0.c`
/// - observed: copies `this+0xC..+0x380` into `0x80358D58..0x80358D88`, runs
///   the two-pair loop over `0x80354E50`/`0x80354E60` filling the four
///   id-indexed tables, calls `FUN_8008ee00(this+8)`, chooses `+0xAF4` from
///   the mode, and calls `FUN_80101fd0` three times with either `4` or
///   `slot+0x20+i*4`.
///
/// # Arguments
/// - `this`: course manager.
///
/// # Side effects
/// Rewrites the global course state, the embedded stage slot, `+0x60..+0x6C`
/// and `+0xAF4`, then updates three stage actors.
///
/// # Safety
/// The manager, the global tables and the stage slot must be readable/writable.
///
/// # Confidence
/// medium - the table stores are explicit; the per-id meanings are inferred
/// from the field placement. Two bytes (`r13-0x5507`/`-0x54FF`) are copied
/// from their neighbours exactly as printed.
pub unsafe fn course_manager_load_course(this: usize) {
    write_u32(COURSE_STATE, read_u32(this + 0xc));
    write_u32(COURSE_STATE + 4, read_u32(this + 0x10));
    write_u32(COURSE_STATE + 8, read_u32(this + 0x14));
    write_u32(COURSE_STATE + 0xc, read_u32(this + 0x18));
    write_u32(COURSE_STATE + 0x10, read_u32(this + 0x1c));
    write_u8(COURSE_STATE + 0x14, read_u8(this + 0x20));
    write_u8(COURSE_STATE + 0x15, read_u8(this + 0x21));
    write_u8(COURSE_STATE + 0x16, read_u8(this + 0x22));
    write_u8(COURSE_STATE + 0x17, read_u8(this + 0x23));
    write_u8(COURSE_STATE + 0x18, read_u8(this + 0x24));
    write_u32(COURSE_STATE + 0x1c, read_u32(this + 0x28));
    write_u32(COURSE_STATE + 0x20, read_u32(this + 0x2c));
    write_u32(COURSE_STATE + 0x24, read_u32(this + 0x30));
    write_u32(COURSE_STATE + 0x28, read_u32(this + 0x34));
    write_u32(COURSE_STATE + 0x2c, read_u32(this + 0x38));
    write_u8(COURSE_STATE + 0x30, read_u8(this + 0x380));
    let mut order_b = COURSE_ORDER_B;
    let mut order_a = COURSE_ORDER_A;
    let mut counter = 0u32;
    for _ in 0..2 {
        let id_a = read_u32(order_b);
        let first = read_u32(order_a);
        write_u32(COURSE_STATE + 0x44 + id_a as usize * 4, counter);
        let second = read_u32(order_a + 4);
        // observed: `((-v) | v) >> 31` split by Ghidra into top-byte tests;
        // the value is 1 for every non-zero id and 0 for zero.
        write_u8(
            COURSE_STATE + 0x64 + id_a as usize,
            if first != 0 { 1 } else { 0 },
        );
        write_u32(
            COURSE_STATE + 0x54 + id_a as usize * 4,
            read_u32(COURSE_ID_70 + id_a as usize * 4),
        );
        write_u32(
            COURSE_STATE + 0x78 + id_a as usize * 4,
            read_u32(COURSE_ID_90 + id_a as usize * 4),
        );
        order_a += 8;
        let id_b = read_u32(order_b + 4);
        order_b += 8;
        let word_a0 = read_u32(COURSE_ID_A0 + id_a as usize * 4);
        write_u32(
            COURSE_STATE + 0x88 + id_a as usize * 4,
            read_u32(COURSE_ID_80 + id_a as usize * 4),
        );
        write_u32(COURSE_STATE + 0x68 + id_a as usize * 4, word_a0);
        write_u32(COURSE_STATE + 0x44 + id_b as usize * 4, counter + 1);
        counter += 2;
        let word_80 = read_u32(COURSE_ID_80 + id_b as usize * 4);
        write_u8(
            COURSE_STATE + 0x64 + id_b as usize,
            if second != 0 { 1 } else { 0 },
        );
        let word_a0_b = read_u32(COURSE_ID_A0 + id_b as usize * 4);
        write_u32(
            COURSE_STATE + 0x54 + id_b as usize * 4,
            read_u32(COURSE_ID_70 + id_b as usize * 4),
        );
        write_u32(
            COURSE_STATE + 0x78 + id_b as usize * 4,
            read_u32(COURSE_ID_90 + id_b as usize * 4),
        );
        write_u32(COURSE_STATE + 0x88 + id_b as usize * 4, word_80);
        write_u32(COURSE_STATE + 0x68 + id_b as usize * 4, word_a0_b);
    }
    write_u32(COURSE_STATE + 0x40, read_u32(G_COURSE_VALUE_59C0));
    if read_u8(STAGE_SLOT_MODE) != 0x29 {
        write_u32(this + 0x60, 0);
    }
    write_u32(this + 0x64, 0);
    write_u32(this + 0x68, 0);
    write_u8(this + 0x6c, 0);
    write_u32(G_COURSE_FLAG_5484, 0);
    stage_slot_refresh(this + 8);
    let mode = read_u8(STAGE_SLOT_MODE);
    let ordinary_mode = (mode < 0x19 || mode > 0x1f) && mode != 0x28;
    if ordinary_mode {
        write_u32(this + 0xaf4, read_u32(this + 0xc));
    } else {
        write_u32(this + 0xaf4, 0xffff_ffff);
    }
    if (read_u32(this + 0xaf4) as i32) < 0 {
        for i in 0..3u32 {
            platform::call2(STAGE_ACTOR_SETUP, i, 4);
        }
    } else {
        for i in 0..3usize {
            platform::call2(
                STAGE_ACTOR_SETUP,
                i as u32,
                read_u32(this + 8 + 0x20 + i * 4),
            );
        }
    }
    write_u8(G_COURSE_FLAG_5507, read_u8(G_COURSE_FLAG_5508));
    write_u8(G_COURSE_FLAG_54FF, read_u8(G_COURSE_FLAG_5500));
}

/// Stores one 0x10-byte descriptor in the manager's `(x, y)` object grid.
///
/// # Original
/// - Ghidra: `FUN_800bbb70` at `0x800BBB70` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbb70_FUN_800bbb70.c`
/// - observed: `base = this + x*0x40 + y*0x10`;
///   `base[0xA0..0xA8] = desc[0..2]`, `*(u8*)(base+0xAC) = desc[3]`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `descriptor`: 0x10-byte source record.
///
/// # Side effects
/// Writes one grid cell.
///
/// # Safety
/// `this + x*0x40 + y*0x10 + 0xAC` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the address arithmetic and four loads/stores are explicit.
pub unsafe fn course_manager_set_tile_entry(this: usize, x: u32, y: u32, descriptor: usize) {
    let base = this + x as usize * 0x40 + y as usize * 0x10;
    write_u32(base + 0xa0, read_u32(descriptor));
    write_u32(base + 0xa4, read_u32(descriptor + 4));
    write_u32(base + 0xa8, read_u32(descriptor + 8));
    write_u8(base + 0xac, read_u8(descriptor + 0xc));
}

// ---------------------------------------------------------------------------

// Wave 39: course-manager cell and tile-table accessors (0x800B2350..0x800BBC70)

// ---------------------------------------------------------------------------

/// Returns the current stage-slot id byte.
///
/// # Original
/// - Ghidra: `FUN_800b2350` at `0x800B2350` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2350_FUN_800b2350.c`
/// - observed: `return DAT_80315b9c;` (the byte at `STAGE_SLOT_ID`).
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `STAGE_SLOT_ID` (`0x80315B9C`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80315B9C` must be readable.
///
/// # Confidence
/// high - the single byte load is literal; the byte is the existing
/// `STAGE_SLOT_ID` written by [`course_manager_set_course`].
pub unsafe fn fn_800b2350() -> u8 {
    read_u8(STAGE_SLOT_ID)
}

// ---------------------------------------------------------------------------
// 0x800B2360
// ---------------------------------------------------------------------------

/// Returns the current stage-slot mode byte.
///
/// # Original
/// - Ghidra: `FUN_800b2360` at `0x800B2360` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2360_FUN_800b2360.c`
/// - observed: `return DAT_80315b9d;` (the byte at `STAGE_SLOT_MODE`).
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `STAGE_SLOT_MODE` (`0x80315B9D`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80315B9D` must be readable.
///
/// # Confidence
/// high - the single byte load is literal; the byte is the existing
/// `STAGE_SLOT_MODE` written by [`course_manager_set_course`].
pub unsafe fn fn_800b2360() -> u8 {
    read_u8(STAGE_SLOT_MODE)
}

// ---------------------------------------------------------------------------
// 0x800BBBB0
// ---------------------------------------------------------------------------

/// Returns the address of one course-manager cell record.
///
/// # Original
/// - Ghidra: `FUN_800bbbb0` at `0x800BBBB0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbb0_FUN_800bbbb0.c`
/// - observed: `return this + x * 0x40 + y * 0x10 + 0xA0;` (the same base
///   arithmetic [`course_manager_set_tile_entry`] uses).
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
///
/// # Returns
/// `this + x * 0x40 + y * 0x10 + 0xA0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAC` must be addressable by the caller.
///
/// # Confidence
/// high - the address arithmetic is explicit and matches
/// [`course_manager_set_tile_entry`].
pub unsafe fn fn_800bbbb0(this: usize, x: u32, y: u32) -> usize {
    this + x as usize * 0x40 + y as usize * 0x10 + 0xa0
}

// ---------------------------------------------------------------------------
// 0x800BBBD0
// ---------------------------------------------------------------------------

/// Stores two words into one course-manager cell.
///
/// # Original
/// - Ghidra: `FUN_800bbbd0` at `0x800BBBD0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbd0_FUN_800bbbd0.c`
/// - observed: `base = this + x * 0x40 + y * 0x10`;
///   `base[0xA0] = word_a; base[0xA4] = word_b;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `word_a`, `word_b`: words for `+0xA0` and `+0xA4`.
///
/// # Side effects
/// Writes `+0xA0` and `+0xA4` of the cell.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xA8` must be writable; no bounds check
/// exists.
///
/// # Confidence
/// high - the base arithmetic and two stores are explicit.
pub unsafe fn fn_800bbbd0(this: usize, x: u32, y: u32, word_a: u32, word_b: u32) {
    let base = this + x as usize * 0x40 + y as usize * 0x10;
    write_u32(base + 0xa0, word_a);
    write_u32(base + 0xa4, word_b);
}

// ---------------------------------------------------------------------------
// 0x800BBBF0
// ---------------------------------------------------------------------------

/// Stores one word into the `+0xA8` slot of a course-manager cell.
///
/// # Original
/// - Ghidra: `FUN_800bbbf0` at `0x800BBBF0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbbf0_FUN_800bbbf0.c`
/// - observed: `*(this + x * 0x40 + y * 0x10 + 0xA8) = value;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `value`: word for `+0xA8`.
///
/// # Side effects
/// Writes `+0xA8` of the cell.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAC` must be writable; no bounds check
/// exists.
///
/// # Confidence
/// high - the single store is explicit.
pub unsafe fn fn_800bbbf0(this: usize, x: u32, y: u32, value: u32) {
    write_u32(this + x as usize * 0x40 + y as usize * 0x10 + 0xa8, value);
}

// ---------------------------------------------------------------------------
// 0x800BBC10
// ---------------------------------------------------------------------------

/// Loads one course-manager cell record into the destination.
///
/// # Original
/// - Ghidra: `FUN_800bbc10` at `0x800BBC10` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc10_FUN_800bbc10.c`
/// - observed: `base = this + x * 0x40 + y * 0x10`; copies three words
///   from `base + 0xA0..0xA8` to `dst[0..2]` and the byte at
///   `base + 0xAC` to `dst + 3` (a `u32`-pointer slot, i.e. `+0xC`).
///
/// # Arguments
/// - `this`: course manager.
/// - `x`, `y`: grid indices.
/// - `dst`: address of 13 writable bytes.
///
/// # Side effects
/// Writes the three words and the byte at `dst`.
///
/// # Safety
/// `this + x * 0x40 + y * 0x10 + 0xAD` must be readable; `dst..dst + 13`
/// must be writable.
///
/// # Confidence
/// high - the base arithmetic and four copies are explicit.
pub unsafe fn fn_800bbc10(this: usize, x: u32, y: u32, dst: usize) {
    let base = this + x as usize * 0x40 + y as usize * 0x10;
    write_u32(dst, read_u32(base + 0xa0));
    write_u32(dst + 4, read_u32(base + 0xa4));
    write_u32(dst + 8, read_u32(base + 0xa8));
    write_u8(dst + 0xc, read_u8(base + 0xac));
}

// ---------------------------------------------------------------------------
// 0x800BBC50
// ---------------------------------------------------------------------------

/// Stores one word into the indexed table at `manager + 0x320`.
///
/// # Original
/// - Ghidra: `FUN_800bbc50` at `0x800BBC50` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc50_FUN_800bbc50.c`
/// - observed: `*(this + index * 4 + 800) = value;` (`800` is decimal,
///   i.e. `+0x320`).
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
/// - `value`: word to store.
///
/// # Side effects
/// Writes `this + index * 4 + 0x320`.
///
/// # Safety
/// `this + index * 4 + 0x324` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the single store is explicit; the table role is inferred from
/// [`course_manager_clear_entries`], which clears the same `+0x320`
/// table as index `2` words.
pub unsafe fn fn_800bbc50(this: usize, index: u32, value: u32) {
    write_u32(this + index as usize * 4 + 0x320, value);
}

// ---------------------------------------------------------------------------
// 0x800BBC60
// ---------------------------------------------------------------------------

/// Stores one word into the indexed table at `manager + 0x348`.
///
/// # Original
/// - Ghidra: `FUN_800bbc60` at `0x800BBC60` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc60_FUN_800bbc60.c`
/// - observed: `*(this + index * 4 + 0x348) = value;`.
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
/// - `value`: word to store.
///
/// # Side effects
/// Writes `this + index * 4 + 0x348`.
///
/// # Safety
/// `this + index * 4 + 0x34C` must be writable; no bounds check exists.
///
/// # Confidence
/// high - the single store is explicit; the table role is inferred as in
/// [`fn_800bbc50`].
pub unsafe fn fn_800bbc60(this: usize, index: u32, value: u32) {
    write_u32(this + index as usize * 4 + 0x348, value);
}

// ---------------------------------------------------------------------------
// 0x800BBC70
// ---------------------------------------------------------------------------

/// Loads one word from the indexed table at `manager + 0x320`.
///
/// # Original
/// - Ghidra: `FUN_800bbc70` at `0x800BBC70` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bbc70_FUN_800bbc70.c`
/// - observed: `return *(this + index * 4 + 800);` (`800` is decimal,
///   i.e. `+0x320`; the matching store is [`fn_800bbc50`]).
///
/// # Arguments
/// - `this`: course manager.
/// - `index`: word index into the table.
///
/// # Returns
/// The word at `this + index * 4 + 0x320`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + index * 4 + 0x324` must be readable.
///
/// # Confidence
/// high - the single load is explicit.
pub unsafe fn fn_800bbc70(this: usize, index: u32) -> u32 {
    read_u32(this + index as usize * 4 + 0x320)
}

// ---------------------------------------------------------------------------
// 0x800BB3C0
// ---------------------------------------------------------------------------

/// Publishes one short message entry of a given kind.
///
/// The first argument is not used by the export: the record is re-resolved
/// from `r13-0x5640` with the `-1` selector and the kind is passed on as the
/// entry value.
///
/// # Original
/// - Ghidra: `FUN_800bb3c0` at `0x800BB3C0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bb3c0_FUN_800bb3c0.c`
/// - observed: `uVar1 = FUN_800e0380(*(undefined4 *)(unaff_r13 + -0x5640),
///   0xffffffff);` and `FUN_800ce330(uVar1,param_2,0);`.
///
/// # Arguments
/// - `_slot`: unused by the export.
/// - `kind`: entry value written by `0x800CE330`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One record lookup and one entry write.
///
/// # Safety
/// The course manager must be live.
///
/// # Confidence
/// high - both calls and the unused first argument are literal.
pub unsafe fn fn_800bb3c0(_slot: u32, kind: u32) {
    let record = platform::call2(W88_SLOT_OPEN, read_u32(G_WORLD_STATE), 0xffff_ffff);
    platform::call3(W88_SLOT_SET, record, kind, 0);
}
}

