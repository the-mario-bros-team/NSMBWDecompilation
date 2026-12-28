//! `daPropBlock_c`: 26 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk807262c0Character, ActUnk807262c0HolderVtable};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn};
use crate::game::layouts::{DaPropBlock, FBase};
use crate::game::layouts::{DaPropBlockOwner};
use crate::game::layouts::{DaPropBlockNode, DaPropBlockThis};


/// Constructs a `daPropBlock_c` actor in caller-provided storage.
///
/// Runs the shared base constructor `0x80094E80`, installs vtable `0x8080AF40`
/// at `+0x60`, installs the model/animation vtable `0x8080B1C0` at `+0x524`,
/// stores the self pointer at `+0x528`, initialises five sub-objects, and
/// overwrites `+0x58C` with the class vtable `0x807E3E98`.
///
/// # Original
/// `FUN_807262F0`, `0x807262F0`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/807262f0_FUN_807262f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - writable `daPowBlock_c` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Calls `0x80094E80`, `0x80069020`, `0x80169CD0`, `0x80168D10`,
/// `0x800D81E0`, `0x8007F7A0` and writes the listed fields.
///
/// # Safety
/// `actor` must provide the full object size (at least `+0x734`) and be aligned.
///
/// # Confidence
/// high - the three vtable/constant stores are explicit; the base-constructor
/// `this` is reconstructed from `80094e80_FUN_80094e80.c` in the main.dol
/// export.
pub unsafe fn da_prop_block_c(actor: usize) -> usize {
    // observed: 0x80094E80 is the actor base constructor; Ghidra loses its
    // `this` argument, so the actor is passed explicitly.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_AF40));
    DaPropBlock::at(actor).set_unk_524(crate::platform::rel(0x8080_B1C0));
    DaPropBlock::at(actor).set_self_backref(actor as u32);
    abi_call1!(0x8006_9020, actor + 0x52C);
    DaPropBlock::at(actor).set_brres_resource(0);
    abi_call1!(0x8016_9CD0, actor + 0x54C);
    abi_call1!(0x8016_8D10, actor + DaPropBlock::OFFSET_UNK_58C);
    DaPropBlock::at(actor).set_unk_58c(crate::platform::rel(0x807E_3E98));
    abi_call1!(0x800D_81E0, actor + 0x5C4);
    abi_call1!(0x8007_F7A0, actor + 0x734);
    actor
}

// ---------------------------------------------------------------------------
// Wave 4: daPropBlock_c stage actor (0x807276D0..0x807282D0)
// ---------------------------------------------------------------------------
//
// `daPropBlock_c` is the interactive prop block (carry/throw/down states).
// The class name and four state names come from `register_prop_states_80727d60`; the
// registration callback is the destructor `0x807280E0`. Fields used here are
// `// inferred:`: `+0x60` vtable, `+0xE8..+0xF0` velocity, `+0x12C` flags,
// `+0x175`/`+0x38D` player/state bytes, `+0x3D0` model instance, `+0x3EC`
// BRRES resource, `+0x3F0` animation object, `+0x5C4` model, `+0x734`
// collision, `+0x850` fallback velocity, `+0x864..+0x888` state timers.

/// Detaches the prop block from its player and clears the carried flag.
///
/// # Original
/// `FUN_807276D0`, `0x807276D0`, 80 bytes,
/// `work/ghidra/rel-d-basesNP/export/807276d0_FUN_807276d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daPropBlock_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900` and `0x8012E510`; clears `+0x175` and the low two bits
/// of `+0x12C`.
///
/// # Safety
/// `actor` must be live and the player index at `+0x38D` valid.
///
/// # Confidence
/// high - all calls and stores are explicit.
pub unsafe fn finalize_state_carry_807276d0(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32
    );
    abi_call2!(0x8012_E510, player, actor);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_2d(0);
    crate::game::layouts::DActor::at(actor as usize).set_unk_12c(crate::game::layouts::DActor::at(actor as usize).unk_12c() & 0xFFFF_FFFC);
}

/// Resets the prop block to its resting state.
///
/// Clears the velocity, resets the state timers at `+0x864..+0x888`, clears the
/// carried/collision flags and the model flags, restarts the collision object,
/// and copies the fallback value at `+0x850` into the position z (`+0xB4`).
///
/// # Original
/// `FUN_80727BD0`, `0x80727BD0`, 160 bytes,
/// `work/ghidra/rel-d-basesNP/export/80727bd0_FUN_80727bd0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daPropBlock_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x807272C0`, `0x800B3750`, `0x800D8510`, `0x8007F950`; writes the
/// velocity and timer/flag fields. Ghidra loses the argument of
/// `FUN_807272c0()`; the sibling `0x807278F0` passes the actor, so the Rust
/// passes `actor`.
///
/// # Safety
/// `actor` must be live and its sub-objects initialised.
///
/// # Confidence
/// high - the lost `this` is the only reconstruction.
pub unsafe fn initialize_state_down_80727bd0(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_D270));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(zero);

    abi_call1!(crate::platform::rel(0x8072_72C0), actor);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_864(0x12);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_868(0);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_870(1);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_874(1);
    abi_call3!(
        0x800B_3750,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
        0x13,
        0
    );
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_888(0);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_884(0);
    abi_call2!(0x800D_8510, actor + 0x5C4, 0);
    abi_call1!(0x8007_F950, actor + 0x734);
    crate::game::layouts::DaPropBlock::at(actor as usize).set_unk_880(0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaPropBlock::at(actor as usize).unk_850()));
}

/// Loads `g3d/block_fly.brres` and parents the model to the actor transform.
///
/// # Original
/// `FUN_80726AF0`, `0x80726AF0`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80726af0_FUN_80726af0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - flying-block object; accessor `+0x52C`, resource `+0x548`,
///   model `+0x54C`, transform `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/block_fly.brres`, binds `block_fly` with priority `0x128`,
/// attaches the model to `+0x524` through `0x8016A000`, and closes the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and the parent call are explicit.
pub unsafe fn load_prop_model_80726af0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x52C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_AF30u32),
        crate::platform::rel(0x8080_AF1Cu32)
    );
    DaPropBlock::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaPropBlock::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_AF30u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x54C,
        model_binding.as_mut_ptr() as u32,
        actor + 0x52C,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x54C);
    abi_call2!(0x8016_A000, actor + 0x54C, actor + DaPropBlock::OFFSET_UNK_524);
    abi_call1!(0x8006_90E0, actor + 0x52C);
}

