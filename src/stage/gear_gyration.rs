//! `daGearGyration_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaGearGyration, FBase};
use crate::game::bases::*;


/// Snaps the owner's yaw and per-slot angles to a freshly matched target.
///
/// # Original
/// - Ghidra: `FUN_8068eb80` at `0x8068EB80` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068eb80_FUN_8068eb80.c`
///
/// # Arguments
/// * `actor` - live owner; slot count `+0xC68`, yaw `+0xC7E`, angle table
///   `+0xC6E`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves a target with [`gear_gyration_find_matching_actor`] and returns when none exists.
/// Otherwise it copies the target with [`gear_gyration_latch_target`], sets yaw `+0x104` from
/// `+0xC7E`, fills `count - 1` halfwords at `+0xC6E` with `+0xC7E` plus the
/// per-slot offsets read from `0x807C9BF6`, and dispatches interface virtual
/// `+0x18` with `0x8082AE70`.
///
/// # Safety
/// `actor` must be live and `+0xC68` must not exceed the table length.
///
/// # Confidence
/// medium - the loop, the table address and the state pointer are literal; the
/// export prints [`gear_gyration_find_matching_actor`] without its argument.
pub unsafe fn da_gear_gyration_execute_state_search_id(actor: usize) {
    let gear_gyration = DaGearGyration::at(actor);
    let target = crate::platform::in_frame(crate::platform::rel(0x8068_E8E0u32), || gear_gyration_find_matching_actor(actor));
    if target == 0 {
        return;
    }

    gear_gyration_latch_target(actor, target);
    crate::game::layouts::RecDaGearGyrationExecuteStateSearchIdActor::at(actor as usize).set_angle( gear_gyration.unk_c7e());

    let mut offset = crate::platform::rel(0x807C_9BF6usize);
    let count = crate::game::layouts::RecDaGearGyrationExecuteStateSearchIdActor::at(actor as usize).unk_c68();
    for index in 1..count {
        let delta = platform::read_u16(offset) as i16;
        offset += 2;
        // `0x8068EBD8`: loaded in every round; the ninth entry written is `+0xC7E` itself.
        let yaw = gear_gyration.unk_c7e();
        platform::write_u16(
            actor + DaGearGyration::OFFSET_UNK_C6E + (index as usize - 1) * 2,
            yaw.wrapping_add(delta as u16),
        );
    }

    vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_AE70));
}


/// Loads the `obj_gear` model variant selected by the actor's gear index.
///
/// # Original
/// `FUN_8068E820`, `0x8068e820`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068e820_FUN_8068e820.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0xBD4` and the
///   variant index is read from `+0xC38`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_gear_807ef4ac` from `s_g3d_obj_gear_brres_807ef498`, stores the
/// container at `+0xBF0`, selects a pane from `0x807EF490`, binds the model at
/// `+0xBF4`, and finalises it.
///
/// # Safety
/// `actor` must be a live actor; `+0xC38` must index the pane table in range.
///
/// # Confidence
/// high - both strings, the pane table and the binding are explicit.
pub unsafe fn gear_gyration_load_gear_model(actor: usize) {
    let gear_gyration = DaGearGyration::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaGearGyration::OFFSET_UNK_BD4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_F4ACu32),
        crate::platform::rel(0x807E_F498u32)
    );
    gear_gyration.set_unk_bf0(resource);

    let variant = gear_gyration.unk_c38() as usize;
    let pane = crate::game::layouts::RecGearGyrationLoadGearModelBlock::at(crate::platform::rel(0x807E_F490)).unk_0(variant);
    let model = abi_call2!(0x8023_9E30, actor + DaGearGyration::OFFSET_UNK_BF0, pane);
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaGearGyration::OFFSET_UNK_BF4,
        binding.as_mut_ptr() as u32,
        actor + DaGearGyration::OFFSET_UNK_BD4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaGearGyration::OFFSET_UNK_BF4);
    abi_call1!(0x8006_90E0, actor + DaGearGyration::OFFSET_UNK_BD4);
}

