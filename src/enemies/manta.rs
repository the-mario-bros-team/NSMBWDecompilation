//! `daManta_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Drives the `manjirou` lift through its start and drop states.
///
/// State `1` integrates the stored velocity at `+0x6F4..+0x6FC` into the
/// position, steps the actor physics and counts `+0x728` down; when it reaches
/// zero the state becomes `2` and the button word `+0x744` is cleared. State `2`
/// keeps stepping the physics and posts event `0x8082E8F0` on the frame the lift
/// crosses height `0`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1340` at `0x806F1340` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1340_FUN_806f1340.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; state `+0x360`, position `+0xE8`,
///   velocity `+0x6F4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Accumulates the position, calls the physics steps `0x8006CD40`/`0x8006CDE0`,
/// zeroes 12 bytes at `+0x100` and may post the drop event.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// high - the two cases, the velocity adds, the timer and the closing compare
/// are literal; `0x807CC088` is `0.0f` in the image.
pub unsafe fn da_manta_execute_state_fly_rise(actor: usize) {
    abi_call3!(0x8015_F4F0, actor + 0x100, 0, 10);
    match crate::game::layouts::DActor::at(actor as usize).action_state() as i32 {
        1 => {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(crate::game::layouts::DBaseActor::at(actor as usize).speed().x() + crate::game::layouts::DaManta::at(actor as usize).unk_6f4());
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(crate::game::layouts::DBaseActor::at(actor as usize).speed().y() + crate::game::layouts::DaManta::at(actor as usize).unk_6f8());
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(crate::game::layouts::DBaseActor::at(actor as usize).speed().z() + crate::game::layouts::DaManta::at(actor as usize).unk_6fc());
            abi_call1!(0x8006_CD40, actor);
            let timer = (crate::game::layouts::DaManta::at(actor as usize).unk_728() as i32) - 1;
            crate::game::layouts::DaManta::at(actor as usize).set_unk_728((timer) as u32);
            if timer < 1 {
                crate::game::layouts::DaManta::at(actor as usize).set_unk_744(0);
                crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
            }
        }
        2 => {
            let before = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64;
            abi_call1!(0x8006_CDE0, actor);
            abi_call1!(0x8006_CD40, actor);
            // observed: 0x807CC088 is 0.0f - this is a height zero-crossing test.
            let floor = platform::read_f32(crate::platform::rel(0x807C_C088)) as f64;
            if floor < before && (crate::game::layouts::DBaseActor::at(actor as usize).speed().y() as f64) <= floor {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E8F0));
            }
        }
        _ => {}
    }
}

/// Runs the `manjirou` lift's exit countdown.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1480` at `0x806F1480` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1480_FUN_806f1480.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; timer `+0x72C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD90`, `0x8006CD40`, zeroes 12 bytes at `+0x100`, decrements
/// `+0x72C` and posts event `0x8082E930` when it reaches zero.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// medium - all three calls and the timer are literal; Ghidra prints
/// `0x8006CD90` without arguments, but the instruction stream leaves the object
/// pointer in `r3`, so `actor` is passed through.
pub unsafe fn da_manta_execute_state_fly_wait(actor: usize) {
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + 0x100, 0, 0xC);
    let timer = crate::game::layouts::DaManta::at(actor as usize).unk_72c() - 1;
    crate::game::layouts::DaManta::at(actor as usize).set_unk_72c(timer);
    if timer < 1 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E930));
    }
}

/// Runs the `manjirou` lift's post-drop settle state.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1560` at `0x806F1560` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1560_FUN_806f1560.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; variant byte `+0x348`, blink counter
///   `+0x964`, contact bytes `+0x952`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the physics, zeroes 12 bytes at `+0x100`, counts `+0x964` down and,
/// once it is zero, fills the eight contact bytes at `+0x952` with `0xD0` (or
/// `0x30` for the other variant).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the calls, the counter and the two fill values are literal; Ghidra
/// prints the fill byte as `2000`/`0xFFFFF830`, but the `addi` constants are
/// `+2000`/`-2000` and `memset` uses their low byte.
pub unsafe fn da_manta_execute_state_fly_fall(actor: usize) {
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + 0x100, 0x1500, 0xC);
    let blink = crate::game::layouts::DaManta::at(actor as usize).unk_964();
    if blink != 0 {
        crate::game::layouts::DaManta::at(actor as usize).set_unk_964(blink - 1);
    }
    if crate::game::layouts::DaManta::at(actor as usize).unk_964() == 0 {
        // observed: 0x8015F4F0 is memset; only the low byte of the value counts.
        let fill = if crate::game::layouts::DActor::at(actor as usize).facing() != 0 {
            0xFFFF_F830u32
        } else {
            2000u32
        };
        abi_call3!(0x8015_F4F0, actor + 0x952, fill, 8);
    }
}

