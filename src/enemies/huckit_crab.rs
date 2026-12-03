//! `daEnKanibo_c`: 23 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKanibo_c` Wait step: contact test, countdown and RockUp switch.
///
/// The body ticks the holder at `+0x548`, runs the three base updates, and
/// resolves the contact test [`fn_80a9c520`]. On contact it decrements
/// `+0x654`; when the countdown reaches zero it reloads `80`, switches to the
/// `RockUp` descriptor `0x80B74508` and plays the `1` clip through the
/// `0x80A9C690` helper.
///
/// # Original
/// - Ghidra: `FUN_80a9c860` at `0x80A9C860` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c860_FUN_80a9c860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Calls the holder virtual `+0x1C`, updates `+0x654`, writes `+0xE8`, and may
/// issue a state switch and a clip change.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the contact branch, the timer and both state calls are explicit.
pub unsafe fn fn_80a9c860(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if platform::read_u32(actor + 0x63C) == 2
        && call1(FN_80169020, (actor + 0x5C8) as u32) != 0
    {
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    if platform::in_frame(crate::platform::rel(0x80A9_C520u32), || fn_80a9c520(actor, 0)) == 0 {
        platform::write_u32(actor + 0x654, 0);
    } else {
        let timer = platform::read_u32(actor + 0x654);
        if timer != 0 {
            platform::write_u32(actor + 0x654, timer - 1);
        }
        if platform::read_u32(actor + 0x654) == 0 {
            platform::write_u32(actor + 0x654, read_f32(crate::platform::rel(0x80B2_F0DC)) as u32);
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4508),
            );
            call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 1);
        }
    }
}

/// `daEnKanibo_c` RockUp step: animation watch and Jump switch.
///
/// The body ticks the holder, runs the three base updates, and advances
/// `+0x638` from `0` to `1` when the `+0x5C8` clip reaches `17.0`. Once the
/// flag is `1`, reaching `43.0` sets `+0x634` and switches to the `Jump`
/// descriptor `0x80B74548`.
///
/// # Original
/// - Ghidra: `FUN_80a9c9a0` at `0x80A9C9A0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c9a0_FUN_80a9c9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0x638`/`+0x634` and may switch state.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - both thresholds and both flag stores are explicit.
pub unsafe fn fn_80a9c9a0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if platform::read_u32(actor + 0x638) == 0
        && call1_ret_f32(FN_80168080, (actor + 0x5C8) as u32) as f64
            >= read_f32(crate::platform::rel(0x80B2_F17C)) as f64
    {
        platform::write_u32(actor + 0x638, 1);
    }

    if platform::read_u32(actor + 0x638) == 1
        && call1_ret_f32(FN_80168080, (actor + 0x5C8) as u32) as f64
            >= read_f32(crate::platform::rel(0x80B2_F180)) as f64
    {
        platform::write_u32(actor + 0x634, 1);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4548),
        );
    }
}

/// `daEnKanibo_c` Jump entry: one-shot sound, speed pair and BackMove test.
///
/// On the first pass (`+0x648 == 0`) the body marks the state, clears
/// `+0x638`, plays sound `0x217`, selects the side speed pair with
/// [`fn_80a9c080`], and finally switches to the `BackMove` descriptor
/// `0x80B74588` once the actor has risen `16.0` above `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80a9cae0` at `0x80A9CAE0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cae0_FUN_80a9cae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Plays a sound, writes `+0x648`/`+0x638`/`+0x600`/`+0x608`, and may switch
/// state.
///
/// # Safety
/// The sound manager and the class vtable must be valid.
///
/// # Confidence
/// high - the one-shot guard, the sound id and the height test are explicit.
pub unsafe fn fn_80a9cae0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );

    if platform::read_u32(actor + 0x648) == 0 {
        platform::write_u32(actor + 0x648, 1);
        platform::write_u32(actor + 0x638, 0);
        let sound_manager = platform::read_u32(0x8042_9D5C);
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            FN_80197F00,
            sound_manager,
            0x217,
            position.as_ptr() as u32,
            0,
        );
        fn_80a9c080(actor, 1);
    }

    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(FN_80096E60, actor as u32);

    if read_f32(crate::platform::rel(0x80B2_F178)) + read_f32(actor + 0x630) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().y() {
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4588),
        );
    }
}

