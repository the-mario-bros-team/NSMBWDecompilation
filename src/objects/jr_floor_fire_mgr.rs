//! `daJrFloorFireMgr_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the actor whose class vtable is `0x807F3508`.
///
/// Shares the two interface groups and the class-vtable layout of
/// [`fn_806856e0`], but stops after the second wrapper: this class has no
/// `0x807EDF98`/`0x807EDF48` helper blocks.
///
/// # Original
/// `FUN_806A8640`, `0x806A8640`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8640_FUN_806a8640.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80064110` and `0x8015FC90` twice; writes `+0x60`,
/// `+0x394..+0x3EC` and `+0x410`.
///
/// # Safety
/// `actor` must point to a whole writable object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// high - every store and both interface wrappers are explicit; the class
/// identity is `// unknown:`.
pub unsafe fn fn_806a8640(actor: usize) {
    // observed: 0x802DCD60 supplies `this`; omitted.
    abi_call1!(0x8006_4110, actor);
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_DFE8));
    platform::write_u32(actor + 0x60, 0x8030_EBB8);
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807E_E058));
    platform::write_u32(actor + 0x39C, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x3A0, crate::platform::rel(0x807E_E088));
    platform::write_u32(actor + 0x3A4, crate::platform::rel(0x807E_E0A0));
    platform::write_u32(actor + 0x3A8, actor as u32);
    platform::write_u32(actor + 0x3AC, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3B0,
        actor + 0x39C,
        actor + 0x3A0,
        0x8037_7A04
    );

    platform::write_u32(actor + 0x3D4, crate::platform::rel(0x807E_E058));
    platform::write_u32(actor + 0x398, crate::platform::rel(0x807E_E028));
    platform::write_u32(actor + 0x3D8, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x3DC, crate::platform::rel(0x807E_E088));
    platform::write_u32(actor + 0x3E0, crate::platform::rel(0x807E_E0A0));
    platform::write_u32(actor + 0x3E4, actor as u32);
    platform::write_u32(actor + 0x3E8, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x3EC,
        actor + 0x3D8,
        actor + 0x3DC,
        0x8037_7A04
    );

    platform::write_u32(actor + 0x3D4, crate::platform::rel(0x807E_E028));
    platform::write_u32(actor + 0x410, (actor + 0x398) as u32);
    platform::write_u32(actor + 0x394, crate::platform::rel(0x807E_DFA8));
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_3508));
    // observed: 0x802DCDAC is a compiler save/restore thunk; omitted.
}

/// Allocates `0x5F0` bytes and forwards to [`fn_806a8640`].
///
/// # Original
/// `FUN_806A8560`, `0x806a8560`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8560_FUN_806a8560.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls [`fn_806a8640`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`fn_806a8640`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the forwarded call are explicit.
pub unsafe fn fn_806a8560() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5F0) as usize;
    if actor != 0 {
        // observed: the C drops the `this` argument of 0x806A8640.
        crate::platform::in_frame(crate::platform::rel(0x806A_8640u32), || fn_806a8640(actor));
    }
    actor
}

/// Allocates `0x790` bytes and constructs an unnamed actor with two
/// transform blocks.
///
/// # Original
/// `FUN_806A8590`, `0x806a8590`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a8590_FUN_806a8590.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails. The C prototype is `void`;
/// the pointer is returned for the factory chain.
///
/// # Side effects
/// Calls the actor base constructor `0x80094E80`, writes the vtable
/// `0x807F3288` at `+0x60`, builds the transform blocks at `+0x524` and
/// `+0x64C` (vtable `0x80310ED8`), and clears their `+0x638..+0x648` and
/// `+0x760..+0x770` fields.
///
/// # Safety
/// The allocator, base constructor and transform helper must be initialised.
///
/// # Confidence
/// high - every field offset and both transform blocks are explicit; the
/// class name is `// unknown:`.
pub unsafe fn fn_806a8590() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x790) as usize;
    if actor != 0 {
        // observed: 0x802DCD74 is a compiler save/restore thunk; omitted.
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_3288));
        abi_call1!(0x802D_7AA0, actor + 0x524);
        platform::write_u32(actor + 0x638, 0);
        platform::write_u32(actor + 0x63C, 0);
        platform::write_u8(actor + 0x640, 0);
        platform::write_u8(actor + 0x641, 0);
        platform::write_u32(actor + 0x644, 0);
        platform::write_u32(actor + 0x648, 0);
        platform::write_u32(actor + 0x524, 0x8031_0ED8);
        abi_call1!(0x802D_7AA0, actor + 0x64C);
        platform::write_u32(actor + 0x760, 0);
        platform::write_u32(actor + 0x764, 0);
        platform::write_u8(actor + 0x768, 0);
        platform::write_u8(actor + 0x769, 0);
        platform::write_u32(actor + 0x76C, 0);
        platform::write_u32(actor + 0x770, 0);
        platform::write_u32(actor + 0x64C, 0x8031_0ED8);
    }
    // observed: 0x802DCDC0 is the matching save/restore epilogue; omitted.
    actor
}

