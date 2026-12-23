//! `daIceLump_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Rebinds the model and latches the owner record for the current state.
///
/// # Original
/// - Ghidra: `FUN_80694110` at `0x80694110` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694110_FUN_80694110.c`
///
/// # Arguments
/// - `actor`: actor with flags `+0x4`, owner slot `+0x590`, latched record
///   `+0x594`, model `+0x3F0` and animation block `+0x474`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `-1` to `+0x590`, latches the first word of the record returned by
/// `0x80693F00` into `+0x594`, resets `+0x474` and binds it with scale `1.0`.
///
/// # Safety
/// `actor` must be live and both model blocks constructed.
///
/// # Confidence
/// medium - all stores and calls are literal, but `0x80693F00` is not
/// reconstructed and its return record layout is inferred from the single
/// word load.
pub unsafe fn fn_80694110(actor: usize) {
    platform::write_i32(actor + 0x590, -1);
    if platform::read_u32(actor + 4) & 0xF != 0 {
        let record = platform::call2(crate::platform::rel(0x8069_3F00), actor as u32, platform::read_u32(actor + 4) & 0xF) as usize;
        if record != 0 {
            platform::write_u32(actor + 0x594, platform::read_u32(record));
        }
    }
    abi_call3!(0x8016_7B60, actor + 0x474, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        1.0,
        (actor + 0x3F0) as u32,
        (actor + 0x474) as u32,
    );
}

/// Releases the animation block and runs the follow-up step for flag `0x4`.
///
/// # Original
/// - Ghidra: `FUN_806941A0` at `0x806941A0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806941a0_FUN_806941a0.c`
///
/// # Arguments
/// - `actor`: actor with animation block `+0x474` and flags `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases `+0x474` and, when bit `0x4` of `+0x584` is set, calls
/// `0x80693BE0`.
///
/// # Safety
/// `actor` must be live and the animation block constructed.
///
/// # Confidence
/// high - the slot, the mask and the conditional call are literal.
pub unsafe fn fn_806941a0(actor: usize) {
    vmethod0(actor + 0x474, 0x14);
    if platform::read_u32(actor + 0x584) & 4 != 0 {
        abi_call1!(crate::platform::rel(0x8069_3BE0), actor);
    }
}


/// Loads both the `lift_icebox` model/clip and the `lift_icebox_crack` model.
///
/// # Original
/// `FUN_806938B0`, `0x806938b0`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/806938b0_FUN_806938b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_lift_icebox_807f0564` from `s_g3d_lift_icebox_brres_807f054c`,
/// stores the container at `+0x3EC`, binds the model at `+0x3F0`, creates the
/// clip at `+0x470` and binds it at `+0x474`, then binds
/// `s_lift_icebox_crack_807f0570` at `+0x430`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - all three strings and both model blocks are explicit.
pub unsafe fn fn_806938b0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_0564u32),
        crate::platform::rel(0x807F_054Cu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_0564u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807F_0564u32));
    platform::write_u32(actor + 0x470, clip);
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x474,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x470)]);
    abi_call5!(
        0x8016_7800,
        actor + 0x474,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );

    let crack = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_0570u32));
    let mut crack_binding = crate::platform::GuestLocal::new( [crack]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x430,
        crack_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x430);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Allocates `0x5A0` bytes and constructs an unnamed actor with a two-entry
/// model table and two helper blocks.
///
/// # Original
/// `FUN_806936B0`, `0x806936b0`, 196 bytes,
/// `work/ghidra/rel-d_basesNP/export/806936b0_FUN_806936b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807F0588` at `+0x60`, initialises the accessor at
/// `+0x3D0`, builds the `0x40`-stride table at `+0x3F0` (2 entries,
/// `0x80169CD0`/`0x80169D20`), fills the helper pair at `+0x474`/`+0x480`,
/// and initialises `0x8007F7A0` at `+0x4AC`.
///
/// # Safety
/// The allocator, base constructor, table builder and helpers must be ready.
///
/// # Confidence
/// high - the table geometry and both helper vtables are explicit; the class
/// name is `// unknown:`.
pub unsafe fn fn_806936b0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5A0) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_0588));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F0,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            2
        );
        platform::write_u32(object + 0x470, 0);
        platform::write_u32(object + 0x474, 0x8032_95D8);
        platform::write_u32(object + 0x478, 0);
        platform::write_u32(object + 0x47C, 0);
        abi_call1!(0x8016_A5E0, object + 0x480);
        platform::write_u32(object + 0x474, 0x8032_9578);
        platform::write_u32(object + 0x49C, 0);
        platform::write_u32(object + 0x4A0, 0);
        abi_call1!(0x8007_F7A0, object + 0x4AC);
        platform::write_u32(object + 0x594, 0);
    }
    object
}

