//! `daEnRouletBlock_c`: 17 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `0x7D8`-byte `daEnRotarionGhost_c` actor.
///
/// The export installs a temporary vtable `0x80301EA8` after the base
/// constructor, primes the move helper at `+0x534`, then overwrites `+0x60`
/// with the class vtable `0x80B643F8` and initialises the model holder at
/// `+0x698`, two animation owners at `+0x6B8`/`+0x6F8` and the two
/// `0x803295D8`-rooted helper pairs at `+0x73C`/`+0x768`.
///
/// # Original
/// - Ghidra: `FUN_80af77b0` at `0x80AF77B0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af77b0_FUN_80af77b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x7D8` bytes and runs the base constructor plus six helper
/// initialisers.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - allocation size, both vtables and every field offset are literal.
pub unsafe fn fn_80af77b0() -> usize {
    let base = call1(FN_801628C0, 0x7D8) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        // observed: a base-class vtable is stored first and replaced below.
        platform::write_u32(base + 0x60, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B6_43F8));
        call1(FN_80069020, (base + 0x698) as u32);
        platform::write_u32(base + 0x6B4, 0);
        call1(FN_80169CD0, (base + 0x6B8) as u32);
        call1(FN_80169CD0, (base + 0x6F8) as u32);

        platform::write_u32(base + 0x738, 0);
        platform::write_u32(base + 0x73C, 0x8032_95D8);
        platform::write_u32(base + 0x740, 0);
        platform::write_u32(base + 0x744, 0);
        call1(FN_8016A5E0, (base + 0x748) as u32);
        platform::write_u32(base + 0x73C, 0x8032_9548);
        platform::write_u32(base + 0x764, 0);

        platform::write_u32(base + 0x768, 0x8032_95D8);
        platform::write_u32(base + 0x76C, 0);
        platform::write_u32(base + 0x770, 0);
        call1(FN_8016A5E0, (base + 0x774) as u32);
        platform::write_u32(base + 0x768, 0x8032_9578);
        platform::write_u32(base + 0x790, 0);
    }
    base
}

/// Constant producer: returns the fixed data pointer `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80af78a0` at `0x80AF78A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af78a0_FUN_80af78a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80af78a0() -> u32 {
    0x8037_7A04
}

/// Runs the release slot of whichever animation owner is active.
///
/// The byte at `+0x7D1` selects the owner at `+0x6F8` when set and the owner at
/// `+0x6B8` otherwise; both are released through vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80af7b20` at `0x80AF7B20` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7b20_FUN_80af7b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor; mode byte at `+0x7D1`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls one virtual release method.
///
/// # Safety
/// The selected owner must hold a vtable whose `+0x14` slot is callable.
///
/// # Confidence
/// medium - the branch, the offsets and the slot are literal; the meaning of
/// the mode byte is inferred from the two alternative owners.
pub unsafe fn fn_80af7b20(this: usize) -> u32 {
    let owner = if platform::read_u8(this + 0x7D1) == 0 {
        this + 0x6B8
    } else {
        this + 0x6F8
    };
    let vtable = platform::read_u32(owner) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, owner as u32);
    1
}

/// Releases the ghost's move helper at `+0x534`.
///
/// # Original
/// - Ghidra: `FUN_80af7b70` at `0x80AF7B70` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7b70_FUN_80af7b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls `0x8007F950` on `+0x534`.
///
/// # Safety
/// `+0x534` must be a live move helper.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn fn_80af7b70(this: usize) -> u32 {
    call1(FN_8007F950, (this + 0x534) as u32);
    1
}