/// Spawns or refreshes the child in one of the owner's 56 slot handles.
///
/// The owner arrives in `r3` and the source record in `r4`.
/// [`fn_806a8a40`] maps the source X to a slot index
/// `0..0x37`; the handle at `owner + 0x428 + index * 4` is resolved through
/// `0x80162D00`. A missing child is spawned with profile `0x135`, its `+0x774`
/// and `+0x77C` words become `slot` (incoming `r5`), and the new handle is
/// stored back; an existing child only copies `+0x77C` into `+0x774`.
///
/// # Original
/// - Ghidra: `FUN_806a8980` at `0x806A8980` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8980_FUN_806a8980.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3`/`mr r28,r4`/`mr r29,r5` right after it are the owner,
///   the source record and the slot, and the epilogue `bl` was being passed
///   `handle`, which is simply the routine's `r3` return.
///
/// # Arguments
/// * `owner` - owner actor, incoming `r3`; 56 slot handles at `+0x428`.
/// * `source` - source record, incoming `r4`; forwarded to [`fn_806a8a40`].
/// * `slot` - value written to the child's `+0x774` and `+0x77C`.
///
/// # Returns
/// The surviving child handle, or `0` when the source maps to no slot.
///
/// # Side effects
/// One slot lookup, possibly one actor spawn through `0x80064610` with the
/// 40-byte record filled by `0x806A8AA0`, and two child stores.
///
/// # Safety
/// The owner's slot array must be readable and the spawned actor writable.
///
/// # Confidence
/// medium - the slot arithmetic, the profile id and the two child stores are
/// literal; the two arguments of `0x806A8A40` are dropped by the
/// export and are supplied as `(owner, source)` from the sibling call in
/// `0x806A8AA0`, and the meaning of `slot` stays `// unknown:`.
pub unsafe fn fn_806a8980(owner: usize, source: usize, slot: u32) -> u32 {
    let index = fn_806a8a40(owner, source) as i32;
    let mut handle = 0u32;
    if index >= 0 {
        let entry = owner + index as usize * 4 + 0x428;
        let current = platform::read_u32(entry);
        let existing = abi_call1!(0x8016_2D00, current) as usize;
        if existing == 0 {
            // observed: `r1 + 8`, filled by 0x806A8AA0 (three floats);
            // 0x80064610 keeps its address in `0x80429D98`.
            let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 40]);
            abi_call3!(
                crate::platform::rel(0x806A_8AA0),
                record.as_mut_ptr() as u32,
                owner,
                source
            );
            let spawned = abi_call5!(
                0x8006_4610,
                0x135,
                platform::read_u32(owner + 4) & 1,
                record.as_mut_ptr() as u32,
                0,
                0
            ) as usize;
            platform::write_u32(spawned + 0x77C, slot);
            platform::write_u32(spawned + 0x774, slot);
            handle = platform::read_u32(spawned);
            platform::write_u32(entry, handle);
        } else {
            platform::write_u32(existing + 0x774, platform::read_u32(existing + 0x77C));
            handle = current;
        }
    }
    handle
}

