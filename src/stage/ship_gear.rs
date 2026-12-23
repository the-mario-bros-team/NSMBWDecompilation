//! `daShipGear_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DaShipGear};
use crate::game::bases::*;


/// Loads `g3d/obj_Hgear.brres` and the pane selected by the variant word.
///
/// # Original
/// `FUN_80734D70`, `0x80734d70`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80734d70_FUN_80734d70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - gear object from [`da_ship_gear_c_class_init`]; accessor `+0x3D0`,
///   resource `+0x3EC`, model `+0x3F0`, variant `+0x514`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, selects an `obj_Hgear_S` pane from the pointer table at
/// `0x8080D8C8` using the signed word at `+0x514`, binds it at priority
/// `0x20`, then closes the accessor.
///
/// # Safety
/// `actor` must be live, `+0x514` must index an existing table entry, and
/// the NW4R resource manager must be initialised.
///
/// # Confidence
/// high - the table base and index field are explicit.
pub unsafe fn ship_gear_load_model(actor: usize) {
    let ship_gear = DaShipGear::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaShipGear::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_D8E8u32),
        crate::platform::rel(0x8080_D8D4u32)
    );
    ship_gear.set_unk_3ec(resource);

    let variant = ship_gear.unk_514() as usize;
    let pane = crate::game::layouts::RecShipGearLoadModelBlock::at(crate::platform::rel(0x8080_D8C8)).unk_0(variant);
    let model = abi_call2!(0x8023_9E30, actor + DaShipGear::OFFSET_UNK_3EC, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaShipGear::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaShipGear::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaShipGear::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaShipGear::OFFSET_UNK_3D0);
}