/// Rebuilds the ghost's model transform and pushes it to the active owner.
///
/// Converts the actor position at `+0xAC..+0xB4` and the rotation triple at
/// `+0x100..+0x104` into a transform through `0x80064AF0`, builds the matrix at
/// `+0x7C` with `0x801C0BD0` (adding the constant at `0x80B314FC` to y), then
/// stores the yaw word and forwards the matrix and the motion block at `+0xDC`
/// to the owner selected by `+0x7D1`.
///
/// # Original
/// - Ghidra: `FUN_80af7ba0` at `0x80AF7BA0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7ba0_FUN_80af7ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor; matrix at `+0x7C`, mode at `+0x7D1`.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and updates the selected animation owner.
///
/// # Safety
/// `this` must be a live actor and the owner at `+0x6B8`/`+0x6F8` valid.
///
/// # Confidence
/// medium - every call and buffer is literal; the three matrix helpers are
/// identified by their call shape only.
pub unsafe fn fn_80af7ba0(this: usize) {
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

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        (read_f32(crate::platform::rel(0x80B3_14FC)) + position[1]) as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );

    // observed: the export copies the second halfword of the rotation triple
    // into the first slot of a two-halfword buffer.
    let mut yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(
        FN_8016EDD0,
        (this + 0x7C) as u32,
        yaw.as_mut_ptr() as u32,
    );

    let owner = if platform::read_u8(this + 0x7D1) == 0 {
        this + 0x6B8
    } else {
        this + 0x6F8
    };
    call2(FN_8016A170, owner as u32, (this + 0x7C) as u32);
    call2(FN_8016A150, owner as u32, (this + 0xDC) as u32);
    call2(FN_8016A1A0, owner as u32, 0);
}

/// Loads the `block_roulette` model and its three nodes.
///
/// The `+0x698` model holder is reset (size `0x20`, heap word `0x80377C48`)
/// and `0x800DF180` loads `block_roulette` from
/// `g3d/block_roulette.brres` into `+0x6B4`. The `block_roulette` node is
/// bound into `+0x6B8` and the `block_roulette` animation into `+0x73C`; the
/// `block_roulette_glass` node goes into `+0x768` and is blended against the
/// body holder, and the `block_roulette_empty` node into `+0x6F8`.
///
/// # Original
/// - Ghidra: `FUN_80af7ca0` at `0x80AF7CA0` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7ca0_FUN_80af7ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the owner from
///   the incoming `r3` (`mr r27,r3`).
///
/// # Arguments
/// * `owner` - block-roulette actor; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6B4`, `+0x738` and four holders, then finishes the model setup.
///
/// # Safety
/// The archive manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the three node names, the resource path, the element sizes and
/// every call are literal.
pub unsafe fn fn_80af7ca0(owner: usize) {
    call5(
        FN_800690C0,
        (owner + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(0x80B6_43B8), // "block_roulette"
        crate::platform::rel(0x80B6_439C), // "g3d/block_roulette.brres"
    );
    platform::write_u32(owner + 0x6B4, model);

    let mut body = crate::platform::GuestLocal::new( [0u32; 1]);
    body[0] = call2(FN_80239E30, (owner + 0x6B4) as u32, crate::platform::rel(0x80B6_43B8));
    let body_node = body[0];
    call6(
        FN_80169D90,
        (owner + 0x6B8) as u32,
        body.as_ptr() as u32,
        (owner + 0x698) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BF0, (owner + 0x6B8) as u32);

    let mut animation = crate::platform::GuestLocal::new( [0u32; 1]);
    animation[0] = call2(FN_8023A200, (owner + 0x6B4) as u32, crate::platform::rel(0x80B6_43B8));
    platform::write_u32(owner + 0x738, animation[0]);
    call6(
        FN_80166830,
        (owner + 0x73C) as u32,
        body.as_mut_ptr() as u32,
        animation.as_mut_ptr() as u32,
        (owner + 0x698) as u32,
        0,
        1,
    );
    let mut selection = crate::platform::GuestLocal::new( [platform::read_u32(owner + 0x738)]);
    call5(
        FN_80166BD0,
        (owner + 0x73C) as u32,
        (owner + 0x6B8) as u32,
        selection.as_mut_ptr() as u32,
        0,
        1,
    );
    let holder_vtable = platform::read_u32(owner + 0x6B8) as usize;
    call2(
        platform::read_u32(holder_vtable + 0x18) as usize,
        (owner + 0x6B8) as u32,
        (owner + 0x73C) as u32,
    );
    // 0x80B31500 = 0.0, 0x80B314F0 = 1.0: loop start and speed.
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(0x80B3_1500)) as f64,
        (owner + 0x73C) as u32,
        0,
    );
    call3_f64(
        FN_80166F10,
        read_f32(crate::platform::rel(0x80B3_14F0)) as f64,
        (owner + 0x73C) as u32,
        0,
    );

    let mut glass = crate::platform::GuestLocal::new( [0u32; 1]);
    glass[0] = call2(FN_8023A270, (owner + 0x6B4) as u32, crate::platform::rel(0x80B6_43C8));
    let glass_node = glass[0];
    call6(
        FN_80167420,
        (owner + 0x768) as u32,
        body.as_mut_ptr() as u32,
        glass.as_mut_ptr() as u32,
        (owner + 0x698) as u32,
        0,
        1,
    );
    let mut glass_only = crate::platform::GuestLocal::new( [glass_node]);
    call5(
        FN_80167800,
        (owner + 0x768) as u32,
        (owner + 0x6B8) as u32,
        glass_only.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_14F0)) as f64,
        (owner + 0x6B8) as u32,
        (owner + 0x768) as u32,
    );

    let mut empty = crate::platform::GuestLocal::new( [0u32; 1]);
    empty[0] = call2(FN_80239E30, (owner + 0x6B4) as u32, crate::platform::rel(0x80B6_43E0));
    call6(
        FN_80169D90,
        (owner + 0x6F8) as u32,
        empty.as_ptr() as u32,
        (owner + 0x698) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (owner + 0x6F8) as u32);
    call1(FN_800690E0, (owner + 0x698) as u32);
}