/// Releases the actor's matrix block and retires it when unowned.
///
/// # Original
/// - Ghidra: `FUN_806939F0` at `0x806939F0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806939f0_FUN_806939f0.c`
///
/// # Arguments
/// - `actor`: actor with flags `+0x4`, interface `+0x394`, matrix block
///   `+0x4AC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Refreshes the interface, releases `+0x4AC`, and calls `0x80064F50` with
/// argument `0` when the low four flag bits are clear.
///
/// # Safety
/// `actor` must be live and the matrix block constructed.
///
/// # Confidence
/// high - the slot, the release and the flag mask are literal.
pub unsafe fn fn_806939f0(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    abi_call1!(0x8007_FDA0, actor + 0x4AC);
    if platform::read_u32(actor + 4) & 0xF == 0 {
        abi_call2!(0x8006_4F50, actor, 0);
    }
    1
}

/// Runs the animation step of the currently selected model slot.
///
/// # Original
/// - Ghidra: `FUN_80693B50` at `0x80693B50` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693b50_FUN_80693b50.c`
///
/// # Arguments
/// - `actor`: actor with slot index `+0x4A0` and a `0x40`-stride slot table
///   based at `+0x3F0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls vtable slot `+0x14` of the selected slot.
///
/// # Safety
/// The selected slot must be constructed and readable.
///
/// # Confidence
/// medium - the index, stride and call are literal, but the argument list of
/// the slot is dropped by Ghidra and `this` is inferred to be the slot.
pub unsafe fn fn_80693b50(actor: usize) -> u32 {
    let slot = platform::read_i32(actor + 0x4A0) as usize;
    let object = actor + 0x3F0 + slot * 0x40;
    let step = platform::read_u32(platform::read_u32(object) as usize + 0x14) as usize;
    abi_call1!(step, object);
    1
}

/// Selects the next state of the state interface.
///
/// # Original
/// - Ghidra: `FUN_80693EE0` at `0x80693EE0` (24 bytes)
/// - Extent: `0x80693EE0..0x80693EF8` (24 bytes), closing `bcctr` at `0x80693EF4`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80693ee0_FUN_80693ee0.c`
///
/// # Arguments
/// - `actor`: actor with state interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls interface slot `+0x18` with the descriptor `0x8082B190`.
///
/// # Safety
/// `actor` must be live and its interface constructed.
///
/// # Confidence
/// medium - the call is literal; the descriptor address is in BSS and its
/// state name is filled at runtime, so the role is unknown.
pub unsafe fn fn_80693ee0(actor: usize) {
    // unknown: state descriptor; `0x8082B190` holds the name at runtime.
    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_B190));
}

/// Plays the `Wm_en_explosion` / `Wm_en_bombheibreak` death sequence and the
/// common `0x26C` explosion sound for a `0x4 & 0xF` state.
///
/// # Original
/// - Ghidra: `FUN_80693be0` at `0x80693BE0` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80693be0_FUN_80693be0.c`
///
/// # Arguments
/// * `this` - live actor; `+0x4` is the state word (low nibble tested),
///   `+0x594` the handle resolved through `0x80162D00`, and `+0xAC..+0xB4` the
///   world position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `1`: resolves `+0x594`, spawns the two string-named effects into the
/// target's `+0x62C`, queues sound `0x1CC` at the target position and runs
/// `0x80693D50(this, 0)`. State `2`: sets the target's `+0x556` byte to `1`.
/// Every state then queues sound `0x26C` at `this + 0xAC`, builds the effect
/// position `(x, y + 32.0, 400.0)`, spawns effect `0x80092720` with
/// `(0x800B2EE0(2) | 0x20)` and finally calls `0x80064D10(this, 1)`.
///
/// # Safety
/// `this` must be live and its `+0x594` handle either zero or resolvable by
/// `0x80162D00`; the effect/sound managers at `0x80429EE8`, `0x80429D5C` and
/// `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the `rlwinm 0,28,31` mask, both strings, both sound ids, the
/// `+32.0`/`400.0` constants at `0x807C_9E6C`/`0x807C_9E70`, the `0x20` flag
/// and every call argument were read from the raw words.
pub unsafe fn fn_80693be0(this: usize) {
    let state = platform::read_u32(this + 4) & 0xF;

    if state == 1 {
        let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x594)) as usize;
        if target != 0 {
            abi_call5!(0x8016_C890, crate::platform::rel(0x807F_0730u32), 0, target + 0x62C, 0, 0);
            abi_call5!(0x8016_C890, crate::platform::rel(0x807F_071Cu32), 0, target + 0x62C, 0, 0);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, target + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_7F00,
                platform::read_u32(0x8042_9D5C),
                0x1CC,
                sample.as_ptr() as u32,
                0
            );
            abi_call2!(crate::platform::rel(0x8069_3D50), this, 0);
        }
    } else if state == 2 {
        let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x594)) as usize;
        if target != 0 {
            platform::write_u8(target + 0x556, 1);
        }
    }

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x26C,
        sample.as_ptr() as u32,
        0
    );

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        platform::read_f32(crate::platform::rel(0x807C_9E6C)) + DBaseActor::at(this).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9E70)),
    ]);
    let variant = abi_call1!(0x800B_2EE0, 2) | 0x20;
    abi_call4!(
        0x8009_2720,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        variant,
        0xFFFF_FFFF
    );
    abi_call2!(0x8006_4D10, this, 1);
}

