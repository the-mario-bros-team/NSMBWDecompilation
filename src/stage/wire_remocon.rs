//! `daWireRemocon_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaPlBase, DaWireRemocon, FBase, SFStateMgrRef, SWireRemoconSlotS};
use crate::game::bases::*;


/// Advances the `remo_kanaami` rider-seat selector by one frame.
///
/// Polls `0x80756FD0` for the player mask, switches the active rider slot
/// `+0x63D`, and drives the seat offset `+0x620` with a velocity/spring state
/// machine: free fall when empty, a clamped velocity ramp while riding, and a
/// four-step settle table after a limit hit. Sounds `0x2F4` (rolling) and
/// `0x2F5` (limit impact) are submitted through `0x801995A0`/`0x80198C30`.
///
/// # Original
/// - Ghidra: `FUN_80757320` at `0x80757320` (1,032 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757320_FUN_80757320.c`
///
/// # Arguments
/// * `this` - the `0x640`-byte ride actor; limits `+0x618`/`+0x61C`, offset
///   `+0x620`, velocity `+0x624`, published `+0x104`/`+0x62A`, slot `+0x63D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the seat transform fields and submits up to two sounds.
///
/// # Safety
/// `this` must be live and `[0x80429D60]` must hold the sound manager.
///
/// # Confidence
/// medium - the state machine, both clamps, the step table and the sound ids are
/// literal; `0x80757280` and `0x802DE514` stay address-only calls.
pub unsafe fn da_wire_remocon_execute_state_move(this: usize) {
    let wire_remocon = DaWireRemocon::at(this);
    let mut chosen = crate::platform::GuestLocal::new( [0u8; 8]);
    let mask = abi_call2!(crate::platform::rel(0x8075_6FD0), this, chosen.as_mut_ptr()) as u8;

    if mask == 0 {
        // observed: no pad - release the seat when the slot reports no rider.
        let slot = wire_remocon.unk_63d() as i8;
        if abi_call2!(crate::platform::rel(0x8075_7060), this, slot as i32 as u32) != 0 {
            wire_remocon.set_unk_63d(0xFF);
            wire_remocon.set_unk_624(0);
            wire_remocon.set_unk_628(0);
        }
    } else {
        let slot = wire_remocon.unk_63d() as i8;
        // observed: the mask byte is read before the `slot != -1` test, so a
        // slot of -1 reads one byte before 0x807CE9D0.
        let table_entry = crate::platform::rel(0x807C_E9D0usize).wrapping_add(slot as isize as usize);
        let slot_mask = platform::read_u8(table_entry);
        if slot_mask & mask == 0
            && slot != -1
            && abi_call2!(crate::platform::rel(0x8075_7060), this, slot as i32 as u32) != 0
        {
            wire_remocon.set_unk_63d(0xFF);
        }
        if (wire_remocon.unk_63d() as i8) < 0 {
            wire_remocon.set_unk_63d(chosen[0]);
            abi_call1!(crate::platform::rel(0x8075_7140), this);
            wire_remocon.set_unk_63c(0);
        }
        if wire_remocon.unk_63d() as i8 == chosen[0] as i8 {
            wire_remocon.set_unk_630(1);
        }
    }

    let slot = wire_remocon.unk_63d() as i8;
    let mut velocity = wire_remocon.unk_624() as i16;
    let mut offset = wire_remocon.unk_620() as i32;
    let base = wire_remocon.unk_614() as i16;
    let mut quake = false;

    if slot < 0 {
        // observed: no rider - gravity towards zero, then a dead zone of 0x80.
        wire_remocon.set_unk_63c(0);
        if offset != 0 {
            if offset < 0 {
                velocity = velocity.wrapping_add(0x100);
                if velocity > 0x3FF {
                    velocity = 0x400;
                }
            } else {
                velocity = velocity.wrapping_sub(0x100);
                if velocity < -0x3FF {
                    velocity = -0x400;
                }
            }
            offset = offset.wrapping_add(velocity as i32);
            if (offset as u32).wrapping_add(0x80) <= 0x100 {
                offset = 0;
            }
            wire_remocon.set_unk_624(velocity as u16);
            wire_remocon.set_unk_620(offset as u32);
            crate::game::layouts::RecDaWireRemoconExecuteStateMoveThis::at(this as usize).set_angle( base.wrapping_sub(offset as i16) as u16);
        }
    } else if wire_remocon.unk_63c() == 0 {
        // observed: normal scroll - target from the input helper, then a ramp.
        let target = abi_call1!(crate::platform::rel(0x8075_71E0), this) as u16 as i16;
        wire_remocon.set_unk_628(target as u16);
        let mut step = target >> 10;
        if target < 0 && (target as u16 & 0x3FF) != 0 {
            step += 1;
        }
        let previous = velocity;
        velocity = velocity.wrapping_add(step);
        wire_remocon.set_unk_624(velocity as u16);
        // observed 0x80757438..0x8075743C: `extsh r0,r0` (step) sets CR0 and `bc 12,0`
        // takes the -0x180 clamp on `step < 0`, not on `target < 0`.
        if step < 0 {
            if velocity < -0x17F {
                velocity = -0x180;
            }
        } else if velocity > 0x17F {
            velocity = 0x180;
        }
        wire_remocon.set_unk_624(velocity as u16);
        offset = offset.wrapping_add(velocity as i32);
        wire_remocon.set_unk_620(offset as u32);
        if (previous < 0 && velocity > 0) || (previous > 0 && velocity < 0) {
            abi_call1!(crate::platform::rel(0x8075_7220), this);
        }

        let maximum = wire_remocon.unk_618() as i32;
        if offset >= maximum {
            offset = maximum;
            quake = velocity >= 0x28;
            wire_remocon.set_unk_62c(0);
            wire_remocon.set_unk_62d(0xC);
            wire_remocon.set_unk_62e(0);
            if quake {
                wire_remocon.set_unk_63c(1);
            }
            velocity = 0;
            wire_remocon.set_unk_624(0);
            wire_remocon.set_unk_620(offset as u32);
        }
        let minimum = wire_remocon.unk_61c() as i32;
        if offset <= minimum {
            offset = minimum;
            wire_remocon.set_unk_62c(1);
            wire_remocon.set_unk_62d(0xC);
            wire_remocon.set_unk_62e(0);
            if velocity <= -0x28 {
                quake = true;
                wire_remocon.set_unk_63c(1);
            }
            velocity = 0;
            wire_remocon.set_unk_624(0);
            wire_remocon.set_unk_620(offset as u32);
        }

        if quake {
            // observed: impact sound at the +0xAC sound position.
            abi_call2!(0x8004_39B0, this, mask as u32);
            let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2F5u32,
                position.as_ptr(),
                0u32
            );
        }

        crate::game::layouts::RecDaWireRemoconExecuteStateMoveThis::at(this as usize).set_angle( base.wrapping_sub(offset as i16) as u16);
        let amplitude = abi_call1!(0x802D_E514, velocity as i32 as u32) as u16 as i16;
        let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr(), this + DBaseActor::OFFSET_POS);
        abi_call6!(
            0x8019_95A0,
            platform::read_u32(0x8042_9D60),
            0x2F4u32,
            FBase::at(this).id(),
            position.as_ptr(),
            amplitude as i32 as u32,
            0u32
        );
    } else {
        // observed: settle - a 12-frame run of the four-step table.
        if wire_remocon.unk_62d() != 0 {
            let countdown = wire_remocon.unk_62d() - 1;
            wire_remocon.set_unk_62d(countdown);
        }
        let index = wire_remocon.unk_62e() as usize
            + wire_remocon.unk_62c() as usize * 4;
        let step = crate::game::layouts::RecDaWireRemoconExecuteStateMoveBlock::at(crate::platform::rel(0x807C_E9E0)).unk_0(index);
        offset = offset.wrapping_add(step);
        wire_remocon.set_unk_620(offset as u32);
        let next = (wire_remocon.unk_62e() + 1) & 3;
        wire_remocon.set_unk_62e(next);
        crate::game::layouts::RecDaWireRemoconExecuteStateMoveThis::at(this as usize).set_angle( base.wrapping_sub(offset as i16) as u16);
        if wire_remocon.unk_62d() == 0 {
            wire_remocon.set_unk_63c(0);
            abi_call1!(crate::platform::rel(0x8075_7220), this);
        }
    }

    // observed: the common tail re-reads the offset and publishes 3 * offset.
    let final_offset = wire_remocon.unk_620() as i32;
    wire_remocon.set_unk_62a((final_offset as i16).wrapping_mul(3) as u16);
    abi_call1!(crate::platform::rel(0x8075_7280), this);
}


