//! `daLiftLine_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaLiftLine};
use crate::game::layouts::{DBg, DaLiftLineObject};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaLiftLineNode};


/// Resets the lift model and the attached sub-object.
///
/// # Original
/// `FUN_806CC870`, `0x806CC870`, 56 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc870_FUN_806cc870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; model `+0x654`, sub-object `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `// inferred:` calls `0x800BFFC0` on the model and `0x800DAED0` on the
/// sub-object. Both calls come from the export; their reset semantics are
/// inferred from the twin [`finalize_state_no_disp`].
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - both calls and offsets are explicit.
pub unsafe fn initialize_state_no_disp_806cc870(actor: usize) {
    abi_call1!(0x800B_FFC0, actor + 0x654);
    abi_call1!(0x800D_AED0, actor + DaLiftLine::OFFSET_UNK_508);
}

/// Restores the lift's stored spawn position and resets both sub-objects.
///
/// # Original
/// `FUN_806CC8B0`, `0x806CC8B0`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc8b0_FUN_806cc8b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; spawn `+0x660..+0x668`, position `+0xAC..+0xB4`,
///   sub-objects `+0x508`/`+0x654`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three spawn words into the position, then runs `0x800DAE80` and
/// `0x800BFF90` on the sub-objects.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the three copies and the two calls are explicit.
pub unsafe fn finalize_state_no_disp(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(DaLiftLine::at(actor).unk_660()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(DaLiftLine::at(actor).unk_664()));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(DaLiftLine::at(actor).unk_668()));
    abi_call1!(0x800D_AE80, actor + DaLiftLine::OFFSET_UNK_508);
    abi_call1!(0x800B_FF90, actor + 0x654);
}

/// Chooses the lift's next state from input and rider occupancy.
///
/// # Original
/// `FUN_806CC990`, `0x806CC990`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc990_FUN_806cc990.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; gate `+0x674`, input masks `+0x358`/`+0x35C`,
///   interface `+0x394`, sub-object `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the gate is set and neither player input mask overlaps the actor's
/// masks, switches to `0x8082D310` and returns. Otherwise switches to
/// `0x8082D390` when [`count_lift_line_riders_806cc480`] reports a full load, then runs the
/// `+0x508` virtual `+0x0C`.
///
/// # Safety
/// `actor` must be live and the interface/sub-object valid.
///
/// # Confidence
/// high - both input masks, both state objects and the early return are
/// explicit.
pub unsafe fn execute_state_wait_806cc990(actor: usize) {
    if DaLiftLine::at(actor).unk_674() != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(masks + 4);
        let input_b = platform::read_u32(masks);
        if (input_a & DaLiftLine::at(actor).unk_35c()) == 0
            && (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) == 0
        {
            vmethod1(
                actor + DaLiftLine::OFFSET_UNK_394,
                0x18,
                crate::platform::rel(0x8082_D310),
            );
            return;
        }
    }
    if crate::platform::call1(crate::platform::rel(0x806C_C480usize), actor as u32) != 0 {
        vmethod1(
            actor + DaLiftLine::OFFSET_UNK_394,
            0x18,
            crate::platform::rel(0x8082_D390),
        );
    }
    vmethod0(actor + DaLiftLine::OFFSET_UNK_508, 0x0C);
}

/// Gates the actor on two input masks and rebuilds its position.
///
/// When `+0x674` is non-zero and neither mask word intersects the actor's
/// `+0x358`/`+0x35C`, message `0x8082D310` is shown and the body returns.
/// Otherwise it refreshes `+0x568`, converts it into `+0xAC`/`+0xB0`, updates
/// virtual `+0xC` of `+0x508` and calls `0x806CC6F0`.
///
/// # Original
/// - Ghidra: `FUN_806cca70` at `0x806CCA70` (184 bytes)
/// - Symbol: `daLiftLine_c::executeState_Move()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cca70_FUN_806cca70.c`
///
/// # Arguments
/// * `this` - actor: mask words `+0x358`/`+0x35C`, state `+0x674`, position
///   source `+0x568`, updater `+0x508`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One message selection, two transform calls, two float stores and one update
/// dispatch.
///
/// # Safety
/// `this` must be live and `[0x8042A078]` must point at two readable mask
/// words.
///
/// # Confidence
/// medium - the masks, stores and all call targets are literal; the meaning of
/// the `+0x674` gate and message `0x8082D310` is inferred.
pub unsafe fn execute_state_move_806cca70(this: usize) {
    if DaLiftLine::at(this).unk_674() != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let hit = (platform::read_u32(masks) & platform::read_u32(this + DActor::OFFSET_UNK_358)) != 0
            || (platform::read_u32(masks + 4) & DaLiftLine::at(this).unk_35c()) != 0;
        if !hit {
            let vtable = DaLiftLine::at(this).unk_394() as usize;
            let method = platform::read_u32(vtable + 0x18) as usize;
            abi_call2!(method, (this + DaLiftLine::OFFSET_UNK_394) as u32, crate::platform::rel(0x8082_D310u32));
            return;
        }
    }

    abi_call1!(0x800C_1230, this + 0x568);
    let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(
        0x800C_12B0,
        point.as_mut_ptr() as u32,
        (this + 0x568) as u32
    );
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(point[0]);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(point[1]);

    let vtable = DaLiftLine::at(this).unk_508() as usize;
    let method = platform::read_u32(vtable + 0xC) as usize;
    abi_call1!(method, this + DaLiftLine::OFFSET_UNK_508);
    abi_call1!(crate::platform::rel(0x806C_C6F0), this);
}


