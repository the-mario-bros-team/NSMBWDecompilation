//! `daLineKinokoBlock_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};


/// Places the bolt on its mover and raises the release event when it is gone.
///
/// # Original
/// - Ghidra: `FUN_806ea410` at `0x806EA410` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea410_FUN_806ea410.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x4E0` with `0x800C1230`/`0x800C12B0` and writes the
/// offset position `+0xAC`/`+0xB0`. When the mover's `+0x28` result has no
/// `0x80358E50` binding, fires state event `0x8082E588` on `+0x394`.
///
/// # Safety
/// `actor`, its mover and both vtables must be live.
///
/// # Confidence
/// high - the two mover calls, the two stores and the virtual chain are
/// explicit; `0x80358E50` is kept by address as an `// unknown:` type id.
pub unsafe fn fn_806ea410(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4E0);
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x4E0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(position[0] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(position[1] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());

    let mover = vmethod0(actor + 0x54C, 0x28) as usize;
    if vmethod1(mover, 0x10, 0x8035_8E50) == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E588));
    }
}

/// Fires the bolt's full-range event when enough players are aboard.
///
/// # Original
/// - Ghidra: `FUN_806ea4e0` at `0x806EA4E0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea4e0_FUN_806ea4e0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fires state event `0x8082E5C8` on `+0x394` when the global limit at
/// `0x80429CA0` is non-zero and no larger than the player count.
///
/// # Safety
/// `actor` must be live; the collision lists must be readable.
///
/// # Confidence
/// high - the counted mask, the limit test and the event are explicit.
/// `observed:` the C prints the two helpers without arguments; both take the
/// owner mask and count from this reconstruction.
pub unsafe fn fn_806ea4e0(actor: usize) {
    let mask = crate::platform::in_frame(crate::platform::rel(0x806E_A030u32), || fn_806ea030(actor));
    let count = fn_806ea0f0(mask);
    let limit = platform::read_u32(0x8042_9CA0);
    if limit != 0 && limit <= count {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E5C8));
    }
}

/// Plays the bolt's boarding sound and sets the mover speed.
///
/// # Original
/// - Ghidra: `FUN_806ea550` at `0x806EA550` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea550_FUN_806ea550.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E41C0` with the manager `0x8042A078` and the zero-based slot
/// `+0x355`, then hands the stored mover speed `+0x5CC` to `0x800C1510` on the
/// mover `+0x4E0`.
///
/// # Safety
/// The audio manager, `actor` and its mover must be live.
///
/// # Confidence
/// high - the seven call words and the float argument are explicit; the callee
/// roles are `// inferred:` from the argument shape.
pub unsafe fn fn_806ea550(actor: usize) {
    platform::call7(
        0x800E_41C0,
        platform::read_u32(0x8042_A078),
        platform::read_u8(actor + 0x355).wrapping_sub(1) as u32,
        0,
        1,
        0,
        0,
        0,
    );
    call_f32_u32(
        0x800C_1510,
        platform::read_f32(actor + 0x5CC),
        (actor + 0x4E0) as u32,
    );
}

/// Copies the mover position into the bolt's offset position.
///
/// # Original
/// - Ghidra: `FUN_806ea5c0` at `0x806EA5C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea5c0_FUN_806ea5c0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the mover at `+0x4E0` and writes `position - (+0xD0, +0xD4)` to
/// `+0xAC`/`+0xB0`.
///
/// # Safety
/// `actor` and its mover must be live.
///
/// # Confidence
/// high - the two calls and the two subtractions are explicit.
pub unsafe fn fn_806ea5c0(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4E0);
    let mut position = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(0x800C_12B0, position.as_mut_ptr() as u32, actor + 0x4E0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(position[0] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().x());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(position[1] - crate::game::layouts::DBaseActor::at(actor as usize).center_offset().y());
}


