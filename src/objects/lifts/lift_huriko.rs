//! `daLiftHuriko_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk806ca9a0Names, ActUnk806ca9a0Offset, ActUnk806ca9a0Other};
use crate::game::layouts::{ActUnk806caa40};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActorState, DaLiftHuriko, FBase};
use crate::game::layouts::{DaLiftHurikoCandidate, DaLiftHurikoObject};
use crate::game::layouts::{DaLiftHurikoBase, DaLiftHurikoNames, DaLiftHurikoNode, DaLiftHurikoPosition};


/// Allocates and constructs the `lift_huriko` axle actor (`0x550` bytes).
///
/// # Original
/// `FUN_806CA9A0`, `0x806CA9A0`, 148 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ca9a0_FUN_806ca9a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806CA9A0(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x550`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x807F9C10`, builds the model
/// accessor `+0x3D4`, the two part objects `+0x3F4`/`+0x400`, the resource
/// holder `+0x410` and the two-entry `0x5C`-stride array at `+0x484`.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - the size, vtable, constructors and the array stride/count are
/// explicit. The class name is `// inferred:` from [`load_lift_huriko_resources_806cae40`].
pub unsafe fn class_init_806ca9a0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x550) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_9C10));
        abi_call1!(0x8006_9020, object + 0x3D4);
        DaLiftHuriko::at(object).set_unk_3f0(0);
        abi_call1!(0x8016_A2F0, object + 0x3F4);
        abi_call1!(0x8016_A2F0, object + 0x400);
        abi_call1!(0x800D_B130, object + 0x410);
        abi_call5!(0x802D_C9A0, object + 0x484, crate::platform::rel(0x806C_AA40u32), crate::platform::rel(0x806C_AA70u32), 0x5C, 2);
    }
    object
}

/// Rebuilds the visible rope/cart attachment from the actor's position.
///
/// # Original
/// `FUN_806CAAD0`, `0x806CAAD0`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806caad0_FUN_806caad0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; target `+0x04`, scale `+0x40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Filters the `+0x04` target through the type word `0x802F8FF0` (`virtual
/// +0x08`), builds a scratch record with `0x8025C660`, obtains a model with
/// `0x8025C420`/`0x8023CC90`, sets its scale through `0x801C7100`, builds a
/// matrix from the actor scale and applies it with `0x8023CFA0`.
///
/// # Safety
/// `actor` must be live and its target valid when non-zero.
///
/// # Confidence
/// medium - every call and store is explicit, but the meaning of the
/// `0x8025C4xx`/`0x8023Cxxx` rendering chain is `// unknown:`.
pub unsafe fn scale_lift_huriko_texture_806caad0(actor: usize) {
    let mut type_word = crate::platform::GuestLocal::<u32>::new( 0x802F_8FF0);
    let mut object = FBase::at(actor).params() as usize;
    let accepted =
        object != 0 && vmethod1(object, 0x08, (type_word.as_mut_ptr() as *mut u32) as u32) != 0;
    if !accepted {
        object = 0;
    }

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 15]);
    let mut handle = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);

    abi_call3!(0x8025_C660, scratch.as_mut_ptr() as u32, object, 0);
    handle[0] = abi_call2!(0x8025_C420, scratch.as_mut_ptr() as u32, 0);
    let model = abi_call2!(0x8023_CC90, handle.as_mut_ptr() as u32, 0);
    abi_call3!(0x801C_7100, model, 1, 1);

    let mut offset = crate::platform::GuestLocal::new( abi_call2!(0x8025_C470, scratch.as_mut_ptr() as u32, 0));
    call_f32x3_u32(
        0x801C_0C60,
        ActUnk806caa40::at(actor).unk_40(),
        1.0,
        1.0,
        matrix.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x8023_CFA0,
        (offset.as_mut_ptr() as *mut u32) as u32,
        0,
        matrix.as_mut_ptr() as u32
    );
}