/// Constructs a `daWireMove_c` actor (`0x640` bytes).
///
/// Installs the common base vtable `0x803073C0` first, builds the `0x800DB130`
/// sub-object at `+0x3D0`, then installs the class vtable `0x80813A18` and the
/// interface vtable `0x80813B00` at `+0x454`/`+0x458`.
///
/// # Original
/// `FUN_80756700`, `0x80756700`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756700_FUN_80756700.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls the base and sub-object constructors.
///
/// # Safety
/// The allocator and called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daWireMove_c` state table.
pub unsafe fn da_wire_remocon_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x640) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, 0x8030_73C0);
        abi_call1!(0x800D_B130, actor + DaWireRemocon::OFFSET_UNK_3D0);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_3A18));
        DaWireRemocon::at(actor as usize).set_unk_454(crate::platform::rel(0x8081_3B00));
        DaWireRemocon::at(actor as usize).set_unk_458(actor as u32);
        abi_call1!(0x8006_9020, actor + DaWireRemocon::OFFSET_UNK_45C);
        DaWireRemocon::at(actor as usize).set_unk_478(0);
        abi_call1!(0x8016_9CD0, actor + DaWireRemocon::OFFSET_UNK_47C);
        abi_call1!(0x8016_8D10, actor + DaWireRemocon::OFFSET_UNK_4BC);
        DaWireRemocon::at(actor as usize).set_unk_4bc(crate::platform::rel(0x807E_3E98));
        DaWireRemocon::at(actor as usize).set_unk_4f4(0);
        DaWireRemocon::at(actor as usize).set_unk_4f8(0x8032_95D8);
        DaWireRemocon::at(actor as usize).set_unk_4fc(0);
        DaWireRemocon::at(actor as usize).set_unk_500(0);
        abi_call1!(0x8016_A5E0, actor + DaWireRemocon::OFFSET_UNK_504);
        DaWireRemocon::at(actor as usize).set_unk_4f8(0x8032_9548);
        DaWireRemocon::at(actor as usize).set_unk_520(0);
        abi_call1!(0x8007_F7A0, actor + DaWireRemocon::OFFSET_UNK_524);
    }
    actor
}