/// `daEnKanibo_c` BackMove entry: probe the step and seed the motion words.
///
/// The body probes `x +/- 16.0` at `+0x630 + 24.0` through
/// [`fn_80a9c7c0`]. A blocked probe writes `-1.3` or `+1.3` to `+0xE8` and
/// `0.03125` to `+0x11C`; a clear probe zeroes both. In all cases it writes
/// `+0x64C = 0`, `+0x114 = -0.2`, `+0xF8 = -4.0` and `+0x45D = 0`.
///
/// # Original
/// - Ghidra: `FUN_80a9cbd0` at `0x80A9CBD0` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cbd0_FUN_80a9cbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes five motion fields; calls the probe helpers.
///
/// # Safety
/// The two probe helpers must be callable with the promoted coordinates.
///
/// # Confidence
/// high - both probe outcomes and all five stores are explicit.
pub unsafe fn fn_80a9cbd0(actor: usize) {
    let probe_x = if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() - read_f32(crate::platform::rel(0x80B2_F178))
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(0x80B2_F178))
    };
    let clear = platform::in_frame(crate::platform::rel(0x80A9_C7C0u32), || fn_80a9c7c0(
        probe_x as f64,
        (read_f32(crate::platform::rel(0x80B2_F190)) + read_f32(actor + 0x630)) as f64,
        actor,
    ));

    if clear == 0 {
        if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-read_f32(crate::platform::rel(0x80B2_F0C8)));
        } else {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B2_F0C8)));
        }
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F0CC))));
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F12C))));
        crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F12C))));
    }

    platform::write_u32(actor + 0x64C, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F0D4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F138))));
    platform::write_u8(actor + 0x45D, 0);
}

/// `daEnKanibo_c` Jump step: clamp the horizontal position, react to ground
/// contact and fall back to `Wait`.
///
/// The body ticks the holder, runs `0x8006CD90`/`0x8006CDE0`/`0x800955F0`,
/// clamps `+0xAC` against the stored limit `+0x62C` according to the side
/// byte, and switches to `Wait` (`0x80B744C8`) when `0x80096E60` reports bit
/// `0`. A second branch fires the clip helper `2` when the actor has fallen
/// more than `1.0` below `+0x630`.
///
/// # Original
/// - Ghidra: `FUN_80a9cce0` at `0x80A9CCE0` (296 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9cce0_FUN_80a9cce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
///
/// # Side effects
/// Writes `+0xAC`/`+0xE8` and may issue two state/clip calls.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// medium - the contact call prints `0x80A9C690(param_1, 0)` without its
/// floating-point argument; `1.0` is inferred from the two sibling call sites.
pub unsafe fn fn_80a9cce0(actor: usize) {
    let holder_vtable = platform::read_u32(actor + 0x548) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        (actor + 0x548) as u32,
    );
    call1(FN_8006CD90, actor as u32);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        if crate::game::layouts::DBaseActor::at(actor as usize).pos().x() <= read_f32(actor + 0x62C) {
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x62C));
        }
    } else if read_f32(actor + 0x62C) <= crate::game::layouts::DBaseActor::at(actor as usize).pos().x() {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(read_f32(actor + 0x62C));
    }

    if call1(FN_80096E60, actor as u32) & 1 != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(0x80B2_F12C)));
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 2);
        let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class_vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_44C8),
        );
    }

    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() < read_f32(actor + 0x630) - read_f32(crate::platform::rel(0x80B2_F134))
        && platform::read_u32(actor + 0x63C) != 0
    {
        // observed: the export prints this call with two arguments; the
        // sibling calls pass the `1.0` blend in `f1`, so it is restored here.
        call3_f64(crate::platform::rel(0x80A9_C690), 1.0, actor as u32, 0);
    }

    call3_f64(
        FN_80097170,
        1.0,
        actor as u32,
        (actor + 0xAC) as u32,
    );
}