/// Loads one `lift_huriko_kusari` chain part.
///
/// # Original
/// `FUN_806CABD0`, `0x806CABD0`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cabd0_FUN_806cabd0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `slot` - part object to construct.
/// * `accessor` - model accessor passed to `0x80169D90`.
/// * `resource` - BRRES handle used for the pane lookup.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `lift_huriko_kusari` with `0x80239E30`, binds the part with
/// `0x80169D90` (`0x25` bytes, one entry) and calls `0x80064BF0`.
///
/// # Safety
/// `slot` must be writable and `resource` a live BRRES handle.
///
/// # Confidence
/// high - the string and all six arguments are explicit.
pub unsafe fn load_lift_huriko_chain_part_806cabd0(slot: usize, accessor: usize, resource: usize) {
    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, resource, crate::platform::rel(0x807F_9B6Cu32))]);
    abi_call6!(
        0x8016_9D90,
        slot,
        binding.as_mut_ptr() as u32,
        accessor,
        0x25,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, slot);
}

/// Loads the `g3d/lift_huriko` BRRES, its two panes and three chain parts.
///
/// # Original
/// `FUN_806CAE40`, `0x806CAE40`, 272 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cae40_FUN_806cae40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D4`, resource `+0x3F0`, parts
///   `+0x3F4`/`+0x400`.
/// * `names` - address of a two-word pane-name array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/lift_huriko.brres`, binds both panes with `0x8016A3A0` and fills
/// the three `0x5C`-stride chain slots at `+0x484..+0x53C` through
/// [`load_lift_huriko_chain_part_806cabd0`].
///
/// # Safety
/// `actor` must be live, `names` must point to two valid name words.
///
/// # Confidence
/// high - the loop bound, both strings and the two-entry name array are
/// explicit.
pub unsafe fn load_lift_huriko_resources_806cae40(actor: usize, names: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_9C04u32),
        crate::platform::rel(0x807F_9BECu32)
    );
    DaLiftHuriko::at(actor).set_unk_3f0(resource);

    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        actor + DaLiftHuriko::OFFSET_UNK_3F0,
        ActUnk806ca9a0Names::at(names).unk_0()
    )]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F4,
        binding.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F4);

    binding[0] = abi_call2!(
        0x8023_9E30,
        actor + DaLiftHuriko::OFFSET_UNK_3F0,
        DaLiftHurikoNames::at(names).unk_4()
    );
    abi_call6!(
        0x8016_A3A0,
        actor + 0x400,
        binding.as_mut_ptr() as u32,
        actor + 0x3D4,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x400);

    let mut slot = actor + 0x484;
    while slot < actor + DaLiftHuriko::OFFSET_UNK_53C {
        crate::platform::in_frame(crate::platform::rel(0x806C_ABD0u32), || load_lift_huriko_chain_part_806cabd0(slot, actor + 0x3D4, actor + DaLiftHuriko::OFFSET_UNK_3F0));
        slot += 0x5C;
    }
    abi_call1!(0x8006_90E0, actor + 0x3D4);
}

/// Finds the first live actor of type `0x1A3` whose `+0x39C` byte matches.
///
/// # Original
/// `FUN_806CAF50`, `0x806CAF50`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806caf50_FUN_806caf50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `kind` - value to compare with the candidate's `+0x39C` byte.
///
/// # Returns
/// The matching actor, or `0` when the list ends.
///
/// # Side effects
/// Walks the global actor list through `0x80162D50`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - the type constant, offset and loop are explicit.
pub unsafe fn find_lift_huriko_by_kind_806caf50(kind: u32) -> usize {
    let mut candidate = 0usize;
    loop {
        candidate = abi_call2!(0x8016_2D50, 0x1A3, candidate) as usize;
        if candidate == 0 {
            return 0;
        }
        if kind == DaLiftHurikoCandidate::at(candidate as usize).unk_39c() as u32 {
            return candidate;
        }
    }
}