/// Frame step of the `block_roulette` object: starts a spin or submits a drop.
///
/// The state object's slot `+0x28` is queried; its `+0x14` slot tests the
/// `0x80B77C2C` name and returns non-zero when the block can still be used.
/// In that case `0x800212C0` chooses a mode: `1` switches to the
/// `0x80352A34` state record with `+0x68A = 2`/`+0x689 = 0`, any other
/// non-zero value switches to `0x80352A74` with `+0x68A = 1`/`+0x689 = 1`.
/// It then builds a six-word request (position, `+0x694` byte, the item id
/// from [`fn_80af8000`], the trailing `2/0/0` bytes) and submits it through
/// `0x80022600`.
///
/// # Original
/// - Ghidra: `FUN_80af7e80` at `0x80AF7E80` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7e80_FUN_80af7e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// `1` when a mode was taken and the request submitted, otherwise `0`.
///
/// # Side effects
/// Writes `+0x68A`, `+0x689`, the class state record and the request buffer.
///
/// # Safety
/// The `+0x394` state object and the class vtable must be valid.
///
/// # Confidence
/// medium - the two state records, the request words and the calls are
/// literal; the meaning of `0x800212C0`'s two modes is inferred from the two
/// flag pairs the body writes.
pub unsafe fn fn_80af7e80(actor: usize) -> u32 {
    let state = invoke_slot(actor + 0x394, 0x28) as usize;
    let state_vtable = platform::read_u32(state) as usize;
    let available = call2(
        platform::read_u32(state_vtable + 0x14) as usize,
        state as u32,
        crate::platform::rel(0x80B7_7C2C),
    );

    if available != 0 {
        // observed 0x80AF7ED8: `rlwinm rc r0,r3,0,24,31` narrows the result to a byte
    // before the zero/`== 1` tests.
    let mode = call1(W73_FN_800212C0, actor as u32) & 0xFF;
        if mode != 0 {
            let class_vtable = platform::read_u32(actor + 0x60) as usize;
            if mode == 1 {
                call2(
                    platform::read_u32(class_vtable + 0xD4) as usize,
                    actor as u32,
                    0x8035_2A34,
                );
                platform::write_u8(actor + 0x68A, 2);
                platform::write_u8(actor + 0x689, 0);
            } else {
                call2(
                    platform::read_u32(class_vtable + 0xD4) as usize,
                    actor as u32,
                    0x8035_2A74,
                );
                platform::write_u8(actor + 0x68A, 1);
                platform::write_u8(actor + 0x689, 1);
            }

            let mut request = crate::platform::GuestLocal::new( [0u32; 6]);
            request[0] = read_f32(actor + 0xAC).to_bits();
            // 0x80B31504 = 8.0: the drop sits eight units to one side.
            request[1] = if platform::read_u8(actor + 0x68D) == 2 {
                (read_f32(actor + 0xB0) + read_f32(crate::platform::rel(0x80B3_1504))).to_bits()
            } else {
                (read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_1504))).to_bits()
            };
            request[2] = read_f32(actor + 0xB4).to_bits();
            request[3] = (platform::read_u8(actor + 0x694) as u32) << 24;
            request[4] = platform::in_frame(crate::platform::rel(0x80AF_8000u32), || fn_80af8000(actor));
            request[5] = 2 << 24;
            call2(
                W73_FN_80022600,
                actor as u32,
                request.as_mut_ptr() as u32,
            );
            return 1;
        }
    }
    0
}