/// Advances the four-channel audio state of a rotating actor.
///
/// # Original
/// - Ghidra: `FUN_80734e30` at `0x80734E30` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734e30_FUN_80734e30.c`
/// - Raw words re-read at `work/rels/elf/d_basesNP.elf`: the head `bl` target
///   is `0x802DCD74` (`_savegpr`) and the tail `bl` is `0x802DCDC0`
///   (`_restgpr`); neither is emitted. Loop bound is `cmpi cr0,28,r28,4` +
///   `bc 12,0` (four slots).
///
/// # Arguments
/// * `this` - live actor; pending flags `+0x534..+0x537`, latched flags
///   `+0x538..+0x53B`, angle `+0x51C`, gain `+0x520`, output `+0x524..+0x530`,
///   ready word `+0x518`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x518` and the four output floats, then for each slot whose latched
/// flag is `1` and whose pending flag is `0` fades `160.0 * [+0x520]` through the
/// sine of the GQR3 sample at `+0x51C`, negates it when `+0x348` is zero and
/// stores `0.5 *` that value; finally shifts `+0x534..+0x537` into
/// `+0x538..+0x53B` and clears the pending bytes.
///
/// # Safety
/// `this` must be writable over `+0x348..+0x53B`.
///
/// # Confidence
/// high - the salt constants are literal (`0x807CD8CC`=160.0, `0x807CD8D0`=0.0,
/// `0x807CD8E0`=0.00390625, `0x807CD8E4`=0.5); the sample is `lha 0x51C` ->
/// `sth` -> `psq_l ...,1,3` with GQR3 = 0x00050005, i.e. the stored halfword
/// reinterpreted as an unsigned 16-bit sample.
pub unsafe fn da_ship_gear_execute_ride(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_D8D0));
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_518(0);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_524(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_528(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_52c(zero);
    crate::game::layouts::DaShipGear::at(this as usize).set_unk_530(zero);

    let gain = platform::read_f32(crate::platform::rel(0x807C_D8CC));
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_D8E0));
    let half = platform::read_f32(crate::platform::rel(0x807C_D8E4));

    for slot in 0..4usize {
        if crate::game::layouts::RecDaShipGearExecuteRideThis::at(this as usize).unk_538(slot) == 1
            && crate::game::layouts::RecDaShipGearExecuteRideThis::at(this as usize).unk_534(slot) == 0
        {
            // observed: `lha 0x51C` -> `sth` -> `psq_l f0,0x0(r30),1,3`.
            let sample = crate::game::layouts::DaShipGear::at(this as usize).unk_51c() as f32;
            let sine = f32_of_f32(0x8023_7BD0, inverse256 * sample);
            let mut value = (gain * crate::game::layouts::DaShipGear::at(this as usize).unk_520()) * sine;
            if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                value = -value;
            }
            crate::game::layouts::RecDaShipGearExecuteRideThis::at(this as usize).set_unk_524(slot, half * value);
            crate::game::layouts::DaShipGear::at(this as usize).set_unk_518(1);
        }
    }

    // observed: all four bytes are read before the writes, then shifted up and
    // the pending bytes are cleared.
    let pending = [
        crate::game::layouts::DaShipGear::at(this as usize).unk_534(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_535(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_536(),
        crate::game::layouts::DaShipGear::at(this as usize).unk_537(),
    ];
    for slot in 0..4usize {
        crate::game::layouts::RecDaShipGearExecuteRideThis::at(this as usize).set_unk_538(slot, pending[slot]);
        crate::game::layouts::RecDaShipGearExecuteRideThis::at(this as usize).set_unk_534(slot, 0);
    }
}

/// Marks the slot of a `kind` 1/2 child in the caller's `+0x534` byte array.
///
/// Reads the child kind at `actor+0x38C`. Only kinds `1` and `2` are handled:
/// the child's `+0x6C` virtual (vtable at `actor+0x60`) returns a pointer to a
/// slot byte, and that byte (sign-extended, as `extsb r0,r0` requires) indexes
/// the `+0x534` table, whose entry is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80734d00` at `0x8073_4D00` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734d00_FUN_80734d00.c`
///
/// # Arguments
/// * `this` - object owning the `+0x534` slot table.
/// * `actor` - child object; kind byte `+0x38C`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this[+0x534 + (s8)slot] = 1`.
///
/// # Safety
/// `actor` must be live; its `+0x60` vtable slot `+0x6C` must return a readable
/// byte pointer, and `this` must have room for the indexed byte.
///
/// # Confidence
/// high - the kind test, the `lwz r12,0x60` / slot `0x6C` dispatch and the
/// `lbz`+`extsb` sign extension are all explicit; the `+0x6C` slot is modelled
/// with [`actor_method0`], which reads the vtable at `obj+0x60`.
pub unsafe fn da_ship_gear_set_ride_on(this: usize, actor: usize) {
    let kind = DActor::at(actor).kind();
    if kind == 1 || kind == 2 {
        let slot_ptr = actor_method0(actor, 0x6C) as usize;
        // observed: `lbz r0,0(r3)` + `extsb r0,r0`, then `add r3,r31,r0`.
        let index = platform::read_u8(slot_ptr) as i8 as isize;
        platform::write_u8((this as isize + 0x534 + index) as usize, 1);
    }
}


// ---------------------------------------------------------------------------
// `daShipGear_c` actor (0x80735030..0x807352C0)
// ---------------------------------------------------------------------------

/// Registers the single `daShipGear_c` state descriptor.
///
/// The descriptor uses vtable `0x8080DA18`, the nine-word block at
/// `0x8080D9D8`, callback [`da_ship_gear_state_destruct`], and the node at `0x80830F10`.
///
/// # Original
/// `FUN_80735030`, `0x80735030`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/80735030_FUN_80735030.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one 0x30-byte descriptor and one registry node.
///
/// # Safety
/// The REL state data and the BSS descriptor must be readable/writable; run
/// once during boot.
///
/// # Confidence
/// high - the `StateID_Move` string and every descriptor field are explicit.
pub unsafe fn da_ship_gear_register_states() {
    // observed: StateID_Move.
    register_state_desc(
        crate::platform::rel(0x8083_0F20),
        crate::platform::rel(0x8080_D9FC),
        crate::platform::rel(0x8080_DA18),
        crate::platform::rel(0x8080_D9D8),
        crate::platform::rel(0x8073_5140),
        crate::platform::rel(0x8083_0F10),
    );
}

/// Destroys the registered `daShipGear_c` state descriptor.
///
/// # Original
/// `FUN_80735140`, `0x80735140`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80735140_FUN_80735140.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or null.
/// * `free` - positive when the caller owns the descriptor storage.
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
/// high - standard registered-destructor shape.
pub unsafe fn da_ship_gear_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs the unnamed `0x540`-byte `obj_Hgear` actor.
///
/// # Original
/// `FUN_80734950`, `0x80734950`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80734950_FUN_80734950.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x540` bytes, runs the shared base constructor, installs vtable
/// `0x8080D8F8`, builds the accessor `+0x3D0`, the zeroed resource `+0x3EC`,
/// the model holder `+0x3F0` and the motion block `+0x430`.
///
/// # Safety
/// The heap and the shared base constructor `0x80066FC0` must be ready.
///
/// # Confidence
/// high - every store is explicit; `// inferred:` the `obj_Hgear` pairing
/// comes from [`ship_gear_load_model`].
pub unsafe fn da_ship_gear_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x540) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaShipGear::OFFSET_VPTR, crate::platform::rel(0x8080_D8F8));
        abi_call1!(0x8006_9020, actor + DaShipGear::OFFSET_UNK_3D0);
        DaShipGear::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaShipGear::OFFSET_UNK_3F0);
        abi_call1!(0x8007_F7A0, actor + DaShipGear::OFFSET_UNK_430);
    }
    actor
}