/// Spawns the land-dust actor for one of the two shockwave kinds.
///
/// Lazily builds the 18-entry `s16`-scale jitter table at `0x8082B1C8` from the
/// constants `-10.0`, `10.0` and `0.0` (`0x807C9E78`, `0x807C9E7C`,
/// `0x807C9E5C`) behind the `0x8082B1C0` guard, converts the owner position with
/// `0x8006CED0`, draws one entry of that table with `0x800B2EE0(9)` and offsets
/// the position by the table pair `(x, y - 8.0)` for kind `1` or
/// `(x, y - 20.0)` for kind `2`. Kind `1` spawns actor `0x85` with plain flags
/// `0x20000000`; kind `2` spawns actor `0x59` with the flags word derived from
/// bits `4..5` and `8` of `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80693f00` at `0x80693F00` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80693f00_FUN_80693f00.c`
///
/// # Arguments
/// * `param_1` - owner actor; position vector at `+0x00`, flag word `+0x04`.
/// * `kind` - `1` for the `0x85` dust, `2` for the `0x59` dust.
///
/// # Returns
/// The actor handle returned by `0x80064610`, or `0` for any other `kind`.
///
/// # Side effects
/// Writes the `0x8082B1C0` guard byte and the 18-float table on first use, and
/// creates one actor through the main.dol factory `0x80064610`.
///
/// # Safety
/// `param_1` must be a live actor whose position `0x8006CED0` can read, and the
/// `0x8082B1C8` table slot must be writable.
///
/// # Confidence
/// high - the table contents are the three literal floats at
/// `0x807C9E78`/`0x807C9E7C`/`0x807C9E5C` stored by `0x80693F50..0x80693F94`,
/// and both branch bodies differ only in the actor id, the `8.0`/`20.0`
/// constant and the `rlwinm`/`rlwimi` flag packing at `0x80694068..0x80694074`.
pub unsafe fn fn_80693f00(param_1: usize, kind: u32) -> u32 {
    if platform::read_u8(crate::platform::rel(0x8082_B1C0)) == 0 {
        // observed: `-10.0`, `10.0`, `0.0` at 0x807C9E78/0x807C9E7C/0x807C9E5C.
        const OFFSETS: [f32; 18] = [
            -10.0, 10.0, 0.0, 10.0, 10.0, 10.0, -10.0, 0.0, 0.0, 0.0, 10.0, 0.0, -10.0, -10.0,
            0.0, -10.0, 10.0, -10.0,
        ];
        for (index, value) in OFFSETS.iter().enumerate() {
            platform::write_f32(crate::platform::rel(0x8082_B1C8) + index * 4, *value);
        }
        platform::write_u8(crate::platform::rel(0x8082_B1C0), 1);
    }

    // the three floats of the owner position; only x/y are read afterwards.
    // observed: `r1 + 8`, filled by 0x8006CED0; 0x80064610 keeps its address
    // in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
    abi_call2!(
        0x8006_CED0,
        position.as_mut_ptr() as u32,
        param_1 as u32
    );
    let jitter = abi_call1!(0x800B_2EE0, 9) as usize;

    if kind == 1 {
        position[0] += platform::read_f32(crate::platform::rel(0x8082_B1C8) + jitter * 8);
        position[1] += platform::read_f32(crate::platform::rel(0x8082_B1CC) + jitter * 8) - 8.0f32;
        abi_call5!(
            0x8006_4610,
            0x85,
            0x2000_0000u32,
            position.as_mut_ptr() as u32,
            0,
            0
        )
    } else if kind == 2 {
        position[0] += platform::read_f32(crate::platform::rel(0x8082_B1C8) + jitter * 8);
        position[1] += platform::read_f32(crate::platform::rel(0x8082_B1CC) + jitter * 8) - 20.0f32;
        let flags = platform::read_u32(param_1 + 4);
        let spawn_flags = 0x2000_0000u32 | ((flags >> 4) & 0x13);
        abi_call5!(
            0x8006_4610,
            0x59,
            spawn_flags,
            position.as_mut_ptr() as u32,
            0,
            0
        )
    } else {
        0
    }
}