// ---------------------------------------------------------------------------
// Wave 98, cluster 1: `block_fly` prop-block state bodies
// (0x807263D0..0x80727A30)
// ---------------------------------------------------------------------------
//
// The carried `block_fly` actor constructed at `0x807262F0` and given
// `g3d/block_fly.brres` by [`load_prop_model_80726af0`]. Its class name `daPropBlock_c`
// sits at `0x8080B298`; the neighbouring wave-4 bodies call the family
// `daPowBlock_c`, and [`initialize_state_down_80727bd0`] already uses the `daPropBlock_c` name
// for the same state family. Fields used below are `// inferred:` from the
// cluster: `+0x38D` carrying player slot, `+0x734` engine block created by
// `0x8007F7A0`/`0x8007FB10`, `+0x864..+0x888` state counters and flags,
// `+0x880` "engine block built", `+0x884` "hit player", `+0x888` "hit
// resolved", and the three nine-word collision records at `+0x818`, `+0x824`
// and `+0x834`.

/// Initialises the prop block for a new state.
///
/// # Original
/// - Ghidra: `FUN_807263D0` at `0x807263d0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807263d0_FUN_807263d0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the actor, and the epilogue `bl` was
///   passed `1`, which is simply the routine's `r3` return (`li r3,1` before it).
///
/// # Arguments
/// - `actor`: the prop actor, incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Copies the spawn height `+0xB4` to `+0x850`, loads the `block_fly` model
/// through [`load_prop_model_80726af0`], resets the collision sub-object `+0x5C4`, the
/// interface block `+0x148`, the three
/// collision records `+0x818..+0x840` and the mover block `+0x1EC`, and builds
/// the effect block `+0x734`.
///
/// # Safety
/// `actor` must be live and its sub-objects must be constructible.
///
/// # Confidence
/// medium - every store and call is explicit; the `+0x04` bitfield and the
/// `0x8008C3E0`/`0x8008C330` pair are `// unknown:` engine bookkeeping.
pub unsafe fn init_prop_block_807263d0(actor: usize) -> u32 {

    DaPropBlock::at(actor).set_unk_88c((FBase::at(actor).params() >> 0x1C) & 1);
    DaPropBlock::at(actor).set_unk_850(crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());

    // observed: the C prints `FUN_80726af0()` without an argument, but the same
    // register still holds the actor, exactly as in its own export.
    crate::platform::in_frame(crate::platform::rel(0x8072_6AF0u32), || load_prop_model_80726af0(actor));

    abi_call2!(0x800D_8280, actor + 0x5C4, actor);
    DaPropBlock::at(actor).set_unk_86c(1);
    // unknown: 0x8008C3E0/0x8008C330 initialise the interface block at +0x148
    // against the descriptor at 0x807CD24C.
    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor, crate::platform::rel(0x807C_D24Cu32));
    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);

    // observed: 0x807CD270 = 0.0f, 0x807CD274 = 8.0f.
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(8.0);
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(0.0);

    DaPropBlock::at(actor).set_unk_818(0);
    DaPropBlock::at(actor).set_unk_81c(0);
    DaPropBlock::at(actor).set_unk_820(0);
    DaPropBlock::at(actor).set_unk_824(0x8000_0001);
    DaPropBlock::at(actor).set_unk_828(0xFFFF_A000);
    DaPropBlock::at(actor).set_unk_82c(0x6000);
    DaPropBlock::at(actor).set_unk_830(0x1_0000);
    DaPropBlock::at(actor).set_unk_834(1);
    DaPropBlock::at(actor).set_unk_838(0x3000);
    DaPropBlock::at(actor).set_unk_83c(0xD000);
    DaPropBlock::at(actor).set_unk_840(0x8000);

    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        actor + DaPropBlock::OFFSET_UNK_818,
        actor + DaPropBlock::OFFSET_UNK_824,
        actor + DaPropBlock::OFFSET_UNK_834
    );

    DaPropBlock::at(actor).set_unk_880(0);
    crate::platform::in_frame(crate::platform::rel(0x8072_7190u32), || build_prop_block_collision_80727190(actor, 0));
    DaPropBlock::at(actor).set_unk_85c(0xFFFF_FFFF);
    DaPropBlock::at(actor).set_scale_x(1.0);

    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let dispatch = platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
    abi_call2!(dispatch, actor, crate::platform::rel(0x8083_0598u32));

    1
}

/// Releases the prop block's contact state.
///
/// # Original
/// - Ghidra: `FUN_80726640` at `0x80726640` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726640_FUN_80726640.c`
///
/// # Arguments
/// * `this` - the carried `block_fly` actor; hit flag `+0x884`, contact handle
///   `+0x128`, engine block `+0x734`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Clears the player event for event `0x13` when `+0x884` is set, clears
/// contact kind `3` when `+0x128` is not `-1`, and resets the `+0x734` block.
///
/// # Safety
/// `this` must be live and its engine block constructed.
///
/// # Confidence
/// high - both guards, both guard arguments and the reset call are literal.
pub unsafe fn release_prop_contact_80726640(this: usize) -> u32 {
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_884() != 0 {
        abi_call3!(
            0x800B_3720,
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
            0x13,
            0
        );
    }
    if crate::game::layouts::DActor::at(this as usize).unk_128() != -1 {
        abi_call3!(0x800B_3750, crate::game::layouts::DActor::at(this as usize).unk_128() as u32, 3, 0);
    }
    abi_call1!(0x8007_F950, this + 0x734);
    1
}

