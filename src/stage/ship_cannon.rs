//! `daShipCannon_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DBg, DaShipCannon, FBase, SResDictNodeS};
use crate::game::bases::*;


/// Runs the fire cannon's burst timer and posts its interface event.
///
/// Decrements the countdown at `+0x63C` while it is nonzero. When it reaches
/// zero and the cannon is inside the camera window ([`ship_cannon_in_camera_window`]), `+0x640`
/// selects the burst builder: `0x80733B00` when zero, otherwise
/// [`ship_cannon_spawn_burst_entry`]. The `0x80830EA0` event is posted on the `+0x394` interface
/// on every zero-count frame, whether or not the window test passes.
///
/// # Original
/// - Ghidra: `FUN_80734170` at `0x80734170` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734170_FUN_80734170.c`
///
/// # Arguments
/// * `this` - fire-cannon object; countdown `+0x63C`, mode `+0x640`,
///   interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x63C`, may run a burst builder, and calls virtual slot `+0x18` of
/// `+0x394` with `0x80830EA0`.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// high - the countdown, mode branch, both burst targets and the event address
/// are explicit in the raw words.
pub unsafe fn da_ship_cannon_execute_state_rotation_wait(this: usize) {
    let mut remaining = crate::game::layouts::DaShipCannon::at(this as usize).unk_63c();
    if remaining != 0 {
        remaining -= 1;
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_63c(remaining);
    }

    if remaining == 0 {
        if ship_cannon_in_camera_window(this) != 0 {
            if crate::game::layouts::DaShipCannon::at(this as usize).unk_640() == 0 {
                // unknown: 0x80733B00 is the alternate burst builder; it has no
                // Rust body yet, so it is called by address.
                abi_call1!(crate::platform::rel(0x8073_3B00), this);
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8073_3C30u32), || ship_cannon_spawn_burst_entry(this));
            }
        }
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0EA0));
    }
}

/// Oscillates the fire cannon's perch tilt and mirrors it for the left barrel.
///
/// Index `(2 * +0x634 + u8(+0x348)) * 2 & 0x1FE` selects a signed step from
/// `0x807CD890` that is accumulated into `+0x644`. While the sum stays within
/// `-0x2000..=0x2000`, `+0x644` snaps to the matching value at `0x807CD7E0`
/// and the `0x80830E60` event is posted. The mirrored angle at `+0x646` is
/// `0x8000 - tilt` for variant `1` and `-tilt` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80734340` at `0x80734340` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80734340_FUN_80734340.c`
///
/// # Arguments
/// * `this` - fire-cannon object; variant `+0x634`, column byte `+0x348`,
///   tilt `+0x644`, mirrored tilt `+0x646`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both tilt halfwords and calls virtual slot `+0x18` of `+0x394` with
/// `0x80830E60` when the snap triggers.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface object.
///
/// # Confidence
/// high - the masked index, both tables, the `0x2000` window and the
/// `addis`/`addi`/`neg` mirror sequence are decoded from the raw words, and the
/// mirror matches the sibling at [`ship_cannon_load_model`].
pub unsafe fn da_ship_cannon_execute_state_return_rotation_move(this: usize) {
    let row = (crate::game::layouts::DaShipCannon::at(this as usize).unk_634() << 1) & 0xFFFF_FFFE;
    let index = ((row
        .wrapping_add(crate::game::layouts::DActor::at(this as usize).facing() as u32)
        << 1)
        & 0x1FE) as usize;

    let tilt = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16)
        .wrapping_add(crate::game::layouts::RecDaShipCannonExecuteStateReturnRotationMoveBlock::at(crate::platform::rel(0x807C_D890)).unk_0(index) as i16);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(tilt as u16);

    if (-0x2000..=0x2000).contains(&tilt) {
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(crate::game::layouts::RecDaShipCannonExecuteStateReturnRotationMoveBlock::at(crate::platform::rel(0x807C_D7E0)).unk_0(index));
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0E60));
    }

    if crate::game::layouts::DaShipCannon::at(this as usize).unk_634() == 1 {
        // observed: `addis +1` / `addi -0x8000` / `neg`, i.e. `0x8000 - tilt`
        // after the 16-bit wrap.
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(0x8000u16.wrapping_sub(crate::game::layouts::DaShipCannon::at(this as usize).unk_644()));
    } else {
        let negated = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16).wrapping_neg();
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(negated as u16);
    }
}