/// Resets the tilt-controller actor for a fresh launch.
///
/// # Original
/// - Ghidra: `FUN_806f1210` at `0x806F_1210` (276 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1210_FUN_806f1210.c`
///
/// # Arguments
/// * `this` - live tilt actor; variant byte `+0x348`, selection word `+0x73C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets the frame budget `+0x728`
/// to `0x10`, stores the two per-frame rates `+0x6F4`/`+0x6F8` (the selected
/// `0.6`/`-0.6` and `0.88`/`0.95` entries each divided by `16.0`), clears
/// `+0x744`, stores `-0.002` at `+0x114`, the render flag `0xED00` at `+0x100`,
/// calls [`fn_806f1110`] and finally writes `1` at `+0x360`.
///
/// # Safety
/// `this` must be live; `+0x348` must be `0`/`1` and `+0x73C` must be `0`/`1`
/// (the original indexes the six-float stack table unchecked).
///
/// # Confidence
/// high - the two `lfsx` table reads, the `fdivs` by `16.0` (the
/// `0x43300000`/`0x80000010` pair minus `0x807C_C0C0`), the six float stores
/// and the final `+0x360 = 1` are literal. The stack table is
/// `[0.6, -0.6, 0.88, 0.95, 1.02, 1.02]` (the export's `local_38[4]` plus the
/// two `local_28`/`local_24` slots).
pub unsafe fn da_manta_initialize_state_fly_rise(this: usize) {
    const TABLE: [f32; 6] = [0.6, -0.6, 0.88, 0.95, 1.02, 1.02];

    let selection = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let variant = crate::game::layouts::DaManta::at(this as usize).unk_73c() as usize;
    let zero = platform::read_f32(crate::platform::rel(0x807C_C088));

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DaManta::at(this as usize).set_unk_728(0x10);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6f4(*TABLE.get_unchecked(selection) / 16.0);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6fc(zero);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6f8(*TABLE.get_unchecked(2 + variant) / 16.0);
    crate::game::layouts::DaManta::at(this as usize).set_unk_744(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.002);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0xED00 as u16) as i16);

    fn_806f1110(this);

    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}


/// Constructs the unnamed `0x968`-byte actor whose BRRES loader is
/// [`fn_806f03e0`] (`g3d/manjirou.brres`).
///
/// The constructor installs four vtables, one resource accessor, three
/// animation blocks and four callback tables. No class-name string appears in
/// this window; `manjirou` is the model name only.
///
/// # Original
/// `FUN_806EFEF0`, `0x806EFEF0`, 356 bytes,
/// `work/ghidra/rel-d_basesNP/export/806efef0_FUN_806efef0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x968` bytes and initialises the tables at `+0x430`, `+0x610`
/// and `+0x700`, the animation blocks at `+0x4A0`/`+0x4C8` and the motion
/// object at `+0x4F4`.
///
/// # Safety
/// The heap, the shared base constructor `0x80066FC0` and the callback-table
/// builder `0x802DC9A0` must be ready.
///
/// # Confidence
/// high - allocation size, vtables and table geometries are explicit.
pub unsafe fn da_manta_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x968) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_ED90));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        // unknown: 0x802DC9A0 builds callback tables (stride / count).
        abi_call5!(
            0x802D_C9A0,
            actor + 0x430,
            crate::platform::rel(0x806F_0060u32),
            crate::platform::rel(0x8064_B270u32),
            0x38,
            2
        );
        platform::write_u32(actor + 0x4A0, 0x8032_95D8);
        platform::write_u32(actor + 0x4A4, 0);
        platform::write_u32(actor + 0x4A8, 0);
        abi_call1!(0x8016_A5E0, actor + 0x4AC);
        platform::write_u32(actor + 0x4A0, crate::platform::rel(0x807F_EF40));
        platform::write_u32(actor + 0x4C8, 0x8032_95D8);
        platform::write_u32(actor + 0x4CC, 0);
        platform::write_u32(actor + 0x4D0, 0);
        abi_call1!(0x8016_A5E0, actor + 0x4D4);
        platform::write_u32(actor + 0x4C8, 0x8032_9578);
        platform::write_u32(actor + 0x4F0, 0);
        abi_call1!(0x802D_7AA0, actor + 0x4F4);
        platform::write_u32(actor + 0x4F4, crate::platform::rel(0x807E_2740));
        platform::write_u32(actor + 0x608, crate::platform::rel(0x807F_EE70));
        platform::write_u32(actor + 0x60C, actor as u32);
        abi_call5!(
            0x802D_C9A0,
            actor + 0x610,
            0x800D_B450,
            crate::platform::rel(0x8069_48F0u32),
            0x5C,
            2
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0x700,
            crate::platform::rel(0x8064_D780u32),
            crate::platform::rel(0x8060_1D10u32),
            8,
            3
        );
        platform::write_u8(actor + 0x957, 0);
        platform::write_u8(actor + 0x958, 0);
        platform::write_u8(actor + 0x959, 0);
        platform::write_u16(actor + 0x74A, 0);
        platform::write_u16(actor + 0x74C, 0);
        platform::write_u16(actor + 0x74E, 0);
        platform::write_u16(actor + 0x750, 0);
    }
    actor
}