/// Destroys a game::bases object and optionally frees it.
///
/// Byte-for-byte the same body as [`destroy_state_id_806cbaf0`]: `0x8015F800(actor, 0)` under
/// the non-null guard, then `0x802B9280(actor)` while `free > 0`, returning the
/// pointer.
///
/// # Original
/// - Ghidra: `FUN_806cced0` at `0x806CCED0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cced0_FUN_806cced0.c`
///
/// # Arguments
/// * `actor` - object being destroyed, or null.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be null or a live object; `free` must describe the owning
/// allocator.
///
/// # Confidence
/// high - the raw words are identical to `0x806CBAF0` apart from the branch
/// displacements.
pub unsafe fn destroy_state_id_806cced0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ccff0` at `0x806CCFF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ccff0_FUN_806ccff0.c`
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
pub unsafe fn call_interface_slot_18_806ccff0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806cd020` at `0x806CD020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cd020_FUN_806cd020.c`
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
pub unsafe fn call_interface_slot_24_806cd020(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Frame callback that advances the model while the actor is active.
///
/// # Original
/// `FUN_806CC410`, `0x806CC410`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc410_FUN_806cc410.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; active byte `+0x65E`, model `+0x3D4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `// inferred:` calls `0x800C07B0` on the model when `+0x65E` is non-zero;
/// the operation of that routine is `// unknown:`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the one branch and the constant return are explicit.
pub unsafe fn call_member_3d4_helper_if_active_806cc410(actor: usize) -> u32 {
    if DaLiftLine::at(actor).unk_65e() != 0 {
        abi_call1!(0x800C_07B0, actor + 0x3D4);
    }
    1
}

/// Counts the lift riders and reports whether the count reached the limit.
///
/// # Original
/// `FUN_806CC480`, `0x806CC480`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cc480_FUN_806cc480.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; rider list `+0x518`.
///
/// # Returns
/// `1` when the rider count is `>= 0x80429CA0`, otherwise `0`; the C writes
/// the comparison as a signed sign-bit expression and the Rust reproduces it.
///
/// # Side effects
/// None; walks the rider list and tests actor kinds `+0x38C` and player slots
/// through the `+0x6C` virtual.
///
/// # Safety
/// Every list node and actor reachable from `+0x518` must be live.
///
/// # Confidence
/// high - the walk is explicit; the instruction stream loads the actor into
/// `r3` before `0x8012DBE0` (`0x806CC4A0`) and keeps it for the `+0x6C` virtual,
/// so the dropped receivers are recovered.
pub unsafe fn count_lift_line_riders_806cc480(actor: usize) -> u32 {
    let mut count = 0u32;
    let mut node = DaLiftLine::at(actor).unk_518() as usize;
    while node != 0 {
        let object = DaLiftLineNode::at(node).unk_4() as usize;
        let kind = DaLiftLineObject::at(object).unk_38c();
        if kind == 1 {
            let rider = abi_call1!(0x8012_DBE0, object);
            count += if rider != 0 { 2 } else { 1 };
        } else if kind == 2 {
            let name = actor_method0(object, 0x6C) as usize;
            let slot = platform::read_u8(name) as i8 as i32;
            if (slot as u32) < 4 {
                count += 1;
            }
        }
        node = DaLiftLineNode::at(node).unk_c() as usize;
    }

    let limit = platform::read_i32(0x8042_9CA0);
    (((count as i32) >> 31) + ((limit as u32) <= count) as i32 - (limit >> 31)) as u32
}

/// Emits one effect and queues a per-height sound variant.
///
/// Builds a six-float record filled with `[0x807CB328]` and calls
/// `0x800929F0([0x80429EE8], position, (byte+0x38F << 16) | 4, -1, &record)`.
/// It then picks effect id `0xE` when `position.y < *(f32*)(this+0xBC)` or
/// `position.y >= *(f32*)(this+0xB0)`, and `0xF` otherwise, calling
/// `0x80078410(x, y, [0x80429DD0], id)`.
///
/// # Original
/// - Ghidra: `FUN_806cc620` at `0x806CC620` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cc620_FUN_806cc620.c`
///
/// # Arguments
/// * `this` - actor: player byte `+0x38F`, height band `+0xB0`/`+0xBC`.
/// * `position` - two floats (`x`, `y`) used by both calls.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One five-argument spawn call and one four-argument effect call.
///
/// # Safety
/// `position` must be readable for two floats and both `main.dol` singletons
/// must be initialised.
///
/// # Confidence
/// medium - the record fill, the id selection and both call sites are literal;
/// the singletons' roles and effect ids are inferred.
pub unsafe fn emit_lift_line_effect_806cc620(this: usize, position: *const f32) {
    let fill = platform::read_f32(crate::platform::rel(0x807C_B328));
    let mut record = crate::platform::GuestLocal::new( [fill; 6]); // observed: six identical float stores
    let key = ((DActor::at(this).layer() as u32) << 16) | 4;
    abi_call5!(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        position as u32,
        key,
        0xFFFF_FFFFu32,
        record.as_mut_ptr() as u32
    );

    let x = platform::read_f32(position as usize);
    let y = platform::read_f32(position as usize + (1) * 4);
    // observed: both `bne`/`bge` forms also select 0xE when the compare is unordered
    let id = if !(DBaseActor::at(this).prev_pos().y() <= y) {
        0xEu32
    } else if !(y < DBaseActor::at(this).pos().y()) {
        0xEu32
    } else {
        0xFu32
    };
    call_f32x2_u32x2(
        0x8007_8410,
        x,
        y,
        platform::read_u32(0x8042_9DD0),
        id,
    );
}

/// Sweeps the actor's own X between `+0xBC` and `+0xB0` and stamps a hit panel.
///
/// `0x800EB930` is queried with the `(+0xAC, +0xB0)` point and fills a height.
/// A global `0x80429DD0` scene flag of `3` overrides that height with the
/// scene's `+0x8FEC4` value and sets bit 1 of the flag word; when the sweep
/// cursor falls inside `[min(+0xBC, +0xB0), max(...))` the panel
/// `(+0xAC, height, 6500.0)` is handed to `0x806CC620`, and past frame `0xC`
/// two extra panels at `x - 56.0` and `x + 56.0` are stamped too.
///
/// # Original
/// - Ghidra: `FUN_806CC6F0` at `0x806CC6F0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/806cc6f0_FUN_806cc6f0.c`
///
/// # Arguments
/// * `this` - live actor; point `+0xAC`/`+0xB0`, other edge `+0xBC`, layer
///   `+0x38F`, frame counter `+0x66C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800EB930` (five writable stack slots) and up to three
/// [`emit_lift_line_effect_806cc620`] panel stamps.
///
/// # Safety
/// `this` must be live and the global scene at `0x80429DD0` must be loaded.
///
/// # Confidence
/// high - the `0x800EB930` argument list (`0x8042A100`, `+0xAC/+0xB0` input,
/// two output blocks, the height slot `r1+0xC`, `this[+0x38F]`) and the
/// `0x80429DD0 + 0x9002C` / `+0x8FEC4` accesses are literal from
/// `0x806CC6F0..0x806CC86C`. The `fcmpo`/`cror` pair folds to
/// `min <= h < max` (`0x806CC7B4`..`0x806CC7E8`); `0x807CB32C = 6500.0`,
/// `0x807CB330 = 56.0`, `0x807CB334 = 112.0`, and the second stamp restores
/// `x - 56.0 + 112.0`.
pub unsafe fn splash_on_lift_line_water_cross_806cc6f0(this: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
    ]);
    let mut extent = crate::platform::GuestLocal::new( [0f32; 2]);
    let mut height = crate::platform::GuestLocal::<f32>::new( 0f32);
    let mut scratch = crate::platform::GuestLocal::new( [0f32; 2]);
    let probe = abi_call6!(
        0x800E_B930,
        platform::read_u32(0x8042_A100),
        point.as_mut_ptr(),
        extent.as_mut_ptr(),
        (height.as_mut_ptr() as *mut f32),
        scratch.as_mut_ptr(),
        DActor::at(this).layer()
    );

    let mut flags = if (probe as i8) == 1 { 1u32 } else { 0u32 };

    let scene = platform::read_u32(0x8042_9DD0) as usize;
    let mut override_height = 0f32;
    if DBg::at(scene).unk_9002c() == 3 {
        override_height = DBg::at(scene).unk_8fec4();
        flags |= 2;
    }
    if flags == 2 {
        *height = override_height;
    } else if flags == 3 && *height <= override_height {
        *height = override_height;
    }

    if flags != 0 {
        let current = DBaseActor::at(this).pos().y();
        let edge = DBaseActor::at(this).prev_pos().y();
        if (edge <= *height && *height < current) || (current <= *height && *height < edge) {
            let mut panel = crate::platform::GuestLocal::new( [
                DBaseActor::at(this).pos().x(),
                *height,
                platform::read_f32(crate::platform::rel(0x807C_B32C)),
            ]);
            crate::platform::in_frame(crate::platform::rel(0x806C_C620u32), || emit_lift_line_effect_806cc620(this, panel.as_ptr()));
            if DaLiftLine::at(this).unk_66c() > 0xB {
                panel[0] -= platform::read_f32(crate::platform::rel(0x807C_B330));
                crate::platform::in_frame(crate::platform::rel(0x806C_C620u32), || emit_lift_line_effect_806cc620(this, panel.as_ptr()));
                panel[0] += platform::read_f32(crate::platform::rel(0x807C_B334));
                crate::platform::in_frame(crate::platform::rel(0x806C_C620u32), || emit_lift_line_effect_806cc620(this, panel.as_ptr()));
            }
        }
    }
}