/// Sets the carried actor's position from the carrying player's position and orientation.
///
/// # Original
/// - Ghidra: `FUN_807266B0` at `0x807266b0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807266b0_FUN_807266b0.c`
///
/// # Arguments
/// * `this` - the carried actor; player slot `+0x38D`, own position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the carrying player exists and is not riding (kind `4`), reads the
/// player position through `0x8012DE80`, builds a matrix, concatenates the
/// vehicle's `+0x108` transform (`0x80056E30(player)`), and copies the actor position
/// into the result
/// through `0x8016F130`.
///
/// # Safety
/// The player returned by `0x8005F900` and its vehicle (from `0x80056E30`)
/// must be live.
///
/// # Confidence
/// medium - the guards and calls are literal; the roles of `0x8012DE80`,
/// `0x80056E30` and the direction of `0x8016F130` are `// inferred:` from the
/// argument shapes.
pub unsafe fn place_carried_block_807266b0(this: usize) {
    let player = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32) as usize;
    if player != 0 && abi_call2!(0x8005_6CF0, player, 4) == 0 {
        // unknown: 0x8012DE80 fills three floats from the player object.
        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x8012_DE80, position.as_mut_ptr() as u32, player);
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
        call_f32x3_u32(
            0x801C_0BD0,
            position[0],
            position[1],
            position[2],
            matrix.as_mut_ptr() as u32,
        );

        // unknown: 0x80056E30 returns the player's vehicle/board object.
        let vehicle = abi_call1!(0x8005_6E30, player) as usize;
        abi_call3!(
            0x801C_0540,
            matrix.as_mut_ptr() as u32,
            vehicle + 0x108,
            matrix.as_mut_ptr() as u32
        );
        abi_call2!(0x8016_F130, matrix.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    }
}

/// Rebuilds the carried block's model transform and effect position.
///
/// # Original
/// - Ghidra: `FUN_80726750` at `0x80726750` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726750_FUN_80726750.c`
///
/// # Arguments
/// * `this` - the carried actor; interface `+0x394`, position `+0xAC..+0xB4`,
///   angles `+0x100..+0x104`, matrix `+0x7C`, model `+0x54C`, offset block
///   `+0x704`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When interface virtual `+0x28` resolves to an object whose virtual `+0x14`
/// returns non-zero, calls [`place_carried_block_807266b0`]. Then raises the position by `8.0`,
/// normalises the angle triple with `0x80064AF0`, builds `+0x7C`, writes the
/// three rotations, binds matrix and `+0xDC` into the `+0x54C` model, and
/// concatenates a `10.0`-high offset into `+0x704`.
///
/// # Safety
/// `this` and its interface object must be live with writable model storage.
///
/// # Confidence
/// medium - every call and offset is literal; the interface chain role is
/// `// inferred:` from the two virtual slots.
pub unsafe fn rebuild_prop_matrix_80726750(this: usize) {
    let interface = vmethod0(this + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    if vmethod1(interface, 0x14, crate::platform::rel(0x8083_05D8)) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8072_66B0u32), || place_carried_block_807266b0(this));
    }

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_D274)),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    // unknown: 0x80064AF0 normalises a position/angle pair; the third argument
    // is the constant `1` used by every caller in this file.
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

    let mut pitch = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, yaw.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, roll.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + 0x54C, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x54C, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x54C, 0);

    abi_call3!(0x8016_8180, this + 0x54C, 1, this + 0x704);
    let mut lift = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, 10.0, 0.0, lift.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        this + 0x704,
        lift.as_mut_ptr() as u32,
        this + 0x704
    );
}