/// Runs the placement callback of the `manjirou` actor.
///
/// It sizes the collision/transform block, stores the spawn variant into
/// `+0x740`, builds the two `0x5C`-byte motion records at `+0x610`, and either
/// installs the ground or the air transform set before refreshing the model.
///
/// # Original
/// `FUN_806F0140`, `0x806F0140`, 660 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f0140_FUN_806f0140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r30,r3` right after it is the actor, and the epilogue `bl` was
///   being passed `started`, which is simply the routine's `r3` return.
///
/// # Arguments
/// - `actor`: the `manjirou` object, incoming `r3`.
///
/// # Returns
/// `1` when the placement branch ran, `0` when the already-placed branch ran.
///
/// # Side effects
/// Writes the actor transform (`+0xAC..+0x114`, `+0x318..+0x348`), the motion
/// records at `+0x610`/`+0x66C`, and posts the state change at the end.
///
/// # Safety
/// `actor` must be a live object built by [`da_manta_c_class_init`]; the player table at
/// `0x8042A1C8` and the actor pointer at `0x80429E98` must be initialised.
///
/// # Confidence
/// medium - the control flow and stores are explicit, but the meaning of the
/// `0x807CC0xx` constants is unknown.
pub unsafe fn fn_806f0140(actor: usize) -> u32 {
    let scale = platform::read_f32(crate::platform::rel(0x807C_C088));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_C078))));
    call_f32x6_u32(
        0x800D_80B0,
        platform::read_f32(crate::platform::rel(0x807C_C07C)),
        platform::read_f32(crate::platform::rel(0x807C_C080)),
        platform::read_f32(crate::platform::rel(0x807C_C084)),
        scale,
        scale,
        platform::read_f32(crate::platform::rel(0x807C_C08C)),
        (actor + 0x6C8) as u32,
    );
    // observed: nine-argument render-state initialiser (0x40-byte records).
    call_u32x9(
        0x800D_F860,
        (actor + 0x6E0) as u32,
        0x40,
        0x20,
        2,
        0x800,
        0,
        0,
        8,
        0x80,
    );
    let flags = platform::read_u32(actor + 4);
    let variant = platform::read_i32(crate::platform::rel(0x807C_C068) + ((flags >> 8) & 0xC) as usize);
    crate::game::layouts::DaManta::at(actor as usize).set_unk_740(flags & 0xF);
    crate::game::layouts::DaManta::at(actor as usize).set_unk_734(variant as u32);
    if variant == -1 {
        crate::game::layouts::DaManta::at(actor as usize).set_unk_740(0);
    }
    crate::game::layouts::DaManta::at(actor as usize).set_unk_734(1);

    let started;
    if (crate::game::layouts::DaManta::at(actor as usize).unk_740() as i32) < 1 || (flags & 0x8000_0000) != 0 {
        abi_call1!(crate::platform::rel(0x806F_03E0), actor);
        abi_call2!(0x8016_A000, actor + 0x3F0, actor + 0x608);

        let secondary = platform::read_u32(crate::platform::rel(0x807C_C094));
        let extent = platform::read_f32(crate::platform::rel(0x807C_C090));
        let size = platform::read_f32(crate::platform::rel(0x807C_C088));
        let spawn = platform::read_u32(crate::platform::rel(0x807C_C004));
        // observed 0x806F02A8: `lfs f6,0x9C(r31)` -> 0x807CC08C (0.1f), the
        // only value stored at +0x114.
        let zero = platform::read_u32(crate::platform::rel(0x807C_C08C));
        let plane = platform::read_u32(0x8042_BB0C);
        let plane_offset = platform::read_f32(crate::platform::rel(0x807C_C090)) + platform::read_f32(0x8042_BB08);
        let angle = platform::read_u16(crate::platform::rel(0x807C_C064) + ((flags >> 7) & 2) as usize);

        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(spawn));
        // observed 0x806F0270..0x806F0278: stfs f5 (1.0, 0x807CC004)
        // lands in all three of +0xDC/+0xE0/+0xE4; 0.1 (0x807CC08C) is the
        // +0x114 store.
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(spawn));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(spawn));
        // observed: 800 decimal is the C's `+ 800`, i.e. `+0x320`.
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(size);
        crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(size);
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(extent);
        crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(extent);
        crate::game::layouts::DActor::at(actor as usize).set_unk_338(f32::from_bits(plane));
        crate::game::layouts::DActor::at(actor as usize).set_unk_33c(f32::from_bits(plane));
        crate::game::layouts::DActor::at(actor as usize).set_unk_340(plane_offset);
        crate::game::layouts::DActor::at(actor as usize).set_unk_344(plane_offset);
        crate::game::layouts::DActor::at(actor as usize).set_facing(((flags >> 8) & 1) as u8);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(secondary));
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(zero));

        // observed: `local_2c`/`local_24` are dead stack copies of the plane
        // values; they have no Rust-visible effect.
        let mut player = platform::read_u32(0x8042_9E98)
            + platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as u32 * 0x3B0;
        if platform::read_i32(player as usize + 0x2C) == 0 {
            player = 0;
        }

        // observed: 0x8008E410 writes a two-float probe into this 16-byte
        // stack block; the C reads the words at offsets +4 and +12.
        let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call3!(
            0x8008_E410,
            player,
            crate::game::layouts::DActor::at(actor as usize).unk_349(),
            probe.as_mut_ptr() as u32
        );
        let probe_a = f32::from_bits(probe[1]);
        let probe_b = f32::from_bits(probe[3]);
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y((probe_a - probe_b) - platform::read_f32(crate::platform::rel(0x807C_C098)));
        crate::game::layouts::DaManta::at(actor as usize).set_unk_73c(((flags >> 4) & 3) as i32);

        let mut motion = actor + 0x610;
        loop {
            let unit = platform::read_f32(crate::platform::rel(0x807C_C088));
            call_f32x4_u32x2(0x800D_B530, unit, unit, unit, unit, motion as u32, actor as u32);
            platform::write_u8(motion + 0x47, 10);
            platform::write_u8(motion + 0x45, 1);
            platform::write_u32(motion + 0x3C, 0x8000);
            abi_call1!(0x800D_AE80, motion);
            motion += 0x5C;
            if motion >= actor + 0x6C8 {
                break;
            }
        }

        if (crate::game::layouts::DaManta::at(actor as usize).unk_740() as i32) < 1 {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E8B0));
        } else {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E970));
        }
        abi_call1!(crate::platform::rel(0x806F_0C10), actor);
        started = 1u32;
    } else {
        abi_call2!(0x8006_4D10, actor, 1);
        started = 0u32;
    }
    started
}