/// Drives the two-arc animation of a `0x568` mover from the actor height.
///
/// # Original
/// - Ghidra: `FUN_806cc530` at `0x806CC530` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806cc530_FUN_806cc530.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC`/`+0xB0`, mover `+0x568`, span `+0x670`,
///   selector word `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the mover translation through `0x800C10F0`, sets the two arc keys
/// through `0x800C1560` and seals it with `0x800C1580`.
///
/// # Safety
/// `this` must be live and the mover at `+0x568` initialised.
///
/// # Confidence
/// high - the selector is `((word >> 16) & 1) * 0x18 + ((word >> 24) & 0xF) * 4`
/// into `0x807CB2F8` (the `rlwinm` pair at `0x806CC55C`/`0x806CC568` was
/// re-derived), and the arc keys are `span * 0.5 - 8.0` and `8.0 - span * 0.5`
/// with the second component `0.0`.
pub unsafe fn init_lift_line_mng_806cc530(this: usize) {
    let selector = FBase::at(this).params();
    let index = (((selector >> 16) & 1) * 0x18 + ((selector >> 24) & 0xF) * 4) as usize;

    let position = crate::platform::GuestLocal::at_frame(
        0x18,
        [
            DBaseActor::at(this).pos().x(),
            DBaseActor::at(this).pos().y(),
        ],
    );
    call_f32_u32x4(
        0x800C_10F0,
        platform::read_f32(crate::platform::rel(0x807C_B2F8) + index),
        (this + DaLiftLine::OFFSET_UNK_568) as u32,
        position.as_ptr() as u32,
        0,
        0,
    );

    let span = DaLiftLine::at(this).unk_670();
    let scale = platform::read_f32(crate::platform::rel(0x807C_B2E4)); // 0.5
    let middle = platform::read_f32(crate::platform::rel(0x807C_B2E8)); // 0.0
    let low = platform::read_f32(crate::platform::rel(0x807C_B2EC)); // 8.0

    let half = platform::fmuls(span as f64, scale as f64);
    let first = crate::platform::GuestLocal::at_frame(
        0x10,
        [platform::fsubs(half as f64, low as f64), middle],
    );
    abi_call3!(
        0x800C_1560,
        this + DaLiftLine::OFFSET_UNK_568,
        first.as_mut_ptr(),
        1u32
    );
    let span = DaLiftLine::at(this).unk_670();
    let middle = platform::read_f32(crate::platform::rel(0x807C_B2E8));
    let scale = platform::read_f32(crate::platform::rel(0x807C_B2E4));
    let low = platform::read_f32(crate::platform::rel(0x807C_B2EC));
    // fneg precedes fmuls, so a NaN span also changes sign.
    let negated = f32::from_bits(span.to_bits() ^ 0x8000_0000);
    let half = platform::fmuls(negated as f64, scale as f64);
    let x = if half.is_nan() {
        half
    } else {
        platform::fadds(low as f64, half as f64)
    };
    let second = crate::platform::GuestLocal::at_frame(8, [x, middle]);
    abi_call3!(
        0x800C_1560,
        this + DaLiftLine::OFFSET_UNK_568,
        second.as_mut_ptr(),
        2u32
    );
    abi_call1!(0x800C_1580, this + DaLiftLine::OFFSET_UNK_568);
}

/// State `Move`, entry: tail call of `0x806CC530`.
///
/// # Original
/// - Address: `0x806CCA50` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_lift_line_initialize_state_move(this: usize) {
    init_lift_line_mng_806cc530(this);
}