/// Allocates `0xC80` bytes and constructs an unnamed actor with a nine-entry
/// callback table and one accessor.
///
/// # Original
/// `FUN_8068DE20`, `0x8068de20`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/8068de20_FUN_8068de20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807EF4B8` at `+0x60`, builds the `0xE4`-stride
/// callback table at `+0x3D0` (9 entries, `0x8007F7A0`/`0x8007F810`),
/// initialises the accessor at `+0xBD4`, zeroes `+0xBF0`, and creates the
/// model holder at `+0xBF4`.
///
/// # Safety
/// The allocator, base constructor and table builder must be ready.
///
/// # Confidence
/// high - allocation, vtable, table geometry and holder are explicit; the
/// class name is `// unknown:`.
pub unsafe fn da_gear_gyration_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0xC80) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x807E_F4B8));
        abi_call5!(
            0x802D_C9A0,
            object + DaGearGyration::OFFSET_UNK_3D0,
            0x8007_F7A0,
            0x8007_F810,
            0xE4,
            9
        );
        abi_call1!(0x8006_9020, object + DaGearGyration::OFFSET_UNK_BD4);
        DaGearGyration::at(object as usize).set_unk_bf0(0);
        abi_call1!(0x8016_9CD0, object + DaGearGyration::OFFSET_UNK_BF4);
    }
    object
}

/// Marks the rider slot named by a class-1 or class-2 child.
///
/// # Original
/// - Ghidra: `FUN_8068e6a0` at `0x8068E6A0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068e6a0_FUN_8068e6a0.c`
///
/// # Arguments
/// * `actor` - owner; the four slot bytes start at `+0xC60`.
/// * `other` - child actor; kind byte `+0x38C`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the child's kind byte is `1` or `2`, virtual `+0x6C` returns the slot
/// byte pointer and `actor + slot + 0xC60` is set to `1`.
///
/// # Safety
/// Both objects must be live; the slot byte must be below `4`.
///
/// # Confidence
/// high - the guard, the virtual dispatch and the indexed write are literal;
/// the write is unguarded in the C, exactly as written here.
pub unsafe fn gear_gyration_mark_rider_slot(actor: usize, other: usize) {
    let kind = DActor::at(other).kind() as i8;
    if kind == 1 || kind == 2 {
        // observed 0x8068E6C8: the class vtable is `+0x60` (not `+0`), and
        // 0x8068E6E4 sign-extends the slot byte (`extsb`).
        let vtable = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let function = platform::read_u32(vtable + 0x6C) as usize;
        let slot = platform::read_u8(abi_call1!(function, other as u32) as usize) as i8 as isize;
        crate::game::layouts::RecGearGyrationMarkRiderSlotSlot::at((actor as isize + slot) as usize).set_unk_c60( 1);
    }
}

/// Finds a live actor of type `0x1A3` or `0x1A4` with a matching slot byte.
///
/// # Original
/// - Ghidra: `FUN_8068e8e0` at `0x8068E8E0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068e8e0_FUN_8068e8e0.c`
///
/// # Arguments
/// * `actor` - owner; the wanted slot word is `+0xC3C`.
///
/// # Returns
/// The first matching actor, or `0` when neither type yields one.
///
/// # Side effects
/// Walks type `0x1A3` through `0x80162D50`, comparing `+0xC3C` with each
/// candidate's `+0x39C` byte; when that list is exhausted it repeats with type
/// `0x1A4` and the `+0x3E2` byte.
///
/// # Safety
/// `actor` must be live; the lists must be stable during the walk.
///
/// # Confidence
/// medium - the type ids, byte offsets and loop order are literal; the meaning
/// of the slot word is inferred.
pub unsafe fn gear_gyration_find_matching_actor(actor: usize) -> usize {
    let wanted = DaGearGyration::at(actor).unk_c3c();

    let mut first = 0u32;
    loop {
        first = abi_call2!(0x8016_2D50, 0x1A3, first);
        if first == 0 {
            let mut second = 0u32;
            loop {
                second = abi_call2!(0x8016_2D50, 0x1A4, second);
                if second == 0 {
                    return 0;
                }
                if wanted == DaGearGyration::at(second as usize).unk_3e2() as u32 {
                    return second as usize;
                }
            }
        }
        if wanted == DaGearGyration::at(first as usize).unk_39c() as u32 {
            return first as usize;
        }
    }
}