/// Selects the throw velocity for the carried block's contact state.
///
/// # Original
/// - Ghidra: `FUN_80726C90` at `0x80726c90` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726c90_FUN_80726c90.c`
///
/// # Arguments
/// * `this` - the carried actor; mover `+0x1EC`, velocity `+0xE8`/`+0xEC`,
///   bounce counter `+0x868`, variant byte `+0x45D`, flags `+0x274`.
/// * `source` - the contacting actor: kind byte `+0x38C`, event word `+0x08`,
///   vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For source kinds `1`/`2` (and no ground contact) selects the sign from
/// `0x800B2EE0(2)`, optionally halves both speeds, and dispatches the source's
/// virtual `+0x3F4` with event `0x11`. For source kind `3` and contact id
/// `0x19C`/`0x19D` it writes the sign word and a `3.5` or `-4.0` vertical
/// speed.
///
/// # Safety
/// Both actors must be live; the source must have a valid vtable.
///
/// # Confidence
/// medium - all constants and branches are literal; `0x800B2EE0` is an
/// unnamed two-way random/side selector.
pub unsafe fn set_prop_block_contact_speed_80726c90(this: usize, source: usize) {
    let kind = DActor::at(source).kind() as i8;
    if kind == 1 || kind == 2 {
        if this == 0 || abi_call1!(0x8007_0CB0, this + DActor::OFFSET_BC) == 0 {
            let side = abi_call1!(0x800B_2EE0, 2) as usize;
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_868(0);
            // 0x807CD290 = { 1.5f, -1.5f }, 0x807CD298 = 3.5f, 0x807CD29C = 0.5f.
            let mut horizontal = crate::game::layouts::Rel807CD290Record::at(crate::platform::rel(0x807C_D290)).entry(side);
            let mut vertical = platform::read_f32(crate::platform::rel(0x807C_D298));
            if DEn::at(this).in_water() {
                horizontal *= platform::read_f32(crate::platform::rel(0x807C_D29C));
                vertical *= platform::read_f32(crate::platform::rel(0x807C_D29C));
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(horizontal);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(vertical);
            if source != 0 {
                let vtable = platform::read_u32(source + DBase::OFFSET_VPTR) as usize;
                let dispatch = platform::read_u32(vtable + 0x3F4) as usize;
                abi_call3!(dispatch, source, this, 0x11);
            }
        }
    } else if kind == 3 {
        let contact = FBase::at(source).profile_name().wrapping_sub(0x19C);
        if contact < 2 {
            let side = abi_call1!(0x800B_2EE0, 2) as usize;
            let horizontal = crate::game::layouts::Rel807CD290Record::at(crate::platform::rel(0x807C_D290)).entry_u32(side);
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_868(0);
            let mut vertical = platform::read_f32(crate::platform::rel(0x807C_D298));
            // observed: the C copies the raw word of the 1.5/-1.5 pair.
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(horizontal));
            if crate::game::layouts::DActor::at(this as usize).bc().unk_88() & 0x3C00_0000 != 0 {
                vertical = platform::read_f32(crate::platform::rel(0x807C_D2A0));
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(vertical);
        }
    }
}

/// Rebinds the carried block to a new holder.
///
/// # Original
/// - Ghidra: `FUN_80726FC0` at `0x80726fc0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80726fc0_FUN_80726fc0.c`
///
/// # Arguments
/// * `this` - the carried actor; carrying slot `+0x38D`, holder `+0x76C`.
/// * `holder` - the actor that now carries the block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the holder's character byte from the object returned by the holder's
/// virtual `+0x6C`, stores the holder at `+0x76C`, and dispatches the actor's
/// own virtual `+0xD4` with event `0x808305D8`.
///
/// # Safety
/// `holder` must be live with a valid vtable at `+0x60` and `this + 0x60`.
///
/// # Confidence
/// high - the three stores and both virtual slots are literal.
pub unsafe fn rebind_prop_holder_80726fc0(this: usize, holder: usize) {
    let holder_vtable = platform::read_u32(holder + DBase::OFFSET_VPTR) as usize;
    let character_of = ActUnk807262c0HolderVtable::at(holder_vtable).unk_6c() as usize;
    let character = abi_call1!(character_of, holder) as usize;
    crate::game::layouts::DActor::at(this as usize).set_owner_player((ActUnk807262c0Character::at(character).unk_0()) as i8);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_76c(holder as u32);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let dispatch = platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
    abi_call2!(dispatch, this, crate::platform::rel(0x8083_05D8u32));
}

/// Runs the timer that keeps the block pressed against a ceiling.
///
/// # Original
/// - Ghidra: `FUN_80727030` at `0x80727030` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727030_FUN_80727030.c`
///
/// # Arguments
/// * `this` - the carried actor; timer `+0x870`, pitch `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `+0x870` is set, runs `0x8015F4F0` on the pitch with `0` and `0x800`,
/// writes the halfword back and clears `+0x870` when the helper reports done.
///
/// # Safety
/// `this` must be live for the halfword and the timer.
///
/// # Confidence
/// medium - the loop, the write-back and the clear are literal; the meaning of
/// `0x8015F4F0`'s `0x800` argument is `// unknown:`.
pub unsafe fn step_prop_yaw_80727030(this: usize) {
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_870() != 0 {
        let mut angle = crate::platform::GuestLocal::new( crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16);
        let result = abi_call3!(0x8015_F4F0, (angle.as_mut_ptr() as *mut u16) as u32, 0, 0x800);
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((*angle) as i16);
        if result != 0 {
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_870(0);
        }
    }
}

/// Builds the engine block at `+0x734` for the carried block.
///
/// # Original
/// - Ghidra: `FUN_80727190` at `0x80727190` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727190_FUN_80727190.c`
///
/// # Arguments
/// * `this` - the carried actor; built flag `+0x880`, block `+0x734`, size
///   word `+0x804`, holder `+0x76C`, mode byte `+0x38F`.
/// * `holder` - the actor stored at `+0x76C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x880` is clear, registers the block against descriptor
/// `0x8080AEFC` with a `1.0`-triple position, sets the size to `0x800`,
/// creates the block, stores the holder and sets `+0x880`.
///
/// # Safety
/// `this` must be live and the engine block storage writable.
///
/// # Confidence
/// medium - the guard, the descriptor, the triple and the flag are literal;
/// `0x8007FB10` has no recovered prototype.
pub unsafe fn build_prop_block_collision_80727190(this: usize, holder: u32) {
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_880() == 0 {
        let mut position = crate::platform::GuestLocal::new( [1.0f32; 3]);
        abi_call6!(
            0x8007_FB10,
            this + 0x734,
            this,
            crate::platform::rel(0x8080_AEFCu32),
            3,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
            position.as_mut_ptr() as u32
        );
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_804(0x800);
        abi_call1!(0x8007_F900, this + 0x734);
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_76c(holder);
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_880(1);
    }
}

/// Turns the carried block's hit flag into a player event.
///
/// # Original
/// - Ghidra: `FUN_80727220` at `0x80727220` (148 bytes)
/// - Extent: `stwu` prologue at `0x80727220` to the final `blr` at
///   `0x807272B0`, 148 bytes - matches `functions.tsv`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727220_FUN_80727220.c`
///
/// # Arguments
/// * `this` - the carried actor; carrying slot `+0x38D`, pending flag `+0x888`,
///   hit flag `+0x884`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x888` when the slot is `-1`. Otherwise, when a hit is pending and
/// the player record at `0x8042A320 + slot * 0x23C` has byte `+0x381` clear,
/// raises event `0x13` for the slot and sets `+0x884`.
///
/// # Safety
/// `0x8042A320` must point to the live player table.
///
/// # Confidence
/// medium - the table stride and the two flags are literal; the player field
/// at `+0x381` is `// inferred:` from the comparison.
pub unsafe fn emit_prop_event_80727220(this: usize) {
    let slot = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8;
    let mut triggered = false;
    if slot == -1 {
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_888(0);
    } else if crate::game::layouts::DaPropBlock::at(this as usize).unk_888() != 0 {
        let players = platform::read_u32(0x8042_A320) as usize;
        if platform::read_u8(players + slot as usize * 0x23C + 0x381) == 0 {
            triggered = true;
        }
    }
    if triggered {
        abi_call2!(0x800B_3600, slot as i32 as u32, 0x13);
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_884(1);
    }
}

/// Recomputes the carried block's follow position from the carrier.
///
/// # Original
/// - Ghidra: `FUN_807272C0` at `0x807272c0` (436 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807272c0_FUN_807272c0.c`
///
/// # Arguments
/// * `this` - the carried actor; position `+0xAC..+0xB4`, contacts
///   `+0x818`/`+0x824`/`+0x834`, mover `+0x1EC`, flags `+0x274`, holder
///   `+0x76C`, slot `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Briefly marks the three collision records fixed (`| 0x80000000`), counts up
/// to three contact tests (`0x80072BC0`, `0x8006EF40`, two `0x80072CB0`
/// probes), and when more than one contact is active copies the carrier
/// position plus `1.0` in Y and re-points `+0x76C` at the carrier. Clears the
/// fixed bits afterwards.
///
/// # Safety
/// `this` and its collision/mover sub-objects must be live.
///
/// # Confidence
/// medium - every mask, probe and store is literal; the mover query roles are
/// `// inferred:` from the count.
pub unsafe fn follow_carrier_position_807272c0(this: usize) {
    // observed: the C also loads the Z word into `local_1c` but never stores it
    // back, so only X and Y are tracked here.
    let mut x = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    let mut y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    let carrier = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32) as usize;
    if carrier != 0 {
        x = DBaseActor::at(carrier).pos().x().to_bits();
        y = DBaseActor::at(carrier).pos().y();
    }

    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_818(crate::game::layouts::DaPropBlock::at(this as usize).unk_818() | 0x8000_0000);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_824(crate::game::layouts::DaPropBlock::at(this as usize).unk_824() | 0x8000_0000);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_834(crate::game::layouts::DaPropBlock::at(this as usize).unk_834() | 0x8000_0000);

    // observed: the C keeps the first probe's result in `bVar4` and the second
    // probe's result in `iVar3`; the two are not interchangeable.
    let ground = abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0;
    let mut contacts = ground as u8;
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        contacts = 2;
    }

    let mut probe = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_D2A4)));
    if abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, (probe.as_mut_ptr() as *mut f32) as u32) != 0 {
        contacts |= 4;
    }
    *probe = platform::read_f32(crate::platform::rel(0x807C_D278));
    let last = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, (probe.as_mut_ptr() as *mut f32) as u32);

    let mut count = ground as u8;
    if contacts & 2 != 0 {
        count += 1;
    }
    if contacts & 4 != 0 {
        count += 1;
    }
    if last != 0 {
        count += 1;
    }

    if 1 < count {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(x));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(1.0 + y);
        if carrier != 0 {
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_76c(carrier as u32);
        }
    }

    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_818(crate::game::layouts::DaPropBlock::at(this as usize).unk_818() & 0x7FFF_FFFF);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_824(crate::game::layouts::DaPropBlock::at(this as usize).unk_824() & 0x7FFF_FFFF);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_834(crate::game::layouts::DaPropBlock::at(this as usize).unk_834() & 0x7FFF_FFFF);
}