/// Walks the `0x219`-kind object chain and re-targets each distinct entry.
///
/// `0x80162D50(0x219, cursor)` returns the next object of the kind; every
/// entry that is not `this` and that `0x80693DD0(this, entry)` accepts is
/// advanced through `0x80693EE0`. The walk continues from the entry just
/// visited until the query returns zero.
///
/// # Original
/// - Ghidra: `FUN_80693d50` at `0x80693D50` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80693d50_FUN_80693d50.c`
///
/// # Arguments
/// * `this` - actor that must be skipped and that the acceptance test is run
///   against; `+0x394` is its state interface.
/// * `cursor` - previous chain entry, `0` at the head (`fn_80693be0` passes
///   `0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80162D50` query per iteration, `0x80693DD0` per candidate and
/// `0x80693EE0` for each accepted candidate.
///
/// # Safety
/// `this` must be live and the `0x219` chain must be registered; every returned
/// entry must be a live actor with a `+0x394` interface.
///
/// # Confidence
/// high - the export prints the body as a self-recursion with an extra
/// register that its prototype omits; the raw words set `r4` before the
/// `0x80162D50` query and again before the recursive `bl`, so the register is
/// the cursor and the recursion is the same loop this body writes. The
/// `cmpl r3,r30` skip and both `cmpi ... 0` tests are literal.
pub unsafe fn fn_80693d50(this: usize, cursor: u32) {
    let mut current = cursor;
    loop {
        let next = abi_call2!(0x8016_2D50, 0x219, current);
        if next == 0 {
            return;
        }
        if next != this as u32 && abi_call2!(crate::platform::rel(0x8069_3DD0), this as u32, next) != 0 {
            abi_call1!(crate::platform::rel(0x8069_3EE0), next);
        }
        current = next;
    }
}

/// Retires the actor's `+0x594` target when the low state nibble calls for it.
///
/// # Original
/// - Ghidra: `FUN_806940a0` at `0x806940A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806940a0_FUN_806940a0.c`
///
/// # Arguments
/// * `this` - actor; state nibble at `+0x4`, target handle at `+0x594`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// State `1`: `0x80162510` on the resolved target when it exists. State `2`:
/// the same, but only while the target's `+0x556` byte is zero. The
/// `0x80162D00` lookup runs in both states.
///
/// # Safety
/// `this` must be live; `+0x594` must be zero or a handle `0x80162D00` can
/// resolve, and the resolved object must be a live actor.
///
/// # Confidence
/// high - `rlwinm r0,r0,0,28,31` (low nibble), both `cmpli` state tests, the
/// `+0x556` byte test and the two lookups are literal. `0x80162510` prints with
/// no parameters in the export but `r3` still holds the resolved target at both
/// call sites, so it is passed explicitly (same reading as `fn_807a5410`).
pub unsafe fn fn_806940a0(this: usize) {
    let state = platform::read_u32(this + 4) & 0xF;

    if state == 1 {
        let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x594)) as usize;
        if target != 0 {
            abi_call1!(0x8016_2510, target);
        }
    } else if state == 2 {
        let target = abi_call1!(0x8016_2D00, platform::read_u32(this + 0x594)) as usize;
        if target != 0 && platform::read_u8(target + 0x556) == 0 {
            abi_call1!(0x8016_2510, target);
        }
    }
}