/// Finds the first live actor of type `0x1A4` whose `+0x3E2` byte matches.
///
/// # Original
/// `FUN_806CAFB0`, `0x806CAFB0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cafb0_FUN_806cafb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `kind` - value to compare with the candidate's `+0x3E2` byte.
///
/// # Returns
/// The matching actor, or `0` when the list ends.
///
/// # Side effects
/// Walks the global actor list through `0x80162D50`.
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - the type constant, offset and loop are explicit.
pub unsafe fn find_second_lift_huriko_806cafb0(kind: u32) -> usize {
    let mut candidate = 0usize;
    loop {
        candidate = abi_call2!(0x8016_2D50, 0x1A4, candidate) as usize;
        if candidate == 0 {
            return 0;
        }
        if kind == DaLiftHurikoCandidate::at(candidate as usize).unk_3e2() as u32 {
            return candidate;
        }
    }
}

/// Looks up the `0x1A3` actor first and falls back to the `0x1A4` actor.
///
/// # Original
/// `FUN_806CB010`, `0x806CB010`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cb010_FUN_806cb010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `kind` - selector byte compared by both searches.
///
/// # Returns
/// Nothing; both search results are discarded by the C.
///
/// # Side effects
/// Calls [`find_lift_huriko_by_kind_806caf50`] and, when that returns `0`, [`find_second_lift_huriko_806cafb0`].
///
/// # Safety
/// The actor list must be initialised.
///
/// # Confidence
/// high - both calls and the fallback are explicit; `0x806CB020` keeps the
/// incoming selector in `r3` through the `mr r31,r3` prologue, so the dropped
/// first argument is recovered.
pub unsafe fn lookup_lift_huriko_actor_806cb010(kind: u32) {
    if crate::platform::in_frame(crate::platform::rel(0x806C_AF50u32), || find_lift_huriko_by_kind_806caf50(kind)) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x806C_AFB0u32), || find_second_lift_huriko_806cafb0(kind));
    }
}

/// Builds the bit mask of player slots currently riding the lift.
///
/// # Original
/// `FUN_806CB2F0`, `0x806CB2F0`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cb2f0_FUN_806cb2f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; rider list `+0x420`.
///
/// # Returns
/// A four-bit mask where bit `n` marks player slot `n` as riding.
///
/// # Side effects
/// None; walks the rider list and queries the actor kind byte `+0x38C` and the
/// player-slot virtual `+0x6C`.
///
/// # Safety
/// Every list node and actor reachable from `+0x420` must be live.
///
/// # Confidence
/// high - the three kind branches are explicit; the instruction stream passes
/// the actor to `0x8012DBE0` (`0x806CB354`) and keeps it in `r3` for the second
/// `+0x6C` virtual, so both dropped receivers are recovered.
pub unsafe fn compute_lift_huriko_rider_mask_806cb2f0(actor: usize) -> u32 {
    let mut mask = 0u32;
    let mut node = DaLiftHuriko::at(actor).unk_420() as usize;
    while node != 0 {
        let object = DaLiftHurikoNode::at(node).unk_4() as usize;
        let kind = DaLiftHurikoObject::at(object).unk_38c();
        if kind == 1 {
            let name = actor_method0(object, 0x6C) as usize;
            let slot = platform::read_u8(name) as i8 as i32;
            if (slot as u32) < 4 {
                mask |= 1u32 << slot;
                let rider = abi_call1!(0x8012_DBE0, object) as usize;
                if rider != 0 {
                    let name = actor_method0(rider, 0x6C) as usize;
                    let rider_slot = platform::read_u8(name) as i8 as i32;
                    if (rider_slot as u32) < 4 {
                        mask |= 1u32 << rider_slot;
                    }
                }
            }
        } else if kind == 2 {
            let name = actor_method0(object, 0x6C) as usize;
            let slot = platform::read_u8(name) as i8 as i32;
            if (slot as u32) < 4 {
                mask |= 1u32 << slot;
            }
        }
        node = DaLiftHurikoNode::at(node).unk_c() as usize;
    }
    mask
}