/// Per-frame fall/land update for the carried block.
///
/// # Original
/// - Ghidra: `FUN_807274D0` at `0x807274d0` (408 bytes)
/// - Symbol: `daPropBlock_c::executeState_Wait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807274d0_FUN_807274d0.c`
///
/// # Arguments
/// * `this` - the carried actor; launcher `+0x87C`, engine block `+0x880`,
///   speeds `+0xE8`/`+0xEC`, bounce counter `+0x868`, mover `+0x1EC`, flags
///   `+0x274`, variant byte `+0x45D`, block `+0x734`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the engine block when `+0x87C` is clear, runs the base updates
/// `0x8006CDE0`/`0x800955F0`, halves the horizontal speed and sets the
/// vertical speed to `2.0` once on ground contact (`0x80072BC0`) while `+0x868` is
/// zero, raises `0x800651C0(this, 3, impulse)` when the bounce finished, and
/// ORs the two contact probes into `+0x274` (negating the horizontal speed
/// when either hits).
///
/// # Safety
/// `this` must be live; `0x80727180` is called by address because its export
/// decodes to `halt_baddata`.
///
/// # Confidence
/// medium - every store, constant and call is literal; `0x80727180` stays an
/// address-only call.
pub unsafe fn execute_state_wait_807274d0(this: usize) {
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_87c() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8072_7190u32), || build_prop_block_collision_80727190(this, 0));
    }

    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_880() != 0 {
        abi_call1!(0x8007_FDA0, this + 0x734);
    }

    let mut bounced = false;
    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
        // 0x807CD29C = 0.5f, 0x807CD288 = 2.0f.
        let half = platform::read_f32(crate::platform::rel(0x807C_D29C));
        let double = platform::read_f32(crate::platform::rel(0x807C_D288));
        if (crate::game::layouts::DaPropBlock::at(this as usize).unk_868() as i32) < 1 {
            let horizontal = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * half;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(double);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(horizontal);
            if DEn::at(this).in_water() {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(double * half);
            }
            let next = (crate::game::layouts::DaPropBlock::at(this as usize).unk_868() as i32) + 1;
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_868((next) as u32);
        } else {
            bounced = true;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
        }
    }

    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D2B0)));
    }

    let mut probe = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_D278)));
    let left = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, (probe.as_mut_ptr() as *mut f32) as u32);
    *probe = platform::read_f32(crate::platform::rel(0x807C_D2A4));
    let right = abi_call2!(0x8007_2CB0, this + DActor::OFFSET_BC, (probe.as_mut_ptr() as *mut f32) as u32);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(crate::game::layouts::DActor::at(this as usize).bc().unk_88() | left | right);
    if left != 0 || right != 0 {
        let horizontal = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-horizontal);
    }

    if bounced {
        // observed: 0x80429D08/0x80429D0C are the two words of one impulse.
        let mut impulse = crate::platform::GuestLocal::new( [
            platform::read_u32(0x8042_9D08),
            platform::read_u32(0x8042_9D0C),
        ]);
        abi_call3!(0x8006_51C0, this, 3, impulse.as_mut_ptr() as u32);
    }

    crate::platform::in_frame(crate::platform::rel(0x8072_7030u32), || step_prop_yaw_80727030(this));
    // unknown: 0x80727180 is truncated with `halt_baddata()` in the export.
    abi_call1!(crate::platform::rel(0x8072_7180), this);
}