/// Latches the matched target's word and angle into the owner.
///
/// # Original
/// - Ghidra: `FUN_8068e970` at `0x8068E970` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068e970_FUN_8068e970.c`
///
/// # Arguments
/// * `actor` - owner; word `+0xC34`, angle `+0xC7E`.
/// * `source` - matched target.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `source[0]` into `+0xC34` and the halfword at `source + 0x104` into
/// `+0xC7E`.
///
/// # Safety
/// Both pointers must be readable/writable.
///
/// # Confidence
/// high - both copies and their offsets are literal.
pub unsafe fn gear_gyration_latch_target(actor: usize, source: usize) {
    let gear_gyration = DaGearGyration::at(actor);
    gear_gyration.set_unk_c34(FBase::at(source).id());
    gear_gyration.set_unk_c7e((DBaseActor::at(source).angle().z() as u16));
}

/// Unpacks the spawn word of the `0x9A10`-sized object and builds its panes.
///
/// # Original
/// - Ghidra: `FUN_8068e0b0` at `0x8068E0B0` (912 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068e0b0_FUN_8068e0b0.c`
///
/// # Arguments
/// * `this` - freshly allocated object: spawn word `+4`, flag byte `+0x38F`,
///   pane array count `+0xC68`, model pane `+0x3D0`, holder `+0x394`, array
///   block `+0x4B4` with `0xE4`-byte entries.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the unpacked nibbles at `+0x348`, `+0xC38`, `+0xC3C`, `+0xC68`,
/// `+0xC4C`, `+0xC48`, the two table-driven heights `+0xB4`, builds the model
/// pane through `0x8007FB80` and adds `0xE4`-stride panes through
/// `0x8007FAD0`.
///
/// # Safety
/// `this` must be a writable object with the `+0xC3C..+0xC7E` block, a valid
/// `+0x394` holder and the `0x807EF418` descriptor table readable.
///
/// # Confidence
/// medium - all stores and arguments are literal, but the two tables at
/// `0x807C9C08`/`0x807C9C10` are one flat array read with a two-word skew, so
/// only indices 0/1 yield plausible integers; the twelve-word `0x800A42B0`
/// record is copied verbatim and the `0x807EF418` triples have no visible
/// element type.
pub unsafe fn gear_gyration_unpack_spawn_word(this: usize) -> u32 {
    let actor = DActor::at(this);
    let base_actor = DBaseActor::at(this);
    let gear_gyration = DaGearGyration::at(this);
    let word = FBase::at(this).params();
    // observed 0x8068E0F4: `rlwinm 26,26,29` extracts bits 8..11, not 6..9.
    let index = ((word >> 8) & 0xF) as usize;
    let table_word = crate::game::layouts::RecGearGyrationUnpackSpawnWordBlock::at(crate::platform::rel(0x807C_9C08)).unk_0(index);
    let table_float = crate::game::layouts::RecGearGyrationUnpackSpawnWordBlock::at(crate::platform::rel(0x807C_9C10)).unk_0_f32(index);

    let ten = platform::read_f32(crate::platform::rel(0x807C_9C18));
    let one = platform::read_f32(crate::platform::rel(0x807C_9C1C));
    let thirty_two = platform::read_f32(crate::platform::rel(0x807C_9C20));
    let scale = ten * (one / (ten * table_float));
    // observed: `lfd`/`fsubs` with 0x807C9C40 (plain 2^52) - the unsigned
    // nibble converted through the 2^52 idiom.
    let half_word = f64::from_bits(0x4330_0000_0000_0000u64 | (((word >> 20) & 0xF) as u64))
        - read_f64(crate::platform::rel(0x807C_9C40));

    base_actor.pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9C24)));
    actor.set_facing(((word >> 12) & 1) as u8);
    gear_gyration.set_unk_c3c(word & 0xFF);
    crate::game::layouts::RecGearGyrationUnpackSpawnWordThis::at(this as usize).set_unk_c38( (word >> 8) & 0xF);
    gear_gyration.set_unk_c68(table_word);
    gear_gyration.set_unk_c4c(table_float);
    // observed: `fctiwz` then `sth` of the low word.
    let angle = scale * (thirty_two * (one + half_word as f32));
    gear_gyration.set_unk_c48(crate::rel_fill::fctiwz(angle) as u16);

    if actor.layer() == 1 {
        base_actor.pos().set_z(platform::read_f32(crate::platform::rel(0x807C_9C28)));
    }

    let second = f64::from_bits(0x4330_0000_0000_0000u64 | (((word >> 16) & 0xF) as u64))
        - read_f64(crate::platform::rel(0x807C_9C40));
    base_actor.pos().set_z(base_actor.pos().z() - ten * (second as f32));

    abi_call1!(crate::platform::rel(0x8068_E820), this);
    let spread = platform::read_f32(crate::platform::rel(0x807C_9C2C)) * gear_gyration.unk_c4c();
    if gear_gyration.unk_c3c() == 0 {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_AE70));
    } else {
        let handle = abi_call1!(crate::platform::rel(0x8068_E8E0), this);
        if handle == 0 {
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_AE30));
        } else {
            abi_call2!(crate::platform::rel(0x8068_E970), this, handle);
            vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_AE70));
        }
    }

    crate::game::layouts::RecGearGyrationUnpackSpawnWordThis::at(this as usize).set_angle( gear_gyration.unk_c7e());
    let mut vector = crate::platform::GuestLocal::at_frame(0x40, [0u32; 4]);
    vector[0] = crate::game::layouts::RecGearGyrationUnpackSpawnWordThis::at(this as usize).pos();
    vector[1] = crate::game::layouts::RecGearGyrationUnpackSpawnWordThis::at(this as usize).unk_b0();
    vector[2] = spread.to_bits();
    vector[3] = 0;
    let resource = abi_call2!(
        0x8006_6890,
        platform::read_u32(0x8042_9D40),
        vector.as_ptr() as u32
    );
    gear_gyration.set_unk_c40(resource);

    call_f32x3_u32x7(
        0x8007_FB80,
        platform::read_f32(crate::platform::rel(0x807C_9C30)),
        platform::read_f32(crate::platform::rel(0x807C_9C30)),
        spread,
        (this + DaGearGyration::OFFSET_UNK_3D0) as u32,
        this as u32,
        crate::platform::rel(0x8068_E6A0),
        0,
        0,
        1,
        actor.layer() as u32,
    );
    gear_gyration.set_unk_4a0(gear_gyration.unk_4a0() | 0x0080_0000);
    abi_call1!(0x8007_F900, this + DaGearGyration::OFFSET_UNK_3D0);

    let zero = platform::read_f32(crate::platform::rel(0x807C_9C30));
    base_actor.center_offset().set_x(zero);
    base_actor.center_offset().set_y(zero);
    base_actor.center_offset().set_z(zero);

    let mut scale_triple = crate::platform::GuestLocal::at_frame(0x30, [one, one, one]);
    let count = gear_gyration.unk_c68() as i32;
    if count > 1 {
        let mut step = 1usize;
        while (step as i32) < gear_gyration.unk_c68() as i32 {
            // observed 0x8068E2F0: `lfs f1,0x38(r31)` reads `0x807C9C20`
            // (`32.0`) and `fadds f2,f1,f28` makes the pair {-24.0, 32.0 +
            // spread}; `local_c0`/`local_bc` = {24.0, spread - 8.0}; the first
            // pair sits at the lower address, so the vector order is the reverse
            // of the literal assignment order.
            let lower = crate::platform::GuestLocal::at_frame(0x18, [
                platform::read_f32(crate::platform::rel(0x807C_9C34)),
                thirty_two + spread,
            ]);
            let upper = crate::platform::GuestLocal::at_frame(0x10, [
                platform::read_f32(crate::platform::rel(0x807C_9C38)),
                spread - platform::read_f32(crate::platform::rel(0x807C_9C3C)),
            ]);
            // observed 0x8068E350: the pointers start at the first record and the
            // counter starts at 1, so the address is base + stride*(step-1).
            let pane = this + DaGearGyration::OFFSET_UNK_4B4 + 0xE4 * (step - 1);
            call_u32x10(
                0x8007_FAD0,
                pane as u32,
                this as u32,
                lower.as_ptr() as u32,
                upper.as_ptr() as u32,
                platform::read_u32(crate::platform::rel(0x807E_F418) + 12 * (step - 1)),
                platform::read_u32(crate::platform::rel(0x807E_F41C) + 12 * (step - 1)),
                platform::read_u32(crate::platform::rel(0x807E_F420) + 12 * (step - 1)),
                1,
                actor.layer() as u32,
                scale_triple.as_mut_ptr() as u32,
            );
            let link = this + DaGearGyration::OFFSET_UNK_C6E + 2 * (step - 1);
            // observed: `lha`/`add`/`sth` over the `0x807C9BF6` step table.
            platform::write_u16(
                link,
                (gear_gyration.unk_c7e() as i16)
                    .wrapping_add(platform::read_u16(crate::platform::rel(0x807C_9BF6) + 2 * (step - 1)) as i16)
                    as u16,
            );
            abi_call2!(0x8007_FD80, pane as u32, link as u32);
            // observed: the export's `iVar5 + 0x584` with `iVar5 = this + 0xE4*i`
            // (the pane's flag word at `pane - 0x14`).
            // observed 0x8068E3C8: `lwz 0x4A0(r23)` with `r23 = this+0xE4+0xE4*(step-1)`.
            let flags = this + DaGearGyration::OFFSET_UNK_4A0 + 0xE4 * step;
            platform::write_u32(flags, platform::read_u32(flags) | 0x0080_0000);
            abi_call1!(0x8007_F900, pane as u32);
            step += 1;
        }
    }
    1
}