/// Loads `g3d/manjirou.brres` and its `ridden`/`glass` parts.
///
/// The loader binds the `manjirou` pane, adds the `ridden` clip and the
/// `glass` pane, attaches both single/duplicate bindings, and finalises the
/// model and its two animation records.
///
/// # Original
/// `FUN_806F03E0`, `0x806F03E0`, 676 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f03e0_FUN_806f03e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clips `+0x430`/`+0x468`, assembly `+0x4A0`, glass `+0x4C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds the model, both `ridden` clips, the assembly and the
/// glass parts, and calls the rider sub-object's virtual slots `+0x34`/`+0x50`
/// with the model pointer.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every string, offset and call is explicit.
pub unsafe fn fn_806f03e0(actor: usize) {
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
        crate::platform::rel(0x807F_ED58u32),
        crate::platform::rel(0x807F_ED44u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_ED58u32));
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
    // observed: this loader finalises with 0x80064BD0, not 0x80064BF0.
    abi_call1!(0x8006_4BD0, actor + 0x3F0);

    let ridden = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x807F_ED64u32));
    let mut ridden_model = crate::platform::GuestLocal::new( [model]);
    let mut ridden_clip = crate::platform::GuestLocal::new( [ridden]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x430,
        ridden_model.as_mut_ptr() as u32,
        ridden_clip.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );
    let mut ridden_slot = crate::platform::GuestLocal::new( [ridden]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        ridden_slot.as_mut_ptr() as u32,
        0
    );

    // observed: the array element at +0x434 is the animated sub-object.
    let rider = platform::read_u32(actor + 0x434) as usize;
    vmethod0(rider, 0x34);
    let rider_vtable = platform::read_u32(rider) as usize;
    let rider_set = platform::read_u32(rider_vtable + 0x50) as usize;
    let mut rider_model = crate::platform::GuestLocal::new( [model]);
    platform::call4(
        rider_set,
        rider as u32,
        rider_model.as_mut_ptr() as u32,
        0,
        1,
    );

    let ridden_second = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x807F_ED6Cu32));
    let mut ridden2_model = crate::platform::GuestLocal::new( [model]);
    let mut ridden2_clip = crate::platform::GuestLocal::new( [ridden_second]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x468,
        ridden2_model.as_mut_ptr() as u32,
        ridden2_clip.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );
    let mut ridden2_slot = crate::platform::GuestLocal::new( [ridden_second]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x468,
        actor + 0x3F0,
        ridden2_slot.as_mut_ptr() as u32,
        1
    );
    let rider2 = platform::read_u32(actor + 0x46C) as usize;
    vmethod0(rider2, 0x34);

    let mut assembly_model = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        0x8016_5520,
        actor + 0x4A0,
        assembly_model.as_mut_ptr() as u32,
        2,
        actor + 0x3D0,
        0
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_C09C)),
        (actor + 0x4A0) as u32,
        0,
        (actor + 0x430) as u32,
    );
    call_f32_u32x3(
        0x8016_56C0,
        platform::read_f32(crate::platform::rel(0x807C_C09C)),
        (actor + 0x4A0) as u32,
        1,
        (actor + 0x468) as u32,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C084)),
        (actor + 0x3F0) as u32,
        (actor + 0x4A0) as u32,
    );

    let glass = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807F_ED74u32));
    let mut glass_model = crate::platform::GuestLocal::new( [model]);
    let mut glass_source = crate::platform::GuestLocal::new( [glass]);
    abi_call6!(
        0x8016_7420,
        actor + 0x4C8,
        glass_model.as_mut_ptr() as u32,
        glass_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        2
    );
    let mut glass_slot = crate::platform::GuestLocal::new( [glass]);
    abi_call5!(
        0x8016_7800,
        actor + 0x4C8,
        actor + 0x3F0,
        glass_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + 0x3F0, 0x18, (actor + 0x4C8) as u32);

    let second_pane = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x807F_ED64u32));
    let mut second_slot = crate::platform::GuestLocal::new( [second_pane]);
    abi_call5!(
        0x8016_7800,
        actor + 0x4C8,
        actor + 0x3F0,
        second_slot.as_mut_ptr() as u32,
        1,
        0
    );
    vmethod1(actor + 0x3F0, 0x18, (actor + 0x4C8) as u32);

    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Refreshes the `manjirou` model transform from the actor position and