/// Registers the six `daEnKanibo_c` (spiny/thorny) states.
///
/// States: `Wait`, `RockUp`, `Jump`, `BackMove`, `DieFumi`, `DieFall`.
/// The two death states use a second vtable/callback pair plus an extra
/// callback word.
///
/// # Original
/// - Ghidra: `FUN_80a9d0f0` at `0x80A9D0F0` (1,244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d0f0_FUN_80a9d0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - six distinct `daEnKanibo_c::StateID_*` strings.
pub unsafe fn register_kanibo_states() {
    register_state(
        crate::platform::rel(0x80B7_44B8),
        crate::platform::rel(0x80B7_44C8),
        crate::platform::rel(0x80B5_23F0),
        crate::platform::rel(0x80B5_24DC),
        crate::platform::rel(0x80B5_2318),
        crate::platform::rel(0x80A9_D5D0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_44F8),
        crate::platform::rel(0x80B7_4508),
        crate::platform::rel(0x80B5_240C),
        crate::platform::rel(0x80B5_24DC),
        crate::platform::rel(0x80B5_233C),
        crate::platform::rel(0x80A9_D5D0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4538),
        crate::platform::rel(0x80B7_4548),
        crate::platform::rel(0x80B5_242C),
        crate::platform::rel(0x80B5_24DC),
        crate::platform::rel(0x80B5_2360),
        crate::platform::rel(0x80A9_D5D0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4578),
        crate::platform::rel(0x80B7_4588),
        crate::platform::rel(0x80B5_2448),
        crate::platform::rel(0x80B5_24DC),
        crate::platform::rel(0x80B5_2384),
        crate::platform::rel(0x80A9_D5D0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_45B8),
        crate::platform::rel(0x80B7_45C4),
        crate::platform::rel(0x80B5_2468),
        crate::platform::rel(0x80B5_24A8),
        crate::platform::rel(0x80B5_23A8),
        crate::platform::rel(0x80A9_D630),
        Some(call0_ret_u32(crate::platform::rel(0x80A9_D6A0))),
    );
    register_state(
        crate::platform::rel(0x80B7_45F8),
        crate::platform::rel(0x80B7_4604),
        crate::platform::rel(0x80B5_2488),
        crate::platform::rel(0x80B5_24A8),
        crate::platform::rel(0x80B5_23CC),
        crate::platform::rel(0x80A9_D630),
        Some(call0_ret_u32(crate::platform::rel(0x80A9_D690))),
    );
}

/// Common `daEnKanibo_c` state callback: arm the node and optionally play it.
///
/// When `actor` is non-zero the body calls `0x8015F800(actor, 0)`. If the
/// state count is positive it then calls `0x802B9280(actor)`.
///
/// # Original
/// - Ghidra: `FUN_80a9d5d0` at `0x80A9D5D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d5d0_FUN_80a9d5d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - state object passed by the registration callback.
/// * `count` - registration count; only `> 0` plays the node.
///
/// # Returns
/// The same `actor`, as the callback convention expects.
///
/// # Side effects
/// Calls the two node helpers.
///
/// # Safety
/// `actor` must be acceptable to both helpers.
///
/// # Confidence
/// high - both calls and the count guard are explicit.
pub unsafe fn fn_80a9d5d0(actor: usize, count: i32) -> usize {
    if actor != 0 {
        call2(FN_8015F800, actor as u32, 0);
        if count > 0 {
            call1(FN_802B9280, actor as u32);
        }
    }
    actor
}

/// Death-state copy of [`fn_80a9d5d0`].
///
/// # Original
/// - Ghidra: `FUN_80a9d630` at `0x80A9D630` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d630_FUN_80a9d630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - state object passed by the registration callback.
/// * `count` - registration count; only `> 0` plays the node.
///
/// # Returns
/// The same `actor`.
///
/// # Side effects
/// Calls `0x8015F800` and, when `count > 0`, `0x802B9280`.
///
/// # Safety
/// `actor` must be acceptable to both helpers.
///
/// # Confidence
/// high - the body is byte-for-byte the same shape as [`fn_80a9d5d0`].
pub unsafe fn fn_80a9d630(actor: usize, count: i32) -> usize {
    if actor != 0 {
        call2(FN_8015F800, actor as u32, 0);
        if count > 0 {
            call1(FN_802B9280, actor as u32);
        }
    }
    actor
}