/// Resets the pane records, regroups the players and probes the landing state.
///
/// Dispatches virtual slot `+0x10` on the embedded object at `+0x394`, calls the
/// pane initialiser `0x8068EA10`, resets every `0xE4`-byte record at `+0x3D0`
/// (count re-read from `+0xC68`), and, when `+0xC44` is set, applies each
/// non-zero `+0xC50` float to the matching player through `0x80057820`. Finally
/// calls the landing probe `0x80064F50(this, 0)` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8068e440` at `0x8068E440` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068e440_FUN_8068e440.c`
///
/// # Arguments
/// * `this` - pane owner: notify object `+0x394`, records `+0x3D0`/`+0xC68`,
///   regroup gate `+0xC44`, value array `+0xC50`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call, one pane reset, `count` record resets and up to four player
/// updates.
///
/// # Safety
/// `this` must be a live pane owner and the manager/player tables must exist.
///
/// # Confidence
/// medium - the virtual slot, both loops and the `beq` skip polarity are literal;
/// `0x8068EA10` (class C, `qr3`) and `0x80064F50` are called for effect only.
pub unsafe fn gear_gyration_reset_panes_regroup(this: usize) -> u32 {
    let gear_gyration = DaGearGyration::at(this);
    // observed: `lwz r12,916(r3)` / `lwz r12,16(r12)` / `bctr` on `this+0x394`.
    vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x10);
    // unknown: 0x8068EA10 is the sibling pane initialiser (class C, `qr3`).
    abi_call1!(crate::platform::rel(0x8068_EA10), this);

    let mut i = 0u32;
    let mut layer = this + DaGearGyration::OFFSET_UNK_3D0;
    // observed: the bound is re-read from `+0xC68` inside the loop test.
    while (i as i32) < gear_gyration.unk_c68() as i32 {
        // unknown: 0x8007FDA0 resets one 0xE4-byte pane record.
        abi_call1!(0x8007_FDA0, layer);
        layer += 0xE4;
        i += 1;
    }

    if gear_gyration.unk_c44() != 0 {
        let mut slot = 0u32;
        while slot < 4 {
            let value = crate::game::layouts::RecGearGyrationResetPanesRegroupThis::at(this as usize).unk_c50(slot as usize);
            // observed: `fcmpu` + `beq` skips the call only on equality.
            if value != 0.0 {
                // unknown: 0x8005F900 returns the player actor for `slot`.
                let player = abi_call1!(0x8005_F900, slot);
                // unknown: 0x80057820 clamps a float and stores it at `+0x14C4`.
                call_f32_u32(0x8005_7820, value, player);
            }
            slot += 1;
        }
    }

    // unknown: 0x80064F50(this, 0) is a landing/terrain probe; result discarded.
    abi_call2!(0x8006_4F50, this, 0);
    1
}