/// Maps the current animation frame of the `+0x73C` holder to an item id.
///
/// `0x80166EE0` returns the frame as an `f32`; the truncated index selects one
/// word of the seven-entry table at `0x80B31508` (`2, 7, 11, 3, 4, 15, 5`).
///
/// # Original
/// - Ghidra: `FUN_80af8000` at `0x80AF8000` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8000_FUN_80af8000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object with the holder at `+0x73C`.
///
/// # Returns
/// The item id selected by the current frame.
///
/// # Side effects
/// None; the holder is only queried.
///
/// # Safety
/// The holder and the table must be readable; the table is indexed without a
/// bounds check, exactly as in the export.
///
/// # Confidence
/// high - the float-to-int truncation, the table address and the stride are
/// literal.
pub unsafe fn fn_80af8000(actor: usize) -> u32 {
    let frame = call2_ret_f32(W73_FN_80166EE0, (actor + 0x73C) as u32, 0);
    let index = frame as i32 as usize;
    platform::read_u32(crate::platform::rel(0x80B3_1508) + index * 4)
}

/// Submits the roulette's item drop when the gate allows it.
///
/// The body asks the item id with [`fn_80af8000`] and `0x80022770` decides
/// whether the drop is blocked. When allowed it queries the player handle with
/// `0x80022390`, builds the same six-word request as [`fn_80af7e80`] and
/// submits it through `0x800226D0`, or through `0x80022780` with the handle.
///
/// # Original
/// - Ghidra: `FUN_80af8050` at `0x80AF8050` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8050_FUN_80af8050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Submits a request through one of the two `main.dol` helpers.
///
/// # Safety
/// The actor's `+0x394` sub-object and the two helpers must be valid.
///
/// # Confidence
/// medium - every field and call is literal; the gate's meaning is inferred
/// from the early return.
pub unsafe fn fn_80af8050(actor: usize) {
    let item = platform::in_frame(crate::platform::rel(0x80AF_8000u32), || fn_80af8000(actor));
    if call2(W73_FN_80022770, actor as u32, item) & 0xFF != 0 {
        return;
    }

    let handle = call1(W73_FN_80022390, actor as u32);
    let mut request = crate::platform::GuestLocal::new( [0u32; 6]);
    request[0] = read_f32(actor + 0xAC).to_bits();
    request[1] = if platform::read_u8(actor + 0x68D) == 2 {
        (read_f32(actor + 0xB0) + read_f32(crate::platform::rel(0x80B3_1504))).to_bits()
    } else {
        (read_f32(actor + 0xB0) - read_f32(crate::platform::rel(0x80B3_1504))).to_bits()
    };
    request[2] = read_f32(actor + 0xB4).to_bits();
    request[3] = (platform::read_u8(actor + 0x694) as u32) << 24;
    request[4] = item;
    request[5] = 2 << 24;

    if handle == 0 {
        call3(W73_FN_800226D0, actor as u32, request.as_mut_ptr() as u32, 0);
    } else {
        call4(
            W73_FN_80022780,
            actor as u32,
            request.as_mut_ptr() as u32,
            handle,
            0,
        );
    }
}