/// Clears the carried block's state after it lands.
///
/// # Original
/// - Ghidra: `FUN_80727670` at `0x80727670` (88 bytes)
/// - Symbol: `daPropBlock_c::initializeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727670_FUN_80727670.c`
///
/// # Arguments
/// * `this` - the carried actor; motion byte `+0x175`, timer `+0x878`, slot
///   `+0x38D`, hit flags `+0x880`/`+0x884`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets motion state `9`, clears `+0x878`, restarts the base motion through
/// `0x80065480(this, 3, slot)` and clears both hit flags.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the four stores and the single call are literal.
pub unsafe fn initialize_state_carry_80727670(this: usize) {
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_878(0);
    abi_call3!(
        0x8006_5480,
        this,
        3,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32
    );
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_884(0);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_880(0);
}

/// Chooses between the carried and the discharged behaviour each frame.
///
/// # Original
/// - Ghidra: `FUN_80727720` at `0x80727720` (460 bytes)
/// - Symbol: `daPropBlock_c::executeState_Carry()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727720_FUN_80727720.c`
///
/// # Arguments
/// * `this` - the carried actor; slot `+0x38D`, motion byte `+0x175`, own
///   flags `+0x12C`, contacts `+0x824`/`+0x834`, mover `+0x1EC`, engine block
///   `+0x880`/`+0x734`, discharge flags `+0x878`/`+0x884`/`+0x888`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the carrier holds kind `0x46`, builds the engine block and holds the block at
/// the carrier, else clears `cc +0x2D`. When neither flag bit
/// (`+0x12C & 3`) is set and kind `4` is absent, follows the carrier's pitch;
/// in all other cases, when the block is thrown, marks the two collision records
/// (`| 0x900000`) and copies the slot byte to `+0x284`; then dispatches `+0xD4`
/// with `0x80830618` and clears
/// `+0xE8` when the block was not thrown.
///
/// # Safety
/// `this`, its carrier and the engine block storage must be live.
///
/// # Confidence
/// medium - every branch, store and call is literal; the `0x46` and `4` kinds
/// are `// inferred:` from the guard structure.
pub unsafe fn execute_state_carry_80727720(this: usize) {
    let carrier = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32) as usize;
    let kind = abi_call2!(0x8005_6CF0, carrier, 0x46);
    if kind == 0 {
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(0);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8072_7190u32), || build_prop_block_collision_80727190(this, carrier as u32));
    }

    let flags = crate::game::layouts::DActor::at(this as usize).unk_12c();
    if flags & 2 == 0 && flags & 1 == 0 && abi_call2!(0x8005_6CF0, carrier, 4) == 0 {
        let pitch = abi_call1!(0x8012_9910, carrier) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((DBaseActor::at(carrier).angle().y()).wrapping_add(pitch) as u16) as i16);
    } else {
        let thrown = flags & 2 != 0;
        if thrown {
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_824(crate::game::layouts::DaPropBlock::at(this as usize).unk_824() | 0x0090_0000);
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_834(crate::game::layouts::DaPropBlock::at(this as usize).unk_834() | 0x0090_0000);
            DaPropBlock::at(this).set_unk_284(crate::game::layouts::DActor::at(this as usize).owner_player() as u8);
        }
        crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).unk_130());
        // observed: raw copy of the -0.1875f word at 0x807CD2A8.
        crate::game::layouts::DBaseActor::at(this as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_D2A8)));

        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let dispatch = platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        abi_call2!(dispatch, this, crate::platform::rel(0x8083_0618u32));

        if !thrown {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
        }
        // observed 0x80727814: `+0x12C` is read again after the state change.
        if crate::game::layouts::DActor::at(this as usize).unk_12c() & 2 == 0 {
            abi_call2!(0x800D_8510, this + 0x5C4, 0);
        }
    }

    abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0);
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_880() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8072_66B0u32), || place_carried_block_807266b0(this));
        abi_call1!(0x8007_FDA0, this + 0x734);
    }

    if crate::game::layouts::DaPropBlock::at(this as usize).unk_878() == 0 {
        if crate::game::layouts::DaPropBlock::at(this as usize).unk_5cc() == 0 {
            abi_call2!(
                0x800B_3780,
                (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
                3
            );
            abi_call3!(
                0x800B_3720,
                (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
                0x13,
                0
            );
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_888(0);
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_878(1);
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_884(0);
        } else {
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_888(1);
        }
        crate::platform::in_frame(crate::platform::rel(0x8072_7220u32), || emit_prop_event_80727220(this));
    }
}

/// Converts the settled block into the throw state.
///
/// # Original
/// - Ghidra: `FUN_807278F0` at `0x807278f0` (252 bytes)
/// - Symbol: `daPropBlock_c::initializeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807278f0_FUN_807278f0.c`
///
/// # Arguments
/// * `this` - the carried actor; direction `+0x348`, carrier `+0x38D`,
///   speeds `+0xE8..+0xF0`, timers `+0x864..+0x874`, motion byte `+0x175`,
///   engine block `+0x734`/`+0x880`, height `+0x850`, carrier mask `+0x125`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the carrier's `+0xE8` (scaled by `0.75`) to the direction-dependent
/// `2.5`/`-2.5` launch speed, sets `-1.5` vertical speed, runs
/// [`follow_carrier_position_807272c0`], seeds the `0x12`-frame launch state, resets the engine
/// block, clears the carrier mask bit for the slot and restores the stored
/// height into `+0xB4`.
///
/// # Safety
/// `this` and its carrier must be live.
///
/// # Confidence
/// high - every constant, mask and store is literal; the carrier speed role is
/// `// inferred:` from the `0x75` scaling.
pub unsafe fn initialize_state_throw_807278f0(this: usize) {
    let carrier = abi_call1!(0x8005_F900, (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32) as usize;
    // 0x807CD2B8 = { 2.5f, -2.5f }, 0x807CD2C0 = 0.75f, 0x807CD2C4 = -1.5f.
    let direction = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let launch = crate::game::layouts::Rel807CD2B8Record::at(crate::platform::rel(0x807C_D2B8)).entry(direction)
        + platform::read_f32(crate::platform::rel(0x807C_D2C0)) * DBaseActor::at(carrier).speed().x();
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D2C4)));
    DBaseActor::at(this)
        .speed()
        .set_z(platform::read_f32(crate::platform::rel(0x807C_D270)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(launch);

    crate::platform::in_frame(crate::platform::rel(0x8072_72C0u32), || {
        follow_carrier_position_807272c0(this)
    });

    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_864(0x12);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_868(0);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_870(1);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_874(1);
    crate::game::layouts::DActor::at(this as usize).cc().set_unk_2d(9);
    abi_call1!(0x8007_F950, this + 0x734);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_880(0);
    abi_call3!(
        0x800B_3750,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        0x13,
        0
    );
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_888(0);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_884(0);
    let owner = crate::game::layouts::DActor::at(this).owner_player();
    let mask = 1u8.checked_shl(owner as u32 & 63).unwrap_or(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_unk_125(crate::game::layouts::DBaseActor::at(this as usize).unk_125() & !mask);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(f32::from_bits(crate::game::layouts::DaPropBlock::at(this as usize).unk_850()));
}

/// Per-frame launch update for the thrown block.
///
/// # Original
/// - Ghidra: `FUN_80727A30` at `0x80727a30` (412 bytes)
/// - Symbol: `daPropBlock_c::executeState_Throw()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727a30_FUN_80727a30.c`
///
/// # Arguments
/// * `this` - the carried actor; override speeds `+0x844`/`+0x848`, timer
///   `+0x864`, bounce counter `+0x868`, launcher `+0x87C`, speeds
///   `+0xE8`/`+0xEC`, mover `+0x1EC`, engine block `+0x880`/`+0x734`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Applies the two override speeds, counts down `+0x864`, rebuilds the engine
/// block with size `0x1800` when the timer expires, runs the base updates, and
/// repeats the ground-contact half/double speed step of [`execute_state_wait_807274d0`] before
/// clearing both overrides and calling `0x80727180` by address.
///
/// # Safety
/// `this` must be live; `0x80727180` is truncated in the export.
///
/// # Confidence
/// medium - every store and constant is literal; the shared launch step is
/// duplicated from [`execute_state_wait_807274d0`] and `0x80727180` stays address-only.
pub unsafe fn execute_state_throw_80727a30(this: usize) {
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_844() == 0.0 {
        if crate::game::layouts::DaPropBlock::at(this as usize).unk_848() != 0.0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(crate::game::layouts::DaPropBlock::at(this as usize).unk_848());
        }
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DaPropBlock::at(this as usize).unk_844());
    }

    if (crate::game::layouts::DaPropBlock::at(this as usize).unk_864() as i32) != 0 {
        let next = (crate::game::layouts::DaPropBlock::at(this as usize).unk_864() as i32) - 1;
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_864((next) as u32);
    }
    if (crate::game::layouts::DaPropBlock::at(this as usize).unk_864() as i32) == 0 && crate::game::layouts::DaPropBlock::at(this as usize).unk_87c() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8072_7190u32), || build_prop_block_collision_80727190(this, 0));
        crate::game::layouts::DaPropBlock::at(this as usize).set_unk_804(0x1800);
    }

    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    crate::platform::in_frame(crate::platform::rel(0x8072_7030u32), || step_prop_yaw_80727030(this));

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        let half = platform::read_f32(crate::platform::rel(0x807C_D29C));
        let double = platform::read_f32(crate::platform::rel(0x807C_D288));
        if (crate::game::layouts::DaPropBlock::at(this as usize).unk_868() as i32) == 0 {
            let horizontal = crate::game::layouts::DBaseActor::at(this as usize).speed().x() * half;
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(double);
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(horizontal);
            if DEn::at(this).in_water() {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(double * half);
            }
            let next = (crate::game::layouts::DaPropBlock::at(this as usize).unk_868() as i32) + 1;
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_868((next) as u32);
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
            crate::game::layouts::DaPropBlock::at(this as usize).set_unk_874(0);
            let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            let dispatch = platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
            abi_call2!(dispatch, this, crate::platform::rel(0x8083_0598u32));
        }
    }

    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, crate::game::layouts::DActor::at(this as usize).bc().unk_88()) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_D2B0)));
    }
    if abi_call1!(0x8009_7050, this) != 0 {
        let horizontal = crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-horizontal);
    }
    if crate::game::layouts::DaPropBlock::at(this as usize).unk_880() != 0 {
        abi_call1!(0x8007_FDA0, this + 0x734);
    }
    // unknown: 0x80727180 is truncated with `halt_baddata()` in the export.
    abi_call1!(crate::platform::rel(0x8072_7180), this);

    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_844(0.0);
    crate::game::layouts::DaPropBlock::at(this as usize).set_unk_848(0.0);
}