/// rotation words.
///
/// The three position floats at `+0xAC..+0xB4` and the three 16-bit angles at
/// `+0x100..+0x104` are packed into a transform at `+0x7C`, copied to the
/// model `+0x3F0`, and the follow-up update `0x806F0F20` is invoked.
///
/// # Original
/// `FUN_806F0C10`, `0x806F0C10`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f0c10_FUN_806f0c10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `manjirou` object; model `+0x3F0`, transform `+0x7C`,
///   position `+0xAC..+0xB4`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform and model matrices and calls the model setters
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`.
///
/// # Safety
/// `actor` must be live and the model at `+0x3F0` attached.
///
/// # Confidence
/// medium - all stores are explicit, but the tail call `0x806F0F20` decodes to
/// `halt_baddata` and is kept address-only.
pub unsafe fn fn_806f0c10(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0) + platform::read_f32(actor + 0x6C8),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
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
        (actor + 0x7C) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + 0x7C, pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, yaw.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, roll.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);

    // unknown: 0x806F0F20 is `halt_baddata` in the export.
    abi_call1!(crate::platform::rel(0x806F_0F20), actor);
}

/// Resets the two `0x5C`-byte motion records of the `manjirou` lift.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f0bc0` at `0x806F0BC0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0bc0_FUN_806f0bc0.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; its records start at `+0x610`.
///
/// # Returns
/// Always `1`; the C returns a literal.
///
/// # Side effects
/// Calls `0x800DAED0` on `+0x610` and `+0x66C` (unknown: animation-record
/// release/reset, the same helper the constructor [`fn_806f0140`] uses to arm
/// the records).
///
/// # Safety
/// `actor` must be live and both records attached.
///
/// # Confidence
/// medium - the loop, the stride and the return are literal; only the callee's
/// role is inferred from the surrounding animation records.
pub unsafe fn fn_806f0bc0(actor: usize) -> u32 {
    let mut record = actor + 0x610;
    let mut index = 0u32;
    loop {
        abi_call1!(0x800D_AED0, record);
        index += 1;
        record += 0x5C;
        if index >= 2 {
            break;
        }
    }
    1
}

/// Points both motion records at the current wheel contact pairs.
///
/// Each record gets two 2-float points: the front record uses `+0x708`/`+0x70C`
/// as its anchor and `+0x710`/`+0x714` as its target, the rear record uses
/// `+0x700`/`+0x704` and `+0x708`/`+0x70C`. Both are handed to `0x800DB590`
/// (unknown: two-point solver) and the record's virtual `+0xC` is then called.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f0d00` at `0x806F0D00` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0d00_FUN_806f0d00.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; deltas `+0x700..+0x714`, records
///   `+0x610`/`+0x66C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800DB590` twice and virtual slot `+0xC` of both records.
///
/// # Safety
/// `actor` must be live and both records must have a valid vtable.
///
/// # Confidence
/// medium - the stack layout (two 8-byte point pairs per call) is read from the
/// instruction stream; the solver's meaning is `// unknown:`.
pub unsafe fn fn_806f0d00(actor: usize) {
    // observed: the C copies +0x710/+0x714 and +0x708/+0x70C into two adjacent
    // stack pairs, so the callee receives two 2-float points.
    let mut front_target = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x710),
        platform::read_f32(actor + 0x714),
    ]);
    let mut front_anchor = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x708),
        platform::read_f32(actor + 0x70C),
    ]);
    abi_call3!(
        0x800D_B590,
        actor + 0x610,
        front_target.as_mut_ptr() as u32,
        front_anchor.as_mut_ptr() as u32
    );
    vmethod0(actor + 0x610, 0xC);

    let mut rear_target = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x708),
        platform::read_f32(actor + 0x70C),
    ]);
    let mut rear_anchor = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x700),
        platform::read_f32(actor + 0x704),
    ]);
    abi_call3!(
        0x800D_B590,
        actor + 0x66C,
        rear_target.as_mut_ptr() as u32,
        rear_anchor.as_mut_ptr() as u32
    );
    vmethod0(actor + 0x66C, 0xC);
}