/// Advances the roulette's visible face on a nine-frame cadence.
///
/// When the `+0x7CC` countdown is zero, the body cycles the face index at
/// `+0x7D0` (`(index + 1) & 3`), re-arms the countdown with `9`, sets the
/// `+0x73C` holder frame from the four-float groups at `0x80B31528`
/// (selected by `+0x7C8` and the face index) and plays sound `0x276`. Otherwise
/// it just decrements the countdown.
///
/// # Original
/// - Ghidra: `FUN_80af8150` at `0x80AF8150` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8150_FUN_80af8150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object with countdown `+0x7CC`, face `+0x7D0`
///   and variant `+0x7C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the countdown and face word, the holder frame and a sound event.
///
/// # Safety
/// The holder and the sound manager must be valid.
///
/// # Confidence
/// high - the masks, the table stride, the countdown value and the sound id
/// are literal.
pub unsafe fn fn_80af8150(actor: usize) {
    let countdown = platform::read_u32(actor + 0x7CC);
    if countdown == 0 {
        let face = (platform::read_u8(actor + 0x7D0) as u32 + 1) & 3;
        platform::write_u32(actor + 0x7CC, 9);
        platform::write_u8(actor + 0x7D0, face as u8);

        // observed: four floats per variant, four variants per group.
        let entry = platform::read_u32(actor + 0x7C8) as usize * 4 + face as usize;
        let frame = read_f32(crate::platform::rel(0x80B3_1528) + entry * 4);
        call3_f64(
            FN_80166EF0,
            frame as f64,
            (actor + 0x73C) as u32,
            0,
        );

        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            FN_80198C30,
            platform::read_u32(DAT_80429D60),
            0x276,
            position.as_mut_ptr() as u32,
            0,
        );
    } else {
        platform::write_u32(actor + 0x7CC, countdown - 1);
    }
}