/// Initialises the `0x640`-byte `remo_kanaami` actor and returns `1`.
///
/// # Original
/// `FUN_80756830`, `0x80756830`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756830_FUN_80756830.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor from [`da_wire_remocon_c_class_init`]; flags `+0x04`,
///   variant fields `+0x610..+0x61C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Derives the variant from the low nibble of the flags through the tables at
/// `0x807CE990`/`0x807CE998`, seeds y from `0x807CE9A4`, loads the
/// `remo_kanaami` model through [`wire_remocon_load_model`], builds the ten-word
/// `0x8007FB10` parameter block, starts the clip, installs the three
/// `0x807CE9B8`/`0x807CE9A8` values and fires state event `0x80832280`.
///
/// # Safety
/// `actor` must be live and the NW4R model/interface systems initialised.
///
/// # Confidence
/// high - the table indices, all ten parameter words and every call are
/// explicit; the role is `// inferred:` from the `remo_kanaami` loader.
pub unsafe fn wire_remocon_init_actor(actor: usize) -> u32 {
    let wire_remocon = DaWireRemocon::at(actor);
    DBaseActor::at(actor).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_E9A4)));
    platform::call1(0x8004_3CA0, actor as u32);

    let flags = FBase::at(actor).params();
    let table_word = crate::game::layouts::RecWireRemoconInitActorBlock::at(crate::platform::rel(0x807C_E998)).unk_0(((flags >> 6) & 0x3C) as usize);
    let angle = crate::game::layouts::RecWireRemoconInitActorBlock::at(crate::platform::rel(0x807C_E990)).unk_0_x1(((flags & 0xF) * 2) as usize);
    let table_scale = crate::game::layouts::RecWireRemoconInitActorBlock::at(crate::platform::rel(0x807C_E998)).unk_0_x1_u32_arr(((flags >> 2) & 0x3C) as usize);

    wire_remocon.set_unk_610(flags & 0xF);
    crate::game::layouts::RecWireRemoconInitActorActor::at(actor as usize).set_angle( angle);
    wire_remocon.set_unk_614(angle);
    wire_remocon.set_unk_618(table_scale);
    crate::game::layouts::RecWireRemoconInitActorActor::at(actor as usize).set_unk_61c( table_word.wrapping_neg());

    crate::platform::in_frame(crate::platform::rel(0x8075_6C70u32), || wire_remocon_load_model(actor));
    wire_remocon.set_unk_63d(0xFF);

    // observed: the ten-word block is two overlapping views: the first pointer
    // starts at word 3 (`+0x2C` in the C) and the second at word 0.
    let params = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(0x807C_E9A8)),
        platform::read_u32(crate::platform::rel(0x807C_E9A8)),
        platform::read_u32(crate::platform::rel(0x807C_E9A8)),
        platform::read_u32(crate::platform::rel(0x807C_E9AC)),
        platform::read_u32(crate::platform::rel(0x807C_E9AC)),
        platform::read_u32(crate::platform::rel(0x807C_E9B0)),
        platform::read_u32(crate::platform::rel(0x807C_E9B4)),
        0,
        0,
        0,
    ]);
    abi_call6!(
        0x8007_FB10,
        actor + DaWireRemocon::OFFSET_UNK_524,
        actor,
        params.as_ptr().add(3) as u32,
        1,
        DActor::at(actor).layer(),
        params.as_ptr() as u32
    );

    wire_remocon.set_unk_5f0(8);
    wire_remocon.set_unk_5f4(0xE000_0000);
    abi_call1!(0x8007_F900, actor + DaWireRemocon::OFFSET_UNK_524);

    wire_remocon.set_unk_438(platform::read_u32(crate::platform::rel(0x807C_E9B8)));
    wire_remocon.set_unk_434(0);
    wire_remocon.set_unk_43c(1);

    let state = crate::game::layouts::RecWireRemoconInitActorActor::at(actor as usize).state_mgr();
    let slot = SFStateMgrRef::at(state as usize).unk_18();
    abi_call2!(slot as usize, actor + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8083_2280u32));
    1
}