/// Adds a yaw to the second transform component and sets an x scale.
///
/// Resolves `model`'s named node, returns early unless its name compares equal
/// to `"plp"`, then converts the owner's signed `+0x854` angle to degrees
/// (`angle * 90 / 16384`, truncated toward zero), adds it to the second
/// decomposed component of `transform`, recomposes, and writes the scale vector
/// `[owner+0x84C, 1.0, 1.0]`.
///
/// # Original
/// - Ghidra: `FUN_807268c0` at `0x807268C0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807268c0_FUN_807268c0.c`
///
/// # Arguments
/// * `this` - object: owner pointer at `+0x04`.
/// * `node_index` - node index forwarded to `0x8023B300` untouched.
/// * `transform` - transform object decomposed and recomposed twice.
/// * `model` - model whose named node supplies the gate.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three calls on `transform` and one on `model`; writes the scale vector and
/// the second transform component.
///
/// # Safety
/// `model`, `transform` and the resolved owner must be live objects.
///
/// # Confidence
/// medium - all 62 words decode and the ladder is literal; only the
/// decompose/recompose split of `0x80241710`/`0x80241AA0` is inherited from the
/// merged sibling [`add_yaw_offset_to_joint_80722180`], and the component adjusted here is `+4`.
pub unsafe fn apply_plp_node_pose_807268c0(this: usize, node_index: u32, transform: usize, model: usize) {
    // unknown: 0x8023B300(model, node_index) resolves a named model node.
    let node = abi_call2!(0x8023_B300, model, node_index) as usize;
    let name_offset = DaPropBlockNode::at(node).unk_8();
    let name = if name_offset == 0 {
        0
    } else {
        node + name_offset as usize
    };

    // unknown: 0x802E1AB4 is a string equality helper; 0x8080AF18 is "plp".
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_AF18u32)) != 0 {
        return;
    }

    let owner = DaPropBlockThis::at(this).unk_4() as usize;
    // observed: `lha` of the signed halfword at +0x854.
    let angle = DaPropBlockOwner::at(owner).unk_854() as i32;
    // observed: mulli 90, srawi 14, addze -> truncation toward zero.
    let scaled = angle * 90;
    let mut degrees = scaled >> 14;
    if scaled < 0 && (scaled & 0x3FFF) != 0 {
        degrees += 1;
    }
    let delta = degrees as f32;

    // unknown: 0x80241710(transform, &mut [f32; 3]) decomposes the transform.
    let mut components = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8024_1710, transform, components.as_mut_ptr());
    // observed: the *second* component is adjusted (`r1+0x18 = buffer + 4`).
    components[1] += delta;
    // unknown: 0x80241AA0(transform, &[f32; 3]) recomposes the transform.
    abi_call2!(0x8024_1AA0, transform, components.as_ptr());

    let scale = crate::platform::GuestLocal::new( [
        DaPropBlockOwner::at(owner).unk_84c(),
        1.0f32, // observed: 0x807CD278
        1.0f32,
    ]);
    // unknown: 0x80241A00(transform, &[f32; 3]) writes the scale vector.
    abi_call2!(0x8024_1A00, transform, scale.as_ptr());
}