/// Fills the 256-entry angle history with the current yaw.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1110` at `0x806F1110` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1110_FUN_806f1110.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; yaw at `+0x100`, history `+0x752`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the same `u16` angle to `0x100` halfwords, `+0x752..+0x952`.
///
/// # Safety
/// `actor` must be live; the history region must be part of the object.
///
/// # Confidence
/// high - the load, the loop bound and the store are literal.
pub unsafe fn fn_806f1110(actor: usize) {
    let angle = crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16;
    let mut slot = actor + 0x752;
    while slot < actor + 0x952 {
        platform::write_u16(slot, angle);
        slot += 2;
    }
}

/// Pushes the current yaw into the byte-indexed angle history.
///
/// The stored index at `+0x954` advances by one modulo 256; the yaw is written
/// to `+0x752 + index * 2`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1140` at `0x806F1140` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1140_FUN_806f1140.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; yaw `+0x100`, ring index `+0x954`.
///
/// # Returns
/// The new index, `0..=255`.
///
/// # Side effects
/// Writes `+0x954` and one history slot.
///
/// # Safety
/// `actor` must be live and the history region allocated.
///
/// # Confidence
/// high - the mask, the store and the returned value are literal.
pub unsafe fn fn_806f1140(actor: usize) -> u32 {
    let index = platform::read_u16(actor + 0x954).wrapping_add(1) & 0xFF;
    platform::write_u16(actor + 0x954, index);
    platform::write_u16(
        actor + 0x752 + index as usize * 2,
        platform::read_u16(actor + 0x100),
    );
    index as u32
}

/// Turns the four wheel travel distances into yaw increments.
///
/// Each distance at `+0x718..+0x724` is divided by the rolling scale `0.6`
/// (`0x807CBFF0`), truncated to an integer step count, and used to index back
/// through the angle history written by [`fn_806f1140`]. The difference to the
/// previous angle is stored at `+0x74A..+0x752`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1170` at `0x806F1170` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1170_FUN_806f1170.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; distances `+0x718`, history `+0x752`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pushes one history entry (through [`fn_806f1140`]) and writes four `i16`
/// deltas at `+0x74A..+0x750`.
///
/// # Safety
/// `actor` must be live and the history region allocated.
///
/// # Confidence
/// medium - the division, the ring index and the four stores are literal; the
/// float-to-int helper identity is inferred from its call shape.
pub unsafe fn fn_806f1170(actor: usize) {
    let pushed = fn_806f1140(actor) as i32;
    // observed: 0x807CBFF0 is 0.6f - the wheel circumference factor.
    let scale = platform::read_f32(crate::platform::rel(0x807C_BFF0));
    let mut distance = actor + 0x718;
    let mut delta = actor + 0x74A;
    // observed: the C seeds the running angle from the current yaw word.
    let mut previous = platform::read_u16(actor + 0x100) as i16 as i32;
    while delta < actor + 0x752 {
        let travel = platform::read_f32(distance) / scale;
        // unknown: 0x802DCC4C is the compiler's float-to-int helper.
        let steps = call_f32_i32(0x802D_CC4C, travel);
        distance += 4;
        // observed: the C masks the doubled byte offset with 0x1FE, i.e. the
        // index is taken modulo 256.
        let slot = (pushed - steps) & 0xFF;
        let angle = platform::read_u16(actor + 0x752 + slot as usize * 2) as i16 as i32;
        platform::write_u16(delta, angle.wrapping_sub(previous) as u16);
        previous = angle;
        delta += 2;
    }
}

/// Releases a resource owner when it is non-null.
///
/// Calls `0x8015F800(owner, 0)` on every non-null owner and then, only when
/// `amount` is positive, hands the same owner to the allocator's release entry
/// `0x802B9280`. The owner is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_806f1b30` at `0x806F1B30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1b30_FUN_806f1b30.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the free call runs only when it is above zero.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be a live owner accepted by both callees.
///
/// # Confidence
/// high - the null test, the unconditional first call and the signed
/// `amount > 0` test are literal.
pub unsafe fn fn_806f1b30(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            // unknown: 0x802B9280 is the heap release entry used by this family.
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Runs the base constructor and installs the `0x807E_3E98` vtable at
/// `+0x00`.
///
/// # Original
/// - Ghidra: `FUN_806f0060` at `0x806F0060` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0060_FUN_806f0060.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8016_8D10(this)` and stores `0x807E_3E98` at `+0x00`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn fn_806f0060(this: usize) -> usize {
    abi_call1!(0x8016_8D10, this);
    crate::game::layouts::FBase::at(this as usize).set_id(crate::platform::rel(0x807E_3E98));
    this
}