/// Releases the `0x640`-byte `remo_kanaami` actor and returns `1`.
///
/// # Original
/// `FUN_80756970`, `0x80756970`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756970_FUN_80756970.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor from [`da_wire_remocon_c_class_init`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls virtual slot `+0x10` on `+0x394`, runs the animation teardown
/// [`wire_remocon_update_rider_anim`], releases the clip at `+0x524` and calls
/// `0x80064F50(actor, 0)`.
///
/// # Safety
/// `actor` must be live with valid state and clip objects.
///
/// # Confidence
/// high - the virtual slot and all three teardown calls are explicit.
pub unsafe fn remo_kanaami_release(actor: usize) -> u32 {
    let state = crate::game::layouts::RecRemoKanaamiReleaseActor::at(actor as usize).state_mgr();
    let slot = SFStateMgrRef::at(state as usize).unk_10();
    abi_call1!(slot as usize, actor + DActorState::OFFSET_STATE_MGR);
    crate::platform::in_frame(crate::platform::rel(0x8075_6E90u32), || wire_remocon_update_rider_anim(actor));
    abi_call1!(0x8007_FDA0, actor + DaWireRemocon::OFFSET_UNK_524);
    abi_call2!(0x8006_4F50, actor, 0);
    1
}

/// Loads `g3d/remo_kanaami.brres` and binds its panes, clip and animation.
///
/// # Original
/// `FUN_80756C70`, `0x80756C70`, 440 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756c70_FUN_80756c70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte `remo_kanaami` actor; interface `+0x45C`,
///   resource `+0x478`, model `+0x47C`, clip `+0x4BC`, second animation
///   `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x45C` at priority `0x20`, loads `remo_kanaami.brres`,
/// binds the `remo_kanaami` pane, attaches the `change_mark` pane, builds the
/// clip at priority `0x23`, creates the second animation from the same
/// resource, starts both at `0x807CE9B8`, fires model event `+0x18` and
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource/model systems initialised.
///
/// # Confidence
/// high - every string, pointer array and animation call is explicit.
pub unsafe fn wire_remocon_load_model(actor: usize) {
    let wire_remocon = DaWireRemocon::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaWireRemocon::OFFSET_UNK_45C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_39ECu32),
        crate::platform::rel(0x8081_39D4u32)
    );
    wire_remocon.set_unk_478(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaWireRemocon::OFFSET_UNK_478, crate::platform::rel(0x8081_39ECu32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaWireRemocon::OFFSET_UNK_47C,
        binding.as_mut_ptr() as u32,
        actor + DaWireRemocon::OFFSET_UNK_45C,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaWireRemocon::OFFSET_UNK_47C);
    abi_call2!(0x8016_A000, actor + DaWireRemocon::OFFSET_UNK_47C, actor + DaWireRemocon::OFFSET_UNK_454);

    let change_mark = abi_call2!(0x8023_A0B0, actor + DaWireRemocon::OFFSET_UNK_478, crate::platform::rel(0x8081_39FCu32));
    let mut clip_model = crate::platform::GuestLocal::new( model);
    let mut clip_mark = crate::platform::GuestLocal::new( change_mark);
    abi_call5!(
        0x8016_50D0,
        actor + DaWireRemocon::OFFSET_UNK_4BC,
        (clip_model.as_mut_ptr() as *mut u32) as u32,
        (clip_mark.as_mut_ptr() as *mut u32) as u32,
        actor + DaWireRemocon::OFFSET_UNK_45C,
        0
    );
    let mut clip_binding = crate::platform::GuestLocal::new( [change_mark]);
    abi_call4!(
        0x8016_51F0,
        actor + DaWireRemocon::OFFSET_UNK_4BC,
        actor + DaWireRemocon::OFFSET_UNK_47C,
        clip_binding.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_E9A8)),
        (actor + DaWireRemocon::OFFSET_UNK_47C) as u32,
        (actor + DaWireRemocon::OFFSET_UNK_4BC) as u32,
    );

    let second_animation = abi_call2!(0x8023_A200, actor + DaWireRemocon::OFFSET_UNK_478, crate::platform::rel(0x8081_39ECu32));
    wire_remocon.set_unk_4f4(second_animation);
    let mut animation_model = crate::platform::GuestLocal::new( model);
    let mut animation_second = crate::platform::GuestLocal::new( second_animation);
    abi_call6!(
        0x8016_6830,
        actor + DaWireRemocon::OFFSET_UNK_4F8,
        (animation_model.as_mut_ptr() as *mut u32) as u32,
        (animation_second.as_mut_ptr() as *mut u32) as u32,
        actor + DaWireRemocon::OFFSET_UNK_45C,
        0,
        1
    );
    let mut animation_binding = crate::platform::GuestLocal::new( [wire_remocon.unk_4f4()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaWireRemocon::OFFSET_UNK_4F8,
        actor + DaWireRemocon::OFFSET_UNK_47C,
        animation_binding.as_mut_ptr() as u32,
        0,
        1
    );

    let model_vtable = wire_remocon.unk_47c();
    let slot = platform::read_u32(model_vtable as usize + crate::game::vslot::M3D_MDL_SET_ANIM_WITH_DEFAULT_RATE);
    abi_call2!(slot as usize, actor + DaWireRemocon::OFFSET_UNK_47C, actor + DaWireRemocon::OFFSET_UNK_4F8);
    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_E9B8)),
        (actor + DaWireRemocon::OFFSET_UNK_4F8) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_E9B8)),
        (actor + DaWireRemocon::OFFSET_UNK_4F8) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + DaWireRemocon::OFFSET_UNK_45C);
}