/// Advances the tilt ramp of the rotating rail actor.
///
/// Decrements the delay `+0x63C` (stopping at zero) and, on the frame it
/// reaches zero, adds the per-`(mode, variant)` step from the `s16[4]` table at
/// `0x807CD880` (`{512, -512, -512, 512}`) to `+0x644`. The sum is truncated to
/// a halfword and sign-extended; outside `-9727..=9727` the slot's reset value
/// from the `s16[4]` table at `0x807CD888` (`{9728, -9728, -9728, 9728}`) is
/// stored instead and the message `0x80830EE0` is posted through virtual
/// `+0x18` of the `+0x394` interface. The mirror angle `+0x646` is finally
/// `0x8000 - tilt` when `+0x634 == 1`, else `-tilt`.
///
/// # Original
/// - Ghidra: `FUN_80734240` at `0x8073_4240` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734240_FUN_80734240.c`
///
/// # Arguments
/// * `this` - actor; delay `+0x63C`, mode `+0x634`, variant byte `+0x348`,
///   tilt `+0x644`, mirror `+0x646`, interface object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May decrement `+0x63C`, write `+0x644`/`+0x646` and dispatch one virtual
/// message.
///
/// # Safety
/// `this` must be live and `+0x394` must hold a valid interface vtable.
///
/// # Confidence
/// high - the table index (`rlwinm` pairs producing `((mode*2 + byte) * 2) &
/// 0x1FE`), the `0x2600`/`0xDA00` clamp pair (9728/-9728), the `extsh` before
/// the test, and both table values were read from the image; the mirror
/// `0x8000 - tilt` matches the translated sibling at `0x80733A40`.
pub unsafe fn da_ship_cannon_execute_state_rotation_move(this: usize) {
    let delay = crate::game::layouts::DaShipCannon::at(this as usize).unk_63c();
    if delay != 0 {
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_63c(delay - 1);
    }
    if crate::game::layouts::DaShipCannon::at(this as usize).unk_63c() == 0 {
        let mode = crate::game::layouts::DaShipCannon::at(this as usize).unk_634() as i32;
        let slot = ((mode * 2 + crate::game::layouts::DActor::at(this as usize).facing() as i32) * 2 & 0x1FE) as usize;

        let step = crate::game::layouts::RecDaShipCannonExecuteStateRotationMoveBlock::at(crate::platform::rel(0x807C_D880)).unk_0(slot) as i16 as i32;
        let sum = (crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16 as i32 + step) as u16;
        crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(sum);

        let tilt = sum as i16 as i32;
        if tilt > 0x25FF || tilt < -0x25FF {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_644(crate::game::layouts::RecDaShipCannonExecuteStateRotationMoveBlock::at(crate::platform::rel(0x807C_D888)).unk_0(slot));
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0EE0));
        }

        let tilt = crate::game::layouts::DaShipCannon::at(this as usize).unk_644() as i16;
        if mode == 1 {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646(0x8000u16.wrapping_sub(tilt as u16));
        } else {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_646((tilt as u16).wrapping_neg());
        }
    }
}


/// Constructs the unnamed `0x660`-byte rotating-pedestal actor.
///
/// # Original
/// `FUN_807333C0`, `0x807333C0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/807333c0_FUN_807333c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x660` bytes, runs the shared base constructor, installs vtable
/// `0x8080D628`, the sub-vtable `0x8080D708` and a self-pointer at `+0x3D4`,
/// then builds the accessor `+0x3D8`, the model holder `+0x3F8` and the two
/// motion blocks `+0x438`/`+0x51C`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every vtable and field offset is explicit; `// inferred:` it is the
/// constructor used by [`rot_cannon_load_model`] and [`ship_cannon_load_model`].
pub unsafe fn da_ship_cannon_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x660) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaShipCannon::OFFSET_VPTR, crate::platform::rel(0x8080_D628));
        DaShipCannon::at(actor as usize).set_unk_3d0(crate::platform::rel(0x8080_D708));
        DaShipCannon::at(actor as usize).set_unk_3d4(actor as u32);
        abi_call1!(0x8006_9020, actor + DaShipCannon::OFFSET_UNK_3D8);
        DaShipCannon::at(actor as usize).set_unk_3f4(0);
        abi_call1!(0x8016_9CD0, actor + DaShipCannon::OFFSET_UNK_3F8);
        abi_call1!(0x8007_F7A0, actor + DaShipCannon::OFFSET_UNK_438);
        abi_call1!(0x8007_F7A0, actor + DaShipCannon::OFFSET_UNK_51C);
    }
    actor
}

/// Loads `g3d/houdai_slope.brres` and parents the model to the actor.
///
/// # Original
/// `FUN_80733A40`, `0x80733A40`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80733a40_FUN_80733a40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - sloped-pedestal object from [`da_ship_cannon_c_class_init`]; accessor
///   `+0x3D8`, resource `+0x3F4`, model `+0x3F8`, parent `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `houdai_slope` at priority `0x20`, parents the
/// model, then closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and the parent call are explicit.
pub unsafe fn ship_cannon_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaShipCannon::OFFSET_UNK_3D8,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_D608u32),
        crate::platform::rel(0x8080_D5F0u32)
    );
    DaShipCannon::at(actor).set_unk_3f4(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaShipCannon::OFFSET_UNK_3F4, crate::platform::rel(0x8080_D608u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaShipCannon::OFFSET_UNK_3F8,
        model_binding.as_mut_ptr() as u32,
        actor + DaShipCannon::OFFSET_UNK_3D8,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaShipCannon::OFFSET_UNK_3F8);
    abi_call2!(0x8016_A000, actor + DaShipCannon::OFFSET_UNK_3F8, actor + DaShipCannon::OFFSET_UNK_3D0);
    abi_call1!(0x8006_90E0, actor + DaShipCannon::OFFSET_UNK_3D8);
}

/// Releases the two model holders of the `+0x438`/`+0x51C` actor.
///
/// # Original
/// - Ghidra: `FUN_80733790` at `0x80733790` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733790_FUN_80733790.c`
///
/// # Arguments
/// * `actor` - the actor; holders `+0x438` and `+0x51C`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls the holder release `0x8007F950` twice.
///
/// # Safety
/// `actor` must be live and both holders constructed.
///
/// # Confidence
/// high - both offsets and the constant return are literal.
pub unsafe fn ship_cannon_release_model_holders(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaShipCannon::OFFSET_UNK_438);
    abi_call1!(0x8007_F950, actor + DaShipCannon::OFFSET_UNK_51C);
    1
}