/// Runs one frame of the rotating audio emitter and returns `1`.
///
/// Order of operations: virtual `+0x10` of the `+0x394` interface, then
/// [`da_ship_gear_execute_ride`] (which clears `+0x518` and the four `+0x524` outputs),
/// then the facing `+0x104` is advanced by the signed rate `+0x51C`
/// (`+` when the variant byte `+0x348` is zero, `-` otherwise), then
/// `0x8007FDA0(this + 0x430)` refreshes the collision/animation block.
/// Finally, when the ready word `+0x518` is non-zero, each of the four output
/// floats `+0x524 + i*4` that is not `0.0` is handed to player `i` through
/// `0x8005F900(i)` and `0x80057820(value, i)`.
///
/// # Original
/// - Ghidra: `FUN_80734b00` at `0x8073_4B00` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80734b00_FUN_80734b00.c`
///
/// # Arguments
/// * `this` - actor; interface `+0x394`, variant byte `+0x348`, facing
///   `+0x104`, rate `+0x51C`, ready word `+0x518`, outputs `+0x524..+0x530`,
///   transform block `+0x430`.
///
/// # Returns
/// `1` (the C's `undefined4` return is `li r3,1`).
///
/// # Side effects
/// One interface virtual call, [`da_ship_gear_execute_ride`], one `0x8007FDA0` call, and up
/// to four pairs of player calls.
///
/// # Safety
/// `this` must be live, `+0x394` a valid interface, and the player table behind
/// `0x8005F900` initialised.
///
/// # Confidence
/// high - the two branches differ only by `add`/`subf` on the same `lha` pair,
/// the loop bound is `cmpi cr0,31,r31,4` + `bc 12,0`, the skip test is
/// `fcmpu` against `0.0` from `0x807CD8D0`, and the `r30 += 4` pointer advance
/// gives the `+0x524 + i*4` stride.
pub unsafe fn ship_gear_run_audio_emitter(this: usize) -> u32 {
    vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x10);
    crate::platform::in_frame(crate::platform::rel(0x8073_4E30u32), || da_ship_gear_execute_ride(this));

    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32
            + crate::game::layouts::DaShipGear::at(this as usize).unk_51c() as i16 as i32;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
    } else {
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32
            - crate::game::layouts::DaShipGear::at(this as usize).unk_51c() as i16 as i32;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle as u16) as i16);
    }

    abi_call1!(0x8007_FDA0, this + DaShipGear::OFFSET_UNK_430);

    if (crate::game::layouts::DaShipGear::at(this as usize).unk_518() as i32) != 0 {
        let zero = platform::read_f32(crate::platform::rel(0x807C_D8D0));
        for slot in 0..4usize {
            let value = crate::game::layouts::RecShipGearRunAudioEmitterThis::at(this as usize).unk_524(slot);
            if value != zero {
                abi_call1!(0x8005_F900, slot as u32);
                call_f32_u32(0x8005_7820, value, slot as u32);
            }
        }
    }

    1
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80735260` at `0x80735260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80735260_FUN_80735260.c`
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
/// - Ghidra: `FUN_80735260` at `0x80735260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80735260_FUN_80735260.c`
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
pub unsafe fn call_interface_slot_18_80735260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80735290` at `0x80735290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80735290_FUN_80735290.c`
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
/// - Ghidra: `FUN_80735290` at `0x80735290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80735290_FUN_80735290.c`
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
pub unsafe fn call_interface_slot_24_80735290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