/// Spawns the `Wm_en_burst_s` effect at the actor position.
///
/// # Original
/// `FUN_80756E30`, `0x80756E30`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756e30_FUN_80756e30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte `remo_kanaami` actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the three-word position block `(x, y, 0x807CE9C8)` and calls
/// `0x8016C890` with the string `Wm_en_burst_s` and three zero words.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the effect name, position words and arguments are explicit.
pub unsafe fn wire_remocon_spawn_burst_effect(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::RecWireRemoconSpawnBurstEffectActor::at(actor as usize).pos(),
        crate::game::layouts::RecWireRemoconSpawnBurstEffectActor::at(actor as usize).unk_b0(),
        platform::read_u32(crate::platform::rel(0x807C_E9C8)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8081_3A08u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Updates the `remo_kanaami` rider animation and returns nothing.
///
/// # Original
/// `FUN_80756E90`, `0x80756E90`, 312 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756e90_FUN_80756e90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor; rider slot `+0x63D`, animation state
///   `+0x634`, previous count `+0x638`, clip `+0x4BC`, animation `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the player count from `0x8005F900`'s result `+0x14D4`, plays the
/// mount/dismount burst at the count transitions, drives the animation speed
/// through `0x80166EF0`, then polls `0x80169020` and resets the animation state
/// when the clip reports completion.
///
/// # Safety
/// `actor` must be live and the player manager initialised.
///
/// # Confidence
/// high - the count conversion, both transitions and the animation completion
/// gate are explicit; the `0x43300000` block is the usual unsigned-to-double
/// conversion and is kept bit-for-bit.
pub unsafe fn wire_remocon_update_rider_anim(actor: usize) {
    let wire_remocon = DaWireRemocon::at(actor);
    let count = if wire_remocon.unk_63d() != 0xFF {
        // r3 = the sign-extended byte at +0x63D (0x80756EB0).
        let player = platform::call1(
            0x8005_F900,
            wire_remocon.unk_63d() as i8 as i32 as u32,
        ) as usize;
        // lwz +0x14D4, addi 1, extsb (0x80756EC0): the word's low byte.
        let raw = DaPlBase::at(player as usize).unk_14d4().wrapping_add(1) as u8 as i8;
        raw as i32 as u32
    } else {
        0
    };

    if wire_remocon.unk_638() as i8 as i32 != count as i32 {
        if wire_remocon.unk_638() == 0 {
            wire_remocon.set_unk_4f0(1);
            wire_remocon.set_unk_634(1);
            crate::platform::in_frame(crate::platform::rel(0x8075_6E30u32), || wire_remocon_spawn_burst_effect(actor));
        } else if count == 0 {
            wire_remocon.set_unk_4f0(3);
            wire_remocon.set_unk_634(2);
            crate::platform::in_frame(crate::platform::rel(0x8075_6E30u32), || wire_remocon_spawn_burst_effect(actor));
        }
    }

    if crate::game::layouts::RecWireRemoconUpdateRiderAnimActor::at(actor as usize).unk_634() != 2 {
        // observed: unsigned-to-double conversion, then a single-precision
        // animation rate.
        let bits = 0x4330_0000_0000_0000u64 | (count as u64 ^ 0x8000_0000u64);
        let value = f64::from_bits(bits) - read_f64(crate::platform::rel(0x807C_E9C0));
        call_f32_u32x2(0x8016_6EF0, value as f32, (actor + DaWireRemocon::OFFSET_UNK_4F8) as u32, 0);
    }

    wire_remocon.set_unk_638(count as u8);

    if crate::game::layouts::RecWireRemoconUpdateRiderAnimActor::at(actor as usize).unk_634() != 0 {
        let model_vtable = wire_remocon.unk_47c();
        let slot = platform::read_u32(model_vtable as usize + crate::game::vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND);
        abi_call1!(slot as usize, actor + DaWireRemocon::OFFSET_UNK_47C);

        if abi_call1!(0x8016_9020, actor + DaWireRemocon::OFFSET_UNK_4BC) != 0 {
            if crate::game::layouts::RecWireRemoconUpdateRiderAnimActor::at(actor as usize).unk_634() == 2 {
                call_f32_u32x2(
                    0x8016_6EF0,
                    platform::read_f32(crate::platform::rel(0x807C_E9B8)),
                    (actor + DaWireRemocon::OFFSET_UNK_4F8) as u32,
                    0,
                );
            }
            wire_remocon.set_unk_634(0);
        }
    }
}

/// Starts the `remo_kanaami` player interaction and reports whether it began.
///
/// # Original
/// `FUN_80757060`, `0x80757060`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/80757060_FUN_80757060.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor; timer `+0x630`, state `+0x608`,
///   flag `+0x60C`, rider slot `+0x63D`.
/// * `player` - signed player index; `-1` means "none".
///
/// # Returns
/// `1` when the interaction starts, `0` when the timer is still running.
///
/// # Side effects
/// Clears `+0x630` when the mounted actor is gone, then for a valid player
/// clears `+0x608`, calls `0x800B3750(player, 0xE, 0x3C)`, clears `+0x60C`,
/// builds the sound position and plays sound `0x2A7` through `0x80198C30`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// high - the timer guard, sound id and position copy are explicit.
pub unsafe fn wire_remocon_start_interaction(actor: usize, player: i8) -> u32 {
    let wire_remocon = DaWireRemocon::at(actor);
    if wire_remocon.unk_630() != 0
        && player >= 0
        && platform::call2(0x8004_3A30, actor as u32, player as i32 as u32) != 0
    {
        wire_remocon.set_unk_630(0);
    }

    if wire_remocon.unk_630() == 0 {
        if player != -1 {
            crate::game::layouts::RecWireRemoconStartInteractionActor::at(actor as usize).set_unk_608( 0);
            abi_call3!(0x800B_3750, player as i32 as u32, 0xE, 0x3C);
            wire_remocon.set_unk_60c(0);
            let sound_context = abi_call1!(0x8006_9530, player as i32 as u32);
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2A7,
                position.as_ptr() as u32,
                sound_context
            );
        }
        1
    } else {
        0
    }
}

/// Plays sound `0x2A6` at the rider position.
///
/// # Original
/// `FUN_80757140`, `0x80757140`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/80757140_FUN_80757140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor; flag `+0x60C`, rider slot `+0x63D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x60C = 1`, resolves the sound context for the rider slot with
/// `0x80069530`, copies the position and plays sound `0x2A6`.
///
/// # Safety
/// `actor` must be live and the sound manager initialised.
///
/// # Confidence
/// high - the flag, sound id and context call are explicit.
pub unsafe fn wire_remocon_play_rider_sound(actor: usize) {
    let wire_remocon = DaWireRemocon::at(actor);
    wire_remocon.set_unk_60c(1);
    let sound_context = abi_call1!(
        0x8006_9530,
        wire_remocon.unk_63d() as i8 as i32 as u32
    );
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A6,
        position.as_ptr() as u32,
        sound_context
    );
}