/// Writes a motion record and advances the running offset.
///
/// Copies `position[0..3]` into `+0x4C..+0x54`, adds `position[0..2]` to
/// `offset[0..2]`, computes `sqrt(offset.x^2 + offset.y^2) * [0x807CB24C]` into
/// `+0x40`, stores `[0x807CB248]` at `+0x44`/`+0x48`, converts
/// `(-offset.y, -offset.x)` to a halfword angle at `+0x58` and calls
/// `0x806CAAD0(this)`.
///
/// # Original
/// - Ghidra: `FUN_806cac40` at `0x806CAC40` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cac40_FUN_806cac40.c`
///
/// # Arguments
/// * `this` - record owner: `+0x40..+0x58`.
/// * `position` - three floats copied verbatim.
/// * `offset` - two floats updated in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores into `this` and `offset`, one square root, one angle conversion and
/// one call.
///
/// # Safety
/// `position` must be readable for three floats and `offset` writable for two.
///
/// # Confidence
/// medium - every load, arithmetic step and call is literal; the record's
/// physical meaning is inferred from the field layout.
pub unsafe fn write_lift_huriko_motion_806cac40(this: usize, position: *const f32, offset: *mut f32) {
    let px = platform::read_f32(position as usize);
    let py = platform::read_f32(position as usize + (1) * 4);
    let pz = platform::read_f32(position as usize + (2) * 4);
    ActUnk806caa40::at(this).set_unk_4c(px);
    ActUnk806caa40::at(this).set_unk_50(py);
    ActUnk806caa40::at(this).set_unk_54(pz);

    let ox = ActUnk806ca9a0Offset::at(offset as usize).unk_0() + px;
    let oy = platform::read_f32(offset as usize + (1) * 4) + py;
    ActUnk806ca9a0Offset::at(offset as usize).set_unk_0(ox);
    platform::write_f32(offset as usize + (1) * 4, oy);

    let speed = f32_of_f32(0x802B_E470, ox * ox + oy * oy)
        * platform::read_f32(crate::platform::rel(0x807C_B24C));
    let angle = call_f32x2(0x8023_7ED0, -oy, -ox) as u16;
    ActUnk806caa40::at(this).set_unk_58(angle);

    let scale = platform::read_f32(crate::platform::rel(0x807C_B248));
    ActUnk806caa40::at(this).set_unk_40(speed);
    ActUnk806caa40::at(this).set_unk_44(scale);
    ActUnk806caa40::at(this).set_unk_48(scale);
    abi_call1!(crate::platform::rel(0x806C_AAD0), this);
}

/// Resolves `param` to an object and attaches it to both entity lists.
///
/// `0x806CB010(param)` returns the object (or null). On success the object is
/// registered through `0x806CB050` and `0x806CB140`, and `0x8082D2D0` is shown
/// through virtual `+0x18` of the interface at `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_806cb270` at `0x806CB270` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cb270_FUN_806cb270.c`
///
/// # Arguments
/// * `this` - actor: interface at `+0x394`.
/// * `param` - descriptor handed to `0x806CB010`.
///
/// # Returns
/// The resolved object, or `0` when `0x806CB010` fails.
///
/// # Side effects
/// Four calls and one interface string selection.
///
/// # Safety
/// `this` must be live and `param` must be acceptable to `0x806CB010`.
///
/// # Confidence
/// medium - the return path, all four call targets and the vtable slot are
/// literal; the descriptor's meaning is inferred.
pub unsafe fn attach_lift_huriko_object_806cb270(this: usize, param: u32) -> usize {
    let found = abi_call1!(crate::platform::rel(0x806C_B010), param) as usize;
    if found != 0 {
        abi_call2!(crate::platform::rel(0x806C_B050), this, found);
        crate::platform::in_frame(crate::platform::rel(0x806C_B140u32), || place_lift_huriko_on_actor_806cb140(this, found as usize));
        let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        let method = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        abi_call2!(method, (this + DActorState::OFFSET_STATE_MGR) as u32, crate::platform::rel(0x8082_D2D0u32));
    }
    found
}