/// Recomputes the four gated pivot offsets at `+0xC50` from `+0xC48`.
///
/// The sibling of [`recompute_pivot_offsets_80681c50`] at a different offset: for each slot flagged
/// in `+0xC64` but not in `+0xC60` it stores `160.0 * +0xC4C * sin(angle) * 0.5`
/// (negated when `+0x348` is clear), then copies `+0xC60..+0xC63` into
/// `+0xC64..+0xC67` and clears the source bytes.
///
/// # Original
/// - Ghidra: `FUN_8068ea10` at `0x8068EA10` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068ea10_FUN_8068ea10.c`
///
/// # Arguments
/// * `this` - object with `+0x348` sign flag, `+0xC44` dirty flag, `+0xC48`
///   angle, `+0xC4C` rate and the `+0xC50`/`+0xC60`/`+0xC64` slot arrays.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xC44`, `+0xC50..+0xC5C`, `+0xC60..+0xC67` and calls the sine
/// helper `0x80237BD0`.
///
/// # Safety
/// `this` must be writable over `+0xC44..+0xC67`.
///
/// # Confidence
/// medium - the `qr3` load is u16 (GQR3 = 0x00050005); the two slot arrays'
/// roles are inferred from the copy/clear pattern rather than from a caller.
pub unsafe fn gear_gyration_recompute_pivot_offsets(this: usize) {
    let gear_gyration = DaGearGyration::at(this);
    // observed: the save helper 0x802DCD74 at the head preserves r3.
    let zero = platform::read_f32(crate::platform::rel(0x807C_9C30));
    let scale = platform::read_f32(crate::platform::rel(0x807C_9C2C));
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_9C48));
    let half = platform::read_f32(crate::platform::rel(0x807C_9C4C));

    gear_gyration.set_unk_c44(0);
    for slot in 0..4usize {
        crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).set_unk_c50(slot, zero);
    }

    for slot in 0..4usize {
        if crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).unk_c64(slot) == 1
            && crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).unk_c60(slot) == 0
        {
            let angle = gear_gyration.unk_c48();
            let sine = f32_of_f32(0x8023_7BD0, angle as f32 * inverse256);
            let mut value = scale * gear_gyration.unk_c4c() * sine;
            if DActor::at(this).facing() == 0 {
                value = -value;
            }
            crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).set_unk_c50(slot, half * value);
            gear_gyration.set_unk_c44(1);
        }
    }

    // observed: four copies followed by four clears of the source bytes.
    for slot in 0..4usize {
        crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).set_unk_c64(slot,
            crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).unk_c60(slot),
        );
        crate::game::layouts::RecGearGyrationRecomputePivotOffsetsThis::at(this as usize).set_unk_c60(slot, 0);
    }
}

/// Deleting destructor for a `0x8015F800`-based state object.
///
/// # Original
/// - Ghidra: `FUN_8068ef50` at `0x8068_EF50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8068ef50_FUN_8068ef50.c`
///
/// # Arguments
/// * `state` - state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or live; `free` must describe the owning allocator.
///
/// # Confidence
/// high - word-for-word identical to [`release_state_object_806876d0`] except for the two `bl`
/// displacements.
pub unsafe fn gear_gyration_deleting_destructor(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8068f070` at `0x8068F070` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f070_FUN_8068f070.c`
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
/// - Ghidra: `FUN_8068f070` at `0x8068F070` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f070_FUN_8068f070.c`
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
pub unsafe fn call_interface_slot_18_8068f070(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8068f0a0` at `0x8068F0A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f0a0_FUN_8068f0a0.c`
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
/// - Ghidra: `FUN_8068f0a0` at `0x8068F0A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8068f0a0_FUN_8068f0a0.c`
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
pub unsafe fn call_interface_slot_24_8068f0a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