/// Maps a world X coordinate to one of the 56 child slots.
///
/// `+0x424` is the per-slot width; the index is
/// `(x - (width * DAT_807CA4D0 + (+0x414 - DAT_807CA4D4))) / width`, truncated
/// toward zero. Anything outside `0..0x37` becomes `-1`.
///
/// # Original
/// - Ghidra: `FUN_806a8a40` at `0x806A8A40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8a40_FUN_806a8a40.c`
///
/// # Arguments
/// * `owner` - the owner; width `+0x424`, origin `+0x414`.
/// * `position` - address of the X coordinate (`float`).
///
/// # Returns
/// The slot index `0..0x37`, or `-1` when out of range.
///
/// # Side effects
/// None.
///
/// # Safety
/// `owner` must be readable and `position` must point at a readable `f32`.
///
/// # Confidence
/// high - the arithmetic, the `0x37` bound and the `-1` sentinel are literal;
/// only the two `DAT_807CA4Cx` offsets stay `// unknown:`.
pub unsafe fn fn_806a8a40(owner: usize, position: usize) -> i32 {
    let scale = platform::read_f32(owner + 0x424);
    let base = scale * platform::read_f32(crate::platform::rel(0x807C_A4D0))
        + (platform::read_f32(owner + 0x414) - platform::read_f32(crate::platform::rel(0x807C_A4D4)));
    let index = ((platform::read_f32(position) - base) / scale) as i32;
    if index < 0 || index > 0x37 {
        -1
    } else {
        index
    }
}

/// Handles one collision for the fireplace actor.
///
/// When the other actor's `+0x38C` byte is `1`, its vtable slot `+0x3F4` runs
/// with `(other, owner, 0)` and the owner switches to the state descriptor
/// `0x8082BBC8` through class slot `+0xD4`. Otherwise a `+0x2D` event byte of
/// `2` sets bit `1` of `+0xA1` and runs [`fn_806a8dd0`].
///
/// # Original
/// - Ghidra: `FUN_806a8b90` at `0x806A8B90` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8b90_FUN_806a8b90.c`
///
/// # Arguments
/// * `record` - the owner's collision record; `+0x04` owner, `+0xA1` flags.
/// * `event` - the event; `+0x04` the other actor, `+0x2D` the event kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls in the hit branch; the burst body plus a flag write in the
/// fire branch.
///
/// # Safety
/// Both records must be live; the owner's class vtable must be valid.
///
/// # Confidence
/// medium - every offset and call slot is literal; that `+0x38C == 1` means
/// "hit by a player" is inferred from the identical test in [`fn_806a6450`].
pub unsafe fn fn_806a8b90(record: usize, event: usize) {
    let other = platform::read_u32(event + 4) as usize;
    let owner = platform::read_u32(record + 4) as usize;

    if platform::read_u8(other + 0x38C) == 1 {
        let other_vtable = platform::read_u32(other + 0x60) as usize;
        abi_call3!(
            platform::read_u32(other_vtable + 0x3F4) as usize,
            other,
            owner,
            0
        );
        let owner_vtable = platform::read_u32(owner + 0x60) as usize;
        abi_call2!(
            platform::read_u32(owner_vtable + 0xD4) as usize,
            owner,
            crate::platform::rel(0x8082_BBC8u32)
        );
    } else if platform::read_u8(event + 0x2D) == 2 {
        platform::write_u8(record + 0xA1, platform::read_u8(record + 0xA1) | 2);
        crate::platform::in_frame(crate::platform::rel(0x806A_8DD0u32), || fn_806a8dd0(owner));
    }
}

/// Ends the fireplace actor with its burst effects and death sound.
///
/// The `+0xDC..+0xE4` velocity is scaled by `DAT_807CA4DC` into a 12-byte vector,
/// then two effects (`Wm_en_burst_m` at `0x807F3230` and
/// `Wm_en_firesnk_icehitsmk_h` at `0x807F3240`) spawn at `+0xAC` with that
/// vector, sound `0x51F` plays, and the actor is killed through `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_806a8dd0` at `0x806A8DD0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8dd0_FUN_806a8dd0.c`
///
/// # Arguments
/// * `actor` - live fireplace actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect spawns, one sound, one 8-byte position record and the actor's
/// removal.
///
/// # Safety
/// `actor` must be live; the two effect systems must be initialised.
///
/// # Confidence
/// high - both resource names, the scale constant, the sound id and every call
/// argument are literal (the first name is the export's `s__Wm_en_burst_m + 1`).
pub unsafe fn fn_806a8dd0(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_A4DC));
    let mut offset = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xDC) * scale,
        platform::read_f32(actor + 0xE0) * scale,
        platform::read_f32(actor + 0xE4) * scale,
    ]);

    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_3230u32), // "Wm_en_burst_m"
        0,
        actor + 0xAC,
        0,
        offset.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_3240u32), // "Wm_en_firesnk_icehitsmk_h"
        0,
        actor + 0xAC,
        0,
        offset.as_mut_ptr() as u32
    );

    let mut record = crate::platform::GuestLocal::new( [0u8; 8]);
    abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x51F,
        record.as_mut_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, actor);
}