/// Runs the `+0x394` slot-`0x10` refresh and returns `this`.
///
/// # Original
/// - Ghidra: `FUN_806caa40` at `0x806CAA40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806caa40_FUN_806caa40.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x80169CD0(this)`.
///
/// # Safety
/// `this` must be valid for `0x80169CD0`.
///
/// # Confidence
/// high - one call, the `mr r3,r31` return and the frame restore are literal.
pub unsafe fn forward_to_m3d_mdl_construct_806caa40(this: usize) -> usize {
    abi_call1!(0x8016_9CD0, this);
    this
}

/// Releases the class object and its embedded NW4R part.
///
/// The variant of the release family whose teardown call is `0x80169D20`
/// (`this, -1`) instead of `0x8015F800`; per the existing wave notes that pair
/// is the NW4R element constructor/destructor, so this object owns an NW4R
/// object at `+0` rather than a state block.
///
/// # Original
/// - Ghidra: `FUN_806CAA70` at `0x806CAA70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806caa70_FUN_806caa70.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x80169D20(this, -1)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose first member is an NW4R object
/// and which is owned by the allocator that `free` describes.
///
/// # Confidence
/// high - the `li r4,-1` at `0x806CAA94` and both call targets are literal.
pub unsafe fn destroy_lift_huriko_part_806caa70(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8016_9D20, this, 0xFFFF_FFFF);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Follows the actor referenced by the handle at `+0x40C`.
///
/// The word at `+0x40C` is resolved through the actor-handle lookup
/// `0x80162D00`; when it yields a live actor, `0x806CB140` copies that actor's
/// position (`+0xAC`/`+0xB0`) and its `+0x104` angle into this object with the
/// `+0x53C`/`+0x540` radius offsets applied.
///
/// # Original
/// - Ghidra: `FUN_806CB210` at `0x806CB210` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806cb210_FUN_806cb210.c`
///
/// # Arguments
/// * `this` - actor; followed-handle slot at `+0x40C`, position `+0xAC`,
///   angle `+0x104`, offsets `+0x53C`/`+0x540`.
///
/// # Returns
/// The resolved actor pointer, or `0` when the handle is dead.
///
/// # Side effects
/// Calls `0x806CB140(this, found)` on a successful lookup, which rewrites
/// `+0xAC`, `+0xB0` and `+0x104`.
///
/// # Safety
/// `this` must be live; the handle at `+0x40C` must be `0` or a registered
/// actor handle, and the resolved actor must stay live for the call.
///
/// # Confidence
/// high - the load, the null branch, the two-argument call and the returned
/// register (`mr r3,r31` at `0x806CB248`) are literal.
pub unsafe fn follow_lift_huriko_handle_806cb210(this: usize) -> usize {
    let found = abi_call1!(0x8016_2D00, DaLiftHuriko::at(this).unk_40c());
    if found != 0 {
        crate::platform::in_frame(crate::platform::rel(0x806C_B140u32), || place_lift_huriko_on_actor_806cb140(this, found as usize));
    }
    found as usize
}