/// Loads `g3d/cube_kinoko.brres` and its `M` pane.
///
/// # Original
/// `FUN_806E9E90`, `0x806E9E90`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e9e90_FUN_806e9e90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live block actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_cube_kinoko_807fe09c` from `s_g3d_cube_kinoko_brres_807fe084` and
/// binds the `s_cube_kinoko_M_807fe0a8` pane with priority `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - all three strings and the bind sequence are explicit.
pub unsafe fn fn_806e9e90(actor: usize) {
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
        crate::platform::rel(0x807F_E09Cu32),
        crate::platform::rel(0x807F_E084u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_E0A8u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Collects the player bit mask for one collision entry and its rider.
///
/// # Original
/// - Ghidra: `FUN_806e9f40` at `0x806E9F40` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9f40_FUN_806e9f40.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner object passed through to the character-id virtual.
/// * `entry` - collision entry; its actor pointer sits at `+0x04`.
///
/// # Returns
/// The mask of active player bits (`1 << character`) for the entry actor and,
/// when `0x8012DBE0` returns a second actor, for that rider too; `0` otherwise.
///
/// # Side effects
/// None; only reads the two actors, their `+0x6C` character-id virtual and the
/// global active-player mask at `0x80429CA8`.
///
/// # Safety
/// `entry`, the entry actor and any rider must be live with the same vtable
/// shape.
///
/// # Confidence
/// high - the state test, both mask tests and both virtual calls are literal;
/// the rider lookup `0x8012DBE0` is `// inferred:` from the paired bit test.
pub unsafe fn fn_806e9f40(actor: usize, entry: usize) -> u32 {
    let _ = actor;
    let other = platform::read_u32(entry + 4) as usize;
    let mut mask = 0u32;

    // Actors: the vtable is at `+0x60`. The active-player mask at `0x80429CA8`
    // is a byte (`lbz`), read again after the rider lookup. `cmplwi r4,4` on the
    // sign-extended id is unsigned, so a negative id fails.
    if other != 0 && DActor::at(other).kind() == 1 {
        let character = platform::read_u8(actor_method0(other, 0x6C) as usize) as i8 as i32 as u32;
        if character < 4 && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << character)) != 0 {
            mask = 1u32 << character;
            let rider = abi_call1!(0x8012_DBE0, other) as usize;
            if rider != 0 {
                let rider_character = platform::read_u8(actor_method0(rider, 0x6C) as usize) as i8 as i32 as u32;
                if rider_character < 4
                    && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << rider_character)) != 0
                {
                    mask |= 1u32 << rider_character;
                }
            }
        }
    }

    mask
}

/// ORs the player masks of three collision lists.
///
/// # Original
/// - Ghidra: `FUN_806ea030` at `0x806EA030` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea030_FUN_806ea030.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - owner object; lists at `+0x408`, `+0x40C` and `+0x410`.
///
/// # Returns
/// The union of [`fn_806e9f40`] over every entry of the three lists.
///
/// # Side effects
/// None; the first two lists advance through `+0x6C` / `+0x70`, the third
/// through `0x80075230(entry, actor + 0x3FC)`.
///
/// # Safety
/// Every list node and actor must be live.
///
/// # Confidence
/// high - the three loop shapes and the helper call are explicit.
pub unsafe fn fn_806ea030(actor: usize) -> u32 {
    let mut mask = 0u32;

    let mut entry = platform::read_u32(actor + 0x408) as usize;
    while entry != 0 {
        mask |= crate::platform::in_frame(crate::platform::rel(0x806E_9F40u32), || fn_806e9f40(actor, entry));
        entry = platform::read_u32(entry + 0x6C) as usize;
    }

    let mut entry = platform::read_u32(actor + 0x40C) as usize;
    while entry != 0 {
        mask |= crate::platform::in_frame(crate::platform::rel(0x806E_9F40u32), || fn_806e9f40(actor, entry));
        entry = platform::read_u32(entry + 0x70) as usize;
    }

    let mut entry = platform::read_u32(actor + 0x410) as usize;
    while entry != 0 {
        mask |= crate::platform::in_frame(crate::platform::rel(0x806E_9F40u32), || fn_806e9f40(actor, entry));
        entry = abi_call2!(0x8007_5230, entry, actor + 0x3FC) as usize;
    }

    mask
}

/// Counts the set bits of the low nibble of a player mask.
///
/// # Original
/// - Ghidra: `FUN_806ea0f0` at `0x806EA0F0` (32 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea0f0_FUN_806ea0f0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `mask` - player bit mask.
///
/// # Returns
/// The number of players in bits `0..3`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Pure arithmetic.
///
/// # Confidence
/// high - the four terms are literal.
pub unsafe fn fn_806ea0f0(mask: u32) -> u32 {
    (mask & 1) + (mask >> 1 & 1) + (mask >> 2 & 1) + (mask >> 3 & 1)
}