/// Per-frame step of the fireplace actor.
///
/// When the `+0x04` flags have bit `0` set, the actor is advanced through
/// `0x8006CDE0` and `0x800955F0` and its `+0xEC` speed is floored at
/// `DAT_807CA4E0`. The two model panes at `+0x524` and `+0x64C` then receive
/// `Wm_jr_fireplace` / `Wm_jr_fireplace_ind` at the position with the `+0xDC`
/// offset. The `+0x778` and `+0x774` timers count down; the first firing runs
/// `0x8008C330(+0x148)` and the second hitting zero releases the `+0x524` pane
/// and kills the actor.
///
/// # Original
/// - Ghidra: `FUN_806a8ee0` at `0x806A8EE0` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8ee0_FUN_806a8ee0.c`
///
/// # Arguments
/// * `actor` - live fireplace actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two pane animations, two timer updates and, on expiry, one release and the
/// actor's removal.
///
/// # Safety
/// The two panes and the `+0x1EC` status block must be live.
///
/// # Confidence
/// high - both resource names, the two timers, the paragraph constants and every
/// call argument are literal.
pub unsafe fn fn_806a8ee0(actor: usize) {
    if platform::read_u32(actor + 4) & 1 != 0 {
        abi_call1!(0x8006_CDE0, actor);
        abi_call1!(0x8009_55F0, actor);
        if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0
            && platform::read_f32(actor + 0xEC) < platform::read_f32(crate::platform::rel(0x807C_A4E0))
        {
            platform::write_f32(actor + 0xEC, platform::read_f32(crate::platform::rel(0x807C_A4E0)));
        }
    }

    // observed: the 12-byte point is the position with the Y adjusted upward.
    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    point[0] = platform::read_u32(actor + 0xAC);
    point[1] = (platform::read_f32(actor + 0xB0) + platform::read_f32(crate::platform::rel(0x807C_A4A4))).to_bits();
    point[2] = platform::read_u32(actor + 0xB4);

    let model = platform::read_u32(actor + 0x524) as usize;
    abi_call6!(
        platform::read_u32(model + 0xA0) as usize,
        actor + 0x524,
        crate::platform::rel(0x807F_3260u32), // "Wm_jr_fireplace"
        0,
        point.as_mut_ptr() as u32,
        0,
        actor + 0xDC
    );
    let other = platform::read_u32(actor + 0x64C) as usize;
    abi_call6!(
        platform::read_u32(other + 0xA0) as usize,
        actor + 0x64C,
        crate::platform::rel(0x807F_3270u32), // "Wm_jr_fireplace_ind"
        0,
        point.as_mut_ptr() as u32,
        0,
        actor + 0xDC
    );

    if platform::read_i32(actor + 0x778) != 0 {
        platform::write_i32(actor + 0x778, platform::read_i32(actor + 0x778) - 1);
    }
    if platform::read_i32(actor + 0x778) == 0 {
        abi_call1!(0x8008_C330, actor + 0x148);
    }

    let remaining = platform::read_i32(actor + 0x774) - 1;
    platform::write_i32(actor + 0x774, remaining);
    if remaining < 0 {
        abi_call1!(platform::read_u32(model + 0x10) as usize, actor + 0x524);
        abi_call1!(0x8016_2510, actor);
    }
}