/// Advances the `+0x608` interaction timer and stops the rider sound.
///
/// # Original
/// `FUN_80757220`, `0x80757220`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/80757220_FUN_80757220.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x640`-byte actor; timer `+0x608`, flag `+0x60C`, rider
///   slot `+0x63D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments `+0x608`; after more than one tick it calls
/// `0x800B3720(slot, 0xE, 0)`, clears `+0x60C` and pins `+0x608` to `2`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the increment, threshold and three stores are explicit.
pub unsafe fn wire_remocon_advance_interaction_timer(actor: usize) {
    let wire_remocon = DaWireRemocon::at(actor);
    let timer = wire_remocon.unk_608() + 1;
    wire_remocon.set_unk_608(timer);
    if timer > 1 {
        abi_call3!(
            0x800B_3720,
            wire_remocon.unk_63d() as i8 as i32 as u32,
            0xE,
            0
        );
        wire_remocon.set_unk_60c(0);
        wire_remocon.set_unk_608(2);
    }
}

/// Releases an optional object and frees it when the caller owns it.
///
/// `0x8015F800(this, 0)` is the detach/release call and is skipped when `this`
/// is null. `0x802B9280(this)` is the heap free and only runs for a positive
/// `owned` count.
///
/// # Original
/// - Ghidra: `FUN_80757900` at `0x80757900` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757900_FUN_80757900.c`
///
/// # Arguments
/// * `this` - the object, or `0`.
/// * `owned` - free threshold; the object is freed only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Releases and possibly frees `this`.
///
/// # Safety
/// A non-null `this` must be a live object created by the matching allocator.
///
/// # Confidence
/// high - the null test, both calls and the return are literal.
pub unsafe fn wire_remocon_release_optional_object(this: u32, owned: i32) -> u32 {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0u32);
        if owned > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Scales the signed byte at `+0x63D` through `0x800B3980`.
