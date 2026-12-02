//! `daEnKanibo_c`: 14 functions.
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
    interface_call(param_1 as usize, param_2, 0x18);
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
    interface_call(param_1 as usize, param_2, 0x24);
}