/// Aims the actor at the player with speed `1.0` from `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80727180` at `0x80727180` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80727180_FUN_80727180.c`
///
/// # Arguments
/// * `actor` - live actor whose position starts at `+0xAC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `0x80097170(actor, actor + 0xAC, 1.0)`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the exact sibling of `0x806E8990` with the second constant at
/// `0x807CD278`, which is also `1.0f32`.
pub unsafe fn call_trigger_with_pos_and_constant_80727180(actor: usize) -> u32 {
    call_f32_u32x2(
        0x8009_7170,
        platform::read_f32(crate::platform::rel(0x807C_D278)),
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    )
}


/// Registers the four `daPropBlock_c` state descriptors.
///
/// Each descriptor uses vtable `0x8080B310`, nine parameter words from a
/// 0x24-byte block, callback [`delete_prop_state_807280e0`], and a node at `descriptor-0x10`.
/// Four shared words at `0x8080AEFC..0x8080AF08` are copied after the states.
///
/// # Original
/// `FUN_80727D60`, `0x80727D60`, 884 bytes,
/// `work/ghidra/rel-d_basesNP/export/80727d60_FUN_80727d60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four descriptors/nodes and the four shared words.
///
/// # Safety
/// The REL state data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all four state strings and every descriptor field are explicit.
pub unsafe fn register_prop_states_80727d60() {
    // observed: 0x802DCD70/0x802DCDBC are compiler save/restore fragments.
    register_state_desc(
        crate::platform::rel(0x8083_0598),
        crate::platform::rel(0x8080_B298),
        crate::platform::rel(0x8080_B310),
        crate::platform::rel(0x8080_B208),
        crate::platform::rel(0x8072_80E0),
        crate::platform::rel(0x8083_0588),
    );
    register_state_desc(
        crate::platform::rel(0x8083_05D8),
        crate::platform::rel(0x8080_B2B4),
        crate::platform::rel(0x8080_B310),
        crate::platform::rel(0x8080_B22C),
        crate::platform::rel(0x8072_80E0),
        crate::platform::rel(0x8083_05C8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0618),
        crate::platform::rel(0x8080_B2D4),
        crate::platform::rel(0x8080_B310),
        crate::platform::rel(0x8080_B250),
        crate::platform::rel(0x8072_80E0),
        crate::platform::rel(0x8083_0608),
    );
    register_state_desc(
        crate::platform::rel(0x8083_0658),
        crate::platform::rel(0x8080_B2F4),
        crate::platform::rel(0x8080_B310),
        crate::platform::rel(0x8080_B274),
        crate::platform::rel(0x8072_80E0),
        crate::platform::rel(0x8083_0648),
    );

    // observed: four REL words copied into the shared block.
    platform::write_u32(crate::platform::rel(0x8080_AEFC), platform::read_u32(crate::platform::rel(0x807C_D2C8)));
    platform::write_u32(crate::platform::rel(0x8080_AF00), platform::read_u32(crate::platform::rel(0x807C_D2CC)));
    platform::write_u32(crate::platform::rel(0x8080_AF04), platform::read_u32(crate::platform::rel(0x807C_D274)));
    platform::write_u32(crate::platform::rel(0x8080_AF08), platform::read_u32(crate::platform::rel(0x807C_D270)));
}

/// Destroys a registered `daPropBlock_c` state object.
///
/// # Original
/// `FUN_807280E0`, `0x807280E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807280e0_FUN_807280e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - standard registered destructor shape.
pub unsafe fn delete_prop_state_807280e0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates `0x890` bytes and runs the constructor at `0x807262F0`.
///
/// # Original
/// - Ghidra: `FUN_807262c0` at `0x807262C0` (48 bytes)
/// - Symbol: `daPropBlock_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807262c0_FUN_807262c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object pointer, or `0` when the allocation fails.
///
/// # Side effects
/// Calls `0x801628C0(0x890)` and, when the result is non-null, calls
/// `0x807262F0` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x807262F0` must accept the
/// `0x890`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn class_init_807262c0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x890) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8072_62F0), object) as usize
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80728200` at `0x80728200` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728200_FUN_80728200.c`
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
pub unsafe fn call_interface_slot_18_80728200(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80728230` at `0x80728230` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728230_FUN_80728230.c`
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
pub unsafe fn call_interface_slot_24_80728230(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