/// Resets the roulette's state, face and three callback pairs.
///
/// The body copies the spawn height `+0x630` to `+0xB0`, clears the four
/// `+0x675..+0x678` bytes and, on the first call only (`+0x7D1`), installs the
/// `0x80021140`/`0x80021150`/`0x80021160` callback triple at `+0x7A4` and
/// `+0x574`, clears bit `0x200` of `+0x604`, emits the `0x800B1100` effect and
/// re-submits the drop with [`fn_80af8050`]. It finally sets `+0x7D1 = 1`,
/// clears `+0x68A` and switches to the `0x80B77C70` state record.
///
/// # Original
/// - Ghidra: `FUN_80af8200` at `0x80AF8200` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8200_FUN_80af8200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the callback triple, the flag words and the class
/// state record; may emit an effect and a drop request.
///
/// # Safety
/// The three callbacks must be valid code and the class vtable must expose
/// slot `+0xD4`.
///
/// # Confidence
/// high - every store, the callback addresses, the mask and the state record
/// are literal.
pub unsafe fn fn_80af8200(actor: usize) {
    platform::write_u32(actor + 0xB0, platform::read_u32(actor + 0x630));
    platform::write_u8(actor + 0x675, 0);
    platform::write_u8(actor + 0x676, 0);
    platform::write_u8(actor + 0x677, 0);
    platform::write_u8(actor + 0x678, 0);

    if platform::read_u8(actor + 0x7D1) == 0 {
        // observed: the same three callbacks are installed at two offsets.
        for (offset, callback) in [
            (0x7A4usize, 0x8002_1140usize),
            (0x7A8, 0x8002_1150),
            (0x7AC, 0x8002_1160),
        ] {
            platform::write_u32(actor + offset, callback as u32);
        }
        for (offset, callback) in [
            (0x574usize, 0x8002_1140usize),
            (0x578, 0x8002_1150),
            (0x57C, 0x8002_1160),
        ] {
            platform::write_u32(actor + offset, callback as u32);
        }
        // observed: clears bit 9 of the flag word.
        platform::write_u32(actor + 0x604, platform::read_u32(actor + 0x604) & 0xFFFF_FDFF);
        call5_f64x2(
            FN_800B1100,
            read_f32(actor + 0x7BC) as f64,
            read_f32(actor + 0x7C0) as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
        platform::in_frame(crate::platform::rel(0x80AF_8050u32), || fn_80af8050(actor));
    }

    platform::write_u8(actor + 0x7D1, 1);
    platform::write_u8(actor + 0x68A, 0);
    let class_vtable = platform::read_u32(actor + 0x60) as usize;
    call2(
        platform::read_u32(class_vtable + 0xD4) as usize,
        actor as u32,
        crate::platform::rel(0x80B7_7C70),
    );
}

/// Second copy of the state-descriptor normaliser [`fn_80af6190`].
///
/// # Original
/// - Ghidra: `FUN_80af8660` at `0x80AF8660` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8660_FUN_80af8660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to the export of [`fn_80af6190`].
pub unsafe fn fn_80af8660(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if (count as i32) > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}

/// Third copy of the state-descriptor normaliser [`fn_80af6190`].
///
/// # Original
/// - Ghidra: `FUN_80af86c0` at `0x80AF86C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af86c0_FUN_80af86c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to the export of [`fn_80af6190`]; the 4-byte size
/// difference is alignment padding only.
pub unsafe fn fn_80af86c0(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if (count as i32) > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}

/// Walks up to five `+0x30` links and returns the node whose `+0x0C` virtual
/// test succeeds.
///
/// Each test is `call1(vtable[+0x0C], node)`. After five failures the walk
/// continues in a recursive call, so the depth is effectively unlimited but
/// the unrolled prefix is finite.
///
/// # Original
/// - Ghidra: `FUN_80af8800` at `0x80AF8800` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8800_FUN_80af8800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: node to start from; the first tested node is `+0x30`.
///
/// # Returns
/// The node at which the test returned non-zero, or the recursion's result.
///
/// # Side effects
/// Calls the `+0x0C` slot of each visited node's vtable.
///
/// # Safety
/// Every `+0x30` chain entry must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled tests and the recursive tail are literal.
pub unsafe fn fn_80af8800(this: usize) -> usize {
    let mut current = this;
    for _ in 0..5 {
        let node = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(node) as usize;
        let test = platform::read_u32(vtable + 0xC) as usize;
        if call1(test, node as u32) != 0 {
            return current;
        }
        current = node;
    }
    platform::in_frame(crate::platform::rel(0x80AF_8800u32), || fn_80af8800(current))
}

/// `:`-suffix name predicate: compares the text after the last name prefix.
///
/// Both the supplied name and the object's own name (`vtable[+0x20]`) are
/// advanced past their first `:` before `strcmp`.
///
/// # Original
/// - Ghidra: `FUN_80af88e0` at `0x80AF88E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af88e0_FUN_80af88e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object with a `+0x00` vtable whose `+0x20` slot returns its name.
/// - `name`: C string to compare against.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// Two `strchr` and one `strcmp` call; no memory writes.
///
/// # Safety
/// Both names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two scans and the comparison are literal.
pub unsafe fn fn_80af88e0(this: usize, name: u32) -> bool {
    let colon = call2(EN88_FN_802E1C40, name, 0x3A);
    let expected = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, this as u32);
    let own_colon = call2(EN88_FN_802E1C40, own, 0x3A);
    call2(EN88_FN_802E1AB4, own_colon + 1, expected) == 0
}

/// Deleting-destructor forwarder; the first of this block's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80af89a0` at `0x80AF89A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af89a0_FUN_80af89a0.c`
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
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80af89a0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80af89a0`].
///
/// # Original
/// - Ghidra: `FUN_80af89d0` at `0x80AF89D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af89d0_FUN_80af89d0.c`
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
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - byte-identical to [`fn_80af89a0`]; the hidden operand is not
/// modelled.
pub unsafe fn fn_80af89d0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