/// Destroys a game::bases object and optionally frees it.
///
/// Same 88-byte shape as [`destruct_and_free_when_flagged_80650980`] and [`destruct_and_free_when_flagged_806511d0`]: with a non-null
/// `actor` it first runs the generic name/state destructor `0x8015F800` with a
/// zero mode word, then releases the storage through `0x802B9280` when the
/// caller's `free` flag is positive.
///
/// # Original
/// - Ghidra: `FUN_806cbaf0` at `0x806CBAF0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cbaf0_FUN_806cbaf0.c`
///
/// # Arguments
/// * `actor` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - `cmpwi`/`beq`, `bl 0x8015F800` with `li r4,0`, the `cmpwi cr0,31`
/// plus `ble` guard, and `bl 0x802B9280` are all literal in the raw words.
pub unsafe fn destroy_state_id_806cbaf0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Re-anchors two `0x5C`-stride records against a reference object.
///
/// # Original
/// - Ghidra: `FUN_806cb050` at `0x806CB050` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cb050_FUN_806cb050.c`
///
/// # Arguments
/// * `this` - anchor actor; position `+0xAC..+0xB4`, character byte `+0x54C`,
///   record array pointer `+0x548`.
/// * `other` - reference actor; position `+0xAC..+0xB0` and the word copied to
///   `this + 0x40C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x40C`, the two offsets `+0x53C`/`+0x540`, and two records through
/// [`write_lift_huriko_motion_806cac40`].
///
/// # Safety
/// Both actors must be live and `+0x548` must point at four readable floats.
///
/// # Confidence
/// high - the record walk (`r31 += 8` twice, `r30 += 0x5C` until
/// `this + 0x53C`) and the `lfsx` height table `0x807CB258` indexed by
/// `+0x54C` were re-read from the raw words; the second record argument is the
/// third float of the stack vector at `0x18(r1)`.
pub unsafe fn anchor_lift_huriko_records_806cb050(this: usize, other: usize) {
    let height =
        platform::read_f32(crate::platform::rel(0x807C_B258) + DaLiftHuriko::at(this).unk_54c() as usize * 4);
    let dx = DBaseActor::at(this).pos().x() - DBaseActor::at(other).pos().x();
    let dy = DBaseActor::at(this).pos().y() - DBaseActor::at(other).pos().y();
    let dz = height - DBaseActor::at(this).pos().z();

    DaLiftHuriko::at(this).set_unk_40c(ActUnk806ca9a0Other::at(other).unk_0());
    DaLiftHuriko::at(this).set_unk_53c(dx);
    DaLiftHuriko::at(this).set_unk_540(dy);

    let points = DaLiftHuriko::at(this).unk_548() as usize;
    for index in 0..2usize {
        let base = points + index * 8;
        let position = crate::platform::GuestLocal::new( [
            DaLiftHurikoBase::at(base as usize).unk_8(),
            DaLiftHurikoBase::at(base as usize).unk_c(),
            dz,
        ]);
        let mut offset = crate::platform::GuestLocal::new( [dx, dy]);
        crate::platform::in_frame(crate::platform::rel(0x806C_AC40u32), || write_lift_huriko_motion_806cac40(
            this + 0x484 + index * 0x5C,
            position.as_ptr(),
            offset.as_mut_ptr(),
        ));
    }
}

/// Places `this` on the reference actor and re-derives its heading.
///
/// Called by [`follow_lift_huriko_handle_806cb210`] with the actor resolved from the `+0x40C` handle.
///
/// # Original
/// - Ghidra: `FUN_806cb140` at `0x806CB140` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cb140_FUN_806cb140.c`
///
/// # Arguments
/// * `this` - follower; angle `+0x104`, offsets `+0x53C`/`+0x540`, position
///   `+0xAC`/`+0xB0`.
/// * `other` - reference actor; angle `+0x104` (read as a signed halfword) and
///   position `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104`, `+0xAC` and `+0xB0` of `this`.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// high - the angle is `other.angle + 0x4000` stored as a halfword, the GQR3
/// `psq_l` reads it back as an unsigned 16-bit sample, the scale is
/// `0x807CB250` = 1/256, `0x80237C40` is the cosine helper and `0x80237BD0`
/// the sine helper; all four `fmuls`/`fadds`/`fsubs` operand registers were
/// checked against the raw words.
pub unsafe fn place_lift_huriko_on_actor_806cb140(this: usize, other: usize) {
    let angle = (DBaseActor::at(other).angle().z() as u16).wrapping_add(0x4000);
    DBaseActor::at(this).angle().set_z((angle) as i16);

    let radians = angle as f32 * platform::read_f32(crate::platform::rel(0x807C_B250)); // 0.00390625
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);

    let dx = DaLiftHuriko::at(this).unk_53c();
    let dy = DaLiftHuriko::at(this).unk_540();
    let origin_x = DBaseActor::at(other).pos().x();
    let origin_y = DBaseActor::at(other).pos().y();

    DBaseActor::at(this).pos().set_x(origin_x + (dx * cosine - dy * sine));
    DBaseActor::at(this).pos().set_y(origin_y + (dx * sine + dy * cosine));
}