/// Starts the bolt actor: stores its scale, loads the model and opens the range.
///
/// # Original
/// - Ghidra: `FUN_806ea110` at `0x806EA110` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea110_FUN_806ea110.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor from [`fn_806eab20`].
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the offset words `+0xD0..+0xE4`, the scale pair `+0x318..+0x324`,
/// loads the model through [`fn_806e9e90`], registers a `0x8007FA40` range over
/// `+0x3FC`, sets `+0x4CC`, stores the mover length `+0x5CC` and the pane size
/// `+0x5D0`, and fires state event `0x8082E548` on `+0x394`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every store and both call sites are explicit; the `0x43300000`
/// `CONCAT44` block is the integer-to-double idiom and is folded to
/// `((flags >> 8) & 0xF) + 1`, with the `0x807CBE68` word as its `2^52` bias.
pub unsafe fn fn_806ea110(actor: usize) -> u32 {
    let flags = platform::read_u32(actor + 4);
    let scale = platform::read_f32(crate::platform::rel(0x807C_BE44));

    DBaseActor::at(actor).center_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_BE48)) * scale);
    DBaseActor::at(actor).center_offset().set_z(platform::read_f32(crate::platform::rel(0x807C_BE50)));
    DBaseActor::at(actor).center_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_BE4C)) * scale);
    let zero = platform::read_u32(crate::platform::rel(0x807C_BE54));
    DBaseActor::at(actor).scale().set_x(f32::from_bits(zero));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(zero));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(zero));

    crate::platform::in_frame(crate::platform::rel(0x806E_9E90u32), || fn_806e9e90(actor));

    DActor::at(actor).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE5C))));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_BE60))));
    DActor::at(actor).visible_size().set_x(scale * platform::read_f32(crate::platform::rel(0x807C_BE58)));
    DActor::at(actor).visible_size().set_y(scale * platform::read_f32(crate::platform::rel(0x807C_BE58)));

    let base = platform::read_f32(crate::platform::rel(0x807C_BE50));
    call_f64x4_u32x8(
        0x8007_FA40,
        base as f64,
        base as f64,
        scale as f64,
        -(scale as f64),
        (actor + 0x3FC) as u32,
        actor as u32,
        0,
        0,
        0,
        3,
        0,
        0,
    );
    platform::write_u32(actor + 0x4CC, 1);
    abi_call1!(0x8007_F900, actor + 0x3FC);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x(),
        DBaseActor::at(actor).pos().y() + DBaseActor::at(actor).center_offset().y(),
    ]);
    let count = ((flags >> 8) & 0xF) + 1;
    platform::write_f32(actor + 0x5CC, platform::read_f32(crate::platform::rel(0x807C_BE64)) * count as f32);
    call_f32_u32x4(
        0x800C_10F0,
        platform::read_f32(crate::platform::rel(0x807C_BE50)),
        (actor + 0x4E0) as u32,
        position.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x807C_BE38) + ((flags >> 0xE) & 4) as usize),
        0,
    );

    let size = (((flags >> 0xC) & 0xF) + 1) as i32;
    let signed = platform::read_u8(crate::platform::rel(0x807C_BE40) + (flags & 1) as usize) as i8 as i32;
    platform::write_u16(actor + 0x5D0, (size * signed) as u16);

    vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E548));
    1
}

/// Rebuilds the bolt transform from the current position and angle.
///
/// # Original
/// - Ghidra: `FUN_806ea330` at `0x806EA330` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea330_FUN_806ea330.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x700`-byte bolt actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Reads the owner position with `0x8006CED0`, builds the matrix at `+0x7C`
/// with `0x801C0BD0`, sets its halfword angle from `+0x104` with `0x8016EEF0`,
/// copies the matrix and the `+0xDC` offset word into the model holder
/// `+0x3F0`, and invokes its `+0x14` virtual.
///
/// # Safety
/// `actor` must be live and its model holder bound.
///
/// # Confidence
/// high - every helper and the two matrix arguments are explicit.
pub unsafe fn fn_806ea330(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().z() as u16, 0u16]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3F0, 0x14);
    1
}

/// Destroys a small helper block and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806ea9a0` at `0x806EA9A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ea9a0_FUN_806ea9a0.c`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - block that starts with the `0x8015F800` base object.
/// * `free_flag` - when positive, the block is also released.
///
/// # Returns
/// `this`, so the caller can chain the destructor.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive flag, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live block of the matching class.
///
/// # Confidence
/// high - the guard, the base destructor and the conditional free are literal.
pub unsafe fn fn_806ea9a0(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free_flag > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Constructs the `0x5D8`-byte actor whose body immediately follows the
/// translated `0x806E9F40` rider-mask helpers.
///
/// Allocates the object, runs the shared base constructor `0x80066FC0`, installs
/// the class vtable `0x807FE0B8`, initialises the resource holder at `+0x3D0`,
/// clears the `+0x3EC` word and initialises the three sub-objects at `+0x3F0`,
/// `+0x3FC` and `+0x4E0`.
///
/// # Original
/// - Ghidra: `FUN_806e9e10` at `0x806e9e10` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e9e10_FUN_806e9e10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, runs four sub-object constructors and writes the vtable and
/// the `+0x3EC` word.
///
/// # Safety
/// The allocator and the called constructors must be initialised.
///
/// # Confidence
/// medium - every call and offset is literal; the class identity is not named by
/// the export, so the role is only `// inferred:` from its neighbours.
pub unsafe fn fn_806e9e10() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x5D8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_E0B8));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_A2F0, actor + 0x3F0);
        abi_call1!(0x8007_F7A0, actor + 0x3FC);
        abi_call1!(0x800C_0D70, actor + 0x4E0);
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806eaac0` at `0x806EAAC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eaac0_FUN_806eaac0.c`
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
/// - Ghidra: `FUN_806eaac0` at `0x806EAAC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eaac0_FUN_806eaac0.c`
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
pub unsafe fn fn_806eaac0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806eaaf0` at `0x806EAAF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eaaf0_FUN_806eaaf0.c`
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
/// - Ghidra: `FUN_806eaaf0` at `0x806EAAF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eaaf0_FUN_806eaaf0.c`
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
pub unsafe fn fn_806eaaf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