/// Tears down the `+0x438`/`+0x51C` actor and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80734400` at `0x80734400` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734400_FUN_80734400.c`
///
/// # Arguments
/// * `actor` - object to tear down; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Releases the holders `+0x51C`, `+0x438`, `+0x3F8` and `+0x3D8` with the
/// `-1` sentinel, calls the base teardown `0x800671B0(actor, 0)`, then frees
/// through `0x80162920` when `free > 0`.
///
/// # Safety
/// `actor` must be null or live.
///
/// # Confidence
/// high - the four releases, the base call and the free are literal.
pub unsafe fn ship_cannon_teardown_actor(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8007_F810, actor + DaShipCannon::OFFSET_UNK_51C, 0xFFFF_FFFF);
        abi_call2!(0x8007_F810, actor + DaShipCannon::OFFSET_UNK_438, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, actor + DaShipCannon::OFFSET_UNK_3F8, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + DaShipCannon::OFFSET_UNK_3D8, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Destroys one registered state object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_807347D0` at `0x807347D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807347d0_FUN_807347d0.c`
///
/// # Arguments
/// * `state` - state object to destroy; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `state` pointer.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and then `0x802B9280(state)` when `free > 0`.
///
/// # Safety
/// `state` must be null or live.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn ship_cannon_destroy_state_object(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Starts the sloped rotating pedestal: decodes the parameter nibbles, builds
/// the two element ranges and dispatches the tilt state.
///
/// Stores the five nibbles of the parameter word into `+0x630..+0x640`, the
/// `(nibble + 1) * 30` count into `+0x648`, seeds seven `1.0` scale words, lifts
/// `+0xB0` by `16.0` in mode 1, builds the three-instance `(-8, 6, 8, -10)`
/// range and the one-instance `(-8, 14, 8, -1)` range through `0x8007FB10`,
/// reads the tilt/facing halfwords from the two `s16` tables, stores the tilt
/// and its negation, binds `g3d/houdai_slope.brres` and dispatches one of the
/// two interface states.
///
/// # Original
/// - Ghidra: `FUN_80733490` at `0x80733490` (596 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733490_FUN_80733490.c`
///
/// # Arguments
/// * `actor` - the pedestal; flags `+0x04`, scales `+0xD0..+0xD8`, angle
///   `+0x104`, side byte `+0x348`, interface `+0x394`, ranges `+0x438` and
///   `+0x51C`, derived fields `+0x600..+0x648`.
///
/// # Returns
/// `1` - create success.
///
/// # Side effects
/// Writes the derived parameter block, both ranges, the scale triple and the two
/// tilt halfwords; commits the interface state.
///
/// # Safety
/// The interface at `+0x394` must expose a valid `+0x18` slot and the two range
/// blocks must be constructible.
///
/// # Confidence
/// high - every operand, both `s16` tables and all nine floats were read from
/// the image; the unclamped table indices are the shipped over-read.
pub unsafe fn ship_cannon_start_sloped_pedestal(actor: usize) -> u32 {
    let flags = FBase::at(actor).params();
    let variant = flags & 0xF;
    let mode = (flags >> 4) & 0xF;
    let selector = (flags >> 8) & 0xF;
    let nibble3 = (flags >> 12) & 0xF;
    let count = (((flags >> 16) & 0xF) + 1) * 30;

    // observed: 0x807CD7EC is 1.0f and is reused for all seven stores.
    let one = platform::read_f32(crate::platform::rel(0x807C_D7EC));
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_600(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_630(variant);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_634(mode);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_638(selector);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_640((nibble3) as i32);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_648(count);
    crate::game::layouts::DActor::at(actor as usize).set_facing(variant as u8);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_604(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_608(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_620(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_624(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_628(one);
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_62c(one);

    // observed: 0x807CD7E8 is `s16[2] = {0x8000, 0x0000}` indexed by mode.
    let facing = crate::game::layouts::RecShipCannonStartSlopedPedestalBlock::at(crate::platform::rel(0x807C_D7E8)).unk_0(mode as usize);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((facing) as i16);
    if mode == 1 {
        let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807C_D7F0));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);
    }

    // observed: 0x807CD7E0 is `s16[4] = {0x2000, 0xE000, 0xE000, 0x2000}`.
    let tilt = platform::read_u16(crate::platform::rel(0x807C_D7E0) + (mode * 2 + variant) as usize * 2) as i16;
    crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_644(tilt as u16);

    // First range: three instances of `(-8, 6, 8, -10)`; the four quad floats
    // are followed by the three trailing words `0x8007FB10` forwards verbatim.
    let mut quad_first = crate::platform::GuestLocal::at_frame(0x30, [
        platform::read_f32(crate::platform::rel(0x807C_D7F4)),
        platform::read_f32(crate::platform::rel(0x807C_D7F8)),
        platform::read_f32(crate::platform::rel(0x807C_D7FC)),
        platform::read_f32(crate::platform::rel(0x807C_D800)),
        0.0f32,
        0.0f32,
        0.0f32,
    ]);
    let mut scale = crate::platform::GuestLocal::at_frame(8, [one, one, one]);
    abi_call6!(
        0x8007_FB10,
        actor + DaShipCannon::OFFSET_UNK_438,
        actor,
        quad_first.as_mut_ptr() as u32,
        3,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        scale.as_mut_ptr() as u32
    );
    abi_call1!(0x8007_F900, actor + DaShipCannon::OFFSET_UNK_438);

    // Second range: one instance of `(-8, 14, 8, -1)`.
    let mut quad_second = crate::platform::GuestLocal::at_frame(0x14, [
        platform::read_f32(crate::platform::rel(0x807C_D7F4)),
        platform::read_f32(crate::platform::rel(0x807C_D804)),
        platform::read_f32(crate::platform::rel(0x807C_D7FC)),
        platform::read_f32(crate::platform::rel(0x807C_D808)),
        0.0f32,
        0.0f32,
        0.0f32,
    ]);
    abi_call6!(
        0x8007_FB10,
        actor + DaShipCannon::OFFSET_UNK_51C,
        actor,
        quad_second.as_mut_ptr() as u32,
        1,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        scale.as_mut_ptr() as u32
    );

    let tilt = crate::game::layouts::DaShipCannon::at(actor).unk_644() as i16;
    let zero = platform::read_f32(crate::platform::rel(0x807C_D80C));
    if mode == 1 {
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(zero);
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_D800)));
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(zero);
        // observed: `addis r3,r3,0x1` / `addi r3,r3,-0x8000` then `neg`, i.e.
        // the 16-bit `0x8000 - tilt` wrap.
        let negated = 0x8000u16.wrapping_sub(tilt as u16);
        crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_646(negated);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(zero);
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_D810)));
        crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(zero);
        crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_646((tilt as u16).wrapping_neg());
    }
    abi_call2!(0x8007_FD80, actor + DaShipCannon::OFFSET_UNK_51C, actor + DaShipCannon::OFFSET_UNK_646);
    abi_call1!(0x8007_F900, actor + DaShipCannon::OFFSET_UNK_51C);

    crate::platform::in_frame(crate::platform::rel(0x8073_3A40u32), || ship_cannon_load_model(actor));

    if selector == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0E20));
    } else {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0E60));
        crate::game::layouts::DaShipCannon::at(actor as usize).set_unk_63c((0) as i32);
    }
    1
}