/// Rotates a position by a 16-bit angle and pushes it through the model nodes.
///
/// Adds `(x*cos - y*sin, x*sin + y*cos, +0x54)` to the `f32` triple at
/// `position`, using `+0x4C`/`+0x50` as the rotated vector and the angle
/// `param_3` scaled by `1/256`; builds a translation matrix from the new point
/// with `0x801C0BD0`, rotates it by `param_3 + this[+0x58]` through
/// `0x8016EEF0`, hands it to the model with `0x8016A170` and `0x8016A150`, and
/// finally calls the object's own virtual slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_806cad10` at `0x806C_AD10` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806cad10_FUN_806cad10.c`
/// - Raw words: `sth r5,0xA(r1)` + `psq_l f1,0x0(r6),1,3` on GQR3 (unsigned
///   16-bit) then `lfs 0x807CB250` (`0.00390625`) is the angle scale;
///   `bl 0x80237C40` result goes to `f31` (cosine) and `bl 0x80237BD0` to `f1`
///   (sine); `fmr f1,f5` plus the live `f2`/`f3` show `0x801C0BD0` receives all
///   three new coordinates although Ghidra printed one; `lha r0,0x58(r28)` is
///   the signed spin added to the angle.
///
/// # Arguments
/// * `this` - model owner; rotation vector `+0x4C`/`+0x50`, z advance `+0x54`,
///   spin `+0x58`, second transform source `+0x40`, vtable at `+0`.
/// * `position` - address of the three `f32` components to advance in place.
/// * `angle` - 16-bit angle, `65536` units per turn.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three position floats, then `0x8016A170`/`0x8016A150` and the
/// virtual `+0x14` slot.
///
/// # Safety
/// `position` must hold three writable `f32` values and `this` a live model with
/// the `+0x40` transform and the vtable slot.
///
/// # Confidence
/// high - offsets, the `1/256` scale, the sin/cos pairing, the in-place update
/// order, the three-float matrix call (recovered from `f1`/`f2`/`f3`) and the
/// `+0x58` spin are literal.
pub unsafe fn rotate_lift_huriko_position_806cad10(this: usize, position: usize, angle: i16) {
    let phase = angle as u16 as f32 * platform::read_f32(crate::platform::rel(0x807C_B250)); // observed: 1/256
    let cosine = call_f32_f32(0x8023_7C40, phase);
    let sine = call_f32_f32(0x8023_7BD0, phase);

    let rot_x = ActUnk806caa40::at(this).unk_4c();
    let rot_y = ActUnk806caa40::at(this).unk_50();
    let advance = ActUnk806caa40::at(this).unk_54();

    let x = platform::read_f32(position) + (rot_x * cosine - rot_y * sine);
    platform::write_f32(position, x);
    let y = DaLiftHurikoPosition::at(position).unk_4() + (rot_x * sine + rot_y * cosine);
    DaLiftHurikoPosition::at(position).set_unk_4(y);
    let z = DaLiftHurikoPosition::at(position).unk_8() + advance;
    DaLiftHurikoPosition::at(position).set_unk_8(z);

    let spin = ActUnk806caa40::at(this).unk_58() as i16;
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, x, y, z, matrix.as_mut_ptr() as u32);
    let mut rotation = crate::platform::GuestLocal::new( [0u16; 2]);
    rotation[0] = angle.wrapping_add(spin) as u16;
    abi_call2!(
        0x8016_EEF0,
        matrix.as_mut_ptr(),
        rotation.as_mut_ptr()
    );
    abi_call2!(0x8016_A170, this, matrix.as_mut_ptr());
    abi_call2!(0x8016_A150, this, this + FBase::OFFSET_MANAGER + 48);
    vmethod0(this, 0x14);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806cbc10` at `0x806CBC10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cbc10_FUN_806cbc10.c`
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
pub unsafe fn call_interface_slot_18_806cbc10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806cbc40` at `0x806CBC40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cbc40_FUN_806cbc40.c`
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
pub unsafe fn call_interface_slot_24_806cbc40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