/// Returns the `main.dol` state descriptor `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80a9d690` at `0x80A9D690` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d690_FUN_80a9d690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address must be a valid descriptor before it is registered.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80a9d690() -> usize {
    0x8035_7BF4
}

/// Returns the `main.dol` state descriptor `0x80357BB4`.
///
/// # Original
/// - Ghidra: `FUN_80a9d6a0` at `0x80A9D6A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d6a0_FUN_80a9d6a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned address must be a valid descriptor before it is registered.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80a9d6a0() -> usize {
    0x8035_7BB4
}

/// Walks up to five `+0x30` owner links and returns the node whose owner passes
/// the `+0xC` virtual test.
///
/// Identical to [`fn_80a9a600`]: each step probes the owner at `+0x30` through
/// its vtable slot `+0xC`; a non-zero answer returns the current node, otherwise
/// the walk continues on the owner. After five failures the tail recurses on
/// the fifth owner's own `+0x30` link.
///
/// # Original
/// - Ghidra: `FUN_80a9d790` at `0x80A9D790` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d790_FUN_80a9d790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: chain node whose owner pointer sits at `+0x30`.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn fn_80a9d790(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        if invoke_slot(owner, 0xC) != 0 {
            return current;
        }
        current = owner;
    }
    platform::in_frame(crate::platform::rel(0x80A9_D790u32), || fn_80a9d790(platform::read_u32(current + 0x30) as usize))
}