/// Deleting destructor: runs the `0x8015F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806944c0` at `0x806944C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806944c0_FUN_806944c0.c`
///
/// # Arguments
/// * `this` - object with the `0x8015F800` base, or `0`.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the null guard, the `free > 0` branch (`bc 4,1`) and both call
/// targets are literal; the body is byte-identical to `fn_806a5d10`.
pub unsafe fn fn_806944c0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Builds the `+0x7C` transform from the position at `+0xAC` and the three
/// `i16` angles at `+0x100`, then hands it to the slot part at
/// `+0x3F0 + part * 0x40` selected by `+0x4A0`.
///
/// The body copies the position and the three halfword angles into locals,
/// passes both to `0x80064AF0` (with `1`), then builds the transform from the
/// possibly-updated locals with `0x801C0BD0`, applies the three angles with
/// `0x8016ECB0`/`0x8016EDD0`/`0x8016EEF0`, and copies the transform and the
/// `+0xDC` matrix into the part adapter with `0x8016A170`/`0x8016A150`, then
/// enables it with `0x8016A1A0(part, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80693a50` at `0x8069_3A50` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80693a50_FUN_80693a50.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC`, angles `+0x100`, transform `+0x7C`,
///   second matrix `+0xDC`, part index `+0x4A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x7C` transform and the selected part adapter's transform
/// and enable state.
///
/// # Safety
/// `this` must be live, `*(this + 0x4A0)` must index an initialised part
/// (`+0x3F0 + part * 0x40`), and the five NW4R helpers must be callable.
///
/// # Confidence
/// high - the same call sequence is already pinned by [`fn_80650d40`]; the only
/// differences here are the `+0x3F0` part base (versus `+0x3F4`), the part
/// index source `+0x4A0`, and the `0x80064AF0` pre-pass, all literal. Ghidra
/// loses the three `f32` arguments of `0x801C0BD0`; they are the `f1..f3`
/// loads immediately before the call.
pub unsafe fn fn_80693a50(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);

    // unknown: 0x80064AF0(position, angles, 1) adjusts the pair in place; both
    // blocks are re-read below, exactly like the stack temporaries.
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );

    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( angles[0]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, (value.as_mut_ptr() as *mut u16) as u32);
    *value = angles[1];
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, (value.as_mut_ptr() as *mut u16) as u32);
    *value = angles[2];
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, (value.as_mut_ptr() as *mut u16) as u32);

    let part = this + platform::read_u32(this + 0x4A0) as usize * 0x40 + 0x3F0;
    abi_call2!(0x8016_A170, part as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_A150, part as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    abi_call2!(0x8016_A1A0, part as u32, 0);
}

/// Two-stage proximity test against another actor.
///
/// Converts both actors to a 2-D point through `0x8006CED0`, requires both
/// component gaps to be inside `2.0 + this[+0x4A4]` / `2.0 + this[+0x4A8]`,
/// then compares the radial lengths `sqrt(rx^2 + ry^2)` and
/// `sqrt(dx^2 + dy^2)`.
///
/// # Original
/// - Ghidra: `FUN_80693dd0` at `0x80693dd0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80693dd0_FUN_80693dd0.c`
///
/// # Arguments
/// * `this` - reference actor; radii `+0x4A4`/`+0x4A8`.
/// * `other` - actor to measure (called by [`fn_80693d50`] as the second word).
///
/// # Returns
/// `1` when `other` is inside the radius, else `0`.
///
/// # Side effects
/// Two `0x8006CED0` position reads and two `0x802BE470` length calls.
///
/// # Safety
/// `this` and `other` must be valid actors; `0x8006CED0` writes three floats
/// into each local.
///
/// # Confidence
/// high - the two `fcmpo`/`bc 4,0` folds are `|dx| < 2.0 + rx` and
/// `|dy| < 2.0 + ry`, `0x807C9E74` = 2.0, and the final fold is
/// `distance < radius`. `0x802BE470` is the shared length helper already used
/// by `fn_80769e90`; both squares are built with `fmuls`/`fadds`.
pub unsafe fn fn_80693dd0(this: usize, other: usize) -> u32 {
    let mut mine = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut theirs = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(0x8006_CED0, mine.as_mut_ptr(), this);
    abi_call2!(0x8006_CED0, theirs.as_mut_ptr(), other);

    let dx = (theirs[0] - mine[0]).abs();
    let dy = (theirs[1] - mine[1]).abs();
    let radius_x = platform::read_f32(this + 0x4A4);
    let radius_y = platform::read_f32(this + 0x4A8);

    if dx < platform::read_f32(crate::platform::rel(0x807C_9E74)) + radius_x
        && dy < platform::read_f32(crate::platform::rel(0x807C_9E74)) + radius_y
    {
        let radius = f32_of_f32(0x802B_E470, radius_x * radius_x + radius_y * radius_y);
        let distance = f32_of_f32(0x802B_E470, dx * dx + dy * dy);
        if distance < radius {
            return 1;
        }
    }
    0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806945e0` at `0x806945E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806945e0_FUN_806945e0.c`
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
/// - Ghidra: `FUN_806945e0` at `0x806945E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806945e0_FUN_806945e0.c`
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
pub unsafe fn fn_806945e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80694610` at `0x80694610` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694610_FUN_80694610.c`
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
/// - Ghidra: `FUN_80694610` at `0x80694610` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694610_FUN_80694610.c`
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
pub unsafe fn fn_80694610(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