/// Ticks the `manjirou` lift's two four-player contact timers and re-arms the
/// player that sits on the lift.
///
/// The two 4-byte arrays at `+0x95C` and `+0x960` are per-player countdowns:
/// the first is refreshed to `8` whenever a player stands on a wheel, the
/// second to `4` when that player is accepted. Both arrays are decremented by
/// one (down to zero) at the top of every call.
///
/// Both `0x5C`-byte wheel records at `+0x610`/`+0x66C` are walked as intrusive
/// lists (`record + 0x10`, then `node + 0xC`); each node's `+4` word is the
/// player actor. A player whose `+0x38C` byte is `1` reports its player index
/// through the `+0x6C` virtual of the vtable at `actor + 0x60`; indices below
/// `4` are honoured.
///
/// # Original
/// - Ghidra: `FUN_806f0db0` at `0x806F0DB0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0db0_FUN_806f0db0.c`
///
/// # Arguments
/// * `this` - live `manjirou` lift; timers `+0x95C..+0x964`, wheel records
///   `+0x610` and `+0x66C`.
/// * `flag_out` - writable word that is set to `1` when a player is newly
///   latched (never cleared here).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements both timer arrays, writes `8`/`4` into them, and calls
/// `0x80056CF0(player, 0x1C)` on a newly latched player. The shipped tail only
/// forwards "any byte of `+0x95C..+0x960` is non-zero" to `_restgpr_24`, so the
/// value has no caller-visible meaning.
///
/// # Safety
/// `this` must be a live lift whose two wheel lists contain live player actors
/// with a valid `+0x60` vtable, and `flag_out` must be writable.
///
/// # Confidence
/// high - both decrement loops, the two list walks, the `+0x38C != 1` gate, the
/// `< 4` index test, the `8`/`4` stores, the `0x1C` argument and the `stw` to
/// `r4` are literal in the raw words.
pub unsafe fn fn_806f0db0(this: usize, flag_out: usize) -> u32 {
    // observed: the two `do { if (*p) --*p; } while (p < end)` loops over the
    // four-byte arrays at +0x95C and +0x960.
    for offset in 0..4usize {
        let value = platform::read_u8(this + 0x95C + offset);
        if value != 0 {
            platform::write_u8(this + 0x95C + offset, value - 1);
        }
    }
    for offset in 0..4usize {
        let value = platform::read_u8(this + 0x960 + offset);
        if value != 0 {
            platform::write_u8(this + 0x960 + offset, value - 1);
        }
    }

    let mut record = this + 0x610;
    while record < this + 0x6C8 {
        let mut node = platform::read_u32(record + 0x10) as usize;
        while node != 0 {
            let actor = platform::read_u32(node + 4) as usize;
            let mut latched = 0usize;
            let mut index = 0usize;
            if platform::read_u8(actor + 0x38C) == 1 {
                // the virtual returns a pointer to the player-index byte.
                let code = actor_method0(actor, 0x6C) as usize;
                index = platform::read_u8(code) as usize;
                if index < 4 {
                    platform::write_u8(this + 0x95C + index, 8);
                    latched = actor;
                }
            }
            if latched != 0 && platform::read_u8(this + 0x960 + index) == 0 {
                if abi_call2!(0x8005_6CF0, latched, 0x1C) != 0 {
                    platform::write_u32(flag_out, 1);
                    platform::write_u8(this + 0x960 + index, 4);
                }
            }
            node = platform::read_u32(node + 0xC) as usize;
        }
        record += 0x5C;
    }

    // observed: a last scan of the `+0x95C` bytes: `li r3,1` on the first
    // non-zero one, else `li r3,0`; the caller reads `r3`.
    for offset in 0..4usize {
        if platform::read_u8(this + 0x95C + offset) != 0 {
            return 1;
        }
    }
    0
}