/// Compares the part of an object name after the last `:` with a supplied name.
///
/// Identical to [`fn_80a9a6e0`]: `0x802E1C40` is `strchr(..., ':')` and
/// `0x802E1AB4` the string compare. Both sides are trimmed at the last colon.
///
/// # Original
/// - Ghidra: `FUN_80a9d870` at `0x80A9D870` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d870_FUN_80a9d870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose vtable `+0x20` returns a `char*` name.
/// - `name`: comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result.
pub unsafe fn fn_80a9d870(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let own_name = invoke_slot(object, 0x20) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Forwards a slot-record destructor through the hidden-`r12` stub
/// `0x802DCBFC`.
///
/// The 48-byte body is the same argument-swapping forwarder as
/// [`fn_80a6c810`]; `interface_call` models the hidden `r12` descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a9d930` at `0x80A9D930` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d930_FUN_80a9d930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: slot record base.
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
pub unsafe fn fn_80a9d930(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Thirteenth `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a9d960` at `0x80A9D960` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9d960_FUN_80a9d960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a9d960(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Runs the `killer_rot_houdai` frame update and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9be80` at `0x80A9BE80` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9be80_FUN_80a9be80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor that `0x80097D30` arms; passed in `r3`.
/// * `other` - the partner actor whose player slot and facing are copied;
///   passed in `r4` by the slot caller and forwarded unchanged.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs `0x80097D30`.
///
/// # Safety
/// Both actors must be live; `0x80097D30` dereferences `other + 0x60` and
/// `other + 0x348`, so `other` cannot be omitted.
///
/// # Confidence
/// high - the wrapper is four instructions with no argument setup, and it is
/// slot 33 (word `0x80B5210C`) of the `0x80B52088` vtable, whose base entry is
/// `0x80097D30`. The base body reads `r4` as the partner actor, and the three
/// sibling slot-33 overrides (`0x80A9E044`, `0x80A48034`, `0x80AE6ED4`) are the
/// same pass-through shape, so the `(this, other)` ABI is fixed by the whole
/// override family.
pub unsafe fn fn_80a9be80(this: usize, other: usize) -> u32 {
    call2(FN_80097D30, this as u32, other as u32);
    1
}

// ---------------------------------------------------------------------------
// 32.1 `daEnKanibo_c` helpers and state steps
// ---------------------------------------------------------------------------

/// Chooses the `daEnKanibo_c` speed pair for one state.
///
/// `mode == 0` writes the neutral pair `(0.0, 8.0)` to `+0x600/+0x608`.
/// Any other mode writes `(-4.0, 12.0)` on the right side and
/// `(4.0, 12.0)` on the left side, using the side byte at `+0x348`.
///
/// # Original
/// - Ghidra: `FUN_80a9c080` at `0x80A9C080` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c080_FUN_80a9c080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `mode` - `0` selects the neutral pair, anything else the side pair.
///
/// # Side effects
/// Writes the two `f32` words at `+0x600` and `+0x608`.
///
/// # Safety
/// `actor` must be writable through `+0x60B`.
///
/// # Confidence
/// high - both arms and the three constant reads are explicit.
pub unsafe fn fn_80a9c080(actor: usize, mode: i32) {
    if mode == 0 {
        write_f32(actor + 0x600, read_f32(crate::platform::rel(0x80B2_F12C)));
        write_f32(actor + 0x608, read_f32(crate::platform::rel(0x80B2_F130)));
        return;
    }
    if platform::read_u8(actor + 0x348) == 0 {
        write_f32(actor + 0x600, read_f32(crate::platform::rel(0x80B2_F148)));
    } else {
        write_f32(actor + 0x600, read_f32(crate::platform::rel(0x80B2_F138)));
    }
    write_f32(actor + 0x608, read_f32(crate::platform::rel(0x80B2_F14C)));
}

/// Builds and commits both `daEnKanibo_c` model transforms.
///
/// The body first places the main model at the actor position and rotation,
/// applies the `+0x628` tilt twice (positive then negative), commits the matrix
/// to the holder at `+0x548`, and stores the translation words of object
/// indices `4` and `2` at `+0x610` and `+0x61C`. When `+0x638` is `1` the same
/// sequence runs on the second model at `+0x588` using the `+0x610` snapshot.
///
/// # Original
/// - Ghidra: `FUN_80a9c0d0` at `0x80A9C0D0` (588 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c0d0_FUN_80a9c0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor with both holders initialised.
///
/// # Side effects
/// Rebuilds the shared matrix at `+0x7C`, writes `+0x610..+0x624`, and updates
/// the holders at `+0x548`/`+0x588`.
///
/// # Safety
/// The holders, the matrix block and the model handles must be valid.
///
/// # Confidence
/// high - every position/rotation read and both matrix paths are explicit.
pub unsafe fn fn_80a9c0d0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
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
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut middle = crate::platform::GuestLocal::new( [rotation[1]]);
    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle.as_mut_ptr() as u32,
    );

    let tilt = read_f32(actor + 0x628);
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(FN_801C0BD0, 0.0, tilt as f64, 0.0, scratch.as_mut_ptr() as u32);
    call3(
        FN_801C0540,
        (actor + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut first = crate::platform::GuestLocal::new( [rotation[0]]);
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        first.as_mut_ptr() as u32,
    );

    call4_f64x3(
        FN_801C0BD0,
        0.0,
        -(tilt as f64),
        0.0,
        scratch.as_mut_ptr() as u32,
    );
    call3(
        FN_801C0540,
        (actor + 0x7C) as u32,
        scratch.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut third = crate::platform::GuestLocal::new( [rotation[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x548) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x548) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x548) as u32, 0);
    call1(FN_80168400, (actor + 0x548) as u32);

    let mut snapshot = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (actor + 0x548) as u32,
        4,
        snapshot.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x610, snapshot[3]);
    platform::write_u32(actor + 0x614, snapshot[7]);
    platform::write_u32(actor + 0x618, snapshot[11]);

    call3(
        FN_80168180,
        (actor + 0x548) as u32,
        2,
        snapshot.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x61C, snapshot[3]);
    platform::write_u32(actor + 0x620, snapshot[7]);
    platform::write_u32(actor + 0x624, snapshot[11]);

    if platform::read_u32(actor + 0x638) == 1 {
        let mut snapshot_position = crate::platform::GuestLocal::new( [
            read_f32(actor + 0x610),
            read_f32(actor + 0x614),
            read_f32(actor + 0x618),
        ]);
        let mut snapshot_rotation = crate::platform::GuestLocal::new( [
            platform::read_u16(actor + 0x100),
            platform::read_u16(actor + 0x102),
            platform::read_u16(actor + 0x104),
        ]);
        call3(
            FN_80064AF0,
            snapshot_position.as_mut_ptr() as u32,
            snapshot_rotation.as_mut_ptr() as u32,
            1,
        );
        call4_f64x3(
            FN_801C0BD0,
            snapshot_position[0] as f64,
            snapshot_position[1] as f64,
            snapshot_position[2] as f64,
            (actor + 0x7C) as u32,
        );

        let mut second_middle = crate::platform::GuestLocal::new( [snapshot_rotation[1]]);
        call2(
            FN_8016EDD0,
            (actor + 0x7C) as u32,
            second_middle.as_mut_ptr() as u32,
        );
        let mut second_first = crate::platform::GuestLocal::new( [snapshot_rotation[0]]);
        call2(
            FN_8016ECB0,
            (actor + 0x7C) as u32,
            second_first.as_mut_ptr() as u32,
        );
        let mut second_third = crate::platform::GuestLocal::new( [snapshot_rotation[2]]);
        call2(
            FN_8016EEF0,
            (actor + 0x7C) as u32,
            second_third.as_mut_ptr() as u32,
        );

        call2(FN_8016A170, (actor + 0x588) as u32, (actor + 0x7C) as u32);
        call2(FN_8016A150, (actor + 0x588) as u32, (actor + 0xDC) as u32);
        call2(FN_8016A1A0, (actor + 0x588) as u32, 0);
    }
}

/// Binds the `g3d/kanibo.brres` models and the `wait_L`/`wait_R` clip.
///
/// The body resets the holder at `+0x528`, loads `kanibo`, binds it at
/// `+0x548`, loads the `kanibo_rock` sub-model at `+0x588`, chooses the
/// side-dependent `wait_L`/`wait_R` clip, binds the pair to `+0x5C8`, applies
/// a `1.0` blend and finishes the holder.
///
/// # Original
/// - Ghidra: `FUN_80a9c320` at `0x80A9C320` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c320_FUN_80a9c320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor whose holders are initialised.
///
/// # Side effects
/// Allocates the model, writes `+0x544`, binds both holders and the clip
/// holder, and calls the blend helper `0x80169F80`.
///
/// # Safety
/// The holder objects and the model/animation resources must be valid.
///
/// # Confidence
/// high - both resource names, both clip names and every argument are explicit.
pub unsafe fn fn_80a9c320(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80B5_1FC8), // "kanibo"
        crate::platform::rel(0x80B5_1FB4), // "g3d/kanibo.brres"
    );
    platform::write_u32(actor + 0x544, model);

    let body_name = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(0x80B5_1FC8));
    let mut body_slot = crate::platform::GuestLocal::new( [body_name]);
    call6(
        FN_80169D90,
        (actor + 0x548) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x548) as u32);

    let rock_name = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(0x80B5_1FD0));
    let mut rock_slot = crate::platform::GuestLocal::new( [rock_name]);
    call6(
        FN_80169D90,
        (actor + 0x588) as u32,
        rock_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x588) as u32);

    let animation = if platform::read_u8(actor + 0x348) == 0 {
        call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(0x80B5_1FDC))
    } else {
        call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(0x80B5_1FE4))
    };

    let mut body_id = crate::platform::GuestLocal::new( [body_name]);
    let mut animation_id = crate::platform::GuestLocal::new( [animation]);
    call5(
        FN_801650D0,
        (actor + 0x5C8) as u32,
        body_id.as_mut_ptr() as u32,
        animation_id.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );

    let mut clip_id = crate::platform::GuestLocal::new( [animation]);
    call4(
        FN_801651F0,
        (actor + 0x5C8) as u32,
        (actor + 0x548) as u32,
        clip_id.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        1.0,
        (actor + 0x548) as u32,
        (actor + 0x5C8) as u32,
    );
    call1(FN_800690E0, (actor + 0x528) as u32);
}

/// Emits the `0x11F` ground-hit effect at the stored `+0x610` position.
///
/// The effect point is `(+0x610, +0x614 - 2.0, +0xB4 - 100.0)`. The global
/// byte at `0x80429D28` is stamped with `+0x38F`, and the effect selector is
/// the side byte at `+0x348` combined with `variant << 4`.
///
/// # Original
/// - Ghidra: `FUN_80a9c490` at `0x80A9C490` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c490_FUN_80a9c490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `_unused` - the export passes `+0x610` here but never reads it.
/// * `variant` - high nibble of the effect selector.
///
/// # Side effects
/// Writes `0x80429D28` and calls `0x80064610`.
///
/// # Safety
/// The effect helper must accept the position pointer.
///
/// # Confidence
/// high - the point, the global store and the selector arithmetic are explicit.
pub unsafe fn fn_80a9c490(actor: usize, _unused: u32, variant: u32) {
    let x = platform::read_u32(actor + 0x610);
    let y = read_f32(actor + 0x614) - read_f32(crate::platform::rel(0x80B2_F154));
    let z = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(0x80B2_F150));
    // `addi r5,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [x, y.to_bits(), z.to_bits()]);

    platform::write_u8(0x8042_9D28, platform::read_u8(actor + 0x38F));
    call5(
        FN_80064610,
        0x11F,
        (platform::read_u8(actor + 0x348) as u32) | (variant << 4),
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Tests whether another actor is inside the `daEnKanibo_c` contact band.
///
/// The body queries an object through `0x80064740`, compares the horizontal
/// distance with the left/right facing at `+0x348`, limits it to `216.0`
/// (or `182.0` when `extended` is non-zero), and requires the height
/// difference to be below `96.0`.
///
/// # Original
/// - Ghidra: `FUN_80a9c520` at `0x80A9C520` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c520_FUN_80a9c520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `extended` - non-zero shortens the horizontal range from `216.0` to
///   `182.0`.
///
/// # Returns
/// `1` when the other actor is inside the band, otherwise `0`.
///
/// # Side effects
/// The query helper receives a 76-byte scratch block.
///
/// # Safety
/// The queried object must return a readable actor-shaped pointer.
///
/// # Confidence
/// high - all four comparisons and both side arms are explicit.
pub unsafe fn fn_80a9c520(actor: usize, extended: u32) -> u32 {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 19]);
    let other = call2(
        FN_80064740,
        actor as u32,
        scratch.as_mut_ptr() as u32,
    ) as usize;
    if other != 0 {
        let dx = read_f32(other + 0xAC) - read_f32(actor + 0xAC);
        let mut range = read_f32(crate::platform::rel(0x80B2_F158));
        if extended != 0 {
            range = read_f32(crate::platform::rel(0x80B2_F158)) - read_f32(crate::platform::rel(0x80B2_F15C));
        }
        if (read_f32(other + 0xB0) - read_f32(actor + 0xB0)).abs() < read_f32(crate::platform::rel(0x80B2_F160))
        {
            if platform::read_u8(actor + 0x348) == 0 {
                if dx < 0.0 {
                    return 1;
                }
                if 0.0 < dx && dx.abs() < range {
                    return 1;
                }
            } else {
                if 0.0 <= dx {
                    return 1;
                }
                if dx < 0.0 && dx.abs() < range {
                    return 1;
                }
            }
        }
    }
    0
}

/// Flushes the pending `daEnKanibo_c` ground effect.
///
/// When `+0x634` is set, the body calls [`fn_80a9c490`] with the stored
/// `+0x610` point and clears the flag.
///
/// # Original
/// - Ghidra: `FUN_80a9c770` at `0x80A9C770` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c770_FUN_80a9c770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanibo_c` actor.
/// * `variant` - forwarded to [`fn_80a9c490`].
///
/// # Side effects
/// May emit one effect and clears `+0x634`.
///
/// # Safety
/// Same requirements as [`fn_80a9c490`].
///
/// # Confidence
/// high - the flag test and the clear are explicit.
pub unsafe fn fn_80a9c770(actor: usize, variant: u32) {
    if platform::read_u32(actor + 0x634) != 0 {
        platform::in_frame(crate::platform::rel(0x80A9_C490u32), || fn_80a9c490(actor, (actor + 0x610) as u32, variant));
        platform::write_u32(actor + 0x634, 0);
    }
}

/// Queries the stage surface below a candidate point.
///
/// If `0x80070BA0(0)` reports a special case the answer is `1`. Otherwise the
/// two-float probe `0x80070BF0(x, z, 0)` is evaluated and the body returns
/// `1` when its low byte is non-zero, `0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a9c7c0` at `0x80A9C7C0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c7c0_FUN_80a9c7c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `x` - world X of the probe.
/// * `z` - world Z of the probe.
/// * `_actor` - receiver passed in `r3`; the body does not read it.
///
/// # Returns
/// `1` for a clear probe, `0` when the probe reports a hit.
///
/// # Safety
/// The two probe helpers must accept promoted-`f32` arguments.
///
/// # Confidence
/// medium - the probe result is reduced to its low byte, and the export loses
/// the third argument; the bit reduction is preserved verbatim.
pub unsafe fn fn_80a9c7c0(x: f64, z: f64, _actor: usize) -> u32 {
    // `fmr f30,f1` / `fmr f31,f2` / `li r3,0`: the first probe also takes x, z.
    if call3_f64_f64(FN_80070BA0, x, z, 0) == 0 {
        let probe = call3_f64_f64(FN_80070BF0, x, z, 0);
        (0u32.wrapping_sub(probe & 0xFF)) >> 31
    } else {
        1
    }
}

// --- 130c.2 `0x80A9C690` side-selected `wait`/`throw`/`dead` clip binder ----

/// Binds one of the four side-specific clips to the actor's `+0x5C8` holder.
///
/// `index` (0..3) selects `wait`, `throw_1`, `throw_2` or `dead` from the
/// `0x80B52020` left table or the `0x80B52068` right table, chosen by the
/// `+0x348` side byte. The clip is bound into `+0x5C8` with the matching kind
/// from `0x80B2F164`, the animation rate is set to `1.0`, and the index is
/// latched at `+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_80a9c690` at `0x80A9C690` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9c690_FUN_80a9c690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate`: `f1`, the animation rate passed through to `0x80169F80`.
/// - `this`: the actor; `+0x348` side, `+0x544` model, `+0x548` holder,
///   `+0x5C8` animation holder.
/// - `index`: 0..3 clip slot.
///
/// # Side effects
/// Binds one clip and writes `+0x63C`.
///
/// # Safety
/// `this` and the model holder must be live; `index` must be below 4.
///
/// # Confidence
/// high - both four-entry tables and the four kinds were read from the cited
/// addresses; the raw `fmr f31,f1` prologue confirms `f1` is the rate.
pub unsafe fn fn_80a9c690(rate: f32, this: usize, index: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 1]);
    if platform::read_u8(this + 0x348) == 0 {
        clip[0] = call2(
            0x8023_A0B0,
            (this + 0x544) as u32,
            platform::read_u32(crate::platform::rel(0x80B5_2020) + index * 4),
        );
    } else {
        clip[0] = call2(
            0x8023_A0B0,
            (this + 0x544) as u32,
            platform::read_u32(crate::platform::rel(0x80B5_2068) + index * 4),
        );
    }
    call4(
        0x8016_51F0,
        (this + 0x5C8) as u32,
        (this + 0x548) as u32,
        clip.as_ptr() as usize as u32,
        platform::read_u32(crate::platform::rel(0x80B2_F164) + index * 4),
    );
    w148_call_f_u32x2(
        0x8016_9F80,
        rate,
        (this + 0x548) as u32,
        (this + 0x5C8) as u32,
    );
    w142_set_anim_rate((this + 0x5C8) as u32, read_f32(crate::platform::rel(0x80B2_F134)));
    platform::write_u32(this + 0x63C, index as u32);
}