///
/// # Original
/// - Ghidra: `FUN_807571c0` at `0x807571C0` (28 bytes)
/// - Extent: `0x807571C0..0x807571DC` (28 bytes), closing tail `b` at `0x807571D8`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807571c0_FUN_807571c0.c`
///
/// # Arguments
/// * `this` - object with the signed byte at `+0x63D`.
///
/// # Returns
/// The callee's value.
///
/// # Side effects
/// Tail-calls `0x800B3980(f1, f2, value)` with the floats at
/// `0x807CE9D8`/`0x807CE9A8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `lbz` + `extsb` + the two `lfs` loads and the tail branch are literal;
/// the export truncates at `halt_baddata`.
pub unsafe fn wire_remocon_scale_signed_byte(this: usize) -> u32 {
    let value = DaWireRemocon::at(this).unk_63d() as i8 as i32;
    call_f32x2_u32(
        0x800B_3980,
        platform::read_f32(crate::platform::rel(0x807C_E9D8)),
        platform::read_f32(crate::platform::rel(0x807C_E9A8)),
        value as u32,
    )
}

/// Clamps [`wire_remocon_scale_signed_byte`] to `[-0x1A2C, 0x1A2C]`.
///
/// # Original
/// - Ghidra: `FUN_807571e0` at `0x807571E0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807571e0_FUN_807571e0.c`
///
/// # Arguments
/// * `this` - object forwarded to [`wire_remocon_scale_signed_byte`].
///
/// # Returns
/// The sign-extended 16-bit value, or the matching clamp constant.
///
/// # Side effects
/// Only the inner call.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - both `cmpi` bounds (`0x1A2C`, `-0x1A2C`) and the two `li` constants
/// (`0x1A2C`, `0xFFFFE5D4`) are literal.
pub unsafe fn wire_remocon_clamp_scaled_byte(this: usize) -> u32 {
    let raw = wire_remocon_scale_signed_byte(this);
    let signed = raw as u16 as i16 as i32;
    if signed >= 0x1A2C {
        0x1A2C
    } else if signed < -0x1A2C {
        0xFFFF_E5D4
    } else {
        raw
    }
}