/// Projects five UI panes to screen space and stores their camera-relative
/// positions and horizontal spreads.
///
/// Pane `5` gives the base position: its translation gets the per-lane offset
/// `0x807CC0A8[+0x348]` (table `[-8.0, 8.0, 12.0, 20.0]`, verified) on X and
/// `12.0` on Y; the result, minus the camera origin `+0xAC/+0xB0`, is written
/// to `+0x710/+0x714`. Pane `1` is used twice: its `(0, 20.0, 0)` offset vector
/// is rotated by the pane transform (`0x801C1160`) and averaged 50/50 with the
/// pane-5 position into `+0x708/+0x70C`, and after a fresh transform lookup its
/// translation is stored (plus `12.0` on Y) at `+0x700/+0x704`. Finally panes
/// `2..=5` are sampled relative to pane `1`, and the absolute X spread of each
/// is written to the four floats at `+0x718`.
///
/// # Original
/// - Ghidra: `FUN_806f0f20` at `0x806F0F20` (496 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f0f20_FUN_806f0f20.c`
///
/// # Arguments
/// * `this` - layout owner; pane manager `+0x3F0`, lane byte `+0x348`, camera
///   origin `+0xAC/+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes seven floats: `+0x700`, `+0x704`, `+0x708`, `+0x70C`, `+0x710`,
/// `+0x714` and the four-entry array at `+0x718`.
///
/// # Safety
/// `this + 0x3F0` must be a live layout and panes `1..=5` must exist; the
/// 52-byte transform block passed to `0x8016F130`/`0x801C1160` must not exceed
/// the caller's frame.
///
/// # Confidence
/// medium - every offset, table entry and call is verified against the raw
/// words (`0x807CC0A8 = -8.0`, `+4 = 8.0`, `+8 = 12.0`, `+12 = 20.0`,
/// `0x807CC0B0 = 12.0`, `0x807CC0B4 = 20.0`, `0x807CC0B8 = 0.5`,
/// `0x807CC088 = 0.0`); the per-field roles (camera-relative X/Y, pane ids)
/// are `// inferred:` from the transform calls and are not named by the REL.
pub unsafe fn fn_806f0f20(this: usize) {
    // observed: 52-byte scratch block; the frame places the saved registers at
    // +0x94, so the API writes exactly 52 bytes.
    let mut buffer = crate::platform::GuestLocal::new( [0u32; 13]);

    // observed: pane 5 (pane id 5) is the base position.
    abi_call3!(0x8016_8180, this + 0x3F0, 5, buffer.as_mut_ptr() as u32);
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );

    let lane = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let base_x = position[0] + platform::read_f32(crate::platform::rel(0x807C_C0A8) + lane * 4);
    let base_y = position[1] + platform::read_f32(crate::platform::rel(0x807C_C0B0));
    crate::game::layouts::DaManta::at(this as usize).set_unk_710(base_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    crate::game::layouts::DaManta::at(this as usize).set_unk_714(base_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y());

    // observed: rotate the (0.0, 20.0, 0.0) offset by pane 1's transform, then
    // average it with the pane-5 position at 0.5 weight each.
    abi_call3!(0x8016_8180, this + 0x3F0, 1, buffer.as_mut_ptr() as u32);
    let offset = crate::platform::GuestLocal::new( [
        platform::read_f32(crate::platform::rel(0x807C_C088)),
        platform::read_f32(crate::platform::rel(0x807C_C0B4)),
        platform::read_f32(crate::platform::rel(0x807C_C088)),
    ]);
    let mut rotated = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x801C_1160,
        buffer.as_mut_ptr() as u32,
        offset.as_ptr() as u32,
        rotated.as_mut_ptr() as u32
    );
    let half = platform::read_f32(crate::platform::rel(0x807C_C0B8));
    let mid_x = half * base_x + half * rotated[0];
    let mid_y = half * base_y + half * rotated[1];
    crate::game::layouts::DaManta::at(this as usize).set_unk_708(mid_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    crate::game::layouts::DaManta::at(this as usize).set_unk_70c(mid_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y());

    // observed: pane 1's own translation, with 12.0 added to Y.
    abi_call3!(0x8016_8180, this + 0x3F0, 1, buffer.as_mut_ptr() as u32);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );
    let edge_x = position[0];
    let edge_y = position[1] + platform::read_f32(crate::platform::rel(0x807C_C0B0));
    crate::game::layouts::DaManta::at(this as usize).set_unk_700(edge_x - crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    crate::game::layouts::DaManta::at(this as usize).set_unk_704(edge_y - crate::game::layouts::DBaseActor::at(this as usize).pos().y());

    // observed: pane 1 is the reference X for the four pane-2..5 spreads.
    abi_call3!(0x8016_8180, this + 0x3F0, 1, buffer.as_mut_ptr() as u32);
    abi_call2!(
        0x8016_F130,
        buffer.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );
    let reference_x = position[0];

    for index in 0..4u32 {
        abi_call3!(
            0x8016_8180,
            this + 0x3F0,
            index + 2,
            buffer.as_mut_ptr() as u32
        );
        abi_call2!(
            0x8016_F130,
            buffer.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
        // observed: fcmpu + conditional fneg is `fabs`.
        let spread = (position[0] - reference_x).abs();
        platform::write_f32(this + 0x718 + index as usize * 4, spread);
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f1c50` at `0x806F1C50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c50_FUN_806f1c50.c`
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
/// - Ghidra: `FUN_806f1c50` at `0x806F1C50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c50_FUN_806f1c50.c`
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
pub unsafe fn fn_806f1c50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f1c80` at `0x806F1C80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c80_FUN_806f1c80.c`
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
/// - Ghidra: `FUN_806f1c80` at `0x806F1C80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1c80_FUN_806f1c80.c`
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
pub unsafe fn fn_806f1c80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