/// Spawns the actor's effect through the `0x8031D39C` table.
///
/// # Original
/// - Ghidra: `FUN_807337d0` at `0x807337D0` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807337d0_FUN_807337d0.c`
///
/// # Arguments
/// * `this` - actor with position `+0xAC..+0xB4`, angles `+0x100..+0x104`
///   and the `+0x7C`/`+0x3F8` transform chains.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the local transform, composes it with the `(0, 8, 0)` offset and
/// stores the translation column at `+0x60C..+0x614`.
///
/// # Safety
/// Both transform chains and the `0x80064AF0` rotation helper must be valid.
///
/// # Confidence
/// high - the position/angle copies, the three `0x8016E*` angle writes, the
/// `0x80168180(..., 3, ...)` build and the `0x64`/`0x74`/`0x84` column reads
/// are literal.
pub unsafe fn ship_cannon_spawn_effect(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(1) as *const u16) as u32);
    abi_call2!(0x8016_ECB0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(0) as *const u16) as u32);
    abi_call2!(0x8016_EEF0, (this + DBaseActor::OFFSET_MATRIX) as u32, (angles.as_ptr().add(2) as *const u16) as u32);
    abi_call2!(0x8016_A170, (this + DaShipCannon::OFFSET_UNK_3F8) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    abi_call2!(0x8016_A150, (this + DaShipCannon::OFFSET_UNK_3F8) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    abi_call2!(0x8016_A1A0, (this + DaShipCannon::OFFSET_UNK_3F8) as u32, 0);

    let mut composed = crate::platform::GuestLocal::new( [0f32; 12]);
    abi_call3!(
        0x8016_8180,
        (this + DaShipCannon::OFFSET_UNK_3F8) as u32,
        3,
        composed.as_mut_ptr() as u32
    );
    let mut offset = crate::platform::GuestLocal::new( [0f32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, 8.0, 0.0, offset.as_mut_ptr() as u32);
    abi_call3!(
        0x801C_0540,
        composed.as_mut_ptr() as u32,
        offset.as_ptr() as u32,
        composed.as_mut_ptr() as u32
    );
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_60c(composed[3]);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_610(composed[7]);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_614(composed[11]);
}

/// Spawns the `Wm_en_burst_ss` effect for one entry of the three-column burst
/// table.
///
/// `index = 2 * +0x634 + u8(+0x348)` selects the same row in three parallel
/// float/int tables rooted at `0x807C_D7C8`: the X/Y offsets at `0x807C_D820`
/// and `0x807C_D830` (the Y one biased by `8.0` at `0x807C_D7FC`), the parameter
/// word at `0x807C_D858` and the constant Z of `0.0` (`0x807C_D80C`). The
/// parameter word is shifted into kind bits `4..27` next to the `0x30000000`
/// group and the `+0x640 == 2` flag at bit `6`, and handed to `0x80064610`
/// (effect id `0x85`). The same point then feeds sound `0x2A2` and the
/// `0x8016C890` layout effect, and finally the tail reset `0x80733EC0` runs.
///
/// # Original
/// - Ghidra: `FUN_80733c30` at `0x80733C30` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733c30_FUN_80733c30.c`
///
/// # Arguments
/// * `this` - the burst actor; position `+0xAC..+0xB4`, table selector
///   `+0x634`, column byte `+0x348`, mode `+0x640`, effect origin `+0x60C` and
///   `+0x610`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one `0x85` effect, one `0x2A2` sound, one `Wm_en_burst_ss` layout
/// effect and runs the state reset.
///
/// # Safety
/// `this` must be live; `0x807C_D820`/`0x807C_D830`/`0x807C_D858` must be
/// indexed within their tables and the effect/sound managers initialised.
///
/// # Confidence
/// high - the three table bases, the `8.0` bias, the `0.0` Z, the mode test, the
/// `0x30000000`/`<<6`/`<<4` packing and the `Wm_en_burst_ss` string at
/// `0x8080_D618` are all read from the ELF.
pub unsafe fn ship_cannon_spawn_burst_entry(this: usize) {
    let index = crate::game::layouts::DaShipCannon::at(this as usize).unk_634()
        .wrapping_mul(2)
        .wrapping_add(crate::game::layouts::DActor::at(this as usize).facing() as u32) as usize;

    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [0f32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::RecShipCannonSpawnBurstEntryBlock::at(crate::platform::rel(0x807C_D820)).unk_0(index);
    position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y()
        + (crate::game::layouts::RecShipCannonSpawnBurstEntryBlock::at(crate::platform::rel(0x807C_D830)).unk_0(index) - platform::read_f32(crate::platform::rel(0x807C_D7FC)));
    position[2] = platform::read_f32(crate::platform::rel(0x807C_D80C));

    let variant = ((crate::game::layouts::DaShipCannon::at(this as usize).unk_640() as u32) == 2) as u32;
    let parameter = crate::game::layouts::RecShipCannonSpawnBurstEntryBlock::at(crate::platform::rel(0x807C_D858)).unk_0_u32(index);
    abi_call5!(
        0x8006_4610,
        0x85,
        0x3000_0000u32 | (variant << 6) | ((parameter << 4) & 0xFFFF_FFF0),
        position.as_ptr() as u32,
        0,
        0
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        sample.as_mut_ptr() as u32,
        position.as_ptr() as u32
    );
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A2,
        sample.as_ptr() as u32,
        0
    );

    let mut effect = crate::platform::GuestLocal::new( [0f32; 3]);
    effect[0] = crate::game::layouts::DaShipCannon::at(this as usize).unk_60c();
    effect[1] = crate::game::layouts::DaShipCannon::at(this as usize).unk_610();
    effect[2] = platform::read_f32(crate::platform::rel(0x807C_D850));
    abi_call5!(0x8016_C890, crate::platform::rel(0x8080_D618u32), 0, effect.as_ptr() as u32, 0, 0);

    abi_call1!(crate::platform::rel(0x8073_3EC0), this);
}

/// Runs the three-phase highlight fade of one animated object.
///
/// State `1` steps the two scalars `+0x61C` (towards `1.5`, step `0.08`) and
/// `+0x618` (towards `0.75`, step `0.04`) through [`ship_cannon_step_float_bounce`]; when both
/// arrived the phase byte `+0x65C` is toggled and, if it became `0`, state `2`
/// is armed. State `2` either snaps both scalars to `1.15`/`1.075` and sets the
/// phase byte, or (phase byte already set) steps them back to `1.0`/`1.0`,
/// toggles the byte and advances the counter `+0x650`; above `6` it clears
/// state `+0x64C` and restores both output floats `+0x600`/`+0x604` to `1.0`.
/// Every other path publishes the fade into the four-slot ring at `+0x620`.
///
/// # Original
/// - Ghidra: `FUN_80733f70` at `0x8073_3F70` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733f70_FUN_80733f70.c`
///
/// # Arguments
/// * `this` - object with the fade state at `+0x64C`, the phase byte at
///   `+0x65C`, the ring cursor `+0x65D` and the ring `+0x620..+0x62C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x64C`, `+0x650`, `+0x654`, `+0x658`, `+0x65C`, `+0x65D`,
/// `+0x600`, `+0x604`, `+0x618`, `+0x61C` and one ring slot; calls
/// [`ship_cannon_step_float_bounce`] up to twice per state-`1` tick.
///
/// # Safety
/// `this` must be a live object of this family.
///
/// # Confidence
/// high - the state machine, both step pairs (`1.5`/`0.08` at
/// `0x807C_D868`/`0x807C_D86C`, `0.75`/`0.04` at
/// `0x807C_D870`/`0x807C_D874`, `1.15`/`1.075` at
/// `0x807C_D878`/`0x807C_D87C`, `1.0` at `0x807C_D7EC`) and the ring index
/// arithmetic were read out of the REL and the raw words.
pub unsafe fn ship_cannon_run_highlight_fade(this: usize) {
    let state = crate::game::layouts::DaShipCannon::at(this as usize).unk_64c() as i32;

    if state == 1 {
        let mut arrived = 0u32;
        if crate::game::layouts::DaShipCannon::at(this as usize).unk_658() == 0 {
            if call_f32x2_u32x2(
                crate::platform::rel(0x8073_3F10),
                platform::read_f32(crate::platform::rel(0x807C_D868)),
                platform::read_f32(crate::platform::rel(0x807C_D86C)),
                this as u32,
                (this + DaShipCannon::OFFSET_UNK_61C) as u32,
            ) != 0
            {
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_658(1);
                arrived = 1;
            }
        } else {
            arrived = 1;
        }

        if crate::game::layouts::DaShipCannon::at(this as usize).unk_654() == 0 {
            if call_f32x2_u32x2(
                crate::platform::rel(0x8073_3F10),
                platform::read_f32(crate::platform::rel(0x807C_D870)),
                platform::read_f32(crate::platform::rel(0x807C_D874)),
                this as u32,
                (this + DaShipCannon::OFFSET_UNK_618) as u32,
            ) != 0
            {
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_654(1);
                arrived += 1;
            }
        } else {
            arrived += 1;
        }

        if arrived == 2 {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_654(0);
            let phase = crate::game::layouts::DaShipCannon::at(this as usize).unk_65c() ^ 1;
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_658(0);
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65c(phase);
            if phase == 0 {
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_64c(2);
            }
        }
    } else if state == 2 {
        if crate::game::layouts::DaShipCannon::at(this as usize).unk_65c() == 0 {
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_61c(platform::read_f32(crate::platform::rel(0x807C_D878)));
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_618(platform::read_f32(crate::platform::rel(0x807C_D87C)));
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65c(1);
        } else {
            let step = (crate::game::layouts::DaShipCannon::at(this as usize).unk_650() as i32).wrapping_add(1);
            let full = platform::read_f32(crate::platform::rel(0x807C_D7EC));
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_61c(full);
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_618(full);
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65c(crate::game::layouts::DaShipCannon::at(this as usize).unk_65c() ^ 1);
            crate::game::layouts::DaShipCannon::at(this as usize).set_unk_650((step) as u32);
            if step > 6 {
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_64c(0);
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_600(full);
                crate::game::layouts::DaShipCannon::at(this as usize).set_unk_604(full);
                return;
            }
        }
    } else if state == 0 {
        return;
    }

    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_600(crate::game::layouts::DaShipCannon::at(this as usize).unk_618());
    let cursor = crate::game::layouts::DaShipCannon::at(this as usize).unk_65d() as usize;
    crate::game::layouts::RecShipCannonRunHighlightFadeThis::at(this as usize).set_unk_620(cursor,
        crate::game::layouts::DaShipCannon::at(this as usize).unk_61c(),
    );
    // observed: the `rlwinm r3,r3,2,28,29` on `cursor - 2` keeps bits 2..3 of
    // the difference, i.e. `((cursor - 2) & 3) * 4`, the slot two behind.
    let behind = ((cursor + 2) & 3) * 4;
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_604(platform::read_f32(this + DaShipCannon::OFFSET_UNK_620 + behind));
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65d(((cursor + 1) & 3) as u8);
}

/// Clears the POW block's launch state and re-arms its timers.
///
/// Stores the word `1` at `+0x64C`, zeroes the two flag bytes `+0x65C`/`+0x65D`
/// and the words `+0x650`/`+0x654`/`+0x658`, and fills the six float slots
/// `+0x618..+0x62C` with `DAT_807CD7EC`, which this REL reads as `1.0f`.
///
/// # Original
/// - Ghidra: `FUN_80733ec0` at `0x80733EC0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80733ec0_FUN_80733ec0.c`
///
/// # Arguments
/// * `this` - the actor being re-armed; called as `abi_call1!(0x8073_3EC0, this)`
///   from [`ship_cannon_spawn_burst_entry`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eleven fields (two bytes, three words, six floats).
///
/// # Safety
/// `this` must be live and writable through `+0x65D`.
///
/// # Confidence
/// high - the `lfs f0,0xFFFFD7EC(r4)` with `0x807CD7EC = 1.0f`, the `li r4,1`
/// store and the five `stw`/two `stb` zero stores are all literal; the ppc
/// printer renders the `stfs` FRS field as `r0`, but `d0030618` encodes `f0`.
pub unsafe fn ship_cannon_clear_pow_launch_state(this: usize) {
    let one = platform::read_f32(crate::platform::rel(0x807C_D7EC));
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_64c(1);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65d(0);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_650(0);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_65c(0);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_618(one);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_61c(one);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_654(0);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_658(0);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_620(one);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_624(one);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_628(one);
    crate::game::layouts::DaShipCannon::at(this as usize).set_unk_62c(one);
}

/// Steps a float toward a bound, flipping direction with the `+0x65C` flag.
///
/// With `+0x65C == 0` the value at `*value` advances by `step` and is clamped
/// down to `limit` when it reaches or passes it. With `+0x65C != 0` the value
/// retreats by `step` and is clamped up to `1.0` when it drops to or below it
/// (`DAT_807CD7EC`). The clamped value is written back and a "clamped this
/// frame" flag is returned.
///
/// # Original
/// - Ghidra: `FUN_80733f10` at `0x80733F10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80733f10_FUN_80733f10.c`
///
/// # Arguments
/// * `this` - the actor; only the flag byte `+0x65C` is read.
/// * `value` - address of the float cursor updated in place.
/// * `limit` - upper bound used while advancing (Ghidra types it `double`;
///   `fcmpo` on singles makes it `f32`).
/// * `step` - per-call increment/decrement (single precision).
///
/// # Returns
/// `1` when the value was clamped this call, `0` otherwise.
///
/// # Side effects
/// Stores the updated cursor back through `value`.
///
/// # Safety
/// `value` must be a valid writable `f32`; `this` must be readable at `+0x65C`.
///
/// # Confidence
/// high - `fadds f3,f3,f2` / `fsubs f3,f3,f2`, the two `fcmpo`+`cror` pairs
/// (Ghidra's `<=` folds), `fmr` clamps, `li r3,1` and the final `stfs` are all
/// explicit. The limit constant `0x807CD7EC` reads as `1.0f` in this REL.
pub unsafe fn ship_cannon_step_float_bounce(this: usize, value: usize, limit: f32, step: f32) -> u32 {
    let mut cursor = platform::read_f32(value);
    let mut clamped = 0;
    if crate::game::layouts::DaShipCannon::at(this as usize).unk_65c() == 0 {
        cursor += step;
        if cursor >= limit {
            cursor = limit;
            clamped = 1;
        }
    } else {
        let floor = platform::read_f32(crate::platform::rel(0x807C_D7EC));
        cursor -= step;
        if cursor <= floor {
            cursor = floor;
            clamped = 1;
        }
    }
    platform::write_f32(value, cursor);
    clamped
}

/// Tests whether the object lies inside the camera's planar window.
///
/// Reads the current scene pointer from `0x80429E00` and checks the object's
/// `+0xAC` against the scene's `+0x38`/`+0x40` span widened by the `16.0`
/// margin at `0x807CD7F0`, and its `+0xB0` against the scene's `+0x3C`/`+0x44`
/// span.
///
/// # Original
/// - Ghidra: `FUN_80733d90` at `0x80733D90` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80733d90_FUN_80733d90.c`
///
/// # Arguments
/// * `this` - object whose position is `+0xAC` (x) and `+0xB0` (y).
///
/// # Returns
/// `1` when all four window tests hold, otherwise `0`.
///
/// # Side effects
/// None; reads the scene object and the `16.0` margin.
///
/// # Safety
/// The scene pointer at `0x80429E00` must resolve to a readable object and
/// `this` must be live.
///
/// # Confidence
/// high - the pointer load, the four `fcmpo`/`cror` pairs and the `16.0`
/// constant at `0x807CD7F0` are all read from the raw words; the final
/// `-1 >> 31` fold is just the `0`/`1` result.
pub unsafe fn ship_cannon_in_camera_window(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let margin = platform::read_f32(crate::platform::rel(0x807C_D7F0));

    let scene_x = DBg::at(scene as usize).unk_38();
    let scene_y = DBg::at(scene as usize).unk_3c();
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();

    let in_window = scene_x + margin <= margin + x
        && x - margin <= (scene_x + DBg::at(scene as usize).unk_40()) - margin
        && y <= scene_y
        && scene_y - DBg::at(scene as usize).unk_44() <= y;
    in_window as u32
}

/// Spawns the `Wm_en_burst_ss` muzzle burst and re-arms the cannon.
///
/// # Original
/// - Ghidra: `FUN_80733b00` at `0x8073_3B00` (292 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80733b00_FUN_80733b00.c`
///
/// # Arguments
/// * `this` - live fire-cannon actor; table index `+0x634`/`+0x348`, spawn
///   word `+4`, position `+0xAC..+0xB4`, sound position `+0x60C`/`+0x610`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a position offset by `12.0`/`20.0`/`0.0` from the
/// `0x807C_D820`/`0x807C_D830`/`0x807C_D80C` tables (index
/// `2*+0x634 + u8(+0x348)`), creates effect `0x15B` with the `0x807C_D840`
/// record shifted into bits 4+, queues sound `0x2A2`, then spawns
/// `Wm_en_burst_ss` at `(+0x60C, +0x610, 0x807C_D850)` and calls
/// [`ship_cannon_clear_pow_launch_state`].
///
/// # Safety
/// `this` must be live; `0x8042_9D60` must hold the sound manager and the
/// index must stay inside the three tables.
///
/// # Confidence
/// high - `0x807C_D820 = 12.0`, `0x807C_D830 = 20.0`, `0x807C_D80C = 0.0`,
/// `0x807C_D850 = 5500.0`, the `<<4 | (word & 0x300000)` composite, the
/// `0x15B`/`0x2A2` ids and the `Wm_en_burst_ss` string are all read from the
/// ELF; the `stfs` register field is printed as `r0`/`r1` by the raw printer
/// but the encodings are `f0`.
pub unsafe fn ship_cannon_spawn_muzzle_burst(this: usize) {
    let index = ((crate::game::layouts::DaShipCannon::at(this as usize).unk_634() << 1) & 0xFFFF_FFFE) as usize
        + crate::game::layouts::DActor::at(this as usize).facing() as usize;

    let position = crate::platform::GuestLocal::at_frame(0x1C, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::RecShipCannonSpawnMuzzleBurstBlock::at(crate::platform::rel(0x807C_D820)).unk_0(index),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::RecShipCannonSpawnMuzzleBurstBlock::at(crate::platform::rel(0x807C_D830)).unk_0(index),
        platform::read_f32(crate::platform::rel(0x807C_D80C)),
    ]);

    let resource = (crate::game::layouts::RecShipCannonSpawnMuzzleBurstBlock::at(crate::platform::rel(0x807C_D840)).unk_0_u32(index) << 4)
        | (FBase::at(this).params() & 0x30_0000);
    abi_call5!(
        0x8006_4610,
        0x15B,
        resource,
        position.as_ptr() as u32,
        0,
        0
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, position.as_ptr() as u32);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A2,
        sample.as_ptr() as u32,
        0
    );

    let effect = crate::platform::GuestLocal::new( [
        crate::game::layouts::DaShipCannon::at(this as usize).unk_60c(),
        crate::game::layouts::DaShipCannon::at(this as usize).unk_610(),
        platform::read_f32(crate::platform::rel(0x807C_D850)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8080_D618u32),
        0,
        effect.as_ptr() as u32,
        0,
        0
    );

    ship_cannon_clear_pow_launch_state(this);
}

/// Rewrites the `houdai_slope_gun` joints from the controller's angle.
///
/// Resolves `param_4` through `0x8023B300` and compares the resulting name
/// against `houdai_slope_gun` and `houdai_slope_gun_mouth`. For the first it
/// reads the signed `+0x644` halfword of `this[+4]`, converts it with
/// `(angle * -90) / 0x4000`, stores the value as the third component of the
/// joint rotation fetched by `0x80241710`, and writes it back with
/// `0x80241AA0`. For the mouth it broadcasts `this[+4]`'s `+0x600`/`+0x604`
/// into a `(x, y, 1.0)` triple and writes it with `0x80241A00`.
///
/// # Original
/// - Ghidra: `FUN_80733900` at `0x8073_3900` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80733900_FUN_80733900.c`
/// - Raw words: `lha r0,0x644(r3)` then `7c0000d0` (`neg`), `mulli ...,90`,
///   `srawi ...,14`, `7c000194` (`addze`) - together a truncating
///   `(angle * -90) / 0x4000`; `lfd r1,0x807CD818` is the `2^52` magic;
///   `stfs f31,0x1C(r1)` lands on the third float of the 12-byte buffer at
///   `r1+0x14`, so `0x80241710`/`0x80241AA0` exchange a three-float rotation;
///   the two name literals are `0x8080D5C4` and `0x8080D5D8`; `lfs 0x807CD7EC`
///   (`1.0`) is the broadcast z.
///
/// # Arguments
/// * `this` - owner; `+4` is the actor with `+0x644`, `+0x600`, `+0x604`.
/// * `_param_2` - never read by the body.
/// * `joint` - the joint-transform object.
/// * `resource` - handle resolved through `0x8023B300`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one joint rotation or translation.
///
/// # Safety
/// The resolved node name must be readable and `joint` live.
///
/// # Confidence
/// high - both literals, the truncating conversion (the `addze` after `srawi`
/// is the compiler's sign fix-up), the third-component store and the `1.0`
/// broadcast are literal. The 12-byte rotation size is recovered from the `stfs`
/// at `r1+0x1C`; Ghidra printed an 8-byte array.
pub unsafe fn ship_cannon_rewrite_gun_joints(this: usize, _param_2: u32, joint: usize, resource: u32) {
    let f_base = FBase::at(this);
    let entry = abi_call2!(0x8023_B300, resource, _param_2) as usize;
    let name_offset = crate::game::layouts::RecShipCannonRewriteGunJointsEntry::at(entry as usize).name_offset();
    let name = if name_offset == 0 {
        0
    } else {
        entry + name_offset as usize
    };

    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D5C4u32)) == 0 {
        let raw =
            crate::game::layouts::RecShipCannonRewriteGunJointsParams::at(f_base.params() as usize).unk_644() as i16 as i32;
        let degrees = raw.wrapping_mul(-0x5A) / 0x4000;

        let mut rotation = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8024_1710, joint, rotation.as_mut_ptr());
        rotation[2] = degrees as f32;
        abi_call2!(0x8024_1AA0, joint, rotation.as_ptr());
        return;
    }

    let name_offset = crate::game::layouts::RecShipCannonRewriteGunJointsEntry::at(entry as usize).name_offset();
    let name = if name_offset == 0 {
        0
    } else {
        entry + name_offset as usize
    };
    if abi_call2!(0x802E_1AB4, name, crate::platform::rel(0x8080_D5D8u32)) == 0 {
        let actor = f_base.params() as usize;
        let translation = crate::platform::GuestLocal::new( [
            DaShipCannon::at(actor as usize).unk_600(),
            DaShipCannon::at(actor as usize).unk_604(),
            platform::read_f32(crate::platform::rel(0x807C_D7EC)), // observed: 1.0
        ]);
        abi_call2!(0x8024_1A00, joint, translation.as_ptr());
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807348f0` at `0x807348F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807348f0_FUN_807348f0.c`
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
/// - Ghidra: `FUN_807348f0` at `0x807348F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807348f0_FUN_807348f0.c`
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
pub unsafe fn call_interface_slot_18_807348f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80734920` at `0x80734920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734920_FUN_80734920.c`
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
/// - Ghidra: `FUN_80734920` at `0x80734920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734920_FUN_80734920.c`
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
pub unsafe fn call_interface_slot_24_80734920(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