/// Clears the ride slot and reports the player slot through `0x800B_3600`
/// when the current slot's record is gone.
///
/// # Original
/// - Ghidra: `FUN_80757280` at `0x80757280` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757280_FUN_80757280.c`
///
/// # Arguments
/// * `this` - ride/player owner; slot byte `+0x63D`, ride word `+0x60C`.
///
/// # Returns
/// Nothing. Ghidra's `halt_baddata` is the tail branch `b 0x800B3600`.
///
/// # Side effects
/// Clears `+0x60C` when the signed slot byte is `-1`. Otherwise, when `+0x60C`
/// is non-zero, looks up `0x8042_A320 + slot * 0x23C` (a pointer load, the same
/// table used by [`signal_lift_spin_player_slots_806df770`]) and treats the slot as dead when its `+0x381`
/// byte is zero or its `+0x368` word is `14`. For a dead slot it tail-calls
/// `0x800B_3600(slot, 14)`.
///
/// # Safety
/// `this` must be a live object and the global player table initialised.
///
/// # Confidence
/// high - the `extsb` of the `+0x63D` byte, the `mulli 0x23C` index, both
/// record tests, the `beqlr` at `0x807572E4` and the `b 0x800B3600` at
/// `0x807572F4` are read straight out of the raw words; the tail branch is
/// modelled as the equivalent final call.
pub unsafe fn wire_remocon_clear_ride_slot(this: usize) {
    let wire_remocon = DaWireRemocon::at(this);
    let mut dead = false;
    let slot = wire_remocon.unk_63d() as i8;
    if slot == -1 {
        wire_remocon.set_unk_60c(0);
    } else if wire_remocon.unk_60c() != 0 {
        let table = platform::read_u32(0x8042_A320) as usize;
        let record = (table as isize + slot as isize * 0x23C) as usize;
        if SWireRemoconSlotS::at(record as usize).active() == 0 {
            dead = true;
        } else if SWireRemoconSlotS::at(record as usize).state() == 14 {
            dead = true;
        }
    }
    if dead {
        abi_call2!(0x800B_3600, slot as i32 as u32, 14);
    }
}

/// Builds the four-bit availability mask and stores the resolved byte.
///
/// Probes `0x80080490(this + 0x524, slot)` for slots `0..4` and ORs the
/// matching bits of `0x807CE9D0` (`1`, `2`, `4`, `8`); `0x800440C0` then maps
/// the mask to the byte written at `out`.
///
/// # Original
/// - Ghidra: `FUN_80756fd0` at `0x80756FD0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80756fd0_FUN_80756fd0.c`
///
/// # Arguments
/// * `this` - object with the probe table at `+0x524`.
/// * `out` - destination byte.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact: the raw words keep
/// `r3`/`r4` in `r27`/`r28`, so both arguments are real.
///
/// # Side effects
/// Writes one byte at `out`.
///
/// # Safety
/// `this` must expose the four probe entries at `+0x524`; `out` must be
/// writable.
///
/// # Confidence
/// high - the `extsb`, the `or`+`rlwinm` mask and the `stb` to `r28` are
/// literal; the bit table was read from the REL.
pub unsafe fn wire_remocon_build_availability_mask(this: usize, out: usize) -> u32 {
    let mut flags = 0u8;
    for slot in 0..4u32 {
        if abi_call2!(0x8008_0490, this + DaWireRemocon::OFFSET_UNK_524, slot) != 0 {
            flags |= crate::game::layouts::RecWireRemoconBuildAvailabilityMaskBlock::at(crate::platform::rel(0x807C_E9D0)).unk_0(slot as usize);
        }
    }

    // unknown: 0x800440C0 folds the mask into the byte the caller stores.
    platform::write_u8(out, abi_call2!(0x8004_40C0, this, flags as u32) as u8);
    // observed: `mr r3,r30` (the gathered flags) before the epilogue; the
    // caller reads `r3`.
    flags as u32
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80757a20` at `0x80757A20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a20_FUN_80757a20.c`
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
/// - Ghidra: `FUN_80757a20` at `0x80757A20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a20_FUN_80757a20.c`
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
pub unsafe fn call_interface_slot_18_80757a20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80757a50` at `0x80757A50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a50_FUN_80757a50.c`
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
/// - Ghidra: `FUN_80757a50` at `0x80757A50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a50_FUN_80757a50.c`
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
pub unsafe fn call_interface_slot_24_80757a50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