/// Builds an aim point 224 units above an actor plus a counted forward advance.
///
/// Computes `0.5 * owner[+0x424] + (owner[+0x414] - 224)`, adds
/// `owner[+0x424] * count` where `count` comes from [`fn_806a8a40`], and stores
/// the resulting three-float point (`x`, `owner[+0x420]`, `5500.0`).
///
/// # Original
/// - Ghidra: `FUN_806a8aa0` at `0x806A8AA0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a8aa0_FUN_806a8aa0.c`
///
/// # Arguments
/// * `out` - destination for three `f32` values.
/// * `owner` - actor supplying `+0x414`, `+0x420` and `+0x424`.
/// * `position` - second argument of [`fn_806a8a40`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]` and calls [`fn_806a8a40`].
///
/// # Safety
/// `out` must be writable for three floats and `owner` must be a live actor.
///
/// # Confidence
/// medium - every operand is literal; the multiply at `0x806A8B1C` is read as a
/// multiply by the integer count, which is the only reading under which the
/// `0x43300000` ladder has a consumer (see the note at the site).
pub unsafe fn fn_806a8aa0(out: usize, owner: usize, position: usize) {
    let forward = platform::read_f32(owner + 0x424);
    // observed: f2 = 0.5 * f3, f0 = f1 - 224.0, f31 = f2 + f0.
    let base = forward * 0.5 + (platform::read_f32(owner + 0x414) - 224.0);

    let count = fn_806a8a40(owner, position);
    // observed: `xoris`/`lis 0x4330`/`lfd`/`fsubs` - count -> f32.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (count as u32 as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_A4C8));

    // inferred: `fmuls f1,f1,f2` multiplies the forward scalar by the integer
    // count; the register-class mismatch is inherited from the export.
    platform::write_f32(out, base + forward * converted as f32);
    platform::write_f32(out + 4, platform::read_f32(owner + 0x420));
    platform::write_f32(out + 8, 5500.0); // observed: 0x807CA4D8
}

/// Destroys one registered `daJrFloorFire_c` state object of vtable `0x807F3858`.
///
/// # Original
/// - Ghidra: `FUN_806a93d0` at `0x806A93D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a93d0_FUN_806a93d0.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - the guard, teardown and free test are literal. Class attribution is
/// inferred from the `daJrFloorFire_c::StateID_Burn`/`StateID_Vanish` names at
/// `0x807F3810`/`0x807F3830` preceding this vtable.
pub unsafe fn fn_806a93d0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered `daJrFloorFire_c` state object of vtable `0x807F388C`.
///
/// # Original
/// - Ghidra: `FUN_806a9430` at `0x806A9430` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9430_FUN_806a9430.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object; `free` must describe the
/// allocator that owns it.
///
/// # Confidence
/// high - identical shape to [`fn_806a93d0`]; second state vtable of the same
/// class cluster. Which of the two vtable slots belongs to `StateID_Burn` and
/// which to `StateID_Vanish` is not proven, so no state name is claimed.
pub unsafe fn fn_806a9430(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_806a95b0` at `0x806A95B0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a95b0_FUN_806a95b0.c`
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the two strings through `0x802E1C40` (find `':'`) and `0x802E1AB4`
/// (compare).
///
/// # Safety
/// Both strings must be NUL-terminated; the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - instruction-for-instruction identical to [`fn_80699190`] (only the
/// `bl` displacements differ).
pub unsafe fn fn_806a95b0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    abi_call2!(0x802E_1AB4, (object_separator as usize) + 1, tail) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a9550` at `0x806A9550` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9550_FUN_806a9550.c`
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
/// - Ghidra: `FUN_806a9550` at `0x806A9550` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9550_FUN_806a9550.c`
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
pub unsafe fn fn_806a9550(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a9580` at `0x806A9580` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9580_FUN_806a9580.c`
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
/// - Ghidra: `FUN_806a9580` at `0x806A9580` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9580_FUN_806a9580.c`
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
pub unsafe fn fn_806a9580(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806a9670` at `0x806A9670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9670_FUN_806a9670.c`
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
/// - Ghidra: `FUN_806a9670` at `0x806A9670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a9670_FUN_806a9670.c`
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
pub unsafe fn fn_806a9670(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806a96a0` at `0x806A96A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a96a0_FUN_806a96a0.c`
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
/// - Ghidra: `FUN_806a96a0` at `0x806A96A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a96a0_FUN_806a96a0.c`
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
pub unsafe fn fn_806a96a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
